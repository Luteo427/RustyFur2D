# Записи 981001–982000

[По модулям](README.md) · [Предыдущий том](symbols-0981.md) · [Следующий том](symbols-0983.md)

<a id="sym-981001"></a>

## FAxisViewportInt32::ZoomWithFixedOffset

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 36 · function

```
bool FAxisViewportInt32::ZoomWithFixedOffset(const float NewScale,const float Offset)
```

AST · строки 36–52

```
38 Объявляет — const float LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
39 Если (LocalNewScale != Scale)
44   Записывает в Position значение (Position + Offset) * (LocalNewScale / Scale) - Offset
45   Записывает в Scale значение LocalNewScale
47   Вызывает OnPositionChanged()
48   Вызывает OnScaleChanged()
49   Возвращает true
51 Возвращает false
```

<a id="sym-981002"></a>

## FAxisViewportInt32::RelativeZoomWithFixedOffset

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 56 · function

```
bool FAxisViewportInt32::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

AST · строки 56–98

```
58 Объявляет — constexpr float ZoomStep = 0.25f;
60 Объявляет — float NewScale;
62 Если (Delta > 0)
64   Записывает в NewScale значение Scale * FMath::Pow(1.0f + ZoomStep, Delta)
66 Иначе
68   Записывает в NewScale значение Scale * FMath::Pow(1.0f / (1.0f + ZoomStep), -Delta)
72 Если (NewScale < 1.0f)
75   Если (Delta > 0)
77     Записывает в NewScale значение 1.0f / FMath::FloorToFloat(1.0f / NewScale)
79   Иначе
81     Записывает в NewScale значение 1.0f / FMath::CeilToFloat(1.0f / NewScale)
84 Иначе
87   Если (Delta > 0)
89     Записывает в NewScale значение FMath::CeilToFloat(NewScale)
91   Иначе
93     Записывает в NewScale значение FMath::FloorToFloat(NewScale)
97 Возвращает ZoomWithFixedOffset(NewScale, Offset)
```

<a id="sym-981003"></a>

## FAxisViewportInt32::UpdatePosWithinLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 102 · function

```
bool FAxisViewportInt32::UpdatePosWithinLimits()
```

AST · строки 102–107

```
104 Объявляет — float MinPos, MaxPos;
105 Вызывает GetScrollLimits(MinPos, MaxPos)
106 Возвращает EnforceScrollLimits(MinPos, MaxPos, 0.5)
```

<a id="sym-981004"></a>

## FAxisViewportInt32::GetScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 111 · function

```
void FAxisViewportInt32::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

AST · строки 111–124

```
113 Если (MaxPosition - MinPosition < Size)
115   Записывает в OutMinPos значение MaxPosition - Size
116   Записывает в OutMaxPos значение MinPosition
118 Иначе
120   Объявляет — constexpr float ExtraSizeFactor = 0.15f;
121   Записывает в OutMinPos значение MinPosition - ExtraSizeFactor * Size
122   Записывает в OutMaxPos значение MaxPosition - (1.0f - ExtraSizeFactor) * Size
```

<a id="sym-981005"></a>

## FAxisViewportInt32::EnforceScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 128 · function

```
bool FAxisViewportInt32::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

AST · строки 128–162

```
130 Объявляет — float Pos = Position;
132 Если (Pos < InMinPos)
134   Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMinPos
136   Если (FMath::IsNearlyEqual(Pos, InMinPos, 0.5f))
138     Записывает в Pos значение InMinPos
141 Иначе
141   Если (Pos > InMaxPos)
143     Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMaxPos
145     Если (FMath::IsNearlyEqual(Pos, InMaxPos, 0.5f))
147       Записывает в Pos значение InMaxPos
150     Если (Pos < InMinPos)
152       Записывает в Pos значение InMinPos
156 Если (Position != Pos)
158   Возвращает ScrollAtValue(GetValueAtPos(Pos))
161 Возвращает false
```

<a id="sym-981006"></a>

## FAxisViewportInt32::OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 166 · function

```
void FAxisViewportInt32::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 166–176

```
168 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
169 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
170 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
172 Объявляет — const float Pos = MinPosition + OffsetFraction * (MaxPosition - MinPosition);
173 Вызывает ScrollAtPos(Pos)
175 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-981007"></a>

## FAxisViewportInt32::UpdateScrollBar

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 180 · function

```
void FAxisViewportInt32::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 180–188

```
182 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
183 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
184 Объявляет — const float ScrollOffset = (Position - MinPosition) * SX;
185 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
187 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-981008"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 10 · prototype

```
INSIGHTS_IMPLEMENT_RTTI(FBaseTimingTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-981009"></a>

## FBaseTimingTrack::~FBaseTimingTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 18 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBaseTimingTrack::~FBaseTimingTrack()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-981010"></a>

## FBaseTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 21 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FBaseTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-981011"></a>

## FBaseTimingTrack::AddChildTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 25 · function

```
void FBaseTimingTrack::AddChildTrack(TSharedRef<FBaseTimingTrack> Track)
```

Передаёт управление ChildTracks.AddUnique с аргументами Track. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ChildTracks.AddUnique(Track)
```

<a id="sym-981012"></a>

## FBaseTimingTrack::AddChildTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 30 · function

```
void FBaseTimingTrack::AddChildTrack(TSharedRef<FBaseTimingTrack> Track,int32 Index)
```

Передаёт управление ChildTracks.Insert с аргументами Track, Index. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ChildTracks.Insert(Track, Index)
```

<a id="sym-981013"></a>

## FBaseTimingTrack::RemoveChildTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 35 · function

```
void FBaseTimingTrack::RemoveChildTrack(TSharedRef<FBaseTimingTrack> Track)
```

Передаёт управление ChildTracks.Remove с аргументами Track. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ChildTracks.Remove(Track)
```

<a id="sym-981014"></a>

## FBaseTimingTrack::FindChildTrackOfType

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 40 · function

```
TSharedPtr<FBaseTimingTrack> FBaseTimingTrack::FindChildTrackOfType(FName TrackTypeName)
```

AST · строки 40–49

```
42 Объявляет — const TSharedRef<FBaseTimingTrack>* FoundTrack = ChildTracks.FindByPredicate( [&TrackTypeName](const TSharedRef<FBaseTimingTrack>& Track) { return Track->GetTypeName() == TrackTypeName; });
48 Возвращает FoundTrack ? *FoundTrack : TSharedPtr<FBaseTimingTrack>{}
```

<a id="sym-981015"></a>

## FBaseTimingTrack::FindChildTrackOfType::__anonf41c965a0102

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 44 · function

```
FBaseTimingTrack::FindChildTrackOfType::__anonf41c965a0102(const TSharedRef<FBaseTimingTrack>& Track)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&TrackTypeName]
45 Возвращает Track->GetTypeName() == TrackTypeName
```

<a id="sym-981016"></a>

## FBaseTimingTrack::GetChildTracksTopHeight

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 51 · function

```
float FBaseTimingTrack::GetChildTracksTopHeight(const FTimingViewLayout & Layout) const
```

AST · строки 51–64

```
53 Объявляет — float TotalHeight = 0.0f;
54 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
56   Объявляет — float TrackHeight = Track->GetHeight();
57   Обновляет TotalHeight операцией += с TrackHeight
58   Если (TrackHeight > 0.0f)
60     Обновляет TotalHeight операцией += с Layout.ChildTimelineDY
63 Возвращает TotalHeight
```

<a id="sym-981017"></a>

## FBaseTimingTrack::UpdateChildTracksPosY

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 66 · function

```
void FBaseTimingTrack::UpdateChildTracksPosY(const FTimingViewLayout & Layout)
```

AST · строки 66–75

```
68 Объявляет — float RelativeChildTrackY = 0.0f;
69 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
71   Вызывает Track->SetPosY(GetPosY() + RelativeChildTrackY)
72   Вызывает Track->UpdateChildTracksPosY(Layout)
73   Обновляет RelativeChildTrackY операцией += с Track->GetHeight() + Layout.ChildTimelineDY
```

<a id="sym-981018"></a>

## FBaseTimingTrack::SetLocation

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 77 · function

```
void FBaseTimingTrack::SetLocation(ETimingTrackLocation InLocation)
```

AST · строки 77–86

```
79 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
81   Вызывает Track->SetLocation(InLocation)
84 Записывает в Location значение InLocation
85 Вызывает OnLocationChanged()
```

<a id="sym-981019"></a>

## FBaseTimingTrack::GetChildTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 89 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FBaseTimingTrack> FBaseTimingTrack::GetChildTrack() const
```

AST · строки 89–92

```
91 Возвращает ChildTrack
```

<a id="sym-981020"></a>

## FBaseTimingTrack::SetChildTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/BaseTimingTrack.cpp, строка 94 · function

```
void FBaseTimingTrack::SetChildTrack(TSharedPtr<FBaseTimingTrack> InTrack)
```

AST · строки 94–105

```
96 Если (ChildTrack.IsValid())
98   Вызывает RemoveChildTrack(ChildTrack.ToSharedRef())
100 Записывает в ChildTrack значение InTrack
101 Если (InTrack.IsValid())
103   Вызывает AddChildTrack(InTrack.ToSharedRef())
```

<a id="sym-981021"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 17 · function

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & ValidAreaColor,const FLinearColor & InvalidAreaColor,const FLinearColor & EdgeColor,const float X0,const float X1,const float X2,const float X3,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

AST · строки 17–87

```
38 Если (X1 >= X3 || X2 <= X0)
40   Записывает в OutValidAreaX значение X0
41   Записывает в OutValidAreaW значение X3 - X0
44   Вызывает DrawContext.DrawBox(X0, Y, X3 - X0, H, BackgroundAreaBrush, InvalidAreaColor)
46 Иначе
48   Если (X1 > X0)
51     Вызывает DrawContext.DrawBox(X0, Y, X1 - X0, H, BackgroundAreaBrush, InvalidAreaColor)
54   Если (X2 < X3)
57     Вызывает DrawContext.DrawBox(X2 + 1.0f, Y, X3 - X2 - 1.0f, H, BackgroundAreaBrush, InvalidAreaColor)
60     Вызывает DrawContext.DrawBox(X2, Y, 1.0f, H, BackgroundAreaBrush, EdgeColor)
63   Объявляет — float ValidAreaX = FMath::Max(X1, X0);
64   Объявляет — float ValidAreaW = FMath::Min(X2, X3) - ValidAreaX;
66   Если (X1 >= X0)
69     Вызывает DrawContext.DrawBox(X1, Y, 1.0f, H, BackgroundAreaBrush, EdgeColor)
72     Обновляет ValidAreaX операцией += с 1.0f
73     Обновляет ValidAreaW операцией -= с 1.0f
76   Если (ValidAreaW > 0.0f)
79     Вызывает DrawContext.DrawBox(ValidAreaX, Y, ValidAreaW, H, BackgroundAreaBrush, ValidAreaColor)
82   Записывает в OutValidAreaX значение ValidAreaX
83   Записывает в OutValidAreaW значение ValidAreaW
86 Операция — DrawContext.LayerId++
```

<a id="sym-981022"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 91 · function

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const float X0,const float X1,const float X2,const float X3,const float Y,const float H)
```

AST · строки 91–106

```
100 Объявляет — const FLinearColor ValidAreaColor(0.07f, 0.07f, 0.07f, 1.0f);
101 Объявляет — const FLinearColor InvalidAreaColor(0.1f, 0.07f, 0.07f, 1.0f);
102 Объявляет — const FLinearColor EdgeColor(0.05f, 0.05f, 0.05f, 1.0f);
104 Объявляет — float ValidAreaX, ValidAreaW;
105 Вызывает FDrawHelpers::DrawBackground(DrawContext, BackgroundAreaBrush, ValidAreaColor, InvalidAreaColor, EdgeColor, X0, X1, X2, X3, Y, H, ValidAreaX, ValidAreaW)
```

<a id="sym-981023"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 110 · function

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FTimingTrackViewport & Viewport,const float Y,const float H)
```

AST · строки 110–127

```
116 Объявляет — const FLinearColor ValidAreaColor(0.07f, 0.07f, 0.07f, 1.0f);
117 Объявляет — const FLinearColor InvalidAreaColor(0.1f, 0.07f, 0.07f, 1.0f);
118 Объявляет — const FLinearColor EdgeColor(0.05f, 0.05f, 0.05f, 1.0f);
120 Объявляет — const float X0 = 0.0f;
121 Объявляет — const float X1 = Viewport.TimeToSlateUnitsRounded(Viewport.GetMinValidTime());
122 Объявляет — const float X2 = Viewport.TimeToSlateUnitsRounded(Viewport.GetMaxValidTime());
123 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
125 Объявляет — float ValidAreaX, ValidAreaW;
126 Вызывает FDrawHelpers::DrawBackground(DrawContext, BackgroundAreaBrush, ValidAreaColor, InvalidAreaColor, EdgeColor, X0, X1, X2, X3, Y, H, ValidAreaX, ValidAreaW)
```

<a id="sym-981024"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 131 · function

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FTimingTrackViewport & Viewport,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

AST · строки 131–149

```
139 Объявляет — const FLinearColor ValidAreaColor(0.07f, 0.07f, 0.07f, 1.0f);
140 Объявляет — const FLinearColor InvalidAreaColor(0.1f, 0.07f, 0.07f, 1.0f);
141 Объявляет — const FLinearColor EdgeColor(0.05f, 0.05f, 0.05f, 1.0f);
143 Объявляет — const float X0 = 0.0f;
144 Объявляет — const float X1 = Viewport.TimeToSlateUnitsRounded(Viewport.GetMinValidTime());
145 Объявляет — const float X2 = Viewport.TimeToSlateUnitsRounded(Viewport.GetMaxValidTime());
146 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
148 Вызывает FDrawHelpers::DrawBackground(DrawContext, BackgroundAreaBrush, ValidAreaColor, InvalidAreaColor, EdgeColor, X0, X1, X2, X3, Y, H, OutValidAreaX, OutValidAreaW)
```

<a id="sym-981025"></a>

## FDrawHelpers::DrawTimeRangeSelection

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 153 · function

```
void FDrawHelpers::DrawTimeRangeSelection(const UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const double StartTime,const double EndTime,const FSlateBrush * Brush,const FSlateFontInfo & Font)
```

AST · строки 153–180

```
161 Если (EndTime > StartTime)
163   Объявляет — const float MinX = 0.0f;
164   Объявляет — const float MaxX = Viewport.GetWidth();
166   Объявляет — float SelectionX1 = Viewport.TimeToSlateUnitsRounded(StartTime);
167   Объявляет — float SelectionX2 = Viewport.TimeToSlateUnitsRounded(EndTime);
169   Если (SelectionX1 <= MaxX && SelectionX2 >= MinX)
171     Объявляет — const float Y = Viewport.GetPosY();
172     Объявляет — const float H = Viewport.GetHeight();
174     Объявляет — const double Duration = EndTime - StartTime;
175     Объявляет — const FString Text = UE::Insights::FormatTimeAuto(Duration);
177     Вызывает DrawSelection(DrawContext, MinX, MaxX, SelectionX1, SelectionX2, Y, H, 6.0f, Text, Brush, Font)
```

<a id="sym-981026"></a>

## FDrawHelpers::DrawSelection

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.cpp, строка 184 · function

```
void FDrawHelpers::DrawSelection(const UE::Insights::FDrawContext & DrawContext,const float MinX,const float MaxX,float SelectionX1,float SelectionX2,const float Y,const float H,const float TextY,const FString Text,const FSlateBrush * Brush,const FSlateFontInfo & Font)
```

AST · строки 184–342

```
197 Объявляет — float ClipLeft = 0.0f;
198 Объявляет — float ClipRight = 0.0f;
199 Если (SelectionX1 < MinX)
201   Записывает в ClipLeft значение MinX - SelectionX1
202   Записывает в SelectionX1 значение MinX
204 Если (SelectionX2 > MaxX)
206   Записывает в ClipRight значение SelectionX2 - MaxX
207   Записывает в SelectionX2 значение MaxX
210 Объявляет — const FLinearColor BackgroundColor(0.25f, 0.5f, 1.0f, 0.25f);
213 Вызывает DrawContext.DrawBox(SelectionX1, Y, SelectionX2 - SelectionX1, H, Brush, BackgroundColor)
214 Операция — DrawContext.LayerId++
216 Объявляет — const FColor ArrowFillColor(32, 64, 128, 255);
217 Объявляет — const FLinearColor ArrowColor(ArrowFillColor);
219 Если (SelectionX1 > MinX)
222   Вызывает DrawContext.DrawBox(SelectionX1 - 1.0f, Y, 1.0f, H, Brush, ArrowColor)
225 Если (SelectionX2 < MaxX)
228   Вызывает DrawContext.DrawBox(SelectionX2, Y, 1.0f, H, Brush, ArrowColor)
231 Операция — DrawContext.LayerId++
233 Объявляет — const float ArrowSize = 6.0f;
234 Объявляет — const float ArrowY = Y + TextY;
236 Если (SelectionX2 - SelectionX1 > 2 * ArrowSize)
239   Объявляет — float HorizLineX1 = SelectionX1;
240   Если (ClipLeft == 0.0f)
242     Обновляет HorizLineX1 операцией += с 1.0f
244   Объявляет — float HorizLineX2 = SelectionX2;
245   Если (ClipRight == 0.0f)
247     Обновляет HorizLineX2 операцией -= с 1.0f
249   Вызывает DrawContext.DrawBox(HorizLineX1, ArrowY - 1.0f, HorizLineX2 - HorizLineX1, 3.0f, Brush, ArrowColor)
251   Если (ClipLeft < ArrowSize)
254     Цикл — for (float AH = 0.0f; AH < ArrowSize; AH += 1.0f)
256       Вызывает DrawContext.DrawBox(SelectionX1 - ClipLeft + AH, ArrowY - AH, 1.0f, 2.0f * AH + 1.0f, Brush, ArrowColor)
260   Если (ClipRight < ArrowSize)
263     Цикл — for (float AH = 0.0f; AH < ArrowSize; AH += 1.0f)
265       Вызывает DrawContext.DrawBox(SelectionX2 + ClipRight - AH - 1.0f, ArrowY - AH, 1.0f, 2.0f * AH + 1.0f, Brush, ArrowColor)
269   Операция — DrawContext.LayerId++
271   Ветка препроцессора — #if 0
274     Объявляет — const FSlateBrush* MyBrush = WhiteBrush;
275     Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*MyBrush);
276     Объявляет — const FSlateShaderResourceProxy* ResourceProxy = ResourceHandle.GetResourceProxy();
278     Объявляет — FVector2D AtlasOffset = ResourceProxy ? ResourceProxy->StartUV : FVector2D(0.0f, 0.0f);
279     Объявляет — FVector2D AtlasUVSize = ResourceProxy ? ResourceProxy->SizeUV : FVector2D(1.0f, 1.0f);
281     Объявляет — const FVector2D Pos = AllottedGeometry.GetAbsolutePosition() + FVector2D(0.0f, 40.0f);
282     Объявляет — const float Scale = AllottedGeometry.Scale;
284     Объявляет — FSlateRenderTransform RenderTransform;
286     Объявляет — TArray<FSlateVertex> Verts;
287     Вызывает Verts.Reserve(6)
288     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX1 + ArrowSize, 0.5f + ArrowY + ArrowSize) * Scale, AtlasOffset + FVector2D(0.0f, 1.0f) * AtlasUVSize, ArrowFillColor))
289     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX1, 0.5f + ArrowY) * Scale, AtlasOffset + FVector2D(1.0f, 0.5f) * AtlasUVSize, ArrowFillColor))
290     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX1 + ArrowSize, 0.5f + ArrowY - ArrowSize) * Scale, AtlasOffset + FVector2D(0.0f, 0.0f) * AtlasUVSize, ArrowFillColor))
291     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX2 - ArrowSize, 0.5f + ArrowY - ArrowSize) * Scale, AtlasOffset + FVector2D(0.0f, 0.0f) * AtlasUVSize, ArrowFillColor))
292     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX2, 0.5f + ArrowY) * Scale, AtlasOffset + FVector2D(1.0f, 0.5f) * AtlasUVSize, ArrowFillColor))
293     Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, Pos + FVector2D(0.5f + SelectionX2 - ArrowSize, 0.5f + ArrowY + ArrowSize) * Scale, AtlasOffset + FVector2D(0.0f, 1.0f) * AtlasUVSize, ArrowFillColor))
295     Объявляет — TArray<SlateIndex> Indices;
296     Вызывает Indices.Reserve(6)
297     Если (ClipLeft < ArrowSize)
299       Вызывает Indices.Add(0)
300       Вызывает Indices.Add(1)
301       Вызывает Indices.Add(2)
303     Если (ClipRight < ArrowSize)
305       Вызывает Indices.Add(3)
306       Вызывает Indices.Add(4)
307       Вызывает Indices.Add(5)
310     Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, LayerId, ResourceHandle, Verts, Indices, nullptr, 0, 0, ESlateDrawEffect::PreMultipliedAlpha)
321     Операция — DrawContext.LayerId++
328 Если (!Text.IsEmpty())
330   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
331   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
332   Объявляет — const float TextWidth = static_cast<float>(FontMeasureService->Measure(Text, Font, FontScale).X / FontScale);
334   Объявляет — const float CenterX = (SelectionX1 + SelectionX2) / 2.0f;
336   Вызывает DrawContext.DrawBox(CenterX - TextWidth / 2.0f - 2.0f, ArrowY - 6.0f, TextWidth + 4.0f, 13.0f, Brush, ArrowColor)
337   Операция — DrawContext.LayerId++
339   Вызывает DrawContext.DrawText(CenterX - TextWidth / 2.0f, ArrowY - 6.0f, Text, Font, FLinearColor::White)
340   Операция — DrawContext.LayerId++
```

<a id="sym-981027"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 28 · prototype

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & ValidAreaColor,const FLinearColor & InvalidAreaColor,const FLinearColor & EdgeColor,const float X0,const float X1,const float X2,const float X3,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

[Разбор связанной реализации](symbols-0982.md#sym-981021)

Комментарий исходника

```
Draw background.
X1-X2 specifies the valid area. X0-X1 and X2-X3 specifies the invalid areas.

 X0    X1    X2     X3
 ++++++|*****|++++++
 ++++++|*****|++++++
 ++++++|*****|++++++
```

<a id="sym-981028"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 42 · prototype

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const float X0,const float X1,const float X2,const float X3,const float Y,const float H)
```

[Разбор связанной реализации](symbols-0982.md#sym-981022)

<a id="sym-981029"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 51 · prototype

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FTimingTrackViewport & Viewport,const float Y,const float H)
```

[Разбор связанной реализации](symbols-0982.md#sym-981023)

<a id="sym-981030"></a>

## FDrawHelpers::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 57 · prototype

```
void FDrawHelpers::DrawBackground(const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FTimingTrackViewport & Viewport,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

[Разбор связанной реализации](symbols-0982.md#sym-981024)

<a id="sym-981031"></a>

## FDrawHelpers::DrawTimeRangeSelection

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 68 · prototype

```
void FDrawHelpers::DrawTimeRangeSelection(const UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const double StartTime,const double EndTime,const FSlateBrush * Brush,const FSlateFontInfo & Font)
```

[Разбор связанной реализации](symbols-0982.md#sym-981025)

Комментарий исходника

```
Draw time range selection.
```

<a id="sym-981032"></a>

## FDrawHelpers::DrawSelection

Source/Developer/TraceInsights/Private/Insights/ViewModels/DrawHelpers.h, строка 75 · prototype

```
void FDrawHelpers::DrawSelection(const UE::Insights::FDrawContext & DrawContext,const float MinX,const float MaxX,float SelectionX1,float SelectionX2,const float Y,const float H,const float TextY,const FString Text,const FSlateBrush * Brush,const FSlateFontInfo & Font)
```

[Разбор связанной реализации](symbols-0982.md#sym-981026)

<a id="sym-981033"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 15 · function

```
INSIGHTS_IMPLEMENT_RTTI(FGraphSeries)
```

Границы Ctags · строки 15–21

```
20 Пустое тело функции.
```

<a id="sym-981034"></a>

## FGraphSeries::~FGraphSeries

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 25 · function

```
FGraphSeries::~FGraphSeries()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-981035"></a>

## FGraphSeries::GetEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 31 · function

```
const FGraphSeriesEvent * FGraphSeries::GetEvent(const float X,const float Y,const FTimingTrackViewport & Viewport,bool bCheckLine,bool bCheckBox) const
```

AST · строки 31–86

```
33 Объявляет — const float LocalBaselineY = static_cast<float>(GetBaselineY());
35 Перебор — for (const FGraphSeriesEvent& Event : Events)
37   Объявляет — const float EventX1 = Viewport.TimeToSlateUnitsRounded(Event.Time);
38   Объявляет — const float EventX2 = Viewport.TimeToSlateUnitsRounded(Event.Time + Event.Duration);
40   Объявляет — const float EventY = GetRoundedYForValue(Event.Value);
43   Объявляет — constexpr float PointTolerance = 5.0f;
44   Если (X >= EventX1 - PointTolerance && X <= EventX1 + PointTolerance && Y >= EventY - PointTolerance && Y <= EventY + PointTolerance)
47     Возвращает &Event
50   Если (bCheckLine)
53     Объявляет — constexpr float LineTolerance = 2.0f;
54     Если (X >= EventX1 - LineTolerance && X <= EventX2 + LineTolerance && Y >= EventY - LineTolerance && Y <= EventY + LineTolerance)
57       Возвращает &Event
61   Если (bCheckBox)
64     Объявляет — constexpr float BoxTolerance = 1.0f;
65     Если (X >= EventX1 - BoxTolerance && X <= EventX2 + BoxTolerance)
67       Если (EventY < LocalBaselineY)
69         Если (Y >= EventY - BoxTolerance && Y <= LocalBaselineY + BoxTolerance)
71           Возвращает &Event
74       Иначе
76         Если (Y >= LocalBaselineY - BoxTolerance && Y <= EventY + BoxTolerance)
78           Возвращает &Event
85 Возвращает nullptr
```

<a id="sym-981036"></a>

## FGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 90 · function

```
FString FGraphSeries::FormatValue(double Value) const
```

AST · строки 90–93

```
92 Возвращает FString::Printf(TEXT("%g"), Value)
```

<a id="sym-981037"></a>

## FGraphSeries::UpdateAutoZoomEx

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 97 · function

```
bool FGraphSeries::UpdateAutoZoomEx(const float InTopY,const float InBottomY,const double InMinEventValue,const double InMaxEventValue,const bool bIsAutoZoomAnimated)
```

AST · строки 97–155

```
99 Объявляет — bool bViewportChanged = false;
100 Записывает в bIsAutoZoomDirty значение false
102 Объявляет — const double LowValue = GetValueForY(InBottomY);
103 Объявляет — const double HighValue = GetValueForY(InTopY);
105 Объявляет — double MinValue = InMinEventValue;
106 Объявляет — double MaxValue = InMaxEventValue;
109 Если (MinValue == MaxValue && (MinValue < LowValue || MaxValue > HighValue))
111   Записывает в MinValue значение FMath::Min(MinValue, LowValue)
112   Записывает в MaxValue значение FMath::Max(MaxValue, HighValue)
115 Если (MinValue < MaxValue)
117   Если (bIsAutoZoomAnimated)
120     Объявляет — constexpr double InterpolationSpeed = 0.5;
121     Объявляет — const double NewMinValue = InterpolationSpeed * MinValue + (1.0 - InterpolationSpeed) * LowValue;
122     Объявляет — const double NewMaxValue = InterpolationSpeed * MaxValue + (1.0 - InterpolationSpeed) * HighValue;
125     Объявляет — const double ErrorTolerance = 0.5 / GetScaleY();
126     Если (!FMath::IsNearlyEqual(NewMinValue, MinValue, ErrorTolerance) || !FMath::IsNearlyEqual(NewMaxValue, MaxValue, ErrorTolerance))
129       Записывает в MinValue значение NewMinValue
130       Записывает в MaxValue значение NewMaxValue
133       Записывает в bIsAutoZoomDirty значение true
137   Объявляет — double NewBaselineY;
138   Объявляет — double NewScaleY;
139   Вызывает ComputeBaselineAndScale(MinValue, MaxValue, InTopY, InBottomY, NewBaselineY, NewScaleY)
141   Если (NewBaselineY != GetBaselineY() || NewScaleY != GetScaleY())
143     Записывает в bViewportChanged значение true
146   Вызывает SetBaselineY(NewBaselineY)
147   Вызывает SetScaleY(NewScaleY)
149 Иначе
154 Возвращает bViewportChanged
```

<a id="sym-981038"></a>

## FGraphSeries::UpdateAutoZoom

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphSeries.cpp, строка 159 · function

```
void FGraphSeries::UpdateAutoZoom(const float InTopY,const float InBottomY,const double InMinEventValue,const double InMaxEventValue,const bool bIsAutoZoomAnimated)
```

AST · строки 159–170

```
161 Если (IsAutoZoomEnabled())
163   Вызывает UpdateAutoZoomEx(InTopY, InBottomY, InMinEventValue, InMaxEventValue, bIsAutoZoomAnimated)
165   Если (bIsAutoZoomDirty)
167     Вызывает SetDirtyFlag()
```

<a id="sym-981039"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 32 · function

```
INSIGHTS_IMPLEMENT_RTTI(FGraphTrack)
```

Передаёт управление SetValidLocations с аргументами ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 32–44

```
43 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
```

<a id="sym-981040"></a>

## FGraphTrack::FGraphTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 48 · function

```
FGraphTrack::FGraphTrack(const FString & InName)
```

AST · строки 48–56

```
49 Инициализирует — : FBaseTimingTrack(InName) , WhiteBrush(FInsightsStyle::Get().GetBrush("WhiteBrush")) , PointBrush(FInsightsStyle::GetBrush("Graph.Point")) , BorderBrush(FInsightsStyle::Get().GetBrush("SingleBorder")) , Font(FAppStyle::Get().GetFontStyle("SmallFont"))
55 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
```

<a id="sym-981041"></a>

## FGraphTrack::~FGraphTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 60 · function

```
FGraphTrack::~FGraphTrack()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-981042"></a>

## FGraphTrack::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 66 · function

```
void FGraphTrack::Reset()
```

Передаёт управление AllSeries.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает AllSeries.Reset()
```

<a id="sym-981043"></a>

## FGraphTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 73 · function

```
void FGraphTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 73–92

```
75 Объявляет — constexpr float HeaderWidth = 100.0f;
76 Объявляет — constexpr float HeaderHeight = 14.0f;
78 Объявляет — const float MouseX = static_cast<float>(Context.GetMousePosition().X);
79 Объявляет — const float MouseY = static_cast<float>(Context.GetMousePosition().Y);
81 Если (MouseY >= GetPosY() && MouseY < GetPosY() + GetHeight())
83   Вызывает SetHoveredState(true)
84   Вызывает SetHeaderHoveredState(MouseX < HeaderWidth && MouseY < GetPosY() + HeaderHeight)
86 Иначе
88   Вызывает SetHoveredState(false)
91 Записывает в TimeScaleX значение Context.GetViewport().GetScaleX()
```

<a id="sym-981044"></a>

## FGraphTrack::UpdateStats

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 96 · function

```
void FGraphTrack::UpdateStats()
```

AST · строки 96–114

```
98 Записывает в NumDrawPoints значение 0
99 Записывает в NumDrawLines значение 0
100 Записывает в NumDrawBoxes значение 0
102 Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
104   Если (Series->IsVisible())
106     Обновляет NumDrawPoints операцией += с Series->Points.Num()
107     Цикл — for (int32 BatchIndex = 0; BatchIndex < Series->LinePoints.Num(); ++BatchIndex)
109       Обновляет NumDrawLines операцией += с Series->LinePoints[BatchIndex].Num() / 2
111     Обновляет NumDrawBoxes операцией += с Series->Boxes.Num()
```

<a id="sym-981045"></a>

## FGraphTrack::PreDraw

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 118 · function

```
void FGraphTrack::PreDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 118–124

```
120 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
121 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
123 Вызывает FDrawHelpers::DrawBackground(DrawContext, WhiteBrush, Viewport, GetPosY(), GetHeight())
```

<a id="sym-981046"></a>

## FGraphTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 128 · function

```
void FGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 128–219

```
130 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
131 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
133 Объявляет — const float AlignedPosY = FMath::RoundToFloat(GetPosY());
134 Объявляет — const float AlignedHeight = FMath::RoundToFloat(GetHeight());
138 Объявляет — const FVector2f AbsPos = FVector2f(DrawContext.Geometry.GetAbsolutePosition());
139 Объявляет — const float Scale = DrawContext.Geometry.GetAccumulatedLayoutTransform().GetScale();
140 Объявляет — const float L = AbsPos.X;
141 Объявляет — const float R = AbsPos.X + (Viewport.GetWidth() * Scale);
142 Объявляет — const float T = AbsPos.Y + (GetPosY() * Scale);
143 Объявляет — const float B = AbsPos.Y + ((GetPosY() + GetHeight()) * Scale);
144 Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
145 Вызывает DrawContext.ElementList.PushClip(ClipZone)
151 Объявляет — bool bDrawBaseline = IsAnyOptionEnabled(EGraphOptions::ShowBaseline);
152 Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
154   Если (Series->IsVisible())
157     Если (bDrawBaseline)
159       Записывает в bDrawBaseline значение false
161       Объявляет — const float BaselineY = FMath::RoundToFloat(static_cast<float>(Series->GetBaselineY()));
162       Если (BaselineY >= 0.0f && BaselineY < AlignedHeight)
164         Вызывает DrawContext.DrawBox(0.0f, AlignedPosY + BaselineY, Viewport.GetWidth(), 1.0f, WhiteBrush, FLinearColor(0.05f, 0.05f, 0.05f, 1.0f))
165         Операция — DrawContext.LayerId++
169     Вызывает DrawSeries(*Series, DrawContext, Viewport)
173 Если (IsAnyOptionEnabled(EGraphOptions::ShowThresholds))
175   Объявляет — const FLinearColor HighThresholdLineColor(1.0f, 0.0f, 0.0f, 0.75f);
176   Объявляет — const FLinearColor LowThresholdLineColor(1.0f, 1.0f, 0.0f, 0.75f);
178   Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
180     Если (Series->IsVisible() && (Series->HasHighThresholdValue() || Series->HasLowThresholdValue()))
182       Если (Series->HasHighThresholdValue())
184         Объявляет — const float ThresholdLineY = Series->ValueViewport.GetRoundedYForValue(Series->GetHighThresholdValue());
185         Если (ThresholdLineY>= 0.0f && ThresholdLineY < AlignedHeight)
187           Вызывает DrawContext.DrawBox(0.0f, AlignedPosY + ThresholdLineY, Viewport.GetWidth(), 1.0f, WhiteBrush, HighThresholdLineColor)
188           Операция — DrawContext.LayerId++
192       Если (Series->HasLowThresholdValue())
194         Объявляет — const float ThresholdLineY = Series->ValueViewport.GetRoundedYForValue(Series->GetLowThresholdValue());
195         Если (ThresholdLineY >= 0.0f && ThresholdLineY < AlignedHeight)
197           Вызывает DrawContext.DrawBox(0.0f, AlignedPosY + ThresholdLineY, Viewport.GetWidth(), 1.0f, WhiteBrush, LowThresholdLineColor)
198           Операция — DrawContext.LayerId++
202       Выходит из ближайшего цикла или switch — break;
207 Если (IsAnyOptionEnabled(EGraphOptions::ShowVerticalAxisGrid))
209   Вызывает DrawVerticalAxisGrid(Context)
212 Если (IsAnyOptionEnabled(EGraphOptions::ShowHeader))
214   Вызывает DrawHeader(Context)
218 Вызывает DrawContext.ElementList.PopClip()
```

<a id="sym-981047"></a>

## FGraphTrack::DrawSeries

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 223 · function

```
void FGraphTrack::DrawSeries(const FGraphSeries & Series,UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport) const
```

AST · строки 223–549

```
225 Объявляет — const float Scale = DrawContext.Geometry.GetAccumulatedLayoutTransform().GetScale();
226 Объявляет — const float PixelUnit = 1.0f / Scale;
234 Объявляет — const FVector2f AbsPos = FVector2f(DrawContext.Geometry.GetAbsolutePosition());
235 Объявляет — const float L = AbsPos.X;
236 Объявляет — const float R = AbsPos.X + (Viewport.GetWidth() * Scale);
237 Объявляет — const float T = AbsPos.Y + ((GetPosY() + (GetBorderY() - 1.0f)) * Scale);
238 Объявляет — const float B = AbsPos.Y + ((GetPosY() + (GetHeight() - (GetBorderY() - 1.0f))) * Scale);
239 Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
240 Вызывает DrawContext.ElementList.PushClip(ClipZone)
243 Если (IsAnyOptionEnabled(EGraphOptions::ShowBars))
245   Объявляет — int32 NumBoxes = Series.Boxes.Num();
246   Объявляет — const float TrackPosY = GetPosY();
247   Объявляет — const float BaselineY = FMath::RoundToFloat(static_cast<float>(Series.GetBaselineY()));
248   Цикл — for (int32 Index = 0; Index < NumBoxes; ++Index)
250     Объявляет — const FGraphSeries::FBox& Box = Series.Boxes[Index];
251     Если (BaselineY >= Box.Y)
253       Вызывает DrawContext.DrawBox(Box.X, TrackPosY + Box.Y, Box.W, BaselineY - Box.Y + 1.0f, WhiteBrush, Series.Color)
255     Иначе
257       Вызывает DrawContext.DrawBox(Box.X, TrackPosY + BaselineY, Box.W, Box.Y - BaselineY + 1.0f, WhiteBrush, Series.Color)
260   Операция — DrawContext.LayerId++
263 Объявляет — const float LocalPosX = 0.0f;
264 Объявляет — const float LocalPosY = FMath::RoundToFloat(GetPosY());
266 Объявляет — FPaintGeometry Geo = DrawContext.Geometry.ToPaintGeometry();
267 Вызывает Geo.AppendTransform(FSlateLayoutTransform(FVector2D(LocalPosX * Scale, LocalPosY * Scale)))
269 Если (IsAnyOptionEnabled(EGraphOptions::ShowPolygon))
271   Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*WhiteBrush);
272   Объявляет — const FSlateShaderResourceProxy* ResourceProxy = ResourceHandle.GetResourceProxy();
274   Объявляет — FVector2D AtlasOffset = ResourceProxy ? FVector2D(ResourceProxy->StartUV) : FVector2D(0.0, 0.0);
275   Объявляет — FVector2D AtlasUVSize = ResourceProxy ? FVector2D(ResourceProxy->SizeUV) : FVector2D(1.0, 1.0);
276   Объявляет — FVector2f UV(AtlasOffset + FVector2D(0.0, 0.0) * AtlasUVSize);
278   Объявляет — const FVector2D Size = DrawContext.Geometry.GetLocalSize();
280   Объявляет — const FSlateRenderTransform& RenderTransform = Geo.GetAccumulatedRenderTransform();
282   Объявляет — FColor FillColor = Series.FillColor.ToFColor(true);
284   Объявляет — const double BaselineY = Series.GetBaselineY();
286   Цикл — for (int32 BatchIndex = 0; BatchIndex < Series.LinePoints.Num(); ++BatchIndex)
288     Объявляет — const TArray<FVector2D>& LinePoints = Series.LinePoints[BatchIndex];
290     Объявляет — TArray<SlateIndex> Indices;
291     Объявляет — TArray<FSlateVertex> Verts;
293     Вызывает Indices.Reserve(LinePoints.Num() * 6)
294     Вызывает Verts.Reserve(LinePoints.Num() * 2)
296     Объявляет — int32 PrevSide = 0;
298     Цикл — for (int32 PointIndex = 0; PointIndex < LinePoints.Num(); ++PointIndex)
300       Объявляет — const FVector2D& LinePoint = LinePoints[PointIndex];
303       Объявляет — int32 CrtSide = (LinePoint.Y > BaselineY) ? 1 : (LinePoint.Y < BaselineY) ? -1 : 0;
304       Если (PrevSide != 0 && CrtSide + PrevSide == 0)
307         Объявляет — const FVector2D& PrevLinePoint = LinePoints[PointIndex - 1];
308         Объявляет — const double Delta = (PrevLinePoint.Y - BaselineY) / (PrevLinePoint.Y - LinePoint.Y);
309         Объявляет — const double X = PrevLinePoint.X + (LinePoint.X - PrevLinePoint.X) * Delta;
312         Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, FVector2f((float)X, (float)BaselineY), UV, FillColor))
316         Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, FVector2f((float)LinePoint.X, (float)LinePoint.Y), UV, FillColor))
320         Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, FVector2f((float)LinePoint.X, (float)BaselineY), UV, FillColor))
323         Объявляет — SlateIndex NumVerts = (SlateIndex)Verts.Num();
324         Вызывает check(NumVerts >= 5)
326         Вызывает Indices.Add(NumVerts - 5)
327         Вызывает Indices.Add(NumVerts - 4)
328         Вызывает Indices.Add(NumVerts - 3)
330         Вызывает Indices.Add(NumVerts - 3)
331         Вызывает Indices.Add(NumVerts - 2)
332         Вызывает Indices.Add(NumVerts - 1)
334       Иначе
337         Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, FVector2f((float)LinePoint.X, (float)LinePoint.Y), UV, FillColor))
341         Вызывает Verts.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, FVector2f((float)LinePoint.X, (float)BaselineY), UV, FillColor))
344         Объявляет — SlateIndex NumVerts = (SlateIndex)Verts.Num();
345         Если (NumVerts >= 4)
347           Вызывает Indices.Add(NumVerts - 4)
348           Вызывает Indices.Add(NumVerts - 3)
349           Вызывает Indices.Add(NumVerts - 2)
351           Вызывает Indices.Add(NumVerts - 2)
352           Вызывает Indices.Add(NumVerts - 3)
353           Вызывает Indices.Add(NumVerts - 1)
356       Записывает в PrevSide значение CrtSide
359     Если (Indices.Num() > 0)
361       Вызывает FSlateDrawElement::MakeCustomVerts( DrawContext.ElementList, DrawContext.LayerId, ResourceHandle, Verts, Indices, nullptr, 0, 0, ESlateDrawEffect::None)
370       Операция — DrawContext.LayerId++
375 Если (IsAnyOptionEnabled(EGraphOptions::ShowLines))
377   Объявляет — FPaintGeometry LineGeo = Geo;
378   Вызывает LineGeo.AppendTransform(FSlateLayoutTransform(FVector2D(0.5f, 0.5f)))
381   Объявляет — const ESlateDrawEffect LineDrawEffects = DrawContext.DrawEffects | ESlateDrawEffect::NoPixelSnapping;
383   Ветка препроцессора — #if 0
384     Объявляет — constexpr bool bAntialias = true;
385     Объявляет — const float Thickness = FMath::Max(1.0f, Scale);
386     Ветка препроцессора — #else
387       Объявляет — constexpr bool bAntialias = false;
388       Объявляет — const float Thickness = 1.0f;
391   Цикл — for (int32 BatchIndex = 0; BatchIndex < Series.LinePoints.Num(); ++BatchIndex)
393     Объявляет — const TArray<FVector2D>& LinePoints = Series.LinePoints[BatchIndex];
394     Если (LinePoints.Num() > 0)
396       Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, LineGeo, LinePoints, LineDrawEffects, Series.Color, bAntialias, Thickness)
399   Операция — DrawContext.LayerId++
403 Вызывает DrawContext.ElementList.PopClip()
405 Если (IsAnyOptionEnabled(EGraphOptions::ShowPoints))
407   Объявляет — const int32 NumPoints = Series.Points.Num();
409   Операция — #define INSIGHTS_GRAPH_TRACK_DRAW_POINTS_AS_RECTANGLES 0
410   Ветка препроцессора — #if !INSIGHTS_GRAPH_TRACK_DRAW_POINTS_AS_RECTANGLES
412     Объявляет — const float OffsetX = PixelUnit / 2.0f;
413     Объявляет — const float OffsetY = PixelUnit / 2.0f;
415     Если (IsAnyOptionEnabled(EGraphOptions::ShowPointsWithBorder))
418       Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
420         Объявляет — const FVector2D& Pt = Series.Points[Index];
421         Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X) - PointVisualSize / 2.0f - 1.0f + OffsetX;
422         Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y) - PointVisualSize / 2.0f - 1.0f + OffsetY;
423         Вызывает DrawContext.DrawBox(PtX, PtY, PointVisualSize + 2.0f, PointVisualSize + 2.0f, PointBrush, Series.BorderColor)
425       Операция — DrawContext.LayerId++
429     Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
431       Объявляет — const FVector2D& Pt = Series.Points[Index];
432       Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X) - PointVisualSize / 2.0f + OffsetX;
433       Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y) - PointVisualSize / 2.0f + OffsetY;
434       Вызывает DrawContext.DrawBox(PtX, PtY, PointVisualSize, PointVisualSize, PointBrush, Series.Color)
436     Операция — DrawContext.LayerId++
438     Ветка препроцессора — #else // Alternative way of drawing points; kept here for debugging purposes.
442       Если (IsAnyOptionEnabled(EGraphOptions::ShowPointsWithBorder))
445         Объявляет — const float BorderPtSize = PointVisualSize;
447         Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
449           Объявляет — const FVector2D& Pt = Series.Points[Index];
450           Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X) - BorderPtSize / 2.0f + 0.5f;
451           Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y) - BorderPtSize / 2.0f + 0.5f;
452           Вызывает DrawContext.DrawBox(PtX, PtY, BorderPtSize, BorderPtSize, BorderBrush, Series.BorderColor)
455         Операция — DrawContext.LayerId++
459       Объявляет — const float PtSize = PointVisualSize - 2.0f;
461       Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
463         Объявляет — const FVector2D& Pt = Series.Points[Index];
464         Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X) - PtSize / 2.0f + 0.5f;
465         Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y) - PtSize / 2.0f + 0.5f;
466         Вызывает DrawContext.DrawBox(PtX, PtY, PtSize, PtSize, WhiteBrush, Series.Color)
469       Операция — DrawContext.LayerId++
474 Если (IsAnyOptionEnabled(EGraphOptions::ShowDebugInfo))
476   Объявляет — FPaintGeometry LineGeo = Geo;
477   Вызывает LineGeo.AppendTransform(FSlateLayoutTransform(FVector2D(0.5f, 0.5f)))
480   Объявляет — const ESlateDrawEffect LineDrawEffects = DrawContext.DrawEffects | ESlateDrawEffect::NoPixelSnapping;
482   Ветка препроцессора — #if 0
486     Объявляет — TArray<FVector2f> HLine;
487     Вызывает HLine.Add(FVector2f(0.0f, 0.0f))
488     Вызывает HLine.Add(FVector2f(10.0f, 0.0f))
489     Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, LineGeo, HLine, LineDrawEffects, FLinearColor::White, false, 1.0f)
491     Объявляет — TArray<FVector2f> VLine;
492     Вызывает VLine.Add(FVector2f(0.0f, 0.0f))
493     Вызывает VLine.Add(FVector2f(0.0f, 10.0f))
494     Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, LineGeo, VLine, LineDrawEffects, FLinearColor::White, false, 1.0f)
496     Операция — DrawContext.LayerId++
499     Вызывает DrawContext.DrawBox(LocalPosX + 2.0f, LocalPosY, 6.0f, PixelUnit, WhiteBrush, Series.Color)
500     Вызывает DrawContext.DrawBox(LocalPosX, LocalPosY + 2.0f, PixelUnit, 6.0f, WhiteBrush, Series.Color)
501     Операция — DrawContext.LayerId++
505   Объявляет — const int32 NumDbgPoints = Series.Points.Num();
507   Объявляет — float Thickness = 1.0f;
510   Цикл — for (int32 Index = 0; Index < NumDbgPoints; ++Index)
512     Объявляет — const FVector2D& Pt = Series.Points[Index];
513     Объявляет — const float PtX = static_cast<float>(Pt.X);
514     Объявляет — const float PtY = static_cast<float>(Pt.Y);
516     Объявляет — TArray<FVector2f> HLine;
517     Вызывает HLine.Add(FVector2f(PtX - 8.0f * PixelUnit, PtY))
518     Вызывает HLine.Add(FVector2f(PtX + 9.0f * PixelUnit, PtY))
519     Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, LineGeo, HLine, LineDrawEffects, FLinearColor::White, false, Thickness)
521     Объявляет — TArray<FVector2f> VLine;
522     Вызывает VLine.Add(FVector2f(PtX, PtY - 8.0f * PixelUnit))
523     Вызывает VLine.Add(FVector2f(PtX, PtY + 9.0f * PixelUnit))
524     Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, LineGeo, VLine, LineDrawEffects, FLinearColor::White, false, Thickness)
526   Операция — DrawContext.LayerId++
529   Цикл — for (int32 Index = 0; Index < NumDbgPoints; ++Index)
531     Объявляет — const FVector2D& Pt = Series.Points[Index];
532     Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X);
533     Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y);
534     Вызывает DrawContext.DrawBox(PtX - 5.0f * PixelUnit, PtY, 11.0f * PixelUnit, PixelUnit, WhiteBrush, FLinearColor::Black)
535     Вызывает DrawContext.DrawBox(PtX, PtY - 5.0f * PixelUnit, PixelUnit, 11.0f * PixelUnit, WhiteBrush, FLinearColor::Black)
537   Операция — DrawContext.LayerId++
540   Цикл — for (int32 Index = 0; Index < NumDbgPoints; ++Index)
542     Объявляет — const FVector2D& Pt = Series.Points[Index];
543     Объявляет — const float PtX = LocalPosX + static_cast<float>(Pt.X);
544     Объявляет — const float PtY = LocalPosY + static_cast<float>(Pt.Y);
545     Вызывает DrawContext.DrawBox(PtX, PtY, PixelUnit, PixelUnit, WhiteBrush, FLinearColor::Red)
547   Операция — DrawContext.LayerId++
```

<a id="sym-981048"></a>

## FGraphTrack::DrawEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 553 · function

```
void FGraphTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

AST · строки 553–623

```
555 Вызывает ensure(InTimingEvent.CheckTrack(this))
556 Вызывает ensure(InTimingEvent.Is<FGraphTrackEvent>())
558 Объявляет — const FGraphTrackEvent& GraphEvent = InTimingEvent.As<FGraphTrackEvent>();
559 Объявляет — const TSharedPtr<const FGraphSeries> Series = GraphEvent.GetSeries();
561 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
562 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
564 Объявляет — const float EventX1 = Viewport.TimeToSlateUnitsRounded(GraphEvent.GetStartTime());
565 Объявляет — const float EventX2 = Viewport.TimeToSlateUnitsRounded(Viewport.RestrictEndTime(GraphEvent.GetEndTime()));
567 Объявляет — const float EventY1 = GetPosY() + Series->GetRoundedYForValue(GraphEvent.GetValue());
569 Объявляет — const FLinearColor HighlightColor(1.0f, 1.0f, 0.0f, 1.0f);
572 Если (IsAnyOptionEnabled(EGraphOptions::ShowBars))
574   Объявляет — float W = EventX2 - EventX1;
575   Вызывает ensure(W >= 0)
578   Если (W == 0)
580     Записывает в W значение 1.0f
583   Объявляет — const float EventY2 = GetPosY() + static_cast<float>(Series->GetBaselineY());
585   Объявляет — const float Y1 = FMath::Min(EventY1, EventY2);
586   Объявляет — const float DY = FMath::Abs(EventY2 - EventY1);
588   Вызывает DrawContext.DrawBox(EventX1 - 1.0f, Y1 - 1.0f, W + 2.0f, DY + 3.0f, WhiteBrush, HighlightColor)
589   Операция — DrawContext.LayerId++
590   Вызывает DrawContext.DrawBox(EventX1, Y1, W, DY + 1.0f, WhiteBrush, Series->Color)
591   Операция — DrawContext.LayerId++
594 Объявляет — const float PX = EventX1;
595 Объявляет — const float PY = EventY1 - 0.5f;
598 Если ((EventX2 > EventX1) && (AreAllOptionsEnabled(EGraphOptions::UseEventDuration | EGraphOptions::ShowLines) || AreAllOptionsEnabled(EGraphOptions::UseEventDuration | EGraphOptions::ShowPolygon) || IsAnyOptionEnabled(EGraphOptions::ShowBars)))
603   Объявляет — float W = EventX2 - EventX1;
604   Вызывает ensure(W >= 0)
607   Если (W == 0)
609     Записывает в W значение 1.0f
612   Вызывает DrawContext.DrawBox(PX - 1.0f, PY - 1.0f, W + 2.0f, 3.0f, WhiteBrush, HighlightColor)
613   Операция — DrawContext.LayerId++
614   Вызывает DrawContext.DrawBox(PX, PY, W, 1.0f, WhiteBrush, Series->Color)
615   Операция — DrawContext.LayerId++
619 Вызывает DrawContext.DrawBox(PX - PointVisualSize / 2.0f - 1.5f, PY - PointVisualSize / 2.0f - 1.5f, PointVisualSize + 4.0f, PointVisualSize + 4.0f, PointBrush, HighlightColor)
620 Операция — DrawContext.LayerId++
621 Вызывает DrawContext.DrawBox(PX - PointVisualSize / 2.0f + 0.5f, PY - PointVisualSize / 2.0f + 0.5f, PointVisualSize, PointVisualSize, PointBrush, Series->Color)
622 Операция — DrawContext.LayerId++
```

<a id="sym-981049"></a>

## FGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 627 · function

```
void FGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-981050"></a>

## FGraphTrack::DrawHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 633 · function

```
void FGraphTrack::DrawHeader(const ITimingTrackDrawContext & Context) const
```

AST · строки 633–639

```
635 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
636 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
637 Вызывает Helper.DrawTrackHeader(*this, DrawContext.LayerId, DrawContext.LayerId + 1)
638 Обновляет DrawContext.LayerId операцией += с 2
```

<a id="sym-981051"></a>

## FGraphTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 643 · function

```
void FGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 643–663

```
645 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FGraphTrackEvent>())
647   Объявляет — const FGraphTrackEvent& TooltipEvent = InTooltipEvent.As<FGraphTrackEvent>();
648   Объявляет — const TSharedRef<const FGraphSeries> Series = TooltipEvent.GetSeries();
650   Вызывает InOutTooltip.ResetContent()
651   Вызывает InOutTooltip.AddTitle(Series->GetName().ToString(), Series->GetColor())
653   Объявляет — using namespace UE::Insights;
654   Объявляет — const double Precision = FMath::Max(1.0 / TimeScaleX, FTimeValue::Nanosecond);
655   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Time:"), FormatTime(TooltipEvent.GetStartTime(), Precision))
656   Если (Series->HasEventDuration())
658     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(TooltipEvent.GetDuration()))
660   Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Value:"), Series->FormatValue(TooltipEvent.GetValue()))
661   Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-981052"></a>

## FGraphTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 667 · function

```
const TSharedPtr<const ITimingEvent> FGraphTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 667–692

```
669 Объявляет — const float LocalPosX = InPosX;
670 Объявляет — const float LocalPosY = InPosY - GetPosY();
672 Объявляет — const bool bCheckLine = AreAllOptionsEnabled(EGraphOptions::UseEventDuration | EGraphOptions::ShowLines) || AreAllOptionsEnabled(EGraphOptions::UseEventDuration | EGraphOptions::ShowPolygon);
675 Объявляет — const bool bCheckBox = IsAnyOptionEnabled(EGraphOptions::ShowBars);
678 Цикл — for (int32 SeriesIndex = AllSeries.Num() - 1; SeriesIndex >= 0; --SeriesIndex)
680   Объявляет — const TSharedPtr<FGraphSeries>& Series = AllSeries[SeriesIndex];
681   Если (Series->IsVisible())
683     Объявляет — const FGraphSeriesEvent* Event = Series->GetEvent(LocalPosX, LocalPosY, Viewport, bCheckLine, bCheckBox);
684     Если (Event != nullptr)
686       Возвращает MakeShared<FGraphTrackEvent>(SharedThis(this), Series.ToSharedRef(), *Event)
691 Возвращает nullptr
```

<a id="sym-981053"></a>

## FGraphTrack::BuildContextMenu

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 696 · function

```
void FGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 696–885

```
698 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("ContextMenu_Section_Options", "Options"))
700 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowDebugInfo))
702   Объявляет — FUIAction Action_ShowDebugInfo ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowDebugInfo), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::ShowDebugInfo), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowDebugInfo) );
708   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowDebugInfo", "Show Debug Info"), LOCTEXT("ContextMenu_ShowDebugInfo_Desc", "Shows debug info."), FSlateIcon(), Action_ShowDebugInfo, NAME_None, EUserInterfaceActionType::ToggleButton )
719 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowPoints))
721   Объявляет — FUIAction Action_ShowPoints ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowPoints), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::ShowPoints), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowPoints) );
727   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowPoints", "Show Points"), LOCTEXT("ContextMenu_ShowPoints_Desc", "Shows points."), FSlateIcon(), Action_ShowPoints, NAME_None, EUserInterfaceActionType::ToggleButton )
738 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowPointsWithBorder))
740   Объявляет — FUIAction Action_ShowPointsWithBorder ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowPointsWithBorder), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ShowPointsWithBorder_CanExecute), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowPointsWithBorder) );
746   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowPointsWithBorder", "Show Points with Border"), LOCTEXT("ContextMenu_ShowPointsWithBorder_Desc", "Shows border around points."), FSlateIcon(), Action_ShowPointsWithBorder, NAME_None, EUserInterfaceActionType::ToggleButton )
757 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowLines))
759   Объявляет — FUIAction Action_ShowLines ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowLines), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::ShowLines), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowLines) );
765   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowLines", "Show Connected Lines"), LOCTEXT("ContextMenu_ShowLines_Desc", "Shows connected lines. Each event is a single point in time."), FSlateIcon(), Action_ShowLines, NAME_None, EUserInterfaceActionType::ToggleButton )
776 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowPolygon))
778   Объявляет — FUIAction Action_ShowPolygon ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowPolygon), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::ShowPolygon), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowPolygon) );
784   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowPolygon", "Show Polygon"), LOCTEXT("ContextMenu_ShowPolygon_Desc", "Shows filled polygon under the graph series."), FSlateIcon(), Action_ShowPolygon, NAME_None, EUserInterfaceActionType::ToggleButton )
795 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::UseEventDuration))
797   Объявляет — FUIAction Action_UseEventDuration ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::UseEventDuration), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_UseEventDuration_CanExecute), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::UseEventDuration) );
803   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_UseEventDuration", "Use Event Duration"), LOCTEXT("ContextMenu_UseEventDuration_Desc", "Uses duration of timing events (for Connected Lines and Polygon)."), FSlateIcon(), Action_UseEventDuration, NAME_None, EUserInterfaceActionType::ToggleButton )
814 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::ShowBars))
816   Объявляет — FUIAction Action_ShowBars ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::ShowBars), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::ShowBars), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::ShowBars) );
822   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowBars", "Show Bars"), LOCTEXT("ContextMenu_ShowBars_Desc", "Shows bars. Width of bars corresponds to duration of timing events."), FSlateIcon(), Action_ShowBars, NAME_None, EUserInterfaceActionType::ToggleButton )
833 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::AutoZoomIncludesBaseline))
835   Объявляет — FUIAction Action_AutoZoomIncludesBaseline ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::AutoZoomIncludesBaseline), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::AutoZoomIncludesBaseline), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::AutoZoomIncludesBaseline) );
841   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AutoZoomIncludesBaseline", "Auto Zoom Includes Baseline"), LOCTEXT("ContextMenu_AutoZoomIncludesBaseline_Desc", "If enabled, the auto zoom will also include the baseline (value == 0)."), FSlateIcon(), Action_AutoZoomIncludesBaseline, NAME_None, EUserInterfaceActionType::ToggleButton )
852 Если (EnumHasAnyFlags(VisibleOptions, EGraphOptions::AutoZoomIncludesThresholds))
854   Объявляет — FUIAction Action_AutoZoomIncludesThresholds ( FExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_Execute, EGraphOptions::AutoZoomIncludesThresholds), FCanExecuteAction::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_CanExecute, EGraphOptions::AutoZoomIncludesThresholds), FIsActionChecked::CreateSP(this, &FGraphTrack::ContextMenu_ToggleOption_IsChecked, EGraphOptions::AutoZoomIncludesThresholds) );
860   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AutoZoomIncludesThresholds", "Auto Zoom Includes Thresholds"), LOCTEXT("ContextMenu_AutoZoomIncludesThresholds_Desc", "If enabled, the auto zoom will also include the high and low thresholds, if available."), FSlateIcon(), Action_AutoZoomIncludesThresholds, NAME_None, EUserInterfaceActionType::ToggleButton )
871 Вызывает MenuBuilder.EndSection()
873 Вызывает MenuBuilder.BeginSection("Series", LOCTEXT("ContextMenu_Section_Series", "Series"))
875 Вызывает MenuBuilder.AddWidget( SNew(SBox) .MinDesiredWidth(250.0f) .MaxDesiredHeight(135.0f) [ SNew(SGraphSeriesList, SharedThis(this)) ], FText::GetEmpty(), true)
884 Вызывает MenuBuilder.EndSection()
```

<a id="sym-981054"></a>

## FGraphTrack::ContextMenu_ToggleOption_CanExecute

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 889 · function

```
bool FGraphTrack::ContextMenu_ToggleOption_CanExecute(EGraphOptions Option)
```

Возвращает результат EnumHasAnyFlags с аргументами EditableOptions, Option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает EnumHasAnyFlags(EditableOptions, Option)
```

<a id="sym-981055"></a>

## FGraphTrack::ContextMenu_ToggleOption_Execute

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 896 · function

```
void FGraphTrack::ContextMenu_ToggleOption_Execute(EGraphOptions Option)
```

AST · строки 896–900

```
898 Вызывает ToggleOptions(Option)
899 Вызывает SetDirtyFlag()
```

<a id="sym-981056"></a>

## FGraphTrack::ContextMenu_ToggleOption_IsChecked

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 904 · function

```
bool FGraphTrack::ContextMenu_ToggleOption_IsChecked(EGraphOptions Option)
```

Возвращает результат IsAnyOptionEnabled с аргументами Option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает IsAnyOptionEnabled(Option)
```

<a id="sym-981057"></a>

## FGraphTrack::ContextMenu_ShowPointsWithBorder_CanExecute

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 911 · function

```
bool FGraphTrack::ContextMenu_ShowPointsWithBorder_CanExecute()
```

AST · строки 911–915

```
913 Возвращает EnumHasAnyFlags(EditableOptions, EGraphOptions::ShowPointsWithBorder) && IsAnyOptionEnabled(EGraphOptions::ShowPoints)
```

<a id="sym-981058"></a>

## FGraphTrack::ContextMenu_UseEventDuration_CanExecute

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 919 · function

```
bool FGraphTrack::ContextMenu_UseEventDuration_CanExecute()
```

AST · строки 919–923

```
921 Возвращает EnumHasAnyFlags(EditableOptions, EGraphOptions::UseEventDuration) && IsAnyOptionEnabled(EGraphOptions::ShowLines | EGraphOptions::ShowPolygon)
```

<a id="sym-981059"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 929 · function

```
INSIGHTS_IMPLEMENT_RTTI(FRandomGraphTrack)
```

Границы Ctags · строки 929–948

```
936 Обновляет EnabledOptions операцией = //EGraphOptions::ShowDebugInfo | с EGraphOptions::ShowPoints | EGraphOptions::ShowPointsWithBorder | EGraphOptions::ShowLines | //EGraphOptions::ShowPolygon | //EGraphOptions::UseEventDuration | //EGraphOptions::ShowBars | //EGraphOptions::ShowBaseline | //EGraphOptions::ShowThresholds | //EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader | EGraphOptions::None
```

<a id="sym-981060"></a>

## FRandomGraphTrack::AddDefaultSeries

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 952 · function

```
void FRandomGraphTrack::AddDefaultSeries()
```

AST · строки 952–974

```
954 Объявляет — TSharedRef<FGraphSeries> Series0 = MakeShared<FGraphSeries>();
955 Вызывает Series0->SetName(TEXT("Random Blue"))
956 Вызывает Series0->SetDescription(TEXT("Random series; for debugging purposes"))
957 Вызывает Series0->SetColor(FLinearColor(0.1f, 0.5f, 1.0f, 1.0f), FLinearColor(0.4f, 0.8f, 1.0f, 1.0f))
958 Вызывает Series0->SetVisibility(true)
959 Вызывает AllSeries.Add(Series0)
961 Объявляет — TSharedRef<FGraphSeries> Series1 = MakeShared<FGraphSeries>();
962 Вызывает Series1->SetName(TEXT("Random Yellow"))
963 Вызывает Series1->SetDescription(TEXT("Random series; for debugging purposes"))
964 Вызывает Series1->SetColor(FLinearColor(0.9f, 0.9f, 0.1f, 1.0f), FLinearColor(1.0f, 1.0f, 0.4f, 1.0f))
965 Вызывает Series1->SetVisibility(false)
966 Вызывает AllSeries.Add(Series1)
968 Объявляет — TSharedRef<FGraphSeries> Series2 = MakeShared<FGraphSeries>();
969 Вызывает Series2->SetName(TEXT("Random Red"))
970 Вызывает Series2->SetDescription(TEXT("Random series; for debugging purposes"))
971 Вызывает Series2->SetColor(FLinearColor(1.0f, 0.1f, 0.2f, 1.0f), FLinearColor(1.0f, 0.4f, 0.5f, 1.0f))
972 Вызывает Series2->SetVisibility(true)
973 Вызывает AllSeries.Add(Series2)
```

<a id="sym-981061"></a>

## FRandomGraphTrack::~FRandomGraphTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 978 · function

```
FRandomGraphTrack::~FRandomGraphTrack()
```

AST · строки 978–980

```
979 Пустое тело функции.
```

<a id="sym-981062"></a>

## FRandomGraphTrack::Update

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 984 · function

```
void FRandomGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 984–1006

```
986 Вызывает FGraphTrack::Update(Context)
988 Если (IsDirty() || Context.GetViewport().IsHorizontalViewportDirty())
990   Вызывает ClearDirtyFlag()
992   Записывает в NumAddedEvents значение 0
994   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
996   Объявляет — int32 Seed = 0;
997   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
999     Вызывает Series->SetBaselineY(GetHeight() / 2.0)
1000     Вызывает Series->SetScaleY(GetHeight())
1001     Вызывает GenerateSeries(*Series, Viewport, 1000000, Seed++)
1004   Вызывает UpdateStats()
```

<a id="sym-981063"></a>

## FRandomGraphTrack::GenerateSeries

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrack.cpp, строка 1010 · function

```
void FRandomGraphTrack::GenerateSeries(FGraphSeries & Series,const FTimingTrackViewport & Viewport,const int32 EventCount,int32 Seed)
```

AST · строки 1010–1072

```
1015 Объявляет — constexpr double MinDeltaTime = 0.0000001;
1016 Объявляет — constexpr double MaxDeltaTime = 0.01;
1018 Объявляет — float MinValue = (Seed == 0) ? 0.0f : (Seed == 1) ? -0.25f : -0.5f;
1019 Объявляет — float MaxValue = (Seed == 0) ? 0.5f : (Seed == 1) ? +0.25f : 0.0f;
1021 Операция — struct FGraphEvent { double Time; double Duration; double Value; }
1028 Объявляет — TArray<FGraphEvent> Events;
1029 Вызывает Events.Reserve(EventCount)
1031 Объявляет — FRandomStream RandomStream(Seed);
1032 Объявляет — double NextT = 0.0;
1033 Цикл — for (int32 Index = 0; Index < EventCount; ++Index)
1035   Объявляет — FGraphEvent Ev;
1036   Записывает в Ev.Time значение NextT
1037   Объявляет — const double TimeAdvance = RandomStream.GetFraction() * (MaxDeltaTime - MinDeltaTime);
1038   Обновляет NextT операцией += с MinDeltaTime + TimeAdvance
1039   Записывает в Ev.Duration значение MinDeltaTime + RandomStream.GetFraction() * TimeAdvance
1040   Записывает в Ev.Value значение MinValue + RandomStream.GetFraction() * (MaxValue - MinValue)
1041   Вызывает Events.Add(Ev)
1047 Объявляет — FGraphTrackBuilder Builder(*this, Series, Viewport);
1049 Объявляет — int32 Index = 0;
1050 Цикл с условием — while (Index < EventCount && Events[Index].Time < Viewport.GetStartTime())
1052   Операция — ++Index
1054 Если (Index > 0)
1056   Операция — Index--
1058 Цикл с условием — while (Index < EventCount)
1060   Объявляет — const FGraphEvent& Ev = Events[Index];
1061   Вызывает Builder.AddEvent(Ev.Time, Ev.Duration, Ev.Value)
1063   Если (Ev.Time > Viewport.GetEndTime())
1066     Выходит из ближайшего цикла или switch — break;
1069   Операция — ++Index
```

<a id="sym-981064"></a>

## FGraphTrackBuilder::FGraphTrackBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 15 · function

```
FGraphTrackBuilder::FGraphTrackBuilder(FGraphTrack & InTrack,FGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 15–24

```
16 Инициализирует — : Track(InTrack) , Series(InSeries) , Viewport(InViewport)
20 Вызывает Series.Events.Reset()
21 Вызывает BeginPoints()
22 Вызывает BeginConnectedLines()
23 Вызывает BeginBoxes()
```

<a id="sym-981065"></a>

## FGraphTrackBuilder::~FGraphTrackBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 28 · function

```
FGraphTrackBuilder::~FGraphTrackBuilder()
```

AST · строки 28–33

```
30 Вызывает EndPoints()
31 Вызывает EndConnectedLines()
32 Вызывает EndBoxes()
```

<a id="sym-981066"></a>

## FGraphTrackBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 37 · function

```
void FGraphTrackBuilder::AddEvent(double Time,double Duration,double Value,bool bConnected)
```

AST · строки 37–67

```
39 Операция — Track.NumAddedEvents++
41 Объявляет — bool bKeepEvent = (Viewport.GetViewportDXForDuration(Duration) > 1.0f);
45 Обновляет bKeepEvent операцией |= с AddPoint(Time, Value)
48 Если (Track.IsAnyOptionEnabled(EGraphOptions::ShowLines | EGraphOptions::ShowPolygon))
50   Вызывает AddConnectedLine(Time, Value, !bConnected)
52   Если (Track.IsAnyOptionEnabled(EGraphOptions::UseEventDuration) && Duration != 0.0)
54     Вызывает AddConnectedLine(Time + Duration, Value, false)
58 Если (Track.IsAnyOptionEnabled(EGraphOptions::ShowBars))
60   Вызывает AddBox(Time, Duration, Value)
63 Если (bKeepEvent)
65   Вызывает Series.Events.Add({ Time, Duration, Value })
```

<a id="sym-981067"></a>

## FGraphTrackBuilder::BeginPoints

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 73 · function

```
void FGraphTrackBuilder::BeginPoints()
```

AST · строки 73–85

```
75 Вызывает Series.Points.Reset()
77 Записывает в PointsCurrentX значение -DBL_MAX
79 Вызывает PointsAtCurrentX.Reset()
80 Объявляет — int32 MaxPointsPerLineScan = FMath::CeilToInt(Track.GetHeight() / FGraphTrack::PointSizeY) + 1;
81 Если (MaxPointsPerLineScan > 0)
83   Вызывает PointsAtCurrentX.AddDefaulted(MaxPointsPerLineScan)
```

<a id="sym-981068"></a>

## FGraphTrackBuilder::AddPoint

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 89 · function

```
bool FGraphTrackBuilder::AddPoint(double Time,double Value)
```

AST · строки 89–121

```
91 Объявляет — const float X = Viewport.TimeToSlateUnitsRounded(Time);
92 Если (X < -FGraphTrack::PointVisualSize / 2.0f || X >= Viewport.GetWidth() + FGraphTrack::PointVisualSize / 2.0f)
94   Возвращает false
98 Объявляет — const double AlignedX = FMath::RoundToDouble(Time * Viewport.GetScaleX() / FGraphTrack::PointSizeX) * FGraphTrack::PointSizeX;
100 Если (AlignedX > PointsCurrentX + FGraphTrack::PointSizeX - 0.5)
102   Вызывает FlushPoints()
103   Записывает в PointsCurrentX значение AlignedX
106 Объявляет — const float Y = Series.GetRoundedYForValue(Value);
108 Объявляет — bool bIsNewVisiblePoint = false;
110 Объявляет — int32 Index = FMath::RoundToInt(Y / FGraphTrack::PointSizeY);
111 Если (Index >= 0 && Index < PointsAtCurrentX.Num())
113   Объявляет — FPointInfo& Pt = PointsAtCurrentX[Index];
114   Записывает в bIsNewVisiblePoint значение !Pt.bValid
115   Записывает в Pt.bValid значение true
116   Записывает в Pt.X значение X
117   Записывает в Pt.Y значение Y
120 Возвращает bIsNewVisiblePoint
```

<a id="sym-981069"></a>

## FGraphTrackBuilder::FlushPoints

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 125 · function

```
void FGraphTrackBuilder::FlushPoints()
```

AST · строки 125–136

```
127 Цикл — for (int32 Index = 0; Index < PointsAtCurrentX.Num(); ++Index)
129   Объявляет — FPointInfo& Pt = PointsAtCurrentX[Index];
130   Если (Pt.bValid)
132     Записывает в Pt.bValid значение false
133     Вызывает Series.Points.Add(FVector2D(Pt.X, Pt.Y))
```

<a id="sym-981070"></a>

## FGraphTrackBuilder::EndPoints

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 140 · function

```
void FGraphTrackBuilder::EndPoints()
```

Передаёт управление FlushPoints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FlushPoints()
```

<a id="sym-981071"></a>

## FGraphTrackBuilder::BeginConnectedLines

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 149 · function

```
void FGraphTrackBuilder::BeginConnectedLines()
```

AST · строки 149–160

```
151 Вызывает Series.LinePoints.Reset()
152 Вызывает Series.LinePoints.AddDefaulted()
154 Записывает в LinesCurrentX значение -FLT_MAX
155 Записывает в LinesMinY значение FLT_MAX
156 Записывает в LinesMaxY значение -FLT_MAX
157 Записывает в LinesFirstY значение FLT_MAX
158 Записывает в LinesLastY значение FLT_MAX
159 Записывает в bIsLastLineAdded значение false
```

<a id="sym-981072"></a>

## FGraphTrackBuilder::AddConnectedLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 164 · function

```
void FGraphTrackBuilder::AddConnectedLine(double Time,double Value,bool bNewBatch)
```

AST · строки 164–250

```
166 Если (bIsLastLineAdded)
168   Завершает вызов без значения
171 Объявляет — const float X = FMath::Max(LinesCurrentX, Viewport.TimeToSlateUnitsRounded(Viewport.RestrictEndTime(Time)));
172 Объявляет — const float Y = Series.GetRoundedYForValue(Value);
177 Если (bNewBatch)
179   Если (Series.LinePoints.Num() > 0 && Series.LinePoints.Last().Num() > 0)
181     Вызывает Series.LinePoints.AddDefaulted()
185   Записывает в LinesCurrentX значение -FLT_MAX
186   Записывает в LinesMinY значение FLT_MAX
187   Записывает в LinesMaxY значение -FLT_MAX
188   Записывает в LinesFirstY значение FLT_MAX
189   Записывает в LinesLastY значение FLT_MAX
192 Если (X < 0)
194   Записывает в LinesCurrentX значение X
195   Записывает в LinesLastY значение Y
196   Завершает вызов без значения
199 Если (X >= Viewport.GetWidth())
201   Если (!bIsLastLineAdded)
203     Записывает в bIsLastLineAdded значение true
205     Если (LinesLastY != FLT_MAX)
207       Вызывает FlushConnectedLine()
209       Вызывает AddConnectedLinePoint(LinesCurrentX, LinesLastY)
210       Вызывает AddConnectedLinePoint(X, Y)
214     Записывает в LinesMinY значение Y
215     Записывает в LinesMaxY значение Y
217   Завершает вызов без значения
220 Если (X > LinesCurrentX)
222   Если (LinesLastY != FLT_MAX)
224     Вызывает FlushConnectedLine()
226     Вызывает AddConnectedLinePoint(LinesCurrentX, LinesLastY)
227     Вызывает AddConnectedLinePoint(X, Y)
231   Записывает в LinesCurrentX значение X
232   Записывает в LinesMinY значение Y
233   Записывает в LinesMaxY значение Y
234   Записывает в LinesFirstY значение Y
235   Записывает в LinesLastY значение Y
237 Иначе
240   Если (Y < LinesMinY)
242     Записывает в LinesMinY значение Y
244   Если (Y > LinesMaxY)
246     Записывает в LinesMaxY значение Y
248   Записывает в LinesLastY значение Y
```

<a id="sym-981073"></a>

## FGraphTrackBuilder::FlushConnectedLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 254 · function

```
void FGraphTrackBuilder::FlushConnectedLine()
```

AST · строки 254–261

```
256 Если (LinesCurrentX >= 0.0f && LinesMinY != LinesMaxY)
258   Вызывает AddConnectedLinePoint(LinesCurrentX, LinesMaxY)
259   Вызывает AddConnectedLinePoint(LinesCurrentX, LinesMinY)
```

<a id="sym-981074"></a>

## FGraphTrackBuilder::AddConnectedLinePoint

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 265 · function

```
void FGraphTrackBuilder::AddConnectedLinePoint(float X,float Y)
```

AST · строки 265–279

```
267 Объявляет — TArray<FVector2D>& LinePoints = Series.LinePoints.Last();
269 Если (LinePoints.Num() > 0)
271   Объявляет — const FVector2D& LastPoint = LinePoints.Last();
272   Если (X == LastPoint.X && Y == LastPoint.Y)
274     Завершает вызов без значения
278 Вызывает LinePoints.Add(FVector2D(X, Y))
```

<a id="sym-981075"></a>

## FGraphTrackBuilder::EndConnectedLines

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 283 · function

```
void FGraphTrackBuilder::EndConnectedLines()
```

Передаёт управление FlushConnectedLine без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает FlushConnectedLine()
```

<a id="sym-981076"></a>

## FGraphTrackBuilder::BeginBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 292 · function

```
void FGraphTrackBuilder::BeginBoxes()
```

Передаёт управление Series.Boxes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Series.Boxes.Reset()
```

<a id="sym-981077"></a>

## FGraphTrackBuilder::AddBox

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 299 · function

```
void FGraphTrackBuilder::AddBox(double Time,double Duration,double Value)
```

AST · строки 299–365

```
301 Объявляет — float X1 = Viewport.TimeToSlateUnitsRounded(Time);
302 Если (X1 > Viewport.GetWidth())
304   Завершает вызов без значения
307 Объявляет — double EndTime = Viewport.RestrictEndTime(Time + Duration);
308 Объявляет — float X2 = Viewport.TimeToSlateUnitsRounded(EndTime);
309 Если (X2 < 0)
311   Завершает вызов без значения
314 Объявляет — float W = X2 - X1;
315 Вызывает ensure(W >= 0)
318 Если (W == 0)
320   Записывает в W значение 1.0f
323 Объявляет — const float Y = Series.GetRoundedYForValue(Value);
326 Если (W == 1.0f && Series.Boxes.Num() > 0)
328   Объявляет — FGraphSeries::FBox& LastBox = Series.Boxes.Last();
329   Если (LastBox.W == 1.0f && LastBox.X == X1)
331     Объявляет — const float RoundedBaselineY = static_cast<float>(FMath::RoundToFloat(Series.GetBaselineY()));
333     Если (LastBox.Y < RoundedBaselineY)
335       Если (Y < RoundedBaselineY)
338         Если (Y < LastBox.Y)
340           Записывает в LastBox.Y значение Y
342         Завершает вызов без значения
345     Иначе
347       Если (Y >= RoundedBaselineY)
350         Если (Y > LastBox.Y)
352           Записывает в LastBox.Y значение Y
354         Завершает вызов без значения
360 Объявляет — FGraphSeries::FBox Box;
361 Записывает в Box.X значение X1
362 Записывает в Box.W значение W
363 Записывает в Box.Y значение Y
364 Вызывает Series.Boxes.Add(Box)
```

<a id="sym-981078"></a>

## FGraphTrackBuilder::FlushBox

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 369 · function

```
void FGraphTrackBuilder::FlushBox()
```

AST · строки 369–372

```
370 Пустое тело функции.
```

<a id="sym-981079"></a>

## FGraphTrackBuilder::EndBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackBuilder.cpp, строка 376 · function

```
void FGraphTrackBuilder::EndBoxes()
```

Передаёт управление FlushBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает FlushBox()
```

<a id="sym-981080"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/GraphTrackEvent.cpp, строка 11 · function

```
INSIGHTS_IMPLEMENT_RTTI(FGraphTrackEvent) const
```

Границы Ctags · строки 11–18

```
17 Возвращает StaticCastSharedRef<const FBaseTimingTrack, const FGraphTrack>(Track)
```

<a id="sym-981081"></a>

## UE::Insights::FLogFilter_TextFilterExpressionContext::FLogFilter_TextFilterExpressionContext

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 21 · function

```
UE::Insights::FLogFilter_TextFilterExpressionContext::FLogFilter_TextFilterExpressionContext(const FLogMessageRecord & InMessage)
```

AST · строки 21–21

```
21 Инициализирует — : Message(&InMessage)
21 Пустое тело функции.
```

<a id="sym-981082"></a>

## UE::Insights::FLogFilter_TextFilterExpressionContext::TestBasicStringExpression

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 24 · function

```
bool UE::Insights::FLogFilter_TextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 24–27

```
26 Возвращает TextFilterUtils::TestBasicStringExpression(Message->GetMessageAsString(), InValue, InTextComparisonMode)
```

<a id="sym-981083"></a>

## UE::Insights::FLogFilter_TextFilterExpressionContext::TestComplexExpression

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 33 · function

```
bool UE::Insights::FLogFilter_TextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-981084"></a>

## UE::Insights::FLogFilter::FLogFilter

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 47 · function

```
UE::Insights::FLogFilter::FLogFilter()
```

AST · строки 47–58

```
48 Инициализирует — : ChangeNumber(0) , VerbosityThreshold(ELogVerbosity::All) , bIsFilterSetByVerbosity(false) , bIsFilterSetByCategory(false) , bIsFilterSetByText(false) , bShowAllCategories(true) , AvailableLogCategories() , EnabledLogCategories() , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString)
57 Пустое тело функции.
```

<a id="sym-981085"></a>

## UE::Insights::FLogFilter::FLogFilter

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 62 · function

```
UE::Insights::FLogFilter::FLogFilter(const FLogFilter & Other)
```

AST · строки 62–73

```
63 Инициализирует — : ChangeNumber(Other.ChangeNumber) , VerbosityThreshold(Other.VerbosityThreshold) , bIsFilterSetByVerbosity(Other.bIsFilterSetByVerbosity) , bIsFilterSetByCategory(Other.bIsFilterSetByCategory) , bIsFilterSetByText(Other.bIsFilterSetByText) , bShowAllCategories(Other.bShowAllCategories) //, AvailableLogCategories(Other.AvailableLogCategories) -- not needed in FLogFilter copies , EnabledLogCategories(Other.EnabledLogCategories) , TextFilterExpressionEvaluator(Other.TextFilterExpressionEvaluator)
72 Пустое тело функции.
```

<a id="sym-981086"></a>

## UE::Insights::FLogFilter::operator =

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 77 · function

```
FLogFilter & UE::Insights::FLogFilter::operator =(const FLogFilter & Other)
```

Границы Ctags · строки 77–89

```
79 Записывает в ChangeNumber значение Other.ChangeNumber
80 Записывает в VerbosityThreshold значение Other.VerbosityThreshold
81 Записывает в bIsFilterSetByVerbosity значение Other.bIsFilterSetByVerbosity
82 Записывает в bIsFilterSetByCategory значение Other.bIsFilterSetByCategory
83 Записывает в bIsFilterSetByText значение Other.bIsFilterSetByText
84 Записывает в bShowAllCategories значение Other.bShowAllCategories
86 Записывает в EnabledLogCategories значение Other.EnabledLogCategories
87 Записывает в TextFilterExpressionEvaluator значение Other.TextFilterExpressionEvaluator
88 Возвращает *this
```

<a id="sym-981087"></a>

## UE::Insights::FLogFilter::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 93 · function

```
void UE::Insights::FLogFilter::Reset()
```

AST · строки 93–104

```
95 Записывает в ChangeNumber значение 0
96 Записывает в VerbosityThreshold значение ELogVerbosity::All
97 Записывает в bIsFilterSetByVerbosity значение false
98 Записывает в bIsFilterSetByCategory значение false
99 Записывает в bIsFilterSetByText значение false
100 Записывает в bShowAllCategories значение true
101 Вызывает AvailableLogCategories.Reset()
102 Вызывает EnabledLogCategories.Reset()
103 Вызывает TextFilterExpressionEvaluator.SetFilterText(FText::GetEmpty())
```

<a id="sym-981088"></a>

## UE::Insights::FLogFilter::IsMessageAllowed

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 108 · function

```
bool UE::Insights::FLogFilter::IsMessageAllowed(const FLogMessageRecord & Message)
```

AST · строки 108–144

```
111 Если (bIsFilterSetByVerbosity)
113   Если (Message.GetVerbosity() > VerbosityThreshold)
115     Возвращает false
120 Если (bIsFilterSetByCategory)
122   Если (!EnabledLogCategories.Contains(FName(Message.GetCategory())))
124     Возвращает false
129 Если (bIsFilterSetByText)
137   Если (!TextFilterExpressionEvaluator.TestTextFilter(FLogFilter_TextFilterExpressionContext(Message)))
139     Возвращает false
143 Возвращает true
```

<a id="sym-981089"></a>

## UE::Insights::FLogFilter::SyncAvailableCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 148 · function

```
void UE::Insights::FLogFilter::SyncAvailableCategories(const TSet<FName> Categories)
```

AST · строки 148–170

```
151 Объявляет — int32 OldNumAvailableLogCategories = AvailableLogCategories.Num();
152 Цикл — for (int32 Index = OldNumAvailableLogCategories - 1; Index >= 0; --Index)
154   Если (!Categories.Contains(AvailableLogCategories[Index]))
156     Вызывает EnabledLogCategories.Remove(AvailableLogCategories[Index])
157     Вызывает AvailableLogCategories.RemoveAt(Index)
160 Если (AvailableLogCategories.Num() != OldNumAvailableLogCategories)
162   Вызывает OnFilterByCategoryChanged()
166 Перебор — for (const FName& Category : Categories)
168   Вызывает AddAvailableLogCategory(Category)
```

<a id="sym-981090"></a>

## UE::Insights::FLogFilter::AddAvailableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 174 · function

```
void UE::Insights::FLogFilter::AddAvailableLogCategory(const FName & LogCategory)
```

AST · строки 174–198

```
177 Объявляет — int32 InsertIndex = 0;
178 Цикл — for (InsertIndex = AvailableLogCategories.Num() - 1; InsertIndex >= 0; --InsertIndex)
180   Объявляет — FName CheckCategory = AvailableLogCategories[InsertIndex];
182   Если (CheckCategory == LogCategory)
184     Завершает вызов без значения
186   Иначе
186     Если (CheckCategory.Compare(LogCategory) < 0)
188       Выходит из ближайшего цикла или switch — break;
191 Вызывает AvailableLogCategories.Insert(LogCategory, InsertIndex + 1)
193 Если (bShowAllCategories)
195   Вызывает EnabledLogCategories.Add(LogCategory)
196   Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981091"></a>

## UE::Insights::FLogFilter::ToggleShowAllCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 202 · function

```
void UE::Insights::FLogFilter::ToggleShowAllCategories()
```

AST · строки 202–217

```
204 Записывает в bShowAllCategories значение !bShowAllCategories
206 Вызывает EnabledLogCategories.Reset()
208 Если (bShowAllCategories)
210   Перебор — for (const auto& LogCategory : AvailableLogCategories)
212     Вызывает EnabledLogCategories.Add(LogCategory)
216 Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981092"></a>

## UE::Insights::FLogFilter::EnableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 221 · function

```
void UE::Insights::FLogFilter::EnableLogCategory(const FName & LogCategory)
```

AST · строки 221–229

```
223 Объявляет — bool bAlreadyEnabled = false;
224 Вызывает EnabledLogCategories.Add(LogCategory, &bAlreadyEnabled)
225 Если (!bAlreadyEnabled)
227   Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981093"></a>

## UE::Insights::FLogFilter::DisableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 233 · function

```
void UE::Insights::FLogFilter::DisableLogCategory(const FName & LogCategory)
```

AST · строки 233–239

```
235 Если (EnabledLogCategories.Remove(LogCategory) > 0)
237   Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981094"></a>

## UE::Insights::FLogFilter::ToggleLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 243 · function

```
void UE::Insights::FLogFilter::ToggleLogCategory(const FName & LogCategory)
```

AST · строки 243–250

```
245 Если (EnabledLogCategories.Remove(LogCategory) == 0)
247   Вызывает EnabledLogCategories.Add(LogCategory)
249 Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981095"></a>

## UE::Insights::FLogFilter::EnableOnlyCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 254 · function

```
void UE::Insights::FLogFilter::EnableOnlyCategory(const FName & LogCategory)
```

AST · строки 254–259

```
256 Вызывает EnabledLogCategories.Reset()
257 Вызывает EnabledLogCategories.Add(LogCategory)
258 Вызывает OnFilterByCategoryChanged()
```

<a id="sym-981096"></a>

## UE::Insights::FLogFilter::IsLogCategoryEnabled

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 263 · function

```
bool UE::Insights::FLogFilter::IsLogCategoryEnabled(const FName & LogCategory) const
```

Возвращает результат EnabledLogCategories.Contains с аргументами LogCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает EnabledLogCategories.Contains(LogCategory)
```

<a id="sym-981097"></a>

## UE::Insights::FLogFilteringAsyncTask::DoWork

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.cpp, строка 272 · function

```
void UE::Insights::FLogFilteringAsyncTask::DoWork()
```

AST · строки 272–313

```
274 Объявляет — bool bCanceled = false;
275 Вызывает FilteredMessages.Reset()
277 Ветка препроцессора — #if !WITH_EDITOR
278   Если (Filter.IsFilterSetByText())
280     Вызывает UE_LOGF(TraceInsights, Log, "[LogView] FLogFilteringAsyncTask::DoWork [%d to %d] by Text (\"%ls\")", StartIndex, EndIndex, *Filter.GetFilterText().ToString())
282   Иначе
284     Вызывает UE_LOGF(TraceInsights, Log, "[LogView] FLogFilteringAsyncTask::DoWork [%d to %d]", StartIndex, EndIndex)
288 Цикл — for (int32 Index = StartIndex; Index < EndIndex && !bCanceled; ++Index)
290   Объявляет — TSharedPtr<FLogMessageRecord> RecordPtr = LogView->GetCache().GetUncached(Index);
292   Если (RecordPtr.IsValid() && Filter.IsMessageAllowed(*RecordPtr))
294     Вызывает FilteredMessages.Add(Index)
297   Записывает в bCanceled значение LogView->IsFilteringAsyncTaskCancelRequested()
300 Если (bCanceled)
302   Вызывает FilteredMessages.Reset()
303   Ветка препроцессора — #if !WITH_EDITOR
304     Вызывает UE_LOGF(TraceInsights, Log, "[LogView] FLogFilteringAsyncTask::DoWork CANCELED")
307 Иначе
309   Ветка препроцессора — #if !WITH_EDITOR
310     Вызывает UE_LOGF(TraceInsights, Log, "[LogView] FLogFilteringAsyncTask::DoWork DONE (%d filtered messages)", FilteredMessages.Num())
```

<a id="sym-981098"></a>

## UE::Insights::FLogFilter::FLogFilter

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 32 · prototype

```
UE::Insights::FLogFilter::FLogFilter()
```

[Разбор связанной реализации](symbols-0982.md#sym-981084)

<a id="sym-981099"></a>

## UE::Insights::FLogFilter::FLogFilter

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 33 · prototype

```
UE::Insights::FLogFilter::FLogFilter(const FLogFilter & Other)
```

[Разбор связанной реализации](symbols-0982.md#sym-981085)

<a id="sym-981100"></a>

## UE::Insights::FLogFilter::operator =

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 34 · prototype

```
FLogFilter & UE::Insights::FLogFilter::operator =(const FLogFilter & Other)
```

[Разбор связанной реализации](symbols-0982.md#sym-981086)

<a id="sym-981101"></a>

## UE::Insights::FLogFilter::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 36 · prototype

```
void UE::Insights::FLogFilter::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981087)

<a id="sym-981102"></a>

## UE::Insights::FLogFilter::GetChangeNumber

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 38 · function

```
uint64 UE::Insights::FLogFilter::GetChangeNumber() const
```

AST · строки 38–38

```
38 Возвращает ChangeNumber
```

<a id="sym-981103"></a>

## UE::Insights::FLogFilter::IsFilterSet

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 41 · function

```
bool UE::Insights::FLogFilter::IsFilterSet() const
```

AST · строки 41–41

```
41 Возвращает bIsFilterSetByVerbosity || bIsFilterSetByCategory || bIsFilterSetByText
```

<a id="sym-981104"></a>

## UE::Insights::FLogFilter::IsMessageAllowed

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 47 · prototype

```
bool UE::Insights::FLogFilter::IsMessageAllowed(const FLogMessageRecord & LogMessage)
```

[Разбор связанной реализации](symbols-0982.md#sym-981088)

Комментарий исходника

```
Checks the given message against set filters.
@return true if the log message passes filter test and false if log message is filtered out
```

<a id="sym-981105"></a>

## UE::Insights::FLogFilter::GetVerbosityThreshold

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 52 · function

```
ELogVerbosity::Type UE::Insights::FLogFilter::GetVerbosityThreshold() const
```

AST · строки 52–52

```
52 Возвращает VerbosityThreshold
```

<a id="sym-981106"></a>

## UE::Insights::FLogFilter::SetVerbosityThreshold

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 53 · function

```
void UE::Insights::FLogFilter::SetVerbosityThreshold(ELogVerbosity::Type InVerbosityThreshold)
```

AST · строки 53–58

```
55 Записывает в VerbosityThreshold значение InVerbosityThreshold
56 Записывает в bIsFilterSetByVerbosity значение VerbosityThreshold != ELogVerbosity::All
57 Операция — ++ChangeNumber
```

<a id="sym-981107"></a>

## UE::Insights::FLogFilter::IsFilterSetByVerbosity

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 61 · function

```
bool UE::Insights::FLogFilter::IsFilterSetByVerbosity() const
```

AST · строки 61–61

```
61 Возвращает bIsFilterSetByVerbosity
```

<a id="sym-981108"></a>

## UE::Insights::FLogFilter::GetAvailableLogCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 66 · function

```
const TArray<FName> & UE::Insights::FLogFilter::GetAvailableLogCategories() const
```

Границы Ctags · строки 66–66

```
66 Возвращает AvailableLogCategories
```

<a id="sym-981109"></a>

## UE::Insights::FLogFilter::SyncAvailableCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 69 · prototype

```
void UE::Insights::FLogFilter::SyncAvailableCategories(const TSet<FName> Categories)
```

[Разбор связанной реализации](symbols-0982.md#sym-981089)

Комментарий исходника

```
Sync list of available categories with a new one.
```

<a id="sym-981110"></a>

## UE::Insights::FLogFilter::AddAvailableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 72 · prototype

```
void UE::Insights::FLogFilter::AddAvailableLogCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0982.md#sym-981090)

Комментарий исходника

```
Adds a Log Category to the list of available categories, if it isn't already present.
```

<a id="sym-981111"></a>

## UE::Insights::FLogFilter::IsShowAllCategoriesEnabled

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 77 · function

```
bool UE::Insights::FLogFilter::IsShowAllCategoriesEnabled() const
```

AST · строки 77–77

```
77 Возвращает bShowAllCategories
```

<a id="sym-981112"></a>

## UE::Insights::FLogFilter::ToggleShowAllCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 80 · prototype

```
void UE::Insights::FLogFilter::ToggleShowAllCategories()
```

[Разбор связанной реализации](symbols-0982.md#sym-981091)

Комментарий исходника

```
Toggles the ShowAllCategories switch.
```

<a id="sym-981113"></a>

## UE::Insights::FLogFilter::EnableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 83 · prototype

```
void UE::Insights::FLogFilter::EnableLogCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0982.md#sym-981092)

Комментарий исходника

```
Enables a Log Category in the filter.
```

<a id="sym-981114"></a>

## UE::Insights::FLogFilter::DisableLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 86 · prototype

```
void UE::Insights::FLogFilter::DisableLogCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0982.md#sym-981093)

Комментарий исходника

```
Disables a Log Category in the filter.
```

<a id="sym-981115"></a>

## UE::Insights::FLogFilter::ToggleLogCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 89 · prototype

```
void UE::Insights::FLogFilter::ToggleLogCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0982.md#sym-981094)

Комментарий исходника

```
Enables or disables a Log Category in the filter.
```

<a id="sym-981116"></a>

## UE::Insights::FLogFilter::EnableOnlyCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 92 · prototype

```
void UE::Insights::FLogFilter::EnableOnlyCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0982.md#sym-981095)

Комментарий исходника

```
Enables only the specified Log Category in the filter (disables all other).
```

<a id="sym-981117"></a>

## UE::Insights::FLogFilter::IsLogCategoryEnabled

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 95 · prototype

```
bool UE::Insights::FLogFilter::IsLogCategoryEnabled(const FName & LogCategory) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981096)

Комментарий исходника

```
Returns true if the specified log category is enabled.
```

<a id="sym-981118"></a>

## UE::Insights::FLogFilter::GetEnabledLogCategories

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 98 · function

```
const TSet<FName> & UE::Insights::FLogFilter::GetEnabledLogCategories() const
```

Границы Ctags · строки 98–98

```
98 Возвращает EnabledLogCategories
```

<a id="sym-981119"></a>

## UE::Insights::FLogFilter::OnFilterByCategoryChanged

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 101 · function

```
void UE::Insights::FLogFilter::OnFilterByCategoryChanged()
```

AST · строки 101–105

```
103 Записывает в bIsFilterSetByCategory значение (EnabledLogCategories.Num() < AvailableLogCategories.Num())
104 Операция — ++ChangeNumber
```

<a id="sym-981120"></a>

## UE::Insights::FLogFilter::IsFilterSetByCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 108 · function

```
bool UE::Insights::FLogFilter::IsFilterSetByCategory() const
```

AST · строки 108–108

```
108 Возвращает bIsFilterSetByCategory
```

<a id="sym-981121"></a>

## UE::Insights::FLogFilter::SetFilterText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 114 · function

```
void UE::Insights::FLogFilter::SetFilterText(const FText & InFilterText)
```

AST · строки 114–123

```
119 Вызывает TextFilterExpressionEvaluator.SetFilterText(InFilterText)
120 Записывает в bIsFilterSetByText значение TextFilterExpressionEvaluator.GetFilterType() != ETextFilterExpressionType::Empty || !TextFilterExpressionEvaluator.GetFilterText().IsEmpty()
122 Операция — ++ChangeNumber
```

<a id="sym-981122"></a>

## UE::Insights::FLogFilter::GetFilterText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 126 · function

```
const FText UE::Insights::FLogFilter::GetFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-981123"></a>

## UE::Insights::FLogFilter::GetSyntaxErrors

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 129 · function

```
FText UE::Insights::FLogFilter::GetSyntaxErrors()
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-981124"></a>

## UE::Insights::FLogFilter::IsFilterSetByText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 131 · function

```
bool UE::Insights::FLogFilter::IsFilterSetByText() const
```

AST · строки 131–131

```
131 Возвращает bIsFilterSetByText
```

<a id="sym-981125"></a>

## UE::Insights::FLogFilteringAsyncTask::FLogFilteringAsyncTask

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 169 · function

```
UE::Insights::FLogFilteringAsyncTask::FLogFilteringAsyncTask(int32 InStartIndex,int32 InEndIndex,const FLogFilter & InFilter,TSharedPtr<SLogView> InLogView)
```

AST · строки 169–175

```
170 Инициализирует — : StartIndex(InStartIndex) , EndIndex(InEndIndex) , Filter(InFilter) , LogView(InLogView)
174 Пустое тело функции.
```

<a id="sym-981126"></a>

## UE::Insights::FLogFilteringAsyncTask::DoWork

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 177 · prototype

```
void UE::Insights::FLogFilteringAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0982.md#sym-981097)

<a id="sym-981127"></a>

## UE::Insights::FLogFilteringAsyncTask::GetStartIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 179 · function

```
int32 UE::Insights::FLogFilteringAsyncTask::GetStartIndex() const
```

AST · строки 179–179

```
179 Возвращает StartIndex
```

<a id="sym-981128"></a>

## UE::Insights::FLogFilteringAsyncTask::GetEndIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 180 · function

```
int32 UE::Insights::FLogFilteringAsyncTask::GetEndIndex() const
```

AST · строки 180–180

```
180 Возвращает EndIndex
```

<a id="sym-981129"></a>

## UE::Insights::FLogFilteringAsyncTask::GetFilter

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 181 · function

```
const FLogFilter & UE::Insights::FLogFilteringAsyncTask::GetFilter() const
```

Границы Ctags · строки 181–181

```
181 Возвращает Filter
```

<a id="sym-981130"></a>

## UE::Insights::FLogFilteringAsyncTask::GetFilteredMessages

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 183 · function

```
const TArray<uint32> & UE::Insights::FLogFilteringAsyncTask::GetFilteredMessages() const
```

Границы Ctags · строки 183–183

```
183 Возвращает FilteredMessages
```

<a id="sym-981131"></a>

## UE::Insights::FLogFilteringAsyncTask::GetStatId

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogFilter.h, строка 185 · function

```
TStatId UE::Insights::FLogFilteringAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLogFilteringAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLogFilteringAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-981132"></a>

## FLogMessageRecord::FLogMessageRecord

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 24 · function

```
FLogMessageRecord::FLogMessageRecord(const TraceServices::FLogMessageInfo & TraceLogMessage)
```

AST · строки 24–48

```
25 Инициализирует — : Time(TraceLogMessage.Time) //, Category(FText::FromString(TraceLogMessage.Category)) //, Message(FText::FromString(TraceLogMessage.Message)) , Line(TraceLogMessage.Line) , Index(static_cast<uint32>(TraceLogMessage.Index)) , Verbosity(TraceLogMessage.Verbosity)
33 Объявляет — FString CategoryStr(TraceLogMessage.Category->Name);
34 Если (CategoryStr.StartsWith(TEXT("Log")))
36   Вызывает CategoryStr.RightChopInline(3, EAllowShrinking::No)
38 Записывает в Category значение FText::FromString(MoveTemp(CategoryStr))
40 Объявляет — FString UsableFile;
41 Вызывает UE::Insights::FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(TraceLogMessage.File, UsableFile)
42 Записывает в File значение FText::FromString(UsableFile)
45 Объявляет — FString MessageStr(TraceLogMessage.Message);
46 Вызывает MessageStr.TrimEndInline()
47 Записывает в Message значение FText::FromString(MoveTemp(MessageStr))
```

<a id="sym-981133"></a>

## FLogMessageRecord::GetIndexAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 52 · function

```
FText FLogMessageRecord::GetIndexAsText() const
```

Возвращает результат FText::AsNumber с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FText::AsNumber(Index)
```

<a id="sym-981134"></a>

## FLogMessageRecord::GetTimeAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 59 · function

```
FText FLogMessageRecord::GetTimeAsText() const
```

AST · строки 59–62

```
61 Возвращает FText::FromString(UE::Insights::FormatTimeHMS(Time, UE::Insights::FTimeValue::Microsecond))
```

<a id="sym-981135"></a>

## FLogMessageRecord::GetAbsoluteDateTime

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 66 · function

```
FText FLogMessageRecord::GetAbsoluteDateTime(double BaseDateTime) const
```

AST · строки 66–82

```
68 Если (BaseDateTime == 0)
70   Возвращает LOCTEXT("UnknownDateTime", "Unknown Date-Time")
73 Объявляет — FDateTime DT = FDateTime::FromUnixTimestampDecimal(BaseDateTime + Time);
74 Возвращает FText::FromString(FString::Printf(TEXT("%04d.%02d.%02d-%02d.%02d.%02d:%03d"), DT.GetYear(), DT.GetMonth(), DT.GetDay(), DT.GetHour(), DT.GetMinute(), DT.GetSecond(), DT.GetMillisecond()))
```

<a id="sym-981136"></a>

## FLogMessageRecord::GetVerbosityAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 86 · function

```
FText FLogMessageRecord::GetVerbosityAsText() const
```

AST · строки 86–89

```
88 Возвращает FText::FromString(FString(ToString(Verbosity)))
```

<a id="sym-981137"></a>

## FLogMessageRecord::GetLineAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 93 · function

```
FText FLogMessageRecord::GetLineAsText() const
```

Возвращает результат FText::AsNumber с аргументами Line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FText::AsNumber(Line)
```

<a id="sym-981138"></a>

## FLogMessageRecord::ToDisplayString

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 100 · function

```
FText FLogMessageRecord::ToDisplayString() const
```

AST · строки 100–107

```
102 Объявляет — FTextBuilder TextBuilder;
103 Вызывает TextBuilder.AppendLine(GetTimeAsText())
104 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("SLogView", "CategoryLine", "Category: {0}"), Category)
105 Вызывает TextBuilder.AppendLineFormat(NSLOCTEXT("SLogView", "MessageLine", "Message: {0}"), Message)
106 Возвращает TextBuilder.ToText()
```

<a id="sym-981139"></a>

## FLogMessageCache::FLogMessageCache

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 113 · function

```
FLogMessageCache::FLogMessageCache()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-981140"></a>

## FLogMessageCache::SetSession

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 119 · function

```
void FLogMessageCache::SetSession(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

AST · строки 119–126

```
121 Если (Session != InSession)
123   Вызывает Reset()
124   Записывает в Session значение InSession
```

<a id="sym-981141"></a>

## FLogMessageCache::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 130 · function

```
void FLogMessageCache::Reset()
```

AST · строки 130–134

```
132 Объявляет — FScopeLock Lock(&CriticalSection);
133 Вызывает Map.Reset()
```

<a id="sym-981142"></a>

## FLogMessageCache::Get

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 138 · function

```
FLogMessageRecord & FLogMessageCache::Get(uint64 Index)
```

Границы Ctags · строки 138–176

```
141 Объявляет — FScopeLock Lock(&CriticalSection);
142 Если (Map.Contains(Index))
144   Возвращает Map[Index]
148 Если (Map.Num() > 10000)
150   Вызывает Map.Reset()
154 Если (Session.IsValid())
156   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
157   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
158   Вызывает LogProvider.ReadMessage(Index, [this, Index](const TraceServices::FLogMessageInfo& Message) { LLM_SCOPE_BYTAG(Insights); FScopeLock Lock(&CriticalSection); FLogMessageRecord Entry(Message); Map.Add(Index, MoveTemp(Entry)); })
168 Объявляет — FScopeLock Lock(&CriticalSection);
169 Если (Map.Contains(Index))
171   Возвращает Map[Index]
175 Возвращает InvalidEntry
```

<a id="sym-981143"></a>

## FLogMessageCache::Get::__anonb7dc3dc90102

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 159 · function

```
FLogMessageCache::Get::__anonb7dc3dc90102(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 159–164

```
158 Захват лямбды — [this, Index]
160 Вызывает LLM_SCOPE_BYTAG(Insights)
161 Объявляет — FScopeLock Lock(&CriticalSection);
162 Объявляет — FLogMessageRecord Entry(Message);
163 Вызывает Map.Add(Index, MoveTemp(Entry))
```

<a id="sym-981144"></a>

## FLogMessageCache::GetUncached

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 180 · function

```
TSharedPtr<FLogMessageRecord> FLogMessageCache::GetUncached(uint64 Index) const
```

AST · строки 180–195

```
182 Объявляет — TSharedPtr<FLogMessageRecord> EntryPtr;
184 Если (Session.IsValid())
186   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
187   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
188   Вызывает LogProvider.ReadMessage(Index, [&EntryPtr](const TraceServices::FLogMessageInfo& Message) { EntryPtr = MakeShared<FLogMessageRecord>(Message); })
194 Возвращает EntryPtr
```

<a id="sym-981145"></a>

## FLogMessageCache::GetUncached::__anonb7dc3dc90202

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.cpp, строка 189 · function

```
FLogMessageCache::GetUncached::__anonb7dc3dc90202(const TraceServices::FLogMessageInfo& Message)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [&EntryPtr]
190 Записывает в EntryPtr значение MakeShared<FLogMessageRecord>(Message)
```

<a id="sym-981146"></a>

## FLogMessageRecord::FLogMessageRecord

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 20 · prototype

```
FLogMessageRecord::FLogMessageRecord()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-981147"></a>

## FLogMessageRecord::FLogMessageRecord

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 21 · prototype

```
FLogMessageRecord::FLogMessageRecord(const TraceServices::FLogMessageInfo & Message)
```

[Разбор связанной реализации](symbols-0982.md#sym-981132)

<a id="sym-981148"></a>

## FLogMessageRecord::GetIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 23 · function

```
uint32 FLogMessageRecord::GetIndex() const
```

AST · строки 23–23

```
23 Возвращает Index
```

<a id="sym-981149"></a>

## FLogMessageRecord::GetTime

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 24 · function

```
double FLogMessageRecord::GetTime() const
```

AST · строки 24–24

```
24 Возвращает Time
```

<a id="sym-981150"></a>

## FLogMessageRecord::GetVerbosity

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 25 · function

```
ELogVerbosity::Type FLogMessageRecord::GetVerbosity() const
```

AST · строки 25–25

```
25 Возвращает Verbosity
```

<a id="sym-981151"></a>

## FLogMessageRecord::GetCategory

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 26 · function

```
const TCHAR * FLogMessageRecord::GetCategory() const
```

AST · строки 26–26

```
26 Возвращает *Category.ToString()
```

<a id="sym-981152"></a>

## FLogMessageRecord::GetMessage

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 27 · function

```
const TCHAR * FLogMessageRecord::GetMessage() const
```

AST · строки 27–27

```
27 Возвращает *Message.ToString()
```

<a id="sym-981153"></a>

## FLogMessageRecord::GetFile

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 28 · function

```
const TCHAR * FLogMessageRecord::GetFile() const
```

AST · строки 28–28

```
28 Возвращает *File.ToString()
```

<a id="sym-981154"></a>

## FLogMessageRecord::GetLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 29 · function

```
uint32 FLogMessageRecord::GetLine() const
```

AST · строки 29–29

```
29 Возвращает Line
```

<a id="sym-981155"></a>

## FLogMessageRecord::GetCategoryAsString

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 31 · function

```
FString FLogMessageRecord::GetCategoryAsString() const
```

Возвращает результат Category.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Category.ToString()
```

<a id="sym-981156"></a>

## FLogMessageRecord::GetMessageAsString

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 32 · function

```
FString FLogMessageRecord::GetMessageAsString() const
```

Возвращает результат Message.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Message.ToString()
```

<a id="sym-981157"></a>

## FLogMessageRecord::GetIndexAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 34 · prototype

```
FText FLogMessageRecord::GetIndexAsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981133)

<a id="sym-981158"></a>

## FLogMessageRecord::GetTimeAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 35 · prototype

```
FText FLogMessageRecord::GetTimeAsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981134)

<a id="sym-981159"></a>

## FLogMessageRecord::GetAbsoluteDateTime

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 36 · prototype

```
FText FLogMessageRecord::GetAbsoluteDateTime(double BaseDateTime) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981135)

<a id="sym-981160"></a>

## FLogMessageRecord::GetVerbosityAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 37 · prototype

```
FText FLogMessageRecord::GetVerbosityAsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981136)

<a id="sym-981161"></a>

## FLogMessageRecord::GetCategoryAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 38 · function

```
FText FLogMessageRecord::GetCategoryAsText() const
```

AST · строки 38–38

```
38 Возвращает Category
```

<a id="sym-981162"></a>

## FLogMessageRecord::GetMessageAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 39 · function

```
FText FLogMessageRecord::GetMessageAsText() const
```

AST · строки 39–39

```
39 Возвращает Message
```

<a id="sym-981163"></a>

## FLogMessageRecord::GetFileAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 40 · function

```
FText FLogMessageRecord::GetFileAsText() const
```

AST · строки 40–40

```
40 Возвращает File
```

<a id="sym-981164"></a>

## FLogMessageRecord::GetLineAsText

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 41 · prototype

```
FText FLogMessageRecord::GetLineAsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981137)

<a id="sym-981165"></a>

## FLogMessageRecord::ToDisplayString

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 43 · prototype

```
FText FLogMessageRecord::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981138)

<a id="sym-981166"></a>

## FLogMessageCache::FLogMessageCache

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 60 · prototype

```
FLogMessageCache::FLogMessageCache()
```

[Разбор связанной реализации](symbols-0982.md#sym-981139)

<a id="sym-981167"></a>

## FLogMessageCache::SetSession

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 62 · prototype

```
void FLogMessageCache::SetSession(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

[Разбор связанной реализации](symbols-0982.md#sym-981140)

<a id="sym-981168"></a>

## FLogMessageCache::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 63 · prototype

```
void FLogMessageCache::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981141)

<a id="sym-981169"></a>

## FLogMessageCache::Get

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 65 · prototype

```
FLogMessageRecord & FLogMessageCache::Get(uint64 Index)
```

[Разбор связанной реализации](symbols-0982.md#sym-981142)

<a id="sym-981170"></a>

## FLogMessageCache::GetUncached

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 66 · prototype

```
TSharedPtr<FLogMessageRecord> FLogMessageCache::GetUncached(uint64 Index) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981144)

<a id="sym-981171"></a>

## FLogMessage::FLogMessage

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 89 · function

```
FLogMessage::FLogMessage(const int32 InIndex)
```

AST · строки 89–89

```
89 Инициализирует — : Index(InIndex)
89 Пустое тело функции.
```

<a id="sym-981172"></a>

## FLogMessage::GetIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/LogMessage.h, строка 91 · function

```
int32 FLogMessage::GetIndex() const
```

AST · строки 91–91

```
91 Возвращает Index
```

<a id="sym-981173"></a>

## Insights::FQuickFind::FQuickFind

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.cpp, строка 10 · function

```
Insights::FQuickFind::FQuickFind(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfiguratorViewModel)
```

Выполняет присваивание FilterConfigurator из InFilterConfiguratorViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в FilterConfigurator значение InFilterConfiguratorViewModel
```

<a id="sym-981174"></a>

## Insights::FQuickFind::~FQuickFind

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.cpp, строка 17 · function

```
Insights::FQuickFind::~FQuickFind()
```

Передаёт управление OnDestroyedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает OnDestroyedEvent.Broadcast()
```

<a id="sym-981175"></a>

## Insights::FQuickFind::FQuickFind

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 21 · prototype

```
Insights::FQuickFind::FQuickFind(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfiguratorViewModel)
```

[Разбор связанной реализации](symbols-0982.md#sym-981173)

<a id="sym-981176"></a>

## Insights::FQuickFind::~FQuickFind

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 23 · prototype

```
Insights::FQuickFind::~FQuickFind()
```

[Разбор связанной реализации](symbols-0982.md#sym-981174)

<a id="sym-981177"></a>

## Insights::FQuickFind::GetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 25 · function

```
TSharedPtr<UE::Insights::FFilterConfigurator> Insights::FQuickFind::GetFilterConfigurator()
```

AST · строки 25–25

```
25 Возвращает FilterConfigurator
```

<a id="sym-981178"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 31 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnDestroyedEvent)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDestroyedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981179"></a>

## Insights::FQuickFind::GetOnDestroyedEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 32 · function

```
FOnDestroyedEvent & Insights::FQuickFind::GetOnDestroyedEvent()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnDestroyedEvent
```

<a id="sym-981180"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 41 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindFirstEvent)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindFirstEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981181"></a>

## Insights::FQuickFind::GetOnFindFirstEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 42 · function

```
FOnFindFirstEvent & Insights::FQuickFind::GetOnFindFirstEvent()
```

Границы Ctags · строки 42–42

```
42 Возвращает OnFindFirstEvent
```

<a id="sym-981182"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 51 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindPreviousEvent)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindPreviousEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981183"></a>

## Insights::FQuickFind::GetOnFindPreviousEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 52 · function

```
FOnFindPreviousEvent & Insights::FQuickFind::GetOnFindPreviousEvent()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnFindPreviousEvent
```

<a id="sym-981184"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 61 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindNextEvent)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindNextEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981185"></a>

## Insights::FQuickFind::GetOnFindNextEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 62 · function

```
FOnFindNextEvent & Insights::FQuickFind::GetOnFindNextEvent()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnFindNextEvent
```

<a id="sym-981186"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 71 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindLastEvent)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindLastEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981187"></a>

## Insights::FQuickFind::GetOnFindLastEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 72 · function

```
FOnFindLastEvent & Insights::FQuickFind::GetOnFindLastEvent()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnFindLastEvent
```

<a id="sym-981188"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 81 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindMaxEvent)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindMaxEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981189"></a>

## Insights::FQuickFind::GetOnFindMaxEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 82 · function

```
FOnFindMaxEvent & Insights::FQuickFind::GetOnFindMaxEvent()
```

Границы Ctags · строки 82–82

```
82 Возвращает OnFindMaxEvent
```

<a id="sym-981190"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 91 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFindMinEvent)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindMinEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981191"></a>

## Insights::FQuickFind::GetOnFindMinEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 92 · function

```
FOnFindMinEvent & Insights::FQuickFind::GetOnFindMinEvent()
```

Границы Ctags · строки 92–92

```
92 Возвращает OnFindMinEvent
```

<a id="sym-981192"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 101 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnFilterAllEvent)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterAllEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981193"></a>

## Insights::FQuickFind::GetOnFilterAllEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 102 · function

```
FOnFilterAllEvent & Insights::FQuickFind::GetOnFilterAllEvent()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnFilterAllEvent
```

<a id="sym-981194"></a>

## Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 111 · prototype

```
Insights::FQuickFind::DECLARE_MULTICAST_DELEGATE(FOnClearFiltersEvent)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClearFiltersEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-981195"></a>

## Insights::FQuickFind::GetOnClearFiltersEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/QuickFind.h, строка 112 · function

```
FOnClearFiltersEvent & Insights::FQuickFind::GetOnClearFiltersEvent()
```

Границы Ctags · строки 112–112

```
112 Возвращает OnClearFiltersEvent
```

<a id="sym-981196"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/ThreadTrackEvent.cpp, строка 7 · function

```
INSIGHTS_IMPLEMENT_RTTI(FThreadTrackEvent)
```

Границы Ctags · строки 7–13

```
13 Пустое тело функции.
```

<a id="sym-981197"></a>

## FThreadTrackEvent::GetTimerIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/ThreadTrackEvent.cpp, строка 17 · function

```
uint32 FThreadTrackEvent::GetTimerIndex() const
```

AST · строки 17–20

```
19 Возвращает TimerIndex
```

<a id="sym-981198"></a>

## FThreadTrackEvent::SetTimerIndex

Source/Developer/TraceInsights/Private/Insights/ViewModels/ThreadTrackEvent.cpp, строка 24 · function

```
void FThreadTrackEvent::SetTimerIndex(uint32 InTimerIndex)
```

Выполняет присваивание TimerIndex из InTimerIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в TimerIndex значение InTimerIndex
```

<a id="sym-981199"></a>

## FThreadTrackEvent::GetTimerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/ThreadTrackEvent.cpp, строка 31 · function

```
uint32 FThreadTrackEvent::GetTimerId() const
```

AST · строки 31–34

```
33 Возвращает (uint32)GetType()
```

<a id="sym-981200"></a>

## FThreadTrackEvent::SetTimerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/ThreadTrackEvent.cpp, строка 38 · function

```
void FThreadTrackEvent::SetTimerId(uint32 InTimerId)
```

Передаёт управление SetType с аргументами InTimerId. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает SetType(InTimerId)
```

<a id="sym-981201"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEvent.cpp, строка 14 · function

```
ITimingEvent INSIGHTS_IMPLEMENT_RTTI(FTimingEvent)
```

Границы Ctags · строки 14–22

```
21 Возвращает (Id * 0x2c2c57ed) | 0xFF000000
```

<a id="sym-981202"></a>

## FTimingEvent::ComputeEventColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEvent.cpp, строка 26 · function

```
uint32 FTimingEvent::ComputeEventColor(const TCHAR * Str)
```

AST · строки 26–38

```
28 Объявляет — uint32 Color = 0;
30 Если (Str != nullptr && *Str != TEXT('<'))
32   Цикл — for (const TCHAR* c = Str; *c; ++c)
34     Записывает в Color значение (Color + *c) * 0x2c2c57ed
37 Возвращает Color | 0xFF000000
```

<a id="sym-981203"></a>

## FTimingEvent::ComputeEventColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEvent.cpp, строка 42 · function

```
uint32 FTimingEvent::ComputeEventColor(const TCHAR * Str,TConstArrayView<uint8> Metadata)
```

AST · строки 42–60

```
44 Объявляет — uint32 Color = 0;
46 Если (Str != nullptr && *Str != TEXT('<'))
48   Цикл — for (const TCHAR* c = Str; *c; ++c)
50     Записывает в Color значение (Color + *c) * 0x2c2c57ed
54 Цикл — for (int Index = 0; Index < Metadata.Num(); ++Index)
56   Записывает в Color значение (Color + Metadata[Index]) * 0x2c2c57ed
59 Возвращает Color | 0xFF000000
```

<a id="sym-981204"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEvent.cpp, строка 67 · function

```
ITimingEventFilter INSIGHTS_IMPLEMENT_RTTI(FTimingEventFilter)
```

Границы Ctags · строки 67–84

```
82 Возвращает (!bFilterByTrackTypeName || InTrack.IsKindOf(TrackTypeName)) && (!bFilterByTrackInstance || &InTrack == TrackInstance.Get())
```

<a id="sym-981205"></a>

## INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 21 · prototype

```
INSIGHTS_IMPLEMENT_RTTI(FTimingEventsTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-981206"></a>

## FTimingEventsTrack::FTimingEventsTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 27 · function

```
FTimingEventsTrack::FTimingEventsTrack()
```

AST · строки 27–34

```
28 Инициализирует — : FBaseTimingTrack() , NumLanes(0) , DrawState(MakeShared<FTimingEventsTrackDrawState>()) , FilteredDrawState(MakeShared<FTimingEventsTrackDrawState>())
33 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
```

<a id="sym-981207"></a>

## FTimingEventsTrack::FTimingEventsTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 38 · function

```
FTimingEventsTrack::FTimingEventsTrack(const FString & InName)
```

AST · строки 38–45

```
39 Инициализирует — : FBaseTimingTrack(InName) , NumLanes(0) , DrawState(MakeShared<FTimingEventsTrackDrawState>()) , FilteredDrawState(MakeShared<FTimingEventsTrackDrawState>())
44 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
```

<a id="sym-981208"></a>

## FTimingEventsTrack::~FTimingEventsTrack

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 49 · function

```
FTimingEventsTrack::~FTimingEventsTrack()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-981209"></a>

## FTimingEventsTrack::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 55 · function

```
void FTimingEventsTrack::Reset()
```

AST · строки 55–62

```
57 Вызывает FBaseTimingTrack::Reset()
59 Записывает в NumLanes значение 0
60 Вызывает DrawState->Reset()
61 Вызывает FilteredDrawState->Reset()
```

<a id="sym-981210"></a>

## FTimingEventsTrack::PreUpdate

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 66 · function

```
void FTimingEventsTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 66–161

```
68 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
70   Вызывает Track->PreUpdate(Context)
73 Если (IsDirty() || Context.GetViewport().IsHorizontalViewportDirty())
75   Вызывает ClearDirtyFlag()
77   Объявляет — int32 MaxDepth = -1;
80   Объявляет — FTimingEventsTrackDrawStateBuilder Builder(*DrawState, Context.GetViewport(), Context.GetGeometry().Scale);
82   Вызывает BuildDrawState(Builder, Context)
84   Вызывает Builder.Flush()
86   Записывает в MaxDepth значение FMath::Max(MaxDepth, Builder.GetMaxDepth())
87   Записывает в MaxDepth значение FMath::Max(MaxDepth, GetMaxDepth())
90   Объявляет — const TSharedPtr<ITimingEventFilter> EventFilter = Context.GetEventFilter();
91   Если ((EventFilter.IsValid() && EventFilter->FilterTrack(*this)) || HasCustomFilter())
93     Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
95     Объявляет — const bool bFastLastBuild = FilteredDrawStateInfo.LastBuildDuration < 0.005;
96     Объявляет — const bool bFilterPointerChanged = !FilteredDrawStateInfo.LastEventFilter.HasSameObject(EventFilter.Get());
97     Объявляет — const bool bFilterContentChanged = EventFilter.IsValid() ? FilteredDrawStateInfo.LastFilterChangeNumber != EventFilter->GetChangeNumber() : false;
99     Если (bFastLastBuild || bFilterPointerChanged || bFilterContentChanged)
101       Записывает в FilteredDrawStateInfo.LastEventFilter значение EventFilter
102       Записывает в FilteredDrawStateInfo.LastFilterChangeNumber значение EventFilter.IsValid() ? EventFilter->GetChangeNumber() : 0
103       Записывает в FilteredDrawStateInfo.ViewportStartTime значение Context.GetViewport().GetStartTime()
104       Записывает в FilteredDrawStateInfo.ViewportScaleX значение Context.GetViewport().GetScaleX()
105       Записывает в FilteredDrawStateInfo.Counter значение 0
107     Иначе
109       Если (FilteredDrawStateInfo.ViewportStartTime == Viewport.GetStartTime() && FilteredDrawStateInfo.ViewportScaleX == Viewport.GetScaleX())
112         Если (FilteredDrawStateInfo.Counter > 0)
114           Операция — FilteredDrawStateInfo.Counter--
117       Иначе
119         Записывает в FilteredDrawStateInfo.ViewportStartTime значение Context.GetViewport().GetStartTime()
120         Записывает в FilteredDrawStateInfo.ViewportScaleX значение Context.GetViewport().GetScaleX()
121         Записывает в FilteredDrawStateInfo.Counter значение 1
125     Если (FilteredDrawStateInfo.Counter == 0)
127       Объявляет — UE::Insights::FStopwatch Stopwatch;
128       Вызывает Stopwatch.Start()
130       Объявляет — FTimingEventsTrackDrawStateBuilder Builder(*FilteredDrawState, Context.GetViewport(), Context.GetGeometry().Scale);
131       Вызывает BuildFilteredDrawState(Builder, Context)
132       Вызывает Builder.Flush()
134       Вызывает Stopwatch.Stop()
135       Записывает в FilteredDrawStateInfo.LastBuildDuration значение Stopwatch.GetAccumulatedTime()
137     Иначе
139       Вызывает FilteredDrawState->Reset()
140       Записывает в FilteredDrawStateInfo.Opacity значение 0.0f
141       Вызывает SetDirtyFlag()
144   Иначе
146     Записывает в FilteredDrawStateInfo.LastBuildDuration значение 0.0
148     Если (FilteredDrawStateInfo.LastEventFilter.IsValid())
150       Вызывает FilteredDrawStateInfo.LastEventFilter.Reset()
151       Записывает в FilteredDrawStateInfo.LastFilterChangeNumber значение 0
152       Записывает в FilteredDrawStateInfo.Counter значение 0
153       Вызывает FilteredDrawState->Reset()
157   Вызывает SetNumLanes(MaxDepth + 1)
160 Вызывает UpdateTrackHeight(Context)
```

<a id="sym-981211"></a>

## FTimingEventsTrack::UpdateTrackHeight

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 165 · function

```
void FTimingEventsTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

AST · строки 165–208

```
167 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
169 Объявляет — const float CurrentTrackHeight = GetHeight();
170 Объявляет — float DesiredTrackHeight = 0.0f;
171 Если (IsChildTrack())
173   Записывает в DesiredTrackHeight значение Viewport.GetLayout().ComputeChildTrackHeight(NumLanes)
175 Иначе
177   Записывает в DesiredTrackHeight значение Viewport.GetLayout().ComputeTrackHeight(NumLanes)
180 Обновляет DesiredTrackHeight операцией += с GetChildTracksTopHeight(Viewport.GetLayout())
182 Если (CurrentTrackHeight < DesiredTrackHeight)
184   Объявляет — float NewTrackHeight;
185   Если (Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
187     Записывает в NewTrackHeight значение DesiredTrackHeight
189   Иначе
191     Записывает в NewTrackHeight значение FMath::CeilToFloat(CurrentTrackHeight * 0.9f + DesiredTrackHeight * 0.1f)
193   Вызывает SetHeight(NewTrackHeight)
195 Иначе
195   Если (CurrentTrackHeight > DesiredTrackHeight)
197     Объявляет — float NewTrackHeight;
198     Если (Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
200       Записывает в NewTrackHeight значение DesiredTrackHeight
202     Иначе
204       Записывает в NewTrackHeight значение FMath::FloorToFloat(CurrentTrackHeight * 0.9f + DesiredTrackHeight * 0.1f)
206     Вызывает SetHeight(NewTrackHeight)
```

<a id="sym-981212"></a>

## FTimingEventsTrack::PostUpdate

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 212 · function

```
void FTimingEventsTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 212–236

```
214 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
216   Вызывает Track->PostUpdate(Context)
219 Вызывает FBaseTimingTrack::PostUpdate(Context)
221 Объявляет — constexpr float HeaderWidth = 100.0f;
222 Объявляет — constexpr float HeaderHeight = 14.0f;
224 Объявляет — const float MouseY = static_cast<float>(Context.GetMousePosition().Y);
225 Если (MouseY >= GetPosY() && MouseY < GetPosY() + GetHeight())
227   Вызывает SetHoveredState(true)
229   Объявляет — const float MouseX = static_cast<float>(Context.GetMousePosition().X);
230   Вызывает SetHeaderHoveredState(MouseX < HeaderWidth && MouseY < GetPosY() + HeaderHeight)
232 Иначе
234   Вызывает SetHoveredState(false)
```

<a id="sym-981213"></a>

## FTimingEventsTrack::Draw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 240 · function

```
void FTimingEventsTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 240–253

```
242 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
244   Вызывает Track->Draw(Context)
247 Вызывает DrawEvents(Context, 1.0f)
249 Если (!IsChildTrack())
251   Вызывает DrawHeader(Context)
```

<a id="sym-981214"></a>

## FTimingEventsTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 257 · function

```
void FTimingEventsTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 257–263

```
259 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
261   Вызывает Track->PostDraw(Context)
```

<a id="sym-981215"></a>

## FTimingEventsTrack::DrawEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 267 · function

```
void FTimingEventsTrack::DrawEvents(const ITimingTrackDrawContext & Context,const float OffsetY) const
```

AST · строки 267–288

```
269 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
271 Если ((Context.GetEventFilter().IsValid() && Context.GetEventFilter()->FilterTrack(*this)) || HasCustomFilter())
273   Вызывает Helper.DrawFadedEvents(GetDrawState(), *this, OffsetY, 0.1f)
275   Если (UpdateFilteredDrawStateOpacity())
277     Вызывает Helper.DrawEvents(GetFilteredDrawState(), *this, OffsetY)
279   Иначе
281     Вызывает Helper.DrawFadedEvents(GetFilteredDrawState(), *this, OffsetY, GetFilteredDrawStateOpacity())
284 Иначе
286   Вызывает Helper.DrawEvents(GetDrawState(), *this, OffsetY)
```

<a id="sym-981216"></a>

## FTimingEventsTrack::DrawMarkers

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 292 · function

```
void FTimingEventsTrack::DrawMarkers(const ITimingTrackDrawContext & Context,float LineY,float LineH) const
```

AST · строки 292–305

```
294 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
296 Если (Context.GetEventFilter().IsValid())
298   Вызывает Helper.DrawMarkers(GetDrawState(), LineY, LineH, 0.2f)
299   Вызывает Helper.DrawMarkers(GetFilteredDrawState(), LineY, LineH, 0.75f * GetFilteredDrawStateOpacity())
301 Иначе
303   Вызывает Helper.DrawMarkers(GetDrawState(), LineY, LineH, 0.2f)
```

<a id="sym-981217"></a>

## FTimingEventsTrack::GetHeaderBackgroundLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 309 · function

```
int32 FTimingEventsTrack::GetHeaderBackgroundLayerId(const ITimingTrackDrawContext & Context) const
```

AST · строки 309–313

```
311 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
312 Возвращает Helper.GetHeaderBackgroundLayerId()
```

<a id="sym-981218"></a>

## FTimingEventsTrack::GetHeaderTextLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 317 · function

```
int32 FTimingEventsTrack::GetHeaderTextLayerId(const ITimingTrackDrawContext & Context) const
```

AST · строки 317–321

```
319 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
320 Возвращает Helper.GetHeaderTextLayerId()
```

<a id="sym-981219"></a>

## FTimingEventsTrack::DrawHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 325 · function

```
void FTimingEventsTrack::DrawHeader(const ITimingTrackDrawContext & Context) const
```

AST · строки 325–329

```
327 Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
328 Вызывает Helper.DrawTrackHeader(*this)
```

<a id="sym-981220"></a>

## FTimingEventsTrack::DrawEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 333 · function

```
void FTimingEventsTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

AST · строки 333–355

```
335 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
337   Если (InTimingEvent.CheckTrack(&Track.Get()))
339     Вызывает Track->DrawEvent(Context, InTimingEvent, InDrawMode)
340     Завершает вызов без значения
344 Если (InTimingEvent.CheckTrack(this) && InTimingEvent.Is<FTimingEvent>())
346   Объявляет — const FTimingEvent& TrackEvent = InTimingEvent.As<FTimingEvent>();
347   Объявляет — const FTimingViewLayout& Layout = Context.GetViewport().GetLayout();
348   Объявляет — float Y = TrackEvent.GetTrack()->GetPosY();
349   Обновляет Y операцией += с GetChildTracksTopHeight(Layout)
350   Обновляет Y операцией += с Layout.GetLaneY(TrackEvent.GetDepth())
352   Объявляет — const FTimingViewDrawHelper& Helper = *static_cast<const FTimingViewDrawHelper*>(&Context.GetHelper());
353   Вызывает Helper.DrawTimingEventHighlight(TrackEvent.GetStartTime(), TrackEvent.GetEndTime(), Y, InDrawMode)
```

<a id="sym-981221"></a>

## FTimingEventsTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 359 · function

```
const TSharedPtr<const ITimingEvent> FTimingEventsTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 359–392

```
361 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
363 Объявляет — float TopLaneY = GetPosY() + Layout.TimelineDY;
364 Объявляет — float TrackLanesHeight = GetHeight();
366 Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
368   Объявляет — float HeaderDY = InPosY - Track->GetPosY();
369   Объявляет — float TrackHeightWithPadding = Track->GetHeight() + Layout.ChildTimelineDY;
370   Если (HeaderDY >= 0.0f && HeaderDY < TrackHeightWithPadding)
372     Возвращает Track->GetEvent(InPosX, InPosY, Viewport)
375   Обновляет TopLaneY операцией += с TrackHeightWithPadding
376   Обновляет TrackLanesHeight операцией -= с TrackHeightWithPadding
379 Объявляет — const float DY = InPosY - TopLaneY;
382 Если (DY >= 0 && DY < TrackLanesHeight)
384   Объявляет — const int32 Depth = static_cast<int32>(DY / (Layout.EventH + Layout.EventDY));
385   Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
386   Объявляет — const double TimeAtPosX = Viewport.SlateUnitsToTime(InPosX);
388   Возвращает GetEvent(TimeAtPosX, SecondsPerPixel, Depth)
391 Возвращает nullptr
```

<a id="sym-981222"></a>

## FTimingEventsTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 396 · function

```
const TSharedPtr<const ITimingEvent> FTimingEventsTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

AST · строки 396–423

```
398 Объявляет — const double StartTime0 = InTime;
399 Объявляет — const double EndTime0 = InTime;
401 Объявляет — auto EventFilter = [Depth](double, double, uint32 EventDepth) { return EventDepth == Depth; };
406 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = SearchEvent(FTimingEventSearchParameters(InTime, InTime, ETimingEventSearchFlags::StopAtFirstMatch, EventFilter));
408 Если (!FoundEvent.IsValid())
410   Объявляет — const double StartTime = InTime;
411   Объявляет — const double EndTime = InTime + SecondsPerPixel;
412   Записывает в FoundEvent значение SearchEvent(FTimingEventSearchParameters(StartTime, EndTime, ETimingEventSearchFlags::StopAtFirstMatch, EventFilter))
415 Если (!FoundEvent.IsValid())
417   Объявляет — const double StartTime = InTime - SecondsPerPixel;
418   Объявляет — const double EndTime = InTime + 2.0 * SecondsPerPixel;
419   Записывает в FoundEvent значение SearchEvent(FTimingEventSearchParameters(StartTime, EndTime, ETimingEventSearchFlags::StopAtFirstMatch, EventFilter))
422 Возвращает FoundEvent
```

<a id="sym-981223"></a>

## FTimingEventsTrack::GetEvent::__anon098bd9340102

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 402 · function

```
FTimingEventsTrack::GetEvent::__anon098bd9340102(double, double, uint32 EventDepth)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [Depth]
403 Возвращает EventDepth == Depth
```

<a id="sym-981224"></a>

## FTimingEventsTrack::GetFilterByEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 427 · function

```
TSharedPtr<ITimingEventFilter> FTimingEventsTrack::GetFilterByEvent(const TSharedPtr<const ITimingEvent> InTimingEvent) const
```

AST · строки 427–438

```
429 Если (InTimingEvent.IsValid() && InTimingEvent->Is<FTimingEvent>())
431   Объявляет — const FTimingEvent& Event = InTimingEvent->As<FTimingEvent>();
432   Объявляет — TSharedRef<FTimingEventFilter> EventFilterRef = MakeShared<FTimingEventFilterByEventType>(Event.GetType());
433   Вызывает EventFilterRef->SetFilterByTrackTypeName(true)
434   Вызывает EventFilterRef->SetTrackTypeName(GetTypeName())
435   Возвращает EventFilterRef
437 Возвращает nullptr
```

<a id="sym-981225"></a>

## FTimingEventsTrack::DrawSelectedEventInfo

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 442 · function

```
void FTimingEventsTrack::DrawSelectedEventInfo(const FString & InText,const FTimingTrackViewport & Viewport,const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

AST · строки 442–460

```
444 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
445 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
446 Объявляет — const FVector2D Size = FontMeasureService->Measure(InText, Font, FontScale) / FontScale;
447 Объявляет — const float W = static_cast<float>(Size.X);
448 Объявляет — const float H = static_cast<float>(Size.Y);
449 Объявляет — const float X = Viewport.GetWidth() - W - 23.0f;
450 Объявляет — const float Y = Viewport.GetPosY() + Viewport.GetHeight() - H - 18.0f;
452 Объявляет — const FLinearColor BackgroundColor(0.05f, 0.05f, 0.05f, 1.0f);
453 Объявляет — const FLinearColor TextColor(0.7f, 0.7f, 0.7f, 1.0f);
455 Вызывает DrawContext.DrawBox(X - 8.0f, Y - 2.0f, W + 16.0f, H + 4.0f, WhiteBrush, BackgroundColor)
456 Операция — DrawContext.LayerId++
458 Вызывает DrawContext.DrawText(X, Y, InText, Font, TextColor)
459 Операция — DrawContext.LayerId++
```

<a id="sym-981226"></a>

## FTimingEventsTrack::DrawSelectedEventInfoEx

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingEventsTrack.cpp, строка 464 · function

```
void FTimingEventsTrack::DrawSelectedEventInfoEx(const FString & InText,const FString & InLeftText,const FString & InTopText,const FTimingTrackViewport & Viewport,const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

AST · строки 464–504

```
466 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
467 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
469 Объявляет — const FLinearColor BackgroundColor(0.05f, 0.05f, 0.05f, 1.0f);
470 Объявляет — const FLinearColor TextColor(0.7f, 0.7f, 0.7f, 1.0f);
471 Объявляет — const FLinearColor LeftTextColor(0.9f, 0.9f, 0.5f, 1.0f);
472 Объявляет — const FLinearColor TopTextColor(0.3f, 0.3f, 0.3f, 1.0f);
474 Объявляет — const FVector2D Size = FontMeasureService->Measure(InText, Font, FontScale) / FontScale;
475 Объявляет — const float W = static_cast<float>(Size.X);
476 Объявляет — const float H = static_cast<float>(Size.Y);
477 Объявляет — const float X = Viewport.GetWidth() - W - 23.0f;
478 Объявляет — const float Y = Viewport.GetPosY() + Viewport.GetHeight() - H - 18.0f;
479 Вызывает DrawContext.DrawBox(DrawContext.LayerId, X - 8.0f, Y - 2.0f, W + 16.0f, H + 4.0f, WhiteBrush, BackgroundColor)
480 Вызывает DrawContext.DrawText(DrawContext.LayerId + 1, X, Y, InText, Font, TextColor)
482 Если (InLeftText.Len() > 0)
484   Объявляет — const FVector2D Size2 = FontMeasureService->Measure(InLeftText, Font, FontScale) / FontScale;
485   Объявляет — const float W2 = static_cast<float>(Size2.X);
486   Объявляет — const float H2 = static_cast<float>(Size2.Y);
487   Объявляет — const float X2 = X - W2 - 4.0f;
488   Объявляет — const float Y2 = Y;
489   Вызывает DrawContext.DrawBox(DrawContext.LayerId, X2 - 8.0f, Y2 - 2.0f, W2 + 16.0f, H2 + 4.0f, WhiteBrush, BackgroundColor)
490   Вызывает DrawContext.DrawText(DrawContext.LayerId + 1, X2, Y2, InLeftText, Font, LeftTextColor)
492 Если (InTopText.Len() > 0)
494   Объявляет — const FVector2D Size2 = FontMeasureService->Measure(InTopText, Font, FontScale) / FontScale;
495   Объявляет — const float W2 = static_cast<float>(Size2.X);
496   Объявляет — const float H2 = static_cast<float>(Size2.Y);
497   Объявляет — const float X2 = Viewport.GetWidth() - W2 - 23.0f;
498   Объявляет — const float Y2 = Y - H2 - 4.0f;
499   Вызывает DrawContext.DrawBox(DrawContext.LayerId, X2 - 8.0f, Y2 - 2.0f, W2 + 16.0f, H2 + 4.0f, WhiteBrush, BackgroundColor)
500   Вызывает DrawContext.DrawText(DrawContext.LayerId + 1, X2, Y2, InTopText, Font, TopTextColor)
503 Обновляет DrawContext.LayerId операцией += с 2
```

<a id="sym-981227"></a>

## FTimingTrackViewport::UpdateSize

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 11 · function

```
bool FTimingTrackViewport::UpdateSize(const float InWidth,const float InHeight)
```

AST · строки 11–28

```
13 Объявляет — bool bSizeChanged = false;
14 Если (Width != InWidth)
16   Записывает в Width значение InWidth
17   Записывает в EndTime значение SlateUnitsToTime(Width)
18   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::HSizeChanged)
19   Записывает в bSizeChanged значение true
21 Если (Height != InHeight)
23   Записывает в Height значение InHeight
24   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::VSizeChanged)
25   Записывает в bSizeChanged значение true
27 Возвращает bSizeChanged
```

<a id="sym-981228"></a>

## FTimingTrackViewport::ScrollAtTime

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 32 · function

```
bool FTimingTrackViewport::ScrollAtTime(const double Time)
```

AST · строки 32–43

```
34 Объявляет — const double NewStartTime = AlignTimeToPixel(Time);
35 Если (NewStartTime != StartTime)
37   Записывает в StartTime значение NewStartTime
38   Записывает в EndTime значение SlateUnitsToTime(Width)
39   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::HPositionChanged)
40   Возвращает true
42 Возвращает false
```

<a id="sym-981229"></a>

## FTimingTrackViewport::CenterOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 47 · function

```
bool FTimingTrackViewport::CenterOnTimeInterval(const double Time,const double Duration)
```

AST · строки 47–56

```
49 Объявляет — double NewStartTime = Time;
50 Объявляет — const double ViewportDuration = static_cast<double>(Width) / ScaleX;
51 Если (Duration < ViewportDuration)
53   Обновляет NewStartTime операцией -= с (ViewportDuration - Duration) / 2.0
55 Возвращает ScrollAtTime(NewStartTime)
```

<a id="sym-981230"></a>

## FTimingTrackViewport::ZoomOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 60 · function

```
bool FTimingTrackViewport::ZoomOnTimeInterval(const double Time,const double Duration)
```

AST · строки 60–79

```
62 Объявляет — const double NewScaleX = FMath::Clamp(static_cast<double>(Width) / Duration, MinScaleX, MaxScaleX);
63 Объявляет — double NewStartTime = Time;
64 Объявляет — const double NewViewportDuration = static_cast<double>(Width) / NewScaleX;
65 Если (Duration < NewViewportDuration)
67   Обновляет NewStartTime операцией -= с (NewViewportDuration - Duration) / 2
69 Записывает в NewStartTime значение AlignTimeToPixel(NewStartTime, NewScaleX)
70 Если (NewStartTime != StartTime || NewScaleX != ScaleX)
72   Записывает в StartTime значение NewStartTime
73   Записывает в ScaleX значение NewScaleX
74   Записывает в EndTime значение SlateUnitsToTime(Width)
75   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::HPositionChanged | ETimingTrackViewportDirtyFlags::HScaleChanged)
76   Возвращает true
78 Возвращает false
```

<a id="sym-981231"></a>

## FTimingTrackViewport::RelativeZoomWithFixedX

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 83 · function

```
bool FTimingTrackViewport::RelativeZoomWithFixedX(const float Delta,const float X)
```

AST · строки 83–98

```
85 Объявляет — constexpr double ZoomStep = 0.25;
86 Объявляет — double NewScaleX;
88 Если (Delta > 0)
90   Записывает в NewScaleX значение ScaleX * FMath::Pow(1.0 + ZoomStep, static_cast<double>(Delta))
92 Иначе
94   Записывает в NewScaleX значение ScaleX * FMath::Pow(1.0 / (1.0 + ZoomStep), static_cast<double>(-Delta))
97 Возвращает ZoomWithFixedX(NewScaleX, X)
```

<a id="sym-981232"></a>

## FTimingTrackViewport::ZoomWithFixedX

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 102 · function

```
bool FTimingTrackViewport::ZoomWithFixedX(const double NewScaleX,const float X)
```

AST · строки 102–118

```
104 Объявляет — const double LocalNewScaleX = FMath::Clamp(NewScaleX, MinScaleX, MaxScaleX);
105 Если (LocalNewScaleX != ScaleX)
111   Обновляет StartTime операцией += с static_cast<double>(X) * (1.0 / ScaleX - 1.0 / LocalNewScaleX)
112   Записывает в ScaleX значение LocalNewScaleX
113   Записывает в EndTime значение SlateUnitsToTime(Width)
114   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::HPositionChanged | ETimingTrackViewportDirtyFlags::HScaleChanged)
115   Возвращает true
117 Возвращает false
```

<a id="sym-981233"></a>

## FTimingTrackViewport::SetScaleX

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 122 · function

```
bool FTimingTrackViewport::SetScaleX(const double NewScaleX)
```

AST · строки 122–132

```
124 Объявляет — const double LocalNewScaleX = FMath::Clamp(NewScaleX, MinScaleX, MaxScaleX);
125 Если (LocalNewScaleX != ScaleX)
127   Записывает в ScaleX значение LocalNewScaleX
128   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::HScaleChanged)
129   Возвращает true
131 Возвращает false
```

<a id="sym-981234"></a>

## FTimingTrackViewport::RestrictEndTime

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 136 · function

```
double FTimingTrackViewport::RestrictEndTime(const double InEndTime) const
```

AST · строки 136–146

```
138 Если (InEndTime == DBL_MAX || InEndTime == std::numeric_limits<double>::infinity())
140   Возвращает MaxValidTime
142 Иначе
144   Возвращает InEndTime
```

<a id="sym-981235"></a>

## FTimingTrackViewport::RestrictDuration

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 150 · function

```
double FTimingTrackViewport::RestrictDuration(const double InStartTime,const double InEndTime) const
```

AST · строки 150–160

```
152 Если (InEndTime == DBL_MAX || InEndTime == std::numeric_limits<double>::infinity())
154   Возвращает MaxValidTime - InStartTime
156 Иначе
158   Возвращает InEndTime - InStartTime
```

<a id="sym-981236"></a>

## FTimingTrackViewport::GetHorizontalScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 164 · function

```
void FTimingTrackViewport::GetHorizontalScrollLimits(double & OutMinT,double & OutMaxT)
```

AST · строки 164–177

```
166 Объявляет — const double ViewportDuration = static_cast<double>(Width) / ScaleX;
167 Если (MaxValidTime < ViewportDuration)
169   Записывает в OutMinT значение MaxValidTime - ViewportDuration
170   Записывает в OutMaxT значение MinValidTime
172 Иначе
174   Записывает в OutMinT значение MinValidTime - 0.25 * ViewportDuration
175   Записывает в OutMaxT значение MaxValidTime - 0.75 * ViewportDuration
```

<a id="sym-981237"></a>

## FTimingTrackViewport::EnforceHorizontalScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 181 · function

```
bool FTimingTrackViewport::EnforceHorizontalScrollLimits(const double U)
```

AST · строки 181–209

```
183 Объявляет — double MinT, MaxT;
184 Вызывает GetHorizontalScrollLimits(MinT, MaxT)
186 Объявляет — double NewStartTime = StartTime;
187 Если (NewStartTime < MinT)
189   Записывает в NewStartTime значение (1.0 - U) * NewStartTime + U * MinT
190   Если (FMath::IsNearlyEqual(NewStartTime, MinT, 1.0 / ScaleX))
192     Записывает в NewStartTime значение MinT
195 Иначе
195   Если (NewStartTime > MaxT)
197     Записывает в NewStartTime значение (1.0 - U) * NewStartTime + U * MaxT
198     Если (FMath::IsNearlyEqual(NewStartTime, MaxT, 1.0 / ScaleX))
200       Записывает в NewStartTime значение MaxT
202     Если (NewStartTime < MinT)
204       Записывает в NewStartTime значение MinT
208 Возвращает ScrollAtTime(NewStartTime)
```

<a id="sym-981238"></a>

## FTimingTrackViewport::UpdateLayout

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 213 · function

```
void FTimingTrackViewport::UpdateLayout()
```

AST · строки 213–219

```
215 Если (Layout.Update())
217   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::VLayoutChanged)
```

<a id="sym-981239"></a>

## FTimingTrackViewport::OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 223 · function

```
bool FTimingTrackViewport::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 223–240

```
225 Объявляет — const double S = 1.0 / (MaxValidTime - MinValidTime);
226 Объявляет — const double Page = EndTime - StartTime;
227 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(static_cast<float>(Page * S), 0.0f, 1.0f);
228 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
230 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
232 Объявляет — const double NewStartTime = MinValidTime + static_cast<double>(OffsetFraction) * (MaxValidTime - MinValidTime);
233 Если (NewStartTime != StartTime)
235   Вызывает ScrollAtTime(NewStartTime)
236   Возвращает true
239 Возвращает false
```

<a id="sym-981240"></a>

## FTimingTrackViewport::UpdateScrollBar

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 244 · function

```
void FTimingTrackViewport::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 244–253

```
246 Объявляет — const double S = 1.0 / (MaxValidTime - MinValidTime);
247 Объявляет — const double Page = EndTime - StartTime;
248 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(static_cast<float>(Page * S), 0.0f, 1.0f);
249 Объявляет — const float ScrollOffset = static_cast<float>((StartTime - MinValidTime) * S);
250 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
252 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-981241"></a>

## FTimingTrackViewport::OnUserScrolledY

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 257 · function

```
bool FTimingTrackViewport::OnUserScrolledY(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 257–275

```
259 Объявляет — const float S = 1.0f / ScrollHeight;
260 Объявляет — const float Page = Height - TopOffset - BottomOffset;
261 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(static_cast<float>(Page * S), 0.0f, 1.0f);
262 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
264 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
266 Объявляет — const float NewScrollPosY = OffsetFraction * ScrollHeight;
267 Если (NewScrollPosY != ScrollPosY)
269   Записывает в ScrollPosY значение NewScrollPosY
270   Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::VPositionChanged)
271   Возвращает true
274 Возвращает false
```

<a id="sym-981242"></a>

## FTimingTrackViewport::UpdateScrollBarY

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingTrackViewport.cpp, строка 279 · function

```
void FTimingTrackViewport::UpdateScrollBarY(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 279–288

```
281 Объявляет — const float S = 1.0f / ScrollHeight;
282 Объявляет — const float Page = Height - TopOffset - BottomOffset;
283 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Page * S, 0.0f, 1.0f);
284 Объявляет — const float ScrollOffset = ScrollPosY * S;
285 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
287 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-981243"></a>

## FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 28 · function

```
FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder(FTimingEventsTrackDrawState & InState,const FTimingTrackViewport & InViewport,float InFontScale)
```

AST · строки 28–38

```
29 Инициализирует — : DrawState(InState) , Viewport(InViewport) , MaxDepth(-1) , LastEventX2() , LastBox() , EventFont(FAppStyle::Get().GetFontStyle("SmallFont")) , FontScale(InFontScale)
37 Вызывает DrawState.Reset()
```

<a id="sym-981244"></a>

## FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 42 · function

```
void FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(FString & InOutEventName,const double InDuration)
```

AST · строки 42–47

```
44 Обновляет InOutEventName операцией += с TEXT(" (")
45 Обновляет InOutEventName операцией += с UE::Insights::FormatTimeAuto(InDuration)
46 Обновляет InOutEventName операцией += с TEXT(")")
```

<a id="sym-981245"></a>

## FTimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 51 · function

```
void FTimingEventsTrackDrawStateBuilder::AddEvent(double EventStartTime,double EventEndTime,uint32 EventDepth,const TCHAR * EventName,uint64 EventType,uint32 EventColor)
```

AST · строки 51–73

```
53 Если (EventColor == 0)
56   Записывает в EventColor значение FTimingEvent::ComputeEventColor(EventName)
59 Вызывает AddEvent(EventStartTime, EventEndTime, EventDepth, EventColor, [EventName, EventType, EventStartTime, EventEndTime](float Width) { //FString Name = FString::Printf(TEXT("%s [%llu]"), EventName, EventType); FString Name = EventName; const float MinWidth = static_cast<float>(Name.Len()) * 4.0f + 32.0f; if (Width > MinWidth) { AppendDurationToEventName(Name, EventEndTime - EventStartTime); } return Name; })
```

<a id="sym-981246"></a>

## FTimingEventsTrackDrawStateBuilder::AddEvent::__anon29d40cd30102

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 61 · function

```
FTimingEventsTrackDrawStateBuilder::AddEvent::__anon29d40cd30102(float Width)
```

Лямбда AST · строки 61–72

```
60 Захват лямбды — [EventName, EventType, EventStartTime, EventEndTime]
63 Объявляет — FString Name = EventName;
65 Объявляет — const float MinWidth = static_cast<float>(Name.Len()) * 4.0f + 32.0f;
66 Если (Width > MinWidth)
68   Вызывает AppendDurationToEventName(Name, EventEndTime - EventStartTime)
71 Возвращает Name
```

<a id="sym-981247"></a>

## FTimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 77 · function

```
void FTimingEventsTrackDrawStateBuilder::AddEvent(double EventStartTime,double EventEndTime,uint32 EventDepth,uint32 EventColor,GetEventNameCallback GetEventNameCallback)
```

AST · строки 77–238

```
79 Операция — DrawState.NumEvents++
81 Объявляет — float EventX1 = Viewport.TimeToSlateUnitsRounded(EventStartTime);
82 Если (EventX1 > Viewport.GetWidth())
84   Завершает вызов без значения
87 Объявляет — const double RestrictedEndTime = Viewport.RestrictEndTime(EventEndTime);
88 Объявляет — float EventX2 = Viewport.TimeToSlateUnitsRounded(RestrictedEndTime);
89 Если (EventX2 < 0)
91   Завершает вызов без значения
95 Если (EventX1 == EventX2)
97   Записывает в EventX2 значение EventX1 + 1.0f
100 Объявляет — const int32 Depth = static_cast<int32>(EventDepth);
101 Если (Depth > MaxDepth)
103   Записывает в MaxDepth значение Depth
107 Если (LastBox.Num() <= Depth)
109   Вызывает LastBox.AddDefaulted(Depth + 1 - LastBox.Num())
113 Цикл с условием — while (LastEventX2.Num() <= Depth)
115   Вызывает LastEventX2.Add(-1.0f)
120 Объявляет — const float MinX = -2.0f;
121 Если (EventX1 < MinX)
123   Записывает в EventX1 значение MinX
127 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
128 Если (EventX2 > MaxX)
130   Записывает в EventX2 значение MaxX
133 Объявляет — const float EventW = EventX2 - EventX1;
136 Если (EventW == 1.0f && EventX1 == LastEventX2[Depth] - 1.0f)
139   Завершает вызов без значения
145 Объявляет — FLinearColor EventColorFill;
146 Записывает в EventColorFill.R значение ((EventColor >> 16) & 0xFF) / 255.0f
147 Записывает в EventColorFill.G значение ((EventColor >> 8) & 0xFF) / 255.0f
148 Записывает в EventColorFill.B значение ((EventColor ) & 0xFF) / 255.0f
149 Записывает в EventColorFill.A значение ((EventColor >> 24) & 0xFF) / 255.0f
152 Объявляет — constexpr float BorderColorFactor = 1.25f;
157 Записывает в LastEventX2[Depth] значение EventX2
159 Если (EventW > 2.0f)
161   Объявляет — FBoxData& Box = LastBox[Depth];
162   Если (Box.X1 < Box.X2)
164     Вызывает FlushBox(Box, Depth)
165     Вызывает Box.Reset()
169   Вызывает DrawState.InsideBoxes.AddUninitialized()
170   Объявляет — FTimingEventsTrackDrawState::FBoxPrimitive& InsideBox = DrawState.InsideBoxes.Last();
171   Записывает в InsideBox.Depth значение Depth
172   Записывает в InsideBox.X значение EventX1 + 1.0f
173   Записывает в InsideBox.W значение EventW - 2.0f
174   Записывает в InsideBox.Color значение EventColorFill
177   Вызывает DrawState.Borders.AddUninitialized()
178   Объявляет — FTimingEventsTrackDrawState::FBoxPrimitive& BorderBox = DrawState.Borders.Last();
179   Записывает в BorderBox.Depth значение Depth
180   Записывает в BorderBox.X значение EventX1
181   Записывает в BorderBox.W значение EventW
182   Записывает в BorderBox.Color значение FLinearColor(EventColorFill.R * BorderColorFactor, EventColorFill.G * BorderColorFactor, EventColorFill.B * BorderColorFactor, EventColorFill.A)
184 Иначе
186   Объявляет — FBoxData& Box = LastBox[Depth];
190   Если (EventColor == Box.Color && // same color EventX1 <= Box.X2)
194     Записывает в Box.X2 значение EventX2
195     Операция — DrawState.NumMergedBoxes++
197   Иначе
200     Если (Box.X1 < Box.X2)
202       Вызывает FlushBox(Box, Depth)
206     Записывает в Box.X1 значение EventX1
207     Записывает в Box.X2 значение EventX2
208     Записывает в Box.Color значение EventColor
209     Записывает в Box.LinearColor значение FLinearColor(EventColorFill.R * BorderColorFactor, EventColorFill.G * BorderColorFactor, EventColorFill.B * BorderColorFactor, EventColorFill.A)
214 Если (EventW > 8.0f)
216   Объявляет — const FString Name = GetEventNameCallback(EventW);
218   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
219   Объявляет — const int32 HorizontalOffset = FMath::RoundToInt((EventW - 2.0f) * FontScale);
220   Объявляет — const int32 LastWholeCharacterIndex = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(Name, EventFont, HorizontalOffset, FontScale);
222   Если (LastWholeCharacterIndex >= 0)
227     Объявляет — const bool bIsDarkColor = (EventColorFill.GetLuminance() < 0.4f);
229     Вызывает DrawState.Texts.AddDefaulted()
230     Объявляет — FTimingEventsTrackDrawState::FTextPrimitive& DrawText = DrawState.Texts.Last();
231     Записывает в DrawText.Depth значение Depth
232     Записывает в DrawText.X значение EventX1 + 2.0f
233     Записывает в DrawText.Text значение Name.Left(LastWholeCharacterIndex + 1)
234     Записывает в DrawText.bWhite значение bIsDarkColor
235     Записывает в DrawText.Color значение FLinearColor(EventColorFill.R * BorderColorFactor, EventColorFill.G * BorderColorFactor, EventColorFill.B * BorderColorFactor, EventColorFill.A)
```

<a id="sym-981248"></a>

## FTimingEventsTrackDrawStateBuilder::FlushBox

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 242 · function

```
void FTimingEventsTrackDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

AST · строки 242–250

```
244 Вызывает DrawState.Boxes.AddUninitialized()
245 Объявляет — FTimingEventsTrackDrawState::FBoxPrimitive& DrawBox = DrawState.Boxes.Last();
246 Записывает в DrawBox.Depth значение Depth
247 Записывает в DrawBox.X значение Box.X1
248 Записывает в DrawBox.W значение Box.X2 - Box.X1
249 Записывает в DrawBox.Color значение Box.LinearColor
```

<a id="sym-981249"></a>

## FTimingEventsTrackDrawStateBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 254 · function

```
void FTimingEventsTrackDrawStateBuilder::Flush()
```

AST · строки 254–265

```
257 Цикл — for (int32 Depth = 0; Depth <= MaxDepth; ++Depth)
259   Объявляет — const FBoxData& Box = LastBox[Depth];
260   Если (Box.X1 < Box.X2)
262     Вызывает FlushBox(Box, Depth)
```

<a id="sym-981250"></a>

## FTimingViewDrawHelper::FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 271 · function

```
FTimingViewDrawHelper::FTimingViewDrawHelper(const UE::Insights::FDrawContext & InDrawContext,const FTimingTrackViewport & InViewport)
```

AST · строки 271–291

```
272 Инициализирует — : DrawContext(InDrawContext) , Viewport(InViewport) , WhiteBrush(FInsightsStyle::Get().GetBrush("WhiteBrush")) , EventBorderBrush(FInsightsStyle::Get().GetBrush("EventBorder")) , HoveredEventBorderBrush(FInsightsStyle::Get().GetBrush("HoveredEventBorder")) , SelectedEventBorderBrush(FInsightsStyle::Get().GetBrush("SelectedEventBorder")) , BackgroundAreaBrush(WhiteBrush) , ValidAreaColor(0.07f, 0.07f, 0.07f, 1.0f) , InvalidAreaColor(0.1f, 0.07f, 0.07f, 1.0f) , EdgeColor(0.05f, 0.05f, 0.05f, 1.0f) , EventFont(FAppStyle::Get().GetFontStyle("SmallFont")) , ValidAreaX(0.0f) , ValidAreaW(0.0f) , NumEvents(0) , NumMergedBoxes(0) , NumDrawBoxes(0) , NumDrawBorders(0) , NumDrawTexts(0)
290 Пустое тело функции.
```

<a id="sym-981251"></a>

## FTimingViewDrawHelper::FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 296 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTimingViewDrawHelper::FTimingViewDrawHelper(const::FDrawContext & InDrawContext,const FTimingTrackViewport & InViewport)
```

AST · строки 296–299

```
297 Инициализирует — : FTimingViewDrawHelper((const UE::Insights::FDrawContext&)InDrawContext, InViewport)
298 Пустое тело функции.
```

<a id="sym-981252"></a>

## FTimingViewDrawHelper::~FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 304 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTimingViewDrawHelper::~FTimingViewDrawHelper()
```

AST · строки 304–306

```
305 Пустое тело функции.
```

<a id="sym-981253"></a>

## FTimingViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 310 · function

```
void FTimingViewDrawHelper::DrawBackground() const
```

AST · строки 310–315

```
312 Объявляет — const float Y = Viewport.GetPosY();
313 Объявляет — const float H = FMath::CeilToFloat(Viewport.GetHeight());
314 Вызывает FDrawHelpers::DrawBackground(DrawContext, BackgroundAreaBrush, Viewport, Y, H, ValidAreaX, ValidAreaW)
```

<a id="sym-981254"></a>

## FTimingViewDrawHelper::DrawEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 319 · function

```
void FTimingViewDrawHelper::DrawEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY) const
```

AST · строки 319–400

```
321 Объявляет — const float TrackH = Track.GetHeight();
322 Если (TrackH > 0.0f)
324   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
326   Обновляет NumEvents операцией += с DrawState.GetNumEvents()
327   Обновляет NumMergedBoxes операцией += с DrawState.GetNumMergedBoxes()
329   Объявляет — float TopLaneY = Track.GetPosY();
330   Обновляет TopLaneY операцией += с OffsetY + Layout.TimelineDY
331   Обновляет TopLaneY операцией += с Track.GetChildTracksTopHeight(Layout)
336   Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
337   Объявляет — const float EventFillH = Layout.EventH;
338   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
340     Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth);
341     Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, EventFillH, WhiteBrush, Box.Color)
343   Обновляет NumDrawBoxes операцией += с DrawState.Boxes.Num()
347   Если (Layout.EventH > 2.0f)
349     Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
350     Объявляет — const float EventFillH = Layout.EventH - 2.0f;
351     Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
353       Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth) + 1.0f;
354       Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, EventFillH, WhiteBrush, Box.Color)
356     Обновляет NumDrawBoxes операцией += с DrawState.InsideBoxes.Num()
362   Объявляет — const int32 EventBorderLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventBorder);
363   Объявляет — const float EventBorderH = Layout.EventH;
364   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
366     Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth);
367     Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
368       Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, EventBorderH, EventBorderBrush, Box.Color)
369       Ветка препроцессора — #else
370         Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, EventBorderH, WhiteBrush, Box.Color)
373   Обновляет NumDrawBorders операцией += с DrawState.Borders.Num()
377   Объявляет — constexpr float TextMinEventH = 7.0f;
378   Если (Layout.EventH > TextMinEventH)
380     Объявляет — float TextOpacity = 1.0f;
381     Если (Layout.EventH < FTimingViewLayout::NormalLayoutEventH)
383       Записывает в TextOpacity значение (Layout.EventH - TextMinEventH + 1.0f) / (FTimingViewLayout::NormalLayoutEventH - TextMinEventH + 1.0f)
385     Объявляет — const FLinearColor WhiteColor(1.0f, 1.0f, 1.0f, TextOpacity);
386     Объявляет — const FLinearColor BlackColor(0.0f, 0.0f, 0.0f, TextOpacity);
388     Объявляет — const float TextY0 = TopLaneY + 1.0f - (FTimingViewLayout::NormalLayoutEventH - Layout.EventH) / 2.0f;
389     Объявляет — const float TextDY = Layout.EventH + Layout.EventDY;
391     Объявляет — const int32 EventTextLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventText);
392     Перебор — for (const FTimingEventsTrackDrawState::FTextPrimitive& Text : DrawState.Texts)
394       Объявляет — const float Y = TextY0 + TextDY * static_cast<float>(Text.Depth);
395       Вызывает DrawContext.DrawText(EventTextLayerId, Text.X, Y, Text.Text, EventFont, Text.bWhite ? WhiteColor : BlackColor)
397     Обновляет NumDrawTexts операцией += с DrawState.Texts.Num()
```

<a id="sym-981255"></a>

## FTimingViewDrawHelper::DrawFadedEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 404 · function

```
void FTimingViewDrawHelper::DrawFadedEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY,const float Opacity) const
```

AST · строки 404–486

```
406 Объявляет — const float TrackH = Track.GetHeight();
407 Если (TrackH > 0.0f)
409   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
411   Обновляет NumEvents операцией += с DrawState.GetNumEvents()
412   Обновляет NumMergedBoxes операцией += с DrawState.GetNumMergedBoxes()
414   Объявляет — float TopLaneY = Track.GetPosY();
415   Обновляет TopLaneY операцией += с OffsetY + Layout.TimelineDY
416   Обновляет TopLaneY операцией += с Track.GetChildTracksTopHeight(Layout)
421   Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
422   Объявляет — const float EventFillH = Layout.EventH;
423   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
425     Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth);
426     Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, EventFillH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
428   Обновляет NumDrawBoxes операцией += с DrawState.Boxes.Num()
432   Если (Layout.EventH > 2.0f)
434     Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
435     Объявляет — const float EventFillH = Layout.EventH - 2.0f;
436     Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
438       Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth) + 1.0f;
439       Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, EventFillH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
441     Обновляет NumDrawBoxes операцией += с DrawState.InsideBoxes.Num()
447   Объявляет — const int32 EventBorderLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventBorder);
448   Объявляет — const float EventBorderH = Layout.EventH;
449   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
451     Объявляет — const float Y = TopLaneY + (Layout.EventH + Layout.EventDY) * static_cast<float>(Box.Depth);
452     Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
453       Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, EventBorderH, EventBorderBrush, Box.Color.CopyWithNewOpacity(Opacity))
454       Ветка препроцессора — #else
455         Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 0.0f, Box.Color.CopyWithNewOpacity(Opacity), 1.0f);
456         Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, EventBorderH, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
459   Обновляет NumDrawBorders операцией += с DrawState.Borders.Num()
463   Объявляет — constexpr float TextMinEventH = 7.0f;
464   Если (Layout.EventH > TextMinEventH)
466     Объявляет — float TextOpacity = Opacity;
467     Если (Layout.EventH < FTimingViewLayout::NormalLayoutEventH)
469       Обновляет TextOpacity операцией *= с (Layout.EventH - TextMinEventH + 1.0f) / (FTimingViewLayout::NormalLayoutEventH - TextMinEventH + 1.0f)
471     Объявляет — const FLinearColor WhiteColor(1.0f, 1.0f, 1.0f, TextOpacity);
472     Объявляет — const FLinearColor BlackColor(0.0f, 0.0f, 0.0f, TextOpacity);
474     Объявляет — const float TextY0 = TopLaneY + 1.0f - (FTimingViewLayout::NormalLayoutEventH - Layout.EventH) / 2.0f;
475     Объявляет — const float TextDY = Layout.EventH + Layout.EventDY;
477     Объявляет — const int32 EventTextLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventText);
478     Перебор — for (const FTimingEventsTrackDrawState::FTextPrimitive& Text : DrawState.Texts)
480       Объявляет — const float Y = TextY0 + (TextDY) * static_cast<float>(Text.Depth);
481       Вызывает DrawContext.DrawText(EventTextLayerId, Text.X, Y, Text.Text, EventFont, Text.bWhite ? WhiteColor : BlackColor)
483     Обновляет NumDrawTexts операцией += с DrawState.Texts.Num()
```

<a id="sym-981256"></a>

## FTimingViewDrawHelper::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 490 · function

```
void FTimingViewDrawHelper::DrawLineEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY) const
```

AST · строки 490–566

```
492 Объявляет — const float TrackH = Track.GetHeight();
494 Если (TrackH > 0.0f)
496   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
498   Обновляет NumEvents операцией += с DrawState.GetNumEvents()
499   Обновляет NumMergedBoxes операцией += с DrawState.GetNumMergedBoxes()
501   Объявляет — float TopLaneY = Track.GetPosY();
502   Обновляет TopLaneY операцией += с OffsetY + Layout.TimelineDY
503   Обновляет TopLaneY операцией += с Track.GetChildTracksTopHeight(Layout)
505   Объявляет — constexpr float LineH = 3.0f;
506   Объявляет — constexpr float LineEndsDH = 1.0f;
507   Объявляет — constexpr float LineEndsH = LineH + 2 * LineEndsDH;
512   Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
513   Объявляет — const float Y = TopLaneY + Layout.EventH - LineEndsH + LineEndsDH;
514   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
516     Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, LineEndsH, WhiteBrush, Box.Color)
518   Обновляет NumDrawBoxes операцией += с DrawState.Boxes.Num()
522   Если (Layout.EventH > 2.0f)
524     Объявляет — const int32 EventFillLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventFill);
525     Объявляет — const float Y = TopLaneY + Layout.EventH - LineEndsH + LineEndsDH + 1.0f;
526     Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
528       Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, LineH, WhiteBrush, Box.Color)
530     Обновляет NumDrawBoxes операцией += с DrawState.InsideBoxes.Num()
536   Объявляет — const int32 EventBorderLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventBorder);
537   Объявляет — const float Y = TopLaneY + Layout.EventH - LineEndsH + LineEndsDH;
538   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
540     Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, 1.0f, LineEndsH, WhiteBrush, Box.Color)
541     Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X + Box.W - 1.0f, Y, 1.0f, LineEndsH, WhiteBrush, Box.Color)
543   Обновляет NumDrawBorders операцией += с DrawState.Borders.Num()
547   Объявляет — constexpr float TextMinEventH = 7.0f;
548   Если (Layout.EventH > TextMinEventH)
550     Объявляет — float TextOpacity = 1.0f;
551     Если (Layout.EventH < FTimingViewLayout::NormalLayoutEventH)
553       Обновляет TextOpacity операцией *= с (Layout.EventH - TextMinEventH + 1.0f) / (FTimingViewLayout::NormalLayoutEventH - TextMinEventH + 1.0f)
556     Объявляет — const float TextY = TopLaneY - (FTimingViewLayout::NormalLayoutEventH - Layout.EventH) / 2.0f - 1.0f;
558     Объявляет — const int32 EventTextLayerId = ReservedLayerId + ToInt32(EDrawLayer::EventText);
559     Перебор — for (const FTimingEventsTrackDrawState::FTextPrimitive& Text : DrawState.Texts)
561       Вызывает DrawContext.DrawText(EventTextLayerId, Text.X, TextY, Text.Text, EventFont, Text.Color.CopyWithNewOpacity(Text.Color.A * TextOpacity))
563     Обновляет NumDrawTexts операцией += с DrawState.Texts.Num()
```

<a id="sym-981257"></a>

## FTimingViewDrawHelper::DrawFadedLineEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 570 · function

```
void FTimingViewDrawHelper::DrawFadedLineEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY,const float Opacity) const
```

Передаёт управление DrawLineEvents с аргументами DrawState, Track, OffsetY. Сам вызов записан как отдельная инструкция.

AST · строки 570–574

```
573 Вызывает DrawLineEvents(DrawState, Track, OffsetY)
```

<a id="sym-981258"></a>

## FTimingViewDrawHelper::DrawContextSwitchMarkers

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 578 · function

```
void FTimingViewDrawHelper::DrawContextSwitchMarkers(const FTimingEventsTrackDrawState & DrawState,float LineY,float LineH,float Opacity,bool bDrawOverlays,bool bDrawVerticalLines) const
```

AST · строки 578–644

```
580 Если (LineH > 0.0f)
582   Объявляет — const int32 LayerId = ReservedLayerId + ToInt32(EDrawLayer::EventHighlight);
584   Если (bDrawVerticalLines)
587     Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
589       Объявляет — const FLinearColor Color = Box.Color.CopyWithNewOpacity(Opacity);
590       Вызывает DrawContext.DrawBox(LayerId, Box.X, LineY, Box.W, LineH, WhiteBrush, Color)
594     Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
596       Объявляет — const FLinearColor Color = Box.Color.CopyWithNewOpacity(Opacity);
597       Вызывает DrawContext.DrawBox(LayerId, Box.X, LineY, 1.0f, LineH, WhiteBrush, Color)
598       Вызывает DrawContext.DrawBox(LayerId, Box.X + Box.W - 1.0f, LineY, 1.0f, LineH, WhiteBrush, Color)
602   Если (bDrawOverlays)
605     Объявляет — const FSlateBrush* IdleBrush = WhiteBrush;
606     Объявляет — const FLinearColor IdleColor(0.0f, 0.0f, 0.0f, 0.3f);
607     Объявляет — const int32 Count1 = DrawState.Boxes.Num();
608     Объявляет — const int32 Count2 = DrawState.Borders.Num();
609     Объявляет — int32 Index1 = 0;
610     Объявляет — int32 Index2 = 0;
611     Объявляет — const float MinX = Viewport.TimeToSlateUnitsRounded(Viewport.GetMinValidTime());
612     Объявляет — float CurrentX = FMath::Max(MinX, 0.0f);
613     Цикл с условием — while (Index1 < Count1 || Index2 < Count2)
615       Объявляет — const float X1 = (Index1 < Count1) ? DrawState.Boxes[Index1].X : FLT_MAX;
616       Объявляет — const float X2 = (Index2 < Count2) ? DrawState.Borders[Index2].X : FLT_MAX;
617       Если (X1 < X2)
619         Если (X1 - CurrentX > 0.0f)
621           Вызывает DrawContext.DrawBox(LayerId, CurrentX, LineY, X1 - CurrentX, LineH, IdleBrush, IdleColor)
623         Записывает в CurrentX значение FMath::Max(CurrentX, X1 + DrawState.Boxes[Index1].W)
624         Операция — ++Index1
626       Иначе
628         Если (X2 - CurrentX > 0.0f)
630           Вызывает DrawContext.DrawBox(LayerId, CurrentX, LineY, X2 - CurrentX, LineH, IdleBrush, IdleColor)
632         Записывает в CurrentX значение FMath::Max(CurrentX, X2 + DrawState.Borders[Index2].W)
633         Операция — ++Index2
636     Объявляет — const float MaxX = Viewport.TimeToSlateUnitsRounded(Viewport.GetMaxValidTime());
637     Объявляет — const float LastAreaW = FMath::Min(MaxX, Viewport.GetWidth()) - CurrentX;
638     Если (LastAreaW > 0.0f)
640       Вызывает DrawContext.DrawBox(LayerId, CurrentX, LineY, LastAreaW, LineH, IdleBrush, IdleColor)
```

<a id="sym-981259"></a>

## FTimingViewDrawHelper::DrawMarkers

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 648 · function

```
void FTimingViewDrawHelper::DrawMarkers(const FTimingEventsTrackDrawState & DrawState,float LineY,float LineH,float Opacity) const
```

AST · строки 648–672

```
650 Если (LineH > 0.0f)
652   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
655   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
657     Вызывает DrawContext.DrawBox(Box.X, LineY, Box.W, LineH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
661   Перебор — for (const FTimingEventsTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
663     Вызывает DrawContext.DrawBox(Box.X, LineY, 1.0f, LineH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
664     Если (Box.W > 1.0f)
666       Вызывает DrawContext.DrawBox(Box.X + Box.W - 1.0f, LineY, 1.0f, LineH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
670   Операция — DrawContext.LayerId++
```

<a id="sym-981260"></a>

## FTimingViewDrawHelper::DrawTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 676 · function

```
void FTimingViewDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track) const
```

AST · строки 676–682

```
678 Объявляет — const int32 HeaderLayerId = ReservedLayerId + ToInt32(EDrawLayer::HeaderBackground);
679 Объявляет — const int32 HeaderTextLayerId = ReservedLayerId + ToInt32(EDrawLayer::HeaderText);
681 Вызывает DrawTrackHeader(Track, HeaderLayerId, HeaderTextLayerId)
```

<a id="sym-981261"></a>

## FTimingViewDrawHelper::DrawTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 686 · function

```
void FTimingViewDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track,const int32 HeaderLayerId,const int32 HeaderTextLayerId) const
```

AST · строки 686–722

```
688 Объявляет — const float TrackY = Track.GetPosY();
689 Объявляет — const float TrackH = Track.GetHeight();
691 Если (TrackH > 0.0f)
694   Объявляет — const int32 TrackBackgroundLayerId = HeaderLayerId - ToInt32(EDrawLayer::HeaderBackground) + ToInt32(EDrawLayer::TrackBackground);
695   Вызывает DrawContext.DrawBox(TrackBackgroundLayerId, 0.0f, TrackY, Viewport.GetWidth(), 1.0f, WhiteBrush, EdgeColor)
698   Если (TrackH > 4.0f)
700     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
701     Объявляет — const float FontScale = DrawContext.Geometry.Scale;
702     Объявляет — float TextWidth = static_cast<float>(FontMeasureService->Measure(Track.GetName(), EventFont, FontScale).X / FontScale);
704     Объявляет — const float HeaderX = 0.0f;
705     Объявляет — const float HeaderW = TextWidth + 4.0f;
707     Объявляет — const float HeaderY = TrackY + 1.0f;
708     Объявляет — const float HeaderH = FMath::Min(12.0f, Track.GetHeight() - 1.0f);
710     Если (HeaderH > 0)
712       Объявляет — const FLinearColor HeaderBackgroundColor = GetTrackNameBackgroundColor(Track);
713       Вызывает DrawContext.DrawBox(HeaderLayerId, HeaderX, HeaderY, HeaderW, HeaderH, WhiteBrush, HeaderBackgroundColor)
715       Объявляет — const float TextX = HeaderX + 2.0f;
716       Объявляет — const float TextY = HeaderY + HeaderH / 2.0f - 7.0f;
717       Объявляет — const FLinearColor HeaderTextColor = GetTrackNameTextColor(Track);
718       Вызывает DrawContext.DrawText(HeaderTextLayerId, TextX, TextY, Track.GetName(), EventFont, HeaderTextColor)
```

<a id="sym-981262"></a>

## FTimingViewDrawHelper::BeginDrawTracks

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 726 · function

```
void FTimingViewDrawHelper::BeginDrawTracks() const
```

AST · строки 726–731

```
729 Записывает в ReservedLayerId значение DrawContext.LayerId
730 Обновляет DrawContext.LayerId операцией += с ToInt32(EDrawLayer::Count)
```

<a id="sym-981263"></a>

## FTimingViewDrawHelper::EndDrawTracks

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 735 · function

```
void FTimingViewDrawHelper::EndDrawTracks() const
```

AST · строки 735–774

```
737 Если (Viewport.GetWidth() > 0.0f)
739   Объявляет — const int32 TrackBackgroundLayerId = ReservedLayerId + ToInt32(EDrawLayer::TrackBackground);
741   Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetTopOffset();
742   Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
744   Если (TopY < BottomY)
747     Объявляет — const float Y = TopY + Viewport.GetScrollHeight() - Viewport.GetScrollPosY() - 1.0f;
749     Если (Y >= TopY && Y < BottomY)
752       Вызывает DrawContext.DrawBox(TrackBackgroundLayerId, 0.0f, Y, Viewport.GetWidth(), 1.0f, WhiteBrush, EdgeColor)
756     Если (ValidAreaW > 0.0f)
758       Объявляет — const float TopInvalidAreaH = FMath::Min(0.0f - Viewport.GetScrollPosY(), Viewport.GetScrollableAreaHeight());
759       Если (TopInvalidAreaH > 0.0f)
762         Вызывает DrawContext.DrawBox(TrackBackgroundLayerId, ValidAreaX, TopY, ValidAreaW, TopInvalidAreaH, BackgroundAreaBrush, InvalidAreaColor)
765       Объявляет — const float BottomInvalidAreaH = FMath::Min(BottomY - Y - 1.0f, Viewport.GetScrollableAreaHeight());
766       Если (BottomInvalidAreaH > 0.0f)
769         Вызывает DrawContext.DrawBox(TrackBackgroundLayerId, ValidAreaX, BottomY - BottomInvalidAreaH, ValidAreaW, BottomInvalidAreaH, BackgroundAreaBrush, InvalidAreaColor)
```

<a id="sym-981264"></a>

## FTimingViewDrawHelper::DrawTimingEventHighlight

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 778 · function

```
void FTimingViewDrawHelper::DrawTimingEventHighlight(double StartTime,double EndTime,float Y,EDrawEventMode Mode) const
```

AST · строки 778–854

```
780 Объявляет — float EventX1 = Viewport.TimeToSlateUnitsRounded(StartTime);
781 Если (EventX1 > Viewport.GetWidth())
783   Завершает вызов без значения
786 Записывает в EndTime значение Viewport.RestrictEndTime(EndTime)
787 Объявляет — float EventX2 = Viewport.TimeToSlateUnitsRounded(EndTime);
788 Если (EventX2 < 0)
790   Завершает вызов без значения
794 Если (EventX1 == EventX2)
796   Записывает в EventX2 значение EventX1 + 1.0f
800 Объявляет — const float MinX = -2.0f;
801 Если (EventX1 < MinX)
803   Записывает в EventX1 значение MinX
807 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
808 Если (EventX2 > MaxX)
810   Записывает в EventX2 значение MaxX
813 Объявляет — const float EventW = EventX2 - EventX1;
815 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
817 Объявляет — const int32 LayerId = ReservedLayerId + ToInt32(EDrawLayer::EventHighlight);
819 Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
820   Объявляет — constexpr float BorderOffset = 1.0f;
821   Ветка препроцессора — #else
822     Объявляет — constexpr float BorderOffset = 2.0f;
825 Если (Mode == EDrawEventMode::Hovered)
827   Объявляет — const FLinearColor Color(1.0f, 1.0f, 0.0f, 1.0f);
830   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
831     Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, Y - BorderOffset, EventW + 2 * BorderOffset, Layout.EventH + 2 * BorderOffset, HoveredEventBorderBrush, Color)
832     Ветка препроцессора — #else
833       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
834       Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, Y - BorderOffset, EventW + 2 * BorderOffset, Layout.EventH + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
837 Иначе
840   Объявляет — const double Time = static_cast<double>(FPlatformTime::Cycles64()) * FPlatformTime::GetSecondsPerCycle64();
841   Объявляет — float Hue = static_cast<float>(FMath::Sin(2.0 * Time));
842   Записывает в Hue значение Hue * Hue
843   Объявляет — const float Blue = (Mode == EDrawEventMode::SelectedAndHovered) ? 0.0f : Hue;
844   Объявляет — const FLinearColor Color(Hue, Hue, Blue, 1.0f);
847   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
848     Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, Y - BorderOffset, EventW + 2 * BorderOffset, Layout.EventH + 2 * BorderOffset, SelectedEventBorderBrush, Color)
849     Ветка препроцессора — #else
850       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
851       Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, Y - BorderOffset, EventW + 2 * BorderOffset, Layout.EventH + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-981265"></a>

## FTimingViewDrawHelper::GetTrackNameTextColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 858 · function

```
FLinearColor FTimingViewDrawHelper::GetTrackNameTextColor(const FBaseTimingTrack & Track) const
```

AST · строки 858–863

```
860 Возвращает Track.IsHovered() ? FLinearColor(1.0f, 1.0f, 0.5f, 1.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-981266"></a>

## FTimingViewDrawHelper::GetTrackNameBackgroundColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 867 · function

```
FLinearColor FTimingViewDrawHelper::GetTrackNameBackgroundColor(const FBaseTimingTrack & Track) const
```

AST · строки 867–881

```
869 Если (Track.IsSelected())
871   Возвращает Track.IsHovered() ? FLinearColor(0.00f, 0.1f, 0.4f, 1.0f) : FLinearColor(0.00f, 0.2f, 0.5f, 1.0f)
875 Иначе
877   Возвращает Track.IsHovered() ? FLinearColor(0.04f, 0.04f, 0.04f, 1.0f) : FLinearColor(0.05f, 0.05f, 0.05f, 1.0f)
```

<a id="sym-981267"></a>

## FTimingViewDrawHelper::DrawRelations

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.cpp, строка 885 · function

```
void FTimingViewDrawHelper::DrawRelations(const TArray<TUniquePtr<ITimingEventRelation>> & Relations,ITimingEventRelation::EDrawFilter Filter) const
```

AST · строки 885–891

```
887 Перебор — for (const TUniquePtr<ITimingEventRelation> &Relation : Relations)
889   Вызывает Relation->Draw(DrawContext, Viewport, *this, Filter)
```

<a id="sym-981268"></a>

## FTimingEventsTrackDrawState::FTimingEventsTrackDrawState

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 51 · function

```
FTimingEventsTrackDrawState::FTimingEventsTrackDrawState()
```

AST · строки 51–60

```
52 Инициализирует — : Boxes() , InsideBoxes() , Borders() , Texts() , NumLanes(0) , NumEvents(0) , NumMergedBoxes(0)
59 Пустое тело функции.
```

<a id="sym-981269"></a>

## FTimingEventsTrackDrawState::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 62 · function

```
void FTimingEventsTrackDrawState::Reset()
```

AST · строки 62–71

```
64 Вызывает Boxes.Reset()
65 Вызывает InsideBoxes.Reset()
66 Вызывает Borders.Reset()
67 Вызывает Texts.Reset()
68 Записывает в NumLanes значение 0
69 Записывает в NumEvents значение 0
70 Записывает в NumMergedBoxes значение 0
```

<a id="sym-981270"></a>

## FTimingEventsTrackDrawState::GetNumLanes

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 73 · function

```
int32 FTimingEventsTrackDrawState::GetNumLanes() const
```

AST · строки 73–73

```
73 Возвращает NumLanes
```

<a id="sym-981271"></a>

## FTimingEventsTrackDrawState::GetNumEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 75 · function

```
int32 FTimingEventsTrackDrawState::GetNumEvents() const
```

AST · строки 75–75

```
75 Возвращает NumEvents
```

<a id="sym-981272"></a>

## FTimingEventsTrackDrawState::GetNumMergedBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 76 · function

```
int32 FTimingEventsTrackDrawState::GetNumMergedBoxes() const
```

AST · строки 76–76

```
76 Возвращает NumMergedBoxes
```

<a id="sym-981273"></a>

## FTimingEventsTrackDrawState::GetTotalNumBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 77 · function

```
int32 FTimingEventsTrackDrawState::GetTotalNumBoxes() const
```

AST · строки 77–77

```
77 Возвращает Boxes.Num() + InsideBoxes.Num()
```

<a id="sym-981274"></a>

## FTimingEventsTrackDrawStateBuilder::FBoxData::FBoxData

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 103 · function

```
FTimingEventsTrackDrawStateBuilder::FBoxData::FBoxData()
```

AST · строки 103–103

```
103 Инициализирует — : X1(0.0f), X2(0.0f), Color(0)
103 Пустое тело функции.
```

<a id="sym-981275"></a>

## FTimingEventsTrackDrawStateBuilder::FBoxData::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 104 · function

```
void FTimingEventsTrackDrawStateBuilder::FBoxData::Reset()
```

AST · строки 104–104

```
104 Записывает в X1 значение 0.0f
104 Записывает в X2 значение 0.0f
104 Записывает в Color значение 0
```

<a id="sym-981276"></a>

## FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 108 · prototype

```
FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder(FTimingEventsTrackDrawState & InState,const FTimingTrackViewport & InViewport,float InFontScale)
```

[Разбор связанной реализации](symbols-0982.md#sym-981243)

<a id="sym-981277"></a>

## FTimingEventsTrackDrawStateBuilder::~FTimingEventsTrackDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 109 · prototype

```
FTimingEventsTrackDrawStateBuilder::~FTimingEventsTrackDrawStateBuilder()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-981278"></a>

## FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 114 · prototype

```
FTimingEventsTrackDrawStateBuilder::FTimingEventsTrackDrawStateBuilder(const FTimingEventsTrackDrawStateBuilder &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-981279"></a>

## FTimingEventsTrackDrawStateBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 115 · prototype

```
FTimingEventsTrackDrawStateBuilder & FTimingEventsTrackDrawStateBuilder::operator =(const FTimingEventsTrackDrawStateBuilder &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-981280"></a>

## FTimingEventsTrackDrawStateBuilder::GetViewport

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 117 · function

```
const FTimingTrackViewport & FTimingEventsTrackDrawStateBuilder::GetViewport() const
```

Границы Ctags · строки 117–117

```
117 Возвращает Viewport
```

<a id="sym-981281"></a>

## FTimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 119 · prototype

```
void FTimingEventsTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0)
```

[Разбор связанной реализации](symbols-0982.md#sym-981245)

<a id="sym-981282"></a>

## FTimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 120 · prototype

```
void FTimingEventsTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,uint32 InEventColor,GetEventNameCallback InGetEventNameCallback)
```

[Разбор связанной реализации](symbols-0982.md#sym-981247)

<a id="sym-981283"></a>

## FTimingEventsTrackDrawStateBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 121 · prototype

```
void FTimingEventsTrackDrawStateBuilder::Flush()
```

[Разбор связанной реализации](symbols-0982.md#sym-981249)

<a id="sym-981284"></a>

## FTimingEventsTrackDrawStateBuilder::GetMaxDepth

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 123 · function

```
int32 FTimingEventsTrackDrawStateBuilder::GetMaxDepth() const
```

AST · строки 123–123

```
123 Возвращает MaxDepth
```

<a id="sym-981285"></a>

## FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 125 · prototype

```
void FTimingEventsTrackDrawStateBuilder::AppendDurationToEventName(FString & InOutEventName,const double InDuration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981244)

<a id="sym-981286"></a>

## FTimingEventsTrackDrawStateBuilder::FlushBox

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 128 · prototype

```
void FTimingEventsTrackDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

[Разбор связанной реализации](symbols-0982.md#sym-981248)

<a id="sym-981287"></a>

## FTimingViewDrawHelper::ToInt32

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 162 · function

```
int32 FTimingViewDrawHelper::ToInt32(EDrawLayer Layer)
```

AST · строки 162–162

```
162 Возвращает static_cast<int32>(Layer)
```

<a id="sym-981288"></a>

## FTimingViewDrawHelper::FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 165 · prototype

```
FTimingViewDrawHelper::FTimingViewDrawHelper(const UE::Insights::FDrawContext & InDrawContext,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0982.md#sym-981250)

<a id="sym-981289"></a>

## FTimingViewDrawHelper::FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 167 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FTimingViewDrawHelper::FTimingViewDrawHelper(const::FDrawContext & InDrawContext,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0982.md#sym-981251)

<a id="sym-981290"></a>

## FTimingViewDrawHelper::~FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 169 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FTimingViewDrawHelper::~FTimingViewDrawHelper()
```

[Разбор связанной реализации](symbols-0982.md#sym-981252)

<a id="sym-981291"></a>

## FTimingViewDrawHelper::FTimingViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 174 · prototype

```
FTimingViewDrawHelper::FTimingViewDrawHelper(const FTimingViewDrawHelper &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-981292"></a>

## FTimingViewDrawHelper::operator =

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 175 · prototype

```
FTimingViewDrawHelper & FTimingViewDrawHelper::operator =(const FTimingViewDrawHelper &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-981293"></a>

## FTimingViewDrawHelper::GetWhiteBrush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 178 · function

```
const FSlateBrush * FTimingViewDrawHelper::GetWhiteBrush() const
```

AST · строки 178–178

```
178 Возвращает WhiteBrush
```

<a id="sym-981294"></a>

## FTimingViewDrawHelper::GetEventBorderBrush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 179 · function

```
const FSlateBrush * FTimingViewDrawHelper::GetEventBorderBrush() const
```

AST · строки 179–179

```
179 Возвращает EventBorderBrush
```

<a id="sym-981295"></a>

## FTimingViewDrawHelper::GetHoveredEventBorderBrush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 180 · function

```
const FSlateBrush * FTimingViewDrawHelper::GetHoveredEventBorderBrush() const
```

AST · строки 180–180

```
180 Возвращает HoveredEventBorderBrush
```

<a id="sym-981296"></a>

## FTimingViewDrawHelper::GetSelectedEventBorderBrush

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 181 · function

```
const FSlateBrush * FTimingViewDrawHelper::GetSelectedEventBorderBrush() const
```

AST · строки 181–181

```
181 Возвращает SelectedEventBorderBrush
```

<a id="sym-981297"></a>

## FTimingViewDrawHelper::GetEventFont

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 182 · function

```
const FSlateFontInfo & FTimingViewDrawHelper::GetEventFont() const
```

Границы Ctags · строки 182–182

```
182 Возвращает EventFont
```

<a id="sym-981298"></a>

## FTimingViewDrawHelper::GetEdgeColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 183 · function

```
FLinearColor FTimingViewDrawHelper::GetEdgeColor() const
```

AST · строки 183–183

```
183 Возвращает EdgeColor
```

<a id="sym-981299"></a>

## FTimingViewDrawHelper::GetValidAreaColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 184 · function

```
FLinearColor FTimingViewDrawHelper::GetValidAreaColor() const
```

AST · строки 184–184

```
184 Возвращает ValidAreaColor
```

<a id="sym-981300"></a>

## FTimingViewDrawHelper::GetInvalidAreaColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 185 · function

```
FLinearColor FTimingViewDrawHelper::GetInvalidAreaColor() const
```

AST · строки 185–185

```
185 Возвращает InvalidAreaColor
```

<a id="sym-981301"></a>

## FTimingViewDrawHelper::GetTrackNameTextColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 186 · prototype

```
FLinearColor FTimingViewDrawHelper::GetTrackNameTextColor(const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981265)

<a id="sym-981302"></a>

## FTimingViewDrawHelper::GetTrackNameBackgroundColor

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 187 · prototype

```
FLinearColor FTimingViewDrawHelper::GetTrackNameBackgroundColor(const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981266)

<a id="sym-981303"></a>

## FTimingViewDrawHelper::GetHeaderBackgroundLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 188 · function

```
int32 FTimingViewDrawHelper::GetHeaderBackgroundLayerId() const
```

AST · строки 188–188

```
188 Возвращает ReservedLayerId + ToInt32(EDrawLayer::HeaderBackground)
```

<a id="sym-981304"></a>

## FTimingViewDrawHelper::GetHeaderTextLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 189 · function

```
int32 FTimingViewDrawHelper::GetHeaderTextLayerId() const
```

AST · строки 189–189

```
189 Возвращает ReservedLayerId + ToInt32(EDrawLayer::HeaderText)
```

<a id="sym-981305"></a>

## FTimingViewDrawHelper::GetRelationLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 190 · function

```
int32 FTimingViewDrawHelper::GetRelationLayerId() const
```

AST · строки 190–190

```
190 Возвращает ReservedLayerId + ToInt32(EDrawLayer::Relation)
```

<a id="sym-981306"></a>

## FTimingViewDrawHelper::GetTextLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 191 · function

```
int32 FTimingViewDrawHelper::GetTextLayerId() const
```

AST · строки 191–191

```
191 Возвращает ReservedLayerId + ToInt32(EDrawLayer::EventText)
```

<a id="sym-981307"></a>

## FTimingViewDrawHelper::GetFirstLayerId

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 192 · function

```
int32 FTimingViewDrawHelper::GetFirstLayerId() const
```

AST · строки 192–192

```
192 Возвращает ReservedLayerId
```

<a id="sym-981308"></a>

## FTimingViewDrawHelper::GetNumLayerIds

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 193 · function

```
int32 FTimingViewDrawHelper::GetNumLayerIds() const
```

Возвращает результат ToInt32 с аргументами EDrawLayer::Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает ToInt32(EDrawLayer::Count)
```

<a id="sym-981309"></a>

## FTimingViewDrawHelper::GetDrawContext

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 195 · function

```
const UE::Insights::FDrawContext & FTimingViewDrawHelper::GetDrawContext() const
```

Границы Ctags · строки 195–195

```
195 Возвращает DrawContext
```

<a id="sym-981310"></a>

## FTimingViewDrawHelper::GetViewport

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 196 · function

```
const FTimingTrackViewport & FTimingViewDrawHelper::GetViewport() const
```

Границы Ctags · строки 196–196

```
196 Возвращает Viewport
```

<a id="sym-981311"></a>

## FTimingViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 198 · prototype

```
void FTimingViewDrawHelper::DrawBackground() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981253)

<a id="sym-981312"></a>

## FTimingViewDrawHelper::BeginDrawTracks

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 202 · prototype

```
void FTimingViewDrawHelper::BeginDrawTracks() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981262)

<a id="sym-981313"></a>

## FTimingViewDrawHelper::DrawEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 205 · prototype

```
void FTimingViewDrawHelper::DrawEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY=1.0f) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981254)

Комментарий исходника

```
OffsetY = 1.0f is for the top horizontal line (which separates the timelines) added by DrawTrackHeader.
```

<a id="sym-981314"></a>

## FTimingViewDrawHelper::DrawFadedEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 206 · prototype

```
void FTimingViewDrawHelper::DrawFadedEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY=1.0f,const float Opacity=0.1f) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981255)

<a id="sym-981315"></a>

## FTimingViewDrawHelper::DrawLineEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 208 · prototype

```
void FTimingViewDrawHelper::DrawLineEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY=1.0f) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981256)

<a id="sym-981316"></a>

## FTimingViewDrawHelper::DrawFadedLineEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 209 · prototype

```
void FTimingViewDrawHelper::DrawFadedLineEvents(const FTimingEventsTrackDrawState & DrawState,const FTimingEventsTrack & Track,const float OffsetY=1.0f,const float Opacity=0.1f) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981257)

<a id="sym-981317"></a>

## FTimingViewDrawHelper::DrawContextSwitchMarkers

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 210 · prototype

```
void FTimingViewDrawHelper::DrawContextSwitchMarkers(const FTimingEventsTrackDrawState & DrawState,float LineY,float LineH,float Opacity,bool bDrawOverlays,bool bDrawVerticalLines) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981258)

<a id="sym-981318"></a>

## FTimingViewDrawHelper::DrawMarkers

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 212 · prototype

```
void FTimingViewDrawHelper::DrawMarkers(const FTimingEventsTrackDrawState & DrawState,float LineY,float LineH,float Opacity) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981259)

<a id="sym-981319"></a>

## FTimingViewDrawHelper::DrawTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 214 · prototype

```
void FTimingViewDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981260)

<a id="sym-981320"></a>

## FTimingViewDrawHelper::DrawTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 215 · prototype

```
void FTimingViewDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track,const int32 HeaderLayerId,const int32 HeaderTextLayerId) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981261)

<a id="sym-981321"></a>

## FTimingViewDrawHelper::EndDrawTracks

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 217 · prototype

```
void FTimingViewDrawHelper::EndDrawTracks() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981263)

<a id="sym-981322"></a>

## FTimingViewDrawHelper::DrawRelations

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 219 · prototype

```
void FTimingViewDrawHelper::DrawRelations(const TArray<TUniquePtr<ITimingEventRelation>> & Relations,ITimingEventRelation::EDrawFilter Filter) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981267)

<a id="sym-981323"></a>

## FTimingViewDrawHelper::DrawTimingEventHighlight

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 223 · prototype

```
void FTimingViewDrawHelper::DrawTimingEventHighlight(double StartTime,double EndTime,float Y,EDrawEventMode Mode) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981264)

<a id="sym-981324"></a>

## FTimingViewDrawHelper::GetNumEvents

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 225 · function

```
int32 FTimingViewDrawHelper::GetNumEvents() const
```

AST · строки 225–225

```
225 Возвращает NumEvents
```

<a id="sym-981325"></a>

## FTimingViewDrawHelper::GetNumMergedBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 226 · function

```
int32 FTimingViewDrawHelper::GetNumMergedBoxes() const
```

AST · строки 226–226

```
226 Возвращает NumMergedBoxes
```

<a id="sym-981326"></a>

## FTimingViewDrawHelper::GetNumDrawBoxes

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 227 · function

```
int32 FTimingViewDrawHelper::GetNumDrawBoxes() const
```

AST · строки 227–227

```
227 Возвращает NumDrawBoxes
```

<a id="sym-981327"></a>

## FTimingViewDrawHelper::GetNumDrawBorders

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 228 · function

```
int32 FTimingViewDrawHelper::GetNumDrawBorders() const
```

AST · строки 228–228

```
228 Возвращает NumDrawBorders
```

<a id="sym-981328"></a>

## FTimingViewDrawHelper::GetNumDrawTexts

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewDrawHelper.h, строка 229 · function

```
int32 FTimingViewDrawHelper::GetNumDrawTexts() const
```

AST · строки 229–229

```
229 Возвращает NumDrawTexts
```

<a id="sym-981329"></a>

## FTimingViewLayout::ForceNormalMode

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewLayout.cpp, строка 7 · function

```
void FTimingViewLayout::ForceNormalMode()
```

AST · строки 7–16

```
9 Записывает в bIsCompactMode значение false
10 Записывает в EventH значение NormalLayoutEventH
11 Записывает в EventDY значение NormalLayoutEventDY
12 Записывает в TimelineDY значение NormalLayoutTimelineDY
13 Записывает в ChildTimelineDY значение NormalLayoutChildTimelineDY
14 Записывает в MinTimelineH значение NormalLayoutMinTimelineH
15 Записывает в TargetMinTimelineH значение NormalLayoutMinTimelineH
```

<a id="sym-981330"></a>

## FTimingViewLayout::ForceCompactMode

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewLayout.cpp, строка 20 · function

```
void FTimingViewLayout::ForceCompactMode()
```

AST · строки 20–29

```
22 Записывает в bIsCompactMode значение true
23 Записывает в EventH значение CompactLayoutEventH
24 Записывает в EventDY значение CompactLayoutEventDY
25 Записывает в TimelineDY значение CompactLayoutTimelineDY
26 Записывает в ChildTimelineDY значение CompactLayoutChildTimelineDY
27 Записывает в MinTimelineH значение CompactLayoutMinTimelineH
28 Записывает в TargetMinTimelineH значение CompactLayoutMinTimelineH
```

<a id="sym-981331"></a>

## FTimingViewLayout::Update

Source/Developer/TraceInsights/Private/Insights/ViewModels/TimingViewLayout.cpp, строка 33 · function

```
bool FTimingViewLayout::Update()
```

AST · строки 33–97

```
35 Объявляет — constexpr float LayoutTransitionSpeed = 0.25f;
36 Объявляет — bool bHasChanged = false;
38 Если (bIsCompactMode)
40   Если (EventH > CompactLayoutEventH)
42     Обновляет EventH операцией -= с LayoutTransitionSpeed
43     Записывает в bHasChanged значение true
45   Если (EventDY > CompactLayoutEventDY)
47     Обновляет EventDY операцией -= с LayoutTransitionSpeed
48     Записывает в bHasChanged значение true
50   Если (TimelineDY > CompactLayoutTimelineDY)
52     Обновляет TimelineDY операцией -= с LayoutTransitionSpeed
53     Записывает в bHasChanged значение true
55   Если (ChildTimelineDY > CompactLayoutChildTimelineDY)
57     Обновляет ChildTimelineDY операцией -= с LayoutTransitionSpeed / 2
58     Записывает в bHasChanged значение true
61 Иначе
63   Если (EventH < NormalLayoutEventH)
65     Обновляет EventH операцией += с LayoutTransitionSpeed
66     Записывает в bHasChanged значение true
68   Если (EventDY < NormalLayoutEventDY)
70     Обновляет EventDY операцией += с LayoutTransitionSpeed
71     Записывает в bHasChanged значение true
73   Если (TimelineDY < NormalLayoutTimelineDY)
75     Обновляет TimelineDY операцией += с LayoutTransitionSpeed
76     Записывает в bHasChanged значение true
78   Если (ChildTimelineDY < NormalLayoutChildTimelineDY)
80     Обновляет ChildTimelineDY операцией += с LayoutTransitionSpeed / 2
81     Записывает в bHasChanged значение true
85 Если (MinTimelineH > TargetMinTimelineH)
87   Обновляет MinTimelineH операцией -= с LayoutTransitionSpeed
88   Записывает в bHasChanged значение true
90 Иначе
90   Если (MinTimelineH < TargetMinTimelineH)
92     Обновляет MinTimelineH операцией += с LayoutTransitionSpeed
93     Записывает в bHasChanged значение true
96 Возвращает bHasChanged
```

<a id="sym-981332"></a>

## FTooltipDrawState::FTooltipDrawState

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 23 · function

```
FTooltipDrawState::FTooltipDrawState()
```

AST · строки 23–37

```
24 Инициализирует — : WhiteBrush(FInsightsStyle::Get().GetBrush("WhiteBrush")) , Font(FAppStyle::Get().GetFontStyle("SmallFont")) , BackgroundColor(0.05f, 0.05f, 0.05f, 1.0f) , Size(0.0f, 0.0f) , DesiredSize(0.0f, 0.0f) , Position(0.0f, 0.0f) , ValueOffsetX(0.0f) , NewLineY(0.0f) , Opacity(0.0f) , DesiredOpacity(0.0f) , FontScale(1.0f) , Texts()
36 Пустое тело функции.
```

<a id="sym-981333"></a>

## FTooltipDrawState::~FTooltipDrawState

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 41 · function

```
FTooltipDrawState::~FTooltipDrawState()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-981334"></a>

## FTooltipDrawState::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 47 · function

```
void FTooltipDrawState::Reset()
```

AST · строки 47–53

```
49 Записывает в Opacity значение 0.0f
50 Записывает в DesiredOpacity значение 0.0f
52 Вызывает ResetContent()
```

<a id="sym-981335"></a>

## FTooltipDrawState::ResetContent

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 57 · function

```
void FTooltipDrawState::ResetContent()
```

AST · строки 57–64

```
59 Вызывает Texts.Reset()
60 Вызывает ImageBrush.Reset()
62 Записывает в ValueOffsetX значение 0.0f
63 Записывает в NewLineY значение BorderY
```

<a id="sym-981336"></a>

## FTooltipDrawState::AddTitle

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 68 · function

```
void FTooltipDrawState::AddTitle(FStringView Title)
```

AST · строки 68–76

```
70 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
72 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Title, Font, FontScale) / FontScale;
73 Вызывает Texts.Add({ BorderX, NewLineY, TextSize, FString(Title), DefaultTitleColor, FDrawTextType::Title })
75 Обновляет NewLineY операцией += с DefaultTitleHeight
```

<a id="sym-981337"></a>

## FTooltipDrawState::AddTitle

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 80 · function

```
void FTooltipDrawState::AddTitle(FStringView Title,const FLinearColor & Color)
```

AST · строки 80–88

```
82 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
84 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Title, Font, FontScale) / FontScale;
85 Вызывает Texts.Add({ BorderX, NewLineY, TextSize, FString(Title), Color, FDrawTextType::Misc })
87 Обновляет NewLineY операцией += с DefaultTitleHeight
```

<a id="sym-981338"></a>

## FTooltipDrawState::AddNameValueTextLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 92 · function

```
void FTooltipDrawState::AddNameValueTextLine(FStringView Name,FStringView Value)
```

AST · строки 92–103

```
94 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
96 Объявляет — const FVector2D NameTextSize = FontMeasureService->Measure(Name, Font, FontScale) / FontScale;
97 Вызывает Texts.Add({ 0.0f, NewLineY, NameTextSize, FString(Name), DefaultNameColor, FDrawTextType::Name })
99 Объявляет — const FVector2D ValueTextSize = FontMeasureService->Measure(Value, Font, FontScale) / FontScale;
100 Вызывает Texts.Add({ 0.0f, NewLineY, ValueTextSize, FString(Value), DefaultValueColor, FDrawTextType::Value })
102 Обновляет NewLineY операцией += с DefaultLineHeight
```

<a id="sym-981339"></a>

## FTooltipDrawState::AddTextLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 107 · function

```
void FTooltipDrawState::AddTextLine(FStringView Text,const FLinearColor & Color)
```

AST · строки 107–115

```
109 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
111 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Text, Font, FontScale) / FontScale;
112 Вызывает Texts.Add({ BorderX, NewLineY, TextSize, FString(Text), Color, FDrawTextType::Misc })
114 Обновляет NewLineY операцией += с DefaultLineHeight
```

<a id="sym-981340"></a>

## FTooltipDrawState::AddTextLine

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 119 · function

```
void FTooltipDrawState::AddTextLine(const float X,const float Y,FStringView Text,const FLinearColor & Color)
```

AST · строки 119–125

```
121 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
123 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Text, Font, FontScale) / FontScale;
124 Вызывает Texts.Add({ X, Y, TextSize, FString(Text), Color, FDrawTextType::Misc })
```

<a id="sym-981341"></a>

## FTooltipDrawState::UpdateLayout

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 129 · function

```
void FTooltipDrawState::UpdateLayout()
```

AST · строки 129–181

```
131 Записывает в ValueOffsetX значение 0.0f
132 Перебор — for (const FDrawTextInfo& TextInfo : Texts)
134   Если (TextInfo.Type == FDrawTextType::Name)
136     Объявляет — const float TextW = static_cast<float>(TextInfo.TextSize.X);
137     Если (ValueOffsetX < TextW)
139       Записывает в ValueOffsetX значение TextW
143 Обновляет ValueOffsetX операцией += с BorderX
145 Вызывает DesiredSize.Set(BorderX, NewLineY + BorderY)
146 Перебор — for (const FDrawTextInfo& TextInfo : Texts)
148   Объявляет — float RightX;
149   Выбор ветви — switch (TextInfo.Type)
151     Ветка FDrawTextType::Name
152       Записывает в RightX значение ValueOffsetX
153       Выходит из ближайшего цикла или switch — break;
155     Ветка FDrawTextType::Value
156       Записывает в RightX значение ValueOffsetX + NameValueDX + static_cast<float>(TextInfo.TextSize.X)
157       Выходит из ближайшего цикла или switch — break;
159     Ветка default
160       Записывает в RightX значение TextInfo.X + static_cast<float>(TextInfo.TextSize.X)
162   Если (DesiredSize.X < RightX)
164     Записывает в DesiredSize.X значение RightX
167 Обновляет DesiredSize.X операцией += с BorderX
169 Если (ImageBrush.IsValid())
171   Объявляет — FVector2D ImageSize = ImageBrush->GetImageSize();
172   Если (DesiredSize.X < ImageSize.X)
174     Записывает в DesiredSize.X значение ImageSize.X
176   Если (DesiredSize.Y < ImageSize.Y)
178     Записывает в DesiredSize.Y значение ImageSize.Y
```

<a id="sym-981342"></a>

## FTooltipDrawState::Update

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 185 · function

```
void FTooltipDrawState::Update()
```

AST · строки 185–244

```
187 Если (Size.X != DesiredSize.X)
189   Записывает в Size.X значение Size.X * 0.75 + DesiredSize.X * 0.25
191   Если (FMath::IsNearlyEqual(Size.X, DesiredSize.X))
193     Записывает в Size.X значение DesiredSize.X
197 Если (Size.Y != DesiredSize.Y)
199   Записывает в Size.Y значение Size.Y * 0.5 + DesiredSize.Y * 0.5
201   Если (FMath::IsNearlyEqual(Size.Y, DesiredSize.Y))
203     Записывает в Size.Y значение DesiredSize.Y
207 Объявляет — float RealDesiredOpacity;
208 Если (DesiredSize.X > 1.0)
210   Объявляет — const float DesiredOpacityByTooltipWidth = static_cast<float>(1.0 - FMath::Abs(Size.X - DesiredSize.X) / DesiredSize.X);
212   Если (FMath::IsNearlyEqual(DesiredOpacity, DesiredOpacityByTooltipWidth, 0.001f))
214     Записывает в RealDesiredOpacity значение DesiredOpacity
216   Иначе
218     Записывает в RealDesiredOpacity значение FMath::Min(DesiredOpacity, DesiredOpacityByTooltipWidth)
221 Иначе
223   Записывает в RealDesiredOpacity значение 0.0f
226 Если (Opacity != RealDesiredOpacity)
228   Если (Opacity < RealDesiredOpacity)
231     Записывает в Opacity значение Opacity * 0.9f + RealDesiredOpacity * 0.1f
233   Иначе
236     Записывает в Opacity значение Opacity * 0.75f + RealDesiredOpacity * 0.25f
239   Если (FMath::IsNearlyEqual(Opacity, RealDesiredOpacity, 0.001f))
241     Записывает в Opacity значение RealDesiredOpacity
```

<a id="sym-981343"></a>

## FTooltipDrawState::SetPosition

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 248 · function

```
void FTooltipDrawState::SetPosition(const FVector2D & MousePosition,const float MinX,const float MaxX,const float MinY,const float MaxY)
```

AST · строки 248–252

```
250 Записывает в Position.X значение FMath::Max(MinX, FMath::Min(MousePosition.X + 12.0, MaxX - Size.X))
251 Записывает в Position.Y значение FMath::Max(MinY, FMath::Min(MousePosition.Y + 15.0, MaxY - Size.Y))
```

<a id="sym-981344"></a>

## FTooltipDrawState::Draw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TooltipDrawState.cpp, строка 256 · function

```
void FTooltipDrawState::Draw(const UE::Insights::FDrawContext & DrawContext) const
```

AST · строки 256–300

```
258 Если (Opacity > 0.0f && Size.X > 0.0 && Size.Y > 0.0)
261   Вызывает DrawContext.DrawBox(static_cast<float>(Position.X), static_cast<float>(Position.Y), static_cast<float>(Size.X), static_cast<float>(Size.Y), WhiteBrush, BackgroundColor.CopyWithNewOpacity(Opacity))
262   Если (Size.X < DesiredSize.X)
264     Вызывает DrawContext.DrawBox(static_cast<float>(Position.X + Size.X), static_cast<float>(Position.Y), static_cast<float>(DesiredSize.X - Size.X), static_cast<float>(Size.Y), WhiteBrush, BackgroundColor.CopyWithNewOpacity(Opacity * 0.5f))
266   Операция — DrawContext.LayerId++
273   Если (ImageBrush.IsValid())
275     Вызывает DrawContext.DrawBox(static_cast<float>(Position.X), static_cast<float>(Position.Y), static_cast<float>(DesiredSize.X), static_cast<float>(DesiredSize.Y), ImageBrush.Get(), FLinearColor::White)
276     Операция — DrawContext.LayerId++
280   Перебор — for (const FDrawTextInfo& TextInfo : Texts)
282     Объявляет — float X = static_cast<float>(Position.X);
283     Выбор ветви — switch (TextInfo.Type)
285       Ветка FDrawTextType::Name
286         Обновляет X операцией += с ValueOffsetX - static_cast<float>(TextInfo.TextSize.X)
287         Выходит из ближайшего цикла или switch — break;
289       Ветка FDrawTextType::Value
290         Обновляет X операцией += с ValueOffsetX + NameValueDX
291         Выходит из ближайшего цикла или switch — break;
293       Ветка default
294         Обновляет X операцией += с TextInfo.X
296     Вызывает DrawContext.DrawText(X, static_cast<float>(Position.Y) + TextInfo.Y, TextInfo.Text, Font, TextInfo.Color.CopyWithNewOpacity(Opacity))
298   Операция — DrawContext.LayerId++
```

<a id="sym-981345"></a>

## FTrackHeader::FTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 25 · function

```
FTrackHeader::FTrackHeader(FBaseTimingTrack & InParentTrack)
```

AST · строки 25–32

```
26 Инициализирует — : ParentTrack(InParentTrack) , WhiteBrush(FInsightsStyle::Get().GetBrush("WhiteBrush")) , Font(FAppStyle::Get().GetFontStyle("SmallFont")) , FontScale(1.0f)
31 Вызывает Reset()
```

<a id="sym-981346"></a>

## FTrackHeader::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 36 · function

```
void FTrackHeader::Reset()
```

AST · строки 36–45

```
38 Записывает в Width значение 80.0f
39 Записывает в Height значение 14.0f
40 Записывает в bIsInBackground значение false
41 Записывает в bCanBeCollapsed значение false
42 Записывает в bIsCollapsed значение false
43 Записывает в TargetHoveredAnimPercent значение 0.0f
44 Записывает в CurrentHoveredAnimPercent значение 0.0f
```

<a id="sym-981347"></a>

## FTrackHeader::UpdateSize

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 49 · function

```
void FTrackHeader::UpdateSize()
```

AST · строки 49–59

```
51 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
52 Объявляет — const float TextWidth = static_cast<float>(FontMeasureService->Measure(ParentTrack.GetName(), Font, FontScale).X / FontScale);
54 Записывает в Width значение TextWidth + 4.0f
55 Если (bCanBeCollapsed)
57   Обновляет Width операцией += с 9.0f
```

<a id="sym-981348"></a>

## FTrackHeader::Update

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 63 · function

```
void FTrackHeader::Update(const ITimingTrackUpdateContext & InContext)
```

AST · строки 63–86

```
65 Если (CurrentHoveredAnimPercent != TargetHoveredAnimPercent)
67   Если (CurrentHoveredAnimPercent < TargetHoveredAnimPercent)
69     Объявляет — const float ShowAnimSpeed = 2 * InContext.GetDeltaTime();
70     Обновляет CurrentHoveredAnimPercent операцией += с ShowAnimSpeed
71     Если (CurrentHoveredAnimPercent > TargetHoveredAnimPercent)
73       Записывает в CurrentHoveredAnimPercent значение TargetHoveredAnimPercent
76   Иначе
78     Объявляет — const float HideAnimSpeed = 3 * InContext.GetDeltaTime();
79     Обновляет CurrentHoveredAnimPercent операцией -= с HideAnimSpeed
80     Если (CurrentHoveredAnimPercent < TargetHoveredAnimPercent)
82       Записывает в CurrentHoveredAnimPercent значение TargetHoveredAnimPercent
```

<a id="sym-981349"></a>

## FTrackHeader::PostUpdate

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 90 · function

```
void FTrackHeader::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 90–105

```
92 Объявляет — const float MouseX = static_cast<float>(Context.GetMousePosition().X);
93 Объявляет — const float MouseY = static_cast<float>(Context.GetMousePosition().Y);
95 Вызывает ParentTrack.SetHeaderHoveredState(MouseX < Width && MouseY < ParentTrack.GetPosY() + Height)
97 Если (ParentTrack.IsHovered())
99   Записывает в TargetHoveredAnimPercent значение 1.0f
101 Иначе
103   Записывает в TargetHoveredAnimPercent значение 0.0f
```

<a id="sym-981350"></a>

## FTrackHeader::Draw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 109 · function

```
void FTrackHeader::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 109–128

```
111 Если (bIsInBackground)
114   Если (!ParentTrack.IsHovered() || CurrentHoveredAnimPercent < 1.0f)
116     Вызывает DrawInternal(Context, true)
119 Иначе
121   Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
124   Вызывает DrawContext.DrawBox(0.0f, ParentTrack.GetPosY(), Context.GetViewport().GetWidth(), 1.0f, WhiteBrush, FLinearColor(0.05f, 0.05f, 0.05f, 1.0f))
126   Вызывает DrawInternal(Context, false)
```

<a id="sym-981351"></a>

## FTrackHeader::PostDraw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 132 · function

```
void FTrackHeader::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 132–142

```
134 Если (bIsInBackground)
137   Если (ParentTrack.IsHovered() || CurrentHoveredAnimPercent > 0.0f)
139     Вызывает DrawInternal(Context, false)
```

<a id="sym-981352"></a>

## FTrackHeader::DrawInternal

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.cpp, строка 146 · function

```
void FTrackHeader::DrawInternal(const ITimingTrackDrawContext & Context,bool bDrawBackgroundLayer) const
```

AST · строки 146–208

```
148 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
150 Объявляет — const float Opacity = bIsInBackground ? CurrentHoveredAnimPercent : 1.0f;
152 Если (!bDrawBackgroundLayer)
154   Вызывает DrawContext.DrawBox(0.0f, ParentTrack.GetPosY(), Width, Height, WhiteBrush, FLinearColor(0.04f, 0.04f, 0.04f, Opacity))
155   Операция — DrawContext.LayerId++
158 Объявляет — FLinearColor Color;
159 Если (bIsInBackground && (bDrawBackgroundLayer || CurrentHoveredAnimPercent == 0.0))
161   Записывает в Color значение FLinearColor(0.07f, 0.07f, 0.07f, 1.0f)
163 Иначе
163   Если (ParentTrack.IsHeaderHovered())
165     Записывает в Color значение FLinearColor(1.0f, 1.0f, 0.0f, Opacity)
167   Иначе
169     Записывает в Color значение FLinearColor(1.0f, 1.0f, 1.0f, Opacity)
173 Вызывает DrawContext.DrawText(2.0f, ParentTrack.GetPosY() + 1.0f, ParentTrack.GetName(), Font, Color)
175 Если (bCanBeCollapsed)
177   Объявляет — const float ArrowSizeX = 4.0f;
178   Объявляет — const float ArrowSizeY = 8.0f;
179   Объявляет — const float ArrowX = Width - ArrowSizeX - 4.0f;
180   Объявляет — const float ArrowY = ParentTrack.GetPosY() + 3.0f;
183   Если (bIsCollapsed)
187     Объявляет — TArray<FVector2D> Points = { FVector2D(ArrowX, ArrowY), FVector2D(ArrowX, ArrowY + ArrowSizeY), FVector2D(ArrowX + ArrowSizeX, ArrowY + ArrowSizeY / 2.0f), FVector2D(ArrowX, ArrowY) };
194     Вызывает FSlateDrawElement::MakeLines(DrawContext.ElementList, DrawContext.LayerId, DrawContext.Geometry.ToPaintGeometry(), Points, DrawContext.DrawEffects, Color, false, 1.0f)
196   Иначе
200     Цикл — for (float A = 1.0f; A < ArrowSizeY; A += 1.0f)
202       Вызывает DrawContext.DrawBox(ArrowX - 3.0f + ArrowSizeY - A, ArrowY + A - 1.0f, A, 1.0f, WhiteBrush, Color)
207 Операция — DrawContext.LayerId++
```

<a id="sym-981353"></a>

## FTrackHeader::FTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 16 · prototype

```
FTrackHeader::FTrackHeader(FBaseTimingTrack & InParentTrack)
```

[Разбор связанной реализации](symbols-0982.md#sym-981345)

<a id="sym-981354"></a>

## FTrackHeader::~FTrackHeader

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 17 · prototype

```
FTrackHeader::~FTrackHeader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-981355"></a>

## FTrackHeader::Reset

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 19 · prototype

```
void FTrackHeader::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981346)

<a id="sym-981356"></a>

## FTrackHeader::IsInBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 21 · function

```
bool FTrackHeader::IsInBackground() const
```

AST · строки 21–21

```
21 Возвращает bIsInBackground
```

<a id="sym-981357"></a>

## FTrackHeader::SetIsInBackground

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 22 · function

```
void FTrackHeader::SetIsInBackground(bool bOnOff)
```

Выполняет присваивание bIsInBackground из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в bIsInBackground значение bOnOff
```

<a id="sym-981358"></a>

## FTrackHeader::CanBeCollapsed

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 24 · function

```
bool FTrackHeader::CanBeCollapsed() const
```

AST · строки 24–24

```
24 Возвращает bCanBeCollapsed
```

<a id="sym-981359"></a>

## FTrackHeader::SetCanBeCollapsed

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 25 · function

```
void FTrackHeader::SetCanBeCollapsed(bool bOnOff)
```

Выполняет присваивание bCanBeCollapsed из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bCanBeCollapsed значение bOnOff
```

<a id="sym-981360"></a>

## FTrackHeader::IsCollapsed

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 27 · function

```
bool FTrackHeader::IsCollapsed() const
```

AST · строки 27–27

```
27 Возвращает bIsCollapsed
```

<a id="sym-981361"></a>

## FTrackHeader::SetIsCollapsed

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 28 · function

```
void FTrackHeader::SetIsCollapsed(bool bOnOff)
```

Выполняет присваивание bIsCollapsed из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bIsCollapsed значение bOnOff
```

<a id="sym-981362"></a>

## FTrackHeader::ToggleCollapsed

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 29 · function

```
void FTrackHeader::ToggleCollapsed()
```

AST · строки 29–29

```
29 Записывает в bIsCollapsed значение !bIsCollapsed
```

<a id="sym-981363"></a>

## FTrackHeader::UpdateSize

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 31 · prototype

```
void FTrackHeader::UpdateSize()
```

[Разбор связанной реализации](symbols-0982.md#sym-981347)

<a id="sym-981364"></a>

## FTrackHeader::Update

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 33 · prototype

```
void FTrackHeader::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981348)

<a id="sym-981365"></a>

## FTrackHeader::PostUpdate

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 34 · prototype

```
void FTrackHeader::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981349)

<a id="sym-981366"></a>

## FTrackHeader::Draw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 36 · prototype

```
void FTrackHeader::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981350)

<a id="sym-981367"></a>

## FTrackHeader::PostDraw

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 37 · prototype

```
void FTrackHeader::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981351)

<a id="sym-981368"></a>

## FTrackHeader::GetFontScale

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 39 · function

```
float FTrackHeader::GetFontScale() const
```

AST · строки 39–39

```
39 Возвращает FontScale
```

<a id="sym-981369"></a>

## FTrackHeader::SetFontScale

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 40 · function

```
void FTrackHeader::SetFontScale(float InFontScale)
```

Выполняет присваивание FontScale из InFontScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в FontScale значение InFontScale
```

<a id="sym-981370"></a>

## FTrackHeader::DrawInternal

Source/Developer/TraceInsights/Private/Insights/ViewModels/TrackHeader.h, строка 43 · prototype

```
void FTrackHeader::DrawInternal(const ITimingTrackDrawContext & Context,bool bDrawBackgroundLayer) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981352)

<a id="sym-981371"></a>

## SGraphSeriesListEntry::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 30 · function

```
SGraphSeriesListEntry::SLATE_BEGIN_ARGS(SGraphSeriesListEntry)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-981372"></a>

## SGraphSeriesListEntry::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 32 · function

```
SGraphSeriesListEntry::SLATE_ARGUMENT(TSharedPtr<FGraphSeries>,GraphSeries)
```

Границы Ctags · строки 32–47

```
42 Записывает в GraphTrack значение InArgs._GraphTrack
43 Записывает в GraphSeries значение InArgs._GraphSeries
44 Записывает в SearchText значение InArgs._SearchText
46 Вызывает STableRow<TSharedPtr<FGraphSeries>>::Construct(STableRow<TSharedPtr<FGraphSeries>>::FArguments(), InOwnerTable)
```

<a id="sym-981373"></a>

## SGraphSeriesListEntry::ConstructChildren

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 49 · function

```
void SGraphSeriesListEntry::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 49–93

```
51 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this](){ return GraphSeries.Pin()->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { GraphSeries.Pin()->SetVisibility(InCheckBoxState == ECheckBoxState::Checked); GraphSeries.Pin()->SetDirtyFlag(); GraphTrack.Pin()->SetDirtyFlag(); }) .Content() [ SNew(STextBlock) .Text(GraphSeries.Pin()->GetName()) .HighlightText(SearchText) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(12.0f) .HeightOverride(12.0f) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { return FSlateColor(GraphSeries.Pin()->GetColor()); }) .Image(FAppStyle::Get().GetBrush("Icons.FilledCircle")) ] ] ]
```

<a id="sym-981374"></a>

## SGraphSeriesListEntry::ConstructChildren::__anona5eb48260102

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 61 · function

```
SGraphSeriesListEntry::ConstructChildren::__anona5eb48260102()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает GraphSeries.Pin()->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-981375"></a>

## SGraphSeriesListEntry::ConstructChildren::__anona5eb48260202

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 63 · function

```
SGraphSeriesListEntry::ConstructChildren::__anona5eb48260202(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [this]
64 Вызывает GraphSeries.Pin()->SetVisibility(InCheckBoxState == ECheckBoxState::Checked)
65 Вызывает GraphSeries.Pin()->SetDirtyFlag()
66 Вызывает GraphTrack.Pin()->SetDirtyFlag()
```

<a id="sym-981376"></a>

## SGraphSeriesListEntry::ConstructChildren::__anona5eb48260302

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 88 · function

```
SGraphSeriesListEntry::ConstructChildren::__anona5eb48260302()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает FSlateColor(GraphSeries.Pin()->GetColor())
```

<a id="sym-981377"></a>

## SGraphSeriesList::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 109 · function

```
void SGraphSeriesList::Construct(const FArguments & InArgs,const TSharedRef<FGraphTrack> & InGraphTrack)
```

AST · строки 109–189

```
111 Записывает в GraphTrack значение InGraphTrack
113 Записывает в FilteredSeries значение InGraphTrack->GetSeries()
115 Записывает в ListView значение SNew(SListView<TSharedPtr<FGraphSeries>>) .IsFocusable(true) .SelectionMode(ESelectionMode::None) .ListItemsSource(&FilteredSeries) .OnGenerateRow(this, &SGraphSeriesList::OnGenerateRow)
121 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ // Checkbox for bulk operations SNew(SCheckBox) .IsChecked_Lambda([this]() { int32 NumVisible = 0; for (TSharedPtr<FGraphSeries> Series : FilteredSeries) { if (Series->IsVisible()) { NumVisible++; } } if (NumVisible == 0) { return ECheckBoxState::Unchecked; } else if (NumVisible == FilteredSeries.Num()) { return ECheckBoxState::Checked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked; for (TSharedPtr<FGraphSeries> Series : FilteredSeries) { Series->SetVisibility(bVisible); Series->SetDirtyFlag(); } GraphTrack.Pin()->SetDirtyFlag(); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ // Search box allows for filtering SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText){ SearchText = InText; RefreshFilter(); }) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, ListView.ToSharedRef()) [ ListView.ToSharedRef() ] ] ]
187 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox)
188 Вызывает FSlateApplication::Get().SetUserFocus(0, SearchBox)
```

<a id="sym-981378"></a>

## SGraphSeriesList::Construct::__anona5eb48260402

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 135 · function

```
SGraphSeriesList::Construct::__anona5eb48260402()
```

Лямбда AST · строки 135–155

```
134 Захват лямбды — [this]
136 Объявляет — int32 NumVisible = 0;
137 Перебор — for (TSharedPtr<FGraphSeries> Series : FilteredSeries)
139   Если (Series->IsVisible())
141     Операция — NumVisible++
145 Если (NumVisible == 0)
147   Возвращает ECheckBoxState::Unchecked
149 Иначе
149   Если (NumVisible == FilteredSeries.Num())
151     Возвращает ECheckBoxState::Checked
154 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-981379"></a>

## SGraphSeriesList::Construct::__anona5eb48260502

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 157 · function

```
SGraphSeriesList::Construct::__anona5eb48260502(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 157–166

```
156 Захват лямбды — [this]
158 Объявляет — const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked;
159 Перебор — for (TSharedPtr<FGraphSeries> Series : FilteredSeries)
161   Вызывает Series->SetVisibility(bVisible)
162   Вызывает Series->SetDirtyFlag()
165 Вызывает GraphTrack.Pin()->SetDirtyFlag()
```

<a id="sym-981380"></a>

## SGraphSeriesList::Construct::__anona5eb48260602

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 173 · function

```
SGraphSeriesList::Construct::__anona5eb48260602(const FText& InText)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Записывает в SearchText значение InText
173 Вызывает RefreshFilter()
```

<a id="sym-981381"></a>

## SGraphSeriesList::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 193 · function

```
TSharedRef<ITableRow> SGraphSeriesList::OnGenerateRow(TSharedPtr<FGraphSeries> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 193–199

```
195 Возвращает SNew(SGraphSeriesListEntry, OwnerTable) .GraphTrack(GraphTrack.Pin()) .GraphSeries(Item) .SearchText_Lambda([this](){ return SearchText; })
```

<a id="sym-981382"></a>

## SGraphSeriesList::OnGenerateRow::__anona5eb48260702

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 198 · function

```
SGraphSeriesList::OnGenerateRow::__anona5eb48260702()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Возвращает SearchText
```

<a id="sym-981383"></a>

## SGraphSeriesList::RefreshFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.cpp, строка 203 · function

```
void SGraphSeriesList::RefreshFilter()
```

AST · строки 203–216

```
205 Вызывает FilteredSeries.Reset()
207 Перебор — for (TSharedPtr<FGraphSeries> Series : GraphTrack.Pin()->GetSeries())
209   Если (SearchText.IsEmpty() || Series->GetName().ToString().Contains(SearchText.ToString()))
211     Вызывает FilteredSeries.Add(Series)
215 Вызывает ListView->RequestListRefresh()
```

<a id="sym-981384"></a>

## SGraphSeriesList::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.h, строка 17 · function

```
SGraphSeriesList::SLATE_BEGIN_ARGS(SGraphSeriesList)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-981385"></a>

## SGraphSeriesList::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.h, строка 19 · prototype

```
SGraphSeriesList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-981386"></a>

## SGraphSeriesList::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.h, строка 25 · prototype

```
TSharedRef<ITableRow> SGraphSeriesList::OnGenerateRow(TSharedPtr<FGraphSeries> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0982.md#sym-981381)

Комментарий исходника

```
Generate a row for the list
```

<a id="sym-981387"></a>

## SGraphSeriesList::RefreshFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/SGraphSeriesList.h, строка 28 · prototype

```
void SGraphSeriesList::RefreshFilter()
```

[Разбор связанной реализации](symbols-0982.md#sym-981383)

Комментарий исходника

```
Refresh the list as the filter has changed
```

<a id="sym-981388"></a>

## SInsightsSettings::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 31 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SInsightsSettings::Construct(const FArguments & InArgs)
```

AST · строки 31–69

```
33 Записывает в OnClose значение InArgs._OnClose
34 Записывает в SettingPtr значение InArgs._SettingPtr
36 Объявляет — const TSharedRef<SGridPanel> SettingsGrid = SNew(SGridPanel);
37 Объявляет — int32 CurrentRowPos = 0;
39 Вызывает AddTitle(LOCTEXT("SettingsTitle","Unreal Insights - Settings"), SettingsGrid, CurrentRowPos)
40 Вызывает AddSeparator(SettingsGrid, CurrentRowPos)
41 Вызывает AddHeader(LOCTEXT("TimingProfilerTitle","Timing Insights - defaults (applies when a new analysis session starts)"), SettingsGrid, CurrentRowPos)
42 Вызывает AddOption ( LOCTEXT("bAutoHideEmptyTracks_T","Auto hide empty CPU/GPU tracks in Timing View"), LOCTEXT("bAutoHideEmptyTracks_TT","If enabled, the empty CPU/GPU tracks will be hidden in the Timing View."), SettingPtr->bAutoHideEmptyTracks, SettingPtr->GetDefaults().bAutoHideEmptyTracks, SettingsGrid, CurrentRowPos )
51 Вызывает AddOption ( LOCTEXT("bAutoZoomOnFrameSelection_T", "Auto zoom on frame selection"), LOCTEXT("bAutoZoomOnFrameSelection_TT", "If enabled, the Timing View will also be zoomed when a new frame is selected in the Frames track."), SettingPtr->bAutoZoomOnFrameSelection, SettingPtr->GetDefaults().bAutoZoomOnFrameSelection, SettingsGrid, CurrentRowPos )
60 Вызывает AddSeparator(SettingsGrid, CurrentRowPos)
61 Вызывает AddFooter(SettingsGrid, CurrentRowPos)
63 Операция — ChildSlot [ SettingsGrid ]
68 Вызывает SettingPtr->EnterEditMode()
```

<a id="sym-981389"></a>

## SInsightsSettings::AddTitle

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 73 · function

```
void SInsightsSettings::AddTitle(const FText & TitleText,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

AST · строки 73–83

```
75 Операция — Grid->AddSlot(0, RowPos++) .Padding(2.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .Text(TitleText) ]
82 Операция — RowPos++
```

<a id="sym-981390"></a>

## SInsightsSettings::AddSeparator

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 87 · function

```
void SInsightsSettings::AddSeparator(const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

AST · строки 87–97

```
89 Операция — Grid->AddSlot(0, RowPos++) .Padding(2.0f) .ColumnSpan(2) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ]
96 Операция — RowPos++
```

<a id="sym-981391"></a>

## SInsightsSettings::AddHeader

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 101 · function

```
void SInsightsSettings::AddHeader(const FText & HeaderText,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

AST · строки 101–111

```
103 Операция — Grid->AddSlot(0, RowPos++) .Padding(2.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Font.Large.Bold")) .Text(HeaderText) ]
110 Операция — RowPos++
```

<a id="sym-981392"></a>

## SInsightsSettings::AddOption

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 115 · function

```
void SInsightsSettings::AddOption(const FText & OptionName,const FText & OptionDesc,bool & Value,const bool & Default,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

AST · строки 115–164

```
117 Операция — Grid->AddSlot(0, RowPos) .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(OptionName) .ToolTipText(OptionDesc) ]
127 Операция — Grid->AddSlot(1, RowPos) .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SInsightsSettings::OptionValue_IsChecked, (const bool*)&Value) .OnCheckStateChanged(this, &SInsightsSettings::OptionValue_OnCheckStateChanged, (bool*)&Value) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to default")) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) .ContentPadding(0.0f) .Visibility(this, &SInsightsSettings::OptionDefault_GetDiffersFromDefaultAsVisibility, (const bool*)&Value, (const bool*)&Default) .OnClicked(this, &SInsightsSettings::OptionDefault_OnClicked, (bool*)&Value, (const bool*)&Default) .Content() [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.DiffersFromDefault")) ] ] ]
163 Операция — RowPos++
```

<a id="sym-981393"></a>

## SInsightsSettings::AddFooter

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 168 · function

```
void SInsightsSettings::AddFooter(const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

AST · строки 168–235

```
170 Операция — Grid->AddSlot(0, RowPos) .Padding(2.0f) .ColumnSpan(2) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .MaxWidth(132) .HAlign(HAlign_Center) [ SNew(SButton) .OnClicked(this, &SInsightsSettings::SaveAndClose_OnClicked) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Save")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SaveAndCloseTitle","Save and close")) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .MaxWidth(132) .HAlign(HAlign_Center) [ SNew(SButton) .OnClicked(this, &SInsightsSettings::ResetToDefaults_OnClicked) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.ResetToDefault")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ResetToDefaultsTitle","Reset to defaults")) ] ] ] ]
234 Операция — RowPos++
```

<a id="sym-981394"></a>

## SInsightsSettings::SaveAndClose_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 241 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SInsightsSettings::SaveAndClose_OnClicked()
```

AST · строки 241–248

```
243 Вызывает OnClose.ExecuteIfBound()
244 Вызывает SettingPtr->ExitEditMode()
245 Вызывает SettingPtr->SaveToConfig()
247 Возвращает FReply::Handled()
```

<a id="sym-981395"></a>

## SInsightsSettings::ResetToDefaults_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 252 · function

```
FReply SInsightsSettings::ResetToDefaults_OnClicked()
```

AST · строки 252–257

```
254 Вызывает SettingPtr->ResetToDefaults()
256 Возвращает FReply::Handled()
```

<a id="sym-981396"></a>

## SInsightsSettings::OptionValue_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 261 · function

```
void SInsightsSettings::OptionValue_OnCheckStateChanged(ECheckBoxState CheckBoxState,bool * ValuePtr)
```

AST · строки 261–264

```
263 Записывает в *ValuePtr значение CheckBoxState == ECheckBoxState::Checked ? true : false
```

<a id="sym-981397"></a>

## SInsightsSettings::OptionValue_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 268 · function

```
ECheckBoxState SInsightsSettings::OptionValue_IsChecked(const bool * ValuePtr) const
```

AST · строки 268–271

```
270 Возвращает *ValuePtr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-981398"></a>

## SInsightsSettings::OptionDefault_GetDiffersFromDefaultAsVisibility

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 275 · function

```
EVisibility SInsightsSettings::OptionDefault_GetDiffersFromDefaultAsVisibility(const bool * ValuePtr,const bool * DefaultPtr) const
```

AST · строки 275–278

```
277 Возвращает *ValuePtr != *DefaultPtr ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-981399"></a>

## SInsightsSettings::OptionDefault_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.cpp, строка 282 · function

```
FReply SInsightsSettings::OptionDefault_OnClicked(bool * ValuePtr,const bool * DefaultPtr)
```

AST · строки 282–287

```
284 Записывает в *ValuePtr значение *DefaultPtr
286 Возвращает FReply::Handled()
```

<a id="sym-981400"></a>

## SInsightsSettings::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 19 · function

```
SInsightsSettings::SLATE_BEGIN_ARGS(SInsightsSettings)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-981401"></a>

## SInsightsSettings::SLATE_EVENT

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 20 · prototype

```
SInsightsSettings::SLATE_EVENT(FSimpleDelegate,OnClose)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-981402"></a>

## SInsightsSettings::AddTitle

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 32 · prototype

```
void SInsightsSettings::AddTitle(const FText & TitleText,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981389)

<a id="sym-981403"></a>

## SInsightsSettings::AddSeparator

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 33 · prototype

```
void SInsightsSettings::AddSeparator(const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981390)

<a id="sym-981404"></a>

## SInsightsSettings::AddHeader

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 34 · prototype

```
void SInsightsSettings::AddHeader(const FText & HeaderText,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981391)

<a id="sym-981405"></a>

## SInsightsSettings::AddOption

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 35 · prototype

```
void SInsightsSettings::AddOption(const FText & OptionName,const FText & OptionDesc,bool & Value,const bool & Default,const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981392)

<a id="sym-981406"></a>

## SInsightsSettings::AddFooter

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 36 · prototype

```
void SInsightsSettings::AddFooter(const TSharedRef<SGridPanel> & Grid,int32 & RowPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981393)

<a id="sym-981407"></a>

## SInsightsSettings::SaveAndClose_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 38 · prototype

```
FReply SInsightsSettings::SaveAndClose_OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-981408"></a>

## SInsightsSettings::ResetToDefaults_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 39 · prototype

```
FReply SInsightsSettings::ResetToDefaults_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981395)

<a id="sym-981409"></a>

## SInsightsSettings::OptionDefault_GetDiffersFromDefaultAsVisibility

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 41 · prototype

```
EVisibility SInsightsSettings::OptionDefault_GetDiffersFromDefaultAsVisibility(const bool * ValuePtr,const bool * DefaultPtr) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981398)

<a id="sym-981410"></a>

## SInsightsSettings::OptionDefault_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 42 · prototype

```
FReply SInsightsSettings::OptionDefault_OnClicked(bool * ValuePtr,const bool * DefaultPtr)
```

[Разбор связанной реализации](symbols-0982.md#sym-981399)

<a id="sym-981411"></a>

## SInsightsSettings::OptionValue_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 44 · prototype

```
void SInsightsSettings::OptionValue_OnCheckStateChanged(ECheckBoxState CheckBoxState,bool * ValuePtr)
```

[Разбор связанной реализации](symbols-0982.md#sym-981396)

<a id="sym-981412"></a>

## SInsightsSettings::OptionValue_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SInsightsSettings.h, строка 45 · prototype

```
ECheckBoxState SInsightsSettings::OptionValue_IsChecked(const bool * ValuePtr) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981397)

<a id="sym-981413"></a>

## UE::Insights::FLogViewCommands::FLogViewCommands

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 57 · function

```
UE::Insights::FLogViewCommands::FLogViewCommands()
```

AST · строки 57–64

```
58 Инициализирует — : TCommands<FLogViewCommands>( TEXT("LogViewCommands"), NSLOCTEXT("Contexts", "LogViewCommands", "Insights - Log View"), NAME_None, FInsightsStyle::GetStyleSetName())
63 Пустое тело функции.
```

<a id="sym-981414"></a>

## UE::Insights::FLogViewCommands::~FLogViewCommands

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 66 · function

```
UE::Insights::FLogViewCommands::~FLogViewCommands()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-981415"></a>

## UE::Insights::FLogViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 72 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::FLogViewCommands::RegisterCommands()
```

AST · строки 72–135

```
74 Вызывает UI_COMMAND(Command_HideSelectedCategory, "Hide Category", "Hides the selected log category.", EUserInterfaceActionType::Button, FInputChord())
80 Вызывает UI_COMMAND(Command_ShowOnlySelectedCategory, "Show Only Selected Category", "Shows only the selected log category (hides all other log categories).", EUserInterfaceActionType::Button, FInputChord())
86 Вызывает UI_COMMAND(Command_ShowAllCategories, "Show All Categories", "Resets the category filter (shows all log categories).", EUserInterfaceActionType::Button, FInputChord())
92 Вызывает UI_COMMAND(Command_ToggleTimeFormat, "Toggle Time Format", "Toggles between Relative and Real Time Formats.", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(Command_CopySelected, "Copy", "Copies the selected log (with all its properties) to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
104 Вызывает UI_COMMAND(Command_CopyMessage, "Copy Message", "Copies the message text of the selected log to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::C))
110 Вызывает UI_COMMAND(Command_CopyRange, "Copy Range", "Copies all the logs in the selected time range (highlighted in blue) to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
116 Вызывает UI_COMMAND(Command_CopyAll, "Copy All", "Copies all the (filtered) logs to clipboard.", EUserInterfaceActionType::Button, FInputChord())
121 Вызывает UI_COMMAND(Command_SaveRange, "Save Range As...", "Saves all the logs in the selected time range (highlighted in blue) to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S))
126 Вызывает UI_COMMAND(Command_SaveAll, "Save All As...", "Saves all the (filtered) logs to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord())
131 Вызывает UI_COMMAND(Command_OpenSource, "Open Source", "Opens the source file of the selected message in the registered IDE.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-981416"></a>

## UE::Insights::SLogMessageRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 157 · function

```
UE::Insights::SLogMessageRow::SLATE_BEGIN_ARGS(SLogMessageRow)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-981417"></a>

## UE::Insights::SLogMessageRow::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 168 · function

```
void UE::Insights::SLogMessageRow::Construct(const FArguments & InArgs,TSharedPtr<FLogMessage> InLogMessage,TSharedRef<SLogView> InParentWidget,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 168–186

```
170 Записывает в WeakLogMessage значение MoveTemp(InLogMessage)
171 Записывает в WeakParentWidget значение InParentWidget
173 Вызывает SMultiColumnTableRow<TSharedPtr<FLogMessage>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
175 Объявляет — TSharedRef<SWidget> Row = ChildSlot.GetChildAt(0);
177 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FInsightsStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SLogMessageRow::GetBackgroundColor) [ Row ] ]
```

<a id="sym-981418"></a>

## UE::Insights::SLogMessageRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 189 · function

```
TSharedRef<SWidget> UE::Insights::SLogMessageRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 189–272

```
191 Если (ColumnName == LogViewColumns::IdColumnName)
193   Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetIndex) ]
200 Иначе
200   Если (ColumnName == LogViewColumns::SessionTimeColumnName)
202     Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetTime) .ColorAndOpacity(this, &SLogMessageRow::GetColorAndOpacity) ]
210   Иначе
210     Если (ColumnName == LogViewColumns::RealTimeColumnName)
212       Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetTime) .ColorAndOpacity(this, &SLogMessageRow::GetColorAndOpacity) ]
220     Иначе
220       Если (ColumnName == LogViewColumns::VerbosityColumnName)
222         Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetVerbosity) .ColorAndOpacity(this, &SLogMessageRow::GetColorByVerbosity) ]
230       Иначе
230         Если (ColumnName == LogViewColumns::CategoryColumnName)
232           Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetCategory) .ColorAndOpacity(this, &SLogMessageRow::GetColorByCategory) ]
240         Иначе
240           Если (ColumnName == LogViewColumns::MessageColumnName)
242             Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetMessage) .HighlightText(this, &SLogMessageRow::GetMessageHighlightText) ]
250           Иначе
250             Если (ColumnName == LogViewColumns::FileColumnName)
252               Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetFile) ]
259             Иначе
259               Если (ColumnName == LogViewColumns::LineColumnName)
261                 Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SLogMessageRow::GetLine) ]
268               Иначе
270                 Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-981419"></a>

## UE::Insights::SLogMessageRow::GetBackgroundColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 274 · function

```
FSlateColor UE::Insights::SLogMessageRow::GetBackgroundColor() const
```

AST · строки 274–295

```
276 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
277 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
278 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
280   Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = ParentWidgetPin->GetSelectedLogMessage();
281   Если (!SelectedLogMessage || SelectedLogMessage->GetIndex() != LogMessagePin->GetIndex())
283     Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
284     Объявляет — const double Time = CacheEntry.GetTime();
286     Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = ParentWidgetPin->GetTimingView();
287     Если (TimingView && TimingView->IsTimeSelectedInclusive(Time))
289       Возвращает FSlateColor(FLinearColor(0.25f, 0.5f, 1.0f, 0.25f))
294 Возвращает FSlateColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-981420"></a>

## UE::Insights::SLogMessageRow::GetColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 297 · function

```
FSlateColor UE::Insights::SLogMessageRow::GetColorAndOpacity() const
```

AST · строки 297–346

```
299 Объявляет — bool IsSelected = false;
301 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
302 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
303 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
305   Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = ParentWidgetPin->GetSelectedLogMessage();
306   Если (SelectedLogMessage && SelectedLogMessage->GetIndex() == LogMessagePin->GetIndex())
308     Записывает в IsSelected значение true
311   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
312   Объявляет — const double Time = CacheEntry.GetTime();
315   Если (LogMessagePin->GetIndex() > 0)
317     Объявляет — FLogMessageRecord& PrevCacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex() - 1);
318     Если (Time < PrevCacheEntry.GetTime())
320       Возвращает FSlateColor(FLinearColor(1.0f, 0.3f, 0.3f, 1.0f))
324   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = ParentWidgetPin->GetTimingView();
325   Если (TimingView && TimingView->IsTimeSelectedInclusive(Time))
327     Если (IsSelected)
329       Возвращает FSlateColor(FLinearColor(0.0f, 0.05f, 0.2f, 1.0f))
331     Иначе
333       Возвращает FSlateColor(FLinearColor(0.4f, 0.8f, 1.6f, 1.0f))
338 Если (IsSelected)
340   Возвращает FSlateColor(FLinearColor::Black)
342 Иначе
344   Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-981421"></a>

## UE::Insights::SLogMessageRow::GetIndex

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 348 · function

```
FText UE::Insights::SLogMessageRow::GetIndex() const
```

AST · строки 348–361

```
350 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
351 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
352 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
354   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
355   Возвращает CacheEntry.GetIndexAsText()
357 Иначе
359   Возвращает FText()
```

<a id="sym-981422"></a>

## UE::Insights::SLogMessageRow::GetTime

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 363 · function

```
FText UE::Insights::SLogMessageRow::GetTime() const
```

AST · строки 363–377

```
365 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
366 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
367 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
369   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
370   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
371   Возвращает ParentWidgetPin->IsUsingRelativeTime() ? CacheEntry.GetTimeAsText() : CacheEntry.GetAbsoluteDateTime(Session->GetBaseDateTime())
373 Иначе
375   Возвращает FText()
```

<a id="sym-981423"></a>

## UE::Insights::SLogMessageRow::GetVerbosity

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 379 · function

```
FText UE::Insights::SLogMessageRow::GetVerbosity() const
```

AST · строки 379–392

```
381 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
382 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
383 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
385   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
386   Возвращает CacheEntry.GetVerbosityAsText()
388 Иначе
390   Возвращает FText()
```

<a id="sym-981424"></a>

## UE::Insights::SLogMessageRow::GetColorByVerbosity

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 394 · function

```
FSlateColor UE::Insights::SLogMessageRow::GetColorByVerbosity() const
```

AST · строки 394–410

```
396 Если (IsSelected())
397   Возвращает FSlateColor(FLinearColor::Black)
399 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
400 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
401 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
403   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
404   Возвращает FSlateColor(TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity(CacheEntry.GetVerbosity()))
406 Иначе
408   Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-981425"></a>

## UE::Insights::SLogMessageRow::GetCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 412 · function

```
FText UE::Insights::SLogMessageRow::GetCategory() const
```

AST · строки 412–425

```
414 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
415 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
416 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
418   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
419   Возвращает CacheEntry.GetCategoryAsText()
421 Иначе
423   Возвращает FText()
```

<a id="sym-981426"></a>

## UE::Insights::SLogMessageRow::GetColorByCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 427 · function

```
FSlateColor UE::Insights::SLogMessageRow::GetColorByCategory() const
```

AST · строки 427–443

```
429 Если (IsSelected())
430   Возвращает FSlateColor(FLinearColor::Black)
432 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
433 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
434 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
436   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
437   Возвращает FSlateColor(TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory(CacheEntry.GetCategory()))
439 Иначе
441   Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-981427"></a>

## UE::Insights::SLogMessageRow::GetMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 445 · function

```
FText UE::Insights::SLogMessageRow::GetMessage() const
```

AST · строки 445–458

```
447 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
448 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
449 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
451   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
452   Возвращает CacheEntry.GetMessageAsText()
454 Иначе
456   Возвращает FText()
```

<a id="sym-981428"></a>

## UE::Insights::SLogMessageRow::GetMessageHighlightText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 460 · function

```
FText UE::Insights::SLogMessageRow::GetMessageHighlightText() const
```

AST · строки 460–471

```
462 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
463 Если (ParentWidgetPin.IsValid())
465   Возвращает ParentWidgetPin->GetFilterText()
467 Иначе
469   Возвращает FText()
```

<a id="sym-981429"></a>

## UE::Insights::SLogMessageRow::GetFile

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 473 · function

```
FText UE::Insights::SLogMessageRow::GetFile() const
```

AST · строки 473–486

```
475 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
476 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
477 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
479   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
480   Возвращает CacheEntry.GetFileAsText()
482 Иначе
484   Возвращает FText()
```

<a id="sym-981430"></a>

## UE::Insights::SLogMessageRow::GetLine

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 488 · function

```
FText UE::Insights::SLogMessageRow::GetLine() const
```

AST · строки 488–501

```
490 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
491 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
492 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
494   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
495   Возвращает CacheEntry.GetLineAsText()
497 Иначе
499   Возвращает FText()
```

<a id="sym-981431"></a>

## UE::Insights::SLogMessageRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 503 · function

```
FText UE::Insights::SLogMessageRow::GetRowToolTip() const
```

AST · строки 503–516

```
505 Объявляет — TSharedPtr<SLogView> ParentWidgetPin = WeakParentWidget.Pin();
506 Объявляет — TSharedPtr<FLogMessage> LogMessagePin = WeakLogMessage.Pin();
507 Если (ParentWidgetPin.IsValid() && LogMessagePin.IsValid())
509   Объявляет — FLogMessageRecord& CacheEntry = ParentWidgetPin->GetCache().Get(LogMessagePin->GetIndex());
510   Возвращает CacheEntry.ToDisplayString()
512 Иначе
514   Возвращает FText()
```

<a id="sym-981432"></a>

## UE::Insights::SLogView::SLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 527 · function

```
UE::Insights::SLogView::SLogView()
```

AST · строки 527–539

```
528 Инициализирует — : Filter(*TimingProfiler::FTimingProfilerManager::Get()->GetLogFilter()) , FilteringStartIndex(0) , FilteringEndIndex(0) , FilteringChangeNumber(0) , bIsFilteringAsyncTaskCancelRequested(false) , TotalNumCategories(0) , TotalNumMessages(0) , TotalNumInserts(0) , bIsDirty(false) , bUseRelativeTime(true)
538 Пустое тело функции.
```

<a id="sym-981433"></a>

## UE::Insights::SLogView::~SLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 543 · function

```
UE::Insights::SLogView::~SLogView()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает Reset()
```

<a id="sym-981434"></a>

## UE::Insights::SLogView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 550 · function

```
void UE::Insights::SLogView::Reset()
```

AST · строки 550–593

```
554 Вызывает FilterTextBox->SetText(FText::GetEmpty())
556 Вызывает Filter.Reset()
557 Записывает в FilterChangeNumber значение 0
559 Записывает в FilteringStartIndex значение 0
560 Записывает в FilteringEndIndex значение 0
561 Записывает в FilteringChangeNumber значение 0
564 Если (FilteringAsyncTask.IsValid())
566   Если (!FilteringAsyncTask->Cancel())
568     Записывает в bIsFilteringAsyncTaskCancelRequested значение true
569     Вызывает FilteringAsyncTask->EnsureCompletion()
571   Вызывает FilteringAsyncTask.Reset()
577 Записывает в TotalNumCategories значение 0
578 Записывает в TotalNumMessages значение 0
579 Записывает в TotalNumInserts значение 0
581 Записывает в bIsDirty значение false
582 Вызывает DirtyStopwatch.Stop()
584 Записывает в StatsText значение FText::GetEmpty()
586 Вызывает Cache.Reset()
588 Вызывает FilteredMessages.Reset()
590 Записывает в bUseRelativeTime значение true
592 Вызывает ListView->RebuildList()
```

<a id="sym-981435"></a>

## UE::Insights::SLogView::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 598 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SLogView::Construct(const FArguments & InArgs)
```

AST · строки 598–732

```
600 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
603 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
604 Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "SecondaryToolbar")
606 Вызывает ToolbarBuilder.BeginSection("Filters")
609 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SLogView::MakeVerbosityThresholdMenu), LOCTEXT("VerbosityThresholdText", "Verbosity Threshold"), LOCTEXT("VerbosityThresholdToolTip", "Filter log messages by verbosity threshold."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false )
619 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SLogView::MakeCategoryFilterMenu), LOCTEXT("CategoryFilterText", "Category Filter"), LOCTEXT("CategoryFilterToolTip", "Filter log messages by category."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false )
629 Вызывает ToolbarBuilder.AddWidget( SAssignNew(FilterTextBox, SSearchBox) .HintText(LOCTEXT("FilterTextBoxHint", "Search log messages")) .ToolTipText(LOCTEXT("FilterTextBoxToolTip", "Type here to filter the list of log messages.")) .OnTextChanged(this, &SLogView::FilterTextBox_OnTextChanged) )
637 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SLogView::GetStatsText) .ColorAndOpacity(this, &SLogView::GetStatsTextColor) ] )
648 Вызывает ToolbarBuilder.EndSection()
650 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f)) [ ToolbarBuilder.MakeWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) .VAlign(VAlign_Fill) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(ListView, SListView<TSharedPtr<FLogMessage>>) .ExternalScrollbar(ExternalScrollbar) .FixedLineScrollOffset(0.0) .SelectionMode(ESelectionMode::Single) .OnMouseButtonClick(this, &SLogView::OnMouseButtonClick) .OnSelectionChanged(this, &SLogView::OnSelectionChanged) .ListItemsSource(&FilteredMessages) .OnGenerateRow(this, &SLogView::OnGenerateRow) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SLogView::ListView_GetContextMenu)) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(LogViewColumns::IdColumnName) .ManualWidth(60.0f) .DefaultLabel(LOCTEXT("IdColumn", "Index")) + SHeaderRow::Column(LogViewColumns::SessionTimeColumnName) .ManualWidth(100.0f) .DefaultLabel(GetTimeFormatColumnName()) + SHeaderRow::Column(LogViewColumns::VerbosityColumnName) .ManualWidth(80.0f) .DefaultLabel(LOCTEXT("VerbosityColumn", "Verbosity")) + SHeaderRow::Column(LogViewColumns::CategoryColumnName) .ManualWidth(120.0f) .DefaultLabel(LOCTEXT("CategoryColumn", "Category")) + SHeaderRow::Column(LogViewColumns::MessageColumnName) .ManualWidth(880.0f) .DefaultLabel(LOCTEXT("MessageColumn", "Message")) + SHeaderRow::Column(LogViewColumns::FileColumnName) .ManualWidth(600.0f) .DefaultLabel(LOCTEXT("FileColumn", "File")) + SHeaderRow::Column(LogViewColumns::LineColumnName) .ManualWidth(60.0f) .DefaultLabel(LOCTEXT("LineColumn", "Line")) ) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ ExternalScrollbar.ToSharedRef() ] ] ]
731 Вызывает InitCommandList()
```

<a id="sym-981436"></a>

## UE::Insights::SLogView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 737 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> UE::Insights::SLogView::OnGenerateRow(TSharedPtr<FLogMessage> InLogMessage,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 737–741

```
740 Возвращает SNew(SLogMessageRow, InLogMessage, SharedThis(this), OwnerTable)
```

<a id="sym-981437"></a>

## UE::Insights::SLogView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 745 · function

```
void UE::Insights::SLogView::InitCommandList()
```

AST · строки 745–760

```
747 Вызывает FLogViewCommands::Register()
748 Записывает в CommandList значение MakeShared<FUICommandList>()
749 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_HideSelectedCategory, FExecuteAction::CreateSP(this, &SLogView::HideSelectedCategory), FCanExecuteAction::CreateSP(this, &SLogView::CanHideSelectedCategory))
750 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_ShowOnlySelectedCategory, FExecuteAction::CreateSP(this, &SLogView::ShowOnlySelectedCategory), FCanExecuteAction::CreateSP(this, &SLogView::CanShowOnlySelectedCategory))
751 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_ShowAllCategories, FExecuteAction::CreateSP(this, &SLogView::ShowAllCategories), FCanExecuteAction::CreateSP(this, &SLogView::CanShowAllCategories))
752 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_ToggleTimeFormat, FExecuteAction::CreateSP(this, &SLogView::ToggleTimeFormat), FCanExecuteAction::CreateSP(this, &SLogView::CanToggleTimeFormat))
753 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_CopySelected, FExecuteAction::CreateSP(this, &SLogView::CopySelected), FCanExecuteAction::CreateSP(this, &SLogView::CanCopySelected))
754 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_CopyMessage, FExecuteAction::CreateSP(this, &SLogView::CopyMessage), FCanExecuteAction::CreateSP(this, &SLogView::CanCopyMessage))
755 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_CopyRange, FExecuteAction::CreateSP(this, &SLogView::CopyRange), FCanExecuteAction::CreateSP(this, &SLogView::CanCopyRange))
756 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_CopyAll, FExecuteAction::CreateSP(this, &SLogView::CopyAll), FCanExecuteAction::CreateSP(this, &SLogView::CanCopyAll))
757 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_SaveRange, FExecuteAction::CreateSP(this, &SLogView::SaveRange), FCanExecuteAction::CreateSP(this, &SLogView::CanSaveRange))
758 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_SaveAll, FExecuteAction::CreateSP(this, &SLogView::SaveAll), FCanExecuteAction::CreateSP(this, &SLogView::CanSaveAll))
759 Вызывает CommandList->MapAction(FLogViewCommands::Get().Command_OpenSource, FExecuteAction::CreateSP(this, &SLogView::OpenSource), FCanExecuteAction::CreateSP(this, &SLogView::CanOpenSource))
```

<a id="sym-981438"></a>

## UE::Insights::SLogView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 764 · function

```
void UE::Insights::SLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 764–1008

```
766 Вызывает LLM_SCOPE_BYTAG(Insights)
768 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
770 Вызывает Cache.SetSession(Session)
772 Объявляет — int32 LogProviderNumCategories = 0;
773 Объявляет — int32 LogProviderNumMessages = 0;
774 Объявляет — int32 LogProviderNumInserts = 0;
776 Если (Session.IsValid())
778   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
779   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
781   Записывает в LogProviderNumCategories значение static_cast<int32>(LogProvider.GetCategoryCount())
782   Записывает в LogProviderNumMessages значение static_cast<int32>(LogProvider.GetMessageCount())
783   Записывает в LogProviderNumInserts значение static_cast<int32>(LogProvider.GetInsertCount())
786 Если (LogProviderNumCategories != TotalNumCategories)
788   Объявляет — TSet<FName> Categories;
789   Объявляет — TMap<FName, int32> DuplicatedCategories;
791   Если (Session.IsValid())
793     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
794     Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
797     Записывает в LogProviderNumCategories значение static_cast<int32>(LogProvider.GetCategoryCount())
799     Вызывает LogProvider.EnumerateCategories([&Categories, &DuplicatedCategories](const TraceServices::FLogCategoryInfo& Category) { FStringView CategoryStr(Category.Name); if (CategoryStr.StartsWith(TEXT("Log"))) { CategoryStr.RightChopInline(3); } FName CategoryName(CategoryStr); if (Categories.Contains(CategoryName)) { int32* CountPtr = DuplicatedCategories.Find(CategoryName); if (CountPtr) { ++(*CountPtr); } else { DuplicatedCategories.Add(CategoryName, 1); } } else { Categories.Add(CategoryName); } })
826   Записывает в TotalNumCategories значение LogProviderNumCategories
827   Вызывает UE_LOGF(TraceInsights, Log, "[LogView] Total Log Categories: %d", TotalNumCategories)
829   Вызывает Filter.SyncAvailableCategories(Categories)
830   Объявляет — const int32 NumAvailableLogCategories = Filter.GetAvailableLogCategories().Num();
831   Если (DuplicatedCategories.Num() > 0)
833     Вызывает UE_LOGF(TraceInsights, Warning, "[LogView] Duplicated Log Categories: %d (+%dx)", DuplicatedCategories.Num(), TotalNumCategories - NumAvailableLogCategories)
834     Перебор — for (const auto& KV : DuplicatedCategories)
836       Вызывает UE_LOGF(TraceInsights, Log, "[LogView]    \"%ls\" (+%dx)", *KV.Key.GetPlainNameString(), KV.Value)
839   Вызывает UE_LOGF(TraceInsights, Log, "[LogView] Unique Log Categories: %d", NumAvailableLogCategories)
841   Вызывает FilteredMessages.Reset()
842   Записывает в TotalNumMessages значение 0
843   Записывает в bIsDirty значение true
844   Вызывает DirtyStopwatch.Start()
847 Если (LogProviderNumInserts != TotalNumInserts)
849   Записывает в TotalNumInserts значение LogProviderNumInserts
850   Вызывает Cache.Reset()
853 Если (LogProviderNumMessages != TotalNumMessages)
855   Записывает в bIsDirty значение true
856   Вызывает DirtyStopwatch.Start()
858   Если (LogProviderNumMessages > TotalNumMessages)
860     Если (Filter.IsFilterSet())
863       Если (!FilteringAsyncTask.IsValid())
865         Вызывает FilteringStopwatch.Restart()
867         Записывает в bIsFilteringAsyncTaskCancelRequested значение false
868         Записывает в FilteringStartIndex значение TotalNumMessages
869         Записывает в FilteringEndIndex значение LogProviderNumMessages
870         Записывает в FilteringChangeNumber значение Filter.GetChangeNumber()
871         Записывает в FilteringAsyncTask значение MakeUnique<FAsyncTask<FLogFilteringAsyncTask>>(FilteringStartIndex, FilteringEndIndex, Filter, SharedThis(this))
872         Ветка препроцессора — #if !WITH_EDITOR
873           Вызывает UE_LOGF(TraceInsights, Log, "[LogView] Start async task for filtering by%ls%ls%ls (\"%ls\") (%d to %d)", Filter.IsFilterSetByVerbosity() ? TEXT(" Verbosity,") : TEXT(""), Filter.IsFilterSetByCategory() ? TEXT(" Category,") : TEXT(""), Filter.IsFilterSetByText() ? TEXT(" Text") : TEXT(""), *Filter.GetFilterText().ToString(), FilteringStartIndex, FilteringEndIndex)
880         Вызывает FilteringAsyncTask->StartBackgroundTask()
882       Иначе
885         Если (FilteringStartIndex == TotalNumMessages && FilteringEndIndex <= LogProviderNumMessages && FilteringChangeNumber == Filter.GetChangeNumber())
891         Иначе
894           Записывает в bIsFilteringAsyncTaskCancelRequested значение true
898     Иначе
900       Вызывает FilteringStopwatch.Restart()
902       Цикл — for (int32 Index = TotalNumMessages; Index < LogProviderNumMessages; Index++)
904         Вызывает FilteredMessages.Add(MakeShared<FLogMessage>(Index))
907       Объявляет — const int32 NumAddedMessages = LogProviderNumMessages - TotalNumMessages;
908       Записывает в TotalNumMessages значение LogProviderNumMessages
909       Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
910       Вызывает ListView->RebuildList()
911       Если (SelectedLogMessage.IsValid())
914         Вызывает SelectLogMessageByLogIndex(SelectedLogMessage->GetIndex())
916       Записывает в bIsDirty значение false
917       Вызывает DirtyStopwatch.Reset()
918       Вызывает UpdateStatsText()
920       Вызывает FilteringStopwatch.Stop()
921       Ветка препроцессора — #if !WITH_EDITOR
922         Объявляет — uint64 DurationMs = FilteringStopwatch.GetAccumulatedTimeMs();
923         Если (DurationMs > 10)
925           Вызывает UE_LOGF(TraceInsights, Log, "[LogView] Updated (no filter; %d added / %d total messages) in %llu ms.", NumAddedMessages, LogProviderNumMessages, DurationMs)
931   Иначе
934     Ветка препроцессора — #if !WITH_EDITOR
935       Вызывает UE_LOGF(TraceInsights, Log, "[LogView] RESET")
937     Вызывает Cache.Reset()
938     Вызывает FilteredMessages.Reset()
939     Записывает в TotalNumMessages значение 0
940     Вызывает ListView->RebuildList()
941     Записывает в bIsDirty значение (LogProviderNumMessages != 0)
942     Если (bIsDirty)
944       Вызывает DirtyStopwatch.Start()
946     Иначе
948       Вызывает DirtyStopwatch.Reset()
950     Вызывает UpdateStatsText()
953 Иначе
953   Если (bIsDirty && !FilteringAsyncTask.IsValid())
955     Записывает в bIsDirty значение false
956     Вызывает DirtyStopwatch.Reset()
957     Вызывает UpdateStatsText()
960 Если (FilteringAsyncTask.IsValid() && FilteringAsyncTask->IsDone())
964   Если (!bIsFilteringAsyncTaskCancelRequested && FilteringStartIndex == TotalNumMessages && FilteringEndIndex <= LogProviderNumMessages && FilteringChangeNumber == Filter.GetChangeNumber())
969     Объявляет — FLogFilteringAsyncTask& Task = FilteringAsyncTask->GetTask();
970     Объявляет — const TArray<uint32>& FilteredMessageIndices = Task.GetFilteredMessages();
973     Объявляет — const int32 NumFilteredMessages = FilteredMessageIndices.Num();
974     Цикл — for (int32 Index = 0; Index < NumFilteredMessages; Index++)
976       Вызывает FilteredMessages.Add(MakeShared<FLogMessage>(FilteredMessageIndices[Index]))
979     Записывает в TotalNumMessages значение Task.GetEndIndex()
980     Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
981     Вызывает ListView->RebuildList()
982     Если (SelectedLogMessage.IsValid())
985       Вызывает SelectLogMessageByLogIndex(SelectedLogMessage->GetIndex())
987     Записывает в bIsDirty значение false
988     Вызывает DirtyStopwatch.Reset()
989     Вызывает UpdateStatsText()
991     Вызывает FilteringStopwatch.Stop()
992     Ветка препроцессора — #if !WITH_EDITOR
993       Объявляет — uint64 DurationMs = FilteringStopwatch.GetAccumulatedTimeMs();
994       Если (DurationMs > 10)
996         Объявляет — int32 NumAsyncFilteredMessages = Task.GetEndIndex() - Task.GetStartIndex();
997         Объявляет — double Speed = static_cast<double>(NumAsyncFilteredMessages) / FilteringStopwatch.GetAccumulatedTime();
998         Вызывает UE_LOGF(TraceInsights, Log, "[LogView] Updated (%d added / %d async filtered / %d total messages) in %llu ms (%.2f messages/second).", NumFilteredMessages, NumAsyncFilteredMessages, TotalNumMessages, DurationMs, Speed)
1004   Вызывает FilteringAsyncTask.Reset()
```

<a id="sym-981439"></a>

## UE::Insights::SLogView::Tick::__anon48ae464a0102

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 800 · function

```
UE::Insights::SLogView::Tick::__anon48ae464a0102(const TraceServices::FLogCategoryInfo& Category)
```

Лямбда AST · строки 800–823

```
799 Захват лямбды — [&Categories, &DuplicatedCategories]
801 Объявляет — FStringView CategoryStr(Category.Name);
802 Если (CategoryStr.StartsWith(TEXT("Log")))
804   Вызывает CategoryStr.RightChopInline(3)
806 Объявляет — FName CategoryName(CategoryStr);
807 Если (Categories.Contains(CategoryName))
809   Объявляет — int32* CountPtr = DuplicatedCategories.Find(CategoryName);
810   Если (CountPtr)
812     Операция — ++(*CountPtr)
814   Иначе
816     Вызывает DuplicatedCategories.Add(CategoryName, 1)
819 Иначе
821   Вызывает Categories.Add(CategoryName)
```

<a id="sym-981440"></a>

## UE::Insights::SLogView::GetSelectedLogMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1012 · function

```
TSharedPtr<FLogMessage> UE::Insights::SLogView::GetSelectedLogMessage() const
```

AST · строки 1012–1016

```
1014 Объявляет — TArray<TSharedPtr<FLogMessage>> SelectedItems = ListView->GetSelectedItems();
1015 Возвращает (SelectedItems.Num() == 1) ? SelectedItems[0] : nullptr
```

<a id="sym-981441"></a>

## UE::Insights::SLogView::SelectLogMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1020 · function

```
void UE::Insights::SLogView::SelectLogMessage(TSharedPtr<FLogMessage> LogMessage)
```

AST · строки 1020–1027

```
1022 Вызывает ListView->SetSelection(LogMessage, ESelectInfo::Direct)
1023 Если (LogMessage.IsValid())
1025   Вызывает ListView->RequestScrollIntoView(LogMessage)
```

<a id="sym-981442"></a>

## UE::Insights::SLogView::SelectLogMessageByLogIndex

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1031 · function

```
void UE::Insights::SLogView::SelectLogMessageByLogIndex(int32 LogIndex)
```

AST · строки 1031–1047

```
1033 Если (FilteredMessages.Num() == 0)
1035   Завершает вызов без значения
1040 Объявляет — int32 MessageIndex = Algo::BinarySearchBy(FilteredMessages, LogIndex, &FLogMessage::GetIndex);
1041 Если (MessageIndex == INDEX_NONE)
1043   Завершает вызов без значения
1046 Вызывает SelectLogMessage(FilteredMessages[MessageIndex])
```

<a id="sym-981443"></a>

## UE::Insights::SLogView::SelectLogMessageByClosestTime

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1051 · function

```
void UE::Insights::SLogView::SelectLogMessageByClosestTime(double Time)
```

AST · строки 1051–1081

```
1053 Если (FilteredMessages.Num() == 0)
1055   Завершает вызов без значения
1059 Объявляет — int32 LogIndex = 0;
1060 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1061 Если (Session.IsValid())
1063   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1064   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
1065   Записывает в LogIndex значение (int32)LogProvider.BinarySearchClosestByTime(Time)
1067 Иначе
1069   Завершает вызов без значения
1074 Объявляет — int32 MessageIndex = Algo::LowerBoundBy(FilteredMessages, LogIndex, &FLogMessage::GetIndex);
1075 Если (MessageIndex >= FilteredMessages.Num())
1077   Записывает в MessageIndex значение FilteredMessages.Num() - 1
1080 Вызывает SelectLogMessage(FilteredMessages[MessageIndex])
```

<a id="sym-981444"></a>

## UE::Insights::SLogView::OnSelectedLogMessageChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1085 · function

```
void UE::Insights::SLogView::OnSelectedLogMessageChanged(TSharedPtr<FLogMessage> LogMessage)
```

AST · строки 1085–1105

```
1087 Если (LogMessage.IsValid())
1089   Объявляет — TSharedPtr<UE::Insights::TimingProfiler::STimingView> TimingView = GetTimingView();
1090   Если (TimingView)
1092     Объявляет — const double Time = Cache.Get(LogMessage->GetIndex()).GetTime();
1094     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1096       Вызывает TimingView->SelectToTimeMarker(Time)
1098     Иначе
1100       Вызывает TimingView->SetAutoScroll(false)
1101       Вызывает TimingView->SetAndCenterOnTimeMarker(Time)
```

<a id="sym-981445"></a>

## UE::Insights::SLogView::OnMouseButtonClick

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1109 · function

```
void UE::Insights::SLogView::OnMouseButtonClick(TSharedPtr<FLogMessage> LogMessage)
```

Передаёт управление OnSelectedLogMessageChanged с аргументами LogMessage. Сам вызов записан как отдельная инструкция.

AST · строки 1109–1112

```
1111 Вызывает OnSelectedLogMessageChanged(LogMessage)
```

<a id="sym-981446"></a>

## UE::Insights::SLogView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1116 · function

```
void UE::Insights::SLogView::OnSelectionChanged(TSharedPtr<FLogMessage> LogMessage,ESelectInfo::Type SelectInfo)
```

AST · строки 1116–1123

```
1118 Если (SelectInfo != ESelectInfo::Direct && SelectInfo != ESelectInfo::OnMouseClick)
1121   Вызывает OnSelectedLogMessageChanged(LogMessage)
```

<a id="sym-981447"></a>

## UE::Insights::SLogView::FilterTextBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1127 · function

```
void UE::Insights::SLogView::FilterTextBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 1127–1142

```
1129 Если (Filter.GetFilterText().ToString().Equals(InFilterText.ToString(), ESearchCase::CaseSensitive))
1132   Завершает вызов без значения
1136 Вызывает Filter.SetFilterText(InFilterText)
1139 Вызывает FilterTextBox->SetError(Filter.GetSyntaxErrors())
1141 Вызывает OnFilterChanged()
```

<a id="sym-981448"></a>

## UE::Insights::SLogView::OnFilterChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1146 · function

```
void UE::Insights::SLogView::OnFilterChanged()
```

AST · строки 1146–1158

```
1148 Объявляет — const FString FilterText = FilterTextBox->GetText().ToString();
1149 Ветка препроцессора — #if !WITH_EDITOR
1150   Вызывает UE_LOGF(TraceInsights, Log, "[LogView] OnFilterChanged: \"%ls\"", *FilterText)
1152 Вызывает Cache.Reset()
1153 Вызывает FilteredMessages.Reset()
1154 Записывает в TotalNumMessages значение 0
1155 Записывает в bIsDirty значение true
1156 Вызывает DirtyStopwatch.Start()
```

<a id="sym-981449"></a>

## UE::Insights::SLogView::UpdateStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1162 · function

```
void UE::Insights::SLogView::UpdateStatsText()
```

AST · строки 1162–1172

```
1164 Если (FilteredMessages.Num() == TotalNumMessages)
1166   Записывает в StatsText значение FText::Format(LOCTEXT("StatsText1", "{0} logs"), FText::AsNumber(TotalNumMessages))
1168 Иначе
1170   Записывает в StatsText значение FText::Format(LOCTEXT("StatsText2", "{0} / {1} logs"), FText::AsNumber(FilteredMessages.Num()), FText::AsNumber(TotalNumMessages))
```

<a id="sym-981450"></a>

## UE::Insights::SLogView::GetStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1176 · function

```
FText UE::Insights::SLogView::GetStatsText() const
```

AST · строки 1176–1189

```
1178 Если (bIsDirty)
1180   Вызывает DirtyStopwatch.Update()
1181   Объявляет — double DT = DirtyStopwatch.GetAccumulatedTime();
1182   Если (DT > 1.0)
1184     Возвращает FText::Format(LOCTEXT("StatsTextEx", "{0} (filtering... please wait... {1}s)"), StatsText, FText::AsNumber(FMath::RoundToInt(DT)))
1188 Возвращает StatsText
```

<a id="sym-981451"></a>

## UE::Insights::SLogView::GetStatsTextColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1193 · function

```
FSlateColor UE::Insights::SLogView::GetStatsTextColor() const
```

AST · строки 1193–1203

```
1195 Если (bIsDirty)
1197   Возвращает FSlateColor(FLinearColor(1.0f, 0.5f, 0.5f, 1.0f))
1199 Иначе
1201   Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
```

<a id="sym-981452"></a>

## UE::Insights::SLogView::ListView_GetContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1207 · function

```
TSharedPtr<SWidget> UE::Insights::SLogView::ListView_GetContextMenu()
```

AST · строки 1207–1397

```
1209 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
1211 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1212 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
1214 Вызывает MenuBuilder.BeginSection("LogViewContextMenu")
1216 Если (SelectedLogMessage.IsValid())
1218   Объявляет — FLogMessageRecord& Record = Cache.Get(SelectedLogMessage->GetIndex());
1219   Объявляет — FName CategoryName(Record.GetCategory());
1221   Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_HideSelectedCategory, NAME_None, FText::Format(LOCTEXT("HideCategory", "Hide \"{0}\" Category"), Record.GetCategoryAsText()), FText::Format(LOCTEXT("HideCategory_Tooltip", "Hide the \"{0}\" log category."), Record.GetCategoryAsText()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Hidden") )
1230   Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_ShowOnlySelectedCategory, NAME_None, FText::Format(LOCTEXT("ShowOnlyCategory", "Show Only \"{0}\" Category"), Record.GetCategoryAsText()), FText::Format(LOCTEXT("ShowOnlyCategory_Tooltip", "Show only the \"{0}\" log category (hide all other log categories)."), Record.GetCategoryAsText()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible") )
1240 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_ShowAllCategories, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible") )
1249 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_ToggleTimeFormat, NAME_None, bUseRelativeTime ? LOCTEXT("SwitchToRealTime", "Switch to Real Time") : LOCTEXT("SwitchToSessionTime", "Switch To Session Time"), bUseRelativeTime ? LOCTEXT("ToggleTimeFormatRealTime_Tooltip", "Changes the Time column to reflect real (UTC) timestamps.") : LOCTEXT("ToggleTimeFormatSessionTime_Tooltip", "Changes the Time column to reflect session relative timestamps."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimersView") )
1262 Вызывает MenuBuilder.AddSeparator()
1264 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_CopySelected, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
1273 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_CopyMessage, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
1282 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_CopyRange, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
1291 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_CopyAll, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
1300 Вызывает MenuBuilder.AddSeparator()
1302 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_SaveRange, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
1311 Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_SaveAll, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
1320 Вызывает MenuBuilder.AddSeparator()
1324 Объявляет — FString File;
1325 Объявляет — uint32 Line = 0;
1326 Если (SelectedLogMessage.IsValid())
1328   Объявляет — FLogMessageRecord& Record = Cache.Get(SelectedLogMessage->GetIndex());
1329   Записывает в File значение Record.GetFile()
1330   Записывает в Line значение Record.GetLine()
1333 Объявляет — FString UsablePath;
1334 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
1336 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1337 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1338 Если (SourceCodeAccessor.CanAccessSourceCode())
1340   Объявляет — const FText ItemLabel = FText::Format(LOCTEXT("ContextMenu_OpenSource", "Open Source in {0}"), SourceCodeAccessor.GetNameText());
1343   Объявляет — FText ItemToolTip;
1344   Если (!UsablePath.IsEmpty())
1346     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc1", "Opens the source file of the selected message in {0}.\n{1} ({2})"), SourceCodeAccessor.GetNameText(), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
1351   Иначе
1353     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc2", "Opens the source file of the selected message in {0}."), SourceCodeAccessor.GetNameText())
1357   Вызывает MenuBuilder.AddMenuEntry ( FLogViewCommands::Get().Command_OpenSource, NAME_None, ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()) )
1366 Иначе
1368   Объявляет — const FText ItemLabel = LOCTEXT("ContextMenu_OpenSource_NoAccessor", "Open Source");
1370   Объявляет — FText ItemToolTip;
1371   Если (!UsablePath.IsEmpty())
1373     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_NoAccessor_Desc1", "{0} ({1})\nSource Code Accessor is not available."), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
1377   Иначе
1379     Записывает в ItemToolTip значение LOCTEXT("ContextMenu_OpenSource_NoAccessor_Desc2", "Source Code Accessor is not available.")
1382   Вызывает MenuBuilder.AddMenuEntry ( ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::None )
1394 Вызывает MenuBuilder.EndSection()
1396 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981453"></a>

## UE::Insights::SLogView::ListView_GetContextMenu::__anon48ae464a0202

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1387 · function

```
UE::Insights::SLogView::ListView_GetContextMenu::__anon48ae464a0202()
```

Лямбда AST · строки 1387–1387

```
1387 Захват лямбды — []
1387 Возвращает false
```

<a id="sym-981454"></a>

## UE::Insights::SLogView::MakeVerbosityThresholdMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1401 · function

```
TSharedRef<SWidget> UE::Insights::SLogView::MakeVerbosityThresholdMenu()
```

AST · строки 1401–1410

```
1403 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1405 Вызывает MenuBuilder.BeginSection("VerbosityThreshold"/*, LOCTEXT("LogVerbosityThresholdMenu_Section_VerbosityThreshold", "Verbosity Threshold")*/)
1406 Вызывает CreateVerbosityThresholdMenuSection(MenuBuilder)
1407 Вызывает MenuBuilder.EndSection()
1409 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981455"></a>

## UE::Insights::SLogView::CreateVerbosityThresholdMenuSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1414 · function

```
void UE::Insights::SLogView::CreateVerbosityThresholdMenuSection(FMenuBuilder & MenuBuilder)
```

AST с фрагментами · строки 1414–1496

```
1416 Операция — struct FVerbosityThresholdInfo { ELogVerbosity::Type Verbosity; FText Label; FText ToolTip; }
1423 Объявляет — FVerbosityThresholdInfo VerbosityThresholds[] = { { ELogVerbosity::VeryVerbose, LOCTEXT("VerbosityThresholdVeryVerbose", "VeryVerbose"), LOCTEXT("VerbosityThresholdVeryVerbose_Tooltip", "Show all log messages (any verbosity level)."), }, { ELogVerbosity::Verbose, LOCTEXT("VerbosityThresholdVerbose", "Verbose"), LOCTEXT("VerbosityThresholdVerbose_Tooltip", "Show Verbose, Log, Display, Warning, Error and Fatal log messages (i.e. hide VeryVerbose log messages)."), }, { ELogVerbosity::Log, LOCTEXT("VerbosityThresholdLog", "Log"), LOCTEXT("VerbosityThresholdLog_Tooltip", "Show Log, Display, Warning, Error and Fatal log messages (i.e. hide Verbose and VeryVerbose log messages)."), }, { ELogVerbosity::Display, LOCTEXT("VerbosityThresholdDisplay", "Display"), LOCTEXT("VerbosityThresholdDisplay_Tooltip", "Show Display, Warning, Error and Fatal log messages (i.e. hide Log, Verbose and VeryVerbose log messages)."), }, { ELogVerbosity::Warning, LOCTEXT("VerbosityThresholdWarning", "Warning"), LOCTEXT("VerbosityThresholdWarning_Tooltip", "Show only Warning, Error and Fatal log messages."), }, { ELogVerbosity::Error, LOCTEXT("VerbosityThresholdError", "Error"), LOCTEXT("VerbosityThresholdError_Tooltip", "Show only Error and Fatal log messages."), }, { ELogVerbosity::Fatal, LOCTEXT("VerbosityThresholdFatal", "Fatal"), LOCTEXT("VerbosityThresholdFatal_Tooltip", "Show only Fatal log messages."), }, };
1434 Цикл — for (int32 Index = 0; Index < sizeof(VerbosityThresholds) / sizeof(FVerbosityThresholdInfo); ++Index)
1436   Объявляет — const FVerbosityThresholdInfo& Threshold = VerbosityThresholds[Index];
1438   Объявляет — const TSharedRef<SWidget> TextBlock = SNew(SHorizontalBox)
1439   Ветка препроцессора — #if 0 // shadow
1440     Операция — + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(Threshold.Label) .ColorAndOpacity(FSlateColor(UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity(Threshold.Verbosity))) .ShadowColorAndOpacity(FLinearColor(0.02f, 0.02f, 0.02f, 1.0f)) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] #else // rounded background + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, -2.0f, 0.0f, -2.0f)) [ SNew(SBorder) .BorderImage(FInsightsStyle::Get().GetBrush("RoundedBackground")) .BorderBackgroundColor(FLinearColor(0.03f, 0.03f, 0.03f, 1.0f)) .Padding(FMargin(12.0f, 2.0f, 12.0f, 2.0f)) [ SNew(STextBlock) .Text(Threshold.Label) .ColorAndOpacity(FSlateColor(UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByVerbosity(Threshold.Verbosity))) .ShadowColorAndOpacity(FLinearColor(0.02f, 0.02f, 0.02f, 1.0f)) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] ]
1467   Операция — + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(12.0f) .HeightOverride(12.0f) [ SNew(SImage) .ColorAndOpacity(this, &SLogView::VerbosityThreshold_GetSuffixColor, Threshold.Verbosity) .Image(this, &SLogView::VerbosityThreshold_GetSuffixGlyph, Threshold.Verbosity) ] ]
1484   Вызывает MenuBuilder.AddMenuEntry ( FUIAction( FExecuteAction::CreateSP(this, &SLogView::VerbosityThreshold_Execute, Threshold.Verbosity), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLogView::VerbosityThreshold_IsChecked, Threshold.Verbosity)), TextBlock, NAME_None, Threshold.ToolTip, EUserInterfaceActionType::RadioButton )
```

<a id="sym-981456"></a>

## UE::Insights::SLogView::MakeCategoryFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1500 · function

```
TSharedRef<SWidget> UE::Insights::SLogView::MakeCategoryFilterMenu()
```

AST · строки 1500–1527

```
1502 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1504 Вызывает MenuBuilder.BeginSection("QuickFilter", LOCTEXT("CategoryFilterMenu_Section_QuickFilter", "Quick Filter"))
1506 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowAllCategories", "Show/Hide All"), LOCTEXT("ShowAllCategories_Tooltip", "Change filtering to show/hide all categories"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLogView::ShowHideAllCategories_Execute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLogView::ShowHideAllCategories_IsChecked)), NAME_None, EUserInterfaceActionType::ToggleButton )
1519 Вызывает MenuBuilder.EndSection()
1521 Вызывает MenuBuilder.BeginSection("Categories", LOCTEXT("CategoryFilterMenu_Section_Categories", "Categories"))
1522 Вызывает CreateCategoriesFilterMenuSection(MenuBuilder)
1523 Вызывает MenuBuilder.EndSection()
1525 Объявляет — const float MaxMenuHeight = FMath::Clamp(static_cast<float>(this->GetCachedGeometry().GetLocalSize().Y) - 40.0f, 100.0f, 500.0f);
1526 Возвращает MenuBuilder.MakeWidget(nullptr, FMath::RoundToInt(MaxMenuHeight))
```

<a id="sym-981457"></a>

## UE::Insights::SLogView::CreateCategoriesFilterMenuSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1531 · function

```
void UE::Insights::SLogView::CreateCategoriesFilterMenuSection(FMenuBuilder & MenuBuilder)
```

AST · строки 1531–1556

```
1533 Перебор — for (const FName& CategoryName : Filter.GetAvailableLogCategories())
1535   Объявляет — const FString CategoryString = CategoryName.ToString();
1536   Объявляет — const FText CategoryText(FText::AsCultureInvariant(CategoryString));
1538   Объявляет — const TSharedRef<SWidget> TextBlock = SNew(STextBlock) .Text(FText::AsCultureInvariant(CategoryString)) .ShadowColorAndOpacity(FLinearColor(0.05f, 0.05f, 0.05f, 1.0f)) .ShadowOffset(FVector2D(1.0f, 1.0f)) .ColorAndOpacity(FSlateColor(UE::Insights::TimingProfiler::FTimeMarkerTrackBuilder::GetColorByCategory(*CategoryString)));
1544   Вызывает MenuBuilder.AddMenuEntry ( FUIAction( FExecuteAction::CreateSP(this, &SLogView::ToggleCategory, CategoryName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLogView::IsLogCategoryEnabled, CategoryName)), TextBlock, NAME_None, FText::Format(LOCTEXT("Category_Tooltip", "Filter the Log View to show/hide category: {0}"), CategoryText), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-981458"></a>

## UE::Insights::SLogView::VerbosityThreshold_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1560 · function

```
bool UE::Insights::SLogView::VerbosityThreshold_IsChecked(ELogVerbosity::Type Verbosity) const
```

AST · строки 1560–1563

```
1562 Возвращает Verbosity == Filter.GetVerbosityThreshold()
```

<a id="sym-981459"></a>

## UE::Insights::SLogView::VerbosityThreshold_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1567 · function

```
void UE::Insights::SLogView::VerbosityThreshold_Execute(ELogVerbosity::Type Verbosity)
```

AST · строки 1567–1571

```
1569 Вызывает Filter.SetVerbosityThreshold(Verbosity)
1570 Вызывает OnFilterChanged()
```

<a id="sym-981460"></a>

## UE::Insights::SLogView::VerbosityThreshold_GetSuffixGlyph

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1575 · function

```
const FSlateBrush * UE::Insights::SLogView::VerbosityThreshold_GetSuffixGlyph(ELogVerbosity::Type Verbosity) const
```

AST · строки 1575–1580

```
1577 Возвращает Verbosity <= Filter.GetVerbosityThreshold() ? FAppStyle::Get().GetBrush("Icons.Check") : FAppStyle::Get().GetBrush("Icons.X")
```

<a id="sym-981461"></a>

## UE::Insights::SLogView::VerbosityThreshold_GetSuffixColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1584 · function

```
FSlateColor UE::Insights::SLogView::VerbosityThreshold_GetSuffixColor(ELogVerbosity::Type Verbosity) const
```

AST · строки 1584–1589

```
1586 Возвращает Verbosity <= Filter.GetVerbosityThreshold() ? FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) : FSlateColor(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f))
```

<a id="sym-981462"></a>

## UE::Insights::SLogView::ShowHideAllCategories_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1593 · function

```
bool UE::Insights::SLogView::ShowHideAllCategories_IsChecked() const
```

Возвращает результат Filter.IsShowAllCategoriesEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1596

```
1595 Возвращает Filter.IsShowAllCategoriesEnabled()
```

<a id="sym-981463"></a>

## UE::Insights::SLogView::ShowHideAllCategories_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1600 · function

```
void UE::Insights::SLogView::ShowHideAllCategories_Execute()
```

AST · строки 1600–1604

```
1602 Вызывает Filter.ToggleShowAllCategories()
1603 Вызывает OnFilterChanged()
```

<a id="sym-981464"></a>

## UE::Insights::SLogView::IsLogCategoryEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1608 · function

```
bool UE::Insights::SLogView::IsLogCategoryEnabled(FName InName) const
```

Возвращает результат Filter.IsLogCategoryEnabled с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1608–1611

```
1610 Возвращает Filter.IsLogCategoryEnabled(InName)
```

<a id="sym-981465"></a>

## UE::Insights::SLogView::ToggleCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1615 · function

```
void UE::Insights::SLogView::ToggleCategory(FName InName)
```

AST · строки 1615–1619

```
1617 Вызывает Filter.ToggleLogCategory(InName)
1618 Вызывает OnFilterChanged()
```

<a id="sym-981466"></a>

## UE::Insights::SLogView::CanHideSelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1623 · function

```
bool UE::Insights::SLogView::CanHideSelectedCategory() const
```

AST · строки 1623–1626

```
1625 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-981467"></a>

## UE::Insights::SLogView::HideSelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1630 · function

```
void UE::Insights::SLogView::HideSelectedCategory()
```

AST · строки 1630–1640

```
1632 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
1633 Если (SelectedLogMessage.IsValid())
1635   Объявляет — FLogMessageRecord& Record = Cache.Get(SelectedLogMessage->GetIndex());
1636   Объявляет — FName CategoryName(Record.GetCategory());
1637   Вызывает Filter.DisableLogCategory(CategoryName)
1638   Вызывает OnFilterChanged()
```

<a id="sym-981468"></a>

## UE::Insights::SLogView::CanShowOnlySelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1644 · function

```
bool UE::Insights::SLogView::CanShowOnlySelectedCategory() const
```

AST · строки 1644–1647

```
1646 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-981469"></a>

## UE::Insights::SLogView::ShowOnlySelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1651 · function

```
void UE::Insights::SLogView::ShowOnlySelectedCategory()
```

AST · строки 1651–1661

```
1653 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
1654 Если (SelectedLogMessage.IsValid())
1656   Объявляет — FLogMessageRecord& Record = Cache.Get(SelectedLogMessage->GetIndex());
1657   Объявляет — FName CategoryName(Record.GetCategory());
1658   Вызывает Filter.EnableOnlyCategory(CategoryName)
1659   Вызывает OnFilterChanged()
```

<a id="sym-981470"></a>

## UE::Insights::SLogView::CanShowAllCategories

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1665 · function

```
bool UE::Insights::SLogView::CanShowAllCategories() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1665–1668

```
1667 Возвращает true
```

<a id="sym-981471"></a>

## UE::Insights::SLogView::ShowAllCategories

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1672 · function

```
void UE::Insights::SLogView::ShowAllCategories()
```

AST · строки 1672–1684

```
1674 Если (Filter.IsShowAllCategoriesEnabled())
1676   Вызывает Filter.ToggleShowAllCategories()
1677   Вызывает Filter.ToggleShowAllCategories()
1679 Иначе
1681   Вызывает Filter.ToggleShowAllCategories()
1683 Вызывает OnFilterChanged()
```

<a id="sym-981472"></a>

## UE::Insights::SLogView::CanToggleTimeFormat

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1688 · function

```
bool UE::Insights::SLogView::CanToggleTimeFormat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1688–1691

```
1690 Возвращает true
```

<a id="sym-981473"></a>

## UE::Insights::SLogView::ToggleTimeFormat

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1695 · function

```
void UE::Insights::SLogView::ToggleTimeFormat()
```

AST · строки 1695–1706

```
1697 Записывает в bUseRelativeTime значение !bUseRelativeTime
1698 Объявляет — TSharedPtr<SHeaderRow> Row = ListView->GetHeaderRow();
1700 Вызывает Row->RemoveColumn(Row->GetColumns()[1].ColumnId)
1701 Вызывает Row->InsertColumn( SHeaderRow::Column(bUseRelativeTime ? LogViewColumns::SessionTimeColumnName : LogViewColumns::RealTimeColumnName) .ManualWidth(bUseRelativeTime ? 100.0f : 155.0f) .DefaultLabel(GetTimeFormatColumnName()) , 1)
```

<a id="sym-981474"></a>

## UE::Insights::SLogView::GetTimeFormatColumnName

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1710 · function

```
FText UE::Insights::SLogView::GetTimeFormatColumnName() const
```

AST · строки 1710–1713

```
1712 Возвращает bUseRelativeTime ? LOCTEXT("SessionTimeColumn", "Session Time") : LOCTEXT("RealTimeColumn", "Real Time")
```

<a id="sym-981475"></a>

## UE::Insights::SLogView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1717 · function

```
FReply UE::Insights::SLogView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1717–1720

```
1719 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-981476"></a>

## UE::Insights::SLogView::AppendFormatMessageDetailed

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1724 · function

```
void UE::Insights::SLogView::AppendFormatMessageDetailed(const FLogMessageRecord & Log,TStringBuilderBase<TCHAR> & InOutStringBuilder) const
```

AST · строки 1724–1740

```
1726 Объявляет — using namespace UE::Insights;
1727 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1728 Вызывает InOutStringBuilder.Appendf(TEXT("Index=%d"), Log.GetIndex())
1729 Вызывает InOutStringBuilder.Append(TEXT("\nTime="))
1730 Вызывает InOutStringBuilder.Append(bUseRelativeTime ? FormatTimeHMS(Log.GetTime(), FTimeValue::Microsecond) : Log.GetAbsoluteDateTime(Session->GetBaseDateTime()).ToString())
1731 Вызывает InOutStringBuilder.Append(TEXT("\nVerbosity="))
1732 Вызывает InOutStringBuilder.Append(::ToString(Log.GetVerbosity()))
1733 Вызывает InOutStringBuilder.Append(TEXT("\nCategory="))
1734 Вызывает InOutStringBuilder.Append(Log.GetCategoryAsString())
1735 Вызывает InOutStringBuilder.Append(TEXT("\nMessage="))
1736 Вызывает InOutStringBuilder.Append(Log.GetMessageAsString())
1737 Вызывает InOutStringBuilder.Append(TEXT("\nFile="))
1738 Вызывает InOutStringBuilder.Append(Log.GetFile())
1739 Вызывает InOutStringBuilder.Appendf(TEXT("\nLine=%d\n"), Log.GetLine())
```

<a id="sym-981477"></a>

## UE::Insights::SLogView::AppendFormatMessageDelimitedHeader

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1744 · function

```
void UE::Insights::SLogView::AppendFormatMessageDelimitedHeader(TStringBuilderBase<TCHAR> & InOutStringBuilder,TCHAR Separator) const
```

AST · строки 1744–1759

```
1746 Вызывает InOutStringBuilder.Append(TEXT("Index"))
1747 Вызывает InOutStringBuilder.AppendChar(Separator)
1748 Вызывает InOutStringBuilder.Append(TEXT("Time"))
1749 Вызывает InOutStringBuilder.AppendChar(Separator)
1750 Вызывает InOutStringBuilder.Append(TEXT("Verbosity"))
1751 Вызывает InOutStringBuilder.AppendChar(Separator)
1752 Вызывает InOutStringBuilder.Append(TEXT("Category"))
1753 Вызывает InOutStringBuilder.AppendChar(Separator)
1754 Вызывает InOutStringBuilder.Append(TEXT("Message"))
1755 Вызывает InOutStringBuilder.AppendChar(Separator)
1756 Вызывает InOutStringBuilder.Append(TEXT("File"))
1757 Вызывает InOutStringBuilder.AppendChar(Separator)
1758 Вызывает InOutStringBuilder.Append(TEXT("Line"))
```

<a id="sym-981478"></a>

## UE::Insights::SLogView::AppendFormatMessageDelimited

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1763 · function

```
void UE::Insights::SLogView::AppendFormatMessageDelimited(const FLogMessageRecord & Log,TStringBuilderBase<TCHAR> & InOutStringBuilder,TCHAR Separator) const
```

AST · строки 1763–1795

```
1765 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1766 Вызывает InOutStringBuilder.Appendf(TEXT("%d"), Log.GetIndex())
1767 Вызывает InOutStringBuilder.AppendChar(Separator)
1768 Вызывает InOutStringBuilder.Append(bUseRelativeTime ? FormatTimeHMS(Log.GetTime(), FTimeValue::Microsecond) : Log.GetAbsoluteDateTime(Session->GetBaseDateTime()).ToString())
1769 Вызывает InOutStringBuilder.AppendChar(Separator)
1770 Вызывает InOutStringBuilder.Append(::ToString(Log.GetVerbosity()))
1771 Вызывает InOutStringBuilder.AppendChar(Separator)
1772 Вызывает InOutStringBuilder.Append(Log.GetCategoryAsString())
1773 Вызывает InOutStringBuilder.AppendChar(Separator)
1774 Объявляет — FString Message = Log.GetMessageAsString();
1775 Если (Separator == TEXT('\t'))
1777   Вызывает Message.ReplaceCharInline(TEXT('\t'), TEXT(' '), ESearchCase::CaseSensitive)
1778   Вызывает InOutStringBuilder.Append(Message)
1780 Иначе
1780   Если (Separator == TEXT(','))
1782     Вызывает InOutStringBuilder.AppendChar(TEXT('\"'))
1783     Объявляет — FString EscapedMessage = Message.Replace(TEXT("\""), TEXT("\"\""), ESearchCase::CaseSensitive);
1784     Вызывает InOutStringBuilder.Append(EscapedMessage)
1785     Вызывает InOutStringBuilder.AppendChar(TEXT('\"'))
1787   Иначе
1789     Вызывает InOutStringBuilder.Append(Message)
1791 Вызывает InOutStringBuilder.AppendChar(Separator)
1792 Вызывает InOutStringBuilder.Append(Log.GetFile())
1793 Вызывает InOutStringBuilder.AppendChar(Separator)
1794 Вызывает InOutStringBuilder.Appendf(TEXT("%d"), Log.GetLine())
```

<a id="sym-981479"></a>

## UE::Insights::SLogView::CanCopySelected

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1799 · function

```
bool UE::Insights::SLogView::CanCopySelected() const
```

AST · строки 1799–1802

```
1801 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-981480"></a>

## UE::Insights::SLogView::CopySelected

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1806 · function

```
void UE::Insights::SLogView::CopySelected() const
```

AST · строки 1806–1816

```
1808 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
1809 Если (SelectedLogMessage)
1811   Объявляет — const FLogMessageRecord& Log = Cache.Get(SelectedLogMessage->GetIndex());
1812   Объявляет — TStringBuilder<1024> StringBuilder;
1813   Вызывает AppendFormatMessageDetailed(Log, StringBuilder)
1814   Вызывает FPlatformApplicationMisc::ClipboardCopy(StringBuilder.ToString())
```

<a id="sym-981481"></a>

## UE::Insights::SLogView::CanCopyMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1820 · function

```
bool UE::Insights::SLogView::CanCopyMessage() const
```

AST · строки 1820–1823

```
1822 Возвращает ListView->GetSelectedItems().Num() == 1
```

<a id="sym-981482"></a>

## UE::Insights::SLogView::CopyMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1827 · function

```
void UE::Insights::SLogView::CopyMessage() const
```

AST · строки 1827–1835

```
1829 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
1830 Если (SelectedLogMessage)
1832   Объявляет — const FLogMessageRecord& Log = Cache.Get(SelectedLogMessage->GetIndex());
1833   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Log.GetMessageAsString())
```

<a id="sym-981483"></a>

## UE::Insights::SLogView::CanCopyRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1839 · function

```
bool UE::Insights::SLogView::CanCopyRange() const
```

AST · строки 1839–1855

```
1841 Если (FilteredMessages.Num() == 0)
1843   Возвращает false
1846 Объявляет — TSharedPtr<UE::Insights::TimingProfiler::STimingView> TimingView = GetTimingView();
1847 Если (!TimingView)
1849   Возвращает false
1852 Объявляет — const double SelectionStartTime = TimingView->GetSelectionStartTime();
1853 Объявляет — const double SelectionEndTime = TimingView->GetSelectionEndTime();
1854 Возвращает SelectionStartTime < SelectionEndTime
```

<a id="sym-981484"></a>

## UE::Insights::SLogView::CopyRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1859 · function

```
void UE::Insights::SLogView::CopyRange() const
```

AST · строки 1859–1913

```
1861 Если (FilteredMessages.Num() == 0)
1863   Завершает вызов без значения
1866 Объявляет — TSharedPtr<UE::Insights::TimingProfiler::STimingView> TimingView = GetTimingView();
1867 Если (!TimingView)
1869   Завершает вызов без значения
1872 Объявляет — const double SelectionStartTime = TimingView->GetSelectionStartTime();
1873 Объявляет — const double SelectionEndTime = TimingView->GetSelectionEndTime();
1874 Если (SelectionStartTime >= SelectionEndTime)
1876   Завершает вызов без значения
1879 Объявляет — TStringBuilder<1024> StringBuilder;
1880 Вызывает AppendFormatMessageDelimitedHeader(StringBuilder, TEXT('\t'))
1881 Вызывает StringBuilder.AppendChar(TEXT('\n'))
1883 Объявляет — int32 NumMessagesInSelectedRange = 0;
1885 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1886 Если (Session.IsValid())
1888   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1889   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
1891   Перебор — for (const TSharedPtr<FLogMessage>& Message : FilteredMessages)
1893     Вызывает LogProvider.ReadMessage(Message->GetIndex(), [this, SelectionStartTime, SelectionEndTime, &StringBuilder, &NumMessagesInSelectedRange] (const TraceServices::FLogMessageInfo& MessageInfo) { if (MessageInfo.Time >= SelectionStartTime && MessageInfo.Time <= SelectionEndTime) { FLogMessageRecord Log(MessageInfo); AppendFormatMessageDelimited(Log, StringBuilder, TEXT('\t')); StringBuilder.AppendChar(TEXT('\n')); ++NumMessagesInSelectedRange; } })
1908 Если (NumMessagesInSelectedRange > 0)
1910   Вызывает FPlatformApplicationMisc::ClipboardCopy(StringBuilder.ToString())
1911   Вызывает UE_LOGF(TraceInsights, Log, "Copied %d logs to clipboard.", NumMessagesInSelectedRange)
```

<a id="sym-981485"></a>

## UE::Insights::SLogView::CopyRange::__anon48ae464a0302

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1896 · function

```
UE::Insights::SLogView::CopyRange::__anon48ae464a0302(const TraceServices::FLogMessageInfo& MessageInfo)
```

Лямбда AST · строки 1896–1904

```
1894 Захват лямбды — [this, SelectionStartTime, SelectionEndTime, &StringBuilder, &NumMessagesInSelectedRange]
1897 Если (MessageInfo.Time >= SelectionStartTime && MessageInfo.Time <= SelectionEndTime)
1899   Объявляет — FLogMessageRecord Log(MessageInfo);
1900   Вызывает AppendFormatMessageDelimited(Log, StringBuilder, TEXT('\t'))
1901   Вызывает StringBuilder.AppendChar(TEXT('\n'))
1902   Операция — ++NumMessagesInSelectedRange
```

<a id="sym-981486"></a>

## UE::Insights::SLogView::CanCopyAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1917 · function

```
bool UE::Insights::SLogView::CanCopyAll() const
```

AST · строки 1917–1920

```
1919 Возвращает FilteredMessages.Num() > 0
```

<a id="sym-981487"></a>

## UE::Insights::SLogView::CopyAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1924 · function

```
void UE::Insights::SLogView::CopyAll() const
```

AST · строки 1924–1956

```
1926 Если (FilteredMessages.Num() == 0)
1928   Завершает вызов без значения
1931 Объявляет — TStringBuilder<1024> StringBuilder;
1932 Вызывает AppendFormatMessageDelimitedHeader(StringBuilder, TEXT('\t'))
1933 Вызывает StringBuilder.AppendChar(TEXT('\n'))
1935 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1936 Если (Session.IsValid())
1938   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1939   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
1941   Перебор — for (const TSharedPtr<FLogMessage>& Message : FilteredMessages)
1943     Вызывает LogProvider.ReadMessage(Message->GetIndex(), [this, &StringBuilder] (const TraceServices::FLogMessageInfo& MessageInfo) { FLogMessageRecord Log(MessageInfo); AppendFormatMessageDelimited(Log, StringBuilder, TEXT('\t')); StringBuilder.AppendChar(TEXT('\n')); })
1954 Вызывает FPlatformApplicationMisc::ClipboardCopy(StringBuilder.ToString())
1955 Вызывает UE_LOGF(TraceInsights, Log, "Copied %d logs to clipboard.", FilteredMessages.Num())
```

<a id="sym-981488"></a>

## UE::Insights::SLogView::CopyAll::__anon48ae464a0402

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1946 · function

```
UE::Insights::SLogView::CopyAll::__anon48ae464a0402(const TraceServices::FLogMessageInfo& MessageInfo)
```

Лямбда AST · строки 1946–1950

```
1944 Захват лямбды — [this, &StringBuilder]
1947 Объявляет — FLogMessageRecord Log(MessageInfo);
1948 Вызывает AppendFormatMessageDelimited(Log, StringBuilder, TEXT('\t'))
1949 Вызывает StringBuilder.AppendChar(TEXT('\n'))
```

<a id="sym-981489"></a>

## UE::Insights::SLogView::CanSaveRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1960 · function

```
bool UE::Insights::SLogView::CanSaveRange() const
```

Возвращает результат CanCopyRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1960–1963

```
1962 Возвращает CanCopyRange()
```

<a id="sym-981490"></a>

## UE::Insights::SLogView::SaveRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1967 · function

```
void UE::Insights::SLogView::SaveRange() const
```

AST · строки 1967–1971

```
1969 Объявляет — constexpr bool bSaveLogsInSelectedRangeOnly = true;
1970 Вызывает SaveLogsToFile(bSaveLogsInSelectedRangeOnly)
```

<a id="sym-981491"></a>

## UE::Insights::SLogView::CanSaveAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1975 · function

```
bool UE::Insights::SLogView::CanSaveAll() const
```

AST · строки 1975–1978

```
1977 Возвращает FilteredMessages.Num() > 0
```

<a id="sym-981492"></a>

## UE::Insights::SLogView::SaveAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1982 · function

```
void UE::Insights::SLogView::SaveAll() const
```

AST · строки 1982–1986

```
1984 Объявляет — constexpr bool bSaveLogsInSelectedRangeOnly = false;
1985 Вызывает SaveLogsToFile(bSaveLogsInSelectedRangeOnly)
```

<a id="sym-981493"></a>

## UE::Insights::SLogView::SaveLogsToFile

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 1990 · function

```
void UE::Insights::SLogView::SaveLogsToFile(bool bSaveLogsInSelectedRangeOnly) const
```

AST · строки 1990–2097

```
1992 Если (FilteredMessages.Num() == 0)
1994   Завершает вызов без значения
1997 Объявляет — double SelectionStartTime = 0.0;
1998 Объявляет — double SelectionEndTime = 0.0;
1999 Если (bSaveLogsInSelectedRangeOnly)
2001   Объявляет — TSharedPtr<UE::Insights::TimingProfiler::STimingView> TimingView = GetTimingView();
2002   Если (!TimingView)
2004     Завершает вызов без значения
2007   Записывает в SelectionStartTime значение TimingView->GetSelectionStartTime()
2008   Записывает в SelectionEndTime значение TimingView->GetSelectionEndTime()
2009   Если (SelectionStartTime >= SelectionEndTime)
2011     Завершает вызов без значения
2015 Объявляет — TArray<FString> SaveFilenames;
2016 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2017 Объявляет — bool bDialogResult = false;
2018 Если (DesktopPlatform)
2020   Объявляет — const FString DefaultBrowsePath = FPaths::ProjectLogDir();
2021   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("SaveLogsToFileTitle", "Save Logs").ToString(), DefaultBrowsePath, TEXT(""), TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv|Text Files (*.txt)|*.txt|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
2032 Если (!bDialogResult || SaveFilenames.Num() == 0)
2034   Завершает вызов без значения
2037 Объявляет — FString& Filename = SaveFilenames[0];
2039 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle{ FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*Filename) };
2040 Если (!ExportFileHandle)
2042   Объявляет — FMessageLog ReportMessageLog(FInsightsManager::Get()->GetLogListingName());
2043   Вызывает ReportMessageLog.Error(LOCTEXT("FailedToOpenFile", "Save logs failed. Failed to open file for write."))
2044   Вызывает ReportMessageLog.Notify()
2045   Завершает вызов без значения
2048 Объявляет — UE::Insights::FStopwatch Stopwatch;
2049 Вызывает Stopwatch.Start()
2051 Объявляет — const bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
2052 Объявляет — const TCHAR Separator = bIsCSV ? TEXT(',') : TEXT('\t');
2053 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
2057 Объявляет — TStringBuilder<1024> Line;
2058 Вызывает AppendFormatMessageDelimitedHeader(Line, Separator)
2059 Вызывает Writer.GetStringBuilder().Append(Line.ToView())
2060 Вызывает Writer.AppendLineEnd()
2063 Объявляет — int32 NumMessagesInSelectedRange = 0;
2065 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
2066 Если (Session.IsValid())
2068   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
2069   Объявляет — const TraceServices::ILogProvider& LogProvider = TraceServices::ReadLogProvider(*Session.Get());
2071   Перебор — for (const TSharedPtr<FLogMessage>& Message : FilteredMessages)
2073     Вызывает LogProvider.ReadMessage(Message->GetIndex(), [this, bSaveLogsInSelectedRangeOnly, SelectionStartTime, SelectionEndTime, Separator, &Writer, &NumMessagesInSelectedRange] (const TraceServices::FLogMessageInfo& MessageInfo) { if (!bSaveLogsInSelectedRangeOnly || (MessageInfo.Time >= SelectionStartTime && MessageInfo.Time <= SelectionEndTime)) { FLogMessageRecord Log(MessageInfo); TStringBuilder<1024> Line; AppendFormatMessageDelimited(Log, Line, Separator); Writer.GetStringBuilder().Append(Line.ToView()); Writer.AppendLineEnd(); ++NumMessagesInSelectedRange; } })
2090 Вызывает Writer.Flush()
2091 Вызывает ExportFileHandle->Flush()
2092 Вызывает ExportFileHandle.Reset()
2094 Вызывает Stopwatch.Stop()
2095 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2096 Вызывает UE_LOGF(TraceInsights, Log, "Saved %d logs to file in %.3fs.", NumMessagesInSelectedRange, TotalTime)
```

<a id="sym-981494"></a>

## UE::Insights::SLogView::SaveLogsToFile::__anon48ae464a0502

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 2076 · function

```
UE::Insights::SLogView::SaveLogsToFile::__anon48ae464a0502(const TraceServices::FLogMessageInfo& MessageInfo)
```

Лямбда AST · строки 2076–2086

```
2074 Захват лямбды — [this, bSaveLogsInSelectedRangeOnly, SelectionStartTime, SelectionEndTime, Separator, &Writer, &NumMessagesInSelectedRange]
2077 Если (!bSaveLogsInSelectedRangeOnly || (MessageInfo.Time >= SelectionStartTime && MessageInfo.Time <= SelectionEndTime))
2079   Объявляет — FLogMessageRecord Log(MessageInfo);
2080   Объявляет — TStringBuilder<1024> Line;
2081   Вызывает AppendFormatMessageDelimited(Log, Line, Separator)
2082   Вызывает Writer.GetStringBuilder().Append(Line.ToView())
2083   Вызывает Writer.AppendLineEnd()
2084   Операция — ++NumMessagesInSelectedRange
```

<a id="sym-981495"></a>

## UE::Insights::SLogView::CanOpenSource

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 2101 · function

```
bool UE::Insights::SLogView::CanOpenSource() const
```

AST · строки 2101–2104

```
2103 Возвращает GetSelectedLogMessage().IsValid()
```

<a id="sym-981496"></a>

## UE::Insights::SLogView::OpenSource

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 2108 · function

```
void UE::Insights::SLogView::OpenSource() const
```

AST · строки 2108–2128

```
2110 Объявляет — TSharedPtr<FLogMessage> SelectedLogMessage = GetSelectedLogMessage();
2111 Если (SelectedLogMessage.IsValid())
2113   Объявляет — FLogMessageRecord& Record = Cache.Get(SelectedLogMessage->GetIndex());
2114   Объявляет — const FString File = Record.GetFile();
2115   Объявляет — const uint32 Line = Record.GetLine();
2117   Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
2118   Если (FPaths::FileExists(File))
2120     Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
2121     Вызывает SourceCodeAccessor.OpenFileAtLine(File, Line)
2123   Иначе
2125     Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(File)
```

<a id="sym-981497"></a>

## UE::Insights::SLogView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.cpp, строка 2132 · function

```
TSharedPtr<UE::Insights::TimingProfiler::STimingView> UE::Insights::SLogView::GetTimingView() const
```

AST · строки 2132–2137

```
2134 Объявляет — using namespace UE::Insights::TimingProfiler;
2135 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
2136 Возвращает ProfilerWindow.IsValid() ? ProfilerWindow->GetTimingView() : nullptr
```

<a id="sym-981498"></a>

## UE::Insights::SLogView::SLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 52 · prototype

```
UE::Insights::SLogView::SLogView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981432)

Комментарий исходника

```
Default constructor.
```

<a id="sym-981499"></a>

## UE::Insights::SLogView::~SLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 55 · prototype

```
UE::Insights::SLogView::~SLogView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981433)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-981500"></a>

## UE::Insights::SLogView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 57 · prototype

```
void UE::Insights::SLogView::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981434)

<a id="sym-981501"></a>

## UE::Insights::SLogView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 59 · function

```
UE::Insights::SLogView::SLATE_BEGIN_ARGS(SLogView)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-981502"></a>

## UE::Insights::SLogView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 60 · prototype

```
UE::Insights::SLogView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-981503"></a>

## UE::Insights::SLogView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 75 · prototype

```
void UE::Insights::SLogView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981438)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.

@param AllottedGeometry - The space allotted for this widget
@param InCurrentTime - Current absolute real time
@param InDeltaTime - Real time passed since last tick
```

<a id="sym-981504"></a>

## UE::Insights::SLogView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 77 · prototype

```
FReply UE::Insights::SLogView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981475)

<a id="sym-981505"></a>

## UE::Insights::SLogView::GetCache

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 79 · function

```
FLogMessageCache & UE::Insights::SLogView::GetCache()
```

Границы Ctags · строки 79–79

```
79 Возвращает Cache
```

<a id="sym-981506"></a>

## UE::Insights::SLogView::GetSelectedLogMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 81 · prototype

```
TSharedPtr<FLogMessage> UE::Insights::SLogView::GetSelectedLogMessage() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981440)

<a id="sym-981507"></a>

## UE::Insights::SLogView::SelectLogMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 82 · prototype

```
void UE::Insights::SLogView::SelectLogMessage(TSharedPtr<FLogMessage> LogMessage)
```

[Разбор связанной реализации](symbols-0982.md#sym-981441)

<a id="sym-981508"></a>

## UE::Insights::SLogView::SelectLogMessageByLogIndex

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 83 · prototype

```
void UE::Insights::SLogView::SelectLogMessageByLogIndex(int32 LogIndex)
```

[Разбор связанной реализации](symbols-0982.md#sym-981442)

<a id="sym-981509"></a>

## UE::Insights::SLogView::SelectLogMessageByClosestTime

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 84 · prototype

```
void UE::Insights::SLogView::SelectLogMessageByClosestTime(double Time)
```

[Разбор связанной реализации](symbols-0982.md#sym-981443)

<a id="sym-981510"></a>

## UE::Insights::SLogView::GetFilterText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 86 · function

```
FText UE::Insights::SLogView::GetFilterText() const
```

Возвращает результат FilterTextBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FilterTextBox->GetText()
```

<a id="sym-981511"></a>

## UE::Insights::SLogView::IsFilteringAsyncTaskCancelRequested

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 88 · function

```
bool UE::Insights::SLogView::IsFilteringAsyncTaskCancelRequested() const
```

AST · строки 88–88

```
88 Возвращает bIsFilteringAsyncTaskCancelRequested
```

<a id="sym-981512"></a>

## UE::Insights::SLogView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 90 · prototype

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::SLogView::GetTimingView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-981513"></a>

## UE::Insights::SLogView::IsUsingRelativeTime

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 92 · function

```
bool UE::Insights::SLogView::IsUsingRelativeTime() const
```

AST · строки 92–92

```
92 Возвращает bUseRelativeTime
```

<a id="sym-981514"></a>

## UE::Insights::SLogView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 96 · prototype

```
TSharedRef<ITableRow> UE::Insights::SLogView::OnGenerateRow(TSharedPtr<FLogMessage> InLogMessage,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Generate a new list view row.
```

<a id="sym-981515"></a>

## UE::Insights::SLogView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 98 · prototype

```
void UE::Insights::SLogView::InitCommandList()
```

[Разбор связанной реализации](symbols-0982.md#sym-981437)

<a id="sym-981516"></a>

## UE::Insights::SLogView::OnMouseButtonClick

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 100 · prototype

```
void UE::Insights::SLogView::OnMouseButtonClick(TSharedPtr<FLogMessage> LogMessage)
```

[Разбор связанной реализации](symbols-0982.md#sym-981445)

<a id="sym-981517"></a>

## UE::Insights::SLogView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 101 · prototype

```
void UE::Insights::SLogView::OnSelectionChanged(TSharedPtr<FLogMessage> LogMessage,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0982.md#sym-981446)

<a id="sym-981518"></a>

## UE::Insights::SLogView::OnSelectedLogMessageChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 102 · prototype

```
void UE::Insights::SLogView::OnSelectedLogMessageChanged(TSharedPtr<FLogMessage> LogMessage)
```

[Разбор связанной реализации](symbols-0982.md#sym-981444)

<a id="sym-981519"></a>

## UE::Insights::SLogView::FilterTextBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 104 · prototype

```
void UE::Insights::SLogView::FilterTextBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0982.md#sym-981447)

<a id="sym-981520"></a>

## UE::Insights::SLogView::OnFilterChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 105 · prototype

```
void UE::Insights::SLogView::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0982.md#sym-981448)

<a id="sym-981521"></a>

## UE::Insights::SLogView::UpdateStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 107 · prototype

```
void UE::Insights::SLogView::UpdateStatsText()
```

[Разбор связанной реализации](symbols-0982.md#sym-981449)

<a id="sym-981522"></a>

## UE::Insights::SLogView::GetStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 108 · prototype

```
FText UE::Insights::SLogView::GetStatsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981450)

<a id="sym-981523"></a>

## UE::Insights::SLogView::GetStatsTextColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 109 · prototype

```
FSlateColor UE::Insights::SLogView::GetStatsTextColor() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981451)

<a id="sym-981524"></a>

## UE::Insights::SLogView::ListView_GetContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 111 · prototype

```
TSharedPtr<SWidget> UE::Insights::SLogView::ListView_GetContextMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981452)

<a id="sym-981525"></a>

## UE::Insights::SLogView::MakeVerbosityThresholdMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 112 · prototype

```
TSharedRef<SWidget> UE::Insights::SLogView::MakeVerbosityThresholdMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981454)

<a id="sym-981526"></a>

## UE::Insights::SLogView::CreateVerbosityThresholdMenuSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 113 · prototype

```
void UE::Insights::SLogView::CreateVerbosityThresholdMenuSection(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981455)

<a id="sym-981527"></a>

## UE::Insights::SLogView::MakeCategoryFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 114 · prototype

```
TSharedRef<SWidget> UE::Insights::SLogView::MakeCategoryFilterMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981456)

<a id="sym-981528"></a>

## UE::Insights::SLogView::CreateCategoriesFilterMenuSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 115 · prototype

```
void UE::Insights::SLogView::CreateCategoriesFilterMenuSection(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981457)

<a id="sym-981529"></a>

## UE::Insights::SLogView::VerbosityThreshold_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 117 · prototype

```
bool UE::Insights::SLogView::VerbosityThreshold_IsChecked(ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981458)

<a id="sym-981530"></a>

## UE::Insights::SLogView::VerbosityThreshold_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 118 · prototype

```
void UE::Insights::SLogView::VerbosityThreshold_Execute(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0982.md#sym-981459)

<a id="sym-981531"></a>

## UE::Insights::SLogView::VerbosityThreshold_GetSuffixGlyph

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 119 · prototype

```
const FSlateBrush * UE::Insights::SLogView::VerbosityThreshold_GetSuffixGlyph(ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981460)

<a id="sym-981532"></a>

## UE::Insights::SLogView::VerbosityThreshold_GetSuffixColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 120 · prototype

```
FSlateColor UE::Insights::SLogView::VerbosityThreshold_GetSuffixColor(ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981461)

<a id="sym-981533"></a>

## UE::Insights::SLogView::ShowHideAllCategories_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 122 · prototype

```
bool UE::Insights::SLogView::ShowHideAllCategories_IsChecked() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981462)

<a id="sym-981534"></a>

## UE::Insights::SLogView::ShowHideAllCategories_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 123 · prototype

```
void UE::Insights::SLogView::ShowHideAllCategories_Execute()
```

[Разбор связанной реализации](symbols-0982.md#sym-981463)

<a id="sym-981535"></a>

## UE::Insights::SLogView::IsLogCategoryEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 125 · prototype

```
bool UE::Insights::SLogView::IsLogCategoryEnabled(FName InName) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981464)

<a id="sym-981536"></a>

## UE::Insights::SLogView::ToggleCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 126 · prototype

```
void UE::Insights::SLogView::ToggleCategory(FName InName)
```

[Разбор связанной реализации](symbols-0982.md#sym-981465)

<a id="sym-981537"></a>

## UE::Insights::SLogView::CanHideSelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 128 · prototype

```
bool UE::Insights::SLogView::CanHideSelectedCategory() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981466)

<a id="sym-981538"></a>

## UE::Insights::SLogView::HideSelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 129 · prototype

```
void UE::Insights::SLogView::HideSelectedCategory()
```

[Разбор связанной реализации](symbols-0982.md#sym-981467)

<a id="sym-981539"></a>

## UE::Insights::SLogView::CanShowOnlySelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 131 · prototype

```
bool UE::Insights::SLogView::CanShowOnlySelectedCategory() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981468)

<a id="sym-981540"></a>

## UE::Insights::SLogView::ShowOnlySelectedCategory

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 132 · prototype

```
void UE::Insights::SLogView::ShowOnlySelectedCategory()
```

[Разбор связанной реализации](symbols-0982.md#sym-981469)

<a id="sym-981541"></a>

## UE::Insights::SLogView::CanShowAllCategories

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 134 · prototype

```
bool UE::Insights::SLogView::CanShowAllCategories() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981470)

<a id="sym-981542"></a>

## UE::Insights::SLogView::ShowAllCategories

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 135 · prototype

```
void UE::Insights::SLogView::ShowAllCategories()
```

[Разбор связанной реализации](symbols-0982.md#sym-981471)

<a id="sym-981543"></a>

## UE::Insights::SLogView::CanToggleTimeFormat

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 137 · prototype

```
bool UE::Insights::SLogView::CanToggleTimeFormat() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981472)

<a id="sym-981544"></a>

## UE::Insights::SLogView::ToggleTimeFormat

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 138 · prototype

```
void UE::Insights::SLogView::ToggleTimeFormat()
```

[Разбор связанной реализации](symbols-0982.md#sym-981473)

<a id="sym-981545"></a>

## UE::Insights::SLogView::GetTimeFormatColumnName

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 139 · prototype

```
FText UE::Insights::SLogView::GetTimeFormatColumnName() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981474)

<a id="sym-981546"></a>

## UE::Insights::SLogView::AppendFormatMessageDetailed

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 141 · prototype

```
void UE::Insights::SLogView::AppendFormatMessageDetailed(const FLogMessageRecord & Log,TStringBuilderBase<TCHAR> & InOutStringBuilder) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981476)

<a id="sym-981547"></a>

## UE::Insights::SLogView::AppendFormatMessageDelimitedHeader

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 142 · prototype

```
void UE::Insights::SLogView::AppendFormatMessageDelimitedHeader(TStringBuilderBase<TCHAR> & InOutStringBuilder,TCHAR Separator=TEXT ('\t')) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981477)

<a id="sym-981548"></a>

## UE::Insights::SLogView::AppendFormatMessageDelimited

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 143 · prototype

```
void UE::Insights::SLogView::AppendFormatMessageDelimited(const FLogMessageRecord & Log,TStringBuilderBase<TCHAR> & InOutStringBuilder,TCHAR Separator=TEXT ('\t')) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981478)

<a id="sym-981549"></a>

## UE::Insights::SLogView::CanCopySelected

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 145 · prototype

```
bool UE::Insights::SLogView::CanCopySelected() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981479)

<a id="sym-981550"></a>

## UE::Insights::SLogView::CopySelected

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 146 · prototype

```
void UE::Insights::SLogView::CopySelected() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981480)

<a id="sym-981551"></a>

## UE::Insights::SLogView::CanCopyMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 148 · prototype

```
bool UE::Insights::SLogView::CanCopyMessage() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981481)

<a id="sym-981552"></a>

## UE::Insights::SLogView::CopyMessage

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 149 · prototype

```
void UE::Insights::SLogView::CopyMessage() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981482)

<a id="sym-981553"></a>

## UE::Insights::SLogView::CanCopyRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 151 · prototype

```
bool UE::Insights::SLogView::CanCopyRange() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981483)

<a id="sym-981554"></a>

## UE::Insights::SLogView::CopyRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 152 · prototype

```
void UE::Insights::SLogView::CopyRange() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981484)

<a id="sym-981555"></a>

## UE::Insights::SLogView::CanCopyAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 154 · prototype

```
bool UE::Insights::SLogView::CanCopyAll() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981486)

<a id="sym-981556"></a>

## UE::Insights::SLogView::CopyAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 155 · prototype

```
void UE::Insights::SLogView::CopyAll() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981487)

<a id="sym-981557"></a>

## UE::Insights::SLogView::CanSaveRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 157 · prototype

```
bool UE::Insights::SLogView::CanSaveRange() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981489)

<a id="sym-981558"></a>

## UE::Insights::SLogView::SaveRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 158 · prototype

```
void UE::Insights::SLogView::SaveRange() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981490)

<a id="sym-981559"></a>

## UE::Insights::SLogView::CanSaveAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 160 · prototype

```
bool UE::Insights::SLogView::CanSaveAll() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981491)

<a id="sym-981560"></a>

## UE::Insights::SLogView::SaveAll

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 161 · prototype

```
void UE::Insights::SLogView::SaveAll() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981492)

<a id="sym-981561"></a>

## UE::Insights::SLogView::SaveLogsToFile

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 163 · prototype

```
void UE::Insights::SLogView::SaveLogsToFile(bool bSaveLogsInSelectedRangeOnly) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981493)

<a id="sym-981562"></a>

## UE::Insights::SLogView::CanOpenSource

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 165 · prototype

```
bool UE::Insights::SLogView::CanOpenSource() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981495)

<a id="sym-981563"></a>

## UE::Insights::SLogView::OpenSource

Source/Developer/TraceInsights/Private/Insights/Widgets/SLogView.h, строка 166 · prototype

```
void UE::Insights::SLogView::OpenSource() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981496)

<a id="sym-981564"></a>

## Insights::SMajorTabWindow::SMajorTabWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 45 · function

```
Insights::SMajorTabWindow::SMajorTabWindow(const FName & InMajorTabId)
```

AST · строки 45–49

```
46 Инициализирует — : MajorTabId(InMajorTabId) , DurationActive(0.0f)
48 Пустое тело функции.
```

<a id="sym-981565"></a>

## Insights::SMajorTabWindow::~SMajorTabWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 53 · function

```
Insights::SMajorTabWindow::~SMajorTabWindow()
```

AST · строки 53–64

```
55 Вызывает CloseAllOpenTabs()
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (DurationActive > 0.0f && FEngineAnalytics::IsAvailable())
60     Объявляет — FString EventName = GetAnalyticsEventName();
61     Вызывает FEngineAnalytics::GetProvider().RecordEvent(EventName, FAnalyticsEventAttribute(TEXT("Duration"), DurationActive))
```

<a id="sym-981566"></a>

## Insights::SMajorTabWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 68 · function

```
const TCHAR * Insights::SMajorTabWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.MajorTabWindow". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("Insights.Usage.MajorTabWindow")
```

<a id="sym-981567"></a>

## Insights::SMajorTabWindow::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 75 · function

```
void Insights::SMajorTabWindow::Reset()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-981568"></a>

## Insights::SMajorTabWindow::ShowTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 81 · function

```
void Insights::SMajorTabWindow::ShowTab(const FName & TabId)
```

AST · строки 81–87

```
83 Если (TabManager->HasTabSpawner(TabId))
85   Вызывает TabManager->TryInvokeTab(TabId)
```

<a id="sym-981569"></a>

## Insights::SMajorTabWindow::HideTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 91 · function

```
void Insights::SMajorTabWindow::HideTab(const FName & TabId)
```

AST · строки 91–98

```
93 Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabId);
94 Если (Tab.IsValid())
96   Вызывает Tab->RequestCloseTab()
```

<a id="sym-981570"></a>

## Insights::SMajorTabWindow::AddOpenTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 102 · function

```
void Insights::SMajorTabWindow::AddOpenTab(const TSharedRef<SDockTab> & DockTab)
```

AST · строки 102–106

```
104 Вызывает UE_LOGF(TraceInsights, Log, "[Tab] SHOW %ls", *DockTab->GetContent()->GetTypeAsString())
105 Вызывает OpenTabs.Add(DockTab)
```

<a id="sym-981571"></a>

## Insights::SMajorTabWindow::RemoveOpenTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 110 · function

```
void Insights::SMajorTabWindow::RemoveOpenTab(const TSharedRef<SDockTab> & DockTab)
```

AST · строки 110–114

```
112 Вызывает UE_LOGF(TraceInsights, Log, "[Tab] HIDE %ls", *DockTab->GetContent()->GetTypeAsString())
113 Вызывает OpenTabs.Remove(DockTab)
```

<a id="sym-981572"></a>

## Insights::SMajorTabWindow::CloseAllOpenTabs

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 118 · function

```
void Insights::SMajorTabWindow::CloseAllOpenTabs()
```

AST · строки 118–134

```
120 Вызывает WindowClosedEvent.Broadcast()
123 Объявляет — TArray<TSharedPtr<SDockTab>> LocalOpenTabs;
124 Перебор — for (TSharedPtr<SDockTab>& Tab : OpenTabs)
126   Вызывает LocalOpenTabs.Add(Tab)
128 Перебор — for (TSharedPtr<SDockTab>& Tab : LocalOpenTabs)
130   Вызывает Tab->RequestCloseTab()
132 Вызывает LocalOpenTabs.Reset()
133 Вызывает check(OpenTabs.IsEmpty())
```

<a id="sym-981573"></a>

## Insights::SMajorTabWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 138 · function

```
TSharedRef<FWorkspaceItem> Insights::SMajorTabWindow::CreateWorkspaceMenuGroup()
```

AST · строки 138–142

```
140 Вызывает check(TabManager.IsValid())
141 Возвращает TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("MajorTabMenuGroupName", "Insights"))
```

<a id="sym-981574"></a>

## Insights::SMajorTabWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 146 · function

```
void Insights::SMajorTabWindow::RegisterTabSpawners()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-981575"></a>

## Insights::SMajorTabWindow::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 153 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void Insights::SMajorTabWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST с фрагментами · строки 153–300

```
155 Объявляет — using namespace UE::Insights;
160 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
162 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(FTraceInsightsModule::GetUnrealInsightsLayoutIni(), LayoutToSave); };
166 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
170 Объявляет — TSharedRef<FWorkspaceItem> MenuGroup = CreateWorkspaceMenuGroup();
171 Записывает в WorkspaceMenuGroup значение MenuGroup
173 Записывает в Extension значение MakeShared<FInsightsMajorTabExtender>(TabManager, MenuGroup)
175 Вызывает RegisterTabSpawners()
179 Объявляет — FTraceInsightsModule& TraceInsightsModule = FModuleManager::GetModuleChecked<FTraceInsightsModule>("TraceInsights");
181 Объявляет — const FOnRegisterMajorTabExtensions* ExtensionDelegate = TraceInsightsModule.FindMajorTabLayoutExtension(GetMajorTabId());
182 Если (ExtensionDelegate)
184   Вызывает ExtensionDelegate->Broadcast(*Extension)
188 Перебор — for (const FMinorTabConfig& MinorTabConfig : Extension->GetMinorTabs())
190   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = TabManager->RegisterTabSpawner(MinorTabConfig.TabId, MinorTabConfig.OnSpawnTab, MinorTabConfig.CanSpawnTab);
192   Вызывает TabSpawnerEntry .SetDisplayName(MinorTabConfig.TabLabel) .SetTooltipText(MinorTabConfig.TabTooltip) .SetIcon(MinorTabConfig.TabIcon) .SetReuseTabMethod(MinorTabConfig.OnFindTabToReuse)
198   Если (MinorTabConfig.WorkspaceGroup.IsValid())
200     Вызывает TabSpawnerEntry.SetGroup(MinorTabConfig.WorkspaceGroup.ToSharedRef())
205 Объявляет — FInsightsMajorTabConfig TabConfig = TraceInsightsModule.FindMajorTabConfig(GetMajorTabId());
208 Объявляет — TSharedRef<FTabManager::FLayout> Layout = [&TabConfig, this]() -> TSharedRef<FTabManager::FLayout> { if (TabConfig.Layout.IsValid()) { return TabConfig.Layout.ToSharedRef(); } else { return CreateDefaultTabLayout(); } }();
220 Вызывает Layout->ProcessExtensions(Extension->GetLayoutExtender())
221 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(FTraceInsightsModule::GetUnrealInsightsLayoutIni(), Layout)
224 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>(), Extension->GetMenuExtender());
225 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("MenuLabel", "Menu"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SMajorTabWindow::FillMenu, TabManager), FName(TEXT("Menu")) )
232 Ветка препроцессора — #if !WITH_EDITOR
233   Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
234   Вызывает MenuWidget->SetClipping(EWidgetClipping::ClipToBoundsWithoutIntersecting)
237 Операция — ChildSlot [ SNew(SOverlay) #if !WITH_EDITOR // Menu + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(34.0f, -60.0f, 0.0f, 0.0f) [ MenuWidget ] #endif // Overlay slot for the main window area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 5.0f)) [ CreateToolbar(Extension->GetMenuExtender()) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, ConstructUnderWindow, false, EOutputCanBeNullptr::IfNoTabValid).ToSharedRef() ] ] // Session hint overlay + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility_Lambda([this]() { return IsValidSession() ? EVisibility::Collapsed : EVisibility::Visible; }) .BorderImage(FAppStyle::Get().GetBrush("PopupText.Background")) .Padding(8.0f) [ SNew(STextBlock) #if WITH_EDITOR .Text(LOCTEXT("NoTraceOverlayText", "No trace data available.")) #else .Text(LOCTEXT("SelectTraceOverlayText", "Please select a trace.")) #endif ] ] ]
293 Ветка препроцессора — #if !WITH_EDITOR
295   Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
299 Вызывает TraceInsightsModule.OnMajorTabCreated().Broadcast(GetMajorTabId(), TabManager.ToSharedRef())
```

<a id="sym-981576"></a>

## Insights::SMajorTabWindow::Construct::__anond7944ad50102

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 163 · function

```
Insights::SMajorTabWindow::Construct::__anond7944ad50102(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — []
164 Вызывает FLayoutSaveRestore::SaveToConfig(FTraceInsightsModule::GetUnrealInsightsLayoutIni(), LayoutToSave)
```

<a id="sym-981577"></a>

## Insights::SMajorTabWindow::Construct::__anond7944ad50202

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 209 · function

```
TSharedRef<FTabManager::FLayout> Insights::SMajorTabWindow::Construct::__anond7944ad50202()
```

Лямбда AST · строки 209–218

```
208 Захват лямбды — [&TabConfig, this]
210 Если (TabConfig.Layout.IsValid())
212   Возвращает TabConfig.Layout.ToSharedRef()
214 Иначе
216   Возвращает CreateDefaultTabLayout()
```

<a id="sym-981578"></a>

## Insights::SMajorTabWindow::Construct::__anond7944ad50302

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 279 · function

```
Insights::SMajorTabWindow::Construct::__anond7944ad50302()
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [this]
279 Возвращает IsValidSession() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981579"></a>

## Insights::SMajorTabWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 306 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> Insights::SMajorTabWindow::CreateDefaultTabLayout() const
```

AST · строки 306–320

```
308 Возвращает FTabManager::NewLayout("InsightsMajorTabLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->SetHideTabWell(true) ) )
```

<a id="sym-981580"></a>

## Insights::SMajorTabWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 325 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> Insights::SMajorTabWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Возвращает результат SNew с аргументами SBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает SNew(SBox)
```

<a id="sym-981581"></a>

## Insights::SMajorTabWindow::FillMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 332 · function

```
void Insights::SMajorTabWindow::FillMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 332–342

```
334 Если (!TabManager.IsValid())
336   Завершает вызов без значения
339 Вызывает UE::Insights::FInsightsManager::Get()->GetInsightsMenuBuilder()->PopulateMenu(MenuBuilder)
341 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-981582"></a>

## Insights::SMajorTabWindow::IsValidSession

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 346 · function

```
bool Insights::SMajorTabWindow::IsValidSession() const
```

AST · строки 346–349

```
348 Возвращает UE::Insights::FInsightsManager::Get()->GetSession().IsValid()
```

<a id="sym-981583"></a>

## Insights::SMajorTabWindow::UpdateActiveDuration

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 353 · function

```
EActiveTimerReturnType Insights::SMajorTabWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

AST · строки 353–359

```
355 Обновляет DurationActive операцией += с InDeltaTime
358 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-981584"></a>

## Insights::SMajorTabWindow::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 363 · function

```
void Insights::SMajorTabWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 363–371

```
365 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
367 Если (!ActiveTimerHandle.IsValid())
369   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SMajorTabWindow::UpdateActiveDuration))
```

<a id="sym-981585"></a>

## Insights::SMajorTabWindow::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 375 · function

```
void Insights::SMajorTabWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 375–384

```
377 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
379 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
380 Если (PinnedActiveTimerHandle.IsValid())
382   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
```

<a id="sym-981586"></a>

## Insights::SMajorTabWindow::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 388 · function

```
FReply Insights::SMajorTabWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 388–398

```
390 Если (CommandList.IsValid())
392   Возвращает CommandList->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
394 Иначе
396   Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-981587"></a>

## Insights::SMajorTabWindow::OnDragOver

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 402 · function

```
FReply Insights::SMajorTabWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 402–410

```
404 Если (UE::Insights::FInsightsManager::Get()->OnDragOver(DragDropEvent))
406   Возвращает FReply::Handled()
409 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-981588"></a>

## Insights::SMajorTabWindow::OnDrop

Source/Developer/TraceInsights/Private/Insights/Widgets/SMajorTabWindow.cpp, строка 414 · function

```
FReply Insights::SMajorTabWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 414–422

```
416 Если (UE::Insights::FInsightsManager::Get()->OnDrop(DragDropEvent))
418   Возвращает FReply::Handled()
421 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-981589"></a>

## UE::Insights::FModule::FModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 38 · function

```
UE::Insights::FModule::FModule(const TraceServices::FModule * InModule)
```

AST · строки 38–42

```
39 Инициализирует — : Module(InModule)
41 Вызывает check(InModule)
```

<a id="sym-981590"></a>

## UE::Insights::FModule::GetModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 44 · function

```
const TraceServices::FModule * UE::Insights::FModule::GetModule() const
```

AST · строки 44–47

```
46 Возвращает Module
```

<a id="sym-981591"></a>

## UE::Insights::FModule::GetBaseAddress

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 49 · function

```
uint64 UE::Insights::FModule::GetBaseAddress() const
```

AST · строки 49–52

```
51 Возвращает Module->Base
```

<a id="sym-981592"></a>

## UE::Insights::FModule::GetAddressRangeText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 54 · function

```
FText UE::Insights::FModule::GetAddressRangeText() const
```

AST · строки 54–59

```
56 Объявляет — TStringBuilder<64> Sb;
57 Вызывает Sb.Appendf(TEXT("0x%012llX-0x%012llX"), Module->Base, Module->Base + Module->Size)
58 Возвращает FText::FromStringView(Sb.ToView())
```

<a id="sym-981593"></a>

## UE::Insights::FModule::GetModuleNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 61 · function

```
FText UE::Insights::FModule::GetModuleNameText() const
```

Возвращает результат FText::FromStringView с аргументами Module->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FText::FromStringView(Module->Name)
```

<a id="sym-981594"></a>

## UE::Insights::FModule::GetModuleFullNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 66 · function

```
FText UE::Insights::FModule::GetModuleFullNameText() const
```

Возвращает результат FText::FromStringView с аргументами Module->FullName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FText::FromStringView(Module->FullName)
```

<a id="sym-981595"></a>

## UE::Insights::FModule::GetDiscoveredSymbolCount

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 71 · function

```
uint32 UE::Insights::FModule::GetDiscoveredSymbolCount() const
```

AST · строки 71–75

```
74 Возвращает Module->Stats.Discovered + Module->Stats.Cached
```

<a id="sym-981596"></a>

## UE::Insights::FModule::GetDiscoveredAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 77 · function

```
FText UE::Insights::FModule::GetDiscoveredAsText() const
```

AST · строки 77–86

```
80 Объявляет — const uint32 DiscoveredSymbolCount = GetDiscoveredSymbolCount();
81 Если (DiscoveredSymbolCount != Module->Stats.Cached + Module->Stats.Resolved + Module->Stats.Failed)
83   Возвращает FText::Format(LOCTEXT("DiscoveredStarredFmt", "{0} (!)"), FText::AsNumber(DiscoveredSymbolCount))
85 Возвращает FText::AsNumber(DiscoveredSymbolCount)
```

<a id="sym-981597"></a>

## UE::Insights::FModule::GetCachedSymbolCount

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 88 · function

```
uint32 UE::Insights::FModule::GetCachedSymbolCount() const
```

AST · строки 88–91

```
90 Возвращает Module->Stats.Cached
```

<a id="sym-981598"></a>

## UE::Insights::FModule::GetCachedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 93 · function

```
FText UE::Insights::FModule::GetCachedAsText() const
```

AST · строки 93–96

```
95 Возвращает FText::AsNumber(GetCachedSymbolCount())
```

<a id="sym-981599"></a>

## UE::Insights::FModule::GetResolvedSymbolCount

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 98 · function

```
uint32 UE::Insights::FModule::GetResolvedSymbolCount() const
```

AST · строки 98–101

```
100 Возвращает Module->Stats.Resolved
```

<a id="sym-981600"></a>

## UE::Insights::FModule::GetResolvedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 103 · function

```
FText UE::Insights::FModule::GetResolvedAsText() const
```

AST · строки 103–106

```
105 Возвращает FText::AsNumber(GetResolvedSymbolCount())
```

<a id="sym-981601"></a>

## UE::Insights::FModule::GetFailedSymbolCount

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 108 · function

```
uint32 UE::Insights::FModule::GetFailedSymbolCount() const
```

AST · строки 108–111

```
110 Возвращает Module->Stats.Failed
```

<a id="sym-981602"></a>

## UE::Insights::FModule::GetFailedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 113 · function

```
FText UE::Insights::FModule::GetFailedAsText() const
```

AST · строки 113–116

```
115 Возвращает FText::AsNumber(GetFailedSymbolCount())
```

<a id="sym-981603"></a>

## UE::Insights::FModule::GetAvailableSymbolCount

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 118 · function

```
uint32 UE::Insights::FModule::GetAvailableSymbolCount() const
```

AST · строки 118–121

```
120 Возвращает Module->Stats.Available
```

<a id="sym-981604"></a>

## UE::Insights::FModule::GetAvailableAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 123 · function

```
FText UE::Insights::FModule::GetAvailableAsText() const
```

AST · строки 123–126

```
125 Возвращает FText::AsNumber(GetAvailableSymbolCount())
```

<a id="sym-981605"></a>

## UE::Insights::FModule::GetStatusText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 128 · function

```
FText UE::Insights::FModule::GetStatusText() const
```

AST · строки 128–131

```
130 Возвращает FText::FromStringView(ModuleStatusToString(Module->Status.load()))
```

<a id="sym-981606"></a>

## UE::Insights::FModule::GetSymbolsFileText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 133 · function

```
FText UE::Insights::FModule::GetSymbolsFileText() const
```

AST · строки 133–136

```
135 Возвращает Module->StatusMessage ? FText::FromStringView(Module->StatusMessage) : FText()
```

<a id="sym-981607"></a>

## UE::Insights::FModule::GetToolTipText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 138 · function

```
FText UE::Insights::FModule::GetToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает FText()
```

<a id="sym-981608"></a>

## UE::Insights::FModule::GetSize

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 140 · function

```
uint32 UE::Insights::FModule::GetSize() const
```

AST · строки 140–143

```
142 Возвращает Module->Size
```

<a id="sym-981609"></a>

## UE::Insights::FModule::GetSizeAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 145 · function

```
FText UE::Insights::FModule::GetSizeAsText() const
```

AST · строки 145–148

```
147 Возвращает FText::AsNumber(GetSize())
```

<a id="sym-981610"></a>

## UE::Insights::FModule::GetSizeAsToolTipText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 150 · function

```
FText UE::Insights::FModule::GetSizeAsToolTipText() const
```

AST · строки 150–155

```
152 Объявляет — TStringBuilder<64> Sb;
153 Вызывает Sb.Appendf(TEXT("0x%X"), Module->Size)
154 Возвращает FText::FromStringView(Sb.ToView())
```

<a id="sym-981611"></a>

## UE::Insights::SModuleRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 167 · function

```
UE::Insights::SModuleRow::SLATE_BEGIN_ARGS(SModuleRow)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-981612"></a>

## UE::Insights::SModuleRow::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 178 · function

```
void UE::Insights::SModuleRow::Construct(const FArguments & InArgs,TSharedPtr<FModule> InModule,TSharedRef<SModulesView> InParentWidget,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 178–196

```
180 Записывает в WeakModule значение MoveTemp(InModule)
181 Записывает в WeakParentWidget значение InParentWidget
183 Вызывает SMultiColumnTableRow<TSharedPtr<FModule>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
185 Объявляет — TSharedRef<SWidget> Row = ChildSlot.GetChildAt(0);
187 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FInsightsStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SModuleRow::GetBackgroundColor) [ Row ] ]
```

<a id="sym-981613"></a>

## UE::Insights::SModuleRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 199 · function

```
TSharedRef<SWidget> UE::Insights::SModuleRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 199–307

```
201 Если (ColumnName == ModulesViewColumns::AddressRangeColumnName)
203   Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Font(FInsightsStyle::Get().GetFontStyle("Mono.10")) .ColorAndOpacity(this, &SModuleRow::GetAddressRangeColor) .Text(this, &SModuleRow::GetAddressRange) ]
212 Иначе
212   Если (ColumnName == ModulesViewColumns::ModuleNameColumnName)
214     Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .Text(this, &SModuleRow::GetModuleName) .ToolTipText(this, &SModuleRow::GetModuleFullName) ]
222   Иначе
222     Если (ColumnName == ModulesViewColumns::DiscoveredColumnName)
224       Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetDiscoveredColor) .Text(this, &SModuleRow::GetDiscoveredAsText) ]
232     Иначе
232       Если (ColumnName == ModulesViewColumns::CachedColumnName)
234         Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetCachedColor) .Text(this, &SModuleRow::GetCachedAsText) ]
242       Иначе
242         Если (ColumnName == ModulesViewColumns::ResolvedColumnName)
244           Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetResolvedColor) .Text(this, &SModuleRow::GetResolvedAsText) ]
252         Иначе
252           Если (ColumnName == ModulesViewColumns::FailedColumnName)
254             Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetFailedColor) .Text(this, &SModuleRow::GetFailedAsText) ]
262           Иначе
262             Если (ColumnName == ModulesViewColumns::AvailableColumnName)
264               Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetStatusColor) .Text(this, &SModuleRow::GetAvailableAsText) ]
272             Иначе
272               Если (ColumnName == ModulesViewColumns::StatusColumnName)
274                 Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetStatusColor) .Text(this, &SModuleRow::GetStatus) ]
282               Иначе
282                 Если (ColumnName == ModulesViewColumns::SymbolsFileColumnName)
284                   Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetStatusColor) .Text(this, &SModuleRow::GetSymbolsFile) ]
292                 Иначе
292                   Если (ColumnName == ModulesViewColumns::SizeColumnName)
294                     Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) [ SNew(STextBlock) .ColorAndOpacity(this, &SModuleRow::GetSizeColor) .Text(this, &SModuleRow::GetSizeAsText) .ToolTipText(this, &SModuleRow::GetSizeAsToolTipText) ]
303                   Иначе
305                     Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-981614"></a>

## UE::Insights::SModuleRow::GetAddressRange

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 309 · function

```
FText UE::Insights::SModuleRow::GetAddressRange() const
```

AST · строки 309–320

```
311 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
312 Если (ModulePin.IsValid())
314   Возвращает ModulePin->GetAddressRangeText()
316 Иначе
318   Возвращает FText()
```

<a id="sym-981615"></a>

## UE::Insights::SModuleRow::GetModuleName

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 322 · function

```
FText UE::Insights::SModuleRow::GetModuleName() const
```

AST · строки 322–333

```
324 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
325 Если (ModulePin.IsValid())
327   Возвращает ModulePin->GetModuleNameText()
329 Иначе
331   Возвращает FText()
```

<a id="sym-981616"></a>

## UE::Insights::SModuleRow::GetModuleFullName

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 335 · function

```
FText UE::Insights::SModuleRow::GetModuleFullName() const
```

AST · строки 335–346

```
337 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
338 Если (ModulePin.IsValid())
340   Возвращает ModulePin->GetModuleFullNameText()
342 Иначе
344   Возвращает FText()
```

<a id="sym-981617"></a>

## UE::Insights::SModuleRow::GetDiscoveredAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 348 · function

```
FText UE::Insights::SModuleRow::GetDiscoveredAsText() const
```

AST · строки 348–359

```
350 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
351 Если (ModulePin.IsValid())
353   Возвращает ModulePin->GetDiscoveredAsText()
355 Иначе
357   Возвращает FText()
```

<a id="sym-981618"></a>

## UE::Insights::SModuleRow::GetCachedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 361 · function

```
FText UE::Insights::SModuleRow::GetCachedAsText() const
```

AST · строки 361–372

```
363 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
364 Если (ModulePin.IsValid())
366   Возвращает ModulePin->GetCachedAsText()
368 Иначе
370   Возвращает FText()
```

<a id="sym-981619"></a>

## UE::Insights::SModuleRow::GetResolvedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 374 · function

```
FText UE::Insights::SModuleRow::GetResolvedAsText() const
```

AST · строки 374–385

```
376 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
377 Если (ModulePin.IsValid())
379   Возвращает ModulePin->GetResolvedAsText()
381 Иначе
383   Возвращает FText()
```

<a id="sym-981620"></a>

## UE::Insights::SModuleRow::GetFailedAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 387 · function

```
FText UE::Insights::SModuleRow::GetFailedAsText() const
```

AST · строки 387–398

```
389 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
390 Если (ModulePin.IsValid())
392   Возвращает ModulePin->GetFailedAsText()
394 Иначе
396   Возвращает FText()
```

<a id="sym-981621"></a>

## UE::Insights::SModuleRow::GetAvailableAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 400 · function

```
FText UE::Insights::SModuleRow::GetAvailableAsText() const
```

AST · строки 400–411

```
402 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
403 Если (ModulePin.IsValid())
405   Возвращает ModulePin->GetAvailableAsText()
407 Иначе
409   Возвращает FText()
```

<a id="sym-981622"></a>

## UE::Insights::SModuleRow::GetStatus

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 413 · function

```
FText UE::Insights::SModuleRow::GetStatus() const
```

AST · строки 413–424

```
415 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
416 Если (ModulePin.IsValid())
418   Возвращает ModulePin->GetStatusText()
420 Иначе
422   Возвращает FText()
```

<a id="sym-981623"></a>

## UE::Insights::SModuleRow::GetSymbolsFile

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 426 · function

```
FText UE::Insights::SModuleRow::GetSymbolsFile() const
```

AST · строки 426–437

```
428 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
429 Если (ModulePin.IsValid())
431   Возвращает ModulePin->GetSymbolsFileText()
433 Иначе
435   Возвращает FText()
```

<a id="sym-981624"></a>

## UE::Insights::SModuleRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 439 · function

```
FText UE::Insights::SModuleRow::GetRowToolTip() const
```

AST · строки 439–450

```
441 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
442 Если (ModulePin.IsValid())
444   Возвращает ModulePin->GetToolTipText()
446 Иначе
448   Возвращает FText()
```

<a id="sym-981625"></a>

## UE::Insights::SModuleRow::GetSizeAsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 452 · function

```
FText UE::Insights::SModuleRow::GetSizeAsText() const
```

AST · строки 452–463

```
454 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
455 Если (ModulePin.IsValid())
457   Возвращает ModulePin->GetSizeAsText()
459 Иначе
461   Возвращает FText()
```

<a id="sym-981626"></a>

## UE::Insights::SModuleRow::GetSizeAsToolTipText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 465 · function

```
FText UE::Insights::SModuleRow::GetSizeAsToolTipText() const
```

AST · строки 465–476

```
467 Объявляет — const TSharedPtr<FModule> ModulePin = WeakModule.Pin();
468 Если (ModulePin.IsValid())
470   Возвращает ModulePin->GetSizeAsToolTipText()
472 Иначе
474   Возвращает FText()
```

<a id="sym-981627"></a>

## UE::Insights::SModuleRow::GetRedColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 478 · function

```
const FLinearColor UE::Insights::SModuleRow::GetRedColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.7f, 0.7f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает FLinearColor(1.0f, 0.7f, 0.7f, 1.0f)
```

<a id="sym-981628"></a>

## UE::Insights::SModuleRow::GetYellowColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 479 · function

```
const FLinearColor UE::Insights::SModuleRow::GetYellowColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.9f, 0.6f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает FLinearColor(1.0f, 0.9f, 0.6f, 1.0f)
```

<a id="sym-981629"></a>

## UE::Insights::SModuleRow::GetGreenColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 480 · function

```
const FLinearColor UE::Insights::SModuleRow::GetGreenColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 1.0f, 0.7f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает FLinearColor(0.7f, 1.0f, 0.7f, 1.0f)
```

<a id="sym-981630"></a>

## UE::Insights::SModuleRow::GetWhileColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 481 · function

```
const FLinearColor UE::Insights::SModuleRow::GetWhileColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-981631"></a>

## UE::Insights::SModuleRow::GetGrayColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 482 · function

```
const FLinearColor UE::Insights::SModuleRow::GetGrayColor() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.5f, 0.5f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
```

<a id="sym-981632"></a>

## UE::Insights::SModuleRow::GetDarkGrayColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 483 · function

```
const FLinearColor UE::Insights::SModuleRow::GetDarkGrayColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.2f, 0.2f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–483

```
483 Возвращает FLinearColor(0.2f, 0.2f, 0.2f, 1.0f)
```

<a id="sym-981633"></a>

## UE::Insights::SModuleRow::GetBlackColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 484 · function

```
const FLinearColor UE::Insights::SModuleRow::GetBlackColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-981634"></a>

## UE::Insights::SModuleRow::GetBackgroundColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 486 · function

```
FSlateColor UE::Insights::SModuleRow::GetBackgroundColor() const
```

AST · строки 486–489

```
488 Возвращает FSlateColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-981635"></a>

## UE::Insights::SModuleRow::GetAddressRangeColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 491 · function

```
FSlateColor UE::Insights::SModuleRow::GetAddressRangeColor() const
```

AST · строки 491–494

```
493 Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
```

<a id="sym-981636"></a>

## UE::Insights::SModuleRow::GetDiscoveredColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 496 · function

```
FSlateColor UE::Insights::SModuleRow::GetDiscoveredColor() const
```

AST · строки 496–532

```
498 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
499 Если (ModulePin.IsValid())
501   Объявляет — const TraceServices::FModule* Module = ModulePin->GetModule();
502   Вызывает check(Module != nullptr)
504   Если (Module->Stats.Failed > 0)
506     Если (Module->Stats.Cached + Module->Stats.Resolved > Module->Stats.Failed)
508       Возвращает GetYellowColor()
510     Иначе
512       Возвращает GetRedColor()
515   Иначе
515     Если (Module->Stats.Cached > 0 || Module->Stats.Resolved > 0)
517       Возвращает GetGreenColor()
519     Иначе
519       Если (Module->Stats.Discovered > 0)
521         Возвращает GetWhileColor()
523       Иначе
525         Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
528 Иначе
530   Возвращает GetBlackColor()
```

<a id="sym-981637"></a>

## UE::Insights::SModuleRow::GetCachedColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 534 · function

```
FSlateColor UE::Insights::SModuleRow::GetCachedColor() const
```

AST · строки 534–555

```
536 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
537 Если (ModulePin.IsValid())
539   Объявляет — const TraceServices::FModule* Module = ModulePin->GetModule();
540   Вызывает check(Module != nullptr)
542   Если (Module->Stats.Cached > 0)
544     Возвращает GetGreenColor()
546   Иначе
548     Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
551 Иначе
553   Возвращает GetBlackColor()
```

<a id="sym-981638"></a>

## UE::Insights::SModuleRow::GetResolvedColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 557 · function

```
FSlateColor UE::Insights::SModuleRow::GetResolvedColor() const
```

AST · строки 557–578

```
559 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
560 Если (ModulePin.IsValid())
562   Объявляет — const TraceServices::FModule* Module = ModulePin->GetModule();
563   Вызывает check(Module != nullptr)
565   Если (Module->Stats.Resolved > 0)
567     Возвращает GetGreenColor()
569   Иначе
571     Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
574 Иначе
576   Возвращает GetBlackColor()
```

<a id="sym-981639"></a>

## UE::Insights::SModuleRow::GetFailedColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 580 · function

```
FSlateColor UE::Insights::SModuleRow::GetFailedColor() const
```

AST · строки 580–601

```
582 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
583 Если (ModulePin.IsValid())
585   Объявляет — const TraceServices::FModule* Module = ModulePin->GetModule();
586   Вызывает check(Module != nullptr)
588   Если (Module->Stats.Failed > 0)
590     Возвращает GetRedColor()
592   Иначе
594     Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
597 Иначе
599   Возвращает GetBlackColor()
```

<a id="sym-981640"></a>

## UE::Insights::SModuleRow::GetStatusColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 603 · function

```
FSlateColor UE::Insights::SModuleRow::GetStatusColor() const
```

AST · строки 603–633

```
605 Объявляет — TSharedPtr<FModule> ModulePin = WeakModule.Pin();
606 Если (ModulePin.IsValid())
608   Объявляет — const TraceServices::FModule* Module = ModulePin->GetModule();
609   Вызывает check(Module != nullptr)
611   Объявляет — const TraceServices::EModuleStatus Status = Module->Status;
612   Выбор ветви — switch (Status)
614     Ветка TraceServices::EModuleStatus::Pending
615       Возвращает GetYellowColor()
617     Ветка TraceServices::EModuleStatus::Loaded
618       Возвращает GetGreenColor()
620     Ветка TraceServices::EModuleStatus::VersionMismatch
621     Ветка TraceServices::EModuleStatus::NotFound
622     Ветка TraceServices::EModuleStatus::Failed
623       Возвращает GetRedColor()
625     Ветка default
626       Возвращает IsSelected() ? GetGrayColor() : GetDarkGrayColor()
629 Иначе
631   Возвращает GetBlackColor()
```

<a id="sym-981641"></a>

## UE::Insights::SModuleRow::GetSizeColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 635 · function

```
FSlateColor UE::Insights::SModuleRow::GetSizeColor() const
```

Возвращает результат GetWhileColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает GetWhileColor()
```

<a id="sym-981642"></a>

## UE::Insights::SModulesView::SModulesView

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 649 · function

```
UE::Insights::SModulesView::SModulesView()
```

AST · строки 649–655

```
650 Инициализирует — : LastUpdateTime(0.0) , SortColumn(ModulesViewColumns::DiscoveredColumnName) , SortMode(EColumnSortMode::Descending) , TotalSize(0)
654 Пустое тело функции.
```

<a id="sym-981643"></a>

## UE::Insights::SModulesView::~SModulesView

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 659 · function

```
UE::Insights::SModulesView::~SModulesView()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает Reset()
```

<a id="sym-981644"></a>

## UE::Insights::SModulesView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 666 · function

```
void UE::Insights::SModulesView::Reset()
```

AST · строки 666–674

```
670 Вызывает Modules.Reset()
671 Записывает в TotalSize значение 0
673 Вызывает ListView->RebuildList()
```

<a id="sym-981645"></a>

## UE::Insights::SModulesView::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 679 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SModulesView::Construct(const FArguments & InArgs)
```

AST · строки 679–900

```
681 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
684 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBox) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) .VAlign(VAlign_Fill) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(ListView, SListView<TSharedPtr<FModule>>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Single) .OnMouseButtonClick(this, &SModulesView::OnMouseButtonClick) .OnSelectionChanged(this, &SModulesView::OnSelectionChanged) .ListItemsSource(&Modules) .OnGenerateRow(this, &SModulesView::OnGenerateRow) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SModulesView::ListView_GetContextMenu)) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ModulesViewColumns::AddressRangeColumnName) .ManualWidth(320.0f) .DefaultLabel(LOCTEXT("AddressRangeColumn", "Address Range")) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::AddressRangeColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::SizeColumnName) .ManualWidth(80.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("SizeColumn", "Size")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::SizeColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::ModuleNameColumnName) .ManualWidth(300.0f) .DefaultLabel(LOCTEXT("ModuleNameColumn", "Name")) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::ModuleNameColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::DiscoveredColumnName) .ManualWidth(76.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("DiscoveredColumn", "Discovered")) .DefaultTooltip(LOCTEXT("DiscoveredColumnTooltip", "The total number of symbols discovered (used) in the trace.\nDiscovered = Cached + Resolved + Failed")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::DiscoveredColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::CachedColumnName) .ManualWidth(76.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("CachedColumn", "Cached")) .DefaultTooltip(LOCTEXT("CachedColumnTooltip", "The number of discovered symbols loaded from the cache (*.ucache file).")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::CachedColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::ResolvedColumnName) .ManualWidth(76.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("ResolvedColumn", "Resolved")) .DefaultTooltip(LOCTEXT("ResolvedColumnTooltip", "The number of discovered symbols successfully resolved in the current analysis session.")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::ResolvedColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::FailedColumnName) .ManualWidth(76.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("FailedColumn", "Failed")) .DefaultTooltip(LOCTEXT("FailedColumnTooltip", "The number of discovered symbols that failed to resolve.")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::FailedColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::AvailableColumnName) .ManualWidth(76.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .DefaultLabel(LOCTEXT("AvailableColumn", "Available")) .DefaultTooltip(LOCTEXT("AvailableColumnTooltip", "The total number of symbols available in the loaded symbols file.")) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::AvailableColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::StatusColumnName) .ManualWidth(100.0f) .DefaultLabel(LOCTEXT("StatusColumn", "Status")) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::StatusColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) + SHeaderRow::Column(ModulesViewColumns::SymbolsFileColumnName) .ManualWidth(800.0f) .DefaultLabel(LOCTEXT("SymbolsFileColumn", "Symbols File")) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &SModulesView::GetSortModeForColumn, ModulesViewColumns::SymbolsFileColumnName) .OnSort(this, &SModulesView::OnSortModeChanged) ) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Module stats + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SModulesView::GetStatsText) ] // Search Path Information + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) .FillWidth(1) [ SNew(SHorizontalBox) .ToolTip( SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SNew(STextBlock) .Text(this, &SModulesView::GetSymbolSearchPaths) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_SymbolDirectoryWarning", ".EXE/.DLL and .PDB files must all be located in the same folder.")) ] ] ) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SearchPaths", "Search Paths")) ] ] ] ]
```

<a id="sym-981646"></a>

## UE::Insights::SModulesView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 905 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> UE::Insights::SModulesView::OnGenerateRow(TSharedPtr<FModule> InModule,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 905–909

```
908 Возвращает SNew(SModuleRow, InModule, SharedThis(this), OwnerTable)
```

<a id="sym-981647"></a>

## UE::Insights::SModulesView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 913 · function

```
void UE::Insights::SModulesView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 913–938

```
915 Объявляет — using namespace TraceServices;
917 Если ((InCurrentTime - LastUpdateTime) < 1.0)
919   Завершает вызов без значения
921 Записывает в LastUpdateTime значение InCurrentTime
923 Объявляет — const TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
924 Если (const IModuleProvider* ModuleProvider = Session->ReadProvider<IModuleProvider>("ModuleProvider"))
926   Объявляет — const int32 ModuleCount = Modules.Num();
927   Вызывает ModuleProvider->EnumerateModules(Modules.Num(), [this](const TraceServices::FModule& InModule) { Modules.Emplace(MakeShared<FModule>(&InModule)); TotalSize += InModule.Size; })
932   Если (Modules.Num() != ModuleCount)
934     Вызывает UpdateSorting()
935     Вызывает ListView->RequestListRefresh()
```

<a id="sym-981648"></a>

## UE::Insights::SModulesView::Tick::__anone77ae0c10102

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 928 · function

```
UE::Insights::SModulesView::Tick::__anone77ae0c10102(const TraceServices::FModule& InModule)
```

Лямбда AST · строки 928–931

```
927 Захват лямбды — [this]
929 Вызывает Modules.Emplace(MakeShared<FModule>(&InModule))
930 Обновляет TotalSize операцией += с InModule.Size
```

<a id="sym-981649"></a>

## UE::Insights::SModulesView::GetSelectedModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 942 · function

```
TSharedPtr<FModule> UE::Insights::SModulesView::GetSelectedModule() const
```

AST · строки 942–946

```
944 Объявляет — TArray<TSharedPtr<FModule>> SelectedItems = ListView->GetSelectedItems();
945 Возвращает (SelectedItems.Num() == 1) ? SelectedItems[0] : nullptr
```

<a id="sym-981650"></a>

## UE::Insights::SModulesView::SelectModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 950 · function

```
void UE::Insights::SModulesView::SelectModule(TSharedPtr<FModule> Module)
```

AST · строки 950–955

```
952 Если (Module.IsValid())
```

<a id="sym-981651"></a>

## UE::Insights::SModulesView::OnMouseButtonClick

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 959 · function

```
void UE::Insights::SModulesView::OnMouseButtonClick(TSharedPtr<FModule> Module)
```

Передаёт управление SelectModule с аргументами Module. Сам вызов записан как отдельная инструкция.

AST · строки 959–962

```
961 Вызывает SelectModule(Module)
```

<a id="sym-981652"></a>

## UE::Insights::SModulesView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 966 · function

```
void UE::Insights::SModulesView::OnSelectionChanged(TSharedPtr<FModule> Module,ESelectInfo::Type SelectInfo)
```

AST · строки 966–973

```
968 Если (SelectInfo != ESelectInfo::Direct && SelectInfo != ESelectInfo::OnMouseClick)
971   Вызывает SelectModule(Module)
```

<a id="sym-981653"></a>

## UE::Insights::SModulesView::GetStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 977 · function

```
FText UE::Insights::SModulesView::GetStatsText() const
```

AST · строки 977–980

```
979 Возвращает FText::Format(LOCTEXT("StatusBarTextFmt", "{0} modules ({1} bytes)"), FText::AsNumber(Modules.Num()), FText::AsNumber(TotalSize))
```

<a id="sym-981654"></a>

## UE::Insights::SModulesView::GetStatsTextColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 984 · function

```
FSlateColor UE::Insights::SModulesView::GetStatsTextColor() const
```

AST · строки 984–987

```
986 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
```

<a id="sym-981655"></a>

## UE::Insights::SModulesView::GetSymbolSearchPaths

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 991 · function

```
FText UE::Insights::SModulesView::GetSymbolSearchPaths() const
```

AST · строки 991–1012

```
993 Объявляет — const TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
994 Если (Session.IsValid())
996   Если (const TraceServices::IModuleProvider* ModuleProvider = Session->ReadProvider<TraceServices::IModuleProvider>("ModuleProvider"))
998     Объявляет — TStringBuilder<2048> PathsListStr;
999     Вызывает ModuleProvider->EnumerateSymbolSearchPaths([&](FStringView Path) { PathsListStr << TEXT("\n \u2022 ") << Path; })
1000     Если (PathsListStr.Len())
1002       Возвращает FText::Format(LOCTEXT("SymbolResolutionPaths", "Symbol search paths (in order of precedence): {0}"), FText::FromStringView(PathsListStr))
1005     Иначе
1007       Возвращает LOCTEXT("SymbolResolutionNoPaths", "No symbol paths has been setup.\nUse configuration file, UE_INSIGHTS_SYMBOL_PATH environment variable or manually select a file or directory from the Modules view.")
1011 Возвращает FText::GetEmpty()
```

<a id="sym-981656"></a>

## UE::Insights::SModulesView::GetSymbolSearchPaths::__anone77ae0c10202

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 999 · function

```
UE::Insights::SModulesView::GetSymbolSearchPaths::__anone77ae0c10202(FStringView Path)
```

Лямбда AST · строки 999–999

```
999 Захват лямбды — [&]
999 Операция — PathsListStr << TEXT("\n \u2022 ") << Path
```

<a id="sym-981657"></a>

## UE::Insights::SModulesView::ListView_GetContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1016 · function

```
TSharedPtr<SWidget> UE::Insights::SModulesView::ListView_GetContextMenu()
```

AST · строки 1016–1051

```
1018 Объявляет — TSharedPtr<FModule> SelectedModule = GetSelectedModule();
1020 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1022 Вызывает MenuBuilder.BeginSection("ModulesViewContextMenu")
1024 Если (SelectedModule.IsValid())
1026   Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>(this, &SModulesView::LoadSymbolsFile_Label), LOCTEXT("LoadSymbolsFile_TooltipReady", "Load symbols for a module by specifying a file.\nIf successful, tries to load other failed modules from the same directory."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SModulesView::LoadSymbols_Execute, SelectedModule, true), FCanExecuteAction::CreateSP(this, &SModulesView::LoadSymbols_CanExecute), EUIActionRepeatMode::RepeatDisabled), NAME_None, EUserInterfaceActionType::Button )
1036   Вызывает MenuBuilder.AddMenuEntry( TAttribute<FText>(this, &SModulesView::LoadSymbolsDirectory_Label), LOCTEXT("LoadSymbolsDirectory_TooltipReady", "Load symbols for a module by specifying a directory.\nIf successful, tries to load other failed modules from the same directory."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SModulesView::LoadSymbols_Execute, SelectedModule, false), FCanExecuteAction::CreateSP(this, &SModulesView::LoadSymbols_CanExecute), EUIActionRepeatMode::RepeatDisabled), NAME_None, EUserInterfaceActionType::Button )
1048 Вызывает MenuBuilder.EndSection()
1050 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981658"></a>

## UE::Insights::SModulesView::LoadSymbolsFile_Label

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1055 · function

```
FText UE::Insights::SModulesView::LoadSymbolsFile_Label() const
```

AST · строки 1055–1062

```
1057 Если (LoadSymbols_CanExecute())
1059   Возвращает LOCTEXT("LoadSymbolsFile_Label", "Load symbols from file...")
1061 Возвращает LOCTEXT("LoadSymbolsFile_LabelBusy", "Load symbols from file... (Operation in progress)")
```

<a id="sym-981659"></a>

## UE::Insights::SModulesView::LoadSymbolsDirectory_Label

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1066 · function

```
FText UE::Insights::SModulesView::LoadSymbolsDirectory_Label() const
```

AST · строки 1066–1073

```
1068 Если (LoadSymbols_CanExecute())
1070   Возвращает LOCTEXT("LoadSymbolsDirectory_Label", "Load symbols from directory...")
1072 Возвращает LOCTEXT("LoadSymbolsDirectory_LabelBusy", "Load symbols from directory... (Operation in progress)")
```

<a id="sym-981660"></a>

## UE::Insights::SModulesView::LoadSymbols_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1077 · function

```
bool UE::Insights::SModulesView::LoadSymbols_CanExecute() const
```

AST · строки 1077–1080

```
1079 Возвращает !LoadSymbolsTask.IsValid() || LoadSymbolsTask->IsComplete()
```

<a id="sym-981661"></a>

## UE::Insights::SModulesView::LoadSymbols_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1084 · function

```
void UE::Insights::SModulesView::LoadSymbols_Execute(TSharedPtr<FModule> Module,bool bOpenFile)
```

AST · строки 1084–1131

```
1086 Объявляет — static FString DefaultPath;
1087 Объявляет — bool bHasSelected = false;
1088 Объявляет — FString SelectedDirectory;
1089 Объявляет — TArray<FString> SelectedFiles;
1090 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
1092   Объявляет — const FString Title = LOCTEXT("LoadSymbolsBrowseFile", "Try loading symbols from...").ToString();
1093   Если (bOpenFile)
1095     Записывает в bHasSelected значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, DefaultPath, Module->GetModuleNameText().ToString(), TEXT(""), 0, SelectedFiles )
1105   Иначе
1107     Записывает в bHasSelected значение DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, DefaultPath, SelectedDirectory )
1116 Если (!bHasSelected)
1118   Завершает вызов без значения
1120 Объявляет — const FString& SelectedFile = bOpenFile ? SelectedFiles.Top() : SelectedDirectory;
1123 Записывает в DefaultPath значение SelectedFile
1125 Объявляет — using namespace TraceServices;
1126 Объявляет — const TSharedPtr<const IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1127 Если (IModuleProvider* ModuleProvider = const_cast<IAnalysisSession*>(Session.Get())->EditProvider<IModuleProvider>("ModuleProvider"))
1129   Записывает в LoadSymbolsTask значение ModuleProvider->LoadSymbolsForModuleUsingPath(Module->GetBaseAddress(), *SelectedFile)
```

<a id="sym-981662"></a>

## UE::Insights::SModulesView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1135 · function

```
EColumnSortMode::Type UE::Insights::SModulesView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 1135–1138

```
1137 Возвращает ColumnId == SortColumn ? SortMode : EColumnSortMode::None
```

<a id="sym-981663"></a>

## UE::Insights::SModulesView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1142 · function

```
void UE::Insights::SModulesView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1142–1152

```
1144 Записывает в SortColumn значение ColumnId
1145 Записывает в SortMode значение InSortMode
1146 Вызывает UpdateSorting()
1148 Если (ListView.IsValid())
1150   Вызывает ListView->RebuildList()
```

<a id="sym-981664"></a>

## UE::Insights::SModulesView::UpdateSorting

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1156 · function

```
void UE::Insights::SModulesView::UpdateSorting()
```

AST · строки 1156–1328

```
1158 Если (SortColumn == ModulesViewColumns::AddressRangeColumnName)
1160   Если (SortMode == EColumnSortMode::Ascending)
1162     Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetBaseAddress() < B->GetBaseAddress(); })
1165   Иначе
1167     Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetBaseAddress() > B->GetBaseAddress(); })
1171 Иначе
1171   Если (SortColumn == ModulesViewColumns::ModuleNameColumnName)
1173     Если (SortMode == EColumnSortMode::Ascending)
1175       Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { if (A->GetModule()->Name == nullptr) { return true; } if (B->GetModule()->Name == nullptr) { return false; } return FCString::Stricmp(A->GetModule()->Name, B->GetModule()->Name) < 0; })
1188     Иначе
1190       Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { if (A->GetModule()->Name == nullptr) { return false; } if (B->GetModule()->Name == nullptr) { return true; } return FCString::Stricmp(A->GetModule()->Name, B->GetModule()->Name) > 0; })
1204   Иначе
1204     Если (SortColumn == ModulesViewColumns::DiscoveredColumnName)
1206       Если (SortMode == EColumnSortMode::Ascending)
1208         Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetDiscoveredSymbolCount() < B->GetDiscoveredSymbolCount(); })
1211       Иначе
1213         Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetDiscoveredSymbolCount() > B->GetDiscoveredSymbolCount(); })
1217     Иначе
1217       Если (SortColumn == ModulesViewColumns::CachedColumnName)
1219         Если (SortMode == EColumnSortMode::Ascending)
1221           Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetCachedSymbolCount() < B->GetCachedSymbolCount(); })
1224         Иначе
1226           Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetCachedSymbolCount() > B->GetCachedSymbolCount(); })
1230       Иначе
1230         Если (SortColumn == ModulesViewColumns::ResolvedColumnName)
1232           Если (SortMode == EColumnSortMode::Ascending)
1234             Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetResolvedSymbolCount() < B->GetResolvedSymbolCount(); })
1237           Иначе
1239             Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetResolvedSymbolCount() > B->GetResolvedSymbolCount(); })
1243         Иначе
1243           Если (SortColumn == ModulesViewColumns::FailedColumnName)
1245             Если (SortMode == EColumnSortMode::Ascending)
1247               Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetFailedSymbolCount() < B->GetFailedSymbolCount(); })
1250             Иначе
1252               Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetFailedSymbolCount() > B->GetFailedSymbolCount(); })
1256           Иначе
1256             Если (SortColumn == ModulesViewColumns::AvailableColumnName)
1258               Если (SortMode == EColumnSortMode::Ascending)
1260                 Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetAvailableSymbolCount() < B->GetAvailableSymbolCount(); })
1263               Иначе
1265                 Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetAvailableSymbolCount() > B->GetAvailableSymbolCount(); })
1269             Иначе
1269               Если (SortColumn == ModulesViewColumns::StatusColumnName)
1271                 Если (SortMode == EColumnSortMode::Ascending)
1273                   Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetModule()->Status < B->GetModule()->Status; })
1276                 Иначе
1278                   Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetModule()->Status > B->GetModule()->Status; })
1282               Иначе
1282                 Если (SortColumn == ModulesViewColumns::SymbolsFileColumnName)
1284                   Если (SortMode == EColumnSortMode::Ascending)
1286                     Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { if (A->GetModule()->StatusMessage == nullptr) { return true; } if (B->GetModule()->StatusMessage == nullptr) { return false; } return FCString::Stricmp(A->GetModule()->StatusMessage, B->GetModule()->StatusMessage) < 0; })
1299                   Иначе
1301                     Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { if (A->GetModule()->StatusMessage == nullptr) { return false; } if (B->GetModule()->StatusMessage == nullptr) { return true; } return FCString::Stricmp(A->GetModule()->StatusMessage, B->GetModule()->StatusMessage) > 0; })
1315                 Иначе
1315                   Если (SortColumn == ModulesViewColumns::SizeColumnName)
1317                     Если (SortMode == EColumnSortMode::Ascending)
1319                       Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetSize() < B->GetSize(); })
1322                     Иначе
1324                       Вызывает Modules.Sort([](const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B) { return A->GetSize() > B->GetSize(); })
```

<a id="sym-981665"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10302

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1163 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10302(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1163–1163

```
1162 Захват лямбды — []
1163 Возвращает A->GetBaseAddress() < B->GetBaseAddress()
```

<a id="sym-981666"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10402

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1168 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10402(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1168–1168

```
1167 Захват лямбды — []
1168 Возвращает A->GetBaseAddress() > B->GetBaseAddress()
```

<a id="sym-981667"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10502

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1176 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10502(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1176–1186

```
1175 Захват лямбды — []
1177 Если (A->GetModule()->Name == nullptr)
1179   Возвращает true
1181 Если (B->GetModule()->Name == nullptr)
1183   Возвращает false
1185 Возвращает FCString::Stricmp(A->GetModule()->Name, B->GetModule()->Name) < 0
```

<a id="sym-981668"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10602

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1191 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10602(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1191–1201

```
1190 Захват лямбды — []
1192 Если (A->GetModule()->Name == nullptr)
1194   Возвращает false
1196 Если (B->GetModule()->Name == nullptr)
1198   Возвращает true
1200 Возвращает FCString::Stricmp(A->GetModule()->Name, B->GetModule()->Name) > 0
```

<a id="sym-981669"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10702

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1209 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10702(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1209–1209

```
1208 Захват лямбды — []
1209 Возвращает A->GetDiscoveredSymbolCount() < B->GetDiscoveredSymbolCount()
```

<a id="sym-981670"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10802

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1214 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10802(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1214–1214

```
1213 Захват лямбды — []
1214 Возвращает A->GetDiscoveredSymbolCount() > B->GetDiscoveredSymbolCount()
```

<a id="sym-981671"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10902

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1222 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10902(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1222–1222

```
1221 Захват лямбды — []
1222 Возвращает A->GetCachedSymbolCount() < B->GetCachedSymbolCount()
```

<a id="sym-981672"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10a02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1227 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10a02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1227–1227

```
1226 Захват лямбды — []
1227 Возвращает A->GetCachedSymbolCount() > B->GetCachedSymbolCount()
```

<a id="sym-981673"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10b02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1235 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10b02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1235–1235

```
1234 Захват лямбды — []
1235 Возвращает A->GetResolvedSymbolCount() < B->GetResolvedSymbolCount()
```

<a id="sym-981674"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10c02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1240 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10c02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1240–1240

```
1239 Захват лямбды — []
1240 Возвращает A->GetResolvedSymbolCount() > B->GetResolvedSymbolCount()
```

<a id="sym-981675"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10d02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1248 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10d02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1248–1248

```
1247 Захват лямбды — []
1248 Возвращает A->GetFailedSymbolCount() < B->GetFailedSymbolCount()
```

<a id="sym-981676"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10e02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1253 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10e02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1253–1253

```
1252 Захват лямбды — []
1253 Возвращает A->GetFailedSymbolCount() > B->GetFailedSymbolCount()
```

<a id="sym-981677"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10f02

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1261 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c10f02(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1261–1261

```
1260 Захват лямбды — []
1261 Возвращает A->GetAvailableSymbolCount() < B->GetAvailableSymbolCount()
```

<a id="sym-981678"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11002

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1266 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11002(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1266–1266

```
1265 Захват лямбды — []
1266 Возвращает A->GetAvailableSymbolCount() > B->GetAvailableSymbolCount()
```

<a id="sym-981679"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11102

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1274 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11102(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1274–1274

```
1273 Захват лямбды — []
1274 Возвращает A->GetModule()->Status < B->GetModule()->Status
```

<a id="sym-981680"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11202

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1279 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11202(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1279–1279

```
1278 Захват лямбды — []
1279 Возвращает A->GetModule()->Status > B->GetModule()->Status
```

<a id="sym-981681"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11302

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1287 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11302(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1287–1297

```
1286 Захват лямбды — []
1288 Если (A->GetModule()->StatusMessage == nullptr)
1290   Возвращает true
1292 Если (B->GetModule()->StatusMessage == nullptr)
1294   Возвращает false
1296 Возвращает FCString::Stricmp(A->GetModule()->StatusMessage, B->GetModule()->StatusMessage) < 0
```

<a id="sym-981682"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11402

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1302 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11402(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1302–1312

```
1301 Захват лямбды — []
1303 Если (A->GetModule()->StatusMessage == nullptr)
1305   Возвращает false
1307 Если (B->GetModule()->StatusMessage == nullptr)
1309   Возвращает true
1311 Возвращает FCString::Stricmp(A->GetModule()->StatusMessage, B->GetModule()->StatusMessage) > 0
```

<a id="sym-981683"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11502

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1320 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11502(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1320–1320

```
1319 Захват лямбды — []
1320 Возвращает A->GetSize() < B->GetSize()
```

<a id="sym-981684"></a>

## UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11602

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.cpp, строка 1325 · function

```
UE::Insights::SModulesView::UpdateSorting::__anone77ae0c11602(const TSharedPtr<FModule>& A, const TSharedPtr<FModule>& B)
```

Лямбда AST · строки 1325–1325

```
1324 Захват лямбды — []
1325 Возвращает A->GetSize() > B->GetSize()
```

<a id="sym-981685"></a>

## UE::Insights::SModulesView::SModulesView

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 47 · prototype

```
UE::Insights::SModulesView::SModulesView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981642)

Комментарий исходника

```
Default constructor.
```

<a id="sym-981686"></a>

## UE::Insights::SModulesView::~SModulesView

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 50 · prototype

```
UE::Insights::SModulesView::~SModulesView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981643)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-981687"></a>

## UE::Insights::SModulesView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 52 · prototype

```
void UE::Insights::SModulesView::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981644)

<a id="sym-981688"></a>

## UE::Insights::SModulesView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 54 · function

```
UE::Insights::SModulesView::SLATE_BEGIN_ARGS(SModulesView)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-981689"></a>

## UE::Insights::SModulesView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 55 · prototype

```
UE::Insights::SModulesView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-981690"></a>

## UE::Insights::SModulesView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 70 · prototype

```
void UE::Insights::SModulesView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981647)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.

@param AllottedGeometry - The space allotted for this widget
@param InCurrentTime - Current absolute real time
@param InDeltaTime - Real time passed since last tick
```

<a id="sym-981691"></a>

## UE::Insights::SModulesView::GetSelectedModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 72 · prototype

```
TSharedPtr<FModule> UE::Insights::SModulesView::GetSelectedModule() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981649)

<a id="sym-981692"></a>

## UE::Insights::SModulesView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 76 · prototype

```
TSharedRef<ITableRow> UE::Insights::SModulesView::OnGenerateRow(TSharedPtr<FModule> InModule,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Generate a new list view row.
```

<a id="sym-981693"></a>

## UE::Insights::SModulesView::SelectModule

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 78 · prototype

```
void UE::Insights::SModulesView::SelectModule(TSharedPtr<FModule> Module)
```

[Разбор связанной реализации](symbols-0982.md#sym-981650)

<a id="sym-981694"></a>

## UE::Insights::SModulesView::OnMouseButtonClick

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 79 · prototype

```
void UE::Insights::SModulesView::OnMouseButtonClick(TSharedPtr<FModule> Module)
```

[Разбор связанной реализации](symbols-0982.md#sym-981651)

<a id="sym-981695"></a>

## UE::Insights::SModulesView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 80 · prototype

```
void UE::Insights::SModulesView::OnSelectionChanged(TSharedPtr<FModule> Module,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0982.md#sym-981652)

<a id="sym-981696"></a>

## UE::Insights::SModulesView::GetStatsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 82 · prototype

```
FText UE::Insights::SModulesView::GetStatsText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981653)

<a id="sym-981697"></a>

## UE::Insights::SModulesView::GetStatsTextColor

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 83 · prototype

```
FSlateColor UE::Insights::SModulesView::GetStatsTextColor() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981654)

<a id="sym-981698"></a>

## UE::Insights::SModulesView::GetSymbolSearchPaths

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 85 · prototype

```
FText UE::Insights::SModulesView::GetSymbolSearchPaths() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981655)

<a id="sym-981699"></a>

## UE::Insights::SModulesView::ListView_GetContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 87 · prototype

```
TSharedPtr<SWidget> UE::Insights::SModulesView::ListView_GetContextMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981657)

<a id="sym-981700"></a>

## UE::Insights::SModulesView::LoadSymbolsFile_Label

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 88 · prototype

```
FText UE::Insights::SModulesView::LoadSymbolsFile_Label() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981658)

<a id="sym-981701"></a>

## UE::Insights::SModulesView::LoadSymbolsDirectory_Label

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 89 · prototype

```
FText UE::Insights::SModulesView::LoadSymbolsDirectory_Label() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981659)

<a id="sym-981702"></a>

## UE::Insights::SModulesView::LoadSymbols_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 90 · prototype

```
bool UE::Insights::SModulesView::LoadSymbols_CanExecute() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981660)

<a id="sym-981703"></a>

## UE::Insights::SModulesView::LoadSymbols_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 92 · prototype

```
void UE::Insights::SModulesView::LoadSymbols_Execute(TSharedPtr<FModule> Module,bool bOpenFile)
```

[Разбор связанной реализации](symbols-0982.md#sym-981661)

<a id="sym-981704"></a>

## UE::Insights::SModulesView::UpdateSorting

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 94 · prototype

```
void UE::Insights::SModulesView::UpdateSorting()
```

[Разбор связанной реализации](symbols-0982.md#sym-981664)

<a id="sym-981705"></a>

## UE::Insights::SModulesView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 97 · prototype

```
EColumnSortMode::Type UE::Insights::SModulesView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981662)

<a id="sym-981706"></a>

## UE::Insights::SModulesView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/SModulesView.h, строка 98 · prototype

```
void UE::Insights::SModulesView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0982.md#sym-981663)

<a id="sym-981707"></a>

## Insights::SQuickFind::SQuickFind

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 33 · function

```
Insights::SQuickFind::SQuickFind()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-981708"></a>

## Insights::SQuickFind::~SQuickFind

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 39 · function

```
Insights::SQuickFind::~SQuickFind()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-981709"></a>

## Insights::SQuickFind::InitCommandList

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 45 · function

```
void Insights::SQuickFind::InitCommandList()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-981710"></a>

## Insights::SQuickFind::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 53 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void Insights::SQuickFind::Construct(const FArguments & InArgs,TSharedPtr<FQuickFind> InQuickFindViewModel)
```

AST · строки 53–234

```
55 Операция — ChildSlot [ SNew(SVerticalBox) // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(FilterConfigurator, UE::Insights::SFilterConfigurator, InQuickFindViewModel->GetFilterConfigurator()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f, 4.0f, 4.0f) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindFirst", "Find First")) .ToolTipText(LOCTEXT("FindFirstDesc", "Find First\nSelects the first timing event that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindFirst_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindFirst.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindPrev", "Find Previous")) .ToolTipText(LOCTEXT("FindPrevDesc", "Find Previous\nSelects the previous timing event that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindPrevious_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindPrevious.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindNext", "Find Next")) .ToolTipText(LOCTEXT("FindNextDesc", "Find Next\nSelects the next timing event that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindNext_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindNext.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindLast", "Find Last")) .ToolTipText(LOCTEXT("FindLastDesc", "Find Last\nSelects the last timing event that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindLast_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindLast.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindMax", "FindMax")) .ToolTipText(LOCTEXT("FindMaxDesc", "Find Max\nSelects the timing event with the largest duration that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindMax_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindMaxInstance.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FindMin", "Find Min")) .ToolTipText(LOCTEXT("FindMinDesc", "Find Min\nSelects the timing event with the shortest duration that matches the search criteria.")) .OnClicked(this, &SQuickFind::FindMin_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.FindMinInstance.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("FilterAll", "Apply Filter")) .ToolTipText(LOCTEXT("FilterAllDesc", "Apply Filter\nApplies the current filter to all tracks.\nIt highlights timing events that matches the filter.")) .OnClicked(this, &SQuickFind::FilterAll_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.HighlightEvents.ToolBar")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f) [ SNew(SButton) .Text(LOCTEXT("ClearFilters", "Clear Filters")) .ToolTipText(LOCTEXT("ClearFiltersDesc", "Clear Filters\nClears all filters (used to highlight timing events) applied to the tracks.")) .OnClicked(this, &SQuickFind::ClearFilters_OnClicked) .Content() [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.ResetHighlight.ToolBar")) ] ] ] ]
213 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
214 Операция — ColumnArgs .ColumnId(TEXT("Filter")) .DefaultLabel(LOCTEXT("FilterColumnHeader", "Filter")) .HAlignHeader(HAlign_Fill) .VAlignHeader(VAlign_Fill) .HeaderContentPadding(FMargin(2.0f)) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilterColumnHeader", "Filter")) ] ]
233 Записывает в QuickFindViewModel значение InQuickFindViewModel
```

<a id="sym-981711"></a>

## Insights::SQuickFind::FindFirst_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 240 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply Insights::SQuickFind::FindFirst_OnClicked()
```

AST · строки 240–246

```
242 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
243 Вызывает QuickFindViewModel->GetOnFindFirstEvent().Broadcast()
245 Возвращает FReply::Handled()
```

<a id="sym-981712"></a>

## Insights::SQuickFind::FindPrevious_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 250 · function

```
FReply Insights::SQuickFind::FindPrevious_OnClicked()
```

AST · строки 250–256

```
252 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
253 Вызывает QuickFindViewModel->GetOnFindPreviousEvent().Broadcast()
255 Возвращает FReply::Handled()
```

<a id="sym-981713"></a>

## Insights::SQuickFind::FindNext_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 260 · function

```
FReply Insights::SQuickFind::FindNext_OnClicked()
```

AST · строки 260–266

```
262 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
263 Вызывает QuickFindViewModel->GetOnFindNextEvent().Broadcast()
265 Возвращает FReply::Handled()
```

<a id="sym-981714"></a>

## Insights::SQuickFind::FindLast_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 270 · function

```
FReply Insights::SQuickFind::FindLast_OnClicked()
```

AST · строки 270–276

```
272 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
273 Вызывает QuickFindViewModel->GetOnFindLastEvent().Broadcast()
275 Возвращает FReply::Handled()
```

<a id="sym-981715"></a>

## Insights::SQuickFind::FindMax_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 280 · function

```
FReply Insights::SQuickFind::FindMax_OnClicked()
```

AST · строки 280–286

```
282 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
283 Вызывает QuickFindViewModel->GetOnFindMaxEvent().Broadcast()
285 Возвращает FReply::Handled()
```

<a id="sym-981716"></a>

## Insights::SQuickFind::FindMin_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 290 · function

```
FReply Insights::SQuickFind::FindMin_OnClicked()
```

AST · строки 290–296

```
292 Вызывает QuickFindViewModel->GetFilterConfigurator()->GetRootNode()->ProcessFilter()
293 Вызывает QuickFindViewModel->GetOnFindMinEvent().Broadcast()
295 Возвращает FReply::Handled()
```

<a id="sym-981717"></a>

## Insights::SQuickFind::FilterAll_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 300 · function

```
FReply Insights::SQuickFind::FilterAll_OnClicked()
```

AST · строки 300–305

```
302 Вызывает QuickFindViewModel->GetOnFilterAllEvent().Broadcast()
304 Возвращает FReply::Handled()
```

<a id="sym-981718"></a>

## Insights::SQuickFind::ClearFilters_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.cpp, строка 309 · function

```
FReply Insights::SQuickFind::ClearFilters_OnClicked()
```

AST · строки 309–314

```
311 Вызывает QuickFindViewModel->GetOnClearFiltersEvent().Broadcast()
313 Возвращает FReply::Handled()
```

<a id="sym-981719"></a>

## Insights::SQuickFind::SQuickFind

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 32 · prototype

```
Insights::SQuickFind::SQuickFind()
```

[Разбор связанной реализации](symbols-0982.md#sym-981707)

<a id="sym-981720"></a>

## Insights::SQuickFind::~SQuickFind

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 34 · prototype

```
Insights::SQuickFind::~SQuickFind()
```

[Разбор связанной реализации](symbols-0982.md#sym-981708)

<a id="sym-981721"></a>

## Insights::SQuickFind::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 36 · function

```
Insights::SQuickFind::SLATE_BEGIN_ARGS(SQuickFind)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-981722"></a>

## Insights::SQuickFind::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 37 · prototype

```
Insights::SQuickFind::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-981723"></a>

## Insights::SQuickFind::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 45 · prototype

```
void Insights::SQuickFind::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-981724"></a>

## Insights::SQuickFind::SetParentTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 47 · function

```
void Insights::SQuickFind::SetParentTab(const TSharedPtr<SDockTab> InTab)
```

Выполняет присваивание ParentTab из InTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в ParentTab значение InTab
```

<a id="sym-981725"></a>

## Insights::SQuickFind::GetParentTab

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 48 · function

```
const TWeakPtr<SDockTab> Insights::SQuickFind::GetParentTab()
```

AST · строки 48–48

```
48 Возвращает ParentTab
```

<a id="sym-981726"></a>

## Insights::SQuickFind::InitCommandList

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 51 · prototype

```
void Insights::SQuickFind::InitCommandList()
```

[Разбор связанной реализации](symbols-0982.md#sym-981709)

<a id="sym-981727"></a>

## Insights::SQuickFind::FindFirst_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 53 · prototype

```
FReply Insights::SQuickFind::FindFirst_OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-981728"></a>

## Insights::SQuickFind::FindPrevious_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 54 · prototype

```
FReply Insights::SQuickFind::FindPrevious_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981712)

<a id="sym-981729"></a>

## Insights::SQuickFind::FindNext_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 55 · prototype

```
FReply Insights::SQuickFind::FindNext_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981713)

<a id="sym-981730"></a>

## Insights::SQuickFind::FindLast_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 56 · prototype

```
FReply Insights::SQuickFind::FindLast_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981714)

<a id="sym-981731"></a>

## Insights::SQuickFind::FindMax_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 57 · prototype

```
FReply Insights::SQuickFind::FindMax_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981715)

<a id="sym-981732"></a>

## Insights::SQuickFind::FindMin_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 58 · prototype

```
FReply Insights::SQuickFind::FindMin_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981716)

<a id="sym-981733"></a>

## Insights::SQuickFind::FilterAll_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 61 · prototype

```
FReply Insights::SQuickFind::FilterAll_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981717)

<a id="sym-981734"></a>

## Insights::SQuickFind::ClearFilters_OnClicked

Source/Developer/TraceInsights/Private/Insights/Widgets/SQuickFind.h, строка 63 · prototype

```
FReply Insights::SQuickFind::ClearFilters_OnClicked()
```

[Разбор связанной реализации](symbols-0982.md#sym-981718)

<a id="sym-981735"></a>

## UE::Insights::SSessionInfoWindow::SSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 46 · function

```
UE::Insights::SSessionInfoWindow::SSessionInfoWindow()
```

AST · строки 46–51

```
47 Инициализирует — : DurationActive(0.0f) , AnalysisSession(nullptr) , bIsSessionInfoSet(false)
50 Пустое тело функции.
```

<a id="sym-981736"></a>

## UE::Insights::SSessionInfoWindow::~SSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 55 · function

```
UE::Insights::SSessionInfoWindow::~SSessionInfoWindow()
```

AST · строки 55–63

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (DurationActive > 0.0f && FEngineAnalytics::IsAvailable())
60     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Insights.Usage.SessionInfo"), FAnalyticsEventAttribute(TEXT("Duration"), DurationActive))
```

<a id="sym-981737"></a>

## UE::Insights::SSessionInfoWindow::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 69 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SSessionInfoWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST с фрагментами · строки 69–135

```
72 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
74 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("SessionMenuGroupName", "Session Info"));
76 Вызывает TabManager->RegisterTabSpawner(FSessionInfoTabs::SessionInfoID, FOnSpawnTab::CreateRaw(this, &SSessionInfoWindow::SpawnTab_SessionInfo)) .SetDisplayName(LOCTEXT("SessionInfo", "Session Info")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SessionInfo")) .SetGroup(AppMenuGroup)
81 Объявляет — TSharedRef<FTabManager::FLayout> Layout = []() -> TSharedRef<FTabManager::FLayout> { // Create tab layout. return FTabManager::NewLayout("SessionInfoLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FSessionInfoTabs::SessionInfoID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ); }();
99 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
100 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("MenuLabel", "Menu"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SSessionInfoWindow::FillMenu, TabManager), FName(TEXT("Menu")) )
107 Ветка препроцессора — #if !WITH_EDITOR
108   Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
109   Вызывает MenuWidget->SetClipping(EWidgetClipping::ClipToBoundsWithoutIntersecting)
112 Операция — ChildSlot [ SNew(SOverlay) #if !WITH_EDITOR // Menu + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(34.0f, -60.0f, 0.0f, 0.0f) [ MenuWidget ] #endif // Overlay slot for the main window area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ] ]
```

<a id="sym-981738"></a>

## UE::Insights::SSessionInfoWindow::Construct::__anon9fc56cb50102

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 82 · function

```
TSharedRef<FTabManager::FLayout> UE::Insights::SSessionInfoWindow::Construct::__anon9fc56cb50102()
```

Лямбда AST · строки 82–96

```
81 Захват лямбды — []
84 Возвращает FTabManager::NewLayout("SessionInfoLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FSessionInfoTabs::SessionInfoID, ETabState::OpenedTab) ->SetHideTabWell(true) ) )
```

<a id="sym-981739"></a>

## UE::Insights::SSessionInfoWindow::BeginSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 139 · function

```
void UE::Insights::SSessionInfoWindow::BeginSection(TSharedPtr<SVerticalBox> InVerticalBox,const FText & InSectionName) const
```

AST · строки 139–159

```
141 Операция — InVerticalBox->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.03f, 0.03f, 0.03f, 1.0f)) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .Padding(FMargin(0.0f, 4.0f, 0.0f, 4.0f)) [ SNew(SBox) .Padding(FMargin(16.0f, 0.0f, 16.0f, 0.0f)) [ SNew(STextBlock) .Text(InSectionName) .ColorAndOpacity(FLinearColor(0.7f, 0.7f, 0.7f, 1.0f)) ] ] ]
```

<a id="sym-981740"></a>

## UE::Insights::SSessionInfoWindow::EndSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 163 · function

```
void UE::Insights::SSessionInfoWindow::EndSection(TSharedPtr<SVerticalBox> InVerticalBox) const
```

AST · строки 163–173

```
165 Операция — InVerticalBox->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .Padding(FMargin(0.0f)) .HeightOverride(4.0f) ]
```

<a id="sym-981741"></a>

## UE::Insights::SSessionInfoWindow::CreateTextBox

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 177 · function

```
TSharedRef<SWidget> UE::Insights::SSessionInfoWindow::CreateTextBox(const TAttribute<FText> & InText,bool bMultiLine) const
```

AST · строки 177–196

```
179 Объявляет — TSharedPtr<SWidget> TextBox;
180 Если (bMultiLine)
182   Записывает в TextBox значение SNew(SMultiLineEditableTextBox) .Text(InText) .AutoWrapText(true) .BackgroundColor(FLinearColor(0.1f, 0.1f, 0.1f, 1.0f)) .IsReadOnly(true)
188 Иначе
190   Записывает в TextBox значение SNew(SEditableTextBox) .Text(InText) .BackgroundColor(FLinearColor(0.1f, 0.1f, 0.1f, 1.0f)) .IsReadOnly(true)
195 Возвращает TextBox.ToSharedRef()
```

<a id="sym-981742"></a>

## UE::Insights::SSessionInfoWindow::AddInfoLine

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 200 · function

```
void UE::Insights::SSessionInfoWindow::AddInfoLine(TSharedPtr<SVerticalBox> InVerticalBox,const FText & InHeader,FText (SSessionInfoWindow::* InGetTextMethodPtr)()const,EVisibility (SSessionInfoWindow::* InVisibilityMethodPtr)()const,bool bMultiLine) const
```

AST · строки 200–238

```
206 Операция — InVerticalBox->AddSlot() .AutoHeight() .Padding(16.0f, 4.0f, 16.0f, 4.0f) [ SNew(SHorizontalBox) .Visibility(this, InVisibilityMethodPtr) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() .Padding(0.0f) [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f, 16.0f, 0.0f)) .HAlign(HAlign_Right) .MinDesiredWidth(160.0f) [ SNew(STextBlock) .Text(InHeader) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .FillWidth(1.0f) .Padding(0.0f) [ CreateTextBox(TAttribute<FText>(this, InGetTextMethodPtr), bMultiLine) ] ]
```

<a id="sym-981743"></a>

## UE::Insights::SSessionInfoWindow::AddSimpleInfoLine

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 242 · function

```
void UE::Insights::SSessionInfoWindow::AddSimpleInfoLine(TSharedPtr<SVerticalBox> InVerticalBox,const TAttribute<FText> & InValue,bool bMultiLine) const
```

AST · строки 242–250

```
244 Операция — InVerticalBox->AddSlot() .AutoHeight() .Padding(16.0f, 4.0f, 16.0f, 4.0f) [ CreateTextBox(InValue, bMultiLine) ]
```

<a id="sym-981744"></a>

## UE::Insights::SSessionInfoWindow::SpawnTab_SessionInfo

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 254 · function

```
TSharedRef<SDockTab> UE::Insights::SSessionInfoWindow::SpawnTab_SessionInfo(const FSpawnTabArgs & Args)
```

AST · строки 254–326

```
256 Объявляет — TSharedPtr<SScrollBar> VScrollbar;
257 Вызывает SAssignNew(VScrollbar, SScrollBar) .Orientation(Orient_Vertical)
260 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
262 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SOverlay) // Overlay slot for the ScrollBox containing the data + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ExternalScrollbar(VScrollbar) + SScrollBox::Slot() [ SAssignNew(VerticalBox, SVerticalBox) ] ] // Overlay slot for the vertical scrollbar + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ VScrollbar.ToSharedRef() ] ] ];
295 Вызывает BeginSection(VerticalBox, LOCTEXT("SessionInfo_SectionText", "Session Info"))
297 Вызывает AddInfoLine(VerticalBox, LOCTEXT("SessionName_HeaderText", "Session Name"), &SSessionInfoWindow::GetSessionNameText, &SSessionInfoWindow::IsAlwaysVisible)
298 Вызывает AddInfoLine(VerticalBox, LOCTEXT("Uri_HeaderText", "URI"), &SSessionInfoWindow::GetUriText, &SSessionInfoWindow::IsVisibleUriText)
299 Вызывает AddInfoLine(VerticalBox, LOCTEXT("Platform_HeaderText", "Platform"), &SSessionInfoWindow::GetPlatformText, &SSessionInfoWindow::IsVisiblePlatformText)
300 Вызывает AddInfoLine(VerticalBox, LOCTEXT("AppName_HeaderText", "Application Name"), &SSessionInfoWindow::GetAppNameText, &SSessionInfoWindow::IsVisibleAppNameText)
301 Вызывает AddInfoLine(VerticalBox, LOCTEXT("ProjectName_HeaderText", "Project Name"), &SSessionInfoWindow::GetProjectNameText, &SSessionInfoWindow::IsVisibleProjectNameText)
302 Вызывает AddInfoLine(VerticalBox, LOCTEXT("BuildConfig_HeaderText", "Build Config"), &SSessionInfoWindow::GetBuildConfigText, &SSessionInfoWindow::IsVisibleBuildConfigText)
303 Вызывает AddInfoLine(VerticalBox, LOCTEXT("BuildTarget_HeaderText", "Build Target"), &SSessionInfoWindow::GetBuildTargetText, &SSessionInfoWindow::IsVisibleBuildTargetText)
304 Вызывает AddInfoLine(VerticalBox, LOCTEXT("BuildVersion_HeaderText", "Build Version"), &SSessionInfoWindow::GetBuildVersionText, &SSessionInfoWindow::IsVisibleBuildVersionText)
305 Вызывает AddInfoLine(VerticalBox, LOCTEXT("Branch_HeaderText", "Branch"), &SSessionInfoWindow::GetBranchText, &SSessionInfoWindow::IsVisibleBranchText)
306 Вызывает AddInfoLine(VerticalBox, LOCTEXT("Changelist_HeaderText", "Changelist"), &SSessionInfoWindow::GetChangelistText, &SSessionInfoWindow::IsVisibleChangelistText)
307 Вызывает AddInfoLine(VerticalBox, LOCTEXT("EngineVersion_HeaderText", "Engine Version"), &SSessionInfoWindow::GetEngineVersionText, &SSessionInfoWindow::IsVisibleEngineVersionText)
308 Вызывает AddInfoLine(VerticalBox, LOCTEXT("CommandLine_HeaderText", "Command Line"), &SSessionInfoWindow::GetCommandLineText, &SSessionInfoWindow::IsVisibleCommandLineText, true)
309 Вызывает AddInfoLine(VerticalBox, LOCTEXT("VFSPaths_HeaderText", "VFS Paths"), &SSessionInfoWindow::GetVFSPathsText, &SSessionInfoWindow::IsVisibleVFSPathsText, true)
310 Вызывает AddInfoLine(VerticalBox, LOCTEXT("OtherMetadata_HeaderText", "Other Metadata"), &SSessionInfoWindow::GetOtherMetadataText, &SSessionInfoWindow::IsVisibleOtherMetadataText, true)
311 Вызывает AddInfoLine(VerticalBox, LOCTEXT("StreamType_HeaderText", "Stream Type"), &SSessionInfoWindow::GetStreamTypeText, &SSessionInfoWindow::IsAlwaysVisible)
313 Вызывает EndSection(VerticalBox)
315 Вызывает BeginSection(VerticalBox, LOCTEXT("AnalysisStatus_SectionText", "Analysis Status"))
316 Вызывает AddSimpleInfoLine(VerticalBox, TAttribute<FText>(this, &SSessionInfoWindow::GetStatusText), true)
317 Вызывает EndSection(VerticalBox)
319 Вызывает BeginSection(VerticalBox, LOCTEXT("AnalysisModules_SectionText", "Analysis Modules"))
320 Вызывает AddSimpleInfoLine(VerticalBox, TAttribute<FText>(this, &SSessionInfoWindow::GetModulesText), true)
321 Вызывает EndSection(VerticalBox)
323 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SSessionInfoWindow::OnSessionInfoTabClosed))
325 Возвращает DockTab
```

<a id="sym-981745"></a>

## UE::Insights::SSessionInfoWindow::OnSessionInfoTabClosed

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 332 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SSessionInfoWindow::OnSessionInfoTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-981746"></a>

## UE::Insights::SSessionInfoWindow::FillMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 338 · function

```
void UE::Insights::SSessionInfoWindow::FillMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 338–348

```
340 Если (!TabManager.IsValid())
342   Завершает вызов без значения
345 Вызывает FInsightsManager::Get()->GetInsightsMenuBuilder()->PopulateMenu(MenuBuilder)
347 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-981747"></a>

## UE::Insights::SSessionInfoWindow::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 352 · function

```
void UE::Insights::SSessionInfoWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 352–390

```
354 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
356 Если (Session != AnalysisSession)
359   Записывает в AnalysisSession значение Session
360   Записывает в bIsSessionInfoSet значение false
362   Записывает в StreamTypeText значение FText::GetEmpty()
363   Записывает в SessionNameText значение FText::GetEmpty()
364   Записывает в UriText значение FText::GetEmpty()
366   Записывает в PlatformText значение FText::GetEmpty()
367   Записывает в AppNameText значение FText::GetEmpty()
368   Записывает в ProjectNameText значение FText::GetEmpty()
369   Записывает в BuildConfigurationTypeText значение FText::GetEmpty()
370   Записывает в BuildTargetTypeText значение FText::GetEmpty()
371   Записывает в BuildVersionText значение FText::GetEmpty()
372   Записывает в BranchText значение FText::GetEmpty()
373   Записывает в ChangelistText значение FText::GetEmpty()
374   Записывает в EngineVersionText значение FText::GetEmpty()
375   Записывает в CommandLineText значение FText::GetEmpty()
376   Записывает в VFSPathsText значение FText::GetEmpty()
377   Записывает в OtherMetadataText значение FText::GetEmpty()
381 Если (!bIsSessionInfoSet && Session.IsValid())
383   Если (StreamTypeText.IsEmpty())
385     Вызывает UpdateStreamTypeAndSessionName(*Session.Get())
388   Записывает в bIsSessionInfoSet значение TryUpdateDiagnosticsInfo(*Session.Get())
```

<a id="sym-981748"></a>

## UE::Insights::SSessionInfoWindow::UpdateStreamTypeAndSessionName

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 394 · function

```
void UE::Insights::SSessionInfoWindow::UpdateStreamTypeAndSessionName(const TraceServices::IAnalysisSession & Session)
```

AST · строки 394–440

```
396 Объявляет — ETraceStreamType TraceStreamType = FInsightsManager::Get()->GetTraceStreamType();
398 Выбор ветви — switch (TraceStreamType)
400   Ветка ETraceStreamType::TraceFile
401     Записывает в StreamTypeText значение LOCTEXT("TraceStreamType_TraceFile", "Trace File")
402     Выходит из ближайшего цикла или switch — break;
404   Ветка ETraceStreamType::TraceStore
405     Записывает в StreamTypeText значение FText::Format(LOCTEXT("TraceStreamType_TraceStore_Fmt", "Trace Store {0} -- TraceId={1}"), FText::FromString(FString::Printf(TEXT("%s:%u"), *FInsightsManager::Get()->GetLastStoreHost(), FInsightsManager::Get()->GetLastStorePort())), FText::FromString(FString::Printf(TEXT("0x%X"), Session.GetTraceId())))
408     Выходит из ближайшего цикла или switch — break;
410   Ветка ETraceStreamType::DirectTrace
411   Ветка ETraceStreamType::DirectTraceSecure
412     Записывает в StreamTypeText значение FText::Format(LOCTEXT("TraceStreamType_DirectTrace_Fmt", "Direct Trace -- Port={0}"), FText::AsNumber(uint32(FInsightsManager::Get()->GetDirectTracePort()), &FNumberFormattingOptions::DefaultNoGrouping()))
414     Выходит из ближайшего цикла или switch — break;
416   Ветка ETraceStreamType::Custom
417     Записывает в StreamTypeText значение LOCTEXT("TraceStreamType_Custom", "Custom Stream")
418     Выходит из ближайшего цикла или switch — break;
420   Ветка default
421     Записывает в StreamTypeText значение LOCTEXT("TraceStreamType_Unknown", "Unknown")
422     Выходит из ближайшего цикла или switch — break;
426 Если (TraceStreamType == ETraceStreamType::TraceFile || TraceStreamType == ETraceStreamType::TraceStore)
429   Записывает в SessionNameText значение FText::FromString(FPaths::GetBaseFilename(Session.GetName()))
431   Объявляет — FString Uri(Session.GetName());
432   Вызывает FPaths::NormalizeFilename(Uri)
433   Записывает в UriText значение FText::FromString(Uri)
435 Иначе
437   Записывает в SessionNameText значение FText::FromString(Session.GetName())
438   Записывает в UriText значение FText::GetEmpty()
```

<a id="sym-981749"></a>

## UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 444 · function

```
bool UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo(const TraceServices::IAnalysisSession & Session)
```

AST · строки 444–573

```
446 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
448 Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(Session);
449 Если (!DiagnosticsProvider || !DiagnosticsProvider->IsSessionInfoAvailable())
451   Возвращает false
454 Объявляет — TraceServices::FSessionInfo SessionInfo = DiagnosticsProvider->GetSessionInfo();
456 Записывает в PlatformText значение FText::FromString(SessionInfo.Platform)
457 Записывает в AppNameText значение FText::FromString(SessionInfo.AppName)
458 Записывает в ProjectNameText значение FText::FromString(SessionInfo.ProjectName)
460 Записывает в BuildConfigurationTypeText значение FText::FromString(LexToString(SessionInfo.ConfigurationType))
461 Записывает в BuildTargetTypeText значение FText::FromString(LexToString(SessionInfo.TargetType))
462 Записывает в BuildVersionText значение FText::FromString(SessionInfo.BuildVersion)
463 Записывает в BranchText значение FText::FromString(SessionInfo.Branch)
464 Записывает в ChangelistText значение FText::AsNumber(SessionInfo.Changelist, &FNumberFormattingOptions::DefaultNoGrouping())
466 Записывает в EngineVersionText значение FText::FromString(SessionInfo.EngineVersion)
467 Если (!SessionInfo.EngineVersion.IsEmpty() && !SessionInfo.BuildVersion.IsEmpty())
471   Объявляет — int32 Index = SessionInfo.EngineVersion.Find(SessionInfo.BuildVersion, ESearchCase::CaseSensitive);
472   Если (Index > 0 && SessionInfo.EngineVersion[Index - 1] == TEXT('-'))
474     Записывает в EngineVersionText значение FText::FromString(SessionInfo.EngineVersion.Left(Index - 1))
478 Записывает в CommandLineText значение FText::FromString(SessionInfo.CommandLine)
480 Объявляет — TArray<FString> VFSPaths;
481 Вызывает SessionInfo.VFSPaths.ParseIntoArray(VFSPaths, TEXT(";"), true)
482 Объявляет — int32 NumVFSPaths = 0;
483 Объявляет — TStringBuilder<1024> VFSPathsBuilder;
484 Перебор — for (FString& Path : VFSPaths)
486   Вызывает Path.TrimStartAndEndInline()
487   Если (!Path.IsEmpty())
489     Если (NumVFSPaths & 1)
491       Вызывает VFSPathsBuilder.Append(TEXT(" \u2192 "))
493     Иначе
493       Если (NumVFSPaths > 0)
495         Вызывает VFSPathsBuilder.Append(TEXT("\n"))
497     Операция — ++NumVFSPaths
498     Вызывает VFSPathsBuilder.Append(Path)
501 Записывает в VFSPathsText значение FText::FromString(VFSPathsBuilder.ToString())
503 Объявляет — TStringBuilder<1024> OtherMetadata;
505 Вызывает Session.EnumerateMetadata( [&OtherMetadata] (const TraceServices::FTraceSessionMetadata& Metadata) { static FName ExcludedMetadata[] { FName("Platform"), FName("AppName"), FName("ProjectName"), FName("ConfigurationType"), FName("TargetType"), FName("BuildVersion"), FName("Branch"), FName("Changelist"), FName("EngineVersion"), FName("CommandLine"), FName("VFSPaths"), }; for (int32 Index = 0; Index < UE_ARRAY_COUNT(ExcludedMetadata); ++Index) { if (Metadata.Name == ExcludedMetadata[Index]) { return; } } switch (Metadata.Type) { case TraceServices::FTraceSessionMetadata::EType::Int64: { if (OtherMetadata.Len() > 0) { OtherMetadata.Append(TEXT("\n")); } OtherMetadata.Append(Metadata.Name.GetPlainNameString()); OtherMetadata.Append(TEXT("=")); OtherMetadata.Appendf(TEXT("%lld"), Metadata.Int64Value); break; } case TraceServices::FTraceSessionMetadata::EType::Double: { if (OtherMetadata.Len() > 0) { OtherMetadata.Append(TEXT("\n")); } OtherMetadata.Append(Metadata.Name.GetPlainNameString()); OtherMetadata.Append(TEXT("=")); OtherMetadata.Appendf(TEXT("%f"), Metadata.DoubleValue); break; } case TraceServices::FTraceSessionMetadata::EType::String: { if (OtherMetadata.Len() > 0) { OtherMetadata.Append(TEXT("\n")); } OtherMetadata.Append(Metadata.Name.GetPlainNameString()); OtherMetadata.Append(TEXT("=")); OtherMetadata.Append(Metadata.StringValue); break; } } })
570 Записывает в OtherMetadataText значение FText::FromString(FString(OtherMetadata.ToView()))
572 Возвращает true
```

<a id="sym-981750"></a>

## UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo::__anon9fc56cb50202

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 508 · function

```
UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo::__anon9fc56cb50202(const TraceServices::FTraceSessionMetadata& Metadata)
```

Лямбда AST · строки 508–568

```
506 Захват лямбды — [&OtherMetadata]
509 Объявляет — static FName ExcludedMetadata[] { FName("Platform"), FName("AppName"), FName("ProjectName"), FName("ConfigurationType"), FName("TargetType"), FName("BuildVersion"), FName("Branch"), FName("Changelist"), FName("EngineVersion"), FName("CommandLine"), FName("VFSPaths"), };
524 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(ExcludedMetadata); ++Index)
526   Если (Metadata.Name == ExcludedMetadata[Index])
528     Завершает вызов без значения
532 Выбор ветви — switch (Metadata.Type)
534   Ветка TraceServices::FTraceSessionMetadata::EType::Int64
536     Если (OtherMetadata.Len() > 0)
538       Вызывает OtherMetadata.Append(TEXT("\n"))
540     Вызывает OtherMetadata.Append(Metadata.Name.GetPlainNameString())
541     Вызывает OtherMetadata.Append(TEXT("="))
542     Вызывает OtherMetadata.Appendf(TEXT("%lld"), Metadata.Int64Value)
543     Выходит из ближайшего цикла или switch — break;
545   Ветка TraceServices::FTraceSessionMetadata::EType::Double
547     Если (OtherMetadata.Len() > 0)
549       Вызывает OtherMetadata.Append(TEXT("\n"))
551     Вызывает OtherMetadata.Append(Metadata.Name.GetPlainNameString())
552     Вызывает OtherMetadata.Append(TEXT("="))
553     Вызывает OtherMetadata.Appendf(TEXT("%f"), Metadata.DoubleValue)
554     Выходит из ближайшего цикла или switch — break;
556   Ветка TraceServices::FTraceSessionMetadata::EType::String
558     Если (OtherMetadata.Len() > 0)
560       Вызывает OtherMetadata.Append(TEXT("\n"))
562     Вызывает OtherMetadata.Append(Metadata.Name.GetPlainNameString())
563     Вызывает OtherMetadata.Append(TEXT("="))
564     Вызывает OtherMetadata.Append(Metadata.StringValue)
565     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-981751"></a>

## UE::Insights::SSessionInfoWindow::UpdateActiveDuration

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 577 · function

```
EActiveTimerReturnType UE::Insights::SSessionInfoWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

AST · строки 577–583

```
579 Обновляет DurationActive операцией += с InDeltaTime
582 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-981752"></a>

## UE::Insights::SSessionInfoWindow::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 587 · function

```
void UE::Insights::SSessionInfoWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 587–595

```
589 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
591 Если (!ActiveTimerHandle.IsValid())
593   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSessionInfoWindow::UpdateActiveDuration))
```

<a id="sym-981753"></a>

## UE::Insights::SSessionInfoWindow::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 599 · function

```
void UE::Insights::SSessionInfoWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 599–608

```
601 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
603 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
604 Если (PinnedActiveTimerHandle.IsValid())
606   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
```

<a id="sym-981754"></a>

## UE::Insights::SSessionInfoWindow::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 612 · function

```
FReply UE::Insights::SSessionInfoWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает FReply::Unhandled()
```

<a id="sym-981755"></a>

## UE::Insights::SSessionInfoWindow::OnDragOver

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 619 · function

```
FReply UE::Insights::SSessionInfoWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 619–627

```
621 Если (FInsightsManager::Get()->OnDragOver(DragDropEvent))
623   Возвращает FReply::Handled()
626 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-981756"></a>

## UE::Insights::SSessionInfoWindow::OnDrop

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 631 · function

```
FReply UE::Insights::SSessionInfoWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 631–639

```
633 Если (FInsightsManager::Get()->OnDrop(DragDropEvent))
635   Возвращает FReply::Handled()
638 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-981757"></a>

## UE::Insights::SSessionInfoWindow::GetFileSizeText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 643 · function

```
FText UE::Insights::SSessionInfoWindow::GetFileSizeText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–647

```
646 Возвращает FText::GetEmpty()
```

<a id="sym-981758"></a>

## UE::Insights::SSessionInfoWindow::GetStatusText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 651 · function

```
FText UE::Insights::SSessionInfoWindow::GetStatusText() const
```

AST · строки 651–672

```
653 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
654 Вызывает InsightsManager->UpdateSessionDuration()
656 Объявляет — FNumberFormattingOptions FormattingOptions;
657 Записывает в FormattingOptions.MinimumFractionalDigits значение 1
658 Записывает в FormattingOptions.MaximumFractionalDigits значение 1
660 Объявляет — const int32 NumDigits = InsightsManager->IsAnalysisComplete() ? 2 : 0;
662 Объявляет — using namespace UE::Insights;
663 Объявляет — FText Status = FText::Format(LOCTEXT("StatusFmt", "{0}\nSession Duration: {1}\nAnalyzed in {2} at {3}X speed."), InsightsManager->IsAnalysisComplete() ? LOCTEXT("Status_AnalysisCompleted", "ANALYSIS COMPLETED.") : LOCTEXT("Status_Analyzing", "ANALYZING..."), FText::FromString(FormatTimeAuto(InsightsManager->GetSessionDuration(), NumDigits)), FText::FromString(FormatTimeAuto(InsightsManager->GetAnalysisDuration(), NumDigits)), FText::AsNumber(InsightsManager->GetAnalysisSpeedFactor(), &FormattingOptions));
671 Возвращает Status
```

<a id="sym-981759"></a>

## UE::Insights::SSessionInfoWindow::GetModulesText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 676 · function

```
FText UE::Insights::SSessionInfoWindow::GetModulesText() const
```

AST · строки 676–711

```
678 Объявляет — FString ModulesStr;
679 Объявляет — TArray<TraceServices::FModuleInfoEx> Modules;
681 Объявляет — TSharedPtr<TraceServices::IModuleService> ModuleService = FInsightsManager::Get()->GetModuleService();
682 Если (ModuleService)
684   Вызывает ModuleService->GetAvailableModulesEx(Modules)
687 Вызывает Modules.Sort([](const TraceServices::FModuleInfoEx& LHS, const TraceServices::FModuleInfoEx& RHS) { return FCString::Strcmp(LHS.Info.DisplayName, RHS.Info.DisplayName) < 0; })
692 Объявляет — bool bIsFirst = true;
693 Перебор — for (const TraceServices::FModuleInfoEx& Module : Modules)
695   Если (bIsFirst)
697     Записывает в bIsFirst значение false
699   Иначе
701     Обновляет ModulesStr операцией += с TEXT(", ")
703   Если (!Module.bIsEnabled)
705     Обновляет ModulesStr операцией += с TEXT("!")
707   Обновляет ModulesStr операцией += с Module.Info.DisplayName
710 Возвращает FText::FromString(ModulesStr)
```

<a id="sym-981760"></a>

## UE::Insights::SSessionInfoWindow::GetModulesText::__anon9fc56cb50302

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.cpp, строка 688 · function

```
UE::Insights::SSessionInfoWindow::GetModulesText::__anon9fc56cb50302(const TraceServices::FModuleInfoEx& LHS, const TraceServices::FModuleInfoEx& RHS)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает FCString::Strcmp(LHS.Info.DisplayName, RHS.Info.DisplayName) < 0
```

<a id="sym-981761"></a>

## UE::Insights::SSessionInfoWindow::SSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 49 · prototype

```
UE::Insights::SSessionInfoWindow::SSessionInfoWindow()
```

[Разбор связанной реализации](symbols-0982.md#sym-981735)

Комментарий исходника

```
Default constructor.
```

<a id="sym-981762"></a>

## UE::Insights::SSessionInfoWindow::~SSessionInfoWindow

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 52 · prototype

```
UE::Insights::SSessionInfoWindow::~SSessionInfoWindow()
```

[Разбор связанной реализации](symbols-0982.md#sym-981736)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-981763"></a>

## UE::Insights::SSessionInfoWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 54 · function

```
UE::Insights::SSessionInfoWindow::SLATE_BEGIN_ARGS(SSessionInfoWindow)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-981764"></a>

## UE::Insights::SSessionInfoWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 55 · prototype

```
UE::Insights::SSessionInfoWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-981765"></a>

## UE::Insights::SSessionInfoWindow::UpdateActiveDuration

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 62 · prototype

```
EActiveTimerReturnType UE::Insights::SSessionInfoWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981751)

Комментарий исходника

```
Updates the amount of time the profiler has been active.
```

<a id="sym-981766"></a>

## UE::Insights::SSessionInfoWindow::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 71 · prototype

```
void UE::Insights::SSessionInfoWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981747)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-981767"></a>

## UE::Insights::SSessionInfoWindow::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 79 · prototype

```
void UE::Insights::SSessionInfoWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981752)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has entered it. This event is NOT bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
```

<a id="sym-981768"></a>

## UE::Insights::SSessionInfoWindow::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 86 · prototype

```
void UE::Insights::SSessionInfoWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981753)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has left it. This event is NOT bubbled.

@param MouseEvent Information about the input event
```

<a id="sym-981769"></a>

## UE::Insights::SSessionInfoWindow::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 96 · prototype

```
FReply UE::Insights::SSessionInfoWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981754)

Комментарий исходника

```
Called after a key is pressed when this widget has focus

@param MyGeometry The Geometry of the widget receiving the event
@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-981770"></a>

## UE::Insights::SSessionInfoWindow::OnDrop

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 106 · prototype

```
FReply UE::Insights::SSessionInfoWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981756)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-981771"></a>

## UE::Insights::SSessionInfoWindow::OnDragOver

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 116 · prototype

```
FReply UE::Insights::SSessionInfoWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981755)

Комментарий исходника

```
Called during drag and drop when the the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-981772"></a>

## UE::Insights::SSessionInfoWindow::FillMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 124 · prototype

```
void UE::Insights::SSessionInfoWindow::FillMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0982.md#sym-981746)

Комментарий исходника

```
Fill the main menu with menu items.

@param MenuBuilder The multi-box builder that should be filled with content for this pull-down menu.
@param TabManager A Tab Manager from which to populate tab spawner menu items.
```

<a id="sym-981773"></a>

## UE::Insights::SSessionInfoWindow::BeginSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 127 · prototype

```
void UE::Insights::SSessionInfoWindow::BeginSection(TSharedPtr<SVerticalBox> InVerticalBox,const FText & InSectionName) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981739)

<a id="sym-981774"></a>

## UE::Insights::SSessionInfoWindow::EndSection

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 128 · prototype

```
void UE::Insights::SSessionInfoWindow::EndSection(TSharedPtr<SVerticalBox> InVerticalBox) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981740)

<a id="sym-981775"></a>

## UE::Insights::SSessionInfoWindow::CreateTextBox

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 129 · prototype

```
TSharedRef<SWidget> UE::Insights::SSessionInfoWindow::CreateTextBox(const TAttribute<FText> & InText,bool bMultiLine) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981741)

<a id="sym-981776"></a>

## UE::Insights::SSessionInfoWindow::AddInfoLine

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 130 · prototype

```
void UE::Insights::SSessionInfoWindow::AddInfoLine(TSharedPtr<SVerticalBox> InVerticalBox,const FText & InHeader,FText (SSessionInfoWindow::* InGetTextMethodPtr)()const,EVisibility (SSessionInfoWindow::* InVisibilityMethodPtr)()const,bool bMultiLine=false) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981742)

<a id="sym-981777"></a>

## UE::Insights::SSessionInfoWindow::AddSimpleInfoLine

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 135 · prototype

```
void UE::Insights::SSessionInfoWindow::AddSimpleInfoLine(TSharedPtr<SVerticalBox> InVerticalBox,const TAttribute<FText> & InValue,bool bMultiLine=false) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981743)

<a id="sym-981778"></a>

## UE::Insights::SSessionInfoWindow::SpawnTab_SessionInfo

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 137 · prototype

```
TSharedRef<SDockTab> UE::Insights::SSessionInfoWindow::SpawnTab_SessionInfo(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0982.md#sym-981744)

<a id="sym-981779"></a>

## UE::Insights::SSessionInfoWindow::OnSessionInfoTabClosed

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 138 · prototype

```
void UE::Insights::SSessionInfoWindow::OnSessionInfoTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-981780"></a>

## UE::Insights::SSessionInfoWindow::UpdateStreamTypeAndSessionName

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 140 · prototype

```
void UE::Insights::SSessionInfoWindow::UpdateStreamTypeAndSessionName(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0982.md#sym-981748)

<a id="sym-981781"></a>

## UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 141 · prototype

```
bool UE::Insights::SSessionInfoWindow::TryUpdateDiagnosticsInfo(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0982.md#sym-981749)

<a id="sym-981782"></a>

## UE::Insights::SSessionInfoWindow::GetStreamTypeText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 143 · function

```
FText UE::Insights::SSessionInfoWindow::GetStreamTypeText() const
```

AST · строки 143–143

```
143 Возвращает StreamTypeText
```

<a id="sym-981783"></a>

## UE::Insights::SSessionInfoWindow::GetSessionNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 144 · function

```
FText UE::Insights::SSessionInfoWindow::GetSessionNameText() const
```

AST · строки 144–144

```
144 Возвращает SessionNameText
```

<a id="sym-981784"></a>

## UE::Insights::SSessionInfoWindow::GetUriText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 145 · function

```
FText UE::Insights::SSessionInfoWindow::GetUriText() const
```

AST · строки 145–145

```
145 Возвращает UriText
```

<a id="sym-981785"></a>

## UE::Insights::SSessionInfoWindow::GetPlatformText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 147 · function

```
FText UE::Insights::SSessionInfoWindow::GetPlatformText() const
```

AST · строки 147–147

```
147 Возвращает PlatformText
```

<a id="sym-981786"></a>

## UE::Insights::SSessionInfoWindow::GetAppNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 148 · function

```
FText UE::Insights::SSessionInfoWindow::GetAppNameText() const
```

AST · строки 148–148

```
148 Возвращает AppNameText
```

<a id="sym-981787"></a>

## UE::Insights::SSessionInfoWindow::GetProjectNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 149 · function

```
FText UE::Insights::SSessionInfoWindow::GetProjectNameText() const
```

AST · строки 149–149

```
149 Возвращает ProjectNameText
```

<a id="sym-981788"></a>

## UE::Insights::SSessionInfoWindow::GetEngineVersionText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 150 · function

```
FText UE::Insights::SSessionInfoWindow::GetEngineVersionText() const
```

AST · строки 150–150

```
150 Возвращает EngineVersionText
```

<a id="sym-981789"></a>

## UE::Insights::SSessionInfoWindow::GetBuildVersionText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 151 · function

```
FText UE::Insights::SSessionInfoWindow::GetBuildVersionText() const
```

AST · строки 151–151

```
151 Возвращает BuildVersionText
```

<a id="sym-981790"></a>

## UE::Insights::SSessionInfoWindow::GetBranchText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 152 · function

```
FText UE::Insights::SSessionInfoWindow::GetBranchText() const
```

AST · строки 152–152

```
152 Возвращает BranchText
```

<a id="sym-981791"></a>

## UE::Insights::SSessionInfoWindow::GetChangelistText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 153 · function

```
FText UE::Insights::SSessionInfoWindow::GetChangelistText() const
```

AST · строки 153–153

```
153 Возвращает ChangelistText
```

<a id="sym-981792"></a>

## UE::Insights::SSessionInfoWindow::GetBuildConfigText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 154 · function

```
FText UE::Insights::SSessionInfoWindow::GetBuildConfigText() const
```

AST · строки 154–154

```
154 Возвращает BuildConfigurationTypeText
```

<a id="sym-981793"></a>

## UE::Insights::SSessionInfoWindow::GetBuildTargetText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 155 · function

```
FText UE::Insights::SSessionInfoWindow::GetBuildTargetText() const
```

AST · строки 155–155

```
155 Возвращает BuildTargetTypeText
```

<a id="sym-981794"></a>

## UE::Insights::SSessionInfoWindow::GetCommandLineText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 156 · function

```
FText UE::Insights::SSessionInfoWindow::GetCommandLineText() const
```

AST · строки 156–156

```
156 Возвращает CommandLineText
```

<a id="sym-981795"></a>

## UE::Insights::SSessionInfoWindow::GetVFSPathsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 157 · function

```
FText UE::Insights::SSessionInfoWindow::GetVFSPathsText() const
```

AST · строки 157–157

```
157 Возвращает VFSPathsText
```

<a id="sym-981796"></a>

## UE::Insights::SSessionInfoWindow::GetOtherMetadataText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 158 · function

```
FText UE::Insights::SSessionInfoWindow::GetOtherMetadataText() const
```

AST · строки 158–158

```
158 Возвращает OtherMetadataText
```

<a id="sym-981797"></a>

## UE::Insights::SSessionInfoWindow::IsAlwaysVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 160 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsAlwaysVisible() const
```

AST · строки 160–160

```
160 Возвращает EVisibility::Visible
```

<a id="sym-981798"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleUriText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 162 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleUriText() const
```

AST · строки 162–162

```
162 Возвращает UriText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981799"></a>

## UE::Insights::SSessionInfoWindow::IsVisiblePlatformText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 163 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisiblePlatformText() const
```

AST · строки 163–163

```
163 Возвращает PlatformText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981800"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleAppNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 164 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleAppNameText() const
```

AST · строки 164–164

```
164 Возвращает AppNameText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981801"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleProjectNameText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 165 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleProjectNameText() const
```

AST · строки 165–165

```
165 Возвращает ProjectNameText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981802"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleEngineVersionText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 166 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleEngineVersionText() const
```

AST · строки 166–166

```
166 Возвращает EngineVersionText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981803"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleBranchText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 167 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleBranchText() const
```

AST · строки 167–167

```
167 Возвращает BranchText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981804"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleBuildVersionText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 168 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleBuildVersionText() const
```

AST · строки 168–168

```
168 Возвращает BuildVersionText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981805"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleChangelistText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 169 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleChangelistText() const
```

AST · строки 169–169

```
169 Возвращает ChangelistText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981806"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleBuildConfigText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 170 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleBuildConfigText() const
```

AST · строки 170–170

```
170 Возвращает BuildConfigurationTypeText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981807"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleBuildTargetText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 171 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleBuildTargetText() const
```

AST · строки 171–171

```
171 Возвращает BuildTargetTypeText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981808"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleCommandLineText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 172 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleCommandLineText() const
```

AST · строки 172–172

```
172 Возвращает CommandLineText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981809"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleVFSPathsText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 173 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleVFSPathsText() const
```

AST · строки 173–173

```
173 Возвращает VFSPathsText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981810"></a>

## UE::Insights::SSessionInfoWindow::IsVisibleOtherMetadataText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 174 · function

```
EVisibility UE::Insights::SSessionInfoWindow::IsVisibleOtherMetadataText() const
```

AST · строки 174–174

```
174 Возвращает OtherMetadataText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-981811"></a>

## UE::Insights::SSessionInfoWindow::GetFileSizeText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 176 · prototype

```
FText UE::Insights::SSessionInfoWindow::GetFileSizeText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981757)

<a id="sym-981812"></a>

## UE::Insights::SSessionInfoWindow::GetStatusText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 177 · prototype

```
FText UE::Insights::SSessionInfoWindow::GetStatusText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981758)

<a id="sym-981813"></a>

## UE::Insights::SSessionInfoWindow::GetModulesText

Source/Developer/TraceInsights/Private/Insights/Widgets/SSessionInfoWindow.h, строка 179 · prototype

```
FText UE::Insights::SSessionInfoWindow::GetModulesText() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981759)

<a id="sym-981814"></a>

## FScopedLog::FScopedLog

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 118 · function

```
FScopedLog::FScopedLog(const TCHAR * InName,double InMinDuration=0.001)
```

AST · строки 118–122

```
119 Инициализирует — : Name(InName), MinDuration(InMinDuration)
121 Вызывает Stopwatch.Start()
```

<a id="sym-981815"></a>

## FScopedLog::~FScopedLog

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 124 · function

```
FScopedLog::~FScopedLog()
```

AST · строки 124–132

```
126 Вызывает Stopwatch.Stop()
127 Объявляет — const double Duration = Stopwatch.GetAccumulatedTime();
128 Если (Duration > MinDuration)
130   Вызывает UE_LOGF(LogTimingProfiler, Log, "%ls took %.3f seconds.", Name, Duration)
```

<a id="sym-981816"></a>

## UE::Insights::TimingProfiler::STimingView::STimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 169 · function

```
UE::Insights::TimingProfiler::STimingView::STimingView()
```

AST · строки 169–197

```
170 Инициализирует — : bScrollableTracksOrderIsDirty(false) , FrameSharedState(MakeShared<FFrameSharedState>(this)) , ThreadTimingSharedState(MakeShared<FThreadTimingSharedState>(this)) , LoadingSharedState(MakeShared<LoadingProfiler::FLoadingSharedState>(this)) , FileActivitySharedState(MakeShared<FFileActivitySharedState>(this)) , TimingRegionsSharedState(MakeShared<FTimingRegionsSharedState>(this)) , TimeRulerTrack(MakeShared<FTimeRulerTrack>()) , DefaultTimeMarker(MakeShared<FTimeMarker>()) , MarkersTrack(MakeShared<FMarkersTimingTrack>()) , bAllowPanningOnScreenEdges(false) , DPIScaleFactor(1.0f) , EdgeFrameCountX(0) , EdgeFrameCountY(0) , WhiteBrush(FInsightsStyle::Get().GetBrush("WhiteBrush")) , MainFont(FAppStyle::Get().GetFontStyle("SmallFont")) , QuickFindTabId(TEXT("InsightsQuickFind"), TimingViewId++)
187 Вызывает DefaultTimeMarker->SetName(TEXT(""))
188 Вызывает DefaultTimeMarker->SetColor(FLinearColor(0.85f, 0.5f, 0.03f, 0.5f))
190 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, FrameSharedState.Get())
191 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, ThreadTimingSharedState.Get())
192 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, LoadingSharedState.Get())
193 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, FileActivitySharedState.Get())
194 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, TimingRegionsSharedState.Get())
196 Записывает в ExtensionOverlay значение SNew(SOverlay).Visibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-981817"></a>

## UE::Insights::TimingProfiler::STimingView::~STimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 201 · function

```
UE::Insights::TimingProfiler::STimingView::~STimingView()
```

AST с фрагментами · строки 201–233

```
203 Вызывает AllTracks.Reset()
204 Вызывает TopDockedTracks.Reset()
205 Вызывает BottomDockedTracks.Reset()
206 Вызывает ScrollableTracks.Reset()
207 Вызывает ForegroundTracks.Reset()
209 Вызывает SelectedEvent.Reset()
210 Вызывает CustomFilterConfigurator.Reset()
212 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
214   Вызывает Extender->OnEndSession(*this)
216 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
217   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
219   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
221     Вызывает Extender->OnEndSession(*CurrentTimingViewSession)
223   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
226 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, TimingRegionsSharedState.Get())
227 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, FileActivitySharedState.Get())
228 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, LoadingSharedState.Get())
229 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, ThreadTimingSharedState.Get())
230 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, FrameSharedState.Get())
232 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(QuickFindTabId)
```

<a id="sym-981818"></a>

## UE::Insights::TimingProfiler::STimingView::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 237 · function

```
void UE::Insights::TimingProfiler::STimingView::Construct(const FArguments & InArgs,FName InViewName)
```

AST · строки 237–386

```
239 Записывает в ViewName значение InViewName
241 Записывает в GraphTrack значение MakeShared<FTimingGraphTrack>(SharedThis(this))
242 Вызывает GraphTrack->SetName(TEXT("Main Graph"))
244 Объявляет — FSlimHorizontalToolBarBuilder LeftToolbar(nullptr, FMultiBoxCustomization::None);
245 Вызывает LeftToolbar.SetStyle(&FInsightsStyle::Get(), "SecondaryToolbar")
247 Вызывает LeftToolbar.BeginSection("Menus")
248 Вызывает LeftToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakeAllTracksMenu), LOCTEXT("AllTracksMenu", "All Tracks"), LOCTEXT("AllTracksMenuToolTip", "The list of all available tracks"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AllTracksMenu.ToolBar"))
254 Вызывает LeftToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakeCpuGpuTracksFilterMenu), LOCTEXT("CpuGpuTracksMenu", "CPU/GPU"), LOCTEXT("CpuGpuTracksMenuToolTip", "The CPU/GPU timing tracks"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CpuGpuTracksMenu.ToolBar"))
260 Вызывает LeftToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakeOtherTracksFilterMenu), LOCTEXT("OtherTracksMenu", "Other"), LOCTEXT("OtherTracksMenuToolTip", "Other type of tracks"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.OtherTracksMenu.ToolBar"))
266 Вызывает LeftToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakePluginTracksFilterMenu), LOCTEXT("PluginTracksMenu", "Plugins"), LOCTEXT("PluginTracksMenuToolTip", "Tracks added by plugins"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PluginTracksMenu.ToolBar"))
272 Вызывает LeftToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakeViewModeMenu), LOCTEXT("ViewModeMenu", "View Mode"), LOCTEXT("ViewModeMenuToolTip", "Various options for the Timing view"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewModeMenu.ToolBar"))
278 Вызывает LeftToolbar.EndSection()
282 Объявляет — FSlimHorizontalToolBarBuilder RightToolbar(nullptr, FMultiBoxCustomization::None);
283 Вызывает RightToolbar.SetStyle(&FInsightsStyle::Get(), "SecondaryToolbar2")
285 Объявляет — FUIAction AutoScrollToggleButtonAction;
286 Вызывает AutoScrollToggleButtonAction.GetActionCheckState.BindLambda([this] { return bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
290 Вызывает AutoScrollToggleButtonAction.ExecuteAction.BindLambda([this] { SetAutoScroll(!bAutoScroll); Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated); })
296 Вызывает RightToolbar.BeginSection("Auto-Scroll")
297 Вызывает RightToolbar.AddToolBarButton( AutoScrollToggleButtonAction, NAME_None, TAttribute<FText>(), LOCTEXT("AutoScrollToolTip", "Auto-Scroll"), FSlateIcon(FInsightsStyle::GetStyleSetName(),"Icons.AutoScroll"), EUserInterfaceActionType::ToggleButton)
304 Вызывает RightToolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STimingView::MakeAutoScrollOptionsMenu), TAttribute<FText>(), LOCTEXT("AutoScrollOptionsToolTip", "Auto-Scroll Options"), TAttribute<FSlateIcon>(), true)
311 Вызывает RightToolbar.EndSection()
313 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
315   Вызывает Extender->ExtendMenuToolbars(*this, LeftToolbar, RightToolbar)
320 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ SAssignNew(HorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .OnUserScrolled(this, &STimingView::HorizontalScrollBar_OnUserScrolled) ] + SOverlay::Slot() .HAlign(HAlign_Right) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SAssignNew(VerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .OnUserScrolled(this, &STimingView::VerticalScrollBar_OnUserScrolled) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(0.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ LeftToolbar.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ RightToolbar.MakeWidget() ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f)) [ ExtensionOverlay.ToSharedRef() ] ]
376 Вызывает UpdateHorizontalScrollBar()
377 Вызывает UpdateVerticalScrollBar()
379 Вызывает BindCommands()
381 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(QuickFindTabId, FOnSpawnTab::CreateSP(this, &STimingView::SpawnQuickFindTab)) .SetDisplayName(LOCTEXT("QuickFindTabTitle", "Quick Find")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Find"));
```

<a id="sym-981819"></a>

## UE::Insights::TimingProfiler::STimingView::Construct::__anon2d3a19100102

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 287 · function

```
UE::Insights::TimingProfiler::STimingView::Construct::__anon2d3a19100102
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Возвращает bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-981820"></a>

## UE::Insights::TimingProfiler::STimingView::Construct::__anon2d3a19100202

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 291 · function

```
UE::Insights::TimingProfiler::STimingView::Construct::__anon2d3a19100202
```

Лямбда AST · строки 291–294

```
290 Захват лямбды — [this]
292 Вызывает SetAutoScroll(!bAutoScroll)
293 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981821"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCustomFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 390 · function

```
TSharedPtr<FFilterConfigurator> UE::Insights::TimingProfiler::STimingView::MakeCustomFilterConfigurator(uint32 TimerId,double IntervalStart,double IntervalEnd)
```

AST · строки 390–443

```
392 Если (CustomFilterConfigurator.IsValid())
394   Вызывает CustomFilterConfigurator.Reset()
397 Записывает в CustomFilterConfigurator значение MakeShared<FFilterConfigurator>()
399 Вызывает CustomFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::StartTime), LOCTEXT("StartTime", "Start Time"), LOCTEXT("StartTime", "Start Time"), EFilterDataType::Double, MakeShared<FTimeFilterValueConverter>(), FFilterService::Get()->GetDoubleOperators()))
407 Вызывает CustomFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::EndTime), LOCTEXT("EndTime", "End Time"), LOCTEXT("EndTime", "End Time"), EFilterDataType::Double, MakeShared<FTimeFilterValueConverter>(), FFilterService::Get()->GetDoubleOperators()))
415 Вызывает CustomFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::TimerId), LOCTEXT("TimerId", "Timer Id"), LOCTEXT("TimerId", "Timer Id"), EFilterDataType::Int64, nullptr, FFilterService::Get()->GetIntegerOperators()))
423 Объявляет — FFilterConfiguratorNodePtr StartTimeNode = MakeShared<FFilterConfiguratorNode>(false);
424 Вызывает StartTimeNode->SetSelectedFilter(CustomFilterConfigurator->GetRootNode()->GetAvailableFilters()->GetData()[0])
425 Вызывает StartTimeNode->SetTextBoxValue(FString::SanitizeFloat(IntervalStart))
426 Вызывает StartTimeNode->SetSelectedFilterOperator(MakeShared<FFilterOperator<double>>(EFilterOperator::Gte, TEXT(""), std::greater_equal<>()))
428 Объявляет — FFilterConfiguratorNodePtr EndTimeNode = MakeShared<FFilterConfiguratorNode>(false);
429 Вызывает EndTimeNode->SetSelectedFilter(CustomFilterConfigurator->GetRootNode()->GetAvailableFilters()->GetData()[1])
430 Вызывает EndTimeNode->SetTextBoxValue(FString::SanitizeFloat(IntervalEnd))
432 Вызывает EndTimeNode->SetSelectedFilterOperator(MakeShared<FFilterOperator<double>>(EFilterOperator::Lte, TEXT(""), std::less_equal<>()))
433 Объявляет — FFilterConfiguratorNodePtr TimerIdNode = MakeShared<FFilterConfiguratorNode>(false);
434 Вызывает TimerIdNode->SetSelectedFilter(CustomFilterConfigurator->GetRootNode()->GetAvailableFilters()->GetData()[2])
435 Вызывает TimerIdNode->SetTextBoxValue(FString::FromInt(TimerId))
437 Вызывает CustomFilterConfigurator->GetRootNode()->AddChildAndSetParent(StartTimeNode)
438 Вызывает CustomFilterConfigurator->GetRootNode()->AddChildAndSetParent(EndTimeNode)
439 Вызывает CustomFilterConfigurator->GetRootNode()->AddChildAndSetParent(TimerIdNode)
440 Вызывает CustomFilterConfigurator->GetRootNode()->ProcessFilter()
442 Возвращает CustomFilterConfigurator
```

<a id="sym-981822"></a>

## UE::Insights::TimingProfiler::STimingView::HideAllDefaultTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 447 · function

```
void UE::Insights::TimingProfiler::STimingView::HideAllDefaultTracks()
```

AST · строки 447–452

```
449 Вызывает FrameSharedState->HideAllFrameTracks()
450 Вызывает LoadingSharedState->HideAllLoadingTracks()
451 Вызывает FileActivitySharedState->HideAllIoTracks()
```

<a id="sym-981823"></a>

## UE::Insights::TimingProfiler::STimingView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 456 · function

```
void UE::Insights::TimingProfiler::STimingView::Reset(bool bIsFirstReset)
```

AST с фрагментами · строки 456–666

```
458 Вызывает LLM_SCOPE_BYTAG(Insights)
460 Объявляет — const FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
462 Если (!bIsFirstReset)
464   Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
466     Вызывает Extender->OnEndSession(*this)
468   Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
469     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
471     Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
473       Вызывает Extender->OnEndSession(*CurrentTimingViewSession)
475     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
481 Вызывает Viewport.Reset()
483 Если (IsAutoHideEmptyTracksEnabled() != Settings.IsAutoHideEmptyTracksEnabled())
485   Вызывает ToggleAutoHideEmptyTracks()
488 Вызывает Viewport.SetScaleX(100.0 / FMath::Clamp(Settings.GetDefaultZoomLevel(), 0.00000001, 3600.0))
492 Перебор — for (auto& KV : AllTracks)
494   Вызывает KV.Value->SetLocation(ETimingTrackLocation::None)
497 Вызывает AllTracks.Reset()
498 Вызывает TopDockedTracks.Reset()
499 Вызывает BottomDockedTracks.Reset()
500 Вызывает ScrollableTracks.Reset()
501 Вызывает ForegroundTracks.Reset()
503 Записывает в bScrollableTracksOrderIsDirty значение false
505 Записывает в FTimingEventsTrack::bUseDownSampling значение true
509 Вызывает TimeRulerTrack->Reset()
510 Вызывает AddTopDockedTrack(TimeRulerTrack)
511 Вызывает TimeRulerTrack->AddTimeMarker(DefaultTimeMarker)
512 Вызывает SetTimeMarker(std::numeric_limits<double>::infinity())
514 Ветка препроцессора — #if 0 // test for multiple time markers
515   Объявляет — TSharedRef<FTimeMarker> TimeMarkerA = DefaultTimeMarker;
516   Вызывает TimeMarkerA->SetName(TEXT("A"))
517   Вызывает TimeMarkerA->SetColor(FLinearColor(0.85f, 0.5f, 0.03f, 0.5f))
519   Объявляет — TSharedRef<FTimeMarker> TimeMarkerB = MakeShared<FTimeMarker>();
520   Вызывает TimeRulerTrack->AddTimeMarker(TimeMarkerB)
521   Вызывает TimeMarkerB->SetName(TEXT("B"))
522   Вызывает TimeMarkerB->SetColor(FLinearColor(0.03f, 0.85f, 0.5f, 0.5f))
524   Объявляет — TSharedRef<FTimeMarker> TimeMarkerC = MakeShared<FTimeMarker>();
525   Вызывает TimeRulerTrack->AddTimeMarker(TimeMarkerC)
526   Вызывает TimeMarkerC->SetName(TEXT("C"))
527   Вызывает TimeMarkerC->SetColor(FLinearColor(0.03f, 0.5f, 0.85f, 0.5f))
529   Вызывает TimeMarkerA->SetTime(0.0f)
530   Вызывает TimeMarkerB->SetTime(1.0f)
531   Вызывает TimeMarkerC->SetTime(2.0f)
534 Вызывает MarkersTrack->Reset()
535 Вызывает AddTopDockedTrack(MarkersTrack)
537 Вызывает GraphTrack->Reset()
538 Вызывает GraphTrack->SetOrder(FTimingTrackOrder::First)
539 Объявляет — constexpr double GraphTrackHeight = 200.0;
540 Вызывает GraphTrack->SetHeight(static_cast<float>(GraphTrackHeight))
541 Вызывает GraphTrack->GetSharedValueViewport().SetBaselineY(GraphTrackHeight - 1.0)
542 Вызывает GraphTrack->GetSharedValueViewport().SetScaleY(GraphTrackHeight / 0.1)
543 Вызывает GraphTrack->AddDefaultFrameSeries()
544 Вызывает GraphTrack->SetVisibilityFlag(false)
545 Вызывает AddTopDockedTrack(GraphTrack)
549 Вызывает ExtensionOverlay->ClearChildren()
553 Записывает в MousePosition значение FVector2D::ZeroVector
555 Записывает в MousePositionOnButtonDown значение FVector2D::ZeroVector
556 Записывает в ViewportStartTimeOnButtonDown значение 0.0
557 Записывает в ViewportScrollPosYOnButtonDown значение 0.0f
559 Записывает в MousePositionOnButtonUp значение FVector2D::ZeroVector
561 Записывает в LastScrollPosY значение 0.0f
563 Записывает в bIsLMB_Pressed значение false
564 Записывает в bIsRMB_Pressed значение false
566 Записывает в bIsSpaceBarKeyPressed значение false
567 Записывает в bIsDragging значение false
569 Записывает в bAutoScroll значение Settings.IsAutoScrollEnabled()
570 Записывает в AutoScrollFrameAlignment значение Settings.GetAutoScrollFrameAlignment()
571 Записывает в AutoScrollViewportOffsetPercent значение Settings.GetAutoScrollViewportOffsetPercent()
572 Записывает в AutoScrollMinDelay значение Settings.GetAutoScrollMinDelay()
573 Записывает в LastAutoScrollTime значение 0
575 Записывает в bIsPanning значение false
576 Записывает в bAllowPanningOnScreenEdges значение Settings.IsPanningOnScreenEdgesEnabled()
577 Записывает в DPIScaleFactor значение 1.0f
578 Записывает в EdgeFrameCountX значение 0
579 Записывает в EdgeFrameCountY значение 0
580 Записывает в PanningMode значение EPanningMode::None
582 Записывает в OverscrollLeft значение 0.0f
583 Записывает в OverscrollRight значение 0.0f
584 Записывает в OverscrollTop значение 0.0f
585 Записывает в OverscrollBottom значение 0.0f
587 Записывает в bIsSelecting значение false
588 Записывает в SelectionStartTime значение 0.0
589 Записывает в SelectionEndTime значение 0.0
590 Вызывает RaiseSelectionChanged()
592 Если (HoveredTrack.IsValid())
594   Вызывает HoveredTrack.Reset()
595   Вызывает OnHoveredTrackChangedDelegate.Broadcast(HoveredTrack)
597 Если (HoveredEvent.IsValid())
599   Вызывает HoveredEvent.Reset()
600   Вызывает OnHoveredEventChangedDelegate.Broadcast(HoveredEvent)
603 Если (SelectedTrack.IsValid())
605   Вызывает SelectedTrack.Reset()
606   Вызывает OnSelectedTrackChangedDelegate.Broadcast(SelectedTrack)
608 Если (SelectedEvent.IsValid())
610   Вызывает SelectedEvent.Reset()
611   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
614 Если (TimingEventFilter.IsValid())
616   Вызывает TimingEventFilter.Reset()
619 Записывает в bPreventThrottling значение false
621 Вызывает Tooltip.Reset()
623 Записывает в LastSelectionType значение ESelectionType::None
627 Записывает в bDrawTopSeparatorLine значение false
628 Записывает в bDrawBottomSeparatorLine значение false
632 Записывает в NumUpdatedEvents значение 0
633 Вызывает PreUpdateTracksDurationHistory.Reset()
634 Вызывает PreUpdateTracksDurationHistory.AddValue(0)
635 Вызывает UpdateTracksDurationHistory.Reset()
636 Вызывает UpdateTracksDurationHistory.AddValue(0)
637 Вызывает PostUpdateTracksDurationHistory.Reset()
638 Вызывает PostUpdateTracksDurationHistory.AddValue(0)
639 Вызывает TickDurationHistory.Reset()
640 Вызывает TickDurationHistory.AddValue(0)
641 Вызывает PreDrawTracksDurationHistory.Reset()
642 Вызывает PreDrawTracksDurationHistory.AddValue(0)
643 Вызывает DrawTracksDurationHistory.Reset()
644 Вызывает DrawTracksDurationHistory.AddValue(0)
645 Вызывает PostDrawTracksDurationHistory.Reset()
646 Вызывает PostDrawTracksDurationHistory.AddValue(0)
647 Вызывает OnPaintDeltaTimeHistory.Reset()
648 Вызывает OnPaintDeltaTimeHistory.AddValue(0)
649 Записывает в LastOnPaintTime значение FPlatformTime::Cycles64()
653 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
655   Вызывает Extender->OnBeginSession(*this)
657 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
658   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
660   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
662     Вызывает Extender->OnBeginSession(*CurrentTimingViewSession)
664   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-981824"></a>

## UE::Insights::TimingProfiler::STimingView::IsOldGpu1TrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 670 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsOldGpu1TrackVisible() const
```

AST · строки 670–673

```
672 Возвращает ThreadTimingSharedState && ThreadTimingSharedState->IsOldGpu1TrackVisible()
```

<a id="sym-981825"></a>

## UE::Insights::TimingProfiler::STimingView::IsOldGpu2TrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 677 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsOldGpu2TrackVisible() const
```

AST · строки 677–680

```
679 Возвращает ThreadTimingSharedState && ThreadTimingSharedState->IsOldGpu2TrackVisible()
```

<a id="sym-981826"></a>

## UE::Insights::TimingProfiler::STimingView::IsAnyGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 684 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsAnyGpuTrackVisible() const
```

AST · строки 684–687

```
686 Возвращает ThreadTimingSharedState && ThreadTimingSharedState->IsAnyGpuTrackVisible()
```

<a id="sym-981827"></a>

## UE::Insights::TimingProfiler::STimingView::IsGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 691 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsGpuTrackVisible(uint32 InQueueId) const
```

AST · строки 691–694

```
693 Возвращает ThreadTimingSharedState && ThreadTimingSharedState->IsGpuTrackVisible(InQueueId)
```

<a id="sym-981828"></a>

## UE::Insights::TimingProfiler::STimingView::IsCpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 698 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsCpuTrackVisible(uint32 InThreadId) const
```

AST · строки 698–701

```
700 Возвращает ThreadTimingSharedState && ThreadTimingSharedState->IsCpuTrackVisible(InThreadId)
```

<a id="sym-981829"></a>

## UE::Insights::TimingProfiler::STimingView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 705 · function

```
void UE::Insights::TimingProfiler::STimingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST с фрагментами · строки 705–1351

```
709 Объявляет — FStopwatch TickStopwatch;
710 Вызывает TickStopwatch.Start()
712 Вызывает LLM_SCOPE_BYTAG(Insights)
714 Вызывает UpdateFilters()
716 Записывает в ThisGeometry значение AllottedGeometry
718 Вызывает Tooltip.SetFontScale(AllottedGeometry.Scale)
720 Записывает в bPreventThrottling значение false
722 Объявляет — constexpr float OverscrollFadeSpeed = 2.0f;
723 Если (OverscrollLeft > 0.0f)
725   Записывает в OverscrollLeft значение FMath::Max(0.0f, OverscrollLeft - InDeltaTime * OverscrollFadeSpeed)
727 Если (OverscrollRight > 0.0f)
729   Записывает в OverscrollRight значение FMath::Max(0.0f, OverscrollRight - InDeltaTime * OverscrollFadeSpeed)
731 Если (OverscrollTop > 0.0f)
733   Записывает в OverscrollTop значение FMath::Max(0.0f, OverscrollTop - InDeltaTime * OverscrollFadeSpeed)
735 Если (OverscrollBottom > 0.0f)
737   Записывает в OverscrollBottom значение FMath::Max(0.0f, OverscrollBottom - InDeltaTime * OverscrollFadeSpeed)
740 Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.GetLocalSize().X);
741 Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
746 Объявляет — constexpr float ToolbarHeight = 32.0f;
747 Объявляет — constexpr float HorizontalScrollBarHeight = 12.0f;
749 Вызывает Viewport.SetPosY(ToolbarHeight)
750 Вызывает Viewport.UpdateSize(FMath::RoundToFloat(ViewWidth), FMath::RoundToFloat(ViewHeight) - Viewport.GetPosY() - HorizontalScrollBarHeight)
752 Если (!bIsPanning && !bAutoScroll)
755   Если (Viewport.EnforceHorizontalScrollLimits(0.5))
757     Вызывает UpdateHorizontalScrollBar()
764 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
765 Если (Session)
767   Объявляет — double SessionTime = 0.0;
769   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
770   Записывает в SessionTime значение Session->GetDurationSeconds()
774   Если (SessionTime > Viewport.GetMaxValidTime() && SessionTime != DBL_MAX && SessionTime != std::numeric_limits<double>::infinity())
778     Объявляет — const double PreviousSessionTime = Viewport.GetMaxValidTime();
779     Если ((PreviousSessionTime >= Viewport.GetStartTime() && PreviousSessionTime <= Viewport.GetEndTime()) || (SessionTime >= Viewport.GetStartTime() && SessionTime <= Viewport.GetEndTime()))
782       Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HClippedSessionTimeChanged)
786     Вызывает Viewport.SetMaxValidTime(SessionTime)
787     Вызывает UpdateHorizontalScrollBar()
793 Если (bIsPanning)
796   Вызывает SetAutoScroll(false)
799 Если (bAutoScroll)
801   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
802   Если (static_cast<double>(CurrentTime - LastAutoScrollTime) * FPlatformTime::GetSecondsPerCycle64() > AutoScrollMinDelay)
804     Объявляет — const double ViewportDuration = Viewport.GetEndTime() - Viewport.GetStartTime();
805     Объявляет — const double AutoScrollViewportOffsetTime = ViewportDuration * AutoScrollViewportOffsetPercent;
808     Объявляет — double MinStartTime = Viewport.GetMaxValidTime() - ViewportDuration + AutoScrollViewportOffsetTime;
810     Если (AutoScrollFrameAlignment >= 0)
812       Если (Session.IsValid())
814         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
815         Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
817         Объявляет — const ETraceFrameType FrameTpe = static_cast<ETraceFrameType>(AutoScrollFrameAlignment);
818         Объявляет — const uint64 FrameCount = FramesProvider.GetFrameCount(FrameTpe);
820         Если (FrameCount > 0)
823           Объявляет — uint64 FrameIndex = FrameCount;
824           Цикл с условием — while (FrameIndex > 0)
826             Объявляет — const TraceServices::FFrame* FramePtr = FramesProvider.GetFrame(FrameTpe, --FrameIndex);
827             Если (FramePtr && FramePtr->EndTime <= Viewport.GetMaxValidTime())
830               Записывает в MinStartTime значение FramePtr->EndTime - ViewportDuration + AutoScrollViewportOffsetTime
831               Выходит из ближайшего цикла или switch — break;
836           Объявляет — TraceServices::FFrame Frame;
837           Объявляет — const double ViewportCenter = MinStartTime + ViewportDuration / 2;
838           Если (FramesProvider.GetFrameFromTime(FrameTpe, ViewportCenter, Frame))
840             Если (Frame.EndTime > ViewportCenter)
843               Записывает в MinStartTime значение Frame.StartTime - ViewportDuration / 2
850     Вызывает ScrollAtTime(MinStartTime)
851     Записывает в LastAutoScrollTime значение CurrentTime
859 Объявляет — Timing::FTimingViewExtenderTickParams TickParams(*this, Session.Get());
860 Записывает в TickParams.DeltaTime значение InDeltaTime
861 Записывает в TickParams.CurrentTime значение InCurrentTime
863 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
865   Если (Session)
867     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Extender->Tick(*this, *Session.Get());
869     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
872   Вызывает Extender->Tick(TickParams)
875 Если (Session)
877   Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
878     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
880     Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
882       Вызывает Extender->Tick(*CurrentTimingViewSession, *Session.Get())
884     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
888   Вызывает UpdateScrollableTracksOrder()
894 Вызывает Viewport.UpdateLayout()
896 Вызывает TimeRulerTrack->SetSelection(bIsSelecting, SelectionStartTime, SelectionEndTime)
900 Операция — class FTimingTrackUpdateContext : public ITimingTrackUpdateContext { public: explicit FTimingTrackUpdateContext(STimingView* InTimingView, const FGeometry& InGeometry, double InCurrentTime, float InDeltaTime) : TimingView(InTimingView) , Geometry(InGeometry) , CurrentTime(InCurrentTime) , DeltaTime(InDeltaTime) {} virtual const FGeometry& GetGeometry() const override { return Geometry; } virtual const FTimingTrackViewport& GetViewport() const override { return TimingView->GetViewport(); } virtual const FVector2D& GetMousePosition() const override { return TimingView->GetMousePosition(); } virtual const TSharedPtr<const ITimingEvent> GetHoveredEvent() const override { return TimingView->GetHoveredEvent(); } virtual const TSharedPtr<const ITimingEvent> GetSelectedEvent() const override { return TimingView->GetSelectedEvent(); } virtual const TSharedPtr<ITimingEventFilter> GetEventFilter() const override { return TimingView->GetEventFilter(); } virtual const TArray<TUniquePtr<ITimingEventRelation>>& GetCurrentRelations() const override { return TimingView->GetCurrentRelations(); } virtual double GetCurrentTime() const override { return CurrentTime; } virtual float GetDeltaTime() const override { return DeltaTime; } public: STimingView* TimingView; const FGeometry& Geometry; double CurrentTime; float DeltaTime; }
927 Объявляет — FTimingTrackUpdateContext UpdateContext(this, AllottedGeometry, InCurrentTime, InDeltaTime);
934 Объявляет — FStopwatch PreUpdateTracksStopwatch;
935 Вызывает PreUpdateTracksStopwatch.Start()
937 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
939   Если (TrackPtr->IsVisible())
941     Вызывает TrackPtr->PreUpdate(UpdateContext)
945 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
947   Если (TrackPtr->IsVisible())
949     Вызывает TrackPtr->PreUpdate(UpdateContext)
953 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
955   Если (TrackPtr->IsVisible())
957     Вызывает TrackPtr->PreUpdate(UpdateContext)
961 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
963   Если (TrackPtr->IsVisible())
965     Вызывает TrackPtr->PreUpdate(UpdateContext)
969 Вызывает PreUpdateTracksStopwatch.Stop()
970 Вызывает PreUpdateTracksDurationHistory.AddValue(PreUpdateTracksStopwatch.AccumulatedTime)
977 Объявляет — int32 NumVisibleTopDockedTracks = 0;
978 Объявляет — float TopOffset = 0.0f;
979 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
981   Вызывает SetTrackPosY(*TrackPtr, Viewport.GetPosY() + TopOffset)
982   Если (TrackPtr->IsVisible())
984     Обновляет TopOffset операцией += с TrackPtr->GetHeight()
985     Операция — NumVisibleTopDockedTracks++
988 Если (NumVisibleTopDockedTracks > 0)
990   Записывает в bDrawTopSeparatorLine значение true
991   Обновляет TopOffset операцией += с 2.0f
993 Иначе
995   Записывает в bDrawTopSeparatorLine значение false
997 Вызывает Viewport.SetTopOffset(TopOffset)
1003 Объявляет — float BottomOffset = 0.0f;
1004 Объявляет — int32 NumVisibleBottomDockedTracks = 0;
1005 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1007   Если (TrackPtr->IsVisible())
1009     Обновляет BottomOffset операцией += с TrackPtr->GetHeight()
1010     Операция — NumVisibleBottomDockedTracks++
1013 Если (NumVisibleBottomDockedTracks > 0)
1015   Обновляет BottomOffset операцией += с 2.0f
1016   Если (Viewport.GetTopOffset() + BottomOffset > Viewport.GetHeight())
1018     Записывает в BottomOffset значение Viewport.GetHeight() - Viewport.GetTopOffset()
1020   Объявляет — float BottomDockedTrackPosY = Viewport.GetPosY() + Viewport.GetHeight() - BottomOffset + 2.0f;
1021   Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1023     Вызывает SetTrackPosY(*TrackPtr, BottomDockedTrackPosY)
1024     Если (TrackPtr->IsVisible())
1026       Обновляет BottomDockedTrackPosY операцией += с TrackPtr->GetHeight()
1030 Записывает в bDrawBottomSeparatorLine значение (BottomOffset > 0.0f)
1031 Вызывает Viewport.SetBottomOffset(BottomOffset)
1036 Объявляет — float ScrollHeight = 0.0f;
1037 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1039   Если (TrackPtr->IsVisible())
1041     Обновляет ScrollHeight операцией += с TrackPtr->GetHeight()
1044 Обновляет ScrollHeight операцией += с 1.0f
1049 Объявляет — bool bScrollHeightChanged = false;
1050 Если (ScrollHeight != Viewport.GetScrollHeight())
1052   Записывает в bScrollHeightChanged значение true
1053   Вызывает Viewport.SetScrollHeight(ScrollHeight)
1054   Вызывает UpdateVerticalScrollBar()
1058 Вызывает VerticalScrollBar->SetPadding(FMargin(0.0f, Viewport.GetPosY() + TopOffset + 2.0f, 0.0f, BottomOffset + HorizontalScrollBarHeight))
1062 Объявляет — TSharedPtr<FBaseTimingTrack> PinnedTrack;
1063 Объявляет — float InitialPinnedTrackPosY = 0.0f;
1064 Если (SelectedTrack.IsValid() && SelectedTrack->IsVisible() && DelayedVisibleTrackCounter <= 0)
1066   Если (ScrollableTracks.Contains(SelectedTrack))
1068     Записывает в PinnedTrack значение SelectedTrack
1069     Записывает в InitialPinnedTrackPosY значение PinnedTrack->GetPosY()
1074 Вызывает UpdatePositionForScrollableTracks()
1077 Если (PinnedTrack.IsValid())
1079   Объявляет — const float InitialScrollPosY = Viewport.GetScrollPosY();
1080   Объявляет — const float AdjustmentDY = LastScrollPosY - InitialScrollPosY + InitialPinnedTrackPosY - PinnedTrack->GetPosY();
1081   Объявляет — const float NewScrollPosY = InitialScrollPosY - AdjustmentDY;
1082   Если (!FMath::IsNearlyZero(AdjustmentDY, 0.5f))
1084     Обновляет ViewportScrollPosYOnButtonDown операцией -= с AdjustmentDY
1085     Вызывает ScrollAtPosY(NewScrollPosY)
1086     Вызывает UpdatePositionForScrollableTracks()
1091 Если (DelayedVisibleTrackCounter > 0)
1093   Если (DelayedVisibleTrack.IsValid() && DelayedVisibleTrack->IsVisible() && DelayedVisibleTrack->GetLocation() == ETimingTrackLocation::Scrollable)
1097     Объявляет — float PreviousScrollPosY = Viewport.GetScrollPosY();
1100     Объявляет — const float TrackHeight = DelayedVisibleTrack->GetHeight();
1101     Объявляет — const float TopScrollY = DelayedVisibleTrack->GetPosY() + Viewport.GetScrollPosY() - Viewport.GetTopOffset() - Viewport.GetPosY();
1102     Объявляет — const float ScrollableAreaHeight = Viewport.GetScrollableAreaHeight();
1103     Вызывает BringIntoViewY(TopScrollY - ScrollableAreaHeight * 0.1f, TopScrollY + TrackHeight + ScrollableAreaHeight * 0.2f)
1106     Вызывает BringIntoViewY(TopScrollY, TopScrollY + TrackHeight)
1108     Если (DelayedVisibleTrackLaneDepth >= 0)
1111       Объявляет — const float LaneHeight = Viewport.GetLayout().EventH + Viewport.GetLayout().EventDY;
1112       Объявляет — const float ScrollY = TopScrollY + float(DelayedVisibleTrackLaneDepth) * LaneHeight;
1113       Вызывает BringIntoViewY(ScrollY - ScrollableAreaHeight * 0.1f, ScrollY + LaneHeight + ScrollableAreaHeight * 0.2f)
1116     Вызывает UpdatePositionForScrollableTracks()
1118     Если (FMath::IsNearlyZero(Viewport.GetScrollPosY() - PreviousScrollPosY, 0.5f) && FMath::IsNearlyZero(Viewport.GetScrollHeight() - DelayedVisibleTrackLastScrollHeight, 0.5f))
1121       Если (--DelayedVisibleTrackCounter == 0)
1123         Вызывает DelayedVisibleTrack.Reset()
1126     Иначе
1128       Записывает в DelayedVisibleTrackCounter значение 3
1129       Записывает в DelayedVisibleTrackLastScrollHeight значение Viewport.GetScrollHeight()
1132   Иначе
1134     Вызывает DelayedVisibleTrack.Reset()
1135     Записывает в DelayedVisibleTrackCounter значение 0
1140 Если (!bIsPanning && DelayedVisibleTrackCounter <= 0)
1142   Объявляет — const float DY = Viewport.GetScrollHeight() - Viewport.GetScrollableAreaHeight();
1143   Объявляет — const float MinY = FMath::Min(DY, 0.0f);
1144   Объявляет — const float MaxY = DY - MinY;
1146   Объявляет — float ScrollPosY = Viewport.GetScrollPosY();
1148   Если (ScrollPosY < MinY)
1150     Если (bScrollHeightChanged || Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
1152       Записывает в ScrollPosY значение MinY
1154     Иначе
1156       Объявляет — constexpr float U = 0.5f;
1157       Записывает в ScrollPosY значение ScrollPosY * U + (1.0f - U) * MinY
1158       Если (FMath::IsNearlyEqual(ScrollPosY, MinY, 0.5f))
1160         Записывает в ScrollPosY значение MinY
1164   Иначе
1164     Если (ScrollPosY > MaxY)
1166       Если (bScrollHeightChanged || Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
1168         Записывает в ScrollPosY значение MaxY
1170       Иначе
1172         Объявляет — constexpr float U = 0.5f;
1173         Записывает в ScrollPosY значение ScrollPosY * U + (1.0f - U) * MaxY
1174         Если (FMath::IsNearlyEqual(ScrollPosY, MaxY, 0.5f))
1176           Записывает в ScrollPosY значение MaxY
1179       Если (ScrollPosY < MinY)
1181         Записывает в ScrollPosY значение MinY
1185   Если (ScrollPosY != Viewport.GetScrollPosY())
1187     Вызывает ScrollAtPosY(ScrollPosY)
1188     Вызывает UpdatePositionForScrollableTracks()
1192 Записывает в LastScrollPosY значение Viewport.GetScrollPosY()
1198 Объявляет — FStopwatch UpdateTracksStopwatch;
1199 Вызывает UpdateTracksStopwatch.Start()
1201 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1203   Если (TrackPtr->IsVisible())
1205     Вызывает TrackPtr->Update(UpdateContext)
1209 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1211   Если (TrackPtr->IsVisible())
1213     Вызывает TrackPtr->Update(UpdateContext)
1217 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1219   Если (TrackPtr->IsVisible())
1221     Вызывает TrackPtr->Update(UpdateContext)
1225 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1227   Если (TrackPtr->IsVisible())
1229     Вызывает TrackPtr->Update(UpdateContext)
1233 Вызывает UpdateTracksStopwatch.Stop()
1234 Вызывает UpdateTracksDurationHistory.AddValue(UpdateTracksStopwatch.AccumulatedTime)
1239 Объявляет — FStopwatch PostUpdateTracksStopwatch;
1240 Вызывает PostUpdateTracksStopwatch.Start()
1242 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1244   Если (TrackPtr->IsVisible())
1246     Вызывает TrackPtr->PostUpdate(UpdateContext)
1250 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1252   Если (TrackPtr->IsVisible())
1254     Вызывает TrackPtr->PostUpdate(UpdateContext)
1258 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1260   Если (TrackPtr->IsVisible())
1262     Вызывает TrackPtr->PostUpdate(UpdateContext)
1266 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1268   Если (TrackPtr->IsVisible())
1270     Вызывает TrackPtr->PostUpdate(UpdateContext)
1274 Вызывает PostUpdateTracksStopwatch.Stop()
1275 Вызывает PostUpdateTracksDurationHistory.AddValue(PostUpdateTracksStopwatch.AccumulatedTime)
1279 Вызывает Tooltip.Update()
1280 Если (!MousePosition.IsZero())
1282   Вызывает Tooltip.SetPosition(MousePosition, 0.0f, Viewport.GetWidth() - 12.0f, Viewport.GetPosY(), Viewport.GetPosY() + Viewport.GetHeight() - 12.0f)
1290 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1292   Если (TrackPtr->IsVisible())
1294     Вызывает TrackPtr->SetHoveredState(false)
1295     Вызывает TrackPtr->SetSelectedFlag(false)
1298 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1300   Если (TrackPtr->IsVisible())
1302     Вызывает TrackPtr->SetHoveredState(false)
1303     Вызывает TrackPtr->SetSelectedFlag(false)
1306 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1308   Если (TrackPtr->IsVisible())
1310     Вызывает TrackPtr->SetHoveredState(false)
1311     Вызывает TrackPtr->SetSelectedFlag(false)
1314 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1316   Если (TrackPtr->IsVisible())
1318     Вызывает TrackPtr->SetHoveredState(false)
1319     Вызывает TrackPtr->SetSelectedFlag(false)
1324 Если (HoveredTrack.IsValid())
1326   Вызывает HoveredTrack->SetHoveredState(true)
1330 Если (SelectedTrack.IsValid())
1332   Вызывает SelectedTrack->SetSelectedFlag(true)
1337 Вызывает Viewport.ResetDirtyFlags()
1339 Если (bBringSelectedEventIntoViewVerticallyOnNextTick && SelectedEvent.IsValid())
1341   Если (SelectedEvent->GetTrack()->GetLocation() == ETimingTrackLocation::Scrollable)
1343     Вызывает BringScrollableTrackIntoView(*SelectedEvent->GetTrack())
1347 Записывает в bBringSelectedEventIntoViewVerticallyOnNextTick значение false
1349 Вызывает TickStopwatch.Stop()
1350 Вызывает TickDurationHistory.AddValue(TickStopwatch.AccumulatedTime)
```

<a id="sym-981830"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::FTimingTrackUpdateContext

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 903 · function

```
UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::FTimingTrackUpdateContext(STimingView * InTimingView,const FGeometry & InGeometry,double InCurrentTime,float InDeltaTime)
```

AST · строки 903–908

```
904 Инициализирует — : TimingView(InTimingView) , Geometry(InGeometry) , CurrentTime(InCurrentTime) , DeltaTime(InDeltaTime)
908 Пустое тело функции.
```

<a id="sym-981831"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetGeometry

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 910 · function

```
const FGeometry & UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetGeometry() const
```

Границы Ctags · строки 910–910

```
910 Возвращает Geometry
```

<a id="sym-981832"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetViewport

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 911 · function

```
const FTimingTrackViewport & UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetViewport() const
```

Возвращает результат TimingView->GetViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 911–911

```
911 Возвращает TimingView->GetViewport()
```

<a id="sym-981833"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetMousePosition

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 912 · function

```
const FVector2D & UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetMousePosition() const
```

Возвращает результат TimingView->GetMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 912–912

```
912 Возвращает TimingView->GetMousePosition()
```

<a id="sym-981834"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetHoveredEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 913 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetHoveredEvent() const
```

Возвращает результат TimingView->GetHoveredEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–913

```
913 Возвращает TimingView->GetHoveredEvent()
```

<a id="sym-981835"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetSelectedEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 914 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetSelectedEvent() const
```

Возвращает результат TimingView->GetSelectedEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–914

```
914 Возвращает TimingView->GetSelectedEvent()
```

<a id="sym-981836"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 915 · function

```
const TSharedPtr<ITimingEventFilter> UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetEventFilter() const
```

Возвращает результат TimingView->GetEventFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–915

```
915 Возвращает TimingView->GetEventFilter()
```

<a id="sym-981837"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetCurrentRelations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 916 · function

```
const TArray<TUniquePtr<ITimingEventRelation>> & UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetCurrentRelations() const
```

Возвращает результат TimingView->GetCurrentRelations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 916–916

```
916 Возвращает TimingView->GetCurrentRelations()
```

<a id="sym-981838"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetCurrentTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 917 · function

```
double UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetCurrentTime() const
```

AST · строки 917–917

```
917 Возвращает CurrentTime
```

<a id="sym-981839"></a>

## UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetDeltaTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 918 · function

```
float UE::Insights::TimingProfiler::STimingView::Tick::FTimingTrackUpdateContext::GetDeltaTime() const
```

AST · строки 918–918

```
918 Возвращает DeltaTime
```

<a id="sym-981840"></a>

## UE::Insights::TimingProfiler::STimingView::UpdatePositionForScrollableTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1355 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdatePositionForScrollableTracks()
```

AST · строки 1355–1367

```
1358 Объявляет — float ScrollableTrackPosY = Viewport.GetPosY() + Viewport.GetTopOffset() - Viewport.GetScrollPosY();
1359 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1361   Вызывает SetTrackPosY(*TrackPtr, ScrollableTrackPosY)
1362   Если (TrackPtr->IsVisible())
1364     Обновляет ScrollableTrackPosY операцией += с TrackPtr->GetHeight()
```

<a id="sym-981841"></a>

## UE::Insights::TimingProfiler::STimingView::SetTrackPosY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1371 · function

```
void UE::Insights::TimingProfiler::STimingView::SetTrackPosY(FBaseTimingTrack & Track,float TrackPosY) const
```

AST · строки 1371–1375

```
1373 Вызывает Track.SetPosY(TrackPosY)
1374 Вызывает Track.UpdateChildTracksPosY(Viewport.GetLayout())
```

<a id="sym-981842"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1379 · function

```
int32 UE::Insights::TimingProfiler::STimingView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 1379–1990

```
1381 Объявляет — FStopwatch Stopwatch;
1382 Вызывает Stopwatch.Start()
1384 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
1385 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1386 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, DrawEffects, OutDrawElements, LayerId);
1388 Ветка препроцессора — #if 0 // Enabling this may further increase UI performance (TODO: profile if this is really needed again).
1390   Вызывает OutDrawElements.GetRootDrawLayer().DrawElements.Reserve(50000)
1393 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1394 Объявляет — const float FontScale = AllottedGeometry.Scale;
1396 Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.GetLocalSize().X);
1397 Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
1399 Ветка препроцессора — #if 0 // Enabling this may further increase UI performance (TODO: profile if this is really needed again).
1401   Объявляет — static bool bWarmingUp = false;
1402   Если (!bWarmingUp)
1404     Записывает в bWarmingUp значение true
1406     Объявляет — FRandomStream RandomStream(0);
1407     Объявляет — const int32 Count = 1'000'000;
1408     Цикл — for (int32 Index = 0; Index < Count; ++Index)
1410       Объявляет — float X = ViewWidth * RandomStream.GetFraction();
1411       Объявляет — float Y = ViewHeight * RandomStream.GetFraction();
1412       Объявляет — FLinearColor Color(RandomStream.GetFraction(), RandomStream.GetFraction(), RandomStream.GetFraction(), 1.0f);
1413       Вызывает DrawContext.DrawBox(X, Y, 1.0f, 1.0f, WhiteBrush, Color)
1415     Операция — LayerId++
1416     Операция — LayerId++
1422 Операция — class FTimingTrackDrawContext : public ITimingTrackDrawContext { public: explicit FTimingTrackDrawContext(const STimingView* InTimingView, FDrawContext& InDrawContext, const FTimingViewDrawHelper& InHelper) : TimingView(InTimingView) , DrawContext(InDrawContext) , Helper(InHelper) {} virtual const FTimingTrackViewport& GetViewport() const override { return TimingView->GetViewport(); } virtual const FVector2D& GetMousePosition() const override { return TimingView->GetMousePosition(); } virtual const TSharedPtr<const ITimingEvent> GetHoveredEvent() const override { return TimingView->GetHoveredEvent(); } virtual const TSharedPtr<const ITimingEvent> GetSelectedEvent() const override { return TimingView->GetSelectedEvent(); } virtual const TSharedPtr<ITimingEventFilter> GetEventFilter() const override { return TimingView->GetEventFilter(); } virtual FDrawContext& GetDrawContext() const override { return DrawContext; } virtual const ITimingViewDrawHelper& GetHelper() const override { return Helper; } public: const STimingView* TimingView; FDrawContext& DrawContext; const FTimingViewDrawHelper& Helper; }
1445 Объявляет — FTimingViewDrawHelper Helper(DrawContext, Viewport);
1446 Объявляет — FTimingTrackDrawContext TimingDrawContext(this, DrawContext, Helper);
1451 Вызывает Helper.DrawBackground()
1456 Объявляет — FStopwatch PreDrawTracksStopwatch;
1457 Вызывает PreDrawTracksStopwatch.Start()
1459 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1461   Если (TrackPtr->IsVisible())
1463     Вызывает TrackPtr->PreDraw(TimingDrawContext)
1467 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1469   Если (TrackPtr->IsVisible())
1471     Вызывает TrackPtr->PreDraw(TimingDrawContext)
1475 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1477   Если (TrackPtr->IsVisible())
1479     Вызывает TrackPtr->PreDraw(TimingDrawContext)
1483 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1485   Если (TrackPtr->IsVisible())
1487     Вызывает TrackPtr->PreDraw(TimingDrawContext)
1491 Вызывает PreDrawTracksStopwatch.Stop()
1492 Вызывает PreDrawTracksDurationHistory.AddValue(PreDrawTracksStopwatch.AccumulatedTime)
1495 Объявляет — const FVector2f Position = FVector2f(AllottedGeometry.GetAbsolutePosition());
1496 Объявляет — const float Scale = AllottedGeometry.GetAccumulatedLayoutTransform().GetScale();
1501 Объявляет — FStopwatch DrawTracksStopwatch;
1502 Вызывает DrawTracksStopwatch.Start()
1504 Вызывает Helper.BeginDrawTracks()
1508 Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetTopOffset();
1509 Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
1512 Объявляет — const float L = Position.X;
1513 Объявляет — const float R = Position.X + Viewport.GetWidth() * Scale;
1514 Объявляет — const float T = Position.Y + TopY * Scale;
1515 Объявляет — const float B = Position.Y + BottomY * Scale;
1516 Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
1517 Вызывает DrawContext.ElementList.PushClip(ClipZone)
1520 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1522   Если (TrackPtr->IsVisible())
1524     Если (TrackPtr->GetPosY() + TrackPtr->GetHeight() <= TopY)
1526       Переходит к следующей итерации — continue;
1528     Если (TrackPtr->GetPosY() >= BottomY)
1530       Выходит из ближайшего цикла или switch — break;
1532     Вызывает TrackPtr->Draw(TimingDrawContext)
1537 Объявляет — const FTimingViewDrawHelper& TimingHelper = *static_cast<const FTimingViewDrawHelper*>(&TimingDrawContext.GetHelper());
1538 Вызывает TimingHelper.DrawRelations(CurrentRelations, ITimingEventRelation::EDrawFilter::BetweenScrollableTracks)
1540 Вызывает DrawContext.ElementList.PopClip()
1545 Объявляет — const float TopY = Viewport.GetPosY();
1546 Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetTopOffset();
1549 Объявляет — const float L = Position.X;
1550 Объявляет — const float R = Position.X + Viewport.GetWidth() * Scale;
1551 Объявляет — const float T = Position.Y + TopY * Scale;
1552 Объявляет — const float B = Position.Y + BottomY * Scale;
1553 Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
1554 Вызывает DrawContext.ElementList.PushClip(ClipZone)
1557 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1559   Если (TrackPtr->IsVisible())
1561     Вызывает TrackPtr->Draw(TimingDrawContext)
1565 Если (bDrawTopSeparatorLine)
1568   Вызывает DrawContext.DrawBox(0.0f, BottomY - 2.0f, Viewport.GetWidth(), 2.0f, WhiteBrush, FLinearColor(0.01f, 0.01f, 0.01f, 1.0f))
1569   Операция — ++DrawContext.LayerId
1572 Вызывает DrawContext.ElementList.PopClip()
1577 Объявляет — const float TopY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
1578 Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight();
1581 Объявляет — const float L = Position.X;
1582 Объявляет — const float R = Position.X + Viewport.GetWidth() * Scale;
1583 Объявляет — const float T = Position.Y + TopY * Scale;
1584 Объявляет — const float B = Position.Y + BottomY * Scale;
1585 Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
1586 Вызывает DrawContext.ElementList.PushClip(ClipZone)
1589 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1591   Если (TrackPtr->IsVisible())
1593     Вызывает TrackPtr->Draw(TimingDrawContext)
1597 Если (bDrawBottomSeparatorLine)
1600   Вызывает DrawContext.DrawBox(0.0f, TopY, Viewport.GetWidth(), 2.0f, WhiteBrush, FLinearColor(0.01f, 0.01f, 0.01f, 1.0f))
1601   Операция — ++DrawContext.LayerId
1604 Вызывает DrawContext.ElementList.PopClip()
1608 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1610   Если (TrackPtr->IsVisible())
1612     Вызывает TrackPtr->Draw(TimingDrawContext)
1616 Вызывает Helper.EndDrawTracks()
1618 Вызывает DrawTracksStopwatch.Stop()
1619 Вызывает DrawTracksDurationHistory.AddValue(DrawTracksStopwatch.AccumulatedTime)
1625 Если (ITimingEvent::AreValidAndEquals(SelectedEvent, HoveredEvent))
1627   Объявляет — const TSharedRef<const FBaseTimingTrack> TrackPtr = SelectedEvent->GetTrack();
1630   Если (TrackPtr->IsVisible())
1632     Вызывает SelectedEvent->GetTrack()->DrawEvent(TimingDrawContext, *SelectedEvent, EDrawEventMode::SelectedAndHovered)
1635 Иначе
1638   Если (SelectedEvent.IsValid())
1640     Объявляет — const TSharedRef<const FBaseTimingTrack> TrackPtr = SelectedEvent->GetTrack();
1641     Если (TrackPtr->IsVisible())
1643       Вызывает SelectedEvent->GetTrack()->DrawEvent(TimingDrawContext, *SelectedEvent, EDrawEventMode::Selected)
1648   Если (HoveredEvent.IsValid())
1650     Объявляет — const TSharedRef<const FBaseTimingTrack> TrackPtr = HoveredEvent->GetTrack();
1651     Если (TrackPtr->IsVisible())
1653       Вызывает HoveredEvent->GetTrack()->DrawEvent(TimingDrawContext, *HoveredEvent, EDrawEventMode::Hovered)
1659 Вызывает FDrawHelpers::DrawTimeRangeSelection(DrawContext, Viewport, SelectionStartTime, SelectionEndTime, WhiteBrush, MainFont)
1664 Объявляет — FStopwatch PostDrawTracksStopwatch;
1665 Вызывает PostDrawTracksStopwatch.Start()
1667 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
1669   Если (TrackPtr->IsVisible())
1671     Вызывает TrackPtr->PostDraw(TimingDrawContext)
1675 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
1677   Если (TrackPtr->IsVisible())
1679     Вызывает TrackPtr->PostDraw(TimingDrawContext)
1683 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
1685   Если (TrackPtr->IsVisible())
1687     Вызывает TrackPtr->PostDraw(TimingDrawContext)
1691 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
1693   Если (TrackPtr->IsVisible())
1695     Вызывает TrackPtr->PostDraw(TimingDrawContext)
1699 Вызывает PostDrawTracksStopwatch.Stop()
1700 Вызывает PostDrawTracksDurationHistory.AddValue(PostDrawTracksStopwatch.AccumulatedTime)
1706 Объявляет — bool bIsClipZoneSet = false;
1707 Если (GraphTrack->IsVisible() && GraphTrack->GetLocation() == ETimingTrackLocation::TopDocked)
1711   Объявляет — const float TopY = GraphTrack->GetPosY() + GraphTrack->GetHeight();
1712   Объявляет — const float BottomY = Viewport.GetPosY() + Viewport.GetHeight();
1714   Объявляет — const float L = Position.X;
1715   Объявляет — const float R = Position.X + Viewport.GetWidth() * Scale;
1716   Объявляет — const float T = Position.Y + TopY * Scale;
1717   Объявляет — const float B = Position.Y + BottomY * Scale;
1718   Объявляет — const FSlateClippingZone ClipZone(FSlateRect(L, T, R, B));
1719   Вызывает DrawContext.ElementList.PushClip(ClipZone)
1720   Записывает в bIsClipZoneSet значение true
1723 Объявляет — const FTimingViewDrawHelper& TimingHelper = *static_cast<const FTimingViewDrawHelper*>(&TimingDrawContext.GetHelper());
1724 Вызывает TimingHelper.DrawRelations(CurrentRelations, ITimingEventRelation::EDrawFilter::BetweenDockedTracks)
1726 Если (bIsClipZoneSet)
1728   Вызывает DrawContext.ElementList.PopClip()
1734 Вызывает Tooltip.Draw(DrawContext)
1736 Объявляет — const FLinearColor BackgroundColor = FSlateColor(EStyleColor::Panel).GetSpecifiedColor();
1739 Вызывает DrawContext.DrawBox(0.0f, 0.0f, ViewWidth, Viewport.GetPosY(), WhiteBrush, BackgroundColor)
1743 Объявляет — const float ScrollBarHeight = Viewport.GetScrollableAreaHeight();
1744 Если (ScrollBarHeight > 0)
1746   Объявляет — constexpr float ScrollBarWidth = 12.0f;
1747   Объявляет — const float ScrollBarPosX = ViewWidth - ScrollBarWidth;
1748   Объявляет — const float ScrollBarPosY = Viewport.GetPosY() + Viewport.GetTopOffset();
1749   Вызывает DrawContext.DrawBox(ScrollBarPosX, ScrollBarPosY, ScrollBarWidth, ScrollBarHeight, WhiteBrush, BackgroundColor)
1754 Объявляет — const float ScrollBarWidth = ViewWidth;
1755 Объявляет — constexpr float ScrollBarHeight = 12.0f;
1756 Объявляет — constexpr float ScrollBarPosX = 0.0f;
1757 Объявляет — const float ScrollBarPosY = ViewHeight - ScrollBarHeight;
1758 Вызывает DrawContext.DrawBox(ScrollBarPosX, ScrollBarPosY, ScrollBarWidth, ScrollBarHeight, WhiteBrush, BackgroundColor)
1764 Объявляет — constexpr float OverscrollLineSize = 1.0f;
1765 Объявляет — constexpr int32 OverscrollLineCount = 8;
1767 Если (OverscrollLeft > 0.0f)
1770   Объявляет — const float OverscrollLineY = Viewport.GetPosY();
1771   Объявляет — const float OverscrollLineH = Viewport.GetHeight();
1772   Цикл — for (int32 LineIndex = 0; LineIndex < OverscrollLineCount; ++LineIndex)
1774     Объявляет — const float Opacity = OverscrollLeft * static_cast<float>(OverscrollLineCount - LineIndex) / static_cast<float>(OverscrollLineCount);
1775     Вызывает DrawContext.DrawBox(static_cast<float>(LineIndex) * OverscrollLineSize, OverscrollLineY, OverscrollLineSize, OverscrollLineH, WhiteBrush, FLinearColor(1.0f, 0.1f, 0.1f, Opacity))
1778 Если (OverscrollRight > 0.0f)
1780   Объявляет — const float OverscrollLineY = Viewport.GetPosY();
1781   Объявляет — const float OverscrollLineH = Viewport.GetHeight();
1782   Цикл — for (int32 LineIndex = 0; LineIndex < OverscrollLineCount; ++LineIndex)
1784     Объявляет — const float Opacity = OverscrollRight * static_cast<float>(OverscrollLineCount - LineIndex) / static_cast<float>(OverscrollLineCount);
1785     Вызывает DrawContext.DrawBox(ViewWidth - static_cast<float>(1 + LineIndex) * OverscrollLineSize, OverscrollLineY, OverscrollLineSize, OverscrollLineH, WhiteBrush, FLinearColor(1.0f, 0.1f, 0.1f, Opacity))
1788 Если (OverscrollTop > 0.0f)
1790   Объявляет — const float OverscrollLineY = Viewport.GetPosY() + Viewport.GetTopOffset();
1791   Цикл — for (int32 LineIndex = 0; LineIndex < OverscrollLineCount; ++LineIndex)
1793     Объявляет — const float Opacity = OverscrollTop * static_cast<float>(OverscrollLineCount - LineIndex) / static_cast<float>(OverscrollLineCount);
1794     Вызывает DrawContext.DrawBox(0.0f, OverscrollLineY + static_cast<float>(LineIndex) * OverscrollLineSize, ViewWidth, OverscrollLineSize, WhiteBrush, FLinearColor(1.0f, 0.1f, 0.1f, Opacity))
1797 Если (OverscrollBottom > 0.0f)
1799   Объявляет — const float OverscrollLineY = Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset();
1800   Цикл — for (int32 LineIndex = 0; LineIndex < OverscrollLineCount; ++LineIndex)
1802     Объявляет — const float Opacity = OverscrollBottom * static_cast<float>(OverscrollLineCount - LineIndex) / static_cast<float>(OverscrollLineCount);
1803     Вызывает DrawContext.DrawBox(0.0f, OverscrollLineY - static_cast<float>(1 + LineIndex) * OverscrollLineSize, ViewWidth, OverscrollLineSize, WhiteBrush, FLinearColor(1.0f, 0.1f, 0.1f, Opacity))
1809 Объявляет — const bool bShouldDisplayDebugInfo = FInsightsManager::Get()->IsDebugInfoEnabled();
1810 Если (bShouldDisplayDebugInfo)
1812   Объявляет — const FSlateFontInfo& SummaryFont = MainFont;
1814   Объявляет — const float MaxFontCharHeight = static_cast<float>(FontMeasureService->Measure(TEXT("!"), SummaryFont, FontScale).Y / FontScale);
1815   Объявляет — const float DbgDY = MaxFontCharHeight;
1817   Объявляет — const float DbgW = 320.0f;
1818   Объявляет — const float DbgH = DbgDY * 9.0f + 3.0f;
1819   Объявляет — const float DbgX = ViewWidth - DbgW - 20.0f;
1820   Объявляет — float DbgY = Viewport.GetPosY() + Viewport.GetTopOffset() + 10.0f;
1822   Операция — DrawContext.LayerId++
1824   Вызывает DrawContext.DrawBox(DbgX - 2.0f, DbgY - 2.0f, DbgW, DbgH, WhiteBrush, FLinearColor(1.0f, 1.0f, 1.0f, 0.9f))
1825   Операция — DrawContext.LayerId++
1827   Объявляет — FLinearColor DbgTextColor(0.0f, 0.0f, 0.0f, 0.9f);
1833   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
1834   Объявляет — const uint64 OnPaintDeltaTime = CurrentTime - LastOnPaintTime;
1835   Записывает в LastOnPaintTime значение CurrentTime
1836   Вызывает OnPaintDeltaTimeHistory.AddValue(OnPaintDeltaTime)
1837   Объявляет — const uint64 AvgOnPaintDeltaTime = OnPaintDeltaTimeHistory.ComputeAverage();
1838   Объявляет — const uint64 AvgOnPaintDeltaTimeMs = FStopwatch::Cycles64ToMilliseconds(AvgOnPaintDeltaTime);
1839   Объявляет — const double AvgOnPaintFps = AvgOnPaintDeltaTimeMs != 0 ? 1.0 / FStopwatch::Cycles64ToSeconds(AvgOnPaintDeltaTime) : 0.0;
1841   Объявляет — const uint64 AvgPreDrawTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(PreDrawTracksDurationHistory.ComputeAverage());
1842   Объявляет — const uint64 AvgDrawTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(DrawTracksDurationHistory.ComputeAverage());
1843   Объявляет — const uint64 AvgPostDrawTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(PostDrawTracksDurationHistory.ComputeAverage());
1844   Объявляет — const uint64 AvgTotalDrawDurationMs = FStopwatch::Cycles64ToMilliseconds(TotalDrawDurationHistory.ComputeAverage());
1846   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("D: %" UINT64_FMT " ms + %" UINT64_FMT " ms + %" UINT64_FMT " ms + %" UINT64_FMT " ms = %" UINT64_FMT " ms | + %" UINT64_FMT " ms = %" UINT64_FMT " ms (%" INT64_FMT " fps)"), AvgPreDrawTracksDurationMs, // pre-draw tracks time AvgDrawTracksDurationMs, // draw tracks time AvgPostDrawTracksDurationMs, // post-draw tracks time AvgTotalDrawDurationMs - AvgPreDrawTracksDurationMs - AvgDrawTracksDurationMs - AvgPostDrawTracksDurationMs, // other draw code AvgTotalDrawDurationMs, AvgOnPaintDeltaTimeMs - AvgTotalDrawDurationMs, // other overhead to OnPaint calls AvgOnPaintDeltaTimeMs, // average time between two OnPaint calls FMath::RoundToInt(AvgOnPaintFps)), // framerate of OnPaint calls SummaryFont, DbgTextColor )
1860   Обновляет DbgY операцией += с DbgDY
1865   Объявляет — const uint64 AvgPreUpdateTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(PreUpdateTracksDurationHistory.ComputeAverage());
1866   Объявляет — const uint64 AvgUpdateTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(UpdateTracksDurationHistory.ComputeAverage());
1867   Объявляет — const uint64 AvgPostUpdateTracksDurationMs = FStopwatch::Cycles64ToMilliseconds(PostUpdateTracksDurationHistory.ComputeAverage());
1868   Объявляет — const uint64 AvgTickDurationMs = FStopwatch::Cycles64ToMilliseconds(TickDurationHistory.ComputeAverage());
1870   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U avg: %llu ms + %llu ms + %llu ms + %llu ms = %llu ms"), AvgPreUpdateTracksDurationMs, AvgUpdateTracksDurationMs, AvgPostUpdateTracksDurationMs, AvgTickDurationMs - AvgPreUpdateTracksDurationMs - AvgUpdateTracksDurationMs - AvgPostUpdateTracksDurationMs, AvgTickDurationMs), SummaryFont, DbgTextColor )
1881   Обновляет DbgY операцией += с DbgDY
1886   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Format(TEXT("{0} events : {1} ({2}) boxes, {3} borders, {4} texts"), { FText::AsNumber(Helper.GetNumEvents()).ToString(), FText::AsNumber(Helper.GetNumDrawBoxes()).ToString(), FText::AsPercent((double)Helper.GetNumDrawBoxes() / (Helper.GetNumDrawBoxes() + Helper.GetNumMergedBoxes())).ToString(), FText::AsNumber(Helper.GetNumDrawBorders()).ToString(), FText::AsNumber(Helper.GetNumDrawTexts()).ToString(), //OutDrawElements.GetRootDrawLayer().GetElementCount(), }), SummaryFont, DbgTextColor )
1900   Обновляет DbgY операцией += с DbgDY
1905   Если (MarkersTrack->IsVisible())
1907     Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Format(TEXT("{0} logs : {1} boxes, {2} texts"), { FText::AsNumber(MarkersTrack->GetNumLogMessages()).ToString(), FText::AsNumber(MarkersTrack->GetNumBoxes()).ToString(), FText::AsNumber(MarkersTrack->GetNumTexts()).ToString(), }), SummaryFont, DbgTextColor )
1918     Обновляет DbgY операцией += с DbgDY
1924   Если (GraphTrack)
1926     Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Format(TEXT("{0} events : {1} points, {2} lines, {3} boxes"), { FText::AsNumber(GraphTrack->GetNumAddedEvents()).ToString(), FText::AsNumber(GraphTrack->GetNumDrawPoints()).ToString(), FText::AsNumber(GraphTrack->GetNumDrawLines()).ToString(), FText::AsNumber(GraphTrack->GetNumDrawBoxes()).ToString(), }), SummaryFont, DbgTextColor )
1938     Обновляет DbgY операцией += с DbgDY
1944   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("SX: %g, ST: %g, ET: %s"), Viewport.GetScaleX(), Viewport.GetStartTime(), *FormatTimeAuto(Viewport.GetMaxValidTime())), SummaryFont, DbgTextColor )
1953   Обновляет DbgY операцией += с DbgDY
1958   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("Y: %.2f, H: %g, VH: %g"), Viewport.GetScrollPosY(), Viewport.GetScrollHeight(), Viewport.GetHeight()), SummaryFont, DbgTextColor )
1967   Обновляет DbgY операцией += с DbgDY
1972   Объявляет — FString InputStr = FString::Printf(TEXT("(%.0f, %.0f)"), MousePosition.X, MousePosition.Y);
1973   Если (bIsSpaceBarKeyPressed)
1973     Обновляет InputStr операцией += с " Space"
1974   Если (bIsLMB_Pressed)
1974     Обновляет InputStr операцией += с " LMB"
1975   Если (bIsRMB_Pressed)
1975     Обновляет InputStr операцией += с " RMB"
1976   Если (bIsPanning)
1976     Обновляет InputStr операцией += с " Panning"
1977   Если (bIsSelecting)
1977     Обновляет InputStr операцией += с " Selecting"
1978   Если (bIsDragging)
1978     Обновляет InputStr операцией += с " Dragging"
1979   Если (TimeRulerTrack->IsScrubbing())
1979     Обновляет InputStr операцией += с " Scrubbing"
1980   Вызывает DrawContext.DrawText(DbgX, DbgY, InputStr, SummaryFont, DbgTextColor)
1981   Обновляет DbgY операцией += с DbgDY
1986 Вызывает Stopwatch.Stop()
1987 Вызывает TotalDrawDurationHistory.AddValue(Stopwatch.AccumulatedTime)
1989 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-981843"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::FTimingTrackDrawContext

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1425 · function

```
UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::FTimingTrackDrawContext(const STimingView * InTimingView,FDrawContext & InDrawContext,const FTimingViewDrawHelper & InHelper)
```

AST · строки 1425–1429

```
1426 Инициализирует — : TimingView(InTimingView) , DrawContext(InDrawContext) , Helper(InHelper)
1429 Пустое тело функции.
```

<a id="sym-981844"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetViewport

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1431 · function

```
const FTimingTrackViewport & UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetViewport() const
```

Возвращает результат TimingView->GetViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1431–1431

```
1431 Возвращает TimingView->GetViewport()
```

<a id="sym-981845"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetMousePosition

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1432 · function

```
const FVector2D & UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetMousePosition() const
```

Возвращает результат TimingView->GetMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1432–1432

```
1432 Возвращает TimingView->GetMousePosition()
```

<a id="sym-981846"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetHoveredEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1433 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetHoveredEvent() const
```

Возвращает результат TimingView->GetHoveredEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1433

```
1433 Возвращает TimingView->GetHoveredEvent()
```

<a id="sym-981847"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetSelectedEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1434 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetSelectedEvent() const
```

Возвращает результат TimingView->GetSelectedEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1434

```
1434 Возвращает TimingView->GetSelectedEvent()
```

<a id="sym-981848"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1435 · function

```
const TSharedPtr<ITimingEventFilter> UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetEventFilter() const
```

Возвращает результат TimingView->GetEventFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1435

```
1435 Возвращает TimingView->GetEventFilter()
```

<a id="sym-981849"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetDrawContext

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1436 · function

```
FDrawContext & UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetDrawContext() const
```

Границы Ctags · строки 1436–1436

```
1436 Возвращает DrawContext
```

<a id="sym-981850"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetHelper

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1437 · function

```
const ITimingViewDrawHelper & UE::Insights::TimingProfiler::STimingView::OnPaint::FTimingTrackDrawContext::GetHelper() const
```

Границы Ctags · строки 1437–1437

```
1437 Возвращает Helper
```

<a id="sym-981851"></a>

## UE::Insights::TimingProfiler::STimingView::GetLocationName

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 1994 · function

```
const TCHAR * UE::Insights::TimingProfiler::STimingView::GetLocationName(ETimingTrackLocation Location)
```

AST · строки 1994–2004

```
1996 Выбор ветви — switch (Location)
1998   Ветка ETimingTrackLocation::TopDocked
1998     Возвращает TEXT("Top Docked")
1999   Ветка ETimingTrackLocation::BottomDocked
1999     Возвращает TEXT("Bottom Docked")
2000   Ветка ETimingTrackLocation::Scrollable
2000     Возвращает TEXT("Scrollable")
2001   Ветка ETimingTrackLocation::Foreground
2001     Возвращает TEXT("Foreground")
2002   Ветка default
2002     Возвращает nullptr
```

<a id="sym-981852"></a>

## UE::Insights::TimingProfiler::STimingView::AddTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2008 · function

```
void UE::Insights::TimingProfiler::STimingView::AddTrack(TSharedPtr<FBaseTimingTrack> Track,ETimingTrackLocation Location)
```

AST · строки 2008–2055

```
2010 Вызывает check(Track.IsValid())
2012 Вызывает check(Location == ETimingTrackLocation::Scrollable || Location == ETimingTrackLocation::TopDocked || Location == ETimingTrackLocation::BottomDocked || Location == ETimingTrackLocation::Foreground)
2017 Объявляет — const TCHAR* LocationName = GetLocationName(Location);
2018 Объявляет — TArray<TSharedPtr<FBaseTimingTrack>>& TrackList = const_cast<TArray<TSharedPtr<FBaseTimingTrack>>&>(GetTrackList(Location));
2020 Объявляет — const int32 MaxNumTracks = 1000;
2021 Если (TrackList.Num() >= MaxNumTracks)
2023   Объявляет — using namespace UE::Insights::TimingProfiler;
2024   Вызывает UE_LOGF(LogTimingProfiler, Warning, "Too many tracks already created (%d tracks)! Ignoring %ls track : %ls (\"%ls\")", TrackList.Num(), LocationName, *Track->GetTypeName().ToString(), *Track->GetName())
2029   Завершает вызов без значения
2032 Ветка препроцессора — #if 0
2033   Вызывает UE_LOGF(LogTimingProfiler, Log, "New %ls Track (%d) : %ls (\"%ls\")", LocationName, TrackList.Num() + 1, *Track->GetTypeName().ToString(), *Track->GetName())
2040 Вызывает ensure(Track->GetLocation() == ETimingTrackLocation::None)
2041 Вызывает Track->SetLocation(Location)
2043 Вызывает check(!AllTracks.Contains(Track->GetId()))
2044 Вызывает AllTracks.Add(Track->GetId(), Track)
2046 Вызывает TrackList.Add(Track)
2047 Вызывает Algo::SortBy(TrackList, &FBaseTimingTrack::GetOrder)
2049 Если (Location == ETimingTrackLocation::Scrollable)
2051   Вызывает InvalidateScrollableTracksOrder()
2054 Вызывает OnTrackAddedDelegate.Broadcast(Track)
```

<a id="sym-981853"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2059 · function

```
bool UE::Insights::TimingProfiler::STimingView::RemoveTrack(TSharedPtr<FBaseTimingTrack> Track)
```

AST · строки 2059–2096

```
2061 Вызывает check(Track.IsValid())
2063 Если (AllTracks.Remove(Track->GetId()) > 0)
2065   Объявляет — const ETimingTrackLocation Location = Track->GetLocation();
2066   Вызывает check(Location == ETimingTrackLocation::Scrollable || Location == ETimingTrackLocation::TopDocked || Location == ETimingTrackLocation::BottomDocked || Location == ETimingTrackLocation::Foreground)
2071   Вызывает Track->SetLocation(ETimingTrackLocation::None)
2073   Объявляет — const TCHAR* LocationName = GetLocationName(Location);
2074   Объявляет — TArray<TSharedPtr<FBaseTimingTrack>>& TrackList = const_cast<TArray<TSharedPtr<FBaseTimingTrack>>&>(GetTrackList(Location));
2076   Вызывает TrackList.Remove(Track)
2078   Если (Location == ETimingTrackLocation::Scrollable)
2080     Вызывает InvalidateScrollableTracksOrder()
2083   Вызывает OnTrackRemovedDelegate.Broadcast(Track)
2085   Ветка препроцессора — #if 0
2086     Вызывает UE_LOGF(LogTimingProfiler, Log, "Removed %ls Track (%d) : %ls (\"%ls\")", LocationName, TrackList.Num(), *Track->GetTypeName().ToString(), *Track->GetName())
2093   Возвращает true
2095 Возвращает false
```

<a id="sym-981854"></a>

## UE::Insights::TimingProfiler::STimingView::HideAllScrollableTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2100 · function

```
void UE::Insights::TimingProfiler::STimingView::HideAllScrollableTracks()
```

AST · строки 2100–2107

```
2102 Перебор — for (TSharedPtr<FBaseTimingTrack>& Track : ScrollableTracks)
2104   Вызывает Track->Hide()
2106 Вызывает HandleTrackVisibilityChanged()
```

<a id="sym-981855"></a>

## UE::Insights::TimingProfiler::STimingView::InvalidateScrollableTracksOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2111 · function

```
void UE::Insights::TimingProfiler::STimingView::InvalidateScrollableTracksOrder()
```

Выполняет присваивание bScrollableTracksOrderIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2111–2114

```
2113 Записывает в bScrollableTracksOrderIsDirty значение true
```

<a id="sym-981856"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateScrollableTracksOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2118 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdateScrollableTracksOrder()
```

AST · строки 2118–2125

```
2120 Если (bScrollableTracksOrderIsDirty)
2122   Вызывает Algo::SortBy(ScrollableTracks, &FBaseTimingTrack::GetOrder)
2123   Записывает в bScrollableTracksOrderIsDirty значение false
```

<a id="sym-981857"></a>

## UE::Insights::TimingProfiler::STimingView::GetFirstScrollableTrackOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2129 · function

```
int32 UE::Insights::TimingProfiler::STimingView::GetFirstScrollableTrackOrder() const
```

AST · строки 2129–2132

```
2131 Возвращает (ScrollableTracks.Num() > 0) ? ScrollableTracks[0]->GetOrder() : 1
```

<a id="sym-981858"></a>

## UE::Insights::TimingProfiler::STimingView::GetLastScrollableTrackOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2136 · function

```
int32 UE::Insights::TimingProfiler::STimingView::GetLastScrollableTrackOrder() const
```

AST · строки 2136–2139

```
2138 Возвращает (ScrollableTracks.Num() > 0) ? ScrollableTracks.Last()->GetOrder() : -1
```

<a id="sym-981859"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2143 · function

```
FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2143–2194

```
2145 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
2147   Если (TrackPtr->IsVisible())
2149     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDown(MyGeometry, MouseEvent);
2150     Если (Reply.IsEventHandled())
2152       Возвращает Reply
2157 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
2159   Если (TrackPtr->IsVisible())
2161     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDown(MyGeometry, MouseEvent);
2162     Если (Reply.IsEventHandled())
2164       Возвращает Reply
2169 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
2171   Если (TrackPtr->IsVisible())
2173     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDown(MyGeometry, MouseEvent);
2174     Если (Reply.IsEventHandled())
2176       Возвращает Reply
2181 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
2183   Если (TrackPtr->IsVisible())
2185     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDown(MyGeometry, MouseEvent);
2186     Если (Reply.IsEventHandled())
2188       Возвращает Reply
2193 Возвращает FReply::Unhandled()
```

<a id="sym-981860"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2198 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2198–2341

```
2200 Объявляет — FReply Reply = AllowTracksToProcessOnMouseButtonDown(MyGeometry, MouseEvent);
2201 Если (Reply.IsEventHandled())
2203   Возвращает Reply
2206 Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
2207 Записывает в MousePosition значение MousePositionOnButtonDown
2209 Если (bAllowPanningOnScreenEdges)
2211   Объявляет — const FVector2f ScreenSpacePosition = FVector2f(MouseEvent.GetScreenSpacePosition());
2212   Записывает в DPIScaleFactor значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(ScreenSpacePosition.X, ScreenSpacePosition.Y)
2214   Записывает в EdgeFrameCountX значение 0
2215   Записывает в EdgeFrameCountY значение 0
2218 Объявляет — bool bStartPanningSelectingOrScrubbing = false;
2219 Объявляет — bool bStartPanning = false;
2220 Объявляет — bool bStartSelecting = false;
2221 Объявляет — bool bStartScrubbing = false;
2223 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
2225   Если (!bIsRMB_Pressed)
2227     Записывает в bIsLMB_Pressed значение true
2228     Записывает в bStartPanningSelectingOrScrubbing значение true
2229     Вызывает SelectHoveredTimingTrack()
2232 Иначе
2232   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
2234     Если (!bIsLMB_Pressed)
2236       Записывает в bIsRMB_Pressed значение true
2237       Записывает в bStartPanningSelectingOrScrubbing значение true
2238       Вызывает SelectHoveredTimingTrack()
2242 Объявляет — TSharedPtr<FTimeMarker> ScrubbingTimeMarker = nullptr;
2244 Если (bStartPanningSelectingOrScrubbing)
2246   Объявляет — bool bIsHoveringTimeRulerTrack = false;
2247   Если (TimeRulerTrack->IsVisible())
2249     Записывает в bIsHoveringTimeRulerTrack значение MousePositionOnButtonDown.Y >= TimeRulerTrack->GetPosY() && MousePositionOnButtonDown.Y < TimeRulerTrack->GetPosY() + TimeRulerTrack->GetHeight()
2251     Если (bIsHoveringTimeRulerTrack)
2253       Если (MouseEvent.GetModifierKeys().IsControlDown())
2255         Записывает в ScrubbingTimeMarker значение DefaultTimeMarker
2257       Иначе
2259         Записывает в ScrubbingTimeMarker значение TimeRulerTrack->GetTimeMarkerAtPos(MousePositionOnButtonDown, Viewport)
2264   Если (bIsSpaceBarKeyPressed)
2266     Записывает в bStartPanning значение true
2268   Иначе
2268     Если (ScrubbingTimeMarker)
2270       Записывает в bStartScrubbing значение true
2272     Иначе
2272       Если (bIsHoveringTimeRulerTrack || (MouseEvent.GetModifierKeys().IsControlDown() && MouseEvent.GetModifierKeys().IsShiftDown()))
2274         Записывает в bStartSelecting значение true
2276       Иначе
2278         Записывает в bStartPanning значение true
2282   Если (bAllowPanningOnScreenEdges)
2284     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this)).UseHighPrecisionMouseMovement(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse)
2286   Иначе
2288     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
2292 Если (bPreventThrottling)
2294   Вызывает Reply.PreventThrottling()
2297 Если (bStartScrubbing)
2299   Записывает в bIsPanning значение false
2300   Записывает в bIsDragging значение false
2301   Вызывает TimeRulerTrack->StartScrubbing(ScrubbingTimeMarker.ToSharedRef())
2303 Иначе
2303   Если (bStartPanning)
2305     Записывает в bIsPanning значение true
2306     Записывает в bIsDragging значение false
2307     Вызывает TimeRulerTrack->StopScrubbing()
2309     Записывает в ViewportStartTimeOnButtonDown значение Viewport.GetStartTime()
2310     Записывает в ViewportScrollPosYOnButtonDown значение Viewport.GetScrollPosY()
2312     Если (MouseEvent.GetModifierKeys().IsControlDown())
2315       Записывает в PanningMode значение EPanningMode::Horizontal
2317     Иначе
2317       Если (MouseEvent.GetModifierKeys().IsShiftDown())
2320         Записывает в PanningMode значение EPanningMode::Vertical
2322       Иначе
2325         Записывает в PanningMode значение EPanningMode::HorizontalAndVertical
2328   Иначе
2328     Если (bStartSelecting)
2330       Записывает в bIsSelecting значение true
2331       Записывает в bIsDragging значение false
2332       Вызывает TimeRulerTrack->StopScrubbing()
2334       Записывает в SelectionStartTime значение Viewport.SlateUnitsToTime(static_cast<float>(MousePositionOnButtonDown.X))
2335       Записывает в SelectionEndTime значение SelectionStartTime
2336       Записывает в LastSelectionType значение ESelectionType::None
2337       Вызывает RaiseSelectionChanging()
2340 Возвращает Reply
```

<a id="sym-981861"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2345 · function

```
FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2345–2396

```
2347 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
2349   Если (TrackPtr->IsVisible())
2351     Объявляет — FReply Reply = TrackPtr->OnMouseButtonUp(MyGeometry, MouseEvent);
2352     Если (Reply.IsEventHandled())
2354       Возвращает Reply
2359 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
2361   Если (TrackPtr->IsVisible())
2363     Объявляет — FReply Reply = TrackPtr->OnMouseButtonUp(MyGeometry, MouseEvent);
2364     Если (Reply.IsEventHandled())
2366       Возвращает Reply
2371 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
2373   Если (TrackPtr->IsVisible())
2375     Объявляет — FReply Reply = TrackPtr->OnMouseButtonUp(MyGeometry, MouseEvent);
2376     Если (Reply.IsEventHandled())
2378       Возвращает Reply
2383 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
2385   Если (TrackPtr->IsVisible())
2387     Объявляет — FReply Reply = TrackPtr->OnMouseButtonUp(MyGeometry, MouseEvent);
2388     Если (Reply.IsEventHandled())
2390       Возвращает Reply
2395 Возвращает FReply::Unhandled()
```

<a id="sym-981862"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2400 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2400–2514

```
2402 Объявляет — FReply Reply = AllowTracksToProcessOnMouseButtonUp(MyGeometry, MouseEvent);
2403 Если (Reply.IsEventHandled())
2405   Возвращает Reply
2408 Записывает в MousePositionOnButtonUp значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
2409 Записывает в MousePosition значение MousePositionOnButtonUp
2411 Объявляет — bool bIsMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, 2.0f);
2413 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
2415   Если (bIsLMB_Pressed)
2417     Если (bIsPanning)
2419       Записывает в PanningMode значение EPanningMode::None
2420       Записывает в bIsPanning значение false
2422     Иначе
2422       Если (bIsSelecting)
2424         Вызывает SelectTimeInterval(SelectionStartTime, SelectionEndTime - SelectionStartTime)
2425         Записывает в bIsSelecting значение false
2426         Записывает в bIsMouseClick значение false
2428       Иначе
2428         Если (TimeRulerTrack->IsScrubbing())
2430           Вызывает RaiseTimeMarkerChanged(TimeRulerTrack->GetScrubbingTimeMarker())
2431           Вызывает TimeRulerTrack->StopScrubbing()
2432           Записывает в bIsMouseClick значение false
2435     Если (bIsMouseClick)
2437       Вызывает UpdateHoveredTimingEvent(static_cast<float>(MousePositionOnButtonUp.X), static_cast<float>(MousePositionOnButtonUp.Y))
2439       Если (MouseEvent.GetModifierKeys().IsControlDown())
2441         Если (SelectedEvent.IsValid() && HoveredEvent.IsValid())
2444           Объявляет — const double RegionStartTime = FMath::Min(SelectedEvent->GetStartTime(), HoveredEvent->GetStartTime());
2445           Объявляет — const double RegionEndTime = FMath::Max(Viewport.RestrictEndTime(SelectedEvent->GetEndTime()), Viewport.RestrictEndTime(HoveredEvent->GetEndTime()));
2446           Вызывает SelectTimeInterval(RegionStartTime, RegionEndTime - RegionStartTime)
2451       Вызывает SelectHoveredTimingTrack()
2452       Вызывает SelectHoveredTimingEvent()
2454       Если (MouseEvent.GetModifierKeys().IsShiftDown())
2456         Вызывает ToggleGraphSeries(HoveredEvent)
2460       Если (!SelectedEvent.IsValid())
2463         Записывает в SelectionEndTime значение SelectionStartTime = 0.0
2464         Записывает в LastSelectionType значение ESelectionType::None
2465         Вызывает RaiseSelectionChanged()
2469     Записывает в bIsDragging значение false
2472     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
2474     Записывает в bIsLMB_Pressed значение false
2477 Иначе
2477   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
2479     Если (bIsRMB_Pressed)
2481       Если (bIsPanning)
2483         Записывает в PanningMode значение EPanningMode::None
2484         Записывает в bIsPanning значение false
2486       Иначе
2486         Если (bIsSelecting)
2488           Вызывает RaiseSelectionChanged()
2489           Записывает в bIsSelecting значение false
2491         Иначе
2491           Если (TimeRulerTrack->IsScrubbing())
2493             Вызывает RaiseTimeMarkerChanged(TimeRulerTrack->GetScrubbingTimeMarker())
2494             Вызывает TimeRulerTrack->StopScrubbing()
2495             Записывает в bIsMouseClick значение false
2498       Если (bIsMouseClick)
2500         Вызывает SelectHoveredTimingTrack()
2501         Вызывает ShowContextMenu(MouseEvent)
2504       Записывает в bIsDragging значение false
2507       Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
2509       Записывает в bIsRMB_Pressed значение false
2513 Возвращает Reply
```

<a id="sym-981863"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2518 · function

```
FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2518–2569

```
2520 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
2522   Если (TrackPtr->IsVisible())
2524     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDoubleClick(MyGeometry, MouseEvent);
2525     Если (Reply.IsEventHandled())
2527       Возвращает Reply
2532 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
2534   Если (TrackPtr->IsVisible())
2536     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDoubleClick(MyGeometry, MouseEvent);
2537     Если (Reply.IsEventHandled())
2539       Возвращает Reply
2544 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
2546   Если (TrackPtr->IsVisible())
2548     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDoubleClick(MyGeometry, MouseEvent);
2549     Если (Reply.IsEventHandled())
2551       Возвращает Reply
2556 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
2558   Если (TrackPtr->IsVisible())
2560     Объявляет — FReply Reply = TrackPtr->OnMouseButtonDoubleClick(MyGeometry, MouseEvent);
2561     Если (Reply.IsEventHandled())
2563       Возвращает Reply
2568 Возвращает FReply::Unhandled()
```

<a id="sym-981864"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2573 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2573–2616

```
2575 Объявляет — FReply Reply = AllowTracksToProcessOnMouseButtonDoubleClick(MyGeometry, MouseEvent);
2576 Если (Reply.IsEventHandled())
2578   Возвращает Reply
2581 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
2583   Если (HoveredEvent.IsValid())
2585     Если (MouseEvent.GetModifierKeys().IsControlDown())
2587       Объявляет — const double EndTime = Viewport.RestrictEndTime(HoveredEvent->GetEndTime());
2588       Вызывает SelectTimeInterval(HoveredEvent->GetStartTime(), EndTime - HoveredEvent->GetStartTime())
2590     Иначе
2592       Если (HoveredEvent->Is<FTimingEvent>() && IsFilterByEventType(HoveredEvent->As<FTimingEvent>().GetType()))
2595         Вызывает SetEventFilter(nullptr)
2597       Иначе
2599         Вызывает SetEventFilter(HoveredEvent->GetTrack()->GetFilterByEvent(HoveredEvent))
2603   Иначе
2605     Если (TimingEventFilter.IsValid())
2607       Вызывает TimingEventFilter.Reset()
2608       Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
2612   Записывает в Reply значение FReply::Handled()
2615 Возвращает Reply
```

<a id="sym-981865"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2620 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2620–2737

```
2622 Объявляет — FReply Reply = FReply::Unhandled();
2624 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
2626 Объявляет — const FVector2D& CursorDelta = MouseEvent.GetCursorDelta();
2628 Если (bIsPanning && bAllowPanningOnScreenEdges)
2630   Если (MouseEvent.GetScreenSpacePosition().X == MouseEvent.GetLastScreenSpacePosition().X)
2632     Операция — ++EdgeFrameCountX
2634   Иначе
2636     Записывает в EdgeFrameCountX значение 0
2639   Если (EdgeFrameCountX > 10)
2641     Обновляет MousePositionOnButtonDown.X операцией -= с CursorDelta.X / DPIScaleFactor
2644   Если (MouseEvent.GetScreenSpacePosition().Y == MouseEvent.GetLastScreenSpacePosition().Y)
2646     Операция — ++EdgeFrameCountY
2648   Иначе
2650     Записывает в EdgeFrameCountY значение 0
2653   Если (EdgeFrameCountY > 10)
2655     Обновляет MousePositionOnButtonDown.Y операцией -= с CursorDelta.Y / DPIScaleFactor
2659 Если (!CursorDelta.IsZero())
2661   Если (bIsPanning)
2663     Если (HasMouseCapture())
2665       Записывает в bIsDragging значение true
2667       Если ((int32)PanningMode & (int32)EPanningMode::Horizontal)
2669         Объявляет — const double StartTime = ViewportStartTimeOnButtonDown + static_cast<double>(MousePositionOnButtonDown.X - MousePosition.X) / Viewport.GetScaleX();
2670         Вызывает ScrollAtTime(StartTime)
2673       Если ((int32)PanningMode & (int32)EPanningMode::Vertical)
2675         Объявляет — const float ScrollPosY = ViewportScrollPosYOnButtonDown + static_cast<float>(MousePositionOnButtonDown.Y - MousePosition.Y);
2676         Вызывает ScrollAtPosY(ScrollPosY)
2680   Иначе
2680     Если (bIsSelecting)
2682       Если (HasMouseCapture())
2684         Записывает в bIsDragging значение true
2686         Записывает в SelectionStartTime значение Viewport.SlateUnitsToTime(static_cast<float>(MousePositionOnButtonDown.X))
2687         Записывает в SelectionEndTime значение Viewport.SlateUnitsToTime(static_cast<float>(MousePosition.X))
2688         Если (SelectionStartTime > SelectionEndTime)
2690           Объявляет — double Temp = SelectionStartTime;
2691           Записывает в SelectionStartTime значение SelectionEndTime
2692           Записывает в SelectionEndTime значение Temp
2694         Записывает в LastSelectionType значение ESelectionType::TimeRange
2695         Вызывает RaiseSelectionChanging()
2698     Иначе
2698       Если (TimeRulerTrack->IsScrubbing())
2700         Если (HasMouseCapture())
2702           Записывает в bIsDragging значение true
2703           Объявляет — double Time = Viewport.SlateUnitsToTime(static_cast<float>(MousePosition.X));
2706           Объявляет — const bool bSnapTimeMarkers = MarkersTrack->IsVisible();
2707           Если (bSnapTimeMarkers)
2709             Объявляет — const double SnapTolerance = 5.0 / Viewport.GetScaleX();
2710             Записывает в Time значение MarkersTrack->Snap(Time, SnapTolerance)
2715           Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
2716           Если (AnnotationExt)
2718             Объявляет — const double SnapTolerance = 5.0 / Viewport.GetScaleX();
2719             Записывает в Time значение AnnotationExt->Snap(*this, Time, SnapTolerance)
2723           Объявляет — TSharedRef<FTimeMarker> ScrubbingTimeMarker = TimeRulerTrack->GetScrubbingTimeMarker();
2724           Вызывает ScrubbingTimeMarker->SetTime(Time)
2725           Вызывает RaiseTimeMarkerChanging(ScrubbingTimeMarker)
2728       Иначе
2730         Вызывает UpdateHoveredTimingEvent(static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y))
2733   Записывает в Reply значение FReply::Handled()
2736 Возвращает Reply
```

<a id="sym-981866"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2741 · function

```
void UE::Insights::TimingProfiler::STimingView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2741–2743

```
2742 Пустое тело функции.
```

<a id="sym-981867"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2747 · function

```
void UE::Insights::TimingProfiler::STimingView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2747–2773

```
2749 Если (!HasMouseCapture())
2752   Записывает в bIsDragging значение false
2753   Записывает в bIsPanning значение false
2754   Записывает в bIsSelecting значение false
2756   Записывает в bIsLMB_Pressed значение false
2757   Записывает в bIsRMB_Pressed значение false
2759   Записывает в MousePosition значение FVector2D::ZeroVector
2761   Если (HoveredTrack.IsValid())
2763     Вызывает HoveredTrack.Reset()
2764     Вызывает OnHoveredTrackChangedDelegate.Broadcast(HoveredTrack)
2766   Если (HoveredEvent.IsValid())
2768     Вызывает HoveredEvent.Reset()
2769     Вызывает OnHoveredEventChangedDelegate.Broadcast(HoveredEvent)
2771   Вызывает Tooltip.SetDesiredOpacity(0.0f)
```

<a id="sym-981868"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2777 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2777–2854

```
2779 Если (MouseEvent.GetModifierKeys().IsShiftDown())
2781   Если (GraphTrack->IsVisible() && MousePosition.Y >= GraphTrack->GetPosY() && MousePosition.Y < GraphTrack->GetPosY() + GraphTrack->GetHeight())
2786     Объявляет — const double Delta = MouseEvent.GetWheelDelta();
2787     Объявляет — constexpr double ZoomStep = 0.25;
2788     Объявляет — constexpr double MinScaleY = 0.0001;
2789     Объявляет — constexpr double MaxScaleY = 1.0e10;
2790     Объявляет — double ScaleY = GraphTrack->GetSharedValueViewport().GetScaleY();
2791     Если (Delta > 0)
2793       Обновляет ScaleY операцией *= с FMath::Pow(1.0 + ZoomStep, Delta)
2794       Если (ScaleY > MaxScaleY)
2796         Записывает в ScaleY значение MaxScaleY
2799     Иначе
2801       Обновляет ScaleY операцией *= с FMath::Pow(1.0 / (1.0 + ZoomStep), -Delta)
2802       Если (ScaleY < MinScaleY)
2804         Записывает в ScaleY значение MinScaleY
2807     Вызывает GraphTrack->GetSharedValueViewport().SetScaleY(ScaleY)
2809     Перебор — for (const TSharedPtr<FGraphSeries>& Series : GraphTrack->GetSeries())
2811       Если (Series->IsUsingSharedViewport())
2813         Вызывает Series->SetScaleY(ScaleY)
2814         Вызывает Series->SetDirtyFlag()
2818   Иначе
2821     Объявляет — constexpr float ScrollSpeedY = 16.0f * 3;
2822     Объявляет — const float NewScrollPosY = Viewport.GetScrollPosY() - ScrollSpeedY * MouseEvent.GetWheelDelta();
2823     Вызывает ScrollAtPosY(EnforceVerticalScrollLimits(NewScrollPosY))
2826 Иначе
2826   Если (MouseEvent.GetModifierKeys().IsControlDown())
2828     Если (HoveredTrack.IsValid())
2830       Вызывает SelectHoveredTimingTrack()
2834     Объявляет — const double ScrollSpeedX = Viewport.GetDurationForViewportDX(16.0 * 3);
2835     Объявляет — const double NewStartTime = Viewport.GetStartTime() - ScrollSpeedX * MouseEvent.GetWheelDelta();
2836     Вызывает ScrollAtTime(EnforceHorizontalScrollLimits(NewStartTime))
2838   Иначе
2840     Если (HoveredTrack.IsValid())
2842       Вызывает SelectHoveredTimingTrack()
2846     Объявляет — const float Delta = MouseEvent.GetWheelDelta();
2847     Если (Viewport.RelativeZoomWithFixedX(Delta, static_cast<float>(MousePosition.X)))
2849       Вызывает UpdateHorizontalScrollBar()
2853 Возвращает FReply::Handled()
```

<a id="sym-981869"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2858 · function

```
void UE::Insights::TimingProfiler::STimingView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление SCompoundWidget::OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 2858–2867

```
2860 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-981870"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2871 · function

```
void UE::Insights::TimingProfiler::STimingView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление SCompoundWidget::OnDragLeave с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 2871–2880

```
2873 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
```

<a id="sym-981871"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragOver

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2884 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SCompoundWidget::OnDragOver с аргументами MyGeometry,DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2884–2887

```
2886 Возвращает SCompoundWidget::OnDragOver(MyGeometry,DragDropEvent)
```

<a id="sym-981872"></a>

## UE::Insights::TimingProfiler::STimingView::OnDrop

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2891 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SCompoundWidget::OnDrop с аргументами MyGeometry,DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2891–2900

```
2899 Возвращает SCompoundWidget::OnDrop(MyGeometry,DragDropEvent)
```

<a id="sym-981873"></a>

## UE::Insights::TimingProfiler::STimingView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2904 · function

```
FCursorReply UE::Insights::TimingProfiler::STimingView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 2904–2927

```
2906 Если (bIsPanning)
2908   Если (bIsDragging)
2911     Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
2914 Иначе
2914   Если (bIsSelecting)
2916     Если (bIsDragging)
2918       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
2921   Иначе
2921     Если (bIsSpaceBarKeyPressed)
2923       Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
2926 Возвращает FCursorReply::Unhandled()
```

<a id="sym-981874"></a>

## UE::Insights::TimingProfiler::STimingView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 2931 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 2931–3158

```
2933 Если (InKeyEvent.GetKey() == EKeys::B)
2935   Если (!InKeyEvent.GetModifierKeys().IsControlDown() && !InKeyEvent.GetModifierKeys().IsShiftDown())
2938     Если (MarkersTrack->IsVisible())
2940       Если (!MarkersTrack->IsBookmarksTrack())
2942         Вызывает SetDrawOnlyBookmarks(true)
2944       Иначе
2946         Вызывает SetTimeMarkersVisible(false)
2949     Иначе
2951       Вызывает SetTimeMarkersVisible(true)
2952       Вызывает SetDrawOnlyBookmarks(true)
2954     Возвращает FReply::Handled()
2957 Иначе
2957   Если (InKeyEvent.GetKey() == EKeys::M)
2959     Если (!InKeyEvent.GetModifierKeys().IsControlDown() && !InKeyEvent.GetModifierKeys().IsShiftDown())
2962       Если (MarkersTrack->IsVisible())
2964         Если (MarkersTrack->IsBookmarksTrack())
2966           Вызывает SetDrawOnlyBookmarks(false)
2968         Иначе
2970           Вызывает SetTimeMarkersVisible(false)
2973       Иначе
2975         Вызывает SetTimeMarkersVisible(true)
2976         Вызывает SetDrawOnlyBookmarks(false)
2979       Возвращает FReply::Handled()
2982   Иначе
2982     Если (InKeyEvent.GetKey() == EKeys::F)
2984       Если (!InKeyEvent.GetModifierKeys().IsControlDown() && !InKeyEvent.GetModifierKeys().IsShiftDown())
2986         Вызывает FrameSelection()
2987         Возвращает FReply::Handled()
2990     Иначе
2990       Если (InKeyEvent.GetKey() == EKeys::C)
2992         Если (InKeyEvent.GetModifierKeys().IsControlDown())
2994           Если (SelectedEvent.IsValid())
2996             Вызывает SelectedEvent->GetTrack()->OnClipboardCopyEvent(*SelectedEvent)
2998           Возвращает FReply::Handled()
3001       Иначе
3001         Если (InKeyEvent.GetKey() == EKeys::Equals || InKeyEvent.GetKey() == EKeys::Add)
3005           Объявляет — const double ScaleX = Viewport.GetScaleX() * 1.25;
3006           Если (Viewport.ZoomWithFixedX(ScaleX, Viewport.GetWidth() / 2))
3008             Вызывает UpdateHorizontalScrollBar()
3010           Возвращает FReply::Handled()
3012         Иначе
3012           Если (InKeyEvent.GetKey() == EKeys::Hyphen || InKeyEvent.GetKey() == EKeys::Subtract)
3016             Объявляет — const double ScaleX = Viewport.GetScaleX() / 1.25;
3017             Если (Viewport.ZoomWithFixedX(ScaleX, Viewport.GetWidth() / 2))
3019               Вызывает UpdateHorizontalScrollBar()
3021             Возвращает FReply::Handled()
3023           Иначе
3023             Если (InKeyEvent.GetKey() == EKeys::Left)
3025               Если (InKeyEvent.GetModifierKeys().IsControlDown())
3028                 Объявляет — const double NewStartTime = Viewport.GetStartTime() - Viewport.GetDuration() * 0.05;
3029                 Вызывает ScrollAtTime(EnforceHorizontalScrollLimits(NewStartTime))
3031               Иначе
3033                 Вызывает SelectLeftTimingEvent()
3035               Возвращает FReply::Handled()
3037             Иначе
3037               Если (InKeyEvent.GetKey() == EKeys::Right)
3039                 Если (InKeyEvent.GetModifierKeys().IsControlDown())
3042                   Объявляет — const double NewStartTime = Viewport.GetStartTime() + Viewport.GetDuration() * 0.05;
3043                   Вызывает ScrollAtTime(EnforceHorizontalScrollLimits(NewStartTime))
3045                 Иначе
3047                   Вызывает SelectRightTimingEvent()
3049                 Возвращает FReply::Handled()
3051               Иначе
3051                 Если (InKeyEvent.GetKey() == EKeys::Up)
3053                   Если (InKeyEvent.GetModifierKeys().IsControlDown())
3056                     Объявляет — const float NewScrollPosY = Viewport.GetScrollPosY() - 16.0f * 3;
3057                     Вызывает ScrollAtPosY(EnforceVerticalScrollLimits(NewScrollPosY))
3059                   Иначе
3061                     Вызывает SelectUpTimingEvent()
3063                   Возвращает FReply::Handled()
3065                 Иначе
3065                   Если (InKeyEvent.GetKey() == EKeys::Down)
3067                     Если (InKeyEvent.GetModifierKeys().IsControlDown())
3070                       Объявляет — const float NewScrollPosY = Viewport.GetScrollPosY() + 16.0f * 3;
3071                       Вызывает ScrollAtPosY(EnforceVerticalScrollLimits(NewScrollPosY))
3073                     Иначе
3075                       Вызывает SelectDownTimingEvent()
3077                     Возвращает FReply::Handled()
3079                   Иначе
3079                     Если (InKeyEvent.GetKey() == EKeys::Enter)
3082                       Если (SelectedEvent.IsValid())
3084                         Объявляет — const double Duration = Viewport.RestrictDuration(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime());
3085                         Вызывает SelectTimeInterval(SelectedEvent->GetStartTime(), Duration)
3087                       Возвращает FReply::Handled()
3089                     Иначе
3089                       Если (InKeyEvent.GetKey() == EKeys::SpaceBar)
3091                         Записывает в bIsSpaceBarKeyPressed значение true
3092                         Вызывает FSlateApplication::Get().QueryCursor()
3093                         Возвращает FReply::Handled()
3095                       Иначе
3095                         Если (InKeyEvent.GetKey() == EKeys::D)
3097                           Если (InKeyEvent.GetModifierKeys().IsControlDown() && InKeyEvent.GetModifierKeys().IsShiftDown())
3100                             Записывает в FTimingEventsTrack::bUseDownSampling значение !FTimingEventsTrack::bUseDownSampling
3101                             Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
3102                             Возвращает FReply::Handled()
3105                         Иначе
3105                           Если (InKeyEvent.GetKey() == EKeys::A)
3107                             Если (InKeyEvent.GetModifierKeys().IsControlDown())
3110                               Вызывает SelectTimeInterval(0, Viewport.GetMaxValidTime())
3111                               Возвращает FReply::Handled()
3114                           Иначе
3114                             Если (InKeyEvent.GetKey() == EKeys::One)
3116                               Вызывает LoadingSharedState->SetColorSchema(0)
3117                               Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
3118                               Возвращает FReply::Handled()
3120                             Иначе
3120                               Если (InKeyEvent.GetKey() == EKeys::Two)
3122                                 Вызывает LoadingSharedState->SetColorSchema(1)
3123                                 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
3124                                 Возвращает FReply::Handled()
3126                               Иначе
3126                                 Если (InKeyEvent.GetKey() == EKeys::Three)
3128                                   Вызывает LoadingSharedState->SetColorSchema(2)
3129                                   Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
3130                                   Возвращает FReply::Handled()
3132                                 Иначе
3132                                   Если (InKeyEvent.GetKey() == EKeys::Four)
3134                                     Вызывает LoadingSharedState->SetColorSchema(3)
3135                                     Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
3136                                     Возвращает FReply::Handled()
3138                                   Иначе
3138                                     Если (InKeyEvent.GetKey() == EKeys::X)
3140                                       Вызывает ChooseNextEventDepthLimitMax()
3141                                       Возвращает FReply::Handled()
3143 Ветка препроцессора — #if INSIGHTS_ACTIVATE_BENCHMARK
3144   Объявляет — else if (InKeyEvent.GetKey() == EKeys::Z)
3146   Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
3147   Вызывает FTimingProfilerTests::RunEnumerateBenchmark(FTimingProfilerTests::FEnumerateTestParams(), CheckValues)
3148   Возвращает FReply::Handled()
3152 Если (CommandList->ProcessCommandBindings(InKeyEvent))
3154   Возвращает FReply::Handled()
3157 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-981875"></a>

## UE::Insights::TimingProfiler::STimingView::OnKeyUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3162 · function

```
FReply UE::Insights::TimingProfiler::STimingView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 3162–3172

```
3164 Если (InKeyEvent.GetKey() == EKeys::SpaceBar)
3166   Записывает в bIsSpaceBarKeyPressed значение false
3167   Вызывает FSlateApplication::Get().QueryCursor()
3168   Возвращает FReply::Handled()
3171 Возвращает SCompoundWidget::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-981876"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3176 · function

```
void UE::Insights::TimingProfiler::STimingView::ShowContextMenu(const FPointerEvent & MouseEvent)
```

AST с фрагментами · строки 3176–3316

```
3178 Объявляет — using namespace UE::Insights::TimingProfiler;
3179 Объявляет — const FTimingViewCommands& Commands = FTimingViewCommands::Get();
3181 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3182 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
3184 Объявляет — bool bHasAnyActions = false;
3186 Если (HoveredTrack.IsValid())
3188   Вызывает MenuBuilder.BeginSection(TEXT("Track"), FText::FromString(HoveredTrack->GetName()))
3189   Вызывает CreateTrackLocationMenu(MenuBuilder, HoveredTrack.ToSharedRef())
3190   Вызывает MenuBuilder.EndSection()
3192   Вызывает HoveredTrack->BuildContextMenu(MenuBuilder)
3193   Вызывает MenuBuilder.AddSeparator()
3194   Записывает в bHasAnyActions значение true
3197 Вызывает MenuBuilder.BeginSection(TEXT("Misc"))
3199 Вызывает MenuBuilder.AddMenuEntry(Commands.QuickFind, FName("QuickFind"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Find"))
3205 Вызывает MenuBuilder.AddMenuEntry(Commands.GoToFrame, FName("GoToFrame"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FramesTrack"))
3211 Вызывает MenuBuilder.AddMenuEntry(Commands.GoToTime, FName("GoToTime"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimersView"))
3217 Объявляет — TSharedPtr<SLogView> LogView = GetLogView();
3218 Объявляет — const double MousePosTime = Viewport.SlateUnitsToTime(static_cast<float>(MousePosition.X));
3219 Объявляет — const FText MousePosTimeText = FText::FromString(FormatTimeAuto(MousePosTime, 2));
3220 Объявляет — const FText Label = FText::Format(LOCTEXT("ContextMenu_ScrollLogView_Fmt", "Scroll Log View (\u2192 {0})"), MousePosTimeText);
3221 Вызывает MenuBuilder.AddMenuEntry( Label, FText::Format(LOCTEXT("ContextMenu_ScrollLogView_Desc_Fmt", "Scrolls the Log View at the message with the closest timestamp to the time of the current mouse position ({0})."), MousePosTimeText), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LogView"), FUIAction( FExecuteAction::CreateLambda([LogView, MousePosTime]() { if (LogView.IsValid()) { LogView->SelectLogMessageByClosestTime(MousePosTime); } }), FCanExecuteAction::CreateLambda([LogView]() -> bool { return LogView.IsValid(); })), NAME_None, EUserInterfaceActionType::Button )
3241 Если (HoveredEvent)
3243   Объявляет — double RangeStart = HoveredEvent->GetStartTime();
3244   Объявляет — double RangeDuration = Viewport.RestrictEndTime(HoveredEvent->GetEndTime()) - RangeStart;
3246   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_SelectEventTimeRange", "Select Time Range of Event"), FText(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SelectEventRange"), FUIAction(FExecuteAction::CreateLambda([this, RangeStart, RangeDuration]() { SelectTimeInterval(RangeStart, RangeDuration); })), NAME_None, EUserInterfaceActionType::Button )
3258   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_Copy", "Copy Event To Clipboard"), FText(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([Event=HoveredEvent]() { Event->GetTrack()->OnClipboardCopyEvent(*Event); })), NAME_None, EUserInterfaceActionType::Button )
3271 Вызывает MenuBuilder.AddMenuEntry(Commands.TrimAndSaveAs, FName("TrimAndSaveAs"), TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Save"))
3277 Записывает в bHasAnyActions значение true
3279 Вызывает MenuBuilder.EndSection()
3281 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
3283   Обновляет bHasAnyActions операцией |= с Extender->ExtendGlobalContextMenu(*this, MenuBuilder)
3285 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
3286   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
3288   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
3290     Обновляет bHasAnyActions операцией |= с Extender->ExtendGlobalContextMenu(*CurrentTimingViewSession, MenuBuilder)
3292   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3295 Если (!bHasAnyActions)
3297   Вызывает MenuBuilder.BeginSection(TEXT("Empty"))
3299   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_NA", "N/A"), LOCTEXT("ContextMenu_NA_Desc", "No action available."), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([](){ return false; })), NAME_None, EUserInterfaceActionType::Button )
3308   Вызывает MenuBuilder.EndSection()
3311 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
3313 Объявляет — FWidgetPath EventPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
3314 Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
3315 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), EventPath, MenuWidget, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-981877"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100302

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3227 · function

```
UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100302()
```

Лямбда AST · строки 3227–3232

```
3226 Захват лямбды — [LogView, MousePosTime]
3228 Если (LogView.IsValid())
3230   Вызывает LogView->SelectLogMessageByClosestTime(MousePosTime)
```

<a id="sym-981878"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100402

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3234 · function

```
bool UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100402()
```

Лямбда AST · строки 3234–3236

```
3233 Захват лямбды — [LogView]
3235 Возвращает LogView.IsValid()
```

<a id="sym-981879"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100502

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3251 · function

```
UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100502()
```

Лямбда AST · строки 3251–3253

```
3250 Захват лямбды — [this, RangeStart, RangeDuration]
3252 Вызывает SelectTimeInterval(RangeStart, RangeDuration)
```

<a id="sym-981880"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100602

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3263 · function

```
UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100602()
```

Лямбда AST · строки 3263–3265

```
3262 Захват лямбды — [Event=HoveredEvent]
3264 Вызывает Event->GetTrack()->OnClipboardCopyEvent(*Event)
```

<a id="sym-981881"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100702

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3303 · function

```
UE::Insights::TimingProfiler::STimingView::ShowContextMenu::__anon2d3a19100702()
```

Лямбда AST · строки 3303–3303

```
3303 Захват лямбды — []
3303 Возвращает false
```

<a id="sym-981882"></a>

## UE::Insights::TimingProfiler::STimingView::CreateTrackLocationMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3320 · function

```
void UE::Insights::TimingProfiler::STimingView::CreateTrackLocationMenu(FMenuBuilder & MenuBuilder,TSharedRef<FBaseTimingTrack> Track)
```

AST · строки 3320–3381

```
3322 Если (EnumHasAnyFlags(Track->GetValidLocations(), ETimingTrackLocation::TopDocked))
3324   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TrackLocationMenu_DockToTop", "Top Docked"), LOCTEXT("TrackLocationMenu_DockToTop_Desc", "Dock this track to the top."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::ChangeTrackLocation, Track, ETimingTrackLocation::TopDocked), FCanExecuteAction::CreateSP(this, &STimingView::CanChangeTrackLocation, Track, ETimingTrackLocation::TopDocked), FIsActionChecked::CreateSP(this, &STimingView::CheckTrackLocation, Track, ETimingTrackLocation::TopDocked)), NAME_None, EUserInterfaceActionType::RadioButton )
3337 Если (EnumHasAnyFlags(Track->GetValidLocations(), ETimingTrackLocation::Scrollable))
3339   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TrackLocationMenu_MoveToScrollable", "Scrollable"), LOCTEXT("TrackLocationMenu_MoveToScrollable_Desc", "Move this track to the list of scrollable tracks."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::ChangeTrackLocation, Track, ETimingTrackLocation::Scrollable), FCanExecuteAction::CreateSP(this, &STimingView::CanChangeTrackLocation, Track, ETimingTrackLocation::Scrollable), FIsActionChecked::CreateSP(this, &STimingView::CheckTrackLocation, Track, ETimingTrackLocation::Scrollable)), NAME_None, EUserInterfaceActionType::RadioButton )
3352 Если (EnumHasAnyFlags(Track->GetValidLocations(), ETimingTrackLocation::BottomDocked))
3354   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TrackLocationMenu_DockToBottom", "Bottom Docked"), LOCTEXT("TrackLocationMenu_DockToBottom_Desc", "Dock this track to the bottom."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::ChangeTrackLocation, Track, ETimingTrackLocation::BottomDocked), FCanExecuteAction::CreateSP(this, &STimingView::CanChangeTrackLocation, Track, ETimingTrackLocation::BottomDocked), FIsActionChecked::CreateSP(this, &STimingView::CheckTrackLocation, Track, ETimingTrackLocation::BottomDocked)), NAME_None, EUserInterfaceActionType::RadioButton )
3367 Если (EnumHasAnyFlags(Track->GetValidLocations(), ETimingTrackLocation::Foreground))
3369   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TrackLocationMenu_MoveToForeground", "Foreground"), LOCTEXT("TrackLocationMenu_MoveToForeground_Desc", "Move this track to the list of foreground tracks."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::ChangeTrackLocation, Track, ETimingTrackLocation::Foreground), FCanExecuteAction::CreateSP(this, &STimingView::CanChangeTrackLocation, Track, ETimingTrackLocation::Foreground), FIsActionChecked::CreateSP(this, &STimingView::CheckTrackLocation, Track, ETimingTrackLocation::Foreground)), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-981883"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateAllTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3385 · function

```
void UE::Insights::TimingProfiler::STimingView::EnumerateAllTracks(TFunctionRef<bool (TSharedPtr<FBaseTimingTrack> &)> Callback)
```

AST · строки 3385–3415

```
3387 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
3389   Если (!Callback(TrackPtr))
3391     Завершает вызов без значения
3394 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
3396   Если (!Callback(TrackPtr))
3398     Завершает вызов без значения
3401 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
3403   Если (!Callback(TrackPtr))
3405     Завершает вызов без значения
3408 Перебор — for (TSharedPtr<FBaseTimingTrack>& TrackPtr : ForegroundTracks)
3410   Если (!Callback(TrackPtr))
3412     Завершает вызов без значения
```

<a id="sym-981884"></a>

## UE::Insights::TimingProfiler::STimingView::ChangeTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3419 · function

```
void UE::Insights::TimingProfiler::STimingView::ChangeTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation NewLocation)
```

AST · строки 3419–3464

```
3421 Если (EnumHasAnyFlags(Track->GetValidLocations(), NewLocation) && Track->GetLocation() != NewLocation)
3424   Выбор ветви — switch (Track->GetLocation())
3426     Ветка ETimingTrackLocation::Scrollable
3427       Вызывает ensure(RemoveScrollableTrack(Track))
3428       Выходит из ближайшего цикла или switch — break;
3430     Ветка ETimingTrackLocation::TopDocked
3431       Вызывает ensure(RemoveTopDockedTrack(Track))
3432       Выходит из ближайшего цикла или switch — break;
3434     Ветка ETimingTrackLocation::BottomDocked
3435       Вызывает ensure(RemoveBottomDockedTrack(Track))
3436       Выходит из ближайшего цикла или switch — break;
3438     Ветка ETimingTrackLocation::Foreground
3439       Вызывает ensure(RemoveForegroundTrack(Track))
3440       Выходит из ближайшего цикла или switch — break;
3443   Выбор ветви — switch (NewLocation)
3445     Ветка ETimingTrackLocation::Scrollable
3446       Вызывает AddScrollableTrack(Track)
3447       Выходит из ближайшего цикла или switch — break;
3449     Ветка ETimingTrackLocation::TopDocked
3450       Вызывает AddTopDockedTrack(Track)
3451       Выходит из ближайшего цикла или switch — break;
3453     Ветка ETimingTrackLocation::BottomDocked
3454       Вызывает AddBottomDockedTrack(Track)
3455       Выходит из ближайшего цикла или switch — break;
3457     Ветка ETimingTrackLocation::Foreground
3458       Вызывает AddForegroundTrack(Track)
3459       Выходит из ближайшего цикла или switch — break;
3462   Вызывает HandleTrackVisibilityChanged()
```

<a id="sym-981885"></a>

## UE::Insights::TimingProfiler::STimingView::CanChangeTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3468 · function

```
bool UE::Insights::TimingProfiler::STimingView::CanChangeTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation NewLocation) const
```

AST · строки 3468–3471

```
3470 Возвращает EnumHasAnyFlags(Track->GetValidLocations(), NewLocation)
```

<a id="sym-981886"></a>

## UE::Insights::TimingProfiler::STimingView::CheckTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3475 · function

```
bool UE::Insights::TimingProfiler::STimingView::CheckTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation Location) const
```

AST · строки 3475–3478

```
3477 Возвращает Track->GetLocation() == Location
```

<a id="sym-981887"></a>

## UE::Insights::TimingProfiler::STimingView::BindCommands

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3482 · function

```
void UE::Insights::TimingProfiler::STimingView::BindCommands()
```

AST · строки 3482–3598

```
3484 Объявляет — using namespace UE::Insights::TimingProfiler;
3485 Вызывает FTimingViewCommands::Register()
3487 Объявляет — const FTimingViewCommands& Commands = FTimingViewCommands::Get();
3489 Записывает в CommandList значение MakeShared<FUICommandList>()
3491 Вызывает CommandList->MapAction( Commands.AutoHideEmptyTracks, FExecuteAction::CreateSP(this, &STimingView::ToggleAutoHideEmptyTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::IsAutoHideEmptyTracksEnabled))
3497 Вызывает CommandList->MapAction( Commands.PanningOnScreenEdges, FExecuteAction::CreateSP(this, &STimingView::TogglePanningOnScreenEdges), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::IsPanningOnScreenEdgesEnabled))
3503 Вызывает CommandList->MapAction( Commands.ToggleCompactMode, FExecuteAction::CreateSP(this, &STimingView::ToggleCompactMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::IsCompactModeEnabled))
3509 Вызывает CommandList->MapAction( Commands.ShowMainGraphTrack, FExecuteAction::CreateSP(this, &STimingView::ShowHideGraphTrack_Execute), //FCanExecuteAction(), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateSP(this, &STimingView::ShowHideGraphTrack_IsChecked))
3516 Вызывает CommandList->MapAction( Commands.QuickFind, FExecuteAction::CreateSP(this, &STimingView::QuickFind_Execute), FCanExecuteAction::CreateSP(this, &STimingView::QuickFind_CanExecute))
3521 Вызывает CommandList->MapAction( Commands.GoToFrame, FExecuteAction::CreateSP(this, &STimingView::GoToFrame_Execute), FCanExecuteAction::CreateSP(this, &STimingView::GoToFrame_CanExecute))
3526 Вызывает CommandList->MapAction( Commands.GoToTime, FExecuteAction::CreateSP(this, &STimingView::GoToTime_Execute), FCanExecuteAction::CreateSP(this, &STimingView::GoToTime_CanExecute))
3531 Вызывает CommandList->MapAction( Commands.TrimAndSaveAs, FExecuteAction::CreateSP(this, &STimingView::TrimAndSaveAs_Execute), FCanExecuteAction::CreateSP(this, &STimingView::TrimAndSaveAs_CanExecute))
3537 Вызывает CommandList->MapAction( Commands.AddPointAnnotation, FExecuteAction::CreateSP(this, &STimingView::AddPointAnnotation_Execute), FCanExecuteAction::CreateSP(this, &STimingView::AddPointAnnotation_CanExecute))
3542 Вызывает CommandList->MapAction( Commands.AddRangeAnnotation, FExecuteAction::CreateSP(this, &STimingView::AddRangeAnnotation_Execute), FCanExecuteAction::CreateSP(this, &STimingView::AddRangeAnnotation_CanExecute))
3547 Вызывает CommandList->MapAction( Commands.AddEventAnnotation, FExecuteAction::CreateSP(this, &STimingView::AddEventAnnotation_Execute), FCanExecuteAction::CreateSP(this, &STimingView::AddEventAnnotation_CanExecute))
3552 Вызывает CommandList->MapAction( Commands.ToggleAllAnnotationVisibility, FExecuteAction::CreateSP(this, &STimingView::ToggleAllAnnotationVisibility_Execute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::ToggleAllAnnotationVisibility_IsChecked))
3558 Вызывает CommandList->MapAction( Commands.NextAnnotation, FExecuteAction::CreateSP(this, &STimingView::NextAnnotation_Execute), FCanExecuteAction::CreateSP(this, &STimingView::HasAnyAnnotations))
3563 Вызывает CommandList->MapAction( Commands.PrevAnnotation, FExecuteAction::CreateSP(this, &STimingView::PrevAnnotation_Execute), FCanExecuteAction::CreateSP(this, &STimingView::HasAnyAnnotations))
3568 Вызывает CommandList->MapAction( Commands.ToggleFloatingAnnotations, FExecuteAction::CreateSP(this, &STimingView::ToggleFloatingAnnotations_Execute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::ToggleFloatingAnnotations_IsChecked))
3574 Вызывает CommandList->MapAction(Commands.FindPreviousInstance, FExecuteAction::CreateSP(this, &STimingView::FindEventInstance_Execute, ESelectEventType::Previous), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstance_CanExecute))
3577 Вызывает CommandList->MapAction(Commands.FindNextInstance, FExecuteAction::CreateSP(this, &STimingView::FindEventInstance_Execute, ESelectEventType::Next), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstance_CanExecute))
3580 Вызывает CommandList->MapAction(Commands.FindMaxInstance, FExecuteAction::CreateSP(this, &STimingView::FindEventInstance_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstance_CanExecute))
3583 Вызывает CommandList->MapAction(Commands.FindPreviousInstanceInSelection, FExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_Execute, ESelectEventType::Previous), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_CanExecute))
3586 Вызывает CommandList->MapAction(Commands.FindNextInstanceInSelection, FExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_Execute, ESelectEventType::Next), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_CanExecute))
3589 Вызывает CommandList->MapAction(Commands.FindMaxInstanceInSelection, FExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimingView::FindEventInstanceInSelection_CanExecute))
3593 Вызывает FrameSharedState->BindCommands()
3594 Вызывает ThreadTimingSharedState->BindCommands()
3595 Вызывает LoadingSharedState->BindCommands()
3596 Вызывает FileActivitySharedState->BindCommands()
3597 Вызывает TimingRegionsSharedState->BindCommands()
```

<a id="sym-981888"></a>

## UE::Insights::TimingProfiler::STimingView::BindCommands::__anon2d3a19100802

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3513 · function

```
UE::Insights::TimingProfiler::STimingView::BindCommands::__anon2d3a19100802
```

Лямбда AST · строки 3513–3513

```
3513 Захват лямбды — []
3513 Возвращает true
```

<a id="sym-981889"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScroll

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3602 · function

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScroll(bool bOnOff)
```

AST · строки 3602–3609

```
3604 Записывает в bAutoScroll значение bOnOff
3607 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
3608 Вызывает Settings.SetAndSaveAutoScroll(bAutoScroll)
```

<a id="sym-981890"></a>

## UE::Insights::TimingProfiler::STimingView::AutoScroll_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3613 · function

```
void UE::Insights::TimingProfiler::STimingView::AutoScroll_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 3613–3617

```
3615 Вызывает SetAutoScroll(NewRadioState == ECheckBoxState::Checked)
3616 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981891"></a>

## UE::Insights::TimingProfiler::STimingView::AutoScroll_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3621 · function

```
ECheckBoxState UE::Insights::TimingProfiler::STimingView::AutoScroll_IsChecked() const
```

Выбирает возвращаемое выражение по условию bAutoScroll. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 3621–3624

```
3623 Возвращает bAutoScroll ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-981892"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3628 · function

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollFrameAlignment(int32 FrameType)
```

AST · строки 3628–3635

```
3630 Записывает в AutoScrollFrameAlignment значение FrameType
3633 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
3634 Вызывает Settings.SetAndSaveAutoScrollFrameAlignment(FrameType)
```

<a id="sym-981893"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3639 · function

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollFrameAlignment(int32 FrameType) const
```

Результат определяет оператор == для левого операнда AutoScrollFrameAlignment и правого операнда FrameType.

AST · строки 3639–3642

```
3641 Возвращает AutoScrollFrameAlignment == FrameType
```

<a id="sym-981894"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollViewportOffset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3646 · function

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollViewportOffset(double Percent)
```

AST · строки 3646–3653

```
3648 Записывает в AutoScrollViewportOffsetPercent значение Percent
3651 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
3652 Вызывает Settings.SetAndSaveAutoScrollViewportOffsetPercent(Percent)
```

<a id="sym-981895"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollViewportOffset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3657 · function

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollViewportOffset(double Percent) const
```

Результат определяет оператор == для левого операнда AutoScrollViewportOffsetPercent и правого операнда Percent.

AST · строки 3657–3660

```
3659 Возвращает AutoScrollViewportOffsetPercent == Percent
```

<a id="sym-981896"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollDelay

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3664 · function

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollDelay(double Delay)
```

AST · строки 3664–3671

```
3666 Записывает в AutoScrollMinDelay значение Delay
3669 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
3670 Вызывает Settings.SetAndSaveAutoScrollMinDelay(Delay)
```

<a id="sym-981897"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollDelay

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3675 · function

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollDelay(double Delay) const
```

Результат определяет оператор == для левого операнда AutoScrollMinDelay и правого операнда Delay.

AST · строки 3675–3678

```
3677 Возвращает AutoScrollMinDelay == Delay
```

<a id="sym-981898"></a>

## UE::Insights::TimingProfiler::STimingView::EnforceHorizontalScrollLimits

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3682 · function

```
double UE::Insights::TimingProfiler::STimingView::EnforceHorizontalScrollLimits(const double InStartTime)
```

AST · строки 3682–3702

```
3684 Объявляет — double NewStartTime = InStartTime;
3686 Объявляет — double MinT, MaxT;
3687 Вызывает Viewport.GetHorizontalScrollLimits(MinT, MaxT)
3689 Если (NewStartTime > MaxT)
3691   Записывает в NewStartTime значение MaxT
3692   Записывает в OverscrollRight значение 1.0f
3695 Если (NewStartTime < MinT)
3697   Записывает в NewStartTime значение MinT
3698   Записывает в OverscrollLeft значение 1.0f
3701 Возвращает NewStartTime
```

<a id="sym-981899"></a>

## UE::Insights::TimingProfiler::STimingView::EnforceVerticalScrollLimits

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3706 · function

```
float UE::Insights::TimingProfiler::STimingView::EnforceVerticalScrollLimits(const float InScrollPosY)
```

AST · строки 3706–3727

```
3708 Объявляет — float NewScrollPosY = InScrollPosY;
3710 Объявляет — const float DY = Viewport.GetScrollHeight() - Viewport.GetScrollableAreaHeight();
3711 Объявляет — const float MinY = FMath::Min(DY, 0.0f);
3712 Объявляет — const float MaxY = DY - MinY;
3714 Если (NewScrollPosY > MaxY)
3716   Записывает в NewScrollPosY значение MaxY
3717   Записывает в OverscrollBottom значение 1.0f
3720 Если (NewScrollPosY < MinY)
3722   Записывает в NewScrollPosY значение MinY
3723   Записывает в OverscrollTop значение 1.0f
3726 Возвращает NewScrollPosY
```

<a id="sym-981900"></a>

## UE::Insights::TimingProfiler::STimingView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3731 · function

```
void UE::Insights::TimingProfiler::STimingView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 3731–3737

```
3734 Вызывает SetAutoScroll(false)
3736 Вызывает Viewport.OnUserScrolled(HorizontalScrollBar, ScrollOffset)
```

<a id="sym-981901"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3741 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdateHorizontalScrollBar()
```

Передаёт управление Viewport.UpdateScrollBar с аргументами HorizontalScrollBar. Сам вызов записан как отдельная инструкция.

AST · строки 3741–3744

```
3743 Вызывает Viewport.UpdateScrollBar(HorizontalScrollBar)
```

<a id="sym-981902"></a>

## UE::Insights::TimingProfiler::STimingView::VerticalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3748 · function

```
void UE::Insights::TimingProfiler::STimingView::VerticalScrollBar_OnUserScrolled(float ScrollOffset)
```

Передаёт управление Viewport.OnUserScrolledY с аргументами VerticalScrollBar, ScrollOffset. Сам вызов записан как отдельная инструкция.

AST · строки 3748–3751

```
3750 Вызывает Viewport.OnUserScrolledY(VerticalScrollBar, ScrollOffset)
```

<a id="sym-981903"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateVerticalScrollBar

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3755 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdateVerticalScrollBar()
```

Передаёт управление Viewport.UpdateScrollBarY с аргументами VerticalScrollBar. Сам вызов записан как отдельная инструкция.

AST · строки 3755–3758

```
3757 Вызывает Viewport.UpdateScrollBarY(VerticalScrollBar)
```

<a id="sym-981904"></a>

## UE::Insights::TimingProfiler::STimingView::ScrollAtPosY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3762 · function

```
void UE::Insights::TimingProfiler::STimingView::ScrollAtPosY(float ScrollPosY)
```

AST · строки 3762–3769

```
3764 Если (ScrollPosY != Viewport.GetScrollPosY())
3766   Вызывает Viewport.SetScrollPosY(ScrollPosY)
3767   Вызывает UpdateVerticalScrollBar()
```

<a id="sym-981905"></a>

## UE::Insights::TimingProfiler::STimingView::BringIntoViewY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3773 · function

```
void UE::Insights::TimingProfiler::STimingView::BringIntoViewY(float InTopScrollY,float InBottomScrollY)
```

AST · строки 3773–3785

```
3775 Объявляет — const float ScrollY = Viewport.GetScrollPosY();
3776 Объявляет — const float ScrollH = Viewport.GetScrollableAreaHeight();
3777 Если (ScrollY > InTopScrollY)
3779   Вызывает ScrollAtPosY(InTopScrollY)
3781 Иначе
3781   Если (ScrollY + ScrollH < InBottomScrollY)
3783     Вызывает ScrollAtPosY(FMath::Min(InTopScrollY, InBottomScrollY - ScrollH))
```

<a id="sym-981906"></a>

## UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3789 · function

```
void UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoView(const FBaseTimingTrack & InTrack)
```

AST · строки 3789–3796

```
3791 Если (ensure(InTrack.GetLocation() == ETimingTrackLocation::Scrollable))
3793   Объявляет — const float TopScrollY = InTrack.GetPosY() + Viewport.GetScrollPosY() - Viewport.GetTopOffset() - Viewport.GetPosY();
3794   Вызывает BringIntoViewY(TopScrollY, TopScrollY + InTrack.GetHeight())
```

<a id="sym-981907"></a>

## UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoViewDelayed

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3800 · function

```
void UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoViewDelayed(TSharedPtr<FBaseTimingTrack> Track,int32 LaneDepth)
```

AST · строки 3800–3806

```
3802 Записывает в DelayedVisibleTrack значение Track
3803 Записывает в DelayedVisibleTrackLaneDepth значение LaneDepth
3804 Записывает в DelayedVisibleTrackCounter значение 3
3805 Записывает в DelayedVisibleTrackLastScrollHeight значение 0.0f
```

<a id="sym-981908"></a>

## UE::Insights::TimingProfiler::STimingView::ScrollAtTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3810 · function

```
void UE::Insights::TimingProfiler::STimingView::ScrollAtTime(double StartTime)
```

AST · строки 3810–3816

```
3812 Если (Viewport.ScrollAtTime(StartTime))
3814   Вызывает UpdateHorizontalScrollBar()
```

<a id="sym-981909"></a>

## UE::Insights::TimingProfiler::STimingView::CenterOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3820 · function

```
void UE::Insights::TimingProfiler::STimingView::CenterOnTimeInterval(double IntervalStartTime,double IntervalDuration)
```

AST · строки 3820–3827

```
3822 Если (Viewport.CenterOnTimeInterval(IntervalStartTime, IntervalDuration))
3824   Вызывает Viewport.EnforceHorizontalScrollLimits(1.0)
3825   Вызывает UpdateHorizontalScrollBar()
```

<a id="sym-981910"></a>

## UE::Insights::TimingProfiler::STimingView::ZoomOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3831 · function

```
void UE::Insights::TimingProfiler::STimingView::ZoomOnTimeInterval(double IntervalStartTime,double IntervalDuration)
```

AST · строки 3831–3838

```
3833 Если (Viewport.ZoomOnTimeInterval(IntervalStartTime, IntervalDuration))
3835   Вызывает Viewport.EnforceHorizontalScrollLimits(1.0)
3836   Вызывает UpdateHorizontalScrollBar()
```

<a id="sym-981911"></a>

## UE::Insights::TimingProfiler::STimingView::BringIntoView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3842 · function

```
void UE::Insights::TimingProfiler::STimingView::BringIntoView(double StartTime,double EndTime)
```

AST · строки 3842–3864

```
3844 Записывает в EndTime значение Viewport.RestrictEndTime(EndTime)
3847 Объявляет — const double DT = Viewport.GetDuration() * 0.08;
3848 Обновляет StartTime операцией -= с DT
3849 Обновляет EndTime операцией += с DT
3851 Объявляет — double NewStartTime = Viewport.GetStartTime();
3853 Если (EndTime > Viewport.GetEndTime())
3855   Обновляет NewStartTime операцией += с EndTime - Viewport.GetEndTime()
3858 Если (StartTime < NewStartTime)
3860   Записывает в NewStartTime значение StartTime
3863 Вызывает ScrollAtTime(NewStartTime)
```

<a id="sym-981912"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3868 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectTimeInterval(double IntervalStartTime,double IntervalDuration)
```

AST · строки 3868–3880

```
3870 Записывает в SelectionStartTime значение IntervalStartTime
3871 Записывает в SelectionEndTime значение IntervalStartTime + IntervalDuration
3873 Если (GetFrameTypeToSnapTo() != ETraceFrameType::TraceFrameType_Count && IsInTimingProfiler())
3875   Вызывает SnapToFrameBound(SelectionStartTime, SelectionEndTime)
3878 Записывает в LastSelectionType значение ESelectionType::TimeRange
3879 Вызывает RaiseSelectionChanged()
```

<a id="sym-981913"></a>

## UE::Insights::TimingProfiler::STimingView::SnapToFrameBound

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3884 · function

```
void UE::Insights::TimingProfiler::STimingView::SnapToFrameBound(double & StartTime,double & EndTime)
```

AST · строки 3884–3939

```
3886 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
3888 Если (!Session.IsValid())
3890   Завершает вызов без значения
3893 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
3894 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
3896 Объявляет — ETraceFrameType FrameTypeToSnapTo = GetFrameTypeToSnapTo();
3897 Объявляет — uint32 FrameNum = FramesProvider.GetFrameNumberForTimestamp(FrameTypeToSnapTo, StartTime);
3898 Объявляет — const TraceServices::FFrame* StartFrame = FramesProvider.GetFrame(FrameTypeToSnapTo, FrameNum);
3900 Если (StartFrame == nullptr)
3902   Завершает вызов без значения
3905 Если (StartFrame->EndTime < StartTime)
3907   Если (FrameNum + 1 < FramesProvider.GetFrameCount(FrameTypeToSnapTo))
3909     Записывает в StartFrame значение FramesProvider.GetFrame(FrameTypeToSnapTo, FrameNum + 1)
3913 Записывает в FrameNum значение FramesProvider.GetFrameNumberForTimestamp(FrameTypeToSnapTo, EndTime)
3914 Объявляет — const TraceServices::FFrame* EndFrame = FramesProvider.GetFrame(FrameTypeToSnapTo, FrameNum);
3916 Если (EndFrame == nullptr)
3918   Записывает в EndFrame значение FramesProvider.GetFrame(FrameTypeToSnapTo, FrameNum - 1)
3919   Если (EndFrame == nullptr)
3921     Завершает вызов без значения
3926 Если (StartFrame->StartTime > EndTime || EndFrame->EndTime < StartTime)
3928   Завершает вызов без значения
3932 Если (EndFrame->Index < StartFrame->Index)
3934   Завершает вызов без значения
3937 Записывает в StartTime значение StartFrame->StartTime
3938 Записывает в EndTime значение FMath::Min(EndFrame->EndTime, Session->GetDurationSeconds())
```

<a id="sym-981914"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanging

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3943 · function

```
void UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanging()
```

Передаёт управление OnSelectionChangedDelegate.Broadcast с аргументами Timing::ETimeChangedFlags::Interactive, SelectionStartTime, SelectionEndTime. Сам вызов записан как отдельная инструкция.

AST · строки 3943–3946

```
3945 Вызывает OnSelectionChangedDelegate.Broadcast(Timing::ETimeChangedFlags::Interactive, SelectionStartTime, SelectionEndTime)
```

<a id="sym-981915"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3950 · function

```
void UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanged()
```

Передаёт управление OnSelectionChangedDelegate.Broadcast с аргументами Timing::ETimeChangedFlags::None, SelectionStartTime, SelectionEndTime. Сам вызов записан как отдельная инструкция.

AST · строки 3950–3953

```
3952 Вызывает OnSelectionChangedDelegate.Broadcast(Timing::ETimeChangedFlags::None, SelectionStartTime, SelectionEndTime)
```

<a id="sym-981916"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanging

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3957 · function

```
void UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanging(TSharedRef<FTimeMarker> InTimeMarker)
```

AST · строки 3957–3965

```
3959 Если (InTimeMarker == DefaultTimeMarker)
3961   Объявляет — const double Time = DefaultTimeMarker->GetTime();
3962   Вызывает OnTimeMarkerChangedDelegate.Broadcast(Timing::ETimeChangedFlags::Interactive, Time)
3964 Вызывает OnCustomTimeMarkerChangedDelegate.Broadcast(Timing::ETimeChangedFlags::Interactive, InTimeMarker)
```

<a id="sym-981917"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3969 · function

```
void UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanged(TSharedRef<FTimeMarker> InTimeMarker)
```

AST · строки 3969–3977

```
3971 Если (InTimeMarker == DefaultTimeMarker)
3973   Объявляет — const double Time = DefaultTimeMarker->GetTime();
3974   Вызывает OnTimeMarkerChangedDelegate.Broadcast(Timing::ETimeChangedFlags::None, Time)
3976 Вызывает OnCustomTimeMarkerChangedDelegate.Broadcast(Timing::ETimeChangedFlags::None, InTimeMarker)
```

<a id="sym-981918"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3981 · function

```
double UE::Insights::TimingProfiler::STimingView::GetTimeMarker() const
```

Возвращает результат DefaultTimeMarker->GetTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3981–3984

```
3983 Возвращает DefaultTimeMarker->GetTime()
```

<a id="sym-981919"></a>

## UE::Insights::TimingProfiler::STimingView::SetTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3988 · function

```
void UE::Insights::TimingProfiler::STimingView::SetTimeMarker(double InMarkerTime)
```

AST · строки 3988–3992

```
3990 Вызывает DefaultTimeMarker->SetTime(InMarkerTime)
3991 Вызывает RaiseTimeMarkerChanged(DefaultTimeMarker)
```

<a id="sym-981920"></a>

## UE::Insights::TimingProfiler::STimingView::AddOverlayWidget

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 3996 · function

```
void UE::Insights::TimingProfiler::STimingView::AddOverlayWidget(const TSharedRef<SWidget> & InWidget)
```

AST · строки 3996–4005

```
3998 Если (ExtensionOverlay.IsValid())
4000   Операция — ExtensionOverlay->AddSlot() [ InWidget ]
```

<a id="sym-981921"></a>

## UE::Insights::TimingProfiler::STimingView::SetAndCenterOnTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4009 · function

```
void UE::Insights::TimingProfiler::STimingView::SetAndCenterOnTimeMarker(double Time)
```

AST · строки 4009–4022

```
4011 Вызывает SetTimeMarker(Time)
4013 Объявляет — double MinT, MaxT;
4014 Вызывает Viewport.GetHorizontalScrollLimits(MinT, MaxT)
4015 Объявляет — const double ViewportDuration = Viewport.GetDuration();
4016 Обновляет MinT операцией += с ViewportDuration / 2
4017 Обновляет MaxT операцией += с ViewportDuration / 2
4018 Записывает в Time значение FMath::Clamp<double>(Time, MinT, MaxT)
4020 Записывает в Time значение Viewport.AlignTimeToPixel(Time)
4021 Вызывает CenterOnTimeInterval(Time, 0.0)
```

<a id="sym-981922"></a>

## UE::Insights::TimingProfiler::STimingView::SelectToTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4026 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectToTimeMarker(double Time)
```

AST · строки 4026–4039

```
4028 Объявляет — const double TimeMarker = GetTimeMarker();
4029 Если (TimeMarker < Time)
4031   Вызывает SelectTimeInterval(TimeMarker, Time - TimeMarker)
4033 Иначе
4035   Вызывает SelectTimeInterval(Time, TimeMarker - Time)
4038 Вызывает SetTimeMarker(Time)
```

<a id="sym-981923"></a>

## UE::Insights::TimingProfiler::STimingView::SetTimeMarkersVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4043 · function

```
void UE::Insights::TimingProfiler::STimingView::SetTimeMarkersVisible(bool bIsMarkersTrackVisible)
```

AST · строки 4043–4065

```
4045 Если (MarkersTrack->IsVisible() != bIsMarkersTrackVisible)
4047   Вызывает MarkersTrack->SetVisibilityFlag(bIsMarkersTrackVisible)
4049   Если (MarkersTrack->IsVisible())
4051     Если (Viewport.GetScrollPosY() != 0.0f)
4053       Вызывает UE_LOGF(LogTimingProfiler, Log, "SetTimeMarkersVisible!!!")
4054       Вызывает Viewport.SetScrollPosY(Viewport.GetScrollPosY() + MarkersTrack->GetHeight())
4057     Вызывает MarkersTrack->SetDirtyFlag()
4059   Иначе
4061     Вызывает UE_LOGF(LogTimingProfiler, Log, "SetTimeMarkersVisible!!!")
4062     Вызывает Viewport.SetScrollPosY(Viewport.GetScrollPosY() - MarkersTrack->GetHeight())
```

<a id="sym-981924"></a>

## UE::Insights::TimingProfiler::STimingView::SetDrawOnlyBookmarks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4069 · function

```
void UE::Insights::TimingProfiler::STimingView::SetDrawOnlyBookmarks(bool bIsBookmarksTrack)
```

AST · строки 4069–4087

```
4071 Если (MarkersTrack->IsBookmarksTrack() != bIsBookmarksTrack)
4073   Объявляет — const float PrevHeight = MarkersTrack->GetHeight();
4074   Вызывает MarkersTrack->SetBookmarksTrackFlag(bIsBookmarksTrack)
4076   Если (MarkersTrack->IsVisible())
4078     Если (Viewport.GetScrollPosY() != 0.0f)
4080       Вызывает UE_LOGF(LogTimingProfiler, Log, "SetDrawOnlyBookmarks!!!")
4081       Вызывает Viewport.SetScrollPosY(Viewport.GetScrollPosY() + MarkersTrack->GetHeight() - PrevHeight)
4084     Вызывает MarkersTrack->SetDirtyFlag()
```

<a id="sym-981925"></a>

## UE::Insights::TimingProfiler::STimingView::GetTrackAt

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4091 · function

```
const TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::GetTrackAt(float InPosX,float InPosY) const
```

AST · строки 4091–4153

```
4093 Объявляет — TSharedPtr<FBaseTimingTrack> FoundTrack;
4095 Если (InPosY < Viewport.GetPosY())
4099 Иначе
4099   Если (InPosY < Viewport.GetPosY() + Viewport.GetTopOffset())
4102     Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : TopDockedTracks)
4104       Объявляет — const FBaseTimingTrack& Track = *TrackPtr;
4105       Если (TrackPtr->IsVisible())
4107         Если (InPosY >= Track.GetPosY() && InPosY < Track.GetPosY() + Track.GetHeight())
4109           Записывает в FoundTrack значение TrackPtr
4110           Выходит из ближайшего цикла или switch — break;
4115   Иначе
4115     Если (InPosY < Viewport.GetPosY() + Viewport.GetHeight() - Viewport.GetBottomOffset())
4118       Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
4120         Объявляет — const FBaseTimingTrack& Track = *TrackPtr;
4121         Если (Track.IsVisible())
4123           Если (InPosY >= Track.GetPosY() && InPosY < Track.GetPosY() + Track.GetHeight())
4125             Записывает в FoundTrack значение TrackPtr
4126             Выходит из ближайшего цикла или switch — break;
4131     Иначе
4131       Если (InPosY < Viewport.GetPosY() + Viewport.GetHeight())
4134         Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : BottomDockedTracks)
4136           Объявляет — const FBaseTimingTrack& Track = *TrackPtr;
4137           Если (TrackPtr->IsVisible())
4139             Если (InPosY >= Track.GetPosY() && InPosY < Track.GetPosY() + Track.GetHeight())
4141               Записывает в FoundTrack значение TrackPtr
4142               Выходит из ближайшего цикла или switch — break;
4147       Иначе
4152 Возвращает FoundTrack
```

<a id="sym-981926"></a>

## UE::Insights::TimingProfiler::EventBelongsToTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4157 · function

```
bool UE::Insights::TimingProfiler::EventBelongsToTrack(const ITimingEvent & Event,const FBaseTimingTrack * Track)
```

AST · строки 4157–4173

```
4159 Если (Track == nullptr)
4161   Возвращает false
4164 Перебор — for (const TSharedRef<FBaseTimingTrack>& ChildTrack : Track->GetChildTracks())
4166   Если (EventBelongsToTrack(Event, &*ChildTrack))
4168     Возвращает true
4172 Возвращает &Event.GetTrack().Get() == Track
```

<a id="sym-981927"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateHoveredTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4177 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdateHoveredTimingEvent(float InMousePosX,float InMousePosY)
```

AST · строки 4177–4242

```
4179 Объявляет — TSharedPtr<FBaseTimingTrack> NewHoveredTrack = GetTrackAt(InMousePosX, InMousePosY);
4180 Если (NewHoveredTrack != HoveredTrack)
4182   Записывает в HoveredTrack значение NewHoveredTrack
4183   Вызывает OnHoveredTrackChangedDelegate.Broadcast(HoveredTrack)
4186 Объявляет — TSharedPtr<const ITimingEvent> NewHoveredEvent;
4187 Если (HoveredTrack.IsValid())
4189   Объявляет — FStopwatch Stopwatch;
4190   Вызывает Stopwatch.Start()
4192   Записывает в NewHoveredEvent значение HoveredTrack->GetEvent(InMousePosX, InMousePosY, Viewport)
4194   Вызывает Stopwatch.Stop()
4195   Объявляет — const double DT = Stopwatch.GetAccumulatedTime();
4196   Если (DT > 0.001)
4198     Вызывает UE_LOGF(LogTimingProfiler, Log, "HoveredTrack [%g, %g] GetEvent: %.1f ms", InMousePosX, InMousePosY, DT * 1000.0)
4202 Если (NewHoveredEvent.IsValid())
4204   Если (!HoveredEvent.IsValid() || !NewHoveredEvent->Equals(*HoveredEvent))
4206     Объявляет — FStopwatch Stopwatch;
4207     Вызывает Stopwatch.Start()
4209     Записывает в HoveredEvent значение NewHoveredEvent
4210     Вызывает ensure(EventBelongsToTrack(*HoveredEvent, HoveredTrack.Get()))
4211     Вызывает HoveredTrack->UpdateEventStats(const_cast<ITimingEvent&>(*HoveredEvent))
4213     Вызывает Stopwatch.Update()
4214     Объявляет — const double T1 = Stopwatch.GetAccumulatedTime();
4216     Вызывает HoveredTrack->InitTooltip(Tooltip, *HoveredEvent)
4218     Вызывает Stopwatch.Update()
4219     Объявляет — const double T2 = Stopwatch.GetAccumulatedTime();
4221     Вызывает OnHoveredEventChangedDelegate.Broadcast(HoveredEvent)
4223     Вызывает Stopwatch.Update()
4224     Объявляет — const double T3 = Stopwatch.GetAccumulatedTime();
4225     Если (T3 > 0.001)
4227       Вызывает UE_LOGF(LogTimingProfiler, Log, "HoveredTrack [%g, %g] Tooltip: %.1f ms (%.1f + %.1f + %.1f)", InMousePosX, InMousePosY, T3 * 1000.0, T1 * 1000.0, (T2 - T1) * 1000.0, (T3 - T2) * 1000.0)
4231   Вызывает Tooltip.SetDesiredOpacity(1.0f)
4233 Иначе
4235   Если (HoveredEvent.IsValid())
4237     Вызывает HoveredEvent.Reset()
4238     Вызывает OnHoveredEventChangedDelegate.Broadcast(HoveredEvent)
4240   Вызывает Tooltip.SetDesiredOpacity(0.0f)
```

<a id="sym-981928"></a>

## UE::Insights::TimingProfiler::STimingView::OnSelectedTimingEventChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4246 · function

```
void UE::Insights::TimingProfiler::STimingView::OnSelectedTimingEventChanged()
```

AST · строки 4246–4255

```
4248 Если (SelectedEvent.IsValid())
4250   Вызывает SelectedEvent->GetTrack()->UpdateEventStats(const_cast<ITimingEvent&>(*SelectedEvent))
4251   Вызывает SelectedEvent->GetTrack()->OnEventSelected(*SelectedEvent)
4254 Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
```

<a id="sym-981929"></a>

## UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4259 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingTrack()
```

Передаёт управление SelectTimingTrack с аргументами HoveredTrack, false. Сам вызов записан как отдельная инструкция.

AST · строки 4259–4262

```
4261 Вызывает SelectTimingTrack(HoveredTrack, false)
```

<a id="sym-981930"></a>

## UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4266 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingEvent()
```

Передаёт управление SelectTimingEvent с аргументами HoveredEvent, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 4266–4269

```
4268 Вызывает SelectTimingEvent(HoveredEvent, false, false)
```

<a id="sym-981931"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimingTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4273 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectTimingTrack(const TSharedPtr<FBaseTimingTrack> InTrack,bool bBringTrackIntoView)
```

AST · строки 4273–4298

```
4275 Если (SelectedTrack != InTrack)
4277   Записывает в SelectedTrack значение InTrack
4279   Если (SelectedTrack.IsValid())
4281     Если (bBringTrackIntoView && SelectedTrack->GetLocation() == ETimingTrackLocation::Scrollable)
4284       Объявляет — TSharedPtr<FBaseTimingTrack> ParentTrack = SelectedTrack->GetParentTrack().Pin();
4285       Если (ParentTrack.IsValid())
4287         Вызывает BringScrollableTrackIntoView(*ParentTrack)
4289       Иначе
4291         Вызывает BringScrollableTrackIntoView(*SelectedTrack)
4296   Вызывает OnSelectedTrackChangedDelegate.Broadcast(SelectedTrack)
```

<a id="sym-981932"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4302 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectTimingEvent(const TSharedPtr<const ITimingEvent> InEvent,bool bBringEventIntoViewHorizontally,bool bBringEventIntoViewVertically)
```

AST · строки 4302–4325

```
4304 Если (SelectedEvent != InEvent)
4306   Записывает в SelectedEvent значение InEvent
4308   Если (SelectedEvent.IsValid())
4310     Записывает в LastSelectionType значение ESelectionType::TimingEvent
4311     Если (bBringEventIntoViewHorizontally)
4313       Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
4315     Если (bBringEventIntoViewVertically)
4317       Записывает в bBringSelectedEventIntoViewVerticallyOnNextTick значение true
4319       Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::VLayoutChanged)
4323   Вызывает OnSelectedTimingEventChanged()
```

<a id="sym-981933"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleGraphSeries

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4329 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleGraphSeries(const TSharedPtr<const ITimingEvent> InEvent)
```

AST · строки 4329–4338

```
4331 Если (InEvent.Get() && InEvent.Get()->Is<FThreadTrackEvent>() && IsInTimingProfiler())
4333   Объявляет — const FThreadTrackEvent& TrackEvent = InEvent.Get()->As<FThreadTrackEvent>();
4335   Объявляет — using namespace UE::Insights::TimingProfiler;
4336   Вызывает FTimingProfilerManager::Get()->ToggleTimingViewMainGraphEventSeries(TrackEvent.GetTimerId())
```

<a id="sym-981934"></a>

## UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4342 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent()
```

AST · строки 4342–4366

```
4344 Если (SelectedEvent.IsValid())
4346   Объявляет — const uint32 Depth = SelectedEvent->GetDepth();
4347   Объявляет — const double StartTime = SelectedEvent->GetStartTime();
4348   Объявляет — const double EndTime = SelectedEvent->GetEndTime();
4350   Объявляет — auto EventFilter = [Depth, StartTime, EndTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { return EventDepth == Depth && (EventStartTime < StartTime || EventEndTime < EndTime); };
4356   Объявляет — const TSharedPtr<const ITimingEvent> LeftEvent = SelectedEvent->GetTrack()->SearchEvent( FTimingEventSearchParameters(0.0, StartTime, ETimingEventSearchFlags::SearchAll, EventFilter));
4359   Если (LeftEvent.IsValid())
4361     Записывает в SelectedEvent значение LeftEvent
4362     Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
4363     Вызывает OnSelectedTimingEventChanged()
```

<a id="sym-981935"></a>

## UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent::__anon2d3a19100902

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4351 · function

```
UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent::__anon2d3a19100902(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 4351–4354

```
4350 Захват лямбды — [Depth, StartTime, EndTime]
4352 Возвращает EventDepth == Depth && (EventStartTime < StartTime || EventEndTime < EndTime)
```

<a id="sym-981936"></a>

## UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4370 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent()
```

AST · строки 4370–4394

```
4372 Если (SelectedEvent.IsValid())
4374   Объявляет — const uint32 Depth = SelectedEvent->GetDepth();
4375   Объявляет — const double StartTime = SelectedEvent->GetStartTime();
4376   Объявляет — const double EndTime = SelectedEvent->GetEndTime();
4378   Объявляет — auto EventFilter = [Depth, StartTime, EndTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { return EventDepth == Depth && (EventStartTime > StartTime || EventEndTime > EndTime); };
4384   Объявляет — const TSharedPtr<const ITimingEvent> RightEvent = SelectedEvent->GetTrack()->SearchEvent( FTimingEventSearchParameters(EndTime, Viewport.GetMaxValidTime(), ETimingEventSearchFlags::StopAtFirstMatch, EventFilter));
4387   Если (RightEvent.IsValid())
4389     Записывает в SelectedEvent значение RightEvent
4390     Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
4391     Вызывает OnSelectedTimingEventChanged()
```

<a id="sym-981937"></a>

## UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent::__anon2d3a19100a02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4379 · function

```
UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent::__anon2d3a19100a02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 4379–4382

```
4378 Захват лямбды — [Depth, StartTime, EndTime]
4380 Возвращает EventDepth == Depth && (EventStartTime > StartTime || EventEndTime > EndTime)
```

<a id="sym-981938"></a>

## UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4398 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent()
```

AST · строки 4398–4424

```
4400 Если (SelectedEvent.IsValid() && SelectedEvent->GetDepth() > 0)
4403   Объявляет — const uint32 Depth = SelectedEvent->GetDepth() - 1;
4404   Объявляет — const double StartTime = SelectedEvent->GetStartTime();
4405   Объявляет — const double EndTime = SelectedEvent->GetEndTime();
4407   Объявляет — auto EventFilter = [Depth, StartTime, EndTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { return EventDepth == Depth && EventStartTime <= EndTime && EventEndTime >= StartTime; };
4414   Объявляет — const TSharedPtr<const ITimingEvent> UpEvent = SelectedEvent->GetTrack()->SearchEvent( FTimingEventSearchParameters(StartTime, EndTime, ETimingEventSearchFlags::StopAtFirstMatch, EventFilter));
4417   Если (UpEvent.IsValid())
4419     Записывает в SelectedEvent значение UpEvent
4420     Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
4421     Вызывает OnSelectedTimingEventChanged()
```

<a id="sym-981939"></a>

## UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent::__anon2d3a19100b02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4408 · function

```
UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent::__anon2d3a19100b02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 4408–4412

```
4407 Захват лямбды — [Depth, StartTime, EndTime]
4409 Возвращает EventDepth == Depth && EventStartTime <= EndTime && EventEndTime >= StartTime
```

<a id="sym-981940"></a>

## UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4428 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent()
```

AST · строки 4428–4462

```
4430 Если (SelectedEvent.IsValid())
4432   Объявляет — const uint32 Depth = SelectedEvent->GetDepth() + 1;
4433   Объявляет — const double StartTime = SelectedEvent->GetStartTime();
4434   Объявляет — const double EndTime = SelectedEvent->GetEndTime();
4435   Объявляет — double LargestDuration = 0.0;
4437   Объявляет — auto EventFilter = [Depth, StartTime, EndTime, &LargestDuration](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime - EventStartTime; return Duration > LargestDuration && EventDepth == Depth && EventStartTime <= EndTime && EventEndTime >= StartTime; };
4446   Объявляет — auto EventMatched = [&LargestDuration](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime - EventStartTime; LargestDuration = Duration; };
4452   Объявляет — const TSharedPtr<const ITimingEvent> DownEvent = SelectedEvent->GetTrack()->SearchEvent( FTimingEventSearchParameters(StartTime, EndTime, ETimingEventSearchFlags::SearchAll, EventFilter, EventMatched));
4455   Если (DownEvent.IsValid())
4457     Записывает в SelectedEvent значение DownEvent
4458     Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
4459     Вызывает OnSelectedTimingEventChanged()
```

<a id="sym-981941"></a>

## UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent::__anon2d3a19100c02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4438 · function

```
UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent::__anon2d3a19100c02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 4438–4444

```
4437 Захват лямбды — [Depth, StartTime, EndTime, &LargestDuration]
4439 Объявляет — const double Duration = EventEndTime - EventStartTime;
4440 Возвращает Duration > LargestDuration && EventDepth == Depth && EventStartTime <= EndTime && EventEndTime >= StartTime
```

<a id="sym-981942"></a>

## UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent::__anon2d3a19100d02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4447 · function

```
UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent::__anon2d3a19100d02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 4447–4450

```
4446 Захват лямбды — [&LargestDuration]
4448 Объявляет — const double Duration = EventEndTime - EventStartTime;
4449 Записывает в LargestDuration значение Duration
```

<a id="sym-981943"></a>

## UE::Insights::TimingProfiler::STimingView::FrameSelection

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4466 · function

```
void UE::Insights::TimingProfiler::STimingView::FrameSelection()
```

AST · строки 4466–4538

```
4468 Объявляет — double StartTime, EndTime;
4470 Объявляет — ESelectionType Type = ESelectionType::None;
4472 Если (LastSelectionType == ESelectionType::TimingEvent)
4475   Если (SelectedEvent.IsValid())
4477     Записывает в Type значение ESelectionType::TimingEvent
4481   Записывает в LastSelectionType значение ESelectionType::TimeRange
4483 Иначе
4483   Если (LastSelectionType == ESelectionType::TimeRange)
4486     Если (SelectionEndTime > SelectionStartTime)
4488       Записывает в Type значение ESelectionType::TimeRange
4492     Записывает в LastSelectionType значение ESelectionType::TimingEvent
4496 Если (LastSelectionType == ESelectionType::None || Type == ESelectionType::None)
4499   Если (SelectedEvent.IsValid())
4501     Записывает в Type значение ESelectionType::TimingEvent
4503   Иначе
4505     Записывает в Type значение ESelectionType::TimeRange
4509 Если (Type == ESelectionType::TimingEvent)
4512   Записывает в StartTime значение SelectedEvent->GetStartTime()
4513   Записывает в EndTime значение Viewport.RestrictEndTime(SelectedEvent->GetEndTime())
4514   Если (EndTime == StartTime)
4516     Обновляет EndTime операцией += с 1.0 / Viewport.GetScaleX()
4518   Если (SelectedEvent->GetTrack()->GetLocation() == ETimingTrackLocation::Scrollable)
4520     Вызывает BringScrollableTrackIntoView(*SelectedEvent->GetTrack())
4523 Иначе
4526   Записывает в StartTime значение SelectionStartTime
4527   Записывает в EndTime значение Viewport.RestrictEndTime(SelectionEndTime)
4530 Если (EndTime > StartTime)
4532   Объявляет — const double Duration = EndTime - StartTime;
4533   Если (Viewport.ZoomOnTimeInterval(StartTime - Duration * 0.1, Duration * 1.2))
4535     Вызывает UpdateHorizontalScrollBar()
```

<a id="sym-981944"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4542 · function

```
void UE::Insights::TimingProfiler::STimingView::SetEventFilter(const TSharedPtr<ITimingEventFilter> InEventFilter)
```

AST · строки 4542–4546

```
4544 Записывает в TimingEventFilter значение InEventFilter
4545 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981945"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleEventFilterByEventType

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4550 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleEventFilterByEventType(const uint64 EventType)
```

AST · строки 4550–4564

```
4552 Если (IsFilterByEventType(EventType))
4554   Вызывает SetEventFilter(nullptr)
4556 Иначе
4558   Вызывает LLM_SCOPE_BYTAG(Insights)
4559   Объявляет — TSharedRef<FTimingEventFilterByEventType> NewEventFilter = MakeShared<FTimingEventFilterByEventType>(EventType);
4560   Вызывает NewEventFilter->SetFilterByTrackTypeName(true)
4561   Вызывает NewEventFilter->SetTrackTypeName(FThreadTimingTrack::GetStaticTypeName())
4562   Вызывает SetEventFilter(NewEventFilter)
```

<a id="sym-981946"></a>

## UE::Insights::TimingProfiler::STimingView::IsFilterByEventType

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4568 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsFilterByEventType(const uint64 EventType) const
```

AST · строки 4568–4578

```
4570 Если (TimingEventFilter.IsValid() && TimingEventFilter->Is<FTimingEventFilterByEventType>())
4573   Объявляет — const FTimingEventFilterByEventType& EventFilterByEventType = TimingEventFilter->As<FTimingEventFilterByEventType>();
4574   Возвращает EventFilterByEventType.GetEventType() == EventType
4577 Возвращает false
```

<a id="sym-981947"></a>

## UE::Insights::TimingProfiler::STimingView::CreateCompactMenuLine

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4582 · function

```
void UE::Insights::TimingProfiler::STimingView::CreateCompactMenuLine(FMenuBuilder & MenuBuilder,FText Label,TSharedRef<SWidget> InnerWidget) const
```

AST · строки 4582–4611

```
4584 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(-8.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(140.0f) .HAlign(HAlign_Right) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(Label) ] ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 1.0f, 8.0f, 1.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ InnerWidget ] ;
4610 Вызывает MenuBuilder.AddWidget(Widget, FText(), true)
```

<a id="sym-981948"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4615 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu()
```

AST · строки 4615–4719

```
4617 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
4619 Вызывает MenuBuilder.BeginSection("AutoScrollOptions", LOCTEXT("CompactAutoScrollOptionsMenu_Section", "Auto-Scroll Options"))
4621 Вызывает CreateCompactMenuLine(MenuBuilder, LOCTEXT("FrameAlignment", "Frame Alignment:"), SNew(SSegmentedControl<int32>) .OnValueChanged_Lambda([this](int32 InValue) { SetAutoScrollFrameAlignment(InValue); }) .Value_Lambda([this] { return AutoScrollFrameAlignment; }) + SSegmentedControl<int32>::Slot(-1) .Text(LOCTEXT("None", "None")) .ToolTip(LOCTEXT("AutoScrollNoFrameAlignment_Tooltip", "Disables the frame alignment (when auto-scrolling).")) + SSegmentedControl<int32>::Slot((int32)TraceFrameType_Game) .Text(LOCTEXT("Game", "Game")) .ToolTip(LOCTEXT("AutoScrollAlignWithGameFrames_Tooltip", "Aligns the viewport's center position with the start time of a Game frame (when auto-scrolling).")) + SSegmentedControl<int32>::Slot((int32)TraceFrameType_Rendering) .Text(LOCTEXT("Rendering", "Rendering")) .ToolTip(LOCTEXT("AutoScrollAlignWithRenderingFrames_Tooltip", "Aligns the viewport's center position with the start time of a Rendering frame (when auto-scrolling).")) )
4637 Вызывает CreateCompactMenuLine(MenuBuilder, LOCTEXT("ViewportOffset", "Viewport Offset:"), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .MinDesiredWidth(40.0f) .HintText(LOCTEXT("ViewportOffsetCustomHint", "Custom")) .Text_Lambda([this] { const FString ValueStr = (AutoScrollViewportOffsetPercent == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%g%%"), AutoScrollViewportOffsetPercent * 100.0); return FText::FromString(ValueStr); }) .OnTextChanged_Lambda([this](const FText& InText) { double OffsetPercent = FCString::Atof(*InText.ToString()); SetAutoScrollViewportOffset(OffsetPercent * 0.01); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSegmentedControl<double>) .OnValueChanged_Lambda([this](double InValue) { SetAutoScrollViewportOffset(InValue); }) .Value_Lambda([this] { return AutoScrollViewportOffsetPercent; }) + SSegmentedControl<double>::Slot(-0.1) .Text(LOCTEXT("AutoScrollViewportOffset-10", "-10%")) .ToolTip(LOCTEXT("AutoScrollViewportOffset-10_Tooltip", "Sets the viewport offset to -10% (i.e. backward) of the viewport's width (when auto-scrolling).\nAvoids flickering as the end of the session will be outside of the viewport.")) + SSegmentedControl<double>::Slot(0.0) .Text(LOCTEXT("AutoScrollViewportOffset0", "0")) .ToolTip(LOCTEXT("AutoScrollViewportOffset0_Tooltip", "Sets the viewport offset to 0 (when auto-scrolling).\nThe right side of the viewport will correspond to the current session time.")) + SSegmentedControl<double>::Slot(+0.1) .Text(LOCTEXT("AutoScrollViewportOffset+10", "+10%")) .ToolTip(LOCTEXT("AutoScrollViewportOffset+10_Tooltip", "Sets the viewport offset to +10% (i.e. forward) of the viewport's width (when auto-scrolling).\nAllows 10% empty space on the right side of the viewport.")) ] )
4675 Вызывает CreateCompactMenuLine(MenuBuilder, LOCTEXT("Delay", "Delay:"), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .MinDesiredWidth(40.0f) .HintText(LOCTEXT("AutoScrollDelayCustomHint", "Custom")) .Text_Lambda([this] { const FString ValueStr = (AutoScrollMinDelay == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%gs"), AutoScrollMinDelay); return FText::FromString(ValueStr); }) .OnTextChanged_Lambda([this](const FText& InText) { double Delay = FCString::Atof(*InText.ToString()); SetAutoScrollDelay(Delay); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSegmentedControl<double>) .OnValueChanged_Lambda([this](double InValue) { SetAutoScrollDelay(InValue); }) .Value_Lambda([this] { return AutoScrollMinDelay; }) + SSegmentedControl<double>::Slot(0.0) .Text(LOCTEXT("AutoScrollDelay0", "0")) .ToolTip(LOCTEXT("AutoScrollDelay0_Tooltip", "Sets the time delay of the auto-scroll update to 0.")) + SSegmentedControl<double>::Slot(0.3) .Text(LOCTEXT("AutoScrollDelay300ms", "300ms")) .ToolTip(LOCTEXT("AutoScrollDelay300ms_Tooltip", "Sets the time delay of the auto-scroll update to 300ms.")) + SSegmentedControl<double>::Slot(1.0) .Text(LOCTEXT("AutoScrollDelay1s", "1s")) .ToolTip(LOCTEXT("AutoScrollDelay1s_Tooltip", "Sets the time delay of the auto-scroll update to 1s.")) + SSegmentedControl<double>::Slot(3.0) .Text(LOCTEXT("AutoScrollDelay3s", "3s")) .ToolTip(LOCTEXT("AutoScrollDelay3s_Tooltip", "Sets the time delay of the auto-scroll update to 3s.")) ] )
4716 Вызывает MenuBuilder.EndSection()
4718 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981949"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19100e02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4624 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19100e02(int32 InValue)
```

Лямбда AST · строки 4624–4624

```
4624 Захват лямбды — [this]
4624 Вызывает SetAutoScrollFrameAlignment(InValue)
```

<a id="sym-981950"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19100f02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4625 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19100f02
```

Лямбда AST · строки 4625–4625

```
4625 Захват лямбды — [this]
4625 Возвращает AutoScrollFrameAlignment
```

<a id="sym-981951"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101002

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4647 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101002
```

Лямбда AST · строки 4647–4650

```
4646 Захват лямбды — [this]
4648 Объявляет — const FString ValueStr = (AutoScrollViewportOffsetPercent == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%g%%"), AutoScrollViewportOffsetPercent * 100.0);
4649 Возвращает FText::FromString(ValueStr)
```

<a id="sym-981952"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101102

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4652 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101102(const FText& InText)
```

Лямбда AST · строки 4652–4655

```
4651 Захват лямбды — [this]
4653 Объявляет — double OffsetPercent = FCString::Atof(*InText.ToString());
4654 Вызывает SetAutoScrollViewportOffset(OffsetPercent * 0.01)
```

<a id="sym-981953"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101202

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4661 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101202(double InValue)
```

Лямбда AST · строки 4661–4661

```
4661 Захват лямбды — [this]
4661 Вызывает SetAutoScrollViewportOffset(InValue)
```

<a id="sym-981954"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101302

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4662 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101302
```

Лямбда AST · строки 4662–4662

```
4662 Захват лямбды — [this]
4662 Возвращает AutoScrollViewportOffsetPercent
```

<a id="sym-981955"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101402

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4685 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101402
```

Лямбда AST · строки 4685–4688

```
4684 Захват лямбды — [this]
4686 Объявляет — const FString ValueStr = (AutoScrollMinDelay == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%gs"), AutoScrollMinDelay);
4687 Возвращает FText::FromString(ValueStr)
```

<a id="sym-981956"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101502

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4690 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101502(const FText& InText)
```

Лямбда AST · строки 4690–4693

```
4689 Захват лямбды — [this]
4691 Объявляет — double Delay = FCString::Atof(*InText.ToString());
4692 Вызывает SetAutoScrollDelay(Delay)
```

<a id="sym-981957"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101602

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4699 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101602(double InValue)
```

Лямбда AST · строки 4699–4699

```
4699 Захват лямбды — [this]
4699 Вызывает SetAutoScrollDelay(InValue)
```

<a id="sym-981958"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101702

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4700 · function

```
UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu::__anon2d3a19101702
```

Лямбда AST · строки 4700–4700

```
4700 Захват лямбды — [this]
4700 Возвращает AutoScrollMinDelay
```

<a id="sym-981959"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4723 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu()
```

AST · строки 4723–4910

```
4725 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
4726 Вызывает MenuBuilder.SetSearchable(false)
4728 Вызывает MenuBuilder.BeginSection("Alignment", LOCTEXT("AutoScrollOptionsMenu_Section_Alignment", "Alignment"))
4730 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollNoFrameAlignment", "None"), LOCTEXT("AutoScrollNoFrameAlignment_Tooltip", "Disables the frame alignment (when auto-scrolling)."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollFrameAlignment, -1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollFrameAlignment, -1)), NAME_None, EUserInterfaceActionType::RadioButton )
4741 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollAlignWithGameFrames", "Game Frames"), LOCTEXT("AutoScrollAlignWithGameFrames_Tooltip", "Aligns the viewport's center position with the start time of a Game frame (when auto-scrolling)."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollFrameAlignment, (int32)TraceFrameType_Game), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollFrameAlignment, (int32)TraceFrameType_Game)), NAME_None, EUserInterfaceActionType::RadioButton )
4752 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollAlignWithRenderingFrames", "Rendering Frames"), LOCTEXT("AutoScrollAlignWithRenderingFrames_Tooltip", "Aligns the viewport's center position with the start time of a Rendering frame (when auto-scrolling)."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollFrameAlignment, (int32)TraceFrameType_Rendering), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollFrameAlignment, (int32)TraceFrameType_Rendering)), NAME_None, EUserInterfaceActionType::RadioButton )
4763 Вызывает MenuBuilder.EndSection()
4765 Вызывает MenuBuilder.BeginSection("ViewportOffset", LOCTEXT("AutoScrollOptionsMenu_Section_ViewportOffset", "Viewport Offset"))
4767 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollViewportOffset-10", "-10%"), LOCTEXT("AutoScrollViewportOffset-10_Tooltip", "Sets the viewport offset to -10% (i.e. backward) of the viewport's width (when auto-scrolling).\nAvoids flickering as the end of the session will be outside of the viewport."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollViewportOffset, -0.1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollViewportOffset, -0.1)), NAME_None, EUserInterfaceActionType::RadioButton )
4778 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollViewportOffset0", "0"), LOCTEXT("AutoScrollViewportOffset0_Tooltip", "Sets the viewport offset to 0 (when auto-scrolling).\nThe right side of the viewport will correspond to the current session time."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollViewportOffset, 0.0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollViewportOffset, 0.0)), NAME_None, EUserInterfaceActionType::RadioButton )
4789 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollViewportOffset+10", "+10%"), LOCTEXT("AutoScrollViewportOffset+10_Tooltip", "Sets the viewport offset to +10% (i.e. forward) of the viewport's width (when auto-scrolling).\nAllows 10% empty space on the right side of the viewport."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollViewportOffset, +0.1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollViewportOffset, +0.1)), NAME_None, EUserInterfaceActionType::RadioButton )
4800 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return AutoScrollViewportOffsetPercent != 0.0 && AutoScrollViewportOffsetPercent != -0.1 && AutoScrollViewportOffsetPercent != +0.1; })), SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 12.0f, 0.0f)) [ SNew(SEditableTextBox) .HintText(LOCTEXT("ViewportOffsetCustomHint", "Custom")) .Text_Lambda([this] { const FString ValueStr = (AutoScrollViewportOffsetPercent == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%g%%"), AutoScrollViewportOffsetPercent * 100.0); return FText::FromString(ValueStr); }) .OnTextChanged_Lambda([this](const FText& InText) { double OffsetPercent = FCString::Atof(*InText.ToString()); SetAutoScrollViewportOffset(OffsetPercent * 0.01); }) ], NAME_None, LOCTEXT("AutoScrollViewportOffsetCustom_Tooltip", "Sets a custom value for the viewport offset as percent from viewport's width (when auto-scrolling)."), EUserInterfaceActionType::RadioButton )
4829 Вызывает MenuBuilder.EndSection()
4831 Вызывает MenuBuilder.BeginSection("Delay", LOCTEXT("AutoScrollOptionsMenu_Section_Delay", "Delay"))
4833 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollDelay0", "0"), LOCTEXT("AutoScrollDelay0_Tooltip", "Sets the time delay of the auto-scroll update to 0."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollDelay, 0.0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollDelay, 0.0)), NAME_None, EUserInterfaceActionType::RadioButton )
4844 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollDelay300ms", "300ms"), LOCTEXT("AutoScrollDelay300ms_Tooltip", "Sets the time delay of the auto-scroll update to 300ms."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollDelay, 0.3), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollDelay, 0.3)), NAME_None, EUserInterfaceActionType::RadioButton )
4855 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollDelay1s", "1s"), LOCTEXT("AutoScrollDelay1s_Tooltip", "Sets the time delay of the auto-scroll update to 1s."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollDelay, 1.0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollDelay, 1.0)), NAME_None, EUserInterfaceActionType::RadioButton )
4866 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoScrollDelay3s", "3s"), LOCTEXT("AutoScrollDelay3s_Tooltip", "Sets the time delay of the auto-scroll update to 3s."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STimingView::SetAutoScrollDelay, 3.0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CompareAutoScrollDelay, 3.0)), NAME_None, EUserInterfaceActionType::RadioButton )
4877 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return AutoScrollMinDelay != 0.0 && AutoScrollMinDelay != 0.3 && AutoScrollMinDelay != 1.0 && AutoScrollMinDelay != 3.0; })), SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 12.0f, 0.0f)) [ SNew(SEditableTextBox) .HintText(LOCTEXT("AutoScrollDelayCustomHint", "Custom")) .Text_Lambda([this] { const FString ValueStr = (AutoScrollMinDelay == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%gs"), AutoScrollMinDelay); return FText::FromString(ValueStr); }) .OnTextChanged_Lambda([this](const FText& InText) { double Delay = FCString::Atof(*InText.ToString()); SetAutoScrollDelay(Delay); }) ], NAME_None, LOCTEXT("AutoScrollDelayCustom_Tooltip", "Sets a custom time delay (in seconds) for the auto-scroll update."), EUserInterfaceActionType::RadioButton )
4907 Вызывает MenuBuilder.EndSection()
4909 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981960"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101802

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4803 · function

```
bool UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101802()
```

Лямбда AST · строки 4803–4807

```
4802 Захват лямбды — [this]
4804 Возвращает AutoScrollViewportOffsetPercent != 0.0 && AutoScrollViewportOffsetPercent != -0.1 && AutoScrollViewportOffsetPercent != +0.1
```

<a id="sym-981961"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101902

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4814 · function

```
UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101902
```

Лямбда AST · строки 4814–4817

```
4813 Захват лямбды — [this]
4815 Объявляет — const FString ValueStr = (AutoScrollViewportOffsetPercent == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%g%%"), AutoScrollViewportOffsetPercent * 100.0);
4816 Возвращает FText::FromString(ValueStr)
```

<a id="sym-981962"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101a02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4819 · function

```
UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101a02(const FText& InText)
```

Лямбда AST · строки 4819–4822

```
4818 Захват лямбды — [this]
4820 Объявляет — double OffsetPercent = FCString::Atof(*InText.ToString());
4821 Вызывает SetAutoScrollViewportOffset(OffsetPercent * 0.01)
```

<a id="sym-981963"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101b02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4880 · function

```
bool UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101b02()
```

Лямбда AST · строки 4880–4885

```
4879 Захват лямбды — [this]
4881 Возвращает AutoScrollMinDelay != 0.0 && AutoScrollMinDelay != 0.3 && AutoScrollMinDelay != 1.0 && AutoScrollMinDelay != 3.0
```

<a id="sym-981964"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101c02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4892 · function

```
UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101c02
```

Лямбда AST · строки 4892–4895

```
4891 Захват лямбды — [this]
4893 Объявляет — const FString ValueStr = (AutoScrollMinDelay == 0.0) ? FString(TEXT("0")) : FString::Printf(TEXT("%gs"), AutoScrollMinDelay);
4894 Возвращает FText::FromString(ValueStr)
```

<a id="sym-981965"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101d02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4897 · function

```
UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu::__anon2d3a19101d02(const FText& InText)
```

Лямбда AST · строки 4897–4900

```
4896 Захват лямбды — [this]
4898 Объявляет — double Delay = FCString::Atof(*InText.ToString());
4899 Вызывает SetAutoScrollDelay(Delay)
```

<a id="sym-981966"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAllTracksMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4914 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeAllTracksMenu()
```

AST · строки 4914–4922

```
4916 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
4917 Вызывает MenuBuilder.SetSearchable(false)
4919 Вызывает CreateAllTracksMenu(MenuBuilder)
4921 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981967"></a>

## UE::Insights::TimingProfiler::STimingView::CreateAllTracksMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 4926 · function

```
void UE::Insights::TimingProfiler::STimingView::CreateAllTracksMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 4926–5017

```
4928 Объявляет — constexpr float MaxDesiredHeight = 24.0f + 8 * 18.0f;
4929 Объявляет — constexpr float MaxDesiredHeightScrollableTracks = 24.0f + 16 * 18.0f;
4930 Объявляет — constexpr float MinDesiredWidth = 300.0f;
4931 Объявляет — constexpr float MaxDesiredWidth = 300.0f;
4933 Если (TopDockedTracks.Num() > 0)
4935   Вызывает MenuBuilder.BeginSection("TopDockedTracks", LOCTEXT("ContextMenu_Section_TopDockedTracks", "Top Docked Tracks"))
4941   Вызывает MenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(MaxDesiredHeight) .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ SNew(STimingViewTrackList, SharedThis(this), ETimingTrackLocation::TopDocked) ], FText(), true)
4951   Вызывает MenuBuilder.EndSection()
4954 Если (ScrollableTracks.Num() > 0)
4956   Вызывает MenuBuilder.BeginSection("ScrollableTracks", LOCTEXT("ContextMenu_Section_ScrollableTracks", "Scrollable Tracks"))
4962   Вызывает MenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(0.0f, 0.0f)) .MaxDesiredHeight(MaxDesiredHeightScrollableTracks) .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ SNew(STimingViewTrackList, SharedThis(this), ETimingTrackLocation::Scrollable) ], FText(), true)
4973   Вызывает MenuBuilder.EndSection()
4976 Если (BottomDockedTracks.Num() > 0)
4978   Вызывает MenuBuilder.BeginSection("BottomDockedTracks", LOCTEXT("ContextMenu_Section_BottomDockedTracks", "Bottom Docked Tracks"))
4984   Вызывает MenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(MaxDesiredHeight) .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ SNew(STimingViewTrackList, SharedThis(this), ETimingTrackLocation::BottomDocked) ], FText(), true)
4994   Вызывает MenuBuilder.EndSection()
4997 Если (ForegroundTracks.Num() > 0)
4999   Вызывает MenuBuilder.BeginSection("ForegroundTracks", LOCTEXT("ContextMenu_Section_ForegroundTracks", "Foreground Tracks"))
5005   Вызывает MenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(MaxDesiredHeight) .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ SNew(STimingViewTrackList, SharedThis(this), ETimingTrackLocation::Foreground) ], FText(), true)
5015   Вызывает MenuBuilder.EndSection()
```

<a id="sym-981968"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCpuGpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5021 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeCpuGpuTracksFilterMenu()
```

AST с фрагментами · строки 5021–5055

```
5023 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
5026 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
5028   Вызывает Extender->ExtendGpuTracksFilterMenu(*this, MenuBuilder)
5030 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
5031   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
5033   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
5035     Вызывает Extender->ExtendGpuTracksFilterMenu(*CurrentTimingViewSession, MenuBuilder)
5037   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5041 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
5043   Вызывает Extender->ExtendCpuTracksFilterMenu(*this, MenuBuilder)
5045 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
5046   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5051   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5054 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981969"></a>

## UE::Insights::TimingProfiler::STimingView::MakeOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5059 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeOtherTracksFilterMenu()
```

AST с фрагментами · строки 5059–5087

```
5061 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
5063 Объявляет — const FTimingViewCommands& Commands = FTimingViewCommands::Get();
5065 Вызывает MenuBuilder.BeginSection("GraphTracks", LOCTEXT("ContextMenu_Section_GraphTracks", "Main Graph Track"))
5067 Вызывает MenuBuilder.AddMenuEntry(Commands.ShowMainGraphTrack)
5069 Вызывает MenuBuilder.EndSection()
5072 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
5074   Вызывает Extender->ExtendOtherTracksFilterMenu(*this, MenuBuilder)
5076 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
5077   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
5079   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
5081     Вызывает Extender->ExtendOtherTracksFilterMenu(*CurrentTimingViewSession, MenuBuilder)
5083   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5086 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981970"></a>

## UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5091 · function

```
bool UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_IsChecked() const
```

Возвращает результат GraphTrack->IsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5091–5094

```
5093 Возвращает GraphTrack->IsVisible()
```

<a id="sym-981971"></a>

## UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5098 · function

```
void UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_Execute()
```

Передаёт управление GraphTrack->ToggleVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5098–5101

```
5100 Вызывает GraphTrack->ToggleVisibility()
```

<a id="sym-981972"></a>

## UE::Insights::TimingProfiler::STimingView::MakePluginTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5105 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakePluginTracksFilterMenu()
```

AST с фрагментами · строки 5105–5125

```
5107 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
5110 Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
5112   Вызывает Extender->ExtendFilterMenu(*this, MenuBuilder)
5114 Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
5115   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ::Insights::ITimingViewSession* CurrentTimingViewSession = (::Insights::ITimingViewSession*)(Timing::ITimingViewSession*)this;
5117   Перебор — for (::Insights::ITimingViewExtender* Extender : GetOldExtenders())
5119     Вызывает Extender->ExtendFilterMenu(*CurrentTimingViewSession, MenuBuilder)
5121   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5124 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981973"></a>

## UE::Insights::TimingProfiler::STimingView::MakeViewModeMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5129 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeViewModeMenu()
```

AST · строки 5129–5153

```
5131 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
5133 Объявляет — const FTimingViewCommands& Commands = FTimingViewCommands::Get();
5135 Вызывает MenuBuilder.BeginSection("ViewMode", LOCTEXT("ContextMenu_Section_ViewMode", "View Mode"))
5137 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleCompactMode)
5138 Вызывает MenuBuilder.AddMenuEntry(Commands.AutoHideEmptyTracks)
5140 Вызывает MenuBuilder.EndSection()
5142 Вызывает CreateDepthLimitMenu(MenuBuilder)
5144 Вызывает CreateCpuThreadTrackColoringModeMenu(MenuBuilder)
5146 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Misc Settings"))
5148 Вызывает MenuBuilder.AddMenuEntry(Commands.PanningOnScreenEdges)
5150 Вызывает MenuBuilder.EndSection()
5152 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-981974"></a>

## UE::Insights::TimingProfiler::STimingView::IsCompactModeEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5157 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsCompactModeEnabled() const
```

Возвращает результат Viewport.IsLayoutCompactModeEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5157–5160

```
5159 Возвращает Viewport.IsLayoutCompactModeEnabled()
```

<a id="sym-981975"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleCompactMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5164 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleCompactMode()
```

Передаёт управление Viewport.SwitchLayoutCompactMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5164–5167

```
5166 Вызывает Viewport.SwitchLayoutCompactMode()
```

<a id="sym-981976"></a>

## UE::Insights::TimingProfiler::STimingView::IsAutoHideEmptyTracksEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5171 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsAutoHideEmptyTracksEnabled() const
```

AST · строки 5171–5174

```
5173 Возвращает (Viewport.GetLayout().TargetMinTimelineH == 0.0f)
```

<a id="sym-981977"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAutoHideEmptyTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5178 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleAutoHideEmptyTracks()
```

AST · строки 5178–5194

```
5180 Вызывает Viewport.ToggleLayoutMinTrackHeight()
5182 Перебор — for (const TSharedPtr<FBaseTimingTrack>& TrackPtr : ScrollableTracks)
5184   Если (TrackPtr->Is<FTimingEventsTrack>())
5186     Вызывает TrackPtr->SetHeight(0.0f)
5191 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
5192 Объявляет — const bool bIsEnabled = IsAutoHideEmptyTracksEnabled();
5193 Вызывает Settings.SetAndSaveAutoHideEmptyTracks(bIsEnabled)
```

<a id="sym-981978"></a>

## UE::Insights::TimingProfiler::STimingView::IsPanningOnScreenEdgesEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5198 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsPanningOnScreenEdgesEnabled() const
```

AST · строки 5198–5201

```
5200 Возвращает bAllowPanningOnScreenEdges
```

<a id="sym-981979"></a>

## UE::Insights::TimingProfiler::STimingView::TogglePanningOnScreenEdges

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5205 · function

```
void UE::Insights::TimingProfiler::STimingView::TogglePanningOnScreenEdges()
```

AST · строки 5205–5212

```
5207 Записывает в bAllowPanningOnScreenEdges значение !bAllowPanningOnScreenEdges
5210 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
5211 Вызывает Settings.SetAndSavePanningOnScreenEdges(bAllowPanningOnScreenEdges)
```

<a id="sym-981980"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5216 · function

```
void UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 5216–5370

```
5218 Вызывает MenuBuilder.BeginSection("TrackDepthLimits", LOCTEXT("ContextMenu_Section_TrackDepthLimits", "Track Depth Limits"))
5220 Ветка препроцессора — #if 0 // TODO
5221   Вызывает MenuBuilder.AddMenuEntry( FUIAction(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(-32.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .MinDesiredWidth(34.0f) .Text(LOCTEXT("TrackDepthLimitMin_Text", "Min")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SSegmentedControl<uint32>) .Value_Lambda([this] { return FTimingProfilerManager::Get()->GetEventDepthLimitMin(); }) .OnValueChanged_Lambda([this](uint32 InValue) { SetEventDepthLimitMin(InValue); }) + SSegmentedControl<uint32>::Slot(0u) .Text(FText::FromString("0")) + SSegmentedControl<uint32>::Slot(1u) .Text(FText::FromString("1")) + SSegmentedControl<uint32>::Slot(2u) .Text(FText::FromString("2")) + SSegmentedControl<uint32>::Slot(4u) .Text(FText::FromString("4")) + SSegmentedControl<uint32>::Slot(8u) .Text(FText::FromString("8")) + SSegmentedControl<uint32>::Slot(16u) .Text(FText::FromString("16")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 8.0f, 0.0f)) [ SNew(SSpinBox<uint32>) .MinValue(TOptional<uint32>(0)) .MaxValue(TOptional<uint32>(100)) .MinSliderValue(TOptional<uint32>(0)) .MaxSliderValue(TOptional<uint32>(16)) .Delta(1) .MinDesiredWidth(60.0f) .Value_Lambda([this]() -> uint32 { return FTimingProfilerManager::Get()->GetEventDepthLimitMin(); }) .OnValueChanged_Lambda([this](uint32 InValue) { SetEventDepthLimitMin(InValue); }) ], NAME_None, LOCTEXT("TrackDepthLimitMin_Tooltip", "The minimum depth (number of lanes) for a Timing Events track (like a CPU Thread track).\nValid values: [0 .. 100]\nThis option is persistent to the UnrealInsightsSettings.ini file."), EUserInterfaceActionType::None )
5288 Вызывает MenuBuilder.AddMenuEntry( FUIAction(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(-32.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .MinDesiredWidth(34.0f) .Text(LOCTEXT("TrackDepthLimitMax_Text", "Max")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SSegmentedControl<uint32>) .Value_Lambda([this] { return FTimingProfilerManager::Get()->GetEventDepthLimitMax(); }) .OnValueChanged_Lambda([this](uint32 InValue) { SetEventDepthLimitMax(InValue); }) + SSegmentedControl<uint32>::Slot(1000u) [ SNew(STextBlock) .Margin(FMargin(0.0f, -1.0f, 0.0f, 0.0f)) .Text(LOCTEXT("DepthLimitMax_Unlimited", "\u221E")) ] + SSegmentedControl<uint32>::Slot(1u) .Text(FText::FromString("1")) + SSegmentedControl<uint32>::Slot(2u) .Text(FText::FromString("2")) + SSegmentedControl<uint32>::Slot(4u) .Text(FText::FromString("4")) + SSegmentedControl<uint32>::Slot(8u) .Text(FText::FromString("8")) + SSegmentedControl<uint32>::Slot(16u) .Text(FText::FromString("16")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SSpinBox<uint32>) .MinValue(TOptional<uint32>(1)) .MaxValue(TOptional<uint32>(1000)) .MinSliderValue(TOptional<uint32>(1)) .MaxSliderValue(TOptional<uint32>(16)) .Delta(1) .MinDesiredWidth(60.0f) .Value_Lambda([this]() -> uint32 { return FTimingProfilerManager::Get()->GetEventDepthLimitMax(); }) .OnValueChanged_Lambda([this](uint32 InValue) { SetEventDepthLimitMax(InValue); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Keybinding") .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("TrackDepthLimitMax_Keybinding", "X")) ], NAME_None, LOCTEXT("TrackDepthLimitMax_Tooltip", "The maximum depth (number of lanes) for a Timing Events track (like a CPU Thread track).\nValid values: [1 .. 1000]\nThis option is persistent to the UnrealInsightsSettings.ini file."), EUserInterfaceActionType::None )
5369 Вызывает MenuBuilder.EndSection()
```

<a id="sym-981981"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19101e02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5308 · function

```
UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19101e02
```

Лямбда AST · строки 5308–5310

```
5307 Захват лямбды — [this]
5309 Возвращает FTimingProfilerManager::Get()->GetEventDepthLimitMax()
```

<a id="sym-981982"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19101f02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5312 · function

```
UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19101f02(uint32 InValue)
```

Лямбда AST · строки 5312–5314

```
5311 Захват лямбды — [this]
5313 Вызывает SetEventDepthLimitMax(InValue)
```

<a id="sym-981983"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19102002

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5345 · function

```
uint32 UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19102002()
```

Лямбда AST · строки 5345–5347

```
5344 Захват лямбды — [this]
5346 Возвращает FTimingProfilerManager::Get()->GetEventDepthLimitMax()
```

<a id="sym-981984"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19102102

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5349 · function

```
UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu::__anon2d3a19102102(uint32 InValue)
```

Лямбда AST · строки 5349–5351

```
5348 Захват лямбды — [this]
5350 Вызывает SetEventDepthLimitMax(InValue)
```

<a id="sym-981985"></a>

## UE::Insights::TimingProfiler::STimingView::GetEventDepthLimitKeybindingText

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5374 · function

```
FText UE::Insights::TimingProfiler::STimingView::GetEventDepthLimitKeybindingText(uint32 InDepthLimitMax) const
```

AST · строки 5374–5379

```
5376 Объявляет — uint32 CurrentDepthLimit = FTimingProfilerManager::Get()->GetEventDepthLimitMax();
5377 Объявляет — uint32 NextDepthLimit = GetNextEventDepthLimitMax(CurrentDepthLimit);
5378 Возвращает InDepthLimitMax == NextDepthLimit ? LOCTEXT("DepthLimitKeybinding", "X") : FText::GetEmpty()
```

<a id="sym-981986"></a>

## UE::Insights::TimingProfiler::STimingView::CheckEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5383 · function

```
bool UE::Insights::TimingProfiler::STimingView::CheckEventDepthLimitMax(uint32 InDepthLimitMax) const
```

AST · строки 5383–5386

```
5385 Возвращает InDepthLimitMax == FTimingProfilerManager::Get()->GetEventDepthLimitMax()
```

<a id="sym-981987"></a>

## UE::Insights::TimingProfiler::STimingView::GetNextEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5390 · function

```
uint32 UE::Insights::TimingProfiler::STimingView::GetNextEventDepthLimitMax(uint32 DepthLimit) const
```

AST · строки 5390–5399

```
5393 Если (DepthLimit == FTimingProfilerManager::UnlimitedEventDepth)
5395   Возвращает 1
5397 Записывает в DepthLimit значение FMath::RoundUpToPowerOfTwo(DepthLimit * 2)
5398 Возвращает (DepthLimit <= 16) ? DepthLimit : FTimingProfilerManager::UnlimitedEventDepth
```

<a id="sym-981988"></a>

## UE::Insights::TimingProfiler::STimingView::ChooseNextEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5403 · function

```
void UE::Insights::TimingProfiler::STimingView::ChooseNextEventDepthLimitMax()
```

AST · строки 5403–5409

```
5405 Объявляет — const uint32 CurrentDepthLimit = FTimingProfilerManager::Get()->GetEventDepthLimitMax();
5406 Объявляет — const uint32 NextDepthLimit = GetNextEventDepthLimitMax(CurrentDepthLimit);
5407 Вызывает FTimingProfilerManager::Get()->SetEventDepthLimitMax(NextDepthLimit)
5408 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981989"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5413 · function

```
void UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMax(uint32 InDepthLimitMax)
```

AST · строки 5413–5417

```
5415 Вызывает FTimingProfilerManager::Get()->SetEventDepthLimitMax(InDepthLimitMax)
5416 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981990"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5421 · function

```
void UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMin(uint32 InDepthLimitMin)
```

AST · строки 5421–5425

```
5423 Вызывает FTimingProfilerManager::Get()->SetEventDepthLimitMin(InDepthLimitMin)
5424 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981991"></a>

## UE::Insights::TimingProfiler::STimingView::CreateCpuThreadTrackColoringModeMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5429 · function

```
void UE::Insights::TimingProfiler::STimingView::CreateCpuThreadTrackColoringModeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 5429–5490

```
5431 Вызывает MenuBuilder.BeginSection("CpuThreadTrackColoringMode", LOCTEXT("ContextMenu_Section_CpuThreadTrackColoringMode", "Coloring Mode (CPU Thread Tracks)"))
5433 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CpuThreadTrackColoringMode_ByTimerName", "By Timer Name"), LOCTEXT("CpuThreadTrackColoringMode_ByTimerName_Desc", "Assign a color to CPU/GPU timing events based on their timer name."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::SetCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CheckCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerName)), NAME_None, EUserInterfaceActionType::RadioButton )
5444 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CpuThreadTrackColoringMode_ByTimerNameAndMetadata", "By Timer Name And Metadata"), LOCTEXT("CpuThreadTrackColoringMode_ByTimerNameAndMetadata_Desc", "Assign a color to CPU/GPU timing events based on their combined timer name and metadata values."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::SetCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerNameAndMetadata), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CheckCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerNameAndMetadata)), NAME_None, EUserInterfaceActionType::RadioButton )
5455 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CpuThreadTrackColoringMode_ByTimerId", "By Timer Id"), LOCTEXT("CpuThreadTrackColoringMode_ByTimerId_Desc", "Assign a color to CPU/GPU timing events based on their timer id."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::SetCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerId), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CheckCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByTimerId)), NAME_None, EUserInterfaceActionType::RadioButton )
5466 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CpuThreadTrackColoringMode_BySourceFile", "By Source File"), LOCTEXT("CpuThreadTrackColoringMode_BySourceFile_Desc", "Assign a color to CPU/GPU timing events based on their source file."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::SetCpuThreadTrackColoringMode, ETimingEventsColoringMode::BySourceFile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CheckCpuThreadTrackColoringMode, ETimingEventsColoringMode::BySourceFile)), NAME_None, EUserInterfaceActionType::RadioButton )
5477 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CpuThreadTrackColoringMode_ByDuration", "By Duration"), LOCTEXT("CpuThreadTrackColoringMode_ByDuration_Desc", "Assign a color to CPU/GPU timing events based on their duration (inclusive time).\n\t≥ 10ms : red\n\t≥ 1ms : yellow\n\t≥ 100μs : green\n\t≥ 10μs : cyan\n\t≥ 1μs : blue\n\t< 1μs : gray"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STimingView::SetCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByDuration), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STimingView::CheckCpuThreadTrackColoringMode, ETimingEventsColoringMode::ByDuration)), NAME_None, EUserInterfaceActionType::RadioButton )
5489 Вызывает MenuBuilder.EndSection()
```

<a id="sym-981992"></a>

## UE::Insights::TimingProfiler::STimingView::ChooseNextCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5494 · function

```
void UE::Insights::TimingProfiler::STimingView::ChooseNextCpuThreadTrackColoringMode()
```

AST · строки 5494–5500

```
5496 Объявляет — uint32 Mode = (uint32)FTimingProfilerManager::Get()->GetColoringMode();
5497 Записывает в Mode значение (Mode + 1) % (uint32)ETimingEventsColoringMode::Count
5498 Вызывает FTimingProfilerManager::Get()->SetColoringMode((ETimingEventsColoringMode)Mode)
5499 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981993"></a>

## UE::Insights::TimingProfiler::STimingView::SetCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5504 · function

```
void UE::Insights::TimingProfiler::STimingView::SetCpuThreadTrackColoringMode(UE::Insights::ETimingEventsColoringMode Mode)
```

AST · строки 5504–5508

```
5506 Вызывает FTimingProfilerManager::Get()->SetColoringMode(Mode)
5507 Вызывает Viewport.AddDirtyFlags(ETimingTrackViewportDirtyFlags::HInvalidated)
```

<a id="sym-981994"></a>

## UE::Insights::TimingProfiler::STimingView::CheckCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5512 · function

```
bool UE::Insights::TimingProfiler::STimingView::CheckCpuThreadTrackColoringMode(UE::Insights::ETimingEventsColoringMode Mode)
```

AST · строки 5512–5515

```
5514 Возвращает Mode == FTimingProfilerManager::Get()->GetColoringMode()
```

<a id="sym-981995"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5519 · function

```
bool UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_IsChecked(uint64 InTrackId) const
```

AST · строки 5519–5527

```
5521 Объявляет — const TSharedPtr<FBaseTimingTrack>* const TrackPtrPtr = AllTracks.Find(InTrackId);
5522 Если (TrackPtrPtr)
5524   Возвращает (*TrackPtrPtr)->IsVisible()
5526 Возвращает false
```

<a id="sym-981996"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5531 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_Execute(uint64 InTrackId)
```

AST · строки 5531–5539

```
5533 Объявляет — const TSharedPtr<FBaseTimingTrack>* TrackPtrPtr = AllTracks.Find(InTrackId);
5534 Если (TrackPtrPtr)
5536   Вызывает (*TrackPtrPtr)->ToggleVisibility()
5537   Вызывает HandleTrackVisibilityChanged()
```

<a id="sym-981997"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5543 · function

```
bool UE::Insights::TimingProfiler::STimingView::QuickFind_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5543–5546

```
5545 Возвращает true
```

<a id="sym-981998"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5550 · function

```
void UE::Insights::TimingProfiler::STimingView::QuickFind_Execute()
```

AST с фрагментами · строки 5550–5665

```
5552 Объявляет — using namespace UE::Insights;
5554 Вызывает LLM_SCOPE_BYTAG(Insights)
5556 Если (!QuickFindVm.IsValid())
5558   Объявляет — TSharedPtr<FFilterConfigurator> NewFilterConfigurator = MakeShared<FFilterConfigurator>();
5560   Вызывает NewFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::StartTime), LOCTEXT("StartTime", "Start Time"), LOCTEXT("StartTime", "Start Time"), EFilterDataType::Double, MakeShared<FTimeFilterValueConverter>(), FFilterService::Get()->GetDoubleOperators()))
5568   Вызывает NewFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::EndTime), LOCTEXT("EndTime", "End Time"), LOCTEXT("EndTime", "End Time"), EFilterDataType::Double, MakeShared<FTimeFilterValueConverter>(), FFilterService::Get()->GetDoubleOperators()))
5576   Вызывает NewFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::Duration), LOCTEXT("Duration", "Duration"), LOCTEXT("Duration", "Duration"), EFilterDataType::Double, MakeShared<FTimeFilterValueConverter>(), FFilterService::Get()->GetDoubleOperators()))
5584   Объявляет — TSharedRef<FFilterWithSuggestions> TrackFilter = MakeShared<FFilterWithSuggestions>( static_cast<int32>(EFilterField::TrackName), LOCTEXT("Track", "Track"), LOCTEXT("Track", "Track"), EFilterDataType::String, nullptr, FFilterService::Get()->GetStringOperators());
5591   Вызывает TrackFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateTrackSuggestionList(Text, OutSuggestions); })
5595   Вызывает NewFilterConfigurator->Add(TrackFilter)
5597   Вызывает NewFilterConfigurator->Add(MakeShared<FFilter>( static_cast<int32>(EFilterField::TimerId), LOCTEXT("TimerId", "Timer Id"), LOCTEXT("TimerId", "Timer Id"), EFilterDataType::Int64, nullptr, FFilterService::Get()->GetIntegerOperators()))
5605   Вызывает NewFilterConfigurator->Add(MakeShared<FTimerNameFilter>())
5606   Вызывает NewFilterConfigurator->Add(MakeShared<FMetadataFilter>())
5608   Объявляет — TSharedRef<FFilterWithSuggestions> RegionNameFilter = MakeShared<FFilterWithSuggestions>( static_cast<int32>(EFilterField::RegionName), LOCTEXT("RegionName", "Region Name"), LOCTEXT("RegionName", "Region Name"), EFilterDataType::String, nullptr, FFilterService::Get()->GetStringOperators());
5615   Вызывает RegionNameFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateRegionNameSuggestionList(Text, OutSuggestions); })
5619   Вызывает NewFilterConfigurator->Add(RegionNameFilter)
5621   Объявляет — TSharedRef<FFilterWithSuggestions> RegionCategoryFilter = MakeShared<FFilterWithSuggestions>( static_cast<int32>(EFilterField::RegionCategory), LOCTEXT("RegionCategory", "Region Category"), LOCTEXT("RegionCategory", "Region Category"), EFilterDataType::String, nullptr, FFilterService::Get()->GetStringOperators());
5628   Вызывает RegionCategoryFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateRegionCategorySuggestionList(Text, OutSuggestions); })
5632   Вызывает NewFilterConfigurator->Add(RegionCategoryFilter)
5634   Перебор — for (Timing::ITimingViewExtender* Extender : GetExtenders())
5636     Вызывает Extender->AddQuickFindFilters(NewFilterConfigurator)
5638   Ветка препроцессора — #if UE_INSIGHTS_BACKWARD_COMPATIBILITY_UE54
5639     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5644     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5647   Записывает в QuickFindVm значение MakeShared<::Insights::FQuickFind>(NewFilterConfigurator)
5648   Объявляет — constexpr bool bUseCustomFilter = false;
5649   Вызывает QuickFindVm->GetOnFindFirstEvent().AddSP(this, &STimingView::FindFirstEvent, bUseCustomFilter)
5650   Вызывает QuickFindVm->GetOnFindPreviousEvent().AddSP(this, &STimingView::FindPrevEvent, bUseCustomFilter)
5651   Вызывает QuickFindVm->GetOnFindNextEvent().AddSP(this, &STimingView::FindNextEvent, bUseCustomFilter)
5652   Вызывает QuickFindVm->GetOnFindLastEvent().AddSP(this, &STimingView::FindLastEvent, bUseCustomFilter)
5653   Вызывает QuickFindVm->GetOnFindMaxEvent().AddSP(this, &STimingView::FindMaxEvent)
5654   Вызывает QuickFindVm->GetOnFindMinEvent().AddSP(this, &STimingView::FindMinEvent)
5655   Вызывает QuickFindVm->GetOnFilterAllEvent().AddSP(this, &STimingView::FilterAllTracks)
5656   Вызывает QuickFindVm->GetOnClearFiltersEvent().AddSP(this, &STimingView::ClearFilters)
5659 Вызывает SAssignNew(QuickFindWidgetSharedPtr, ::Insights::SQuickFind, QuickFindVm)
5661 Если (FGlobalTabmanager::Get()->HasTabSpawner(QuickFindTabId))
5663   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(QuickFindTabId)
```

<a id="sym-981999"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102202

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5592 · function

```
UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102202(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 5592–5594

```
5591 Захват лямбды — [this]
5593 Вызывает this->PopulateTrackSuggestionList(Text, OutSuggestions)
```

<a id="sym-982000"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102302

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5616 · function

```
UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102302(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 5616–5618

```
5615 Захват лямбды — [this]
5617 Вызывает this->PopulateRegionNameSuggestionList(Text, OutSuggestions)
```

