# Записи 1068001–1069000

[По модулям](README.md) · [Предыдущий том](symbols-1068.md) · [Следующий том](symbols-1070.md)

<a id="sym-1068001"></a>

## FAnimTimeSliderController::ZoomByDelta

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1184 · function

```
bool FAnimTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 1184–1203

```
1186 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
1187 Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
1188 Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
1189 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
1190 Объявляет — const double OutputChange = OutputViewSize * InDelta;
1192 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MousePositionFraction);
1193 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.f - MousePositionFraction));
1195 Если ( NewViewOutputMin < NewViewOutputMax )
1197   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
1198   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
1199   Возвращает true
1202 Возвращает false
```

<a id="sym-1068002"></a>

## FAnimTimeSliderController::PanByDelta

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1205 · function

```
void FAnimTimeSliderController::PanByDelta(float InDelta)
```

AST · строки 1205–1220

```
1207 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
1209 Объявляет — const double CurrentMin = LocalViewRange.GetLowerBoundValue();
1210 Объявляет — const double CurrentMax = LocalViewRange.GetUpperBoundValue();
1213 Обновляет InDelta операцией *= с ScrubConstants::ScrollPanFraction * static_cast<float>(CurrentMax - CurrentMin)
1215 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
1216 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
1218 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
1219 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-1068003"></a>

## FAnimTimeSliderController::HitTestRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1223 · function

```
bool FAnimTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 1223–1236

```
1225 Если (Range.HasLowerBound())
1227   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
1228   Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
1231   Возвращает HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits && HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits
1235 Возвращает false
```

<a id="sym-1068004"></a>

## FAnimTimeSliderController::HitTestRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1238 · function

```
bool FAnimTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 1238–1251

```
1240 Если (Range.HasUpperBound())
1242   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
1243   Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
1246   Возвращает HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits
1250 Возвращает false
```

<a id="sym-1068005"></a>

## FAnimTimeSliderController::HitTestTime

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1253 · function

```
bool FAnimTimeSliderController::HitTestTime(const FScrubRangeToScreen & RangeToScreen,double Time,float HitPixel) const
```

AST · строки 1253–1261

```
1255 Объявляет — static float HalfBrushSizeInStateUnits = 5.5f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
1256 Объявляет — const float TimePixel = RangeToScreen.InputToLocalX(Time);
1259 Возвращает HitPixel >= TimePixel - MouseTolerance - HalfBrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= TimePixel + MouseTolerance + HalfBrushSizeInStateUnits + DragToleranceSlateUnits
```

<a id="sym-1068006"></a>

## FAnimTimeSliderController::SetPlaybackRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1263 · function

```
void FAnimTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

AST · строки 1263–1271

```
1265 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1267 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
1269   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-1068007"></a>

## FAnimTimeSliderController::SetPlaybackRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1273 · function

```
void FAnimTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

AST · строки 1273–1281

```
1275 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1277 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
1279   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), NewEnd))
```

<a id="sym-1068008"></a>

## FAnimTimeSliderController::SetSelectionRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1283 · function

```
void FAnimTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

AST · строки 1283–1295

```
1285 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
1287 Если (SelectionRange.IsEmpty())
1289   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
1291 Иначе
1291   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
1293     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-1068009"></a>

## FAnimTimeSliderController::SetSelectionRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1297 · function

```
void FAnimTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

AST · строки 1297–1309

```
1299 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
1301 Если (SelectionRange.IsEmpty())
1303   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
1305 Иначе
1305   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
1307     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), NewEnd))
```

<a id="sym-1068010"></a>

## FAnimTimeSliderController::HitTestTimes

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1311 · function

```
int32 FAnimTimeSliderController::HitTestTimes(const FScrubRangeToScreen & RangeToScreen,float HitPixel) const
```

AST · строки 1311–1325

```
1313 Объявляет — const TArray<double>& Times = WeakModel.Pin()->GetEditableTimes();
1314 Объявляет — int32 NumTimes = Times.Num();
1315 Цикл — for(int32 TimeIndex = 0; TimeIndex < NumTimes; ++TimeIndex)
1317   Объявляет — const double Time = WeakModel.Pin()->GetEditableTimes()[TimeIndex];
1318   Если (HitTestTime(RangeToScreen, Time, HitPixel))
1320     Возвращает TimeIndex
1324 Возвращает INDEX_NONE
```

<a id="sym-1068011"></a>

## FAnimTimeSliderController::SetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.cpp, строка 1327 · function

```
void FAnimTimeSliderController::SetEditableTime(int32 TimeIndex,float Time,bool bIsDragging)
```

AST · строки 1327–1331

```
1329 Объявляет — TSharedPtr<FAnimModel> Model = WeakModel.Pin();
1330 Вызывает Model->SetEditableTime(TimeIndex, Time, bIsDragging)
```

<a id="sym-1068012"></a>

## FPaintSectionAreaViewArgs::FPaintSectionAreaViewArgs

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 20 · function

```
FPaintSectionAreaViewArgs::FPaintSectionAreaViewArgs()
```

AST · строки 20–22

```
21 Инициализирует — : bDisplayTickLines(false), bDisplayScrubPosition(false)
22 Пустое тело функции.
```

<a id="sym-1068013"></a>

## FAnimTimeSliderController::FAnimTimeSliderController

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 38 · prototype

```
FAnimTimeSliderController::FAnimTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FAnimModel> InWeakModel,TWeakPtr<SAnimTimeline> InWeakTimeline,TSharedPtr<INumericTypeInterface<double>> InSecondaryNumericTypeInterface)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067969)

<a id="sym-1068014"></a>

## FAnimTimeSliderController::DetermineOptimalSpacing

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 49 · prototype

```
float FAnimTimeSliderController::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-1068015"></a>

## FAnimTimeSliderController::OnPaintTimeSlider

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 52 · prototype

```
int32 FAnimTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067975)

Комментарий исходника

```
ITimeSliderController Interface
```

<a id="sym-1068016"></a>

## FAnimTimeSliderController::OnPaintViewArea

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 53 · prototype

```
int32 FAnimTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067988)

<a id="sym-1068017"></a>

## FAnimTimeSliderController::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 54 · prototype

```
FReply FAnimTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067980)

<a id="sym-1068018"></a>

## FAnimTimeSliderController::OnTimeSliderMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 55 · prototype

```
FReply FAnimTimeSliderController::OnTimeSliderMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067981)

<a id="sym-1068019"></a>

## FAnimTimeSliderController::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 56 · prototype

```
FReply FAnimTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067982)

<a id="sym-1068020"></a>

## FAnimTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 57 · prototype

```
FReply FAnimTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067983)

<a id="sym-1068021"></a>

## FAnimTimeSliderController::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 58 · prototype

```
FReply FAnimTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067984)

<a id="sym-1068022"></a>

## FAnimTimeSliderController::OnMouseWheel

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 59 · prototype

```
FReply FAnimTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067986)

<a id="sym-1068023"></a>

## FAnimTimeSliderController::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 60 · prototype

```
FCursorReply FAnimTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067987)

<a id="sym-1068024"></a>

## FAnimTimeSliderController::SetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 61 · prototype

```
void FAnimTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067998)

<a id="sym-1068025"></a>

## FAnimTimeSliderController::SetClampRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 62 · prototype

```
void FAnimTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067999)

<a id="sym-1068026"></a>

## FAnimTimeSliderController::SetPlayRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 63 · prototype

```
void FAnimTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-1068.md#sym-1068000)

<a id="sym-1068027"></a>

## FAnimTimeSliderController::GetDisplayRate

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 64 · function

```
FFrameRate FAnimTimeSliderController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-1068028"></a>

## FAnimTimeSliderController::GetTickResolution

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 65 · function

```
FFrameRate FAnimTimeSliderController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-1068029"></a>

## FAnimTimeSliderController::GetViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 66 · function

```
FAnimatedRange FAnimTimeSliderController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-1068030"></a>

## FAnimTimeSliderController::GetClampRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 67 · function

```
FAnimatedRange FAnimTimeSliderController::GetClampRange() const
```

Возвращает результат TimeSliderArgs.ClampRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TimeSliderArgs.ClampRange.Get()
```

<a id="sym-1068031"></a>

## FAnimTimeSliderController::GetPlayRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 68 · function

```
TRange<FFrameNumber> FAnimTimeSliderController::GetPlayRange() const
```

AST · строки 68–68

```
68 Возвращает TimeSliderArgs.PlaybackRange.Get(TRange<FFrameNumber>())
```

<a id="sym-1068032"></a>

## FAnimTimeSliderController::GetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 69 · function

```
FFrameTime FAnimTimeSliderController::GetScrubPosition() const
```

Возвращает результат TimeSliderArgs.ScrubPosition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TimeSliderArgs.ScrubPosition.Get()
```

<a id="sym-1068033"></a>

## FAnimTimeSliderController::SetScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 70 · function

```
void FAnimTimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

Передаёт управление TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound с аргументами InTime, false, bEvaluate. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(InTime, false, bEvaluate)
```

<a id="sym-1068034"></a>

## FAnimTimeSliderController::ClampViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 79 · prototype

```
void FAnimTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067997)

Комментарий исходника

```
Clamp the given range to the clamp range 

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
```

<a id="sym-1068035"></a>

## FAnimTimeSliderController::ZoomByDelta

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 87 · prototype

```
bool FAnimTimeSliderController::ZoomByDelta(float InDelta,float ZoomBias=0.5f)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068001)

Комментарий исходника

```
Zoom the range by a given delta.

@param InDelta		The total amount to zoom by (+ve = zoom out, -ve = zoom in)
@param ZoomBias		Bias to apply to lower/upper extents of the range. (0 = lower, 0.5 = equal, 1 = upper)
```

<a id="sym-1068036"></a>

## FAnimTimeSliderController::PanByDelta

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 94 · prototype

```
void FAnimTimeSliderController::PanByDelta(float InDelta)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068002)

Комментарий исходника

```
Pan the range by a given delta

@param InDelta		The total amount to pan by (+ve = pan forwards in time, -ve = pan backwards in time)
```

<a id="sym-1068037"></a>

## FAnimTimeSliderController::GetFrameTimeFromMouse

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 97 · prototype

```
FFrameTime FAnimTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067989)

Комментарий исходника

```
Determine frame time from a mouse position
```

<a id="sym-1068038"></a>

## FAnimTimeSliderController::CommitScrubPosition

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 110 · prototype

```
void FAnimTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067985)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
```

<a id="sym-1068039"></a>

## FAnimTimeSliderController::DrawTicks

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 120 · prototype

```
void FAnimTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067974)

Комментарий исходника

```
Draw time tick marks

@param OutDrawElements	List to add draw elements to
@param ViewRange			The currently visible time range in seconds
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-1068040"></a>

## FAnimTimeSliderController::DrawSelectionRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 127 · prototype

```
int32 FAnimTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067976)

Комментарий исходника

```
Draw the selection range.

@return The new layer ID.
```

<a id="sym-1068041"></a>

## FAnimTimeSliderController::DrawPlaybackRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 134 · prototype

```
int32 FAnimTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067977)

Комментарий исходника

```
Draw the playback range.

@return the new layer ID
```

<a id="sym-1068042"></a>

## FAnimTimeSliderController::HitTestRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 141 · prototype

```
bool FAnimTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068003)

Комментарий исходника

```
Hit test the lower bound of a range
```

<a id="sym-1068043"></a>

## FAnimTimeSliderController::HitTestRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 146 · prototype

```
bool FAnimTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068004)

Комментарий исходника

```
Hit test the upper bound of a range
```

<a id="sym-1068044"></a>

## FAnimTimeSliderController::HitTestTime

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 151 · prototype

```
bool FAnimTimeSliderController::HitTestTime(const FScrubRangeToScreen & RangeToScreen,double Time,float HitPixel) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068005)

Комментарий исходника

```
Hit test a time
```

<a id="sym-1068045"></a>

## FAnimTimeSliderController::HitTestTimes

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 157 · prototype

```
int32 FAnimTimeSliderController::HitTestTimes(const FScrubRangeToScreen & RangeToScreen,float HitPixel) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068010)

Комментарий исходника

```
Hit test draggable times
@return the index of the hit time, or INDEX_NONE if not hit
```

<a id="sym-1068046"></a>

## FAnimTimeSliderController::SetPlaybackRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 159 · prototype

```
void FAnimTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068006)

<a id="sym-1068047"></a>

## FAnimTimeSliderController::SetPlaybackRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 160 · prototype

```
void FAnimTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068007)

<a id="sym-1068048"></a>

## FAnimTimeSliderController::SetSelectionRangeStart

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 162 · prototype

```
void FAnimTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068008)

<a id="sym-1068049"></a>

## FAnimTimeSliderController::SetSelectionRangeEnd

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 163 · prototype

```
void FAnimTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068009)

<a id="sym-1068050"></a>

## FAnimTimeSliderController::OpenSetPlaybackRangeMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 165 · prototype

```
TSharedRef<SWidget> FAnimTimeSliderController::OpenSetPlaybackRangeMenu(FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067990)

<a id="sym-1068051"></a>

## FAnimTimeSliderController::ComputeFrameTimeFromMouse

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 166 · prototype

```
FFrameTime FAnimTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping=true) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067970)

<a id="sym-1068052"></a>

## FAnimTimeSliderController::ResetMouseDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 169 · prototype

```
void FAnimTimeSliderController::ResetMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1068.md#sym-1067979)

Комментарий исходника

```
Cache the state a mouse interaction starts from, shared by all mouse down entry points
```

<a id="sym-1068053"></a>

## FAnimTimeSliderController::GetHitTestScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 180 · prototype

```
FScrubPixelRange FAnimTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067971)

<a id="sym-1068054"></a>

## FAnimTimeSliderController::GetScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 182 · prototype

```
FScrubPixelRange FAnimTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067972)

<a id="sym-1068055"></a>

## FAnimTimeSliderController::GetScrubberPixelRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 183 · prototype

```
FScrubPixelRange FAnimTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067973)

<a id="sym-1068056"></a>

## FAnimTimeSliderController::SetEditableTime

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 185 · prototype

```
void FAnimTimeSliderController::SetEditableTime(int32 TimeIndex,float Time,bool bIsDragging)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068011)

<a id="sym-1068057"></a>

## FAnimTimeSliderController::DrawEditableTimes

Source/Editor/Persona/Private/AnimTimeline/AnimTimeSliderController.h, строка 187 · prototype

```
int32 FAnimTimeSliderController::DrawEditableTimes(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-1068.md#sym-1067978)

<a id="sym-1068058"></a>

## UAnimCurveBaseCopyObject::GetAnimationCurveIdentifier

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 17 · function

```
FAnimationCurveIdentifier UAnimCurveBaseCopyObject::GetAnimationCurveIdentifier() const
```

AST · строки 17–27

```
19 Объявляет — FAnimationCurveIdentifier OutAnimationCurveIdentifier;
21 Записывает в OutAnimationCurveIdentifier.Axis значение Axis
22 Записывает в OutAnimationCurveIdentifier.Channel значение Channel
23 Записывает в OutAnimationCurveIdentifier.CurveName значение CurveName
24 Записывает в OutAnimationCurveIdentifier.CurveType значение CurveType
26 Возвращает OutAnimationCurveIdentifier
```

<a id="sym-1068059"></a>

## UAnimTimelineClipboardContent::AreAllCurvesOfTrackType

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 29 · function

```
bool UAnimTimelineClipboardContent::AreAllCurvesOfTrackType(const ERawCurveTrackTypes Type) const
```

AST · строки 29–40

```
31 Перебор — for (const TObjectPtr<UAnimCurveBaseCopyObject>& CurveCopyObj : Curves)
33   Если (CurveCopyObj->CurveType != Type)
35     Возвращает false
39 Возвращает !Curves.IsEmpty()
```

<a id="sym-1068060"></a>

## UAnimTimelineClipboardContent::IsEmpty

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 42 · function

```
bool UAnimTimelineClipboardContent::IsEmpty() const
```

Возвращает результат Curves.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Curves.IsEmpty()
```

<a id="sym-1068061"></a>

## UAnimTimelineClipboardContent::Create

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 47 · function

```
UAnimTimelineClipboardContent * UAnimTimelineClipboardContent::Create()
```

AST · строки 47–50

```
49 Возвращает NewObject<UAnimTimelineClipboardContent>(GetTransientPackage())
```

<a id="sym-1068062"></a>

## FAnimTimelineClipboardUtilities::CopyContentToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 52 · function

```
void FAnimTimelineClipboardUtilities::CopyContentToClipboard(UAnimTimelineClipboardContent * Content)
```

AST · строки 52–62

```
55 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
58 Объявляет — FStringOutputDevice Archive;
59 Объявляет — const FExportObjectInnerContext Context;
60 Вызывает UExporter::ExportToOutputDevice(&Context, Content, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Content->GetOuter())
61 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-1068063"></a>

## FAnimCurvesClipboardObjectTextFactory::FAnimCurvesClipboardObjectTextFactory

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 68 · function

```
FAnimCurvesClipboardObjectTextFactory::FAnimCurvesClipboardObjectTextFactory()
```

AST · строки 68–72

```
69 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , AnimationCurvesClipboard(nullptr)
71 Пустое тело функции.
```

<a id="sym-1068064"></a>

## FAnimCurvesClipboardObjectTextFactory::CanCreateClass

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 78 · function

```
bool FAnimCurvesClipboardObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 78–85

```
80 Если (InObjectClass->IsChildOf(UAnimTimelineClipboardContent::StaticClass()))
82   Возвращает true
84 Возвращает false
```

<a id="sym-1068065"></a>

## FAnimCurvesClipboardObjectTextFactory::ProcessConstructedObject

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 88 · function

```
void FAnimCurvesClipboardObjectTextFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 88–94

```
90 Если (CreatedObject->IsA<UAnimTimelineClipboardContent>())
92   Записывает в AnimationCurvesClipboard значение CastChecked<UAnimTimelineClipboardContent>(CreatedObject)
```

<a id="sym-1068066"></a>

## FAnimTimelineClipboardUtilities::CanPasteContentToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 97 · function

```
bool FAnimTimelineClipboardUtilities::CanPasteContentToClipboard(const FString & TextToImport)
```

AST · строки 97–101

```
99 Объявляет — const FAnimCurvesClipboardObjectTextFactory ClipboardContentFactory;
100 Возвращает ClipboardContentFactory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1068067"></a>

## FAnimTimelineClipboardUtilities::GetContentFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 103 · function

```
const UAnimTimelineClipboardContent * FAnimTimelineClipboardUtilities::GetContentFromClipboard()
```

AST · строки 103–118

```
106 Объявляет — FString ClipboardText;
107 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
110 Если (CanPasteContentToClipboard(ClipboardText))
112   Объявляет — FAnimCurvesClipboardObjectTextFactory ClipboardContentFactory;
113   Вызывает ClipboardContentFactory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardText)
114   Возвращает ClipboardContentFactory.AnimationCurvesClipboard
117 Возвращает nullptr
```

<a id="sym-1068068"></a>

## UAnimCurveBaseCopyObject::UAnimCurveBaseCopyObject

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 120 · function

```
UAnimCurveBaseCopyObject::UAnimCurveBaseCopyObject()
```

AST · строки 120–122

```
120 Инициализирует — : CurveName(NAME_None), CurveType(ERawCurveTrackTypes::RCT_MAX), Channel(ETransformCurveChannel::Invalid), Axis(EVectorCurveChannel::Invalid), OriginName(NAME_None)
121 Пустое тело функции.
```

<a id="sym-1068069"></a>

## FAnimTimelineClipboardUtilities::CopySelectedTracksToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 124 · function

```
bool FAnimTimelineClipboardUtilities::CopySelectedTracksToClipboard(const TSet<TSharedRef<FAnimTimelineTrack>> & CurveTracks,UAnimTimelineClipboardContent * ClipboardContent)
```

AST · строки 124–136

```
126 Вызывает check(ClipboardContent != nullptr)
128 Объявляет — const int32 StartSize = ClipboardContent->Curves.Num();
130 Перебор — for (const TSharedRef<FAnimTimelineTrack>& SelectedTrack : CurveTracks)
132   Вызывает SelectedTrack->Copy(ClipboardContent)
135 Возвращает StartSize != ClipboardContent->Curves.Num()
```

<a id="sym-1068070"></a>

## FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 138 · function

```
bool FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard(const TSet<TSharedRef<FAnimTimelineTrack>> & SelectedTracks)
```

AST · строки 138–175

```
140 Объявляет — const UAnimTimelineClipboardContent* ClipboardContent = FAnimTimelineClipboardUtilities::GetContentFromClipboard();
143 Если (ClipboardContent && !ClipboardContent->IsEmpty())
146   Если (SelectedTracks.Num() != 1)
148     Возвращает false
151   Объявляет — const TSharedRef<FAnimTimelineTrack> Track = *SelectedTracks.CreateConstIterator();
153   Если (Track->IsA<FAnimTimelineTrack_Curve>())
155     Объявляет — const FAnimTimelineTrack_Curve & CurveTrack = Track->As<FAnimTimelineTrack_Curve>();
158     Объявляет — FName CurveName;
159     Объявляет — ERawCurveTrackTypes CurveType;
160     Объявляет — int32 CurveIndex;
161     Вызывает CurveTrack.GetCurveEditInfo(0 /* Unused */, CurveName, CurveType, CurveIndex)
164     Объявляет — const bool bIsPastingFloatTrackIntoSubtrack = (!CurveTrack.GetCurves().IsEmpty() && ClipboardContent->AreAllCurvesOfTrackType(ERawCurveTrackTypes::RCT_Float));
167     Объявляет — const bool bDoesSelectedTrackMatchClipboardTrack = ClipboardContent->AreAllCurvesOfTrackType(CurveType);
169     Возвращает (bIsPastingFloatTrackIntoSubtrack || bDoesSelectedTrackMatchClipboardTrack) && ClipboardContent->Curves.Num() == 1
174 Возвращает false
```

<a id="sym-1068071"></a>

## FAnimTimelineClipboardUtilities::OverwriteSelectedCurveDataFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 177 · function

```
void FAnimTimelineClipboardUtilities::OverwriteSelectedCurveDataFromClipboard(const UAnimTimelineClipboardContent * ClipboardContent,const TSet<TSharedRef<FAnimTimelineTrack>> & CurveTracks,UAnimSequenceBase * InTargetSequence)
```

AST с фрагментами · строки 177–256

```
179 Вызывает check(ClipboardContent != nullptr)
180 Вызывает check(InTargetSequence != nullptr)
181 Объявляет — IAnimationDataController& Controller = InTargetSequence->GetController();
185 Если (const TSharedRef<FAnimTimelineTrack>& Track = *CurveTracks.CreateConstIterator(); Track->IsA<FAnimTimelineTrack_Curve>())
187   Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, NSLOCTEXT("AnimTimelineClipboardUtilities", "PasteCurveKeys_Bracket", "Paste Animation Curve Keys"));
189   Объявляет — const FAnimTimelineTrack_Curve & CurveTrack = Track->As<FAnimTimelineTrack_Curve>();
192   Объявляет — FName SelectedCurveTrackName;
193   Объявляет — ERawCurveTrackTypes SelectedCurveTrackType;
194   Объявляет — int32 SelectedCurveTrackIndex;
195   Вызывает CurveTrack.GetCurveEditInfo(0 /* Unused */, SelectedCurveTrackName, SelectedCurveTrackType, SelectedCurveTrackIndex)
196   Объявляет — FAnimationCurveIdentifier SelectedCurveTrackIdentifier(SelectedCurveTrackName, SelectedCurveTrackType);
199   Если (!CurveTrack.GetCurves().IsEmpty() && SelectedCurveTrackType == ERawCurveTrackTypes::RCT_Transform && ClipboardContent->AreAllCurvesOfTrackType(ERawCurveTrackTypes::RCT_Float))
201     Объявляет — const int VectorFloatDataIndex = SelectedCurveTrackIndex % 3;
202     Объявляет — const int TransformDataIndex = SelectedCurveTrackIndex / 3;
205     Записывает в SelectedCurveTrackIdentifier.Channel значение static_cast<ETransformCurveChannel>(TransformDataIndex)
208     Если (const FTransformCurve* SelectedTransform = Controller.GetModel()->FindTransformCurve(SelectedCurveTrackIdentifier))
210       Объявляет — FTransformCurve TempTransformCurve;
214       Вызывает TempTransformCurve.CopyCurve(*SelectedTransform)
215       Объявляет — FVectorCurve* NewVectorCurve = TempTransformCurve.GetVectorCurveByIndex(TransformDataIndex);
216       Записывает в NewVectorCurve->FloatCurves[VectorFloatDataIndex] значение CastChecked<UFloatCurveCopyObject>(ClipboardContent->Curves[0])->Curve.FloatCurve
221       Объявляет — TArray<float> TimeKeys;
222       Объявляет — TArray<FTransform> TransformValues;
223       Вызывает TempTransformCurve.GetKeys(TimeKeys, TransformValues)
224       Вызывает Controller.SetTransformCurveKeys(SelectedCurveTrackIdentifier, TransformValues, TimeKeys)
228     Завершает вызов без значения
232   Если (ClipboardContent->AreAllCurvesOfTrackType(SelectedCurveTrackType))
234     Если (SelectedCurveTrackType == ERawCurveTrackTypes::RCT_Float)
236       Объявляет — const UFloatCurveCopyObject* FloatCurve = Cast<UFloatCurveCopyObject>(ClipboardContent->Curves[0]);
237       Вызывает Controller.SetCurveKeys(SelectedCurveTrackIdentifier, FloatCurve->Curve.FloatCurve.GetConstRefOfKeys())
238       Вызывает Controller.SetCurveFlags(SelectedCurveTrackIdentifier, FloatCurve->Curve.GetCurveTypeFlags())
239       Вызывает Controller.SetCurveComment(SelectedCurveTrackIdentifier, FloatCurve->Curve.Comment)
241     Иначе
241       Если (SelectedCurveTrackType == ERawCurveTrackTypes::RCT_Transform)
243         Объявляет — const UTransformCurveCopyObject* TransformCurve = Cast<UTransformCurveCopyObject>(ClipboardContent->Curves[0]);
245         Объявляет — TArray<float> TimeKeys;
246         Объявляет — TArray<FTransform> TransformValues;
247         Вызывает TransformCurve->Curve.GetKeys(TimeKeys, TransformValues)
249         Вызывает Controller.SetTransformCurveKeys(SelectedCurveTrackIdentifier, TransformValues, TimeKeys)
250         Вызывает Controller.SetCurveFlags(SelectedCurveTrackIdentifier, TransformCurve->Curve.GetCurveTypeFlags())
251         Вызывает Controller.SetCurveComment(SelectedCurveTrackIdentifier, TransformCurve->Curve.Comment)
```

<a id="sym-1068072"></a>

## FAnimTimelineClipboardUtilities::OverwriteOrAddCurvesFromClipboardContent

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.cpp, строка 258 · function

```
void FAnimTimelineClipboardUtilities::OverwriteOrAddCurvesFromClipboardContent(const UAnimTimelineClipboardContent * ClipboardContent,UAnimSequenceBase * InTargetSequence)
```

AST с фрагментами · строки 258–318

```
260 Вызывает check(InTargetSequence != nullptr)
261 Операция — check(ClipboardContent != nullptr) USkeleton * Skeleton = InTargetSequence->GetSkeleton()
264 Вызывает check(Skeleton != nullptr)
265 Объявляет — IAnimationDataController& Controller = InTargetSequence->GetController();
267 Если (ClipboardContent->Curves.Num())
269   Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, NSLOCTEXT("AnimTimelineClipboardUtilities", "PasteCurves_Bracket", "Paste Animation Curves"));
270   Перебор — for (const TObjectPtr<UAnimCurveBaseCopyObject>& InCurveCopyObj : ClipboardContent->Curves)
273     Если (InCurveCopyObj->CurveType != ERawCurveTrackTypes::RCT_Float && InCurveCopyObj->CurveType != ERawCurveTrackTypes::RCT_Transform)
275       Вызывает UE_LOGF(LogAnimation, Warning, "Attempting to paste curve { %ls } of unsupported type { %ls } by animation controller. ", *InCurveCopyObj->CurveName.ToString(), *UEnum::GetValueAsString(InCurveCopyObj->CurveType))
276       Переходит к следующей итерации — continue;
280     Если (InCurveCopyObj->OriginName.Compare(Controller.GetModelInterface().GetObject()->GetOuter()->GetFName()) == 0 && Controller.GetModel()->FindCurve(InCurveCopyObj->GetAnimationCurveIdentifier()))
283       Вызывает UE_LOGF(LogAnimation, Warning, "Attempting to paste already existing curve: %ls", *InCurveCopyObj->CurveName.ToString())
285     Иначе
287       Объявляет — FAnimationCurveIdentifier CurveIdentifier = InCurveCopyObj->GetAnimationCurveIdentifier();
290       Если (!Controller.GetModel()->FindCurve(CurveIdentifier))
292         Вызывает Controller.AddCurve(CurveIdentifier)
295       Если (InCurveCopyObj->CurveType == ERawCurveTrackTypes::RCT_Float)
297         Объявляет — const UFloatCurveCopyObject* FloatCopyObject = Cast<UFloatCurveCopyObject>(InCurveCopyObj);
299         Вызывает Controller.SetCurveKeys(CurveIdentifier, FloatCopyObject->Curve.FloatCurve.GetConstRefOfKeys())
300         Вызывает Controller.SetCurveFlags(CurveIdentifier, FloatCopyObject->Curve.GetCurveTypeFlags())
301         Вызывает Controller.SetCurveComment(CurveIdentifier, FloatCopyObject->Curve.Comment)
303       Иначе
303         Если (InCurveCopyObj->CurveType == ERawCurveTrackTypes::RCT_Transform)
305           Объявляет — const UTransformCurveCopyObject* TransformCopyObject = Cast<UTransformCurveCopyObject>(InCurveCopyObj);
307           Объявляет — TArray<float> TimeKeys;
308           Объявляет — TArray<FTransform> TransformValues;
309           Вызывает TransformCopyObject->Curve.GetKeys(TimeKeys, TransformValues)
311           Вызывает Controller.SetTransformCurveKeys(CurveIdentifier, TransformValues, TimeKeys)
312           Вызывает Controller.SetCurveFlags(CurveIdentifier, TransformCopyObject->Curve.GetCurveTypeFlags())
313           Вызывает Controller.SetCurveComment(CurveIdentifier, TransformCopyObject->Curve.Comment)
```

<a id="sym-1068073"></a>

## UAnimCurveBaseCopyObject::UAnimCurveBaseCopyObject

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 26 · prototype

```
UAnimCurveBaseCopyObject::UAnimCurveBaseCopyObject()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068068)

<a id="sym-1068074"></a>

## UAnimCurveBaseCopyObject::GetAnimationCurveIdentifier

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 51 · prototype

```
FAnimationCurveIdentifier UAnimCurveBaseCopyObject::GetAnimationCurveIdentifier() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068058)

Комментарий исходника

```
Get the information that identifies this curve
```

<a id="sym-1068075"></a>

## UAnimCurveBaseCopyObject::Create

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 59 · function

```
T * UAnimCurveBaseCopyObject::Create()
```

AST · строки 59–62

```
61 Возвращает NewObject<T>(GetTransientPackage(), T::StaticClass(), NAME_None, RF_Transient)
```

<a id="sym-1068076"></a>

## UAnimTimelineClipboardContent::AreAllCurvesOfTrackType

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 115 · prototype

```
bool UAnimTimelineClipboardContent::AreAllCurvesOfTrackType(ERawCurveTrackTypes Type) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068059)

Комментарий исходника

```
Determine if all curve store in clipboard match the given Curve Track Type.
```

<a id="sym-1068077"></a>

## UAnimTimelineClipboardContent::IsEmpty

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 118 · prototype

```
bool UAnimTimelineClipboardContent::IsEmpty() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068060)

Комментарий исходника

```
Determine if clipboard content is empty.
```

<a id="sym-1068078"></a>

## UAnimTimelineClipboardContent::Create

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 121 · prototype

```
UAnimTimelineClipboardContent * UAnimTimelineClipboardContent::Create()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068061)

Комментарий исходника

```
Create new clipboard content object
```

<a id="sym-1068079"></a>

## FAnimTimelineClipboardUtilities::CopyContentToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 129 · prototype

```
void FAnimTimelineClipboardUtilities::CopyContentToClipboard(UAnimTimelineClipboardContent * Content)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068062)

Комментарий исходника

```
Copy anim timeline clipboard content to system's clipboard
```

<a id="sym-1068080"></a>

## FAnimTimelineClipboardUtilities::CanPasteContentToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 132 · prototype

```
bool FAnimTimelineClipboardUtilities::CanPasteContentToClipboard(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068066)

Комментарий исходника

```
Determine if a anim timeline clipboard content can be constructed from system's clipboard
```

<a id="sym-1068081"></a>

## FAnimTimelineClipboardUtilities::GetContentFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 135 · prototype

```
const UAnimTimelineClipboardContent * FAnimTimelineClipboardUtilities::GetContentFromClipboard()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068067)

Комментарий исходника

```
Attempt to get the anim timeline clipboard content from system's clipboard.
```

<a id="sym-1068082"></a>

## FAnimTimelineClipboardUtilities::CopySelectedTracksToClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 145 · prototype

```
bool FAnimTimelineClipboardUtilities::CopySelectedTracksToClipboard(const TSet<TSharedRef<FAnimTimelineTrack>> & CurveTracks,UAnimTimelineClipboardContent * ClipboardContent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068069)

Комментарий исходника

```
Copy all the selected tracks into clipboard content.
@param CurveTracks Selected Tracks in the Animation Timeline Editor
@param ClipboardContent Clipboard object where data will be copied to
@return True if any data was copied
```

<a id="sym-1068083"></a>

## FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 154 · prototype

```
bool FAnimTimelineClipboardUtilities::CanOverwriteSelectedCurveDataFromClipboard(const TSet<TSharedRef<FAnimTimelineTrack>> & SelectedTracks)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068070)

Комментарий исходника

```
Determine if curve data can be pasted into selected curve track data.  
@param SelectedTracks Selected Tracks in the Animation Timeline Editor
@return Whether pasting is possible
```

<a id="sym-1068084"></a>

## FAnimTimelineClipboardUtilities::OverwriteSelectedCurveDataFromClipboard

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 162 · prototype

```
void FAnimTimelineClipboardUtilities::OverwriteSelectedCurveDataFromClipboard(const UAnimTimelineClipboardContent * ClipboardContent,const TSet<TSharedRef<FAnimTimelineTrack>> & CurveTracks,UAnimSequenceBase * InTargetSequence)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068071)

Комментарий исходника

```
Overwrite curve data of the selected curve track with data from the clipboard without changing selected curve identifier.
@param ClipboardContent Clipboard containing the curve(s) to be pasted
@param CurveTracks Selected Tracks in the Animation Timeline Editor
@param InTargetSequence Base Animation Sequence that will be modified
```

<a id="sym-1068085"></a>

## FAnimTimelineClipboardUtilities::OverwriteOrAddCurvesFromClipboardContent

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineClipboard.h, строка 169 · prototype

```
void FAnimTimelineClipboardUtilities::OverwriteOrAddCurvesFromClipboardContent(const UAnimTimelineClipboardContent * ClipboardContent,UAnimSequenceBase * InTargetSequence)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068072)

Комментарий исходника

```
Add or overwrite, if identifiers collide, all the curves from the clipboard object to the given Skeleton's and Controller's UAnimSequenceBase.
@param ClipboardContent Clipboard containing the curves to be pasted
@param InTargetSequence Base Animation Sequence that will be modified
```

<a id="sym-1068086"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 22 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068087"></a>

## FAnimTimelineTrack::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 24 · function

```
FText FAnimTimelineTrack::GetLabel() const
```

AST · строки 24–27

```
26 Возвращает DisplayName
```

<a id="sym-1068088"></a>

## FAnimTimelineTrack::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 29 · function

```
FText FAnimTimelineTrack::GetToolTipText() const
```

AST · строки 29–32

```
31 Возвращает ToolTipText
```

<a id="sym-1068089"></a>

## FAnimTimelineTrack::Traverse_ChildFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 34 · function

```
bool FAnimTimelineTrack::Traverse_ChildFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack)
```

AST · строки 34–45

```
36 Перебор — for (TSharedRef<FAnimTimelineTrack>& Child : Children)
38   Если (!Child->Traverse_ChildFirst(InPredicate, true))
40     Возвращает false
44 Возвращает bIncludeThisTrack ? InPredicate(*this) : true
```

<a id="sym-1068090"></a>

## FAnimTimelineTrack::Traverse_ParentFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 47 · function

```
bool FAnimTimelineTrack::Traverse_ParentFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack)
```

AST · строки 47–63

```
49 Если (bIncludeThisTrack && !InPredicate(*this))
51   Возвращает false
54 Перебор — for (TSharedRef<FAnimTimelineTrack>& Child : Children)
56   Если (!Child->Traverse_ParentFirst(InPredicate, true))
58     Возвращает false
62 Возвращает true
```

<a id="sym-1068091"></a>

## FAnimTimelineTrack::TraverseVisible_ChildFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 65 · function

```
bool FAnimTimelineTrack::TraverseVisible_ChildFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack)
```

AST · строки 65–86

```
68 Если (IsExpanded())
70   Перебор — for (TSharedRef<FAnimTimelineTrack>& Child : Children)
72     Если (Child->IsVisible() && !Child->TraverseVisible_ChildFirst(InPredicate, true))
74       Возвращает false
79 Если (bIncludeThisTrack && IsVisible())
81   Возвращает InPredicate(*this)
85 Возвращает true
```

<a id="sym-1068092"></a>

## FAnimTimelineTrack::TraverseVisible_ParentFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 88 · function

```
bool FAnimTimelineTrack::TraverseVisible_ParentFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack)
```

AST · строки 88–108

```
90 Если (bIncludeThisTrack && IsVisible() && !InPredicate(*this))
92   Возвращает false
96 Если (IsExpanded())
98   Перебор — for (TSharedRef<FAnimTimelineTrack>& Child : Children)
100     Если (Child->IsVisible() && !Child->TraverseVisible_ParentFirst(InPredicate, true))
102       Возвращает false
107 Возвращает true
```

<a id="sym-1068093"></a>

## FAnimTimelineTrack::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 110 · function

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 110–122

```
112 Объявляет — TSharedPtr<SBorder> OuterBorder;
113 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
114 Объявляет — TSharedRef<SWidget> Widget = GenerateStandardOutlinerWidget(InRow, true, OuterBorder, InnerHorizontalBox);
116 Если (bIsHeaderTrack)
118   Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
121 Возвращает Widget
```

<a id="sym-1068094"></a>

## FAnimTimelineTrack::GenerateStandardOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 124 · function

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateStandardOutlinerWidget(const TSharedRef<SAnimOutlinerItem> & InRow,bool bWithLabelText,TSharedPtr<SBorder> & OutOuterBorder,TSharedPtr<SHorizontalBox> & OutInnerHorizontalBox)
```

AST · строки 124–158

```
126 Объявляет — TSharedRef<SWidget> Widget = SAssignNew(OutOuterBorder, SBorder) .ToolTipText(this, &FAnimTimelineTrack::GetToolTipText) .BorderImage(FAppStyle::GetBrush("Sequencer.Section.BackgroundTint")) .BorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.ItemColor")) [ SAssignNew(OutInnerHorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SExpanderArrow, InRow) ] ];
142 Если (bWithLabelText)
144   Операция — OutInnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text(this, &FAnimTimelineTrack::GetLabel) .HighlightText(InRow->GetHighlightText()) ]
157 Возвращает Widget
```

<a id="sym-1068095"></a>

## FAnimTimelineTrack::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 160 · function

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateContainerWidgetForTimeline()
```

AST · строки 160–163

```
162 Возвращает SNullWidget::NullWidget
```

<a id="sym-1068096"></a>

## FAnimTimelineTrack::AddToContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 165 · function

```
void FAnimTimelineTrack::AddToContextMenu(FMenuBuilder & InMenuBuilder,TSet<FName> & InOutExistingMenuTypes) const
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-1068097"></a>

## FAnimTimelineTrack::GetMaxInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 170 · function

```
float FAnimTimelineTrack::GetMaxInput() const
```

AST · строки 170–173

```
172 Возвращает GetModel()->GetAnimSequenceBase()->GetPlayLength()
```

<a id="sym-1068098"></a>

## FAnimTimelineTrack::GetViewMinInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 175 · function

```
float FAnimTimelineTrack::GetViewMinInput() const
```

AST · строки 175–178

```
177 Возвращает static_cast<float>(GetModel()->GetViewRange().GetLowerBoundValue())
```

<a id="sym-1068099"></a>

## FAnimTimelineTrack::GetViewMaxInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 180 · function

```
float FAnimTimelineTrack::GetViewMaxInput() const
```

AST · строки 180–183

```
182 Возвращает static_cast<float>(GetModel()->GetViewRange().GetUpperBoundValue())
```

<a id="sym-1068100"></a>

## FAnimTimelineTrack::GetScrubValue

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 185 · function

```
float FAnimTimelineTrack::GetScrubValue() const
```

AST · строки 185–190

```
187 Объявляет — const FFrameRate FrameRate = GetModel()->GetFrameRate();
188 Объявляет — const int64 Resolution = FMath::RoundToInt(static_cast<double>(GetDefault<UPersonaOptions>()->TimelineScrubSnapValue) * FrameRate.AsDecimal());
189 Возвращает static_cast<float>(static_cast<double>(GetModel()->GetScrubPosition().Value) / static_cast<double>(Resolution))
```

<a id="sym-1068101"></a>

## FAnimTimelineTrack::SelectObjects

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 192 · function

```
void FAnimTimelineTrack::SelectObjects(const TArray<UObject * > & SelectedItems)
```

AST · строки 192–195

```
194 Вызывает GetModel()->SelectObjects(SelectedItems)
```

<a id="sym-1068102"></a>

## FAnimTimelineTrack::OnSetInputViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 197 · function

```
void FAnimTimelineTrack::OnSetInputViewRange(float ViewMin,float ViewMax)
```

AST · строки 197–200

```
199 Вызывает GetModel()->SetViewRange(TRange<double>(ViewMin, ViewMax))
```

<a id="sym-1068103"></a>

## FAnimTimelineTrack::AddChild

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.cpp, строка 202 · function

```
void FAnimTimelineTrack::AddChild(const TSharedRef<FAnimTimelineTrack> & InChild)
```

AST · строки 202–208

```
204 Если (GetMutableDefault<UPersonaOptions>()->GetAllowedAnimationEditorTracks().PassesFilter(InChild->GetTypeName()))
206   Вызывает Children.Add(InChild)
```

<a id="sym-1068104"></a>

## FAnimTrackPadding::FAnimTrackPadding

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 23 · function

```
FAnimTrackPadding::FAnimTrackPadding(float InUniform)
```

AST · строки 23–25

```
24 Инициализирует — : Top(InUniform) , Bottom(InUniform)
25 Пустое тело функции.
```

<a id="sym-1068105"></a>

## FAnimTrackPadding::FAnimTrackPadding

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 27 · function

```
FAnimTrackPadding::FAnimTrackPadding(float InTop,float InBottom)
```

AST · строки 27–29

```
28 Инициализирует — : Top(InTop) , Bottom(InBottom)
29 Пустое тело функции.
```

<a id="sym-1068106"></a>

## FAnimTrackPadding::Combined

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 32 · function

```
float FAnimTrackPadding::Combined() const
```

AST · строки 32–35

```
34 Возвращает Top + Bottom
```

<a id="sym-1068107"></a>

## FAnimTimelineTrack::ANIMTIMELINE_DECLARE_BASE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 71 · prototype

```
FAnimTimelineTrack::ANIMTIMELINE_DECLARE_BASE_TRACK(FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-21)

<a id="sym-1068108"></a>

## FAnimTimelineTrack::FAnimTimelineTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 76 · function

```
FAnimTimelineTrack::FAnimTimelineTrack(const FText & InDisplayName,const FText & InToolTipText,const TSharedPtr<FAnimModel> & InModel,bool bInIsHeaderTrack=false)
```

AST · строки 76–87

```
77 Инициализирует — : Model(InModel) , DisplayName(InDisplayName) , ToolTipText(InToolTipText) , Padding(0.0f) , Height(24.0f) , bIsHovered(false) , bIsVisible(true) , bIsExpanded(true) , bIsHeaderTrack(bInIsHeaderTrack)
86 Пустое тело функции.
```

<a id="sym-1068109"></a>

## FAnimTimelineTrack::~FAnimTimelineTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 89 · prototype

```
FAnimTimelineTrack::~FAnimTimelineTrack()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1068110"></a>

## FAnimTimelineTrack::GetChildren

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 92 · function

```
const TArray<TSharedRef<FAnimTimelineTrack>> & FAnimTimelineTrack::GetChildren()
```

Границы Ctags · строки 92–92

```
92 Возвращает Children
```

<a id="sym-1068111"></a>

## FAnimTimelineTrack::AddChild

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 95 · prototype

```
void FAnimTimelineTrack::AddChild(const TSharedRef<FAnimTimelineTrack> & InChild)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068103)

Комментарий исходника

```
Add a child track
```

<a id="sym-1068112"></a>

## FAnimTimelineTrack::ClearChildren

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 98 · function

```
void FAnimTimelineTrack::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает Children.Empty()
```

<a id="sym-1068113"></a>

## FAnimTimelineTrack::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 101 · prototype

```
FText FAnimTimelineTrack::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068087)

Комментарий исходника

```
Get the label to display
```

<a id="sym-1068114"></a>

## FAnimTimelineTrack::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 104 · prototype

```
FText FAnimTimelineTrack::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068088)

Комментарий исходника

```
Get the details text to display
```

<a id="sym-1068115"></a>

## FAnimTimelineTrack::GetModel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 107 · function

```
TSharedRef<FAnimModel> FAnimTimelineTrack::GetModel() const
```

AST · строки 107–107

```
107 Возвращает Model.Pin().ToSharedRef()
```

<a id="sym-1068116"></a>

## FAnimTimelineTrack::Traverse_ChildFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 116 · prototype

```
bool FAnimTimelineTrack::Traverse_ChildFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068089)

Комментарий исходника

```
Iterate this entire track tree, child first.

@param 	InPredicate			Predicate to call for each track, returning whether to continue iteration or not
@param 	bIncludeThisTrack	Whether to include this track in the iteration, or just children
@return  true where the client prematurely exited the iteration, false otherwise
```

<a id="sym-1068117"></a>

## FAnimTimelineTrack::Traverse_ParentFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 125 · prototype

```
bool FAnimTimelineTrack::Traverse_ParentFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068090)

Комментарий исходника

```
Iterate this entire track tree, parent first.

@param 	InPredicate			Predicate to call for each track, returning whether to continue iteration or not
@param 	bIncludeThisTrack	Whether to include this track in the iteration, or just children
@return  true where the client prematurely exited the iteration, false otherwise
```

<a id="sym-1068118"></a>

## FAnimTimelineTrack::TraverseVisible_ChildFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 134 · prototype

```
bool FAnimTimelineTrack::TraverseVisible_ChildFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068091)

Комментарий исходника

```
Iterate any visible portions of this track's sub-tree, child first.

@param 	InPredicate			Predicate to call for each track, returning whether to continue iteration or not
@param 	bIncludeThisTrack	Whether to include this track in the iteration, or just children
@return  true where the client prematurely exited the iteration, false otherwise
```

<a id="sym-1068119"></a>

## FAnimTimelineTrack::TraverseVisible_ParentFirst

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 143 · prototype

```
bool FAnimTimelineTrack::TraverseVisible_ParentFirst(const TFunctionRef<bool (FAnimTimelineTrack &)> & InPredicate,bool bIncludeThisTrack=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068092)

Комментарий исходника

```
Iterate any visible portions of this track's sub-tree, parent first.

@param 	InPredicate			Predicate to call for each track, returning whether to continue iteration or not
@param 	bIncludeThisTrack	Whether to include this track in the iteration, or just children
@return  true where the client prematurely exited the iteration, false otherwise
```

<a id="sym-1068120"></a>

## FAnimTimelineTrack::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 146 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068093)

Комментарий исходника

```
Generate a widget for the outliner for this track
```

<a id="sym-1068121"></a>

## FAnimTimelineTrack::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 149 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068095)

Комментарий исходника

```
Generate a widget for the outliner for this track
```

<a id="sym-1068122"></a>

## FAnimTimelineTrack::AddToContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 152 · prototype

```
void FAnimTimelineTrack::AddToContextMenu(FMenuBuilder & InMenuBuilder,TSet<FName> & InOutExistingMenuTypes) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068096)

Комментарий исходника

```
Add items to the context menu
```

<a id="sym-1068123"></a>

## FAnimTimelineTrack::GetHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 155 · function

```
float FAnimTimelineTrack::GetHeight() const
```

AST · строки 155–155

```
155 Возвращает Height
```

<a id="sym-1068124"></a>

## FAnimTimelineTrack::SetHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 158 · function

```
void FAnimTimelineTrack::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в Height значение InHeight
```

<a id="sym-1068125"></a>

## FAnimTimelineTrack::GetPadding

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 161 · function

```
const FAnimTrackPadding & FAnimTimelineTrack::GetPadding() const
```

Границы Ctags · строки 161–161

```
161 Возвращает Padding
```

<a id="sym-1068126"></a>

## FAnimTimelineTrack::IsHovered

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 164 · function

```
bool FAnimTimelineTrack::IsHovered() const
```

AST · строки 164–164

```
164 Возвращает bIsHovered
```

<a id="sym-1068127"></a>

## FAnimTimelineTrack::SetHovered

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 167 · function

```
void FAnimTimelineTrack::SetHovered(bool bInIsHovered)
```

Выполняет присваивание bIsHovered из bInIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в bIsHovered значение bInIsHovered
```

<a id="sym-1068128"></a>

## FAnimTimelineTrack::IsVisible

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 170 · function

```
bool FAnimTimelineTrack::IsVisible() const
```

AST · строки 170–170

```
170 Возвращает bIsVisible
```

<a id="sym-1068129"></a>

## FAnimTimelineTrack::SetVisible

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 173 · function

```
void FAnimTimelineTrack::SetVisible(bool bInIsVisible)
```

Выполняет присваивание bIsVisible из bInIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в bIsVisible значение bInIsVisible
```

<a id="sym-1068130"></a>

## FAnimTimelineTrack::IsExpanded

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 176 · function

```
bool FAnimTimelineTrack::IsExpanded() const
```

AST · строки 176–176

```
176 Возвращает bIsExpanded
```

<a id="sym-1068131"></a>

## FAnimTimelineTrack::SetExpanded

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 179 · function

```
void FAnimTimelineTrack::SetExpanded(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-1068132"></a>

## FAnimTimelineTrack::SupportsSelection

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 182 · function

```
bool FAnimTimelineTrack::SupportsSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-1068133"></a>

## FAnimTimelineTrack::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 185 · function

```
bool FAnimTimelineTrack::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-1068134"></a>

## FAnimTimelineTrack::SupportsCopy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 188 · function

```
bool FAnimTimelineTrack::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-1068135"></a>

## FAnimTimelineTrack::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 191 · function

```
void FAnimTimelineTrack::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1068136"></a>

## FAnimTimelineTrack::CanRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 194 · function

```
bool FAnimTimelineTrack::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1068137"></a>

## FAnimTimelineTrack::RequestRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 197 · function

```
void FAnimTimelineTrack::RequestRename()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1068138"></a>

## FAnimTimelineTrack::GenerateStandardOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 201 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack::GenerateStandardOutlinerWidget(const TSharedRef<SAnimOutlinerItem> & InRow,bool bWithLabelText,TSharedPtr<SBorder> & OutOuterBorder,TSharedPtr<SHorizontalBox> & OutInnerHorizontalBox)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068094)

Комментарий исходника

```
Generate an outliner widget
```

<a id="sym-1068139"></a>

## FAnimTimelineTrack::GetMinInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 204 · function

```
float FAnimTimelineTrack::GetMinInput() const
```

AST · строки 204–204

```
204 Возвращает 0.0f
```

<a id="sym-1068140"></a>

## FAnimTimelineTrack::GetMaxInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 205 · prototype

```
float FAnimTimelineTrack::GetMaxInput() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068097)

<a id="sym-1068141"></a>

## FAnimTimelineTrack::GetViewMinInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 206 · prototype

```
float FAnimTimelineTrack::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068098)

<a id="sym-1068142"></a>

## FAnimTimelineTrack::GetViewMaxInput

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 207 · prototype

```
float FAnimTimelineTrack::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068099)

<a id="sym-1068143"></a>

## FAnimTimelineTrack::GetScrubValue

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 208 · prototype

```
float FAnimTimelineTrack::GetScrubValue() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068100)

<a id="sym-1068144"></a>

## FAnimTimelineTrack::SelectObjects

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 209 · prototype

```
void FAnimTimelineTrack::SelectObjects(const TArray<UObject * > & SelectedItems)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068101)

<a id="sym-1068145"></a>

## FAnimTimelineTrack::OnSetInputViewRange

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack.h, строка 210 · prototype

```
void FAnimTimelineTrack::OnSetInputViewRange(float ViewMin,float ViewMax)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068102)

<a id="sym-1068146"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.cpp, строка 9 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Attribute)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068147"></a>

## FAnimTimelineTrack_Attribute::FAnimTimelineTrack_Attribute

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.cpp, строка 11 · function

```
FAnimTimelineTrack_Attribute::FAnimTimelineTrack_Attribute(const FAnimatedBoneAttribute & InAttribute,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 11–14

```
12 Инициализирует — : FAnimTimelineTrack(LOCTEXT("AttributeTrackLabel", "Attribute"), LOCTEXT("AttributeToolTip", "Attribute contained in this asset"), InModel), Attribute(InAttribute)
13 Пустое тело функции.
```

<a id="sym-1068148"></a>

## FAnimTimelineTrack_Attribute::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.cpp, строка 16 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Attribute::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 16–34

```
18 Объявляет — TSharedPtr<SBorder> OuterBorder;
19 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
20 Записывает в OutlinerWidget значение GenerateStandardOutlinerWidget(InRow, false, OuterBorder, InnerHorizontalBox)
22 Операция — InnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .AutoWidth() [ SNew(STextBlock) .Text(this, &FAnimTimelineTrack_Attribute::GetLabel) .HighlightText(InRow->GetHighlightText()) ]
33 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068149"></a>

## FAnimTimelineTrack_Attribute::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.cpp, строка 36 · function

```
FText FAnimTimelineTrack_Attribute::GetLabel() const
```

AST · строки 36–39

```
38 Возвращает FText::FromName(Attribute.Identifier.GetName())
```

<a id="sym-1068150"></a>

## FAnimTimelineTrack_Attribute::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.cpp, строка 41 · function

```
FText FAnimTimelineTrack_Attribute::GetToolTipText() const
```

AST · строки 41–44

```
43 Возвращает FText::Format(LOCTEXT("AttributeTooltipFormat", "Attribute: {0}\nType: {1}\nNumber of Keys: {2}"), FText::FromName(Attribute.Identifier.GetName()), FText::FromName(Attribute.Identifier.GetType()->GetFName()), FText::AsNumber(Attribute.Curve.GetNumKeys()))
```

<a id="sym-1068151"></a>

## FAnimTimelineTrack_Attribute::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.h, строка 12 · prototype

```
FAnimTimelineTrack_Attribute::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Attribute,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068152"></a>

## FAnimTimelineTrack_Attribute::FAnimTimelineTrack_Attribute

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.h, строка 15 · prototype

```
FAnimTimelineTrack_Attribute::FAnimTimelineTrack_Attribute(const FAnimatedBoneAttribute & InAttribute,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068147)

<a id="sym-1068153"></a>

## FAnimTimelineTrack_Attribute::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.h, строка 18 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Attribute::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068148)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068154"></a>

## FAnimTimelineTrack_Attribute::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.h, строка 19 · prototype

```
FText FAnimTimelineTrack_Attribute::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068149)

<a id="sym-1068155"></a>

## FAnimTimelineTrack_Attribute::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attribute.h, строка 20 · prototype

```
FText FAnimTimelineTrack_Attribute::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068150)

<a id="sym-1068156"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.cpp, строка 16 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Attributes)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068157"></a>

## FAnimTimelineTrack_Attributes::FAnimTimelineTrack_Attributes

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.cpp, строка 18 · function

```
FAnimTimelineTrack_Attributes::FAnimTimelineTrack_Attributes(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 18–21

```
19 Инициализирует — : FAnimTimelineTrack(LOCTEXT("AttributesRootTrackLabel", "Attributes"), LOCTEXT("AttributesRootToolTip", "Animated (per bone) Attribute data contained in this asset"), InModel)
20 Пустое тело функции.
```

<a id="sym-1068158"></a>

## FAnimTimelineTrack_Attributes::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.cpp, строка 23 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Attributes::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 23–44

```
25 Объявляет — TSharedPtr<SBorder> OuterBorder;
26 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
27 Записывает в OutlinerWidget значение GenerateStandardOutlinerWidget(InRow, false, OuterBorder, InnerHorizontalBox)
29 Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
31 Операция — InnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text(this, &FAnimTimelineTrack_Attributes::GetLabel) .HighlightText(InRow->GetHighlightText()) ]
43 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068159"></a>

## FAnimTimelineTrack_Attributes::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.h, строка 10 · prototype

```
FAnimTimelineTrack_Attributes::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Attributes,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068160"></a>

## FAnimTimelineTrack_Attributes::FAnimTimelineTrack_Attributes

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.h, строка 13 · prototype

```
FAnimTimelineTrack_Attributes::FAnimTimelineTrack_Attributes(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068157)

<a id="sym-1068161"></a>

## FAnimTimelineTrack_Attributes::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Attributes.h, строка 16 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Attributes::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068158)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068162"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.cpp, строка 19 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_CompositeRoot)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068163"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.cpp, строка 20 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_CompositePanel)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068164"></a>

## FAnimTimelineTrack_CompositeRoot::FAnimTimelineTrack_CompositeRoot

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.cpp, строка 22 · function

```
FAnimTimelineTrack_CompositeRoot::FAnimTimelineTrack_CompositeRoot(const TSharedPtr<FAnimModel> & InModel)
```

AST · строки 22–25

```
23 Инициализирует — : FAnimTimelineTrack(LOCTEXT("CompositeTitle", "Composite"), LOCTEXT("CompositeTooltip", "Composite animation track"), InModel, true)
24 Пустое тело функции.
```

<a id="sym-1068165"></a>

## FAnimTimelineTrack_CompositePanel::FAnimTimelineTrack_CompositePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.cpp, строка 27 · function

```
FAnimTimelineTrack_CompositePanel::FAnimTimelineTrack_CompositePanel(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 27–31

```
28 Инициализирует — : FAnimTimelineTrack(LOCTEXT("TrackTitle", "Composite"), LOCTEXT("TrackTooltip", "Composite sections"), InModel)
30 Вызывает SetHeight(48.0f)
```

<a id="sym-1068166"></a>

## FAnimTimelineTrack_CompositePanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.cpp, строка 33 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_CompositePanel::GenerateContainerWidgetForTimeline()
```

AST · строки 33–42

```
35 Возвращает SAssignNew(AnimCompositePanel, SAnimCompositePanel, GetModel()) .Composite(CastChecked<UAnimComposite>(GetModel()->GetAnimSequenceBase())) .InputMin(this, &FAnimTimelineTrack_CompositePanel::GetMinInput) .InputMax(this, &FAnimTimelineTrack_CompositePanel::GetMaxInput) .ViewInputMin(this, &FAnimTimelineTrack_CompositePanel::GetViewMinInput) .ViewInputMax(this, &FAnimTimelineTrack_CompositePanel::GetViewMaxInput) .OnSetInputViewRange(this, &FAnimTimelineTrack_CompositePanel::OnSetInputViewRange)
```

<a id="sym-1068167"></a>

## FAnimTimelineTrack_CompositeRoot::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 12 · prototype

```
FAnimTimelineTrack_CompositeRoot::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_CompositeRoot,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068168"></a>

## FAnimTimelineTrack_CompositeRoot::FAnimTimelineTrack_CompositeRoot

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 15 · prototype

```
FAnimTimelineTrack_CompositeRoot::FAnimTimelineTrack_CompositeRoot(const TSharedPtr<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068164)

<a id="sym-1068169"></a>

## FAnimTimelineTrack_CompositePanel::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 21 · prototype

```
FAnimTimelineTrack_CompositePanel::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_CompositePanel,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068170"></a>

## FAnimTimelineTrack_CompositePanel::FAnimTimelineTrack_CompositePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 24 · prototype

```
FAnimTimelineTrack_CompositePanel::FAnimTimelineTrack_CompositePanel(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068165)

<a id="sym-1068171"></a>

## FAnimTimelineTrack_CompositePanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 27 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_CompositePanel::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068166)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068172"></a>

## FAnimTimelineTrack_CompositePanel::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 28 · function

```
bool FAnimTimelineTrack_CompositePanel::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1068173"></a>

## FAnimTimelineTrack_CompositePanel::GetAnimCompositePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompositePanel.h, строка 30 · function

```
TSharedPtr<SAnimCompositePanel> FAnimTimelineTrack_CompositePanel::GetAnimCompositePanel()
```

AST · строки 30–30

```
30 Возвращает AnimCompositePanel
```

<a id="sym-1068174"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 7 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_CompoundCurve)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068175"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 8 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_FloatCurveWithDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068176"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::FAnimTimelineTrack_FloatCurveWithDisplayName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 10 · function

```
FAnimTimelineTrack_FloatCurveWithDisplayName::FAnimTimelineTrack_FloatCurveWithDisplayName(const FFloatCurve * InCurve,FText InDisplayName,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 10–14

```
11 Инициализирует — : FAnimTimelineTrack_FloatCurve(InCurve, InModel)
13 Записывает в DisplayName значение InDisplayName
```

<a id="sym-1068177"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 16 · function

```
FText FAnimTimelineTrack_FloatCurveWithDisplayName::GetLabel() const
```

Возвращает результат FAnimTimelineTrack::GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–21

```
20 Возвращает FAnimTimelineTrack::GetLabel()
```

<a id="sym-1068178"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::ShowCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 23 · function

```
bool FAnimTimelineTrack_FloatCurveWithDisplayName::ShowCurves() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–27

```
26 Возвращает true
```

<a id="sym-1068179"></a>

## FAnimTimelineTrack_CompoundCurve::ToRichCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 29 · function

```
TArray<const FRichCurve * > FAnimTimelineTrack_CompoundCurve::ToRichCurves(TArrayView<FFloatCurve const * const> InCurves)
```

AST · строки 29–34

```
31 Объявляет — TArray<const FRichCurve*> RichCurves;
32 Вызывает Algo::Transform(InCurves, RichCurves, [](const FFloatCurve* Curve) { return &Curve->FloatCurve; })
33 Возвращает RichCurves
```

<a id="sym-1068180"></a>

## FAnimTimelineTrack_CompoundCurve::ToRichCurves::__anon800a99e20102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 32 · function

```
FAnimTimelineTrack_CompoundCurve::ToRichCurves::__anon800a99e20102(const FFloatCurve* Curve)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает &Curve->FloatCurve
```

<a id="sym-1068181"></a>

## FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 36 · function

```
FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve(TArray<const FFloatCurve * > InCurves,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 36–42

```
37 Инициализирует — : FAnimTimelineTrack_Curve(ToRichCurves(InCurves), InCurveName, InFullCurveName, FLinearColor{}, InBackgroundColor, InModel) , Curves(MoveTemp(InCurves))
40 Записывает в OuterCurveIndex значение 0
41 Вызывает Algo::Transform(Curves, CurveNames, [](const FFloatCurve* Curve) { return Curve->GetName(); })
```

<a id="sym-1068182"></a>

## FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve::__anon800a99e20202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 41 · function

```
FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve::__anon800a99e20202(const FFloatCurve* Curve)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает Curve->GetName()
```

<a id="sym-1068183"></a>

## FAnimTimelineTrack_CompoundCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 45 · function

```
FLinearColor FAnimTimelineTrack_CompoundCurve::GetCurveColor(int32 InCurveIndex) const
```

AST · строки 45–48

```
47 Возвращает Curves[InCurveIndex]->Color
```

<a id="sym-1068184"></a>

## FAnimTimelineTrack_CompoundCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 50 · function

```
FText FAnimTimelineTrack_CompoundCurve::GetFullCurveName(int32 InCurveIndex) const
```

AST · строки 50–53

```
52 Возвращает FText::FromName(Curves[InCurveIndex]->GetName())
```

<a id="sym-1068185"></a>

## FAnimTimelineTrack_CompoundCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 55 · function

```
bool FAnimTimelineTrack_CompoundCurve::CanEditCurve(int32 InCurveIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-1068186"></a>

## FAnimTimelineTrack_CompoundCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 60 · function

```
void FAnimTimelineTrack_CompoundCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 60–65

```
62 Записывает в OutName значение Curves[InCurveIndex]->GetName()
63 Записывает в OutType значение ERawCurveTrackTypes::RCT_Float
64 Записывает в OutCurveIndex значение 0
```

<a id="sym-1068187"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::Name

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 78 · function

```
FStringView FAnimTimelineTrack_CompoundCurve::FCurveGroup::Name() const
```

AST · строки 78–81

```
80 Возвращает FStringView{FullName}.Right(NameLength)
```

<a id="sym-1068188"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::LookupName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 84 · function

```
FStringView FAnimTimelineTrack_CompoundCurve::FCurveGroup::LookupName() const
```

AST · строки 84–87

```
86 Возвращает FStringView{FullName}.Right(NameLength + 1)
```

<a id="sym-1068189"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::FCurveGroup

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 89 · prototype

```
FAnimTimelineTrack_CompoundCurve::FCurveGroup::FCurveGroup()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1068190"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::FCurveGroup

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 90 · function

```
FAnimTimelineTrack_CompoundCurve::FCurveGroup::FCurveGroup(FStringView InLookupName,FStringView ParentName)
```

AST · строки 90–95

```
91 Инициализирует — : FullName{ParentName, InLookupName.Len()}
93 Обновляет FullName операцией += с InLookupName
94 Записывает в NameLength значение InLookupName.Len() - !ParentName.IsEmpty()
```

<a id="sym-1068191"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::operator ==

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 97 · function

```
bool FAnimTimelineTrack_CompoundCurve::FCurveGroup::operator ==(FStringView InLookupName) const
```

AST · строки 97–100

```
99 Возвращает LookupName() == InLookupName
```

<a id="sym-1068192"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::IsRoot

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 102 · function

```
bool FAnimTimelineTrack_CompoundCurve::FCurveGroup::IsRoot() const
```

Возвращает результат FullName.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FullName.IsEmpty()
```

<a id="sym-1068193"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::FindOrEmplace

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 107 · function

```
FCurveGroup & FAnimTimelineTrack_CompoundCurve::FCurveGroup::FindOrEmplace(FStringView SubgroupLookupName)
```

Границы Ctags · строки 107–115

```
109 Объявляет — FCurveGroup* Subgroup = Subgroups.FindByKey(SubgroupLookupName);
110 Если (!Subgroup)
112   Записывает в Subgroup значение &Subgroups.Emplace_GetRef(SubgroupLookupName, FullName)
114 Возвращает *Subgroup
```

<a id="sym-1068194"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::Compress

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 118 · function

```
void FAnimTimelineTrack_CompoundCurve::FCurveGroup::Compress()
```

AST · строки 118–135

```
120 Объявляет — TArray<FCurveGroup> Temp;
121 Цикл с условием — while (Subgroups.Num() == 1 && Curve == nullptr)
123   Объявляет — FCurveGroup& Subgroup = Subgroups[0];
124   Записывает в NameLength значение NameLength + Subgroup.NameLength + 1
125   Записывает в FullName значение MoveTemp(Subgroup.FullName)
126   Записывает в Curve значение Subgroup.Curve
128   Записывает в Temp значение MoveTemp(Subgroup.Subgroups)
129   Записывает в Subgroups значение MoveTemp(Temp)
131 Перебор — for (FCurveGroup& Subgroup : Subgroups)
133   Вызывает Subgroup.Compress()
```

<a id="sym-1068195"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::MakeCurveGroup

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 137 · function

```
FCurveGroup FAnimTimelineTrack_CompoundCurve::FCurveGroup::MakeCurveGroup(TArrayView<const FFloatCurve> FloatCurves,FStringView Delimiters)
```

AST · строки 137–195

```
139 Объявляет — static constexpr int BitSetSize = 256;
140 Объявляет — TBitArray<TInlineAllocator<BitSetSize/FBitSet::BitsPerWord>> DelimiterSet;
141 Вызывает DelimiterSet.Init(false, 256)
142 Вызывает check(DelimiterSet.Num() >= BitSetSize)
143 Перебор — for (CharType Delimiter : Delimiters)
145   Если (static_cast<int32>(Delimiter) < BitSetSize)
147     Записывает в DelimiterSet[Delimiter] значение true
150 Объявляет — auto IsDelimiter = [&](CharType Char) -> bool { if (Char < BitSetSize) { return DelimiterSet[Char]; } else { // Should be optimized on Windows where TCHAR is one byte return UE::String::FindFirstChar(Delimiters, Char) != INDEX_NONE; } };
162 Объявляет — FCurveGroup RootGroup;
163 Перебор — for (const FFloatCurve& FloatCurve : FloatCurves)
165   Объявляет — FString CurveNameStr = FloatCurve.GetName().ToString();
166   Объявляет — FStringView CurveName = CurveNameStr;
170   Объявляет — int32 GroupBegin = 0;
171   Объявляет — FCurveGroup* CurrentGroup = &RootGroup;
172   Цикл — for (int32 I = 0; I < CurveName.Len(); I++)
174     Объявляет — const bool bIsLastGroup = I == CurveName.Len() - 1;
175     Если (bIsLastGroup || IsDelimiter(CurveName[I]))
177       Объявляет — const int32 GroupEnd = I + static_cast<int32>(bIsLastGroup);
178       Объявляет — const FStringView GroupName = CurveName.SubStr(GroupBegin, GroupEnd - GroupBegin);
182       Записывает в CurrentGroup значение &CurrentGroup->FindOrEmplace(GroupName)
184       Записывает в GroupBegin значение I
189   Вызывает ensure(CurrentGroup && !CurrentGroup->Curve)
190   Записывает в CurrentGroup->Curve значение &FloatCurve
193 Вызывает RootGroup.Compress()
194 Возвращает RootGroup
```

<a id="sym-1068196"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::MakeCurveGroup::__anon800a99e20302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 150 · function

```
bool FAnimTimelineTrack_CompoundCurve::FCurveGroup::MakeCurveGroup::__anon800a99e20302(CharType Char)
```

Лямбда AST · строки 150–160

```
150 Захват лямбды — [&]
151 Если (Char < BitSetSize)
153   Возвращает DelimiterSet[Char]
155 Иначе
158   Возвращает UE::String::FindFirstChar(Delimiters, Char) != INDEX_NONE
```

<a id="sym-1068197"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::GatherCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 200 · function

```
void FAnimTimelineTrack_CompoundCurve::FCurveGroup::GatherCurves(TArray<const FFloatCurve * > & InOutCurves)
```

AST · строки 200–213

```
202 Если (Curve)
204   Вызывает InOutCurves.Add(Curve)
206 Иначе
208   Перебор — for (FCurveGroup& Subgroup : Subgroups)
210     Вызывает Subgroup.GatherCurves(InOutCurves)
```

<a id="sym-1068198"></a>

## FAnimTimelineTrack_CompoundCurve::FCurveGroup::AddCurvesToTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 216 · function

```
void FAnimTimelineTrack_CompoundCurve::FCurveGroup::AddCurvesToTrack(const TSharedRef<FAnimModel> & InModel,FAnimTimelineTrack * ParentTrack)
```

AST · строки 216–250

```
218 Объявляет — TSharedPtr<FAnimTimelineTrack> CurveTrack;
221 Если (!IsRoot())
223   Если (Curve != nullptr)
227     Записывает в CurveTrack значение MakeShared<FAnimTimelineTrack_FloatCurveWithDisplayName>(Curve, FText::FromStringView(Name()), InModel)
229   Иначе
232     Объявляет — TArray<const FFloatCurve*> CurvesInGroup;
233     Вызывает GatherCurves(CurvesInGroup)
234     Вызывает ensure(!CurvesInGroup.IsEmpty())
235     Объявляет — FLinearColor CurveBackgroundColor = FLinearColor::Transparent;
236     Записывает в CurveTrack значение MakeShared<FAnimTimelineTrack_CompoundCurve>(MoveTemp(CurvesInGroup), FText::FromStringView(Name()), FText::FromString(FullName), CurveBackgroundColor, InModel)
237     Вызывает CurveTrack->SetExpanded(false)
240   Если (CurveTrack)
241     Вызывает ParentTrack->AddChild(CurveTrack.ToSharedRef())
242     Записывает в ParentTrack значение CurveTrack.Get()
246 Перебор — for (FCurveGroup& Subgroup : Subgroups)
248   Вызывает Subgroup.AddCurvesToTrack(InModel, ParentTrack)
```

<a id="sym-1068199"></a>

## FAnimTimelineTrack_CompoundCurve::AddGroupedCurveTracks

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.cpp, строка 253 · function

```
void FAnimTimelineTrack_CompoundCurve::AddGroupedCurveTracks(TArrayView<const FFloatCurve> FloatCurves,FAnimTimelineTrack & ParentTrack,const TSharedRef<FAnimModel> & InModel,FStringView Delimiters)
```

AST · строки 253–257

```
255 Объявляет — FCurveGroup CurveGroups = FCurveGroup::MakeCurveGroup(FloatCurves, Delimiters);
256 Вызывает CurveGroups.AddCurvesToTrack(InModel, &ParentTrack)
```

<a id="sym-1068200"></a>

## FAnimTimelineTrack_CompoundCurve::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 14 · prototype

```
FAnimTimelineTrack_CompoundCurve::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_CompoundCurve,FAnimTimelineTrack_Curve)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068201"></a>

## FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 17 · prototype

```
FAnimTimelineTrack_CompoundCurve::FAnimTimelineTrack_CompoundCurve(TArray<const FFloatCurve * > InCurves,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068181)

<a id="sym-1068202"></a>

## FAnimTimelineTrack_CompoundCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 20 · prototype

```
FLinearColor FAnimTimelineTrack_CompoundCurve::GetCurveColor(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068183)

Комментарий исходника

```
FAnimTimelineTrack_Curve interface
```

<a id="sym-1068203"></a>

## FAnimTimelineTrack_CompoundCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 21 · prototype

```
FText FAnimTimelineTrack_CompoundCurve::GetFullCurveName(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068184)

<a id="sym-1068204"></a>

## FAnimTimelineTrack_CompoundCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 22 · prototype

```
bool FAnimTimelineTrack_CompoundCurve::CanEditCurve(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068185)

<a id="sym-1068205"></a>

## FAnimTimelineTrack_CompoundCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 23 · prototype

```
void FAnimTimelineTrack_CompoundCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068186)

<a id="sym-1068206"></a>

## FAnimTimelineTrack_CompoundCurve::AddGroupedCurveTracks

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 31 · prototype

```
void FAnimTimelineTrack_CompoundCurve::AddGroupedCurveTracks(TArrayView<const FFloatCurve> FloatCurves,FAnimTimelineTrack & ParentTrack,const TSharedRef<FAnimModel> & InModel,FStringView Delimiters=DefaultDelimiters)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068199)

Комментарий исходника

```
! \brief Add grouped view curve tracks for a list of curves named like 'A.B.C'
! \param[in] FloatCurves The curves to display
! \param[inout] ParentTrack The parent track to add the curves, typically a FAnimTimelineTrack_Curve
! \param[in] InModel FAnimModel to display the track
```

<a id="sym-1068207"></a>

## FAnimTimelineTrack_CompoundCurve::GetCurveNames

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 33 · function

```
const TArray<FName> & FAnimTimelineTrack_CompoundCurve::GetCurveNames() const
```

Границы Ctags · строки 33–33

```
33 Возвращает CurveNames
```

<a id="sym-1068208"></a>

## FAnimTimelineTrack_CompoundCurve::ToRichCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 38 · prototype

```
TArray<const FRichCurve * > FAnimTimelineTrack_CompoundCurve::ToRichCurves(TArrayView<FFloatCurve const * const> InCurves)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068179)

<a id="sym-1068209"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 45 · prototype

```
FAnimTimelineTrack_FloatCurveWithDisplayName::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_FloatCurveWithDisplayName,FAnimTimelineTrack_FloatCurve)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068210"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::FAnimTimelineTrack_FloatCurveWithDisplayName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 48 · prototype

```
FAnimTimelineTrack_FloatCurveWithDisplayName::FAnimTimelineTrack_FloatCurveWithDisplayName(const FFloatCurve * InCurve,FText InDisplayName,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068176)

<a id="sym-1068211"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 49 · prototype

```
FText FAnimTimelineTrack_FloatCurveWithDisplayName::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068177)

<a id="sym-1068212"></a>

## FAnimTimelineTrack_FloatCurveWithDisplayName::ShowCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_CompoundCurve.h, строка 50 · prototype

```
bool FAnimTimelineTrack_FloatCurveWithDisplayName::ShowCurves() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068178)

<a id="sym-1068213"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 29 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Curve)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068214"></a>

## FAnimModelCurveEditorBounds::FAnimModelCurveEditorBounds

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 34 · function

```
FAnimModelCurveEditorBounds::FAnimModelCurveEditorBounds(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 34–36

```
35 Инициализирует — : Model(InModel)
36 Пустое тело функции.
```

<a id="sym-1068215"></a>

## FAnimModelCurveEditorBounds::GetInputBounds

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 38 · function

```
void FAnimModelCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 38–43

```
40 Объявляет — FAnimatedRange ViewRange = Model.Pin()->GetViewRange();
41 Записывает в OutMin значение ViewRange.GetLowerBoundValue()
42 Записывает в OutMax значение ViewRange.GetUpperBoundValue()
```

<a id="sym-1068216"></a>

## FAnimModelCurveEditorBounds::SetInputBounds

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 45 · function

```
void FAnimModelCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 45–48

```
47 Вызывает Model.Pin()->SetViewRange(TRange<double>(InMin, InMax))
```

<a id="sym-1068217"></a>

## SCurveBoundsOverlay::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 57 · function

```
SCurveBoundsOverlay::SLATE_BEGIN_ARGS(SCurveBoundsOverlay)
```

AST · строки 57–60

```
58 Инициализирует — : _BoundsLabelFormat(LOCTEXT("BoundsFormat2D", "{0}s, {1}"))
59 Пустое тело функции.
```

<a id="sym-1068218"></a>

## SCurveBoundsOverlay::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 62 · function

```
SCurveBoundsOverlay::SLATE_ATTRIBUTE(FText,BoundsLabelFormat)
```

Границы Ctags · строки 62–72

```
68 Записывает в BoundsLabelFormatAttribute значение InArgs._BoundsLabelFormat
69 Записывает в CurveEditor значение InCurveEditor
71 Вызывает BuildBoundsLabels()
```

<a id="sym-1068219"></a>

## SCurveBoundsOverlay::OnPaint

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 74 · function

```
int32 SCurveBoundsOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 74–112

```
77 Объявляет — constexpr float LabelOffsetPx = 2.0f;
78 Объявляет — const float Width = static_cast<float>(AllottedGeometry.GetLocalSize().X);
79 Объявляет — const float Height = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
80 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
81 Объявляет — const FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 8);
82 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
83 Объявляет — const ESlateDrawEffect DrawEffects = ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
85 Объявляет — auto DrawLabel = [&AllottedGeometry, &LayerId, &OutDrawElements, &FontInfo, DrawEffects](const FText& InText, const FPaintGeometry& InLabelGeometry) { const FLinearColor LabelColor = FLinearColor::White.CopyWithNewOpacity(0.65f); FSlateDrawElement::MakeText( OutDrawElements, LayerId, InLabelGeometry, InText, FontInfo, DrawEffects, LabelColor ); };
100 Вызывает DrawLabel(TopLeftLabel, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(FVector2D(LabelOffsetPx, LabelOffsetPx))))
102 Объявляет — FVector2D LabelSize = FontMeasureService->Measure(TopRightLabel, FontInfo);
103 Вызывает DrawLabel(TopRightLabel, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(FVector2D(Width - (LabelSize.X + LabelOffsetPx), LabelOffsetPx))))
105 Записывает в LabelSize значение FontMeasureService->Measure(BottomLeftLabel, FontInfo)
106 Вызывает DrawLabel(BottomLeftLabel, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(FVector2D(LabelOffsetPx, Height - (LabelSize.Y + LabelOffsetPx)))))
108 Записывает в LabelSize значение FontMeasureService->Measure(BottomRightLabel, FontInfo)
109 Вызывает DrawLabel(BottomRightLabel, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(FVector2D(Width - (LabelSize.X + LabelOffsetPx), Height - (LabelSize.Y + LabelOffsetPx)))))
111 Возвращает LayerId + 1
```

<a id="sym-1068220"></a>

## SCurveBoundsOverlay::OnPaint::__anon17b4df5d0102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 86 · function

```
SCurveBoundsOverlay::OnPaint::__anon17b4df5d0102(const FText& InText, const FPaintGeometry& InLabelGeometry)
```

Лямбда AST · строки 86–98

```
85 Захват лямбды — [&AllottedGeometry, &LayerId, &OutDrawElements, &FontInfo, DrawEffects]
87 Объявляет — const FLinearColor LabelColor = FLinearColor::White.CopyWithNewOpacity(0.65f);
89 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, InLabelGeometry, InText, FontInfo, DrawEffects, LabelColor )
```

<a id="sym-1068221"></a>

## SCurveBoundsOverlay::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 114 · function

```
FVector2D SCurveBoundsOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 8.0f, 8.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FVector2D(8.0f, 8.0f)
```

<a id="sym-1068222"></a>

## SCurveBoundsOverlay::BuildBoundsLabels

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 119 · function

```
void SCurveBoundsOverlay::BuildBoundsLabels()
```

AST · строки 119–140

```
121 Объявляет — double InputMin = TNumericLimits<double>::Max(), InputMax = TNumericLimits<double>::Lowest(), OutputMin = TNumericLimits<double>::Max(), OutputMax = TNumericLimits<double>::Lowest();
123 Перебор — for(const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& ModelPair : CurveEditor.Pin()->GetCurves())
125   Объявляет — double LocalMin, LocalMax;
126   Вызывает ModelPair.Value->GetTimeRange(LocalMin, LocalMax)
127   Записывает в InputMin значение FMath::Min(InputMin, LocalMin)
128   Записывает в InputMax значение FMath::Max(InputMax, LocalMax)
129   Вызывает ModelPair.Value->GetValueRange(LocalMin, LocalMax)
130   Записывает в OutputMin значение FMath::Min(OutputMin, LocalMin)
131   Записывает в OutputMax значение FMath::Max(OutputMax, LocalMax)
134 Объявляет — const FText BoundsLabelFormat = BoundsLabelFormatAttribute.Get();
136 Записывает в TopLeftLabel значение FText::Format(BoundsLabelFormat, FText::AsNumber(InputMin), FText::AsNumber(OutputMax))
137 Записывает в TopRightLabel значение FText::Format(BoundsLabelFormat, FText::AsNumber(InputMax), FText::AsNumber(OutputMax))
138 Записывает в BottomLeftLabel значение FText::Format(BoundsLabelFormat, FText::AsNumber(InputMin), FText::AsNumber(OutputMin))
139 Записывает в BottomRightLabel значение FText::Format(BoundsLabelFormat, FText::AsNumber(InputMax), FText::AsNumber(OutputMin))
```

<a id="sym-1068223"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 155 · function

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 155–162

```
156 Инициализирует — : FAnimTimelineTrack(InCurveName, InCurveName, InModel) , Color(InColor) , BackgroundColor(InBackgroundColor) , FullCurveName(InFullCurveName)
161 Вызывает SetHeight(32.0f)
```

<a id="sym-1068224"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 164 · function

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const FRichCurve * InCurve,const FName & InName,int32 InCurveIndex,ERawCurveTrackTypes InType,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 164–175

```
165 Инициализирует — : FAnimTimelineTrack(InCurveName, InCurveName, InModel) , Color(InColor) , BackgroundColor(InBackgroundColor) , FullCurveName(InFullCurveName) , OuterCurveName(InName) , OuterCurveIndex(InCurveIndex) , OuterType(InType)
173 Вызывает Curves.Add(InCurve)
174 Вызывает SetHeight(32.0f)
```

<a id="sym-1068225"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 177 · function

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const TArray<const FRichCurve * > & InCurves,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 177–185

```
178 Инициализирует — : FAnimTimelineTrack(InCurveName, InCurveName, InModel) , Curves(InCurves) , Color(InColor) , BackgroundColor(InBackgroundColor) , FullCurveName(InFullCurveName)
184 Вызывает SetHeight(32.0f)
```

<a id="sym-1068226"></a>

## FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 187 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline()
```

AST · строки 187–226

```
189 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
190 Вызывает CurveEditor->SetBounds(MakeUnique<FAnimModelCurveEditorBounds>(GetModel()))
191 Записывает в CurveEditor->InputZoomToFitPadding значение 0.0f
192 Записывает в CurveEditor->OutputZoomToFitPadding значение 0.01f
193 Объявляет — FCurveEditorInitParams CurveEditorInitParams;
194 Вызывает CurveEditor->InitCurveEditor(CurveEditorInitParams)
196 Цикл — for(int32 CurveIndex = 0; CurveIndex < Curves.Num(); ++CurveIndex)
198   Объявляет — const FRichCurve* Curve = Curves[CurveIndex];
200   Объявляет — FName Name;
201   Объявляет — ERawCurveTrackTypes Type;
202   Объявляет — int32 EditIndex;
203   Вызывает GetCurveEditInfo(CurveIndex, Name, Type, EditIndex)
205   Объявляет — TUniquePtr<FRichCurveEditorModelNamed> NewCurveModel = MakeUnique<FRichCurveEditorModelNamed>(Name, Type, EditIndex, GetModel()->GetAnimSequenceBase());
206   Вызывает NewCurveModel->SetColor(GetCurveColor(CurveIndex))
207   Вызывает NewCurveModel->SetIsKeyDrawEnabled(MakeAttributeLambda([](){ return GetDefault<UPersonaOptions>()->bTimelineDisplayCurveKeys; }))
208   Вызывает CurveEditor->AddCurve(MoveTemp(NewCurveModel))
211 Объявляет — TSharedRef<SWidget> TimelineWidget = MakeTimelineWidgetContainer();
213 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
214 Если (!(AnimMontage && AnimMontage->HasParentAsset()))
216   Вызывает TimelineWidget->SetOnMouseDoubleClick(FPointerEventHandler::CreateSP(this, &FAnimTimelineTrack_Curve::HandleDoubleClicked))
217   Вызывает TimelineWidget->SetOnMouseButtonUp(FPointerEventHandler::CreateSP(this, &FAnimTimelineTrack_Curve::HandleMouseButtonUp))
220 Если (GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance != nullptr)
222   Вызывает GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->AddKeyCompleteDelegate(FSimpleDelegate::CreateSP(this, &FAnimTimelineTrack_Curve::HandleCurveChanged))
225 Возвращает TimelineWidget
```

<a id="sym-1068227"></a>

## FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline::__anon17b4df5d0202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 207 · function

```
FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline::__anon17b4df5d0202()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает GetDefault<UPersonaOptions>()->bTimelineDisplayCurveKeys
```

<a id="sym-1068228"></a>

## FAnimTimelineTrack_Curve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 228 · function

```
FLinearColor FAnimTimelineTrack_Curve::GetCurveColor(int32 InCurveIndex) const
```

AST · строки 228–231

```
230 Возвращает Color
```

<a id="sym-1068229"></a>

## FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 233 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer()
```

AST · строки 233–248

```
235 Объявляет — TSharedRef<SWidget> CurveWidget = MakeCurveWidget();
238 Вызывает CurveEditor->ZoomToFit(EAxisList::Y)
240 Возвращает SAssignNew(TimelineWidgetContainer, SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("AnimTimeline.Outliner.DefaultBorder")) .BorderBackgroundColor_Lambda([this](){ return GetModel()->IsTrackSelected(AsShared()) ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor().CopyWithNewOpacity(0.75f) : BackgroundColor.Desaturate(0.75f); }) [ CurveWidget ]
```

<a id="sym-1068230"></a>

## FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer::__anon17b4df5d0302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 244 · function

```
FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer::__anon17b4df5d0302()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [this]
244 Возвращает GetModel()->IsTrackSelected(AsShared()) ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor().CopyWithNewOpacity(0.75f) : BackgroundColor.Desaturate(0.75f)
```

<a id="sym-1068231"></a>

## FAnimTimelineTrack_Curve::MakeCurveWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 250 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::MakeCurveWidget()
```

AST · строки 250–277

```
252 Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SCurveViewerPanel, CurveEditor.ToSharedRef()) .Visibility_Lambda([this]() { // Dont show curves in parent tracks when children are expanded return ShowCurves() ? EVisibility::Visible : EVisibility::Hidden; }) .CurveThickness_Lambda([this]() { return IsHovered() ? 2.0f : 1.0f; }) ] +SOverlay::Slot() [ SAssignNew(CurveOverlay, SCurveBoundsOverlay, CurveEditor.ToSharedRef()) .BoundsLabelFormat(LOCTEXT("BoundsFormat", "{1}")) // Only want to display the Y axis .Visibility_Lambda([this]() { // Dont show curves in parent tracks when children are expanded return ShowCurves() && IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) ]
```

<a id="sym-1068232"></a>

## FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0402

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 258 · function

```
FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0402()
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — [this]
260 Возвращает ShowCurves() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1068233"></a>

## FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0502

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 263 · function

```
FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0502()
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [this]
264 Возвращает IsHovered() ? 2.0f : 1.0f
```

<a id="sym-1068234"></a>

## FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0602

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 272 · function

```
FAnimTimelineTrack_Curve::MakeCurveWidget::__anon17b4df5d0602()
```

Лямбда AST · строки 272–275

```
271 Захват лямбды — [this]
274 Возвращает ShowCurves() && IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1068235"></a>

## FAnimTimelineTrack_Curve::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 279 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 279–293

```
281 Объявляет — TSharedPtr<SBorder> OuterBorder;
282 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
283 Объявляет — TSharedRef<SWidget> OutlinerWidget = GenerateStandardOutlinerWidget(InRow, true, OuterBorder, InnerHorizontalBox);
285 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
286 Если (!(AnimMontage && AnimMontage->HasParentAsset()))
288   Вызывает OuterBorder->SetOnMouseDoubleClick(FPointerEventHandler::CreateSP(this, &FAnimTimelineTrack_Curve::HandleDoubleClicked))
289   Вызывает AddCurveTrackButton(InnerHorizontalBox)
292 Возвращает OutlinerWidget
```

<a id="sym-1068236"></a>

## FAnimTimelineTrack_Curve::AddCurveTrackButton

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 295 · function

```
void FAnimTimelineTrack_Curve::AddCurveTrackButton(TSharedPtr<SHorizontalBox> InnerHorizontalBox)
```

AST · строки 295–305

```
297 Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("EditCurveButtonText", "Curve"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_Curve::BuildCurveTrackMenu), MakeAttributeSP(this, &FAnimTimelineTrack_Curve::IsHovered)) ]
```

<a id="sym-1068237"></a>

## FAnimTimelineTrack_Curve::ShowCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 307 · function

```
bool FAnimTimelineTrack_Curve::ShowCurves() const
```

AST · строки 307–311

```
310 Возвращает !IsExpanded() || Children.Num() == 0
```

<a id="sym-1068238"></a>

## FAnimTimelineTrack_Curve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 313 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::BuildCurveTrackMenu()
```

AST · строки 313–328

```
315 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
317 Вызывает MenuBuilder.BeginSection("Curve", LOCTEXT("CurveMenuSection", "Curve"))
319 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().EditCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().EditCurve->GetDescription(), FAnimSequenceTimelineCommands::Get().EditCurve->GetIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Curve::HendleEditCurve)))
325 Вызывает MenuBuilder.EndSection()
327 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068239"></a>

## FAnimTimelineTrack_Curve::AddToContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 330 · function

```
void FAnimTimelineTrack_Curve::AddToContextMenu(FMenuBuilder & InMenuBuilder,TSet<FName> & InOutExistingMenuTypes) const
```

AST · строки 330–356

```
332 Если (!InOutExistingMenuTypes.Contains(FAnimTimelineTrack_Curve::GetTypeName()))
334   Вызывает InMenuBuilder.BeginSection("EditCurve", LOCTEXT("CurveEditMenuSection", "Curve Edit"))
336   Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().PasteDataIntoCurve)
338   Вызывает InMenuBuilder.EndSection()
340   Вызывает InMenuBuilder.BeginSection("EditSelection", LOCTEXT("CurveSelectionEditMenuSection", "Selection Edit"))
342   Вызывает InMenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
343   Вызывает InMenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
344   Вызывает InMenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
345   Вызывает InMenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
347   Вызывает InMenuBuilder.AddSeparator()
349   Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().EditSelectedCurves)
350   Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().CopySelectedCurveNames)
352   Вызывает InMenuBuilder.EndSection()
354   Вызывает InOutExistingMenuTypes.Add(FAnimTimelineTrack_Curve::GetTypeName())
```

<a id="sym-1068240"></a>

## FAnimTimelineTrack_Curve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 358 · function

```
void FAnimTimelineTrack_Curve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

AST с фрагментами · строки 358–385

```
360 Вызывает check(InOutClipboard != nullptr)
362 Если (Curves.Num() == 1)
364   Объявляет — UFloatCurveCopyObject * CopyableCurve = UAnimCurveBaseCopyObject::Create<UFloatCurveCopyObject>();
365   Объявляет — const FRichCurve* InCurve = Curves[0];
368   Вызывает CopyableCurve->Curve.SetName(FName(FullCurveName.ToString()))
369   Записывает в CopyableCurve->Curve.FloatCurve значение *InCurve
370   Вызывает CopyableCurve->Curve.SetCurveTypeFlags(AACF_Editable)
373   Записывает в CopyableCurve->CurveName значение CopyableCurve->Curve.GetName()
374   Записывает в CopyableCurve->CurveType значение ERawCurveTrackTypes::RCT_Float
377   Записывает в CopyableCurve->OriginName значение GetModel()->GetAnimSequenceBase()->GetFName()
379   Вызывает InOutClipboard->Curves.Add(CopyableCurve)
381 Иначе
383   Вызывает UE_LOGF(LogAnimation, Warning, "Copying multiple curves from a FAnimTimelineTrack_Curve not supported. Curve: %ls", *FullCurveName.ToString())
```

<a id="sym-1068241"></a>

## FAnimTimelineTrack_Curve::HandleMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 387 · function

```
FReply FAnimTimelineTrack_Curve::HandleMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 387–402

```
389 Если (InPointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
391   Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
393   Вызывает GetModel()->BuildContextMenu(MenuBuilder)
395   Объявляет — FWidgetPath WidgetPath = InPointerEvent.GetEventPath() != nullptr ? *InPointerEvent.GetEventPath() : FWidgetPath();
396   Вызывает FSlateApplication::Get().PushMenu(TimelineWidgetContainer.ToSharedRef(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
398   Возвращает FReply::Handled()
401 Возвращает FReply::Unhandled()
```

<a id="sym-1068242"></a>

## FAnimTimelineTrack_Curve::HandleDoubleClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 404 · function

```
FReply FAnimTimelineTrack_Curve::HandleDoubleClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 404–414

```
406 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
408   Вызывает GetModel()->GetCommandList()->ExecuteAction(FAnimSequenceTimelineCommands::Get().EditSelectedCurves.ToSharedRef())
410   Возвращает FReply::Handled()
413 Возвращает FReply::Unhandled()
```

<a id="sym-1068243"></a>

## FAnimTimelineTrack_Curve::HandleCurveChanged

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 416 · function

```
void FAnimTimelineTrack_Curve::HandleCurveChanged()
```

Передаёт управление ZoomToFit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает ZoomToFit()
```

<a id="sym-1068244"></a>

## FAnimTimelineTrack_Curve::PostUndoRedo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 421 · function

```
void FAnimTimelineTrack_Curve::PostUndoRedo()
```

Передаёт управление ZoomToFit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает ZoomToFit()
```

<a id="sym-1068245"></a>

## FAnimTimelineTrack_Curve::HendleEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 426 · function

```
void FAnimTimelineTrack_Curve::HendleEditCurve()
```

AST · строки 426–439

```
428 Объявляет — TArray<IAnimationEditor::FCurveEditInfo> EditCurveInfo;
429 Цикл — for(int32 CurveIndex = 0; CurveIndex < Curves.Num(); ++CurveIndex)
431   Объявляет — FName Name;
432   Объявляет — ERawCurveTrackTypes Type;
433   Объявляет — int32 EditCurveIndex;
434   Вызывает GetCurveEditInfo(CurveIndex, Name, Type, EditCurveIndex)
436   Вызывает EditCurveInfo.Emplace(GetFullCurveName(CurveIndex), GetCurveColor(CurveIndex), Name, Type, EditCurveIndex, FSimpleDelegate::CreateSP(this, &FAnimTimelineTrack_Curve::HandleCurveChanged))
438 Вызывает StaticCastSharedRef<FAnimModel_AnimSequenceBase>(GetModel())->OnEditCurves.ExecuteIfBound(GetModel()->GetAnimSequenceBase(), EditCurveInfo, nullptr)
```

<a id="sym-1068246"></a>

## FAnimTimelineTrack_Curve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 441 · function

```
void FAnimTimelineTrack_Curve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 441–446

```
443 Записывает в OutName значение OuterCurveName
444 Записывает в OutType значение OuterType
445 Записывает в OutCurveIndex значение OuterCurveIndex
```

<a id="sym-1068247"></a>

## FAnimTimelineTrack_Curve::ZoomToFit

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.cpp, строка 448 · function

```
void FAnimTimelineTrack_Curve::ZoomToFit()
```

AST · строки 448–458

```
450 Если (CurveEditor.IsValid())
452   Вызывает CurveEditor->ZoomToFit(EAxisList::Y)
454 Если (CurveOverlay.IsValid())
456   Вызывает CurveOverlay->BuildBoundsLabels()
```

<a id="sym-1068248"></a>

## FAnimTimelineTrack_Curve::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 19 · prototype

```
FAnimTimelineTrack_Curve::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Curve,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068249"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 22 · prototype

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068223)

<a id="sym-1068250"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 23 · prototype

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const FRichCurve * InCurve,const FName & InName,int32 InCurveIndex,ERawCurveTrackTypes InType,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068224)

<a id="sym-1068251"></a>

## FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 24 · prototype

```
FAnimTimelineTrack_Curve::FAnimTimelineTrack_Curve(const TArray<const FRichCurve * > & InCurves,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const FLinearColor & InBackgroundColor,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068225)

<a id="sym-1068252"></a>

## FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 27 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068226)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068253"></a>

## FAnimTimelineTrack_Curve::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 28 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068235)

<a id="sym-1068254"></a>

## FAnimTimelineTrack_Curve::SupportsSelection

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 29 · function

```
bool FAnimTimelineTrack_Curve::SupportsSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1068255"></a>

## FAnimTimelineTrack_Curve::AddToContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 30 · prototype

```
void FAnimTimelineTrack_Curve::AddToContextMenu(FMenuBuilder & InMenuBuilder,TSet<FName> & InOutExistingMenuTypes) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068239)

<a id="sym-1068256"></a>

## FAnimTimelineTrack_Curve::SupportsCopy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 31 · function

```
bool FAnimTimelineTrack_Curve::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1068257"></a>

## FAnimTimelineTrack_Curve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 32 · prototype

```
void FAnimTimelineTrack_Curve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068240)

<a id="sym-1068258"></a>

## FAnimTimelineTrack_Curve::PostUndo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 35 · function

```
void FAnimTimelineTrack_Curve::PostUndo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает PostUndoRedo()
```

<a id="sym-1068259"></a>

## FAnimTimelineTrack_Curve::PostRedo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 36 · function

```
void FAnimTimelineTrack_Curve::PostRedo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает PostUndoRedo()
```

<a id="sym-1068260"></a>

## FAnimTimelineTrack_Curve::GetCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 39 · function

```
const TArray<const FRichCurve * > & FAnimTimelineTrack_Curve::GetCurves() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Curves
```

<a id="sym-1068261"></a>

## FAnimTimelineTrack_Curve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 42 · prototype

```
FLinearColor FAnimTimelineTrack_Curve::GetCurveColor(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068228)

Комментарий исходника

```
Get a color for the curve widget (and edited curves)
```

<a id="sym-1068262"></a>

## FAnimTimelineTrack_Curve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 45 · function

```
bool FAnimTimelineTrack_Curve::CanEditCurve(int32 InCurveIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1068263"></a>

## FAnimTimelineTrack_Curve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 48 · function

```
FText FAnimTimelineTrack_Curve::GetFullCurveName(int32 InCurveIndex) const
```

AST · строки 48–48

```
48 Возвращает FullCurveName
```

<a id="sym-1068264"></a>

## FAnimTimelineTrack_Curve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 51 · prototype

```
void FAnimTimelineTrack_Curve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068246)

Комментарий исходника

```
Get the information needed to reference this curve for editing
```

<a id="sym-1068265"></a>

## FAnimTimelineTrack_Curve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 55 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FAnimTimelineTrack_Curve::GetCurveEditInfo(int32 InCurveIndex,FSmartName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1068266"></a>

## FAnimTimelineTrack_Curve::HandleCurveChanged

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 59 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAnimTimelineTrack_Curve::HandleCurveChanged()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068243)

Комментарий исходника

```
Delegate handing curve changing externally
```

<a id="sym-1068267"></a>

## FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 63 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::MakeTimelineWidgetContainer()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068229)

Комментарий исходника

```
Make the container (border) widget for the curve timeline
```

<a id="sym-1068268"></a>

## FAnimTimelineTrack_Curve::MakeCurveWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 66 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::MakeCurveWidget()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068231)

Комментарий исходника

```
Make the curve widget itself
```

<a id="sym-1068269"></a>

## FAnimTimelineTrack_Curve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 69 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curve::BuildCurveTrackMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068238)

Комментарий исходника

```
Build the track menu for this curve
```

<a id="sym-1068270"></a>

## FAnimTimelineTrack_Curve::AddCurveTrackButton

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 72 · prototype

```
void FAnimTimelineTrack_Curve::AddCurveTrackButton(TSharedPtr<SHorizontalBox> InnerHorizontalBox)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068236)

Комментарий исходника

```
Helper function for building outliner widget
```

<a id="sym-1068271"></a>

## FAnimTimelineTrack_Curve::ShowCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 75 · prototype

```
bool FAnimTimelineTrack_Curve::ShowCurves() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068237)

Комментарий исходника

```
Should this track draw its curves, by default, hide curves in parent tracks when children are expanded.
```

<a id="sym-1068272"></a>

## FAnimTimelineTrack_Curve::HandleDoubleClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 78 · prototype

```
FReply FAnimTimelineTrack_Curve::HandleDoubleClicked(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068242)

Комментарий исходника

```
Edit this curve when double clicked
```

<a id="sym-1068273"></a>

## FAnimTimelineTrack_Curve::HandleMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 81 · prototype

```
FReply FAnimTimelineTrack_Curve::HandleMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068241)

Комментарий исходника

```
Push a popup menu when we right-click
```

<a id="sym-1068274"></a>

## FAnimTimelineTrack_Curve::HendleEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 84 · prototype

```
void FAnimTimelineTrack_Curve::HendleEditCurve()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068245)

Комментарий исходника

```
Edit this curve in the curve editor
```

<a id="sym-1068275"></a>

## FAnimTimelineTrack_Curve::PostUndoRedo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 87 · prototype

```
void FAnimTimelineTrack_Curve::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068244)

Комментарий исходника

```
Handle undo/redo
```

<a id="sym-1068276"></a>

## FAnimTimelineTrack_Curve::ZoomToFit

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curve.h, строка 90 · prototype

```
void FAnimTimelineTrack_Curve::ZoomToFit()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068247)

Комментарий исходника

```
Zoom the view to fit the bounds of the curve
```

<a id="sym-1068277"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 24 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Curves)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068278"></a>

## FAnimTimelineTrack_Curves::FAnimTimelineTrack_Curves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 26 · function

```
FAnimTimelineTrack_Curves::FAnimTimelineTrack_Curves(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 26–29

```
27 Инициализирует — : FAnimTimelineTrack(LOCTEXT("CurvesRootTrackLabel", "Curves"), LOCTEXT("CurvesRootTrackToolTip", "Curve data contained in this asset"), InModel)
28 Пустое тело функции.
```

<a id="sym-1068279"></a>

## FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 31 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 31–80

```
33 Объявляет — TSharedPtr<SBorder> OuterBorder;
34 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
35 Записывает в OutlinerWidget значение GenerateStandardOutlinerWidget(InRow, false, OuterBorder, InnerHorizontalBox)
37 Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
39 Операция — InnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text(this, &FAnimTimelineTrack_Curves::GetLabel) .HighlightText(InRow->GetHighlightText()) ]
51 Операция — InnerHorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.0f, 1.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("TinyText")) .Text_Lambda([this]() { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); return FText::Format(LOCTEXT("CurveCountFormat", "({0})"), FText::AsNumber(AnimSequenceBase->GetDataModel()->GetNumberOfFloatCurves())); }) ]
66 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
67 Если (!(AnimMontage && AnimMontage->HasParentAsset()))
69   Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("EditCurvesButtonText", "Curves"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_Curves::BuildCurvesSubMenu), MakeAttributeSP(this, &FAnimTimelineTrack_Curves::IsHovered)) ]
79 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068280"></a>

## FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner::__anon13141ed00102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 60 · function

```
FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner::__anon13141ed00102()
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [this]
61 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
62 Возвращает FText::Format(LOCTEXT("CurveCountFormat", "({0})"), FText::AsNumber(AnimSequenceBase->GetDataModel()->GetNumberOfFloatCurves()))
```

<a id="sym-1068281"></a>

## FAnimTimelineTrack_Curves::DeleteAllCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 82 · function

```
void FAnimTimelineTrack_Curves::DeleteAllCurves()
```

AST · строки 82–87

```
84 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
85 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
86 Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float)
```

<a id="sym-1068282"></a>

## FAnimTimelineTrack_Curves::BuildCurvesSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 89 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Curves::BuildCurvesSubMenu()
```

AST · строки 89–152

```
91 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
93 Вызывает MenuBuilder.BeginSection("Curves", LOCTEXT("CurvesMenuSection", "Curves"))
95 Вызывает MenuBuilder.AddSubMenu( FAnimSequenceTimelineCommands::Get().AddCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().AddCurve->GetDescription(), FNewMenuDelegate::CreateSP(this, &FAnimTimelineTrack_Curves::FillVariableCurveMenu) )
101 Вызывает MenuBuilder.AddSubMenu( FAnimSequenceTimelineCommands::Get().AddMetadata->GetLabel(), FAnimSequenceTimelineCommands::Get().AddMetadata->GetDescription(), FNewMenuDelegate::CreateSP(this, &FAnimTimelineTrack_Curves::FillMetadataEntryMenu) )
107 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
108 Если (AnimSequenceBase->GetDataModel()->GetNumberOfFloatCurves() > 0)
110   Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().RemoveAllCurves->GetLabel(), FAnimSequenceTimelineCommands::Get().RemoveAllCurves->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Curves::DeleteAllCurves)) )
119 Вызывает MenuBuilder.EndSection()
121 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("OptionsMenuSection", "Options"))
123 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().ShowCurveKeys->GetLabel(), FAnimSequenceTimelineCommands::Get().ShowCurveKeys->GetDescription(), FAnimSequenceTimelineCommands::Get().ShowCurveKeys->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Curves::HandleShowCurvePoints), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimTimelineTrack_Curves::IsShowCurvePointsEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
136 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().UseTreeView->GetLabel(), FAnimSequenceTimelineCommands::Get().UseTreeView->GetDescription(), FAnimSequenceTimelineCommands::Get().UseTreeView->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Curves::HandleUseTreeView), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimTimelineTrack_Curves::IsUseTreeViewEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
149 Вызывает MenuBuilder.EndSection()
151 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068283"></a>

## FAnimTimelineTrack_Curves::FillMetadataEntryMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 154 · function

```
void FAnimTimelineTrack_Curves::FillMetadataEntryMenu(FMenuBuilder & Builder)
```

AST · строки 154–181

```
158 Объявляет — const FText Description = LOCTEXT("NewMetadataCreateNew_ToolTip", "Create a new metadata entry");
159 Объявляет — const FText Label = LOCTEXT("NewMetadataCreateNew_Label","Create Metadata Entry");
160 Объявляет — FUIAction UIAction;
161 Вызывает UIAction.ExecuteAction.BindRaw(this, &FAnimTimelineTrack_Curves::CreateNewMetadataEntryClicked)
163 Вызывает Builder.AddMenuEntry(Label, Description, FSlateIcon(), UIAction)
166 Вызывает Builder.BeginSection(NAME_None, LOCTEXT("MetadataMenu_ListHeading", "Available Names"))
170 Объявляет — const TSharedRef<SWidget> CurvePickerWidget = SNew(SAnimCurvePicker, &GetModel()->GetEditableSkeleton()->GetSkeleton()) .OnCurvesPicked_Lambda([this](const TConstArrayView<FName> InCurves) { check(InCurves.Num() == 1); return OnMetadataCurveNamePicked(InCurves[0]); }) .IsCurveNameMarkedForExclusion(this, &FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion);
177 Вызывает Builder.AddWidget(CurvePickerWidget, FText::GetEmpty(), true)
180 Вызывает Builder.EndSection()
```

<a id="sym-1068284"></a>

## FAnimTimelineTrack_Curves::FillMetadataEntryMenu::__anon13141ed00202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 172 · function

```
FAnimTimelineTrack_Curves::FillMetadataEntryMenu::__anon13141ed00202(const TConstArrayView<FName> InCurves)
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [this]
173 Вызывает check(InCurves.Num() == 1)
174 Возвращает OnMetadataCurveNamePicked(InCurves[0])
```

<a id="sym-1068285"></a>

## FAnimTimelineTrack_Curves::FillVariableCurveMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 183 · function

```
void FAnimTimelineTrack_Curves::FillVariableCurveMenu(FMenuBuilder & Builder)
```

AST · строки 183–210

```
187 Объявляет — FText Description = LOCTEXT("NewVariableCurveCreateNew_ToolTip", "Create a new variable curve");
188 Объявляет — FText Label = LOCTEXT("NewVariableCurveCreateNew_Label", "Create Curve");
189 Объявляет — FUIAction UIAction;
190 Вызывает UIAction.ExecuteAction.BindRaw(this, &FAnimTimelineTrack_Curves::CreateNewCurveClicked)
191 Вызывает Builder.AddMenuEntry(Label, Description, FSlateIcon(), UIAction)
194 Вызывает Builder.BeginSection(NAME_None, LOCTEXT("VariableMenu_ListHeading", "Available Names"))
198 Объявляет — const TSharedRef<SWidget> CurvePickerWidget = SNew(SAnimCurvePicker, &GetModel()->GetEditableSkeleton()->GetSkeleton()) .OnCurvesPicked_Lambda([this](const TConstArrayView<FName> InCurves) { check(InCurves.Num() == 1); OnVariableCurveNamePicked(InCurves[0]); }) .IsCurveNameMarkedForExclusion(this, &FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion);
206 Вызывает Builder.AddWidget(CurvePickerWidget, FText::GetEmpty(), true)
209 Вызывает Builder.EndSection()
```

<a id="sym-1068286"></a>

## FAnimTimelineTrack_Curves::FillVariableCurveMenu::__anon13141ed00302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 200 · function

```
FAnimTimelineTrack_Curves::FillVariableCurveMenu::__anon13141ed00302(const TConstArrayView<FName> InCurves)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [this]
201 Вызывает check(InCurves.Num() == 1)
202 Вызывает OnVariableCurveNamePicked(InCurves[0])
```

<a id="sym-1068287"></a>

## FAnimTimelineTrack_Curves::AddMetadataEntry

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 212 · function

```
void FAnimTimelineTrack_Curves::AddMetadataEntry(const FName & InCurveName)
```

AST · строки 212–222

```
214 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
216 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
217 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("AddCurveMetadata", "Add Curve Metadata"));
219 Объявляет — const FAnimationCurveIdentifier MetadataCurveId(InCurveName, ERawCurveTrackTypes::RCT_Float);
220 Вызывает Controller.AddCurve(MetadataCurveId, AACF_Metadata)
221 Вызывает Controller.SetCurveKeys(MetadataCurveId, { FRichCurveKey(0.f, 1.f) })
```

<a id="sym-1068288"></a>

## FAnimTimelineTrack_Curves::CreateNewMetadataEntryClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 224 · function

```
void FAnimTimelineTrack_Curves::CreateNewMetadataEntryClicked()
```

AST · строки 224–239

```
226 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewMetadataCurveEntryLabal", "Metadata Name")) .OnTextCommitted(this, &FAnimTimelineTrack_Curves::CreateNewMetadataEntry);
231 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
232 Вызывает SlateApp.PushMenu( OutlinerWidget.ToSharedRef(), FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-1068289"></a>

## FAnimTimelineTrack_Curves::CreateNewMetadataEntry

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 241 · function

```
void FAnimTimelineTrack_Curves::CreateNewMetadataEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

AST · строки 241–254

```
243 Вызывает FSlateApplication::Get().DismissAllMenus()
244 Если (CommitType == ETextCommit::OnEnter)
247   Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
248   Объявляет — USkeleton* Skeleton = AnimSequenceBase->GetSkeleton();
249   Если (Skeleton && !CommittedText.IsEmpty())
251     Вызывает AddMetadataEntry(FName(*CommittedText.ToString()))
```

<a id="sym-1068290"></a>

## FAnimTimelineTrack_Curves::CreateNewCurveClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 256 · function

```
void FAnimTimelineTrack_Curves::CreateNewCurveClicked()
```

AST · строки 256–271

```
258 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewCurveEntryLabal", "Curve Name")) .OnTextCommitted(this, &FAnimTimelineTrack_Curves::CreateTrack);
263 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
264 Вызывает SlateApp.PushMenu( OutlinerWidget.ToSharedRef(), FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-1068291"></a>

## FAnimTimelineTrack_Curves::CreateTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 273 · function

```
void FAnimTimelineTrack_Curves::CreateTrack(const FText & ComittedText,ETextCommit::Type CommitInfo)
```

AST · строки 273–288

```
275 Если ( CommitInfo == ETextCommit::OnEnter )
277   Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
278   Объявляет — USkeleton* Skeleton = AnimSequenceBase->GetSkeleton();
279   Если (Skeleton && !ComittedText.IsEmpty())
281     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimCurve_AddTrack", "Add New Curve"));
283     Вызывает AddVariableCurve(FName(*ComittedText.ToString()))
286   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1068292"></a>

## FAnimTimelineTrack_Curves::AddVariableCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 290 · function

```
void FAnimTimelineTrack_Curves::AddVariableCurve(const FName & InCurveName)
```

AST · строки 290–300

```
292 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddCurve", "Add Curve"));
294 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
295 Вызывает AnimSequenceBase->Modify()
297 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
298 Объявляет — const FAnimationCurveIdentifier FloatCurveId(InCurveName, ERawCurveTrackTypes::RCT_Float);
299 Вызывает Controller.AddCurve(FloatCurveId)
```

<a id="sym-1068293"></a>

## FAnimTimelineTrack_Curves::HandleShowCurvePoints

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 302 · function

```
void FAnimTimelineTrack_Curves::HandleShowCurvePoints()
```

AST · строки 302–305

```
304 Записывает в GetMutableDefault<UPersonaOptions>()->bTimelineDisplayCurveKeys значение !GetDefault<UPersonaOptions>()->bTimelineDisplayCurveKeys
```

<a id="sym-1068294"></a>

## FAnimTimelineTrack_Curves::IsShowCurvePointsEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 307 · function

```
bool FAnimTimelineTrack_Curves::IsShowCurvePointsEnabled() const
```

AST · строки 307–310

```
309 Возвращает GetDefault<UPersonaOptions>()->bTimelineDisplayCurveKeys
```

<a id="sym-1068295"></a>

## FAnimTimelineTrack_Curves::HandleUseTreeView

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 312 · function

```
void FAnimTimelineTrack_Curves::HandleUseTreeView()
```

AST · строки 312–316

```
314 Записывает в GetMutableDefault<UPersonaOptions>()->bUseTreeViewForAnimationCurves значение !GetDefault<UPersonaOptions>()->bUseTreeViewForAnimationCurves
315 Вызывает GetModel()->RefreshTracks()
```

<a id="sym-1068296"></a>

## FAnimTimelineTrack_Curves::IsUseTreeViewEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 318 · function

```
bool FAnimTimelineTrack_Curves::IsUseTreeViewEnabled() const
```

AST · строки 318–321

```
320 Возвращает GetDefault<UPersonaOptions>()->bUseTreeViewForAnimationCurves
```

<a id="sym-1068297"></a>

## FAnimTimelineTrack_Curves::OnMetadataCurveNamePicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 323 · function

```
void FAnimTimelineTrack_Curves::OnMetadataCurveNamePicked(const FName & InCurveName)
```

AST · строки 323–331

```
325 Вызывает FSlateApplication::Get().DismissAllMenus()
327 Если (InCurveName != NAME_None)
329   Вызывает AddMetadataEntry(InCurveName)
```

<a id="sym-1068298"></a>

## FAnimTimelineTrack_Curves::OnVariableCurveNamePicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 333 · function

```
void FAnimTimelineTrack_Curves::OnVariableCurveNamePicked(const FName & InCurveName)
```

AST · строки 333–341

```
335 Вызывает FSlateApplication::Get().DismissAllMenus()
337 Если (InCurveName != NAME_None)
339   Вызывает AddVariableCurve(InCurveName)
```

<a id="sym-1068299"></a>

## FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.cpp, строка 343 · function

```
bool FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion(const FName & InCurveName)
```

AST · строки 343–346

```
345 Возвращает GetModel()->GetAnimSequenceBase()->GetDataModel()->FindFloatCurve(FAnimationCurveIdentifier(InCurveName, ERawCurveTrackTypes::RCT_Float)) != nullptr
```

<a id="sym-1068300"></a>

## FAnimTimelineTrack_Curves::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 12 · prototype

```
FAnimTimelineTrack_Curves::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Curves,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068301"></a>

## FAnimTimelineTrack_Curves::FAnimTimelineTrack_Curves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 15 · prototype

```
FAnimTimelineTrack_Curves::FAnimTimelineTrack_Curves(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068278)

<a id="sym-1068302"></a>

## FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 18 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curves::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068279)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068303"></a>

## FAnimTimelineTrack_Curves::BuildCurvesSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Curves::BuildCurvesSubMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068282)

<a id="sym-1068304"></a>

## FAnimTimelineTrack_Curves::FillMetadataEntryMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 22 · prototype

```
void FAnimTimelineTrack_Curves::FillMetadataEntryMenu(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068283)

<a id="sym-1068305"></a>

## FAnimTimelineTrack_Curves::FillVariableCurveMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 23 · prototype

```
void FAnimTimelineTrack_Curves::FillVariableCurveMenu(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068285)

<a id="sym-1068306"></a>

## FAnimTimelineTrack_Curves::AddMetadataEntry

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 24 · prototype

```
void FAnimTimelineTrack_Curves::AddMetadataEntry(const FName & InCurveName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068287)

<a id="sym-1068307"></a>

## FAnimTimelineTrack_Curves::CreateNewMetadataEntryClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 25 · prototype

```
void FAnimTimelineTrack_Curves::CreateNewMetadataEntryClicked()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068288)

<a id="sym-1068308"></a>

## FAnimTimelineTrack_Curves::CreateNewMetadataEntry

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 26 · prototype

```
void FAnimTimelineTrack_Curves::CreateNewMetadataEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068289)

<a id="sym-1068309"></a>

## FAnimTimelineTrack_Curves::CreateNewCurveClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 27 · prototype

```
void FAnimTimelineTrack_Curves::CreateNewCurveClicked()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068290)

<a id="sym-1068310"></a>

## FAnimTimelineTrack_Curves::CreateTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 28 · prototype

```
void FAnimTimelineTrack_Curves::CreateTrack(const FText & ComittedText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068291)

<a id="sym-1068311"></a>

## FAnimTimelineTrack_Curves::AddVariableCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 29 · prototype

```
void FAnimTimelineTrack_Curves::AddVariableCurve(const FName & InCurveName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068292)

<a id="sym-1068312"></a>

## FAnimTimelineTrack_Curves::DeleteAllCurves

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 30 · prototype

```
void FAnimTimelineTrack_Curves::DeleteAllCurves()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068281)

<a id="sym-1068313"></a>

## FAnimTimelineTrack_Curves::HandleShowCurvePoints

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 33 · prototype

```
void FAnimTimelineTrack_Curves::HandleShowCurvePoints()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068293)

Комментарий исходника

```
Handlers for showing curve points
```

<a id="sym-1068314"></a>

## FAnimTimelineTrack_Curves::IsShowCurvePointsEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 34 · prototype

```
bool FAnimTimelineTrack_Curves::IsShowCurvePointsEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068294)

<a id="sym-1068315"></a>

## FAnimTimelineTrack_Curves::HandleUseTreeView

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 37 · prototype

```
void FAnimTimelineTrack_Curves::HandleUseTreeView()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068295)

Комментарий исходника

```
Handlers for switching to and from tree view
```

<a id="sym-1068316"></a>

## FAnimTimelineTrack_Curves::IsUseTreeViewEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 38 · prototype

```
bool FAnimTimelineTrack_Curves::IsUseTreeViewEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068296)

<a id="sym-1068317"></a>

## FAnimTimelineTrack_Curves::OnMetadataCurveNamePicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 41 · prototype

```
void FAnimTimelineTrack_Curves::OnMetadataCurveNamePicked(const FName & InCurveName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068297)

Комментарий исходника

```
Curve Picker Callbacks
```

<a id="sym-1068318"></a>

## FAnimTimelineTrack_Curves::OnVariableCurveNamePicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 42 · prototype

```
void FAnimTimelineTrack_Curves::OnVariableCurveNamePicked(const FName & InCurveName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068298)

<a id="sym-1068319"></a>

## FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Curves.h, строка 43 · prototype

```
bool FAnimTimelineTrack_Curves::IsCurveMarkedForExclusion(const FName & InCurveName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068299)

<a id="sym-1068320"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 29 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_FloatCurve)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068321"></a>

## FAnimTimelineTrack_FloatCurve::FAnimTimelineTrack_FloatCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 31 · function

```
FAnimTimelineTrack_FloatCurve::FAnimTimelineTrack_FloatCurve(const FFloatCurve * InCurve,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 31–41

```
32 Инициализирует — : FAnimTimelineTrack_Curve(&InCurve->FloatCurve, InCurve->GetName(), 0, ERawCurveTrackTypes::RCT_Float, FText::FromName(InCurve->GetName()), FText::FromName(InCurve->GetName()), InCurve->GetColor(), InCurve->GetColor(), InModel) , FloatCurve(InCurve) , CurveName(InCurve->GetName()) , CurveId(FAnimationCurveIdentifier(InCurve->GetName(), ERawCurveTrackTypes::RCT_Float)) , Color(InCurve->Color) , Comment(InCurve->Comment) , bIsMetadata(InCurve->GetCurveTypeFlag(AACF_Metadata))
40 Вызывает SetHeight(32.0f)
```

<a id="sym-1068322"></a>

## FAnimTimelineTrack_FloatCurve::MakeTimelineWidgetContainer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 43 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::MakeTimelineWidgetContainer()
```

AST · строки 43–87

```
45 Объявляет — TSharedRef<SWidget> CurveWidget = MakeCurveWidget();
48 Вызывает CurveEditor->ZoomToFit(EAxisList::Y)
50 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(Height) [ SAssignNew(TimelineWidgetContainer, SBorder) .Padding(0.0f) .BorderImage(bIsMetadata ? FAppStyle::GetBrush("Sequencer.Section.CollapsedSelectedSectionOverlay") : FAppStyle::GetBrush("AnimTimeline.Outliner.DefaultBorder")) .BorderBackgroundColor(this, &FAnimTimelineTrack_FloatCurve::GetTrackColor, false) [ CurveWidget ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(this, &FAnimTimelineTrack_FloatCurve::GetCommentSize) [ SNew(SBorder) .Padding(5.0f, 0.0f) .Visibility(this, &FAnimTimelineTrack_FloatCurve::GetCommentVisibility) .ToolTipText(this, &FAnimTimelineTrack_FloatCurve::GetToolTipText) .BorderImage(FAppStyle::GetBrush("AnimTimeline.Outliner.DefaultBorder")) .BorderBackgroundColor(this, &FAnimTimelineTrack_FloatCurve::GetTrackColor, true) [ SAssignNew(EditableTextComment, SInlineEditableTextBlock) .Text(this, &FAnimTimelineTrack_FloatCurve::GetCommentText) .IsSelected(this, &FAnimTimelineTrack_FloatCurve::IsSelected) .OnTextCommitted(this, &FAnimTimelineTrack_FloatCurve::OnCommitCurveComment) ] ] ]
```

<a id="sym-1068323"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 89 · function

```
float FAnimTimelineTrack_FloatCurve::GetCommentHeight() const
```

AST · строки 89–99

```
91 Если (Comment.IsEmpty())
93   Возвращает 0.0f
96 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
97 Объявляет — UE::Slate::FDeprecateVector2DResult Result = FontMeasureService->Measure(Comment, FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ).Font);
98 Возвращает Result.Y + 6.0f
```

<a id="sym-1068324"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentSize

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 101 · function

```
FOptionalSize FAnimTimelineTrack_FloatCurve::GetCommentSize() const
```

Возвращает результат GetCommentHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает GetCommentHeight()
```

<a id="sym-1068325"></a>

## FAnimTimelineTrack_FloatCurve::GetHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 106 · function

```
float FAnimTimelineTrack_FloatCurve::GetHeight() const
```

AST · строки 106–109

```
108 Возвращает Height + GetCommentHeight()
```

<a id="sym-1068326"></a>

## FAnimTimelineTrack_FloatCurve::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 111 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 111–141

```
113 Объявляет — TSharedPtr<SBorder> OuterBorder;
114 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
115 Объявляет — TSharedRef<SWidget> OutlinerWidget = GenerateStandardOutlinerWidget(InRow, false, OuterBorder, InnerHorizontalBox);
117 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
118 Объявляет — bool bChildAnimMontage = AnimMontage && AnimMontage->HasParentAsset();
120 Операция — InnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .FillWidth(1.0f) [ SAssignNew(EditableTextLabel, SInlineEditableTextBlock) .IsReadOnly(bChildAnimMontage) .Text(this, &FAnimTimelineTrack_FloatCurve::GetLabel) .IsSelected(this, &FAnimTimelineTrack_FloatCurve::IsSelected) .OnTextCommitted(this, &FAnimTimelineTrack_FloatCurve::OnCommitCurveName) .HighlightText(InRow->GetHighlightText()) ]
134 Если (!bChildAnimMontage)
136   Вызывает OuterBorder->SetOnMouseDoubleClick(FPointerEventHandler::CreateSP(this, &FAnimTimelineTrack_FloatCurve::HandleDoubleClicked))
137   Вызывает AddCurveTrackButton(InnerHorizontalBox)
140 Возвращает OutlinerWidget
```

<a id="sym-1068327"></a>

## FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 143 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu()
```

AST · строки 143–204

```
145 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
147 Записывает в bIsMetadata значение FloatCurve->GetCurveTypeFlag(AACF_Metadata)
149 Вызывает MenuBuilder.BeginSection("Curve", bIsMetadata ? LOCTEXT("CurveMetadataMenuSection", "Curve Metadata") : LOCTEXT("CurveMenuSection", "Curve"))
151 Если (bIsMetadata)
153   Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().ConvertMetaDataToCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().ConvertMetaDataToCurve->GetDescription(), FAnimSequenceTimelineCommands::Get().ConvertMetaDataToCurve->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_FloatCurve::ConvertMetaDataToCurve) ) )
162 Иначе
164   Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().EditCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().EditCurve->GetDescription(), FAnimSequenceTimelineCommands::Get().EditCurve->GetIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_FloatCurve::HendleEditCurve)))
170   Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().ConvertCurveToMetaData->GetLabel(), FAnimSequenceTimelineCommands::Get().ConvertCurveToMetaData->GetDescription(), FAnimSequenceTimelineCommands::Get().ConvertCurveToMetaData->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_FloatCurve::ConvertCurveToMetaData) ) )
180 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().RemoveCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().RemoveCurve->GetDescription(), FAnimSequenceTimelineCommands::Get().RemoveCurve->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_FloatCurve::RemoveCurve) ) )
189 Вызывает MenuBuilder.AddMenuEntry( MakeAttributeLambda([this]() { return FloatCurve->Comment.IsEmpty() ? FAnimSequenceTimelineCommands::Get().AddComment->GetLabel() : LOCTEXT("EditComment", "Edit Comment"); }), FAnimSequenceTimelineCommands::Get().AddComment->GetDescription(), FAnimSequenceTimelineCommands::Get().AddComment->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_FloatCurve::HandleAddComment) ) )
201 Вызывает MenuBuilder.EndSection()
203 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068328"></a>

## FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu::__anon8a2325d30102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 191 · function

```
FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu::__anon8a2325d30102()
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [this]
192 Возвращает FloatCurve->Comment.IsEmpty() ? FAnimSequenceTimelineCommands::Get().AddComment->GetLabel() : LOCTEXT("EditComment", "Edit Comment")
```

<a id="sym-1068329"></a>

## FAnimTimelineTrack_FloatCurve::ConvertCurveToMetaData

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 206 · function

```
void FAnimTimelineTrack_FloatCurve::ConvertCurveToMetaData()
```

AST · строки 206–218

```
208 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
210 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
211 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("ConvertCurveToMetaData_Bracket", "Converting curve to metadata"));
212 Вызывает Controller.SetCurveFlag(CurveId, AACF_Metadata, true)
213 Вызывает Controller.SetCurveKeys(CurveId, { FRichCurveKey(0.f, 1.f) })
215 Записывает в bIsMetadata значение true
217 Вызывает ZoomToFit()
```

<a id="sym-1068330"></a>

## FAnimTimelineTrack_FloatCurve::ConvertMetaDataToCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 220 · function

```
void FAnimTimelineTrack_FloatCurve::ConvertMetaDataToCurve()
```

AST · строки 220–228

```
222 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
224 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
225 Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("CurvePanel_ConvertMetaDataToCurve", "Convert metadata to curve"));
226 Вызывает Controller.SetCurveFlag(CurveId, AACF_Metadata, false)
227 Записывает в bIsMetadata значение false
```

<a id="sym-1068331"></a>

## FAnimTimelineTrack_FloatCurve::RemoveCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 230 · function

```
void FAnimTimelineTrack_FloatCurve::RemoveCurve()
```

AST · строки 230–246

```
232 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
234 Если (AnimSequenceBase->GetDataModel()->FindFloatCurve(FAnimationCurveIdentifier(FloatCurve->GetName(), ERawCurveTrackTypes::RCT_Float)))
237   Объявляет — IAnimationEditor::FCurveEditInfo EditInfo(CurveName, ERawCurveTrackTypes::RCT_Float, 0);
239   Вызывает AnimSequenceBase->Modify(true)
241   Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
242   Вызывает Controller.RemoveCurve(CurveId)
244   Вызывает AnimSequenceBase->PostEditChange()
```

<a id="sym-1068332"></a>

## FAnimTimelineTrack_FloatCurve::OnCommitCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 248 · function

```
void FAnimTimelineTrack_FloatCurve::OnCommitCurveName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 248–287

```
250 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
253 Объявляет — FText CurrentCurveName = GetLabel();
254 Если (!CurrentCurveName.EqualToCaseIgnored(InText))
257   Объявляет — const FName RequestedName = FName(*InText.ToString());
259   Объявляет — const TArray<FFloatCurve>& FloatCurves = AnimSequenceBase->GetDataModel()->GetFloatCurves();
260   Если (FloatCurves.ContainsByPredicate([RequestedName](const FFloatCurve& Curve) { return Curve.GetName() == RequestedName; }))
265     Объявляет — FFormatNamedArguments Args;
266     Вызывает Args.Add(TEXT("InvalidName"), FText::FromName(RequestedName))
267     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("AnimCurveRenamedInUse", "The name \"{InvalidName}\" is already used."), Args));
269     Записывает в Info.bUseLargeFont значение false
270     Записывает в Info.ExpireDuration значение 5.0f
272     Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
273     Если (Notification.IsValid())
275       Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
277     Завершает вызов без значения
281   Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
282   Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("CurveEditor_RenameCurve", "Renaming Curve"));
284   Объявляет — FAnimationCurveIdentifier NewCurveId(RequestedName, ERawCurveTrackTypes::RCT_Float);
285   Вызывает Controller.RenameCurve(CurveId, NewCurveId)
```

<a id="sym-1068333"></a>

## FAnimTimelineTrack_FloatCurve::OnCommitCurveName::__anon8a2325d30202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 261 · function

```
FAnimTimelineTrack_FloatCurve::OnCommitCurveName::__anon8a2325d30202(const FFloatCurve& Curve)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [RequestedName]
262 Возвращает Curve.GetName() == RequestedName
```

<a id="sym-1068334"></a>

## FAnimTimelineTrack_FloatCurve::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 289 · function

```
FText FAnimTimelineTrack_FloatCurve::GetLabel() const
```

AST · строки 289–292

```
291 Возвращает FText::FromName(FloatCurve->GetName())
```

<a id="sym-1068335"></a>

## FAnimTimelineTrack_FloatCurve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 294 · function

```
void FAnimTimelineTrack_FloatCurve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

AST с фрагментами · строки 294–316

```
296 Вызывает check(InOutClipboard != nullptr)
298 Объявляет — UFloatCurveCopyObject * CopyableCurve = UAnimCurveBaseCopyObject::Create<UFloatCurveCopyObject>();
301 Вызывает CopyableCurve->Curve.SetName(FloatCurve->GetName())
302 Вызывает CopyableCurve->Curve.SetCurveTypeFlags(FloatCurve->GetCurveTypeFlags())
303 Вызывает CopyableCurve->Curve.CopyCurve(*FloatCurve)
304 Записывает в CopyableCurve->Curve.Comment значение FloatCurve->Comment
307 Записывает в CopyableCurve->CurveName значение CurveName
308 Записывает в CopyableCurve->CurveType значение ERawCurveTrackTypes::RCT_Float
309 Записывает в CopyableCurve->Channel значение CurveId.Channel
310 Записывает в CopyableCurve->Axis значение CurveId.Axis
313 Записывает в CopyableCurve->OriginName значение GetModel()->GetAnimSequenceBase()->GetFName()
315 Вызывает InOutClipboard->Curves.Add(CopyableCurve)
```

<a id="sym-1068336"></a>

## FAnimTimelineTrack_FloatCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 318 · function

```
bool FAnimTimelineTrack_FloatCurve::CanEditCurve(int32 InCurveIndex) const
```

Возвращает результат применения оператора ! к bIsMetadata.

AST · строки 318–321

```
320 Возвращает !bIsMetadata
```

<a id="sym-1068337"></a>

## FAnimTimelineTrack_FloatCurve::RequestRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 323 · function

```
void FAnimTimelineTrack_FloatCurve::RequestRename()
```

AST · строки 323–329

```
325 Если (EditableTextLabel.IsValid())
327   Вызывает EditableTextLabel->EnterEditingMode()
```

<a id="sym-1068338"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 331 · function

```
void FAnimTimelineTrack_FloatCurve::AddCurveTrackButton(TSharedPtr<SHorizontalBox> InnerHorizontalBox)
```

AST · строки 331–399

```
333 Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.0f, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("EditCurveButtonText", "Curve"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu), MakeAttributeSP(this, &FAnimTimelineTrack_FloatCurve::IsHovered)) ]
342 Объявляет — FLinearColor CurveColor = FloatCurve->Color;
343 Объявляет — auto SetValue = [this](FLinearColor InNewColor) { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); AnimSequenceBase->GetController().SetCurveColor(CurveId, InNewColor); Color = InNewColor; // Set display curves too for(const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveEditor->GetCurves()) { CurvePair.Value->SetColor(InNewColor); } };
356 Объявляет — auto OnGetMenuContent = [this, CurveColor, SetValue]() { // Open a color picker return SNew(SColorPicker) .TargetColorAttribute(CurveColor) .UseAlpha(false) .DisplayInlineVersion(true) .OnColorCommitted_Lambda(SetValue) .OnInteractivePickBegin_Lambda([this]() { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); AnimSequenceBase->GetController().OpenBracket(LOCTEXT("EditCurveColor_Bracket", "Editing Curve Color")); }) .OnInteractivePickEnd_Lambda([this]() { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); AnimSequenceBase->GetController().CloseBracket(); }); };
376 Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("EditCurveColor", "Edit Curve Color")) .ContentPadding(0.0f) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "Sequencer.AnimationOutliner.ColorStrip") .OnGetMenuContent_Lambda(OnGetMenuContent) .CollapseMenuOnParentFocus(true) .VAlign(VAlign_Fill) .ButtonContent() [ SNew(SColorBlock) .Color(CurveColor) .ShowBackgroundForAlpha(false) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(OutlinerRightPadding - 2.0f, OutlinerRightPadding)) ] ]
```

<a id="sym-1068339"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 344 · function

```
FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30302(FLinearColor InNewColor)
```

Лямбда AST · строки 344–354

```
343 Захват лямбды — [this]
345 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
346 Вызывает AnimSequenceBase->GetController().SetCurveColor(CurveId, InNewColor)
347 Записывает в Color значение InNewColor
350 Перебор — for(const TPair<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveEditor->GetCurves())
352   Вызывает CurvePair.Value->SetColor(InNewColor)
```

<a id="sym-1068340"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 357 · function

```
FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402()
```

Лямбда AST · строки 357–374

```
356 Захват лямбды — [this, CurveColor, SetValue]
359 Возвращает SNew(SColorPicker) .TargetColorAttribute(CurveColor) .UseAlpha(false) .DisplayInlineVersion(true) .OnColorCommitted_Lambda(SetValue) .OnInteractivePickBegin_Lambda([this]() { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); AnimSequenceBase->GetController().OpenBracket(LOCTEXT("EditCurveColor_Bracket", "Editing Curve Color")); }) .OnInteractivePickEnd_Lambda([this]() { UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase(); AnimSequenceBase->GetController().CloseBracket(); })
```

<a id="sym-1068341"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402::__anon8a2325d30502

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 365 · function

```
FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402::__anon8a2325d30502()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [this]
366 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
367 Вызывает AnimSequenceBase->GetController().OpenBracket(LOCTEXT("EditCurveColor_Bracket", "Editing Curve Color"))
```

<a id="sym-1068342"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402::__anon8a2325d30602

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 370 · function

```
FAnimTimelineTrack_FloatCurve::AddCurveTrackButton::__anon8a2325d30402::__anon8a2325d30602()
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this]
371 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
372 Вызывает AnimSequenceBase->GetController().CloseBracket()
```

<a id="sym-1068343"></a>

## FAnimTimelineTrack_FloatCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 401 · function

```
FLinearColor FAnimTimelineTrack_FloatCurve::GetCurveColor(int32 InCurveIndex) const
```

AST · строки 401–404

```
403 Возвращает Color
```

<a id="sym-1068344"></a>

## FAnimTimelineTrack_FloatCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 406 · function

```
void FAnimTimelineTrack_FloatCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 406–411

```
408 Записывает в OutName значение CurveName
409 Записывает в OutType значение ERawCurveTrackTypes::RCT_Float
410 Записывает в OutCurveIndex значение InCurveIndex
```

<a id="sym-1068345"></a>

## FAnimTimelineTrack_FloatCurve::HandleAddComment

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 413 · function

```
void FAnimTimelineTrack_FloatCurve::HandleAddComment()
```

AST · строки 413–430

```
415 Если (Comment.IsEmpty())
417   Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
418   Объявляет — FString NewComment = LOCTEXT("DefaultComment", "Comment").ToString();
419   Вызывает AnimSequenceBase->GetController().SetCurveComment(CurveId, NewComment)
420   Записывает в Comment значение NewComment
423 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = TWeakPtr<FAnimTimelineTrack_FloatCurve>(SharedThis(this))]() { if(TSharedPtr<FAnimTimelineTrack_FloatCurve> This = WeakThis.Pin()) { This->EditableTextComment->EnterEditingMode(); } })
```

<a id="sym-1068346"></a>

## FAnimTimelineTrack_FloatCurve::HandleAddComment::__anon8a2325d30702

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 424 · function

```
FAnimTimelineTrack_FloatCurve::HandleAddComment::__anon8a2325d30702()
```

Лямбда AST · строки 424–429

```
423 Захват лямбды — [WeakThis = TWeakPtr<FAnimTimelineTrack_FloatCurve>(SharedThis(this))]
425 Если (TSharedPtr<FAnimTimelineTrack_FloatCurve> This = WeakThis.Pin())
427   Вызывает This->EditableTextComment->EnterEditingMode()
```

<a id="sym-1068347"></a>

## FAnimTimelineTrack_FloatCurve::OnCommitCurveComment

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 432 · function

```
void FAnimTimelineTrack_FloatCurve::OnCommitCurveComment(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 432–440

```
434 Если (Comment != InText.ToString())
436   Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
437   Вызывает AnimSequenceBase->GetController().SetCurveComment(CurveId, InText.ToString())
438   Записывает в Comment значение FloatCurve->Comment
```

<a id="sym-1068348"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 442 · function

```
FText FAnimTimelineTrack_FloatCurve::GetCommentText() const
```

Возвращает результат FText::FromString с аргументами Comment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает FText::FromString(Comment)
```

<a id="sym-1068349"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 447 · function

```
EVisibility FAnimTimelineTrack_FloatCurve::GetCommentVisibility() const
```

AST · строки 447–450

```
449 Возвращает Comment.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1068350"></a>

## FAnimTimelineTrack_FloatCurve::IsSelected

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 452 · function

```
bool FAnimTimelineTrack_FloatCurve::IsSelected() const
```

AST · строки 452–455

```
454 Возвращает GetModel()->IsTrackSelected(SharedThis(this))
```

<a id="sym-1068351"></a>

## FAnimTimelineTrack_FloatCurve::GetTrackColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.cpp, строка 457 · function

```
FSlateColor FAnimTimelineTrack_FloatCurve::GetTrackColor(bool bForComment) const
```

AST · строки 457–468

```
459 Если (GetModel()->IsTrackSelected(AsShared()))
461   Возвращает FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor().CopyWithNewOpacity(bForComment ? 0.5f : 0.75f)
463 Иначе
465   Объявляет — FLinearColor CurveColor = bIsMetadata ? Color.Desaturate(0.25f) : Color.Desaturate(0.75f);
466   Возвращает bForComment ? CurveColor.CopyWithNewOpacity(CurveColor.A * 0.5f) : CurveColor
```

<a id="sym-1068352"></a>

## FAnimTimelineTrack_FloatCurve::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 13 · prototype

```
FAnimTimelineTrack_FloatCurve::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_FloatCurve,FAnimTimelineTrack_Curve)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068353"></a>

## FAnimTimelineTrack_FloatCurve::FAnimTimelineTrack_FloatCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 16 · prototype

```
FAnimTimelineTrack_FloatCurve::FAnimTimelineTrack_FloatCurve(const FFloatCurve * InCurve,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068321)

<a id="sym-1068354"></a>

## FAnimTimelineTrack_FloatCurve::MakeTimelineWidgetContainer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 19 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::MakeTimelineWidgetContainer()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068322)

Комментарий исходника

```
FAnimTimelineTrack_Curve interface
```

<a id="sym-1068355"></a>

## FAnimTimelineTrack_FloatCurve::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 20 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068326)

<a id="sym-1068356"></a>

## FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_FloatCurve::BuildCurveTrackMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068327)

<a id="sym-1068357"></a>

## FAnimTimelineTrack_FloatCurve::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 22 · prototype

```
FText FAnimTimelineTrack_FloatCurve::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068334)

<a id="sym-1068358"></a>

## FAnimTimelineTrack_FloatCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 23 · prototype

```
bool FAnimTimelineTrack_FloatCurve::CanEditCurve(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068336)

<a id="sym-1068359"></a>

## FAnimTimelineTrack_FloatCurve::CanRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 24 · function

```
bool FAnimTimelineTrack_FloatCurve::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1068360"></a>

## FAnimTimelineTrack_FloatCurve::RequestRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 25 · prototype

```
void FAnimTimelineTrack_FloatCurve::RequestRename()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068337)

<a id="sym-1068361"></a>

## FAnimTimelineTrack_FloatCurve::AddCurveTrackButton

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 26 · prototype

```
void FAnimTimelineTrack_FloatCurve::AddCurveTrackButton(TSharedPtr<SHorizontalBox> InnerHorizontalBox)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068338)

<a id="sym-1068362"></a>

## FAnimTimelineTrack_FloatCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 27 · prototype

```
FLinearColor FAnimTimelineTrack_FloatCurve::GetCurveColor(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068343)

<a id="sym-1068363"></a>

## FAnimTimelineTrack_FloatCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 28 · prototype

```
void FAnimTimelineTrack_FloatCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068344)

<a id="sym-1068364"></a>

## FAnimTimelineTrack_FloatCurve::SupportsCopy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 29 · function

```
bool FAnimTimelineTrack_FloatCurve::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1068365"></a>

## FAnimTimelineTrack_FloatCurve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 30 · prototype

```
void FAnimTimelineTrack_FloatCurve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068335)

<a id="sym-1068366"></a>

## FAnimTimelineTrack_FloatCurve::GetHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 31 · prototype

```
float FAnimTimelineTrack_FloatCurve::GetHeight() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068325)

<a id="sym-1068367"></a>

## FAnimTimelineTrack_FloatCurve::GetFloatCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 34 · function

```
const FFloatCurve * FAnimTimelineTrack_FloatCurve::GetFloatCurve()
```

AST · строки 34–34

```
34 Возвращает FloatCurve
```

<a id="sym-1068368"></a>

## FAnimTimelineTrack_FloatCurve::GetFName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 37 · function

```
FName FAnimTimelineTrack_FloatCurve::GetFName() const
```

AST · строки 37–37

```
37 Возвращает CurveName
```

<a id="sym-1068369"></a>

## FAnimTimelineTrack_FloatCurve::ConvertCurveToMetaData

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 40 · prototype

```
void FAnimTimelineTrack_FloatCurve::ConvertCurveToMetaData()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068329)

<a id="sym-1068370"></a>

## FAnimTimelineTrack_FloatCurve::ConvertMetaDataToCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 41 · prototype

```
void FAnimTimelineTrack_FloatCurve::ConvertMetaDataToCurve()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068330)

<a id="sym-1068371"></a>

## FAnimTimelineTrack_FloatCurve::RemoveCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 42 · prototype

```
void FAnimTimelineTrack_FloatCurve::RemoveCurve()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068331)

<a id="sym-1068372"></a>

## FAnimTimelineTrack_FloatCurve::OnCommitCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 43 · prototype

```
void FAnimTimelineTrack_FloatCurve::OnCommitCurveName(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068332)

<a id="sym-1068373"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentHeight

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 44 · prototype

```
float FAnimTimelineTrack_FloatCurve::GetCommentHeight() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068323)

<a id="sym-1068374"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentSize

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 45 · prototype

```
FOptionalSize FAnimTimelineTrack_FloatCurve::GetCommentSize() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068324)

<a id="sym-1068375"></a>

## FAnimTimelineTrack_FloatCurve::HandleAddComment

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 46 · prototype

```
void FAnimTimelineTrack_FloatCurve::HandleAddComment()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068345)

<a id="sym-1068376"></a>

## FAnimTimelineTrack_FloatCurve::OnCommitCurveComment

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 47 · prototype

```
void FAnimTimelineTrack_FloatCurve::OnCommitCurveComment(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068347)

<a id="sym-1068377"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 48 · prototype

```
FText FAnimTimelineTrack_FloatCurve::GetCommentText() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068348)

<a id="sym-1068378"></a>

## FAnimTimelineTrack_FloatCurve::GetCommentVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 49 · prototype

```
EVisibility FAnimTimelineTrack_FloatCurve::GetCommentVisibility() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068349)

<a id="sym-1068379"></a>

## FAnimTimelineTrack_FloatCurve::IsSelected

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 50 · prototype

```
bool FAnimTimelineTrack_FloatCurve::IsSelected() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068350)

<a id="sym-1068380"></a>

## FAnimTimelineTrack_FloatCurve::GetTrackColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_FloatCurve.h, строка 51 · prototype

```
FSlateColor FAnimTimelineTrack_FloatCurve::GetTrackColor(bool bForComment) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068351)

<a id="sym-1068381"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 22 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Montage)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068382"></a>

## SMontageSections::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 32 · function

```
SMontageSections::SLATE_BEGIN_ARGS(SMontageSections)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1068383"></a>

## SMontageSections::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 34 · function

```
SMontageSections::SLATE_ATTRIBUTE(float,ViewInputMin)
```

Границы Ctags · строки 34–59

```
44 Записывает в WeakModel значение InModel
45 Записывает в AnimMontage значение CastChecked<UAnimMontage>(InModel->GetAnimSequenceBase())
46 Записывает в ViewInputMin значение InArgs._ViewInputMin
47 Записывает в ViewInputMax значение InArgs._ViewInputMax
48 Записывает в SelectedSectionIndex значение INDEX_NONE
49 Записывает в DraggedSectionIndex значение INDEX_NONE
50 Записывает в DraggedSectionTime значение 0.0f
51 Записывает в bIsSelecting значение false
52 Записывает в bDisplayTiming значение InArgs._DisplayTiming
54 Записывает в LabelFont значение FCoreStyle::GetDefaultFontStyle("Regular", 10)
55 Записывает в IconFont значение FAppStyle::Get().GetFontStyle("FontAwesome.10")
57 Вызывает InModel->OnHandleObjectsSelected().AddSP(this, &SMontageSections::HandleObjectsSelected)
58 Вызывает InModel->OnSectionTimeDragged.BindSP(this, &SMontageSections::HandleSectionTimeDragged)
```

<a id="sym-1068384"></a>

## SMontageSections::GetSectionIconText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 61 · function

```
FText SMontageSections::GetSectionIconText(int32 InSectionIndex) const
```

AST · строки 61–101

```
63 Объявляет — auto GetNextSectionIndex = [this](UAnimMontage* InAnimMontage, int32 InSectionIndex) { const FCompositeSection& CompositeSection = InAnimMontage->CompositeSections[InSectionIndex]; for(int32 OtherSectionIndex = 0; OtherSectionIndex < AnimMontage->CompositeSections.Num(); ++OtherSectionIndex) { const FCompositeSection& OtherCompositeSection = InAnimMontage->CompositeSections[OtherSectionIndex]; if(OtherCompositeSection.SectionName == CompositeSection.NextSectionName) { return OtherSectionIndex; } } return (int32)INDEX_NONE; };
80 Объявляет — int32 NextSectionIndex = GetNextSectionIndex(AnimMontage, InSectionIndex);
82 Объявляет — FText IconText;
83 Если (NextSectionIndex == INDEX_NONE)
85   Записывает в IconText значение FText::GetEmpty()
87 Иначе
87   Если (NextSectionIndex == InSectionIndex)
89     Записывает в IconText значение FEditorFontGlyphs::Undo
91   Иначе
91     Если (NextSectionIndex > InSectionIndex)
93       Записывает в IconText значение FEditorFontGlyphs::Arrow_Right
95     Иначе
95       Если (NextSectionIndex < InSectionIndex)
97         Записывает в IconText значение FEditorFontGlyphs::Arrow_Left
100 Возвращает IconText
```

<a id="sym-1068385"></a>

## SMontageSections::GetSectionIconText::__anon9c615b030102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 64 · function

```
SMontageSections::GetSectionIconText::__anon9c615b030102(UAnimMontage* InAnimMontage, int32 InSectionIndex)
```

Лямбда AST · строки 64–77

```
63 Захват лямбды — [this]
65 Объявляет — const FCompositeSection& CompositeSection = InAnimMontage->CompositeSections[InSectionIndex];
67 Цикл — for(int32 OtherSectionIndex = 0; OtherSectionIndex < AnimMontage->CompositeSections.Num(); ++OtherSectionIndex)
69   Объявляет — const FCompositeSection& OtherCompositeSection = InAnimMontage->CompositeSections[OtherSectionIndex];
70   Если (OtherCompositeSection.SectionName == CompositeSection.NextSectionName)
72     Возвращает OtherSectionIndex
76 Возвращает (int32)INDEX_NONE
```

<a id="sym-1068386"></a>

## SMontageSections::GetSectionTiming

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 103 · function

```
int32 SMontageSections::GetSectionTiming(int32 InSectionIndex) const
```

AST · строки 103–124

```
105 Объявляет — TArray<TSharedPtr<FTimingRelevantElementBase>> TimingElements;
106 Вызывает SAnimTimingPanel::GetTimingRelevantElements(AnimMontage, TimingElements)
108 Цикл — for(int32 Idx = 0 ; Idx < TimingElements.Num() ; ++Idx)
110   Объявляет — TSharedPtr<FTimingRelevantElementBase> Element = TimingElements[Idx];
112   Если (Element->GetType() == ENotifyTimingElementType::Section)
115     Объявляет — FTimingRelevantElement_Section* SectionElement = static_cast<FTimingRelevantElement_Section*>(Element.Get());
116     Если (InSectionIndex == SectionElement->SectionIdx)
118       Возвращает Idx
123 Возвращает INDEX_NONE
```

<a id="sym-1068387"></a>

## SMontageSections::OnPaint

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 126 · function

```
int32 SMontageSections::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 126–201

```
128 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, AllottedGeometry.GetLocalSize());
129 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
130 Объявляет — const FSlateBrush* BorderBrush = FAppStyle::GetBrush("SpecialEditableTextImageNormal");
131 Объявляет — const FLinearColor SelectedColor = FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor();
133 Объявляет — const FLinearColor MontageColor = AnimMontage->HasParentAsset() ? GetDefault<UPersonaOptions>()->SectionTimingNodeColor.Desaturate(0.75f) : GetDefault<UPersonaOptions>()->SectionTimingNodeColor;
135 Цикл — for(int32 SectionIndex = 0; SectionIndex < AnimMontage->CompositeSections.Num(); ++SectionIndex)
137   Объявляет — const FCompositeSection& CompositeSection = AnimMontage->CompositeSections[SectionIndex];
139   Объявляет — FText NameText;
140   Если (bDisplayTiming.Get())
142     Объявляет — int32 TimingIndex = GetSectionTiming(SectionIndex);
143     Если (TimingIndex != INDEX_NONE)
145       Записывает в NameText значение FText::Format(LOCTEXT("SectionTimingFormat", "{0}  {1}"), FText::AsNumber(TimingIndex), FText::FromName(CompositeSection.SectionName))
147     Иначе
149       Записывает в NameText значение FText::FromName(CompositeSection.SectionName)
152   Иначе
154     Записывает в NameText значение FText::FromName(CompositeSection.SectionName)
157   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(NameText, LabelFont);
158   Объявляет — const FVector2D TextBorderSize = TextSize + (MontageSectionsConstants::TextBorderMargin * 2.0f);
160   Объявляет — const FText IconText = GetSectionIconText(SectionIndex);
161   Объявляет — const FVector2D TextIconSize = FontMeasureService->Measure(IconText, LabelFont);
162   Объявляет — const FVector2D TextIconBorderSize = TextIconSize + (MontageSectionsConstants::TextBorderMargin * 2.0f);
164   Объявляет — const FVector2D TotalBorderSize(TextBorderSize.X + TextIconBorderSize.X, FMath::Max(TextBorderSize.Y, TextIconBorderSize.Y));
166   Объявляет — const float LabelPosX = ScaleInfo.InputToLocalX(DraggedSectionIndex == SectionIndex ? DraggedSectionTime : CompositeSection.GetTime());
167   Объявляет — const float LabelPosY = static_cast<float>((AllottedGeometry.GetLocalSize().Y * 0.5) - (TextBorderSize.Y * 0.5));
168   Объявляет — const float IconPosY = static_cast<float>((AllottedGeometry.GetLocalSize().Y * 0.5) - (TextIconBorderSize.Y * 0.5));
170   Объявляет — const float RightEdgeToNotify = static_cast<float>(AllottedGeometry.Size.X - (LabelPosX + TextBorderSize.X));
171   Объявляет — const bool bDrawLabelOnLeft = RightEdgeToNotify < 0.0f;
173   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TotalBorderSize, FSlateLayoutTransform(FVector2D(bDrawLabelOnLeft ? LabelPosX - TotalBorderSize.X : LabelPosX, LabelPosY))), BorderBrush, ESlateDrawEffect::None, SelectedSectionIndex == SectionIndex ? SelectedColor : MontageColor)
181   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(FVector2D(bDrawLabelOnLeft ? (LabelPosX - TotalBorderSize.X) + MontageSectionsConstants::TextOffset.X : LabelPosX + MontageSectionsConstants::TextOffset.X, LabelPosY + MontageSectionsConstants::TextOffset.Y))), NameText, LabelFont, ESlateDrawEffect::None, FLinearColor::Black)
190   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TextIconSize, FSlateLayoutTransform(FVector2D(bDrawLabelOnLeft ? (LabelPosX - TotalBorderSize.X) + TextBorderSize.X + (MontageSectionsConstants::TextBorderMargin.X * 2.0f) + MontageSectionsConstants::TextOffset.X : LabelPosX + MontageSectionsConstants::TextOffset.X + (MontageSectionsConstants::TextBorderMargin.X * 2.0f) + TextBorderSize.X, IconPosY + MontageSectionsConstants::TextOffset.Y))), IconText, IconFont, ESlateDrawEffect::None, FLinearColor::Black)
200 Возвращает LayerId
```

<a id="sym-1068388"></a>

## SMontageSections::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 203 · function

```
FVector2D SMontageSections::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами 5000.0f, 24.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает FVector2D(5000.0f, 24.0f)
```

<a id="sym-1068389"></a>

## SMontageSections::HitTestSections

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 208 · function

```
bool SMontageSections::HitTestSections(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 & OutHitSectionIndex) const
```

AST · строки 208–246

```
210 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, MyGeometry.GetLocalSize());
211 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
213 Цикл — for(int32 SectionIndex = 0; SectionIndex < AnimMontage->CompositeSections.Num(); ++SectionIndex)
215   Объявляет — const FCompositeSection& CompositeSection = AnimMontage->CompositeSections[SectionIndex];
217   Объявляет — const FText NameText = FText::FromName(CompositeSection.SectionName);
218   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(NameText, LabelFont);
219   Объявляет — const FVector2D TextBorderSize = TextSize + (MontageSectionsConstants::TextBorderMargin * 2.0f);
221   Объявляет — const FText IconText = GetSectionIconText(SectionIndex);
222   Объявляет — const FVector2D TextIconSize = FontMeasureService->Measure(IconText, LabelFont);
223   Объявляет — const FVector2D TextIconBorderSize = TextIconSize + (MontageSectionsConstants::TextBorderMargin * 2.0f);
225   Объявляет — const FVector2D TotalBorderSize(TextBorderSize.X + TextIconBorderSize.X, FMath::Max(TextBorderSize.Y, TextIconBorderSize.Y));
227   Объявляет — const double LabelPosX = ScaleInfo.InputToLocalX(CompositeSection.GetTime());
228   Объявляет — const double LabelPosY = (MyGeometry.GetLocalSize().Y * 0.5) - (TotalBorderSize.Y * 0.5);
230   Объявляет — const double RightEdgeToNotify = MyGeometry.Size.X - (LabelPosX + TotalBorderSize.X);
231   Объявляет — const bool bDrawLabelOnLeft = RightEdgeToNotify < 0.0;
233   Объявляет — const FGeometry LabelGeometry = MyGeometry.MakeChild( TotalBorderSize, FSlateLayoutTransform(FVector2D(bDrawLabelOnLeft ? LabelPosX - TotalBorderSize.X: LabelPosX, LabelPosY)) );
238   Если (LabelGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
240     Записывает в OutHitSectionIndex значение SectionIndex
241     Возвращает true
245 Возвращает false
```

<a id="sym-1068390"></a>

## SMontageSections::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 248 · function

```
FReply SMontageSections::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 248–257

```
250 Объявляет — int32 HitSectionIndex = INDEX_NONE;
251 Если (HitTestSections(MyGeometry, MouseEvent, HitSectionIndex))
253   Возвращает FReply::Handled().CaptureMouse(AsShared())
256 Возвращает FReply::Unhandled()
```

<a id="sym-1068391"></a>

## SMontageSections::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 259 · function

```
FReply SMontageSections::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 259–296

```
261 Если (!AnimMontage->HasParentAsset())
263   Записывает в SelectedSectionIndex значение INDEX_NONE
265   Объявляет — int32 HitSectionIndex = INDEX_NONE;
266   Если (HitTestSections(MyGeometry, MouseEvent, HitSectionIndex))
268     Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
269     Записывает в SelectedSectionIndex значение HitSectionIndex
270     Вызывает WeakModel.Pin()->ShowSectionInDetailsView(HitSectionIndex)
272   Иначе
274     Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
275     Вызывает WeakModel.Pin()->ClearDetailsView()
278   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
280     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
282     Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, MyGeometry.GetLocalSize());
283     Вызывает SummonTrackContextMenu(MenuBuilder, ScaleInfo.LocalXToInput(static_cast<float>(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X)), SelectedSectionIndex)
285     Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
295 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1068392"></a>

## SMontageSections::SupportsKeyboardFocus

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 298 · function

```
bool SMontageSections::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–301

```
300 Возвращает true
```

<a id="sym-1068393"></a>

## SMontageSections::HandleObjectsSelected

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 303 · function

```
void SMontageSections::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 303–309

```
305 Если (!bIsSelecting)
307   Записывает в SelectedSectionIndex значение INDEX_NONE
```

<a id="sym-1068394"></a>

## SMontageSections::HandleSectionTimeDragged

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 311 · function

```
void SMontageSections::HandleSectionTimeDragged(int32 SectionIndex,float Time,bool bIsDragging)
```

AST · строки 311–322

```
313 Если (bIsDragging)
315   Записывает в DraggedSectionIndex значение SectionIndex
316   Записывает в DraggedSectionTime значение Time
318 Иначе
320   Записывает в DraggedSectionIndex значение INDEX_NONE
```

<a id="sym-1068395"></a>

## SMontageSections::SummonTrackContextMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 324 · function

```
void SMontageSections::SummonTrackContextMenu(FMenuBuilder & MenuBuilder,float DataPosX,int32 SectionIndex)
```

AST · строки 324–417

```
326 Объявляет — TSharedPtr<SAnimMontagePanel> MontagePanel = WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel();
329 Вызывает MenuBuilder.BeginSection("AnimMontageSections", LOCTEXT("Sections", "Sections"))
331 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NewMontageSection", "New Montage Section"), LOCTEXT("NewMontageSectionToolTip", "Adds a new Montage Section"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(MontagePanel.Get(), &SAnimMontagePanel::OnNewSectionClicked, DataPosX), FCanExecuteAction::CreateSP(MontagePanel.Get(), &SAnimMontagePanel::CanAddNewSection) ) )
341 Если (SectionIndex != INDEX_NONE && AnimMontage->CompositeSections.Num() > 1)
343   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteMontageSection", "Delete Montage Section"), LOCTEXT("DeleteMontageSectionToolTip", "Deletes Montage Section"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(MontagePanel.Get(), &SAnimMontagePanel::RemoveSection, SectionIndex) ) )
352   Объявляет — FCompositeSection& Section = AnimMontage->CompositeSections[SectionIndex];
355   Объявляет — TSharedRef<SWidget> TimeWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetSectionTimeToolTip", "Set the time of this section directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(AnimMontage->GetPlayLength()) .Value(Section.GetTime()) .AllowSpin(true) .OnValueCommitted_Lambda([this, SectionIndex](float InValue, ETextCommit::Type InCommitType) { if (AnimMontage->CompositeSections.IsValidIndex(SectionIndex)) { WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel()->SetSectionTime(SectionIndex, InValue); } FSlateApplication::Get().DismissAllMenus(); }) ] ];
382   Вызывает MenuBuilder.AddWidget(TimeWidget, LOCTEXT("SectionTimeMenuText", "Section Time"))
385   Объявляет — TSharedRef<SWidget> FrameWidget = SNew(SBox) .HAlign( HAlign_Right ) .ToolTipText(LOCTEXT("SetFrameToolTip", "Set the frame of this section directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0) .MaxValue(AnimMontage->GetNumberOfSampledKeys()) .Value(AnimMontage->GetFrameAtTime(Section.GetTime())) .AllowSpin(true) .OnValueCommitted_Lambda([this, SectionIndex](int32 InValue, ETextCommit::Type InCommitType) { if (AnimMontage->CompositeSections.IsValidIndex(SectionIndex)) { float NewTime = FMath::Clamp(AnimMontage->GetTimeAtFrame(InValue), 0.0f, AnimMontage->GetPlayLength()); WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel()->SetSectionTime(SectionIndex, NewTime); } FSlateApplication::Get().DismissAllMenus(); }) ] ];
413   Вызывает MenuBuilder.AddWidget(FrameWidget, LOCTEXT("SectionFrameMenuText", "Section Frame"))
416 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1068396"></a>

## SMontageSections::SummonTrackContextMenu::__anon9c615b030202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 371 · function

```
SMontageSections::SummonTrackContextMenu::__anon9c615b030202(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 371–378

```
370 Захват лямбды — [this, SectionIndex]
372 Если (AnimMontage->CompositeSections.IsValidIndex(SectionIndex))
374   Вызывает WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel()->SetSectionTime(SectionIndex, InValue)
377 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1068397"></a>

## SMontageSections::SummonTrackContextMenu::__anon9c615b030302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 401 · function

```
SMontageSections::SummonTrackContextMenu::__anon9c615b030302(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 401–409

```
400 Захват лямбды — [this, SectionIndex]
402 Если (AnimMontage->CompositeSections.IsValidIndex(SectionIndex))
404   Объявляет — float NewTime = FMath::Clamp(AnimMontage->GetTimeAtFrame(InValue), 0.0f, AnimMontage->GetPlayLength());
405   Вызывает WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel()->SetSectionTime(SectionIndex, NewTime)
408 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1068398"></a>

## SMontageSections::OnKeyDown

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 419 · function

```
FReply SMontageSections::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 419–430

```
421 Если (InKeyEvent.GetKey() == EKeys::Delete && SelectedSectionIndex != INDEX_NONE)
423   Вызывает WeakModel.Pin()->GetMontagePanel()->GetAnimMontagePanel()->RemoveSection(SelectedSectionIndex)
424   Записывает в SelectedSectionIndex значение INDEX_NONE
426   Возвращает FReply::Handled()
429 Возвращает FReply::Unhandled()
```

<a id="sym-1068399"></a>

## FAnimTimelineTrack_Montage::FAnimTimelineTrack_Montage

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 454 · function

```
FAnimTimelineTrack_Montage::FAnimTimelineTrack_Montage(const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

AST · строки 454–458

```
455 Инициализирует — : FAnimTimelineTrack(FText::GetEmpty(), FText::GetEmpty(), InModel)
457 Вызывает SetHeight(24.0f)
```

<a id="sym-1068400"></a>

## FAnimTimelineTrack_Montage::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 460 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 460–478

```
462 Объявляет — TSharedPtr<SBorder> OuterBorder;
463 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
464 Объявляет — TSharedPtr<SWidget> OutlinerWidget = GenerateStandardOutlinerWidget(InRow, true, OuterBorder, InnerHorizontalBox);
466 Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
468 Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("EditMontageButtonText", "Montage"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_Montage::BuildMontageSubMenu), MakeAttributeSP(this, &FAnimTimelineTrack_Montage::IsHovered)) ]
477 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068401"></a>

## FAnimTimelineTrack_Montage::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 480 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::GenerateContainerWidgetForTimeline()
```

AST · строки 480–489

```
482 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
484 Возвращает SNew(SMontageSections, StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel())) .IsEnabled(!AnimMontage->HasParentAsset()) .ViewInputMin(this, &FAnimTimelineTrack_Montage::GetViewMinInput) .ViewInputMax(this, &FAnimTimelineTrack_Montage::GetViewMaxInput) .DisplayTiming(this, &FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled)
```

<a id="sym-1068402"></a>

## FAnimTimelineTrack_Montage::BuildMontageSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 491 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::BuildMontageSubMenu()
```

AST · строки 491–558

```
493 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
494 Объявляет — TSharedRef<FAnimModel_AnimMontage> MontageModel = StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel());
496 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
498 Объявляет — bool bIsChildAnimMontage = AnimMontage->HasParentAsset();
499 Если (bIsChildAnimMontage)
501   Вызывает MenuBuilder.BeginSection("ParentMontage", LOCTEXT("ParentMontageMenuSection", "Parent"))
503   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FindParent", "Find parent"), LOCTEXT("FindParentInCBToolTip", "Find parent in Content Browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Montage::OnFindParentClassInContentBrowserClicked)) )
510   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditParent", "Edit parent"), LOCTEXT("EditParentToolTip", "Open parent in editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Montage::OnEditParentClassClicked)) )
517   Вызывает MenuBuilder.EndSection()
519 Иначе
522   Вызывает MenuBuilder.BeginSection("AnimMontageSlots", LOCTEXT("Slots", "Slots") )
524   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("NewSlot", "New Slot"), LOCTEXT("NewSlotToolTip", "Adds a new Slot"), FNewMenuDelegate::CreateSP(&MontageModel->GetMontagePanel()->GetAnimMontagePanel().Get(), &SAnimMontagePanel::BuildNewSlotMenu) )
530   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenAnimSlotManager", "Slot Manager..."), LOCTEXT("OpenAnimSlotManagerToolTip", "Open Anim Slot Manager to edit Slots and Groups."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(&MontageModel->GetMontagePanel()->GetAnimMontagePanel().Get(), &SAnimMontagePanel::OnOpenAnimSlotManager)) )
537   Вызывает MenuBuilder.EndSection()
540 Вызывает MenuBuilder.BeginSection("TimingPanelOptions", LOCTEXT("TimingPanelOptionsHeader", "Options"))
542 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleTimingNodes_Sections", "Show Section Timing Nodes"), LOCTEXT("ShowSectionTimingNodes", "Show or hide the timing display for sections"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Montage::OnShowSectionTiming), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
555 Вызывает MenuBuilder.EndSection()
557 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068403"></a>

## FAnimTimelineTrack_Montage::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 560 · function

```
FText FAnimTimelineTrack_Montage::GetLabel() const
```

AST · строки 560–568

```
562 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
563 Объявляет — bool bIsChildAnimMontage = AnimMontage->HasParentAsset();
565 Возвращает bIsChildAnimMontage ? LOCTEXT("ChildMontageTitle", "Child Montage") : FText::Format(LOCTEXT("MontageTitle", "Montage ({0})"), FText::FromName(AnimMontage->GetGroupName()))
```

<a id="sym-1068404"></a>

## FAnimTimelineTrack_Montage::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 570 · function

```
FText FAnimTimelineTrack_Montage::GetToolTipText() const
```

AST · строки 570–578

```
572 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
573 Объявляет — bool bIsChildAnimMontage = AnimMontage->HasParentAsset();
575 Возвращает bIsChildAnimMontage ? LOCTEXT("ChildMontageTooltip", "This is a child anim montage. To edit the layout, please go to the parent montage") : FText::Format(LOCTEXT("MontageTooltip", "This montage uses the group '{0}'. The group is set by the first slot's group."), FText::FromName(AnimMontage->GetGroupName()))
```

<a id="sym-1068405"></a>

## FAnimTimelineTrack_Montage::OnFindParentClassInContentBrowserClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 580 · function

```
void FAnimTimelineTrack_Montage::OnFindParentClassInContentBrowserClicked()
```

AST · строки 580–591

```
582 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
584 Объявляет — UObject* ParentClass = AnimMontage->ParentAsset;
585 Если (ParentClass != nullptr)
587   Объявляет — TArray<UObject*> ParentObjectList;
588   Вызывает ParentObjectList.Add(ParentClass)
589   Вызывает GEditor->SyncBrowserToObjects(ParentObjectList)
```

<a id="sym-1068406"></a>

## FAnimTimelineTrack_Montage::OnEditParentClassClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 593 · function

```
void FAnimTimelineTrack_Montage::OnEditParentClassClicked()
```

AST · строки 593–602

```
595 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
597 Объявляет — UObject* ParentClass = AnimMontage->ParentAsset;
598 Если (ParentClass != nullptr)
600   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentClass)
```

<a id="sym-1068407"></a>

## FAnimTimelineTrack_Montage::OnShowSectionTiming

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 604 · function

```
void FAnimTimelineTrack_Montage::OnShowSectionTiming()
```

AST · строки 604–607

```
606 Вызывает StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel())->ToggleSectionTimingDisplay()
```

<a id="sym-1068408"></a>

## FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.cpp, строка 609 · function

```
bool FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled() const
```

AST · строки 609–612

```
611 Возвращает StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel())->IsSectionTimingDisplayEnabled()
```

<a id="sym-1068409"></a>

## FAnimTimelineTrack_Montage::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 14 · prototype

```
FAnimTimelineTrack_Montage::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Montage,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068410"></a>

## FAnimTimelineTrack_Montage::FAnimTimelineTrack_Montage

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 17 · prototype

```
FAnimTimelineTrack_Montage::FAnimTimelineTrack_Montage(const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068399)

<a id="sym-1068411"></a>

## FAnimTimelineTrack_Montage::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 20 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068400)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068412"></a>

## FAnimTimelineTrack_Montage::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068401)

<a id="sym-1068413"></a>

## FAnimTimelineTrack_Montage::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 22 · prototype

```
FText FAnimTimelineTrack_Montage::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068403)

<a id="sym-1068414"></a>

## FAnimTimelineTrack_Montage::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 23 · prototype

```
FText FAnimTimelineTrack_Montage::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068404)

<a id="sym-1068415"></a>

## FAnimTimelineTrack_Montage::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 24 · function

```
bool FAnimTimelineTrack_Montage::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1068416"></a>

## FAnimTimelineTrack_Montage::BuildMontageSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 26 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Montage::BuildMontageSubMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068402)

<a id="sym-1068417"></a>

## FAnimTimelineTrack_Montage::OnFindParentClassInContentBrowserClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 28 · prototype

```
void FAnimTimelineTrack_Montage::OnFindParentClassInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068405)

<a id="sym-1068418"></a>

## FAnimTimelineTrack_Montage::OnEditParentClassClicked

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 30 · prototype

```
void FAnimTimelineTrack_Montage::OnEditParentClassClicked()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068406)

<a id="sym-1068419"></a>

## FAnimTimelineTrack_Montage::SetMontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 32 · function

```
void FAnimTimelineTrack_Montage::SetMontagePanel(const TSharedRef<FAnimTimelineTrack_MontagePanel> & InMontagePanel)
```

Выполняет присваивание MontagePanel из InMontagePanel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в MontagePanel значение InMontagePanel
```

<a id="sym-1068420"></a>

## FAnimTimelineTrack_Montage::OnShowSectionTiming

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 35 · prototype

```
void FAnimTimelineTrack_Montage::OnShowSectionTiming()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068407)

<a id="sym-1068421"></a>

## FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Montage.h, строка 36 · prototype

```
bool FAnimTimelineTrack_Montage::IsShowSectionTimingEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068408)

<a id="sym-1068422"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 17 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_MontagePanel)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068423"></a>

## FAnimTimelineTrack_MontagePanel::FAnimTimelineTrack_MontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 24 · function

```
FAnimTimelineTrack_MontagePanel::FAnimTimelineTrack_MontagePanel(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 24–30

```
25 Инициализирует — : FAnimTimelineTrack(FText::GetEmpty(), LOCTEXT("MontageSlotTooltip", "Montage slot"), InModel)
27 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
29 Вызывает SetHeight(AnimMontage->SlotAnimTracks.Num() * MontageSlotTrackHeight)
```

<a id="sym-1068424"></a>

## FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 32 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForTimeline()
```

Возвращает результат GetAnimMontagePanel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetAnimMontagePanel()
```

<a id="sym-1068425"></a>

## FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 37 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 37–50

```
39 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .ToolTipText(this, &FAnimTimelineTrack::GetToolTipText) +SHorizontalBox::Slot() [ SAssignNew(OutlinerWidget, SVerticalBox) ];
47 Вызывает RefreshOutlinerWidget()
49 Возвращает Widget
```

<a id="sym-1068426"></a>

## FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 52 · function

```
void FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget()
```

AST · строки 52–139

```
54 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
55 Объявляет — USkeleton* Skeleton = AnimMontage->GetSkeleton();
58 Перебор — for(FSlotAnimationTrack& SlotAnimationTrack : AnimMontage->SlotAnimTracks)
60   Вызывает Skeleton->RegisterSlotNode(SlotAnimationTrack.SlotName)
63 Вызывает OutlinerWidget->ClearChildren()
65 Объявляет — int32 SlotIndex = 0;
66 Перебор — for(FSlotAnimationTrack& SlotAnimationTrack : AnimMontage->SlotAnimTracks)
68   Объявляет — TSharedPtr<SBox> SlotBox;
70   Операция — OutlinerWidget->AddSlot() .AutoHeight() [ SAssignNew(SlotBox, SBox) .HeightOverride(MontageSlotTrackHeight) ]
77   Объявляет — auto LabelLambda = [AnimMontage, Skeleton, SlotIndex]() { if(AnimMontage->SlotAnimTracks.IsValidIndex(SlotIndex)) { return FText::FromString(FString::Printf(TEXT("%s.%s"), *Skeleton->GetSlotGroupName(AnimMontage->SlotAnimTracks[SlotIndex].SlotName).ToString(), *AnimMontage->SlotAnimTracks[SlotIndex].SlotName.ToString())); } else { return FText::GetEmpty(); } };
89   Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
91   Вызывает SlotBox->SetContent( SNew(SBorder) .ToolTipText_Lambda(LabelLambda) .BorderImage(FAppStyle::GetBrush("Sequencer.Section.BackgroundTint")) .BorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.ItemColor")) [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(30.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("AnimSlotManager.Warning")) .Visibility(this, &FAnimTimelineTrack_MontagePanel::GetSlotWarningVisibility, SlotIndex) .ToolTipText(this, &FAnimTimelineTrack_MontagePanel::GetSlotWarningText, SlotIndex) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text_Lambda(LabelLambda) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("AddSlotButtonText", "Slot"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_MontagePanel::BuildMontageSlotSubMenu, SlotIndex), MakeAttributeSP(SlotBox.Get(), &SWidget::IsHovered)) ] ] )
135   Операция — SlotIndex++
138 Вызывает UpdateSlotGroupWarning()
```

<a id="sym-1068427"></a>

## FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget::__anonc19518b30202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 78 · function

```
FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget::__anonc19518b30202()
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [AnimMontage, Skeleton, SlotIndex]
79 Если (AnimMontage->SlotAnimTracks.IsValidIndex(SlotIndex))
81   Возвращает FText::FromString(FString::Printf(TEXT("%s.%s"), *Skeleton->GetSlotGroupName(AnimMontage->SlotAnimTracks[SlotIndex].SlotName).ToString(), *AnimMontage->SlotAnimTracks[SlotIndex].SlotName.ToString()))
83 Иначе
85   Возвращает FText::GetEmpty()
```

<a id="sym-1068428"></a>

## FAnimTimelineTrack_MontagePanel::BuildMontageSlotSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 141 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::BuildMontageSlotSubMenu(int32 InSlotIndex)
```

AST · строки 141–211

```
143 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
145 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
147 Если (!AnimMontage->HasParentAsset())
149   Вызывает MenuBuilder.BeginSection("AnimMontageEditSlots", LOCTEXT("EditSlot", "Edit Slot"))
151   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SlotName", "Slot name"), LOCTEXT("SlotNameTooltip", "Change the name of this slot"), FNewMenuDelegate::CreateSP(this, &FAnimTimelineTrack_MontagePanel::BuildSlotNameMenu, InSlotIndex) )
157   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("NewSlot", "New Slot"), LOCTEXT("NewSlotToolTip", "Adds a new Slot"), FNewMenuDelegate::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::BuildNewSlotMenu) )
163   Если (InSlotIndex != INDEX_NONE)
165     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteSlot", "Delete Slot"), LOCTEXT("DeleteSlotToolTip", "Deletes Slot"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::RemoveMontageSlot, InSlotIndex), FCanExecuteAction::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::CanRemoveMontageSlot, InSlotIndex) ) )
175     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateSlot", "Duplicate Slot"), LOCTEXT("DuplicateSlotToolTip", "Duplicates the selected slot"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::DuplicateMontageSlot, InSlotIndex)) )
183   Вызывает MenuBuilder.EndSection()
186 Вызывает MenuBuilder.BeginSection("AnimMontageOtherOptions", LOCTEXT("OtherOptions", "Other Options"))
188 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PreviewSlot", "Preview Slot"), LOCTEXT("PreviewSlotToolTip", "Preview this slot in the viewport"), FSlateIcon("CoreStyle", "ToggleButtonCheckbox"), FUIAction( FExecuteAction::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::OnSlotPreviewedChanged, InSlotIndex), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::IsSlotPreviewed, InSlotIndex) ), NAME_None, EUserInterfaceActionType::Check )
201 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenAnimSlotManager", "Slot Manager..."), LOCTEXT("OpenAnimSlotManagerToolTip", "Open Anim Slot Manager to edit Slots and Groups."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(AnimMontagePanel.Get(), &SAnimMontagePanel::OnOpenAnimSlotManager)) )
208 Вызывает MenuBuilder.EndSection()
210 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068429"></a>

## FAnimTimelineTrack_MontagePanel::BuildSlotNameMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 213 · function

```
void FAnimTimelineTrack_MontagePanel::BuildSlotNameMenu(FMenuBuilder & InMenuBuilder,int32 InSlotIndex)
```

AST · строки 213–242

```
215 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
216 Объявляет — USkeleton* Skeleton = AnimMontage->GetSkeleton();
218 Вызывает InMenuBuilder.BeginSection("AnimMontageAvailableSlots", LOCTEXT("AvailableSlots", "Available Slots") )
220 Перебор — for (const FAnimSlotGroup& SlotGroup : Skeleton->GetSlotGroups())
222   Перебор — for (const FName& SlotName : SlotGroup.SlotNames)
224     Объявляет — FText SlotItemText = FText::FromString(FString::Printf(TEXT("%s.%s"), *SlotGroup.GroupName.ToString(), *SlotName.ToString()));
226     Вызывает InMenuBuilder.AddMenuEntry( SlotItemText, FText::Format(LOCTEXT("SlotTooltipFormat", "Set this slot's name to '{0}'"), SlotItemText), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_MontagePanel::OnSetSlotName, SlotName, InSlotIndex), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimTimelineTrack_MontagePanel::IsSlotNameSet, SlotName, InSlotIndex) ), NAME_None, EUserInterfaceActionType::RadioButton )
241 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1068430"></a>

## FAnimTimelineTrack_MontagePanel::OnSetSlotName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 244 · function

```
void FAnimTimelineTrack_MontagePanel::OnSetSlotName(FName InName,int32 InSlotIndex)
```

AST · строки 244–256

```
246 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
247 Если (AnimMontage->SlotAnimTracks.IsValidIndex(InSlotIndex))
249   Если (AnimMontage->GetSkeleton()->ContainsSlotName(InName))
251     Вызывает AnimMontagePanel->RenameSlotNode(InSlotIndex, InName.ToString())
253     Вызывает UpdateSlotGroupWarning()
```

<a id="sym-1068431"></a>

## FAnimTimelineTrack_MontagePanel::IsSlotNameSet

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 258 · function

```
bool FAnimTimelineTrack_MontagePanel::IsSlotNameSet(FName InName,int32 InSlotIndex)
```

AST · строки 258–267

```
260 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
261 Если (AnimMontage->SlotAnimTracks.IsValidIndex(InSlotIndex))
263   Возвращает AnimMontage->SlotAnimTracks[InSlotIndex].SlotName == InName
266 Возвращает false
```

<a id="sym-1068432"></a>

## FAnimTimelineTrack_MontagePanel::GetSlotWarningVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 269 · function

```
EVisibility FAnimTimelineTrack_MontagePanel::GetSlotWarningVisibility(int32 InSlotIndex) const
```

AST · строки 269–272

```
271 Возвращает WarningInfo[InSlotIndex].bWarning ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1068433"></a>

## FAnimTimelineTrack_MontagePanel::GetSlotWarningText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 274 · function

```
FText FAnimTimelineTrack_MontagePanel::GetSlotWarningText(int32 InSlotIndex) const
```

AST · строки 274–277

```
276 Возвращает WarningInfo[InSlotIndex].WarningText
```

<a id="sym-1068434"></a>

## FAnimTimelineTrack_MontagePanel::UpdateSlotGroupWarning

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 279 · function

```
void FAnimTimelineTrack_MontagePanel::UpdateSlotGroupWarning()
```

AST · строки 279–321

```
281 Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
282 Объявляет — FName MontageGroupName = AnimMontage->GetGroupName();
284 Вызывает WarningInfo.Empty()
286 Объявляет — int32 NumAnimTracks = AnimMontage->SlotAnimTracks.Num();
287 Если (NumAnimTracks > 0)
289   Вызывает WarningInfo.SetNum(NumAnimTracks)
291   Объявляет — TArray<FName> UniqueSlotNameList;
292   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumAnimTracks; TrackIndex++)
294     Объявляет — FName CurrentSlotName = AnimMontage->SlotAnimTracks[TrackIndex].SlotName;
295     Объявляет — FName CurrentSlotGroupName = AnimMontage->GetSkeleton()->GetSlotGroupName(CurrentSlotName);
298     Объявляет — bool bSlotNameAlreadyInUse = UniqueSlotNameList.Contains(CurrentSlotName);
299     Если (!bSlotNameAlreadyInUse)
301       Вызывает UniqueSlotNameList.Add(CurrentSlotName)
304     Объявляет — bool bDifferentGroupName = (CurrentSlotGroupName != MontageGroupName);
305     Записывает в WarningInfo[TrackIndex].bWarning значение bDifferentGroupName || bSlotNameAlreadyInUse
307     Объявляет — FTextBuilder TextBuilder;
309     Если (bDifferentGroupName)
311       Вызывает TextBuilder.AppendLine(FText::Format(LOCTEXT("AnimMontagePanel_SlotGroupMismatchToolTipText", "Slot's group '{0}' is different than the Montage's group '{1}'. All slots must belong to the same group."), FText::FromName(CurrentSlotGroupName), FText::FromName(MontageGroupName)))
313     Если (bSlotNameAlreadyInUse)
315       Вызывает TextBuilder.AppendLine(FText::Format(LOCTEXT("AnimMontagePanel_SlotNameAlreadyInUseToolTipText", "Slot named '{0}' is already used in this Montage. All slots must be unique"), FText::FromName(CurrentSlotName)))
318     Записывает в WarningInfo[TrackIndex].WarningText значение TextBuilder.ToText()
```

<a id="sym-1068435"></a>

## FAnimTimelineTrack_MontagePanel::GetAnimMontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.cpp, строка 323 · function

```
TSharedRef<SAnimMontagePanel> FAnimTimelineTrack_MontagePanel::GetAnimMontagePanel()
```

AST · строки 323–341

```
325 Если (!AnimMontagePanel.IsValid())
327   Объявляет — UAnimMontage* AnimMontage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
329   Записывает в AnimMontagePanel значение SNew(SAnimMontagePanel, StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel())) .Montage(AnimMontage) .bChildAnimMontage(AnimMontage->HasParentAsset()) .InputMin(this, &FAnimTimelineTrack_MontagePanel::GetMinInput) .InputMax(this, &FAnimTimelineTrack_MontagePanel::GetMaxInput) .ViewInputMin(this, &FAnimTimelineTrack_MontagePanel::GetViewMinInput) .ViewInputMax(this, &FAnimTimelineTrack_MontagePanel::GetViewMaxInput) .OnSetInputViewRange(this, &FAnimTimelineTrack_MontagePanel::OnSetInputViewRange) .OnInvokeTab(GetModel()->OnInvokeTab)
340 Возвращает AnimMontagePanel.ToSharedRef()
```

<a id="sym-1068436"></a>

## FAnimTimelineTrack_MontagePanel::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 14 · prototype

```
FAnimTimelineTrack_MontagePanel::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_MontagePanel,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068437"></a>

## FAnimTimelineTrack_MontagePanel::FAnimTimelineTrack_MontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 17 · prototype

```
FAnimTimelineTrack_MontagePanel::FAnimTimelineTrack_MontagePanel(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068423)

<a id="sym-1068438"></a>

## FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 20 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068424)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068439"></a>

## FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068425)

<a id="sym-1068440"></a>

## FAnimTimelineTrack_MontagePanel::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 22 · function

```
bool FAnimTimelineTrack_MontagePanel::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1068441"></a>

## FAnimTimelineTrack_MontagePanel::GetAnimMontagePanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 24 · prototype

```
TSharedRef<SAnimMontagePanel> FAnimTimelineTrack_MontagePanel::GetAnimMontagePanel()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068435)

<a id="sym-1068442"></a>

## FAnimTimelineTrack_MontagePanel::BuildMontageSlotSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 26 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_MontagePanel::BuildMontageSlotSubMenu(int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068428)

<a id="sym-1068443"></a>

## FAnimTimelineTrack_MontagePanel::BuildSlotNameMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 28 · prototype

```
void FAnimTimelineTrack_MontagePanel::BuildSlotNameMenu(FMenuBuilder & InMenuBuilder,int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068429)

<a id="sym-1068444"></a>

## FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 30 · prototype

```
void FAnimTimelineTrack_MontagePanel::RefreshOutlinerWidget()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068426)

<a id="sym-1068445"></a>

## FAnimTimelineTrack_MontagePanel::OnSetSlotName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 32 · prototype

```
void FAnimTimelineTrack_MontagePanel::OnSetSlotName(FName InName,int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068430)

<a id="sym-1068446"></a>

## FAnimTimelineTrack_MontagePanel::IsSlotNameSet

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 34 · prototype

```
bool FAnimTimelineTrack_MontagePanel::IsSlotNameSet(FName InName,int32 InSlotIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068431)

<a id="sym-1068447"></a>

## FAnimTimelineTrack_MontagePanel::GetSlotWarningVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 36 · prototype

```
EVisibility FAnimTimelineTrack_MontagePanel::GetSlotWarningVisibility(int32 InSlotIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068432)

<a id="sym-1068448"></a>

## FAnimTimelineTrack_MontagePanel::GetSlotWarningText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 38 · prototype

```
FText FAnimTimelineTrack_MontagePanel::GetSlotWarningText(int32 InSlotIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068433)

<a id="sym-1068449"></a>

## FAnimTimelineTrack_MontagePanel::UpdateSlotGroupWarning

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_MontagePanel.h, строка 40 · prototype

```
void FAnimTimelineTrack_MontagePanel::UpdateSlotGroupWarning()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068434)

<a id="sym-1068450"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 18 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_Notifies)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068451"></a>

## FAnimTimelineTrack_Notifies::FAnimTimelineTrack_Notifies

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 20 · function

```
FAnimTimelineTrack_Notifies::FAnimTimelineTrack_Notifies(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 20–23

```
21 Инициализирует — : FAnimTimelineTrack(LOCTEXT("NotifiesRootTrackLabel", "Notifies"), LOCTEXT("NotifiesRootTrackToolTip", "Notifies and sync markers"), InModel)
22 Пустое тело функции.
```

<a id="sym-1068452"></a>

## FAnimTimelineTrack_Notifies::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 25 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Notifies::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 25–47

```
27 Объявляет — TSharedPtr<SBorder> OuterBorder;
28 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
29 Объявляет — TSharedRef<SWidget> OutlinerWidget = GenerateStandardOutlinerWidget(InRow, true, OuterBorder, InnerHorizontalBox);
31 Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
33 Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
34 Если (!(AnimMontage && AnimMontage->HasParentAsset()))
36   Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("AddTrackButtonText", "Track"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_Notifies::BuildNotifiesSubMenu), MakeAttributeSP(this, &FAnimTimelineTrack_Notifies::IsHovered)) ]
46 Возвращает OutlinerWidget
```

<a id="sym-1068453"></a>

## FAnimTimelineTrack_Notifies::BuildNotifiesSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 49 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_Notifies::BuildNotifiesSubMenu()
```

AST · строки 49–84

```
51 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
53 Вызывает MenuBuilder.BeginSection("Notifies", LOCTEXT("NotifiesMenuSection", "Notifies"))
55 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().AddNotifyTrack->GetLabel(), FAnimSequenceTimelineCommands::Get().AddNotifyTrack->GetDescription(), FAnimSequenceTimelineCommands::Get().AddNotifyTrack->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_Notifies::AddTrack) ) )
64 Вызывает MenuBuilder.EndSection()
66 Вызывает MenuBuilder.BeginSection("TimingPanelOptions", LOCTEXT("TimingPanelOptionsHeader", "Options"))
68 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleTimingNodes_Notifies", "Show Notify Timing Nodes"), LOCTEXT("ShowNotifyTimingNodes", "Show or hide the timing display for notifies in the notify panel"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(&StaticCastSharedRef<FAnimModel_AnimSequenceBase>(GetModel()).Get(), &FAnimModel_AnimSequenceBase::ToggleNotifiesTimingElementDisplayEnabled, ENotifyTimingElementType::QueuedNotify), FCanExecuteAction(), FIsActionChecked::CreateSP(&StaticCastSharedRef<FAnimModel_AnimSequenceBase>(GetModel()).Get(), &FAnimModel_AnimSequenceBase::IsNotifiesTimingElementDisplayEnabled, ENotifyTimingElementType::QueuedNotify) ), NAME_None, EUserInterfaceActionType::ToggleButton )
81 Вызывает MenuBuilder.EndSection()
83 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068454"></a>

## FAnimTimelineTrack_Notifies::AddTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 86 · function

```
void FAnimTimelineTrack_Notifies::AddTrack()
```

AST · строки 86–102

```
88 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
90 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNotifyTrack", "Add Notify Track"));
91 Вызывает AnimSequenceBase->Modify()
93 Объявляет — FAnimNotifyTrack NewItem;
94 Записывает в NewItem.TrackName значение GetNewTrackName(AnimSequenceBase)
95 Записывает в NewItem.TrackColor значение FLinearColor::White
97 Вызывает AnimSequenceBase->AnimNotifyTracks.Add(NewItem)
99 Вызывает NotifiesPanel.Pin()->RequestTrackRename(AnimSequenceBase->AnimNotifyTracks.Num() - 1)
101 Вызывает NotifiesPanel.Pin()->Update()
```

<a id="sym-1068455"></a>

## FAnimTimelineTrack_Notifies::GetNewTrackName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.cpp, строка 104 · function

```
FName FAnimTimelineTrack_Notifies::GetNewTrackName(UAnimSequenceBase * InAnimSequenceBase)
```

AST · строки 104–123

```
106 Объявляет — TArray<FName> TrackNames;
107 Вызывает TrackNames.Reserve(50)
109 Перебор — for (const FAnimNotifyTrack& Track : InAnimSequenceBase->AnimNotifyTracks)
111   Вызывает TrackNames.Add(Track.TrackName)
114 Объявляет — FName NameToTest;
115 Объявляет — int32 TrackIndex = 1;
117 Тело цикла — do
119   Записывает в NameToTest значение *FString::FromInt(TrackIndex++)
117 Условие продолжения — (TrackNames.Contains(NameToTest))
122 Возвращает NameToTest
```

<a id="sym-1068456"></a>

## FAnimTimelineTrack_Notifies::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 12 · prototype

```
FAnimTimelineTrack_Notifies::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_Notifies,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068457"></a>

## FAnimTimelineTrack_Notifies::FAnimTimelineTrack_Notifies

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 15 · prototype

```
FAnimTimelineTrack_Notifies::FAnimTimelineTrack_Notifies(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068451)

<a id="sym-1068458"></a>

## FAnimTimelineTrack_Notifies::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 18 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Notifies::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068452)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068459"></a>

## FAnimTimelineTrack_Notifies::GetNewTrackName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 21 · prototype

```
FName FAnimTimelineTrack_Notifies::GetNewTrackName(UAnimSequenceBase * InAnimSequenceBase)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068455)

Комментарий исходника

```
Get a new, unused track name using the specified anim sequence
```

<a id="sym-1068460"></a>

## FAnimTimelineTrack_Notifies::SetAnimNotifyPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 23 · function

```
void FAnimTimelineTrack_Notifies::SetAnimNotifyPanel(const TSharedRef<FAnimTimelineTrack_NotifiesPanel> & InNotifiesPanel)
```

Выполняет присваивание NotifiesPanel из InNotifiesPanel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в NotifiesPanel значение InNotifiesPanel
```

<a id="sym-1068461"></a>

## FAnimTimelineTrack_Notifies::OnGetTimingNodeVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 26 · prototype

```
EVisibility FAnimTimelineTrack_Notifies::OnGetTimingNodeVisibility(ENotifyTimingElementType::Type InType) const
```

Комментарий исходника

```
Controls timing visibility for notify tracks
```

<a id="sym-1068462"></a>

## FAnimTimelineTrack_Notifies::BuildNotifiesSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 30 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_Notifies::BuildNotifiesSubMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068453)

Комментарий исходника

```
Populate the track menu
```

<a id="sym-1068463"></a>

## FAnimTimelineTrack_Notifies::AddTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_Notifies.h, строка 33 · prototype

```
void FAnimTimelineTrack_Notifies::AddTrack()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068454)

Комментарий исходника

```
Add a new track
```

<a id="sym-1068464"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 23 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_NotifiesPanel)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068465"></a>

## FAnimTimelineTrack_NotifiesPanel::FAnimTimelineTrack_NotifiesPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 25 · function

```
FAnimTimelineTrack_NotifiesPanel::FAnimTimelineTrack_NotifiesPanel(const TSharedRef<FAnimModel> & InModel)
```

AST · строки 25–30

```
26 Инициализирует — : FAnimTimelineTrack(FText::GetEmpty(), FText::GetEmpty(), InModel) , PendingRenameTrackIndex(INDEX_NONE)
29 Вызывает SetHeight((float)InModel->GetAnimSequenceBase()->AnimNotifyTracks.Num() * NotificationTrackHeight)
```

<a id="sym-1068466"></a>

## FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 32 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForTimeline()
```

AST · строки 32–39

```
34 Вызывает GetAnimNotifyPanel()
36 Вызывает AnimNotifyPanel->Update()
38 Возвращает AnimNotifyPanel.ToSharedRef()
```

<a id="sym-1068467"></a>

## FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 41 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 41–54

```
43 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .ToolTipText(this, &FAnimTimelineTrack::GetToolTipText) +SHorizontalBox::Slot() [ SAssignNew(OutlinerWidget, SVerticalBox) ];
51 Вызывает RefreshOutlinerWidget()
53 Возвращает Widget
```

<a id="sym-1068468"></a>

## FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 56 · function

```
void FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget()
```

AST · строки 56–118

```
58 Вызывает OutlinerWidget->ClearChildren()
60 Объявляет — int32 TrackIndex = 0;
61 Объявляет — UAnimSequenceBase* AnimSequence = GetModel()->GetAnimSequenceBase();
62 Перебор — for(FAnimNotifyTrack& AnimNotifyTrack : AnimSequence->AnimNotifyTracks)
64   Объявляет — TSharedPtr<SBox> SlotBox;
65   Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineEditableTextBlock;
67   Операция — OutlinerWidget->AddSlot() .AutoHeight() [ SAssignNew(SlotBox, SBox) .HeightOverride(NotificationTrackHeight) ]
74   Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
76   Вызывает SlotBox->SetContent( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Sequencer.Section.BackgroundTint")) .BorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.ItemColor")) [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(30.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([TrackIndex, AnimSequence](){ return AnimSequence->AnimNotifyTracks.IsValidIndex(TrackIndex) ? FText::FromName(AnimSequence->AnimNotifyTracks[TrackIndex].TrackName) : FText::GetEmpty(); }) .IsSelected(FIsSelected::CreateLambda([](){ return true; })) .OnTextCommitted(this, &FAnimTimelineTrack_NotifiesPanel::OnCommitTrackName, TrackIndex) ] ] )
97   Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
98   Если (!(AnimMontage && AnimMontage->HasParentAsset()))
100     Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("AddTrackButtonText", "Track"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_NotifiesPanel::BuildNotifiesPanelSubMenu, TrackIndex), MakeAttributeSP(SlotBox.Get(), &SWidget::IsHovered)) ]
110   Если (PendingRenameTrackIndex == TrackIndex)
112     Объявляет — TWeakPtr<SInlineEditableTextBlock> WeakInlineEditableTextBlock = InlineEditableTextBlock;
113     Вызывает InlineEditableTextBlock->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &FAnimTimelineTrack_NotifiesPanel::HandlePendingRenameTimer, WeakInlineEditableTextBlock))
116   Операция — TrackIndex++
```

<a id="sym-1068469"></a>

## FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget::__anon385149a90102

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 89 · function

```
FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget::__anon385149a90102()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [TrackIndex, AnimSequence]
89 Возвращает AnimSequence->AnimNotifyTracks.IsValidIndex(TrackIndex) ? FText::FromName(AnimSequence->AnimNotifyTracks[TrackIndex].TrackName) : FText::GetEmpty()
```

<a id="sym-1068470"></a>

## FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget::__anon385149a90202

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 90 · function

```
FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget::__anon385149a90202()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает true
```

<a id="sym-1068471"></a>

## FAnimTimelineTrack_NotifiesPanel::HandlePendingRenameTimer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 120 · function

```
EActiveTimerReturnType FAnimTimelineTrack_NotifiesPanel::HandlePendingRenameTimer(double InCurrentTime,float InDeltaTime,TWeakPtr<SInlineEditableTextBlock> InInlineEditableTextBlock)
```

AST · строки 120–130

```
122 Если (InInlineEditableTextBlock.IsValid())
124   Вызывает InInlineEditableTextBlock.Pin()->EnterEditingMode()
127 Записывает в PendingRenameTrackIndex значение INDEX_NONE
129 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1068472"></a>

## FAnimTimelineTrack_NotifiesPanel::BuildNotifiesPanelSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 132 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::BuildNotifiesPanelSubMenu(int32 InTrackIndex)
```

AST · строки 132–164

```
134 Объявляет — UAnimSequenceBase* AnimSequence = GetModel()->GetAnimSequenceBase();
136 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
138 Вызывает MenuBuilder.BeginSection("NotifyTrack", LOCTEXT("NotifyTrackMenuSection", "Notify Track"))
140 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().InsertNotifyTrack->GetLabel(), FAnimSequenceTimelineCommands::Get().InsertNotifyTrack->GetDescription(), FAnimSequenceTimelineCommands::Get().InsertNotifyTrack->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_NotifiesPanel::InsertTrack, InTrackIndex) ) )
149 Если (AnimSequence->AnimNotifyTracks.Num() > 1)
151   Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().RemoveNotifyTrack->GetLabel(), FAnimSequenceTimelineCommands::Get().RemoveNotifyTrack->GetDescription(), FAnimSequenceTimelineCommands::Get().RemoveNotifyTrack->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_NotifiesPanel::RemoveTrack, InTrackIndex) ) )
161 Вызывает MenuBuilder.EndSection()
163 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068473"></a>

## FAnimTimelineTrack_NotifiesPanel::InsertTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 166 · function

```
void FAnimTimelineTrack_NotifiesPanel::InsertTrack(int32 InTrackIndexToInsert)
```

AST · строки 166–203

```
168 Объявляет — UAnimSequenceBase* AnimSequence = GetModel()->GetAnimSequenceBase();
170 Объявляет — FScopedTransaction Transaction(LOCTEXT("InsertNotifyTrack", "Insert Notify Track"));
171 Вызывает AnimSequence->Modify()
174 Цикл — for (int32 TrackIndex = InTrackIndexToInsert; TrackIndex < AnimSequence->AnimNotifyTracks.Num(); ++TrackIndex)
176   Объявляет — FAnimNotifyTrack& Track = AnimSequence->AnimNotifyTracks[TrackIndex];
178   Объявляет — const int32 NewTrackIndex = TrackIndex + 1;
180   Перебор — for (FAnimNotifyEvent* Notify : Track.Notifies)
183     Записывает в Notify->TrackIndex значение NewTrackIndex
186   Перебор — for (FAnimSyncMarker* SyncMarker : Track.SyncMarkers)
189     Записывает в SyncMarker->TrackIndex значение NewTrackIndex
193 Объявляет — FAnimNotifyTrack NewItem;
194 Записывает в NewItem.TrackName значение FAnimTimelineTrack_Notifies::GetNewTrackName(AnimSequence)
195 Записывает в NewItem.TrackColor значение FLinearColor::White
197 Вызывает AnimSequence->AnimNotifyTracks.Insert(NewItem, InTrackIndexToInsert)
200 Записывает в PendingRenameTrackIndex значение InTrackIndexToInsert
202 Вызывает Update()
```

<a id="sym-1068474"></a>

## FAnimTimelineTrack_NotifiesPanel::RemoveTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 205 · function

```
void FAnimTimelineTrack_NotifiesPanel::RemoveTrack(int32 InTrackIndexToRemove)
```

AST · строки 205–237

```
207 Объявляет — UAnimSequenceBase* AnimSequence = GetModel()->GetAnimSequenceBase();
209 Если (AnimSequence->AnimNotifyTracks.IsValidIndex(InTrackIndexToRemove))
211   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNotifyTrack", "Remove Notify Track"));
212   Вызывает AnimSequence->Modify()
215   Цикл — for (int32 TrackIndex = InTrackIndexToRemove; TrackIndex < AnimSequence->AnimNotifyTracks.Num(); ++TrackIndex)
217     Объявляет — FAnimNotifyTrack& Track = AnimSequence->AnimNotifyTracks[TrackIndex];
218     Объявляет — const int32 NewTrackIndex = FMath::Max(0, TrackIndex - 1);
220     Перебор — for (FAnimNotifyEvent* Notify : Track.Notifies)
223       Записывает в Notify->TrackIndex значение NewTrackIndex
226     Перебор — for (FAnimSyncMarker* SyncMarker : Track.SyncMarkers)
229       Записывает в SyncMarker->TrackIndex значение NewTrackIndex
233   Вызывает AnimSequence->AnimNotifyTracks.RemoveAt(InTrackIndexToRemove)
235   Вызывает Update()
```

<a id="sym-1068475"></a>

## FAnimTimelineTrack_NotifiesPanel::Update

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 239 · function

```
void FAnimTimelineTrack_NotifiesPanel::Update()
```

AST · строки 239–247

```
241 Вызывает SetHeight((float)GetModel()->GetAnimSequenceBase()->AnimNotifyTracks.Num() * NotificationTrackHeight)
242 Вызывает RefreshOutlinerWidget()
243 Если (AnimNotifyPanel.IsValid())
245   Вызывает AnimNotifyPanel->Update()
```

<a id="sym-1068476"></a>

## FAnimTimelineTrack_NotifiesPanel::HandleNotifyChanged

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 249 · function

```
void FAnimTimelineTrack_NotifiesPanel::HandleNotifyChanged()
```

AST · строки 249–253

```
251 Вызывает SetHeight((float)GetModel()->GetAnimSequenceBase()->AnimNotifyTracks.Num() * NotificationTrackHeight)
252 Вызывает RefreshOutlinerWidget()
```

<a id="sym-1068477"></a>

## FAnimTimelineTrack_NotifiesPanel::OnCommitTrackName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 255 · function

```
void FAnimTimelineTrack_NotifiesPanel::OnCommitTrackName(const FText & InText,ETextCommit::Type CommitInfo,int32 TrackIndexToName)
```

AST · строки 255–266

```
257 Объявляет — UAnimSequenceBase* AnimSequence = GetModel()->GetAnimSequenceBase();
258 Если (AnimSequence->AnimNotifyTracks.IsValidIndex(TrackIndexToName))
260   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RenameNotifyTrack", "Rename Notify Track to '{0}'"), InText));
261   Вызывает AnimSequence->Modify()
263   Объявляет — FText TrimText = FText::TrimPrecedingAndTrailing(InText);
264   Записывает в AnimSequence->AnimNotifyTracks[TrackIndexToName].TrackName значение FName(*TrimText.ToString())
```

<a id="sym-1068478"></a>

## FAnimTimelineTrack_NotifiesPanel::OnGetTimingNodeVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 268 · function

```
EVisibility FAnimTimelineTrack_NotifiesPanel::OnGetTimingNodeVisibility(ENotifyTimingElementType::Type ElementType) const
```

AST · строки 268–271

```
270 Возвращает StaticCastSharedRef<FAnimModel_AnimSequenceBase>(GetModel())->IsNotifiesTimingElementDisplayEnabled(ElementType) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1068479"></a>

## FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 273 · function

```
TSharedRef<SAnimNotifyPanel> FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel()
```

AST · строки 273–346

```
275 Если (!AnimNotifyPanel.IsValid())
277   Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(GetModel()->GetAnimSequenceBase());
278   Объявляет — bool bChildAnimMontage = AnimMontage && AnimMontage->HasParentAsset();
280   Записывает в AnimNotifyPanel значение SNew(SAnimNotifyPanel, GetModel()) .IsEnabled(!bChildAnimMontage) .Sequence(GetModel()->GetAnimSequenceBase()) .InputMin(this, &FAnimTimelineTrack_NotifiesPanel::GetMinInput) .InputMax(this, &FAnimTimelineTrack_NotifiesPanel::GetMaxInput) .ViewInputMin(this, &FAnimTimelineTrack_NotifiesPanel::GetViewMinInput) .ViewInputMax(this, &FAnimTimelineTrack_NotifiesPanel::GetViewMaxInput) .OnGetScrubValue(this, &FAnimTimelineTrack_NotifiesPanel::GetScrubValue) .OnSelectionChanged(this, &FAnimTimelineTrack_NotifiesPanel::SelectObjects) .OnSetInputViewRange(this, &FAnimTimelineTrack_NotifiesPanel::OnSetInputViewRange) .OnInvokeTab(GetModel()->OnInvokeTab) .OnSnapPosition(&GetModel().Get(), &FAnimModel::Snap) .OnGetTimingNodeVisibility(this, &FAnimTimelineTrack_NotifiesPanel::OnGetTimingNodeVisibility) .OnNotifiesChanged_Lambda([this]() { Update(); GetModel()->OnTracksChanged().Broadcast(); if (StatusBarMessageHandle.IsValid()) { if(UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>()) { StatusBarSubsystem->PopStatusBarMessage(AnimationEditorStatusBarName, StatusBarMessageHandle); StatusBarMessageHandle.Reset(); } } }) .OnNotifyStateHandleBeingDragged_Lambda([this](TSharedPtr<SAnimNotifyNode> NotifyNode, const FPointerEvent& Event, ENotifyStateHandleHit::Type Handle, float Time) { if (Event.IsShiftDown()) { const FFrameTime FrameTime = FFrameTime::FromDecimal(Time * (double)GetModel()->GetTickResolution()); GetModel()->SetScrubPosition(FrameTime); } if (!StatusBarMessageHandle.IsValid()) { if (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>()) { StatusBarMessageHandle = StatusBarSubsystem->PushStatusBarMessage(AnimationEditorStatusBarName, LOCTEXT("AutoscrubNotifyStateHandle", "Hold SHIFT while dragging a notify state Begin or End handle to auto scrub the timeline.")); } } }) .OnNotifyNodesBeingDragged_Lambda([this](const TArray<TSharedPtr<SAnimNotifyNode>>& NotifyNodes, const class FDragDropEvent& Event, float DragXPosition, float DragTime) { if (Event.IsShiftDown()) { const FFrameTime FrameTime = FFrameTime::FromDecimal(DragTime * (double)GetModel()->GetTickResolution()); GetModel()->SetScrubPosition(FrameTime); } if (!StatusBarMessageHandle.IsValid()) { if (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>()) { StatusBarMessageHandle = StatusBarSubsystem->PushStatusBarMessage(AnimationEditorStatusBarName, LOCTEXT("AutoscrubNotify", "Hold SHIFT while dragging a notify to auto scrub the timeline.")); } } })
342   Вызывает GetModel()->GetAnimSequenceBase()->RegisterOnNotifyChanged(UAnimSequenceBase::FOnNotifyChanged::CreateSP(this, &FAnimTimelineTrack_NotifiesPanel::HandleNotifyChanged))
345 Возвращает AnimNotifyPanel.ToSharedRef()
```

<a id="sym-1068480"></a>

## FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90302

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 294 · function

```
FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90302()
```

Лямбда AST · строки 294–306

```
293 Захват лямбды — [this]
295 Вызывает Update()
296 Вызывает GetModel()->OnTracksChanged().Broadcast()
298 Если (StatusBarMessageHandle.IsValid())
300   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
302     Вызывает StatusBarSubsystem->PopStatusBarMessage(AnimationEditorStatusBarName, StatusBarMessageHandle)
303     Вызывает StatusBarMessageHandle.Reset()
```

<a id="sym-1068481"></a>

## FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90402

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 308 · function

```
FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90402(TSharedPtr<SAnimNotifyNode> NotifyNode, const FPointerEvent& Event, ENotifyStateHandleHit::Type Handle, float Time)
```

Лямбда AST · строки 308–323

```
307 Захват лямбды — [this]
309 Если (Event.IsShiftDown())
311   Объявляет — const FFrameTime FrameTime = FFrameTime::FromDecimal(Time * (double)GetModel()->GetTickResolution());
312   Вызывает GetModel()->SetScrubPosition(FrameTime)
315 Если (!StatusBarMessageHandle.IsValid())
317   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
319     Записывает в StatusBarMessageHandle значение StatusBarSubsystem->PushStatusBarMessage(AnimationEditorStatusBarName, LOCTEXT("AutoscrubNotifyStateHandle", "Hold SHIFT while dragging a notify state Begin or End handle to auto scrub the timeline."))
```

<a id="sym-1068482"></a>

## FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90502

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.cpp, строка 325 · function

```
FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel::__anon385149a90502(const TArray<TSharedPtr<SAnimNotifyNode>>& NotifyNodes, const class FDragDropEvent& Event, float DragXPosition, float DragTime)
```

Лямбда AST · строки 325–340

```
324 Захват лямбды — [this]
326 Если (Event.IsShiftDown())
328   Объявляет — const FFrameTime FrameTime = FFrameTime::FromDecimal(DragTime * (double)GetModel()->GetTickResolution());
329   Вызывает GetModel()->SetScrubPosition(FrameTime)
332 Если (!StatusBarMessageHandle.IsValid())
334   Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
336     Записывает в StatusBarMessageHandle значение StatusBarSubsystem->PushStatusBarMessage(AnimationEditorStatusBarName, LOCTEXT("AutoscrubNotify", "Hold SHIFT while dragging a notify to auto scrub the timeline."))
```

<a id="sym-1068483"></a>

## FAnimTimelineTrack_NotifiesPanel::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 16 · prototype

```
FAnimTimelineTrack_NotifiesPanel::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_NotifiesPanel,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068484"></a>

## FAnimTimelineTrack_NotifiesPanel::FAnimTimelineTrack_NotifiesPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 22 · prototype

```
FAnimTimelineTrack_NotifiesPanel::FAnimTimelineTrack_NotifiesPanel(const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068465)

<a id="sym-1068485"></a>

## FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 25 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068466)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068486"></a>

## FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 26 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068467)

<a id="sym-1068487"></a>

## FAnimTimelineTrack_NotifiesPanel::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 27 · function

```
bool FAnimTimelineTrack_NotifiesPanel::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1068488"></a>

## FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 29 · prototype

```
TSharedRef<SAnimNotifyPanel> FAnimTimelineTrack_NotifiesPanel::GetAnimNotifyPanel()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068479)

<a id="sym-1068489"></a>

## FAnimTimelineTrack_NotifiesPanel::Update

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 31 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::Update()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068475)

<a id="sym-1068490"></a>

## FAnimTimelineTrack_NotifiesPanel::RequestTrackRename

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 34 · function

```
void FAnimTimelineTrack_NotifiesPanel::RequestTrackRename(int32 InTrackIndex)
```

Выполняет присваивание PendingRenameTrackIndex из InTrackIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в PendingRenameTrackIndex значение InTrackIndex
```

<a id="sym-1068491"></a>

## FAnimTimelineTrack_NotifiesPanel::BuildNotifiesPanelSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_NotifiesPanel::BuildNotifiesPanelSubMenu(int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068472)

<a id="sym-1068492"></a>

## FAnimTimelineTrack_NotifiesPanel::InsertTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 38 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::InsertTrack(int32 InTrackIndexToInsert)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068473)

<a id="sym-1068493"></a>

## FAnimTimelineTrack_NotifiesPanel::RemoveTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 39 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::RemoveTrack(int32 InTrackIndexToRemove)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068474)

<a id="sym-1068494"></a>

## FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 40 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::RefreshOutlinerWidget()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068468)

<a id="sym-1068495"></a>

## FAnimTimelineTrack_NotifiesPanel::OnCommitTrackName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 41 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::OnCommitTrackName(const FText & InText,ETextCommit::Type CommitInfo,int32 TrackIndexToName)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068477)

<a id="sym-1068496"></a>

## FAnimTimelineTrack_NotifiesPanel::OnGetTimingNodeVisibility

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 42 · prototype

```
EVisibility FAnimTimelineTrack_NotifiesPanel::OnGetTimingNodeVisibility(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068478)

<a id="sym-1068497"></a>

## FAnimTimelineTrack_NotifiesPanel::HandlePendingRenameTimer

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 43 · prototype

```
EActiveTimerReturnType FAnimTimelineTrack_NotifiesPanel::HandlePendingRenameTimer(double InCurrentTime,float InDeltaTime,TWeakPtr<SInlineEditableTextBlock> InInlineEditableTextBlock)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068471)

<a id="sym-1068498"></a>

## FAnimTimelineTrack_NotifiesPanel::HandleNotifyChanged

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_NotifiesPanel.h, строка 44 · prototype

```
void FAnimTimelineTrack_NotifiesPanel::HandleNotifyChanged()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068476)

<a id="sym-1068499"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.cpp, строка 9 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_PerBoneAttributes)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068500"></a>

## FAnimTimelineTrack_PerBoneAttributes::FAnimTimelineTrack_PerBoneAttributes

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.cpp, строка 11 · function

```
FAnimTimelineTrack_PerBoneAttributes::FAnimTimelineTrack_PerBoneAttributes(const FName & InBoneName,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 11–14

```
12 Инициализирует — : FAnimTimelineTrack(LOCTEXT("BoneAttributesTrackLabel", "Bone Attributes"), LOCTEXT("BoneAttributesToolTip", "Contained Attributes for specific Bone"), InModel), BoneName(InBoneName)
13 Пустое тело функции.
```

<a id="sym-1068501"></a>

## FAnimTimelineTrack_PerBoneAttributes::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.cpp, строка 16 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_PerBoneAttributes::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 16–37

```
18 Объявляет — TSharedPtr<SBorder> OuterBorder;
19 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
20 Записывает в OutlinerWidget значение GenerateStandardOutlinerWidget(InRow, false, OuterBorder, InnerHorizontalBox)
22 Вызывает OuterBorder->SetBorderBackgroundColor(FAppStyle::GetColor("AnimTimeline.Outliner.HeaderColor"))
24 Операция — InnerHorizontalBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2.0f, 1.0f) .AutoWidth() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimTimeline.Outliner.Label")) .Text(this, &FAnimTimelineTrack_PerBoneAttributes::GetLabel) .HighlightText(InRow->GetHighlightText()) ]
36 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068502"></a>

## FAnimTimelineTrack_PerBoneAttributes::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.cpp, строка 39 · function

```
FText FAnimTimelineTrack_PerBoneAttributes::GetLabel() const
```

Возвращает результат FText::FromName с аргументами BoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FText::FromName(BoneName)
```

<a id="sym-1068503"></a>

## FAnimTimelineTrack_PerBoneAttributes::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.cpp, строка 44 · function

```
FText FAnimTimelineTrack_PerBoneAttributes::GetToolTipText() const
```

AST · строки 44–47

```
46 Возвращает FText::Format(LOCTEXT("BoneAttributesTooltipFormat", "Attributes for Bone: {0}\nNumber of Attributes: {1}"), FText::FromName(BoneName), FText::AsNumber(Children.Num()))
```

<a id="sym-1068504"></a>

## FAnimTimelineTrack_PerBoneAttributes::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.h, строка 10 · prototype

```
FAnimTimelineTrack_PerBoneAttributes::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_PerBoneAttributes,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068505"></a>

## FAnimTimelineTrack_PerBoneAttributes::FAnimTimelineTrack_PerBoneAttributes

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.h, строка 13 · prototype

```
FAnimTimelineTrack_PerBoneAttributes::FAnimTimelineTrack_PerBoneAttributes(const FName & InBoneName,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068500)

<a id="sym-1068506"></a>

## FAnimTimelineTrack_PerBoneAttributes::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.h, строка 16 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_PerBoneAttributes::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068501)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068507"></a>

## FAnimTimelineTrack_PerBoneAttributes::GetLabel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.h, строка 17 · prototype

```
FText FAnimTimelineTrack_PerBoneAttributes::GetLabel() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068502)

<a id="sym-1068508"></a>

## FAnimTimelineTrack_PerBoneAttributes::GetToolTipText

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_PerBoneAttributes.h, строка 18 · prototype

```
FText FAnimTimelineTrack_PerBoneAttributes::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068503)

<a id="sym-1068509"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.cpp, строка 12 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_TimingPanel)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068510"></a>

## FAnimTimelineTrack_TimingPanel::FAnimTimelineTrack_TimingPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.cpp, строка 14 · function

```
FAnimTimelineTrack_TimingPanel::FAnimTimelineTrack_TimingPanel(const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

AST · строки 14–18

```
15 Инициализирует — : FAnimTimelineTrack(LOCTEXT("TimingLabel", "Timing"), LOCTEXT("TimingTooltip", "The timing of the various elements in this sequence"), InModel)
17 Вызывает SetHeight(24.0f)
```

<a id="sym-1068511"></a>

## FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.cpp, строка 20 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForTimeline()
```

AST · строки 20–33

```
22 Объявляет — UAnimMontage* Montage = CastChecked<UAnimMontage>(GetModel()->GetAnimSequenceBase());
23 Объявляет — bool bIsChildAnimMontage = Montage && Montage->HasParentAsset();
25 Возвращает SAssignNew(AnimTimingPanel, SAnimTimingPanel, StaticCastSharedRef<FAnimModel_AnimMontage>(GetModel())) .IsEnabled(!bIsChildAnimMontage) .InSequence(GetModel()->GetAnimSequenceBase()) .InputMin(this, &FAnimTimelineTrack_TimingPanel::GetMinInput) .InputMax(this, &FAnimTimelineTrack_TimingPanel::GetMaxInput) .ViewInputMin(this, &FAnimTimelineTrack_TimingPanel::GetViewMinInput) .ViewInputMax(this, &FAnimTimelineTrack_TimingPanel::GetViewMaxInput) .OnSetInputViewRange(this, &FAnimTimelineTrack_TimingPanel::OnSetInputViewRange)
```

<a id="sym-1068512"></a>

## FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.cpp, строка 35 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

AST · строки 35–51

```
37 Объявляет — TSharedPtr<SBorder> OuterBorder;
38 Объявляет — TSharedPtr<SHorizontalBox> InnerHorizontalBox;
39 Объявляет — TSharedPtr<SWidget> OutlinerWidget = GenerateStandardOutlinerWidget(InRow, true, OuterBorder, InnerHorizontalBox);
41 Операция — InnerHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutlinerRightPadding, 1.0f) [ PersonaUtils::MakeTrackButton(LOCTEXT("EditCurvesButtonText", "Timing"), FOnGetContent::CreateSP(this, &FAnimTimelineTrack_TimingPanel::BuildTimingSubMenu), MakeAttributeSP(this, &FAnimTimelineTrack_TimingPanel::IsHovered)) ]
50 Возвращает OutlinerWidget.ToSharedRef()
```

<a id="sym-1068513"></a>

## FAnimTimelineTrack_TimingPanel::BuildTimingSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.cpp, строка 53 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::BuildTimingSubMenu()
```

AST · строки 53–88

```
55 Объявляет — FMenuBuilder Builder(true, nullptr);
57 Вызывает Builder.BeginSection("TimingPanelOptions", LOCTEXT("TimingPanelOptionsHeader", "Options"))
59 Вызывает Builder.AddMenuEntry( LOCTEXT("ToggleTimingNodes_Sections", "Show Section Timing Nodes"), LOCTEXT("ShowSectionTimingNodes", "Show or hide the timing display for sections"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AnimTimingPanel.Get(), &SAnimTimingPanel::OnElementDisplayEnabledChanged, ENotifyTimingElementType::Section), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimTimingPanel.Get(), &SAnimTimingPanel::IsElementDisplayEnabled, ENotifyTimingElementType::Section) ), NAME_None, EUserInterfaceActionType::ToggleButton )
72 Вызывает Builder.AddMenuEntry( LOCTEXT("ToggleTimingNodes_Notifies", "Show Notify Timing Nodes"), LOCTEXT("ShowNotifyTimingNodes", "Show or hide the timing display for notifies"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(AnimTimingPanel.Get(), &SAnimTimingPanel::OnElementDisplayEnabledChanged, ENotifyTimingElementType::QueuedNotify), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimTimingPanel.Get(), &SAnimTimingPanel::IsElementDisplayEnabled, ENotifyTimingElementType::QueuedNotify) ), NAME_None, EUserInterfaceActionType::ToggleButton )
85 Вызывает Builder.EndSection()
87 Возвращает Builder.MakeWidget()
```

<a id="sym-1068514"></a>

## FAnimTimelineTrack_TimingPanel::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 14 · prototype

```
FAnimTimelineTrack_TimingPanel::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_TimingPanel,FAnimTimelineTrack)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068515"></a>

## FAnimTimelineTrack_TimingPanel::FAnimTimelineTrack_TimingPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 17 · prototype

```
FAnimTimelineTrack_TimingPanel::FAnimTimelineTrack_TimingPanel(const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068510)

<a id="sym-1068516"></a>

## FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForTimeline

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 20 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForTimeline()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068511)

Комментарий исходника

```
FAnimTimelineTrack interface
```

<a id="sym-1068517"></a>

## FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForOutliner

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::GenerateContainerWidgetForOutliner(const TSharedRef<SAnimOutlinerItem> & InRow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068512)

<a id="sym-1068518"></a>

## FAnimTimelineTrack_TimingPanel::SupportsFiltering

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 22 · function

```
bool FAnimTimelineTrack_TimingPanel::SupportsFiltering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1068519"></a>

## FAnimTimelineTrack_TimingPanel::GetAnimTimingPanel

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 24 · function

```
TSharedPtr<SAnimTimingPanel> FAnimTimelineTrack_TimingPanel::GetAnimTimingPanel()
```

AST · строки 24–24

```
24 Возвращает AnimTimingPanel
```

<a id="sym-1068520"></a>

## FAnimTimelineTrack_TimingPanel::BuildTimingSubMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TimingPanel.h, строка 27 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_TimingPanel::BuildTimingSubMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068513)

<a id="sym-1068521"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 19 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_TransformCurve)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068522"></a>

## FAnimTimelineTrack_TransformCurve::FAnimTimelineTrack_TransformCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 21 · function

```
FAnimTimelineTrack_TransformCurve::FAnimTimelineTrack_TransformCurve(const FTransformCurve * InCurve,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 21–36

```
22 Инициализирует — : FAnimTimelineTrack_Curve(FText::FromName(InCurve->GetName()), FText::FromName(InCurve->GetName()), InCurve->GetColor(), InCurve->GetColor(), InModel) , TransformCurve(InCurve) , CurveName(InCurve->GetName()) , CurveId(InCurve->GetName(), ERawCurveTrackTypes::RCT_Transform)
27 Вызывает Curves.Add(&InCurve->TranslationCurve.FloatCurves[0])
28 Вызывает Curves.Add(&InCurve->TranslationCurve.FloatCurves[1])
29 Вызывает Curves.Add(&InCurve->TranslationCurve.FloatCurves[2])
30 Вызывает Curves.Add(&InCurve->RotationCurve.FloatCurves[0])
31 Вызывает Curves.Add(&InCurve->RotationCurve.FloatCurves[1])
32 Вызывает Curves.Add(&InCurve->RotationCurve.FloatCurves[2])
33 Вызывает Curves.Add(&InCurve->ScaleCurve.FloatCurves[0])
34 Вызывает Curves.Add(&InCurve->ScaleCurve.FloatCurves[1])
35 Вызывает Curves.Add(&InCurve->ScaleCurve.FloatCurves[2])
```

<a id="sym-1068523"></a>

## FAnimTimelineTrack_TransformCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 38 · function

```
FLinearColor FAnimTimelineTrack_TransformCurve::GetCurveColor(int32 InCurveIndex) const
```

AST · строки 38–48

```
40 Объявляет — static const FLinearColor Colors[3] = { FLinearColor::Red, FLinearColor::Green, FLinearColor::Blue, };
47 Возвращает Colors[InCurveIndex % 3]
```

<a id="sym-1068524"></a>

## FAnimTimelineTrack_TransformCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 50 · function

```
FText FAnimTimelineTrack_TransformCurve::GetFullCurveName(int32 InCurveIndex) const
```

AST · строки 50–68

```
52 Вызывает check(InCurveIndex >= 0 && InCurveIndex < 9)
54 Объявляет — static const FText TrackNames[9] = { LOCTEXT("TranslationXTrackName", "Translation.X"), LOCTEXT("TranslationYTrackName", "Translation.Y"), LOCTEXT("TranslationZTrackName", "Translation.Z"), LOCTEXT("RotationRollTrackName", "Rotation.Roll"), LOCTEXT("RotationPitchTrackName", "Rotation.Pitch"), LOCTEXT("RotationYawTrackName", "Rotation.Yaw"), LOCTEXT("ScaleXTrackName", "Scale.X"), LOCTEXT("ScaleYTrackName", "Scale.Y"), LOCTEXT("ScaleZTrackName", "Scale.Z"), };
67 Возвращает FText::Format(LOCTEXT("TransformVectorFormat", "{0}.{1}"), FullCurveName, TrackNames[InCurveIndex])
```

<a id="sym-1068525"></a>

## FAnimTimelineTrack_TransformCurve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 70 · function

```
void FAnimTimelineTrack_TransformCurve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

AST с фрагментами · строки 70–92

```
72 Вызывает check(InOutClipboard != nullptr)
74 Объявляет — UTransformCurveCopyObject * CopyableCurve = UAnimCurveBaseCopyObject::Create<UTransformCurveCopyObject>();
77 Вызывает CopyableCurve->Curve.SetName(TransformCurve->GetName())
78 Вызывает CopyableCurve->Curve.SetCurveTypeFlags(TransformCurve->GetCurveTypeFlags())
79 Вызывает CopyableCurve->Curve.CopyCurve(*TransformCurve)
80 Записывает в CopyableCurve->Curve.Comment значение TransformCurve->Comment
83 Записывает в CopyableCurve->CurveName значение CurveName
84 Записывает в CopyableCurve->CurveType значение ERawCurveTrackTypes::RCT_Transform
85 Записывает в CopyableCurve->Channel значение CurveId.Channel
86 Записывает в CopyableCurve->Axis значение CurveId.Axis
89 Записывает в CopyableCurve->OriginName значение GetModel()->GetAnimSequenceBase()->GetFName()
91 Вызывает InOutClipboard->Curves.Add(CopyableCurve)
```

<a id="sym-1068526"></a>

## FAnimTimelineTrack_TransformCurve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 94 · function

```
TSharedRef<SWidget> FAnimTimelineTrack_TransformCurve::BuildCurveTrackMenu()
```

AST · строки 94–127

```
96 Объявляет — FMenuBuilder MenuBuilder(true, GetModel()->GetCommandList());
98 Вызывает MenuBuilder.BeginSection("Curve", LOCTEXT("CurveMenuSection", "Curve"))
100 Вызывает MenuBuilder.AddMenuEntry( FAnimSequenceTimelineCommands::Get().EditCurve->GetLabel(), FAnimSequenceTimelineCommands::Get().EditCurve->GetDescription(), FAnimSequenceTimelineCommands::Get().EditCurve->GetIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_TransformCurve::HendleEditCurve)))
106 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveTrack", "Remove Track"), LOCTEXT("RemoveTrackTooltip", "Remove this track"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAnimTimelineTrack_TransformCurve::DeleteTrack)))
112 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TrackEnabled", "Enabled"), LOCTEXT("TrackEnabledTooltip", "Enable/disable this track"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAnimTimelineTrack_TransformCurve::ToggleEnabled), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FAnimTimelineTrack_TransformCurve::IsEnabled)), NAME_None, EUserInterfaceActionType::ToggleButton )
124 Вызывает MenuBuilder.EndSection()
126 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1068527"></a>

## FAnimTimelineTrack_TransformCurve::DeleteTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 129 · function

```
void FAnimTimelineTrack_TransformCurve::DeleteTrack()
```

AST · строки 129–146

```
131 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
132 Объявляет — TSharedRef<FAnimModel_AnimSequenceBase> BaseModel = StaticCastSharedRef<FAnimModel_AnimSequenceBase>(GetModel());
134 Если (AnimSequenceBase->GetDataModel()->FindTransformCurve(CurveId))
136   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimCurve_DeleteTrack", "Delete Curve"));
138   Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
139   Вызывает Controller.RemoveCurve(CurveId)
141   Если (GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance != nullptr)
143     Вызывает GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->RefreshCurveBoneControllers()
```

<a id="sym-1068528"></a>

## FAnimTimelineTrack_TransformCurve::IsEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 148 · function

```
bool FAnimTimelineTrack_TransformCurve::IsEnabled() const
```

AST · строки 148–153

```
150 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
151 Объявляет — const FAnimCurveBase* Curve = AnimSequenceBase->GetDataModel()->FindTransformCurve(CurveId);
152 Возвращает Curve && !Curve->GetCurveTypeFlag(AACF_Disabled)
```

<a id="sym-1068529"></a>

## FAnimTimelineTrack_TransformCurve::ToggleEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 155 · function

```
void FAnimTimelineTrack_TransformCurve::ToggleEnabled()
```

AST · строки 155–167

```
157 Объявляет — UAnimSequenceBase* AnimSequenceBase = GetModel()->GetAnimSequenceBase();
159 Объявляет — IAnimationDataController& Controller = AnimSequenceBase->GetController();
160 Вызывает Controller.SetCurveFlag(CurveId, AACF_Disabled, IsEnabled())
163 Если (GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance != nullptr)
165   Вызывает GetModel()->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->RefreshCurveBoneControllers()
```

<a id="sym-1068530"></a>

## FAnimTimelineTrack_TransformCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.cpp, строка 169 · function

```
void FAnimTimelineTrack_TransformCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 169–174

```
171 Записывает в OutName значение TransformCurve->GetName()
172 Записывает в OutType значение ERawCurveTrackTypes::RCT_Transform
173 Записывает в OutCurveIndex значение InCurveIndex
```

<a id="sym-1068531"></a>

## FAnimTimelineTrack_TransformCurve::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 13 · prototype

```
FAnimTimelineTrack_TransformCurve::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_TransformCurve,FAnimTimelineTrack_Curve)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068532"></a>

## FAnimTimelineTrack_TransformCurve::FAnimTimelineTrack_TransformCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 16 · prototype

```
FAnimTimelineTrack_TransformCurve::FAnimTimelineTrack_TransformCurve(const FTransformCurve * InCurve,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068522)

<a id="sym-1068533"></a>

## FAnimTimelineTrack_TransformCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 19 · prototype

```
FLinearColor FAnimTimelineTrack_TransformCurve::GetCurveColor(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068523)

Комментарий исходника

```
FAnimTimelineTrack_Curve interface
```

<a id="sym-1068534"></a>

## FAnimTimelineTrack_TransformCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 20 · prototype

```
FText FAnimTimelineTrack_TransformCurve::GetFullCurveName(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068524)

<a id="sym-1068535"></a>

## FAnimTimelineTrack_TransformCurve::BuildCurveTrackMenu

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 21 · prototype

```
TSharedRef<SWidget> FAnimTimelineTrack_TransformCurve::BuildCurveTrackMenu()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068526)

<a id="sym-1068536"></a>

## FAnimTimelineTrack_TransformCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 22 · function

```
bool FAnimTimelineTrack_TransformCurve::CanEditCurve(int32 InCurveIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1068537"></a>

## FAnimTimelineTrack_TransformCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 23 · prototype

```
void FAnimTimelineTrack_TransformCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068530)

<a id="sym-1068538"></a>

## FAnimTimelineTrack_TransformCurve::SupportsCopy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 24 · function

```
bool FAnimTimelineTrack_TransformCurve::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1068539"></a>

## FAnimTimelineTrack_TransformCurve::Copy

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 25 · prototype

```
void FAnimTimelineTrack_TransformCurve::Copy(UAnimTimelineClipboardContent * InOutClipboard) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068525)

<a id="sym-1068540"></a>

## FAnimTimelineTrack_TransformCurve::GetTransformCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 28 · function

```
const FTransformCurve & FAnimTimelineTrack_TransformCurve::GetTransformCurve()
```

Границы Ctags · строки 28–28

```
28 Возвращает *TransformCurve
```

<a id="sym-1068541"></a>

## FAnimTimelineTrack_TransformCurve::GetFName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 30 · function

```
FName FAnimTimelineTrack_TransformCurve::GetFName() const
```

AST · строки 30–30

```
30 Возвращает CurveName
```

<a id="sym-1068542"></a>

## FAnimTimelineTrack_TransformCurve::DeleteTrack

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 34 · prototype

```
void FAnimTimelineTrack_TransformCurve::DeleteTrack()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068527)

Комментарий исходника

```
Delete this track via the track menu
```

<a id="sym-1068543"></a>

## FAnimTimelineTrack_TransformCurve::IsEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 37 · prototype

```
bool FAnimTimelineTrack_TransformCurve::IsEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068528)

Комментарий исходника

```
Show enabled state in the menu
```

<a id="sym-1068544"></a>

## FAnimTimelineTrack_TransformCurve::ToggleEnabled

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_TransformCurve.h, строка 40 · prototype

```
void FAnimTimelineTrack_TransformCurve::ToggleEnabled()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068529)

Комментарий исходника

```
Toggle enabled state via the menu
```

<a id="sym-1068545"></a>

## ANIMTIMELINE_IMPLEMENT_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.cpp, строка 10 · prototype

```
ANIMTIMELINE_IMPLEMENT_TRACK(FAnimTimelineTrack_VectorCurve)
```

[Одноимённые определения макроса](macros.md#macro-23)

<a id="sym-1068546"></a>

## FAnimTimelineTrack_VectorCurve::FAnimTimelineTrack_VectorCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.cpp, строка 12 · function

```
FAnimTimelineTrack_VectorCurve::FAnimTimelineTrack_VectorCurve(const FVectorCurve * InCurve,const FName & InName,int32 InCurveIndex,ERawCurveTrackTypes InType,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 12–23

```
13 Инициализирует — : FAnimTimelineTrack_Curve(InCurveName, InFullCurveName, InColor, InColor, InModel) , VectorCurve(InCurve)
16 Записывает в OuterCurveName значение InName
17 Записывает в OuterCurveIndex значение InCurveIndex
18 Записывает в OuterType значение InType
20 Вызывает Curves.Add(&InCurve->FloatCurves[0])
21 Вызывает Curves.Add(&InCurve->FloatCurves[1])
22 Вызывает Curves.Add(&InCurve->FloatCurves[2])
```

<a id="sym-1068547"></a>

## FAnimTimelineTrack_VectorCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.cpp, строка 25 · function

```
FLinearColor FAnimTimelineTrack_VectorCurve::GetCurveColor(int32 InCurveIndex) const
```

AST · строки 25–35

```
27 Объявляет — static const FLinearColor Colors[3] = { FLinearColor::Red, FLinearColor::Green, FLinearColor::Blue, };
34 Возвращает Colors[InCurveIndex % 3]
```

<a id="sym-1068548"></a>

## FAnimTimelineTrack_VectorCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.cpp, строка 37 · function

```
FText FAnimTimelineTrack_VectorCurve::GetFullCurveName(int32 InCurveIndex) const
```

AST · строки 37–49

```
39 Вызывает check(InCurveIndex >= 0 && InCurveIndex < 3)
41 Объявляет — static const FText TrackNames[3] = { LOCTEXT("VectorXTrackName", "X"), LOCTEXT("VectorYTrackName", "Y"), LOCTEXT("VectorZTrackName", "Z") };
48 Возвращает FText::Format(LOCTEXT("TransformVectorFormat", "{0}.{1}"), FullCurveName, TrackNames[InCurveIndex])
```

<a id="sym-1068549"></a>

## FAnimTimelineTrack_VectorCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.cpp, строка 51 · function

```
void FAnimTimelineTrack_VectorCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

AST · строки 51–56

```
53 Записывает в OutName значение OuterCurveName
54 Записывает в OutType значение OuterType
55 Записывает в OutCurveIndex значение OuterCurveIndex + InCurveIndex
```

<a id="sym-1068550"></a>

## FAnimTimelineTrack_VectorCurve::ANIMTIMELINE_DECLARE_TRACK

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 13 · prototype

```
FAnimTimelineTrack_VectorCurve::ANIMTIMELINE_DECLARE_TRACK(FAnimTimelineTrack_VectorCurve,FAnimTimelineTrack_Curve)
```

[Одноимённые определения макроса](macros.md#macro-22)

<a id="sym-1068551"></a>

## FAnimTimelineTrack_VectorCurve::FAnimTimelineTrack_VectorCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 16 · prototype

```
FAnimTimelineTrack_VectorCurve::FAnimTimelineTrack_VectorCurve(const FVectorCurve * InCurve,const FName & InName,int32 InCurveIndex,ERawCurveTrackTypes InType,const FText & InCurveName,const FText & InFullCurveName,const FLinearColor & InColor,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068546)

<a id="sym-1068552"></a>

## FAnimTimelineTrack_VectorCurve::GetCurveColor

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 19 · prototype

```
FLinearColor FAnimTimelineTrack_VectorCurve::GetCurveColor(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068547)

Комментарий исходника

```
FAnimTimelineTrack_Curve interface
```

<a id="sym-1068553"></a>

## FAnimTimelineTrack_VectorCurve::GetFullCurveName

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 20 · prototype

```
FText FAnimTimelineTrack_VectorCurve::GetFullCurveName(int32 InCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068548)

<a id="sym-1068554"></a>

## FAnimTimelineTrack_VectorCurve::CanEditCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 21 · function

```
bool FAnimTimelineTrack_VectorCurve::CanEditCurve(int32 InCurveIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1068555"></a>

## FAnimTimelineTrack_VectorCurve::GetCurveEditInfo

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 22 · prototype

```
void FAnimTimelineTrack_VectorCurve::GetCurveEditInfo(int32 InCurveIndex,FName & OutName,ERawCurveTrackTypes & OutType,int32 & OutCurveIndex) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068549)

<a id="sym-1068556"></a>

## FAnimTimelineTrack_VectorCurve::GetVectorCurve

Source/Editor/Persona/Private/AnimTimeline/AnimTimelineTrack_VectorCurve.h, строка 25 · function

```
const FVectorCurve & FAnimTimelineTrack_VectorCurve::GetVectorCurve()
```

Границы Ctags · строки 25–25

```
25 Возвращает *VectorCurve
```

<a id="sym-1068557"></a>

## SAnimOutliner::~SAnimOutliner

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 15 · function

```
SAnimOutliner::~SAnimOutliner()
```

AST · строки 15–21

```
17 Если (AnimModel.IsValid())
19   Вызывает AnimModel.Pin()->OnTracksChanged().Remove(TracksChangedDelegateHandle)
```

<a id="sym-1068558"></a>

## SAnimOutliner::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 23 · function

```
void SAnimOutliner::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InAnimModel,const TSharedRef<SAnimTrackArea> & InTrackArea)
```

AST · строки 23–61

```
25 Записывает в AnimModel значение InAnimModel
26 Записывает в TrackArea значение InTrackArea
27 Записывает в FilterText значение InArgs._FilterText
28 Записывает в bPhysicalTracksNeedUpdate значение false
30 Записывает в TracksChangedDelegateHandle значение InAnimModel->OnTracksChanged().AddSP(this, &SAnimOutliner::HandleTracksChanged)
32 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
34 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Collapsed)
37 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(TEXT("Outliner")) .FillWidth(1.0f) )
42 Вызывает STreeView::Construct ( STreeView::FArguments() .TreeItemsSource(&InAnimModel->GetAllRootTracks()) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SAnimOutliner::HandleGenerateRow) .OnGetChildren(this, &SAnimOutliner::HandleGetChildren) .HeaderRow(HeaderRow) .ExternalScrollbar(InArgs._ExternalScrollbar) .OnExpansionChanged(this, &SAnimOutliner::HandleExpansionChanged) .AllowOverscroll(EAllowOverscroll::No) .OnContextMenuOpening(this, &SAnimOutliner::HandleContextMenuOpening) )
57 Вызывает InAnimModel->ForEachRootTrack([this](FAnimTimelineTrack& InRootTrack) { InRootTrack.Traverse_ParentFirst([this](FAnimTimelineTrack& InTrack){ SetItemExpansion(InTrack.AsShared(), InTrack.IsExpanded()); return true; }); })
```

<a id="sym-1068559"></a>

## SAnimOutliner::Construct::__anon30f971920102

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 58 · function

```
SAnimOutliner::Construct::__anon30f971920102(FAnimTimelineTrack& InRootTrack)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Вызывает InRootTrack.Traverse_ParentFirst([this](FAnimTimelineTrack& InTrack){ SetItemExpansion(InTrack.AsShared(), InTrack.IsExpanded()); return true; })
```

<a id="sym-1068560"></a>

## SAnimOutliner::Construct::__anon30f971920102::__anon30f971920202

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 59 · function

```
SAnimOutliner::Construct::__anon30f971920102::__anon30f971920202(FAnimTimelineTrack& InTrack)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает SetItemExpansion(InTrack.AsShared(), InTrack.IsExpanded())
59 Возвращает true
```

<a id="sym-1068561"></a>

## SAnimOutliner::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 63 · function

```
void SAnimOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 63–81

```
65 Вызывает STreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
69 Если (bPhysicalTracksNeedUpdate)
71   Вызывает PhysicalTracks.Reset()
72   Вызывает CachedTrackGeometry.GenerateValueArray(PhysicalTracks)
74   Вызывает PhysicalTracks.Sort([](const FCachedGeometry& A, const FCachedGeometry& B) { return A.Top < B.Top; })
79   Записывает в bPhysicalTracksNeedUpdate значение false
```

<a id="sym-1068562"></a>

## SAnimOutliner::Tick::__anon30f971920302

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 75 · function

```
SAnimOutliner::Tick::__anon30f971920302(const FCachedGeometry& A, const FCachedGeometry& B)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает A.Top < B.Top
```

<a id="sym-1068563"></a>

## SAnimOutliner::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 83 · function

```
int32 SAnimOutliner::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 83–103

```
85 Записывает в LayerId значение STreeView::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
89 Если (bPhysicalTracksNeedUpdate)
91   Вызывает PhysicalTracks.Reset()
92   Вызывает CachedTrackGeometry.GenerateValueArray(PhysicalTracks)
94   Вызывает PhysicalTracks.Sort([](const FCachedGeometry& A, const FCachedGeometry& B) { return A.Top < B.Top; })
99   Записывает в bPhysicalTracksNeedUpdate значение false
102 Возвращает LayerId + 1
```

<a id="sym-1068564"></a>

## SAnimOutliner::OnPaint::__anon30f971920402

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 95 · function

```
SAnimOutliner::OnPaint::__anon30f971920402(const FCachedGeometry& A, const FCachedGeometry& B)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — []
96 Возвращает A.Top < B.Top
```

<a id="sym-1068565"></a>

## SAnimOutliner::HandleGenerateRow

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 105 · function

```
TSharedRef<ITableRow> SAnimOutliner::HandleGenerateRow(TSharedRef<FAnimTimelineTrack> InTrack,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 105–133

```
107 Объявляет — TSharedRef<SAnimOutlinerItem> Row = SNew(SAnimOutlinerItem, OwnerTable, InTrack) .OnGenerateWidgetForColumn(this, &SAnimOutliner::GenerateWidgetForColumn) .HighlightText(FilterText);
113 Объявляет — TSharedPtr<SAnimTrack> TrackWidget = TrackArea->FindTrackSlot(InTrack);
115 Если (!TrackWidget.IsValid())
118   Записывает в TrackWidget значение SNew(SAnimTrack, InTrack, SharedThis(this)) .ViewRange(AnimModel.Pin().Get(), &FAnimModel::GetViewRange) [ InTrack->GenerateContainerWidgetForTimeline() ]
124   Вызывает TrackArea->AddTrackSlot(InTrack, TrackWidget)
127 Если (ensure(TrackWidget.IsValid()))
129   Вызывает Row->AddTrackAreaReference(TrackWidget)
132 Возвращает Row
```

<a id="sym-1068566"></a>

## SAnimOutliner::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 135 · function

```
TSharedRef<SWidget> SAnimOutliner::GenerateWidgetForColumn(const TSharedRef<FAnimTimelineTrack> & InTrack,const FName & ColumnId,const TSharedRef<SAnimOutlinerItem> & Row) const
```

Возвращает результат InTrack->GenerateContainerWidgetForOutliner с аргументами Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает InTrack->GenerateContainerWidgetForOutliner(Row)
```

<a id="sym-1068567"></a>

## SAnimOutliner::HandleGetChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 140 · function

```
void SAnimOutliner::HandleGetChildren(TSharedRef<FAnimTimelineTrack> Item,TArray<TSharedRef<FAnimTimelineTrack>> & OutChildren)
```

AST · строки 140–156

```
142 Если (!FilterText.Get().IsEmpty())
144   Перебор — for(const TSharedRef<FAnimTimelineTrack>& Child : Item->GetChildren())
146     Если (!Child->SupportsFiltering() || TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(Child->GetLabel().ToString())))
148       Вызывает OutChildren.Add(Child)
152 Иначе
154   Вызывает OutChildren.Append(Item->GetChildren())
```

<a id="sym-1068568"></a>

## SAnimOutliner::HandleExpansionChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 158 · function

```
void SAnimOutliner::HandleExpansionChanged(TSharedRef<FAnimTimelineTrack> InTrack,bool bIsExpanded)
```

AST · строки 158–170

```
160 Вызывает InTrack->SetExpanded(bIsExpanded)
163 Перебор — for (const TSharedRef<FAnimTimelineTrack>& Child : InTrack->GetChildren())
165   Если (Child->IsExpanded())
167     Вызывает SetItemExpansion(Child, true)
```

<a id="sym-1068569"></a>

## SAnimOutliner::HandleContextMenuOpening

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 172 · function

```
TSharedPtr<SWidget> SAnimOutliner::HandleContextMenuOpening()
```

AST · строки 172–181

```
174 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
175 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, AnimModel.Pin()->GetCommandList());
177 Вызывает AnimModel.Pin()->BuildContextMenu(MenuBuilder)
180 Возвращает MenuBuilder.GetMultiBox()->GetBlocks().Num() > 1 ? MenuBuilder.MakeWidget() : TSharedPtr<SWidget>()
```

<a id="sym-1068570"></a>

## SAnimOutliner::HandleTracksChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 183 · function

```
void SAnimOutliner::HandleTracksChanged()
```

Передаёт управление RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает RequestTreeRefresh()
```

<a id="sym-1068571"></a>

## SAnimOutliner::ReportChildRowGeometry

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 188 · function

```
void SAnimOutliner::ReportChildRowGeometry(const TSharedRef<FAnimTimelineTrack> & InTrack,const FGeometry & InGeometry)
```

AST · строки 188–204

```
190 Объявляет — const float ChildOffset = static_cast<float>(TransformPoint( Concatenate( InGeometry.GetAccumulatedLayoutTransform(), GetCachedGeometry().GetAccumulatedLayoutTransform().Inverse() ), FVector2D(0,0) ).Y);
198 Объявляет — const FCachedGeometry* ExistingGeometry = CachedTrackGeometry.Find(InTrack);
199 Если (ExistingGeometry == nullptr || (ExistingGeometry->Top != ChildOffset || ExistingGeometry->Height != InGeometry.Size.Y))
201   Вызывает CachedTrackGeometry.Add(InTrack, FCachedGeometry(InTrack, ChildOffset, static_cast<float>(InGeometry.Size.Y)))
202   Записывает в bPhysicalTracksNeedUpdate значение true
```

<a id="sym-1068572"></a>

## SAnimOutliner::OnChildRowRemoved

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 206 · function

```
void SAnimOutliner::OnChildRowRemoved(const TSharedRef<FAnimTimelineTrack> & InTrack)
```

AST · строки 206–210

```
208 Вызывает CachedTrackGeometry.Remove(InTrack)
209 Записывает в bPhysicalTracksNeedUpdate значение true
```

<a id="sym-1068573"></a>

## SAnimOutliner::GetCachedGeometryForTrack

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 212 · function

```
TOptional<SAnimOutliner::FCachedGeometry> SAnimOutliner::GetCachedGeometryForTrack(const TSharedRef<FAnimTimelineTrack> & InTrack) const
```

AST · строки 212–220

```
214 Если (const FCachedGeometry* FoundGeometry = CachedTrackGeometry.Find(InTrack))
216   Возвращает *FoundGeometry
219 Возвращает TOptional<FCachedGeometry>()
```

<a id="sym-1068574"></a>

## SAnimOutliner::ComputeTrackPosition

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 222 · function

```
TOptional<float> SAnimOutliner::ComputeTrackPosition(const TSharedRef<FAnimTimelineTrack> & InTrack) const
```

AST · строки 222–252

```
226 Объявляет — float NegativeOffset = 0.f;
227 Объявляет — TOptional<float> Top;
230 Объявляет — auto Iter = [&](FAnimTimelineTrack& InTrack) { TOptional<FCachedGeometry> ChildRowGeometry = GetCachedGeometryForTrack(InTrack.AsShared()); if (ChildRowGeometry.IsSet()) { Top = ChildRowGeometry->Top; // Stop iterating return false; } NegativeOffset -= InTrack.GetHeight() + InTrack.GetPadding().Combined(); return true; };
244 Вызывает InTrack->TraverseVisible_ParentFirst(Iter)
246 Если (Top.IsSet())
248   Возвращает NegativeOffset + Top.GetValue()
251 Возвращает Top
```

<a id="sym-1068575"></a>

## SAnimOutliner::ComputeTrackPosition::__anon30f971920502

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 231 · function

```
SAnimOutliner::ComputeTrackPosition::__anon30f971920502(FAnimTimelineTrack& InTrack)
```

Лямбда AST · строки 231–242

```
230 Захват лямбды — [&]
232 Объявляет — TOptional<FCachedGeometry> ChildRowGeometry = GetCachedGeometryForTrack(InTrack.AsShared());
233 Если (ChildRowGeometry.IsSet())
235   Записывает в Top значение ChildRowGeometry->Top
237   Возвращает false
240 Обновляет NegativeOffset операцией -= с InTrack.GetHeight() + InTrack.GetPadding().Combined()
241 Возвращает true
```

<a id="sym-1068576"></a>

## SAnimOutliner::ScrollByDelta

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 254 · function

```
void SAnimOutliner::ScrollByDelta(float DeltaInSlateUnits)
```

AST · строки 254–257

```
256 Вызывает ScrollBy(GetCachedGeometry(), DeltaInSlateUnits, EAllowOverscroll::No)
```

<a id="sym-1068577"></a>

## SAnimOutliner::Private_SetItemSelection

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 259 · function

```
void SAnimOutliner::Private_SetItemSelection(TSharedRef<FAnimTimelineTrack> TheItem,bool bShouldBeSelected,bool bWasUserDirected)
```

AST · строки 259–267

```
261 Если (TheItem->SupportsSelection())
263   Вызывает AnimModel.Pin()->SetTrackSelected(TheItem, bShouldBeSelected)
265   Вызывает STreeView::Private_SetItemSelection(TheItem, bShouldBeSelected, bWasUserDirected)
```

<a id="sym-1068578"></a>

## SAnimOutliner::Private_ClearSelection

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 269 · function

```
void SAnimOutliner::Private_ClearSelection()
```

AST · строки 269–274

```
271 Вызывает AnimModel.Pin()->ClearTrackSelection()
273 Вызывает STreeView::Private_ClearSelection()
```

<a id="sym-1068579"></a>

## SAnimOutliner::Private_SelectRangeFromCurrentTo

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 276 · function

```
void SAnimOutliner::Private_SelectRangeFromCurrentTo(TSharedRef<FAnimTimelineTrack> InRangeSelectionEnd)
```

AST · строки 276–292

```
278 Вызывает STreeView::Private_SelectRangeFromCurrentTo(InRangeSelectionEnd)
280 Цикл — for(TSet<TSharedRef<FAnimTimelineTrack>>::TIterator Iter = SelectedItems.CreateIterator(); Iter; ++Iter)
282   Если (!(*Iter)->SupportsSelection())
284     Вызывает Iter.RemoveCurrent()
288 Перебор — for(const TSharedRef<FAnimTimelineTrack>& SelectedItem : SelectedItems)
290   Вызывает AnimModel.Pin()->SetTrackSelected(SelectedItem, true)
```

<a id="sym-1068580"></a>

## SAnimOutliner::RefreshFilter

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.cpp, строка 294 · function

```
void SAnimOutliner::RefreshFilter()
```

AST · строки 294–299

```
296 Вызывает TextFilter->SetFilterText(FilterText.Get())
298 Вызывает RequestTreeRefresh()
```

<a id="sym-1068581"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetContextMenuContent,FMenuBuilder &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetContextMenuContent,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1068582"></a>

## SAnimOutliner::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 26 · function

```
SAnimOutliner::SLATE_BEGIN_ARGS(SAnimOutliner)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1068583"></a>

## SAnimOutliner::SLATE_ARGUMENT

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 29 · prototype

```
SAnimOutliner::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollbar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Externally supplied scroll bar
```

<a id="sym-1068584"></a>

## SAnimOutliner::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 41 · prototype

```
void SAnimOutliner::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InAnimModel,const TSharedRef<SAnimTrackArea> & InTrackArea)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068558)

<a id="sym-1068585"></a>

## SAnimOutliner::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 44 · prototype

```
void SAnimOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068561)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1068586"></a>

## SAnimOutliner::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 45 · prototype

```
int32 SAnimOutliner::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068563)

<a id="sym-1068587"></a>

## SAnimOutliner::Private_SetItemSelection

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 48 · prototype

```
void SAnimOutliner::Private_SetItemSelection(TSharedRef<FAnimTimelineTrack> TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068577)

Комментарий исходника

```
STreeView interface
```

<a id="sym-1068588"></a>

## SAnimOutliner::Private_ClearSelection

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 49 · prototype

```
void SAnimOutliner::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068578)

<a id="sym-1068589"></a>

## SAnimOutliner::Private_SelectRangeFromCurrentTo

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 50 · prototype

```
void SAnimOutliner::Private_SelectRangeFromCurrentTo(TSharedRef<FAnimTimelineTrack> InRangeSelectionEnd)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068579)

<a id="sym-1068590"></a>

## SAnimOutliner::FCachedGeometry::FCachedGeometry

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 55 · function

```
SAnimOutliner::FCachedGeometry::FCachedGeometry(TSharedRef<FAnimTimelineTrack> InTrack,float InTop,float InHeight)
```

AST · строки 55–59

```
56 Инициализирует — : Track(MoveTemp(InTrack)) , Top(InTop) , Height(InHeight)
59 Пустое тело функции.
```

<a id="sym-1068591"></a>

## SAnimOutliner::GetCachedGeometryForTrack

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 67 · prototype

```
TOptional<FCachedGeometry> SAnimOutliner::GetCachedGeometryForTrack(const TSharedRef<FAnimTimelineTrack> & InTrack) const
```

Комментарий исходника

```
Get the cached geometry for the specified track
```

<a id="sym-1068592"></a>

## SAnimOutliner::ComputeTrackPosition

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 70 · prototype

```
TOptional<float> SAnimOutliner::ComputeTrackPosition(const TSharedRef<FAnimTimelineTrack> & InTrack) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068574)

Комментарий исходника

```
Compute the position of the specified track using its cached geometry
```

<a id="sym-1068593"></a>

## SAnimOutliner::ReportChildRowGeometry

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 73 · prototype

```
void SAnimOutliner::ReportChildRowGeometry(const TSharedRef<FAnimTimelineTrack> & InTrack,const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068571)

Комментарий исходника

```
Report geometry for a child row
```

<a id="sym-1068594"></a>

## SAnimOutliner::OnChildRowRemoved

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 76 · prototype

```
void SAnimOutliner::OnChildRowRemoved(const TSharedRef<FAnimTimelineTrack> & InTrack)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068572)

Комментарий исходника

```
Called when a child row widget has been added/removed
```

<a id="sym-1068595"></a>

## SAnimOutliner::ScrollByDelta

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 79 · prototype

```
void SAnimOutliner::ScrollByDelta(float DeltaInSlateUnits)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068576)

Комментарий исходника

```
Scroll this tree view by the specified number of slate units
```

<a id="sym-1068596"></a>

## SAnimOutliner::RefreshFilter

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 82 · prototype

```
void SAnimOutliner::RefreshFilter()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068580)

Комментарий исходника

```
Apply any changed filter
```

<a id="sym-1068597"></a>

## SAnimOutliner::HandleGenerateRow

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 86 · prototype

```
TSharedRef<ITableRow> SAnimOutliner::HandleGenerateRow(TSharedRef<FAnimTimelineTrack> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068565)

Комментарий исходника

```
Generate a row for the outliner
```

<a id="sym-1068598"></a>

## SAnimOutliner::HandleGetChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 89 · prototype

```
void SAnimOutliner::HandleGetChildren(TSharedRef<FAnimTimelineTrack> Item,TArray<TSharedRef<FAnimTimelineTrack>> & OutChildren)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068567)

Комментарий исходника

```
Get the children of an outliner item
```

<a id="sym-1068599"></a>

## SAnimOutliner::HandleExpansionChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 92 · prototype

```
void SAnimOutliner::HandleExpansionChanged(TSharedRef<FAnimTimelineTrack> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068568)

Комментарий исходника

```
Record the expansion state when it changes
```

<a id="sym-1068600"></a>

## SAnimOutliner::HandleContextMenuOpening

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 95 · prototype

```
TSharedPtr<SWidget> SAnimOutliner::HandleContextMenuOpening()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068569)

Комментарий исходника

```
Handle context menu
```

<a id="sym-1068601"></a>

## SAnimOutliner::HandleTracksChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 98 · prototype

```
void SAnimOutliner::HandleTracksChanged()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068570)

Комментарий исходника

```
Handle tracks changing
```

<a id="sym-1068602"></a>

## SAnimOutliner::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimTimeline/SAnimOutliner.h, строка 101 · prototype

```
TSharedRef<SWidget> SAnimOutliner::GenerateWidgetForColumn(const TSharedRef<FAnimTimelineTrack> & InTrack,const FName & ColumnId,const TSharedRef<SAnimOutlinerItem> & Row) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068566)

Комментарий исходника

```
Generate a widget for the specified column
```

<a id="sym-1068603"></a>

## SAnimOutlinerItem::~SAnimOutlinerItem

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 10 · function

```
SAnimOutlinerItem::~SAnimOutlinerItem()
```

AST · строки 10–18

```
12 Объявляет — TSharedPtr<SAnimOutliner> Outliner = StaticCastSharedPtr<SAnimOutliner>(OwnerTablePtr.Pin());
13 Объявляет — TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin();
14 Если (Outliner.IsValid() && PinnedTrack.IsValid())
16   Вызывает Outliner->OnChildRowRemoved(PinnedTrack.ToSharedRef())
```

<a id="sym-1068604"></a>

## SAnimOutlinerItem::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 20 · function

```
void SAnimOutlinerItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FAnimTimelineTrack> & InTrack)
```

AST · строки 20–33

```
22 Записывает в Track значение InTrack
23 Записывает в OnGenerateWidgetForColumn значение InArgs._OnGenerateWidgetForColumn
24 Записывает в HighlightText значение InArgs._HighlightText
26 Записывает в bHovered значение false
27 Вызывает SetHover(TAttribute<bool>::CreateSP(this, &SAnimOutlinerItem::ShouldAppearHovered))
29 Вызывает SMultiColumnTableRow::Construct( SMultiColumnTableRow::FArguments() .ShowSelection(true), InOwnerTableView)
```

<a id="sym-1068605"></a>

## SAnimOutlinerItem::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 35 · function

```
TSharedRef<SWidget> SAnimOutlinerItem::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 35–54

```
37 Объявляет — TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin();
38 Если (PinnedTrack.IsValid())
40   Объявляет — TSharedPtr<SWidget> ColumnWidget = SNullWidget::NullWidget;
41   Если (OnGenerateWidgetForColumn.IsBound())
43     Записывает в ColumnWidget значение OnGenerateWidgetForColumn.Execute(PinnedTrack.ToSharedRef(), ColumnId, SharedThis(this))
46   Возвращает SNew(SOverlay) +SOverlay::Slot() [ ColumnWidget.ToSharedRef() ]
53 Возвращает SNullWidget::NullWidget
```

<a id="sym-1068606"></a>

## SAnimOutlinerItem::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 56 · function

```
void SAnimOutlinerItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 56–59

```
58 Вызывает StaticCastSharedPtr<SAnimOutliner>(OwnerTablePtr.Pin())->ReportChildRowGeometry(Track.Pin().ToSharedRef(), AllottedGeometry)
```

<a id="sym-1068607"></a>

## SAnimOutlinerItem::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 61 · function

```
FVector2D SAnimOutlinerItem::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 61–70

```
63 Объявляет — TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin();
64 Если (PinnedTrack.IsValid())
66   Возвращает FVector2D(100.0f, PinnedTrack->GetHeight() + PinnedTrack->GetPadding().Combined())
69 Возвращает FVector2D(100.0f, 16.0f)
```

<a id="sym-1068608"></a>

## SAnimOutlinerItem::AddTrackAreaReference

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 72 · function

```
void SAnimOutlinerItem::AddTrackAreaReference(const TSharedPtr<SAnimTrack> & InTrackWidget)
```

Выполняет присваивание TrackWidget из InTrackWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в TrackWidget значение InTrackWidget
```

<a id="sym-1068609"></a>

## SAnimOutlinerItem::OnMouseEnter

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 77 · function

```
void SAnimOutlinerItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 77–87

```
79 Записывает в bHovered значение true
80 Вызывает SMultiColumnTableRow<TSharedRef<FAnimTimelineTrack>>::OnMouseEnter(MyGeometry, MouseEvent)
82 Объявляет — TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin();
83 Если (PinnedTrack.IsValid())
85   Вызывает PinnedTrack->SetHovered(true)
```

<a id="sym-1068610"></a>

## SAnimOutlinerItem::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 89 · function

```
void SAnimOutlinerItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 89–99

```
91 Записывает в bHovered значение false
92 Вызывает SMultiColumnTableRow<TSharedRef<FAnimTimelineTrack>>::OnMouseLeave(MouseEvent)
94 Объявляет — TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin();
95 Если (PinnedTrack.IsValid())
97   Вызывает PinnedTrack->SetHovered(false)
```

<a id="sym-1068611"></a>

## SAnimOutlinerItem::ShouldAppearHovered

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.cpp, строка 101 · function

```
bool SAnimOutlinerItem::ShouldAppearHovered() const
```

AST · строки 101–109

```
103 Если (TSharedPtr<FAnimTimelineTrack> PinnedTrack = Track.Pin())
105   Возвращает bHovered || PinnedTrack->IsHovered()
108 Возвращает bHovered
```

<a id="sym-1068612"></a>

## SAnimOutlinerItem::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 18 · prototype

```
SAnimOutlinerItem::DECLARE_DELEGATE_RetVal_ThreeParams(TSharedRef<SWidget>,FOnGenerateWidgetForColumn,const TSharedRef<FAnimTimelineTrack> &,const FName &,const TSharedRef<SAnimOutlinerItem> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetForColumn,const TSharedRef<FAnimTimelineTrack> &,const FName &,const TSharedRef<SAnimOutlinerItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1068613"></a>

## SAnimOutlinerItem::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 20 · function

```
SAnimOutlinerItem::SLATE_BEGIN_ARGS(SAnimOutlinerItem)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1068614"></a>

## SAnimOutlinerItem::SLATE_EVENT

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 23 · prototype

```
SAnimOutlinerItem::SLATE_EVENT(FOnGenerateWidgetForColumn,OnGenerateWidgetForColumn)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate to invoke to create a new column for this row
```

<a id="sym-1068615"></a>

## SAnimOutlinerItem::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 32 · prototype

```
void SAnimOutlinerItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FAnimTimelineTrack> & InTrack)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068604)

<a id="sym-1068616"></a>

## SAnimOutlinerItem::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 35 · prototype

```
void SAnimOutlinerItem::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068606)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1068617"></a>

## SAnimOutlinerItem::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 36 · prototype

```
FVector2D SAnimOutlinerItem::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068607)

<a id="sym-1068618"></a>

## SAnimOutlinerItem::OnMouseEnter

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 37 · prototype

```
void SAnimOutlinerItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068609)

<a id="sym-1068619"></a>

## SAnimOutlinerItem::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 38 · prototype

```
void SAnimOutlinerItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068610)

<a id="sym-1068620"></a>

## SAnimOutlinerItem::GenerateWidgetForColumn

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 41 · prototype

```
TSharedRef<SWidget> SAnimOutlinerItem::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068605)

Комментарий исходника

```
SMultiColumnTableRow interface
```

<a id="sym-1068621"></a>

## SAnimOutlinerItem::GetTrack

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 44 · function

```
TSharedRef<FAnimTimelineTrack> SAnimOutlinerItem::GetTrack() const
```

AST · строки 44–44

```
44 Возвращает Track.Pin().ToSharedRef()
```

<a id="sym-1068622"></a>

## SAnimOutlinerItem::AddTrackAreaReference

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 47 · prototype

```
void SAnimOutlinerItem::AddTrackAreaReference(const TSharedPtr<SAnimTrack> & InTrackWidget)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068608)

Комментарий исходника

```
Add a reference to the specified track, keeping it alive until this row is destroyed
```

<a id="sym-1068623"></a>

## SAnimOutlinerItem::GetHighlightText

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 50 · function

```
TAttribute<FText> SAnimOutlinerItem::GetHighlightText() const
```

AST · строки 50–50

```
50 Возвращает HighlightText
```

<a id="sym-1068624"></a>

## SAnimOutlinerItem::GetLabelText

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 54 · prototype

```
FText SAnimOutlinerItem::GetLabelText() const
```

Комментарий исходника

```
Get the label text for this item
```

<a id="sym-1068625"></a>

## SAnimOutlinerItem::ShouldAppearHovered

Source/Editor/Persona/Private/AnimTimeline/SAnimOutlinerItem.h, строка 57 · prototype

```
bool SAnimOutlinerItem::ShouldAppearHovered() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068611)

Комментарий исходника

```
Get the hover state for this item
```

<a id="sym-1068626"></a>

## SAnimTimeline::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 48 · function

```
void SAnimTimeline::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 48–357

```
50 Объявляет — TWeakPtr<FAnimModel> WeakModel = InModel;
52 Записывает в Model значение InModel
53 Записывает в OnReceivedFocus значение InArgs._OnReceivedFocus
56 Если (InModel->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance)
58   Вызывает InModel->GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->AddKeyCompleteDelegate(FSimpleDelegate::CreateSP(this, &SAnimTimeline::HandleKeyComplete))
61 Записывает в ViewRange значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0); })
63 Объявляет — const TAttribute<EFrameNumberDisplayFormats> DisplayFormat = MakeAttributeLambda([]() { return GetDefault<UPersonaOptions>()->TimelineDisplayFormat; });
68 Объявляет — const TAttribute<EFrameNumberDisplayFormats> DisplayFormatSecondary = MakeAttributeLambda([]() { return GetDefault<UPersonaOptions>()->TimelineDisplayFormat == EFrameNumberDisplayFormats::Frames ? EFrameNumberDisplayFormats::Seconds : EFrameNumberDisplayFormats::Frames; });
73 Объявляет — const TAttribute<FFrameRate> TickResolution = MakeAttributeLambda([this]() { return FFrameRate(Model.Pin()->GetTickResolution(), 1); });
78 Объявляет — const TAttribute<FFrameRate> DisplayRate = MakeAttributeLambda([this]() { return Model.Pin()->GetFrameRate(); });
84 Записывает в NumericTypeInterface значение MakeShareable(new FFrameNumberInterface(DisplayFormat, 0, TickResolution, DisplayRate))
85 Записывает в SecondaryNumericTypeInterface значение MakeShareable(new FFrameNumberInterface(DisplayFormatSecondary, 0, TickResolution, DisplayRate))
87 Объявляет — FTimeSliderArgs TimeSliderArgs;
89 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetScrubPosition() : FFrameTime(0); })
90 Записывает в TimeSliderArgs.ViewRange значение ViewRange
91 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0); })
92 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([WeakModel](){ return WeakModel.IsValid() ? WeakModel.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0); })
93 Записывает в TimeSliderArgs.DisplayRate значение DisplayRate
94 Записывает в TimeSliderArgs.TickResolution значение TickResolution
95 Записывает в TimeSliderArgs.OnViewRangeChanged значение FOnViewRangeChanged::CreateSP(&InModel.Get(), &FAnimModel::HandleViewRangeChanged)
96 Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateSP(&InModel.Get(), &FAnimModel::HandleWorkingRangeChanged)
97 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение true
98 Записывает в TimeSliderArgs.PlaybackStatus значение EMovieScenePlayerStatus::Stopped
99 Записывает в TimeSliderArgs.NumericTypeInterface значение NumericTypeInterface
100 Записывает в TimeSliderArgs.OnScrubPositionChanged значение FOnScrubPositionChanged::CreateSP(this, &SAnimTimeline::HandleScrubPositionChanged)
103 Записывает в TimeSliderController значение MakeShareable(new FAnimTimeSliderController(TimeSliderArgs, InModel, SharedThis(this), SecondaryNumericTypeInterface))
105 Объявляет — TSharedRef<FAnimTimeSliderController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
108 Объявляет — const bool bMirrorLabels = false;
109 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
110 Записывает в TopTimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, bMirrorLabels)
113 Объявляет — TSharedRef<ITimeSlider> BottomTimeRange = SequencerWidgets.CreateTimeRange( FTimeRangeArgs( EShowRange::ViewRange | EShowRange::WorkingRange | EShowRange::PlaybackRange, EShowRange::ViewRange | EShowRange::WorkingRange, TimeSliderControllerRef, EVisibility::Visible, NumericTypeInterface.ToSharedRef() ), SequencerWidgets.CreateTimeRangeSlider(TimeSliderControllerRef) );
124 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(5.0f, 5.0f));
127 Вызывает InModel->RefreshTracks()
129 Записывает в TrackArea значение SNew(SAnimTrackArea, InModel, TimeSliderControllerRef)
130 Записывает в Outliner значение SNew(SAnimOutliner, InModel, TrackArea.ToSharedRef()) .ExternalScrollbar(ScrollBar) .Clipping(EWidgetClipping::ClipToBounds) .FilterText_Lambda([this](){ return FilterText; })
135 Вызывает TrackArea->SetOutliner(Outliner)
137 Записывает в ColumnFillCoefficients[0] значение 0.25f
138 Записывает в ColumnFillCoefficients[1] значение 0.75f
140 Объявляет — TAttribute<float> FillCoefficient_0, FillCoefficient_1;
142 Вызывает FillCoefficient_0.Bind(TAttribute<float>::FGetter::CreateSP(this, &SAnimTimeline::GetColumnFillCoefficient, 0))
143 Вызывает FillCoefficient_1.Bind(TAttribute<float>::FGetter::CreateSP(this, &SAnimTimeline::GetColumnFillCoefficient, 1))
146 Объявляет — const int32 Column0 = 0, Column1 = 1;
147 Объявляет — const int32 Row0 = 0, Row1 = 1, Row2 = 2, Row3 = 3, Row4 = 4;
149 Объявляет — const float CommonPadding = 3.f;
150 Объявляет — const FMargin ResizeBarPadding(4.f, 0, 0, 0);
152 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillColumn(0, FillCoefficient_0) .FillColumn(1, FillCoefficient_1) // outliner search box +SGridPanel::Slot(Column0, Row0, SGridPanel::Layer(10)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("FilterTracksHint", "Filter")) .OnTextChanged(this, &SAnimTimeline::OnOutlinerSearchChanged) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(30.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ // Current Play Time SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.PlayTimeSpinBox")) .Value_Lambda([this]() -> double { return Model.Pin()->GetScrubPosition().Value; }) .OnValueChanged(this, &SAnimTimeline::SetPlayTime) .OnValueCommitted_Lambda([this](double InFrame, ETextCommit::Type) { SetPlayTime(InFrame); }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .TypeInterface(NumericTypeInterface) .Delta(this, &SAnimTimeline::GetSpinboxDelta) .LinearDeltaSensitivity(25) ] ] ] // main timeline area +SGridPanel::Slot(Column0, Row1, SGridPanel::Layer(10)) .ColumnSpan(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBorder, Outliner.ToSharedRef()) [ SNew(SHorizontalBox) // outliner tree + SHorizontalBox::Slot() .FillWidth(FillCoefficient_0) [ SNew(SBox) [ Outliner.ToSharedRef() ] ] // track area + SHorizontalBox::Slot() .FillWidth(FillCoefficient_1) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) [ TrackArea.ToSharedRef() ] ] ] ] ] +SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar ] ] ] // Transport controls +SGridPanel::Slot(Column0, Row3, SGridPanel::Layer(10)) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Layer(-1) [ SNew(SAnimTimelineTransportControls, InModel->GetPreviewScene(), InModel->GetAnimSequenceBase()) ] // Second column +SGridPanel::Slot(Column1, Row0) .Padding(ResizeBarPadding) .RowSpan(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SSpacer) ] ] +SGridPanel::Slot(Column1, Row0, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor( FLinearColor(.50f, .50f, .50f, 1.0f ) ) .Padding(0.f) .Clipping(EWidgetClipping::ClipToBounds) [ TopTimeSlider.ToSharedRef() ] ] // Overlay that draws the tick lines +SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderControllerRef) .Visibility( EVisibility::HitTestInvisible ) .DisplayScrubPosition( false ) .DisplayTickLines( true ) .Clipping(EWidgetClipping::ClipToBounds) .PaintPlaybackRangeArgs(FPaintPlaybackRangeArgs(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.f)) ] // Overlay that draws the scrub position +SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(20)) .Padding(ResizeBarPadding) [ SNew(SAnimTimelineOverlay, TimeSliderControllerRef) .Visibility( EVisibility::HitTestInvisible ) .DisplayScrubPosition( true ) .DisplayTickLines( false ) .Clipping(EWidgetClipping::ClipToBounds) ] // play range slider +SGridPanel::Slot(Column1, Row3, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor( FLinearColor(0.5f, 0.5f, 0.5f, 1.0f ) ) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ BottomTimeRange ] ] ] +SOverlay::Slot() [ // track area virtual splitter overlay SNew(SAnimTimelineSplitterOverlay) .Style(FAppStyle::Get(), "AnimTimeline.Outliner.Splitter") .Visibility(EVisibility::SelfHitTestInvisible) + SSplitter::Slot() .Value(FillCoefficient_0) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SAnimTimeline::OnColumnFillCoefficientChanged, 0)) [ SNew(SSpacer) ] + SSplitter::Slot() .Value(FillCoefficient_1) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SAnimTimeline::OnColumnFillCoefficientChanged, 1)) [ SNew(SSpacer) ] ] ] ] ]
```

<a id="sym-1068627"></a>

## SAnimTimeline::Construct::__anonf1a634770102

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 61 · function

```
SAnimTimeline::Construct::__anonf1a634770102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [WeakModel]
61 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-1068628"></a>

## SAnimTimeline::Construct::__anonf1a634770202

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 64 · function

```
SAnimTimeline::Construct::__anonf1a634770202()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — []
65 Возвращает GetDefault<UPersonaOptions>()->TimelineDisplayFormat
```

<a id="sym-1068629"></a>

## SAnimTimeline::Construct::__anonf1a634770302

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 69 · function

```
SAnimTimeline::Construct::__anonf1a634770302()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает GetDefault<UPersonaOptions>()->TimelineDisplayFormat == EFrameNumberDisplayFormats::Frames ? EFrameNumberDisplayFormats::Seconds : EFrameNumberDisplayFormats::Frames
```

<a id="sym-1068630"></a>

## SAnimTimeline::Construct::__anonf1a634770402

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 74 · function

```
SAnimTimeline::Construct::__anonf1a634770402()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Возвращает FFrameRate(Model.Pin()->GetTickResolution(), 1)
```

<a id="sym-1068631"></a>

## SAnimTimeline::Construct::__anonf1a634770502

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 79 · function

```
SAnimTimeline::Construct::__anonf1a634770502()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает Model.Pin()->GetFrameRate()
```

<a id="sym-1068632"></a>

## SAnimTimeline::Construct::__anonf1a634770602

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 89 · function

```
SAnimTimeline::Construct::__anonf1a634770602()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [WeakModel]
89 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetScrubPosition() : FFrameTime(0)
```

<a id="sym-1068633"></a>

## SAnimTimeline::Construct::__anonf1a634770702

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 91 · function

```
SAnimTimeline::Construct::__anonf1a634770702()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [WeakModel]
91 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-1068634"></a>

## SAnimTimeline::Construct::__anonf1a634770802

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 92 · function

```
SAnimTimeline::Construct::__anonf1a634770802()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [WeakModel]
92 Возвращает WeakModel.IsValid() ? WeakModel.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-1068635"></a>

## SAnimTimeline::Construct::__anonf1a634770902

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 133 · function

```
SAnimTimeline::Construct::__anonf1a634770902()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает FilterText
```

<a id="sym-1068636"></a>

## SAnimTimeline::Construct::__anonf1a634770a02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 195 · function

```
double SAnimTimeline::Construct::__anonf1a634770a02()
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [this]
196 Возвращает Model.Pin()->GetScrubPosition().Value
```

<a id="sym-1068637"></a>

## SAnimTimeline::Construct::__anonf1a634770b02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 200 · function

```
SAnimTimeline::Construct::__anonf1a634770b02(double InFrame, ETextCommit::Type)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this]
201 Вызывает SetPlayTime(InFrame)
```

<a id="sym-1068638"></a>

## SAnimTimeline::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 359 · function

```
FReply SAnimTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 359–490

```
361 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
363   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
365   Объявляет — const bool bCloseAfterSelection = true;
366   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, Model.Pin()->GetCommandList());
368   Вызывает MenuBuilder.BeginSection("SelectionEdit", LOCTEXT("TimelineSelectionEditSection", "Selection Edit"))
370   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
372   Вызывает MenuBuilder.EndSection()
374   Вызывает MenuBuilder.BeginSection("SnapOptions", LOCTEXT("SnapOptions", "Snapping"))
376   Вызывает MenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().SnapToFrames)
377   Если (GetDefault<UPersonaOptions>()->bExposeNotifiesUICommands)
379     Вызывает MenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().SnapToNotifies)
381   Вызывает MenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().SnapToCompositeSegments)
382   Вызывает MenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().SnapToMontageSections)
384   Вызывает MenuBuilder.EndSection()
386   Вызывает MenuBuilder.BeginSection("TimelineOptions", LOCTEXT("TimelineOptions", "Timeline Options") )
388   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TimeFormat", "Time Format"), LOCTEXT("TimeFormatTooltip", "Choose the format of times we display in the timeline"), FNewMenuDelegate::CreateLambda([](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection("TimeFormat", LOCTEXT("TimeFormat", "Time Format") ); { InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplaySeconds); InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplayFrames); } InMenuBuilder.EndSection(); InMenuBuilder.BeginSection("TimelineAdditional", LOCTEXT("TimelineAdditional", "Additional Display") ); { InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplayPercentage); InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplaySecondaryFormat); } InMenuBuilder.EndSection(); }) )
409   Вызывает MenuBuilder.EndSection()
411   Объявляет — const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Model.Pin()->GetAnimSequenceBase());
412   Если ( AnimSequence )
414     Объявляет — FFrameTime MouseTime = TimeSliderController->GetFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition());
415     Объявляет — const float CurrentFrameTime = static_cast<float>(MouseTime.AsDecimal() / static_cast<double>(Model.Pin()->GetTickResolution()));
416     Объявляет — const float SequenceLength = AnimSequence->GetPlayLength();
418     Объявляет — const FFrameTime MouseFrameTime = TimeSliderController->GetFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition());
419     Объявляет — const FFrameTime AssetFrameTime = ConvertFrameTime(MouseFrameTime, FFrameRate(Model.Pin()->GetTickResolution(), 1), Model.Pin()->GetFrameRate());
420     Объявляет — const FFrameNumber RoundedAssetFrame = AssetFrameTime.RoundToFrame();
421     Объявляет — const int32 NumKeys = AnimSequence->GetNumberOfSampledKeys();
423     Вызывает MenuBuilder.BeginSection("SequenceEditingContext", LOCTEXT("SequenceEditing", "Sequence Editing") )
425     Объявляет — FUIAction Action;
426     Объявляет — FText Label;
430     Если (RoundedAssetFrame > 0)
433       Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnCropAnimSequence, true, RoundedAssetFrame))
434       Записывает в Label значение FText::Format(LOCTEXT("RemoveTillFrame", "Remove frames in range 0 to {0}"), FText::AsNumber(RoundedAssetFrame.Value))
435       Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("RemoveBefore_ToolTip", "Remove sequence before current position"), FSlateIcon(), Action)
438     Объявляет — const FFrameNumber NextFrameNumber = RoundedAssetFrame.Value + 1;
442     Если (NextFrameNumber < NumKeys)
444       Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnCropAnimSequence, false, NextFrameNumber))
445       Записывает в Label значение FText::Format(LOCTEXT("RemoveFromFrame", "Remove frames in range {0} to {1}"), FText::AsNumber(NextFrameNumber.Value), FText::AsNumber(NumKeys - 1))
446       Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("RemoveAfter_ToolTip", "Remove sequence after current position"), FSlateIcon(), Action)
449     Вызывает MenuBuilder.AddMenuSeparator()
453     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnPromptUserForNumberOfFrames, WidgetPath, TFunction<void(const int32)>([this, RoundedAssetFrame](const int32 NumberOfFrames) { OnInsertAnimSequence(true, RoundedAssetFrame.Value, NumberOfFrames); })))
454     Записывает в Label значение FText::Format(LOCTEXT("InsertBeforeCurrentFrame", "Insert frames before {0}"), FText::AsNumber(RoundedAssetFrame.Value))
455     Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("InsertBefore_ToolTip", "Insert a frame before current position"), FSlateIcon(), Action)
457     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnPromptUserForNumberOfFrames, WidgetPath, TFunction<void(const int32)>([this, RoundedAssetFrame](const int32 NumberOfFrames) { OnInsertAnimSequence(false, RoundedAssetFrame.Value, NumberOfFrames); })))
458     Записывает в Label значение FText::Format(LOCTEXT("InsertAfterCurrentFrame", "Insert frames after {0}"), FText::AsNumber(RoundedAssetFrame.Value))
459     Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("InsertAfter_ToolTip", "Insert a frame after current position"), FSlateIcon(), Action)
461     Вызывает MenuBuilder.AddMenuSeparator()
464     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnPromptUserForNumberOfFrames, WidgetPath, TFunction<void(const int32)>([this](const int32 NumberOfFrames) { OnAppendAnimSequence(true, NumberOfFrames); })))
465     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AppendBegin", "Add frames to start of sequence"), LOCTEXT("AppendBegin_ToolTip", "Adds user provided number of frames at the start of the sequence"), FSlateIcon(), Action)
467     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnPromptUserForNumberOfFrames, WidgetPath, TFunction<void(const int32)>([this](const int32 NumberOfFrames) { OnAppendAnimSequence(false, NumberOfFrames); })))
468     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AppendEnd", "Append frames at end of sequence"), LOCTEXT("AppendEnd_ToolTip", "AAdds user provided number of frames at the end of the sequence"), FSlateIcon(), Action)
470     Вызывает MenuBuilder.AddMenuSeparator()
472     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnReZeroAnimSequence, RoundedAssetFrame.Value))
473     Записывает в Label значение FText::Format(LOCTEXT("ReZeroAtFrame", "Re-zero at frame {0}"), FText::AsNumber(RoundedAssetFrame.Value))
474     Вызывает MenuBuilder.AddMenuEntry(Label, FText::Format(LOCTEXT("ReZeroAtFrame_ToolTip", "Resets the root track to (0, 0, 0) at frame {0} and apply the difference to all root transform of the sequence. It moves whole sequence to the amount of current root transform."), FText::AsNumber(RoundedAssetFrame.Value)), FSlateIcon(), Action)
476     Объявляет — const int32 FrameNumberForCurrentTime = INDEX_NONE;
477     Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SAnimTimeline::OnReZeroAnimSequence, FrameNumberForCurrentTime))
478     Записывает в Label значение LOCTEXT("ReZeroAtCurrentTime", "Re-zero at current time")
479     Вызывает MenuBuilder.AddMenuEntry(Label, LOCTEXT("ReZeroAtCurrentTime_ToolTip", "Resets the root track to (0, 0, 0) at the animation scrub time and apply the difference to all root transform of the sequence. It moves whole sequence to the amount of current root transform."), FSlateIcon(), Action)
481     Вызывает MenuBuilder.EndSection()
484   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
486   Возвращает FReply::Handled()
489 Возвращает FReply::Unhandled()
```

<a id="sym-1068639"></a>

## SAnimTimeline::OnMouseButtonUp::__anonf1a634770c02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 392 · function

```
SAnimTimeline::OnMouseButtonUp::__anonf1a634770c02(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 392–406

```
391 Захват лямбды — []
393 Вызывает InMenuBuilder.BeginSection("TimeFormat", LOCTEXT("TimeFormat", "Time Format") )
395 Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplaySeconds)
396 Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplayFrames)
398 Вызывает InMenuBuilder.EndSection()
400 Вызывает InMenuBuilder.BeginSection("TimelineAdditional", LOCTEXT("TimelineAdditional", "Additional Display") )
402 Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplayPercentage)
403 Вызывает InMenuBuilder.AddMenuEntry(FAnimSequenceTimelineCommands::Get().DisplaySecondaryFormat)
405 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1068640"></a>

## SAnimTimeline::OnMouseButtonUp::__anonf1a634770d02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 453 · function

```
SAnimTimeline::OnMouseButtonUp::__anonf1a634770d02(const int32 NumberOfFrames)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this, RoundedAssetFrame]
453 Вызывает OnInsertAnimSequence(true, RoundedAssetFrame.Value, NumberOfFrames)
```

<a id="sym-1068641"></a>

## SAnimTimeline::OnMouseButtonUp::__anonf1a634770e02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 457 · function

```
SAnimTimeline::OnMouseButtonUp::__anonf1a634770e02(const int32 NumberOfFrames)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [this, RoundedAssetFrame]
457 Вызывает OnInsertAnimSequence(false, RoundedAssetFrame.Value, NumberOfFrames)
```

<a id="sym-1068642"></a>

## SAnimTimeline::OnMouseButtonUp::__anonf1a634770f02

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 464 · function

```
SAnimTimeline::OnMouseButtonUp::__anonf1a634770f02(const int32 NumberOfFrames)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [this]
464 Вызывает OnAppendAnimSequence(true, NumberOfFrames)
```

<a id="sym-1068643"></a>

## SAnimTimeline::OnMouseButtonUp::__anonf1a634771002

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 467 · function

```
SAnimTimeline::OnMouseButtonUp::__anonf1a634771002(const int32 NumberOfFrames)
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [this]
467 Вызывает OnAppendAnimSequence(false, NumberOfFrames)
```

<a id="sym-1068644"></a>

## SAnimTimeline::OnCropAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 492 · function

```
void SAnimTimeline::OnCropAnimSequence(bool bFromStart,FFrameNumber StartFrame)
```

AST · строки 492–521

```
494 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
495 Если (PreviewInstance)
497   Если (PreviewInstance->GetCurrentAsset())
499     Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>( PreviewInstance->GetCurrentAsset() );
500     Если ( AnimSequence )
502       Объявляет — const FScopedTransaction Transaction( LOCTEXT("CropAnimSequence", "Crop Animation Sequence") );
505       Вызывает PreviewInstance->Modify()
508       Вызывает AnimSequence->Modify()
510       Объявляет — const TRange<FFrameNumber> TrimRange(TRangeBound<FFrameNumber>::Inclusive(bFromStart ? 0 : StartFrame), TRangeBound<FFrameNumber>::Exclusive(bFromStart ? StartFrame : AnimSequence->GetNumberOfSampledKeys()));
514       Вызывает UE::Anim::AnimationData::Trim(AnimSequence, TrimRange)
517       Вызывает PreviewInstance->SetPosition( 0.0f, false )
```

<a id="sym-1068645"></a>

## SAnimTimeline::OnAppendAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 523 · function

```
void SAnimTimeline::OnAppendAnimSequence(bool bFromStart,int32 NumOfFrames)
```

AST · строки 523–544

```
525 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
526 Если (PreviewInstance && PreviewInstance->GetCurrentAsset())
528   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset());
529   Если (AnimSequence)
531     Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertAnimSequence", "Insert Animation Sequence"));
534     Вызывает PreviewInstance->Modify()
537     Вызывает AnimSequence->Modify()
540     Объявляет — const int32 StartFrame = (bFromStart)? 0 : AnimSequence->GetDataModel()->GetNumberOfFrames() - 1;
541     Вызывает UE::Anim::AnimationData::DuplicateKeys(AnimSequence, StartFrame, NumOfFrames, StartFrame)
```

<a id="sym-1068646"></a>

## SAnimTimeline::OnInsertAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 546 · function

```
void SAnimTimeline::OnInsertAnimSequence(bool bBefore,int32 CurrentFrame,int32 NumFrames)
```

AST · строки 546–567

```
548 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
549 Если (PreviewInstance && PreviewInstance->GetCurrentAsset())
551   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset());
552   Если (AnimSequence)
554     Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertAnimSequence", "Insert Animation Sequence"));
557     Вызывает PreviewInstance->Modify()
560     Вызывает AnimSequence->Modify()
563     Объявляет — const int32 StartFrame = (bBefore)? CurrentFrame : CurrentFrame + 1;
564     Вызывает UE::Anim::AnimationData::DuplicateKeys(AnimSequence, StartFrame, NumFrames, CurrentFrame)
```

<a id="sym-1068647"></a>

## SAnimTimeline::OnReZeroAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 569 · function

```
void SAnimTimeline::OnReZeroAnimSequence(int32 FrameIndex)
```

AST · строки 569–631

```
571 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
572 Если (PreviewInstance)
574   Объявляет — UDebugSkelMeshComponent* PreviewSkelComp = Model.Pin()->GetPreviewScene()->GetPreviewMeshComponent();
576   Если (PreviewInstance->GetCurrentAsset() && PreviewSkelComp )
578     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>( PreviewInstance->GetCurrentAsset()))
580       Объявляет — const FScopedTransaction Transaction( LOCTEXT("ReZeroAnimation", "ReZero Animation Sequence"));
581       Если (const USkeleton* Skeleton = AnimSequence->GetSkeleton())
583         Объявляет — const FName RootBoneName = Skeleton->GetReferenceSkeleton().GetBoneName(0);
585         Если (AnimSequence->GetDataModel()->IsValidBoneTrackName(RootBoneName))
587           Объявляет — TArray<FVector3f> PosKeys;
588           Объявляет — TArray<FQuat4f> RotKeys;
589           Объявляет — TArray<FVector3f> ScaleKeys;
591           Объявляет — TArray<FTransform> BoneTransforms;
592           Вызывает AnimSequence->GetDataModel()->GetBoneTrackTransforms(RootBoneName, BoneTransforms)
594           Вызывает PosKeys.SetNum(BoneTransforms.Num())
595           Вызывает RotKeys.SetNum(BoneTransforms.Num())
596           Вызывает ScaleKeys.SetNum(BoneTransforms.Num())
599           Объявляет — FVector FrameTransform = FVector::ZeroVector;
600           Если (FrameIndex == INDEX_NONE)
603             Записывает в FrameTransform значение PreviewSkelComp->GetComponentSpaceTransforms()[0].GetLocation()
605           Иначе
605             Если (BoneTransforms.IsValidIndex(FrameIndex))
608               Записывает в FrameTransform значение BoneTransforms[FrameIndex].GetLocation()
611           Объявляет — FVector ApplyTranslation = -1.f * FrameTransform;
614           Объявляет — const FVector WorldApplyTranslation = PreviewSkelComp->GetComponentTransform().TransformVector(ApplyTranslation);
615           Записывает в ApplyTranslation значение PreviewSkelComp->GetComponentTransform().InverseTransformVector(WorldApplyTranslation)
617           Цикл — for(int32 KeyIndex = 0; KeyIndex < BoneTransforms.Num(); KeyIndex++)
619             Записывает в PosKeys[KeyIndex] значение FVector3f(BoneTransforms[KeyIndex].GetLocation() + ApplyTranslation)
620             Записывает в RotKeys[KeyIndex] значение FQuat4f(BoneTransforms[KeyIndex].GetRotation())
621             Записывает в ScaleKeys[KeyIndex] значение FVector3f(BoneTransforms[KeyIndex].GetScale3D())
624           Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
625           Вызывает Controller.SetBoneTrackKeys(RootBoneName, PosKeys, RotKeys, ScaleKeys)
```

<a id="sym-1068648"></a>

## SAnimTimeline::OnPromptUserForNumberOfFrames

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 633 · function

```
void SAnimTimeline::OnPromptUserForNumberOfFrames(FWidgetPath WidgetPath,TFunction<void (const int32 NumFrames)> Callback)
```

AST · строки 633–657

```
635 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("AskNumFrames", "Number of Frames to Add")) .OnTextCommitted_Lambda([Callback](const FText & InNewGroupText, ETextCommit::Type CommitInfo) { // handle only onEnter. This is a big thing to apply when implicit focus change or any other event if (CommitInfo == ETextCommit::OnEnter) { const int32 NumFrames = FMath::Clamp(FCString::Atoi(*InNewGroupText.ToString()), 0, 1000); Callback(NumFrames); FSlateApplication::Get().DismissAllMenus(); } });
649 Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), WidgetPath, TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1068649"></a>

## SAnimTimeline::OnPromptUserForNumberOfFrames::__anonf1a634771102

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 639 · function

```
SAnimTimeline::OnPromptUserForNumberOfFrames::__anonf1a634771102(const FText & InNewGroupText, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 639–647

```
638 Захват лямбды — [Callback]
641 Если (CommitInfo == ETextCommit::OnEnter)
643   Объявляет — const int32 NumFrames = FMath::Clamp(FCString::Atoi(*InNewGroupText.ToString()), 0, 1000);
644   Вызывает Callback(NumFrames)
645   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1068650"></a>

## SAnimTimeline::GetNumericTypeInterface

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 659 · function

```
TSharedRef<INumericTypeInterface<double>> SAnimTimeline::GetNumericTypeInterface() const
```

Возвращает результат NumericTypeInterface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает NumericTypeInterface.ToSharedRef()
```

<a id="sym-1068651"></a>

## ComputeGridSpacing

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 665 · function

```
bool ComputeGridSpacing(const FFrameRate & InFrameRate,float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx)
```

AST · строки 665–746

```
668 Объявляет — const bool bResult = InFrameRate.ComputeGridSpacing(PixelsPerSecond, OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx);
669 Если (!bResult || OutMajorInterval == 1.0)
671   Если (PixelsPerSecond <= 0.f)
673     Возвращает false
676   Объявляет — const int32 RoundedFPS = static_cast<int32>(FMath::RoundToInt(InFrameRate.AsDecimal()));
678   Если (RoundedFPS > 0)
681     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
685     Объявляет — const int32 Denominators[] = { 2, 3, 5 };
687     Объявляет — int32 LowestBase = RoundedFPS;
688     Цикл — for (;;)
690       Вызывает CommonBases.Add(LowestBase)
692       Если (LowestBase % 2 == 0)
692         Записывает в LowestBase значение LowestBase / 2
693       Иначе
693         Если (LowestBase % 3 == 0)
693           Записывает в LowestBase значение LowestBase / 3
694         Иначе
694           Если (LowestBase % 5 == 0)
694             Записывает в LowestBase значение LowestBase / 5
695           Иначе
697             Объявляет — int32 LowestResult = LowestBase;
698             Перебор — for(int32 Denominator : Denominators)
700               Объявляет — int32 Result = LowestBase / Denominator;
701               Если (Result > 0 && Result < LowestResult)
703                 Записывает в LowestResult значение Result
707             Если (LowestResult < LowestBase)
709               Записывает в LowestBase значение LowestResult
711             Иначе
713               Выходит из ближайшего цикла или switch — break;
719     Вызывает Algo::Reverse(CommonBases)
721     Объявляет — const int32 Scale = static_cast<int32>(FMath::CeilToInt(DesiredMajorTickPx / PixelsPerSecond * InFrameRate.AsDecimal()));
722     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num()-1);
723     Объявляет — const int32 Base = CommonBases[BaseIndex];
725     Объявляет — const int32 MajorIntervalFrames = FMath::CeilToInt(Scale / static_cast<float>(Base)) * Base;
726     Записывает в OutMajorInterval значение MajorIntervalFrames * InFrameRate.AsInterval()
729     Записывает в OutMinorDivisions значение 0
730     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
732       Если (Base % CommonBases[DivIndex] == 0)
734         Объявляет — const int32 MinorDivisions = MajorIntervalFrames/CommonBases[DivIndex];
735         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
737           Записывает в OutMinorDivisions значение MinorDivisions
738           Выходит из ближайшего цикла или switch — break;
745 Возвращает OutMajorInterval != 0
```

<a id="sym-1068652"></a>

## SAnimTimeline::GetGridMetrics

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 748 · function

```
bool SAnimTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

AST · строки 748–775

```
750 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
751 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
753 Объявляет — const FFrameRate DisplayRate = Model.Pin()->GetFrameRate();
754 Объявляет — const double BiggestTime = ViewRange.Get().GetUpperBoundValue();
755 Объявляет — const FString TickString = NumericTypeInterface->ToString((BiggestTime * DisplayRate).FrameNumber.Value);
756 Объявляет — const FVector2D MaxTextSize = FontMeasureService->Measure(TickString, SmallLayoutFont);
758 Объявляет — constexpr float MajorTickMultiplier = 2.f;
760 Объявляет — const float MinTickPx = static_cast<float>(MaxTextSize.X) + 5.f;
761 Объявляет — const float DesiredMajorTickPx = static_cast<float>(MaxTextSize.X) * MajorTickMultiplier;
763 Если (PhysicalWidth > 0 && DisplayRate.AsDecimal() > 0)
765   Возвращает ComputeGridSpacing( DisplayRate, static_cast<float>(PhysicalWidth / ViewRange.Get().Size<double>()), OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx)
774 Возвращает false
```

<a id="sym-1068653"></a>

## SAnimTimeline::GetTimeSliderController

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 777 · function

```
TSharedPtr<ITimeSliderController> SAnimTimeline::GetTimeSliderController() const
```

AST · строки 777–780

```
779 Возвращает TimeSliderController
```

<a id="sym-1068654"></a>

## SAnimTimeline::OnOutlinerSearchChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 782 · function

```
void SAnimTimeline::OnOutlinerSearchChanged(const FText & Filter)
```

AST · строки 782–787

```
784 Записывает в FilterText значение Filter
786 Вызывает Outliner->RefreshFilter()
```

<a id="sym-1068655"></a>

## SAnimTimeline::OnColumnFillCoefficientChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 789 · function

```
void SAnimTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

AST · строки 789–792

```
791 Записывает в ColumnFillCoefficients[ColumnIndex] значение FillCoefficient
```

<a id="sym-1068656"></a>

## SAnimTimeline::HandleKeyComplete

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 794 · function

```
void SAnimTimeline::HandleKeyComplete()
```

AST · строки 794–797

```
796 Вызывает Model.Pin()->RefreshTracks()
```

<a id="sym-1068657"></a>

## SAnimTimeline::GetPreviewInstance

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 799 · function

```
class:UAnimSingleNodeInstance * SAnimTimeline::GetPreviewInstance() const
```

AST · строки 799–803

```
801 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = Model.Pin()->GetPreviewScene()->GetPreviewMeshComponent();
802 Возвращает PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn()? PreviewMeshComponent->PreviewInstance : nullptr
```

<a id="sym-1068658"></a>

## SAnimTimeline::HandleScrubPositionChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 805 · function

```
void SAnimTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

AST · строки 805–816

```
807 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
809   Если (PreviewInstance->IsPlaying())
811     Вызывает PreviewInstance->SetPlaying(false)
815 Вызывает Model.Pin()->SetScrubPosition(NewScrubPosition)
```

<a id="sym-1068659"></a>

## SAnimTimeline::GetSpinboxDelta

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 818 · function

```
double SAnimTimeline::GetSpinboxDelta() const
```

AST · строки 818–821

```
820 Возвращает FFrameRate(Model.Pin()->GetTickResolution(), 1).AsDecimal() * Model.Pin()->GetFrameRate().AsInterval()
```

<a id="sym-1068660"></a>

## SAnimTimeline::SetPlayTime

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.cpp, строка 823 · function

```
void SAnimTimeline::SetPlayTime(double InFrameTime)
```

AST · строки 823–830

```
825 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
827   Вызывает PreviewInstance->SetPlaying(false)
828   Вызывает PreviewInstance->SetPosition(static_cast<float>(InFrameTime / static_cast<double>(Model.Pin()->GetTickResolution())))
```

<a id="sym-1068661"></a>

## SAnimTimeline::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 28 · function

```
SAnimTimeline::SLATE_BEGIN_ARGS(SAnimTimeline)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1068662"></a>

## SAnimTimeline::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 46 · prototype

```
void SAnimTimeline::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068626)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InModel The model for the anim timeline
```

<a id="sym-1068663"></a>

## SAnimTimeline::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 49 · prototype

```
FReply SAnimTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068638)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1068664"></a>

## SAnimTimeline::GetGridMetrics

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 52 · prototype

```
bool SAnimTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068652)

Комментарий исходника

```
Compute a major grid interval and number of minor divisions to display
```

<a id="sym-1068665"></a>

## SAnimTimeline::GetTimeSliderController

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 55 · prototype

```
TSharedPtr<ITimeSliderController> SAnimTimeline::GetTimeSliderController() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068653)

Комментарий исходника

```
Get the time slider controller
```

<a id="sym-1068666"></a>

## SAnimTimeline::GetColumnFillCoefficient

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 61 · function

```
float SAnimTimeline::GetColumnFillCoefficient(int32 ColumnIndex) const
```

Возвращает результат индексирования ColumnFillCoefficients значением ColumnIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ColumnFillCoefficients.

AST · строки 61–64

```
63 Возвращает ColumnFillCoefficients[ColumnIndex]
```

<a id="sym-1068667"></a>

## SAnimTimeline::GetNumericTypeInterface

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 67 · prototype

```
TSharedRef<INumericTypeInterface<double>> SAnimTimeline::GetNumericTypeInterface() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068650)

Комментарий исходника

```
Get numeric Type interface for converting between frame numbers and display formats.
```

<a id="sym-1068668"></a>

## SAnimTimeline::OnOutlinerSearchChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 70 · prototype

```
void SAnimTimeline::OnOutlinerSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068654)

Комментарий исходника

```
Called when the outliner search terms change
```

<a id="sym-1068669"></a>

## SAnimTimeline::OnColumnFillCoefficientChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 73 · prototype

```
void SAnimTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068655)

Комментарий исходника

```
Called when a column fill percentage is changed by a splitter slot.
```

<a id="sym-1068670"></a>

## SAnimTimeline::HandleKeyComplete

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 76 · prototype

```
void SAnimTimeline::HandleKeyComplete()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068656)

Комментарий исходника

```
Handles an additive layer key being set
```

<a id="sym-1068671"></a>

## SAnimTimeline::GetPreviewInstance

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 78 · prototype

```
UAnimSingleNodeInstance * SAnimTimeline::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068657)

<a id="sym-1068672"></a>

## SAnimTimeline::HandleScrubPositionChanged

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 82 · prototype

```
void SAnimTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068658)

<a id="sym-1068673"></a>

## SAnimTimeline::OnCropAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 84 · prototype

```
void SAnimTimeline::OnCropAnimSequence(bool bFromStart,FFrameNumber StartFrame)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068644)

<a id="sym-1068674"></a>

## SAnimTimeline::OnAppendAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 86 · prototype

```
void SAnimTimeline::OnAppendAnimSequence(bool bFromStart,int32 NumOfFrames)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068645)

<a id="sym-1068675"></a>

## SAnimTimeline::OnInsertAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 88 · prototype

```
void SAnimTimeline::OnInsertAnimSequence(bool bBefore,int32 CurrentFrame,int32 NumFrames)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068646)

<a id="sym-1068676"></a>

## SAnimTimeline::OnReZeroAnimSequence

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 90 · prototype

```
void SAnimTimeline::OnReZeroAnimSequence(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068647)

<a id="sym-1068677"></a>

## SAnimTimeline::OnPromptUserForNumberOfFrames

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 92 · prototype

```
void SAnimTimeline::OnPromptUserForNumberOfFrames(FWidgetPath WidgetPath,TFunction<void (const int32 NumFrames)> Callback)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068648)

<a id="sym-1068678"></a>

## SAnimTimeline::GetSpinboxDelta

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 93 · prototype

```
double SAnimTimeline::GetSpinboxDelta() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068659)

<a id="sym-1068679"></a>

## SAnimTimeline::SetPlayTime

Source/Editor/Persona/Private/AnimTimeline/SAnimTimeline.h, строка 95 · prototype

```
void SAnimTimeline::SetPlayTime(double InFrameTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068660)

<a id="sym-1068680"></a>

## SAnimTimelineOverlay::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineOverlay.cpp, строка 13 · function

```
int32 SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 13–27

```
15 Объявляет — FPaintViewAreaArgs PaintArgs;
16 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
17 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
19 Если (PaintPlaybackRangeArgs.IsSet())
21   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
24 Вызывает TimeSliderController->OnPaintViewArea( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled( bParentEnabled ), PaintArgs )
26 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
```

<a id="sym-1068681"></a>

## SAnimTimelineOverlay::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineOverlay.h, строка 25 · function

```
SAnimTimelineOverlay::SLATE_BEGIN_ARGS(SAnimTimelineOverlay)
```

AST · строки 25–28

```
26 Инициализирует — : _DisplayTickLines( true ) , _DisplayScrubPosition( false )
28 Пустое тело функции.
```

<a id="sym-1068682"></a>

## SAnimTimelineOverlay::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineOverlay.h, строка 30 · function

```
SAnimTimelineOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 30–42

```
38 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
39 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
40 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
41 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-1068683"></a>

## SAnimTimelineOverlay::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineOverlay.h, строка 46 · prototype

```
int32 SAnimTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068680)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1068684"></a>

## SAnimTimelineSplitterOverlay::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 22 · function

```
void SAnimTimelineSplitterOverlay::Construct(const FArguments & InArgs)
```

AST · строки 22–42

```
24 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
26 Записывает в Splitter значение SArgumentNew(InArgs, SSplitter)
27 Вызывает Splitter->SetVisibility(EVisibility::HitTestInvisible)
28 Операция — AddSlot() [ Splitter.ToSharedRef() ]
33 Цикл — for (int32 Index = 0; Index < Splitter->GetChildren()->Num() - 1; ++Index)
35   Операция — AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SAnimTimelineSplitterOverlay::GetSplitterHandlePadding, Index))) [ SNew(SBox) .Visibility(EVisibility::Visible) ]
```

<a id="sym-1068685"></a>

## SAnimTimelineSplitterOverlay::OnArrangeChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 44 · function

```
void SAnimTimelineSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 44–77

```
46 Объявляет — FArrangedChildren SplitterChildren(ArrangedChildren.GetFilter());
47 Вызывает Splitter->ArrangeChildren(AllottedGeometry, SplitterChildren)
49 Вызывает SlotPadding.Reset()
51 Цикл — for (int32 Index = 0; Index < SplitterChildren.Num() - 1; ++Index)
53   Объявляет — const auto& ThisGeometry = SplitterChildren[Index].Geometry;
54   Объявляет — const auto& NextGeometry = SplitterChildren[Index + 1].Geometry;
56   Если (Splitter->GetOrientation() == EOrientation::Orient_Horizontal)
58     Вызывает SlotPadding.Add(FMargin( ThisGeometry.Position.X + static_cast<float>(ThisGeometry.GetLocalSize().X), 0, static_cast<float>(AllottedGeometry.Size.X) - NextGeometry.Position.X, 0) )
65   Иначе
67     Вызывает SlotPadding.Add(FMargin( 0, ThisGeometry.Position.Y + static_cast<float>(ThisGeometry.GetLocalSize().Y), 0, static_cast<float>(AllottedGeometry.Size.Y) - NextGeometry.Position.Y) )
76 Вызывает SOverlay::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1068686"></a>

## SAnimTimelineSplitterOverlay::GetSplitterHandlePadding

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 79 · function

```
FMargin SAnimTimelineSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

AST · строки 79–87

```
81 Если (SlotPadding.IsValidIndex(Index))
83   Возвращает SlotPadding[Index]
86 Возвращает 0.f
```

<a id="sym-1068687"></a>

## SAnimTimelineSplitterOverlay::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 89 · function

```
FCursorReply SAnimTimelineSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат Splitter->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Splitter->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-1068688"></a>

## SAnimTimelineSplitterOverlay::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 94 · function

```
FReply SAnimTimelineSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 94–104

```
96 Объявляет — FReply Reply = Splitter->OnMouseButtonDown(MyGeometry, MouseEvent);
97 Если (Reply.GetMouseCaptor().IsValid())
100   Вызывает Reply.CaptureMouse( SharedThis(this) )
101   Вызывает SetVisibility(EVisibility::Visible)
103 Возвращает Reply
```

<a id="sym-1068689"></a>

## SAnimTimelineSplitterOverlay::OnMouseCaptureLost

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 106 · function

```
void SAnimTimelineSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 106–110

```
108 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
109 Вызывает SOverlay::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1068690"></a>

## SAnimTimelineSplitterOverlay::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 112 · function

```
FReply SAnimTimelineSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 112–120

```
114 Объявляет — FReply Reply = Splitter->OnMouseButtonUp(MyGeometry, MouseEvent);
115 Если (Reply.ShouldReleaseMouse())
117   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
119 Возвращает Reply
```

<a id="sym-1068691"></a>

## SAnimTimelineSplitterOverlay::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 122 · function

```
FReply SAnimTimelineSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Splitter->OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1068692"></a>

## SAnimTimelineSplitterOverlay::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.cpp, строка 127 · function

```
void SAnimTimelineSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Возвращает результат Splitter->OnMouseLeave с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Splitter->OnMouseLeave(MouseEvent)
```

<a id="sym-1068693"></a>

## SAnimTimelineSplitterOverlay::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 25 · prototype

```
void SAnimTimelineSplitterOverlay::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068684)

<a id="sym-1068694"></a>

## SAnimTimelineSplitterOverlay::OnArrangeChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 28 · prototype

```
void SAnimTimelineSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068685)

Комментарий исходника

```
SwWidget interface
```

<a id="sym-1068695"></a>

## SAnimTimelineSplitterOverlay::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 29 · prototype

```
FCursorReply SAnimTimelineSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068687)

<a id="sym-1068696"></a>

## SAnimTimelineSplitterOverlay::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 30 · prototype

```
FReply SAnimTimelineSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068688)

<a id="sym-1068697"></a>

## SAnimTimelineSplitterOverlay::OnMouseCaptureLost

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 31 · prototype

```
void SAnimTimelineSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068689)

<a id="sym-1068698"></a>

## SAnimTimelineSplitterOverlay::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 32 · prototype

```
FReply SAnimTimelineSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068690)

<a id="sym-1068699"></a>

## SAnimTimelineSplitterOverlay::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 33 · prototype

```
FReply SAnimTimelineSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068691)

<a id="sym-1068700"></a>

## SAnimTimelineSplitterOverlay::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 34 · prototype

```
void SAnimTimelineSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068692)

<a id="sym-1068701"></a>

## SAnimTimelineSplitterOverlay::GetSplitterHandlePadding

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineSplitterOverlay.h, строка 37 · prototype

```
FMargin SAnimTimelineSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068686)

<a id="sym-1068702"></a>

## SAnimTimelineTransportControls::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 19 · function

```
void SAnimTimelineTransportControls::Construct(const FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,UAnimSequenceBase * InAnimSequenceBase)
```

AST · строки 19–88

```
21 Записывает в WeakPreviewScene значение InPreviewScene
22 Записывает в AnimSequenceBase значение InAnimSequenceBase
24 Вызывает check(AnimSequenceBase)
26 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
28 Объявляет — FTransportControlArgs TransportControlArgs;
29 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward)
30 Записывает в TransportControlArgs.OnRecord значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Record)
31 Записывает в TransportControlArgs.OnBackwardPlay значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Backward)
32 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward_Step)
33 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Backward_Step)
34 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Forward_End)
35 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_Backward_End)
36 Записывает в TransportControlArgs.OnToggleLooping значение FOnClicked::CreateSP(this, &SAnimTimelineTransportControls::OnClick_ToggleLoop)
37 Записывает в TransportControlArgs.OnGetLooping значение FOnGetLooping::CreateSP(this, &SAnimTimelineTransportControls::IsLoopStatusOn)
38 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &SAnimTimelineTransportControls::GetPlaybackMode)
39 Записывает в TransportControlArgs.OnGetRecording значение FOnGetRecording::CreateSP(this, &SAnimTimelineTransportControls::IsRecording)
41 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
43 Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.0) [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ] ]
56 Если (TSharedPtr<FAnimationEditorPreviewScene> PreviewScene = StaticCastSharedPtr<FAnimationEditorPreviewScene>(WeakPreviewScene.Pin()))
59   Объявляет — const FName TimelinePlaybackMenu = "AnimationEditor.Timeline.PlaybackMenu";
60   Если (!UToolMenus::Get()->IsMenuRegistered(TimelinePlaybackMenu))
62     Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu( TimelinePlaybackMenu, NAME_None, EMultiBoxType::SlimHorizontalToolBar, false ))
66       Объявляет — FToolMenuSection& UnnamedSection = Menu->AddSection(NAME_None);
67       Вызывает UnnamedSection.AddEntry(UE::AnimationEditor::CreatePlaybackSubmenu())
71   Объявляет — FToolMenuContext MenuContext;
73   Вызывает MenuContext.AppendCommandList(PreviewScene->GetCommandList())
74   Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
75   Записывает в ContextObject->PersonaPreviewScene значение PreviewScene
76   Вызывает MenuContext.AddObject(ContextObject)
80   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .FillWidth(0.4) [ UToolMenus::Get()->GenerateWidget(TimelinePlaybackMenu, MenuContext) ]
```

<a id="sym-1068703"></a>

## SAnimTimelineTransportControls::GetPreviewInstance

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 90 · function

```
UAnimSingleNodeInstance * SAnimTimelineTransportControls::GetPreviewInstance() const
```

AST · строки 90–94

```
92 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
93 Возвращает PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn()? PreviewMeshComponent->PreviewInstance : nullptr
```

<a id="sym-1068704"></a>

## SAnimTimelineTransportControls::OnClick_Forward_Step

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 96 · function

```
FReply SAnimTimelineTransportControls::OnClick_Forward_Step()
```

AST · строки 96–124

```
98 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
100 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
102   Объявляет — bool bShouldStepCloth = FMath::Abs(PreviewInstance->GetLength() - PreviewInstance->GetCurrentTime()) > SMALL_NUMBER;
104   Вызывает PreviewInstance->SetPlaying(false)
105   Вызывает PreviewInstance->StepForward()
107   Если (SMC && bShouldStepCloth)
109     Записывает в SMC->bPerformSingleClothingTick значение true
112 Иначе
112   Если (SMC)
114     Объявляет — const UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimSequenceBase);
115     Объявляет — const FFrameRate TargetFramerate = AnimSequence ? AnimSequence->GetSamplingFrameRate() : FFrameRate(30, 1);
118     Записывает в SMC->GlobalAnimRateScale значение 1.0f
119     Вызывает SMC->TickAnimation(static_cast<float>(TargetFramerate.AsInterval()), false)
120     Записывает в SMC->GlobalAnimRateScale значение 0.0f
123 Возвращает FReply::Handled()
```

<a id="sym-1068705"></a>

## SAnimTimelineTransportControls::OnClick_Forward_End

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 126 · function

```
FReply SAnimTimelineTransportControls::OnClick_Forward_End()
```

AST · строки 126–136

```
128 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
129 Если (PreviewInstance)
131   Вызывает PreviewInstance->SetPlaying(false)
132   Вызывает PreviewInstance->SetPosition(PreviewInstance->GetLength(), false)
135 Возвращает FReply::Handled()
```

<a id="sym-1068706"></a>

## SAnimTimelineTransportControls::OnClick_Backward_Step

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 138 · function

```
FReply SAnimTimelineTransportControls::OnClick_Backward_Step()
```

AST · строки 138–155

```
140 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
141 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
142 Если (PreviewInstance)
144   Объявляет — bool bShouldStepCloth = PreviewInstance->GetCurrentTime() > SMALL_NUMBER;
146   Вызывает PreviewInstance->SetPlaying(false)
147   Вызывает PreviewInstance->StepBackward()
149   Если (SMC && bShouldStepCloth)
151     Записывает в SMC->bPerformSingleClothingTick значение true
154 Возвращает FReply::Handled()
```

<a id="sym-1068707"></a>

## SAnimTimelineTransportControls::OnClick_Backward_End

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 157 · function

```
FReply SAnimTimelineTransportControls::OnClick_Backward_End()
```

AST · строки 157–166

```
159 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
160 Если (PreviewInstance)
162   Вызывает PreviewInstance->SetPlaying(false)
163   Вызывает PreviewInstance->SetPosition(0.f, false)
165 Возвращает FReply::Handled()
```

<a id="sym-1068708"></a>

## SAnimTimelineTransportControls::OnClick_Forward

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 168 · function

```
FReply SAnimTimelineTransportControls::OnClick_Forward()
```

AST · строки 168–216

```
170 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
171 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
173 Если (PreviewInstance)
175   Объявляет — bool bIsReverse = PreviewInstance->IsReverse();
176   Объявляет — bool bIsPlaying = PreviewInstance->IsPlaying();
178   Если (bIsReverse && bIsPlaying)
180     Вызывает PreviewInstance->SetReverse(false)
183   Иначе
183     Если (bIsPlaying)
185       Вызывает PreviewInstance->SetPlaying(false)
187       Если (SMC && SMC->bPauseClothingSimulationWithAnim)
189         Вызывает SMC->SuspendClothingSimulation()
193     Иначе
196       Если ( PreviewInstance->GetCurrentTime() >= AnimSequenceBase->GetPlayLength() )
198         Вызывает PreviewInstance->SetPosition(0.0f, false)
201       Вызывает PreviewInstance->SetReverse(false)
202       Вызывает PreviewInstance->SetPlaying(true)
204       Если (SMC && SMC->bPauseClothingSimulationWithAnim)
206         Вызывает SMC->ResumeClothingSimulation()
210 Иначе
210   Если (SMC)
212     Записывает в SMC->GlobalAnimRateScale значение (SMC->GlobalAnimRateScale > 0.0f) ? 0.0f : 1.0f
215 Возвращает FReply::Handled()
```

<a id="sym-1068709"></a>

## SAnimTimelineTransportControls::OnClick_Backward

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 218 · function

```
FReply SAnimTimelineTransportControls::OnClick_Backward()
```

AST · строки 218–247

```
220 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
221 Если (PreviewInstance)
223   Объявляет — bool bIsReverse = PreviewInstance->IsReverse();
224   Объявляет — bool bIsPlaying = PreviewInstance->IsPlaying();
226   Если (!bIsReverse && bIsPlaying)
228     Вызывает PreviewInstance->SetReverse(true)
230   Иначе
230     Если (bIsPlaying)
232       Вызывает PreviewInstance->SetPlaying(false)
234     Иначе
237       Если ( PreviewInstance->GetCurrentTime() <= 0.0f )
239         Вызывает PreviewInstance->SetPosition(AnimSequenceBase->GetPlayLength(), false)
242       Вызывает PreviewInstance->SetPlaying(true)
243       Вызывает PreviewInstance->SetReverse(true)
246 Возвращает FReply::Handled()
```

<a id="sym-1068710"></a>

## SAnimTimelineTransportControls::OnClick_ToggleLoop

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 249 · function

```
FReply SAnimTimelineTransportControls::OnClick_ToggleLoop()
```

AST · строки 249–258

```
251 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
252 Если (PreviewInstance)
254   Объявляет — bool bIsLooping = PreviewInstance->IsLooping();
255   Вызывает PreviewInstance->SetLooping(!bIsLooping)
257 Возвращает FReply::Handled()
```

<a id="sym-1068711"></a>

## SAnimTimelineTransportControls::OnClick_Record

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 260 · function

```
FReply SAnimTimelineTransportControls::OnClick_Record()
```

AST · строки 260–265

```
262 Вызывает StaticCastSharedRef<FAnimationEditorPreviewScene>(GetPreviewScene())->RecordAnimation()
264 Возвращает FReply::Handled()
```

<a id="sym-1068712"></a>

## SAnimTimelineTransportControls::IsLoopStatusOn

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 267 · function

```
bool SAnimTimelineTransportControls::IsLoopStatusOn() const
```

AST · строки 267–271

```
269 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
270 Возвращает (PreviewInstance && PreviewInstance->IsLooping())
```

<a id="sym-1068713"></a>

## SAnimTimelineTransportControls::GetPlaybackMode

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 273 · function

```
EPlaybackMode::Type SAnimTimelineTransportControls::GetPlaybackMode() const
```

AST · строки 273–289

```
275 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
277   Если (PreviewInstance->IsPlaying())
279     Возвращает PreviewInstance->IsReverse() ? EPlaybackMode::PlayingReverse : EPlaybackMode::PlayingForward
281   Возвращает EPlaybackMode::Stopped
283 Иначе
283   Если (UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent())
285     Возвращает (SMC->GlobalAnimRateScale > 0.0f) ? EPlaybackMode::PlayingForward : EPlaybackMode::Stopped
288 Возвращает EPlaybackMode::Stopped
```

<a id="sym-1068714"></a>

## SAnimTimelineTransportControls::IsRecording

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.cpp, строка 291 · function

```
bool SAnimTimelineTransportControls::IsRecording() const
```

AST · строки 291–294

```
293 Возвращает StaticCastSharedRef<FAnimationEditorPreviewScene>(GetPreviewScene())->IsRecording()
```

<a id="sym-1068715"></a>

## SAnimTimelineTransportControls::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 18 · function

```
SAnimTimelineTransportControls::SLATE_BEGIN_ARGS(SAnimTimelineTransportControls)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1068716"></a>

## SAnimTimelineTransportControls::SLATE_END_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 20 · prototype

```
SAnimTimelineTransportControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1068717"></a>

## SAnimTimelineTransportControls::GetPreviewInstance

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 25 · prototype

```
UAnimSingleNodeInstance * SAnimTimelineTransportControls::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068703)

<a id="sym-1068718"></a>

## SAnimTimelineTransportControls::GetPreviewScene

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 27 · function

```
TSharedRef<IPersonaPreviewScene> SAnimTimelineTransportControls::GetPreviewScene() const
```

AST · строки 27–27

```
27 Возвращает WeakPreviewScene.Pin().ToSharedRef()
```

<a id="sym-1068719"></a>

## SAnimTimelineTransportControls::OnClick_Forward_Step

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 29 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068704)

<a id="sym-1068720"></a>

## SAnimTimelineTransportControls::OnClick_Forward_End

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 31 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068705)

<a id="sym-1068721"></a>

## SAnimTimelineTransportControls::OnClick_Backward_Step

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 33 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068706)

<a id="sym-1068722"></a>

## SAnimTimelineTransportControls::OnClick_Backward_End

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 35 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068707)

<a id="sym-1068723"></a>

## SAnimTimelineTransportControls::OnClick_Forward

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 37 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Forward()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068708)

<a id="sym-1068724"></a>

## SAnimTimelineTransportControls::OnClick_Backward

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 39 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Backward()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068709)

<a id="sym-1068725"></a>

## SAnimTimelineTransportControls::OnClick_ToggleLoop

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 41 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_ToggleLoop()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068710)

<a id="sym-1068726"></a>

## SAnimTimelineTransportControls::OnClick_Record

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 43 · prototype

```
FReply SAnimTimelineTransportControls::OnClick_Record()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068711)

<a id="sym-1068727"></a>

## SAnimTimelineTransportControls::IsLoopStatusOn

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 45 · prototype

```
bool SAnimTimelineTransportControls::IsLoopStatusOn() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068712)

<a id="sym-1068728"></a>

## SAnimTimelineTransportControls::GetPlaybackMode

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 47 · prototype

```
EPlaybackMode::Type SAnimTimelineTransportControls::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068713)

<a id="sym-1068729"></a>

## SAnimTimelineTransportControls::IsRecording

Source/Editor/Persona/Private/AnimTimeline/SAnimTimelineTransportControls.h, строка 49 · prototype

```
bool SAnimTimelineTransportControls::IsRecording() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068714)

<a id="sym-1068730"></a>

## SAnimTrack::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 10 · function

```
void SAnimTrack::Construct(const FArguments & InArgs,const TSharedRef<FAnimTimelineTrack> & InTrack,const TSharedRef<SAnimOutliner> & InOutliner)
```

AST · строки 10–26

```
12 Записывает в WeakTrack значение InTrack
13 Записывает в WeakOutliner значение InOutliner
14 Записывает в ViewRange значение InArgs._ViewRange
16 Операция — ChildSlot .HAlign(HAlign_Fill) .Padding(0) [ SNew(SOverlay) +SOverlay::Slot() [ InArgs._Content.Widget ] ]
```

<a id="sym-1068731"></a>

## SAnimTrack::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 28 · function

```
int32 SAnimTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 28–69

```
30 Объявляет — static const FName BorderName("AnimTimeline.Outliner.DefaultBorder");
31 Объявляет — static const FName SelectionColorName("SelectionColor");
33 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
34 Если (Track.IsValid())
36   Если (Track->IsVisible())
38     Объявляет — float TotalNodeHeight = Track->GetHeight() + Track->GetPadding().Combined();
41     Если (Track->IsHovered())
43       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.GetLocalSize().X, TotalNodeHeight), FSlateLayoutTransform() ), FAppStyle::GetBrush(BorderName), ESlateDrawEffect::None, FLinearColor(1.0f, 1.0f, 1.0f, 0.05f) )
57     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), TArray<FVector2D>({ FVector2D(0.0f, TotalNodeHeight), FVector2D(AllottedGeometry.GetLocalSize().X, TotalNodeHeight) }), ESlateDrawEffect::None, FLinearColor(0.1f, 0.1f, 0.1f, 0.3f) )
68 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, bParentEnabled)
```

<a id="sym-1068732"></a>

## SAnimTrack::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 71 · function

```
void SAnimTrack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 71–85

```
73 Объявляет — FVector2D ThisFrameDesiredSize = GetDesiredSize();
75 Если (LastDesiredSize.IsSet() && ThisFrameDesiredSize.Y != LastDesiredSize.GetValue().Y)
77   Объявляет — TSharedPtr<SAnimOutliner> Outliner = WeakOutliner.Pin();
78   Если (Outliner.IsValid())
80     Вызывает Outliner->RequestTreeRefresh()
84 Записывает в LastDesiredSize значение ThisFrameDesiredSize
```

<a id="sym-1068733"></a>

## SAnimTrack::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 87 · function

```
FVector2D SAnimTrack::ComputeDesiredSize(float LayoutScale) const
```

AST · строки 87–96

```
89 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
90 Если (Track.IsValid())
92   Возвращает FVector2D(100.f, Track->GetHeight() + Track->GetPadding().Combined())
95 Возвращает FVector2D::ZeroVector
```

<a id="sym-1068734"></a>

## SAnimTrack::GetPhysicalPosition

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 98 · function

```
float SAnimTrack::GetPhysicalPosition() const
```

AST · строки 98–106

```
100 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
101 Если (Track.IsValid())
103   Возвращает WeakOutliner.Pin()->ComputeTrackPosition(Track.ToSharedRef()).Get(0.0f)
105 Возвращает 0.0f
```

<a id="sym-1068735"></a>

## SAnimTrack::OnMouseEnter

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 108 · function

```
void SAnimTrack::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 108–117

```
110 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
112 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
113 Если (Track.IsValid())
115   Вызывает Track->SetHovered(true)
```

<a id="sym-1068736"></a>

## SAnimTrack::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 119 · function

```
void SAnimTrack::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 119–128

```
121 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
123 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
124 Если (Track.IsValid())
126   Вызывает Track->SetHovered(false)
```

<a id="sym-1068737"></a>

## SAnimTrack::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.cpp, строка 130 · function

```
FReply SAnimTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 130–157

```
132 Объявляет — TSharedPtr<FAnimTimelineTrack> Track = WeakTrack.Pin();
133 Объявляет — TSharedPtr<SAnimOutliner> Outliner = WeakOutliner.Pin();
134 Если (Track.IsValid() && Track->SupportsSelection())
136   Если (MouseEvent.GetModifierKeys().IsControlDown())
138     Вызывает Outliner->SetItemSelection(Track.ToSharedRef(), true, ESelectInfo::OnMouseClick)
140   Иначе
140     Если (MouseEvent.GetModifierKeys().IsShiftDown())
142       Вызывает Outliner->Private_SelectRangeFromCurrentTo(Track.ToSharedRef())
144     Иначе
146       Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton || !Outliner->IsItemSelected(Track.ToSharedRef()))
148         Вызывает Outliner->ClearSelection()
150       Вызывает Outliner->SetItemSelection(Track.ToSharedRef(), true, ESelectInfo::OnMouseClick)
153   Возвращает FReply::Handled()
156 Возвращает FReply::Unhandled()
```

<a id="sym-1068738"></a>

## SAnimTrack::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 21 · function

```
SAnimTrack::SLATE_BEGIN_ARGS(SAnimTrack)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1068739"></a>

## SAnimTrack::SLATE_DEFAULT_SLOT

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 23 · prototype

```
SAnimTrack::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1068740"></a>

## SAnimTrack::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 33 · prototype

```
int32 SAnimTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068731)

Комментарий исходника

```
Paint this widget
```

<a id="sym-1068741"></a>

## SAnimTrack::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 34 · prototype

```
void SAnimTrack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068732)

<a id="sym-1068742"></a>

## SAnimTrack::OnMouseEnter

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 35 · prototype

```
void SAnimTrack::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068735)

<a id="sym-1068743"></a>

## SAnimTrack::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 36 · prototype

```
void SAnimTrack::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068736)

<a id="sym-1068744"></a>

## SAnimTrack::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 37 · prototype

```
FReply SAnimTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068737)

<a id="sym-1068745"></a>

## SAnimTrack::GetPhysicalPosition

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 40 · prototype

```
float SAnimTrack::GetPhysicalPosition() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068734)

Комментарий исходника

```
Get the desired physical vertical position of this track
```

<a id="sym-1068746"></a>

## SAnimTrack::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimTrack.h, строка 43 · prototype

```
FVector2D SAnimTrack::ComputeDesiredSize(float LayoutScale) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068733)

<a id="sym-1068747"></a>

## FAnimTrackAreaSlot::FAnimTrackAreaSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 16 · function

```
FAnimTrackAreaSlot::FAnimTrackAreaSlot(const TSharedPtr<SAnimTrack> & InSlotContent)
```

AST · строки 16–26

```
17 Инициализирует — : TAlignmentWidgetSlotMixin<FAnimTrackAreaSlot>(HAlign_Fill, VAlign_Top)
19 Записывает в TrackWidget значение InSlotContent
21 Вызывает AttachWidget( SNew(SWeakWidget) .Clipping(EWidgetClipping::ClipToBounds) .PossiblyNullContent(InSlotContent) )
```

<a id="sym-1068748"></a>

## FAnimTrackAreaSlot::GetVerticalOffset

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 28 · function

```
float FAnimTrackAreaSlot::GetVerticalOffset() const
```

AST · строки 28–32

```
30 Объявляет — TSharedPtr<SAnimTrack> PinnedTrackWidget = TrackWidget.Pin();
31 Возвращает PinnedTrackWidget.IsValid() ? PinnedTrackWidget->GetPhysicalPosition() : 0.f
```

<a id="sym-1068749"></a>

## SAnimTrackArea::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 34 · function

```
void SAnimTrackArea::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InAnimModel,const TSharedRef<FAnimTimeSliderController> & InTimeSliderController)
```

AST · строки 34–38

```
36 Записывает в WeakModel значение InAnimModel
37 Записывает в WeakTimeSliderController значение InTimeSliderController
```

<a id="sym-1068750"></a>

## SAnimTrackArea::SetOutliner

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 40 · function

```
void SAnimTrackArea::SetOutliner(const TSharedPtr<SAnimOutliner> & InOutliner)
```

Выполняет присваивание WeakOutliner из InOutliner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в WeakOutliner значение InOutliner
```

<a id="sym-1068751"></a>

## SAnimTrackArea::Empty

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 45 · function

```
void SAnimTrackArea::Empty()
```

AST · строки 45–49

```
47 Вызывает TrackSlots.Empty()
48 Вызывает Children.Empty()
```

<a id="sym-1068752"></a>

## SAnimTrackArea::AddTrackSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 51 · function

```
void SAnimTrackArea::AddTrackSlot(const TSharedRef<FAnimTimelineTrack> & InTrack,const TSharedPtr<SAnimTrack> & InSlot)
```

AST · строки 51–55

```
53 Вызывает TrackSlots.Add(InTrack, InSlot)
54 Вызывает Children.AddSlot(FAnimTrackAreaSlot::FSlotArguments(MakeUnique<FAnimTrackAreaSlot>(InSlot)))
```

<a id="sym-1068753"></a>

## SAnimTrackArea::FindTrackSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 57 · function

```
TSharedPtr<SAnimTrack> SAnimTrackArea::FindTrackSlot(const TSharedRef<FAnimTimelineTrack> & InTrack)
```

AST · строки 57–63

```
60 Вызывает TrackSlots.Remove(TWeakPtr<FAnimTimelineTrack>())
62 Возвращает TrackSlots.FindRef(InTrack).Pin()
```

<a id="sym-1068754"></a>

## SAnimTrackArea::OnArrangeChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 65 · function

```
void SAnimTrackArea::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 65–90

```
67 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
69   Объявляет — const FAnimTrackAreaSlot& CurChild = Children[ChildIndex];
71   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
72   Если (!ArrangedChildren.Accepts(ChildVisibility))
74     Переходит к следующей итерации — continue;
77   Объявляет — const FMargin Padding(0, CurChild.GetVerticalOffset(), 0, 0);
79   Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(static_cast<float>(AllottedGeometry.GetLocalSize().X), CurChild, Padding, 1.0f, false);
80   Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(static_cast<float>(AllottedGeometry.GetLocalSize().Y), CurChild, Padding, 1.0f, false);
82   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( CurChild.GetWidget(), FVector2D(XResult.Offset, YResult.Offset), FVector2D(XResult.Size, YResult.Size) ) )
```

<a id="sym-1068755"></a>

## SAnimTrackArea::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 92 · function

```
FVector2D SAnimTrackArea::ComputeDesiredSize(float) const
```

AST · строки 92–109

```
94 Объявляет — FVector2D MaxSize(0.0f, 0.0f);
95 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
97   Объявляет — const FAnimTrackAreaSlot& CurChild = Children[ChildIndex];
99   Объявляет — const EVisibility ChildVisibilty = CurChild.GetWidget()->GetVisibility();
100   Если (ChildVisibilty != EVisibility::Collapsed)
102     Объявляет — FVector2D ChildDesiredSize = CurChild.GetWidget()->GetDesiredSize();
103     Записывает в MaxSize.X значение FMath::Max(MaxSize.X, ChildDesiredSize.X)
104     Записывает в MaxSize.Y значение FMath::Max(MaxSize.Y, ChildDesiredSize.Y)
108 Возвращает MaxSize
```

<a id="sym-1068756"></a>

## SAnimTrackArea::GetChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 111 · function

```
FChildren * SAnimTrackArea::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 111–114

```
113 Возвращает &Children
```

<a id="sym-1068757"></a>

## SAnimTrackArea::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 116 · function

```
int32 SAnimTrackArea::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 116–134

```
119 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
120 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
122 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
124 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
126   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
127   Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith(CurWidget.Geometry.GetLayoutBoundingRect());
128   Объявляет — const int32 ThisWidgetLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, ChildClipRect, OutDrawElements, LayerId + 2, InWidgetStyle, bParentEnabled);
130   Записывает в LayerId значение FMath::Max(LayerId, ThisWidgetLayerId)
133 Возвращает LayerId
```

<a id="sym-1068758"></a>

## SAnimTrackArea::UpdateHoverStates

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 136 · function

```
void SAnimTrackArea::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-1068759"></a>

## SAnimTrackArea::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 141 · function

```
FReply SAnimTrackArea::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 141–153

```
143 Объявляет — TSharedPtr<FAnimTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
144 Если (TimeSliderController.IsValid())
146   Вызывает WeakOutliner.Pin()->ClearSelection()
147   Вызывает WeakModel.Pin()->ClearDetailsView()
149   Вызывает TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
152 Возвращает FReply::Unhandled()
```

<a id="sym-1068760"></a>

## SAnimTrackArea::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 155 · function

```
FReply SAnimTrackArea::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 155–165

```
157 Объявляет — TSharedPtr<FAnimTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
158 Если (TimeSliderController.IsValid())
161   Возвращает WeakTimeSliderController.Pin()->OnMouseButtonUp(*this, MyGeometry, MouseEvent)
164 Возвращает FReply::Unhandled()
```

<a id="sym-1068761"></a>

## SAnimTrackArea::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 167 · function

```
FReply SAnimTrackArea::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 167–189

```
169 Вызывает UpdateHoverStates(MyGeometry, MouseEvent)
171 Объявляет — const TSharedPtr<FAnimTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
172 Если (TimeSliderController.IsValid())
174   Объявляет — FReply Reply = WeakTimeSliderController.Pin()->OnMouseMove(*this, MyGeometry, MouseEvent);
177   Если (Reply.IsEventHandled())
179     Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
181       Вызывает WeakOutliner.Pin()->ScrollByDelta(static_cast<float>(-MouseEvent.GetCursorDelta().Y))
185   Возвращает Reply
188 Возвращает FReply::Unhandled()
```

<a id="sym-1068762"></a>

## SAnimTrackArea::OnMouseWheel

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 191 · function

```
FReply SAnimTrackArea::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 191–209

```
193 Объявляет — TSharedPtr<FAnimTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
194 Если (TimeSliderController.IsValid())
196   Объявляет — FReply Reply = WeakTimeSliderController.Pin()->OnMouseWheel(*this, MyGeometry, MouseEvent);
197   Если (Reply.IsEventHandled())
199     Возвращает Reply
202   Объявляет — const float ScrollAmount = -MouseEvent.GetWheelDelta() * GetGlobalScrollAmount();
203   Вызывает WeakOutliner.Pin()->ScrollByDelta(ScrollAmount)
205   Возвращает FReply::Handled()
208 Возвращает FReply::Unhandled()
```

<a id="sym-1068763"></a>

## SAnimTrackArea::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 211 · function

```
void SAnimTrackArea::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-1068764"></a>

## SAnimTrackArea::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 215 · function

```
FCursorReply SAnimTrackArea::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 215–231

```
217 Если (CursorEvent.IsMouseButtonDown(EKeys::RightMouseButton) && HasMouseCapture())
219   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
221 Иначе
223   Объявляет — TSharedPtr<FAnimTimeSliderController> TimeSliderController = WeakTimeSliderController.Pin();
224   Если (TimeSliderController.IsValid())
226     Возвращает TimeSliderController->OnCursorQuery(*this, MyGeometry, CursorEvent)
230 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1068765"></a>

## SAnimTrackArea::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.cpp, строка 233 · function

```
void SAnimTrackArea::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 233–248

```
235 Записывает в CachedGeometry значение AllottedGeometry
237 Цикл — for (int32 Index = 0; Index < Children.Num();)
239   Если (!StaticCastSharedRef<SWeakWidget>(Children[Index].GetWidget())->ChildWidgetIsValid())
241     Вызывает Children.RemoveAt(Index)
243   Иначе
245     Операция — ++Index
```

<a id="sym-1068766"></a>

## FAnimTrackAreaSlot::FAnimTrackAreaSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 31 · prototype

```
FAnimTrackAreaSlot::FAnimTrackAreaSlot(const TSharedPtr<SAnimTrack> & InSlotContent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068747)

Комментарий исходника

```
Construction from a track lane
```

<a id="sym-1068767"></a>

## FAnimTrackAreaSlot::GetVerticalOffset

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 34 · prototype

```
float FAnimTrackAreaSlot::GetVerticalOffset() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068748)

Комментарий исходника

```
Get the vertical position of this slot inside its parent.
```

<a id="sym-1068768"></a>

## SAnimTrackArea::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 48 · function

```
SAnimTrackArea::SLATE_BEGIN_ARGS(SAnimTrackArea)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1068769"></a>

## SAnimTrackArea::SAnimTrackArea

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 54 · function

```
SLATE_END_ARGS () SAnimTrackArea::SAnimTrackArea()
```

AST · строки 54–56

```
55 Инициализирует — : Children(this)
56 Пустое тело функции.
```

<a id="sym-1068770"></a>

## SAnimTrackArea::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 59 · prototype

```
void SAnimTrackArea::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InAnimModel,const TSharedRef<FAnimTimeSliderController> & InTimeSliderController)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068749)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1068771"></a>

## SAnimTrackArea::Empty

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 64 · prototype

```
void SAnimTrackArea::Empty()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068751)

Комментарий исходника

```
Empty the track area
```

<a id="sym-1068772"></a>

## SAnimTrackArea::AddTrackSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 67 · prototype

```
void SAnimTrackArea::AddTrackSlot(const TSharedRef<FAnimTimelineTrack> & InTrack,const TSharedPtr<SAnimTrack> & InTrackWidget)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068752)

Комментарий исходника

```
Add a new track slot to this area for the given node. The slot will be automatically cleaned up when all external references to the supplied slot are removed.
```

<a id="sym-1068773"></a>

## SAnimTrackArea::FindTrackSlot

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 70 · prototype

```
TSharedPtr<SAnimTrack> SAnimTrackArea::FindTrackSlot(const TSharedRef<FAnimTimelineTrack> & InTrack)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068753)

Комментарий исходника

```
Attempt to find an existing slot relating to the given node
```

<a id="sym-1068774"></a>

## SAnimTrackArea::GetCachedGeometry

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 73 · function

```
const FGeometry & SAnimTrackArea::GetCachedGeometry() const
```

Границы Ctags · строки 73–76

```
75 Возвращает CachedGeometry
```

<a id="sym-1068775"></a>

## SAnimTrackArea::SetOutliner

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 79 · prototype

```
void SAnimTrackArea::SetOutliner(const TSharedPtr<SAnimOutliner> & InOutliner)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068750)

Комментарий исходника

```
Assign an outliner to this track area.
```

<a id="sym-1068776"></a>

## SAnimTrackArea::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 84 · prototype

```
FReply SAnimTrackArea::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068759)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1068777"></a>

## SAnimTrackArea::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 85 · prototype

```
FReply SAnimTrackArea::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068760)

<a id="sym-1068778"></a>

## SAnimTrackArea::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 86 · prototype

```
FReply SAnimTrackArea::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068761)

<a id="sym-1068779"></a>

## SAnimTrackArea::OnMouseLeave

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 87 · prototype

```
void SAnimTrackArea::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068763)

<a id="sym-1068780"></a>

## SAnimTrackArea::OnMouseWheel

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 88 · prototype

```
FReply SAnimTrackArea::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068762)

<a id="sym-1068781"></a>

## SAnimTrackArea::OnPaint

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 89 · prototype

```
int32 SAnimTrackArea::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068757)

<a id="sym-1068782"></a>

## SAnimTrackArea::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 90 · prototype

```
FCursorReply SAnimTrackArea::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068764)

<a id="sym-1068783"></a>

## SAnimTrackArea::Tick

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 91 · prototype

```
void SAnimTrackArea::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068765)

<a id="sym-1068784"></a>

## SAnimTrackArea::OnArrangeChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 92 · prototype

```
void SAnimTrackArea::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068754)

<a id="sym-1068785"></a>

## SAnimTrackArea::ComputeDesiredSize

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 93 · prototype

```
FVector2D SAnimTrackArea::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068755)

<a id="sym-1068786"></a>

## SAnimTrackArea::GetChildren

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 94 · prototype

```
FChildren * SAnimTrackArea::GetChildren()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068756)

<a id="sym-1068787"></a>

## SAnimTrackArea::UpdateHoverStates

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackArea.h, строка 99 · prototype

```
void SAnimTrackArea::UpdateHoverStates(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068758)

Комментарий исходника

```
Update any hover state required for the track area
```

<a id="sym-1068788"></a>

## SAnimTrackResizeArea::Construct

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.cpp, строка 7 · function

```
void SAnimTrackResizeArea::Construct(const FArguments & InArgs,TWeakPtr<FAnimTimelineTrack> InTrack)
```

AST · строки 7–16

```
9 Записывает в Track значение InTrack
11 Операция — ChildSlot [ SNew(SBox) .HeightOverride(5.f) ]
```

<a id="sym-1068789"></a>

## SAnimTrackResizeArea::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.cpp, строка 18 · function

```
FReply SAnimTrackResizeArea::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 18–27

```
20 Объявляет — const TSharedPtr<FAnimTimelineTrack> ResizeTarget = Track.Pin();
21 Если (ResizeTarget.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
23   Записывает в DragParameters значение FDragParameters(ResizeTarget->GetHeight(), static_cast<float>(MouseEvent.GetScreenSpacePosition().Y))
24   Возвращает FReply::Handled().CaptureMouse(AsShared())
26 Возвращает FReply::Handled()
```

<a id="sym-1068790"></a>

## SAnimTrackResizeArea::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.cpp, строка 29 · function

```
FReply SAnimTrackResizeArea::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 29–33

```
31 Вызывает DragParameters.Reset()
32 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1068791"></a>

## SAnimTrackResizeArea::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.cpp, строка 35 · function

```
FReply SAnimTrackResizeArea::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 35–49

```
37 Если (DragParameters.IsSet() && HasMouseCapture())
39   Объявляет — const float NewHeight = DragParameters->OriginalHeight + (static_cast<float>(MouseEvent.GetScreenSpacePosition().Y) - DragParameters->DragStartY);
41   Объявляет — const TSharedPtr<FAnimTimelineTrack> ResizeTarget = Track.Pin();
42   Если (ResizeTarget.IsValid() && FMath::RoundToInt(NewHeight) != FMath::RoundToInt(DragParameters->OriginalHeight))
44     Вызывает ResizeTarget->SetHeight(NewHeight)
48 Возвращает FReply::Handled()
```

<a id="sym-1068792"></a>

## SAnimTrackResizeArea::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.cpp, строка 51 · function

```
FCursorReply SAnimTrackResizeArea::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeUpDown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
```

<a id="sym-1068793"></a>

## SAnimTrackResizeArea::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 15 · function

```
SAnimTrackResizeArea::SLATE_BEGIN_ARGS(SAnimTrackResizeArea)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1068794"></a>

## SAnimTrackResizeArea::SLATE_END_ARGS

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 16 · prototype

```
SAnimTrackResizeArea::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1068795"></a>

## SAnimTrackResizeArea::OnMouseButtonDown

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 21 · prototype

```
FReply SAnimTrackResizeArea::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068789)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1068796"></a>

## SAnimTrackResizeArea::OnMouseButtonUp

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 22 · prototype

```
FReply SAnimTrackResizeArea::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068790)

<a id="sym-1068797"></a>

## SAnimTrackResizeArea::OnMouseMove

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 23 · prototype

```
FReply SAnimTrackResizeArea::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068791)

<a id="sym-1068798"></a>

## SAnimTrackResizeArea::OnCursorQuery

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 24 · prototype

```
FCursorReply SAnimTrackResizeArea::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068792)

<a id="sym-1068799"></a>

## SAnimTrackResizeArea::FDragParameters::FDragParameters

Source/Editor/Persona/Private/AnimTimeline/SAnimTrackResizeArea.h, строка 30 · function

```
SAnimTrackResizeArea::FDragParameters::FDragParameters(float InOriginalHeight,float InDragStartY)
```

AST · строки 30–33

```
31 Инициализирует — : OriginalHeight(InOriginalHeight) , DragStartY(InDragStartY)
33 Пустое тело функции.
```

<a id="sym-1068800"></a>

## FAnimViewportLODCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportLODCommands.cpp, строка 10 · function

```
void FAnimViewportLODCommands::RegisterCommands()
```

AST · строки 10–15

```
12 Вызывает UI_COMMAND( LODDebug, "LOD Debug", "Sync the LOD with the currently debugged instance", EUserInterfaceActionType::RadioButton, FInputChord())
13 Вызывает UI_COMMAND( LODAuto, "LOD Auto", "Automatically select LOD", EUserInterfaceActionType::RadioButton, FInputChord() )
14 Вызывает UI_COMMAND( LOD0, "LOD 0", "Force select LOD 0", EUserInterfaceActionType::RadioButton, FInputChord() )
```

<a id="sym-1068801"></a>

## FAnimViewportLODCommands::FAnimViewportLODCommands

Source/Editor/Persona/Private/AnimViewportLODCommands.h, строка 21 · function

```
FAnimViewportLODCommands::FAnimViewportLODCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FAnimViewportLODCommands> ( TEXT("AnimViewportLODCmd"), // Context name for fast lookup NSLOCTEXT("Contexts", "AnimViewportLODCmd", "Animation Viewport LOD Command"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1068802"></a>

## FAnimViewportLODCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportLODCommands.h, строка 43 · prototype

```
void FAnimViewportLODCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068800)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1068803"></a>

## FAnimViewportMenuCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportMenuCommands.cpp, строка 12 · function

```
void FAnimViewportMenuCommands::RegisterCommands()
```

AST · строки 12–33

```
14 Вызывает UI_COMMAND( PreviewSceneSettings, "Preview Scene Settings...", "The Advanced Preview Settings tab will let you alter the preview scene's settings.", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND( CameraFollowNone, "Free Camera", "Camera is free to move.", EUserInterfaceActionType::RadioButton, FInputChord() )
17 Вызывает UI_COMMAND( CameraFollowBounds, "Orbit Bounds", "Camera orbits the bounds of the mesh.", EUserInterfaceActionType::RadioButton, FInputChord() )
18 Вызывает UI_COMMAND( CameraFollowRoot, "Orbit Root", "Camera orbits the root bone while keeping the mesh vertically centered.", EUserInterfaceActionType::RadioButton, FInputChord() )
19 Вызывает UI_COMMAND( CameraFollowBone, "Orbit Bone", "Camera focuses on a specified bone.", EUserInterfaceActionType::RadioButton, FInputChord() )
21 Вызывает UI_COMMAND( TogglePauseAnimationOnCameraMove, "Pause Animation On Camera Move", "Pause the preview animation when moving the camera and resume when finished.", EUserInterfaceActionType::ToggleButton, FInputChord() )
23 Вызывает UI_COMMAND( SetCPUSkinning, "CPU Skinning", "Toggles display of CPU skinning in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND( SetShowNormals, "Normals", "Toggles display of vertex normals in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord() )
25 Вызывает UI_COMMAND( SetShowTangents, "Tangents", "Toggles display of vertex tangents in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord() )
26 Вызывает UI_COMMAND( SetShowBinormals, "Binormals", "Toggles display of vertex binormals (orthogonal vector to normal and tangent) in the Preview Pane.", EUserInterfaceActionType::ToggleButton, FInputChord() )
28 Вызывает UI_COMMAND( AnimSetDrawUVs, "UV", "Toggles display of the mesh's UVs for the specified channel.", EUserInterfaceActionType::ToggleButton, FInputChord() )
30 Вызывает UI_COMMAND(SaveCameraAsDefault, "Save Camera As Default", "Save the current camera as default for this mesh.", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(ClearDefaultCamera, "Clear Default Camera", "Clear default camera for this mesh.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(JumpToDefaultCamera, "Jump To Default Camera", "Jump to the default camera (if set).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::F))
```

<a id="sym-1068804"></a>

## FAnimViewportMenuCommands::FAnimViewportMenuCommands

Source/Editor/Persona/Private/AnimViewportMenuCommands.h, строка 21 · function

```
FAnimViewportMenuCommands::FAnimViewportMenuCommands()
```

AST · строки 21–30

```
22 Инициализирует — : TCommands<FAnimViewportMenuCommands> ( TEXT("AnimViewportMenu"), // Context name for fast lookup NSLOCTEXT("Contexts", "AnimViewportMenu", "Animation Viewport Menu"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1068805"></a>

## FAnimViewportMenuCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportMenuCommands.h, строка 76 · prototype

```
void FAnimViewportMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068803)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1068806"></a>

## FAnimViewportPlaybackCommands::FAnimViewportPlaybackCommands

Source/Editor/Persona/Private/AnimViewportPlaybackCommands.cpp, строка 9 · function

```
FAnimViewportPlaybackCommands::FAnimViewportPlaybackCommands()
```

AST · строки 9–19

```
9 Инициализирует — : TCommands<FAnimViewportPlaybackCommands> ( TEXT("AnimViewportPlayback"), // Context name for fast lookup NSLOCTEXT("Contexts", "AnimViewportPlayback", "Animation Viewport Playback"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
17 Вызывает PlaybackSpeedCommands.AddZeroed(EAnimationPlaybackSpeeds::NumPlaybackSpeeds)
18 Вызывает TurnTableSpeeds.AddZeroed(EAnimationPlaybackSpeeds::NumPlaybackSpeeds)
```

<a id="sym-1068807"></a>

## FAnimViewportPlaybackCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportPlaybackCommands.cpp, строка 21 · function

```
void FAnimViewportPlaybackCommands::RegisterCommands()
```

AST · строки 21–153

```
23 Объявляет — const TSharedRef<FBindingContext> SharedThis = AsShared();
24 Объявляет — auto MakeLocalizedCommand = [SharedThis]( TSharedPtr<FUICommandInfo>& OutCommandInfo, FName InCommandName, const FText& InCommandLabel, const FText& InCommandTooltip ) { FUICommandInfo::MakeCommandInfo( SharedThis, OutCommandInfo, InCommandName, InCommandLabel, InCommandTooltip, FSlateIcon(), EUserInterfaceActionType::RadioButton, FInputChord() ); };
41 Объявляет — const FNumberFormattingOptions OneDecimalFormatting = FNumberFormattingOptions().SetMinimumFractionalDigits(1).SetMaximumFractionalDigits(1);
46 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::OneTenth], "PlaybackSpeed_x0.1", FText::Format(LOCTEXT("PlaybackSpeed_0.1_Label", "x{0}"), FText::AsNumber(0.1f)), LOCTEXT("PlaybackSpeed_0.1_Tooltip", "Set the animation playback speed to a tenth of normal") )
52 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::Quarter], "PlaybackSpeed_x0.25", FText::Format(LOCTEXT("PlaybackSpeed_0.25_Label", "x{0}"), FText::AsNumber(0.25f)), LOCTEXT("PlaybackSpeed_0.25_Tooltip", "Set the animation playback speed to a tenth of normal") )
58 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::Half], "PlaybackSpeed_x0.5", FText::Format(LOCTEXT("PlaybackSpeed_0.5_Label", "x{0}"), FText::AsNumber(0.5f)), LOCTEXT("PlaybackSpeed_0.5_Tooltip", "Set the animation playback speed to a tenth of normal") )
64 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::ThreeQuarters], "PlaybackSpeed_x0.75", FText::Format(LOCTEXT("PlaybackSpeed_0.75_Label", "x{0}"), FText::AsNumber(0.75f)), LOCTEXT("PlaybackSpeed_0.75_Tooltip", "Set the animation playback speed to a tenth of normal") )
70 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::Normal], "PlaybackSpeed_x1.0", FText::Format(LOCTEXT("PlaybackSpeed_1.0_Label", "x{0}"), FText::AsNumber(1.0f, &OneDecimalFormatting)), LOCTEXT("PlaybackSpeed_1.0_Tooltip", "Set the animation playback speed to a tenth of normal") )
76 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::Double], "PlaybackSpeed_x2.0", FText::Format(LOCTEXT("PlaybackSpeed_2.0_Label", "x{0}"), FText::AsNumber(2.0f, &OneDecimalFormatting)), LOCTEXT("PlaybackSpeed_2.0_Tooltip", "Set the animation playback speed to a tenth of normal") )
82 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::FiveTimes], "PlaybackSpeed_x5.0", FText::Format(LOCTEXT("PlaybackSpeed_5.0_Label", "x{0}"), FText::AsNumber(5.0f, &OneDecimalFormatting)), LOCTEXT("PlaybackSpeed_5.0_Tooltip", "Set the animation playback speed to a tenth of normal") )
88 Вызывает MakeLocalizedCommand( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::TenTimes], "PlaybackSpeed_x10.0", FText::Format(LOCTEXT("PlaybackSpeed_10.0_Label", "x{0}"), FText::AsNumber(10.0f, &OneDecimalFormatting)), LOCTEXT("PlaybackSpeed_10.0_Tooltip", "Set the animation playback speed to a tenth of normal") )
94 Вызывает UI_COMMAND( PlaybackSpeedCommands[EAnimationPlaybackSpeeds::Custom], "xCustom", "Set the animation playback speed to assigned custom speed", EUserInterfaceActionType::RadioButton, FInputChord() )
99 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::OneTenth], "Turntable_speed_x0.1", FText::Format(LOCTEXT("Turntable_speed_0.1_Label", "x{0}"), FText::AsNumber(0.1f)), LOCTEXT("Turntable_speed_0.1_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
105 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::Quarter], "Turntable_speed_x0.25", FText::Format(LOCTEXT("Turntable_speed_0.25_Label", "x{0}"), FText::AsNumber(0.25f)), LOCTEXT("Turntable_speed_0.25_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
111 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::Half], "Turntable_speed_x0.5", FText::Format(LOCTEXT("Turntable_speed_0.5_Label", "x{0}"), FText::AsNumber(0.5f)), LOCTEXT("Turntable_speed_0.5_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
117 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::ThreeQuarters], "Turntable_speed_x0.75", FText::Format(LOCTEXT("Turntable_speed_0.75_Label", "x{0}"), FText::AsNumber(0.75f)), LOCTEXT("Turntable_speed_0.75_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
123 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::Normal], "Turntable_speed_x1.0", FText::Format(LOCTEXT("Turntable_speed_1.0_Label", "x{0}"), FText::AsNumber(1.0f, &OneDecimalFormatting)), LOCTEXT("Turntable_speed_1.0_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
129 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::Double], "Turntable_speed_x2.0", FText::Format(LOCTEXT("Turntable_speed_2.0_Label", "x{0}"), FText::AsNumber(2.0f, &OneDecimalFormatting)), LOCTEXT("Turntable_speed_2.0_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
135 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::FiveTimes], "Turntable_speed_x5.0", FText::Format(LOCTEXT("Turntable_speed_5.0_Label", "x{0}"), FText::AsNumber(5.0f, &OneDecimalFormatting)), LOCTEXT("Turntable_speed_5.0_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
141 Вызывает MakeLocalizedCommand( TurnTableSpeeds[EAnimationPlaybackSpeeds::TenTimes], "Turntable_speed_x10.0", FText::Format(LOCTEXT("Turntable_speed_10.0_Label", "x{0}"), FText::AsNumber(10.0f, &OneDecimalFormatting)), LOCTEXT("Turntable_speed_10.0_Tooltip", "Set the turn table rotation speed to a tenth of normal") )
147 Вызывает UI_COMMAND(TurnTableSpeeds[EAnimationPlaybackSpeeds::Custom], "xCustom", "Set the animation playback speed to assigned custom speed", EUserInterfaceActionType::RadioButton, FInputChord())
149 Вызывает UI_COMMAND(PersonaTurnTablePlay, "Play", "Turn table rotates", EUserInterfaceActionType::RadioButton, FInputChord())
150 Вызывает UI_COMMAND(PersonaTurnTablePause, "Pause", "Freeze with current rotation", EUserInterfaceActionType::RadioButton, FInputChord())
151 Вызывает UI_COMMAND(PersonaTurnTableStop, "Stop", "Stop and Reset orientation", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-1068808"></a>

## FAnimViewportPlaybackCommands::RegisterCommands::__anon0c85381b0102

Source/Editor/Persona/Private/AnimViewportPlaybackCommands.cpp, строка 28 · function

```
FAnimViewportPlaybackCommands::RegisterCommands::__anon0c85381b0102( TSharedPtr<FUICommandInfo>& OutCommandInfo, FName InCommandName, const FText& InCommandLabel, const FText& InCommandTooltip )
```

Лямбда AST · строки 28–39

```
25 Захват лямбды — [SharedThis]
29 Вызывает FUICommandInfo::MakeCommandInfo( SharedThis, OutCommandInfo, InCommandName, InCommandLabel, InCommandTooltip, FSlateIcon(), EUserInterfaceActionType::RadioButton, FInputChord() )
```

<a id="sym-1068809"></a>

## FAnimViewportPlaybackCommands::FAnimViewportPlaybackCommands

Source/Editor/Persona/Private/AnimViewportPlaybackCommands.h, строка 14 · prototype

```
FAnimViewportPlaybackCommands::FAnimViewportPlaybackCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068806)

<a id="sym-1068810"></a>

## FAnimViewportPlaybackCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportPlaybackCommands.h, строка 27 · prototype

```
void FAnimViewportPlaybackCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068807)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1068811"></a>

## FAnimViewportShowCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.cpp, строка 12 · function

```
void FAnimViewportShowCommands::RegisterCommands()
```

AST · строки 12–84

```
14 Вызывает UI_COMMAND( AutoAlignFloorToMesh, "Auto Align Floor to Mesh", "Auto align floor to mesh bounds", EUserInterfaceActionType::ToggleButton, FInputChord() )
15 Вызывает UI_COMMAND( MuteAudio, "Mute Audio", "Mute audio from the preview", EUserInterfaceActionType::ToggleButton, FInputChord() )
16 Вызывает UI_COMMAND( UseAudioAttenuation, "Use Audio Attenuation", "Use audio attenuation when playing back audio in the preview", EUserInterfaceActionType::ToggleButton, FInputChord() )
18 Вызывает UI_COMMAND(DoNotProcessRootMotion, "Ignore", "Preview mesh will not consume root motion", EUserInterfaceActionType::RadioButton, FInputChord())
19 Вызывает UI_COMMAND(ProcessRootMotionLoopAndReset, "Loop and Reset", "Preview mesh will consume root motion resetting the position back to the origin every time the animation loops", EUserInterfaceActionType::RadioButton, FInputChord())
20 Вызывает UI_COMMAND(ProcessRootMotionLoop, "Loop", "Preview mesh will consume root motion continually", EUserInterfaceActionType::RadioButton, FInputChord())
22 Вызывает UI_COMMAND(DoNotVisualizeRootMotion, "None", "Do not show root motion", EUserInterfaceActionType::RadioButton, FInputChord())
23 Вызывает UI_COMMAND(VisualizeRootMotionTrajectory, "Visualize Trajectory", "Show root motion trajectory", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(VisualizeRootMotionTrajectoryAndOrientation, "Visualize Trajectory and Orientation", "Show root motion trajectory and orientation", EUserInterfaceActionType::RadioButton, FInputChord())
26 Вызывает UI_COMMAND(DisablePostProcessBlueprint, "Disable Post Process", "Disable the evaluation of post process animation blueprints on the preview instance.", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND( ShowBound, "Bound", "Show bound on preview mesh", EUserInterfaceActionType::ToggleButton, FInputChord() )
29 Вызывает UI_COMMAND( UseInGameBound, "In-game Bound", "Use in-game bound on preview mesh when showing bounds. Otherwise bounds will always be calculated from bones alone.", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND( UseFixedBounds, "Fixed Bounds", "Preview using the 'Fixed Bounds' option, which will use bounds from skel mesh and not bones at all, for speed.", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND( UsePreSkinnedBounds, "Pre-skinned Bounds", "Preview using the 'Pre-skinned' option, which will use local space pre-skinned(base pose) bounds from skel mesh. Overrides all other bounds preview settings.", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND( ShowPreviewMesh, "Mesh", "Show the preview mesh", EUserInterfaceActionType::ToggleButton, FInputChord() )
33 Вызывает UI_COMMAND( ShowNaniteFallback, "Nanite Fallback", "Show the preview mesh's Nanite fallback", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::N) )
34 Вызывает UI_COMMAND( ShowMorphTargets, "Morph Targets", "Display applied morph targets of the mesh", EUserInterfaceActionType::ToggleButton, FInputChord() )
36 Вызывает UI_COMMAND( ShowBoneNames, "Bone Names", "Display bone names in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord() )
37 Вызывает UI_COMMAND( ShowBoneColors, "Multi-Color Bones", "Display skeleton with multiple colors", EUserInterfaceActionType::ToggleButton, FInputChord() )
40 Вызывает UI_COMMAND(ShowDisplayInfoBasic, "Basic", "Display basic mesh info in the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
41 Вызывает UI_COMMAND(ShowDisplayInfoDetailed, "Detailed", "Display detailed mesh info in the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
42 Вызывает UI_COMMAND(ShowDisplayInfoSkelControls, "Skeletal Controls", "Display selected skeletal control info in the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
43 Вызывает UI_COMMAND(HideDisplayInfo, "None", "Hide all display info in the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
45 Вызывает UI_COMMAND( ShowOverlayNone, "None", "Clear overlay display", EUserInterfaceActionType::RadioButton, FInputChord())
46 Вызывает UI_COMMAND( ShowBoneWeight, "Selected Bone Weight", "Display color overlay of the weight from selected bone in the viewport", EUserInterfaceActionType::RadioButton, FInputChord() )
47 Вызывает UI_COMMAND( ShowMorphTargetVerts, "Selected Morph Target Vertices", "Display color overlay with the change of selected morph target in the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
49 Вызывает UI_COMMAND( ShowRawAnimation, "Uncompressed Animation", "Display skeleton with uncompressed animation data", EUserInterfaceActionType::ToggleButton, FInputChord() )
50 Вызывает UI_COMMAND( ShowNonRetargetedAnimation, "Non-Retargeted Animation", "Display Skeleton With non-retargeted animation data", EUserInterfaceActionType::ToggleButton, FInputChord() )
51 Вызывает UI_COMMAND( ShowAdditiveBaseBones, "Additive Base", "Display skeleton in additive base pose", EUserInterfaceActionType::ToggleButton, FInputChord() )
52 Вызывает UI_COMMAND( ShowSourceRawAnimation, "Source Animation", "Display skeleton in source raw animation if you have track curves modified", EUserInterfaceActionType::ToggleButton, FInputChord() )
53 Вызывает UI_COMMAND( ShowBakedAnimation, "Baked Animation", "Display skeleton in baked raw animation if you have track curves modified", EUserInterfaceActionType::ToggleButton, FInputChord() )
54 Вызывает UI_COMMAND( ShowSockets, "Sockets", "Display socket hitpoints", EUserInterfaceActionType::ToggleButton, FInputChord() )
55 Вызывает UI_COMMAND( ShowAttributes, "Attributes", "Display transform attributes in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord() )
57 Вызывает UI_COMMAND( ShowBoneDrawNone, "None", "Hide bone selection", EUserInterfaceActionType::RadioButton, FInputChord())
58 Вызывает UI_COMMAND( ShowBoneDrawSelected, "Selected Only", "Show only the selected bone", EUserInterfaceActionType::RadioButton, FInputChord())
59 Вызывает UI_COMMAND( ShowBoneDrawSelectedAndParents, "Selected and Parents", "Show the selected bone and its parents, to the root", EUserInterfaceActionType::RadioButton, FInputChord())
60 Вызывает UI_COMMAND( ShowBoneDrawSelectedAndChildren, "Selected and Children", "Show the selected bone and its children", EUserInterfaceActionType::RadioButton, FInputChord())
61 Вызывает UI_COMMAND( ShowBoneDrawSelectedAndParentsAndChildren, "Selected and Parents and Children", "Show the selected bone and its parents and children", EUserInterfaceActionType::RadioButton, FInputChord())
62 Вызывает UI_COMMAND( ShowBoneDrawAll, "All Hierarchy", "Show all hierarchy joints", EUserInterfaceActionType::RadioButton, FInputChord())
63 Вызывает UI_COMMAND( ToggleShowBoneDrawAll, "Bones", "When enabled displays all bones, otherwise none", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::B))
65 Вызывает UI_COMMAND( ShowLocalAxesNone, "None", "Hide all local hierarchy axis", EUserInterfaceActionType::RadioButton, FInputChord() )
66 Вызывает UI_COMMAND( ShowLocalAxesSelected, "Selected Only", "Show only the local axes of the selected bones", EUserInterfaceActionType::RadioButton, FInputChord() )
67 Вызывает UI_COMMAND( ShowLocalAxesAll, "All", "Show all local hierarchy axes", EUserInterfaceActionType::RadioButton, FInputChord() )
69 Вызывает UI_COMMAND( EnableClothSimulation, "Enable Cloth Simulation", "Show simulated cloth mesh", EUserInterfaceActionType::ToggleButton, FInputChord() )
71 Вызывает UI_COMMAND( ResetClothSimulation, "Reset Cloth Simulation", "Reset simulated cloth to its initial state", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::C) )
73 Вызывает UI_COMMAND(PauseClothWithAnim, "Pause with Animation", "If enabled, the clothing simulation will pause when the animation is paused using the scrub panel", EUserInterfaceActionType::ToggleButton, FInputChord())
76 Вызывает UI_COMMAND(ShowAllSections, "Show All Sections", "Display all sections including cloth mapped sections", EUserInterfaceActionType::RadioButton, FInputChord())
77 Вызывает UI_COMMAND(ShowOnlyClothSections, "Show Only Cloth Sections", "Display only cloth mapped sections", EUserInterfaceActionType::RadioButton, FInputChord())
78 Вызывает UI_COMMAND(HideOnlyClothSections, "Hide Only Cloth Sections", "Display all except cloth mapped sections", EUserInterfaceActionType::RadioButton, FInputChord())
80 Вызывает UI_COMMAND(ShowNotificationVisualizations, "Show Notification", "Display animation notifications visualizations in viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
81 Вызывает UI_COMMAND(ShowAssetUserDataVisualizations, "Show Meta Data", "Display animation meta data visualizations in viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
83 Вызывает UI_COMMAND(ShowTimecode, "Show Timecode", "Display timecode information associated with animation data (if exists).", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-1068812"></a>

## FAnimViewportShowCommands::FAnimViewportShowCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 23 · function

```
FAnimViewportShowCommands::FAnimViewportShowCommands()
```

AST · строки 23–32

```
24 Инициализирует — : TCommands<FAnimViewportShowCommands> ( TEXT("AnimViewportShowCmd"), // Context name for fast lookup NSLOCTEXT("Contexts", "AnimViewportShowCmd", "Animation Viewport Show Command"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
31 Пустое тело функции.
```

<a id="sym-1068813"></a>

## FAnimViewportShowCommands::~FAnimViewportShowCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 36 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimViewportShowCommands::~FAnimViewportShowCommands()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1068814"></a>

## FAnimViewportShowCommands::FAnimViewportShowCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 37 · prototype

```
FAnimViewportShowCommands::FAnimViewportShowCommands(const FAnimViewportShowCommands &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1068815"></a>

## FAnimViewportShowCommands::operator =

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 38 · prototype

```
FAnimViewportShowCommands & FAnimViewportShowCommands::operator =(const FAnimViewportShowCommands &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1068816"></a>

## FAnimViewportShowCommands::FAnimViewportShowCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 39 · prototype

```
FAnimViewportShowCommands::FAnimViewportShowCommands(FAnimViewportShowCommands &&)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1068817"></a>

## FAnimViewportShowCommands::operator =

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 40 · prototype

```
FAnimViewportShowCommands & FAnimViewportShowCommands::operator =(FAnimViewportShowCommands &&)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1068818"></a>

## FAnimViewportShowCommands::RegisterCommands

Source/Editor/Persona/Private/AnimViewportShowCommands.h, строка 190 · prototype

```
void FAnimViewportShowCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068811)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1068819"></a>

## AAnimationEditorPreviewActor::K2_DestroyActor

Source/Editor/Persona/Private/AnimationEditorPreviewActor.cpp, строка 8 · function

```
void AAnimationEditorPreviewActor::K2_DestroyActor()
```

Передаёт управление UE_LOGF с аргументами LogAnimation, Warning, "Attempting to destroy an animation preview actor, skipping.". Сам вызов записан как отдельная инструкция.

AST · строки 8–12

```
11 Вызывает UE_LOGF(LogAnimation, Warning, "Attempting to destroy an animation preview actor, skipping.")
```

<a id="sym-1068820"></a>

## FAnimationEditorPreviewScene::FAnimationEditorPreviewScene

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 43 · function

```
FAnimationEditorPreviewScene::FAnimationEditorPreviewScene(const ConstructionValues & CVS,const TSharedPtr<IEditableSkeleton> & InEditableSkeleton,const TSharedRef<IPersonaToolkit> & InPersonaToolkit)
```

AST · строки 43–133

```
44 Инициализирует — : IPersonaPreviewScene(CVS) , Actor(nullptr) , SkeletalMeshComponent(nullptr) , EditableSkeletonPtr(InEditableSkeleton) , PersonaToolkit(InPersonaToolkit) , DefaultMode(EPreviewSceneDefaultAnimationMode::ReferencePose) , PrevWindLocation(100.0f, 100.0f, 100.0f) , PrevWindRotation(0.0f, 0.0f, 0.0f) , PrevWindStrength(0.2f) , GravityScale(0.25f) , SelectedBoneIndex(INDEX_NONE) , bEnableMeshHitProxies(true) , LastTickTime(0.0) , bSelecting(false) , bAllowAdditionalMeshes(true) , bAdditionalMeshesSelectable(true)
61 Если (GEditor)
63   Вызывает GEditor->RegisterForUndo(this)
66 Записывает в FloorBounds значение FloorMeshComponent->CalcBounds(FloorMeshComponent->GetRelativeTransform())
68 Если (InEditableSkeleton.IsValid())
70   Вызывает InEditableSkeleton->LoadAdditionalPreviewSkeletalMeshes()
74 Записывает в PreviewSceneDescription значение NewObject<UPersonaPreviewSceneDescription>(GetTransientPackage())
75 Вызывает PreviewSceneDescription->SetFlags(RF_Transactional)
77 Вызывает PreviewSceneDescription->SetPreviewController(UPersonaPreviewSceneDefaultController::StaticClass(), this)
79 Записывает в PreviewSceneDescription->PreviewMesh значение InPersonaToolkit->GetPreviewMesh()
80 Если (InEditableSkeleton.IsValid())
82   Записывает в PreviewSceneDescription->AdditionalMeshes значение InEditableSkeleton->GetSkeleton().GetAdditionalPreviewSkeletalMeshes()
85 Если (UAnimBlueprint* AnimBlueprint = InPersonaToolkit->GetAnimBlueprint())
87   Записывает в PreviewSceneDescription->PreviewAnimationBlueprint значение AnimBlueprint->GetPreviewAnimationBlueprint()
88   Записывает в PreviewSceneDescription->ApplicationMethod значение AnimBlueprint->GetPreviewAnimationBlueprintApplicationMethod()
89   Записывает в PreviewSceneDescription->LinkedAnimGraphTag значение AnimBlueprint->GetPreviewAnimationBlueprintTag()
93 Объявляет — UPreviewMeshCollectionFactory* FactoryToUse = NewObject<UPreviewMeshCollectionFactory>();
94 Если (InEditableSkeleton.IsValid())
96   Записывает в FactoryToUse->CurrentSkeleton значение MakeWeakObjectPtr(const_cast<USkeleton*>(&InEditableSkeleton->GetSkeleton()))
98 Записывает в PreviewSceneDescription->DefaultAdditionalMeshes значение CastChecked<UPreviewMeshCollection>(FactoryToUse->FactoryCreateNew(UPreviewMeshCollection::StaticClass(), PreviewSceneDescription, "UnsavedCollection", RF_Transient | RF_Transactional, nullptr, nullptr))
100 Если (!PreviewSceneDescription->AdditionalMeshes.IsValid())
102   Записывает в PreviewSceneDescription->AdditionalMeshes значение PreviewSceneDescription->DefaultAdditionalMeshes
106 Объявляет — UWorld* World = GetWorld();
107 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings(true);
108 Записывает в WorldSettings->bEnableWorldBoundsChecks значение false
111 Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
113   Объявляет — FAudioDeviceParams DeviceParams = AudioDeviceManager->GetDefaultParamsForNewWorld();
114   Записывает в DeviceParams.AssociatedWorld значение World
115   Объявляет — const FAudioDeviceHandle AudioDevice = AudioDeviceManager->RequestAudioDevice(DeviceParams);
116   Если (AudioDevice.IsValid())
119     Вызывает AudioDevice.GetAudioDevice()->SetDefaultBaseSoundMix(World->GetWorldSettings()->DefaultBaseSoundMix)
122     Вызывает World->SetAudioDevice(AudioDevice)
124     Объявляет — FWorldContext& WorldContext = GEngine->GetWorldContextFromWorldChecked(World);
128     Записывает в WorldContext.AudioDeviceID значение AudioDevice.GetDeviceID()
132 Вызывает BindCommands()
```

<a id="sym-1068821"></a>

## FAnimationEditorPreviewScene::~FAnimationEditorPreviewScene

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 135 · function

```
FAnimationEditorPreviewScene::~FAnimationEditorPreviewScene()
```

AST · строки 135–156

```
137 Объявляет — bool bInRecording = false;
138 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>(TEXT("Persona"));
139 Вызывает PersonaModule.OnIsRecordingActive().ExecuteIfBound(SkeletalMeshComponent, bInRecording)
141 Если (bInRecording)
143   Вызывает PersonaModule.OnStopRecording().ExecuteIfBound(SkeletalMeshComponent)
146 Если (GEditor)
148   Вызывает GEditor->UnregisterForUndo(this)
151 Объявляет — UDebugSkelMeshComponent* MeshComponent = GetPreviewMeshComponent();
152 Если (MeshComponent)
154   Вызывает MeshComponent->SelectionOverrideDelegate.Unbind()
```

<a id="sym-1068822"></a>

## FAnimationEditorPreviewScene::UnregisterForUndo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 158 · function

```
void FAnimationEditorPreviewScene::UnregisterForUndo()
```

AST · строки 158–164

```
160 Если (GEditor)
162   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1068823"></a>

## FAnimationEditorPreviewScene::GetAllPreviewMeshComponents

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 166 · function

```
TArray<UDebugSkelMeshComponent * > FAnimationEditorPreviewScene::GetAllPreviewMeshComponents() const
```

AST · строки 166–175

```
168 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents;
169 Объявляет — const AActor* MyActor = GetActor();
170 Если (MyActor)
172   Вызывает MyActor->GetComponents(PreviewMeshComponents, true)
174 Возвращает PreviewMeshComponents
```

<a id="sym-1068824"></a>

## FAnimationEditorPreviewScene::ForEachPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 177 · function

```
void FAnimationEditorPreviewScene::ForEachPreviewMesh(TFunction<void (UDebugSkelMeshComponent *)> PerMeshFunction)
```

AST · строки 177–189

```
179 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents;
180 Объявляет — const AActor* MyActor = GetActor();
181 Если (MyActor)
183   Вызывает MyActor->GetComponents(PreviewMeshComponents, true)
184   Перебор — for (UDebugSkelMeshComponent* PreviewMesh : PreviewMeshComponents)
186     Вызывает PerMeshFunction(PreviewMesh)
```

<a id="sym-1068825"></a>

## FAnimationEditorPreviewScene::SetPreviewMeshComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 191 · function

```
void FAnimationEditorPreviewScene::SetPreviewMeshComponent(UDebugSkelMeshComponent * InSkeletalMeshComponent)
```

AST · строки 191–200

```
193 Записывает в SkeletalMeshComponent значение InSkeletalMeshComponent
195 Если (SkeletalMeshComponent)
197   Записывает в SkeletalMeshComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FAnimationEditorPreviewScene::PreviewComponentSelectionOverride)
198   Вызывает SkeletalMeshComponent->PushSelectionToProxy()
```

<a id="sym-1068826"></a>

## FAnimationEditorPreviewScene::SetPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 202 · function

```
void FAnimationEditorPreviewScene::SetPreviewMesh(USkeletalMesh * NewPreviewMesh,bool bAllowOverrideBaseMesh)
```

AST · строки 202–247

```
204 Если (NewPreviewMesh != nullptr && GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid() && !GetEditableSkeleton()->GetSkeleton().IsCompatibleMesh(NewPreviewMesh))
207   Объявляет — const USkeleton& Skeleton = GetEditableSkeleton()->GetSkeleton();
208   Объявляет — const bool bSkipSkeletonCompatibility = PersonaToolkit.IsValid() && PersonaToolkit.Pin()->CanPreviewMeshUseDifferentSkeleton();
209   Если (NewPreviewMesh->GetSkeleton() && (bSkipSkeletonCompatibility || Skeleton.IsCompatibleForEditor(NewPreviewMesh->GetSkeleton())))
211     Вызывает SetPreviewMeshInternal(NewPreviewMesh)
213   Иначе
216     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RenerateSkeleton", "The preview mesh hierarchy doesn't match with Skeleton anymore. Would you like to regenerate skeleton?")) == EAppReturnType::Yes)
218       Вызывает GetEditableSkeleton()->RecreateBoneTree(NewPreviewMesh)
219       Вызывает SetPreviewMeshInternal(NewPreviewMesh)
221     Иначе
224       Объявляет — FFormatNamedArguments Args;
225       Вызывает Args.Add(TEXT("PreviewMeshName"), FText::FromString(NewPreviewMesh->GetName()))
226       Вызывает Args.Add(TEXT("TargetSkeletonName"), FText::FromString(Skeleton.GetName()))
227       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SkeletalMeshIncompatible", "Skeletal Mesh \"{PreviewMeshName}\" incompatible with Skeleton \"{TargetSkeletonName}\""), Args));
228       Записывает в Info.ExpireDuration значение 3.0f
229       Записывает в Info.bUseLargeFont значение false
230       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
231       Если (Notification.IsValid())
233         Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
238 Иначе
240   Вызывает SetPreviewMeshInternal(NewPreviewMesh)
246 Вызывает RefreshAdditionalMeshes(bAllowOverrideBaseMesh)
```

<a id="sym-1068827"></a>

## FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 249 · function

```
void FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint(UAnimBlueprint * InAnimBlueprint,UAnimBlueprint * InOverlayOrSubAnimBlueprint)
```

AST · строки 249–278

```
251 Объявляет — auto ValidateSelfOverlay = [InOverlayOrSubAnimBlueprint, InAnimBlueprint]() { if (InOverlayOrSubAnimBlueprint == InAnimBlueprint) { UE_LOGFMT(LogAnimation, Warning, "Anim BP '{AnimBP}' is using itself as a preview overlay, which would cause crashes or infinite recursion. Skipping and applying non-overlaid anim BP instead", InAnimBlueprint->GetName()); return false; } return true; };
261 Если (InOverlayOrSubAnimBlueprint && ValidateSelfOverlay())
263   Вызывает SkeletalMeshComponent->SetAnimInstanceClass(InAnimBlueprint ? InAnimBlueprint->GeneratedClass : nullptr)
264   Объявляет — EPreviewAnimationBlueprintApplicationMethod ApplicationMethod = InOverlayOrSubAnimBlueprint->GetPreviewAnimationBlueprintApplicationMethod();
265   Если (ApplicationMethod == EPreviewAnimationBlueprintApplicationMethod::LinkedLayers)
267     Вызывает SkeletalMeshComponent->LinkAnimClassLayers(InOverlayOrSubAnimBlueprint ? InOverlayOrSubAnimBlueprint->GeneratedClass.Get() : nullptr)
269   Иначе
269     Если (ApplicationMethod == EPreviewAnimationBlueprintApplicationMethod::LinkedAnimGraph)
271       Вызывает SkeletalMeshComponent->LinkAnimGraphByTag(InOverlayOrSubAnimBlueprint->GetPreviewAnimationBlueprintTag(), InOverlayOrSubAnimBlueprint ? InOverlayOrSubAnimBlueprint->GeneratedClass.Get() : nullptr)
274 Иначе
276   Вызывает SkeletalMeshComponent->SetAnimInstanceClass(InAnimBlueprint ? InAnimBlueprint->GeneratedClass : nullptr)
```

<a id="sym-1068828"></a>

## FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint::__anon6e1be6940102

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 252 · function

```
FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint::__anon6e1be6940102()
```

Лямбда AST · строки 252–259

```
251 Захват лямбды — [InOverlayOrSubAnimBlueprint, InAnimBlueprint]
253 Если (InOverlayOrSubAnimBlueprint == InAnimBlueprint)
255   Вызывает UE_LOGFMT(LogAnimation, Warning, "Anim BP '{AnimBP}' is using itself as a preview overlay, which would cause crashes or infinite recursion. Skipping and applying non-overlaid anim BP instead", InAnimBlueprint->GetName())
256   Возвращает false
258 Возвращает true
```

<a id="sym-1068829"></a>

## FAnimationEditorPreviewScene::GetPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 280 · function

```
USkeletalMesh * FAnimationEditorPreviewScene::GetPreviewMesh() const
```

Возвращает результат PreviewSceneDescription->PreviewMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает PreviewSceneDescription->PreviewMesh.Get()
```

<a id="sym-1068830"></a>

## FAnimationEditorPreviewScene::SetPreviewMeshInternal

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 285 · function

```
void FAnimationEditorPreviewScene::SetPreviewMeshInternal(USkeletalMesh * NewPreviewMesh)
```

AST · строки 285–377

```
287 Объявляет — USkeletalMesh* OldPreviewMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
290 Объявляет — USkeletalMeshComponent* DebuggedSkeletalMeshComponent = nullptr;
291 Если (SkeletalMeshComponent->GetAnimInstance())
293   Если (PersonaToolkit.IsValid())
295     Объявляет — UAnimBlueprint* SourceBlueprint = PersonaToolkit.Pin()->GetAnimBlueprint();
296     Если (SourceBlueprint)
298       Объявляет — UAnimInstance* DebuggedAnimInstance = Cast<UAnimInstance>(SourceBlueprint->GetObjectBeingDebugged());
299       Если (DebuggedAnimInstance)
301         Записывает в DebuggedSkeletalMeshComponent значение DebuggedAnimInstance->GetSkelMeshComponent()
308 Записывает в PreviewSceneDescription->PreviewMesh значение NewPreviewMesh
311 Записывает в SkeletalMeshComponent->bCanHighlightSelectedSections значение true
313 Вызывает ValidatePreviewAttachedAssets(NewPreviewMesh)
315 Если (NewPreviewMesh != SkeletalMeshComponent->GetSkeletalMeshAsset())
319   Объявляет — UAnimationAsset* AnimAssetToPlay = nullptr;
320   Объявляет — float PlayPosition = 0.f;
321   Объявляет — bool bPlaying = false;
322   Объявляет — bool bNeedsToCopyAnimationData = bIsBeingConstructed == false && SkeletalMeshComponent->GetAnimInstance() && SkeletalMeshComponent->GetAnimInstance() == SkeletalMeshComponent->PreviewInstance;
323   Если (bNeedsToCopyAnimationData && NewPreviewMesh)
325     Записывает в AnimAssetToPlay значение SkeletalMeshComponent->PreviewInstance->GetCurrentAsset()
326     Записывает в PlayPosition значение SkeletalMeshComponent->PreviewInstance->GetCurrentTime()
327     Записывает в bPlaying значение SkeletalMeshComponent->PreviewInstance->IsPlaying()
330   Вызывает SkeletalMeshComponent->EmptyOverrideMaterials()
331   Вызывает SkeletalMeshComponent->SetSkeletalMesh(NewPreviewMesh)
333   Если (bNeedsToCopyAnimationData && (NewPreviewMesh == nullptr || AnimAssetToPlay != nullptr))
335     Вызывает SetPreviewAnimationAsset(AnimAssetToPlay)
336     Вызывает SkeletalMeshComponent->PreviewInstance->SetPosition(PlayPosition)
337     Вызывает SkeletalMeshComponent->PreviewInstance->SetPlaying(bPlaying)
340 Иначе
342   Вызывает SkeletalMeshComponent->InitAnim(true)
345 Если (NewPreviewMesh != nullptr)
347   Вызывает AddComponent(SkeletalMeshComponent, FTransform::Identity)
350   Вызывает NewPreviewMesh->SetFlags(RF_Transactional)
352   Вызывает AddPreviewAttachedObjects()
354   Записывает в SkeletalMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
359 Если (const TSharedPtr<IPersonaToolkit>& PersonaToolkitPinned = PersonaToolkit.Pin())
361   Если (UAnimBlueprint* SourceBlueprint = PersonaToolkitPinned->GetAnimBlueprint())
363     Если (DebuggedSkeletalMeshComponent && DebuggedSkeletalMeshComponent->GetAnimInstance() && DebuggedSkeletalMeshComponent->GetAnimInstance()->IsA(SourceBlueprint->GeneratedClass))
365       Вызывает PersonaUtils::SetObjectBeingDebugged(SourceBlueprint, DebuggedSkeletalMeshComponent->GetAnimInstance())
369     Если (DebuggedSkeletalMeshComponent == nullptr && NewPreviewMesh != nullptr && SkeletalMeshComponent->GetAnimInstance() && SkeletalMeshComponent->GetAnimInstance()->IsA(SourceBlueprint->GeneratedClass))
371       Вызывает PersonaUtils::SetObjectBeingDebugged(SourceBlueprint, SkeletalMeshComponent->GetAnimInstance())
376 Вызывает OnPreviewMeshChanged.Broadcast(OldPreviewMesh, NewPreviewMesh)
```

<a id="sym-1068831"></a>

## FAnimationEditorPreviewScene::ValidatePreviewAttachedAssets

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 379 · function

```
void FAnimationEditorPreviewScene::ValidatePreviewAttachedAssets(USkeletalMesh * PreviewSkeletalMesh)
```

AST · строки 379–404

```
382 Объявляет — int32 NumBrokenAssets = GetEditableSkeleton().IsValid() ? GetEditableSkeleton()->ValidatePreviewAttachedObjects() : 0;
383 Если (PreviewSkeletalMesh)
385   Обновляет NumBrokenAssets операцией += с PreviewSkeletalMesh->ValidatePreviewAttachedObjects()
388 Если (NumBrokenAssets > 0)
391   Объявляет — FFormatNamedArguments Args;
392   Вызывает Args.Add(TEXT("NumBrokenAssets"), NumBrokenAssets)
393   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("MissingPreviewAttachedAssets", "{NumBrokenAssets} attached assets could not be found on loading and were removed"), Args));
395   Записывает в Info.bUseLargeFont значение false
396   Записывает в Info.ExpireDuration значение 5.0f
398   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
399   Если (Notification.IsValid())
401     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1068832"></a>

## FAnimationEditorPreviewScene::SetAdditionalMeshes

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 406 · function

```
void FAnimationEditorPreviewScene::SetAdditionalMeshes(class UDataAsset * InAdditionalMeshes)
```

AST · строки 406–414

```
408 Если (GetEditableSkeleton().IsValid())
410   Вызывает GetEditableSkeleton()->SetAdditionalPreviewSkeletalMeshes(InAdditionalMeshes)
413 Вызывает RefreshAdditionalMeshes(true)
```

<a id="sym-1068833"></a>

## FAnimationEditorPreviewScene::SetAdditionalMeshesSelectable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 416 · function

```
void FAnimationEditorPreviewScene::SetAdditionalMeshesSelectable(bool bSelectable)
```

Выполняет присваивание bAdditionalMeshesSelectable из bSelectable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–419

```
418 Записывает в bAdditionalMeshesSelectable значение bSelectable
```

<a id="sym-1068834"></a>

## FAnimationEditorPreviewScene::RefreshAdditionalMeshes

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 421 · function

```
void FAnimationEditorPreviewScene::RefreshAdditionalMeshes(bool bAllowOverrideBaseMesh)
```

AST · строки 421–502

```
424 Перебор — for (USkeletalMeshComponent* Component : AdditionalMeshes)
426   Объявляет — UAnimInstance* AnimInst = Component->GetAnimInstance();
427   Если (AnimInst && AnimInst->IsA(UAnimPreviewAttacheInstance::StaticClass()))
429     Вызывает AnimInst->Montage_Stop(0.0f)
431     Вызывает FAnimCustomInstanceHelper::UnbindFromSkeletalMeshComponent<UAnimPreviewAttacheInstance>(Component)
434   Вызывает RemoveComponent(Component)
437 Вызывает AdditionalMeshes.Empty()
440 Объявляет — UDataAsset* PreviewSceneAdditionalMeshes = GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid() ? GetEditableSkeleton()->GetSkeleton().GetAdditionalPreviewSkeletalMeshes() : nullptr;
443 Если (PreviewSceneAdditionalMeshes == nullptr)
445   Записывает в PreviewSceneAdditionalMeshes значение PreviewSceneDescription->DefaultAdditionalMeshes
448 Если (PreviewSceneAdditionalMeshes != nullptr)
450   Объявляет — const bool bUseCustomAnimBP = GetMutableDefault<UPersonaOptions>()->bAllowPreviewMeshCollectionsToUseCustomAnimBP;
453   Объявляет — const IPreviewCollectionInterface* PreviewCollection = Cast<IPreviewCollectionInterface>(PreviewSceneAdditionalMeshes);
454   Если (PreviewCollection)
456     Если (bAllowOverrideBaseMesh)
458       Объявляет — USkeletalMesh* BaseMesh = PreviewCollection->GetPreviewBaseMesh();
459       Если (BaseMesh)
461         Вызывает SetPreviewMeshInternal(BaseMesh)
465     Если (bAllowAdditionalMeshes)
467       Объявляет — TArray<USkeletalMesh*> ValidMeshes;
468       Объявляет — TArray<TSubclassOf<UAnimInstance>> AnimInstances;
469       Вызывает PreviewCollection->GetPreviewSkeletalMeshes(ValidMeshes, AnimInstances)
470       Объявляет — const int32 NumMeshes = ValidMeshes.Num();
471       Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes; ++MeshIndex)
473         Объявляет — USkeletalMesh* SkeletalMesh = ValidMeshes[MeshIndex];
474         Если (SkeletalMesh)
476           Объявляет — USkeletalMeshComponent* NewComp = NewObject<USkeletalMeshComponent>(Actor);
477           Записывает в NewComp->bSelectable значение bAdditionalMeshesSelectable
478           Вызывает NewComp->RegisterComponent()
479           Вызывает NewComp->SetSkeletalMesh(SkeletalMesh)
480           Вызывает AddComponent(NewComp, FTransform::Identity, true)
482           Если (NewComp->GetAttachParent() && NewComp->GetAttachParent()->Bounds.SphereRadius > 0)
484             Записывает в NewComp->bUseAttachParentBound значение true
486           Если (bUseCustomAnimBP && AnimInstances.IsValidIndex(MeshIndex) && AnimInstances[MeshIndex] != nullptr)
488             Вызывает NewComp->SetAnimInstanceClass(AnimInstances[MeshIndex])
491           Если (NewComp->GetAnimInstance() == nullptr)
493             Объявляет — bool bWasCreated = false;
494             Вызывает FAnimCustomInstanceHelper::BindToSkeletalMeshComponent<UAnimPreviewAttacheInstance>(NewComp,bWasCreated)
496           Вызывает AdditionalMeshes.Add(NewComp)
```

<a id="sym-1068835"></a>

## FAnimationEditorPreviewScene::AddPreviewAttachedObjects

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 504 · function

```
void FAnimationEditorPreviewScene::AddPreviewAttachedObjects()
```

AST · строки 504–535

```
506 Если (PersonaToolkit.IsValid())
509   Объявляет — USkeletalMesh* Mesh = PersonaToolkit.Pin()->GetMesh();
511   Если ( Mesh )
513     Объявляет — FPreviewAssetAttachContainer& PreviewAssetAttachContainer = Mesh->GetPreviewAttachedAssetContainer();
514     Цикл — for(int32 Index = 0; Index < PreviewAssetAttachContainer.Num(); Index++)
516       Объявляет — FPreviewAttachedObjectPair& PreviewAttachedObject = PreviewAssetAttachContainer[Index];
518       Вызывает AttachObjectToPreviewComponent(PreviewAttachedObject.GetAttachedObject(), PreviewAttachedObject.AttachedTo)
523 Если (GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid())
525   Объявляет — const USkeleton& Skeleton = GetEditableSkeleton()->GetSkeleton();
528   Цикл — for(int32 i = 0; i < Skeleton.PreviewAttachedAssetContainer.Num(); i++)
530     Объявляет — const FPreviewAttachedObjectPair& PreviewAttachedObject = Skeleton.PreviewAttachedAssetContainer[i];
532     Вызывает AttachObjectToPreviewComponent(PreviewAttachedObject.GetAttachedObject(), PreviewAttachedObject.AttachedTo)
```

<a id="sym-1068836"></a>

## FAnimationEditorPreviewScene::AttachObjectToPreviewComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 537 · function

```
bool FAnimationEditorPreviewScene::AttachObjectToPreviewComponent(UObject * Object,FName AttachTo)
```

AST · строки 537–572

```
539 Если (PersonaUtils::GetComponentForAttachedObject(SkeletalMeshComponent, Object, AttachTo))
541   Возвращает false
544 Объявляет — TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(Object->GetClass());
545 Если (SkeletalMeshComponent && *ComponentClass && ComponentClass->IsChildOf(USceneComponent::StaticClass()))
548   Объявляет — AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings();
549   Вызывает WorldSettings->SetFlags(RF_Transactional)
550   Вызывает WorldSettings->Modify()
552   Объявляет — USceneComponent* SceneComponent = NewObject<USceneComponent>(WorldSettings, ComponentClass, NAME_None, RF_Transactional);
554   Вызывает FComponentAssetBrokerage::AssignAssetToComponent(SceneComponent, Object)
556   Если (UParticleSystemComponent* NewPSysComp = Cast<UParticleSystemComponent>(SceneComponent))
559     Вызывает NewPSysComp->SetTickGroup(TG_PostUpdateWork)
563   Вызывает SkeletalMeshComponent->SetFlags(RF_Transactional)
564   Вызывает SkeletalMeshComponent->Modify()
567   Вызывает SceneComponent->SetupAttachment(SkeletalMeshComponent, AttachTo)
568   Вызывает SceneComponent->RegisterComponent()
569   Возвращает true
571 Возвращает false
```

<a id="sym-1068837"></a>

## FAnimationEditorPreviewScene::RemoveAttachedObjectFromPreviewComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 574 · function

```
void FAnimationEditorPreviewScene::RemoveAttachedObjectFromPreviewComponent(UObject * Object,FName AttachedTo)
```

AST · строки 574–602

```
577 Если (SkeletalMeshComponent)
579   Объявляет — AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings();
580   Вызывает WorldSettings->SetFlags(RF_Transactional)
581   Вызывает WorldSettings->Modify()
584   Вызывает SkeletalMeshComponent->SetFlags(RF_Transactional)
585   Вызывает SkeletalMeshComponent->Modify()
587   Цикл — for (int32 I= SkeletalMeshComponent->GetAttachChildren().Num()-1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
589     Объявляет — USceneComponent* ChildComponent = SkeletalMeshComponent->GetAttachChildren()[I];
590     Объявляет — UObject* Asset = FComponentAssetBrokerage::GetAssetFromComponent(ChildComponent);
592     Если ( Asset == Object && ChildComponent->GetAttachSocketName() == AttachedTo)
597       Вызывает CleanupComponent(SkeletalMeshComponent->GetAttachChildren()[I])
598       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1068838"></a>

## FAnimationEditorPreviewScene::InvalidateViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 604 · function

```
void FAnimationEditorPreviewScene::InvalidateViews()
```

Передаёт управление OnInvalidateViews.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает OnInvalidateViews.Broadcast()
```

<a id="sym-1068839"></a>

## FAnimationEditorPreviewScene::FocusViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 609 · function

```
void FAnimationEditorPreviewScene::FocusViews()
```

Передаёт управление OnFocusViews.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает OnFocusViews.Broadcast()
```

<a id="sym-1068840"></a>

## FAnimationEditorPreviewScene::RemoveAttachedComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 614 · function

```
void FAnimationEditorPreviewScene::RemoveAttachedComponent(bool bRemovePreviewAttached)
```

AST · строки 614–687

```
616 Объявляет — TMap<UObject*, TArray<FName>> PreviewAttachedObjects;
618 Если ( !bRemovePreviewAttached )
620   Если (GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid())
622     Объявляет — const USkeleton& Skeleton = GetEditableSkeleton()->GetSkeleton();
623     Цикл — for(auto Iter = Skeleton.PreviewAttachedAssetContainer.CreateConstIterator(); Iter; ++Iter)
625       Вызывает PreviewAttachedObjects.FindOrAdd(Iter->GetAttachedObject()).Add(Iter->AttachedTo)
629   Если ( USkeletalMesh* PreviewMesh = PersonaToolkit.Pin()->GetMesh() )
631     Цикл — for(auto Iter = PreviewMesh->GetPreviewAttachedAssetContainer().CreateConstIterator(); Iter; ++Iter)
633       Вызывает PreviewAttachedObjects.FindOrAdd(Iter->GetAttachedObject()).Add(Iter->AttachedTo)
639 Если (SkeletalMeshComponent)
641   Цикл — for (int32 I= SkeletalMeshComponent->GetAttachChildren().Num()-1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
643     Объявляет — USceneComponent* ChildComponent = SkeletalMeshComponent->GetAttachChildren()[I];
644     Объявляет — UObject* Asset = FComponentAssetBrokerage::GetAssetFromComponent(ChildComponent);
646     Объявляет — bool bRemove = true;
649     Если ( !bRemovePreviewAttached )
652       Если (PreviewAttachedObjects.Contains(Asset))
654         Если (PreviewAttachedObjects.Find(Asset)->Contains(ChildComponent->GetAttachSocketName()))
656           Записывает в bRemove значение false
662     Если (AdditionalMeshes.Contains(ChildComponent))
664       Записывает в bRemove значение false
668     Если (OnRemoveAttachedComponentFilter.IsBound() && !OnRemoveAttachedComponentFilter.Execute(ChildComponent))
670       Записывает в bRemove значение false
673     Если (bRemove)
678       Вызывает CleanupComponent(SkeletalMeshComponent->GetAttachChildren()[I])
682   Если ( bRemovePreviewAttached )
684     Вызывает check(SkeletalMeshComponent->GetAttachChildren().Num() == 0)
```

<a id="sym-1068841"></a>

## FAnimationEditorPreviewScene::CleanupComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 689 · function

```
void FAnimationEditorPreviewScene::CleanupComponent(USceneComponent * Component)
```

AST · строки 689–703

```
691 Если (Component)
693   Цикл — for (int32 I = Component->GetAttachChildren().Num() - 1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
695     Вызывает CleanupComponent(Component->GetAttachChildren()[I])
698   Вызывает check(Component->GetAttachChildren().Num() == 0)
700   Вызывает RemoveComponent(Component)
701   Вызывает Component->DestroyComponent()
```

<a id="sym-1068842"></a>

## FAnimationEditorPreviewScene::SetPreviewAnimationAsset

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 705 · function

```
void FAnimationEditorPreviewScene::SetPreviewAnimationAsset(UAnimationAsset * AnimAsset,bool bEnablePreview)
```

AST · строки 705–733

```
707 Если (SkeletalMeshComponent)
709   Объявляет — const USkeleton* Skeleton = GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid() ? &GetEditableSkeleton()->GetSkeleton() : nullptr;
712   Вызывает RemoveAttachedComponent(false)
714   Если (AnimAsset != nullptr)
717     Если (AnimAsset == GetPreviewAnimationAsset() && SkeletalMeshComponent->IsPreviewOn())
719       Завершает вызов без значения
723     Если (AnimAsset->GetSkeleton() == nullptr)
725       Завершает вызов без значения
729   Вызывает SkeletalMeshComponent->EnablePreview(bEnablePreview, AnimAsset)
732 Вызывает OnAnimChanged.Broadcast(AnimAsset)
```

<a id="sym-1068843"></a>

## FAnimationEditorPreviewScene::GetPreviewAnimationAsset

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 735 · function

```
UAnimationAsset * FAnimationEditorPreviewScene::GetPreviewAnimationAsset() const
```

AST · строки 735–747

```
737 Если (SkeletalMeshComponent)
740   Если (SkeletalMeshComponent->PreviewInstance != nullptr)
742     Возвращает SkeletalMeshComponent->PreviewInstance->GetCurrentAsset()
746 Возвращает nullptr
```

<a id="sym-1068844"></a>

## FAnimationEditorPreviewScene::SetFloorLocation

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 749 · function

```
void FAnimationEditorPreviewScene::SetFloorLocation(const FVector & InPosition)
```

AST · строки 749–752

```
751 Вызывает FloorMeshComponent->SetWorldTransform(FTransform(FQuat::Identity, InPosition, FVector(3.0f, 3.0f, 1.0f)))
```

<a id="sym-1068845"></a>

## FAnimationEditorPreviewScene::ShowReferencePose

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 754 · function

```
void FAnimationEditorPreviewScene::ShowReferencePose(bool bShowRefPose,bool bResetBoneTransforms)
```

AST · строки 754–785

```
756 Если (SkeletalMeshComponent)
758   Вызывает SkeletalMeshComponent->ShowReferencePose(bShowRefPose)
761   Если (bResetBoneTransforms && SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
763     Объявляет — bool bModified = false;
764     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetBoneTransforms", "Reset Bone Transforms"));
766     Объявляет — int32 NumBones = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton().GetNum();
767     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
769       Объявляет — FName BoneName = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton().GetBoneName(BoneIndex);
770       Объявляет — const FAnimNode_ModifyBone* ModifiedBone = SkeletalMeshComponent->PreviewInstance->FindModifiedBone(BoneName);
771       Если (ModifiedBone != nullptr)
773         Если (!bModified)
775           Вызывает SkeletalMeshComponent->PreviewInstance->SetFlags(RF_Transactional)
776           Вызывает SkeletalMeshComponent->PreviewInstance->Modify()
777           Записывает в bModified значение true
780         Вызывает SkeletalMeshComponent->PreviewInstance->RemoveBoneModification(BoneName)
```

<a id="sym-1068846"></a>

## FAnimationEditorPreviewScene::IsShowReferencePoseEnabled

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 787 · function

```
bool FAnimationEditorPreviewScene::IsShowReferencePoseEnabled() const
```

Возвращает результат SkeletalMeshComponent->IsReferencePoseShown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает SkeletalMeshComponent->IsReferencePoseShown()
```

<a id="sym-1068847"></a>

## FAnimationEditorPreviewScene::SetDefaultAnimationMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 792 · function

```
void FAnimationEditorPreviewScene::SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode Mode,bool bShowNow)
```

AST · строки 792–800

```
794 Записывает в DefaultMode значение Mode
796 Если (bShowNow)
798   Вызывает ShowDefaultMode()
```

<a id="sym-1068848"></a>

## FAnimationEditorPreviewScene::ShowDefaultMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 802 · function

```
void FAnimationEditorPreviewScene::ShowDefaultMode()
```

AST · строки 802–846

```
804 Выбор ветви — switch (DefaultMode)
806   Ветка EPreviewSceneDefaultAnimationMode::ReferencePose
808     Вызывает ShowReferencePose(true)
809     Выходит из ближайшего цикла или switch — break;
811   Ветка EPreviewSceneDefaultAnimationMode::Animation
813     Объявляет — UObject* PreviewAsset = PersonaToolkit.Pin()->GetAnimationAsset();
814     Если (PreviewAsset)
816       Вызывает SkeletalMeshComponent->EnablePreview(true, Cast<UAnimationAsset>(PreviewAsset))
819     Выходит из ближайшего цикла или switch — break;
820   Ветка EPreviewSceneDefaultAnimationMode::AnimationBlueprint
822     Вызывает SkeletalMeshComponent->EnablePreview(false, nullptr)
824     Объявляет — UAnimBlueprint* AnimBlueprint = PersonaToolkit.Pin()->GetAnimBlueprint();
825     Если (AnimBlueprint)
827       Объявляет — UAnimBlueprint* PreviewAnimBlueprint = AnimBlueprint->GetPreviewAnimationBlueprint();
829       Если (PreviewAnimBlueprint)
831         Вызывает SetPreviewAnimationBlueprint(PreviewAnimBlueprint, AnimBlueprint)
833       Иначе
835         Вызывает SetPreviewAnimationBlueprint(AnimBlueprint, nullptr)
839     Выходит из ближайшего цикла или switch — break;
840   Ветка EPreviewSceneDefaultAnimationMode::Custom
842     Вызывает SkeletalMeshComponent->SetCustomDefaultPose()
843     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1068849"></a>

## FAnimationEditorPreviewScene::GetPreviewAssetTooltip

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 848 · function

```
FText FAnimationEditorPreviewScene::GetPreviewAssetTooltip(bool bEditingAnimBlueprint) const
```

AST · строки 848–878

```
851 Если (IsShowReferencePoseEnabled())
853   Объявляет — FText PreviewFormat(LOCTEXT("PreviewFormat", "Preview {0}"));
855   Если (bEditingAnimBlueprint)
857     Объявляет — UAnimBlueprint* AnimBP = PersonaToolkit.Pin()->GetAnimBlueprint();
858     Если (AnimBP)
860       Возвращает FText::Format(PreviewFormat, FText::FromString(AnimBP->GetName()))
863   Иначе
865     Объявляет — UObject* PreviewAsset = PersonaToolkit.Pin()->GetAnimationAsset();
866     Если (PreviewAsset)
868       Возвращает FText::Format(PreviewFormat, FText::FromString(PreviewAsset->GetName()))
872   Возвращает LOCTEXT("NoPreviewAvailable", "None Available. Please select asset to preview.")
874 Иначе
876   Возвращает FText::Format(LOCTEXT("CurrentlyPreviewingFormat", "Currently previewing {0}"), FText::FromString(SkeletalMeshComponent->GetPreviewText()))
```

<a id="sym-1068850"></a>

## FAnimationEditorPreviewScene::ClearSelectedBone

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 880 · function

```
void FAnimationEditorPreviewScene::ClearSelectedBone()
```

AST · строки 880–894

```
882 Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
884 Записывает в SelectedBoneIndex значение INDEX_NONE
886 Если (SkeletalMeshComponent)
888   Вызывает SkeletalMeshComponent->BonesOfInterest.Empty()
891 Вызывает OnSelectedBonesChanged.Broadcast({NAME_None}, ESelectInfo::Direct)
893 Вызывает InvalidateViews()
```

<a id="sym-1068851"></a>

## FAnimationEditorPreviewScene::SetSelectedBone

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 896 · function

```
void FAnimationEditorPreviewScene::SetSelectedBone(const FName & BoneName,ESelectInfo::Type InSelectInfo)
```

AST · строки 896–904

```
898 Объявляет — const int32 BoneIndex = GetEditableSkeleton().IsValid() && GetEditableSkeleton()->IsSkeletonValid() ? GetEditableSkeleton()->GetSkeleton().GetReferenceSkeleton().FindBoneIndex(BoneName) : INDEX_NONE;
900 Если (BoneIndex != INDEX_NONE)
902   Вызывает SetSelectedBones({BoneName}, InSelectInfo)
```

<a id="sym-1068852"></a>

## FAnimationEditorPreviewScene::SetSelectedBones

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 906 · function

```
void FAnimationEditorPreviewScene::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

AST · строки 906–950

```
908 Если (!GetEditableSkeleton().IsValid() || !GetEditableSkeleton()->IsSkeletonValid())
910   Завершает вызов без значения
913 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = GetEditableSkeleton()->GetSkeleton().GetReferenceSkeleton();
915 Объявляет — TArray<FName> BoneNames;
916 Вызывает Algo::CopyIf(InBoneNames, BoneNames, [&ReferenceSkeleton](const FName& BoneName) { return ReferenceSkeleton.FindBoneIndex(BoneName) != INDEX_NONE; })
921 Если (BoneNames.IsEmpty())
923   Завершает вызов без значения
926 Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
928 Вызывает ClearSelectedBone()
929 Вызывает ClearSelectedSocket()
930 Вызывает ClearSelectedActor()
934 Перебор — for (const FName& BoneName : BoneNames)
936   Объявляет — const int32 MeshBoneIndex = SkeletalMeshComponent->GetBoneIndex(BoneName);
937   Если (MeshBoneIndex != INDEX_NONE)
939     Если (SelectedBoneIndex == INDEX_NONE)
941       Записывает в SelectedBoneIndex значение MeshBoneIndex
943     Вызывает SkeletalMeshComponent->BonesOfInterest.Add(SelectedBoneIndex)
947 Вызывает InvalidateViews()
949 Вызывает OnSelectedBonesChanged.Broadcast(BoneNames, InSelectInfo)
```

<a id="sym-1068853"></a>

## FAnimationEditorPreviewScene::SetSelectedBones::__anon6e1be6940202

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 917 · function

```
FAnimationEditorPreviewScene::SetSelectedBones::__anon6e1be6940202(const FName& BoneName)
```

Лямбда AST · строки 917–919

```
916 Захват лямбды — [&ReferenceSkeleton]
918 Возвращает ReferenceSkeleton.FindBoneIndex(BoneName) != INDEX_NONE
```

<a id="sym-1068854"></a>

## FAnimationEditorPreviewScene::SetSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 952 · function

```
void FAnimationEditorPreviewScene::SetSelectedSocket(const FSelectedSocketInfo & SocketInfo)
```

AST · строки 952–964

```
954 Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
956 Вызывает ClearSelectedBone()
957 Вызывает ClearSelectedActor()
959 Записывает в SelectedSocket значение SocketInfo
961 Вызывает OnSelectedSocketChanged.Broadcast(SelectedSocket)
963 Вызывает InvalidateViews()
```

<a id="sym-1068855"></a>

## FAnimationEditorPreviewScene::ClearSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 966 · function

```
void FAnimationEditorPreviewScene::ClearSelectedSocket()
```

AST · строки 966–975

```
968 Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
970 Вызывает SelectedSocket.Reset()
972 Вызывает OnSelectedSocketChanged.Broadcast(SelectedSocket)
974 Вызывает InvalidateViews()
```

<a id="sym-1068856"></a>

## FAnimationEditorPreviewScene::SetSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 977 · function

```
void FAnimationEditorPreviewScene::SetSelectedActor(AActor * InActor)
```

AST · строки 977–985

```
979 Вызывает ClearSelectedBone()
980 Вызывает ClearSelectedSocket()
982 Записывает в SelectedActor значение InActor
984 Вызывает InvalidateViews()
```

<a id="sym-1068857"></a>

## FAnimationEditorPreviewScene::ClearSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 987 · function

```
void FAnimationEditorPreviewScene::ClearSelectedActor()
```

AST · строки 987–992

```
989 Записывает в SelectedActor значение nullptr
991 Вызывает InvalidateViews()
```

<a id="sym-1068858"></a>

## FAnimationEditorPreviewScene::DeselectAll

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 994 · function

```
void FAnimationEditorPreviewScene::DeselectAll()
```

AST · строки 994–1003

```
996 Вызывает ClearSelectedBone()
997 Вызывает ClearSelectedSocket()
998 Вызывает ClearSelectedActor()
1000 Вызывает OnDeselectAll.Broadcast()
1002 Вызывает InvalidateViews()
```

<a id="sym-1068859"></a>

## FAnimationEditorPreviewScene::IsRecordAvailable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1005 · function

```
bool FAnimationEditorPreviewScene::IsRecordAvailable() const
```

AST · строки 1005–1009

```
1008 Возвращает (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
```

<a id="sym-1068860"></a>

## FAnimationEditorPreviewScene::GetRecordStatusImage

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1011 · function

```
FSlateIcon FAnimationEditorPreviewScene::GetRecordStatusImage() const
```

AST · строки 1011–1019

```
1013 Если (IsRecording())
1015   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.StopRecordAnimation")
1018 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.StartRecordAnimation")
```

<a id="sym-1068861"></a>

## FAnimationEditorPreviewScene::GetRecordMenuLabel

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1021 · function

```
FText FAnimationEditorPreviewScene::GetRecordMenuLabel() const
```

AST · строки 1021–1029

```
1023 Если (IsRecording())
1025   Возвращает LOCTEXT("Persona_StopRecordAnimationMenuLabel", "Stop Record Animation")
1028 Возвращает LOCTEXT("Persona_StartRecordAnimationMenuLabel", "Start Record Animation")
```

<a id="sym-1068862"></a>

## FAnimationEditorPreviewScene::GetRecordStatusLabel

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1031 · function

```
FText FAnimationEditorPreviewScene::GetRecordStatusLabel() const
```

AST · строки 1031–1043

```
1033 Объявляет — bool bInRecording = false;
1034 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>(TEXT("Persona"));
1035 Вызывает PersonaModule.OnIsRecordingActive().ExecuteIfBound(SkeletalMeshComponent, bInRecording)
1037 Если (bInRecording)
1039   Возвращает LOCTEXT("Persona_StopRecordAnimationLabel", "Stop")
1042 Возвращает LOCTEXT("Persona_StartRecordAnimationLabel", "Record")
```

<a id="sym-1068863"></a>

## FAnimationEditorPreviewScene::GetRecordStatusTooltip

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1045 · function

```
FText FAnimationEditorPreviewScene::GetRecordStatusTooltip() const
```

AST · строки 1045–1057

```
1047 Объявляет — bool bInRecording = false;
1048 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>(TEXT("Persona"));
1049 Вызывает PersonaModule.OnIsRecordingActive().ExecuteIfBound(SkeletalMeshComponent, bInRecording)
1051 Если (bInRecording)
1053   Возвращает LOCTEXT("Persona_StopRecordAnimation", "Stop Record Animation")
1056 Возвращает LOCTEXT("Persona_StartRecordAnimation", "Start Record Animation")
```

<a id="sym-1068864"></a>

## FAnimationEditorPreviewScene::RecordAnimation

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1059 · function

```
void FAnimationEditorPreviewScene::RecordAnimation()
```

AST · строки 1059–1075

```
1061 Объявляет — bool bInRecording = false;
1062 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>(TEXT("Persona"));
1063 Вызывает PersonaModule.OnIsRecordingActive().ExecuteIfBound(SkeletalMeshComponent, bInRecording)
1065 Если (bInRecording)
1067   Вызывает PersonaModule.OnStopRecording().ExecuteIfBound(SkeletalMeshComponent)
1069 Иначе
1071   Вызывает PersonaModule.OnRecord().ExecuteIfBound(SkeletalMeshComponent)
1074 Вызывает OnRecordingStateChangedDelegate.Broadcast()
```

<a id="sym-1068865"></a>

## FAnimationEditorPreviewScene::IsRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1077 · function

```
bool FAnimationEditorPreviewScene::IsRecording() const
```

AST · строки 1077–1084

```
1079 Объявляет — bool bInRecording = false;
1080 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1081 Вызывает PersonaModule.OnIsRecordingActive().ExecuteIfBound(SkeletalMeshComponent, bInRecording)
1083 Возвращает bInRecording
```

<a id="sym-1068866"></a>

## FAnimationEditorPreviewScene::StopRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1086 · function

```
void FAnimationEditorPreviewScene::StopRecording()
```

AST · строки 1086–1092

```
1088 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1089 Вызывает PersonaModule.OnStopRecording().ExecuteIfBound(SkeletalMeshComponent)
1091 Вызывает OnRecordingStateChangedDelegate.Broadcast()
```

<a id="sym-1068867"></a>

## FAnimationEditorPreviewScene::GetCurrentRecording

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1094 · function

```
UAnimSequence * FAnimationEditorPreviewScene::GetCurrentRecording() const
```

AST · строки 1094–1100

```
1096 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1097 Объявляет — UAnimSequence* Recording = nullptr;
1098 Вызывает PersonaModule.OnGetCurrentRecording().ExecuteIfBound(SkeletalMeshComponent, Recording)
1099 Возвращает Recording
```

<a id="sym-1068868"></a>

## FAnimationEditorPreviewScene::GetCurrentRecordingTime

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1102 · function

```
float FAnimationEditorPreviewScene::GetCurrentRecordingTime() const
```

AST · строки 1102–1108

```
1104 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1105 Объявляет — float RecordingTime = 0.0f;
1106 Вызывает PersonaModule.OnGetCurrentRecordingTime().ExecuteIfBound(SkeletalMeshComponent, RecordingTime)
1107 Возвращает RecordingTime
```

<a id="sym-1068869"></a>

## FAnimationEditorPreviewScene::PreviewComponentSelectionOverride

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1110 · function

```
bool FAnimationEditorPreviewScene::PreviewComponentSelectionOverride(const UPrimitiveComponent * InComponent) const
```

AST · строки 1110–1119

```
1112 Если (InComponent == GetPreviewMeshComponent())
1114   Объявляет — const USkeletalMeshComponent* Component = CastChecked<USkeletalMeshComponent>(InComponent);
1115   Возвращает (Component->GetSelectedEditorSection() != INDEX_NONE || Component->GetSelectedEditorMaterial() != INDEX_NONE)
1118 Возвращает false
```

<a id="sym-1068870"></a>

## FAnimationEditorPreviewScene::CreateWindActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1121 · function

```
TWeakObjectPtr<AWindDirectionalSource> FAnimationEditorPreviewScene::CreateWindActor(UWorld * World)
```

AST · строки 1121–1129

```
1123 Объявляет — TWeakObjectPtr<AWindDirectionalSource> Wind = World->SpawnActor<AWindDirectionalSource>(PrevWindLocation, PrevWindRotation);
1125 Вызывает check(Wind.IsValid())
1127 Записывает в Wind->GetComponent()->Speed значение PrevWindStrength
1128 Возвращает Wind
```

<a id="sym-1068871"></a>

## FAnimationEditorPreviewScene::OnSetPlaybackSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1131 · function

```
void FAnimationEditorPreviewScene::OnSetPlaybackSpeed(int32 InPlaybackSpeedMode)
```

AST · строки 1131–1134

```
1133 Вызывает SetAnimationPlaybackSpeedMode(static_cast<EAnimationPlaybackSpeeds::Type>(InPlaybackSpeedMode))
```

<a id="sym-1068872"></a>

## FAnimationEditorPreviewScene::BindCommands

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1136 · function

```
void FAnimationEditorPreviewScene::BindCommands()
```

AST · строки 1136–1154

```
1138 Вызывает IPersonaPreviewScene::BindCommands()
1140 Объявляет — FUICommandList_Pinnable& CommandList = *GetPinnedCommandList();
1141 Вызывает FAnimViewportPlaybackCommands::Register()
1142 Объявляет — const FAnimViewportPlaybackCommands& ViewportPlaybackCommands = FAnimViewportPlaybackCommands::Get();
1145 Цикл — for (int32 i = 0; i < static_cast<int>(EAnimationPlaybackSpeeds::NumPlaybackSpeeds); ++i)
1147   Вызывает CommandList.FUICommandList::MapAction( ViewportPlaybackCommands.PlaybackSpeedCommands[i], FExecuteAction::CreateRaw(this, &FAnimationEditorPreviewScene::OnSetPlaybackSpeed, i), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAnimationEditorPreviewScene::IsPlaybackSpeedSelected, i) )
```

<a id="sym-1068873"></a>

## FAnimationEditorPreviewScene::CreateCommandList

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1156 · function

```
TSharedRef<FUICommandList> FAnimationEditorPreviewScene::CreateCommandList()
```

AST · строки 1156–1159

```
1158 Возвращает MakeShared<FUICommandList_Pinnable>()
```

<a id="sym-1068874"></a>

## FAnimationEditorPreviewScene::GetPinnedCommandList

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1161 · function

```
TSharedPtr<FUICommandList_Pinnable> FAnimationEditorPreviewScene::GetPinnedCommandList() const
```

AST · строки 1161–1164

```
1163 Возвращает StaticCastSharedPtr<FUICommandList_Pinnable>(UICommandList)
```

<a id="sym-1068875"></a>

## FAnimationEditorPreviewScene::EnableWind

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1166 · function

```
void FAnimationEditorPreviewScene::EnableWind(bool bEnableWind)
```

AST · строки 1166–1186

```
1168 Объявляет — UWorld* World = GetWorld();
1169 Вызывает check(World)
1171 Если (bEnableWind)
1173   Если (!WindSourceActor.IsValid())
1175     Записывает в WindSourceActor значение CreateWindActor(World)
1178 Иначе
1178   Если (WindSourceActor.IsValid())
1180     Записывает в PrevWindLocation значение WindSourceActor->GetActorLocation()
1181     Записывает в PrevWindRotation значение WindSourceActor->GetActorRotation()
1182     Записывает в PrevWindStrength значение WindSourceActor->GetComponent()->Strength
1184     Вызывает World->DestroyActor(WindSourceActor.Get())
```

<a id="sym-1068876"></a>

## FAnimationEditorPreviewScene::IsWindEnabled

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1188 · function

```
bool FAnimationEditorPreviewScene::IsWindEnabled() const
```

Возвращает результат WindSourceActor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает WindSourceActor.IsValid()
```

<a id="sym-1068877"></a>

## FAnimationEditorPreviewScene::SetWindStrength

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1193 · function

```
void FAnimationEditorPreviewScene::SetWindStrength(float SliderValue)
```

AST · строки 1193–1201

```
1195 Если (WindSourceActor.IsValid())
1197   Записывает в WindSourceActor->GetComponent()->Speed значение SliderValue
1199   Вызывает WindSourceActor->UpdateComponentTransforms()
```

<a id="sym-1068878"></a>

## FAnimationEditorPreviewScene::GetWindStrength

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1203 · function

```
float FAnimationEditorPreviewScene::GetWindStrength() const
```

AST · строки 1203–1211

```
1205 Если (WindSourceActor.IsValid())
1207   Возвращает WindSourceActor->GetComponent()->Speed
1210 Возвращает 0
```

<a id="sym-1068879"></a>

## FAnimationEditorPreviewScene::SetGravityScale

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1213 · function

```
void FAnimationEditorPreviewScene::SetGravityScale(float InGravityScale)
```

AST · строки 1213–1222

```
1215 Записывает в GravityScale значение InGravityScale
1216 Объявляет — float RealGravityScale = InGravityScale * 4.0f;
1218 Объявляет — UWorld* World = GetWorld();
1219 Объявляет — AWorldSettings* Setting = World->GetWorldSettings();
1220 Записывает в Setting->WorldGravityZ значение UPhysicsSettings::Get()->DefaultGravityZ*RealGravityScale
1221 Записывает в Setting->bWorldGravitySet значение true
```

<a id="sym-1068880"></a>

## FAnimationEditorPreviewScene::GetGravityScale

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1224 · function

```
float FAnimationEditorPreviewScene::GetGravityScale() const
```

AST · строки 1224–1227

```
1226 Возвращает GravityScale
```

<a id="sym-1068881"></a>

## FAnimationEditorPreviewScene::GetSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1229 · function

```
AActor * FAnimationEditorPreviewScene::GetSelectedActor() const
```

Возвращает результат SelectedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1232

```
1231 Возвращает SelectedActor.Get()
```

<a id="sym-1068882"></a>

## FAnimationEditorPreviewScene::GetSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1234 · function

```
FSelectedSocketInfo FAnimationEditorPreviewScene::GetSelectedSocket() const
```

AST · строки 1234–1237

```
1236 Возвращает SelectedSocket
```

<a id="sym-1068883"></a>

## FAnimationEditorPreviewScene::GetSelectedBoneIndex

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1239 · function

```
int32 FAnimationEditorPreviewScene::GetSelectedBoneIndex() const
```

AST · строки 1239–1242

```
1241 Возвращает SelectedBoneIndex
```

<a id="sym-1068884"></a>

## FAnimationEditorPreviewScene::TogglePlayback

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1244 · function

```
void FAnimationEditorPreviewScene::TogglePlayback()
```

AST · строки 1244–1257

```
1246 Если (SkeletalMeshComponent)
1248   Если (SkeletalMeshComponent->IsPreviewOn() && SkeletalMeshComponent->PreviewInstance)
1250     Вызывает SkeletalMeshComponent->PreviewInstance->SetPlaying(!SkeletalMeshComponent->PreviewInstance->IsPlaying())
1252   Иначе
1254     Записывает в SkeletalMeshComponent->GlobalAnimRateScale значение (SkeletalMeshComponent->GlobalAnimRateScale > 0.0f) ? 0.0f : 1.0f
```

<a id="sym-1068885"></a>

## FAnimationEditorPreviewScene::SetActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1259 · function

```
void FAnimationEditorPreviewScene::SetActor(AActor * InActor)
```

AST · строки 1259–1263

```
1261 Вызывает check(Actor == nullptr || !Actor->IsRooted())
1262 Записывает в Actor значение InActor
```

<a id="sym-1068886"></a>

## FAnimationEditorPreviewScene::GetActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1265 · function

```
AActor * FAnimationEditorPreviewScene::GetActor() const
```

AST · строки 1265–1268

```
1267 Возвращает Actor
```

<a id="sym-1068887"></a>

## FAnimationEditorPreviewScene::AllowMeshHitProxies

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1270 · function

```
bool FAnimationEditorPreviewScene::AllowMeshHitProxies() const
```

AST · строки 1270–1273

```
1272 Возвращает bEnableMeshHitProxies
```

<a id="sym-1068888"></a>

## FAnimationEditorPreviewScene::SetAllowMeshHitProxies

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1275 · function

```
void FAnimationEditorPreviewScene::SetAllowMeshHitProxies(bool bState)
```

AST · строки 1275–1284

```
1277 Записывает в bEnableMeshHitProxies значение bState
1279 Если (GetPreviewMeshComponent())
1281   Записывает в GetPreviewMeshComponent()->bSelectable значение bEnableMeshHitProxies
1282   Вызывает GetPreviewMeshComponent()->MarkRenderStateDirty()
```

<a id="sym-1068889"></a>

## FAnimationEditorPreviewScene::FlagTickable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1286 · function

```
void FAnimationEditorPreviewScene::FlagTickable()
```

AST · строки 1286–1290

```
1289 Записывает в LastTickTime значение FPlatformTime::Seconds()
```

<a id="sym-1068890"></a>

## FAnimationEditorPreviewScene::HandleSkeletonTreeSelectionChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1292 · function

```
void FAnimationEditorPreviewScene::HandleSkeletonTreeSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 1292–1318

```
1294 Если (!bSelecting)
1296   Если (InSelectedItems.Num() == 0)
1298     Вызывает DeselectAll()
1300   Иначе
1302     Перебор — for(const TSharedPtr<ISkeletonTreeItem>& Item : InSelectedItems)
1304       Если (Item->IsOfTypeByName("FSkeletonTreeBoneItem"))
1306         Вызывает SetSelectedBone(Item->GetRowItemName(), InSelectInfo)
1308       Иначе
1308         Если (Item->IsOfTypeByName("FSkeletonTreeSocketItem"))
1310           Объявляет — FSelectedSocketInfo SocketInfo;
1311           Записывает в SocketInfo.Socket значение CastChecked<USkeletalMeshSocket>(Item->GetObject())
1312           Записывает в SocketInfo.bSocketIsOnSkeleton значение !SocketInfo.Socket->GetOuter()->IsA<USkeletalMesh>()
1313           Вызывает SetSelectedSocket(SocketInfo)
```

<a id="sym-1068891"></a>

## FAnimationEditorPreviewScene::Tick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1320 · function

```
void FAnimationEditorPreviewScene::Tick(float InDeltaTime)
```

AST · строки 1320–1342

```
1322 Вызывает OnPreTickDelegate.Broadcast()
1324 Вызывает IPersonaPreviewScene::Tick(InDeltaTime)
1326 Вызывает GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
1328 Если (SkeletalMeshComponent)
1331   Объявляет — const FBoxSphereBounds& Bounds = GetFloorBounds();
1332   Вызывает SkeletalMeshComponent->ConsumeRootMotion(Bounds.GetBox().Min, Bounds.GetBox().Max)
1334   Если (LastCachedLODForPreviewComponent != SkeletalMeshComponent->GetPredictedLODLevel())
1336     Вызывает OnLODChanged.Broadcast()
1337     Записывает в LastCachedLODForPreviewComponent значение SkeletalMeshComponent->GetPredictedLODLevel()
1341 Вызывает OnPostTickDelegate.Broadcast()
```

<a id="sym-1068892"></a>

## FAnimationEditorPreviewScene::IsTickable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1344 · function

```
bool FAnimationEditorPreviewScene::IsTickable() const
```

AST · строки 1344–1351

```
1346 Объявляет — const float VisibilityTimeThreshold = 0.25f;
1349 Возвращает LastTickTime == 0.0 || // Never been ticked FPlatformTime::Seconds() - LastTickTime <= VisibilityTimeThreshold
```

<a id="sym-1068893"></a>

## FAnimationEditorPreviewScene::AddComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1353 · function

```
void FAnimationEditorPreviewScene::AddComponent(class UActorComponent * Component,const FTransform & LocalToWorld,bool bAttachToRoot)
```

AST · строки 1353–1366

```
1355 Если (bAttachToRoot)
1357   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
1359     Вызывает SceneComponent->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform)
1363 Вызывает Actor->AddOwnedComponent(Component)
1365 Вызывает IPersonaPreviewScene::AddComponent(Component, LocalToWorld)
```

<a id="sym-1068894"></a>

## FAnimationEditorPreviewScene::RemoveComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1368 · function

```
void FAnimationEditorPreviewScene::RemoveComponent(class UActorComponent * Component)
```

AST · строки 1368–1378

```
1370 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
1372   Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1375 Вызывает Actor->RemoveOwnedComponent(Component)
1377 Вызывает IPersonaPreviewScene::RemoveComponent(Component)
```

<a id="sym-1068895"></a>

## FAnimationEditorPreviewScene::PostUndo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1380 · function

```
void FAnimationEditorPreviewScene::PostUndo(bool bSuccess)
```

AST · строки 1380–1388

```
1383 Если (PreviewSceneDescription)
1385   Вызывает SetPreviewMesh(PreviewSceneDescription->PreviewMesh.Get())
1386   Вызывает PreviewSceneDescription->PreviewControllerInstance->InitializeView(PreviewSceneDescription, this)
```

<a id="sym-1068896"></a>

## FAnimationEditorPreviewScene::PostRedo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1390 · function

```
void FAnimationEditorPreviewScene::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1390–1393

```
1392 Вызывает PostUndo(bSuccess)
```

<a id="sym-1068897"></a>

## FAnimationEditorPreviewScene::AddReferencedObjects

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1395 · function

```
void FAnimationEditorPreviewScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1395–1403

```
1397 Вызывает IPersonaPreviewScene::AddReferencedObjects(Collector)
1399 Вызывает Collector.AddReferencedObject(PreviewSceneDescription)
1400 Вызывает Collector.AddReferencedObject(Actor)
1401 Вызывает Collector.AddReferencedObject(SkeletalMeshComponent)
1402 Вызывает Collector.AddReferencedObjects(AdditionalMeshes)
```

<a id="sym-1068898"></a>

## FAnimationEditorPreviewScene::GetCurrentTime

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1405 · function

```
TOptional<float> FAnimationEditorPreviewScene::GetCurrentTime() const
```

AST · строки 1405–1412

```
1407 Если (SkeletalMeshComponent && SkeletalMeshComponent->PreviewInstance)
1409   Возвращает SkeletalMeshComponent->PreviewInstance->GetCurrentTime()
1411 Возвращает {}
```

<a id="sym-1068899"></a>

## FAnimationEditorPreviewScene::SetCustomAnimationSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1414 · function

```
void FAnimationEditorPreviewScene::SetCustomAnimationSpeed(float InAnimationSpeed)
```

AST · строки 1414–1418

```
1416 Записывает в CustomAnimationSpeed значение InAnimationSpeed
1417 Вызывает SetAnimationPlaybackSpeedMode(EAnimationPlaybackSpeeds::Custom)
```

<a id="sym-1068900"></a>

## FAnimationEditorPreviewScene::GetCustomAnimationSpeed

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1420 · function

```
float FAnimationEditorPreviewScene::GetCustomAnimationSpeed() const
```

AST · строки 1420–1423

```
1422 Возвращает CustomAnimationSpeed
```

<a id="sym-1068901"></a>

## FAnimationEditorPreviewScene::GetAnimationPlaybackSpeedMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1425 · function

```
EAnimationPlaybackSpeeds::Type FAnimationEditorPreviewScene::GetAnimationPlaybackSpeedMode() const
```

AST · строки 1425–1428

```
1427 Возвращает AnimationPlaybackSpeedMode
```

<a id="sym-1068902"></a>

## FAnimationEditorPreviewScene::SetAnimationPlaybackSpeedMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1430 · function

```
void FAnimationEditorPreviewScene::SetAnimationPlaybackSpeedMode(EAnimationPlaybackSpeeds::Type InMode)
```

AST · строки 1430–1441

```
1432 Записывает в AnimationPlaybackSpeedMode значение InMode
1434 Если (GetWorld())
1436   Объявляет — const float AnimationSpeed = (InMode == EAnimationPlaybackSpeeds::Custom) ? GetCustomAnimationSpeed() : EAnimationPlaybackSpeeds::Values[AnimationPlaybackSpeedMode];
1439   Записывает в GetWorld()->GetWorldSettings()->TimeDilation значение AnimationSpeed
```

<a id="sym-1068903"></a>

## FAnimationEditorPreviewScene::IsPlaybackSpeedSelected

Source/Editor/Persona/Private/AnimationEditorPreviewScene.cpp, строка 1443 · function

```
bool FAnimationEditorPreviewScene::IsPlaybackSpeedSelected(int32 InPlaybackSpeedMode) const
```

Результат определяет оператор == для левого операнда InPlaybackSpeedMode и правого операнда AnimationPlaybackSpeedMode.

AST · строки 1443–1446

```
1445 Возвращает InPlaybackSpeedMode == AnimationPlaybackSpeedMode
```

<a id="sym-1068904"></a>

## FAnimationEditorPreviewScene::FAnimationEditorPreviewScene

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 23 · prototype

```
FAnimationEditorPreviewScene::FAnimationEditorPreviewScene(const ConstructionValues & CVS,const TSharedPtr<class IEditableSkeleton> & InEditableSkeleton,const TSharedRef<class IPersonaToolkit> & InPersonaToolkit)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068820)

<a id="sym-1068905"></a>

## FAnimationEditorPreviewScene::~FAnimationEditorPreviewScene

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 25 · prototype

```
FAnimationEditorPreviewScene::~FAnimationEditorPreviewScene()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068821)

<a id="sym-1068906"></a>

## FAnimationEditorPreviewScene::UnregisterForUndo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 28 · prototype

```
void FAnimationEditorPreviewScene::UnregisterForUndo()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068822)

Комментарий исходника

```
IPersonaPreviewScene interface
```

<a id="sym-1068907"></a>

## FAnimationEditorPreviewScene::GetPersonaToolkit

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 29 · function

```
TSharedRef<class IPersonaToolkit> FAnimationEditorPreviewScene::GetPersonaToolkit() const
```

AST · строки 29–29

```
29 Возвращает PersonaToolkit.Pin().ToSharedRef()
```

<a id="sym-1068908"></a>

## FAnimationEditorPreviewScene::SetPreviewAnimationAsset

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 30 · prototype

```
void FAnimationEditorPreviewScene::SetPreviewAnimationAsset(UAnimationAsset * AnimAsset,bool bEnablePreview=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068842)

<a id="sym-1068909"></a>

## FAnimationEditorPreviewScene::GetPreviewAnimationAsset

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 31 · prototype

```
UAnimationAsset * FAnimationEditorPreviewScene::GetPreviewAnimationAsset() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068843)

<a id="sym-1068910"></a>

## FAnimationEditorPreviewScene::SetPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 32 · prototype

```
void FAnimationEditorPreviewScene::SetPreviewMesh(USkeletalMesh * NewPreviewMesh,bool bAllowOverrideBaseMesh=true)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068826)

<a id="sym-1068911"></a>

## FAnimationEditorPreviewScene::GetPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 33 · prototype

```
USkeletalMesh * FAnimationEditorPreviewScene::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068829)

<a id="sym-1068912"></a>

## FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 34 · prototype

```
void FAnimationEditorPreviewScene::SetPreviewAnimationBlueprint(UAnimBlueprint * InAnimBlueprint,UAnimBlueprint * InOverlayOrSubAnimBlueprint)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068827)

<a id="sym-1068913"></a>

## FAnimationEditorPreviewScene::AttachObjectToPreviewComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 35 · prototype

```
bool FAnimationEditorPreviewScene::AttachObjectToPreviewComponent(UObject * Object,FName AttachTo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068836)

<a id="sym-1068914"></a>

## FAnimationEditorPreviewScene::RemoveAttachedObjectFromPreviewComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 36 · prototype

```
void FAnimationEditorPreviewScene::RemoveAttachedObjectFromPreviewComponent(UObject * Object,FName AttachedTo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068837)

<a id="sym-1068915"></a>

## FAnimationEditorPreviewScene::InvalidateViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 37 · prototype

```
void FAnimationEditorPreviewScene::InvalidateViews()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068838)

<a id="sym-1068916"></a>

## FAnimationEditorPreviewScene::FocusViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 38 · prototype

```
void FAnimationEditorPreviewScene::FocusViews()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068839)

<a id="sym-1068917"></a>

## FAnimationEditorPreviewScene::GetPreviewMeshComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 39 · function

```
UDebugSkelMeshComponent * FAnimationEditorPreviewScene::GetPreviewMeshComponent() const
```

AST · строки 39–39

```
39 Возвращает SkeletalMeshComponent
```

<a id="sym-1068918"></a>

## FAnimationEditorPreviewScene::GetAllPreviewMeshComponents

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 40 · prototype

```
TArray<UDebugSkelMeshComponent * > FAnimationEditorPreviewScene::GetAllPreviewMeshComponents() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068823)

<a id="sym-1068919"></a>

## FAnimationEditorPreviewScene::ForEachPreviewMesh

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 41 · prototype

```
void FAnimationEditorPreviewScene::ForEachPreviewMesh(TFunction<void (UDebugSkelMeshComponent *)> PerMeshFunction)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068824)

<a id="sym-1068920"></a>

## FAnimationEditorPreviewScene::SetPreviewMeshComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 42 · prototype

```
void FAnimationEditorPreviewScene::SetPreviewMeshComponent(UDebugSkelMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068825)

<a id="sym-1068921"></a>

## FAnimationEditorPreviewScene::SetAdditionalMeshes

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 43 · prototype

```
void FAnimationEditorPreviewScene::SetAdditionalMeshes(class UDataAsset * InAdditionalMeshes)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068832)

<a id="sym-1068922"></a>

## FAnimationEditorPreviewScene::SetAdditionalMeshesSelectable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 44 · prototype

```
void FAnimationEditorPreviewScene::SetAdditionalMeshesSelectable(bool bSelectable)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068833)

<a id="sym-1068923"></a>

## FAnimationEditorPreviewScene::RefreshAdditionalMeshes

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 45 · prototype

```
void FAnimationEditorPreviewScene::RefreshAdditionalMeshes(bool bAllowOverrideBaseMesh)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068834)

<a id="sym-1068924"></a>

## FAnimationEditorPreviewScene::ShowReferencePose

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 46 · prototype

```
void FAnimationEditorPreviewScene::ShowReferencePose(bool bShowRefPose,bool bResetBoneTransforms=false)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068845)

<a id="sym-1068925"></a>

## FAnimationEditorPreviewScene::IsShowReferencePoseEnabled

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 47 · prototype

```
bool FAnimationEditorPreviewScene::IsShowReferencePoseEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068846)

<a id="sym-1068926"></a>

## FAnimationEditorPreviewScene::SetSelectedBone

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 48 · prototype

```
void FAnimationEditorPreviewScene::SetSelectedBone(const FName & BoneName,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068851)

<a id="sym-1068927"></a>

## FAnimationEditorPreviewScene::SetSelectedBones

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 49 · prototype

```
void FAnimationEditorPreviewScene::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068852)

<a id="sym-1068928"></a>

## FAnimationEditorPreviewScene::ClearSelectedBone

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 50 · prototype

```
void FAnimationEditorPreviewScene::ClearSelectedBone()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068850)

<a id="sym-1068929"></a>

## FAnimationEditorPreviewScene::SetSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 51 · prototype

```
void FAnimationEditorPreviewScene::SetSelectedSocket(const FSelectedSocketInfo & SocketInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068854)

<a id="sym-1068930"></a>

## FAnimationEditorPreviewScene::ClearSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 52 · prototype

```
void FAnimationEditorPreviewScene::ClearSelectedSocket()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068855)

<a id="sym-1068931"></a>

## FAnimationEditorPreviewScene::SetSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 53 · prototype

```
void FAnimationEditorPreviewScene::SetSelectedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068856)

<a id="sym-1068932"></a>

## FAnimationEditorPreviewScene::ClearSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 54 · prototype

```
void FAnimationEditorPreviewScene::ClearSelectedActor()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068857)

<a id="sym-1068933"></a>

## FAnimationEditorPreviewScene::DeselectAll

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 55 · prototype

```
void FAnimationEditorPreviewScene::DeselectAll()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068858)

<a id="sym-1068934"></a>

## FAnimationEditorPreviewScene::RegisterOnAnimChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 57 · function

```
void FAnimationEditorPreviewScene::RegisterOnAnimChanged(const FOnAnimChanged & Delegate)
```

Передаёт управление OnAnimChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OnAnimChanged.Add(Delegate)
```

<a id="sym-1068935"></a>

## FAnimationEditorPreviewScene::UnregisterOnAnimChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 62 · function

```
void FAnimationEditorPreviewScene::UnregisterOnAnimChanged(FDelegateUserObject Thing)
```

Передаёт управление OnAnimChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OnAnimChanged.RemoveAll(Thing)
```

<a id="sym-1068936"></a>

## FAnimationEditorPreviewScene::RegisterOnPreviewMeshChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 67 · function

```
void FAnimationEditorPreviewScene::RegisterOnPreviewMeshChanged(const FOnPreviewMeshChanged & Delegate)
```

Передаёт управление OnPreviewMeshChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает OnPreviewMeshChanged.Add(Delegate)
```

<a id="sym-1068937"></a>

## FAnimationEditorPreviewScene::UnregisterOnPreviewMeshChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 72 · function

```
void FAnimationEditorPreviewScene::UnregisterOnPreviewMeshChanged(FDelegateUserObject Thing)
```

Передаёт управление OnPreviewMeshChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает OnPreviewMeshChanged.RemoveAll(Thing)
```

<a id="sym-1068938"></a>

## FAnimationEditorPreviewScene::RegisterOnLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 77 · function

```
void FAnimationEditorPreviewScene::RegisterOnLODChanged(const FSimpleDelegate & Delegate)
```

Передаёт управление OnLODChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает OnLODChanged.Add(Delegate)
```

<a id="sym-1068939"></a>

## FAnimationEditorPreviewScene::UnregisterOnLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 82 · function

```
void FAnimationEditorPreviewScene::UnregisterOnLODChanged(FDelegateUserObject Thing)
```

Передаёт управление OnLODChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает OnLODChanged.RemoveAll(Thing)
```

<a id="sym-1068940"></a>

## FAnimationEditorPreviewScene::BroadcastOnLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 87 · function

```
void FAnimationEditorPreviewScene::BroadcastOnLODChanged()
```

AST · строки 87–93

```
89 Если (OnLODChanged.IsBound())
91   Вызывает OnLODChanged.Broadcast()
```

<a id="sym-1068941"></a>

## FAnimationEditorPreviewScene::RegisterOnMorphTargetsChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 95 · function

```
void FAnimationEditorPreviewScene::RegisterOnMorphTargetsChanged(const FSimpleDelegate & Delegate)
```

Передаёт управление OnMorphTargetsChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает OnMorphTargetsChanged.Add(Delegate)
```

<a id="sym-1068942"></a>

## FAnimationEditorPreviewScene::UnregisterOnMorphTargetsChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 100 · function

```
void FAnimationEditorPreviewScene::UnregisterOnMorphTargetsChanged(FDelegateUserObject Thing)
```

Передаёт управление OnMorphTargetsChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает OnMorphTargetsChanged.RemoveAll(Thing)
```

<a id="sym-1068943"></a>

## FAnimationEditorPreviewScene::BroadcastOnMorphTargetsChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 105 · function

```
void FAnimationEditorPreviewScene::BroadcastOnMorphTargetsChanged()
```

AST · строки 105–111

```
107 Если (OnMorphTargetsChanged.IsBound())
109   Вызывает OnMorphTargetsChanged.Broadcast()
```

<a id="sym-1068944"></a>

## FAnimationEditorPreviewScene::RegisterOnInvalidateViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 113 · function

```
void FAnimationEditorPreviewScene::RegisterOnInvalidateViews(const FSimpleDelegate & Delegate)
```

Передаёт управление OnInvalidateViews.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OnInvalidateViews.Add(Delegate)
```

<a id="sym-1068945"></a>

## FAnimationEditorPreviewScene::UnregisterOnInvalidateViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 118 · function

```
void FAnimationEditorPreviewScene::UnregisterOnInvalidateViews(FDelegateUserObject Thing)
```

Передаёт управление OnInvalidateViews.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает OnInvalidateViews.RemoveAll(Thing)
```

<a id="sym-1068946"></a>

## FAnimationEditorPreviewScene::RegisterOnFocusViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 123 · function

```
void FAnimationEditorPreviewScene::RegisterOnFocusViews(const FSimpleDelegate & Delegate)
```

Передаёт управление OnFocusViews.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает OnFocusViews.Add(Delegate)
```

<a id="sym-1068947"></a>

## FAnimationEditorPreviewScene::UnregisterOnFocusViews

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 128 · function

```
void FAnimationEditorPreviewScene::UnregisterOnFocusViews(FDelegateUserObject Thing)
```

Передаёт управление OnFocusViews.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает OnFocusViews.RemoveAll(Thing)
```

<a id="sym-1068948"></a>

## FAnimationEditorPreviewScene::RegisterOnMeshClick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 133 · function

```
void FAnimationEditorPreviewScene::RegisterOnMeshClick(const FOnMeshClick & Delegate)
```

Передаёт управление OnMeshClick.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает OnMeshClick.Add(Delegate)
```

<a id="sym-1068949"></a>

## FAnimationEditorPreviewScene::UnregisterOnMeshClick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 138 · function

```
void FAnimationEditorPreviewScene::UnregisterOnMeshClick(FDelegateUserObject Thing)
```

Передаёт управление OnMeshClick.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает OnMeshClick.RemoveAll(Thing)
```

<a id="sym-1068950"></a>

## FAnimationEditorPreviewScene::RegisterOnSelectedBonesChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 143 · function

```
FDelegateHandle FAnimationEditorPreviewScene::RegisterOnSelectedBonesChanged(const FOnSelectedBonesChanged & InDelegate)
```

Возвращает результат OnSelectedBonesChanged.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает OnSelectedBonesChanged.Add(InDelegate)
```

<a id="sym-1068951"></a>

## FAnimationEditorPreviewScene::UnregisterOnSelectedBonesChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 148 · function

```
void FAnimationEditorPreviewScene::UnregisterOnSelectedBonesChanged(FDelegateHandle InHandle)
```

Передаёт управление OnSelectedBonesChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnSelectedBonesChanged.Remove(InHandle)
```

<a id="sym-1068952"></a>

## FAnimationEditorPreviewScene::RegisterOnSelectedSocketChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 153 · function

```
FDelegateHandle FAnimationEditorPreviewScene::RegisterOnSelectedSocketChanged(const FOnSelectedSocketChanged & Delegate)
```

Возвращает результат OnSelectedSocketChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает OnSelectedSocketChanged.Add(Delegate)
```

<a id="sym-1068953"></a>

## FAnimationEditorPreviewScene::UnregisterOnSelectedSocketChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 158 · function

```
void FAnimationEditorPreviewScene::UnregisterOnSelectedSocketChanged(FDelegateHandle InHandle)
```

Передаёт управление OnSelectedSocketChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает OnSelectedSocketChanged.Remove(InHandle)
```

<a id="sym-1068954"></a>

## FAnimationEditorPreviewScene::RegisterOnDeselectAll

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 163 · function

```
FDelegateHandle FAnimationEditorPreviewScene::RegisterOnDeselectAll(const FSimpleDelegate & Delegate)
```

Возвращает результат OnDeselectAll.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает OnDeselectAll.Add(Delegate)
```

<a id="sym-1068955"></a>

## FAnimationEditorPreviewScene::UnregisterOnDeselectAll

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 168 · function

```
void FAnimationEditorPreviewScene::UnregisterOnDeselectAll(FDelegateHandle InHandle)
```

Передаёт управление OnDeselectAll.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает OnDeselectAll.Remove(InHandle)
```

<a id="sym-1068956"></a>

## FAnimationEditorPreviewScene::SetDefaultAnimationMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 173 · prototype

```
void FAnimationEditorPreviewScene::SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode Mode,bool bShowNow)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068847)

<a id="sym-1068957"></a>

## FAnimationEditorPreviewScene::ShowDefaultMode

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 174 · prototype

```
void FAnimationEditorPreviewScene::ShowDefaultMode()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068848)

<a id="sym-1068958"></a>

## FAnimationEditorPreviewScene::EnableWind

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 175 · prototype

```
void FAnimationEditorPreviewScene::EnableWind(bool bEnableWind)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068875)

<a id="sym-1068959"></a>

## FAnimationEditorPreviewScene::IsWindEnabled

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 176 · prototype

```
bool FAnimationEditorPreviewScene::IsWindEnabled() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068876)

<a id="sym-1068960"></a>

## FAnimationEditorPreviewScene::SetWindStrength

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 177 · prototype

```
void FAnimationEditorPreviewScene::SetWindStrength(float InWindStrength)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068877)

<a id="sym-1068961"></a>

## FAnimationEditorPreviewScene::GetWindStrength

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 178 · prototype

```
float FAnimationEditorPreviewScene::GetWindStrength() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068878)

<a id="sym-1068962"></a>

## FAnimationEditorPreviewScene::SetGravityScale

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 179 · prototype

```
void FAnimationEditorPreviewScene::SetGravityScale(float InGravityScale)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068879)

<a id="sym-1068963"></a>

## FAnimationEditorPreviewScene::GetGravityScale

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 180 · prototype

```
float FAnimationEditorPreviewScene::GetGravityScale() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068880)

<a id="sym-1068964"></a>

## FAnimationEditorPreviewScene::GetSelectedActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 181 · prototype

```
AActor * FAnimationEditorPreviewScene::GetSelectedActor() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068881)

<a id="sym-1068965"></a>

## FAnimationEditorPreviewScene::GetSelectedSocket

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 182 · prototype

```
FSelectedSocketInfo FAnimationEditorPreviewScene::GetSelectedSocket() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068882)

<a id="sym-1068966"></a>

## FAnimationEditorPreviewScene::GetSelectedBoneIndex

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 183 · prototype

```
int32 FAnimationEditorPreviewScene::GetSelectedBoneIndex() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068883)

<a id="sym-1068967"></a>

## FAnimationEditorPreviewScene::TogglePlayback

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 184 · prototype

```
void FAnimationEditorPreviewScene::TogglePlayback()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068884)

<a id="sym-1068968"></a>

## FAnimationEditorPreviewScene::GetActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 185 · prototype

```
AActor * FAnimationEditorPreviewScene::GetActor() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068886)

<a id="sym-1068969"></a>

## FAnimationEditorPreviewScene::SetActor

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 186 · prototype

```
void FAnimationEditorPreviewScene::SetActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068885)

<a id="sym-1068970"></a>

## FAnimationEditorPreviewScene::AllowMeshHitProxies

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 187 · prototype

```
bool FAnimationEditorPreviewScene::AllowMeshHitProxies() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068887)

<a id="sym-1068971"></a>

## FAnimationEditorPreviewScene::SetAllowMeshHitProxies

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 188 · prototype

```
void FAnimationEditorPreviewScene::SetAllowMeshHitProxies(bool bState)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068888)

<a id="sym-1068972"></a>

## FAnimationEditorPreviewScene::RegisterOnSelectedLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 190 · function

```
void FAnimationEditorPreviewScene::RegisterOnSelectedLODChanged(const FOnSelectedLODChanged & Delegate)
```

Передаёт управление OnSelectedLODChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает OnSelectedLODChanged.Add(Delegate)
```

<a id="sym-1068973"></a>

## FAnimationEditorPreviewScene::UnRegisterOnSelectedLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 195 · function

```
void FAnimationEditorPreviewScene::UnRegisterOnSelectedLODChanged(FDelegateUserObject Thing)
```

Передаёт управление OnSelectedLODChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает OnSelectedLODChanged.RemoveAll(Thing)
```

<a id="sym-1068974"></a>

## FAnimationEditorPreviewScene::BroadcastOnSelectedLODChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 200 · function

```
void FAnimationEditorPreviewScene::BroadcastOnSelectedLODChanged()
```

AST · строки 200–206

```
202 Если (OnSelectedLODChanged.IsBound())
204   Вызывает OnSelectedLODChanged.Broadcast()
```

<a id="sym-1068975"></a>

## FAnimationEditorPreviewScene::RegisterOnCameraOverrideChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 208 · function

```
void FAnimationEditorPreviewScene::RegisterOnCameraOverrideChanged(const FSimpleDelegate & Delegate)
```

Передаёт управление OnCameraOverrideChanged.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает OnCameraOverrideChanged.Add(Delegate)
```

<a id="sym-1068976"></a>

## FAnimationEditorPreviewScene::UnregisterOnCameraOverrideChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 213 · function

```
void FAnimationEditorPreviewScene::UnregisterOnCameraOverrideChanged(FDelegateUserObject Thing)
```

Передаёт управление OnCameraOverrideChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает OnCameraOverrideChanged.RemoveAll(Thing)
```

<a id="sym-1068977"></a>

## FAnimationEditorPreviewScene::RegisterOnPreTick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 218 · function

```
void FAnimationEditorPreviewScene::RegisterOnPreTick(const FSimpleDelegate & Delegate)
```

Передаёт управление OnPreTickDelegate.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает OnPreTickDelegate.Add(Delegate)
```

<a id="sym-1068978"></a>

## FAnimationEditorPreviewScene::UnregisterOnPreTick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 223 · function

```
void FAnimationEditorPreviewScene::UnregisterOnPreTick(FDelegateUserObject Thing)
```

Передаёт управление OnPreTickDelegate.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает OnPreTickDelegate.RemoveAll(Thing)
```

<a id="sym-1068979"></a>

## FAnimationEditorPreviewScene::RegisterOnPostTick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 228 · function

```
void FAnimationEditorPreviewScene::RegisterOnPostTick(const FSimpleDelegate & Delegate)
```

Передаёт управление OnPostTickDelegate.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает OnPostTickDelegate.Add(Delegate)
```

<a id="sym-1068980"></a>

## FAnimationEditorPreviewScene::UnregisterOnPostTick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 233 · function

```
void FAnimationEditorPreviewScene::UnregisterOnPostTick(FDelegateUserObject Thing)
```

Передаёт управление OnPostTickDelegate.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает OnPostTickDelegate.RemoveAll(Thing)
```

<a id="sym-1068981"></a>

## FAnimationEditorPreviewScene::FlagTickable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 238 · prototype

```
void FAnimationEditorPreviewScene::FlagTickable()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068889)

<a id="sym-1068982"></a>

## FAnimationEditorPreviewScene::SetCameraOverride

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 240 · function

```
void FAnimationEditorPreviewScene::SetCameraOverride(TSharedPtr<class FEditorCameraController> NewCamera)
```

AST · строки 240–244

```
242 Записывает в CameraOverride значение NewCamera
243 Вызывает OnCameraOverrideChanged.Broadcast()
```

<a id="sym-1068983"></a>

## FAnimationEditorPreviewScene::GetCurrentCameraOverride

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 246 · function

```
TSharedPtr<FEditorCameraController> FAnimationEditorPreviewScene::GetCurrentCameraOverride() const
```

AST · строки 246–249

```
248 Возвращает CameraOverride
```

<a id="sym-1068984"></a>

## FAnimationEditorPreviewScene::HandleSkeletonTreeSelectionChanged

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 251 · prototype

```
void FAnimationEditorPreviewScene::HandleSkeletonTreeSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068890)

<a id="sym-1068985"></a>

## FAnimationEditorPreviewScene::Tick

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 253 · prototype

```
void FAnimationEditorPreviewScene::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068891)

Комментарий исходника

```
FPreviewScene interface
```

<a id="sym-1068986"></a>

## FAnimationEditorPreviewScene::IsTickable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 254 · prototype

```
bool FAnimationEditorPreviewScene::IsTickable() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068892)

<a id="sym-1068987"></a>

## FAnimationEditorPreviewScene::GetTickableTickType

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 255 · function

```
ETickableTickType FAnimationEditorPreviewScene::GetTickableTickType() const
```

AST · строки 255–255

```
255 Возвращает ETickableTickType::Conditional
```

<a id="sym-1068988"></a>

## FAnimationEditorPreviewScene::AddComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 256 · prototype

```
void FAnimationEditorPreviewScene::AddComponent(class UActorComponent * Component,const FTransform & LocalToWorld,bool bAttachToRoot=false)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068893)

<a id="sym-1068989"></a>

## FAnimationEditorPreviewScene::RemoveComponent

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 257 · prototype

```
void FAnimationEditorPreviewScene::RemoveComponent(class UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068894)

<a id="sym-1068990"></a>

## FAnimationEditorPreviewScene::PostUndo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 260 · prototype

```
void FAnimationEditorPreviewScene::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068895)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1068991"></a>

## FAnimationEditorPreviewScene::PostRedo

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 261 · prototype

```
void FAnimationEditorPreviewScene::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068896)

<a id="sym-1068992"></a>

## FAnimationEditorPreviewScene::AddReferencedObjects

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 264 · prototype

```
void FAnimationEditorPreviewScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068897)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1068993"></a>

## FAnimationEditorPreviewScene::ValidatePreviewAttachedAssets

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 267 · prototype

```
void FAnimationEditorPreviewScene::ValidatePreviewAttachedAssets(USkeletalMesh * PreviewSkeletalMesh)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068831)

Комментарий исходника

```
Validate preview attached assets on skeleton and supplied skeletal mesh, notifying user if any are removed
```

<a id="sym-1068994"></a>

## FAnimationEditorPreviewScene::GetFloorBounds

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 270 · function

```
const FBoxSphereBounds & FAnimationEditorPreviewScene::GetFloorBounds() const
```

Границы Ctags · строки 270–270

```
270 Возвращает FloorBounds
```

<a id="sym-1068995"></a>

## FAnimationEditorPreviewScene::SetFloorLocation

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 273 · prototype

```
void FAnimationEditorPreviewScene::SetFloorLocation(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1069.md#sym-1068844)

Комментарий исходника

```
Set the floor location
```

<a id="sym-1068996"></a>

## FAnimationEditorPreviewScene::GetPreviewAssetTooltip

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 276 · prototype

```
FText FAnimationEditorPreviewScene::GetPreviewAssetTooltip(bool bEditingAnimBlueprint) const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068849)

Комментарий исходника

```
Get tooltip text for the preview asset button
```

<a id="sym-1068997"></a>

## FAnimationEditorPreviewScene::GetPreviewSceneDescription

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 279 · function

```
class:UPersonaPreviewSceneDescription * FAnimationEditorPreviewScene::GetPreviewSceneDescription() const
```

AST · строки 279–279

```
279 Возвращает PreviewSceneDescription
```

<a id="sym-1068998"></a>

## FAnimationEditorPreviewScene::RecordAnimation

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 282 · prototype

```
void FAnimationEditorPreviewScene::RecordAnimation()
```

[Разбор связанной реализации](symbols-1069.md#sym-1068864)

Комментарий исходника

```
Begin recording animation form the preview component *
```

<a id="sym-1068999"></a>

## FAnimationEditorPreviewScene::IsRecordAvailable

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 285 · prototype

```
bool FAnimationEditorPreviewScene::IsRecordAvailable() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068859)

Комментарий исходника

```
Check whether recording of the preview component is available
```

<a id="sym-1069000"></a>

## FAnimationEditorPreviewScene::GetRecordStatusImage

Source/Editor/Persona/Private/AnimationEditorPreviewScene.h, строка 288 · prototype

```
FSlateIcon FAnimationEditorPreviewScene::GetRecordStatusImage() const
```

[Разбор связанной реализации](symbols-1069.md#sym-1068860)

Комментарий исходника

```
Get a status image to display for recording in progress
```

