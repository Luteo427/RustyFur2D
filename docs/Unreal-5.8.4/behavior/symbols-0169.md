# Записи 168001–169000

[По модулям](README.md) · [Предыдущий том](symbols-0168.md) · [Следующий том](symbols-0170.md)

<a id="sym-168001"></a>

## FCurveEditorMultiScaleWidget::GetXSliderGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 67 · function

```
void FCurveEditorMultiScaleWidget::GetXSliderGeometry(const FGeometry & InWidgetGeometry,float Delta,FGeometry & OutSlider) const
```

AST · строки 67–73

```
69 Объявляет — const FVector2D SliderSize = FVector2D(CurveEditorMultiScaleTool::SliderLength, CurveEditorMultiScaleTool::SliderWidth);
70 Объявляет — const FVector2D SliderOffset = FVector2D(ParentSpaceDragBegin.X - Position.X + Delta - SliderSize.X * .5f, InWidgetGeometry.GetLocalSize().Y + CurveEditorMultiScaleTool::SliderWidth);
72 Записывает в OutSlider значение InWidgetGeometry.MakeChild(SliderSize, FSlateLayoutTransform(SliderOffset))
```

<a id="sym-168002"></a>

## FCurveEditorMultiScaleWidget::GetYSliderGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 75 · function

```
void FCurveEditorMultiScaleWidget::GetYSliderGeometry(const FGeometry & InWidgetGeometry,float Delta,FGeometry & OutSlider) const
```

AST · строки 75–81

```
77 Объявляет — const FVector2D SliderSize = FVector2D(CurveEditorMultiScaleTool::SliderWidth, CurveEditorMultiScaleTool::SliderLength);
78 Объявляет — const FVector2D SliderOffset = FVector2D(InWidgetGeometry.GetLocalSize().X + CurveEditorMultiScaleTool::SliderWidth, ParentSpaceDragBegin.Y - Position.Y + Delta - SliderSize.Y * .5f);
80 Записывает в OutSlider значение InWidgetGeometry.MakeChild(SliderSize, FSlateLayoutTransform(SliderOffset))
```

<a id="sym-168003"></a>

## FCurveEditorMultiScaleTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 83 · function

```
void FCurveEditorMultiScaleTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 83–176

```
85 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
86 Если (!MultiScaleWidget.Visible || !CurveEditor.IsValid() || (CurveEditor.IsValid() && CurveEditor->GetSelection().Count() <= 1))
88   Завершает вызов без значения
91 Объявляет — FGeometry BoundsGeometry = MultiScaleWidget.MakeGeometry(AllottedGeometry);
93 Объявляет — const bool bXSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::XSlider) != EMultiScaleAnchorFlags::None;
94 Объявляет — const bool bYSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::YSlider) != EMultiScaleAnchorFlags::None;
98 Объявляет — FLinearColor XSliderHighlightColor = bXSliderHovered ? FLinearColor::White.CopyWithNewOpacity(CurveEditorMultiScaleTool::HighlightAlpha) : FLinearColor::Transparent;
100 Объявляет — FLinearColor YSliderHighlightColor = bYSliderHovered ? FLinearColor::White.CopyWithNewOpacity(CurveEditorMultiScaleTool::HighlightAlpha) : FLinearColor::Transparent;
102 Объявляет — FGeometry XSliderGeometry, YSliderGeometry;
103 Вызывает MultiScaleWidget.GetXSliderGeometry(BoundsGeometry, DragDelta.Get(FVector2D::ZeroVector).X, XSliderGeometry)
104 Вызывает MultiScaleWidget.GetYSliderGeometry(BoundsGeometry, DragDelta.Get(FVector2D::ZeroVector).Y, YSliderGeometry)
106 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, XSliderGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, XSliderHighlightColor)
107 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, XSliderGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
109 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, YSliderGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, YSliderHighlightColor)
110 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, YSliderGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
115 Объявляет — FGeometry XSidebarGeometry, YSidebarGeometry;
116 Вызывает MultiScaleWidget.GetXSidebarGeometry(BoundsGeometry, AllottedGeometry, bXSliderHovered, XSidebarGeometry)
117 Вызывает MultiScaleWidget.GetYSidebarGeometry(BoundsGeometry, AllottedGeometry, bYSliderHovered, YSidebarGeometry)
118 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, XSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
119 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PaintOnLayerId, YSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
123 Если (DelayedDrag && DelayedDrag->IsDragging())
125   Вызывает check(KeysByCurve.Num() == CurveEditor->GetSelection().GetAll().Num())
128 Объявляет — int32 KeysByCurveIdx = 0;
129 Перебор — for (TPair<FCurveModelID, FKeyHandleSet> Pair : CurveEditor->GetSelection().GetAll())
131   Объявляет — FCurveModelID CurveID = DelayedDrag.IsSet() && DelayedDrag->IsDragging() ? KeysByCurve[KeysByCurveIdx].CurveID : Pair.Key;
132   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
134   Если (ensureAlways(Curve))
136     Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(CurveID);
137     Если (!View)
139       Переходит к следующей итерации — continue;
142     Объявляет — TArrayView<const FKeyHandle> Handles = Pair.Value.AsArray();
144     Объявляет — TArray<FKeyPosition> KeyPositions;
145     Вызывает KeyPositions.SetNumZeroed(Handles.Num())
146     Вызывает Curve->GetKeyPositions(Handles, KeyPositions)
148     Объявляет — const FVector2D Pivot = DelayedDrag.IsSet() && DelayedDrag->IsDragging() ? KeysByCurve[KeysByCurveIdx].Pivot : GetPivot(Curve, KeyPositions);
150     Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveID);
151     Объявляет — const FVector2D ViewSpacePivot = FVector2D(CurveSpace.SecondsToScreen(Pivot.X), CurveSpace.ValueToScreen(Pivot.Y));
153     Объявляет — const FLinearColor PivotColor = Curve->GetColor();
155     Объявляет — const FVector2D PivotSize = FVector2D(CurveEditorMultiScaleTool::PivotRadius * 2.f, CurveEditorMultiScaleTool::PivotRadius * 2.f);
156     Объявляет — const FVector2D PivotOffset = ViewSpacePivot - (PivotSize * .5f);
157     Объявляет — FGeometry PivotGeometry = AllottedGeometry.MakeChild(PivotSize, FSlateLayoutTransform(PivotOffset));
160     Объявляет — const double TangentMul = 2.f;
161     Объявляет — const double Thickness = 1.5f;
162     Объявляет — const FVector2D PivotIconOffset = PivotSize * .5f;
163     Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, PaintOnLayerId, PivotGeometry.ToPaintGeometry(), FVector2D(-CurveEditorMultiScaleTool::PivotRadius, 0.f) + PivotIconOffset, FVector2D(CurveEditorMultiScaleTool::PivotRadius, 0.f) * TangentMul, FVector2D(0.f, -CurveEditorMultiScaleTool::PivotRadius) + PivotIconOffset, FVector2D(0.f, -CurveEditorMultiScaleTool::PivotRadius) * TangentMul, Thickness, ESlateDrawEffect::None, PivotColor)
165     Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, PaintOnLayerId, PivotGeometry.ToPaintGeometry(), FVector2D(CurveEditorMultiScaleTool::PivotRadius, 0.f) + PivotIconOffset, FVector2D(-CurveEditorMultiScaleTool::PivotRadius, 0.f) * TangentMul, FVector2D(0.f, CurveEditorMultiScaleTool::PivotRadius) + PivotIconOffset, FVector2D(0.f, CurveEditorMultiScaleTool::PivotRadius) * TangentMul, Thickness, ESlateDrawEffect::None, PivotColor)
167     Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, PaintOnLayerId, PivotGeometry.ToPaintGeometry(), FVector2D(0.f, CurveEditorMultiScaleTool::PivotRadius) + PivotIconOffset, FVector2D(0.f, -CurveEditorMultiScaleTool::PivotRadius) * TangentMul, FVector2D(-CurveEditorMultiScaleTool::PivotRadius, 0.f) + PivotIconOffset, FVector2D(-CurveEditorMultiScaleTool::PivotRadius, 0.f) * TangentMul, Thickness, ESlateDrawEffect::None, PivotColor)
169     Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, PaintOnLayerId, PivotGeometry.ToPaintGeometry(), FVector2D(0.f, -CurveEditorMultiScaleTool::PivotRadius) + PivotIconOffset, FVector2D(0.f, CurveEditorMultiScaleTool::PivotRadius) * TangentMul, FVector2D(CurveEditorMultiScaleTool::PivotRadius, 0.f) + PivotIconOffset, FVector2D(CurveEditorMultiScaleTool::PivotRadius, 0.f) * TangentMul, Thickness, ESlateDrawEffect::None, PivotColor)
173   Операция — KeysByCurveIdx++
```

<a id="sym-168004"></a>

## FCurveEditorMultiScaleTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 178 · function

```
void FCurveEditorMultiScaleTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 178–216

```
180 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
181 Если (!CurveEditor.IsValid())
183   Завершает вызов без значения
186 Вызывает UpdateBoundingBox()
188 Объявляет — FGeometry WidgetGeo = MultiScaleWidget.MakeGeometry(AllottedGeometry);
190 Если (!DelayedDrag.IsSet())
192   Записывает в MultiScaleWidget.ParentSpaceDragBegin значение MultiScaleWidget.Position + MultiScaleWidget.Size * 0.5
196 Если (CurveEditor->GetSelection().Count() <= 1 && ToolOptionsOnScope != nullptr)
198   Записывает в ToolOptionsOnScope значение nullptr
199   Вызывает OnOptionsRefreshDelegate.Broadcast()
201 Иначе
201   Если (CurveEditor->GetSelection().Count() > 1 && ToolOptionsOnScope == nullptr)
203     Записывает в ToolOptionsOnScope значение MakeShared<FStructOnScope>(FMultiScaleToolOptions::StaticStruct(), (uint8*)&ToolOptions)
204     Вызывает OnOptionsRefreshDelegate.Broadcast()
208 Если (FSlateApplication::Get().GetModifierKeys().IsLeftShiftDown())
210   Записывает в ToolOptions.PivotType значение EMultiScalePivotType::FirstKey
212 Иначе
212   Если (FSlateApplication::Get().GetModifierKeys().IsRightShiftDown())
214     Записывает в ToolOptions.PivotType значение EMultiScalePivotType::LastKey
```

<a id="sym-168005"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 218 · function

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 218–240

```
220 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
221 Если (!CurveEditor.IsValid())
223   Возвращает FReply::Unhandled()
226 Вызывает DelayedDrag.Reset()
227 Если (CurveEditor->GetSelection().Count() > 1 && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
229   Объявляет — FGeometry WidgetGeo = MultiScaleWidget.MakeGeometry(MyGeometry);
230   Объявляет — EMultiScaleAnchorFlags HitWidgetFlags = MultiScaleWidget.GetAnchorFlagsForMousePosition(WidgetGeo, 0.f, 0.f, MouseEvent.GetScreenSpacePosition());
231   Если (HitWidgetFlags != EMultiScaleAnchorFlags::None)
234     Записывает в DelayedDrag значение FDelayedDrag(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), MouseEvent.GetEffectingButton())
236     Возвращает FReply::Handled().PreventThrottling()
239 Возвращает FReply::Unhandled()
```

<a id="sym-168006"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 242 · function

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FReply::Unhandled()
```

<a id="sym-168007"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 247 · function

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 247–265

```
249 Объявляет — FReply Reply = FReply::Handled();
250 Если (DelayedDrag.IsSet())
252   Если (DelayedDrag->IsDragging())
254     Вызывает OnDragEnd()
257     Вызывает Reply.ReleaseMouseCapture()
260   Вызывает DelayedDrag.Reset()
261   Возвращает Reply
264 Возвращает FReply::Unhandled()
```

<a id="sym-168008"></a>

## FCurveEditorMultiScaleTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 267 · function

```
FReply FCurveEditorMultiScaleTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 267–309

```
269 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
270 Если (!CurveEditor.IsValid())
272   Возвращает FReply::Unhandled()
276 Если (!DelayedDrag.IsSet())
278   Объявляет — FGeometry WidgetGeo = MultiScaleWidget.MakeGeometry(MyGeometry);
280   Объявляет — EMultiScaleAnchorFlags HitWidgetFlags = MultiScaleWidget.GetAnchorFlagsForMousePosition(WidgetGeo, 0.f, 0.f, MouseEvent.GetScreenSpacePosition());
281   Записывает в MultiScaleWidget.SelectedAnchorFlags значение HitWidgetFlags
284 Объявляет — const bool bXSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::XSlider) != EMultiScaleAnchorFlags::None;
285 Объявляет — const bool bYSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::YSlider) != EMultiScaleAnchorFlags::None;
287 Если (DelayedDrag.IsSet())
289   Объявляет — FReply Reply = FReply::Handled();
291   Объявляет — const FVector2D LocalMousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
292   Если (DelayedDrag->IsDragging())
294     Вызывает OnDrag(MouseEvent, LocalMousePosition)
296   Иначе
296     Если (DelayedDrag->AttemptDragStart(MouseEvent))
298       Вызывает OnDragStart()
299       Записывает в MultiScaleWidget.ParentSpaceDragBegin.X значение bXSliderHovered ? LocalMousePosition.X : MultiScaleWidget.ParentSpaceDragBegin.X
300       Записывает в MultiScaleWidget.ParentSpaceDragBegin.Y значение bYSliderHovered ? LocalMousePosition.Y : MultiScaleWidget.ParentSpaceDragBegin.Y
302       Вызывает Reply.CaptureMouse(OwningWidget)
305   Возвращает Reply
308 Возвращает FReply::Unhandled()
```

<a id="sym-168009"></a>

## FCurveEditorMultiScaleTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 311 · function

```
void FCurveEditorMultiScaleTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление StopDragIfPossible без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–316

```
315 Вызывает StopDragIfPossible()
```

<a id="sym-168010"></a>

## FCurveEditorMultiScaleTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 318 · function

```
void FCurveEditorMultiScaleTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 318–328

```
320 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
321 Если (CurveEditor)
323   Объявляет — FIsActionChecked MultiScaleToolIsActive = FIsActionChecked::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::IsToolActive, ToolID);
324   Объявляет — FExecuteAction ActivateMultiScaleTool = FExecuteAction::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::MakeToolActive, ToolID);
326   Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().ActivateMultiScaleTool, ActivateMultiScaleTool, FCanExecuteAction(), MultiScaleToolIsActive)
```

<a id="sym-168011"></a>

## FCurveEditorMultiScaleTool::OnToolOptionsUpdated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 330 · function

```
void FCurveEditorMultiScaleTool::OnToolOptionsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 330–364

```
332 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
333 Если (!CurveEditor.IsValid())
335   Завершает вызов без значения
338 Вызывает OnDragStart()
340 Объявляет — TArray<FCurveModelID> CurveKeys;
341 Вызывает CurveEditor->GetSelection().GetAll().GetKeys(CurveKeys)
342 Если (CurveKeys.Num() < 1)
344   Завершает вызов без значения
348 Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(CurveKeys[0]);
349 Если (!View)
351   Завершает вызов без значения
354 Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveKeys[0]);
356 Объявляет — const FVector2D ScaleAmount = FVector2D(ToolOptions.XScale - 1.f, ToolOptions.YScale - 1.f);
358 Вызывает ScaleUnique(ScaleAmount, true, true)
360 Записывает в ToolOptions.XScale значение 1.f
361 Записывает в ToolOptions.YScale значение 1.f
362 Вызывает ActiveTransaction.Reset()
363 Вызывает TangentFlattener.Reset()
```

<a id="sym-168012"></a>

## FCurveEditorMultiScaleTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 366 · function

```
FText FCurveEditorMultiScaleTool::GetLabel() const
```

AST · строки 366–369

```
368 Возвращает FCurveEditorToolCommands::Get().ActivateMultiScaleTool->GetLabel()
```

<a id="sym-168013"></a>

## FCurveEditorMultiScaleTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 371 · function

```
FText FCurveEditorMultiScaleTool::GetDescription() const
```

AST · строки 371–374

```
373 Возвращает FCurveEditorToolCommands::Get().ActivateMultiScaleTool->GetDescription()
```

<a id="sym-168014"></a>

## FCurveEditorMultiScaleTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 376 · function

```
FSlateIcon FCurveEditorMultiScaleTool::GetIcon() const
```

AST · строки 376–379

```
378 Возвращает FCurveEditorToolCommands::Get().ActivateMultiScaleTool->GetIcon()
```

<a id="sym-168015"></a>

## FCurveEditorMultiScaleTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 381 · function

```
void FCurveEditorMultiScaleTool::OnDragStart()
```

AST · строки 381–447

```
383 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
384 Если (!CurveEditor.IsValid())
386   Завершает вызов без значения
389 Объявляет — using namespace UE::CurveEditor;
390 Записывает в ActiveTransaction значение MakeUnique<FScopedCurveChange>( FCurvesSnapshotBuilder( CurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeysAndRemoveStackedKeys ).TrackSelectedCurves(), LOCTEXT("CurveEditorMultiScaleToolTransaction", "Multi Scale Key(s)") )
396 Вызывает TangentFlattener.Emplace(*CurveEditor)
399 Вызывает KeysByCurve.Reset()
400 Объявляет — bool bMinMaxIsSet = false;
402 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
404   Объявляет — FCurveModelID CurveID = Pair.Key;
405   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
407   Если (ensureAlways(Curve))
409     Объявляет — TArrayView<const FKeyHandle> Handles = Pair.Value.AsArray();
411     Объявляет — FKeyData& KeyData = KeysByCurve.Emplace_GetRef(CurveID);
412     Записывает в KeyData.Handles значение TArray<FKeyHandle>(Handles.GetData(), Handles.Num())
414     Вызывает KeyData.StartKeyPositions.SetNumZeroed(KeyData.Handles.Num())
415     Вызывает Curve->GetKeyPositions(KeyData.Handles, KeyData.StartKeyPositions)
416     Если (KeyData.StartKeyPositions.Num() == 0)
418       Переходит к следующей итерации — continue;
420     Перебор — for (const FKeyPosition& KeyPosition : KeyData.StartKeyPositions)
422       Если (bMinMaxIsSet)
424         Если (KeyPosition.InputValue < InputMinMax.GetLowerBoundValue())
426           Вызывает InputMinMax.SetLowerBoundValue(KeyPosition.InputValue)
428         Иначе
428           Если (KeyPosition.InputValue > InputMinMax.GetUpperBoundValue())
430             Вызывает InputMinMax.SetUpperBoundValue(KeyPosition.InputValue)
433       Иначе
435         Записывает в bMinMaxIsSet значение true
436         Записывает в InputMinMax значение TRange<double>(KeyPosition.InputValue)
440     Записывает в KeyData.Pivot значение GetPivot(Curve, KeyData.StartKeyPositions)
444 Записывает в MultiScaleWidget.StartSize значение MultiScaleWidget.Size
445 Записывает в MultiScaleWidget.StartPosition значение MultiScaleWidget.Position
446 Записывает в DragDelta значение FVector2D::ZeroVector
```

<a id="sym-168016"></a>

## FCurveEditorMultiScaleTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 449 · function

```
void FCurveEditorMultiScaleTool::OnDrag(const FPointerEvent & InMouseEvent,const FVector2D & InMousePosition)
```

AST с фрагментами · строки 449–470

```
451 Обновляет check(DelayedDrag) операцией DragDelta = с InMousePosition - DelayedDrag.GetValue().GetInitialPosition()
453 Объявляет — const FVector2D Scale = (DragDelta.GetValue() / (MultiScaleWidget.StartSize * .5f)) * FVector2D(1.f, -1.f);
455 Объявляет — const bool bXSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::XSlider) != EMultiScaleAnchorFlags::None;
456 Объявляет — const bool bYSliderHovered = (MultiScaleWidget.SelectedAnchorFlags & EMultiScaleAnchorFlags::YSlider) != EMultiScaleAnchorFlags::None;
458 Если (bXSliderHovered)
460   Записывает в ToolOptions.XScale значение 1.f + Scale.X
461   Записывает в DragDelta->Y значение 0.f
462   Вызывает ScaleUnique(FVector2D(Scale.X, 0.f), true, false)
464 Иначе
464   Если (bYSliderHovered)
466     Записывает в ToolOptions.YScale значение 1.f + Scale.Y
467     Записывает в DragDelta->X значение 0.f
468     Вызывает ScaleUnique(FVector2D(0.f, Scale.Y), false, true)
```

<a id="sym-168017"></a>

## FCurveEditorMultiScaleTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 472 · function

```
void FCurveEditorMultiScaleTool::OnDragEnd()
```

AST · строки 472–483

```
475 Вызывает ApplyLastKeyPositions()
477 Вызывает ActiveTransaction.Reset()
479 Вызывает KeysByCurve.Reset()
480 Записывает в DragDelta значение TOptional<FVector2D>()
481 Записывает в ToolOptions.XScale значение 1.0f
482 Записывает в ToolOptions.YScale значение 1.0f
```

<a id="sym-168018"></a>

## FCurveEditorMultiScaleTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 485 · function

```
void FCurveEditorMultiScaleTool::StopDragIfPossible()
```

AST · строки 485–496

```
487 Если (DelayedDrag.IsSet())
489   Если (DelayedDrag->IsDragging())
491     Вызывает OnDragEnd()
494   Вызывает DelayedDrag.Reset()
```

<a id="sym-168019"></a>

## FCurveEditorMultiScaleTool::UpdateBoundingBox

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 498 · function

```
void FCurveEditorMultiScaleTool::UpdateBoundingBox()
```

AST · строки 498–593

```
500 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
501 Если (!CurveEditor.IsValid())
503   Завершает вызов без значения
508 Объявляет — TOptional<FVector2D> MinValue;
509 Объявляет — TOptional<FVector2D> MaxValue;
511 Объявляет — FSlateLayoutTransform AbsoluteToContainer = CurveEditor->GetPanel()->GetViewContainerGeometry().GetAccumulatedLayoutTransform();
513 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectedKeySet = CurveEditor->GetSelection().GetAll();
514 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectedKeySet)
516   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(Pair.Key);
517   Если (!View)
519     Переходит к следующей итерации — continue;
524   Если (View->GetCachedGeometry().GetLocalSize() == FVector2D::ZeroVector)
526     Переходит к следующей итерации — continue;
529   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(Pair.Key);
530   Вызывает check(CurveModel)
532   Объявляет — TArrayView<const FKeyHandle> KeyHandles = Pair.Value.AsArray();
534   Объявляет — TArray<FKeyPosition> KeyPositions;
535   Вызывает KeyPositions.SetNumUninitialized(KeyHandles.Num())
536   Вызывает CurveModel->GetKeyPositions(KeyHandles, KeyPositions)
538   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(Pair.Key);
539   Объявляет — FSlateLayoutTransform InnerToOuterTransform = Concatenate(View->GetCachedGeometry().GetAccumulatedLayoutTransform(), AbsoluteToContainer.Inverse());
541   Цикл — for (int32 i = 0; i < KeyPositions.Num(); i++)
543     Объявляет — const FVector2D ViewSpaceLocation = FVector2D(CurveSpace.SecondsToScreen(KeyPositions[i].InputValue), CurveSpace.ValueToScreen(KeyPositions[i].OutputValue));
544     Объявляет — const FVector2D PanelSpaceLocation = InnerToOuterTransform.TransformPoint(ViewSpaceLocation);
546     Если (!MinValue.IsSet())
548       Записывает в MinValue значение PanelSpaceLocation
551     Если (!MaxValue.IsSet())
553       Записывает в MaxValue значение PanelSpaceLocation
556     Записывает в MinValue значение FVector2D::Min(MinValue.GetValue(), PanelSpaceLocation)
557     Записывает в MaxValue значение FVector2D::Max(MaxValue.GetValue(), PanelSpaceLocation)
561 Если (MinValue.IsSet() && MaxValue.IsSet())
563   Объявляет — FVector2D MarqueeSize = MaxValue.GetValue() - MinValue.GetValue();
564   Объявляет — FVector2D Offset = FVector2D::ZeroVector;
566   Записывает в MultiScaleWidget.BoundsSize значение MarqueeSize
567   Записывает в MultiScaleWidget.BoundsPosition значение MinValue.GetValue()
570   Если (MarqueeSize.X < 8.f)
572     Записывает в MarqueeSize.X значение 30
573     Записывает в Offset.X значение MarqueeSize.X / 2.f
575   Если (MarqueeSize.Y < 8.f)
577     Записывает в MarqueeSize.Y значение 30
578     Записывает в Offset.Y значение MarqueeSize.Y / 2.f
581   Записывает в MultiScaleWidget.Visible значение true
582   Записывает в MultiScaleWidget.Size значение MarqueeSize
583   Записывает в MultiScaleWidget.Position значение MinValue.GetValue() - Offset
585 Иначе
589   Записывает в MultiScaleWidget.Visible значение false
590   Записывает в MultiScaleWidget.Size значение FVector2D::ZeroVector
591   Записывает в MultiScaleWidget.Position значение FVector2D::ZeroVector
```

<a id="sym-168020"></a>

## FCurveEditorMultiScaleTool::ScaleUnique

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 596 · function

```
void FCurveEditorMultiScaleTool::ScaleUnique(const FVector2D & InChangeAmount,const bool bInAffectsX,const bool bInAffectsY)
```

AST · строки 596–663

```
598 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
599 Если (!CurveEditor.IsValid())
601   Завершает вызов без значения
607 Объявляет — const FVector2D PercentChanged = FVector2D(1.0f, 1.0f) + InChangeAmount;
611 Перебор — for (FKeyData& KeyData : KeysByCurve)
613   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(KeyData.CurveID);
614   Если (!View)
616     Переходит к следующей итерации — continue;
619   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(KeyData.CurveID);
620   Вызывает check(CurveModel)
622   Объявляет — const double CurveSpaceCenterInput = KeyData.Pivot.X;
623   Объявляет — const double CurveSpaceCenterOutput = KeyData.Pivot.Y;
625   Объявляет — TArray<FKeyPosition>& LastDraggedKeyPositions = KeyData.LastDraggedKeyPositions;
626   Вызывает LastDraggedKeyPositions.Empty(KeyData.StartKeyPositions.Num())
628   Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(KeyData.CurveID);
630   Перебор — for (FKeyPosition StartPosition : KeyData.StartKeyPositions)
633     Объявляет — const double ScaledInput = (StartPosition.InputValue - CurveSpaceCenterInput) * PercentChanged.X;
634     Объявляет — const double ScaledOutput = (StartPosition.OutputValue - CurveSpaceCenterOutput) * PercentChanged.Y;
637     Объявляет — const double NewInput = CurveSpaceCenterInput + ScaledInput;
638     Объявляет — const double NewOutput = CurveSpaceCenterOutput + ScaledOutput;
642     Если (bInAffectsX)
644       Записывает в StartPosition.InputValue значение View->IsTimeSnapEnabled() ? SnapMetrics.SnapInputSeconds(NewInput) : NewInput
646     Если (bInAffectsY)
648       Записывает в StartPosition.OutputValue значение View->IsValueSnapEnabled() ? SnapMetrics.SnapOutput(NewOutput) : NewOutput
651     Вызывает LastDraggedKeyPositions.Add(StartPosition)
654   Вызывает CurveModel->SetKeyPositions(KeyData.Handles, LastDraggedKeyPositions, EPropertyChangeType::Interactive)
658 Если (bInAffectsY)
660   Объявляет — const bool bIsMirroring = PercentChanged.Y < 0.0;
661   Вызывает TangentFlattener->ComputeMirroringParallel(*CurveEditor, bIsMirroring)
```

<a id="sym-168021"></a>

## FCurveEditorMultiScaleTool::ApplyLastKeyPositions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 665 · function

```
void FCurveEditorMultiScaleTool::ApplyLastKeyPositions()
```

AST · строки 665–680

```
667 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
668 Если (!CurveEditor.IsValid())
670   Завершает вызов без значения
673 Перебор — for (const FKeyData& KeyData : KeysByCurve)
675   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
677     Вызывает Curve->SetKeyPositions(KeyData.Handles, KeyData.LastDraggedKeyPositions, EPropertyChangeType::ValueSet)
```

<a id="sym-168022"></a>

## FCurveEditorMultiScaleTool::GetPivot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 682 · function

```
FVector2D FCurveEditorMultiScaleTool::GetPivot(FCurveModel * InCurve,const TArray<FKeyPosition> & InKeyPositions) const
```

AST · строки 682–724

```
684 Объявляет — FVector2D Pivot = FVector2D::ZeroVector;
685 Если (InKeyPositions.Num() == 0)
687   Возвращает Pivot
690 Выбор ветви — switch (ToolOptions.PivotType)
692   Ветка EMultiScalePivotType::Average
693     Вызывает check(InKeyPositions.Num() != 0)
694     Записывает в Pivot значение FVector2D::ZeroVector
695     Перебор — for (const FKeyPosition& KeyPosition : InKeyPositions)
697       Обновляет Pivot операцией += с FVector2D(KeyPosition.InputValue, KeyPosition.OutputValue)
699     Обновляет Pivot операцией /= с InKeyPositions.Num()
700     Возвращает Pivot
701   Ветка EMultiScalePivotType::BoundCenter
702     Объявляет — double MinTime, MaxTime, MinValue, MaxValue;
703     Записывает в MinTime значение Algo::MinElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.InputValue; })->InputValue
704     Записывает в MaxTime значение Algo::MaxElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.InputValue; })->InputValue
705     Записывает в MinValue значение Algo::MinElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.OutputValue; })->OutputValue
706     Записывает в MaxValue значение Algo::MaxElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.OutputValue; })->OutputValue
707     Записывает в Pivot.X значение (MinTime + MaxTime) * .5f
708     Записывает в Pivot.Y значение (MinValue + MaxValue) * .5f
709     Возвращает Pivot
710   Ветка EMultiScalePivotType::FirstKey
711     Объявляет — const FKeyPosition* FirstKey;
712     Записывает в FirstKey значение Algo::MinElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.InputValue; })
713     Записывает в Pivot.X значение FirstKey->InputValue
714     Записывает в Pivot.Y значение FirstKey->OutputValue
715     Возвращает Pivot
716   Ветка EMultiScalePivotType::LastKey
717     Объявляет — const FKeyPosition* LastKey;
718     Записывает в LastKey значение Algo::MaxElementBy(InKeyPositions, [](const FKeyPosition& Pos) { return Pos.InputValue; })
719     Записывает в Pivot.X значение LastKey->InputValue
720     Записывает в Pivot.Y значение LastKey->OutputValue
721     Возвращает Pivot
723 Возвращает Pivot
```

<a id="sym-168023"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 703 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0102(const FKeyPosition& Pos)
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — []
703 Возвращает Pos.InputValue
```

<a id="sym-168024"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 704 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0202(const FKeyPosition& Pos)
```

Лямбда AST · строки 704–704

```
704 Захват лямбды — []
704 Возвращает Pos.InputValue
```

<a id="sym-168025"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 705 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0302(const FKeyPosition& Pos)
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — []
705 Возвращает Pos.OutputValue
```

<a id="sym-168026"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0402

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 706 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0402(const FKeyPosition& Pos)
```

Лямбда AST · строки 706–706

```
706 Захват лямбды — []
706 Возвращает Pos.OutputValue
```

<a id="sym-168027"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0502

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 712 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0502(const FKeyPosition& Pos)
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — []
712 Возвращает Pos.InputValue
```

<a id="sym-168028"></a>

## FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0602

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.cpp, строка 718 · function

```
FCurveEditorMultiScaleTool::GetPivot::__anon513d675c0602(const FKeyPosition& Pos)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — []
718 Возвращает Pos.InputValue
```

<a id="sym-168029"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EMultiScaleAnchorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-168030"></a>

## FCurveEditorMultiScaleWidget::FCurveEditorMultiScaleWidget

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 41 · function

```
FCurveEditorMultiScaleWidget::FCurveEditorMultiScaleWidget()
```

AST · строки 41–45

```
43 Записывает в SelectedAnchorFlags значение EMultiScaleAnchorFlags::None
44 Записывает в Visible значение false
```

<a id="sym-168031"></a>

## FCurveEditorMultiScaleWidget::MakeGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 50 · function

```
FGeometry FCurveEditorMultiScaleWidget::MakeGeometry(const FGeometry & InWidgetGeometry) const
```

AST · строки 50–53

```
52 Возвращает InWidgetGeometry.MakeChild(Size, FSlateLayoutTransform(Position))
```

<a id="sym-168032"></a>

## FCurveEditorMultiScaleWidget::GetAnchorFlagsForMousePosition

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 55 · prototype

```
EMultiScaleAnchorFlags FCurveEditorMultiScaleWidget::GetAnchorFlagsForMousePosition(const FGeometry & InWidgetGeometry,float InUIXScaleFactor,float InUIYScaleFactor,const FVector2D & InMouseScreenPosition) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167998)

<a id="sym-168033"></a>

## FCurveEditorMultiScaleWidget::GetXSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 57 · prototype

```
void FCurveEditorMultiScaleWidget::GetXSidebarGeometry(const FGeometry & InWidgetGeometry,const FGeometry & InViewGeometry,bool bInSelected,FGeometry & OutSidebar) const
```

[Разбор связанной реализации](symbols-0168.md#sym-167999)

<a id="sym-168034"></a>

## FCurveEditorMultiScaleWidget::GetYSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 58 · prototype

```
void FCurveEditorMultiScaleWidget::GetYSidebarGeometry(const FGeometry & InWidgetGeometry,const FGeometry & InViewGeometry,bool bInSelected,FGeometry & OutSidebar) const
```

[Разбор связанной реализации](symbols-0168.md#sym-168000)

<a id="sym-168035"></a>

## FCurveEditorMultiScaleWidget::GetXSliderGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 60 · prototype

```
void FCurveEditorMultiScaleWidget::GetXSliderGeometry(const FGeometry & InWidgetGeometry,float InUIScaleFactor,FGeometry & OutSlider) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168001)

<a id="sym-168036"></a>

## FCurveEditorMultiScaleWidget::GetYSliderGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 61 · prototype

```
void FCurveEditorMultiScaleWidget::GetYSliderGeometry(const FGeometry & InWidgetGeometry,float InUIScaleFactor,FGeometry & OutSlider) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168002)

<a id="sym-168037"></a>

## FCurveEditorMultiScaleTool::FCurveEditorMultiScaleTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 95 · function

```
FCurveEditorMultiScaleTool::FCurveEditorMultiScaleTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 95–101

```
96 Инициализирует — : WeakCurveEditor(InCurveEditor)
98 Записывает в ToolOptions.XScale значение ToolOptions.YScale = 1.f
99 Записывает в ToolOptions.PivotType значение EMultiScalePivotType::BoundCenter
100 Записывает в ToolOptionsOnScope значение MakeShared<FStructOnScope>(FMultiScaleToolOptions::StaticStruct(), (uint8*)&ToolOptions)
```

<a id="sym-168038"></a>

## FCurveEditorMultiScaleTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 104 · prototype

```
void FCurveEditorMultiScaleTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168003)

Комментарий исходника

```
ICurveEditorToolExtension
```

<a id="sym-168039"></a>

## FCurveEditorMultiScaleTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 105 · prototype

```
void FCurveEditorMultiScaleTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0169.md#sym-168004)

<a id="sym-168040"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 106 · prototype

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168005)

<a id="sym-168041"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 107 · prototype

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168006)

<a id="sym-168042"></a>

## FCurveEditorMultiScaleTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 108 · prototype

```
FReply FCurveEditorMultiScaleTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168007)

<a id="sym-168043"></a>

## FCurveEditorMultiScaleTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 109 · prototype

```
FReply FCurveEditorMultiScaleTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168008)

<a id="sym-168044"></a>

## FCurveEditorMultiScaleTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 110 · prototype

```
void FCurveEditorMultiScaleTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168009)

<a id="sym-168045"></a>

## FCurveEditorMultiScaleTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 111 · function

```
void FCurveEditorMultiScaleTool::OnToolActivated()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-168046"></a>

## FCurveEditorMultiScaleTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 112 · function

```
void FCurveEditorMultiScaleTool::OnToolDeactivated()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-168047"></a>

## FCurveEditorMultiScaleTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 113 · prototype

```
void FCurveEditorMultiScaleTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168010)

<a id="sym-168048"></a>

## FCurveEditorMultiScaleTool::GetToolOptions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 115 · function

```
TSharedPtr<FStructOnScope> FCurveEditorMultiScaleTool::GetToolOptions() const
```

AST · строки 115–115

```
115 Возвращает ToolOptionsOnScope
```

<a id="sym-168049"></a>

## FCurveEditorMultiScaleTool::OnToolOptionsUpdated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 116 · prototype

```
void FCurveEditorMultiScaleTool::OnToolOptionsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168011)

<a id="sym-168050"></a>

## FCurveEditorMultiScaleTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 117 · prototype

```
FText FCurveEditorMultiScaleTool::GetLabel() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168012)

<a id="sym-168051"></a>

## FCurveEditorMultiScaleTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 118 · prototype

```
FText FCurveEditorMultiScaleTool::GetDescription() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168013)

<a id="sym-168052"></a>

## FCurveEditorMultiScaleTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 119 · prototype

```
FSlateIcon FCurveEditorMultiScaleTool::GetIcon() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168014)

<a id="sym-168053"></a>

## FCurveEditorMultiScaleTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 123 · prototype

```
void FCurveEditorMultiScaleTool::OnDragStart()
```

[Разбор связанной реализации](symbols-0169.md#sym-168015)

<a id="sym-168054"></a>

## FCurveEditorMultiScaleTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 124 · prototype

```
void FCurveEditorMultiScaleTool::OnDrag(const FPointerEvent & InMouseEvent,const FVector2D & InMousePosition)
```

[Разбор связанной реализации](symbols-0169.md#sym-168016)

<a id="sym-168055"></a>

## FCurveEditorMultiScaleTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 125 · prototype

```
void FCurveEditorMultiScaleTool::OnDragEnd()
```

[Разбор связанной реализации](symbols-0169.md#sym-168017)

<a id="sym-168056"></a>

## FCurveEditorMultiScaleTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 126 · prototype

```
void FCurveEditorMultiScaleTool::StopDragIfPossible()
```

[Разбор связанной реализации](symbols-0169.md#sym-168018)

<a id="sym-168057"></a>

## FCurveEditorMultiScaleTool::UpdateBoundingBox

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 127 · prototype

```
void FCurveEditorMultiScaleTool::UpdateBoundingBox()
```

[Разбор связанной реализации](symbols-0169.md#sym-168019)

<a id="sym-168058"></a>

## FCurveEditorMultiScaleTool::ScaleUnique

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 129 · prototype

```
void FCurveEditorMultiScaleTool::ScaleUnique(const FVector2D & InChangeAmount,const bool bInAffectsX,const bool bInAffectsY)
```

[Разбор связанной реализации](symbols-0169.md#sym-168020)

<a id="sym-168059"></a>

## FCurveEditorMultiScaleTool::ApplyLastKeyPositions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 139 · prototype

```
void FCurveEditorMultiScaleTool::ApplyLastKeyPositions()
```

[Разбор связанной реализации](symbols-0169.md#sym-168021)

Комментарий исходника

```
Calls SetKeyPositions with FKeyData::LastDraggedKeyPositions and EPropertyChangeType::ValueSet tro trigger any final operations.

Some FCurveModels, such as Sequencer's FCurveChannelModel, perform special operations with EPropertyChangeType::ValueSet, e.g. cleansing of
stacked values.

Called at end of drag.
```

<a id="sym-168060"></a>

## FCurveEditorMultiScaleTool::FKeyData::FKeyData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 157 · function

```
FCurveEditorMultiScaleTool::FKeyData::FKeyData(FCurveModelID InCurveID)
```

AST · строки 157–159

```
158 Инициализирует — : CurveID(InCurveID)
159 Пустое тело функции.
```

<a id="sym-168061"></a>

## FCurveEditorMultiScaleTool::GetPivot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorMultiScaleTool.h, строка 185 · prototype

```
FVector2D FCurveEditorMultiScaleTool::GetPivot(FCurveModel * InCurve,const TArray<FKeyPosition> & InKeyPositions) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168022)

<a id="sym-168062"></a>

## FCurveEditorTransformWidget::GetSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 35 · function

```
void FCurveEditorTransformWidget::GetSidebarGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutLeft,FGeometry & OutRight,FGeometry & OutTop,FGeometry & OutBottom) const
```

AST · строки 35–46

```
37 Объявляет — const FVector2D SidebarSize = FVector2D(CurveEditorTransformTool::EdgeAnchorWidth, InWidgetGeometry.GetLocalSize().Y - CurveEditorTransformTool::EdgeAnchorWidth);
38 Объявляет — const FVector2D SidebarSizeOffset = FVector2D(CurveEditorTransformTool::EdgeAnchorWidth / 2.f, 0.f);
39 Объявляет — const FVector2D TopbarSize = FVector2D(InWidgetGeometry.GetLocalSize().X - CurveEditorTransformTool::EdgeAnchorWidth, CurveEditorTransformTool::EdgeAnchorWidth);
40 Объявляет — const FVector2D TopbarSizeOffset = FVector2D(0.f, CurveEditorTransformTool::EdgeAnchorWidth / 2.f);
42 Записывает в OutLeft значение InWidgetGeometry.MakeChild(SidebarSize, FSlateLayoutTransform(FVector2D(0, CurveEditorTransformTool::EdgeAnchorWidth / 2.f) - SidebarSizeOffset))
43 Записывает в OutRight значение InWidgetGeometry.MakeChild(SidebarSize, FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize().X, CurveEditorTransformTool::EdgeAnchorWidth / 2.f) - SidebarSizeOffset))
44 Записывает в OutTop значение InWidgetGeometry.MakeChild(TopbarSize, FSlateLayoutTransform(FVector2D(CurveEditorTransformTool::EdgeAnchorWidth / 2.f, 0) - TopbarSizeOffset))
45 Записывает в OutBottom значение InWidgetGeometry.MakeChild(TopbarSize, FSlateLayoutTransform(FVector2D(CurveEditorTransformTool::EdgeAnchorWidth / 2.f, InWidgetGeometry.GetLocalSize().Y) - TopbarSizeOffset))
```

<a id="sym-168063"></a>

## FCurveEditorTransformWidget::GetCornerGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 48 · function

```
void FCurveEditorTransformWidget::GetCornerGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutTopLeft,FGeometry & OutTopRight,FGeometry & OutBottomLeft,FGeometry & OutBottomRight) const
```

AST · строки 48–62

```
50 Объявляет — const FVector2D CornerSize = FVector2D(CurveEditorTransformTool::EdgeAnchorWidth, CurveEditorTransformTool::EdgeAnchorWidth);
51 Объявляет — const FVector2D HalfSizeOffset = FVector2D(CornerSize / 2.f);
53 Объявляет — FSlateLayoutTransform TopLeftPosition = FSlateLayoutTransform(FVector2D(0, 0) - HalfSizeOffset);
54 Объявляет — FSlateLayoutTransform TopRightPosition = FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize().X, 0) - HalfSizeOffset);
55 Объявляет — FSlateLayoutTransform BottomLeftPosition = FSlateLayoutTransform(FVector2D(0, InWidgetGeometry.GetLocalSize().Y) - HalfSizeOffset);
56 Объявляет — FSlateLayoutTransform BottomRightPosition = FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize()) - HalfSizeOffset);
58 Записывает в OutTopLeft значение InWidgetGeometry.MakeChild(CornerSize, TopLeftPosition)
59 Записывает в OutTopRight значение InWidgetGeometry.MakeChild(CornerSize, TopRightPosition)
60 Записывает в OutBottomLeft значение InWidgetGeometry.MakeChild(CornerSize, BottomLeftPosition)
61 Записывает в OutBottomRight значение InWidgetGeometry.MakeChild(CornerSize, BottomRightPosition)
```

<a id="sym-168064"></a>

## FCurveEditorTransformWidget::GetCenterGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 64 · function

```
void FCurveEditorTransformWidget::GetCenterGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutCenter) const
```

AST · строки 64–70

```
66 Объявляет — const FVector2D CenterSize = InWidgetGeometry.GetLocalSize() - FVector2D(CurveEditorTransformTool::EdgeAnchorWidth, CurveEditorTransformTool::EdgeAnchorWidth);
67 Объявляет — const FVector2D CenterOffset = FVector2D(CurveEditorTransformTool::EdgeAnchorWidth / 2.f, CurveEditorTransformTool::EdgeAnchorWidth / 2.f);
69 Записывает в OutCenter значение InWidgetGeometry.MakeChild(CenterSize, FSlateLayoutTransform(CenterOffset))
```

<a id="sym-168065"></a>

## FCurveEditorTransformWidget::GetFalloffGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 72 · function

```
void FCurveEditorTransformWidget::GetFalloffGeometry(const FGeometry & InWidgetGeometry,float FalloffHeight,float FalloffWidth,FGeometry & OutTopLeft,FGeometry & OutTopRight,FGeometry & OutLeft,FGeometry & OutRight) const
```

AST · строки 72–87

```
74 Объявляет — const FVector2D CornerSize = FVector2D(CurveEditorTransformTool::SoftSelectAnchorWidth, CurveEditorTransformTool::SoftSelectAnchorWidth);
75 Объявляет — const FVector2D HalfSizeOffset = FVector2D(CornerSize / 2.f);
76 Объявляет — const float HeightDiff = InWidgetGeometry.GetLocalSize().Y * FalloffHeight;
77 Объявляет — const float WidthDiff = InWidgetGeometry.GetLocalSize().X * 0.5f * FalloffWidth;
78 Объявляет — FSlateLayoutTransform TopLeftPosition = FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize().X * 0.5f - WidthDiff, 0) - HalfSizeOffset);
79 Объявляет — FSlateLayoutTransform TopRightPosition = FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize().X * 0.5f + WidthDiff, 0) - HalfSizeOffset);
80 Объявляет — FSlateLayoutTransform BottomLeftPosition = FSlateLayoutTransform(FVector2D(0, InWidgetGeometry.GetLocalSize().Y - HeightDiff) - HalfSizeOffset);
81 Объявляет — FSlateLayoutTransform BottomRightPosition = FSlateLayoutTransform(FVector2D(InWidgetGeometry.GetLocalSize().X, InWidgetGeometry.GetLocalSize().Y - HeightDiff) - HalfSizeOffset);
83 Записывает в OutTopLeft значение InWidgetGeometry.MakeChild(CornerSize, TopLeftPosition)
84 Записывает в OutTopRight значение InWidgetGeometry.MakeChild(CornerSize, TopRightPosition)
85 Записывает в OutLeft значение InWidgetGeometry.MakeChild(CornerSize, BottomLeftPosition)
86 Записывает в OutRight значение InWidgetGeometry.MakeChild(CornerSize, BottomRightPosition)
```

<a id="sym-168066"></a>

## FCurveEditorTransformWidget::GetScaleCenterGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 89 · function

```
void FCurveEditorTransformWidget::GetScaleCenterGeometry(const FGeometry & InWidgetGeometry,FVector2D ScaleCenter,FGeometry & OutScaleCenterGeometry) const
```

AST · строки 89–94

```
91 Объявляет — const FVector2D CenterSize = FVector2D(CurveEditorTransformTool::ScaleCenterRadius * 2.f, CurveEditorTransformTool::ScaleCenterRadius * 2.f);
92 Объявляет — const FVector2D CenterOffset = (InWidgetGeometry.GetLocalSize() * .5f) + (BoundsSize * (ScaleCenter - 0.5f)) - (CenterSize * .5f);
93 Записывает в OutScaleCenterGeometry значение InWidgetGeometry.MakeChild(CenterSize, FSlateLayoutTransform(CenterOffset))
```

<a id="sym-168067"></a>

## FCurveEditorTransformWidget::GetCenterIndicatorGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 96 · function

```
void FCurveEditorTransformWidget::GetCenterIndicatorGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutCenterIndicatorGeometry) const
```

AST · строки 96–101

```
98 Объявляет — const FVector2D IndicatorSize = FVector2D(CurveEditorTransformTool::ScaleCenterRadius * 2.f, CurveEditorTransformTool::ScaleCenterRadius * 2.f);
99 Объявляет — const FVector2D IndicatorOffset = (InWidgetGeometry.GetLocalSize() * .5f) - (IndicatorSize * 0.5f);
100 Записывает в OutCenterIndicatorGeometry значение InWidgetGeometry.MakeChild(IndicatorSize, FSlateLayoutTransform(IndicatorOffset))
```

<a id="sym-168068"></a>

## FCurveEditorTransformWidget::GetAnchorFlagsForMousePosition

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 103 · function

```
ECurveEditorAnchorFlags FCurveEditorTransformWidget::GetAnchorFlagsForMousePosition(const FGeometry & InWidgetGeometry,float FalloffHeight,float FalloffWidth,const FVector2D & RelativeScaleCenter,const FVector2D & InMouseScreenPosition) const
```

AST · строки 103–197

```
107 Объявляет — ECurveEditorAnchorFlags OutFlags = ECurveEditorAnchorFlags::None;
110 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
112   Объявляет — FGeometry TopLeftFalloffGeometry, TopRightFalloffGeometry, LeftFalloffGeometry, RightFalloffGeometry;
113   Вызывает GetFalloffGeometry(InWidgetGeometry, FalloffHeight, FalloffWidth, TopLeftFalloffGeometry, TopRightFalloffGeometry, LeftFalloffGeometry, RightFalloffGeometry)
115   Если (TopLeftFalloffGeometry.IsUnderLocation(InMouseScreenPosition))
117     Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::FalloffTopLeft
119   Если (TopRightFalloffGeometry.IsUnderLocation(InMouseScreenPosition))
121     Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::FalloffTopRight
123   Если (LeftFalloffGeometry.IsUnderLocation(InMouseScreenPosition))
125     Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::FalloffLeft
127   Если (RightFalloffGeometry.IsUnderLocation(InMouseScreenPosition))
129     Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::FalloffRight
131   Если (OutFlags != ECurveEditorAnchorFlags::None)
133     Возвращает OutFlags
137 Объявляет — FGeometry ScaleCenterGeometry;
138 Вызывает GetScaleCenterGeometry(InWidgetGeometry, RelativeScaleCenter, ScaleCenterGeometry)
140 Если (ScaleCenterGeometry.IsUnderLocation(InMouseScreenPosition))
142   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::ScaleCenter
145 Объявляет — FGeometry LeftSidebarGeometry, RightSidebarGeometry, TopSidebarGeometry, BottomSidebarGeometry;
146 Объявляет — FGeometry TopLeftCornerGeometry, TopRightCornerGeometry, BottomLeftCornerGeometry, BottomRightCornerGeometry;
148 Вызывает GetSidebarGeometry(InWidgetGeometry, LeftSidebarGeometry, RightSidebarGeometry, TopSidebarGeometry, BottomSidebarGeometry)
149 Вызывает GetCornerGeometry(InWidgetGeometry, TopLeftCornerGeometry, TopRightCornerGeometry, BottomLeftCornerGeometry, BottomRightCornerGeometry)
153 Объявляет — FGeometry CenterGeometry;
154 Вызывает GetCenterGeometry(InWidgetGeometry, CenterGeometry)
156 Если (CenterGeometry.IsUnderLocation(InMouseScreenPosition))
158   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Center
162 Если (LeftSidebarGeometry.IsUnderLocation(InMouseScreenPosition))
164   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Left
166 Если (RightSidebarGeometry.IsUnderLocation(InMouseScreenPosition))
168   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Right
170 Если (TopSidebarGeometry.IsUnderLocation(InMouseScreenPosition))
172   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Top
174 Если (BottomSidebarGeometry.IsUnderLocation(InMouseScreenPosition))
176   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Bottom
179 Если (TopLeftCornerGeometry.IsUnderLocation(InMouseScreenPosition))
181   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Top | ECurveEditorAnchorFlags::Left
183 Если (TopRightCornerGeometry.IsUnderLocation(InMouseScreenPosition))
185   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Top | ECurveEditorAnchorFlags::Right
187 Если (BottomLeftCornerGeometry.IsUnderLocation(InMouseScreenPosition))
189   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Bottom | ECurveEditorAnchorFlags::Left
191 Если (BottomRightCornerGeometry.IsUnderLocation(InMouseScreenPosition))
193   Обновляет OutFlags операцией |= с ECurveEditorAnchorFlags::Bottom | ECurveEditorAnchorFlags::Right
196 Возвращает OutFlags
```

<a id="sym-168069"></a>

## FCurveEditorTransformTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 199 · function

```
void FCurveEditorTransformTool::OnToolActivated()
```

Передаёт управление UpdateToolOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–203

```
202 Вызывает UpdateToolOptions()
```

<a id="sym-168070"></a>

## FCurveEditorTransformTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 205 · function

```
void FCurveEditorTransformTool::OnToolDeactivated()
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-168071"></a>

## FCurveEditorTransformTool::UpdateMarqueeBoundingBox

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 210 · function

```
void FCurveEditorTransformTool::UpdateMarqueeBoundingBox()
```

AST · строки 210–305

```
212 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
213 Если (!CurveEditor.IsValid())
215   Завершает вызов без значения
220 Объявляет — TOptional<FVector2D> MinValue;
221 Объявляет — TOptional<FVector2D> MaxValue;
223 Объявляет — FSlateLayoutTransform AbsoluteToContainer = CurveEditor->GetPanel()->GetViewContainerGeometry().GetAccumulatedLayoutTransform();
225 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectedKeySet = CurveEditor->GetSelection().GetAll();
226 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectedKeySet)
228   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(Pair.Key);
229   Если (!View)
231     Переходит к следующей итерации — continue;
236   Если (View->GetCachedGeometry().GetLocalSize() == FVector2D::ZeroVector)
238     Переходит к следующей итерации — continue;
241   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(Pair.Key);
242   Вызывает check(CurveModel)
244   Объявляет — TArrayView<const FKeyHandle> KeyHandles = Pair.Value.AsArray();
246   Объявляет — TArray<FKeyPosition> KeyPositions;
247   Вызывает KeyPositions.SetNumUninitialized(KeyHandles.Num())
248   Вызывает CurveModel->GetKeyPositions(KeyHandles, KeyPositions)
250   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(Pair.Key);
251   Объявляет — FSlateLayoutTransform InnerToOuterTransform = Concatenate(View->GetCachedGeometry().GetAccumulatedLayoutTransform(), AbsoluteToContainer.Inverse());
253   Цикл — for (int32 i = 0; i < KeyPositions.Num(); i++)
255     Объявляет — const FVector2D ViewSpaceLocation = FVector2D(CurveSpace.SecondsToScreen(KeyPositions[i].InputValue), CurveSpace.ValueToScreen(KeyPositions[i].OutputValue));
256     Объявляет — const FVector2D PanelSpaceLocation = InnerToOuterTransform.TransformPoint(ViewSpaceLocation);
258     Если (!MinValue.IsSet())
260       Записывает в MinValue значение PanelSpaceLocation
263     Если (!MaxValue.IsSet())
265       Записывает в MaxValue значение PanelSpaceLocation
268     Записывает в MinValue значение FVector2D::Min(MinValue.GetValue(), PanelSpaceLocation)
269     Записывает в MaxValue значение FVector2D::Max(MaxValue.GetValue(), PanelSpaceLocation)
273 Если (MinValue.IsSet() && MaxValue.IsSet())
275   Объявляет — FVector2D MarqueeSize = MaxValue.GetValue() - MinValue.GetValue();
276   Объявляет — FVector2D Offset = FVector2D::ZeroVector;
278   Записывает в TransformWidget.BoundsSize значение MarqueeSize
279   Записывает в TransformWidget.BoundsPosition значение MinValue.GetValue()
282   Если (MarqueeSize.X < 8.f)
284     Записывает в MarqueeSize.X значение 30
285     Записывает в Offset.X значение MarqueeSize.X / 2.f
287   Если (MarqueeSize.Y < 8.f)
289     Записывает в MarqueeSize.Y значение 30
290     Записывает в Offset.Y значение MarqueeSize.Y / 2.f
293   Записывает в TransformWidget.Visible значение true
294   Записывает в TransformWidget.Size значение MarqueeSize
295   Записывает в TransformWidget.Position значение MinValue.GetValue() - Offset
297 Иначе
301   Записывает в TransformWidget.Visible значение false
302   Записывает в TransformWidget.Size значение FVector2D::ZeroVector
303   Записывает в TransformWidget.Position значение FVector2D::ZeroVector
```

<a id="sym-168072"></a>

## FCurveEditorTransformTool::UpdateToolOptions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 307 · function

```
void FCurveEditorTransformTool::UpdateToolOptions()
```

AST · строки 307–342

```
309 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
310 Если (CurveEditor.IsValid())
312   Объявляет — const FFrameRate DisplayRate = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetDisplayRate() : FFrameRate();
313   Объявляет — const FFrameRate TickResolution = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetTickResolution() : FFrameRate();
315   Объявляет — TArray<FCurveModelID> CurveKeys;
316   Вызывает CurveEditor->GetSelection().GetAll().GetKeys(CurveKeys)
317   Если (CurveKeys.Num() < 1)
319     Завершает вызов без значения
321   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(CurveKeys[0]);
322   Если (!View)
324     Завершает вызов без значения
326   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveKeys[0]);
328   Объявляет — const double LeftBoundSeconds = CurveSpace.ScreenToSeconds(TransformWidget.BoundsPosition.X);
329   Объявляет — const double RightBoundSeconds = CurveSpace.ScreenToSeconds(TransformWidget.BoundsPosition.X + TransformWidget.BoundsSize.X);
331   Записывает в ToolOptions.LeftBound значение FFrameRate::TransformTime(DisplayRate.AsFrameNumber(LeftBoundSeconds), DisplayRate, TickResolution).CeilToFrame()
332   Записывает в ToolOptions.RightBound значение FFrameRate::TransformTime(DisplayRate.AsFrameNumber(RightBoundSeconds), DisplayRate, TickResolution).CeilToFrame()
334   Записывает в ToolOptions.UpperBound значение CurveSpace.ScreenToValue(TransformWidget.BoundsPosition.Y)
335   Записывает в ToolOptions.LowerBound значение CurveSpace.ScreenToValue(TransformWidget.BoundsPosition.Y + TransformWidget.BoundsSize.Y)
337   Объявляет — const double ScaleCenterXSeconds = CurveSpace.ScreenToSeconds(TransformWidget.BoundsPosition.X + TransformWidget.BoundsSize.X * DisplayRelativeScaleCenter.X);
339   Записывает в ToolOptions.ScaleCenterX значение FFrameRate::TransformTime(DisplayRate.AsFrameNumber(ScaleCenterXSeconds), DisplayRate, TickResolution).CeilToFrame()
340   Записывает в ToolOptions.ScaleCenterY значение CurveSpace.ScreenToValue(TransformWidget.BoundsPosition.Y + TransformWidget.BoundsSize.Y * DisplayRelativeScaleCenter.Y)
```

<a id="sym-168073"></a>

## FCurveEditorTransformTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 344 · function

```
FReply FCurveEditorTransformTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 344–360

```
346 Вызывает DelayedDrag.Reset()
347 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
349   Объявляет — FGeometry WidgetGeo = TransformWidget.MakeGeometry(MyGeometry);
350   Объявляет — ECurveEditorAnchorFlags HitWidgetFlags = TransformWidget.GetAnchorFlagsForMousePosition(WidgetGeo, FalloffHeight, FalloffWidth, RelativeScaleCenter, MouseEvent.GetScreenSpacePosition());
351   Если (HitWidgetFlags != ECurveEditorAnchorFlags::None)
354     Записывает в DelayedDrag значение FDelayedDrag(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), MouseEvent.GetEffectingButton())
356     Возвращает FReply::Handled().PreventThrottling()
359 Возвращает FReply::Unhandled()
```

<a id="sym-168074"></a>

## FCurveEditorTransformTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 362 · function

```
FReply FCurveEditorTransformTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 362–404

```
364 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
365 Если (!CurveEditor)
367   Возвращает FReply::Unhandled()
371 Если (!DelayedDrag.IsSet())
373   Объявляет — FGeometry WidgetGeo = TransformWidget.MakeGeometry(MyGeometry);
374   Объявляет — ECurveEditorAnchorFlags HitWidgetFlags = TransformWidget.GetAnchorFlagsForMousePosition(WidgetGeo, FalloffHeight, FalloffWidth, RelativeScaleCenter, MouseEvent.GetScreenSpacePosition());
375   Если (CurveEditor->GetSelection().Count() <= 1)
377     Обновляет HitWidgetFlags операцией ^= с ECurveEditorAnchorFlags::ScaleCenter
379   Записывает в TransformWidget.DisplayAnchorFlags значение TransformWidget.SelectedAnchorFlags = HitWidgetFlags
382 Если (DelayedDrag.IsSet())
384   Объявляет — FReply Reply = FReply::Handled();
386   Если (DelayedDrag->IsDragging())
388     Объявляет — const FVector2D LocalMousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
389     Вызывает OnDrag(MouseEvent, LocalMousePosition)
391   Иначе
391     Если (DelayedDrag->AttemptDragStart(MouseEvent))
393       Записывает в LastMousePosition значение InitialMousePosition = MouseEvent.GetScreenSpacePosition()
394       Вызывает OnDragStart()
397       Вызывает Reply.CaptureMouse(OwningWidget)
400   Возвращает Reply
403 Возвращает FReply::Unhandled()
```

<a id="sym-168075"></a>

## FCurveEditorTransformTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 406 · function

```
FReply FCurveEditorTransformTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 406–423

```
408 Объявляет — FReply Reply = FReply::Handled();
409 Если (DelayedDrag.IsSet())
411   Если (DelayedDrag->IsDragging())
413     Вызывает OnDragEnd()
416     Вызывает Reply.ReleaseMouseCapture()
418   Вызывает DelayedDrag.Reset()
419   Возвращает Reply
422 Возвращает FReply::Unhandled()
```

<a id="sym-168076"></a>

## FCurveEditorTransformTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 425 · function

```
void FCurveEditorTransformTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление StopDragIfPossible без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 425–430

```
429 Вызывает StopDragIfPossible()
```

<a id="sym-168077"></a>

## FCurveEditorTransformTool::OnToolOptionsUpdated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 432 · function

```
void FCurveEditorTransformTool::OnToolOptionsUpdated(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 432–516

```
434 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
435 Если (!CurveEditor)
437   Завершает вызов без значения
441 Вызывает OnDragStart()
443 Объявляет — TArray<FCurveModelID> CurveKeys;
444 Вызывает CurveEditor->GetSelection().GetAll().GetKeys(CurveKeys)
445 Если (CurveKeys.Num() < 1)
447   Завершает вызов без значения
451 Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(CurveKeys[0]);
452 Если (!View)
454   Завершает вызов без значения
457 Объявляет — const FFrameRate DisplayRate = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetDisplayRate() : FFrameRate();
458 Объявляет — const FFrameRate TickResolution = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetTickResolution() : FFrameRate();
460 Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveKeys[0]);
462 Объявляет — FVector2D ScaleCenter = FVector2D(0.5f, 0.5f);
463 Объявляет — FVector2D ScaleDelta = FVector2D(0.0f, 0.0f);
464 Объявляет — bool bAffectsX = true, bAffectsY = true;
466 Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, LeftBound)))
468   Записывает в bAffectsY значение false
469   Записывает в ScaleCenter.X значение 1.0f
470   Объявляет — const double LeftBoundSeconds = DisplayRate.AsSeconds(FFrameRate::TransformTime(ToolOptions.LeftBound, TickResolution, DisplayRate));
471   Записывает в ScaleDelta.X значение -(CurveSpace.SecondsToScreen(LeftBoundSeconds) - TransformWidget.Position.X)
473 Иначе
473   Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, UpperBound)))
475     Записывает в bAffectsX значение false
476     Записывает в ScaleCenter.Y значение 1.0f
477     Записывает в ScaleDelta.Y значение -(CurveSpace.ValueToScreen(ToolOptions.UpperBound) - TransformWidget.Position.Y)
479   Иначе
479     Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, RightBound)))
481       Записывает в bAffectsY значение false
482       Записывает в ScaleCenter.X значение 0.0f
483       Объявляет — const double RightBoundSeconds = DisplayRate.AsSeconds(FFrameRate::TransformTime(ToolOptions.RightBound, TickResolution, DisplayRate));
484       Записывает в ScaleDelta.X значение CurveSpace.SecondsToScreen(RightBoundSeconds) - (TransformWidget.Position.X + TransformWidget.Size.X)
486     Иначе
486       Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, LowerBound)))
488         Записывает в bAffectsX значение false
489         Записывает в ScaleCenter.Y значение 0.0f
490         Записывает в ScaleDelta.Y значение CurveSpace.ValueToScreen(ToolOptions.LowerBound) - (TransformWidget.Position.Y + TransformWidget.Size.Y)
492       Иначе
492         Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, ScaleCenterX)))
494           Объявляет — const double ScaleCenterXSeconds = DisplayRate.AsSeconds(FFrameRate::TransformTime(ToolOptions.ScaleCenterX, TickResolution, DisplayRate));
495           Объявляет — const double ViewSpaceX = CurveSpace.SecondsToScreen(ScaleCenterXSeconds);
496           Объявляет — const double ViewSpaceXDelta = ViewSpaceX - TransformWidget.BoundsPosition.X;
497           Записывает в RelativeScaleCenter.X значение ViewSpaceXDelta / TransformWidget.BoundsSize.X
499         Иначе
499           Если (PropertyChangedEvent.GetMemberPropertyName().IsEqual(GET_MEMBER_NAME_CHECKED(FTransformToolOptions, ScaleCenterY)))
501             Объявляет — const double ViewSpaceY = CurveSpace.ValueToScreen(ToolOptions.ScaleCenterY);
502             Объявляет — const double ViewSpaceYDelta = ViewSpaceY - TransformWidget.BoundsPosition.Y;
503             Записывает в RelativeScaleCenter.Y значение ViewSpaceYDelta / TransformWidget.BoundsSize.Y
506 Записывает в DisplayRelativeScaleCenter значение RelativeScaleCenter
507 Объявляет — const FVector2D PanelSpaceCenter = TransformWidget.Position + (TransformWidget.Size * ScaleCenter);
508 Объявляет — const FVector2D ChangeAmount = (ScaleDelta / TransformWidget.Size);
510 Вызывает ScaleFrom(PanelSpaceCenter, ChangeAmount, false, bAffectsX, bAffectsY)
512 Вызывает UpdateMarqueeBoundingBox()
514 Вызывает TangentFlattener.Reset()
515 Вызывает ActiveTransaction.Reset()
```

<a id="sym-168078"></a>

## FCurveEditorTransformTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 518 · function

```
FText FCurveEditorTransformTool::GetLabel() const
```

AST · строки 518–521

```
520 Возвращает FCurveEditorToolCommands::Get().ActivateTransformTool->GetLabel()
```

<a id="sym-168079"></a>

## FCurveEditorTransformTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 523 · function

```
FText FCurveEditorTransformTool::GetDescription() const
```

AST · строки 523–526

```
525 Возвращает FCurveEditorToolCommands::Get().ActivateTransformTool->GetDescription()
```

<a id="sym-168080"></a>

## FCurveEditorTransformTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 528 · function

```
FSlateIcon FCurveEditorTransformTool::GetIcon() const
```

AST · строки 528–531

```
530 Возвращает FCurveEditorToolCommands::Get().ActivateTransformTool->GetIcon()
```

<a id="sym-168081"></a>

## FCurveEditorTransformTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 533 · function

```
void FCurveEditorTransformTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 533–538

```
536 Объявляет — FGeometry WidgetGeo = TransformWidget.MakeGeometry(AllottedGeometry);
537 Вызывает DrawMarqueeWidget(TransformWidget, Args, WidgetGeo, MyCullingRect, OutDrawElements, PaintOnLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-168082"></a>

## FCurveEditorTransformTool::DrawMarqueeWidget

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 540 · function

```
void FCurveEditorTransformTool::DrawMarqueeWidget(const FCurveEditorTransformWidget & InTransformWidget,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 InPaintOnLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

AST · строки 540–778

```
542 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
543 Если (!InTransformWidget.Visible || !CurveEditor)
545   Завершает вызов без значения
550 Объявляет — const bool bCenterHovered = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::Center) != ECurveEditorAnchorFlags::None;
551 Объявляет — const bool bScaleCenterNotShowing = ((InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::ScaleCenter) == ECurveEditorAnchorFlags::None || CurveEditor->GetSelection().Count() == 1);
552 Объявляет — const bool bFalloffOn = FSlateApplication::Get().GetModifierKeys().IsControlDown();
553 Объявляет — FLinearColor CenterHighlightColor = bCenterHovered && bScaleCenterNotShowing && !bFalloffOn ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
555 Объявляет — FGeometry CenterGeometry;
556 Вызывает InTransformWidget.GetCenterGeometry(InAllottedGeometry, CenterGeometry)
558 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, CenterGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, CenterHighlightColor)
559 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, InAllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
564 Объявляет — FLinearColor LeftEdgeHighlightColor = (InTransformWidget.DisplayAnchorFlags == ECurveEditorAnchorFlags::Left) ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
565 Объявляет — FLinearColor RightEdgeHighlightColor = (InTransformWidget.DisplayAnchorFlags == ECurveEditorAnchorFlags::Right) ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
566 Объявляет — FLinearColor TopEdgeHighlightColor = (InTransformWidget.DisplayAnchorFlags == ECurveEditorAnchorFlags::Top) ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
567 Объявляет — FLinearColor BottomEdgeHighlightColor = (InTransformWidget.DisplayAnchorFlags == ECurveEditorAnchorFlags::Bottom) ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
569 Объявляет — FGeometry LeftSidebarGeometry, RightSidebarGeometry, TopSidebarGeometry, BottomSidebarGeometry;
570 Вызывает InTransformWidget.GetSidebarGeometry(InAllottedGeometry, LeftSidebarGeometry, RightSidebarGeometry, TopSidebarGeometry, BottomSidebarGeometry)
573 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, LeftSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, LeftEdgeHighlightColor)
575 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, RightSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, RightEdgeHighlightColor)
577 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, TopSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, TopEdgeHighlightColor)
579 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, BottomSidebarGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, BottomEdgeHighlightColor)
582 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
585   Если (LeftSidebarGeometry.GetLocalSize().Y > CurveEditorTransformTool::ArrowThreshold)
588     Объявляет — const FVector2D ArrowBottom = FVector2D(-1.f * CurveEditorTransformTool::ArrowOffset, LeftSidebarGeometry.GetLocalSize().Y * (1.f - CurveEditorTransformTool::ArrowMargin));
589     Объявляет — const FVector2D ArrowTop = FVector2D(-1.f * CurveEditorTransformTool::ArrowOffset, LeftSidebarGeometry.GetLocalSize().Y * CurveEditorTransformTool::ArrowMargin);
590     Объявляет — const FVector2D ArrowMiddle = (ArrowBottom + ArrowTop) * .5f;
591     Объявляет — const FVector2D TopArrowDiagOffset = FVector2D(-1.f * CurveEditorTransformTool::ArrowDiagOffset, CurveEditorTransformTool::ArrowDiagOffset);
592     Объявляет — const FVector2D BottomArrowDiagOffset = FVector2D(-1.f * CurveEditorTransformTool::ArrowDiagOffset, -1.f * CurveEditorTransformTool::ArrowDiagOffset);
593     Объявляет — TArray<FVector2D> TopHalfArrow = { ArrowMiddle, ArrowTop, ArrowTop + TopArrowDiagOffset };
594     Объявляет — TArray<FVector2D> BottomHalfArrow = { ArrowMiddle, ArrowBottom, ArrowBottom + BottomArrowDiagOffset };
595     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, LeftSidebarGeometry.ToPaintGeometry(), TopHalfArrow)
596     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, LeftSidebarGeometry.ToPaintGeometry(), BottomHalfArrow)
599     Объявляет — const FVector2D ArrowBottom = FVector2D(CurveEditorTransformTool::ArrowOffset + CurveEditorTransformTool::ArrowExtraRightOffset, RightSidebarGeometry.GetLocalSize().Y * (1.f - CurveEditorTransformTool::ArrowMargin));
600     Объявляет — const FVector2D ArrowTop = FVector2D(CurveEditorTransformTool::ArrowOffset + CurveEditorTransformTool::ArrowExtraRightOffset, RightSidebarGeometry.GetLocalSize().Y * CurveEditorTransformTool::ArrowMargin);
601     Объявляет — const FVector2D ArrowMiddle = (ArrowBottom + ArrowTop) * .5f;
602     Объявляет — const FVector2D TopArrowDiagOffset = FVector2D(CurveEditorTransformTool::ArrowDiagOffset, CurveEditorTransformTool::ArrowDiagOffset);
603     Объявляет — const FVector2D BottomArrowDiagOffset = FVector2D(CurveEditorTransformTool::ArrowDiagOffset, -1.f * CurveEditorTransformTool::ArrowDiagOffset);
604     Объявляет — TArray<FVector2D> TopHalfArrow = { ArrowMiddle, ArrowTop, ArrowTop + TopArrowDiagOffset };
605     Объявляет — TArray<FVector2D> BottomHalfArrow = { ArrowMiddle, ArrowBottom, ArrowBottom + BottomArrowDiagOffset };
606     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, RightSidebarGeometry.ToPaintGeometry(), TopHalfArrow)
607     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, RightSidebarGeometry.ToPaintGeometry(), BottomHalfArrow)
612   Если (TopSidebarGeometry.GetLocalSize().X > CurveEditorTransformTool::ArrowThreshold)
614     Объявляет — const FVector2D ArrowLeft = FVector2D(TopSidebarGeometry.GetLocalSize().X * CurveEditorTransformTool::ArrowMargin * -1.f, -1.f * CurveEditorTransformTool::ArrowOffset - CurveEditorTransformTool::ArrowExtraTopOffset);
615     Объявляет — const FVector2D ArrowRight = FVector2D(TopSidebarGeometry.GetLocalSize().X * (1.f - CurveEditorTransformTool::ArrowMargin) * -1.f, -1.f * CurveEditorTransformTool::ArrowOffset - CurveEditorTransformTool::ArrowExtraTopOffset);
616     Объявляет — const FVector2D ArrowMiddle = (ArrowLeft + ArrowRight) * .5f;
617     Объявляет — const FVector2D LeftArrowDiagOffset = FVector2D( -1.f * CurveEditorTransformTool::ArrowDiagOffset, -1.f * CurveEditorTransformTool::ArrowDiagOffset);
618     Объявляет — const FVector2D RightArrowDiagOffset = FVector2D(CurveEditorTransformTool::ArrowDiagOffset, -1.f * CurveEditorTransformTool::ArrowDiagOffset);
619     Объявляет — TArray<FVector2D> LeftHalfArrow = { ArrowMiddle, ArrowLeft, ArrowLeft + LeftArrowDiagOffset };
620     Объявляет — TArray<FVector2D> RightHalfArrow = { ArrowMiddle, ArrowRight, ArrowRight + RightArrowDiagOffset };
621     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, RightSidebarGeometry.ToPaintGeometry(), LeftHalfArrow)
622     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, InPaintOnLayerId, RightSidebarGeometry.ToPaintGeometry(), RightHalfArrow)
627 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
629   Объявляет — FGeometry TopLeftFalloffGeometry, TopRightFalloffGeometry, LeftFalloffGeometry, RightFalloffGeometry;
630   Вызывает InTransformWidget.GetFalloffGeometry(InAllottedGeometry, FalloffHeight, FalloffWidth, TopLeftFalloffGeometry, TopRightFalloffGeometry, LeftFalloffGeometry, RightFalloffGeometry)
632   Объявляет — const bool bTopLeft = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffTopLeft) != ECurveEditorAnchorFlags::None || (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffTopRight) != ECurveEditorAnchorFlags::None;
634   Объявляет — const bool bTopRight = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffTopLeft) != ECurveEditorAnchorFlags::None || (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffTopRight) != ECurveEditorAnchorFlags::None;
636   Объявляет — const bool bBottomLeft = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffLeft) != ECurveEditorAnchorFlags::None || (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffRight) != ECurveEditorAnchorFlags::None;
638   Объявляет — const bool bBottomRight = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffLeft) != ECurveEditorAnchorFlags::None || (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::FalloffRight) != ECurveEditorAnchorFlags::None;
641   Объявляет — FLinearColor TopLeftHighlightColor = bTopLeft ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
642   Объявляет — FLinearColor TopRightHighlightColor = bTopRight ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
643   Объявляет — FLinearColor BottomLeftHighlightColor = bBottomLeft ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
644   Объявляет — FLinearColor BottomRightHighlightColor = bBottomRight ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
646   Объявляет — const float Rotate = FMath::DegreesToRadians(45.f);
648   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, TopLeftFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, Rotate, TOptional<FVector2D>(), FSlateDrawElement::RelativeToElement, TopLeftHighlightColor)
650   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, TopLeftFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::None, Rotate)
652   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, TopRightFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, Rotate, TOptional<FVector2D>(), FSlateDrawElement::RelativeToElement, TopRightHighlightColor)
654   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, TopRightFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::None, Rotate)
656   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, LeftFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, Rotate, TOptional<FVector2D>(), FSlateDrawElement::RelativeToElement, BottomLeftHighlightColor)
658   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, LeftFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::None, Rotate)
660   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, RightFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, Rotate, TOptional<FVector2D>(), FSlateDrawElement::RelativeToElement, BottomRightHighlightColor)
662   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, InPaintOnLayerId, RightFalloffGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::None, Rotate)
665   Объявляет — FGeometry GradientGeometry;
666   Вызывает InTransformWidget.GetCenterGeometry(InAllottedGeometry, GradientGeometry)
669   Объявляет — TArray<FSlateGradientStop> GradientStops;
670   Вызывает GradientStops.Reserve(CurveEditorTransformTool::FalloffGradientSampleSize * 2 + 1)
671   Объявляет — TArray<float> SampleVals;
672   Вызывает SampleVals.SetNumUninitialized(CurveEditorTransformTool::FalloffGradientSampleSize)
673   Цикл — for (int32 Index = 0; Index < CurveEditorTransformTool::FalloffGradientSampleSize; Index++)
675     Записывает в SampleVals[Index] значение .1f * (Index + 1)
678   Объявляет — TArray<float> InterpolatedSamples;
679   Вызывает InterpolatedSamples.Reserve(CurveEditorTransformTool::FalloffGradientSampleSize)
680   Вызывает Algo::Transform(SampleVals, InterpolatedSamples, [this] (float Val) { return FMath::Abs(ModifyWeightByInterpType(Val)); })
683   Цикл — for (int32 Index = 0; Index < CurveEditorTransformTool::FalloffGradientSampleSize; Index++)
685     Объявляет — FVector2D AnchorPos;
686     Записывает в AnchorPos.X значение (SampleVals[Index]) * (GradientGeometry.GetLocalSize().X * 0.5f * (1-FalloffWidth))
687     Записывает в AnchorPos.Y значение GradientGeometry.GetLocalSize().Y * 0.5f
689     Объявляет — FLinearColor StopColor = FLinearColor::Gray.CopyWithNewOpacity((FalloffHeight + (1 - FalloffHeight) * InterpolatedSamples[Index]) * CurveEditorTransformTool::MaxFalloffOpacity);
691     Вызывает GradientStops.Emplace(AnchorPos, StopColor)
693   Цикл — for (int32 Index = 0; Index < CurveEditorTransformTool::FalloffGradientSampleSize; Index++)
695     Объявляет — FVector2D AnchorPos;
696     Записывает в AnchorPos.X значение (((SampleVals[Index] - .1f) * (1 - FalloffWidth)) + (1 + FalloffWidth)) * (GradientGeometry.GetLocalSize().X * 0.5f)
697     Записывает в AnchorPos.Y значение GradientGeometry.GetLocalSize().Y
699     Объявляет — FLinearColor StopColor = FLinearColor::Gray.CopyWithNewOpacity( (FalloffHeight + (1 - FalloffHeight) * InterpolatedSamples[CurveEditorTransformTool::FalloffGradientSampleSize - Index - 1]) * CurveEditorTransformTool::MaxFalloffOpacity);
702     Вызывает GradientStops.Emplace(AnchorPos, StopColor)
705   Вызывает FSlateDrawElement::MakeGradient(OutDrawElements, InPaintOnLayerId, GradientGeometry.ToPaintGeometry(), GradientStops, Orient_Vertical)
708 Если (CurveEditor->GetSelection().Count() != 1)
710   Объявляет — FGeometry ScaleCenterGeometry;
711   Вызывает InTransformWidget.GetScaleCenterGeometry(InAllottedGeometry, DisplayRelativeScaleCenter, ScaleCenterGeometry)
713   Объявляет — const bool bScaleCenter = (InTransformWidget.DisplayAnchorFlags & ECurveEditorAnchorFlags::ScaleCenter) != ECurveEditorAnchorFlags::None;
715   Объявляет — FLinearColor ScaleCenterHighlightColor = bScaleCenter ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
716   Объявляет — const float HighlightThickness = 7.f;
719   Объявляет — const double TangentMul = 2.f;
720   Объявляет — FVector2D CircleOffset = FVector2D(CurveEditorTransformTool::ScaleCenterRadius, CurveEditorTransformTool::ScaleCenterRadius);
721   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, 1.f)
723   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, 1.f)
725   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, 1.f)
727   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, 1.f)
731   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, HighlightThickness, ESlateDrawEffect::None, ScaleCenterHighlightColor)
733   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, HighlightThickness, ESlateDrawEffect::None, ScaleCenterHighlightColor)
735   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(-CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, HighlightThickness, ESlateDrawEffect::None, ScaleCenterHighlightColor)
737   Вызывает FSlateDrawElement::MakeSpline(OutDrawElements, InPaintOnLayerId, ScaleCenterGeometry.ToPaintGeometry(), FVector2D(0.f, -CurveEditorTransformTool::ScaleCenterRadius) + CircleOffset, FVector2D(0.f, CurveEditorTransformTool::ScaleCenterRadius) * TangentMul, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) + CircleOffset, FVector2D(CurveEditorTransformTool::ScaleCenterRadius, 0.f) * TangentMul, HighlightThickness, ESlateDrawEffect::None, ScaleCenterHighlightColor)
740   Если (bScaleCenter)
742     Объявляет — FGeometry CenterIndicatorGeometry;
743     Вызывает InTransformWidget.GetCenterIndicatorGeometry(InAllottedGeometry, CenterIndicatorGeometry)
744     Объявляет — FLinearColor CenterIndicatorHighlightColor = FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha);
746     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, CenterIndicatorGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, CenterIndicatorHighlightColor)
752 Объявляет — FGeometry TopLeftCornerGeometry, TopRightCornerGeometry, BottomLeftCornerGeometry, BottomRightCornerGeometry;
753 Вызывает InTransformWidget.GetCornerGeometry(InAllottedGeometry, TopLeftCornerGeometry, TopRightCornerGeometry, BottomLeftCornerGeometry, BottomRightCornerGeometry)
755 Объявляет — const bool bTopLeft = InTransformWidget.DisplayAnchorFlags == (ECurveEditorAnchorFlags::Top | ECurveEditorAnchorFlags::Left );
756 Объявляет — const bool bTopRight = InTransformWidget.DisplayAnchorFlags == (ECurveEditorAnchorFlags::Top | ECurveEditorAnchorFlags::Right);
757 Объявляет — const bool bBottomLeft = InTransformWidget.DisplayAnchorFlags == (ECurveEditorAnchorFlags::Bottom | ECurveEditorAnchorFlags::Left );
758 Объявляет — const bool bBottomRight = InTransformWidget.DisplayAnchorFlags == (ECurveEditorAnchorFlags::Bottom | ECurveEditorAnchorFlags::Right);
760 Объявляет — FLinearColor TopLeftHighlightColor = bTopLeft ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
761 Объявляет — FLinearColor TopRightHighlightColor = bTopRight ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
762 Объявляет — FLinearColor BottomLeftHighlightColor = bBottomLeft ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
763 Объявляет — FLinearColor BottomRightHighlightColor = bBottomRight ? FLinearColor::White.CopyWithNewOpacity(CurveEditorTransformTool::EdgeHighlightAlpha) : FLinearColor::Transparent;
766 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, TopLeftCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, TopLeftHighlightColor)
767 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, TopLeftCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
769 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, TopRightCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, TopRightHighlightColor)
770 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, TopRightCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
772 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, BottomLeftCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, BottomLeftHighlightColor)
773 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, BottomLeftCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
775 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, BottomRightCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, BottomRightHighlightColor)
776 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, InPaintOnLayerId, BottomRightCornerGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")))
```

<a id="sym-168083"></a>

## FCurveEditorTransformTool::DrawMarqueeWidget::__anon9d35a4c50102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 680 · function

```
FCurveEditorTransformTool::DrawMarqueeWidget::__anon9d35a4c50102(float Val)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [this]
680 Возвращает FMath::Abs(ModifyWeightByInterpType(Val))
```

<a id="sym-168084"></a>

## FCurveEditorTransformTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 781 · function

```
void FCurveEditorTransformTool::OnDragStart()
```

AST · строки 781–844

```
783 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
784 Если (!CurveEditor)
786   Завершает вызов без значения
789 Объявляет — using namespace UE::CurveEditor;
790 Записывает в ActiveTransaction значение MakeUnique<FScopedCurveChange>( FCurvesSnapshotBuilder(CurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeysAndRemoveStackedKeys ).TrackSelectedCurves(), LOCTEXT("CurveEditorTransformToolTransaction", "Transform Key(s)") )
796 Вызывает TangentFlattener.Emplace(*CurveEditor)
798 Вызывает CurveEditor->SuppressBoundTransformUpdates(true)
801 Вызывает KeysByCurve.Reset()
802 Объявляет — bool bMinMaxIsSet = false;
804 Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
806   Объявляет — FCurveModelID CurveID = Pair.Key;
807   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(CurveID);
809   Если (ensureAlways(Curve))
811     Объявляет — TArrayView<const FKeyHandle> Handles = Pair.Value.AsArray();
813     Объявляет — FKeyData& KeyData = KeysByCurve.Emplace_GetRef(CurveID);
814     Записывает в KeyData.Handles значение TArray<FKeyHandle>(Handles.GetData(), Handles.Num())
816     Вызывает KeyData.StartKeyPositions.SetNumZeroed(KeyData.Handles.Num())
817     Вызывает Curve->GetKeyPositions(KeyData.Handles, KeyData.StartKeyPositions)
818     Записывает в KeyData.LastDraggedKeyPositions значение KeyData.StartKeyPositions
819     Перебор — for (const FKeyPosition& KeyPosition : KeyData.StartKeyPositions)
821       Если (bMinMaxIsSet)
823         Если (KeyPosition.InputValue < InputMinMax.GetLowerBoundValue())
825           Вызывает InputMinMax.SetLowerBoundValue(KeyPosition.InputValue)
827         Иначе
827           Если (KeyPosition.InputValue > InputMinMax.GetUpperBoundValue())
829             Вызывает InputMinMax.SetUpperBoundValue(KeyPosition.InputValue)
832       Иначе
834         Записывает в bMinMaxIsSet значение true
835         Записывает в InputMinMax значение TRange<double>(KeyPosition.InputValue)
841 Записывает в TransformWidget.StartSize значение TransformWidget.Size
842 Записывает в TransformWidget.StartPosition значение TransformWidget.Position
843 Вызывает SnappingState.Reset()
```

<a id="sym-168085"></a>

## FCurveEditorTransformTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 846 · function

```
void FCurveEditorTransformTool::OnDrag(const FPointerEvent & InMouseEvent,const FVector2D & InLocalMousePosition)
```

AST · строки 846–1092

```
848 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
849 Если (!CurveEditor)
851   Завершает вызов без значения
854 Объявляет — TArray<FKeyPosition> NewKeyPositionScratch;
856 Объявляет — FSlateLayoutTransform ContainerToAbsolute = CurveEditor->GetPanel()->GetViewContainerGeometry().GetAccumulatedLayoutTransform().Inverse();
857 Объявляет — const bool bFalloffOn = InMouseEvent.IsControlDown();
858 Если (bFalloffOn && (TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::FalloffAll) != ECurveEditorAnchorFlags::None)
860   Объявляет — const bool bTopLeft = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::FalloffTopLeft) != ECurveEditorAnchorFlags::None);
861   Объявляет — const bool bTopRight = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::FalloffTopRight) != ECurveEditorAnchorFlags::None);
862   Объявляет — const bool bLeft = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::FalloffLeft) != ECurveEditorAnchorFlags::None);
863   Объявляет — const bool bRight = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::FalloffRight) != ECurveEditorAnchorFlags::None);
864   Если ((bLeft || bRight) && TransformWidget.Size.Y > SMALL_NUMBER)
866     Объявляет — FVector2D MouseDelta = InLocalMousePosition - TransformWidget.Position;
867     Записывает в FalloffHeight значение 1.0f - MouseDelta.Y / TransformWidget.Size.Y
868     Записывает в FalloffHeight значение FMath::Clamp(FalloffHeight, 0.0f, 1.0f)
870   Если ((bTopLeft || bTopRight) && TransformWidget.Size.X > SMALL_NUMBER)
872     Объявляет — FVector2D MouseDelta = InLocalMousePosition - TransformWidget.Position;
874     Записывает в FalloffWidth значение (MouseDelta.X) / TransformWidget.Size.X
875     Записывает в FalloffWidth значение FMath::Clamp(FalloffWidth, 0.0f, 1.0f)
876     Если (FalloffWidth < 0.5f)
878       Записывает в FalloffWidth значение (0.5 - FalloffWidth) * 2.0f
880     Иначе
880       Если (FalloffWidth > 0.5f)
882         Записывает в FalloffWidth значение (FalloffWidth - 0.5f) * 2.0f
886 Иначе
886   Если ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::ScaleCenter) != ECurveEditorAnchorFlags::None && CurveEditor->GetSelection().Count() != 1)
888     Объявляет — const FVector2D MouseDelta = InLocalMousePosition - TransformWidget.BoundsPosition;
889     Записывает в RelativeScaleCenter значение MouseDelta / TransformWidget.BoundsSize
891     Объявляет — const float SnapThreshold = 20.f;
893     Объявляет — FVector2D ClosestInRange = InLocalMousePosition;
894     Объявляет — double ClosestInRangeDist = TNumericLimits<double>::Max();
898     Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& CurveKeys : CurveEditor->GetSelection().GetAll())
900       Объявляет — TArray<FKeyPosition> KeyPositions;
901       Вызывает KeyPositions.SetNumUninitialized(CurveKeys.Value.Num())
902       Вызывает CurveEditor->GetCurves()[CurveKeys.Key]->GetKeyPositions(CurveKeys.Value.AsArray(), KeyPositions)
904       Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(CurveKeys.Key);
905       Если (!View)
907         Переходит к следующей итерации — continue;
910       Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(CurveKeys.Key);
912       Перебор — for (const FKeyPosition& KeyPos : KeyPositions)
914         Объявляет — const FVector2D ViewSpacePosition = FVector2D(CurveSpace.SecondsToScreen(KeyPos.InputValue), CurveSpace.ValueToScreen(KeyPos.OutputValue));
915         Объявляет — const double KeyDistance = FVector2D::Distance(ViewSpacePosition, InLocalMousePosition);
916         Если (KeyDistance < ClosestInRangeDist)
918           Записывает в ClosestInRangeDist значение KeyDistance
919           Записывает в ClosestInRange значение ViewSpacePosition
925     Если (ClosestInRangeDist > SnapThreshold)
927       Записывает в ClosestInRange значение InLocalMousePosition
928       Записывает в ClosestInRangeDist значение TNumericLimits<double>::Max()
933     Если (bCurvesHaveSameScales && (CurveEditor->IsInputSnappingEnabled() || CurveEditor->IsOutputSnappingEnabled()))
936       Объявляет — const FCurveModelID FirstCurveID = (*CurveEditor->GetSelection().GetAll().CreateConstIterator()).Key;
938       Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(FirstCurveID);
939       Если (View)
941         Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(FirstCurveID);
943         Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(FirstCurveID);
944         Объявляет — const FVector2D CurveSpaceSnappedMousePoint = FVector2D(SnapMetrics.SnapInputSeconds(CurveSpace.ScreenToSeconds(InLocalMousePosition.X)), SnapMetrics.SnapOutput(CurveSpace.ScreenToValue(InLocalMousePosition.Y)));
945         Объявляет — const FVector2D ViewSpaceSnappedMousePoint = FVector2D(CurveSpace.SecondsToScreen(CurveSpaceSnappedMousePoint.X), CurveSpace.ValueToScreen(CurveSpaceSnappedMousePoint.Y));
947         Объявляет — float Dist = 0.f;
948         Если ((Dist = FVector2D::Distance(ViewSpaceSnappedMousePoint, InLocalMousePosition)) < ClosestInRangeDist)
950           Записывает в ClosestInRange значение ViewSpaceSnappedMousePoint
951           Записывает в ClosestInRangeDist значение Dist
958     Объявляет — float Dist = FMath::Abs(InLocalMousePosition.Y - (TransformWidget.Position.Y));
959     Если (Dist < FMath::Min<float>(SnapThreshold, ClosestInRangeDist))
961       Записывает в ClosestInRange.Y значение TransformWidget.Position.Y
962       Записывает в ClosestInRangeDist значение Dist
965     Записывает в Dist значение FMath::Abs(InLocalMousePosition.Y - (TransformWidget.Position.Y + TransformWidget.Size.Y))
966     Если (Dist < FMath::Min<float>(SnapThreshold, ClosestInRangeDist))
968       Записывает в ClosestInRange.Y значение TransformWidget.Position.Y + TransformWidget.Size.Y
969       Записывает в ClosestInRangeDist значение Dist
972     Записывает в Dist значение FMath::Abs(InLocalMousePosition.X - (TransformWidget.Position.X))
973     Если (Dist < FMath::Min<float>(SnapThreshold, ClosestInRangeDist))
975       Записывает в ClosestInRange.X значение TransformWidget.Position.X
976       Записывает в ClosestInRangeDist значение Dist
979     Записывает в Dist значение FMath::Abs(InLocalMousePosition.X - (TransformWidget.Position.X + TransformWidget.Size.X))
980     Если (Dist < FMath::Min<float>(SnapThreshold, ClosestInRangeDist))
982       Записывает в ClosestInRange.X значение TransformWidget.Position.X + TransformWidget.Size.X
983       Записывает в ClosestInRangeDist значение Dist
989     Объявляет — float Dist = 0.f;
990     Если ((Dist = FVector2D::Distance(InLocalMousePosition, TransformWidget.BoundsPosition + TransformWidget.BoundsSize * 0.5f)) < ClosestInRangeDist)
992       Записывает в ClosestInRange значение TransformWidget.BoundsPosition + TransformWidget.BoundsSize * 0.5f
993       Записывает в ClosestInRangeDist значение Dist
997     Если (ClosestInRangeDist < SnapThreshold)
999       Объявляет — const FVector2D ViewSpaceDelta = ClosestInRange - TransformWidget.BoundsPosition;
1000       Записывает в RelativeScaleCenter значение ViewSpaceDelta / TransformWidget.BoundsSize
1003     Записывает в DisplayRelativeScaleCenter значение RelativeScaleCenter
1005   Иначе
1008     Если (TransformWidget.SelectedAnchorFlags == ECurveEditorAnchorFlags::Center)
1010       Объявляет — const FVector2D AxisLockedMousePosition = CurveEditor->GetAxisSnap().GetSnappedPosition(InitialMousePosition, LastMousePosition, InMouseEvent.GetScreenSpacePosition(), InMouseEvent, SnappingState);
1012       Объявляет — FVector2D MouseDelta = AxisLockedMousePosition - InitialMousePosition;
1013       Записывает в TransformWidget.Position значение TransformWidget.StartPosition + MouseDelta
1016       Перебор — for (FKeyData& KeyData : KeysByCurve)
1018         Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(KeyData.CurveID);
1019         Если (!View)
1021           Переходит к следующей итерации — continue;
1024         Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(KeyData.CurveID);
1025         Вызывает check(CurveModel)
1027         Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(KeyData.CurveID);
1029         Объявляет — const double DeltaInput = (AxisLockedMousePosition.X - InitialMousePosition.X) / CurveSpace.PixelsPerInput();
1030         Объявляет — const double DeltaOutput = -(AxisLockedMousePosition.Y - InitialMousePosition.Y) / CurveSpace.PixelsPerOutput();
1032         Вызывает NewKeyPositionScratch.Reset()
1033         Вызывает NewKeyPositionScratch.Reserve(KeyData.StartKeyPositions.Num())
1035         Перебор — for (FKeyPosition StartPosition : KeyData.StartKeyPositions)
1037           Обновляет StartPosition.InputValue операцией += с DeltaInput
1038           Обновляет StartPosition.OutputValue операцией += с DeltaOutput
1040           Записывает в StartPosition.InputValue значение View->IsTimeSnapEnabled() ? CurveEditor->GetCurveSnapMetrics(KeyData.CurveID).SnapInputSeconds(StartPosition.InputValue) : StartPosition.InputValue
1041           Записывает в StartPosition.OutputValue значение View->IsValueSnapEnabled() ? CurveEditor->GetCurveSnapMetrics(KeyData.CurveID).SnapOutput(StartPosition.OutputValue) : StartPosition.OutputValue
1043           Вызывает NewKeyPositionScratch.Add(StartPosition)
1046         Вызывает CurveModel->SetKeyPositions(KeyData.Handles, NewKeyPositionScratch, EPropertyChangeType::Interactive)
1047         Записывает в KeyData.LastDraggedKeyPositions значение NewKeyPositionScratch
1050     Иначе
1050       Если (TransformWidget.SelectedAnchorFlags != ECurveEditorAnchorFlags::None)
1052         Объявляет — const bool bAffectsX = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Left) != ECurveEditorAnchorFlags::None || (TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Right) != ECurveEditorAnchorFlags::None);
1055         Объявляет — const bool bAffectsY = ((TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Top) != ECurveEditorAnchorFlags::None || (TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Bottom) != ECurveEditorAnchorFlags::None);
1059         Объявляет — const FVector2D MouseDelta = InMouseEvent.GetScreenSpacePosition() - InitialMousePosition;
1062         Объявляет — const float InputMulSign = (TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Left) != ECurveEditorAnchorFlags::None ? -1.0f : 1.0f;
1063         Объявляет — const float OutputMulSign = (TransformWidget.SelectedAnchorFlags & ECurveEditorAnchorFlags::Top) != ECurveEditorAnchorFlags::None ? -1.0f : 1.0f;
1064         Объявляет — const FVector2D AxisFixedMouseDelta = FVector2D(MouseDelta.X * InputMulSign, MouseDelta.Y * OutputMulSign);
1065         Объявляет — const FVector2D PanelSpaceCenter = TransformWidget.StartPosition + (TransformWidget.StartSize * RelativeScaleCenter);
1066         Объявляет — const FVector2D ChangeAmount = (AxisFixedMouseDelta / TransformWidget.StartSize);
1068         Вызывает ScaleFrom(PanelSpaceCenter, ChangeAmount, bFalloffOn, bAffectsX, bAffectsY)
1070         Записывает в TransformWidget.DisplayAnchorFlags значение TransformWidget.SelectedAnchorFlags
1071         Записывает в DisplayRelativeScaleCenter значение RelativeScaleCenter
1073         Если (ChangeAmount.X < -1.f)
1075           Обновляет TransformWidget.DisplayAnchorFlags операцией ^= с ECurveEditorAnchorFlags::Left
1076           Обновляет TransformWidget.DisplayAnchorFlags операцией ^= с ECurveEditorAnchorFlags::Right
1077           Записывает в DisplayRelativeScaleCenter.X значение 1 - RelativeScaleCenter.X
1080         Если (ChangeAmount.Y < -1.f)
1082           Обновляет TransformWidget.DisplayAnchorFlags операцией ^= с ECurveEditorAnchorFlags::Top
1083           Обновляет TransformWidget.DisplayAnchorFlags операцией ^= с ECurveEditorAnchorFlags::Bottom
1084           Записывает в DisplayRelativeScaleCenter.Y значение 1 - RelativeScaleCenter.Y
1088 Записывает в LastMousePosition значение InMouseEvent.GetScreenSpacePosition()
1089 Вызывает UpdateMarqueeBoundingBox()
1091 Вызывает UpdateToolOptions()
```

<a id="sym-168086"></a>

## FCurveEditorTransformTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1094 · function

```
void FCurveEditorTransformTool::OnDragEnd()
```

AST · строки 1094–1117

```
1096 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1097 Если (!CurveEditor.IsValid())
1099   Завершает вызов без значения
1102 Перебор — for (const FKeyData& KeyData : KeysByCurve)
1104   Если (FCurveModel* Curve = CurveEditor->FindCurve(KeyData.CurveID))
1106     Вызывает Curve->SetKeyPositions(KeyData.Handles, KeyData.LastDraggedKeyPositions, EPropertyChangeType::ValueSet)
1110 Вызывает CurveEditor->SuppressBoundTransformUpdates(false)
1112 Вызывает TangentFlattener.Reset()
1114 Вызывает ActiveTransaction.Reset()
1116 Вызывает UpdateToolOptions()
```

<a id="sym-168087"></a>

## FCurveEditorTransformTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1119 · function

```
void FCurveEditorTransformTool::StopDragIfPossible()
```

AST · строки 1119–1130

```
1121 Если (DelayedDrag.IsSet())
1123   Если (DelayedDrag->IsDragging())
1125     Вызывает OnDragEnd()
1128   Вызывает DelayedDrag.Reset()
```

<a id="sym-168088"></a>

## FCurveEditorTransformTool::ScaleFrom

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1132 · function

```
void FCurveEditorTransformTool::ScaleFrom(const FVector2D & InPanelSpaceCenter,const FVector2D & InChangeAmount,const bool bInFalloffOn,const bool bInAffectsX,const bool bInAffectsY)
```

AST · строки 1132–1218

```
1134 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1135 Если (!CurveEditor)
1137   Завершает вызов без значения
1144 Объявляет — FVector2D PercentChanged = FVector2D(1.0f, 1.0f) + InChangeAmount;
1146 Объявляет — FSlateLayoutTransform ContainerToAbsolute = CurveEditor->GetPanel()->GetViewContainerGeometry().GetAccumulatedLayoutTransform().Inverse();
1148 Объявляет — TArray<FKeyPosition> NewKeyPositionScratch;
1152 Перебор — for (FKeyData& KeyData : KeysByCurve)
1154   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(KeyData.CurveID);
1155   Если (!View)
1157     Переходит к следующей итерации — continue;
1160   Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(KeyData.CurveID);
1161   Вызывает check(CurveModel)
1164   Объявляет — FSlateLayoutTransform OuterToInnerTransform = Concatenate(ContainerToAbsolute, View->GetCachedGeometry().GetAccumulatedLayoutTransform()).Inverse();
1165   Объявляет — FVector2D ViewSpaceCenter = OuterToInnerTransform.TransformPoint(InPanelSpaceCenter);
1167   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(KeyData.CurveID);
1168   Объявляет — const double CurveSpaceCenterInput = CurveSpace.ScreenToSeconds(ViewSpaceCenter.X);
1169   Объявляет — const double CurveSpaceCenterOutput = CurveSpace.ScreenToValue(ViewSpaceCenter.Y);
1171   Вызывает NewKeyPositionScratch.Reset()
1172   Вызывает NewKeyPositionScratch.Reserve(KeyData.StartKeyPositions.Num())
1174   Объявляет — FCurveSnapMetrics SnapMetrics = CurveEditor->GetCurveSnapMetrics(KeyData.CurveID);
1176   Перебор — for (FKeyPosition StartPosition : KeyData.StartKeyPositions)
1179     Если (bInFalloffOn)
1181       Объявляет — const double FalloffScale = GetFalloffWeight(StartPosition.InputValue);
1182       Записывает в PercentChanged.Y значение 1.0f + InChangeAmount.Y * FalloffScale
1186     Объявляет — const double ScaledInput = (StartPosition.InputValue - CurveSpaceCenterInput) * PercentChanged.X;
1187     Объявляет — const double ScaledOutput = (StartPosition.OutputValue - CurveSpaceCenterOutput) * PercentChanged.Y;
1190     Объявляет — const double NewInput = CurveSpaceCenterInput + ScaledInput;
1191     Объявляет — const double NewOutput = CurveSpaceCenterOutput + ScaledOutput;
1195     Если (bInAffectsX)
1197       Записывает в StartPosition.InputValue значение View->IsTimeSnapEnabled() ? SnapMetrics.SnapInputSeconds(NewInput) : NewInput
1199     Если (bInAffectsY)
1201       Записывает в StartPosition.OutputValue значение View->IsValueSnapEnabled() ? SnapMetrics.SnapOutput(NewOutput) : NewOutput
1204     Вызывает NewKeyPositionScratch.Add(StartPosition)
1207   Вызывает CurveModel->SetKeyPositions(KeyData.Handles, NewKeyPositionScratch, EPropertyChangeType::Interactive)
1208   Записывает в KeyData.LastDraggedKeyPositions значение NewKeyPositionScratch
1213 Если (bInAffectsY)
1215   Объявляет — const bool bIsMirroring = PercentChanged.Y < 0.0;
1216   Вызывает TangentFlattener->ComputeMirroringParallel(*CurveEditor, bIsMirroring)
```

<a id="sym-168089"></a>

## UE::CurveEditorTools::HaveSameScales

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1222 · function

```
bool UE::CurveEditorTools::HaveSameScales(const FCurveEditor & CurveEditor)
```

AST · строки 1222–1263

```
1224 Объявляет — TArray<FCurveModelID> CurveModelIDs;
1225 Вызывает CurveEditor.GetSelection().GetAll().GetKeys(CurveModelIDs)
1227 Если (CurveModelIDs.Num() == 0)
1229   Возвращает false
1232 Если (CurveModelIDs.Num() == 1)
1234   Возвращает true
1238 Объявляет — bool bCurvesHaveSameScales = true;
1239 Объявляет — TOptional<FCurveEditorScreenSpace> FirstCurveViewSpace;
1241 Цикл — for (int32 ModelIndex = 0; ModelIndex < CurveModelIDs.Num(); ModelIndex++)
1243   Объявляет — const SCurveEditorView* View = CurveEditor.FindFirstInteractiveView(CurveModelIDs[ModelIndex]);
1244   Если (!ensureMsgf(View, TEXT("No view found for curve. Probably the selection contains stale keys.")))
1246     Переходит к следующей итерации — continue;
1249   Объявляет — const FCurveEditorScreenSpace CurveViewSpace = View->GetCurveSpace(CurveModelIDs[ModelIndex]);
1250   Если (FirstCurveViewSpace.IsSet())
1252     Обновляет bCurvesHaveSameScales операцией &= с FMath::IsNearlyEqual(CurveViewSpace.PixelsPerInput(), FirstCurveViewSpace->PixelsPerInput()) && FMath::IsNearlyEqual(CurveViewSpace.PixelsPerOutput(), FirstCurveViewSpace->PixelsPerOutput())
1255   Иначе
1257     Записывает в FirstCurveViewSpace значение CurveViewSpace
1262 Возвращает bCurvesHaveSameScales
```

<a id="sym-168090"></a>

## FCurveEditorTransformTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1266 · function

```
void FCurveEditorTransformTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1266–1325

```
1271 Вызывает UpdateMarqueeBoundingBox()
1273 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1274 Если (!CurveEditor)
1276   Завершает вызов без значения
1279 Объявляет — const FFrameRate DisplayRate = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetDisplayRate() : FFrameRate();
1280 Объявляет — const FFrameRate TickResolution = CurveEditor->GetTimeSliderController() ? CurveEditor->GetTimeSliderController()->GetTickResolution() : FFrameRate();
1283 Записывает в bCurvesHaveSameScales значение UE::CurveEditorTools::HaveSameScales(*CurveEditor)
1286 Если ((CurveEditor->GetSelection().Count() <= 1 || !bCurvesHaveSameScales) && ToolOptionsOnScope != nullptr)
1289   Записывает в ToolOptionsOnScope значение nullptr
1290   Вызывает OnOptionsRefreshDelegate.Broadcast()
1292 Иначе
1292   Если ((CurveEditor->GetSelection().Count() > 1 && bCurvesHaveSameScales) && ToolOptionsOnScope == nullptr)
1295     Записывает в ToolOptionsOnScope значение MakeShared<FStructOnScope>(FTransformToolOptions::StaticStruct(), (uint8*)&ToolOptions)
1296     Вызывает OnOptionsRefreshDelegate.Broadcast()
1300 Если (bCurvesHaveSameScales)
1302   Объявляет — const FCurveModelID FirstCurveID = (*CurveEditor->GetSelection().GetAll().CreateConstIterator()).Key;
1304   Объявляет — const SCurveEditorView* View = CurveEditor->FindFirstInteractiveView(FirstCurveID);
1305   Если (!View)
1307     Завершает вызов без значения
1310   Объявляет — FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(FirstCurveID);
1312   Объявляет — const double RightBoundSeconds = DisplayRate.AsSeconds(FFrameRate::TransformTime(ToolOptions.RightBound, TickResolution, DisplayRate));
1313   Объявляет — const double LeftBoundSeconds = DisplayRate.AsSeconds(FFrameRate::TransformTime(ToolOptions.LeftBound, TickResolution, DisplayRate));
1315   Объявляет — const FVector2D OptionsSize = FVector2D(RightBoundSeconds - LeftBoundSeconds, ToolOptions.LowerBound - ToolOptions.UpperBound);
1316   Объявляет — const FVector2D ViewSpaceOptionsSize = FVector2D(CurveSpace.PixelsPerInput() * FMath::Abs(OptionsSize.X), CurveSpace.PixelsPerOutput() * FMath::Abs(OptionsSize.Y));
1317   Если ((!DelayedDrag || (DelayedDrag && !DelayedDrag->IsDragging())) && ((TransformWidget.BoundsSize - ViewSpaceOptionsSize).IsNearlyZero() || SelectionSerialNumber != CurveEditor->GetSelection().GetSerialNumber()))
1320     Вызывает UpdateToolOptions()
1322     Записывает в SelectionSerialNumber значение CurveEditor->GetSelection().GetSerialNumber()
```

<a id="sym-168091"></a>

## FCurveEditorTransformTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1327 · function

```
void FCurveEditorTransformTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 1327–1337

```
1329 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
1330 Если (CurveEditor)
1332   Объявляет — FIsActionChecked TransformToolIsActive = FIsActionChecked::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::IsToolActive, ToolID);
1333   Объявляет — FExecuteAction ActivateTransformTool = FExecuteAction::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::MakeToolActive, ToolID);
1335   Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().ActivateTransformTool, ActivateTransformTool, FCanExecuteAction(), TransformToolIsActive)
```

<a id="sym-168092"></a>

## FCurveEditorTransformTool::GetFalloffWeight

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1339 · function

```
double FCurveEditorTransformTool::GetFalloffWeight(double InputValue) const
```

AST · строки 1339–1361

```
1341 Объявляет — const double InputSize = (InputMinMax.GetUpperBoundValue() - InputMinMax.GetLowerBoundValue());
1342 Объявляет — const double InputMidPoint = InputSize * 0.5;
1343 Объявляет — const double MidPointDiff = InputMidPoint * FalloffWidth;
1344 Объявляет — TRange<double> InputMiddleRange(InputMidPoint - MidPointDiff, InputMidPoint + MidPointDiff);
1345 Если (InputValue < InputMiddleRange.GetLowerBoundValue())
1347   Объявляет — const double LinearScale = (InputValue - InputMinMax.GetLowerBoundValue()) / (InputMiddleRange.GetLowerBoundValue() - InputMinMax.GetLowerBoundValue());
1348   Объявляет — double Weight = (LinearScale * (1.0f - FalloffHeight) + FalloffHeight);
1349   Записывает в Weight значение ModifyWeightByInterpType(Weight)
1350   Возвращает Weight
1352 Иначе
1352   Если (InputValue > InputMiddleRange.GetUpperBoundValue())
1354     Объявляет — const double LinearScale = 1.0 - (InputValue - InputMiddleRange.GetUpperBoundValue()) / (InputMinMax.GetUpperBoundValue() - InputMiddleRange.GetUpperBoundValue());
1355     Объявляет — double Weight = (LinearScale * (1.0f - FalloffHeight) + FalloffHeight);
1356     Записывает в Weight значение ModifyWeightByInterpType(Weight)
1357     Возвращает Weight
1360 Возвращает 1.0
```

<a id="sym-168093"></a>

## FCurveEditorTransformTool::ModifyWeightByInterpType

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.cpp, строка 1363 · function

```
double FCurveEditorTransformTool::ModifyWeightByInterpType(double Value) const
```

AST · строки 1363–1405

```
1365 Объявляет — float Result = Value;
1366 Выбор ветви — switch (ToolOptions.FalloffInterpType)
1368   Ветка EToolTransformInterpType::Linear
1370     Записывает в Result значение FMath::Clamp<float>(Value, 0.f, 1.f)
1371     Выходит из ближайшего цикла или switch — break;
1373   Ветка EToolTransformInterpType::Sinusoidal
1375     Записывает в Result значение FMath::Clamp<float>((FMath::Sin(Value * PI - HALF_PI) + 1.f) / 2.f, 0.f, 1.f)
1376     Выходит из ближайшего цикла или switch — break;
1378   Ветка EToolTransformInterpType::Cubic
1380     Записывает в Result значение FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, Value), 0.f, 1.f)
1381     Выходит из ближайшего цикла или switch — break;
1383   Ветка EToolTransformInterpType::CircularIn
1385     Записывает в Result значение FMath::Clamp<float>(FMath::InterpCircularIn<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
1386     Выходит из ближайшего цикла или switch — break;
1388   Ветка EToolTransformInterpType::CircularOut
1390     Записывает в Result значение FMath::Clamp<float>(FMath::InterpCircularOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
1391     Выходит из ближайшего цикла или switch — break;
1393   Ветка EToolTransformInterpType::ExpIn
1395     Записывает в Result значение FMath::Clamp<float>(FMath::InterpExpoIn<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
1396     Выходит из ближайшего цикла или switch — break;
1398   Ветка EToolTransformInterpType::ExpOut
1400     Записывает в Result значение FMath::Clamp<float>(FMath::InterpExpoOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
1401     Выходит из ближайшего цикла или switch — break;
1404 Возвращает Result
```

<a id="sym-168094"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 46 · prototype

```
ENUM_CLASS_FLAGS(ECurveEditorAnchorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-168095"></a>

## FCurveEditorTransformWidget::FCurveEditorTransformWidget

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 50 · function

```
FCurveEditorTransformWidget::FCurveEditorTransformWidget()
```

AST · строки 50–54

```
52 Записывает в SelectedAnchorFlags значение ECurveEditorAnchorFlags::None
53 Записывает в Visible значение false
```

<a id="sym-168096"></a>

## FCurveEditorTransformWidget::MakeGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 60 · function

```
FGeometry FCurveEditorTransformWidget::MakeGeometry(const FGeometry & InWidgetGeometry) const
```

AST · строки 60–63

```
62 Возвращает InWidgetGeometry.MakeChild(Size, FSlateLayoutTransform(Position))
```

<a id="sym-168097"></a>

## FCurveEditorTransformWidget::GetAnchorFlagsForMousePosition

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 65 · prototype

```
ECurveEditorAnchorFlags FCurveEditorTransformWidget::GetAnchorFlagsForMousePosition(const FGeometry & InWidgetGeometry,float FalloffHeight,float FalloffWidth,const FVector2D & RelativeScaleCenter,const FVector2D & InMouseScreenPosition) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168068)

<a id="sym-168098"></a>

## FCurveEditorTransformWidget::GetCenterGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 67 · prototype

```
void FCurveEditorTransformWidget::GetCenterGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutCenter) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168064)

<a id="sym-168099"></a>

## FCurveEditorTransformWidget::GetSidebarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 68 · prototype

```
void FCurveEditorTransformWidget::GetSidebarGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutLeft,FGeometry & OutRight,FGeometry & OutTop,FGeometry & OutBottom) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168062)

<a id="sym-168100"></a>

## FCurveEditorTransformWidget::GetCornerGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 69 · prototype

```
void FCurveEditorTransformWidget::GetCornerGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutTopLeft,FGeometry & OutTopRight,FGeometry & OutBottomLeft,FGeometry & OutBottomRight) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168063)

<a id="sym-168101"></a>

## FCurveEditorTransformWidget::GetFalloffGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 70 · prototype

```
void FCurveEditorTransformWidget::GetFalloffGeometry(const FGeometry & InWidgetGeometry,float FalloffHeight,float FalloffWidth,FGeometry & OutTopLeft,FGeometry & OutTopRight,FGeometry & OutLeft,FGeometry & OutRight) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168065)

<a id="sym-168102"></a>

## FCurveEditorTransformWidget::GetScaleCenterGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 71 · prototype

```
void FCurveEditorTransformWidget::GetScaleCenterGeometry(const FGeometry & InWidgetGeometry,FVector2D ScaleCenter,FGeometry & OutInputBoxGeometry) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168066)

<a id="sym-168103"></a>

## FCurveEditorTransformWidget::GetCenterIndicatorGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 72 · prototype

```
void FCurveEditorTransformWidget::GetCenterIndicatorGeometry(const FGeometry & InWidgetGeometry,FGeometry & OutCenterIndicatorGeometry) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168067)

<a id="sym-168104"></a>

## FCurveEditorTransformTool::FCurveEditorTransformTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 117 · function

```
FCurveEditorTransformTool::FCurveEditorTransformTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 117–125

```
118 Инициализирует — : WeakCurveEditor(InCurveEditor) , FalloffHeight(0.0f) , FalloffWidth(0.0f) , RelativeScaleCenter(FVector2D(0.5f, 0.5f)) , DisplayRelativeScaleCenter(FVector2D(0.5f, 0.5f))
124 Записывает в ToolOptions.FalloffInterpType значение EToolTransformInterpType::Linear
```

<a id="sym-168105"></a>

## FCurveEditorTransformTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 128 · prototype

```
void FCurveEditorTransformTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168081)

Комментарий исходника

```
ICurveEditorToolExtension Interface
```

<a id="sym-168106"></a>

## FCurveEditorTransformTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 129 · prototype

```
void FCurveEditorTransformTool::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0169.md#sym-168090)

<a id="sym-168107"></a>

## FCurveEditorTransformTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 130 · prototype

```
void FCurveEditorTransformTool::OnToolActivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168069)

<a id="sym-168108"></a>

## FCurveEditorTransformTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 131 · prototype

```
void FCurveEditorTransformTool::OnToolDeactivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168070)

<a id="sym-168109"></a>

## FCurveEditorTransformTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 132 · prototype

```
void FCurveEditorTransformTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168091)

<a id="sym-168110"></a>

## FCurveEditorTransformTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 133 · prototype

```
FReply FCurveEditorTransformTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168073)

<a id="sym-168111"></a>

## FCurveEditorTransformTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 134 · prototype

```
FReply FCurveEditorTransformTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168074)

<a id="sym-168112"></a>

## FCurveEditorTransformTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 135 · prototype

```
FReply FCurveEditorTransformTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168075)

<a id="sym-168113"></a>

## FCurveEditorTransformTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 136 · prototype

```
void FCurveEditorTransformTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168076)

<a id="sym-168114"></a>

## FCurveEditorTransformTool::GetToolOptions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 137 · function

```
TSharedPtr<FStructOnScope> FCurveEditorTransformTool::GetToolOptions() const
```

AST · строки 137–137

```
137 Возвращает ToolOptionsOnScope
```

<a id="sym-168115"></a>

## FCurveEditorTransformTool::OnToolOptionsUpdated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 138 · prototype

```
void FCurveEditorTransformTool::OnToolOptionsUpdated(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168077)

<a id="sym-168116"></a>

## FCurveEditorTransformTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 139 · prototype

```
FText FCurveEditorTransformTool::GetLabel() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168078)

<a id="sym-168117"></a>

## FCurveEditorTransformTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 140 · prototype

```
FText FCurveEditorTransformTool::GetDescription() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168079)

<a id="sym-168118"></a>

## FCurveEditorTransformTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 141 · prototype

```
FSlateIcon FCurveEditorTransformTool::GetIcon() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168080)

<a id="sym-168119"></a>

## FCurveEditorTransformTool::UpdateMarqueeBoundingBox

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 145 · prototype

```
void FCurveEditorTransformTool::UpdateMarqueeBoundingBox()
```

[Разбор связанной реализации](symbols-0169.md#sym-168071)

<a id="sym-168120"></a>

## FCurveEditorTransformTool::UpdateToolOptions

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 146 · prototype

```
void FCurveEditorTransformTool::UpdateToolOptions()
```

[Разбор связанной реализации](symbols-0169.md#sym-168072)

<a id="sym-168121"></a>

## FCurveEditorTransformTool::DrawMarqueeWidget

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 147 · prototype

```
void FCurveEditorTransformTool::DrawMarqueeWidget(const FCurveEditorTransformWidget & InTransformWidget,const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 InPaintOnLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168082)

<a id="sym-168122"></a>

## FCurveEditorTransformTool::ScaleFrom

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 148 · prototype

```
void FCurveEditorTransformTool::ScaleFrom(const FVector2D & InPanelSpaceCenter,const FVector2D & InChangeAmount,const bool bInFalloffOn,const bool bInAffectsX,const bool bInAffectsY)
```

[Разбор связанной реализации](symbols-0169.md#sym-168088)

<a id="sym-168123"></a>

## FCurveEditorTransformTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 150 · prototype

```
void FCurveEditorTransformTool::OnDragStart()
```

[Разбор связанной реализации](symbols-0169.md#sym-168084)

<a id="sym-168124"></a>

## FCurveEditorTransformTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 151 · prototype

```
void FCurveEditorTransformTool::OnDrag(const FPointerEvent & InMouseEvent,const FVector2D & InLocalMousePosition)
```

[Разбор связанной реализации](symbols-0169.md#sym-168085)

<a id="sym-168125"></a>

## FCurveEditorTransformTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 152 · prototype

```
void FCurveEditorTransformTool::OnDragEnd()
```

[Разбор связанной реализации](symbols-0169.md#sym-168086)

<a id="sym-168126"></a>

## FCurveEditorTransformTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 153 · prototype

```
void FCurveEditorTransformTool::StopDragIfPossible()
```

[Разбор связанной реализации](symbols-0169.md#sym-168087)

<a id="sym-168127"></a>

## FCurveEditorTransformTool::FKeyData::FKeyData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 173 · function

```
FCurveEditorTransformTool::FKeyData::FKeyData(FCurveModelID InCurveID)
```

AST · строки 173–175

```
174 Инициализирует — : CurveID(InCurveID)
175 Пустое тело функции.
```

<a id="sym-168128"></a>

## FCurveEditorTransformTool::GetFalloffWeight

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 215 · prototype

```
double FCurveEditorTransformTool::GetFalloffWeight(double InputValue) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168092)

Комментарий исходника

```
Get Soft Select Change Based upon Input Value and internal soft selection weight values
```

<a id="sym-168129"></a>

## FCurveEditorTransformTool::ModifyWeightByInterpType

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/CurveEditorTransformTool.h, строка 218 · prototype

```
double FCurveEditorTransformTool::ModifyWeightByInterpType(double Weight) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168093)

Комментарий исходника

```
Modify the Falloff Weight by type of Interpolation
```

<a id="sym-168130"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 32 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 32–55

```
33 Инициализирует — : WeakCurveEditor(InCurveEditor) , FinalMouseScreenSpacePosition() , UndoObject( NewObject<UCurveEditorTools_LatticeUndoObject>(GetTransientPackage(), UCurveEditorTools_LatticeUndoObject::StaticClass(), NAME_None, RF_Transactional) )
39 Вызывает UndoObject->OnPostEditUndo.AddLambda([this, CurveEditor = InCurveEditor] { const TSharedPtr<FCurveEditor> Editor = CurveEditor.Pin(); if (!Editor) { return; } // LatticeDeformerState is unset if the user redo-es the first transaction which set the initial selection... if (LatticeDeformerState) { LatticeDeformerState->bHasRequestedRefresh = true; LatticeDeformerState->RefreshFlags |= ELatticeUpdateFlags::TryRestoreBoundsFromUndo; // If user undo-es the first transaction, next tick we'll notice that nothing is selected and destroy the deformer. } })
```

<a id="sym-168131"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool::__anon8014bdc40102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 40 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool::__anon8014bdc40102
```

Лямбда AST · строки 40–54

```
39 Захват лямбды — [this, CurveEditor = InCurveEditor]
41 Объявляет — const TSharedPtr<FCurveEditor> Editor = CurveEditor.Pin();
42 Если (!Editor)
44   Завершает вызов без значения
48 Если (LatticeDeformerState)
50   Записывает в LatticeDeformerState->bHasRequestedRefresh значение true
51   Обновляет LatticeDeformerState->RefreshFlags операцией |= с ELatticeUpdateFlags::TryRestoreBoundsFromUndo
```

<a id="sym-168132"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::~FCurveEditorLatticeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 57 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::~FCurveEditorLatticeTool()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает UnregisterDelegates()
```

<a id="sym-168133"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 62 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::Tick(const FGeometry & InViewContainerGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 62–93

```
66 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
67 Если (!CurveEditor)
69   Завершает вызов без значения
72 Если (LatticeDeformerState && LatticeDeformerState->bHasRequestedRefresh)
74   Объявляет — const ELatticeUpdateFlags Flags = LatticeDeformerState->RefreshFlags;
75   Записывает в LatticeDeformerState->RefreshFlags значение ELatticeUpdateFlags::None
76   Записывает в LatticeDeformerState->bHasRequestedRefresh значение false
77   Вызывает RecomputeLatticeGrid(CurveEditor.ToSharedRef(), Flags)
79 Иначе
81   Вызывает UpdateDeformerBounds(CurveEditor.ToSharedRef())
84 Если (LatticeDeformerState.IsSet())
86   Вызывает DrawData.Emplace()
87   Вызывает RecomputeDrawData(InViewContainerGeometry, CurveEditor)
89 Иначе
91   Вызывает DrawData.Reset()
```

<a id="sym-168134"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 95 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InViewContainerGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 95–109

```
105 Если (DrawData.IsSet())
107   Вызывает DrawLatticeControls(*DrawData, InViewContainerGeometry, OutDrawElements, InPaintOnLayerId)
```

<a id="sym-168135"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 111 · function

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 111–155

```
115 Объявляет — using namespace UE::CurveEditor;
116 Вызывает CancelDrag()
118 Объявляет — const bool bHandled = ComputeHoverStateForLeftClick( InViewContainerGeometry, InMouseEvent, [this](const FLatticeHoverState& HoverState, const FLatticeBounds&, const FCurveEditor& InCurveEditor) { // Double clicking the center will mirror everything with the midpoint being a horizontal line through center of the grid. if (HoverState.HoveredCell) { const FScopedTransaction Transaction(LOCTEXT("FlipCurves", "Flip curves")); const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeys).TrackSelectedCurves() ); UndoObject->Modify(); HandleMirrorGrid(); SaveUndoState(InCurveEditor); return true; } if (HoverState.HoveredEdge) { const FScopedTransaction Transaction(LOCTEXT("FlattenCurves", "Flatten curves")); const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeys).TrackSelectedCurves() ); UndoObject->Modify(); HandleMoveEdgeToOpposite(*HoverState.HoveredEdge); SaveUndoState(InCurveEditor); return true; } return false; });
150 Возвращает bHandled // Capturing the mouse is important so OnMouseButtonDown and OnMouseButtonUp are called on us instead of bubbling them up the hierarchy. // Without this, SInteractiveCurveEditorView::OnMouseButtonUp can cause a curve to be clicked and select all keys under it. ? FReply::Handled().CaptureMouse(OwningWidget) : FReply::Unhandled()
```

<a id="sym-168136"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick::__anon8014bdc40202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 121 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick::__anon8014bdc40202(const FLatticeHoverState& HoverState, const FLatticeBounds&, const FCurveEditor& InCurveEditor)
```

Лямбда AST · строки 121–148

```
120 Захват лямбды — [this]
123 Если (HoverState.HoveredCell)
125   Объявляет — const FScopedTransaction Transaction(LOCTEXT("FlipCurves", "Flip curves"));
126   Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeys).TrackSelectedCurves() );
129   Вызывает UndoObject->Modify()
131   Вызывает HandleMirrorGrid()
132   Вызывает SaveUndoState(InCurveEditor)
133   Возвращает true
135 Если (HoverState.HoveredEdge)
137   Объявляет — const FScopedTransaction Transaction(LOCTEXT("FlattenCurves", "Flatten curves"));
138   Объявляет — const FScopedCurveChange KeyChange( FCurvesSnapshotBuilder(WeakCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeys).TrackSelectedCurves() );
141   Вызывает UndoObject->Modify()
143   Вызывает HandleMoveEdgeToOpposite(*HoverState.HoveredEdge)
144   Вызывает SaveUndoState(InCurveEditor)
145   Возвращает true
147 Возвращает false
```

<a id="sym-168137"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 157 · function

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 157–179

```
161 Вызывает CancelDrag()
162 Объявляет — const bool bHandled = ComputeHoverStateForLeftClick(InViewContainerGeometry, InMouseEvent, [this, &InMouseEvent](const FLatticeHoverState& HoverState, const FLatticeBounds& Bounds, const FCurveEditor&) { if (HoverState.IsHovered()) { DelayedDragData.Emplace( InMouseEvent.GetScreenSpacePosition(), InMouseEvent.GetEffectingButton(), Bounds, HoverState ); return true; } return false; });
178 Возвращает bHandled ? FReply::Handled().CaptureMouse(InOwningWidget).PreventThrottling() : FReply::Unhandled()
```

<a id="sym-168138"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown::__anon8014bdc40302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 164 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown::__anon8014bdc40302(const FLatticeHoverState& HoverState, const FLatticeBounds& Bounds, const FCurveEditor&)
```

Лямбда AST · строки 164–176

```
163 Захват лямбды — [this, &InMouseEvent]
165 Если (HoverState.IsHovered())
167   Вызывает DelayedDragData.Emplace( InMouseEvent.GetScreenSpacePosition(), InMouseEvent.GetEffectingButton(), Bounds, HoverState )
173   Возвращает true
175 Возвращает false
```

<a id="sym-168139"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 182 · function

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonUp(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 182–204

```
186 Если (DelayedDragData.IsSet())
188   Объявляет — FReply Reply = FReply::Handled();
189   Если (DelayedDragData->DelayedDrag.IsDragging() && ensure(DelayedDragData->ActiveOperation))
191     Вызывает DelayedDragData->ActiveOperation->DragOp->EndDrag(InViewContainerGeometry, MouseEvent)
193     Вызывает Reply.ReleaseMouseCapture()
198   Объявляет — const TGuardValue Guard(LatticeDeformerState->bIsModifyingCurves, true);
199   Вызывает DelayedDragData.Reset()
200   Возвращает Reply
203 Возвращает FReply::Unhandled()
```

<a id="sym-168140"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 206 · function

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseMove(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 206–231

```
210 Записывает в FinalMouseScreenSpacePosition значение InMouseEvent.GetScreenSpacePosition()
212 Если (DelayedDragData.IsSet())
214   Объявляет — FReply Reply = FReply::Handled();
216   Если (DelayedDragData->DelayedDrag.IsDragging() && ensure(DelayedDragData->ActiveOperation))
218     Вызывает DelayedDragData->ActiveOperation->DragOp->MoveMouse(InViewContainerGeometry, InMouseEvent)
220   Иначе
220     Если (DelayedDragData->DelayedDrag.AttemptDragStart(InMouseEvent))
222       Вызывает StartDragDrop(InViewContainerGeometry, InMouseEvent)
226   Вызывает Reply.CaptureMouse(InOwningWidget)
227   Возвращает Reply
230 Возвращает ICurveEditorToolExtension::OnMouseMove(InOwningWidget, InViewContainerGeometry, InMouseEvent)
```

<a id="sym-168141"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnFinishedPointerInput

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 233 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnFinishedPointerInput()
```

AST · строки 233–239

```
235 Если (DelayedDragData && DelayedDragData->ActiveOperation)
237   Вызывает DelayedDragData->ActiveOperation->DragOp->FinishedPointerInput()
```

<a id="sym-168142"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 241 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolActivated()
```

AST · строки 241–252

```
243 Если (UTransBuffer* Transactor = GEditor ? Cast<UTransBuffer>(GEditor->Trans) : nullptr)
245   Вызывает Transactor->OnTransactionStateChanged().AddRaw(this, &FCurveEditorLatticeTool::OnTransactionStateChanged)
248 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
250   Вызывает CurveEditorPin->Selection.OnSelectionChanged().AddRaw(this, &FCurveEditorLatticeTool::OnSelectionChanged)
```

<a id="sym-168143"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 254 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolDeactivated()
```

AST · строки 254–259

```
257 Вызывает LatticeDeformerState.Reset()
258 Вызывает UnregisterDelegates()
```

<a id="sym-168144"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 261 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 261–273

```
263 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
264 Если (CurveEditor)
266   Объявляет — FIsActionChecked MultiScaleToolIsActive = FIsActionChecked::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::IsToolActive, ToolID);
267   Объявляет — FExecuteAction ActivateMultiScaleTool = FExecuteAction::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::MakeToolActive, ToolID);
269   Вызывает CommandBindings->MapAction( FCurveEditorToolCommands::Get().ActivateLatticeTool, ActivateMultiScaleTool, FCanExecuteAction(), MultiScaleToolIsActive )
```

<a id="sym-168145"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 275 · function

```
FText UE::CurveEditorTools::FCurveEditorLatticeTool::GetLabel() const
```

AST · строки 275–278

```
277 Возвращает FCurveEditorToolCommands::Get().ActivateLatticeTool->GetLabel()
```

<a id="sym-168146"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 280 · function

```
FText UE::CurveEditorTools::FCurveEditorLatticeTool::GetDescription() const
```

AST · строки 280–283

```
282 Возвращает FCurveEditorToolCommands::Get().ActivateLatticeTool->GetDescription()
```

<a id="sym-168147"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 285 · function

```
FSlateIcon UE::CurveEditorTools::FCurveEditorLatticeTool::GetIcon() const
```

AST · строки 285–288

```
287 Возвращает FCurveEditorToolCommands::Get().ActivateLatticeTool->GetIcon()
```

<a id="sym-168148"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::AddReferencedObjects

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 290 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами UndoObject. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Collector.AddReferencedObject(UndoObject)
```

<a id="sym-168149"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::UpdateDeformerBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 295 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::UpdateDeformerBounds(const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 295–312

```
297 Если (LatticeDeformerState.IsSet())
299   Завершает вызов без значения
304 Объявляет — const FLatticeBounds Bounds = ComputeBounds(*InCurveEditor);
305 Если (Bounds.bIsVisible && !IsLatticeTooSmall(Bounds.MinValues, Bounds.MaxValues) && InCurveEditor->Selection.Count() > 1)
307   Вызывает LatticeDeformerState.Emplace(Bounds, InCurveEditor)
308   Вызывает LatticeDeformerState->CurveChangeListener.OnCurveModified().AddRaw(this, &FCurveEditorLatticeTool::OnCurvesModified)
309   Вызывает LatticeDeformerState->PanelRebuildListener.OnCurveViewRebuilt().AddRaw(this, &FCurveEditorLatticeTool::OnCurvePanelRebuilt)
310   Вызывает SaveUndoState(*InCurveEditor)
```

<a id="sym-168150"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvesModified

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 314 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvesModified()
```

AST · строки 314–321

```
317 Если (!LatticeDeformerState->bIsModifyingCurves)
319   Записывает в LatticeDeformerState->bHasRequestedRefresh значение true
```

<a id="sym-168151"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnSelectionChanged

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 323 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnSelectionChanged()
```

AST · строки 323–346

```
325 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
326 Если (!CurveEditorPin)
328   Завершает вызов без значения
333 Если (LatticeDeformerState && LatticeDeformerState->bIsModifyingCurves)
335   Вызывает SaveUndoState(*CurveEditorPin)
337 Иначе
337   Если (GIsTransacting && LatticeDeformerState)
339     Записывает в LatticeDeformerState->bHasRequestedRefresh значение true
341   Иначе
343     Вызывает CancelDrag()
344     Вызывает RecomputeLatticeGrid(CurveEditorPin.ToSharedRef())
```

<a id="sym-168152"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 348 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged(const FTransactionContext & Context,ETransactionStateEventType TransactionStateEvent)
```

AST · строки 348–376

```
352 Объявляет — UTransBuffer* TransBuffer = GEditor ? CastChecked<UTransBuffer>(GEditor->Trans) : nullptr;
353 Если (!TransBuffer || TransactionStateEvent != ETransactionStateEventType::UndoRedoFinalized)
355   Завершает вызов без значения
357 Объявляет — const TSharedRef<FTransaction>* CurrentTransaction = TransBuffer->UndoBuffer.FindByPredicate( [&Context](const TSharedRef<FTransaction>& Transaction) { return Transaction->GetOperationId() == Context.OperationId; });
371 Объявляет — const bool bAppliesToLattice = CurrentTransaction && CurrentTransaction->Get().ContainsObject(UndoObject);
372 Если (!bAppliesToLattice)
374   Вызывает RecomputeLatticeGrid()
```

<a id="sym-168153"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged::__anon8014bdc40402

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 359 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged::__anon8014bdc40402(const TSharedRef<FTransaction>& Transaction)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [&Context]
360 Возвращает Transaction->GetOperationId() == Context.OperationId
```

<a id="sym-168154"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 378 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid(const TSharedRef<FCurveEditor> & InCurveEditor,ELatticeUpdateFlags InRefreshFlags)
```

AST · строки 378–391

```
380 Если (EnumHasAnyFlags(InRefreshFlags, ELatticeUpdateFlags::TryRestoreBoundsFromUndo) && ApplyUndoState(*InCurveEditor))
383   Завершает вызов без значения
389 Вызывает LatticeDeformerState.Reset()
390 Вызывает UpdateDeformerBounds(InCurveEditor)
```

<a id="sym-168155"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeDrawData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 393 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeDrawData(const FGeometry & InViewContainerGeometry,const TSharedPtr<FCurveEditor> & InCurveEditor)
```

AST · строки 393–416

```
397 Записывает в DrawData->MatrixWidth значение GetGlobalDeformer().NumPointsInWidth()
398 Записывает в DrawData->ControlPoints значение ComputeDrawControlPoints(*InCurveEditor)
399 Объявляет — const bool bHasControlData = !DrawData->ControlPoints.IsEmpty();
400 Если (!bHasControlData)
402   Завершает вызов без значения
405 Записывает в DrawData->ControlEdges значение ComputeDrawControlEdges(DrawData->ControlPoints)
407 Объявляет — const bool bAnyMouseButtonsDown = !FSlateApplication::Get().GetPressedMouseButtons().IsEmpty();
408 Если (!DelayedDragData.IsSet() && !bAnyMouseButtonsDown)
410   Записывает в DrawData->HoverState значение ComputeLatticeHoverState( InViewContainerGeometry, FinalMouseScreenSpacePosition, DrawData->ControlPoints,DrawData->ControlEdges, GetGlobalDeformer().NumPointsInWidth(), GetGlobalDeformer().NumCells() )
```

<a id="sym-168156"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 418 · function

```
TArray<FVector2D> UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlPoints(const FCurveEditor & InCurveEditor) const
```

AST · строки 418–430

```
420 Вызывает check(LatticeDeformerState)
421 Объявляет — TArray<FVector2D> Result;
423 Объявляет — const TArray<FVector2D> ControlPoints = LatticeDeformerState->TransformControlPointsToCurveSpace();
424 Вызывает Result.SetNumUninitialized(ControlPoints.Num())
425 Если (!TransformViewToViewContainer(InCurveEditor, ControlPoints, Result))
427   Возвращает {}
429 Возвращает Result
```

<a id="sym-168157"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlEdges

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 432 · function

```
TArray<FLatticeControlEdge> UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlEdges(TConstArrayView<FVector2D> InControlPoints) const
```

AST · строки 432–442

```
434 Объявляет — TArray<FLatticeControlEdge> ControlEdges;
435 Вызывает ControlEdges.SetNumUninitialized(GetGlobalDeformer().NumEdges())
436 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < GetGlobalDeformer().NumEdges(); ++EdgeIndex)
438   Объявляет — const auto[Start, End] = GetGlobalDeformer().GetEdgeIndices(EdgeIndex);
439   Записывает в ControlEdges[EdgeIndex] значение FLatticeControlEdge(InControlPoints[Start], InControlPoints[End])
441 Возвращает ControlEdges
```

<a id="sym-168158"></a>

## UE::CurveEditorTools::LexViewMode

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 444 · function

```
FText UE::CurveEditorTools::LexViewMode(ECurveEditorViewID ViewMode)
```

AST · строки 444–453

```
446 Выбор ветви — switch (ViewMode)
448   Ветка ECurveEditorViewID::Absolute
448     Возвращает LOCTEXT("Absolute", "Absolute")
449   Ветка ECurveEditorViewID::Normalized
449     Возвращает LOCTEXT("Normalized", "Normalized")
450   Ветка ECurveEditorViewID::Stacked
450     Возвращает LOCTEXT("Stacked", "Stacked")
451   Ветка default
451     Возвращает LOCTEXT("Custom", "Custom")
```

<a id="sym-168159"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CancelDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 455 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::CancelDrag()
```

AST · строки 455–462

```
457 Если (DelayedDragData && DelayedDragData->ActiveOperation)
459   Вызывает DelayedDragData->ActiveOperation->DragOp->CancelDrag()
461 Вызывает DelayedDragData.Reset()
```

<a id="sym-168160"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::StartDragDrop

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 464 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::StartDragDrop(const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 464–473

```
466 Если (TOptional<FDragOpData> DragDrop = CreateDragDrop(DelayedDragData->Bounds, DelayedDragData->HoverState))
468   Записывает в DelayedDragData->ActiveOperation значение MoveTemp(*DragDrop)
469   Вызывает DelayedDragData->ActiveOperation->DragOp->BeginDrag( InViewContainerGeometry, InMouseEvent, DelayedDragData->DelayedDrag.GetInitialPosition() )
```

<a id="sym-168161"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 475 · function

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop(const FLatticeBounds & InBounds,const FLatticeHoverState & InHoverState)
```

AST · строки 475–493

```
479 Если (InHoverState.HoveredControlPoint)
481   Возвращает CreateDragDrop_Point(InBounds, *InHoverState.HoveredControlPoint)
483 Если (InHoverState.HoveredEdge)
485   Возвращает CreateDragDrop_Edge(InBounds, *InHoverState.HoveredEdge)
487 Если (InHoverState.HoveredCell)
489   Возвращает CreateDragDrop_Cell(InBounds, *InHoverState.HoveredCell)
492 Возвращает {}
```

<a id="sym-168162"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 495 · function

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point(const FLatticeBounds & InBounds,const int32 InControlPointIndex)
```

AST · строки 495–545

```
499 Операция — using FHandleMovedPoints = FLatticeDragOp_MoveControlPoints::FOnControlPointsMoved;
500 Объявляет — const TConstArrayView<FVector2D> ControlPoints = GetGlobalDeformer().GetControlPoints();
502 Объявляет — const auto MakeDelegate = [this, InControlPointIndex](EPropertyChangeType::Type ChangeType) { return FHandleMovedPoints::CreateLambda( [this, InControlPointIndex, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[1] { InControlPointIndex }; HandleDragPoints(&FCurveEditorLatticeTool::OnMoveControlPoint,Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } }); };
520 Объявляет — const FSimpleDelegate HandleBeginDrag = FSimpleDelegate::CreateLambda([this](){ LatticeDeformerState->bIsModifyingCurves = true; });
521 Объявляет — const FHandleMovedPoints HandleDrag = MakeDelegate(EPropertyChangeType::Interactive);
522 Объявляет — const FHandleMovedPoints HandleFinishDrag = MakeDelegate(EPropertyChangeType::ValueSet);
524 Объявляет — TUniquePtr<FLatticeDragOp> Op = MakeUnique<FLatticeDragOp_MoveControlPoints>( WeakCurveEditor, FControlPointArray{ ControlPoints[InControlPointIndex] }, InBounds, HandleBeginDrag, HandleDrag, HandleFinishDrag );
527 Объявляет — FDragOpData DragDrop( WeakCurveEditor, MoveTemp(Op), FText::Format(LOCTEXT("MoveControlPoint", "Move control point ({0})"), LexViewMode(WeakCurveEditor.Pin()->GetPanel()->GetViewMode())) );
532 Объявляет — const FCurveEditor& CurveEditor = *WeakCurveEditor.Pin();
533 Перебор — for (const TPair<FCurveModelID, FPerCurveLatticeData>& Pair : LatticeDeformerState->PerCurveData)
535   Объявляет — const FPerCurveDeformer2D& Deformer = Pair.Value.CurveDeformer;
536   Объявляет — TOptional<FLatticePointTangentsMirrorOp> MirrorOp = FLatticePointTangentsMirrorOp::MakeMirrorOpForDragLatticeControlPoint( InControlPointIndex, Pair.Key, Deformer, CurveEditor );
539   Если (MirrorOp)
541     Вызывает DragDrop.PointTangentMirroringOps.Add(Pair.Key, MoveTemp(*MirrorOp))
544 Возвращает DragDrop
```

<a id="sym-168163"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 503 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502(EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 503–519

```
502 Захват лямбды — [this, InControlPointIndex]
504 Возвращает FHandleMovedPoints::CreateLambda( [this, InControlPointIndex, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[1] { InControlPointIndex }; HandleDragPoints(&FCurveEditorLatticeTool::OnMoveControlPoint,Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } })
```

<a id="sym-168164"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502::__anon8014bdc40602

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 506 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502::__anon8014bdc40602(const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode)
```

Лямбда AST · строки 506–518

```
505 Захват лямбды — [this, InControlPointIndex, ChangeType]
507 Объявляет — const int32 Indices[1] { InControlPointIndex };
508 Вызывает HandleDragPoints(&FCurveEditorLatticeTool::OnMoveControlPoint,Indices, InNewControlPointPositions, ChangeType, InSnapMode)
509 Вызывает GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){})
512 Объявляет — const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet;
513 Если (bIsDragFinished)
515   Записывает в LatticeDeformerState->bIsModifyingCurves значение false
516   Вызывает SaveUndoState(*WeakCurveEditor.Pin())
```

<a id="sym-168165"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502::__anon8014bdc40602::__anon8014bdc40702

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 509 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40502::__anon8014bdc40602::__anon8014bdc40702(auto, auto)
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — []
509 Пустое тело функции.
```

<a id="sym-168166"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40802

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 520 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point::__anon8014bdc40802()
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [this]
520 Записывает в LatticeDeformerState->bIsModifyingCurves значение true
```

<a id="sym-168167"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 547 · function

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge(const FLatticeBounds & InBounds,int32 InEdgeIndex)
```

AST · строки 547–598

```
551 Операция — using FHandleMovedPoints = FLatticeDragOp_MoveControlPoints::FOnControlPointsMoved;
552 Объявляет — const TConstArrayView<FVector2D> ControlPoints = GetGlobalDeformer().GetControlPoints();
553 Объявляет — const FEdgeVertexIndices EdgeIndices = GetGlobalDeformer().GetEdgeIndices(InEdgeIndex);
554 Объявляет — const auto MakeDelegate = [this, EdgeIndices](EPropertyChangeType::Type ChangeType) { return FHandleMovedPoints::CreateLambda( [this, EdgeIndices, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[2]{ EdgeIndices.Start, EdgeIndices.End }; HandleDragPoints(&FCurveEditorLatticeTool::OnMoveEdge, Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } }); };
572 Объявляет — const FSimpleDelegate HandleBeginDrag = FSimpleDelegate::CreateLambda([this](){ LatticeDeformerState->bIsModifyingCurves = true; });
573 Объявляет — const FHandleMovedPoints HandleDrag = MakeDelegate(EPropertyChangeType::Interactive);
574 Объявляет — const FHandleMovedPoints HandleFinishDrag = MakeDelegate(EPropertyChangeType::ValueSet);
576 Объявляет — FControlPointArray EdgePoints{ ControlPoints[EdgeIndices.Start], ControlPoints[EdgeIndices.End] };
577 Объявляет — TUniquePtr<FLatticeDragOp> Op = MakeUnique<FLatticeDragOp_MoveControlPoints>( WeakCurveEditor, MoveTemp(EdgePoints), InBounds, HandleBeginDrag, HandleDrag, HandleFinishDrag );
580 Объявляет — FDragOpData DragDrop( WeakCurveEditor, MoveTemp(Op), FText::Format(LOCTEXT("MoveEdge", "Move edge ({0})"), LexViewMode(WeakCurveEditor.Pin()->GetPanel()->GetViewMode())) );
585 Объявляет — const FCurveEditor& CurveEditor = *WeakCurveEditor.Pin();
586 Перебор — for (const TPair<FCurveModelID, FPerCurveLatticeData>& Pair : LatticeDeformerState->PerCurveData)
588   Объявляет — const FPerCurveDeformer2D& Deformer = Pair.Value.CurveDeformer;
589   Объявляет — TOptional<FLatticeEdgeTangentsMirrorOp> MirrorOp = FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge( InEdgeIndex, Pair.Key, Deformer, CurveEditor );
592   Если (MirrorOp)
594     Вызывает DragDrop.EdgeTangentMirroringOps.Emplace(Pair.Key, MoveTemp(*MirrorOp))
597 Возвращает DragDrop
```

<a id="sym-168168"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 555 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902(EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 555–571

```
554 Захват лямбды — [this, EdgeIndices]
556 Возвращает FHandleMovedPoints::CreateLambda( [this, EdgeIndices, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[2]{ EdgeIndices.Start, EdgeIndices.End }; HandleDragPoints(&FCurveEditorLatticeTool::OnMoveEdge, Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } })
```

<a id="sym-168169"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902::__anon8014bdc40a02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 558 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902::__anon8014bdc40a02(const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode)
```

Лямбда AST · строки 558–570

```
557 Захват лямбды — [this, EdgeIndices, ChangeType]
559 Объявляет — const int32 Indices[2]{ EdgeIndices.Start, EdgeIndices.End };
560 Вызывает HandleDragPoints(&FCurveEditorLatticeTool::OnMoveEdge, Indices, InNewControlPointPositions, ChangeType, InSnapMode)
561 Вызывает GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){})
564 Объявляет — const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet;
565 Если (bIsDragFinished)
567   Записывает в LatticeDeformerState->bIsModifyingCurves значение false
568   Вызывает SaveUndoState(*WeakCurveEditor.Pin())
```

<a id="sym-168170"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902::__anon8014bdc40a02::__anon8014bdc40b02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 561 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40902::__anon8014bdc40a02::__anon8014bdc40b02(auto, auto)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Пустое тело функции.
```

<a id="sym-168171"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40c02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 572 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge::__anon8014bdc40c02()
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [this]
572 Записывает в LatticeDeformerState->bIsModifyingCurves значение true
```

<a id="sym-168172"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 600 · function

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell(const FLatticeBounds & InBounds,int32 InCellIndex)
```

AST · строки 600–639

```
604 Операция — using FHandleMovedPoints = FLatticeDragOp_MoveControlPoints::FOnControlPointsMoved;
605 Объявляет — const TConstArrayView<FVector2D> ControlPoints = GetGlobalDeformer().GetControlPoints();
607 Объявляет — const FCellVertexIndices CellIndices = GetGlobalDeformer().GetCellIndices(InCellIndex);
608 Объявляет — const auto MakeDelegate = [this, CellIndices](EPropertyChangeType::Type ChangeType) { return FHandleMovedPoints::CreateLambda( [this, CellIndices, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[4]{ CellIndices.TopLeft, CellIndices.TopRight, CellIndices.BottomRight, CellIndices.BottomLeft }; HandleDragPoints(&FCurveEditorLatticeTool::OnSetControlPoints, Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } }); };
626 Объявляет — const FSimpleDelegate HandleBeginDrag = FSimpleDelegate::CreateLambda([this](){ LatticeDeformerState->bIsModifyingCurves = true; });
627 Объявляет — const FHandleMovedPoints HandleDrag = MakeDelegate(EPropertyChangeType::Interactive);
628 Объявляет — const FHandleMovedPoints HandleFinishDrag = MakeDelegate(EPropertyChangeType::ValueSet);
630 Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = CellIndices;
631 Объявляет — FControlPointArray CellPoints{ ControlPoints[TopLeft], ControlPoints[TopRight], ControlPoints[BottomRight], ControlPoints[BottomLeft] };
632 Объявляет — TUniquePtr<FLatticeDragOp> Op = MakeUnique<FLatticeDragOp_MoveControlPoints>( WeakCurveEditor, MoveTemp(CellPoints), InBounds, HandleBeginDrag, HandleDrag, HandleFinishDrag );
635 Возвращает FDragOpData( WeakCurveEditor, MoveTemp(Op), FText::Format(LOCTEXT("MoveCell", "Move cell ({0})"), LexViewMode(WeakCurveEditor.Pin()->GetPanel()->GetViewMode())) )
```

<a id="sym-168173"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 609 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02(EPropertyChangeType::Type ChangeType)
```

Лямбда AST · строки 609–625

```
608 Захват лямбды — [this, CellIndices]
610 Возвращает FHandleMovedPoints::CreateLambda( [this, CellIndices, ChangeType](const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode) { const int32 Indices[4]{ CellIndices.TopLeft, CellIndices.TopRight, CellIndices.BottomRight, CellIndices.BottomLeft }; HandleDragPoints(&FCurveEditorLatticeTool::OnSetControlPoints, Indices, InNewControlPointPositions, ChangeType, InSnapMode); GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){}); // When the drag is finished, save where the lattice is so its shape can be transacted correctly. const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet; if (bIsDragFinished) { LatticeDeformerState->bIsModifyingCurves = false; SaveUndoState(*WeakCurveEditor.Pin()); } })
```

<a id="sym-168174"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02::__anon8014bdc40e02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 612 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02::__anon8014bdc40e02(const TConstArrayView<FVector2D>& InNewControlPointPositions, EKeyMoveMode InSnapMode)
```

Лямбда AST · строки 612–624

```
611 Захват лямбды — [this, CellIndices, ChangeType]
613 Объявляет — const int32 Indices[4]{ CellIndices.TopLeft, CellIndices.TopRight, CellIndices.BottomRight, CellIndices.BottomLeft };
614 Вызывает HandleDragPoints(&FCurveEditorLatticeTool::OnSetControlPoints, Indices, InNewControlPointPositions, ChangeType, InSnapMode)
615 Вызывает GetGlobalDeformer().UpdateControlPoints(Indices, InNewControlPointPositions, [](auto, auto){})
618 Объявляет — const bool bIsDragFinished = ChangeType == EPropertyChangeType::ValueSet;
619 Если (bIsDragFinished)
621   Записывает в LatticeDeformerState->bIsModifyingCurves значение false
622   Вызывает SaveUndoState(*WeakCurveEditor.Pin())
```

<a id="sym-168175"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02::__anon8014bdc40e02::__anon8014bdc40f02

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 615 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc40d02::__anon8014bdc40e02::__anon8014bdc40f02(auto, auto)
```

Лямбда AST · строки 615–615

```
615 Захват лямбды — []
615 Пустое тело функции.
```

<a id="sym-168176"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc41002

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 626 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell::__anon8014bdc41002()
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — [this]
626 Записывает в LatticeDeformerState->bIsModifyingCurves значение true
```

<a id="sym-168177"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleDragPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 641 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleDragPoints(FMovePointsSignature InMovePointsCallback,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPoints,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

AST с фрагментами · строки 641–675

```
647 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
648 Если (!CurveEditorPin)
650   Завершает вызов без значения
653 Если (!DelayedDragData->ActiveOperation->bSavedUndoState)
655   Записывает в DelayedDragData->ActiveOperation->bSavedUndoState значение true
656   Вызывает UndoObject->Modify()
659 Перебор — for (TPair<FCurveModelID, FPerCurveLatticeData>& Pair : LatticeDeformerState->PerCurveData)
661   Объявляет — FCurveModel* CurveModel = CurveEditorPin->FindCurve(Pair.Key);
662   Если (!CurveModel)
664     Переходит к следующей итерации — continue;
670   Объявляет — const TArray<FVector2D> CurveRelativeControlPoints = TransformPoints(Pair.Value.GlobalDeformerToCurveDeformer, InNewControlPoints);
672   Объявляет — FPerCurveDeformer2D& PerCurveDeformer = Pair.Value.CurveDeformer;
673   Вызывает (this->*InMovePointsCallback)(PerCurveDeformer, *CurveModel, InVertexIndices, CurveRelativeControlPoints, InChangeType, InSnapMode)
```

<a id="sym-168178"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 677 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite(int32 InEdgeIndex)
```

AST · строки 677–698

```
679 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
680 Объявляет — const TOptional<FMoveEdgeToOppositeData> MoveData = ComputeMoveEdgeToOppositeData(GetGlobalDeformer(), InEdgeIndex);
681 Если (!CurveEditorPin || !MoveData)
683   Завершает вызов без значения
687 Перебор — for (TPair<FCurveModelID, FPerCurveLatticeData>& Pair : LatticeDeformerState->PerCurveData)
689   Если (FCurveModel* Curve = CurveEditorPin->FindCurve(Pair.Key))
691     Вызывает MoveEdgeToOpposite(Pair.Value.CurveDeformer, *Curve, *CurveEditorPin, InEdgeIndex)
696 Объявляет — const auto NoOp = [](auto, auto){};
697 Вызывает GetGlobalDeformer().UpdateControlPoints({ MoveData->EdgeIndices.Start, MoveData->EdgeIndices.End }, MoveData->EdgeControlPoints.Points, NoOp)
```

<a id="sym-168179"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite::__anon8014bdc41102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 696 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite::__anon8014bdc41102(auto, auto)
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — []
696 Пустое тело функции.
```

<a id="sym-168180"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMirrorGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 700 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMirrorGrid()
```

AST · строки 700–721

```
702 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin();
703 Если (!CurveEditorPin)
705   Завершает вызов без значения
709 Перебор — for (TPair<FCurveModelID, FPerCurveLatticeData>& Pair : LatticeDeformerState->PerCurveData)
711   Если (FCurveModel* Curve = CurveEditorPin->FindCurve(Pair.Key))
713     Вызывает MirrorGrid(Pair.Value.CurveDeformer, *Curve, *CurveEditorPin)
719 Вызывает LatticeDeformerState.Reset()
720 Вызывает UpdateDeformerBounds(CurveEditorPin.ToSharedRef())
```

<a id="sym-168181"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveControlPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 723 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveControlPoint(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPointPositions,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

AST · строки 723–739

```
729 Вызывает check(InVertexIndices.Num() == 1 && InNewControlPointPositions.Num() == 1)
730 Вызывает ensure(LatticeDeformerState->bIsModifyingCurves)
732 Объявляет — const FCurveModelID& CurveId = *InCurveModel.GetId();
733 Если (FLatticePointTangentsMirrorOp* MirrorOp = DelayedDragData->ActiveOperation->PointTangentMirroringOps.Find(CurveId))
735   Вызывает MirrorOp->OnMovePoint(InNewControlPointPositions[0], *WeakCurveEditor.Pin())
738 Вызывает OnSetControlPoints(InDeformer, InCurveModel, InVertexIndices, InNewControlPointPositions, InChangeType, InSnapMode)
```

<a id="sym-168182"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 741 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveEdge(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPointPositions,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

AST · строки 741–757

```
747 Вызывает check(InVertexIndices.Num() == 2 && InNewControlPointPositions.Num() == 2)
748 Вызывает ensure(LatticeDeformerState->bIsModifyingCurves)
750 Объявляет — const FCurveModelID& CurveId = *InCurveModel.GetId();
751 Если (FLatticeEdgeTangentsMirrorOp* MirrorOp = DelayedDragData->ActiveOperation->EdgeTangentMirroringOps.Find(CurveId))
753   Вызывает MirrorOp->OnMoveEdge(InNewControlPointPositions, *WeakCurveEditor.Pin())
756 Вызывает OnSetControlPoints(InDeformer, InCurveModel, InVertexIndices, InNewControlPointPositions, InChangeType, InSnapMode)
```

<a id="sym-168183"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 759 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

AST · строки 759–804

```
765 Вызывает ensure(LatticeDeformerState->bIsModifyingCurves)
767 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
768 Объявляет — const TOptional<FCurvePointSnapper> Snapper = CurveEditor ? FCurvePointSnapper::MakeSnapper(*CurveEditor, InCurveModel.GetOrInitId()) : TOptional<FCurvePointSnapper>{};
769 Если (!CurveEditor || !Snapper)
771   Завершает вызов без значения
776 Объявляет — TArray<FKeyHandle> Handles;
777 Объявляет — TArray<FKeyPosition> Keys;
780 Объявляет — const int32 NumKeys = InDeformer.NumKeys();
781 Вызывает Handles.Reserve(NumKeys)
782 Вызывает Keys.Reserve(NumKeys)
784 Вызывает InDeformer.UpdateControlPoints(InControlPointsToUpdate, InNewControlPoints, [InSnapMode, &Snapper, &Handles, &Keys](const FLatticePointMetaData& MetaData, const FVector2D& KeyPosition) { Handles.Add(MetaData.KeyHandle); const FKeyPosition& Original = MetaData.OriginalPosition; const FKeyPosition Position { EnumHasAnyFlags(InSnapMode, EKeyMoveMode::IgnoreX) ? Original.InputValue : KeyPosition.X, EnumHasAnyFlags(InSnapMode, EKeyMoveMode::IgnoreY) ? Original.OutputValue : KeyPosition.Y, }; Keys.Add(Snapper->SnapKey(Position, InSnapMode)); })
803 Вызывает InCurveModel.SetKeyPositions(Handles, Keys, InChangeType)
```

<a id="sym-168184"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints::__anon8014bdc41202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 786 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints::__anon8014bdc41202(const FLatticePointMetaData& MetaData, const FVector2D& KeyPosition)
```

Лямбда AST · строки 786–795

```
785 Захват лямбды — [InSnapMode, &Snapper, &Handles, &Keys]
787 Вызывает Handles.Add(MetaData.KeyHandle)
788 Объявляет — const FKeyPosition& Original = MetaData.OriginalPosition;
789 Объявляет — const FKeyPosition Position { EnumHasAnyFlags(InSnapMode, EKeyMoveMode::IgnoreX) ? Original.InputValue : KeyPosition.X, EnumHasAnyFlags(InSnapMode, EKeyMoveMode::IgnoreY) ? Original.OutputValue : KeyPosition.Y, };
794 Вызывает Keys.Add(Snapper->SnapKey(Position, InSnapMode))
```

<a id="sym-168185"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::MoveEdgeToOpposite

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 806 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::MoveEdgeToOpposite(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,FCurveEditor & InCurveEditor,int32 InEdgeIndex)
```

AST · строки 806–832

```
808 Объявляет — const TOptional<FMoveEdgeToOppositeData> MoveData = ComputeMoveEdgeToOppositeData(InDeformer, InEdgeIndex);
809 Если (!MoveData)
811   Завершает вызов без значения
814 Объявляет — const TGuardValue Guard(LatticeDeformerState->bIsModifyingCurves, true);
817 Объявляет — const FCurveEditor& CurveEditor = *WeakCurveEditor.Pin();
818 Объявляет — TOptional<FLatticeEdgeTangentsMirrorOp> MirrorOp = FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge( MoveData->OppositeEdgeIndex, *InCurveModel.GetId(), InDeformer, CurveEditor );
821 Если (MirrorOp)
823   Вызывает MirrorOp->OnMoveEdge(MoveData->EdgeControlPoints.Points, CurveEditor)
827 Вызывает OnSetControlPoints( InDeformer, InCurveModel, { MoveData->EdgeIndices.Start, MoveData->EdgeIndices.End }, MoveData->EdgeControlPoints.Points, EPropertyChangeType::ValueSet )
```

<a id="sym-168186"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 834 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,FCurveEditor & InCurveEditor)
```

AST · строки 834–850

```
837 Если (InDeformer.NumCells() != 1)
839   Завершает вызов без значения
842 Объявляет — TArray<FKeyHandle> Keys;
843 Объявляет — const TConstArrayView<FLatticePointMetaData> CellMetaData = InDeformer.GetCellMetaData(0);
844 Вызывает Algo::Transform(CellMetaData, Keys, [](const FLatticePointMetaData& MetaData){ return MetaData.KeyHandle; })
846 Объявляет — const auto[Min, Max] = CurveEditor::FindMinMaxHeight(Keys, InCurveModel);
847 Объявляет — const double Midpoint = Min + (Max - Min) * 0.5;
848 Вызывает CurveEditor::MirrorTangents(Keys, *InCurveModel.GetId(), Min, Max, Midpoint, InCurveEditor)
849 Вызывает CurveEditor::MirrorKeyPositions(Keys, *InCurveModel.GetId(), Min, Max, Midpoint, InCurveEditor)
```

<a id="sym-168187"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid::__anon8014bdc41302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 844 · function

```
UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid::__anon8014bdc41302(const FLatticePointMetaData& MetaData)
```

Лямбда AST · строки 844–844

```
844 Захват лямбды — []
844 Возвращает MetaData.KeyHandle
```

<a id="sym-168188"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeHoverStateForLeftClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 853 · function

```
requires std::is_invocable_r_v<bool,TCallback,const FLatticeHoverState &,const FLatticeBounds &,const FCurveEditor &> bool UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeHoverStateForLeftClick(const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent,TCallback && InCallback)
```

AST · строки 853–876

```
857 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
858 Если (!CurveEditor || !LatticeDeformerState.IsSet())
860   Возвращает false
863 Объявляет — const FLatticeBounds Bounds = ComputeBounds(*CurveEditor);
864 Если (Bounds.bIsVisible && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
866   Объявляет — const TArray<FVector2D> ControlPointsInSlate = ComputeDrawControlPoints(*CurveEditor);
867   Объявляет — const FLatticeHoverState HoverState = ComputeLatticeHoverState( InViewContainerGeometry, InMouseEvent.GetScreenSpacePosition(), ControlPointsInSlate, ComputeDrawControlEdges(ControlPointsInSlate), GetGlobalDeformer().NumPointsInWidth(), GetGlobalDeformer().NumCells() );
872   Возвращает InCallback(HoverState, Bounds, *CurveEditor)
875 Возвращает false
```

<a id="sym-168189"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::UnregisterDelegates

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 878 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::UnregisterDelegates() const
```

AST · строки 878–889

```
880 Если (UTransBuffer* Transactor = GEditor ? Cast<UTransBuffer>(GEditor->Trans) : nullptr)
882   Вызывает Transactor->OnTransactionStateChanged().RemoveAll(this)
885 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
887   Вызывает CurveEditorPin->Selection.OnSelectionChanged().RemoveAll(this)
```

<a id="sym-168190"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::SaveUndoState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 891 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::SaveUndoState(const FCurveEditor & InCurveEditor)
```

AST · строки 891–901

```
893 Если (ensure(LatticeDeformerState) && GUndo)
895   Вызывает UndoObject->Modify()
896   Записывает в UndoObject->Snapshot значение TakeSnapshot( InCurveEditor, LatticeDeformerState->ControlPointToCurveSpace, LatticeDeformerState->GlobalDeformer, LatticeDeformerState->PerCurveData )
```

<a id="sym-168191"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ApplyUndoState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.cpp, строка 903 · function

```
bool UE::CurveEditorTools::FCurveEditorLatticeTool::ApplyUndoState(FCurveEditor & InCurveEditor)
```

AST · строки 903–924

```
905 Если (!LatticeDeformerState)
907   Возвращает false
910 Объявляет — const bool bWereViewModesCompatible = ApplySnapshot( UndoObject->Snapshot, InCurveEditor, LatticeDeformerState->ControlPointToCurveSpace, LatticeDeformerState->GlobalDeformer, LatticeDeformerState->PerCurveData );
918 Если (!bWereViewModesCompatible)
920   Вызывает LatticeDeformerState.Reset()
923 Возвращает bWereViewModesCompatible
```

<a id="sym-168192"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 49 · prototype

```
UE::CurveEditorTools::FCurveEditorLatticeTool::FCurveEditorLatticeTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168130)

<a id="sym-168193"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::Tick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 53 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::Tick(const FGeometry & InViewContainerGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0169.md#sym-168133)

Комментарий исходника

```
~ Begin ICurveEditorToolExtension Interface
```

<a id="sym-168194"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 54 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InViewContainerGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168134)

<a id="sym-168195"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 55 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168135)

<a id="sym-168196"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 56 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonDown(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168137)

<a id="sym-168197"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 57 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseButtonUp(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168139)

<a id="sym-168198"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 58 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorLatticeTool::OnMouseMove(TSharedRef<SWidget> InOwningWidget,const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168140)

<a id="sym-168199"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnFinishedPointerInput

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 59 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-0169.md#sym-168141)

<a id="sym-168200"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 60 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolActivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168142)

<a id="sym-168201"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 61 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnToolDeactivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168143)

<a id="sym-168202"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 62 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168144)

<a id="sym-168203"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 63 · prototype

```
FText UE::CurveEditorTools::FCurveEditorLatticeTool::GetLabel() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168145)

<a id="sym-168204"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 64 · prototype

```
FText UE::CurveEditorTools::FCurveEditorLatticeTool::GetDescription() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168146)

<a id="sym-168205"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 65 · prototype

```
FSlateIcon UE::CurveEditorTools::FCurveEditorLatticeTool::GetIcon() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168147)

<a id="sym-168206"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::AddReferencedObjects

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 69 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0169.md#sym-168148)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-168207"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetReferencerName

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 70 · function

```
FString UE::CurveEditorTools::FCurveEditorLatticeTool::GetReferencerName() const
```

Возвращает результат FString с аргументами "FCurveEditorLatticeTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает FString("FCurveEditorLatticeTool")
```

<a id="sym-168208"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::UpdateDeformerBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 96 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::UpdateDeformerBounds(const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168149)

Комментарий исходника

```
Creates or destroys LatticeDeformer based on the selection.
```

<a id="sym-168209"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvesModified

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 99 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvesModified()
```

[Разбор связанной реализации](symbols-0169.md#sym-168150)

Комментарий исходника

```
Updates the bounds after the user has externally moved the keys, e.g. MMB move keys, etc.
```

<a id="sym-168210"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnSelectionChanged

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 101 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0169.md#sym-168151)

Комментарий исходника

```
Skips recomputing the bounds if the selection was changed due us modifying curves (e.g. because of stacked keys being removed)
```

<a id="sym-168211"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvePanelRebuilt

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 103 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnCurvePanelRebuilt()
```

Передаёт управление RecomputeLatticeGrid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает RecomputeLatticeGrid()
```

<a id="sym-168212"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 105 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnTransactionStateChanged(const FTransactionContext & TransactionContext,ETransactionStateEventType TransactionStateEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168152)

<a id="sym-168213"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 108 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid(const TSharedRef<FCurveEditor> & InCurveEditor,ELatticeUpdateFlags InRefreshFlags=ELatticeUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0169.md#sym-168154)

Комментарий исходника

```
Call this if the keys have externally moved. Tries to fit the lattice grid over the keys or reconstructs a new rectangular one if not possible.
```

<a id="sym-168214"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 109 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid(ELatticeUpdateFlags InRefreshFlags=ELatticeUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0169.md#sym-168238)

<a id="sym-168215"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeDrawData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 112 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeDrawData(const FGeometry & InViewContainerGeometry,const TSharedPtr<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168155)

Комментарий исходника

```
Recomputes all draw data.
```

<a id="sym-168216"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 114 · prototype

```
TArray<FVector2D> UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlPoints(const FCurveEditor & InCurveEditor) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168156)

Комментарий исходника

```
Populates the control points and edges.
```

<a id="sym-168217"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlEdges

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 115 · prototype

```
TArray<FLatticeControlEdge> UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeDrawControlEdges(TConstArrayView<FVector2D> InControlPoints) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168157)

<a id="sym-168218"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CancelDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 118 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::CancelDrag()
```

[Разбор связанной реализации](symbols-0169.md#sym-168159)

Комментарий исходника

```
Stops the active drag operation.
```

<a id="sym-168219"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::StartDragDrop

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 120 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::StartDragDrop(const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168160)

Комментарий исходника

```
Creates a drag-drop operation based on the hover state.
```

<a id="sym-168220"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 122 · prototype

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop(const FLatticeBounds & InBounds,const FLatticeHoverState & InHoverState)
```

[Разбор связанной реализации](symbols-0169.md#sym-168161)

Комментарий исходника

```
Starts a new drag drop operation based on whether a control point, edge, or cell is hovered.
```

<a id="sym-168221"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 123 · prototype

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Point(const FLatticeBounds & InBounds,int32 InControlPointIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168162)

<a id="sym-168222"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 124 · prototype

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Edge(const FLatticeBounds & InBounds,int32 InEdgeIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168167)

<a id="sym-168223"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 125 · prototype

```
TOptional<FDragOpData> UE::CurveEditorTools::FCurveEditorLatticeTool::CreateDragDrop_Cell(const FLatticeBounds & InBounds,int32 InCellIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168172)

<a id="sym-168224"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleDragPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 134 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleDragPoints(FMovePointsSignature InMovePointsCallback,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPoints,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168177)

Комментарий исходника

```
Handles dragging a control point, edge, or the lattice center.
```

<a id="sym-168225"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 139 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMoveEdgeToOpposite(int32 InEdgeIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168178)

Комментарий исходника

```
Handles double-clicking an edge.
```

<a id="sym-168226"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMirrorGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 141 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::HandleMirrorGrid()
```

[Разбор связанной реализации](symbols-0169.md#sym-168180)

Комментарий исходника

```
Handles double-clicking the lattice center.
```

<a id="sym-168227"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveControlPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 144 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveControlPoint(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPointPositions,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168181)

Комментарий исходника

```
Called when a control point is dragged.
```

<a id="sym-168228"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 149 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnMoveEdge(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InVertexIndices,TConstArrayView<FVector2D> InNewControlPointPositions,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168182)

Комментарий исходника

```
Called when an edge is dragged.
```

<a id="sym-168229"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 154 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::OnSetControlPoints(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints,EPropertyChangeType::Type InChangeType,EKeyMoveMode InSnapMode=EKeyMoveMode::Unrestricted)
```

[Разбор связанной реализации](symbols-0169.md#sym-168183)

Комментарий исходника

```
Generic function for updating control points.
```

<a id="sym-168230"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::MoveEdgeToOpposite

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 161 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::MoveEdgeToOpposite(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,FCurveEditor & InCurveEditor,int32 InEdgeIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168185)

Комментарий исходника

```
Moves the clicked edge to the opposite edge, effectively flattening the curve sections.
```

<a id="sym-168231"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 163 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::MirrorGrid(FPerCurveDeformer2D & InDeformer,FCurveModel & InCurveModel,FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168186)

Комментарий исходника

```
Mirrors all points in the grid across an imaginary, x-axis aligned edge going through the grid center. Only if the grid consists of a single cell.
```

<a id="sym-168232"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetGlobalDeformer

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 165 · function

```
const FLatticeDeformer2D & UE::CurveEditorTools::FCurveEditorLatticeTool::GetGlobalDeformer() const
```

Границы Ctags · строки 165–165

```
165 Возвращает LatticeDeformerState->GlobalDeformer
```

<a id="sym-168233"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::GetGlobalDeformer

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 166 · function

```
FLatticeDeformer2D & UE::CurveEditorTools::FCurveEditorLatticeTool::GetGlobalDeformer()
```

Границы Ctags · строки 166–166

```
166 Возвращает LatticeDeformerState->GlobalDeformer
```

<a id="sym-168234"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeHoverStateForLeftClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 172 · prototype

```
requires std::is_invocable_r_v<bool,TCallback,const FLatticeHoverState &,const FLatticeBounds &,const FCurveEditor &> bool UE::CurveEditorTools::FCurveEditorLatticeTool::ComputeHoverStateForLeftClick(const FGeometry & InViewContainerGeometry,const FPointerEvent & InMouseEvent,TCallback && InCallback)
```

[Разбор связанной реализации](symbols-0169.md#sym-168188)

Комментарий исходника

```
Invokes InCallback if there is a lattice grid shown and the user left clicks somewhere.
@return False if InCallback was not invoked. Otherwise, whatever InCallback returned.
```

<a id="sym-168235"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::UnregisterDelegates

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 175 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::UnregisterDelegates() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168189)

Комментарий исходника

```
Shared logic for unregistering global delegates.
```

<a id="sym-168236"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::SaveUndoState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 178 · prototype

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::SaveUndoState(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168190)

Комментарий исходника

```
Saves the undo state in the undo object.
```

<a id="sym-168237"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::ApplyUndoState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 179 · prototype

```
bool UE::CurveEditorTools::FCurveEditorLatticeTool::ApplyUndoState(FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168191)

<a id="sym-168238"></a>

## UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/CurveEditorLatticeTool.h, строка 182 · function

```
void UE::CurveEditorTools::FCurveEditorLatticeTool::RecomputeLatticeGrid(ELatticeUpdateFlags InRefreshFlags)
```

AST · строки 182–188

```
184 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Pin())
186   Вызывает RecomputeLatticeGrid(CurveEditorPin.ToSharedRef(), InRefreshFlags)
```

<a id="sym-168239"></a>

## UE::CurveEditorTools::FDelayedDragData::FDelayedDragData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/DelayedDragData.h, строка 27 · function

```
UE::CurveEditorTools::FDelayedDragData::FDelayedDragData(const FVector2D & InInitialPosition,const FKey & InEffectiveKey,const FLatticeBounds & InBounds,const FLatticeHoverState & InHoverState)
```

AST · строки 27–31

```
30 Инициализирует — : DelayedDrag(InInitialPosition, InEffectiveKey), Bounds(InBounds), HoverState(InHoverState)
31 Пустое тело функции.
```

<a id="sym-168240"></a>

## UE::CurveEditorTools::FDragOpData::__anoncd5a571d0102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/DragOpData.h, строка 36 · function

```
UE::CurveEditorTools::FDragOpData::__anoncd5a571d0102
```

Лямбда AST · строки 36–44

```
35 Захват лямбды — [InCurveEditor]
37 Объявляет — using namespace UE::CurveEditor;
38 Возвращает MakeUnique<FScopedCurveChange>( FCurvesSnapshotBuilder( InCurveEditor, ECurveChangeFlags::MoveKeysAndRemoveStackedKeys | ECurveChangeFlags::KeyAttributes ).TrackSelectedCurves() )
```

<a id="sym-168241"></a>

## UE::CurveEditorTools::FDragOpData::FDragOpData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/DragOpData.h, строка 32 · function

```
UE::CurveEditorTools::FDragOpData::FDragOpData(TWeakPtr<FCurveEditor> InCurveEditor,TUniquePtr<FLatticeDragOp> DragOp,const FText & TransactionText)
```

AST · строки 32–45

```
33 Инициализирует — : DragOp(MoveTemp(DragOp)) , Transaction(MakeUnique<FScopedTransaction>(TEXT("CurveEditorLatticeTool"), TransactionText, nullptr)) , KeyChange([InCurveEditor] { using namespace UE::CurveEditor; return MakeUnique<FScopedCurveChange>( FCurvesSnapshotBuilder( InCurveEditor, ECurveChangeFlags::MoveKeysAndRemoveStackedKeys | ECurveChangeFlags::KeyAttributes ).TrackSelectedCurves() ); }())
45 Пустое тело функции.
```

<a id="sym-168242"></a>

## UE::CurveEditorTools::ENUM_CLASS_FLAGS

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/EKeyMoveMode.h, строка 23 · prototype

```
UE::CurveEditorTools::ENUM_CLASS_FLAGS(EKeyMoveMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-168243"></a>

## UE::CurveEditorTools::FLatticeDragOp::FLatticeDragOp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 9 · function

```
UE::CurveEditorTools::FLatticeDragOp::FLatticeDragOp(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 9–12

```
10 Инициализирует — : CurveEditor(MoveTemp(InCurveEditor)) , InitialMousePosition()
12 Пустое тело функции.
```

<a id="sym-168244"></a>

## UE::CurveEditorTools::FLatticeDragOp::BeginDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 14 · function

```
void UE::CurveEditorTools::FLatticeDragOp::BeginDrag(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,const FVector2D & InInitialMousePosition)
```

AST · строки 14–19

```
16 Записывает в InitialMousePosition значение LastMousePosition = InMouseEvent.GetScreenSpacePosition()
17 Вызывает AccumulateMouseMovement(InGeometry, InMouseEvent)
18 Вызывает OnBeginDrag(InGeometry, InitialMousePosition, AccumulatedMouseMovement->LastDragMode)
```

<a id="sym-168245"></a>

## UE::CurveEditorTools::FLatticeDragOp::MoveMouse

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 21 · function

```
void UE::CurveEditorTools::FLatticeDragOp::MoveMouse(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Передаёт управление AccumulateMouseMovement с аргументами InGeometry, InMouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает AccumulateMouseMovement(InGeometry, InMouseEvent)
```

<a id="sym-168246"></a>

## UE::CurveEditorTools::FLatticeDragOp::FinishedPointerInput

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 26 · function

```
void UE::CurveEditorTools::FLatticeDragOp::FinishedPointerInput()
```

AST · строки 26–33

```
28 Если (AccumulatedMouseMovement)
30   Вызывает OnMoveMouse(AccumulatedMouseMovement->CachedGeometry, AccumulatedMouseMovement->AccumulatedPosition, AccumulatedMouseMovement->LastDragMode)
31   Вызывает AccumulatedMouseMovement.Reset()
```

<a id="sym-168247"></a>

## UE::CurveEditorTools::FLatticeDragOp::EndDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 35 · function

```
void UE::CurveEditorTools::FLatticeDragOp::EndDrag(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 35–41

```
38 Вызывает AccumulateMouseMovement(InGeometry, InMouseEvent)
39 Вызывает OnEndDrag(InGeometry, AccumulatedMouseMovement->AccumulatedPosition, AccumulatedMouseMovement->LastDragMode)
40 Вызывает AccumulatedMouseMovement.Reset()
```

<a id="sym-168248"></a>

## UE::CurveEditorTools::FLatticeDragOp::CancelDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 43 · function

```
void UE::CurveEditorTools::FLatticeDragOp::CancelDrag()
```

Передаёт управление OnCancelDrag без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnCancelDrag()
```

<a id="sym-168249"></a>

## UE::CurveEditorTools::Private::DetermineSnapMode

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 50 · function

```
EKeyMoveMode UE::CurveEditorTools::Private::DetermineSnapMode(const FCurveEditorAxisSnap & Snap,const FCurveEditorAxisSnap::FSnapState & SnapState)
```

AST · строки 50–74

```
52 Объявляет — const bool bIsRestrictingWithShift = SnapState.bHasPassedThreshold;
53 Если (bIsRestrictingWithShift)
55   Возвращает FMath::IsNearlyZero(SnapState.MouseLockVector.X) ? EKeyMoveMode::IgnoreX : EKeyMoveMode::IgnoreY
60 Если (SnapState.bHasStartPosition)
62   Возвращает EKeyMoveMode::IgnoreAll
65 Выбор ветви — switch (Snap.RestrictedAxisList)
67   Ветка ECurveEditorSnapAxis::CESA_None
67     Возвращает EKeyMoveMode::Unrestricted
68   Ветка ECurveEditorSnapAxis::CESA_X
68     Возвращает EKeyMoveMode::IgnoreY
69   Ветка ECurveEditorSnapAxis::CESA_Y
69     Возвращает EKeyMoveMode::IgnoreX
71   Ветка default
72     Возвращает EKeyMoveMode::Unrestricted
```

<a id="sym-168250"></a>

## UE::CurveEditorTools::FLatticeDragOp::AccumulateMouseMovement

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.cpp, строка 77 · function

```
void UE::CurveEditorTools::FLatticeDragOp::AccumulateMouseMovement(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 77–103

```
79 Объявляет — const TSharedPtr<FCurveEditor> CurveEditorPin = CurveEditor.Pin();
80 Если (!CurveEditorPin)
82   Завершает вызов без значения
85 Объявляет — const FVector2D ScreenSpacePosition = InMouseEvent.GetScreenSpacePosition();
86 Записывает в LastMousePosition значение ScreenSpacePosition
88 Объявляет — FCurveEditorAxisSnap Snap = CurveEditorPin->GetAxisSnap();
89 Объявляет — const FVector2D SnappedPosition = Snap.GetSnappedPosition( InitialMousePosition, ScreenSpacePosition, LastMousePosition, InMouseEvent, SnapState );
92 Объявляет — const EKeyMoveMode SnapMode = Private::DetermineSnapMode(Snap, SnapState);
94 Если (!AccumulatedMouseMovement)
96   Вызывает AccumulatedMouseMovement.Emplace(InGeometry, SnappedPosition, SnapMode)
98 Иначе
100   Записывает в AccumulatedMouseMovement->AccumulatedPosition значение SnappedPosition
101   Записывает в AccumulatedMouseMovement->LastDragMode значение SnapMode
```

<a id="sym-168251"></a>

## UE::CurveEditorTools::FLatticeDragOp::FLatticeDragOp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 22 · prototype

```
UE::CurveEditorTools::FLatticeDragOp::FLatticeDragOp(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168243)

<a id="sym-168252"></a>

## UE::CurveEditorTools::FLatticeDragOp::BeginDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 24 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::BeginDrag(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,const FVector2D & InInitialMousePosition)
```

[Разбор связанной реализации](symbols-0169.md#sym-168244)

<a id="sym-168253"></a>

## UE::CurveEditorTools::FLatticeDragOp::MoveMouse

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 25 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::MoveMouse(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168245)

<a id="sym-168254"></a>

## UE::CurveEditorTools::FLatticeDragOp::FinishedPointerInput

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 26 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::FinishedPointerInput()
```

[Разбор связанной реализации](symbols-0169.md#sym-168246)

<a id="sym-168255"></a>

## UE::CurveEditorTools::FLatticeDragOp::EndDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 27 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::EndDrag(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168247)

<a id="sym-168256"></a>

## UE::CurveEditorTools::FLatticeDragOp::CancelDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 28 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::CancelDrag()
```

[Разбор связанной реализации](symbols-0169.md#sym-168248)

<a id="sym-168257"></a>

## UE::CurveEditorTools::FLatticeDragOp::~FLatticeDragOp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 30 · prototype

```
UE::CurveEditorTools::FLatticeDragOp::~FLatticeDragOp()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168258"></a>

## UE::CurveEditorTools::FLatticeDragOp::OnBeginDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 34 · function

```
void UE::CurveEditorTools::FLatticeDragOp::OnBeginDrag(const FGeometry & InGeometry,const FVector2D & InInitialMousePosition,EKeyMoveMode InSnapMode)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-168259"></a>

## UE::CurveEditorTools::FLatticeDragOp::OnMoveMouse

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 35 · function

```
void UE::CurveEditorTools::FLatticeDragOp::OnMoveMouse(const FGeometry & InGeometry,const FVector2D & InScreenPosition,EKeyMoveMode InSnapMode)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-168260"></a>

## UE::CurveEditorTools::FLatticeDragOp::OnEndDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 36 · function

```
void UE::CurveEditorTools::FLatticeDragOp::OnEndDrag(const FGeometry & InGeometry,const FVector2D & InMousePosition,EKeyMoveMode InSnapMode)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-168261"></a>

## UE::CurveEditorTools::FLatticeDragOp::OnCancelDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 37 · function

```
void UE::CurveEditorTools::FLatticeDragOp::OnCancelDrag()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-168262"></a>

## UE::CurveEditorTools::FLatticeDragOp::GetCurveEditor

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 39 · function

```
TWeakPtr<FCurveEditor> UE::CurveEditorTools::FLatticeDragOp::GetCurveEditor() const
```

AST · строки 39–39

```
39 Возвращает CurveEditor
```

<a id="sym-168263"></a>

## UE::CurveEditorTools::FLatticeDragOp::GetInitialMousePosition

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 40 · function

```
FVector2D UE::CurveEditorTools::FLatticeDragOp::GetInitialMousePosition() const
```

AST · строки 40–40

```
40 Возвращает InitialMousePosition
```

<a id="sym-168264"></a>

## UE::CurveEditorTools::FLatticeDragOp::FAccumulatedMouseMovement::FAccumulatedMouseMovement

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 64 · function

```
UE::CurveEditorTools::FLatticeDragOp::FAccumulatedMouseMovement::FAccumulatedMouseMovement(const FGeometry & InCachedGeometry,const FVector2D & InInitialPosition,EKeyMoveMode InInitialDragMode)
```

AST · строки 64–68

```
65 Инициализирует — : CachedGeometry(InCachedGeometry) , AccumulatedPosition(InInitialPosition) , LastDragMode(InInitialDragMode)
68 Пустое тело функции.
```

<a id="sym-168265"></a>

## UE::CurveEditorTools::FLatticeDragOp::AccumulateMouseMovement

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp.h, строка 72 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp::AccumulateMouseMovement(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168250)

<a id="sym-168266"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::FLatticeDragOp_MoveControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.cpp, строка 10 · function

```
UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::FLatticeDragOp_MoveControlPoints(TWeakPtr<FCurveEditor> InCurveEditor,FControlPointArray InInitialControlPoints,const FLatticeBounds & InBounds,FOnBeginDragOperation InOnBeginDragControlPointsDelegate,FOnControlPointsMoved InInteractiveDragControlPointsDelegate,FOnControlPointsMoved InFinishDragControlPointsDelegate)
```

AST · строки 10–25

```
18 Инициализирует — : FLatticeDragOp(MoveTemp(InCurveEditor)) , InitialControlPoints(MoveTemp(InInitialControlPoints)) , Bounds(InBounds) , OnBeginDragControlPointsDelegate(MoveTemp(InOnBeginDragControlPointsDelegate)) , OnInteractiveDragControlPointsDelegate(MoveTemp(InInteractiveDragControlPointsDelegate)) , OnFinishDragControlPointsDelegate(MoveTemp(InFinishDragControlPointsDelegate)) , UpdatedControlPointPositions(InitialControlPoints)
25 Пустое тело функции.
```

<a id="sym-168267"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnBeginDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.cpp, строка 27 · function

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnBeginDrag(const FGeometry & InGeometry,const FVector2D & InInitialMousePosition,EKeyMoveMode InSnapMode)
```

Передаёт управление OnBeginDragControlPointsDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает OnBeginDragControlPointsDelegate.ExecuteIfBound()
```

<a id="sym-168268"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnMoveMouse

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.cpp, строка 32 · function

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnMoveMouse(const FGeometry & InGeometry,const FVector2D & InScreenPosition,EKeyMoveMode InSnapMode)
```

AST · строки 32–36

```
34 Вызывает UpdateControlPoints(InGeometry, InScreenPosition)
35 Вызывает OnInteractiveDragControlPointsDelegate.Execute(UpdatedControlPointPositions, InSnapMode)
```

<a id="sym-168269"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnEndDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.cpp, строка 38 · function

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnEndDrag(const FGeometry & InGeometry,const FVector2D & InMousePosition,EKeyMoveMode InSnapMode)
```

AST · строки 38–42

```
40 Вызывает UpdateControlPoints(InGeometry, InMousePosition)
41 Вызывает OnFinishDragControlPointsDelegate.Execute(UpdatedControlPointPositions, InSnapMode)
```

<a id="sym-168270"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::UpdateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.cpp, строка 44 · function

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::UpdateControlPoints(const FGeometry & InGeometry,const FVector2D & InScreenPosition)
```

AST · строки 44–59

```
46 Объявляет — const FSlateLayoutTransform ScreenToWidget = InGeometry.GetAccumulatedLayoutTransform().Inverse();
47 Объявляет — const FVector2D Initial_WidgetSpace = ScreenToWidget.TransformPoint(GetInitialMousePosition());
48 Объявляет — const FVector2D New_WidgetSpace = ScreenToWidget.TransformPoint(InScreenPosition);
50 Объявляет — const FVector2D DeltaMove_WidgetSpace = New_WidgetSpace - Initial_WidgetSpace;
51 Объявляет — FVector2D ValuePerSlate = (Bounds.MaxValues - Bounds.MinValues) / (Bounds.MaxSlatePosition - Bounds.MinSlatePosition);
52 Обновляет ValuePerSlate.Y операцией *= с -1.f
53 Объявляет — const FVector2D DeltaMove_ControlPointSpace = DeltaMove_WidgetSpace * ValuePerSlate;
55 Цикл — for (int32 Index = 0; Index < InitialControlPoints.Num(); ++Index)
57   Записывает в UpdatedControlPointPositions[Index] значение InitialControlPoints[Index] + DeltaMove_ControlPointSpace
```

<a id="sym-168271"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::DECLARE_DELEGATE_TwoParams

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 25 · prototype

```
UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::DECLARE_DELEGATE_TwoParams(FOnControlPointsMoved,const TConstArrayView<FVector2D> & InNewControlPointPositions,EKeyMoveMode InSnapMode)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnControlPointsMoved,const TConstArrayView<FVector2D> & InNewControlPointPositions,EKeyMoveMode InSnapMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-168272"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::FLatticeDragOp_MoveControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 27 · prototype

```
UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::FLatticeDragOp_MoveControlPoints(TWeakPtr<FCurveEditor> InCurveEditor,FControlPointArray InInitialControlPoints,const FLatticeBounds & InBounds,FOnBeginDragOperation InOnBeginDragControlPointsDelegate,FOnControlPointsMoved InInteractiveDragControlPointsDelegate,FOnControlPointsMoved InFinishDragControlPointsDelegate)
```

[Разбор связанной реализации](symbols-0169.md#sym-168266)

<a id="sym-168273"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnBeginDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 39 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnBeginDrag(const FGeometry & InGeometry,const FVector2D & InInitialMousePosition,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168267)

Комментарий исходника

```
~ Begin FLatticeDragOp Interface
```

<a id="sym-168274"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnMoveMouse

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 40 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnMoveMouse(const FGeometry & InGeometry,const FVector2D & InScreenPosition,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168268)

<a id="sym-168275"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnEndDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 41 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::OnEndDrag(const FGeometry & InGeometry,const FVector2D & InMousePosition,EKeyMoveMode InSnapMode)
```

[Разбор связанной реализации](symbols-0169.md#sym-168269)

<a id="sym-168276"></a>

## UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::UpdateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Drag/LatticeDragOp_MoveControlPoints.h, строка 62 · prototype

```
void UE::CurveEditorTools::FLatticeDragOp_MoveControlPoints::UpdateControlPoints(const FGeometry & InGeometry,const FVector2D & InScreenPosition)
```

[Разбор связанной реализации](symbols-0169.md#sym-168270)

Комментарий исходника

```
Updates UpdatedControlPointPositions.
```

<a id="sym-168277"></a>

## UE::CurveEditorTools::FLatticeHoverState::IsHovered

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeControlsDrawData.h, строка 33 · function

```
bool UE::CurveEditorTools::FLatticeHoverState::IsHovered() const
```

AST · строки 33–33

```
33 Возвращает HoveredControlPoint || HoveredEdge || HoveredCell
```

<a id="sym-168278"></a>

## UE::CurveEditorTools::Math::ComputeCoordinatesInCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 13 · function

```
FVector2D UE::CurveEditorTools::Math::ComputeCoordinatesInCell(const FVector2D & InPoint,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

AST · строки 13–30

```
15 Объявляет — const double MinX = InBottomLeft.X;
16 Объявляет — const double MinY = InBottomLeft.Y;
17 Объявляет — const double Width = InTopRight.X - MinX;
18 Объявляет — const double Height = InTopRight.Y - MinY;
22 Объявляет — const bool bNonZeroWidth = !FMath::IsNearlyZero(Width);
23 Объявляет — const bool bNonZeroHeight =!FMath::IsNearlyZero(Height);
24 Вызывает checkSlow(bNonZeroWidth && bNonZeroHeight)
26 Объявляет — const double U = LIKELY(bNonZeroWidth) ? (InPoint.X - MinX) / Width : 0.0;
27 Объявляет — const double V = LIKELY(bNonZeroHeight) ? (InPoint.Y - MinY) / Height : 0.0;
29 Возвращает { U, V }
```

<a id="sym-168279"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::FLatticeDeformer2D

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 35 · function

```
UE::CurveEditorTools::FLatticeDeformer2D::FLatticeDeformer2D(int32 InNumCellsInX,int32 InNumCellsInY,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

AST · строки 35–43

```
36 Инициализирует — : CellDimensions(InNumCellsInX, InNumCellsInY) , ControlPoints(GenerateControlPoints(InNumCellsInX, InNumCellsInY, InBottomLeft, InTopRight))
39 Если (!ControlPoints.IsEmpty())
41   Вызывает Cells.SetNum(NumCells())
```

<a id="sym-168280"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 45 · function

```
void UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints(TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints,const TFunctionRef<void (const FPointIndex &,const FVector2D &)> HandleKeyChange)
```

AST · строки 45–88

```
50 Объявляет — const bool bValidIndices = Algo::AllOf(InControlPointsToUpdate, [this](int32 InIndex){ return ControlPoints.IsValidIndex(InIndex); });
51 Если (!ensure(bValidIndices && InControlPointsToUpdate.Num() == InNewControlPoints.Num()) || InControlPointsToUpdate.IsEmpty())
54   Завершает вызов без значения
57 Если (NumCells() == 0)
59   Вызывает SetControlsPointNoRecompute(InControlPointsToUpdate, InNewControlPoints)
62   Вызывает RecomputeCell(0, HandleKeyChange)
64 Иначе
66   Объявляет — TArray<int32> AffectedCells;
67   Цикл — for (int32 Index = 0; Index < InControlPointsToUpdate.Num(); ++Index)
69     Объявляет — const int32 ControlPointIndex = InControlPointsToUpdate[Index];
70     Записывает в ControlPoints[ControlPointIndex] значение InNewControlPoints[Index]
73     Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = GetMatrixCellSlotsWithCorner( ControlPointIndex, NumPointsInWidth(), NumPointsInHeight() );
77     Вызывает AffectedCells.AddUnique(TopLeft)
78     Вызывает AffectedCells.AddUnique(TopRight)
79     Вызывает AffectedCells.AddUnique(BottomRight)
80     Вызывает AffectedCells.AddUnique(BottomLeft)
83   Перебор — for (const int32& CellIndex : AffectedCells)
85     Вызывает RecomputeCell(CellIndex, HandleKeyChange)
```

<a id="sym-168281"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints::__anonbfe809040102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 50 · function

```
UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints::__anonbfe809040102(int32 InIndex)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Возвращает ControlPoints.IsValidIndex(InIndex)
```

<a id="sym-168282"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 90 · function

```
void UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute(TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints)
```

AST · строки 90–103

```
92 Объявляет — const bool bValidIndices = Algo::AllOf(InControlPointsToUpdate, [this](int32 InIndex){ return ControlPoints.IsValidIndex(InIndex); });
93 Если (!ensure(bValidIndices && InControlPointsToUpdate.Num() == InNewControlPoints.Num()) || InControlPointsToUpdate.IsEmpty())
96   Завершает вызов без значения
99 Цикл — for (int32 Index = 0; Index < InControlPointsToUpdate.Num(); ++Index)
101   Записывает в ControlPoints[InControlPointsToUpdate[Index]] значение InNewControlPoints[Index]
```

<a id="sym-168283"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute::__anonbfe809040202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 92 · function

```
UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute::__anonbfe809040202(int32 InIndex)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает ControlPoints.IsValidIndex(InIndex)
```

<a id="sym-168284"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetControlEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 105 · function

```
FLatticeControlEdge UE::CurveEditorTools::FLatticeDeformer2D::GetControlEdge(int32 InEdgeIndex) const
```

AST · строки 105–113

```
107 Объявляет — const auto[Start, End] = GetEdgeIndices(InEdgeIndex);
108 Если (ensure(ControlPoints.IsValidIndex(Start) && ControlPoints.IsValidIndex(End)))
110   Возвращает FLatticeControlEdge(ControlPoints[Start], ControlPoints[End])
112 Возвращает FLatticeControlEdge()
```

<a id="sym-168285"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetEdgeIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 115 · function

```
FEdgeVertexIndices UE::CurveEditorTools::FLatticeDeformer2D::GetEdgeIndices(int32 InEdgeIndex) const
```

AST · строки 115–121

```
117 Объявляет — const int32 Width = NumPointsInWidth();
118 Объявляет — const int32 Height = NumPointsInHeight();
119 Объявляет — const bool bIsInRange = Width > 0 && Height > 0 && InEdgeIndex >= 0 && InEdgeIndex < NumEdges();
120 Возвращает ensure(bIsInRange) ? CurveEditorTools::GetEdgeIndices(InEdgeIndex, Width, Height) : FEdgeVertexIndices()
```

<a id="sym-168286"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetCellIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 123 · function

```
FCellVertexIndices UE::CurveEditorTools::FLatticeDeformer2D::GetCellIndices(int32 InCellIndex) const
```

AST · строки 123–127

```
125 Объявляет — const bool bIsInRange = InCellIndex >= 0 && InCellIndex < NumCells();
126 Возвращает ensure(bIsInRange) ? CurveEditorTools::GetCellIndices(InCellIndex, NumPointsInWidth()) : FCellVertexIndices()
```

<a id="sym-168287"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::SetKeyCoordsInCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 129 · function

```
void UE::CurveEditorTools::FLatticeDeformer2D::SetKeyCoordsInCell(int32 InCellIndex,TArray<FLatticeKeyCoords> InNewKeyCoords)
```

AST · строки 129–135

```
131 Если (ensure(Cells.IsValidIndex(InCellIndex)))
133   Записывает в Cells[InCellIndex].KeyCoords значение MoveTemp(InNewKeyCoords)
```

<a id="sym-168288"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetKeyCoordsInCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 137 · function

```
TConstArrayView<FLatticeKeyCoords> UE::CurveEditorTools::FLatticeDeformer2D::GetKeyCoordsInCell(int32 InCellIndex) const
```

AST · строки 137–140

```
139 Возвращает ensure(Cells.IsValidIndex(InCellIndex)) ? Cells[InCellIndex].KeyCoords : TConstArrayView<FLatticeKeyCoords>()
```

<a id="sym-168289"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::FindCellContainingPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 142 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::FindCellContainingPoint(const FVector2D & InPoint) const
```

AST · строки 142–164

```
144 Если (NumCells() <= 1)
147   Возвращает 0
149 Иначе
151   Объявляет — const FVector2D& BottomLeft = ControlPoints[MatrixIndicesToFlatIndex(0, NumPointsInHeight() - 1, NumPointsInWidth())];
152   Объявляет — const FVector2D& TopRight = ControlPoints[NumPointsInWidth() - 1];
153   Объявляет — const FVector2D& UV = Math::ComputeCoordinatesInCell(InPoint, BottomLeft, TopRight);
154   Объявляет — const bool bIsInGrid = 0.0 <= UV.GetMin() && UV.GetMax() <= 1.0;
155   Если (!bIsInGrid)
157     Возвращает INDEX_NONE
160   Объявляет — const int32 Column = static_cast<int32>(UV.X / NumPointsInWidth());
161   Объявляет — const int32 Row = static_cast<int32>(UV.Y / NumPointsInHeight());
162   Возвращает MatrixIndicesToFlatIndex(Column, Row, NumCellsInWidth())
```

<a id="sym-168290"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumKeys

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 166 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumKeys() const
```

AST · строки 166–174

```
168 Объявляет — int32 Count = 0;
169 Цикл — for (int32 CellIndex = 0; CellIndex < Cells.Num(); ++CellIndex)
171   Обновляет Count операцией += с Cells[CellIndex].KeyCoords.Num()
173 Возвращает Count
```

<a id="sym-168291"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumEdges

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 176 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumEdges() const
```

AST · строки 176–188

```
178 Если (NumPointsInWidth() == 0 || NumPointsInHeight() == 0)
180   Возвращает 0
183 Объявляет — const int32 HorizontalEdges = (NumPointsInWidth() - 1) * NumPointsInHeight();
184 Объявляет — const int32 VerticalEdges = (NumPointsInHeight() - 1) * NumPointsInWidth();
187 Возвращает HorizontalEdges + VerticalEdges
```

<a id="sym-168292"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumCells

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 190 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumCells() const
```

AST · строки 190–193

```
192 Возвращает (NumPointsInWidth() - 1) * (NumPointsInHeight() - 1)
```

<a id="sym-168293"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::AddPoints_BeforeLatticeMoved

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 195 · function

```
void UE::CurveEditorTools::FLatticeDeformer2D::AddPoints_BeforeLatticeMoved(TConstArrayView<FVector2D> InPoints,TFunctionRef<void (int32 InputIndex,const FPointIndex &)> OnPointIndexed)
```

AST · строки 195–215

```
201 Цикл — for (int32 PointIndex = 0; PointIndex < InPoints.Num(); ++PointIndex)
203   Объявляет — const FVector2D& KeyPoint = InPoints[PointIndex];
205   Объявляет — const int32 CellIndex = FindCellContainingPoint(KeyPoint);
206   Если (!Cells.IsValidIndex(CellIndex))
208     Переходит к следующей итерации — continue;
211   Объявляет — TArray<FLatticeKeyCoords>& Keys = Cells[CellIndex].KeyCoords;
212   Объявляет — const int32 ItemIndex = Keys.Emplace(ComputeSingleCellWeights(GetCellIndices(CellIndex), InPoints[PointIndex]));
213   Вызывает OnPointIndexed(PointIndex, FPointIndex(CellIndex, ItemIndex))
```

<a id="sym-168294"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::ComputeSingleCellWeights

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 217 · function

```
FLatticeKeyCoords UE::CurveEditorTools::FLatticeDeformer2D::ComputeSingleCellWeights(const FCellVertexIndices & InIndices,const FVector2D & InPoint) const
```

AST · строки 217–223

```
219 Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = InIndices;
220 Объявляет — const FVector2D Vertex_TopRight = ControlPoints[TopRight];
221 Объявляет — const FVector2D Vertex_BottomLeft = ControlPoints[BottomLeft];
222 Возвращает Math::ComputeCoordinatesInCell(InPoint, Vertex_BottomLeft, Vertex_TopRight)
```

<a id="sym-168295"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 225 · function

```
void UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell(int32 InCellIndex,const TFunctionRef<void (const FPointIndex &,const FVector2D &)> HandleKeyChange)
```

AST · строки 225–250

```
229 Если (!Cells.IsValidIndex(InCellIndex))
231   Завершает вызов без значения
234 Объявляет — const FCellVertexIndices CellVertices = GetCellIndices(InCellIndex);
237 Объявляет — TArray<FLatticeKeyCoords>& Keys = Cells[InCellIndex].KeyCoords;
238 Объявляет — TArray<FVector2D> Positions;
239 Вызывает Positions.SetNumUninitialized(Keys.Num())
240 Вызывает ParallelFor(Keys.Num(), [this, &CellVertices, &Keys, &Positions](int32 KeyIndex) { FLatticeKeyCoords& KeyData = Keys[KeyIndex]; Positions[KeyIndex] = RecomputeKeyValue(KeyData, CellVertices); })
246 Цикл — for (int32 Index = 0; Index < Keys.Num(); ++Index)
248   Вызывает HandleKeyChange(FPointIndex(InCellIndex, Index), Positions[Index])
```

<a id="sym-168296"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell::__anonbfe809040302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 241 · function

```
UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell::__anonbfe809040302(int32 KeyIndex)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [this, &CellVertices, &Keys, &Positions]
242 Объявляет — FLatticeKeyCoords& KeyData = Keys[KeyIndex];
243 Записывает в Positions[KeyIndex] значение RecomputeKeyValue(KeyData, CellVertices)
```

<a id="sym-168297"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::RecomputeKeyValue

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.cpp, строка 252 · function

```
FVector2D UE::CurveEditorTools::FLatticeDeformer2D::RecomputeKeyValue(const FLatticeKeyCoords & PointCoords,const FCellVertexIndices & InIndices) const
```

AST · строки 252–265

```
254 Объявляет — const FVector2D Inverse(1.0 - PointCoords.X, 1.0 - PointCoords.Y);
258 Объявляет — const FVector2D BottomLeft = Inverse.X * Inverse.Y * ControlPoints[InIndices.BottomLeft];
259 Объявляет — const FVector2D TopLeft = Inverse.X * PointCoords.Y * ControlPoints[InIndices.TopLeft];
260 Объявляет — const FVector2D BottomRight = PointCoords.X * Inverse.Y * ControlPoints[InIndices.BottomRight];
261 Объявляет — const FVector2D TopRight = PointCoords.X * PointCoords.Y * ControlPoints[InIndices.TopRight];
263 Объявляет — const FVector2D FinalPoint = BottomLeft + TopLeft + BottomRight + TopRight;
264 Возвращает { FinalPoint.X, FinalPoint.Y }
```

<a id="sym-168298"></a>

## UE::CurveEditorTools::FLatticeControlEdge::Start

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 23 · function

```
const FVector2D & UE::CurveEditorTools::FLatticeControlEdge::Start() const
```

Возвращает результат индексирования Points значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 23–23

```
23 Возвращает Points[0]
```

<a id="sym-168299"></a>

## UE::CurveEditorTools::FLatticeControlEdge::End

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 24 · function

```
const FVector2D & UE::CurveEditorTools::FLatticeControlEdge::End() const
```

Возвращает результат индексирования Points значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 24–24

```
24 Возвращает Points[1]
```

<a id="sym-168300"></a>

## UE::CurveEditorTools::FLatticeControlEdge::Start

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 26 · function

```
FVector2D & UE::CurveEditorTools::FLatticeControlEdge::Start()
```

Возвращает результат индексирования Points значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 26–26

```
26 Возвращает Points[0]
```

<a id="sym-168301"></a>

## UE::CurveEditorTools::FLatticeControlEdge::End

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 27 · function

```
FVector2D & UE::CurveEditorTools::FLatticeControlEdge::End()
```

Возвращает результат индексирования Points значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 27–27

```
27 Возвращает Points[1]
```

<a id="sym-168302"></a>

## UE::CurveEditorTools::FLatticeControlEdge::FLatticeControlEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 29 · function

```
UE::CurveEditorTools::FLatticeControlEdge::FLatticeControlEdge()
```

AST · строки 29–29

```
29 Инициализирует — : FLatticeControlEdge(FVector2D::ZeroVector, FVector2D::ZeroVector)
29 Пустое тело функции.
```

<a id="sym-168303"></a>

## UE::CurveEditorTools::FLatticeControlEdge::FLatticeControlEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 30 · function

```
UE::CurveEditorTools::FLatticeControlEdge::FLatticeControlEdge(const FVector2D & Start,const FVector2D & End)
```

AST · строки 30–32

```
31 Инициализирует — : Points{ Start, End }
32 Пустое тело функции.
```

<a id="sym-168304"></a>

## UE::CurveEditorTools::FPointIndex::FPointIndex

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 43 · function

```
UE::CurveEditorTools::FPointIndex::FPointIndex(int32 InCellIndex,int32 InIndexInCell)
```

AST · строки 43–43

```
43 Инициализирует — : CellIndex(InCellIndex), IndexInCell(InIndexInCell)
43 Пустое тело функции.
```

<a id="sym-168305"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::FLatticeDeformer2D

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 81 · prototype

```
UE::CurveEditorTools::FLatticeDeformer2D::FLatticeDeformer2D(int32 InNumCellsInX,int32 InNumCellsInY,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

[Разбор связанной реализации](symbols-0169.md#sym-168279)

Комментарий исходника

```
Completely resets this deformer and sets a new grid.
```

<a id="sym-168306"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 84 · prototype

```
void UE::CurveEditorTools::FLatticeDeformer2D::UpdateControlPoints(TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints,const TFunctionRef<void (const FPointIndex &,const FVector2D &)> HandleKeyChange)
```

[Разбор связанной реализации](symbols-0169.md#sym-168280)

Комментарий исходника

```
Moves the specified control points and recomputes the affected points.
```

<a id="sym-168307"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 90 · prototype

```
void UE::CurveEditorTools::FLatticeDeformer2D::SetControlsPointNoRecompute(TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints)
```

[Разбор связанной реализации](symbols-0169.md#sym-168282)

Комментарий исходника

```
Sets the value of the control points without recomputing the values of the keys. Useful if you are resetting to a previous state.
```

<a id="sym-168308"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 93 · function

```
TConstArrayView<FVector2D> UE::CurveEditorTools::FLatticeDeformer2D::GetControlPoints() const
```

AST · строки 93–93

```
93 Возвращает ControlPoints
```

<a id="sym-168309"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetControlEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 95 · prototype

```
FLatticeControlEdge UE::CurveEditorTools::FLatticeDeformer2D::GetControlEdge(int32 InEdgeIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168284)

Комментарий исходника

```
@param InIndex 0 <= InIndex < GetNumEdges()
```

<a id="sym-168310"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetEdgeIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 101 · prototype

```
FEdgeVertexIndices UE::CurveEditorTools::FLatticeDeformer2D::GetEdgeIndices(int32 InEdgeIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168285)

Комментарий исходника

```
@param InEdgeIndex 0 <= InEdgeIndex < NumEdges().
@return Indices to GetControlPoints or all INDEX_NONE if invalid.
```

<a id="sym-168311"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetCellIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 106 · prototype

```
FCellVertexIndices UE::CurveEditorTools::FLatticeDeformer2D::GetCellIndices(int32 InCellIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168286)

Комментарий исходника

```
@param InCellIndex 0 <= InCellIndex < NumCells()
@return Indices to GetControlPoints or all INDEX_NONE if invalid.
```

<a id="sym-168312"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::SetKeyCoordsInCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 109 · prototype

```
void UE::CurveEditorTools::FLatticeDeformer2D::SetKeyCoordsInCell(int32 InCellIndex,TArray<FLatticeKeyCoords> InNewKeyCoords)
```

[Разбор связанной реализации](symbols-0169.md#sym-168287)

Комментарий исходника

```
Sets the key coords of keys in the cell. This is useful for restoring previous data.
```

<a id="sym-168313"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::GetKeyCoordsInCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 111 · prototype

```
TConstArrayView<FLatticeKeyCoords> UE::CurveEditorTools::FLatticeDeformer2D::GetKeyCoordsInCell(int32 InCellIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168288)

Комментарий исходника

```
@return The coordinates of the keys in the cell.
```

<a id="sym-168314"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::FindCellContainingPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 114 · prototype

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::FindCellContainingPoint(const FVector2D & InPoint) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168289)

Комментарий исходника

```
@return The vertices of the cell containing InPoint, or all INDEX_NONE if not contained.
```

<a id="sym-168315"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumKeys

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 117 · prototype

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumKeys() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168290)

Комментарий исходника

```
@return Counts the number of keys stored in all cells.
```

<a id="sym-168316"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 119 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumControlPoints() const
```

Возвращает результат ControlPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает ControlPoints.Num()
```

<a id="sym-168317"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumPointsInWidth

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 120 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumPointsInWidth() const
```

AST · строки 120–120

```
120 Возвращает CellDimensions.X + 1
```

<a id="sym-168318"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumPointsInHeight

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 121 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumPointsInHeight() const
```

AST · строки 121–121

```
121 Возвращает CellDimensions.Y + 1
```

<a id="sym-168319"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumEdges

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 122 · prototype

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumEdges() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168291)

<a id="sym-168320"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumCellsInWidth

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 123 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumCellsInWidth() const
```

AST · строки 123–123

```
123 Возвращает CellDimensions.X
```

<a id="sym-168321"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumCellsInHeight

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 124 · function

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumCellsInHeight() const
```

AST · строки 124–124

```
124 Возвращает CellDimensions.Y
```

<a id="sym-168322"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::NumCells

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 125 · prototype

```
int32 UE::CurveEditorTools::FLatticeDeformer2D::NumCells() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168292)

<a id="sym-168323"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::__anon2c9b21290102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 140 · function

```
UE::CurveEditorTools::FLatticeDeformer2D::__anon2c9b21290102(auto, auto)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Пустое тело функции.
```

<a id="sym-168324"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::AddPoints_BeforeLatticeMoved

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 138 · prototype

```
void UE::CurveEditorTools::FLatticeDeformer2D::AddPoints_BeforeLatticeMoved(TConstArrayView<FVector2D> InPoints,TFunctionRef<void (int32 InputIndex,const FPointIndex &)> OnPointIndexed=[](auto,auto){})
```

[Разбор связанной реализации](symbols-0169.md#sym-168293)

Комментарий исходника

```
Adds the given points to the lattice grid.

This function assumes that none of the control points have yet been moved: if so, the computed weights are incorrect.
The computation of the weights requires that all cells are rectangular.

Exposed only to subclasses so subclasses can control how points are added.
If this was public, you could downcast sub-classes to this base class and break the Liskov-Substitution principle.
```

<a id="sym-168325"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::ComputeSingleCellWeights

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 144 · prototype

```
FLatticeKeyCoords UE::CurveEditorTools::FLatticeDeformer2D::ComputeSingleCellWeights(const FCellVertexIndices & InIndices,const FVector2D & InPoint) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168294)

Комментарий исходника

```
Computes the weights for InKeyData such that only the corners of the cell it is in affect it.
```

<a id="sym-168326"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 172 · prototype

```
void UE::CurveEditorTools::FLatticeDeformer2D::RecomputeCell(int32 InCellIndex,const TFunctionRef<void (const FPointIndex &,const FVector2D &)> HandleKeyChange)
```

[Разбор связанной реализации](symbols-0169.md#sym-168295)

Комментарий исходника

```
Recomputes all key positions in the cell. Call this when cell has changed its control points.
```

<a id="sym-168327"></a>

## UE::CurveEditorTools::FLatticeDeformer2D::RecomputeKeyValue

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 175 · prototype

```
FVector2D UE::CurveEditorTools::FLatticeDeformer2D::RecomputeKeyValue(const FLatticeKeyCoords & InPointCoords,const FCellVertexIndices & InIndices) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168297)

Комментарий исходника

```
Computes the value the key should by computing the weighted linear product of all control points affecting it.
```

<a id="sym-168328"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::TLatticeDeformer2D

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 187 · function

```
UE::CurveEditorTools::TLatticeDeformer2D::TLatticeDeformer2D(int32 InNumCellsInX,int32 InNumCellsInY,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

AST · строки 187–191

```
188 Инициализирует — : Super(InNumCellsInX, InNumCellsInY, InBottomLeft, InTopRight)
190 Вызывает CellMetaData.SetNum(NumCells())
```

<a id="sym-168329"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::AddPoints_BeforeLatticeMoved

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 199 · function

```
void UE::CurveEditorTools::TLatticeDeformer2D::AddPoints_BeforeLatticeMoved(TConstArrayView<TPointMetaData> InKeys,TConstArrayView<FVector2D> InPoints)
```

AST · строки 199–212

```
201 Если (!ensure(InKeys.Num() == InPoints.Num()))
203   Завершает вызов без значения
206 Вызывает Super::AddPoints_BeforeLatticeMoved(InPoints, [this, &InKeys](int32 InputIndex, const FPointIndex& PointIndex) { TArray<TPointMetaData>& MetaData = CellMetaData[PointIndex.CellIndex].PointMetaData; MetaData.SetNum(PointIndex.IndexInCell + 1); // Handles the case that API user called Super::AddPoints_BeforeLatticeMoved MetaData[PointIndex.IndexInCell] = InKeys[InputIndex]; })
```

<a id="sym-168330"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::AddPoints_BeforeLatticeMoved::__anon2c9b21290202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 207 · function

```
UE::CurveEditorTools::TLatticeDeformer2D::AddPoints_BeforeLatticeMoved::__anon2c9b21290202(int32 InputIndex, const FPointIndex& PointIndex)
```

Лямбда AST · строки 207–211

```
206 Захват лямбды — [this, &InKeys]
208 Объявляет — TArray<TPointMetaData>& MetaData = CellMetaData[PointIndex.CellIndex].PointMetaData;
209 Вызывает MetaData.SetNum(PointIndex.IndexInCell + 1)
210 Записывает в MetaData[PointIndex.IndexInCell] значение InKeys[InputIndex]
```

<a id="sym-168331"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::UpdateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 215 · function

```
void UE::CurveEditorTools::TLatticeDeformer2D::UpdateControlPoints(TConstArrayView<int32> InControlPointsToUpdate,TConstArrayView<FVector2D> InNewControlPoints,const TFunctionRef<void (const TPointMetaData &,const FVector2D &)> HandleKeyChange)
```

AST · строки 215–225

```
219 Вызывает Super::UpdateControlPoints(InControlPointsToUpdate, InNewControlPoints, [this, &HandleKeyChange](const FPointIndex& PointIndex, const FVector2D& UpdatedPosition) { const TPointMetaData& MetaData = CellMetaData[PointIndex.CellIndex].PointMetaData[PointIndex.IndexInCell]; HandleKeyChange(MetaData, UpdatedPosition); })
```

<a id="sym-168332"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::UpdateControlPoints::__anon2c9b21290302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 221 · function

```
UE::CurveEditorTools::TLatticeDeformer2D::UpdateControlPoints::__anon2c9b21290302(const FPointIndex& PointIndex, const FVector2D& UpdatedPosition)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — [this, &HandleKeyChange]
222 Объявляет — const TPointMetaData& MetaData = CellMetaData[PointIndex.CellIndex].PointMetaData[PointIndex.IndexInCell];
223 Вызывает HandleKeyChange(MetaData, UpdatedPosition)
```

<a id="sym-168333"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::GetCellMetaData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 228 · function

```
TConstArrayView<TPointMetaData> UE::CurveEditorTools::TLatticeDeformer2D::GetCellMetaData(int32 InCellIndex) const
```

AST · строки 228–231

```
230 Возвращает ensure(CellMetaData.IsValidIndex(InCellIndex)) ? CellMetaData[InCellIndex].PointMetaData : TConstArrayView<TPointMetaData>()
```

<a id="sym-168334"></a>

## UE::CurveEditorTools::TLatticeDeformer2D::SetCellMetaData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformer2D.h, строка 234 · function

```
void UE::CurveEditorTools::TLatticeDeformer2D::SetCellMetaData(int32 InCellIndex,TArray<TPointMetaData> InNewKeyCoords)
```

AST · строки 234–240

```
236 Если (ensure(CellMetaData.IsValidIndex(InCellIndex)))
238   Записывает в CellMetaData[InCellIndex].PointMetaData значение MoveTemp(InNewKeyCoords)
```

<a id="sym-168335"></a>

## UE::CurveEditorTools::FLatticeDeformerState::FLatticeDeformerState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.cpp, строка 12 · function

```
UE::CurveEditorTools::FLatticeDeformerState::FLatticeDeformerState(const FLatticeBounds & Lattice,const TSharedRef<FCurveEditor> & InCurveEditor)
```

AST · строки 12–20

```
13 Инициализирует — : ControlPointToCurveSpace( TransformRectBetweenSpaces(Lattice.MinValues, Lattice.MaxValues, Lattice.MinValuesCurveSpace, Lattice.MaxValuesCurveSpace) ) , GlobalDeformer(1, 1, Lattice.MinValues, Lattice.MaxValues) , PerCurveData(BuildPerLatticeData(Lattice, *InCurveEditor)) , CurveChangeListener(CurveEditor::FCurveChangeListener::MakeForAllCurves(InCurveEditor)) , PanelRebuildListener(InCurveEditor)
20 Пустое тело функции.
```

<a id="sym-168336"></a>

## UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.cpp, строка 22 · function

```
TArray<FVector2D> UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace() const
```

AST · строки 22–33

```
24 Объявляет — const TConstArrayView<FVector2D> ControlPoints = GlobalDeformer.GetControlPoints();
25 Объявляет — TArray<FVector2D> Result;
26 Вызывает Result.Reserve(ControlPoints.Num())
27 Вызывает Algo::Transform(ControlPoints, Result, [this](const FVector2D& ControlPoint) { const FVector2D Transformed = ControlPointToCurveSpace.TransformPoint(ControlPoint); return Transformed; })
32 Возвращает Result
```

<a id="sym-168337"></a>

## UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace::__anon68d4586f0102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.cpp, строка 28 · function

```
UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace::__anon68d4586f0102(const FVector2D& ControlPoint)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [this]
29 Объявляет — const FVector2D Transformed = ControlPointToCurveSpace.TransformPoint(ControlPoint);
30 Возвращает Transformed
```

<a id="sym-168338"></a>

## UE::CurveEditorTools::ENUM_CLASS_FLAGS

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.h, строка 32 · prototype

```
UE::CurveEditorTools::ENUM_CLASS_FLAGS(ELatticeUpdateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-168339"></a>

## UE::CurveEditorTools::FLatticeDeformerState::FLatticeDeformerState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.h, строка 70 · prototype

```
UE::CurveEditorTools::FLatticeDeformerState::FLatticeDeformerState(const FLatticeBounds & Lattice,const TSharedRef<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168335)

<a id="sym-168340"></a>

## UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticeDeformerState.h, строка 73 · prototype

```
TArray<FVector2D> UE::CurveEditorTools::FLatticeDeformerState::TransformControlPointsToCurveSpace() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168336)

Комментарий исходника

```
@return Control points transformed to SCurveEditorView's curve space.
```

<a id="sym-168341"></a>

## UE::CurveEditorTools::operator <<

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/LatticePointMetaData.h, строка 23 · function

```
FArchive & UE::CurveEditorTools::operator <<(FArchive & InArchive,FLatticePointMetaData & InMetaData)
```

Границы Ctags · строки 23–29

```
25 Операция — InArchive << InMetaData.KeyHandle
26 Операция — InArchive << InMetaData.OriginalPosition.InputValue
27 Операция — InArchive << InMetaData.OriginalPosition.OutputValue
28 Возвращает InArchive
```

<a id="sym-168342"></a>

## UE::CurveEditorTools::MirrorEdgeDetail::CanMirror

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 16 · function

```
bool UE::CurveEditorTools::MirrorEdgeDetail::CanMirror(const FLatticeDeformer2D & InDeformer)
```

AST · строки 16–19

```
18 Возвращает InDeformer.NumCells() == 1
```

<a id="sym-168343"></a>

## UE::CurveEditorTools::MirrorEdgeDetail::GetDragStartAndMidpointHeights

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 21 · function

```
bool UE::CurveEditorTools::MirrorEdgeDetail::GetDragStartAndMidpointHeights(int32 InEdgeIndex,const FLatticeDeformer2D & InDeformer,double & OutDragStartHeight,double & OutMidPointHeight)
```

AST · строки 21–36

```
25 Объявляет — const ELatticeEdgeType OutEdgeType = GetEdgeTypeFromIndexInSingleCellGrid(InEdgeIndex);
26 Объявляет — const ELatticeEdgeType OppositeEdgeType = GetOppositeEdge(OutEdgeType);
27 Объявляет — const int32 OppositeEdgeIndex = GetEdgeIndexInSingleCellGrid(OppositeEdgeType);
29 Объявляет — const auto[StartVertIndex, EndVertIndex] = InDeformer.GetEdgeIndices(InEdgeIndex);
30 Объявляет — const auto[OppositeStartVertIndex, OppositeEndVertIndex] = InDeformer.GetEdgeIndices(OppositeEdgeIndex);
32 Объявляет — const TConstArrayView<FVector2D> ControlPoints = InDeformer.GetControlPoints();
33 Записывает в OutDragStartHeight значение ChooseConsistentEdgeVert(OutEdgeType, ControlPoints[StartVertIndex], ControlPoints[EndVertIndex])
34 Записывает в OutMidPointHeight значение ChooseConsistentEdgeVert(OutEdgeType, ControlPoints[OppositeStartVertIndex], ControlPoints[OppositeEndVertIndex])
35 Возвращает true
```

<a id="sym-168344"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 39 · function

```
TOptional<FLatticeEdgeTangentsMirrorOp> UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge(int32 InEdgeIndex,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer,const FCurveEditor & InCurveEditor)
```

AST · строки 39–55

```
43 Если (!MirrorEdgeDetail::CanMirror(InDeformer))
45   Возвращает {}
48 Объявляет — TOptional<FCurveMirrorData> MirrorData = ComputeTangentMirrorData(InEdgeIndex, InCurveEditor, InDeformer, InCurveId, InDeformer.GetCellMetaData(0));
49 Если (!MirrorData)
51   Возвращает {}
54 Возвращает FLatticeEdgeTangentsMirrorOp(InEdgeIndex, MoveTemp(*MirrorData))
```

<a id="sym-168345"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::OnMoveEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 57 · function

```
void UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::OnMoveEdge(TConstArrayView<FVector2D> InNewEdge,const FCurveEditor & InCurveEditor)
```

AST · строки 57–72

```
59 Если (!ensureMsgf(InNewEdge.Num() == 2, TEXT("We expected an edge")))
61   Завершает вызов без значения
64 Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(CurveMirrorData.CurveId);
65 Если (!CurveModel)
67   Завершает вызов без значения
70 Объявляет — const ELatticeEdgeType EdgeType = GetEdgeTypeFromIndexInSingleCellGrid(EdgeIndex);
71 Вызывает CurveMirrorData.Solver.OnMoveEdge(InCurveEditor, ChooseConsistentEdgeVert(EdgeType, InNewEdge[0], InNewEdge[1]))
```

<a id="sym-168346"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 74 · function

```
TOptional<FLatticeEdgeTangentsMirrorOp::FCurveMirrorData> UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData(int32 InEdgeIndex,const FCurveEditor & InCurveEditor,const FLatticeDeformer2D & InCurveDeformer,const FCurveModelID & InCurve,TConstArrayView<FLatticePointMetaData> InMetaData)
```

AST · строки 74–92

```
80 Объявляет — double DragStartHeight, MidPointHeight;
81 Если (!MirrorEdgeDetail::GetDragStartAndMidpointHeights(InEdgeIndex, InCurveDeformer, DragStartHeight, MidPointHeight))
83   Возвращает {}
86 Объявляет — TArray<FKeyHandle> KeyHandles;
87 Вызывает Algo::Transform(InMetaData, KeyHandles, [](const FLatticePointMetaData& MetaData) { return MetaData.KeyHandle;} )
89 Объявляет — CurveEditor::FTangentMirrorSolver TangentSolver(DragStartHeight, MidPointHeight);
90 Объявляет — const bool bSuccess = TangentSolver.AddTangents(InCurveEditor, InCurve, KeyHandles);
91 Возвращает bSuccess ? FCurveMirrorData(InCurve, MoveTemp(TangentSolver)) : TOptional<FCurveMirrorData>()
```

<a id="sym-168347"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData::__anon32700c440102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.cpp, строка 87 · function

```
UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData::__anon32700c440102(const FLatticePointMetaData& MetaData)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает MetaData.KeyHandle
```

<a id="sym-168348"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.h, строка 31 · prototype

```
TOptional<FLatticeEdgeTangentsMirrorOp> UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::MakeMirrorOpForDragLatticeEdge(int32 InEdgeIndex,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer,const FCurveEditor & InCurveEditor UE_LIFETIMEBOUND)
```

Комментарий исходника

```
Util function that creates a mirror op for dragging InEdgeIndex.
@return Valid if InEdgeIndex is an edge that should do mirroring when dragged, i.e. a top or bottom edge
```

<a id="sym-168349"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::OnMoveEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.h, строка 37 · prototype

```
void UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::OnMoveEdge(TConstArrayView<FVector2D> InNewEdge,const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168345)

Комментарий исходника

```
Call with info about where the new edge is located.
```

<a id="sym-168350"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::FCurveMirrorData::FCurveMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.h, строка 49 · function

```
UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::FCurveMirrorData::FCurveMirrorData(FCurveModelID InCurveId,CurveEditor::FTangentMirrorSolver && InSolver)
```

AST · строки 49–51

```
50 Инициализирует — : CurveId(InCurveId), Solver(MoveTemp(InSolver))
51 Пустое тело функции.
```

<a id="sym-168351"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::FLatticeEdgeTangentsMirrorOp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.h, строка 56 · function

```
UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::FLatticeEdgeTangentsMirrorOp(int32 InEdgeIndex,FCurveMirrorData InMirrorData)
```

AST · строки 56–58

```
57 Инициализирует — : EdgeIndex(InEdgeIndex), CurveMirrorData(MoveTemp(InMirrorData))
58 Пустое тело функции.
```

<a id="sym-168352"></a>

## UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticeEdgeTangentMirrorOp.h, строка 61 · prototype

```
TOptional<FCurveMirrorData> UE::CurveEditorTools::FLatticeEdgeTangentsMirrorOp::ComputeTangentMirrorData(int32 InEdgeIndex,const FCurveEditor & InCurveEditor,const FLatticeDeformer2D & InCurveDeformer,const FCurveModelID & InCurve,TConstArrayView<FLatticePointMetaData> InMetaData)
```

Комментарий исходника

```
Tracks keys that have tangents that can be mirrored. The mirror midpoints are computed based off of InCurveDeformer.
```

<a id="sym-168353"></a>

## UE::CurveEditorTools::MirrorPointDetail::GetDragStartAndMidpointHeights

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 18 · function

```
void UE::CurveEditorTools::MirrorPointDetail::GetDragStartAndMidpointHeights(int32 InControlPointIndex,const FLatticeDeformer2D & InDeformer,EEdgeSide & OutEdgeType,double & OutDragStartHeight,double & OutMidPointHeight)
```

AST · строки 18–37

```
22 Объявляет — constexpr int32 TopIndex = GetEdgeIndexInSingleCellGrid(ELatticeEdgeType::Top);
23 Объявляет — constexpr int32 BottomIndex = GetEdgeIndexInSingleCellGrid(ELatticeEdgeType::Bottom);
24 Объявляет — const auto[TopStartVertIndex, TopEndVertIndex] = InDeformer.GetEdgeIndices(TopIndex);
25 Объявляет — const auto[BottomStartVertIndex, BottomEndVertIndex] = InDeformer.GetEdgeIndices(BottomIndex);
27 Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = InDeformer.GetCellIndices(0);
28 Объявляет — const bool bIsLeft = InControlPointIndex == TopLeft || InControlPointIndex == BottomLeft;
29 Записывает в OutEdgeType значение bIsLeft ? EEdgeSide::Left : EEdgeSide::Right
31 Объявляет — const TConstArrayView<FVector2D> ControlPoints = InDeformer.GetControlPoints();
32 Объявляет — const bool bDraggedIsTopEdge = InControlPointIndex == TopStartVertIndex || InControlPointIndex == TopEndVertIndex;
33 Записывает в OutDragStartHeight значение InDeformer.GetControlPoints()[InControlPointIndex].Y
34 Записывает в OutMidPointHeight значение bDraggedIsTopEdge ? ChooseConsistentEdgeVert(ELatticeEdgeType::Bottom, ControlPoints[BottomStartVertIndex], ControlPoints[BottomEndVertIndex]) : ChooseConsistentEdgeVert(ELatticeEdgeType::Top, ControlPoints[TopStartVertIndex], ControlPoints[TopEndVertIndex])
```

<a id="sym-168354"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::MakeMirrorOpForDragLatticeControlPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 40 · function

```
TOptional<FLatticePointTangentsMirrorOp> UE::CurveEditorTools::FLatticePointTangentsMirrorOp::MakeMirrorOpForDragLatticeControlPoint(int32 InControlPointIndex,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer,const FCurveEditor & InCurveEditor)
```

AST · строки 40–49

```
43 Объявляет — TOptional<FCurveMirrorData> CurveData = ComputeTangentMirrorData(InControlPointIndex, InCurveEditor, InCurveId, InDeformer);
44 Если (CurveData)
46   Возвращает FLatticePointTangentsMirrorOp(MoveTemp(*CurveData))
48 Возвращает {}
```

<a id="sym-168355"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 51 · function

```
void UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint(const FVector2D & InControlPoint,const FCurveEditor & CurveEditor)
```

AST · строки 51–72

```
53 Объявляет — const FCurveModelID& CurveId = CurveData.CurveId;
55 Объявляет — FCurveModel* CurveModel = CurveEditor.FindCurve(CurveId);
56 Если (!CurveModel)
58   Завершает вызов без значения
61 Объявляет — CurveEditor::FCurveTangentMirrorData& MirrorData = CurveData.TangentMirrorSolver.CurveData[CurveId];
62 Вызывает RecomputeMirroringParallel(CurveEditor, CurveId, MirrorData, InControlPoint.Y, // Flatten the tangents more if their key is closer to the side of the dragged control point, and don't flatten at all on opposite side. // Effectively, this interpolates the interpolated tangents... [this, &MirrorData](int32 KeyIndex, const FVector2D& InterpolatedTangents) { const float Alpha = CurveData.FalloffValues[KeyIndex]; const float OneMinus = 1.f - Alpha; // Weighted average of interpolated and original tangent value. Effectively, this is a linear falloff. return Alpha * InterpolatedTangents + OneMinus * MirrorData.TangentSolver.InitialValues[KeyIndex]; })
```

<a id="sym-168356"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint::__anon0eb1d6f90102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 66 · function

```
UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint::__anon0eb1d6f90102(int32 KeyIndex, const FVector2D& InterpolatedTangents)
```

Лямбда AST · строки 66–71

```
65 Захват лямбды — [this, &MirrorData]
67 Объявляет — const float Alpha = CurveData.FalloffValues[KeyIndex];
68 Объявляет — const float OneMinus = 1.f - Alpha;
70 Возвращает Alpha * InterpolatedTangents + OneMinus * MirrorData.TangentSolver.InitialValues[KeyIndex]
```

<a id="sym-168357"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 74 · function

```
TOptional<FLatticePointTangentsMirrorOp::FCurveMirrorData> UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData(int32 InControlPointIndex,const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer)
```

AST · строки 74–127

```
78 Объявляет — using namespace MirrorPointDetail;
79 Если (!ensure(InDeformer.NumCells() == 1))
81   Возвращает {}
84 Объявляет — EEdgeSide EdgeSide;
85 Объявляет — double DragStartHeight, MidPointHeight;
86 Вызывает GetDragStartAndMidpointHeights(InControlPointIndex, InDeformer, EdgeSide, DragStartHeight, MidPointHeight)
88 Объявляет — const auto[TopLeftIdx, TopRightIdx, BottomRightIdx, BottomLeftIdx] = InDeformer.GetCellIndices(0);
89 Объявляет — const TConstArrayView<FVector2D> ControlPoints = InDeformer.GetControlPoints();
90 Объявляет — const double MinX = FMath::Min(ControlPoints[TopLeftIdx].X, ControlPoints[BottomLeftIdx].X);
91 Объявляет — const double MaxX = FMath::Min(ControlPoints[TopRightIdx].X, ControlPoints[BottomRightIdx].X);
92 Объявляет — const double Width = MaxX - MinX;
93 Объявляет — TArray<float> FalloffValues;
98 Объявляет — const auto ComputeFalloff = [&InCurveEditor, EdgeSide, MinX, Width, &FalloffValues, &InCurveId] (const CurveEditor::FMirrorableTangentInfo& InTangentInfo) { const FCurveModel* Curve = InCurveEditor.FindCurve(InCurveId); const int32 NumKeys = InTangentInfo.MirrorableKeys.Num(); TArray<FKeyPosition> Positions; Positions.SetNumUninitialized(NumKeys, EAllowShrinking::No); Curve->GetKeyPositions(InTangentInfo.MirrorableKeys, Positions); FalloffValues.SetNumUninitialized(NumKeys); for (int32 Index = 0; Index < NumKeys; ++Index) { // If key is on the left = 0, and on right = 1. const float PercentFromLeft = (Positions[Index].InputValue - MinX) / Width; // If control point is on the left -> key on left side -> falloff = 1, key on right side -> falloff = 0 // If control point is on the right -> key on left side -> falloff = 0, key on right side -> falloff = 1 const float Falloff = EdgeSide == EEdgeSide::Left ? 1.f - PercentFromLeft : PercentFromLeft; FalloffValues[Index] = Falloff; } };
119 Объявляет — TArray<FKeyHandle> KeyHandles;
120 Объявляет — const TConstArrayView<FLatticePointMetaData> CellMetaData = InDeformer.GetCellMetaData(0);
121 Вызывает Algo::Transform(CellMetaData, KeyHandles, [](const FLatticePointMetaData& MetaData) { return MetaData.KeyHandle;} )
123 Объявляет — CurveEditor::FTangentMirrorSolver MirrorSolver(DragStartHeight, MidPointHeight);
124 Объявляет — const bool bHadTangentsToMirror = MirrorSolver.AddTangents(InCurveEditor, InCurveId, KeyHandles, ComputeFalloff);
126 Возвращает bHadTangentsToMirror ? FCurveMirrorData(InCurveId, MoveTemp(MirrorSolver), MoveTemp(FalloffValues)) : TOptional<FCurveMirrorData>()
```

<a id="sym-168358"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData::__anon0eb1d6f90202

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 100 · function

```
UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData::__anon0eb1d6f90202(const CurveEditor::FMirrorableTangentInfo& InTangentInfo)
```

Лямбда AST · строки 100–117

```
98 Захват лямбды — [&InCurveEditor, EdgeSide, MinX, Width, &FalloffValues, &InCurveId]
101 Объявляет — const FCurveModel* Curve = InCurveEditor.FindCurve(InCurveId);
102 Объявляет — const int32 NumKeys = InTangentInfo.MirrorableKeys.Num();
103 Объявляет — TArray<FKeyPosition> Positions;
104 Вызывает Positions.SetNumUninitialized(NumKeys, EAllowShrinking::No)
105 Вызывает Curve->GetKeyPositions(InTangentInfo.MirrorableKeys, Positions)
107 Вызывает FalloffValues.SetNumUninitialized(NumKeys)
108 Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
111   Объявляет — const float PercentFromLeft = (Positions[Index].InputValue - MinX) / Width;
114   Объявляет — const float Falloff = EdgeSide == EEdgeSide::Left ? 1.f - PercentFromLeft : PercentFromLeft;
115   Записывает в FalloffValues[Index] значение Falloff
```

<a id="sym-168359"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData::__anon0eb1d6f90302

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.cpp, строка 121 · function

```
UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData::__anon0eb1d6f90302(const FLatticePointMetaData& MetaData)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает MetaData.KeyHandle
```

<a id="sym-168360"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::MakeMirrorOpForDragLatticeControlPoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.h, строка 36 · prototype

```
TOptional<FLatticePointTangentsMirrorOp> UE::CurveEditorTools::FLatticePointTangentsMirrorOp::MakeMirrorOpForDragLatticeControlPoint(int32 InControlPointIndex,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer,const FCurveEditor & InCurveEditor UE_LIFETIMEBOUND)
```

Комментарий исходника

```
When dragging InControlPointIndex, checks whether the deformer contains keys that need mirroring, which are those that are user specified.
@return Set if there were keys to mirror when dragging the specifiec control point. Unset otherwise.
```

<a id="sym-168361"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.h, строка 42 · prototype

```
void UE::CurveEditorTools::FLatticePointTangentsMirrorOp::OnMovePoint(const FVector2D & InControlPoint,const FCurveEditor & CurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168355)

Комментарий исходника

```
Call with info about where the new control point is located.
```

<a id="sym-168362"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::FCurveMirrorData::FCurveMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.h, строка 55 · function

```
UE::CurveEditorTools::FLatticePointTangentsMirrorOp::FCurveMirrorData::FCurveMirrorData(FCurveModelID CurveId,CurveEditor::FTangentMirrorSolver && TangentMirrorSolver,TArray<float> && FalloffValues)
```

AST · строки 55–57

```
56 Инициализирует — : CurveId(CurveId), TangentMirrorSolver(MoveTemp(TangentMirrorSolver)), FalloffValues(MoveTemp(FalloffValues))
57 Пустое тело функции.
```

<a id="sym-168363"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::FLatticePointTangentsMirrorOp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.h, строка 62 · function

```
UE::CurveEditorTools::FLatticePointTangentsMirrorOp::FLatticePointTangentsMirrorOp(FCurveMirrorData && InCurveData)
```

AST · строки 62–64

```
63 Инициализирует — : CurveData(MoveTemp(InCurveData))
64 Пустое тело функции.
```

<a id="sym-168364"></a>

## UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/LatticePointTangentMirrorOp.h, строка 70 · prototype

```
TOptional<FCurveMirrorData> UE::CurveEditorTools::FLatticePointTangentsMirrorOp::ComputeTangentMirrorData(int32 InControlPointIndex,const FCurveEditor & CurveEditor,const FCurveModelID & InCurveId,const FPerCurveDeformer2D & InDeformer)
```

Комментарий исходника

```
Adds all keys that can be mirrored to this operation.
@return True, if any of the lattice's keys need mirroring.
```

<a id="sym-168365"></a>

## UE::CurveEditorTools::ChooseConsistentEdgeVert

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Mirror/MirrorUtils.h, строка 12 · function

```
double UE::CurveEditorTools::ChooseConsistentEdgeVert(ELatticeEdgeType EdgeType,const FVector2D & Vert1,const FVector2D & Vert2)
```

AST · строки 12–28

```
19 Выбор ветви — switch (EdgeType)
21   Ветка ELatticeEdgeType::Top
21     Возвращает FMath::Max(Vert1.Y, Vert2.Y)
22   Ветка ELatticeEdgeType::Bottom
22     Возвращает FMath::Min(Vert1.Y, Vert2.Y)
23   Ветка ELatticeEdgeType::Left
23     Возвращает FMath::Max(Vert1.X, Vert2.X)
24   Ветка ELatticeEdgeType::Right
24     Возвращает FMath::Min(Vert1.X, Vert2.X)
26   Ветка default
26     Вызывает checkNoEntry()
26     Возвращает 0
```

<a id="sym-168366"></a>

## UE::CurveEditorTools::ComputeMoveEdgeToOppositeData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/DeformerUtils.cpp, строка 9 · function

```
TOptional<FMoveEdgeToOppositeData> UE::CurveEditorTools::ComputeMoveEdgeToOppositeData(const FLatticeDeformer2D & InDeformer,int32 InEdgeIndex)
```

AST · строки 9–29

```
12 Если (InDeformer.NumCells() != 1)
14   Возвращает {}
17 Объявляет — const ELatticeEdgeType EdgeType = GetEdgeTypeFromIndexInSingleCellGrid(InEdgeIndex);
18 Если (EdgeType != ELatticeEdgeType::Top && EdgeType != ELatticeEdgeType::Bottom)
20   Возвращает {}
23 Объявляет — const ELatticeEdgeType OppositeEdge = GetOppositeEdge(EdgeType);
24 Объявляет — const int32 OppositeEdgeIndex = GetEdgeIndexInSingleCellGrid(OppositeEdge);
25 Объявляет — const FEdgeVertexIndices Indices = InDeformer.GetEdgeIndices(OppositeEdgeIndex);
26 Объявляет — const FLatticeControlEdge& Edge = InDeformer.GetControlEdge(InEdgeIndex);
27 Объявляет — const TArray<FVector2D, TInlineAllocator<2>> NewEdge = { Edge.Start(), Edge.End() };
28 Возвращает FMoveEdgeToOppositeData{ OppositeEdgeIndex, Indices, Edge }
```

<a id="sym-168367"></a>

## UE::CurveEditorTools::ComputeMoveEdgeToOppositeData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/DeformerUtils.h, строка 21 · prototype

```
TOptional<FMoveEdgeToOppositeData> UE::CurveEditorTools::ComputeMoveEdgeToOppositeData(const FLatticeDeformer2D & InDeformer,int32 InEdgeIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168366)

Комментарий исходника

```
@return Information about the edge to move to the opposite. Can only move the top or bottom edge.
```

<a id="sym-168368"></a>

## UE::CurveEditorTools::ComputeViewToViewContainerTransform

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 19 · function

```
FSlateLayoutTransform UE::CurveEditorTools::ComputeViewToViewContainerTransform(const SCurveEditorView & InView,const FCurveEditor & InCurveEditor)
```

AST · строки 19–26

```
21 Объявляет — const FSlateLayoutTransform ViewToAbsolute = InView.GetCachedGeometry().GetAccumulatedLayoutTransform();
22 Объявляет — const FSlateLayoutTransform ViewContainerToAbsolute = InCurveEditor.GetPanel()->GetViewContainerGeometry().GetAccumulatedLayoutTransform();
23 Объявляет — const FSlateLayoutTransform AbsoluteToViewContainer = ViewContainerToAbsolute.Inverse();
24 Объявляет — const FSlateLayoutTransform ViewToViewContainerTransform = Concatenate(ViewToAbsolute, AbsoluteToViewContainer);
25 Возвращает ViewToViewContainerTransform
```

<a id="sym-168369"></a>

## UE::CurveEditorTools::FLatticeBounds::MakeCombined

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 28 · function

```
FLatticeBounds UE::CurveEditorTools::FLatticeBounds::MakeCombined(const FLatticeBounds & InFirst,const FLatticeBounds & InOther)
```

AST · строки 28–40

```
30 Возвращает FLatticeBounds { InFirst.bIsVisible || InOther.bIsVisible, FVector2d::Min(InFirst.MinValues, InOther.MinValues), FVector2d::Max(InFirst.MaxValues, InOther.MaxValues), FVector2d::Min(InFirst.MinSlatePosition, InOther.MinSlatePosition), FVector2d::Max(InFirst.MaxSlatePosition, InOther.MaxSlatePosition), FVector2d::Min(InFirst.MinValuesCurveSpace, InOther.MinValuesCurveSpace), FVector2d::Max(InFirst.MaxValuesCurveSpace, InOther.MaxValuesCurveSpace) }
```

<a id="sym-168370"></a>

## UE::CurveEditorTools::ComputeBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 42 · function

```
FLatticeBounds UE::CurveEditorTools::ComputeBounds(const FCurveEditor & InCurveEditor)
```

AST · строки 42–59

```
44 Объявляет — FLatticeBounds Bounds;
45 Записывает в Bounds.MinValues значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
46 Записывает в Bounds.MaxValues значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
47 Записывает в Bounds.MinSlatePosition значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
48 Записывает в Bounds.MaxSlatePosition значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
49 Записывает в Bounds.MinValuesCurveSpace значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
50 Записывает в Bounds.MaxValuesCurveSpace значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
52 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectedKeySet = InCurveEditor.Selection.GetAll();
53 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectedKeySet)
55   Записывает в Bounds значение FLatticeBounds::MakeCombined(Bounds, ComputeCurveBounds(InCurveEditor, Pair.Key, Pair.Value.AsArray()))
58 Возвращает Bounds
```

<a id="sym-168371"></a>

## UE::CurveEditorTools::ComputeCurveBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 61 · function

```
FLatticeBounds UE::CurveEditorTools::ComputeCurveBounds(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

AST · строки 61–121

```
63 Объявляет — FLatticeBounds Bounds;
64 Записывает в Bounds.MinValues значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
65 Записывает в Bounds.MaxValues значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
66 Записывает в Bounds.MinSlatePosition значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
67 Записывает в Bounds.MaxSlatePosition значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
68 Записывает в Bounds.MinValuesCurveSpace значение { TNumericLimits<double>::Max(), TNumericLimits<double>::Max() }
69 Записывает в Bounds.MaxValuesCurveSpace значение { TNumericLimits<double>::Lowest(), TNumericLimits<double>::Lowest() }
71 Объявляет — const SCurveEditorView* View = InCurveEditor.FindFirstInteractiveView(InCurveId);
72 Если (!View)
74   Возвращает Bounds
79 Если (View->GetCachedGeometry().GetLocalSize() == FVector2D::ZeroVector)
81   Возвращает Bounds
84 Объявляет — FCurveModel* CurveModel = InCurveEditor.FindCurve(InCurveId);
85 Вызывает check(CurveModel)
87 Объявляет — TArray<FKeyPosition> KeyPositions;
88 Вызывает KeyPositions.SetNumUninitialized(InKeys.Num())
89 Вызывает CurveModel->GetKeyPositions(InKeys, KeyPositions)
91 Объявляет — const FTransform2d AbsToCurveSpace = View->GetViewToCurveTransform(InCurveId);
92 Объявляет — double M00, M01, M10, M11;
93 Вызывает AbsToCurveSpace.GetMatrix().GetMatrix(M00, M01, M10, M11)
95 Объявляет — FCurveEditorScreenSpace ViewSpace = View->GetCurveSpace(InCurveId);
96 Объявляет — const FSlateLayoutTransform ViewToViewContainerTransform = ComputeViewToViewContainerTransform(*View, InCurveEditor);
97 Цикл — for (int32 i = 0; i < KeyPositions.Num(); ++i)
99   Объявляет — const FKeyPosition& KeyPosition = KeyPositions[i];
100   Объявляет — const FVector2D Position_ViewSpace = FVector2D( ViewSpace.SecondsToScreen(KeyPosition.InputValue), ViewSpace.ValueToScreen(KeyPosition.OutputValue) );
103   Объявляет — const FVector2D PanelSpaceLocation = ViewToViewContainerTransform.TransformPoint(Position_ViewSpace);
105   Записывает в Bounds.bIsVisible значение true
107   Записывает в Bounds.MinValues.X значение FMath::Min(KeyPosition.InputValue, Bounds.MinValues.X)
108   Записывает в Bounds.MinValues.Y значение FMath::Min(KeyPosition.OutputValue, Bounds.MinValues.Y)
109   Записывает в Bounds.MaxValues.X значение FMath::Max(KeyPosition.InputValue, Bounds.MaxValues.X)
110   Записывает в Bounds.MaxValues.Y значение FMath::Max(KeyPosition.OutputValue, Bounds.MaxValues.Y)
112   Записывает в Bounds.MinSlatePosition значение FVector2D::Min(PanelSpaceLocation, Bounds.MinSlatePosition)
113   Записывает в Bounds.MaxSlatePosition значение FVector2D::Max(PanelSpaceLocation, Bounds.MaxSlatePosition)
115   Объявляет — const FVector2D CurveSpacePosition = TransformAbsoluteToCurveSpace(AbsToCurveSpace, FVector2D{ KeyPosition.InputValue, KeyPosition.OutputValue });
116   Записывает в Bounds.MinValuesCurveSpace значение FVector2D::Min(CurveSpacePosition, Bounds.MinValuesCurveSpace)
117   Записывает в Bounds.MaxValuesCurveSpace значение FVector2D::Max(CurveSpacePosition, Bounds.MaxValuesCurveSpace)
120 Возвращает Bounds
```

<a id="sym-168372"></a>

## UE::CurveEditorTools::TransformViewToViewContainer

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 123 · function

```
bool UE::CurveEditorTools::TransformViewToViewContainer(const FCurveEditor & InCurveEditor,TConstArrayView<FVector2D> InControlPoints,TArrayView<FVector2D> OutTransformedToViewContainer)
```

AST · строки 123–164

```
129 Вызывает check(InControlPoints.Num() <= OutTransformedToViewContainer.Num())
131 Объявляет — const SCurveEditorView* View = [&InCurveEditor]() -> const SCurveEditorView* { for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.Selection.GetAll()) { if (const SCurveEditorView* View = InCurveEditor.FindFirstInteractiveView(Pair.Key)) { return View; } } return nullptr; }();
144 Если (!View || View->GetCachedGeometry().GetLocalSize() == FVector2D::ZeroVector)
146   Возвращает false
151 Объявляет — const FCurveEditorScreenSpace ViewSpace = View->GetViewSpace();
152 Объявляет — const FSlateLayoutTransform ViewToViewContainerTransform = ComputeViewToViewContainerTransform(*View, InCurveEditor);
154 Цикл — for (int32 Index = 0; Index < InControlPoints.Num(); ++Index)
156   Объявляет — const FVector2D& ControlPoint = InControlPoints[Index];
157   Объявляет — const FVector2D Position_ViewSpace = FVector2D( ViewSpace.SecondsToScreen(ControlPoint.X), ViewSpace.ValueToScreen(ControlPoint.Y) );
160   Объявляет — const FVector2D Position_ViewContainerSpace = ViewToViewContainerTransform.TransformPoint(Position_ViewSpace);
161   Записывает в OutTransformedToViewContainer[Index] значение Position_ViewContainerSpace
163 Возвращает true
```

<a id="sym-168373"></a>

## UE::CurveEditorTools::TransformViewToViewContainer::__anon33cae4b40102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 132 · function

```
const SCurveEditorView * UE::CurveEditorTools::TransformViewToViewContainer::__anon33cae4b40102()
```

Лямбда AST · строки 132–141

```
131 Захват лямбды — [&InCurveEditor]
133 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InCurveEditor.Selection.GetAll())
135   Если (const SCurveEditorView* View = InCurveEditor.FindFirstInteractiveView(Pair.Key))
137     Возвращает View
140 Возвращает nullptr
```

<a id="sym-168374"></a>

## UE::CurveEditorTools::LatticeDrawConstants::GetPointGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 177 · function

```
FGeometry UE::CurveEditorTools::LatticeDrawConstants::GetPointGeometry(const FGeometry & InLatticeGeometry,const FVector2D & ControlPoint)
```

AST · строки 177–183

```
179 Объявляет — const FVector2D PointBoxSize(ControlPointAnchorWidth, ControlPointAnchorWidth);
180 Объявляет — const FVector2D Translation = ControlPoint - FVector2D(ControlPointAnchorWidth / 2.f);
181 Объявляет — const FGeometry PointGeometry = InLatticeGeometry.MakeChild(PointBoxSize, FSlateLayoutTransform(Translation));
182 Возвращает PointGeometry
```

<a id="sym-168375"></a>

## UE::CurveEditorTools::LatticeDrawConstants::GetEdgeRenderInfo

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 194 · function

```
FRotatedEdgeInfo UE::CurveEditorTools::LatticeDrawConstants::GetEdgeRenderInfo(const FGeometry & InViewContainerGeometry,const FVector2D & Start,const FVector2D & End,bool bOffsetEdgeCenter=true)
```

AST · строки 194–219

```
196 Объявляет — const FVector2D StartToEnd = End - Start;
197 Объявляет — const float EdgeLength = StartToEnd.Length();
198 Объявляет — const FVector2D EdgeBoxSize(EdgeLength, LatticeDrawConstants::EdgeHoveredSideSize);
202 Объявляет — float Angle = FMath::Acos(StartToEnd.X / EdgeLength);
204 Объявляет — const bool bEdgePointsUp = StartToEnd.Y < 0.f;
206 Обновляет Angle операцией *= с bEdgePointsUp ? -1.f : 1.f
208 Объявляет — FVector2D Translation = Start;
210 Объявляет — FVector2D Offset(0.0, LatticeDrawConstants::EdgeHoveredSideSize / 2.0);
211 Записывает в Offset значение Offset.GetRotated(FMath::RadiansToDegrees(Angle))
212 Если (bOffsetEdgeCenter)
214   Обновляет Translation операцией -= с Offset
217 Объявляет — const FGeometry ChildGeometry = InViewContainerGeometry.MakeChild(EdgeBoxSize, FSlateLayoutTransform(Translation));
218 Возвращает { ChildGeometry, Angle, Offset}
```

<a id="sym-168376"></a>

## UE::CurveEditorTools::ComputeLatticeHoverState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 222 · function

```
FLatticeHoverState UE::CurveEditorTools::ComputeLatticeHoverState(const FGeometry & InViewContainerGeometry,const FVector2D & InMouseScreenPosition,TConstArrayView<FVector2D> InControlPoints,TConstArrayView<FLatticeControlEdge> InControlEdges,int32 InNumPointsInX,int32 InNumCells)
```

AST · строки 222–288

```
231 Объявляет — FLatticeHoverState HoverState;
233 Цикл — for (int32 Index = 0; Index < InControlPoints.Num(); ++Index)
235   Объявляет — const FVector2D& ControlPoint = InControlPoints[Index];
236   Объявляет — const FGeometry PointGeometry = LatticeDrawConstants::GetPointGeometry(InViewContainerGeometry, ControlPoint);
237   Если (PointGeometry.IsUnderLocation(InMouseScreenPosition))
239     Записывает в HoverState.HoveredControlPoint значение Index
241     Возвращает HoverState
245 Объявляет — const FSlateRenderTransform& ViewContainerToAbsolute = InViewContainerGeometry.GetAccumulatedRenderTransform();
246 Объявляет — const FSlateRenderTransform& AbsoluteToViewContainer = ViewContainerToAbsolute.Inverse();
247 Объявляет — const FVector2D Mouse_ViewContainer = AbsoluteToViewContainer.TransformPoint(InMouseScreenPosition);
248 Цикл — for (int32 Index = 0; Index < InControlEdges.Num(); ++Index)
250   Объявляет — const FLatticeControlEdge& Edge = InControlEdges[Index];
251   Объявляет — const FVector2D& Start = Edge.Start();
252   Объявляет — const FVector2D& End = Edge.End();
253   Объявляет — constexpr bool bOffsetEdgeCenter = false;
254   Объявляет — const auto[EdgeGeometry, Angle, Offset] = LatticeDrawConstants::GetEdgeRenderInfo(InViewContainerGeometry, Start, End, bOffsetEdgeCenter);
257   Объявляет — const FVector2D StartCenter_ViewContainer = Start - Offset;
258   Объявляет — const FVector2D StartCenterToMouse_ViewContainer = Mouse_ViewContainer - StartCenter_ViewContainer;
259   Объявляет — const FVector2D RotatedStartToMouse_ViewContainer = StartCenterToMouse_ViewContainer.GetRotated(FMath::RadiansToDegrees(-Angle));
260   Объявляет — const FVector2D RotatedMouse_ViewContainer = Start + RotatedStartToMouse_ViewContainer;
261   Объявляет — const FSlateRect BoundingBox_ScreenSpace = EdgeGeometry.GetLayoutBoundingRect();
262   Объявляет — const FVector2D RotatedMousePosition_ScreenSpace = ViewContainerToAbsolute.TransformPoint(RotatedMouse_ViewContainer);
263   Если (BoundingBox_ScreenSpace.ContainsPoint(RotatedMousePosition_ScreenSpace))
265     Записывает в HoverState.HoveredEdge значение Index
266     Возвращает HoverState
270 Цикл — for (int32 CellIndex = 0; CellIndex < InNumCells; ++CellIndex)
272   Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = GetCellIndices(CellIndex, InNumPointsInX);
273   Объявляет — const bool bIsInTriangle1 = IsPointInTriangle( Mouse_ViewContainer, InControlPoints[TopLeft], InControlPoints[TopRight], InControlPoints[BottomRight] );
276   Объявляет — const bool bIsInTriangle2 = IsPointInTriangle( Mouse_ViewContainer, InControlPoints[BottomRight], InControlPoints[BottomLeft], InControlPoints[TopLeft] );
279   Объявляет — const bool bIsInCell = bIsInTriangle1 || bIsInTriangle2;
280   Если (bIsInCell)
282     Записывает в HoverState.HoveredCell значение CellIndex
283     Возвращает HoverState
287 Возвращает HoverState
```

<a id="sym-168377"></a>

## UE::CurveEditorTools::DrawControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 290 · function

```
void UE::CurveEditorTools::DrawControlPoints(const FLatticeControlsDrawData & InDrawData,const FGeometry & InViewContainerGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 290–311

```
294 Цикл — for (int32 Index = 0; Index < InDrawData.ControlPoints.Num(); ++Index)
296   Объявляет — const FVector2D& ControlPoint = InDrawData.ControlPoints[Index];
297   Объявляет — const FGeometry PointGeometry = LatticeDrawConstants::GetPointGeometry(InViewContainerGeometry, ControlPoint);
298   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InPaintOnLayerId, PointGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
302   Если (InDrawData.HoverState.HoveredControlPoint.Get(INDEX_NONE) == Index)
304     Объявляет — const FLinearColor HighlightColor = FLinearColor::White.CopyWithNewOpacity(LatticeDrawConstants::ControlPointHighlightAlpha);
305     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InPaintOnLayerId, PointGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, HighlightColor )
```

<a id="sym-168378"></a>

## UE::CurveEditorTools::DrawControlEdges

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 313 · function

```
void UE::CurveEditorTools::DrawControlEdges(const FLatticeControlsDrawData & InDrawData,const FGeometry & InViewContainerGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 313–350

```
317 Цикл — for (int32 Index = 0; Index < InDrawData.ControlEdges.Num(); ++Index)
319   Объявляет — const FLatticeControlEdge& Edge = InDrawData.ControlEdges[Index];
320   Объявляет — const FVector2D& Start = Edge.Start();
321   Объявляет — const FVector2D& End = Edge.End();
323   Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, InPaintOnLayerId, InViewContainerGeometry.ToPaintGeometry(), { FVector2f(Start.X, Start.Y), FVector2f(End.X, End.Y) }, ESlateDrawEffect::None, FLinearColor::White, 1.f, LatticeDrawConstants::ControlEdgeDashLength )
334   Если (InDrawData.HoverState.HoveredEdge == Index)
336     Объявляет — const auto[EdgeGeometry, Angle, _] = LatticeDrawConstants::GetEdgeRenderInfo(InViewContainerGeometry, Start, End);
337     Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, InPaintOnLayerId, EdgeGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, Angle, FVector2f(0, 0), FSlateDrawElement::RelativeToElement, FLinearColor::White.CopyWithNewOpacity(LatticeDrawConstants::EdgeHighlightAlpha) )
```

<a id="sym-168379"></a>

## UE::CurveEditorTools::DrawHoveredCells

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 352 · function

```
void UE::CurveEditorTools::DrawHoveredCells(const FLatticeControlsDrawData & InDrawData,const FGeometry & InViewContainerGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 352–391

```
356 Если (!InDrawData.HoverState.HoveredCell)
358   Завершает вызов без значения
361 Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = GetCellIndices(*InDrawData.HoverState.HoveredCell, InDrawData.MatrixWidth);
362 Объявляет — FVector2D Vert_TopLeft = InDrawData.ControlPoints[TopLeft];
363 Объявляет — FVector2D Vert_TopRight = InDrawData.ControlPoints[TopRight];
364 Объявляет — FVector2D Vert_BottomRight = InDrawData.ControlPoints[BottomRight];
365 Объявляет — FVector2D Vert_BottomLeft = InDrawData.ControlPoints[BottomLeft];
366 Вызывает InsetQuadBy(Vert_TopLeft, Vert_TopRight, Vert_BottomRight, Vert_BottomLeft, LatticeDrawConstants::CellHoverInset)
368 Объявляет — const FVector2f TexturePos(0.f, 0.f);
369 Объявляет — const FSlateRenderTransform& Transform = InViewContainerGeometry.GetAccumulatedRenderTransform();
370 Объявляет — const FColor TintColor = FLinearColor::White.CopyWithNewOpacity(LatticeDrawConstants::EdgeHighlightAlpha).ToFColor(true);
371 Объявляет — const TArray Vertices { FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(Vert_TopLeft.X, Vert_TopLeft.Y), TexturePos, TintColor), FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(Vert_TopRight.X, Vert_TopRight.Y), TexturePos, TintColor), FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(Vert_BottomRight.X, Vert_BottomRight.Y), TexturePos, TintColor), FSlateVertex::Make<ESlateVertexRounding::Disabled>(Transform, FVector2f(Vert_BottomLeft.X, Vert_BottomLeft.Y), TexturePos, TintColor) };
380 Объявляет — const float AngleTopLeft = FMath::Acos(FVector2D::DotProduct(Vert_BottomLeft - Vert_TopLeft, Vert_TopRight - Vert_TopLeft));
381 Объявляет — const float AngleBottomRight = FMath::Acos(FVector2D::DotProduct(Vert_BottomLeft - Vert_BottomRight, Vert_TopRight - Vert_BottomRight));
382 Объявляет — const bool bRotate = AngleTopLeft >= FMath::DegreesToRadians(180.f) || AngleBottomRight >= FMath::DegreesToRadians(180.f);
383 Объявляет — const TArray<SlateIndex> Indices = bRotate ? TArray<SlateIndex>{ 0, 1, 2, 0, 2, 3 } : TArray<SlateIndex>{ 1, 2, 3, 3, 0, 1};
385 Объявляет — const FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle( *FAppStyle::GetBrush("Sequencer.SectionArea.Background") // This is completely white so we can just multiply it with the TintColor );
388 Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, InPaintOnLayerId, ResourceHandle, Vertices, Indices, nullptr, 0, 0 )
```

<a id="sym-168380"></a>

## UE::CurveEditorTools::DrawLatticeControls

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.cpp, строка 393 · function

```
void UE::CurveEditorTools::DrawLatticeControls(const FLatticeControlsDrawData & InDrawData,const FGeometry & InViewContainerGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 393–406

```
401 Вызывает DrawHoveredCells(InDrawData, InViewContainerGeometry, OutDrawElements, InPaintOnLayerId)
403 Вызывает DrawControlEdges(InDrawData, InViewContainerGeometry, OutDrawElements, InPaintOnLayerId)
405 Вызывает DrawControlPoints(InDrawData, InViewContainerGeometry, OutDrawElements, InPaintOnLayerId)
```

<a id="sym-168381"></a>

## UE::CurveEditorTools::ComputeViewToViewContainerTransform

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 30 · prototype

```
FSlateLayoutTransform UE::CurveEditorTools::ComputeViewToViewContainerTransform(const SCurveEditorView & InView,const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168368)

Комментарий исходника

```
Obtains the transform required to transform evaluated key positions to that space used by ICurveEditorToolExtension::OnPaint.
The widget hierarchy is SCurveEditorViewContainer -> SCurveEditorView.
- SCurveEditorView is used to evaluate key positions.
- ICurveEditorToolExtension::OnPaint receives the FGeometry of SCurveEditorView
```

<a id="sym-168382"></a>

## UE::CurveEditorTools::FLatticeBounds::MakeCombined

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 50 · prototype

```
FLatticeBounds UE::CurveEditorTools::FLatticeBounds::MakeCombined(const FLatticeBounds & InFirst,const FLatticeBounds & InOther)
```

[Разбор связанной реализации](symbols-0169.md#sym-168369)

<a id="sym-168383"></a>

## UE::CurveEditorTools::ComputeBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 54 · prototype

```
FLatticeBounds UE::CurveEditorTools::ComputeBounds(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168370)

Комментарий исходника

```
Computes the min and max slate and value points in the user's selection.
```

<a id="sym-168384"></a>

## UE::CurveEditorTools::ComputeCurveBounds

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 56 · prototype

```
FLatticeBounds UE::CurveEditorTools::ComputeCurveBounds(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeys)
```

[Разбор связанной реализации](symbols-0169.md#sym-168371)

Комментарий исходника

```
Computes the bounds just for the given curve.
```

<a id="sym-168385"></a>

## UE::CurveEditorTools::TransformViewToViewContainer

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 67 · prototype

```
bool UE::CurveEditorTools::TransformViewToViewContainer(const FCurveEditor & InCurveEditor,TConstArrayView<FVector2D> InControlPoints,TArrayView<FVector2D> OutTransformedToViewContainer)
```

[Разбор связанной реализации](symbols-0169.md#sym-168372)

Комментарий исходника

```
Transforms the values of the control points to where they should be drawn in InLatticeGeometry.
@param InCurveEditor Needed to get interactive view for transforming values.
@param InBounds The bounds as computed by ComputeBounds
@param InLatticeGeometry The result of MakeLatticeGeometry
@param InControlPoints The points to transform
@param OutTransformedToViewContainer Will contain the transformed points; must be equal length to InControlPoints.
@return Whether OutTransformed was written to.
```

<a id="sym-168386"></a>

## UE::CurveEditorTools::ComputeLatticeHoverState

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 82 · prototype

```
FLatticeHoverState UE::CurveEditorTools::ComputeLatticeHoverState(const FGeometry & InViewContainerGeometry,const FVector2D & InMouseScreenPosition,TConstArrayView<FVector2D> InControlPoints,TConstArrayView<FLatticeControlEdge> InControlEdges,int32 InNumPointsInX,int32 InNumCells)
```

[Разбор связанной реализации](symbols-0169.md#sym-168376)

Комментарий исходника

```
Computes which elements should be hovered.
@param InViewContainerGeometry The result of MakeLatticeGeometry
@param InMouseScreenPosition The screen space position of the mouse
@param InControlPoints The control points of the lattice deformer, already transformed using TransformControlPointsToSlate.
@param InControlEdges The edges of the lattice deformer.
@param InNumPointsInX The number of points InControlPoints has in x direction
@param InNumCells Total number of cells in the deformer
```

<a id="sym-168387"></a>

## UE::CurveEditorTools::DrawLatticeControls

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeDrawUtils.h, строка 98 · prototype

```
void UE::CurveEditorTools::DrawLatticeControls(const FLatticeControlsDrawData & InDrawData,const FGeometry & InViewContainerGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

[Разбор связанной реализации](symbols-0169.md#sym-168380)

Комментарий исходника

```
Draws the lattice controls.
@param InDrawData 
@param InViewContainerGeometry The result of MakeLatticeGeometry
@param OutDrawElements 
@param InPaintOnLayerId
```

<a id="sym-168388"></a>

## UE::CurveEditorTools::MatrixIndicesToFlatIndex

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 15 · function

```
int32 UE::CurveEditorTools::MatrixIndicesToFlatIndex(int32 InColumn,int32 InRow,int32 InNumColumns)
```

AST · строки 15–18

```
17 Возвращает InColumn + InRow * InNumColumns
```

<a id="sym-168389"></a>

## UE::CurveEditorTools::FlatIndexToMatrixIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 20 · function

```
FMatrixIndices UE::CurveEditorTools::FlatIndexToMatrixIndices(int32 InFlatIndex,int32 InNumColumns)
```

AST · строки 20–25

```
22 Объявляет — const int32 Col = InFlatIndex % InNumColumns;
23 Объявляет — const int32 Row = InFlatIndex / InNumColumns;
24 Возвращает FMatrixIndices{ Col, Row }
```

<a id="sym-168390"></a>

## UE::CurveEditorTools::GetMatrixCellSlotsWithCorner

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 27 · function

```
FCellCornerIndices UE::CurveEditorTools::GetMatrixCellSlotsWithCorner(int32 InCornerIndex,int32 InNumLatticePointColumns,int32 InNumLatticePointRows)
```

AST · строки 27–46

```
29 Объявляет — const auto[Column, Row] = FlatIndexToMatrixIndices(InCornerIndex, InNumLatticePointColumns);
31 Объявляет — FCellCornerIndices Result;
32 Объявляет — const int32 MaxColumnIndex = InNumLatticePointColumns - 1;
33 Объявляет — const int32 MaxRowIndex = InNumLatticePointRows - 1;
35 Объявляет — const bool bHasTopLeftCell = Column > 0 && Row > 0;
36 Объявляет — const bool bHasTopRightCell = Column < MaxColumnIndex && Row > 0;
37 Объявляет — const bool bHasBottomRightCell = Column < MaxColumnIndex && Row < MaxRowIndex;
38 Объявляет — const bool bHasBottomLeftCell = Column > 0 && Row < MaxRowIndex;
40 Записывает в Result.TopLeft значение bHasTopLeftCell ? MatrixIndicesToFlatIndex(Column - 1 , Row - 1 , InNumLatticePointColumns - 1) : INDEX_NONE
41 Записывает в Result.TopRight значение bHasTopRightCell ? MatrixIndicesToFlatIndex(Column , Row - 1 , InNumLatticePointColumns - 1) : INDEX_NONE
42 Записывает в Result.BottomLeft значение bHasBottomLeftCell ? MatrixIndicesToFlatIndex(Column - 1 , Row , InNumLatticePointColumns - 1) : INDEX_NONE
43 Записывает в Result.BottomRight значение bHasBottomRightCell ? MatrixIndicesToFlatIndex(Column , Row , InNumLatticePointColumns - 1) : INDEX_NONE
45 Возвращает Result
```

<a id="sym-168391"></a>

## UE::CurveEditorTools::GetEdgeIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 48 · function

```
FEdgeVertexIndices UE::CurveEditorTools::GetEdgeIndices(int32 InEdgeIndex,int32 InNumPointsInWidth,int32 InNumPointsInHeight)
```

AST · строки 48–72

```
50 Объявляет — const int32 HorizontalEdges = (InNumPointsInWidth - 1) * InNumPointsInHeight;
53 Если (InEdgeIndex < HorizontalEdges)
56   Объявляет — const int32 Row = InEdgeIndex / (InNumPointsInWidth - 1);
57   Объявляет — const int32 Col = InEdgeIndex % (InNumPointsInWidth - 1);
58   Объявляет — const int32 Left = Row * InNumPointsInWidth + Col;
59   Объявляет — const int32 Right = Row * InNumPointsInWidth + (Col + 1);
60   Возвращает { Left, Right }
62 Иначе
65   Объявляет — const int32 VerticalIndex = InEdgeIndex - HorizontalEdges;
66   Объявляет — const int32 Column = VerticalIndex % InNumPointsInWidth;
67   Объявляет — const int32 Row = VerticalIndex / InNumPointsInWidth;
68   Объявляет — const int32 Top = Row * InNumPointsInWidth + Column;
69   Объявляет — const int32 Bottom = (Row + 1) * InNumPointsInWidth + Column;
70   Возвращает { Top, Bottom }
```

<a id="sym-168392"></a>

## UE::CurveEditorTools::GetCellIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 74 · function

```
FCellVertexIndices UE::CurveEditorTools::GetCellIndices(int32 InCellIndex,int32 InNumPointsInWidth)
```

AST · строки 74–87

```
76 Объявляет — FCellVertexIndices CellIndices;
78 Объявляет — const int32 CellWidth = InNumPointsInWidth - 1;
79 Объявляет — const auto[CellColumn, CellRow] = FlatIndexToMatrixIndices(InCellIndex, CellWidth);
81 Записывает в CellIndices.TopLeft значение MatrixIndicesToFlatIndex(CellColumn, CellRow, InNumPointsInWidth)
82 Записывает в CellIndices.TopRight значение MatrixIndicesToFlatIndex(CellColumn + 1, CellRow, InNumPointsInWidth)
83 Записывает в CellIndices.BottomRight значение MatrixIndicesToFlatIndex(CellColumn + 1, CellRow + 1, InNumPointsInWidth)
84 Записывает в CellIndices.BottomLeft значение MatrixIndicesToFlatIndex(CellColumn, CellRow + 1, InNumPointsInWidth)
86 Возвращает CellIndices
```

<a id="sym-168393"></a>

## UE::CurveEditorTools::IsLatticeTooSmall

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 89 · function

```
bool UE::CurveEditorTools::IsLatticeTooSmall(const FVector2D & InMin,const FVector2D & InMax)
```

AST · строки 89–94

```
91 Объявляет — const FVector2D DeltaValues = InMax - InMin;
92 Объявляет — const bool bTooSmall = DeltaValues.X < UE_KINDA_SMALL_NUMBER || DeltaValues.Y < UE_KINDA_SMALL_NUMBER;
93 Возвращает bTooSmall
```

<a id="sym-168394"></a>

## UE::CurveEditorTools::GenerateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 96 · function

```
TArray<FVector2D> UE::CurveEditorTools::GenerateControlPoints(int32 InNumCellsInX,int32 InNumCellsInY,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

AST · строки 96–127

```
98 Объявляет — TArray<FVector2D> ControlPoints;
100 Если (!ensure(InBottomLeft.X < InTopRight.X) || !ensure(InBottomLeft.Y < InTopRight.Y))
102   Возвращает ControlPoints
105 Объявляет — const int32 NumPointsInWidth = InNumCellsInX + 1;
106 Объявляет — const int32 NumPointsInHeight = InNumCellsInY + 1;
107 Объявляет — const int32 NumControlPoints = NumPointsInWidth * NumPointsInHeight;
108 Если (NumControlPoints <= 0)
110   Возвращает ControlPoints
112 Вызывает ControlPoints.SetNumUninitialized(NumControlPoints)
114 Объявляет — const double DeltaX = (InTopRight.X - InBottomLeft.X) / static_cast<double>(InNumCellsInX);
115 Объявляет — const double DeltaY = (InTopRight.Y - InBottomLeft.Y) / static_cast<double>(InNumCellsInY);
116 Цикл — for (int32 X = 0; X < NumPointsInWidth; ++X)
118   Цикл — for (int32 Y = 0; Y < NumPointsInWidth; ++Y)
120     Объявляет — const int32 Index = MatrixIndicesToFlatIndex(X, Y, NumPointsInWidth);
121     Объявляет — const FVector2D ControlPosition(InBottomLeft.X + DeltaX * X, InBottomLeft.Y + DeltaY * Y);
122     Записывает в ControlPoints[Index] значение ControlPosition
126 Возвращает ControlPoints
```

<a id="sym-168395"></a>

## UE::CurveEditorTools::TransformPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 129 · function

```
TArray<FVector2D> UE::CurveEditorTools::TransformPoints(const FTransform2d & InTransform,TConstArrayView<FVector2D> InControlPoints)
```

AST · строки 129–139

```
131 Объявляет — TArray<FVector2D> TransformedPoints;
132 Вызывает TransformedPoints.Reserve(InControlPoints.Num())
133 Вызывает Algo::Transform(InControlPoints, TransformedPoints, [&InTransform](const FVector2D& ControlPoint) { const FVector2D Transformed = InTransform.TransformPoint(ControlPoint); return Transformed; })
138 Возвращает TransformedPoints
```

<a id="sym-168396"></a>

## UE::CurveEditorTools::TransformPoints::__anona93183460102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.cpp, строка 134 · function

```
UE::CurveEditorTools::TransformPoints::__anona93183460102(const FVector2D& ControlPoint)
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [&InTransform]
135 Объявляет — const FVector2D Transformed = InTransform.TransformPoint(ControlPoint);
136 Возвращает Transformed
```

<a id="sym-168397"></a>

## UE::CurveEditorTools::MatrixIndicesToFlatIndex

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 20 · prototype

```
int32 UE::CurveEditorTools::MatrixIndicesToFlatIndex(int32 InColumn,int32 InRow,int32 InNumColumns)
```

[Разбор связанной реализации](symbols-0169.md#sym-168388)

Комментарий исходника

```
@return Index you can use in a TArray representing a 2D matrix.
```

<a id="sym-168398"></a>

## UE::CurveEditorTools::FlatIndexToMatrixIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 28 · prototype

```
FMatrixIndices UE::CurveEditorTools::FlatIndexToMatrixIndices(int32 InFlatIndex,int32 InNumColumns)
```

[Разбор связанной реализации](symbols-0169.md#sym-168389)

Комментарий исходника

```
@return Matrix Column and Row that InFlatIndex maps to if matrix is InNumColumns wide. Does not check bounds.
```

<a id="sym-168399"></a>

## UE::CurveEditorTools::GetMatrixCellSlotsWithCorner

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 38 · prototype

```
FCellCornerIndices UE::CurveEditorTools::GetMatrixCellSlotsWithCorner(int32 InCornerIndex,int32 InNumLatticePointColumns,int32 InNumLatticePointRows)
```

[Разбор связанной реализации](symbols-0169.md#sym-168390)

Комментарий исходника

```
Suppose you have nxm matrix of lattice points that forms a (n-1)x(m-1) matrix of cells, returns the flat indices of the cells that share InCornerIndex.
```

<a id="sym-168400"></a>

## UE::CurveEditorTools::GetEdgeIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 51 · prototype

```
FEdgeVertexIndices UE::CurveEditorTools::GetEdgeIndices(int32 InEdgeIndex,int32 InNumPointsInWidth,int32 InNumPointsInHeight)
```

[Разбор связанной реализации](symbols-0169.md#sym-168391)

Комментарий исходника

```
@param InEdgeIndex Index of the edge according to how it is described in FLatticeDeformer2D.
@param InNumPointsInWidth The number of points in the x direction (num cells in x-direction + 1)
@param InNumPointsInHeight The number of points in the z direction (num cells in z-direction + 1)
@return The corner indices of the cell.
```

<a id="sym-168401"></a>

## UE::CurveEditorTools::FCellVertexIndices::IsValid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 60 · function

```
bool UE::CurveEditorTools::FCellVertexIndices::IsValid() const
```

AST · строки 60–64

```
63 Возвращает TopLeft != INDEX_NONE && ensure(TopRight != INDEX_NONE) && ensure(BottomRight != INDEX_NONE) && ensure(BottomLeft != INDEX_NONE)
```

<a id="sym-168402"></a>

## UE::CurveEditorTools::GetCellIndices

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 71 · prototype

```
FCellVertexIndices UE::CurveEditorTools::GetCellIndices(int32 InCellIndex,int32 InNumPointsInWidth)
```

[Разбор связанной реализации](symbols-0169.md#sym-168392)

Комментарий исходника

```
@param InCellIndex Index of the cell according to how it is described in FLatticeDeformer2D.
@param InNumPointsInWidth The number of points in the x direction (num cells in x-direction + 1)
@return The corner indices of the cell.
```

<a id="sym-168403"></a>

## UE::CurveEditorTools::GetEdgeIndexInSingleCellGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 81 · prototype

```
int32 UE::CurveEditorTools::GetEdgeIndexInSingleCellGrid(ELatticeEdgeType Type)
```

[Разбор связанной реализации](symbols-0169.md#sym-168409)

Комментарий исходника

```
@return Assuming the lattice grid consists of a single cell, gets the specified edge.
```

<a id="sym-168404"></a>

## UE::CurveEditorTools::GetEdgeTypeFromIndexInSingleCellGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 83 · prototype

```
ELatticeEdgeType UE::CurveEditorTools::GetEdgeTypeFromIndexInSingleCellGrid(int32 InEdgeIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168410)

Комментарий исходника

```
@return Assuming the lattice grid consists of a single cell, gets type of edge based off of its index.
```

<a id="sym-168405"></a>

## UE::CurveEditorTools::GetOppositeEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 86 · prototype

```
ELatticeEdgeType UE::CurveEditorTools::GetOppositeEdge(ELatticeEdgeType Type)
```

[Разбор связанной реализации](symbols-0169.md#sym-168411)

Комментарий исходника

```
@return The opposite edge of the passed in edge
```

<a id="sym-168406"></a>

## UE::CurveEditorTools::IsLatticeTooSmall

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 89 · prototype

```
bool UE::CurveEditorTools::IsLatticeTooSmall(const FVector2D & InMin,const FVector2D & InMax)
```

[Разбор связанной реализации](symbols-0169.md#sym-168393)

Комментарий исходника

```
@return Whether a lattice can be formed by these points.
```

<a id="sym-168407"></a>

## UE::CurveEditorTools::GenerateControlPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 92 · prototype

```
TArray<FVector2D> UE::CurveEditorTools::GenerateControlPoints(int32 InNumCellsInX,int32 InNumCellsInY,const FVector2D & InBottomLeft,const FVector2D & InTopRight)
```

[Разбор связанной реализации](symbols-0169.md#sym-168394)

Комментарий исходника

```
@return The lattice control points given the construction arguments. Use GetCellIndices to access cell control points.
```

<a id="sym-168408"></a>

## UE::CurveEditorTools::TransformPoints

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 95 · prototype

```
TArray<FVector2D> UE::CurveEditorTools::TransformPoints(const FTransform2d & InTransform,TConstArrayView<FVector2D> InControlPoints)
```

[Разбор связанной реализации](symbols-0169.md#sym-168395)

Комментарий исходника

```
@return InControlPoints transformed by InTransform.
```

<a id="sym-168409"></a>

## UE::CurveEditorTools::GetEdgeIndexInSingleCellGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 100 · function

```
int32 UE::CurveEditorTools::GetEdgeIndexInSingleCellGrid(ELatticeEdgeType Type)
```

AST · строки 100–104

```
103 Возвращает static_cast<int32>(Type)
```

<a id="sym-168410"></a>

## UE::CurveEditorTools::GetEdgeTypeFromIndexInSingleCellGrid

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 106 · function

```
ELatticeEdgeType UE::CurveEditorTools::GetEdgeTypeFromIndexInSingleCellGrid(int32 InEdgeIndex)
```

AST · строки 106–110

```
109 Возвращает static_cast<ELatticeEdgeType>(InEdgeIndex)
```

<a id="sym-168411"></a>

## UE::CurveEditorTools::GetOppositeEdge

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Misc/LatticeUtils.h, строка 112 · function

```
ELatticeEdgeType UE::CurveEditorTools::GetOppositeEdge(ELatticeEdgeType Type)
```

AST · строки 112–122

```
114 Выбор ветви — switch (Type)
116   Ветка ELatticeEdgeType::Top
116     Возвращает ELatticeEdgeType::Bottom
117   Ветка ELatticeEdgeType::Bottom
117     Возвращает ELatticeEdgeType::Top
118   Ветка ELatticeEdgeType::Left
118     Возвращает ELatticeEdgeType::Right
119   Ветка ELatticeEdgeType::Right
119     Возвращает ELatticeEdgeType::Left
120   Ветка default
120     Возвращает ELatticeEdgeType::Top
```

<a id="sym-168412"></a>

## UE::CurveEditorTools::PerCurveDetail::AddPointsToDeformer

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/PerCurveLatticeData.cpp, строка 17 · function

```
void UE::CurveEditorTools::PerCurveDetail::AddPointsToDeformer(TConstArrayView<FKeyHandle> InKeys,const FCurveModel * CurveModel,FPerCurveDeformer2D & LocalDeformer)
```

AST · строки 17–33

```
20 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
22   Объявляет — const FKeyHandle& KeyId = InKeys[Index];
24   Объявляет — FKeyPosition Position;
25   Объявляет — TConstArrayView<FKeyHandle> SingleKeyView(&KeyId, 1);
26   Объявляет — TArrayView<FKeyPosition> SinglePositionView(&Position, 1);
27   Вызывает CurveModel->GetKeyPositions(SingleKeyView, SinglePositionView)
29   Объявляет — const FVector2D AsVector{ Position.InputValue, Position.OutputValue };
30   Объявляет — const FLatticePointMetaData MetaData{ KeyId, Position };
31   Вызывает LocalDeformer.AddPoints_BeforeLatticeMoved(MakeConstArrayView(&MetaData, 1), MakeConstArrayView(&AsVector, 1))
```

<a id="sym-168413"></a>

## UE::CurveEditorTools::BuildPerLatticeData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/PerCurveLatticeData.cpp, строка 36 · function

```
TMap<FCurveModelID,FPerCurveLatticeData> UE::CurveEditorTools::BuildPerLatticeData(const FLatticeBounds & Lattice,const FCurveEditor & InCurveEditor)
```

AST · строки 36–66

```
38 Объявляет — TMap<FCurveModelID, FPerCurveLatticeData> PerCurveData;
39 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& SelectionPair : InCurveEditor.Selection.GetAll())
41   Объявляет — const FCurveModelID& CurveId = SelectionPair.Key;
42   Объявляет — const SCurveEditorView* View = InCurveEditor.FindFirstInteractiveView(CurveId);
43   Объявляет — const FCurveModel* CurveModel = InCurveEditor.FindCurve(CurveId);
44   Если (!View || !CurveModel)
46     Переходит к следующей итерации — continue;
50   Объявляет — const FTransform2d ViewToCurveTransform = View->GetViewToCurveTransform(CurveId);
51   Объявляет — const FVector2D LocalMin = TransformCurveSpaceToAbsolute(ViewToCurveTransform, Lattice.MinValuesCurveSpace);
52   Объявляет — const FVector2D LocalMax = TransformCurveSpaceToAbsolute(ViewToCurveTransform, Lattice.MaxValuesCurveSpace);
54   Объявляет — const FTransform2d ToCurveSpace = TransformRectBetweenSpaces(Lattice.MinValues, Lattice.MaxValues, LocalMin, LocalMax);
57   Если (!IsLatticeTooSmall(LocalMin, LocalMax))
59     Объявляет — FPerCurveLatticeData& CurveData = PerCurveData.Add( CurveId, FPerCurveLatticeData{ FPerCurveDeformer2D(1, 1, LocalMin, LocalMax), ToCurveSpace } );
62     Вызывает PerCurveDetail::AddPointsToDeformer(SelectionPair.Value.AsArray(), CurveModel, CurveData.CurveDeformer)
65 Возвращает PerCurveData
```

<a id="sym-168414"></a>

## UE::CurveEditorTools::BuildPerLatticeData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/PerCurveLatticeData.h, строка 52 · prototype

```
TMap<FCurveModelID,FPerCurveLatticeData> UE::CurveEditorTools::BuildPerLatticeData(const FLatticeBounds & Lattice,const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168413)

Комментарий исходника

```
Builds the per curve data for lattice.
```

<a id="sym-168415"></a>

## UE::CurveEditorTools::operator <<

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 12 · function

```
FArchive & UE::CurveEditorTools::operator <<(FArchive & InArchive,FTransform2d & InTransform)
```

Границы Ctags · строки 12–27

```
14 Объявляет — const TMatrix2x2<double>& Matrix = InTransform.GetMatrix();
15 Объявляет — FVector2D Translation = InTransform.GetTranslation();
16 Объявляет — double M00, M01, M10, M11;
17 Вызывает Matrix.GetMatrix(M00, M01, M10, M11)
19 Операция — InArchive << M00 << M01 << M10 << M11
20 Операция — InArchive << Translation
22 Если (InArchive.IsLoading())
24   Записывает в InTransform значение FTransform2d(TMatrix2x2<double>(M00, M01, M10, M11), Translation)
26 Возвращает InArchive
```

<a id="sym-168416"></a>

## UE::CurveEditorTools::operator <<

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 29 · function

```
FArchive & UE::CurveEditorTools::operator <<(FArchive & InArchive,FPerCurveSnapshot & InSnapshot)
```

Границы Ctags · строки 29–35

```
31 Операция — InArchive << InSnapshot.GlobalToLocalTransform
32 Операция — InArchive << InSnapshot.KeyCoords
33 Операция — InArchive << InSnapshot.MetaData
34 Возвращает InArchive
```

<a id="sym-168417"></a>

## UE::CurveEditorTools::FLatticeSnapshot::CanApplySnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 37 · function

```
bool UE::CurveEditorTools::FLatticeSnapshot::CanApplySnapshot(const FCurveEditor & InCurveEditor) const
```

AST · строки 37–41

```
39 Возвращает InCurveEditor.Selection.GetSerialNumber() == SelectionSerialNumber && ViewMode && InCurveEditor.GetPanel() && InCurveEditor.GetPanel()->GetViewMode() == *ViewMode
```

<a id="sym-168418"></a>

## UE::CurveEditorTools::operator <<

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 43 · function

```
FArchive & UE::CurveEditorTools::operator <<(FArchive & InArchive,FLatticeSnapshot & InSnapshot)
```

Границы Ctags · строки 43–51

```
45 Операция — InArchive << InSnapshot.ViewMode
46 Операция — InArchive << InSnapshot.SelectionSerialNumber
47 Операция — InArchive << InSnapshot.ControlPointToCurveSpace
48 Операция — InArchive << InSnapshot.GlobalControlPoints
49 Операция — InArchive << InSnapshot.PerCurveData
50 Возвращает InArchive
```

<a id="sym-168419"></a>

## UE::CurveEditorTools::ApplySnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 53 · function

```
bool UE::CurveEditorTools::ApplySnapshot(const FLatticeSnapshot & InSnapshot,const FCurveEditor & InCurveEditor,FTransform2d & OutControlPointToCurveSpace,FGlobalLatticeDeformer2D & OutGlobalDeformer,TMap<FCurveModelID,FPerCurveLatticeData> & OutPerCurveData)
```

AST · строки 53–109

```
59 Если (!InSnapshot.CanApplySnapshot(InCurveEditor) // To make implementation easier, we just handle 1 celled lattices for now. If you change that in the future, adjust the below code. || !ensure(OutGlobalDeformer.NumCells() == 1))
63   Возвращает false
67 Записывает в OutControlPointToCurveSpace значение InSnapshot.ControlPointToCurveSpace
68 Цикл — for (int32 PointIndex = 0; PointIndex < InSnapshot.GlobalControlPoints.Num(); ++PointIndex)
70   Объявляет — TConstArrayView<FVector2D> ControlPoint(&InSnapshot.GlobalControlPoints[PointIndex], 1);
71   Вызывает OutGlobalDeformer.SetControlsPointNoRecompute({ PointIndex }, { ControlPoint })
75 Вызывает OutPerCurveData.Empty(InSnapshot.PerCurveData.Num())
76 Перебор — for (const TPair<FCurveModelID, FPerCurveSnapshot>& Pair : InSnapshot.PerCurveData)
78   Объявляет — const FPerCurveSnapshot& Snapshot = Pair.Value;
79   Объявляет — const TArray<FVector2D> ControlPoints = TransformPoints(Snapshot.GlobalToLocalTransform, OutGlobalDeformer.GetControlPoints());
80   Объявляет — constexpr int32 CellIndexZero = 0;
81   Объявляет — const auto[TopLeft, TopRight, BottomRight, BottomLeft] = GetCellIndices(CellIndexZero, 2/*NumPoints*/);
83   Объявляет — const FVector2D Min = FVector2D::Min(FVector2D::Min(ControlPoints[0], ControlPoints[1]), FVector2D::Min(ControlPoints[2], ControlPoints[3]));
84   Объявляет — const FVector2D Max = FVector2D::Max(FVector2D::Max(ControlPoints[0], ControlPoints[1]), FVector2D::Max(ControlPoints[2], ControlPoints[3]));
86   Если (IsLatticeTooSmall(Min, Max))
88     Переходит к следующей итерации — continue;
91   Объявляет — FPerCurveLatticeData Data { .CurveDeformer = FPerCurveDeformer2D(1, 1, Min, Max), .GlobalDeformerToCurveDeformer = Snapshot.GlobalToLocalTransform };
97   Объявляет — FPerCurveDeformer2D& Deformer = Data.CurveDeformer;
98   Вызывает Deformer.SetControlsPointNoRecompute( { TopLeft, TopRight, BottomRight, BottomLeft }, { ControlPoints[TopLeft], ControlPoints[TopRight], ControlPoints[BottomRight], ControlPoints[BottomLeft] } )
102   Вызывает Deformer.SetKeyCoordsInCell(CellIndexZero, Snapshot.KeyCoords)
103   Вызывает Deformer.SetCellMetaData(CellIndexZero, Snapshot.MetaData)
105   Вызывает OutPerCurveData.Add(Pair.Key, MoveTemp(Data))
108 Возвращает true
```

<a id="sym-168420"></a>

## UE::CurveEditorTools::TakeSnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 111 · function

```
FLatticeSnapshot UE::CurveEditorTools::TakeSnapshot(const FCurveEditor & InCurveEditor,const FTransform2d & InControlPointToCurveSpace,const FGlobalLatticeDeformer2D & InGlobalDeformer,const TMap<FCurveModelID,FPerCurveLatticeData> & InPerCurveData)
```

AST · строки 111–137

```
117 Объявляет — FLatticeSnapshot Snapshot { .ViewMode = InCurveEditor.GetPanel() ? InCurveEditor.GetPanel()->GetViewMode() : TOptional<ECurveEditorViewID>(), .SelectionSerialNumber = InCurveEditor.Selection.GetSerialNumber(), .ControlPointToCurveSpace = InControlPointToCurveSpace, .GlobalControlPoints = TArray<FVector2D>(InGlobalDeformer.GetControlPoints()) };
125 Вызывает Algo::Transform(InPerCurveData, Snapshot.PerCurveData, [](const TPair<FCurveModelID, FPerCurveLatticeData>& Pair) { FPerCurveSnapshot CurveSnapshot { .GlobalToLocalTransform = Pair.Value.GlobalDeformerToCurveDeformer, .KeyCoords = TArray<FLatticeKeyCoords>(Pair.Value.CurveDeformer.GetKeyCoordsInCell(0)), .MetaData = TArray<FLatticePointMetaData>(Pair.Value.CurveDeformer.GetCellMetaData(0)) }; return TPair<FCurveModelID, FPerCurveSnapshot>(Pair.Key, MoveTemp(CurveSnapshot)); })
136 Возвращает Snapshot
```

<a id="sym-168421"></a>

## UE::CurveEditorTools::TakeSnapshot::__anon60c805ef0102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.cpp, строка 126 · function

```
UE::CurveEditorTools::TakeSnapshot::__anon60c805ef0102(const TPair<FCurveModelID, FPerCurveLatticeData>& Pair)
```

Лямбда AST · строки 126–134

```
125 Захват лямбды — []
127 Объявляет — FPerCurveSnapshot CurveSnapshot { .GlobalToLocalTransform = Pair.Value.GlobalDeformerToCurveDeformer, .KeyCoords = TArray<FLatticeKeyCoords>(Pair.Value.CurveDeformer.GetKeyCoordsInCell(0)), .MetaData = TArray<FLatticePointMetaData>(Pair.Value.CurveDeformer.GetCellMetaData(0)) };
133 Возвращает TPair<FCurveModelID, FPerCurveSnapshot>(Pair.Key, MoveTemp(CurveSnapshot))
```

<a id="sym-168422"></a>

## UE::CurveEditorTools::FLatticeSnapshot::CanApplySnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.h, строка 41 · prototype

```
bool UE::CurveEditorTools::FLatticeSnapshot::CanApplySnapshot(const FCurveEditor & InCurveEditor) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168417)

Комментарий исходника

```
@return Whether the saved data is compatible with the currentl state of InCurveEditor.
```

<a id="sym-168423"></a>

## UE::CurveEditorTools::ApplySnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.h, строка 50 · prototype

```
bool UE::CurveEditorTools::ApplySnapshot(const FLatticeSnapshot & InSnapshot,const FCurveEditor & InCurveEditor,FTransform2d & OutControlPointToCurveSpace,FGlobalLatticeDeformer2D & OutGlobalDeformer,TMap<FCurveModelID,FPerCurveLatticeData> & OutPerCurveData)
```

[Разбор связанной реализации](symbols-0169.md#sym-168419)

Комментарий исходника

```
Tries to apply the snapshot if possible.
@return Whether the data was applied.
```

<a id="sym-168424"></a>

## UE::CurveEditorTools::TakeSnapshot

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeSnapshot.h, строка 57 · prototype

```
FLatticeSnapshot UE::CurveEditorTools::TakeSnapshot(const FCurveEditor & InCurveEditor,const FTransform2d & InControlPointToCurveSpace,const FGlobalLatticeDeformer2D & InGlobalDeformer,const TMap<FCurveModelID,FPerCurveLatticeData> & InPerCurveData)
```

[Разбор связанной реализации](symbols-0169.md#sym-168420)

Комментарий исходника

```
Takes a snapshot of the lattice tool and the curve editor's data required in the future to validate that the data can be applied.
```

<a id="sym-168425"></a>

## UCurveEditorTools_LatticeUndoObject::Serialize

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeUndoObject.cpp, строка 9 · function

```
void UCurveEditorTools_LatticeUndoObject::Serialize(FArchive & Ar)
```

AST · строки 9–13

```
11 Вызывает Super::Serialize(Ar)
12 Операция — Ar << Snapshot
```

<a id="sym-168426"></a>

## UCurveEditorTools_LatticeUndoObject::PostEditUndo

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeUndoObject.cpp, строка 15 · function

```
void UCurveEditorTools_LatticeUndoObject::PostEditUndo()
```

AST · строки 15–19

```
17 Вызывает UObject::PostEditUndo()
18 Вызывает OnPostEditUndo.Broadcast()
```

<a id="sym-168427"></a>

## UCurveEditorTools_LatticeUndoObject::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeUndoObject.h, строка 17 · prototype

```
UCurveEditorTools_LatticeUndoObject::DECLARE_MULTICAST_DELEGATE(FOnPostEditUndo)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEditUndo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-168428"></a>

## UCurveEditorTools_LatticeUndoObject::Serialize

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeUndoObject.h, строка 25 · prototype

```
void UCurveEditorTools_LatticeUndoObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0169.md#sym-168425)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-168429"></a>

## UCurveEditorTools_LatticeUndoObject::PostEditUndo

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Lattice/Undo/LatticeUndoObject.h, строка 26 · prototype

```
void UCurveEditorTools_LatticeUndoObject::PostEditUndo()
```

[Разбор связанной реализации](symbols-0169.md#sym-168426)

<a id="sym-168430"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::FCurveEditorRetimeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 25 · function

```
UE::CurveEditorTools::FCurveEditorRetimeTool::FCurveEditorRetimeTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

AST · строки 25–29

```
26 Инициализирует — : WeakCurveEditor(InCurveEditor) , RetimeData(nullptr)
28 Пустое тело функции.
```

<a id="sym-168431"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::~FCurveEditorRetimeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 31 · function

```
UE::CurveEditorTools::FCurveEditorRetimeTool::~FCurveEditorRetimeTool()
```

AST · строки 31–38

```
33 Если (RetimeData)
35   Вызывает RetimeData->RemoveFromRoot()
37 Записывает в RetimeData значение nullptr
```

<a id="sym-168432"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 40 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 40–45

```
42 Записывает в bScrubbing значение IsScrubTimeKeyEvent(InKeyEvent)
44 Возвращает FReply::Unhandled()
```

<a id="sym-168433"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 47 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 47–52

```
49 Записывает в bScrubbing значение false
51 Возвращает FReply::Unhandled()
```

<a id="sym-168434"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 54 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–146

```
56 Объявляет — using namespace Retime;
58 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
60 Если (CurveEditor.IsValid() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
62   Объявляет — bool bChangedState = false;
63   Объявляет — const bool bAddToSelection = MouseEvent.IsShiftDown();
64   Объявляет — const bool bRemoveFromSelection = MouseEvent.IsAltDown();
67   Объявляет — bool bHitSelectedAnchor = false;
68   Цикл — for(int32 AnchorIndex = 0; AnchorIndex < RetimeData->RetimingAnchors.Num(); AnchorIndex++)
70     Объявляет — FCurveEditorRetimeAnchor& Anchor = RetimeData->RetimingAnchors[AnchorIndex];
72     Объявляет — FGeometry MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry;
73     Вызывает Anchor.GetHitGeometry(MyGeometry, *CurveEditor, MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry)
75     Записывает в bHitSelectedAnchor значение (MoveOnlyBarGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()) && Anchor.bIsSelected) || (RetimeBarGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()) && Anchor.bIsSelected)
76     Объявляет — bool bHitCloseButton = CloseButtonGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition());
79     Если (bHitCloseButton)
81       Вызывает RetimeData->RetimingAnchors.RemoveAt(AnchorIndex)
82       Возвращает FReply::Handled()
84     Если (bHitSelectedAnchor)
86       Выходит из ближайшего цикла или switch — break;
92   Если (!bHitSelectedAnchor && !bAddToSelection && !bRemoveFromSelection)
94     Перебор — for (FCurveEditorRetimeAnchor& Anchor : RetimeData->RetimingAnchors)
96       Записывает в Anchor.bIsSelected значение false
100   Объявляет — EDragMode DragMode;
101   Перебор — for (FCurveEditorRetimeAnchor& Anchor : RetimeData->RetimingAnchors)
103     Объявляет — FGeometry MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry;
104     Вызывает Anchor.GetHitGeometry(MyGeometry, *CurveEditor, MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry)
105     Объявляет — const FVector2D MouseLocation = MouseEvent.GetScreenSpacePosition();
106     Объявляет — const bool bHitMoveSection = MoveOnlyBarGeometry.IsUnderLocation(MouseLocation);
107     Объявляет — const bool bHitRetimeSection = RetimeBarGeometry.IsUnderLocation(MouseLocation);
108     Если (bHitMoveSection || bHitRetimeSection)
111       Если (bRemoveFromSelection && !bAddToSelection)
113         Записывает в Anchor.bIsSelected значение false
115       Иначе
117         Записывает в Anchor.bIsSelected значение true
120       Записывает в bChangedState значение true
121       Записывает в DragMode значение bHitRetimeSection ? EDragMode::RetimeMode : EDragMode::MoveAnchorMode
123       Выходит из ближайшего цикла или switch — break;
128   Если (bChangedState)
130     Вызывает MouseDownOp.Emplace( FDelayedDrag(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), MouseEvent.GetEffectingButton()), DragMode )
137   Если (!bScrubbing)
140     Возвращает FReply::Handled().PreventThrottling()
145 Возвращает FReply::Unhandled()
```

<a id="sym-168435"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 148 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 148–186

```
151 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
152 Если (!CurveEditor)
154   Возвращает FReply::Unhandled()
157 Перебор — for (FCurveEditorRetimeAnchor& Anchor : RetimeData->RetimingAnchors)
159   Объявляет — FGeometry MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry;
160   Вызывает Anchor.GetHitGeometry(MyGeometry, *CurveEditor, MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry)
162   Записывает в Anchor.bIsHighlighted значение MoveOnlyBarGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()) || RetimeBarGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
163   Записывает в Anchor.bIsCloseBtnHighlighted значение CloseButtonGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
166 Если (MouseDownOp.IsSet())
168   Объявляет — FReply Reply = FReply::Handled();
170   Если (MouseDownOp->DelayedDrag.IsDragging())
173     Вызывает OnDrag(MouseDownOp->DelayedDrag.GetInitialPosition(), MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()))
175   Иначе
175     Если (MouseDownOp->DelayedDrag.AttemptDragStart(MouseEvent))
177       Вызывает OnDragStart()
179       Вызывает Reply.CaptureMouse(OwningWidget)
182   Возвращает Reply
185 Возвращает FReply::Unhandled()
```

<a id="sym-168436"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 188 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 188–206

```
190 Объявляет — FReply Reply = FReply::Handled();
191 Если (MouseDownOp.IsSet())
193   Если (MouseDownOp->DelayedDrag.IsDragging())
195     Вызывает OnDragEnd()
198     Вызывает Reply.ReleaseMouseCapture()
201   Вызывает MouseDownOp.Reset()
202   Возвращает Reply
205 Возвращает FReply::Unhandled()
```

<a id="sym-168437"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 208 · function

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 208–231

```
210 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
212   Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
213   Если (CurveEditor)
215     Объявляет — FVector2D LocalPosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
216     Объявляет — FCurveEditorScreenSpaceH HorizontalTransform = CurveEditor->GetPanelInputSpace();
217     Объявляет — double NewAnchorTime = HorizontalTransform.ScreenToSeconds(LocalPosition.X);
219     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddRetimingAnchorTransaction", "Add Retiming Anchor"));
221     Вызывает RetimeData->Modify()
222     Вызывает RetimeData->RetimingAnchors.Add(FCurveEditorRetimeAnchor(NewAnchorTime))
225     Вызывает SortAnchorsByTime()
226     Возвращает FReply::Handled()
230 Возвращает FReply::Unhandled()
```

<a id="sym-168438"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 233 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление StopDragIfPossible без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–238

```
237 Вызывает StopDragIfPossible()
```

<a id="sym-168439"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 240 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 240–288

```
243 Если (RetimeData->RetimingAnchors.Num() == 0)
246   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, PaintOnLayerId, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.75f) )
256   Объявляет — const FText NoAnchorsText = LOCTEXT("RetimeToolNoAnchors", "Double click to create a Retime Anchor.");
257   Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont");
258   Объявляет — const FLinearColor LabelColor = FLinearColor::White;
261   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
262   Объявляет — const FVector2D TextLabelSize = FontMeasure->Measure(NoAnchorsText, FontInfo);
264   Объявляет — const FPaintGeometry LabelGeometry = AllottedGeometry.ToPaintGeometry( FSlateLayoutTransform( FVector2D((AllottedGeometry.GetLocalSize().X - TextLabelSize.X) / 2.f, AllottedGeometry.GetLocalSize().Y / 2) ) );
270   Вызывает FSlateDrawElement::MakeText( OutDrawElements, PaintOnLayerId, LabelGeometry, NoAnchorsText, FontInfo, ESlateDrawEffect::None, LabelColor )
279   Завершает вызов без значения
283 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < RetimeData->RetimingAnchors.Num(); AnchorIndex++)
285   Объявляет — const FCurveEditorRetimeAnchor* NextAnchor = AnchorIndex < RetimeData->RetimingAnchors.Num() - 1 ? &RetimeData->RetimingAnchors[AnchorIndex + 1] : nullptr;
286   Вызывает DrawAnchor(RetimeData->RetimingAnchors[AnchorIndex], NextAnchor, Args, AllottedGeometry, MyCullingRect, OutDrawElements, PaintOnLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-168440"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::DrawAnchor

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 290 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::DrawAnchor(const FCurveEditorRetimeAnchor & InAnchor,const FCurveEditorRetimeAnchor * OptionalNextAnchor,const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 290–380

```
292 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
293 Если (!CurveEditor)
295   Завершает вызов без значения
298 Объявляет — FGeometry MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry;
299 Вызывает InAnchor.GetPaintGeometry(AllottedGeometry, *CurveEditor, MoveOnlyBarGeometry, RetimeBarGeometry, CloseButtonGeometry)
302 Объявляет — FLinearColor AnchorColor = InAnchor.bIsSelected ? FLinearColor::Green : FLinearColor::Green.CopyWithNewOpacity(0.75f);
306 Если (InAnchor.bIsHighlighted)
308   Записывает в AnchorColor значение FMath::Lerp(AnchorColor, FLinearColor::White, 0.10f)
312 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, PaintOnLayerId + 2, MoveOnlyBarGeometry.ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, AnchorColor )
322 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, PaintOnLayerId + 2, RetimeBarGeometry.ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, AnchorColor )
333 Объявляет — FLinearColor ButtonColor = InAnchor.bIsSelected ? FLinearColor::Green : FLinearColor::Green.CopyWithNewOpacity(0.75f);
334 Если (InAnchor.bIsCloseBtnHighlighted)
336   Записывает в ButtonColor значение FMath::Lerp(ButtonColor, FLinearColor::White, 0.10f)
339 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::Get().GetFontStyle("FontAwesome.11");
340 Вызывает FSlateDrawElement::MakeText( OutDrawElements, PaintOnLayerId + 1, CloseButtonGeometry.ToPaintGeometry(), FEditorFontGlyphs::Times_Circle, FontInfo, ESlateDrawEffect::None, ButtonColor )
354 Если (OptionalNextAnchor)
356   Объявляет — const FLinearColor SelectedGradientColor = FLinearColor::Green.CopyWithNewOpacity(0.25f);
357   Объявляет — const FLinearColor UnselectedGradientColor = FLinearColor::Gray.CopyWithNewOpacity(0.25f);
359   Объявляет — FGeometry NextMoveOnlyBarGeometry, NextRetimeBarGeometry, NextCloseButtonGeometry;
360   Вызывает OptionalNextAnchor->GetPaintGeometry(AllottedGeometry, *CurveEditor, NextMoveOnlyBarGeometry, NextRetimeBarGeometry, NextCloseButtonGeometry)
363   Объявляет — const double GradientWidth = (NextMoveOnlyBarGeometry.GetLocalPositionAtCoordinates(FVector2D(0,0)) - MoveOnlyBarGeometry.GetLocalPositionAtCoordinates(FVector2D(0,0))).X - AnchorMoveOnlyBarWidth;
364   Объявляет — const FVector2D GradientSize = FVector2D(GradientWidth, NextMoveOnlyBarGeometry.GetLocalSize().Y);
365   Объявляет — const FVector2D GradientOffset = FVector2D(MoveOnlyBarGeometry.GetLocalPositionAtCoordinates(FVector2D::ZeroVector) + FVector2D(AnchorMoveOnlyBarWidth, 0));
367   Объявляет — const FGeometry GradientGeometry = AllottedGeometry.MakeChild(GradientSize, FSlateLayoutTransform(GradientOffset));
369   Объявляет — TArray<FSlateGradientStop> GradientStops;
370   Вызывает GradientStops.Add(FSlateGradientStop(FVector2D::ZeroVector, InAnchor.bIsSelected ? SelectedGradientColor : UnselectedGradientColor))
371   Вызывает GradientStops.Add(FSlateGradientStop(GradientSize, OptionalNextAnchor->bIsSelected ? SelectedGradientColor : UnselectedGradientColor))
373   Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, PaintOnLayerId, GradientGeometry.ToPaintGeometry(), GradientStops, EOrientation::Orient_Vertical)
```

<a id="sym-168441"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 382 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolActivated()
```

AST · строки 382–422

```
384 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
385 Если (!CurveEditor.IsValid())
387   Завершает вызов без значения
393 Если (RetimeData == nullptr)
395   Объявляет — double LeftBound, RightBound;
396   Вызывает CurveEditor->GetBounds().GetInputBounds(LeftBound, RightBound)
398   Объявляет — double TotalInputValue = RightBound - LeftBound;
399   Объявляет — double MiddleInputValue = LeftBound + (TotalInputValue / 2.0);
402   Записывает в TotalInputValue значение TotalInputValue * 0.9
403   Записывает в LeftBound значение MiddleInputValue - (TotalInputValue / 2.0)
404   Записывает в RightBound значение MiddleInputValue + (TotalInputValue / 2.0)
406   Записывает в RetimeData значение NewObject<UCurveEditorRetimeToolData>()
407   Вызывает RetimeData->SetFlags(RF_Transactional)
408   Вызывает RetimeData->AddToRoot()
410   Вызывает RetimeData->RetimingAnchors.Add(FCurveEditorRetimeAnchor(LeftBound))
411   Вызывает RetimeData->RetimingAnchors.Add(FCurveEditorRetimeAnchor(RightBound))
414 Вызывает CachedSelectionSet.Reset()
416 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : CurveEditor->GetSelection().GetAll())
418   Вызывает CachedSelectionSet.Add(Pair)
421 Вызывает CurveEditor->GetSelection().Clear()
```

<a id="sym-168442"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 424 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolDeactivated()
```

AST · строки 424–440

```
427 Вызывает StopDragIfPossible()
429 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
430 Если (!CurveEditor.IsValid())
432   Завершает вызов без значения
436 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : CachedSelectionSet)
438   Вызывает CurveEditor->GetSelection().Add(Pair.Key, ECurvePointType::Key, Pair.Value.AsArray())
```

<a id="sym-168443"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 442 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

AST · строки 442–452

```
444 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
445 Если (CurveEditor)
447   Объявляет — FIsActionChecked RetimeToolIsActive = FIsActionChecked::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::IsToolActive, ToolID);
448   Объявляет — FExecuteAction ActivateRetimeTool = FExecuteAction::CreateSP(CurveEditor.ToSharedRef(), &FCurveEditor::MakeToolActive, ToolID);
450   Вызывает CommandBindings->MapAction(FCurveEditorToolCommands::Get().ActivateRetimeTool, ActivateRetimeTool, FCanExecuteAction(), RetimeToolIsActive)
```

<a id="sym-168444"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 454 · function

```
FText UE::CurveEditorTools::FCurveEditorRetimeTool::GetLabel() const
```

AST · строки 454–457

```
456 Возвращает FCurveEditorToolCommands::Get().ActivateRetimeTool->GetLabel()
```

<a id="sym-168445"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 459 · function

```
FText UE::CurveEditorTools::FCurveEditorRetimeTool::GetDescription() const
```

AST · строки 459–462

```
461 Возвращает FCurveEditorToolCommands::Get().ActivateRetimeTool->GetDescription()
```

<a id="sym-168446"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 464 · function

```
FSlateIcon UE::CurveEditorTools::FCurveEditorRetimeTool::GetIcon() const
```

AST · строки 464–467

```
466 Возвращает FCurveEditorToolCommands::Get().ActivateRetimeTool->GetIcon()
```

<a id="sym-168447"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 469 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragStart()
```

AST · строки 469–511

```
472 Объявляет — using namespace Retime;
474 Если (const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
476   Вызывает ActiveTransaction.Emplace(CurveEditor, LOCTEXT("CurveEditorRetimeToolTransaction", "Retime Key(s)"))
478   Вызывает RetimeData->Modify()
483   Объявляет — FPreDragCurveData ResizeData;
484   Перебор — for (FCurveEditorRetimeAnchor& Anchor : RetimeData->RetimingAnchors)
486     Вызывает ResizeData.RetimeAnchorStartTimes.Add(Anchor.ValueInSeconds)
489   Объявляет — TSet<FCurveModelID> SelectedCurves = CurveEditor->GetEditedCurves();
492   Перебор — for (const FCurveModelID& CurveID : SelectedCurves)
494     Объявляет — FCurveModel* CurveModel = CurveEditor->FindCurve(CurveID);
495     Вызывает check(CurveModel)
497     Объявляет — FPreDragChannelData& ChannelData = ResizeData.CurveChannels[ResizeData.CurveChannels.Emplace(CurveID)];
500     Вызывает CurveModel->GetAllKeys(ChannelData.Handles)
503     Вызывает ChannelData.FrameNumbers.SetNumUninitialized(ChannelData.Handles.Num())
504     Вызывает CurveModel->GetKeyPositions(ChannelData.Handles, ChannelData.FrameNumbers)
505     Записывает в ChannelData.LastDraggedFrameNumbers значение ChannelData.FrameNumbers
509   Записывает в MouseDownOp->PreDragCurveData значение ResizeData
```

<a id="sym-168448"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 513 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag(const FVector2D & InStartPosition,const FVector2D & InMousePosition)
```

AST · строки 513–526

```
515 Объявляет — using namespace Retime;
516 Объявляет — const double DragDeltaFromStartPx = InMousePosition.X - InStartPosition.X;
518 Выбор ветви — switch (MouseDownOp->CurrentDragMode)
521   Ветка EDragMode::MoveAnchorMode
521     Вызывает OnDrag_MoveAnchors(DragDeltaFromStartPx)
521     Выходит из ближайшего цикла или switch — break;
523   Ветка EDragMode::RetimeMode
523     Вызывает OnDrag_RetimeKeysAndAnchors(DragDeltaFromStartPx)
523     Выходит из ближайшего цикла или switch — break;
524   Ветка default
524     Вызывает checkNoEntry()
524     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-168449"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 528 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors(const double DragDeltaFromStartPx)
```

AST · строки 528–559

```
530 Вызывает OnDrag_MoveAnchors(DragDeltaFromStartPx)
531 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
533 Если (CurveEditor)
536   Вызывает ParallelFor(MouseDownOp->PreDragCurveData->CurveChannels.Num(),[this, CurveEditor, DragDeltaFromStartPx](const int32 ChannelIndex) { RecomputeLastDraggedFrameNumbersFromDrag(*CurveEditor, ChannelIndex, DragDeltaFromStartPx); })
542   Перебор — for (Retime::FPreDragChannelData& ChannelData : MouseDownOp->PreDragCurveData->CurveChannels)
544     Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(ChannelData.CurveID);
545     Если (!Curve)
547       Переходит к следующей итерации — continue;
551     Объявляет — const TArrayView<const FKeyHandle> Keys = ChannelData.Handles;
552     Объявляет — const TArrayView<const FKeyPosition> Positions = ChannelData.LastDraggedFrameNumbers;
553     Вызывает Curve->SetKeyPositions(Keys, Positions, EPropertyChangeType::Interactive)
558 Вызывает SortAnchorsByTime()
```

<a id="sym-168450"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors::__anonda3a00240102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 537 · function

```
UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors::__anonda3a00240102(const int32 ChannelIndex)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [this, CurveEditor, DragDeltaFromStartPx]
538 Вызывает RecomputeLastDraggedFrameNumbersFromDrag(*CurveEditor, ChannelIndex, DragDeltaFromStartPx)
```

<a id="sym-168451"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::RecomputeLastDraggedFrameNumbersFromDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 561 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::RecomputeLastDraggedFrameNumbersFromDrag(const FCurveEditor & CurveEditor,const int32 ChannelIndex,const double DragDeltaFromStartPx)
```

AST · строки 561–650

```
565 Объявляет — Retime::FPreDragChannelData& ChannelData = MouseDownOp->PreDragCurveData->CurveChannels[ChannelIndex];
566 Объявляет — const SCurveEditorView* View = CurveEditor.FindFirstInteractiveView(ChannelData.CurveID);
567 Если (!View)
569   Завершает вызов без значения
572 Объявляет — FCurveModel* Curve = CurveEditor.FindCurve(ChannelData.CurveID);
573 Если (!ensureAlways(Curve))
575   Завершает вызов без значения
578 Объявляет — const FCurveEditorScreenSpace CurveSpace = View->GetCurveSpace(ChannelData.CurveID);
579 Объявляет — const double DeltaInputValue = DragDeltaFromStartPx / CurveSpace.PixelsPerInput();
582 Цикл — for (int32 KeyIndex = 0; KeyIndex < ChannelData.Handles.Num(); KeyIndex++)
584   Объявляет — const FKeyPosition& Position = ChannelData.FrameNumbers[KeyIndex];
589   Объявляет — int32 LeftAnchorIndex = INDEX_NONE , RightAnchorIndex = INDEX_NONE ;
591   Объявляет — const double OriginalKeyTime = Position.InputValue;
593   Цикл — for (int32 AnchorIndex = 0; AnchorIndex < MouseDownOp->PreDragCurveData->RetimeAnchorStartTimes.Num(); AnchorIndex++)
595     Объявляет — double OriginalAnchorTime = MouseDownOp->PreDragCurveData->RetimeAnchorStartTimes[AnchorIndex];
598     Если (OriginalAnchorTime < OriginalKeyTime)
600       Записывает в LeftAnchorIndex значение AnchorIndex
602     Иначе
602       Если (OriginalAnchorTime > OriginalKeyTime)
605         Выходит из ближайшего цикла или switch — break;
610   Если (LeftAnchorIndex + 1 < RetimeData->RetimingAnchors.Num())
612     Записывает в RightAnchorIndex значение LeftAnchorIndex + 1
614   Иначе
616     Записывает в RightAnchorIndex значение LeftAnchorIndex
621   Если (LeftAnchorIndex == INDEX_NONE )
623     Записывает в LeftAnchorIndex значение 0
624     Записывает в RightAnchorIndex значение 0
630   Объявляет — const double OriginalLeftAnchorTime = MouseDownOp->PreDragCurveData->RetimeAnchorStartTimes[LeftAnchorIndex];
631   Объявляет — const double OriginalRightAnchorTime = MouseDownOp->PreDragCurveData->RetimeAnchorStartTimes[RightAnchorIndex];
632   Объявляет — const double LeftAnchorInfluence = RetimeData->RetimingAnchors[LeftAnchorIndex].bIsSelected ? 1.0 : 0;
633   Объявляет — const double RightAnchorInfluence = RetimeData->RetimingAnchors[RightAnchorIndex].bIsSelected ? 1.0 : 0;
636   Объявляет — const double Fraction = FMath::GetMappedRangeValueClamped(FVector2D(OriginalLeftAnchorTime, OriginalRightAnchorTime), FVector2D(0, 1), OriginalKeyTime);
639   Объявляет — const double InfluenceOnKey = FMath::Lerp(LeftAnchorInfluence, RightAnchorInfluence, Fraction);
641   Объявляет — const double NewKeyValue = OriginalKeyTime + (DeltaInputValue * InfluenceOnKey);
644   Объявляет — FKeyPosition NewPosition = Position;
645   Записывает в NewPosition.InputValue значение View->IsTimeSnapEnabled() ? CurveEditor.GetCurveSnapMetrics(ChannelData.CurveID).SnapInputSeconds(NewKeyValue) : NewKeyValue
648   Записывает в ChannelData.LastDraggedFrameNumbers[KeyIndex] значение NewPosition
```

<a id="sym-168452"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_MoveAnchors

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 652 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_MoveAnchors(const double DragDeltaFromStartPx)
```

AST · строки 652–674

```
654 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
655 Если (!CurveEditor)
657   Завершает вызов без значения
660 Объявляет — const FCurveEditorScreenSpaceH HorizontalTransform = CurveEditor->GetPanelInputSpace();
661 Объявляет — const double InputSpaceDelta = DragDeltaFromStartPx / HorizontalTransform.PixelsPerInput();
664 Цикл — for (int32 AnchorIndex = 0; AnchorIndex < RetimeData->RetimingAnchors.Num(); AnchorIndex++)
666   Объявляет — FCurveEditorRetimeAnchor& Anchor = RetimeData->RetimingAnchors[AnchorIndex];
667   Если (Anchor.bIsSelected)
671     Записывает в Anchor.ValueInSeconds значение MouseDownOp->PreDragCurveData->RetimeAnchorStartTimes[AnchorIndex] + InputSpaceDelta
```

<a id="sym-168453"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 676 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragEnd()
```

AST · строки 676–707

```
678 Объявляет — using namespace Retime;
680 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
681 Если (!CurveEditor)
683   Завершает вызов без значения
686 Перебор — for (FPreDragChannelData& ChannelData : MouseDownOp->PreDragCurveData->CurveChannels)
688   Объявляет — FCurveModel* Curve = CurveEditor->FindCurve(ChannelData.CurveID);
689   Если (!ensureAlways(Curve))
691     Переходит к следующей итерации — continue;
694   Объявляет — const TArrayView<const FKeyHandle> Keys = ChannelData.Handles;
695   Объявляет — const TArrayView<const FKeyPosition> Positions = ChannelData.LastDraggedFrameNumbers;
696   Вызывает Curve->SetKeyPositions(Keys, Positions, EPropertyChangeType::ValueSet)
699 Если (MouseDownOp->CurrentDragMode == EDragMode::MoveAnchorMode)
702   Вызывает SortAnchorsByTime()
705 Вызывает ActiveTransaction.Reset()
706 Вызывает MouseDownOp.Reset()
```

<a id="sym-168454"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 709 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::StopDragIfPossible()
```

AST · строки 709–720

```
711 Если (MouseDownOp.IsSet())
713   Если (MouseDownOp->DelayedDrag.IsDragging())
715     Вызывает OnDragEnd()
718   Вызывает MouseDownOp.Reset()
```

<a id="sym-168455"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::IsScrubTimeKeyEvent

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 722 · function

```
bool UE::CurveEditorTools::FCurveEditorRetimeTool::IsScrubTimeKeyEvent(const FKeyEvent & InKeyEvent) const
```

AST · строки 722–737

```
724 Объявляет — const FCurveEditorCommands& Commands = FCurveEditorCommands::Get();
726 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
728   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
729   Объявляет — const FInputChord& Chord = *Commands.ScrubTime->GetActiveChord(ChordIndex);
730   Объявляет — const bool bIsMovingTimeSlider = Chord.IsValidChord() && InKeyEvent.GetKey() == Chord.Key;
731   Если (bIsMovingTimeSlider)
733     Возвращает true
736 Возвращает false
```

<a id="sym-168456"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::SortAnchorsByTime

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.cpp, строка 739 · function

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::SortAnchorsByTime()
```

Передаёт управление Algo::SortBy с аргументами RetimeData->RetimingAnchors, &FCurveEditorRetimeAnchor::ValueInSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 739–742

```
741 Вызывает Algo::SortBy(RetimeData->RetimingAnchors, &FCurveEditorRetimeAnchor::ValueInSeconds)
```

<a id="sym-168457"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::FCurveEditorRetimeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 35 · prototype

```
UE::CurveEditorTools::FCurveEditorRetimeTool::FCurveEditorRetimeTool(TWeakPtr<FCurveEditor> InCurveEditor)
```

[Разбор связанной реализации](symbols-0169.md#sym-168430)

<a id="sym-168458"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::~FCurveEditorRetimeTool

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 36 · prototype

```
UE::CurveEditorTools::FCurveEditorRetimeTool::~FCurveEditorRetimeTool()
```

[Разбор связанной реализации](symbols-0169.md#sym-168431)

<a id="sym-168459"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnPaint

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 39 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168439)

Комментарий исходника

```
ICurveEditorToolExtension
```

<a id="sym-168460"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 40 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168432)

<a id="sym-168461"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 41 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnKeyUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168433)

<a id="sym-168462"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDown

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 42 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDown(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168434)

<a id="sym-168463"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDoubleClick

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 43 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonDoubleClick(TSharedRef<SWidget> OwningWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168437)

<a id="sym-168464"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonUp

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 44 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseButtonUp(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168436)

<a id="sym-168465"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseMove

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 45 · prototype

```
FReply UE::CurveEditorTools::FCurveEditorRetimeTool::OnMouseMove(TSharedRef<SWidget> OwningWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168435)

<a id="sym-168466"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnFocusLost

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 46 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0169.md#sym-168438)

<a id="sym-168467"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolActivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 47 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolActivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168441)

<a id="sym-168468"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolDeactivated

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 48 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnToolDeactivated()
```

[Разбор связанной реализации](symbols-0169.md#sym-168442)

<a id="sym-168469"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::BindCommands

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 49 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::BindCommands(TSharedRef<FUICommandList> CommandBindings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168443)

<a id="sym-168470"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetLabel

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 50 · prototype

```
FText UE::CurveEditorTools::FCurveEditorRetimeTool::GetLabel() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168444)

<a id="sym-168471"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetDescription

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 51 · prototype

```
FText UE::CurveEditorTools::FCurveEditorRetimeTool::GetDescription() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168445)

<a id="sym-168472"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::GetIcon

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 52 · prototype

```
FSlateIcon UE::CurveEditorTools::FCurveEditorRetimeTool::GetIcon() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168446)

<a id="sym-168473"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::DrawAnchor

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 56 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::DrawAnchor(const FCurveEditorRetimeAnchor & InAnchor,const FCurveEditorRetimeAnchor * OptionalNextAnchor,const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 PaintOnLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168440)

<a id="sym-168474"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragStart

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 57 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragStart()
```

[Разбор связанной реализации](symbols-0169.md#sym-168447)

<a id="sym-168475"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 59 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag(const FVector2D & InStartPosition,const FVector2D & InMousePosition)
```

[Разбор связанной реализации](symbols-0169.md#sym-168448)

Комментарий исходника

```
Execute retiming or anchor movement depending on which part of the anchor the user clicked.
```

<a id="sym-168476"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragEnd

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 60 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDragEnd()
```

[Разбор связанной реализации](symbols-0169.md#sym-168453)

<a id="sym-168477"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::StopDragIfPossible

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 62 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::StopDragIfPossible()
```

[Разбор связанной реализации](symbols-0169.md#sym-168454)

<a id="sym-168478"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 65 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_RetimeKeysAndAnchors(const double DragDeltaFromStartPx)
```

[Разбор связанной реализации](symbols-0169.md#sym-168449)

Комментарий исходника

```
Adjust the positions of keys by moving anchors.
```

<a id="sym-168479"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_MoveAnchors

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 67 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::OnDrag_MoveAnchors(const double DragDeltaFromStartPx)
```

[Разбор связанной реализации](symbols-0169.md#sym-168452)

Комментарий исходника

```
Adjust the position of anchors without adjusting the timing of the keys.
```

<a id="sym-168480"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::SortAnchorsByTime

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 69 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::SortAnchorsByTime()
```

[Разбор связанной реализации](symbols-0169.md#sym-168456)

Комментарий исходника

```
Sort all anchors by input time to ensure they're always sorted from least to greatest as drawing and between segments counts on this behaviour.
```

<a id="sym-168481"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::RecomputeLastDraggedFrameNumbersFromDrag

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 71 · prototype

```
void UE::CurveEditorTools::FCurveEditorRetimeTool::RecomputeLastDraggedFrameNumbersFromDrag(const FCurveEditor & CurveEditor,const int32 ChannelIndex,const double DragDeltaFromStartPx)
```

[Разбор связанной реализации](symbols-0169.md#sym-168451)

Комментарий исходника

```
Calculate positions of keys on the curve after retiming and save them to ChannelData.LastDraggedFrameNumbers for setting the key positions in OnDrag_RetimeKeysAndAnchors.
```

<a id="sym-168482"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::IsScrubTimeKeyEvent

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 74 · prototype

```
bool UE::CurveEditorTools::FCurveEditorRetimeTool::IsScrubTimeKeyEvent(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168455)

Комментарий исходника

```
Returns true if the key event is a scrub time key event
```

<a id="sym-168483"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::FTransaction::__anon55c4d0490102

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 91 · function

```
UE::CurveEditorTools::FCurveEditorRetimeTool::FTransaction::__anon55c4d0490102
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [InCurveEditor]
92 Объявляет — using namespace UE::CurveEditor;
93 Возвращает FCurvesSnapshotBuilder( InCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeysAndRemoveStackedKeys ).TrackAllCurves()
```

<a id="sym-168484"></a>

## UE::CurveEditorTools::FCurveEditorRetimeTool::FTransaction::FTransaction

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/CurveEditorRetimeTool.h, строка 88 · function

```
UE::CurveEditorTools::FCurveEditorRetimeTool::FTransaction::FTransaction(TWeakPtr<FCurveEditor> InCurveEditor,const FText & Description)
```

AST · строки 88–97

```
89 Инициализирует — : Transaction(Description) , KeyChange([InCurveEditor] { using namespace UE::CurveEditor; return FCurvesSnapshotBuilder( InCurveEditor, ECurveChangeFlags::KeyAttributes | ECurveChangeFlags::MoveKeysAndRemoveStackedKeys ).TrackAllCurves(); }())
97 Пустое тело функции.
```

<a id="sym-168485"></a>

## UE::CurveEditorTools::GetRetimeBarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.cpp, строка 8 · function

```
FGeometry UE::CurveEditorTools::GetRetimeBarGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,const double ValueInSeconds,const double ExtraHorizontalPadding)
```

AST · строки 8–25

```
10 Объявляет — using namespace UE::CurveEditorTools;
12 Объявляет — const FCurveEditorScreenSpaceH HorizontalTransform = InCurveEditor.GetPanelInputSpace();
14 Объявляет — const double AnchorPosition = HorizontalTransform.SecondsToScreen(ValueInSeconds);
15 Объявляет — const double BarHeight = InWidgetGeometry.GetLocalSize().Y - (CloseButtonWidth + CloseButtonPadding);
18 Объявляет — FVector2D BarRetimeSize = FVector2D(AnchorRetimeBarWidth + ExtraHorizontalPadding, BarHeight/2);
20 Объявляет — const double HorizontalOffset = (AnchorMoveOnlyBarWidth - ExtraHorizontalPadding - AnchorRetimeBarWidth)/2;
22 Объявляет — const FVector2D BarRetimeOffset = FVector2D(AnchorPosition + HorizontalOffset, BarHeight/4);
24 Возвращает InWidgetGeometry.MakeChild(BarRetimeSize, FSlateLayoutTransform(BarRetimeOffset))
```

<a id="sym-168486"></a>

## UE::CurveEditorTools::GetMoveOnlyBarGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.cpp, строка 28 · function

```
FGeometry UE::CurveEditorTools::GetMoveOnlyBarGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,const double ValueInSeconds,const double ExtraHorizontalPadding)
```

AST · строки 28–43

```
30 Объявляет — using namespace UE::CurveEditorTools;
32 Объявляет — const FCurveEditorScreenSpaceH HorizontalTransform = InCurveEditor.GetPanelInputSpace();
34 Объявляет — const double AnchorPosition = HorizontalTransform.SecondsToScreen(ValueInSeconds);
35 Объявляет — const double BarHeight = InWidgetGeometry.GetLocalSize().Y - (CloseButtonWidth + CloseButtonPadding);
37 Объявляет — FVector2D BarTopSize = FVector2D(AnchorMoveOnlyBarWidth + ExtraHorizontalPadding, BarHeight);
39 Объявляет — const double HorizontalOffset = -ExtraHorizontalPadding/2;
40 Объявляет — const FVector2D BarTopOffset = FVector2D(AnchorPosition + HorizontalOffset, 0);
42 Возвращает InWidgetGeometry.MakeChild(BarTopSize, FSlateLayoutTransform(BarTopOffset))
```

<a id="sym-168487"></a>

## UE::CurveEditorTools::GetCloseButtonGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.cpp, строка 46 · function

```
FGeometry UE::CurveEditorTools::GetCloseButtonGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,double ValueInSeconds)
```

AST · строки 46–59

```
48 Объявляет — using namespace UE::CurveEditorTools;
50 Объявляет — const FCurveEditorScreenSpaceH HorizontalTransform = InCurveEditor.GetPanelInputSpace();
52 Объявляет — const double AnchorPosition = HorizontalTransform.SecondsToScreen(ValueInSeconds);
53 Объявляет — const double BarHeight = InWidgetGeometry.GetLocalSize().Y - (CloseButtonWidth + CloseButtonPadding);
55 Объявляет — const FVector2D ButtonSize = FVector2D(CloseButtonWidth, CloseButtonWidth);
56 Объявляет — const FVector2D ButtonOffset = FVector2D(AnchorPosition, BarHeight + CloseButtonPadding);
58 Возвращает InWidgetGeometry.MakeChild(ButtonSize, FSlateLayoutTransform(ButtonOffset))
```

<a id="sym-168488"></a>

## FCurveEditorRetimeAnchor::GetPaintGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.cpp, строка 62 · function

```
void FCurveEditorRetimeAnchor::GetPaintGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,FGeometry & OutMoveOnlyBarGeometry,FGeometry & OutRetimeBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

AST · строки 62–69

```
64 Объявляет — using namespace UE::CurveEditorTools;
66 Записывает в OutMoveOnlyBarGeometry значение GetMoveOnlyBarGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds, 0.0)
67 Записывает в OutRetimeBarGeometry значение GetRetimeBarGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds, 0.0)
68 Записывает в OutCloseButtonGeometry значение GetCloseButtonGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds)
```

<a id="sym-168489"></a>

## FCurveEditorRetimeAnchor::GetHitGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.cpp, строка 71 · function

```
void FCurveEditorRetimeAnchor::GetHitGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,FGeometry & OutMoveOnlyBarGeometry,FGeometry & OutRetimeBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

AST · строки 71–78

```
73 Объявляет — using namespace UE::CurveEditorTools;
75 Записывает в OutMoveOnlyBarGeometry значение GetMoveOnlyBarGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds, ExtraPadding)
76 Записывает в OutRetimeBarGeometry значение GetRetimeBarGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds, ExtraPadding)
77 Записывает в OutCloseButtonGeometry значение GetCloseButtonGeometry(InWidgetGeometry, InCurveEditor, ValueInSeconds)
```

<a id="sym-168490"></a>

## FCurveEditorRetimeAnchor::FCurveEditorRetimeAnchor

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.h, строка 13 · function

```
FCurveEditorRetimeAnchor::FCurveEditorRetimeAnchor()
```

AST · строки 13–19

```
14 Инициализирует — : ValueInSeconds(0.0) , bIsSelected(false) , bIsHighlighted(false) , bIsCloseBtnHighlighted(false)
18 Пустое тело функции.
```

<a id="sym-168491"></a>

## FCurveEditorRetimeAnchor::FCurveEditorRetimeAnchor

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.h, строка 21 · function

```
FCurveEditorRetimeAnchor::FCurveEditorRetimeAnchor(double InSeconds)
```

AST · строки 21–27

```
22 Инициализирует — : ValueInSeconds(InSeconds) , bIsSelected(false) , bIsHighlighted(false) , bIsCloseBtnHighlighted(false)
26 Пустое тело функции.
```

<a id="sym-168492"></a>

## FCurveEditorRetimeAnchor::GetPaintGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.h, строка 44 · prototype

```
void FCurveEditorRetimeAnchor::GetPaintGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,FGeometry & OutMoveOnlyBarGeometry,FGeometry & OutRetimeBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168488)

Комментарий исходника

```
Calculate the paint geometry for this anchor.
```

<a id="sym-168493"></a>

## FCurveEditorRetimeAnchor::GetHitGeometry

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeAnchor.h, строка 46 · prototype

```
void FCurveEditorRetimeAnchor::GetHitGeometry(const FGeometry & InWidgetGeometry,const FCurveEditor & InCurveEditor,FGeometry & OutMoveOnlyBarGeometry,FGeometry & OutRetimeBarGeometry,FGeometry & OutCloseButtonGeometry) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168489)

Комментарий исходника

```
Calculate the wider hitbox geometry for this anchor.
```

<a id="sym-168494"></a>

## UE::CurveEditorTools::Retime::FPreDragChannelData::FPreDragChannelData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeDragData.h, строка 12 · function

```
UE::CurveEditorTools::Retime::FPreDragChannelData::FPreDragChannelData(FCurveModelID InCurveModel)
```

AST · строки 12–12

```
12 Инициализирует — : CurveID(InCurveModel)
12 Пустое тело функции.
```

<a id="sym-168495"></a>

## UE::CurveEditorTools::Retime::FMouseDownData::FMouseDownData

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/Private/Tools/Retime/RetimeDragData.h, строка 52 · function

```
UE::CurveEditorTools::Retime::FMouseDownData::FMouseDownData(const FDelayedDrag & InDrag,const EDragMode InMode)
```

AST · строки 52–52

```
52 Инициализирует — : DelayedDrag(InDrag), CurrentDragMode(InMode)
52 Пустое тело функции.
```

<a id="sym-168496"></a>

## UDataValidationChangelist::GatherDependencies

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 19 · function

```
void UDataValidationChangelist::GatherDependencies(const FName & InPackageName,TSet<TPair<FName,FName>> & OutDependencies)
```

AST · строки 19–54

```
21 Вызывает OutDependencies.Add({ InPackageName, InPackageName })
23 Объявляет — TArray<FAssetData> Assets;
24 Объявляет — TArray<FName> Dependencies;
25 Вызывает USourceControlHelpers::GetAssetDataFromPackage(InPackageName.ToString(), Assets, &Dependencies)
27 Перебор — for (const FName& PackageDependency : Dependencies)
29   Объявляет — const FString& PackageDependencyStr = PackageDependency.ToString();
32   Если (!FPackageName::IsValidLongPackageName(PackageDependencyStr))
34     Переходит к следующей итерации — continue;
38   Если (FPackageName::IsVersePackage(PackageDependencyStr))
40     Переходит к следующей итерации — continue;
45   Вызывает USourceControlHelpers::GetAssetDataFromPackage(PackageDependencyStr, Assets)
46   Если (Algo::AnyOf(Assets, [](const FAssetData& Asset) { return Asset.HasAnyPackageFlags(PKG_Cooked); }))
48     Переходит к следующей итерации — continue;
52   Вызывает OutDependencies.Add({ InPackageName, PackageDependency })
```

<a id="sym-168497"></a>

## UDataValidationChangelist::GatherDependencies::__anon8f557cd60102

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 46 · function

```
UDataValidationChangelist::GatherDependencies::__anon8f557cd60102(const FAssetData& Asset)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает Asset.HasAnyPackageFlags(PKG_Cooked)
```

<a id="sym-168498"></a>

## UDataValidationChangelist::GetPrettyPackageName

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 56 · function

```
FString UDataValidationChangelist::GetPrettyPackageName(const FName & InPackageName)
```

AST · строки 56–93

```
58 Объявляет — TArray<FAssetData> Assets;
59 Вызывает USourceControlHelpers::GetAssetDataFromPackage(InPackageName.ToString(), Assets)
61 Если (Assets.Num() > 0)
63   Объявляет — FString AssetPath = Assets[0].GetObjectPathString();
65   Объявляет — int32 LastDot = -1;
66   Если (AssetPath.FindLastChar('.', LastDot))
68     Вызывает AssetPath.LeftInline(LastDot)
71   Объявляет — FString AssetName;
73   Объявляет — static FName NAME_ActorLabel(TEXT("ActorLabel"));
74   Если (Assets[0].FindTag(NAME_ActorLabel))
76     Вызывает Assets[0].GetTagValue(NAME_ActorLabel, AssetName)
78   Иначе
78     Если (Assets[0].FindTag(FPrimaryAssetId::PrimaryAssetDisplayNameTag))
80       Вызывает Assets[0].GetTagValue(FPrimaryAssetId::PrimaryAssetDisplayNameTag, AssetName)
82     Иначе
84       Записывает в AssetName значение Assets[0].AssetName.ToString()
87   Возвращает AssetPath + "." + AssetName
89 Иначе
91   Возвращает InPackageName.ToString()
```

<a id="sym-168499"></a>

## UDataValidationChangelist::IsDataValid

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 95 · function

```
EDataValidationResult UDataValidationChangelist::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 95–200

```
99 Если (GIsBuildMachine)
101   Возвращает EDataValidationResult::Valid
104 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
107 Объявляет — TArray<FName> FilesInChangelist;
108 Объявляет — TSet<TPair<FName, FName>> ExternalDependenciesSet;
110 Перебор — for (FName PackageName : ModifiedPackageNames)
112   Вызывает FilesInChangelist.Add(PackageName)
113   Вызывает GatherDependencies(PackageName, ExternalDependenciesSet)
118 Объявляет — TArray<TPair<FName, FName>> ExternalDependencies = ExternalDependenciesSet.Array();
120 Вызывает ExternalDependencies.RemoveAll([&FilesInChangelist](TPair<FName, FName>& FilePair) -> bool { return Algo::AnyOf(FilesInChangelist, [&FilePair](const auto& FileInChangelist) { return FilePair.Value == FileInChangelist; }); })
126 Объявляет — bool bHasChangelistErrors = false;
128 Объявляет — TArray<FString> ExternalDependenciesFilenames;
130 Вызывает Algo::Transform(ExternalDependencies, ExternalDependenciesFilenames, [](const TPair<FName, FName>& InFilenamePair) -> FString { return USourceControlHelpers::PackageFilename(InFilenamePair.Value.ToString()); })
136 Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FUpdateStatus>(), ExternalDependenciesFilenames)
138 Вызывает check(ExternalDependenciesFilenames.Num() == ExternalDependencies.Num())
140 Объявляет — bool bIgnoreOutOfDateDependencies = false;
141 Вызывает GConfig->GetBool(TEXT("DataValidationChangelistSettings"), TEXT("bIgnoreOutOfDateDependencies"), bIgnoreOutOfDateDependencies, GEditorIni)
143 Цикл — for (int32 i = 0; i < ExternalDependenciesFilenames.Num(); ++i)
145   Объявляет — const FString& ExternalPackageFilename = ExternalDependenciesFilenames[i];
146   Объявляет — const TPair<FName, FName>& ExternalDependencyPair = ExternalDependencies[i];
148   Объявляет — FSourceControlStatePtr ExternalDependencyFileState = SourceControlProvider.GetState(ExternalPackageFilename, EStateCacheUsage::Use);
151   Если (!ExternalDependencyFileState)
153     Переходит к следующей итерации — continue;
156   Объявляет — auto GetReferencerText = [&ExternalDependencyPair]() { return FText::FromString(GetPrettyPackageName(ExternalDependencyPair.Key)); };
157   Объявляет — auto GetReferenceText = [&ExternalDependencyPair]() { return FText::FromString(GetPrettyPackageName(ExternalDependencyPair.Value)); };
158   Объявляет — auto GetExternalPackageFilenameText = [&ExternalPackageFilename]() { return FText::FromString(ExternalPackageFilename); };
161   Если (ExternalDependencyFileState->IsCheckedOut() || ExternalDependencyFileState->IsAdded())
163     Записывает в bHasChangelistErrors значение true
164     Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.Error", "{0} is missing from this changelist (referenced from {1})."), GetReferenceText(), GetReferencerText());
165     Вызывает Context.AddError(CurrentError)
168   Иначе
168     Если (!ExternalDependencyFileState->IsCurrent())
170       Если (!bIgnoreOutOfDateDependencies)
172         Объявляет — FText CurrentWarning = FText::Format(LOCTEXT("DataValidation.Changelist.NotLatest", "{0} is referenced but is not at the latest revision '{1}' (referenced from {2})"), GetReferenceText(), GetExternalPackageFilenameText(), GetReferencerText());
173         Вызывает Context.AddWarning(CurrentWarning)
177     Иначе
177       Если (ExternalDependencyFileState->CanAdd())
179         Если (!FPaths::FileExists(ExternalDependencyFileState->GetFilename()))
181           Записывает в bHasChangelistErrors значение true
182           Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.NotInWorkspace", "{0} is referenced and cannot be found in workspace '{1}' (referenced from {2})"), GetReferenceText(), GetExternalPackageFilenameText(), GetReferencerText());
183           Вызывает Context.AddError(CurrentError)
185         Иначе
187           Записывает в bHasChangelistErrors значение true
188           Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.NotInDepot", "{0} is referenced and must also be added to revision control '{1}' (referenced from {2})"), GetReferenceText(), GetExternalPackageFilenameText(), GetReferencerText());
189           Вызывает Context.AddError(CurrentError)
194 Если (bHasChangelistErrors)
196   Вызывает FUncontrolledChangelistsModule::Get().OnReconcileAssets()
199 Возвращает bHasChangelistErrors ? EDataValidationResult::Invalid : EDataValidationResult::Valid
```

<a id="sym-168500"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60202

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 120 · function

```
bool UDataValidationChangelist::IsDataValid::__anon8f557cd60202(TPair<FName, FName>& FilePair)
```

Лямбда AST · строки 120–124

```
120 Захват лямбды — [&FilesInChangelist]
121 Возвращает Algo::AnyOf(FilesInChangelist, [&FilePair](const auto& FileInChangelist) { return FilePair.Value == FileInChangelist; })
```

<a id="sym-168501"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60202::__anon8f557cd60302

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 121 · function

```
UDataValidationChangelist::IsDataValid::__anon8f557cd60202::__anon8f557cd60302(const auto& FileInChangelist)
```

Лямбда AST · строки 121–123

```
121 Захват лямбды — [&FilePair]
122 Возвращает FilePair.Value == FileInChangelist
```

<a id="sym-168502"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60402

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 131 · function

```
FString UDataValidationChangelist::IsDataValid::__anon8f557cd60402(const TPair<FName, FName>& InFilenamePair)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — []
132 Возвращает USourceControlHelpers::PackageFilename(InFilenamePair.Value.ToString())
```

<a id="sym-168503"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60502

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 156 · function

```
UDataValidationChangelist::IsDataValid::__anon8f557cd60502()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [&ExternalDependencyPair]
156 Возвращает FText::FromString(GetPrettyPackageName(ExternalDependencyPair.Key))
```

<a id="sym-168504"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60602

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 157 · function

```
UDataValidationChangelist::IsDataValid::__anon8f557cd60602()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&ExternalDependencyPair]
157 Возвращает FText::FromString(GetPrettyPackageName(ExternalDependencyPair.Value))
```

<a id="sym-168505"></a>

## UDataValidationChangelist::IsDataValid::__anon8f557cd60702

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 158 · function

```
UDataValidationChangelist::IsDataValid::__anon8f557cd60702()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [&ExternalPackageFilename]
158 Возвращает FText::FromString(ExternalPackageFilename)
```

<a id="sym-168506"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 202 · function

```
void UDataValidationChangelist::Initialize(FSourceControlChangelistPtr InChangelist)
```

AST · строки 202–214

```
204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UDataValidationChangelist::Initialize")
205 Если (InChangelist.IsValid())
207   Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
208   Объявляет — FSourceControlChangelistStatePtr ChangelistStatePtr = Provider.GetState(InChangelist.ToSharedRef(), EStateCacheUsage::Use);
209   Если (ChangelistStatePtr.IsValid())
211     Вызывает Initialize(ChangelistStatePtr.ToSharedRef())
```

<a id="sym-168507"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 216 · function

```
void UDataValidationChangelist::Initialize(FSourceControlChangelistStateRef InChangelist)
```

AST · строки 216–221

```
218 Записывает в Changelist значение InChangelist->GetChangelist()
219 Записывает в Description значение InChangelist->GetDescriptionText()
220 Вызывает Initialize(InChangelist->GetFilesStates())
```

<a id="sym-168508"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationChangelist.cpp, строка 223 · function

```
void UDataValidationChangelist::Initialize(TConstArrayView<FSourceControlStateRef> FileStates)
```

AST · строки 223–256

```
225 Перебор — for (const FSourceControlStateRef& FileState : FileStates)
227   Объявляет — FString Filename = FileState->GetFilename();
228   Если (FPackageName::IsPackageFilename(Filename))
230     Объявляет — FString PackageName;
231     Объявляет — FString FailureReason;
232     Если (FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageName, &FailureReason))
234       Если (FileState->IsDeleted())
236         Вызывает DeletedPackageNames.Add(FName(PackageName))
238       Иначе
240         Вызывает ModifiedPackageNames.Add(FName(PackageName))
243     Переходит к следующей итерации — continue;
247   Если (FileState->IsDeleted())
249     Вызывает DeletedFiles.Add(MoveTemp(Filename))
251   Иначе
253     Вызывает ModifiedFiles.Add(MoveTemp(Filename))
```

<a id="sym-168509"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataValidation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-168510"></a>

## UDataValidationCommandlet::Main

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 25 · function

```
int32 UDataValidationCommandlet::Main(const FString & FullCommandLine)
```

AST · строки 25–43

```
28 Вызывает check(GEditor)
30 Вызывает UE_LOGF(LogDataValidation, Log, "--------------------------------------------------------------------------------------------")
31 Вызывает UE_LOGF(LogDataValidation, Log, "Running %ls Commandlet", *GetClass()->GetName())
34 Если (!ValidateDataImpl(FullCommandLine))
36   Вызывает UE_LOGF(LogDataValidation, Warning, "Errors occurred while validating data")
37   Возвращает 2
40 Вызывает UE_LOGF(LogDataValidation, Log, "Successfully finished running %ls Commandlet", *GetClass()->GetName())
41 Вызывает UE_LOGF(LogDataValidation, Log, "--------------------------------------------------------------------------------------------")
42 Возвращает 0
```

<a id="sym-168511"></a>

## UDataValidationCommandlet::ValidateData

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 46 · function

```
bool UDataValidationCommandlet::ValidateData(const FString & FullCommandLine)
```

AST · строки 46–83

```
48 Объявляет — const UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>();
49 Вызывает check(EditorValidationSubsystem)
53 Объявляет — UClass* CommandletClass = UDataValidationCommandlet::StaticClass();
54 Если (!EditorValidationSubsystem->GetDataValidationCommandletClassName().IsEmpty())
56   Объявляет — UClass* ConfiguredClass = FindObject<UClass>(nullptr, *EditorValidationSubsystem->GetDataValidationCommandletClassName());
57   Если (ConfiguredClass == nullptr)
59     Вызывает UE_LOGF(LogDataValidation, Error, "Unable to load Data Validation Commandlet Class: %ls", *EditorValidationSubsystem->GetDataValidationCommandletClassName())
60     Возвращает false
62   Иначе
62     Если (!ConfiguredClass->IsChildOf(UDataValidationCommandlet::StaticClass()))
64       Вызывает UE_LOGF(LogDataValidation, Error, "Data Validation Commandlet Class Name is not a UDataValidationCommandlet class: %ls", *EditorValidationSubsystem->GetDataValidationCommandletClassName())
65       Возвращает false
67     Иначе
69       Записывает в CommandletClass значение ConfiguredClass
73 Объявляет — TStrongObjectPtr<UDataValidationCommandlet> Commandlet{ NewObject<UDataValidationCommandlet>(GetTransientPackage(), CommandletClass) };
74 Если (Commandlet)
76   Возвращает Commandlet->ValidateDataImpl(FullCommandLine)
78 Иначе
80   Вызывает UE_LOGF(LogDataValidation, Error, "Data Validation Commandlet can be instanciated. The UClass might be abstract. Commandlet Class Name: %ls", *EditorValidationSubsystem->GetDataValidationCommandletClassName())
81   Возвращает false
```

<a id="sym-168512"></a>

## UDataValidationCommandlet::ValidateDataImpl

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 85 · function

```
bool UDataValidationCommandlet::ValidateDataImpl(const FString & FullCommandLine)
```

AST · строки 85–114

```
87 Вызывает ProcessCommandLine(FullCommandLine)
89 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName);
90 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
91 Вызывает WaitForAssetRegistry()
93 Объявляет — TArray<FAssetData> AssetDataList;
94 Если (!GetAssetsToValidate(AssetRegistry, AssetDataList))
96   Возвращает false
99 Вызывает FilterAssetsToValidate(AssetDataList)
101 Если (!GEditor->IsInitialized() && ShouldLoadDefaultEditorModules(AssetDataList))
104   Вызывает GEditor->LoadDefaultEditorModules()
107 Объявляет — FValidateAssetsSettings Settings;
108 Вызывает SetupValidationSettings(Settings)
110 Объявляет — FValidateAssetsResults Results;
111 Вызывает ValidateAssets(AssetDataList, Settings, Results)
113 Возвращает ProcessValidationResults(Results)
```

<a id="sym-168513"></a>

## UDataValidationCommandlet::ShouldLoadDefaultEditorModules

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 116 · function

```
bool UDataValidationCommandlet::ShouldLoadDefaultEditorModules(const TArray<FAssetData> & AssetDataList)
```

AST · строки 116–134

```
120 Объявляет — const FTopLevelAssetPath EditorUtilityClassPath = UEditorUtilityBlueprint::StaticClass()->GetClassPathName();
121 Объявляет — const FString EditorValidatorBaseClassExportPath = FObjectPropertyBase::GetExportPath(UEditorValidatorBase::StaticClass());
122 Возвращает AssetDataList.ContainsByPredicate([EditorUtilityClassPath, &EditorValidatorBaseClassExportPath](const FAssetData& AssetData) { if (AssetData.AssetClassPath == EditorUtilityClassPath) { if (AssetData.TagsAndValues.ContainsKeyValue(FBlueprintTags::NativeParentClassPath, EditorValidatorBaseClassExportPath)) { return true; } } return false; })
```

<a id="sym-168514"></a>

## UDataValidationCommandlet::ShouldLoadDefaultEditorModules::__anone552d3580102

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 123 · function

```
UDataValidationCommandlet::ShouldLoadDefaultEditorModules::__anone552d3580102(const FAssetData& AssetData)
```

Лямбда AST · строки 123–133

```
122 Захват лямбды — [EditorUtilityClassPath, &EditorValidatorBaseClassExportPath]
124 Если (AssetData.AssetClassPath == EditorUtilityClassPath)
126   Если (AssetData.TagsAndValues.ContainsKeyValue(FBlueprintTags::NativeParentClassPath, EditorValidatorBaseClassExportPath))
128     Возвращает true
132 Возвращает false
```

<a id="sym-168515"></a>

## UDataValidationCommandlet::ProcessCommandLine

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 136 · function

```
void UDataValidationCommandlet::ProcessCommandLine(const FString & FullCommandLine)
```

AST · строки 136–144

```
138 Объявляет — TArray<FString> Tokens;
139 Объявляет — TArray<FString> Switches;
140 Объявляет — TMap<FString, FString> Params;
141 Вызывает ParseCommandLine(*FullCommandLine, Tokens, Switches, Params)
143 Вызывает ProcessCommandLine(Tokens, Switches, Params)
```

<a id="sym-168516"></a>

## UDataValidationCommandlet::ProcessCommandLine

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 146 · function

```
void UDataValidationCommandlet::ProcessCommandLine(const TArray<FString> & Tokens,const TArray<FString> & Switches,const TMap<FString,FString> & Params)
```

AST · строки 146–151

```
148 Записывает в AssetTypeFilterString значение Params.FindRef(TEXT("AssetType"))
149 Записывает в bIncludeOnlyOnDiskAssets значение Switches.Contains(TEXT("IncludeOnlyOnDiskAssets"))
150 Записывает в bWithoutEngine значение !Switches.Contains(TEXT("includeengine"))
```

<a id="sym-168517"></a>

## UDataValidationCommandlet::GetAssetsToValidate

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 153 · function

```
bool UDataValidationCommandlet::GetAssetsToValidate(IAssetRegistry & AssetRegistry,TArray<FAssetData> & OutAssetDataList)
```

AST · строки 153–183

```
155 Если (!AssetTypeFilterString.IsEmpty())
157   Если (FPackageName::IsShortPackageName(AssetTypeFilterString))
159     Объявляет — UClass* Class = FindFirstObject<UClass>(*AssetTypeFilterString, EFindFirstObjectOptions::EnsureIfAmbiguous);
160     Если (Class)
162       Записывает в AssetTypeFilterString значение Class->GetPathName()
164     Иначе
166       Вызывает UE_LOGF(LogDataValidation, Error, "Unable to resolve class path name given short name: \"%ls\"", *AssetTypeFilterString)
167       Возвращает false
171   Объявляет — FARFilter Filter;
172   Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(AssetTypeFilterString))
173   Записывает в Filter.bRecursiveClasses значение true
174   Записывает в Filter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
175   Вызывает AssetRegistry.GetAssets(Filter, OutAssetDataList)
177 Иначе
179   Вызывает AssetRegistry.GetAllAssets(OutAssetDataList, bIncludeOnlyOnDiskAssets)
182 Возвращает true
```

<a id="sym-168518"></a>

## UDataValidationCommandlet::FilterAssetsToValidate

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 185 · function

```
void UDataValidationCommandlet::FilterAssetsToValidate(TArray<FAssetData> & AssetDataList)
```

AST · строки 185–208

```
187 Если (bWithoutEngine)
189   Объявляет — FString EngineDir = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
190   Вызывает AssetDataList.RemoveAll([&EngineDir](const FAssetData& AssetData) { // Remove /Engine and any plugins from /Engine, but keep /Game and any plugins under /Game. FString FileName; FString PackageName; AssetData.PackageName.ToString(PackageName); if (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, FileName)) { // We don't recognize this packagepath, so keep it return false; } // ConvertLongPackageNameToFilename can return ../../Plugins for some plugins instead of // ../../../Engine/Plugins. We should fix that in FPackageName to always return the normalized // filename. For now, workaround it by converting to absolute paths. FileName = FPaths::ConvertRelativePathToFull(MoveTemp(FileName)); return FPathViews::IsParentPathOf(EngineDir, FileName); })
```

<a id="sym-168519"></a>

## UDataValidationCommandlet::FilterAssetsToValidate::__anone552d3580202

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 191 · function

```
UDataValidationCommandlet::FilterAssetsToValidate::__anone552d3580202(const FAssetData& AssetData)
```

Лямбда AST · строки 191–206

```
190 Захват лямбды — [&EngineDir]
193 Объявляет — FString FileName;
194 Объявляет — FString PackageName;
195 Вызывает AssetData.PackageName.ToString(PackageName)
196 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, FileName))
199   Возвращает false
204 Записывает в FileName значение FPaths::ConvertRelativePathToFull(MoveTemp(FileName))
205 Возвращает FPathViews::IsParentPathOf(EngineDir, FileName)
```

<a id="sym-168520"></a>

## UDataValidationCommandlet::SetupValidationSettings

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 210 · function

```
void UDataValidationCommandlet::SetupValidationSettings(FValidateAssetsSettings & Settings)
```

AST · строки 210–215

```
212 Записывает в Settings.bSkipExcludedDirectories значение true
213 Записывает в Settings.bShowIfNoFailures значение true
214 Записывает в Settings.ValidationUsecase значение EDataValidationUsecase::Commandlet
```

<a id="sym-168521"></a>

## UDataValidationCommandlet::ValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 217 · function

```
void UDataValidationCommandlet::ValidateAssets(const TArray<FAssetData> & AssetDataList,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults)
```

AST · строки 217–225

```
222 Объявляет — UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>();
223 Вызывает check(EditorValidationSubsystem)
224 Вызывает EditorValidationSubsystem->ValidateAssetsWithSettings(AssetDataList, InSettings, OutResults)
```

<a id="sym-168522"></a>

## UDataValidationCommandlet::ProcessValidationResults

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 227 · function

```
bool UDataValidationCommandlet::ProcessValidationResults(FValidateAssetsResults & Results)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 227–231

```
230 Возвращает true
```

<a id="sym-168523"></a>

## UDataValidationCommandlet::WaitForAssetRegistry

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationCommandlet.cpp, строка 233 · function

```
void UDataValidationCommandlet::WaitForAssetRegistry()
```

AST · строки 233–237

```
235 Объявляет — constexpr bool bSynchronousSearch = true;
236 Вызывает IAssetRegistry::GetChecked().SearchAllAssets(bSynchronousSearch)
```

<a id="sym-168524"></a>

## UE::DataValidation::FSingleUseFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 16 · function

```
EFixApplicability UE::DataValidation::FSingleUseFixer::GetApplicability(int32 FixIndex) const
```

AST · строки 16–26

```
18 Если (UsedFixes.Contains(FixIndex))
20   Возвращает EFixApplicability::Applied
22 Иначе
24   Возвращает Inner->GetApplicability(FixIndex)
```

<a id="sym-168525"></a>

## UE::DataValidation::FSingleUseFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 28 · function

```
FFixResult UE::DataValidation::FSingleUseFixer::ApplyFix(int32 FixIndex)
```

AST · строки 28–33

```
30 Объявляет — FFixResult Result = Inner->ApplyFix(FixIndex);
31 Вызывает UsedFixes.Add(FixIndex)
32 Возвращает Result
```

<a id="sym-168526"></a>

## UE::DataValidation::FSingleUseFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 35 · function

```
TSharedRef<FSingleUseFixer> UE::DataValidation::FSingleUseFixer::Create(TSharedRef<IFixer> Inner)
```

AST · строки 35–40

```
37 Объявляет — TSharedRef<FSingleUseFixer> Fixer = MakeShared<FSingleUseFixer>();
38 Записывает в Fixer->Inner значение MoveTemp(Inner)
39 Возвращает Fixer
```

<a id="sym-168527"></a>

## UE::DataValidation::FObjectSetDependentFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 42 · function

```
EFixApplicability UE::DataValidation::FObjectSetDependentFixer::GetApplicability(int32 FixIndex) const
```

AST · строки 42–52

```
44 Если (Algo::AnyOf(Dependencies, [](const TWeakObjectPtr<>& Ptr) { return Ptr.IsStale(); }))
46   Возвращает EFixApplicability::DidNotApply
48 Иначе
50   Возвращает Inner->GetApplicability(FixIndex)
```

<a id="sym-168528"></a>

## UE::DataValidation::FObjectSetDependentFixer::GetApplicability::__anon1b96c3450102

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 44 · function

```
UE::DataValidation::FObjectSetDependentFixer::GetApplicability::__anon1b96c3450102(const TWeakObjectPtr<>& Ptr)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает Ptr.IsStale()
```

<a id="sym-168529"></a>

## UE::DataValidation::FObjectSetDependentFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 54 · function

```
FFixResult UE::DataValidation::FObjectSetDependentFixer::ApplyFix(int32 FixIndex)
```

Возвращает результат Inner->ApplyFix с аргументами FixIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Inner->ApplyFix(FixIndex)
```

<a id="sym-168530"></a>

## UE::DataValidation::FObjectSetDependentFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 59 · function

```
TSharedRef<FObjectSetDependentFixer> UE::DataValidation::FObjectSetDependentFixer::Create(TSharedRef<IFixer> Inner,TArray<TWeakObjectPtr<>> Dependencies)
```

AST · строки 59–65

```
61 Объявляет — TSharedRef<FObjectSetDependentFixer> Fixer = MakeShared<FObjectSetDependentFixer>();
62 Записывает в Fixer->Inner значение MoveTemp(Inner)
63 Записывает в Fixer->Dependencies значение MoveTemp(Dependencies)
64 Возвращает Fixer
```

<a id="sym-168531"></a>

## UE::DataValidation::FAutoSavingFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 67 · function

```
EFixApplicability UE::DataValidation::FAutoSavingFixer::GetApplicability(int32 FixIndex) const
```

Возвращает результат Inner->GetApplicability с аргументами FixIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Inner->GetApplicability(FixIndex)
```

<a id="sym-168532"></a>

## UE::DataValidation::CollectDirtyPackagesDuring

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 73 · function

```
decltype(Lambda ()) UE::DataValidation::CollectDirtyPackagesDuring(TSet<UPackage * > & OutPackagesMarkedDirty,F && Lambda)
```

AST · строки 73–91

```
75 Объявляет — FDelegateHandle PackageModificationListenerHandle = UPackage::PackageMarkedDirtyEvent.AddLambda( // Lambda capture safety: This lambda is removed from the delegate before PackagesMarkedDirty goes out of scope. [&OutPackagesMarkedDirty](UPackage* Package, bool bWasDirty) { if (Package) { OutPackagesMarkedDirty.Add(Package); } } );
86 Объявляет — auto Result = Lambda();
88 Вызывает UPackage::PackageMarkedDirtyEvent.Remove(PackageModificationListenerHandle)
90 Возвращает Result
```

<a id="sym-168533"></a>

## UE::DataValidation::CollectDirtyPackagesDuring::__anon1b96c3450202

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 78 · function

```
UE::DataValidation::CollectDirtyPackagesDuring::__anon1b96c3450202(UPackage* Package, bool bWasDirty)
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [&OutPackagesMarkedDirty]
79 Если (Package)
81   Вызывает OutPackagesMarkedDirty.Add(Package)
```

<a id="sym-168534"></a>

## UE::DataValidation::FAutoSavingFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 93 · function

```
FFixResult UE::DataValidation::FAutoSavingFixer::ApplyFix(int32 FixIndex)
```

AST · строки 93–114

```
95 Объявляет — TSet<UPackage*> PackagesMarkedDirty;
96 Объявляет — FFixResult FixResult = CollectDirtyPackagesDuring(PackagesMarkedDirty, [this, FixIndex] { return Inner->ApplyFix(FixIndex); });
99 Если (FixResult.bIsSuccess && !PackagesMarkedDirty.IsEmpty())
101   Объявляет — TArray<UPackage*> PackagesToSave = PackagesMarkedDirty.Array();
102   Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams Params;
103   Записывает в Params.Title значение LOCTEXT("SaveFixedAssets", "Save assets after applying fix")
104   Записывает в Params.Message значение LOCTEXT( "SaveFixedAssetsDescription", "Applying the fix modified the following assets, which now need to be saved." )
109   Объявляет — [[maybe_unused]] FEditorFileUtils::EPromptReturnCode PromptReturnCode = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, Params);
113 Возвращает FixResult
```

<a id="sym-168535"></a>

## UE::DataValidation::FAutoSavingFixer::ApplyFix::__anon1b96c3450302

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 97 · function

```
UE::DataValidation::FAutoSavingFixer::ApplyFix::__anon1b96c3450302
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this, FixIndex]
97 Возвращает Inner->ApplyFix(FixIndex)
```

<a id="sym-168536"></a>

## UE::DataValidation::FAutoSavingFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 116 · function

```
TSharedRef<FAutoSavingFixer> UE::DataValidation::FAutoSavingFixer::Create(TSharedRef<IFixer> Inner)
```

AST · строки 116–121

```
118 Объявляет — TSharedRef<FAutoSavingFixer> Fixer = MakeShared<FAutoSavingFixer>();
119 Записывает в Fixer->Inner значение MoveTemp(Inner)
120 Возвращает Fixer
```

<a id="sym-168537"></a>

## UE::DataValidation::FValidatingFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 123 · function

```
EFixApplicability UE::DataValidation::FValidatingFixer::GetApplicability(int32 FixIndex) const
```

Возвращает результат Inner->GetApplicability с аргументами FixIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает Inner->GetApplicability(FixIndex)
```

<a id="sym-168538"></a>

## UE::DataValidation::FValidatingFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 128 · function

```
FFixResult UE::DataValidation::FValidatingFixer::ApplyFix(int32 FixIndex)
```

AST · строки 128–153

```
130 Объявляет — TSet<UPackage*> PackagesMarkedDirty;
131 Объявляет — FFixResult FixResult = CollectDirtyPackagesDuring(PackagesMarkedDirty, [this, FixIndex] { return Inner->ApplyFix(FixIndex); });
134 Если (FixResult.bIsSuccess && !PackagesMarkedDirty.IsEmpty())
136   Если (GEditor != nullptr)
138     Объявляет — UEditorValidatorSubsystem* ValidatorSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>();
139     Объявляет — TArray<FAssetData> AssetsToValidate;
140     Вызывает AssetsToValidate.Reserve(PackagesMarkedDirty.Num())
141     Перебор — for (const UPackage* Package : PackagesMarkedDirty)
143       Вызывает AssetsToValidate.Add(FAssetData(Package))
145     Объявляет — FValidateAssetsSettings ValidationSettings;
146     Записывает в ValidationSettings.ValidationUsecase значение EDataValidationUsecase::Save
147     Объявляет — FValidateAssetsResults ValidationResults;
148     Вызывает ValidatorSubsystem->ValidateAssetsWithSettings(AssetsToValidate, ValidationSettings, ValidationResults)
152 Возвращает FixResult
```

<a id="sym-168539"></a>

## UE::DataValidation::FValidatingFixer::ApplyFix::__anon1b96c3450402

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 132 · function

```
UE::DataValidation::FValidatingFixer::ApplyFix::__anon1b96c3450402
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this, FixIndex]
132 Возвращает Inner->ApplyFix(FixIndex)
```

<a id="sym-168540"></a>

## UE::DataValidation::FValidatingFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 155 · function

```
TSharedRef<FValidatingFixer> UE::DataValidation::FValidatingFixer::Create(TSharedRef<IFixer> Inner)
```

AST · строки 155–160

```
157 Объявляет — TSharedRef<FValidatingFixer> Fixer = MakeShared<FValidatingFixer>();
158 Записывает в Fixer->Inner значение MoveTemp(Inner)
159 Возвращает Fixer
```

<a id="sym-168541"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FMutuallyExclusiveFixSet

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 162 · function

```
UE::DataValidation::FMutuallyExclusiveFixSet::FMutuallyExclusiveFixSet()
```

AST · строки 162–165

```
164 Записывает в SharedData значение MakeShared<FSharedData>()
```

<a id="sym-168542"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::Add

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 167 · function

```
void UE::DataValidation::FMutuallyExclusiveFixSet::Add(const FText & Label,TSharedRef<IFixer> Inner)
```

AST · строки 167–173

```
169 Объявляет — TSharedRef<FFixer> Fixer = MakeShared<FFixer>();
170 Записывает в Fixer->Inner значение MoveTemp(Inner)
171 Записывает в Fixer->SharedData значение SharedData
172 Вызывает QueuedTokens.Add(FQueuedToken{.Label = Label, .Fixer = MoveTemp(Fixer)})
```

<a id="sym-168543"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::Transform

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 175 · function

```
void UE::DataValidation::FMutuallyExclusiveFixSet::Transform(const TFunctionRef<TSharedRef<IFixer> (TSharedRef<IFixer>)> & Callback)
```

AST · строки 175–181

```
177 Перебор — for (FQueuedToken& QueuedToken : QueuedTokens)
179   Записывает в QueuedToken.Fixer->Inner значение Callback(QueuedToken.Fixer->Inner.ToSharedRef())
```

<a id="sym-168544"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::CreateTokens

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 183 · function

```
void UE::DataValidation::FMutuallyExclusiveFixSet::CreateTokens(const TFunctionRef<void (TSharedRef<FFixToken>)> & Callback) const
```

AST · строки 183–191

```
185 Цикл — for (int32 i = 0; i < QueuedTokens.Num(); ++i)
187   Объявляет — const FQueuedToken& QueuedToken = QueuedTokens[i];
188   Объявляет — FText Label = i == 0 ? LOCTEXT("FirstMutuallyExclusiveFix", "Fix: {0}") : LOCTEXT("NextMutuallyExclusiveFix", " or: {0}");
189   Вызывает Callback(FFixToken::Create(FText::Format(Label, QueuedToken.Label), QueuedToken.Fixer, i))
```

<a id="sym-168545"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 193 · function

```
EFixApplicability UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::GetApplicability(int32 FixIndex) const
```

Границы Ctags · строки 193–208

```
195 Если (SharedData->AppliedFix == INDEX_NONE)
197   Возвращает Inner->GetApplicability(0)
200 Если (SharedData->AppliedFix == FixIndex)
202   Возвращает EFixApplicability::Applied
204 Иначе
206   Возвращает EFixApplicability::DidNotApply
```

<a id="sym-168546"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationFixers.cpp, строка 210 · function

```
FFixResult UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::ApplyFix(int32 FixIndex)
```

Границы Ctags · строки 210–215

```
212 Объявляет — FFixResult Result = Inner->ApplyFix(0);
213 Записывает в SharedData->AppliedFix значение FixIndex
214 Возвращает Result
```

<a id="sym-168547"></a>

## FDataValidationModule::StartupModule

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 50 · prototype

```
void FDataValidationModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-168548"></a>

## FDataValidationModule::ShutdownModule

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 51 · prototype

```
void FDataValidationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0169.md#sym-168561)

<a id="sym-168549"></a>

## FDataValidationModule::ValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 55 · prototype

```
void FDataValidationModule::ValidateAssets(const TArray<FAssetData> & SelectedAssets,bool bValidateDependencies,const EDataValidationUsecase InValidationUsecase)
```

[Разбор связанной реализации](symbols-0169.md#sym-168574)

Комментарий исходника

```
Validates selected assets and opens a window to report the results. If bValidateDependencies is true it will also validate any assets that the selected assets depend on.
```

<a id="sym-168550"></a>

## FDataValidationModule::ValidateFolders

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 57 · prototype

```
void FDataValidationModule::ValidateFolders(const TArray<FString> & SelectedFolders,const EDataValidationUsecase InValidationUsecase)
```

[Разбор связанной реализации](symbols-0169.md#sym-168575)

<a id="sym-168551"></a>

## FDataValidationModule::OnPackageSaved

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 60 · prototype

```
void FDataValidationModule::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168577)

<a id="sym-168552"></a>

## FDataValidationModule::OnCookStarted

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 62 · prototype

```
void FDataValidationModule::OnCookStarted(UE::Cook::ICookInfo & CookInfo)
```

[Разбор связанной реализации](symbols-0169.md#sym-168578)

<a id="sym-168553"></a>

## FDataValidationModule::OnCookFinished

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 63 · prototype

```
void FDataValidationModule::OnCookFinished(UE::Cook::ICookInfo & CookInfo)
```

[Разбор связанной реализации](symbols-0169.md#sym-168580)

<a id="sym-168554"></a>

## FDataValidationModule::LogCookStats

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 65 · prototype

```
void FDataValidationModule::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat)
```

[Разбор связанной реализации](symbols-0169.md#sym-168582)

<a id="sym-168555"></a>

## FDataValidationModule::OnValidateSourcePackageDuringCook

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 67 · prototype

```
EDataValidationResult FDataValidationModule::OnValidateSourcePackageDuringCook(UPackage * Package,FDataValidationContext & ValidationContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168583)

<a id="sym-168556"></a>

## FDataValidationModule::FindAssetDependencies

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 70 · prototype

```
void FDataValidationModule::FindAssetDependencies(const FAssetRegistryModule & AssetRegistryModule,const FAssetData & Asset,TSet<FAssetData> & DependentAssets)
```

[Разбор связанной реализации](symbols-0169.md#sym-168573)

Комментарий исходника

```
Adds Asset and any assets it depends on to the set DependentAssets
```

<a id="sym-168557"></a>

## FDataValidationModule::RegisterMenus

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 72 · prototype

```
void FDataValidationModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0169.md#sym-168562)

<a id="sym-168558"></a>

## FDataValidationModule::Menu_ValidateDataGetTitle

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 73 · prototype

```
FText FDataValidationModule::Menu_ValidateDataGetTitle()
```

[Разбор связанной реализации](symbols-0169.md#sym-168571)

<a id="sym-168559"></a>

## FDataValidationModule::Menu_ValidateData

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 74 · prototype

```
void FDataValidationModule::Menu_ValidateData()
```

[Разбор связанной реализации](symbols-0169.md#sym-168572)

<a id="sym-168560"></a>

## IMPLEMENT_MODULE

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 86 · function

```
IMPLEMENT_MODULE(FDataValidationModule,DataValidation)
```

Границы Ctags · строки 86–114

```
90 Вызывает UE::Cook::FDelegates::CookStarted.AddRaw(this, &FDataValidationModule::OnCookStarted)
91 Вызывает UE::Cook::FDelegates::CookFinished.AddRaw(this, &FDataValidationModule::OnCookFinished)
92 Ветка препроцессора — #if ENABLE_COOK_STATS
93   Вызывает FCookStatsManager::CookStatsCallbacks.AddRaw(this, &FDataValidationModule::LogCookStats)
95 Вызывает UE::Cook::FDelegates::ValidateSourcePackage.BindRaw(this, &FDataValidationModule::OnValidateSourcePackageDuringCook)
97 Если (!IsRunningCommandlet() && !IsRunningGame() && FSlateApplication::IsInitialized())
100   Вызывает UToolMenus::Get()->RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FDataValidationModule::RegisterMenus))
103   Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FDataValidationModule::OnPackageSaved)
105   Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
106   Вызывает SettingsModule.RegisterSettings("Editor", "Advanced", "DataValidation", LOCTEXT("DataValidationName", "Data Validation"), LOCTEXT("DataValidationDescription", "Settings related to validating assets in the editor."), GetMutableDefault<UDataValidationSettings>() )
112   Вызывает FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout()
```

<a id="sym-168561"></a>

## FDataValidationModule::ShutdownModule

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 116 · function

```
void FDataValidationModule::ShutdownModule()
```

AST · строки 116–134

```
118 Вызывает UE::Cook::FDelegates::CookStarted.RemoveAll(this)
119 Вызывает UE::Cook::FDelegates::CookFinished.RemoveAll(this)
120 Ветка препроцессора — #if ENABLE_COOK_STATS
121   Вызывает FCookStatsManager::CookStatsCallbacks.RemoveAll(this)
123 Вызывает UE::Cook::FDelegates::ValidateSourcePackage.Unbind()
125 Если (!IsRunningCommandlet() && !IsRunningGame() && !IsRunningDedicatedServer())
128   Вызывает UToolMenus::UnregisterOwner(this)
130   Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
132   Вызывает FMaterialEditorValidationShaderPlatform::UnregisterCustomPropertyTypeLayout()
```

<a id="sym-168562"></a>

## FDataValidationModule::RegisterMenus

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 136 · function

```
void FDataValidationModule::RegisterMenus()
```

AST · строки 136–280

```
138 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
141 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
142 Объявляет — FToolMenuSection& Section = Menu->AddSection("DataValidation", LOCTEXT("DataValidation", "Data Validation"));
143 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "ValidateData", TAttribute<FText>::Create(&Menu_ValidateDataGetTitle), LOCTEXT("ValidateDataTooltip", "Validates all user data in content directory."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeveloperTools.MenuIcon"), FUIAction(FExecuteAction::CreateStatic(&FDataValidationModule::Menu_ValidateData)) ))
153 Объявляет — FToolUIAction Action;
154 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (ULevelEditorContextMenuContext* Context = InContext.FindContext<ULevelEditorContextMenuContext>(); Context && Context->CurrentSelection) { TArray<FAssetData> SelectedActorAssets; Context->CurrentSelection->ForEachSelectedObject<AActor>([&SelectedActorAssets](AActor* SelectedActor) { if (SelectedActor->GetExternalPackage()) { SelectedActorAssets.Add(FAssetData(SelectedActor)); } return true; }); FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry"); IAssetRegistry& AssetRegistry = AssetRegistryModule.Get(); for (FAssetData& AssetData : SelectedActorAssets) { FAssetData DiskAssetData = AssetRegistry.GetAssetByObjectPath(AssetData.GetSoftObjectPath(), true); if (DiskAssetData.IsValid()) { AssetData = MoveTemp(DiskAssetData); } } ValidateAssets(SelectedActorAssets, false, EDataValidationUsecase::Manual); } })
181 Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { bool bCanValidateActor = false; if (ULevelEditorContextMenuContext* Context = InContext.FindContext<ULevelEditorContextMenuContext>(); Context && Context->CurrentSelection) { Context->CurrentSelection->ForEachSelectedObject<AActor>([&bCanValidateActor](AActor* SelectedActor) { bCanValidateActor |= SelectedActor->GetExternalPackage() != nullptr; // Only allow validation of OFPA packages return !bCanValidateActor; }); } return bCanValidateActor; })
196 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu");
197 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ActorOptions");
198 Вызывает Section.AddMenuEntry( "ValidateActors", LOCTEXT("ValidateActorsTabTitle", "Validate"), LOCTEXT("ValidateActorsTooltipText", "Runs data validation on these actors."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeveloperTools.MenuIcon"), Action )
208 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.AssetActionsSubMenu");
209 Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>(); if (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0) { FToolMenuSection& Section = InMenu->FindOrAddSection("AssetContextAdvancedActions"); Section.AddMenuEntry( "ValidateAssets", LOCTEXT("ValidateAssetsTabTitle", "Validate Assets"), LOCTEXT("ValidateAssetsTooltipText", "Runs data validation on these assets."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ValidateAssets(Context->SelectedAssets, false, EDataValidationUsecase::Manual); } }) ); Section.AddMenuEntry( "ValidateAssetsAndDependencies", LOCTEXT("ValidateAssetsAndDependenciesTabTitle", "Validate Assets and Dependencies"), LOCTEXT("ValidateAssetsAndDependenciesTooltipText", "Runs data validation on these assets and all assets they depend on."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ValidateAssets(Context->SelectedAssets, true, EDataValidationUsecase::Manual); } }) ); } }))
247 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu");
248 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("PathContextBulkOperations");
249 Вызывает Section.AddMenuEntry( "ValidateAssetsPath", LOCTEXT("ValidateAssetsPathTabTitle", "Validate Assets in Folder"), LOCTEXT("ValidateAssetsPathTooltipText", "Runs data validation on the assets in the selected folder."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Validate"), FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (const UContentBrowserFolderContext* Context = InContext.FindContext<UContentBrowserFolderContext>()) { const TArray<FString>& SelectedPaths = Context->GetSelectedPackagePaths(); FString FormattedSelectedPaths; for (int32 i = 0; i < SelectedPaths.Num(); ++i) { FormattedSelectedPaths.Append(SelectedPaths[i]); if (i < SelectedPaths.Num() - 1) { FormattedSelectedPaths.Append(LINE_TERMINATOR); } } FFormatNamedArguments Args; Args.Add(TEXT("Paths"), FText::FromString(FormattedSelectedPaths)); const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("DataValidationConfirmation", "Are you sure you want to proceed with validating the following folders?\n\n{Paths}"), Args)); if (Result == EAppReturnType::Yes) { ValidateFolders(SelectedPaths, EDataValidationUsecase::Manual); } } }) )
```

<a id="sym-168563"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0102

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 155 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0102(const FToolMenuContext& InContext)
```

Лямбда AST · строки 155–180

```
154 Захват лямбды — [this]
156 Если (ULevelEditorContextMenuContext* Context = InContext.FindContext<ULevelEditorContextMenuContext>(); Context && Context->CurrentSelection)
159   Объявляет — TArray<FAssetData> SelectedActorAssets;
160   Вызывает Context->CurrentSelection->ForEachSelectedObject<AActor>([&SelectedActorAssets](AActor* SelectedActor) { if (SelectedActor->GetExternalPackage()) { SelectedActorAssets.Add(FAssetData(SelectedActor)); } return true; })
168   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
169   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
170   Перебор — for (FAssetData& AssetData : SelectedActorAssets)
172     Объявляет — FAssetData DiskAssetData = AssetRegistry.GetAssetByObjectPath(AssetData.GetSoftObjectPath(), true);
173     Если (DiskAssetData.IsValid())
175       Записывает в AssetData значение MoveTemp(DiskAssetData)
178   Вызывает ValidateAssets(SelectedActorAssets, false, EDataValidationUsecase::Manual)
```

<a id="sym-168564"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0102::__anon3e4e40da0202

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 161 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0102::__anon3e4e40da0202(AActor* SelectedActor)
```

Лямбда AST · строки 161–167

```
160 Захват лямбды — [&SelectedActorAssets]
162 Если (SelectedActor->GetExternalPackage())
164   Вызывает SelectedActorAssets.Add(FAssetData(SelectedActor))
166 Возвращает true
```

<a id="sym-168565"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0302

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 182 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 182–194

```
181 Захват лямбды — [this]
183 Объявляет — bool bCanValidateActor = false;
184 Если (ULevelEditorContextMenuContext* Context = InContext.FindContext<ULevelEditorContextMenuContext>(); Context && Context->CurrentSelection)
187   Вызывает Context->CurrentSelection->ForEachSelectedObject<AActor>([&bCanValidateActor](AActor* SelectedActor) { bCanValidateActor |= SelectedActor->GetExternalPackage() != nullptr; // Only allow validation of OFPA packages return !bCanValidateActor; })
193 Возвращает bCanValidateActor
```

<a id="sym-168566"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0302::__anon3e4e40da0402

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 188 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0302::__anon3e4e40da0402(AActor* SelectedActor)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [&bCanValidateActor]
189 Обновляет bCanValidateActor операцией |= с SelectedActor->GetExternalPackage() != nullptr
190 Возвращает !bCanValidateActor
```

<a id="sym-168567"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0502

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 210 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0502(UToolMenu* InMenu)
```

Лямбда AST · строки 210–243

```
209 Захват лямбды — [this]
211 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
212 Если (Context && Context->bCanBeModified && Context->SelectedAssets.Num() > 0)
214   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("AssetContextAdvancedActions");
215   Вызывает Section.AddMenuEntry( "ValidateAssets", LOCTEXT("ValidateAssetsTabTitle", "Validate Assets"), LOCTEXT("ValidateAssetsTooltipText", "Runs data validation on these assets."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ValidateAssets(Context->SelectedAssets, false, EDataValidationUsecase::Manual); } }) )
229   Вызывает Section.AddMenuEntry( "ValidateAssetsAndDependencies", LOCTEXT("ValidateAssetsAndDependenciesTabTitle", "Validate Assets and Dependencies"), LOCTEXT("ValidateAssetsAndDependenciesTooltipText", "Runs data validation on these assets and all assets they depend on."), FSlateIcon(), FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { if (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>()) { ValidateAssets(Context->SelectedAssets, true, EDataValidationUsecase::Manual); } }) )
```

<a id="sym-168568"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0502::__anon3e4e40da0602

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 221 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0502::__anon3e4e40da0602(const FToolMenuContext& InContext)
```

Лямбда AST · строки 221–226

```
220 Захват лямбды — [this]
222 Если (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>())
224   Вызывает ValidateAssets(Context->SelectedAssets, false, EDataValidationUsecase::Manual)
```

<a id="sym-168569"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0502::__anon3e4e40da0702

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 235 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0502::__anon3e4e40da0702(const FToolMenuContext& InContext)
```

Лямбда AST · строки 235–240

```
234 Захват лямбды — [this]
236 Если (const UContentBrowserAssetContextMenuContext* Context = InContext.FindContext<UContentBrowserAssetContextMenuContext>())
238   Вызывает ValidateAssets(Context->SelectedAssets, true, EDataValidationUsecase::Manual)
```

<a id="sym-168570"></a>

## FDataValidationModule::RegisterMenus::__anon3e4e40da0802

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 255 · function

```
FDataValidationModule::RegisterMenus::__anon3e4e40da0802(const FToolMenuContext& InContext)
```

Лямбда AST · строки 255–277

```
254 Захват лямбды — [this]
256 Если (const UContentBrowserFolderContext* Context = InContext.FindContext<UContentBrowserFolderContext>())
258   Объявляет — const TArray<FString>& SelectedPaths = Context->GetSelectedPackagePaths();
260   Объявляет — FString FormattedSelectedPaths;
261   Цикл — for (int32 i = 0; i < SelectedPaths.Num(); ++i)
263     Вызывает FormattedSelectedPaths.Append(SelectedPaths[i])
264     Если (i < SelectedPaths.Num() - 1)
266       Вызывает FormattedSelectedPaths.Append(LINE_TERMINATOR)
269   Объявляет — FFormatNamedArguments Args;
270   Вызывает Args.Add(TEXT("Paths"), FText::FromString(FormattedSelectedPaths))
271   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("DataValidationConfirmation", "Are you sure you want to proceed with validating the following folders?\n\n{Paths}"), Args));
272   Если (Result == EAppReturnType::Yes)
274     Вызывает ValidateFolders(SelectedPaths, EDataValidationUsecase::Manual)
```

<a id="sym-168571"></a>

## FDataValidationModule::Menu_ValidateDataGetTitle

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 282 · function

```
FText FDataValidationModule::Menu_ValidateDataGetTitle()
```

AST · строки 282–290

```
284 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
285 Если (AssetRegistryModule.Get().IsLoadingAssets())
287   Возвращает LOCTEXT("ValidateDataTitleDA", "Validate Data [Discovering Assets]")
289 Возвращает LOCTEXT("ValidateDataTitle", "Validate Data...")
```

<a id="sym-168572"></a>

## FDataValidationModule::Menu_ValidateData

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 292 · function

```
void FDataValidationModule::Menu_ValidateData()
```

AST · строки 292–311

```
295 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
296 Если (AssetRegistryModule.Get().IsLoadingAssets())
298   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AssetsStillScanningError", "Cannot run data validation while still discovering assets."))
299   Завершает вызов без значения
303 Объявляет — bool bSuccess = UDataValidationCommandlet::ValidateData(FString());
306 Если (!bSuccess)
308   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DataValidationError", "An error was encountered during data validation. See the log for details."))
309   Завершает вызов без значения
```

<a id="sym-168573"></a>

## FDataValidationModule::FindAssetDependencies

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 313 · function

```
void FDataValidationModule::FindAssetDependencies(const FAssetRegistryModule & AssetRegistryModule,const FAssetData & Asset,TSet<FAssetData> & DependentAssets)
```

AST · строки 313–344

```
315 Если (Asset.IsValid())
317   Объявляет — UObject* Obj = Asset.GetAsset();
318   Если (Obj)
320     Объявляет — const FName SelectedPackageName = Obj->GetOutermost()->GetFName();
321     Объявляет — FString PackageString = SelectedPackageName.ToString();
322     Объявляет — FString ObjectString = FString::Printf(TEXT("%s.%s"), *PackageString, *FPackageName::GetLongPackageAssetName(PackageString));
324     Если (!DependentAssets.Contains(Asset))
326       Вызывает DependentAssets.Add(Asset)
328       Объявляет — TArray<FName> Dependencies;
329       Вызывает AssetRegistryModule.Get().GetDependencies(SelectedPackageName, Dependencies, UE::AssetRegistry::EDependencyCategory::Package)
331       Перебор — for (const FName& Dependency : Dependencies)
333         Объявляет — const FString DependencyPackageString = Dependency.ToString();
334         Объявляет — FString DependencyObjectString = FString::Printf(TEXT("%s.%s"), *DependencyPackageString, *FPackageName::GetLongPackageAssetName(DependencyPackageString));
337         Объявляет — FAssetData DependentAsset = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(DependencyObjectString));
339         Вызывает FindAssetDependencies(AssetRegistryModule, DependentAsset, DependentAssets)
```

<a id="sym-168574"></a>

## FDataValidationModule::ValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 346 · function

```
void FDataValidationModule::ValidateAssets(const TArray<FAssetData> & SelectedAssets,bool bValidateDependencies,const EDataValidationUsecase InValidationUsecase)
```

AST · строки 346–377

```
348 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
350 Объявляет — TSet<FAssetData> DependentAssets;
352 Если (bValidateDependencies)
354   Перебор — for (const FAssetData& Asset : SelectedAssets)
356     Вызывает FindAssetDependencies(AssetRegistryModule, Asset, DependentAssets)
360 Объявляет — UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>();
361 Если (EditorValidationSubsystem)
363   Объявляет — FValidateAssetsSettings Settings;
364   Записывает в Settings.bSkipExcludedDirectories значение false
365   Записывает в Settings.bShowIfNoFailures значение true
366   Записывает в Settings.ValidationUsecase значение InValidationUsecase
367   Записывает в Settings.MessageLogPageTitle значение UE::DataValidation::MakeTimestampedMessageLogPageTitle(FText::Format(LOCTEXT("MessageLogPageTitle.ValidateSelectedAssets", "Asset Validation: {0}"), SelectedAssets.Num() == 1 ? FText::FromName(SelectedAssets[0].AssetName) : LOCTEXT("MultipleAssets", "multiple assets")))
369   Если (InValidationUsecase == EDataValidationUsecase::Manual)
371     Записывает в Settings.bUnloadAssetsLoadedForValidation значение true
374   Объявляет — FValidateAssetsResults Results;
375   Вызывает EditorValidationSubsystem->ValidateAssetsWithSettings(bValidateDependencies ? DependentAssets.Array() : SelectedAssets, Settings, Results)
```

<a id="sym-168575"></a>

## FDataValidationModule::ValidateFolders

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 379 · function

```
void FDataValidationModule::ValidateFolders(const TArray<FString> & SelectedFolders,const EDataValidationUsecase InValidationUsecase)
```

AST · строки 379–409

```
381 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
384 Объявляет — FARFilter Filter;
385 Записывает в Filter.bRecursivePaths значение true
386 Перебор — for (const FString& Folder : SelectedFolders)
388   Вызывает Filter.PackagePaths.Emplace(*Folder)
392 Объявляет — TArray<FAssetData> AssetList;
393 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetList)
398 Объявляет — auto IsAssetPackageExternal = [](const FAssetData& AssetData) { FString ObjectPath = AssetData.GetObjectPathString(); FStringView ClassName, PackageName, ObjectName, SubObjectName; FPackageName::SplitFullObjectPath(FStringView(ObjectPath), ClassName, PackageName, ObjectName, SubObjectName); return FName(PackageName) != AssetData.PackageName; };
406 Вызывает AssetList.SetNum(Algo::RemoveIf(AssetList, IsAssetPackageExternal))
408 Вызывает ValidateAssets(AssetList, false, InValidationUsecase)
```

<a id="sym-168576"></a>

## FDataValidationModule::ValidateFolders::__anon3e4e40da0902

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 399 · function

```
FDataValidationModule::ValidateFolders::__anon3e4e40da0902(const FAssetData& AssetData)
```

Лямбда AST · строки 399–405

```
398 Захват лямбды — []
400 Объявляет — FString ObjectPath = AssetData.GetObjectPathString();
401 Объявляет — FStringView ClassName, PackageName, ObjectName, SubObjectName;
402 Вызывает FPackageName::SplitFullObjectPath(FStringView(ObjectPath), ClassName, PackageName, ObjectName, SubObjectName)
404 Возвращает FName(PackageName) != AssetData.PackageName
```

<a id="sym-168577"></a>

## FDataValidationModule::OnPackageSaved

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 411 · function

```
void FDataValidationModule::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 411–418

```
413 Объявляет — UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>();
414 Если (EditorValidationSubsystem && Package)
416   Вызывает EditorValidationSubsystem->ValidateSavedPackage(Package->GetFName(), ObjectSaveContext.IsProceduralSave())
```

<a id="sym-168578"></a>

## FDataValidationModule::OnCookStarted

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 420 · function

```
void FDataValidationModule::OnCookStarted(UE::Cook::ICookInfo & CookInfo)
```

AST · строки 420–455

```
422 Объявляет — using namespace UE::Cook;
424 Если (DataValidationOptions::bReportCookValidationStats)
426   Вызывает CookValidationStats.Emplace()
428 Иначе
430   Вызывает CookValidationStats.Reset()
433 Если (EnumHasAnyFlags(CookInfo.GetCookValidationOptions(), ECookValidationOptions::RunAssetValidation))
437   Если (UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>())
439     Объявляет — int32 NumEnabledValidators = 0;
441     Вызывает UE_LOGF(LogContentValidation, Display, "Enabled validators:")
442     Вызывает EditorValidationSubsystem->ForEachEnabledValidator([&NumEnabledValidators](UEditorValidatorBase* Validator) { ++NumEnabledValidators; UE_LOGF(LogContentValidation, Display, "\t%ls", *Validator->GetClass()->GetClassPathName().ToString()); return true; })
449     Если (CookValidationStats)
451       Вызывает CookValidationStats->ValidatorStats.Reserve(NumEnabledValidators)
```

<a id="sym-168579"></a>

## FDataValidationModule::OnCookStarted::__anon3e4e40da0a02

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 443 · function

```
FDataValidationModule::OnCookStarted::__anon3e4e40da0a02(UEditorValidatorBase* Validator)
```

Лямбда AST · строки 443–447

```
442 Захват лямбды — [&NumEnabledValidators]
444 Операция — ++NumEnabledValidators
445 Вызывает UE_LOGF(LogContentValidation, Display, "\t%ls", *Validator->GetClass()->GetClassPathName().ToString())
446 Возвращает true
```

<a id="sym-168580"></a>

## FDataValidationModule::OnCookFinished

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 457 · function

```
void FDataValidationModule::OnCookFinished(UE::Cook::ICookInfo & CookInfo)
```

AST · строки 457–476

```
459 Объявляет — using namespace UE::Cook;
461 Если (CookValidationStats && EnumHasAnyFlags(CookInfo.GetCookValidationOptions(), ECookValidationOptions::RunAssetValidation))
464   Вызывает CookValidationStats->ValidatorStats.ValueSort( [](const FValidatorStatistics& One, const FValidatorStatistics& Two) { return One.TotalDurationSeconds > Two.TotalDurationSeconds; })
470   Вызывает UE_LOGF(LogContentValidation, Display, "Validation stats: (%d external objects took %f seconds to load and %f seconds to unload)", CookValidationStats->ExternalObjectTotalCount, CookValidationStats->ExternalObjectLoadTotalDurationSeconds, CookValidationStats->ExternalObjectUnloadTotalDurationSeconds)
471   Перебор — for (const TTuple<FTopLevelAssetPath, FValidatorStatistics>& ValidatorStatsPair : CookValidationStats->ValidatorStats)
473     Вызывает UE_LOGF(LogContentValidation, Display, "\t%ls validated %d assets in %f seconds", *ValidatorStatsPair.Key.ToString(), ValidatorStatsPair.Value.AssetsValidated, ValidatorStatsPair.Value.TotalDurationSeconds)
```

<a id="sym-168581"></a>

## FDataValidationModule::OnCookFinished::__anon3e4e40da0b02

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 466 · function

```
FDataValidationModule::OnCookFinished::__anon3e4e40da0b02(const FValidatorStatistics& One, const FValidatorStatistics& Two)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — []
467 Возвращает One.TotalDurationSeconds > Two.TotalDurationSeconds
```

<a id="sym-168582"></a>

## FDataValidationModule::LogCookStats

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 479 · function

```
void FDataValidationModule::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat)
```

AST · строки 479–498

```
481 Если (CookValidationStats)
483   Вызывает UE::DataValidation::ValidationStatsToAnalyticEventData(CookValidationStats->ValidatorStats, AddStat)
485   Если (CookValidationStats->ExternalObjectTotalCount > 0)
487     Вызывает AddStat( TEXT("Validation_ExternalObjectLoad"), FCookStatsManager::CreateKeyValueArray(TEXT("TotalDurationSecs"), CookValidationStats->ExternalObjectLoadTotalDurationSeconds, TEXT("AssetsValidated"), CookValidationStats->ExternalObjectTotalCount) )
492     Вызывает AddStat( TEXT("Validation_ExternalObjectUnload"), FCookStatsManager::CreateKeyValueArray(TEXT("TotalDurationSecs"), CookValidationStats->ExternalObjectUnloadTotalDurationSeconds, TEXT("AssetsValidated"), CookValidationStats->ExternalObjectTotalCount) )
```

<a id="sym-168583"></a>

## FDataValidationModule::OnValidateSourcePackageDuringCook

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 501 · function

```
EDataValidationResult FDataValidationModule::OnValidateSourcePackageDuringCook(UPackage * Package,FDataValidationContext & ValidationContext)
```

AST · строки 501–614

```
503 Объявляет — EDataValidationResult FinalValidationResult = EDataValidationResult::NotValidated;
505 Если (UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>())
507   Объявляет — TArray<FAssetData> AssetList;
508   Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(Package->GetFName(), AssetList, /*bIncludeOnlyOnDiskAssets*/true)
511   Объявляет — FValidateAssetsSettings Settings;
512   Записывает в Settings.ValidationUsecase значение ValidationContext.GetValidationUsecase()
513   Вызывает AssetList.RemoveAll([EditorValidationSubsystem, &Settings, &ValidationContext](const FAssetData& AssetData) { return !EditorValidationSubsystem->ShouldValidateAsset(AssetData, Settings, ValidationContext); })
519   Если (AssetList.Num() > 0)
523     Если (FEditorDelegates::OnPreAssetValidation.IsBound())
525       Вызывает FEditorDelegates::OnPreAssetValidation.Broadcast()
528     Объявляет — FMessageLog DataValidationLog(UE::DataValidation::MessageLogName);
529     Перебор — for (const FAssetData& AssetData : AssetList)
531       Если (UObject* Asset = AssetData.FastGetAsset(/*bLoad*/false))
533         Вызывает DataValidationLog.Info() ->AddToken(FAssetDataToken::Create(AssetData)) ->AddToken(FTextToken::Create(LOCTEXT("Data.ValidatingAsset", "Validating asset")))
537         Объявляет — TOptional<UE::DataValidation::FScopedLoadExternalObjects> ExternalObjectsLoader;
538         Если (!ValidationContext.GetAssociatedExternalObjects().IsEmpty())
540           Если (CookValidationStats)
542             Объявляет — double LoadDuration = 0.0;
544             Объявляет — FScopedDurationTimer ValidationTimer(LoadDuration);
545             Вызывает ExternalObjectsLoader.Emplace(Asset, ValidationContext, true)
547             Обновляет CookValidationStats->ExternalObjectLoadTotalDurationSeconds операцией += с LoadDuration
548             Обновляет CookValidationStats->ExternalObjectTotalCount операцией += с ValidationContext.GetAssociatedExternalObjects().Num()
550           Иначе
552             Вызывает ExternalObjectsLoader.Emplace(Asset, ValidationContext, true)
556         Объявляет — UE::DataValidation::FScopedLogMessageGatherer LogGatherer;
557         Объявляет — EDataValidationResult ValidationResult = EditorValidationSubsystem->ValidateObjectInternal(AssetData, Asset, ValidationContext, CookValidationStats ? &CookValidationStats->ValidatorStats : nullptr);
559         Объявляет — TArray<FString> LogWarnings;
560         Объявляет — TArray<FString> LogErrors;
561         Вызывает LogGatherer.Stop(LogWarnings, LogErrors)
563         Если (LogWarnings.Num() > 0)
565           Объявляет — TStringBuilder<2048> Buffer;
566           Вызывает Buffer.Join(LogWarnings, LINE_TERMINATOR)
567           Вызывает ValidationContext.AddMessage(EMessageSeverity::Warning) ->AddToken(FAssetDataToken::Create(AssetData)) ->AddText(LOCTEXT("DataValidation.DuringValidationWarnings", "Warnings logged while validating asset {0}"), FText::FromStringView(Buffer.ToView()))
571         Если (LogErrors.Num() > 0)
573           Объявляет — TStringBuilder<2048> Buffer;
574           Вызывает Buffer.Join(LogErrors, LINE_TERMINATOR)
575           Вызывает ValidationContext.AddMessage(EMessageSeverity::Error) ->AddToken(FAssetDataToken::Create(AssetData)) ->AddText(LOCTEXT("DataValidation.DuringValidationErrors", "Errors logged while validating asset {0}"), FText::FromStringView(Buffer.ToView()))
578           Записывает в ValidationResult значение EDataValidationResult::Invalid
581         Записывает в FinalValidationResult значение CombineDataValidationResults(FinalValidationResult, ValidationResult)
583         Вызывает UE::DataValidation::AddAssetValidationMessages(AssetData, DataValidationLog, ValidationContext)
584         Вызывает DataValidationLog.Flush()
586         Если (ExternalObjectsLoader)
588           Если (CookValidationStats)
590             Объявляет — double UnloadDuration = 0.0;
592             Объявляет — FScopedDurationTimer ValidationTimer(UnloadDuration);
593             Вызывает ExternalObjectsLoader.Reset()
595             Обновляет CookValidationStats->ExternalObjectUnloadTotalDurationSeconds операцией += с UnloadDuration
597           Иначе
599             Вызывает ExternalObjectsLoader.Reset()
606     Если (FEditorDelegates::OnPostAssetValidation.IsBound())
608       Вызывает FEditorDelegates::OnPostAssetValidation.Broadcast()
613 Возвращает FinalValidationResult
```

<a id="sym-168584"></a>

## FDataValidationModule::OnValidateSourcePackageDuringCook::__anon3e4e40da0c02

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationModule.cpp, строка 514 · function

```
FDataValidationModule::OnValidateSourcePackageDuringCook::__anon3e4e40da0c02(const FAssetData& AssetData)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [EditorValidationSubsystem, &Settings, &ValidationContext]
515 Возвращает !EditorValidationSubsystem->ShouldValidateAsset(AssetData, Settings, ValidationContext)
```

<a id="sym-168585"></a>

## UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTelemetry.cpp, строка 12 · function

```
UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets(const FValidateAssetsSettings & InSettings)
```

AST · строки 12–26

```
14 Записывает в Mode значение IsRunningCommandlet() ? EValidationMode::Commandlet : EValidationMode::Editor
16 Записывает в bSkipExcludedDirectories значение InSettings.bSkipExcludedDirectories
17 Записывает в ValidationUsecase значение InSettings.ValidationUsecase
18 Записывает в bLoadAssetsForValidation значение InSettings.bLoadAssetsForValidation
19 Записывает в bUnloadAssetsLoadedForValidation значение InSettings.bUnloadAssetsLoadedForValidation
20 Записывает в bLoadExternalObjectsForValidation значение InSettings.bLoadExternalObjectsForValidation
21 Записывает в bCaptureAssetLoadLogs значение InSettings.bCaptureAssetLoadLogs
22 Записывает в bCaptureLogsDuringValidation значение InSettings.bCaptureLogsDuringValidation
23 Записывает в bCaptureWarningsDuringValidationAsErrors значение InSettings.bCaptureWarningsDuringValidationAsErrors
24 Записывает в MaxAssetsToValidate значение InSettings.MaxAssetsToValidate
25 Записывает в bValidateReferencersOfDeletedAssets значение InSettings.bValidateReferencersOfDeletedAssets
```

<a id="sym-168586"></a>

## UE::Telemetry::DataValidation::FValidateAssets::SetResults

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTelemetry.cpp, строка 28 · function

```
void UE::Telemetry::DataValidation::FValidateAssets::SetResults(EDataValidationResult InOverallResult,const FValidateAssetsResults & InResults)
```

AST · строки 28–46

```
30 Записывает в Result значение InOverallResult
31 Записывает в NumRequested значение InResults.NumRequested
32 Записывает в NumExternalObjects значение InResults.NumExternalObjects
33 Записывает в NumChecked значение InResults.NumChecked
34 Записывает в NumValid значение InResults.NumValid
35 Записывает в NumInvalid значение InResults.NumInvalid
36 Записывает в NumSkipped значение InResults.NumSkipped
37 Записывает в NumWarnings значение InResults.NumWarnings
38 Записывает в NumUnableToValidate значение InResults.NumUnableToValidate
39 Записывает в bAssetLimitReached значение InResults.bAssetLimitReached
40 Перебор — for (const TPair<FTopLevelAssetPath, ::FValidatorStatistics>& Pair : InResults.ValidatorStatistics)
42   Объявляет — FValidatorStatistics& Stats = ValidatorStatistics.FindOrAdd(Pair.Key);
43   Обновляет Stats.AssetsValidated операцией += с Pair.Value.AssetsValidated
44   Обновляет Stats.AssetsAddedForValidation операцией += с Pair.Value.AssetsAddedForValidation
```

<a id="sym-168587"></a>

## ADataValidationTestActor::ADataValidationTestActor

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTestActor.cpp, строка 16 · function

```
ADataValidationTestActor::ADataValidationTestActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–43

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SpriteComponent значение CreateDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
20 Записывает в RootComponent значение SpriteComponent
23 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTexture; FName ID_Info; FText NAME_Info; FConstructorStatics() : SpriteTexture(TEXT("/Engine/EditorResources/S_Actor")) , ID_Info(TEXT("Info")) , NAME_Info(NSLOCTEXT("SpriteCategory", "Info", "Info")) { } }
35 Объявляет — static FConstructorStatics ConstructorStatics;
37 Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTexture.Get()
38 Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Info
39 Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Info
40 Записывает в SpriteComponent->bIsScreenSizeScaled значение true
42 Записывает в bIsSpatiallyLoaded значение true
```

<a id="sym-168588"></a>

## ADataValidationTestActor::ADataValidationTestActor::FConstructorStatics::FConstructorStatics

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTestActor.cpp, строка 28 · function

```
ADataValidationTestActor::ADataValidationTestActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 28–33

```
29 Инициализирует — : SpriteTexture(TEXT("/Engine/EditorResources/S_Actor")) , ID_Info(TEXT("Info")) , NAME_Info(NSLOCTEXT("SpriteCategory", "Info", "Info"))
32 Пустое тело функции.
```

<a id="sym-168589"></a>

## ADataValidationTestActor::IsDataValid

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTestActor.cpp, строка 45 · function

```
EDataValidationResult ADataValidationTestActor::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 45–53

```
47 Если (!bPassValidation)
49   Вызывает Context.AddMessage(FAssetData(this), EMessageSeverity::Error, LOCTEXT("bPassValidationFalse", "bPassValidation is false"))
50   Возвращает EDataValidationResult::Invalid
52 Возвращает EDataValidationResult::Valid
```

<a id="sym-168590"></a>

## ADataValidationTestActor::ADataValidationTestActor

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTestActor.h, строка 17 · prototype

```
ADataValidationTestActor::ADataValidationTestActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0169.md#sym-168587)

<a id="sym-168591"></a>

## ADataValidationTestActor::IsDataValid

Plugins/Editor/DataValidation/Source/DataValidation/Private/DataValidationTestActor.h, строка 23 · prototype

```
EDataValidationResult ADataValidationTestActor::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168589)

<a id="sym-168592"></a>

## UDirtyFilesChangelistValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/DirtyFilesChangelistValidator.cpp, строка 19 · function

```
bool UDirtyFilesChangelistValidator::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 19–26

```
21 Если (InContext.GetValidationUsecase() == EDataValidationUsecase::Commandlet)
23   Возвращает false
25 Возвращает (InAsset != nullptr) && (UDataValidationChangelist::StaticClass() == InAsset->GetClass())
```

<a id="sym-168593"></a>

## UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/DirtyFilesChangelistValidator.cpp, строка 28 · function

```
EDataValidationResult UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 28–84

```
30 Объявляет — UDataValidationChangelist* DataValidationChangelist = CastChecked<UDataValidationChangelist>(InAsset);
33 Объявляет — TArray<UPackage*> DirtyPackages;
34 Вызывает FEditorFileUtils::GetDirtyPackages(DirtyPackages, FEditorFileUtils::FShouldIgnorePackage::Default)
36 Объявляет — auto Predicate = [](const UPackage* InPackage) -> bool { if (InPackage == nullptr) { return false; } const FString LocalFullPath(InPackage->GetLoadedPath().GetLocalFullPath()); if (LocalFullPath.IsEmpty()) { return false; } return true; };
53 Объявляет — TSet<FName> DirtyPackagesSet;
54 Вызывает Algo::TransformIf(DirtyPackages, DirtyPackagesSet, Predicate, UE_PROJECTION_MEMBER(UPackage, GetFName))
56 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
57 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
60 Перебор — for (FName PackageName : DataValidationChangelist->ModifiedPackageNames)
62   Если (DirtyPackagesSet.Contains(PackageName))
64     Объявляет — FText CurrentError = LOCTEXT("DirtyFilesFound.Changelist.Error", "This changelist contains an unsaved asset. Please save to proceed.");
65     Объявляет — TSharedRef<FTokenizedMessage> Message = AssetMessage(EMessageSeverity::Error, CurrentError);
66     Объявляет — TArray<FAssetData> PackageAssets;
67     Если (AssetRegistry.GetAssetsByPackageName(PackageName, PackageAssets, true))
69       Вызывает Message->AddToken(FAssetDataToken::Create(PackageAssets[0]))
71     Иначе
73       Вызывает Message->AddText(FText::FromName(PackageName))
78 Если (GetValidationResult() != EDataValidationResult::Invalid)
80   Вызывает AssetPasses(InAsset)
83 Возвращает GetValidationResult()
```

<a id="sym-168594"></a>

## UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation::__anon7cf31d960102

Plugins/Editor/DataValidation/Source/DataValidation/Private/DirtyFilesChangelistValidator.cpp, строка 37 · function

```
bool UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation::__anon7cf31d960102(const UPackage* InPackage)
```

Лямбда AST · строки 37–51

```
36 Захват лямбды — []
38 Если (InPackage == nullptr)
40   Возвращает false
43 Объявляет — const FString LocalFullPath(InPackage->GetLoadedPath().GetLocalFullPath());
45 Если (LocalFullPath.IsEmpty())
47   Возвращает false
50 Возвращает true
```

<a id="sym-168595"></a>

## UEditorValidatorBase::ValidateLoadedAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 16 · function

```
EDataValidationResult UEditorValidatorBase::ValidateLoadedAsset(const FAssetData & AssetData,UObject * Asset,FDataValidationContext & Context)
```

AST с фрагментами · строки 16–85

```
18 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
20 Вызывает ResetValidationState()
21 Объявляет — FDateTime ValidationTime = FDateTime::Now();
22 Объявляет — bool bTriedToValidate = false;
24 Объявляет — TGuardValue<TObjectPtr<UObject>> ObjectGuard(CurrentObjectBeingValidated, Asset);
25 Объявляет — TGuardValue<const FAssetData*> AssetGuard(CurrentAssetBeingValidated, &AssetData);
27 Если (K2_CanValidate(Context.GetValidationUsecase()) && K2_CanValidateAsset(Asset))
29   Объявляет — EDataValidationResult K2Result = K2_ValidateLoadedAsset(Asset);
30   Записывает в K2Result значение CombineDataValidationResults(GetValidationResult(), K2Result)
31   Вызывает ensureMsgf(K2Result != EDataValidationResult::NotValidated, TEXT("Validator %s did not return a validation result from BP validation path for asset %s"), *GetClass()->GetPathName(), *Asset->GetPathName())
33   Записывает в Result значение CombineDataValidationResults(Result, K2Result)
34   Записывает в bTriedToValidate значение true
37 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CanValidate_Implementation(Context.GetValidationUsecase()) && CanValidateAsset_Implementation(Asset))
40 Вызывает ensureMsgf(false, TEXT("Validator %s running deprecated validation path. This validator should implement ValidateLoadedAsset_Implementation(UObject*, FDataValidationContext&) instead"), *GetClass()->GetPathName())
43 Объявляет — EDataValidationResult NewResult = ValidateLoadedAsset_Implementation(Asset, AllErrors);
44 Записывает в NewResult значение CombineDataValidationResults(GetValidationResult(), NewResult)
45 Вызывает ensureMsgf(NewResult != EDataValidationResult::NotValidated, TEXT("Validator %s did not return a validation result from legacy validation path for asset %s"), *GetClass()->GetPathName(), *Asset->GetPathName())
47 Записывает в Result значение CombineDataValidationResults(Result, NewResult)
48 Записывает в bTriedToValidate значение true
50 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
64 Если (bTriedToValidate && LogContentValidation.GetVerbosity() >= ELogVerbosity::VeryVerbose)
66   Объявляет — FDateTime CurrentTime = FDateTime::Now();
67   Объявляет — FTimespan ElapsedTimeSpan = (CurrentTime - ValidationTime);
68   Объявляет — float ElapsedTimeMS = ElapsedTimeSpan.GetTotalMilliseconds();
69   Объявляет — FNumberFormattingOptions TimeFormat;
70   Записывает в TimeFormat.MinimumFractionalDigits значение 5
71   Объявляет — FText ElapsedTimeMessage = FText::Format(LOCTEXT("ElapsedTime", "Checking {0} with {1} took {2} ms."), FText::FromString(Asset->GetPathName()), FText::FromString(GetClass()->GetPathName()), FText::AsNumber(ElapsedTimeMS, &TimeFormat));
75   Вызывает UE_LOGF(LogContentValidation, VeryVerbose, "%ls", *ElapsedTimeMessage.ToString())
77 Записывает в Result значение CombineDataValidationResults(Result, ExtractValidationState(Context))
79 Если (bTriedToValidate)
81   Вызывает FEditorToolDelegates::OnEditorToolStarted.Broadcast(GetClass()->GetName())
84 Возвращает Result
```

<a id="sym-168596"></a>

## UEditorValidatorBase::K2_CanValidate_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 87 · function

```
bool UEditorValidatorBase::K2_CanValidate_Implementation(const EDataValidationUsecase InUsecase) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-168597"></a>

## UEditorValidatorBase::K2_CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 92 · function

```
bool UEditorValidatorBase::K2_CanValidateAsset_Implementation(UObject * InAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-168598"></a>

## UEditorValidatorBase::K2_ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 97 · function

```
EDataValidationResult UEditorValidatorBase::K2_ValidateLoadedAsset_Implementation(UObject * InAsset)
```

AST · строки 97–100

```
99 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-168599"></a>

## UEditorValidatorBase::AssetFails

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 102 · function

```
void UEditorValidatorBase::AssetFails(const UObject * InAsset,const FText & InMessage)
```

AST · строки 102–120

```
104 Объявляет — FText FailureMessage;
105 Если (bOnlyPrintCustomMessage)
107   Записывает в FailureMessage значение InMessage
109 Иначе
111   Объявляет — FFormatNamedArguments Arguments;
112   Вызывает Arguments.Add(TEXT("CustomMessage"), InMessage)
113   Вызывает Arguments.Add(TEXT("ValidatorName"), FText::FromString(GetClass()->GetName()))
114   Записывает в FailureMessage значение FText::Format(LOCTEXT("AssetCheck_Message_Error", "{CustomMessage}. ({ValidatorName})"), Arguments)
118 Вызывает AllErrors.Add(FailureMessage)
119 Записывает в ValidationResult значение EDataValidationResult::Invalid
```

<a id="sym-168600"></a>

## UEditorValidatorBase::AssetWarning

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 122 · function

```
void UEditorValidatorBase::AssetWarning(const UObject * InAsset,const FText & InMessage)
```

AST · строки 122–138

```
124 Объявляет — FText WarningMessage;
125 Если (bOnlyPrintCustomMessage)
127   Записывает в WarningMessage значение InMessage
129 Иначе
131   Объявляет — FFormatNamedArguments Arguments;
132   Вызывает Arguments.Add(TEXT("CustomMessage"), InMessage)
133   Вызывает Arguments.Add(TEXT("ValidatorName"), FText::FromString(GetClass()->GetName()))
134   Записывает в WarningMessage значение FText::Format(LOCTEXT("AssetCheck_Message_Warning", "{CustomMessage}. ({ValidatorName})"), Arguments)
137 Вызывает AllWarnings.Add(WarningMessage)
```

<a id="sym-168601"></a>

## UEditorValidatorBase::AssetPasses

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 140 · function

```
void UEditorValidatorBase::AssetPasses(const UObject * InAsset)
```

AST · строки 140–154

```
142 Если (LogContentValidation.GetVerbosity() >= ELogVerbosity::Verbose)
144   Объявляет — FFormatNamedArguments Arguments;
145   Если (InAsset)
147     Вызывает Arguments.Add(TEXT("AssetName"), FText::FromName(InAsset->GetFName()))
149   Вызывает Arguments.Add(TEXT("ValidatorName"), FText::FromString(GetClass()->GetPathName()))
152 Вызывает ensureMsgf(ValidationResult != EDataValidationResult::Invalid, TEXT("%s: AssetPasses called after errors were reported"), *GetClass()->GetPathName())
153 Записывает в ValidationResult значение EDataValidationResult::Valid
```

<a id="sym-168602"></a>

## UEditorValidatorBase::AssetMessage

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 156 · function

```
TSharedRef<FTokenizedMessage> UEditorValidatorBase::AssetMessage(const FAssetData & InAssetData,EMessageSeverity::Type InSeverity,const FText & InText)
```

AST · строки 156–173

```
158 Если (InSeverity == EMessageSeverity::Error)
160   Записывает в ValidationResult значение EDataValidationResult::Invalid
162 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity);
163 Если (InAssetData.IsValid())
165   Вызывает Message->AddToken(FAssetDataToken::Create(InAssetData))
167 Если (!InText.IsEmpty())
169   Вызывает Message->AddText(InText)
171 Вызывает AllMessages.Add(Message)
172 Возвращает Message
```

<a id="sym-168603"></a>

## UEditorValidatorBase::AssetMessage

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 175 · function

```
TSharedRef<FTokenizedMessage> UEditorValidatorBase::AssetMessage(EMessageSeverity::Type InSeverity,const FText & InText)
```

Возвращает результат AssetMessage с аргументами FAssetData{}, InSeverity, InText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает AssetMessage(FAssetData{}, InSeverity, InText)
```

<a id="sym-168604"></a>

## UEditorValidatorBase::AddLegacyValidationErrors

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 180 · function

```
void UEditorValidatorBase::AddLegacyValidationErrors(TArray<FText> InErrors)
```

AST · строки 180–183

```
182 Вызывает AllErrors.Append(MoveTemp(InErrors))
```

<a id="sym-168605"></a>

## UEditorValidatorBase::ResetValidationState

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 185 · function

```
void UEditorValidatorBase::ResetValidationState()
```

AST · строки 185–191

```
187 Записывает в ValidationResult значение EDataValidationResult::NotValidated
188 Вызывает AllMessages.Empty()
189 Вызывает AllWarnings.Empty()
190 Вызывает AllErrors.Empty()
```

<a id="sym-168606"></a>

## UEditorValidatorBase::ExtractValidationState

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 193 · function

```
EDataValidationResult UEditorValidatorBase::ExtractValidationState(FDataValidationContext & InOutContext) const
```

AST · строки 193–208

```
195 Перебор — for (const FText& Warning : AllWarnings)
197   Вызывает InOutContext.AddWarning(Warning)
199 Перебор — for (const FText& Error : AllErrors)
201   Вызывает InOutContext.AddError(Error)
203 Перебор — for (const TSharedRef<FTokenizedMessage>& Message : AllMessages)
205   Вызывает InOutContext.AddMessage(Message)
207 Возвращает ValidationResult
```

<a id="sym-168607"></a>

## UEditorValidatorBase::GetAllWarnings

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorBase.cpp, строка 210 · function

```
const TArray<FText> & UEditorValidatorBase::GetAllWarnings() const
```

Границы Ctags · строки 210–213

```
212 Возвращает AllWarnings
```

<a id="sym-168608"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 19 · function

```
void UE::DataValidation::AddAssetValidationMessages(FMessageLog & Log,const FDataValidationContext & ValidationContext)
```

AST · строки 19–34

```
23 Перебор — for (const FDataValidationContext::FIssue& Issue : ValidationContext.GetIssues())
25   Если (Issue.TokenizedMessage.IsValid())
27     Вызывает Log.AddMessage(Issue.TokenizedMessage.ToSharedRef())
29   Иначе
31     Вызывает Log.Message(Issue.Severity, Issue.Message)
```

<a id="sym-168609"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 36 · function

```
void UE::DataValidation::AddAssetValidationMessages(const FAssetData & ForAsset,FMessageLog & Log,const FDataValidationContext & ValidationContext)
```

AST · строки 36–52

```
41 Перебор — for (const FDataValidationContext::FIssue& Issue : ValidationContext.GetIssues())
43   Если (Issue.TokenizedMessage.IsValid())
45     Вызывает Log.AddMessage(Issue.TokenizedMessage.ToSharedRef())
47   Иначе
49     Вызывает AddAssetValidationMessages(ForAsset, Log, Issue.Severity, { Issue.Message })
```

<a id="sym-168610"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 54 · function

```
void UE::DataValidation::AddAssetValidationMessages(const FAssetData & ForAsset,FMessageLog & Log,EMessageSeverity::Type Severity,TConstArrayView<FText> Messages)
```

AST · строки 54–84

```
60 Объявляет — const FString PackageNameString = ForAsset.PackageName.ToString();
61 Перебор — for (const FText& Msg : Messages)
63   Объявляет — const FString AssetLogString = FAssetMsg::GetAssetLogString(*PackageNameString, Msg.ToString());
64   Объявляет — FString BeforeAsset;
65   Объявляет — FString AfterAsset;
66   Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = Log.Message(Severity);
67   Если (AssetLogString.Split(PackageNameString, &BeforeAsset, &AfterAsset))
69     Если (!BeforeAsset.IsEmpty())
71       Вызывает TokenizedMessage->AddToken(FTextToken::Create(FText::FromString(BeforeAsset)))
73     Вызывает TokenizedMessage->AddToken(FAssetDataToken::Create(ForAsset))
74     Если (!AfterAsset.IsEmpty())
76       Вызывает TokenizedMessage->AddToken(FTextToken::Create(FText::FromString(AfterAsset)))
79   Иначе
81     Вызывает TokenizedMessage->AddToken(FTextToken::Create(FText::FromString(AssetLogString)))
```

<a id="sym-168611"></a>

## UE::DataValidation::MakeTimestampedMessageLogPageTitle

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 86 · function

```
FText UE::DataValidation::MakeTimestampedMessageLogPageTitle(const FText & BaseTitle)
```

AST · строки 86–89

```
88 Возвращает MakeTimestampedMessageLogPageTitle(BaseTitle, FDateTime::UtcNow())
```

<a id="sym-168612"></a>

## UE::DataValidation::MakeTimestampedMessageLogPageTitle

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 91 · function

```
FText UE::DataValidation::MakeTimestampedMessageLogPageTitle(const FText & BaseTitle,const FDateTime & UtcTimestamp)
```

AST · строки 91–95

```
93 Объявляет — static const FTextFormat TimestampedPageTitleFmt = NSLOCTEXT("DataValidation", "TimestampedPageTitleFmt", "[{0}]\t{1}");
94 Возвращает FText::Format(TimestampedPageTitleFmt, FText::AsDateTime(UtcTimestamp, EDateTimeStyle::Short, EDateTimeStyle::Default), BaseTitle)
```

<a id="sym-168613"></a>

## UE::DataValidation::ValidationStatsToJsonString

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 97 · function

```
FString UE::DataValidation::ValidationStatsToJsonString(const TMap<FTopLevelAssetPath,FValidatorStatistics> & ValidationStats)
```

AST · строки 97–131

```
99 Объявляет — UE::Json::FDocument JsonDocument(rapidjson::kArrayType);
101 Объявляет — UE::Json::FArray JsonRootArray = JsonDocument.GetArray();
102 Объявляет — UE::Json::FAllocator& JsonAllocator = JsonDocument.GetAllocator();
104 Перебор — for (const TTuple<FTopLevelAssetPath, FValidatorStatistics>& ValidationStatsPair : ValidationStats)
106   Объявляет — UE::Json::FValue ValidationStatsJsonObject(rapidjson::kObjectType);
108   Объявляет — FString ValidatorType = ValidationStatsPair.Key.GetAssetName().ToString();
109   Вызывает ValidatorType.ToLowerInline()
111   Вызывает ValidationStatsJsonObject.AddMember( UE::Json::MakeStringRef(TEXTVIEW("validator_type")), UE::Json::MakeStringValue(ValidatorType, JsonAllocator), JsonAllocator)
116   Вызывает ValidationStatsJsonObject.AddMember( UE::Json::MakeStringRef(TEXTVIEW("total_duration_secs")), ValidationStatsPair.Value.TotalDurationSeconds, JsonAllocator)
121   Вызывает ValidationStatsJsonObject.AddMember( UE::Json::MakeStringRef(TEXTVIEW("assets_validated")), ValidationStatsPair.Value.AssetsValidated, JsonAllocator)
126   Вызывает JsonRootArray.PushBack(MoveTemp(ValidationStatsJsonObject), JsonAllocator)
130 Возвращает UE::Json::WriteCompact(JsonDocument)
```

<a id="sym-168614"></a>

## UE::DataValidation::ValidationStatsToAnalyticEventData

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 133 · function

```
void UE::DataValidation::ValidationStatsToAnalyticEventData(const TMap<FTopLevelAssetPath,FValidatorStatistics> & ValidationStats,TArray<FAnalyticsEventAttribute> & OutEventAttributes)
```

AST · строки 133–138

```
137 Вызывает OutEventAttributes.Emplace(TEXT("Validation_Stats"), FJsonFragment(ValidationStatsToJsonString(ValidationStats)))
```

<a id="sym-168615"></a>

## UE::DataValidation::ValidationStatsToAnalyticEventData

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 141 · function

```
void UE::DataValidation::ValidationStatsToAnalyticEventData(const TMap<FTopLevelAssetPath,FValidatorStatistics> & ValidationStats,FCookStatsManager::AddStatFuncRef AddStat)
```

AST · строки 141–146

```
145 Вызывает AddStat(TEXT("Validation"), FCookStatsManager::CreateKeyValueArray(TEXT("Stats"), ValidationStatsToJsonString(ValidationStats)))
```

<a id="sym-168616"></a>

## UE::DataValidation::FLogMessageGathererImpl::FLogMessageGathererImpl

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 151 · function

```
UE::DataValidation::FLogMessageGathererImpl::FLogMessageGathererImpl()
```

AST · строки 151–168

```
153 Объявляет — TDelegate<TArray<FName>(void)>& DefaultIgnoreCategoriesDelegate = FScopedLogMessageGatherer::GetDefaultIgnoreCategoriesDelegate();
154 Если (DefaultIgnoreCategoriesDelegate.IsBound())
156   Записывает в DefaultIgnoreCategories значение DefaultIgnoreCategoriesDelegate.Execute()
158 Объявляет — TDelegate<TArray<FWildcardString>(void)>& DefaultIgnorePatternsDelegate = FScopedLogMessageGatherer::GetDefaultIgnorePatternsDelegate();
159 Если (DefaultIgnorePatternsDelegate.IsBound())
161   Записывает в DefaultIgnorePatterns значение DefaultIgnorePatternsDelegate.Execute()
164 Записывает в IgnoreCategories значение DefaultIgnoreCategories
165 Записывает в IgnorePatterns значение DefaultIgnorePatterns
167 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-168617"></a>

## UE::DataValidation::FLogMessageGathererImpl::~FLogMessageGathererImpl

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 170 · function

```
UE::DataValidation::FLogMessageGathererImpl::~FLogMessageGathererImpl()
```

Передаёт управление GLog->RemoveOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 170–175

```
174 Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-168618"></a>

## UE::DataValidation::FLogMessageGathererImpl::AddIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 177 · function

```
TTuple<int32,int32> UE::DataValidation::FLogMessageGathererImpl::AddIgnoreCategories(TConstArrayView<FName> NewCategories)
```

AST · строки 177–183

```
179 Объявляет — FScopeLock _(&CS);
180 Объявляет — TTuple<int32, int32> Handle{IgnoreCategories.Num(), IgnoreCategories.Num() + NewCategories.Num()};
181 Вызывает IgnoreCategories.Append(NewCategories)
182 Возвращает Handle
```

<a id="sym-168619"></a>

## UE::DataValidation::FLogMessageGathererImpl::RemoveIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 185 · function

```
void UE::DataValidation::FLogMessageGathererImpl::RemoveIgnoreCategories(TTuple<int32,int32> Range)
```

AST · строки 185–196

```
187 Объявляет — FScopeLock _(&CS);
188 Цикл — for (int32 i=Range.Key; i < Range.Value; ++i)
190   Записывает в IgnoreCategories[i] значение NAME_None
192 Если (Algo::AllOf(IgnoreCategories, UE_PROJECTION_MEMBER(FName, IsNone)))
194   Вызывает IgnoreCategories.Reset()
```

<a id="sym-168620"></a>

## UE::DataValidation::FLogMessageGathererImpl::AddIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 198 · function

```
TTuple<int32,int32> UE::DataValidation::FLogMessageGathererImpl::AddIgnorePatterns(TConstArrayView<FWildcardString> NewPatterns)
```

AST · строки 198–204

```
200 Объявляет — FScopeLock _(&CS);
201 Объявляет — TTuple<int32, int32> Handle{IgnorePatterns.Num(), IgnorePatterns.Num() + NewPatterns.Num()};
202 Вызывает IgnorePatterns.Append(NewPatterns)
203 Возвращает Handle
```

<a id="sym-168621"></a>

## UE::DataValidation::FLogMessageGathererImpl::RemoveIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 206 · function

```
void UE::DataValidation::FLogMessageGathererImpl::RemoveIgnorePatterns(TTuple<int32,int32> Range)
```

AST · строки 206–217

```
208 Объявляет — FScopeLock _(&CS);
209 Цикл — for (int32 i=Range.Key; i < Range.Value; ++i)
211   Записывает в IgnorePatterns[i] значение FWildcardString{}
213 Если (Algo::AllOf(IgnorePatterns, UE_PROJECTION_MEMBER(FWildcardString, IsEmpty)))
215   Вызывает IgnorePatterns.Reset()
```

<a id="sym-168622"></a>

## UE::DataValidation::FLogMessageGathererImpl::CanBeUsedOnMultipleThreads

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 219 · function

```
bool UE::DataValidation::FLogMessageGathererImpl::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–222

```
221 Возвращает true
```

<a id="sym-168623"></a>

## UE::DataValidation::FLogMessageGathererImpl::Serialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 224 · function

```
void UE::DataValidation::FLogMessageGathererImpl::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 224–250

```
226 Если (Verbosity > ELogVerbosity::Warning)
228   Завершает вызов без значения
231 Объявляет — FScopeLock _(&CS);
233 Если (!Category.IsNone() && IgnoreCategories.Contains(Category))
235   Завершает вызов без значения
237 Если (IgnorePatterns.ContainsByPredicate([&V](const FWildcardString& S) { return S.IsEmpty() || S.IsMatch(V); }))
239   Завершает вызов без значения
242 Если (Verbosity == ELogVerbosity::Warning)
244   Вызывает Warnings.Emplace(V)
246 Иначе
248   Вызывает Errors.Emplace(V)
```

<a id="sym-168624"></a>

## UE::DataValidation::FLogMessageGathererImpl::Serialize::__anon58ac3bcf0102

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 237 · function

```
UE::DataValidation::FLogMessageGathererImpl::Serialize::__anon58ac3bcf0102(const FWildcardString& S)
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [&V]
237 Возвращает S.IsEmpty() || S.IsMatch(V)
```

<a id="sym-168625"></a>

## UE::DataValidation::FLogMessageGathererImpl::Stop

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 252 · function

```
void UE::DataValidation::FLogMessageGathererImpl::Stop(TArray<FString> & OutWarnings,TArray<FString> & OutErrors)
```

AST · строки 252–257

```
254 Объявляет — FScopeLock _(&CS);
255 Записывает в OutWarnings значение MoveTemp(Warnings)
256 Записывает в OutErrors значение MoveTemp(Errors)
```

<a id="sym-168626"></a>

## UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 273 · function

```
UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer(bool bEnabled)
```

AST · строки 273–281

```
275 Если (bEnabled)
277   Записывает в Impl значение new FLogMessageGathererImpl
278   Записывает в Previous значение CurrentGatherer
279   Записывает в CurrentGatherer значение this
```

<a id="sym-168627"></a>

## UE::DataValidation::FScopedLogMessageGatherer::~FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 283 · function

```
UE::DataValidation::FScopedLogMessageGatherer::~FScopedLogMessageGatherer()
```

AST · строки 283–290

```
285 Если (Impl)
287   Записывает в CurrentGatherer значение Previous
288   Операция — delete Impl
```

<a id="sym-168628"></a>

## UE::DataValidation::FScopedLogMessageGatherer::Stop

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 292 · function

```
void UE::DataValidation::FScopedLogMessageGatherer::Stop(TArray<FString> & OutWarnings,TArray<FString> & OutErrors)
```

AST · строки 292–298

```
294 Если (Impl)
296   Вызывает Impl->Stop(OutWarnings, OutErrors)
```

<a id="sym-168629"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetCurrentThreadGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 300 · function

```
FScopedLogMessageGatherer * UE::DataValidation::FScopedLogMessageGatherer::GetCurrentThreadGatherer()
```

AST · строки 300–303

```
302 Возвращает CurrentGatherer
```

<a id="sym-168630"></a>

## UE::DataValidation::FScopedLogMessageGatherer::AddIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 305 · function

```
TTuple<int32,int32> UE::DataValidation::FScopedLogMessageGatherer::AddIgnoreCategories(TConstArrayView<FName> NewCategories)
```

Возвращает результат Impl->AddIgnoreCategories с аргументами NewCategories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает Impl->AddIgnoreCategories(NewCategories)
```

<a id="sym-168631"></a>

## UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 310 · function

```
void UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnoreCategories(TTuple<int32,int32> Range)
```

Передаёт управление Impl->RemoveIgnoreCategories с аргументами Range. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает Impl->RemoveIgnoreCategories(Range)
```

<a id="sym-168632"></a>

## UE::DataValidation::FScopedLogMessageGatherer::AddIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 315 · function

```
TTuple<int32,int32> UE::DataValidation::FScopedLogMessageGatherer::AddIgnorePatterns(TConstArrayView<FWildcardString> NewPatterns)
```

Возвращает результат Impl->AddIgnorePatterns с аргументами NewPatterns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает Impl->AddIgnorePatterns(NewPatterns)
```

<a id="sym-168633"></a>

## UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 320 · function

```
void UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnorePatterns(TTuple<int32,int32> Range)
```

Передаёт управление Impl->RemoveIgnorePatterns с аргументами Range. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает Impl->RemoveIgnorePatterns(Range)
```

<a id="sym-168634"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnoreCategoriesDelegate

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 325 · function

```
TDelegate<TArray<FName> (void)> & UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnoreCategoriesDelegate()
```

Границы Ctags · строки 325–329

```
327 Объявляет — static TDelegate<TArray<FName>(void)> Delegate;
328 Возвращает Delegate
```

<a id="sym-168635"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnorePatternsDelegate

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 331 · function

```
TDelegate<TArray<FWildcardString> (void)> & UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnorePatternsDelegate()
```

Границы Ctags · строки 331–335

```
333 Объявляет — static TDelegate<TArray<FWildcardString>(void)> Delegate;
334 Возвращает Delegate
```

<a id="sym-168636"></a>

## UE::DataValidation::FScopedIgnoreLogMessages::FScopedIgnoreLogMessages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 337 · function

```
UE::DataValidation::FScopedIgnoreLogMessages::FScopedIgnoreLogMessages(TConstArrayView<FWildcardString> Patterns,TConstArrayView<FName> Categories)
```

AST · строки 337–344

```
339 Если (FScopedLogMessageGatherer* Gatherer = FScopedLogMessageGatherer::GetCurrentThreadGatherer())
341   Записывает в CategoriesRange значение Gatherer->AddIgnoreCategories(Categories)
342   Записывает в PatternsRange значение Gatherer->AddIgnorePatterns(Patterns)
```

<a id="sym-168637"></a>

## UE::DataValidation::FScopedIgnoreLogMessages::~FScopedIgnoreLogMessages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorHelpers.cpp, строка 346 · function

```
UE::DataValidation::FScopedIgnoreLogMessages::~FScopedIgnoreLogMessages()
```

AST · строки 346–353

```
348 Если (FScopedLogMessageGatherer* Gatherer = FScopedLogMessageGatherer::GetCurrentThreadGatherer())
350   Вызывает Gatherer->RemoveIgnoreCategories(CategoriesRange)
351   Вызывает Gatherer->RemoveIgnorePatterns(PatternsRange)
```

<a id="sym-168638"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(LogContentValidation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-168639"></a>

## UE::DataValidation::LogLoadingAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 67 · function

```
void UE::DataValidation::LogLoadingAsset(const FAssetData & AssetData,bool bUnloadAssetsLoadedForValidation)
```

AST · строки 67–71

```
69 Вызывает UE_LOGFMT(LogContentValidation, Log, "Loading asset {Asset} for validation. After the validation we will {Action}unload it", ("Asset", AssetData.ToSoftObjectPath()), ("Action", bUnloadAssetsLoadedForValidation ? TEXT("") : TEXT("not ")))
```

<a id="sym-168640"></a>

## UE::DataValidation::FValidationAssetRange::FValidationAssetRange

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 81 · function

```
UE::DataValidation::FValidationAssetRange::FValidationAssetRange(const TSet<FAssetData> & InAllAssets,const FValidateAssetsSettings & InSettings,TFunctionRef<bool (const FAssetData & Data)> InShouldSkipAsset,TFunction<void ()> InOnAssetsLoaded)
```

AST · строки 81–118

```
83 Инициализирует — : OnAssetsLoaded(InOnAssetsLoaded) , BatchSize(FMath::Max(1, AssetValidationBatchSize)) , bPreloadAssets(bEnablePreloadingAssets && !InSettings.bCaptureAssetLoadLogs)
87 Вызывает Assets.Reserve(FMath::Clamp(InAllAssets.Num(), 0, InSettings.MaxAssetsToValidate))
88 Перебор — for (const FAssetData& Data : InAllAssets)
90   Если (Assets.Num() >= InSettings.MaxAssetsToValidate)
92     Выходит из ближайшего цикла или switch — break;
95   Вызывает ensure(Data.IsValid())
97   Объявляет — bool bAlreadyLoaded = Data.FastGetAsset(false) != nullptr;
99   Если (InShouldSkipAsset(Data) || (!InSettings.bLoadAssetsForValidation && !bAlreadyLoaded))
101     Операция — ++NumSkipped
102     Переходит к следующей итерации — continue;
105   Вызывает Assets.Add({ &Data, bAlreadyLoaded })
109 Если (bPreloadAssets)
111   Объявляет — int32 NumBatches = FMath::CeilToInt32(static_cast<float>(Assets.Num()) / BatchSize);
112   Объявляет — int32 InitialPreloads = FMath::Clamp(MaxAssetBatchPreloads, 1, NumBatches);
113   Цикл — for (int32 i = 0; i < InitialPreloads; ++i)
115     Вызывает StartNextPreloadBatch()
```

<a id="sym-168641"></a>

## UE::DataValidation::FValidationAssetRange::~FValidationAssetRange

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 120 · function

```
UE::DataValidation::FValidationAssetRange::~FValidationAssetRange()
```

AST · строки 120–129

```
123 Перебор — for (const TArray<int32>& Batch : BatchRequestIds)
125   Вызывает FlushAsyncLoading(Batch)
128 Вызывает UnloadTrackedPackages()
```

<a id="sym-168642"></a>

## UE::DataValidation::FValidationAssetRange::GetNumSkipped

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 131 · function

```
int32 UE::DataValidation::FValidationAssetRange::GetNumSkipped() const
```

AST · строки 131–131

```
131 Возвращает NumSkipped
```

<a id="sym-168643"></a>

## UE::DataValidation::FValidationAssetRange::TrackPackageForUnload

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 133 · function

```
void UE::DataValidation::FValidationAssetRange::TrackPackageForUnload(UPackage * Package)
```

AST · строки 133–139

```
135 Если (Package)
137   Вызывает PackagesToUnload.Emplace(Package)
```

<a id="sym-168644"></a>

## UE::DataValidation::FValidationAssetRange::FIterator::operator *

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 146 · function

```
FAssetToValidate UE::DataValidation::FValidationAssetRange::FIterator::operator *() const
```

Возвращает результат индексирования Owner.Assets значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Owner.Assets.

AST · строки 146–146

```
146 Возвращает Owner.Assets[Index]
```

<a id="sym-168645"></a>

## UE::DataValidation::FValidationAssetRange::FIterator::operator ++

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 148 · function

```
FIterator & UE::DataValidation::FValidationAssetRange::FIterator::operator ++()
```

Границы Ctags · строки 148–153

```
150 Операция — ++Index
151 Вызывает Owner.OnAssetConsumed()
152 Возвращает *this
```

<a id="sym-168646"></a>

## UE::DataValidation::FValidationAssetRange::FIterator::operator !=

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 155 · function

```
bool UE::DataValidation::FValidationAssetRange::FIterator::operator !=(const FIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 155–155

```
155 Возвращает Index != Other.Index
```

<a id="sym-168647"></a>

## UE::DataValidation::FValidationAssetRange::begin

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 158 · function

```
FIterator UE::DataValidation::FValidationAssetRange::begin()
```

AST · строки 158–166

```
160 Вызывает ensureMsgf(!bBeginCalled, TEXT("FValidationAssetRange does not support multiple iterations"))
161 Записывает в bBeginCalled значение true
163 Вызывает EnsureCurrentBatchReady()
165 Возвращает { *this, 0 }
```

<a id="sym-168648"></a>

## UE::DataValidation::FValidationAssetRange::end

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 168 · function

```
FIterator UE::DataValidation::FValidationAssetRange::end()
```

AST · строки 168–168

```
168 Возвращает { *this, Assets.Num() }
```

<a id="sym-168649"></a>

## UE::DataValidation::FValidationAssetRange::UnloadTrackedPackages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 171 · function

```
void UE::DataValidation::FValidationAssetRange::UnloadTrackedPackages()
```

AST · строки 171–186

```
173 Если (PackagesToUnload.IsEmpty())
175   Завершает вызов без значения
178 Объявляет — TArray<UPackage*> LocalPackages;
179 Вызывает CopyFromWeakArray(LocalPackages, PackagesToUnload)
180 Вызывает UPackageTools::UnloadPackages(LocalPackages)
185 Вызывает PackagesToUnload.RemoveAll([](const TWeakObjectPtr<UPackage>& Ptr) { return !Ptr.IsValid(); })
```

<a id="sym-168650"></a>

## UE::DataValidation::FValidationAssetRange::UnloadTrackedPackages::__anon574784eb0102

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 185 · function

```
UE::DataValidation::FValidationAssetRange::UnloadTrackedPackages::__anon574784eb0102(const TWeakObjectPtr<UPackage>& Ptr)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает !Ptr.IsValid()
```

<a id="sym-168651"></a>

## UE::DataValidation::FValidationAssetRange::StartNextPreloadBatch

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 188 · function

```
void UE::DataValidation::FValidationAssetRange::StartNextPreloadBatch()
```

AST · строки 188–210

```
190 Объявляет — TArray<int32> RequestIds;
191 Вызывает RequestIds.Reserve(BatchSize)
192 Цикл с условием — while (PrefetchIdx < Assets.Num() && RequestIds.Num() < BatchSize)
194   Объявляет — const FAssetToValidate& Asset = Assets[PrefetchIdx++];
195   Если (Asset.bWasAlreadyLoaded)
197     Переходит к следующей итерации — continue;
200   Объявляет — int32 RequestId = LoadPackageAsync(Asset.Data->PackageName.ToString());
201   Вызывает RequestIds.Add(RequestId)
204 Если (RequestIds.IsEmpty())
206   Завершает вызов без значения
209 Вызывает BatchRequestIds.Add(MoveTemp(RequestIds))
```

<a id="sym-168652"></a>

## UE::DataValidation::FValidationAssetRange::EnsureCurrentBatchReady

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 212 · function

```
void UE::DataValidation::FValidationAssetRange::EnsureCurrentBatchReady()
```

AST · строки 212–225

```
214 Если (!bPreloadAssets || bWaitedForCurrentBatch)
216   Завершает вызов без значения
219 Если (CurrentBatch < BatchRequestIds.Num())
221   Вызывает FlushAsyncLoading(BatchRequestIds[CurrentBatch])
222   Вызывает OnAssetsLoaded()
223   Записывает в bWaitedForCurrentBatch значение true
```

<a id="sym-168653"></a>

## UE::DataValidation::FValidationAssetRange::OnAssetConsumed

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 227 · function

```
void UE::DataValidation::FValidationAssetRange::OnAssetConsumed()
```

AST · строки 227–246

```
229 Если (++AssetsConsumedInBatch < BatchSize)
231   Завершает вызов без значения
234 Если (bPreloadAssets)
236   Операция — ++CurrentBatch
237   Записывает в bWaitedForCurrentBatch значение false
240   Вызывает StartNextPreloadBatch()
241   Вызывает EnsureCurrentBatchReady()
244 Вызывает UnloadTrackedPackages()
245 Записывает в AssetsConsumedInBatch значение 0
```

<a id="sym-168654"></a>

## FValidateAssetsSettings::FValidateAssetsSettings

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 263 · function

```
FValidateAssetsSettings::FValidateAssetsSettings()
```

AST · строки 263–268

```
264 Инициализирует — : ShowMessageLogSeverity(EMessageSeverity::Warning) , MessageLogName(UE::DataValidation::MessageLogName) , MessageLogPageTitle(LOCTEXT("DataValidation.MessagePageTitle", "Data Validation"))
267 Пустое тело функции.
```

<a id="sym-168655"></a>

## FValidateAssetsSettings::~FValidateAssetsSettings

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 270 · function

```
FValidateAssetsSettings::~FValidateAssetsSettings()
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-168656"></a>

## UDataValidationSettings::UDataValidationSettings

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 274 · function

```
UDataValidationSettings::UDataValidationSettings()
```

AST · строки 274–277

```
275 Пустое тело функции.
```

<a id="sym-168657"></a>

## FScopedDisableValidateOnSave::FScopedDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 279 · function

```
FScopedDisableValidateOnSave::FScopedDisableValidateOnSave()
```

AST · строки 279–286

```
280 Инициализирует — : EditorValidationSubsystem(GEditor ? GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>() : nullptr)
282 Если (EditorValidationSubsystem)
284   Вызывает EditorValidationSubsystem->PushDisableValidateOnSave()
```

<a id="sym-168658"></a>

## FScopedDisableValidateOnSave::~FScopedDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 288 · function

```
FScopedDisableValidateOnSave::~FScopedDisableValidateOnSave()
```

AST · строки 288–294

```
290 Если (EditorValidationSubsystem)
292   Вызывает EditorValidationSubsystem->PopDisableValidateOnSave()
```

<a id="sym-168659"></a>

## UEditorValidatorSubsystem::UEditorValidatorSubsystem

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 296 · function

```
UEditorValidatorSubsystem::UEditorValidatorSubsystem()
```

AST · строки 296–300

```
297 Инициализирует — : UEditorSubsystem()
299 Записывает в bAllowBlueprintValidators значение true
```

<a id="sym-168660"></a>

## UEditorValidatorSubsystem::ShouldCreateSubsystem

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 302 · function

```
bool UEditorValidatorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 302–318

```
304 Если (GetClass() == UEditorValidatorSubsystem::StaticClass())
306   Объявляет — TArray<UClass*> ChildClasses;
307   Вызывает GetDerivedClasses(UEditorValidatorSubsystem::StaticClass(), ChildClasses, true)
308   Перебор — for (UClass* Child : ChildClasses)
310     Если (Child->GetDefaultObject<UEditorSubsystem>()->ShouldCreateSubsystem(Outer))
313       Возвращает false
317 Возвращает true
```

<a id="sym-168661"></a>

## UEditorValidatorSubsystem::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 320 · function

```
void UEditorValidatorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 320–340

```
323 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UEditorValidatorSubsystem::RegisterNativeValidators)
326 Если (IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); AssetRegistry.IsLoadingAssets())
330   Вызывает AssetRegistry.OnFilesLoaded().AddUObject(this, &UEditorValidatorSubsystem::RegisterBlueprintValidators)
332 Иначе
334   Вызывает RegisterBlueprintValidators()
338 Вызывает ISourceControlModule::Get().RegisterPreSubmitChangelistValidationEx(FSourceControlPreSubmitChangelistValidationExDelegate::CreateUObject(this, &UEditorValidatorSubsystem::ValidateChangelistPreSubmit))
339 Вызывает ISourceControlModule::Get().RegisterPreSubmitFilesValidationEx(FSourceControlPreSubmitFilesValidationExDelegate::CreateUObject(this, &UEditorValidatorSubsystem::ValidateFilesPreSubmit))
```

<a id="sym-168662"></a>

## UEditorValidatorSubsystem::ShouldValidateAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 342 · function

```
bool UEditorValidatorSubsystem::ShouldValidateAsset(const FAssetData & Asset,const FValidateAssetsSettings & Settings,FDataValidationContext & InContext) const
```

AST · строки 342–371

```
347 Если (Asset.HasAnyPackageFlags(PKG_Cooked))
349   Возвращает false
352 Объявляет — FNameBuilder AssetPackageNameBuilder(Asset.PackageName);
353 Объявляет — FStringView AssetPackageNameView = AssetPackageNameBuilder.ToView();
355 Если (FPackageName::IsTempPackage(AssetPackageNameView))
357   Возвращает false
360 Если (FPackageName::IsVersePackage(AssetPackageNameView))
362   Возвращает false
365 Если (Settings.bSkipExcludedDirectories && IsPathExcludedFromValidation(AssetPackageNameView))
367   Возвращает false
370 Возвращает true
```

<a id="sym-168663"></a>

## UEditorValidatorSubsystem::RegisterNativeValidators

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 373 · function

```
void UEditorValidatorSubsystem::RegisterNativeValidators()
```

AST · строки 373–401

```
375 Вызывает ensureAlwaysMsgf(!bHasRegisteredNativeValidators, TEXT("Native validators have already been registered!"))
376 Если (bHasRegisteredNativeValidators)
378   Завершает вызов без значения
381 Объявляет — TArray<UClass*> ValidatorClasses;
382 Вызывает GetDerivedClasses(UEditorValidatorBase::StaticClass(), ValidatorClasses)
384 Перебор — for (UClass* ValidatorClass : ValidatorClasses)
388   Если (!ValidatorClass->HasAllClassFlags(CLASS_Abstract) && !Validators.Contains(ValidatorClass->GetClassPathName()) && FPackageName::IsScriptPackage(FNameBuilder(ValidatorClass->GetPackage()->GetFName())))
391     Объявляет — UEditorValidatorBase* Validator = NewObject<UEditorValidatorBase>(GetTransientPackage(), ValidatorClass);
392     Вызывает UE_LOGFMT(LogContentValidation, Log, "Adding native validator {ValidatorClass}", FTopLevelAssetPath(ValidatorClass))
393     Вызывает AddValidator_Internal(Validator)
398 Вызывает FModuleManager::Get().OnModulesChanged().AddUObject(this, &UEditorValidatorSubsystem::OnNativeModulesChanged)
400 Записывает в bHasRegisteredNativeValidators значение true
```

<a id="sym-168664"></a>

## UEditorValidatorSubsystem::RegisterBlueprintValidators

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 403 · function

```
void UEditorValidatorSubsystem::RegisterBlueprintValidators()
```

AST · строки 403–437

```
405 Вызывает ensureAlwaysMsgf(!bHasRegisteredBlueprintValidators, TEXT("Blueprint validators have already been registered!"))
406 Если (bHasRegisteredBlueprintValidators)
408   Завершает вызов без значения
411 Если (bAllowBlueprintValidators)
413   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
416   Объявляет — TSet<FTopLevelAssetPath> ValidatorClasses;
417   Вызывает AssetRegistry.GetDerivedClassNames({ UEditorValidatorBase::StaticClass()->GetClassPathName() }, {}, ValidatorClasses)
419   Перебор — for (const FTopLevelAssetPath& ValidatorClass : ValidatorClasses)
423     Если (!Validators.Contains(ValidatorClass) && !FPackageName::IsScriptPackage(FNameBuilder(ValidatorClass.GetPackageName())))
425       Вызывает UE_LOGFMT(LogContentValidation, Log, "Adding blueprint validator {ValidatorClass}", FTopLevelAssetPath(ValidatorClass))
426       Вызывает AddValidator_Internal(ValidatorClass)
432   Вызывает AssetRegistry.OnAssetsAdded().AddUObject(this, &UEditorValidatorSubsystem::OnAssetsAdded)
433   Вызывает AssetRegistry.OnAssetsRemoved().AddUObject(this, &UEditorValidatorSubsystem::OnAssetsRemoved)
436 Записывает в bHasRegisteredBlueprintValidators значение true
```

<a id="sym-168665"></a>

## UEditorValidatorSubsystem::Deinitialize

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 439 · function

```
void UEditorValidatorSubsystem::Deinitialize()
```

AST · строки 439–448

```
441 Вызывает CleanupValidators()
444 Вызывает ISourceControlModule::Get().UnregisterPreSubmitFilesValidation()
445 Вызывает ISourceControlModule::Get().UnregisterPreSubmitChangelistValidation()
447 Вызывает Super::Deinitialize()
```

<a id="sym-168666"></a>

## UEditorValidatorSubsystem::PushDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 450 · function

```
void UEditorValidatorSubsystem::PushDisableValidateOnSave()
```

AST · строки 450–454

```
452 Вызывает checkf(DisableValidateOnSaveCount < std::numeric_limits<decltype(DisableValidateOnSaveCount)>::max(), TEXT("PushDisableValidateOnSave overflow!"))
453 Операция — ++DisableValidateOnSaveCount
```

<a id="sym-168667"></a>

## UEditorValidatorSubsystem::PopDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 456 · function

```
void UEditorValidatorSubsystem::PopDisableValidateOnSave()
```

AST · строки 456–460

```
458 Вызывает checkf(DisableValidateOnSaveCount > 0, TEXT("PopDisableValidateOnSave underflow!"))
459 Операция — --DisableValidateOnSaveCount
```

<a id="sym-168668"></a>

## UEditorValidatorSubsystem::ShouldValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 462 · function

```
bool UEditorValidatorSubsystem::ShouldValidateOnSave(bool bProceduralSave) const
```

AST · строки 462–478

```
465 Если (DisableValidateOnSaveCount > 0 || !GetDefault<UDataValidationSettings>()->bValidateOnSave)
467   Возвращает false
472 Если (bProceduralSave || GEditor->IsAutosaving(EPackageAutoSaveType::Any))
474   Возвращает false
477 Возвращает true
```

<a id="sym-168669"></a>

## UEditorValidatorSubsystem::AddValidator

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 480 · function

```
void UEditorValidatorSubsystem::AddValidator(UEditorValidatorBase * InValidator)
```

AST · строки 480–487

```
482 Если (InValidator)
484   Вызывает UE_LOGFMT(LogContentValidation, Log, "Explicitly adding custom validator {ValidatorClass}", FTopLevelAssetPath(InValidator->GetClass()))
485   Вызывает AddValidator_Internal(InValidator)
```

<a id="sym-168670"></a>

## UEditorValidatorSubsystem::AddValidator

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 489 · function

```
void UEditorValidatorSubsystem::AddValidator(const FTopLevelAssetPath & InValidatorClass)
```

AST · строки 489–493

```
491 Вызывает UE_LOGFMT(LogContentValidation, Log, "Explicitly adding custom validator {ValidatorClass}", InValidatorClass)
492 Вызывает AddValidator_Internal(InValidatorClass)
```

<a id="sym-168671"></a>

## UEditorValidatorSubsystem::RemoveValidator

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 495 · function

```
void UEditorValidatorSubsystem::RemoveValidator(UEditorValidatorBase * InValidator)
```

AST · строки 495–502

```
497 Если (InValidator)
499   Вызывает UE_LOGFMT(LogContentValidation, Log, "Explicitly removing custom validator {ValidatorClass}", FTopLevelAssetPath(InValidator->GetClass()))
500   Вызывает RemoveValidator_Internal(InValidator)
```

<a id="sym-168672"></a>

## UEditorValidatorSubsystem::RemoveValidator

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 504 · function

```
void UEditorValidatorSubsystem::RemoveValidator(const FTopLevelAssetPath & InValidatorClass)
```

AST · строки 504–508

```
506 Вызывает UE_LOGFMT(LogContentValidation, Log, "Explicitly removing custom validator {ValidatorClass}", InValidatorClass)
507 Вызывает RemoveValidator_Internal(InValidatorClass)
```

<a id="sym-168673"></a>

## UEditorValidatorSubsystem::AddValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 510 · function

```
void UEditorValidatorSubsystem::AddValidator_Internal(UEditorValidatorBase * InValidator)
```

AST · строки 510–518

```
512 Если (InValidator)
514   Объявляет — const FTopLevelAssetPath ValidatorClass = InValidator->GetClass()->GetClassPathName();
515   Вызывает Validators.Add(ValidatorClass, InValidator)
516   Вызывает ValidatorClassesPendingLoad.Remove(ValidatorClass)
```

<a id="sym-168674"></a>

## UEditorValidatorSubsystem::AddValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 520 · function

```
void UEditorValidatorSubsystem::AddValidator_Internal(FTopLevelAssetPath InValidatorClass)
```

AST · строки 520–527

```
522 Если (InValidatorClass.IsValid())
524   Вызывает Validators.Add(InValidatorClass, nullptr)
525   Вызывает ValidatorClassesPendingLoad.Add(InValidatorClass)
```

<a id="sym-168675"></a>

## UEditorValidatorSubsystem::RemoveValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 529 · function

```
void UEditorValidatorSubsystem::RemoveValidator_Internal(UEditorValidatorBase * InValidator)
```

AST · строки 529–535

```
531 Если (InValidator)
533   Вызывает RemoveValidator(InValidator->GetClass()->GetClassPathName())
```

<a id="sym-168676"></a>

## UEditorValidatorSubsystem::RemoveValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 537 · function

```
void UEditorValidatorSubsystem::RemoveValidator_Internal(FTopLevelAssetPath InValidatorClass)
```

AST · строки 537–544

```
539 Если (InValidatorClass.IsValid())
541   Вызывает Validators.Remove(InValidatorClass)
542   Вызывает ValidatorClassesPendingLoad.Remove(InValidatorClass)
```

<a id="sym-168677"></a>

## UEditorValidatorSubsystem::CleanupValidators

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 546 · function

```
void UEditorValidatorSubsystem::CleanupValidators()
```

AST · строки 546–552

```
548 Вызывает Validators.Empty()
549 Вызывает ValidatorClassesPendingLoad.Empty()
550 Вызывает NativeModulesPendingLoad.Empty()
551 Вызывает NativeModulesPendingUnload.Empty()
```

<a id="sym-168678"></a>

## UEditorValidatorSubsystem::ForEachEnabledValidator

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 554 · function

```
void UEditorValidatorSubsystem::ForEachEnabledValidator(TFunctionRef<bool (UEditorValidatorBase * Validator)> Callback) const
```

AST · строки 554–569

```
556 Вызывает UpdateValidators()
558 Перебор — for (const TPair<FTopLevelAssetPath, TObjectPtr<UEditorValidatorBase>>& ValidatorPair : Validators)
560   Если (UEditorValidatorBase* Validator = ValidatorPair.Value; Validator && Validator->IsEnabled())
563     Если (!Callback(Validator))
565       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-168679"></a>

## UEditorValidatorSubsystem::IsObjectValid

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 571 · function

```
EDataValidationResult UEditorValidatorSubsystem::IsObjectValid(UObject * InObject,TArray<FText> & ValidationErrors,TArray<FText> & ValidationWarnings,const EDataValidationUsecase InValidationUsecase) const
```

AST · строки 571–581

```
577 Объявляет — FDataValidationContext Context(false, InValidationUsecase, {});
578 Объявляет — EDataValidationResult Result = IsObjectValidWithContext(InObject, Context);
579 Вызывает Context.SplitIssues(ValidationWarnings, ValidationErrors)
580 Возвращает Result
```

<a id="sym-168680"></a>

## UEditorValidatorSubsystem::IsAssetValid

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 583 · function

```
EDataValidationResult UEditorValidatorSubsystem::IsAssetValid(const FAssetData & AssetData,TArray<FText> & ValidationErrors,TArray<FText> & ValidationWarnings,const EDataValidationUsecase InValidationUsecase) const
```

AST · строки 583–603

```
589 Если (AssetData.IsValid())
591   Объявляет — UObject* Obj = AssetData.GetAsset({ ULevel::LoadAllExternalObjectsTag });
592   Если (Obj)
594     Объявляет — FDataValidationContext Context(false, InValidationUsecase, {});
595     Объявляет — EDataValidationResult Result = ValidateObjectInternal(AssetData, Obj, Context);
596     Вызывает Context.SplitIssues(ValidationWarnings, ValidationErrors)
597     Возвращает Result
599   Возвращает EDataValidationResult::NotValidated
602 Возвращает EDataValidationResult::Invalid
```

<a id="sym-168681"></a>

## UEditorValidatorSubsystem::IsObjectValidWithContext

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 605 · function

```
EDataValidationResult UEditorValidatorSubsystem::IsObjectValidWithContext(UObject * InObject,FDataValidationContext & InContext) const
```

AST · строки 605–626

```
609 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
611 Если (ensure(InObject))
613   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
615   Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(InObject), true);
616   Если (!AssetData.IsValid())
619     Записывает в AssetData значение FAssetData(InObject)
622   Возвращает ValidateObjectInternal(AssetData, InObject, InContext)
625 Возвращает Result
```

<a id="sym-168682"></a>

## UEditorValidatorSubsystem::IsAssetValidWithContext

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 628 · function

```
EDataValidationResult UEditorValidatorSubsystem::IsAssetValidWithContext(const FAssetData & AssetData,FDataValidationContext & InContext) const
```

AST · строки 628–643

```
632 Если (AssetData.IsValid())
634   Объявляет — UObject* Obj = AssetData.GetAsset({ ULevel::LoadAllExternalObjectsTag });
635   Если (Obj)
637     Возвращает ValidateObjectInternal(AssetData, Obj, InContext)
639   Возвращает EDataValidationResult::NotValidated
642 Возвращает EDataValidationResult::Invalid
```

<a id="sym-168683"></a>

## UEditorValidatorSubsystem::ValidateObjectInternal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 645 · function

```
EDataValidationResult UEditorValidatorSubsystem::ValidateObjectInternal(const FAssetData & InAssetData,UObject * InObject,FDataValidationContext & InContext,TMap<FTopLevelAssetPath,FValidatorStatistics> * ValidatorStatistics) const
```

AST · строки 645–697

```
651 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
652 Вызывает UE_LOG_CONTEXT("AssetBeingValidated", InAssetData.GetSoftObjectPath())
654 Если (ensure(InObject) && ensure(InAssetData.IsValid()))
657   Записывает в Result значение const_cast<const UObject*>(InObject)->IsDataValid(InContext)
660   Если (Result == EDataValidationResult::Invalid)
662     Возвращает Result
665   Вызывает ForEachEnabledValidator([InObject, &InAssetData, &InContext, &Result, ValidatorStatistics](UEditorValidatorBase* Validator) { UE_LOGF(LogContentValidation, Verbose, "Validating '%ls' with '%ls'...", *InObject->GetPathName(), *Validator->GetClass()->GetName()); GInitRunaway(); // Reset runaway counter, as ValidateLoadedAsset may be implemented in a BP and could overflow the runaway count due to being called in a loop EDataValidationResult NewResult = EDataValidationResult::NotValidated; if (ValidatorStatistics) { double ValidationDuration = 0.0; { FScopedDurationTimer ValidationTimer(ValidationDuration); NewResult = Validator->ValidateLoadedAsset(InAssetData, InObject, InContext); } FValidatorStatistics& ThisValidatorStats = ValidatorStatistics->FindOrAdd(Validator->GetClass()->GetClassPathName()); if (NewResult != EDataValidationResult::NotValidated) { ThisValidatorStats.AssetsValidated++; } ThisValidatorStats.TotalDurationSeconds += ValidationDuration; } else { NewResult = Validator->ValidateLoadedAsset(InAssetData, InObject, InContext); } Result = CombineDataValidationResults(Result, NewResult); return true; })
696 Возвращает Result
```

<a id="sym-168684"></a>

## UEditorValidatorSubsystem::ValidateObjectInternal::__anon574784eb0202

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 666 · function

```
UEditorValidatorSubsystem::ValidateObjectInternal::__anon574784eb0202(UEditorValidatorBase* Validator)
```

Лямбда AST · строки 666–693

```
665 Захват лямбды — [InObject, &InAssetData, &InContext, &Result, ValidatorStatistics]
667 Вызывает UE_LOGF(LogContentValidation, Verbose, "Validating '%ls' with '%ls'...", *InObject->GetPathName(), *Validator->GetClass()->GetName())
668 Вызывает GInitRunaway()
670 Объявляет — EDataValidationResult NewResult = EDataValidationResult::NotValidated;
671 Если (ValidatorStatistics)
673   Объявляет — double ValidationDuration = 0.0;
675   Объявляет — FScopedDurationTimer ValidationTimer(ValidationDuration);
676   Записывает в NewResult значение Validator->ValidateLoadedAsset(InAssetData, InObject, InContext)
679   Объявляет — FValidatorStatistics& ThisValidatorStats = ValidatorStatistics->FindOrAdd(Validator->GetClass()->GetClassPathName());
680   Если (NewResult != EDataValidationResult::NotValidated)
682     Операция — ThisValidatorStats.AssetsValidated++
684   Обновляет ThisValidatorStats.TotalDurationSeconds операцией += с ValidationDuration
686 Иначе
688   Записывает в NewResult значение Validator->ValidateLoadedAsset(InAssetData, InObject, InContext)
690 Записывает в Result значение CombineDataValidationResults(Result, NewResult)
692 Возвращает true
```

<a id="sym-168685"></a>

## UEditorValidatorSubsystem::ValidateAssetsWithSettings

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 699 · function

```
int32 UEditorValidatorSubsystem::ValidateAssetsWithSettings(const TArray<FAssetData> & AssetDataList,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

AST с фрагментами · строки 699–736

```
704 Объявляет — const double StartTime = FPlatformTime::Seconds();
705 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
706 Объявляет — UE::Telemetry::DataValidation::FValidateAssets Telemetry(InSettings);
708 Операция — ON_SCOPE_EXIT { Telemetry.SetResults(Result, OutResults)
711 Записывает в Telemetry.Duration значение FPlatformTime::Seconds() - StartTime
712 Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
```

<a id="sym-168686"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 738 · function

```
EDataValidationResult UEditorValidatorSubsystem::ValidateAssetsInternal(FMessageLog & DataValidationLog,TSet<FAssetData> AssetDataList,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

AST · строки 738–1117

```
744 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
747 Объявляет — FScopedSlowTask SlowTask(AssetDataList.Num(), LOCTEXT("DataValidation.ValidateAssetsTask", "Validating Assets"));
748 Если (!InSettings.bSilent)
750   Вызывает SlowTask.MakeDialog()
753 Вызывает UE_LOGF(LogContentValidation, Log, "Enabled validators:")
754 Вызывает ForEachEnabledValidator([](UEditorValidatorBase* Validator) { UE_LOGF(LogContentValidation, Log, "\t%ls", *Validator->GetClass()->GetClassPathName().ToString()); return true; })
762 Если (FEditorDelegates::OnPreAssetValidation.IsBound())
764   Вызывает FEditorDelegates::OnPreAssetValidation.Broadcast()
768 Объявляет — TMap<FAssetData, TArray<FAssetData>> AssetsToExternalObjects;
769 Цикл — for (auto It = AssetDataList.CreateIterator(); It; ++It)
771   Если (It->GetOptionalOuterPathName().IsNone())
774     Переходит к следующей итерации — continue;
777   Объявляет — FAssetData OuterAsset = AssetRegistry.GetAssetByObjectPath(It->ToSoftObjectPath().GetWithoutSubPath(), true);
778   Если (!OuterAsset.IsValid())
781     Вызывает It.RemoveCurrent()
782     Переходит к следующей итерации — continue;
787   Если (UWorld* AssetWorld = Cast<UWorld>(OuterAsset.FastGetAsset(false)))
789     Если ( AssetWorld->PersistentLevel && AssetWorld->PersistentLevel->OwningWorld != nullptr && AssetWorld->PersistentLevel->OwningWorld != AssetWorld)
793       Записывает в OuterAsset значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetWorld->PersistentLevel->OwningWorld), true)
796   Вызывает AssetsToExternalObjects.FindOrAdd(OuterAsset).Add(*It)
797   Вызывает It.RemoveCurrent()
802 Объявляет — FDataValidationContext ValidationContext(false, InSettings.ValidationUsecase, {}, InSettings.MessageLogName);
803 Записывает в OutResults.NumExternalObjects значение 0
804 Цикл — for (auto It = AssetsToExternalObjects.CreateIterator(); It; ++It)
806   Объявляет — const TPair<FAssetData, TArray<FAssetData>>& Pair = *It;
807   Если (ShouldValidateAsset(Pair.Key, InSettings, ValidationContext))
809     Вызывает AssetDataList.Add(Pair.Key)
810     Обновляет OutResults.NumExternalObjects операцией += с Pair.Value.Num()
812   Иначе
814     Вызывает UE_LOGF(LogContentValidation, Display, "Package %ls (owner of some external objects) being skipped for validation.", *WriteToString<256>(Pair.Key.PackageName))
816     Вызывает It.RemoveCurrent()
819 Вызывает UE::DataValidation::AddAssetValidationMessages(DataValidationLog, ValidationContext)
820 Вызывает DataValidationLog.Flush()
824 Вызывает WaitForAssetCompilationIfNecessary(InSettings.ValidationUsecase, !InSettings.bSilent)
826 Записывает в OutResults.NumRequested значение AssetDataList.Num()
828 Вызывает UE_LOGF(LogContentValidation, Display, "Starting to validate %d assets (%d associated objects such as actors)", OutResults.NumRequested, OutResults.NumExternalObjects)
832 Вызывает UE_LOGFMT_LOC(LogContentValidation, Log, "DataValidation.PreValidateStats.Preface", "Additional assets added for validation by {ValidatorCount} validators:", ("ValidatorCount", OutResults.ValidatorStatistics.Num()))
834 Перебор — for (const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair : OutResults.ValidatorStatistics)
836   Вызывает UE_LOGFMT(LogContentValidation, Log, "  {Validator} : {AssetsAddedForValidation}", ("Validator", Pair.Key), ("AssetsAddedForValidation", Pair.Value.AssetsAddedForValidation))
840 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
842 Объявляет — const bool bLoadExternalObjects = InSettings.bLoadExternalObjectsForValidation && InSettings.bLoadAssetsForValidation;
844 Объявляет — auto ShouldSkipAsset = [&InSettings, this](const FAssetData& Data) -> bool { if (Data.HasAnyPackageFlags(PKG_Cooked)) { return true; } if (InSettings.bSkipExcludedDirectories && IsPathExcludedFromValidation(Data.PackageName.ToString())) { return true; } return false; };
859 Объявляет — auto OnAssetsLoaded = [&InSettings, this]() { WaitForAssetCompilationIfNecessary(InSettings.ValidationUsecase, !InSettings.bSilent); };
864 Объявляет — UE::DataValidation::FValidationAssetRange ValidationRange(AssetDataList, InSettings, ShouldSkipAsset, OnAssetsLoaded);
866 Обновляет OutResults.NumSkipped операцией += с ValidationRange.GetNumSkipped()
869 Перебор — for (UE::DataValidation::FAssetToValidate Asset : ValidationRange)
871   Объявляет — const FAssetData& Data = *Asset.Data;
873   Если (!InSettings.bSilent)
875     Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("DataValidation.ValidatingFilename", "Validating {0}"), FText::FromString(IAssetTools::Get().GetUserFacingFullName(Data))))
878   Вызывает DataValidationLog.Info() ->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("Data.ValidatingAsset", "Validating asset")))
882   Объявляет — UObject* LoadedAsset = Data.FastGetAsset(false);
884   Объявляет — TConstArrayView<FAssetData> ValidationExternalObjects;
885   Если (const TArray<FAssetData>* ValidationExternalObjectsPtr = AssetsToExternalObjects.Find(Data))
887     Записывает в ValidationExternalObjects значение *ValidationExternalObjectsPtr
891   Если (SavedPackagesToValidate.Num() > 0)
893     Вызывает SavedPackagesToValidate.Remove(Data.PackageName)
894     Перебор — for (const FAssetData& ExternalObject : ValidationExternalObjects)
896       Вызывает SavedPackagesToValidate.Remove(ExternalObject.PackageName)
900   Объявляет — bool bWasLoadedForValidation = !Asset.bWasAlreadyLoaded;
901   Объявляет — FDataValidationContext ValidationContext(bWasLoadedForValidation, InSettings.ValidationUsecase, ValidationExternalObjects, InSettings.MessageLogName);
902   Объявляет — EDataValidationResult AssetResult = EDataValidationResult::NotValidated;
903   Если (!LoadedAsset)
905     Вызывает UE::DataValidation::LogLoadingAsset(Data, InSettings.bUnloadAssetsLoadedForValidation)
906     Объявляет — UE::DataValidation::FScopedLogMessageGatherer LogGatherer(InSettings.bCaptureAssetLoadLogs);
907     Вызывает UE_LOG_CONTEXT("AssetBeingValidated", Data.GetSoftObjectPath())
911     Записывает в LoadedAsset значение Data.GetAsset()
913     Записывает в bWasLoadedForValidation значение true
915     Вызывает WaitForAssetCompilationIfNecessary(InSettings.ValidationUsecase)
918     Объявляет — TArray<FString> Warnings;
919     Объявляет — TArray<FString> Errors;
920     Вызывает LogGatherer.Stop(Warnings, Errors)
921     Если (Warnings.Num())
923       Объявляет — TStringBuilder<2048> Buffer;
924       Вызывает Buffer.Join(Warnings, LINE_TERMINATOR)
925       Вызывает ValidationContext.AddMessage(EMessageSeverity::Warning) ->AddToken(FAssetDataToken::Create(Data)) ->AddText(LOCTEXT("DataValidation.LoadWarnings", "Warnings loading asset {0}"), FText::FromStringView(Buffer.ToView()))
929     Если (Errors.Num())
931       Объявляет — TStringBuilder<2048> Buffer;
932       Вызывает Buffer.Join(Errors, LINE_TERMINATOR)
933       Вызывает ValidationContext.AddMessage(EMessageSeverity::Error) ->AddToken(FAssetDataToken::Create(Data)) ->AddText(LOCTEXT("DataValidation.LoadErrors", "Errors loading asset {0}"), FText::FromStringView(Buffer.ToView()))
936       Записывает в AssetResult значение EDataValidationResult::Invalid
940   Если (bWasLoadedForValidation)
942     Вызывает ValidationContext.MarkAssetLoadedForValidation()
944     Если (InSettings.bUnloadAssetsLoadedForValidation)
946       Вызывает ValidationRange.TrackPackageForUnload(LoadedAsset ? LoadedAsset->GetPackage() : nullptr)
950   Если (LoadedAsset)
952     Объявляет — UE::DataValidation::FScopedLoadExternalObjects ExternalObjectsLoader(LoadedAsset, ValidationContext, bLoadExternalObjects);
954     Объявляет — UE::DataValidation::FScopedLogMessageGatherer LogGatherer(InSettings.bCaptureLogsDuringValidation);
955     Записывает в AssetResult значение ValidateObjectInternal(Data, LoadedAsset, ValidationContext, &OutResults.ValidatorStatistics)
958     Объявляет — TArray<FString> Warnings;
959     Объявляет — TArray<FString> Errors;
960     Вызывает LogGatherer.Stop(Warnings, Errors)
961     Если (Warnings.Num())
963       Объявляет — TStringBuilder<2048> Buffer;
964       Вызывает Buffer.Join(Warnings, LINE_TERMINATOR)
965       Вызывает ValidationContext.AddMessage(InSettings.bCaptureWarningsDuringValidationAsErrors ? EMessageSeverity::Error : EMessageSeverity::Warning) ->AddToken(FAssetDataToken::Create(Data)) ->AddText(LOCTEXT("DataValidation.DuringValidationWarnings", "Warnings logged while validating asset {0}"), FText::FromStringView(Buffer.ToView()))
968       Если (InSettings.bCaptureWarningsDuringValidationAsErrors)
970         Записывает в AssetResult значение EDataValidationResult::Invalid
973     Если (Errors.Num())
975       Объявляет — TStringBuilder<2048> Buffer;
976       Вызывает Buffer.Join(Errors, LINE_TERMINATOR)
977       Вызывает ValidationContext.AddMessage(EMessageSeverity::Error) ->AddToken(FAssetDataToken::Create(Data)) ->AddText(LOCTEXT("DataValidation.DuringValidationErrors", "Errors logged while validating asset {0}"), FText::FromStringView(Buffer.ToView()))
980       Записывает в AssetResult значение EDataValidationResult::Invalid
983   Иначе
983     Если (InSettings.bLoadAssetsForValidation)
985       Вызывает ValidationContext.AddMessage(EMessageSeverity::Error) ->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.LoadFailed", "Failed to load object")))
988       Записывает в AssetResult значение EDataValidationResult::Invalid
990     Иначе
992       Вызывает ValidationContext.AddMessage(EMessageSeverity::Error) ->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.CannotValidateNotLoaded", "Cannot validate unloaded asset")))
995       Записывает в AssetResult значение EDataValidationResult::Invalid
998   Операция — ++OutResults.NumChecked
1001   Вызывает UE::DataValidation::AddAssetValidationMessages(Data, DataValidationLog, ValidationContext)
1003   Объявляет — bool bAnyWarnings = Algo::AnyOf(ValidationContext.GetIssues(), [](const FDataValidationContext::FIssue& Issue){ return Issue.Severity == EMessageSeverity::Warning; });
1004   Если (bAnyWarnings)
1006     Операция — ++OutResults.NumWarnings
1009   Если (InSettings.bShowIfNoFailures)
1011     Выбор ветви — switch (AssetResult)
1013       Ветка EDataValidationResult::Valid
1014         Если (bAnyWarnings)
1016           Вызывает DataValidationLog.Info()->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.ContainsWarningsResult", "contains valid data, but has warnings.")))
1019         Иначе
1021           Вызывает DataValidationLog.Info()->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.ValidResult", "contains valid data.")))
1024         Выходит из ближайшего цикла или switch — break;
1025       Ветка EDataValidationResult::Invalid
1026         Вызывает DataValidationLog.Info()->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.InvalidResult", "contains invalid data.")))
1028         Выходит из ближайшего цикла или switch — break;
1029       Ветка EDataValidationResult::NotValidated
1030         Вызывает DataValidationLog.Info()->AddToken(FAssetDataToken::Create(Data)) ->AddToken(FTextToken::Create(LOCTEXT("DataValidation.NotValidatedDataResult", "has no data validation.")))
1032         Выходит из ближайшего цикла или switch — break;
1036   Выбор ветви — switch (AssetResult)
1038     Ветка EDataValidationResult::Valid
1039       Операция — ++OutResults.NumValid
1040       Выходит из ближайшего цикла или switch — break;
1041     Ветка EDataValidationResult::Invalid
1042       Операция — ++OutResults.NumInvalid
1043       Выходит из ближайшего цикла или switch — break;
1044     Ветка EDataValidationResult::NotValidated
1045       Операция — ++OutResults.NumUnableToValidate
1046       Выходит из ближайшего цикла или switch — break;
1049   Если (InSettings.bCollectPerAssetDetails)
1051     Объявляет — FValidateAssetsDetails& Details = OutResults.AssetsDetails.Emplace(Data.GetObjectPathString());
1052     Записывает в Details.PackageName значение Data.PackageName
1053     Записывает в Details.AssetName значение Data.AssetName
1054     Записывает в Details.Result значение AssetResult
1055     Вызывает ValidationContext.SplitIssues(Details.ValidationWarnings, Details.ValidationErrors, &Details.ValidationMessages)
1057     Вызывает Details.ExternalObjects.Reserve(ValidationExternalObjects.Num())
1058     Перебор — for (const FAssetData& ExtData : ValidationExternalObjects)
1060       Объявляет — FValidateAssetsExternalObject& ExtDetails = Details.ExternalObjects.Emplace_GetRef();
1061       Записывает в ExtDetails.PackageName значение ExtData.PackageName
1062       Записывает в ExtDetails.AssetName значение ExtData.AssetName
1066   Вызывает DataValidationLog.Flush()
1068   Записывает в Result значение CombineDataValidationResults(Result, AssetResult)
1071 Если (OutResults.NumChecked >= InSettings.MaxAssetsToValidate)
1073   Записывает в OutResults.bAssetLimitReached значение true
1074   Вызывает DataValidationLog.Info(FText::Format(LOCTEXT("DataValidation.MaxAssetCountReached", "MaxAssetsToValidate count {0} reached."), InSettings.MaxAssetsToValidate))
1077 Объявляет — int32 NumProcessed = ValidationRange.GetNumSkipped() + OutResults.NumChecked;
1078 Если (OutResults.bAssetLimitReached)
1080   Вызывает ensureMsgf(NumProcessed <= AssetDataList.Num(), TEXT("Processed more assets than expected: %d skipped + %d checked > %d total"), ValidationRange.GetNumSkipped(), OutResults.NumChecked, AssetDataList.Num())
1084 Иначе
1086   Вызывает ensureMsgf(NumProcessed == AssetDataList.Num(), TEXT("Not all assets were processed: %d skipped + %d checked != %d total"), ValidationRange.GetNumSkipped(), OutResults.NumChecked, AssetDataList.Num())
1091 Вызывает ForEachEnabledValidator([&](UEditorValidatorBase* Validator) { Validator->PostAssetValidation(OutResults.ValidatorMessages); return true; })
1097 Перебор — for (TSharedRef<FTokenizedMessage> const& Message : OutResults.ValidatorMessages)
1099   Вызывает DataValidationLog.AddMessage(Message)
1102 Вызывает UE_LOGFMT_LOC(LogContentValidation, Log, "DataValidation.PostValidateStats.Preface", "Validated asset counts for {ValidatorCount} validators:", ("ValidatorCount", OutResults.ValidatorStatistics.Num()))
1104 Перебор — for (const TPair<FTopLevelAssetPath, FValidatorStatistics>& Pair : OutResults.ValidatorStatistics)
1106   Вызывает UE_LOGFMT(LogContentValidation, Log, "  {Validator} : {AssetsValidated}", ("Validator", Pair.Key), ("AssetsValidated", Pair.Value.AssetsValidated))
1111 Если (FEditorDelegates::OnPostAssetValidation.IsBound())
1113   Вызывает FEditorDelegates::OnPostAssetValidation.Broadcast()
1116 Возвращает Result
```

<a id="sym-168687"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0302

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 755 · function

```
UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0302(UEditorValidatorBase* Validator)
```

Лямбда AST · строки 755–758

```
754 Захват лямбды — []
756 Вызывает UE_LOGF(LogContentValidation, Log, "\t%ls", *Validator->GetClass()->GetClassPathName().ToString())
757 Возвращает true
```

<a id="sym-168688"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0402

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 845 · function

```
bool UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0402(const FAssetData& Data)
```

Лямбда AST · строки 845–857

```
844 Захват лямбды — [&InSettings, this]
846 Если (Data.HasAnyPackageFlags(PKG_Cooked))
848   Возвращает true
851 Если (InSettings.bSkipExcludedDirectories && IsPathExcludedFromValidation(Data.PackageName.ToString()))
853   Возвращает true
856 Возвращает false
```

<a id="sym-168689"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0502

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 860 · function

```
UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0502()
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [&InSettings, this]
861 Вызывает WaitForAssetCompilationIfNecessary(InSettings.ValidationUsecase, !InSettings.bSilent)
```

<a id="sym-168690"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0602

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1003 · function

```
UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0602(const FDataValidationContext::FIssue& Issue)
```

Лямбда AST · строки 1003–1003

```
1003 Захват лямбды — []
1003 Возвращает Issue.Severity == EMessageSeverity::Warning
```

<a id="sym-168691"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0702

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1092 · function

```
UEditorValidatorSubsystem::ValidateAssetsInternal::__anon574784eb0702(UEditorValidatorBase* Validator)
```

Лямбда AST · строки 1092–1095

```
1091 Захват лямбды — [&]
1093 Вызывает Validator->PostAssetValidation(OutResults.ValidatorMessages)
1094 Возвращает true
```

<a id="sym-168692"></a>

## UEditorValidatorSubsystem::LogAssetValidationSummary

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1119 · function

```
void UEditorValidatorSubsystem::LogAssetValidationSummary(FMessageLog & DataValidationLog,const FValidateAssetsSettings & InSettings,EDataValidationResult Result,const FValidateAssetsResults & Results) const
```

AST · строки 1119–1139

```
1121 Объявляет — const bool bFailed = (Results.NumInvalid > 0) || Result != EDataValidationResult::Valid;
1122 Объявляет — const bool bAtLeastOneWarning = (Results.NumWarnings > 0);
1124 Если (bFailed || bAtLeastOneWarning || InSettings.bShowIfNoFailures)
1126   Объявляет — FFormatNamedArguments Arguments;
1127   Вызывает Arguments.Add(TEXT("Result"), bFailed ? LOCTEXT("Failed", "FAILED") : LOCTEXT("Succeeded", "SUCCEEDED"))
1128   Вызывает Arguments.Add(TEXT("NumChecked"), Results.NumChecked)
1129   Вызывает Arguments.Add(TEXT("NumValid"), Results.NumValid)
1130   Вызывает Arguments.Add(TEXT("NumInvalid"), Results.NumInvalid)
1131   Вызывает Arguments.Add(TEXT("NumSkipped"), Results.NumSkipped)
1132   Вызывает Arguments.Add(TEXT("NumUnableToValidate"), Results.NumUnableToValidate)
1134   Вызывает DataValidationLog.Info()->AddToken(FTextToken::Create(FText::Format(LOCTEXT("DataValidation.SuccessOrFailure", "Data validation {Result}."), Arguments)))
1135   Вызывает DataValidationLog.Info()->AddToken(FTextToken::Create(FText::Format(LOCTEXT("DataValidation.ResultsSummary", "Files Checked: {NumChecked}, Passed: {NumValid}, Failed: {NumInvalid}, Skipped: {NumSkipped}, Unable to validate: {NumUnableToValidate}"), Arguments)))
1137   Вызывает DataValidationLog.Open(EMessageSeverity::Info, true)
```

<a id="sym-168693"></a>

## UEditorValidatorSubsystem::ValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1141 · function

```
void UEditorValidatorSubsystem::ValidateOnSave(TArray<FAssetData> AssetDataList,bool bProceduralSave) const
```

AST · строки 1141–1180

```
1143 Если (!ShouldValidateOnSave(bProceduralSave))
1145   Завершает вызов без значения
1148 Объявляет — FValidateAssetsSettings Settings;
1150 Объявляет — FDataValidationContext Context {false, EDataValidationUsecase::Save, {}};
1151 Вызывает AssetDataList.SetNum(Algo::RemoveIf(AssetDataList, [this, &Settings, &Context](const FAssetData& Asset) { return !ShouldValidateAsset(Asset, Settings, Context); }))
1156 Если (AssetDataList.IsEmpty())
1158   Завершает вызов без значения
1161 Объявляет — FText SavedAsset = AssetDataList.Num() == 1 ? FText::FromName(AssetDataList[0].AssetName) : LOCTEXT("MultipleAssets", "multiple assets");
1162 Объявляет — FValidateAssetsResults Results;
1164 Записывает в Settings.bSkipExcludedDirectories значение true
1165 Записывает в Settings.bShowIfNoFailures значение false
1166 Записывает в Settings.ValidationUsecase значение EDataValidationUsecase::Save
1167 Записывает в Settings.bLoadAssetsForValidation значение false
1168 Записывает в Settings.MessageLogPageTitle значение UE::DataValidation::MakeTimestampedMessageLogPageTitle(FText::Format(LOCTEXT("MessageLogPageTitle.ValidateSavedAssets", "Asset Save: {0}"), SavedAsset))
1170 Объявляет — const int32 NumAssetsWithIssues = ValidateAssetsWithSettings(AssetDataList, Settings, Results);
1172 Если (NumAssetsWithIssues > 0 && !Settings.ShowMessageLogSeverity.IsSet())
1174   Объявляет — FMessageLog DataValidationLog(Settings.MessageLogName);
1176   Объявляет — const FText ErrorMessageNotification = FText::Format( LOCTEXT("ValidationFailureNotification", "Validation failed when saving {0}, check Data Validation log"), SavedAsset);
1178   Вызывает DataValidationLog.Notify(ErrorMessageNotification, EMessageSeverity::Warning, /*bForce=*/ true)
```

<a id="sym-168694"></a>

## UEditorValidatorSubsystem::ValidateOnSave::__anon574784eb0802

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1151 · function

```
UEditorValidatorSubsystem::ValidateOnSave::__anon574784eb0802(const FAssetData& Asset)
```

Лямбда AST · строки 1151–1153

```
1151 Захват лямбды — [this, &Settings, &Context]
1152 Возвращает !ShouldValidateAsset(Asset, Settings, Context)
```

<a id="sym-168695"></a>

## UEditorValidatorSubsystem::ValidateSavedPackage

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1182 · function

```
void UEditorValidatorSubsystem::ValidateSavedPackage(FName PackageName,bool bProceduralSave)
```

AST · строки 1182–1195

```
1184 Если (!ShouldValidateOnSave(bProceduralSave))
1186   Завершает вызов без значения
1189 Если (SavedPackagesToValidate.Num() == 0)
1191   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(this, &UEditorValidatorSubsystem::ValidateAllSavedPackages)
1194 Вызывает SavedPackagesToValidate.Add(PackageName)
```

<a id="sym-168696"></a>

## UEditorValidatorSubsystem::IsPathExcludedFromValidation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1197 · function

```
bool UEditorValidatorSubsystem::IsPathExcludedFromValidation(FStringView Path) const
```

AST · строки 1197–1208

```
1199 Перебор — for (const FDirectoryPath& ExcludedPath : ExcludedDirectories)
1201   Если (Path.Contains(ExcludedPath.Path))
1203     Возвращает true
1207 Возвращает false
```

<a id="sym-168697"></a>

## UEditorValidatorSubsystem::ValidateAllSavedPackages

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1210 · function

```
void UEditorValidatorSubsystem::ValidateAllSavedPackages()
```

AST · строки 1210–1236

```
1212 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEditorValidatorSubsystem::ValidateAllSavedPackages)
1214 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1218 Если ( !FApp::IsProjectNameEmpty() )
1220   Объявляет — static FName DirectoryWatcherName("DirectoryWatcher");
1221   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::Get().LoadModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherName);
1222   Вызывает DirectoryWatcherModule.Get()->Tick(1.f)
1225 Объявляет — FARFilter Filter;
1226 Записывает в Filter.PackageNames значение SavedPackagesToValidate.Array()
1227 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
1229 Объявляет — TArray<FAssetData> Assets;
1230 Вызывает AssetRegistry.GetAssets(Filter, Assets)
1232 Вызывает SavedPackagesToValidate.Empty()
1234 Объявляет — bool bProceduralSave = false;
1235 Вызывает ValidateOnSave(MoveTemp(Assets), bProceduralSave)
```

<a id="sym-168698"></a>

## UEditorValidatorSubsystem::ValidateChangelistPreSubmit

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1238 · function

```
void UEditorValidatorSubsystem::ValidateChangelistPreSubmit(FSourceControlChangelistPtr InChangelist,FSourceControlValidationDelegateResult & OutResult) const
```

AST · строки 1238–1276

```
1242 Вызывает check(InChangelist.IsValid())
1245 Объявляет — UDataValidationChangelist* Changelist = NewObject<UDataValidationChangelist>();
1246 Вызывает Changelist->Initialize(InChangelist)
1248 Объявляет — FValidateAssetsSettings Settings;
1249 Записывает в Settings.ValidationUsecase значение EDataValidationUsecase::PreSubmit
1250 Записывает в Settings.bLoadAssetsForValidation значение GetDefault<UDataValidationSettings>()->bLoadAssetsWhenValidatingChangelists
1251 Записывает в Settings.MessageLogPageTitle значение UE::DataValidation::MakeTimestampedMessageLogPageTitle(FText::Format(LOCTEXT("MessageLogPageTitle.ValidateChangelist", "Changelist Validation: {0}"), FText::FromString(InChangelist->GetIdentifier())))
1252 Записывает в Settings.ShowMessageLogSeverity значение { EMessageSeverity::Warning }
1253 Записывает в Settings.bCollectPerAssetDetails значение true
1254 Записывает в Settings.bShowIfNoFailures значение false
1256 Объявляет — FValidateAssetsResults Results;
1257 Записывает в OutResult.Result значение ValidateChangelist(Changelist, Settings, Results)
1259 Перебор — for (const TPair<FString, FValidateAssetsDetails>& Pair : Results.AssetsDetails)
1261   Объявляет — const FValidateAssetsDetails& Details = Pair.Value;
1263   Вызывает OutResult.Warnings.Append(Details.ValidationWarnings)
1264   Вызывает OutResult.Errors.Append(Details.ValidationErrors)
1266   Перебор — for (TSharedRef<FTokenizedMessage> const& Message : Details.ValidationMessages)
1268     Вызывает OutResult.AllMessages.Add(Message->ToText())
1272 Перебор — for (TSharedRef<FTokenizedMessage> const& Message : Results.ValidatorMessages)
1274   Вызывает OutResult.AllMessages.Add(Message->ToText())
```

<a id="sym-168699"></a>

## UEditorValidatorSubsystem::ValidateFilesPreSubmit

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1278 · function

```
void UEditorValidatorSubsystem::ValidateFilesPreSubmit(TArray<FSourceControlStateRef> & InStates,FSourceControlValidationDelegateResult & OutResult) const
```

AST · строки 1278–1317

```
1283 Объявляет — UDataValidationChangelist* Changelist = NewObject<UDataValidationChangelist>();
1284 Вызывает Changelist->Initialize(InStates)
1286 Объявляет — FValidateAssetsSettings Settings;
1287 Записывает в Settings.ValidationUsecase значение EDataValidationUsecase::PreSubmit
1288 Записывает в Settings.bLoadAssetsForValidation значение GetDefault<UDataValidationSettings>()->bLoadAssetsWhenValidatingChangelists
1289 Записывает в Settings.MessageLogPageTitle значение UE::DataValidation::MakeTimestampedMessageLogPageTitle(LOCTEXT("MessageLogPageTitle.ValidateFiles", "Files Validation"))
1290 Записывает в Settings.ShowMessageLogSeverity значение { EMessageSeverity::Warning }
1291 Записывает в Settings.bCollectPerAssetDetails значение true
1292 Записывает в Settings.bShowIfNoFailures значение false
1294 Объявляет — FValidateAssetsResults Results;
1295 Записывает в OutResult.Result значение ValidateChangelist(Changelist, Settings, Results)
1297 Перебор — for (const TPair<FString, FValidateAssetsDetails>& Pair : Results.AssetsDetails)
1299   Объявляет — const FValidateAssetsDetails& Details = Pair.Value;
1301   Вызывает OutResult.Warnings.Append(Details.ValidationWarnings)
1302   Вызывает OutResult.Errors.Append(Details.ValidationErrors)
1304   Перебор — for (TSharedRef<FTokenizedMessage> const& Message : Details.ValidationMessages)
1306     Если (Message->GetSeverity() == EMessageSeverity::Info)
1308       Вызывает OutResult.AllMessages.Add(Message->ToText())
1313 Перебор — for (TSharedRef<FTokenizedMessage> const& Message : Results.ValidatorMessages)
1315   Вызывает OutResult.AllMessages.Add(Message->ToText())
```

<a id="sym-168700"></a>

## UEditorValidatorSubsystem::ValidateChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1319 · function

```
EDataValidationResult UEditorValidatorSubsystem::ValidateChangelist(UDataValidationChangelist * InChangelist,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

AST · строки 1319–1325

```
1324 Возвращает ValidateChangelistsInternal(MakeArrayView(&InChangelist, 1), InSettings, OutResults)
```

<a id="sym-168701"></a>

## UEditorValidatorSubsystem::ValidateChangelists

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1327 · function

```
EDataValidationResult UEditorValidatorSubsystem::ValidateChangelists(const TArray<UDataValidationChangelist * > InChangelists,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

AST · строки 1327–1333

```
1332 Возвращает ValidateChangelistsInternal(MakeArrayView(InChangelists), InSettings, OutResults)
```

<a id="sym-168702"></a>

## UEditorValidatorSubsystem::ValidateChangelistsInternal

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1335 · function

```
EDataValidationResult UEditorValidatorSubsystem::ValidateChangelistsInternal(TConstArrayView<UDataValidationChangelist * > Changelists,const FValidateAssetsSettings & Settings,FValidateAssetsResults & OutResults) const
```

AST с фрагментами · строки 1335–1450

```
1340 Объявляет — const double StartTime = FPlatformTime::Seconds();
1341 Объявляет — FScopedSlowTask SlowTask(Changelists.Num(), LOCTEXT("DataValidation.ValidatingChangelistTask", "Validating Changelists"));
1342 Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Invisible
1343 Если (!Settings.bSilent)
1345   Вызывает SlowTask.MakeDialog()
1348 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1350 Если (AssetRegistry.IsLoadingAssets())
1352   Вызывает UE_CLOGF(FApp::IsUnattended(), LogContentValidation, Fatal, "Unable to perform unattended content validation while asset registry scan is in progress. Callers just wait for asset registry scan to complete.")
1353   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DataValidation.UnableToValidate_PendingAssetRegistry", "Unable to validate changelist while asset registry scan is in progress. Wait until asset discovery is complete."))
1354   Возвращает EDataValidationResult::NotValidated
1357 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
1358 Объявляет — UE::Telemetry::DataValidation::FValidateAssets Telemetry(Settings);
1360 Операция — ON_SCOPE_EXIT { Telemetry.SetResults(Result, OutResults)
1363 Записывает в Telemetry.Duration значение FPlatformTime::Seconds() - StartTime
1364 Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
```

<a id="sym-168703"></a>

## UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1452 · function

```
void UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist(UDataValidationChangelist * InChangelist,const FValidateAssetsSettings & Settings,TSet<FAssetData> & OutAssets,FDataValidationContext & InContext,FValidateAssetsResults & OutResults) const
```

AST · строки 1452–1517

```
1459 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1461 Перебор — for (const FName& PackageName : InChangelist->ModifiedPackageNames)
1463   Объявляет — TArray<FAssetData> NewAssets;
1464   Вызывает AssetRegistry.GetAssetsByPackageName(PackageName, NewAssets, true)
1465   Вызывает OutAssets.Append(NewAssets)
1469 Вызывает ForEachEnabledValidator([this, InChangelist, &Settings, &InContext, &OutAssets, &OutResults](UEditorValidatorBase* Validator) { int32 OldCount = OutAssets.Num(); TArray<FAssetData> NewAssets = Validator->GetAssetsToValidateFromChangelist(InChangelist, InContext); for (const FAssetData& Asset : NewAssets) { // It's not strictly necessary to filter assets here but it makes logging simpler if (ShouldValidateAsset(Asset, Settings, InContext)) { bool bExisted = false; OutAssets.Add(Asset, &bExisted); UE_CLOGF(!bExisted, LogContentValidation, Display, "Asset validator %ls adding %ls to be validated from changelist %ls.", *Validator->GetPathName(), *Asset.GetSoftObjectPath().ToString(), *InChangelist->Description.ToString()); } } const int32 NumAssetsAdded = OutAssets.Num() - OldCount; if (NumAssetsAdded) { FValidatorStatistics& Stats = OutResults.ValidatorStatistics.FindOrAdd(FTopLevelAssetPath(Validator->GetClass())); Stats.AssetsAddedForValidation += NumAssetsAdded; } return true; })
1492 Если (Settings.bValidateReferencersOfDeletedAssets)
1495   Объявляет — FValidatorStatistics& Stats = OutResults.ValidatorStatistics.FindOrAdd(FTopLevelAssetPath(UEditorValidatorSubsystem::StaticClass()));
1496   Объявляет — int32 OldCount = OutAssets.Num();
1497   Объявляет — TSet<FAssetData> AdditionalAssetsToValidate;
1498   Перебор — for (FName DeletedPackageName : InChangelist->DeletedPackageNames)
1500     Объявляет — TArray<FName> PackageReferencers;
1501     Вызывает AssetRegistry.GetReferencers(DeletedPackageName, PackageReferencers, UE::AssetRegistry::EDependencyCategory::Package)
1502     Если (PackageReferencers.Num() > 0)
1504       Вызывает InContext.AddMessage(EMessageSeverity::Info, FText::Format(LOCTEXT("DataValidation.AddDeletedPackageReferencers", "Adding referencers of deleted package {0} to be validated"), FText::FromName(DeletedPackageName)))
1507     Перебор — for (const FName& Referencer : PackageReferencers)
1509       Вызывает UE_LOGF(LogContentValidation, Display, "Adding %ls to to validated as it is a referencer of deleted asset %ls", *Referencer.ToString(), *DeletedPackageName.ToString())
1510       Объявляет — TArray<FAssetData> NewAssets;
1511       Вызывает AssetRegistry.GetAssetsByPackageName(Referencer, NewAssets, true)
1512       Вызывает OutAssets.Append(NewAssets)
1515   Обновляет Stats.AssetsAddedForValidation операцией += с OutAssets.Num() - OldCount
```

<a id="sym-168704"></a>

## UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist::__anon574784eb0902

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1470 · function

```
UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist::__anon574784eb0902(UEditorValidatorBase* Validator)
```

Лямбда AST · строки 1470–1490

```
1469 Захват лямбды — [this, InChangelist, &Settings, &InContext, &OutAssets, &OutResults]
1471 Объявляет — int32 OldCount = OutAssets.Num();
1472 Объявляет — TArray<FAssetData> NewAssets = Validator->GetAssetsToValidateFromChangelist(InChangelist, InContext);
1473 Перебор — for (const FAssetData& Asset : NewAssets)
1476   Если (ShouldValidateAsset(Asset, Settings, InContext))
1478     Объявляет — bool bExisted = false;
1479     Вызывает OutAssets.Add(Asset, &bExisted)
1480     Вызывает UE_CLOGF(!bExisted, LogContentValidation, Display, "Asset validator %ls adding %ls to be validated from changelist %ls.", *Validator->GetPathName(), *Asset.GetSoftObjectPath().ToString(), *InChangelist->Description.ToString())
1483 Объявляет — const int32 NumAssetsAdded = OutAssets.Num() - OldCount;
1484 Если (NumAssetsAdded)
1486   Объявляет — FValidatorStatistics& Stats = OutResults.ValidatorStatistics.FindOrAdd(FTopLevelAssetPath(Validator->GetClass()));
1487   Обновляет Stats.AssetsAddedForValidation операцией += с NumAssetsAdded
1489 Возвращает true
```

<a id="sym-168705"></a>

## UEditorValidatorSubsystem::OnNativeModulesChanged

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1519 · function

```
void UEditorValidatorSubsystem::OnNativeModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

AST · строки 1519–1536

```
1521 Выбор ветви — switch (InModuleChangeReason)
1523   Ветка EModuleChangeReason::ModuleLoaded
1524     Вызывает NativeModulesPendingLoad.Add(InModuleName)
1525     Вызывает NativeModulesPendingUnload.Remove(InModuleName)
1526     Выходит из ближайшего цикла или switch — break;
1528   Ветка EModuleChangeReason::ModuleUnloaded
1529     Вызывает NativeModulesPendingUnload.Add(InModuleName)
1530     Вызывает NativeModulesPendingLoad.Remove(InModuleName)
1531     Выходит из ближайшего цикла или switch — break;
1533   Ветка default
1534     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-168706"></a>

## UEditorValidatorSubsystem::OnAssetsAdded

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1538 · function

```
void UEditorValidatorSubsystem::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

AST · строки 1538–1544

```
1540 Вызывает OnAssetsAddedOrRemoved(InAssets, [this](const FTopLevelAssetPath& BPGC) { UE_LOGFMT(LogContentValidation, Log, "Adding validator from newly added asset {ValidatorClass}", BPGC); AddValidator_Internal(BPGC); })
```

<a id="sym-168707"></a>

## UEditorValidatorSubsystem::OnAssetsAdded::__anon574784eb0a02

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1540 · function

```
UEditorValidatorSubsystem::OnAssetsAdded::__anon574784eb0a02(const FTopLevelAssetPath& BPGC)
```

Лямбда AST · строки 1540–1543

```
1540 Захват лямбды — [this]
1541 Вызывает UE_LOGFMT(LogContentValidation, Log, "Adding validator from newly added asset {ValidatorClass}", BPGC)
1542 Вызывает AddValidator_Internal(BPGC)
```

<a id="sym-168708"></a>

## UEditorValidatorSubsystem::OnAssetsRemoved

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1546 · function

```
void UEditorValidatorSubsystem::OnAssetsRemoved(TConstArrayView<FAssetData> InAssets)
```

AST · строки 1546–1552

```
1548 Вызывает OnAssetsAddedOrRemoved(InAssets, [this](const FTopLevelAssetPath& BPGC) { UE_LOGFMT(LogContentValidation, Log, "Removing validator from removed asset {ValidatorClass}", BPGC); RemoveValidator_Internal(BPGC); })
```

<a id="sym-168709"></a>

## UEditorValidatorSubsystem::OnAssetsRemoved::__anon574784eb0b02

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1548 · function

```
UEditorValidatorSubsystem::OnAssetsRemoved::__anon574784eb0b02(const FTopLevelAssetPath& BPGC)
```

Лямбда AST · строки 1548–1551

```
1548 Захват лямбды — [this]
1549 Вызывает UE_LOGFMT(LogContentValidation, Log, "Removing validator from removed asset {ValidatorClass}", BPGC)
1550 Вызывает RemoveValidator_Internal(BPGC)
```

<a id="sym-168710"></a>

## UEditorValidatorSubsystem::OnAssetsAddedOrRemoved

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1554 · function

```
void UEditorValidatorSubsystem::OnAssetsAddedOrRemoved(TConstArrayView<FAssetData> InAssets,TFunctionRef<void (const FTopLevelAssetPath & BPGC)> Callback)
```

AST · строки 1554–1585

```
1556 Перебор — for (const FAssetData& Asset : InAssets)
1558   Если (const UClass* AssetClass = Asset.GetClass())
1560     Если (AssetClass->IsChildOf<UEditorUtilityBlueprint>())
1563       Если (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(Asset); ParentClass && ParentClass->IsChildOf<UEditorValidatorBase>())
1566         Объявляет — FTopLevelAssetPath BPGC = FEditorClassUtils::GetClassPathNameFromAssetTag(Asset);
1567         Если (BPGC.IsNull())
1569           Записывает в BPGC значение FTopLevelAssetPath(Asset.PackageName, FName(WriteToString<128>(Asset.AssetName, TEXT("_C"))))
1571         Вызывает Callback(BPGC)
1574     Иначе
1574       Если (AssetClass->IsChildOf<UBlueprintGeneratedClass>())
1577         Если (const UClass* ParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(Asset); ParentClass && ParentClass->IsChildOf<UEditorValidatorBase>())
1580           Вызывает Callback(FTopLevelAssetPath(Asset.PackageName, Asset.AssetName))
```

<a id="sym-168711"></a>

## UEditorValidatorSubsystem::UpdateValidators

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1587 · function

```
void UEditorValidatorSubsystem::UpdateValidators() const
```

AST · строки 1587–1590

```
1589 Вызывает const_cast<UEditorValidatorSubsystem*>(this)->UpdateValidators()
```

<a id="sym-168712"></a>

## UEditorValidatorSubsystem::UpdateValidators

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1592 · function

```
void UEditorValidatorSubsystem::UpdateValidators()
```

AST · строки 1592–1674

```
1594 Вызывает UE_CLOGF(!bHasRegisteredNativeValidators, LogContentValidation, Warning, "UpdateValidators request made before RegisterNativeValidators. Native validators may be missing!")
1595 Вызывает UE_CLOGF(!bHasRegisteredBlueprintValidators, LogContentValidation, Warning, "UpdateValidators request made before RegisterBlueprintValidators. Blueprint validators may be missing!")
1598 Если (NativeModulesPendingUnload.Num() > 0)
1600   Объявляет — TSet<FName> ModulePackageNames;
1601   Вызывает ModulePackageNames.Reserve(NativeModulesPendingUnload.Num())
1602   Вызывает Algo::Transform(NativeModulesPendingUnload, ModulePackageNames, [](const FName ModuleName) { return FPackageName::GetModuleScriptPackageName(ModuleName); })
1604   Цикл — for (auto It = Validators.CreateIterator(); It; ++It)
1606     Если (ModulePackageNames.Contains(It->Key.GetPackageName()))
1608       Вызывает It.RemoveCurrent()
1612   Вызывает NativeModulesPendingUnload.Reset()
1616 Если (NativeModulesPendingLoad.Num() > 0)
1618   Объявляет — TSet<FName> ModulePackageNames;
1619   Вызывает ModulePackageNames.Reserve(NativeModulesPendingLoad.Num())
1620   Вызывает Algo::Transform(NativeModulesPendingLoad, ModulePackageNames, [](const FName ModuleName) { return FPackageName::GetModuleScriptPackageName(ModuleName); })
1624   Объявляет — TArray<UClass*> ValidatorClasses;
1625   Вызывает GetDerivedClasses(UEditorValidatorBase::StaticClass(), ValidatorClasses)
1627   Перебор — for (UClass* ValidatorClass : ValidatorClasses)
1631     Если (!ValidatorClass->HasAllClassFlags(CLASS_Abstract) && !Validators.Contains(ValidatorClass->GetClassPathName()) && ModulePackageNames.Contains(ValidatorClass->GetPackage()->GetFName()))
1634       Объявляет — UEditorValidatorBase* Validator = NewObject<UEditorValidatorBase>(GetTransientPackage(), ValidatorClass);
1635       Вызывает UE_LOGFMT(LogContentValidation, Log, "Adding native validator {ValidatorClass} from newly loaded module", FTopLevelAssetPath(ValidatorClass))
1636       Вызывает AddValidator_Internal(Validator)
1640   Вызывает NativeModulesPendingLoad.Reset()
1644 Если (ValidatorClassesPendingLoad.Num() > 0)
1646   Объявляет — FScopedSlowTask SlowTask(ValidatorClassesPendingLoad.Num(), LOCTEXT("DataValidation.LoadingValidatorsTask", "Loading validators..."));
1647   Вызывает SlowTask.MakeDialog()
1648   Перебор — for (const FTopLevelAssetPath& ValidatorClassPendingLoad : ValidatorClassesPendingLoad)
1650     Вызывает SlowTask.EnterProgressFrame(1.0f)
1651     Если (TObjectPtr<UEditorValidatorBase>* ValidatorInstance = Validators.Find(ValidatorClassPendingLoad); ensure(ValidatorInstance))
1654       Объявляет — TSoftClassPtr<UEditorValidatorBase> ValidatorClassSoftPtr = TSoftClassPtr<UEditorValidatorBase>(FSoftObjectPath(ValidatorClassPendingLoad));
1655       Объявляет — UClass* ValidatorClass = ValidatorClassSoftPtr.Get();
1658       Если (!ValidatorClass)
1660         Объявляет — FCookLoadScope EditorOnlyLoadScope(ECookLoadType::EditorOnly);
1661         Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::EditorOnlyCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
1662         Записывает в ValidatorClass значение ValidatorClassSoftPtr.LoadSynchronous()
1665       Если (ValidatorClass && !ValidatorClass->HasAnyClassFlags(CLASS_Abstract))
1667         Вызывает UE_LOGFMT(LogContentValidation, Log, "Creating validator instance {ValidatorClass}", FTopLevelAssetPath(ValidatorClass))
1668         Записывает в *ValidatorInstance значение NewObject<UEditorValidatorBase>(GetTransientPackage(), ValidatorClass)
1672   Вызывает ValidatorClassesPendingLoad.Reset()
```

<a id="sym-168713"></a>

## UEditorValidatorSubsystem::UpdateValidators::__anon574784eb0c02

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1602 · function

```
UEditorValidatorSubsystem::UpdateValidators::__anon574784eb0c02(const FName ModuleName)
```

Лямбда AST · строки 1602–1602

```
1602 Захват лямбды — []
1602 Возвращает FPackageName::GetModuleScriptPackageName(ModuleName)
```

<a id="sym-168714"></a>

## UEditorValidatorSubsystem::UpdateValidators::__anon574784eb0d02

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1620 · function

```
UEditorValidatorSubsystem::UpdateValidators::__anon574784eb0d02(const FName ModuleName)
```

Лямбда AST · строки 1620–1620

```
1620 Захват лямбды — []
1620 Возвращает FPackageName::GetModuleScriptPackageName(ModuleName)
```

<a id="sym-168715"></a>

## UEditorValidatorSubsystem::GetAssetsResolvingRedirectors

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1676 · function

```
TArray<FAssetData> UEditorValidatorSubsystem::GetAssetsResolvingRedirectors(FARFilter & InFilter)
```

AST · строки 1676–1706

```
1678 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1680 Объявляет — TArray<FAssetData> Found;
1681 Вызывает AssetRegistry.GetAssets(InFilter, Found)
1683 Объявляет — TArray<FAssetData> Redirectors;
1684 Цикл — for (int32 i=Found.Num()-1; i >= 0; --i)
1686   Если (Found[i].IsRedirector())
1688     Вызывает Redirectors.Add(Found[i])
1689     Вызывает Found.RemoveAt(i)
1693 Перебор — for (const FAssetData& RedirectorAsset : Redirectors)
1695   Объявляет — FSoftObjectPath Path = AssetRegistry.GetRedirectedObjectPath(RedirectorAsset.GetSoftObjectPath());
1696   Если (!Path.IsNull())
1698     Объявляет — FAssetData Destination = AssetRegistry.GetAssetByObjectPath(Path, true);
1699     Если (Destination.IsValid())
1701       Вызывает Found.Add(Destination)
1705 Возвращает Found
```

<a id="sym-168716"></a>

## UEditorValidatorSubsystem::WaitForAssetCompilationIfNecessary

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidatorSubsystem.cpp, строка 1708 · function

```
void UEditorValidatorSubsystem::WaitForAssetCompilationIfNecessary(EDataValidationUsecase InUsecase,bool bShowProgress) const
```

AST · строки 1708–1724

```
1710 Если (InUsecase == EDataValidationUsecase::Save)
1712   Завершает вызов без значения
1715 Если (FAssetCompilingManager::Get().GetNumRemainingAssets())
1717   Если (bShowProgress)
1719     Объявляет — FScopedSlowTask CompileAssetsSlowTask(0.f, LOCTEXT("DataValidation.CompilingAssetsBeforeCheckingContentTask", "Finishing asset compilations before checking content..."));
1720     Вызывает CompileAssetsSlowTask.MakeDialog()
1722   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-168717"></a>

## EditorValidatorActionUtilityHelpers::GetObjectFromAssetPtr

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_ActionUtility.cpp, строка 16 · function

```
UObject * EditorValidatorActionUtilityHelpers::GetObjectFromAssetPtr(UObject * InAsset)
```

AST · строки 16–25

```
18 Объявляет — UObject* Object = InAsset;
19 Если (const UBlueprint* BP = Cast<UBlueprint>(InAsset))
21   Записывает в Object значение BP->GeneratedClass.GetDefaultObject()
24 Возвращает Object
```

<a id="sym-168718"></a>

## UEditorValidator_ActionUtility::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_ActionUtility.cpp, строка 28 · function

```
bool UEditorValidator_ActionUtility::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 28–33

```
30 Вызывает check(InAsset)
31 Объявляет — UObject* Object = EditorValidatorActionUtilityHelpers::GetObjectFromAssetPtr(InAsset);
32 Возвращает Cast<UAssetActionUtility>(Object) || Cast<UActorActionUtility>(Object)
```

<a id="sym-168719"></a>

## UEditorValidator_ActionUtility::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_ActionUtility.cpp, строка 35 · function

```
EDataValidationResult UEditorValidator_ActionUtility::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 35–65

```
37 Вызывает check(InAsset)
38 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
39 Объявляет — UObject* Object = EditorValidatorActionUtilityHelpers::GetObjectFromAssetPtr(InAsset);
41 Если (UActorActionUtility* ActorActionUtility = Cast<UActorActionUtility>(Object))
43   Если (ActorActionUtility->GetSupportedClasses().IsEmpty())
45     Вызывает AssetFails(Object, LOCTEXT("ActorActionUtility_NoSupportedClasses", "Supported Classes array must not be empty. " "Add only the class(es) that your action supports. " "If your action is truly compatible with all types of Actors, add the 'Actor' class explicitly"))
49     Записывает в Result значение EDataValidationResult::Invalid
52 Иначе
52   Если (UAssetActionUtility* AssetActionUtility = Cast<UAssetActionUtility>(Object))
54     Если (AssetActionUtility->GetSupportedClasses().IsEmpty())
56       Вызывает AssetFails(Object, LOCTEXT("AssetActionUtility_NoSupportedClasses", "Supported Classes array must not be empty. " "Add only the class(es) that your action supports. " "If your action is truly compatible with all types of Assets, add the 'Object' class explicitly"))
60       Записывает в Result значение EDataValidationResult::Invalid
64 Возвращает Result
```

<a id="sym-168720"></a>

## UEditorValidator_Localization::UEditorValidator_Localization

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Localization.cpp, строка 20 · function

```
UEditorValidator_Localization::UEditorValidator_Localization()
```

AST · строки 20–24

```
21 Инициализирует — : Super()
23 Записывает в bIsEnabled значение true
```

<a id="sym-168721"></a>

## UEditorValidator_Localization::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Localization.cpp, строка 26 · function

```
bool UEditorValidator_Localization::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-168722"></a>

## UEditorValidator_Localization::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Localization.cpp, строка 31 · function

```
EDataValidationResult UEditorValidator_Localization::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 31–186

```
33 Объявляет — static const FName NAME_AssetToools = "AssetTools";
34 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>(NAME_AssetToools).Get();
36 Объявляет — static const FName NAME_AssetRegistry = "AssetRegistry";
37 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(NAME_AssetRegistry).Get();
39 Объявляет — const FString AssetPathName = InAsset->GetPathName();
41 Объявляет — const UPackage* AssetPackage = InAsset->GetOutermost();
42 Если (AssetPackage && FPackageName::IsLocalizedPackage(AssetPackage->GetPathName()))
45   Объявляет — FString SourceObjectPath;
46   Если (FPackageLocalizationUtil::ConvertLocalizedToSource(AssetPathName, SourceObjectPath))
48     Объявляет — const FAssetData SourceAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(SourceObjectPath));
52     Если (SourceAssetData.IsValid())
55       Если (!AssetTools.CanLocalize(InAsset->GetClass()))
57         Вызывает AssetFails(InAsset, FText::Format(LOCTEXT("LocalizationError_LocalizedAssetTypeCannotBeLocalized", "Localized asset is of type '{0}', which is not a type that can be localized!"), FText::FromString(InAsset->GetClass()->GetName())))
59         Возвращает EDataValidationResult::Invalid
63       Если (SourceAssetData.IsRedirector())
66         Объявляет — bool bIsRedirectorReferringToRedirectedLocation = false;
67         Если (UObjectRedirector* ThisRedirector = Cast<UObjectRedirector>(InAsset))
69           Если (UObject* ThisDestinationObject = ThisRedirector->DestinationObject)
71             Объявляет — FString ThisDestinationSourceObjectPath;
72             Объявляет — const UPackage* DestinationObjectPackage = ThisDestinationObject->GetOutermost();
73             Если (DestinationObjectPackage && FPackageName::IsLocalizedPackage(DestinationObjectPackage->GetPathName()) && FPackageLocalizationUtil::ConvertLocalizedToSource(ThisDestinationObject->GetPathName(), ThisDestinationSourceObjectPath))
76               Объявляет — FString SourceRedirectorDest;
77               Если (SourceAssetData.GetTagValue(TEXT("DestinationObject"), SourceRedirectorDest))
79                 Вызывает ConstructorHelpers::StripObjectClass(SourceRedirectorDest)
81                 Записывает в bIsRedirectorReferringToRedirectedLocation значение (ThisDestinationSourceObjectPath == SourceRedirectorDest)
87         Если (!bIsRedirectorReferringToRedirectedLocation)
89           Вызывает AssetFails(InAsset, LOCTEXT("LocalizationError_LocalizedAssetHasSourceRedirector", "Localized asset has a source asset that is a redirector. Did you forget to rename the localized assets too?"))
91           Возвращает EDataValidationResult::Invalid
96       Если (SourceAssetData.AssetClassPath != InAsset->GetClass()->GetClassPathName())
98         Вызывает AssetFails(InAsset, FText::Format(LOCTEXT("LocalizationError_LocalizedTypeMismatchWithSourceAsset", "Localized asset is of type '{0}', but its source asset is of type '{1}'. A localized asset must have the same type as its source asset!"), FText::FromString(InAsset->GetClass()->GetPathName()), FText::FromString(SourceAssetData.AssetClassPath.ToString())))
101         Возвращает EDataValidationResult::Invalid
105     Вызывает AssetPasses(InAsset)
106     Возвращает EDataValidationResult::Valid
109 Иначе
111   Объявляет — FString AssetLocalizationRoot;
112   Если (FPackageLocalizationUtil::GetLocalizedRoot(AssetPathName, FString(), AssetLocalizationRoot))
114     Если (const TArray<FString>* CultureNames = FindOrCacheCulturesForLocalizedRoot(AssetLocalizationRoot))
116       Перебор — for (const FString& CultureName : *CultureNames)
119         Объявляет — FString LocalizedObjectPath;
120         Если (FPackageLocalizationUtil::ConvertSourceToLocalized(AssetPathName, CultureName, LocalizedObjectPath))
122           Объявляет — const FAssetData LocalizedAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(LocalizedObjectPath));
124           Если (LocalizedAssetData.IsValid())
127             Если (!AssetTools.CanLocalize(InAsset->GetClass()))
129               Вызывает AssetFails(InAsset, FText::Format(LOCTEXT("LocalizationError_SourceAssetTypeCannotBeLocalized", "Source asset has a localized asset for '{0}', but is of type '{1}' which is not a type that can be localized!"), FText::FromString(CultureName), FText::FromString(InAsset->GetClass()->GetName())))
132               Возвращает EDataValidationResult::Invalid
136             Если (UObjectRedirector* ThisRedirector = Cast<UObjectRedirector>(InAsset))
139               Объявляет — bool bIsRedirectorReferringToRedirectedLocation = false;
140               Если (LocalizedAssetData.IsRedirector())
142                 Если (UObject* ThisDestinationObject = ThisRedirector->DestinationObject)
144                   Объявляет — FString ThisDestinationLocalizedObjectPath;
145                   Если (FPackageLocalizationUtil::ConvertSourceToLocalized(ThisDestinationObject->GetPathName(), CultureName, ThisDestinationLocalizedObjectPath))
147                     Объявляет — FString LocalizedRedirectorDest;
148                     Если (LocalizedAssetData.GetTagValue(TEXT("DestinationObject"), LocalizedRedirectorDest))
150                       Вызывает ConstructorHelpers::StripObjectClass(LocalizedRedirectorDest)
152                       Записывает в bIsRedirectorReferringToRedirectedLocation значение (ThisDestinationLocalizedObjectPath == LocalizedRedirectorDest)
158               Если (!bIsRedirectorReferringToRedirectedLocation)
160                 Вызывает AssetFails(InAsset, FText::Format(LOCTEXT("LocalizationError_SourceIsRedirector", "Source asset is a redirector but has a localized asset for '{0}'. Did you forget to rename the localized assets too?"), FText::FromString(CultureName)))
163                 Возвращает EDataValidationResult::Invalid
168             Если (LocalizedAssetData.AssetClassPath != InAsset->GetClass()->GetClassPathName())
170               Вызывает AssetFails(InAsset, FText::Format(LOCTEXT("LocalizationError_SourceTypeMismatchWithLocalizedAsset", "Source asset is of type '{0}', but its localized asset for '{1}' is of type '{2}'. A localized asset must have the same type as its source asset!"), FText::FromString(InAsset->GetClass()->GetPathName()), FText::FromString(CultureName), FText::FromString(LocalizedAssetData.AssetClassPath.ToString())))
173               Возвращает EDataValidationResult::Invalid
179       Вызывает AssetPasses(InAsset)
180       Возвращает EDataValidationResult::Valid
185 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-168723"></a>

## UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Localization.cpp, строка 188 · function

```
const TArray<FString> * UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot(const FString & InLocalizedRootPath)
```

AST · строки 188–216

```
190 Если (const TArray<FString>* CachedCultures = CachedCulturesForLocalizedRoots.Find(InLocalizedRootPath))
192   Возвращает CachedCultures
195 Объявляет — FString LocalizedRootPathFilePath;
196 Если (FPackageName::TryConvertLongPackageNameToFilename(InLocalizedRootPath, LocalizedRootPathFilePath))
198   Объявляет — TArray<FString> CultureNames;
199   Вызывает IFileManager::Get().IterateDirectory(*LocalizedRootPathFilePath, [&CultureNames](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { // UE localization resource folders use "en-US" style while ICU uses "en_US" FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory); FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder); CultureNames.AddUnique(MoveTemp(CanonicalName)); } return true; })
210   Вызывает CultureNames.Sort()
212   Возвращает &CachedCulturesForLocalizedRoots.Add(InLocalizedRootPath, MoveTemp(CultureNames))
215 Возвращает nullptr
```

<a id="sym-168724"></a>

## UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot::__anon4e5218240102

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Localization.cpp, строка 200 · function

```
UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot::__anon4e5218240102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 200–209

```
199 Захват лямбды — [&CultureNames]
201 Если (bIsDirectory)
204   Объявляет — FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory);
205   Объявляет — FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder);
206   Вызывает CultureNames.AddUnique(MoveTemp(CanonicalName))
208 Возвращает true
```

<a id="sym-168725"></a>

## UEditorValidator_Material::UEditorValidator_Material

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 23 · function

```
UEditorValidator_Material::UEditorValidator_Material()
```

AST · строки 23–81

```
24 Инициализирует — : Super()
26 Если (GetDefault<UDataValidationSettings>()->bEnableMaterialValidation)
28   Перебор — for (const FMaterialEditorValidationPlatform& Config: GetDefault<UDataValidationSettings>()->MaterialValidationPlatforms)
30     Объявляет — FShaderValidationPlatform Platform = {};
31     Записывает в Platform.ShaderPlatformName значение Config.ShaderPlatform.Name
33     Объявляет — bool bValidShaderPlatform = false;
34     Если (Config.ShaderPlatform.Name == FMaterialEditorValidationShaderPlatform::MaxRHIShaderPlatformName)
36       Записывает в Platform.ShaderPlatform значение GMaxRHIShaderPlatform
37       Записывает в bValidShaderPlatform значение true
39     Иначе
41       Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ++ShaderPlatformIndex)
43         Объявляет — const EShaderPlatform ShaderPlatform = static_cast<EShaderPlatform>(ShaderPlatformIndex);
45         Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) && FDataDrivenShaderPlatformInfo::CanUseForMaterialValidation(ShaderPlatform) && FDataDrivenShaderPlatformInfo::GetName(ShaderPlatform) == Config.ShaderPlatform.Name)
49           Записывает в Platform.ShaderPlatform значение ShaderPlatform
50           Записывает в bValidShaderPlatform значение true
51           Выходит из ближайшего цикла или switch — break;
56     Если (!bValidShaderPlatform)
58       Вызывает UE_LOGF(LogContentValidation, Warning, "Material asset validation shader platform '%ls' is not available, skipping.", *Config.ShaderPlatform.Name.ToString())
59       Переходит к следующей итерации — continue;
62     Выбор ветви — switch (Config.FeatureLevel)
64       Ветка EMaterialEditorValidationFeatureLevel::CurrentMaxFeatureLevel
64         Записывает в Platform.FeatureLevel значение GMaxRHIFeatureLevel
64         Выходит из ближайшего цикла или switch — break;
65       Ветка EMaterialEditorValidationFeatureLevel::ES3_1
65         Записывает в Platform.FeatureLevel значение ERHIFeatureLevel::ES3_1
65         Выходит из ближайшего цикла или switch — break;
66       Ветка EMaterialEditorValidationFeatureLevel::SM5
66         Записывает в Platform.FeatureLevel значение ERHIFeatureLevel::SM5
66         Выходит из ближайшего цикла или switch — break;
67       Ветка EMaterialEditorValidationFeatureLevel::SM6
67         Записывает в Platform.FeatureLevel значение ERHIFeatureLevel::SM6
67         Выходит из ближайшего цикла или switch — break;
70     Выбор ветви — switch (Config.MaterialQualityLevel)
72       Ветка EMaterialEditorValidationQualityLevel::Low
72         Записывает в Platform.MaterialQualityLevel значение EMaterialQualityLevel::Low
72         Выходит из ближайшего цикла или switch — break;
73       Ветка EMaterialEditorValidationQualityLevel::Medium
73         Записывает в Platform.MaterialQualityLevel значение EMaterialQualityLevel::Medium
73         Выходит из ближайшего цикла или switch — break;
74       Ветка EMaterialEditorValidationQualityLevel::High
74         Записывает в Platform.MaterialQualityLevel значение EMaterialQualityLevel::High
74         Выходит из ближайшего цикла или switch — break;
75       Ветка EMaterialEditorValidationQualityLevel::Epic
75         Записывает в Platform.MaterialQualityLevel значение EMaterialQualityLevel::Epic
75         Выходит из ближайшего цикла или switch — break;
78     Вызывает ValidationPlatforms.Add(Platform)
```

<a id="sym-168726"></a>

## UEditorValidator_Material::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 83 · function

```
bool UEditorValidator_Material::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 83–120

```
85 Если (!bCVarEdAllowMaterialValidator.GetValueOnAnyThread() && (InContext.GetValidationUsecase() == EDataValidationUsecase::Save || InContext.GetValidationUsecase() == EDataValidationUsecase::Commandlet))
88   Возвращает false
91 Если (ValidationPlatforms.IsEmpty())
93   Возвращает false
96 Объявляет — const UMaterial* OriginalMaterial = Cast<UMaterial>(InAsset);
97 Если (OriginalMaterial)
100   Возвращает true
103 Объявляет — const UMaterialInstance* OriginalMaterialInstance = Cast<UMaterialInstance>(InAsset);
104 Если (OriginalMaterialInstance)
106   Объявляет — FMaterialInheritanceChain Chain;
107   Вызывает OriginalMaterialInstance->GetMaterialInheritanceChain(Chain)
109   Перебор — for (const UMaterialInstance* MaterialInstance: Chain.MaterialInstances)
111     Если (MaterialInstance->HasStaticParameters())
114       Возвращает true
119 Возвращает false
```

<a id="sym-168727"></a>

## UEditorValidator_Material::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 122 · function

```
EDataValidationResult UEditorValidator_Material::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 122–287

```
124 Объявляет — UMaterialInstance* OriginalMaterialInstance = Cast<UMaterialInstance>(InAsset);
125 Объявляет — UMaterial* OriginalMaterial = OriginalMaterialInstance ? OriginalMaterialInstance->GetMaterial() : Cast<UMaterial>(InAsset);
127 Если (!ensureAlways(OriginalMaterial))
129   Возвращает EDataValidationResult::NotValidated
132 Объявляет — const bool bAllowCompilingShaders = GetDefault<UDataValidationSettings>()->bMaterialValidationAllowCompilingShaders;
133 Объявляет — const bool bShowWarningsWhenNotCompilingShaders = GetDefault<UDataValidationSettings>()->bMaterialValidationShowWarningsWhenNotCompilingShaders;
135 Объявляет — bool bTranslationFailed = false;
136 Объявляет — TArray<int32> RetryWithCompilation;
137 Объявляет — TMap<FString, TArray<FName>> TranslationErrorMap;
139 Объявляет — TArray<FMaterialResource*> TranslationResources;
140 Цикл — for (int32 ValidationPlatformIndex = 0; ValidationPlatformIndex < ValidationPlatforms.Num(); ++ValidationPlatformIndex)
142   Объявляет — const FShaderValidationPlatform& ValidationPlatform = ValidationPlatforms[ValidationPlatformIndex];
144   Объявляет — FMaterialResource* MaterialResource = FindOrCreateMaterialResource(TranslationResources, OriginalMaterial, OriginalMaterialInstance, ValidationPlatform.ShaderPlatform, ValidationPlatform.MaterialQualityLevel);
146   Объявляет — FMaterialAnalysisResult Result;
148   Объявляет — const bool bValidationMode = !bAllowCompilingShaders;
149   Вызывает OriginalMaterial->AnalyzeMaterialTranslationOutput(MaterialResource, ValidationPlatform.ShaderPlatform, bValidationMode, Result)
151   Если (!Result.bTranslationSuccess)
153     Перебор — for (const FString& ErrorText: MaterialResource->GetCompileErrors())
155       Вызывает TranslationErrorMap.FindOrAdd(ErrorText).AddUnique(ValidationPlatform.ShaderPlatformName)
158     Если (MaterialResource->GetCompileErrors().IsEmpty())
160       Вызывает AssetFails(InAsset, LOCTEXT("MaterialValidator_TranslationFailedButNoError", "Material translation failed with no error."))
163     Записывает в bTranslationFailed значение true
165   Иначе
167     Объявляет — const uint32 MaxSamplers = FDataDrivenShaderPlatformInfo::GetMaxSamplers(ValidationPlatform.ShaderPlatform);
169     Объявляет — const bool bTooManyEstimatedSamplers = Result.EstimatedNumTextureSamplesVS > MaxSamplers || Result.EstimatedNumTextureSamplesPS > MaxSamplers;
171     Если (bAllowCompilingShaders && bTooManyEstimatedSamplers)
173       Вызывает RetryWithCompilation.Add(ValidationPlatformIndex)
175     Иначе
175       Если (bShowWarningsWhenNotCompilingShaders)
179         Если (Result.EstimatedNumTextureSamplesVS > MaxSamplers)
181           Вызывает AssetWarning(InAsset, FText::Format( LOCTEXT("MaterialValidator_EstimatedVSOverPlatformLimit", "Estimated amount of VS samplers ({0}) is larger than supported on shader platform ({1}), shader will likely not compile for a shader platform '{2}'."), Result.EstimatedNumTextureSamplesVS, MaxSamplers, FText::FromName(ValidationPlatform.ShaderPlatformName) ))
187         Если (Result.EstimatedNumTextureSamplesPS > MaxSamplers)
189           Вызывает AssetWarning(InAsset, FText::Format( LOCTEXT("MaterialValidator_EstimatedPSOverPlatformLimit", "Estimated amount of PS samplers ({0}) is larger than supported on shader platform ({1}), shader will likely not compile for a shader platform '{2}'."), Result.EstimatedNumTextureSamplesPS, MaxSamplers, FText::FromName(ValidationPlatform.ShaderPlatformName) ))
198 Если (!TranslationErrorMap.IsEmpty())
200   Перебор — for (const TPair<FString, TArray<FName>>& ErrorAndPlatforms: TranslationErrorMap)
202     Объявляет — TStringBuilder<128> PlatformsString;
203     Перебор — for (const FName& Platform: ErrorAndPlatforms.Value)
205       Если (PlatformsString.Len() != 0)
207         Обновляет PlatformsString операцией += с TEXT(", ")
209       Обновляет PlatformsString операцией += с Platform.ToString()
211     Вызывает AssetFails(InAsset, FText::Format( LOCTEXT("MaterialValidator_TranslationError", "Failed to translate Material for platform(s) {0} due to '{1}'."), FText::FromStringView(PlatformsString.ToView()), FText::FromString(ErrorAndPlatforms.Key) ))
218 Вызывает FMaterial::DeferredDeleteArray(TranslationResources)
220 Если (bTranslationFailed)
222   Возвращает EDataValidationResult::Invalid
225 Если (RetryWithCompilation.IsEmpty())
227   Возвращает EDataValidationResult::Valid
232 Объявляет — UMaterialInstance* MaterialInstance = DuplicateMaterialInstance(OriginalMaterialInstance);
233 Объявляет — UMaterial* Material = MaterialInstance ? MaterialInstance->GetMaterial() : DuplicateMaterial(OriginalMaterial);
234 Если (!ensureAlways(OriginalMaterial) || !ensureAlways(Material))
236   Возвращает EDataValidationResult::NotValidated
239 Объявляет — TArray<FMaterialResource*> CompilationResources;
240 Объявляет — TMap<FMaterialResource*, TArray<FName>> ResourceToShaderPlatformNames;
242 Перебор — for (const int32 ValidationPlatformIndex: RetryWithCompilation)
244   Объявляет — const FShaderValidationPlatform& ValidationPlatform = ValidationPlatforms[ValidationPlatformIndex];
245   Объявляет — FMaterialResource* CurrentResource = FindOrCreateMaterialResource(CompilationResources, Material, MaterialInstance, ValidationPlatform.ShaderPlatform, ValidationPlatform.MaterialQualityLevel);
247   Если (ensure(CurrentResource))
249     Вызывает CurrentResource->CacheShaders()
250     Вызывает ResourceToShaderPlatformNames.FindOrAdd(CurrentResource).Add(ValidationPlatform.ShaderPlatformName)
254 Если (CompilationResources.IsEmpty())
256   Возвращает EDataValidationResult::NotValidated
259 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
261 Объявляет — bool bCompileErrors = false;
262 Перебор — for (FMaterialResource* Resource: CompilationResources)
264   Если (!Resource->IsCompilationFinished())
266     Вызывает UE_LOGF(LogContentValidation, Warning, "Shader compilation was expected to be finished, but was not finished.")
269   Объявляет — TArray<FName>* ShaderPlatformNames = ResourceToShaderPlatformNames.Find(Resource);
270   Объявляет — const FString ShaderPlatformNameString = ShaderPlatformNames ? FString::JoinBy(*ShaderPlatformNames, TEXT(", "), [](const FName& Name) -> FString {return Name.ToString();}) : TEXT("Unknown");
272   Перебор — for (const FString& ErrorText: Resource->GetCompileErrors())
274     Вызывает AssetFails(InAsset, FText::Format( LOCTEXT("MaterialValidator_CompilationError", "Failed to compile Material for platform {0} due to '{1}'."), FText::FromString(ShaderPlatformNameString), FText::FromString(ErrorText) ))
278     Записывает в bCompileErrors значение true
282 Вызывает ResourceToShaderPlatformNames.Empty()
284 Вызывает FMaterial::DeferredDeleteArray(CompilationResources)
286 Возвращает bCompileErrors ? EDataValidationResult::Invalid : EDataValidationResult::Valid
```

<a id="sym-168728"></a>

## UEditorValidator_Material::ValidateLoadedAsset_Implementation::__anon8a413b6a0102

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 270 · function

```
FString UEditorValidator_Material::ValidateLoadedAsset_Implementation::__anon8a413b6a0102(const FName& Name)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — []
270 Возвращает Name.ToString()
```

<a id="sym-168729"></a>

## UEditorValidator_Material::DuplicateMaterial

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 289 · function

```
UMaterial * UEditorValidator_Material::DuplicateMaterial(UMaterial * OriginalMaterial)
```

AST · строки 289–297

```
291 Если (!OriginalMaterial)
293   Возвращает nullptr
296 Возвращает static_cast<UMaterial*>(StaticDuplicateObject(OriginalMaterial, GetTransientPackage(), NAME_None, ~RF_Standalone, UValidationMaterial::StaticClass()))
```

<a id="sym-168730"></a>

## UEditorValidator_Material::DuplicateMaterialInstance

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 299 · function

```
UMaterialInstance * UEditorValidator_Material::DuplicateMaterialInstance(UMaterialInstance * OriginalMaterialInstance)
```

AST · строки 299–347

```
301 Если (!OriginalMaterialInstance)
303   Возвращает nullptr
306 Объявляет — TArray<UMaterialInstance*> DuplicatedMaterialInstances;
308 Объявляет — FMaterialInheritanceChain Chain;
309 Вызывает OriginalMaterialInstance->GetMaterialInheritanceChain(Chain)
311 Перебор — for (const UMaterialInstance* MaterialInstance: Chain.MaterialInstances)
314   Если (!MaterialInstance->HasStaticParameters())
316     Переходит к следующей итерации — continue;
319   Объявляет — UMaterialInstance* DuplicatedMaterialInstance = Cast<UMaterialInstance>(StaticDuplicateObject(MaterialInstance, GetTransientPackage(), NAME_None, ~RF_Standalone, MaterialInstance->GetClass()));
321   Вызывает DuplicatedMaterialInstances.Add(DuplicatedMaterialInstance)
325 Если (ensureAlways(DuplicatedMaterialInstances.Num() > 0))
327   Объявляет — UMaterial* DuplicatedMaterial = DuplicateMaterial(OriginalMaterialInstance->GetMaterial());
329   Цикл — for (int32 i = 0; i < DuplicatedMaterialInstances.Num(); ++i)
331     Если (i + 1 < DuplicatedMaterialInstances.Num())
333       Записывает в DuplicatedMaterialInstances[i]->Parent значение DuplicatedMaterialInstances[i + 1]
335     Иначе
337       Записывает в DuplicatedMaterialInstances[i]->Parent значение DuplicatedMaterial
341   Возвращает DuplicatedMaterialInstances[0]
343 Иначе
345   Возвращает nullptr
```

<a id="sym-168731"></a>

## FValidationMaterial::FValidationMaterial

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 352 · prototype

```
FValidationMaterial::FValidationMaterial()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168732"></a>

## FValidationMaterial::~FValidationMaterial

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 353 · prototype

```
FValidationMaterial::~FValidationMaterial()
```

Явное объявление · строки 353–353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168733"></a>

## FValidationMaterial::IsPersistent

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 355 · function

```
bool FValidationMaterial::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–355

```
355 Возвращает false
```

<a id="sym-168734"></a>

## FValidationMaterial::GetAssetName

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 356 · function

```
FString FValidationMaterial::GetAssetName() const
```

AST · строки 356–356

```
356 Возвращает FString::Printf(TEXT("Validation:%s"), *FMaterialResource::GetAssetName())
```

<a id="sym-168735"></a>

## FValidationMaterial::IsPreview

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 357 · function

```
bool FValidationMaterial::IsPreview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 357–357

```
357 Возвращает true
```

<a id="sym-168736"></a>

## UValidationMaterial::AllocateResource

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 360 · function

```
FMaterialResource * UValidationMaterial::AllocateResource()
```

AST · строки 360–363

```
362 Возвращает new FValidationMaterial()
```

<a id="sym-168737"></a>

## FMaterialEditorValidationPlatformCustomization::FMaterialEditorValidationPlatformCustomization

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 368 · function

```
FMaterialEditorValidationPlatformCustomization::FMaterialEditorValidationPlatformCustomization()
```

AST · строки 368–387

```
369 Инициализирует — : MaxRHIShaderPlatform(MakeShared<EShaderPlatform>(SP_NumPlatforms))
371 Цикл — for (int32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ++ShaderPlatformIndex)
373   Объявляет — const EShaderPlatform ShaderPlatform = static_cast<EShaderPlatform>(ShaderPlatformIndex);
375   Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) && FDataDrivenShaderPlatformInfo::CanUseForMaterialValidation(ShaderPlatform))
377     Вызывает ValidationShaderPlatforms.Add(MakeShared<EShaderPlatform>(ShaderPlatform))
381 Вызывает ValidationShaderPlatforms.StableSort([this](const TSharedPtr<EShaderPlatform>& A, const TSharedPtr<EShaderPlatform>& B) { return GetShaderPlatformFriendlyName(A).CompareTo(GetShaderPlatformFriendlyName(B)) < 0; })
386 Вызывает ValidationShaderPlatforms.Insert(MaxRHIShaderPlatform, 0)
```

<a id="sym-168738"></a>

## FMaterialEditorValidationPlatformCustomization::FMaterialEditorValidationPlatformCustomization::__anon8a413b6a0202

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 382 · function

```
FMaterialEditorValidationPlatformCustomization::FMaterialEditorValidationPlatformCustomization::__anon8a413b6a0202(const TSharedPtr<EShaderPlatform>& A, const TSharedPtr<EShaderPlatform>& B)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [this]
383 Возвращает GetShaderPlatformFriendlyName(A).CompareTo(GetShaderPlatformFriendlyName(B)) < 0
```

<a id="sym-168739"></a>

## FMaterialEditorValidationPlatformCustomization::CustomizeHeader

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 389 · function

```
void FMaterialEditorValidationPlatformCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 389–438

```
391 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialEditorValidationShaderPlatform, Name));
392 Вызывает ensure(PropertyHandle.IsValid())
393 Если (!PropertyHandle.IsValid())
395   Завершает вызов без значения
398 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboBox<TSharedPtr<EShaderPlatform>>) .OptionsSource(&ValidationShaderPlatforms) .InitiallySelectedItem(GetCurrentShaderPlatform(PropertyHandle)) .OnSelectionChanged_Lambda([this, PropertyHandle](TSharedPtr<EShaderPlatform> ShaderPlatformOpt, ESelectInfo::Type SelectionInfo) { if (ShaderPlatformOpt.IsValid() && PropertyHandle.IsValid()) { PropertyHandle->NotifyPreChange(); if (ShaderPlatformOpt == MaxRHIShaderPlatform) { PropertyHandle->SetValue(FMaterialEditorValidationShaderPlatform::MaxRHIShaderPlatformName); } else { PropertyHandle->SetValue(FDataDrivenShaderPlatformInfo::GetName(*ShaderPlatformOpt.Get())); } PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } }) .OnGenerateWidget_Lambda([this](const TSharedPtr<EShaderPlatform>& ShaderPlatformOpt) { return SNew(STextBlock).Text(GetShaderPlatformFriendlyName(ShaderPlatformOpt)); }) .Content() [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text_Lambda([this, PropertyHandle]() { return GetShaderPlatformFriendlyName(GetCurrentShaderPlatform(PropertyHandle)); }) ] ]
```

<a id="sym-168740"></a>

## FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0302

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 409 · function

```
FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0302(TSharedPtr<EShaderPlatform> ShaderPlatformOpt, ESelectInfo::Type SelectionInfo)
```

Лямбда AST · строки 409–423

```
408 Захват лямбды — [this, PropertyHandle]
410 Если (ShaderPlatformOpt.IsValid() && PropertyHandle.IsValid())
412   Вызывает PropertyHandle->NotifyPreChange()
413   Если (ShaderPlatformOpt == MaxRHIShaderPlatform)
415     Вызывает PropertyHandle->SetValue(FMaterialEditorValidationShaderPlatform::MaxRHIShaderPlatformName)
417   Иначе
419     Вызывает PropertyHandle->SetValue(FDataDrivenShaderPlatformInfo::GetName(*ShaderPlatformOpt.Get()))
421   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-168741"></a>

## FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0402

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 425 · function

```
FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0402(const TSharedPtr<EShaderPlatform>& ShaderPlatformOpt)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [this]
426 Возвращает SNew(STextBlock).Text(GetShaderPlatformFriendlyName(ShaderPlatformOpt))
```

<a id="sym-168742"></a>

## FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0502

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 433 · function

```
FMaterialEditorValidationPlatformCustomization::CustomizeHeader::__anon8a413b6a0502()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this, PropertyHandle]
434 Возвращает GetShaderPlatformFriendlyName(GetCurrentShaderPlatform(PropertyHandle))
```

<a id="sym-168743"></a>

## FMaterialEditorValidationPlatformCustomization::CustomizeChildren

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 440 · function

```
void FMaterialEditorValidationPlatformCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 440–442

```
441 Пустое тело функции.
```

<a id="sym-168744"></a>

## FMaterialEditorValidationPlatformCustomization::GetShaderPlatformName

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 448 · function

```
FName FMaterialEditorValidationPlatformCustomization::GetShaderPlatformName(const TSharedPtr<EShaderPlatform> & ShaderPlatformOpt)
```

AST · строки 448–462

```
450 Если (ShaderPlatformOpt == MaxRHIShaderPlatform)
452   Возвращает FMaterialEditorValidationShaderPlatform::MaxRHIShaderPlatformName
454 Иначе
454   Если (ShaderPlatformOpt.IsValid())
456     Возвращает FDataDrivenShaderPlatformInfo::GetName(*ShaderPlatformOpt.Get())
458   Иначе
460     Возвращает FName("Invalid")
```

<a id="sym-168745"></a>

## FMaterialEditorValidationPlatformCustomization::GetShaderPlatformFriendlyName

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 464 · function

```
FText FMaterialEditorValidationPlatformCustomization::GetShaderPlatformFriendlyName(const TSharedPtr<EShaderPlatform> & ShaderPlatformOpt)
```

AST · строки 464–484

```
466 Если (ShaderPlatformOpt == MaxRHIShaderPlatform)
468   Возвращает NSLOCTEXT("AssetValidation", "ShaderPlatform_MaxRHIShaderPlatform", "Current RHI Max Shader Platform")
470 Иначе
470   Если (ShaderPlatformOpt.IsValid())
472     Объявляет — const FText Name = FDataDrivenShaderPlatformInfo::GetFriendlyName(*ShaderPlatformOpt.Get());
473     Если (!Name.IsEmpty())
475       Возвращает Name
478     Возвращает FText::FromName(FDataDrivenShaderPlatformInfo::GetName(*ShaderPlatformOpt.Get()))
480   Иначе
482     Возвращает NSLOCTEXT("AssetValidation", "ShaderPlatform_Invalid", "Invalid")
```

<a id="sym-168746"></a>

## FMaterialEditorValidationPlatformCustomization::GetCurrentShaderPlatform

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 486 · function

```
TSharedPtr<EShaderPlatform> FMaterialEditorValidationPlatformCustomization::GetCurrentShaderPlatform(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 486–501

```
488 Объявляет — FName CurrentShaderPlatformName;
489 Если (PropertyHandle->GetValue(CurrentShaderPlatformName))
491   Перебор — for (const TSharedPtr<EShaderPlatform>& ValidationShaderPlatform : ValidationShaderPlatforms)
493     Если (GetShaderPlatformName(ValidationShaderPlatform) == CurrentShaderPlatformName)
495       Возвращает ValidationShaderPlatform
500 Возвращает TSharedPtr<EShaderPlatform>()
```

<a id="sym-168747"></a>

## FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 507 · function

```
void FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout()
```

AST · строки 507–515

```
509 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
510 Записывает в CustomPropertyTypeLayoutName значение StaticStruct()->GetFName()
511 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([](){return MakeShared<FMaterialEditorValidationPlatformCustomization>();}) )
```

<a id="sym-168748"></a>

## FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout::__anon8a413b6a0602

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 513 · function

```
FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout::__anon8a413b6a0602()
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — []
513 Возвращает MakeShared<FMaterialEditorValidationPlatformCustomization>()
```

<a id="sym-168749"></a>

## FMaterialEditorValidationShaderPlatform::UnregisterCustomPropertyTypeLayout

Plugins/Editor/DataValidation/Source/DataValidation/Private/EditorValidator_Material.cpp, строка 517 · function

```
void FMaterialEditorValidationShaderPlatform::UnregisterCustomPropertyTypeLayout()
```

AST · строки 517–525

```
519 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
520 Если (PropertyModule)
523   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(CustomPropertyTypeLayoutName)
```

<a id="sym-168750"></a>

## UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects

Plugins/Editor/DataValidation/Source/DataValidation/Private/LoadExternalObjectsForValidation.cpp, строка 18 · function

```
UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects(UObject * InAsset,FDataValidationContext & InContext,bool bEnabled)
```

AST · строки 18–115

```
20 Если (!bEnabled || InContext.GetAssociatedExternalObjects().Num() == 0)
22   Завершает вызов без значения
25 Если (UWorld* World = Cast<UWorld>(InAsset); World && World->IsPartitionedWorld())
27   Объявляет — auto RegisterContainerToValidate = [this](UWorld* InWorld, FName InContainerPackageName, FActorDescContainerInstanceCollection& OutRegisteredContainers, const FGuid& InContentBundleGuid = FGuid(), const UExternalDataLayerAsset* InExternalDataLayerAsset = nullptr) { if (OutRegisteredContainers.Contains(InContainerPackageName)) { return; } UActorDescContainerInstance* ContainerInstance = nullptr; if (InWorld != nullptr) { // World is Loaded reuse the ActorDescContainer of the Content Bundle ContainerInstance = InWorld->GetWorldPartition()->FindContainer(InContainerPackageName); } // Even if world is valid, its world partition is not necessarily initialized if (!ContainerInstance) { // Find in memory failed, load the ActorDescContainer ContainerInstance = NewObject<UActorDescContainerInstance>(); UActorDescContainerInstance::FInitializeParams InitializeParams(InContainerPackageName); InitializeParams.ContentBundleGuid = InContentBundleGuid; InitializeParams.ExternalDataLayerAsset = InExternalDataLayerAsset; ContainerInstance->Initialize(InitializeParams); ContainersToUninit.Emplace(ContainerInstance); } else { check(ContainerInstance->GetContentBundleGuid() == InContentBundleGuid); check(ContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset); } OutRegisteredContainers.AddContainer(ContainerInstance); };
61   Объявляет — TSet<FSoftObjectPath> ProcessedExternalDataLayers;
62   Объявляет — FString MapPackageName = World->GetPackage()->GetName();
63   Объявляет — TConstArrayView<FAssetData> ActorsData = InContext.GetAssociatedExternalObjects();
64   Объявляет — FActorDescContainerInstanceCollection ContainersToValidate;
65   Перебор — for (const FAssetData& ActorData : ActorsData)
67     Объявляет — FString ActorPackagePath = ActorData.PackagePath.ToString();
68     Если (ContentBundlePaths::IsAContentBundleExternalActorPackagePath(ActorPackagePath))
70       Объявляет — FStringView ContentBundleMountPoint = FPathViews::GetMountPointNameFromPath(ActorPackagePath);
71       Объявляет — FGuid ContentBundleGuid = ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath(ActorPackagePath);
73       Объявляет — FString ContentBundleContainerPackagePath;
74       Вызывает verify(ContentBundlePaths::BuildActorDescContainerPackagePath(FString(ContentBundleMountPoint), ContentBundleGuid, MapPackageName, ContentBundleContainerPackagePath))
76       Вызывает RegisterContainerToValidate(World, FName(*ContentBundleContainerPackagePath), ContainersToValidate, ContentBundleGuid)
78     Иначе
80       Если (TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(ActorData))
82         Объявляет — bool bIsAlreadyInSet = false;
83         Объявляет — const FSoftObjectPath& ExternalDataLayerPath = ActorDesc->GetExternalDataLayerAsset();
84         Если (ExternalDataLayerPath.IsValid())
86           Вызывает ProcessedExternalDataLayers.Add(ExternalDataLayerPath, &bIsAlreadyInSet)
87           Если (!bIsAlreadyInSet)
89             Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(ExternalDataLayerPath.TryLoad()))
91               Объявляет — const FString EDLContainerPackagePath = FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset, MapPackageName);
92               Вызывает RegisterContainerToValidate(World, FName(*EDLContainerPackagePath), ContainersToValidate, FGuid(), ExternalDataLayerAsset)
96         Иначе
98           Вызывает RegisterContainerToValidate(World, World->GetPackage()->GetFName(), ContainersToValidate)
105   Объявляет — FWorldPartitionLoadingContext::FDeferred LoadingContext;
106   Перебор — for (const FAssetData& ActorData : ActorsData)
108     Если (const FWorldPartitionActorDescInstance* ActorDesc = ContainersToValidate.GetActorDescInstanceByName(ActorData.AssetName))
110       Вызывает ActorRefs.Add(FWorldPartitionReference(&ContainersToValidate, ActorDesc->GetGuid()))
```

<a id="sym-168751"></a>

## UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects::__anon67d722ee0102

Plugins/Editor/DataValidation/Source/DataValidation/Private/LoadExternalObjectsForValidation.cpp, строка 28 · function

```
UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects::__anon67d722ee0102(UWorld* InWorld, FName InContainerPackageName, FActorDescContainerInstanceCollection& OutRegisteredContainers, const FGuid& InContentBundleGuid = FGuid(), const UExternalDataLayerAsset* InExternalDataLayerAsset = nullptr)
```

Лямбда AST · строки 28–59

```
27 Захват лямбды — [this]
29 Если (OutRegisteredContainers.Contains(InContainerPackageName))
31   Завершает вызов без значения
34 Объявляет — UActorDescContainerInstance* ContainerInstance = nullptr;
35 Если (InWorld != nullptr)
38   Записывает в ContainerInstance значение InWorld->GetWorldPartition()->FindContainer(InContainerPackageName)
42 Если (!ContainerInstance)
45   Записывает в ContainerInstance значение NewObject<UActorDescContainerInstance>()
46   Объявляет — UActorDescContainerInstance::FInitializeParams InitializeParams(InContainerPackageName);
47   Записывает в InitializeParams.ContentBundleGuid значение InContentBundleGuid
48   Записывает в InitializeParams.ExternalDataLayerAsset значение InExternalDataLayerAsset
49   Вызывает ContainerInstance->Initialize(InitializeParams)
50   Вызывает ContainersToUninit.Emplace(ContainerInstance)
52 Иначе
54   Вызывает check(ContainerInstance->GetContentBundleGuid() == InContentBundleGuid)
55   Вызывает check(ContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset)
58 Вызывает OutRegisteredContainers.AddContainer(ContainerInstance)
```

<a id="sym-168752"></a>

## UE::DataValidation::FScopedLoadExternalObjects::~FScopedLoadExternalObjects

Plugins/Editor/DataValidation/Source/DataValidation/Private/LoadExternalObjectsForValidation.cpp, строка 117 · function

```
UE::DataValidation::FScopedLoadExternalObjects::~FScopedLoadExternalObjects()
```

AST · строки 117–130

```
121 Объявляет — FWorldPartitionLoadingContext::FDeferred LoadingContext;
122 Вызывает ActorRefs.Empty()
125 Перебор — for (const TStrongObjectPtr<UActorDescContainerInstance>& ContainerToUninit : ContainersToUninit)
127   Вызывает ContainerToUninit->Uninitialize()
129 Вызывает ContainersToUninit.Empty()
```

<a id="sym-168753"></a>

## UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects

Plugins/Editor/DataValidation/Source/DataValidation/Private/LoadExternalObjectsForValidation.h, строка 19 · prototype

```
UE::DataValidation::FScopedLoadExternalObjects::FScopedLoadExternalObjects(UObject * InAsset,FDataValidationContext & InContext,bool bEnabled)
```

[Разбор связанной реализации](symbols-0169.md#sym-168750)

<a id="sym-168754"></a>

## UE::DataValidation::FScopedLoadExternalObjects::~FScopedLoadExternalObjects

Plugins/Editor/DataValidation/Source/DataValidation/Private/LoadExternalObjectsForValidation.h, строка 20 · prototype

```
UE::DataValidation::FScopedLoadExternalObjects::~FScopedLoadExternalObjects()
```

[Разбор связанной реализации](symbols-0169.md#sym-168752)

<a id="sym-168755"></a>

## UPackageFileValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.cpp, строка 18 · function

```
bool UPackageFileValidator::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * Asset,FDataValidationContext & Context) const
```

AST · строки 18–59

```
21 Если (Context.GetValidationUsecase() == EDataValidationUsecase::Save)
23   Возвращает false
26 Если (Asset == nullptr)
28   Возвращает false
32 Объявляет — UPackage* Package = Asset->GetPackage();
33 Если (Package == nullptr)
35   Возвращает false
39 Если (Package->GetFName().IsNone())
41   Возвращает false
45 Если (Package->HasAnyPackageFlags(PKG_InMemoryOnly) || Package->HasAnyPackageFlags(PKG_TransientFlags) || Package == GetTransientPackage())
47   Возвращает false
52 Объявляет — FPackagePath PackagePath;
53 Если (!TryResolvePackagePath(Package->GetFName(), PackagePath))
55   Возвращает false
58 Возвращает true
```

<a id="sym-168756"></a>

## UPackageFileValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.cpp, строка 61 · function

```
EDataValidationResult UPackageFileValidator::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * Asset,FDataValidationContext & Context)
```

AST · строки 61–90

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageFileValidator::ValidateLoadedAsset_Implementation)
65 Вызывает check(Asset->GetPackage())
66 Объявляет — const FName PackageName = Asset->GetPackage()->GetFName();
68 Объявляет — FPackagePath PackagePath;
69 Вызывает ensure(TryResolvePackagePath(PackageName, PackagePath))
71 Объявляет — TUniquePtr<FArchive> PackageAr(IFileManager::Get().CreateFileReader(*PackagePath.GetLocalFullPath(), FILEREAD_Silent));
72 Если (!PackageAr.IsValid())
74   Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("FailedPkgOpen", "{0} Unable to open for reading"), FText::FromName(PackageName)))
75   Возвращает EDataValidationResult::Invalid
78 Объявляет — FPackageFileSummary Summary;
79 Если (!ValidatePackageSummary(PackageName, *PackageAr, Context, Summary))
81   Возвращает EDataValidationResult::Invalid
84 Если (Summary.PayloadTocOffset > 0 && !ValidatePackageTrailer(PackageName, *PackageAr, Context))
86   Возвращает EDataValidationResult::Invalid
89 Возвращает EDataValidationResult::Valid
```

<a id="sym-168757"></a>

## UPackageFileValidator::ValidatePackageSummary

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.cpp, строка 92 · function

```
bool UPackageFileValidator::ValidatePackageSummary(FName PackageName,FArchive & Ar,FDataValidationContext & Context,FPackageFileSummary & OutSummary)
```

AST · строки 92–128

```
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageFileValidator::ValidatePackageSummary)
96 Объявляет — const int64 TagOffset = Ar.TotalSize() - sizeof(uint32);
97 Вызывает Ar.Seek(TagOffset)
99 Объявляет — uint32 Tag = 0;
100 Операция — Ar << Tag
102 Если (Tag != PACKAGE_FILE_TAG || Ar.IsError())
104   Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPkgTag", "{0} The end of package tag is not valid, the file is probably corrupt"), FText::FromName(PackageName)))
105   Возвращает false
108 Вызывает Ar.Seek(0)
110 Операция — Ar << OutSummary
112 Если (Ar.IsError() || OutSummary.Tag != PACKAGE_FILE_TAG)
114   Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPkgSummary", "{0} Failed to read the package file summary, the file is probably corrupt"), FText::FromName(PackageName)))
115   Возвращает false
118 Если (OutSummary.IsFileVersionTooOld())
120   Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("PkgOutOfDate", "{0} is out of date and is not backwards compatible with the current process. Min Required Version: {1}  Package Version: {2}"), FText::FromName(PackageName), (int32)VER_UE4_OLDEST_LOADABLE_PACKAGE, OutSummary.GetFileVersionUE().FileVersionUE4))
124   Возвращает false
127 Возвращает true
```

<a id="sym-168758"></a>

## UPackageFileValidator::ValidatePackageTrailer

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.cpp, строка 130 · function

```
bool UPackageFileValidator::ValidatePackageTrailer(FName PackageName,FArchive & Ar,FDataValidationContext & Context)
```

AST · строки 130–178

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageFileValidator::ValidatePackageTrailer)
134 Объявляет — using namespace UE;
136 Объявляет — FPackageTrailer Trailer;
137 Если (!FPackageTrailer::TryLoadFromArchive(Ar, Trailer))
139   Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPkgTrailer", "{0} Failed to read the package trailer, the file is probably corrupt"), FText::FromName(PackageName)))
140   Возвращает false
143 Объявляет — TArray<FIoHash> LocalPayloads = Trailer.GetPayloads(EPayloadStorageType::Local);
145 Перебор — for (const FIoHash& Id : LocalPayloads)
147   Объявляет — FCompressedBuffer Payload = Trailer.LoadLocalPayload(Id, Ar);
148   Если (Payload.IsNull())
150     Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPayload", "{0} Failed to read the payload {1}, the file is probably corrupt"), FText::FromName(PackageName), FText::FromString(LexToString(Id))))
151     Возвращает false
154   Если (Id != Payload.GetRawHash())
156     Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPayloadId", "{0} Failed to read the payload {1}, the file is probably corrupt"), FText::FromName(PackageName), FText::FromString(LexToString(Id))))
157     Возвращает false
160   Если (bValidatePayloadHashes)
162     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPackageFileValidator::ValidatePackageTrailer::HashPayload)
164     Объявляет — FIoHash PayloadHash = FIoHash::HashBuffer(Payload.Decompress());
165     Если (Id != PayloadHash)
167       Вызывает AssetFails(nullptr, FText::Format(LOCTEXT("BadPayloadData", "{0} The payload data did not match it's stored hash {1} vs {2}, the file is probably corrupt"), FText::FromName(PackageName), FText::FromString(LexToString(Id)), FText::FromString(LexToString(PayloadHash))))
172       Возвращает false
177 Возвращает true
```

<a id="sym-168759"></a>

## UPackageFileValidator::TryResolvePackagePath

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.cpp, строка 180 · function

```
bool UPackageFileValidator::TryResolvePackagePath(FName PackageName,FPackagePath & OutPackagePath) const
```

AST · строки 180–194

```
182 Объявляет — FPackagePath PackagePath;
183 Если (!FPackagePath::TryFromPackageName(PackageName, PackagePath))
185   Возвращает false
188 Если (!IPackageResourceManager::Get().DoesPackageExist(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header, &OutPackagePath))
190   Возвращает false
193 Возвращает true
```

<a id="sym-168760"></a>

## UPackageFileValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.h, строка 27 · prototype

```
UE_API bool UPackageFileValidator::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * Asset,FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168755)

<a id="sym-168761"></a>

## UPackageFileValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.h, строка 28 · prototype

```
UE_API EDataValidationResult UPackageFileValidator::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * Asset,FDataValidationContext & Context)
```

[Разбор связанной реализации](symbols-0169.md#sym-168756)

<a id="sym-168762"></a>

## UPackageFileValidator::ValidatePackageSummary

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.h, строка 32 · prototype

```
UE_API bool UPackageFileValidator::ValidatePackageSummary(FName PackageName,FArchive & Ar,FDataValidationContext & Context,FPackageFileSummary & OutSummary)
```

[Разбор связанной реализации](symbols-0169.md#sym-168757)

<a id="sym-168763"></a>

## UPackageFileValidator::ValidatePackageTrailer

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.h, строка 33 · prototype

```
UE_API bool UPackageFileValidator::ValidatePackageTrailer(FName PackageName,FArchive & Ar,FDataValidationContext & Context)
```

[Разбор связанной реализации](symbols-0169.md#sym-168758)

<a id="sym-168764"></a>

## UPackageFileValidator::TryResolvePackagePath

Plugins/Editor/DataValidation/Source/DataValidation/Private/PackageFileValidator.h, строка 35 · prototype

```
UE_API bool UPackageFileValidator::TryResolvePackagePath(FName PackageName,FPackagePath & OutPackagePath) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168759)

<a id="sym-168765"></a>

## UWorldPartitionChangelistValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 30 · function

```
bool UWorldPartitionChangelistValidator::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 30–33

```
32 Возвращает (InAsset != nullptr) && (UDataValidationChangelist::StaticClass() == InAsset->GetClass())
```

<a id="sym-168766"></a>

## UWorldPartitionChangelistValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 35 · function

```
EDataValidationResult UWorldPartitionChangelistValidator::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 35–55

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionChangelistValidator::ValidateLoadedAsset_Implementation)
39 Объявляет — UDataValidationChangelist* ChangeList = CastChecked<UDataValidationChangelist>(InAsset);
41 Вызывает ValidateActorsAndDataLayersFromChangeList(ChangeList)
42 Выбор ветви — switch (GetValidationResult())
44   Ветка EDataValidationResult::Invalid
45     Вызывает AssetFails(InAsset, LOCTEXT("WorldPartitionValidationFail", "This changelist contains modifications that aren't valid at the world partition level. Please see the message log for the errors preceding this message."))
47     Выходит из ближайшего цикла или switch — break;
48   Ветка EDataValidationResult::Valid
49   Ветка EDataValidationResult::NotValidated
50     Вызывает AssetPasses(InAsset)
51     Выходит из ближайшего цикла или switch — break;
54 Возвращает GetValidationResult()
```

<a id="sym-168767"></a>

## UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 60 · function

```
void UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList(UDataValidationChangelist * Changelist)
```

AST · строки 60–277

```
63 Объявляет — TMap<FTopLevelAssetPath, TSet<FAssetData>> MapToActorsFiles;
64 Объявляет — auto TryAssociateActorToMap = [&MapToActorsFiles](const FAssetData& AssetData) -> UClass* { // Check that the asset is an actor if (FWorldPartitionActorDescUtils::IsValidActorDescriptorFromAssetData(AssetData)) { // WorldPartition actors are all in OFPA mode so they're external
			// Extract the MapName from the ObjectPath (<PathToPackage>.<MapName>:<Level>.<ActorName>)
			FSoftObjectPath ActorPath = AssetData.GetSoftObjectPath();
			FTopLevelAssetPath MapAssetName = ActorPath.GetAssetPath();

			TSet<FAssetData>* ActorFiles = MapToActorsFiles.Find(MapAssetName);

			if (!ActorFiles)
			{
				FName PackageName = ActorPath.GetLongPackageFName();
				if (FPackageName::IsValidLongPackageName(PackageName.ToString()))
				{
					if (ULevel::GetIsLevelPartitionedFromPackage(PackageName))
					{
						ActorFiles = &MapToActorsFiles.Add(MapAssetName);
					}
				}
				else
				{
					UE_LOGF(LogContentValidation, Log, "ValidateActorsAndDataLayersFromChangeList found a map with invalid path '%ls'. It may be in an umounted content folder. Referencing actor package: %ls", *PackageName.ToString(), *AssetData.PackageName.ToString()); } } if (ActorFiles) // A null Files indicates a World not using World Partition and OFPA { ActorFiles->Add(AssetData); return FWorldPartitionActorDescUtils::GetActorNativeClassFromAssetData(AssetData); } } return nullptr; };
102 Объявляет — UEditorValidatorSubsystem* EditorValidationSubsystem = GEditor ? GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>() : nullptr;
103 Объявляет — FValidateAssetsSettings Settings;
104 Объявляет — FDataValidationContext ValidationContext(false, Settings.ValidationUsecase, {});
106 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
107 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
108 Перебор — for (FName PackageName : Changelist->ModifiedPackageNames)
110   Объявляет — TArray<FAssetData> PackageAssetsData;
111   Вызывает USourceControlHelpers::GetAssetDataFromPackage(PackageName.ToString(), PackageAssetsData)
113   Перебор — for (FAssetData& AssetData : PackageAssetsData)
115     Если (!EditorValidationSubsystem || EditorValidationSubsystem->ShouldValidateAsset(AssetData, Settings, ValidationContext))
117       Если (UClass* ActorNativeClass = TryAssociateActorToMap(AssetData))
119         Записывает в bSubmittingWorldDataLayers значение ActorNativeClass->IsChildOf<AWorldDataLayers>()
121       Иначе
121         Если (UClass* AssetClass = AssetData.GetClass())
123           Если (AssetClass->IsChildOf<UDataLayerAsset>())
125             Объявляет — TArray<FName> ReferencerNames;
126             Вызывает AssetRegistry.GetReferencers(AssetData.PackageName, ReferencerNames, UE::AssetRegistry::EDependencyCategory::All)
128             Объявляет — FARFilter Filter;
129             Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
130             Записывает в Filter.PackageNames значение MoveTemp(ReferencerNames)
132             Объявляет — TArray<FAssetData> DataLayerReferencers;
133             Вызывает AssetRegistry.GetAssets(Filter, DataLayerReferencers)
135             Перебор — for (const FAssetData& DataLayerReferencer : DataLayerReferencers)
137               Объявляет — UClass* ReferencerAssetClass = DataLayerReferencer.GetClass();
138               Если (ReferencerAssetClass && ReferencerAssetClass->IsChildOf<AWorldDataLayers>())
140                 Вызывает TryAssociateActorToMap(DataLayerReferencer)
144             Вызывает RelevantDataLayerAssets.Add(AssetData.PackageName.ToString())
146           Иначе
146             Если (AssetClass->IsChildOf<UDataLayerInstance>())
148               Вызывает RelevantExternalPackageDataLayerInstances.Add(AssetData.PackageName.ToString())
150             Иначе
150               Если (AssetClass->IsChildOf<UWorld>())
152                 Если (ULevel::GetIsLevelPartitionedFromPackage(PackageName))
154                   Вызывает MapToActorsFiles.FindOrAdd(AssetData.GetSoftObjectPath().GetAssetPath())
162 Объявляет — auto RegisterContainerToValidate = [](UWorld* InWorld, FName InContainerPackageName, FActorDescContainerInstanceCollection& OutRegisteredContainers, TArray<UActorDescContainerInstance*>& OutNewlyCreatedContainers, const FGuid& InContentBundleGuid = FGuid(), const UExternalDataLayerAsset* InExternalDataLayerAsset = nullptr) { if (OutRegisteredContainers.Contains(InContainerPackageName)) { return; } UActorDescContainerInstance* ContainerInstance = nullptr; if (InWorld != nullptr && InWorld->GetWorldPartition()->IsInitialized() && InWorld->GetWorldPartition()->IsMainWorldPartition()) { // World is Loaded reuse the ActorDescContainer (Can be Main world package or one of the Content Bundle packages associated with main world) // Only reuse Main world partiton worlds because streaming generation expects the top level container to always be a Main container. // It is possible that InWorld is a LevelInstance edit world in which case we don't want to use its loaded ContainerInstance and instead create a new one ContainerInstance = InWorld->GetWorldPartition()->FindContainer(InContainerPackageName); } // Even if world is valid, its world partition is not necessarily initialized if (!ContainerInstance) { // Find in memory failed, load the ActorDescContainerInstance ContainerInstance = NewObject<UActorDescContainerInstance>(); UActorDescContainerInstance::FInitializeParams InitializeParams(InContainerPackageName); InitializeParams.ContentBundleGuid = InContentBundleGuid; InitializeParams.ExternalDataLayerAsset = InExternalDataLayerAsset; ContainerInstance->Initialize(InitializeParams); OutNewlyCreatedContainers.Add(ContainerInstance); } else { check(ContainerInstance->GetContentBundleGuid() == InContentBundleGuid); check(ContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset); } OutRegisteredContainers.AddContainer(ContainerInstance); };
199 Перебор — for (TTuple<FTopLevelAssetPath, TSet<FAssetData>>& It : MapToActorsFiles)
201   Объявляет — const FTopLevelAssetPath& MapPath = It.Get<0>();
202   Объявляет — const TSet<FAssetData>& ActorsData = It.Get<1>();
205   Объявляет — UWorld* World = FindObject<UWorld>(nullptr, *MapPath.ToString(), EFindObjectFlags::ExactClass);
207   Объявляет — TGuardValue<UObject*> GuardCurrentAsset(CurrentAsset, World);
209   Объявляет — FActorDescContainerInstanceCollection ContainersToValidate;
210   Объявляет — TArray<UActorDescContainerInstance*> ContainersToUninit;
213   Вызывает RegisterContainerToValidate(World, MapPath.GetPackageName(), ContainersToValidate, ContainersToUninit)
215   Объявляет — TSet<FSoftObjectPath> ProcessedExternalDataLayersForMap;
216   Перебор — for (const FAssetData& ActorData : ActorsData)
218     Объявляет — FString ActorPackagePath = ActorData.PackagePath.ToString();
219     Если (ContentBundlePaths::IsAContentBundleExternalActorPackagePath(ActorPackagePath))
221       Объявляет — FStringView ContentBundleMountPoint = FPathViews::GetMountPointNameFromPath(ActorPackagePath);
222       Объявляет — FGuid ContentBundleGuid = ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath(ActorPackagePath);
224       Объявляет — FString ContentBundleContainerPackagePath;
225       Вызывает verify(ContentBundlePaths::BuildActorDescContainerPackagePath(FString(ContentBundleMountPoint), ContentBundleGuid, MapPath.GetPackageName().ToString(), ContentBundleContainerPackagePath))
227       Вызывает RegisterContainerToValidate(World, FName(*ContentBundleContainerPackagePath), ContainersToValidate, ContainersToUninit, ContentBundleGuid)
229     Иначе
231       Если (TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(ActorData))
233         Объявляет — bool bIsAlreadyInSet = false;
234         Объявляет — const FSoftObjectPath& ExternalDataLayerPath = ActorDesc->GetExternalDataLayerAsset();
235         Если (ExternalDataLayerPath.IsValid())
237           Вызывает ProcessedExternalDataLayersForMap.Add(ExternalDataLayerPath, &bIsAlreadyInSet)
238           Если (!bIsAlreadyInSet)
240             Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(ExternalDataLayerPath.TryLoad()))
242               Объявляет — const FString EDLContainerPackagePath = FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset, MapPath.GetPackageName().ToString());
243               Вызывает RegisterContainerToValidate(World, FName(*EDLContainerPackagePath), ContainersToValidate, ContainersToUninit, FGuid(), ExternalDataLayerAsset)
252   Записывает в RelevantMap значение MapPath
253   Вызывает RelevantActorGuids.Reset()
255   Перебор — for (const FAssetData& ActorData : ActorsData)
258     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = ContainersToValidate.GetActorDescInstanceByName(ActorData.AssetName))
260       Вызывает RelevantActorGuids.Add(ActorDescInstance->GetGuid())
265   Объявляет — UWorldPartition::FCheckForErrorsParams Params = UWorldPartition::FCheckForErrorsParams() .SetErrorHandler(this) .SetEnableStreaming(!ULevel::GetIsStreamingDisabledFromPackage(MapPath.GetPackageName()));
269   Записывает в Params.ActorDescContainerInstanceCollection значение &ContainersToValidate
270   Вызывает UWorldPartition::CheckForErrors(Params)
272   Перебор — for (UActorDescContainerInstance* ContainerToUninit : ContainersToUninit)
274     Вызывает ContainerToUninit->Uninitialize()
```

<a id="sym-168768"></a>

## UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList::__anon691f9c390102

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 65 · function

```
UClass * UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList::__anon691f9c390102(const FAssetData& AssetData)
```

Лямбда AST · строки 65–100

```
64 Захват лямбды — [&MapToActorsFiles]
67 Если (FWorldPartitionActorDescUtils::IsValidActorDescriptorFromAssetData(AssetData))
71   Объявляет — FSoftObjectPath ActorPath = AssetData.GetSoftObjectPath();
72   Объявляет — FTopLevelAssetPath MapAssetName = ActorPath.GetAssetPath();
74   Объявляет — TSet<FAssetData>* ActorFiles = MapToActorsFiles.Find(MapAssetName);
76   Если (!ActorFiles)
78     Объявляет — FName PackageName = ActorPath.GetLongPackageFName();
79     Если (FPackageName::IsValidLongPackageName(PackageName.ToString()))
81       Если (ULevel::GetIsLevelPartitionedFromPackage(PackageName))
83         Записывает в ActorFiles значение &MapToActorsFiles.Add(MapAssetName)
86     Иначе
88       Вызывает UE_LOGF(LogContentValidation, Log, "ValidateActorsAndDataLayersFromChangeList found a map with invalid path '%ls'. It may be in an umounted content folder. Referencing actor package: %ls", *PackageName.ToString(), *AssetData.PackageName.ToString())
92   Если (ActorFiles)
94     Вызывает ActorFiles->Add(AssetData)
95     Возвращает FWorldPartitionActorDescUtils::GetActorNativeClassFromAssetData(AssetData)
99 Возвращает nullptr
```

<a id="sym-168769"></a>

## UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList::__anon691f9c390202

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 163 · function

```
UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList::__anon691f9c390202(UWorld* InWorld, FName InContainerPackageName, FActorDescContainerInstanceCollection& OutRegisteredContainers, TArray<UActorDescContainerInstance*>& OutNewlyCreatedContainers, const FGuid& InContentBundleGuid = FGuid(), const UExternalDataLayerAsset* InExternalDataLayerAsset = nullptr)
```

Лямбда AST · строки 163–196

```
162 Захват лямбды — []
164 Если (OutRegisteredContainers.Contains(InContainerPackageName))
166   Завершает вызов без значения
169 Объявляет — UActorDescContainerInstance* ContainerInstance = nullptr;
170 Если (InWorld != nullptr && InWorld->GetWorldPartition()->IsInitialized() && InWorld->GetWorldPartition()->IsMainWorldPartition())
175   Записывает в ContainerInstance значение InWorld->GetWorldPartition()->FindContainer(InContainerPackageName)
179 Если (!ContainerInstance)
182   Записывает в ContainerInstance значение NewObject<UActorDescContainerInstance>()
183   Объявляет — UActorDescContainerInstance::FInitializeParams InitializeParams(InContainerPackageName);
184   Записывает в InitializeParams.ContentBundleGuid значение InContentBundleGuid
185   Записывает в InitializeParams.ExternalDataLayerAsset значение InExternalDataLayerAsset
186   Вызывает ContainerInstance->Initialize(InitializeParams)
187   Вызывает OutNewlyCreatedContainers.Add(ContainerInstance)
189 Иначе
191   Вызывает check(ContainerInstance->GetContentBundleGuid() == InContentBundleGuid)
192   Вызывает check(ContainerInstance->GetExternalDataLayerAsset() == InExternalDataLayerAsset)
195 Вызывает OutRegisteredContainers.AddContainer(ContainerInstance)
```

<a id="sym-168770"></a>

## UWorldPartitionChangelistValidator::Filter

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 279 · function

```
bool UWorldPartitionChangelistValidator::Filter(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 279–293

```
281 Если (RelevantActorGuids.Find(ActorDescView.GetGuid()))
283   Возвращает true
286 Если (!RelevantMap.IsNull())
288   Объявляет — FSoftObjectPath ActorPath = ActorDescView.GetActorSoftPath();
289   Возвращает ActorPath.GetAssetPath() == RelevantMap
292 Возвращает false
```

<a id="sym-168771"></a>

## UWorldPartitionChangelistValidator::Filter

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 295 · function

```
bool UWorldPartitionChangelistValidator::Filter(const UDataLayerInstance * InDataLayerInstance)
```

AST · строки 295–309

```
297 Объявляет — const UDataLayerInstanceWithAsset* DataLayerWithAsset = Cast<UDataLayerInstanceWithAsset>(InDataLayerInstance);
298 Если (DataLayerWithAsset && DataLayerWithAsset->GetAsset() && RelevantDataLayerAssets.Contains(DataLayerWithAsset->GetAsset()->GetPackage()->GetName()))
300   Возвращает true
303 Если (InDataLayerInstance->IsPackageExternal() && RelevantExternalPackageDataLayerInstances.Contains(InDataLayerInstance->GetPackage()->GetName()))
305   Возвращает true
308 Возвращает false
```

<a id="sym-168772"></a>

## UWorldPartitionChangelistValidator::OnInvalidRuntimeGrid

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 311 · function

```
void UWorldPartitionChangelistValidator::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

AST · строки 311–321

```
313 Если (Filter(ActorDescView))
315   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidRuntimeGrid", "Actor {0} has an invalid runtime grid {1}"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromName(GridName));
319   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168773"></a>

## UWorldPartitionChangelistValidator::OnInvalidReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 323 · function

```
void UWorldPartitionChangelistValidator::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

AST · строки 323–333

```
325 Если (Filter(ActorDescView))
327   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidReference", "Actor {0} has an invalid reference to {1}"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(ReferenceActorDescView ? GetFullActorName(*ReferenceActorDescView) : ReferenceGuid.ToString()));
331   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168774"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceGridPlacement

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 335 · function

```
void UWorldPartitionChangelistValidator::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 335–354

```
337 Если (Filter(ActorDescView) || Filter(ReferenceActorDescView))
340   Если (!ActorDescView.GetIsSpatiallyLoaded())
342     Объявляет — const FString SpatiallyLoadedActor(TEXT("Spatially loaded actor"));
343     Объявляет — const FString NonSpatiallyLoadedActor(TEXT("Non-spatially loaded actor"));
345     Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidReferenceGridPlacement", "{0} {1} is referencing {2} {3}."), FText::FromString(ActorDescView.GetIsSpatiallyLoaded() ? *SpatiallyLoadedActor : *NonSpatiallyLoadedActor), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(ReferenceActorDescView.GetIsSpatiallyLoaded() ? *SpatiallyLoadedActor : *NonSpatiallyLoadedActor), FText::FromString(GetFullActorName(ReferenceActorDescView)));
351     Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168775"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayers

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 356 · function

```
void UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

AST · строки 356–377

```
358 Если (Filter(ActorDescView) || Filter(ReferenceActorDescView))
360   Объявляет — FText CurrentError;
361   Выбор ветви — switch (Reason)
363     Ветка EDataLayerInvalidReason::ReferencedActorDifferentRuntimeDataLayers
364       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayerError", "{0} is referencing {1} but both actors are using a different set of runtime data layers."), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(GetFullActorName(ReferenceActorDescView)))
367       Выходит из ближайшего цикла или switch — break;
368     Ветка EDataLayerInvalidReason::ReferencedActorDifferentExternalDataLayer
369       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.ExternalDataLayerError", "{0} is referencing {1} but both actors are assigned to a different external data layer."), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(GetFullActorName(ReferenceActorDescView)))
372       Выходит из ближайшего цикла или switch — break;
375   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168776"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceRuntimeGrid

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 379 · function

```
void UWorldPartitionChangelistValidator::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 379–389

```
381 Если (Filter(ActorDescView) || Filter(ReferenceActorDescView))
383   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.RuntimeGridError", "{0} is referencing {1} but both actors are using a different runtime grid."), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(GetFullActorName(ReferenceActorDescView)));
387   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168777"></a>

## UWorldPartitionChangelistValidator::OnDataLayersLoadFilterMismatch

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 391 · function

```
void UWorldPartitionChangelistValidator::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 391–400

```
393 Если (Filter(ActorDescView))
395   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayersLoadFilterMismatchError", "{0} contains runtime data layers with different types of Load Filter"), FText::FromString(GetFullActorName(ActorDescView)));
398   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168778"></a>

## UWorldPartitionChangelistValidator::OnInvalidWorldReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 402 · function

```
void UWorldPartitionChangelistValidator::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

AST · строки 402–420

```
404 Если (Filter(ActorDescView))
406   Объявляет — FText CurrentError;
408   Выбор ветви — switch(Reason)
410     Ветка EWorldReferenceInvalidReason::ReferencedActorIsSpatiallyLoaded
411       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidWorldReferenceSpatiallyLoaded", "World references spatially loaded actor {0}."), FText::FromString(GetFullActorName(ActorDescView)))
412       Выходит из ближайшего цикла или switch — break;
413     Ветка EWorldReferenceInvalidReason::ReferencedActorHasDataLayers
414       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidWorldReferenceDataLayers", "World references actor {0} with data layers."), FText::FromString(GetFullActorName(ActorDescView)))
415       Выходит из ближайшего цикла или switch — break;
418   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168779"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayerAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 422 · function

```
void UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

AST · строки 422–431

```
424 Если (bSubmittingWorldDataLayers)
426   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidDataLayerAsset", "Data layer {0} has no data layer asset."), FText::FromName(DataLayerInstance->GetFName()));
429   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168780"></a>

## UWorldPartitionChangelistValidator::OnInvalidDataLayerAssetType

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 433 · function

```
void UWorldPartitionChangelistValidator::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

AST · строки 433–442

```
435 Если (bSubmittingWorldDataLayers)
437   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidDataLayerAssetAsset", "Data layer {0} is not compatible with Data Layer Asset {1} type {2}."), FText::FromName(DataLayerInstance->GetFName()), FText::FromName(DataLayerAsset->GetFName()), FText::FromName(DataLayerAsset->GetClass()->GetFName()));
440   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168781"></a>

## UWorldPartitionChangelistValidator::OnDataLayerHierarchyTypeMismatch

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 444 · function

```
void UWorldPartitionChangelistValidator::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

AST · строки 444–474

```
446 Если (Filter(DataLayerInstance) || Filter(Parent) || bSubmittingWorldDataLayers)
450   Выбор ветви — switch (Reason)
452     Ветка EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild
453     Ветка EDataLayerHierarchyInvalidReason::ServerOnlyDataLayerCantBeChild
455       Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayerHierarchyCantBeChild", "Data layer {0} is {1} which can't be child of parent {2}."), FText::FromString(DataLayerInstance->GetDataLayerFullName()), (Reason == EDataLayerHierarchyInvalidReason::ClientOnlyDataLayerCantBeChild) ? LOCTEXT("DataLayerIsClientOnly", "client-only") : LOCTEXT("DataLayerIsServerOnly", "server-only"), FText::FromString(Parent->GetDataLayerFullName()));
459       Вызывает AssetFails(CurrentAsset, CurrentError)
461       Выходит из ближайшего цикла или switch — break;
462     Ветка EDataLayerHierarchyInvalidReason::IncompatibleDataLayerType
464       Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayerHierarchyTypeMismatch", "Data layer {0} is of type {1} and its parent {2} is of type {3}."), FText::FromString(DataLayerInstance->GetDataLayerFullName()), UEnum::GetDisplayValueAsText(DataLayerInstance->GetType()), FText::FromString(Parent->GetDataLayerFullName()), UEnum::GetDisplayValueAsText(Parent->GetType()));
469       Вызывает AssetFails(CurrentAsset, CurrentError)
471       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-168782"></a>

## UWorldPartitionChangelistValidator::OnInvalidWorldDataLayersReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 476 · function

```
void UWorldPartitionChangelistValidator::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

AST · строки 476–487

```
478 Если (RelevantActorGuids.Find(WorldDataLayers->GetActorGuid()) || Filter(DataLayerInstance))
480   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayerAssetReferenceRestrictions", "Actor {0} can't reference data layer {1} because of asset reference restrictions ({2})"), FText::FromString(WorldDataLayers->GetName()), FText::FromString(DataLayerInstance->GetDataLayerFullName()), Reason);
485   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168783"></a>

## UWorldPartitionChangelistValidator::OnDataLayerAssetConflict

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 489 · function

```
void UWorldPartitionChangelistValidator::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

AST · строки 489–502

```
491 Если (Filter(DataLayerInstance) || Filter(ConflictingDataLayerInstance) || bSubmittingWorldDataLayers)
495   Объявляет — FText CurrentError = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.DataLayerAssetConflict", "Data layer instance {0} and data layer instance {1} are both referencing data layer asset {2}."), FText::FromName(DataLayerInstance->GetFName()), FText::FromName(ConflictingDataLayerInstance->GetFName()), FText::FromString(DataLayerInstance->GetAsset()->GetFullName()));
500   Вызывает AssetFails(CurrentAsset, CurrentError)
```

<a id="sym-168784"></a>

## UWorldPartitionChangelistValidator::OnActorNeedsResave

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 504 · function

```
void UWorldPartitionChangelistValidator::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 504–507

```
505 Пустое тело функции.
```

<a id="sym-168785"></a>

## UWorldPartitionChangelistValidator::OnLevelInstanceInvalidWorldAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 509 · function

```
void UWorldPartitionChangelistValidator::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

AST · строки 509–540

```
511 Если (Filter(ActorDescView))
513   Объявляет — FText CurrentError;
515   Выбор ветви — switch (Reason)
517     Ветка ELevelInstanceInvalidReason::WorldAssetNotFound
518       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.LevelInstanceInvalidWorldAsset", "Level instance {0} has an invalid world asset {1}."), FText::FromString(GetFullActorName(ActorDescView)), FText::FromName(WorldAsset))
521       Вызывает AssetFails(CurrentAsset, CurrentError)
522       Выходит из ближайшего цикла или switch — break;
523     Ветка ELevelInstanceInvalidReason::WorldAssetDontContainActorsMetadata
525       Выходит из ближайшего цикла или switch — break;
526     Ветка ELevelInstanceInvalidReason::WorldAssetIncompatiblePartitioned
528       Выходит из ближайшего цикла или switch — break;
529     Ветка ELevelInstanceInvalidReason::WorldAssetHasInvalidContainer
531       Выходит из ближайшего цикла или switch — break;
532     Ветка ELevelInstanceInvalidReason::CirculalReference
533       Записывает в CurrentError значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.LevelInstanceCircularReference", "Level instance {0} has a circular reference {1}."), FText::FromString(GetFullActorName(ActorDescView)), FText::FromName(WorldAsset))
536       Вызывает AssetFails(CurrentAsset, CurrentError)
537       Выходит из ближайшего цикла или switch — break;
538   Операция — ;
```

<a id="sym-168786"></a>

## UWorldPartitionChangelistValidator::OnInvalidActorFilterReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 542 · function

```
void UWorldPartitionChangelistValidator::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

AST · строки 542–545

```
543 Пустое тело функции.
```

<a id="sym-168787"></a>

## UWorldPartitionChangelistValidator::OnInvalidHLODLayer

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 547 · function

```
void UWorldPartitionChangelistValidator::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

AST · строки 547–557

```
549 Если (Filter(ActorDescView))
551   Объявляет — FText CurrentWarning = FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.InvalidHLODLayer", "Actor {0} has an invalid HLOD Layer {1}"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(ActorDescView.GetHLODLayer().ToString()));
555   Вызывает AssetWarning(CurrentAsset, CurrentWarning)
```

<a id="sym-168788"></a>

## UWorldPartitionChangelistValidator::OnUnsupportedHLODLayer

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 559 · function

```
void UWorldPartitionChangelistValidator::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

AST · строки 559–579

```
561 Если (Filter(ActorDescView))
563   Объявляет — FText CurrentWarning;
564   Объявляет — FText LayerTypeText = HLODLayer ? StaticEnum<EHLODLayerType>()->GetDisplayNameTextByValue((int64)HLODLayer->GetLayerType()) : FText::FromString(TEXT("Unknown"));
566   Выбор ветви — switch(Reason)
568     Ветка EHLODLayerUnsupportedReason::ActorClassUnsupportedByLayerType
569       Записывает в CurrentWarning значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.UnsupportedHLODLayer", "Actor {0} of class '{1}' is unsupported by HLOD Layer {2} of type '{3}'"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(ActorDescView.GetActorNativeClass()->GetName()), FText::FromString(ActorDescView.GetHLODLayer().ToString()), LayerTypeText)
574       Выходит из ближайшего цикла или switch — break;
575   Операция — ;
577   Вызывает AssetWarning(CurrentAsset, CurrentWarning)
```

<a id="sym-168789"></a>

## UWorldPartitionChangelistValidator::OnRejectedActorDescViewMutator

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.cpp, строка 581 · function

```
void UWorldPartitionChangelistValidator::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

AST · строки 581–602

```
583 Если (Filter(ActorDescView))
585   Объявляет — FText CurrentWarning;
586   Выбор ветви — switch (Reason)
588     Ветка EActorDescViewMutatorRejectedReason::DivergesClusterRuntimeGrid
589       Записывает в CurrentWarning значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.MutatorRejectedRuntimeGrid", "Mutator override rejected: cannot set {0} RuntimeGrid to {1} because it would split a reference-connected cluster"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromName(RejectedOverrides.RuntimeGrid.GetValue()))
592       Выходит из ближайшего цикла или switch — break;
593     Ветка EActorDescViewMutatorRejectedReason::DivergesClusterIsSpatiallyLoaded
594       Записывает в CurrentWarning значение FText::Format(LOCTEXT("DataValidation.Changelist.WorldPartition.MutatorRejectedIsSpatiallyLoaded", "Mutator override rejected: cannot set {0} IsSpatiallyLoaded to {1} because it would split a reference-connected cluster"), FText::FromString(GetFullActorName(ActorDescView)), FText::FromString(RejectedOverrides.bIsSpatiallyLoaded.GetValue() ? TEXT("true") : TEXT("false")))
597       Выходит из ближайшего цикла или switch — break;
600   Вызывает AssetWarning(CurrentAsset, CurrentWarning)
```

<a id="sym-168790"></a>

## UWorldPartitionChangelistValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 28 · prototype

```
UE_API bool UWorldPartitionChangelistValidator::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168765)

<a id="sym-168791"></a>

## UWorldPartitionChangelistValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 29 · prototype

```
UE_API EDataValidationResult UWorldPartitionChangelistValidator::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168766)

<a id="sym-168792"></a>

## UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 31 · prototype

```
UE_API void UWorldPartitionChangelistValidator::ValidateActorsAndDataLayersFromChangeList(UDataValidationChangelist * Changelist)
```

[Разбор связанной реализации](symbols-0169.md#sym-168767)

<a id="sym-168793"></a>

## UWorldPartitionChangelistValidator::Filter

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 34 · prototype

```
UE_API bool UWorldPartitionChangelistValidator::Filter(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168770)

Комментарий исходника

```
Return true if this ActorDescView is pertinent to the current ChangeList
```

<a id="sym-168794"></a>

## UWorldPartitionChangelistValidator::Filter

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 37 · prototype

```
UE_API bool UWorldPartitionChangelistValidator::Filter(const UDataLayerInstance * DataLayerInstance)
```

[Разбор связанной реализации](symbols-0169.md#sym-168771)

Комментарий исходника

```
Return true if this UDataLayerInstance is pertinent to the current ChangeList
```

<a id="sym-168795"></a>

## UWorldPartitionChangelistValidator::OnInvalidRuntimeGrid

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 40 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,FName GridName)
```

[Разбор связанной реализации](symbols-0169.md#sym-168772)

Комментарий исходника

```
IStreamingGenerationErrorHandler Interface methods
```

<a id="sym-168796"></a>

## UWorldPartitionChangelistValidator::OnInvalidReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 41 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const FGuid & ReferenceGuid,IWorldPartitionActorDescInstanceView * ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168773)

<a id="sym-168797"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceGridPlacement

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 42 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidReferenceGridPlacement(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168774)

<a id="sym-168798"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayers

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 43 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayers(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView,EDataLayerInvalidReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168775)

<a id="sym-168799"></a>

## UWorldPartitionChangelistValidator::OnInvalidWorldReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 44 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidWorldReference(const IWorldPartitionActorDescInstanceView & ActorDescView,EWorldReferenceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168778)

<a id="sym-168800"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceRuntimeGrid

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 45 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidReferenceRuntimeGrid(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168776)

<a id="sym-168801"></a>

## UWorldPartitionChangelistValidator::OnDataLayersLoadFilterMismatch

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 46 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnDataLayersLoadFilterMismatch(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168777)

<a id="sym-168802"></a>

## UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayerAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 47 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidReferenceDataLayerAsset(const UDataLayerInstanceWithAsset * DataLayerInstance)
```

[Разбор связанной реализации](symbols-0169.md#sym-168779)

<a id="sym-168803"></a>

## UWorldPartitionChangelistValidator::OnInvalidDataLayerAssetType

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 48 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidDataLayerAssetType(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerAsset * DataLayerAsset)
```

[Разбор связанной реализации](symbols-0169.md#sym-168780)

<a id="sym-168804"></a>

## UWorldPartitionChangelistValidator::OnDataLayerHierarchyTypeMismatch

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 49 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnDataLayerHierarchyTypeMismatch(const UDataLayerInstance * DataLayerInstance,const UDataLayerInstance * Parent,EDataLayerHierarchyInvalidReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168781)

<a id="sym-168805"></a>

## UWorldPartitionChangelistValidator::OnInvalidWorldDataLayersReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 50 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidWorldDataLayersReference(const AWorldDataLayers * WorldDataLayers,const UDataLayerInstance * DataLayerInstance,const FText & Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168782)

<a id="sym-168806"></a>

## UWorldPartitionChangelistValidator::OnDataLayerAssetConflict

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 51 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnDataLayerAssetConflict(const UDataLayerInstanceWithAsset * DataLayerInstance,const UDataLayerInstanceWithAsset * ConflictingDataLayerInstance)
```

[Разбор связанной реализации](symbols-0169.md#sym-168783)

<a id="sym-168807"></a>

## UWorldPartitionChangelistValidator::OnActorNeedsResave

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 52 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnActorNeedsResave(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168784)

<a id="sym-168808"></a>

## UWorldPartitionChangelistValidator::OnLevelInstanceInvalidWorldAsset

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 53 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnLevelInstanceInvalidWorldAsset(const IWorldPartitionActorDescInstanceView & ActorDescView,FName WorldAsset,ELevelInstanceInvalidReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168785)

<a id="sym-168809"></a>

## UWorldPartitionChangelistValidator::OnInvalidActorFilterReference

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 54 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidActorFilterReference(const IWorldPartitionActorDescInstanceView & ActorDescView,const IWorldPartitionActorDescInstanceView & ReferenceActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168786)

<a id="sym-168810"></a>

## UWorldPartitionChangelistValidator::OnInvalidHLODLayer

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 55 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnInvalidHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView)
```

[Разбор связанной реализации](symbols-0169.md#sym-168787)

<a id="sym-168811"></a>

## UWorldPartitionChangelistValidator::OnUnsupportedHLODLayer

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 56 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnUnsupportedHLODLayer(const IWorldPartitionActorDescInstanceView & ActorDescView,const UHLODLayer * HLODLayer,EHLODLayerUnsupportedReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168788)

<a id="sym-168812"></a>

## UWorldPartitionChangelistValidator::OnRejectedActorDescViewMutator

Plugins/Editor/DataValidation/Source/DataValidation/Private/WorldPartitionChangelistValidator.h, строка 57 · prototype

```
UE_API void UWorldPartitionChangelistValidator::OnRejectedActorDescViewMutator(const IWorldPartitionActorDescInstanceView & ActorDescView,const FActorDescViewMutator & RejectedOverrides,EActorDescViewMutatorRejectedReason Reason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168789)

<a id="sym-168813"></a>

## UDataValidationChangelist::UDataValidationChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 24 · prototype

```
UDataValidationChangelist::UDataValidationChangelist()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168814"></a>

## UDataValidationChangelist::IsDataValid

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 26 · prototype

```
UE_API EDataValidationResult UDataValidationChangelist::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168499)

<a id="sym-168815"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 29 · prototype

```
UE_API void UDataValidationChangelist::Initialize(TConstArrayView<FSourceControlStateRef> InFileStates)
```

[Разбор связанной реализации](symbols-0169.md#sym-168508)

Комментарий исходника

```
Initializes from a list of file states as a pseudo-changelist
```

<a id="sym-168816"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 31 · prototype

```
UE_API void UDataValidationChangelist::Initialize(FSourceControlChangelistPtr InChangelist)
```

[Разбор связанной реализации](symbols-0169.md#sym-168506)

Комментарий исходника

```
Initializes from a changelist reference, querying the state from the provider
```

<a id="sym-168817"></a>

## UDataValidationChangelist::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 33 · prototype

```
UE_API void UDataValidationChangelist::Initialize(FSourceControlChangelistStateRef InChangelistState)
```

[Разбор связанной реализации](symbols-0169.md#sym-168507)

Комментарий исходника

```
Initializes from an already-queried changelist state
```

<a id="sym-168818"></a>

## UDataValidationChangelist::GatherDependencies

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 35 · prototype

```
UE_API void UDataValidationChangelist::GatherDependencies(const FName & InPackageName,TSet<TPair<FName,FName>> & OutDependencies)
```

[Разбор связанной реализации](symbols-0169.md#sym-168496)

<a id="sym-168819"></a>

## UDataValidationChangelist::GetPrettyPackageName

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationChangelist.h, строка 36 · prototype

```
UE_API FString UDataValidationChangelist::GetPrettyPackageName(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0169.md#sym-168498)

<a id="sym-168820"></a>

## UDataValidationCommandlet::UDataValidationCommandlet

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 15 · function

```
UDataValidationCommandlet::UDataValidationCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в LogToConsole значение false
```

<a id="sym-168821"></a>

## UDataValidationCommandlet::Main

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 22 · prototype

```
UE_API int32 UDataValidationCommandlet::Main(const FString & FullCommandLine)
```

[Разбор связанной реализации](symbols-0169.md#sym-168510)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-168822"></a>

## UDataValidationCommandlet::ValidateData

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 26 · prototype

```
UE_API bool UDataValidationCommandlet::ValidateData(const FString & FullCommandLine)
```

[Разбор связанной реализации](symbols-0169.md#sym-168511)

Комментарий исходника

```
Run the commandlet validation logic without actually launching the editor in a commandlet mode.
```

<a id="sym-168823"></a>

## UDataValidationCommandlet::ValidateDataImpl

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 29 · prototype

```
UE_API bool UDataValidationCommandlet::ValidateDataImpl(const FString & FullCommandLine)
```

[Разбор связанной реализации](symbols-0169.md#sym-168512)

<a id="sym-168824"></a>

## UDataValidationCommandlet::ProcessCommandLine

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 32 · prototype

```
UE_API void UDataValidationCommandlet::ProcessCommandLine(const FString & FullCommandLine)
```

[Разбор связанной реализации](symbols-0169.md#sym-168515)

Комментарий исходника

```
Parses the commandline and processes any found tokens/switch/parameters.
```

<a id="sym-168825"></a>

## UDataValidationCommandlet::ProcessCommandLine

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 33 · prototype

```
UE_API void UDataValidationCommandlet::ProcessCommandLine(const TArray<FString> & Tokens,const TArray<FString> & Switches,const TMap<FString,FString> & Params)
```

[Разбор связанной реализации](symbols-0169.md#sym-168516)

<a id="sym-168826"></a>

## UDataValidationCommandlet::GetAssetsToValidate

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 35 · prototype

```
UE_API bool UDataValidationCommandlet::GetAssetsToValidate(class IAssetRegistry & AssetRegistry,TArray<FAssetData> & OutAssetDataList)
```

[Разбор связанной реализации](symbols-0169.md#sym-168517)

<a id="sym-168827"></a>

## UDataValidationCommandlet::FilterAssetsToValidate

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 36 · prototype

```
UE_API void UDataValidationCommandlet::FilterAssetsToValidate(TArray<FAssetData> & AssetDataList)
```

[Разбор связанной реализации](symbols-0169.md#sym-168518)

<a id="sym-168828"></a>

## UDataValidationCommandlet::ShouldLoadDefaultEditorModules

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 38 · prototype

```
UE_API bool UDataValidationCommandlet::ShouldLoadDefaultEditorModules(const TArray<FAssetData> & AssetDataList)
```

[Разбор связанной реализации](symbols-0169.md#sym-168513)

<a id="sym-168829"></a>

## UDataValidationCommandlet::SetupValidationSettings

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 40 · prototype

```
UE_API void UDataValidationCommandlet::SetupValidationSettings(struct FValidateAssetsSettings & Settings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168520)

<a id="sym-168830"></a>

## UDataValidationCommandlet::ValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 41 · prototype

```
UE_API void UDataValidationCommandlet::ValidateAssets(const TArray<FAssetData> & AssetDataList,const struct FValidateAssetsSettings & InSettings,struct FValidateAssetsResults & OutResults)
```

[Разбор связанной реализации](symbols-0169.md#sym-168521)

<a id="sym-168831"></a>

## UDataValidationCommandlet::ProcessValidationResults

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 42 · prototype

```
UE_API bool UDataValidationCommandlet::ProcessValidationResults(struct FValidateAssetsResults & Results)
```

[Разбор связанной реализации](symbols-0169.md#sym-168522)

<a id="sym-168832"></a>

## UDataValidationCommandlet::WaitForAssetRegistry

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationCommandlet.h, строка 45 · prototype

```
UE_API void UDataValidationCommandlet::WaitForAssetRegistry()
```

[Разбор связанной реализации](symbols-0169.md#sym-168523)

Комментарий исходника

```
Checks if the AssetRegistry is performing its initial startup scan, and if so waits for the scan to complete.
```

<a id="sym-168833"></a>

## UE::DataValidation::FFixAlwaysApplicable::operator ()

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 18 · function

```
EFixApplicability UE::DataValidation::FFixAlwaysApplicable::operator ()() const
```

AST · строки 18–21

```
20 Возвращает EFixApplicability::CanBeApplied
```

<a id="sym-168834"></a>

## UE::DataValidation::TLambdaFixer::TLambdaFixer

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 31 · function

```
UE::DataValidation::TLambdaFixer::TLambdaFixer(GetApplicabilityT && GetApplicabilityImpl,ApplyFixT && ApplyFixImpl)
```

AST · строки 31–34

```
32 Инициализирует — : GetApplicabilityImpl(MoveTemp(GetApplicabilityImpl)) , ApplyFixImpl(MoveTemp(ApplyFixImpl))
34 Пустое тело функции.
```

<a id="sym-168835"></a>

## UE::DataValidation::TLambdaFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 36 · function

```
EFixApplicability UE::DataValidation::TLambdaFixer::GetApplicability(int32 FixIndex) const
```

Возвращает результат GetApplicabilityImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetApplicabilityImpl()
```

<a id="sym-168836"></a>

## UE::DataValidation::TLambdaFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 41 · function

```
FFixResult UE::DataValidation::TLambdaFixer::ApplyFix(int32 FixIndex)
```

Возвращает результат ApplyFixImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ApplyFixImpl()
```

<a id="sym-168837"></a>

## UE::DataValidation::MakeFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 53 · function

```
TSharedRef<TLambdaFixer<GetApplicabilityT,ApplyFixT>> UE::DataValidation::MakeFix(GetApplicabilityT && GetApplicability,ApplyFixT && ApplyFix)
```

AST · строки 53–56

```
55 Возвращает MakeShared<TLambdaFixer<GetApplicabilityT, ApplyFixT>>(MoveTemp(GetApplicability), MoveTemp(ApplyFix))
```

<a id="sym-168838"></a>

## UE::DataValidation::MakeFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 60 · function

```
TSharedRef<TLambdaFixer<FFixAlwaysApplicable,ApplyFixT>> UE::DataValidation::MakeFix(ApplyFixT && ApplyFix)
```

AST · строки 60–63

```
62 Возвращает MakeShared<TLambdaFixer<FFixAlwaysApplicable, ApplyFixT>>(FFixAlwaysApplicable{}, MoveTemp(ApplyFix))
```

<a id="sym-168839"></a>

## UE::DataValidation::FSingleUseFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 74 · prototype

```
UE_API EFixApplicability UE::DataValidation::FSingleUseFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168524)

<a id="sym-168840"></a>

## UE::DataValidation::FSingleUseFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 75 · prototype

```
UE_API FFixResult UE::DataValidation::FSingleUseFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168525)

<a id="sym-168841"></a>

## UE::DataValidation::FSingleUseFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 77 · prototype

```
UE_API TSharedRef<FSingleUseFixer> UE::DataValidation::FSingleUseFixer::Create(TSharedRef<IFixer> Inner)
```

[Разбор связанной реализации](symbols-0169.md#sym-168526)

<a id="sym-168842"></a>

## UE::DataValidation::FObjectSetDependentFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 86 · prototype

```
UE_API EFixApplicability UE::DataValidation::FObjectSetDependentFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168527)

<a id="sym-168843"></a>

## UE::DataValidation::FObjectSetDependentFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 87 · prototype

```
UE_API FFixResult UE::DataValidation::FObjectSetDependentFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168529)

<a id="sym-168844"></a>

## UE::DataValidation::FObjectSetDependentFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 89 · prototype

```
UE_API TSharedRef<FObjectSetDependentFixer> UE::DataValidation::FObjectSetDependentFixer::Create(TSharedRef<IFixer> Inner,TArray<TWeakObjectPtr<>> Dependencies)
```

[Разбор связанной реализации](symbols-0169.md#sym-168530)

<a id="sym-168845"></a>

## UE::DataValidation::FAutoSavingFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 97 · prototype

```
UE_API EFixApplicability UE::DataValidation::FAutoSavingFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168531)

<a id="sym-168846"></a>

## UE::DataValidation::FAutoSavingFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 98 · prototype

```
UE_API FFixResult UE::DataValidation::FAutoSavingFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168534)

<a id="sym-168847"></a>

## UE::DataValidation::FAutoSavingFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 100 · prototype

```
UE_API TSharedRef<FAutoSavingFixer> UE::DataValidation::FAutoSavingFixer::Create(TSharedRef<IFixer> Inner)
```

[Разбор связанной реализации](symbols-0169.md#sym-168536)

<a id="sym-168848"></a>

## UE::DataValidation::FValidatingFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 108 · prototype

```
UE_API EFixApplicability UE::DataValidation::FValidatingFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168537)

<a id="sym-168849"></a>

## UE::DataValidation::FValidatingFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 109 · prototype

```
UE_API FFixResult UE::DataValidation::FValidatingFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168538)

<a id="sym-168850"></a>

## UE::DataValidation::FValidatingFixer::Create

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 111 · prototype

```
UE_API TSharedRef<FValidatingFixer> UE::DataValidation::FValidatingFixer::Create(TSharedRef<IFixer> Inner)
```

[Разбор связанной реализации](symbols-0169.md#sym-168540)

<a id="sym-168851"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FMutuallyExclusiveFixSet

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 120 · prototype

```
UE_API UE::DataValidation::FMutuallyExclusiveFixSet::FMutuallyExclusiveFixSet()
```

[Разбор связанной реализации](symbols-0169.md#sym-168541)

<a id="sym-168852"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::Add

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 123 · prototype

```
UE_API void UE::DataValidation::FMutuallyExclusiveFixSet::Add(const FText & Label,TSharedRef<IFixer> Inner)
```

[Разбор связанной реализации](symbols-0169.md#sym-168542)

Комментарий исходника

```
Add a fixer to the set.
```

<a id="sym-168853"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::Transform

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 128 · prototype

```
UE_API void UE::DataValidation::FMutuallyExclusiveFixSet::Transform(const TFunctionRef<TSharedRef<IFixer> (TSharedRef<IFixer>)> & Callback)
```

[Разбор связанной реализации](symbols-0169.md#sym-168543)

Комментарий исходника

```
Transform all fixes.
The callback will be called for each fix and should return a new, transformed fix.
```

<a id="sym-168854"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::CreateTokens

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 130 · prototype

```
UE_API void UE::DataValidation::FMutuallyExclusiveFixSet::CreateTokens(const TFunctionRef<void (TSharedRef<FFixToken>)> & Callback) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168544)

Комментарий исходника

```
Generate FFixTokens from the set. These tokens can then be added to a message.
```

<a id="sym-168855"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::GetApplicability

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 145 · prototype

```
EFixApplicability UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::GetApplicability(int32 FixIndex) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168545)

<a id="sym-168856"></a>

## UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::ApplyFix

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationFixers.h, строка 146 · prototype

```
FFixResult UE::DataValidation::FMutuallyExclusiveFixSet::FFixer::ApplyFix(int32 FixIndex)
```

[Разбор связанной реализации](symbols-0169.md#sym-168546)

<a id="sym-168857"></a>

## IDataValidationModule::Get

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationModule.h, строка 25 · function

```
IDataValidationModule & IDataValidationModule::Get()
```

Границы Ctags · строки 25–30

```
27 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IDataValidationModule_Get)
28 Объявляет — static IDataValidationModule& Singleton = FModuleManager::LoadModuleChecked< IDataValidationModule >("DataValidation");
29 Возвращает Singleton
```

<a id="sym-168858"></a>

## IDataValidationModule::IsAvailable

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationModule.h, строка 37 · function

```
bool IDataValidationModule::IsAvailable()
```

AST · строки 37–41

```
39 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IDataValidationModule_IsAvailable)
40 Возвращает FModuleManager::Get().IsModuleLoaded( "DataValidation" )
```

<a id="sym-168859"></a>

## IDataValidationModule::ValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationModule.h, строка 44 · prototype

```
void IDataValidationModule::ValidateAssets(const TArray<FAssetData> & SelectedAssets,bool bValidateDependencies,const EDataValidationUsecase InValidationUsecase)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-168860"></a>

## UDataValidationSettings::UDataValidationSettings

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationSettings.h, строка 22 · prototype

```
UE_API UDataValidationSettings::UDataValidationSettings()
```

[Разбор связанной реализации](symbols-0169.md#sym-168656)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-168861"></a>

## UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationTelemetry.h, строка 34 · prototype

```
UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168862"></a>

## UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationTelemetry.h, строка 35 · prototype

```
UE::Telemetry::DataValidation::FValidateAssets::FValidateAssets(const FValidateAssetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0169.md#sym-168585)

<a id="sym-168863"></a>

## UE::Telemetry::DataValidation::FValidateAssets::SetResults

Plugins/Editor/DataValidation/Source/DataValidation/Public/DataValidationTelemetry.h, строка 37 · prototype

```
void UE::Telemetry::DataValidation::FValidateAssets::SetResults(EDataValidationResult InOverallResult,const FValidateAssetsResults & InResults)
```

[Разбор связанной реализации](symbols-0169.md#sym-168586)

<a id="sym-168864"></a>

## UDirtyFilesChangelistValidator::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/DirtyFilesChangelistValidator.h, строка 21 · prototype

```
UE_API bool UDirtyFilesChangelistValidator::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168592)

<a id="sym-168865"></a>

## UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/DirtyFilesChangelistValidator.h, строка 22 · prototype

```
UE_API EDataValidationResult UDirtyFilesChangelistValidator::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168593)

<a id="sym-168866"></a>

## UEditorValidatorBase::ValidateLoadedAsset

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 35 · prototype

```
UE_API EDataValidationResult UEditorValidatorBase::ValidateLoadedAsset(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & Context)
```

[Разбор связанной реализации](symbols-0169.md#sym-168595)

Комментарий исходника

```
Validation entry point - will dispatch to native and/or BP validation as appropriate and return results.
If validator doesn't want to validate this asset/in this context, it will return NotValidated which is acceptable.
```

<a id="sym-168867"></a>

## UEditorValidatorBase::GetAssetsToValidateFromChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 38 · function

```
TArray<FAssetData> UEditorValidatorBase::GetAssetsToValidateFromChangelist(UDataValidationChangelist * InChangelist,FDataValidationContext & InContext) const
```

AST · строки 38–41

```
40 Возвращает {}
```

<a id="sym-168868"></a>

## UEditorValidatorBase::PostAssetValidation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 44 · function

```
void UEditorValidatorBase::PostAssetValidation(TArray<TSharedRef<FTokenizedMessage>> & OutMessages)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-168869"></a>

## UEditorValidatorBase::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 51 · function

```
bool UEditorValidatorBase::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InObject,FDataValidationContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-168870"></a>

## UEditorValidatorBase::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 57 · function

```
EDataValidationResult UEditorValidatorBase::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & Context)
```

AST · строки 57–60

```
59 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-168871"></a>

## UEditorValidatorBase::K2_CanValidate

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 64 · prototype

```
UE_API bool UEditorValidatorBase::K2_CanValidate(const EDataValidationUsecase InUsecase) const
```

Явное объявление · строки 64–64

```
64 Событие UEditorValidatorBase::K2_CanValidate допускает переопределение в Blueprint. Нативная точка реализации — K2_CanValidate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0169.md#sym-168596)

<a id="sym-168872"></a>

## UEditorValidatorBase::K2_CanValidateAsset

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 68 · prototype

```
UE_API bool UEditorValidatorBase::K2_CanValidateAsset(UObject * InAsset) const
```

Явное объявление · строки 68–68

```
68 Событие UEditorValidatorBase::K2_CanValidateAsset допускает переопределение в Blueprint. Нативная точка реализации — K2_CanValidateAsset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0169.md#sym-168597)

<a id="sym-168873"></a>

## UEditorValidatorBase::K2_CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 69 · prototype

```
UE_API bool UEditorValidatorBase::K2_CanValidateAsset_Implementation(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168597)

<a id="sym-168874"></a>

## UEditorValidatorBase::K2_ValidateLoadedAsset

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 73 · prototype

```
UE_API EDataValidationResult UEditorValidatorBase::K2_ValidateLoadedAsset(UObject * InAsset)
```

Явное объявление · строки 73–73

```
73 Событие UEditorValidatorBase::K2_ValidateLoadedAsset допускает переопределение в Blueprint. Нативная точка реализации — K2_ValidateLoadedAsset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0169.md#sym-168598)

<a id="sym-168875"></a>

## UEditorValidatorBase::K2_ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 74 · prototype

```
UE_API EDataValidationResult UEditorValidatorBase::K2_ValidateLoadedAsset_Implementation(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0169.md#sym-168598)

<a id="sym-168876"></a>

## UEditorValidatorBase::AssetFails

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 79 · prototype

```
UE_API void UEditorValidatorBase::AssetFails(const UObject * InAsset,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0169.md#sym-168599)

Комментарий исходника

```
Marks the validation as failed and adds an error message.
```

<a id="sym-168877"></a>

## UEditorValidatorBase::AssetPasses

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 83 · prototype

```
UE_API void UEditorValidatorBase::AssetPasses(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0169.md#sym-168601)

Комментарий исходника

```
Marks the validation as successful. Failure to call this will report the validator as not having checked the asset.
```

<a id="sym-168878"></a>

## UEditorValidatorBase::AssetWarning

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 87 · prototype

```
UE_API void UEditorValidatorBase::AssetWarning(const UObject * InAsset,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0169.md#sym-168600)

Комментарий исходника

```
Adds a message to this validation but doesn't mark it as failed.
```

<a id="sym-168879"></a>

## UEditorValidatorBase::AssetMessage

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 92 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UEditorValidatorBase::AssetMessage(const FAssetData & InAssetData,EMessageSeverity::Type InSeverity,const FText & InText={})
```

[Разбор связанной реализации](symbols-0169.md#sym-168602)

Комментарий исходника

```
Add a tokenized message to the validation results. If the severity is error, marks the validation as failed.
```

<a id="sym-168880"></a>

## UEditorValidatorBase::AssetMessage

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 93 · prototype

```
UE_API TSharedRef<FTokenizedMessage> UEditorValidatorBase::AssetMessage(EMessageSeverity::Type InSeverity,const FText & InText={})
```

[Разбор связанной реализации](symbols-0169.md#sym-168603)

<a id="sym-168881"></a>

## UEditorValidatorBase::IsEnabled

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 95 · function

```
bool UEditorValidatorBase::IsEnabled() const
```

AST · строки 95–98

```
97 Возвращает bIsEnabled && !bIsConfigDisabled
```

<a id="sym-168882"></a>

## UEditorValidatorBase::ResetValidationState

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 100 · prototype

```
UE_API void UEditorValidatorBase::ResetValidationState()
```

[Разбор связанной реализации](symbols-0169.md#sym-168605)

<a id="sym-168883"></a>

## UEditorValidatorBase::IsValidationStateSet

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 102 · function

```
bool UEditorValidatorBase::IsValidationStateSet() const
```

Результат определяет оператор != для левого операнда ValidationResult и правого операнда EDataValidationResult::NotValidated.

AST · строки 102–105

```
104 Возвращает ValidationResult != EDataValidationResult::NotValidated
```

<a id="sym-168884"></a>

## UEditorValidatorBase::GetValidationResult

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 108 · function

```
EDataValidationResult UEditorValidatorBase::GetValidationResult() const
```

AST · строки 108–111

```
110 Возвращает ValidationResult
```

<a id="sym-168885"></a>

## UEditorValidatorBase::GetAllWarnings

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 113 · prototype

```
UE_API const TArray<FText> & UEditorValidatorBase::GetAllWarnings() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168607)

<a id="sym-168886"></a>

## UEditorValidatorBase::AddLegacyValidationErrors

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 115 · prototype

```
UE_API void UEditorValidatorBase::AddLegacyValidationErrors(TArray<FText> InErrors)
```

[Разбор связанной реализации](symbols-0169.md#sym-168604)

<a id="sym-168887"></a>

## UEditorValidatorBase::ExtractValidationState

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 116 · prototype

```
UE_API EDataValidationResult UEditorValidatorBase::ExtractValidationState(FDataValidationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168606)

<a id="sym-168888"></a>

## UEditorValidatorBase::CanValidate_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 121 · function

```
bool UEditorValidatorBase::CanValidate_Implementation(const EDataValidationUsecase InUsecase) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-168889"></a>

## UEditorValidatorBase::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 126 · function

```
bool UEditorValidatorBase::CanValidateAsset_Implementation(UObject * InAsset) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-168890"></a>

## UEditorValidatorBase::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorBase.h, строка 131 · function

```
EDataValidationResult UEditorValidatorBase::ValidateLoadedAsset_Implementation(UObject * InAsset,TArray<FText> & ValidationErrors)
```

AST · строки 131–134

```
133 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-168891"></a>

## UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 36 · prototype

```
UE_API UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer(bool bEnabled=true)
```

[Разбор связанной реализации](symbols-0169.md#sym-168626)

<a id="sym-168892"></a>

## UE::DataValidation::FScopedLogMessageGatherer::~FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 37 · prototype

```
UE_API UE::DataValidation::FScopedLogMessageGatherer::~FScopedLogMessageGatherer()
```

[Разбор связанной реализации](symbols-0169.md#sym-168627)

<a id="sym-168893"></a>

## UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 39 · prototype

```
UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer(const FScopedLogMessageGatherer &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-168894"></a>

## UE::DataValidation::FScopedLogMessageGatherer::operator =

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 40 · prototype

```
FScopedLogMessageGatherer & UE::DataValidation::FScopedLogMessageGatherer::operator =(const FScopedLogMessageGatherer &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-168895"></a>

## UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 42 · prototype

```
UE::DataValidation::FScopedLogMessageGatherer::FScopedLogMessageGatherer(FScopedLogMessageGatherer &&)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-168896"></a>

## UE::DataValidation::FScopedLogMessageGatherer::operator =

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 43 · prototype

```
FScopedLogMessageGatherer & UE::DataValidation::FScopedLogMessageGatherer::operator =(FScopedLogMessageGatherer &&)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-168897"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetCurrentThreadGatherer

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 46 · prototype

```
UE_API FScopedLogMessageGatherer * UE::DataValidation::FScopedLogMessageGatherer::GetCurrentThreadGatherer()
```

[Разбор связанной реализации](symbols-0169.md#sym-168629)

Комментарий исходника

```
Returns the current gather constructed on this thread in an enclosing scope if any
```

<a id="sym-168898"></a>

## UE::DataValidation::FScopedLogMessageGatherer::Stop

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 51 · prototype

```
UE_API void UE::DataValidation::FScopedLogMessageGatherer::Stop(TArray<FString> & OutWarnings,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0169.md#sym-168628)

Комментарий исходника

```
Stop gathering logs and return the warnings and errors gathered so far
```

<a id="sym-168899"></a>

## UE::DataValidation::FScopedLogMessageGatherer::AddIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 57 · prototype

```
UE_API TTuple<int32,int32> UE::DataValidation::FScopedLogMessageGatherer::AddIgnoreCategories(TConstArrayView<FName> NewCategories)
```

[Разбор связанной реализации](symbols-0169.md#sym-168630)

Комментарий исходника

```
Tell this scope to ignore certain log messages 
@return A tuple that can be passed to RemoveIgnoreCategories to reverse this
```

<a id="sym-168900"></a>

## UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnoreCategories

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 63 · prototype

```
UE_API void UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnoreCategories(TTuple<int32,int32> Range)
```

[Разбор связанной реализации](symbols-0169.md#sym-168631)

Комментарий исходника

```
Tell this scope to stop ignoring certain log messages.
@param Range The return value from a previous call to AddIgnoreCategories
```

<a id="sym-168901"></a>

## UE::DataValidation::FScopedLogMessageGatherer::AddIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 69 · prototype

```
UE_API TTuple<int32,int32> UE::DataValidation::FScopedLogMessageGatherer::AddIgnorePatterns(TConstArrayView<FWildcardString> NewPatterns)
```

[Разбор связанной реализации](symbols-0169.md#sym-168632)

Комментарий исходника

```
Tell this scope to ignore certain log messages 
@return A tuple that can be passed to RemoveIgnorePatterns to reverse this
```

<a id="sym-168902"></a>

## UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnorePatterns

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 75 · prototype

```
UE_API void UE::DataValidation::FScopedLogMessageGatherer::RemoveIgnorePatterns(TTuple<int32,int32> Range)
```

[Разбор связанной реализации](symbols-0169.md#sym-168633)

Комментарий исходника

```
Tell this scope to stop ignoring certain log messages.
@param Range The return value from a previous call to AddIgnorePatterns
```

<a id="sym-168903"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnoreCategoriesDelegate

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 81 · prototype

```
UE_API TDelegate<TArray<FName> (void)> & UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnoreCategoriesDelegate()
```

[Разбор связанной реализации](symbols-0169.md#sym-168634)

Комментарий исходника

```
Delegate that may be bound by a project to set a default list of log categories to ignore 
during asset validation
```

<a id="sym-168904"></a>

## UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnorePatternsDelegate

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 87 · prototype

```
UE_API TDelegate<TArray<FWildcardString> (void)> & UE::DataValidation::FScopedLogMessageGatherer::GetDefaultIgnorePatternsDelegate()
```

[Разбор связанной реализации](symbols-0169.md#sym-168635)

Комментарий исходника

```
Delegate that may be bound by a project to set a default list of log patterns to ignore 
during asset validation
```

<a id="sym-168905"></a>

## UE::DataValidation::FScopedIgnoreLogMessages::FScopedIgnoreLogMessages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 97 · prototype

```
UE_API UE::DataValidation::FScopedIgnoreLogMessages::FScopedIgnoreLogMessages(TConstArrayView<FWildcardString> Patterns,TConstArrayView<FName> Categories)
```

[Разбор связанной реализации](symbols-0169.md#sym-168636)

<a id="sym-168906"></a>

## UE::DataValidation::FScopedIgnoreLogMessages::~FScopedIgnoreLogMessages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 98 · prototype

```
UE_API UE::DataValidation::FScopedIgnoreLogMessages::~FScopedIgnoreLogMessages()
```

[Разбор связанной реализации](symbols-0169.md#sym-168637)

<a id="sym-168907"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 106 · prototype

```
void UE::DataValidation::AddAssetValidationMessages(const FAssetData & ForAsset,FMessageLog & Log,const FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168609)

Комментарий исходника

```
Helper to add asset validation messages from a validation context to a message log
```

<a id="sym-168908"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 112 · prototype

```
void UE::DataValidation::AddAssetValidationMessages(FMessageLog & Log,const FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168608)

Комментарий исходника

```
Helper to add asset validation messages from a validation context to a message log
```

<a id="sym-168909"></a>

## UE::DataValidation::AddAssetValidationMessages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 117 · prototype

```
void UE::DataValidation::AddAssetValidationMessages(const FAssetData & ForAsset,FMessageLog & Log,EMessageSeverity::Type Severity,TConstArrayView<FText> Messages)
```

[Разбор связанной реализации](symbols-0169.md#sym-168610)

Комментарий исходника

```
Helper to format asset validation messages where the messages may contain references to assets that should be replaced by clickable tokens.
```

<a id="sym-168910"></a>

## UE::DataValidation::MakeTimestampedMessageLogPageTitle

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 124 · prototype

```
UE_API FText UE::DataValidation::MakeTimestampedMessageLogPageTitle(const FText & BaseTitle)
```

[Разбор связанной реализации](symbols-0169.md#sym-168611)

Комментарий исходника

```
Prepend the given UTC timestamp (or UtcNow if none provided) to the given base title to provide a pseudo-unique title, eg) "[Timestamp] BaseTitle"
```

<a id="sym-168911"></a>

## UE::DataValidation::MakeTimestampedMessageLogPageTitle

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 125 · prototype

```
UE_API FText UE::DataValidation::MakeTimestampedMessageLogPageTitle(const FText & BaseTitle,const FDateTime & UtcTimestamp)
```

[Разбор связанной реализации](symbols-0169.md#sym-168612)

<a id="sym-168912"></a>

## UE::DataValidation::ValidationStatsToAnalyticEventData

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 127 · prototype

```
UE_API void UE::DataValidation::ValidationStatsToAnalyticEventData(const TMap<FTopLevelAssetPath,FValidatorStatistics> & ValidationStats,TArray<FAnalyticsEventAttribute> & OutEventAttributes)
```

[Разбор связанной реализации](symbols-0169.md#sym-168614)

<a id="sym-168913"></a>

## UE::DataValidation::ValidationStatsToAnalyticEventData

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorHelpers.h, строка 129 · prototype

```
UE_API void UE::DataValidation::ValidationStatsToAnalyticEventData(const TMap<FTopLevelAssetPath,FValidatorStatistics> & ValidationStats,FCookStatsManager::AddStatFuncRef AddStat)
```

[Разбор связанной реализации](symbols-0169.md#sym-168615)

<a id="sym-168914"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentValidation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-168915"></a>

## FValidateAssetsResults::FValidateAssetsResults

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 96 · prototype

```
FValidateAssetsResults::FValidateAssetsResults()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-168916"></a>

## FValidateAssetsSettings::FValidateAssetsSettings

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 155 · prototype

```
UE_API FValidateAssetsSettings::FValidateAssetsSettings()
```

[Разбор связанной реализации](symbols-0169.md#sym-168654)

<a id="sym-168917"></a>

## FValidateAssetsSettings::~FValidateAssetsSettings

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 156 · prototype

```
UE_API FValidateAssetsSettings::~FValidateAssetsSettings()
```

[Разбор связанной реализации](symbols-0169.md#sym-168655)

<a id="sym-168918"></a>

## FScopedDisableValidateOnSave::FScopedDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 232 · prototype

```
UE_API FScopedDisableValidateOnSave::FScopedDisableValidateOnSave()
```

[Разбор связанной реализации](symbols-0169.md#sym-168657)

<a id="sym-168919"></a>

## FScopedDisableValidateOnSave::~FScopedDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 233 · prototype

```
UE_API FScopedDisableValidateOnSave::~FScopedDisableValidateOnSave()
```

[Разбор связанной реализации](symbols-0169.md#sym-168658)

<a id="sym-168920"></a>

## FScopedDisableValidateOnSave::UE_NONCOPYABLE

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 235 · prototype

```
FScopedDisableValidateOnSave::UE_NONCOPYABLE(FScopedDisableValidateOnSave)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-168921"></a>

## UEditorValidatorSubsystem::UEditorValidatorSubsystem

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 263 · prototype

```
UE_API UEditorValidatorSubsystem::UEditorValidatorSubsystem()
```

[Разбор связанной реализации](symbols-0169.md#sym-168659)

<a id="sym-168922"></a>

## UEditorValidatorSubsystem::ShouldCreateSubsystem

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 265 · prototype

```
UE_API bool UEditorValidatorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168660)

<a id="sym-168923"></a>

## UEditorValidatorSubsystem::Initialize

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 266 · prototype

```
UE_API void UEditorValidatorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0169.md#sym-168661)

<a id="sym-168924"></a>

## UEditorValidatorSubsystem::Deinitialize

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 267 · prototype

```
UE_API void UEditorValidatorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0169.md#sym-168665)

<a id="sym-168925"></a>

## UEditorValidatorSubsystem::PushDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 273 · prototype

```
UE_API void UEditorValidatorSubsystem::PushDisableValidateOnSave()
```

[Разбор связанной реализации](symbols-0169.md#sym-168666)

Комментарий исходника

```
Push a new request to temporarily disable "validate on save".
Should be paired with a call to PopDisableValidateOnSave.
```

<a id="sym-168926"></a>

## UEditorValidatorSubsystem::PopDisableValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 279 · prototype

```
UE_API void UEditorValidatorSubsystem::PopDisableValidateOnSave()
```

[Разбор связанной реализации](symbols-0169.md#sym-168667)

Комментарий исходника

```
Pop a previous request to temporarily disable "validate on save".
Should be paired with a call to PushDisableValidateOnSave.
```

<a id="sym-168927"></a>

## UEditorValidatorSubsystem::ValidateAssetsWithSettings

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 290 · prototype

```
UE_API int32 UEditorValidatorSubsystem::ValidateAssetsWithSettings(const TArray<FAssetData> & AssetDataList,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168685)

Комментарий исходника

```
Called to validate assets from either the UI or a commandlet.
Loads the specified assets and runs all registered validators on them.
Populates the message log with errors and warnings with clickable links.
@param InSettings Structure passing context and settings for ValidateAssetsWithSettings
@param OutResults More detailed information about the results of the validate assets command
@returns Number of assets with validation failures or warnings
```

<a id="sym-168928"></a>

## UEditorValidatorSubsystem::ValidateChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 304 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::ValidateChangelist(UDataValidationChangelist * InChangelist,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168700)

Комментарий исходника

```
Called to validate assets from either the UI or a commandlet.
Loads the specified assets and runs all registered validators on them.
Populates the message log with errors and warnings with clickable links.
@param InSettings Structure passing context and settings for ValidateAssetsWithSettings
@param OutResults More detailed information about the results of the validate assets command
@returns Validation results for the changelist object itself
```

<a id="sym-168929"></a>

## UEditorValidatorSubsystem::ValidateChangelists

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 310 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::ValidateChangelists(const TArray<UDataValidationChangelist * > InChangelists,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168701)

<a id="sym-168930"></a>

## UEditorValidatorSubsystem::AddValidator

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 319 · prototype

```
UE_API void UEditorValidatorSubsystem::AddValidator(UEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-0169.md#sym-168669)

Комментарий исходника

```
Adds a validator to the list, making sure it is a unique instance
```

<a id="sym-168931"></a>

## UEditorValidatorSubsystem::RemoveValidator

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 326 · prototype

```
UE_API void UEditorValidatorSubsystem::RemoveValidator(UEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-0169.md#sym-168671)

Комментарий исходника

```
Removes a validator
Should be called during module shutdown if a validator was added.
```

<a id="sym-168932"></a>

## UEditorValidatorSubsystem::ForEachEnabledValidator

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 332 · prototype

```
UE_API void UEditorValidatorSubsystem::ForEachEnabledValidator(TFunctionRef<bool (UEditorValidatorBase * Validator)> Callback) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168678)

Комментарий исходника

```
Iterate the enabled set of validators.
@note Return true to continue iteration, or false to stop.
```

<a id="sym-168933"></a>

## UEditorValidatorSubsystem::IsObjectValid

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 340 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::IsObjectValid(UObject * InObject,TArray<FText> & ValidationErrors,TArray<FText> & ValidationWarnings,const EDataValidationUsecase InValidationUsecase) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168679)

Комментарий исходника

```
Runs registered validators on the provided object.
Does not add anything to any FMessageLog tabs.
@return Returns Valid if the object contains valid data; returns Invalid if the object contains invalid data; returns NotValidated if no validations was performed on the object
```

<a id="sym-168934"></a>

## UEditorValidatorSubsystem::IsObjectValidWithContext

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 351 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::IsObjectValidWithContext(UObject * InObject,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168681)

Комментарий исходника

```
Runs registered validators on the provided object.
Does not add anything to any FMessageLog tabs.
@return Returns Valid if the object contains valid data; returns Invalid if the object contains invalid data; returns NotValidated if no validations was performed on the object
```

<a id="sym-168935"></a>

## UEditorValidatorSubsystem::IsAssetValid

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 361 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::IsAssetValid(const FAssetData & AssetData,TArray<FText> & ValidationErrors,TArray<FText> & ValidationWarnings,const EDataValidationUsecase InValidationUsecase) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168680)

Комментарий исходника

```
Loads the object referred to by the provided AssetData and runs registered validators on it.
Does not add anything to any FMessageLog tabs.
@return Returns Valid if the object pointed to by AssetData contains valid data; returns Invalid if the object contains invalid data or does not exist; returns NotValidated if no validations was performed on the object
```

<a id="sym-168936"></a>

## UEditorValidatorSubsystem::IsAssetValidWithContext

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 372 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::IsAssetValidWithContext(const FAssetData & AssetData,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168682)

Комментарий исходника

```
Loads the object referred to by the provided AssetData and runs registered validators on it.
Does not add anything to any FMessageLog tabs.
@return Returns Valid if the object pointed to by AssetData contains valid data; returns Invalid if the object contains invalid data or does not exist; returns NotValidated if no validations was performed on the object
```

<a id="sym-168937"></a>

## UEditorValidatorSubsystem::ValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 382 · prototype

```
UE_API void UEditorValidatorSubsystem::ValidateOnSave(TArray<FAssetData> AssetDataList,bool bProceduralSave) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168693)

Комментарий исходника

```
Called to validate from an interactive save

@param AssetDataList List of Assets to validate
@param bProceduralSave True iff this is e.g. a save from the editor, false if it is a procedural change from e.g. cooking
```

<a id="sym-168938"></a>

## UEditorValidatorSubsystem::ValidateSavedPackage

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 390 · prototype

```
UE_API void UEditorValidatorSubsystem::ValidateSavedPackage(FName PackageName,bool bProceduralSave)
```

[Разбор связанной реализации](symbols-0169.md#sym-168695)

Комментарий исходника

```
Schedule a validation of a saved package, this will activate next frame by default so it can combine them

@param PackageName Package to validate
@param bProceduralSave True iff this is e.g. a save from the editor, false if it is a procedural change from e.g. cooking
```

<a id="sym-168939"></a>

## UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 398 · prototype

```
UE_API void UEditorValidatorSubsystem::GatherAssetsToValidateFromChangelist(UDataValidationChangelist * InChangelist,const FValidateAssetsSettings & Settings,TSet<FAssetData> & OutAssets,FDataValidationContext & InContext,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168703)

Комментарий исходника

```
From a changelist, return a list of assets to validate.
The base implementation returns assets in modified packages in the changelist.
Subclasses may wish to validate additional assets based on files in the changelist 
(e.g. dependencies, relevant code changes, configuration changes, etc)
```

<a id="sym-168940"></a>

## UEditorValidatorSubsystem::ShouldValidateAsset

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 412 · prototype

```
UE_API bool UEditorValidatorSubsystem::ShouldValidateAsset(const FAssetData & Asset,const FValidateAssetsSettings & Settings,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168662)

Комментарий исходника

```
Returns true if the given asset should be validated at all.
May be overridden to e.g. skip developer/test assets.
Used to determine which assets should be validated when gathering assets from a source such as a changelist.
Will be ignored when an asset is directly passed for validation.
```

<a id="sym-168941"></a>

## UEditorValidatorSubsystem::GetAssetsResolvingRedirectors

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 421 · prototype

```
UE_API TArray<FAssetData> UEditorValidatorSubsystem::GetAssetsResolvingRedirectors(FARFilter & InFilter)
```

[Разбор связанной реализации](symbols-0169.md#sym-168715)

Комментарий исходника

```
Retrieve all assets matching the given filter from the asset registry and then recursively resolve redirectors to produce a single set of assets.
```

<a id="sym-168942"></a>

## UEditorValidatorSubsystem::GetDataValidationCommandletClassName

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 427 · function

```
const FString & UEditorValidatorSubsystem::GetDataValidationCommandletClassName() const
```

Границы Ctags · строки 427–427

```
427 Возвращает DataValidationCommandletClassName
```

<a id="sym-168943"></a>

## UEditorValidatorSubsystem::ShouldValidateOnSave

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 431 · prototype

```
UE_API bool UEditorValidatorSubsystem::ShouldValidateOnSave(bool bProceduralSave) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168668)

<a id="sym-168944"></a>

## UEditorValidatorSubsystem::CleanupValidators

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 433 · prototype

```
UE_API void UEditorValidatorSubsystem::CleanupValidators()
```

[Разбор связанной реализации](symbols-0169.md#sym-168677)

<a id="sym-168945"></a>

## UEditorValidatorSubsystem::WaitForAssetCompilationIfNecessary

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 435 · prototype

```
UE_API void UEditorValidatorSubsystem::WaitForAssetCompilationIfNecessary(EDataValidationUsecase InUsecase,bool bShowProgress=true) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168716)

<a id="sym-168946"></a>

## UEditorValidatorSubsystem::IsPathExcludedFromValidation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 440 · prototype

```
UE_API bool UEditorValidatorSubsystem::IsPathExcludedFromValidation(FStringView Path) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168696)

Комментарий исходника

```
@return Returns true if the current Path should be skipped for validation. Returns false otherwise.
```

<a id="sym-168947"></a>

## UEditorValidatorSubsystem::ValidateAllSavedPackages

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 445 · prototype

```
UE_API void UEditorValidatorSubsystem::ValidateAllSavedPackages()
```

[Разбор связанной реализации](symbols-0169.md#sym-168697)

Комментарий исходника

```
Handles validating all pending save packages
```

<a id="sym-168948"></a>

## UEditorValidatorSubsystem::RegisterNativeValidators

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 447 · prototype

```
UE_API void UEditorValidatorSubsystem::RegisterNativeValidators()
```

[Разбор связанной реализации](symbols-0169.md#sym-168663)

<a id="sym-168949"></a>

## UEditorValidatorSubsystem::RegisterBlueprintValidators

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 449 · prototype

```
UE_API void UEditorValidatorSubsystem::RegisterBlueprintValidators()
```

[Разбор связанной реализации](symbols-0169.md#sym-168664)

<a id="sym-168950"></a>

## UEditorValidatorSubsystem::ValidateChangelistPreSubmit

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 454 · prototype

```
UE_API void UEditorValidatorSubsystem::ValidateChangelistPreSubmit(FSourceControlChangelistPtr Changelist,FSourceControlValidationDelegateResult & OutResult) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168698)

Комментарий исходника

```
Validates changelist before SCC submit operation
```

<a id="sym-168951"></a>

## UEditorValidatorSubsystem::ValidateFilesPreSubmit

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 459 · prototype

```
UE_API void UEditorValidatorSubsystem::ValidateFilesPreSubmit(TArray<FSourceControlStateRef> & States,FSourceControlValidationDelegateResult & OutResult) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168699)

Комментарий исходника

```
Validates files before SCC submit operation
```

<a id="sym-168952"></a>

## UEditorValidatorSubsystem::OnNativeModulesChanged

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 464 · prototype

```
UE_API void UEditorValidatorSubsystem::OnNativeModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-0169.md#sym-168705)

Комментарий исходника

```
Handle native modules being loaded or unloaded (@see NativeModulesPendingLoad and NativeModulesPendingUnload)
```

<a id="sym-168953"></a>

## UEditorValidatorSubsystem::OnAssetsAdded

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 469 · prototype

```
UE_API void UEditorValidatorSubsystem::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0169.md#sym-168706)

Комментарий исходника

```
Handle Blueprint assets being added or removed (@see ValidatorClassesPendingLoad)
```

<a id="sym-168954"></a>

## UEditorValidatorSubsystem::OnAssetsRemoved

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 470 · prototype

```
UE_API void UEditorValidatorSubsystem::OnAssetsRemoved(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-0169.md#sym-168708)

<a id="sym-168955"></a>

## UEditorValidatorSubsystem::OnAssetsAddedOrRemoved

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 471 · prototype

```
UE_API void UEditorValidatorSubsystem::OnAssetsAddedOrRemoved(TConstArrayView<FAssetData> InAssets,TFunctionRef<void (const FTopLevelAssetPath & BPGC)> Callback)
```

[Разбор связанной реализации](symbols-0169.md#sym-168710)

<a id="sym-168956"></a>

## UEditorValidatorSubsystem::UpdateValidators

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 476 · prototype

```
UE_API void UEditorValidatorSubsystem::UpdateValidators() const
```

[Разбор связанной реализации](symbols-0169.md#sym-168711)

Комментарий исходника

```
Apply any pending changes to the list of active validators (@see ValidatorClassesPendingLoad, NativeModulesPendingLoad, and NativeModulesPendingUnload)
```

<a id="sym-168957"></a>

## UEditorValidatorSubsystem::UpdateValidators

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 477 · prototype

```
UE_API void UEditorValidatorSubsystem::UpdateValidators()
```

[Разбор связанной реализации](symbols-0169.md#sym-168712)

<a id="sym-168958"></a>

## UEditorValidatorSubsystem::AddValidator

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 482 · prototype

```
UE_API void UEditorValidatorSubsystem::AddValidator(const FTopLevelAssetPath & InValidatorClass)
```

[Разбор связанной реализации](symbols-0169.md#sym-168670)

Комментарий исходника

```
Adds a validator to the list making sure it is a unique instance, but wait for the first use to load the class (for Blueprints).
```

<a id="sym-168959"></a>

## UEditorValidatorSubsystem::RemoveValidator

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 487 · prototype

```
UE_API void UEditorValidatorSubsystem::RemoveValidator(const FTopLevelAssetPath & InValidatorClass)
```

[Разбор связанной реализации](symbols-0169.md#sym-168672)

Комментарий исходника

```
Remove any validators (active or pending) for the given class.
```

<a id="sym-168960"></a>

## UEditorValidatorSubsystem::AddValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 490 · prototype

```
void UEditorValidatorSubsystem::AddValidator_Internal(UEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-0169.md#sym-168673)

<a id="sym-168961"></a>

## UEditorValidatorSubsystem::AddValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 491 · prototype

```
void UEditorValidatorSubsystem::AddValidator_Internal(FTopLevelAssetPath InValidatorClass)
```

[Разбор связанной реализации](symbols-0169.md#sym-168674)

<a id="sym-168962"></a>

## UEditorValidatorSubsystem::RemoveValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 492 · prototype

```
void UEditorValidatorSubsystem::RemoveValidator_Internal(UEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-0169.md#sym-168675)

<a id="sym-168963"></a>

## UEditorValidatorSubsystem::RemoveValidator_Internal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 493 · prototype

```
void UEditorValidatorSubsystem::RemoveValidator_Internal(FTopLevelAssetPath InValidatorClass)
```

[Разбор связанной реализации](symbols-0169.md#sym-168676)

<a id="sym-168964"></a>

## UEditorValidatorSubsystem::ValidateAssetsInternal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 500 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::ValidateAssetsInternal(FMessageLog & DataValidationLog,TSet<FAssetData> Assets,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168686)

Комментарий исходника

```
Validate a set of assets, adding the results to the log/output of a higher level task (e.g. changelist validation).
```

<a id="sym-168965"></a>

## UEditorValidatorSubsystem::ValidateChangelistsInternal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 507 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::ValidateChangelistsInternal(TConstArrayView<UDataValidationChangelist * > InChangelists,const FValidateAssetsSettings & InSettings,FValidateAssetsResults & OutResults) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168702)

<a id="sym-168966"></a>

## UEditorValidatorSubsystem::LogAssetValidationSummary

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 512 · prototype

```
UE_API void UEditorValidatorSubsystem::LogAssetValidationSummary(FMessageLog & DataValidationLog,const FValidateAssetsSettings & InSettings,EDataValidationResult Result,const FValidateAssetsResults & Results) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168692)

<a id="sym-168967"></a>

## UEditorValidatorSubsystem::ValidateObjectInternal

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidatorSubsystem.h, строка 514 · prototype

```
UE_API EDataValidationResult UEditorValidatorSubsystem::ValidateObjectInternal(const FAssetData & InAssetData,UObject * InObject,FDataValidationContext & InContext,TMap<FTopLevelAssetPath,FValidatorStatistics> * ValidatorStatistics=nullptr) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168683)

<a id="sym-168968"></a>

## UEditorValidator_ActionUtility::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_ActionUtility.h, строка 20 · prototype

```
bool UEditorValidator_ActionUtility::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168718)

<a id="sym-168969"></a>

## UEditorValidator_ActionUtility::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_ActionUtility.h, строка 21 · prototype

```
EDataValidationResult UEditorValidator_ActionUtility::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168719)

<a id="sym-168970"></a>

## UEditorValidator_Localization::UEditorValidator_Localization

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Localization.h, строка 20 · prototype

```
UE_API UEditorValidator_Localization::UEditorValidator_Localization()
```

[Разбор связанной реализации](symbols-0169.md#sym-168720)

<a id="sym-168971"></a>

## UEditorValidator_Localization::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Localization.h, строка 23 · prototype

```
UE_API bool UEditorValidator_Localization::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168721)

<a id="sym-168972"></a>

## UEditorValidator_Localization::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Localization.h, строка 24 · prototype

```
UE_API EDataValidationResult UEditorValidator_Localization::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168722)

<a id="sym-168973"></a>

## UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Localization.h, строка 26 · prototype

```
UE_API const TArray<FString> * UEditorValidator_Localization::FindOrCacheCulturesForLocalizedRoot(const FString & InLocalizedRootPath)
```

[Разбор связанной реализации](symbols-0169.md#sym-168723)

<a id="sym-168974"></a>

## UEditorValidator_Material::UEditorValidator_Material

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 24 · prototype

```
UEditorValidator_Material::UEditorValidator_Material()
```

[Разбор связанной реализации](symbols-0169.md#sym-168725)

<a id="sym-168975"></a>

## UEditorValidator_Material::CanValidateAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 27 · prototype

```
bool UEditorValidator_Material::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0169.md#sym-168726)

<a id="sym-168976"></a>

## UEditorValidator_Material::ValidateLoadedAsset_Implementation

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 28 · prototype

```
EDataValidationResult UEditorValidator_Material::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0169.md#sym-168727)

<a id="sym-168977"></a>

## UEditorValidator_Material::DuplicateMaterial

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 42 · prototype

```
UMaterial * UEditorValidator_Material::DuplicateMaterial(UMaterial * OriginalMaterial)
```

[Разбор связанной реализации](symbols-0169.md#sym-168729)

Комментарий исходника

```
Creates a duplicate asset in transient package, will return nullptr if nullptr is passed.
```

<a id="sym-168978"></a>

## UEditorValidator_Material::DuplicateMaterialInstance

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 43 · prototype

```
UMaterialInstance * UEditorValidator_Material::DuplicateMaterialInstance(UMaterialInstance * OriginalMaterialInstance)
```

[Разбор связанной реализации](symbols-0169.md#sym-168730)

<a id="sym-168979"></a>

## UValidationMaterial::AllocateResource

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 52 · prototype

```
FMaterialResource * UValidationMaterial::AllocateResource()
```

[Разбор связанной реализации](symbols-0169.md#sym-168736)

<a id="sym-168980"></a>

## UValidationMaterial::IsAsset

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 53 · function

```
bool UValidationMaterial::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-168981"></a>

## FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 69 · prototype

```
void FMaterialEditorValidationShaderPlatform::RegisterCustomPropertyTypeLayout()
```

[Разбор связанной реализации](symbols-0169.md#sym-168747)

<a id="sym-168982"></a>

## FMaterialEditorValidationShaderPlatform::UnregisterCustomPropertyTypeLayout

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 70 · prototype

```
void FMaterialEditorValidationShaderPlatform::UnregisterCustomPropertyTypeLayout()
```

[Разбор связанной реализации](symbols-0169.md#sym-168749)

<a id="sym-168983"></a>

## FMaterialEditorValidationPlatform::GENERATED_USTRUCT_BODY

Plugins/Editor/DataValidation/Source/DataValidation/Public/EditorValidator_Material.h, строка 94 · prototype

```
FMaterialEditorValidationPlatform::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-168984"></a>

## EnumToString

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 42 · function

```
FString EnumToString(const FString EnumName,const int32 EnumValue)
```

AST · строки 42–53

```
44 Объявляет — const FString EnumPath = "/Script/DisplayClusterLaunchEditor." + EnumName;
45 Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPath, EFindObjectFlags::ExactClass);
47 Если (!EnumPtr)
49   Возвращает LOCTEXT("EnumNotFound", "Enum not found").ToString()
52 Возвращает EnumPtr->GetNameStringByIndex(EnumValue)
```

<a id="sym-168985"></a>

## GetCurrentWorld

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 55 · function

```
UWorld * GetCurrentWorld()
```

AST · строки 55–67

```
57 Объявляет — UWorld* CurrentWorld = nullptr;
58 Если (GIsEditor)
60   Записывает в CurrentWorld значение GEditor->GetEditorWorldContext().World()
62 Иначе
62   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
64     Записывает в CurrentWorld значение GameEngine->GetGameWorld()
66 Возвращает CurrentWorld
```

<a id="sym-168986"></a>

## FDisplayClusterLaunchEditorModule::Get

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 69 · function

```
FDisplayClusterLaunchEditorModule & FDisplayClusterLaunchEditorModule::Get()
```

Границы Ctags · строки 69–72

```
71 Возвращает FModuleManager::GetModuleChecked<FDisplayClusterLaunchEditorModule>("DisplayClusterLaunchEditor")
```

<a id="sym-168987"></a>

## FDisplayClusterLaunchEditorModule::StartupModule

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 74 · function

```
void FDisplayClusterLaunchEditorModule::StartupModule()
```

AST · строки 74–78

```
76 Вызывает FDisplayClusterLaunchEditorStyle::Initialize()
77 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FDisplayClusterLaunchEditorModule::OnFEngineLoopInitComplete)
```

<a id="sym-168988"></a>

## FDisplayClusterLaunchEditorModule::ShutdownModule

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 80 · function

```
void FDisplayClusterLaunchEditorModule::ShutdownModule()
```

AST · строки 80–92

```
82 Вызывает UToolMenus::UnregisterOwner(this)
83 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
84 Вызывает FDisplayClusterLaunchEditorStyle::Shutdown()
87 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
89 Вызывает SettingsModule.UnregisterSettings("Project", "Plugins", "nDisplay Launch")
91 Вызывает StopMultiUserDiscovery()
```

<a id="sym-168989"></a>

## FDisplayClusterLaunchEditorModule::EnsureMultiUserDiscovery

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 94 · function

```
void FDisplayClusterLaunchEditorModule::EnsureMultiUserDiscovery()
```

AST · строки 94–106

```
96 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
98   Если (!bDidStartDiscovery)
100     Объявляет — const IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
101     Вызывает ConcertClient->StartDiscovery()
102     Записывает в bDidStartDiscovery значение true
105 Вызывает UE_CLOGF(!bDidStartDiscovery, LogDisplayClusterLaunchEditor, Error, "Unable to start Multi-user discovery process.")
```

<a id="sym-168990"></a>

## FDisplayClusterLaunchEditorModule::StopMultiUserDiscovery

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 108 · function

```
void FDisplayClusterLaunchEditorModule::StopMultiUserDiscovery()
```

AST · строки 108–126

```
110 Если (IConcertSyncClientModule* ConcertSyncClientModule = (IConcertSyncClientModule*)FModuleManager::Get().GetModule("ConcertSyncClient"))
112   Если (const TSharedPtr<IConcertSyncClient> ConcertSyncClient = ConcertSyncClientModule->GetClient(TEXT("MultiUser")))
114     Объявляет — const IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
118     Если (bDidStartDiscovery && ConcertClient->IsDiscoveryEnabled())
120       Вызывает ConcertClient->StopDiscovery()
122     Вызывает ConcertClient->OnKnownServersUpdated().RemoveAll(this)
123     Записывает в bDidStartDiscovery значение false
```

<a id="sym-168991"></a>

## FDisplayClusterLaunchEditorModule::OpenProjectSettings

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 128 · function

```
void FDisplayClusterLaunchEditorModule::OpenProjectSettings()
```

AST · строки 128–132

```
130 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Project", "Plugins", "nDisplay Launch")
```

<a id="sym-168992"></a>

## AddUdpMessagingArguments

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 134 · function

```
bool AddUdpMessagingArguments(FString & ConcatenatedArguments)
```

AST · строки 134–168

```
137 Объявляет — FConfigFile* EngineConfig = GConfig ? GConfig->FindConfigFileWithBaseName(FName(TEXT("Engine"))) : nullptr;
138 Если (EngineConfig)
140   Объявляет — TArray<FString> Settings;
141   Объявляет — FString Setting;
143   Вызывает EngineConfig->GetString(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("UnicastEndpoint"), Setting)
145   Если (Setting != "0.0.0.0:0" && !Setting.IsEmpty())
147     Обновляет ConcatenatedArguments операцией += с TEXT(" -UDPMESSAGING_TRANSPORT_UNICAST=") + Setting
150   Вызывает EngineConfig->GetString(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("MulticastEndpoint"), Setting)
151   Обновляет ConcatenatedArguments операцией += с TEXT(" -UDPMESSAGING_TRANSPORT_MULTICAST=") + Setting
153   Вызывает Settings.Empty(1)
154   Вызывает EngineConfig->GetArray(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("StaticEndpoints"), Settings)
155   Если (Settings.Num() > 0)
157     Обновляет ConcatenatedArguments операцией += с TEXT(" -UDPMESSAGING_TRANSPORT_STATIC=")
158     Обновляет ConcatenatedArguments операцией += с Settings[0]
159     Цикл — for (int32 i = 1; i < Settings.Num(); ++i)
161       Обновляет ConcatenatedArguments операцией += с ','
162       Обновляет ConcatenatedArguments операцией += с Settings[i]
165   Возвращает true
167 Возвращает false
```

<a id="sym-168993"></a>

## AppendRandomNumbersToString

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 170 · function

```
FString AppendRandomNumbersToString(const FString InString,uint8 NumberToAppend=6)
```

AST · строки 170–178

```
172 Объявляет — FString RandomizedString = "_";
173 Цикл — for (uint8 RandomIteration = 0; RandomIteration < NumberToAppend; RandomIteration++)
175   Обновляет RandomizedString операцией += с FString::FromInt(FMath::RandRange(0, 9))
177 Возвращает InString + RandomizedString
```

<a id="sym-168994"></a>

## GetConcertArguments

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 180 · function

```
FString GetConcertArguments(const FString & ServerName,const FString & SessionName)
```

AST · строки 180–188

```
182 Объявляет — const UConcertClientConfig* ConcertClientConfig = GetDefault<UConcertClientConfig>();
183 Вызывает ensureAlwaysMsgf(ConcertClientConfig, TEXT("%hs: Unable to launch nDisplay because there is no UConcertClientConfig object."), __FUNCTION__)
184 Объявляет — FString ReturnValue = FString::Printf(TEXT("-CONCERTISHEADLESS -CONCERTRETRYAUTOCONNECTONERROR -CONCERTAUTOCONNECT -CONCERTSERVER=\"%s\" -CONCERTSESSION=\"%s\""), *ServerName, *SessionName);
187 Возвращает ReturnValue
```

<a id="sym-168995"></a>

## GetInputArguments

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 190 · function

```
const FString GetInputArguments()
```

AST · строки 190–194

```
192 Объявляет — const FString ReturnValue = FString::Printf(TEXT("-ini:Input:[/Script/Engine.InputSettings]:DefaultPlayerInputClass=/Script/DisplayCluster.DisplayClusterPlayerInput"));
193 Возвращает ReturnValue
```

<a id="sym-168996"></a>

## FDisplayClusterLaunchEditorModule::LaunchConcertServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 196 · function

```
void FDisplayClusterLaunchEditorModule::LaunchConcertServer()
```

AST · строки 196–209

```
198 Объявляет — IMultiUserClientModule& MultiUserClientModule = IMultiUserClientModule::Get();
200 Объявляет — FServerLaunchOverrides Overrides;
201 Записывает в Overrides.ServerName значение GetConcertServerName()
202 Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::LaunchRequested
203 Объявляет — TOptional<FProcHandle> ServerHandle = MultiUserClientModule.LaunchConcertServer(Overrides);
204 Если (ServerHandle.IsSet() && ServerHandle.GetValue().IsValid())
206   Записывает в ServerTrackingData.MultiUserServerHandle значение ServerHandle.GetValue()
```

<a id="sym-168997"></a>

## FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 211 · function

```
void FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer()
```

AST · строки 211–271

```
214 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
215 Если (!ConcertSyncClient)
217   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: The ConcertSyncClient could not be found. Please check the output log for errors and try again.", __FUNCTION__)
218   Завершает вызов без значения
221 Объявляет — const IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
222 Объявляет — const TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession();
223 Объявляет — bool bIsConnectedToSession = ConcertClientSession.IsValid();
224 Вызывает ConcertClient->OnKnownServersUpdated().RemoveAll(this)
227 Объявляет — IMultiUserClientModule& MultiUserClientModule = IMultiUserClientModule::Get();
229 Объявляет — TArray<FConcertServerInfo> Servers = ConcertClient->GetKnownServers();
230 Если (FPlatformProcess::IsProcRunning(ServerTrackingData.MultiUserServerHandle))
233   Объявляет — FConcertServerInfo* Server = Algo::FindByPredicate(Servers, [Name = GetConcertServerName()](const FConcertServerInfo& Server) { return Server.ServerName == Name; });
237   Если (Server)
239     Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::ReuseExisting
240     Вызывает OnServersAssumedReady()
242   Иначе
245     Вызывает ConcertClient->OnKnownServersUpdated().AddRaw( this, &FDisplayClusterLaunchEditorModule::OnServersAssumedReady )
250 Иначе
250   Если (Servers.Num() > 0 && (MultiUserClientModule.IsConcertServerRunning() || bIsConnectedToSession))
252     Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::ReuseExisting
253     Вызывает OnServersAssumedReady()
255   Иначе
257     Если (Servers.Num() == 0)
259       Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::ReuseExisting
263     Вызывает ConcertClient->OnKnownServersUpdated().AddRaw( this, &FDisplayClusterLaunchEditorModule::OnServersAssumedReady )
266     Если (!MultiUserClientModule.IsConcertServerRunning())
268       Вызывает LaunchConcertServer()
```

<a id="sym-168998"></a>

## FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer::__anon802ac5d20102

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 234 · function

```
FDisplayClusterLaunchEditorModule::FindOrLaunchConcertServer::__anon802ac5d20102(const FConcertServerInfo& Server)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [Name = GetConcertServerName()]
235 Возвращает Server.ServerName == Name
```

<a id="sym-168999"></a>

## FDisplayClusterLaunchEditorModule::OnServersAssumedReady

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 273 · function

```
void FDisplayClusterLaunchEditorModule::OnServersAssumedReady()
```

AST · строки 273–291

```
275 Если (ConcertServerRequestStatus == EConcertServerRequestStatus::ShutdownRequested)
279   Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::None
280   Вызывает FindOrLaunchConcertServer()
282 Иначе
282   Если (ConcertServerRequestStatus == EConcertServerRequestStatus::LaunchRequested || ConcertServerRequestStatus == EConcertServerRequestStatus::ReuseExisting)
285     Вызывает FindAppropriateServer()
287   Иначе
289     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Warning, "%s: OnServersAssumedReady was called when ConcertServerRequestStatus was None.", __FUNCTION__)
```

<a id="sym-169000"></a>

## FDisplayClusterLaunchEditorModule::FindAppropriateServer

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/Private/DisplayClusterLaunchEditorModule.cpp, строка 293 · function

```
void FDisplayClusterLaunchEditorModule::FindAppropriateServer()
```

AST · строки 293–346

```
295 Записывает в ConcertServerRequestStatus значение EConcertServerRequestStatus::None
296 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
297 Если (!ConcertSyncClient)
299   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: The ConcertSyncClient could not be found. Please check the output log for errors and try again.", __FUNCTION__)
303 Объявляет — const IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
305 Объявляет — TArray<FConcertServerInfo> Servers = ConcertClient->GetKnownServers();
306 Объявляет — FConcertServerInfo* Server = nullptr;
307 Если (const TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
309   Объявляет — const FConcertSessionInfo& SessionInfo = ConcertClientSession->GetSessionInfo();
310   Записывает в Server значение Algo::FindByPredicate(Servers, [&SessionInfo](const FConcertServerInfo& Server) { return Server.InstanceInfo.InstanceId == SessionInfo.ServerInstanceId; })
315   Если (!Server)
317     Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: The list of known servers does not contain the connected session. Please check the output log for errors and try again.", __FUNCTION__)
318     Завершает вызов без значения
320   Записывает в CachedConcertSessionName значение ConcertClientSession->GetName()
322 Иначе
325   Записывает в Server значение Algo::FindByPredicate(Servers, [Name = GetConcertServerName()](const FConcertServerInfo& Server) { return Server.ServerName == Name; })
329   Если (!Server && Servers.Num() > 0)
332     Записывает в Server значение &Servers[0]
336 Если (Server)
338   Записывает в ServerTrackingData.MultiUserServerInfo значение *Server
339   Записывает в ServerTrackingData.GeneratedMultiUserServerName значение Server->ServerName
340   Вызывает ConnectToSession()
342 Иначе
344   Вызывает UE_LOGF(LogDisplayClusterLaunchEditor, Error, "%s: Servers exist but a matching server was not found. Try connecting to a server and session manually.", __FUNCTION__)
```

