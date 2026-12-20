# Записи 1023001–1024000

[По модулям](README.md) · [Предыдущий том](symbols-1023.md) · [Следующий том](symbols-1025.md)

<a id="sym-1023001"></a>

## SInteractiveCurveEditorView::GetCurveWithinWidgetRange

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 116 · prototype

```
UE_API bool SInteractiveCurveEditorView::GetCurveWithinWidgetRange(const FSlateRect & WidgetRectangle,TArray<FCurvePointHandle> * OutPoints) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021701)

<a id="sym-1023002"></a>

## SInteractiveCurveEditorView::GetHoveredCurve

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 117 · prototype

```
UE_API TOptional<FCurveModelID> SInteractiveCurveEditorView::GetHoveredCurve() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021712)

<a id="sym-1023003"></a>

## SInteractiveCurveEditorView::FormatToolTipCurveName

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 119 · prototype

```
UE_API FText SInteractiveCurveEditorView::FormatToolTipCurveName(const FCurveModel & CurveModel) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021704)

<a id="sym-1023004"></a>

## SInteractiveCurveEditorView::FormatToolTipTime

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 120 · prototype

```
UE_API FText SInteractiveCurveEditorView::FormatToolTipTime(const FCurveModel & CurveModel,double EvaluatedTime) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021705)

<a id="sym-1023005"></a>

## SInteractiveCurveEditorView::FormatToolTipValue

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 121 · prototype

```
UE_API FText SInteractiveCurveEditorView::FormatToolTipValue(const FCurveModel & CurveModel,double EvaluatedValue) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021706)

<a id="sym-1023006"></a>

## SInteractiveCurveEditorView::PaintView

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 123 · prototype

```
UE_API void SInteractiveCurveEditorView::PaintView(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021688)

<a id="sym-1023007"></a>

## SInteractiveCurveEditorView::Tick

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 128 · prototype

```
UE_API void SInteractiveCurveEditorView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021686)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1023008"></a>

## SInteractiveCurveEditorView::OnPaint

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 129 · prototype

```
UE_API int32 SInteractiveCurveEditorView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021687)

<a id="sym-1023009"></a>

## SInteractiveCurveEditorView::OnMouseEnter

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 130 · prototype

```
UE_API void SInteractiveCurveEditorView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021707)

<a id="sym-1023010"></a>

## SInteractiveCurveEditorView::OnMouseLeave

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 131 · prototype

```
UE_API void SInteractiveCurveEditorView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021708)

<a id="sym-1023011"></a>

## SInteractiveCurveEditorView::OnMouseMove

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 132 · prototype

```
UE_API FReply SInteractiveCurveEditorView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021709)

<a id="sym-1023012"></a>

## SInteractiveCurveEditorView::OnFinishedPointerInput

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 133 · prototype

```
UE_API void SInteractiveCurveEditorView::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021710)

<a id="sym-1023013"></a>

## SInteractiveCurveEditorView::OnMouseWheel

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 134 · prototype

```
UE_API FReply SInteractiveCurveEditorView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021711)

<a id="sym-1023014"></a>

## SInteractiveCurveEditorView::OnMouseButtonUp

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 135 · prototype

```
UE_API FReply SInteractiveCurveEditorView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021722)

<a id="sym-1023015"></a>

## SInteractiveCurveEditorView::OnMouseButtonDown

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 136 · prototype

```
UE_API FReply SInteractiveCurveEditorView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021719)

<a id="sym-1023016"></a>

## SInteractiveCurveEditorView::OnMouseCaptureLost

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 139 · prototype

```
UE_API void SInteractiveCurveEditorView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021720)

<a id="sym-1023017"></a>

## SInteractiveCurveEditorView::DrawBackground

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 144 · prototype

```
UE_API void SInteractiveCurveEditorView::DrawBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021689)

<a id="sym-1023018"></a>

## SInteractiveCurveEditorView::DrawGridLines

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 145 · prototype

```
UE_API void SInteractiveCurveEditorView::DrawGridLines(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021690)

<a id="sym-1023019"></a>

## SInteractiveCurveEditorView::DrawCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 146 · prototype

```
UE_API void SInteractiveCurveEditorView::DrawCurves(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021692)

<a id="sym-1023020"></a>

## SInteractiveCurveEditorView::DrawBufferedCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 147 · prototype

```
UE_API void SInteractiveCurveEditorView::DrawBufferedCurves(TSharedRef<FCurveEditor> CurveEditor,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 BaseLayerId,const FWidgetStyle & InWidgetStyle,ESlateDrawEffect DrawEffects) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021693)

<a id="sym-1023021"></a>

## SInteractiveCurveEditorView::DrawValueIndicatorLines

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 148 · prototype

```
UE_API void SInteractiveCurveEditorView::DrawValueIndicatorLines(TSharedRef<FCurveEditor> InCurveEditor,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InBaseLayerId) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021694)

<a id="sym-1023022"></a>

## SInteractiveCurveEditorView::UpdatedKeysWithValueIndicatorLines

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 151 · prototype

```
UE_API void SInteractiveCurveEditorView::UpdatedKeysWithValueIndicatorLines(const FCurveEditor & InCurveEditor) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021696)

Комментарий исходника

```
Updates the keys that will be drawn with value indicator lines.
```

<a id="sym-1023023"></a>

## SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 153 · prototype

```
UE_API bool SInteractiveCurveEditorView::PickPointsToPlaceValueIndicatorLinesOn(const FCurveModel & InCurveModel,const FKeyHandleSet & InUserSelectedKeys,FKeyHandle & OutMinKey,FKeyHandle & OutMaxKey) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021697)

Комментарий исходника

```
Picks which keys will have value indicator lines drawn for them. Returns true if the selection.
```

<a id="sym-1023024"></a>

## SInteractiveCurveEditorView::GetCurveCaptionColor

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 155 · prototype

```
UE_API FSlateColor SInteractiveCurveEditorView::GetCurveCaptionColor() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021683)

<a id="sym-1023025"></a>

## SInteractiveCurveEditorView::GetCurveCaption

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 156 · prototype

```
UE_API FText SInteractiveCurveEditorView::GetCurveCaption() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021682)

<a id="sym-1023026"></a>

## SInteractiveCurveEditorView::HandleDirectKeySelectionByMouse

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 160 · prototype

```
UE_API void SInteractiveCurveEditorView::HandleDirectKeySelectionByMouse(TSharedPtr<FCurveEditor> CurveEditor,const FPointerEvent & MouseEvent,TOptional<FCurvePointHandle> MouseDownPoint)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021718)

<a id="sym-1023027"></a>

## SInteractiveCurveEditorView::CreateContextMenu

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 162 · prototype

```
UE_API void SInteractiveCurveEditorView::CreateContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021723)

<a id="sym-1023028"></a>

## SInteractiveCurveEditorView::UpdateCurveProximities

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 165 · prototype

```
UE_API void SInteractiveCurveEditorView::UpdateCurveProximities(FVector2D MousePixel)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021702)

Комментарий исходника

```
Updates our distance to the curve neareast to the cursor.
```

<a id="sym-1023029"></a>

## SInteractiveCurveEditorView::HitPoint

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 167 · prototype

```
UE_API TOptional<FCurvePointHandle> SInteractiveCurveEditorView::HitPoint(FVector2D MousePixel) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021725)

<a id="sym-1023030"></a>

## SInteractiveCurveEditorView::IsToolTipEnabled

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 169 · prototype

```
UE_API bool SInteractiveCurveEditorView::IsToolTipEnabled() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021713)

<a id="sym-1023031"></a>

## SInteractiveCurveEditorView::GetToolTipCurveName

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 170 · prototype

```
UE_API FText SInteractiveCurveEditorView::GetToolTipCurveName() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021714)

<a id="sym-1023032"></a>

## SInteractiveCurveEditorView::GetToolTipTimeText

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 171 · prototype

```
UE_API FText SInteractiveCurveEditorView::GetToolTipTimeText() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021715)

<a id="sym-1023033"></a>

## SInteractiveCurveEditorView::GetToolTipValueText

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 172 · prototype

```
UE_API FText SInteractiveCurveEditorView::GetToolTipValueText() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021716)

<a id="sym-1023034"></a>

## SInteractiveCurveEditorView::GetTangentValue

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 183 · prototype

```
UE_API double SInteractiveCurveEditorView::GetTangentValue(const double InTime,const double InValue,FCurveModel * CurveToAddTo,double DeltaTime) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021717)

Комментарий исходника

```
Returns the proper tangent value so we can keep the curve remain the original shape

@param InTime		The time we are trying to add a key to
@param InValue		The value we are trying to add a key to
@param CurveToAddTo  The curve we are trying to add a key to
@param DeltaTime		Negative to get the left tangent, positive for right. Remember to use FMath::Abs() when needed
@return				The tangent value relatives to the DeltaTime upon mouse click's position
```

<a id="sym-1023035"></a>

## SInteractiveCurveEditorView::AddKeyAtScrubTime

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 186 · prototype

```
UE_API void SInteractiveCurveEditorView::AddKeyAtScrubTime(bool bUseSelection)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021733)

Комментарий исходника

```
~ Command binding callbacks
```

<a id="sym-1023036"></a>

## SInteractiveCurveEditorView::AddKeyAtScrubTime

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 188 · function

```
void SInteractiveCurveEditorView::AddKeyAtScrubTime(TSet<FCurveModelID> ForCurves)
```

AST · строки 188–188

```
188 Вызывает AddKeyAtScrubTime(ForCurves.Num() > 0)
```

<a id="sym-1023037"></a>

## SInteractiveCurveEditorView::AddKeyAtMousePosition

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 189 · prototype

```
UE_API void SInteractiveCurveEditorView::AddKeyAtMousePosition(TSet<FCurveModelID> ForCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021734)

<a id="sym-1023038"></a>

## SInteractiveCurveEditorView::AddKeyAtTime

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 190 · prototype

```
UE_API void SInteractiveCurveEditorView::AddKeyAtTime(const TSet<FCurveModelID> & ToCurves,double InTime)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021735)

<a id="sym-1023039"></a>

## SInteractiveCurveEditorView::PasteKeys

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 191 · prototype

```
UE_API void SInteractiveCurveEditorView::PasteKeys(TSet<FCurveModelID> ToCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021736)

<a id="sym-1023040"></a>

## SInteractiveCurveEditorView::ResetKeysToDefaultValues

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 192 · prototype

```
UE_API void SInteractiveCurveEditorView::ResetKeysToDefaultValues(bool bUseSelection)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021732)

<a id="sym-1023041"></a>

## SInteractiveCurveEditorView::OnCurveEditorToolChanged

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 193 · prototype

```
UE_API void SInteractiveCurveEditorView::OnCurveEditorToolChanged(FCurveEditorToolID InToolId)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021737)

<a id="sym-1023042"></a>

## SInteractiveCurveEditorView::OnShowValueIndicatorsChanged

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 194 · prototype

```
UE_API void SInteractiveCurveEditorView::OnShowValueIndicatorsChanged()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021738)

<a id="sym-1023043"></a>

## SInteractiveCurveEditorView::RebindContextualActions

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 199 · prototype

```
UE_API void SInteractiveCurveEditorView::RebindContextualActions(FVector2D InMousePosition)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021726)

Комментарий исходника

```
Rebind contextual command mappings that rely on the mouse position
```

<a id="sym-1023044"></a>

## SInteractiveCurveEditorView::BufferCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 202 · prototype

```
UE_API void SInteractiveCurveEditorView::BufferCurves()
```

[Разбор связанной реализации](symbols-1022.md#sym-1021727)

Комментарий исходника

```
Copy the curves from this view and set them as the Curve Editor's buffered curve support.
```

<a id="sym-1023045"></a>

## SInteractiveCurveEditorView::ApplyBufferCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 204 · prototype

```
UE_API void SInteractiveCurveEditorView::ApplyBufferCurves(const bool bSwapBufferCurves)
```

[Разбор связанной реализации](symbols-1022.md#sym-1021728)

Комментарий исходника

```
Attempt to apply the previously buffered curves to the currently selected curves.
```

<a id="sym-1023046"></a>

## SInteractiveCurveEditorView::CanBufferedCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 206 · prototype

```
UE_API bool SInteractiveCurveEditorView::CanBufferedCurves() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021729)

Комментарий исходника

```
Check if it's legal to buffer any of our selected curves.
```

<a id="sym-1023047"></a>

## SInteractiveCurveEditorView::CanApplyBufferedCurves

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 208 · prototype

```
UE_API bool SInteractiveCurveEditorView::CanApplyBufferedCurves() const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021730)

Комментарий исходника

```
Check if it's legal to apply any of the buffered curves to our currently selected curves.
```

<a id="sym-1023048"></a>

## SInteractiveCurveEditorView::GetDefaultKeyAttributesForCurveTime

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 210 · prototype

```
UE_API FKeyAttributes SInteractiveCurveEditorView::GetDefaultKeyAttributesForCurveTime(const FCurveEditor & CurveEditor,const FCurveModel & CurveModel,double EvalTime) const
```

[Разбор связанной реализации](symbols-1022.md#sym-1021731)

Комментарий исходника

```
Returns interpolation mode and tangent mode based on neighbours or default curve editor if no neighbours .
```

<a id="sym-1023049"></a>

## SInteractiveCurveEditorView::FCachedToolTipData::FCachedToolTipData

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 226 · function

```
SInteractiveCurveEditorView::FCachedToolTipData::FCachedToolTipData()
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1023050"></a>

## SInteractiveCurveEditorView::FValueIndicatorLineData::FValueIndicatorLineData

Source/Editor/CurveEditor/Public/Views/SInteractiveCurveEditorView.h, строка 262 · function

```
SInteractiveCurveEditorView::FValueIndicatorLineData::FValueIndicatorLineData(const FCurveModelID & HighlightedCurve,const FKeyHandle & MinKey,const FKeyHandle & MaxKey)
```

AST · строки 262–264

```
263 Инициализирует — : HighlightedCurve(HighlightedCurve) , MinKey(MinKey), MaxKey(MaxKey)
264 Пустое тело функции.
```

<a id="sym-1023051"></a>

## FCompositeCurveTableEditor::RegisterTabSpawners

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 26 · function

```
void FCompositeCurveTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 26–33

```
28 Вызывает FCurveTableEditor::RegisterTabSpawners(InTabManager)
30 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
32 Вызывает CreateAndRegisterPropertiesTab(InTabManager)
```

<a id="sym-1023052"></a>

## FCompositeCurveTableEditor::UnregisterTabSpawners

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 36 · function

```
void FCompositeCurveTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 36–45

```
38 Вызывает FCurveTableEditor::UnregisterTabSpawners(InTabManager)
40 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
42 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
44 Вызывает DetailsView.Reset()
```

<a id="sym-1023053"></a>

## FCompositeCurveTableEditor::CreateAndRegisterPropertiesTab

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 47 · function

```
void FCompositeCurveTableEditor::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 47–58

```
49 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
50 Объявляет — FDetailsViewArgs DetailsViewArgs;
51 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
53 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
55 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FCompositeCurveTableEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Properties")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1023054"></a>

## FCompositeCurveTableEditor::SpawnTab_Properties

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 60 · function

```
TSharedRef<SDockTab> FCompositeCurveTableEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 60–70

```
62 Вызывает check(Args.GetTabId().TabType == PropertiesTabId)
64 Возвращает SNew(SDockTab) .Label(LOCTEXT("PropertiesTitle", "Properties")) .TabColorScale(GetTabColorScale()) [ DetailsView.ToSharedRef() ]
```

<a id="sym-1023055"></a>

## FCompositeCurveTableEditor::InitCurveTableEditor

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 72 · function

```
void FCompositeCurveTableEditor::InitCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

AST · строки 72–81

```
74 Вызывает FCurveTableEditor::InitCurveTableEditor(Mode, InitToolkitHost, Table)
76 Если (DetailsView.IsValid())
79   Вызывает DetailsView->SetObject(GetEditingObject())
```

<a id="sym-1023056"></a>

## FCompositeCurveTableEditor::InitCurveTableLayout

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 83 · function

```
TSharedRef<FTabManager::FLayout> FCompositeCurveTableEditor::InitCurveTableLayout()
```

AST · строки 83–112

```
85 Возвращает FTabManager::NewLayout("Standalone_CompositeCurveTableEditor_temp_Layout3") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(CurveTableTabId, ETabState::OpenedTab) ) ) )
```

<a id="sym-1023057"></a>

## FCompositeCurveTableEditor::GetToolkitFName

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 114 · function

```
FName FCompositeCurveTableEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CompositeCurveTableEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FName("CompositeCurveTableEditor")
```

<a id="sym-1023058"></a>

## FCompositeCurveTableEditor::GetBaseToolkitName

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.cpp, строка 119 · function

```
FText FCompositeCurveTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Composite CurveTable Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает LOCTEXT( "AppLabel", "Composite CurveTable Editor" )
```

<a id="sym-1023059"></a>

## FCompositeCurveTableEditor::RegisterTabSpawners

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 24 · prototype

```
void FCompositeCurveTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023051)

<a id="sym-1023060"></a>

## FCompositeCurveTableEditor::UnregisterTabSpawners

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 25 · prototype

```
void FCompositeCurveTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023052)

<a id="sym-1023061"></a>

## FCompositeCurveTableEditor::InitCurveTableEditor

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 27 · prototype

```
void FCompositeCurveTableEditor::InitCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023055)

<a id="sym-1023062"></a>

## FCompositeCurveTableEditor::CreateAndRegisterPropertiesTab

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 29 · prototype

```
void FCompositeCurveTableEditor::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023053)

<a id="sym-1023063"></a>

## FCompositeCurveTableEditor::SpawnTab_Properties

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 32 · prototype

```
TSharedRef<SDockTab> FCompositeCurveTableEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023054)

Комментарий исходника

```
Spawns the tab with the details view inside
```

<a id="sym-1023064"></a>

## FCompositeCurveTableEditor::GetToolkitFName

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 35 · prototype

```
FName FCompositeCurveTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023057)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1023065"></a>

## FCompositeCurveTableEditor::GetBaseToolkitName

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 36 · prototype

```
FText FCompositeCurveTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023058)

<a id="sym-1023066"></a>

## FCompositeCurveTableEditor::InitCurveTableLayout

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 39 · prototype

```
TSharedRef<FTabManager::FLayout> FCompositeCurveTableEditor::InitCurveTableLayout()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023056)

<a id="sym-1023067"></a>

## FCompositeCurveTableEditor::ShouldCreateDefaultStandaloneMenu

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 41 · function

```
bool FCompositeCurveTableEditor::ShouldCreateDefaultStandaloneMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1023068"></a>

## FCompositeCurveTableEditor::ShouldCreateDefaultToolbar

Source/Editor/CurveTableEditor/Private/CompositeCurveTableEditor.h, строка 42 · function

```
bool FCompositeCurveTableEditor::ShouldCreateDefaultToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1023069"></a>

## __anonc42b534d0111::MakeUniqueCurveName

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 108 · function

```
FName __anonc42b534d0111::MakeUniqueCurveName(UCurveTable * Table)
```

AST · строки 108–123

```
110 Вызывает check(Table != nullptr)
112 Объявляет — int incr = 0;
113 Объявляет — FName TestName = FName("Curve", incr);
115 Объявляет — const TMap<FName, FRealCurve*>& RowMap = Table->GetRowMap();
117 Цикл с условием — while (RowMap.Contains(TestName))
119   Записывает в TestName значение FName("Curve", ++incr)
122 Возвращает TestName
```

<a id="sym-1023070"></a>

## FCurveTableEditorItem::CachedKeyInfo::CachedKeyInfo

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 138 · function

```
FCurveTableEditorItem::CachedKeyInfo::CachedKeyInfo(FKeyHandle & InKeyHandle,FText InDisplayValue)
```

AST · строки 138–140

```
138 Инициализирует — : KeyHandle(InKeyHandle) , DisplayValue(InDisplayValue)
140 Пустое тело функции.
```

<a id="sym-1023071"></a>

## FCurveTableEditorItem::FCurveTableEditorItem

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 148 · function

```
FCurveTableEditorItem::FCurveTableEditorItem(TWeakPtr<FCurveTableEditor> InCurveTableEditor,const FCurveEditorTreeItemID & InTreeID,const FName & InRowId,FCurveTableEditorHandle InRowHandle,const TArray<FCurveTableEditorColumnHeaderDataPtr> & InColumns)
```

AST · строки 148–158

```
149 Инициализирует — : CurveTableEditor(InCurveTableEditor) , TreeID(InTreeID) , RowId(InRowId) , RowHandle(InRowHandle) , Columns(InColumns)
155 Записывает в DisplayName значение FText::FromName(InRowId)
157 Вызывает CacheKeys()
```

<a id="sym-1023072"></a>

## FCurveTableEditorItem::GenerateCurveEditorTreeWidget

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 160 · function

```
TSharedPtr<SWidget> FCurveTableEditorItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 160–189

```
162 Если (InColumnName == ColumnNames.Label)
164   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(4.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SAssignNew(InlineRenameWidget, SInlineEditableTextBlock) .Text(DisplayName) .ColorAndOpacity(FSlateColor::UseForeground()) .MaximumLength(NAME_SIZE-1) .OnTextCommitted(this, &FCurveTableEditorItem::HandleNameCommitted) .OnVerifyTextChanged(this, &FCurveTableEditorItem::VerifyNameChanged) ]
179 Иначе
179   Если (InColumnName == ColumnNames.SelectHeader)
181     Возвращает SNew(SCurveEditorTreeSelect, InCurveEditor, InTreeItemID, InTableRow)
183   Иначе
183     Если (InColumnName == ColumnNames.PinHeader)
185       Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, InTableRow)
188 Возвращает GenerateTableViewCell(InColumnName, InCurveEditor, InTreeItemID, InTableRow)
```

<a id="sym-1023073"></a>

## FCurveTableEditorItem::GenerateTableViewCell

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 191 · function

```
TSharedPtr<SWidget> FCurveTableEditorItem::GenerateTableViewCell(const FName & InColumnId,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 191–220

```
193 Если (!RowHandle.HasRichCurves())
195   Объявляет — FRealCurve* Curve = RowHandle.GetCurve();
196   Объявляет — FKeyHandle& KeyHandle = CellDataMap[InColumnId].KeyHandle;
198   Возвращает SNew(SNumericEntryBox<float>) .EditableTextBoxStyle( &FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("CurveTableEditor.Cell.Text") ) .Value_Lambda([this, KeyHandle] () { if (FRealCurve* Curve = RowHandle.GetCurve()) { return Curve->GetKeyValue(KeyHandle); } return 0.0f; }) .OnValueChanged_Lambda([this, KeyHandle] (float NewValue) { if (FRealCurve* Curve = RowHandle.GetCurve()) { FScopedTransaction Transaction(LOCTEXT("SetKeyValues", "Set Key Values")); RowHandle.ModifyOwner(); Curve->SetKeyValue(KeyHandle, NewValue); } }) .Justification(ETextJustify::Right)
219 Возвращает SNullWidget::NullWidget
```

<a id="sym-1023074"></a>

## FCurveTableEditorItem::GenerateTableViewCell::__anonc42b534d0202

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 200 · function

```
FCurveTableEditorItem::GenerateTableViewCell::__anonc42b534d0202()
```

Лямбда AST · строки 200–206

```
200 Захват лямбды — [this, KeyHandle]
201 Если (FRealCurve* Curve = RowHandle.GetCurve())
203   Возвращает Curve->GetKeyValue(KeyHandle)
205 Возвращает 0.0f
```

<a id="sym-1023075"></a>

## FCurveTableEditorItem::GenerateTableViewCell::__anonc42b534d0302

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 208 · function

```
FCurveTableEditorItem::GenerateTableViewCell::__anonc42b534d0302(float NewValue)
```

Лямбда AST · строки 208–215

```
207 Захват лямбды — [this, KeyHandle]
209 Если (FRealCurve* Curve = RowHandle.GetCurve())
211   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetKeyValues", "Set Key Values"));
212   Вызывает RowHandle.ModifyOwner()
213   Вызывает Curve->SetKeyValue(KeyHandle, NewValue)
```

<a id="sym-1023076"></a>

## FCurveTableEditorItem::CreateCurveModels

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 222 · function

```
void FCurveTableEditorItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 222–246

```
224 Если (RowHandle.HasRichCurves())
226   Если (RowHandle.GetRichCurve())
228     Объявляет — UCurveTable* const RawTable = RowHandle.CurveTable.Get();
230     Объявляет — TUniquePtr<FRichCurveEditorModelByHandle> NewCurve = MakeUnique<FRichCurveEditorModelByHandle>(RowHandle, RawTable);
231     Вызывает NewCurve->SetShortDisplayName(DisplayName)
232     Вызывает NewCurve->SetColor(FStyleColors::AccentOrange.GetSpecifiedColor())
233     Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
236 Иначе
238   Объявляет — const UCurveTable* Table = RowHandle.CurveTable.Get();
239   Объявляет — UCurveTable* RawTable = const_cast<UCurveTable*>(Table);
241   Объявляет — TUniquePtr<FRealCurveModel> NewCurveModel = MakeUnique<FRealCurveModel>(RowHandle, RawTable);
242   Вызывает NewCurveModel->SetShortDisplayName(DisplayName)
244   Вызывает OutCurveModels.Add(MoveTemp(NewCurveModel))
```

<a id="sym-1023077"></a>

## FCurveTableEditorItem::PassesFilter

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 248 · function

```
bool FCurveTableEditorItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

AST · строки 248–267

```
250 Если (InFilter->GetType() == ECurveEditorTreeFilterType::Text)
252   Объявляет — FString DisplayNameAsString = DisplayName.ToString();
254   Объявляет — const FCurveEditorTreeTextFilter* Filter = static_cast<const FCurveEditorTreeTextFilter*>(InFilter);
255   Перебор — for (const FCurveEditorTreeTextFilterTerm& Term : Filter->GetTerms())
257     Если (!Term.Match(DisplayNameAsString).IsTotalMatch())
259       Возвращает false
263   Возвращает true
266 Возвращает false
```

<a id="sym-1023078"></a>

## FCurveTableEditorItem::CacheKeys

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 269 · function

```
void FCurveTableEditorItem::CacheKeys()
```

AST · строки 269–284

```
271 Если (!RowHandle.HasRichCurves())
273   Если (FRealCurve* Curve = RowHandle.GetCurve())
275     Перебор — for (auto Col : Columns)
277       Объявляет — FKeyHandle KeyHandle = Curve->FindKey(Col->KeyTime);
278       Объявляет — float KeyValue = Curve->GetKeyValue(KeyHandle);
280       Вызывает CellDataMap.Add(Col->ColumnId, CachedKeyInfo(KeyHandle, FText::AsNumber(KeyValue)))
```

<a id="sym-1023079"></a>

## FCurveTableEditorItem::EnterRenameMode

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 286 · function

```
void FCurveTableEditorItem::EnterRenameMode()
```

Передаёт управление InlineRenameWidget->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает InlineRenameWidget->EnterEditingMode()
```

<a id="sym-1023080"></a>

## FCurveTableEditorItem::VerifyNameChanged

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 291 · function

```
bool FCurveTableEditorItem::VerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 291–312

```
293 Объявляет — FName CheckName = FName(*InText.ToString());
294 Если (CheckName == RowId)
296   Возвращает true
299 Если (RowHandle.CurveTable.IsValid())
301   Объявляет — UCurveTable* Table = RowHandle.CurveTable.Get();
302   Объявляет — const TMap<FName, FRealCurve*>& RowMap = Table->GetRowMap();
303   Если (RowMap.Contains(CheckName))
306     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyUsed", "Row Names Must Be Unique")
307     Возвращает false
309   Возвращает true
311 Возвращает false
```

<a id="sym-1023081"></a>

## FCurveTableEditorItem::HandleNameCommitted

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 314 · function

```
void FCurveTableEditorItem::HandleNameCommitted(const FText & CommittedText,ETextCommit::Type CommitInfo)
```

AST · строки 314–343

```
316 Если (CommitInfo == ETextCommit::OnEnter)
318   Объявляет — TSharedPtr<FCurveTableEditor> TableEditorPtr = CurveTableEditor.Pin();
319   Если (TableEditorPtr != nullptr)
321     Объявляет — FName OldName = RowId;
322     Объявляет — FName NewName = *CommittedText.ToString();
324     Записывает в DisplayName значение CommittedText
325     Вызывает InlineRenameWidget->SetText(DisplayName)
327     Записывает в RowHandle.RowName значение NewName
328     Записывает в RowId значение NewName
330     Вызывает TableEditorPtr->HandleCurveRename(TreeID, OldName, NewName)
332     Объявляет — TSharedPtr<FCurveEditor> CurveEditor = TableEditorPtr->GetCurveEditor();
333     Объявляет — FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(TreeID);
334     Перебор — for (FCurveModelID ModelID : TreeItem.GetCurves())
336       Если (FCurveModel* CurveModel = CurveEditor->FindCurve(ModelID))
338         Вызывает CurveModel->SetShortDisplayName(DisplayName)
```

<a id="sym-1023082"></a>

## FCurveTableEditor::RegisterTabSpawners

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 372 · function

```
void FCurveTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 372–379

```
374 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CurveTableEditor", "Curve Table Editor"))
376 Вызывает InTabManager->RegisterTabSpawner( CurveTableTabId, FOnSpawnTab::CreateSP(this, &FCurveTableEditor::SpawnTab_CurveTable) ) .SetDisplayName( LOCTEXT("CurveTableTab", "Curve Table") ) .SetGroup( WorkspaceMenuCategory.ToSharedRef() )
```

<a id="sym-1023083"></a>

## FCurveTableEditor::UnregisterTabSpawners

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 382 · function

```
void FCurveTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами  CurveTableTabId . Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает InTabManager->UnregisterTabSpawner( CurveTableTabId )
```

<a id="sym-1023084"></a>

## FCurveTableEditor::~FCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 388 · function

```
FCurveTableEditor::~FCurveTableEditor()
```

AST · строки 388–396

```
390 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
392 Если (UCurveTable* CurveTable = GetCurveTable())
394   Вызывает CurveTable->OnCurveTableChanged().RemoveAll(this)
```

<a id="sym-1023085"></a>

## FCurveTableEditor::InitCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 399 · function

```
void FCurveTableEditor::InitCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

AST · строки 399–418

```
401 Объявляет — const TSharedRef< FTabManager::FLayout > StandaloneDefaultLayout = InitCurveTableLayout();
403 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FCurveTableEditorModule::CurveTableEditorAppIdentifier, StandaloneDefaultLayout, ShouldCreateDefaultStandaloneMenu(), ShouldCreateDefaultToolbar(), Table )
405 Вызывает BindCommands()
406 Вызывает ExtendMenu()
407 Вызывает ExtendToolbar()
408 Вызывает RegenerateMenusAndToolbars()
410 Вызывает FReimportManager::Instance()->OnPostReimport().AddSP(this, &FCurveTableEditor::OnPostReimport)
412 Если (Table)
414   Вызывает Table->OnCurveTableChanged().AddSP(this, &FCurveTableEditor::RefreshTableRows)
417 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1023086"></a>

## FCurveTableEditor::InitCurveTableLayout

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 420 · function

```
TSharedRef<FTabManager::FLayout> FCurveTableEditor::InitCurveTableLayout()
```

AST · строки 420–433

```
422 Возвращает FTabManager::NewLayout("Standalone_CurveTableEditor_Layout_v1.1") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(CurveTableTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) )
```

<a id="sym-1023087"></a>

## FCurveTableEditor::BindCommands

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 435 · function

```
void FCurveTableEditor::BindCommands()
```

AST · строки 435–465

```
437 Вызывает FCurveTableEditorCommands::Register()
439 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Undo, FExecuteAction::CreateLambda([]{ GEditor->UndoTransaction(); }))
440 Вызывает ToolkitCommands->MapAction(FGenericCommands::Get().Redo, FExecuteAction::CreateLambda([]{ GEditor->RedoTransaction(); }))
442 Вызывает ToolkitCommands->MapAction( FCurveTableEditorCommands::Get().CurveViewToggle, FExecuteAction::CreateSP(this, &FCurveTableEditor::ToggleViewMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCurveTableEditor::IsCurveViewChecked) )
449 Вызывает ToolkitCommands->MapAction( FCurveTableEditorCommands::Get().AppendKeyColumn, FExecuteAction::CreateSP(this, &FCurveTableEditor::OnAddNewKeyColumn) )
454 Вызывает ToolkitCommands->MapAction( FCurveTableEditorCommands::Get().RenameSelectedCurve, FExecuteAction::CreateSP(this, &FCurveTableEditor::OnRenameCurve) )
460 Вызывает ToolkitCommands->MapAction( FCurveTableEditorCommands::Get().DeleteSelectedCurves, FExecuteAction::CreateSP(this, &FCurveTableEditor::OnDeleteCurves) )
```

<a id="sym-1023088"></a>

## FCurveTableEditor::BindCommands::__anonc42b534d0402

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 439 · function

```
FCurveTableEditor::BindCommands::__anonc42b534d0402
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — []
439 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1023089"></a>

## FCurveTableEditor::BindCommands::__anonc42b534d0502

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 440 · function

```
FCurveTableEditor::BindCommands::__anonc42b534d0502
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — []
440 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1023090"></a>

## FCurveTableEditor::IsReadOnly

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 467 · function

```
bool FCurveTableEditor::IsReadOnly() const
```

AST · строки 467–471

```
470 Возвращает GetCurveTable()->IsA<UCompositeCurveTable>()
```

<a id="sym-1023091"></a>

## FCurveTableEditor::ExtendMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 473 · function

```
void FCurveTableEditor::ExtendMenu()
```

AST · строки 473–500

```
475 Записывает в MenuExtender значение MakeShareable(new FExtender)
477 Операция — struct Local { static void ExtendMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("CurveTableEditor", LOCTEXT("CurveTableEditor", "Curve Table")); { MenuBuilder.AddMenuEntry(FCurveTableEditorCommands::Get().CurveViewToggle); } MenuBuilder.EndSection(); } }
489 Вызывает MenuExtender->AddMenuExtension( "WindowLayout", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::ExtendMenu) )
496 Вызывает AddMenuExtender(MenuExtender)
498 Объявляет — FCurveTableEditorModule& CurveTableEditorModule = FModuleManager::LoadModuleChecked<FCurveTableEditorModule>("CurveTableEditor");
499 Вызывает AddMenuExtender(CurveTableEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1023092"></a>

## FCurveTableEditor::ExtendMenu::Local::ExtendMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 479 · function

```
void FCurveTableEditor::ExtendMenu::Local::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 479–486

```
481 Вызывает MenuBuilder.BeginSection("CurveTableEditor", LOCTEXT("CurveTableEditor", "Curve Table"))
483 Вызывает MenuBuilder.AddMenuEntry(FCurveTableEditorCommands::Get().CurveViewToggle)
485 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1023093"></a>

## FCurveTableEditor::ExtendToolbar

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 502 · function

```
void FCurveTableEditor::ExtendToolbar()
```

AST · строки 502–551

```
504 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
506 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ParentToolbarBuilder) { ParentToolbarBuilder.BeginSection("CurveTable"); ParentToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FCurveTableEditor::Reimport_Execute, GetEditingObject())), NAME_None, FText::GetEmpty(), LOCTEXT("Reimport_Tooltip", "Reimport the Curve Table from the source file.  All changes will be lost.  This action cannot be undone."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Reimport") ); bool HasRichCurves = GetCurveTable()->HasRichCurves(); ParentToolbarBuilder.AddWidget( SNew(SSegmentedControl<ECurveTableViewMode>) .Visibility(HasRichCurves ? EVisibility::Collapsed : EVisibility::Visible) .OnValueChanged_Lambda([this] (ECurveTableViewMode InMode) {if (InMode != GetViewMode()) ToggleViewMode(); } ) .Value(this, &FCurveTableEditor::GetViewMode) +SSegmentedControl<ECurveTableViewMode>::Slot(ECurveTableViewMode::CurveTable) .Icon(FAppStyle::Get().GetBrush("CurveTableEditor.CurveView")) +SSegmentedControl<ECurveTableViewMode>::Slot(ECurveTableViewMode::Grid) .Icon(FAppStyle::Get().GetBrush("CurveTableEditor.TableView")) ); if (!IsReadOnly()) { ParentToolbarBuilder.AddToolBarButton( FCurveTableEditorCommands::Get().AppendKeyColumn, NAME_None, FText::GetEmpty(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Sequencer.KeyTriangle20")); } ParentToolbarBuilder.EndSection(); }) )
550 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-1023094"></a>

## FCurveTableEditor::ExtendToolbar::__anonc42b534d0602

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 511 · function

```
FCurveTableEditor::ExtendToolbar::__anonc42b534d0602(FToolBarBuilder& ParentToolbarBuilder)
```

Лямбда AST · строки 511–547

```
510 Захват лямбды — [this]
512 Вызывает ParentToolbarBuilder.BeginSection("CurveTable")
514 Вызывает ParentToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FCurveTableEditor::Reimport_Execute, GetEditingObject())), NAME_None, FText::GetEmpty(), LOCTEXT("Reimport_Tooltip", "Reimport the Curve Table from the source file.  All changes will be lost.  This action cannot be undone."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Reimport") )
522 Объявляет — bool HasRichCurves = GetCurveTable()->HasRichCurves();
523 Вызывает ParentToolbarBuilder.AddWidget( SNew(SSegmentedControl<ECurveTableViewMode>) .Visibility(HasRichCurves ? EVisibility::Collapsed : EVisibility::Visible) .OnValueChanged_Lambda([this] (ECurveTableViewMode InMode) {if (InMode != GetViewMode()) ToggleViewMode(); } ) .Value(this, &FCurveTableEditor::GetViewMode) +SSegmentedControl<ECurveTableViewMode>::Slot(ECurveTableViewMode::CurveTable) .Icon(FAppStyle::Get().GetBrush("CurveTableEditor.CurveView")) +SSegmentedControl<ECurveTableViewMode>::Slot(ECurveTableViewMode::Grid) .Icon(FAppStyle::Get().GetBrush("CurveTableEditor.TableView")) )
536 Если (!IsReadOnly())
538   Вызывает ParentToolbarBuilder.AddToolBarButton( FCurveTableEditorCommands::Get().AppendKeyColumn, NAME_None, FText::GetEmpty(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Sequencer.KeyTriangle20"))
546 Вызывает ParentToolbarBuilder.EndSection()
```

<a id="sym-1023095"></a>

## FCurveTableEditor::ExtendToolbar::__anonc42b534d0602::__anonc42b534d0702

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 526 · function

```
FCurveTableEditor::ExtendToolbar::__anonc42b534d0602::__anonc42b534d0702(ECurveTableViewMode InMode)
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this]
526 Если (InMode != GetViewMode())
526   Вызывает ToggleViewMode()
```

<a id="sym-1023096"></a>

## FCurveTableEditor::GetToolkitFName

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 553 · function

```
FName FCurveTableEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CurveTableEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает FName("CurveTableEditor")
```

<a id="sym-1023097"></a>

## FCurveTableEditor::GetBaseToolkitName

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 558 · function

```
FText FCurveTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "CurveTable Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает LOCTEXT( "AppLabel", "CurveTable Editor" )
```

<a id="sym-1023098"></a>

## FCurveTableEditor::GetWorldCentricTabPrefix

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 563 · function

```
FString FCurveTableEditor::GetWorldCentricTabPrefix() const
```

AST · строки 563–566

```
565 Возвращает LOCTEXT("WorldCentricTabPrefix", "CurveTable ").ToString()
```

<a id="sym-1023099"></a>

## FCurveTableEditor::GetWorldCentricTabColorScale

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 568 · function

```
FLinearColor FCurveTableEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-1023100"></a>

## FCurveTableEditor::PreChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 573 · function

```
void FCurveTableEditor::PreChange(const UCurveTable * Changed,FCurveTableEditorUtils::ECurveTableChangeInfo Info)
```

AST · строки 573–575

```
574 Пустое тело функции.
```

<a id="sym-1023101"></a>

## FCurveTableEditor::PostUndo

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 577 · function

```
void FCurveTableEditor::PostUndo(bool bSuccess)
```

Передаёт управление RefreshCachedCurveTable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает RefreshCachedCurveTable()
```

<a id="sym-1023102"></a>

## FCurveTableEditor::PostRedo

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 582 · function

```
void FCurveTableEditor::PostRedo(bool bSuccess)
```

Передаёт управление RefreshCachedCurveTable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает RefreshCachedCurveTable()
```

<a id="sym-1023103"></a>

## FCurveTableEditor::PostChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 587 · function

```
void FCurveTableEditor::PostChange(const UCurveTable * Changed,FCurveTableEditorUtils::ECurveTableChangeInfo Info)
```

AST · строки 587–594

```
589 Объявляет — const UCurveTable* Table = GetCurveTable();
590 Если (Changed == Table)
592   Вызывает HandlePostChange()
```

<a id="sym-1023104"></a>

## FCurveTableEditor::GetCurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 596 · function

```
UCurveTable * FCurveTableEditor::GetCurveTable() const
```

AST · строки 596–599

```
598 Возвращает Cast<UCurveTable>(GetEditingObject())
```

<a id="sym-1023105"></a>

## FCurveTableEditor::HandlePostChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 601 · function

```
void FCurveTableEditor::HandlePostChange()
```

Передаёт управление RefreshCachedCurveTable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 601–604

```
603 Вызывает RefreshCachedCurveTable()
```

<a id="sym-1023106"></a>

## FCurveTableEditor::SpawnTab_CurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 606 · function

```
TSharedRef<SDockTab> FCurveTableEditor::SpawnTab_CurveTable(const FSpawnTabArgs & Args)
```

AST · строки 606–749

```
608 Вызывает check( Args.GetTabId().TabType == CurveTableTabId )
610 Записывает в bUpdatingTableViewSelection значение false
612 Объявляет — bool bTableIsReadOnly = IsReadOnly();
614 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
617 Записывает в ColumnNamesHeaderRow значение SNew(SHeaderRow) .Visibility(this, &FCurveTableEditor::GetTableViewControlsVisibility)
620 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
622 Объявляет — FCurveEditorInitParams CurveEditorInitParams;
623 Вызывает CurveEditor->InitCurveEditor(CurveEditorInitParams)
628 Вызывает GEditor->UnregisterForUndo(CurveEditor.Get())
631 Записывает в CurveEditorTree значение SNew(SCurveEditorTree, CurveEditor.ToSharedRef()) .OnTreeViewScrolled(this, &FCurveTableEditor::OnCurveTreeViewScrolled) .OnMouseButtonDoubleClick(this, &FCurveTableEditor::OnRequestCurveRename) .OnContextMenuOpening(this, &FCurveTableEditor::OnOpenCurveMenu)
636 Объявляет — TSharedRef<SCurveEditorPanel> CurveEditorPanel = SNew(SCurveEditorPanel, CurveEditor.ToSharedRef());
638 Записывает в TableView значение SNew(SListView<FCurveEditorTreeItemID>) .IsEnabled(!bTableIsReadOnly) .ListItemsSource(&EmptyItems) .OnListViewScrolled(this, &FCurveTableEditor::OnTableViewScrolled) .HeaderRow(ColumnNamesHeaderRow) .OnGenerateRow(CurveEditorTree.Get(), &SCurveEditorTree::GenerateRow) .ExternalScrollbar(VerticalScrollBar) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged_Lambda( [this](TListTypeTraits<FCurveEditorTreeItemID>::NullableType InItemID, ESelectInfo::Type Type) { this->OnTableViewSelectionChanged(InItemID, Type); } )
654 Вызывает CurveEditor->GetTree()->Events.OnItemsChanged.AddSP(this, &FCurveTableEditor::RefreshTableRows)
655 Вызывает CurveEditor->GetTree()->Events.OnSelectionChanged.AddSP(this, &FCurveTableEditor::RefreshTableRowsSelection)
657 Записывает в ViewMode значение GetCurveTable()->HasRichCurves() ? ECurveTableViewMode::CurveTable : ECurveTableViewMode::Grid
659 Вызывает RefreshCachedCurveTable()
661 Возвращает SNew(SDockTab) .Label( LOCTEXT("CurveTableTitle", "Curve Table") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8, 0)) [ MakeToolbar(CurveEditorPanel) ] +SVerticalBox::Slot() [ SNew(SSplitter) +SSplitter::Slot() .Value(.2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0, 0, 0, 1) // adjusting padding so as to line up the rows in the cell view .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f, 4.f, 0.0) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("Curve", "Curve")) .OnClicked(this, &FCurveTableEditor::OnAddCurveClicked) .Visibility(bTableIsReadOnly ? EVisibility::Collapsed : EVisibility::Visible) ] +SHorizontalBox::Slot() [ SNew(SCurveEditorTreeTextFilter, CurveEditor) ] ] +SVerticalBox::Slot() [ CurveEditorTree.ToSharedRef() ] ] +SSplitter::Slot() [ SNew(SHorizontalBox) .Visibility(this, &FCurveTableEditor::GetTableViewControlsVisibility) +SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) +SScrollBox::Slot() [ TableView.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SSplitter::Slot() [ SNew(SBox) .Visibility(this, &FCurveTableEditor::GetCurveViewControlsVisibility) .IsEnabled(!bTableIsReadOnly) [ CurveEditorPanel ] ] ] ] ]
```

<a id="sym-1023107"></a>

## FCurveTableEditor::SpawnTab_CurveTable::__anonc42b534d0802

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 649 · function

```
FCurveTableEditor::SpawnTab_CurveTable::__anonc42b534d0802(TListTypeTraits<FCurveEditorTreeItemID>::NullableType InItemID, ESelectInfo::Type Type)
```

Лямбда AST · строки 649–651

```
648 Захват лямбды — [this]
650 Вызывает this->OnTableViewSelectionChanged(InItemID, Type)
```

<a id="sym-1023108"></a>

## FCurveTableEditor::RefreshTableRows

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 751 · function

```
void FCurveTableEditor::RefreshTableRows()
```

AST · строки 751–757

```
753 Если (TableView && CurveEditor)
755   Вызывает TableView->RequestListRefresh()
```

<a id="sym-1023109"></a>

## FCurveTableEditor::RefreshTableRowsSelection

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 759 · function

```
void FCurveTableEditor::RefreshTableRowsSelection()
```

AST · строки 759–782

```
761 Если (bUpdatingTableViewSelection == false && TableView && CurveEditor)
763   Объявляет — TGuardValue<bool> SelectionGuard(bUpdatingTableViewSelection, true);
765   Объявляет — TArray<FCurveEditorTreeItemID> CurrentTreeWidgetSelection;
766   Вызывает TableView->GetSelectedItems(CurrentTreeWidgetSelection)
767   Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurrentCurveEditorTreeSelection = CurveEditor->GetTreeSelection();
769   Объявляет — TArray<FCurveEditorTreeItemID> NewTreeWidgetSelection;
770   Перебор — for (const TPair<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurveEditorTreeSelectionEntry : CurrentCurveEditorTreeSelection)
772     Если (CurveEditorTreeSelectionEntry.Value != ECurveEditorTreeSelectionState::None)
774       Вызывает NewTreeWidgetSelection.Add(CurveEditorTreeSelectionEntry.Key)
775       Вызывает CurrentTreeWidgetSelection.RemoveSwap(CurveEditorTreeSelectionEntry.Key)
779   Вызывает TableView->SetItemSelection(CurrentTreeWidgetSelection, false, ESelectInfo::Direct)
780   Вызывает TableView->SetItemSelection(NewTreeWidgetSelection, true, ESelectInfo::Direct)
```

<a id="sym-1023110"></a>

## FCurveTableEditor::OnTableViewSelectionChanged

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 784 · function

```
void FCurveTableEditor::OnTableViewSelectionChanged(FCurveEditorTreeItemID ItemID,ESelectInfo::Type)
```

AST · строки 784–791

```
786 Если (bUpdatingTableViewSelection == false && TableView && CurveEditor)
788   Объявляет — TGuardValue<bool> SelectionGuard(bUpdatingTableViewSelection, true);
789   Вызывает CurveEditor->GetTree()->SetDirectSelection(TableView->GetSelectedItems(), CurveEditor.Get())
```

<a id="sym-1023111"></a>

## FCurveTableEditor::RefreshCachedCurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 793 · function

```
void FCurveTableEditor::RefreshCachedCurveTable()
```

AST · строки 793–944

```
795 Если (!CurveEditor)
797   Завершает вызов без значения
802 Объявляет — const TSet<FCurveModelID>& Pinned = CurveEditor->GetPinnedCurves();
803 Объявляет — TSet<FName> PinnedCurves;
804 Перебор — for (auto PinnedCurveID : Pinned)
806   Объявляет — FCurveEditorTreeItemID TreeID = CurveEditor->GetTreeIDFromCurveID(PinnedCurveID);
807   Если (RowIDMap.Contains(TreeID))
809     Вызывает PinnedCurves.Add(RowIDMap[TreeID])
813 Объявляет — TSet<FName> SelectedCurves;
814 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Selected = CurveEditor->GetTreeSelection();
815 Перебор — for (const TPair<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& SelectionEntry: Selected)
817   Если (SelectionEntry.Value != ECurveEditorTreeSelectionState::None)
819     Если (RowIDMap.Contains(SelectionEntry.Key))
821       Вызывает SelectedCurves.Add(RowIDMap[SelectionEntry.Key])
827 Объявляет — TArray<FCurveEditorTreeItemID> NewSelectedItems;
829 Если (TableView)
831   Вызывает TableView->SetItemsSource(&EmptyItems)
834 Вызывает CurveEditor->RemoveAllTreeItems()
836 Вызывает ColumnNamesHeaderRow->ClearColumns()
837 Вызывает AvailableColumns.Empty()
838 Вызывает RowIDMap.Empty()
840 Объявляет — UCurveTable* Table = GetCurveTable();
841 Если (!Table || Table->GetRowMap().Num() == 0)
843   Завершает вызов без значения
846 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
847 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
848 Объявляет — static const float CellPadding = 10.0f;
850 Если (Table->HasRichCurves())
852   Записывает в InterpMode значение RCIM_Cubic
853   Перебор — for (const TPair<FName, FRichCurve*>& CurveRow : Table->GetRichCurveRowMap())
856     Объявляет — const FName& CurveName = CurveRow.Key;
857     Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID());
858     Вызывает TreeItem->SetStrongItem(MakeShared<FCurveTableEditorItem>(SharedThis(this), TreeItem->GetID(), CurveName, FCurveTableEditorHandle(Table, CurveName), AvailableColumns))
859     Вызывает RowIDMap.Add(TreeItem->GetID(), CurveName)
861     Если (SelectedCurves.Contains(CurveName))
863       Вызывает NewSelectedItems.Add(TreeItem->GetID())
866     Если (PinnedCurves.Contains(CurveName))
868       Перебор — for (auto ModelID : TreeItem->GetCurves())
870         Вызывает CurveEditor->PinCurve(ModelID)
876 Иначе
879   Объявляет — TArray<float> UniqueColumns;
880   Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : Table->GetRowMap())
882     Объявляет — FRealCurve* Curve = CurveRow.Value;
883     Цикл — for (auto CurveIt(Curve->GetKeyHandleIterator()); CurveIt; ++CurveIt)
885       Вызывает UniqueColumns.AddUnique(Curve->GetKeyTime(*CurveIt))
888   Вызывает UniqueColumns.Sort()
889   Перебор — for (const float& ColumnTime : UniqueColumns)
891     Объявляет — const FText ColumnText = FText::AsNumber(ColumnTime);
892     Объявляет — FCurveTableEditorColumnHeaderDataPtr CachedColumnData = MakeShareable(new FCurveTableEditorColumnHeaderData());
893     Записывает в CachedColumnData->ColumnId значение *ColumnText.ToString()
894     Записывает в CachedColumnData->DisplayName значение ColumnText
895     Записывает в CachedColumnData->DesiredColumnWidth значение FontMeasure->Measure(CachedColumnData->DisplayName, CellTextStyle.Font).X + CellPadding
896     Записывает в CachedColumnData->KeyTime значение ColumnTime
898     Вызывает AvailableColumns.Add(CachedColumnData)
900     Вызывает ColumnNamesHeaderRow->AddColumn( GenerateHeaderColumnForKey(CachedColumnData) )
906   Записывает в InterpMode значение RCIM_None
907   Перебор — for (const TPair<FName, FSimpleCurve*>& CurveRow : Table->GetSimpleCurveRowMap())
909     Если (InterpMode == RCIM_None)
911       Записывает в InterpMode значение CurveRow.Value->GetKeyInterpMode()
914     Объявляет — const FName& CurveName = CurveRow.Key;
915     Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID());
916     Объявляет — TSharedPtr<FCurveTableEditorItem> NewItem = MakeShared<FCurveTableEditorItem>(SharedThis(this), TreeItem->GetID(), CurveName, FCurveTableEditorHandle(Table, CurveName), AvailableColumns);
917     Вызывает OnColumnsChanged.AddSP(NewItem.ToSharedRef(), &FCurveTableEditorItem::CacheKeys)
918     Вызывает TreeItem->SetStrongItem(NewItem)
919     Вызывает RowIDMap.Add(TreeItem->GetID(), CurveName)
921     Если (SelectedCurves.Contains(CurveName))
923       Вызывает NewSelectedItems.Add(TreeItem->GetID())
926     Если (PinnedCurves.Contains(CurveName))
928       Перебор — for (auto ModelID : TreeItem->GetOrCreateCurves(CurveEditor.Get()))
930         Вызывает CurveEditor->PinCurve(ModelID)
936 Если (TableView)
938   Вызывает TableView->SetItemsSource(&CurveEditorTree->GetSourceItems())
941 Объявляет — TGuardValue<bool> SelectionGuard(bUpdatingTableViewSelection, true);
942 Вызывает CurveEditor->SetTreeSelection(MoveTemp(NewSelectedItems))
```

<a id="sym-1023112"></a>

## FCurveTableEditor::OnCurveTreeViewScrolled

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 946 · function

```
void FCurveTableEditor::OnCurveTreeViewScrolled(double InScrollOffset)
```

AST · строки 946–955

```
948 Объявляет — const UCurveTable* CurveTable = GetCurveTable();
951 Если (TableView && ((CurveTable && CurveTable->HasRichCurves()) || AvailableColumns.Num() > 0))
953   Вызывает TableView->SetScrollOffset(InScrollOffset)
```

<a id="sym-1023113"></a>

## FCurveTableEditor::OnTableViewScrolled

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 958 · function

```
void FCurveTableEditor::OnTableViewScrolled(double InScrollOffset)
```

Передаёт управление CurveEditorTree->SetScrollOffset с аргументами InScrollOffset. Сам вызов записан как отдельная инструкция.

AST · строки 958–962

```
961 Вызывает CurveEditorTree->SetScrollOffset(InScrollOffset)
```

<a id="sym-1023114"></a>

## FCurveTableEditor::OnPostReimport

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 964 · function

```
void FCurveTableEditor::OnPostReimport(UObject * InObject,bool)
```

AST · строки 964–971

```
966 Объявляет — const UCurveTable* Table = GetCurveTable();
967 Если (Table && Table == InObject)
969   Вызывает RefreshCachedCurveTable()
```

<a id="sym-1023115"></a>

## FCurveTableEditor::GetTableViewControlsVisibility

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 973 · function

```
EVisibility FCurveTableEditor::GetTableViewControlsVisibility() const
```

AST · строки 973–976

```
975 Возвращает ViewMode == ECurveTableViewMode::CurveTable ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023116"></a>

## FCurveTableEditor::GetCurveViewControlsVisibility

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 978 · function

```
EVisibility FCurveTableEditor::GetCurveViewControlsVisibility() const
```

AST · строки 978–981

```
980 Возвращает ViewMode == ECurveTableViewMode::Grid ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023117"></a>

## FCurveTableEditor::ToggleViewMode

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 983 · function

```
void FCurveTableEditor::ToggleViewMode()
```

AST · строки 983–986

```
985 Записывает в ViewMode значение (ViewMode == ECurveTableViewMode::CurveTable) ? ECurveTableViewMode::Grid : ECurveTableViewMode::CurveTable
```

<a id="sym-1023118"></a>

## FCurveTableEditor::IsCurveViewChecked

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 988 · function

```
bool FCurveTableEditor::IsCurveViewChecked() const
```

AST · строки 988–991

```
990 Возвращает (ViewMode == ECurveTableViewMode::CurveTable)
```

<a id="sym-1023119"></a>

## FCurveTableEditor::MakeToolbar

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 993 · function

```
TSharedRef<SWidget> FCurveTableEditor::MakeToolbar(TSharedRef<SCurveEditorPanel> & InEditorPanel)
```

AST · строки 993–1016

```
996 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(InEditorPanel->GetCommands(), FMultiBoxCustomization::None, InEditorPanel->GetToolbarExtender(), true);
997 Вызывает ToolBarBuilder.BeginSection("Asset")
998 Вызывает ToolBarBuilder.EndSection()
1001 Объявляет — bool bHasRichCurves = GetCurveTable()->HasRichCurves();
1002 Объявляет — bool bTableIsReadOnly = IsReadOnly();
1004 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &FCurveTableEditor::GetCurveViewControlsVisibility) [ ToolBarBuilder.MakeWidget() ] ]
```

<a id="sym-1023120"></a>

## FCurveTableEditor::OnAddCurveClicked

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1018 · function

```
FReply FCurveTableEditor::OnAddCurveClicked()
```

AST · строки 1018–1055

```
1020 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddCurve", "Add Curve"));
1022 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1023 Вызывает check(Table != nullptr)
1025 Вызывает Table->Modify()
1026 Если (Table->HasRichCurves())
1028   Объявляет — FName NewCurveUnique = MakeUniqueCurveName(Table);
1029   Объявляет — FRichCurve& NewCurve = Table->AddRichCurve(NewCurveUnique);
1030   Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID());
1031   Вызывает TreeItem->SetStrongItem(MakeShared<FCurveTableEditorItem>(SharedThis(this), TreeItem->GetID(), NewCurveUnique, FCurveTableEditorHandle(Table, NewCurveUnique), AvailableColumns))
1032   Вызывает RowIDMap.Add(TreeItem->GetID(), NewCurveUnique)
1034 Иначе
1036   Объявляет — FName NewCurveUnique = MakeUniqueCurveName(Table);
1037   Объявляет — FSimpleCurve& RealCurve = Table->AddSimpleCurve(NewCurveUnique);
1038   Вызывает RealCurve.SetKeyInterpMode(InterpMode)
1041   Перебор — for (auto Column : AvailableColumns)
1043     Вызывает RealCurve.AddKey(Column->KeyTime, 0.0)
1046   Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID());
1047   Объявляет — TSharedPtr<FCurveTableEditorItem> NewItem = MakeShared<FCurveTableEditorItem>(SharedThis(this), TreeItem->GetID(), NewCurveUnique, FCurveTableEditorHandle(Table, NewCurveUnique), AvailableColumns);
1048   Вызывает OnColumnsChanged.AddSP(NewItem.ToSharedRef(), &FCurveTableEditorItem::CacheKeys)
1049   Вызывает TreeItem->SetStrongItem(NewItem)
1050   Вызывает RowIDMap.Add(TreeItem->GetID(), NewCurveUnique)
1054 Возвращает FReply::Handled()
```

<a id="sym-1023121"></a>

## FCurveTableEditor::OnAddNewKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1057 · function

```
void FCurveTableEditor::OnAddNewKeyColumn()
```

AST · строки 1057–1080

```
1059 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1060 Вызывает check(Table != nullptr)
1062 Если (!Table->HasRichCurves())
1065   Объявляет — float NewKeyTime = 1.0;
1066   Если (AvailableColumns.Num() > 1)
1068     Объявляет — float LastKeyTime = AvailableColumns[AvailableColumns.Num() - 1]->KeyTime;
1069     Объявляет — float PrevKeyTime = AvailableColumns[AvailableColumns.Num() - 2]->KeyTime;
1070     Записывает в NewKeyTime значение 2.*LastKeyTime - PrevKeyTime
1072   Иначе
1072     Если (AvailableColumns.Num() > 0)
1074       Объявляет — float LastKeyTime = AvailableColumns[AvailableColumns.Num() - 1]->KeyTime;
1075       Записывает в NewKeyTime значение LastKeyTime + 1
1078   Вызывает AddNewKeyColumn(NewKeyTime)
```

<a id="sym-1023122"></a>

## FCurveTableEditor::AddNewKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1082 · function

```
void FCurveTableEditor::AddNewKeyColumn(float NewKeyTime)
```

AST · строки 1082–1119

```
1084 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1085 Вызывает check(Table != nullptr)
1087 Если (!Table->HasRichCurves())
1089   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddKeyColumn", "AddKeyColumn"));
1090   Вызывает Table->Modify()
1095   Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : Table->GetRowMap())
1097     Объявляет — FRealCurve* Curve = CurveRow.Value;
1098     Вызывает Curve->UpdateOrAddKey(NewKeyTime, Curve->Eval(NewKeyTime))
1102   Объявляет — FCurveTableEditorColumnHeaderDataPtr ColumnData = MakeShareable(new FCurveTableEditorColumnHeaderData());
1103   Объявляет — const FText ColumnText = FText::AsNumber(NewKeyTime);
1104   Записывает в ColumnData->ColumnId значение *ColumnText.ToString()
1105   Записывает в ColumnData->DisplayName значение ColumnText
1106   Записывает в ColumnData->KeyTime значение NewKeyTime
1108   Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1109   Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
1110   Записывает в ColumnData->DesiredColumnWidth значение FontMeasure->Measure(ColumnData->DisplayName, CellTextStyle.Font).X + 10.f
1112   Вызывает AvailableColumns.Add(ColumnData)
1115   Вызывает OnColumnsChanged.Broadcast()
1117   Вызывает ColumnNamesHeaderRow->AddColumn( GenerateHeaderColumnForKey(ColumnData) )
```

<a id="sym-1023123"></a>

## FCurveTableEditor::OnRequestCurveRename

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1121 · function

```
void FCurveTableEditor::OnRequestCurveRename(FCurveEditorTreeItemID TreeItemId)
```

AST · строки 1121–1133

```
1123 Объявляет — const FCurveEditorTreeItem* TreeItem = CurveEditor->FindTreeItem(TreeItemId);
1124 Если (TreeItem != nullptr)
1126   Объявляет — TSharedPtr<ICurveEditorTreeItem> CurveEditorTreeItem = TreeItem->GetItem();
1127   Если (CurveEditorTreeItem.IsValid())
1129     Объявляет — TSharedPtr<FCurveTableEditorItem> CurveTableEditorItem = StaticCastSharedPtr<FCurveTableEditorItem>(CurveEditorTreeItem);
1130     Вызывает CurveTableEditorItem->EnterRenameMode()
```

<a id="sym-1023124"></a>

## FCurveTableEditor::HandleCurveRename

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1135 · function

```
void FCurveTableEditor::HandleCurveRename(FCurveEditorTreeItemID & TreeID,FName & CurrentCurve,FName & NewCurveName)
```

AST · строки 1135–1152

```
1138 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1139 Вызывает check(Table != nullptr)
1141 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCurve", "Rename Curve"));
1142 Вызывает Table->SetFlags(RF_Transactional)
1143 Вызывает Table->Modify()
1144 Вызывает Table->RenameRow(CurrentCurve, NewCurveName)
1146 Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
1147 Вызывает Table->PostEditChangeProperty(PropertyChangeStruct)
1150 Записывает в RowIDMap[TreeID] значение NewCurveName
```

<a id="sym-1023125"></a>

## FCurveTableEditor::OnRenameCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1154 · function

```
void FCurveTableEditor::OnRenameCurve()
```

AST · строки 1154–1164

```
1156 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& SelectedRows = CurveEditor->GetTreeSelection();
1157 Если (SelectedRows.Num() == 1)
1159   Перебор — for (auto Item : SelectedRows)
1161     Вызывает OnRequestCurveRename(Item.Key)
```

<a id="sym-1023126"></a>

## FCurveTableEditor::OnDeleteCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1166 · function

```
void FCurveTableEditor::OnDeleteCurves()
```

AST · строки 1166–1193

```
1168 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1169 Вызывает check(Table != nullptr)
1171 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState> SelectedRows = CurveEditor->GetTreeSelection();
1173 Если (SelectedRows.Num() >= 1)
1175   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteCurveRow", "Delete Curve Rows"));
1176   Вызывает Table->SetFlags(RF_Transactional)
1177   Вызывает Table->Modify()
1179   Перебор — for (auto Item : SelectedRows)
1181     Вызывает CurveEditor->RemoveTreeItem(Item.Key)
1183     Объявляет — FName& CurveName = RowIDMap[Item.Key];
1185     Вызывает Table->DeleteRow(CurveName)
1187     Вызывает RowIDMap.Remove(Item.Key)
1190   Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
1191   Вызывает Table->PostEditChangeProperty(PropertyChangeStruct)
```

<a id="sym-1023127"></a>

## FCurveTableEditor::OnOpenCurveMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1195 · function

```
TSharedPtr<SWidget> FCurveTableEditor::OnOpenCurveMenu()
```

AST · строки 1195–1225

```
1197 Объявляет — int32 SelectedRowCount = CurveEditor->GetTreeSelection().Num();
1198 Если (SelectedRowCount > 0 && !IsReadOnly())
1200   Объявляет — FMenuBuilder MenuBuilder(true /*auto close*/, ToolkitCommands);
1201   Вызывает MenuBuilder.BeginSection("Edit")
1202   Если (SelectedRowCount == 1)
1204     Вызывает MenuBuilder.AddMenuEntry( FCurveTableEditorCommands::Get().RenameSelectedCurve, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit") )
1212   Вызывает MenuBuilder.AddMenuEntry( FCurveTableEditorCommands::Get().DeleteSelectedCurves, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete") )
1219   Вызывает MenuBuilder.EndSection()
1221   Возвращает MenuBuilder.MakeWidget()
1224 Возвращает SNullWidget::NullWidget
```

<a id="sym-1023128"></a>

## FCurveTableEditor::OnDeleteKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1227 · function

```
void FCurveTableEditor::OnDeleteKeyColumn(float KeyTime)
```

AST · строки 1227–1279

```
1229 Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1230 Вызывает check(Table != nullptr)
1232 Если (!Table->HasRichCurves())
1235   Объявляет — int FoundIndex = -1;
1236   Цикл — for (int i = 0; i < AvailableColumns.Num(); i++)
1238     Если (FMath::IsNearlyEqual(KeyTime, AvailableColumns[i]->KeyTime, KINDA_SMALL_NUMBER))
1240       Записывает в FoundIndex значение i
1241       Выходит из ближайшего цикла или switch — break;
1244   Если (FoundIndex < 0)
1246     Завершает вызов без значения
1249   Объявляет — FCurveTableEditorColumnHeaderDataPtr ColumnData = AvailableColumns[FoundIndex];
1250   Если (ColumnData.IsValid())
1254     Вызывает AvailableColumns.RemoveAt(FoundIndex)
1255     Вызывает ColumnNamesHeaderRow->RemoveColumn(ColumnData->ColumnId)
1258     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteKeyColumn", "Delete Key Column"));
1259     Вызывает Table->Modify()
1261     Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : Table->GetRowMap())
1263       Объявляет — FRealCurve* Curve = CurveRow.Value;
1264       Объявляет — FKeyHandle KeyHandle = Curve->FindKey(KeyTime);
1265       Если (KeyHandle != FKeyHandle::Invalid())
1267         Вызывает Curve->DeleteKey(KeyHandle)
1271     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
1272     Вызывает Table->PostEditChangeProperty(PropertyChangeStruct)
1275     Вызывает OnColumnsChanged.Broadcast()
```

<a id="sym-1023129"></a>

## FCurveTableEditor::VerifyValidRetime

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1281 · function

```
bool FCurveTableEditor::VerifyValidRetime(const FText & InText,FText & OutErrorMessage,float OriginalTime)
```

AST · строки 1281–1302

```
1283 Если (!InText.IsNumeric())
1285   Записывает в OutErrorMessage значение LOCTEXT("KeysMustBeNumeric", "Key Times must be numeric.")
1286   Возвращает false
1289 Объявляет — float NewTime = 0.0f;
1290 Вызывает LexFromString(NewTime, *InText.ToString())
1293 Перебор — for (auto Col : AvailableColumns)
1295   Если (FMath::IsNearlyEqual(NewTime, Col->KeyTime, KINDA_SMALL_NUMBER))
1297     Записывает в OutErrorMessage значение LOCTEXT("KeyAlreadyExists", "Key times must be unique!")
1298     Возвращает false
1301 Возвращает true
```

<a id="sym-1023130"></a>

## FCurveTableEditor::HandleRetimeCommitted

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1304 · function

```
void FCurveTableEditor::HandleRetimeCommitted(const FText & InText,ETextCommit::Type CommitInfo,float OriginalKeyTime)
```

AST · строки 1304–1375

```
1308 Объявляет — int FoundIndex = -1;
1309 Цикл — for (int i = 0; i < AvailableColumns.Num(); i++)
1311   Если (FMath::IsNearlyEqual(OriginalKeyTime, AvailableColumns[i]->KeyTime, KINDA_SMALL_NUMBER))
1313     Записывает в FoundIndex значение i
1314     Выходит из ближайшего цикла или switch — break;
1317 Если (FoundIndex < 0)
1319   Завершает вызов без значения
1322 Объявляет — FCurveTableEditorColumnHeaderDataPtr CachedColumnData = AvailableColumns[FoundIndex];
1323 Если (CachedColumnData.IsValid())
1326   Вызывает AvailableColumns.RemoveAt(FoundIndex)
1327   Вызывает ColumnNamesHeaderRow->RemoveColumn(CachedColumnData->ColumnId)
1329   Объявляет — float NewTime = 0.0f;
1330   Вызывает LexFromString(NewTime, *InText.ToString())
1333   Объявляет — UCurveTable* Table = Cast<UCurveTable>(GetEditingObject());
1334   Вызывает check(Table != nullptr)
1336   Объявляет — FScopedTransaction Transaction(LOCTEXT("RetimeKeyColumn", "Retime Key Column"));
1337   Вызывает Table->Modify()
1339   Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : Table->GetRowMap())
1341     Объявляет — FRealCurve* Curve = CurveRow.Value;
1342     Объявляет — FKeyHandle KeyHandle = Curve->FindKey(OriginalKeyTime);
1343     Если (KeyHandle != FKeyHandle::Invalid())
1345       Вызывает Curve->SetKeyTime(KeyHandle, NewTime)
1349   Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
1350   Вызывает Table->PostEditChangeProperty(PropertyChangeStruct)
1355   Объявляет — int NewIndex = 0;
1356   Цикл с условием — while (NewIndex < AvailableColumns.Num() && NewTime > AvailableColumns[NewIndex]->KeyTime )
1358     Операция — NewIndex++
1361   Объявляет — const FText ColumnText = FText::AsNumber(NewTime);
1362   Записывает в CachedColumnData->ColumnId значение *ColumnText.ToString()
1363   Записывает в CachedColumnData->DisplayName значение ColumnText
1364   Записывает в CachedColumnData->KeyTime значение NewTime
1366   Вызывает AvailableColumns.Insert(CachedColumnData, NewIndex)
1371   Вызывает OnColumnsChanged.Broadcast()
1373   Вызывает ColumnNamesHeaderRow->InsertColumn( GenerateHeaderColumnForKey(CachedColumnData), NewIndex)
```

<a id="sym-1023131"></a>

## FCurveTableEditor::GenerateHeaderColumnForKey

Source/Editor/CurveTableEditor/Private/CurveTableEditor.cpp, строка 1377 · function

```
SHeaderRow::FColumn::FArguments FCurveTableEditor::GenerateHeaderColumnForKey(FCurveTableEditorColumnHeaderDataPtr ColumnData)
```

AST · строки 1377–1421

```
1379 Объявляет — TSharedRef<SInlineEditableTextBlock> KeyTimeWidget = SNew(SInlineEditableTextBlock) .Text(ColumnData->DisplayName) .Justification(ETextJustify::Center) .ColorAndOpacity(FSlateColor::UseForeground()) .OnTextCommitted(this, &FCurveTableEditor::HandleRetimeCommitted, ColumnData->KeyTime) .OnVerifyTextChanged(this, &FCurveTableEditor::VerifyValidRetime, ColumnData->KeyTime);
1387 Объявляет — FMenuBuilder MenuBuilder(true /*Auto close*/, ToolkitCommands);
1388 Вызывает MenuBuilder.BeginSection("Edit")
1389 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RetimeKeysColumn", "Retime Keys at  {0}"), FText::AsNumber(ColumnData->KeyTime)), FText::Format(LOCTEXT("RetimeKeysColumn_Tooltip", "Retimes this column and all keys at  {0}"), FText::AsNumber(ColumnData->KeyTime)), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(KeyTimeWidget, &SInlineEditableTextBlock::EnterEditingMode)) )
1395 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("DeleteKeysColumn", "Delete Keys at  {0}"), FText::AsNumber(ColumnData->KeyTime)), FText::Format(LOCTEXT("DeleteKeysColumn_Tooltip", "Deletes this column and all keys at  {0}"), FText::AsNumber(ColumnData->KeyTime)), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &FCurveTableEditor::OnDeleteKeyColumn, ColumnData->KeyTime)) )
1401 Вызывает MenuBuilder.EndSection()
1403 Возвращает SHeaderRow::Column(ColumnData->ColumnId) .DefaultLabel(ColumnData->DisplayName) .FixedWidth(ColumnData->DesiredColumnWidth + 40) .HAlignHeader(HAlign_Fill) .MenuContent() [ MenuBuilder.MakeWidget() ] .HeaderContent() [ SNew(SBox) .HeightOverride(22.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ KeyTimeWidget ] ]
```

<a id="sym-1023132"></a>

## FCurveTableEditor::RegisterTabSpawners

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 64 · prototype

```
void FCurveTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023082)

<a id="sym-1023133"></a>

## FCurveTableEditor::UnregisterTabSpawners

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 65 · prototype

```
void FCurveTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023083)

<a id="sym-1023134"></a>

## FCurveTableEditor::InitCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 74 · prototype

```
void FCurveTableEditor::InitCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023085)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	Table					The table to edit
```

<a id="sym-1023135"></a>

## FCurveTableEditor::~FCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 77 · prototype

```
FCurveTableEditor::~FCurveTableEditor()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023084)

Комментарий исходника

```
Destructor
```

<a id="sym-1023136"></a>

## FCurveTableEditor::GetToolkitFName

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 80 · prototype

```
FName FCurveTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023096)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1023137"></a>

## FCurveTableEditor::GetBaseToolkitName

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 81 · prototype

```
FText FCurveTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023097)

<a id="sym-1023138"></a>

## FCurveTableEditor::GetWorldCentricTabPrefix

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 82 · prototype

```
FString FCurveTableEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023098)

<a id="sym-1023139"></a>

## FCurveTableEditor::GetWorldCentricTabColorScale

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 83 · prototype

```
FLinearColor FCurveTableEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023099)

<a id="sym-1023140"></a>

## FCurveTableEditor::PreChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 86 · prototype

```
void FCurveTableEditor::PreChange(const UCurveTable * Changed,FCurveTableEditorUtils::ECurveTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023100)

Комментарий исходника

```
INotifyOnDataTableChanged
```

<a id="sym-1023141"></a>

## FCurveTableEditor::PostChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 87 · prototype

```
void FCurveTableEditor::PostChange(const UCurveTable * Changed,FCurveTableEditorUtils::ECurveTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023103)

<a id="sym-1023142"></a>

## FCurveTableEditor::PostUndo

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 88 · prototype

```
void FCurveTableEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023101)

<a id="sym-1023143"></a>

## FCurveTableEditor::PostRedo

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 89 · prototype

```
void FCurveTableEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023102)

<a id="sym-1023144"></a>

## FCurveTableEditor::GetCurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 92 · prototype

```
UCurveTable * FCurveTableEditor::GetCurveTable() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023104)

Комментарий исходника

```
Get the curve table being edited
```

<a id="sym-1023145"></a>

## FCurveTableEditor::IsReadOnly

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 95 · prototype

```
bool FCurveTableEditor::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023090)

Комментарий исходника

```
Determine if the table being viewed, can be edited or is read-only
```

<a id="sym-1023146"></a>

## FCurveTableEditor::GetCurveEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 98 · function

```
TSharedPtr<FCurveEditor> FCurveTableEditor::GetCurveEditor() const
```

AST · строки 98–98

```
98 Возвращает CurveEditor
```

<a id="sym-1023147"></a>

## FCurveTableEditor::HandlePostChange

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 100 · prototype

```
void FCurveTableEditor::HandlePostChange()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023105)

<a id="sym-1023148"></a>

## FCurveTableEditor::SpawnTab_CurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 103 · prototype

```
TSharedRef<SDockTab> FCurveTableEditor::SpawnTab_CurveTable(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023106)

Комментарий исходника

```
Spawns the tab with the curve table inside
```

<a id="sym-1023149"></a>

## FCurveTableEditor::GetViewMode

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 106 · function

```
ECurveTableViewMode FCurveTableEditor::GetViewMode() const
```

AST · строки 106–106

```
106 Возвращает ViewMode
```

<a id="sym-1023150"></a>

## FCurveTableEditor::HandleCurveRename

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 109 · prototype

```
void FCurveTableEditor::HandleCurveRename(FCurveEditorTreeItemID & TreeID,FName & OldCurveName,FName & NewCurveName)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023124)

Комментарий исходника

```
Rename a specific curve
```

<a id="sym-1023151"></a>

## FCurveTableEditor::OnOpenCurveMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 112 · prototype

```
TSharedPtr<SWidget> FCurveTableEditor::OnOpenCurveMenu()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023127)

Комментарий исходника

```
Pop open context Menu
```

<a id="sym-1023152"></a>

## FCurveTableEditor::OnDeleteCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 115 · prototype

```
void FCurveTableEditor::OnDeleteCurves()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023126)

Комментарий исходника

```
Callback for R-Click Menu Delete Curves
```

<a id="sym-1023153"></a>

## FCurveTableEditor::OnRenameCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 118 · prototype

```
void FCurveTableEditor::OnRenameCurve()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023125)

Комментарий исходника

```
Callback for R-Click Menu Rename Selected Curve
```

<a id="sym-1023154"></a>

## FCurveTableEditor::OnDeleteKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 121 · prototype

```
void FCurveTableEditor::OnDeleteKeyColumn(float KeyTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023128)

Комментарий исходника

```
Callback for R-Click Menu Delete Key Column
```

<a id="sym-1023155"></a>

## FCurveTableEditor::VerifyValidRetime

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 124 · prototype

```
bool FCurveTableEditor::VerifyValidRetime(const FText & InText,FText & OutErrorMessage,float OriginalTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023129)

Комментарий исходника

```
Ensure that whatever time we are reetiming to is not redundant
```

<a id="sym-1023156"></a>

## FCurveTableEditor::HandleRetimeCommitted

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 127 · prototype

```
void FCurveTableEditor::HandleRetimeCommitted(const FText & InText,ETextCommit::Type CommitInfo,float OriginalKeyTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023130)

Комментарий исходника

```
Process the retime from the header column text entry
```

<a id="sym-1023157"></a>

## FCurveTableEditor::InitCurveTableLayout

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 132 · prototype

```
TSharedRef<FTabManager::FLayout> FCurveTableEditor::InitCurveTableLayout()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023086)

Комментарий исходника

```
Handles setting up slate for the curve table editor
```

<a id="sym-1023158"></a>

## FCurveTableEditor::ExtendMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 135 · prototype

```
void FCurveTableEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023091)

Комментарий исходника

```
Add extra menu items
```

<a id="sym-1023159"></a>

## FCurveTableEditor::ExtendToolbar

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 138 · prototype

```
void FCurveTableEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023093)

Комментарий исходника

```
Add extra menu items
```

<a id="sym-1023160"></a>

## FCurveTableEditor::BindCommands

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 141 · prototype

```
void FCurveTableEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023087)

Комментарий исходника

```
Bind commands to delegates
```

<a id="sym-1023161"></a>

## FCurveTableEditor::RefreshCachedCurveTable

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 144 · prototype

```
void FCurveTableEditor::RefreshCachedCurveTable()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023111)

Комментарий исходника

```
Update the cached state of this curve table, and then reflect that new state in the UI
```

<a id="sym-1023162"></a>

## FCurveTableEditor::MakeToolbar

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 147 · prototype

```
TSharedRef<SWidget> FCurveTableEditor::MakeToolbar(TSharedRef<SCurveEditorPanel> & CurveEditorPanel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023119)

Комментарий исходника

```
Make the toolbar
```

<a id="sym-1023163"></a>

## FCurveTableEditor::OnCurveTreeViewScrolled

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 150 · prototype

```
void FCurveTableEditor::OnCurveTreeViewScrolled(double InScrollOffset)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023112)

Комментарий исходника

```
Called when the CurveEditorTree view is scrolled - used to keep the two list views in sync
```

<a id="sym-1023164"></a>

## FCurveTableEditor::OnTableViewScrolled

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 153 · prototype

```
void FCurveTableEditor::OnTableViewScrolled(double InScrollOffset)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023113)

Комментарий исходника

```
Called when the Table View is scrolled - used to keep the two list views in sync
```

<a id="sym-1023165"></a>

## FCurveTableEditor::OnTableViewSelectionChanged

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 156 · prototype

```
void FCurveTableEditor::OnTableViewSelectionChanged(FCurveEditorTreeItemID ItemID,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023110)

Комментарий исходника

```
Called when someone selected a row directly in the TableView - used to keep selection in sync between CurveTree  and TableView
```

<a id="sym-1023166"></a>

## FCurveTableEditor::OnPostReimport

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 159 · prototype

```
void FCurveTableEditor::OnPostReimport(UObject * InObject,bool)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023114)

Комментарий исходника

```
Called when an asset has finished being imported
```

<a id="sym-1023167"></a>

## FCurveTableEditor::GetTableViewControlsVisibility

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 162 · prototype

```
EVisibility FCurveTableEditor::GetTableViewControlsVisibility() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023115)

Комментарий исходника

```
Control control visibility based on view mode
```

<a id="sym-1023168"></a>

## FCurveTableEditor::GetCurveViewControlsVisibility

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 165 · prototype

```
EVisibility FCurveTableEditor::GetCurveViewControlsVisibility() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023116)

Комментарий исходника

```
Control control visibility based on view mode
```

<a id="sym-1023169"></a>

## FCurveTableEditor::OnAddCurveClicked

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 168 · prototype

```
FReply FCurveTableEditor::OnAddCurveClicked()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023120)

Комментарий исходника

```
Add New Curve Callback
```

<a id="sym-1023170"></a>

## FCurveTableEditor::OnAddNewKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 171 · prototype

```
void FCurveTableEditor::OnAddNewKeyColumn()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023121)

Комментарий исходника

```
Callback For SimpleCurves, add a new Key/Column
```

<a id="sym-1023171"></a>

## FCurveTableEditor::AddNewKeyColumn

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 174 · prototype

```
void FCurveTableEditor::AddNewKeyColumn(float NewKeyTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023122)

Комментарий исходника

```
Adds new key for all (Simple) curves in the table at given time
```

<a id="sym-1023172"></a>

## FCurveTableEditor::ToggleViewMode

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 177 · prototype

```
void FCurveTableEditor::ToggleViewMode()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023117)

Комментарий исходника

```
Toggle between curve & grid view
```

<a id="sym-1023173"></a>

## FCurveTableEditor::IsCurveViewChecked

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 180 · prototype

```
bool FCurveTableEditor::IsCurveViewChecked() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023118)

Комментарий исходника

```
Get whether the curve view checkbox should be toggled on
```

<a id="sym-1023174"></a>

## FCurveTableEditor::OnRequestCurveRename

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 183 · prototype

```
void FCurveTableEditor::OnRequestCurveRename(FCurveEditorTreeItemID TreeItemId)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023123)

Комментарий исходника

```
Invoke UI for Renaming a Curve
```

<a id="sym-1023175"></a>

## FCurveTableEditor::ShouldCreateDefaultStandaloneMenu

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 185 · function

```
bool FCurveTableEditor::ShouldCreateDefaultStandaloneMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-1023176"></a>

## FCurveTableEditor::ShouldCreateDefaultToolbar

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 186 · function

```
bool FCurveTableEditor::ShouldCreateDefaultToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–186

```
186 Возвращает true
```

<a id="sym-1023177"></a>

## FCurveTableEditor::GenerateHeaderColumnForKey

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 188 · prototype

```
SHeaderRow::FColumn::FArguments FCurveTableEditor::GenerateHeaderColumnForKey(FCurveTableEditorColumnHeaderDataPtr ColumnData)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023131)

<a id="sym-1023178"></a>

## FCurveTableEditor::RefreshTableRows

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 220 · prototype

```
void FCurveTableEditor::RefreshTableRows()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023108)

Комментарий исходника

```
Sync Filtered from the CurveEditorTree model to the TableView
```

<a id="sym-1023179"></a>

## FCurveTableEditor::RefreshTableRowsSelection

Source/Editor/CurveTableEditor/Private/CurveTableEditor.h, строка 223 · prototype

```
void FCurveTableEditor::RefreshTableRowsSelection()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023109)

Комментарий исходника

```
Sync selected rows from the CurveEditorTree model to the TableView
```

<a id="sym-1023180"></a>

## FCurveTableEditorCommands::RegisterCommands

Source/Editor/CurveTableEditor/Private/CurveTableEditorCommands.cpp, строка 10 · function

```
void FCurveTableEditorCommands::RegisterCommands()
```

AST · строки 10–16

```
12 Вызывает UI_COMMAND(CurveViewToggle, "Curve View", "Changes the view of the curve table from grid to curve view.", EUserInterfaceActionType::ToggleButton, FInputChord())
13 Вызывает UI_COMMAND(AppendKeyColumn, "Append Key Column", "Append a new column to the curve table.\nEvery Curve or Table Row will have a new key appended.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(DeleteSelectedCurves, "Delete Curves", "Deleted the selected curve rows.", EUserInterfaceActionType::None, FInputChord())
15 Вызывает UI_COMMAND(RenameSelectedCurve, "Rename Curve", "Rename the selected curve row.", EUserInterfaceActionType::None, FInputChord())
```

<a id="sym-1023181"></a>

## FCurveTableEditorCommands::FCurveTableEditorCommands

Source/Editor/CurveTableEditor/Private/CurveTableEditorCommands.h, строка 18 · function

```
FCurveTableEditorCommands::FCurveTableEditorCommands()
```

AST · строки 18–21

```
19 Инициализирует — : TCommands<FCurveTableEditorCommands>(TEXT("CurveTableEditor"), NSLOCTEXT("Contexts", "CurveTableEditor", "Curve Table Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-1023182"></a>

## FCurveTableEditorCommands::RegisterCommands

Source/Editor/CurveTableEditor/Private/CurveTableEditorCommands.h, строка 23 · prototype

```
void FCurveTableEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023180)

<a id="sym-1023183"></a>

## FCurveTableEditorHandle::GetCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 12 · function

```
FRealCurve * FCurveTableEditorHandle::GetCurve() const
```

AST · строки 12–19

```
14 Если (CurveTable != nullptr && RowName != NAME_None)
16   Возвращает CurveTable.Get()->FindCurve(RowName, TEXT("CurveTableEditorHandle::GetCurve"))
18 Возвращает nullptr
```

<a id="sym-1023184"></a>

## FCurveTableEditorHandle::GetRichCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 21 · function

```
FRichCurve * FCurveTableEditorHandle::GetRichCurve() const
```

AST · строки 21–28

```
23 Если (CurveTable != nullptr && RowName != NAME_None)
25   Возвращает CurveTable.Get()->FindRichCurve(RowName, TEXT("CurveTableEditorHandle::GetCurve"))
27 Возвращает nullptr
```

<a id="sym-1023185"></a>

## FCurveTableEditorHandle::HasRichCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 30 · function

```
bool FCurveTableEditorHandle::HasRichCurves() const
```

AST · строки 30–37

```
32 Если (CurveTable != nullptr)
34   Возвращает CurveTable.Get()->HasRichCurves()
36 Возвращает false
```

<a id="sym-1023186"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 39 · function

```
TArray<FRichCurveEditInfoConst> FCurveTableEditorHandle::GetCurves() const
```

AST · строки 39–50

```
41 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
43 Объявляет — const FRealCurve* Curve = GetCurve();
44 Если (Curve)
46   Вызывает Curves.Add(FRichCurveEditInfoConst(Curve, RowName))
49 Возвращает Curves
```

<a id="sym-1023187"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 52 · function

```
void FCurveTableEditorHandle::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 52–58

```
54 Если (const FRealCurve* Curve = GetCurve())
56   Вызывает Curves.Add(FRichCurveEditInfoConst(Curve, RowName))
```

<a id="sym-1023188"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 60 · function

```
TArray<FRichCurveEditInfo> FCurveTableEditorHandle::GetCurves()
```

AST · строки 60–71

```
62 Объявляет — TArray<FRichCurveEditInfo> Curves;
64 Объявляет — FRealCurve* Curve = GetCurve();
65 Если (Curve)
67   Вызывает Curves.Add(FRichCurveEditInfo(Curve, RowName))
70 Возвращает Curves
```

<a id="sym-1023189"></a>

## FCurveTableEditorHandle::GetOwners

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 73 · function

```
TArray<const UObject * > FCurveTableEditorHandle::GetOwners() const
```

AST · строки 73–82

```
75 Объявляет — TArray<const UObject*> Owners;
76 Если (CurveTable != nullptr)
78   Вызывает Owners.Add(CurveTable.Get())
81 Возвращает Owners
```

<a id="sym-1023190"></a>

## FCurveTableEditorHandle::ModifyOwner

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 84 · function

```
void FCurveTableEditorHandle::ModifyOwner()
```

AST · строки 84–91

```
86 Если (CurveTable != nullptr && RowName != NAME_None)
88   Вызывает CurveTable->Modify()
```

<a id="sym-1023191"></a>

## FCurveTableEditorHandle::MakeTransactional

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 93 · function

```
void FCurveTableEditorHandle::MakeTransactional()
```

AST · строки 93–99

```
95 Если (CurveTable != nullptr)
97   Вызывает CurveTable->SetFlags(CurveTable->GetFlags() | RF_Transactional)
```

<a id="sym-1023192"></a>

## FCurveTableEditorHandle::OnCurveChanged

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 101 · function

```
void FCurveTableEditorHandle::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 101–104

```
102 Пустое тело функции.
```

<a id="sym-1023193"></a>

## FCurveTableEditorHandle::IsValidCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.cpp, строка 106 · function

```
bool FCurveTableEditorHandle::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 106–109

```
108 Возвращает CurveInfo.CurveToEdit == GetCurve()
```

<a id="sym-1023194"></a>

## FCurveTableEditorHandle::FCurveTableEditorHandle

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 22 · function

```
FCurveTableEditorHandle::FCurveTableEditorHandle()
```

AST · строки 22–25

```
23 Инициализирует — : CurveTable(nullptr) , RowName(NAME_None)
25 Пустое тело функции.
```

<a id="sym-1023195"></a>

## FCurveTableEditorHandle::FCurveTableEditorHandle

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 27 · function

```
FCurveTableEditorHandle::FCurveTableEditorHandle(UCurveTable * InCurveTable,FName InRowName)
```

AST · строки 27–30

```
28 Инициализирует — : CurveTable(InCurveTable) , RowName(InRowName)
30 Пустое тело функции.
```

<a id="sym-1023196"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 40 · prototype

```
TArray<FRichCurveEditInfoConst> FCurveTableEditorHandle::GetCurves() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023186)

Комментарий исходника

```
~ Begin FCurveOwnerInterface Interface.
```

<a id="sym-1023197"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 41 · prototype

```
void FCurveTableEditorHandle::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023187)

<a id="sym-1023198"></a>

## FCurveTableEditorHandle::GetCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 42 · prototype

```
TArray<FRichCurveEditInfo> FCurveTableEditorHandle::GetCurves()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023188)

<a id="sym-1023199"></a>

## FCurveTableEditorHandle::ModifyOwner

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 43 · prototype

```
void FCurveTableEditorHandle::ModifyOwner()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023190)

<a id="sym-1023200"></a>

## FCurveTableEditorHandle::MakeTransactional

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 44 · prototype

```
void FCurveTableEditorHandle::MakeTransactional()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023191)

<a id="sym-1023201"></a>

## FCurveTableEditorHandle::OnCurveChanged

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 45 · prototype

```
void FCurveTableEditorHandle::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023192)

<a id="sym-1023202"></a>

## FCurveTableEditorHandle::IsValidCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 46 · prototype

```
bool FCurveTableEditorHandle::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023193)

<a id="sym-1023203"></a>

## FCurveTableEditorHandle::GetOwners

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 47 · prototype

```
TArray<const UObject * > FCurveTableEditorHandle::GetOwners() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023189)

<a id="sym-1023204"></a>

## FCurveTableEditorHandle::IsValid

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 53 · function

```
bool FCurveTableEditorHandle::IsValid() const
```

AST · строки 53–56

```
55 Возвращает (GetCurve() != nullptr)
```

<a id="sym-1023205"></a>

## FCurveTableEditorHandle::IsNull

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 59 · function

```
bool FCurveTableEditorHandle::IsNull() const
```

AST · строки 59–62

```
61 Возвращает CurveTable == nullptr && RowName == NAME_None
```

<a id="sym-1023206"></a>

## FCurveTableEditorHandle::GetCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 65 · prototype

```
FRealCurve * FCurveTableEditorHandle::GetCurve() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023183)

Комментарий исходника

```
Get the curve straight from the row handle
```

<a id="sym-1023207"></a>

## FCurveTableEditorHandle::GetRichCurve

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 66 · prototype

```
FRichCurve * FCurveTableEditorHandle::GetRichCurve() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023184)

<a id="sym-1023208"></a>

## FCurveTableEditorHandle::HasRichCurves

Source/Editor/CurveTableEditor/Private/CurveTableEditorHandle.h, строка 69 · prototype

```
bool FCurveTableEditorHandle::HasRichCurves() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023185)

Комментарий исходника

```
Returns true if the owning table uses RichCurves instead of Real Curves
```

<a id="sym-1023209"></a>

## IMPLEMENT_MODULE

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FCurveTableEditorModule,CurveTableEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1023210"></a>

## FCurveTableEditorModule::StartupModule

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 21 · function

```
void FCurveTableEditorModule::StartupModule()
```

AST · строки 21–24

```
23 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-1023211"></a>

## FCurveTableEditorModule::ShutdownModule

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 27 · function

```
void FCurveTableEditorModule::ShutdownModule()
```

Передаёт управление MenuExtensibilityManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает MenuExtensibilityManager.Reset()
```

<a id="sym-1023212"></a>

## FCurveTableEditorModule::CreateCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 33 · function

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

AST · строки 33–41

```
35 Если (Cast<UCompositeCurveTable>(Table) != nullptr)
37   Возвращает CreateCompositeCurveTableEditor(Mode, InitToolkitHost, Table)
40 Возвращает CreateStandardCurveTableEditor(Mode, InitToolkitHost, Table)
```

<a id="sym-1023213"></a>

## FCurveTableEditorModule::CreateStandardCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 43 · function

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateStandardCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

AST · строки 43–48

```
45 Объявляет — TSharedRef< FCurveTableEditor > NewCurveTableEditor(new FCurveTableEditor());
46 Вызывает NewCurveTableEditor->InitCurveTableEditor(Mode, InitToolkitHost, Table)
47 Возвращает NewCurveTableEditor
```

<a id="sym-1023214"></a>

## FCurveTableEditorModule::CreateCompositeCurveTableEditor

Source/Editor/CurveTableEditor/Private/CurveTableEditorModule.cpp, строка 50 · function

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateCompositeCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

AST · строки 50–55

```
52 Объявляет — TSharedRef< FCompositeCurveTableEditor > NewCurveTableEditor(new FCompositeCurveTableEditor());
53 Вызывает NewCurveTableEditor->InitCurveTableEditor(Mode, InitToolkitHost, Table)
54 Возвращает NewCurveTableEditor
```

<a id="sym-1023215"></a>

## FRealCurveModel::FRealCurveModel

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 22 · function

```
FRealCurveModel::FRealCurveModel(FCurveTableEditorHandle InRealCurveHandle,UObject * InOwner)
```

AST · строки 22–25

```
23 Инициализирует — : WeakOwner(InOwner) , RealCurveHandle(MoveTemp(InRealCurveHandle))
25 Пустое тело функции.
```

<a id="sym-1023216"></a>

## FRealCurveModel::GetCurve

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 27 · function

```
const void * FRealCurveModel::GetCurve() const
```

Возвращает результат ResolveCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает ResolveCurve()
```

<a id="sym-1023217"></a>

## FRealCurveModel::Modify

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 32 · function

```
void FRealCurveModel::Modify()
```

AST · строки 32–42

```
34 Если (UObject* Owner = WeakOwner.Get())
36   Если (IsValid())
38     Вызывает Owner->SetFlags(RF_Transactional)
39     Вызывает Owner->Modify()
```

<a id="sym-1023218"></a>

## FRealCurveModel::DrawCurve

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 44 · function

```
void FRealCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

AST · строки 44–81

```
46 Если (FRealCurve* RealCurve = ResolveCurve())
49   Объявляет — FKeyHandle LastKeyHandle = RealCurve->GetFirstKeyHandle();
50   Объявляет — double LastKeyTime = double(ScreenSpace.GetInputMin());
51   Объявляет — double LastKeyValue = double(RealCurve->GetKeyValue(LastKeyHandle));
52   Объявляет — double LastInterpMode = RealCurve->GetKeyInterpMode(LastKeyHandle);
54   Если (LastInterpMode == (double)RCIM_Constant)
56     Вызывает InterpolatingPoints.Add(MakeTuple( LastKeyTime, LastKeyValue))
59   Цикл — for (auto It = RealCurve->GetKeyHandleIterator(); It; ++It)
61     Объявляет — auto KeyPair = RealCurve->GetKeyTimeValuePair(*It);
64     Если (LastInterpMode == (double)RCIM_Constant)
66       Вызывает InterpolatingPoints.Add(MakeTuple( double(KeyPair.Key), LastKeyValue))
69     Вызывает InterpolatingPoints.Add(MakeTuple( double(KeyPair.Key), double(KeyPair.Value)))
71     Записывает в LastKeyHandle значение RealCurve->GetNextKey(LastKeyHandle)
72     Записывает в LastKeyValue значение KeyPair.Value
73     Записывает в LastInterpMode значение RealCurve->GetKeyInterpMode(LastKeyHandle)
76   Если (LastInterpMode == (double)RCIM_Constant)
78     Вызывает InterpolatingPoints.Add(MakeTuple( double(ScreenSpace.GetInputMax()), LastKeyValue))
```

<a id="sym-1023219"></a>

## FRealCurveModel::GetKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 83 · function

```
void FRealCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

AST · строки 83–96

```
85 Если (FRealCurve* RealCurve = ResolveCurve())
87   Цикл — for (auto It = RealCurve->GetKeyHandleIterator(); It; ++It)
89     Объявляет — auto KeyPair = RealCurve->GetKeyTimeValuePair(*It);
90     Если (KeyPair.Key >= MinTime && KeyPair.Key <= MaxTime && KeyPair.Value >= MinValue && KeyPair.Value <= MaxValue)
92       Вызывает OutKeyHandles.Add(*It)
```

<a id="sym-1023220"></a>

## FRealCurveModel::AddKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 98 · function

```
void FRealCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-1023221"></a>

## FRealCurveModel::RemoveKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 103 · function

```
void FRealCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKeys,double InCurrentTime)
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-1023222"></a>

## FRealCurveModel::GetKeyPositions

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 108 · function

```
void FRealCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

AST · строки 108–122

```
110 Если (FRealCurve* RealCurve = ResolveCurve())
112   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
114     Если (RealCurve->IsKeyHandleValid(InKeys[Index]))
116       Объявляет — auto KeyPair = RealCurve->GetKeyTimeValuePair(InKeys[Index]);
117       Записывает в OutKeyPositions[Index].InputValue значение KeyPair.Key
118       Записывает в OutKeyPositions[Index].OutputValue значение KeyPair.Value
```

<a id="sym-1023223"></a>

## FRealCurveModel::SetKeyPositions

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 124 · function

```
void FRealCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 124–146

```
126 Если (UObject* Owner = WeakOwner.Get())
128   Если (FRealCurve* RealCurve = ResolveCurve())
130     Вызывает Owner->Modify()
132     Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
134       Если (RealCurve->IsKeyHandleValid(InKeys[Index]))
137         Вызывает RealCurve->SetKeyValue(InKeys[Index], InKeyPositions[Index].OutputValue)
140     Объявляет — FPropertyChangedEvent PropertyChangeStruct(nullptr, EPropertyChangeType::ValueSet);
141     Вызывает Owner->PostEditChangeProperty(PropertyChangeStruct)
143     Вызывает CurveModifiedDelegate.Broadcast()
```

<a id="sym-1023224"></a>

## FRealCurveModel::GetKeyDrawInfo

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 148 · function

```
void FRealCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

AST · строки 148–177

```
150 Если (PointType == ECurvePointType::ArriveTangent || PointType == ECurvePointType::LeaveTangent)
152   Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("GenericCurveEditor.TangentHandle")
153   Записывает в OutDrawInfo.ScreenSize значение FVector2D(9, 9)
155 Иначе
155   Если (FRealCurve* RealCurve = ResolveCurve())
158     Записывает в OutDrawInfo.ScreenSize значение FVector2D(11, 11)
160     Объявляет — ERichCurveInterpMode KeyType = (IsValid() && RealCurve->IsKeyHandleValid(InKeyHandle)) ? RealCurve->GetKeyInterpMode(InKeyHandle) : RCIM_None;
161     Выбор ветви — switch (KeyType)
163       Ветка ERichCurveInterpMode::RCIM_Constant
164         Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("GenericCurveEditor.ConstantKey")
165         Выходит из ближайшего цикла или switch — break;
166       Ветка ERichCurveInterpMode::RCIM_Linear
167         Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("GenericCurveEditor.LinearKey")
168         Выходит из ближайшего цикла или switch — break;
169       Ветка ERichCurveInterpMode::RCIM_Cubic
170         Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("GenericCurveEditor.CubicKey")
171         Выходит из ближайшего цикла или switch — break;
172       Ветка default
173         Записывает в OutDrawInfo.Brush значение FAppStyle::Get().GetBrush("GenericCurveEditor.Key")
174         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1023225"></a>

## FRealCurveModel::GetKeyAttributes

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 179 · function

```
void FRealCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

AST · строки 179–192

```
181 Если (FRealCurve* RealCurve = ResolveCurve())
183   Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
185     Если (RealCurve->IsKeyHandleValid(InKeys[Index]))
187       Объявляет — FKeyAttributes& Attributes = OutAttributes[Index];
188       Вызывает Attributes.SetInterpMode( RealCurve->GetKeyInterpMode(InKeys[Index]) )
```

<a id="sym-1023226"></a>

## FRealCurveModel::GetTimeRange

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 194 · function

```
void FRealCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 194–203

```
196 Если (FRealCurve* RealCurve = ResolveCurve())
198   Объявляет — float MinT, MaxT;
199   Вызывает RealCurve->GetTimeRange(MinT, MaxT)
200   Записывает в MinTime значение MinT
201   Записывает в MaxTime значение MaxT
```

<a id="sym-1023227"></a>

## FRealCurveModel::GetValueRange

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 205 · function

```
void FRealCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 205–214

```
207 Если (FRealCurve* RealCurve = ResolveCurve())
209   Объявляет — float MinV, MaxV;
210   Вызывает RealCurve->GetValueRange(MinV, MaxV)
211   Записывает в MinValue значение MinV
212   Записывает в MaxValue значение MaxV
```

<a id="sym-1023228"></a>

## FRealCurveModel::GetNumKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 216 · function

```
int32 FRealCurveModel::GetNumKeys() const
```

AST · строки 216–223

```
218 Если (FRealCurve* RealCurve = ResolveCurve())
220   Возвращает RealCurve->GetNumKeys()
222 Возвращает 0
```

<a id="sym-1023229"></a>

## FRealCurveModel::GetNeighboringKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 225 · function

```
void FRealCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

AST · строки 225–232

```
227 Если (FRealCurve* RealCurve = ResolveCurve())
229   Записывает в OutPreviousKeyHandle значение RealCurve->GetPreviousKey(InKeyHandle)
230   Записывает в OutNextKeyHandle значение RealCurve->GetNextKey(InKeyHandle)
```

<a id="sym-1023230"></a>

## FRealCurveModel::Evaluate

Source/Editor/CurveTableEditor/Private/RealCurveModel.cpp, строка 234 · function

```
bool FRealCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

AST · строки 234–242

```
236 Если (FRealCurve* RealCurve = ResolveCurve())
238   Записывает в OutValue значение RealCurve->Eval(ProspectiveTime)
239   Возвращает true
241 Возвращает false
```

<a id="sym-1023231"></a>

## FRealCurveModel::FRealCurveModel

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 34 · prototype

```
FRealCurveModel::FRealCurveModel(FCurveTableEditorHandle InRealCurveHandle,UObject * InOwner)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023215)

<a id="sym-1023232"></a>

## FRealCurveModel::GetCurve

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 37 · prototype

```
const void * FRealCurveModel::GetCurve() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023216)

Комментарий исходника

```
FCurveModel interface
```

<a id="sym-1023233"></a>

## FRealCurveModel::Modify

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 39 · prototype

```
void FRealCurveModel::Modify()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023217)

<a id="sym-1023234"></a>

## FRealCurveModel::DrawCurve

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 41 · prototype

```
void FRealCurveModel::DrawCurve(const FCurveEditor & CurveEditor,const FCurveEditorScreenSpace & ScreenSpace,TArray<TTuple<double,double>> & InterpolatingPoints) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023218)

<a id="sym-1023235"></a>

## FRealCurveModel::GetKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 42 · prototype

```
void FRealCurveModel::GetKeys(double MinTime,double MaxTime,double MinValue,double MaxValue,TArray<FKeyHandle> & OutKeyHandles) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023219)

<a id="sym-1023236"></a>

## FRealCurveModel::AddKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 43 · prototype

```
void FRealCurveModel::AddKeys(TArrayView<const FKeyPosition> InKeyPositions,TArrayView<const FKeyAttributes> InAttributes,TArrayView<TOptional<FKeyHandle>> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023220)

<a id="sym-1023237"></a>

## FRealCurveModel::RemoveKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 44 · prototype

```
void FRealCurveModel::RemoveKeys(TArrayView<const FKeyHandle> InKey,double InCurrentTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023221)

<a id="sym-1023238"></a>

## FRealCurveModel::GetKeyPositions

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 46 · prototype

```
void FRealCurveModel::GetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyPosition> OutKeyPositions) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023222)

<a id="sym-1023239"></a>

## FRealCurveModel::SetKeyPositions

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 47 · prototype

```
void FRealCurveModel::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023223)

<a id="sym-1023240"></a>

## FRealCurveModel::GetKeyDrawInfo

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 48 · prototype

```
void FRealCurveModel::GetKeyDrawInfo(ECurvePointType PointType,const FKeyHandle InKeyHandle,FKeyDrawInfo & OutDrawInfo) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023224)

<a id="sym-1023241"></a>

## FRealCurveModel::GetKeyAttributes

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 50 · prototype

```
void FRealCurveModel::GetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<FKeyAttributes> OutAttributes) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023225)

<a id="sym-1023242"></a>

## FRealCurveModel::GetTimeRange

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 52 · prototype

```
void FRealCurveModel::GetTimeRange(double & MinTime,double & MaxTime) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023226)

<a id="sym-1023243"></a>

## FRealCurveModel::GetValueRange

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 53 · prototype

```
void FRealCurveModel::GetValueRange(double & MinValue,double & MaxValue) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023227)

<a id="sym-1023244"></a>

## FRealCurveModel::GetNumKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 55 · prototype

```
int32 FRealCurveModel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023228)

<a id="sym-1023245"></a>

## FRealCurveModel::GetNeighboringKeys

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 56 · prototype

```
void FRealCurveModel::GetNeighboringKeys(const FKeyHandle InKeyHandle,TOptional<FKeyHandle> & OutPreviousKeyHandle,TOptional<FKeyHandle> & OutNextKeyHandle) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023229)

<a id="sym-1023246"></a>

## FRealCurveModel::Evaluate

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 58 · prototype

```
bool FRealCurveModel::Evaluate(double ProspectiveTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023230)

<a id="sym-1023247"></a>

## FRealCurveModel::IsValid

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 60 · function

```
bool FRealCurveModel::IsValid() const
```

Возвращает результат RealCurveHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает RealCurveHandle.IsValid()
```

<a id="sym-1023248"></a>

## FRealCurveModel::ResolveCurve

Source/Editor/CurveTableEditor/Private/RealCurveModel.h, строка 67 · function

```
FRealCurve * FRealCurveModel::ResolveCurve(bool bEnsure=true) const
```

AST · строки 67–72

```
69 Объявляет — FRealCurve* Result = RealCurveHandle.GetCurve();
70 Вызывает ensure(!bEnsure || Result)
71 Возвращает Result
```

<a id="sym-1023249"></a>

## FRichCurveEditorModelByHandle::FRichCurveEditorModelByHandle

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.cpp, строка 14 · function

```
FRichCurveEditorModelByHandle::FRichCurveEditorModelByHandle(FCurveTableEditorHandle InCurveHandle,UObject * InOwner)
```

AST · строки 14–19

```
15 Инициализирует — : FRichCurveEditorModel(InOwner) , CurveHandle(InCurveHandle)
18 Вызывает ensureMsgf(CurveHandle.IsValid(), TEXT("An unset curve handle leaves this model permanently invalid."))
```

<a id="sym-1023250"></a>

## FRichCurveEditorModelByHandle::IsValid

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.cpp, строка 21 · function

```
bool FRichCurveEditorModelByHandle::IsValid() const
```

Возвращает результат CurveHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает CurveHandle.IsValid()
```

<a id="sym-1023251"></a>

## FRichCurveEditorModelByHandle::GetRichCurve

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.cpp, строка 26 · function

```
FRichCurve & FRichCurveEditorModelByHandle::GetRichCurve()
```

Границы Ctags · строки 26–30

```
28 Объявляет — FRichCurve* Curve = CurveHandle.GetRichCurve();
29 Возвращает ensure(Curve) ? *Curve : UE::CurveTableEditor::AttributeModelDetail::FallbackCurve
```

<a id="sym-1023252"></a>

## FRichCurveEditorModelByHandle::GetReadOnlyRichCurve

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.cpp, строка 32 · function

```
const FRichCurve & FRichCurveEditorModelByHandle::GetReadOnlyRichCurve() const
```

Границы Ctags · строки 32–36

```
34 Объявляет — FRichCurve* Curve = CurveHandle.GetRichCurve();
35 Возвращает ensure(Curve) ? *Curve : UE::CurveTableEditor::AttributeModelDetail::FallbackCurve
```

<a id="sym-1023253"></a>

## FRichCurveEditorModelByHandle::FRichCurveEditorModelByHandle

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.h, строка 23 · prototype

```
FRichCurveEditorModelByHandle::FRichCurveEditorModelByHandle(FCurveTableEditorHandle InCurveHandle,UObject * InOwner)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023249)

<a id="sym-1023254"></a>

## FRichCurveEditorModelByHandle::IsValid

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.h, строка 26 · prototype

```
bool FRichCurveEditorModelByHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023250)

Комментарий исходника

```
~ Begin FRichCurveEditorModel Interface
```

<a id="sym-1023255"></a>

## FRichCurveEditorModelByHandle::GetRichCurve

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.h, строка 27 · prototype

```
FRichCurve & FRichCurveEditorModelByHandle::GetRichCurve()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023251)

<a id="sym-1023256"></a>

## FRichCurveEditorModelByHandle::GetReadOnlyRichCurve

Source/Editor/CurveTableEditor/Private/RichCurveEditorModelByHandle.h, строка 28 · prototype

```
const FRichCurve & FRichCurveEditorModelByHandle::GetReadOnlyRichCurve() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023252)

<a id="sym-1023257"></a>

## FCurveTableEditorModule::StartupModule

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 23 · prototype

```
void FCurveTableEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023210)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1023258"></a>

## FCurveTableEditorModule::ShutdownModule

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 24 · prototype

```
void FCurveTableEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023211)

<a id="sym-1023259"></a>

## FCurveTableEditorModule::CreateCurveTableEditor

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 35 · prototype

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023212)

Комментарий исходника

```
Creates an instance of table editor object.  Only virtual so that it can be called across the DLL boundary.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	Table					The table to start editing

@return	Interface to the new table editor
```

<a id="sym-1023260"></a>

## FCurveTableEditorModule::GetMenuExtensibilityManager

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 38 · function

```
TSharedPtr<FExtensibilityManager> FCurveTableEditorModule::GetMenuExtensibilityManager()
```

AST · строки 38–38

```
38 Возвращает MenuExtensibilityManager
```

<a id="sym-1023261"></a>

## FCurveTableEditorModule::CreateStandardCurveTableEditor

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 46 · prototype

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateStandardCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023213)

Комментарий исходника

```
Helper function to create the curve table editor for standard curve tables
```

<a id="sym-1023262"></a>

## FCurveTableEditorModule::CreateCompositeCurveTableEditor

Source/Editor/CurveTableEditor/Public/CurveTableEditorModule.h, строка 49 · prototype

```
TSharedRef<ICurveTableEditor> FCurveTableEditorModule::CreateCompositeCurveTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UCurveTable * Table)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023214)

Комментарий исходника

```
Helper function to create the curve table editor for composite curve tables
```

<a id="sym-1023263"></a>

## FDataHierarchyEditorCommands::FDataHierarchyEditorCommands

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorCommands.h, строка 13 · function

```
FDataHierarchyEditorCommands::FDataHierarchyEditorCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FDataHierarchyEditorCommands>( TEXT("DataHierarchyEditorCommands"), NSLOCTEXT("DataHierarchyEditorCommands", "Data Hierarchy Editor Commands", "Data Hierarchy Editor Commands"), NAME_None, "DataHierarchyEditorStyle" )
15 Пустое тело функции.
```

<a id="sym-1023264"></a>

## FDataHierarchyEditorCommands::~FDataHierarchyEditorCommands

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorCommands.h, строка 18 · prototype

```
FDataHierarchyEditorCommands::~FDataHierarchyEditorCommands()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023265"></a>

## FDataHierarchyEditorCommands::RegisterCommands

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorCommands.h, строка 20 · prototype

```
void FDataHierarchyEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023391)

<a id="sym-1023266"></a>

## UE::DataHierarchyEditor::GetUniqueName

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorMisc.h, строка 13 · prototype

```
FName UE::DataHierarchyEditor::GetUniqueName(FName CandidateName,const TSet<FName> & ExistingNames)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023392)

<a id="sym-1023267"></a>

## FDataHierarchyEditorModule::StartupModule

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorModule.h, строка 13 · prototype

```
void FDataHierarchyEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1023268"></a>

## FDataHierarchyEditorModule::ShutdownModule

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorModule.h, строка 14 · prototype

```
void FDataHierarchyEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023394)

<a id="sym-1023269"></a>

## FDataHierarchyEditorStyle::Register

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 13 · prototype

```
UE_API void FDataHierarchyEditorStyle::Register()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023395)

<a id="sym-1023270"></a>

## FDataHierarchyEditorStyle::Unregister

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 14 · prototype

```
UE_API void FDataHierarchyEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023396)

<a id="sym-1023271"></a>

## FDataHierarchyEditorStyle::Shutdown

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 15 · prototype

```
UE_API void FDataHierarchyEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023397)

<a id="sym-1023272"></a>

## FDataHierarchyEditorStyle::ReloadTextures

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 18 · prototype

```
UE_API void FDataHierarchyEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023400)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1023273"></a>

## FDataHierarchyEditorStyle::Get

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 21 · prototype

```
UE_API const FDataHierarchyEditorStyle & FDataHierarchyEditorStyle::Get()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023401)

Комментарий исходника

```
@return The Slate style set for Hierarchy Editor widgets
```

<a id="sym-1023274"></a>

## FDataHierarchyEditorStyle::ReinitializeStyle

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 23 · prototype

```
UE_API void FDataHierarchyEditorStyle::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023402)

<a id="sym-1023275"></a>

## FDataHierarchyEditorStyle::FDataHierarchyEditorStyle

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 26 · prototype

```
UE_API FDataHierarchyEditorStyle::FDataHierarchyEditorStyle()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023399)

<a id="sym-1023276"></a>

## FDataHierarchyEditorStyle::InitDataHierarchyEditor

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyEditorStyle.h, строка 28 · prototype

```
UE_API void FDataHierarchyEditorStyle::InitDataHierarchyEditor()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023398)

<a id="sym-1023277"></a>

## FDataHierarchyElementCustomVersion::FDataHierarchyElementCustomVersion

Source/Editor/DataHierarchyEditor/Internal/DataHierarchyElementCustomVersion.h, строка 28 · function

```
FDataHierarchyElementCustomVersion::FDataHierarchyElementCustomVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1023278"></a>

## SHierarchySection::DECLARE_DELEGATE_OneParam

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 30 · function

```
SHierarchySection::DECLARE_DELEGATE_OneParam(FOnSectionActivated,TSharedPtr<FHierarchySectionViewModel> SectionViewModel)
```

Границы Ctags · строки 30–33

```
33 Пустое тело функции.
```

<a id="sym-1023279"></a>

## SHierarchySection::Construct

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 39 · prototype

```
void SHierarchySection::Construct(const FArguments & InArgs,TSharedPtr<struct FHierarchySectionViewModel> InSection)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023565)

<a id="sym-1023280"></a>

## SHierarchySection::~SHierarchySection

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 40 · prototype

```
UE_API SHierarchySection::~SHierarchySection()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023566)

<a id="sym-1023281"></a>

## SHierarchySection::TryEnterEditingMode

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 42 · prototype

```
UE_API void SHierarchySection::TryEnterEditingMode() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023567)

<a id="sym-1023282"></a>

## SHierarchySection::GetSectionViewModel

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 44 · prototype

```
UE_API TSharedPtr<struct FHierarchySectionViewModel> SHierarchySection::GetSectionViewModel()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023568)

<a id="sym-1023283"></a>

## SHierarchySection::OnPaint

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 46 · prototype

```
UE_API int32 SHierarchySection::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023569)

<a id="sym-1023284"></a>

## SHierarchySection::PaintDropIndicator

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 47 · prototype

```
UE_API int32 SHierarchySection::PaintDropIndicator(const FPaintArgs & Args,const FGeometry & Geometry,FSlateRect SlateRect,FSlateWindowElementList & OutDrawElements,int32 INT32,const FWidgetStyle & WidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023570)

<a id="sym-1023285"></a>

## SHierarchySection::OnPaintDropIndicator

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 48 · prototype

```
UE_API int32 SHierarchySection::OnPaintDropIndicator(EItemDropZone ItemDropZone,const FPaintArgs & Args,const FGeometry & Geometry,FSlateRect SlateRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & WidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023571)

<a id="sym-1023286"></a>

## SHierarchySection::OnMouseButtonDown

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 50 · prototype

```
UE_API FReply SHierarchySection::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023574)

<a id="sym-1023287"></a>

## SHierarchySection::OnMouseButtonUp

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 51 · prototype

```
UE_API FReply SHierarchySection::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023575)

<a id="sym-1023288"></a>

## SHierarchySection::OnDrop

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 53 · prototype

```
UE_API FReply SHierarchySection::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023576)

<a id="sym-1023289"></a>

## SHierarchySection::OnCanAcceptDrop

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 55 · prototype

```
UE_API bool SHierarchySection::OnCanAcceptDrop(TSharedPtr<FDragDropOperation> DragDropOperation,EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023572)

<a id="sym-1023290"></a>

## SHierarchySection::OnDroppedOn

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 56 · prototype

```
UE_API FReply SHierarchySection::OnDroppedOn(const FGeometry &,const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023573)

<a id="sym-1023291"></a>

## SHierarchySection::OnDragEnter

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 58 · prototype

```
UE_API void SHierarchySection::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023577)

<a id="sym-1023292"></a>

## SHierarchySection::OnDragDetected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 59 · prototype

```
UE_API FReply SHierarchySection::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023578)

<a id="sym-1023293"></a>

## SHierarchySection::OnDragLeave

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 60 · prototype

```
UE_API void SHierarchySection::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023579)

<a id="sym-1023294"></a>

## SHierarchySection::OnDragOver

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 61 · prototype

```
UE_API FReply SHierarchySection::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023580)

<a id="sym-1023295"></a>

## SHierarchySection::OnKeyDown

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 63 · prototype

```
UE_API FReply SHierarchySection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023582)

<a id="sym-1023296"></a>

## SHierarchySection::OnMouseLeave

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 65 · prototype

```
UE_API void SHierarchySection::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023583)

<a id="sym-1023297"></a>

## SHierarchySection::TryGetSectionData

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 67 · prototype

```
UE_API UHierarchySection * SHierarchySection::TryGetSectionData() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023584)

<a id="sym-1023298"></a>

## SHierarchySection::GetImageBrush

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 69 · prototype

```
const FSlateBrush * SHierarchySection::GetImageBrush() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023585)

<a id="sym-1023299"></a>

## SHierarchySection::GetImageVisibility

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 70 · prototype

```
EVisibility SHierarchySection::GetImageVisibility() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023586)

<a id="sym-1023300"></a>

## SHierarchySection::GetText

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 72 · prototype

```
UE_API FText SHierarchySection::GetText() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023587)

<a id="sym-1023301"></a>

## SHierarchySection::GetTooltipText

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 73 · prototype

```
UE_API FText SHierarchySection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023588)

<a id="sym-1023302"></a>

## SHierarchySection::OnRenameSection

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 74 · prototype

```
UE_API void SHierarchySection::OnRenameSection(const FText & Text,ETextCommit::Type CommitType) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023589)

<a id="sym-1023303"></a>

## SHierarchySection::OnVerifySectionRename

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 75 · prototype

```
UE_API bool SHierarchySection::OnVerifySectionRename(const FText & NewName,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023590)

<a id="sym-1023304"></a>

## SHierarchySection::IsSectionSelected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 77 · prototype

```
UE_API bool SHierarchySection::IsSectionSelected() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023591)

<a id="sym-1023305"></a>

## SHierarchySection::IsSectionReadOnly

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 78 · prototype

```
UE_API bool SHierarchySection::IsSectionReadOnly() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023592)

<a id="sym-1023306"></a>

## SHierarchySection::GetSectionCheckState

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 79 · prototype

```
UE_API ECheckBoxState SHierarchySection::GetSectionCheckState() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023593)

<a id="sym-1023307"></a>

## SHierarchySection::OnSectionCheckChanged

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 80 · prototype

```
UE_API void SHierarchySection::OnSectionCheckChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023594)

<a id="sym-1023308"></a>

## SHierarchySection::ActivateSectionIfDragging

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 81 · prototype

```
UE_API EActiveTimerReturnType SHierarchySection::ActivateSectionIfDragging(double CurrentTime,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023595)

<a id="sym-1023309"></a>

## SHierarchySection::GetDropIndicatorBrush

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 83 · prototype

```
UE_API const FSlateBrush * SHierarchySection::GetDropIndicatorBrush(EItemDropZone ItemDropZone) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023596)

<a id="sym-1023310"></a>

## SHierarchySection::ZoneFromPointerPosition

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 86 · prototype

```
UE_API EItemDropZone SHierarchySection::ZoneFromPointerPosition(UE::Slate::FDeprecateVector2DParameter LocalPointerPos,UE::Slate::FDeprecateVector2DParameter LocalSize)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023597)

Комментарий исходника

```
@return the zone (above, onto, below) based on where the user is hovering over within the row
```

<a id="sym-1023311"></a>

## SDataHierarchyEditor::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 105 · prototype

```
SDataHierarchyEditor::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateRowContentWidget,TSharedRef<FHierarchyElementViewModel> HierarchyElement)
```

Явное объявление · строки 105–105

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateRowContentWidget,TSharedRef<FHierarchyElementViewModel> HierarchyElement). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1023312"></a>

## SDataHierarchyEditor::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 106 · prototype

```
SDataHierarchyEditor::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateCustomDetailsPanelNameWidget,TSharedPtr<FHierarchyElementViewModel> HierarchyElement)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateCustomDetailsPanelNameWidget,TSharedPtr<FHierarchyElementViewModel> HierarchyElement). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1023313"></a>

## SDataHierarchyEditor::SLATE_BEGIN_ARGS

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 108 · function

```
SDataHierarchyEditor::SLATE_BEGIN_ARGS(SDataHierarchyEditor)
```

AST · строки 108–110

```
109 Инициализирует — : _bReadOnly(true)
110 Пустое тело функции.
```

<a id="sym-1023314"></a>

## SDataHierarchyEditor::Construct

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 117 · prototype

```
UE_API void SDataHierarchyEditor::Construct(const FArguments & InArgs,TObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023598)

<a id="sym-1023315"></a>

## SDataHierarchyEditor::~SDataHierarchyEditor

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 118 · prototype

```
UE_API SDataHierarchyEditor::~SDataHierarchyEditor()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023601)

<a id="sym-1023316"></a>

## SDataHierarchyEditor::RefreshSourceItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 120 · prototype

```
UE_API void SDataHierarchyEditor::RefreshSourceItems()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023602)

<a id="sym-1023317"></a>

## SDataHierarchyEditor::RefreshAllViews

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 121 · prototype

```
UE_API void SDataHierarchyEditor::RefreshAllViews(bool bFullRefresh=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023603)

<a id="sym-1023318"></a>

## SDataHierarchyEditor::RequestRefreshAllViewsNextFrame

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 122 · prototype

```
UE_API void SDataHierarchyEditor::RequestRefreshAllViewsNextFrame(bool bFullRefresh=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023604)

<a id="sym-1023319"></a>

## SDataHierarchyEditor::RefreshSourceView

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 123 · prototype

```
UE_API void SDataHierarchyEditor::RefreshSourceView(bool bFullRefresh=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023616)

<a id="sym-1023320"></a>

## SDataHierarchyEditor::RequestRefreshSourceViewNextFrame

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 124 · prototype

```
UE_API void SDataHierarchyEditor::RequestRefreshSourceViewNextFrame(bool bFullRefresh=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023617)

<a id="sym-1023321"></a>

## SDataHierarchyEditor::RefreshHierarchyView

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 125 · prototype

```
UE_API void SDataHierarchyEditor::RefreshHierarchyView(bool bFullRefresh=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023619)

<a id="sym-1023322"></a>

## SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 126 · prototype

```
UE_API void SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame(bool bFullRefresh=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023620)

<a id="sym-1023323"></a>

## SDataHierarchyEditor::RefreshSectionsView

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 127 · prototype

```
UE_API void SDataHierarchyEditor::RefreshSectionsView()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023622)

<a id="sym-1023324"></a>

## SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 128 · prototype

```
UE_API void SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023630)

<a id="sym-1023325"></a>

## SDataHierarchyEditor::NavigateToHierarchyElement

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 130 · prototype

```
UE_API void SDataHierarchyEditor::NavigateToHierarchyElement(FHierarchyElementIdentity Identity) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023632)

<a id="sym-1023326"></a>

## SDataHierarchyEditor::NavigateToHierarchyElement

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 131 · prototype

```
UE_API void SDataHierarchyEditor::NavigateToHierarchyElement(TSharedPtr<FHierarchyElementViewModel> Item) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023633)

<a id="sym-1023327"></a>

## SDataHierarchyEditor::IsItemSelected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 132 · prototype

```
UE_API bool SDataHierarchyEditor::IsItemSelected(TSharedPtr<FHierarchyElementViewModel> Item) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023634)

<a id="sym-1023328"></a>

## SDataHierarchyEditor::SupportsKeyboardFocus

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 136 · function

```
bool SDataHierarchyEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-1023329"></a>

## SDataHierarchyEditor::GenerateSourceItemRow

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 138 · prototype

```
UE_API TSharedRef<ITableRow> SDataHierarchyEditor::GenerateSourceItemRow(TSharedPtr<FHierarchyElementViewModel> HierarchyItem,const TSharedRef<STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023635)

<a id="sym-1023330"></a>

## SDataHierarchyEditor::GenerateHierarchyItemRow

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 139 · prototype

```
UE_API TSharedRef<ITableRow> SDataHierarchyEditor::GenerateHierarchyItemRow(TSharedPtr<FHierarchyElementViewModel> HierarchyItem,const TSharedRef<STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023638)

<a id="sym-1023331"></a>

## SDataHierarchyEditor::FilterForSourceSection

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 141 · prototype

```
UE_API bool SDataHierarchyEditor::FilterForSourceSection(TSharedPtr<const FHierarchyElementViewModel> ItemViewModel) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023642)

<a id="sym-1023332"></a>

## SDataHierarchyEditor::Reinitialize

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 143 · prototype

```
UE_API void SDataHierarchyEditor::Reinitialize()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023643)

<a id="sym-1023333"></a>

## SDataHierarchyEditor::BindToHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 145 · prototype

```
UE_API void SDataHierarchyEditor::BindToHierarchyRootViewModel()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023644)

<a id="sym-1023334"></a>

## SDataHierarchyEditor::UnbindFromHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 146 · prototype

```
UE_API void SDataHierarchyEditor::UnbindFromHierarchyRootViewModel() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023645)

<a id="sym-1023335"></a>

## SDataHierarchyEditor::GetSourceItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 149 · prototype

```
UE_API const TArray<TSharedPtr<FHierarchyElementViewModel>> & SDataHierarchyEditor::GetSourceItems() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023646)

Комментарий исходника

```
Source items reflect the base, unedited status of items to edit into a hierarchy
```

<a id="sym-1023336"></a>

## SDataHierarchyEditor::IsDetailsPanelEditingAllowed

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 151 · prototype

```
UE_API bool SDataHierarchyEditor::IsDetailsPanelEditingAllowed() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023647)

<a id="sym-1023337"></a>

## SDataHierarchyEditor::ClearSourceItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 153 · prototype

```
UE_API void SDataHierarchyEditor::ClearSourceItems() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023650)

<a id="sym-1023338"></a>

## SDataHierarchyEditor::RequestRenameSelectedItem

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 155 · prototype

```
UE_API void SDataHierarchyEditor::RequestRenameSelectedItem()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023648)

<a id="sym-1023339"></a>

## SDataHierarchyEditor::CanRequestRenameSelectedItem

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 156 · prototype

```
UE_API bool SDataHierarchyEditor::CanRequestRenameSelectedItem() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023649)

<a id="sym-1023340"></a>

## SDataHierarchyEditor::DeleteItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 158 · prototype

```
UE_API void SDataHierarchyEditor::DeleteItems(TArray<TSharedPtr<FHierarchyElementViewModel>> ItemsToDelete) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023651)

<a id="sym-1023341"></a>

## SDataHierarchyEditor::DeleteSelectedHierarchyItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 159 · prototype

```
UE_API void SDataHierarchyEditor::DeleteSelectedHierarchyItems() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023652)

<a id="sym-1023342"></a>

## SDataHierarchyEditor::CanDeleteSelectedElements

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 160 · prototype

```
UE_API bool SDataHierarchyEditor::CanDeleteSelectedElements() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023653)

<a id="sym-1023343"></a>

## SDataHierarchyEditor::NavigateToMatchingHierarchyElementFromSelectedSourceElement

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 162 · prototype

```
UE_API void SDataHierarchyEditor::NavigateToMatchingHierarchyElementFromSelectedSourceElement() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023654)

<a id="sym-1023344"></a>

## SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 163 · prototype

```
UE_API bool SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023655)

<a id="sym-1023345"></a>

## SDataHierarchyEditor::OnHierarchySectionActivated

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 165 · prototype

```
UE_API void SDataHierarchyEditor::OnHierarchySectionActivated(TSharedPtr<FHierarchySectionViewModel> Section)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023656)

<a id="sym-1023346"></a>

## SDataHierarchyEditor::OnSourceSectionActivated

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 166 · prototype

```
UE_API void SDataHierarchyEditor::OnSourceSectionActivated(TSharedPtr<FHierarchySectionViewModel> Section)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023657)

<a id="sym-1023347"></a>

## SDataHierarchyEditor::OnHierarchySectionAdded

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 167 · prototype

```
UE_API void SDataHierarchyEditor::OnHierarchySectionAdded(TSharedPtr<FHierarchySectionViewModel> AddedSection)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023658)

<a id="sym-1023348"></a>

## SDataHierarchyEditor::OnHierarchySectionDeleted

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 168 · prototype

```
UE_API void SDataHierarchyEditor::OnHierarchySectionDeleted(TSharedPtr<FHierarchySectionViewModel> DeletedSection)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023659)

<a id="sym-1023349"></a>

## SDataHierarchyEditor::SetActiveSourceSection

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 170 · prototype

```
UE_API void SDataHierarchyEditor::SetActiveSourceSection(TSharedPtr<struct FHierarchySectionViewModel>)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023665)

<a id="sym-1023350"></a>

## SDataHierarchyEditor::GetActiveSourceSection

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 171 · prototype

```
UE_API TSharedPtr<FHierarchySectionViewModel> SDataHierarchyEditor::GetActiveSourceSection() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023666)

<a id="sym-1023351"></a>

## SDataHierarchyEditor::GetActiveSourceSectionData

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 172 · prototype

```
UE_API UHierarchySection * SDataHierarchyEditor::GetActiveSourceSectionData() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023667)

<a id="sym-1023352"></a>

## SDataHierarchyEditor::OnGetCustomAddContent

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 174 · prototype

```
TSharedRef<SWidget> SDataHierarchyEditor::OnGetCustomAddContent()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023660)

<a id="sym-1023353"></a>

## SDataHierarchyEditor::OnSelectionChanged

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 176 · prototype

```
void SDataHierarchyEditor::OnSelectionChanged(TSharedPtr<FHierarchyElementViewModel> SelectedHierarchyElement,ESelectInfo::Type Type) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023668)

<a id="sym-1023354"></a>

## SDataHierarchyEditor::RunSourceSearch

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 178 · prototype

```
UE_API void SDataHierarchyEditor::RunSourceSearch()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023669)

<a id="sym-1023355"></a>

## SDataHierarchyEditor::OnSourceSearchTextChanged

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 179 · prototype

```
UE_API void SDataHierarchyEditor::OnSourceSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023670)

<a id="sym-1023356"></a>

## SDataHierarchyEditor::OnSourceSearchTextCommitted

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 180 · prototype

```
UE_API void SDataHierarchyEditor::OnSourceSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023671)

<a id="sym-1023357"></a>

## SDataHierarchyEditor::OnSearchButtonClicked

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 181 · prototype

```
UE_API void SDataHierarchyEditor::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023672)

<a id="sym-1023358"></a>

## SDataHierarchyEditor::OnKeyDown

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 183 · prototype

```
UE_API FReply SDataHierarchyEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023605)

<a id="sym-1023359"></a>

## SDataHierarchyEditor::OnMouseButtonDown

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 184 · prototype

```
UE_API FReply SDataHierarchyEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023606)

<a id="sym-1023360"></a>

## SDataHierarchyEditor::OnMouseButtonUp

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 185 · prototype

```
UE_API FReply SDataHierarchyEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023607)

<a id="sym-1023361"></a>

## SDataHierarchyEditor::OnHierarchyRowDragDetected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 187 · prototype

```
UE_API FReply SDataHierarchyEditor::OnHierarchyRowDragDetected(TSharedRef<FHierarchyElementViewModel> DraggedRow,const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023609)

<a id="sym-1023362"></a>

## SDataHierarchyEditor::OnSourceRowDragDetected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 188 · prototype

```
UE_API FReply SDataHierarchyEditor::OnSourceRowDragDetected(TSharedRef<FHierarchyElementViewModel> DraggedRow,const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023610)

<a id="sym-1023363"></a>

## SDataHierarchyEditor::HandleMultiDragDetected

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 189 · prototype

```
UE_API FReply SDataHierarchyEditor::HandleMultiDragDetected(const TArray<TSharedPtr<FHierarchyElementViewModel>> & ItemsToDrag,bool bIsSource)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023611)

<a id="sym-1023364"></a>

## SDataHierarchyEditor::OnAddCategoryClicked

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 191 · prototype

```
UE_API FReply SDataHierarchyEditor::OnAddCategoryClicked() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023612)

<a id="sym-1023365"></a>

## SDataHierarchyEditor::OnAddSectionClicked

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 192 · prototype

```
UE_API FReply SDataHierarchyEditor::OnAddSectionClicked() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023613)

<a id="sym-1023366"></a>

## SDataHierarchyEditor::SummonContextMenuForSelectedRows

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 194 · prototype

```
UE_API TSharedPtr<SWidget> SDataHierarchyEditor::SummonContextMenuForSelectedRows(bool bFromHierarchy) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023614)

<a id="sym-1023367"></a>

## SDataHierarchyEditor::FSearchItem::GetEntry

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 200 · function

```
TSharedPtr<FHierarchyElementViewModel> SDataHierarchyEditor::FSearchItem::GetEntry() const
```

AST · строки 200–205

```
202 Возвращает Path.Num() > 0 ? Path[Path.Num() - 1] : nullptr
```

<a id="sym-1023368"></a>

## SDataHierarchyEditor::FSearchItem::operator ==

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 207 · function

```
bool SDataHierarchyEditor::FSearchItem::operator ==(const FSearchItem & Item) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Item.Path.

AST · строки 207–210

```
209 Возвращает Path == Item.Path
```

<a id="sym-1023369"></a>

## SDataHierarchyEditor::GenerateSearchItems

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 214 · prototype

```
UE_API void SDataHierarchyEditor::GenerateSearchItems(TSharedRef<FHierarchyElementViewModel> Root,TArray<TSharedPtr<FHierarchyElementViewModel>> ParentChain,TArray<FSearchItem> & OutSearchItems)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023673)

Комментарий исходника

```
This will recursively generated parent chain paths for all items within the given root. Used for expansion purposes.
```

<a id="sym-1023370"></a>

## SDataHierarchyEditor::ExpandSourceSearchResults

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 215 · prototype

```
UE_API void SDataHierarchyEditor::ExpandSourceSearchResults()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023674)

<a id="sym-1023371"></a>

## SDataHierarchyEditor::SelectNextSourceSearchResult

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 216 · prototype

```
UE_API void SDataHierarchyEditor::SelectNextSourceSearchResult()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023675)

<a id="sym-1023372"></a>

## SDataHierarchyEditor::SelectPreviousSourceSearchResult

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 217 · prototype

```
UE_API void SDataHierarchyEditor::SelectPreviousSourceSearchResult()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023676)

<a id="sym-1023373"></a>

## SDataHierarchyEditor::GetSearchResultData

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 218 · prototype

```
UE_API TOptional<SSearchBox::FSearchResultData> SDataHierarchyEditor::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023677)

<a id="sym-1023374"></a>

## SDataHierarchyEditor::ExpandEntriesByDefault

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 220 · prototype

```
void SDataHierarchyEditor::ExpandEntriesByDefault(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023678)

<a id="sym-1023375"></a>

## SDataHierarchyEditor::SaveExpansionState

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 223 · prototype

```
void SDataHierarchyEditor::SaveExpansionState(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023679)

Комментарий исходника

```
Saves the expansion state of all items in the given tree view, keyed by FHierarchyElementIdentity when available, falling back to TObjectKey.
```

<a id="sym-1023376"></a>

## SDataHierarchyEditor::RestoreExpansionState

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 225 · prototype

```
void SDataHierarchyEditor::RestoreExpansionState(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023680)

Комментарий исходника

```
Restores previously saved expansion state. Items not in the saved state fall back to IsExpandedByDefault().
```

<a id="sym-1023377"></a>

## SDataHierarchyEditor::CanDropOnRoot

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 227 · prototype

```
FHierarchyElementViewModel::FResultWithUserFeedback SDataHierarchyEditor::CanDropOnRoot(TSharedPtr<FHierarchyElementViewModel> DraggedItem) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023682)

<a id="sym-1023378"></a>

## SDataHierarchyEditor::HandleHierarchyRootDrop

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 230 · prototype

```
UE_API FReply SDataHierarchyEditor::HandleHierarchyRootDrop(const FGeometry &,const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023681)

Комментарий исходника

```
Callback functions for the root widget
```

<a id="sym-1023379"></a>

## SDataHierarchyEditor::OnCanDropOnRoot

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 231 · prototype

```
UE_API bool SDataHierarchyEditor::OnCanDropOnRoot(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023683)

<a id="sym-1023380"></a>

## SDataHierarchyEditor::OnRootDragEnter

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 232 · prototype

```
UE_API void SDataHierarchyEditor::OnRootDragEnter(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023684)

<a id="sym-1023381"></a>

## SDataHierarchyEditor::OnRootDragLeave

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 233 · prototype

```
UE_API void SDataHierarchyEditor::OnRootDragLeave(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023685)

<a id="sym-1023382"></a>

## SDataHierarchyEditor::GetRootIconColor

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 234 · prototype

```
UE_API FSlateColor SDataHierarchyEditor::GetRootIconColor() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023686)

<a id="sym-1023383"></a>

## SDataHierarchyEditor::NotifyPostChange

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 236 · prototype

```
UE_API void SDataHierarchyEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023687)

<a id="sym-1023384"></a>

## SHierarchyElement::SLATE_BEGIN_ARGS

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 273 · function

```
SHierarchyElement::SLATE_BEGIN_ARGS(SHierarchyElement)
```

AST · строки 273–275

```
274 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle") )
275 Пустое тело функции.
```

<a id="sym-1023385"></a>

## SHierarchyElement::Construct

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 281 · prototype

```
UE_API void SHierarchyElement::Construct(const FArguments & InArgs,TSharedPtr<struct FHierarchyElementViewModel> InViewModel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023559)

<a id="sym-1023386"></a>

## SHierarchyElement::EnterEditingMode

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 283 · prototype

```
UE_API void SHierarchyElement::EnterEditingMode() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023560)

<a id="sym-1023387"></a>

## SHierarchyElement::OnVerifyRename

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 284 · prototype

```
UE_API bool SHierarchyElement::OnVerifyRename(const FText & NewName,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023561)

<a id="sym-1023388"></a>

## SHierarchyElement::GetElementText

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 286 · prototype

```
UE_API FText SHierarchyElement::GetElementText() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023562)

<a id="sym-1023389"></a>

## SHierarchyElement::OnRenameElement

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 287 · prototype

```
UE_API void SHierarchyElement::OnRenameElement(const FText & NewText,ETextCommit::Type) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023563)

<a id="sym-1023390"></a>

## SHierarchyElement::GetTooltipText

Source/Editor/DataHierarchyEditor/Internal/Widgets/SDataHierarchyEditor.h, строка 289 · prototype

```
FText SHierarchyElement::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023564)

<a id="sym-1023391"></a>

## FDataHierarchyEditorCommands::RegisterCommands

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorCommands.cpp, строка 7 · function

```
void FDataHierarchyEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(FindInHierarchy, "Find in Hierarchy", "Find the element in the hierarchy", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
```

<a id="sym-1023392"></a>

## UE::DataHierarchyEditor::GetUniqueName

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorMisc.cpp, строка 7 · function

```
FName UE::DataHierarchyEditor::GetUniqueName(FName CandidateName,const TSet<FName> & ExistingNames)
```

Границы Ctags · строки 7–39

```
11 Объявляет — TSet<FName> ExistingNamesWithIndexZero;
12 Перебор — for (FName ExistingName : ExistingNames)
14   Вызывает ExistingNamesWithIndexZero.Add(FName(ExistingName, 0))
16 Объявляет — FName CandidateNameWithIndexZero = FName(CandidateName, 0);
18 Если (ExistingNamesWithIndexZero.Contains(CandidateNameWithIndexZero) == false)
20   Возвращает CandidateName
23 Объявляет — FString CandidateNameString = CandidateNameWithIndexZero.ToString();
24 Объявляет — FString BaseNameString = CandidateNameString;
25 Если (CandidateNameString.Len() >= 3 && CandidateNameString.Right(3).IsNumeric())
27   Записывает в BaseNameString значение CandidateNameString.Left(CandidateNameString.Len() - 3)
30 Объявляет — FName UniqueName = FName(*BaseNameString);
31 Объявляет — int32 NameIndex = 1;
32 Цикл с условием — while (ExistingNamesWithIndexZero.Contains(UniqueName))
34   Записывает в UniqueName значение FName(*FString::Printf(TEXT("%s%03i"), *BaseNameString, NameIndex))
35   Операция — NameIndex++
38 Возвращает UniqueName
```

<a id="sym-1023393"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorModule.cpp, строка 10 · function

```
DEFINE_LOG_CATEGORY(LogDataHierarchyEditor)
```

Границы Ctags · строки 10–16

```
14 Вызывает FDataHierarchyEditorStyle::Register()
15 Вызывает FDataHierarchyEditorCommands::Register()
```

<a id="sym-1023394"></a>

## FDataHierarchyEditorModule::ShutdownModule

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorModule.cpp, строка 18 · function

```
void FDataHierarchyEditorModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает FDataHierarchyEditorCommands::Unregister()
21 Вызывает FDataHierarchyEditorStyle::Shutdown()
```

<a id="sym-1023395"></a>

## FDataHierarchyEditorStyle::Register

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 16 · function

```
void FDataHierarchyEditorStyle::Register()
```

AST · строки 16–19

```
18 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-1023396"></a>

## FDataHierarchyEditorStyle::Unregister

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 21 · function

```
void FDataHierarchyEditorStyle::Unregister()
```

AST · строки 21–24

```
23 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-1023397"></a>

## FDataHierarchyEditorStyle::Shutdown

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 26 · function

```
void FDataHierarchyEditorStyle::Shutdown()
```

AST · строки 26–30

```
28 Вызывает Unregister()
29 Вызывает DataHierarchyEditorStyle.Reset()
```

<a id="sym-1023398"></a>

## FDataHierarchyEditorStyle::InitDataHierarchyEditor

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 32 · function

```
void FDataHierarchyEditorStyle::InitDataHierarchyEditor()
```

AST · строки 32–102

```
34 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
36 Объявляет — const FSlateColor SelectorColor = FAppStyle::GetSlateColor("SelectorColor");
37 Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor("SelectionColor");
38 Объявляет — const FSlateColor SelectionColor_Inactive = FAppStyle::GetSlateColor("SelectionColor_Inactive");
40 Вызывает Set("HierarchyEditor.Drop.Section.Left", new CORE_BOX_BRUSH("Common/DropZoneIndicator_Above", FMargin(10.0f / 16.0f, 10.0f / 16.0f, 0.f, 0.f), SelectionColor))
41 Вызывает Set("HierarchyEditor.Drop.Section.Onto", new CORE_BOX_BRUSH("Common/DropZoneIndicator_Onto", FMargin(4.0f / 16.0f), SelectionColor))
42 Вызывает Set("HierarchyEditor.Drop.Section.Right", new CORE_BOX_BRUSH("Common/DropZoneIndicator_Below", FMargin(10.0f / 16.0f, 0.f, 0.f, 10.0f / 16.0f), SelectionColor))
44 Объявляет — const FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
45 Объявляет — FSlateFontInfo CategoryFont = FAppStyle::Get().GetFontStyle(TEXT("DetailsView.CategoryFontStyle"));
46 Записывает в CategoryFont.Size значение 11
48 Объявляет — const FEditableTextBoxStyle NormalEditableTextBox = FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
50 Объявляет — FEditableTextBoxStyle CategoryEditableText = FEditableTextBoxStyle(NormalEditableTextBox) .SetFont(CategoryFont) .SetForegroundColor(FStyleColors::AccentWhite);
54 Объявляет — FTextBlockStyle CategoryText = FTextBlockStyle(NormalText) .SetFont(CategoryFont);
56 Объявляет — FInlineEditableTextBlockStyle HierarchyCategoryTextStyle = FInlineEditableTextBlockStyle() .SetTextStyle(CategoryText) .SetEditableTextBoxStyle(CategoryEditableText);
60 Вызывает Set("HierarchyEditor.CategoryTextBlock", CategoryText)
61 Вызывает Set("HierarchyEditor.Category", HierarchyCategoryTextStyle)
63 Объявляет — FButtonStyle SimpleButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
64 Объявляет — FButtonStyle ButtonStyle = FButtonStyle(SimpleButtonStyle) .SetNormalForeground(FStyleColors::Foreground) .SetPressedForeground(FStyleColors::ForegroundHover) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(8.f, 2.f, 8.f, 2.f)) .SetPressedPadding(FMargin(8.f, 3.f, 8.f, 1.f));
72 Вызывает Set("HierarchyEditor.ButtonStyle", ButtonStyle)
74 Объявляет — FLinearColor HighlightColor = FLinearColor(0.068f, 0.068f, 0.068f);
76 Вызывает Set("HierarchyEditor.Color.Highlight", HighlightColor)
78 Объявляет — FTableRowStyle HierarchyEditorCategoryRowStyle = FTableRowStyle() .SetEvenRowBackgroundBrush(*FAppStyle::GetBrush("DetailsView.CategoryTop")) .SetOddRowBackgroundBrush(*FAppStyle::GetBrush("DetailsView.CategoryTop")) .SetEvenRowBackgroundHoveredBrush(*FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered")) .SetOddRowBackgroundHoveredBrush(*FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered")) .SetSelectorFocusedBrush( CORE_BORDER_BRUSH( "Common/Selector", FMargin(4.f/16.f), SelectorColor)) .SetActiveBrush( CORE_IMAGE_BRUSH( "Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetActiveHoveredBrush( CORE_IMAGE_BRUSH( "Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor)) .SetInactiveBrush( CORE_IMAGE_BRUSH( "Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor_Inactive)) .SetInactiveHoveredBrush( CORE_IMAGE_BRUSH( "Common/Selection", CoreStyleConstants::Icon8x8, SelectionColor_Inactive)) .SetActiveHighlightedBrush( CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, HighlightColor)) .SetInactiveHighlightedBrush( CORE_IMAGE_BRUSH("Common/Selection", CoreStyleConstants::Icon8x8, HighlightColor)) .SetDropIndicator_Above(CORE_BOX_BRUSH("Common/DropZoneIndicator_Above", FMargin(10.0f / 16.0f, 10.0f / 16.0f, 0, 0), SelectionColor)) .SetDropIndicator_Onto(CORE_BOX_BRUSH("Common/DropZoneIndicator_Onto", FMargin(4.0f / 16.0f), SelectionColor)) .SetDropIndicator_Below(CORE_BOX_BRUSH("Common/DropZoneIndicator_Below", FMargin(10.0f / 16.0f, 0, 0, 10.0f / 16.0f), SelectionColor));
94 Вызывает Set("HierarchyEditor.Row.Category", HierarchyEditorCategoryRowStyle)
96 Объявляет — FInlineEditableTextBlockStyle HierarchyEditorCategoryStyle = FAppStyle::GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle");
97 Записывает в HierarchyEditorCategoryStyle.TextStyle значение FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle")
98 Вызывает HierarchyEditorCategoryStyle.TextStyle.SetFontSize(10.f)
99 Вызывает Set("HierarchyEditor.CategoryTextStyle", HierarchyEditorCategoryStyle)
101 Вызывает Set("HierarchyEditor.RootDropIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/caret-down", CoreStyleConstants::Icon20x20))
```

<a id="sym-1023399"></a>

## FDataHierarchyEditorStyle::FDataHierarchyEditorStyle

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 104 · function

```
FDataHierarchyEditorStyle::FDataHierarchyEditorStyle()
```

AST · строки 104–107

```
104 Инициализирует — : FSlateStyleSet("DataHierarchyEditorStyle")
106 Вызывает InitDataHierarchyEditor()
```

<a id="sym-1023400"></a>

## FDataHierarchyEditorStyle::ReloadTextures

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 109 · function

```
void FDataHierarchyEditorStyle::ReloadTextures()
```

AST · строки 109–112

```
111 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1023401"></a>

## FDataHierarchyEditorStyle::Get

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 114 · function

```
const FDataHierarchyEditorStyle & FDataHierarchyEditorStyle::Get()
```

Границы Ctags · строки 114–122

```
116 Если (!DataHierarchyEditorStyle.IsValid())
118   Записывает в DataHierarchyEditorStyle значение MakeShareable(new FDataHierarchyEditorStyle())
121 Возвращает *DataHierarchyEditorStyle
```

<a id="sym-1023402"></a>

## FDataHierarchyEditorStyle::ReinitializeStyle

Source/Editor/DataHierarchyEditor/Private/DataHierarchyEditorStyle.cpp, строка 124 · function

```
void FDataHierarchyEditorStyle::ReinitializeStyle()
```

AST · строки 124–129

```
126 Вызывает Unregister()
127 Вызывает DataHierarchyEditorStyle.Reset()
128 Вызывает Register()
```

<a id="sym-1023403"></a>

## UHierarchyElement::UHierarchyElement

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 39 · function

```
UHierarchyElement::UHierarchyElement()
```

AST · строки 39–46

```
41 Объявляет — const uint64 DeterministicSeed = 0x377206996352438CLL;
43 Объявляет — TStringBuilder<256> PathName;
44 Вызывает GetPathName(nullptr, PathName)
45 Вызывает Identity.Guids.Add(FGuid::NewDeterministicGuid(PathName.ToView(), DeterministicSeed))
```

<a id="sym-1023404"></a>

## UHierarchyElement::GetChildren

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 48 · function

```
TConstArrayView<const TObjectPtr<UHierarchyElement>> UHierarchyElement::GetChildren() const
```

AST · строки 48–51

```
50 Возвращает Children
```

<a id="sym-1023405"></a>

## UHierarchyElement::FindChildWithIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 53 · function

```
UHierarchyElement * UHierarchyElement::FindChildWithIdentity(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively)
```

AST · строки 53–79

```
55 Объявляет — TObjectPtr<UHierarchyElement>* FoundItem = Children.FindByPredicate([ChildIdentity](UHierarchyElement* Child) { return Child->GetPersistentIdentity() == ChildIdentity; });
60 Если (FoundItem)
62   Возвращает *FoundItem
65 Если (bSearchRecursively)
67   Перебор — for(UHierarchyElement* Child : Children)
69     Объявляет — UHierarchyElement* FoundChild = Child->FindChildWithIdentity(ChildIdentity, bSearchRecursively);
71     Если (FoundChild)
73       Возвращает FoundChild
78 Возвращает nullptr
```

<a id="sym-1023406"></a>

## UHierarchyElement::FindChildWithIdentity::__anon138e97050102

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 56 · function

```
UHierarchyElement::FindChildWithIdentity::__anon138e97050102(UHierarchyElement* Child)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [ChildIdentity]
57 Возвращает Child->GetPersistentIdentity() == ChildIdentity
```

<a id="sym-1023407"></a>

## UHierarchyElement::CopyAndAddItemAsChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 81 · function

```
UHierarchyElement * UHierarchyElement::CopyAndAddItemAsChild(const UHierarchyElement & ItemToCopy)
```

AST · строки 81–91

```
83 Объявляет — UHierarchyElement* NewChild = Cast<UHierarchyElement>(StaticDuplicateObject(&ItemToCopy, this));
84 Если (NewChild->GetPersistentIdentity() != ItemToCopy.GetPersistentIdentity())
86   Вызывает check(false)
88 Вызывает GetChildrenMutable().Add(NewChild)
90 Возвращает NewChild
```

<a id="sym-1023408"></a>

## UHierarchyElement::CopyAndAddItemUnderParentIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 93 · function

```
UHierarchyElement * UHierarchyElement::CopyAndAddItemUnderParentIdentity(const UHierarchyElement & ItemToCopy,FHierarchyElementIdentity ParentIdentity)
```

AST · строки 93–109

```
95 Объявляет — UHierarchyElement* ParentItem = FindChildWithIdentity(ParentIdentity, true);
97 Если (ParentItem)
99   Объявляет — UHierarchyElement* NewChild = Cast<UHierarchyElement>(StaticDuplicateObject(&ItemToCopy, ParentItem));
100   Если (NewChild->GetPersistentIdentity() != ItemToCopy.GetPersistentIdentity())
102     Вызывает check(false)
104   Вызывает ParentItem->GetChildrenMutable().Add(NewChild)
105   Возвращает NewChild
108 Возвращает nullptr
```

<a id="sym-1023409"></a>

## UHierarchyElement::RemoveChildWithIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 111 · function

```
bool UHierarchyElement::RemoveChildWithIdentity(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively)
```

AST · строки 111–134

```
113 Объявляет — int32 RemovedChildrenCount = Children.RemoveAll([ChildIdentity](UHierarchyElement* Child) { return Child->GetPersistentIdentity() == ChildIdentity; });
118 Если (RemovedChildrenCount > 1)
120   Вызывает UE_LOGF(LogDataHierarchyEditor, Warning, "More than one child with the same identity has been found in parent %ls", *ToString())
123 Объявляет — bool bChildrenRemoved = RemovedChildrenCount > 0;
125 Если (bSearchRecursively && bChildrenRemoved == false)
127   Перебор — for(UHierarchyElement* Child : Children)
129     Обновляет bChildrenRemoved операцией |= с Child->RemoveChildWithIdentity(ChildIdentity, bSearchRecursively)
133 Возвращает bChildrenRemoved
```

<a id="sym-1023410"></a>

## UHierarchyElement::RemoveChildWithIdentity::__anon138e97050202

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 114 · function

```
UHierarchyElement::RemoveChildWithIdentity::__anon138e97050202(UHierarchyElement* Child)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [ChildIdentity]
115 Возвращает Child->GetPersistentIdentity() == ChildIdentity
```

<a id="sym-1023411"></a>

## UHierarchyElement::GetParentIdentities

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 136 · function

```
TArray<FHierarchyElementIdentity> UHierarchyElement::GetParentIdentities() const
```

AST · строки 136–146

```
138 Объявляет — TArray<FHierarchyElementIdentity> ParentIdentities;
140 Цикл — for(UHierarchyElement* Parent = Cast<UHierarchyElement>(GetOuter()); Parent != nullptr; Parent = Cast<UHierarchyElement>(Parent->GetOuter()))
142   Вызывает ParentIdentities.Add(Parent->GetPersistentIdentity())
145 Возвращает ParentIdentities
```

<a id="sym-1023412"></a>

## UHierarchyElement::GetParentElements

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 148 · function

```
TArray<const TObjectPtr<UHierarchyElement>> UHierarchyElement::GetParentElements() const
```

AST · строки 148–158

```
150 Объявляет — TArray<const TObjectPtr<UHierarchyElement>> Result;
152 Цикл — for(UHierarchyElement* Parent = Cast<UHierarchyElement>(GetOuter()); Parent != nullptr; Parent = Cast<UHierarchyElement>(Parent->GetOuter()))
154   Вызывает Result.Add(Parent)
157 Возвращает Result
```

<a id="sym-1023413"></a>

## UHierarchyElement::Modify

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 160 · function

```
bool UHierarchyElement::Modify(bool bAlwaysMarkDirty)
```

AST · строки 160–172

```
162 Объявляет — bool bSavedToTransactionBuffer = true;
164 Перебор — for(UHierarchyElement* Child : Children)
166   Обновляет bSavedToTransactionBuffer операцией &= с Child->Modify(bAlwaysMarkDirty)
169 Обновляет bSavedToTransactionBuffer операцией &= с UObject::Modify(bAlwaysMarkDirty)
171 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1023414"></a>

## UHierarchyElement::Serialize

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 174 · function

```
void UHierarchyElement::Serialize(FArchive & Ar)
```

AST · строки 174–179

```
176 Вызывает Super::Serialize(Ar)
178 Вызывает Ar.UsingCustomVersion(FDataHierarchyElementCustomVersion::Guid)
```

<a id="sym-1023415"></a>

## UHierarchyElement::PostLoad

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 181 · function

```
void UHierarchyElement::PostLoad()
```

AST с фрагментами · строки 181–205

```
183 Если (Guid_DEPRECATED.IsValid())
185   Вызывает SetIdentity(FHierarchyElementIdentity({Guid_DEPRECATED}, {}))
188 Объявляет — bool bAnyChildNullptr = false;
189 Цикл — for(auto It = Children.CreateIterator(); It; ++It)
191   Если (*It == nullptr)
193     Записывает в bAnyChildNullptr значение true
194     Вызывает It.RemoveCurrent()
198 Если (bAnyChildNullptr)
200   Объявляет — UPackage* Package = GetPackage();
201   Вызывает UE_LOGF(LogDataHierarchyEditor, Warning, "HierarchyElement %ls found nullptr child in asset %ls. Removed all nullptr children. This is indicative of something wrong. Check if the hierarchy is still correct and fix it, if necessary.", *ToString(), *GetNameSafe(Package))
204 Вызывает Super::PostLoad()
```

<a id="sym-1023416"></a>

## UHierarchyRoot::FindSectionByIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 207 · function

```
UHierarchySection * UHierarchyRoot::FindSectionByIdentity(FHierarchyElementIdentity SectionIdentity)
```

AST · строки 207–218

```
209 Перебор — for(UHierarchySection* Section : GetSectionDataMutable())
211   Если (Section->GetPersistentIdentity() == SectionIdentity)
213     Возвращает Section
217 Возвращает nullptr
```

<a id="sym-1023417"></a>

## UHierarchyRoot::DuplicateSectionFromOtherRoot

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 220 · function

```
void UHierarchyRoot::DuplicateSectionFromOtherRoot(const UHierarchySection & SectionToCopy)
```

AST · строки 220–228

```
222 Если (FindSectionByIdentity(SectionToCopy.GetPersistentIdentity()) != nullptr || SectionToCopy.GetOuter() == this)
224   Завершает вызов без значения
227 Вызывает Sections.Add(Cast<UHierarchySection>(StaticDuplicateObject(&SectionToCopy, this)))
```

<a id="sym-1023418"></a>

## UHierarchyRoot::GetSectionNames

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 230 · function

```
TSet<FName> UHierarchyRoot::GetSectionNames() const
```

AST · строки 230–239

```
232 Объявляет — TSet<FName> OutSections;
233 Перебор — for(const UHierarchySection* Section : Sections)
235   Вызывает OutSections.Add(Section->GetSectionName())
238 Возвращает OutSections
```

<a id="sym-1023419"></a>

## UHierarchyRoot::GetSectionIndex

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 241 · function

```
int32 UHierarchyRoot::GetSectionIndex(UHierarchySection * Section) const
```

Возвращает результат Sections.Find с аргументами Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Sections.Find(Section)
```

<a id="sym-1023420"></a>

## UHierarchyRoot::Modify

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 246 · function

```
bool UHierarchyRoot::Modify(bool bAlwaysMarkDirty)
```

AST · строки 246–258

```
248 Объявляет — bool bSavedToTransactionBuffer = true;
250 Перебор — for(UHierarchySection* Section : Sections)
252   Обновляет bSavedToTransactionBuffer операцией &= с Section->Modify()
255 Обновляет bSavedToTransactionBuffer операцией &= с Super::Modify(bAlwaysMarkDirty)
257 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1023421"></a>

## UHierarchyRoot::EmptyAllData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 260 · function

```
void UHierarchyRoot::EmptyAllData()
```

AST · строки 260–264

```
262 Вызывает Children.Empty()
263 Вызывает Sections.Empty()
```

<a id="sym-1023422"></a>

## UHierarchyRoot::Serialize

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 266 · function

```
void UHierarchyRoot::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 266–283

```
271 Если (Record.GetArchiveState().IsSaving() && this->HasAnyFlags(RF_Transient) == false)
273   Объявляет — TArray<UHierarchyElement*> AllElements;
274   Вызывает GetChildrenOfType(AllElements, true)
276   Перебор — for(UHierarchyElement* Element : AllElements)
278     Вызывает Element->ClearFlags(RF_Transient)
282 Вызывает Super::Serialize(Record)
```

<a id="sym-1023423"></a>

## FHierarchyCategoryViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 285 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyCategoryViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElement)
```

AST · строки 285–288

```
287 Возвращает (InHierarchyElement->IsChildOf<UHierarchyItem>() || InHierarchyElement->IsChildOf<UHierarchyCategory>())
```

<a id="sym-1023424"></a>

## FHierarchyCategoryViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 290 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyCategoryViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 290–374

```
292 Объявляет — FResultWithUserFeedback Results(false);
294 Объявляет — TArray<TSharedPtr<FHierarchyCategoryViewModel>> TargetChildrenCategories;
295 Вызывает GetChildrenViewModelsForType<UHierarchyCategory, FHierarchyCategoryViewModel>(TargetChildrenCategories)
297 Объявляет — TArray<TSharedPtr<FHierarchyCategoryViewModel>> SiblingCategories;
298 Вызывает Parent.Pin()->GetChildrenViewModelsForType<UHierarchyCategory, FHierarchyCategoryViewModel>(SiblingCategories)
301 Если (DraggedElement->GetData()->IsA<UHierarchyCategory>())
303   Если (ItemDropZone != EItemDropZone::OntoItem)
305     Объявляет — bool bContainsSiblingWithSameName = SiblingCategories.ContainsByPredicate([DraggedElement](TSharedPtr<FHierarchyCategoryViewModel> HierarchyCategoryViewModel) { return DraggedElement->ToString() == HierarchyCategoryViewModel->ToString() && DraggedElement != HierarchyCategoryViewModel; });
310     Если (bContainsSiblingWithSameName)
312       Записывает в Results.bResult значение false
313       Записывает в Results.UserFeedback значение LOCTEXT("CantDropCategorNextToCategorySameSiblingNames", "A category of the same name already exists here, potentially in a different section. Please rename your category first.")
314       Возвращает Results
317     Записывает в Results.UserFeedback значение LOCTEXT("MoveCategoryText", "Move category here")
320     Если (Parent.Pin()->GetData()->IsA<UHierarchyRoot>())
322       Объявляет — UHierarchyCategory* DraggedCategory = Cast<UHierarchyCategory>(DraggedElement->GetDataMutable());
324       Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = DraggedCategory->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
325       Если (SectionAssociation.Section != HierarchyViewModel->GetActiveHierarchySectionData())
327         Объявляет — FText SectionChangeBaseText = LOCTEXT("CategorySectionWillUpdateDueToDrop", "The section of the category will change to {0} after the drop");
328         Объявляет — FText ActualSectionChangeText = FText::FormatOrdered(SectionChangeBaseText, HierarchyViewModel->GetActiveHierarchySectionViewModel()->GetSectionNameAsText());
329         Записывает в Results.UserFeedback значение FText::FormatOrdered(FText::AsCultureInvariant("{0}\n{1}"), Results.UserFeedback.Get(FText::GetEmpty()), ActualSectionChangeText)
333   Иначе
335     Объявляет — bool bContainsChildrenCategoriesWithSameName = TargetChildrenCategories.ContainsByPredicate([DraggedElement](TSharedPtr<FHierarchyCategoryViewModel> HierarchyCategoryViewModel) { return DraggedElement->ToString() == HierarchyCategoryViewModel->ToString(); });
340     Если (bContainsChildrenCategoriesWithSameName)
342       Записывает в Results.bResult значение false
343       Записывает в Results.UserFeedback значение LOCTEXT("CantDropCategoryOnCategorySameChildCategoryName", "A sub-category of the same name already exists! Please rename your category first.")
344       Возвращает Results
347     Записывает в Results.UserFeedback значение LOCTEXT("CreateSubcategory", "Drop category here to create a sub-category")
350   Записывает в Results.bResult значение true
351   Возвращает Results
353 Иначе
353   Если (DraggedElement->GetData()->IsA<UHierarchyItem>())
356     Записывает в Results.bResult значение EItemDropZone::OntoItem == ItemDropZone
358     Если (Results.bResult)
360       Если (DraggedElement->IsForHierarchy() == false)
362         Объявляет — FText Message = LOCTEXT("AddItemToCategoryDragMessage", "Add {0} to {1}");
363         Записывает в Results.UserFeedback значение FText::FormatOrdered(Message, FText::FromString(DraggedElement->ToString()), FText::FromString(ToString()))
365       Иначе
367         Объявляет — FText Message = LOCTEXT("MoveItemToCategoryDragMessage", "Move {0} to {1}");
368         Записывает в Results.UserFeedback значение FText::FormatOrdered(Message, FText::FromString(DraggedElement->ToString()), FText::FromString(ToString()))
373 Возвращает Results
```

<a id="sym-1023425"></a>

## FHierarchyCategoryViewModel::CanDropOnInternal::__anon138e97050302

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 306 · function

```
FHierarchyCategoryViewModel::CanDropOnInternal::__anon138e97050302(TSharedPtr<FHierarchyCategoryViewModel> HierarchyCategoryViewModel)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [DraggedElement]
307 Возвращает DraggedElement->ToString() == HierarchyCategoryViewModel->ToString() && DraggedElement != HierarchyCategoryViewModel
```

<a id="sym-1023426"></a>

## FHierarchyCategoryViewModel::CanDropOnInternal::__anon138e97050402

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 336 · function

```
FHierarchyCategoryViewModel::CanDropOnInternal::__anon138e97050402(TSharedPtr<FHierarchyCategoryViewModel> HierarchyCategoryViewModel)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [DraggedElement]
337 Возвращает DraggedElement->ToString() == HierarchyCategoryViewModel->ToString()
```

<a id="sym-1023427"></a>

## UHierarchyCategory::ConstructIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 376 · function

```
FHierarchyElementIdentity UHierarchyCategory::ConstructIdentity()
```

AST · строки 376–382

```
378 Объявляет — FHierarchyElementIdentity Identity;
379 Вызывает Identity.Names.Add("Category")
380 Вызывает Identity.Guids.Add(FGuid::NewGuid())
381 Возвращает Identity
```

<a id="sym-1023428"></a>

## UHierarchyCategory::PostLoad

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 384 · function

```
void UHierarchyCategory::PostLoad()
```

AST · строки 384–405

```
386 Вызывает Super::PostLoad()
389 Если (Identity.IsValid() == false)
391   Вызывает SetIdentity(UHierarchyCategory::ConstructIdentity())
394 Объявляет — const int32 CustomVer = GetLinkerCustomVersion(FDataHierarchyElementCustomVersion::Guid);
396 Если (CustomVer < FDataHierarchyElementCustomVersion::Type::MetaDataIntroduction)
398   Если (Section_DEPRECATED)
400     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
401     Записывает в SectionAssociation->Section значение Section_DEPRECATED
402     Записывает в Section_DEPRECATED значение nullptr
```

<a id="sym-1023429"></a>

## UHierarchySection::SetSectionNameAsText

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 407 · function

```
void UHierarchySection::SetSectionNameAsText(const FText & Text)
```

AST · строки 407–410

```
409 Записывает в Section значение FName(Text.ToString())
```

<a id="sym-1023430"></a>

## UDataHierarchyViewModelBase::UDataHierarchyViewModelBase

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 412 · function

```
UDataHierarchyViewModelBase::UDataHierarchyViewModelBase()
```

AST · строки 412–415

```
414 Записывает в Commands значение MakeShared<FUICommandList>()
```

<a id="sym-1023431"></a>

## UDataHierarchyViewModelBase::~UDataHierarchyViewModelBase

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 417 · function

```
UDataHierarchyViewModelBase::~UDataHierarchyViewModelBase()
```

AST · строки 417–422

```
419 Вызывает RefreshSourceViewDelegate.Unbind()
420 Вызывает RefreshHierarchyWidgetDelegate.Unbind()
421 Вызывает RefreshSectionsViewDelegate.Unbind()
```

<a id="sym-1023432"></a>

## UDataHierarchyViewModelBase::Initialize

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 424 · function

```
void UDataHierarchyViewModelBase::Initialize()
```

AST · строки 424–475

```
426 Записывает в bIsFinalized значение false
428 Записывает в HierarchyRoot значение GetHierarchyRoot()
429 Вызывает HierarchyRoot->SetFlags(RF_Transactional)
431 Объявляет — TArray<UHierarchyElement*> AllItems;
432 Вызывает HierarchyRoot->GetChildrenOfType<UHierarchyElement>(AllItems, true)
433 Перебор — for(UHierarchyElement* Item : AllItems)
435   Вызывает Item->SetFlags(RF_Transactional)
438 Перебор — for(UHierarchySection* Section : HierarchyRoot->GetSectionDataMutable())
440   Вызывает Section->SetFlags(RF_Transactional)
443 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
445 Объявляет — FName MenuName = GetContextMenuName();
446 Если (!ToolMenus->IsMenuRegistered(MenuName))
448   Объявляет — UToolMenu* HierarchyMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
449   Вызывает HierarchyMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateStatic(&UDataHierarchyViewModelBase::GenerateDynamicContextMenu))
452 Вызывает SetupCommands()
454 Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = CreateViewModelForElement(HierarchyRoot, nullptr);
455 Записывает в HierarchyRootViewModel значение StaticCastSharedPtr<FHierarchyRootViewModel>(ViewModel)
456 Если (!ensureMsgf(HierarchyRootViewModel.IsValid(), TEXT("Make sure that CreateViewModelForData creates a FHierarchyRootViewModel (or derived) for UHierarchyRoot elements")))
458   Завершает вызов без значения
461 Вызывает HierarchyRootViewModel->Initialize()
462 Вызывает HierarchyRootViewModel->AddChildFilter(FHierarchyElementViewModel::FOnFilterChild::CreateUObject(this, &UDataHierarchyViewModelBase::FilterForHierarchySection))
463 Вызывает HierarchyRootViewModel->SyncViewModelsToData()
465 Записывает в AllSection значение NewObject<UHierarchySection>(this, GetSectionDataClass(), AllSectionHierarchyObjectName, RF_Transient)
466 Записывает в DefaultHierarchySectionViewModel значение StaticCastSharedPtr<FHierarchySectionViewModel>(CreateViewModelForElement(AllSection, GetHierarchyRootViewModel().ToSharedRef()))
467 Вызывает DefaultHierarchySectionViewModel->SetSectionName(FName(AllSectionDisplayName.ToString()))
468 Вызывает SetActiveHierarchySection(DefaultHierarchySectionViewModel)
470 Вызывает InitializeInternal()
472 Записывает в bIsInitialized значение true
474 Вызывает OnInitializedDelegate.ExecuteIfBound()
```

<a id="sym-1023433"></a>

## UDataHierarchyViewModelBase::Finalize

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 477 · function

```
void UDataHierarchyViewModelBase::Finalize()
```

AST · строки 477–486

```
479 Вызывает HierarchyRootViewModel.Reset()
480 Записывает в HierarchyRoot значение nullptr
482 Вызывает FinalizeInternal()
484 Записывает в bIsFinalized значение true
485 Записывает в bIsInitialized значение false
```

<a id="sym-1023434"></a>

## UDataHierarchyViewModelBase::CreateViewModelForElement

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 488 · function

```
TSharedPtr<FHierarchyElementViewModel> UDataHierarchyViewModelBase::CreateViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 488–521

```
491 Если (TSharedPtr<FHierarchyElementViewModel> CustomViewModel = CreateCustomViewModelForElement(Element, Parent))
493   Возвращает CustomViewModel
497 Если (UHierarchyItem* Item = Cast<UHierarchyItem>(Element))
499   Возвращает MakeShared<FHierarchyItemViewModel>(Item, Parent.ToSharedRef(), this)
501 Иначе
501   Если (UHierarchyCategory* Category = Cast<UHierarchyCategory>(Element))
503     Возвращает MakeShared<FHierarchyCategoryViewModel>(Category, Parent.ToSharedRef(), this)
505   Иначе
505     Если (UHierarchySection* Section = Cast<UHierarchySection>(Element))
508       Объявляет — TSharedPtr<FHierarchyRootViewModel> RootViewModel = StaticCastSharedPtr<FHierarchyRootViewModel>(Parent);
509       Вызывает ensure(RootViewModel.IsValid())
510       Возвращает MakeShared<FHierarchySectionViewModel>(Section, RootViewModel.ToSharedRef(), this)
512     Иначе
512       Если (UHierarchyRoot* Root = Cast<UHierarchyRoot>(Element))
515         Объявляет — bool bIsForHierarchy = GetHierarchyRoot() == Element;
516         Возвращает MakeShared<FHierarchyRootViewModel>(Root, this, bIsForHierarchy)
519 Вызывает ensureMsgf(false, TEXT("This should never be reached. Either a custom or a default view model must exist for each Hierarchy Element"))
520 Возвращает nullptr
```

<a id="sym-1023435"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 523 · function

```
void UDataHierarchyViewModelBase::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 523–634

```
525 Если (Payload.IsValid())
527   Если (Payload.GetScriptStruct() == FHierarchyChangedPayload_ElementsAdded::StaticStruct())
529     Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> AddedElementViewModels = Payload.GetPtr<FHierarchyChangedPayload_ElementsAdded>()->AddedElementViewModels;
531     Объявляет — bool bContainsHierarchyElement = AddedElementViewModels.ContainsByPredicate([](TSharedPtr<FHierarchyElementViewModel> Candidate) { return Candidate->GetData()->IsA<UHierarchyItem>() || Candidate->GetData()->IsA<UHierarchyCategory>(); });
536     Объявляет — bool bContainsSection = AddedElementViewModels.ContainsByPredicate([](TSharedPtr<FHierarchyElementViewModel> Candidate) { return Candidate->GetData()->IsA<UHierarchySection>(); });
543     Если (bContainsHierarchyElement)
545       Вызывает RefreshHierarchyView(false)
547       Если (AddedElementViewModels.Num() == 1)
549         Вызывает NavigateToElementInHierarchy(AddedElementViewModels[0].ToSharedRef())
553     Если (bContainsSection)
555       Вызывает RefreshSectionsView()
557       Если (AddedElementViewModels.Num() == 1)
559         Вызывает SetActiveHierarchySection(StaticCastSharedPtr<FHierarchySectionViewModel>(AddedElementViewModels[0]))
564     Объявляет — TSharedPtr<FHierarchySectionViewModel> ActiveSectionViewModel = GetActiveHierarchySectionViewModel();
565     Перебор — for (TSharedPtr<FHierarchyElementViewModel> AddedElement : AddedElementViewModels)
567       Если (AddedElement->GetData()->IsA<UHierarchySection>())
569         Переходит к следующей итерации — continue;
572       Объявляет — TSharedPtr<FHierarchyElementViewModel> ParentViewModel = AddedElement->GetParent().Pin();
573       Если (!ParentViewModel->GetData()->IsA<UHierarchyRoot>())
575         Переходит к следующей итерации — continue;
579       Если (ActiveSectionViewModel->IsAllSection())
581         Вызывает AddedElement->GetDataMutable()->DeleteMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>()
584       Иначе
586         Если (ActiveSectionViewModel->CanContain(AddedElement->GetData()->GetClass()).bResult)
588           Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = AddedElement->GetDataMutable()->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
589           Записывает в SectionAssociation->Section значение ActiveSectionViewModel->GetSectionData()
594     Если (AddedElementViewModels.Num() == 1)
596       Вызывает AddedElementViewModels[0]->RequestRenamePending()
600   Если (Payload.GetScriptStruct() == FHierarchyChangedPayload_ElementsDeleted::StaticStruct())
602     Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> DeletedElementViewModels = Payload.GetPtr<FHierarchyChangedPayload_ElementsDeleted>()->DeletedElementViewModels;
604     Объявляет — bool bContainsHierarchyElement = DeletedElementViewModels.ContainsByPredicate([](TSharedPtr<FHierarchyElementViewModel> Candidate) { return Candidate->GetData()->IsA<UHierarchyItem>() || Candidate->GetData()->IsA<UHierarchyCategory>(); });
609     Объявляет — bool bContainsSection = DeletedElementViewModels.ContainsByPredicate([](TSharedPtr<FHierarchyElementViewModel> Candidate) { return Candidate->GetData()->IsA<UHierarchySection>(); });
614     Объявляет — bool bContainsActiveSection = DeletedElementViewModels.Contains(ActiveHierarchySectionViewModel.Pin());
617     Если (bContainsHierarchyElement)
619       Вызывает RefreshHierarchyView(false)
621     Иначе
621       Если (bContainsSection)
623         Вызывает RefreshSectionsView()
625         Если (bContainsActiveSection)
627           Вызывает SetActiveHierarchySection(GetDefaultHierarchySectionViewModel())
633 Вызывает OnHierarchyChangedDelegate.Broadcast(Payload)
```

<a id="sym-1023436"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050502

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 532 · function

```
UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050502(TSharedPtr<FHierarchyElementViewModel> Candidate)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — []
533 Возвращает Candidate->GetData()->IsA<UHierarchyItem>() || Candidate->GetData()->IsA<UHierarchyCategory>()
```

<a id="sym-1023437"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050602

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 537 · function

```
UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050602(TSharedPtr<FHierarchyElementViewModel> Candidate)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — []
538 Возвращает Candidate->GetData()->IsA<UHierarchySection>()
```

<a id="sym-1023438"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050702

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 605 · function

```
UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050702(TSharedPtr<FHierarchyElementViewModel> Candidate)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — []
606 Возвращает Candidate->GetData()->IsA<UHierarchyItem>() || Candidate->GetData()->IsA<UHierarchyCategory>()
```

<a id="sym-1023439"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050802

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 610 · function

```
UDataHierarchyViewModelBase::OnHierarchyChanged::__anon138e97050802(TSharedPtr<FHierarchyElementViewModel> Candidate)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — []
611 Возвращает Candidate->GetData()->IsA<UHierarchySection>()
```

<a id="sym-1023440"></a>

## UDataHierarchyViewModelBase::GetCategoryDataClass

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 636 · function

```
TSubclassOf<UHierarchyCategory> UDataHierarchyViewModelBase::GetCategoryDataClass() const
```

Возвращает результат UHierarchyCategory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает UHierarchyCategory::StaticClass()
```

<a id="sym-1023441"></a>

## UDataHierarchyViewModelBase::GetSectionDataClass

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 641 · function

```
TSubclassOf<UHierarchySection> UDataHierarchyViewModelBase::GetSectionDataClass() const
```

Возвращает результат UHierarchySection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает UHierarchySection::StaticClass()
```

<a id="sym-1023442"></a>

## UDataHierarchyViewModelBase::ForceFullRefresh

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 646 · function

```
void UDataHierarchyViewModelBase::ForceFullRefresh()
```

AST · строки 646–655

```
648 Вызывает RefreshSourceItemsRequestedDelegate.ExecuteIfBound()
650 Если (HierarchyRootViewModel.IsValid())
652   Вызывает HierarchyRootViewModel->SyncViewModelsToData()
654 Вызывает RefreshAllViewsRequestedDelegate.ExecuteIfBound(true)
```

<a id="sym-1023443"></a>

## UDataHierarchyViewModelBase::ForceFullRefreshOnTimer

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 657 · function

```
void UDataHierarchyViewModelBase::ForceFullRefreshOnTimer()
```

AST · строки 657–662

```
659 Вызывает ensure(FullRefreshNextFrameHandle.IsValid())
660 Вызывает ForceFullRefresh()
661 Вызывает FullRefreshNextFrameHandle.Invalidate()
```

<a id="sym-1023444"></a>

## UDataHierarchyViewModelBase::RequestFullRefreshNextFrame

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 664 · function

```
void UDataHierarchyViewModelBase::RequestFullRefreshNextFrame()
```

AST · строки 664–670

```
666 Если (!FullRefreshNextFrameHandle.IsValid() && GEditor != nullptr && GEditor->IsTimerManagerValid())
668   Записывает в FullRefreshNextFrameHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UDataHierarchyViewModelBase::ForceFullRefreshOnTimer))
```

<a id="sym-1023445"></a>

## UDataHierarchyViewModelBase::RefreshAllViews

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 672 · function

```
void UDataHierarchyViewModelBase::RefreshAllViews(bool bFullRefresh) const
```

Передаёт управление RefreshAllViewsRequestedDelegate.ExecuteIfBound с аргументами bFullRefresh. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает RefreshAllViewsRequestedDelegate.ExecuteIfBound(bFullRefresh)
```

<a id="sym-1023446"></a>

## UDataHierarchyViewModelBase::RefreshSourceView

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 677 · function

```
void UDataHierarchyViewModelBase::RefreshSourceView(bool bFullRefresh) const
```

Передаёт управление RefreshSourceViewDelegate.ExecuteIfBound с аргументами bFullRefresh. Сам вызов записан как отдельная инструкция.

AST · строки 677–680

```
679 Вызывает RefreshSourceViewDelegate.ExecuteIfBound(bFullRefresh)
```

<a id="sym-1023447"></a>

## UDataHierarchyViewModelBase::RefreshHierarchyView

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 682 · function

```
void UDataHierarchyViewModelBase::RefreshHierarchyView(bool bFullRefresh) const
```

Передаёт управление RefreshHierarchyWidgetDelegate.ExecuteIfBound с аргументами bFullRefresh. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает RefreshHierarchyWidgetDelegate.ExecuteIfBound(bFullRefresh)
```

<a id="sym-1023448"></a>

## UDataHierarchyViewModelBase::RefreshSectionsView

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 687 · function

```
void UDataHierarchyViewModelBase::RefreshSectionsView() const
```

Передаёт управление RefreshSectionsViewDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает RefreshSectionsViewDelegate.ExecuteIfBound()
```

<a id="sym-1023449"></a>

## UDataHierarchyViewModelBase::PostUndo

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 692 · function

```
void UDataHierarchyViewModelBase::PostUndo(bool bSuccess)
```

Передаёт управление ForceFullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает ForceFullRefresh()
```

<a id="sym-1023450"></a>

## UDataHierarchyViewModelBase::PostRedo

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 697 · function

```
void UDataHierarchyViewModelBase::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает PostUndo(bSuccess)
```

<a id="sym-1023451"></a>

## UDataHierarchyViewModelBase::MatchesContext

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 702 · function

```
bool UDataHierarchyViewModelBase::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 702–713

```
704 Перебор — for(const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectContext : TransactionObjectContexts)
706   Если (TransactionObjectContext.Key->IsA<UHierarchyElement>())
708     Возвращает true
712 Возвращает false
```

<a id="sym-1023452"></a>

## UDataHierarchyViewModelBase::FilterForHierarchySection

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 715 · function

```
bool UDataHierarchyViewModelBase::FilterForHierarchySection(TSharedPtr<const FHierarchyElementViewModel> ViewModel) const
```

AST · строки 715–731

```
717 Если (ActiveHierarchySectionViewModel.IsValid())
720   Если (ActiveHierarchySectionViewModel.Pin()->IsAllSection())
722     Возвращает true
726   Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = ViewModel->GetData()->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
727   Возвращает ActiveHierarchySectionViewModel.Pin()->GetSectionData() == SectionAssociation.Section
730 Возвращает true
```

<a id="sym-1023453"></a>

## UDataHierarchyViewModelBase::ToolMenuRequestRename

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 733 · function

```
void UDataHierarchyViewModelBase::ToolMenuRequestRename(const FToolMenuContext & Context) const
```

AST · строки 733–740

```
735 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
736 Если (HierarchyMenuContext->MenuHierarchyElements.Num() == 1)
738   Вызывает HierarchyMenuContext->MenuHierarchyElements[0]->RequestRename()
```

<a id="sym-1023454"></a>

## UDataHierarchyViewModelBase::ToolMenuCanRequestRename

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 742 · function

```
bool UDataHierarchyViewModelBase::ToolMenuCanRequestRename(const FToolMenuContext & Context) const
```

AST · строки 742–751

```
744 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
745 Если (HierarchyMenuContext->MenuHierarchyElements.Num() == 1)
747   Возвращает HierarchyMenuContext->MenuHierarchyElements[0]->CanRename()
750 Возвращает false
```

<a id="sym-1023455"></a>

## UDataHierarchyViewModelBase::ToolMenuDelete

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 753 · function

```
void UDataHierarchyViewModelBase::ToolMenuDelete(const FToolMenuContext & Context)
```

AST · строки 753–757

```
755 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
756 Вызывает DeleteElements(HierarchyMenuContext->MenuHierarchyElements)
```

<a id="sym-1023456"></a>

## UDataHierarchyViewModelBase::ToolMenuCanDelete

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 759 · function

```
bool UDataHierarchyViewModelBase::ToolMenuCanDelete(const FToolMenuContext & Context) const
```

AST · строки 759–772

```
761 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
763 Перебор — for(TSharedPtr<FHierarchyElementViewModel> MenuHierarchyElement : HierarchyMenuContext->MenuHierarchyElements)
765   Если (MenuHierarchyElement->CanDelete() == false)
767     Возвращает false
771 Возвращает HierarchyMenuContext->MenuHierarchyElements.Num() > 0
```

<a id="sym-1023457"></a>

## UDataHierarchyViewModelBase::ToolMenuNavigateTo

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 774 · function

```
void UDataHierarchyViewModelBase::ToolMenuNavigateTo(const FToolMenuContext & Context) const
```

AST · строки 774–785

```
776 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
778 Если (HierarchyMenuContext->MenuHierarchyElements.Num() == 1)
780   Если (TSharedPtr<FHierarchyElementViewModel> MatchingViewModelInHierarchy = GetHierarchyRootViewModel()->FindViewModelForChild(HierarchyMenuContext->MenuHierarchyElements[0]->GetData()->GetPersistentIdentity(), true))
782     Вызывает NavigateToElementInHierarchy(MatchingViewModelInHierarchy.ToSharedRef())
```

<a id="sym-1023458"></a>

## UDataHierarchyViewModelBase::ToolMenuCanNavigateTo

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 787 · function

```
bool UDataHierarchyViewModelBase::ToolMenuCanNavigateTo(const FToolMenuContext & Context) const
```

AST · строки 787–808

```
789 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = Context.FindContext<UHierarchyMenuContext>();
791 Если (HierarchyMenuContext->MenuHierarchyElements.Num() != 1)
793   Возвращает false
796 Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = HierarchyMenuContext->MenuHierarchyElements[0];
797 Если (ViewModel->IsForHierarchy())
799   Возвращает false
802 Если (TSharedPtr<FHierarchyElementViewModel> MatchingViewModelInHierarchy = GetHierarchyRootViewModel()->FindViewModelForChild(ViewModel->GetData()->GetPersistentIdentity(), true))
804   Возвращает MatchingViewModelInHierarchy.IsValid()
807 Возвращает false
```

<a id="sym-1023459"></a>

## UDataHierarchyViewModelBase::GetHierarchyItems

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 810 · function

```
const TArray<TSharedPtr<FHierarchyElementViewModel>> & UDataHierarchyViewModelBase::GetHierarchyItems() const
```

Возвращает результат HierarchyRootViewModel->GetFilteredChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 810–813

```
812 Возвращает HierarchyRootViewModel->GetFilteredChildren()
```

<a id="sym-1023460"></a>

## UDataHierarchyViewModelBase::GetContextMenuName

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 815 · function

```
FName UDataHierarchyViewModelBase::GetContextMenuName() const
```

AST · строки 815–818

```
817 Возвращает FName(FString(TEXT("HierarchyEditor.") + GetClass()->GetName()))
```

<a id="sym-1023461"></a>

## UDataHierarchyViewModelBase::CreateDragDropOp

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 820 · function

```
TSharedRef<FHierarchyDragDropOp> UDataHierarchyViewModelBase::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

AST · строки 820–825

```
822 Объявляет — TSharedRef<FHierarchyDragDropOp> DragDropOp = MakeShared<FHierarchyDragDropOp>(DragContext);
823 Вызывает DragDropOp->Construct()
824 Возвращает DragDropOp
```

<a id="sym-1023462"></a>

## UDataHierarchyViewModelBase::OnGetChildren

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 827 · function

```
void UDataHierarchyViewModelBase::OnGetChildren(TSharedPtr<FHierarchyElementViewModel> Element,TArray<TSharedPtr<FHierarchyElementViewModel>> & OutChildren) const
```

AST · строки 827–830

```
829 Вызывает OutChildren.Append(Element->GetFilteredChildren())
```

<a id="sym-1023463"></a>

## UDataHierarchyViewModelBase::SetActiveHierarchySection

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 832 · function

```
void UDataHierarchyViewModelBase::SetActiveHierarchySection(TSharedPtr<FHierarchySectionViewModel> Section)
```

AST · строки 832–837

```
834 Записывает в ActiveHierarchySectionViewModel значение Section
835 Вызывает RefreshHierarchyView(true)
836 Вызывает OnHierarchySectionActivatedDelegate.ExecuteIfBound(Section)
```

<a id="sym-1023464"></a>

## UDataHierarchyViewModelBase::GetActiveHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 839 · function

```
TSharedPtr<FHierarchySectionViewModel> UDataHierarchyViewModelBase::GetActiveHierarchySectionViewModel() const
```

Возвращает результат ActiveHierarchySectionViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает ActiveHierarchySectionViewModel.Pin()
```

<a id="sym-1023465"></a>

## UDataHierarchyViewModelBase::GetActiveHierarchySectionData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 844 · function

```
const UHierarchySection * UDataHierarchyViewModelBase::GetActiveHierarchySectionData() const
```

AST · строки 844–847

```
846 Возвращает ActiveHierarchySectionViewModel.IsValid() ? ActiveHierarchySectionViewModel.Pin()->GetSectionData() : nullptr
```

<a id="sym-1023466"></a>

## UDataHierarchyViewModelBase::IsHierarchySectionActive

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 849 · function

```
bool UDataHierarchyViewModelBase::IsHierarchySectionActive(const UHierarchySection * Section) const
```

AST · строки 849–852

```
851 Возвращает ActiveHierarchySectionViewModel.IsValid() ? ActiveHierarchySectionViewModel.Pin()->GetSectionData() == Section : false
```

<a id="sym-1023467"></a>

## UDataHierarchyViewModelBase::OnElementToStringDebug

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 854 · function

```
FString UDataHierarchyViewModelBase::OnElementToStringDebug(TSharedPtr<FHierarchyElementViewModel> ElementViewModel) const
```

Возвращает результат ElementViewModel->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает ElementViewModel->ToString()
```

<a id="sym-1023468"></a>

## FHierarchyElementViewModel::~FHierarchyElementViewModel

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 859 · function

```
FHierarchyElementViewModel::~FHierarchyElementViewModel()
```

AST · строки 859–863

```
861 Вызывает Children.Empty()
862 Вызывает FilteredChildren.Empty()
```

<a id="sym-1023469"></a>

## FHierarchyElementViewModel::AddChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 865 · function

```
TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::AddChild(TSubclassOf<UHierarchyElement> NewChildClass,int32 InsertIndex,FHierarchyElementIdentity ChildIdentity)
```

AST · строки 865–882

```
867 Объявляет — UHierarchyElement* NewChild = GetDataMutable()->AddChild<UHierarchyElement>(NewChildClass, InsertIndex);
868 Вызывает NewChild->SetFlags(RF_Transactional)
869 Вызывает NewChild->SetIdentity(ChildIdentity)
870 Вызывает NewChild->Modify()
872 Вызывает SyncViewModelsToData()
874 Объявляет — TSharedPtr<FHierarchyElementViewModel> ElementViewModel = FindViewModelForChild(NewChild);
875 Вызывает ensureMsgf(ElementViewModel.IsValid(), TEXT("Invalid view model detected after syncing view models to data."))
877 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsAdded> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsAdded>::Make();
878 Вызывает Payload.GetMutable<FHierarchyChangedPayload_ElementsAdded>().AddedElementViewModels.Add(ElementViewModel)
879 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
881 Возвращает ElementViewModel
```

<a id="sym-1023470"></a>

## FHierarchyElementViewModel::Tick

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 884 · function

```
void FHierarchyElementViewModel::Tick(float DeltaTime)
```

AST · строки 884–890

```
886 Если (bRenamePending)
888   Вызывает RequestRename()
```

<a id="sym-1023471"></a>

## FHierarchyElementViewModel::GetStatId

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 892 · function

```
TStatId FHierarchyElementViewModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FHierarchyElementViewModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FHierarchyElementViewModel, STATGROUP_Tickables)
```

<a id="sym-1023472"></a>

## FHierarchyElementViewModel::RefreshChildrenData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 897 · function

```
void FHierarchyElementViewModel::RefreshChildrenData()
```

AST · строки 897–921

```
899 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> TmpChildren = Children;
900 Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : TmpChildren)
902   Если (Child->RepresentsExternalData() && Child->DoesExternalDataStillExist(HierarchyViewModel->GetRefreshContext()) == false)
904     Вызывает UE_LOGFMT(LogDataHierarchyEditor, Verbose, "Hierarchy Element {ElementName} no longer has valid external data. Deleting.", Child->ToString())
905     Вызывает Child->Delete()
910 Вызывает SortChildrenData()
912 Вызывает RefreshChildrenDataInternal()
917 Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : Children)
919   Вызывает Child->RefreshChildrenData()
```

<a id="sym-1023473"></a>

## FHierarchyElementViewModel::SyncViewModelsToData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 923 · function

```
void FHierarchyElementViewModel::SyncViewModelsToData()
```

AST · строки 923–990

```
929 Если (bIsSyncInProgress)
931   Вызывает UE_LOGFMT(LogDataHierarchyEditor, Warning, "Re-entrant SyncViewModelsToData call on element {ElementName} skipped. The outer sync in progress will produce the final state. Did you call SyncViewModelsToData in the middle of another sync (for example from an OnHierarchyChanged listener)? Set LogDataHierarchyEditor to Verbose to dump the callstack and help find the callsite.", ToString())
932   Если (UE_LOG_ACTIVE(LogDataHierarchyEditor, Verbose))
934     Вызывает FDebug::DumpStackTraceToLog(TEXT("Re-entrant SyncViewModelsToData callstack:"), ELogVerbosity::Log)
936   Завершает вызов без значения
938 Объявляет — TGuardValue<bool> SyncGuard(bIsSyncInProgress, true);
941 Вызывает RefreshChildrenData()
945 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> NewChildren;
946 Перебор — for(UHierarchyElement* Child : Element->GetChildren())
948   Объявляет — int32 ViewModelIndex = FindIndexOfChild(Child);
950   Если (ViewModelIndex == INDEX_NONE)
952     Объявляет — TSharedPtr<FHierarchyElementViewModel> ChildViewModel = HierarchyViewModel->CreateViewModelForElement(Child, AsShared());
953     Если (ensure(ChildViewModel.IsValid()))
955       Вызывает ChildViewModel->Initialize()
956       Вызывает ChildViewModel->SyncViewModelsToData()
957       Вызывает NewChildren.Add(ChildViewModel)
961   Иначе
963     Вызывает Children[ViewModelIndex]->SyncViewModelsToData()
964     Вызывает NewChildren.Add(Children[ViewModelIndex])
968 Вызывает Children.Empty()
969 Вызывает Children.Append(NewChildren)
971 Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : Children)
973   Вызывает Child->OnChildRequestedDeletion().BindSP(this, &FHierarchyElementViewModel::DeleteChild)
974   Вызывает Child->GetOnSynced().BindSP(this, &FHierarchyElementViewModel::PropagateOnChildSynced)
978 Вызывает SyncViewModelsToDataInternal()
981 Вызывает Children.Sort([this](const TSharedPtr<FHierarchyElementViewModel>& ItemA, const TSharedPtr<FHierarchyElementViewModel>& ItemB) { return FindIndexOfDataChild(ItemA) < FindIndexOfDataChild(ItemB); })
987 Вызывает GetFilteredChildren()
989 Вызывает OnSyncedDelegate.ExecuteIfBound()
```

<a id="sym-1023474"></a>

## FHierarchyElementViewModel::SyncViewModelsToData::__anon138e97050902

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 982 · function

```
FHierarchyElementViewModel::SyncViewModelsToData::__anon138e97050902(const TSharedPtr<FHierarchyElementViewModel>& ItemA, const TSharedPtr<FHierarchyElementViewModel>& ItemB)
```

Лямбда AST · строки 982–984

```
981 Захват лямбды — [this]
983 Возвращает FindIndexOfDataChild(ItemA) < FindIndexOfDataChild(ItemB)
```

<a id="sym-1023475"></a>

## FHierarchyElementViewModel::GetFilteredChildren

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 992 · function

```
const TArray<TSharedPtr<FHierarchyElementViewModel>> & FHierarchyElementViewModel::GetFilteredChildren() const
```

Границы Ctags · строки 992–1019

```
994 Вызывает FilteredChildren.Empty()
996 Если (CanHaveChildren().bResult)
998   Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : Children)
1000     Объявляет — bool bPassesFilter = true;
1001     Перебор — for(const FOnFilterChild& OnFilterChild : ChildFilters)
1003       Обновляет bPassesFilter операцией &= с OnFilterChild.Execute(Child)
1005       Если (!bPassesFilter)
1007         Выходит из ближайшего цикла или switch — break;
1011     Если (bPassesFilter)
1013       Вызывает FilteredChildren.Add(Child)
1018 Возвращает FilteredChildren
```

<a id="sym-1023476"></a>

## FHierarchyElementViewModel::SortChildrenData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1021 · function

```
void FHierarchyElementViewModel::SortChildrenData()
```

AST · строки 1021–1027

```
1023 Вызывает GetDataMutable()->GetChildrenMutable().StableSort([](const UHierarchyElement& ItemA, const UHierarchyElement& ItemB) { return ItemA.IsA<UHierarchyCategory>() && ItemB.IsA<UHierarchyItem>(); })
```

<a id="sym-1023477"></a>

## FHierarchyElementViewModel::SortChildrenData::__anon138e97050a02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1024 · function

```
FHierarchyElementViewModel::SortChildrenData::__anon138e97050a02(const UHierarchyElement& ItemA, const UHierarchyElement& ItemB)
```

Лямбда AST · строки 1024–1026

```
1023 Захват лямбды — []
1025 Возвращает ItemA.IsA<UHierarchyCategory>() && ItemB.IsA<UHierarchyItem>()
```

<a id="sym-1023478"></a>

## FHierarchyElementViewModel::GetHierarchyDepth

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1029 · function

```
int32 FHierarchyElementViewModel::GetHierarchyDepth() const
```

AST · строки 1029–1037

```
1031 Если (Parent.IsValid())
1033   Возвращает 1 + Parent.Pin()->GetHierarchyDepth()
1036 Возвращает 0
```

<a id="sym-1023479"></a>

## FHierarchyElementViewModel::AddChildFilter

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1039 · function

```
void FHierarchyElementViewModel::AddChildFilter(FOnFilterChild InFilterChild)
```

AST · строки 1039–1045

```
1041 Если (ensure(InFilterChild.IsBound()))
1043   Вызывает ChildFilters.Add(InFilterChild)
```

<a id="sym-1023480"></a>

## FHierarchyElementViewModel::HasParent

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1047 · function

```
bool FHierarchyElementViewModel::HasParent(TSharedPtr<FHierarchyElementViewModel> ParentCandidate,bool bRecursive) const
```

AST · строки 1047–1062

```
1049 Если (Parent.IsValid())
1051   Если (Parent == ParentCandidate)
1053     Возвращает true
1055   Иначе
1055     Если (bRecursive)
1057       Возвращает Parent.Pin()->HasParent(ParentCandidate, bRecursive)
1061 Возвращает false
```

<a id="sym-1023481"></a>

## FHierarchyElementViewModel::DuplicateToThis

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1064 · function

```
TSharedRef<FHierarchyElementViewModel> FHierarchyElementViewModel::DuplicateToThis(TSharedPtr<FHierarchyElementViewModel> ItemToDuplicate,int32 InsertIndex)
```

AST · строки 1064–1085

```
1066 Объявляет — UHierarchyElement* NewItem = Cast<UHierarchyElement>(StaticDuplicateObject(ItemToDuplicate->GetData(), GetDataMutable()));
1067 Если (InsertIndex == INDEX_NONE)
1069   Вызывает GetDataMutable()->GetChildrenMutable().Add(NewItem)
1071 Иначе
1073   Вызывает GetDataMutable()->GetChildrenMutable().Insert(NewItem, InsertIndex)
1076 Вызывает SyncViewModelsToData()
1078 Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = FindViewModelForChild(NewItem);
1080 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsAdded> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsAdded>::Make();
1081 Вызывает Payload.GetMutablePtr<FHierarchyChangedPayload_ElementsAdded>()->AddedElementViewModels.Add(ViewModel)
1082 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
1084 Возвращает ViewModel.ToSharedRef()
```

<a id="sym-1023482"></a>

## FHierarchyElementViewModel::ReparentToThis

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1087 · function

```
TSharedRef<FHierarchyElementViewModel> FHierarchyElementViewModel::ReparentToThis(TSharedPtr<FHierarchyElementViewModel> ItemToMove,int32 InsertIndex)
```

AST · строки 1087–1110

```
1089 Объявляет — UHierarchyElement* NewItem = Cast<UHierarchyElement>(StaticDuplicateObject(ItemToMove->GetData(), GetDataMutable()));
1090 Если (InsertIndex == INDEX_NONE)
1092   Вызывает GetDataMutable()->GetChildrenMutable().Add(NewItem)
1094 Иначе
1096   Вызывает GetDataMutable()->GetChildrenMutable().Insert(NewItem, InsertIndex)
1099 Вызывает ItemToMove->Delete()
1101 Вызывает SyncViewModelsToData()
1103 Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = FindViewModelForChild(NewItem);
1105 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsMoved> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsMoved>::Make();
1106 Вызывает Payload.GetMutablePtr<FHierarchyChangedPayload_ElementsMoved>()->MovedElementViewModels.Add(ViewModel)
1107 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
1109 Возвращает ViewModel.ToSharedRef()
```

<a id="sym-1023483"></a>

## FHierarchyElementViewModel::FindViewModelForChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1112 · function

```
TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForChild(const UHierarchyElement * Child,bool bSearchRecursively) const
```

AST · строки 1112–1134

```
1114 Объявляет — int32 Index = FindIndexOfChild(Child);
1115 Если (Index != INDEX_NONE)
1117   Возвращает Children[Index]
1120 Если (bSearchRecursively)
1122   Перебор — for(TSharedPtr<FHierarchyElementViewModel> ChildViewModel : Children)
1124     Объявляет — TSharedPtr<FHierarchyElementViewModel> FoundViewModel = ChildViewModel->FindViewModelForChild(Child, bSearchRecursively);
1126     Если (FoundViewModel.IsValid())
1128       Возвращает FoundViewModel
1133 Возвращает nullptr
```

<a id="sym-1023484"></a>

## FHierarchyElementViewModel::FindViewModelForChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1136 · function

```
TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForChild(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively) const
```

AST · строки 1136–1160

```
1138 Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : Children)
1140   Если (Child->GetData()->GetPersistentIdentity() == ChildIdentity)
1142     Возвращает Child
1146 Если (bSearchRecursively)
1148   Перебор — for(TSharedPtr<FHierarchyElementViewModel> ChildViewModel : Children)
1150     Объявляет — TSharedPtr<FHierarchyElementViewModel> FoundViewModel = ChildViewModel->FindViewModelForChild(ChildIdentity, bSearchRecursively);
1152     Если (FoundViewModel.IsValid())
1154       Возвращает FoundViewModel
1159 Возвращает nullptr
```

<a id="sym-1023485"></a>

## FHierarchyElementViewModel::FindViewModelForObject

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1162 · function

```
TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForObject(const UObject * Object,bool bSearchRecursively) const
```

AST · строки 1162–1196

```
1165 Если (Object->IsA<UHierarchyElement>())
1167   Возвращает FindViewModelForChild(Cast<UHierarchyElement>(Object), bSearchRecursively)
1171 Перебор — for (TSharedPtr<FHierarchyElementViewModel> ChildViewModel : Children)
1173   Если (UObject* ObjectForEditing = ChildViewModel->GetObjectForEditing())
1175     Если (ObjectForEditing == Object)
1177       Возвращает ChildViewModel
1182 Если (bSearchRecursively)
1184   Перебор — for(TSharedPtr<FHierarchyElementViewModel> ChildViewModel : Children)
1186     Объявляет — TSharedPtr<FHierarchyElementViewModel> FoundViewModel = ChildViewModel->FindViewModelForObject(Object, bSearchRecursively);
1188     Если (FoundViewModel.IsValid())
1190       Возвращает FoundViewModel
1195 Возвращает nullptr
```

<a id="sym-1023486"></a>

## FHierarchyElementViewModel::FindIndexOfChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1198 · function

```
int32 FHierarchyElementViewModel::FindIndexOfChild(const UHierarchyElement * Child) const
```

AST · строки 1198–1204

```
1200 Возвращает Children.FindLastByPredicate([Child](TSharedPtr<FHierarchyElementViewModel> Item) { return Item->GetData() == Child; })
```

<a id="sym-1023487"></a>

## FHierarchyElementViewModel::FindIndexOfChild::__anon138e97050b02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1201 · function

```
FHierarchyElementViewModel::FindIndexOfChild::__anon138e97050b02(TSharedPtr<FHierarchyElementViewModel> Item)
```

Лямбда AST · строки 1201–1203

```
1200 Захват лямбды — [Child]
1202 Возвращает Item->GetData() == Child
```

<a id="sym-1023488"></a>

## FHierarchyElementViewModel::FindIndexOfDataChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1206 · function

```
int32 FHierarchyElementViewModel::FindIndexOfDataChild(TSharedPtr<const FHierarchyElementViewModel> Child) const
```

AST · строки 1206–1209

```
1208 Возвращает GetData()->GetChildren().IndexOfByKey(Child->GetData())
```

<a id="sym-1023489"></a>

## FHierarchyElementViewModel::FindIndexOfDataChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1211 · function

```
int32 FHierarchyElementViewModel::FindIndexOfDataChild(const UHierarchyElement * Child) const
```

AST · строки 1211–1214

```
1213 Возвращает GetData()->GetChildren().IndexOfByKey(Child)
```

<a id="sym-1023490"></a>

## FHierarchyElementViewModel::Delete

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1216 · function

```
void FHierarchyElementViewModel::Delete()
```

AST · строки 1216–1219

```
1218 Вызывает OnChildRequestedDeletionDelegate.Execute(AsShared())
```

<a id="sym-1023491"></a>

## FHierarchyElementViewModel::DeleteChild

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1221 · function

```
void FHierarchyElementViewModel::DeleteChild(TSharedPtr<FHierarchyElementViewModel> Child)
```

AST · строки 1221–1231

```
1223 Вызывает ensure(Child->GetParent().Pin() == AsShared())
1224 Вызывает GetDataMutable()->Modify()
1225 Вызывает GetDataMutable()->GetChildrenMutable().Remove(Child->GetDataMutable())
1226 Вызывает Children.Remove(Child)
1228 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted>::Make();
1229 Вызывает Payload.GetMutable<FHierarchyChangedPayload_ElementsDeleted>().DeletedElementViewModels.Add(Child)
1230 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
```

<a id="sym-1023492"></a>

## FHierarchyElementViewModel::OnCanRowAcceptDrop

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1233 · function

```
TOptional<EItemDropZone> FHierarchyElementViewModel::OnCanRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FHierarchyElementViewModel> Item)
```

AST · строки 1233–1313

```
1235 Если (TSharedPtr<FHierarchyDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
1237   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = DragDropOp->GetDragContext().GetTopLevelEntries();
1240   Если (TopLevelEntries.Num() == 1)
1242     Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedElement = TopLevelEntries[0].Element.Pin();
1243     Если (!DraggedElement.IsValid())
1245       Возвращает TOptional<EItemDropZone>()
1248     Объявляет — FResultWithUserFeedback Result = CanDropOn(DraggedElement, ItemDropZone);
1249     Если (Result.UserFeedback.IsSet())
1251       Вызывает DragDropOp->SetDescription(Result.UserFeedback.GetValue())
1254     Возвращает Result.bResult ? TOptional<EItemDropZone>(ItemDropZone) : TOptional<EItemDropZone>()
1258   Если (TopLevelEntries.Num() > 1)
1260     Объявляет — int32 SuccessCount = 0;
1261     Объявляет — int32 TotalCount = 0;
1262     Объявляет — FText RejectionMessage;
1263     Перебор — for (const FDraggedElementEntry& Entry : TopLevelEntries)
1265       Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedElement = Entry.Element.Pin();
1266       Если (!DraggedElement.IsValid())
1268         Переходит к следующей итерации — continue;
1271       Операция — ++TotalCount
1272       Объявляет — FResultWithUserFeedback Result = CanDropOn(DraggedElement, ItemDropZone);
1273       Если (Result.bResult)
1275         Операция — ++SuccessCount
1277       Иначе
1277         Если (RejectionMessage.IsEmpty() && Result.UserFeedback.IsSet())
1279           Записывает в RejectionMessage значение Result.UserFeedback.GetValue()
1283     Если (SuccessCount == 0)
1285       Если (RejectionMessage.IsEmpty() == false)
1287         Вызывает DragDropOp->SetDescription(RejectionMessage)
1289       Возвращает TOptional<EItemDropZone>()
1292     Объявляет — const bool bAddingItems = TopLevelEntries[0].Element.IsValid() && (TopLevelEntries[0].Element.Pin()->IsForHierarchy() == false);
1293     Объявляет — const FText TargetText = this->ToStringAsText();
1294     Объявляет — FText MultiDropDescription;
1295     Если (SuccessCount == TotalCount)
1297       Объявляет — const FText FormatText = bAddingItems ? LOCTEXT("MultiDropAdd", "Add {0} items to {1}") : LOCTEXT("MultiDropMove", "Move {0} items to {1}");
1298       Записывает в MultiDropDescription значение FText::Format(FormatText, TotalCount, TargetText)
1300     Иначе
1302       Объявляет — const FText FormatText = bAddingItems ? LOCTEXT("MultiDropAddPartial", "Add {0} of {1} items to {2}") : LOCTEXT("MultiDropMovePartial", "Move {0} of {1} items to {2}");
1303       Записывает в MultiDropDescription значение FText::Format(FormatText, SuccessCount, TotalCount, TargetText)
1306     Вызывает DragDropOp->SetDescription(MultiDropDescription)
1308     Возвращает ItemDropZone
1312 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1023493"></a>

## FHierarchyElementViewModel::OnDroppedOnRow

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1315 · function

```
FReply FHierarchyElementViewModel::OnDroppedOnRow(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FHierarchyElementViewModel> Item)
```

AST · строки 1315–1337

```
1317 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
1319   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
1321   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_MultiDrop", "Dropped items in the hierarchy"));
1322   Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
1324   Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
1326     Объявляет — TSharedPtr<FHierarchyElementViewModel> DroppedElement = Entry.Element.Pin();
1327     Если (DroppedElement.IsValid() && CanDropOn(DroppedElement, ItemDropZone).bResult)
1329       Вызывает OnDroppedOn(DroppedElement, ItemDropZone)
1333   Возвращает FReply::Handled()
1336 Возвращает FReply::Unhandled()
```

<a id="sym-1023494"></a>

## FHierarchyElementViewModel::OnRowDragLeave

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1339 · function

```
void FHierarchyElementViewModel::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1339–1345

```
1341 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
1343   Вызывает HierarchyDragDropOp->SetDescription(FText::GetEmpty())
```

<a id="sym-1023495"></a>

## FHierarchyElementViewModel::CanDrag

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1347 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyElementViewModel::CanDrag()
```

AST · строки 1347–1356

```
1349 Объявляет — FResultWithUserFeedback Results = IsEditableByUser();
1350 Если (Results.bResult == false)
1352   Возвращает Results
1355 Возвращает CanDragInternal()
```

<a id="sym-1023496"></a>

## FHierarchyElementViewModel::Rename

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1358 · function

```
void FHierarchyElementViewModel::Rename(FName NewName)
```

AST · строки 1358–1370

```
1360 Объявляет — FName OldName = FName(ToString());
1362 Вызывает RenameInternal(NewName)
1364 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementNameChanged> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementNameChanged>::Make();
1365 Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementNameChanged>().ElementViewModel значение AsShared()
1366 Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementNameChanged>().OldName значение OldName
1367 Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementNameChanged>().NewName значение NewName
1369 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
```

<a id="sym-1023497"></a>

## FHierarchyElementViewModel::IsExpandedByDefault

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1372 · function

```
bool FHierarchyElementViewModel::IsExpandedByDefault() const
```

Возвращает результат IsExpandedByDefaultInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1376

```
1375 Возвращает IsExpandedByDefaultInternal()
```

<a id="sym-1023498"></a>

## FHierarchyElementViewModel::CanDropOn

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1378 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyElementViewModel::CanDropOn(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 1378–1467

```
1380 Объявляет — TOptional<FResultWithUserFeedback> CanDropOnOverrideResult = CanDropOnOverride(DraggedElement, ItemDropZone);
1381 Если (CanDropOnOverrideResult.IsSet())
1383   Возвращает CanDropOnOverrideResult.GetValue()
1388 Объявляет — FResultWithUserFeedback Results = IsEditableByUser();
1389 Если (Results.bResult == false)
1391   Если (Results.UserFeedback.IsSet() == false)
1393     Записывает в Results.UserFeedback значение FText::FormatOrdered(FDefaultUserFeedback::UneditableTarget, this->ToStringAsText())
1396   Возвращает Results
1401 Если (DraggedElement->GetData() == GetData())
1403   Возвращает false
1407 Если (DraggedElement->HasParent(AsShared(), false) && ItemDropZone == EItemDropZone::OntoItem)
1409   Возвращает false
1413 Если (HasParent(DraggedElement, true))
1415   Возвращает false
1419 Если (ItemDropZone == EItemDropZone::OntoItem)
1421   Объявляет — FResultWithUserFeedback Results = CanContain(DraggedElement->GetData()->GetClass());
1422   Если (Results.bResult == false)
1424     Если (Results.UserFeedback.IsSet() == false)
1426       Записывает в Results.UserFeedback значение FText::FormatOrdered(FDefaultUserFeedback::TargetCantContainType, GetData()->GetClass()->GetDisplayNameText(), DraggedElement->GetData()->GetClass()->GetDisplayNameText())
1430     Возвращает Results
1433 Иначе
1435   Если (Parent.IsValid())
1437     Объявляет — FResultWithUserFeedback Results = Parent.Pin()->CanContain(DraggedElement->GetData()->GetClass());
1438     Если (Results.bResult == false)
1440       Если (Results.UserFeedback.IsSet() == false)
1442         Записывает в Results.UserFeedback значение FText::FormatOrdered(FDefaultUserFeedback::TargetCantContainType, GetData()->GetClass()->GetDisplayNameText(), Parent.Pin()->GetData()->GetClass()->GetDisplayNameText())
1446       Возвращает Results
1452 Объявляет — FResultWithUserFeedback Results = CanDropOnInternal(DraggedElement, ItemDropZone);
1454 Если (Results.bResult && Results.UserFeedback.IsSet() == false)
1456   Если (DraggedElement->IsForHierarchy() == false)
1458     Записывает в Results.UserFeedback значение FText::FormatOrdered(FDefaultUserFeedback::AddElementFromSourceToHierarchy, DraggedElement->ToStringAsText(), this->ToStringAsText())
1460   Иначе
1462     Записывает в Results.UserFeedback значение FText::FormatOrdered(FDefaultUserFeedback::MoveElementWithinHierarchy, DraggedElement->ToStringAsText(), this->ToStringAsText())
1466 Возвращает Results
```

<a id="sym-1023499"></a>

## FHierarchyElementViewModel::OnDroppedOn

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1469 · function

```
void FHierarchyElementViewModel::OnDroppedOn(TSharedPtr<FHierarchyElementViewModel> DroppedItem,EItemDropZone ItemDropZone)
```

AST · строки 1469–1538

```
1471 Если (OnDroppedOnOverride(DroppedItem, ItemDropZone).IsSet())
1473   Завершает вызов без значения
1476 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_MovedItem", "Moved an item in the hierarchy"));
1477 Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
1478 Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->PreEditHierarchyStructure()
1482 Объявляет — TSharedPtr<FHierarchyElementViewModel> TargetViewModel;
1483 Объявляет — int32 InsertIndex = INDEX_NONE;
1484 Если (ItemDropZone == EItemDropZone::OntoItem)
1486   Записывает в TargetViewModel значение AsShared()
1487   Записывает в InsertIndex значение INDEX_NONE
1489 Иначе
1491   Если (Parent.IsValid())
1493     Записывает в TargetViewModel значение Parent.Pin()
1494     Объявляет — int32 IndexOfThis = Parent.Pin()->FindIndexOfDataChild(AsShared());
1497     Если (ItemDropZone == EItemDropZone::AboveItem)
1499       Записывает в InsertIndex значение FMath::Max(IndexOfThis, 0)
1502     Иначе
1504       Записывает в InsertIndex значение FMath::Min(IndexOfThis+1, Parent.Pin()->GetChildren().Num())
1509 Объявляет — TSharedPtr<FHierarchyElementViewModel> NewItemViewModel;
1510 Если (ensure(TargetViewModel.IsValid()))
1513   Если (DroppedItem->IsForHierarchy() == false)
1515     Записывает в NewItemViewModel значение TargetViewModel->DuplicateToThis(DroppedItem, InsertIndex)
1518   Иначе
1520     Записывает в NewItemViewModel значение TargetViewModel->ReparentToThis(DroppedItem, InsertIndex)
1524 Если (NewItemViewModel.IsValid())
1526   Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->PostEditHierarchyStructure()
1527   Вызывает NewItemViewModel->PostAddFixup()
1529   Вызывает TargetViewModel->PostOnDroppedOn(NewItemViewModel)
1531   Вызывает HierarchyViewModel->RefreshHierarchyView()
1532   Вызывает HierarchyViewModel->RefreshSourceView()
1534 Иначе
1536   Вызывает Transaction.Cancel()
```

<a id="sym-1023500"></a>

## FHierarchyElementViewModel::CanContain

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1540 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyElementViewModel::CanContain(TSubclassOf<UHierarchyElement> HierarchyElementType)
```

AST · строки 1540–1562

```
1544 Объявляет — FResultWithUserFeedback Results = IsEditableByUser();
1545 Если (Results.bResult == false)
1547   Возвращает Results
1553 Объявляет — FResultWithUserFeedback Results = CanHaveChildren();
1554 Если (Results.bResult == false)
1556   Возвращает Results
1561 Возвращает CanContainInternal(HierarchyElementType)
```

<a id="sym-1023501"></a>

## FHierarchyElementViewModel::IsExpandedByDefaultInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1564 · function

```
bool FHierarchyElementViewModel::IsExpandedByDefaultInternal() const
```

AST · строки 1564–1568

```
1567 Возвращает GetHierarchyDepth() <= 1
```

<a id="sym-1023502"></a>

## FHierarchyElementViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1570 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyElementViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1570–1573

```
1572 Возвращает true
```

<a id="sym-1023503"></a>

## FHierarchyElementViewModel::PropagateOnChildSynced

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1575 · function

```
void FHierarchyElementViewModel::PropagateOnChildSynced()
```

Передаёт управление OnSyncedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1575–1578

```
1577 Вызывает OnSyncedDelegate.ExecuteIfBound()
```

<a id="sym-1023504"></a>

## FHierarchyRootViewModel::~FHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1580 · function

```
FHierarchyRootViewModel::~FHierarchyRootViewModel()
```

AST · строки 1580–1583

```
1581 Пустое тело функции.
```

<a id="sym-1023505"></a>

## FHierarchyRootViewModel::Initialize

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1585 · function

```
void FHierarchyRootViewModel::Initialize()
```

AST · строки 1585–1588

```
1587 Вызывает GetOnSynced().BindSP(this, &FHierarchyRootViewModel::PropagateOnSynced)
```

<a id="sym-1023506"></a>

## FHierarchyRootViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1590 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyRootViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 1590–1595

```
1593 Объявляет — FResultWithUserFeedback Results(InHierarchyElementType->IsChildOf<UHierarchyItem>() || InHierarchyElementType->IsChildOf<UHierarchyCategory>() || InHierarchyElementType->IsChildOf<UHierarchySection>());
1594 Возвращает Results
```

<a id="sym-1023507"></a>

## FHierarchyRootViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1597 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyRootViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 1597–1623

```
1599 Объявляет — FResultWithUserFeedback Results(true);
1602 Если (DraggedElement->GetData()->IsA<UHierarchySection>() && ItemDropZone == EItemDropZone::OntoItem)
1604   Возвращает false
1608 Если (TSharedPtr<FHierarchySectionViewModel> HierarchySectionViewModel = HierarchyViewModel->GetActiveHierarchySectionViewModel())
1610   Если (HierarchySectionViewModel->IsAllSection() == false && !DraggedElement->GetData()->IsA<UHierarchyCategory>())
1612     Записывает в Results.bResult значение false
1613     Объявляет — FText BaseMessage = LOCTEXT("RootCanOnlyContainCategories", "While section {0} is active, the root only accepts categories. Switch to the All section first.");
1614     Записывает в Results.UserFeedback значение FText::FormatOrdered(BaseMessage, HierarchySectionViewModel->GetSectionNameAsText())
1617 Иначе
1619   Вызывает UE_LOGF(LogDataHierarchyEditor, Warning, "HierarchyViewModel (%ls) has a null section view model", *ToString())
1622 Возвращает Results
```

<a id="sym-1023508"></a>

## FHierarchyRootViewModel::AddSection

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1625 · function

```
TSharedPtr<FHierarchySectionViewModel> FHierarchyRootViewModel::AddSection()
```

AST · строки 1625–1660

```
1627 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("NewSectionAdded", "Added Section"));
1628 Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
1630 Объявляет — TSet<FName> ExistingSectionNames;
1632 Перебор — for(FName& SectionName : GetData<UHierarchyRoot>()->GetSectionNames())
1634   Вызывает ExistingSectionNames.Add(SectionName)
1637 Объявляет — FName NewName = UE::DataHierarchyEditor::GetUniqueName(FName(LOCTEXT("HierarchyEditorDefaultNewSectionName", "Section").ToString()), ExistingSectionNames);
1639 Объявляет — UHierarchySection* NewSection = NewObject<UHierarchySection>(GetDataMutable(), HierarchyViewModel->GetSectionDataClass());
1640 Вызывает GetDataMutable<UHierarchyRoot>()->GetSectionDataMutable().Insert(NewSection, 0)
1641 Вызывает SyncViewModelsToData()
1643 Объявляет — TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModels[0];
1644 Вызывает ensureMsgf(SectionViewModel->GetData() == NewSection, TEXT("The section view model for a new section should always be at index 0 after syncing view models."))
1646 Вызывает SectionViewModel->SetSectionName(NewName)
1647 Вызывает SectionViewModel->GetDataMutable()->Modify()
1649 Вызывает HierarchyViewModel->SetActiveHierarchySection(SectionViewModel)
1651 Вызывает OnSectionAddedDelegate.ExecuteIfBound(SectionViewModel)
1653 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsAdded> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsAdded>::Make();
1654 Вызывает Payload.GetMutable<FHierarchyChangedPayload_ElementsAdded>().AddedElementViewModels.Add(SectionViewModel)
1655 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
1657 Вызывает OnSectionsChangedDelegate.ExecuteIfBound()
1659 Возвращает SectionViewModel
```

<a id="sym-1023509"></a>

## FHierarchyRootViewModel::DeleteSection

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1662 · function

```
void FHierarchyRootViewModel::DeleteSection(TSharedPtr<FHierarchyElementViewModel> InSectionViewModel)
```

AST · строки 1662–1675

```
1664 Объявляет — TSharedPtr<FHierarchySectionViewModel> SectionViewModel = StaticCastSharedPtr<FHierarchySectionViewModel>(InSectionViewModel);
1665 Вызывает GetDataMutable<UHierarchyRoot>()->GetSectionDataMutable().Remove(SectionViewModel->GetDataMutable<UHierarchySection>())
1666 Вызывает SectionViewModels.Remove(SectionViewModel)
1668 Вызывает OnSectionDeletedDelegate.ExecuteIfBound(SectionViewModel)
1670 Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted>::Make();
1671 Вызывает Payload.GetMutable<FHierarchyChangedPayload_ElementsDeleted>().DeletedElementViewModels.Add(SectionViewModel)
1672 Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
1674 Вызывает OnSectionsChangedDelegate.ExecuteIfBound()
```

<a id="sym-1023510"></a>

## FHierarchyRootViewModel::SyncViewModelsToDataInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1677 · function

```
void FHierarchyRootViewModel::SyncViewModelsToDataInternal()
```

AST · строки 1677–1735

```
1679 Объявляет — const UHierarchyRoot* RootData = GetData<UHierarchyRoot>();
1681 Объявляет — TArray<TSharedPtr<FHierarchySectionViewModel>> NewSectionViewModels;
1682 Объявляет — TArray<TSharedPtr<FHierarchySectionViewModel>> SectionViewModelsToDelete;
1684 Перебор — for(TSharedPtr<FHierarchySectionViewModel> SectionViewModel : SectionViewModels)
1686   Если (!RootData->GetSectionData().Contains(SectionViewModel->GetData()))
1688     Вызывает SectionViewModelsToDelete.Add(SectionViewModel)
1692 Перебор — for (TSharedPtr<FHierarchySectionViewModel> SectionViewModel : SectionViewModelsToDelete)
1694   Вызывает SectionViewModel->Delete()
1697 Перебор — for(UHierarchySection* Section : RootData->GetSectionData())
1699   Объявляет — TSharedPtr<FHierarchySectionViewModel>* SectionViewModelPtr = SectionViewModels.FindByPredicate([Section](TSharedPtr<FHierarchySectionViewModel> SectionViewModel) { return SectionViewModel->GetData() == Section; });
1704   Объявляет — TSharedPtr<FHierarchySectionViewModel> SectionViewModel = nullptr;
1706   Если (SectionViewModelPtr)
1708     Записывает в SectionViewModel значение *SectionViewModelPtr
1711   Если (SectionViewModel == nullptr)
1713     Записывает в SectionViewModel значение StaticCastSharedPtr<FHierarchySectionViewModel>(HierarchyViewModel->CreateViewModelForElement(Section, StaticCastSharedRef<FHierarchyRootViewModel>(AsShared())))
1714     Вызывает SectionViewModel->SyncViewModelsToData()
1717   Вызывает NewSectionViewModels.Add(SectionViewModel)
1720 Вызывает SectionViewModels.Empty()
1721 Вызывает SectionViewModels.Append(NewSectionViewModels)
1723 Перебор — for(TSharedPtr<FHierarchySectionViewModel> SectionViewModel : SectionViewModels)
1725   Вызывает SectionViewModel->OnChildRequestedDeletion().BindSP(this, &FHierarchyRootViewModel::DeleteSection)
1728 Вызывает SectionViewModels.Sort([this](const TSharedPtr<FHierarchySectionViewModel>& ItemA, const TSharedPtr<FHierarchySectionViewModel>& ItemB) { return GetDataMutable<UHierarchyRoot>()->GetSectionData().Find(Cast<UHierarchySection>(ItemA->GetDataMutable())) < GetDataMutable<UHierarchyRoot>()->GetSectionData().Find(Cast<UHierarchySection>(ItemB->GetDataMutable())); })
```

<a id="sym-1023511"></a>

## FHierarchyRootViewModel::SyncViewModelsToDataInternal::__anon138e97050c02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1700 · function

```
FHierarchyRootViewModel::SyncViewModelsToDataInternal::__anon138e97050c02(TSharedPtr<FHierarchySectionViewModel> SectionViewModel)
```

Лямбда AST · строки 1700–1702

```
1699 Захват лямбды — [Section]
1701 Возвращает SectionViewModel->GetData() == Section
```

<a id="sym-1023512"></a>

## FHierarchyRootViewModel::SyncViewModelsToDataInternal::__anon138e97050d02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1729 · function

```
FHierarchyRootViewModel::SyncViewModelsToDataInternal::__anon138e97050d02(const TSharedPtr<FHierarchySectionViewModel>& ItemA, const TSharedPtr<FHierarchySectionViewModel>& ItemB)
```

Лямбда AST · строки 1729–1734

```
1728 Захват лямбды — [this]
1730 Возвращает GetDataMutable<UHierarchyRoot>()->GetSectionData().Find(Cast<UHierarchySection>(ItemA->GetDataMutable())) < GetDataMutable<UHierarchyRoot>()->GetSectionData().Find(Cast<UHierarchySection>(ItemB->GetDataMutable()))
```

<a id="sym-1023513"></a>

## FHierarchyRootViewModel::PostOnDroppedOn

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1737 · function

```
void FHierarchyRootViewModel::PostOnDroppedOn(TSharedPtr<FHierarchyElementViewModel> DroppedElementViewModel)
```

AST · строки 1737–1750

```
1740 Если (HierarchyViewModel->GetActiveHierarchySectionViewModel()->IsAllSection())
1742   Вызывает DroppedElementViewModel->GetDataMutable()->DeleteMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>()
1745 Иначе
1747   Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = DroppedElementViewModel->GetDataMutable()->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1748   Записывает в SectionAssociation->Section значение HierarchyViewModel->GetActiveHierarchySectionViewModel()->GetSectionData()
```

<a id="sym-1023514"></a>

## FHierarchyRootViewModel::PropagateOnSynced

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1752 · function

```
void FHierarchyRootViewModel::PropagateOnSynced()
```

Передаёт управление OnSyncPropagatedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1752–1755

```
1754 Вызывает OnSyncPropagatedDelegate.ExecuteIfBound()
```

<a id="sym-1023515"></a>

## FHierarchySectionViewModel::FHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1757 · function

```
FHierarchySectionViewModel::FHierarchySectionViewModel(UHierarchySection * InItem,TSharedRef<FHierarchyRootViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 1757–1760

```
1758 Инициализирует — : FHierarchyElementViewModel(InItem, InParent, InHierarchyViewModel, InParent->IsForHierarchy())
1759 Пустое тело функции.
```

<a id="sym-1023516"></a>

## FHierarchySectionViewModel::GetSectionData

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1762 · function

```
const UHierarchySection * FHierarchySectionViewModel::GetSectionData() const
```

AST · строки 1762–1770

```
1764 Если (IsAllSection())
1766   Возвращает nullptr
1769 Возвращает GetData<UHierarchySection>()
```

<a id="sym-1023517"></a>

## FHierarchySectionViewModel::ToString

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1772 · function

```
FString FHierarchySectionViewModel::ToString() const
```

AST · строки 1772–1775

```
1774 Возвращает GetSectionNameAsText().ToString()
```

<a id="sym-1023518"></a>

## FHierarchySectionViewModel::SetSectionName

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1777 · function

```
void FHierarchySectionViewModel::SetSectionName(FName InSectionName)
```

AST · строки 1777–1780

```
1779 Вызывает Cast<UHierarchySection>(Element)->SetSectionName(InSectionName)
```

<a id="sym-1023519"></a>

## FHierarchySectionViewModel::GetSectionName

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1782 · function

```
FName FHierarchySectionViewModel::GetSectionName() const
```

AST · строки 1782–1790

```
1784 Если (UHierarchySection* Section = Cast<UHierarchySection>(Element))
1786   Возвращает Section->GetSectionName()
1789 Возвращает NAME_None
```

<a id="sym-1023520"></a>

## FHierarchySectionViewModel::SetSectionNameAsText

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1792 · function

```
void FHierarchySectionViewModel::SetSectionNameAsText(const FText & Text)
```

AST · строки 1792–1795

```
1794 Вызывает Cast<UHierarchySection>(Element)->SetSectionNameAsText(Text)
```

<a id="sym-1023521"></a>

## FHierarchySectionViewModel::GetSectionNameAsText

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1797 · function

```
FText FHierarchySectionViewModel::GetSectionNameAsText() const
```

AST · строки 1797–1800

```
1799 Возвращает Cast<UHierarchySection>(Element)->GetSectionNameAsText()
```

<a id="sym-1023522"></a>

## FHierarchySectionViewModel::GetSectionTooltip

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1802 · function

```
FText FHierarchySectionViewModel::GetSectionTooltip() const
```

AST · строки 1802–1805

```
1804 Возвращает Cast<UHierarchySection>(Element)->GetTooltip()
```

<a id="sym-1023523"></a>

## FHierarchySectionViewModel::AllowEditingInDetailsPanel

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1807 · function

```
bool FHierarchySectionViewModel::AllowEditingInDetailsPanel() const
```

AST · строки 1807–1810

```
1809 Возвращает IsForHierarchy() && !IsAllSection()
```

<a id="sym-1023524"></a>

## FHierarchySectionViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1812 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchySectionViewModel::IsEditableByUser()
```

AST · строки 1812–1816

```
1815 Возвращает FResultWithUserFeedback(IsForHierarchy())
```

<a id="sym-1023525"></a>

## FHierarchySectionViewModel::CanDragInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1818 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchySectionViewModel::CanDragInternal()
```

AST · строки 1818–1821

```
1820 Возвращает IsForHierarchy() && !IsAllSection()
```

<a id="sym-1023526"></a>

## FHierarchySectionViewModel::CanRenameInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1823 · function

```
bool FHierarchySectionViewModel::CanRenameInternal()
```

AST · строки 1823–1826

```
1825 Возвращает IsForHierarchy() && !IsAllSection()
```

<a id="sym-1023527"></a>

## FHierarchySectionViewModel::CanDeleteInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1828 · function

```
bool FHierarchySectionViewModel::CanDeleteInternal()
```

AST · строки 1828–1831

```
1830 Возвращает IsForHierarchy() && !IsAllSection()
```

<a id="sym-1023528"></a>

## FHierarchySectionViewModel::OnDroppedOnOverride

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1833 · function

```
TOptional<bool> FHierarchySectionViewModel::OnDroppedOnOverride(TSharedPtr<FHierarchyElementViewModel> DroppedElementViewModel,EItemDropZone ItemDropZone)
```

AST · строки 1833–1912

```
1835 Если (DroppedElementViewModel->GetData()->IsA<UHierarchySection>())
1837   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_OnSectionMoved", "Moved section"));
1838   Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
1840   Объявляет — UHierarchySection* DraggedSectionData = DroppedElementViewModel->GetDataMutable<UHierarchySection>();
1842   Объявляет — int32 IndexOfThis = HierarchyViewModel->GetHierarchyRoot()->GetSectionData().Find(GetDataMutable<UHierarchySection>());
1843   Объявляет — int32 DraggedSectionIndex = HierarchyViewModel->GetHierarchyRoot()->GetSectionData().Find(DraggedSectionData);
1845   Объявляет — TArray<TObjectPtr<UHierarchySection>>& SectionData = HierarchyViewModel->GetHierarchyRoot()->GetSectionDataMutable();
1846   Объявляет — int32 Count = SectionData.Num();
1848   Объявляет — bool bDropSucceeded = false;
1850   Если (ItemDropZone == EItemDropZone::AboveItem)
1852     Вызывает SectionData.RemoveAt(DraggedSectionIndex)
1853     Вызывает SectionData.Insert(DraggedSectionData, FMath::Max(IndexOfThis, 0))
1855     Записывает в bDropSucceeded значение true
1857   Иначе
1857     Если (ItemDropZone == EItemDropZone::BelowItem)
1859       Вызывает SectionData.RemoveAt(DraggedSectionIndex)
1861       Если (IndexOfThis + 1 > SectionData.Num())
1863         Вызывает SectionData.Add(DraggedSectionData)
1865       Иначе
1867         Вызывает SectionData.Insert(DraggedSectionData, FMath::Min(IndexOfThis+1, Count))
1870       Записывает в bDropSucceeded значение true
1873   Если (bDropSucceeded)
1875     Вызывает HierarchyViewModel->ForceFullRefresh()
1876     Вызывает HierarchyViewModel->OnHierarchyChanged(TInstancedStruct<FHierarchyChangedPayload>::Make("Dropped section next to section"))
1879   Возвращает true
1882 Если (UHierarchyElement* DroppedElement = DroppedElementViewModel->GetDataMutable())
1884   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_OnSectionDrop", "Moved element to section"));
1885   Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
1888   Если (IsAllSection())
1890     Вызывает DroppedElement->DeleteMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>()
1893   Иначе
1895     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = DroppedElement->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1896     Записывает в SectionAssociation->Section значение GetSectionData()
1900   Если (DroppedElementViewModel->GetParent() != HierarchyViewModel->GetHierarchyRootViewModel())
1902     Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->ReparentToThis(DroppedElementViewModel)
1905   Вызывает HierarchyViewModel->RefreshHierarchyView()
1906   Вызывает HierarchyViewModel->OnHierarchyChanged(TInstancedStruct<FHierarchyChangedPayload>::Make("Dropped element on section"))
1908   Возвращает true
1911 Возвращает true
```

<a id="sym-1023529"></a>

## FHierarchySectionViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1914 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchySectionViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 1914–1925

```
1917 Если (InHierarchyElementType->IsChildOf<UHierarchyCategory>())
1919   Возвращает true
1922 Объявляет — FResultWithUserFeedback Results(false);
1923 Записывает в Results.UserFeedback значение LOCTEXT("SectionsCanOnlyContainCategoriesFeedback", "Sections can only contain categories.")
1924 Возвращает Results
```

<a id="sym-1023530"></a>

## FHierarchySectionViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1927 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchySectionViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElementViewModel,EItemDropZone ItemDropZone)
```

AST · строки 1927–1995

```
1929 Объявляет — FResultWithUserFeedback Results(false);
1931 Если (IsForHierarchy() == false)
1933   Возвращает false
1936 Если (UHierarchySection* DraggedSection = Cast<UHierarchySection>(DraggedElementViewModel->GetDataMutable()))
1938   Объявляет — TSharedPtr<FHierarchySectionViewModel> DraggedSectionViewModel = StaticCastSharedPtr<FHierarchySectionViewModel>(DraggedElementViewModel);
1939   Объявляет — const bool bSameSection = GetSectionData() == DraggedSectionViewModel->GetSectionData();
1942   Если (ItemDropZone == EItemDropZone::OntoItem)
1944     Записывает в Results.bResult значение false
1945     Возвращает Results
1949   Если (IsAllSection())
1951     Записывает в Results.bResult значение false
1952     Возвращает Results
1955   Объявляет — int32 DraggedSectionIndex = GetHierarchyViewModel()->GetHierarchyRoot()->GetSectionIndex(DraggedSection);
1956   Объявляет — int32 ThisSectionIndex = GetHierarchyViewModel()->GetHierarchyRoot()->GetSectionIndex(GetDataMutable<UHierarchySection>());
1960   Обновляет ThisSectionIndex операцией += с ItemDropZone == EItemDropZone::AboveItem ? -1 : 1
1962   Записывает в Results.bResult значение !bSameSection && DraggedSectionIndex != ThisSectionIndex
1964   Если (Results.bResult)
1966     Если (ItemDropZone != EItemDropZone::OntoItem)
1968       Объявляет — FText Message = LOCTEXT("MoveSectionLeftDragMessage", "Move section {0} here");
1969       Записывает в Message значение FText::FormatOrdered(Message, FText::FromString(DraggedElementViewModel->ToString()))
1970       Записывает в Results.UserFeedback значение Message
1976 Иначе
1978   Если (ItemDropZone == EItemDropZone::OntoItem)
1981     Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = DraggedElementViewModel->GetData()->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
1983     Записывает в Results.bResult значение SectionAssociation.Section != GetSectionData()
1984     Если (Results.bResult == true)
1986       Объявляет — FText Message = LOCTEXT("AssociateElementWithSectionDragMessage", "Associate element {0} with section {1}");
1987       Записывает в Results.UserFeedback значение FText::FormatOrdered(Message, FText::FromString(DraggedElementViewModel->ToString()), GetSectionNameAsText())
1991   Возвращает Results
1994 Возвращает Results
```

<a id="sym-1023531"></a>

## FHierarchySectionViewModel::FinalizeInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 1997 · function

```
void FHierarchySectionViewModel::FinalizeInternal()
```

AST · строки 1997–2003

```
1999 Если (HierarchyViewModel->GetActiveHierarchySectionViewModel() == AsShared())
2001   Вызывает HierarchyViewModel->SetActiveHierarchySection(HierarchyViewModel->GetDefaultHierarchySectionViewModel())
```

<a id="sym-1023532"></a>

## FHierarchyItemViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2005 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyItemViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElement)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2005–2009

```
2008 Возвращает false
```

<a id="sym-1023533"></a>

## FHierarchyItemViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2011 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FHierarchyItemViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 2011–2015

```
2014 Возвращает (GetData()->IsA<UHierarchyItem>() && ItemDropZone != EItemDropZone::OntoItem)
```

<a id="sym-1023534"></a>

## FHierarchyItemViewModel::GetRowStyle

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2017 · function

```
const FTableRowStyle * FHierarchyItemViewModel::GetRowStyle() const
```

AST · строки 2017–2020

```
2019 Возвращает &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")
```

<a id="sym-1023535"></a>

## FHierarchyCategoryViewModel::GetRowStyle

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2022 · function

```
const FTableRowStyle * FHierarchyCategoryViewModel::GetRowStyle() const
```

AST · строки 2022–2025

```
2024 Возвращает &FDataHierarchyEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("HierarchyEditor.Row.Category")
```

<a id="sym-1023536"></a>

## UDataHierarchyViewModelBase::AddCategory

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2027 · function

```
void UDataHierarchyViewModelBase::AddCategory(TSharedPtr<FHierarchyElementViewModel> CategoryParent)
```

AST · строки 2027–2065

```
2030 Если (CategoryParent == nullptr)
2032   Записывает в CategoryParent значение GetHierarchyRootViewModel()
2035 Объявляет — int32 HierarchyDepth = CategoryParent->GetHierarchyDepth();
2036 Если (HierarchyDepth > 15)
2038   Объявляет — FNotificationInfo Info(LOCTEXT("TooManyNestedCategoriesToastText", "We currently only allow a hierarchy depth of 15."));
2039   Записывает в Info.ExpireDuration значение 4.f
2040   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2041   Завершает вызов без значения
2044 Объявляет — FText TransactionText = FText::FormatOrdered(LOCTEXT("Transaction_AddedItem", "Added new {0} to hierarchy"), FText::FromString(GetCategoryDataClass()->GetName()));
2045 Объявляет — FScopedTransaction Transaction(TransactionText);
2046 Вызывает GetHierarchyRoot()->Modify()
2048 Объявляет — UClass* CategoryClass = GetCategoryDataClass();
2050 Объявляет — TSharedPtr<FHierarchyCategoryViewModel> CategoryViewModel = StaticCastSharedPtr<FHierarchyCategoryViewModel>(CategoryParent->AddChild(CategoryClass, INDEX_NONE, UHierarchyCategory::ConstructIdentity()));
2051 Если (ensureMsgf(CategoryViewModel.IsValid(), TEXT("Could not find view model for new category of type '%s'. Please ensure your 'CreateViewModelForData' function creates a view model."), *CategoryClass->GetName()))
2053   Объявляет — TArray<UHierarchyCategory*> SiblingCategories;
2055   Вызывает CategoryViewModel->GetParent().Pin()->GetData()->GetChildrenOfType<UHierarchyCategory>(SiblingCategories)
2057   Объявляет — TSet<FName> CategoryNames;
2058   Перебор — for(const auto& SiblingCategory : SiblingCategories)
2060     Вызывает CategoryNames.Add(SiblingCategory->GetCategoryName())
2063   Вызывает CategoryViewModel->SetCategoryName(UE::DataHierarchyEditor::GetUniqueName(FName("New Category"), CategoryNames))
```

<a id="sym-1023537"></a>

## UDataHierarchyViewModelBase::GenerateDynamicContextMenu

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2067 · function

```
void UDataHierarchyViewModelBase::GenerateDynamicContextMenu(UToolMenu * ToolMenu)
```

AST · строки 2067–2083

```
2069 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = ToolMenu->FindContext<UHierarchyMenuContext>();
2071 Если (HierarchyMenuContext == nullptr || HierarchyMenuContext->HierarchyViewModel.IsValid() == false)
2073   Завершает вызов без значения
2076 Объявляет — UDataHierarchyViewModelBase* HierarchyViewModel = HierarchyMenuContext->HierarchyViewModel.Get();
2077 Вызывает HierarchyViewModel->GenerateDynamicContextMenuInternal(ToolMenu)
2079 Если (HierarchyMenuContext->MenuHierarchyElements.Num() == 1)
2081   Вызывает HierarchyMenuContext->MenuHierarchyElements[0]->AppendDynamicContextMenuForSingleElement(ToolMenu)
```

<a id="sym-1023538"></a>

## UDataHierarchyViewModelBase::GenerateDynamicContextMenuInternal

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2085 · function

```
void UDataHierarchyViewModelBase::GenerateDynamicContextMenuInternal(UToolMenu * DynamicToolMenu)
```

AST · строки 2085–2137

```
2087 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = DynamicToolMenu->FindContext<UHierarchyMenuContext>();
2089 Если (HierarchyMenuContext == nullptr || HierarchyMenuContext->HierarchyViewModel.IsValid() == false)
2091   Завершает вызов без значения
2101 Объявляет — FToolUIAction Action;
2102 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuNavigateTo)
2103 Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanNavigateTo)
2104 Записывает в Action.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanNavigateTo)
2106 Объявляет — TSharedPtr<FUICommandInfo> Command = FDataHierarchyEditorCommands::Get().FindInHierarchy;
2107 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry(Command->GetCommandName(), Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action);
2108 Записывает в MenuEntry.InputBindingLabel значение Command->GetInputText()
2109 Вызывает DynamicToolMenu->AddMenuEntry("Dynamic", MenuEntry)
2114 Объявляет — FToolUIAction Action;
2115 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuRequestRename)
2116 Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanRequestRename)
2117 Записывает в Action.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanRequestRename)
2119 Объявляет — TSharedPtr<FUICommandInfo> Command = FGenericCommands::Get().Rename;
2120 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry(Command->GetCommandName(), Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action);
2121 Записывает в MenuEntry.InputBindingLabel значение Command->GetInputText()
2122 Вызывает DynamicToolMenu->AddMenuEntry("Dynamic", MenuEntry)
2127 Объявляет — FToolUIAction Action;
2128 Записывает в Action.ExecuteAction значение FToolMenuExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuDelete)
2129 Записывает в Action.CanExecuteAction значение FToolMenuCanExecuteAction::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanDelete)
2130 Записывает в Action.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateUObject(this, &UDataHierarchyViewModelBase::ToolMenuCanDelete)
2132 Объявляет — TSharedPtr<FUICommandInfo> Command = FGenericCommands::Get().Delete;
2133 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitMenuEntry(Command->GetCommandName(), Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action);
2134 Записывает в MenuEntry.InputBindingLabel значение Command->GetInputText()
2135 Вызывает DynamicToolMenu->AddMenuEntry("Dynamic", MenuEntry)
```

<a id="sym-1023539"></a>

## UDataHierarchyViewModelBase::AddElementUnderRoot

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2139 · function

```
void UDataHierarchyViewModelBase::AddElementUnderRoot(TSubclassOf<UHierarchyElement> NewChildClass,FHierarchyElementIdentity ChildIdentity)
```

AST · строки 2139–2144

```
2141 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_AddItem", "Add hierarchy item"));
2142 Вызывает HierarchyRoot->Modify()
2143 Вызывает GetHierarchyRootViewModel()->AddChild(NewChildClass, INDEX_NONE, ChildIdentity)
```

<a id="sym-1023540"></a>

## UDataHierarchyViewModelBase::DeleteElementWithIdentity

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2146 · function

```
void UDataHierarchyViewModelBase::DeleteElementWithIdentity(FHierarchyElementIdentity Identity)
```

AST · строки 2146–2193

```
2148 Если (Identity.IsValid() == false)
2150   Завершает вызов без значения
2153 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_DeleteItem", "Deleted hierarchy item"));
2154 Вызывает HierarchyRoot->Modify()
2156 Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModelToDelete;
2158 Если (TSharedPtr<FHierarchyElementViewModel> ViewModel = HierarchyRootViewModel->FindViewModelForChild(Identity, true))
2160   Если (ViewModel->CanDelete())
2162     Записывает в ViewModelToDelete значение ViewModel
2167 Если (!ViewModelToDelete.IsValid())
2169   Перебор — for(TSharedPtr<FHierarchySectionViewModel> SectionViewModel : HierarchyRootViewModel->GetSectionViewModels())
2171     Если (SectionViewModel->GetData()->GetPersistentIdentity() == Identity && SectionViewModel->CanDelete())
2173       Записывает в ViewModelToDelete значение SectionViewModel
2178 Если (ViewModelToDelete.IsValid())
2180   Вызывает ViewModelToDelete->Delete()
2182   Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted>::Make();
2183   Вызывает Payload.GetMutable<FHierarchyChangedPayload_ElementsDeleted>().DeletedElementViewModels.Add(ViewModelToDelete)
2185   Вызывает HierarchyRootViewModel->SyncViewModelsToData()
2187   Вызывает OnHierarchyChanged(Payload)
2189 Иначе
2191   Вызывает Transaction.Cancel()
```

<a id="sym-1023541"></a>

## UDataHierarchyViewModelBase::DeleteElements

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2195 · function

```
void UDataHierarchyViewModelBase::DeleteElements(TArray<TSharedPtr<FHierarchyElementViewModel>> ViewModels)
```

AST · строки 2195–2230

```
2197 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_DeleteHierarchyElements", "Deleted hierarchy elements"));
2198 Вызывает HierarchyRoot->Modify()
2200 Объявляет — bool bAnyItemsDeleted = false;
2202 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> ViewModelsToDelete;
2203 Перебор — for(TSharedPtr<FHierarchyElementViewModel> ViewModel : ViewModels)
2205   Если (ViewModel->CanDelete())
2207     Вызывает ViewModelsToDelete.Add(ViewModel)
2212 Перебор — for (TSharedPtr<FHierarchyElementViewModel> ViewModelToDelete : ViewModelsToDelete)
2214   Вызывает ViewModelToDelete->Delete()
2215   Записывает в bAnyItemsDeleted значение true
2218 Если (bAnyItemsDeleted)
2220   Вызывает HierarchyRootViewModel->SyncViewModelsToData()
2222   Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementsDeleted>::Make();
2223   Записывает в Payload.GetMutablePtr<FHierarchyChangedPayload_ElementsDeleted>()->DeletedElementViewModels значение ViewModelsToDelete
2224   Вызывает OnHierarchyChanged(Payload)
2226 Иначе
2228   Вызывает Transaction.Cancel()
```

<a id="sym-1023542"></a>

## UDataHierarchyViewModelBase::NavigateToElementInHierarchy

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2232 · function

```
void UDataHierarchyViewModelBase::NavigateToElementInHierarchy(const FHierarchyElementIdentity & HierarchyIdentity) const
```

Передаёт управление OnNavigateToElementIdentityInHierarchyRequestedDelegate.ExecuteIfBound с аргументами HierarchyIdentity. Сам вызов записан как отдельная инструкция.

AST · строки 2232–2235

```
2234 Вызывает OnNavigateToElementIdentityInHierarchyRequestedDelegate.ExecuteIfBound(HierarchyIdentity)
```

<a id="sym-1023543"></a>

## UDataHierarchyViewModelBase::NavigateToElementInHierarchy

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2237 · function

```
void UDataHierarchyViewModelBase::NavigateToElementInHierarchy(const TSharedRef<FHierarchyElementViewModel> HierarchyElement) const
```

Передаёт управление OnNavigateToElementInHierarchyRequestedDelegate.ExecuteIfBound с аргументами HierarchyElement. Сам вызов записан как отдельная инструкция.

AST · строки 2237–2240

```
2239 Вызывает OnNavigateToElementInHierarchyRequestedDelegate.ExecuteIfBound(HierarchyElement)
```

<a id="sym-1023544"></a>

## FDataHierarchyDragDropContext::GetTopLevelEntries

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2242 · function

```
TArray<FDraggedElementEntry> FDataHierarchyDragDropContext::GetTopLevelEntries() const
```

AST · строки 2242–2253

```
2244 Объявляет — TArray<FDraggedElementEntry> TopLevel;
2245 Перебор — for(const FDraggedElementEntry& Entry : Entries)
2247   Если (!Entry.bIsContainedInAnotherDraggedElement)
2249     Вызывает TopLevel.Add(Entry)
2252 Возвращает TopLevel
```

<a id="sym-1023545"></a>

## FDataHierarchyDragDropContext::GetTopLevelCount

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2255 · function

```
int32 FDataHierarchyDragDropContext::GetTopLevelCount() const
```

AST · строки 2255–2266

```
2257 Объявляет — int32 Count = 0;
2258 Перебор — for(const FDraggedElementEntry& Entry : Entries)
2260   Если (!Entry.bIsContainedInAnotherDraggedElement)
2262     Операция — Count++
2265 Возвращает Count
```

<a id="sym-1023546"></a>

## FDataHierarchyDragDropContext::~FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2268 · prototype

```
FDataHierarchyDragDropContext::~FDataHierarchyDragDropContext()
```

Явное объявление · строки 2268–2268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023547"></a>

## FDataHierarchyDragDropContext::FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2269 · function

```
FDataHierarchyDragDropContext::FDataHierarchyDragDropContext(const TArray<FDraggedElementEntry> & InEntries)
```

AST · строки 2269–2269

```
2269 Инициализирует — : Entries(InEntries)
2269 Пустое тело функции.
```

<a id="sym-1023548"></a>

## FDataHierarchyDragDropContext::FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2270 · function

```
FDataHierarchyDragDropContext::FDataHierarchyDragDropContext(TArray<FDraggedElementEntry> && InEntries)
```

AST · строки 2270–2270

```
2270 Инициализирует — : Entries(MoveTemp(InEntries))
2270 Пустое тело функции.
```

<a id="sym-1023549"></a>

## FDataHierarchyDragDropContext::GetEntries

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2272 · function

```
const TArray<FDraggedElementEntry> & FDataHierarchyDragDropContext::GetEntries() const
```

Границы Ctags · строки 2272–2272

```
2272 Возвращает Entries
```

<a id="sym-1023550"></a>

## FDataHierarchyDragDropContext::GetPrimaryElement

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2273 · function

```
TWeakPtr<FHierarchyElementViewModel> FDataHierarchyDragDropContext::GetPrimaryElement() const
```

AST · строки 2273–2273

```
2273 Возвращает Entries.Num() > 0 ? Entries[0].Element : nullptr
```

<a id="sym-1023551"></a>

## FDataHierarchyDragDropContext::Num

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2274 · function

```
int32 FDataHierarchyDragDropContext::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2274–2274

```
2274 Возвращает Entries.Num()
```

<a id="sym-1023552"></a>

## FDataHierarchyDragDropContext::IsEmpty

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2275 · function

```
bool FDataHierarchyDragDropContext::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2275

```
2275 Возвращает Entries.IsEmpty()
```

<a id="sym-1023553"></a>

## FHierarchyDragDropOp::FHierarchyDragDropOp

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2277 · function

```
FHierarchyDragDropOp::FHierarchyDragDropOp(const FDataHierarchyDragDropContext & InDragContext)
```

AST · строки 2277–2294

```
2277 Инициализирует — : DragContext(InDragContext)
2279 Объявляет — TWeakPtr<FHierarchyElementViewModel> Primary = DragContext.GetPrimaryElement();
2280 Если (Primary.IsValid())
2282   Объявляет — int32 TopLevelCount = DragContext.GetTopLevelCount();
2283   Объявляет — FText PrimaryLabel = Primary.Pin()->ToStringAsText();
2285   Если (TopLevelCount > 1)
2287     Вызывает SetLabel(FText::Format(NSLOCTEXT("DataHierarchyEditor", "MultiDragLabel", "{0} (+{1})"), PrimaryLabel, TopLevelCount - 1))
2289   Иначе
2291     Вызывает SetLabel(PrimaryLabel)
```

<a id="sym-1023554"></a>

## FHierarchyDragDropOp::GetDefaultDecorator

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2296 · function

```
TSharedPtr<SWidget> FHierarchyDragDropOp::GetDefaultDecorator() const
```

AST · строки 2296–2339

```
2298 Объявляет — TSharedRef<SWidget> CustomDecorator = CreateCustomDecorator();
2300 Объявляет — SVerticalBox::FSlot* CustomSlot;
2301 Объявляет — TSharedPtr<SWidget> Decorator = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(CustomSlot). AutoHeight() + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(STextBlock) .Text(this, &FHierarchyDragDropOp::GetLabel) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText.Important")) .Visibility_Lambda([this, CustomDecorator]() { return GetLabel().IsEmpty() || CustomDecorator != SNullWidget::NullWidget ? EVisibility::Collapsed : EVisibility::Visible; }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(STextBlock) .Text(this, &FHierarchyDragDropOp::GetDescription) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText")) .Visibility_Lambda([this]() { return GetDescription().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ];
2333 Если (CustomDecorator != SNullWidget::NullWidget)
2335   Вызывает CustomSlot->AttachWidget(CustomDecorator)
2338 Возвращает Decorator
```

<a id="sym-1023555"></a>

## FHierarchyDragDropOp::GetDefaultDecorator::__anon138e97050e02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2315 · function

```
FHierarchyDragDropOp::GetDefaultDecorator::__anon138e97050e02()
```

Лямбда AST · строки 2315–2317

```
2314 Захват лямбды — [this, CustomDecorator]
2316 Возвращает GetLabel().IsEmpty() || CustomDecorator != SNullWidget::NullWidget ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023556"></a>

## FHierarchyDragDropOp::GetDefaultDecorator::__anon138e97050f02

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2327 · function

```
FHierarchyDragDropOp::GetDefaultDecorator::__anon138e97050f02()
```

Лямбда AST · строки 2327–2329

```
2326 Захват лямбды — [this]
2328 Возвращает GetDescription().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023557"></a>

## FSectionDragDropOp::CreateCustomDecorator

Source/Editor/DataHierarchyEditor/Private/DataHierarchyViewModelBase.cpp, строка 2341 · function

```
TSharedRef<SWidget> FSectionDragDropOp::CreateCustomDecorator() const
```

AST · строки 2341–2351

```
2343 Возвращает SNew(SCheckBox) .Visibility(EVisibility::HitTestInvisible) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsChecked(ECheckBoxState::Unchecked) [ SNew(SInlineEditableTextBlock) .Text(GetDraggedSection().Pin()->GetSectionNameAsText()) ]
```

<a id="sym-1023558"></a>

## SummonContextMenu

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 37 · function

```
TSharedRef<SWidget> SummonContextMenu(TArray<TSharedPtr<FHierarchyElementViewModel>> MenuHierarchyElements)
```

AST · строки 37–49

```
39 Объявляет — UHierarchyMenuContext* MenuContextObject = NewObject<UHierarchyMenuContext>();
40 Записывает в MenuContextObject->MenuHierarchyElements значение MenuHierarchyElements
41 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = MenuHierarchyElements[0]->GetHierarchyViewModel();
42 Записывает в MenuContextObject->HierarchyViewModel значение ViewModel
44 Объявляет — FToolMenuContext MenuContext(MenuContextObject);
45 Вызывает MenuContext.AppendCommandList(ViewModel->GetCommands())
47 Объявляет — TSharedRef<SWidget> MenuWidget = UToolMenus::Get()->GenerateWidget(ViewModel->GetContextMenuName(), MenuContext);
48 Возвращает MenuWidget
```

<a id="sym-1023559"></a>

## SHierarchyElement::Construct

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 51 · function

```
void SHierarchyElement::Construct(const FArguments & InArgs,TSharedPtr<struct FHierarchyElementViewModel> InViewModel)
```

AST · строки 51–68

```
53 Записывает в ElementViewModelWeak значение InViewModel
55 Вызывает InViewModel->GetOnRequestRename().BindSP(this, &SHierarchyElement::EnterEditingMode)
57 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SHierarchyElement::GetTooltipText))
59 Операция — ChildSlot [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Style(InArgs._Style) .Text(this, &SHierarchyElement::GetElementText) .OnTextCommitted(this, &SHierarchyElement::OnRenameElement) .OnVerifyTextChanged(this, &SHierarchyElement::OnVerifyRename) .IsSelected(InArgs._IsSelected) ]
```

<a id="sym-1023560"></a>

## SHierarchyElement::EnterEditingMode

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 70 · function

```
void SHierarchyElement::EnterEditingMode() const
```

AST · строки 70–76

```
72 Если (ElementViewModelWeak.Pin()->CanRename())
74   Вызывает InlineEditableTextBlock->EnterEditingMode()
```

<a id="sym-1023561"></a>

## SHierarchyElement::OnVerifyRename

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 78 · function

```
bool SHierarchyElement::OnVerifyRename(const FText & NewName,FText & OutTooltip) const
```

AST · строки 78–99

```
80 Объявляет — TArray<TSharedPtr<FHierarchyItemViewModel>> SiblingItemViewModels;
81 Вызывает ElementViewModelWeak.Pin()->GetParent().Pin()->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyItemViewModel>(SiblingItemViewModels)
83 Если (GetElementText().ToString() != NewName.ToString())
85   Объявляет — TSet<FString> ItemNames;
86   Перебор — for(const auto& SiblingItemViewModel : SiblingItemViewModels)
88     Вызывает ItemNames.Add(Cast<UHierarchyElement>(SiblingItemViewModel->GetDataMutable())->ToString())
91   Если (ItemNames.Contains(NewName.ToString()))
93     Записывает в OutTooltip значение LOCTEXT("HierarchyItemCantRename_DuplicateOnLayer", "Another item of the same name already exists!")
94     Возвращает false
98 Возвращает true
```

<a id="sym-1023562"></a>

## SHierarchyElement::GetElementText

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 101 · function

```
FText SHierarchyElement::GetElementText() const
```

AST · строки 101–104

```
103 Возвращает FText::FromString(ElementViewModelWeak.Pin()->ToString())
```

<a id="sym-1023563"></a>

## SHierarchyElement::OnRenameElement

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 106 · function

```
void SHierarchyElement::OnRenameElement(const FText & NewText,ETextCommit::Type) const
```

AST · строки 106–115

```
108 Если (ElementViewModelWeak.IsValid() && ElementViewModelWeak.Pin()->ToStringAsText().EqualTo(NewText) == false)
110   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_Rename_Item", "Renamed hierarchy item"));
111   Вызывает ElementViewModelWeak.Pin()->GetHierarchyViewModel()->GetHierarchyRoot()->Modify()
113   Вызывает ElementViewModelWeak.Pin()->Rename(FName(NewText.ToString()))
```

<a id="sym-1023564"></a>

## SHierarchyElement::GetTooltipText

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 117 · function

```
FText SHierarchyElement::GetTooltipText() const
```

AST · строки 117–128

```
119 Если (ElementViewModelWeak.IsValid())
121   Если (const UHierarchyCategory* Category = Cast<UHierarchyCategory>(ElementViewModelWeak.Pin()->GetData()))
123     Возвращает Category->GetTooltip()
127 Возвращает FText::GetEmpty()
```

<a id="sym-1023565"></a>

## SHierarchySection::Construct

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 130 · function

```
void SHierarchySection::Construct(const FArguments & InArgs,TSharedPtr<FHierarchySectionViewModel> InSection)
```

AST · строки 130–182

```
132 Записывает в SectionViewModelWeak значение InSection
133 Записывает в HierarchyViewModel значение InSection->GetHierarchyViewModel()
135 Записывает в IsSectionActive значение InArgs._IsSectionActive
136 Записывает в OnSectionActivatedDelegate значение InArgs._OnSectionActivated
138 Вызывает InSection->GetOnRequestRename().BindSP(this, &SHierarchySection::TryEnterEditingMode)
140 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SHierarchySection::GetTooltipText))
142 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(CheckBox, SCheckBox) .Visibility(EVisibility::HitTestInvisible) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SHierarchySection::OnSectionCheckChanged) .IsChecked(this, &SHierarchySection::GetSectionCheckState) .Padding(FMargin(8.f, 4.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) .Visibility(this, &SHierarchySection::GetImageVisibility) [ SNew(SImage) .Image(this, &SHierarchySection::GetImageBrush) ] ] + SHorizontalBox::Slot() [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Visibility(EVisibility::HitTestInvisible) .Text(this, &SHierarchySection::GetText) .OnTextCommitted(this, &SHierarchySection::OnRenameSection) .OnVerifyTextChanged(this, &SHierarchySection::OnVerifySectionRename) .IsSelected(this, &SHierarchySection::IsSectionSelected) .IsReadOnly(this, &SHierarchySection::IsSectionReadOnly) ] ] ] ]
```

<a id="sym-1023566"></a>

## SHierarchySection::~SHierarchySection

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 184 · function

```
SHierarchySection::~SHierarchySection()
```

Передаёт управление SectionViewModelWeak.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает SectionViewModelWeak.Reset()
```

<a id="sym-1023567"></a>

## SHierarchySection::TryEnterEditingMode

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 189 · function

```
void SHierarchySection::TryEnterEditingMode() const
```

AST · строки 189–195

```
191 Если (SectionViewModelWeak.IsValid() && SectionViewModelWeak.Pin()->CanRename())
193   Вызывает InlineEditableTextBlock->EnterEditingMode()
```

<a id="sym-1023568"></a>

## SHierarchySection::GetSectionViewModel

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 197 · function

```
TSharedPtr<FHierarchySectionViewModel> SHierarchySection::GetSectionViewModel()
```

Возвращает результат SectionViewModelWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает SectionViewModelWeak.Pin()
```

<a id="sym-1023569"></a>

## SHierarchySection::OnPaint

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 202 · function

```
int32 SHierarchySection::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 202–208

```
204 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
205 Записывает в LayerId значение PaintDropIndicator(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
207 Возвращает LayerId
```

<a id="sym-1023570"></a>

## SHierarchySection::PaintDropIndicator

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 210 · function

```
int32 SHierarchySection::PaintDropIndicator(const FPaintArgs & Args,const FGeometry & Geometry,FSlateRect SlateRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & WidgetStyle,bool bParentEnabled) const
```

AST · строки 210–218

```
212 Если (CurrentItemDropZone.IsSet())
214   Возвращает OnPaintDropIndicator(CurrentItemDropZone.GetValue(), Args, Geometry, SlateRect, OutDrawElements, LayerId, WidgetStyle, bParentEnabled)
217 Возвращает LayerId
```

<a id="sym-1023571"></a>

## SHierarchySection::OnPaintDropIndicator

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 220 · function

```
int32 SHierarchySection::OnPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & Args,const FGeometry & Geometry,FSlateRect SlateRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & WidgetStyle,bool bParentEnabled) const
```

AST · строки 220–242

```
222 Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InItemDropZone);
224 Объявляет — const FVector2f LocalSize(Geometry.GetLocalSize());
225 Объявляет — const FVector2f Pivot(LocalSize * 0.5f);
226 Объявляет — const FVector2f RotatedLocalSize(LocalSize.Y, LocalSize.X);
227 Объявляет — FSlateLayoutTransform RotatedTransform(Pivot - RotatedLocalSize * 0.5f);
229 Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, LayerId++, Geometry.ToPaintGeometry(RotatedLocalSize, RotatedTransform), DropIndicatorBrush, ESlateDrawEffect::None, -UE_HALF_PI, // 90 deg CCW RotatedLocalSize * 0.5f, // Relative center to the flipped FSlateDrawElement::RelativeToElement, DropIndicatorBrush->GetTint(WidgetStyle) * WidgetStyle.GetColorAndOpacityTint() )
241 Возвращает LayerId
```

<a id="sym-1023572"></a>

## SHierarchySection::OnCanAcceptDrop

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 244 · function

```
bool SHierarchySection::OnCanAcceptDrop(TSharedPtr<FDragDropOperation> DragDropOperation,EItemDropZone InItemDropZone) const
```

AST · строки 244–263

```
246 Если (DragDropOperation->IsOfType<FHierarchyDragDropOp>() && SectionViewModelWeak.IsValid())
248   Объявляет — TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = StaticCastSharedPtr<FHierarchyDragDropOp>(DragDropOperation);
249   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
252   Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
254     Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedItem = Entry.Element.Pin();
255     Если (DraggedItem.IsValid() && SectionViewModelWeak.Pin()->CanDropOn(DraggedItem, InItemDropZone).bResult)
257       Возвращает true
262 Возвращает false
```

<a id="sym-1023573"></a>

## SHierarchySection::OnDroppedOn

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 265 · function

```
FReply SHierarchySection::OnDroppedOn(const FGeometry &,const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 265–289

```
267 Записывает в bDraggedOn значение false
268 Вызывает CurrentItemDropZone.Reset()
270 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
272   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
274   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_MultiDropOnSection", "Dropped items on section"));
276   Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
278     Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedItem = Entry.Element.Pin();
279     Если (DraggedItem.IsValid() && SectionViewModelWeak.Pin()->CanDropOn(DraggedItem, DropZone).bResult)
281       Вызывает SectionViewModelWeak.Pin()->OnDroppedOn(DraggedItem, DropZone)
285   Возвращает FReply::Handled()
288 Возвращает FReply::Unhandled()
```

<a id="sym-1023574"></a>

## SHierarchySection::OnMouseButtonDown

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 291 · function

```
FReply SHierarchySection::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 291–305

```
294 Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
296   Возвращает FReply::Handled()
298 Иначе
298   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
300     Вызывает OnSectionActivatedDelegate.ExecuteIfBound(SectionViewModelWeak.Pin())
301     Возвращает FReply::Handled().DetectDrag(AsShared(), EKeys::LeftMouseButton).SetUserFocus(AsShared())
304 Возвращает FReply::Unhandled()
```

<a id="sym-1023575"></a>

## SHierarchySection::OnMouseButtonUp

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 307 · function

```
FReply SHierarchySection::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 307–328

```
309 Если (SectionViewModelWeak.IsValid() && SectionViewModelWeak.Pin()->IsForHierarchy() && SectionViewModelWeak.Pin()->GetData() != nullptr)
311   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
314     Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), SummonContextMenu({GetSectionViewModel()}), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
322     Вызывает OnSectionActivatedDelegate.ExecuteIfBound(SectionViewModelWeak.Pin())
323     Возвращает FReply::Handled()
327 Возвращает FReply::Unhandled()
```

<a id="sym-1023576"></a>

## SHierarchySection::OnDrop

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 330 · function

```
FReply SHierarchySection::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 330–341

```
332 Если (CurrentItemDropZone.IsSet())
334   Если (OnCanAcceptDrop(DragDropEvent.GetOperation(), CurrentItemDropZone.GetValue()))
336     Возвращает OnDroppedOn(MyGeometry, DragDropEvent, CurrentItemDropZone.GetValue())
340 Возвращает FReply::Unhandled()
```

<a id="sym-1023577"></a>

## SHierarchySection::OnDragEnter

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 343 · function

```
void SHierarchySection::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 343–350

```
345 Записывает в bDraggedOn значение true
346 Если (DragDropEvent.GetOperationAs<FHierarchyDragDropOp>() && DragDropEvent.GetOperationAs<FSectionDragDropOp>() == nullptr)
348   Вызывает RegisterActiveTimer(1.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SHierarchySection::ActivateSectionIfDragging))
```

<a id="sym-1023578"></a>

## SHierarchySection::OnDragDetected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 352 · function

```
FReply SHierarchySection::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 352–362

```
354 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && SectionViewModelWeak.Pin()->CanDrag().bResult)
356   Объявляет — TSharedRef<FSectionDragDropOp> SectionDragDropOp = MakeShared<FSectionDragDropOp>(SectionViewModelWeak.Pin());
357   Вызывает SectionDragDropOp->Construct()
358   Возвращает FReply::Handled().BeginDragDrop(SectionDragDropOp)
361 Возвращает FReply::Unhandled()
```

<a id="sym-1023579"></a>

## SHierarchySection::OnDragLeave

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 364 · function

```
void SHierarchySection::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 364–373

```
366 Записывает в bDraggedOn значение false
367 Вызывает CurrentItemDropZone.Reset()
369 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
371   Вызывает HierarchyDragDropOp->SetDescription(FText::GetEmpty())
```

<a id="sym-1023580"></a>

## SHierarchySection::OnDragOver

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 375 · function

```
FReply SHierarchySection::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 375–454

```
377 Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
378 Объявляет — const EItemDropZone ItemHoverZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize());
380 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
382   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
383   Вызывает TopLevelEntries.RemoveAll([](FDraggedElementEntry& Entry) { return !Entry.Element.IsValid(); })
388   Объявляет — const TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModelWeak.Pin();
391   Если (TopLevelEntries.Num() == 1)
393     Объявляет — const TSharedPtr<FHierarchyElementViewModel> DraggedItem = TopLevelEntries[0].Element.Pin();
394     Объявляет — const FHierarchyElementViewModel::FResultWithUserFeedback Result = SectionViewModel->CanDropOn(DraggedItem, ItemHoverZone);
395     Если (Result.bResult)
397       Записывает в CurrentItemDropZone значение ItemHoverZone
399     Иначе
401       Вызывает CurrentItemDropZone.Reset()
403     Вызывает HierarchyDragDropOp->SetDescription(Result.UserFeedback.Get(FText::GetEmpty()))
404     Возвращает FReply::Handled()
408   Если (TopLevelEntries.Num() > 1)
410     Объявляет — int32 ValidCount = 0;
411     Объявляет — FText RejectionMessage;
412     Перебор — for (const FDraggedElementEntry& Entry : TopLevelEntries)
414       Объявляет — const TSharedPtr<FHierarchyElementViewModel> DraggedItem = Entry.Element.Pin();
415       Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback Result = SectionViewModel->CanDropOn(DraggedItem, ItemHoverZone);
416       Если (Result.bResult)
418         Операция — ++ValidCount
420       Иначе
420         Если (RejectionMessage.IsEmpty())
422           Записывает в RejectionMessage значение Result.UserFeedback.Get(FText::GetEmpty())
426     Объявляет — const int32 TotalCount = TopLevelEntries.Num();
427     Если (ValidCount == 0)
429       Вызывает CurrentItemDropZone.Reset()
430       Вызывает HierarchyDragDropOp->SetDescription(RejectionMessage)
432     Иначе
434       Записывает в CurrentItemDropZone значение ItemHoverZone
435       Если (ValidCount == TotalCount)
437         Вызывает HierarchyDragDropOp->SetDescription(FText::Format(LOCTEXT("MultiDropOnSection", "Move {0} items to section {1}"), TotalCount, SectionViewModel->GetSectionNameAsText()))
439       Иначе
441         Вызывает HierarchyDragDropOp->SetDescription(FText::Format(LOCTEXT("MultiDropOnSectionPartial", "Move {0} of {1} items to section {2}"), ValidCount, TotalCount, SectionViewModel->GetSectionNameAsText()))
444     Возвращает FReply::Handled()
448   Вызывает CurrentItemDropZone.Reset()
449   Вызывает HierarchyDragDropOp->SetDescription(FText::GetEmpty())
450   Возвращает FReply::Handled()
453 Возвращает FReply::Unhandled()
```

<a id="sym-1023581"></a>

## SHierarchySection::OnDragOver::__anon0b2a2dde0102

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 384 · function

```
SHierarchySection::OnDragOver::__anon0b2a2dde0102(FDraggedElementEntry& Entry)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает !Entry.Element.IsValid()
```

<a id="sym-1023582"></a>

## SHierarchySection::OnKeyDown

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 456 · function

```
FReply SHierarchySection::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 456–465

```
458 Если (SectionViewModelWeak.IsValid() && InKeyEvent.GetKey() == EKeys::Delete && SectionViewModelWeak.Pin()->CanDelete())
460   Вызывает SectionViewModelWeak.Pin()->Delete()
461   Возвращает FReply::Handled()
464 Возвращает FReply::Unhandled()
```

<a id="sym-1023583"></a>

## SHierarchySection::OnMouseLeave

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 467 · function

```
void SHierarchySection::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление SCompoundWidget::OnMouseLeave с аргументами MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1023584"></a>

## SHierarchySection::TryGetSectionData

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 472 · function

```
UHierarchySection * SHierarchySection::TryGetSectionData() const
```

AST · строки 472–475

```
474 Возвращает Cast<UHierarchySection>(SectionViewModelWeak.Pin()->GetDataMutable())
```

<a id="sym-1023585"></a>

## SHierarchySection::GetImageBrush

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 477 · function

```
const FSlateBrush * SHierarchySection::GetImageBrush() const
```

AST · строки 477–480

```
479 Возвращает (SectionViewModelWeak.IsValid() && SectionViewModelWeak.Pin()->GetSectionImageBrush() != FAppStyle::GetNoBrush()) ? SectionViewModelWeak.Pin()->GetSectionImageBrush() : FAppStyle::GetNoBrush()
```

<a id="sym-1023586"></a>

## SHierarchySection::GetImageVisibility

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 482 · function

```
EVisibility SHierarchySection::GetImageVisibility() const
```

AST · строки 482–485

```
484 Возвращает (SectionViewModelWeak.IsValid() && SectionViewModelWeak.Pin()->GetSectionImageBrush() != FAppStyle::GetNoBrush()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1023587"></a>

## SHierarchySection::GetText

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 487 · function

```
FText SHierarchySection::GetText() const
```

AST · строки 487–490

```
489 Возвращает SectionViewModelWeak.IsValid() ? SectionViewModelWeak.Pin()->GetSectionNameAsText() : FText::GetEmpty()
```

<a id="sym-1023588"></a>

## SHierarchySection::GetTooltipText

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 492 · function

```
FText SHierarchySection::GetTooltipText() const
```

AST · строки 492–495

```
494 Возвращает SectionViewModelWeak.IsValid() ? SectionViewModelWeak.Pin()->GetSectionTooltip() : FText::GetEmpty()
```

<a id="sym-1023589"></a>

## SHierarchySection::OnRenameSection

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 497 · function

```
void SHierarchySection::OnRenameSection(const FText & Text,ETextCommit::Type CommitType) const
```

AST · строки 497–506

```
499 Если (SectionViewModelWeak.IsValid() && SectionViewModelWeak.Pin()->GetSectionNameAsText().EqualTo(Text) == false)
501   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_Rename_Section", "Renamed hierarchy section"));
502   Вызывает HierarchyViewModel->GetHierarchyRoot()->Modify()
504   Вызывает SectionViewModelWeak.Pin()->Rename(FName(Text.ToString()))
```

<a id="sym-1023590"></a>

## SHierarchySection::OnVerifySectionRename

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 508 · function

```
bool SHierarchySection::OnVerifySectionRename(const FText & NewName,FText & OutTooltip) const
```

AST · строки 508–534

```
511 Если (!SectionViewModelWeak.IsValid())
513   Возвращает false
516 Если (SectionViewModelWeak.Pin()->GetSectionName().ToString() != NewName.ToString())
518   Объявляет — TArray<FString> SectionNames;
520   Вызывает SectionNames.Add("All")
521   Перебор — for(auto& Section : HierarchyViewModel->GetHierarchyRootViewModel()->GetSectionViewModels())
523     Вызывает SectionNames.Add(Section->GetSectionName().ToString())
526   Если (SectionNames.Contains(NewName.ToString()))
528     Записывает в OutTooltip значение LOCTEXT("HierarchySectionCantRename_Duplicate", "A section with that name already exists!")
529     Возвращает false
533 Возвращает true
```

<a id="sym-1023591"></a>

## SHierarchySection::IsSectionSelected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 536 · function

```
bool SHierarchySection::IsSectionSelected() const
```

AST · строки 536–539

```
538 Возвращает GetSectionCheckState() == ECheckBoxState::Checked ? true : false
```

<a id="sym-1023592"></a>

## SHierarchySection::IsSectionReadOnly

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 541 · function

```
bool SHierarchySection::IsSectionReadOnly() const
```

AST · строки 541–544

```
543 Возвращает SectionViewModelWeak.IsValid() ? !SectionViewModelWeak.Pin()->CanRename() : true
```

<a id="sym-1023593"></a>

## SHierarchySection::GetSectionCheckState

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 546 · function

```
ECheckBoxState SHierarchySection::GetSectionCheckState() const
```

Возвращает результат IsSectionActive.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает IsSectionActive.Get()
```

<a id="sym-1023594"></a>

## SHierarchySection::OnSectionCheckChanged

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 551 · function

```
void SHierarchySection::OnSectionCheckChanged(ECheckBoxState NewState)
```

AST · строки 551–554

```
553 Вызывает OnSectionActivatedDelegate.ExecuteIfBound(SectionViewModelWeak.Pin())
```

<a id="sym-1023595"></a>

## SHierarchySection::ActivateSectionIfDragging

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 556 · function

```
EActiveTimerReturnType SHierarchySection::ActivateSectionIfDragging(double CurrentTime,float DeltaTime) const
```

AST · строки 556–567

```
558 Если (bDraggedOn && FSlateApplication::Get().GetDragDroppingContent().IsValid() && FSlateApplication::Get().GetDragDroppingContent()->IsOfType<FHierarchyDragDropOp>())
560   Если (IsSectionSelected() == false)
562     Вызывает OnSectionActivatedDelegate.ExecuteIfBound(SectionViewModelWeak.Pin())
566 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1023596"></a>

## SHierarchySection::GetDropIndicatorBrush

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 569 · function

```
const FSlateBrush * SHierarchySection::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

AST · строки 569–578

```
571 Выбор ветви — switch (InItemDropZone)
573   Ветка EItemDropZone::AboveItem
573     Возвращает FDataHierarchyEditorStyle::Get().GetBrush("HierarchyEditor.Drop.Section.Left")
574   Ветка default
575   Ветка EItemDropZone::OntoItem
575     Возвращает FDataHierarchyEditorStyle::Get().GetBrush("HierarchyEditor.Drop.Section.Onto")
576   Ветка EItemDropZone::BelowItem
576     Возвращает FDataHierarchyEditorStyle::Get().GetBrush("HierarchyEditor.Drop.Section.Right")
577 Операция — ;
```

<a id="sym-1023597"></a>

## SHierarchySection::ZoneFromPointerPosition

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 580 · function

```
EItemDropZone SHierarchySection::ZoneFromPointerPosition(UE::Slate::FDeprecateVector2DParameter LocalPointerPos,UE::Slate::FDeprecateVector2DParameter LocalSize)
```

AST · строки 580–598

```
582 Объявляет — const float PointerPos = LocalPointerPos.X;
583 Объявляет — const float Size = LocalSize.X;
585 Объявляет — const float ZoneBoundarySu = FMath::Clamp(Size * 0.25f, 3.0f, 10.0f);
586 Если (PointerPos < ZoneBoundarySu)
588   Возвращает EItemDropZone::AboveItem
590 Иначе
590   Если (PointerPos > Size - ZoneBoundarySu)
592     Возвращает EItemDropZone::BelowItem
594   Иначе
596     Возвращает EItemDropZone::OntoItem
```

<a id="sym-1023598"></a>

## SDataHierarchyEditor::Construct

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 600 · function

```
void SDataHierarchyEditor::Construct(const FArguments & InArgs,TObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 600–944

```
609 Вызывает ensureMsgf(!InHierarchyViewModel->OnRefreshHierarchyView().IsBound(), TEXT("SDataHierarchyEditor::Construct: a widget is already bound to this UDataHierarchyViewModelBase. " "Only one widget can consume a given view model at a time; the prior widget must be destroyed before " "a second is constructed. Summoning code should detect the live widget and reuse it rather than " "constructing a second SDataHierarchyEditor for the same view model."))
615 Записывает в HierarchyViewModel значение InHierarchyViewModel
618 Если (HierarchyViewModel->IsInitialized() == false)
620   Вызывает HierarchyViewModel->Initialize()
623 Если (HierarchyViewModel->SupportsSourcePanel())
625   Вызывает SourceRoot.Reset(NewObject<UHierarchyRoot>(HierarchyViewModel->GetOuterForSourceRoot(), MakeUniqueObjectName(HierarchyViewModel->GetOuterForSourceRoot(), UHierarchyRoot::StaticClass()), RF_Transient))
626   Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = HierarchyViewModel->CreateViewModelForElement(SourceRoot.Get(), nullptr);
627   Записывает в SourceRootViewModel значение StaticCastSharedPtr<FHierarchyRootViewModel>(ViewModel)
628   Вызывает SourceRootViewModel->Initialize()
629   Вызывает SourceRootViewModel->AddChildFilter(FHierarchyElementViewModel::FOnFilterChild::CreateSP(this, &SDataHierarchyEditor::FilterForSourceSection))
630   Вызывает SourceRootViewModel->OnSyncPropagated().BindSP(this, &SDataHierarchyEditor::RequestRefreshSourceViewNextFrame, false)
631   Вызывает SourceRootViewModel->OnSectionsChanged().BindSP(this, &SDataHierarchyEditor::RefreshSectionsView)
633   Вызывает AllSourceSection.Reset(NewObject<UHierarchySection>(HierarchyViewModel.Get(), HierarchyViewModel->GetSectionDataClass(), UDataHierarchyViewModelBase::AllSectionSourceObjectName))
634   Записывает в DefaultSourceSectionViewModel значение MakeShared<FHierarchySectionViewModel>(AllSourceSection.Get(), SourceRootViewModel.ToSharedRef(), HierarchyViewModel)
635   Вызывает DefaultSourceSectionViewModel->SetSectionName("All")
638 Вызывает HierarchyViewModel->OnInitialized().BindSP(this, &SDataHierarchyEditor::Reinitialize)
639 Вызывает HierarchyViewModel->OnNavigateToElementIdentityInHierarchyRequested().BindSP(this, &SDataHierarchyEditor::NavigateToHierarchyElement)
640 Вызывает HierarchyViewModel->OnNavigateToElementInHierarchyRequested().BindSP(this, &SDataHierarchyEditor::NavigateToHierarchyElement)
641 Вызывает HierarchyViewModel->OnRefreshSourceItemsRequested().BindSP(this, &SDataHierarchyEditor::RefreshSourceItems)
642 Вызывает HierarchyViewModel->OnRefreshViewRequested().BindSP(this, &SDataHierarchyEditor::RefreshAllViews)
643 Вызывает HierarchyViewModel->OnRefreshSourceView().BindSP(this, &SDataHierarchyEditor::RefreshSourceView)
644 Вызывает HierarchyViewModel->OnRefreshHierarchyView().BindSP(this, &SDataHierarchyEditor::RefreshHierarchyView)
645 Вызывает HierarchyViewModel->OnRefreshSectionsView().BindSP(this, &SDataHierarchyEditor::RefreshSectionsView)
646 Вызывает HierarchyViewModel->OnHierarchySectionActivated().BindSP(this, &SDataHierarchyEditor::OnHierarchySectionActivated)
648 Вызывает BindToHierarchyRootViewModel()
650 Записывает в OnGenerateRowContentWidget значение InArgs._OnGenerateRowContentWidget
651 Записывает в OnGenerateCustomDetailsPanelNameWidget значение InArgs._OnGenerateCustomDetailsPanelNameWidget
653 Если (!ensureMsgf(OnGenerateRowContentWidget.IsBound(), TEXT("Please add a function binding to the OnGenerateRowContentWidget slate event. Using default row content.")))
655   Записывает в OnGenerateRowContentWidget значение FOnGenerateRowContentWidget::CreateLambda([](TSharedRef<FHierarchyElementViewModel> HierarchyElement) -> TSharedRef<SWidget> { if(HierarchyElement->GetDataMutable()->IsA<UHierarchyCategory>()) { TSharedRef<FHierarchyCategoryViewModel> TreeViewCategory = StaticCastSharedRef<FHierarchyCategoryViewModel>(HierarchyElement); return SNew(SHierarchyElement, TreeViewCategory) .Style(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("HierarchyEditor.Category")); } if(HierarchyElement->GetDataMutable()->IsA<UHierarchyItem>()) { TSharedRef<FHierarchyItemViewModel> TreeViewItem = StaticCastSharedRef<FHierarchyItemViewModel>(HierarchyElement); return SNew(SHierarchyElement, TreeViewItem); } return SNew(STextBlock).Text(HierarchyElement->ToStringAsText()); })
674 Объявляет — SSplitter::FSlot* SourcePanelSlot = nullptr;
675 Объявляет — SSplitter::FSlot* DetailsPanelSlot = nullptr;
677 Объявляет — TSharedRef<SWidget> AddSectionButton = SNew(SButton) .OnClicked(this, &SDataHierarchyEditor::OnAddSectionClicked) .ButtonStyle(FDataHierarchyEditorStyle::Get(), "HierarchyEditor.ButtonStyle") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AddSectionLabel","Add Section")) ] ];
698 Объявляет — TSharedRef<SWidget> AddCategoryButton = SNew(SButton) .Visibility(HierarchyViewModel->GetCategoryDataClass() ? EVisibility::Visible : EVisibility::Collapsed) .OnClicked(this, &SDataHierarchyEditor::OnAddCategoryClicked) .ButtonStyle(FDataHierarchyEditorStyle::Get(), "HierarchyEditor.ButtonStyle") [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AddCategoryLabel","Add Category")) ] ];
720 Объявляет — TSharedRef<SWidget> AddCustomButton = SNew(SPositiveActionButton) .Visibility_Lambda([this]() -> EVisibility { return HierarchyViewModel->GetAdditionalTypesToAddInUi().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) .Text(LOCTEXT("AddNewButtonLabel", "Add")) .OnGetMenuContent(this, &SDataHierarchyEditor::OnGetCustomAddContent);
728 Операция — ChildSlot [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.f) + SSplitter::Slot() .Expose(SourcePanelSlot) .Value(0.3f) .MinSize(0.1f) + SSplitter::Slot() .Value(0.4f) .MinSize(0.1f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) .Visibility(HierarchyViewModel->GetSectionDataClass() ? EVisibility::Visible : EVisibility::Collapsed) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .HAlign(HAlign_Left) [ AddSectionButton ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(1.f) [ SAssignNew(HierarchySectionBox, SWrapBox) .UseAllottedSize(true) ] ] + SVerticalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ AddCategoryButton ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ AddCustomButton ] ] ] + SVerticalBox::Slot() .FillHeight(0.1f) .Padding(1.f, 4.f, 1.f, 0.f) [ SNew(SDropTarget) .OnDropped(this, &SDataHierarchyEditor::HandleHierarchyRootDrop) .OnAllowDrop(this, &SDataHierarchyEditor::OnCanDropOnRoot) .OnDragEnter(this, &SDataHierarchyEditor::OnRootDragEnter) .OnDragLeave(this, &SDataHierarchyEditor::OnRootDragLeave) [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SNew(SBorder) .Padding(1.f) .BorderImage(FAppStyle::GetBrush("DashedBorder")) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FDataHierarchyEditorStyle::Get().GetBrush("HierarchyEditor.RootDropIcon")) .ColorAndOpacity(this, &SDataHierarchyEditor::GetRootIconColor) ] ] ] ] ] + SVerticalBox::Slot() .Padding(1.f, 0.f) [ SAssignNew(HierarchyTreeView, STreeView<TSharedPtr<FHierarchyElementViewModel>>) .SelectionMode(InHierarchyViewModel->GetHierarchySelectionMode()) .TreeItemsSource(&InHierarchyViewModel->GetHierarchyItems()) .OnSelectionChanged(this, &SDataHierarchyEditor::OnSelectionChanged) .OnGenerateRow(this, &SDataHierarchyEditor::GenerateHierarchyItemRow) .OnGetChildren_UObject(InHierarchyViewModel.Get(), &UDataHierarchyViewModelBase::OnGetChildren) .OnItemToString_Debug_UObject(InHierarchyViewModel.Get(), &UDataHierarchyViewModelBase::OnElementToStringDebug) .OnContextMenuOpening(this, &SDataHierarchyEditor::SummonContextMenuForSelectedRows, true) ] ] ] + SSplitter::Slot() .Expose(DetailsPanelSlot) .Value(0.3f) .MinSize(0.1f) ] ]
851 Если (InHierarchyViewModel->SupportsSourcePanel())
853   Объявляет — TSharedRef<SWidget> SourcePanelContent = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(SourceSearchBox, SSearchBox) .OnTextChanged(this, &SDataHierarchyEditor::OnSourceSearchTextChanged) .OnTextCommitted(this, &SDataHierarchyEditor::OnSourceSearchTextCommitted) .OnSearch(SSearchBox::FOnSearch::CreateSP(this, &SDataHierarchyEditor::OnSearchButtonClicked)) .DelayChangeNotificationsWhileTyping(true) .SearchResultData(this, &SDataHierarchyEditor::GetSearchResultData) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(SourceSectionBox, SWrapBox) .UseAllottedSize(true) ] + SVerticalBox::Slot() .Padding(1.f, 2.f) [ SAssignNew(SourceTreeView, STreeView<TSharedPtr<FHierarchyElementViewModel>>) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&GetSourceItems()) .OnSelectionChanged(this, &SDataHierarchyEditor::OnSelectionChanged) .OnGenerateRow(this, &SDataHierarchyEditor::GenerateSourceItemRow) .OnGetChildren_UObject(InHierarchyViewModel.Get(), &UDataHierarchyViewModelBase::OnGetChildren) .OnItemToString_Debug_UObject(InHierarchyViewModel.Get(), &UDataHierarchyViewModelBase::OnElementToStringDebug) .OnContextMenuOpening(this, &SDataHierarchyEditor::SummonContextMenuForSelectedRows, false) ];
885   Вызывает SourcePanelSlot->AttachWidget(SourcePanelContent)
887 Иначе
889   Вызывает SourcePanelSlot->SetMinSize(0.f)
890   Вызывает SourcePanelSlot->SetSizeValue(0.f)
891   Вызывает SourcePanelSlot->SetResizable(false)
894 Если (InHierarchyViewModel->SupportsDetailsPanel())
896   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
898   Объявляет — FDetailsViewArgs DetailsViewArgs;
899   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::ObjectsUseNameArea
900   Записывает в DetailsViewArgs.bShowObjectLabel значение false
901   Записывает в DetailsViewArgs.bAllowSearch значение false
902   Записывает в DetailsViewArgs.NotifyHook значение this
904   Записывает в DetailsPanel значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
906   Если (OnGenerateCustomDetailsPanelNameWidget.IsBound())
908     Объявляет — TSharedRef<SWidget> CustomDetailsPanelNameWidget = OnGenerateCustomDetailsPanelNameWidget.Execute(nullptr);
909     Вызывает DetailsPanel->SetNameAreaCustomContent(CustomDetailsPanelNameWidget)
912   Вызывает DetailsPanel->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SDataHierarchyEditor::IsDetailsPanelEditingAllowed))
914   Перебор — for(auto& Customizations : HierarchyViewModel->GetInstanceCustomizations())
916     Вызывает DetailsPanel->RegisterInstancedCustomPropertyLayout(Customizations.Key, Customizations.Value)
919   Вызывает OnSelectionChanged(nullptr, ESelectInfo::Type::Direct)
921   Вызывает DetailsPanelSlot->AttachWidget(DetailsPanel.ToSharedRef())
926 Вызывает HierarchyViewModel->GetCommands()->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SDataHierarchyEditor::RequestRenameSelectedItem), FCanExecuteAction::CreateSP(this, &SDataHierarchyEditor::CanRequestRenameSelectedItem), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataHierarchyEditor::CanRequestRenameSelectedItem))
931 Вызывает HierarchyViewModel->GetCommands()->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDataHierarchyEditor::DeleteSelectedHierarchyItems), FCanExecuteAction::CreateSP(this, &SDataHierarchyEditor::CanDeleteSelectedElements), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataHierarchyEditor::CanDeleteSelectedElements))
936 Вызывает HierarchyViewModel->GetCommands()->MapAction(FDataHierarchyEditorCommands::Get().FindInHierarchy, FExecuteAction::CreateSP(this, &SDataHierarchyEditor::NavigateToMatchingHierarchyElementFromSelectedSourceElement), FCanExecuteAction::CreateSP(this, &SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement))
941 Вызывает HierarchyViewModel->ForceFullRefresh()
943 Вызывает SetActiveSourceSection(DefaultSourceSectionViewModel)
```

<a id="sym-1023599"></a>

## SDataHierarchyEditor::Construct::__anon0b2a2dde0202

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 656 · function

```
TSharedRef<SWidget> SDataHierarchyEditor::Construct::__anon0b2a2dde0202(TSharedRef<FHierarchyElementViewModel> HierarchyElement)
```

Лямбда AST · строки 656–671

```
655 Захват лямбды — []
657 Если (HierarchyElement->GetDataMutable()->IsA<UHierarchyCategory>())
659   Объявляет — TSharedRef<FHierarchyCategoryViewModel> TreeViewCategory = StaticCastSharedRef<FHierarchyCategoryViewModel>(HierarchyElement);
660   Возвращает SNew(SHierarchyElement, TreeViewCategory) .Style(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("HierarchyEditor.Category"))
664 Если (HierarchyElement->GetDataMutable()->IsA<UHierarchyItem>())
666   Объявляет — TSharedRef<FHierarchyItemViewModel> TreeViewItem = StaticCastSharedRef<FHierarchyItemViewModel>(HierarchyElement);
667   Возвращает SNew(SHierarchyElement, TreeViewItem)
670 Возвращает SNew(STextBlock).Text(HierarchyElement->ToStringAsText())
```

<a id="sym-1023600"></a>

## SDataHierarchyEditor::Construct::__anon0b2a2dde0302

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 722 · function

```
EVisibility SDataHierarchyEditor::Construct::__anon0b2a2dde0302()
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [this]
723 Возвращает HierarchyViewModel->GetAdditionalTypesToAddInUi().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1023601"></a>

## SDataHierarchyEditor::~SDataHierarchyEditor

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 946 · function

```
SDataHierarchyEditor::~SDataHierarchyEditor()
```

AST · строки 946–980

```
948 Вызывает SourceSearchResults.Empty()
949 Вызывает FocusedSearchResult.Reset()
951 Вызывает ClearSourceItems()
953 Если (HierarchyViewModel.IsValid())
955   Вызывает HierarchyViewModel->OnInitialized().Unbind()
956   Вызывает HierarchyViewModel->OnNavigateToElementIdentityInHierarchyRequested().Unbind()
957   Вызывает HierarchyViewModel->OnNavigateToElementInHierarchyRequested().Unbind()
958   Вызывает HierarchyViewModel->OnRefreshSourceItemsRequested().Unbind()
959   Вызывает HierarchyViewModel->OnRefreshViewRequested().Unbind()
960   Вызывает HierarchyViewModel->OnRefreshSourceView().Unbind()
961   Вызывает HierarchyViewModel->OnRefreshHierarchyView().Unbind()
962   Вызывает HierarchyViewModel->OnRefreshSectionsView().Unbind()
963   Вызывает HierarchyViewModel->OnHierarchySectionActivated().Unbind()
965   Вызывает UnbindFromHierarchyRootViewModel()
967   Вызывает HierarchyViewModel->GetCommands()->UnmapAction(FGenericCommands::Get().Delete)
968   Вызывает HierarchyViewModel->GetCommands()->UnmapAction(FGenericCommands::Get().Rename)
969   Вызывает HierarchyViewModel->GetCommands()->UnmapAction(FDataHierarchyEditorCommands::Get().FindInHierarchy)
972 Если (HierarchyViewModel->SupportsSourcePanel())
974   Вызывает SourceRootViewModel->OnSyncPropagated().Unbind()
975   Вызывает SourceRootViewModel->OnSectionsChanged().Unbind()
976   Вызывает SourceRootViewModel.Reset()
977   Вызывает SourceRoot->ConditionalBeginDestroy()
978   Записывает в SourceRoot значение nullptr
```

<a id="sym-1023602"></a>

## SDataHierarchyEditor::RefreshSourceItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 982 · function

```
void SDataHierarchyEditor::RefreshSourceItems()
```

AST · строки 982–992

```
984 Если (HierarchyViewModel->SupportsSourcePanel())
986   Вызывает SourceRoot->EmptyAllData()
987   Вызывает HierarchyViewModel->PrepareSourceItems(SourceRoot.Get(), SourceRootViewModel)
988   Вызывает SourceRootViewModel->SyncViewModelsToData()
989   Вызывает RefreshSourceView(false)
990   Вызывает RefreshSectionsView()
```

<a id="sym-1023603"></a>

## SDataHierarchyEditor::RefreshAllViews

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 994 · function

```
void SDataHierarchyEditor::RefreshAllViews(bool bFullRefresh)
```

AST · строки 994–999

```
996 Вызывает RefreshSourceView(bFullRefresh)
997 Вызывает RefreshHierarchyView(bFullRefresh)
998 Вызывает RefreshSectionsView()
```

<a id="sym-1023604"></a>

## SDataHierarchyEditor::RequestRefreshAllViewsNextFrame

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1001 · function

```
void SDataHierarchyEditor::RequestRefreshAllViewsNextFrame(bool bFullRefresh)
```

AST · строки 1001–1006

```
1003 Вызывает RequestRefreshSourceViewNextFrame(bFullRefresh)
1004 Вызывает RequestRefreshHierarchyViewNextFrame(bFullRefresh)
1005 Вызывает RequestRefreshSectionsViewNextFrame()
```

<a id="sym-1023605"></a>

## SDataHierarchyEditor::OnKeyDown

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1008 · function

```
FReply SDataHierarchyEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1008–1018

```
1010 Объявляет — UHierarchyMenuContext* HierarchyMenuContext = NewObject<UHierarchyMenuContext>();
1011 Записывает в HierarchyMenuContext->HierarchyViewModel значение HierarchyViewModel
1013 Объявляет — FToolMenuContext Context;
1014 Вызывает Context.AddObject(HierarchyMenuContext)
1016 Вызывает UToolMenus::Get()->GenerateMenu(HierarchyViewModel->GetContextMenuName(), Context)
1017 Возвращает HierarchyViewModel->GetCommands()->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1023606"></a>

## SDataHierarchyEditor::OnMouseButtonDown

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1020 · function

```
FReply SDataHierarchyEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1020–1024

```
1023 Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse, true)
```

<a id="sym-1023607"></a>

## SDataHierarchyEditor::OnMouseButtonUp

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1026 · function

```
FReply SDataHierarchyEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1026–1029

```
1028 Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse, true)
```

<a id="sym-1023608"></a>

## SortByTreeDisplayOrder

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1032 · function

```
void SortByTreeDisplayOrder(TArray<TSharedPtr<FHierarchyElementViewModel>> & Items,TSharedPtr<FHierarchyRootViewModel> Root)
```

AST · строки 1032–1071

```
1034 Если (Items.Num() <= 1 || !Root.IsValid())
1036   Завершает вызов без значения
1039 Объявляет — TSet<TSharedPtr<FHierarchyElementViewModel>> ItemSet(Items);
1040 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> Sorted;
1041 Вызывает Sorted.Reserve(Items.Num())
1044 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> Stack;
1045 Объявляет — const TArray<TSharedPtr<FHierarchyElementViewModel>>& RootChildren = Root->GetFilteredChildren();
1046 Цикл — for(int32 i = RootChildren.Num() - 1; i >= 0; --i)
1048   Вызывает Stack.Add(RootChildren[i])
1051 Цикл с условием — while(Stack.Num() > 0)
1053   Объявляет — TSharedPtr<FHierarchyElementViewModel> Current = Stack.Pop();
1054   Если (ItemSet.Contains(Current))
1056     Вызывает Sorted.Add(Current)
1057     Если (Sorted.Num() == Items.Num())
1059       Выходит из ближайшего цикла или switch — break;
1063   Объявляет — const TArray<TSharedPtr<FHierarchyElementViewModel>>& Children = Current->GetFilteredChildren();
1064   Цикл — for(int32 i = Children.Num() - 1; i >= 0; --i)
1066     Вызывает Stack.Add(Children[i])
1070 Записывает в Items значение MoveTemp(Sorted)
```

<a id="sym-1023609"></a>

## SDataHierarchyEditor::OnHierarchyRowDragDetected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1073 · function

```
FReply SDataHierarchyEditor::OnHierarchyRowDragDetected(TSharedRef<FHierarchyElementViewModel> DraggedRow,const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 1073–1085

```
1075 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems = HierarchyTreeView->GetSelectedItems();
1078 Если (!SelectedItems.Contains(DraggedRow))
1080   Записывает в SelectedItems значение {DraggedRow}
1083 Вызывает SortByTreeDisplayOrder(SelectedItems, HierarchyViewModel->GetHierarchyRootViewModel())
1084 Возвращает HandleMultiDragDetected(SelectedItems, false)
```

<a id="sym-1023610"></a>

## SDataHierarchyEditor::OnSourceRowDragDetected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1087 · function

```
FReply SDataHierarchyEditor::OnSourceRowDragDetected(TSharedRef<FHierarchyElementViewModel> DraggedRow,const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 1087–1099

```
1089 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems = SourceTreeView->GetSelectedItems();
1092 Если (!SelectedItems.Contains(DraggedRow))
1094   Записывает в SelectedItems значение {DraggedRow}
1097 Вызывает SortByTreeDisplayOrder(SelectedItems, SourceRootViewModel)
1098 Возвращает HandleMultiDragDetected(SelectedItems, true)
```

<a id="sym-1023611"></a>

## SDataHierarchyEditor::HandleMultiDragDetected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1101 · function

```
FReply SDataHierarchyEditor::HandleMultiDragDetected(const TArray<TSharedPtr<FHierarchyElementViewModel>> & ItemsToDrag,bool bIsSource)
```

AST · строки 1101–1176

```
1103 Если (ItemsToDrag.IsEmpty())
1105   Возвращает FReply::Unhandled()
1109 Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Item : ItemsToDrag)
1111   Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback CanDragResult = Item->CanDrag();
1112   Если (CanDragResult == false)
1114     Если (CanDragResult.UserFeedback.IsSet())
1116       Объявляет — FNotificationInfo CantDragInfo(CanDragResult.UserFeedback.GetValue());
1117       Вызывает FSlateNotificationManager::Get().AddNotification(CantDragInfo)
1119     Возвращает FReply::Unhandled()
1124 Если (bIsSource)
1126   Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Item : ItemsToDrag)
1128     Если (HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(Item->GetData()->GetPersistentIdentity(), true) != nullptr)
1130       Объявляет — FNotificationInfo Info(LOCTEXT("MultiDragAlreadyInHierarchy", "One or more selected items already exist in the hierarchy."));
1131       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1132       Возвращает FReply::Unhandled()
1136     Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> AllChildren;
1137     Вызывает Item->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyElementViewModel>(AllChildren, true)
1138     Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& ChildViewModel : AllChildren)
1140       Если (HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(ChildViewModel->GetData()->GetPersistentIdentity(), true) != nullptr)
1142         Объявляет — FNotificationInfo Info(LOCTEXT("MultiDragChildAlreadyInHierarchy", "One or more selected items contain children that already exist in the hierarchy."));
1143         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1144         Возвращает FReply::Unhandled()
1151 Объявляет — TArray<FDraggedElementEntry> DraggedEntries;
1152 Вызывает DraggedEntries.Reserve(ItemsToDrag.Num())
1153 Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Item : ItemsToDrag)
1155   Объявляет — FDraggedElementEntry Entry;
1156   Записывает в Entry.Element значение Item
1157   Записывает в Entry.bIsContainedInAnotherDraggedElement значение false
1159   Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& OtherItem : ItemsToDrag)
1161     Если (Item != OtherItem && Item->HasParent(OtherItem, true))
1163       Записывает в Entry.bIsContainedInAnotherDraggedElement значение true
1164       Выходит из ближайшего цикла или switch — break;
1168   Вызывает DraggedEntries.Add(Entry)
1171 Объявляет — FDataHierarchyDragDropContext DragContext(MoveTemp(DraggedEntries));
1172 Объявляет — TSharedRef<FHierarchyDragDropOp> DragDropOp = HierarchyViewModel->CreateDragDropOp(DragContext);
1173 Вызывает DragDropOp->SetFromSourceList(bIsSource)
1175 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-1023612"></a>

## SDataHierarchyEditor::OnAddCategoryClicked

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1178 · function

```
FReply SDataHierarchyEditor::OnAddCategoryClicked() const
```

AST · строки 1178–1194

```
1180 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems;
1181 Вызывает HierarchyTreeView->GetSelectedItems(SelectedItems)
1184 Если (SelectedItems.Num() == 1 && SelectedItems[0]->GetData()->IsA<UHierarchyCategory>())
1186   Вызывает HierarchyViewModel.Get()->AddCategory(SelectedItems[0])
1188 Иначе
1190   Вызывает HierarchyViewModel.Get()->AddCategory(nullptr)
1193 Возвращает FReply::Handled()
```

<a id="sym-1023613"></a>

## SDataHierarchyEditor::OnAddSectionClicked

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1196 · function

```
FReply SDataHierarchyEditor::OnAddSectionClicked() const
```

AST · строки 1196–1200

```
1198 Вызывает HierarchyViewModel.Get()->GetHierarchyRootViewModel()->AddSection()
1199 Возвращает FReply::Handled()
```

<a id="sym-1023614"></a>

## SDataHierarchyEditor::SummonContextMenuForSelectedRows

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1202 · function

```
TSharedPtr<SWidget> SDataHierarchyEditor::SummonContextMenuForSelectedRows(bool bFromHierarchy) const
```

AST · строки 1202–1234

```
1204 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> ViewModels;
1205 Если (bFromHierarchy)
1207   Вызывает HierarchyTreeView->GetSelectedItems(ViewModels)
1209 Иначе
1211   Вызывает SourceTreeView->GetSelectedItems(ViewModels)
1214 Если (ViewModels.IsEmpty())
1216   Возвращает nullptr
1220 Объявляет — const bool bOneViewModelIsItem = Algo::AnyOf(ViewModels, [](const TSharedPtr<FHierarchyElementViewModel>& ElementView) -> bool { if (const UHierarchyElement* HierachyElementData = ElementView && ElementView.IsValid() ? ElementView->GetData() : nullptr) { return HierachyElementData->IsA<UHierarchyItem>(); } return false; });
1228 Если (bFromHierarchy && !SourceTreeView && bOneViewModelIsItem)
1230   Возвращает nullptr
1233 Возвращает SummonContextMenu(ViewModels)
```

<a id="sym-1023615"></a>

## SDataHierarchyEditor::SummonContextMenuForSelectedRows::__anon0b2a2dde0402

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1221 · function

```
bool SDataHierarchyEditor::SummonContextMenuForSelectedRows::__anon0b2a2dde0402(const TSharedPtr<FHierarchyElementViewModel>& ElementView)
```

Лямбда AST · строки 1221–1227

```
1220 Захват лямбды — []
1222 Если (const UHierarchyElement* HierachyElementData = ElementView && ElementView.IsValid() ? ElementView->GetData() : nullptr)
1224   Возвращает HierachyElementData->IsA<UHierarchyItem>()
1226 Возвращает false
```

<a id="sym-1023616"></a>

## SDataHierarchyEditor::RefreshSourceView

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1236 · function

```
void SDataHierarchyEditor::RefreshSourceView(bool bFullRefresh) const
```

AST · строки 1236–1254

```
1238 Если (HierarchyViewModel->SupportsSourcePanel() == false)
1240   Завершает вызов без значения
1243 Вызывает SourceTreeView->SetTreeItemsSource(&GetSourceItems())
1244 Если (bFullRefresh)
1246   Вызывает SourceTreeView->RebuildList()
1248 Иначе
1250   Вызывает SourceTreeView->RequestTreeRefresh()
1253 Вызывает ExpandEntriesByDefault(SourceTreeView)
```

<a id="sym-1023617"></a>

## SDataHierarchyEditor::RequestRefreshSourceViewNextFrame

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1256 · function

```
void SDataHierarchyEditor::RequestRefreshSourceViewNextFrame(bool bFullRefresh)
```

AST · строки 1256–1272

```
1258 Если (HierarchyViewModel->SupportsSourcePanel() == false)
1260   Завершает вызов без значения
1263 Если (!RefreshSourceViewNextFrameHandle.IsValid())
1265   Записывает в RefreshSourceViewNextFrameHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this, bFullRefresh](double CurrentTime, float DeltaTime) { RefreshSourceView(bFullRefresh); RefreshSourceViewNextFrameHandle.Reset(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1023618"></a>

## SDataHierarchyEditor::RequestRefreshSourceViewNextFrame::__anon0b2a2dde0502

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1266 · function

```
SDataHierarchyEditor::RequestRefreshSourceViewNextFrame::__anon0b2a2dde0502(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 1266–1270

```
1265 Захват лямбды — [this, bFullRefresh]
1267 Вызывает RefreshSourceView(bFullRefresh)
1268 Вызывает RefreshSourceViewNextFrameHandle.Reset()
1269 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1023619"></a>

## SDataHierarchyEditor::RefreshHierarchyView

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1274 · function

```
void SDataHierarchyEditor::RefreshHierarchyView(bool bFullRefresh) const
```

AST · строки 1274–1291

```
1277 Вызывает SaveExpansionState(HierarchyTreeView)
1280 Вызывает HierarchyTreeView->SetTreeItemsSource(&HierarchyViewModel->GetHierarchyItems())
1281 Если (bFullRefresh)
1283   Вызывает HierarchyTreeView->RebuildList()
1285 Иначе
1287   Вызывает HierarchyTreeView->RequestTreeRefresh()
1290 Вызывает RestoreExpansionState(HierarchyTreeView)
```

<a id="sym-1023620"></a>

## SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1293 · function

```
void SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame(bool bFullRefresh)
```

AST · строки 1293–1304

```
1295 Если (!RefreshHierarchyViewNextFrameHandle.IsValid())
1297   Записывает в RefreshHierarchyViewNextFrameHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this, bFullRefresh](double CurrentTime, float DeltaTime) { RefreshHierarchyView(bFullRefresh); RefreshHierarchyViewNextFrameHandle.Reset(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1023621"></a>

## SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame::__anon0b2a2dde0602

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1298 · function

```
SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame::__anon0b2a2dde0602(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 1298–1302

```
1297 Захват лямбды — [this, bFullRefresh]
1299 Вызывает RefreshHierarchyView(bFullRefresh)
1300 Вызывает RefreshHierarchyViewNextFrameHandle.Reset()
1301 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1023622"></a>

## SDataHierarchyEditor::RefreshSectionsView

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1306 · function

```
void SDataHierarchyEditor::RefreshSectionsView()
```

AST · строки 1306–1391

```
1308 Если (HierarchyViewModel->SupportsSourcePanel())
1310   Вызывает SourceSectionBox->ClearChildren()
1312   Перебор — for (TSharedPtr<FHierarchySectionViewModel>& SourceSection : SourceRootViewModel->GetSectionViewModels())
1314     Объявляет — TSharedPtr<SHierarchySection> SectionWidget = SNew(SHierarchySection, SourceSection) .IsSectionActive_Lambda([this, SourceSection]() { return GetActiveSourceSection() == SourceSection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnSectionActivated_Lambda([this](TSharedPtr<FHierarchySectionViewModel> SectionViewModel) { SetActiveSourceSection(SectionViewModel); });
1324     Операция — SourceSectionBox->AddSlot() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SectionWidget.ToSharedRef() ]
1333   Если (SourceRootViewModel->GetSectionViewModels().Num() > 0)
1335     Объявляет — TSharedPtr<SHierarchySection> DefaultSourceSection = SNew(SHierarchySection, DefaultSourceSectionViewModel) .IsSectionActive_Lambda([this]() { return GetActiveSourceSection() == DefaultSourceSectionViewModel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnSectionActivated(this, &SDataHierarchyEditor::SetActiveSourceSection);
1342     Операция — SourceSectionBox->AddSlot() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ DefaultSourceSection.ToSharedRef() ]
1352 Вызывает HierarchySectionBox->ClearChildren()
1353 Перебор — for (const TSharedPtr<FHierarchySectionViewModel>& HierarchySection : HierarchyViewModel->GetHierarchyRootViewModel()->GetSectionViewModels())
1355   Объявляет — TSharedPtr<SHierarchySection> SectionWidget = SNew(SHierarchySection, HierarchySection) .IsSectionActive_Lambda([this, HierarchySection]() { return HierarchyViewModel->GetActiveHierarchySectionViewModel() == HierarchySection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnSectionActivated_Lambda([this](TSharedPtr<FHierarchySectionViewModel> SectionViewModel) { HierarchyViewModel->SetActiveHierarchySection(SectionViewModel); });
1365   Операция — HierarchySectionBox->AddSlot() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SectionWidget.ToSharedRef() ]
1374 Объявляет — TSharedPtr<SHierarchySection> DefaultHierarchySection = SNew(SHierarchySection, HierarchyViewModel->GetDefaultHierarchySectionViewModel()) .IsSectionActive_Lambda([this]() { return HierarchyViewModel->GetActiveHierarchySectionViewModel() == HierarchyViewModel->GetDefaultHierarchySectionViewModel() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnSectionActivated_Lambda([this](TSharedPtr<FHierarchySectionViewModel> SectionViewModel) { HierarchyViewModel->SetActiveHierarchySection(SectionViewModel); });
1384 Операция — HierarchySectionBox->AddSlot() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ DefaultHierarchySection.ToSharedRef() ]
```

<a id="sym-1023623"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0702

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1316 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0702()
```

Лямбда AST · строки 1316–1318

```
1315 Захват лямбды — [this, SourceSection]
1317 Возвращает GetActiveSourceSection() == SourceSection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1023624"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0802

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1320 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0802(TSharedPtr<FHierarchySectionViewModel> SectionViewModel)
```

Лямбда AST · строки 1320–1322

```
1319 Захват лямбды — [this]
1321 Вызывает SetActiveSourceSection(SectionViewModel)
```

<a id="sym-1023625"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0902

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1337 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0902()
```

Лямбда AST · строки 1337–1339

```
1336 Захват лямбды — [this]
1338 Возвращает GetActiveSourceSection() == DefaultSourceSectionViewModel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1023626"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0a02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1357 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0a02()
```

Лямбда AST · строки 1357–1359

```
1356 Захват лямбды — [this, HierarchySection]
1358 Возвращает HierarchyViewModel->GetActiveHierarchySectionViewModel() == HierarchySection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1023627"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0b02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1361 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0b02(TSharedPtr<FHierarchySectionViewModel> SectionViewModel)
```

Лямбда AST · строки 1361–1363

```
1360 Захват лямбды — [this]
1362 Вызывает HierarchyViewModel->SetActiveHierarchySection(SectionViewModel)
```

<a id="sym-1023628"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0c02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1376 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0c02()
```

Лямбда AST · строки 1376–1378

```
1375 Захват лямбды — [this]
1377 Возвращает HierarchyViewModel->GetActiveHierarchySectionViewModel() == HierarchyViewModel->GetDefaultHierarchySectionViewModel() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1023629"></a>

## SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0d02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1380 · function

```
SDataHierarchyEditor::RefreshSectionsView::__anon0b2a2dde0d02(TSharedPtr<FHierarchySectionViewModel> SectionViewModel)
```

Лямбда AST · строки 1380–1382

```
1379 Захват лямбды — [this]
1381 Вызывает HierarchyViewModel->SetActiveHierarchySection(SectionViewModel)
```

<a id="sym-1023630"></a>

## SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1393 · function

```
void SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame()
```

AST · строки 1393–1404

```
1395 Если (!RefreshSectionsViewNextFrameHandle.IsValid())
1397   Записывает в RefreshSectionsViewNextFrameHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double CurrentTime, float DeltaTime) { RefreshSectionsView(); RefreshSectionsViewNextFrameHandle.Reset(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1023631"></a>

## SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame::__anon0b2a2dde0e02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1398 · function

```
SDataHierarchyEditor::RequestRefreshSectionsViewNextFrame::__anon0b2a2dde0e02(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 1398–1402

```
1397 Захват лямбды — [this]
1399 Вызывает RefreshSectionsView()
1400 Вызывает RefreshSectionsViewNextFrameHandle.Reset()
1401 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1023632"></a>

## SDataHierarchyEditor::NavigateToHierarchyElement

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1406 · function

```
void SDataHierarchyEditor::NavigateToHierarchyElement(FHierarchyElementIdentity Identity) const
```

AST · строки 1406–1412

```
1408 Если (TSharedPtr<FHierarchyElementViewModel> ViewModel = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, true))
1410   Вызывает NavigateToHierarchyElement(ViewModel)
```

<a id="sym-1023633"></a>

## SDataHierarchyEditor::NavigateToHierarchyElement

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1414 · function

```
void SDataHierarchyEditor::NavigateToHierarchyElement(TSharedPtr<FHierarchyElementViewModel> Item) const
```

AST · строки 1414–1429

```
1416 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> ParentChain;
1417 Цикл — for(TWeakPtr<FHierarchyElementViewModel> Parent = Item->GetParent(); Parent.IsValid(); Parent = Parent.Pin()->GetParent())
1419   Вызывает ParentChain.Add(Parent.Pin())
1422 Цикл — for(int32 ParentIndex = ParentChain.Num()-1; ParentIndex >= 0; ParentIndex--)
1424   Вызывает HierarchyTreeView->SetItemExpansion(ParentChain[ParentIndex], true)
1427 Вызывает HierarchyTreeView->SetSelection(Item)
1428 Вызывает HierarchyTreeView->RequestScrollIntoView(Item)
```

<a id="sym-1023634"></a>

## SDataHierarchyEditor::IsItemSelected

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1431 · function

```
bool SDataHierarchyEditor::IsItemSelected(TSharedPtr<FHierarchyElementViewModel> Item) const
```

Возвращает результат HierarchyTreeView->IsItemSelected с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1434

```
1433 Возвращает HierarchyTreeView->IsItemSelected(Item)
```

<a id="sym-1023635"></a>

## SDataHierarchyEditor::GenerateSourceItemRow

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1436 · function

```
TSharedRef<ITableRow> SDataHierarchyEditor::GenerateSourceItemRow(TSharedPtr<FHierarchyElementViewModel> HierarchyItem,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 1436–1485

```
1438 Возвращает SNew(STableRow<TSharedPtr<FHierarchyElementViewModel>>, TableViewBase) .Style(HierarchyItem->GetRowStyle() ? HierarchyItem->GetRowStyle() : &FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .OnDragDetected_Lambda([this, HierarchyItem](const FGeometry& Geometry, const FPointerEvent& PointerEvent) { return OnSourceRowDragDetected(HierarchyItem.ToSharedRef(), Geometry, PointerEvent); }) .Padding(FMargin(2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(10.f) .WidthOverride(10.f) .Visibility_Lambda([HierarchyItem, this]() { TArray<TSharedPtr<FHierarchyElementViewModel>> AllChildren; HierarchyItem->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyElementViewModel>(AllChildren, true); bool bCanDrag = HierarchyItem->GetHierarchyViewModel()->GetHierarchyRootViewModel()->FindViewModelForChild(HierarchyItem->GetData()->GetPersistentIdentity(), true) == nullptr; if(bCanDrag) { for(TSharedPtr<FHierarchyElementViewModel>& ItemViewModel : AllChildren) { if(HierarchyItem->GetHierarchyViewModel()->GetHierarchyRootViewModel()->FindViewModelForChild(ItemViewModel->GetData()->GetPersistentIdentity(), true) != nullptr) { bCanDrag = false; break; } } } return bCanDrag ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Lock")) .ToolTipText(LOCTEXT("CantDragItemAlreadyInHierarchyTooltip", "This item already exists within the hierarchy and can not be dragged. Drag the existing one within the hierarchy directly.")) ] ] + SHorizontalBox::Slot() [ OnGenerateRowContentWidget.Execute(HierarchyItem.ToSharedRef()) ] ]
```

<a id="sym-1023636"></a>

## SDataHierarchyEditor::GenerateSourceItemRow::__anon0b2a2dde0f02

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1440 · function

```
SDataHierarchyEditor::GenerateSourceItemRow::__anon0b2a2dde0f02(const FGeometry& Geometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 1440–1440

```
1440 Захват лямбды — [this, HierarchyItem]
1440 Возвращает OnSourceRowDragDetected(HierarchyItem.ToSharedRef(), Geometry, PointerEvent)
```

<a id="sym-1023637"></a>

## SDataHierarchyEditor::GenerateSourceItemRow::__anon0b2a2dde1002

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1454 · function

```
SDataHierarchyEditor::GenerateSourceItemRow::__anon0b2a2dde1002()
```

Лямбда AST · строки 1454–1473

```
1453 Захват лямбды — [HierarchyItem, this]
1455 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> AllChildren;
1456 Вызывает HierarchyItem->GetChildrenViewModelsForType<UHierarchyElement, FHierarchyElementViewModel>(AllChildren, true)
1458 Объявляет — bool bCanDrag = HierarchyItem->GetHierarchyViewModel()->GetHierarchyRootViewModel()->FindViewModelForChild(HierarchyItem->GetData()->GetPersistentIdentity(), true) == nullptr;
1460 Если (bCanDrag)
1462   Перебор — for(TSharedPtr<FHierarchyElementViewModel>& ItemViewModel : AllChildren)
1464     Если (HierarchyItem->GetHierarchyViewModel()->GetHierarchyRootViewModel()->FindViewModelForChild(ItemViewModel->GetData()->GetPersistentIdentity(), true) != nullptr)
1466       Записывает в bCanDrag значение false
1467       Выходит из ближайшего цикла или switch — break;
1472 Возвращает bCanDrag ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023638"></a>

## SDataHierarchyEditor::GenerateHierarchyItemRow

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1487 · function

```
TSharedRef<ITableRow> SDataHierarchyEditor::GenerateHierarchyItemRow(TSharedPtr<FHierarchyElementViewModel> HierarchyItem,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 1487–1531

```
1489 Возвращает SNew(STableRow<TSharedPtr<FHierarchyElementViewModel>>, TableViewBase) .Style(HierarchyItem->GetRowStyle() ? HierarchyItem->GetRowStyle() : &FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .OnAcceptDrop(HierarchyItem.ToSharedRef(), &FHierarchyElementViewModel::OnDroppedOnRow) .OnCanAcceptDrop(HierarchyItem.ToSharedRef(), &FHierarchyElementViewModel::OnCanRowAcceptDrop) .OnDragDetected_Lambda([this, HierarchyItem](const FGeometry& Geometry, const FPointerEvent& PointerEvent) { return OnHierarchyRowDragDetected(HierarchyItem.ToSharedRef(), Geometry, PointerEvent); }) .OnDragLeave(HierarchyItem.ToSharedRef(), &FHierarchyElementViewModel::OnRowDragLeave) .Padding(FMargin(2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(10.f) .WidthOverride(10.f) .Visibility_Lambda([HierarchyItem]() { return HierarchyItem->IsEditableByUser().bResult ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Lock")) .ToolTipText_Lambda([HierarchyItem]() { FHierarchyElementViewModel::FResultWithUserFeedback IsEditableResults = HierarchyItem->IsEditableByUser(); if(IsEditableResults.bResult == false) { return IsEditableResults.UserFeedback.Get(FText::GetEmpty()); } return FText::GetEmpty(); }) ] ] + SHorizontalBox::Slot() [ OnGenerateRowContentWidget.Execute(HierarchyItem.ToSharedRef()) ] ]
```

<a id="sym-1023639"></a>

## SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1102

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1493 · function

```
SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1102(const FGeometry& Geometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 1493–1493

```
1493 Захват лямбды — [this, HierarchyItem]
1493 Возвращает OnHierarchyRowDragDetected(HierarchyItem.ToSharedRef(), Geometry, PointerEvent)
```

<a id="sym-1023640"></a>

## SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1202

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1508 · function

```
SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1202()
```

Лямбда AST · строки 1508–1510

```
1507 Захват лямбды — [HierarchyItem]
1509 Возвращает HierarchyItem->IsEditableByUser().bResult ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1023641"></a>

## SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1302

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1515 · function

```
SDataHierarchyEditor::GenerateHierarchyItemRow::__anon0b2a2dde1302()
```

Лямбда AST · строки 1515–1523

```
1514 Захват лямбды — [HierarchyItem]
1516 Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback IsEditableResults = HierarchyItem->IsEditableByUser();
1517 Если (IsEditableResults.bResult == false)
1519   Возвращает IsEditableResults.UserFeedback.Get(FText::GetEmpty())
1522 Возвращает FText::GetEmpty()
```

<a id="sym-1023642"></a>

## SDataHierarchyEditor::FilterForSourceSection

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1533 · function

```
bool SDataHierarchyEditor::FilterForSourceSection(TSharedPtr<const FHierarchyElementViewModel> ViewModel) const
```

AST · строки 1533–1549

```
1535 Если (ActiveSourceSection.IsValid())
1538   Если (ActiveSourceSection.Pin()->IsAllSection())
1540     Возвращает true
1544   Объявляет — FDataHierarchyElementMetaData_SectionAssociation SectionAssociation = ViewModel->GetData()->FindMetaDataOfTypeOrDefault<FDataHierarchyElementMetaData_SectionAssociation>();
1545   Возвращает ActiveSourceSection.Pin()->GetSectionData() == SectionAssociation.Section
1548 Возвращает true
```

<a id="sym-1023643"></a>

## SDataHierarchyEditor::Reinitialize

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1551 · function

```
void SDataHierarchyEditor::Reinitialize()
```

AST · строки 1551–1557

```
1554 Вызывает BindToHierarchyRootViewModel()
1555 Вызывает RefreshSourceItems()
1556 Вызывает RefreshAllViews(true)
```

<a id="sym-1023644"></a>

## SDataHierarchyEditor::BindToHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1559 · function

```
void SDataHierarchyEditor::BindToHierarchyRootViewModel()
```

AST · строки 1559–1565

```
1561 Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSyncPropagated().BindSP(this, &SDataHierarchyEditor::RequestRefreshHierarchyViewNextFrame, false)
1562 Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionsChanged().BindSP(this, &SDataHierarchyEditor::RefreshSectionsView)
1563 Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionAdded().BindSP(this, &SDataHierarchyEditor::OnHierarchySectionAdded)
1564 Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionDeleted().BindSP(this, &SDataHierarchyEditor::OnHierarchySectionDeleted)
```

<a id="sym-1023645"></a>

## SDataHierarchyEditor::UnbindFromHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1567 · function

```
void SDataHierarchyEditor::UnbindFromHierarchyRootViewModel() const
```

AST · строки 1567–1576

```
1569 Если (HierarchyViewModel->GetHierarchyRootViewModel().IsValid())
1571   Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSyncPropagated().Unbind()
1572   Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionsChanged().Unbind()
1573   Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionAdded().Unbind()
1574   Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnSectionDeleted().Unbind()
```

<a id="sym-1023646"></a>

## SDataHierarchyEditor::GetSourceItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1578 · function

```
const TArray<TSharedPtr<FHierarchyElementViewModel>> & SDataHierarchyEditor::GetSourceItems() const
```

Возвращает результат SourceRootViewModel->GetFilteredChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1578–1581

```
1580 Возвращает SourceRootViewModel->GetFilteredChildren()
```

<a id="sym-1023647"></a>

## SDataHierarchyEditor::IsDetailsPanelEditingAllowed

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1583 · function

```
bool SDataHierarchyEditor::IsDetailsPanelEditingAllowed() const
```

AST · строки 1583–1593

```
1585 Перебор — for(const TWeakPtr<FHierarchyElementViewModel>& WeakVM : SelectedDetailsPanelItemViewModels)
1587   Если (WeakVM.IsValid() && WeakVM.Pin()->IsEditableByUser().bResult)
1589     Возвращает true
1592 Возвращает false
```

<a id="sym-1023648"></a>

## SDataHierarchyEditor::RequestRenameSelectedItem

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1595 · function

```
void SDataHierarchyEditor::RequestRenameSelectedItem()
```

AST · строки 1595–1612

```
1597 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems = HierarchyTreeView->GetSelectedItems();
1599 Если (SelectedItems.Num() == 0)
1601   Объявляет — TSharedPtr<FHierarchySectionViewModel> ActiveSection = HierarchyViewModel->GetActiveHierarchySectionViewModel();
1602   Если (ActiveSection)
1604     Записывает в SelectedItems значение { ActiveSection }
1608 Если (SelectedItems.Num() == 1)
1610   Вызывает SelectedItems[0]->RequestRename()
```

<a id="sym-1023649"></a>

## SDataHierarchyEditor::CanRequestRenameSelectedItem

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1614 · function

```
bool SDataHierarchyEditor::CanRequestRenameSelectedItem() const
```

AST · строки 1614–1633

```
1616 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems = HierarchyTreeView->GetSelectedItems();
1618 Если (SelectedItems.Num() == 0)
1620   Объявляет — TSharedPtr<FHierarchySectionViewModel> ActiveSection = HierarchyViewModel->GetActiveHierarchySectionViewModel();
1621   Если (ActiveSection)
1623     Записывает в SelectedItems значение { ActiveSection }
1627 Если (SelectedItems.Num() == 1)
1629   Возвращает SelectedItems[0]->CanRename()
1632 Возвращает false
```

<a id="sym-1023650"></a>

## SDataHierarchyEditor::ClearSourceItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1635 · function

```
void SDataHierarchyEditor::ClearSourceItems() const
```

AST · строки 1635–1646

```
1637 Если (HierarchyViewModel->SupportsSourcePanel() == false)
1639   Завершает вызов без значения
1642 Вызывает SourceRoot->GetChildrenMutable().Empty()
1643 Вызывает SourceRoot->GetSectionDataMutable().Empty()
1644 Вызывает SourceRootViewModel->GetChildrenMutable().Empty()
1645 Вызывает SourceRootViewModel->GetSectionViewModels().Empty()
```

<a id="sym-1023651"></a>

## SDataHierarchyEditor::DeleteItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1648 · function

```
void SDataHierarchyEditor::DeleteItems(TArray<TSharedPtr<FHierarchyElementViewModel>> ItemsToDelete) const
```

Передаёт управление HierarchyViewModel->DeleteElements с аргументами ItemsToDelete. Сам вызов записан как отдельная инструкция.

AST · строки 1648–1651

```
1650 Вызывает HierarchyViewModel->DeleteElements(ItemsToDelete)
```

<a id="sym-1023652"></a>

## SDataHierarchyEditor::DeleteSelectedHierarchyItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1653 · function

```
void SDataHierarchyEditor::DeleteSelectedHierarchyItems() const
```

AST · строки 1653–1667

```
1655 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedElements = HierarchyTreeView->GetSelectedItems();
1657 Если (SelectedElements.Num() == 0)
1659   Объявляет — TSharedPtr<FHierarchySectionViewModel> ActiveSection = HierarchyViewModel->GetActiveHierarchySectionViewModel();
1660   Если (ActiveSection)
1662     Записывает в SelectedElements значение { ActiveSection }
1666 Вызывает DeleteItems(SelectedElements)
```

<a id="sym-1023653"></a>

## SDataHierarchyEditor::CanDeleteSelectedElements

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1669 · function

```
bool SDataHierarchyEditor::CanDeleteSelectedElements() const
```

AST · строки 1669–1694

```
1671 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedElements = HierarchyTreeView->GetSelectedItems();
1673 Если (SelectedElements.Num() == 0)
1675   Объявляет — TSharedPtr<FHierarchySectionViewModel> ActiveSection = HierarchyViewModel->GetActiveHierarchySectionViewModel();
1676   Если (ActiveSection)
1678     Записывает в SelectedElements значение { ActiveSection }
1682 Если (SelectedElements.Num() > 0)
1684   Объявляет — bool bCanDelete = true;
1685   Перебор — for(TSharedPtr<FHierarchyElementViewModel> SelectedElement : SelectedElements)
1687     Обновляет bCanDelete операцией &= с SelectedElements[0]->CanDelete()
1690   Возвращает bCanDelete
1693 Возвращает false
```

<a id="sym-1023654"></a>

## SDataHierarchyEditor::NavigateToMatchingHierarchyElementFromSelectedSourceElement

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1696 · function

```
void SDataHierarchyEditor::NavigateToMatchingHierarchyElementFromSelectedSourceElement() const
```

AST · строки 1696–1711

```
1698 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedElements = SourceTreeView->GetSelectedItems();
1700 Если (SelectedElements.Num() != 1)
1702   Завершает вызов без значения
1705 Объявляет — TSharedPtr<FHierarchyElementViewModel> SelectedElement = SelectedElements[0];
1707 Если (TSharedPtr<FHierarchyElementViewModel> MatchingViewModelInHierarchy = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(SelectedElement->GetData()->GetPersistentIdentity(), true))
1709   Вызывает NavigateToHierarchyElement(MatchingViewModelInHierarchy.ToSharedRef())
```

<a id="sym-1023655"></a>

## SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1713 · function

```
bool SDataHierarchyEditor::CanNavigateToMatchingHierarchyElementFromSelectedSourceElement() const
```

AST · строки 1713–1739

```
1715 Если (HierarchyViewModel->SupportsSourcePanel() == false)
1717   Возвращает false
1720 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedElements = SourceTreeView->GetSelectedItems();
1722 Если (SelectedElements.Num() != 1)
1724   Возвращает false
1727 Объявляет — TSharedPtr<FHierarchyElementViewModel> SelectedElement = SelectedElements[0];
1728 Если (SelectedElement->IsForHierarchy())
1730   Возвращает false
1733 Если (TSharedPtr<FHierarchyElementViewModel> MatchingViewModelInHierarchy = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(SelectedElement->GetData()->GetPersistentIdentity(), true))
1735   Возвращает MatchingViewModelInHierarchy.IsValid()
1738 Возвращает false
```

<a id="sym-1023656"></a>

## SDataHierarchyEditor::OnHierarchySectionActivated

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1741 · function

```
void SDataHierarchyEditor::OnHierarchySectionActivated(TSharedPtr<FHierarchySectionViewModel> Section)
```

Передаёт управление OnSelectionChanged с аргументами Section, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 1741–1746

```
1745 Вызывает OnSelectionChanged(Section, ESelectInfo::Direct)
```

<a id="sym-1023657"></a>

## SDataHierarchyEditor::OnSourceSectionActivated

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1748 · function

```
void SDataHierarchyEditor::OnSourceSectionActivated(TSharedPtr<FHierarchySectionViewModel> Section)
```

AST · строки 1748–1752

```
1750 Вызывает OnSelectionChanged(Section, ESelectInfo::Direct)
1751 Вызывает RunSourceSearch()
```

<a id="sym-1023658"></a>

## SDataHierarchyEditor::OnHierarchySectionAdded

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1754 · function

```
void SDataHierarchyEditor::OnHierarchySectionAdded(TSharedPtr<FHierarchySectionViewModel> AddedSection)
```

AST · строки 1754–1758

```
1756 Вызывает HierarchyViewModel->SetActiveHierarchySection(AddedSection)
1757 Вызывает AddedSection->RequestRenamePending()
```

<a id="sym-1023659"></a>

## SDataHierarchyEditor::OnHierarchySectionDeleted

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1760 · function

```
void SDataHierarchyEditor::OnHierarchySectionDeleted(TSharedPtr<FHierarchySectionViewModel> DeletedSection)
```

AST · строки 1760–1766

```
1762 Если (HierarchyViewModel->GetActiveHierarchySectionViewModel() == DeletedSection)
1764   Вызывает HierarchyViewModel->SetActiveHierarchySection(HierarchyViewModel->GetDefaultHierarchySectionViewModel())
```

<a id="sym-1023660"></a>

## SDataHierarchyEditor::OnGetCustomAddContent

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1768 · function

```
TSharedRef<SWidget> SDataHierarchyEditor::OnGetCustomAddContent()
```

AST · строки 1768–1869

```
1770 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
1772 Объявляет — static FName MenuName = "DataHierarchyEditor.CustomAddMenu";
1773 Если (UToolMenus::Get()->IsMenuRegistered(MenuName) == false)
1775   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName);
1776   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* DynamicMenu) { UDataHierarchyEditorMenuContext* ContextObject = DynamicMenu->Context.FindContext<UDataHierarchyEditorMenuContext>(); if(!ensure(ContextObject)) { return; } TArray<TSubclassOf<UHierarchyElement>> AdditionalTypes = ContextObject->Widget.Pin()->HierarchyViewModel->GetAdditionalTypesToAddInUi(); for(TSubclassOf<UHierarchyElement> Type : AdditionalTypes) { // We use the first available source. There is guaranteed to be one, although there could be multiple. FToolMenuSection& Section = DynamicMenu->FindOrAddSection(NAME_None); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([ContextObject, Type](const FToolMenuContext& Context) { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } if(ParentViewModel->CanContain(Type).bResult) { ParentViewModel->AddChild(Type); } }); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([ContextObject, Type](const FToolMenuContext& Context) { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } return ParentViewModel->CanContain(Type).bResult; }); TAttribute<FText> TooltipAttribute = TAttribute<FText>::CreateLambda([ContextObject, Type]() { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } if(TOptional<FText> DynamicText = ParentViewModel->CanContain(Type).UserFeedback) { FText BaseText = FText::AsCultureInvariant("{0}\n\n{1}"); FText Text = DynamicText.GetValue(); return FText::FormatOrdered(BaseText, Type->GetToolTipText(), Text); } return Type->GetToolTipText(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(Type->GetFName(), Type->GetDisplayNameText(), TooltipAttribute, FSlateIconFinder::FindIconForClass(Type), UIAction); Section.AddEntry(Entry); } }))
1864 Объявляет — UDataHierarchyEditorMenuContext* MenuContext = NewObject<UDataHierarchyEditorMenuContext>();
1865 Записывает в MenuContext->Widget значение SharedThis(this)
1867 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(MenuContext))
```

<a id="sym-1023661"></a>

## SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1777 · function

```
SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402(UToolMenu* DynamicMenu)
```

Лямбда AST · строки 1777–1861

```
1776 Захват лямбды — []
1778 Объявляет — UDataHierarchyEditorMenuContext* ContextObject = DynamicMenu->Context.FindContext<UDataHierarchyEditorMenuContext>();
1779 Если (!ensure(ContextObject))
1781   Завершает вызов без значения
1784 Объявляет — TArray<TSubclassOf<UHierarchyElement>> AdditionalTypes = ContextObject->Widget.Pin()->HierarchyViewModel->GetAdditionalTypesToAddInUi();
1785 Перебор — for(TSubclassOf<UHierarchyElement> Type : AdditionalTypes)
1788   Объявляет — FToolMenuSection& Section = DynamicMenu->FindOrAddSection(NAME_None);
1790   Объявляет — FToolUIAction UIAction;
1791   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([ContextObject, Type](const FToolMenuContext& Context) { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } if(ParentViewModel->CanContain(Type).bResult) { ParentViewModel->AddChild(Type); } })
1812   Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([ContextObject, Type](const FToolMenuContext& Context) { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } return ParentViewModel->CanContain(Type).bResult; })
1831   Объявляет — TAttribute<FText> TooltipAttribute = TAttribute<FText>::CreateLambda([ContextObject, Type]() { TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin(); TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems; DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems); TSharedPtr<FHierarchyElementViewModel> ParentViewModel; if(SelectedItems.Num() == 1) { ParentViewModel = SelectedItems[0]; } else { ParentViewModel = DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel(); } if(TOptional<FText> DynamicText = ParentViewModel->CanContain(Type).UserFeedback) { FText BaseText = FText::AsCultureInvariant("{0}\n\n{1}"); FText Text = DynamicText.GetValue(); return FText::FormatOrdered(BaseText, Type->GetToolTipText(), Text); } return Type->GetToolTipText(); });
1858   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry(Type->GetFName(), Type->GetDisplayNameText(), TooltipAttribute, FSlateIconFinder::FindIconForClass(Type), UIAction);
1859   Вызывает Section.AddEntry(Entry)
```

<a id="sym-1023662"></a>

## SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1502

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1792 · function

```
SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1502(const FToolMenuContext& Context)
```

Лямбда AST · строки 1792–1811

```
1791 Захват лямбды — [ContextObject, Type]
1793 Объявляет — TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin();
1794 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems;
1795 Вызывает DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems)
1797 Объявляет — TSharedPtr<FHierarchyElementViewModel> ParentViewModel;
1798 Если (SelectedItems.Num() == 1)
1800   Записывает в ParentViewModel значение SelectedItems[0]
1802 Иначе
1804   Записывает в ParentViewModel значение DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel()
1807 Если (ParentViewModel->CanContain(Type).bResult)
1809   Вызывает ParentViewModel->AddChild(Type)
```

<a id="sym-1023663"></a>

## SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1602

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1813 · function

```
SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1602(const FToolMenuContext& Context)
```

Лямбда AST · строки 1813–1829

```
1812 Захват лямбды — [ContextObject, Type]
1814 Объявляет — TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin();
1815 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems;
1816 Вызывает DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems)
1818 Объявляет — TSharedPtr<FHierarchyElementViewModel> ParentViewModel;
1819 Если (SelectedItems.Num() == 1)
1821   Записывает в ParentViewModel значение SelectedItems[0]
1823 Иначе
1825   Записывает в ParentViewModel значение DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel()
1828 Возвращает ParentViewModel->CanContain(Type).bResult
```

<a id="sym-1023664"></a>

## SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1702

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1832 · function

```
SDataHierarchyEditor::OnGetCustomAddContent::__anon0b2a2dde1402::__anon0b2a2dde1702()
```

Лямбда AST · строки 1832–1856

```
1831 Захват лямбды — [ContextObject, Type]
1833 Объявляет — TSharedPtr<SDataHierarchyEditor> DataHierarchyEditor = ContextObject->Widget.Pin();
1834 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> SelectedItems;
1835 Вызывает DataHierarchyEditor->HierarchyTreeView->GetSelectedItems(SelectedItems)
1837 Объявляет — TSharedPtr<FHierarchyElementViewModel> ParentViewModel;
1839 Если (SelectedItems.Num() == 1)
1841   Записывает в ParentViewModel значение SelectedItems[0]
1843 Иначе
1845   Записывает в ParentViewModel значение DataHierarchyEditor->HierarchyViewModel->GetHierarchyRootViewModel()
1848 Если (TOptional<FText> DynamicText = ParentViewModel->CanContain(Type).UserFeedback)
1850   Объявляет — FText BaseText = FText::AsCultureInvariant("{0}\n\n{1}");
1851   Объявляет — FText Text = DynamicText.GetValue();
1852   Возвращает FText::FormatOrdered(BaseText, Type->GetToolTipText(), Text)
1855 Возвращает Type->GetToolTipText()
```

<a id="sym-1023665"></a>

## SDataHierarchyEditor::SetActiveSourceSection

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1871 · function

```
void SDataHierarchyEditor::SetActiveSourceSection(TSharedPtr<FHierarchySectionViewModel> Section)
```

AST · строки 1871–1881

```
1873 Если (HierarchyViewModel->SupportsSourcePanel() == false)
1875   Завершает вызов без значения
1878 Записывает в ActiveSourceSection значение Section
1879 Вызывает RefreshSourceView(true)
1880 Вызывает OnSourceSectionActivated(Section)
```

<a id="sym-1023666"></a>

## SDataHierarchyEditor::GetActiveSourceSection

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1883 · function

```
TSharedPtr<FHierarchySectionViewModel> SDataHierarchyEditor::GetActiveSourceSection() const
```

AST · строки 1883–1886

```
1885 Возвращает ActiveSourceSection.IsValid() ? ActiveSourceSection.Pin() : nullptr
```

<a id="sym-1023667"></a>

## SDataHierarchyEditor::GetActiveSourceSectionData

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1888 · function

```
UHierarchySection * SDataHierarchyEditor::GetActiveSourceSectionData() const
```

AST · строки 1888–1891

```
1890 Возвращает ActiveSourceSection.IsValid() ? ActiveSourceSection.Pin()->GetDataMutable<UHierarchySection>() : nullptr
```

<a id="sym-1023668"></a>

## SDataHierarchyEditor::OnSelectionChanged

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 1893 · function

```
void SDataHierarchyEditor::OnSelectionChanged(TSharedPtr<FHierarchyElementViewModel> SelectedHierarchyElement,ESelectInfo::Type Type) const
```

AST · строки 1893–2055

```
1897 Если (bIsUpdatingSelection)
1899   Завершает вызов без значения
1901 Объявляет — TGuardValue<bool> SelectionGuard(bIsUpdatingSelection, true);
1903 Вызывает SelectedDetailsPanelItemViewModels.Reset()
1904 Если (!DetailsPanel.IsValid())
1906   Завершает вызов без значения
1910 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> AllSelected;
1911 Объявляет — bool bIsFromHierarchy = true;
1913 Если (SelectedHierarchyElement.IsValid())
1916   Если (SelectedHierarchyElement->GetData()->IsA<UHierarchySection>())
1918     Вызывает HierarchyTreeView->ClearSelection()
1919     Записывает в AllSelected значение {SelectedHierarchyElement}
1921   Иначе
1921     Если (SelectedHierarchyElement->IsForHierarchy())
1923       Записывает в AllSelected значение HierarchyTreeView->GetSelectedItems()
1924       Если (HierarchyViewModel->SupportsSourcePanel())
1926         Вызывает SourceTreeView->ClearSelection()
1929     Иначе
1931       Записывает в bIsFromHierarchy значение false
1932       Записывает в AllSelected значение HierarchyViewModel->SupportsSourcePanel() ? SourceTreeView->GetSelectedItems() : TArray<TSharedPtr<FHierarchyElementViewModel>>()
1933       Вызывает HierarchyTreeView->ClearSelection()
1938 Если (!HierarchyViewModel->SupportsMultiEditInDetailsPanel() && AllSelected.Num() > 1)
1940   Записывает в AllSelected значение {SelectedHierarchyElement}
1944 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> EditableElements;
1945 Объявляет — TArray<UObject*> ObjectsForEditing;
1946 Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Element : AllSelected)
1948   Если (Element.IsValid() && Element->AllowEditingInDetailsPanel())
1950     Объявляет — UObject* Obj = Element->GetObjectForEditing();
1951     Если (Obj)
1953       Вызывает Obj->SetFlags(RF_Transactional)
1954       Вызывает ObjectsForEditing.Add(Obj)
1955       Вызывает EditableElements.Add(Element)
1961 Если (EditableElements.IsEmpty() && HierarchyViewModel->SelectRootInsteadOfNone())
1963   Объявляет — TSharedPtr<FHierarchyRootViewModel> RootVM = HierarchyViewModel->GetHierarchyRootViewModel();
1964   Объявляет — UObject* RootObj = RootVM->GetObjectForEditing();
1965   Если (RootObj)
1967     Вызывает RootObj->SetFlags(RF_Transactional)
1968     Вызывает ObjectsForEditing.Add(RootObj)
1969     Вызывает EditableElements.Add(RootVM)
1973 Если (ObjectsForEditing.Num() > 0)
1975   Если (ObjectsForEditing.Num() == 1)
1977     Вызывает DetailsPanel->SetObject(ObjectsForEditing[0])
1979   Иначе
1981     Вызывает DetailsPanel->SetObjects(ObjectsForEditing)
1984   Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Element : EditableElements)
1986     Вызывает SelectedDetailsPanelItemViewModels.Add(Element)
1989 Иначе
1991   Вызывает DetailsPanel->SetObject(nullptr)
1996 Если (DetailsPanel.IsValid() && OnGenerateCustomDetailsPanelNameWidget.IsBound() && EditableElements.Num() > 0)
1998   Объявляет — TSharedPtr<FHierarchyElementViewModel> PrimaryElement = EditableElements[0];
2000   Объявляет — TSharedRef<SHorizontalBox> NameWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Lock")) .Visibility(PrimaryElement->IsEditableByUser().bResult ? EVisibility::Collapsed : EVisibility::Visible) .ToolTipText(PrimaryElement->IsEditableByUser().UserFeedback.Get(FText::GetEmpty())) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ OnGenerateCustomDetailsPanelNameWidget.Execute(PrimaryElement) ];
2021   Если (EditableElements.Num() > 1)
2023     Объявляет — TSharedRef<SVerticalBox> TooltipContent = SNew(SVerticalBox);
2024     Перебор — for(const TSharedPtr<FHierarchyElementViewModel>& Element : EditableElements)
2026       Операция — TooltipContent->AddSlot() .AutoHeight() .Padding(1.f) [ OnGenerateCustomDetailsPanelNameWidget.Execute(Element) ]
2034     Объявляет — TSharedRef<SToolTip> BadgeTooltip = SNew(SToolTip) [ TooltipContent ];
2039     Операция — NameWidget->AddSlot() .AutoWidth() .Padding(4.f, 0.f, 2.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("DataHierarchyEditor", "MultiSelectBadge", "(+{0})"), EditableElements.Num() - 1)) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("SmallText")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTip(BadgeTooltip) ]
2052   Объявляет — TSharedRef<SWidget> NameWidgetAsWidget = NameWidget;
2053   Вызывает DetailsPanel->SetNameAreaCustomContent(NameWidgetAsWidget)
```

<a id="sym-1023669"></a>

## SDataHierarchyEditor::RunSourceSearch

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2057 · function

```
void SDataHierarchyEditor::RunSourceSearch()
```

AST · строки 2057–2063

```
2059 Если (!SourceSearchBox->GetText().IsEmpty())
2061   Вызывает OnSourceSearchTextChanged(SourceSearchBox->GetText())
```

<a id="sym-1023670"></a>

## SDataHierarchyEditor::OnSourceSearchTextChanged

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2065 · function

```
void SDataHierarchyEditor::OnSourceSearchTextChanged(const FText & Text)
```

AST · строки 2065–2096

```
2067 Вызывает SourceSearchResults.Empty()
2068 Вызывает FocusedSearchResult.Reset()
2069 Вызывает SourceTreeView->ClearSelection()
2071 Если (!Text.IsEmpty())
2073   Объявляет — FString TextAsString = Text.ToString();
2073   Операция — ;
2075   Объявляет — TArray<FSearchItem> SearchItems;
2076   Вызывает GenerateSearchItems(SourceRootViewModel.ToSharedRef(), {}, SearchItems)
2078   Перебор — for(const FSearchItem& SearchItem : SearchItems)
2080     Перебор — for(const FString& SearchTerm : SearchItem.GetEntry()->GetSearchTerms())
2082       Если (SearchTerm.Contains(TextAsString))
2084         Вызывает SourceSearchResults.Add(SearchItem)
2089   Вызывает ExpandSourceSearchResults()
2090   Вызывает SelectNextSourceSearchResult()
2092 Иначе
2094   Вызывает SourceTreeView->ClearExpandedItems()
```

<a id="sym-1023671"></a>

## SDataHierarchyEditor::OnSourceSearchTextCommitted

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2098 · function

```
void SDataHierarchyEditor::OnSourceSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 2098–2112

```
2100 Объявляет — bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
2101 Если (CommitType == ETextCommit::OnEnter)
2103   Если (bIsShiftDown == false)
2105     Вызывает SelectNextSourceSearchResult()
2107   Иначе
2109     Вызывает SelectPreviousSourceSearchResult()
```

<a id="sym-1023672"></a>

## SDataHierarchyEditor::OnSearchButtonClicked

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2114 · function

```
void SDataHierarchyEditor::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

AST · строки 2114–2124

```
2116 Если (SearchDirection == SSearchBox::Next)
2118   Вызывает SelectNextSourceSearchResult()
2120 Иначе
2122   Вызывает SelectPreviousSourceSearchResult()
```

<a id="sym-1023673"></a>

## SDataHierarchyEditor::GenerateSearchItems

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2126 · function

```
void SDataHierarchyEditor::GenerateSearchItems(TSharedRef<FHierarchyElementViewModel> Root,TArray<TSharedPtr<FHierarchyElementViewModel>> ParentChain,TArray<FSearchItem> & OutSearchItems)
```

AST · строки 2126–2135

```
2128 Объявляет — const TArray<TSharedPtr<FHierarchyElementViewModel>> FilteredChildren = Root->GetFilteredChildren();
2129 Вызывает ParentChain.Add(Root)
2130 Вызывает OutSearchItems.Add(FSearchItem{ParentChain})
2131 Перебор — for(TSharedPtr<FHierarchyElementViewModel> Child : FilteredChildren)
2133   Вызывает GenerateSearchItems(Child.ToSharedRef(), ParentChain, OutSearchItems)
```

<a id="sym-1023674"></a>

## SDataHierarchyEditor::ExpandSourceSearchResults

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2137 · function

```
void SDataHierarchyEditor::ExpandSourceSearchResults()
```

AST · строки 2137–2148

```
2139 Вызывает SourceTreeView->ClearExpandedItems()
2141 Перебор — for(FSearchItem& SearchResult : SourceSearchResults)
2143   Перебор — for(TSharedPtr<FHierarchyElementViewModel>& EntryInPath : SearchResult.Path)
2145     Вызывает SourceTreeView->SetItemExpansion(EntryInPath, true)
```

<a id="sym-1023675"></a>

## SDataHierarchyEditor::SelectNextSourceSearchResult

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2150 · function

```
void SDataHierarchyEditor::SelectNextSourceSearchResult()
```

AST · строки 2150–2177

```
2152 Если (SourceSearchResults.IsEmpty())
2154   Завершает вызов без значения
2157 Если (!FocusedSearchResult.IsSet())
2159   Записывает в FocusedSearchResult значение SourceSearchResults[0]
2161 Иначе
2163   Объявляет — int32 CurrentSearchResultIndex = SourceSearchResults.Find(FocusedSearchResult.GetValue());
2164   Если (SourceSearchResults.IsValidIndex(CurrentSearchResultIndex+1))
2166     Записывает в FocusedSearchResult значение SourceSearchResults[CurrentSearchResultIndex+1]
2168   Иначе
2170     Записывает в FocusedSearchResult значение SourceSearchResults[0]
2174 Вызывает SourceTreeView->ClearSelection()
2175 Вызывает SourceTreeView->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry())
2176 Вызывает SourceTreeView->SetItemSelection(FocusedSearchResult.GetValue().GetEntry(), true)
```

<a id="sym-1023676"></a>

## SDataHierarchyEditor::SelectPreviousSourceSearchResult

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2179 · function

```
void SDataHierarchyEditor::SelectPreviousSourceSearchResult()
```

AST · строки 2179–2206

```
2181 Если (SourceSearchResults.IsEmpty())
2183   Завершает вызов без значения
2186 Если (!FocusedSearchResult.IsSet())
2188   Записывает в FocusedSearchResult значение SourceSearchResults[0]
2190 Иначе
2192   Объявляет — int32 CurrentSearchResultIndex = SourceSearchResults.Find(FocusedSearchResult.GetValue());
2193   Если (SourceSearchResults.IsValidIndex(CurrentSearchResultIndex-1))
2195     Записывает в FocusedSearchResult значение SourceSearchResults[CurrentSearchResultIndex-1]
2197   Иначе
2199     Записывает в FocusedSearchResult значение SourceSearchResults[SourceSearchResults.Num()-1]
2203 Вызывает SourceTreeView->ClearSelection()
2204 Вызывает SourceTreeView->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry())
2205 Вызывает SourceTreeView->SetItemSelection(FocusedSearchResult.GetValue().GetEntry(), true)
```

<a id="sym-1023677"></a>

## SDataHierarchyEditor::GetSearchResultData

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2208 · function

```
TOptional<SSearchBox::FSearchResultData> SDataHierarchyEditor::GetSearchResultData() const
```

AST · строки 2208–2229

```
2210 Если (SourceSearchResults.Num() > 0)
2212   Объявляет — SSearchBox::FSearchResultData SearchResultData;
2213   Записывает в SearchResultData.NumSearchResults значение SourceSearchResults.Num()
2215   Если (FocusedSearchResult.IsSet())
2218     Записывает в SearchResultData.CurrentSearchResultIndex значение SourceSearchResults.Find(FocusedSearchResult.GetValue()) + 1
2220   Иначе
2222     Записывает в SearchResultData.CurrentSearchResultIndex значение INDEX_NONE
2225   Возвращает SearchResultData
2228 Возвращает TOptional<SSearchBox::FSearchResultData>()
```

<a id="sym-1023678"></a>

## SDataHierarchyEditor::ExpandEntriesByDefault

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2231 · function

```
void SDataHierarchyEditor::ExpandEntriesByDefault(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

AST · строки 2231–2249

```
2233 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> EntriesToProcess(TreeView->GetRootItems());
2234 Цикл с условием — while (EntriesToProcess.Num() > 0)
2236   Объявляет — TSharedPtr<FHierarchyElementViewModel> EntryToProcess = EntriesToProcess[0];
2237   Вызывает EntriesToProcess.RemoveAtSwap(0)
2239   Если (EntryToProcess->IsExpandedByDefault())
2241     Вызывает TreeView->SetItemExpansion(EntryToProcess, true)
2242     Вызывает EntriesToProcess.Append(EntryToProcess->GetFilteredChildren())
2244   Иначе
2246     Вызывает TreeView->SetItemExpansion(EntryToProcess, false)
```

<a id="sym-1023679"></a>

## SDataHierarchyEditor::SaveExpansionState

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2251 · function

```
void SDataHierarchyEditor::SaveExpansionState(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

AST · строки 2251–2275

```
2253 Вызывает SavedExpansionByIdentity.Reset()
2254 Вызывает SavedExpansionByObjectKey.Reset()
2256 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> EntriesToProcess(TreeView->GetRootItems());
2257 Цикл с условием — while (EntriesToProcess.Num() > 0)
2259   Объявляет — TSharedPtr<FHierarchyElementViewModel> Entry = EntriesToProcess[0];
2260   Вызывает EntriesToProcess.RemoveAtSwap(0)
2262   Объявляет — const bool bIsExpanded = TreeView->IsItemExpanded(Entry);
2263   Объявляет — const FHierarchyElementIdentity Identity = Entry->GetData()->GetPersistentIdentity();
2264   Если (Identity.IsValid())
2266     Вызывает SavedExpansionByIdentity.Add(Identity, bIsExpanded)
2268   Иначе
2270     Вызывает SavedExpansionByObjectKey.Add(TObjectKey<const UHierarchyElement>(Entry->GetData()), bIsExpanded)
2273   Вызывает EntriesToProcess.Append(Entry->GetFilteredChildren())
```

<a id="sym-1023680"></a>

## SDataHierarchyEditor::RestoreExpansionState

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2277 · function

```
void SDataHierarchyEditor::RestoreExpansionState(TSharedPtr<STreeView<TSharedPtr<FHierarchyElementViewModel>>> TreeView) const
```

AST · строки 2277–2310

```
2279 Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> EntriesToProcess(TreeView->GetRootItems());
2280 Цикл с условием — while (EntriesToProcess.Num() > 0)
2282   Объявляет — TSharedPtr<FHierarchyElementViewModel> Entry = EntriesToProcess[0];
2283   Вызывает EntriesToProcess.RemoveAtSwap(0)
2285   Объявляет — bool bShouldExpand = Entry->IsExpandedByDefault();
2287   Объявляет — const FHierarchyElementIdentity Identity = Entry->GetData()->GetPersistentIdentity();
2288   Если (Identity.IsValid())
2290     Если (const bool* SavedState = SavedExpansionByIdentity.Find(Identity))
2292       Записывает в bShouldExpand значение *SavedState
2295   Иначе
2297     Если (const bool* SavedState = SavedExpansionByObjectKey.Find(TObjectKey<const UHierarchyElement>(Entry->GetData())))
2299       Записывает в bShouldExpand значение *SavedState
2303   Вызывает TreeView->SetItemExpansion(Entry, bShouldExpand)
2305   Если (TreeView->IsItemExpanded(Entry))
2307     Вызывает EntriesToProcess.Append(Entry->GetFilteredChildren())
```

<a id="sym-1023681"></a>

## SDataHierarchyEditor::HandleHierarchyRootDrop

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2312 · function

```
FReply SDataHierarchyEditor::HandleHierarchyRootDrop(const FGeometry & Geometry,const FDragDropEvent & DragDropEvent) const
```

AST · строки 2312–2333

```
2314 Если (TSharedPtr<FHierarchyDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
2316   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = DragDropOp->GetDragContext().GetTopLevelEntries();
2318   Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_MultiDropOnRoot", "Dropped items on root"));
2320   Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
2322     Объявляет — TSharedPtr<FHierarchyElementViewModel> DroppedElement = Entry.Element.Pin();
2323     Если (DroppedElement.IsValid())
2325       Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->OnDroppedOn(DroppedElement, EItemDropZone::OntoItem)
2329   Возвращает FReply::Handled()
2332 Возвращает FReply::Unhandled()
```

<a id="sym-1023682"></a>

## SDataHierarchyEditor::CanDropOnRoot

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2335 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback SDataHierarchyEditor::CanDropOnRoot(TSharedPtr<FHierarchyElementViewModel> DraggedItem) const
```

AST · строки 2335–2338

```
2337 Возвращает HierarchyViewModel->GetHierarchyRootViewModel()->CanDropOn(DraggedItem, EItemDropZone::OntoItem)
```

<a id="sym-1023683"></a>

## SDataHierarchyEditor::OnCanDropOnRoot

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2340 · function

```
bool SDataHierarchyEditor::OnCanDropOnRoot(TSharedPtr<FDragDropOperation> DragDropOperation) const
```

AST · строки 2340–2358

```
2342 Если (DragDropOperation->IsOfType<FHierarchyDragDropOp>())
2344   Объявляет — TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = StaticCastSharedPtr<FHierarchyDragDropOp>(DragDropOperation);
2345   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
2346   Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
2348     Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedItem = Entry.Element.Pin();
2349     Если (!DraggedItem.IsValid() || !CanDropOnRoot(DraggedItem).bResult)
2351       Возвращает false
2354   Возвращает TopLevelEntries.Num() > 0
2357 Возвращает false
```

<a id="sym-1023684"></a>

## SDataHierarchyEditor::OnRootDragEnter

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2360 · function

```
void SDataHierarchyEditor::OnRootDragEnter(const FDragDropEvent & DragDropEvent) const
```

AST · строки 2360–2375

```
2362 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
2364   Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
2365   Если (TopLevelEntries.Num() == 1)
2367     Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback CanPerformActionResults = CanDropOnRoot(TopLevelEntries[0].Element.Pin());
2368     Вызывает HierarchyDragDropOp->SetDescription(CanPerformActionResults.UserFeedback.Get(FText::GetEmpty()))
2370   Иначе
2370     Если (TopLevelEntries.Num() > 1)
2372       Вызывает HierarchyDragDropOp->SetDescription(FText::Format(NSLOCTEXT("DataHierarchyEditor", "MultiDropOnRoot", "Add {0} items to root"), TopLevelEntries.Num()))
```

<a id="sym-1023685"></a>

## SDataHierarchyEditor::OnRootDragLeave

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2377 · function

```
void SDataHierarchyEditor::OnRootDragLeave(const FDragDropEvent & DragDropEvent) const
```

AST · строки 2377–2383

```
2379 Если (TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
2381   Вызывает HierarchyDragDropOp->SetDescription(FText::GetEmpty())
```

<a id="sym-1023686"></a>

## SDataHierarchyEditor::GetRootIconColor

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2385 · function

```
FSlateColor SDataHierarchyEditor::GetRootIconColor() const
```

AST · строки 2385–2410

```
2387 Если (FSlateApplication::Get().IsDragDropping())
2389   Если (FSlateApplication::Get().GetDragDroppingContent()->IsOfType<FHierarchyDragDropOp>())
2391     Объявляет — TSharedPtr<FHierarchyDragDropOp> HierarchyDragDropOp = StaticCastSharedPtr<FHierarchyDragDropOp>(FSlateApplication::Get().GetDragDroppingContent());
2392     Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = HierarchyDragDropOp->GetDragContext().GetTopLevelEntries();
2393     Объявляет — bool bAllCanDrop = TopLevelEntries.Num() > 0;
2394     Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
2396       Если (!Entry.Element.IsValid() || !CanDropOnRoot(Entry.Element.Pin()).bResult)
2398         Записывает в bAllCanDrop значение false
2399         Выходит из ближайшего цикла или switch — break;
2402     Если (bAllCanDrop)
2404       Возвращает FLinearColor(0.8f, 0.8f, 0.8f, 0.8f)
2409 Возвращает FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)
```

<a id="sym-1023687"></a>

## SDataHierarchyEditor::NotifyPostChange

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2412 · function

```
void SDataHierarchyEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 2412–2471

```
2414 Объявляет — const UObject* EditedObject = PropertyChangedEvent.GetObjectBeingEdited(0);
2416 Объявляет — TSharedPtr<FHierarchyElementViewModel> MatchingViewModel;
2418 Если (EditedObject->IsA<UHierarchySection>())
2420   Если (SourceRootViewModel.IsValid())
2422     Объявляет — TSharedPtr<FHierarchySectionViewModel>* FoundSourceSectionViewModel = SourceRootViewModel->GetSectionViewModels().FindByPredicate([EditedObject](TSharedPtr<FHierarchySectionViewModel> Candidate) { return Candidate->GetSectionData() == EditedObject; });
2427     Если (FoundSourceSectionViewModel)
2429       Записывает в MatchingViewModel значение *FoundSourceSectionViewModel
2433   Объявляет — TSharedPtr<FHierarchySectionViewModel>* FoundHierarchySectionViewModel = HierarchyViewModel->GetHierarchyRootViewModel()->GetSectionViewModels().FindByPredicate([EditedObject](TSharedPtr<FHierarchySectionViewModel> Candidate) { return Candidate->GetSectionData() == EditedObject; });
2438   Если (FoundHierarchySectionViewModel)
2440     Записывает в MatchingViewModel значение *FoundHierarchySectionViewModel
2444 Иначе
2446   Если (SourceRootViewModel.IsValid())
2448     Если (TSharedPtr<FHierarchyElementViewModel> FoundSourceViewModel = SourceRootViewModel->FindViewModelForObject(PropertyChangedEvent.GetObjectBeingEdited(0), true))
2450       Записывает в MatchingViewModel значение FoundSourceViewModel
2454   Если (TSharedPtr<FHierarchyElementViewModel> FoundHierarchyViewModel = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForObject(PropertyChangedEvent.GetObjectBeingEdited(0), true))
2456     Записывает в MatchingViewModel значение FoundHierarchyViewModel
2460 Если (MatchingViewModel.IsValid())
2462   Вызывает MatchingViewModel->PostEditChange(PropertyChangedEvent, PropertyThatChanged)
2464   Объявляет — TInstancedStruct<FHierarchyChangedPayload_ElementPropertyChanged> Payload = TInstancedStruct<FHierarchyChangedPayload_ElementPropertyChanged>::Make();
2465   Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementPropertyChanged>().ElementViewModel значение MatchingViewModel
2466   Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementPropertyChanged>().PropertyChangedEvent значение &PropertyChangedEvent
2467   Записывает в Payload.GetMutable<FHierarchyChangedPayload_ElementPropertyChanged>().PropertyThatChanged значение PropertyThatChanged
2469   Вызывает HierarchyViewModel->OnHierarchyChanged(Payload)
```

<a id="sym-1023688"></a>

## SDataHierarchyEditor::NotifyPostChange::__anon0b2a2dde1802

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2423 · function

```
SDataHierarchyEditor::NotifyPostChange::__anon0b2a2dde1802(TSharedPtr<FHierarchySectionViewModel> Candidate)
```

Лямбда AST · строки 2423–2425

```
2422 Захват лямбды — [EditedObject]
2424 Возвращает Candidate->GetSectionData() == EditedObject
```

<a id="sym-1023689"></a>

## SDataHierarchyEditor::NotifyPostChange::__anon0b2a2dde1902

Source/Editor/DataHierarchyEditor/Private/Widgets/SDataHierarchyEditor.cpp, строка 2434 · function

```
SDataHierarchyEditor::NotifyPostChange::__anon0b2a2dde1902(TSharedPtr<FHierarchySectionViewModel> Candidate)
```

Лямбда AST · строки 2434–2436

```
2433 Захват лямбды — [EditedObject]
2435 Возвращает Candidate->GetSectionData() == EditedObject
```

<a id="sym-1023690"></a>

## FHierarchyElementIdentity::FHierarchyElementIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 16 · function

```
FHierarchyElementIdentity::FHierarchyElementIdentity()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1023691"></a>

## FHierarchyElementIdentity::FHierarchyElementIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 17 · function

```
FHierarchyElementIdentity::FHierarchyElementIdentity(TArray<FGuid> InGuids,TArray<FName> InNames)
```

AST · строки 17–17

```
17 Инициализирует — : Guids(InGuids), Names(InNames)
17 Пустое тело функции.
```

<a id="sym-1023692"></a>

## FHierarchyElementIdentity::IsValid

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 27 · function

```
bool FHierarchyElementIdentity::IsValid() const
```

AST · строки 27–30

```
29 Возвращает Guids.Num() > 0 || Names.Num() > 0
```

<a id="sym-1023693"></a>

## FHierarchyElementIdentity::operator ==

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 32 · function

```
bool FHierarchyElementIdentity::operator ==(const FHierarchyElementIdentity & OtherIdentity) const
```

AST · строки 32–56

```
34 Если (Guids.Num() != OtherIdentity.Guids.Num() || Names.Num() != OtherIdentity.Names.Num())
36   Возвращает false
39 Цикл — for(int32 GuidIndex = 0; GuidIndex < Guids.Num(); GuidIndex++)
41   Если (Guids[GuidIndex] != OtherIdentity.Guids[GuidIndex])
43     Возвращает false
47 Цикл — for(int32 NameIndex = 0; NameIndex < Names.Num(); NameIndex++)
49   Если (!Names[NameIndex].IsEqual(OtherIdentity.Names[NameIndex]))
51     Возвращает false
55 Возвращает true
```

<a id="sym-1023694"></a>

## FHierarchyElementIdentity::operator !=

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 58 · function

```
bool FHierarchyElementIdentity::operator !=(const FHierarchyElementIdentity & OtherIdentity) const
```

AST · строки 58–61

```
60 Возвращает !(*this == OtherIdentity)
```

<a id="sym-1023695"></a>

## GetTypeHash

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 64 · function

```
uint32 GetTypeHash(const FHierarchyElementIdentity & Identity)
```

AST · строки 64–79

```
66 Объявляет — uint32 Hash = 0;
68 Перебор — for(const FGuid& Guid : Identity.Guids)
70   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Guid))
73 Перебор — for(const FName& Name : Identity.Names)
75   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Name))
78 Возвращает Hash
```

<a id="sym-1023696"></a>

## FDataHierarchyElementMetaData::FDataHierarchyElementMetaData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 86 · function

```
FDataHierarchyElementMetaData::FDataHierarchyElementMetaData()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1023697"></a>

## FDataHierarchyElementMetaData_SectionAssociation::FDataHierarchyElementMetaData_SectionAssociation

Source/Editor/DataHierarchyEditor/Public/DataHierarchyCommonTypes.h, строка 94 · function

```
FDataHierarchyElementMetaData_SectionAssociation::FDataHierarchyElementMetaData_SectionAssociation()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1023698"></a>

## UHierarchyElement::UHierarchyElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 80 · prototype

```
UE_API UHierarchyElement::UHierarchyElement()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023403)

<a id="sym-1023699"></a>

## UHierarchyElement::~UHierarchyElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 81 · prototype

```
UHierarchyElement::~UHierarchyElement()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023700"></a>

## UHierarchyElement::GetChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 83 · prototype

```
UE_API TConstArrayView<const TObjectPtr<UHierarchyElement>> UHierarchyElement::GetChildren() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023404)

<a id="sym-1023701"></a>

## UHierarchyElement::GetChildrenMutable

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 84 · function

```
TArray<TObjectPtr<UHierarchyElement>> & UHierarchyElement::GetChildrenMutable()
```

Границы Ctags · строки 84–84

```
84 Возвращает Children
```

<a id="sym-1023702"></a>

## UHierarchyElement::AddChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 87 · prototype

```
ChildClass * UHierarchyElement::AddChild()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023727)

<a id="sym-1023703"></a>

## UHierarchyElement::AddChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 90 · prototype

```
ChildClass * UHierarchyElement::AddChild(TSubclassOf<UHierarchyElement> Class,int32 InsertIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023728)

<a id="sym-1023704"></a>

## UHierarchyElement::FindChildWithIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 92 · prototype

```
UE_API UHierarchyElement * UHierarchyElement::FindChildWithIdentity(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023405)

<a id="sym-1023705"></a>

## UHierarchyElement::CopyAndAddItemAsChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 94 · prototype

```
UE_API UHierarchyElement * UHierarchyElement::CopyAndAddItemAsChild(const UHierarchyElement & ItemToCopy)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023407)

<a id="sym-1023706"></a>

## UHierarchyElement::CopyAndAddItemUnderParentIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 95 · prototype

```
UE_API UHierarchyElement * UHierarchyElement::CopyAndAddItemUnderParentIdentity(const UHierarchyElement & ItemToCopy,FHierarchyElementIdentity ParentIdentity)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023408)

<a id="sym-1023707"></a>

## UHierarchyElement::RemoveChildWithIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 98 · prototype

```
UE_API bool UHierarchyElement::RemoveChildWithIdentity(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023409)

Комментарий исходника

```
Remove a child with a given identity. Can be searched recursively. This function operates under the assumption there will be only one item with a given identity.
```

<a id="sym-1023708"></a>

## UHierarchyElement::DoesOneChildExist

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 101 · prototype

```
bool UHierarchyElement::DoesOneChildExist(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023729)

<a id="sym-1023709"></a>

## UHierarchyElement::GetChildrenOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 104 · prototype

```
void UHierarchyElement::GetChildrenOfType(TArray<ChildClass * > & Out,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023730)

<a id="sym-1023710"></a>

## UHierarchyElement::SortChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 107 · prototype

```
void UHierarchyElement::SortChildren(const PREDICATE_CLASS & Predicate,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023731)

<a id="sym-1023711"></a>

## UHierarchyElement::StableSortChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 110 · prototype

```
void UHierarchyElement::StableSortChildren(const PREDICATE_CLASS & Predicate,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023732)

<a id="sym-1023712"></a>

## UHierarchyElement::ToString

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 112 · function

```
FString UHierarchyElement::ToString() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает GetName()
```

<a id="sym-1023713"></a>

## UHierarchyElement::ToText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 113 · function

```
FText UHierarchyElement::ToText() const
```

AST · строки 113–113

```
113 Возвращает FText::FromString(ToString())
```

<a id="sym-1023714"></a>

## UHierarchyElement::SetIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 116 · function

```
void UHierarchyElement::SetIdentity(FHierarchyElementIdentity InIdentity)
```

Выполняет присваивание Identity из InIdentity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в Identity значение InIdentity
```

<a id="sym-1023715"></a>

## UHierarchyElement::GetPersistentIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 117 · function

```
FHierarchyElementIdentity UHierarchyElement::GetPersistentIdentity() const
```

AST · строки 117–117

```
117 Возвращает Identity
```

<a id="sym-1023716"></a>

## UHierarchyElement::GetParentIdentities

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 118 · prototype

```
UE_API TArray<FHierarchyElementIdentity> UHierarchyElement::GetParentIdentities() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023411)

<a id="sym-1023717"></a>

## UHierarchyElement::GetParentElements

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 119 · prototype

```
UE_API TArray<const TObjectPtr<UHierarchyElement>> UHierarchyElement::GetParentElements() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023412)

<a id="sym-1023718"></a>

## UHierarchyElement::Modify

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 122 · prototype

```
UE_API bool UHierarchyElement::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023413)

Комментарий исходника

```
Overridden modify method to also mark all children as modified
```

<a id="sym-1023719"></a>

## UHierarchyElement::HasMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 125 · prototype

```
bool UHierarchyElement::HasMetaDataOfType()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023733)

<a id="sym-1023720"></a>

## UHierarchyElement::FindMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 128 · prototype

```
const T * UHierarchyElement::FindMetaDataOfType() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023734)

<a id="sym-1023721"></a>

## UHierarchyElement::FindMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 131 · prototype

```
T * UHierarchyElement::FindMetaDataOfType()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023735)

<a id="sym-1023722"></a>

## UHierarchyElement::FindMetaDataOfTypeOrDefault

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 134 · prototype

```
T UHierarchyElement::FindMetaDataOfTypeOrDefault() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023736)

<a id="sym-1023723"></a>

## UHierarchyElement::FindOrAddMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 137 · prototype

```
T * UHierarchyElement::FindOrAddMetaDataOfType()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023737)

<a id="sym-1023724"></a>

## UHierarchyElement::DeleteMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 140 · prototype

```
bool UHierarchyElement::DeleteMetaDataOfType()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023738)

<a id="sym-1023725"></a>

## UHierarchyElement::Serialize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 143 · prototype

```
UE_API void UHierarchyElement::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023414)

<a id="sym-1023726"></a>

## UHierarchyElement::PostLoad

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 144 · prototype

```
UE_API void UHierarchyElement::PostLoad()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023415)

<a id="sym-1023727"></a>

## UHierarchyElement::AddChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 162 · function

```
ChildClass * UHierarchyElement::AddChild()
```

AST · строки 162–170

```
164 Объявляет — ChildClass* NewChild = NewObject<ChildClass>(this);
165 Вызывает NewChild->SetFlags(RF_Transactional)
167 Вызывает GetChildrenMutable().Add(NewChild)
169 Возвращает NewChild
```

<a id="sym-1023728"></a>

## UHierarchyElement::AddChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 173 · function

```
ChildClass * UHierarchyElement::AddChild(TSubclassOf<UHierarchyElement> Class,int32 InsertIndex)
```

AST · строки 173–188

```
175 Объявляет — ChildClass* NewChild = NewObject<ChildClass>(this, Class);
176 Вызывает NewChild->SetFlags(RF_Transactional)
178 Если (InsertIndex == INDEX_NONE)
180   Вызывает GetChildrenMutable().Add(NewChild)
182 Иначе
184   Вызывает GetChildrenMutable().Insert(NewChild, InsertIndex)
187 Возвращает NewChild
```

<a id="sym-1023729"></a>

## UHierarchyElement::DoesOneChildExist

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 191 · function

```
bool UHierarchyElement::DoesOneChildExist(bool bRecursive) const
```

AST · строки 191–213

```
193 Перебор — for(UHierarchyElement* ChildElement : Children)
195   Если (ChildElement->IsA<ChildClass>())
197     Возвращает true
201 Если (bRecursive)
203   Перебор — for(UHierarchyElement* ChildElement : Children)
205     Если (ChildElement->DoesOneChildExist<ChildClass>(bRecursive))
207       Возвращает true
212 Возвращает false
```

<a id="sym-1023730"></a>

## UHierarchyElement::GetChildrenOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 216 · function

```
void UHierarchyElement::GetChildrenOfType(TArray<ChildClass * > & Out,bool bRecursive) const
```

AST · строки 216–233

```
218 Перебор — for(UHierarchyElement* ChildElement : Children)
220   Если (ChildElement->IsA<ChildClass>())
222     Вызывает Out.Add(Cast<ChildClass>(ChildElement))
226 Если (bRecursive)
228   Перебор — for(UHierarchyElement* ChildElement : Children)
230     Вызывает ChildElement->GetChildrenOfType<ChildClass>(Out, bRecursive)
```

<a id="sym-1023731"></a>

## UHierarchyElement::SortChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 236 · function

```
void UHierarchyElement::SortChildren(const PREDICATE_CLASS & Predicate,bool bRecursive)
```

AST · строки 236–247

```
238 Вызывает Children.Sort(Predicate)
240 Если (bRecursive)
242   Перебор — for(TObjectPtr<UHierarchyElement> ChildElement : Children)
244     Вызывает ChildElement->SortChildren(Predicate, bRecursive)
```

<a id="sym-1023732"></a>

## UHierarchyElement::StableSortChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 250 · function

```
void UHierarchyElement::StableSortChildren(const PREDICATE_CLASS & Predicate,bool bRecursive)
```

AST · строки 250–261

```
252 Вызывает Children.StableSort(Predicate)
254 Если (bRecursive)
256   Перебор — for(TObjectPtr<UHierarchyElement> ChildElement : Children)
258     Вызывает ChildElement->StableSortChildren(Predicate, bRecursive)
```

<a id="sym-1023733"></a>

## UHierarchyElement::HasMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 264 · function

```
bool UHierarchyElement::HasMetaDataOfType()
```

AST · строки 264–269

```
266 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
268 Возвращает MetaData.Contains(T::StaticStruct())
```

<a id="sym-1023734"></a>

## UHierarchyElement::FindMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 272 · function

```
const T * UHierarchyElement::FindMetaDataOfType() const
```

AST · строки 272–282

```
274 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
276 Если (MetaData.Contains(T::StaticStruct()))
278   Возвращает MetaData[T::StaticStruct()].template GetPtr<T>()
281 Возвращает nullptr
```

<a id="sym-1023735"></a>

## UHierarchyElement::FindMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 285 · function

```
T * UHierarchyElement::FindMetaDataOfType()
```

AST · строки 285–295

```
287 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
289 Если (MetaData.Contains(T::StaticStruct()))
291   Возвращает MetaData[T::StaticStruct()].template GetMutablePtr<T>()
294 Возвращает nullptr
```

<a id="sym-1023736"></a>

## UHierarchyElement::FindMetaDataOfTypeOrDefault

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 298 · function

```
T UHierarchyElement::FindMetaDataOfTypeOrDefault() const
```

AST · строки 298–309

```
300 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
301 Операция — static_assert(TIsConstructible<T>::Value, "T must be default constructible");
303 Если (MetaData.Contains(T::StaticStruct()))
305   Возвращает MetaData[T::StaticStruct()].template Get<T>()
308 Возвращает T()
```

<a id="sym-1023737"></a>

## UHierarchyElement::FindOrAddMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 312 · function

```
T * UHierarchyElement::FindOrAddMetaDataOfType()
```

AST · строки 312–322

```
314 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
316 Если (MetaData.Contains(T::StaticStruct()))
318   Возвращает MetaData[T::StaticStruct()].template GetMutablePtr<T>()
321 Возвращает MetaData.FindOrAdd(T::StaticStruct(), TInstancedStruct<T>::Make()).template GetMutablePtr<T>()
```

<a id="sym-1023738"></a>

## UHierarchyElement::DeleteMetaDataOfType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 325 · function

```
bool UHierarchyElement::DeleteMetaDataOfType()
```

AST · строки 325–335

```
327 Операция — static_assert(TIsDerivedFrom<T, FDataHierarchyElementMetaData>::IsDerived, "T must be derived from FDataHierarchyElementMetaData");
329 Если (MetaData.Contains(T::StaticStruct()))
331   Возвращает MetaData.Remove(T::StaticStruct()) != 0
334 Возвращает false
```

<a id="sym-1023739"></a>

## UHierarchySection::UHierarchySection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 344 · function

```
UHierarchySection::UHierarchySection()
```

AST · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-1023740"></a>

## UHierarchySection::SetSectionName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 346 · function

```
void UHierarchySection::SetSectionName(FName InSectionName)
```

Выполняет присваивание Section из InSectionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–346

```
346 Записывает в Section значение InSectionName
```

<a id="sym-1023741"></a>

## UHierarchySection::GetSectionName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 347 · function

```
FName UHierarchySection::GetSectionName() const
```

AST · строки 347–347

```
347 Возвращает Section
```

<a id="sym-1023742"></a>

## UHierarchySection::SetSectionNameAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 349 · prototype

```
UE_API void UHierarchySection::SetSectionNameAsText(const FText & Text)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023429)

<a id="sym-1023743"></a>

## UHierarchySection::GetSectionNameAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 350 · function

```
FText UHierarchySection::GetSectionNameAsText() const
```

Возвращает результат FText::FromName с аргументами Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает FText::FromName(Section)
```

<a id="sym-1023744"></a>

## UHierarchySection::SetTooltip

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 352 · function

```
void UHierarchySection::SetTooltip(const FText & InTooltip)
```

Выполняет присваивание Tooltip из InTooltip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–352

```
352 Записывает в Tooltip значение InTooltip
```

<a id="sym-1023745"></a>

## UHierarchySection::GetTooltip

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 353 · function

```
FText UHierarchySection::GetTooltip() const
```

AST · строки 353–353

```
353 Возвращает Tooltip
```

<a id="sym-1023746"></a>

## UHierarchySection::ToString

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 355 · function

```
FString UHierarchySection::ToString() const
```

Возвращает результат Section.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает Section.ToString()
```

<a id="sym-1023747"></a>

## UHierarchyRoot::UHierarchyRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 371 · function

```
UHierarchyRoot::UHierarchyRoot()
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-1023748"></a>

## UHierarchyRoot::~UHierarchyRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 372 · prototype

```
UHierarchyRoot::~UHierarchyRoot()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023749"></a>

## UHierarchyRoot::GetSectionData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 374 · function

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UHierarchyRoot::GetSectionData() const
```

AST · строки 374–374

```
374 Возвращает Sections
```

<a id="sym-1023750"></a>

## UHierarchyRoot::GetSectionDataMutable

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 375 · function

```
TArray<TObjectPtr<UHierarchySection>> & UHierarchyRoot::GetSectionDataMutable()
```

Границы Ctags · строки 375–375

```
375 Возвращает Sections
```

<a id="sym-1023751"></a>

## UHierarchyRoot::GetSectionNames

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 377 · prototype

```
UE_API TSet<FName> UHierarchyRoot::GetSectionNames() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023418)

<a id="sym-1023752"></a>

## UHierarchyRoot::GetSectionIndex

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 378 · prototype

```
UE_API int32 UHierarchyRoot::GetSectionIndex(UHierarchySection * Section) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023419)

<a id="sym-1023753"></a>

## UHierarchyRoot::FindSectionByIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 380 · prototype

```
UE_API UHierarchySection * UHierarchyRoot::FindSectionByIdentity(FHierarchyElementIdentity SectionIdentity)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023416)

<a id="sym-1023754"></a>

## UHierarchyRoot::DuplicateSectionFromOtherRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 382 · prototype

```
UE_API void UHierarchyRoot::DuplicateSectionFromOtherRoot(const UHierarchySection & SectionToCopy)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023417)

Комментарий исходника

```
This will copy the section element itself
```

<a id="sym-1023755"></a>

## UHierarchyRoot::EmptyAllData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 384 · prototype

```
UE_API void UHierarchyRoot::EmptyAllData()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023421)

<a id="sym-1023756"></a>

## UHierarchyRoot::Modify

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 386 · prototype

```
UE_API bool UHierarchyRoot::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023420)

<a id="sym-1023757"></a>

## UHierarchyRoot::Serialize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 388 · prototype

```
UE_API void UHierarchyRoot::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023422)

<a id="sym-1023758"></a>

## UHierarchyItem::UHierarchyItem

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 400 · function

```
UHierarchyItem::UHierarchyItem()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1023759"></a>

## UHierarchyItem::~UHierarchyItem

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 401 · prototype

```
UHierarchyItem::~UHierarchyItem()
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023760"></a>

## UHierarchyCategory::UHierarchyCategory

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 411 · function

```
UHierarchyCategory::UHierarchyCategory()
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-1023761"></a>

## UHierarchyCategory::UHierarchyCategory

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 412 · function

```
UHierarchyCategory::UHierarchyCategory(FName InCategory)
```

AST · строки 412–412

```
412 Инициализирует — : Category(InCategory)
412 Пустое тело функции.
```

<a id="sym-1023762"></a>

## UHierarchyCategory::SetCategoryName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 414 · function

```
void UHierarchyCategory::SetCategoryName(FName NewCategory)
```

Выполняет присваивание Category из NewCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–414

```
414 Записывает в Category значение NewCategory
```

<a id="sym-1023763"></a>

## UHierarchyCategory::GetCategoryName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 415 · function

```
FName UHierarchyCategory::GetCategoryName() const
```

AST · строки 415–415

```
415 Возвращает Category
```

<a id="sym-1023764"></a>

## UHierarchyCategory::GetCategoryAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 417 · function

```
FText UHierarchyCategory::GetCategoryAsText() const
```

Возвращает результат FText::FromName с аргументами Category. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает FText::FromName(Category)
```

<a id="sym-1023765"></a>

## UHierarchyCategory::GetTooltip

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 418 · function

```
FText UHierarchyCategory::GetTooltip() const
```

AST · строки 418–418

```
418 Возвращает Tooltip
```

<a id="sym-1023766"></a>

## UHierarchyCategory::ToString

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 420 · function

```
FString UHierarchyCategory::ToString() const
```

Возвращает результат Category.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает Category.ToString()
```

<a id="sym-1023767"></a>

## UHierarchyCategory::ConstructIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 422 · prototype

```
UE_API FHierarchyElementIdentity UHierarchyCategory::ConstructIdentity()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023427)

<a id="sym-1023768"></a>

## UHierarchyCategory::PostLoad

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 425 · prototype

```
UE_API void UHierarchyCategory::PostLoad()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023428)

<a id="sym-1023769"></a>

## FDataHierarchyDragDropContext::FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 454 · prototype

```
FDataHierarchyDragDropContext::FDataHierarchyDragDropContext()
```

Явное объявление · строки 454–454

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023770"></a>

## FDataHierarchyDragDropContext::~FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 455 · prototype

```
UE_API FDataHierarchyDragDropContext::~FDataHierarchyDragDropContext()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023546)

<a id="sym-1023771"></a>

## FDataHierarchyDragDropContext::FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 456 · prototype

```
UE_API FDataHierarchyDragDropContext::FDataHierarchyDragDropContext(const TArray<FDraggedElementEntry> & InEntries)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023547)

<a id="sym-1023772"></a>

## FDataHierarchyDragDropContext::FDataHierarchyDragDropContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 457 · prototype

```
UE_API FDataHierarchyDragDropContext::FDataHierarchyDragDropContext(TArray<FDraggedElementEntry> && InEntries)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023548)

<a id="sym-1023773"></a>

## FDataHierarchyDragDropContext::GetEntries

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 460 · prototype

```
UE_API const TArray<FDraggedElementEntry> & FDataHierarchyDragDropContext::GetEntries() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023549)

Комментарий исходника

```
All dragged element entries, including those contained in other dragged elements.
```

<a id="sym-1023774"></a>

## FDataHierarchyDragDropContext::GetTopLevelEntries

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 463 · prototype

```
UE_API TArray<FDraggedElementEntry> FDataHierarchyDragDropContext::GetTopLevelEntries() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023544)

Комментарий исходника

```
Returns only top-level entries (not contained in another dragged element).
```

<a id="sym-1023775"></a>

## FDataHierarchyDragDropContext::GetTopLevelCount

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 465 · prototype

```
UE_API int32 FDataHierarchyDragDropContext::GetTopLevelCount() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023545)

Комментарий исходника

```
Returns the number of top-level dragged elements.
```

<a id="sym-1023776"></a>

## FDataHierarchyDragDropContext::GetPrimaryElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 468 · prototype

```
UE_API TWeakPtr<FHierarchyElementViewModel> FDataHierarchyDragDropContext::GetPrimaryElement() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023550)

Комментарий исходника

```
Returns the first/primary dragged element.
```

<a id="sym-1023777"></a>

## FDataHierarchyDragDropContext::Num

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 470 · prototype

```
UE_API int32 FDataHierarchyDragDropContext::Num() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023551)

<a id="sym-1023778"></a>

## FDataHierarchyDragDropContext::IsEmpty

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 471 · prototype

```
UE_API bool FDataHierarchyDragDropContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023552)

<a id="sym-1023779"></a>

## FHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 480 · prototype

```
FHierarchyDragDropOp::DRAG_DROP_OPERATOR_TYPE(FHierarchyDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1023780"></a>

## FHierarchyDragDropOp::Construct

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 484 · function

```
void FHierarchyDragDropOp::Construct()
```

Передаёт управление FDragDropOperation::Construct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 484–484

```
484 Вызывает FDragDropOperation::Construct()
```

<a id="sym-1023781"></a>

## FHierarchyDragDropOp::GetDefaultDecorator

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 485 · prototype

```
UE_API TSharedPtr<SWidget> FHierarchyDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023554)

<a id="sym-1023782"></a>

## FHierarchyDragDropOp::CreateCustomDecorator

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 488 · function

```
TSharedRef<SWidget> FHierarchyDragDropOp::CreateCustomDecorator() const
```

AST · строки 488–488

```
488 Возвращает SNullWidget::NullWidget
```

<a id="sym-1023783"></a>

## FHierarchyDragDropOp::GetDraggedElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 491 · function

```
TWeakPtr<FHierarchyElementViewModel> FHierarchyDragDropOp::GetDraggedElement() const
```

Возвращает результат DragContext.GetPrimaryElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает DragContext.GetPrimaryElement()
```

<a id="sym-1023784"></a>

## FHierarchyDragDropOp::GetDragContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 493 · function

```
const FDataHierarchyDragDropContext & FHierarchyDragDropOp::GetDragContext() const
```

Границы Ctags · строки 493–493

```
493 Возвращает DragContext
```

<a id="sym-1023785"></a>

## FHierarchyDragDropOp::SetLabel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 495 · function

```
void FHierarchyDragDropOp::SetLabel(FText InText)
```

Выполняет присваивание Label из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 495–495

```
495 Записывает в Label значение InText
```

<a id="sym-1023786"></a>

## FHierarchyDragDropOp::GetLabel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 496 · function

```
FText FHierarchyDragDropOp::GetLabel() const
```

AST · строки 496–496

```
496 Возвращает Label
```

<a id="sym-1023787"></a>

## FHierarchyDragDropOp::SetDescription

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 498 · function

```
void FHierarchyDragDropOp::SetDescription(FText InText)
```

Выполняет присваивание Description из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–498

```
498 Записывает в Description значение InText
```

<a id="sym-1023788"></a>

## FHierarchyDragDropOp::GetDescription

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 499 · function

```
FText FHierarchyDragDropOp::GetDescription() const
```

AST · строки 499–499

```
499 Возвращает Description
```

<a id="sym-1023789"></a>

## FHierarchyDragDropOp::SetFromSourceList

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 501 · function

```
void FHierarchyDragDropOp::SetFromSourceList(bool bInFromSourceList)
```

Выполняет присваивание bFromSourceList из bInFromSourceList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 501–501

```
501 Записывает в bFromSourceList значение bInFromSourceList
```

<a id="sym-1023790"></a>

## FHierarchyDragDropOp::GetIsFromSourceList

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 502 · function

```
bool FHierarchyDragDropOp::GetIsFromSourceList() const
```

AST · строки 502–502

```
502 Возвращает bFromSourceList
```

<a id="sym-1023791"></a>

## FHierarchyChangedPayload::FHierarchyChangedPayload

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 530 · prototype

```
FHierarchyChangedPayload::FHierarchyChangedPayload()
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023792"></a>

## FHierarchyChangedPayload::FHierarchyChangedPayload

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 531 · function

```
FHierarchyChangedPayload::FHierarchyChangedPayload(FString InMessage)
```

AST · строки 531–531

```
531 Инициализирует — : Message(InMessage)
531 Пустое тело функции.
```

<a id="sym-1023793"></a>

## UDataHierarchyViewModelBase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 587 · prototype

```
UDataHierarchyViewModelBase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHierarchyChanged,const TInstancedStruct<FHierarchyChangedPayload> &)
```

Явное объявление · строки 587–587

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHierarchyChanged,const TInstancedStruct<FHierarchyChangedPayload> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1023794"></a>

## UDataHierarchyViewModelBase::~UDataHierarchyViewModelBase

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 596 · prototype

```
UE_API UDataHierarchyViewModelBase::~UDataHierarchyViewModelBase()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023431)

<a id="sym-1023795"></a>

## UDataHierarchyViewModelBase::Initialize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 599 · prototype

```
UE_API void UDataHierarchyViewModelBase::Initialize()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023432)

Комментарий исходника

```
Initialize is called automatically for you, but it is recommended to call it manually after creating the HierarchyViewModel in your own Initialize function. This lets you access external data.
```

<a id="sym-1023796"></a>

## UDataHierarchyViewModelBase::Finalize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 601 · prototype

```
UE_API void UDataHierarchyViewModelBase::Finalize()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023433)

Комментарий исходника

```
Call Finalize manually when you no longer need the HierarchyViewModel.
```

<a id="sym-1023797"></a>

## UDataHierarchyViewModelBase::IsInitialized

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 603 · function

```
bool UDataHierarchyViewModelBase::IsInitialized() const
```

AST · строки 603–603

```
603 Возвращает bIsInitialized
```

<a id="sym-1023798"></a>

## UDataHierarchyViewModelBase::IsFinalized

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 604 · function

```
bool UDataHierarchyViewModelBase::IsFinalized() const
```

AST · строки 604–604

```
604 Возвращает bIsFinalized
```

<a id="sym-1023799"></a>

## UDataHierarchyViewModelBase::IsValid

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 605 · function

```
bool UDataHierarchyViewModelBase::IsValid() const
```

AST · строки 605–605

```
605 Возвращает IsInitialized() && !IsFinalized()
```

<a id="sym-1023800"></a>

## UDataHierarchyViewModelBase::GetContextMenuName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 607 · prototype

```
UE_API FName UDataHierarchyViewModelBase::GetContextMenuName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023460)

<a id="sym-1023801"></a>

## UDataHierarchyViewModelBase::CreateViewModelForElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 610 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> UDataHierarchyViewModelBase::CreateViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023434)

Комментарий исходника

```
Creates view model hierarchy elements. To create custom view models, override CreateCustomViewModelForElement.
```

<a id="sym-1023802"></a>

## UDataHierarchyViewModelBase::GetHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 612 · function

```
TSharedPtr<struct FHierarchyRootViewModel> UDataHierarchyViewModelBase::GetHierarchyRootViewModel() const
```

AST · строки 612–612

```
612 Возвращает HierarchyRootViewModel
```

<a id="sym-1023803"></a>

## UDataHierarchyViewModelBase::GetHierarchyItems

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 615 · prototype

```
UE_API const TArray<TSharedPtr<FHierarchyElementViewModel>> & UDataHierarchyViewModelBase::GetHierarchyItems() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023459)

Комментарий исходника

```
Hierarchy items reflect the already edited hierarchy. This should generally be constructed from persistent serialized data.
```

<a id="sym-1023804"></a>

## UDataHierarchyViewModelBase::GetDefaultHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 617 · function

```
TSharedPtr<struct FHierarchySectionViewModel> UDataHierarchyViewModelBase::GetDefaultHierarchySectionViewModel() const
```

AST · строки 617–617

```
617 Возвращает DefaultHierarchySectionViewModel
```

<a id="sym-1023805"></a>

## UDataHierarchyViewModelBase::GetHierarchyRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 620 · prototype

```
UHierarchyRoot * UDataHierarchyViewModelBase::GetHierarchyRoot() const
```

Явное объявление · строки 620–620

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1023806"></a>

## UDataHierarchyViewModelBase::PrepareSourceItems

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 624 · function

```
void UDataHierarchyViewModelBase::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel> SourceRootViewModel)
```

Границы Ctags · строки 624–624

```
624 Пустое тело функции.
```

<a id="sym-1023807"></a>

## UDataHierarchyViewModelBase::OnHierarchyChanged

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 627 · prototype

```
UE_API void UDataHierarchyViewModelBase::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023435)

Комментарий исходника

```
Generic callback for when something in the hierarchy has changed.
```

<a id="sym-1023808"></a>

## UDataHierarchyViewModelBase::GetAdditionalTypesToAddInUi

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 630 · function

```
TArray<TSubclassOf<UHierarchyElement>> UDataHierarchyViewModelBase::GetAdditionalTypesToAddInUi() const
```

AST · строки 630–630

```
630 Возвращает TArray<TSubclassOf<UHierarchyElement>>()
```

<a id="sym-1023809"></a>

## UDataHierarchyViewModelBase::GetOuterForSourceRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 633 · function

```
UObject * UDataHierarchyViewModelBase::GetOuterForSourceRoot() const
```

Возвращает результат GetTransientPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает GetTransientPackage()
```

<a id="sym-1023810"></a>

## UDataHierarchyViewModelBase::GetCategoryDataClass

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 636 · prototype

```
UE_API TSubclassOf<UHierarchyCategory> UDataHierarchyViewModelBase::GetCategoryDataClass() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023440)

Комментарий исходника

```
The class used for creating categories. You can subclass UHierarchyCategory to add new properties.
```

<a id="sym-1023811"></a>

## UDataHierarchyViewModelBase::GetSectionDataClass

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 639 · prototype

```
UE_API TSubclassOf<UHierarchySection> UDataHierarchyViewModelBase::GetSectionDataClass() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023441)

Комментарий исходника

```
The class used for creating sections. You can subclass UHierarchySection to add new properties.
```

<a id="sym-1023812"></a>

## UDataHierarchyViewModelBase::CreateDragDropOp

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 641 · prototype

```
UE_API TSharedRef<FHierarchyDragDropOp> UDataHierarchyViewModelBase::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023461)

Комментарий исходника

```
Function to implement drag drop ops. FHierarchyDragDropOp is a default implementation. Inherit from it and override CreateCustomDecorator for custom UI.
```

<a id="sym-1023813"></a>

## UDataHierarchyViewModelBase::SupportsDetailsPanel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 643 · function

```
bool UDataHierarchyViewModelBase::SupportsDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 643–643

```
643 Возвращает true
```

<a id="sym-1023814"></a>

## UDataHierarchyViewModelBase::SupportsMultiEditInDetailsPanel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 645 · function

```
bool UDataHierarchyViewModelBase::SupportsMultiEditInDetailsPanel()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 645–645

```
645 Возвращает true
```

<a id="sym-1023815"></a>

## UDataHierarchyViewModelBase::SupportsSourcePanel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 648 · function

```
bool UDataHierarchyViewModelBase::SupportsSourcePanel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 648–648

```
648 Возвращает true
```

<a id="sym-1023816"></a>

## UDataHierarchyViewModelBase::GetHierarchySelectionMode

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 651 · function

```
ESelectionMode::Type UDataHierarchyViewModelBase::GetHierarchySelectionMode() const
```

AST · строки 651–651

```
651 Возвращает ESelectionMode::Multi
```

<a id="sym-1023817"></a>

## UDataHierarchyViewModelBase::SelectRootInsteadOfNone

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 654 · function

```
bool UDataHierarchyViewModelBase::SelectRootInsteadOfNone() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 654–654

```
654 Возвращает false
```

<a id="sym-1023818"></a>

## UDataHierarchyViewModelBase::GetInstanceCustomizations

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 657 · function

```
TArray<TTuple<UClass *,FOnGetDetailCustomizationInstance>> UDataHierarchyViewModelBase::GetInstanceCustomizations()
```

AST · строки 657–657

```
657 Возвращает {}
```

<a id="sym-1023819"></a>

## UDataHierarchyViewModelBase::SetupCommands

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 661 · function

```
void UDataHierarchyViewModelBase::SetupCommands()
```

AST · строки 661–661

```
661 Пустое тело функции.
```

<a id="sym-1023820"></a>

## UDataHierarchyViewModelBase::InitializeInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 664 · function

```
void UDataHierarchyViewModelBase::InitializeInternal()
```

AST · строки 664–664

```
664 Пустое тело функции.
```

<a id="sym-1023821"></a>

## UDataHierarchyViewModelBase::FinalizeInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 665 · function

```
void UDataHierarchyViewModelBase::FinalizeInternal()
```

AST · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-1023822"></a>

## UDataHierarchyViewModelBase::CreateCustomViewModelForElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 668 · function

```
TSharedPtr<FHierarchyElementViewModel> UDataHierarchyViewModelBase::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 668–668

```
668 Возвращает nullptr
```

<a id="sym-1023823"></a>

## UDataHierarchyViewModelBase::GenerateDynamicContextMenuInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 671 · prototype

```
UE_API void UDataHierarchyViewModelBase::GenerateDynamicContextMenuInternal(UToolMenu * DynamicToolMenu)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023538)

Комментарий исходника

```
Override this to add custom context menu options. Defaults to common actions such as finding, renaming and deleting.
The hierarchy elements to generate this menu for are contained in a UHierarchyMenuContext object accessible through the ToolMenu.
```

<a id="sym-1023824"></a>

## UDataHierarchyViewModelBase::GetRefreshContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 673 · function

```
const UHierarchyDataRefreshContext * UDataHierarchyViewModelBase::GetRefreshContext() const
```

AST · строки 673–673

```
673 Возвращает RefreshContext
```

<a id="sym-1023825"></a>

## UDataHierarchyViewModelBase::SetRefreshContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 675 · function

```
void UDataHierarchyViewModelBase::SetRefreshContext(UHierarchyDataRefreshContext * InContext)
```

Выполняет присваивание RefreshContext из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 675–675

```
675 Записывает в RefreshContext значение InContext
```

<a id="sym-1023826"></a>

## UDataHierarchyViewModelBase::AddElementUnderRoot

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 677 · prototype

```
UE_API void UDataHierarchyViewModelBase::AddElementUnderRoot(TSubclassOf<UHierarchyElement> NewChildClass,FHierarchyElementIdentity ChildIdentity)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023539)

<a id="sym-1023827"></a>

## UDataHierarchyViewModelBase::AddCategory

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 678 · prototype

```
UE_API void UDataHierarchyViewModelBase::AddCategory(TSharedPtr<FHierarchyElementViewModel> CategoryParent=nullptr)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023536)

<a id="sym-1023828"></a>

## UDataHierarchyViewModelBase::DeleteElements

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 681 · prototype

```
UE_API void UDataHierarchyViewModelBase::DeleteElements(TArray<TSharedPtr<FHierarchyElementViewModel>> ViewModels)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023541)

Комментарий исходника

```
Delete all specified elements.
```

<a id="sym-1023829"></a>

## UDataHierarchyViewModelBase::DeleteElementWithIdentity

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 684 · prototype

```
UE_API void UDataHierarchyViewModelBase::DeleteElementWithIdentity(FHierarchyElementIdentity Identity)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023540)

Комментарий исходника

```
Special case for deleting a specific element based on its identity.
 Useful for externally removing an element from the hierarchy when you don't have access to the view model.
```

<a id="sym-1023830"></a>

## UDataHierarchyViewModelBase::NavigateToElementInHierarchy

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 686 · prototype

```
UE_API void UDataHierarchyViewModelBase::NavigateToElementInHierarchy(const FHierarchyElementIdentity & HierarchyIdentity) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023542)

<a id="sym-1023831"></a>

## UDataHierarchyViewModelBase::NavigateToElementInHierarchy

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 687 · prototype

```
UE_API void UDataHierarchyViewModelBase::NavigateToElementInHierarchy(const TSharedRef<FHierarchyElementViewModel> HierarchyElement) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023543)

<a id="sym-1023832"></a>

## UDataHierarchyViewModelBase::ForceFullRefresh

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 690 · prototype

```
UE_API void UDataHierarchyViewModelBase::ForceFullRefresh()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023442)

Комментарий исходника

```
Refreshes all data and widgets
```

<a id="sym-1023833"></a>

## UDataHierarchyViewModelBase::ForceFullRefreshOnTimer

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 691 · prototype

```
UE_API void UDataHierarchyViewModelBase::ForceFullRefreshOnTimer()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023443)

<a id="sym-1023834"></a>

## UDataHierarchyViewModelBase::RequestFullRefreshNextFrame

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 692 · prototype

```
UE_API void UDataHierarchyViewModelBase::RequestFullRefreshNextFrame()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023444)

<a id="sym-1023835"></a>

## UDataHierarchyViewModelBase::GetCommands

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 694 · function

```
TSharedRef<FUICommandList> UDataHierarchyViewModelBase::GetCommands() const
```

Возвращает результат Commands.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает Commands.ToSharedRef()
```

<a id="sym-1023836"></a>

## UDataHierarchyViewModelBase::OnGetChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 696 · prototype

```
UE_API void UDataHierarchyViewModelBase::OnGetChildren(TSharedPtr<FHierarchyElementViewModel> Element,TArray<TSharedPtr<FHierarchyElementViewModel>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023462)

<a id="sym-1023837"></a>

## UDataHierarchyViewModelBase::RefreshAllViews

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 698 · prototype

```
UE_API void UDataHierarchyViewModelBase::RefreshAllViews(bool bFullRefresh=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023445)

<a id="sym-1023838"></a>

## UDataHierarchyViewModelBase::RefreshSourceView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 699 · prototype

```
UE_API void UDataHierarchyViewModelBase::RefreshSourceView(bool bFullRefresh=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023446)

<a id="sym-1023839"></a>

## UDataHierarchyViewModelBase::RefreshHierarchyView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 700 · prototype

```
UE_API void UDataHierarchyViewModelBase::RefreshHierarchyView(bool bFullRefresh=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023447)

<a id="sym-1023840"></a>

## UDataHierarchyViewModelBase::RefreshSectionsView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 701 · prototype

```
UE_API void UDataHierarchyViewModelBase::RefreshSectionsView() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023448)

<a id="sym-1023841"></a>

## UDataHierarchyViewModelBase::OnRefreshSourceItemsRequested

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 704 · function

```
FSimpleDelegate & UDataHierarchyViewModelBase::OnRefreshSourceItemsRequested()
```

Границы Ctags · строки 704–704

```
704 Возвращает RefreshSourceItemsRequestedDelegate
```

<a id="sym-1023842"></a>

## UDataHierarchyViewModelBase::OnRefreshSourceView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 705 · function

```
FOnRefreshViewRequested & UDataHierarchyViewModelBase::OnRefreshSourceView()
```

Границы Ctags · строки 705–705

```
705 Возвращает RefreshSourceViewDelegate
```

<a id="sym-1023843"></a>

## UDataHierarchyViewModelBase::OnRefreshHierarchyView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 706 · function

```
FOnRefreshViewRequested & UDataHierarchyViewModelBase::OnRefreshHierarchyView()
```

Границы Ctags · строки 706–706

```
706 Возвращает RefreshHierarchyWidgetDelegate
```

<a id="sym-1023844"></a>

## UDataHierarchyViewModelBase::OnRefreshSectionsView

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 707 · function

```
FSimpleDelegate & UDataHierarchyViewModelBase::OnRefreshSectionsView()
```

Границы Ctags · строки 707–707

```
707 Возвращает RefreshSectionsViewDelegate
```

<a id="sym-1023845"></a>

## UDataHierarchyViewModelBase::GetOnHierarchyChangedDelegate

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 710 · function

```
FOnHierarchyChanged & UDataHierarchyViewModelBase::GetOnHierarchyChangedDelegate()
```

Границы Ctags · строки 710–710

```
710 Возвращает OnHierarchyChangedDelegate
```

<a id="sym-1023846"></a>

## UDataHierarchyViewModelBase::OnRefreshViewRequested

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 711 · function

```
FOnRefreshViewRequested & UDataHierarchyViewModelBase::OnRefreshViewRequested()
```

Границы Ctags · строки 711–711

```
711 Возвращает RefreshAllViewsRequestedDelegate
```

<a id="sym-1023847"></a>

## UDataHierarchyViewModelBase::OnNavigateToElementIdentityInHierarchyRequested

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 712 · function

```
FOnNavigateToElementIdentityInHierarchyRequested & UDataHierarchyViewModelBase::OnNavigateToElementIdentityInHierarchyRequested()
```

Границы Ctags · строки 712–712

```
712 Возвращает OnNavigateToElementIdentityInHierarchyRequestedDelegate
```

<a id="sym-1023848"></a>

## UDataHierarchyViewModelBase::OnNavigateToElementInHierarchyRequested

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 713 · function

```
FOnNavigateToElementInHierarchyRequested & UDataHierarchyViewModelBase::OnNavigateToElementInHierarchyRequested()
```

Границы Ctags · строки 713–713

```
713 Возвращает OnNavigateToElementInHierarchyRequestedDelegate
```

<a id="sym-1023849"></a>

## UDataHierarchyViewModelBase::OnInitialized

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 714 · function

```
FSimpleDelegate & UDataHierarchyViewModelBase::OnInitialized()
```

Границы Ctags · строки 714–714

```
714 Возвращает OnInitializedDelegate
```

<a id="sym-1023850"></a>

## UDataHierarchyViewModelBase::SetActiveHierarchySection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 717 · prototype

```
UE_API void UDataHierarchyViewModelBase::SetActiveHierarchySection(TSharedPtr<struct FHierarchySectionViewModel>)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023463)

Комментарий исходника

```
Sections
```

<a id="sym-1023851"></a>

## UDataHierarchyViewModelBase::GetActiveHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 718 · prototype

```
UE_API TSharedPtr<FHierarchySectionViewModel> UDataHierarchyViewModelBase::GetActiveHierarchySectionViewModel() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023464)

<a id="sym-1023852"></a>

## UDataHierarchyViewModelBase::GetActiveHierarchySectionData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 719 · prototype

```
UE_API const UHierarchySection * UDataHierarchyViewModelBase::GetActiveHierarchySectionData() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023465)

<a id="sym-1023853"></a>

## UDataHierarchyViewModelBase::IsHierarchySectionActive

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 720 · prototype

```
UE_API bool UDataHierarchyViewModelBase::IsHierarchySectionActive(const UHierarchySection * Section) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023466)

<a id="sym-1023854"></a>

## UDataHierarchyViewModelBase::OnHierarchySectionActivated

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 721 · function

```
FOnSectionActivated & UDataHierarchyViewModelBase::OnHierarchySectionActivated()
```

Границы Ctags · строки 721–721

```
721 Возвращает OnHierarchySectionActivatedDelegate
```

<a id="sym-1023855"></a>

## UDataHierarchyViewModelBase::OnElementToStringDebug

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 723 · prototype

```
UE_API FString UDataHierarchyViewModelBase::OnElementToStringDebug(TSharedPtr<FHierarchyElementViewModel> ElementViewModel) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023467)

<a id="sym-1023856"></a>

## UDataHierarchyViewModelBase::PostUndo

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 726 · prototype

```
UE_API void UDataHierarchyViewModelBase::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023449)

<a id="sym-1023857"></a>

## UDataHierarchyViewModelBase::PostRedo

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 727 · prototype

```
UE_API void UDataHierarchyViewModelBase::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023450)

<a id="sym-1023858"></a>

## UDataHierarchyViewModelBase::MatchesContext

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 728 · prototype

```
UE_API bool UDataHierarchyViewModelBase::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023451)

<a id="sym-1023859"></a>

## UDataHierarchyViewModelBase::FilterForHierarchySection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 730 · prototype

```
UE_API bool UDataHierarchyViewModelBase::FilterForHierarchySection(TSharedPtr<const FHierarchyElementViewModel> ViewModel) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023452)

<a id="sym-1023860"></a>

## UDataHierarchyViewModelBase::GenerateDynamicContextMenu

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 732 · prototype

```
UE_API void UDataHierarchyViewModelBase::GenerateDynamicContextMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023537)

<a id="sym-1023861"></a>

## UDataHierarchyViewModelBase::ToolMenuRequestRename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 734 · prototype

```
UE_API void UDataHierarchyViewModelBase::ToolMenuRequestRename(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023453)

<a id="sym-1023862"></a>

## UDataHierarchyViewModelBase::ToolMenuCanRequestRename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 735 · prototype

```
UE_API bool UDataHierarchyViewModelBase::ToolMenuCanRequestRename(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023454)

<a id="sym-1023863"></a>

## UDataHierarchyViewModelBase::ToolMenuDelete

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 737 · prototype

```
UE_API void UDataHierarchyViewModelBase::ToolMenuDelete(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023455)

<a id="sym-1023864"></a>

## UDataHierarchyViewModelBase::ToolMenuCanDelete

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 738 · prototype

```
UE_API bool UDataHierarchyViewModelBase::ToolMenuCanDelete(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023456)

<a id="sym-1023865"></a>

## UDataHierarchyViewModelBase::ToolMenuNavigateTo

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 740 · prototype

```
UE_API void UDataHierarchyViewModelBase::ToolMenuNavigateTo(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023457)

<a id="sym-1023866"></a>

## UDataHierarchyViewModelBase::ToolMenuCanNavigateTo

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 741 · prototype

```
UE_API bool UDataHierarchyViewModelBase::ToolMenuCanNavigateTo(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023458)

<a id="sym-1023867"></a>

## FHierarchyElementViewModel::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 797 · prototype

```
FOnSynced FHierarchyElementViewModel::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilterChild,const TSharedPtr<const FHierarchyElementViewModel> Child)
```

Явное объявление · строки 797–797

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilterChild,const TSharedPtr<const FHierarchyElementViewModel> Child). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1023868"></a>

## FHierarchyElementViewModel::DECLARE_DELEGATE_OneParam

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 798 · function

```
FHierarchyElementViewModel::DECLARE_DELEGATE_OneParam(FOnChildRequestedDeletion,TSharedPtr<FHierarchyElementViewModel> Child)
```

Границы Ctags · строки 798–807

```
805 Пустое тело функции.
```

<a id="sym-1023869"></a>

## FHierarchyElementViewModel::Initialize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 810 · function

```
void FHierarchyElementViewModel::Initialize()
```

AST · строки 810–810

```
810 Пустое тело функции.
```

<a id="sym-1023870"></a>

## FHierarchyElementViewModel::~FHierarchyElementViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 812 · prototype

```
UE_API FHierarchyElementViewModel::~FHierarchyElementViewModel()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023468)

<a id="sym-1023871"></a>

## FHierarchyElementViewModel::GetDataMutable

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 814 · function

```
UHierarchyElement * FHierarchyElementViewModel::GetDataMutable()
```

AST · строки 814–814

```
814 Возвращает Element
```

<a id="sym-1023872"></a>

## FHierarchyElementViewModel::GetData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 815 · function

```
const UHierarchyElement * FHierarchyElementViewModel::GetData() const
```

AST · строки 815–815

```
815 Возвращает Element
```

<a id="sym-1023873"></a>

## FHierarchyElementViewModel::GetDataMutable

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 818 · function

```
T * FHierarchyElementViewModel::GetDataMutable()
```

AST · строки 818–818

```
818 Возвращает Cast<T>(Element)
```

<a id="sym-1023874"></a>

## FHierarchyElementViewModel::GetData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 821 · function

```
const T * FHierarchyElementViewModel::GetData() const
```

AST · строки 821–821

```
821 Возвращает Cast<T>(Element)
```

<a id="sym-1023875"></a>

## FHierarchyElementViewModel::Tick

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 823 · prototype

```
UE_API void FHierarchyElementViewModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023470)

<a id="sym-1023876"></a>

## FHierarchyElementViewModel::GetStatId

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 824 · prototype

```
UE_API TStatId FHierarchyElementViewModel::GetStatId() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023471)

<a id="sym-1023877"></a>

## FHierarchyElementViewModel::ToString

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 826 · function

```
FString FHierarchyElementViewModel::ToString() const
```

Возвращает результат Element->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает Element->ToString()
```

<a id="sym-1023878"></a>

## FHierarchyElementViewModel::ToStringAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 827 · function

```
FText FHierarchyElementViewModel::ToStringAsText() const
```

AST · строки 827–827

```
827 Возвращает FText::FromString(ToString())
```

<a id="sym-1023879"></a>

## FHierarchyElementViewModel::GetSearchTerms

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 828 · function

```
TArray<FString> FHierarchyElementViewModel::GetSearchTerms() const
```

AST · строки 828–828

```
828 Возвращает {ToString()}
```

<a id="sym-1023880"></a>

## FHierarchyElementViewModel::RefreshChildrenData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 830 · prototype

```
UE_API void FHierarchyElementViewModel::RefreshChildrenData()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023472)

<a id="sym-1023881"></a>

## FHierarchyElementViewModel::SyncViewModelsToData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 831 · prototype

```
UE_API void FHierarchyElementViewModel::SyncViewModelsToData()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023473)

<a id="sym-1023882"></a>

## FHierarchyElementViewModel::SortChildrenData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 834 · prototype

```
UE_API void FHierarchyElementViewModel::SortChildrenData()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023476)

Комментарий исходника

```
Every item view model can define its own sort order for its children. By default we put categories above items.
```

<a id="sym-1023883"></a>

## FHierarchyElementViewModel::GetChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 836 · function

```
const TArray<TSharedPtr<FHierarchyElementViewModel>> & FHierarchyElementViewModel::GetChildren() const
```

Границы Ctags · строки 836–836

```
836 Возвращает Children
```

<a id="sym-1023884"></a>

## FHierarchyElementViewModel::GetChildrenMutable

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 837 · function

```
TArray<TSharedPtr<FHierarchyElementViewModel>> & FHierarchyElementViewModel::GetChildrenMutable()
```

Границы Ctags · строки 837–837

```
837 Возвращает Children
```

<a id="sym-1023885"></a>

## FHierarchyElementViewModel::GetFilteredChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 838 · prototype

```
UE_API const TArray<TSharedPtr<FHierarchyElementViewModel>> & FHierarchyElementViewModel::GetFilteredChildren() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023475)

<a id="sym-1023886"></a>

## FHierarchyElementViewModel::AddChildFilter

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 840 · prototype

```
UE_API void FHierarchyElementViewModel::AddChildFilter(FOnFilterChild InFilterChild)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023479)

<a id="sym-1023887"></a>

## FHierarchyElementViewModel::GetChildrenViewModelsForType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 843 · prototype

```
void FHierarchyElementViewModel::GetChildrenViewModelsForType(TArray<TSharedPtr<ViewModelChildClass>> & OutChildren,bool bRecursive=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1023888"></a>

## FHierarchyElementViewModel::GetHierarchyDepth

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 846 · prototype

```
UE_API int32 FHierarchyElementViewModel::GetHierarchyDepth() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023478)

Комментарий исходника

```
Returns the hierarchy depth via number of parents above.
```

<a id="sym-1023889"></a>

## FHierarchyElementViewModel::HasParent

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 847 · prototype

```
UE_API bool FHierarchyElementViewModel::HasParent(TSharedPtr<FHierarchyElementViewModel> ParentCandidate,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023480)

<a id="sym-1023890"></a>

## FHierarchyElementViewModel::DuplicateToThis

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 849 · prototype

```
UE_API TSharedRef<FHierarchyElementViewModel> FHierarchyElementViewModel::DuplicateToThis(TSharedPtr<FHierarchyElementViewModel> ItemToDuplicate,int32 InsertIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023481)

<a id="sym-1023891"></a>

## FHierarchyElementViewModel::ReparentToThis

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 850 · prototype

```
UE_API TSharedRef<FHierarchyElementViewModel> FHierarchyElementViewModel::ReparentToThis(TSharedPtr<FHierarchyElementViewModel> ItemToMove,int32 InsertIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023482)

<a id="sym-1023892"></a>

## FHierarchyElementViewModel::FindViewModelForChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 853 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForChild(const UHierarchyElement * Child,bool bSearchRecursively=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023483)

Комментарий исходника

```
Finds the view model for a given hierarchy element. Needs to be a child of the current element somewhere down the hierarchy.
```

<a id="sym-1023893"></a>

## FHierarchyElementViewModel::FindViewModelForChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 855 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForChild(FHierarchyElementIdentity ChildIdentity,bool bSearchRecursively=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023484)

Комментарий исходника

```
Finds the view model for a given hierarchy element identity. Needs to be a child of the current element somewhere down the hierarchy.
```

<a id="sym-1023894"></a>

## FHierarchyElementViewModel::FindViewModelForObject

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 857 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::FindViewModelForObject(const UObject * Object,bool bSearchRecursively=false) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023485)

Комментарий исходника

```
Finds the view model for a given object. Can be a hierarchy element, but view models can also represent other objects not part of the hierarchy.
```

<a id="sym-1023895"></a>

## FHierarchyElementViewModel::FindIndexOfChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 859 · prototype

```
UE_API int32 FHierarchyElementViewModel::FindIndexOfChild(const UHierarchyElement * Child) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023486)

<a id="sym-1023896"></a>

## FHierarchyElementViewModel::FindIndexOfDataChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 860 · prototype

```
UE_API int32 FHierarchyElementViewModel::FindIndexOfDataChild(TSharedPtr<const FHierarchyElementViewModel> Child) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023488)

<a id="sym-1023897"></a>

## FHierarchyElementViewModel::FindIndexOfDataChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 861 · prototype

```
UE_API int32 FHierarchyElementViewModel::FindIndexOfDataChild(const UHierarchyElement * Child) const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023489)

<a id="sym-1023898"></a>

## FHierarchyElementViewModel::AddChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 863 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::AddChild(TSubclassOf<UHierarchyElement> NewChildClass,int32 InsertIndex=INDEX_NONE,FHierarchyElementIdentity ChildIdentity=FHierarchyElementIdentity ())
```

[Разбор связанной реализации](symbols-1024.md#sym-1023469)

<a id="sym-1023899"></a>

## FHierarchyElementViewModel::Delete

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 866 · prototype

```
UE_API void FHierarchyElementViewModel::Delete()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023490)

Комментарий исходника

```
Deleting will ask the parent to delete its child
```

<a id="sym-1023900"></a>

## FHierarchyElementViewModel::DeleteChild

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 867 · prototype

```
UE_API void FHierarchyElementViewModel::DeleteChild(TSharedPtr<FHierarchyElementViewModel> Child)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023491)

<a id="sym-1023901"></a>

## FHierarchyElementViewModel::GetHierarchyViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 869 · function

```
TWeakObjectPtr<UDataHierarchyViewModelBase> FHierarchyElementViewModel::GetHierarchyViewModel() const
```

AST · строки 869–869

```
869 Возвращает HierarchyViewModel
```

<a id="sym-1023902"></a>

## FHierarchyElementViewModel::OnCanRowAcceptDrop

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 872 · prototype

```
UE_API TOptional<EItemDropZone> FHierarchyElementViewModel::OnCanRowAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FHierarchyElementViewModel> Item)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023492)

Комментарий исходника

```
Returns a set result if the item can accept a drop either above/onto/below the item.
```

<a id="sym-1023903"></a>

## FHierarchyElementViewModel::OnDroppedOnRow

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 873 · prototype

```
UE_API FReply FHierarchyElementViewModel::OnDroppedOnRow(const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone,TSharedPtr<FHierarchyElementViewModel> Item)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023493)

<a id="sym-1023904"></a>

## FHierarchyElementViewModel::OnRowDragLeave

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 874 · prototype

```
UE_API void FHierarchyElementViewModel::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023494)

<a id="sym-1023905"></a>

## FHierarchyElementViewModel::FResultWithUserFeedback::FResultWithUserFeedback

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 878 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback::FResultWithUserFeedback(bool bInCanPerform)
```

AST · строки 878–878

```
878 Инициализирует — : bResult(bInCanPerform)
878 Пустое тело функции.
```

<a id="sym-1023906"></a>

## FHierarchyElementViewModel::FResultWithUserFeedback::operator ==

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 884 · function

```
bool FHierarchyElementViewModel::FResultWithUserFeedback::operator ==(const bool & bOther) const
```

Результат определяет оператор == для левого операнда bResult и правого операнда bOther.

AST · строки 884–887

```
886 Возвращает bResult == bOther
```

<a id="sym-1023907"></a>

## FHierarchyElementViewModel::FResultWithUserFeedback::operator !=

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 889 · function

```
bool FHierarchyElementViewModel::FResultWithUserFeedback::operator !=(const bool & bOther) const
```

AST · строки 889–892

```
891 Возвращает !(*this==bOther)
```

<a id="sym-1023908"></a>

## FHierarchyElementViewModel::PostEditChange

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 896 · function

```
void FHierarchyElementViewModel::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 896–896

```
896 Пустое тело функции.
```

<a id="sym-1023909"></a>

## FHierarchyElementViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 899 · function

```
FResultWithUserFeedback FHierarchyElementViewModel::IsEditableByUser()
```

Возвращает результат FResultWithUserFeedback с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–899

```
899 Возвращает FResultWithUserFeedback(false)
```

<a id="sym-1023910"></a>

## FHierarchyElementViewModel::CanHaveChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 902 · function

```
FResultWithUserFeedback FHierarchyElementViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 902–902

```
902 Возвращает false
```

<a id="sym-1023911"></a>

## FHierarchyElementViewModel::CanDrag

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 905 · prototype

```
FResultWithUserFeedback FHierarchyElementViewModel::CanDrag()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023495)

Комментарий исходника

```
Should return true if an item should be draggable. An uneditable item can not be dragged even if CanDragInternal returns true.
```

<a id="sym-1023912"></a>

## FHierarchyElementViewModel::CanRename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 908 · function

```
bool FHierarchyElementViewModel::CanRename()
```

AST · строки 908–908

```
908 Возвращает IsEditableByUser().bResult && CanRenameInternal()
```

<a id="sym-1023913"></a>

## FHierarchyElementViewModel::Rename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 910 · prototype

```
void FHierarchyElementViewModel::Rename(FName NewName)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023496)

<a id="sym-1023914"></a>

## FHierarchyElementViewModel::RequestRename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 912 · function

```
void FHierarchyElementViewModel::RequestRename()
```

AST · строки 912–919

```
914 Если (CanRename() && OnRequestRenameDelegate.IsBound())
916   Записывает в bRenamePending значение false
917   Вызывает OnRequestRenameDelegate.Execute()
```

<a id="sym-1023915"></a>

## FHierarchyElementViewModel::RequestRenamePending

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 921 · function

```
void FHierarchyElementViewModel::RequestRenamePending()
```

AST · строки 921–927

```
923 Если (CanRename())
925   Записывает в bRenamePending значение true
```

<a id="sym-1023916"></a>

## FHierarchyElementViewModel::CanDelete

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 930 · function

```
bool FHierarchyElementViewModel::CanDelete()
```

AST · строки 930–930

```
930 Возвращает IsEditableByUser().bResult && CanDeleteInternal()
```

<a id="sym-1023917"></a>

## FHierarchyElementViewModel::IsExpandedByDefault

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 932 · prototype

```
UE_API bool FHierarchyElementViewModel::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023497)

<a id="sym-1023918"></a>

## FHierarchyElementViewModel::CanDropOn

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 935 · prototype

```
UE_API FResultWithUserFeedback FHierarchyElementViewModel::CanDropOn(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023498)

Комментарий исходника

```
Returns true if the given item can be dropped on the given target area.
```

<a id="sym-1023919"></a>

## FHierarchyElementViewModel::OnDroppedOn

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 938 · prototype

```
UE_API void FHierarchyElementViewModel::OnDroppedOn(TSharedPtr<FHierarchyElementViewModel> DroppedItem,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023499)

Комментарий исходника

```
Gets executed when an item was dropped on this.
```

<a id="sym-1023920"></a>

## FHierarchyElementViewModel::CanDropOnOverride

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 940 · function

```
TOptional<FResultWithUserFeedback> FHierarchyElementViewModel::CanDropOnOverride(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 940–940

```
940 Возвращает {}
```

<a id="sym-1023921"></a>

## FHierarchyElementViewModel::OnDroppedOnOverride

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 941 · function

```
TOptional<bool> FHierarchyElementViewModel::OnDroppedOnOverride(TSharedPtr<FHierarchyElementViewModel> DroppedElement,EItemDropZone ItemDropZone)
```

AST · строки 941–941

```
941 Возвращает {}
```

<a id="sym-1023922"></a>

## FHierarchyElementViewModel::CanContain

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 944 · prototype

```
FResultWithUserFeedback FHierarchyElementViewModel::CanContain(TSubclassOf<UHierarchyElement> HierarchyElementType)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023500)

Комментарий исходника

```
Returns true if this element can add a new element via the add menu.
```

<a id="sym-1023923"></a>

## FHierarchyElementViewModel::RepresentsExternalData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 947 · function

```
bool FHierarchyElementViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 947–947

```
947 Возвращает false
```

<a id="sym-1023924"></a>

## FHierarchyElementViewModel::DoesExternalDataStillExist

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 951 · function

```
bool FHierarchyElementViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 951–951

```
951 Возвращает false
```

<a id="sym-1023925"></a>

## FHierarchyElementViewModel::GetObjectForEditing

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 954 · function

```
UObject * FHierarchyElementViewModel::GetObjectForEditing()
```

AST · строки 954–954

```
954 Возвращает Element
```

<a id="sym-1023926"></a>

## FHierarchyElementViewModel::AllowEditingInDetailsPanel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 957 · function

```
bool FHierarchyElementViewModel::AllowEditingInDetailsPanel() const
```

AST · строки 957–957

```
957 Возвращает bIsForHierarchy
```

<a id="sym-1023927"></a>

## FHierarchyElementViewModel::IsForHierarchy

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 959 · function

```
bool FHierarchyElementViewModel::IsForHierarchy() const
```

AST · строки 959–959

```
959 Возвращает bIsForHierarchy
```

<a id="sym-1023928"></a>

## FHierarchyElementViewModel::AppendDynamicContextMenuForSingleElement

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 962 · function

```
void FHierarchyElementViewModel::AppendDynamicContextMenuForSingleElement(UToolMenu * ToolMenu)
```

AST · строки 962–962

```
962 Пустое тело функции.
```

<a id="sym-1023929"></a>

## FHierarchyElementViewModel::GetOnRequestRename

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 964 · function

```
FSimpleDelegate & FHierarchyElementViewModel::GetOnRequestRename()
```

Границы Ctags · строки 964–964

```
964 Возвращает OnRequestRenameDelegate
```

<a id="sym-1023930"></a>

## FHierarchyElementViewModel::GetOnSynced

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 965 · function

```
FOnSynced & FHierarchyElementViewModel::GetOnSynced()
```

Границы Ctags · строки 965–965

```
965 Возвращает OnSyncedDelegate
```

<a id="sym-1023931"></a>

## FHierarchyElementViewModel::OnChildRequestedDeletion

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 966 · function

```
FOnChildRequestedDeletion & FHierarchyElementViewModel::OnChildRequestedDeletion()
```

Границы Ctags · строки 966–966

```
966 Возвращает OnChildRequestedDeletionDelegate
```

<a id="sym-1023932"></a>

## FHierarchyElementViewModel::GetParent

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 969 · function

```
TWeakPtr<FHierarchyElementViewModel> FHierarchyElementViewModel::GetParent()
```

AST · строки 969–969

```
969 Возвращает Parent
```

<a id="sym-1023933"></a>

## FHierarchyElementViewModel::GetRowStyle

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 971 · function

```
const FTableRowStyle * FHierarchyElementViewModel::GetRowStyle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 971–971

```
971 Возвращает nullptr
```

<a id="sym-1023934"></a>

## FHierarchyElementViewModel::PostAddFixup

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 975 · function

```
void FHierarchyElementViewModel::PostAddFixup()
```

AST · строки 975–975

```
975 Пустое тело функции.
```

<a id="sym-1023935"></a>

## FHierarchyElementViewModel::PostOnDroppedOn

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 979 · function

```
void FHierarchyElementViewModel::PostOnDroppedOn(TSharedPtr<FHierarchyElementViewModel> DroppedElementViewModel)
```

AST · строки 979–979

```
979 Пустое тело функции.
```

<a id="sym-1023936"></a>

## FHierarchyElementViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 983 · function

```
FResultWithUserFeedback FHierarchyElementViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 983–983

```
983 Возвращает false
```

<a id="sym-1023937"></a>

## FHierarchyElementViewModel::CanDragInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 986 · function

```
FResultWithUserFeedback FHierarchyElementViewModel::CanDragInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 986–986

```
986 Возвращает false
```

<a id="sym-1023938"></a>

## FHierarchyElementViewModel::CanRenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 989 · function

```
bool FHierarchyElementViewModel::CanRenameInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 989–989

```
989 Возвращает false
```

<a id="sym-1023939"></a>

## FHierarchyElementViewModel::RenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 991 · function

```
void FHierarchyElementViewModel::RenameInternal(FName NewName)
```

AST · строки 991–991

```
991 Пустое тело функции.
```

<a id="sym-1023940"></a>

## FHierarchyElementViewModel::CanDeleteInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 994 · function

```
bool FHierarchyElementViewModel::CanDeleteInternal()
```

Возвращает результат IsForHierarchy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает IsForHierarchy()
```

<a id="sym-1023941"></a>

## FHierarchyElementViewModel::IsExpandedByDefaultInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 996 · prototype

```
UE_API bool FHierarchyElementViewModel::IsExpandedByDefaultInternal() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023501)

<a id="sym-1023942"></a>

## FHierarchyElementViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 999 · prototype

```
UE_API FResultWithUserFeedback FHierarchyElementViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023502)

Комментарий исходника

```
Should return true if the given drag drop operation is allowed to succeed.
```

<a id="sym-1023943"></a>

## FHierarchyElementViewModel::RefreshChildrenDataInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1002 · function

```
void FHierarchyElementViewModel::RefreshChildrenDataInternal()
```

AST · строки 1002–1002

```
1002 Пустое тело функции.
```

<a id="sym-1023944"></a>

## FHierarchyElementViewModel::SyncViewModelsToDataInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1005 · function

```
void FHierarchyElementViewModel::SyncViewModelsToDataInternal()
```

AST · строки 1005–1005

```
1005 Пустое тело функции.
```

<a id="sym-1023945"></a>

## FHierarchyElementViewModel::FinalizeInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1008 · function

```
void FHierarchyElementViewModel::FinalizeInternal()
```

AST · строки 1008–1008

```
1008 Пустое тело функции.
```

<a id="sym-1023946"></a>

## FHierarchyElementViewModel::PropagateOnChildSynced

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1010 · prototype

```
UE_API void FHierarchyElementViewModel::PropagateOnChildSynced()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023503)

<a id="sym-1023947"></a>

## FHierarchyElementViewModel::GetChildrenViewModelsForType

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1042 · function

```
void FHierarchyElementViewModel::GetChildrenViewModelsForType(TArray<TSharedPtr<ViewModelClass>> & OutChildren,bool bRecursive) const
```

AST · строки 1042–1059

```
1044 Перебор — for(auto& Child : Children)
1046   Если (Child->GetData()->IsA<DataClass>())
1048     Вызывает OutChildren.Add(StaticCastSharedPtr<ViewModelClass>(Child))
1052 Если (bRecursive)
1054   Перебор — for(auto& Child : Children)
1056     Вызывает Child->GetChildrenViewModelsForType<DataClass, ViewModelClass>(OutChildren, bRecursive)
```

<a id="sym-1023948"></a>

## FHierarchyRootViewModel::DECLARE_DELEGATE

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1064 · function

```
FOnSyncPropagated FHierarchyRootViewModel::DECLARE_DELEGATE(FOnSectionsChanged)
```

Границы Ctags · строки 1064–1067

```
1067 Пустое тело функции.
```

<a id="sym-1023949"></a>

## FHierarchyRootViewModel::~FHierarchyRootViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1068 · prototype

```
UE_API FHierarchyRootViewModel::~FHierarchyRootViewModel()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023504)

<a id="sym-1023950"></a>

## FHierarchyRootViewModel::Initialize

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1070 · prototype

```
UE_API void FHierarchyRootViewModel::Initialize()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023505)

<a id="sym-1023951"></a>

## FHierarchyRootViewModel::CanHaveChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1072 · function

```
FResultWithUserFeedback FHierarchyRootViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1072–1072

```
1072 Возвращает true
```

<a id="sym-1023952"></a>

## FHierarchyRootViewModel::AddSection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1074 · prototype

```
UE_API TSharedPtr<struct FHierarchySectionViewModel> FHierarchyRootViewModel::AddSection()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023508)

<a id="sym-1023953"></a>

## FHierarchyRootViewModel::DeleteSection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1075 · prototype

```
UE_API void FHierarchyRootViewModel::DeleteSection(TSharedPtr<FHierarchyElementViewModel> SectionViewModel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023509)

<a id="sym-1023954"></a>

## FHierarchyRootViewModel::GetSectionViewModels

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1076 · function

```
TArray<TSharedPtr<struct FHierarchySectionViewModel>> & FHierarchyRootViewModel::GetSectionViewModels()
```

Границы Ctags · строки 1076–1076

```
1076 Возвращает SectionViewModels
```

<a id="sym-1023955"></a>

## FHierarchyRootViewModel::OnSyncPropagated

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1078 · function

```
FOnSyncPropagated & FHierarchyRootViewModel::OnSyncPropagated()
```

Границы Ctags · строки 1078–1078

```
1078 Возвращает OnSyncPropagatedDelegate
```

<a id="sym-1023956"></a>

## FHierarchyRootViewModel::OnSectionsChanged

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1081 · function

```
FOnSectionsChanged & FHierarchyRootViewModel::OnSectionsChanged()
```

Границы Ctags · строки 1081–1081

```
1081 Возвращает OnSectionsChangedDelegate
```

<a id="sym-1023957"></a>

## FHierarchyRootViewModel::OnSectionAdded

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1083 · function

```
FOnSingleSectionChanged & FHierarchyRootViewModel::OnSectionAdded()
```

Границы Ctags · строки 1083–1083

```
1083 Возвращает OnSectionAddedDelegate
```

<a id="sym-1023958"></a>

## FHierarchyRootViewModel::OnSectionDeleted

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1084 · function

```
FOnSingleSectionChanged & FHierarchyRootViewModel::OnSectionDeleted()
```

Границы Ctags · строки 1084–1084

```
1084 Возвращает OnSectionDeletedDelegate
```

<a id="sym-1023959"></a>

## FHierarchyRootViewModel::PreEditHierarchyStructure

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1086 · function

```
void FHierarchyRootViewModel::PreEditHierarchyStructure()
```

AST · строки 1086–1086

```
1086 Пустое тело функции.
```

<a id="sym-1023960"></a>

## FHierarchyRootViewModel::PostEditHierarchyStructure

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1087 · function

```
void FHierarchyRootViewModel::PostEditHierarchyStructure()
```

AST · строки 1087–1087

```
1087 Пустое тело функции.
```

<a id="sym-1023961"></a>

## FHierarchyRootViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1089 · function

```
FResultWithUserFeedback FHierarchyRootViewModel::IsEditableByUser()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1089–1089

```
1089 Возвращает true
```

<a id="sym-1023962"></a>

## FHierarchyRootViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1090 · prototype

```
UE_API FResultWithUserFeedback FHierarchyRootViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023506)

<a id="sym-1023963"></a>

## FHierarchyRootViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1091 · prototype

```
UE_API FResultWithUserFeedback FHierarchyRootViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023507)

<a id="sym-1023964"></a>

## FHierarchyRootViewModel::PropagateOnSynced

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1093 · prototype

```
UE_API void FHierarchyRootViewModel::PropagateOnSynced()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023514)

<a id="sym-1023965"></a>

## FHierarchyRootViewModel::SyncViewModelsToDataInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1094 · prototype

```
UE_API void FHierarchyRootViewModel::SyncViewModelsToDataInternal()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023510)

<a id="sym-1023966"></a>

## FHierarchyRootViewModel::PostOnDroppedOn

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1095 · prototype

```
UE_API void FHierarchyRootViewModel::PostOnDroppedOn(TSharedPtr<FHierarchyElementViewModel> DroppedElementViewModel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023513)

<a id="sym-1023967"></a>

## FHierarchySectionViewModel::FHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1107 · prototype

```
UE_API FHierarchySectionViewModel::FHierarchySectionViewModel(UHierarchySection * InItem,TSharedRef<FHierarchyRootViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023515)

<a id="sym-1023968"></a>

## FHierarchySectionViewModel::~FHierarchySectionViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1108 · prototype

```
FHierarchySectionViewModel::~FHierarchySectionViewModel()
```

Явное объявление · строки 1108–1108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023969"></a>

## FHierarchySectionViewModel::GetSectionData

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1111 · prototype

```
UE_API const UHierarchySection * FHierarchySectionViewModel::GetSectionData() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023516)

Комментарий исходника

```
A custom function to retrieve data; if it's the all section, we want to return nullptr as that's what it serializes as.
```

<a id="sym-1023970"></a>

## FHierarchySectionViewModel::ToString

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1113 · prototype

```
UE_API FString FHierarchySectionViewModel::ToString() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023517)

<a id="sym-1023971"></a>

## FHierarchySectionViewModel::SetSectionName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1115 · prototype

```
UE_API void FHierarchySectionViewModel::SetSectionName(FName InSectionName)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023518)

<a id="sym-1023972"></a>

## FHierarchySectionViewModel::GetSectionName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1116 · prototype

```
UE_API FName FHierarchySectionViewModel::GetSectionName() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023519)

<a id="sym-1023973"></a>

## FHierarchySectionViewModel::SetSectionNameAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1118 · prototype

```
UE_API void FHierarchySectionViewModel::SetSectionNameAsText(const FText & Text)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023520)

<a id="sym-1023974"></a>

## FHierarchySectionViewModel::GetSectionNameAsText

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1119 · prototype

```
UE_API FText FHierarchySectionViewModel::GetSectionNameAsText() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023521)

<a id="sym-1023975"></a>

## FHierarchySectionViewModel::GetSectionTooltip

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1120 · prototype

```
UE_API FText FHierarchySectionViewModel::GetSectionTooltip() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023522)

<a id="sym-1023976"></a>

## FHierarchySectionViewModel::SetSectionImage

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1122 · function

```
void FHierarchySectionViewModel::SetSectionImage(const FSlateBrush * InSectionImage)
```

Выполняет присваивание SectionImage из InSectionImage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1122–1122

```
1122 Записывает в SectionImage значение InSectionImage
```

<a id="sym-1023977"></a>

## FHierarchySectionViewModel::GetSectionImageBrush

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1123 · function

```
const FSlateBrush * FHierarchySectionViewModel::GetSectionImageBrush() const
```

AST · строки 1123–1123

```
1123 Возвращает SectionImage ? SectionImage : FAppStyle::GetNoBrush()
```

<a id="sym-1023978"></a>

## FHierarchySectionViewModel::IsAllSection

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1125 · function

```
bool FHierarchySectionViewModel::IsAllSection() const
```

AST · строки 1125–1125

```
1125 Возвращает GetData()->GetFName() == UDataHierarchyViewModelBase::AllSectionHierarchyObjectName || GetData()->GetFName() == UDataHierarchyViewModelBase::AllSectionSourceObjectName
```

<a id="sym-1023979"></a>

## FHierarchySectionViewModel::AllowEditingInDetailsPanel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1127 · prototype

```
UE_API bool FHierarchySectionViewModel::AllowEditingInDetailsPanel() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023523)

<a id="sym-1023980"></a>

## FHierarchySectionViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1130 · prototype

```
UE_API FResultWithUserFeedback FHierarchySectionViewModel::IsEditableByUser()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023524)

Комментарий исходника

```
Only hierarchy sections are editable
```

<a id="sym-1023981"></a>

## FHierarchySectionViewModel::CanHaveChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1132 · function

```
FResultWithUserFeedback FHierarchySectionViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1132–1132

```
1132 Возвращает true
```

<a id="sym-1023982"></a>

## FHierarchySectionViewModel::CanDragInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1133 · prototype

```
UE_API FResultWithUserFeedback FHierarchySectionViewModel::CanDragInternal()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023525)

<a id="sym-1023983"></a>

## FHierarchySectionViewModel::CanRenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1136 · prototype

```
UE_API bool FHierarchySectionViewModel::CanRenameInternal()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023526)

Комментарий исходника

```
We can only rename hierarchy sections
```

<a id="sym-1023984"></a>

## FHierarchySectionViewModel::RenameInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1137 · function

```
void FHierarchySectionViewModel::RenameInternal(FName NewName)
```

AST · строки 1137–1137

```
1137 Вызывает GetDataMutable<UHierarchySection>()->SetSectionName(NewName)
```

<a id="sym-1023985"></a>

## FHierarchySectionViewModel::CanDeleteInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1139 · prototype

```
UE_API bool FHierarchySectionViewModel::CanDeleteInternal()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023527)

<a id="sym-1023986"></a>

## FHierarchySectionViewModel::OnDroppedOnOverride

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1142 · prototype

```
UE_API TOptional<bool> FHierarchySectionViewModel::OnDroppedOnOverride(TSharedPtr<FHierarchyElementViewModel> DroppedItem,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023528)

Комментарий исходника

```
We override the default dropped on behavior given sections don't actually contain children.
```

<a id="sym-1023987"></a>

## FHierarchySectionViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1143 · prototype

```
UE_API FResultWithUserFeedback FHierarchySectionViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElement)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023529)

<a id="sym-1023988"></a>

## FHierarchySectionViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1144 · prototype

```
UE_API FResultWithUserFeedback FHierarchySectionViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023530)

<a id="sym-1023989"></a>

## FHierarchySectionViewModel::FinalizeInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1146 · prototype

```
UE_API void FHierarchySectionViewModel::FinalizeInternal()
```

[Разбор связанной реализации](symbols-1024.md#sym-1023531)

<a id="sym-1023990"></a>

## FHierarchyItemViewModel::FHierarchyItemViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1154 · function

```
FHierarchyItemViewModel::FHierarchyItemViewModel(UHierarchyItem * InElement,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 1154–1154

```
1154 Инициализирует — : FHierarchyElementViewModel(InElement, InParent, InHierarchyViewModel, InParent->IsForHierarchy())
1154 Пустое тело функции.
```

<a id="sym-1023991"></a>

## FHierarchyItemViewModel::~FHierarchyItemViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1156 · prototype

```
FHierarchyItemViewModel::~FHierarchyItemViewModel()
```

Явное объявление · строки 1156–1156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1023992"></a>

## FHierarchyItemViewModel::IsEditableByUser

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1158 · function

```
FResultWithUserFeedback FHierarchyItemViewModel::IsEditableByUser()
```

Возвращает результат FResultWithUserFeedback с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1158

```
1158 Возвращает FResultWithUserFeedback(true)
```

<a id="sym-1023993"></a>

## FHierarchyItemViewModel::CanHaveChildren

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1159 · function

```
FResultWithUserFeedback FHierarchyItemViewModel::CanHaveChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1159–1159

```
1159 Возвращает false
```

<a id="sym-1023994"></a>

## FHierarchyItemViewModel::CanDragInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1160 · function

```
FResultWithUserFeedback FHierarchyItemViewModel::CanDragInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1160–1160

```
1160 Возвращает true
```

<a id="sym-1023995"></a>

## FHierarchyItemViewModel::CanContainInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1162 · prototype

```
UE_API FResultWithUserFeedback FHierarchyItemViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElement)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023532)

<a id="sym-1023996"></a>

## FHierarchyItemViewModel::CanDropOnInternal

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1163 · prototype

```
UE_API FResultWithUserFeedback FHierarchyItemViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

[Разбор связанной реализации](symbols-1024.md#sym-1023533)

<a id="sym-1023997"></a>

## FHierarchyItemViewModel::GetRowStyle

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1165 · prototype

```
UE_API const FTableRowStyle * FHierarchyItemViewModel::GetRowStyle() const
```

[Разбор связанной реализации](symbols-1024.md#sym-1023534)

<a id="sym-1023998"></a>

## FHierarchyCategoryViewModel::FHierarchyCategoryViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1170 · function

```
FHierarchyCategoryViewModel::FHierarchyCategoryViewModel(UHierarchyCategory * InCategory,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 1170–1170

```
1170 Инициализирует — : FHierarchyElementViewModel(InCategory, InParent, InHierarchyViewModel, InParent->IsForHierarchy())
1170 Пустое тело функции.
```

<a id="sym-1023999"></a>

## FHierarchyCategoryViewModel::~FHierarchyCategoryViewModel

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1171 · prototype

```
FHierarchyCategoryViewModel::~FHierarchyCategoryViewModel()
```

Явное объявление · строки 1171–1171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1024000"></a>

## FHierarchyCategoryViewModel::SetCategoryName

Source/Editor/DataHierarchyEditor/Public/DataHierarchyViewModelBase.h, строка 1173 · function

```
void FHierarchyCategoryViewModel::SetCategoryName(FName InText)
```

AST · строки 1173–1173

```
1173 Вызывает GetDataMutable<UHierarchyCategory>()->SetCategoryName(InText)
```

