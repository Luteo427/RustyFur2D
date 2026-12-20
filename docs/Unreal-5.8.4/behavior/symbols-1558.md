# Записи 1557001–1558000

[По модулям](README.md) · [Предыдущий том](symbols-1557.md) · [Следующий том](symbols-1559.md)

<a id="sym-1557001"></a>

## FSlateAccessibleTextBlock::GetText

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 208 · function

```
const FString & FSlateAccessibleTextBlock::GetText() const
```

Границы Ctags · строки 208–219

```
210 Если (Widget.IsValid())
212   Возвращает StaticCastSharedPtr<STextBlock>(Widget.Pin())->GetText().ToString()
214 Иначе
216   Объявляет — static const FString EmptyString;
217   Возвращает EmptyString
```

<a id="sym-1557002"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SColorBlock)
```

Границы Ctags · строки 9–20

```
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Color, EInvalidateWidgetReason::Paint)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, AlphaBackgroundBrush, EInvalidateWidgetReason::Paint)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, GradientCornerRadius, EInvalidateWidgetReason::Paint)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ColorBlockSize, EInvalidateWidgetReason::Layout)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, AlphaDisplayMode, EInvalidateWidgetReason::Paint)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ColorIsHSV, EInvalidateWidgetReason::Paint)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShowBackgroundForAlpha, EInvalidateWidgetReason::Paint)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bUseSRGB, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557003"></a>

## SColorBlock::SColorBlock

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 22 · function

```
SColorBlock::SColorBlock()
```

AST · строки 22–32

```
23 Инициализирует — : Color(*this, FLinearColor::White) , AlphaBackgroundBrush(*this, nullptr) , GradientCornerRadius(*this, FVector4(0.0f)) , ColorBlockSize(*this, FVector2D(16, 16)) , AlphaDisplayMode(*this, EColorBlockAlphaDisplayMode::Combined) , ColorIsHSV(*this, false) , ShowBackgroundForAlpha(*this, false) , bUseSRGB(*this, true)
31 Пустое тело функции.
```

<a id="sym-1557004"></a>

## SColorBlock::~SColorBlock

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 34 · prototype

```
SColorBlock::~SColorBlock()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557005"></a>

## SColorBlock::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 41 · function

```
void SColorBlock::Construct(const FArguments & InArgs)
```

AST · строки 41–52

```
43 Вызывает Color.Assign(*this, InArgs._Color)
44 Вызывает AlphaBackgroundBrush.Assign(*this, InArgs._AlphaBackgroundBrush)
45 Вызывает GradientCornerRadius.Assign(*this, InArgs._CornerRadius, FVector4(0.0f))
46 Вызывает ColorBlockSize.Assign(*this, InArgs._Size)
47 Записывает в MouseButtonDownHandler значение InArgs._OnMouseButtonDown
48 Вызывает AlphaDisplayMode.Assign(*this, InArgs._AlphaDisplayMode)
49 Вызывает ColorIsHSV.Assign(*this, InArgs._ColorIsHSV)
50 Вызывает ShowBackgroundForAlpha.Assign(*this, InArgs._ShowBackgroundForAlpha)
51 Вызывает bUseSRGB.Assign(*this, InArgs._UseSRGB)
```

<a id="sym-1557006"></a>

## SColorBlock::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 54 · function

```
int32 SColorBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 54–104

```
56 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
58 Объявляет — EColorBlockAlphaDisplayMode DisplayMode = AlphaDisplayMode.Get();
59 Объявляет — bool bIgnoreAlpha = DisplayMode == EColorBlockAlphaDisplayMode::Ignore;
60 Объявляет — FLinearColor InColor = Color.Get();
61 Если (ColorIsHSV.Get())
63   Записывает в InColor значение InColor.HSVToLinearRGB()
66 Если (ShowBackgroundForAlpha.Get() && InColor.A < 1.0f && !bIgnoreAlpha)
68   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), AlphaBackgroundBrush.Get(), DrawEffects)
71 Объявляет — TArray<FSlateGradientStop> GradientStops;
73 Выбор ветви — switch (DisplayMode)
75   Ветка default
76   Ветка EColorBlockAlphaDisplayMode::Combined
77     Вызывает MakeSection(GradientStops, FVector2D::ZeroVector, AllottedGeometry.GetLocalSize(), InColor, InWidgetStyle, false)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка EColorBlockAlphaDisplayMode::Separate
80     Вызывает MakeSection(GradientStops, FVector2D::ZeroVector, AllottedGeometry.GetLocalSize() * 0.5f, InColor, InWidgetStyle, false)
81     Вызывает MakeSection(GradientStops, AllottedGeometry.GetLocalSize() * 0.5f, AllottedGeometry.GetLocalSize(), InColor, InWidgetStyle, true)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EColorBlockAlphaDisplayMode::SeparateReverse
84     Вызывает MakeSection(GradientStops, FVector2D::ZeroVector, AllottedGeometry.GetLocalSize() * 0.5f, InColor, InWidgetStyle, true)
85     Вызывает MakeSection(GradientStops, AllottedGeometry.GetLocalSize() * 0.5f, AllottedGeometry.GetLocalSize(), InColor, InWidgetStyle, false)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EColorBlockAlphaDisplayMode::Ignore
88     Вызывает MakeSection(GradientStops, FVector2D::ZeroVector, AllottedGeometry.GetLocalSize(), InColor, InWidgetStyle, true)
89     Выходит из ближайшего цикла или switch — break;
92 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(), MoveTemp(GradientStops), (AllottedGeometry.GetLocalSize().X >= AllottedGeometry.GetLocalSize().Y) ? Orient_Vertical : Orient_Horizontal, DrawEffects, (FVector4f)GradientCornerRadius.Get() )
103 Возвращает LayerId + 1
```

<a id="sym-1557007"></a>

## SColorBlock::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 106 · function

```
FReply SColorBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 106–118

```
108 Если (MouseButtonDownHandler.IsBound())
111   Возвращает MouseButtonDownHandler.Execute(MyGeometry, MouseEvent)
113 Иначе
116   Возвращает FReply::Unhandled()
```

<a id="sym-1557008"></a>

## SColorBlock::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 120 · function

```
FVector2D SColorBlock::ComputeDesiredSize(float) const
```

Возвращает результат ColorBlockSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает ColorBlockSize.Get()
```

<a id="sym-1557009"></a>

## SColorBlock::MakeSection

Source/Runtime/Slate/Private/Widgets/Colors/SColorBlock.cpp, строка 125 · function

```
void SColorBlock::MakeSection(TArray<FSlateGradientStop> & OutGradientStops,FVector2D StartPt,FVector2D EndPt,FLinearColor InColor,const FWidgetStyle & InWidgetStyle,bool bIgnoreAlpha) const
```

AST · строки 125–154

```
128 Объявляет — const float MaxRGB = FMath::Max3(InColor.R, InColor.G, InColor.B);
129 Если (MaxRGB > 1.f)
131   Объявляет — const float Alpha = bIgnoreAlpha ? 1.0f : InColor.A;
132   Объявляет — FLinearColor NormalizedLinearColor = InColor / MaxRGB;
133   Записывает в NormalizedLinearColor.A значение Alpha
134   Объявляет — const FLinearColor DrawNormalizedColor = InWidgetStyle.GetColorAndOpacityTint() * NormalizedLinearColor.ToFColor(bUseSRGB.Get());
136   Объявляет — FLinearColor ClampedLinearColor = InColor;
137   Записывает в ClampedLinearColor.A значение Alpha * MaxRGB
138   Объявляет — const FLinearColor DrawClampedColor = InWidgetStyle.GetColorAndOpacityTint() * ClampedLinearColor.ToFColor(bUseSRGB.Get());
140   Вызывает OutGradientStops.Add(FSlateGradientStop(StartPt, DrawNormalizedColor))
141   Вызывает OutGradientStops.Add(FSlateGradientStop((StartPt + EndPt) * 0.5f, DrawClampedColor))
142   Вызывает OutGradientStops.Add(FSlateGradientStop(EndPt, DrawNormalizedColor))
144 Иначе
146   Объявляет — FColor DrawColor = InColor.ToFColor(bUseSRGB.Get());
147   Если (bIgnoreAlpha)
149     Записывает в DrawColor.A значение 255
151   Вызывает OutGradientStops.Add(FSlateGradientStop(StartPt, InWidgetStyle.GetColorAndOpacityTint() * DrawColor))
152   Вызывает OutGradientStops.Add(FSlateGradientStop(EndPt, InWidgetStyle.GetColorAndOpacityTint() * DrawColor))
```

<a id="sym-1557010"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SLATE_IMPLEMENT_WIDGET(SColorGradingWheel)
```

Границы Ctags · строки 8–16

```
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SelectedColor", SelectedColorAttribute, EInvalidateWidgetReason::Paint)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DesiredWheelSize", DesiredWheelSizeAttribute, EInvalidateWidgetReason::Layout)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ExponentDisplacement", ExponentDisplacementAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557011"></a>

## SColorGradingWheel::SColorGradingWheel

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 18 · function

```
SColorGradingWheel::SColorGradingWheel()
```

AST · строки 18–24

```
19 Инициализирует — : SelectedColorAttribute(*this, FLinearColor(ForceInit)) , DesiredWheelSizeAttribute(*this) , ExponentDisplacementAttribute(*this) , Union_IsAttributeSet(0)
23 Пустое тело функции.
```

<a id="sym-1557012"></a>

## SColorGradingWheel::~SColorGradingWheel

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 26 · prototype

```
SColorGradingWheel::~SColorGradingWheel()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557013"></a>

## SColorGradingWheel::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 31 · function

```
void SColorGradingWheel::Construct(const FArguments & InArgs)
```

AST · строки 31–41

```
33 Записывает в Image значение FCoreStyle::Get().GetBrush("ColorGradingWheel.HueValueCircle")
34 Записывает в SelectorImage значение FCoreStyle::Get().GetBrush("ColorGradingWheel.Selector")
35 Вызывает SetSelectedColorAttribute(InArgs._SelectedColor)
36 Вызывает SetDesiredWheelSizeAttribute(InArgs._DesiredWheelSize)
37 Вызывает SetExponentDisplacementAttribute(InArgs._ExponentDisplacement)
38 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
39 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
40 Записывает в OnValueChanged значение InArgs._OnValueChanged
```

<a id="sym-1557014"></a>

## SColorGradingWheel::SetSelectedColorAttribute

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 43 · function

```
void SColorGradingWheel::SetSelectedColorAttribute(TAttribute<FLinearColor> InSelectedColor)
```

AST · строки 43–46

```
45 Вызывает SelectedColorAttribute.Assign(*this, MoveTemp(InSelectedColor))
```

<a id="sym-1557015"></a>

## SColorGradingWheel::SetDesiredWheelSizeAttribute

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 48 · function

```
void SColorGradingWheel::SetDesiredWheelSizeAttribute(TAttribute<int32> InDesiredWheelSize)
```

AST · строки 48–59

```
50 Объявляет — const bool bDesiredWheelSizeSetChanged = (bIsAttributeDesiredWheelSizeSet != InDesiredWheelSize.IsSet());
51 Записывает в bIsAttributeDesiredWheelSizeSet значение InDesiredWheelSize.IsSet()
52 Объявляет — const bool bAttributeWasAssgined = DesiredWheelSizeAttribute.Assign(*this, MoveTemp(InDesiredWheelSize));
55 Если (bDesiredWheelSizeSetChanged && !bAttributeWasAssgined)
57   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557016"></a>

## SColorGradingWheel::SetExponentDisplacementAttribute

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 61 · function

```
void SColorGradingWheel::SetExponentDisplacementAttribute(TAttribute<float> InExponentDisplacement)
```

AST · строки 61–72

```
63 Объявляет — const bool bExponentDisplacementSetChanged = (bIsAttributeExponentDisplacementSet != InExponentDisplacement.IsSet());
64 Записывает в bIsAttributeExponentDisplacementSet значение InExponentDisplacement.IsSet()
65 Объявляет — const bool bAttributeWasAssgined = ExponentDisplacementAttribute.Assign(*this, MoveTemp(InExponentDisplacement), 1.f);
68 Если (bExponentDisplacementSetChanged && !bAttributeWasAssgined)
70   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557017"></a>

## SColorGradingWheel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 78 · function

```
FVector2D SColorGradingWheel::ComputeDesiredSize(float) const
```

AST · строки 78–86

```
80 Если (bIsAttributeDesiredWheelSizeSet)
82   Объявляет — int32 CachedDesiredWheelSize = DesiredWheelSizeAttribute.Get();
83   Возвращает FVector2D(CachedDesiredWheelSize, CachedDesiredWheelSize)
85 Возвращает FVector2D(Image->ImageSize)
```

<a id="sym-1557018"></a>

## SColorGradingWheel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 89 · function

```
FReply SColorGradingWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FReply::Handled()
```

<a id="sym-1557019"></a>

## SColorGradingWheel::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 95 · function

```
FReply SColorGradingWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 95–119

```
97 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
99   Если (OnMouseCaptureBegin.IsBound())
101     Вызывает SelectedColorAttribute.UpdateNow(*this)
102     Вызывает OnMouseCaptureBegin.Execute(SelectedColorAttribute.Get())
105   Если (!ProcessMouseAction(MyGeometry, MouseEvent, false))
107     Если (OnMouseCaptureEnd.IsBound())
109       Вызывает SelectedColorAttribute.UpdateNow(*this)
110       Вызывает OnMouseCaptureEnd.Execute(SelectedColorAttribute.Get())
112     Возвращает FReply::Unhandled()
115   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
118 Возвращает FReply::Unhandled()
```

<a id="sym-1557020"></a>

## SColorGradingWheel::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 122 · function

```
FReply SColorGradingWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 122–136

```
124 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture())
126   Если (OnMouseCaptureEnd.IsBound())
128     Вызывает SelectedColorAttribute.UpdateNow(*this)
129     Вызывает OnMouseCaptureEnd.Execute(SelectedColorAttribute.Get())
132   Возвращает FReply::Handled().ReleaseMouseCapture()
135 Возвращает FReply::Unhandled()
```

<a id="sym-1557021"></a>

## SColorGradingWheel::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 139 · function

```
FReply SColorGradingWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 139–149

```
141 Если (!HasMouseCapture())
143   Возвращает FReply::Unhandled()
146 Вызывает ProcessMouseAction(MyGeometry, MouseEvent, true)
148 Возвращает FReply::Handled()
```

<a id="sym-1557022"></a>

## SColorGradingWheel::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 152 · function

```
int32 SColorGradingWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 152–187

```
154 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
155 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
156 Объявляет — const FVector2f& SelectorSize = SelectorImage->ImageSize;
157 Объявляет — FVector2f CircleSize = AllottedGeometry.GetLocalSize() - SelectorSize;
158 Объявляет — FVector2f AllottedGeometrySize = AllottedGeometry.GetLocalSize();
159 Если (bIsAttributeDesiredWheelSizeSet)
161   Объявляет — int32 CachedDesiredWheelSize = DesiredWheelSizeAttribute.Get();
162   Записывает в CircleSize.X значение (float)CachedDesiredWheelSize - SelectorSize.X
163   Записывает в CircleSize.Y значение (float)CachedDesiredWheelSize - SelectorSize.Y
164   Записывает в AllottedGeometrySize.X значение CachedDesiredWheelSize
165   Записывает в AllottedGeometrySize.Y значение CachedDesiredWheelSize
168 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(CircleSize, FSlateLayoutTransform(0.5f * SelectorSize)), Image, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Image->GetTint(InWidgetStyle) )
177 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(SelectorSize, FSlateLayoutTransform(0.5f * (AllottedGeometrySize + CalcRelativePositionFromCenter() * CircleSize - SelectorSize))), SelectorImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * SelectorImage->GetTint(InWidgetStyle) )
186 Возвращает LayerId + 1
```

<a id="sym-1557023"></a>

## SColorGradingWheel::CalcRelativePositionFromCenter

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 193 · function

```
UE::Slate::FDeprecateVector2DResult SColorGradingWheel::CalcRelativePositionFromCenter() const
```

AST · строки 193–206

```
195 Объявляет — float Hue = SelectedColorAttribute.Get().R;
196 Объявляет — float Saturation = SelectedColorAttribute.Get().G;
197 Если (bIsAttributeExponentDisplacementSet && ExponentDisplacementAttribute.Get() != 1.0f && !FMath::IsNearlyEqual(ExponentDisplacementAttribute.Get(), 0.0f, 0.00001f))
200   Записывает в Saturation значение FMath::Pow(Saturation, 1.0f / ExponentDisplacementAttribute.Get())
202 Объявляет — float Angle = Hue / 180.0f * PI;
203 Объявляет — float Radius = Saturation;
205 Возвращает FVector2f(FMath::Cos(Angle), FMath::Sin(Angle)) * Radius
```

<a id="sym-1557024"></a>

## SColorGradingWheel::ProcessMouseAction

Source/Runtime/Slate/Private/Widgets/Colors/SColorGradingWheel.cpp, строка 209 · function

```
bool SColorGradingWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

AST · строки 209–254

```
211 Объявляет — FVector2f GeometrySize = MyGeometry.GetLocalSize();
212 Если (bIsAttributeDesiredWheelSizeSet)
214   Вызывает DesiredWheelSizeAttribute.UpdateNow(*this)
215   Объявляет — int32 CachedDesiredWheelSize = DesiredWheelSizeAttribute.Get();
216   Записывает в GeometrySize.X значение CachedDesiredWheelSize
217   Записывает в GeometrySize.Y значение CachedDesiredWheelSize
220 Объявляет — const FVector2f LocalMouseCoordinate = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
221 Объявляет — const FVector2f RelativePositionFromCenter = (2.0f * LocalMouseCoordinate - GeometrySize) / (GeometrySize - SelectorImage->ImageSize);
222 Объявляет — const float RelativeRadius = RelativePositionFromCenter.Size();
224 Если (RelativeRadius <= 1.0f || bProcessWhenOutsideColorWheel)
226   Объявляет — float Angle = FMath::Atan2(RelativePositionFromCenter.Y, RelativePositionFromCenter.X);
228   Если (Angle < 0.0f)
230     Обновляет Angle операцией += с 2.0f * PI
233   Вызывает SelectedColorAttribute.UpdateNow(*this)
234   Объявляет — FLinearColor NewColor = SelectedColorAttribute.Get();
236   Записывает в NewColor.R значение Angle * 180.0f * INV_PI
237   Объявляет — float LinearRadius = FMath::Min(RelativeRadius, 1.0f);
238   Если (bIsAttributeExponentDisplacementSet && ExponentDisplacementAttribute.Get() != 1.0f)
241     Объявляет — float LogDistance = FMath::Pow(LinearRadius, ExponentDisplacementAttribute.Get());
242     Записывает в NewColor.G значение LogDistance
244   Иначе
246     Записывает в NewColor.G значение LinearRadius
250   Вызывает OnValueChanged.ExecuteIfBound(NewColor)
253 Возвращает (RelativeRadius <= 1.0f)
```

<a id="sym-1557025"></a>

## SColorSpectrum::SColorSpectrum

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 9 · function

```
SColorSpectrum::SColorSpectrum()
```

AST · строки 9–12

```
10 Инициализирует — : SelectedColor(*this, FLinearColor(ForceInit))
11 Пустое тело функции.
```

<a id="sym-1557026"></a>

## SColorSpectrum::~SColorSpectrum

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 14 · prototype

```
SColorSpectrum::~SColorSpectrum()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557027"></a>

## SColorSpectrum::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 19 · function

```
void SColorSpectrum::Construct(const FArguments & InArgs)
```

AST · строки 19–32

```
21 Записывает в Image значение FCoreStyle::Get().GetBrush("ColorSpectrum.Spectrum")
22 Записывает в SelectorImage значение FCoreStyle::Get().GetBrush("ColorSpectrum.Selector")
23 Вызывает SelectedColor.Assign(*this, InArgs._SelectedColor)
25 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
26 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
27 Записывает в OnValueChanged значение InArgs._OnValueChanged
28 Записывает в bPreventThrottling значение InArgs._PreventThrottling
29 Записывает в bProcessMouseMoveImmediate значение InArgs._ProcessMouseMoveImmediate
31 Записывает в CtrlMultiplier значение InArgs._CtrlMultiplier
```

<a id="sym-1557028"></a>

## SColorSpectrum::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 38 · function

```
FVector2D SColorSpectrum::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами Image->ImageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FVector2D(Image->ImageSize)
```

<a id="sym-1557029"></a>

## SColorSpectrum::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 44 · function

```
FReply SColorSpectrum::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FReply::Handled()
```

<a id="sym-1557030"></a>

## SColorSpectrum::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 50 · function

```
FReply SColorSpectrum::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 50–74

```
52 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
54   Записывает в bHighPrecision значение MouseEvent.IsControlDown()
55   Вызывает ProcessMouseAction(MyGeometry, MouseEvent)
56   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
58   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
60   Если (bHighPrecision)
62     Записывает в ReturnReply значение ReturnReply.UseHighPrecisionMouseMovement(SharedThis(this))
65   Если (bPreventThrottling)
67     Вызывает ReturnReply.PreventThrottling()
70   Возвращает ReturnReply
73 Возвращает FReply::Unhandled()
```

<a id="sym-1557031"></a>

## SColorSpectrum::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 77 · function

```
FReply SColorSpectrum::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 77–92

```
79 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCapture())
81   Записывает в bDragging значение false
83   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
86   Объявляет — const FVector2D FinalMousePosition = CalcRelativeSelectedPosition() * MyGeometry.Size;
88   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(MyGeometry.LocalToAbsolute(FinalMousePosition).IntPoint())
91 Возвращает FReply::Unhandled()
```

<a id="sym-1557032"></a>

## SColorSpectrum::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 95 · function

```
FReply SColorSpectrum::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 95–125

```
97 Если (!HasMouseCapture())
99   Возвращает FReply::Unhandled()
102 Если (!bDragging)
104   Записывает в bDragging значение true
105   Записывает в LastSpectrumPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
108 Если (bProcessMouseMoveImmediate)
110   Вызывает ProcessMouseAction(MyGeometry, MouseEvent)
112 Иначе
114   Записывает в LastGeometry значение MyGeometry
115   Записывает в LastMouseEvent значение MouseEvent
118 Записывает в bHighPrecision значение MouseEvent.IsControlDown()
119 Если (bHighPrecision && !FSlateApplicationBase::Get().GetPlatformApplication()->IsUsingHighPrecisionMouseMode())
121   Возвращает FReply::Handled().UseHighPrecisionMouseMovement(SharedThis(this))
124 Возвращает FReply::Handled()
```

<a id="sym-1557033"></a>

## SColorSpectrum::OnFinishedPointerInput

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 127 · function

```
void SColorSpectrum::OnFinishedPointerInput()
```

AST · строки 127–135

```
129 Если (bDragging && !LastMouseEvent.GetCursorDelta().IsNearlyZero() && !bProcessMouseMoveImmediate)
131   Вызывает ProcessMouseAction(LastGeometry, LastMouseEvent)
132   Записывает в LastGeometry значение FGeometry()
133   Записывает в LastMouseEvent значение FPointerEvent()
```

<a id="sym-1557034"></a>

## SColorSpectrum::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 137 · function

```
int32 SColorSpectrum::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 137–169

```
139 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
140 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
143 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Image, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Image->GetTint(InWidgetStyle))
152 Объявляет — const FLinearColor& Color = SelectedColor.Get();
154 Если ((Color.G < 1.0f) && (Color.B < 1.0f))
156   Возвращает LayerId
160 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(SelectorImage->ImageSize, FSlateLayoutTransform(CalcRelativeSelectedPosition() * AllottedGeometry.Size - SelectorImage->ImageSize * 0.5f)), SelectorImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * SelectorImage->GetTint(InWidgetStyle))
168 Возвращает LayerId + 1
```

<a id="sym-1557035"></a>

## SColorSpectrum::CalcRelativeSelectedPosition

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 175 · function

```
FVector2D SColorSpectrum::CalcRelativeSelectedPosition() const
```

AST · строки 175–185

```
177 Объявляет — const FLinearColor& Color = SelectedColor.Get();
179 Если (Color.G == 1.0f)
181   Возвращает FVector2D(Color.R / 360.0f, 1.0f - 0.5f * Color.B)
184 Возвращает FVector2D(Color.R / 360.0f, 0.5f * Color.G)
```

<a id="sym-1557036"></a>

## SColorSpectrum::ProcessMouseAction

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 188 · function

```
void SColorSpectrum::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 188–234

```
190 Объявляет — FVector2f LocalMouseCoordinate;
191 Если (bDragging)
193   Объявляет — constexpr float SpectrumSensitivity = 0.4f;
194   Объявляет — FVector2f Delta = MouseEvent.GetCursorDelta() * SpectrumSensitivity;
196   Если (bHighPrecision)
198     Обновляет Delta операцией *= с CtrlMultiplier.Get()
201   Записывает в LocalMouseCoordinate значение LastSpectrumPosition + Delta
204   Объявляет — const FVector2f SpectrumSize = MyGeometry.GetLocalSize();
205   Записывает в LocalMouseCoordinate.X значение FMath::Clamp(LocalMouseCoordinate.X, 0.0f, SpectrumSize.X)
206   Записывает в LocalMouseCoordinate.Y значение FMath::Clamp(LocalMouseCoordinate.Y, 0.0f, SpectrumSize.Y)
208   Записывает в LastSpectrumPosition значение LocalMouseCoordinate
210 Иначе
212   Записывает в LocalMouseCoordinate значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
215 Объявляет — FVector2D NormalizedMousePosition = LocalMouseCoordinate / MyGeometry.GetLocalSize();
216 Записывает в NormalizedMousePosition значение NormalizedMousePosition.ClampAxes(0.0f, 1.0f)
218 Вызывает SelectedColor.UpdateNow(*this)
219 Объявляет — FLinearColor NewColor = SelectedColor.Get();
220 Записывает в NewColor.R значение 360.0f * NormalizedMousePosition.X
222 Если (NormalizedMousePosition.Y > 0.5f)
224   Записывает в NewColor.G значение 1.0f
225   Записывает в NewColor.B значение 2.0f * (1.0f - NormalizedMousePosition.Y)
227 Иначе
229   Записывает в NewColor.G значение 2.0f * NormalizedMousePosition.Y
230   Записывает в NewColor.B значение 1.0f
233 Вызывает OnValueChanged.ExecuteIfBound(NewColor)
```

<a id="sym-1557037"></a>

## SColorSpectrum::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Colors/SColorSpectrum.cpp, строка 236 · function

```
FCursorReply SColorSpectrum::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 236–241

```
238 Возвращает bDragging ? FCursorReply::Cursor(EMouseCursor::None) : FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-1557038"></a>

## SColorWheel::SColorWheel

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 7 · function

```
SColorWheel::SColorWheel()
```

AST · строки 7–10

```
8 Инициализирует — : SelectedColor(*this, FLinearColor(ForceInit)) , bShouldDrawSelector(true)
10 Пустое тело функции.
```

<a id="sym-1557039"></a>

## SColorWheel::~SColorWheel

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 12 · prototype

```
SColorWheel::~SColorWheel()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557040"></a>

## SColorWheel::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 17 · function

```
void SColorWheel::Construct(const FArguments & InArgs)
```

AST · строки 17–30

```
19 Записывает в Image значение InArgs._ColorWheelBrush.Get()
20 Записывает в SelectorImage значение FCoreStyle::Get().GetBrush("ColorWheel.Selector")
21 Вызывает SelectedColor.Assign(*this, InArgs._SelectedColor)
23 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
24 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
25 Записывает в OnValueChanged значение InArgs._OnValueChanged
26 Записывает в bPreventThrottling значение InArgs._PreventThrottling
27 Записывает в bProcessMouseMoveImmediate значение InArgs._ProcessMouseMoveImmediate
29 Записывает в CtrlMultiplier значение InArgs._CtrlMultiplier
```

<a id="sym-1557041"></a>

## SColorWheel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 36 · function

```
FVector2D SColorWheel::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами Image->ImageSize + SelectorImage->ImageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FVector2D(Image->ImageSize + SelectorImage->ImageSize)
```

<a id="sym-1557042"></a>

## SColorWheel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 42 · function

```
FReply SColorWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FReply::Handled()
```

<a id="sym-1557043"></a>

## SColorWheel::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 48 · function

```
FReply SColorWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 48–77

```
50 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
52   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
53   Записывает в bHighPrecision значение MouseEvent.IsControlDown()
55   Если (!ProcessMouseAction(MyGeometry, MouseEvent, false))
57     Вызывает OnMouseCaptureEnd.ExecuteIfBound()
58     Возвращает FReply::Unhandled()
61   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
63   Если (bHighPrecision)
65     Записывает в ReturnReply значение ReturnReply.UseHighPrecisionMouseMovement(SharedThis(this))
68   Если (bPreventThrottling)
70     Вызывает ReturnReply.PreventThrottling()
73   Возвращает ReturnReply
76 Возвращает FReply::Unhandled()
```

<a id="sym-1557044"></a>

## SColorWheel::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 80 · function

```
FReply SColorWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 80–97

```
82 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture())
84   Записывает в bDragging значение false
85   Записывает в bHighPrecision значение false
87   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
90   Объявляет — const FVector2f CircleSize = MyGeometry.GetLocalSize();
91   Объявляет — const FVector2f FinalMousePosition = 0.5f * (MyGeometry.GetLocalSize() + CalcRelativePositionFromCenter() * CircleSize);
93   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(MyGeometry.LocalToAbsolute(FinalMousePosition).IntPoint())
96 Возвращает FReply::Unhandled()
```

<a id="sym-1557045"></a>

## SColorWheel::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 100 · function

```
FReply SColorWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 100–130

```
102 Если (!HasMouseCapture())
104   Возвращает FReply::Unhandled()
107 Если (!bDragging)
109   Записывает в bDragging значение true
110   Записывает в LastWheelPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
113 Если (bProcessMouseMoveImmediate)
115   Вызывает ProcessMouseAction(MyGeometry, MouseEvent, true)
117 Иначе
119   Записывает в LastGeometry значение MyGeometry
120   Записывает в LastMouseEvent значение MouseEvent
123 Записывает в bHighPrecision значение MouseEvent.IsControlDown()
124 Если (bHighPrecision && !FSlateApplicationBase::Get().GetPlatformApplication()->IsUsingHighPrecisionMouseMode())
126   Возвращает FReply::Handled().UseHighPrecisionMouseMovement(SharedThis(this))
129 Возвращает FReply::Handled()
```

<a id="sym-1557046"></a>

## SColorWheel::OnFinishedPointerInput

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 132 · function

```
void SColorWheel::OnFinishedPointerInput()
```

AST · строки 132–140

```
134 Если (bDragging && !LastMouseEvent.GetCursorDelta().IsNearlyZero() && !bProcessMouseMoveImmediate)
136   Вызывает ProcessMouseAction(LastGeometry, LastMouseEvent, true)
137   Записывает в LastGeometry значение FGeometry()
138   Записывает в LastMouseEvent значение FPointerEvent()
```

<a id="sym-1557047"></a>

## SColorWheel::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 142 · function

```
int32 SColorWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 142–177

```
144 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
145 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
146 Объявляет — const FVector2f SelectorSize = SelectorImage->ImageSize;
147 Объявляет — const FVector2f CircleCenter = AllottedGeometry.GetLocalSize() * 0.5f;
150 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Image, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Image->GetTint(InWidgetStyle) )
159 Если (bShouldDrawSelector)
162   Объявляет — const FVector2f SelectorImageLocation = CircleCenter + (CalcRelativePositionFromCenter() * CircleCenter) - (0.5f * SelectorSize);
164   Операция — LayerId++
165   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(SelectorSize, FSlateLayoutTransform(SelectorImageLocation)), SelectorImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * SelectorImage->GetTint(InWidgetStyle) )
176 Возвращает LayerId
```

<a id="sym-1557048"></a>

## SColorWheel::CalcRelativePositionFromCenter

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 183 · function

```
UE::Slate::FDeprecateVector2DResult SColorWheel::CalcRelativePositionFromCenter() const
```

AST · строки 183–191

```
185 Объявляет — float Hue = SelectedColor.Get().R;
186 Объявляет — float Saturation = SelectedColor.Get().G;
187 Объявляет — float Angle = Hue / 180.0f * PI;
188 Объявляет — float Radius = FMath::Clamp(Saturation, 0.0f, 1.0f);
190 Возвращает FVector2f(FMath::Cos(Angle), FMath::Sin(Angle)) * Radius
```

<a id="sym-1557049"></a>

## SColorWheel::ProcessMouseAction

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 194 · function

```
bool SColorWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

AST · строки 194–252

```
196 Объявляет — FVector2f LocalMouseCoordinate;
198 Если (bDragging)
200   Объявляет — constexpr float WheelSensitivity = 0.35f;
201   Объявляет — FVector2f Delta = MouseEvent.GetCursorDelta() * WheelSensitivity;
203   Если (bHighPrecision)
205     Обновляет Delta операцией *= с CtrlMultiplier.Get()
208   Записывает в LocalMouseCoordinate значение LastWheelPosition + Delta
211   Объявляет — const float CircleRadius = MyGeometry.GetLocalSize().X / 2.0f;
213   Объявляет — const FVector2f CirclePosition = LocalMouseCoordinate - FVector2f(CircleRadius);
214   Объявляет — const float DistanceFromCenter = FMath::Sqrt((CirclePosition.X * CirclePosition.X) + (CirclePosition.Y * CirclePosition.Y));
216   Если (DistanceFromCenter > CircleRadius)
218     Объявляет — const float Angle = FMath::Atan2(CirclePosition.Y, CirclePosition.X);
219     Записывает в LocalMouseCoordinate значение FVector2f(FMath::Cos(Angle), FMath::Sin(Angle)) * CircleRadius + FVector2f(CircleRadius)
222   Записывает в LastWheelPosition значение LocalMouseCoordinate
224 Иначе
226   Записывает в LocalMouseCoordinate значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
229 Объявляет — const FVector2f RelativePositionFromCenter = (2.0f * LocalMouseCoordinate - MyGeometry.GetLocalSize()) / (MyGeometry.GetLocalSize());
230 Объявляет — const float RelativeRadius = RelativePositionFromCenter.Size();
232 Если (RelativeRadius <= 1.0f || bProcessWhenOutsideColorWheel)
234   Объявляет — float Angle = FMath::Atan2(RelativePositionFromCenter.Y, RelativePositionFromCenter.X);
236   Если (Angle < 0.0f)
238     Обновляет Angle операцией += с 2.0f * PI
241   Вызывает SelectedColor.UpdateNow(*this)
242   Объявляет — FLinearColor NewColor = SelectedColor.Get();
244   Записывает в NewColor.R значение Angle * 180.0f * INV_PI
245   Записывает в NewColor.G значение FMath::Min(RelativeRadius, 1.0f)
248   Вызывает OnValueChanged.ExecuteIfBound(NewColor)
251 Возвращает (RelativeRadius <= 1.0f)
```

<a id="sym-1557050"></a>

## SColorWheel::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Colors/SColorWheel.cpp, строка 254 · function

```
FCursorReply SColorWheel::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 254–259

```
256 Возвращает bDragging ? FCursorReply::Cursor(EMouseCursor::None) : FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-1557051"></a>

## SComplexGradient::SComplexGradient

Source/Runtime/Slate/Private/Widgets/Colors/SComplexGradient.cpp, строка 10 · function

```
SComplexGradient::SComplexGradient()
```

AST · строки 10–15

```
11 Инициализирует — : GradientColors(*this) , DesiredSizeOverride(*this)
14 Вызывает SetCanTick(false)
```

<a id="sym-1557052"></a>

## SComplexGradient::~SComplexGradient

Source/Runtime/Slate/Private/Widgets/Colors/SComplexGradient.cpp, строка 17 · prototype

```
SComplexGradient::~SComplexGradient()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557053"></a>

## SComplexGradient::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SComplexGradient.cpp, строка 22 · function

```
void SComplexGradient::Construct(const FArguments & InArgs)
```

AST · строки 22–28

```
24 Вызывает DesiredSizeOverride.Assign(*this, InArgs._DesiredSizeOverride)
25 Вызывает GradientColors.Assign(*this, InArgs._GradientColors)
26 Записывает в bHasAlphaBackground значение InArgs._HasAlphaBackground
27 Записывает в Orientation значение InArgs._Orientation
```

<a id="sym-1557054"></a>

## SComplexGradient::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SComplexGradient.cpp, строка 34 · function

```
int32 SComplexGradient::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 34–74

```
36 Объявляет — ESlateDrawEffect DrawEffects = (bParentEnabled && IsEnabled()) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
38 Если (bHasAlphaBackground)
40   Объявляет — const FSlateBrush* StyleInfo = FCoreStyle::Get().GetBrush("ColorPicker.AlphaBackground");
42   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), StyleInfo, DrawEffects )
51 Объявляет — const TArray<FLinearColor>& Colors = GradientColors.Get();
52 Объявляет — int32 NumColors = Colors.Num();
54 Если (NumColors > 1)
56   Объявляет — TArray<FSlateGradientStop> GradientStops;
58   Цикл — for (int32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
60     Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.GetLocalSize() * (float(ColorIndex) / (NumColors - 1)), Colors[ColorIndex]))
63   Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(), GradientStops, Orientation, DrawEffects )
73 Возвращает LayerId + 1
```

<a id="sym-1557055"></a>

## SComplexGradient::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Colors/SComplexGradient.cpp, строка 76 · function

```
FVector2D SComplexGradient::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 76–85

```
78 Объявляет — const TOptional<FVector2D>& CurrentSizeOverride = DesiredSizeOverride.Get();
79 Если (CurrentSizeOverride.IsSet())
81   Возвращает CurrentSizeOverride.GetValue()
84 Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1557056"></a>

## SSimpleGradient::SSimpleGradient

Source/Runtime/Slate/Private/Widgets/Colors/SSimpleGradient.cpp, строка 11 · function

```
SSimpleGradient::SSimpleGradient()
```

AST · строки 11–16

```
12 Инициализирует — : StartColor(*this, FLinearColor(0.0f, 0.0f, 0.0f)) , EndColor(*this, FLinearColor(1.0f, 1.0f, 1.0f))
15 Вызывает SetCanTick(false)
```

<a id="sym-1557057"></a>

## SSimpleGradient::Construct

Source/Runtime/Slate/Private/Widgets/Colors/SSimpleGradient.cpp, строка 21 · function

```
void SSimpleGradient::Construct(const FArguments & InArgs)
```

AST · строки 21–27

```
23 Вызывает StartColor.Assign(*this, InArgs._StartColor)
24 Вызывает EndColor.Assign(*this, InArgs._EndColor)
25 Записывает в bHasAlphaBackground значение InArgs._HasAlphaBackground.Get()
26 Записывает в Orientation значение InArgs._Orientation.Get()
```

<a id="sym-1557058"></a>

## SSimpleGradient::OnPaint

Source/Runtime/Slate/Private/Widgets/Colors/SSimpleGradient.cpp, строка 33 · function

```
int32 SSimpleGradient::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 33–65

```
35 Объявляет — const ESlateDrawEffect DrawEffects = this->ShouldBeEnabled(bParentEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
37 Если (bHasAlphaBackground)
39   Объявляет — const FSlateBrush* StyleInfo = FCoreStyle::Get().GetBrush("ColorPicker.AlphaBackground");
41   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), StyleInfo, DrawEffects )
50 Объявляет — TArray<FSlateGradientStop> GradientStops;
52 Вызывает GradientStops.Add(FSlateGradientStop(FVector2D::ZeroVector, StartColor.Get()))
53 Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.GetLocalSize(), EndColor.Get()))
55 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(), GradientStops, Orientation, DrawEffects | ESlateDrawEffect::NoGamma )
64 Возвращает LayerId + 1
```

<a id="sym-1557059"></a>

## SDockTab::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 37 · function

```
FReply SDockTab::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 37–68

```
39 Если ( !HasMouseCapture() )
41   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
43     Записывает в TotalDraggedDistance значение 0
44     Вызывает ActivateInParent(ETabActivationCause::UserClickedOnTab)
46     Возвращает FReply::Handled().DetectDrag( SharedThis(this), EKeys::LeftMouseButton )
48   Иначе
48     Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
50       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
52     Иначе
52       Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
55         Если (const TSharedPtr<SDockingTabStack> DockingTabStack = GetParentDockTabStack())
57           Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
58           Вызывает DockingTabStack->ShowContextMenu(SharedThis(this), WidgetPath)
59           Возвращает FReply::Handled()
63         Возвращает FReply::Unhandled()
67 Возвращает FReply::Unhandled()
```

<a id="sym-1557060"></a>

## SDockTab::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 70 · function

```
FReply SDockTab::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 70–80

```
72 Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
74   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
76 Иначе
78   Возвращает FReply::Unhandled()
```

<a id="sym-1557061"></a>

## SDockTab::OnDragDetected

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 82 · function

```
FReply SDockTab::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 82–115

```
84 Если (IsTabLocked())
86   Возвращает FReply::Unhandled()
90 Объявляет — const FVector2D TabGrabOffset = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
91 Объявляет — const FVector2D TabSize = MyGeometry.GetLocalSize();
92 Объявляет — const FVector2D TabGrabOffsetFraction = FVector2D( FMath::Clamp(TabGrabOffset.X / TabSize.X, 0.0f, 1.0f), FMath::Clamp(TabGrabOffset.Y / TabSize.Y, 0.0f, 1.0f) );
96 Если (TSharedPtr<SDockingTabWell> PinnedParent = ParentPtr.Pin())
99   Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManagerPtr();
100   Если (TabManager.IsValid() && TabManager->GetCanDoDragOperation())
102     Возвращает PinnedParent->StartDraggingTab(SharedThis(this), TabGrabOffsetFraction, MouseEvent)
104   Иначе
106     Возвращает FReply::Handled()
109 Иначе
113   Возвращает FReply::Unhandled()
```

<a id="sym-1557062"></a>

## SDockTab::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 117 · function

```
FReply SDockTab::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 117–136

```
119 Если ( HasMouseCapture() )
121   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
123     Возвращает FReply::Handled().ReleaseMouseCapture()
125   Иначе
125     Если ( MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton )
127       Если ( MyGeometry.IsUnderLocation( MouseEvent.GetScreenSpacePosition() ) )
129         Вызывает RequestCloseTab()
132       Возвращает FReply::Handled().ReleaseMouseCapture()
135 Возвращает FReply::Unhandled()
```

<a id="sym-1557063"></a>

## SDockTab::OnDragEnter

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 138 · function

```
void SDockTab::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 138–149

```
141 Если ( !DragDropTimerHandle.IsValid() )
143   Записывает в DragDropTimerHandle значение RegisterActiveTimer( SDockTabDefs::DragTimerActivate, FWidgetActiveTimerDelegate::CreateSP( this, &SDockTab::TriggerActivateTab ) )
146 Вызывает UpdateTabStyle()
148 Вызывает SBorder::OnDragEnter( MyGeometry, DragDropEvent )
```

<a id="sym-1557064"></a>

## SDockTab::OnDragLeave

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 151 · function

```
void SDockTab::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 151–160

```
154 Если ( DragDropTimerHandle.IsValid() )
156   Вызывает UnRegisterActiveTimer( DragDropTimerHandle.Pin().ToSharedRef() )
159 Вызывает SBorder::OnDragLeave( DragDropEvent )
```

<a id="sym-1557065"></a>

## SDockTab::OnDrop

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 162 · function

```
FReply SDockTab::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 162–171

```
165 Если ( DragDropTimerHandle.IsValid() )
167   Вызывает UnRegisterActiveTimer( DragDropTimerHandle.Pin().ToSharedRef() )
170 Возвращает SBorder::OnDrop( MyGeometry, DragDropEvent )
```

<a id="sym-1557066"></a>

## SDockTab::OnTouchStarted

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 173 · function

```
FReply SDockTab::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 173–183

```
175 Если (!this->HasMouseCapture())
178   Вызывает ActivateInParent(ETabActivationCause::UserClickedOnTab)
179   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
182 Возвращает FReply::Unhandled()
```

<a id="sym-1557067"></a>

## SDockTab::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 185 · function

```
FReply SDockTab::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 185–192

```
187 Если (this->HasMouseCapture())
189   Возвращает FReply::Handled().ReleaseMouseCapture()
191 Возвращает FReply::Unhandled()
```

<a id="sym-1557068"></a>

## SDockTab::SetContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 194 · function

```
void SDockTab::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 194–202

```
196 Записывает в Content значение InContent
197 Если (ParentPtr.IsValid())
200   Вызывает ParentPtr.Pin()->RefreshParentContent()
```

<a id="sym-1557069"></a>

## SDockTab::SetLeftContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 204 · function

```
void SDockTab::SetLeftContent(TSharedRef<SWidget> InContent)
```

AST · строки 204–212

```
206 Записывает в this->TabWellContentLeft значение InContent
207 Если (ParentPtr.IsValid())
210   Вызывает ParentPtr.Pin()->RefreshParentContent()
```

<a id="sym-1557070"></a>

## SDockTab::SetRightContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 214 · function

```
void SDockTab::SetRightContent(TSharedRef<SWidget> InContent)
```

AST · строки 214–222

```
216 Записывает в this->TabWellContentRight значение InContent
217 Если (ParentPtr.IsValid())
220   Вызывает ParentPtr.Pin()->RefreshParentContent()
```

<a id="sym-1557071"></a>

## SDockTab::SetTitleBarRightContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 224 · function

```
void SDockTab::SetTitleBarRightContent(TSharedRef<SWidget> InContent)
```

AST · строки 224–232

```
226 Записывает в this->TitleBarContentRight значение InContent
227 Если (ParentPtr.IsValid())
230   Вызывает ParentPtr.Pin()->RefreshParentContent()
```

<a id="sym-1557072"></a>

## SDockTab::IsActive

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 234 · function

```
bool SDockTab::IsActive() const
```

AST · строки 234–237

```
236 Возвращает FGlobalTabmanager::Get()->GetActiveTab() == SharedThis(this)
```

<a id="sym-1557073"></a>

## SDockTab::IsForeground

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 239 · function

```
bool SDockTab::IsForeground() const
```

AST · строки 239–242

```
241 Возвращает ParentPtr.IsValid() ? (ParentPtr.Pin()->GetForegroundTab() == SharedThis(this)) : true
```

<a id="sym-1557074"></a>

## SDockTab::GetForegroundColor

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 244 · function

```
FSlateColor SDockTab::GetForegroundColor() const
```

AST · строки 244–267

```
246 Объявляет — auto LocalForegroundColorAttribute = GetForegroundColorAttribute();
247 Если (LocalForegroundColorAttribute.IsBound() || LocalForegroundColorAttribute.Get() != FSlateColor::UseStyle())
249   Возвращает LocalForegroundColorAttribute.Get()
251 Иначе
251   Если (IsActive())
253     Возвращает GetCurrentStyle().ActiveForegroundColor
255   Иначе
255     Если (IsHovered())
257       Возвращает GetCurrentStyle().HoveredForegroundColor
259     Иначе
259       Если (IsForeground())
261         Возвращает GetCurrentStyle().ForegroundForegroundColor
263       Иначе
265         Возвращает GetCurrentStyle().NormalForegroundColor
```

<a id="sym-1557075"></a>

## SDockTab::GetTabRole

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 269 · function

```
ETabRole SDockTab::GetTabRole() const
```

AST · строки 269–272

```
271 Возвращает TabRole
```

<a id="sym-1557076"></a>

## SDockTab::GetVisualTabRole

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 274 · function

```
ETabRole SDockTab::GetVisualTabRole() const
```

AST · строки 274–303

```
277 Если (this->TabRole == ETabRole::NomadTab)
279   Объявляет — bool bNomadMajorStyle = false;
281   Если (DraggedOverDockingArea.IsValid())
283     Записывает в bNomadMajorStyle значение DraggedOverDockingArea->GetTabManager() == FGlobalTabmanager::Get()
285   Иначе
285     Если (GetParent().IsValid() && GetParent()->GetDockArea().IsValid())
287       Записывает в bNomadMajorStyle значение GetParent()->GetDockArea()->GetTabManager() == FGlobalTabmanager::Get()
290     Иначе
290       Если (!GetParent().IsValid() && !ParentDockingAreaPtr.IsValid())
293         Записывает в bNomadMajorStyle значение true
296   Если (bNomadMajorStyle)
298     Возвращает ETabRole::MajorTab
302 Возвращает GetTabRole()
```

<a id="sym-1557077"></a>

## SDockTab::GetContentAreaBrush

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 305 · function

```
const FSlateBrush * SDockTab::GetContentAreaBrush() const
```

AST · строки 305–308

```
307 Возвращает &GetCurrentStyle().ContentAreaBrush
```

<a id="sym-1557078"></a>

## SDockTab::GetTabWellBrush

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 310 · function

```
const FSlateBrush * SDockTab::GetTabWellBrush() const
```

AST · строки 310–313

```
312 Возвращает &GetCurrentStyle().TabWellBrush
```

<a id="sym-1557079"></a>

## SDockTab::GetContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 315 · function

```
TSharedRef<SWidget> SDockTab::GetContent()
```

AST · строки 315–318

```
317 Возвращает Content
```

<a id="sym-1557080"></a>

## SDockTab::GetLeftContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 320 · function

```
TSharedRef<SWidget> SDockTab::GetLeftContent()
```

AST · строки 320–323

```
322 Возвращает TabWellContentLeft
```

<a id="sym-1557081"></a>

## SDockTab::GetRightContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 325 · function

```
TSharedRef<SWidget> SDockTab::GetRightContent()
```

AST · строки 325–328

```
327 Возвращает TabWellContentRight
```

<a id="sym-1557082"></a>

## SDockTab::GetTitleBarRightContent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 330 · function

```
TSharedRef<SWidget> SDockTab::GetTitleBarRightContent()
```

AST · строки 330–333

```
332 Возвращает TitleBarContentRight
```

<a id="sym-1557083"></a>

## SDockTab::GetContentPadding

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 335 · function

```
FMargin SDockTab::GetContentPadding() const
```

Возвращает результат ContentAreaPadding.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает ContentAreaPadding.Get()
```

<a id="sym-1557084"></a>

## SDockTab::SetLayoutIdentifier

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 340 · function

```
void SDockTab::SetLayoutIdentifier(const FTabId & TabId)
```

Выполняет присваивание LayoutIdentifier из TabId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в LayoutIdentifier значение TabId
```

<a id="sym-1557085"></a>

## SDockTab::GetLayoutIdentifier

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 345 · function

```
const FTabId SDockTab::GetLayoutIdentifier() const
```

AST · строки 345–348

```
347 Возвращает LayoutIdentifier
```

<a id="sym-1557086"></a>

## SDockTab::SetParent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 350 · function

```
void SDockTab::SetParent(TSharedPtr<SDockingTabWell> Parent)
```

AST · строки 350–355

```
352 Записывает в ParentPtr значение Parent
353 Записывает в ParentDockingAreaPtr значение nullptr
354 Вызывает OnParentSet()
```

<a id="sym-1557087"></a>

## SDockTab::SetParentDockingArea

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 357 · function

```
void SDockTab::SetParentDockingArea(TSharedPtr<SDockingArea> Parent)
```

Выполняет присваивание ParentDockingAreaPtr из Parent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в ParentDockingAreaPtr значение Parent
```

<a id="sym-1557088"></a>

## SDockTab::GetParent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 362 · function

```
TSharedPtr<SDockingTabWell> SDockTab::GetParent() const
```

AST · строки 362–365

```
364 Возвращает ParentPtr.IsValid() ? ParentPtr.Pin() : TSharedPtr<SDockingTabWell>()
```

<a id="sym-1557089"></a>

## SDockTab::GetParentDockTabStack

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 367 · function

```
TSharedPtr<SDockingTabStack> SDockTab::GetParentDockTabStack() const
```

AST · строки 367–375

```
369 Объявляет — TSharedPtr<SDockingTabWell> ParentTabWell = GetParent();
370 Если ( ParentTabWell.IsValid() )
372   Возвращает ParentTabWell->GetParentDockTabStack()
374 Возвращает NULL
```

<a id="sym-1557090"></a>

## SDockTab::RemoveTabFromParent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 377 · function

```
void SDockTab::RemoveTabFromParent()
```

AST · строки 377–381

```
379 Вызывает OnTabClosed.ExecuteIfBound(SharedThis(this))
380 Вызывает RemoveTabFromParent_Internal()
```

<a id="sym-1557091"></a>

## SDockTab::GetDockArea

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 383 · function

```
TSharedPtr<SDockingArea> SDockTab::GetDockArea() const
```

AST · строки 383–396

```
385 Если (TSharedPtr<SDockingArea> DockingArea = ParentDockingAreaPtr.Pin())
387   Возвращает DockingArea
390 Если (TSharedPtr<SDockingTabWell> Parent = ParentPtr.Pin())
392   Возвращает Parent->GetDockArea()
395 Возвращает {}
```

<a id="sym-1557092"></a>

## SDockTab::IsInSidebar

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 398 · function

```
bool SDockTab::IsInSidebar() const
```

AST · строки 398–406

```
400 Если (TSharedPtr<SDockingArea> DockingArea = GetDockArea())
402   Возвращает DockingArea->IsTabInSidebar(SharedThis(const_cast<SDockTab*>(this)))
405 Возвращает false
```

<a id="sym-1557093"></a>

## SDockTab::GetParentWindow

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 408 · function

```
TSharedPtr<SWindow> SDockTab::GetParentWindow() const
```

AST · строки 408–412

```
410 Объявляет — TSharedPtr<SDockingArea> DockingAreaPtr = this->GetDockArea();
411 Возвращает DockingAreaPtr.IsValid() ? DockingAreaPtr->GetParentWindow() : TSharedPtr<SWindow>()
```

<a id="sym-1557094"></a>

## SDockTab::SDockTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 414 · function

```
SDockTab::SDockTab()
```

AST · строки 414–432

```
415 Инициализирует — : Content(SNew(SSpacer)) , TabWellContentLeft(SNullWidget::NullWidget) , TabWellContentRight(SNullWidget::NullWidget) , TitleBarContentRight(SNullWidget::NullWidget) , LayoutIdentifier(NAME_None) , TabRole(ETabRole::PanelTab) , ParentPtr() , TabLabel(NSLOCTEXT("DockTab", "DefaultTabTitle", "UNNAMED")) , TabLabelSuffix(FText::GetEmpty()) , OnTabClosed() , OnTabActivated() , OnCanCloseTab() , ContentAreaPadding( 2.f ) , AutosizePolicy(EDockTabAutosizePolicy::None) , TabColorScale(FLinearColor::Transparent) , LastActivationTime(0.0)
431 Пустое тело функции.
```

<a id="sym-1557095"></a>

## SDockTab::ActivateInParent

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 434 · function

```
void SDockTab::ActivateInParent(ETabActivationCause InActivationCause)
```

AST · строки 434–450

```
436 Объявляет — TSharedPtr<SDockingTabWell> ParentTabWell = ParentPtr.Pin();
437 Если (ParentTabWell.IsValid())
439   Вызывает ParentTabWell->BringTabToFront(SharedThis(this))
442 Вызывает OnTabActivated.ExecuteIfBound(SharedThis(this), InActivationCause)
444 Если (InActivationCause != UserClickedOnTab || !GetContent()->SupportsKeyboardFocus())
446   Завершает вызов без значения
449 Вызывает FSlateApplication::Get().SetKeyboardFocus(GetContent(), EFocusCause::SetDirectly)
```

<a id="sym-1557096"></a>

## SDockTab::SetTabManager

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 452 · function

```
void SDockTab::SetTabManager(const TSharedPtr<FTabManager> & InTabManager)
```

AST · строки 452–471

```
455 Объявляет — TSharedPtr<FTabManager> Previous = MyTabManager.Pin();
456 Если (Previous && Previous != InTabManager)
458   Вызывает Previous->GetTabPermissionList()->OnFilterChanged().RemoveAll(this)
462 Записывает в MyTabManager значение InTabManager
464 Если (InTabManager)
466   Если (!InTabManager->GetTabPermissionList()->OnFilterChanged().IsBoundToObject(this))
468     Вызывает InTabManager->GetTabPermissionList()->OnFilterChanged().AddSP(this, &SDockTab::CheckTabAllowed)
```

<a id="sym-1557097"></a>

## SDockTab::SetOnPersistVisualState

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 473 · function

```
void SDockTab::SetOnPersistVisualState(const FOnPersistVisualState & Handler)
```

Выполняет присваивание OnPersistVisualState из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–476

```
475 Записывает в OnPersistVisualState значение Handler
```

<a id="sym-1557098"></a>

## SDockTab::SetOnExtendContextMenu

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 478 · function

```
void SDockTab::SetOnExtendContextMenu(const FExtendContextMenu & Handler)
```

Выполняет присваивание OnExtendContextMenu из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–481

```
480 Записывает в OnExtendContextMenu значение Handler
```

<a id="sym-1557099"></a>

## SDockTab::SetCanCloseTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 483 · function

```
void SDockTab::SetCanCloseTab(const FCanCloseTab & InOnTabClosing)
```

Выполняет присваивание OnCanCloseTab из InOnTabClosing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 483–486

```
485 Записывает в OnCanCloseTab значение InOnTabClosing
```

<a id="sym-1557100"></a>

## SDockTab::SetOnTabClosed

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 488 · function

```
void SDockTab::SetOnTabClosed(const FOnTabClosedCallback & InDelegate)
```

Выполняет присваивание OnTabClosed из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 488–491

```
490 Записывает в OnTabClosed значение InDelegate
```

<a id="sym-1557101"></a>

## SDockTab::SetOnTabActivated

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 493 · function

```
void SDockTab::SetOnTabActivated(const FOnTabActivatedCallback & InDelegate)
```

Выполняет присваивание OnTabActivated из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 493–496

```
495 Записывает в OnTabActivated значение InDelegate
```

<a id="sym-1557102"></a>

## SDockTab::SetOnTabRenamed

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 498 · function

```
void SDockTab::SetOnTabRenamed(const FOnTabRenamed & InDelegate)
```

Выполняет присваивание OnTabRenamed из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–501

```
500 Записывает в OnTabRenamed значение InDelegate
```

<a id="sym-1557103"></a>

## SDockTab::SetOnTabDrawerOpened

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 503 · function

```
void SDockTab::SetOnTabDrawerOpened(const FSimpleDelegate InDelegate)
```

Выполняет присваивание OnTabDrawerOpenedEvent из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 503–506

```
505 Записывает в OnTabDrawerOpenedEvent значение InDelegate
```

<a id="sym-1557104"></a>

## SDockTab::SetOnTabDrawerClosed

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 508 · function

```
void SDockTab::SetOnTabDrawerClosed(const FSimpleDelegate InDelegate)
```

Выполняет присваивание OnTabDrawerClosedEvent из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–511

```
510 Записывает в OnTabDrawerClosedEvent значение InDelegate
```

<a id="sym-1557105"></a>

## SDockTab::SetOnTabRelocated

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 513 · function

```
void SDockTab::SetOnTabRelocated(const FSimpleDelegate InDelegate)
```

Выполняет присваивание OnTabRelocated из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–516

```
515 Записывает в OnTabRelocated значение InDelegate
```

<a id="sym-1557106"></a>

## SDockTab::SetOnTabDraggedOverDockArea

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 518 · function

```
void SDockTab::SetOnTabDraggedOverDockArea(const FSimpleDelegate InDelegate)
```

Выполняет присваивание OnTabDraggedOverDockArea из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 518–521

```
520 Записывает в OnTabDraggedOverDockArea значение InDelegate
```

<a id="sym-1557107"></a>

## SDockTab::GetTabManager

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 523 · function

```
TSharedRef<FTabManager> SDockTab::GetTabManager() const
```

AST · строки 523–526

```
525 Возвращает MyTabManager.Pin().ToSharedRef()
```

<a id="sym-1557108"></a>

## SDockTab::GetTabManagerPtr

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 528 · function

```
TSharedPtr<FTabManager> SDockTab::GetTabManagerPtr() const
```

Возвращает результат MyTabManager.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает MyTabManager.Pin()
```

<a id="sym-1557109"></a>

## SDockTab::DrawAttention

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 533 · function

```
void SDockTab::DrawAttention()
```

AST · строки 533–540

```
535 Объявляет — TSharedPtr<FTabManager> TabManager = GetTabManagerPtr();
536 Если (TabManager.IsValid())
538   Вызывает TabManager->DrawAttention(SharedThis(this))
```

<a id="sym-1557110"></a>

## SDockTab::ProvideDefaultLabel

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 542 · function

```
void SDockTab::ProvideDefaultLabel(const FText & InDefaultLabel)
```

AST · строки 542–549

```
544 Объявляет — const bool UserProvidedLabel = TabLabel.IsBound() || !TabLabel.Get().IsEmpty();
545 Если ( !UserProvidedLabel )
547   Записывает в TabLabel значение InDefaultLabel
```

<a id="sym-1557111"></a>

## SDockTab::ProvideDefaultIcon

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 551 · function

```
void SDockTab::ProvideDefaultIcon(const FSlateBrush * InDefaultIcon)
```

AST · строки 551–558

```
553 Объявляет — const bool UserProvidedIcon = TabIcon.IsBound() || (TabIcon.Get() && TabIcon.Get() != FStyleDefaults::GetNoBrush());
554 Если ( !UserProvidedIcon )
556   Записывает в TabIcon значение InDefaultIcon
```

<a id="sym-1557112"></a>

## SDockTab::PlaySpawnAnim

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 560 · function

```
void SDockTab::PlaySpawnAnim()
```

AST · строки 560–563

```
562 Вызывает SpawnAnimCurve.Play( this->AsShared() )
```

<a id="sym-1557113"></a>

## SDockTab::FlashTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 565 · function

```
void SDockTab::FlashTab()
```

AST · строки 565–569

```
567 Записывает в FlashTabCurve значение FCurveSequence(0, SDockTabDefs::TabFlashDuration, ECurveEaseFunction::Linear)
568 Вызывает FlashTabCurve.Play( this->AsShared() )
```

<a id="sym-1557114"></a>

## SDockTab::GetFlashValue

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 571 · function

```
float SDockTab::GetFlashValue() const
```

AST · строки 571–586

```
573 Если (FlashTabCurve.IsPlaying())
575   Объявляет — const float Lerp = FlashTabCurve.GetLerp();
577   Объявляет — const float SinRateMultiplier = 2.0f * PI * SDockTabDefs::TabFlashDuration * SDockTabDefs::TabFlashFrequency;
578   Объявляет — const float SinTerm = 0.5f * (FMath::Sin(Lerp * SinRateMultiplier) + 1.0f);
580   Объявляет — const float FadeTerm = 1.0f - Lerp;
582   Возвращает SinTerm * FadeTerm
585 Возвращает 0.0f
```

<a id="sym-1557115"></a>

## SDockTab::SetDraggedOverDockArea

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 588 · function

```
void SDockTab::SetDraggedOverDockArea(const TSharedPtr<SDockingArea> & Area)
```

AST · строки 588–592

```
590 Записывает в DraggedOverDockingArea значение Area
591 Вызывает OnTabDraggedOverDockArea.ExecuteIfBound()
```

<a id="sym-1557116"></a>

## SDockTab::HasSiblingTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 594 · function

```
bool SDockTab::HasSiblingTab(const FTabId & SiblingTabId,const bool TreatIndexNoneAsWildcard) const
```

AST · строки 594–598

```
596 Объявляет — TSharedPtr<SDockingTabStack> ParentTabStack = GetParentDockTabStack();
597 Возвращает (ParentTabStack.IsValid()) ? ParentTabStack->HasTab(FTabMatcher(SiblingTabId, static_cast<ETabState::Type>(ETabState::ClosedTab | ETabState::OpenedTab | ETabState::SidebarTab), TreatIndexNoneAsWildcard)) : false
```

<a id="sym-1557117"></a>

## SDockTab::Construct

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 600 · function

```
void SDockTab::Construct(const FArguments & InArgs)
```

AST · строки 600–762

```
602 Записывает в SpawnAnimCurve значение FCurveSequence(0, 0.15f)
603 Вызывает SpawnAnimCurve.JumpToEnd()
606 Записывает в this->Content значение InArgs._Content.Widget
607 Записывает в this->TabWellContentLeft значение InArgs._TabWellContentLeft.Widget
608 Записывает в this->TabWellContentRight значение InArgs._TabWellContentRight.Widget
609 Записывает в this->TabRole значение InArgs._TabRole
610 Записывает в this->OnTabClosed значение InArgs._OnTabClosed
611 Записывает в this->OnTabActivated значение InArgs._OnTabActivated
612 Записывает в this->OnCanCloseTab значение InArgs._OnCanCloseTab
613 Записывает в this->bCanEverClose значение InArgs._CanEverClose
614 Записывает в this->OnPersistVisualState значение InArgs._OnPersistVisualState
615 Записывает в this->OnExtendContextMenu значение InArgs._OnExtendContextMenu
616 Записывает в this->TabLabel значение InArgs._Label
617 Записывает в this->TabLabelSuffix значение InArgs._LabelSuffix
618 Записывает в this->AutosizePolicy значение (InArgs._ShouldAutosize && InArgs._AutosizePolicy == EDockTabAutosizePolicy::None) ? EDockTabAutosizePolicy::LayoutAxis : InArgs._AutosizePolicy
620 Записывает в this->TabColorScale значение InArgs._TabColorScale
621 Записывает в this->IconColor значение InArgs._IconColor
623 Записывает в OnTabDrawerClosedEvent значение InArgs._OnTabDrawerClosed
624 Записывает в OnTabRelocated значение InArgs._OnTabRelocated
625 Записывает в OnTabDraggedOverDockArea значение InArgs._OnTabDraggedOverDockArea
627 Записывает в MajorTabStyle значение &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.MajorTab")
628 Записывает в GenericTabStyle значение &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab")
630 Записывает в ContentAreaPadding значение InArgs._ContentPadding
632 Объявляет — const FButtonStyle* const CloseButtonStyle = &GetCurrentStyle().CloseButtonStyle;
633 Объявляет — const FTextBlockStyle* const TabTextStyle = &GetCurrentStyle().TabTextStyle;
636 Объявляет — static FLinearColor ActiveBorderColor = FAppStyle::Get().GetSlateColor("Docking.Tab.ActiveTabIndicatorColor").GetSpecifiedColor();
637 Объявляет — static FLinearColor ActiveBorderColorTransparent = FLinearColor(ActiveBorderColor.R, ActiveBorderColor.G, ActiveBorderColor.B, 0.0f);
638 Объявляет — static TArray<FLinearColor> GradientStops{ ActiveBorderColorTransparent, ActiveBorderColor, ActiveBorderColorTransparent };
640 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FStyleDefaults::GetNoBrush() ) .VAlign(VAlign_Bottom) .Padding( 0.0f ) .ForegroundColor(InArgs._ForegroundColor) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image( this, &SDockTab::GetImageBrush ) ] // Overlay for active tab indication. + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SComplexGradient) .Visibility(this, &SDockTab::GetActiveTabIndicatorVisibility) .DesiredSizeOverride(FVector2D(1.0f, 1.0f)) .GradientColors(GradientStops) .Orientation(EOrientation::Orient_Vertical) ] // Overlay for flashing a tab for attention + SOverlay::Slot() [ SNew(SBorder) // Don't allow flasher tab overlay to absorb mouse clicks
				.Visibility( EVisibility::HitTestInvisible )
				.Padding( this, &SDockTab::GetTabPadding )
				.BorderImage( this, &SDockTab::GetFlashOverlayImageBrush )
				.BorderBackgroundColor( this, &SDockTab::GetFlashColor )
			]

			+ SOverlay::Slot()
			.Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDockTab::GetTabPadding)))
			.VAlign(VAlign_Center)
			.HAlign(HAlign_Fill)
			[
				SNew(SHorizontalBox)
				.Visibility(EVisibility::Visible)
				.ToolTip(InArgs._ToolTip)
				.ToolTipText(InArgs._ToolTipText.IsSet() ? InArgs._ToolTipText : TAttribute<FText>(this, &SDockTab::GetTabLabel))

				// Tab Icon
				+ SHorizontalBox::Slot()
				.AutoWidth()
				.VAlign(VAlign_Center)
				.Padding(IsTabNameHidden() ? FMargin(0) : FMargin(0, 0, 5, 0))
				[
					SNew(SBorder)
					// Don't allow active tab overlay to absorb mouse clicks .Padding(this, &SDockTab::GetTabIconBorderPadding) .Visibility(EVisibility::HitTestInvisible) // Overlay for color-coded tab effect .BorderImage(this, &SDockTab::GetColorOverlayImageBrush) .BorderBackgroundColor(this, &SDockTab::GetTabColor) [ SAssignNew(IconWidget, SImage) .ColorAndOpacity(this, &SDockTab::GetIconColor) .Image(this, &SDockTab::GetTabIcon) .DesiredSizeOverride(this, &SDockTab::GetTabIconSize) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ // Label sub HBox SNew(SHorizontalBox) .ToolTip(InArgs._ToolTip) // Tab Label + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) [ SAssignNew(LabelWidget, STextBlock) .TextStyle(&GetCurrentStyle().TabTextStyle) .Text(this, &SDockTab::GetTabLabel) .OverflowPolicy(InArgs._LabelOverflowPolicy) ] // Tab Label Suffix + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) [ SAssignNew(LabelSuffix, STextBlock) .TextStyle(&GetCurrentStyle().TabTextStyle) .Text(this, &SDockTab::GetTabLabelSuffix) ] ] // @todo toolkit major: Could inject inline content here into tab for standalone asset editing dropdown/dirty state, etc. + SHorizontalBox::Slot() .AutoWidth() .HAlign(IsTabNameHidden() ? HAlign_Left : HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( CloseButtonStyle ) .OnClicked( this, &SDockTab::OnCloseButtonClicked ) .ContentPadding(FMargin(0.0, 1.5, 0.0, 0.0)) .ToolTipText(this, &SDockTab::GetCloseButtonToolTipText) .Visibility(this, &SDockTab::HandleIsCloseButtonVisible) [ SNew(SSpacer) .Size( CloseButtonStyle->Normal.ImageSize ) ] ] ] ] )
```

<a id="sym-1557118"></a>

## SDockTab::TriggerActivateTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 764 · function

```
EActiveTimerReturnType SDockTab::TriggerActivateTab(double InCurrentTime,float InDeltaTime)
```

AST · строки 764–768

```
766 Вызывает ActivateInParent( ETabActivationCause::UserClickedOnTab )
767 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1557119"></a>

## SDockTab::OnHandleUpdateStyle

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 770 · function

```
EActiveTimerReturnType SDockTab::OnHandleUpdateStyle(double InCurrentTime,float InDeltaTime)
```

AST · строки 770–779

```
772 Если (GetParent().IsValid() && GetParent()->GetDockArea().IsValid())
774   Вызывает UpdateTabStyle()
775   Возвращает EActiveTimerReturnType::Stop
778 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1557120"></a>

## SDockTab::OnParentSet

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 781 · function

```
void SDockTab::OnParentSet()
```

AST · строки 781–788

```
784 Если (!UpdateStyleTimerHandle.IsValid())
786   Записывает в UpdateStyleTimerHandle значение RegisterActiveTimer(0, FWidgetActiveTimerDelegate::CreateSP(this, &SDockTab::OnHandleUpdateStyle))
```

<a id="sym-1557121"></a>

## SDockTab::UpdateTabStyle

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 790 · function

```
void SDockTab::UpdateTabStyle()
```

AST · строки 790–795

```
792 Объявляет — const FTextBlockStyle& TabTextStyle = GetCurrentStyle().TabTextStyle;
793 Вызывает LabelSuffix->SetTextStyle(&TabTextStyle)
794 Вызывает LabelWidget->SetTextStyle(&TabTextStyle)
```

<a id="sym-1557122"></a>

## SDockTab::OnTabDrawerOpened

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 797 · function

```
void SDockTab::OnTabDrawerOpened()
```

Передаёт управление OnTabDrawerOpenedEvent.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает OnTabDrawerOpenedEvent.ExecuteIfBound()
```

<a id="sym-1557123"></a>

## SDockTab::OnTabDrawerClosed

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 802 · function

```
void SDockTab::OnTabDrawerClosed()
```

Передаёт управление OnTabDrawerClosedEvent.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 802–805

```
804 Вызывает OnTabDrawerClosedEvent.ExecuteIfBound()
```

<a id="sym-1557124"></a>

## SDockTab::NotifyTabRelocated

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 807 · function

```
void SDockTab::NotifyTabRelocated()
```

Передаёт управление OnTabRelocated.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 807–810

```
809 Вызывает OnTabRelocated.ExecuteIfBound()
```

<a id="sym-1557125"></a>

## SDockTab::CheckTabAllowed

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 812 · function

```
void SDockTab::CheckTabAllowed()
```

AST · строки 812–826

```
814 Если (!LayoutIdentifier.TabType.IsNone())
816   Объявляет — TSharedPtr<FTabManager> Manager = MyTabManager.Pin();
817   Если (Manager)
819     Если (!Manager->GetTabPermissionList()->PassesFilter(LayoutIdentifier.TabType))
821       Вызывает UE_LOGF(LogSlate, Verbose, "Closing tab because type does not pass filter: %ls", *LayoutIdentifier.TabType.ToString())
822       Вызывает RequestCloseTab()
```

<a id="sym-1557126"></a>

## SDockTab::RemoveTabFromParent_Internal

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 828 · function

```
void SDockTab::RemoveTabFromParent_Internal()
```

AST · строки 828–845

```
831 Объявляет — TSharedRef<SDockTab> This = SharedThis(this);
832 Если (ParentPtr.IsValid())
834   Вызывает ParentPtr.Pin()->RemoveAndDestroyTab(This, SDockingNode::TabRemoval_Closed)
836 Иначе
836   Если (TSharedPtr<SDockingArea> DockingArea = ParentDockingAreaPtr.Pin())
839     Вызывает DockingArea->ClosePanelDrawerForTransfer()
840     Вызывает DockingArea->RemoveHiddenInactivePanelDrawerTab(This)
843 Вызывает ParentPtr.Reset()
844 Вызывает ParentDockingAreaPtr.Reset()
```

<a id="sym-1557127"></a>

## SDockTab::GetCurrentStyle

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 847 · function

```
const FDockTabStyle & SDockTab::GetCurrentStyle() const
```

Границы Ctags · строки 847–855

```
849 Если ( GetVisualTabRole() == ETabRole::MajorTab )
851   Возвращает *MajorTabStyle
854 Возвращает *GenericTabStyle
```

<a id="sym-1557128"></a>

## SDockTab::GetImageBrush

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 857 · function

```
const FSlateBrush * SDockTab::GetImageBrush() const
```

AST · строки 857–871

```
859 Объявляет — const FDockTabStyle& CurrentStyle = GetCurrentStyle();
862 Если ( this->IsForeground() )
864   Возвращает &CurrentStyle.ForegroundBrush
866 Иначе
866   Если ( this->IsHovered() )
868     Возвращает &CurrentStyle.HoveredBrush
870 Возвращает &CurrentStyle.NormalBrush
```

<a id="sym-1557129"></a>

## SDockTab::GetTabPadding

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 874 · function

```
FMargin SDockTab::GetTabPadding() const
```

AST · строки 874–880

```
876 Объявляет — FMargin NewPadding = GetCurrentStyle().TabPadding;
877 Обновляет NewPadding.Top операцией *= с SDockTabDefs::TabVerticalPaddingScaleOverride
878 Обновляет NewPadding.Bottom операцией *= с SDockTabDefs::TabVerticalPaddingScaleOverride
879 Возвращает NewPadding
```

<a id="sym-1557130"></a>

## SDockTab::GetTabIconBorderPadding

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 882 · function

```
FMargin SDockTab::GetTabIconBorderPadding() const
```

AST · строки 882–885

```
884 Возвращает FMargin(GetCurrentStyle().IconBorderPadding)
```

<a id="sym-1557131"></a>

## SDockTab::GetColorOverlayImageBrush

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 887 · function

```
const FSlateBrush * SDockTab::GetColorOverlayImageBrush() const
```

AST · строки 887–894

```
889 Если (this->TabColorScale.Get().A > 0.0f)
891   Возвращает &GetCurrentStyle().ColorOverlayIconBrush
893 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1557132"></a>

## SDockTab::GetActiveTabIndicatorVisibility

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 896 · function

```
EVisibility SDockTab::GetActiveTabIndicatorVisibility() const
```

AST · строки 896–899

```
898 Возвращает IsActive() && GetVisualTabRole() != ETabRole::MajorTab ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1557133"></a>

## SDockTab::GetIconColor

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 901 · function

```
FSlateColor SDockTab::GetIconColor() const
```

AST · строки 901–917

```
903 Если (!IconColor.IsSet())
905   Возвращает FSlateColor::UseForeground()
908 Если (this->IsForeground() || this->IsHovered())
910   Возвращает IconColor.Get()
912 Иначе
914   Возвращает IconColor.Get().CopyWithNewOpacity(0.7f)
```

<a id="sym-1557134"></a>

## SDockTab::GetTabColor

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 918 · function

```
FSlateColor SDockTab::GetTabColor() const
```

Возвращает результат TabColorScale.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает TabColorScale.Get()
```

<a id="sym-1557135"></a>

## SDockTab::GetFlashOverlayImageBrush

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 924 · function

```
const FSlateBrush * SDockTab::GetFlashOverlayImageBrush() const
```

AST · строки 924–932

```
926 Если (FlashTabCurve.IsPlaying())
929   Возвращает &GetCurrentStyle().ColorOverlayTabBrush
931 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1557136"></a>

## SDockTab::ExtendContextMenu

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 934 · function

```
void SDockTab::ExtendContextMenu(FMenuBuilder & MenuBuilder)
```

Передаёт управление OnExtendContextMenu.ExecuteIfBound с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает OnExtendContextMenu.ExecuteIfBound(MenuBuilder)
```

<a id="sym-1557137"></a>

## SDockTab::GetFlashColor

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 939 · function

```
FSlateColor SDockTab::GetFlashColor() const
```

AST · строки 939–950

```
941 Если ( GetCurrentStyle().FlashColor.IsColorSpecified() )
943   Объявляет — FLinearColor Color = GetCurrentStyle().FlashColor.GetSpecifiedColor();
944   Записывает в Color.A значение GetFlashValue()
946   Возвращает FSlateColor(Color)
949 Возвращает FLinearColor::White
```

<a id="sym-1557138"></a>

## SDockTab::GetOverlapWidth

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 952 · function

```
float SDockTab::GetOverlapWidth() const
```

AST · строки 952–955

```
954 Возвращает GetCurrentStyle().OverlapWidth
```

<a id="sym-1557139"></a>

## SDockTab::GetTabLabel

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 957 · function

```
FText SDockTab::GetTabLabel() const
```

Возвращает результат TabLabel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–960

```
959 Возвращает TabLabel.Get()
```

<a id="sym-1557140"></a>

## SDockTab::SetLabel

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 962 · function

```
void SDockTab::SetLabel(const TAttribute<FText> & InTabLabel)
```

AST · строки 962–966

```
964 Записывает в TabLabel значение InTabLabel
965 Вызывает OnTabRenamed.ExecuteIfBound(SharedThis(this))
```

<a id="sym-1557141"></a>

## SDockTab::GetTabLabelSuffix

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 968 · function

```
FText SDockTab::GetTabLabelSuffix() const
```

Возвращает результат TabLabelSuffix.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает TabLabelSuffix.Get()
```

<a id="sym-1557142"></a>

## SDockTab::SetTabLabelSuffix

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 973 · function

```
void SDockTab::SetTabLabelSuffix(const TAttribute<FText> & InTabLabelSuffix)
```

Выполняет присваивание TabLabelSuffix из InTabLabelSuffix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 973–976

```
975 Записывает в TabLabelSuffix значение InTabLabelSuffix
```

<a id="sym-1557143"></a>

## SDockTab::SetTabLabelOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 978 · function

```
void SDockTab::SetTabLabelOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy) const
```

AST · строки 978–984

```
980 Если (LabelWidget.IsValid())
982   Вызывает LabelWidget->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1557144"></a>

## SDockTab::GetTabIcon

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 986 · function

```
const FSlateBrush * SDockTab::GetTabIcon() const
```

Возвращает результат TabIcon.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–989

```
988 Возвращает TabIcon.Get()
```

<a id="sym-1557145"></a>

## SDockTab::SetTabToolTipWidget

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 991 · function

```
void SDockTab::SetTabToolTipWidget(TSharedPtr<SToolTip> InTabToolTipWidget)
```

AST · строки 991–995

```
993 Вызывает IconWidget->SetToolTip(InTabToolTipWidget)
994 Вызывает LabelWidget->SetToolTip(InTabToolTipWidget)
```

<a id="sym-1557146"></a>

## SDockTab::SetTabIcon

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 997 · function

```
void SDockTab::SetTabIcon(const TAttribute<const FSlateBrush * > InTabIcon)
```

Выполняет присваивание TabIcon из InTabIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 997–1000

```
999 Записывает в TabIcon значение InTabIcon
```

<a id="sym-1557147"></a>

## SDockTab::ShouldAutosize

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1002 · function

```
bool SDockTab::ShouldAutosize() const
```

Результат определяет оператор != для левого операнда AutosizePolicy и правого операнда EDockTabAutosizePolicy::None.

AST · строки 1002–1005

```
1004 Возвращает AutosizePolicy != EDockTabAutosizePolicy::None
```

<a id="sym-1557148"></a>

## SDockTab::SetShouldAutosize

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1007 · function

```
void SDockTab::SetShouldAutosize(const bool bNewShouldAutosize)
```

AST · строки 1007–1010

```
1009 Записывает в AutosizePolicy значение bNewShouldAutosize ? EDockTabAutosizePolicy::LayoutAxis : EDockTabAutosizePolicy::None
```

<a id="sym-1557149"></a>

## SDockTab::GetAutosizePolicy

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1012 · function

```
EDockTabAutosizePolicy SDockTab::GetAutosizePolicy() const
```

AST · строки 1012–1015

```
1014 Возвращает AutosizePolicy
```

<a id="sym-1557150"></a>

## SDockTab::SetAutosizePolicy

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1017 · function

```
void SDockTab::SetAutosizePolicy(const EDockTabAutosizePolicy InNewPolicy)
```

Выполняет присваивание AutosizePolicy из InNewPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1017–1020

```
1019 Записывает в AutosizePolicy значение InNewPolicy
```

<a id="sym-1557151"></a>

## SDockTab::OnCloseButtonClicked

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1022 · function

```
FReply SDockTab::OnCloseButtonClicked()
```

AST · строки 1022–1027

```
1024 Вызывает RequestCloseTab()
1026 Возвращает FReply::Handled()
```

<a id="sym-1557152"></a>

## SDockTab::GetCloseButtonToolTipText

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1029 · function

```
FText SDockTab::GetCloseButtonToolTipText() const
```

AST · строки 1029–1048

```
1031 Объявляет — TSharedPtr<FUICommandInfo> CloseCommand = GetVisualTabRole() == ETabRole::MajorTab ? FTabCommands::Get().CloseMajorTab : FTabCommands::Get().CloseMinorTab;
1034 Объявляет — FFormatNamedArguments Arguments;
1035 Вызывает Arguments.Add(TEXT("Label"), NSLOCTEXT("DockTab", "CloseButtonToolTipLabel", "Close Tab"))
1037 Объявляет — FText InputText = CloseCommand->GetInputText();
1038 Если (InputText.IsEmptyOrWhitespace())
1040   Вызывает Arguments.Add(TEXT("InputText"), InputText)
1042 Иначе
1044   Вызывает Arguments.Add(TEXT("InputText"), FText::Format(NSLOCTEXT("DockTab", "CloseButtonInputText", "({0})"), InputText))
1047 Возвращает FText::Format(NSLOCTEXT("DockTab", "CloseButtonToolTipFormat", "{Label} {InputText}"), Arguments)
```

<a id="sym-1557153"></a>

## SDockTab::HandleIsCloseButtonVisible

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1050 · function

```
EVisibility SDockTab::HandleIsCloseButtonVisible() const
```

AST · строки 1050–1056

```
1052 Объявляет — TSharedPtr<FTabManager> Manager = MyTabManager.Pin();
1053 Объявляет — const bool bIsVisibled = IsHovered() || IsForeground();
1054 Объявляет — const bool bIsTabCloseable = Manager == nullptr || Manager->IsTabCloseable(SharedThis(this));
1055 Возвращает bCanEverClose && !IsTabLocked() && bIsVisibled && bIsTabCloseable ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1557154"></a>

## SDockTab::GetTabIconSize

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1058 · function

```
TOptional<FVector2D> SDockTab::GetTabIconSize() const
```

AST · строки 1058–1061

```
1060 Возвращает FVector2D(GetCurrentStyle().IconSize)
```

<a id="sym-1557155"></a>

## SDockTab::CanCloseTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1063 · function

```
bool SDockTab::CanCloseTab() const
```

Возвращает результат CanCloseTab с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1063–1066

```
1065 Возвращает CanCloseTab(false)
```

<a id="sym-1557156"></a>

## SDockTab::CanCloseTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1068 · function

```
bool SDockTab::CanCloseTab(bool bIgnoreLockedTabs) const
```

AST · строки 1068–1098

```
1073 Если (!bCanEverClose)
1075   Возвращает false
1078 Если (TSharedPtr<FTabManager> Manager = MyTabManager.Pin(); Manager && !Manager->IsTabCloseable(SharedThis(this)))
1081   Возвращает false
1084 Если (!bIgnoreLockedTabs)
1086   Если (IsTabLocked())
1088     Возвращает false
1092 Если (OnCanCloseTab.IsBound() && !OnCanCloseTab.Execute())
1094   Возвращает false
1097 Возвращает true
```

<a id="sym-1557157"></a>

## SDockTab::RequestCloseTab

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1100 · function

```
bool SDockTab::RequestCloseTab()
```

AST · строки 1100–1123

```
1102 Вызывает this->PersistVisualState()
1105 Объявляет — const bool bCanCloseTabNow = CanCloseTab();
1107 Если (bCanCloseTabNow)
1109   Если (GetParentDockTabStack() && GetParentDockTabStack()->GetDockArea() && GetParentDockTabStack()->GetDockArea()->IsTabInSidebar(SharedThis(this)))
1113     Вызывает OnTabClosed.ExecuteIfBound(SharedThis(this))
1114     Вызывает GetParentDockTabStack()->GetDockArea()->RemoveTabFromSidebar(SharedThis(this))
1116   Иначе
1118     Вызывает RemoveTabFromParent()
1122 Возвращает bCanCloseTabNow
```

<a id="sym-1557158"></a>

## SDockTab::IsTabLocked

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1125 · function

```
bool SDockTab::IsTabLocked() const
```

AST · строки 1125–1129

```
1127 Объявляет — const TSharedPtr<SDockingTabStack>& StackTab = GetParentDockTabStack();
1128 Возвращает StackTab.IsValid() ? StackTab->IsTabLocked(SharedThis(this)) : false
```

<a id="sym-1557159"></a>

## SDockTab::PersistVisualState

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1131 · function

```
void SDockTab::PersistVisualState()
```

Передаёт управление OnPersistVisualState.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1131–1134

```
1133 Вызывает OnPersistVisualState.ExecuteIfBound()
```

<a id="sym-1557160"></a>

## SDockTab::GetAnimatedScale

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1137 · function

```
UE::Slate::FDeprecateVector2DResult SDockTab::GetAnimatedScale() const
```

AST · строки 1137–1142

```
1139 Объявляет — static FVector2f FullyOpen = FVector2f::UnitVector;
1140 Объявляет — static FVector2f FullyClosed = FVector2f(1.0f, 0.0f);
1141 Возвращает FMath::Lerp(FullyClosed, FullyOpen, SpawnAnimCurve.GetLerp())
```

<a id="sym-1557161"></a>

## SDockTab::UpdateActivationTime

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1144 · function

```
void SDockTab::UpdateActivationTime()
```

AST · строки 1144–1150

```
1146 Если (FSlateApplication::IsInitialized())
1148   Записывает в LastActivationTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1557162"></a>

## SDockTab::SetParentDockTabStackTabWellHidden

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1153 · function

```
void SDockTab::SetParentDockTabStackTabWellHidden(bool bIsTabWellHidden)
```

AST · строки 1153–1169

```
1155 Если ( const TSharedPtr<SDockingTabStack> ParentStack = GetParentDockTabStack() )
1157   Если ( bIsTabWellHidden )
1159     Если ( ParentStack->CanHideTabWell() )
1161       Вызывает ParentStack->SetTabWellHidden(true)
1164   Иначе
1166     Вызывает ParentStack->SetTabWellHidden(false)
```

<a id="sym-1557163"></a>

## SDockTab::IsTabNameHidden

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1171 · function

```
bool SDockTab::IsTabNameHidden() const
```

AST · строки 1171–1174

```
1173 Возвращает bIsTabNameHidden
```

<a id="sym-1557164"></a>

## SDockTab::SetIsTabNameHidden

Source/Runtime/Slate/Private/Widgets/Docking/SDockTab.cpp, строка 1176 · function

```
void SDockTab::SetIsTabNameHidden(bool bInIsTabNameHidden)
```

Выполняет присваивание bIsTabNameHidden из bInIsTabNameHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1176–1179

```
1178 Записывает в bIsTabNameHidden значение bInIsTabNameHidden
```

<a id="sym-1557165"></a>

## SSpinningImage::Construct

Source/Runtime/Slate/Private/Widgets/Images/SSpinningImage.cpp, строка 7 · function

```
void SSpinningImage::Construct(const FArguments & InArgs)
```

AST · строки 7–19

```
9 Вызывает SetImage(InArgs._Image)
10 Вызывает SetColorAndOpacity(InArgs._ColorAndOpacity)
12 Если (InArgs._OnMouseButtonDown.IsBound())
14   Вызывает SetOnMouseButtonDown(InArgs._OnMouseButtonDown)
17 Записывает в SpinAnimationSequence значение FCurveSequence(0.f, InArgs._Period)
18 Вызывает SpinAnimationSequence.Play(AsShared(), true, 0.f, false)
```

<a id="sym-1557166"></a>

## SSpinningImage::OnPaint

Source/Runtime/Slate/Private/Widgets/Images/SSpinningImage.cpp, строка 22 · function

```
int32 SSpinningImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 22–48

```
24 Объявляет — const FSlateBrush* ImageBrush = GetImageAttribute().Get();
26 Если ((ImageBrush != nullptr) && (ImageBrush->DrawAs != ESlateBrushDrawType::NoDrawType))
28   Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
29   Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
31   Объявляет — const FLinearColor FinalColorAndOpacity( InWidgetStyle.GetColorAndOpacityTint() * GetColorAndOpacityAttribute().Get().GetColor(InWidgetStyle) * ImageBrush->GetTint( InWidgetStyle ) );
33   Объявляет — const float Angle = SpinAnimationSequence.GetLerp() * 2.0f * PI;
35   Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ImageBrush, DrawEffects, Angle, TOptional<FVector2f>(), // Will auto rotate about center FSlateDrawElement::RelativeToElement, FinalColorAndOpacity )
47 Возвращает LayerId
```

<a id="sym-1557167"></a>

## SSpinningImage::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Images/SSpinningImage.cpp, строка 50 · function

```
bool SSpinningImage::ComputeVolatility() const
```

AST · строки 50–53

```
52 Возвращает SImage::ComputeVolatility() || SpinAnimationSequence.IsPlaying()
```

<a id="sym-1557168"></a>

## SThrobber::Construct

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 10 · function

```
void SThrobber::Construct(const FArguments & InArgs)
```

AST · строки 10–24

```
12 Записывает в PieceImage значение InArgs._PieceImage
13 Записывает в NumPieces значение InArgs._NumPieces
14 Записывает в Animate значение InArgs._Animate
16 Записывает в HBox значение SNew(SHorizontalBox)
18 Операция — this->ChildSlot [ HBox.ToSharedRef() ]
23 Вызывает ConstructPieces()
```

<a id="sym-1557169"></a>

## SThrobber::ConstructPieces

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 26 · function

```
void SThrobber::ConstructPieces()
```

AST · строки 26–51

```
28 Вызывает ThrobberCurve.Reset(NumPieces)
29 Записывает в AnimCurves значение FCurveSequence()
30 Вызывает HBox->ClearChildren()
31 Цикл — for (int32 PieceIndex = 0; PieceIndex < NumPieces; ++PieceIndex)
33   Вызывает ThrobberCurve.Add(AnimCurves.AddCurve(PieceIndex*0.05f, 1.5f))
35   Операция — HBox->AddSlot() .AutoWidth() [ SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .ContentScale(this, &SThrobber::GetPieceScale, PieceIndex) .ColorAndOpacity(this, &SThrobber::GetPieceColor, PieceIndex) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SThrobber::GetPieceBrush) ] ]
50 Вызывает AnimCurves.Play(AsShared(), true, 0.f, false)
```

<a id="sym-1557170"></a>

## SThrobber::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 53 · function

```
bool SThrobber::ComputeVolatility() const
```

AST · строки 53–56

```
55 Возвращает SCompoundWidget::ComputeVolatility() || Animate != EAnimation::None
```

<a id="sym-1557171"></a>

## SThrobber::GetPieceBrush

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 58 · function

```
const FSlateBrush * SThrobber::GetPieceBrush() const
```

AST · строки 58–61

```
60 Возвращает PieceImage
```

<a id="sym-1557172"></a>

## SThrobber::SetPieceImage

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 63 · function

```
void SThrobber::SetPieceImage(const FSlateBrush * InPieceImage)
```

AST · строки 63–70

```
65 Если (PieceImage != InPieceImage)
67   Записывает в PieceImage значение InPieceImage
68   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557173"></a>

## SThrobber::InvalidatePieceImage

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 72 · function

```
void SThrobber::InvalidatePieceImage()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557174"></a>

## SThrobber::SetNumPieces

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 77 · function

```
void SThrobber::SetNumPieces(int InNumPieces)
```

AST · строки 77–85

```
79 Если (NumPieces != InNumPieces)
81   Записывает в NumPieces значение InNumPieces
82   Вызывает ConstructPieces()
83   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557175"></a>

## SThrobber::SetAnimate

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 87 · function

```
void SThrobber::SetAnimate(EAnimation InAnimate)
```

AST · строки 87–95

```
89 Если (Animate != InAnimate)
91   Записывает в Animate значение InAnimate
93   Вызывает Invalidate(EInvalidateWidgetReason::PaintAndVolatility)
```

<a id="sym-1557176"></a>

## SThrobber::GetPieceScale

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 97 · function

```
FVector2D SThrobber::GetPieceScale(int32 PieceIndex) const
```

AST · строки 97–108

```
99 Объявляет — const float Value = FMath::Sin(2.f * PI * ThrobberCurve[PieceIndex].GetLerp());
101 Объявляет — const bool bAnimateHorizontally = ((0 != (Animate & Horizontal)));
102 Объявляет — const bool bAnimateVertically = (0 != (Animate & Vertical));
104 Возвращает FVector2D( bAnimateHorizontally ? Value : 1.0f, bAnimateVertically ? Value : 1.0f )
```

<a id="sym-1557177"></a>

## SThrobber::GetPieceColor

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 110 · function

```
FLinearColor SThrobber::GetPieceColor(int32 PieceIndex) const
```

AST · строки 110–122

```
112 Объявляет — const bool bAnimateOpacity = (0 != (Animate & Opacity));
113 Если (bAnimateOpacity)
115   Объявляет — const float Value = FMath::Sin(2.f * PI * ThrobberCurve[PieceIndex].GetLerp());
116   Возвращает FLinearColor(1.0f,1.0f,1.0f, Value)
118 Иначе
120   Возвращает FLinearColor::White
```

<a id="sym-1557178"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 128 · function

```
SLATE_IMPLEMENT_WIDGET(SCircularThrobber)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, ColorAndOpacity, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 128–132

```
131 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ColorAndOpacity, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557179"></a>

## SCircularThrobber::SCircularThrobber

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 135 · function

```
SCircularThrobber::SCircularThrobber()
```

AST · строки 135–137

```
136 Инициализирует — : ColorAndOpacity(*this)
137 Пустое тело функции.
```

<a id="sym-1557180"></a>

## SCircularThrobber::~SCircularThrobber

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 139 · prototype

```
SCircularThrobber::~SCircularThrobber()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557181"></a>

## SCircularThrobber::Construct

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 141 · function

```
void SCircularThrobber::Construct(const FArguments & InArgs)
```

AST · строки 141–151

```
143 Записывает в PieceImage значение InArgs._PieceImage
144 Записывает в NumPieces значение InArgs._NumPieces
145 Записывает в Period значение InArgs._Period
146 Записывает в Radius значение InArgs._Radius
147 Записывает в bColorAndOpacitySet значение InArgs._ColorAndOpacity.IsSet()
148 Вызывает ColorAndOpacity.Assign(*this, InArgs._ColorAndOpacity)
150 Вызывает ConstructSequence()
```

<a id="sym-1557182"></a>

## SCircularThrobber::SetPieceImage

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 153 · function

```
void SCircularThrobber::SetPieceImage(const FSlateBrush * InPieceImage)
```

AST · строки 153–160

```
155 Если (PieceImage != InPieceImage)
157   Записывает в PieceImage значение InPieceImage
158   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557183"></a>

## SCircularThrobber::InvalidatePieceImage

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 162 · function

```
void SCircularThrobber::InvalidatePieceImage()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557184"></a>

## SCircularThrobber::SetNumPieces

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 167 · function

```
void SCircularThrobber::SetNumPieces(const int32 InNumPieces)
```

AST · строки 167–174

```
169 Если (NumPieces != InNumPieces)
171   Записывает в NumPieces значение InNumPieces
172   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557185"></a>

## SCircularThrobber::SetPeriod

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 176 · function

```
void SCircularThrobber::SetPeriod(const float InPeriod)
```

AST · строки 176–183

```
178 Если (!FMath::IsNearlyEqual(Period, InPeriod))
180   Записывает в Period значение InPeriod
181   Вызывает ConstructSequence()
```

<a id="sym-1557186"></a>

## SCircularThrobber::SetRadius

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 185 · function

```
void SCircularThrobber::SetRadius(const float InRadius)
```

AST · строки 185–192

```
187 Если (!FMath::IsNearlyEqual(Radius, InRadius))
189   Записывает в Radius значение InRadius
190   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557187"></a>

## SCircularThrobber::ConstructSequence

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 194 · function

```
void SCircularThrobber::ConstructSequence()
```

AST · строки 194–199

```
196 Записывает в Sequence значение FCurveSequence()
197 Записывает в Curve значение Sequence.AddCurve(0.f, FMath::Max(Period, MinimumPeriodValue))
198 Вызывает Sequence.Play(AsShared(), true, 0.0f, false)
```

<a id="sym-1557188"></a>

## SCircularThrobber::OnPaint

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 201 · function

```
int32 SCircularThrobber::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 201–229

```
203 Объявляет — FLinearColor FinalColorAndOpacity;
204 Если (bColorAndOpacitySet)
206   Записывает в FinalColorAndOpacity значение ColorAndOpacity.Get().GetColor(InWidgetStyle)
208 Иначе
210   Записывает в FinalColorAndOpacity значение InWidgetStyle.GetColorAndOpacityTint() * PieceImage->GetTint(InWidgetStyle)
213 Объявляет — const FVector2D LocalOffset = (AllottedGeometry.GetLocalSize() - PieceImage->ImageSize) * 0.5f;
214 Объявляет — const float DeltaAngle = NumPieces > 0 ? 2 * PI / NumPieces : 0;
215 Объявляет — const float Phase = Curve.GetLerp() * 2 * PI;
217 Цикл — for (int32 PieceIdx = 0; PieceIdx < NumPieces; ++PieceIdx)
219   Объявляет — const float Angle = DeltaAngle * PieceIdx + Phase;
221   Объявляет — FSlateLayoutTransform PieceLocalTransform( (PieceIdx + 1) / (float)NumPieces, LocalOffset + LocalOffset * FVector2D(FMath::Sin(Angle), FMath::Cos(Angle)));
224   Объявляет — FPaintGeometry PaintGeom = AllottedGeometry.ToPaintGeometry(PieceImage->ImageSize, PieceLocalTransform);
225   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, PaintGeom, PieceImage, ESlateDrawEffect::None, FinalColorAndOpacity)
228 Возвращает LayerId
```

<a id="sym-1557189"></a>

## SCircularThrobber::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 231 · function

```
FVector2D SCircularThrobber::ComputeDesiredSize(float) const
```

AST · строки 231–234

```
233 Возвращает FVector2D(Radius, Radius) * 2
```

<a id="sym-1557190"></a>

## SCircularThrobber::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Images/SThrobber.cpp, строка 236 · function

```
bool SCircularThrobber::ComputeVolatility() const
```

AST · строки 236–239

```
238 Возвращает Super::ComputeVolatility() || Sequence.IsPlaying()
```

<a id="sym-1557191"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 14 · function

```
SLATE_IMPLEMENT_WIDGET(SButton)
```

Границы Ctags · строки 14–64

```
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "BaseBorderForegroundColor", BorderForegroundColorAttribute, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdateForegroundColor(); }))
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ContentPadding", ContentPaddingAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdatePadding(); }))
29 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "NormalPadding", NormalPaddingAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdatePadding(); }))
35 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "PressedPadding", PressedPaddingAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdatePadding(); }))
41 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "AppearPressed", AppearPressedAttribute, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdatePressStateChanged(); }))
47 Вызывает AttributeInitializer.OverrideInvalidationReason("EnabledState", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Layout|EInvalidateWidgetReason::Paint})
48 Вызывает AttributeInitializer.OverrideInvalidationReason("Hovered", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Layout|EInvalidateWidgetReason::Paint})
50 Вызывает AttributeInitializer.OverrideOnValueChanged("EnabledState" , FSlateAttributeDescriptor::ECallbackOverrideType::ExecuteAfterPrevious , FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdateBorderImage(); }))
57 Вызывает AttributeInitializer.OverrideOnValueChanged("Hovered" , FSlateAttributeDescriptor::ECallbackOverrideType::ExecuteAfterPrevious , FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SButton&>(Widget).UpdateBorderImage(); static_cast<SButton&>(Widget).UpdateForegroundColor(); }))
```

<a id="sym-1557192"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0102

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 19 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0102(SWidget& Widget)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Вызывает static_cast<SButton&>(Widget).UpdateForegroundColor()
```

<a id="sym-1557193"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0202

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 25 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0202(SWidget& Widget)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Вызывает static_cast<SButton&>(Widget).UpdatePadding()
```

<a id="sym-1557194"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0302

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 31 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0302(SWidget& Widget)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Вызывает static_cast<SButton&>(Widget).UpdatePadding()
```

<a id="sym-1557195"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0402

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 37 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0402(SWidget& Widget)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Вызывает static_cast<SButton&>(Widget).UpdatePadding()
```

<a id="sym-1557196"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0502

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 43 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0502(SWidget& Widget)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Вызывает static_cast<SButton&>(Widget).UpdatePressStateChanged()
```

<a id="sym-1557197"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0602

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 53 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0602(SWidget& Widget)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Вызывает static_cast<SButton&>(Widget).UpdateBorderImage()
```

<a id="sym-1557198"></a>

## SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0702

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 60 · function

```
SLATE_IMPLEMENT_WIDGET::__anon11b89d8f0702(SWidget& Widget)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — []
61 Вызывает static_cast<SButton&>(Widget).UpdateBorderImage()
62 Вызывает static_cast<SButton&>(Widget).UpdateForegroundColor()
```

<a id="sym-1557199"></a>

## SButton::SButton

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 66 · function

```
SButton::SButton()
```

AST · строки 66–77

```
67 Инициализирует — : BorderForegroundColorAttribute(*this, FSlateColor::UseStyle()) , ContentPaddingAttribute(*this) , NormalPaddingAttribute(*this) , PressedPaddingAttribute(*this) , AppearPressedAttribute(*this)
73 Ветка препроцессора — #if WITH_ACCESSIBILITY
74   Записывает в AccessibleBehavior значение EAccessibleBehavior::Summary
75   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1557200"></a>

## SButton::~SButton

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 79 · prototype

```
SButton::~SButton()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557201"></a>

## SButton::Construct

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 86 · function

```
void SButton::Construct(const FArguments & InArgs)
```

AST · строки 86–169

```
88 Записывает в bIsPressed значение false
89 Записывает в bIsFocusable значение InArgs._IsFocusable
90 Записывает в bAllowDragDrop значение InArgs._AllowDragDrop
92 Вызывает BorderForegroundColorAttribute.Assign(*this, InArgs._ForegroundColor)
94 Записывает в bIsStyleNormalPaddingOverridden значение InArgs._NormalPaddingOverride.IsSet()
95 Если (bIsStyleNormalPaddingOverridden)
97   Вызывает NormalPaddingAttribute.Assign(*this, InArgs._NormalPaddingOverride)
100 Записывает в bIsStylePressedPaddingOverridden значение InArgs._PressedPaddingOverride.IsSet()
101 Если (bIsStylePressedPaddingOverridden)
103   Вызывает PressedPaddingAttribute.Assign(*this, InArgs._PressedPaddingOverride)
106 Записывает в OnClicked значение InArgs._OnClicked
107 Записывает в OnPressed значение InArgs._OnPressed
108 Записывает в OnReleased значение InArgs._OnReleased
109 Записывает в OnHovered значение InArgs._OnHovered
110 Записывает в OnUnhovered значение InArgs._OnUnhovered
111 Записывает в OnReceivedFocus значение InArgs._OnReceivedFocus
112 Записывает в OnLostFocus значение InArgs._OnLostFocus
114 Записывает в OnSlateButtonDragDetected значение InArgs._OnSlateButtonDragDetected
115 Записывает в OnSlateButtonDragEnter значение InArgs._OnSlateButtonDragEnter
116 Записывает в OnSlateButtonDragLeave значение InArgs._OnSlateButtonDragLeave
117 Записывает в OnSlateButtonDragOver значение InArgs._OnSlateButtonDragOver
118 Записывает в OnSlateButtonDrop значение InArgs._OnSlateButtonDrop
120 Записывает в ClickMethod значение InArgs._ClickMethod
121 Записывает в TouchMethod значение InArgs._TouchMethod
122 Записывает в PressMethod значение InArgs._PressMethod
124 Записывает в HoveredSound значение InArgs._HoveredSoundOverride.Get(InArgs._ButtonStyle->HoveredSlateSound)
125 Записывает в PressedSound значение InArgs._PressedSoundOverride.Get(InArgs._ButtonStyle->PressedSlateSound)
126 Записывает в ClickedSound значение InArgs._ClickedSoundOverride.Get(InArgs._ButtonStyle->ClickedSlateSound)
130 Объявляет — struct { TSharedRef<SWidget> operator()( const FArguments& InOpArgs ) const { if ((InOpArgs._Content.Widget == SNullWidget::NullWidget) && (InOpArgs._Text.IsBound() || !InOpArgs._Text.Get().IsEmpty()) ) { return SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Text( InOpArgs._Text ) .TextStyle( InOpArgs._TextStyle ) .TextShapingMethod( InOpArgs._TextShapingMethod ) .TextFlowDirection( InOpArgs._TextFlowDirection ); } else { return InOpArgs._Content.Widget; } } } DetermineContent;
150 Вызывает SBorder::Construct( SBorder::FArguments() .ContentScale(InArgs._ContentScale) .DesiredSizeScale(InArgs._DesiredSizeScale) .BorderBackgroundColor(InArgs._ButtonColorAndOpacity) .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) [ DetermineContent(InArgs) ] )
161 Вызывает SetContentPadding(InArgs._ContentPadding)
162 Вызывает SetButtonStyle(InArgs._ButtonStyle)
165 Если (GetType() == SButtonTypeName)
167   Вызывает SetCanTick(false)
```

<a id="sym-1557202"></a>

## SButton::Construct::__anon11b89d8f0808::operator ()

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 132 · function

```
TSharedRef<SWidget> SButton::Construct::__anon11b89d8f0808::operator ()(const FArguments & InOpArgs) const
```

AST · строки 132–147

```
134 Если ((InOpArgs._Content.Widget == SNullWidget::NullWidget) && (InOpArgs._Text.IsBound() || !InOpArgs._Text.Get().IsEmpty()) )
136   Возвращает SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Text( InOpArgs._Text ) .TextStyle( InOpArgs._TextStyle ) .TextShapingMethod( InOpArgs._TextShapingMethod ) .TextFlowDirection( InOpArgs._TextFlowDirection )
143 Иначе
145   Возвращает InOpArgs._Content.Widget
```

<a id="sym-1557203"></a>

## SButton::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 171 · function

```
int32 SButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 171–193

```
173 Объявляет — bool bEnabled = ShouldBeEnabled(bParentEnabled);
174 Объявляет — bool bShowDisabledEffect = GetShowDisabledEffect();
176 Объявляет — const FSlateBrush* BrushResource = !bShowDisabledEffect && !bEnabled ? &Style->Disabled : GetBorderImage();
178 Объявляет — ESlateDrawEffect DrawEffects = bShowDisabledEffect && !bEnabled ? ESlateDrawEffect::DisabledEffect : ESlateDrawEffect::None;
180 Если (BrushResource && BrushResource->DrawAs != ESlateBrushDrawType::NoDrawType)
182   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BrushResource, DrawEffects, BrushResource->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() * GetBorderBackgroundColor().GetColor(InWidgetStyle) )
192 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled)
```

<a id="sym-1557204"></a>

## SButton::GetCombinedPadding

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 195 · function

```
FMargin SButton::GetCombinedPadding() const
```

AST · строки 195–200

```
197 Возвращает ( IsPressed() ) ? ContentPaddingAttribute.Get() + PressedPaddingAttribute.Get() : ContentPaddingAttribute.Get() + NormalPaddingAttribute.Get()
```

<a id="sym-1557205"></a>

## SButton::UpdatePadding

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 203 · function

```
void SButton::UpdatePadding()
```

AST · строки 203–206

```
205 Вызывает SetPadding(GetCombinedPadding())
```

<a id="sym-1557206"></a>

## SButton::GetShowDisabledEffect

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 208 · function

```
bool SButton::GetShowDisabledEffect() const
```

Результат определяет оператор == для левого операнда Style->Disabled.DrawAs и правого операнда ESlateBrushDrawType::NoDrawType.

AST · строки 208–211

```
210 Возвращает Style->Disabled.DrawAs == ESlateBrushDrawType::NoDrawType
```

<a id="sym-1557207"></a>

## SButton::UpdateShowDisabledEffect

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 214 · function

```
void SButton::UpdateShowDisabledEffect()
```

AST · строки 214–218

```
217 Вызывает SetShowEffectWhenDisabled(GetShowDisabledEffect())
```

<a id="sym-1557208"></a>

## SButton::UpdateBorderImage

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 221 · function

```
void SButton::UpdateBorderImage()
```

AST · строки 221–239

```
223 Если (!GetShowDisabledEffect() && !IsInteractable())
225   Вызывает SetBorderImage(&Style->Disabled)
227 Иначе
227   Если (IsPressed())
229     Вызывает SetBorderImage(&Style->Pressed)
231   Иначе
231     Если (IsHovered())
233       Вызывает SetBorderImage(&Style->Hovered)
235     Иначе
237       Вызывает SetBorderImage(&Style->Normal)
```

<a id="sym-1557209"></a>

## SButton::UpdateForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 242 · function

```
void SButton::UpdateForegroundColor()
```

AST · строки 242–263

```
244 Если (BorderForegroundColorAttribute.Get() == FSlateColor::UseStyle())
246   Если (IsPressed())
248     Вызывает SetForegroundColor(Style->PressedForeground)
250   Иначе
250     Если (IsHovered())
252       Вызывает SetForegroundColor(Style->HoveredForeground)
254     Иначе
256       Вызывает SetForegroundColor(Style->NormalForeground)
259 Иначе
261   Вызывает SetForegroundColor(BorderForegroundColorAttribute.Get())
```

<a id="sym-1557210"></a>

## SButton::UpdateDisabledForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 266 · function

```
void SButton::UpdateDisabledForegroundColor()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557211"></a>

## SButton::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 271 · function

```
bool SButton::SupportsKeyboardFocus() const
```

AST · строки 271–275

```
274 Возвращает bIsFocusable
```

<a id="sym-1557212"></a>

## SButton::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 277 · function

```
void SButton::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 277–283

```
279 Вызывает SBorder::OnFocusLost(InFocusEvent)
281 Вызывает Release()
282 Вызывает OnLostFocus.ExecuteIfBound()
```

<a id="sym-1557213"></a>

## SButton::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 285 · function

```
FReply SButton::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 285–291

```
287 Объявляет — FReply ReturnReply = SBorder::OnFocusReceived(MyGeometry, InFocusEvent);
288 Вызывает OnReceivedFocus.ExecuteIfBound()
290 Возвращает ReturnReply
```

<a id="sym-1557214"></a>

## SButton::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 293 · function

```
FReply SButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 293–320

```
295 Объявляет — FReply Reply = FReply::Unhandled();
296 Если (IsEnabled() && FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
298   Вызывает Press()
300   Если (PressMethod == EButtonPressMethod::ButtonPress)
303     Записывает в Reply значение ExecuteOnClick()
306     Вызывает ensure(Reply.IsEventHandled() == true)
308   Иначе
310     Записывает в Reply значение FReply::Handled()
313 Иначе
315   Записывает в Reply значение SBorder::OnKeyDown(MyGeometry, InKeyEvent)
319 Возвращает Reply
```

<a id="sym-1557215"></a>

## SButton::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 322 · function

```
FReply SButton::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 322–349

```
324 Объявляет — FReply Reply = FReply::Unhandled();
326 Если (IsEnabled() && FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
328   Объявляет — const bool bWasPressed = bIsPressed;
330   Вызывает Release()
333   Если ( PressMethod == EButtonPressMethod::ButtonRelease || ( PressMethod == EButtonPressMethod::DownAndUp && bWasPressed ) )
336     Записывает в Reply значение ExecuteOnClick()
339     Вызывает ensure(Reply.IsEventHandled() == true)
341   Иначе
343     Записывает в Reply значение FReply::Handled()
348 Возвращает Reply
```

<a id="sym-1557216"></a>

## SButton::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 351 · function

```
FReply SButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 351–389

```
353 Объявляет — FReply Reply = FReply::Unhandled();
354 Если (IsEnabled() && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.IsTouchEvent()))
356   Вызывает Press()
357   Записывает в PressedScreenSpacePosition значение MouseEvent.GetScreenSpacePosition()
359   Объявляет — EButtonClickMethod::Type InputClickMethod = GetClickMethodFromInputType(MouseEvent);
361   Если (InputClickMethod == EButtonClickMethod::MouseDown)
364     Записывает в Reply значение ExecuteOnClick()
367     Вызывает ensure(Reply.IsEventHandled() == true)
369   Иначе
369     Если (InputClickMethod == EButtonClickMethod::PreciseClick)
373       Записывает в Reply значение FReply::Handled()
375     Иначе
378       Записывает в Reply значение FReply::Handled().CaptureMouse(AsShared())
380       Если (bAllowDragDrop)
382         Вызывает Reply.DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
388 Возвращает Reply
```

<a id="sym-1557217"></a>

## SButton::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 391 · function

```
FReply SButton::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 391–401

```
393 Объявляет — FReply Reply = SBorder::OnMouseButtonDoubleClick(MyGeometry, MouseEvent);
394 Если (Reply.IsEventHandled())
396   Возвращает Reply
400 Возвращает OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1557218"></a>

## SButton::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 403 · function

```
FReply SButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 403–464

```
405 Объявляет — FReply Reply = FReply::Unhandled();
406 Объявляет — const EButtonClickMethod::Type InputClickMethod = GetClickMethodFromInputType(MouseEvent);
407 Объявляет — const bool bMustBePressed = InputClickMethod == EButtonClickMethod::DownAndUp || InputClickMethod == EButtonClickMethod::PreciseClick;
408 Объявляет — const bool bMeetsPressedRequirements = (!bMustBePressed || (bIsPressed && bMustBePressed));
410 Если (bMeetsPressedRequirements && ( ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.IsTouchEvent())))
412   Вызывает Release()
414   Если ( IsEnabled() )
416     Если ( InputClickMethod == EButtonClickMethod::MouseDown )
422     Иначе
424       Объявляет — bool bEventOverButton = IsHovered();
426       Если ( !bEventOverButton && MouseEvent.IsTouchEvent() )
428         Записывает в bEventOverButton значение MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
431       Если ( bEventOverButton )
434         Объявляет — const bool bTriggerForTouchEvent = InputClickMethod == EButtonClickMethod::PreciseClick;
438         Объявляет — const bool bTriggerForMouseEvent = (InputClickMethod == EButtonClickMethod::MouseUp || HasMouseCapture() );
440         Если ( ( bTriggerForTouchEvent || bTriggerForMouseEvent ) )
442           Записывает в Reply значение ExecuteOnClick()
450   Если ( Reply.IsEventHandled() == false )
452     Записывает в Reply значение FReply::Handled()
458 Если ( Reply.GetMouseCaptor().IsValid() == false && HasMouseCapture() )
460   Вызывает Reply.ReleaseMouseCapture()
463 Возвращает Reply
```

<a id="sym-1557219"></a>

## SButton::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 466 · function

```
FReply SButton::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 466–474

```
468 Если ( IsPressed() && IsPreciseTapOrClick(MouseEvent) && FSlateApplication::Get().HasTraveledFarEnoughToTriggerDrag(MouseEvent, PressedScreenSpacePosition) )
470   Вызывает Release()
473 Возвращает FReply::Unhandled()
```

<a id="sym-1557220"></a>

## SButton::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 476 · function

```
void SButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 476–486

```
478 Объявляет — const bool bWasHovered = IsHovered();
480 Вызывает SBorder::OnMouseEnter( MyGeometry, MouseEvent )
482 Если (!bWasHovered && IsHovered())
484   Вызывает ExecuteHoverStateChanged(true)
```

<a id="sym-1557221"></a>

## SButton::OnDragDetected

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 488 · function

```
FReply SButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 488–499

```
491 Если (OnSlateButtonDragDetected.IsBound())
493   Возвращает OnSlateButtonDragDetected.Execute(MyGeometry, MouseEvent)
495 Иначе
497   Возвращает SBorder::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-1557222"></a>

## SButton::OnDragEnter

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 501 · function

```
void SButton::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 501–508

```
503 Если (OnSlateButtonDragEnter.IsBound())
505   Вызывает OnSlateButtonDragEnter.Execute(MyGeometry, DragDropEvent)
507 Вызывает SBorder::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1557223"></a>

## SButton::OnDragLeave

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 510 · function

```
void SButton::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 510–517

```
512 Если (OnSlateButtonDragLeave.IsBound())
514   Вызывает OnSlateButtonDragLeave.Execute(DragDropEvent)
516 Вызывает SBorder::OnDragLeave(DragDropEvent)
```

<a id="sym-1557224"></a>

## SButton::OnDragOver

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 519 · function

```
FReply SButton::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 519–529

```
521 Если (OnSlateButtonDragOver.IsBound())
523   Возвращает OnSlateButtonDragOver.Execute(MyGeometry, DragDropEvent)
525 Иначе
527   Возвращает SBorder::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1557225"></a>

## SButton::OnDrop

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 531 · function

```
FReply SButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 531–541

```
533 Если (OnSlateButtonDrop.IsBound())
535   Возвращает OnSlateButtonDrop.Execute(MyGeometry, DragDropEvent)
537 Иначе
539   Возвращает SBorder::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-1557226"></a>

## SButton::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 544 · function

```
void SButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 544–562

```
546 Объявляет — const bool bWasHovered = IsHovered();
549 Вызывает SBorder::OnMouseLeave( MouseEvent )
553 Если ( ClickMethod == EButtonClickMethod::MouseDown || IsPreciseTapOrClick(MouseEvent) )
555   Вызывает Release()
558 Если (bWasHovered && !IsHovered())
560   Вызывает ExecuteHoverStateChanged(true)
```

<a id="sym-1557227"></a>

## SButton::OnMouseCaptureLost

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 564 · function

```
void SButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает Release()
```

<a id="sym-1557228"></a>

## SButton::ExecuteOnClick

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 569 · function

```
FReply SButton::ExecuteOnClick()
```

AST · строки 569–585

```
571 Вызывает PlayClickedSound()
572 Если (OnClicked.IsBound())
574   Объявляет — FReply Reply = OnClicked.Execute();
575   Ветка препроцессора — #if WITH_ACCESSIBILITY
577     Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(AsShared(), EAccessibleEvent::Activate))
579   Возвращает Reply
581 Иначе
583   Возвращает FReply::Handled()
```

<a id="sym-1557229"></a>

## SButton::Press

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 587 · function

```
void SButton::Press()
```

AST · строки 587–596

```
589 Если ( !bIsPressed )
591   Записывает в bIsPressed значение true
592   Вызывает PlayPressedSound()
593   Вызывает OnPressed.ExecuteIfBound()
594   Вызывает UpdatePressStateChanged()
```

<a id="sym-1557230"></a>

## SButton::Release

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 598 · function

```
void SButton::Release()
```

AST · строки 598–606

```
600 Если ( bIsPressed )
602   Записывает в bIsPressed значение false
603   Вызывает OnReleased.ExecuteIfBound()
604   Вызывает UpdatePressStateChanged()
```

<a id="sym-1557231"></a>

## SButton::UpdatePressStateChanged

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 608 · function

```
void SButton::UpdatePressStateChanged()
```

AST · строки 608–613

```
610 Вызывает UpdatePadding()
611 Вызывает UpdateBorderImage()
612 Вызывает UpdateForegroundColor()
```

<a id="sym-1557232"></a>

## SButton::IsInteractable

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 615 · function

```
bool SButton::IsInteractable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает IsEnabled()
```

<a id="sym-1557233"></a>

## SButton::GetClickMethodFromInputType

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 620 · function

```
TEnumAsByte<EButtonClickMethod::Type> SButton::GetClickMethodFromInputType(const FPointerEvent & MouseEvent) const
```

AST · строки 620–636

```
622 Если (MouseEvent.IsTouchEvent())
624   Выбор ветви — switch (TouchMethod)
626     Ветка EButtonTouchMethod::Down
627       Возвращает EButtonClickMethod::MouseDown
628     Ветка EButtonTouchMethod::DownAndUp
629       Возвращает EButtonClickMethod::DownAndUp
630     Ветка EButtonTouchMethod::PreciseTap
631       Возвращает EButtonClickMethod::PreciseClick
635 Возвращает ClickMethod
```

<a id="sym-1557234"></a>

## SButton::IsPreciseTapOrClick

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 638 · function

```
bool SButton::IsPreciseTapOrClick(const FPointerEvent & MouseEvent) const
```

AST · строки 638–641

```
640 Возвращает GetClickMethodFromInputType(MouseEvent) == EButtonClickMethod::PreciseClick
```

<a id="sym-1557235"></a>

## SButton::PlayPressedSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 643 · function

```
void SButton::PlayPressedSound() const
```

AST · строки 643–646

```
645 Вызывает FSlateApplication::Get().PlaySound( PressedSound )
```

<a id="sym-1557236"></a>

## SButton::PlayClickedSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 648 · function

```
void SButton::PlayClickedSound() const
```

AST · строки 648–651

```
650 Вызывает FSlateApplication::Get().PlaySound( ClickedSound )
```

<a id="sym-1557237"></a>

## SButton::PlayHoverSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 653 · function

```
void SButton::PlayHoverSound() const
```

AST · строки 653–656

```
655 Вызывает FSlateApplication::Get().PlaySound( HoveredSound )
```

<a id="sym-1557238"></a>

## SButton::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 658 · function

```
FVector2D SButton::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 658–670

```
662 Если (ChildSlot.GetWidget() == SNullWidget::NullWidget)
664   Возвращает FVector2D(GetBorderImage()->ImageSize)
666 Иначе
668   Возвращает SBorder::ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1557239"></a>

## SButton::SetContentPadding

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 672 · function

```
void SButton::SetContentPadding(TAttribute<FMargin> InContentPadding)
```

AST · строки 672–675

```
674 Вызывает ContentPaddingAttribute.Assign(*this, MoveTemp(InContentPadding))
```

<a id="sym-1557240"></a>

## SButton::SetHoveredSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 677 · function

```
void SButton::SetHoveredSound(TOptional<FSlateSound> InHoveredSound)
```

AST · строки 677–680

```
679 Записывает в HoveredSound значение InHoveredSound.Get(Style->HoveredSlateSound)
```

<a id="sym-1557241"></a>

## SButton::SetPressedSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 682 · function

```
void SButton::SetPressedSound(TOptional<FSlateSound> InPressedSound)
```

AST · строки 682–685

```
684 Записывает в PressedSound значение InPressedSound.Get(Style->PressedSlateSound)
```

<a id="sym-1557242"></a>

## SButton::SetClickedSound

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 687 · function

```
void SButton::SetClickedSound(TOptional<FSlateSound> InClickedSound)
```

AST · строки 687–690

```
689 Записывает в ClickedSound значение InClickedSound.Get(Style->ClickedSlateSound)
```

<a id="sym-1557243"></a>

## SButton::SetOnClicked

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 692 · function

```
void SButton::SetOnClicked(FOnClicked InOnClicked)
```

Выполняет присваивание OnClicked из InOnClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 692–695

```
694 Записывает в OnClicked значение InOnClicked
```

<a id="sym-1557244"></a>

## SButton::SetOnHovered

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 697 · function

```
void SButton::SetOnHovered(FSimpleDelegate InOnHovered)
```

Выполняет присваивание OnHovered из InOnHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–700

```
699 Записывает в OnHovered значение InOnHovered
```

<a id="sym-1557245"></a>

## SButton::SetOnUnhovered

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 702 · function

```
void SButton::SetOnUnhovered(FSimpleDelegate InOnUnhovered)
```

Выполняет присваивание OnUnhovered из InOnUnhovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 702–705

```
704 Записывает в OnUnhovered значение InOnUnhovered
```

<a id="sym-1557246"></a>

## SButton::SetOnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 707 · function

```
void SButton::SetOnFocusReceived(FSimpleDelegate InOnFocusReceived)
```

Выполняет присваивание OnReceivedFocus из InOnFocusReceived. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 707–710

```
709 Записывает в OnReceivedFocus значение InOnFocusReceived
```

<a id="sym-1557247"></a>

## SButton::SetOnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 712 · function

```
void SButton::SetOnFocusLost(FSimpleDelegate InOnFocusLost)
```

Выполняет присваивание OnLostFocus из InOnFocusLost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 712–715

```
714 Записывает в OnLostFocus значение InOnFocusLost
```

<a id="sym-1557248"></a>

## SButton::ExecuteHoverStateChanged

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 717 · function

```
void SButton::ExecuteHoverStateChanged(bool bPlaySound)
```

AST · строки 717–731

```
719 Если (IsHovered())
721   Если (bPlaySound)
723     Вызывает PlayHoverSound()
725   Вызывает OnHovered.ExecuteIfBound()
727 Иначе
729   Вызывает OnUnhovered.ExecuteIfBound()
```

<a id="sym-1557249"></a>

## SButton::SetButtonStyle

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 733 · function

```
void SButton::SetButtonStyle(const FButtonStyle * InButtonStyle)
```

AST · строки 733–763

```
735 Если (InButtonStyle == nullptr)
737   Вызывает ensureAlwaysMsgf(false, TEXT("The Style is not valid."))
738   Завершает вызов без значения
742 Записывает в Style значение InButtonStyle
744 Если (!bIsStyleNormalPaddingOverridden)
746   Вызывает NormalPaddingAttribute.Set(*this, Style->NormalPadding)
749 Если (!bIsStylePressedPaddingOverridden)
751   Вызывает PressedPaddingAttribute.Set(*this, Style->PressedPadding)
754 Записывает в HoveredSound значение Style->HoveredSlateSound
755 Записывает в PressedSound значение Style->PressedSlateSound
756 Записывает в ClickedSound значение Style->ClickedSlateSound
758 Вызывает UpdatePadding()
759 Вызывает UpdateShowDisabledEffect()
760 Вызывает UpdateBorderImage()
761 Вызывает UpdateForegroundColor()
762 Вызывает UpdateDisabledForegroundColor()
```

<a id="sym-1557250"></a>

## SButton::SetClickMethod

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 765 · function

```
void SButton::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

Выполняет присваивание ClickMethod из InClickMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–768

```
767 Записывает в ClickMethod значение InClickMethod
```

<a id="sym-1557251"></a>

## SButton::SetTouchMethod

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 770 · function

```
void SButton::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

Выполняет присваивание TouchMethod из InTouchMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–773

```
772 Записывает в TouchMethod значение InTouchMethod
```

<a id="sym-1557252"></a>

## SButton::SetPressMethod

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 775 · function

```
void SButton::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

Выполняет присваивание PressMethod из InPressMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 775–778

```
777 Записывает в PressMethod значение InPressMethod
```

<a id="sym-1557253"></a>

## SButton::SetAllowDragDrop

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 780 · function

```
void SButton::SetAllowDragDrop(bool bInAllowDragDrop)
```

Выполняет присваивание bAllowDragDrop из bInAllowDragDrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 780–783

```
782 Записывает в bAllowDragDrop значение bInAllowDragDrop
```

<a id="sym-1557254"></a>

## SButton::SimulateClick

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 786 · function

```
void SButton::SimulateClick()
```

Передаёт управление ExecuteOnClick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает ExecuteOnClick()
```

<a id="sym-1557255"></a>

## SButton::GetDisabledForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 792 · function

```
FSlateColor SButton::GetDisabledForegroundColor() const
```

AST · строки 792–795

```
794 Возвращает Style->DisabledForeground
```

<a id="sym-1557256"></a>

## SButton::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Input/SButton.cpp, строка 798 · function

```
TSharedRef<FSlateAccessibleWidget> SButton::CreateAccessibleWidget()
```

AST · строки 798–801

```
800 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleButton(SharedThis(this)))
```

<a id="sym-1557257"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 15 · function

```
SLATE_IMPLEMENT_WIDGET(SCheckBox)
```

Границы Ctags · строки 15–21

```
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, PaddingOverrideAttribute, EInvalidateWidgetReason::None)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ForegroundColorOverrideAttribute, EInvalidateWidgetReason::None)
20 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BorderBackgroundColorOverrideAttribute, EInvalidateWidgetReason::None)
```

<a id="sym-1557258"></a>

## SCheckBox::SCheckBox

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 23 · function

```
SCheckBox::SCheckBox()
```

AST · строки 23–32

```
24 Инициализирует — : PaddingOverrideAttribute(*this) , ForegroundColorOverrideAttribute(*this, FSlateColor::UseStyle()) , BorderBackgroundColorOverrideAttribute(*this)
28 Ветка препроцессора — #if WITH_ACCESSIBILITY
29   Записывает в AccessibleBehavior значение EAccessibleBehavior::Summary
30   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1557259"></a>

## SCheckBox::~SCheckBox

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 34 · prototype

```
SCheckBox::~SCheckBox()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557260"></a>

## SCheckBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 41 · function

```
void SCheckBox::Construct(const SCheckBox::FArguments & InArgs)
```

AST · строки 41–89

```
43 Вызывает check(InArgs._Style != nullptr)
44 Записывает в Style значение InArgs._Style
46 Записывает в UncheckedImage значение InArgs._UncheckedImage
47 Записывает в UncheckedHoveredImage значение InArgs._UncheckedHoveredImage
48 Записывает в UncheckedPressedImage значение InArgs._UncheckedPressedImage
50 Записывает в CheckedImage значение InArgs._CheckedImage
51 Записывает в CheckedHoveredImage значение InArgs._CheckedHoveredImage
52 Записывает в CheckedPressedImage значение InArgs._CheckedPressedImage
54 Записывает в UndeterminedImage значение InArgs._UndeterminedImage
55 Записывает в UndeterminedHoveredImage значение InArgs._UndeterminedHoveredImage
56 Записывает в UndeterminedPressedImage значение InArgs._UndeterminedPressedImage
58 Записывает в BackgroundImage значение InArgs._BackgroundImage
59 Записывает в BackgroundHoveredImage значение InArgs._BackgroundHoveredImage
60 Записывает в BackgroundPressedImage значение InArgs._BackgroundPressedImage
62 Вызывает SetPaddingOverride(InArgs._Padding)
63 Вызывает SetForegroundColorOverride(InArgs._ForegroundColor)
64 Вызывает SetBorderBackgroundColorOverride(InArgs._BorderBackgroundColor)
65 Записывает в CheckBoxTypeOverride значение InArgs._Type
67 Записывает в HorizontalAlignment значение InArgs._HAlign
68 Записывает в CheckBoxImageVAlign значение InArgs._CheckBoxImageVAlign
69 Записывает в bCheckBoxContentUsesAutoWidth значение InArgs._CheckBoxContentUsesAutoWidth
71 Записывает в bIsPressed значение false
72 Записывает в bIsFocusable значение InArgs._IsFocusable
74 Вызывает BuildCheckBox(InArgs._Content.Widget)
76 Вызывает SetIsChecked(InArgs._IsChecked)
77 Записывает в OnCheckStateChanged значение InArgs._OnCheckStateChanged
79 Записывает в ClickMethod значение InArgs._ClickMethod
80 Записывает в TouchMethod значение InArgs._TouchMethod
81 Записывает в PressMethod значение InArgs._PressMethod
83 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
85 Вызывает SetHoveredSound(InArgs._HoveredSoundOverride)
86 Вызывает SetCheckedSound(InArgs._CheckedSoundOverride)
87 Вызывает SetUncheckedSound(InArgs._UncheckedSoundOverride)
88 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SCheckBox::GetForegroundColorInternal))
```

<a id="sym-1557261"></a>

## SCheckBox::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 96 · function

```
bool SCheckBox::SupportsKeyboardFocus() const
```

AST · строки 96–100

```
99 Возвращает bIsFocusable
```

<a id="sym-1557262"></a>

## SCheckBox::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 102 · function

```
FReply SCheckBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 102–128

```
104 Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
106   Записывает в bIsPressed значение true
108   Если (PressMethod == EButtonPressMethod::ButtonPress)
110     Вызывает ToggleCheckedState()
112     Объявляет — const ECheckBoxState State = GetCheckedState();
113     Если (State == ECheckBoxState::Checked)
115       Вызывает PlayCheckedSound()
117     Иначе
117       Если (State == ECheckBoxState::Unchecked)
119         Вызывает PlayUncheckedSound()
123   Возвращает FReply::Handled()
126 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1557263"></a>

## SCheckBox::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 130 · function

```
FReply SCheckBox::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 130–156

```
132 Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
134   Объявляет — const bool bWasPressed = bIsPressed;
135   Записывает в bIsPressed значение false
137   Если (PressMethod == EButtonPressMethod::ButtonRelease || (PressMethod == EButtonPressMethod::DownAndUp && bWasPressed))
139     Вызывает ToggleCheckedState()
141     Объявляет — const ECheckBoxState State = GetCheckedState();
142     Если (State == ECheckBoxState::Checked)
144       Вызывает PlayCheckedSound()
146     Иначе
146       Если (State == ECheckBoxState::Unchecked)
148         Вызывает PlayUncheckedSound()
152   Возвращает FReply::Handled()
155 Возвращает FReply::Unhandled()
```

<a id="sym-1557264"></a>

## SCheckBox::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 166 · function

```
FReply SCheckBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 166–214

```
168 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
170   Записывает в bIsPressed значение true
172   Объявляет — EButtonClickMethod::Type InputClickMethod = GetClickMethodFromInputType(MouseEvent);
174   Если (InputClickMethod == EButtonClickMethod::MouseDown )
176     Вызывает ToggleCheckedState()
177     Объявляет — const ECheckBoxState State = GetCheckedState();
178     Если (State == ECheckBoxState::Checked)
180       Вызывает PlayCheckedSound()
182     Иначе
182       Если (State == ECheckBoxState::Unchecked)
184         Вызывает PlayUncheckedSound()
188     Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse)
190   Иначе
193     Возвращает FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), EFocusCause::Mouse)
196 Иначе
196   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnGetMenuContent.IsBound() )
198     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
200     Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, OnGetMenuContent.Execute(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
208     Возвращает FReply::Handled()
210   Иначе
212     Возвращает FReply::Unhandled()
```

<a id="sym-1557265"></a>

## SCheckBox::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 224 · function

```
FReply SCheckBox::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами  MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает OnMouseButtonDown( MyGeometry, MouseEvent )
```

<a id="sym-1557266"></a>

## SCheckBox::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 237 · function

```
FReply SCheckBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 237–280

```
239 Объявляет — const EButtonClickMethod::Type InputClickMethod = GetClickMethodFromInputType(MouseEvent);
240 Объявляет — const bool bMustBePressed = InputClickMethod == EButtonClickMethod::DownAndUp || InputClickMethod == EButtonClickMethod::PreciseClick;
241 Объявляет — const bool bMeetsPressedRequirements = (!bMustBePressed || (bIsPressed && bMustBePressed));
243 Если (bMeetsPressedRequirements && ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.IsTouchEvent())))
245   Записывает в bIsPressed значение false
247   Если (InputClickMethod == EButtonClickMethod::MouseDown )
253   Иначе
255     Объявляет — const bool IsUnderMouse = MyGeometry.IsUnderLocation( MouseEvent.GetScreenSpacePosition() );
256     Если ( IsUnderMouse )
260       Если (InputClickMethod == EButtonClickMethod::MouseUp || HasMouseCapture() )
262         Вызывает ToggleCheckedState()
263         Объявляет — const ECheckBoxState State = GetCheckedState();
264         Если (State == ECheckBoxState::Checked)
266           Вызывает PlayCheckedSound()
268         Иначе
268           Если (State == ECheckBoxState::Unchecked)
270             Вызывает PlayUncheckedSound()
276   Возвращает FReply::Handled().ReleaseMouseCapture()
279 Возвращает FReply::Unhandled()
```

<a id="sym-1557267"></a>

## SCheckBox::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 282 · function

```
void SCheckBox::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 282–286

```
284 Вызывает PlayHoverSound()
285 Вызывает SCompoundWidget::OnMouseEnter( MyGeometry, MouseEvent )
```

<a id="sym-1557268"></a>

## SCheckBox::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 289 · function

```
void SCheckBox::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 289–300

```
292 Вызывает SWidget::OnMouseLeave( MouseEvent )
296 Если ( ClickMethod == EButtonClickMethod::MouseDown || IsPreciseTapOrClick(MouseEvent) )
298   Записывает в bIsPressed значение false
```

<a id="sym-1557269"></a>

## SCheckBox::IsInteractable

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 303 · function

```
bool SCheckBox::IsInteractable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает IsEnabled()
```

<a id="sym-1557270"></a>

## SCheckBox::GetForegroundColorInternal

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 308 · function

```
FSlateColor SCheckBox::GetForegroundColorInternal() const
```

AST · строки 308–329

```
310 Объявляет — FSlateColor UserColor = ForegroundColorOverrideAttribute.Get();
312 Если (UserColor == FSlateColor::UseStyle())
314   Объявляет — ECheckBoxState State = GetCheckedState();
316   Выбор ветви — switch (State)
318     Ветка ECheckBoxState::Unchecked
319       Возвращает bIsPressed ? Style->PressedForeground : IsHovered() ? Style->HoveredForeground : Style->ForegroundColor
320     Ветка ECheckBoxState::Checked
321       Возвращает bIsPressed ? Style->CheckedPressedForeground : IsHovered() ? Style->CheckedHoveredForeground : Style->CheckedForeground
322     Ветка default
323     Ветка ECheckBoxState::Undetermined
324       Возвращает Style->UndeterminedForeground
328 Возвращает UserColor
```

<a id="sym-1557271"></a>

## SCheckBox::OnGetCheckImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 335 · function

```
const FSlateBrush * SCheckBox::OnGetCheckImage() const
```

AST · строки 335–357

```
337 Объявляет — ECheckBoxState State = GetCheckedState();
339 Объявляет — const FSlateBrush* ImageToUse;
340 Выбор ветви — switch( State )
342   Ветка ECheckBoxState::Unchecked
343     Записывает в ImageToUse значение IsPressed() ? GetUncheckedPressedImage() : ( IsHovered() ? GetUncheckedHoveredImage() : GetUncheckedImage() )
344     Выходит из ближайшего цикла или switch — break;
346   Ветка ECheckBoxState::Checked
347     Записывает в ImageToUse значение IsPressed() ? GetCheckedPressedImage() : ( IsHovered() ? GetCheckedHoveredImage() : GetCheckedImage() )
348     Выходит из ближайшего цикла или switch — break;
350   Ветка default
351   Ветка ECheckBoxState::Undetermined
352     Записывает в ImageToUse значение IsPressed() ? GetUndeterminedPressedImage() : ( IsHovered() ? GetUndeterminedHoveredImage() : GetUndeterminedImage() )
353     Выходит из ближайшего цикла или switch — break;
356 Возвращает ImageToUse
```

<a id="sym-1557272"></a>

## SCheckBox::OnGetBackgroundImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 359 · function

```
const FSlateBrush * SCheckBox::OnGetBackgroundImage() const
```

AST · строки 359–362

```
361 Возвращает IsPressed() ? GetBackgroundPressedImage() : ( IsHovered() ? GetBackgroundHoveredImage() : GetBackgroundImage() )
```

<a id="sym-1557273"></a>

## SCheckBox::GetCheckedState

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 365 · function

```
ECheckBoxState SCheckBox::GetCheckedState() const
```

Возвращает результат IsCheckboxChecked.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает IsCheckboxChecked.Get()
```

<a id="sym-1557274"></a>

## SCheckBox::ToggleCheckedState

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 373 · function

```
void SCheckBox::ToggleCheckedState()
```

AST · строки 373–411

```
375 Объявляет — const ECheckBoxState State = GetCheckedState();
378 Если ( State == ECheckBoxState::Checked || State == ECheckBoxState::Undetermined )
380   Если ( !IsCheckboxChecked.IsBound() )
383     Вызывает SetIsChecked( ECheckBoxState::Unchecked )
387   Вызывает OnCheckStateChanged.ExecuteIfBound( ECheckBoxState::Unchecked )
389 Иначе
389   Если ( State == ECheckBoxState::Unchecked )
391     Если ( !IsCheckboxChecked.IsBound() )
394       Вызывает SetIsChecked( ECheckBoxState::Checked )
398     Вызывает OnCheckStateChanged.ExecuteIfBound( ECheckBoxState::Checked )
401 Ветка препроцессора — #if WITH_ACCESSIBILITY
403   Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->OnWidgetEventRaised( FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs( AsShared(), EAccessibleEvent::Activate, State == ECheckBoxState::Checked, IsChecked() ))
```

<a id="sym-1557275"></a>

## SCheckBox::SetIsChecked

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 413 · function

```
void SCheckBox::SetIsChecked(TAttribute<ECheckBoxState> InIsChecked)
```

AST · строки 413–416

```
415 Записывает в IsCheckboxChecked значение MoveTemp(InIsChecked)
```

<a id="sym-1557276"></a>

## SCheckBox::GetClickMethodFromInputType

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 418 · function

```
TEnumAsByte<EButtonClickMethod::Type> SCheckBox::GetClickMethodFromInputType(const FPointerEvent & MouseEvent) const
```

AST · строки 418–434

```
420 Если (MouseEvent.IsTouchEvent())
422   Выбор ветви — switch (TouchMethod)
424     Ветка EButtonTouchMethod::Down
425       Возвращает EButtonClickMethod::MouseDown
426     Ветка EButtonTouchMethod::DownAndUp
427       Возвращает EButtonClickMethod::DownAndUp
428     Ветка EButtonTouchMethod::PreciseTap
429       Возвращает EButtonClickMethod::PreciseClick
433 Возвращает ClickMethod
```

<a id="sym-1557277"></a>

## SCheckBox::IsPreciseTapOrClick

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 436 · function

```
bool SCheckBox::IsPreciseTapOrClick(const FPointerEvent & MouseEvent) const
```

AST · строки 436–439

```
438 Возвращает GetClickMethodFromInputType(MouseEvent) == EButtonClickMethod::PreciseClick
```

<a id="sym-1557278"></a>

## SCheckBox::PlayCheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 441 · function

```
void SCheckBox::PlayCheckedSound() const
```

AST · строки 441–444

```
443 Вызывает FSlateApplication::Get().PlaySound( GetCheckedSound() )
```

<a id="sym-1557279"></a>

## SCheckBox::PlayUncheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 446 · function

```
void SCheckBox::PlayUncheckedSound() const
```

AST · строки 446–449

```
448 Вызывает FSlateApplication::Get().PlaySound( GetUncheckedSound() )
```

<a id="sym-1557280"></a>

## SCheckBox::PlayHoverSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 451 · function

```
void SCheckBox::PlayHoverSound() const
```

AST · строки 451–454

```
453 Вызывает FSlateApplication::Get().PlaySound( GetHoveredSound() )
```

<a id="sym-1557281"></a>

## SCheckBox::SetContent

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 456 · function

```
void SCheckBox::SetContent(const TSharedRef<SWidget> & InContent)
```

Передаёт управление ContentContainer->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает ContentContainer->SetContent(InContent)
```

<a id="sym-1557282"></a>

## SCheckBox::SetStyle

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 461 · function

```
void SCheckBox::SetStyle(const FCheckBoxStyle * InStyle)
```

AST · строки 461–474

```
463 Записывает в Style значение InStyle
465 Если (Style == nullptr)
467   Объявляет — FArguments Defaults;
468   Записывает в Style значение Defaults._Style
471 Вызывает check(Style)
473 Вызывает BuildCheckBox(ContentContainer->GetContent())
```

<a id="sym-1557283"></a>

## SCheckBox::SetUncheckedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 476 · function

```
void SCheckBox::SetUncheckedImage(const FSlateBrush * Brush)
```

Выполняет присваивание UncheckedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 476–479

```
478 Записывает в UncheckedImage значение Brush
```

<a id="sym-1557284"></a>

## SCheckBox::SetUncheckedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 481 · function

```
void SCheckBox::SetUncheckedHoveredImage(const FSlateBrush * Brush)
```

Выполняет присваивание UncheckedHoveredImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 481–484

```
483 Записывает в UncheckedHoveredImage значение Brush
```

<a id="sym-1557285"></a>

## SCheckBox::SetUncheckedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 486 · function

```
void SCheckBox::SetUncheckedPressedImage(const FSlateBrush * Brush)
```

Выполняет присваивание UncheckedPressedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 486–489

```
488 Записывает в UncheckedPressedImage значение Brush
```

<a id="sym-1557286"></a>

## SCheckBox::SetCheckedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 491 · function

```
void SCheckBox::SetCheckedImage(const FSlateBrush * Brush)
```

Выполняет присваивание CheckedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в CheckedImage значение Brush
```

<a id="sym-1557287"></a>

## SCheckBox::SetCheckedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 496 · function

```
void SCheckBox::SetCheckedHoveredImage(const FSlateBrush * Brush)
```

Выполняет присваивание CheckedHoveredImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в CheckedHoveredImage значение Brush
```

<a id="sym-1557288"></a>

## SCheckBox::SetCheckedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 501 · function

```
void SCheckBox::SetCheckedPressedImage(const FSlateBrush * Brush)
```

Выполняет присваивание CheckedPressedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 501–504

```
503 Записывает в CheckedPressedImage значение Brush
```

<a id="sym-1557289"></a>

## SCheckBox::SetUndeterminedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 506 · function

```
void SCheckBox::SetUndeterminedImage(const FSlateBrush * Brush)
```

Выполняет присваивание UndeterminedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 506–509

```
508 Записывает в UndeterminedImage значение Brush
```

<a id="sym-1557290"></a>

## SCheckBox::SetUndeterminedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 511 · function

```
void SCheckBox::SetUndeterminedHoveredImage(const FSlateBrush * Brush)
```

Выполняет присваивание UndeterminedHoveredImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–514

```
513 Записывает в UndeterminedHoveredImage значение Brush
```

<a id="sym-1557291"></a>

## SCheckBox::SetUndeterminedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 516 · function

```
void SCheckBox::SetUndeterminedPressedImage(const FSlateBrush * Brush)
```

Выполняет присваивание UndeterminedPressedImage из Brush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–519

```
518 Записывает в UndeterminedPressedImage значение Brush
```

<a id="sym-1557292"></a>

## SCheckBox::BuildCheckBox

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 521 · function

```
void SCheckBox::BuildCheckBox(TSharedRef<SWidget> InContent)
```

AST · строки 521–589

```
523 Если (ContentContainer.IsValid())
525   Вызывает ContentContainer->SetContent(SNullWidget::NullWidget)
528 Объявляет — ESlateCheckBoxType::Type CheckBoxType = OnGetCheckBoxType();
530 Если (CheckBoxType == ESlateCheckBoxType::CheckBox)
533   Объявляет — SHorizontalBox::FSlot* ContentSlot;
534   Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(CheckBoxImageVAlign) .HAlign(HAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(this, &SCheckBox::OnGetBackgroundImage) ] +SOverlay::Slot() [ SNew(SImage) .Image(this, &SCheckBox::OnGetCheckImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(TAttribute<FMargin>(this, &SCheckBox::OnGetPadding)) .VAlign(VAlign_Center) .Expose(ContentSlot) [ SAssignNew(ContentContainer, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(0.0f) [ MoveTemp(InContent) ] ] ]
569   Если (bCheckBoxContentUsesAutoWidth)
571     Вызывает ContentSlot->SetAutoWidth()
574 Иначе
574   Если (ensure(CheckBoxType == ESlateCheckBoxType::ToggleButton))
577     Операция — this->ChildSlot [ SAssignNew(ContentContainer, SBorder) .BorderImage(this, &SCheckBox::OnGetCheckImage) .Padding(this, &SCheckBox::OnGetPadding) .BorderBackgroundColor(this, &SCheckBox::OnGetBorderBackgroundColor) .HAlign(HorizontalAlignment) [ MoveTemp(InContent) ] ]
```

<a id="sym-1557293"></a>

## SCheckBox::OnGetPadding

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 592 · function

```
FMargin SCheckBox::OnGetPadding() const
```

AST · строки 592–595

```
594 Возвращает bIsPaddingAttrSet ? PaddingOverrideAttribute.Get() : Style->Padding
```

<a id="sym-1557294"></a>

## SCheckBox::OnGetBorderBackgroundColor

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 597 · function

```
FSlateColor SCheckBox::OnGetBorderBackgroundColor() const
```

AST · строки 597–600

```
599 Возвращает bIsBorderBackgroundColorOverrideAttrSet ? BorderBackgroundColorOverrideAttribute.Get() : Style->BorderBackgroundColor
```

<a id="sym-1557295"></a>

## SCheckBox::OnGetCheckBoxType

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 602 · function

```
ESlateCheckBoxType::Type SCheckBox::OnGetCheckBoxType() const
```

AST · строки 602–605

```
604 Возвращает CheckBoxTypeOverride.IsSet() ? CheckBoxTypeOverride.GetValue() : Style->CheckBoxType.GetValue()
```

<a id="sym-1557296"></a>

## SCheckBox::GetUncheckedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 607 · function

```
const FSlateBrush * SCheckBox::GetUncheckedImage() const
```

AST · строки 607–610

```
609 Возвращает UncheckedImage ? UncheckedImage : &Style->UncheckedImage
```

<a id="sym-1557297"></a>

## SCheckBox::GetUncheckedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 612 · function

```
const FSlateBrush * SCheckBox::GetUncheckedHoveredImage() const
```

AST · строки 612–615

```
614 Возвращает UncheckedHoveredImage ? UncheckedHoveredImage : &Style->UncheckedHoveredImage
```

<a id="sym-1557298"></a>

## SCheckBox::GetUncheckedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 617 · function

```
const FSlateBrush * SCheckBox::GetUncheckedPressedImage() const
```

AST · строки 617–620

```
619 Возвращает UncheckedPressedImage ? UncheckedPressedImage : &Style->UncheckedPressedImage
```

<a id="sym-1557299"></a>

## SCheckBox::GetCheckedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 622 · function

```
const FSlateBrush * SCheckBox::GetCheckedImage() const
```

AST · строки 622–625

```
624 Возвращает CheckedImage ? CheckedImage : &Style->CheckedImage
```

<a id="sym-1557300"></a>

## SCheckBox::GetCheckedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 627 · function

```
const FSlateBrush * SCheckBox::GetCheckedHoveredImage() const
```

AST · строки 627–630

```
629 Возвращает CheckedHoveredImage ? CheckedHoveredImage : &Style->CheckedHoveredImage
```

<a id="sym-1557301"></a>

## SCheckBox::GetCheckedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 632 · function

```
const FSlateBrush * SCheckBox::GetCheckedPressedImage() const
```

AST · строки 632–635

```
634 Возвращает CheckedPressedImage ? CheckedPressedImage : &Style->CheckedPressedImage
```

<a id="sym-1557302"></a>

## SCheckBox::GetUndeterminedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 637 · function

```
const FSlateBrush * SCheckBox::GetUndeterminedImage() const
```

AST · строки 637–640

```
639 Возвращает UndeterminedImage ? UndeterminedImage : &Style->UndeterminedImage
```

<a id="sym-1557303"></a>

## SCheckBox::GetUndeterminedHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 642 · function

```
const FSlateBrush * SCheckBox::GetUndeterminedHoveredImage() const
```

AST · строки 642–645

```
644 Возвращает UndeterminedHoveredImage ? UndeterminedHoveredImage : &Style->UndeterminedHoveredImage
```

<a id="sym-1557304"></a>

## SCheckBox::GetUndeterminedPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 647 · function

```
const FSlateBrush * SCheckBox::GetUndeterminedPressedImage() const
```

AST · строки 647–650

```
649 Возвращает UndeterminedPressedImage ? UndeterminedPressedImage : &Style->UndeterminedPressedImage
```

<a id="sym-1557305"></a>

## SCheckBox::GetBackgroundImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 652 · function

```
const FSlateBrush * SCheckBox::GetBackgroundImage() const
```

AST · строки 652–655

```
654 Возвращает BackgroundImage ? BackgroundImage : &Style->BackgroundImage
```

<a id="sym-1557306"></a>

## SCheckBox::GetBackgroundHoveredImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 657 · function

```
const FSlateBrush * SCheckBox::GetBackgroundHoveredImage() const
```

AST · строки 657–660

```
659 Возвращает BackgroundHoveredImage ? BackgroundHoveredImage : &Style->BackgroundHoveredImage
```

<a id="sym-1557307"></a>

## SCheckBox::GetBackgroundPressedImage

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 662 · function

```
const FSlateBrush * SCheckBox::GetBackgroundPressedImage() const
```

AST · строки 662–665

```
664 Возвращает BackgroundPressedImage ? BackgroundPressedImage : &Style->BackgroundPressedImage
```

<a id="sym-1557308"></a>

## SCheckBox::SetPaddingOverride

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 667 · function

```
void SCheckBox::SetPaddingOverride(TAttribute<FMargin> InPaddingOverride)
```

AST · строки 667–671

```
669 Записывает в bIsPaddingAttrSet значение InPaddingOverride.IsSet()
670 Вызывает PaddingOverrideAttribute.Assign(*this, MoveTemp(InPaddingOverride))
```

<a id="sym-1557309"></a>

## SCheckBox::SetForegroundColorOverride

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 673 · function

```
void SCheckBox::SetForegroundColorOverride(TAttribute<FSlateColor> InForegroundColorOverride)
```

AST · строки 673–676

```
675 Вызывает ForegroundColorOverrideAttribute.Assign(*this, MoveTemp(InForegroundColorOverride))
```

<a id="sym-1557310"></a>

## SCheckBox::SetBorderBackgroundColorOverride

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 678 · function

```
void SCheckBox::SetBorderBackgroundColorOverride(TAttribute<FSlateColor> InBorderBackgroundColorOverride)
```

AST · строки 678–682

```
680 Записывает в bIsBorderBackgroundColorOverrideAttrSet значение InBorderBackgroundColorOverride.IsSet()
681 Вызывает BorderBackgroundColorOverrideAttribute.Assign(*this, MoveTemp(InBorderBackgroundColorOverride))
```

<a id="sym-1557311"></a>

## SCheckBox::SetHoveredSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 684 · function

```
void SCheckBox::SetHoveredSound(TOptional<FSlateSound> InHoveredSound)
```

AST · строки 684–687

```
686 Записывает в HoveredSoundOverride значение MoveTemp(InHoveredSound)
```

<a id="sym-1557312"></a>

## SCheckBox::GetHoveredSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 689 · function

```
FSlateSound SCheckBox::GetHoveredSound() const
```

Возвращает результат HoveredSoundOverride.Get с аргументами Style->HoveredSlateSound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает HoveredSoundOverride.Get(Style->HoveredSlateSound)
```

<a id="sym-1557313"></a>

## SCheckBox::SetCheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 694 · function

```
void SCheckBox::SetCheckedSound(TOptional<FSlateSound> InCheckedSound)
```

AST · строки 694–697

```
696 Записывает в CheckedSoundOverride значение MoveTemp(InCheckedSound)
```

<a id="sym-1557314"></a>

## SCheckBox::GetCheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 699 · function

```
FSlateSound SCheckBox::GetCheckedSound() const
```

Возвращает результат CheckedSoundOverride.Get с аргументами Style->CheckedSlateSound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает CheckedSoundOverride.Get(Style->CheckedSlateSound)
```

<a id="sym-1557315"></a>

## SCheckBox::SetUncheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 704 · function

```
void SCheckBox::SetUncheckedSound(TOptional<FSlateSound> InUncheckedSound)
```

AST · строки 704–707

```
706 Записывает в UncheckedSoundOverride значение MoveTemp(InUncheckedSound)
```

<a id="sym-1557316"></a>

## SCheckBox::GetUncheckedSound

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 709 · function

```
FSlateSound SCheckBox::GetUncheckedSound() const
```

Возвращает результат UncheckedSoundOverride.Get с аргументами Style->UncheckedSlateSound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает UncheckedSoundOverride.Get(Style->UncheckedSlateSound)
```

<a id="sym-1557317"></a>

## SCheckBox::SetClickMethod

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 714 · function

```
void SCheckBox::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

Выполняет присваивание ClickMethod из InClickMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 714–717

```
716 Записывает в ClickMethod значение InClickMethod
```

<a id="sym-1557318"></a>

## SCheckBox::SetTouchMethod

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 719 · function

```
void SCheckBox::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

Выполняет присваивание TouchMethod из InTouchMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 719–722

```
721 Записывает в TouchMethod значение InTouchMethod
```

<a id="sym-1557319"></a>

## SCheckBox::SetPressMethod

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 724 · function

```
void SCheckBox::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

Выполняет присваивание PressMethod из InPressMethod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 724–727

```
726 Записывает в PressMethod значение InPressMethod
```

<a id="sym-1557320"></a>

## SCheckBox::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Input/SCheckBox.cpp, строка 730 · function

```
TSharedRef<FSlateAccessibleWidget> SCheckBox::CreateAccessibleWidget()
```

AST · строки 730–733

```
732 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleCheckBox(SharedThis(this)))
```

<a id="sym-1557321"></a>

## SComboButton::Construct

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 10 · function

```
void SComboButton::Construct(const FArguments & InArgs)
```

AST · строки 10–126

```
12 Вызывает check(InArgs._ComboButtonStyle)
13 Записывает в Style значение InArgs._ComboButtonStyle
15 Объявляет — const FButtonStyle* const OurButtonStyle = InArgs._ButtonStyle ? InArgs._ButtonStyle : &InArgs._ComboButtonStyle->ButtonStyle;
17 Записывает в MenuBorderBrush значение &InArgs._ComboButtonStyle->MenuBorderBrush
18 Записывает в MenuBorderPadding значение InArgs._ComboButtonStyle->MenuBorderPadding
20 Записывает в OnComboBoxOpened значение InArgs._OnComboBoxOpened
21 Записывает в ContentWidgetPtr значение InArgs._MenuContent.Widget
22 Записывает в bIsFocusable значение InArgs._IsFocusable
24 Объявляет — const bool bHasDownArrowShadow = !InArgs._ComboButtonStyle->ShadowOffset.IsZero();
26 Объявляет — const FMargin DownArrowMargin = [&InArgs] { if (InArgs._HasDownArrow) { if (InArgs._ButtonContent.Widget == SNullWidget::NullWidget) { // If there is no button content, the down arrow sits alone. // Consistent left/right padding makes it the most visually pleasing. FMargin Result = InArgs._ComboButtonStyle->DownArrowPadding; const float SidePadding = FMath::Min(Result.Left, Result.Right); Result.Right = SidePadding; Result.Left = SidePadding; return Result; } return InArgs._ComboButtonStyle->DownArrowPadding; } return FMargin(0); }();
45 Вызывает SMenuAnchor::Construct( SMenuAnchor::FArguments() .Placement(InArgs._MenuPlacement) .Method(InArgs._Method) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .OnGetMenuContent(InArgs._OnGetMenuContent) .IsCollapsedByParent(InArgs._CollapseMenuOnParentFocus) [ SAssignNew(ButtonPtr, SButton ) .ButtonStyle( OurButtonStyle ) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked( this, &SComboButton::OnButtonClicked ) .ToolTipText( this, &SComboButton::GetFilteredToolTipText, InArgs._ToolTipText) .ContentPadding( InArgs._ContentPadding.IsSet() ? InArgs._ContentPadding : InArgs._ComboButtonStyle->ContentPadding ) .ForegroundColor( InArgs._ForegroundColor ) .ButtonColorAndOpacity( InArgs._ButtonColorAndOpacity ) .IsFocusable( InArgs._IsFocusable ) // We set the button to not be accessible as there are issues interacting with the menus that pop up e.g in SComboBox .AccessibleParams(FAccessibleWidgetData(EAccessibleBehavior::NotAccessible, EAccessibleBehavior::NotAccessible, false)) [ // Button and down arrow on the right // +-------------------+---+ // | Button Content | v | // +-------------------+---+ SAssignNew( HBox, SHorizontalBox ) + SHorizontalBox::Slot() .Expose( ButtonContentSlot ) .FillWidth( 1 ) .HAlign( InArgs._HAlign ) .VAlign( InArgs._VAlign ) [ InArgs._ButtonContent.Widget ] +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Right ) .VAlign(InArgs._HasDownArrow ? (EVerticalAlignment) InArgs._ComboButtonStyle->DownArrowAlign : VAlign_Center) .Padding(DownArrowMargin) [ SNew(SOverlay) // drop shadow + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(InArgs._ComboButtonStyle->ShadowOffset.X, InArgs._ComboButtonStyle->ShadowOffset.Y, 0, 0)) [ SAssignNew(ShadowImage, SImage) .Visibility( InArgs._HasDownArrow && bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &InArgs._ComboButtonStyle->DownArrowImage ) .ColorAndOpacity( InArgs._ComboButtonStyle->ShadowColorAndOpacity ) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SAssignNew(ForegroundArrowImage,SImage) .Visibility( InArgs._HasDownArrow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &InArgs._ComboButtonStyle->DownArrowImage ) // Inherit tinting from parent .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ] )
110 Вызывает EnableToolTipForceField(true)
111 Вызывает SetToolTipForceFieldExpansion(TAttribute<TOptional<FSlateRect>>::CreateSPLambda(this, [this]()->TOptional<FSlateRect> { if (IsOpen() && MenuContent.IsValid()) { return MenuContent->GetCachedGeometry().GetLayoutBoundingRect(); } return {}; }) )
125 Вызывает SetMenuContent( InArgs._MenuContent.Widget )
```

<a id="sym-1557322"></a>

## SComboButton::Construct::__anon95cb775f0102

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 27 · function

```
SComboButton::Construct::__anon95cb775f0102
```

Лямбда AST · строки 27–43

```
26 Захват лямбды — [&InArgs]
28 Если (InArgs._HasDownArrow)
30   Если (InArgs._ButtonContent.Widget == SNullWidget::NullWidget)
34     Объявляет — FMargin Result = InArgs._ComboButtonStyle->DownArrowPadding;
35     Объявляет — const float SidePadding = FMath::Min(Result.Left, Result.Right);
36     Записывает в Result.Right значение SidePadding
37     Записывает в Result.Left значение SidePadding
38     Возвращает Result
40   Возвращает InArgs._ComboButtonStyle->DownArrowPadding
42 Возвращает FMargin(0)
```

<a id="sym-1557323"></a>

## SComboButton::Construct::__anon95cb775f0202

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 112 · function

```
TOptional<FSlateRect> SComboButton::Construct::__anon95cb775f0202()
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [this]
113 Если (IsOpen() && MenuContent.IsValid())
115   Возвращает MenuContent->GetCachedGeometry().GetLayoutBoundingRect()
118 Возвращает {}
```

<a id="sym-1557324"></a>

## SComboButton::GetFilteredToolTipText

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 128 · function

```
FText SComboButton::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

AST · строки 128–136

```
130 Если (IsOpen())
132   Возвращает FText::GetEmpty()
135 Возвращает ToolTipText.Get()
```

<a id="sym-1557325"></a>

## SComboButton::OnButtonClicked

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 138 · function

```
FReply SComboButton::OnButtonClicked()
```

AST · строки 138–193

```
144 Вызывает SetIsOpen( ShouldOpenDueToClick(), false )
147 Если ( IsOpen() && OnComboBoxOpened.IsBound() )
149   Вызывает OnComboBoxOpened.Execute()
153 Объявляет — FReply ButtonClickedReply = FReply::Handled();
156 Если (!IsOpen())
158   Возвращает ButtonClickedReply
161 Объявляет — TSharedPtr<SWidget> WidgetToFocus = WidgetToFocusPtr.Pin();
163 Если (bIsFocusable)
165   Если (!WidgetToFocus.IsValid())
168     Если (WrappedContent.IsValid() && WrappedContent->GetChildren()->Num() == 1)
170       Записывает в WidgetToFocus значение WrappedContent->GetChildren()->GetChildAt(0)
174   Если (!WidgetToFocus.IsValid())
177     Записывает в WidgetToFocus значение MenuContent
180   Если (!WidgetToFocus.IsValid())
183     Записывает в WidgetToFocus значение ContentWidgetPtr.Pin()
187 Если (WidgetToFocus.IsValid())
189   Вызывает ButtonClickedReply.SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly)
192 Возвращает ButtonClickedReply
```

<a id="sym-1557326"></a>

## SComboButton::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 195 · function

```
FReply SComboButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 195–205

```
197 Объявляет — FReply Reply = FReply::Unhandled();
198 Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
201   Записывает в Reply значение OnButtonClicked()
204 Возвращает Reply
```

<a id="sym-1557327"></a>

## SComboButton::SetMenuContent

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 207 · function

```
void SComboButton::SetMenuContent(TSharedRef<SWidget> InContent)
```

AST · строки 207–216

```
209 Записывает в WrappedContent значение MenuContent = SNew(SBorder) .BorderImage(MenuBorderBrush) .Padding(MenuBorderPadding) [ InContent ]
```

<a id="sym-1557328"></a>

## SComboButton::SetOnGetMenuContent

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 218 · function

```
void SComboButton::SetOnGetMenuContent(FOnGetContent InOnGetMenuContent)
```

Выполняет присваивание OnGetMenuContent из InOnGetMenuContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в OnGetMenuContent значение InOnGetMenuContent
```

<a id="sym-1557329"></a>

## SComboButton::SetButtonContentPadding

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 223 · function

```
void SComboButton::SetButtonContentPadding(FMargin InPadding)
```

AST · строки 223–227

```
225 Вызывает check(ButtonPtr)
226 Вызывает ButtonPtr->SetContentPadding(InPadding)
```

<a id="sym-1557330"></a>

## SComboButton::SetHasDownArrow

Source/Runtime/Slate/Private/Widgets/Input/SComboButton.cpp, строка 229 · function

```
void SComboButton::SetHasDownArrow(bool InHasArrowDown)
```

AST · строки 229–241

```
231 Объявляет — const bool bHasDownArrowShadow = !Style->ShadowOffset.IsZero();
233 Вызывает check(HBox && HBox->NumSlots() >= 2)
234 Вызывает HBox->GetSlot(1).SetVerticalAlignment(InHasArrowDown ? (EVerticalAlignment)Style->DownArrowAlign : VAlign_Center)
235 Вызывает HBox->GetSlot(1).SetPadding(InHasArrowDown ? Style->DownArrowPadding : FMargin(0))
237 Вызывает check(ForegroundArrowImage)
238 Вызывает ForegroundArrowImage->SetVisibility(InHasArrowDown ? EVisibility::Visible : EVisibility::Collapsed)
239 Вызывает check(ShadowImage)
240 Вызывает ShadowImage->SetVisibility(InHasArrowDown && bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-1557331"></a>

## SEditableLabel::Construct

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SEditableLabel::Construct(const FArguments & InArgs)
```

AST · строки 16–62

```
18 Записывает в CanEditAttribute значение InArgs._CanEdit
19 Записывает в OnTextChanged значение InArgs._OnTextChanged
20 Записывает в TextAttribute значение InArgs._Text
22 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(TextBlock, STextBlock) .ColorAndOpacity(InArgs._ColorAndOpacity) .Font(InArgs._Font) .HighlightColor(InArgs._HighlightColor) .HighlightShape(InArgs._HighlightShape) .HighlightText(InArgs._HighlightText) .MinDesiredWidth(InArgs._MinDesiredWidth) .ShadowColorAndOpacity(InArgs._ShadowColorAndOpacity) .ShadowOffset(InArgs._ShadowOffset) .TextStyle(InArgs._TextStyle) .Text(InArgs._Text) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(EditableText, SEditableText) .ClearKeyboardFocusOnCommit(true) .ColorAndOpacity(InArgs._ColorAndOpacity) .Font(InArgs._Font) .MinDesiredWidth(InArgs._MinDesiredWidth) .OnTextCommitted(this, &SEditableLabel::HandleEditableTextTextCommitted) .RevertTextOnEscape(true) .SelectAllTextOnCommit(false) .SelectAllTextWhenFocused(true) .Style(InArgs._EditableTextStyle) .Text(InArgs._Text) .VirtualKeyboardType(EKeyboardType::Keyboard_Number) .Visibility(EVisibility::Collapsed) ] ]
```

<a id="sym-1557332"></a>

## SEditableLabel::EnterTextMode

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 65 · function

```
void SEditableLabel::EnterTextMode()
```

AST · строки 65–75

```
67 Если (!CanEditAttribute.Get())
69   Завершает вызов без значения
72 Вызывает TextBlock->SetVisibility(EVisibility::Collapsed)
73 Вызывает EditableText->SetVisibility(EVisibility::Visible)
74 Вызывает FSlateApplication::Get().SetAllUserFocus(EditableText)
```

<a id="sym-1557333"></a>

## SEditableLabel::ExitTextMode

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 78 · function

```
void SEditableLabel::ExitTextMode()
```

AST · строки 78–83

```
80 Вызывает TextBlock->SetVisibility(EVisibility::Visible)
81 Вызывает EditableText->SetVisibility(EVisibility::Collapsed)
82 Вызывает FSlateApplication::Get().SetAllUserFocus(AsShared())
```

<a id="sym-1557334"></a>

## SEditableLabel::HasKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 89 · function

```
bool SEditableLabel::HasKeyboardFocus() const
```

AST · строки 89–94

```
92 Возвращает SCompoundWidget::HasKeyboardFocus() || (EditableText.IsValid() && EditableText->HasKeyboardFocus())
```

<a id="sym-1557335"></a>

## SEditableLabel::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 97 · function

```
FReply SEditableLabel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 97–114

```
99 Объявляет — const FKey Key = InKeyEvent.GetKey();
101 Если (Key == EKeys::Escape)
103   Вызывает ExitTextMode()
104   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Navigation)
107 Если ((Key == EKeys::F2) && CanEditAttribute.Get())
109   Вызывает EnterTextMode()
110   Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::Navigation)
113 Возвращает FReply::Unhandled()
```

<a id="sym-1557336"></a>

## SEditableLabel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 117 · function

```
FReply SEditableLabel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 117–125

```
119 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
121   Возвращает HandleTextBlockDoubleClicked()
124 Возвращает FReply::Unhandled()
```

<a id="sym-1557337"></a>

## SEditableLabel::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 127 · function

```
bool SEditableLabel::SupportsKeyboardFocus() const
```

Возвращает результат CanEditAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает CanEditAttribute.Get()
```

<a id="sym-1557338"></a>

## SEditableLabel::HandleEditableTextTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 136 · function

```
void SEditableLabel::HandleEditableTextTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 136–140

```
138 Вызывает ExitTextMode()
139 Вызывает OnTextChanged.ExecuteIfBound(NewText)
```

<a id="sym-1557339"></a>

## SEditableLabel::HandleTextBlockDoubleClicked

Source/Runtime/Slate/Private/Widgets/Input/SEditableLabel.cpp, строка 143 · function

```
FReply SEditableLabel::HandleTextBlockDoubleClicked()
```

AST · строки 143–147

```
145 Вызывает EnterTextMode()
146 Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::Navigation)
```

<a id="sym-1557340"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 15 · function

```
SLATE_IMPLEMENT_WIDGET(SEditableText)
```

Границы Ctags · строки 15–44

```
18 Операция — struct FInvalidation { static void SynchronizeTextStyle(SWidget& OwningWidget) { SEditableText& EditableText = static_cast<SEditableText&>(OwningWidget); EditableText.SynchronizeTextStyle(); } static void UpdateMarshaller(SWidget& OwningWidget) { SEditableText& EditableText = static_cast<SEditableText&>(OwningWidget); EditableText.PlainTextMarshaller->MakeDirty(); } }
32 Вызывает FSlateEditableTextLayout::RegisterNestedAttributes<&SEditableText::SlateEditableTextLayout>(AttributeInitializer)
34 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredWidthAttribute, EInvalidateWidgetReason::Layout)
35 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bIsPasswordAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::UpdateMarshaller))
37 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, FontAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::SynchronizeTextStyle))
40 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ColorAndOpacityAttribute, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::SynchronizeTextStyle))
42 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BackgroundImageSelectedAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::SynchronizeTextStyle))
```

<a id="sym-1557341"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::SynchronizeTextStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 20 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::SynchronizeTextStyle(SWidget & OwningWidget)
```

AST · строки 20–24

```
22 Объявляет — SEditableText& EditableText = static_cast<SEditableText&>(OwningWidget);
23 Вызывает EditableText.SynchronizeTextStyle()
```

<a id="sym-1557342"></a>

## SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateMarshaller

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 25 · function

```
void SLATE_IMPLEMENT_WIDGET::FInvalidation::UpdateMarshaller(SWidget & OwningWidget)
```

AST · строки 25–29

```
27 Объявляет — SEditableText& EditableText = static_cast<SEditableText&>(OwningWidget);
28 Вызывает EditableText.PlainTextMarshaller->MakeDirty()
```

<a id="sym-1557343"></a>

## SEditableText::SEditableText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 46 · function

```
SEditableText::SEditableText()
```

AST · строки 46–58

```
47 Инициализирует — : SlateEditableTextLayout(*this) , FontAttribute(*this) , ColorAndOpacityAttribute(*this) , BackgroundImageSelectedAttribute(*this) , bIsPasswordAttribute(*this, false) , MinDesiredWidthAttribute(*this, 0.0f)
54 Ветка препроцессора — #if WITH_ACCESSIBILITY
55   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
56   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1557344"></a>

## SEditableText::Construct

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 60 · function

```
void SEditableText::Construct(const FArguments & InArgs)
```

AST · строки 60–123

```
62 Записывает в bIsCaretMovedWhenGainFocus значение InArgs._IsCaretMovedWhenGainFocus
63 Записывает в bSelectAllTextWhenFocused значение InArgs._SelectAllTextWhenFocused
64 Записывает в bRevertTextOnEscape значение InArgs._RevertTextOnEscape
65 Записывает в bClearKeyboardFocusOnCommit значение InArgs._ClearKeyboardFocusOnCommit
66 Записывает в bAllowContextMenu значение InArgs._AllowContextMenu
67 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
68 Записывает в OnIsTypedCharValid значение InArgs._OnIsTypedCharValid
69 Записывает в OnBeginTextEditCallback значение InArgs._OnBeginTextEdit
70 Записывает в OnTextChangedCallback значение InArgs._OnTextChanged
71 Записывает в OnTextCommittedCallback значение InArgs._OnTextCommitted
72 Записывает в OnCursorMovedWithSelectionCallback значение InArgs._OnCursorMovedWithSelection
73 Вызывает SetMinDesiredWidth(InArgs._MinDesiredWidth)
74 Записывает в bSelectAllTextOnCommit значение InArgs._SelectAllTextOnCommit
75 Записывает в bSelectWordOnMouseDoubleClick значение InArgs._SelectWordOnMouseDoubleClick
76 Записывает в VirtualKeyboardType значение InArgs._VirtualKeyboardType
77 Записывает в VirtualKeyboardOptions значение InArgs._VirtualKeyboardOptions
78 Записывает в VirtualKeyboardTrigger значение InArgs._VirtualKeyboardTrigger
79 Записывает в VirtualKeyboardDismissAction значение InArgs._VirtualKeyboardDismissAction
80 Записывает в OnKeyCharHandler значение InArgs._OnKeyCharHandler
81 Записывает в OnKeyDownHandler значение InArgs._OnKeyDownHandler
82 Записывает в bEnableIntegratedKeyboard значение InArgs._EnableIntegratedKeyboard
86 Вызывает check(InArgs._Style)
87 Объявляет — FTextBlockStyle TextStyle = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
88 Записывает в TextStyle.Font значение InArgs._Style->Font
89 Записывает в TextStyle.ColorAndOpacity значение InArgs._Style->ColorAndOpacity
90 Записывает в TextStyle.HighlightShape значение InArgs._Style->BackgroundImageSelected
92 Записывает в PlainTextMarshaller значение FPlainTextLayoutMarshaller::Create()
95 Объявляет — TSharedRef<FPlainTextLayoutMarshaller> HintTextMarshaller = FPlainTextLayoutMarshaller::Create();
97 Вызывает SlateEditableTextLayout.Construct(InArgs._Text, TextStyle, InArgs._TextShapingMethod, InArgs._TextFlowDirection, FCreateSlateTextLayout(), PlainTextMarshaller.ToSharedRef(), MoveTemp(HintTextMarshaller))
98 Вызывает SlateEditableTextLayout.SetCursorBrush(InArgs._CaretImage.IsSet() ? InArgs._CaretImage : &InArgs._Style->CaretImage)
99 Вызывает SlateEditableTextLayout.SetCompositionBrush(InArgs._BackgroundImageComposing.IsSet() ? InArgs._BackgroundImageComposing : &InArgs._Style->BackgroundImageComposing)
100 Вызывает SlateEditableTextLayout.SetDebugSourceInfo(TAttribute<FString>::Create(TAttribute<FString>::FGetter::CreateLambda([this]{ return FReflectionMetaData::GetWidgetDebugInfo(this); })))
101 Вызывает SlateEditableTextLayout.SetOverflowPolicy(InArgs._OverflowPolicy)
102 Вызывает SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy)
103 Если (InArgs._OnAllFontFacesFinishLoading.IsBound())
105   Вызывает SlateEditableTextLayout.SetOnAllFontFacesFinishLoadingDelegate(InArgs._OnAllFontFacesFinishLoading)
108 Вызывает SetIsReadOnly(InArgs._IsReadOnly)
109 Вызывает SetIsPassword(InArgs._IsPassword)
110 Вызывает SetHintText(InArgs._HintText)
111 Вызывает SetHintTextOpacity(InArgs._HintTextOpacity)
112 Вызывает SetSearchText(InArgs._SearchText)
113 Вызывает SetFont(InArgs._Font)
114 Вызывает SetBackgroundImageSelected(InArgs._BackgroundImageSelected)
115 Вызывает SetColorAndOpacity(InArgs._ColorAndOpacity)
116 Вызывает SetJustification(InArgs._Justification)
119 Записывает в MenuExtender значение MakeShareable(new FExtender())
120 Вызывает MenuExtender->AddMenuExtension("EditText", EExtensionHook::Before, TSharedPtr<FUICommandList>(), InArgs._ContextMenuExtender)
122 Вызывает AddMetadata(MakeShared<FTrackedMetaData>(this, FName("EditableText")))
```

<a id="sym-1557345"></a>

## SEditableText::Construct::__anona40696d20102

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 100 · function

```
SEditableText::Construct::__anona40696d20102
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Возвращает FReflectionMetaData::GetWidgetDebugInfo(this)
```

<a id="sym-1557346"></a>

## SEditableText::SetText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 125 · function

```
void SEditableText::SetText(TAttribute<FText> InNewText)
```

AST · строки 125–128

```
127 Вызывает SlateEditableTextLayout.SetText(MoveTemp(InNewText))
```

<a id="sym-1557347"></a>

## SEditableText::GetText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 130 · function

```
FText SEditableText::GetText() const
```

Возвращает результат SlateEditableTextLayout.GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает SlateEditableTextLayout.GetText()
```

<a id="sym-1557348"></a>

## SEditableText::SetEditableText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 135 · function

```
bool SEditableText::SetEditableText(const FText & InNewText)
```

Возвращает результат SlateEditableTextLayout.SetEditableText с аргументами InNewText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает SlateEditableTextLayout.SetEditableText(InNewText)
```

<a id="sym-1557349"></a>

## SEditableText::SetFont

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 140 · function

```
void SEditableText::SetFont(TAttribute<FSlateFontInfo> InNewFont)
```

AST · строки 140–144

```
142 Записывает в bIsFontAttrSet значение InNewFont.IsSet()
143 Вызывает FontAttribute.Assign(*this, MoveTemp(InNewFont))
```

<a id="sym-1557350"></a>

## SEditableText::GetFont

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 146 · function

```
FSlateFontInfo SEditableText::GetFont() const
```

AST · строки 146–149

```
148 Возвращает bIsFontAttrSet ? FontAttribute.Get() : SlateEditableTextLayout.GetTextStyle().Font
```

<a id="sym-1557351"></a>

## SEditableText::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 151 · function

```
void SEditableText::SetTextStyle(const FEditableTextStyle & InNewTextStyle)
```

AST · строки 151–159

```
153 Записывает в bIsFontAttrSet значение true
154 Вызывает FontAttribute.Assign(*this, InNewTextStyle.Font)
155 Записывает в bIsColorAndOpacityAttrSet значение true
156 Вызывает ColorAndOpacityAttribute.Assign(*this, InNewTextStyle.ColorAndOpacity)
157 Записывает в bIsBackgroundImageSelectedAttrSet значение true
158 Вызывает BackgroundImageSelectedAttribute.Assign(*this, &InNewTextStyle.BackgroundImageSelected)
```

<a id="sym-1557352"></a>

## SEditableText::SetTextBlockStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 161 · function

```
void SEditableText::SetTextBlockStyle(const FTextBlockStyle * InTextStyle)
```

AST · строки 161–167

```
163 Если (InTextStyle)
165   Вызывает SlateEditableTextLayout.SetTextStyle(*InTextStyle)
```

<a id="sym-1557353"></a>

## SEditableText::Tick

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 169 · function

```
void SEditableText::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SlateEditableTextLayout.Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает SlateEditableTextLayout.Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1557354"></a>

## SEditableText::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 174 · function

```
int32 SEditableText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 174–185

```
176 Объявляет — const FTextBlockStyle& EditableTextStyle = SlateEditableTextLayout.GetTextStyle();
177 Объявляет — const FLinearColor ForegroundColor = EditableTextStyle.ColorAndOpacity.GetColor(InWidgetStyle);
179 Объявляет — FWidgetStyle TextWidgetStyle = FWidgetStyle(InWidgetStyle) .SetForegroundColor(ForegroundColor);
182 Записывает в LayerId значение SlateEditableTextLayout.OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, TextWidgetStyle, ShouldBeEnabled(bParentEnabled))
184 Возвращает LayerId
```

<a id="sym-1557355"></a>

## SEditableText::CacheDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 187 · function

```
void SEditableText::CacheDesiredSize(float LayoutScaleMultiplier)
```

AST · строки 187–192

```
189 Вызывает SynchronizeTextStyle()
190 Вызывает SlateEditableTextLayout.CacheDesiredSize(LayoutScaleMultiplier)
191 Вызывает SWidget::CacheDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1557356"></a>

## SEditableText::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 194 · function

```
FVector2D SEditableText::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 194–199

```
196 Объявляет — FVector2D TextLayoutSize = SlateEditableTextLayout.ComputeDesiredSize(LayoutScaleMultiplier);
197 Записывает в TextLayoutSize.X значение FMath::Max(TextLayoutSize.X, MinDesiredWidthAttribute.Get())
198 Возвращает TextLayoutSize
```

<a id="sym-1557357"></a>

## SEditableText::GetChildren

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 201 · function

```
FChildren * SEditableText::GetChildren()
```

Возвращает результат SlateEditableTextLayout.GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает SlateEditableTextLayout.GetChildren()
```

<a id="sym-1557358"></a>

## SEditableText::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 206 · function

```
void SEditableText::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление SlateEditableTextLayout.OnArrangeChildren с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает SlateEditableTextLayout.OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1557359"></a>

## SEditableText::OnDragOver

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 211 · function

```
FReply SEditableText::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 211–223

```
213 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
214 Если ( DragDropOp.IsValid() )
216   Если ( DragDropOp->HasText() )
218     Возвращает FReply::Handled()
222 Возвращает FReply::Unhandled()
```

<a id="sym-1557360"></a>

## SEditableText::OnDrop

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 225 · function

```
FReply SEditableText::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 225–238

```
227 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
228 Если ( DragDropOp.IsValid() )
230   Если ( DragDropOp->HasText() )
232     Вызывает SlateEditableTextLayout.SetText(FText::FromString(DragDropOp->GetText()))
233     Возвращает FReply::Handled()
237 Возвращает FReply::Unhandled()
```

<a id="sym-1557361"></a>

## SEditableText::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 240 · function

```
bool SEditableText::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 240–243

```
242 Возвращает true
```

<a id="sym-1557362"></a>

## SEditableText::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 245 · function

```
FReply SEditableText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 245–249

```
247 Вызывает SlateEditableTextLayout.HandleFocusReceived(InFocusEvent)
248 Возвращает FReply::Handled()
```

<a id="sym-1557363"></a>

## SEditableText::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 251 · function

```
void SEditableText::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление SlateEditableTextLayout.HandleFocusLost с аргументами InFocusEvent. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает SlateEditableTextLayout.HandleFocusLost(InFocusEvent)
```

<a id="sym-1557364"></a>

## SEditableText::OnKeyChar

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 256 · function

```
FReply SEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 256–272

```
258 Объявляет — FReply Reply = FReply::Unhandled();
261 Если (OnKeyCharHandler.IsBound())
263   Записывает в Reply значение OnKeyCharHandler.Execute(MyGeometry, InCharacterEvent)
266 Если (!Reply.IsEventHandled())
268   Записывает в Reply значение SlateEditableTextLayout.HandleKeyChar(InCharacterEvent)
271 Возвращает Reply
```

<a id="sym-1557365"></a>

## SEditableText::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 274 · function

```
FReply SEditableText::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 274–295

```
276 Объявляет — FReply Reply = FReply::Unhandled();
279 Если (OnKeyDownHandler.IsBound())
281   Записывает в Reply значение OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
284 Если (!Reply.IsEventHandled())
286   Записывает в Reply значение SlateEditableTextLayout.HandleKeyDown(InKeyEvent)
288   Если (!Reply.IsEventHandled())
290     Записывает в Reply значение SWidget::OnKeyDown(MyGeometry, InKeyEvent)
294 Возвращает Reply
```

<a id="sym-1557366"></a>

## SEditableText::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 297 · function

```
FReply SEditableText::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат SlateEditableTextLayout.HandleKeyUp с аргументами InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает SlateEditableTextLayout.HandleKeyUp(InKeyEvent)
```

<a id="sym-1557367"></a>

## SEditableText::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 302 · function

```
FReply SEditableText::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SlateEditableTextLayout.HandleMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает SlateEditableTextLayout.HandleMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-1557368"></a>

## SEditableText::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 307 · function

```
FReply SEditableText::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SlateEditableTextLayout.HandleMouseButtonUp с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает SlateEditableTextLayout.HandleMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-1557369"></a>

## SEditableText::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 312 · function

```
FReply SEditableText::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SlateEditableTextLayout.HandleMouseMove с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает SlateEditableTextLayout.HandleMouseMove(InMyGeometry, InMouseEvent)
```

<a id="sym-1557370"></a>

## SEditableText::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 317 · function

```
FReply SEditableText::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SlateEditableTextLayout.HandleMouseButtonDoubleClick с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает SlateEditableTextLayout.HandleMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-1557371"></a>

## SEditableText::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 322 · function

```
FCursorReply SEditableText::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::TextEditBeam . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает FCursorReply::Cursor( EMouseCursor::TextEditBeam )
```

<a id="sym-1557372"></a>

## SEditableText::GetFocusBrush

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 327 · function

```
const FSlateBrush * SEditableText::GetFocusBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 327–330

```
329 Возвращает nullptr
```

<a id="sym-1557373"></a>

## SEditableText::IsInteractable

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 332 · function

```
bool SEditableText::IsInteractable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает IsEnabled()
```

<a id="sym-1557374"></a>

## SEditableText::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 337 · function

```
bool SEditableText::ComputeVolatility() const
```

AST · строки 337–341

```
339 Возвращает SWidget::ComputeVolatility() || SlateEditableTextLayout.ComputeVolatility()
```

<a id="sym-1557375"></a>

## SEditableText::SetHintText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 343 · function

```
void SEditableText::SetHintText(TAttribute<FText> InHintText)
```

AST · строки 343–346

```
345 Вызывает SlateEditableTextLayout.SetHintText(MoveTemp(InHintText))
```

<a id="sym-1557376"></a>

## SEditableText::GetHintText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 348 · function

```
FText SEditableText::GetHintText() const
```

Возвращает результат SlateEditableTextLayout.GetHintText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает SlateEditableTextLayout.GetHintText()
```

<a id="sym-1557377"></a>

## SEditableText::SetHintTextOpacity

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 353 · function

```
void SEditableText::SetHintTextOpacity(TAttribute<float> InHintTextOpacity)
```

AST · строки 353–356

```
355 Вызывает SlateEditableTextLayout.SetHintTextOpacity(MoveTemp(InHintTextOpacity))
```

<a id="sym-1557378"></a>

## SEditableText::GetHintTextOpacity

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 358 · function

```
float SEditableText::GetHintTextOpacity() const
```

Возвращает результат SlateEditableTextLayout.GetHintTextOpacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает SlateEditableTextLayout.GetHintTextOpacity()
```

<a id="sym-1557379"></a>

## SEditableText::SetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 363 · function

```
void SEditableText::SetSearchText(TAttribute<FText> InSearchText)
```

AST · строки 363–366

```
365 Вызывает SlateEditableTextLayout.SetSearchText(MoveTemp(InSearchText))
```

<a id="sym-1557380"></a>

## SEditableText::GetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 368 · function

```
FText SEditableText::GetSearchText() const
```

Возвращает результат SlateEditableTextLayout.GetSearchText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает SlateEditableTextLayout.GetSearchText()
```

<a id="sym-1557381"></a>

## SEditableText::SetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 373 · function

```
void SEditableText::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

AST · строки 373–376

```
375 Вызывает SlateEditableTextLayout.SetIsReadOnly(MoveTemp(InIsReadOnly))
```

<a id="sym-1557382"></a>

## SEditableText::SetIsPassword

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 378 · function

```
void SEditableText::SetIsPassword(TAttribute<bool> InIsPassword)
```

AST · строки 378–382

```
380 Вызывает PlainTextMarshaller->SetIsPassword(InIsPassword)
381 Вызывает bIsPasswordAttribute.Assign(*this, MoveTemp(InIsPassword))
```

<a id="sym-1557383"></a>

## SEditableText::SetColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 384 · function

```
void SEditableText::SetColorAndOpacity(TAttribute<FSlateColor> Color)
```

AST · строки 384–388

```
386 Записывает в bIsColorAndOpacityAttrSet значение Color.IsSet()
387 Вызывает ColorAndOpacityAttribute.Assign(*this, MoveTemp(Color))
```

<a id="sym-1557384"></a>

## SEditableText::SetBackgroundImageSelected

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 390 · function

```
void SEditableText::SetBackgroundImageSelected(TAttribute<const FSlateBrush * > InBackgroundImageSelected)
```

AST · строки 390–394

```
392 Записывает в bIsBackgroundImageSelectedAttrSet значение InBackgroundImageSelected.IsSet()
393 Вызывает BackgroundImageSelectedAttribute.Assign(*this, MoveTemp(InBackgroundImageSelected))
```

<a id="sym-1557385"></a>

## SEditableText::SetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 396 · function

```
void SEditableText::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

AST · строки 396–399

```
398 Вызывает MinDesiredWidthAttribute.Assign(*this, MoveTemp(InMinDesiredWidth))
```

<a id="sym-1557386"></a>

## SEditableText::SetIsCaretMovedWhenGainFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 401 · function

```
void SEditableText::SetIsCaretMovedWhenGainFocus(TAttribute<bool> InIsCaretMovedWhenGainFocus)
```

AST · строки 401–404

```
403 Записывает в bIsCaretMovedWhenGainFocus значение MoveTemp(InIsCaretMovedWhenGainFocus)
```

<a id="sym-1557387"></a>

## SEditableText::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 406 · function

```
void SEditableText::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

AST · строки 406–409

```
408 Записывает в bSelectAllTextWhenFocused значение MoveTemp(InSelectAllTextWhenFocused)
```

<a id="sym-1557388"></a>

## SEditableText::SetRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 411 · function

```
void SEditableText::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

AST · строки 411–414

```
413 Записывает в bRevertTextOnEscape значение MoveTemp(InRevertTextOnEscape)
```

<a id="sym-1557389"></a>

## SEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 416 · function

```
void SEditableText::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

AST · строки 416–419

```
418 Записывает в bClearKeyboardFocusOnCommit значение MoveTemp(InClearKeyboardFocusOnCommit)
```

<a id="sym-1557390"></a>

## SEditableText::SetSelectAllTextOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 421 · function

```
void SEditableText::SetSelectAllTextOnCommit(TAttribute<bool> InSelectAllTextOnCommit)
```

AST · строки 421–424

```
423 Записывает в bSelectAllTextOnCommit значение MoveTemp(InSelectAllTextOnCommit)
```

<a id="sym-1557391"></a>

## SEditableText::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 426 · function

```
void SEditableText::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

AST · строки 426–429

```
428 Записывает в bSelectWordOnMouseDoubleClick значение MoveTemp(InSelectWordOnMouseDoubleClick)
```

<a id="sym-1557392"></a>

## SEditableText::SetJustification

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 431 · function

```
void SEditableText::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 431–434

```
433 Вызывает SlateEditableTextLayout.SetJustification(MoveTemp(InJustification))
```

<a id="sym-1557393"></a>

## SEditableText::SetAllowContextMenu

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 436 · function

```
void SEditableText::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

AST · строки 436–439

```
438 Записывает в bAllowContextMenu значение MoveTemp(InAllowContextMenu)
```

<a id="sym-1557394"></a>

## SEditableText::SetEnableIntegratedKeyboard

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 441 · function

```
void SEditableText::SetEnableIntegratedKeyboard(TAttribute<bool> InEnableIntegratedKeyboard)
```

AST · строки 441–444

```
443 Записывает в bEnableIntegratedKeyboard значение MoveTemp(InEnableIntegratedKeyboard)
```

<a id="sym-1557395"></a>

## SEditableText::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 446 · function

```
void SEditableText::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

AST · строки 446–449

```
448 Записывает в VirtualKeyboardDismissAction значение MoveTemp(InVirtualKeyboardDismissAction)
```

<a id="sym-1557396"></a>

## SEditableText::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 451 · function

```
void SEditableText::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

Передаёт управление SlateEditableTextLayout.SetTextShapingMethod с аргументами InTextShapingMethod. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает SlateEditableTextLayout.SetTextShapingMethod(InTextShapingMethod)
```

<a id="sym-1557397"></a>

## SEditableText::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 456 · function

```
void SEditableText::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

Передаёт управление SlateEditableTextLayout.SetTextFlowDirection с аргументами InTextFlowDirection. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает SlateEditableTextLayout.SetTextFlowDirection(InTextFlowDirection)
```

<a id="sym-1557398"></a>

## SEditableText::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 461 · function

```
void SEditableText::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

Передаёт управление SlateEditableTextLayout.SetOverflowPolicy с аргументами InOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает SlateEditableTextLayout.SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1557399"></a>

## SEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 466 · function

```
void SEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Передаёт управление SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy с аргументами InFontFacesLoadingPaintPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает SlateEditableTextLayout.SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1557400"></a>

## SEditableText::AnyTextSelected

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 471 · function

```
bool SEditableText::AnyTextSelected() const
```

Возвращает результат SlateEditableTextLayout.AnyTextSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает SlateEditableTextLayout.AnyTextSelected()
```

<a id="sym-1557401"></a>

## SEditableText::SelectAllText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 476 · function

```
void SEditableText::SelectAllText()
```

Передаёт управление SlateEditableTextLayout.SelectAllText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает SlateEditableTextLayout.SelectAllText()
```

<a id="sym-1557402"></a>

## SEditableText::ClearSelection

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 481 · function

```
void SEditableText::ClearSelection()
```

Передаёт управление SlateEditableTextLayout.ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает SlateEditableTextLayout.ClearSelection()
```

<a id="sym-1557403"></a>

## SEditableText::GetSelectedText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 486 · function

```
FText SEditableText::GetSelectedText() const
```

Возвращает результат SlateEditableTextLayout.GetSelectedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает SlateEditableTextLayout.GetSelectedText()
```

<a id="sym-1557404"></a>

## SEditableText::GoTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 491 · function

```
void SEditableText::GoTo(const FTextLocation & NewLocation)
```

Передаёт управление SlateEditableTextLayout.GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает SlateEditableTextLayout.GoTo(NewLocation)
```

<a id="sym-1557405"></a>

## SEditableText::GoTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 496 · function

```
void SEditableText::GoTo(const ETextLocation NewLocation)
```

Передаёт управление SlateEditableTextLayout.GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает SlateEditableTextLayout.GoTo(NewLocation)
```

<a id="sym-1557406"></a>

## SEditableText::ScrollTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 501 · function

```
void SEditableText::ScrollTo(const FTextLocation & NewLocation)
```

Передаёт управление SlateEditableTextLayout.ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает SlateEditableTextLayout.ScrollTo(NewLocation)
```

<a id="sym-1557407"></a>

## SEditableText::ScrollTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 506 · function

```
void SEditableText::ScrollTo(const ETextLocation NewLocation)
```

Передаёт управление SlateEditableTextLayout.ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает SlateEditableTextLayout.ScrollTo(NewLocation)
```

<a id="sym-1557408"></a>

## SEditableText::BeginSearch

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 511 · function

```
void SEditableText::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase,const bool InReverse)
```

Передаёт управление SlateEditableTextLayout.BeginSearch с аргументами InSearchText, InSearchCase, InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает SlateEditableTextLayout.BeginSearch(InSearchText, InSearchCase, InReverse)
```

<a id="sym-1557409"></a>

## SEditableText::AdvanceSearch

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 516 · function

```
void SEditableText::AdvanceSearch(const bool InReverse)
```

Передаёт управление SlateEditableTextLayout.AdvanceSearch с аргументами InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает SlateEditableTextLayout.AdvanceSearch(InReverse)
```

<a id="sym-1557410"></a>

## SEditableText::EnableTextInputMethodContext

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 521 · function

```
void SEditableText::EnableTextInputMethodContext()
```

Передаёт управление SlateEditableTextLayout.EnableTextInputMethodContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает SlateEditableTextLayout.EnableTextInputMethodContext()
```

<a id="sym-1557411"></a>

## SEditableText::GetSelection

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 526 · function

```
FTextSelection SEditableText::GetSelection() const
```

Возвращает результат SlateEditableTextLayout.GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает SlateEditableTextLayout.GetSelection()
```

<a id="sym-1557412"></a>

## SEditableText::SelectText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 531 · function

```
void SEditableText::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

Передаёт управление SlateEditableTextLayout.SelectText с аргументами InSelectionStart, InCursorLocation. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает SlateEditableTextLayout.SelectText(InSelectionStart, InCursorLocation)
```

<a id="sym-1557413"></a>

## SEditableText::SynchronizeTextStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 536 · function

```
void SEditableText::SynchronizeTextStyle()
```

AST · строки 536–580

```
539 Объявляет — bool bTextStyleChanged = false;
540 Объявляет — FTextBlockStyle NewTextStyle = SlateEditableTextLayout.GetTextStyle();
543 Если (bIsFontAttrSet)
545   Объявляет — const FSlateFontInfo& NewFontInfo = FontAttribute.Get();
546   Если (!NewTextStyle.Font.IsIdenticalTo(NewFontInfo))
548     Записывает в NewTextStyle.Font значение NewFontInfo
549     Записывает в bTextStyleChanged значение true
554 Если (bIsColorAndOpacityAttrSet)
556   Объявляет — const FSlateColor& NewColorAndOpacity = ColorAndOpacityAttribute.Get();
557   Если (NewTextStyle.ColorAndOpacity != NewColorAndOpacity)
559     Записывает в NewTextStyle.ColorAndOpacity значение NewColorAndOpacity
560     Записывает в bTextStyleChanged значение true
565 Если (bIsBackgroundImageSelectedAttrSet)
567   Объявляет — const FSlateBrush* NewSelectionBrush = BackgroundImageSelectedAttribute.Get();
568   Если (NewSelectionBrush && NewTextStyle.HighlightShape != *NewSelectionBrush)
570     Записывает в NewTextStyle.HighlightShape значение *NewSelectionBrush
571     Записывает в bTextStyleChanged значение true
575 Если (bTextStyleChanged)
577   Вызывает SlateEditableTextLayout.SetTextStyle(NewTextStyle)
578   Вызывает SlateEditableTextLayout.ForceRefreshTextLayout(SlateEditableTextLayout.GetEditableText())
```

<a id="sym-1557414"></a>

## SEditableText::IsWidgetConstructed

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 582 · function

```
bool SEditableText::IsWidgetConstructed() const
```

Возвращает результат IsConstructed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает IsConstructed()
```

<a id="sym-1557415"></a>

## SEditableText::IsTextReadOnly

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 587 · function

```
bool SEditableText::IsTextReadOnly() const
```

Возвращает результат SlateEditableTextLayout.GetIsReadOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает SlateEditableTextLayout.GetIsReadOnly()
```

<a id="sym-1557416"></a>

## SEditableText::IsTextPassword

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 592 · function

```
bool SEditableText::IsTextPassword() const
```

Возвращает результат bIsPasswordAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает bIsPasswordAttribute.Get()
```

<a id="sym-1557417"></a>

## SEditableText::IsMultiLineTextEdit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 597 · function

```
bool SEditableText::IsMultiLineTextEdit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 597–600

```
599 Возвращает false
```

<a id="sym-1557418"></a>

## SEditableText::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 602 · function

```
bool SEditableText::IsIntegratedKeyboardEnabled() const
```

Возвращает результат bEnableIntegratedKeyboard.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает bEnableIntegratedKeyboard.Get(false)
```

<a id="sym-1557419"></a>

## SEditableText::ShouldJumpCursorToEndWhenFocused

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 607 · function

```
bool SEditableText::ShouldJumpCursorToEndWhenFocused() const
```

Возвращает результат bIsCaretMovedWhenGainFocus.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает bIsCaretMovedWhenGainFocus.Get(false)
```

<a id="sym-1557420"></a>

## SEditableText::ShouldSelectAllTextWhenFocused

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 612 · function

```
bool SEditableText::ShouldSelectAllTextWhenFocused() const
```

Возвращает результат bSelectAllTextWhenFocused.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает bSelectAllTextWhenFocused.Get(false)
```

<a id="sym-1557421"></a>

## SEditableText::ShouldClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 617 · function

```
bool SEditableText::ShouldClearTextSelectionOnFocusLoss() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 617–620

```
619 Возвращает true
```

<a id="sym-1557422"></a>

## SEditableText::ShouldRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 622 · function

```
bool SEditableText::ShouldRevertTextOnEscape() const
```

Возвращает результат bRevertTextOnEscape.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает bRevertTextOnEscape.Get(false)
```

<a id="sym-1557423"></a>

## SEditableText::ShouldClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 627 · function

```
bool SEditableText::ShouldClearKeyboardFocusOnCommit() const
```

Возвращает результат bClearKeyboardFocusOnCommit.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает bClearKeyboardFocusOnCommit.Get(false)
```

<a id="sym-1557424"></a>

## SEditableText::ShouldSelectAllTextOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 632 · function

```
bool SEditableText::ShouldSelectAllTextOnCommit() const
```

Возвращает результат bSelectAllTextOnCommit.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает bSelectAllTextOnCommit.Get(false)
```

<a id="sym-1557425"></a>

## SEditableText::ShouldSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 637 · function

```
bool SEditableText::ShouldSelectWordOnMouseDoubleClick() const
```

Возвращает результат bSelectWordOnMouseDoubleClick.Get с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает bSelectWordOnMouseDoubleClick.Get(true)
```

<a id="sym-1557426"></a>

## SEditableText::CanInsertCarriageReturn

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 642 · function

```
bool SEditableText::CanInsertCarriageReturn() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 642–645

```
644 Возвращает false
```

<a id="sym-1557427"></a>

## SEditableText::CanTypeCharacter

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 647 · function

```
bool SEditableText::CanTypeCharacter(const TCHAR InChar) const
```

AST · строки 647–655

```
649 Если (OnIsTypedCharValid.IsBound())
651   Возвращает OnIsTypedCharValid.Execute(InChar)
654 Возвращает InChar != TEXT('\t')
```

<a id="sym-1557428"></a>

## SEditableText::EnsureActiveTick

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 657 · function

```
void SEditableText::EnsureActiveTick()
```

AST · строки 657–674

```
659 Объявляет — TSharedPtr<FActiveTimerHandle> ActiveTickTimerPin = ActiveTickTimer.Pin();
660 Если (ActiveTickTimerPin.IsValid())
662   Завершает вызов без значения
665 Объявляет — auto DoActiveTick = [this](double InCurrentTime, float InDeltaTime) -> EActiveTimerReturnType { // Continue if we still have focus, otherwise treat as a fire-and-forget Tick() request const bool bShouldAppearFocused = HasKeyboardFocus() || SlateEditableTextLayout.HasActiveContextMenu(); return (bShouldAppearFocused) ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop; };
672 Объявляет — const float TickPeriod = EditableTextDefs::BlinksPerSecond * 0.5f;
673 Записывает в ActiveTickTimer значение RegisterActiveTimer(TickPeriod, FWidgetActiveTimerDelegate::CreateLambda(DoActiveTick))
```

<a id="sym-1557429"></a>

## SEditableText::EnsureActiveTick::__anona40696d20202

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 666 · function

```
EActiveTimerReturnType SEditableText::EnsureActiveTick::__anona40696d20202(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 666–670

```
665 Захват лямбды — [this]
668 Объявляет — const bool bShouldAppearFocused = HasKeyboardFocus() || SlateEditableTextLayout.HasActiveContextMenu();
669 Возвращает (bShouldAppearFocused) ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1557430"></a>

## SEditableText::GetVirtualKeyboardType

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 676 · function

```
EKeyboardType SEditableText::GetVirtualKeyboardType() const
```

Возвращает результат VirtualKeyboardType.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает VirtualKeyboardType.Get()
```

<a id="sym-1557431"></a>

## SEditableText::GetVirtualKeyboardOptions

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 681 · function

```
FVirtualKeyboardOptions SEditableText::GetVirtualKeyboardOptions() const
```

AST · строки 681–684

```
683 Возвращает VirtualKeyboardOptions
```

<a id="sym-1557432"></a>

## SEditableText::GetVirtualKeyboardTrigger

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 686 · function

```
EVirtualKeyboardTrigger SEditableText::GetVirtualKeyboardTrigger() const
```

Возвращает результат VirtualKeyboardTrigger.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает VirtualKeyboardTrigger.Get()
```

<a id="sym-1557433"></a>

## SEditableText::GetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 691 · function

```
EVirtualKeyboardDismissAction SEditableText::GetVirtualKeyboardDismissAction() const
```

Возвращает результат VirtualKeyboardDismissAction.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает VirtualKeyboardDismissAction.Get()
```

<a id="sym-1557434"></a>

## SEditableText::GetSlateWidget

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 696 · function

```
TSharedRef<SWidget> SEditableText::GetSlateWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает AsShared()
```

<a id="sym-1557435"></a>

## SEditableText::GetSlateWidgetPtr

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 701 · function

```
TSharedPtr<SWidget> SEditableText::GetSlateWidgetPtr()
```

AST · строки 701–708

```
703 Если (DoesSharedInstanceExist())
705   Возвращает AsShared()
707 Возвращает nullptr
```

<a id="sym-1557436"></a>

## SEditableText::BuildContextMenuContent

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 710 · function

```
TSharedPtr<SWidget> SEditableText::BuildContextMenuContent() const
```

AST · строки 710–723

```
712 Если (!bAllowContextMenu.Get())
714   Возвращает nullptr
717 Если (OnContextMenuOpening.IsBound())
719   Возвращает OnContextMenuOpening.Execute()
722 Возвращает SlateEditableTextLayout.BuildDefaultContextMenu(MenuExtender)
```

<a id="sym-1557437"></a>

## SEditableText::OnBeginTextEdit

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 725 · function

```
void SEditableText::OnBeginTextEdit(const FText & InText)
```

Передаёт управление OnBeginTextEditCallback.ExecuteIfBound с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 725–728

```
727 Вызывает OnBeginTextEditCallback.ExecuteIfBound(InText)
```

<a id="sym-1557438"></a>

## SEditableText::OnTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 730 · function

```
void SEditableText::OnTextChanged(const FText & InText)
```

Передаёт управление OnTextChangedCallback.ExecuteIfBound с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает OnTextChangedCallback.ExecuteIfBound(InText)
```

<a id="sym-1557439"></a>

## SEditableText::OnTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 735 · function

```
void SEditableText::OnTextCommitted(const FText & InText,const ETextCommit::Type InTextAction)
```

Передаёт управление OnTextCommittedCallback.ExecuteIfBound с аргументами InText, InTextAction. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает OnTextCommittedCallback.ExecuteIfBound(InText, InTextAction)
```

<a id="sym-1557440"></a>

## SEditableText::OnCursorMoved

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 740 · function

```
void SEditableText::OnCursorMoved(const FTextLocation & InLocation)
```

AST · строки 740–746

```
742 Объявляет — FTextSelection TextSelection = GetSelection();
744 Вызывает OnCursorMovedWithSelectionCallback.ExecuteIfBound(InLocation, TextSelection)
745 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557441"></a>

## SEditableText::UpdateAndClampHorizontalScrollBar

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 748 · function

```
float SEditableText::UpdateAndClampHorizontalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

AST · строки 748–751

```
750 Возвращает SlateEditableTextLayout.GetScrollOffset().X
```

<a id="sym-1557442"></a>

## SEditableText::UpdateAndClampVerticalScrollBar

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 753 · function

```
float SEditableText::UpdateAndClampVerticalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

AST · строки 753–756

```
755 Возвращает 0.0f
```

<a id="sym-1557443"></a>

## SEditableText::GetJustification

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 758 · function

```
ETextJustify::Type SEditableText::GetJustification() const
```

Возвращает результат SlateEditableTextLayout.GetJustification без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает SlateEditableTextLayout.GetJustification()
```

<a id="sym-1557444"></a>

## SEditableText::GetColorAndOpacity

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 763 · function

```
FSlateColor SEditableText::GetColorAndOpacity() const
```

Возвращает результат ColorAndOpacityAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает ColorAndOpacityAttribute.Get()
```

<a id="sym-1557445"></a>

## SEditableText::GetBackgroundImageSelected

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 768 · function

```
const FSlateBrush * SEditableText::GetBackgroundImageSelected() const
```

Возвращает результат BackgroundImageSelectedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает BackgroundImageSelectedAttribute.Get()
```

<a id="sym-1557446"></a>

## SEditableText::GetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 773 · function

```
float SEditableText::GetMinDesiredWidth() const
```

Возвращает результат MinDesiredWidthAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает MinDesiredWidthAttribute.Get()
```

<a id="sym-1557447"></a>

## SEditableText::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 779 · function

```
TSharedRef<FSlateAccessibleWidget> SEditableText::CreateAccessibleWidget()
```

AST · строки 779–782

```
781 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleEditableText(SharedThis(this)))
```

<a id="sym-1557448"></a>

## SEditableText::GetDefaultAccessibleText

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 784 · function

```
TOptional<FText> SEditableText::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

Возвращает результат GetHintText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает GetHintText()
```

<a id="sym-1557449"></a>

## SEditableText::ToggleVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Input/SEditableText.cpp, строка 790 · function

```
void SEditableText::ToggleVirtualKeyboard(bool bShow,const int32 UserIndex)
```

Передаёт управление SlateEditableTextLayout.ToggleVirtualKeyboard с аргументами bShow, UserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 790–793

```
792 Вызывает SlateEditableTextLayout.ToggleVirtualKeyboard(bShow, UserIndex)
```

<a id="sym-1557450"></a>

## SEditableTextBox::SEditableTextBox

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 13 · function

```
SEditableTextBox::SEditableTextBox()
```

AST · строки 13–19

```
15 Ветка препроцессора — #if WITH_ACCESSIBILITY
16   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
17   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1557451"></a>

## SEditableTextBox::~SEditableTextBox

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 21 · prototype

```
SEditableTextBox::~SEditableTextBox()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557452"></a>

## SEditableTextBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 28 · function

```
void SEditableTextBox::Construct(const FArguments & InArgs)
```

AST · строки 28–111

```
30 Вызывает check (InArgs._Style)
32 Записывает в PaddingOverride значение InArgs._Padding
33 Записывает в FontOverride значение InArgs._Font
34 Записывает в ForegroundColorOverride значение InArgs._ForegroundColor
35 Записывает в BackgroundColorOverride значение InArgs._BackgroundColor
36 Записывает в ReadOnlyForegroundColorOverride значение InArgs._ReadOnlyForegroundColor
37 Записывает в FocusedForegroundColorOverride значение InArgs._FocusedForegroundColor
38 Записывает в MaximumLength значение InArgs._MaximumLength
39 Записывает в OnTextChanged значение InArgs._OnTextChanged
40 Записывает в OnVerifyTextChanged значение InArgs._OnVerifyTextChanged
41 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
42 Записывает в OnCursorMovedWithSelection значение InArgs._OnCursorMovedWithSelection
44 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( this, &SEditableTextBox::DetermineBorderImage ) .BorderBackgroundColor( this, &SEditableTextBox::DetermineBackgroundColor ) .ForegroundColor( this, &SEditableTextBox::DetermineForegroundColor ) .Padding(0.f) [ SAssignNew( Box, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1) [ SAssignNew(PaddingBox, SBox) .Padding( this, &SEditableTextBox::DeterminePadding ) .VAlign(VAlign_Center) [ SAssignNew( EditableText, SEditableText ) .Text( InArgs._Text ) .HintText( InArgs._HintText ) .SearchText( InArgs._SearchText ) .Font( this, &SEditableTextBox::DetermineFont ) .IsReadOnly( InArgs._IsReadOnly ) .IsPassword( InArgs._IsPassword ) .IsCaretMovedWhenGainFocus( InArgs._IsCaretMovedWhenGainFocus ) .SelectAllTextWhenFocused( InArgs._SelectAllTextWhenFocused ) .RevertTextOnEscape( InArgs._RevertTextOnEscape ) .ClearKeyboardFocusOnCommit( InArgs._ClearKeyboardFocusOnCommit ) .Justification( InArgs._Justification ) .AllowContextMenu( InArgs._AllowContextMenu ) .OnContextMenuOpening( InArgs._OnContextMenuOpening ) .ContextMenuExtender( InArgs._ContextMenuExtender ) .OnBeginTextEdit(InArgs._OnBeginTextEdit) .OnTextChanged(this, &SEditableTextBox::OnEditableTextChanged) .OnTextCommitted(this, &SEditableTextBox::OnEditableTextCommitted) .OnCursorMovedWithSelection(this, &SEditableTextBox::OnEditableTextCursorMovedWithSelection) .MinDesiredWidth( InArgs._MinDesiredWidth ) .SelectAllTextOnCommit( InArgs._SelectAllTextOnCommit ) .SelectWordOnMouseDoubleClick(InArgs._SelectWordOnMouseDoubleClick) .OnKeyCharHandler( InArgs._OnKeyCharHandler ) .OnKeyDownHandler( InArgs._OnKeyDownHandler ) .VirtualKeyboardType( InArgs._VirtualKeyboardType ) .VirtualKeyboardOptions( InArgs._VirtualKeyboardOptions ) .VirtualKeyboardTrigger( InArgs._VirtualKeyboardTrigger ) .VirtualKeyboardDismissAction( InArgs._VirtualKeyboardDismissAction ) .TextShapingMethod(InArgs._TextShapingMethod) .TextFlowDirection( InArgs._TextFlowDirection ) .OverflowPolicy(InArgs._OverflowPolicy) .FontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy) .OnAllFontFacesFinishLoading(InArgs._OnAllFontFacesFinishLoading) ] ] ] )
99 Вызывает SetStyle(InArgs._Style)
101 Записывает в ErrorReporting значение InArgs._ErrorReporting
102 Если ( ErrorReporting.IsValid() )
104   Операция — Box->AddSlot() .AutoWidth() .Padding(3,0) [ ErrorReporting->AsWidget() ]
```

<a id="sym-1557453"></a>

## SEditableTextBox::SetStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 113 · function

```
void SEditableTextBox::SetStyle(const FEditableTextBoxStyle * InStyle)
```

AST · строки 113–132

```
115 Записывает в Style значение InStyle
117 Если ( Style == nullptr )
119   Объявляет — FArguments Defaults;
120   Записывает в Style значение Defaults._Style
123 Вызывает check(Style)
125 Записывает в BorderImageNormal значение &Style->BackgroundImageNormal
126 Записывает в BorderImageHovered значение &Style->BackgroundImageHovered
127 Записывает в BorderImageFocused значение &Style->BackgroundImageFocused
128 Записывает в BorderImageReadOnly значение &Style->BackgroundImageReadOnly
130 Вызывает SetTextBlockStyle(&Style->TextStyle)
131 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557454"></a>

## SEditableTextBox::SetTextBlockStyle

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 134 · function

```
void SEditableTextBox::SetTextBlockStyle(const FTextBlockStyle * InTextStyle)
```

Передаёт управление EditableText->SetTextBlockStyle с аргументами InTextStyle. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает EditableText->SetTextBlockStyle(InTextStyle)
```

<a id="sym-1557455"></a>

## SEditableTextBox::SetText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 139 · function

```
void SEditableTextBox::SetText(TAttribute<FText> InNewText)
```

AST · строки 139–142

```
141 Вызывает EditableText->SetText(MoveTemp(InNewText))
```

<a id="sym-1557456"></a>

## SEditableTextBox::SetError

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 145 · function

```
void SEditableTextBox::SetError(const FText & InError)
```

AST · строки 145–148

```
147 Вызывает SetError( InError.ToString() )
```

<a id="sym-1557457"></a>

## SEditableTextBox::SetError

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 151 · function

```
void SEditableTextBox::SetError(const FString & InError)
```

AST · строки 151–187

```
153 Объявляет — const bool bHaveError = !InError.IsEmpty();
155 Если (!ErrorReporting)
159   Если (!bHaveError && !HasActiveTimers())
161     Завершает вызов без значения
163   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateLambda([this, InError](double, float) { if (!ErrorReporting) // SetError might have been called a few times, so ErrorReporting might be set { // No error reporting was specified; make a default one TSharedPtr<SPopupErrorText> ErrorTextWidget; Box->AddSlot() .AutoWidth() .Padding(3,0) [ SAssignNew( ErrorTextWidget, SPopupErrorText ) ]; ErrorReporting = ErrorTextWidget; } SetError(InError); return EActiveTimerReturnType::Stop; }) )
182   Завершает вызов без значения
185 Вызывает ErrorReporting->AsWidget()->SetVisibility(bHaveError ? EVisibility::Visible : EVisibility::Collapsed)
186 Вызывает ErrorReporting->SetError(InError)
```

<a id="sym-1557458"></a>

## SEditableTextBox::SetError::__anone0f2eb3b0102

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 165 · function

```
SEditableTextBox::SetError::__anone0f2eb3b0102(double, float)
```

Лямбда AST · строки 165–180

```
164 Захват лямбды — [this, InError]
166 Если (!ErrorReporting)
169   Объявляет — TSharedPtr<SPopupErrorText> ErrorTextWidget;
170   Операция — Box->AddSlot() .AutoWidth() .Padding(3,0) [ SAssignNew( ErrorTextWidget, SPopupErrorText ) ]
176   Записывает в ErrorReporting значение ErrorTextWidget
178 Вызывает SetError(InError)
179 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1557459"></a>

## SEditableTextBox::SetOnKeyCharHandler

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 190 · function

```
void SEditableTextBox::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

AST · строки 190–193

```
192 Вызывает EditableText->SetOnKeyCharHandler(MoveTemp(InOnKeyCharHandler))
```

<a id="sym-1557460"></a>

## SEditableTextBox::SetOnKeyDownHandler

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 196 · function

```
void SEditableTextBox::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

AST · строки 196–199

```
198 Вызывает EditableText->SetOnKeyDownHandler(MoveTemp(InOnKeyDownHandler))
```

<a id="sym-1557461"></a>

## SEditableTextBox::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 202 · function

```
void SEditableTextBox::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

Передаёт управление EditableText->SetTextShapingMethod с аргументами InTextShapingMethod. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает EditableText->SetTextShapingMethod(InTextShapingMethod)
```

<a id="sym-1557462"></a>

## SEditableTextBox::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 208 · function

```
void SEditableTextBox::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

Передаёт управление EditableText->SetTextFlowDirection с аргументами InTextFlowDirection. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает EditableText->SetTextFlowDirection(InTextFlowDirection)
```

<a id="sym-1557463"></a>

## SEditableTextBox::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 214 · function

```
void SEditableTextBox::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

Передаёт управление EditableText->SetOverflowPolicy с аргументами InOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает EditableText->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1557464"></a>

## SEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 219 · function

```
void SEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Передаёт управление EditableText->SetFontFacesLoadingPaintPolicy с аргументами InFontFacesLoadingPaintPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает EditableText->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1557465"></a>

## SEditableTextBox::AnyTextSelected

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 224 · function

```
bool SEditableTextBox::AnyTextSelected() const
```

Возвращает результат EditableText->AnyTextSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает EditableText->AnyTextSelected()
```

<a id="sym-1557466"></a>

## SEditableTextBox::SelectAllText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 230 · function

```
void SEditableTextBox::SelectAllText()
```

Передаёт управление EditableText->SelectAllText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает EditableText->SelectAllText()
```

<a id="sym-1557467"></a>

## SEditableTextBox::ClearSelection

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 236 · function

```
void SEditableTextBox::ClearSelection()
```

Передаёт управление EditableText->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает EditableText->ClearSelection()
```

<a id="sym-1557468"></a>

## SEditableTextBox::GetSelectedText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 242 · function

```
FText SEditableTextBox::GetSelectedText() const
```

Возвращает результат EditableText->GetSelectedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает EditableText->GetSelectedText()
```

<a id="sym-1557469"></a>

## SEditableTextBox::GoTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 247 · function

```
void SEditableTextBox::GoTo(const FTextLocation & NewLocation)
```

Передаёт управление EditableText->GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает EditableText->GoTo(NewLocation)
```

<a id="sym-1557470"></a>

## SEditableTextBox::ScrollTo

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 252 · function

```
void SEditableTextBox::ScrollTo(const FTextLocation & NewLocation)
```

Передаёт управление EditableText->ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает EditableText->ScrollTo(NewLocation)
```

<a id="sym-1557471"></a>

## SEditableTextBox::BeginSearch

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 257 · function

```
void SEditableTextBox::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase,const bool InReverse)
```

Передаёт управление EditableText->BeginSearch с аргументами InSearchText, InSearchCase, InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает EditableText->BeginSearch(InSearchText, InSearchCase, InReverse)
```

<a id="sym-1557472"></a>

## SEditableTextBox::AdvanceSearch

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 262 · function

```
void SEditableTextBox::AdvanceSearch(const bool InReverse)
```

Передаёт управление EditableText->AdvanceSearch с аргументами InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает EditableText->AdvanceSearch(InReverse)
```

<a id="sym-1557473"></a>

## SEditableTextBox::HasError

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 267 · function

```
bool SEditableTextBox::HasError() const
```

AST · строки 267–270

```
269 Возвращает ErrorReporting.IsValid() && ErrorReporting->HasError()
```

<a id="sym-1557474"></a>

## SEditableTextBox::DetermineBorderImage

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 272 · function

```
const FSlateBrush * SEditableTextBox::DetermineBorderImage() const
```

AST · строки 272–293

```
274 Если ( EditableText->IsTextReadOnly() )
276   Возвращает BorderImageReadOnly
278 Иначе
278   Если ( EditableText->HasKeyboardFocus() )
280     Возвращает BorderImageFocused
282   Иначе
284     Если ( EditableText->IsHovered() )
286       Возвращает BorderImageHovered
288     Иначе
290       Возвращает BorderImageNormal
```

<a id="sym-1557475"></a>

## SEditableTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 296 · function

```
bool SEditableTextBox::SupportsKeyboardFocus() const
```

AST · строки 296–299

```
298 Возвращает StaticCastSharedPtr<SWidget>(EditableText)->SupportsKeyboardFocus()
```

<a id="sym-1557476"></a>

## SEditableTextBox::HasKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 302 · function

```
bool SEditableTextBox::HasKeyboardFocus() const
```

AST · строки 302–306

```
305 Возвращает SBorder::HasKeyboardFocus() || EditableText->HasKeyboardFocus()
```

<a id="sym-1557477"></a>

## SEditableTextBox::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 309 · function

```
FReply SEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 309–320

```
311 Объявляет — FReply Reply = FReply::Handled();
313 Если ( InFocusEvent.GetCause() != EFocusCause::Cleared )
316   Вызывает Reply.SetUserFocus(EditableText.ToSharedRef(), InFocusEvent.GetCause())
319 Возвращает Reply
```

<a id="sym-1557478"></a>

## SEditableTextBox::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 323 · function

```
FReply SEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 323–334

```
325 Объявляет — FKey Key = InKeyEvent.GetKey();
327 Если (Key == EKeys::Escape && EditableText->HasKeyboardFocus())
330   Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Cleared)
333 Возвращает FReply::Unhandled()
```

<a id="sym-1557479"></a>

## SEditableTextBox::DeterminePadding

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 336 · function

```
FMargin SEditableTextBox::DeterminePadding() const
```

AST · строки 336–340

```
338 Вызывает check(Style)
339 Возвращает PaddingOverride.IsSet() ? PaddingOverride.Get() : Style->Padding
```

<a id="sym-1557480"></a>

## SEditableTextBox::DetermineFont

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 342 · function

```
FSlateFontInfo SEditableTextBox::DetermineFont() const
```

AST · строки 342–346

```
344 Вызывает check(Style)
345 Возвращает FontOverride.IsSet() ? FontOverride.Get() : Style->TextStyle.Font
```

<a id="sym-1557481"></a>

## SEditableTextBox::DetermineBackgroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 348 · function

```
FSlateColor SEditableTextBox::DetermineBackgroundColor() const
```

AST · строки 348–352

```
350 Вызывает check(Style)
351 Возвращает BackgroundColorOverride.IsSet() ? BackgroundColorOverride.Get() : Style->BackgroundColor
```

<a id="sym-1557482"></a>

## SEditableTextBox::DetermineForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 354 · function

```
FSlateColor SEditableTextBox::DetermineForegroundColor() const
```

AST · строки 354–379

```
356 Вызывает check(Style)
358 Если (EditableText->IsTextReadOnly())
360   Если (ReadOnlyForegroundColorOverride.IsSet())
362     Возвращает ReadOnlyForegroundColorOverride.Get()
364   Если (ForegroundColorOverride.IsSet())
366     Возвращает ForegroundColorOverride.Get()
369   Возвращает Style->ReadOnlyForegroundColor
371 Иначе
371   Если (HasKeyboardFocus())
373     Возвращает FocusedForegroundColorOverride.IsSet() ? FocusedForegroundColorOverride.Get() : Style->FocusedForegroundColor
375   Иначе
377     Возвращает ForegroundColorOverride.IsSet() ? ForegroundColorOverride.Get() : Style->ForegroundColor
```

<a id="sym-1557483"></a>

## SEditableTextBox::SetHintText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 381 · function

```
void SEditableTextBox::SetHintText(TAttribute<FText> InHintText)
```

AST · строки 381–384

```
383 Вызывает EditableText->SetHintText(MoveTemp(InHintText))
```

<a id="sym-1557484"></a>

## SEditableTextBox::SetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 386 · function

```
void SEditableTextBox::SetSearchText(TAttribute<FText> InSearchText)
```

AST · строки 386–389

```
388 Вызывает EditableText->SetSearchText(MoveTemp(InSearchText))
```

<a id="sym-1557485"></a>

## SEditableTextBox::GetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 391 · function

```
FText SEditableTextBox::GetSearchText() const
```

Возвращает результат EditableText->GetSearchText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает EditableText->GetSearchText()
```

<a id="sym-1557486"></a>

## SEditableTextBox::SetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 396 · function

```
void SEditableTextBox::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

AST · строки 396–399

```
398 Вызывает EditableText->SetIsReadOnly(MoveTemp(InIsReadOnly))
```

<a id="sym-1557487"></a>

## SEditableTextBox::SetIsPassword

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 401 · function

```
void SEditableTextBox::SetIsPassword(TAttribute<bool> InIsPassword)
```

AST · строки 401–404

```
403 Вызывает EditableText->SetIsPassword(MoveTemp(InIsPassword))
```

<a id="sym-1557488"></a>

## SEditableTextBox::SetFont

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 406 · function

```
void SEditableTextBox::SetFont(TAttribute<FSlateFontInfo> InFont)
```

AST · строки 406–409

```
408 Записывает в FontOverride значение MoveTemp(InFont)
```

<a id="sym-1557489"></a>

## SEditableTextBox::SetTextBoxForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 411 · function

```
void SEditableTextBox::SetTextBoxForegroundColor(TAttribute<FSlateColor> InForegroundColor)
```

AST · строки 411–414

```
413 Записывает в ForegroundColorOverride значение MoveTemp(InForegroundColor)
```

<a id="sym-1557490"></a>

## SEditableTextBox::SetTextBoxBackgroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 416 · function

```
void SEditableTextBox::SetTextBoxBackgroundColor(TAttribute<FSlateColor> InBackgroundColor)
```

AST · строки 416–419

```
418 Записывает в BackgroundColorOverride значение MoveTemp(InBackgroundColor)
```

<a id="sym-1557491"></a>

## SEditableTextBox::SetReadOnlyForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 421 · function

```
void SEditableTextBox::SetReadOnlyForegroundColor(TAttribute<FSlateColor> InReadOnlyForegroundColor)
```

AST · строки 421–424

```
423 Записывает в ReadOnlyForegroundColorOverride значение MoveTemp(InReadOnlyForegroundColor)
```

<a id="sym-1557492"></a>

## SEditableTextBox::SetFocusedForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 426 · function

```
void SEditableTextBox::SetFocusedForegroundColor(TAttribute<FSlateColor> InFocusedForegroundColor)
```

AST · строки 426–429

```
428 Записывает в FocusedForegroundColorOverride значение MoveTemp(InFocusedForegroundColor)
```

<a id="sym-1557493"></a>

## SEditableTextBox::SetMaximumLength

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 431 · function

```
void SEditableTextBox::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

AST · строки 431–434

```
433 Записывает в MaximumLength значение MoveTemp(InMaximumLength)
```

<a id="sym-1557494"></a>

## SEditableTextBox::SetMinimumDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 436 · function

```
void SEditableTextBox::SetMinimumDesiredWidth(TAttribute<float> InMinimumDesiredWidth)
```

AST · строки 436–439

```
438 Вызывает EditableText->SetMinDesiredWidth(MoveTemp(InMinimumDesiredWidth))
```

<a id="sym-1557495"></a>

## SEditableTextBox::SetIsCaretMovedWhenGainFocus

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 442 · function

```
void SEditableTextBox::SetIsCaretMovedWhenGainFocus(TAttribute<bool> InIsCaretMovedWhenGainFocus)
```

AST · строки 442–445

```
444 Вызывает EditableText->SetIsCaretMovedWhenGainFocus(MoveTemp(InIsCaretMovedWhenGainFocus))
```

<a id="sym-1557496"></a>

## SEditableTextBox::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 448 · function

```
void SEditableTextBox::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

AST · строки 448–451

```
450 Вызывает EditableText->SetSelectAllTextWhenFocused(MoveTemp(InSelectAllTextWhenFocused))
```

<a id="sym-1557497"></a>

## SEditableTextBox::SetRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 454 · function

```
void SEditableTextBox::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

AST · строки 454–457

```
456 Вызывает EditableText->SetRevertTextOnEscape(MoveTemp(InRevertTextOnEscape))
```

<a id="sym-1557498"></a>

## SEditableTextBox::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 460 · function

```
void SEditableTextBox::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

AST · строки 460–463

```
462 Вызывает EditableText->SetClearKeyboardFocusOnCommit(MoveTemp(InClearKeyboardFocusOnCommit))
```

<a id="sym-1557499"></a>

## SEditableTextBox::SetSelectAllTextOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 466 · function

```
void SEditableTextBox::SetSelectAllTextOnCommit(TAttribute<bool> InSelectAllTextOnCommit)
```

AST · строки 466–469

```
468 Вызывает EditableText->SetSelectAllTextOnCommit(MoveTemp(InSelectAllTextOnCommit))
```

<a id="sym-1557500"></a>

## SEditableTextBox::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 471 · function

```
void SEditableTextBox::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

AST · строки 471–474

```
473 Вызывает EditableText->SetSelectWordOnMouseDoubleClick(MoveTemp(InSelectWordOnMouseDoubleClick))
```

<a id="sym-1557501"></a>

## SEditableTextBox::SetJustification

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 476 · function

```
void SEditableTextBox::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 476–479

```
478 Вызывает EditableText->SetJustification(MoveTemp(InJustification))
```

<a id="sym-1557502"></a>

## SEditableTextBox::SetAllowContextMenu

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 482 · function

```
void SEditableTextBox::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

AST · строки 482–485

```
484 Вызывает EditableText->SetAllowContextMenu(MoveTemp(InAllowContextMenu))
```

<a id="sym-1557503"></a>

## SEditableTextBox::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 487 · function

```
void SEditableTextBox::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

AST · строки 487–490

```
489 Вызывает EditableText->SetVirtualKeyboardDismissAction(MoveTemp(InVirtualKeyboardDismissAction))
```

<a id="sym-1557504"></a>

## SEditableTextBox::EnableTextInputMethodContext

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 492 · function

```
void SEditableTextBox::EnableTextInputMethodContext()
```

Передаёт управление EditableText->EnableTextInputMethodContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает EditableText->EnableTextInputMethodContext()
```

<a id="sym-1557505"></a>

## SEditableTextBox::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 498 · function

```
TSharedRef<FSlateAccessibleWidget> SEditableTextBox::CreateAccessibleWidget()
```

AST · строки 498–501

```
500 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleEditableTextBox(SharedThis(this)))
```

<a id="sym-1557506"></a>

## SEditableTextBox::GetDefaultAccessibleText

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 503 · function

```
TOptional<FText> SEditableTextBox::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

AST · строки 503–512

```
507 Если (EditableText.IsValid())
509   Возвращает EditableText->GetHintText()
511 Возвращает TOptional<FText>()
```

<a id="sym-1557507"></a>

## SEditableTextBox::OnEditableTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 515 · function

```
void SEditableTextBox::OnEditableTextChanged(const FText & InText)
```

AST · строки 515–534

```
517 Вызывает OnTextChanged.ExecuteIfBound(InText)
519 Объявляет — const int32 MaximumLengthValue = MaximumLength.Get();
520 Если (OnVerifyTextChanged.IsBound() || MaximumLengthValue >= 0)
522   Объявляет — FText OutErrorMessage;
523   Если (!FTextEditHelper::VerifyTextLength(InText, OutErrorMessage, MaximumLengthValue) || (OnVerifyTextChanged.IsBound() && !OnVerifyTextChanged.Execute(InText, OutErrorMessage)))
527     Вызывает SetError(OutErrorMessage)
529   Иначе
531     Вызывает SetError(FText::GetEmpty())
```

<a id="sym-1557508"></a>

## SEditableTextBox::OnEditableTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 536 · function

```
void SEditableTextBox::OnEditableTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 536–554

```
538 Объявляет — FText OutErrorMessage;
539 Если (!FTextEditHelper::VerifyTextLength(InText, OutErrorMessage, MaximumLength.Get(0)) || (OnVerifyTextChanged.IsBound() && !OnVerifyTextChanged.Execute(InText, OutErrorMessage)))
543   Если (InCommitType == ETextCommit::OnEnter)
545     Вызывает SetError(OutErrorMessage)
547   Завершает вызов без значения
551 Вызывает SetError(FText::GetEmpty())
553 Вызывает OnTextCommitted.ExecuteIfBound(InText, InCommitType)
```

<a id="sym-1557509"></a>

## SEditableTextBox::OnEditableTextCursorMovedWithSelection

Source/Runtime/Slate/Private/Widgets/Input/SEditableTextBox.cpp, строка 556 · function

```
void SEditableTextBox::OnEditableTextCursorMovedWithSelection(const FTextLocation & InLocation,const FTextSelection & TextSelection)
```

Передаёт управление OnCursorMovedWithSelection.ExecuteIfBound с аргументами InLocation, TextSelection. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает OnCursorMovedWithSelection.ExecuteIfBound(InLocation, TextSelection)
```

<a id="sym-1557510"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 12 · function

```
SLATE_IMPLEMENT_WIDGET(SExpandableButton)
```

Границы Ctags · строки 12–20

```
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, IsExpanded, EInvalidateWidgetReason::Paint) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SExpandableButton&>(Widget).UpdateVisibility(); }))
```

<a id="sym-1557511"></a>

## SLATE_IMPLEMENT_WIDGET::__anon9e6d6e830102

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 17 · function

```
SLATE_IMPLEMENT_WIDGET::__anon9e6d6e830102(SWidget& Widget)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — []
18 Вызывает static_cast<SExpandableButton&>(Widget).UpdateVisibility()
```

<a id="sym-1557512"></a>

## SExpandableButton::SExpandableButton

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 22 · function

```
SExpandableButton::SExpandableButton()
```

AST · строки 22–24

```
23 Инициализирует — : IsExpanded(*this, false)
24 Пустое тело функции.
```

<a id="sym-1557513"></a>

## SExpandableButton::GetCollapsedVisibility

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 26 · function

```
EVisibility SExpandableButton::GetCollapsedVisibility() const
```

AST · строки 26–29

```
28 Возвращает IsExpanded.Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1557514"></a>

## SExpandableButton::GetExpandedVisibility

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 31 · function

```
EVisibility SExpandableButton::GetExpandedVisibility() const
```

AST · строки 31–34

```
33 Возвращает IsExpanded.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1557515"></a>

## SExpandableButton::Construct

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 36 · function

```
void SExpandableButton::Construct(const FArguments & InArgs)
```

AST · строки 36–113

```
38 Вызывает IsExpanded.Assign(*this, InArgs._IsExpanded)
39 Записывает в ExpandedChildContent значение InArgs._ExpandedChildContent.Widget
42 Объявляет — TSharedRef<SWidget> CollapsedButtonContent = (InArgs._CollapsedButtonContent.Widget == SNullWidget::NullWidget) ? StaticCastSharedRef<SWidget>( SNew(STextBlock) .Text( InArgs._CollapsedText ) ) : InArgs._CollapsedButtonContent.Widget;
47 Объявляет — TSharedRef<SWidget> ExpandedButtonContent = (InArgs._ExpandedButtonContent.Widget == SNullWidget::NullWidget) ? StaticCastSharedRef<SWidget>( SNew(STextBlock) .Text( InArgs._ExpandedText ) ) : InArgs._ExpandedButtonContent.Widget;
51 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage( FCoreStyle::Get().GetBrush( "ExpandableButton.Background" ) ) .Padding( FCoreStyle::Get().GetMargin("ExpandableButton.Padding") ) [ SNew(SHorizontalBox) // Toggle button (closed) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(ToggleButtonClosed, SButton) .VAlign(VAlign_Center) .OnClicked( InArgs._OnExpansionClicked ) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding( 0.f ) [ CollapsedButtonContent ] ] // Toggle button (expanded) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ToggleButtonExpanded, SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding( 0.f ) .VAlign(VAlign_Center) [ ExpandedButtonContent ] ] // Expansion-only box +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ InArgs._ExpandedChildContent.Widget ] // Right side of expansion arrow +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ // Close expansion button SAssignNew(CloseExpansionButton, SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding( 0.f ) .OnClicked(InArgs._OnCloseClicked) [ SNew(SImage) .Image( FCoreStyle::Get().GetBrush("ExpandableButton.CloseButton") ) ] ] ] )
112 Вызывает UpdateVisibility()
```

<a id="sym-1557516"></a>

## SExpandableButton::UpdateVisibility

Source/Runtime/Slate/Private/Widgets/Input/SExpandableButton.cpp, строка 115 · function

```
void SExpandableButton::UpdateVisibility()
```

AST · строки 115–125

```
118 Если (ExpandedChildContent)
120   Вызывает ExpandedChildContent->SetVisibility(GetExpandedVisibility())
122 Вызывает ToggleButtonClosed->SetVisibility(GetCollapsedVisibility())
123 Вызывает ToggleButtonExpanded->SetVisibility(GetExpandedVisibility())
124 Вызывает CloseExpansionButton->SetVisibility(GetExpandedVisibility())
```

<a id="sym-1557517"></a>

## SInputKeySelector::Construct

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 8 · function

```
void SInputKeySelector::Construct(const FArguments & InArgs)
```

AST · строки 8–37

```
10 Записывает в SelectedKey значение InArgs._SelectedKey
11 Записывает в KeySelectionText значение InArgs._KeySelectionText
12 Записывает в NoKeySpecifiedText значение InArgs._NoKeySpecifiedText
13 Записывает в OnKeySelected значение InArgs._OnKeySelected
14 Записывает в OnIsSelectingKeyChanged значение InArgs._OnIsSelectingKeyChanged
15 Записывает в bAllowModifierKeys значение InArgs._AllowModifierKeys
16 Записывает в bAllowGamepadKeys значение InArgs._AllowGamepadKeys
17 Записывает в bEscapeCancelsSelection значение InArgs._EscapeCancelsSelection
18 Записывает в EscapeKeys значение InArgs._EscapeKeys
19 Записывает в bIsFocusable значение InArgs._IsFocusable
21 Записывает в bIsSelectingKey значение false
23 Операция — ChildSlot [ SAssignNew(Button, SButton) .ButtonStyle(InArgs._ButtonStyle) .IsFocusable(bIsFocusable) .OnClicked(this, &SInputKeySelector::OnClicked) [ SAssignNew(TextBlock, STextBlock) .Text(this, &SInputKeySelector::GetSelectedKeyText) .TextStyle(InArgs._TextStyle) .Margin(Margin) .Justification(ETextJustify::Center) ] ]
```

<a id="sym-1557518"></a>

## SInputKeySelector::GetSelectedKeyText

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 39 · function

```
FText SInputKeySelector::GetSelectedKeyText() const
```

AST · строки 39–57

```
41 Если ( bIsSelectingKey )
43   Возвращает KeySelectionText
45 Иначе
45   Если ( SelectedKey.IsSet() )
47     Если (SelectedKey.Get().Key.IsValid())
51       Возвращает SelectedKey.Get().Key.IsModifierKey() ? SelectedKey.Get().Key.GetDisplayName() : SelectedKey.Get().GetInputText()
56 Возвращает NoKeySpecifiedText
```

<a id="sym-1557519"></a>

## SInputKeySelector::GetSelectedKey

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 59 · function

```
FInputChord SInputKeySelector::GetSelectedKey() const
```

AST · строки 59–62

```
61 Возвращает SelectedKey.IsSet() ? SelectedKey.Get() : EKeys::Invalid
```

<a id="sym-1557520"></a>

## SInputKeySelector::SetSelectedKey

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 64 · function

```
void SInputKeySelector::SetSelectedKey(TAttribute<FInputChord> InSelectedKey)
```

AST · строки 64–71

```
66 Если ( SelectedKey.IdenticalTo(InSelectedKey) == false)
68   Записывает в SelectedKey значение InSelectedKey
69   Вызывает OnKeySelected.ExecuteIfBound( SelectedKey.IsSet() ? SelectedKey.Get() : FInputChord( EKeys::Invalid ) )
```

<a id="sym-1557521"></a>

## SInputKeySelector::GetMargin

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 73 · function

```
FMargin SInputKeySelector::GetMargin() const
```

Возвращает результат Margin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Margin.Get()
```

<a id="sym-1557522"></a>

## SInputKeySelector::SetMargin

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 78 · function

```
void SInputKeySelector::SetMargin(TAttribute<FMargin> InMargin)
```

Выполняет присваивание Margin из InMargin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в Margin значение InMargin
```

<a id="sym-1557523"></a>

## SInputKeySelector::SetButtonStyle

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 83 · function

```
void SInputKeySelector::SetButtonStyle(const FButtonStyle * ButtonStyle)
```

AST · строки 83–89

```
85 Если (Button.IsValid())
87   Вызывает Button->SetButtonStyle(ButtonStyle)
```

<a id="sym-1557524"></a>

## SInputKeySelector::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 91 · function

```
void SInputKeySelector::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

AST · строки 91–97

```
93 Если (TextBlock.IsValid())
95   Вызывает TextBlock->SetTextStyle(InTextStyle)
```

<a id="sym-1557525"></a>

## SInputKeySelector::OnClicked

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 99 · function

```
FReply SInputKeySelector::OnClicked()
```

AST · строки 99–108

```
101 Если ( bIsSelectingKey == false )
103   Вызывает SetIsSelectingKey(true)
104   Возвращает FReply::Handled() .SetUserFocus(SharedThis(this), EFocusCause::SetDirectly)
107 Возвращает FReply::Handled()
```

<a id="sym-1557526"></a>

## SInputKeySelector::SelectKey

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 110 · function

```
void SInputKeySelector::SelectKey(FKey Key,bool bShiftDown,bool bControllDown,bool bAltDown,bool bCommandDown)
```

AST · строки 110–120

```
112 Объявляет — FInputChord NewSelectedKey = bAllowModifierKeys ? FInputChord( Key, bShiftDown, bControllDown, bAltDown, bCommandDown ) : FInputChord( Key );
115 Если ( SelectedKey.IsBound() == false )
117   Вызывает SelectedKey.Set( NewSelectedKey )
119 Вызывает OnKeySelected.ExecuteIfBound( NewSelectedKey )
```

<a id="sym-1557527"></a>

## SInputKeySelector::SetIsSelectingKey

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 122 · function

```
void SInputKeySelector::SetIsSelectingKey(bool bInIsSelectingKey)
```

AST · строки 122–134

```
124 Если ( bIsSelectingKey != bInIsSelectingKey )
126   Записывает в bIsSelectingKey значение bInIsSelectingKey
128   Если (Button.IsValid())
130     Вызывает Button->SetEnabled(!bIsSelectingKey)
132   Вызывает OnIsSelectingKeyChanged.ExecuteIfBound()
```

<a id="sym-1557528"></a>

## SInputKeySelector::IsEscapeKey

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 136 · function

```
bool SInputKeySelector::IsEscapeKey(const FKey & InKey) const
```

Возвращает результат EscapeKeys.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает EscapeKeys.Contains(InKey)
```

<a id="sym-1557529"></a>

## SInputKeySelector::OnPreviewKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 141 · function

```
FReply SInputKeySelector::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 141–150

```
143 Если ( bIsSelectingKey && (bAllowGamepadKeys || InKeyEvent.GetKey().IsGamepadKey() == false) )
147   Возвращает FReply::Handled()
149 Возвращает SCompoundWidget::OnPreviewKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1557530"></a>

## SInputKeySelector::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 152 · function

```
FReply SInputKeySelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 152–167

```
154 Если (!bIsSelectingKey)
156   Если (SelectedKey.IsSet() && SelectedKey.Get().Key.IsValid() && (bAllowGamepadKeys && InKeyEvent.GetKey() == EKeys::Gamepad_FaceButton_Left))
158     Вызывает SetSelectedKey(FInputChord())
159     Возвращает FReply::Handled()
161   Иначе
161     Если (Button.IsValid())
163       Возвращает Button->OnKeyDown(MyGeometry, InKeyEvent)
166 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1557531"></a>

## SInputKeySelector::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 169 · function

```
FReply SInputKeySelector::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 169–202

```
171 Объявляет — FKey KeyUp = InKeyEvent.GetKey();
172 Объявляет — EModifierKey::Type ModifierKey = EModifierKey::FromBools( InKeyEvent.IsControlDown() && KeyUp != EKeys::LeftControl && KeyUp != EKeys::RightControl, InKeyEvent.IsAltDown() && KeyUp != EKeys::LeftAlt && KeyUp != EKeys::RightAlt, InKeyEvent.IsShiftDown() && KeyUp != EKeys::LeftShift && KeyUp != EKeys::RightShift, InKeyEvent.IsCommandDown() && KeyUp != EKeys::LeftCommand && KeyUp != EKeys::RightCommand );
179 Если ( bIsSelectingKey && (bAllowGamepadKeys || KeyUp.IsGamepadKey() == false) && ( KeyUp.IsModifierKey() == false || ModifierKey == EModifierKey::None ) )
181   Вызывает SetIsSelectingKey( false )
183   Если (bEscapeCancelsSelection && (KeyUp == EKeys::Escape || IsEscapeKey(KeyUp)))
185     Возвращает FReply::Handled()
188   Вызывает SelectKey( KeyUp, (ModifierKey & EModifierKey::Shift) != EModifierKey::None, (ModifierKey & EModifierKey::Control) != EModifierKey::None, (ModifierKey & EModifierKey::Alt) != EModifierKey::None, (ModifierKey & EModifierKey::Command) != EModifierKey::None)
194   Возвращает FReply::Handled()
196 Иначе
196   Если (!bIsSelectingKey && Button.IsValid())
198     Возвращает Button->OnKeyUp(MyGeometry, InKeyEvent)
201 Возвращает SCompoundWidget::OnKeyUp( MyGeometry, InKeyEvent )
```

<a id="sym-1557532"></a>

## SInputKeySelector::OnPreviewMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 204 · function

```
FReply SInputKeySelector::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 204–214

```
206 Если ( bIsSelectingKey )
208   Вызывает SetIsSelectingKey(false)
210   Вызывает SelectKey(MouseEvent.GetEffectingButton(), false, false, false, false)
211   Возвращает FReply::Handled()
213 Возвращает SCompoundWidget::OnPreviewMouseButtonDown( MyGeometry, MouseEvent )
```

<a id="sym-1557533"></a>

## SInputKeySelector::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 216 · function

```
FReply SInputKeySelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 216–224

```
218 Если (!bIsSelectingKey && SelectedKey.IsSet() && SelectedKey.Get().Key.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
220   Вызывает SetSelectedKey(FInputChord())
221   Возвращает FReply::Handled()
223 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1557534"></a>

## SInputKeySelector::OnNavigation

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 226 · function

```
FNavigationReply SInputKeySelector::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 226–234

```
228 Если (Button.IsValid())
230   Возвращает Button->OnNavigation(MyGeometry, InNavigationEvent)
233 Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1557535"></a>

## SInputKeySelector::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 236 · function

```
void SInputKeySelector::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 236–242

```
238 Если ( bIsSelectingKey )
240   Вызывает SetIsSelectingKey(false)
```

<a id="sym-1557536"></a>

## SInputKeySelector::SetTextBlockVisibility

Source/Runtime/Slate/Private/Widgets/Input/SInputKeySelector.cpp, строка 244 · function

```
void SInputKeySelector::SetTextBlockVisibility(EVisibility InVisibility)
```

AST · строки 244–250

```
246 Если (TextBlock.IsValid())
248   Вызывает TextBlock->SetVisibility(InVisibility)
```

<a id="sym-1557537"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 29 · function

```
SLATE_IMPLEMENT_WIDGET(SMenuAnchor)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, PlacementAttribute, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 29–33

```
32 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, PlacementAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1557538"></a>

## GetMenuOffsetForPlacement

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 35 · function

```
FVector2D GetMenuOffsetForPlacement(const FGeometry & AllottedGeometry,EMenuPlacement PlacementMode,FVector2D PopupSizeLocalSpace)
```

AST · строки 35–69

```
37 Выбор ветви — switch (PlacementMode)
39   Ветка MenuPlacement_BelowAnchor
40     Возвращает FVector2D(0.0f, AllottedGeometry.GetLocalSize().Y)
41   Ветка MenuPlacement_CenteredBelowAnchor
42     Возвращает FVector2D(-((PopupSizeLocalSpace.X / 2) - (AllottedGeometry.GetLocalSize().X / 2)), AllottedGeometry.GetLocalSize().Y)
43   Ветка MenuPlacement_BelowRightAnchor
44     Возвращает FVector2D( -( PopupSizeLocalSpace.X ) + ( AllottedGeometry.GetLocalSize().X ), AllottedGeometry.GetLocalSize().Y )
45   Ветка MenuPlacement_ComboBox
46     Возвращает FVector2D(0.0f, AllottedGeometry.GetLocalSize().Y)
47   Ветка MenuPlacement_ComboBoxRight
48     Возвращает FVector2D(AllottedGeometry.GetLocalSize().X - PopupSizeLocalSpace.X, AllottedGeometry.GetLocalSize().Y)
49   Ветка MenuPlacement_MenuRight
50     Возвращает FVector2D(AllottedGeometry.GetLocalSize().X, 0.0f)
51   Ветка MenuPlacement_AboveAnchor
52     Возвращает FVector2D(0.0f, -PopupSizeLocalSpace.Y)
53   Ветка MenuPlacement_CenteredAboveAnchor
54     Возвращает FVector2D(-((PopupSizeLocalSpace.X / 2) - (AllottedGeometry.GetLocalSize().X / 2)), -PopupSizeLocalSpace.Y)
55   Ветка MenuPlacement_AboveRightAnchor
56     Возвращает FVector2D( -( PopupSizeLocalSpace.X ) + ( AllottedGeometry.GetLocalSize().X ), -PopupSizeLocalSpace.Y )
57   Ветка MenuPlacement_MenuLeft
58     Возвращает FVector2D(-PopupSizeLocalSpace.X, 0.0f)
59   Ветка MenuPlacement_Center
60     Возвращает FVector2D( -( ( PopupSizeLocalSpace.X / 2 ) - ( AllottedGeometry.GetLocalSize().X / 2 ) ), -( ( PopupSizeLocalSpace.Y / 2 ) - ( AllottedGeometry.GetLocalSize().Y / 2 ) ) )
61   Ветка MenuPlacement_RightLeftCenter
62     Возвращает FVector2D( AllottedGeometry.GetLocalSize().X, - ( ( PopupSizeLocalSpace.Y / 2 ) - ( AllottedGeometry.GetLocalSize().Y / 2 ) ) )
63   Ветка MenuPlacement_MatchBottomLeft
64     Возвращает FVector2D(0.0f, (AllottedGeometry.GetLocalSize().Y - PopupSizeLocalSpace.Y))
65   Ветка default
66     Вызывает ensureMsgf( false, TEXT("Unhandled placement mode: %d"), PlacementMode )
67     Возвращает FVector2D::ZeroVector
```

<a id="sym-1557539"></a>

## SMenuAnchor::FPopupPlacement::FPopupPlacement

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 71 · function

```
SMenuAnchor::FPopupPlacement::FPopupPlacement(const FGeometry & PlacementGeometry,const FVector2D & PopupDesiredSize,EMenuPlacement PlacementMode)
```

Границы Ctags · строки 71–79

```
74 Объявляет — const bool bIsComboBoxPopup = (PlacementMode == MenuPlacement_ComboBox || PlacementMode == MenuPlacement_ComboBoxRight);
75 Записывает в LocalPopupSize значение bIsComboBoxPopup ? FVector2D(FMath::Max(PlacementGeometry.Size.X, PopupDesiredSize.X), PopupDesiredSize.Y) : PopupDesiredSize
76 Записывает в LocalPopupOffset значение GetMenuOffsetForPlacement(PlacementGeometry, PlacementMode, LocalPopupSize)
77 Записывает в AnchorLocalSpace значение FSlateRect::FromPointAndExtent(FVector2D::ZeroVector, PlacementGeometry.GetLocalSize())
78 Записывает в Orientation значение (PlacementMode == MenuPlacement_MenuRight || PlacementMode == MenuPlacement_MenuLeft) ? Orient_Horizontal : Orient_Vertical
```

<a id="sym-1557540"></a>

## SMenuAnchor::Construct

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 88 · function

```
void SMenuAnchor::Construct(const FArguments & InArgs)
```

AST · строки 88–110

```
90 Вызывает Children.AddSlot(MoveTemp(FBasicLayoutWidgetSlot::FSlotArguments(MakeUnique<FBasicLayoutWidgetSlot>()) .Padding(InArgs._Padding) [ InArgs._Content.Widget ]))
95 Вызывает Children.AddSlot(FBasicLayoutWidgetSlot::FSlotArguments(MakeUnique<FBasicLayoutWidgetSlot>()))
97 Записывает в MenuContent значение InArgs._MenuContent
98 Записывает в WrappedContent значение InArgs._MenuContent
99 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
100 Записывает в OnMenuOpenChanged значение InArgs._OnMenuOpenChanged
101 Записывает в bFitInWindow значение InArgs._FitInWindow
102 Записывает в Method значение InArgs._Method
103 Записывает в bShouldDeferPaintingAfterWindowContent значение InArgs._ShouldDeferPaintingAfterWindowContent
104 Записывает в bUseApplicationMenuStack значение InArgs._UseApplicationMenuStack
105 Записывает в bShowMenuBackground значение InArgs._ShowMenuBackground
106 Записывает в bIsCollapsedByParent значение InArgs._IsCollapsedByParent
107 Записывает в bApplyWidgetStyleToMenu значение InArgs._ApplyWidgetStyleToMenu
109 Вызывает SetMenuPlacement(InArgs._Placement)
```

<a id="sym-1557541"></a>

## SMenuAnchor::ComputeNewWindowMenuPlacement

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 112 · function

```
FGeometry SMenuAnchor::ComputeNewWindowMenuPlacement(const FGeometry & AllottedGeometry,const FVector2D & PopupDesiredSize,EMenuPlacement PlacementMode) const
```

AST · строки 112–132

```
115 Объявляет — const FPopupPlacement PopupPlacement(AllottedGeometry, PopupDesiredSize, PlacementMode);
118 Объявляет — const bool bAutoAdjustForDPIScale = false;
121 Объявляет — const FVector2D NewPositionDesktopSpace = FSlateApplication::Get().CalculatePopupWindowPosition( TransformRect(AllottedGeometry.GetAccumulatedLayoutTransform(), PopupPlacement.AnchorLocalSpace), TransformVector(AllottedGeometry.GetAccumulatedLayoutTransform(), PopupPlacement.LocalPopupSize), bAutoAdjustForDPIScale, TransformPoint(AllottedGeometry.GetAccumulatedLayoutTransform(), PopupPlacement.LocalPopupOffset), PopupPlacement.Orientation);
129 Возвращает AllottedGeometry.MakeChild( PopupPlacement.LocalPopupSize, FSlateLayoutTransform(TransformPoint(Inverse(AllottedGeometry.GetAccumulatedLayoutTransform()), NewPositionDesktopSpace)))
```

<a id="sym-1557542"></a>

## SMenuAnchor::GetMenuContentVisibility

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 134 · function

```
EVisibility SMenuAnchor::GetMenuContentVisibility(TAttribute<EVisibility> OriginalVisibilityAttribute) const
```

AST · строки 134–159

```
136 Объявляет — FWidgetProxyHandle ProxyHandle = GetProxyHandle();
137 Если (ProxyHandle.IsValid(this))
139   Объявляет — FSlateInvalidationWidgetVisibility Visibility = ProxyHandle.GetWidgetVisibility(this);
140   Если (!Visibility.IsVisible())
142     Возвращает EVisibility::Collapsed
145 Иначе
147   Объявляет — TSharedPtr<const SWidget> Widget = AsShared();
148   Цикл с условием — while (Widget)
150     Если (!Widget->GetVisibility().IsVisible())
152       Возвращает EVisibility::Collapsed
154     Записывает в Widget значение Widget->GetParentWidget()
158 Возвращает OriginalVisibilityAttribute.Get(EVisibility::Collapsed)
```

<a id="sym-1557543"></a>

## SMenuAnchor::Tick

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 161 · function

```
void SMenuAnchor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 161–224

```
163 Объявляет — TSharedPtr<SWindow> PopupWindow = PopupWindowPtr.Pin();
164 Если ( PopupWindow.IsValid() && IsOpenViaCreatedWindow() )
167   Объявляет — const FVector2D PopupContentDesiredSize = PopupWindow->GetContent()->GetDesiredSize();
168   Объявляет — FGeometry PopupGeometry = ComputeNewWindowMenuPlacement( AllottedGeometry, PopupContentDesiredSize, PlacementAttribute.Get() );
169   Объявляет — const FVector2D NewPosition = PopupGeometry.LocalToAbsolute(FVector2D::ZeroVector);
179   Объявляет — const FVector2D NewSize = PopupGeometry.GetDrawSize() / ( AllottedGeometry.GetAccumulatedLayoutTransform().GetScale() / PopupWindow->GetLocalToWindowTransform().GetScale() );
182   Объявляет — const EMenuPlacement PlacementMode = PlacementAttribute.Get();
183   Если (PlacementMode == MenuPlacement_ComboBox)
186     Объявляет — FWindowSizeLimits SizeLimits = PopupWindow->GetSizeLimits();
187     Вызывает SizeLimits.SetMinWidth(NewSize.X)
188     Вызывает PopupWindow->SetSizeLimits(SizeLimits)
193   Вызывает PopupWindow->ReshapeWindow(NewPosition, NewSize)
195 Иначе
195   Если (PopupWindow.IsValid() && IsOpenAndReusingWindow())
201     Объявляет — const FPopupPlacement LocalPlacement(AllottedGeometry, Children[1].GetWidget()->GetDesiredSize(), PlacementAttribute.Get());
203     Объявляет — FVector2D FittedPlacement;
205     Если (bFitInWindow)
207       Объявляет — const FSlateRect WindowRectLocalSpace = TransformRect(Inverse(AllottedGeometry.GetAccumulatedLayoutTransform()), PopupWindow->GetClientRectInScreen());
208       Записывает в FittedPlacement значение ComputePopupFitInRect( LocalPlacement.AnchorLocalSpace, FSlateRect(LocalPlacement.LocalPopupOffset, LocalPlacement.LocalPopupOffset + LocalPlacement.LocalPopupSize), LocalPlacement.Orientation, WindowRectLocalSpace)
213     Иначе
215       Записывает в FittedPlacement значение LocalPlacement.LocalPopupOffset
218     Записывает в LocalPopupPosition значение FittedPlacement
219     Записывает в ScreenPopupPosition значение AllottedGeometry.GetAccumulatedLayoutTransform().TransformPoint(LocalPopupPosition)
223 Записывает в bDismissedThisTick значение false
```

<a id="sym-1557544"></a>

## SMenuAnchor::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 226 · function

```
bool SMenuAnchor::ComputeVolatility() const
```

AST · строки 226–229

```
228 Возвращает SPanel::ComputeVolatility() || IsOpen()
```

<a id="sym-1557545"></a>

## SMenuAnchor::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 231 · function

```
void SMenuAnchor::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 231–240

```
233 Вызывает ArrangeSingleChild(GSlateFlowDirection, AllottedGeometry, ArrangedChildren, Children[0], FVector2D::UnitVector)
234 Объявляет — const TSharedPtr<SWindow> PresentingWindow = PopupWindowPtr.Pin();
235 Если (IsOpenAndReusingWindow() && PresentingWindow.IsValid())
237   Объявляет — const FPopupPlacement LocalPlacement(AllottedGeometry, Children[1].GetWidget()->GetDesiredSize(), PlacementAttribute.Get());
238   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Children[1].GetWidget(), LocalPlacement.LocalPopupSize, FSlateLayoutTransform(LocalPopupPosition)))
```

<a id="sym-1557546"></a>

## SMenuAnchor::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 242 · function

```
FVector2D SMenuAnchor::ComputeDesiredSize(float) const
```

AST · строки 242–250

```
244 Объявляет — const FVector2D DesiredWidgetSize = Children[0].GetWidget()->GetDesiredSize();
249 Возвращает FVector2D(FMath::Max(DesiredWidgetSize.X, 1.0f), FMath::Max(DesiredWidgetSize.Y, 1.0f))
```

<a id="sym-1557547"></a>

## SMenuAnchor::GetChildren

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 252 · function

```
FChildren * SMenuAnchor::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 252–255

```
254 Возвращает &Children
```

<a id="sym-1557548"></a>

## SMenuAnchor::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 257 · function

```
int32 SMenuAnchor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 257–312

```
259 Объявляет — FArrangedChildren ArrangedChildren( EVisibility::Visible );
260 Вызывает ArrangeChildren( AllottedGeometry, ArrangedChildren )
263 Если ( ArrangedChildren.Num() > 0 )
265   Объявляет — const FArrangedWidget& FirstChild = ArrangedChildren[0];
270   Объявляет — const bool bHasArrangedAnchorContent = FirstChild.Widget == Children[0].GetWidget();
271   Если ( bHasArrangedAnchorContent )
273     Записывает в LayerId значение FirstChild.Widget->Paint(Args.WithNewParent(this), FirstChild.Geometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
276   Объявляет — const bool bIsOpen = IsOpen();
278   Если ( bIsOpen )
282     Объявляет — FArrangedWidget* PopupChild = nullptr;
283     Если ( bHasArrangedAnchorContent && ArrangedChildren.Num() > 1 )
285       Записывает в PopupChild значение &ArrangedChildren[1]
287     Иначе
287       Если ( !bHasArrangedAnchorContent && ArrangedChildren.Num() == 1 )
289         Записывает в PopupChild значение &ArrangedChildren[0]
292     Если ( PopupChild != nullptr )
294       Если (bShouldDeferPaintingAfterWindowContent)
296         Вызывает OutDrawElements.QueueDeferredPainting( FSlateWindowElementList::FDeferredPaint(PopupChild->Widget, Args, PopupChild->Geometry, bApplyWidgetStyleToMenu ? InWidgetStyle : FWidgetStyle(), bParentEnabled))
299       Иначе
301         Объявляет — const TSharedPtr<SWindow> PresentingWindow = PopupWindowPtr.Pin();
302         Если (PresentingWindow.IsValid())
304           Вызывает PopupChild->Widget->Paint(Args.WithNewParent(this), PopupChild->Geometry, PresentingWindow->GetClippingRectangleInWindow(), OutDrawElements, LayerId + 1, bApplyWidgetStyleToMenu ? InWidgetStyle : FWidgetStyle(), ShouldBeEnabled(bParentEnabled))
311 Возвращает LayerId
```

<a id="sym-1557549"></a>

## SMenuAnchor::IsOpenAndReusingWindow

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 314 · function

```
bool SMenuAnchor::IsOpenAndReusingWindow() const
```

AST · строки 314–317

```
316 Возвращает MethodInUse.IsSet() && MethodInUse.GetPopupMethod() == EPopupMethod::UseCurrentWindow
```

<a id="sym-1557550"></a>

## SMenuAnchor::IsOpenViaCreatedWindow

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 319 · function

```
bool SMenuAnchor::IsOpenViaCreatedWindow() const
```

AST · строки 319–322

```
321 Возвращает MethodInUse.IsSet() && MethodInUse.GetPopupMethod() == EPopupMethod::CreateNewWindow
```

<a id="sym-1557551"></a>

## SMenuAnchor::SetContent

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 324 · function

```
void SMenuAnchor::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 324–328

```
326 Вызывает Children[0].SetPadding(0.f)
327 Вызывает Children[0].AttachWidget(InContent)
```

<a id="sym-1557552"></a>

## SMenuAnchor::SetMenuContent

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 330 · function

```
void SMenuAnchor::SetMenuContent(TSharedRef<SWidget> InMenuContent)
```

AST · строки 330–334

```
332 Записывает в MenuContent значение InMenuContent
333 Записывает в WrappedContent значение InMenuContent
```

<a id="sym-1557553"></a>

## QueryPopupMethod

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 336 · function

```
FPopupMethodReply QueryPopupMethod(const FWidgetPath & PathToQuery)
```

AST · строки 336–348

```
338 Цикл — for (int32 WidgetIndex = PathToQuery.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
340   Объявляет — FPopupMethodReply PopupMethod = PathToQuery.Widgets[WidgetIndex].Widget->OnQueryPopupMethod();
341   Если (PopupMethod.IsEventHandled())
343     Возвращает PopupMethod
347 Возвращает FPopupMethodReply::UseMethod(EPopupMethod::CreateNewWindow)
```

<a id="sym-1557554"></a>

## SMenuAnchor::SetIsOpen

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 350 · function

```
void SMenuAnchor::SetIsOpen(bool InIsOpen,const bool bFocusMenu,const int32 FocusUserIndex)
```

AST · строки 350–619

```
353 Если ( IsOpen() != InIsOpen )
355   Если ( InIsOpen )
357     Если ( OnGetMenuContent.IsBound() )
359       Вызывает SetMenuContent(OnGetMenuContent.Execute())
362     Если ( MenuContent.IsValid() )
365       Если ( OnMenuOpenChanged.IsBound() )
367         Вызывает OnMenuOpenChanged.Execute(true)
373       Объявляет — FWidgetPath MyWidgetPath;
374       Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(AsShared(), MyWidgetPath)
375       Если (MyWidgetPath.IsValid())
377         Объявляет — const FGeometry& MyGeometry = MyWidgetPath.Widgets.Last().Geometry;
378         Объявляет — const float LayoutScaleMultiplier = MyGeometry.GetAccumulatedLayoutTransform().GetScale();
380         Вызывает SlatePrepass(LayoutScaleMultiplier)
383         Объявляет — TSharedRef< SWidget > MenuContentRef = MenuContent.ToSharedRef();
384         Вызывает MenuContentRef->SlatePrepass(LayoutScaleMultiplier)
388         Объявляет — const FVector2D DesiredContentSize = MenuContentRef->GetDesiredSize();
389         Объявляет — const EMenuPlacement PlacementMode = PlacementAttribute.Get();
391         Объявляет — const FVector2D NewPosition = FVector2D(MyGeometry.AbsolutePosition);
392         Объявляет — FVector2D NewWindowSize = DesiredContentSize;
394         Объявляет — FPopupTransitionEffect TransitionEffect( FPopupTransitionEffect::None );
395         Если ( PlacementMode == MenuPlacement_ComboBox || PlacementMode == MenuPlacement_ComboBoxRight )
397           Записывает в TransitionEffect значение FPopupTransitionEffect( FPopupTransitionEffect::ComboButton )
398           Записывает в NewWindowSize значение FVector2D( FMath::Max( MyGeometry.Size.X, DesiredContentSize.X ), DesiredContentSize.Y )
400         Иначе
400           Если ( PlacementMode == MenuPlacement_BelowAnchor )
402             Записывает в TransitionEffect значение FPopupTransitionEffect( FPopupTransitionEffect::TopMenu )
404           Иначе
404             Если ( PlacementMode == MenuPlacement_MenuRight )
406               Записывает в TransitionEffect значение FPopupTransitionEffect( FPopupTransitionEffect::SubMenu )
407               Записывает в NewWindowSize значение MyGeometry.GetAbsoluteSize()
410         Записывает в MethodInUse значение Method.IsSet() ? FPopupMethodReply::UseMethod(Method.GetValue()) : QueryPopupMethod(MyWidgetPath)
415         Если (bUseApplicationMenuStack)
417           Если (MethodInUse.GetPopupMethod() == EPopupMethod::CreateNewWindow)
420             Объявляет — TSharedPtr<IMenu> NewMenu = FSlateApplication::Get().PushMenu(AsShared(), MyWidgetPath, MenuContentRef, NewPosition, TransitionEffect, bFocusMenu, NewWindowSize, MethodInUse.GetPopupMethod(), bIsCollapsedByParent, FocusUserIndex);
422             Если (ensure(NewMenu.IsValid()))
424               Ветка препроцессора — #if WITH_EDITOR
426                 Если (!NewMenu->GetOwnedWindow().IsValid())
428                   Вызывает UE_LOGF(LogSlate, Error, "!NewMenu->GetOwnedWindow().IsValid(), WidgetPath:\n%ls", *MyWidgetPath.ToString())
430                   Объявляет — static const FName SMultiBoxWidgetTypeName = "SMultiBoxWidget";
431                   Цикл — for (int32 WidgetIndex = MyWidgetPath.Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
433                     Если (MyWidgetPath.Widgets[WidgetIndex].Widget->GetType() == SMultiBoxWidgetTypeName)
435                       Объявляет — TSharedRef<SMultiBoxWidget> MultiBoxWidget = StaticCastSharedRef<SMultiBoxWidget>(MyWidgetPath.Widgets[WidgetIndex].Widget);
436                       Объявляет — TSharedRef<const FMultiBox> MultiBox = MultiBoxWidget->GetMultiBox();
437                       Объявляет — FString BlockText;
438                       Объявляет — const TArray< TSharedRef< const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
439                       Цикл — for (int32 BlockIndex = 0; BlockIndex < Blocks.Num(); ++BlockIndex)
441                         Объявляет — const bool bIsFinalBlock = (BlockIndex == (Blocks.Num() - 1));
442                         Объявляет — const TSharedRef< const FMultiBlock >& Block = Blocks[BlockIndex];
443                         Обновляет BlockText операцией += с FString::Printf(TEXT("%s (%d)%s"), *Block->GetExtensionHook().ToString(), (int32)Block->GetType(), bIsFinalBlock ? TEXT("") : TEXT(", "))
445                       Вызывает UE_LOGF(LogSlate, Error, " Blocks: %ls", *BlockText)
446                       Выходит из ближайшего цикла или switch — break;
450                   Вызывает UE_LOGF(LogSlate, Error, " MenuContentRef: %ls", *MenuContentRef->ToString())
454               Вызывает NewMenu->GetContent()->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SMenuAnchor::GetMenuContentVisibility, AccessWidgetVisibilityAttribute(NewMenu->GetContent().ToSharedRef()) ))
459               Если (NewMenu->GetOwnedWindow().IsValid())
461                 Записывает в PopupMenuPtr значение NewMenu
462                 Вызывает NewMenu->GetOnMenuDismissed().AddSP(this, &SMenuAnchor::OnMenuClosed)
463                 Записывает в PopupWindowPtr значение NewMenu->GetOwnedWindow()
465               Иначе
467                 Вызывает UE_LOGF(LogSlate, Error, " Menu '%ls' could not open '%ls'", *ToString(), *MenuContentRef->ToString())
468                 Если (TSharedPtr<IMenu> Pinned = PopupMenuPtr.Pin())
470                   Вызывает Pinned->Dismiss()
473                 Вызывает ResetPopupMenuContent()
477           Иначе
481             Вызывает ensure(MethodInUse.GetPopupMethod() == EPopupMethod::UseCurrentWindow)
485             Записывает в PopupWindowPtr значение MyWidgetPath.GetDeepestWindow()
487             Если (bFocusMenu)
489               Вызывает FSlateApplication::Get().ReleaseAllPointerCapture(FocusUserIndex)
492             Объявляет — TSharedRef<SMenuAnchor> SharedThis = StaticCastSharedRef<SMenuAnchor>(AsShared());
494             Объявляет — TSharedPtr<IMenu> NewMenu = FSlateApplication::Get().PushHostedMenu( SharedThis, MyWidgetPath, SharedThis, MenuContentRef, WrappedContent, TransitionEffect, MethodInUse.GetShouldThrottle(), bIsCollapsedByParent);
497             Записывает в PopupMenuPtr значение NewMenu
498             Вызывает check(NewMenu.IsValid())
500             Вызывает check(WrappedContent.IsValid())
502             Операция — Children[1] [ WrappedContent.ToSharedRef() ]
507             Если (bFocusMenu)
509               Вызывает FSlateApplication::Get().SetUserFocus(FocusUserIndex, MenuContentRef, EFocusCause::SetDirectly)
513         Иначе
517           Если (MethodInUse.GetPopupMethod() == EPopupMethod::CreateNewWindow)
520             Объявляет — const EWindowTransparency Transparency(EWindowTransparency::PerWindow);
522             Объявляет — FSlateRect Anchor(NewPosition, NewPosition + MyGeometry.GetLocalSize());
523             Объявляет — EOrientation Orientation = (TransitionEffect.SlideDirection == FPopupTransitionEffect::SubMenu) ? Orient_Horizontal : Orient_Vertical;
526             Вызывает MenuContentRef->SlatePrepass(FSlateApplication::Get().GetApplicationScale())
528             Объявляет — FVector2D ExpectedSize = MenuContentRef->GetDesiredSize();
531             Объявляет — const bool bAutoAdjustForDPIScale = false;
533             Объявляет — const FVector2D ScreenPosition = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, ExpectedSize, bAutoAdjustForDPIScale, FVector2D::ZeroVector, Orientation);
536             Если (bFocusMenu)
538               Вызывает FSlateApplication::Get().ReleaseAllPointerCapture(FocusUserIndex)
542             Объявляет — TSharedRef<SWindow> NewMenuWindow = SNew(SWindow) .Type(EWindowType::Menu) .IsPopupWindow(true) .SizingRule(ESizingRule::Autosized) .ScreenPosition(ScreenPosition) .AutoCenter(EAutoCenter::None) .ClientSize(ExpectedSize) .InitialOpacity(1.0f) .SupportsTransparency(Transparency) .FocusWhenFirstShown(bFocusMenu) .ActivationPolicy(bFocusMenu ? EWindowActivationPolicy::Always : EWindowActivationPolicy::Never) [ MenuContentRef ];
557             Если (bFocusMenu)
560               Вызывает NewMenuWindow->SetWidgetToFocusOnActivate(MenuContentRef)
563             Объявляет — TSharedPtr<IMenu> NewMenu = MakeShareable(new FMenuInWindow(NewMenuWindow, MenuContentRef, bIsCollapsedByParent));
564             Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewMenuWindow, MyWidgetPath.GetWindow(), true)
566             Записывает в PopupMenuPtr значение OwnedMenuPtr = NewMenu
567             Вызывает check(NewMenu.IsValid())
568             Вызывает NewMenu->GetOnMenuDismissed().AddSP(this, &SMenuAnchor::OnMenuClosed)
569             Записывает в PopupWindowPtr значение NewMenuWindow
571           Иначе
575             Вызывает ensure(MethodInUse.GetPopupMethod() == EPopupMethod::UseCurrentWindow)
576             Записывает в PopupWindowPtr значение MyWidgetPath.GetWindow()
578             Если (bFocusMenu)
580               Вызывает FSlateApplication::Get().ReleaseAllPointerCapture(FocusUserIndex)
583             Объявляет — TSharedRef<SMenuAnchor> SharedThis = StaticCastSharedRef<SMenuAnchor>(AsShared());
584             Объявляет — TSharedPtr<IMenu> NewMenu = MakeShareable(new FMenuInHostWidget(SharedThis, MenuContentRef, bIsCollapsedByParent));
586             Записывает в PopupMenuPtr значение OwnedMenuPtr = NewMenu
587             Вызывает check(NewMenu.IsValid())
590             Операция — Children[1] [ MenuContentRef ]
595             Если (bFocusMenu)
597               Вызывает FSlateApplication::Get().SetUserFocus(FocusUserIndex, MenuContentRef, EFocusCause::SetDirectly)
600             Вызывает OpenApplicationMenus.Add(NewMenu)
606     Вызывает Invalidate(EInvalidateWidget::ChildOrder | EInvalidateWidget::Volatility)
608   Иначе
611     Если (PopupMenuPtr.IsValid())
613       Вызывает PopupMenuPtr.Pin()->Dismiss()
616     Вызывает ResetPopupMenuContent()
```

<a id="sym-1557555"></a>

## SMenuAnchor::OnMenuClosed

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 621 · function

```
void SMenuAnchor::OnMenuClosed(TSharedRef<IMenu> InMenu)
```

AST · строки 621–636

```
623 Записывает в bDismissedThisTick значение true
625 Вызывает ResetPopupMenuContent()
627 Если (OnMenuOpenChanged.IsBound())
629   Вызывает OnMenuOpenChanged.Execute(false)
632 Если ( OnGetMenuContent.IsBound() )
634   Вызывает SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-1557556"></a>

## SMenuAnchor::ResetPopupMenuContent

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 638 · function

```
void SMenuAnchor::ResetPopupMenuContent()
```

AST · строки 638–653

```
640 Записывает в MethodInUse значение FPopupMethodReply::Unhandled()
641 Вызывает PopupMenuPtr.Reset()
642 Вызывает OwnedMenuPtr.Reset()
643 Вызывает PopupWindowPtr.Reset()
647 Операция — Children[1] [ SNullWidget::NullWidget ]
652 Вызывает Invalidate(EInvalidateWidget::ChildOrder | EInvalidateWidget::Volatility)
```

<a id="sym-1557557"></a>

## SMenuAnchor::IsOpen

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 655 · function

```
bool SMenuAnchor::IsOpen() const
```

AST · строки 655–658

```
657 Возвращает MethodInUse.IsSet() && PopupMenuPtr.IsValid()
```

<a id="sym-1557558"></a>

## SMenuAnchor::ShouldOpenDueToClick

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 660 · function

```
bool SMenuAnchor::ShouldOpenDueToClick() const
```

AST · строки 660–663

```
662 Возвращает !IsOpen() && !bDismissedThisTick
```

<a id="sym-1557559"></a>

## SMenuAnchor::GetMenuPosition

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 665 · function

```
FVector2D SMenuAnchor::GetMenuPosition() const
```

AST · строки 665–679

```
667 Объявляет — FVector2D Pos(0,0);
669 Если (IsOpenViaCreatedWindow() && PopupWindowPtr.IsValid())
671   Записывает в Pos значение PopupWindowPtr.Pin()->GetPositionInScreen()
673 Иначе
673   Если (IsOpenAndReusingWindow() && PopupMenuPtr.IsValid())
675     Записывает в Pos значение ScreenPopupPosition
678 Возвращает Pos
```

<a id="sym-1557560"></a>

## SMenuAnchor::SetMenuPlacement

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 681 · function

```
void SMenuAnchor::SetMenuPlacement(TAttribute<EMenuPlacement> InMenuPlacement)
```

AST · строки 681–684

```
683 Вызывает PlacementAttribute.Assign(*this, MoveTemp(InMenuPlacement))
```

<a id="sym-1557561"></a>

## SMenuAnchor::SetFitInWindow

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 686 · function

```
void SMenuAnchor::SetFitInWindow(bool bFit)
```

AST · строки 686–693

```
688 Если (bFitInWindow != bFit)
690   Записывает в bFitInWindow значение bFit
691   Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1557562"></a>

## SMenuAnchor::HasOpenSubMenus

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 695 · function

```
bool SMenuAnchor::HasOpenSubMenus() const
```

AST · строки 695–704

```
697 Объявляет — bool Result = false;
698 Если (PopupMenuPtr.IsValid())
700   Записывает в Result значение FSlateApplication::Get().HasOpenSubMenus(PopupMenuPtr.Pin())
703 Возвращает Result
```

<a id="sym-1557563"></a>

## SMenuAnchor::GetMenuWindow

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 706 · function

```
TSharedPtr<SWindow> SMenuAnchor::GetMenuWindow() const
```

AST · строки 706–709

```
708 Возвращает IsOpen() ? PopupWindowPtr.Pin() : TSharedPtr<SWindow>()
```

<a id="sym-1557564"></a>

## SMenuAnchor::OnMenuDismissed

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 711 · function

```
void SMenuAnchor::OnMenuDismissed()
```

AST · строки 711–717

```
713 Если (PopupMenuPtr.IsValid())
715   Вызывает OnMenuClosed(PopupMenuPtr.Pin().ToSharedRef())
```

<a id="sym-1557565"></a>

## SMenuAnchor::UsingApplicationMenuStack

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 719 · function

```
bool SMenuAnchor::UsingApplicationMenuStack() const
```

AST · строки 719–722

```
721 Возвращает bUseApplicationMenuStack
```

<a id="sym-1557566"></a>

## SMenuAnchor::DismissAllApplicationMenus

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 724 · function

```
void SMenuAnchor::DismissAllApplicationMenus()
```

AST · строки 724–735

```
726 Цикл — for (int32 i = 0; i < OpenApplicationMenus.Num(); ++i)
728   Объявляет — TSharedPtr<IMenu> Iter = OpenApplicationMenus[i].IsValid() ? OpenApplicationMenus[i].Pin() : nullptr;
729   Если (Iter.IsValid() && Iter->UsingApplicationMenuStack())
731     Вызывает Iter->Dismiss()
732     Вызывает OpenApplicationMenus.RemoveAtSwap(i--)
```

<a id="sym-1557567"></a>

## SMenuAnchor::SMenuAnchor

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 737 · function

```
SMenuAnchor::SMenuAnchor()
```

AST · строки 737–747

```
738 Инициализирует — : MenuContent( SNullWidget::NullWidget ) , WrappedContent(SNullWidget::NullWidget) , bDismissedThisTick( false ) , Method() , MethodInUse() , LocalPopupPosition( FVector2D::ZeroVector ) , Children(this) , PlacementAttribute(*this)
746 Пустое тело функции.
```

<a id="sym-1557568"></a>

## SMenuAnchor::~SMenuAnchor

Source/Runtime/Slate/Private/Widgets/Input/SMenuAnchor.cpp, строка 749 · function

```
SMenuAnchor::~SMenuAnchor()
```

AST · строки 749–775

```
751 Если (PopupMenuPtr.IsValid())
753   Вызывает PopupMenuPtr.Pin()->Dismiss()
756   Если (!bDismissedThisTick)
758     Записывает в bDismissedThisTick значение true
760     Если (SMenuAnchor_CVars::bExecuteOnMenuOpenChangedInDestructor)
762       Если (OnMenuOpenChanged.IsBound())
764         Вызывает OnMenuOpenChanged.Execute(false)
771 Вызывает PopupMenuPtr.Reset()
772 Вызывает OwnedMenuPtr.Reset()
773 Вызывает PopupWindowPtr.Reset()
774 Записывает в MethodInUse значение FPopupMethodReply::Unhandled()
```

<a id="sym-1557569"></a>

## __anonaffad40e0111::AsWidgetRef

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 16 · function

```
TSharedRef<SWidget> __anonaffad40e0111::AsWidgetRef(const TSharedPtr<SWidget> & InWidget)
```

AST · строки 16–26

```
18 Если ( InWidget.IsValid() )
20   Возвращает InWidget.ToSharedRef()
22 Иначе
24   Возвращает SNullWidget::NullWidget
```

<a id="sym-1557570"></a>

## SMultiLineEditableTextBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 34 · function

```
void SMultiLineEditableTextBox::Construct(const FArguments & InArgs)
```

AST · строки 34–178

```
36 Вызывает check (InArgs._Style)
38 Записывает в PaddingOverride значение InArgs._Padding
39 Записывает в HScrollBarPaddingOverride значение InArgs._HScrollBarPadding
40 Записывает в VScrollBarPaddingOverride значение InArgs._VScrollBarPadding
41 Записывает в FontOverride значение InArgs._Font
42 Записывает в ForegroundColorOverride значение InArgs._ForegroundColor
43 Записывает в BackgroundColorOverride значение InArgs._BackgroundColor
44 Записывает в MaximumLength значение InArgs._MaximumLength
45 Записывает в ReadOnlyForegroundColorOverride значение InArgs._ReadOnlyForegroundColor
46 Записывает в FocusedForegroundColorOverride значение InArgs._FocusedForegroundColor
47 Записывает в bSelectWordOnMouseDoubleClick значение InArgs._SelectWordOnMouseDoubleClick
49 Записывает в OnTextChanged значение InArgs._OnTextChanged
50 Записывает в OnVerifyTextChanged значение InArgs._OnVerifyTextChanged
51 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
53 Записывает в bHasExternalHScrollBar значение InArgs._HScrollBar.IsValid()
54 Записывает в HScrollBar значение InArgs._HScrollBar
55 Если (!HScrollBar.IsValid())
58   Записывает в HScrollBar значение SNew(SScrollBar) .Style(&InArgs._Style->ScrollBarStyle) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(InArgs._AlwaysShowScrollbars) .Thickness(FVector2D(9.0f, 9.0f))
65 Записывает в bHasExternalVScrollBar значение InArgs._VScrollBar.IsValid()
66 Записывает в VScrollBar значение InArgs._VScrollBar
67 Если (!VScrollBar.IsValid())
70   Записывает в VScrollBar значение SNew(SScrollBar) .Style(&InArgs._Style->ScrollBarStyle) .Orientation(Orient_Vertical) .AlwaysShowScrollbar(InArgs._AlwaysShowScrollbars) .Thickness(FVector2D(9.0f, 9.0f))
77 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( this, &SMultiLineEditableTextBox::DetermineBorderImage ) .BorderBackgroundColor( this, &SMultiLineEditableTextBox::DetermineBackgroundColor ) .ForegroundColor( this, &SMultiLineEditableTextBox::DetermineForegroundColor ) .Padding( this, &SMultiLineEditableTextBox::DeterminePadding ) [ SAssignNew( Box, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillHeight(1) [ SAssignNew( EditableText, SMultiLineEditableText ) .Text( InArgs._Text ) .HintText( InArgs._HintText ) .SearchText( InArgs._SearchText ) .TextStyle( &InArgs._Style->TextStyle ) .Marshaller( InArgs._Marshaller ) .Font( this, &SMultiLineEditableTextBox::DetermineFont ) .IsReadOnly( InArgs._IsReadOnly ) .AllowMultiLine( InArgs._AllowMultiLine ) .OnContextMenuOpening( InArgs._OnContextMenuOpening ) .OnIsTypedCharValid( InArgs._OnIsTypedCharValid ) .OnBeginTextEdit( InArgs._OnBeginTextEdit ) .OnTextChanged(this, &SMultiLineEditableTextBox::OnEditableTextChanged) .OnTextCommitted(this, &SMultiLineEditableTextBox::OnEditableTextCommitted) .OnCursorMoved( InArgs._OnCursorMoved ) .ContextMenuExtender( InArgs._ContextMenuExtender ) .CreateSlateTextLayout( InArgs._CreateSlateTextLayout ) .Justification(InArgs._Justification) .RevertTextOnEscape(InArgs._RevertTextOnEscape) .SelectAllTextWhenFocused(InArgs._SelectAllTextWhenFocused) .SelectWordOnMouseDoubleClick(InArgs._SelectWordOnMouseDoubleClick) .ClearTextSelectionOnFocusLoss(InArgs._ClearTextSelectionOnFocusLoss) .ClearKeyboardFocusOnCommit(InArgs._ClearKeyboardFocusOnCommit) .LineHeightPercentage(InArgs._LineHeightPercentage) .Margin(InArgs._Margin) .WrapTextAt(InArgs._WrapTextAt) .AutoWrapText(InArgs._AutoWrapText) .WrappingPolicy(InArgs._WrappingPolicy) .HScrollBar(HScrollBar) .VScrollBar(VScrollBar) .OnHScrollBarUserScrolled(InArgs._OnHScrollBarUserScrolled) .OnVScrollBarUserScrolled(InArgs._OnVScrollBarUserScrolled) .OnKeyCharHandler(InArgs._OnKeyCharHandler) .OnKeyDownHandler(InArgs._OnKeyDownHandler) .ModiferKeyForNewLine(InArgs._ModiferKeyForNewLine) .VirtualKeyboardOptions( InArgs._VirtualKeyboardOptions ) .VirtualKeyboardTrigger( InArgs._VirtualKeyboardTrigger ) .VirtualKeyboardDismissAction( InArgs._VirtualKeyboardDismissAction ) .TextShapingMethod(InArgs._TextShapingMethod) .TextFlowDirection(InArgs._TextFlowDirection) .AllowContextMenu(InArgs._AllowContextMenu) .OverflowPolicy(InArgs._OverflowPolicy) .FontFacesLoadingPaintPolicy(InArgs._FontFacesLoadingPaintPolicy) .OnAllFontFacesFinishLoading(InArgs._OnAllFontFacesFinishLoading) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(HScrollBarPaddingBox, SBox) .Padding( this, &SMultiLineEditableTextBox::DetermineHScrollBarPadding ) [ AsWidgetRef( HScrollBar ) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(VScrollBarPaddingBox, SBox) .Padding( this, &SMultiLineEditableTextBox::DetermineVScrollBarPadding ) [ AsWidgetRef( VScrollBar ) ] ] ] )
165 Вызывает SetStyle(InArgs._Style)
167 Записывает в ErrorReporting значение InArgs._ErrorReporting
168 Если ( ErrorReporting.IsValid() )
170   Операция — Box->AddSlot() .AutoWidth() .Padding(3,0) [ ErrorReporting->AsWidget() ]
```

<a id="sym-1557571"></a>

## SMultiLineEditableTextBox::GetCurrentTextLine

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 180 · function

```
void SMultiLineEditableTextBox::GetCurrentTextLine(FString & OutTextLine) const
```

Передаёт управление EditableText->GetCurrentTextLine с аргументами OutTextLine. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает EditableText->GetCurrentTextLine(OutTextLine)
```

<a id="sym-1557572"></a>

## SMultiLineEditableTextBox::SetStyle

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 185 · function

```
void SMultiLineEditableTextBox::SetStyle(const FEditableTextBoxStyle * InStyle)
```

AST · строки 185–215

```
187 Если (InStyle)
189   Записывает в Style значение InStyle
191 Иначе
193   Объявляет — FArguments Defaults;
194   Записывает в Style значение Defaults._Style
197 Вызывает check(Style)
199 Если (!bHasExternalHScrollBar && HScrollBar.IsValid())
201   Вызывает HScrollBar->SetStyle(&Style->ScrollBarStyle)
204 Если (!bHasExternalVScrollBar && VScrollBar.IsValid())
206   Вызывает VScrollBar->SetStyle(&Style->ScrollBarStyle)
209 Записывает в BorderImageNormal значение &Style->BackgroundImageNormal
210 Записывает в BorderImageHovered значение &Style->BackgroundImageHovered
211 Записывает в BorderImageFocused значение &Style->BackgroundImageFocused
212 Записывает в BorderImageReadOnly значение &Style->BackgroundImageReadOnly
214 Вызывает SetTextStyle(&Style->TextStyle)
```

<a id="sym-1557573"></a>

## SMultiLineEditableTextBox::SetTextStyle

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 217 · function

```
void SMultiLineEditableTextBox::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

Передаёт управление EditableText->SetTextStyle с аргументами InTextStyle. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает EditableText->SetTextStyle(InTextStyle)
```

<a id="sym-1557574"></a>

## SMultiLineEditableTextBox::DeterminePadding

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 222 · function

```
FMargin SMultiLineEditableTextBox::DeterminePadding() const
```

AST · строки 222–226

```
224 Вызывает check(Style)
225 Возвращает PaddingOverride.IsSet() ? PaddingOverride.Get() : Style->Padding
```

<a id="sym-1557575"></a>

## SMultiLineEditableTextBox::DetermineHScrollBarPadding

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 228 · function

```
FMargin SMultiLineEditableTextBox::DetermineHScrollBarPadding() const
```

AST · строки 228–232

```
230 Вызывает check(Style)
231 Возвращает HScrollBarPaddingOverride.IsSet() ? HScrollBarPaddingOverride.Get() : Style->HScrollBarPadding
```

<a id="sym-1557576"></a>

## SMultiLineEditableTextBox::DetermineVScrollBarPadding

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 234 · function

```
FMargin SMultiLineEditableTextBox::DetermineVScrollBarPadding() const
```

AST · строки 234–238

```
236 Вызывает check(Style)
237 Возвращает VScrollBarPaddingOverride.IsSet() ? VScrollBarPaddingOverride.Get() : Style->VScrollBarPadding
```

<a id="sym-1557577"></a>

## SMultiLineEditableTextBox::DetermineFont

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 240 · function

```
FSlateFontInfo SMultiLineEditableTextBox::DetermineFont() const
```

AST · строки 240–243

```
242 Возвращает FontOverride.IsSet() ? FontOverride.Get() : Style->TextStyle.Font
```

<a id="sym-1557578"></a>

## SMultiLineEditableTextBox::DetermineBackgroundColor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 245 · function

```
FSlateColor SMultiLineEditableTextBox::DetermineBackgroundColor() const
```

AST · строки 245–249

```
247 Вызывает check(Style)
248 Возвращает BackgroundColorOverride.IsSet() ? BackgroundColorOverride.Get() : Style->BackgroundColor
```

<a id="sym-1557579"></a>

## SMultiLineEditableTextBox::DetermineForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 251 · function

```
FSlateColor SMultiLineEditableTextBox::DetermineForegroundColor() const
```

AST · строки 251–314

```
253 Вызывает check(Style)
255 Объявляет — FSlateColor Result = FSlateColor::UseStyle();
257 Если (EditableText->IsTextReadOnly())
259   Если (ReadOnlyForegroundColorOverride.IsSet())
261     Записывает в Result значение ReadOnlyForegroundColorOverride.Get()
263   Иначе
263     Если (ForegroundColorOverride.IsSet())
265       Записывает в Result значение ForegroundColorOverride.Get()
268   Если (Result == FSlateColor::UseStyle())
270     Возвращает Style->ReadOnlyForegroundColor
272   Иначе
274     Возвращает Result
277 Иначе
277   Если (HasKeyboardFocus())
279     Если (FocusedForegroundColorOverride.IsSet())
281       Записывает в Result значение FocusedForegroundColorOverride.Get()
283     Иначе
283       Если (ForegroundColorOverride.IsSet())
285         Записывает в Result значение ForegroundColorOverride.Get()
288     Если (Result == FSlateColor::UseStyle())
290       Возвращает Style->FocusedForegroundColor
292     Иначе
294       Возвращает Result
297   Иначе
299     Если (ForegroundColorOverride.IsSet())
301       Записывает в Result значение ForegroundColorOverride.Get()
304     Если (Result == FSlateColor::UseStyle())
306       Возвращает Style->ForegroundColor
308     Иначе
310       Возвращает Result
```

<a id="sym-1557580"></a>

## SMultiLineEditableTextBox::SetText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 316 · function

```
void SMultiLineEditableTextBox::SetText(TAttribute<FText> InNewText)
```

AST · строки 316–319

```
318 Вызывает EditableText->SetText(MoveTemp(InNewText))
```

<a id="sym-1557581"></a>

## SMultiLineEditableTextBox::SetHintText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 321 · function

```
void SMultiLineEditableTextBox::SetHintText(TAttribute<FText> InHintText)
```

AST · строки 321–324

```
323 Вызывает EditableText->SetHintText(MoveTemp(InHintText))
```

<a id="sym-1557582"></a>

## SMultiLineEditableTextBox::SetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 326 · function

```
void SMultiLineEditableTextBox::SetSearchText(TAttribute<FText> InSearchText)
```

AST · строки 326–329

```
328 Вызывает EditableText->SetSearchText(MoveTemp(InSearchText))
```

<a id="sym-1557583"></a>

## SMultiLineEditableTextBox::GetSearchText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 331 · function

```
FText SMultiLineEditableTextBox::GetSearchText() const
```

Возвращает результат EditableText->GetSearchText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает EditableText->GetSearchText()
```

<a id="sym-1557584"></a>

## SMultiLineEditableTextBox::SetTextBoxForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 336 · function

```
void SMultiLineEditableTextBox::SetTextBoxForegroundColor(TAttribute<FSlateColor> InForegroundColor)
```

AST · строки 336–339

```
338 Записывает в ForegroundColorOverride значение MoveTemp(InForegroundColor)
```

<a id="sym-1557585"></a>

## SMultiLineEditableTextBox::SetTextBoxBackgroundColor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 341 · function

```
void SMultiLineEditableTextBox::SetTextBoxBackgroundColor(TAttribute<FSlateColor> InBackgroundColor)
```

AST · строки 341–344

```
343 Записывает в BackgroundColorOverride значение MoveTemp(InBackgroundColor)
```

<a id="sym-1557586"></a>

## SMultiLineEditableTextBox::SetReadOnlyForegroundColor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 346 · function

```
void SMultiLineEditableTextBox::SetReadOnlyForegroundColor(TAttribute<FSlateColor> InReadOnlyForegroundColor)
```

AST · строки 346–349

```
348 Записывает в ReadOnlyForegroundColorOverride значение MoveTemp(InReadOnlyForegroundColor)
```

<a id="sym-1557587"></a>

## SMultiLineEditableTextBox::SetMaximumLength

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 351 · function

```
void SMultiLineEditableTextBox::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

AST · строки 351–354

```
353 Записывает в MaximumLength значение MoveTemp(InMaximumLength)
```

<a id="sym-1557588"></a>

## SMultiLineEditableTextBox::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 356 · function

```
void SMultiLineEditableTextBox::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

AST · строки 356–359

```
358 Вызывает EditableText->SetSelectWordOnMouseDoubleClick(MoveTemp(InSelectWordOnMouseDoubleClick))
```

<a id="sym-1557589"></a>

## SMultiLineEditableTextBox::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 361 · function

```
void SMultiLineEditableTextBox::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

Передаёт управление EditableText->SetTextShapingMethod с аргументами InTextShapingMethod. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает EditableText->SetTextShapingMethod(InTextShapingMethod)
```

<a id="sym-1557590"></a>

## SMultiLineEditableTextBox::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 366 · function

```
void SMultiLineEditableTextBox::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

Передаёт управление EditableText->SetTextFlowDirection с аргументами InTextFlowDirection. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает EditableText->SetTextFlowDirection(InTextFlowDirection)
```

<a id="sym-1557591"></a>

## SMultiLineEditableTextBox::SetWrapTextAt

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 371 · function

```
void SMultiLineEditableTextBox::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

AST · строки 371–374

```
373 Вызывает EditableText->SetWrapTextAt(MoveTemp(InWrapTextAt))
```

<a id="sym-1557592"></a>

## SMultiLineEditableTextBox::SetAutoWrapText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 376 · function

```
void SMultiLineEditableTextBox::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

AST · строки 376–379

```
378 Вызывает EditableText->SetAutoWrapText(MoveTemp(InAutoWrapText))
```

<a id="sym-1557593"></a>

## SMultiLineEditableTextBox::SetWrappingPolicy

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 381 · function

```
void SMultiLineEditableTextBox::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

AST · строки 381–384

```
383 Вызывает EditableText->SetWrappingPolicy(MoveTemp(InWrappingPolicy))
```

<a id="sym-1557594"></a>

## SMultiLineEditableTextBox::SetLineHeightPercentage

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 386 · function

```
void SMultiLineEditableTextBox::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

AST · строки 386–389

```
388 Вызывает EditableText->SetLineHeightPercentage(MoveTemp(InLineHeightPercentage))
```

<a id="sym-1557595"></a>

## SMultiLineEditableTextBox::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 391 · function

```
void SMultiLineEditableTextBox::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

AST · строки 391–394

```
393 Вызывает EditableText->SetApplyLineHeightToBottomLine(MoveTemp(InApplyLineHeightToBottomLine))
```

<a id="sym-1557596"></a>

## SMultiLineEditableTextBox::SetMargin

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 396 · function

```
void SMultiLineEditableTextBox::SetMargin(TAttribute<FMargin> InMargin)
```

AST · строки 396–399

```
398 Вызывает EditableText->SetMargin(MoveTemp(InMargin))
```

<a id="sym-1557597"></a>

## SMultiLineEditableTextBox::SetJustification

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 401 · function

```
void SMultiLineEditableTextBox::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

AST · строки 401–404

```
403 Вызывает EditableText->SetJustification(MoveTemp(InJustification))
```

<a id="sym-1557598"></a>

## SMultiLineEditableTextBox::SetOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 406 · function

```
void SMultiLineEditableTextBox::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

Передаёт управление EditableText->SetOverflowPolicy с аргументами InOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает EditableText->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1557599"></a>

## SMultiLineEditableTextBox::SetAllowContextMenu

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 411 · function

```
void SMultiLineEditableTextBox::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

AST · строки 411–414

```
413 Вызывает EditableText->SetAllowContextMenu(MoveTemp(InAllowContextMenu))
```

<a id="sym-1557600"></a>

## SMultiLineEditableTextBox::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 416 · function

```
void SMultiLineEditableTextBox::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

AST · строки 416–419

```
418 Вызывает EditableText->SetVirtualKeyboardDismissAction(MoveTemp(InVirtualKeyboardDismissAction))
```

<a id="sym-1557601"></a>

## SMultiLineEditableTextBox::SetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 421 · function

```
void SMultiLineEditableTextBox::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

AST · строки 421–424

```
423 Вызывает EditableText->SetIsReadOnly(MoveTemp(InIsReadOnly))
```

<a id="sym-1557602"></a>

## SMultiLineEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 426 · function

```
void SMultiLineEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Передаёт управление EditableText->SetFontFacesLoadingPaintPolicy с аргументами InFontFacesLoadingPaintPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает EditableText->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1557603"></a>

## SMultiLineEditableTextBox::SetError

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 431 · function

```
void SMultiLineEditableTextBox::SetError(const FText & InError)
```

AST · строки 431–434

```
433 Вызывает SetError( InError.ToString() )
```

<a id="sym-1557604"></a>

## SMultiLineEditableTextBox::SetError

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 436 · function

```
void SMultiLineEditableTextBox::SetError(const FString & InError)
```

AST · строки 436–472

```
438 Объявляет — const bool bHaveError = !InError.IsEmpty();
440 Если (!ErrorReporting)
444   Если (!bHaveError && !HasActiveTimers())
446     Завершает вызов без значения
448   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateLambda([this, InError](double, float) { if (!ErrorReporting) // SetError might have been called a few times, so ErrorReporting might be set { // No error reporting was specified; make a default one TSharedPtr<SPopupErrorText> ErrorTextWidget; Box->AddSlot() .AutoWidth() .Padding(3,0) [ SAssignNew( ErrorTextWidget, SPopupErrorText ) ]; ErrorReporting = ErrorTextWidget; } SetError(InError); return EActiveTimerReturnType::Stop; }) )
467   Завершает вызов без значения
470 Вызывает ErrorReporting->AsWidget()->SetVisibility(bHaveError ? EVisibility::Visible : EVisibility::Collapsed)
471 Вызывает ErrorReporting->SetError(InError)
```

<a id="sym-1557605"></a>

## SMultiLineEditableTextBox::SetError::__anonaffad40e0202

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 450 · function

```
SMultiLineEditableTextBox::SetError::__anonaffad40e0202(double, float)
```

Лямбда AST · строки 450–465

```
449 Захват лямбды — [this, InError]
451 Если (!ErrorReporting)
454   Объявляет — TSharedPtr<SPopupErrorText> ErrorTextWidget;
455   Операция — Box->AddSlot() .AutoWidth() .Padding(3,0) [ SAssignNew( ErrorTextWidget, SPopupErrorText ) ]
461   Записывает в ErrorReporting значение ErrorTextWidget
463 Вызывает SetError(InError)
464 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1557606"></a>

## SMultiLineEditableTextBox::HasError

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 474 · function

```
bool SMultiLineEditableTextBox::HasError() const
```

AST · строки 474–477

```
476 Возвращает ErrorReporting && ErrorReporting->HasError()
```

<a id="sym-1557607"></a>

## SMultiLineEditableTextBox::DetermineBorderImage

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 480 · function

```
const FSlateBrush * SMultiLineEditableTextBox::DetermineBorderImage() const
```

AST · строки 480–501

```
482 Если ( EditableText->IsTextReadOnly() )
484   Возвращает BorderImageReadOnly
486 Иначе
486   Если ( EditableText->HasKeyboardFocus() )
488     Возвращает BorderImageFocused
490   Иначе
492     Если ( EditableText->IsHovered() )
494       Возвращает BorderImageHovered
496     Иначе
498       Возвращает BorderImageNormal
```

<a id="sym-1557608"></a>

## SMultiLineEditableTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 503 · function

```
bool SMultiLineEditableTextBox::SupportsKeyboardFocus() const
```

AST · строки 503–506

```
505 Возвращает StaticCastSharedPtr<SWidget>(EditableText)->SupportsKeyboardFocus()
```

<a id="sym-1557609"></a>

## SMultiLineEditableTextBox::HasKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 508 · function

```
bool SMultiLineEditableTextBox::HasKeyboardFocus() const
```

AST · строки 508–512

```
511 Возвращает SBorder::HasKeyboardFocus() || EditableText->HasKeyboardFocus()
```

<a id="sym-1557610"></a>

## SMultiLineEditableTextBox::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 514 · function

```
FReply SMultiLineEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 514–525

```
516 Объявляет — FReply Reply = FReply::Handled();
518 Если ( InFocusEvent.GetCause() != EFocusCause::Cleared )
521   Вызывает Reply.SetUserFocus(EditableText.ToSharedRef(), InFocusEvent.GetCause())
524 Возвращает Reply
```

<a id="sym-1557611"></a>

## SMultiLineEditableTextBox::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 527 · function

```
FReply SMultiLineEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 527–538

```
529 Объявляет — FKey Key = InKeyEvent.GetKey();
531 Если (Key == EKeys::Escape && EditableText->HasKeyboardFocus())
534   Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Cleared)
537 Возвращает FReply::Unhandled()
```

<a id="sym-1557612"></a>

## SMultiLineEditableTextBox::AnyTextSelected

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 540 · function

```
bool SMultiLineEditableTextBox::AnyTextSelected() const
```

Возвращает результат EditableText->AnyTextSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает EditableText->AnyTextSelected()
```

<a id="sym-1557613"></a>

## SMultiLineEditableTextBox::SelectAllText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 545 · function

```
void SMultiLineEditableTextBox::SelectAllText()
```

Передаёт управление EditableText->SelectAllText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает EditableText->SelectAllText()
```

<a id="sym-1557614"></a>

## SMultiLineEditableTextBox::ClearSelection

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 550 · function

```
void SMultiLineEditableTextBox::ClearSelection()
```

Передаёт управление EditableText->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает EditableText->ClearSelection()
```

<a id="sym-1557615"></a>

## SMultiLineEditableTextBox::GetSelectedText

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 555 · function

```
FText SMultiLineEditableTextBox::GetSelectedText() const
```

Возвращает результат EditableText->GetSelectedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает EditableText->GetSelectedText()
```

<a id="sym-1557616"></a>

## SMultiLineEditableTextBox::InsertTextAtCursor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 560 · function

```
void SMultiLineEditableTextBox::InsertTextAtCursor(const FText & InText)
```

Передаёт управление EditableText->InsertTextAtCursor с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает EditableText->InsertTextAtCursor(InText)
```

<a id="sym-1557617"></a>

## SMultiLineEditableTextBox::InsertTextAtCursor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 565 · function

```
void SMultiLineEditableTextBox::InsertTextAtCursor(const FString & InString)
```

Передаёт управление EditableText->InsertTextAtCursor с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает EditableText->InsertTextAtCursor(InString)
```

<a id="sym-1557618"></a>

## SMultiLineEditableTextBox::InsertRunAtCursor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 570 · function

```
void SMultiLineEditableTextBox::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

AST · строки 570–573

```
572 Вызывает EditableText->InsertRunAtCursor(MoveTemp(InRun))
```

<a id="sym-1557619"></a>

## SMultiLineEditableTextBox::GoTo

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 575 · function

```
void SMultiLineEditableTextBox::GoTo(const FTextLocation & NewLocation)
```

Передаёт управление EditableText->GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает EditableText->GoTo(NewLocation)
```

<a id="sym-1557620"></a>

## SMultiLineEditableTextBox::ScrollTo

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 580 · function

```
void SMultiLineEditableTextBox::ScrollTo(const FTextLocation & NewLocation)
```

Передаёт управление EditableText->ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает EditableText->ScrollTo(NewLocation)
```

<a id="sym-1557621"></a>

## SMultiLineEditableTextBox::ApplyToSelection

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 585 · function

```
void SMultiLineEditableTextBox::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

Передаёт управление EditableText->ApplyToSelection с аргументами InRunInfo, InStyle. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает EditableText->ApplyToSelection(InRunInfo, InStyle)
```

<a id="sym-1557622"></a>

## SMultiLineEditableTextBox::BeginSearch

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 590 · function

```
void SMultiLineEditableTextBox::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase,const bool InReverse)
```

Передаёт управление EditableText->BeginSearch с аргументами InSearchText, InSearchCase, InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает EditableText->BeginSearch(InSearchText, InSearchCase, InReverse)
```

<a id="sym-1557623"></a>

## SMultiLineEditableTextBox::AdvanceSearch

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 595 · function

```
void SMultiLineEditableTextBox::AdvanceSearch(const bool InReverse)
```

Передаёт управление EditableText->AdvanceSearch с аргументами InReverse. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает EditableText->AdvanceSearch(InReverse)
```

<a id="sym-1557624"></a>

## SMultiLineEditableTextBox::GetRunUnderCursor

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 600 · function

```
TSharedPtr<const IRun> SMultiLineEditableTextBox::GetRunUnderCursor() const
```

Возвращает результат EditableText->GetRunUnderCursor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает EditableText->GetRunUnderCursor()
```

<a id="sym-1557625"></a>

## SMultiLineEditableTextBox::GetSelectedRuns

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 605 · function

```
TArray<TSharedRef<const IRun>> SMultiLineEditableTextBox::GetSelectedRuns() const
```

Возвращает результат EditableText->GetSelectedRuns без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает EditableText->GetSelectedRuns()
```

<a id="sym-1557626"></a>

## SMultiLineEditableTextBox::GetCursorLocation

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 610 · function

```
FTextLocation SMultiLineEditableTextBox::GetCursorLocation() const
```

Возвращает результат EditableText->GetCursorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает EditableText->GetCursorLocation()
```

<a id="sym-1557627"></a>

## SMultiLineEditableTextBox::GetHScrollBar

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 615 · function

```
TSharedPtr<const SScrollBar> SMultiLineEditableTextBox::GetHScrollBar() const
```

Возвращает результат EditableText->GetHScrollBar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает EditableText->GetHScrollBar()
```

<a id="sym-1557628"></a>

## SMultiLineEditableTextBox::GetVScrollBar

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 620 · function

```
TSharedPtr<const SScrollBar> SMultiLineEditableTextBox::GetVScrollBar() const
```

Возвращает результат EditableText->GetVScrollBar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает EditableText->GetVScrollBar()
```

<a id="sym-1557629"></a>

## SMultiLineEditableTextBox::Refresh

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 625 · function

```
void SMultiLineEditableTextBox::Refresh()
```

Возвращает результат EditableText->Refresh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает EditableText->Refresh()
```

<a id="sym-1557630"></a>

## SMultiLineEditableTextBox::SetOnKeyCharHandler

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 630 · function

```
void SMultiLineEditableTextBox::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

AST · строки 630–633

```
632 Вызывает EditableText->SetOnKeyCharHandler(MoveTemp(InOnKeyCharHandler))
```

<a id="sym-1557631"></a>

## SMultiLineEditableTextBox::SetOnKeyDownHandler

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 635 · function

```
void SMultiLineEditableTextBox::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

AST · строки 635–638

```
637 Вызывает EditableText->SetOnKeyDownHandler(MoveTemp(InOnKeyDownHandler))
```

<a id="sym-1557632"></a>

## SMultiLineEditableTextBox::ForceScroll

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 640 · function

```
void SMultiLineEditableTextBox::ForceScroll(int32 UserIndex,float ScrollAxisMagnitude)
```

Передаёт управление EditableText->ForceScroll с аргументами UserIndex, ScrollAxisMagnitude. Сам вызов записан как отдельная инструкция.

AST · строки 640–643

```
642 Вызывает EditableText->ForceScroll(UserIndex, ScrollAxisMagnitude)
```

<a id="sym-1557633"></a>

## SMultiLineEditableTextBox::OnEditableTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 645 · function

```
void SMultiLineEditableTextBox::OnEditableTextChanged(const FText & InText)
```

AST · строки 645–664

```
647 Вызывает OnTextChanged.ExecuteIfBound(InText)
649 Объявляет — const int32 MaximumLengthValue = MaximumLength.Get();
650 Если (OnVerifyTextChanged.IsBound() || MaximumLengthValue >= 0)
652   Объявляет — FText OutErrorMessage;
653   Если (!FTextEditHelper::VerifyTextLength(InText, OutErrorMessage, MaximumLengthValue) || (OnVerifyTextChanged.IsBound() && !OnVerifyTextChanged.Execute(InText, OutErrorMessage)))
657     Вызывает SetError(OutErrorMessage)
659   Иначе
661     Вызывает SetError(FText::GetEmpty())
```

<a id="sym-1557634"></a>

## SMultiLineEditableTextBox::OnEditableTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SMultiLineEditableTextBox.cpp, строка 666 · function

```
void SMultiLineEditableTextBox::OnEditableTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 666–684

```
668 Объявляет — FText OutErrorMessage;
669 Если (!FTextEditHelper::VerifyTextLength(InText, OutErrorMessage, MaximumLength.Get()) || (OnVerifyTextChanged.IsBound() && !OnVerifyTextChanged.Execute(InText, OutErrorMessage)))
673   Если (InCommitType == ETextCommit::OnEnter)
675     Вызывает SetError(OutErrorMessage)
677   Завершает вызов без значения
681 Вызывает SetError(FText::GetEmpty())
683 Вызывает OnTextCommitted.ExecuteIfBound(InText, InCommitType)
```

<a id="sym-1557635"></a>

## SSearchBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 11 · function

```
void SSearchBox::Construct(const FArguments & InArgs)
```

AST · строки 11–182

```
13 Вызывает check(InArgs._Style)
15 Записывает в SearchResultData значение InArgs._SearchResultData
16 Записывает в bIsSearching значение InArgs._IsSearching
17 Записывает в OnSearchDelegate значение InArgs._OnSearch
18 Записывает в OnTextChangedDelegate значение InArgs._OnTextChanged
19 Записывает в OnTextCommittedDelegate значение InArgs._OnTextCommitted
20 Записывает в DelayChangeNotificationsWhileTyping значение InArgs._DelayChangeNotificationsWhileTyping
21 Записывает в DelayChangeNotificationsWhileTypingSeconds значение InArgs._DelayChangeNotificationsWhileTypingSeconds
23 Записывает в InactiveFont значение InArgs._Style->TextBoxStyle.TextStyle.Font
24 Записывает в ActiveFont значение InArgs._Style->ActiveFontInfo
26 Вызывает SEditableTextBox::Construct( SEditableTextBox::FArguments() .Style( &InArgs._Style->TextBoxStyle ) .Font( this, &SSearchBox::GetWidgetFont ) .Text( InArgs._InitialText.Get() ) .HintText( InArgs._HintText ) .SelectAllTextWhenFocused( InArgs._SelectAllTextWhenFocused ) .RevertTextOnEscape( true ) .ClearKeyboardFocusOnCommit( false ) .OnTextChanged( this, &SSearchBox::HandleTextChanged ) .OnTextCommitted( this, &SSearchBox::HandleTextCommitted ) .OnBeginTextEdit(InArgs._OnBeginTextEdit) .OnVerifyTextChanged( InArgs._OnVerifyTextChanged ) .MinDesiredWidth( InArgs._MinDesiredWidth ) .OnKeyDownHandler( InArgs._OnKeyDownHandler ) )
43 Объявляет — int32 SlotIndex = InArgs._Style->bLeftAlignSearchResultButtons ? 0 : Box->NumSlots();
46 Операция — Box->InsertSlot(SlotIndex++) .AutoWidth() .Padding(0, 0, 2, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCircularThrobber) .Radius(9.0f) .Visibility(this, &SSearchBox::GetIsSearchingThrobberVisibility) .ToolTipText(NSLOCTEXT("SearchBox", "Searching", "Searching...")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
60 Если (OnSearchDelegate.IsBound())
62   Объявляет — FMargin SearchResultPadding = InArgs._Style->bLeftAlignSearchResultButtons ? FMargin(5, 0, 2, 0) : FMargin(2, 0, 2, 0);
65   Операция — Box->InsertSlot(SlotIndex++) .AutoWidth() .Padding(SearchResultPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SSearchBox::GetSearchResultDataVisibility) .Text(this, &SSearchBox::GetSearchResultText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
78   Операция — Box->InsertSlot(SlotIndex++) .AutoWidth() .Padding(InArgs._Style->ImagePadding) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding( FMargin(5, 0) ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked( this, &SSearchBox::OnClickedSearch, SSearchBox::Previous ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) .Visibility(this, &SSearchBox::GetSearchResultNavigationButtonVisibility) [ SNew(SImage) .Image( &InArgs._Style->UpArrowImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) .DesiredSizeOverride( InArgs._Style->ImageSizeOverride ) ] ]
101   Операция — Box->InsertSlot(SlotIndex++) .AutoWidth() .Padding(InArgs._Style->ImagePadding) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding( FMargin(5, 0) ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked( this, &SSearchBox::OnClickedSearch, SSearchBox::Next ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable(false) .Visibility(this, &SSearchBox::GetSearchResultNavigationButtonVisibility) [ SNew(SImage) .Image( &InArgs._Style->DownArrowImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) .DesiredSizeOverride( InArgs._Style->ImageSizeOverride ) ] ]
126 Объявляет — int GlassImageSlotIndex = InArgs._Style->bLeftAlignGlassImageAndClearButton ? 0 : Box->NumSlots();
128 Если (InArgs._Style->bLeftAlignSearchResultButtons == InArgs._Style->bLeftAlignGlassImageAndClearButton)
131   Записывает в GlassImageSlotIndex значение SlotIndex
134 Объявляет — const int32 ClearButtonIndex = GlassImageSlotIndex + 1;
136 Операция — Box->InsertSlot(GlassImageSlotIndex) .AutoWidth() .Padding(InArgs._Style->ImagePadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &SSearchBox::GetSearchGlassVisibility) .Image(&InArgs._Style->GlassImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(InArgs._Style->ImageSizeOverride) ]
150 Операция — Box->InsertSlot(ClearButtonIndex) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &SSearchBox::GetXVisibility) .ButtonStyle(FAppStyle::Get(), "ThinHoverOnlyButton") .ContentPadding(InArgs._Style->ImagePadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSearchBox::OnClearSearch) .AddMetaData<FTagMetaData>(TEXT("SearchClearButton")) // Allow the button to steal focus so that the search text will be automatically committed. Afterwards focus will be returned to the text box. // If the user is keyboard-centric, they'll "ctrl+a, delete" to clear the search .IsFocusable(true) [ SNew(SImage) .Image(&InArgs._Style->ClearImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(InArgs._Style->ImageSizeOverride) ] ]
176 Операция — Box->AddSlot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2d(7,0)) ]
```

<a id="sym-1557636"></a>

## SSearchBox::TriggerOnTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 184 · function

```
EActiveTimerReturnType SSearchBox::TriggerOnTextChanged(double,float,FText NewText)
```

AST · строки 184–191

```
187 Вызывает ActiveTimerHandle.Reset()
189 Вызывает OnTextChangedDelegate.ExecuteIfBound( NewText )
190 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1557637"></a>

## SSearchBox::HandleTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 193 · function

```
void SSearchBox::HandleTextChanged(const FText & NewText)
```

AST · строки 193–209

```
196 Если ( ActiveTimerHandle.IsValid() )
198   Вызывает UnRegisterActiveTimer( ActiveTimerHandle.Pin().ToSharedRef() )
201 Если ( DelayChangeNotificationsWhileTyping.Get() && HasKeyboardFocus() )
203   Записывает в ActiveTimerHandle значение RegisterActiveTimer( DelayChangeNotificationsWhileTypingSeconds.Get(), FWidgetActiveTimerDelegate::CreateSP( this, &SSearchBox::TriggerOnTextChanged, NewText ) )
205 Иначе
207   Вызывает OnTextChangedDelegate.ExecuteIfBound( NewText )
```

<a id="sym-1557638"></a>

## SSearchBox::HandleTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 211 · function

```
void SSearchBox::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 211–223

```
213 Если ( ActiveTimerHandle.IsValid() )
215   Вызывает UnRegisterActiveTimer( ActiveTimerHandle.Pin().ToSharedRef() )
219   Вызывает OnTextChangedDelegate.ExecuteIfBound(NewText)
222 Вызывает OnTextCommittedDelegate.ExecuteIfBound( NewText, CommitType )
```

<a id="sym-1557639"></a>

## SSearchBox::GetSearchResultText

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 225 · function

```
FText SSearchBox::GetSearchResultText() const
```

AST · строки 225–237

```
227 Объявляет — TOptional<FSearchResultData> CurrentSearchResultData = SearchResultData.Get();
228 Если (CurrentSearchResultData.IsSet())
230   Возвращает FText::Format(NSLOCTEXT("SearchBox", "SearchResultFormat", "{0} / {1}"), CurrentSearchResultData.GetValue().CurrentSearchResultIndex, CurrentSearchResultData.GetValue().NumSearchResults)
233 Иначе
235   Возвращает FText()
```

<a id="sym-1557640"></a>

## SSearchBox::GetSearchResultNavigationButtonVisibility

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 239 · function

```
EVisibility SSearchBox::GetSearchResultNavigationButtonVisibility() const
```

AST · строки 239–251

```
241 Если (SearchResultData.IsBound())
243   Возвращает SearchResultData.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed
247 Иначе
249   Возвращает EVisibility::Visible
```

<a id="sym-1557641"></a>

## SSearchBox::GetXVisibility

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 253 · function

```
EVisibility SSearchBox::GetXVisibility() const
```

AST · строки 253–258

```
255 Возвращает (EditableText->GetText().IsEmpty()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1557642"></a>

## SSearchBox::GetSearchResultDataVisibility

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 260 · function

```
EVisibility SSearchBox::GetSearchResultDataVisibility() const
```

AST · строки 260–265

```
262 Возвращает SearchResultData.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1557643"></a>

## SSearchBox::GetIsSearchingThrobberVisibility

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 267 · function

```
EVisibility SSearchBox::GetIsSearchingThrobberVisibility() const
```

AST · строки 267–272

```
269 Возвращает (bIsSearching.Get()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1557644"></a>

## SSearchBox::GetSearchGlassVisibility

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 274 · function

```
EVisibility SSearchBox::GetSearchGlassVisibility() const
```

AST · строки 274–279

```
276 Возвращает (EditableText->GetText().IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1557645"></a>

## SSearchBox::OnClickedSearch

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 281 · function

```
FReply SSearchBox::OnClickedSearch(SSearchBox::SearchDirection Direction)
```

AST · строки 281–285

```
283 Вызывает OnSearchDelegate.ExecuteIfBound(Direction)
284 Возвращает FReply::Handled()
```

<a id="sym-1557646"></a>

## SSearchBox::OnClearSearch

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 287 · function

```
FReply SSearchBox::OnClearSearch()
```

AST · строки 287–297

```
293 Вызывает this->SetText( FText::GetEmpty() )
296 Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-1557647"></a>

## SSearchBox::GetWidgetFont

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 299 · function

```
FSlateFontInfo SSearchBox::GetWidgetFont() const
```

AST · строки 299–302

```
301 Возвращает EditableText->GetText().IsEmpty() ? InactiveFont : ActiveFont
```

<a id="sym-1557648"></a>

## SSearchBox::GetSelection

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 304 · function

```
FTextSelection SSearchBox::GetSelection() const
```

Возвращает результат EditableText->GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает EditableText->GetSelection()
```

<a id="sym-1557649"></a>

## SSearchBox::SelectText

Source/Runtime/Slate/Private/Widgets/Input/SSearchBox.cpp, строка 309 · function

```
void SSearchBox::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

Передаёт управление EditableText->SelectText с аргументами InSelectionStart, InCursorLocation. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает EditableText->SelectText(InSelectionStart, InCursorLocation)
```

<a id="sym-1557650"></a>

## SSearchableComboBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 9 · function

```
void SSearchableComboBox::Construct(const FArguments & InArgs)
```

AST · строки 9–107

```
11 Вызывает check(InArgs._ComboBoxStyle)
13 Записывает в ItemStyle значение InArgs._ItemStyle
14 Записывает в MenuRowPadding значение InArgs._ComboBoxStyle->MenuRowPadding
17 Объявляет — const FComboButtonStyle& OurComboButtonStyle = InArgs._ComboBoxStyle->ComboButtonStyle;
18 Объявляет — const FButtonStyle* const OurButtonStyle = InArgs._ButtonStyle ? InArgs._ButtonStyle : &OurComboButtonStyle.ButtonStyle;
20 Записывает в this->OnComboBoxOpening значение InArgs._OnComboBoxOpening
21 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
22 Записывает в this->bAlwaysSelectItem значение InArgs._bAlwaysSelectItem
23 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
25 Записывает в OptionsSource значение InArgs._OptionsSource
26 Записывает в CustomScrollbar значение InArgs._CustomScrollbar
28 Вызывает FilteredOptionsSource.Append(*OptionsSource)
30 Объявляет — TAttribute<EVisibility> SearchVisibility = InArgs._SearchVisibility;
31 Объявляет — const EVisibility CurrentSearchVisibility = SearchVisibility.Get();
33 Объявляет — TSharedRef<SWidget> ComboBoxMenuContent = SNew(SBox) .MaxDesiredHeight(InArgs._MaxListHeight) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(this->SearchField, SEditableTextBox) .HintText(LOCTEXT("Search", "Search")) .OnTextChanged(this, &SSearchableComboBox::OnSearchTextChanged) .OnTextCommitted(this, &SSearchableComboBox::OnSearchTextCommitted) .Visibility(SearchVisibility) ] + SVerticalBox::Slot() [ SAssignNew(this->ComboListView, SComboListType) .ListItemsSource(&FilteredOptionsSource) .OnGenerateRow(this, &SSearchableComboBox::GenerateMenuItemRow) .OnSelectionChanged(this, &SSearchableComboBox::OnSelectionChanged_Internal) .OnKeyDownHandler(this, &SSearchableComboBox::OnKeyDownHandler) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(InArgs._CustomScrollbar) ] ];
62 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
63 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
65   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SSearchableComboBox", "ContentWarning", "No Content Provided")) .ColorAndOpacity(FLinearColor::Red)
71 Вызывает SComboButton::Construct(SComboButton::FArguments() .ComboButtonStyle(&OurComboButtonStyle) .ButtonStyle(OurButtonStyle) .Method(InArgs._Method) .ButtonContent() [ ButtonContent.ToSharedRef() ] .MenuContent() [ ComboBoxMenuContent ] .HasDownArrow(InArgs._HasDownArrow) .ContentPadding(InArgs._ContentPadding) .ForegroundColor(InArgs._ForegroundColor) .OnMenuOpenChanged(this, &SSearchableComboBox::OnMenuOpenChanged) .IsFocusable(true) )
90 Если (CurrentSearchVisibility == EVisibility::Visible)
92   Вызывает SetMenuContentWidgetToFocus(SearchField)
94 Иначе
96   Вызывает SetMenuContentWidgetToFocus(ComboListView)
101 Записывает в SelectedItem значение InArgs._InitiallySelectedItem
102 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
104   Вызывает ComboListView->Private_SetItemSelection(SelectedItem, true)
```

<a id="sym-1557651"></a>

## SSearchableComboBox::ClearSelection

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 109 · function

```
void SSearchableComboBox::ClearSelection()
```

AST · строки 109–113

```
111 Вызывает ComboListView->ClearSelection()
112 Записывает в SelectedItem значение nullptr
```

<a id="sym-1557652"></a>

## SSearchableComboBox::SetSelectedItem

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 115 · function

```
void SSearchableComboBox::SetSelectedItem(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 115–125

```
117 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(InSelectedItem))
119   Вызывает ComboListView->SetSelection(InSelectedItem, InSelectInfo)
121 Иначе
123   Вызывает ComboListView->SetSelection(SelectedItem, InSelectInfo)
```

<a id="sym-1557653"></a>

## SSearchableComboBox::GetSelectedItem

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 127 · function

```
TSharedPtr<FString> SSearchableComboBox::GetSelectedItem()
```

AST · строки 127–130

```
129 Возвращает SelectedItem
```

<a id="sym-1557654"></a>

## SSearchableComboBox::RefreshOptions

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 132 · function

```
void SSearchableComboBox::RefreshOptions()
```

AST · строки 132–166

```
135 Вызывает FilteredOptionsSource.Reset()
137 Если (SearchText.IsEmpty())
139   Вызывает FilteredOptionsSource.Append(*OptionsSource)
141 Иначе
143   Объявляет — TArray<FString> SearchTokens;
144   Вызывает SearchText.ToString().ParseIntoArrayWS(SearchTokens)
146   Перебор — for (const TSharedPtr<FString>& Option : *OptionsSource)
148     Объявляет — bool bAllTokensMatch = true;
149     Перебор — for (const FString& SearchToken : SearchTokens)
151       Если (Option->Find(SearchToken, ESearchCase::Type::IgnoreCase) == INDEX_NONE)
153         Записывает в bAllTokensMatch значение false
154         Выходит из ближайшего цикла или switch — break;
158     Если (bAllTokensMatch)
160       Вызывает FilteredOptionsSource.Add(Option)
165 Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-1557655"></a>

## SSearchableComboBox::SetOptionsSource

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 168 · function

```
void SSearchableComboBox::SetOptionsSource(const TArray<TSharedPtr<FString>> * InOptionsSource)
```

AST · строки 168–174

```
170 Записывает в OptionsSource значение InOptionsSource
172 Вызывает FilteredOptionsSource.Empty()
173 Вызывает FilteredOptionsSource.Append(*OptionsSource)
```

<a id="sym-1557656"></a>

## SSearchableComboBox::GenerateMenuItemRow

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 176 · function

```
TSharedRef<ITableRow> SSearchableComboBox::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 176–195

```
178 Если (OnGenerateWidget.IsBound())
180   Возвращает SNew(SComboRow<TSharedPtr<FString>>, OwnerTable) .Style(ItemStyle) .Padding(MenuRowPadding) [ OnGenerateWidget.Execute(InItem) ]
187 Иначе
189   Возвращает SNew(SComboRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock).Text(NSLOCTEXT("SlateCore", "ComboBoxMissingOnGenerateWidgetMethod", "Please provide a .OnGenerateWidget() handler.")) ]
```

<a id="sym-1557657"></a>

## SSearchableComboBox::OnMenuOpenChanged

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 197 · function

```
void SSearchableComboBox::OnMenuOpenChanged(bool bOpen)
```

AST · строки 197–218

```
199 Если (bOpen == false)
201   Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
204     Вызывает ComboListView->SetSelection(SelectedItem, ESelectInfo::OnNavigation)
208   Вызывает FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { TSharedRef<SWidget> ThisRef = this->AsShared(); if (User.IsWidgetInFocusPath(this->ComboListView)) { User.SetFocus(ThisRef); } })
```

<a id="sym-1557658"></a>

## SSearchableComboBox::OnMenuOpenChanged::__anon2b5378760102

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 209 · function

```
SSearchableComboBox::OnMenuOpenChanged::__anon2b5378760102(FSlateUser& User)
```

Лямбда AST · строки 209–215

```
208 Захват лямбды — [this]
210 Объявляет — TSharedRef<SWidget> ThisRef = this->AsShared();
211 Если (User.IsWidgetInFocusPath(this->ComboListView))
213   Вызывает User.SetFocus(ThisRef)
```

<a id="sym-1557659"></a>

## SSearchableComboBox::OnSelectionChanged_Internal

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 221 · function

```
void SSearchableComboBox::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 221–244

```
223 Если (!ProposedSelection)
225   Завершает вызов без значения
229 Если (ProposedSelection != SelectedItem || bAlwaysSelectItem)
231   Записывает в SelectedItem значение ProposedSelection
232   Вызывает OnSelectionChanged.ExecuteIfBound(ProposedSelection, SelectInfo)
236 Если (SelectInfo != ESelectInfo::OnNavigation)
238   Вызывает this->SetIsOpen(false)
240 Иначе
242   Вызывает ComboListView->RequestScrollIntoView(SelectedItem, 0)
```

<a id="sym-1557660"></a>

## SSearchableComboBox::OnSearchTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 246 · function

```
void SSearchableComboBox::OnSearchTextChanged(const FText & ChangedText)
```

AST · строки 246–251

```
248 Записывает в SearchText значение ChangedText
250 Вызывает RefreshOptions()
```

<a id="sym-1557661"></a>

## SSearchableComboBox::OnSearchTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 253 · function

```
void SSearchableComboBox::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 253–259

```
255 Если ((InCommitType == ETextCommit::Type::OnEnter) && FilteredOptionsSource.Num() > 0)
257   Вызывает ComboListView->SetSelection(FilteredOptionsSource[0], ESelectInfo::OnKeyPress)
```

<a id="sym-1557662"></a>

## SSearchableComboBox::OnButtonClicked

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 261 · function

```
FReply SSearchableComboBox::OnButtonClicked()
```

AST · строки 261–280

```
264 Если (this->IsOpen())
267   Объявляет — TArray<TSharedPtr<FString>> SelectedItems = ComboListView->GetSelectedItems();
268   Если (SelectedItems.Num() > 0)
270     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
273 Иначе
275   Вызывает SearchField->SetText(FText::GetEmpty())
276   Вызывает OnComboBoxOpening.ExecuteIfBound()
279 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-1557663"></a>

## SSearchableComboBox::OnKeyDownHandler

Source/Runtime/Slate/Private/Widgets/Input/SSearchableComboBox.cpp, строка 282 · function

```
FReply SSearchableComboBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 282–296

```
284 Если (InKeyEvent.GetKey() == EKeys::Enter)
287   Объявляет — TArray<TSharedPtr<FString>> SelectedItems = ComboListView->GetSelectedItems();
288   Если (SelectedItems.Num() > 0)
290     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::OnKeyPress)
291     Возвращает FReply::Handled()
295 Возвращает FReply::Unhandled()
```

<a id="sym-1557664"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 10 · function

```
SLATE_IMPLEMENT_WIDGET(SSlider)
```

Границы Ctags · строки 10–21

```
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Value", ValueSlateAttribute, EInvalidateWidgetReason::Paint)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IndentHandle", IndentHandleSlateAttribute, EInvalidateWidgetReason::Paint)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Locked", LockedSlateAttribute, EInvalidateWidgetReason::Paint)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SliderBarColor", SliderBarColorSlateAttribute, EInvalidateWidgetReason::Paint)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SliderHandleColor", SliderHandleColorSlateAttribute, EInvalidateWidgetReason::Paint)
19 Вызывает AttributeInitializer.OverrideInvalidationReason("EnabledState", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Paint})
20 Вызывает AttributeInitializer.OverrideInvalidationReason("Hovered", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Paint})
```

<a id="sym-1557665"></a>

## SSlider::SSlider

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 23 · function

```
SSlider::SSlider()
```

AST · строки 23–36

```
24 Инициализирует — : Style(nullptr) , PressedScreenSpaceTouchDownPosition(FVector2f(0, 0)) , ValueSlateAttribute(*this, 1.f) , IndentHandleSlateAttribute(*this, true) , LockedSlateAttribute(*this, false) , SliderBarColorSlateAttribute(*this, FLinearColor::White) , SliderHandleColorSlateAttribute(*this, FLinearColor::White)
32 Ветка препроцессора — #if WITH_ACCESSIBILITY
33   Записывает в AccessibleBehavior значение EAccessibleBehavior::Summary
34   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1557666"></a>

## SSlider::~SSlider

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 38 · prototype

```
SSlider::~SSlider()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557667"></a>

## SSlider::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 40 · function

```
void SSlider::Construct(const SSlider::FArguments & InDeclaration)
```

AST · строки 40–66

```
42 Вызывает check(InDeclaration._Style)
44 Записывает в Style значение InDeclaration._Style
46 Вызывает IndentHandleSlateAttribute.Assign(*this, InDeclaration._IndentHandle)
47 Записывает в bMouseUsesStep значение InDeclaration._MouseUsesStep
48 Записывает в bRequiresControllerLock значение InDeclaration._RequiresControllerLock
49 Вызывает LockedSlateAttribute.Assign(*this, InDeclaration._Locked)
50 Записывает в Orientation значение InDeclaration._Orientation
51 Записывает в StepSize значение InDeclaration._StepSize
52 Вызывает ValueSlateAttribute.Assign(*this, InDeclaration._Value)
53 Записывает в MinValue значение InDeclaration._MinValue
54 Записывает в MaxValue значение InDeclaration._MaxValue
55 Вызывает SliderBarColorSlateAttribute.Assign(*this, InDeclaration._SliderBarColor)
56 Вызывает SliderHandleColorSlateAttribute.Assign(*this, InDeclaration._SliderHandleColor)
57 Записывает в bIsFocusable значение InDeclaration._IsFocusable
58 Записывает в OnMouseCaptureBegin значение InDeclaration._OnMouseCaptureBegin
59 Записывает в OnMouseCaptureEnd значение InDeclaration._OnMouseCaptureEnd
60 Записывает в OnControllerCaptureBegin значение InDeclaration._OnControllerCaptureBegin
61 Записывает в OnControllerCaptureEnd значение InDeclaration._OnControllerCaptureEnd
62 Записывает в OnValueChanged значение InDeclaration._OnValueChanged
63 Записывает в bPreventThrottling значение InDeclaration._PreventThrottling
65 Записывает в bControllerInputCaptured значение false
```

<a id="sym-1557668"></a>

## SSlider::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 68 · function

```
int32 SSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 68–141

```
72 Объявляет — const float AllottedWidth = Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y;
73 Объявляет — const float AllottedHeight = Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
75 Объявляет — float HandleRotation;
76 Объявляет — FVector2f HandleTopLeftPoint;
77 Объявляет — FVector2f SliderStartPoint;
78 Объявляет — FVector2f SliderEndPoint;
81 Объявляет — const FVector2f HandleSize = GetThumbImage()->ImageSize;
82 Объявляет — const FVector2f HalfHandleSize = 0.5f * HandleSize;
83 Объявляет — const float Indentation = IndentHandleSlateAttribute.Get() ? HandleSize.X : 0.0f;
86 Объявляет — const float SliderPercent = FMath::Clamp(GetNormalizedValue(), 0.0f, 1.0f);
87 Объявляет — const float SliderLength = AllottedWidth - (Indentation + HandleSize.X);
88 Объявляет — const float SliderHandleOffset = SliderPercent * SliderLength;
89 Объявляет — const float SliderY = 0.5f * AllottedHeight;
91 Записывает в HandleRotation значение 0.0f
92 Записывает в HandleTopLeftPoint значение FVector2f(SliderHandleOffset + (0.5f * Indentation), SliderY - HalfHandleSize.Y)
94 Записывает в SliderStartPoint значение FVector2f(HalfHandleSize.X, SliderY)
95 Записывает в SliderEndPoint значение FVector2f(AllottedWidth - HalfHandleSize.X, SliderY)
97 Объявляет — FGeometry SliderGeometry = AllottedGeometry;
100 Если (Orientation == Orient_Vertical)
103   Объявляет — FSlateRenderTransform SlateRenderTransform = TransformCast<FSlateRenderTransform>(Concatenate(Inverse(FVector2f(AllottedWidth, 0)), FQuat2D(FMath::DegreesToRadians(-90.0f))));
105   Записывает в SliderGeometry значение AllottedGeometry.MakeChild( FVector2f(AllottedWidth, AllottedHeight), FSlateLayoutTransform(), SlateRenderTransform, FVector2f::ZeroVector)
111 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
112 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
115 Объявляет — auto BarTopLeft = FVector2f(SliderStartPoint.X, SliderStartPoint.Y - Style->BarThickness * 0.5f);
116 Объявляет — auto BarSize = FVector2f(SliderEndPoint.X - SliderStartPoint.X, Style->BarThickness);
117 Объявляет — auto BarImage = GetBarImage();
118 Объявляет — auto ThumbImage = GetThumbImage();
119 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(BarSize, FSlateLayoutTransform(BarTopLeft)), BarImage, DrawEffects, BarImage->GetTint(InWidgetStyle) * SliderBarColorSlateAttribute.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
128 Операция — ++LayerId
131 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(GetThumbImage()->ImageSize, FSlateLayoutTransform(HandleTopLeftPoint)), ThumbImage, DrawEffects, ThumbImage->GetTint(InWidgetStyle) * SliderHandleColorSlateAttribute.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
140 Возвращает LayerId
```

<a id="sym-1557669"></a>

## SSlider::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 143 · function

```
FVector2D SSlider::ComputeDesiredSize(float) const
```

AST · строки 143–161

```
145 Объявляет — static const FVector2D SSliderDesiredSize(16.0f, 16.0f);
147 Если ( Style == nullptr )
149   Возвращает SSliderDesiredSize
152 Объявляет — const float Thickness = FMath::Max(Style->BarThickness, FMath::Max(Style->NormalThumbImage.ImageSize.Y, Style->HoveredThumbImage.ImageSize.Y));
155 Если (Orientation == Orient_Vertical)
157   Возвращает FVector2D(Thickness, SSliderDesiredSize.Y)
160 Возвращает FVector2D(SSliderDesiredSize.X, Thickness)
```

<a id="sym-1557670"></a>

## SSlider::SetStyle

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 163 · function

```
void SSlider::SetStyle(const FSliderStyle * InStyle)
```

AST · строки 163–167

```
165 Записывает в Style значение InStyle
166 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557671"></a>

## SSlider::IsLocked

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 169 · function

```
bool SSlider::IsLocked() const
```

Возвращает результат LockedSlateAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает LockedSlateAttribute.Get()
```

<a id="sym-1557672"></a>

## SSlider::IsInteractable

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 174 · function

```
bool SSlider::IsInteractable() const
```

AST · строки 174–177

```
176 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
```

<a id="sym-1557673"></a>

## SSlider::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 179 · function

```
bool SSlider::SupportsKeyboardFocus() const
```

AST · строки 179–182

```
181 Возвращает bIsFocusable
```

<a id="sym-1557674"></a>

## SSlider::ResetControllerState

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 184 · function

```
void SSlider::ResetControllerState()
```

AST · строки 184–191

```
186 Если (bControllerInputCaptured)
188   Вызывает OnControllerCaptureEnd.ExecuteIfBound()
189   Записывает в bControllerInputCaptured значение false
```

<a id="sym-1557675"></a>

## SSlider::OnNavigation

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 193 · function

```
FNavigationReply SSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 193–234

```
195 Если (bControllerInputCaptured || !bRequiresControllerLock)
197   Объявляет — FNavigationReply Reply = FNavigationReply::Escape();
199   Объявляет — float NewValue = ValueSlateAttribute.Get();
200   Если (Orientation == EOrientation::Orient_Horizontal)
202     Если (InNavigationEvent.GetNavigationType() == EUINavigation::Left)
204       Обновляет NewValue операцией -= с StepSize.Get()
205       Записывает в Reply значение FNavigationReply::Stop()
207     Иначе
207       Если (InNavigationEvent.GetNavigationType() == EUINavigation::Right)
209         Обновляет NewValue операцией += с StepSize.Get()
210         Записывает в Reply значение FNavigationReply::Stop()
213   Иначе
215     Если (InNavigationEvent.GetNavigationType() == EUINavigation::Down)
217       Обновляет NewValue операцией -= с StepSize.Get()
218       Записывает в Reply значение FNavigationReply::Stop()
220     Иначе
220       Если (InNavigationEvent.GetNavigationType() == EUINavigation::Up)
222         Обновляет NewValue операцией += с StepSize.Get()
223         Записывает в Reply значение FNavigationReply::Stop()
226   Если (ValueSlateAttribute.Get() != NewValue)
228     Вызывает CommitValue(FMath::Clamp(NewValue, MinValue, MaxValue))
229     Возвращает Reply
233 Возвращает SLeafWidget::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1557676"></a>

## SSlider::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 236 · function

```
FReply SSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 236–271

```
238 Объявляет — FReply Reply = FReply::Unhandled();
240 Если (IsInteractable())
245   Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept && bRequiresControllerLock)
247     Если (bControllerInputCaptured == false)
250       Записывает в bControllerInputCaptured значение true
251       Вызывает OnControllerCaptureBegin.ExecuteIfBound()
252       Записывает в Reply значение FReply::Handled()
254     Иначе
256       Вызывает ResetControllerState()
257       Записывает в Reply значение FReply::Handled()
260   Иначе
262     Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
265 Иначе
267   Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
270 Возвращает Reply
```

<a id="sym-1557677"></a>

## SSlider::OnKeyUp

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 273 · function

```
FReply SSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 273–281

```
275 Объявляет — FReply Reply = FReply::Unhandled();
276 Если (bControllerInputCaptured)
278   Записывает в Reply значение FReply::Handled()
280 Возвращает Reply
```

<a id="sym-1557678"></a>

## SSlider::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 283 · function

```
void SSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 283–291

```
285 Если (bControllerInputCaptured)
288   Вызывает CommitValue(ValueSlateAttribute.Get())
289   Вызывает ResetControllerState()
```

<a id="sym-1557679"></a>

## SSlider::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 293 · function

```
FReply SSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 293–313

```
295 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
297   Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
298   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
299   Вызывает CommitValue(PositionToValue(MyGeometry, MouseEvent.GetScreenSpacePosition()))
302   Вызывает ResetControllerState()
304   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(SharedThis(this));
305   Если (bPreventThrottling)
307     Вызывает ReturnReply.PreventThrottling()
309   Возвращает ReturnReply
312 Возвращает FReply::Unhandled()
```

<a id="sym-1557680"></a>

## SSlider::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 315 · function

```
FReply SSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 315–328

```
317 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()))
319   Вызывает SetCursor(CachedCursor)
322   Вызывает ResetControllerState()
324   Возвращает FReply::Handled().ReleaseMouseCapture()
327 Возвращает FReply::Unhandled()
```

<a id="sym-1557681"></a>

## SSlider::OnMouseCaptureLost

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 330 · function

```
void SSlider::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 330–334

```
332 Вызывает OnMouseCaptureEnd.ExecuteIfBound()
333 Вызывает SLeafWidget::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1557682"></a>

## SSlider::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 336 · function

```
FReply SSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 336–350

```
338 Если (HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()) && !IsLocked())
340   Вызывает SetCursor((Orientation == Orient_Horizontal) ? EMouseCursor::ResizeLeftRight : EMouseCursor::ResizeUpDown)
341   Вызывает CommitValue(PositionToValue(MyGeometry, MouseEvent.GetScreenSpacePosition()))
344   Вызывает ResetControllerState()
346   Возвращает FReply::Handled()
349 Возвращает FReply::Unhandled()
```

<a id="sym-1557683"></a>

## SSlider::OnTouchStarted

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 352 · function

```
FReply SSlider::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 352–365

```
354 Если (!IsLocked())
357   Вызывает ResetControllerState()
359   Записывает в PressedScreenSpaceTouchDownPosition значение InTouchEvent.GetScreenSpacePosition()
361   Возвращает FReply::Handled()
364 Возвращает FReply::Unhandled()
```

<a id="sym-1557684"></a>

## SSlider::OnTouchMoved

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 367 · function

```
FReply SSlider::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 367–395

```
369 Если (HasMouseCaptureByUser(InTouchEvent.GetUserIndex(), InTouchEvent.GetPointerIndex()))
371   Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
374   Вызывает ResetControllerState()
376   Возвращает FReply::Handled()
378 Иначе
378   Если (!HasMouseCapture())
380     Если (FSlateApplication::Get().HasTraveledFarEnoughToTriggerDrag(InTouchEvent, PressedScreenSpaceTouchDownPosition, Orientation))
382       Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
383       Вызывает OnMouseCaptureBegin.ExecuteIfBound()
385       Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
388       Вызывает ResetControllerState()
390       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
394 Возвращает FReply::Unhandled()
```

<a id="sym-1557685"></a>

## SSlider::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 397 · function

```
FReply SSlider::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 397–413

```
399 Если (HasMouseCaptureByUser(InTouchEvent.GetUserIndex(), InTouchEvent.GetPointerIndex()))
401   Вызывает SetCursor(CachedCursor)
402   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
404   Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
407   Вызывает ResetControllerState()
409   Возвращает FReply::Handled().ReleaseMouseCapture()
412 Возвращает FReply::Unhandled()
```

<a id="sym-1557686"></a>

## SSlider::CommitValue

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 415 · function

```
void SSlider::CommitValue(float NewValue)
```

AST · строки 415–430

```
417 Объявляет — const float OldValue = GetValue();
419 Если (NewValue != OldValue)
421   Если (!ValueSlateAttribute.IsBound(*this))
423     Вызывает ValueSlateAttribute.Assign(*this, NewValue)
426   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
428   Вызывает OnValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1557687"></a>

## SSlider::PositionToValue

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 432 · function

```
float SSlider::PositionToValue(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & AbsolutePosition)
```

AST · строки 432–481

```
434 Объявляет — const FVector2f LocalPosition = MyGeometry.AbsoluteToLocal(AbsolutePosition);
436 Объявляет — float RelativeValue;
437 Объявляет — float Denominator;
439 Объявляет — const float Indentation = GetThumbImage()->ImageSize.X * (IndentHandleSlateAttribute.Get() ? 2.f : 1.f);
440 Объявляет — const float HalfIndentation = 0.5f * Indentation;
442 Если (Orientation == Orient_Horizontal)
444   Записывает в Denominator значение MyGeometry.Size.X - Indentation
445   Записывает в RelativeValue значение (Denominator != 0.f) ? (LocalPosition.X - HalfIndentation) / Denominator : 0.f
447 Иначе
449   Записывает в Denominator значение MyGeometry.Size.Y - Indentation
451   Записывает в RelativeValue значение (Denominator != 0.f) ? ((MyGeometry.Size.Y - LocalPosition.Y) - HalfIndentation) / Denominator : 0.f
454 Записывает в RelativeValue значение FMath::Clamp(RelativeValue, 0.0f, 1.0f) * (MaxValue - MinValue) + MinValue
455 Если (bMouseUsesStep)
457   Объявляет — float direction = ValueSlateAttribute.Get() - RelativeValue;
458   Объявляет — float CurrentStepSize = StepSize.Get();
459   Если (CurrentStepSize <= 0)
462     Возвращает ValueSlateAttribute.Get()
464   Объявляет — float Steps = FMath::Abs(direction) / CurrentStepSize;
465   Записывает в Steps значение FMath::RoundHalfFromZero(Steps)
466   Объявляет — const float ClampedDist = Steps * CurrentStepSize;
467   Если (direction > CurrentStepSize / 2.0f)
469     Возвращает FMath::Clamp(ValueSlateAttribute.Get() - ClampedDist, MinValue, MaxValue)
471   Иначе
471     Если (direction < CurrentStepSize / -2.0f)
473       Возвращает FMath::Clamp(ValueSlateAttribute.Get() + ClampedDist, MinValue, MaxValue)
475     Иначе
477       Возвращает ValueSlateAttribute.Get()
480 Возвращает RelativeValue
```

<a id="sym-1557688"></a>

## SSlider::GetBarImage

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 483 · function

```
const FSlateBrush * SSlider::GetBarImage() const
```

AST · строки 483–497

```
485 Если (!IsEnabled() || LockedSlateAttribute.Get())
487   Возвращает &Style->DisabledBarImage
489 Иначе
489   Если (IsHovered())
491     Возвращает &Style->HoveredBarImage
493   Иначе
495     Возвращает &Style->NormalBarImage
```

<a id="sym-1557689"></a>

## SSlider::GetThumbImage

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 499 · function

```
const FSlateBrush * SSlider::GetThumbImage() const
```

AST · строки 499–513

```
501 Если (!IsEnabled() || LockedSlateAttribute.Get())
503   Возвращает &Style->DisabledThumbImage
505 Иначе
505   Если (IsHovered())
507     Возвращает &Style->HoveredThumbImage
509   Иначе
511     Возвращает &Style->NormalThumbImage
```

<a id="sym-1557690"></a>

## SSlider::GetValue

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 515 · function

```
float SSlider::GetValue() const
```

Возвращает результат ValueSlateAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает ValueSlateAttribute.Get()
```

<a id="sym-1557691"></a>

## SSlider::GetNormalizedValue

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 520 · function

```
float SSlider::GetNormalizedValue() const
```

AST · строки 520–530

```
522 Если (MaxValue == MinValue)
524   Возвращает 1.0f
526 Иначе
528   Возвращает (ValueSlateAttribute.Get() - MinValue) / (MaxValue - MinValue)
```

<a id="sym-1557692"></a>

## SSlider::SetValue

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 532 · function

```
void SSlider::SetValue(TAttribute<float> InValueAttribute)
```

AST · строки 532–535

```
534 Вызывает ValueSlateAttribute.Assign(*this, MoveTemp(InValueAttribute))
```

<a id="sym-1557693"></a>

## SSlider::SetMinAndMaxValues

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 537 · function

```
void SSlider::SetMinAndMaxValues(float InMinValue,float InMaxValue)
```

AST · строки 537–549

```
539 Если (MinValue != InMinValue || MaxValue != InMaxValue)
541   Записывает в MinValue значение InMinValue
542   Записывает в MaxValue значение InMaxValue
543   Если (MinValue > MaxValue)
545     Записывает в MaxValue значение MinValue
547   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557694"></a>

## SSlider::SetIndentHandle

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 551 · function

```
void SSlider::SetIndentHandle(TAttribute<bool> InIndentHandle)
```

AST · строки 551–554

```
553 Вызывает IndentHandleSlateAttribute.Assign(*this, MoveTemp(InIndentHandle))
```

<a id="sym-1557695"></a>

## SSlider::SetLocked

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 556 · function

```
void SSlider::SetLocked(TAttribute<bool> InLocked)
```

AST · строки 556–559

```
558 Вызывает LockedSlateAttribute.Assign(*this, MoveTemp(InLocked))
```

<a id="sym-1557696"></a>

## SSlider::SetOrientation

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 561 · function

```
void SSlider::SetOrientation(EOrientation InOrientation)
```

AST · строки 561–568

```
563 Если (Orientation != InOrientation)
565   Записывает в Orientation значение InOrientation
566   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557697"></a>

## SSlider::SetSliderBarColor

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 570 · function

```
void SSlider::SetSliderBarColor(TAttribute<FSlateColor> InSliderBarColor)
```

AST · строки 570–573

```
572 Вызывает SliderBarColorSlateAttribute.Assign(*this, MoveTemp(InSliderBarColor))
```

<a id="sym-1557698"></a>

## SSlider::SetSliderHandleColor

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 575 · function

```
void SSlider::SetSliderHandleColor(TAttribute<FSlateColor> InSliderHandleColor)
```

AST · строки 575–578

```
577 Вызывает SliderHandleColorSlateAttribute.Assign(*this, MoveTemp(InSliderHandleColor))
```

<a id="sym-1557699"></a>

## SSlider::GetStepSize

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 580 · function

```
float SSlider::GetStepSize() const
```

Возвращает результат StepSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает StepSize.Get()
```

<a id="sym-1557700"></a>

## SSlider::SetStepSize

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 585 · function

```
void SSlider::SetStepSize(TAttribute<float> InStepSize)
```

AST · строки 585–588

```
587 Записывает в StepSize значение MoveTemp(InStepSize)
```

<a id="sym-1557701"></a>

## SSlider::SetMouseUsesStep

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 590 · function

```
void SSlider::SetMouseUsesStep(bool MouseUsesStep)
```

Выполняет присваивание bMouseUsesStep из MouseUsesStep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 590–593

```
592 Записывает в bMouseUsesStep значение MouseUsesStep
```

<a id="sym-1557702"></a>

## SSlider::SetRequiresControllerLock

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 595 · function

```
void SSlider::SetRequiresControllerLock(bool RequiresControllerLock)
```

Выполняет присваивание bRequiresControllerLock из RequiresControllerLock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в bRequiresControllerLock значение RequiresControllerLock
```

<a id="sym-1557703"></a>

## SSlider::CreateAccessibleWidget

Source/Runtime/Slate/Private/Widgets/Input/SSlider.cpp, строка 601 · function

```
TSharedRef<FSlateAccessibleWidget> SSlider::CreateAccessibleWidget()
```

AST · строки 601–604

```
603 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleSlider(SharedThis(this)))
```

<a id="sym-1557704"></a>

## SpinBoxComputeExponentSliderFraction

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 15 · function

```
float SpinBoxComputeExponentSliderFraction(float FractionFilled,float StartFractionFilled,float SliderExponent)
```

AST · строки 15–30

```
17 Если (FractionFilled <= StartFractionFilled)
19   Объявляет — float DeltaFraction = (StartFractionFilled - FractionFilled)/StartFractionFilled;
20   Объявляет — float LeftFractionFilled = 1.0f - FMath::Pow(1.0f - DeltaFraction, SliderExponent);
21   Записывает в FractionFilled значение StartFractionFilled - (StartFractionFilled*LeftFractionFilled)
23 Иначе
25   Объявляет — float DeltaFraction = (FractionFilled - StartFractionFilled)/(1.0f - StartFractionFilled);
26   Объявляет — float RightFractionFilled = 1.0f - FMath::Pow(1.0f - DeltaFraction, SliderExponent);
27   Записывает в FractionFilled значение StartFractionFilled + (1.0f - StartFractionFilled) * RightFractionFilled
29 Возвращает FractionFilled
```

<a id="sym-1557705"></a>

## SSpinBox::PrivateRegisterAttributes

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 34 · function

```
void SSpinBox::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 34–49

```
36 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bDragging, EInvalidateWidgetReason::Paint)
37 Вызывает AttributeInitializer.OverrideInvalidationReason("EnabledState", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Paint})
38 Вызывает AttributeInitializer.OverrideInvalidationReason("Hovered", FSlateAttributeDescriptor::FInvalidateWidgetReasonAttribute{EInvalidateWidgetReason::Paint})
40 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ValueAttribute, EInvalidateWidgetReason::Paint)
41 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, Delta, EInvalidateWidgetReason::Paint)
42 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinValue, EInvalidateWidgetReason::Paint)
43 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxValue, EInvalidateWidgetReason::Paint)
44 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinSliderValue, EInvalidateWidgetReason::Paint)
45 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxSliderValue, EInvalidateWidgetReason::Paint)
47 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, SliderExponent, EInvalidateWidgetReason::Paint)
48 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, SliderExponentNeutralValue, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557706"></a>

## SSpinBox::SSpinBox

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 52 · function

```
SSpinBox::SSpinBox()
```

AST · строки 52–63

```
53 Инициализирует — : ValueAttribute(*this, 0) , Delta(*this, 0) , SliderExponent(*this, 1.f) , SliderExponentNeutralValue(*this) , MinValue(*this, TOptional<NumericType>{}) , MaxValue(*this, TOptional<NumericType>{}) , MinSliderValue(*this, TOptional<NumericType>{}) , MaxSliderValue(*this, TOptional<NumericType>{}) , bDragging(*this, false)
62 Пустое тело функции.
```

<a id="sym-1557707"></a>

## SSpinBox::~SSpinBox

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 66 · function

```
SSpinBox::~SSpinBox()
```

AST · строки 66–72

```
68 Если (bDragging.Get() || PointerDraggingSliderIndex != INDEX_NONE)
70   Вызывает CancelMouseCapture()
```

<a id="sym-1557708"></a>

## SSpinBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 75 · function

```
void SSpinBox::Construct(const FArguments & InArgs)
```

AST · строки 75–226

```
77 Вызывает check(InArgs._Style)
79 Записывает в Style значение InArgs._Style
81 Вызывает SetForegroundColor(InArgs._Style->ForegroundColor)
82 Записывает в InterfaceAttr значение InArgs._TypeInterface
84 Если (!InterfaceAttr.IsBound() && InterfaceAttr.Get() == nullptr)
86   Записывает в InterfaceAttr значение MakeShared<TDefaultNumericTypeInterface<NumericType>>()
89 Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> Interface = InterfaceAttr.Get();
90 Если (Interface->GetOnSettingChanged())
92   Вызывает Interface->GetOnSettingChanged()->AddSP(this, &SSpinBox::ResetCachedValueString)
95 Вызывает ValueAttribute.Assign(*this, InArgs._Value, ESlateAttributeBindAction::Initialize)
96 Записывает в OnValueChanged значение InArgs._OnValueChanged
97 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
98 Записывает в OnBeginSliderMovement значение InArgs._OnBeginSliderMovement
99 Записывает в OnEndSliderMovement значение InArgs._OnEndSliderMovement
100 Записывает в MinDesiredWidth значение InArgs._MinDesiredWidth
102 Вызывает MinValue.Assign(*this, InArgs._MinValue, ESlateAttributeBindAction::Initialize)
103 Вызывает MaxValue.Assign(*this, InArgs._MaxValue, ESlateAttributeBindAction::Initialize)
104 Вызывает MinSliderValue.Assign(*this, (InArgs._MinSliderValue.Get().IsSet()) ? InArgs._MinSliderValue : MinValue.Get(), ESlateAttributeBindAction::Initialize)
105 Вызывает MaxSliderValue.Assign(*this, (InArgs._MaxSliderValue.Get().IsSet()) ? InArgs._MaxSliderValue : MaxValue.Get(), ESlateAttributeBindAction::Initialize)
107 Записывает в MinFractionalDigits значение (InArgs._MinFractionalDigits.Get().IsSet()) ? InArgs._MinFractionalDigits : DefaultMinFractionalDigits
108 Записывает в MaxFractionalDigits значение (InArgs._MaxFractionalDigits.Get().IsSet()) ? InArgs._MaxFractionalDigits : DefaultMaxFractionalDigits
109 Вызывает SetMaxFractionalDigits(MaxFractionalDigits)
110 Вызывает SetMinFractionalDigits(MinFractionalDigits)
112 Записывает в AlwaysUsesDeltaSnap значение InArgs._AlwaysUsesDeltaSnap
113 Записывает в EnableSlider значение InArgs._EnableSlider
115 Записывает в SupportDynamicSliderMaxValue значение InArgs._SupportDynamicSliderMaxValue
116 Записывает в SupportDynamicSliderMinValue значение InArgs._SupportDynamicSliderMinValue
117 Записывает в OnDynamicSliderMaxValueChanged значение InArgs._OnDynamicSliderMaxValueChanged
118 Записывает в OnDynamicSliderMinValueChanged значение InArgs._OnDynamicSliderMinValueChanged
120 Записывает в OnGetDisplayValue значение InArgs._OnGetDisplayValue
121 Записывает в OnEditEditableText значение InArgs._OnEditEditableText
123 Записывает в bEnableWheel значение InArgs._EnableWheel
124 Записывает в bBroadcastValueChangesPerKey значение InArgs._BroadcastValueChangesPerKey
125 Записывает в WheelStep значение InArgs._WheelStep
127 Записывает в bPreventThrottling значение InArgs._PreventThrottling
129 Записывает в CachedExternalValue значение ValueAttribute.Get()
130 Записывает в CachedValueString значение Interface->ToString(CachedExternalValue)
131 Записывает в bCachedValueStringDirty значение false
133 Записывает в InternalValue значение (double)CachedExternalValue
135 Если (SupportDynamicSliderMaxValue.Get() && CachedExternalValue > GetMaxSliderValue())
137   Вызывает ApplySliderMaxValueChanged(float(CachedExternalValue - GetMaxSliderValue()), true)
139 Иначе
139   Если (SupportDynamicSliderMinValue.Get() && CachedExternalValue < GetMinSliderValue())
141     Вызывает ApplySliderMinValueChanged(float(CachedExternalValue - GetMinSliderValue()), true)
144 Вызывает UpdateIsSpinRangeUnlimited()
146 Вызывает SliderExponent.Assign(*this, InArgs._SliderExponent)
148 Записывает в bIsSliderExponentNeutralValueSet значение InArgs._SliderExponentNeutralValue.IsSet()
149 Вызывает SliderExponentNeutralValue.Assign(*this, InArgs._SliderExponentNeutralValue)
151 Записывает в DistanceDragged значение 0.0f
152 Записывает в PreDragValue значение NumericType()
154 Вызывает Delta.Assign(*this, InArgs._Delta)
155 Записывает в ShiftMultiplier значение InArgs._ShiftMultiplier
156 Записывает в CtrlMultiplier значение InArgs._CtrlMultiplier
157 Записывает в ShiftAltMultiplier значение InArgs._ShiftAltMultiplier
158 Записывает в CtrlAltMultiplier значение InArgs._CtrlAltMultiplier
159 Записывает в LinearDeltaSensitivity значение InArgs._LinearDeltaSensitivity
161 Записывает в BackgroundHoveredBrush значение &InArgs._Style->HoveredBackgroundBrush
162 Записывает в BackgroundBrush значение &InArgs._Style->BackgroundBrush
163 Записывает в BackgroundActiveBrush значение InArgs._Style->ActiveBackgroundBrush.IsSet() ? &InArgs._Style->ActiveBackgroundBrush : BackgroundHoveredBrush
165 Записывает в ActiveFillBrush значение &InArgs._Style->ActiveFillBrush
166 Записывает в HoveredFillBrush значение InArgs._Style->HoveredFillBrush.IsSet() ? &InArgs._Style->HoveredFillBrush : ActiveFillBrush
167 Записывает в InactiveFillBrush значение &InArgs._Style->InactiveFillBrush
169 Объявляет — const FMargin& TextMargin = InArgs._Style->TextPadding;
171 Записывает в PointerDraggingSliderIndex значение INDEX_NONE
173 Записывает в bIsTextChanging значение false
175 Операция — this->ChildSlot .Padding(InArgs._ContentPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(TextMargin) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(TextBlock, STextBlock) .Font(InArgs._Font) .Text(this, &SSpinBox<NumericType>::GetDisplayValue) .MinDesiredWidth(this, &SSpinBox<NumericType>::GetTextMinDesiredWidth) .Justification(InArgs._Justification) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(TextMargin) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(EditableText, SEditableText) .Visibility(EVisibility::Collapsed) .Font(InArgs._Font) .SelectAllTextWhenFocused(true) .Text(this, &SSpinBox<NumericType>::GetValueAsText) .RevertTextOnEscape(InArgs._RevertTextOnEscape) .OnIsTypedCharValid(this, &SSpinBox<NumericType>::IsCharacterValid) .OnTextChanged(this, &SSpinBox<NumericType>::TextField_OnTextChanged) .OnTextCommitted(this, &SSpinBox<NumericType>::TextField_OnTextCommitted) .ClearKeyboardFocusOnCommit(InArgs._ClearKeyboardFocusOnCommit) .SelectAllTextOnCommit(InArgs._SelectAllTextOnCommit) .MinDesiredWidth(this, &SSpinBox<NumericType>::GetTextMinDesiredWidth) .VirtualKeyboardType(InArgs._KeyboardType) .VirtualKeyboardDismissAction(InArgs._VirtualKeyboardDismissAction) .Justification(InArgs._Justification) .VirtualKeyboardTrigger(EVirtualKeyboardTrigger::OnAllFocusEvents) .ContextMenuExtender(InArgs._ContextMenuExtender) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SImage) .Image(&InArgs._Style->ArrowsImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1557709"></a>

## SSpinBox::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 229 · function

```
int32 SSpinBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 229–300

```
233 Объявляет — const bool bActiveFeedback = bDragging.Get() || IsInTextMode();
235 Объявляет — const FSlateBrush* BackgroundImage = bActiveFeedback ? BackgroundActiveBrush : IsHovered() ? BackgroundHoveredBrush : BackgroundBrush;
239 Объявляет — const FSlateBrush* FillImage = bActiveFeedback ? ActiveFillBrush : IsHovered() ? HoveredFillBrush : InactiveFillBrush;
243 Объявляет — const int32 BackgroundLayer = LayerId;
245 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
246 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
248 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, BackgroundLayer, AllottedGeometry.ToPaintGeometry(), BackgroundImage, DrawEffects, BackgroundImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
257 Объявляет — const int32 FilledLayer = BackgroundLayer + 1;
260 Если (!bUnlimitedSpinRange)
262   Объявляет — NumericType Value = ValueAttribute.Get();
263   Объявляет — NumericType CurrentDelta = Delta.Get();
264   Если (CurrentDelta != NumericType())
266     Записывает в Value значение FMath::GridSnap(Value, CurrentDelta)
269   Объявляет — float FractionFilled = Fraction((double)Value, (double)GetMinSliderValue(), (double)GetMaxSliderValue());
270   Объявляет — const float CachedSliderExponent = SliderExponent.Get();
271   Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.f))
273     Если (bIsSliderExponentNeutralValueSet && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue())
276       Объявляет — float StartFractionFilled = Fraction((double)SliderExponentNeutralValue.Get(), (double)GetMinSliderValue(), (double)GetMaxSliderValue());
277       Записывает в FractionFilled значение SpinBoxComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
279     Иначе
281       Записывает в FractionFilled значение 1.0f - FMath::Pow(1.0f - FractionFilled, CachedSliderExponent)
284   Объявляет — const FVector2D FillSize(AllottedGeometry.GetLocalSize().X * FractionFilled, AllottedGeometry.GetLocalSize().Y);
286   Если (!IsInTextMode())
288     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, FilledLayer, AllottedGeometry.ToPaintGeometry(FillSize - FVector2D(Style->InsetPadding.GetTotalSpaceAlong<Orient_Horizontal>(), Style->InsetPadding.GetTotalSpaceAlong<Orient_Vertical>()), FSlateLayoutTransform(Style->InsetPadding.GetTopLeft())), FillImage, DrawEffects, FillImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
299 Возвращает FMath::Max(FilledLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, FilledLayer, InWidgetStyle, bEnabled))
```

<a id="sym-1557710"></a>

## SSpinBox::Tick

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 303 · function

```
void SSpinBox::Tick(const FGeometry & AlottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 303–311

```
305 Если (PendingCommitValue)
307   Объявляет — const NumericType RoundedNewValue = RoundIfIntegerValue(PendingCommitValue->NewValue);
308   Вызывает CommitValue(RoundedNewValue, PendingCommitValue->NewValue, PendingCommitValue->CommitMethod, ETextCommit::OnEnter)
309   Вызывает PendingCommitValue.Reset()
```

<a id="sym-1557711"></a>

## SSpinBox::CommitWithMultiplier

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 314 · function

```
const bool SSpinBox::CommitWithMultiplier(const FPointerEvent & MouseEvent)
```

AST · строки 314–317

```
316 Возвращает MouseEvent.IsShiftDown() || MouseEvent.IsControlDown()
```

<a id="sym-1557712"></a>

## SSpinBox::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 320 · function

```
FReply SSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 320–342

```
322 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == INDEX_NONE)
324   Записывает в DistanceDragged значение 0.f
325   Записывает в PreDragValue значение ValueAttribute.Get()
326   Записывает в InternalValue значение (double)PreDragValue
327   Записывает в PointerDraggingSliderIndex значение MouseEvent.GetPointerIndex()
328   Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
330   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(SharedThis(this)).UseHighPrecisionMouseMovement(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
331   Если (bPreventThrottling)
333     Вызывает ReturnReply.PreventThrottling()
335   Возвращает ReturnReply
337 Иначе
340   Возвращает FReply::Unhandled()
```

<a id="sym-1557713"></a>

## SSpinBox::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 345 · function

```
FReply SSpinBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 345–390

```
347 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == MouseEvent.GetPointerIndex())
349   Если (!this->HasMouseCapture())
352     Вызывает bDragging.Assign(*this, false)
353     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
355     Возвращает FReply::Unhandled()
358   Если (bDragging.Get())
360     Объявляет — NumericType CurrentDelta = Delta.Get();
361     Если (CurrentDelta != NumericType() && !CommitWithMultiplier(MouseEvent))
363       Записывает в InternalValue значение FMath::GridSnap(InternalValue, (double)CurrentDelta)
366     Объявляет — const NumericType CurrentValue = RoundIfIntegerValue(InternalValue);
367     Вызывает NotifyValueCommitted(CurrentValue)
370   Вызывает bDragging.Assign(*this, false)
371   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
373   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
375   Если (!MouseEvent.IsTouchEvent())
377     Вызывает Reply.SetMousePos(CachedMousePosition)
380   Если (DistanceDragged < FSlateApplication::Get().GetDragTriggerDistance())
382     Вызывает EnterTextMode()
383     Вызывает Reply.SetUserFocus(EditableText.ToSharedRef(), EFocusCause::SetDirectly)
386   Возвращает Reply
389 Возвращает FReply::Unhandled()
```

<a id="sym-1557714"></a>

## SSpinBox::ApplySliderMaxValueChanged

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 393 · function

```
void SSpinBox::ApplySliderMaxValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfHigher)
```

AST · строки 393–418

```
395 Вызывает check(SupportDynamicSliderMaxValue.Get())
397 Объявляет — NumericType NewMaxSliderValue = std::numeric_limits<NumericType>::min();
399 Если (MaxSliderValue.Get().IsSet())
401   Записывает в NewMaxSliderValue значение GetMaxSliderValue()
403   Если ((NewMaxSliderValue + (NumericType)SliderDeltaToAdd > GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
405     Обновляет NewMaxSliderValue операцией += с (NumericType)SliderDeltaToAdd
407     Если (!MaxSliderValue.IsBound(*this))
409       Вызывает SetMaxSliderValue(NewMaxSliderValue)
414 Если (OnDynamicSliderMaxValueChanged.IsBound())
416   Вызывает OnDynamicSliderMaxValueChanged.Execute(NewMaxSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfHigher)
```

<a id="sym-1557715"></a>

## SSpinBox::ApplySliderMinValueChanged

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 421 · function

```
void SSpinBox::ApplySliderMinValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfLower)
```

AST · строки 421–446

```
423 Вызывает check(SupportDynamicSliderMinValue.Get())
425 Объявляет — NumericType NewMinSliderValue = std::numeric_limits<NumericType>::min();
427 Если (MinSliderValue.Get().IsSet())
429   Записывает в NewMinSliderValue значение GetMinSliderValue()
431   Если ((NewMinSliderValue + (NumericType)SliderDeltaToAdd < GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
433     Обновляет NewMinSliderValue операцией += с (NumericType)SliderDeltaToAdd
435     Если (!MinSliderValue.IsBound(*this))
437       Вызывает SetMinSliderValue(NewMinSliderValue)
442 Если (OnDynamicSliderMinValueChanged.IsBound())
444   Вызывает OnDynamicSliderMinValueChanged.Execute(NewMinSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfLower)
```

<a id="sym-1557716"></a>

## SSpinBox::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 449 · function

```
FReply SSpinBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 449–598

```
451 Объявляет — const bool bEnableSlider = GetEnableSlider();
452 Если (PointerDraggingSliderIndex == MouseEvent.GetPointerIndex() && bEnableSlider)
454   Если (!this->HasMouseCapture())
457     Вызывает bDragging.Assign(*this, false)
458     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
460     Возвращает FReply::Unhandled()
463   Если (!bDragging.Get())
465     Обновляет DistanceDragged операцией += с (float)FMath::Abs(MouseEvent.GetCursorDelta().X)
466     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
468       Вызывает ExitTextMode()
469       Вызывает bDragging.Assign(*this, true)
470       Вызывает OnBeginSliderMovement.ExecuteIfBound()
474     Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
476   Иначе
478     Объявляет — double NewValue = 0.0;
483     Объявляет — const float MinSliderWidth = 100.f;
484     Объявляет — float SliderWidthInSlateUnits = FMath::Max((float)MyGeometry.GetDrawSize().X, MinSliderWidth);
486     Если (MouseEvent.IsAltDown())
488       Объявляет — float DeltaToAdd = (float)MouseEvent.GetCursorDelta().X / SliderWidthInSlateUnits;
490       Если (SupportDynamicSliderMaxValue.Get() && (NumericType)InternalValue == GetMaxSliderValue())
492         Вызывает ApplySliderMaxValueChanged(DeltaToAdd, false)
494       Иначе
494         Если (SupportDynamicSliderMinValue.Get() && (NumericType)InternalValue == GetMinSliderValue())
496           Вызывает ApplySliderMinValueChanged(DeltaToAdd, false)
500     Объявляет — ECommitMethod CommitMethod = MouseEvent.IsControlDown() || MouseEvent.IsShiftDown() ? CommittedViaSpinMultiplier : CommittedViaSpin;
501     Объявляет — double Step = GetDefaultStepSize(MouseEvent);
504     Если (!bUnlimitedSpinRange)
506       Объявляет — bool HasValidExponentNeutralValue = bIsSliderExponentNeutralValueSet && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue();
508       Объявляет — const float CachedSliderExponent = SliderExponent.Get();
510       Объявляет — float FractionFilled = Fraction(InternalValue, (double)GetMinSliderValue(), (double)GetMaxSliderValue());
512       Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.0f))
514         Если (HasValidExponentNeutralValue)
517           Объявляет — float StartFractionFilled = Fraction((double)SliderExponentNeutralValue.Get(), (double)GetMinSliderValue(), (double)GetMaxSliderValue());
518           Записывает в FractionFilled значение SpinBoxComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
520         Иначе
522           Записывает в FractionFilled значение 1.0f - FMath::Pow(1.0f - FractionFilled, CachedSliderExponent)
525       Обновляет FractionFilled операцией *= с SliderWidthInSlateUnits
528       Обновляет FractionFilled операцией += с (float)(MouseEvent.GetCursorDelta().X * Step)
531       Записывает в FractionFilled значение FMath::Clamp(FractionFilled, 0.0f, SliderWidthInSlateUnits)
534       Объявляет — float Percent = FMath::Clamp(FractionFilled / SliderWidthInSlateUnits, 0.0f, 1.0f);
535       Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.0f))
538         Если (HasValidExponentNeutralValue)
541           Объявляет — float StartFractionFilled = Fraction(SliderExponentNeutralValue.Get(), GetMinSliderValue(), GetMaxSliderValue());
542           Записывает в Percent значение SpinBoxComputeExponentSliderFraction(Percent, StartFractionFilled, 1.0f / CachedSliderExponent)
544         Иначе
546           Записывает в Percent значение 1.0f - FMath::Pow(1.0f - Percent, 1.0f / CachedSliderExponent)
552       Записывает в NewValue значение FMath::LerpStable<double>((double)GetMinSliderValue(), (double)GetMaxSliderValue(), Percent)
554     Иначе
557       Объявляет — const double Sign = (MouseEvent.GetCursorDelta().X > 0) ? 1.0 : -1.0;
559       Если (LinearDeltaSensitivity.IsSet() && LinearDeltaSensitivity.Get() != 0 && Delta.Get() > 0)
561         Объявляет — const double MouseDelta = FMath::Abs(MouseEvent.GetCursorDelta().X / (float)LinearDeltaSensitivity.Get());
562         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow((double)Delta.Get(), (double)SliderExponent.Get())) * Step
564       Иначе
566         Объявляет — const double MouseDelta = FMath::Abs(MouseEvent.GetCursorDelta().X / SliderWidthInSlateUnits);
567         Объявляет — const double CurrentValue = FMath::Clamp<double>(FMath::Abs(InternalValue), 1.0, (double)std::numeric_limits<NumericType>::max());
568         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow((double)CurrentValue, (double)SliderExponent.Get())) * Step
572     Если (SpinBoxPrivate::bUseSpinBoxMouseMoveOptimization)
574       Если (CommitMethod == ECommitMethod::CommittedViaSpin)
576         Записывает в NewValue значение FMath::Clamp<double>(NewValue, (double)GetMinSliderValue(), (double)GetMaxSliderValue())
578       Записывает в NewValue значение FMath::Clamp<double>(NewValue, (double)GetMinValue(), (double)GetMaxValue())
579       Записывает в InternalValue значение NewValue
581       Вызывает PendingCommitValue.Emplace(FPendingCommitValue { .NewValue = NewValue, .CommitMethod = CommitMethod })
587     Иначе
589       Объявляет — NumericType RoundedNewValue = RoundIfIntegerValue(NewValue);
590       Вызывает CommitValue(RoundedNewValue, NewValue, CommitMethod, ETextCommit::OnEnter)
594   Возвращает FReply::Handled()
597 Возвращает FReply::Unhandled()
```

<a id="sym-1557717"></a>

## SSpinBox::OnMouseWheel

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 601 · function

```
FReply SSpinBox::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 601–630

```
603 Если (bEnableWheel && PointerDraggingSliderIndex == INDEX_NONE && HasKeyboardFocus())
606   Объявляет — constexpr bool bIsIntegral = TIsIntegral<NumericType>::Value;
607   Объявляет — const bool bIsSmallStep = !bIsIntegral && (GetMaxSliderValue() - GetMinSliderValue()) <= SmallStepSizeMax;
608   Объявляет — double Step = WheelStep.IsSet() && WheelStep.Get().IsSet() ? WheelStep.Get().GetValue() : (bIsSmallStep ? SmallStepSize : StepSize);
611   Обновляет Step операцией *= с GetInputEventMultiplier(MouseEvent)
613   Объявляет — const double Sign = (MouseEvent.GetWheelDelta() > 0) ? 1.0 : -1.0;
614   Объявляет — const double NewValue = InternalValue + (Sign * Step);
615   Объявляет — const NumericType RoundedNewValue = RoundIfIntegerValue(NewValue);
617   Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> Interface = InterfaceAttr.Get();
622   Вызывает EditableText->SetEditableText(FText::FromString(Interface->ToString((NumericType)NewValue)))
623   Вызывает CommitValue(RoundedNewValue, NewValue, CommittedViaSpin, ETextCommit::OnEnter)
624   Вызывает EditableText->SetEditableText(FText::FromString(Interface->ToString((NumericType)InternalValue)))
626   Возвращает FReply::Handled()
629 Возвращает FReply::Unhandled()
```

<a id="sym-1557718"></a>

## SSpinBox::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 633 · function

```
FCursorReply SSpinBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 633–645

```
635 Объявляет — const bool bEnableSlider = GetEnableSlider();
637 Если (!bEnableSlider)
639   Возвращает FCursorReply::Cursor(EMouseCursor::Default)
642 Возвращает bDragging.Get() ? FCursorReply::Cursor(EMouseCursor::None) : FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1557719"></a>

## SSpinBox::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 648 · function

```
bool SSpinBox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 648–652

```
651 Возвращает true
```

<a id="sym-1557720"></a>

## SSpinBox::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 655 · function

```
FReply SSpinBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 655–666

```
657 Если (!bDragging.Get() && (InFocusEvent.GetCause() == EFocusCause::Navigation || InFocusEvent.GetCause() == EFocusCause::SetDirectly))
659   Вызывает EnterTextMode()
660   Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), InFocusEvent.GetCause())
662 Иначе
664   Возвращает FReply::Unhandled()
```

<a id="sym-1557721"></a>

## SSpinBox::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 669 · function

```
FReply SSpinBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 669–705

```
671 Объявляет — const FKey Key = InKeyEvent.GetKey();
672 Если (Key == EKeys::Escape && HasMouseCapture())
674   Вызывает CancelMouseCapture()
675   Возвращает FReply::Handled().ReleaseMouseCapture().SetMousePos(CachedMousePosition)
677 Иначе
677   Если (Key == EKeys::Up || Key == EKeys::Right)
679     Объявляет — const NumericType LocalValueAttribute = ValueAttribute.Get();
680     Объявляет — const NumericType LocalDelta = Delta.Get() != 0 ? Delta.Get() : (NumericType)GetDefaultStepSize(InKeyEvent);
681     Записывает в InternalValue значение (double)LocalValueAttribute
682     Вызывает CommitValue(LocalValueAttribute + LocalDelta, InternalValue + (double)LocalDelta, CommittedViaArrowKey, ETextCommit::OnEnter)
683     Вызывает ExitTextMode()
684     Возвращает FReply::Handled()
686   Иначе
686     Если (Key == EKeys::Down || Key == EKeys::Left)
688       Объявляет — const NumericType LocalValueAttribute = ValueAttribute.Get();
689       Объявляет — const NumericType LocalDelta = Delta.Get() != 0 ? Delta.Get() : (NumericType)GetDefaultStepSize(InKeyEvent);
690       Записывает в InternalValue значение (double)LocalValueAttribute
691       Вызывает CommitValue(LocalValueAttribute - LocalDelta, InternalValue + (double)LocalDelta, CommittedViaArrowKey, ETextCommit::OnEnter)
692       Вызывает ExitTextMode()
693       Возвращает FReply::Handled()
695     Иначе
695       Если (Key == EKeys::Enter)
697         Записывает в InternalValue значение (double)ValueAttribute.Get()
698         Вызывает EnterTextMode()
699         Возвращает FReply::Handled().SetUserFocus(EditableText.ToSharedRef(), EFocusCause::Navigation)
701       Иначе
703         Возвращает FReply::Unhandled()
```

<a id="sym-1557722"></a>

## SSpinBox::HasKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 708 · function

```
bool SSpinBox::HasKeyboardFocus() const
```

AST · строки 708–712

```
711 Возвращает SCompoundWidget::HasKeyboardFocus() || (EditableText.IsValid() && EditableText->HasKeyboardFocus())
```

<a id="sym-1557723"></a>

## SSpinBox::GetValueAttribute

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 715 · function

```
TAttribute<NumericType> SSpinBox::GetValueAttribute() const
```

Возвращает результат ValueAttribute.ToAttribute с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–716

```
716 Возвращает ValueAttribute.ToAttribute(*this)
```

<a id="sym-1557724"></a>

## SSpinBox::GetValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 719 · function

```
NumericType SSpinBox::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–720

```
720 Возвращает ValueAttribute.Get()
```

<a id="sym-1557725"></a>

## SSpinBox::SetValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 723 · function

```
void SSpinBox::SetValue(TAttribute<NumericType> InValueAttribute,const bool bShouldCommit)
```

AST · строки 723–728

```
725 Вызывает ValueAttribute.Assign(*this, MoveTemp(InValueAttribute), ESlateAttributeBindAction::Initialize)
726 Объявляет — const NumericType LocalValueAttribute = ValueAttribute.Get();
727 Вызывает CommitValue(LocalValueAttribute, (double)LocalValueAttribute, ECommitMethod::CommittedViaCode, ETextCommit::Default, bShouldCommit)
```

<a id="sym-1557726"></a>

## SSpinBox::GetMinValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 731 · function

```
NumericType SSpinBox::GetMinValue() const
```

AST · строки 731–732

```
732 Возвращает MinValue.Get().Get(std::numeric_limits<NumericType>::lowest())
```

<a id="sym-1557727"></a>

## SSpinBox::SetMinValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 735 · function

```
void SSpinBox::SetMinValue(TAttribute<TOptional<NumericType>> InMinValue)
```

AST · строки 735–739

```
737 Вызывает MinValue.Assign(*this, MoveTemp(InMinValue), ESlateAttributeBindAction::Initialize)
738 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1557728"></a>

## SSpinBox::GetMaxValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 742 · function

```
NumericType SSpinBox::GetMaxValue() const
```

AST · строки 742–743

```
743 Возвращает MaxValue.Get().Get(std::numeric_limits<NumericType>::max())
```

<a id="sym-1557729"></a>

## SSpinBox::SetMaxValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 746 · function

```
void SSpinBox::SetMaxValue(TAttribute<TOptional<NumericType>> InMaxValue)
```

AST · строки 746–750

```
748 Вызывает MaxValue.Assign(*this, MoveTemp(InMaxValue), ESlateAttributeBindAction::Initialize)
749 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1557730"></a>

## SSpinBox::IsMinSliderValueBound

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 753 · function

```
bool SSpinBox::IsMinSliderValueBound() const
```

Возвращает результат MinSliderValue.IsBound с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–754

```
754 Возвращает MinSliderValue.IsBound(*this)
```

<a id="sym-1557731"></a>

## SSpinBox::GetMinSliderValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 757 · function

```
NumericType SSpinBox::GetMinSliderValue() const
```

AST · строки 757–758

```
758 Возвращает MinSliderValue.Get().Get(std::numeric_limits<NumericType>::lowest())
```

<a id="sym-1557732"></a>

## SSpinBox::SetMinSliderValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 761 · function

```
void SSpinBox::SetMinSliderValue(TAttribute<TOptional<NumericType>> InMinSliderValue)
```

AST · строки 761–765

```
763 Вызывает MinSliderValue.Assign(*this, InMinSliderValue.Get().IsSet() ? MoveTemp(InMinSliderValue) : MinValue.Get(), ESlateAttributeBindAction::Initialize)
764 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1557733"></a>

## SSpinBox::IsMaxSliderValueBound

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 768 · function

```
bool SSpinBox::IsMaxSliderValueBound() const
```

Возвращает результат MaxSliderValue.IsBound с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–769

```
769 Возвращает MaxSliderValue.IsBound(*this)
```

<a id="sym-1557734"></a>

## SSpinBox::GetMaxSliderValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 772 · function

```
NumericType SSpinBox::GetMaxSliderValue() const
```

AST · строки 772–773

```
773 Возвращает MaxSliderValue.Get().Get(std::numeric_limits<NumericType>::max())
```

<a id="sym-1557735"></a>

## SSpinBox::SetMaxSliderValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 776 · function

```
void SSpinBox::SetMaxSliderValue(TAttribute<TOptional<NumericType>> InMaxSliderValue)
```

AST · строки 776–780

```
778 Вызывает MaxSliderValue.Assign(*this, InMaxSliderValue.Get().IsSet() ? MoveTemp(InMaxSliderValue) : MaxValue.Get(), ESlateAttributeBindAction::Initialize)
779 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1557736"></a>

## SSpinBox::GetMinFractionalDigits

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 783 · function

```
int32 SSpinBox::GetMinFractionalDigits() const
```

AST · строки 783–784

```
784 Возвращает InterfaceAttr.Get()->GetMinFractionalDigits()
```

<a id="sym-1557737"></a>

## SSpinBox::SetMinFractionalDigits

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 787 · function

```
void SSpinBox::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & InMinFractionalDigits)
```

AST · строки 787–791

```
789 Вызывает InterfaceAttr.Get()->SetMinFractionalDigits((InMinFractionalDigits.Get().IsSet()) ? InMinFractionalDigits.Get() : MinFractionalDigits)
790 Записывает в bCachedValueStringDirty значение true
```

<a id="sym-1557738"></a>

## SSpinBox::GetMaxFractionalDigits

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 794 · function

```
int32 SSpinBox::GetMaxFractionalDigits() const
```

AST · строки 794–795

```
795 Возвращает InterfaceAttr.Get()->GetMaxFractionalDigits()
```

<a id="sym-1557739"></a>

## SSpinBox::SetMaxFractionalDigits

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 798 · function

```
void SSpinBox::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & InMaxFractionalDigits)
```

AST · строки 798–802

```
800 Вызывает InterfaceAttr.Get()->SetMaxFractionalDigits((InMaxFractionalDigits.Get().IsSet()) ? InMaxFractionalDigits.Get() : MaxFractionalDigits)
801 Записывает в bCachedValueStringDirty значение true
```

<a id="sym-1557740"></a>

## SSpinBox::GetAlwaysUsesDeltaSnap

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 805 · function

```
bool SSpinBox::GetAlwaysUsesDeltaSnap() const
```

Возвращает результат AlwaysUsesDeltaSnap.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–806

```
806 Возвращает AlwaysUsesDeltaSnap.Get()
```

<a id="sym-1557741"></a>

## SSpinBox::SetAlwaysUsesDeltaSnap

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 809 · function

```
void SSpinBox::SetAlwaysUsesDeltaSnap(bool bNewValue)
```

Передаёт управление AlwaysUsesDeltaSnap.Set с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 809–810

```
810 Вызывает AlwaysUsesDeltaSnap.Set(bNewValue)
```

<a id="sym-1557742"></a>

## SSpinBox::GetEnableSlider

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 813 · function

```
bool SSpinBox::GetEnableSlider() const
```

Возвращает результат EnableSlider.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–814

```
814 Возвращает EnableSlider.Get()
```

<a id="sym-1557743"></a>

## SSpinBox::SetEnableSlider

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 817 · function

```
void SSpinBox::SetEnableSlider(bool bNewValue)
```

Передаёт управление EnableSlider.Set с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 817–818

```
818 Вызывает EnableSlider.Set(bNewValue)
```

<a id="sym-1557744"></a>

## SSpinBox::GetDelta

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 821 · function

```
NumericType SSpinBox::GetDelta() const
```

Возвращает результат Delta.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–822

```
822 Возвращает Delta.Get()
```

<a id="sym-1557745"></a>

## SSpinBox::SetDelta

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 825 · function

```
void SSpinBox::SetDelta(NumericType InDelta)
```

Передаёт управление Delta.Assign с аргументами *this, InDelta. Сам вызов записан как отдельная инструкция.

AST · строки 825–826

```
826 Вызывает Delta.Assign(*this, InDelta)
```

<a id="sym-1557746"></a>

## SSpinBox::GetSliderExponent

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 829 · function

```
float SSpinBox::GetSliderExponent() const
```

Возвращает результат SliderExponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–830

```
830 Возвращает SliderExponent.Get()
```

<a id="sym-1557747"></a>

## SSpinBox::SetSliderExponent

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 833 · function

```
void SSpinBox::SetSliderExponent(TAttribute<float> InSliderExponent)
```

AST · строки 833–834

```
834 Вызывает SliderExponent.Assign(*this, MoveTemp(InSliderExponent))
```

<a id="sym-1557748"></a>

## SSpinBox::GetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 837 · function

```
float SSpinBox::GetMinDesiredWidth() const
```

Возвращает результат MinDesiredWidth.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–838

```
838 Возвращает MinDesiredWidth.Get()
```

<a id="sym-1557749"></a>

## SSpinBox::SetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 841 · function

```
void SSpinBox::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

AST · строки 841–842

```
842 Записывает в MinDesiredWidth значение MoveTemp(InMinDesiredWidth)
```

<a id="sym-1557750"></a>

## SSpinBox::GetWidgetStyle

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 845 · function

```
const FSpinBoxStyle * SSpinBox::GetWidgetStyle() const
```

AST · строки 845–846

```
846 Возвращает Style
```

<a id="sym-1557751"></a>

## SSpinBox::SetWidgetStyle

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 849 · function

```
void SSpinBox::SetWidgetStyle(const FSpinBoxStyle * InStyle)
```

Выполняет присваивание Style из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 849–850

```
850 Записывает в Style значение InStyle
```

<a id="sym-1557752"></a>

## SSpinBox::InvalidateStyle

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 853 · function

```
void SSpinBox::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 853–854

```
854 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557753"></a>

## SSpinBox::SetTextBlockFont

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 857 · function

```
void SSpinBox::SetTextBlockFont(FSlateFontInfo InFont)
```

AST · строки 857–858

```
858 Вызывает EditableText->SetFont(InFont)
858 Вызывает TextBlock->SetFont(InFont)
```

<a id="sym-1557754"></a>

## SSpinBox::SetTextJustification

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 861 · function

```
void SSpinBox::SetTextJustification(ETextJustify::Type InJustification)
```

AST · строки 861–862

```
862 Вызывает EditableText->SetJustification(InJustification)
862 Вызывает TextBlock->SetJustification(InJustification)
```

<a id="sym-1557755"></a>

## SSpinBox::SetTextClearKeyboardFocusOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 865 · function

```
void SSpinBox::SetTextClearKeyboardFocusOnCommit(bool bNewValue)
```

Передаёт управление EditableText->SetClearKeyboardFocusOnCommit с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 865–866

```
866 Вызывает EditableText->SetClearKeyboardFocusOnCommit(bNewValue)
```

<a id="sym-1557756"></a>

## SSpinBox::SetTextSelectAllTextOnCommit

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 869 · function

```
void SSpinBox::SetTextSelectAllTextOnCommit(bool bNewValue)
```

Передаёт управление EditableText->SetSelectAllTextOnCommit с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 869–870

```
870 Вызывает EditableText->SetSelectAllTextOnCommit(bNewValue)
```

<a id="sym-1557757"></a>

## SSpinBox::SetTextRevertTextOnEscape

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 873 · function

```
void SSpinBox::SetTextRevertTextOnEscape(bool bNewValue)
```

Передаёт управление EditableText->SetRevertTextOnEscape с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 873–874

```
874 Вызывает EditableText->SetRevertTextOnEscape(bNewValue)
```

<a id="sym-1557758"></a>

## SSpinBox::EnterTextMode

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 877 · function

```
void SSpinBox::EnterTextMode()
```

AST · строки 877–893

```
879 Вызывает TextBlock->SetVisibility(EVisibility::Collapsed)
880 Вызывает EditableText->SetVisibility(EVisibility::Visible)
882 Если (OnEditEditableText.IsBound())
884   Если (const TOptional<FText> OptionalOverrideEditableText = OnEditEditableText.Execute(ValueAttribute.Get()))
886     Объявляет — const FText OverrideEditableText = OptionalOverrideEditableText.GetValue();
888     Вызывает EditableText->SetText(OverrideEditableText)
889     Вызывает EditableText->SetEditableText(OverrideEditableText)
892 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557759"></a>

## SSpinBox::ExitTextMode

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 896 · function

```
void SSpinBox::ExitTextMode()
```

AST · строки 896–901

```
898 Вызывает TextBlock->SetVisibility(EVisibility::Visible)
899 Вызывает EditableText->SetVisibility(EVisibility::Collapsed)
900 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1557760"></a>

## SSpinBox::GetValueAsString

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 904 · function

```
FString SSpinBox::GetValueAsString() const
```

AST · строки 904–914

```
906 Объявляет — NumericType CurrentValue = ValueAttribute.Get();
907 Если (!bCachedValueStringDirty && CurrentValue == CachedExternalValue)
909   Возвращает CachedValueString
912 Записывает в bCachedValueStringDirty значение false
913 Возвращает InterfaceAttr.Get()->ToString(CurrentValue)
```

<a id="sym-1557761"></a>

## SSpinBox::GetValueAsText

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 917 · function

```
FText SSpinBox::GetValueAsText() const
```

AST · строки 917–920

```
919 Возвращает FText::FromString(GetValueAsString())
```

<a id="sym-1557762"></a>

## SSpinBox::GetDisplayValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 923 · function

```
FText SSpinBox::GetDisplayValue() const
```

AST · строки 923–934

```
925 Если (OnGetDisplayValue.IsBound())
927   Объявляет — const TOptional<FText> OverrideValue = OnGetDisplayValue.Execute(ValueAttribute.Get());
928   Если (OverrideValue.IsSet())
930     Возвращает OverrideValue.GetValue()
933 Возвращает FText::FromString(GetValueAsString())
```

<a id="sym-1557763"></a>

## SSpinBox::TextField_OnTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 937 · function

```
void SSpinBox::TextField_OnTextChanged(const FText & NewText)
```

AST · строки 937–974

```
939 Если (!bIsTextChanging)
941   Объявляет — TGuardValue<bool> TextChangedGuard(bIsTextChanging, true);
944   Объявляет — FString Data = NewText.ToString();
945   Объявляет — int32 NumValidChars = Data.Len();
947   Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> Interface = InterfaceAttr.Get();
949   Цикл — for (int32 Index = 0; Index < Data.Len(); ++Index)
951     Если (!Interface->IsCharacterValid(Data[Index]))
953       Записывает в NumValidChars значение Index
954       Выходит из ближайшего цикла или switch — break;
958   Если (NumValidChars < Data.Len())
960     Объявляет — FString ValidData = NumValidChars > 0 ? Data.Left(NumValidChars) : GetValueAsString();
961     Вызывает EditableText->SetEditableText(FText::FromString(ValidData))
965   Если (bBroadcastValueChangesPerKey && FCString::IsNumeric(*Data))
967     Объявляет — TOptional<NumericType> NewValue = Interface->FromString(Data, ValueAttribute.Get());
968     Если (NewValue.IsSet())
970       Вызывает CommitValue(NewValue.GetValue(), static_cast<double>(NewValue.GetValue()), CommittedViaCode, ETextCommit::Default)
```

<a id="sym-1557764"></a>

## SSpinBox::TextField_OnTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 977 · function

```
void SSpinBox::TextField_OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 977–990

```
979 Если (CommitInfo != ETextCommit::OnEnter)
981   Вызывает ExitTextMode()
984 Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> Interface = InterfaceAttr.Get();
985 Объявляет — TOptional<NumericType> NewValue = Interface->FromString(NewText.ToString(), ValueAttribute.Get());
986 Если (NewValue.IsSet())
988   Вызывает CommitValue(NewValue.GetValue(), (double)NewValue.GetValue(), CommittedViaTypeIn, CommitInfo)
```

<a id="sym-1557765"></a>

## SSpinBox::CommitValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 993 · function

```
void SSpinBox::CommitValue(NumericType NewValue,double NewSpinValue,ECommitMethod CommitMethod,ETextCommit::Type OriginalCommitInfo,const bool bShouldCommit)
```

AST · строки 993–1084

```
995 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSpinBox_CommitValue)
996 Если (CommitMethod == CommittedViaSpin || CommitMethod == CommittedViaArrowKey)
998   Объявляет — const NumericType LocalMinSliderValue = GetMinSliderValue();
999   Объявляет — const NumericType LocalMaxSliderValue = GetMaxSliderValue();
1000   Записывает в NewValue значение FMath::Clamp<NumericType>(NewValue, LocalMinSliderValue, LocalMaxSliderValue)
1001   Записывает в NewSpinValue значение FMath::Clamp<double>(NewSpinValue, (double)LocalMinSliderValue, (double)LocalMaxSliderValue)
1005 Объявляет — const NumericType LocalMinValue = GetMinValue();
1006 Объявляет — const NumericType LocalMaxValue = GetMaxValue();
1007 Записывает в NewValue значение FMath::Clamp<NumericType>(NewValue, LocalMinValue, LocalMaxValue)
1008 Записывает в NewSpinValue значение FMath::Clamp<double>(NewSpinValue, (double)LocalMinValue, (double)LocalMaxValue)
1011 Если (!ValueAttribute.IsBound(*this))
1013   Вызывает ValueAttribute.Assign(*this, NewValue)
1016 Вызывает ValueAttribute.UpdateNow(*this)
1019 Если (CommitMethod == CommittedViaSpin)
1021   Объявляет — const NumericType CurrentValue = ValueAttribute.Get();
1023   Если (CurrentValue != CachedExternalValue)
1025     Записывает в NewValue значение CurrentValue
1026     Записывает в NewSpinValue значение (double)CurrentValue
1031 Записывает в InternalValue значение NewSpinValue
1033 Объявляет — const bool bAlwaysUsesDeltaSnap = GetAlwaysUsesDeltaSnap();
1035 Если (CommitMethod == CommittedViaSpin || CommitMethod == CommittedViaArrowKey || bAlwaysUsesDeltaSnap)
1037   Объявляет — NumericType CurrentDelta = Delta.Get();
1038   Если (CurrentDelta != NumericType())
1040     Записывает в NewValue значение FMath::GridSnap<NumericType>(NewValue, CurrentDelta)
1045 Если (SupportDynamicSliderMaxValue.Get() && ValueAttribute.Get() > GetMaxSliderValue())
1047   Вызывает ApplySliderMaxValueChanged(float(ValueAttribute.Get() - GetMaxSliderValue()), true)
1049 Иначе
1049   Если (SupportDynamicSliderMinValue.Get() && ValueAttribute.Get() < GetMinSliderValue())
1051     Вызывает ApplySliderMinValueChanged(float(ValueAttribute.Get() - GetMinSliderValue()), true)
1054 Если (CommitMethod == CommittedViaTypeIn || CommitMethod == CommittedViaArrowKey || bShouldCommit)
1056   Вызывает OnValueCommitted.ExecuteIfBound(NewValue, OriginalCommitInfo)
1059 Вызывает OnValueChanged.ExecuteIfBound(NewValue)
1061 Если (!ValueAttribute.IsBound(*this))
1063   Вызывает ValueAttribute.Assign(*this, NewValue)
1065 Вызывает ValueAttribute.UpdateNow(*this)
1068 Объявляет — const NumericType CurrentValue = ValueAttribute.Get();
1069 Если (CachedExternalValue != CurrentValue || bCachedValueStringDirty)
1071   Объявляет — TSharedPtr<INumericTypeInterface<NumericType>> Interface = InterfaceAttr.Get();
1073   Записывает в CachedExternalValue значение ValueAttribute.Get()
1074   Записывает в CachedValueString значение Interface->ToString(CachedExternalValue)
1075   Записывает в bCachedValueStringDirty значение false
1079 Если (!this->HasMouseCapture())
1081   Вызывает bDragging.Assign(*this, false)
1082   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
```

<a id="sym-1557766"></a>

## SSpinBox::NotifyValueCommitted

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1087 · function

```
void SSpinBox::NotifyValueCommitted(NumericType CurrentValue) const
```

AST · строки 1087–1093

```
1091 Вызывает OnValueCommitted.ExecuteIfBound(CurrentValue, ETextCommit::OnEnter)
1092 Вызывает OnEndSliderMovement.ExecuteIfBound(CurrentValue)
```

<a id="sym-1557767"></a>

## SSpinBox::IsInTextMode

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1096 · function

```
bool SSpinBox::IsInTextMode() const
```

AST · строки 1096–1099

```
1098 Возвращает (EditableText->GetVisibility() == EVisibility::Visible)
```

<a id="sym-1557768"></a>

## SSpinBox::Fraction

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1102 · function

```
float SSpinBox::Fraction(double InValue,double InMinValue,double InMaxValue)
```

AST · строки 1102–1109

```
1104 Объявляет — const double HalfMax = InMaxValue * 0.5;
1105 Объявляет — const double HalfMin = InMinValue * 0.5;
1106 Объявляет — const double HalfVal = InValue * 0.5;
1108 Возвращает (float)FMath::Clamp((HalfVal - HalfMin) / (HalfMax - HalfMin), 0.0, 1.0)
```

<a id="sym-1557769"></a>

## SSpinBox::GetInputEventMultiplier

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1112 · function

```
float SSpinBox::GetInputEventMultiplier(const FInputEvent & InEvent) const
```

AST · строки 1112–1140

```
1114 Объявляет — float Multiplier = 1.f;
1116 Если (InEvent.IsShiftDown())
1118   Если (InEvent.IsAltDown())
1120     Записывает в Multiplier значение ShiftAltMultiplier.Get()
1122   Иначе
1124     Записывает в Multiplier значение ShiftMultiplier.Get()
1127 Иначе
1127   Если (InEvent.IsControlDown())
1129     Если (InEvent.IsAltDown())
1131       Записывает в Multiplier значение CtrlAltMultiplier.Get()
1133     Иначе
1135       Записывает в Multiplier значение CtrlMultiplier.Get()
1139 Возвращает Multiplier
```

<a id="sym-1557770"></a>

## SSpinBox::UpdateIsSpinRangeUnlimited

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1143 · function

```
void SSpinBox::UpdateIsSpinRangeUnlimited()
```

AST · строки 1143–1146

```
1145 Записывает в bUnlimitedSpinRange значение !((MinValue.Get().IsSet() && MaxValue.Get().IsSet()) || (MinSliderValue.Get().IsSet() && MaxSliderValue.Get().IsSet()))
```

<a id="sym-1557771"></a>

## SSpinBox::GetTextMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1149 · function

```
float SSpinBox::GetTextMinDesiredWidth() const
```

AST · строки 1149–1152

```
1151 Возвращает FMath::Max(0.0f, MinDesiredWidth.Get() - (float)Style->ArrowsImage.ImageSize.X)
```

<a id="sym-1557772"></a>

## SSpinBox::IsCharacterValid

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1155 · function

```
bool SSpinBox::IsCharacterValid(TCHAR InChar) const
```

AST · строки 1155–1158

```
1157 Возвращает InterfaceAttr.Get()->IsCharacterValid(InChar)
```

<a id="sym-1557773"></a>

## SSpinBox::RoundIfIntegerValue

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1161 · function

```
NumericType SSpinBox::RoundIfIntegerValue(double ValueToRound) const
```

AST · строки 1161–1177

```
1163 Объявляет — constexpr bool bIsIntegral = TIsIntegral<NumericType>::Value;
1164 Объявляет — constexpr bool bCanBeRepresentedInDouble = std::numeric_limits<double>::digits >= std::numeric_limits<NumericType>::digits;
1165 Если (bIsIntegral && !bCanBeRepresentedInDouble)
1167   Возвращает (NumericType)FMath::Clamp<double>(FMath::FloorToDouble(ValueToRound + 0.5), -1.0 * (double)(1ll << std::numeric_limits<double>::digits), (double)(1ll << std::numeric_limits<double>::digits))
1169 Иначе
1169   Если (bIsIntegral)
1171     Возвращает (NumericType)FMath::Clamp<double>(FMath::FloorToDouble(ValueToRound + 0.5), (double)std::numeric_limits<NumericType>::lowest(), (double)std::numeric_limits<NumericType>::max())
1173   Иначе
1175     Возвращает (NumericType)FMath::Clamp<double>(ValueToRound, (double)std::numeric_limits<NumericType>::lowest(), (double)std::numeric_limits<NumericType>::max())
```

<a id="sym-1557774"></a>

## SSpinBox::CancelMouseCapture

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1180 · function

```
void SSpinBox::CancelMouseCapture()
```

AST · строки 1180–1187

```
1182 Вызывает bDragging.Assign(*this, false)
1183 Записывает в PointerDraggingSliderIndex значение INDEX_NONE
1185 Записывает в InternalValue значение (double)PreDragValue
1186 Вызывает NotifyValueCommitted(PreDragValue)
```

<a id="sym-1557775"></a>

## SSpinBox::GetDefaultStepSize

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1190 · function

```
double SSpinBox::GetDefaultStepSize(const FInputEvent & InputEvent)
```

AST · строки 1190–1199

```
1192 Объявляет — const bool bIsSmallStep = (GetMaxSliderValue() - GetMinSliderValue()) <= SmallStepSizeMax;
1193 Объявляет — double Step = bIsSmallStep ? SmallStepSize : StepSize;
1196 Обновляет Step операцией *= с GetInputEventMultiplier(InputEvent)
1198 Возвращает Step
```

<a id="sym-1557776"></a>

## SSpinBox::ResetCachedValueString

Source/Runtime/Slate/Private/Widgets/Input/SSpinBox.cpp, строка 1202 · function

```
void SSpinBox::ResetCachedValueString()
```

AST · строки 1202–1207

```
1204 Объявляет — const NumericType CurrentValue = ValueAttribute.Get();
1205 Записывает в CachedExternalValue значение CurrentValue
1206 Записывает в CachedValueString значение InterfaceAttr.Get()->ToString(CachedExternalValue)
```

<a id="sym-1557777"></a>

## SSubMenuHandler::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 6 · function

```
void SSubMenuHandler::Construct(const FArguments & InArgs,TWeakPtr<SMenuOwner> InMenuOwner)
```

AST · строки 6–41

```
8 Записывает в MenuOwnerWidget значение InMenuOwner
10 Объявляет — TSharedPtr< SWidget > ChildSlotWidget;
12 Если (InArgs._MenuAnchor.IsValid())
14   Записывает в MenuAnchor значение InArgs._MenuAnchor
15   Записывает в ChildSlotWidget значение InArgs._Content.Widget
17 Иначе
20   Если (InArgs._OnGetMenuContent.IsBound() || InArgs._MenuContent.IsValid())
22     Записывает в ChildSlotWidget значение SAssignNew(MenuAnchor, SMenuAnchor) .Placement(InArgs._Placement) .OnGetMenuContent(InArgs._OnGetMenuContent) .MenuContent(InArgs._MenuContent) [ InArgs._Content.Widget ]
30   Иначе
32     Записывает в ChildSlotWidget значение InArgs._Content.Widget
37 Операция — this->ChildSlot [ ChildSlotWidget.ToSharedRef() ]
```

<a id="sym-1557778"></a>

## SSubMenuHandler::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 43 · function

```
void SSubMenuHandler::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 43–81

```
45 Объявляет — TSharedPtr< SMenuOwner > PinnedMenuOwnerWidget( MenuOwnerWidget.Pin() );
46 Вызывает check( PinnedMenuOwnerWidget.IsValid() )
50 Объявляет — TSharedPtr< const SMenuAnchor > OpenedMenuAnchor = PinnedMenuOwnerWidget->GetOpenMenu();
51 Объявляет — const bool bSubMenuAlreadyOpen = ( OpenedMenuAnchor.IsValid() && OpenedMenuAnchor->IsOpen() );
52 Объявляет — bool bMouseEnteredTowardSubMenu = false;
54 Если ( bSubMenuAlreadyOpen )
56   Объявляет — const FVector2D& SubMenuPosition = OpenedMenuAnchor->GetMenuPosition();
57   Объявляет — const bool bIsMenuTowardRight = MouseEvent.GetScreenSpacePosition().X < SubMenuPosition.X;
58   Объявляет — const bool bDidMouseEnterTowardRight = MouseEvent.GetCursorDelta().X >= 0.0f;
59   Записывает в bMouseEnteredTowardSubMenu значение ( bIsMenuTowardRight == bDidMouseEnterTowardRight )
63 Если (MenuAnchor.IsValid())
65   Вызывает check( PinnedMenuOwnerWidget.IsValid() )
68   Объявляет — TSharedPtr< SMenuAnchor > PinnedMenuAnchor( MenuAnchor.Pin() );
69   Если ( PinnedMenuOwnerWidget->GetOpenMenu() != PinnedMenuAnchor )
71     Объявляет — const bool bClobber = bSubMenuAlreadyOpen && bMouseEnteredTowardSubMenu;
72     Вызывает RequestSubMenuToggle( true, bClobber )
75 Иначе
78   Объявляет — const bool bClobber = bSubMenuAlreadyOpen && bMouseEnteredTowardSubMenu;
79   Вызывает RequestSubMenuToggle( false, bClobber )
```

<a id="sym-1557779"></a>

## SSubMenuHandler::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 83 · function

```
void SSubMenuHandler::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 83–89

```
85 Вызывает SCompoundWidget::OnMouseLeave( MouseEvent )
88 Вызывает CancelPendingSubMenu()
```

<a id="sym-1557780"></a>

## SSubMenuHandler::ShouldSubMenuAppearHovered

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 91 · function

```
bool SSubMenuHandler::ShouldSubMenuAppearHovered() const
```

AST · строки 91–96

```
95 Возвращает MenuAnchor.IsValid() && MenuAnchor.Pin()->IsOpen() && !MenuOwnerWidget.Pin()->IsHovered()
```

<a id="sym-1557781"></a>

## SSubMenuHandler::RequestSubMenuToggle

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 98 · function

```
void SSubMenuHandler::RequestSubMenuToggle(bool bOpenMenu,const bool bClobber,const bool bImmediate)
```

AST · строки 98–116

```
100 Если (MenuAnchor.IsValid())
102   Если (bImmediate)
104     Вызывает UpdateSubMenuState(0, 0, true)
106   Иначе
109     Объявляет — float TimeToSubMenuOpen = bClobber ? MultiBoxConstants::SubMenuClobberTime : MultiBoxConstants::SubMenuOpenTime;
110     Если (!ActiveTimerHandle.IsValid())
112       Записывает в ActiveTimerHandle значение RegisterActiveTimer(TimeToSubMenuOpen, FWidgetActiveTimerDelegate::CreateSP(this, &SSubMenuHandler::UpdateSubMenuState, bOpenMenu))
```

<a id="sym-1557782"></a>

## SSubMenuHandler::CancelPendingSubMenu

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 118 · function

```
void SSubMenuHandler::CancelPendingSubMenu()
```

AST · строки 118–128

```
123 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
124 Если (PinnedActiveTimerHandle.IsValid())
126   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
```

<a id="sym-1557783"></a>

## SSubMenuHandler::IsSubMenuOpen

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 130 · function

```
bool SSubMenuHandler::IsSubMenuOpen() const
```

AST · строки 130–133

```
132 Возвращает MenuAnchor.IsValid() && MenuAnchor.Pin()->IsOpen()
```

<a id="sym-1557784"></a>

## SSubMenuHandler::UpdateSubMenuState

Source/Runtime/Slate/Private/Widgets/Input/SSubMenuHandler.cpp, строка 135 · function

```
EActiveTimerReturnType SSubMenuHandler::UpdateSubMenuState(double InCurrentTime,float InDeltaTime,bool bWantsOpen)
```

AST · строки 135–169

```
137 Объявляет — TSharedPtr< SMenuOwner > PinnedMenuOwnerWidget(MenuOwnerWidget.Pin());
138 Вызывает check(PinnedMenuOwnerWidget.IsValid())
140 Если (bWantsOpen)
144   Вызывает check(MenuAnchor.IsValid())
148   Объявляет — TSharedPtr< SMenuAnchor > PinnedMenuAnchor(MenuAnchor.Pin());
149   Если (PinnedMenuOwnerWidget->GetOpenMenu() != PinnedMenuAnchor)
151     Вызывает PinnedMenuOwnerWidget->CloseSummonedMenus()
154     Если (PinnedMenuAnchor.IsValid())
156       Вызывает PinnedMenuAnchor->SetIsOpen(true)
160     Вызывает PinnedMenuOwnerWidget->SetSummonedMenu(PinnedMenuAnchor.ToSharedRef())
163 Иначе
165   Вызывает PinnedMenuOwnerWidget->CloseSummonedMenus()
168 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1557785"></a>

## SSuggestionTextBox::SSuggestionTextBox

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 14 · function

```
SSuggestionTextBox::SSuggestionTextBox()
```

AST · строки 14–17

```
15 Инициализирует — : IgnoreUIUpdate(false) , SelectedSuggestion(-1)
17 Пустое тело функции.
```

<a id="sym-1557786"></a>

## SSuggestionTextBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 23 · function

```
void SSuggestionTextBox::Construct(const FArguments & InArgs)
```

AST · строки 23–80

```
25 Записывает в SuggestionTextStyle значение InArgs._SuggestionTextStyle
27 Записывает в OnShowingHistory значение InArgs._OnShowingHistory
28 Записывает в OnShowingSuggestions значение InArgs._OnShowingSuggestions
29 Записывает в OnTextChanged значение InArgs._OnTextChanged
30 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
32 Записывает в CommitsOnSuggestionSelected значение InArgs._CommitOnSuggestionSelected.Get()
34 Вызывает FSlateApplication::Get().OnFocusChanging().AddSP(this, &SSuggestionTextBox::OnGlobalFocusChanging)
36 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .Placement(MenuPlacement_ComboBox) [ SAssignNew(TextBox, SEditableTextBox) .BackgroundColor(InArgs._BackgroundColor) .ClearKeyboardFocusOnCommit(InArgs._ClearKeyboardFocusOnCommit) .ErrorReporting(InArgs._ErrorReporting) .Font(InArgs._Font) .ForegroundColor(InArgs._ForegroundColor) .HintText(InArgs._HintText) .IsCaretMovedWhenGainFocus(InArgs._IsCaretMovedWhenGainFocus) .MinDesiredWidth(InArgs._MinDesiredWidth) .RevertTextOnEscape(InArgs._RevertTextOnEscape) .SelectAllTextOnCommit(InArgs._SelectAllTextOnCommit) .SelectAllTextWhenFocused(InArgs._SelectAllTextWhenFocused) .Style(InArgs._TextStyle) .Text(InArgs._Text) .OnKeyDownHandler(this, &SSuggestionTextBox::OnKeyDown) .OnTextChanged(this, &SSuggestionTextBox::HandleTextBoxTextChanged) .OnTextCommitted(this, &SSuggestionTextBox::HandleTextBoxTextCommitted) ] .MenuContent ( SNew(SBorder) .BorderImage(InArgs._BackgroundImage) .Padding(FMargin(2)) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(InArgs._SuggestionListMaxHeight) [ SAssignNew(SuggestionListView, SListView< TSharedPtr<FString> >) .ListItemsSource(&Suggestions) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SSuggestionTextBox::HandleSuggestionListViewGenerateRow) .OnSelectionChanged(this, &SSuggestionTextBox::HandleSuggestionListViewSelectionChanged) ] ] ) ]
```

<a id="sym-1557787"></a>

## SSuggestionTextBox::SetText

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 83 · function

```
void SSuggestionTextBox::SetText(const TAttribute<FText> & InNewText)
```

AST · строки 83–90

```
85 Записывает в IgnoreUIUpdate значение true
87 Вызывает TextBox->SetText(InNewText)
89 Записывает в IgnoreUIUpdate значение false
```

<a id="sym-1557788"></a>

## SSuggestionTextBox::ClearSuggestions

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 96 · function

```
void SSuggestionTextBox::ClearSuggestions()
```

AST · строки 96–102

```
98 Записывает в SelectedSuggestion значение -1
100 Вызывает MenuAnchor->SetIsOpen(false)
101 Вызывает Suggestions.Empty()
```

<a id="sym-1557789"></a>

## SSuggestionTextBox::FocusTextBox

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 105 · function

```
void SSuggestionTextBox::FocusTextBox()
```

AST · строки 105–111

```
107 Объявляет — FWidgetPath TextBoxPath;
109 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(TextBox.ToSharedRef(), TextBoxPath)
110 Вызывает FSlateApplication::Get().SetKeyboardFocus(TextBoxPath, EFocusCause::SetDirectly)
```

<a id="sym-1557790"></a>

## SSuggestionTextBox::GetSelectedSuggestionString

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 114 · function

```
FString SSuggestionTextBox::GetSelectedSuggestionString() const
```

AST · строки 114–119

```
116 Объявляет — FString SuggestionString = *Suggestions[SelectedSuggestion];
118 Возвращает SuggestionString.Replace(TEXT("\t"), TEXT(""))
```

<a id="sym-1557791"></a>

## SSuggestionTextBox::MarkActiveSuggestion

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 122 · function

```
void SSuggestionTextBox::MarkActiveSuggestion()
```

AST · строки 122–145

```
124 Записывает в IgnoreUIUpdate значение true
126 Если (SelectedSuggestion >= 0)
128   Объявляет — TSharedPtr<FString> Suggestion = Suggestions[SelectedSuggestion];
130   Вызывает SuggestionListView->SetSelection(Suggestion)
132   Если (!SuggestionListView->IsItemVisible(Suggestion))
134     Вызывает SuggestionListView->RequestScrollIntoView(Suggestion)
137   Вызывает TextBox->SetText(FText::FromString(GetSelectedSuggestionString()))
139 Иначе
141   Вызывает SuggestionListView->ClearSelection()
144 Записывает в IgnoreUIUpdate значение false
```

<a id="sym-1557792"></a>

## SSuggestionTextBox::SetSuggestions

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 148 · function

```
void SSuggestionTextBox::SetSuggestions(TArray<FString> & SuggestionStrings,bool InHistoryMode)
```

AST · строки 148–187

```
150 Объявляет — FString SelectionText;
153 Если ((SelectedSuggestion >= 0) && (SelectedSuggestion < Suggestions.Num()))
155   Записывает в SelectionText значение *Suggestions[SelectedSuggestion]
158 Записывает в SelectedSuggestion значение -1
161 Вызывает Suggestions.Empty()
163 Цикл — for (int32 i = 0; i < SuggestionStrings.Num(); ++i)
165   Вызывает Suggestions.Add(MakeShareable(new FString(SuggestionStrings[i])))
167   Если (SuggestionStrings[i] == SelectionText)
169     Записывает в SelectedSuggestion значение i
173 Если (Suggestions.Num())
176   Вызывает MenuAnchor->SetIsOpen(true, false)
178   Объявляет — int32 SuggestionIndexToScrollIntoView = FMath::Max(0, SelectedSuggestion);
179   Вызывает SuggestionListView->RequestScrollIntoView(Suggestions[SuggestionIndexToScrollIntoView])
181   Вызывает FocusTextBox()
183 Иначе
185   Вызывает MenuAnchor->SetIsOpen(false)
```

<a id="sym-1557793"></a>

## SSuggestionTextBox::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 193 · function

```
void SSuggestionTextBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 193–196

```
194 Пустое тело функции.
```

<a id="sym-1557794"></a>

## SSuggestionTextBox::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 199 · function

```
FReply SSuggestionTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 199–295

```
201 Объявляет — const FString& InputTextStr = TextBox->GetText().ToString();
203 Если (MenuAnchor->IsOpen())
205   Если (KeyEvent.GetKey() == EKeys::Up)
208     Если (SelectedSuggestion < 0)
210       Записывает в SelectedSuggestion значение Suggestions.Num() - 1
212     Иначе
214       Операция — --SelectedSuggestion
217     Вызывает MarkActiveSuggestion()
219     Возвращает FReply::Handled()
221   Иначе
221     Если (KeyEvent.GetKey() == EKeys::Down)
224       Если (SelectedSuggestion < Suggestions.Num() - 1)
226         Операция — ++SelectedSuggestion
228       Иначе
230         Записывает в SelectedSuggestion значение -1
233       Вызывает MarkActiveSuggestion()
235       Возвращает FReply::Handled()
237     Иначе
237       Если (KeyEvent.GetKey() == EKeys::Enter && CommitsOnSuggestionSelected && SuggestionListView->GetNumItemsSelected() > 0)
239         Вызывает HandleTextBoxTextCommitted(FText::FromString(*Suggestions[SelectedSuggestion]), ETextCommit::OnEnter)
241       Иначе
241         Если (KeyEvent.GetKey() == EKeys::Tab)
244           Если (Suggestions.Num())
246             Если ((SelectedSuggestion >= 0) && (SelectedSuggestion < Suggestions.Num()))
248               Вызывает MarkActiveSuggestion()
249               Вызывает HandleTextBoxTextCommitted(TextBox->GetText(), ETextCommit::OnEnter)
251             Иначе
253               Записывает в SelectedSuggestion значение 0
255               Вызывает MarkActiveSuggestion()
259           Возвращает FReply::Handled()
262 Иначе
264   Если ((KeyEvent.GetKey() == EKeys::Up) || (KeyEvent.GetKey() == EKeys::Down))
267     Если (OnShowingHistory.IsBound())
269       Объявляет — TArray<FString> HistoryStrings;
271       Вызывает OnShowingHistory.ExecuteIfBound(HistoryStrings)
273       Если (HistoryStrings.Num() > 0)
275         Вызывает SetSuggestions(HistoryStrings, true)
277         Если (KeyEvent.GetKey() == EKeys::Up)
279           Записывает в SelectedSuggestion значение HistoryStrings.Num() - 1
281         Иначе
283           Записывает в SelectedSuggestion значение 0
286         Вызывает MarkActiveSuggestion()
290     Возвращает FReply::Handled()
294 Возвращает FReply::Unhandled()
```

<a id="sym-1557795"></a>

## SSuggestionTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 298 · function

```
bool SSuggestionTextBox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–301

```
300 Возвращает true
```

<a id="sym-1557796"></a>

## SSuggestionTextBox::HandleSuggestionListViewGenerateRow

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 307 · function

```
TSharedRef<ITableRow> SSuggestionTextBox::HandleSuggestionListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 307–330

```
309 Объявляет — FString Left, Right, Combined;
311 Если (Text->Split(TEXT("\t"), &Left, &Right))
313   Записывает в Combined значение Left + Right
315 Иначе
317   Записывает в Combined значение *Text
320 Возвращает SNew(STableRow<TSharedPtr<FString> >, OwnerTable) [ SNew(SBox) [ SNew(STextBlock) .HighlightText(this, &SSuggestionTextBox::HandleSuggestionListWidgetHighlightText) .TextStyle( SuggestionTextStyle ) .Text( FText::FromString(Combined) ) ] ]
```

<a id="sym-1557797"></a>

## SSuggestionTextBox::HandleSuggestionListViewSelectionChanged

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 333 · function

```
void SSuggestionTextBox::HandleSuggestionListViewSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 333–356

```
335 Если (!IgnoreUIUpdate)
337   Цикл — for (int32 i = 0; i < Suggestions.Num(); ++i)
339     Если (NewValue == Suggestions[i])
341       Записывает в SelectedSuggestion значение i
343       Вызывает MarkActiveSuggestion()
345       Если (CommitsOnSuggestionSelected)
347         Вызывает HandleTextBoxTextCommitted(FText::FromString(*NewValue.Get()), ETextCommit::OnEnter)
350       Вызывает FocusTextBox()
352       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1557798"></a>

## SSuggestionTextBox::HandleSuggestionListWidgetHighlightText

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 358 · function

```
FText SSuggestionTextBox::HandleSuggestionListWidgetHighlightText() const
```

Возвращает результат TextBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает TextBox->GetText()
```

<a id="sym-1557799"></a>

## SSuggestionTextBox::HandleTextBoxTextChanged

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 363 · function

```
void SSuggestionTextBox::HandleTextBoxTextChanged(const FText & InText)
```

AST · строки 363–391

```
365 Вызывает OnTextChanged.ExecuteIfBound(InText)
367 Если (!IgnoreUIUpdate)
369   Объявляет — const FString& InputTextStr = TextBox->GetText().ToString();
371   Если (!InputTextStr.IsEmpty() && OnShowingSuggestions.IsBound())
373     Объявляет — TArray<FString> SuggestionStrings;
375     Вызывает OnShowingSuggestions.ExecuteIfBound(InText.ToString(), SuggestionStrings)
377     Цикл — for (int32 Index = 0; Index < SuggestionStrings.Num(); ++Index)
379       Объявляет — FString& StringRef = SuggestionStrings[Index];
381       Записывает в StringRef значение StringRef.Left(InputTextStr.Len()) + TEXT("\t") + StringRef.RightChop(InputTextStr.Len())
384     Вызывает SetSuggestions(SuggestionStrings, false)
386   Иначе
388     Вызывает ClearSuggestions()
```

<a id="sym-1557800"></a>

## SSuggestionTextBox::HandleTextBoxTextCommitted

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 394 · function

```
void SSuggestionTextBox::HandleTextBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 394–405

```
396 Если (!MenuAnchor->IsOpen())
398   Вызывает OnTextCommitted.ExecuteIfBound(InText, CommitInfo)
401 Если ((CommitInfo == ETextCommit::OnEnter) || (CommitInfo == ETextCommit::OnCleared))
403   Вызывает ClearSuggestions()
```

<a id="sym-1557801"></a>

## SSuggestionTextBox::OnGlobalFocusChanging

Source/Runtime/Slate/Private/Widgets/Input/SSuggestionTextBox.cpp, строка 408 · function

```
void SSuggestionTextBox::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 408–419

```
410 Если (TextBox.IsValid() && OldFocusedWidgetPath.ContainsWidget(TextBox.Get()) && FocusEvent.GetCause() == EFocusCause::Mouse)
413   Если (VerticalBox.IsValid() && !NewFocusedWidgetPath.ContainsWidget(VerticalBox.Get()))
415     Вызывает ClearSuggestions()
416     Вызывает OnTextCommitted.ExecuteIfBound(TextBox->GetText(), ETextCommit::Type::OnUserMovedFocus)
```

<a id="sym-1557802"></a>

## STextComboBox::Construct

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 6 · function

```
void STextComboBox::Construct(const FArguments & InArgs)
```

AST · строки 6–32

```
8 Записывает в SelectionChanged значение InArgs._OnSelectionChanged
9 Записывает в GetTextLabelForItem значение InArgs._OnGetTextLabelForItem
10 Записывает в Font значение InArgs._Font
13 Операция — this->ChildSlot [ SAssignNew(StringCombo, SComboBox< TSharedPtr<FString> > ) .ComboBoxStyle(InArgs._ComboBoxStyle) .ButtonStyle(InArgs._ButtonStyle) .OptionsSource(InArgs.GetOptionsSource()) .OnGenerateWidget(this, &STextComboBox::MakeItemWidget) .OnSelectionChanged(this, &STextComboBox::OnSelectionChanged) .OnComboBoxOpening(InArgs._OnComboBoxOpening) .InitiallySelectedItem(InArgs._InitiallySelectedItem) .ContentPadding(InArgs._ContentPadding) [ SNew(STextBlock) .ColorAndOpacity(InArgs._ColorAndOpacity) .Text(this, &STextComboBox::GetSelectedTextLabel) .Font(InArgs._Font) ] ]
31 Записывает в SelectedItem значение StringCombo->GetSelectedItem()
```

<a id="sym-1557803"></a>

## STextComboBox::GetItemTextLabel

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 34 · function

```
FText STextComboBox::GetItemTextLabel(TSharedPtr<FString> StringItem) const
```

AST · строки 34–47

```
36 Если (!StringItem.IsValid())
38   Возвращает FText::GetEmpty()
42 Возвращает FText::FromString( (GetTextLabelForItem.IsBound()) ? GetTextLabelForItem.Execute(StringItem) : *StringItem )
```

<a id="sym-1557804"></a>

## STextComboBox::GetSelectedTextLabel

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 49 · function

```
FText STextComboBox::GetSelectedTextLabel() const
```

AST · строки 49–53

```
51 Объявляет — TSharedPtr<FString> StringItem = StringCombo->GetSelectedItem();
52 Возвращает GetItemTextLabel(StringItem)
```

<a id="sym-1557805"></a>

## STextComboBox::MakeItemWidget

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 55 · function

```
TSharedRef<SWidget> STextComboBox::MakeItemWidget(TSharedPtr<FString> StringItem)
```

AST · строки 55–62

```
57 Вызывает check( StringItem.IsValid() )
59 Возвращает SNew(STextBlock) .Text(this, &STextComboBox::GetItemTextLabel, StringItem) .Font(Font)
```

<a id="sym-1557806"></a>

## STextComboBox::OnSelectionChanged

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 64 · function

```
void STextComboBox::OnSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 64–71

```
66 Если (Selection.IsValid())
68   Записывает в SelectedItem значение Selection
70 Вызывает SelectionChanged.ExecuteIfBound(Selection, SelectInfo)
```

<a id="sym-1557807"></a>

## STextComboBox::SetSelectedItem

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 73 · function

```
void STextComboBox::SetSelectedItem(TSharedPtr<FString> NewSelection)
```

Передаёт управление StringCombo->SetSelectedItem с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает StringCombo->SetSelectedItem(NewSelection)
```

<a id="sym-1557808"></a>

## STextComboBox::RefreshOptions

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 78 · function

```
void STextComboBox::RefreshOptions()
```

Передаёт управление StringCombo->RefreshOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает StringCombo->RefreshOptions()
```

<a id="sym-1557809"></a>

## STextComboBox::ClearSelection

Source/Runtime/Slate/Private/Widgets/Input/STextComboBox.cpp, строка 83 · function

```
void STextComboBox::ClearSelection()
```

Передаёт управление StringCombo->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает StringCombo->ClearSelection()
```

<a id="sym-1557810"></a>

## STextComboPopup::Construct

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 7 · function

```
void STextComboPopup::Construct(const FArguments & InArgs)
```

AST · строки 7–67

```
9 Записывает в OnTextChosen значение InArgs._OnTextChosen
12 Цикл — for(int32 i=0; i<InArgs._TextOptions.Num(); i++)
14   Вызывает Strings.Add( MakeShareable( new FString( InArgs._TextOptions[i] ) ) )
18 Операция — this->ChildSlot [ SNew(SBorder) . BorderImage(FCoreStyle::Get().GetBrush("PopupText.Background")) . Padding(10.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text( InArgs._Label ) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StringCombo, SComboBox< TSharedPtr<FString> >) .OptionsSource( &Strings ) .OnGenerateWidget( this, &STextComboPopup::MakeItemWidget ) .OnSelectionChanged(this, &STextComboPopup::OnSelectionChanged) [ SNew (STextBlock) .Text(this, &STextComboPopup::GetSelectedItem) ] ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(OkButton, SButton) .Text( NSLOCTEXT("UnrealEd", "OK", "OK")) .OnClicked( this, &STextComboPopup::OnOK ) ] ] ]
54 Записывает в SelectedItem значение (Strings.Num() > 0) ? Strings[0] : MakeShareable(new FString())
59 Вызывает StringCombo->RefreshOptions()
61 Вызывает StringCombo->SetSelectedItem(SelectedItem)
63 Если (InArgs._AutoFocus)
65   Вызывает RegisterActiveTimer(0.016f, FWidgetActiveTimerDelegate::CreateSP(this, &STextComboPopup::TickAutoFocus))
```

<a id="sym-1557811"></a>

## STextComboPopup::TickAutoFocus

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 69 · function

```
EActiveTimerReturnType STextComboPopup::TickAutoFocus(double InCurrentTime,float InDeltaTime)
```

AST · строки 69–83

```
71 Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
72 Если (!OwnerWindow.IsValid())
74   Возвращает EActiveTimerReturnType::Stop
76 Иначе
76   Если (FSlateApplication::Get().HasFocusedDescendants(OwnerWindow.ToSharedRef()))
78     Вызывает FocusDefaultWidget()
79     Возвращает EActiveTimerReturnType::Stop
82 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1557812"></a>

## STextComboPopup::MakeItemWidget

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 85 · function

```
TSharedRef<SWidget> STextComboPopup::MakeItemWidget(TSharedPtr<FString> StringItem)
```

AST · строки 85–91

```
88 Вызывает check( StringItem.IsValid() )
89 Возвращает SNew(STextBlock) .Text(FText::FromString(*StringItem))
```

<a id="sym-1557813"></a>

## STextComboPopup::GetSelectedItem

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 93 · function

```
FText STextComboPopup::GetSelectedItem() const
```

Возвращает результат FText::FromString с аргументами *SelectedItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–97

```
96 Возвращает FText::FromString(*SelectedItem)
```

<a id="sym-1557814"></a>

## STextComboPopup::OnSelectionChanged

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 99 · function

```
void STextComboPopup::OnSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 99–105

```
101 Если (Selection.IsValid())
103   Записывает в SelectedItem значение Selection
```

<a id="sym-1557815"></a>

## STextComboPopup::OnOK

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 107 · function

```
FReply STextComboPopup::OnOK()
```

AST · строки 107–114

```
109 Если (SelectedItem.IsValid() && OnTextChosen.IsBound())
111   Вызывает OnTextChosen.Execute(*SelectedItem)
113 Возвращает FReply::Handled()
```

<a id="sym-1557816"></a>

## STextComboPopup::FocusDefaultWidget

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 116 · function

```
void STextComboPopup::FocusDefaultWidget()
```

AST · строки 116–121

```
118 Объявляет — FWidgetPath FocusMe;
119 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked( StringCombo.ToSharedRef(), FocusMe )
120 Вызывает FSlateApplication::Get().SetKeyboardFocus( FocusMe, EFocusCause::SetDirectly )
```

<a id="sym-1557817"></a>

## STextComboPopup::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Input/STextComboPopup.cpp, строка 123 · function

```
FReply STextComboPopup::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 123–131

```
125 Если (InKeyEvent.GetKey() == EKeys::Enter)
127   Возвращает OnOK()
130 Возвращает FReply::Unhandled()
```

<a id="sym-1557818"></a>

## STextEntryPopup::Construct

Source/Runtime/Slate/Private/Widgets/Input/STextEntryPopup.cpp, строка 10 · function

```
void STextEntryPopup::Construct(const FArguments & InArgs)
```

AST · строки 10–65

```
13 Вызывает WidgetWithDefaultFocus.Reset()
15 Операция — this->ChildSlot [ SNew(SBorder) . BorderImage(FCoreStyle::Get().GetBrush("PopupText.Background")) . Padding(10.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .MaxWidth(InArgs._MaxWidth) [ SAssignNew(Box, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text( InArgs._Label ) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(WidgetWithDefaultFocus, SEditableTextBox) .MinDesiredWidth(10.0f) .Text( InArgs._DefaultText ) .OnTextCommitted( InArgs._OnTextCommitted ) .OnTextChanged( InArgs._OnTextChanged ) .OnVerifyTextChanged( InArgs._OnVerifyTextChanged ) .HintText( InArgs._HintText ) .SelectAllTextWhenFocused( InArgs._SelectAllTextWhenFocused ) .ClearKeyboardFocusOnCommit( InArgs._ClearKeyboardFocusOnCommit ) ] ] ] ]
50 Записывает в ErrorReporting значение InArgs._ErrorReporting
51 Если ( ErrorReporting.IsValid() )
53   Операция — Box->AddSlot() .AutoHeight() .Padding(3,0) [ ErrorReporting->AsWidget() ]
61 Если (InArgs._AutoFocus)
63   Вызывает RegisterActiveTimer(0.016f, FWidgetActiveTimerDelegate::CreateSP(this, &STextEntryPopup::TickAutoFocus))
```

<a id="sym-1557819"></a>

## STextEntryPopup::TickAutoFocus

Source/Runtime/Slate/Private/Widgets/Input/STextEntryPopup.cpp, строка 67 · function

```
EActiveTimerReturnType STextEntryPopup::TickAutoFocus(double InCurrentTime,float InDeltaTime)
```

AST · строки 67–81

```
69 Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
70 Если (!OwnerWindow.IsValid())
72   Возвращает EActiveTimerReturnType::Stop
74 Иначе
74   Если (FSlateApplication::Get().HasFocusedDescendants(OwnerWindow.ToSharedRef()))
76     Вызывает FocusDefaultWidget()
77     Возвращает EActiveTimerReturnType::Stop
80 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1557820"></a>

## STextEntryPopup::FocusDefaultWidget

Source/Runtime/Slate/Private/Widgets/Input/STextEntryPopup.cpp, строка 83 · function

```
void STextEntryPopup::FocusDefaultWidget()
```

AST · строки 83–89

```
86 Объявляет — FWidgetPath FocusMe;
87 Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked( WidgetWithDefaultFocus.ToSharedRef(), FocusMe )
88 Вызывает FSlateApplication::Get().SetKeyboardFocus( FocusMe, EFocusCause::SetDirectly )
```

<a id="sym-1557821"></a>

## STextEntryPopup::SetError

Source/Runtime/Slate/Private/Widgets/Input/STextEntryPopup.cpp, строка 91 · function

```
void STextEntryPopup::SetError(const FText & InError)
```

AST · строки 91–94

```
93 Вызывает SetError( InError.ToString() )
```

<a id="sym-1557822"></a>

## STextEntryPopup::SetError

Source/Runtime/Slate/Private/Widgets/Input/STextEntryPopup.cpp, строка 96 · function

```
void STextEntryPopup::SetError(const FString & InError)
```

AST · строки 96–117

```
98 Если ( !ErrorReporting.IsValid() )
101   Объявляет — TSharedPtr<SErrorText> ErrorTextWidget;
102   Операция — Box->AddSlot() .AutoHeight() .Padding(3,0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3,1) [ SAssignNew( ErrorTextWidget, SErrorText ) ] ]
114   Записывает в ErrorReporting значение ErrorTextWidget
116 Вызывает ErrorReporting->SetError( InError )
```

<a id="sym-1557823"></a>

## GetScaleFactor

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 12 · function

```
float GetScaleFactor(const FGeometry & Geometry)
```

AST · строки 12–18

```
14 Объявляет — const float DesiredWidth = 1024.0f;
16 Объявляет — float UndoDPIScaling = 1.0f / Geometry.Scale;
17 Возвращает (Geometry.GetDrawSize().GetMax() / DesiredWidth) * UndoDPIScaling
```

<a id="sym-1557824"></a>

## SVirtualJoystick::GetBaseOpacity

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 20 · function

```
float SVirtualJoystick::GetBaseOpacity()
```

AST · строки 20–23

```
22 Возвращает (State == State_Active || State == State_CountingDownToInactive) ? ActiveOpacity : InactiveOpacity
```

<a id="sym-1557825"></a>

## SVirtualJoystick::FControlData::Reset

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 25 · function

```
void SVirtualJoystick::FControlData::Reset()
```

Выполняет присваивание VisualCenter из CorrectedCenter. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 25–29

```
28 Записывает в VisualCenter значение CorrectedCenter
```

<a id="sym-1557826"></a>

## SVirtualJoystick::Construct

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 31 · function

```
void SVirtualJoystick::Construct(const FArguments & InArgs)
```

AST · строки 31–38

```
33 Записывает в bVisible значение true
34 Записывает в bPreventReCenter значение false
37 Вызывает FSlateApplication::Get().GetPlatformApplication()->OnDisplayMetricsChanged().AddSP(this, &SVirtualJoystick::HandleDisplayMetricsChanged)
```

<a id="sym-1557827"></a>

## SVirtualJoystick::HandleDisplayMetricsChanged

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 40 · function

```
void SVirtualJoystick::HandleDisplayMetricsChanged(const FDisplayMetrics & NewDisplayMetric)
```

AST · строки 40–47

```
43 Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
45   Записывает в Controls[ControlIndex].bHasBeenPositioned значение false
```

<a id="sym-1557828"></a>

## SVirtualJoystick::SetGlobalParameters

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 49 · function

```
void SVirtualJoystick::SetGlobalParameters(float InActiveOpacity,float InInactiveOpacity,float InTimeUntilDeactive,float InTimeUntilReset,float InActivationDelay,bool InbPreventReCenter,float InStartupDelay)
```

AST · строки 49–64

```
51 Записывает в ActiveOpacity значение InActiveOpacity
52 Записывает в InactiveOpacity значение InInactiveOpacity
53 Записывает в TimeUntilDeactive значение InTimeUntilDeactive
54 Записывает в TimeUntilReset значение InTimeUntilReset
55 Записывает в ActivationDelay значение InActivationDelay
56 Записывает в StartupDelay значение InStartupDelay
58 Записывает в bPreventReCenter значение InbPreventReCenter
60 Если (StartupDelay > 0.f)
62   Записывает в State значение State_WaitForStart
```

<a id="sym-1557829"></a>

## SVirtualJoystick::ShouldDisplayTouchInterface

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 66 · function

```
bool SVirtualJoystick::ShouldDisplayTouchInterface()
```

AST · строки 66–73

```
68 Объявляет — bool bAlwaysShowTouchInterface = false;
69 Вызывает GConfig->GetBool(TEXT("/Script/Engine.InputSettings"), TEXT("bAlwaysShowTouchInterface"), bAlwaysShowTouchInterface, GInputIni)
72 Возвращает FPlatformMisc::GetUseVirtualJoysticks() || bAlwaysShowTouchInterface || (FSlateApplication::Get().IsFakingTouchEvents() && FPlatformMisc::ShouldDisplayTouchInterfaceOnFakingTouchEvents())
```

<a id="sym-1557830"></a>

## ResolveRelativePosition

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 75 · function

```
float ResolveRelativePosition(float Position,float RelativeTo,float ScaleFactor)
```

AST · строки 75–98

```
78 Если (Position < -1.0f)
80   Возвращает RelativeTo + Position * ScaleFactor
83 Иначе
83   Если (Position < 0.0f)
85     Возвращает RelativeTo + Position * RelativeTo
88   Иначе
88     Если (Position <= 1.0f)
90       Возвращает Position * RelativeTo
93     Иначе
95       Возвращает Position * ScaleFactor
```

<a id="sym-1557831"></a>

## PositionIsInside

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 100 · function

```
bool PositionIsInside(const FVector2D & Center,const FVector2D & Position,const FVector2D & BoxSize)
```

AST · строки 100–107

```
102 Возвращает Position.X >= Center.X - BoxSize.X * 0.5f && Position.X <= Center.X + BoxSize.X * 0.5f && Position.Y >= Center.Y - BoxSize.Y * 0.5f && Position.Y <= Center.Y + BoxSize.Y * 0.5f
```

<a id="sym-1557832"></a>

## SVirtualJoystick::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 109 · function

```
int32 SVirtualJoystick::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 109–155

```
111 Объявляет — int32 RetLayerId = LayerId;
113 Если (bVisible)
115   Объявляет — FLinearColor ColorAndOpacitySRGB = InWidgetStyle.GetColorAndOpacityTint();
116   Записывает в ColorAndOpacitySRGB.A значение CurrentOpacity
118   Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
120     Объявляет — const FControlData& Control = Controls[ControlIndex];
122     Если (Control.Info.Image2.IsValid())
124       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry( Control.CorrectedVisualSize, FSlateLayoutTransform(Control.VisualCenter - FVector2D(Control.CorrectedVisualSize.X * 0.5f, Control.CorrectedVisualSize.Y * 0.5f)) ), Control.Info.Image2->GetSlateBrush(), ESlateDrawEffect::None, ColorAndOpacitySRGB )
137     Если (Control.Info.Image1.IsValid())
139       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry( Control.CorrectedThumbSize, FSlateLayoutTransform(Control.VisualCenter + Control.ThumbPosition - FVector2D(Control.CorrectedThumbSize.X * 0.5f, Control.CorrectedThumbSize.Y * 0.5f)) ), Control.Info.Image1->GetSlateBrush(), ESlateDrawEffect::None, ColorAndOpacitySRGB )
154 Возвращает RetLayerId
```

<a id="sym-1557833"></a>

## SVirtualJoystick::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 157 · function

```
FVector2D SVirtualJoystick::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FVector2D(100, 100)
```

<a id="sym-1557834"></a>

## SVirtualJoystick::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 162 · function

```
bool SVirtualJoystick::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–165

```
164 Возвращает false
```

<a id="sym-1557835"></a>

## SVirtualJoystick::OnTouchStarted

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 167 · function

```
FReply SVirtualJoystick::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 167–216

```
171 Объявляет — FVector2D LocalCoord = MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition());
173 Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
175   Объявляет — FControlData& Control = Controls[ControlIndex];
178   Если (Control.CapturedPointerIndex == -1)
180     Если (PositionIsInside(Control.CorrectedCenter, LocalCoord, Control.CorrectedInteractionSize))
183       Вызывает AlignBoxIntoScreen(LocalCoord, Control.CorrectedVisualSize, MyGeometry.GetLocalSize())
185       Записывает в Control.CapturedPointerIndex значение Event.GetPointerIndex()
187       Если (ActivationDelay == 0.f)
189         Записывает в CurrentOpacity значение ActiveOpacity
191         Если (!bPreventReCenter)
193           Записывает в Control.VisualCenter значение LocalCoord
196         Если (HandleTouch(ControlIndex, LocalCoord, MyGeometry.GetLocalSize()))
198           Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
201       Иначе
203         Записывает в Control.bNeedUpdatedCenter значение true
204         Записывает в Control.ElapsedTime значение 0.f
205         Записывает в Control.NextCenter значение LocalCoord
207         Возвращает FReply::Unhandled()
215 Возвращает FReply::Unhandled()
```

<a id="sym-1557836"></a>

## SVirtualJoystick::OnTouchMoved

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 218 · function

```
FReply SVirtualJoystick::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 218–241

```
220 Объявляет — FVector2D LocalCoord = MyGeometry.AbsoluteToLocal( Event.GetScreenSpacePosition() );
222 Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
224   Объявляет — FControlData& Control = Controls[ControlIndex];
227   Если (Control.CapturedPointerIndex == Event.GetPointerIndex())
229     Если (Control.bNeedUpdatedCenter)
231       Возвращает FReply::Unhandled()
233     Иначе
233       Если (HandleTouch(ControlIndex, LocalCoord, MyGeometry.GetLocalSize()))
235         Возвращает FReply::Handled()
240 Возвращает FReply::Unhandled()
```

<a id="sym-1557837"></a>

## SVirtualJoystick::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 243 · function

```
FReply SVirtualJoystick::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 243–271

```
245 Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
247   Объявляет — FControlData& Control = Controls[ControlIndex];
250   Если (Control.CapturedPointerIndex == Event.GetPointerIndex())
253     Записывает в Control.ThumbPosition значение FVector2D(0, 0)
254     Записывает в Control.CapturedPointerIndex значение -1
257     Записывает в Control.bSendOneMoreEvent значение true
260     Если (Control.bNeedUpdatedCenter)
262       Записывает в Control.bNeedUpdatedCenter значение false
263       Возвращает FReply::Unhandled()
266     Возвращает FReply::Handled().ReleaseMouseCapture()
270 Возвращает FReply::Unhandled()
```

<a id="sym-1557838"></a>

## SVirtualJoystick::ComputeThumbPosition

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 273 · function

```
FVector2D SVirtualJoystick::ComputeThumbPosition(int32 ControlIndex,const FVector2D & LocalCoord,float * OutDistanceToTouchSqr,float * OutDistanceToEdgeSqr)
```

AST · строки 273–324

```
275 Объявляет — float DistanceToTouchSqr = 0.0f;
276 Объявляет — float DistanceToEdgeSqr = 0.0f;
277 Объявляет — FVector2D Position;
278 Объявляет — const FControlData& Control = Controls[ControlIndex];
281 Объявляет — FVector2D Offset = LocalCoord - Control.VisualCenter;
283 Если (Offset == FVector2D(0, 0))
285   Записывает в Position значение Offset
287 Иначе
290   Записывает в DistanceToTouchSqr значение Offset.SizeSquared()
291   Объявляет — float Angle = FMath::Atan2(Offset.Y, Offset.X);
294   Объявляет — float CosAngle = FMath::Cos(Angle);
295   Объявляет — float SinAngle = FMath::Sin(Angle);
296   Объявляет — float XTerm = CosAngle / (Control.CorrectedVisualSize.X * 0.5f);
297   Объявляет — float YTerm = SinAngle / (Control.CorrectedVisualSize.Y * 0.5f);
298   Объявляет — float XYTermSqr = XTerm * XTerm + YTerm * YTerm;
299   Записывает в DistanceToEdgeSqr значение 1.0f / XYTermSqr
302   Если (DistanceToTouchSqr > DistanceToEdgeSqr)
304     Объявляет — float DistanceToEdge = FMath::InvSqrt(XYTermSqr);
305     Записывает в Position значение FVector2D(DistanceToEdge * CosAngle, DistanceToEdge * SinAngle)
307   Иначе
309     Записывает в Position значение Offset
313 Если (OutDistanceToTouchSqr != nullptr)
315   Записывает в *OutDistanceToTouchSqr значение DistanceToTouchSqr
318 Если (OutDistanceToEdgeSqr != nullptr)
320   Записывает в *OutDistanceToEdgeSqr значение DistanceToEdgeSqr
323 Возвращает Position
```

<a id="sym-1557839"></a>

## SVirtualJoystick::HandleTouch

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 326 · function

```
bool SVirtualJoystick::HandleTouch(int32 ControlIndex,const FVector2D & LocalCoord,const FVector2D & ScreenSize)
```

AST · строки 326–336

```
328 Объявляет — FControlData& Control = Controls[ControlIndex];
329 Записывает в Control.ThumbPosition значение ComputeThumbPosition(ControlIndex, LocalCoord)
331 Объявляет — FVector2D AbsoluteThumbPos = Control.ThumbPosition + Controls[ControlIndex].VisualCenter;
332 Вызывает AlignBoxIntoScreen(AbsoluteThumbPos, Control.CorrectedThumbSize, ScreenSize)
333 Записывает в Control.ThumbPosition значение AbsoluteThumbPos - Controls[ControlIndex].VisualCenter
335 Возвращает true
```

<a id="sym-1557840"></a>

## SVirtualJoystick::Tick

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 338 · function

```
void SVirtualJoystick::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 338–542

```
340 Если (State == State_WaitForStart || State == State_CountingDownToStart)
342   Записывает в CurrentOpacity значение 0.f
344 Иначе
347   Записывает в CurrentOpacity значение FMath::Lerp(CurrentOpacity, GetBaseOpacity(), OPACITY_LERP_RATE * InDeltaTime)
351 Объявляет — int32 NumActiveControls = 0;
354 Объявляет — float ScaleFactor = GetScaleFactor(AllottedGeometry);
356 Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
358   Объявляет — FControlData& Control = Controls[ControlIndex];
360   Если (Control.bNeedUpdatedCenter)
362     Обновляет Control.ElapsedTime операцией += с InDeltaTime
363     Если (Control.ElapsedTime > ActivationDelay)
365       Записывает в Control.bNeedUpdatedCenter значение false
366       Записывает в CurrentOpacity значение ActiveOpacity
368       Если (!bPreventReCenter)
370         Записывает в Control.VisualCenter значение Control.NextCenter
373       Вызывает HandleTouch(ControlIndex, Control.NextCenter, AllottedGeometry.GetLocalSize())
379   Если (!Control.bHasBeenPositioned || ScaleFactor != PreviousScalingFactor)
381     Объявляет — const FControlInfo& ControlInfo = Control.Info;
384     Записывает в Control.CorrectedCenter значение FVector2D(ResolveRelativePosition(ControlInfo.Center.X, AllottedGeometry.GetLocalSize().X, ScaleFactor), ResolveRelativePosition(ControlInfo.Center.Y, AllottedGeometry.GetLocalSize().Y, ScaleFactor))
385     Записывает в Control.VisualCenter значение Control.CorrectedCenter
386     Записывает в Control.CorrectedVisualSize значение FVector2D(ResolveRelativePosition(ControlInfo.VisualSize.X, AllottedGeometry.GetLocalSize().X, ScaleFactor), ResolveRelativePosition(ControlInfo.VisualSize.Y, AllottedGeometry.GetLocalSize().Y, ScaleFactor))
387     Записывает в Control.CorrectedInteractionSize значение FVector2D(ResolveRelativePosition(ControlInfo.InteractionSize.X, AllottedGeometry.GetLocalSize().X, ScaleFactor), ResolveRelativePosition(ControlInfo.InteractionSize.Y, AllottedGeometry.GetLocalSize().Y, ScaleFactor))
388     Записывает в Control.CorrectedThumbSize значение FVector2D(ResolveRelativePosition(ControlInfo.ThumbSize.X, AllottedGeometry.GetLocalSize().X, ScaleFactor), ResolveRelativePosition(ControlInfo.ThumbSize.Y, AllottedGeometry.GetLocalSize().Y, ScaleFactor))
389     Записывает в Control.CorrectedInputScale значение ControlInfo.InputScale
390     Записывает в Control.bHasBeenPositioned значение true
393   Если (Control.CapturedPointerIndex >= 0 || Control.bSendOneMoreEvent)
396     Объявляет — bool bButtonPressed = !Control.bSendOneMoreEvent;
398     Записывает в Control.bSendOneMoreEvent значение false
401     Объявляет — FVector2D ThumbScaledOffset = FVector2D(Control.ThumbPosition.X * 2.0f / Control.CorrectedVisualSize.X, Control.ThumbPosition.Y * 2.0f / Control.CorrectedVisualSize.Y);
402     Объявляет — float ThumbSquareSum = ThumbScaledOffset.X * ThumbScaledOffset.X + ThumbScaledOffset.Y * ThumbScaledOffset.Y;
403     Объявляет — float ThumbMagnitude = FMath::Sqrt(ThumbSquareSum);
404     Объявляет — FVector2D ThumbNormalized = FVector2D(0.f, 0.f);
405     Если (ThumbSquareSum > SMALL_NUMBER)
407       Объявляет — const float Scale = 1.0f / ThumbMagnitude;
408       Записывает в ThumbNormalized значение FVector2D(ThumbScaledOffset.X * Scale, ThumbScaledOffset.Y * Scale)
412     Объявляет — float ToSquareScale = fabs(ThumbNormalized.Y) > fabs(ThumbNormalized.X) ? FMath::Sqrt((ThumbNormalized.X * ThumbNormalized.X) / (ThumbNormalized.Y * ThumbNormalized.Y) + 1.0f) : ThumbNormalized.X == 0.0f ? 1.0f : FMath::Sqrt((ThumbNormalized.Y * ThumbNormalized.Y) / (ThumbNormalized.X * ThumbNormalized.X) + 1.0f);
416     Объявляет — FVector2D NormalizedOffset = ThumbNormalized * Control.CorrectedInputScale * ThumbMagnitude * ToSquareScale;
419     Объявляет — const FGamepadKeyNames::Type XAxis = (Control.Info.MainInputKey.IsValid() ? Control.Info.MainInputKey.GetFName() : (ControlIndex == 0 ? FGamepadKeyNames::LeftAnalogX : FGamepadKeyNames::RightAnalogX));
420     Объявляет — const FGamepadKeyNames::Type YAxis = (Control.Info.AltInputKey.IsValid() ? Control.Info.AltInputKey.GetFName() : (ControlIndex == 0 ? FGamepadKeyNames::LeftAnalogY : FGamepadKeyNames::RightAnalogY));
422     Вызывает FSlateApplication::Get().SetAllUserFocusToGameViewport()
424     Объявляет — FInputDeviceId PrimaryInputDevice = IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(FSlateApplicationBase::SlateAppPrimaryPlatformUser);
426     Объявляет — auto ApplyInput = [PrimaryInputDevice](const FGamepadKeyNames::Type KeyName, float Delta, bool bTreatAsButton, bool bPressed) { FKey Key(KeyName); if (Key.IsAnalog()) { FSlateApplication::Get().OnControllerAnalog(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, Delta); } else if (bTreatAsButton) { if (bPressed) { FSlateApplication::Get().OnControllerButtonPressed(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false); } else { FSlateApplication::Get().OnControllerButtonReleased(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false); } } else if (Delta != 0.0f) { FSlateApplication::Get().OnControllerButtonPressed(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false); } else { FSlateApplication::Get().OnControllerButtonReleased(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false); } };
454     Вызывает ApplyInput(XAxis, NormalizedOffset.X, Control.Info.bTreatAsButton, bButtonPressed)
457     Если (!Control.Info.bTreatAsButton)
459       Вызывает ApplyInput(YAxis, -NormalizedOffset.Y, false, bButtonPressed)
465   Если (Control.CapturedPointerIndex != -1)
467     Операция — NumActiveControls++
472 Записывает в PreviousScalingFactor значение ScaleFactor
475 Если (NumActiveControls > 0 || bPreventReCenter)
478   Записывает в State значение State_Active
480 Иначе
482   Выбор ветви — switch (State)
484     Ветка State_WaitForStart
486       Записывает в State значение State_CountingDownToStart
487       Записывает в Countdown значение StartupDelay
489       Выходит из ближайшего цикла или switch — break;
490     Ветка State_CountingDownToStart
492       Обновляет Countdown операцией -= с InDeltaTime
493       Если (Countdown <= 0.0f)
495         Записывает в State значение State_Inactive
497       Выходит из ближайшего цикла или switch — break;
498     Ветка State_Active
499       Если (NumActiveControls == 0)
502         Записывает в State значение State_CountingDownToInactive
503         Записывает в Countdown значение TimeUntilDeactive
505       Выходит из ближайшего цикла или switch — break;
507     Ветка State_CountingDownToInactive
509       Обновляет Countdown операцией -= с InDeltaTime
510       Если (Countdown <= 0.0f)
513         Если (TimeUntilReset > 0.0f)
515           Записывает в State значение State_CountingDownToReset
516           Записывает в Countdown значение TimeUntilReset
518         Иначе
521           Записывает в State значение State_Inactive
524       Выходит из ближайшего цикла или switch — break;
526     Ветка State_CountingDownToReset
527       Обновляет Countdown операцией -= с InDeltaTime
528       Если (Countdown <= 0.0f)
531         Цикл — for (int32 ControlIndex = 0; ControlIndex < Controls.Num(); ControlIndex++)
533           Вызывает Controls[ControlIndex].Reset()
537         Записывает в State значение State_Inactive
539       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1557841"></a>

## SVirtualJoystick::Tick::__anon84972d2a0102

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 427 · function

```
SVirtualJoystick::Tick::__anon84972d2a0102(const FGamepadKeyNames::Type KeyName, float Delta, bool bTreatAsButton, bool bPressed)
```

Лямбда AST · строки 427–452

```
426 Захват лямбды — [PrimaryInputDevice]
428 Объявляет — FKey Key(KeyName);
429 Если (Key.IsAnalog())
431   Вызывает FSlateApplication::Get().OnControllerAnalog(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, Delta)
433 Иначе
433   Если (bTreatAsButton)
435     Если (bPressed)
437       Вызывает FSlateApplication::Get().OnControllerButtonPressed(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false)
439     Иначе
441       Вызывает FSlateApplication::Get().OnControllerButtonReleased(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false)
444   Иначе
444     Если (Delta != 0.0f)
446       Вызывает FSlateApplication::Get().OnControllerButtonPressed(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false)
448     Иначе
450       Вызывает FSlateApplication::Get().OnControllerButtonReleased(KeyName, FSlateApplicationBase::SlateAppPrimaryPlatformUser, PrimaryInputDevice, false)
```

<a id="sym-1557842"></a>

## SVirtualJoystick::SetJoystickVisibility

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 544 · function

```
void SVirtualJoystick::SetJoystickVisibility(const bool bInVisible,const bool bInFade)
```

AST · строки 544–563

```
547 Если (!bInFade)
549   Если (bInVisible)
551     Записывает в CurrentOpacity значение GetBaseOpacity()
553   Иначе
555     Записывает в CurrentOpacity значение 0.f
559 Записывает в bVisible значение bInVisible
562 Вызывает SetVisibility(bVisible ? EVisibility::Visible : EVisibility::HitTestInvisible)
```

<a id="sym-1557843"></a>

## SVirtualJoystick::AddControl

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 565 · function

```
void SVirtualJoystick::AddControl(const FControlInfo & Control)
```

AST · строки 565–569

```
567 Объявляет — FControlData& ControlData = Controls.AddDefaulted_GetRef();
568 Записывает в ControlData.Info значение Control
```

<a id="sym-1557844"></a>

## SVirtualJoystick::ClearControls

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 571 · function

```
void SVirtualJoystick::ClearControls()
```

Передаёт управление Controls.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает Controls.Empty()
```

<a id="sym-1557845"></a>

## SVirtualJoystick::SetControls

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 576 · function

```
void SVirtualJoystick::SetControls(const TArray<FControlInfo> & InControls)
```

AST · строки 576–584

```
578 Вызывает ClearControls()
580 Перебор — for (const FControlInfo& ControlInfo : InControls)
582   Вызывает AddControl(ControlInfo)
```

<a id="sym-1557846"></a>

## SVirtualJoystick::AlignBoxIntoScreen

Source/Runtime/Slate/Private/Widgets/Input/SVirtualJoystick.cpp, строка 586 · function

```
void SVirtualJoystick::AlignBoxIntoScreen(FVector2D & Position,const FVector2D & Size,const FVector2D & ScreenSize)
```

AST · строки 586–613

```
588 Если (Size.X > ScreenSize.X || Size.Y > ScreenSize.Y)
590   Завершает вызов без значения
594 Если (Position.X - Size.X * 0.5f < 0.f)
596   Записывает в Position.X значение Size.X * 0.5f
599 Если (Position.X + Size.X * 0.5f > ScreenSize.X)
601   Записывает в Position.X значение ScreenSize.X - Size.X * 0.5f
604 Если (Position.Y - Size.Y * 0.5f < 0.f)
606   Записывает в Position.Y значение Size.Y * 0.5f
609 Если (Position.Y + Size.Y * 0.5f > ScreenSize.Y)
611   Записывает в Position.Y значение ScreenSize.Y - Size.Y * 0.5f
```

<a id="sym-1557847"></a>

## SVirtualKeyboardEntry::SVirtualKeyboardEntry

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 10 · function

```
SVirtualKeyboardEntry::SVirtualKeyboardEntry()
```

AST · строки 10–14

```
11 Инициализирует — : ScrollHelper(), bWasFocusedByLastMouseDown( false ), bIsChangingText( false )
14 Пустое тело функции.
```

<a id="sym-1557848"></a>

## SVirtualKeyboardEntry::Construct

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 22 · function

```
void SVirtualKeyboardEntry::Construct(const FArguments & InArgs)
```

AST · строки 22–37

```
24 Записывает в Text значение InArgs._Text
25 Записывает в HintText значение InArgs._HintText
27 Записывает в Font значение InArgs._Font
28 Записывает в ColorAndOpacity значение InArgs._ColorAndOpacity
29 Записывает в IsReadOnly значение InArgs._IsReadOnly
30 Записывает в ClearKeyboardFocusOnCommit значение InArgs._ClearKeyboardFocusOnCommit
31 Записывает в OnTextChanged значение InArgs._OnTextChanged
32 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
33 Записывает в MinDesiredWidth значение InArgs._MinDesiredWidth
34 Записывает в KeyboardType значение InArgs._KeyboardType
35 Записывает в VirtualKeyboardOptions значение InArgs._VirtualKeyboardOptions
36 Записывает в bEnableIntegratedKeyboard значение InArgs._EnableIntegratedKeyboard
```

<a id="sym-1557849"></a>

## SVirtualKeyboardEntry::SetText

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 39 · function

```
void SVirtualKeyboardEntry::SetText(const TAttribute<FText> & InNewText)
```

AST · строки 39–52

```
41 Записывает в EditedText значение InNewText.Get()
46 Если (!Text.IsBound())
48   Вызывает Text.Set(EditedText)
51 Записывает в bNeedsUpdate значение true
```

<a id="sym-1557850"></a>

## SVirtualKeyboardEntry::SetTextFromVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 54 · function

```
void SVirtualKeyboardEntry::SetTextFromVirtualKeyboard(const FText & InNewText,ETextEntryType TextEntryType)
```

AST · строки 54–74

```
56 Вызывает check(IsInGameThread())
60 Если (!Text.IsBound())
62   Вызывает Text.Set(InNewText)
65 Если (!InNewText.EqualTo(EditedText))
67   Записывает в EditedText значение InNewText
72   Записывает в bNeedsUpdate значение true
```

<a id="sym-1557851"></a>

## SVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 76 · function

```
void SVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard(int InSelStart,int InSelEnd)
```

AST · строки 76–80

```
78 Вызывает check(IsInGameThread())
```

<a id="sym-1557852"></a>

## SVirtualKeyboardEntry::RestoreOriginalText

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 85 · function

```
void SVirtualKeyboardEntry::RestoreOriginalText()
```

AST · строки 85–91

```
87 Если ( HasTextChangedFromOriginal() )
89   Вызывает SetTextFromVirtualKeyboard(OriginalText, ETextEntryType::TextEntryCanceled)
```

<a id="sym-1557853"></a>

## SVirtualKeyboardEntry::HasTextChangedFromOriginal

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 93 · function

```
bool SVirtualKeyboardEntry::HasTextChangedFromOriginal() const
```

AST · строки 93–96

```
95 Возвращает ( !IsReadOnly.Get() && !EditedText.EqualTo(OriginalText) )
```

<a id="sym-1557854"></a>

## SVirtualKeyboardEntry::SetFont

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 103 · function

```
void SVirtualKeyboardEntry::SetFont(const TAttribute<FSlateFontInfo> & InNewFont)
```

Выполняет присваивание Font из InNewFont. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в Font значение InNewFont
```

<a id="sym-1557855"></a>

## SVirtualKeyboardEntry::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 113 · function

```
bool SVirtualKeyboardEntry::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-1557856"></a>

## SVirtualKeyboardEntry::GetIsReadOnly

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 118 · function

```
bool SVirtualKeyboardEntry::GetIsReadOnly() const
```

Возвращает результат IsReadOnly.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает IsReadOnly.Get()
```

<a id="sym-1557857"></a>

## SVirtualKeyboardEntry::Tick

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 130 · function

```
void SVirtualKeyboardEntry::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 130–142

```
132 Если (bNeedsUpdate)
135   Вызывает OnTextChanged.ExecuteIfBound( HasKeyboardFocus() ? EditedText : Text.Get() )
136   Записывает в bNeedsUpdate значение false
141 Объявляет — const bool bShouldAppearFocused = HasKeyboardFocus();
```

<a id="sym-1557858"></a>

## SVirtualKeyboardEntry::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 149 · function

```
FVector2D SVirtualKeyboardEntry::ComputeDesiredSize(float) const
```

AST · строки 149–169

```
151 Объявляет — const FSlateFontInfo& FontInfo = Font.Get();
152 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
154 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(FontInfo);
156 Объявляет — FVector2D TextSize;
158 Объявляет — const FString StringToRender = GetStringToRender();
159 Если ( !StringToRender.IsEmpty() )
161   Записывает в TextSize значение FontMeasureService->Measure( StringToRender, FontInfo )
163 Иначе
165   Записывает в TextSize значение FontMeasureService->Measure( HintText.Get().ToString(), FontInfo )
168 Возвращает FVector2D( FMath::Max(TextSize.X, MinDesiredWidth.Get()), FMath::Max(TextSize.Y, FontMaxCharHeight) )
```

<a id="sym-1557859"></a>

## SVirtualKeyboardEntry::OnPaint

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 171 · function

```
int32 SVirtualKeyboardEntry::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 171–255

```
173 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
176 Объявляет — const int32 SelectionLayer = 0;
177 Объявляет — const int32 TextLayer = 1;
180 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
181 Объявляет — bool bIsReadonly = IsReadOnly.Get();
182 Объявляет — ESlateDrawEffect DrawEffects = (bEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
184 Объявляет — const FSlateFontInfo& FontInfo = Font.Get();
185 Объявляет — const FString VisibleText = GetStringToRender();
186 Объявляет — const FLinearColor ThisColorAndOpacity = ColorAndOpacity.Get().GetColor(InWidgetStyle);
187 Объявляет — const FLinearColor ColorAndOpacitySRGB = ThisColorAndOpacity * InWidgetStyle.GetColorAndOpacityTint();
188 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(FontInfo);
189 Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
192 Объявляет — const bool bShouldAppearFocused = HasKeyboardFocus();
194 Объявляет — const float DrawPositionY = ( AllottedGeometry.GetLocalSize().Y / 2 ) - ( FontMaxCharHeight / 2 );
196 Если (VisibleText.Len() == 0)
199   Объявляет — const FLinearColor HintTextColor = FLinearColor(ColorAndOpacitySRGB.R, ColorAndOpacitySRGB.G, ColorAndOpacitySRGB.B, 0.35f);
200   Объявляет — const FString ThisHintText = this->HintText.Get().ToString();
201   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + TextLayer, AllottedGeometry.ToPaintGeometry( AllottedGeometry.GetLocalSize(), FSlateLayoutTransform(FVector2f( 0.0, DrawPositionY )) ), ThisHintText, // Text FontInfo, // Font information (font name, size) DrawEffects, // Effects to use HintTextColor // Color )
211 Иначе
214   Ветка препроцессора — #if 0
220     Объявляет — const float ScrollAreaLeft = ScrollHelper.ToScrollerSpace( FVector2D::ZeroVector ).X;
221     Объявляет — const float ScrollAreaRight = ScrollHelper.ToScrollerSpace( AllottedGeometry.Size ).X;
222     Объявляет — const int32 FirstVisibleCharacter = FontMeasureService->FindCharacterIndexAtOffset( VisibleText, FontInfo, ScrollAreaLeft );
223     Объявляет — const int32 LastVisibleCharacter = FontMeasureService->FindCharacterIndexAtOffset( VisibleText, FontInfo, ScrollAreaRight );
224     Объявляет — const FString PotentiallyVisibleText( VisibleText.Mid( FirstVisibleCharacter, ( LastVisibleCharacter - FirstVisibleCharacter ) + 1 ) );
225     Объявляет — const float FirstVisibleCharacterPosition = FontMeasureService->Measure( VisibleText.Left( FirstVisibleCharacter ), FontInfo ).X;
227     Объявляет — const float TextVertOffset = FontMaxCharHeight;
228     Объявляет — const FVector2D DrawPosition = ScrollHelper.FromScrollerSpace( FVector2D( FirstVisibleCharacterPosition, DrawPositionY + TextVertOffset ) );
229     Объявляет — const FVector2D DrawSize = ScrollHelper.SizeFromScrollerSpace( AllottedGeometry.Size );
231     Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + TextLayer, AllottedGeometry.ToPaintGeometry( DrawPosition, DrawSize ), PotentiallyVisibleText, // Text FontInfo, // Font information (font name, size) DrawEffects, // Effects to use ColorAndOpacitySRGB // Color )
240     Ветка препроцессора — #else
242       Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + TextLayer, AllottedGeometry.ToPaintGeometry(AllottedGeometry.GetLocalSize(), FSlateLayoutTransform(FVector2f(0, DrawPositionY))), VisibleText, // Text FontInfo, // Font information (font name, size) DrawEffects, // Effects to use ColorAndOpacitySRGB // Color )
254 Возвращает LayerId + TextLayer
```

<a id="sym-1557860"></a>

## SVirtualKeyboardEntry::OnFocusReceived

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 257 · function

```
FReply SVirtualKeyboardEntry::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 257–267

```
260 Записывает в EditedText значение Text.Get()
262 Объявляет — int32 CaretPosition = EditedText.ToString().Len();
263 Объявляет — FSlateApplication& CurrentApp = FSlateApplication::Get();
264 Вызывает CurrentApp.ShowVirtualKeyboard(true, InFocusEvent.GetUser(), SharedThis(this))
266 Возвращает FReply::Handled()
```

<a id="sym-1557861"></a>

## SVirtualKeyboardEntry::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 274 · function

```
void SVirtualKeyboardEntry::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 274–298

```
277 Объявляет — ETextCommit::Type TextAction;
278 Выбор ветви — switch ( InFocusEvent.GetCause() )
280   Ветка EFocusCause::Navigation
281   Ветка EFocusCause::Mouse
282     Записывает в TextAction значение ETextCommit::OnUserMovedFocus
283     Выходит из ближайшего цикла или switch — break;
285   Ветка EFocusCause::Cleared
286     Записывает в TextAction значение ETextCommit::OnCleared
287     Выходит из ближайшего цикла или switch — break;
289   Ветка default
290     Записывает в TextAction значение ETextCommit::Default
291     Выходит из ближайшего цикла или switch — break;
294 Объявляет — FSlateApplication& CurrentApp = FSlateApplication::Get();
295 Вызывает CurrentApp.ShowVirtualKeyboard(false, InFocusEvent.GetUser())
297 Вызывает OnTextCommitted.ExecuteIfBound( EditedText, TextAction )
```

<a id="sym-1557862"></a>

## SVirtualKeyboardEntry::GetStringToRender

Source/Runtime/Slate/Private/Widgets/Input/SVirtualKeyboardEntry.cpp, строка 305 · function

```
FString SVirtualKeyboardEntry::GetStringToRender() const
```

AST · строки 305–332

```
307 Объявляет — FString VisibleText;
309 Если (HasKeyboardFocus())
311   Записывает в VisibleText значение EditedText.ToString()
313 Иначе
315   Записывает в VisibleText значение Text.Get().ToString()
319 Если ( KeyboardType.Get() == EKeyboardType::Keyboard_Password )
321   Объявляет — const TCHAR Dot = 0x25CF;
322   Объявляет — int32 VisibleTextLen = VisibleText.Len();
323   Вызывает VisibleText.Empty()
324   Цикл с условием — while ( VisibleTextLen )
326     Обновляет VisibleText операцией += с Dot
327     Операция — VisibleTextLen--
331 Возвращает VisibleText
```

<a id="sym-1557863"></a>

## SVolumeControl::Construct

Source/Runtime/Slate/Private/Widgets/Input/SVolumeControl.cpp, строка 15 · function

```
void SVolumeControl::Construct(const SVolumeControl::FArguments & InDeclaration)
```

AST · строки 15–57

```
17 Вызывает check(InDeclaration._Style)
19 Записывает в SpeakerIcons[ES_Full] значение &InDeclaration._Style->HighVolumeImage
20 Записывает в SpeakerIcons[ES_Mid] значение &InDeclaration._Style->MidVolumeImage
21 Записывает в SpeakerIcons[ES_Low] значение &InDeclaration._Style->LowVolumeImage
22 Записывает в SpeakerIcons[ES_Off] значение &InDeclaration._Style->NoVolumeImage
23 Записывает в SpeakerIcons[ES_Muted] значение &InDeclaration._Style->MutedImage
25 Записывает в MutedAttribute значение InDeclaration._Muted
26 Записывает в OnMutedChanged значение InDeclaration._OnMuteChanged
27 Записывает в VolumeAttribute значение InDeclaration._Volume
28 Записывает в OnVolumeChanged значение InDeclaration._OnVolumeChanged
30 Операция — this->ChildSlot .Padding( FMargin( 2.0f, 1.0f) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin(1.0f, 2.0f) ) [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding(FMargin(0)) .OnClicked(this, &SVolumeControl::OnMuteClicked) [ SNew(SImage) .Image(this, &SVolumeControl::GetSpeakerImage) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( FMargin(8.0f, 2.0f, 1.0f, 2.0f) ) [ SAssignNew(Slider, SSlider) .Style(&InDeclaration._Style->SliderStyle) .Value(this, &SVolumeControl::GetSliderPosition) .OnValueChanged(this, &SVolumeControl::OnWriteValue) ] ]
```

<a id="sym-1557864"></a>

## SVolumeControl::GetSpeakerImage

Source/Runtime/Slate/Private/Widgets/Input/SVolumeControl.cpp, строка 59 · function

```
const FSlateBrush * SVolumeControl::GetSpeakerImage() const
```

AST · строки 59–86

```
61 Объявляет — float Value = Slider->GetValue();
62 Объявляет — ESpeakerIcon Icon;
64 Если (MutedAttribute.Get())
66   Записывает в Icon значение ES_Muted
68 Иначе
68   Если (0.67f < Value)
70     Записывает в Icon значение ES_Full
72   Иначе
72     Если (0.33f < Value)
74       Записывает в Icon значение ES_Mid
76     Иначе
76       Если (0.01f < Value)
78         Записывает в Icon значение ES_Low
80       Иначе
82         Записывает в Icon значение ES_Off
85 Возвращает SpeakerIcons[Icon]
```

<a id="sym-1557865"></a>

## SVolumeControl::OnMuteClicked

Source/Runtime/Slate/Private/Widgets/Input/SVolumeControl.cpp, строка 88 · function

```
FReply SVolumeControl::OnMuteClicked()
```

AST · строки 88–110

```
90 Если (!MutedAttribute.Get())
93   Если (!MutedAttribute.IsBound())
95     Вызывает MutedAttribute.Set(true)
97   Вызывает OnMutedChanged.ExecuteIfBound(true)
99 Иначе
102   Если (!MutedAttribute.IsBound())
104     Вызывает MutedAttribute.Set(false)
106   Вызывает OnMutedChanged.ExecuteIfBound(false)
109 Возвращает FReply::Handled()
```

<a id="sym-1557866"></a>

## SVolumeControl::OnWriteValue

Source/Runtime/Slate/Private/Widgets/Input/SVolumeControl.cpp, строка 112 · function

```
void SVolumeControl::OnWriteValue(float NewValue)
```

AST · строки 112–128

```
114 Если (0.f < NewValue && MutedAttribute.Get())
117   Если (!MutedAttribute.IsBound())
119     Вызывает MutedAttribute.Set(false)
121   Вызывает OnMutedChanged.ExecuteIfBound(false)
123 Если (!VolumeAttribute.IsBound())
125   Вызывает VolumeAttribute.Set(NewValue)
127 Вызывает OnVolumeChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1557867"></a>

## STooltipPresenter::Construct

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 7 · function

```
void STooltipPresenter::Construct(const FArguments & InArgs)
```

AST · строки 7–11

```
9 Вызывает this->ChildSlot.AttachWidget(InArgs._Content.Widget)
10 Вызывает SetCanTick(false)
```

<a id="sym-1557868"></a>

## STooltipPresenter::SetContent

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 13 · function

```
void STooltipPresenter::SetContent(TSharedPtr<SWidget> InWidget)
```

AST · строки 13–24

```
15 Если (InWidget.IsValid())
17   Вызывает ChildSlot.AttachWidget(InWidget.ToSharedRef())
19 Иначе
21   Вызывает ChildSlot.DetachWidget()
23 Вызывает Invalidate(EInvalidateWidgetReason::Volatility)
```

<a id="sym-1557869"></a>

## STooltipPresenter::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 26 · function

```
bool STooltipPresenter::ComputeVolatility() const
```

AST · строки 26–29

```
28 Возвращает SPanel::ComputeVolatility() || ChildSlot.Num() > 0
```

<a id="sym-1557870"></a>

## STooltipPresenter::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 31 · function

```
void STooltipPresenter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 31–57

```
33 Объявляет — static const FVector2D CursorSize = FVector2D(12, 12);
35 Если (ChildSlot.Num() > 0)
37   Объявляет — TSharedRef<SWidget> TooltipWidget = ChildSlot.GetWidget();
40   Объявляет — const FVector2D LocalCursorPosition = GetCachedGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
42   Объявляет — const FSlateRect CursorAnchorRect(LocalCursorPosition, LocalCursorPosition + CursorSize);
43   Объявляет — const FSlateRect TooltipPopup(LocalCursorPosition + CursorSize, LocalCursorPosition + CursorSize + TooltipWidget->GetDesiredSize());
45   Объявляет — const FVector2D TooltipPosition = ComputePopupFitInRect(CursorAnchorRect, TooltipPopup, EOrientation::Orient_Vertical, FSlateRect(FVector2D::ZeroVector, AllottedGeometry.GetLocalSize()));
49   Объявляет — const FVector2D TooltipPositionRounded = AllottedGeometry.LocalToRoundedLocal(TooltipPosition);
51   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild( ChildSlot.GetWidget(), ChildSlot.GetWidget()->GetDesiredSize(), FSlateLayoutTransform(TooltipPositionRounded) ))
```

<a id="sym-1557871"></a>

## STooltipPresenter::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 59 · function

```
FVector2D STooltipPresenter::ComputeDesiredSize(float) const
```

AST · строки 59–67

```
61 Если (ChildSlot.Num() > 0)
63   Возвращает ChildSlot.GetWidget()->GetDesiredSize()
66 Возвращает FVector2D(0, 0)
```

<a id="sym-1557872"></a>

## STooltipPresenter::GetChildren

Source/Runtime/Slate/Private/Widgets/LayerManager/STooltipPresenter.cpp, строка 69 · function

```
FChildren * STooltipPresenter::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 69–72

```
71 Возвращает &ChildSlot
```

<a id="sym-1557873"></a>

## SLinkableScrollBar::SetState

Source/Runtime/Slate/Private/Widgets/Layout/LinkableScrollBar.cpp, строка 17 · function

```
void SLinkableScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction,bool bCallOnUserScrolled)
```

AST · строки 17–92

```
19 Объявляет — const bool bLinkedRight = LinkedScrollBarRight.IsValid() && ScrollSyncRateRight.IsSet();
20 Объявляет — const bool bLinkedLeft = LinkedScrollBarLeft.IsValid() && ScrollSyncRateLeft.IsSet();
23 Если (!bLinkedRight && !bLinkedLeft)
25   Вызывает SScrollBar::SetState(InOffsetFraction, InThumbSizeFraction, bCallOnUserScrolled)
26   Завершает вызов без значения
29 Объявляет — const float PrevDistanceFromTop = FMath::Clamp(Track->DistanceFromTop(), 0.f, 1.f);
30 Объявляет — const float PrevDistanceFromBottom = FMath::Clamp(Track->DistanceFromBottom(), 0.f, 1.f);
32 Вызывает SScrollBar::SetState(InOffsetFraction, InThumbSizeFraction, bCallOnUserScrolled)
34 Объявляет — const float NewDistanceFromTop = FMath::Clamp(Track->DistanceFromTop(), 0.f, 1.f);
35 Объявляет — const float NewDistanceFromBottom = FMath::Clamp(Track->DistanceFromBottom(), 0.f, 1.f);
37 Объявляет — const bool bDirty = !FMath::IsNearlyEqual(NewDistanceFromTop, PrevDistanceFromTop, UE_KINDA_SMALL_NUMBER) && !FMath::IsNearlyEqual(NewDistanceFromBottom, PrevDistanceFromBottom, UE_KINDA_SMALL_NUMBER);
40 Если (bDirty)
42   Объявляет — auto UpdateLinkedScrollbar = [&](TSharedPtr<SScrollBar> OtherScrollbar, const FInvertiblePiecewiseLinearFunction ScrollRate, ELinkId LinkId) { float OtherScrollOffset = -1.f; switch(LinkId) { case ELinkId::LeftLink: OtherScrollOffset = ScrollRate.SolveForX(InOffsetFraction); break; case ELinkId::RightLink: OtherScrollOffset = ScrollRate.SolveForY(InOffsetFraction); break; case ELinkId::Disabled:; default: ; } if (NewDistanceFromTop > PrevDistanceFromTop) // scrolling down { if (FMath::IsNearlyZero(OtherScrollbar->DistanceFromBottom(), 0.01f)) { return; } } if (OtherScrollOffset <= 1.f && OtherScrollOffset >= 0.f) { OtherScrollbar->SetState(OtherScrollOffset, OtherScrollbar->ThumbSizeFraction(), true); } };
73   Если (bLinkedLeft)
75     Вызывает UpdateLinkedScrollbar( LinkedScrollBarLeft.Pin(), FInvertiblePiecewiseLinearFunction(ScrollSyncRateLeft.Get()), ELinkId::LeftLink )
82   Если (bLinkedRight)
84     Вызывает UpdateLinkedScrollbar( LinkedScrollBarRight.Pin(), FInvertiblePiecewiseLinearFunction(ScrollSyncRateRight.Get()), ELinkId::RightLink )
```

<a id="sym-1557874"></a>

## SLinkableScrollBar::SetState::__anonaf84af540102

Source/Runtime/Slate/Private/Widgets/Layout/LinkableScrollBar.cpp, строка 43 · function

```
SLinkableScrollBar::SetState::__anonaf84af540102(TSharedPtr<SScrollBar> OtherScrollbar, const FInvertiblePiecewiseLinearFunction ScrollRate, ELinkId LinkId)
```

Лямбда AST · строки 43–71

```
42 Захват лямбды — [&]
45 Объявляет — float OtherScrollOffset = -1.f;
46 Выбор ветви — switch(LinkId)
48   Ветка ELinkId::LeftLink
49     Записывает в OtherScrollOffset значение ScrollRate.SolveForX(InOffsetFraction)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка ELinkId::RightLink
52     Записывает в OtherScrollOffset значение ScrollRate.SolveForY(InOffsetFraction)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка ELinkId::Disabled
55     Операция — ;
56   Ветка default
56     Операция — ;
59 Если (NewDistanceFromTop > PrevDistanceFromTop)
61   Если (FMath::IsNearlyZero(OtherScrollbar->DistanceFromBottom(), 0.01f))
63     Завершает вызов без значения
67 Если (OtherScrollOffset <= 1.f && OtherScrollOffset >= 0.f)
69   Вызывает OtherScrollbar->SetState(OtherScrollOffset, OtherScrollbar->ThumbSizeFraction(), true)
```

<a id="sym-1557875"></a>

## SLinkableScrollBar::LinkScrollBars

Source/Runtime/Slate/Private/Widgets/Layout/LinkableScrollBar.cpp, строка 94 · function

```
void SLinkableScrollBar::LinkScrollBars(TSharedRef<SLinkableScrollBar> Left,TSharedRef<SLinkableScrollBar> Right,TAttribute<TArray<FVector2f>> ScrollSyncRate)
```

AST · строки 94–102

```
97 Записывает в Left->LinkedScrollBarRight значение Right.ToWeakPtr()
98 Записывает в Left->ScrollSyncRateRight значение ScrollSyncRate
100 Записывает в Right->LinkedScrollBarLeft значение Left.ToWeakPtr()
101 Записывает в Right->ScrollSyncRateLeft значение ScrollSyncRate
```

<a id="sym-1557876"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 19 · function

```
SLATE_IMPLEMENT_WIDGET(SBackgroundBlur)
```

Границы Ctags · строки 19–25

```
22 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "BlurStrength", BlurStrengthAttribute, EInvalidateWidgetReason::Paint)
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "BlurRadius", BlurRadiusAttribute, EInvalidateWidgetReason::Paint)
24 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "CornerRadius", CornerRadiusAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557877"></a>

## SBackgroundBlur::SBackgroundBlur

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 27 · function

```
SBackgroundBlur::SBackgroundBlur()
```

AST · строки 27–32

```
28 Инициализирует — : BlurStrengthAttribute(*this, 0.f) , BlurRadiusAttribute(*this) , CornerRadiusAttribute(*this, FVector4(0.f, 0.f, 0.f, 0.f))
31 Пустое тело функции.
```

<a id="sym-1557878"></a>

## SBackgroundBlur::~SBackgroundBlur

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 34 · prototype

```
SBackgroundBlur::~SBackgroundBlur()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557879"></a>

## SBackgroundBlur::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 36 · function

```
void SBackgroundBlur::Construct(const FArguments & InArgs)
```

AST · строки 36–53

```
38 Записывает в bApplyAlphaToBlur значение InArgs._bApplyAlphaToBlur
39 Записывает в LowQualityFallbackBrush значение InArgs._LowQualityFallbackBrush
40 Вызывает SetBlurStrength(InArgs._BlurStrength)
41 Вызывает SetBlurRadius(InArgs._BlurRadius)
42 Вызывает SetCornerRadius(InArgs._CornerRadius)
44 Операция — ChildSlot .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .Padding(InArgs._Padding) [ InArgs._Content.Widget ]
52 Вызывает SetCanTick(false)
```

<a id="sym-1557880"></a>

## SBackgroundBlur::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 55 · function

```
void SBackgroundBlur::SetContent(const TSharedRef<SWidget> & InContent)
```

Передаёт управление ChildSlot.AttachWidget с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ChildSlot.AttachWidget(InContent)
```

<a id="sym-1557881"></a>

## SBackgroundBlur::SetApplyAlphaToBlur

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 60 · function

```
void SBackgroundBlur::SetApplyAlphaToBlur(bool bInApplyAlphaToBlur)
```

AST · строки 60–67

```
62 Если (bApplyAlphaToBlur != bInApplyAlphaToBlur)
64   Записывает в bApplyAlphaToBlur значение bInApplyAlphaToBlur
65   Вызывает Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1557882"></a>

## SBackgroundBlur::SetBlurRadius

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 69 · function

```
void SBackgroundBlur::SetBlurRadius(TAttribute<TOptional<int32>> InBlurRadius)
```

AST · строки 69–72

```
71 Вызывает BlurRadiusAttribute.Assign(*this, MoveTemp(InBlurRadius))
```

<a id="sym-1557883"></a>

## SBackgroundBlur::SetBlurStrength

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 74 · function

```
void SBackgroundBlur::SetBlurStrength(TAttribute<float> InStrength)
```

AST · строки 74–77

```
76 Вызывает BlurStrengthAttribute.Assign(*this, MoveTemp(InStrength))
```

<a id="sym-1557884"></a>

## SBackgroundBlur::SetLowQualityBackgroundBrush

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 79 · function

```
void SBackgroundBlur::SetLowQualityBackgroundBrush(const FSlateBrush * InBrush)
```

AST · строки 79–86

```
81 Если (LowQualityFallbackBrush != InBrush)
83   Записывает в LowQualityFallbackBrush значение InBrush
84   Вызывает Invalidate(EInvalidateWidget::Paint)
```

<a id="sym-1557885"></a>

## SBackgroundBlur::SetCornerRadius

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 88 · function

```
void SBackgroundBlur::SetCornerRadius(TAttribute<FVector4> InCornerRadius)
```

AST · строки 88–91

```
90 Вызывает CornerRadiusAttribute.Assign(*this, MoveTemp(InCornerRadius))
```

<a id="sym-1557886"></a>

## SBackgroundBlur::SetHAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 93 · function

```
void SBackgroundBlur::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-1557887"></a>

## SBackgroundBlur::SetVAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 98 · function

```
void SBackgroundBlur::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-1557888"></a>

## SBackgroundBlur::SetPadding

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 103 · function

```
void SBackgroundBlur::SetPadding(TAttribute<FMargin> InPadding)
```

AST · строки 103–106

```
105 Вызывает ChildSlot.Padding(MoveTemp(InPadding))
```

<a id="sym-1557889"></a>

## SBackgroundBlur::IsUsingLowQualityFallbackBrush

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 108 · function

```
bool SBackgroundBlur::IsUsingLowQualityFallbackBrush() const
```

AST · строки 108–111

```
110 Возвращает bForceLowQualityBrushFallback == 1 || !FPlatformMisc::SupportsBackbufferSampling()
```

<a id="sym-1557890"></a>

## SBackgroundBlur::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 113 · function

```
int32 SBackgroundBlur::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 113–170

```
115 Объявляет — const bool bUsingLowQualityFallbackBrush = IsUsingLowQualityFallbackBrush();
117 Объявляет — int32 PostFXLayerId = LayerId;
118 Если (bAllowBackgroundBlur && AllottedGeometry.GetLocalSize().GetMin() > 0)
120   Если (!bUsingLowQualityFallbackBrush)
123     Объявляет — const float Strength = BlurStrengthAttribute.Get() * (bApplyAlphaToBlur ? InWidgetStyle.GetColorAndOpacityTint().A : 1.f);
124     Если (Strength > 0.f)
126       Объявляет — FSlateRect RenderBoundingRect = AllottedGeometry.GetRenderBoundingRect();
127       Объявляет — FPaintGeometry PaintGeometry(RenderBoundingRect.GetTopLeft(), RenderBoundingRect.GetSize(), AllottedGeometry.GetAccumulatedLayoutTransform().GetScale());
129       Объявляет — int32 RenderTargetWidth = FMath::RoundToInt(RenderBoundingRect.GetSize().X);
130       Объявляет — int32 RenderTargetHeight = FMath::RoundToInt(RenderBoundingRect.GetSize().Y);
132       Объявляет — int32 KernelSize = 0;
133       Объявляет — int32 DownsampleAmount = 0;
134       Вызывает ComputeEffectiveKernelSize(Strength, KernelSize, DownsampleAmount)
136       Объявляет — float ComputedStrength = FMath::Max(.5f, Strength);
138       Если (DownsampleAmount > 0)
140         Записывает в RenderTargetWidth значение FMath::DivideAndRoundUp(RenderTargetWidth, DownsampleAmount)
141         Записывает в RenderTargetHeight значение FMath::DivideAndRoundUp(RenderTargetHeight, DownsampleAmount)
142         Обновляет ComputedStrength операцией /= с DownsampleAmount
145       Если (RenderTargetWidth > 0 && RenderTargetHeight > 0)
147         Вызывает OutDrawElements.PushClip(FSlateClippingZone(AllottedGeometry))
149         Вызывает FSlateDrawElement::MakePostProcessBlur(OutDrawElements, LayerId, PaintGeometry, FVector4f((float)KernelSize, ComputedStrength, (float)RenderTargetWidth, (float)RenderTargetHeight), DownsampleAmount, FVector4f(CornerRadiusAttribute.Get() * AllottedGeometry.Scale))
151         Вызывает OutDrawElements.PopClip()
154       Операция — ++PostFXLayerId
157   Иначе
157     Если (bAllowBackgroundBlur && bUsingLowQualityFallbackBrush && LowQualityFallbackBrush && LowQualityFallbackBrush->DrawAs != ESlateBrushDrawType::NoDrawType)
159       Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
160       Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
162       Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * LowQualityFallbackBrush->GetTint(InWidgetStyle));
164       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, PostFXLayerId, AllottedGeometry.ToPaintGeometry(), LowQualityFallbackBrush, DrawEffects, FinalColorAndOpacity)
165       Операция — ++PostFXLayerId
169 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, PostFXLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1557891"></a>

## SBackgroundBlur::ComputeEffectiveKernelSize

Source/Runtime/Slate/Private/Widgets/Layout/SBackgroundBlur.cpp, строка 172 · function

```
void SBackgroundBlur::ComputeEffectiveKernelSize(float Strength,int32 & OutKernelSize,int32 & OutDownsampleAmount) const
```

AST · строки 172–191

```
175 Записывает в OutKernelSize значение BlurRadiusAttribute.Get().Get(FMath::RoundToInt(Strength * 3.f))
178 Если (bDownsampleForBlur && OutKernelSize > 9)
180   Записывает в OutDownsampleAmount значение OutKernelSize >= 64 ? OutKernelSize >= 96 ? 4 : 3 : 2
181   Обновляет OutKernelSize операцией /= с OutDownsampleAmount
185 Если (OutKernelSize % 2 == 0)
187   Операция — ++OutKernelSize
190 Записывает в OutKernelSize значение FMath::Clamp(OutKernelSize, 3, MaxKernelSize)
```

<a id="sym-1557892"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SBorder)
```

Границы Ctags · строки 8–15

```
11 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "BorderImage", BorderImageAttribute, EInvalidateWidgetReason::Paint)
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "BorderBackgroundColor", BorderBackgroundColorAttribute, EInvalidateWidgetReason::Paint)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DesiredSizeScale", DesiredSizeScaleAttribute, EInvalidateWidgetReason::Layout)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ShowDisabledEffect", ShowDisabledEffectAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557893"></a>

## SBorder::SBorder

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 17 · function

```
SBorder::SBorder()
```

AST · строки 17–24

```
18 Инициализирует — : BorderImageAttribute(*this, FCoreStyle::Get().GetBrush( "Border" )) , BorderBackgroundColorAttribute(*this, FLinearColor::White) , DesiredSizeScaleAttribute(*this, FVector2D(1,1)) , ShowDisabledEffectAttribute(*this, true) , bFlipForRightToLeftFlowDirection(false)
23 Пустое тело функции.
```

<a id="sym-1557894"></a>

## SBorder::~SBorder

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 26 · prototype

```
SBorder::~SBorder()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557895"></a>

## SBorder::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 28 · function

```
void SBorder::Construct(const SBorder::FArguments & InArgs)
```

AST · строки 28–75

```
31 Если ( GetType() == SBorderTypeName )
33   Вызывает SetCanTick(false)
34   Записывает в bCanSupportFocus значение false
37 Вызывает SetContentScale(InArgs._ContentScale)
38 Вызывает SetColorAndOpacity(InArgs._ColorAndOpacity)
39 Вызывает SetDesiredSizeScale(InArgs._DesiredSizeScale)
40 Вызывает SetShowEffectWhenDisabled(InArgs._ShowEffectWhenDisabled)
42 Записывает в bFlipForRightToLeftFlowDirection значение InArgs._FlipForRightToLeftFlowDirection
44 Вызывает SetBorderImage(InArgs._BorderImage)
45 Вызывает SetBorderBackgroundColor(InArgs._BorderBackgroundColor)
46 Вызывает SetForegroundColor(InArgs._ForegroundColor)
48 Если (InArgs._OnMouseButtonDown.IsBound())
50   Вызывает SetOnMouseButtonDown(InArgs._OnMouseButtonDown)
53 Если (InArgs._OnMouseButtonUp.IsBound())
55   Вызывает SetOnMouseButtonUp(InArgs._OnMouseButtonUp)
58 Если (InArgs._OnMouseMove.IsBound())
60   Вызывает SetOnMouseMove(InArgs._OnMouseMove)
63 Если (InArgs._OnMouseDoubleClick.IsBound())
65   Вызывает SetOnMouseDoubleClick(InArgs._OnMouseDoubleClick)
68 Операция — ChildSlot .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .Padding(InArgs._Padding) [ InArgs._Content.Widget ]
```

<a id="sym-1557896"></a>

## SBorder::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 77 · function

```
void SBorder::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 77–83

```
79 Операция — ChildSlot [ InContent ]
```

<a id="sym-1557897"></a>

## SBorder::GetContent

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 85 · function

```
const TSharedRef<SWidget> & SBorder::GetContent() const
```

Возвращает результат ChildSlot.GetWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–88

```
87 Возвращает ChildSlot.GetWidget()
```

<a id="sym-1557898"></a>

## SBorder::ClearContent

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 90 · function

```
void SBorder::ClearContent()
```

Передаёт управление ChildSlot.DetachWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает ChildSlot.DetachWidget()
```

<a id="sym-1557899"></a>

## SBorder::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 95 · function

```
int32 SBorder::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 95–132

```
97 Объявляет — const FSlateBrush* BrushResource = BorderImageAttribute.Get();
99 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
101 Если ( BrushResource && BrushResource->DrawAs != ESlateBrushDrawType::NoDrawType )
103   Объявляет — const bool bShowDisabledEffect = GetShowDisabledEffect();
104   Объявляет — const ESlateDrawEffect DrawEffects = (bShowDisabledEffect && !bEnabled) ? ESlateDrawEffect::DisabledEffect : ESlateDrawEffect::None;
106   Если (bFlipForRightToLeftFlowDirection && GSlateFlowDirection == EFlowDirection::RightToLeft)
108     Объявляет — const FGeometry FlippedGeometry = AllottedGeometry.MakeChild(FSlateRenderTransform(FScale2D(-1, 1)));
109     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, FlippedGeometry.ToPaintGeometry(), BrushResource, DrawEffects, BrushResource->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() * BorderBackgroundColorAttribute.Get().GetColor(InWidgetStyle) )
118   Иначе
120     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BrushResource, DrawEffects, BrushResource->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() * BorderBackgroundColorAttribute.Get().GetColor(InWidgetStyle) )
131 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled )
```

<a id="sym-1557900"></a>

## SBorder::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 134 · function

```
FVector2D SBorder::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 134–137

```
136 Возвращает DesiredSizeScaleAttribute.Get() * Super::ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1557901"></a>

## SBorder::SetBorderBackgroundColor

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 139 · function

```
void SBorder::SetBorderBackgroundColor(TAttribute<FSlateColor> InColorAndOpacity)
```

Передаёт управление BorderBackgroundColorAttribute.Assign с аргументами *this, InColorAndOpacity. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает BorderBackgroundColorAttribute.Assign(*this, InColorAndOpacity)
```

<a id="sym-1557902"></a>

## SBorder::SetDesiredSizeScale

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 144 · function

```
void SBorder::SetDesiredSizeScale(TAttribute<FVector2D> InDesiredSizeScale)
```

Передаёт управление DesiredSizeScaleAttribute.Assign с аргументами *this, InDesiredSizeScale. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает DesiredSizeScaleAttribute.Assign(*this, InDesiredSizeScale)
```

<a id="sym-1557903"></a>

## SBorder::SetHAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 149 · function

```
void SBorder::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-1557904"></a>

## SBorder::SetVAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 154 · function

```
void SBorder::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-1557905"></a>

## SBorder::SetPadding

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 159 · function

```
void SBorder::SetPadding(TAttribute<FMargin> InPadding)
```

AST · строки 159–162

```
161 Вызывает ChildSlot.SetPadding(MoveTemp(InPadding))
```

<a id="sym-1557906"></a>

## SBorder::SetShowEffectWhenDisabled

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 164 · function

```
void SBorder::SetShowEffectWhenDisabled(TAttribute<bool> InShowEffectWhenDisabled)
```

Передаёт управление ShowDisabledEffectAttribute.Assign с аргументами *this, InShowEffectWhenDisabled. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает ShowDisabledEffectAttribute.Assign(*this, InShowEffectWhenDisabled)
```

<a id="sym-1557907"></a>

## SBorder::SetBorderImage

Source/Runtime/Slate/Private/Widgets/Layout/SBorder.cpp, строка 169 · function

```
void SBorder::SetBorderImage(TAttribute<const FSlateBrush * > InBorderImage)
```

Передаёт управление BorderImageAttribute.Assign с аргументами *this, InBorderImage. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает BorderImageAttribute.Assign(*this, InBorderImage)
```

<a id="sym-1557908"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 8 · function

```
SLATE_IMPLEMENT_WIDGET(SBox)
```

Границы Ctags · строки 8–20

```
11 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SlotPadding", ChildSlot.SlotPaddingAttribute, EInvalidateWidgetReason::Layout)
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, WidthOverride, EInvalidateWidgetReason::Layout)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, HeightOverride, EInvalidateWidgetReason::Layout)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredWidth, EInvalidateWidgetReason::Layout)
15 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinDesiredHeight, EInvalidateWidgetReason::Layout)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredWidth, EInvalidateWidgetReason::Layout)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxDesiredHeight, EInvalidateWidgetReason::Layout)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinAspectRatio, EInvalidateWidgetReason::Paint)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxAspectRatio, EInvalidateWidgetReason::Paint)
```

<a id="sym-1557909"></a>

## SBox::SBox

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 22 · function

```
SBox::SBox()
```

AST · строки 22–35

```
23 Инициализирует — : ChildSlot(this) , WidthOverride(*this) , HeightOverride(*this) , MinDesiredWidth(*this) , MinDesiredHeight(*this) , MaxDesiredWidth(*this) , MaxDesiredHeight(*this) , MinAspectRatio(*this) , MaxAspectRatio(*this)
33 Вызывает SetCanTick(false)
34 Записывает в bCanSupportFocus значение false
```

<a id="sym-1557910"></a>

## SBox::~SBox

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 37 · prototype

```
SBox::~SBox()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557911"></a>

## SBox::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 39 · function

```
void SBox::Construct(const FArguments & InArgs)
```

AST · строки 39–59

```
41 Вызывает SetWidthOverride(InArgs._WidthOverride)
42 Вызывает SetHeightOverride(InArgs._HeightOverride)
44 Вызывает SetMinDesiredWidth(InArgs._MinDesiredWidth)
45 Вызывает SetMinDesiredHeight(InArgs._MinDesiredHeight)
46 Вызывает SetMaxDesiredWidth(InArgs._MaxDesiredWidth)
47 Вызывает SetMaxDesiredHeight(InArgs._MaxDesiredHeight)
49 Вызывает SetMinAspectRatio(InArgs._MinAspectRatio)
50 Вызывает SetMaxAspectRatio( InArgs._MaxAspectRatio)
52 Операция — ChildSlot .HAlign( InArgs._HAlign ) .VAlign( InArgs._VAlign ) .Padding( InArgs._Padding ) [ InArgs._Content.Widget ]
```

<a id="sym-1557912"></a>

## SBox::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 61 · function

```
void SBox::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 61–67

```
63 Операция — ChildSlot [ InContent ]
```

<a id="sym-1557913"></a>

## SBox::SetHAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 69 · function

```
void SBox::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-1557914"></a>

## SBox::SetVAlign

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 74 · function

```
void SBox::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-1557915"></a>

## SBox::SetPadding

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 79 · function

```
void SBox::SetPadding(TAttribute<FMargin> InPadding)
```

Передаёт управление ChildSlot.SetPadding с аргументами InPadding. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает ChildSlot.SetPadding(InPadding)
```

<a id="sym-1557916"></a>

## SBox::SetWidthOverride

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 84 · function

```
void SBox::SetWidthOverride(TAttribute<FOptionalSize> InWidthOverride)
```

Передаёт управление WidthOverride.Assign с аргументами *this, InWidthOverride. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает WidthOverride.Assign(*this, InWidthOverride)
```

<a id="sym-1557917"></a>

## SBox::SetHeightOverride

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 89 · function

```
void SBox::SetHeightOverride(TAttribute<FOptionalSize> InHeightOverride)
```

Передаёт управление HeightOverride.Assign с аргументами *this, InHeightOverride. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает HeightOverride.Assign(*this, InHeightOverride)
```

<a id="sym-1557918"></a>

## SBox::SetMinDesiredWidth

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 94 · function

```
void SBox::SetMinDesiredWidth(TAttribute<FOptionalSize> InMinDesiredWidth)
```

Передаёт управление MinDesiredWidth.Assign с аргументами *this, InMinDesiredWidth. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает MinDesiredWidth.Assign(*this, InMinDesiredWidth)
```

<a id="sym-1557919"></a>

## SBox::SetMinDesiredHeight

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 99 · function

```
void SBox::SetMinDesiredHeight(TAttribute<FOptionalSize> InMinDesiredHeight)
```

Передаёт управление MinDesiredHeight.Assign с аргументами *this, InMinDesiredHeight. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает MinDesiredHeight.Assign(*this, InMinDesiredHeight)
```

<a id="sym-1557920"></a>

## SBox::SetMaxDesiredWidth

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 104 · function

```
void SBox::SetMaxDesiredWidth(TAttribute<FOptionalSize> InMaxDesiredWidth)
```

Передаёт управление MaxDesiredWidth.Assign с аргументами *this, InMaxDesiredWidth. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает MaxDesiredWidth.Assign(*this, InMaxDesiredWidth)
```

<a id="sym-1557921"></a>

## SBox::SetMaxDesiredHeight

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 109 · function

```
void SBox::SetMaxDesiredHeight(TAttribute<FOptionalSize> InMaxDesiredHeight)
```

Передаёт управление MaxDesiredHeight.Assign с аргументами *this, InMaxDesiredHeight. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает MaxDesiredHeight.Assign(*this, InMaxDesiredHeight)
```

<a id="sym-1557922"></a>

## SBox::SetMinAspectRatio

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 114 · function

```
void SBox::SetMinAspectRatio(TAttribute<FOptionalSize> InMinAspectRatio)
```

Передаёт управление MinAspectRatio.Assign с аргументами *this, InMinAspectRatio. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает MinAspectRatio.Assign(*this, InMinAspectRatio)
```

<a id="sym-1557923"></a>

## SBox::SetMaxAspectRatio

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 119 · function

```
void SBox::SetMaxAspectRatio(TAttribute<FOptionalSize> InMaxAspectRatio)
```

Передаёт управление MaxAspectRatio.Assign с аргументами *this, InMaxAspectRatio. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает MaxAspectRatio.Assign(*this, InMaxAspectRatio)
```

<a id="sym-1557924"></a>

## SBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 124 · function

```
FVector2D SBox::ComputeDesiredSize(float) const
```

AST · строки 124–140

```
126 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
128 Если ( ChildVisibility != EVisibility::Collapsed )
130   Объявляет — const FOptionalSize CurrentWidthOverride = WidthOverride.Get();
131   Объявляет — const FOptionalSize CurrentHeightOverride = HeightOverride.Get();
133   Возвращает FVector2D( ( CurrentWidthOverride.IsSet() ) ? CurrentWidthOverride.Get() : ComputeDesiredWidth(), ( CurrentHeightOverride.IsSet() ) ? CurrentHeightOverride.Get() : ComputeDesiredHeight() )
139 Возвращает FVector2D::ZeroVector
```

<a id="sym-1557925"></a>

## SBox::ComputeDesiredWidth

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 142 · function

```
float SBox::ComputeDesiredWidth() const
```

AST · строки 142–162

```
145 Объявляет — const FVector2D& UnmodifiedChildDesiredSize = ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize();
146 Объявляет — const FOptionalSize CurrentMinDesiredWidth = MinDesiredWidth.Get();
147 Объявляет — const FOptionalSize CurrentMaxDesiredWidth = MaxDesiredWidth.Get();
149 Объявляет — float CurrentWidth = UnmodifiedChildDesiredSize.X;
151 Если (CurrentMinDesiredWidth.IsSet())
153   Записывает в CurrentWidth значение FMath::Max(CurrentWidth, CurrentMinDesiredWidth.Get())
156 Если (CurrentMaxDesiredWidth.IsSet())
158   Записывает в CurrentWidth значение FMath::Min(CurrentWidth, CurrentMaxDesiredWidth.Get())
161 Возвращает CurrentWidth
```

<a id="sym-1557926"></a>

## SBox::ComputeDesiredHeight

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 164 · function

```
float SBox::ComputeDesiredHeight() const
```

AST · строки 164–185

```
167 Объявляет — const FVector2D& UnmodifiedChildDesiredSize = ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize();
169 Объявляет — const FOptionalSize CurrentMinDesiredHeight = MinDesiredHeight.Get();
170 Объявляет — const FOptionalSize CurrentMaxDesiredHeight = MaxDesiredHeight.Get();
172 Объявляет — float CurrentHeight = UnmodifiedChildDesiredSize.Y;
174 Если (CurrentMinDesiredHeight.IsSet())
176   Записывает в CurrentHeight значение FMath::Max(CurrentHeight, CurrentMinDesiredHeight.Get())
179 Если (CurrentMaxDesiredHeight.IsSet())
181   Записывает в CurrentHeight значение FMath::Min(CurrentHeight, CurrentMaxDesiredHeight.Get())
184 Возвращает CurrentHeight
```

<a id="sym-1557927"></a>

## SBox::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 187 · function

```
void SBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 187–288

```
189 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
190 Если ( ArrangedChildren.Accepts(ChildVisibility) )
192   Объявляет — const FOptionalSize CurrentMinAspectRatio = MinAspectRatio.Get();
193   Объявляет — const FOptionalSize CurrentMaxAspectRatio = MaxAspectRatio.Get();
194   Объявляет — const FMargin SlotPadding(ChildSlot.GetPadding());
196   Объявляет — AlignmentArrangeResult XAlignmentResult = AlignChild<Orient_Horizontal>(AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding);
197   Объявляет — AlignmentArrangeResult YAlignmentResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding);
199   Если (CurrentMaxAspectRatio.IsSet() || CurrentMinAspectRatio.IsSet())
201     Объявляет — const FVector2f CurrentSize = FVector2f(XAlignmentResult.Size, YAlignmentResult.Size);
202     Объявляет — const float MinAspectRatioValue = CurrentMinAspectRatio.IsSet() ? CurrentMinAspectRatio.Get() : 0.0f;
203     Объявляет — const float MaxAspectRatioValue = CurrentMaxAspectRatio.IsSet() ? CurrentMaxAspectRatio.Get() : 0.0f;
204     Если (CurrentSize.X > 0.0f && CurrentSize.Y > 0.0f)
206       Объявляет — const float CurrentRatio = CurrentSize.X / CurrentSize.Y;
207       Объявляет — const bool bFitMaxRatio = (CurrentRatio > MaxAspectRatioValue && MaxAspectRatioValue != 0.0f);
208       Объявляет — const bool bFitMinRatio = (CurrentRatio < MinAspectRatioValue && MinAspectRatioValue != 0.0f);
209       Если (bFitMaxRatio || bFitMinRatio)
212         Объявляет — FVector2f MaxSize = FVector2f(AllottedGeometry.Size.X - SlotPadding.GetTotalSpaceAlong<Orient_Horizontal>(), AllottedGeometry.Size.Y - SlotPadding.GetTotalSpaceAlong<Orient_Vertical>());
214         Объявляет — const bool bXFillAlignment = ArrangeUtils::GetChildAlignment<Orient_Horizontal>::AsInt(EFlowDirection::LeftToRight, ChildSlot) == HAlign_Fill;
215         Объявляет — const bool bYFillAlignment = ArrangeUtils::GetChildAlignment<Orient_Vertical>::AsInt(EFlowDirection::LeftToRight, ChildSlot) == HAlign_Fill;
217         Объявляет — FVector2f NewSize = MaxSize;
218         Объявляет — auto RatioPredicate = [&](float MinMaxAspectRatioValue) { const FVector2f AspectRatioValue = FVector2f(MinMaxAspectRatioValue, 1.0f / MinMaxAspectRatioValue); const bool bIsRatioXFirst = (bXFillAlignment && bYFillAlignment) || (!bXFillAlignment && !bYFillAlignment) ? MinMaxAspectRatioValue >= 1.0f : bXFillAlignment; if (bIsRatioXFirst) { NewSize.X = MinMaxAspectRatioValue >= 1.0f ? AspectRatioValue.X * CurrentSize.X : CurrentSize.X / AspectRatioValue.X; NewSize.Y = AspectRatioValue.Y * NewSize.X; MaxSize.X = FMath::Min(AspectRatioValue.X * MaxSize.Y, MaxSize.X); MaxSize.Y = AspectRatioValue.Y * MaxSize.X; } else { NewSize.Y = MinMaxAspectRatioValue >= 1.0f ? CurrentSize.Y / AspectRatioValue.Y : AspectRatioValue.Y * CurrentSize.Y; NewSize.X = AspectRatioValue.X * NewSize.Y; MaxSize.Y = FMath::Min(AspectRatioValue.Y * MaxSize.X, MaxSize.Y); MaxSize.X = AspectRatioValue.X * MaxSize.Y; } };
237         Если (bFitMaxRatio)
239           Вызывает RatioPredicate(MaxAspectRatioValue)
241         Иначе
243           Вызывает RatioPredicate(MinAspectRatioValue)
247         Если (NewSize.X > MaxSize.X)
249           Объявляет — float Scale = NewSize.X != 0.0f ? MaxSize.X / NewSize.X : 0.0f;
250           Обновляет NewSize операцией *= с Scale
253         Если (NewSize.Y > MaxSize.Y)
255           Объявляет — float Scale = NewSize.Y != 0.0f ? MaxSize.Y / NewSize.Y : 0.0f;
256           Обновляет NewSize операцией *= с Scale
260         Если (!bXFillAlignment)
262           Записывает в XAlignmentResult значение AlignChild<Orient_Horizontal>(AllottedGeometry.GetLocalSize().X, NewSize.X, ChildSlot, SlotPadding)
264         Иначе
266           Записывает в XAlignmentResult значение ArrangeUtils::AlignCenter<Orient_Horizontal>(AllottedGeometry.GetLocalSize().X, NewSize.X, SlotPadding)
268         Если (!bYFillAlignment)
270           Записывает в YAlignmentResult значение AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, NewSize.Y, ChildSlot, SlotPadding)
272         Иначе
274           Записывает в YAlignmentResult значение ArrangeUtils::AlignCenter<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, NewSize.Y, SlotPadding)
280   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XAlignmentResult.Offset, YAlignmentResult.Offset), FVector2D(XAlignmentResult.Size, YAlignmentResult.Size) ) )
```

<a id="sym-1557928"></a>

## SBox::OnArrangeChildren::__anone5835bca0102

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 219 · function

```
SBox::OnArrangeChildren::__anone5835bca0102(float MinMaxAspectRatioValue)
```

Лямбда AST · строки 219–236

```
218 Захват лямбды — [&]
220 Объявляет — const FVector2f AspectRatioValue = FVector2f(MinMaxAspectRatioValue, 1.0f / MinMaxAspectRatioValue);
221 Объявляет — const bool bIsRatioXFirst = (bXFillAlignment && bYFillAlignment) || (!bXFillAlignment && !bYFillAlignment) ? MinMaxAspectRatioValue >= 1.0f : bXFillAlignment;
222 Если (bIsRatioXFirst)
224   Записывает в NewSize.X значение MinMaxAspectRatioValue >= 1.0f ? AspectRatioValue.X * CurrentSize.X : CurrentSize.X / AspectRatioValue.X
225   Записывает в NewSize.Y значение AspectRatioValue.Y * NewSize.X
226   Записывает в MaxSize.X значение FMath::Min(AspectRatioValue.X * MaxSize.Y, MaxSize.X)
227   Записывает в MaxSize.Y значение AspectRatioValue.Y * MaxSize.X
229 Иначе
231   Записывает в NewSize.Y значение MinMaxAspectRatioValue >= 1.0f ? CurrentSize.Y / AspectRatioValue.Y : AspectRatioValue.Y * CurrentSize.Y
232   Записывает в NewSize.X значение AspectRatioValue.X * NewSize.Y
233   Записывает в MaxSize.Y значение FMath::Min(AspectRatioValue.Y * MaxSize.X, MaxSize.Y)
234   Записывает в MaxSize.X значение AspectRatioValue.X * MaxSize.Y
```

<a id="sym-1557929"></a>

## SBox::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 290 · function

```
FChildren * SBox::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 290–293

```
292 Возвращает &ChildSlot
```

<a id="sym-1557930"></a>

## SBox::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SBox.cpp, строка 295 · function

```
int32 SBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 295–310

```
298 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
299 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
302 Если ( ArrangedChildren.Num() > 0 )
304   Вызывает check( ArrangedChildren.Num() == 1 )
305   Объявляет — FArrangedWidget& TheChild = ArrangedChildren[0];
307   Возвращает TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) )
309 Возвращает LayerId
```

<a id="sym-1557931"></a>

## SConstraintCanvas::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SConstraintCanvas::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 9–29

```
11 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
12 Если (InArgs._Offset.IsSet())
14   Записывает в OffsetAttr значение MoveTemp(InArgs._Offset)
16 Если (InArgs._Anchors.IsSet())
18   Записывает в AnchorsAttr значение MoveTemp(InArgs._Anchors)
20 Если (InArgs._Alignment.IsSet())
22   Записывает в AlignmentAttr значение MoveTemp(InArgs._Alignment)
24 Если (InArgs._AutoSize.IsSet())
26   Записывает в AutoSizeAttr значение MoveTemp(InArgs._AutoSize)
28 Записывает в ZOrder значение InArgs._ZOrder.Get(ZOrder)
```

<a id="sym-1557932"></a>

## SConstraintCanvas::FSlot::SetZOrder

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 31 · function

```
void SConstraintCanvas::FSlot::SetZOrder(float InZOrder)
```

Границы Ctags · строки 31–97

```
33 Если (SWidget* OwnerWidget = FSlotBase::GetOwnerWidget())
35   Если (ZOrder != InZOrder)
37     Объявляет — TPanelChildren<FSlot>& OwnerChildren = static_cast<SConstraintCanvas*>(OwnerWidget)->Children;
39     Объявляет — int32 ChildIndexToMove = 0;
41     Объявляет — bool bFound = false;
42     Объявляет — const int32 ChildrenNum = OwnerChildren.Num();
43     Цикл — for (; ChildIndexToMove < ChildrenNum; ++ChildIndexToMove)
45       Объявляет — const FSlot& CurSlot = OwnerChildren[ChildIndexToMove];
46       Если (&CurSlot == this)
48         Записывает в bFound значение true
49         Выходит из ближайшего цикла или switch — break;
53     Вызывает check(OwnerChildren.IsValidIndex(ChildIndexToMove) && bFound)
56     Объявляет — int32 ChildIndexDestination = 0;
58     Объявляет — const int32 ChildrenNum = OwnerChildren.Num();
59     Цикл — for (; ChildIndexDestination < ChildrenNum; ++ChildIndexDestination)
61       Объявляет — const FSlot& CurSlot = OwnerChildren[ChildIndexDestination];
62       Если (InZOrder < CurSlot.GetZOrder() && &CurSlot != this)
65         Выходит из ближайшего цикла или switch — break;
68     Если (ChildIndexDestination >= ChildrenNum)
70       Объявляет — const FSlot& CurSlot = OwnerChildren[ChildrenNum - 1];
71       Если (&CurSlot == this)
74         Записывает в ChildIndexToMove значение ChildIndexDestination
79     Записывает в ZOrder значение InZOrder
81     Если (ChildIndexToMove != ChildIndexDestination)
84       Если (ChildIndexDestination > ChildIndexToMove)
86         Операция — --ChildIndexDestination
88       Вызывает OwnerChildren.Move(ChildIndexToMove, ChildIndexDestination)
92 Иначе
94   Записывает в ZOrder значение InZOrder
95   Вызывает ensureMsgf(false, TEXT("The order of the Slot could not be set because it's not added to an existing Widget."))
```

<a id="sym-1557933"></a>

## SConstraintCanvas::SConstraintCanvas

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 103 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS SConstraintCanvas::SConstraintCanvas()
```

AST · строки 103–108

```
104 Инициализирует — : Children(this)
106 Вызывает SetCanTick(false)
107 Записывает в bCanSupportFocus значение false
```

<a id="sym-1557934"></a>

## SConstraintCanvas::~SConstraintCanvas

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 110 · prototype

```
SConstraintCanvas::~SConstraintCanvas()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557935"></a>

## SConstraintCanvas::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 112 · function

```
void SConstraintCanvas::Construct(const SConstraintCanvas::FArguments & InArgs)
```

AST · строки 112–125

```
115 Объявляет — TArray<FSlot::FSlotArguments>& Slots = const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots);
116 Объявляет — auto SortOperator = [](const FSlot::FSlotArguments& A, const FSlot::FSlotArguments& B) { int32 AZOrder = A._ZOrder.Get(0); int32 BZOrder = B._ZOrder.Get(0); return AZOrder == BZOrder ? reinterpret_cast<UPTRINT>(&A) < reinterpret_cast<UPTRINT>(&B) : AZOrder < BZOrder; };
122 Вызывает Slots.StableSort(SortOperator)
124 Вызывает Children.AddSlots(MoveTemp(Slots))
```

<a id="sym-1557936"></a>

## SConstraintCanvas::Construct::__anone97f38820102

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 117 · function

```
SConstraintCanvas::Construct::__anone97f38820102(const FSlot::FSlotArguments& A, const FSlot::FSlotArguments& B)
```

Лямбда AST · строки 117–121

```
116 Захват лямбды — []
118 Объявляет — int32 AZOrder = A._ZOrder.Get(0);
119 Объявляет — int32 BZOrder = B._ZOrder.Get(0);
120 Возвращает AZOrder == BZOrder ? reinterpret_cast<UPTRINT>(&A) < reinterpret_cast<UPTRINT>(&B) : AZOrder < BZOrder
```

<a id="sym-1557937"></a>

## SConstraintCanvas::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 127 · function

```
SConstraintCanvas::FSlot::FSlotArguments SConstraintCanvas::Slot()
```

AST · строки 127–130

```
129 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1557938"></a>

## SConstraintCanvas::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 132 · function

```
SConstraintCanvas::FScopedWidgetSlotArguments SConstraintCanvas::AddSlot()
```

AST · строки 132–178

```
134 Объявляет — TWeakPtr<SConstraintCanvas> WeakWidget = SharedThis(this);
135 Возвращает FScopedWidgetSlotArguments { MakeUnique<FSlot>(), this->Children, INDEX_NONE, [WeakWidget](const FSlot* InNewSlot, int32 InsertedLocation) { if (TSharedPtr<SConstraintCanvas> Pinned = WeakWidget.Pin()) { int32 NewSlotZOrder = InNewSlot->GetZOrder(); TPanelChildren<FSlot>& OwnerChildren = Pinned->Children; int32 ChildIndexDestination = 0; { const int32 ChildrenNum = OwnerChildren.Num(); for (; ChildIndexDestination < ChildrenNum; ++ChildIndexDestination) { const FSlot& CurSlot = OwnerChildren[ChildIndexDestination]; if (NewSlotZOrder < CurSlot.GetZOrder() && &CurSlot != InNewSlot) { // Insert before break; } } if (ChildIndexDestination >= ChildrenNum) { const FSlot& CurSlot = OwnerChildren[ChildrenNum - 1]; if (&CurSlot == InNewSlot) { // No need to move, it's already at the end. ChildIndexDestination = INDEX_NONE; } } } // Move the slot to the correct location if (ChildIndexDestination != INDEX_NONE && InsertedLocation != ChildIndexDestination) { // TPanelChildren::Move does a remove before the insert, that may change the index location if (ChildIndexDestination > InsertedLocation) { --ChildIndexDestination; ensure(false); // we inserted at the end, that should not occurs. } OwnerChildren.Move(InsertedLocation, ChildIndexDestination); } } }}
```

<a id="sym-1557939"></a>

## SConstraintCanvas::AddSlot::__anone97f38820202

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 137 · function

```
SConstraintCanvas::AddSlot::__anone97f38820202()
```

Лямбда AST · строки 137–177

```
136 Захват лямбды — [WeakWidget]
138 Если (TSharedPtr<SConstraintCanvas> Pinned = WeakWidget.Pin())
140   Объявляет — int32 NewSlotZOrder = InNewSlot->GetZOrder();
141   Объявляет — TPanelChildren<FSlot>& OwnerChildren = Pinned->Children;
142   Объявляет — int32 ChildIndexDestination = 0;
144   Объявляет — const int32 ChildrenNum = OwnerChildren.Num();
145   Цикл — for (; ChildIndexDestination < ChildrenNum; ++ChildIndexDestination)
147     Объявляет — const FSlot& CurSlot = OwnerChildren[ChildIndexDestination];
148     Если (NewSlotZOrder < CurSlot.GetZOrder() && &CurSlot != InNewSlot)
151       Выходит из ближайшего цикла или switch — break;
154   Если (ChildIndexDestination >= ChildrenNum)
156     Объявляет — const FSlot& CurSlot = OwnerChildren[ChildrenNum - 1];
157     Если (&CurSlot == InNewSlot)
160       Записывает в ChildIndexDestination значение INDEX_NONE
166   Если (ChildIndexDestination != INDEX_NONE && InsertedLocation != ChildIndexDestination)
169     Если (ChildIndexDestination > InsertedLocation)
171       Операция — --ChildIndexDestination
172       Вызывает ensure(false)
174     Вызывает OwnerChildren.Move(InsertedLocation, ChildIndexDestination)
```

<a id="sym-1557940"></a>

## SConstraintCanvas::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 180 · function

```
void SConstraintCanvas::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Children.Empty()
```

<a id="sym-1557941"></a>

## SConstraintCanvas::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 185 · function

```
int32 SConstraintCanvas::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 185–199

```
187 Вызывает Invalidate(EInvalidateWidget::Layout)
189 Цикл — for (int32 SlotIdx = 0; SlotIdx < Children.Num(); ++SlotIdx)
191   Если (SlotWidget == Children[SlotIdx].GetWidget())
193     Вызывает Children.RemoveAt(SlotIdx)
194     Возвращает SlotIdx
198 Возвращает -1
```

<a id="sym-1557942"></a>

## SConstraintCanvas::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 204 · function

```
void SConstraintCanvas::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 204–208

```
206 Объявляет — FArrangedChildLayers ChildLayers;
207 Вызывает ArrangeLayeredChildren(AllottedGeometry, ArrangedChildren, ChildLayers)
```

<a id="sym-1557943"></a>

## SConstraintCanvas::ArrangeLayeredChildren

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 210 · function

```
void SConstraintCanvas::ArrangeLayeredChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,FArrangedChildLayers & ArrangedChildLayers) const
```

AST · строки 210–312

```
212 Если (Children.Num() > 0)
217   Ветка препроцессора — #if WITH_EDITOR
218     Объявляет — const bool bExplicitChildZOrder = GetDefault<USlateSettings>()->bExplicitCanvasChildZOrder;
219     Ветка препроцессора — #else
220       Объявляет — const static bool bExplicitChildZOrder = GetDefault<USlateSettings>()->bExplicitCanvasChildZOrder;
223   Объявляет — float LastZOrder = -FLT_MAX;
226   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
228     Объявляет — const SConstraintCanvas::FSlot& CurChild = Children[ChildIndex];
229     Объявляет — const TSharedRef<SWidget>& CurWidget = CurChild.GetWidget();
231     Объявляет — const EVisibility ChildVisibility = CurWidget->GetVisibility();
232     Если (ArrangedChildren.Accepts(ChildVisibility))
234       Объявляет — const FMargin Offset = CurChild.GetOffset();
235       Объявляет — const FVector2D Alignment = CurChild.GetAlignment();
236       Объявляет — const FAnchors Anchors = CurChild.GetAnchors();
238       Объявляет — const bool AutoSize = CurChild.GetAutoSize();
240       Объявляет — const FMargin AnchorPixels = FMargin(Anchors.Minimum.X * AllottedGeometry.GetLocalSize().X, Anchors.Minimum.Y * AllottedGeometry.GetLocalSize().Y, Anchors.Maximum.X * AllottedGeometry.GetLocalSize().X, Anchors.Maximum.Y * AllottedGeometry.GetLocalSize().Y);
246       Объявляет — const bool bIsHorizontalStretch = Anchors.Minimum.X != Anchors.Maximum.X;
247       Объявляет — const bool bIsVerticalStretch = Anchors.Minimum.Y != Anchors.Maximum.Y;
249       Объявляет — const FVector2D SlotSize = FVector2D(Offset.Right, Offset.Bottom);
251       Объявляет — const FVector2D Size = AutoSize ? CurWidget->GetDesiredSize() : SlotSize;
254       Объявляет — FVector2D AlignmentOffset = Size * Alignment;
257       Объявляет — FVector2D LocalPosition, LocalSize;
260       Если (bIsHorizontalStretch)
262         Записывает в LocalPosition.X значение AnchorPixels.Left + Offset.Left
263         Записывает в LocalSize.X значение AnchorPixels.Right - LocalPosition.X - Offset.Right
265       Иначе
267         Записывает в LocalPosition.X значение AnchorPixels.Left + Offset.Left - AlignmentOffset.X
268         Записывает в LocalSize.X значение Size.X
272       Если (bIsVerticalStretch)
274         Записывает в LocalPosition.Y значение AnchorPixels.Top + Offset.Top
275         Записывает в LocalSize.Y значение AnchorPixels.Bottom - LocalPosition.Y - Offset.Bottom
277       Иначе
279         Записывает в LocalPosition.Y значение AnchorPixels.Top + Offset.Top - AlignmentOffset.Y
280         Записывает в LocalSize.Y значение Size.Y
284       Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( // The child widget being arranged CurWidget, // Child's local position (i.e. position within parent)
					LocalPosition,
					// Child's size LocalSize ))
293       Объявляет — bool bNewLayer = true;
294       Если (bExplicitChildZOrder)
297         Записывает в bNewLayer значение false
298         Если (CurChild.GetZOrder() > LastZOrder + DELTA)
300           Если (ArrangedChildLayers.Num() > 0)
302             Записывает в bNewLayer значение true
304           Записывает в LastZOrder значение CurChild.GetZOrder()
308       Вызывает ArrangedChildLayers.Add(bNewLayer)
```

<a id="sym-1557944"></a>

## SConstraintCanvas::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 314 · function

```
int32 SConstraintCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 314–354

```
316 Вызывает SCOPED_NAMED_EVENT_TEXT("SConstraintCanvas", FColor::Orange)
318 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
319 Объявляет — FArrangedChildLayers ChildLayers;
320 Вызывает ArrangeLayeredChildren(AllottedGeometry, ArrangedChildren, ChildLayers)
322 Объявляет — const bool bForwardedEnabled = ShouldBeEnabled(bParentEnabled);
326 Объявляет — int32 MaxLayerId = LayerId;
327 Объявляет — int32 ChildLayerId = LayerId;
329 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
331 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
333   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
335   Если (!IsChildWidgetCulled(MyCullingRect, CurWidget))
338     Если (ChildLayers[ChildIndex])
340       Записывает в ChildLayerId значение MaxLayerId + 1
343     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, ChildLayerId, InWidgetStyle, bForwardedEnabled);
345     Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
347   Иначе
353 Возвращает MaxLayerId
```

<a id="sym-1557945"></a>

## SConstraintCanvas::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 356 · function

```
FVector2D SConstraintCanvas::ComputeDesiredSize(float) const
```

AST · строки 356–389

```
358 Объявляет — FVector2D FinalDesiredSize(0,0);
361 Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
363   Объявляет — const SConstraintCanvas::FSlot& CurChild = Children[ChildIndex];
364   Объявляет — const TSharedRef<SWidget>& Widget = CurChild.GetWidget();
365   Объявляет — const EVisibility ChildVisibilty = Widget->GetVisibility();
368   Если ( ChildVisibilty != EVisibility::Collapsed )
370     Объявляет — const FMargin Offset = CurChild.GetOffset();
371     Объявляет — const FVector2D Alignment = CurChild.GetAlignment();
372     Объявляет — const FAnchors Anchors = CurChild.GetAnchors();
374     Объявляет — const FVector2D SlotSize = FVector2D(Offset.Right, Offset.Bottom);
376     Объявляет — const bool AutoSize = CurChild.GetAutoSize();
378     Объявляет — const FVector2D Size = AutoSize ? Widget->GetDesiredSize() : SlotSize;
380     Объявляет — const bool bIsDockedHorizontally = ( Anchors.Minimum.X == Anchors.Maximum.X ) && ( Anchors.Minimum.X == 0 || Anchors.Minimum.X == 1 );
381     Объявляет — const bool bIsDockedVertically = ( Anchors.Minimum.Y == Anchors.Maximum.Y ) && ( Anchors.Minimum.Y == 0 || Anchors.Minimum.Y == 1 );
383     Записывает в FinalDesiredSize.X значение FMath::Max(FinalDesiredSize.X, Size.X + ( bIsDockedHorizontally ? FMath::Abs(Offset.Left) : 0.0f ))
384     Записывает в FinalDesiredSize.Y значение FMath::Max(FinalDesiredSize.Y, Size.Y + ( bIsDockedVertically ? FMath::Abs(Offset.Top) : 0.0f ))
388 Возвращает FinalDesiredSize
```

<a id="sym-1557946"></a>

## SConstraintCanvas::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SConstraintCanvas.cpp, строка 391 · function

```
FChildren * SConstraintCanvas::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 391–394

```
393 Возвращает &Children
```

<a id="sym-1557947"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 6 · function

```
SLATE_IMPLEMENT_WIDGET(SDPIScaler)
```

Границы Ctags · строки 6–11

```
9 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SlotPadding", ChildSlot.SlotPaddingAttribute, EInvalidateWidgetReason::Layout)
10 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DPIScale", DPIScaleAttribute, EInvalidateWidgetReason::Prepass)
```

<a id="sym-1557948"></a>

## SDPIScaler::SDPIScaler

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 13 · function

```
SDPIScaler::SDPIScaler()
```

AST · строки 13–20

```
14 Инициализирует — : ChildSlot(this) , DPIScaleAttribute(*this, 1.f)
17 Вызывает SetCanTick(false)
18 Записывает в bCanSupportFocus значение false
19 Записывает в bHasRelativeLayoutScale значение true
```

<a id="sym-1557949"></a>

## SDPIScaler::~SDPIScaler

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 22 · prototype

```
SDPIScaler::~SDPIScaler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557950"></a>

## SDPIScaler::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 24 · function

```
void SDPIScaler::Construct(const FArguments & InArgs)
```

AST · строки 24–32

```
26 Вызывает SetDPIScale(InArgs._DPIScale)
28 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1557951"></a>

## SDPIScaler::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 34 · function

```
void SDPIScaler::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 34–48

```
36 Объявляет — const EVisibility MyVisibility = this->GetVisibility();
37 Если ( ArrangedChildren.Accepts( MyVisibility ) )
39   Объявляет — const float MyDPIScale = DPIScaleAttribute.Get();
41   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( this->ChildSlot.GetWidget(), FVector2D::ZeroVector, AllottedGeometry.GetLocalSize() / MyDPIScale, MyDPIScale ))
```

<a id="sym-1557952"></a>

## SDPIScaler::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 50 · function

```
FVector2D SDPIScaler::ComputeDesiredSize(float) const
```

AST · строки 50–58

```
52 Объявляет — float DPIScaleValue = DPIScaleAttribute.Get();
53 Если (ensure(DPIScaleValue > 0.f))
55   Возвращает DPIScaleValue * ChildSlot.GetWidget()->GetDesiredSize()
57 Возвращает ChildSlot.GetWidget()->GetDesiredSize()
```

<a id="sym-1557953"></a>

## SDPIScaler::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 60 · function

```
FChildren * SDPIScaler::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 60–63

```
62 Возвращает &ChildSlot
```

<a id="sym-1557954"></a>

## SDPIScaler::SetContent

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 65 · function

```
void SDPIScaler::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 65–71

```
67 Операция — ChildSlot [ InContent ]
```

<a id="sym-1557955"></a>

## SDPIScaler::SetDPIScale

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 73 · function

```
void SDPIScaler::SetDPIScale(TAttribute<float> InDPIScale)
```

AST · строки 73–77

```
75 Вызывает DPIScaleAttribute.Assign(*this, MoveTemp(InDPIScale), 1.f)
76 Вызывает DPIScaleAttribute.UpdateNow(*this)
```

<a id="sym-1557956"></a>

## SDPIScaler::GetRelativeLayoutScale

Source/Runtime/Slate/Private/Widgets/Layout/SDPIScaler.cpp, строка 79 · function

```
float SDPIScaler::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

Возвращает результат DPIScaleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает DPIScaleAttribute.Get()
```

<a id="sym-1557957"></a>

## SExpandableArea::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 14 · function

```
void SExpandableArea::Construct(const FArguments & InArgs)
```

AST · строки 14–91

```
16 Вызывает check(InArgs._Style)
18 Записывает в bAreaCollapsed значение InArgs._InitiallyCollapsed
19 Записывает в MinWidth значение InArgs._MinWidth
20 Записывает в MaxHeight значение InArgs._MaxHeight
21 Записывает в OnAreaExpansionChanged значение InArgs._OnAreaExpansionChanged
22 Вызывает SetStyle(InArgs._Style)
24 Объявляет — TSharedRef<SWidget> HeaderContent = InArgs._HeaderContent.Widget;
25 Если ( HeaderContent == SNullWidget::NullWidget )
27   Записывает в HeaderContent значение SNew(STextBlock) .Text(InArgs._AreaTitle) .Font(InArgs._AreaTitleFont)
37 Объявляет — const bool bBodyDiffers = InArgs._BodyBorderImage != nullptr || InArgs._BodyBorderBackgroundColor.IsSet();
38 Объявляет — const TAttribute<const FSlateBrush*> FullBorderImage = bBodyDiffers ? FStyleDefaults::GetNoBrush() : InArgs._BorderImage;
39 Объявляет — const TAttribute<FSlateColor> FullBorderBackgroundColor = bBodyDiffers ? FLinearColor::Transparent : InArgs._BorderBackgroundColor;
40 Объявляет — const TAttribute<const FSlateBrush*> TitleBorderImage = !bBodyDiffers ? FStyleDefaults::GetNoBrush() : InArgs._BorderImage;
41 Объявляет — const TAttribute<FSlateColor> TitleBorderBackgroundColor = !bBodyDiffers ? FLinearColor::Transparent : InArgs._BorderBackgroundColor;
43 Записывает в bAllowAnimatedTransition значение InArgs._AllowAnimatedTransition
44 Операция — ChildSlot [ SAssignNew(WidgetBorder, SBorder ) .BorderImage( FullBorderImage ) .BorderBackgroundColor( FullBorderBackgroundColor ) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew( TitleBorder, SBorder ) .BorderImage(TitleBorderImage) .BorderBackgroundColor(TitleBorderBackgroundColor) .Padding(0.0f) [ SAssignNew(ExpandingButton, SButton ) .Cursor(InArgs._HeaderCursor.IsSet() ? InArgs._HeaderCursor : GetCursor()) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(InArgs._HeaderPadding) .ForegroundColor(FSlateColor::UseForeground()) .OnClicked( this, &SExpandableArea::OnHeaderClicked ) [ ConstructHeaderWidget( InArgs, HeaderContent ) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(BodyBorder, SBorder) .Visibility(this, &SExpandableArea::OnGetContentVisibility) .BorderImage(InArgs._BodyBorderImage) .BorderBackgroundColor(InArgs._BodyBorderBackgroundColor) .Padding(InArgs._Padding) .DesiredSizeScale(this, &SExpandableArea::GetSectionScale) [ InArgs._BodyContent.Widget ] ] ] ]
87 Если (bBodyDiffers)
89   Записывает в WidgetBorder значение TitleBorder
```

<a id="sym-1557958"></a>

## SExpandableArea::SetExpanded

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 93 · function

```
void SExpandableArea::SetExpanded(bool bExpanded)
```

AST · строки 93–112

```
96 Если ( bAreaCollapsed == bExpanded )
98   Записывает в bAreaCollapsed значение !bExpanded
100   Если ( bExpanded )
102     Вызывает RolloutCurve.JumpToEnd()
104   Иначе
106     Вызывает RolloutCurve.JumpToStart()
110   Вызывает OnAreaExpansionChanged.ExecuteIfBound( bExpanded )
```

<a id="sym-1557959"></a>

## SExpandableArea::SetExpanded_Animated

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 114 · function

```
void SExpandableArea::SetExpanded_Animated(bool bExpanded)
```

AST · строки 114–134

```
116 Объявляет — const bool bShouldBeCollapsed = !bExpanded;
117 Если (bAreaCollapsed != bShouldBeCollapsed)
119   Записывает в bAreaCollapsed значение bShouldBeCollapsed
120   Если (!bAreaCollapsed)
122     Записывает в RolloutCurve значение FCurveSequence(0.0f, RolloutCurve.GetCurve(0).DurationSeconds, ECurveEaseFunction::CubicOut)
123     Вызывает RolloutCurve.Play(this->AsShared())
125   Иначе
127     Записывает в RolloutCurve значение FCurveSequence(0.0f, RolloutCurve.GetCurve(0).DurationSeconds, ECurveEaseFunction::CubicIn)
128     Вызывает RolloutCurve.PlayReverse(this->AsShared())
132   Вызывает OnAreaExpansionChanged.ExecuteIfBound(!bAreaCollapsed)
```

<a id="sym-1557960"></a>

## SExpandableArea::ConstructHeaderWidget

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 136 · function

```
TSharedRef<SWidget> SExpandableArea::ConstructHeaderWidget(const FArguments & InArgs,TSharedRef<SWidget> HeaderContent)
```

AST · строки 136–155

```
138 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(InArgs._AreaTitlePadding) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SExpandableArea::OnGetCollapseImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ HeaderContent ]
```

<a id="sym-1557961"></a>

## SExpandableArea::OnGetContentVisibility

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 157 · function

```
EVisibility SExpandableArea::OnGetContentVisibility() const
```

AST · строки 157–162

```
159 Объявляет — float Scale = GetSectionScale().Y;
161 Возвращает Scale > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1557962"></a>

## SExpandableArea::OnHeaderClicked

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 165 · function

```
FReply SExpandableArea::OnHeaderClicked()
```

AST · строки 165–171

```
168 Вызывает OnToggleContentVisibility()
170 Возвращает FReply::Handled()
```

<a id="sym-1557963"></a>

## SExpandableArea::OnToggleContentVisibility

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 173 · function

```
void SExpandableArea::OnToggleContentVisibility()
```

AST · строки 173–176

```
175 Операция — bAllowAnimatedTransition ? SetExpanded_Animated(!!bAreaCollapsed) : SetExpanded(!!bAreaCollapsed)
```

<a id="sym-1557964"></a>

## SExpandableArea::OnGetCollapseImage

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 178 · function

```
const FSlateBrush * SExpandableArea::OnGetCollapseImage() const
```

Выбирает возвращаемое выражение по условию bAreaCollapsed. При истинном условии вычисляется CollapsedImage, при ложном — ExpandedImage.

AST · строки 178–181

```
180 Возвращает bAreaCollapsed ? CollapsedImage : ExpandedImage
```

<a id="sym-1557965"></a>

## SExpandableArea::GetSectionScale

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 183 · function

```
FVector2D SExpandableArea::GetSectionScale() const
```

AST · строки 183–187

```
185 Объявляет — float Scale = RolloutCurve.GetLerp();
186 Возвращает FVector2D( 1.0f, Scale )
```

<a id="sym-1557966"></a>

## SExpandableArea::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 189 · function

```
FVector2D SExpandableArea::ComputeDesiredSize(float) const
```

AST · строки 189–212

```
191 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
192 Если ( ChildVisibility != EVisibility::Collapsed )
194   Объявляет — FVector2D SlotWidgetDesiredSize = ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize();
197   Если ( MinWidth > 0.0f )
199     Записывает в SlotWidgetDesiredSize.X значение FMath::Max( MinWidth, SlotWidgetDesiredSize.X )
203   Если ( MaxHeight > 0.0f )
205     Записывает в SlotWidgetDesiredSize.Y значение FMath::Min( MaxHeight, SlotWidgetDesiredSize.Y )
208   Возвращает SlotWidgetDesiredSize
211 Возвращает FVector2D::ZeroVector
```

<a id="sym-1557967"></a>

## SExpandableArea::IsTitleHovered

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 214 · function

```
bool SExpandableArea::IsTitleHovered() const
```

AST · строки 214–217

```
216 Возвращает TitleBorder.IsValid() && TitleBorder->IsHovered()
```

<a id="sym-1557968"></a>

## SExpandableArea::SetMaxHeight

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 220 · function

```
void SExpandableArea::SetMaxHeight(float InMaxHeight)
```

AST · строки 220–227

```
222 Если (MaxHeight != InMaxHeight)
224   Записывает в MaxHeight значение InMaxHeight
225   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557969"></a>

## SExpandableArea::SetStyle

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 229 · function

```
void SExpandableArea::SetStyle(const FExpandableAreaStyle * InStyle)
```

AST · строки 229–244

```
231 Вызывает check(InStyle)
232 Записывает в WidgetStyle значение InStyle
233 Записывает в CollapsedImage значение &WidgetStyle->CollapsedImage
234 Записывает в ExpandedImage значение &WidgetStyle->ExpandedImage
235 Записывает в RolloutCurve значение FCurveSequence(0.0f, WidgetStyle->RolloutAnimationSeconds, ECurveEaseFunction::CubicOut)
238 Если (!bAreaCollapsed)
240   Вызывает RolloutCurve.JumpToEnd()
243 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557970"></a>

## SExpandableArea::SetBorderBrush

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 246 · function

```
void SExpandableArea::SetBorderBrush(const FSlateBrush * InBorderBrush)
```

AST с фрагментами · строки 246–250

```
248 Вызывает check(WidgetBorder)
249 Вызывает WidgetBorder->SetBorderImage(InBorderBrush)
```

<a id="sym-1557971"></a>

## SExpandableArea::InvalidateStyle

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 252 · function

```
void SExpandableArea::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557972"></a>

## SExpandableArea::InvalidateBorderBrush

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 257 · function

```
void SExpandableArea::InvalidateBorderBrush()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1557973"></a>

## SExpandableArea::SetBorderBackgroundColor

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 262 · function

```
void SExpandableArea::SetBorderBackgroundColor(const FSlateColor & InBorderColor)
```

AST с фрагментами · строки 262–266

```
264 Вызывает check(WidgetBorder)
265 Вызывает WidgetBorder->SetBorderBackgroundColor(InBorderColor)
```

<a id="sym-1557974"></a>

## SExpandableArea::SetHeaderPadding

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 268 · function

```
void SExpandableArea::SetHeaderPadding(FMargin InHeaderPadding)
```

AST с фрагментами · строки 268–272

```
270 Вызывает check(ExpandingButton)
271 Вызывает ExpandingButton->SetContentPadding(InHeaderPadding)
```

<a id="sym-1557975"></a>

## SExpandableArea::SetAreaPadding

Source/Runtime/Slate/Private/Widgets/Layout/SExpandableArea.cpp, строка 274 · function

```
void SExpandableArea::SetAreaPadding(FMargin InAreaPadding)
```

AST с фрагментами · строки 274–278

```
276 Вызывает check(BodyBorder)
277 Вызывает BodyBorder->SetPadding(InAreaPadding)
```

<a id="sym-1557976"></a>

## SFxWidget::SFxWidget

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 8 · function

```
SFxWidget::SFxWidget()
```

AST · строки 8–15

```
9 Инициализирует — : RenderScale(*this, 1.f) , RenderScaleOrigin(*this, FVector2D::ZeroVector) , LayoutScale(*this, 1.f) , VisualOffset(*this, FVector2D::ZeroVector) , bIgnoreClipping(*this, true)
14 Пустое тело функции.
```

<a id="sym-1557977"></a>

## SFxWidget::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 17 · function

```
void SFxWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–32

```
19 Вызывает RenderScale.Assign(*this, InArgs._RenderScale)
20 Вызывает RenderScaleOrigin.Assign(*this, InArgs._RenderScaleOrigin)
21 Вызывает LayoutScale.Assign(*this, InArgs._LayoutScale)
22 Вызывает VisualOffset.Assign(*this, InArgs._VisualOffset)
23 Вызывает bIgnoreClipping.Assign(*this, InArgs._IgnoreClipping)
24 Вызывает SetColorAndOpacity(InArgs._ColorAndOpacity)
26 Операция — this->ChildSlot .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) [ InArgs._Content.Widget ]
```

<a id="sym-1557978"></a>

## SFxWidget::SetVisualOffset

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 34 · function

```
void SFxWidget::SetVisualOffset(TAttribute<FVector2D> InOffset)
```

AST · строки 34–37

```
36 Вызывает VisualOffset.Assign(*this, MoveTemp(InOffset))
```

<a id="sym-1557979"></a>

## SFxWidget::SetVisualOffset

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 39 · function

```
void SFxWidget::SetVisualOffset(FVector InOffset)
```

AST · строки 39–42

```
41 Вызывает VisualOffset.Set(*this, FVector2D(InOffset.X, InOffset.Y))
```

<a id="sym-1557980"></a>

## SFxWidget::SetRenderScale

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 44 · function

```
void SFxWidget::SetRenderScale(TAttribute<float> InScale)
```

Передаёт управление RenderScale.Assign с аргументами *this, InScale. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает RenderScale.Assign(*this, InScale)
```

<a id="sym-1557981"></a>

## SFxWidget::SetRenderScale

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 49 · function

```
void SFxWidget::SetRenderScale(float InScale)
```

Передаёт управление RenderScale.Set с аргументами *this, InScale. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает RenderScale.Set(*this, InScale)
```

<a id="sym-1557982"></a>

## SFxWidget::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 59 · function

```
int32 SFxWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 59–94

```
62 Объявляет — const FVector2D ScaleOrigin = RenderScaleOrigin.Get() * AllottedGeometry.GetLocalSize();
63 Объявляет — const FVector2D Offset = VisualOffset.Get() * AllottedGeometry.GetLocalSize();
65 Объявляет — const FSlateLayoutTransform SlateRenderTransform = Concatenate(FSlateLayoutTransform(Inverse(ScaleOrigin)), FSlateLayoutTransform(RenderScale.Get(), ScaleOrigin), FSlateLayoutTransform(Offset));
67 Объявляет — FGeometry ModifiedGeometry = AllottedGeometry.MakeChild(AllottedGeometry.GetLocalSize(), SlateRenderTransform);
69 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
70 Вызывает this->ArrangeChildren(ModifiedGeometry, ArrangedChildren)
73 Если ( ArrangedChildren.Num() > 0 )
75   Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
78   Вызывает check( ArrangedChildren.Num() == 1 )
79   Объявляет — const FArrangedWidget& TheChild = ArrangedChildren[0];
82   Объявляет — const FSlateRect ChildClippingRect = (bIgnoreClipping.Get()) ? ModifiedGeometry.GetLayoutBoundingRect() : MyCullingRect.IntersectionWith(ModifiedGeometry.GetLayoutBoundingRect());
86   Объявляет — FWidgetStyle CompoundedWidgetStyle = FWidgetStyle(InWidgetStyle) .BlendColorAndOpacityTint(GetColorAndOpacity()) .SetForegroundColor(bShouldBeEnabled ? GetForegroundColor() : GetDisabledForegroundColor());
90   Возвращает TheChild.Widget->Paint( Args.WithNewParent(this), TheChild.Geometry, ChildClippingRect, OutDrawElements, LayerId + 1, CompoundedWidgetStyle, bShouldBeEnabled )
92 Возвращает LayerId
```

<a id="sym-1557983"></a>

## SFxWidget::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 96 · function

```
FVector2D SFxWidget::ComputeDesiredSize(float) const
```

AST · строки 96–100

```
99 Возвращает TransformVector(LayoutScale.Get(), ChildSlot.GetWidget()->GetDesiredSize())
```

<a id="sym-1557984"></a>

## SFxWidget::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SFxWidget.cpp, строка 102 · function

```
void SFxWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 102–115

```
104 Объявляет — const EVisibility MyVisibility = this->GetVisibility();
105 Если ( ArrangedChildren.Accepts( MyVisibility ) )
108   Объявляет — const FSlateLayoutTransform LayoutTransform(LayoutScale.Get());
110   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( this->ChildSlot.GetWidget(), TransformVector(Inverse(LayoutTransform), AllottedGeometry.GetLocalSize()), LayoutTransform))
```

<a id="sym-1557985"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 10 · function

```
SLATE_IMPLEMENT_WIDGET(SGridPanel)
```

Границы Ctags · строки 10–15

```
13 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Slots);
14 Вызывает FSlot::RegisterAttributes(Initializer)
```

<a id="sym-1557986"></a>

## SGridPanel::FSlot::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 17 · function

```
void SGridPanel::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 17–44

```
19 Вызывает TBasicLayoutWidgetSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
20 Если (InArgs._Column.IsSet())
22   Записывает в ColumnParam значение FMath::Max(0, InArgs._Column.GetValue())
24 Если (InArgs._ColumnSpan.IsSet())
26   Записывает в ColumnSpanParam значение FMath::Max(1, InArgs._ColumnSpan.GetValue())
28 Если (InArgs._Row.IsSet())
30   Записывает в RowParam значение FMath::Max(0, InArgs._Row.GetValue())
32 Если (InArgs._RowSpan.IsSet())
34   Записывает в RowSpanParam значение FMath::Max(1, InArgs._RowSpan.GetValue())
36 Если (InArgs._Layer.IsSet())
38   Записывает в LayerParam значение InArgs._Layer.GetValue()
40 Если (InArgs._Nudge.IsSet())
42   Записывает в NudgeParam значение InArgs._Nudge.GetValue()
```

<a id="sym-1557987"></a>

## SGridPanel::SGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 46 · function

```
SGridPanel::SGridPanel()
```

AST · строки 46–50

```
47 Инициализирует — : Slots(this, GET_MEMBER_NAME_CHECKED(SGridPanel, Slots))
49 Вызывает SetCanTick(false)
```

<a id="sym-1557988"></a>

## SGridPanel::~SGridPanel

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 52 · prototype

```
SGridPanel::~SGridPanel()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1557989"></a>

## SGridPanel::Slot

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 54 · function

```
SGridPanel::FSlot::FSlotArguments SGridPanel::Slot(int32 Column,int32 Row,SGridPanel::Layer InLayer)
```

AST · строки 54–57

```
56 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>(Column, Row, InLayer.TheLayer))
```

<a id="sym-1557990"></a>

## SGridPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 59 · function

```
SGridPanel::FScopedWidgetSlotArguments SGridPanel::AddSlot(int32 Column,int32 Row,SGridPanel::Layer InLayer)
```

AST · строки 59–75

```
61 Объявляет — TWeakPtr<SGridPanel> WeakPanel = SharedThis(this);
63 Объявляет — TUniquePtr<FSlot> NewSlot = MakeUnique<FSlot>(Column, Row, InLayer.TheLayer);
64 Записывает в NewSlot->Panel значение WeakPanel
66 Объявляет — int32 InsertLocation = FindInsertSlotLocation(NewSlot.Get());
67 Возвращает FScopedWidgetSlotArguments{ MoveTemp(NewSlot), this->Slots, InsertLocation, [WeakPanel](const FSlot* InNewSlot, int32 InsertedLocation) { if (TSharedPtr<SGridPanel> Panel = WeakPanel.Pin()) { Panel->NotifySlotChanged(InNewSlot); } }}
```

<a id="sym-1557991"></a>

## SGridPanel::AddSlot::__anon729ac6b70102

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 69 · function

```
SGridPanel::AddSlot::__anon729ac6b70102()
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [WeakPanel]
70 Если (TSharedPtr<SGridPanel> Panel = WeakPanel.Pin())
72   Вызывает Panel->NotifySlotChanged(InNewSlot)
```

<a id="sym-1557992"></a>

## SGridPanel::RemoveSlot

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 77 · function

```
bool SGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 77–80

```
79 Возвращает Slots.Remove(SlotWidget) != INDEX_NONE
```

<a id="sym-1557993"></a>

## SGridPanel::ClearChildren

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 82 · function

```
void SGridPanel::ClearChildren()
```

AST · строки 82–87

```
84 Вызывает Columns.Empty()
85 Вызывает Rows.Empty()
86 Вызывает Slots.Empty()
```

<a id="sym-1557994"></a>

## SGridPanel::Construct

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 89 · function

```
void SGridPanel::Construct(const FArguments & InArgs)
```

AST · строки 89–115

```
91 Записывает в TotalDesiredSizes значение FVector2D::ZeroVector
95 Вызывает Slots.Reserve(InArgs._Slots.Num())
96 Цикл — for (int32 SlotIndex = 0; SlotIndex < InArgs._Slots.Num(); ++SlotIndex )
98   Объявляет — int32 SlotLocation = FindInsertSlotLocation(InArgs._Slots[SlotIndex].GetSlot());
99   Если (SlotLocation == INDEX_NONE)
101     Записывает в SlotLocation значение Slots.AddSlot(MoveTemp(const_cast<FSlot::FSlotArguments&>(InArgs._Slots[SlotIndex])))
103   Иначе
105     Вызывает Slots.InsertSlot(MoveTemp(const_cast<FSlot::FSlotArguments&>(InArgs._Slots[SlotIndex])), SlotLocation)
108   Объявляет — FSlot& NewSlot = Slots[SlotLocation];
109   Записывает в NewSlot.Panel значение SharedThis(this)
110   Вызывает NotifySlotChanged(&NewSlot)
113 Записывает в ColFillCoefficients значение InArgs.ColFillCoefficients
114 Записывает в RowFillCoefficients значение InArgs.RowFillCoefficients
```

<a id="sym-1557995"></a>

## SGridPanel::OnPaint

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 118 · function

```
int32 SGridPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 118–183

```
120 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
121 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
125 Объявляет — int32 MaxLayerId = LayerId;
127 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
128 Объявляет — const bool bShouldBeEnabled = ShouldBeEnabled(bParentEnabled);
135 Если (ArrangedChildren.Num())
137   Объявляет — int32 LastGridLayer = 0;
138   Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num() && ChildIndex < Slots.Num(); ++ChildIndex)
140     Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
141     Если (CurWidget.Widget->GetVisibility().IsVisible())
143       Объявляет — const FSlot& CurSlot = Slots[ChildIndex];
145       Если (!IsChildWidgetCulled(MyCullingRect, CurWidget))
147         Если (LastGridLayer != CurSlot.GetLayer())
150           Записывает в LastGridLayer значение CurSlot.GetLayer()
153           Записывает в LayerId значение MaxLayerId + 1
156         Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint( NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bShouldBeEnabled );
166         Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
168       Иначе
178 Ветка препроцессора — #ifdef LAYOUT_DEBUG
179   Записывает в LayerId значение LayoutDebugPaint( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId )
182 Возвращает MaxLayerId
```

<a id="sym-1557996"></a>

## CalculateStretchedCellSizes

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 185 · function

```
void CalculateStretchedCellSizes(TArray<float> & OutSizes,float AllotedSize,const TArray<float> & InDesiredSizes,const TArray<TAttribute<float>> & Coefficients)
```

AST · строки 185–215

```
187 Объявляет — const int32 NumCoefficients = Coefficients.Num();
188 Объявляет — float CoefficientTotal = 0.f;
190 Цикл — for(int32 Index=0; Index < InDesiredSizes.Num(); ++Index)
192   Объявляет — const float Coefficient = Index < NumCoefficients ? Coefficients[Index].Get(0) : 0;
195   Если (Coefficient == 0)
197     Обновляет AllotedSize операцией -= с InDesiredSizes[Index]
199   Иначе
202     Обновляет CoefficientTotal операцией += с Coefficient
206 Цикл — for(int32 Index=0; Index < InDesiredSizes.Num(); ++Index)
208   Объявляет — const float Coefficient = Index < NumCoefficients ? Coefficients[Index].Get(0) : 0;
211   Записывает в OutSizes[Index] значение Coefficient != 0 ? (Coefficient / CoefficientTotal * AllotedSize) : InDesiredSizes[Index]
```

<a id="sym-1557997"></a>

## SGridPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 217 · function

```
void SGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 217–278

```
225 Объявляет — float ColumnCoeffTotal = 0.0f;
226 Объявляет — TArray<float> FinalColumns;
227 Если ( Columns.Num() > 0 )
229   Вызывает FinalColumns.AddUninitialized(Columns.Num())
230   Записывает в FinalColumns[FinalColumns.Num()-1] значение 0.0f
233 Объявляет — float RowCoeffTotal = 0.0f;
234 Объявляет — TArray<float> FinalRows;
235 Если ( Rows.Num() > 0 )
237   Вызывает FinalRows.AddUninitialized(Rows.Num())
238   Записывает в FinalRows[FinalRows.Num()-1] значение 0.0f
241 Вызывает CalculateStretchedCellSizes(FinalColumns, AllottedGeometry.GetLocalSize().X, Columns, ColFillCoefficients)
242 Вызывает CalculateStretchedCellSizes(FinalRows, AllottedGeometry.GetLocalSize().Y, Rows, RowFillCoefficients)
245 Вызывает ComputePartialSums(FinalColumns)
246 Вызывает ComputePartialSums(FinalRows)
249 Цикл — for( int32 SlotIndex=0; SlotIndex < Slots.Num(); ++SlotIndex )
251   Объявляет — const FSlot& CurSlot = Slots[SlotIndex];
252   Объявляет — const EVisibility ChildVisibility = CurSlot.GetWidget()->GetVisibility();
253   Если ( ArrangedChildren.Accepts(ChildVisibility) )
256     Объявляет — const FVector2D ThisCellOffset( FinalColumns[CurSlot.GetColumn()], FinalRows[CurSlot.GetRow()] );
260     Объявляет — const FVector2D CellSize( FinalColumns[CurSlot.GetColumn() + CurSlot.GetColumnSpan()] - ThisCellOffset.X, FinalRows[CurSlot.GetRow() + CurSlot.GetRowSpan()] - ThisCellOffset.Y);
266     Объявляет — const FMargin SlotPadding(CurSlot.GetPadding());
267     Объявляет — AlignmentArrangeResult XAxisResult = AlignChild<Orient_Horizontal>( CellSize.X, CurSlot, SlotPadding );
268     Объявляет — AlignmentArrangeResult YAxisResult = AlignChild<Orient_Vertical>( CellSize.Y, CurSlot, SlotPadding );
271     Вызывает ArrangedChildren.AddWidget( ChildVisibility, AllottedGeometry.MakeChild( CurSlot.GetWidget(), ThisCellOffset + FVector2D( XAxisResult.Offset, YAxisResult.Offset ) + CurSlot.GetNudge(), FVector2D(XAxisResult.Size, YAxisResult.Size) ))
```

<a id="sym-1557998"></a>

## SGridPanel::CacheDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 281 · function

```
void SGridPanel::CacheDesiredSize(float LayoutScaleMultiplier)
```

AST · строки 281–298

```
284 Вызывает ComputeDesiredCellSizes( Columns, Rows )
286 Записывает в TotalDesiredSizes значение FVector2D::ZeroVector
287 Цикл — for (int ColId=0; ColId < Columns.Num(); ++ColId)
289   Обновляет TotalDesiredSizes.X операцией += с Columns[ColId]
292 Цикл — for(int RowId=0; RowId < Rows.Num(); ++RowId)
294   Обновляет TotalDesiredSizes.Y операцией += с Rows[RowId]
297 Вызывает SPanel::CacheDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1557999"></a>

## SGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 301 · function

```
FVector2D SGridPanel::ComputeDesiredSize(float) const
```

AST · строки 301–304

```
303 Возвращает TotalDesiredSizes
```

<a id="sym-1558000"></a>

## SGridPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Layout/SGridPanel.cpp, строка 307 · function

```
FChildren * SGridPanel::GetChildren()
```

Применяет унарный оператор & к Slots и возвращает результат.

AST · строки 307–310

```
309 Возвращает &Slots
```

