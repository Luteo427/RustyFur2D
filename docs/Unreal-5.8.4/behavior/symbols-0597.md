# Записи 596001–597000

[По модулям](README.md) · [Предыдущий том](symbols-0596.md) · [Следующий том](symbols-0598.md)

<a id="sym-596001"></a>

## FAudioUnitProcessor::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 10 · function

```
const float FAudioUnitProcessor::GetOutputValue(const FVector2D OutputRange,const float InSliderValue)
```

AST · строки 10–13

```
12 Возвращает FMath::GetMappedRangeValueClamped(FVector2D(0.0f, 1.0f), OutputRange, InSliderValue)
```

<a id="sym-596002"></a>

## FAudioUnitProcessor::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 15 · function

```
const float FAudioUnitProcessor::GetOutputValueForText(const FVector2D OutputRange,const float InSliderValue)
```

Возвращает результат GetOutputValue с аргументами OutputRange, InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает GetOutputValue(OutputRange, InSliderValue)
```

<a id="sym-596003"></a>

## FAudioUnitProcessor::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 20 · function

```
const float FAudioUnitProcessor::GetSliderValue(const FVector2D OutputRange,const float OutputValue)
```

AST · строки 20–23

```
22 Возвращает FMath::GetMappedRangeValueClamped(OutputRange, FVector2D(0.0f, 1.0f), OutputValue)
```

<a id="sym-596004"></a>

## FAudioUnitProcessor::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 25 · function

```
const float FAudioUnitProcessor::GetSliderValueForText(const FVector2D OutputRange,const float OutputValue)
```

Возвращает результат GetSliderValue с аргументами OutputRange, OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetSliderValue(OutputRange, OutputValue)
```

<a id="sym-596005"></a>

## FVolumeProcessor::GetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 30 · function

```
const FText FVolumeProcessor::GetUnitsText()
```

Возвращает результат FText::FromString с аргументами "dB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FText::FromString("dB")
```

<a id="sym-596006"></a>

## FVolumeProcessor::GetDefaultOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 35 · function

```
const FVector2D FVolumeProcessor::GetDefaultOutputRange()
```

AST · строки 35–43

```
37 Если (bUseLinearOutput)
39   Возвращает NormalizedLinearSliderRange
42 Возвращает FVector2D(-100.0f, 0.0f)
```

<a id="sym-596007"></a>

## FVolumeProcessor::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 45 · function

```
const float FVolumeProcessor::GetOutputValue(const FVector2D OutputRange,const float InSliderValue)
```

AST · строки 45–57

```
47 Если (bUseLinearOutput)
50   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
51   Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue)
53 Иначе
55   Возвращает GetDbValueFromSliderValue(OutputRange, InSliderValue)
```

<a id="sym-596008"></a>

## FVolumeProcessor::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 59 · function

```
const float FVolumeProcessor::GetOutputValueForText(const FVector2D OutputRange,const float InSliderValue)
```

Возвращает результат GetDbValueFromSliderValue с аргументами OutputRange, InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает GetDbValueFromSliderValue(OutputRange, InSliderValue)
```

<a id="sym-596009"></a>

## FVolumeProcessor::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 64 · function

```
const float FVolumeProcessor::GetSliderValue(const FVector2D OutputRange,const float OutputValue)
```

AST · строки 64–76

```
66 Если (bUseLinearOutput)
69   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
70   Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, OutputValue)
72 Иначе
74   Возвращает GetSliderValueFromDb(OutputRange, OutputValue)
```

<a id="sym-596010"></a>

## FVolumeProcessor::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 78 · function

```
const float FVolumeProcessor::GetSliderValueForText(const FVector2D OutputRange,const float OutputValue)
```

AST · строки 78–81

```
80 Возвращает GetSliderValueFromDb(OutputRange, OutputValue)
80 Операция — ;
```

<a id="sym-596011"></a>

## FVolumeProcessor::GetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 85 · function

```
const FVector2D FVolumeProcessor::GetOutputRange(const FVector2D InRange)
```

AST · строки 85–96

```
88 Если (bUseLinearOutput)
91   Объявляет — FVector2D RangeInDecibels = FVector2D(Audio::ConvertToDecibels(InRange.X), Audio::ConvertToDecibels(InRange.Y));
92   Возвращает FVector2D(FMath::Max(MinDbValue, RangeInDecibels.X), FMath::Min(MaxDbValue, RangeInDecibels.Y))
95 Возвращает FVector2D(FMath::Max(MinDbValue, InRange.X), FMath::Min(MaxDbValue, InRange.Y))
```

<a id="sym-596012"></a>

## FVolumeProcessor::GetDbValueFromSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 98 · function

```
const float FVolumeProcessor::GetDbValueFromSliderValue(const FVector2D OutputRange,const float InSliderValue)
```

AST · строки 98–107

```
101 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
102 Объявляет — const float LinearSliderValue = FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue);
104 Объявляет — float OutputValue = Audio::ConvertToDecibels(LinearSliderValue);
106 Возвращает FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y)
```

<a id="sym-596013"></a>

## FVolumeProcessor::GetSliderValueFromDb

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 109 · function

```
const float FVolumeProcessor::GetSliderValueFromDb(const FVector2D OutputRange,const float DbValue)
```

AST · строки 109–117

```
111 Объявляет — float ClampedValue = FMath::Clamp(DbValue, OutputRange.X, OutputRange.Y);
113 Объявляет — float LinearSliderValue = Audio::ConvertToLinear(ClampedValue);
115 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
116 Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, LinearSliderValue)
```

<a id="sym-596014"></a>

## FFrequencyProcessor::GetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 119 · function

```
const FText FFrequencyProcessor::GetUnitsText()
```

AST · строки 119–122

```
121 Возвращает FText::FromString("Hz")
121 Операция — ;
```

<a id="sym-596015"></a>

## FFrequencyProcessor::GetDefaultOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 124 · function

```
const FVector2D FFrequencyProcessor::GetDefaultOutputRange()
```

Возвращает результат FVector2D с аргументами MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
```

<a id="sym-596016"></a>

## FFrequencyProcessor::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 129 · function

```
const float FFrequencyProcessor::GetOutputValue(const FVector2D OutputRange,const float InSliderValue)
```

Возвращает результат Audio::GetLogFrequencyClamped с аргументами InSliderValue, NormalizedLinearSliderRange, OutputRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Audio::GetLogFrequencyClamped(InSliderValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596017"></a>

## FFrequencyProcessor::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioInputWidget.cpp, строка 134 · function

```
const float FFrequencyProcessor::GetSliderValue(const FVector2D OutputRange,const float OutputValue)
```

AST · строки 134–147

```
137 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.X))
139   Возвращает NormalizedLinearSliderRange.X
141 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.Y))
143   Возвращает NormalizedLinearSliderRange.Y
146 Возвращает Audio::GetLinearFrequencyClamped(OutputValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596018"></a>

## SAudioMeterPrivate::ConvertMeterChannelInfoAttribute

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 9 · function

```
const TAttribute<TArray<FAudioMeterChannelInfo>> SAudioMeterPrivate::ConvertMeterChannelInfoAttribute(const TAttribute<TArray<FMeterChannelInfo>> & InMeterChannelInfoAttribute)
```

AST · строки 9–25

```
11 Возвращает TAttribute<TArray<FAudioMeterChannelInfo>>::Create([InMeterChannelInfoAttribute]() { const TArray<FMeterChannelInfo>& MeterChannelInfoArray = InMeterChannelInfoAttribute.Get(); TArray<FAudioMeterChannelInfo> AudioMeterChannelInfoArray; AudioMeterChannelInfoArray.Reserve(MeterChannelInfoArray.Num()); for (const FMeterChannelInfo& MeterChannelInfo : MeterChannelInfoArray) { AudioMeterChannelInfoArray.Emplace(static_cast<const FAudioMeterChannelInfo&>(MeterChannelInfo)); } return AudioMeterChannelInfoArray; })
```

<a id="sym-596019"></a>

## SAudioMeterPrivate::ConvertMeterChannelInfoAttribute::__anon70cf87b60102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 12 · function

```
SAudioMeterPrivate::ConvertMeterChannelInfoAttribute::__anon70cf87b60102()
```

Лямбда AST · строки 12–24

```
11 Захват лямбды — [InMeterChannelInfoAttribute]
13 Объявляет — const TArray<FMeterChannelInfo>& MeterChannelInfoArray = InMeterChannelInfoAttribute.Get();
15 Объявляет — TArray<FAudioMeterChannelInfo> AudioMeterChannelInfoArray;
16 Вызывает AudioMeterChannelInfoArray.Reserve(MeterChannelInfoArray.Num())
18 Перебор — for (const FMeterChannelInfo& MeterChannelInfo : MeterChannelInfoArray)
20   Вызывает AudioMeterChannelInfoArray.Emplace(static_cast<const FAudioMeterChannelInfo&>(MeterChannelInfo))
23 Возвращает AudioMeterChannelInfoArray
```

<a id="sym-596020"></a>

## SAudioMeter::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 28 · function

```
void SAudioMeter::Construct(const SAudioMeter::FArguments & InArgs)
```

AST · строки 28–41

```
30 Вызывает SAssignNew(AudioMeterWidget, SAudioMeterWidget) .Orientation(InArgs._Orientation) .BackgroundColor(InArgs._BackgroundColor) .MeterBackgroundColor(InArgs._MeterBackgroundColor) .MeterValueColor(InArgs._MeterValueColor) .MeterPeakColor(InArgs._MeterPeakColor) .MeterScaleColor(InArgs._MeterScaleColor) .MeterScaleLabelColor(InArgs._MeterScaleLabelColor) .MeterClippingColor(InArgs._MeterClippingColor) .Style(InArgs._Style) .MeterChannelInfo(SAudioMeterPrivate::ConvertMeterChannelInfoAttribute(InArgs._MeterChannelInfo))
```

<a id="sym-596021"></a>

## SAudioMeter::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 43 · function

```
int32 SAudioMeter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат AudioMeterWidget->OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает AudioMeterWidget->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-596022"></a>

## SAudioMeter::GetScaleHeight

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 48 · function

```
float SAudioMeter::GetScaleHeight() const
```

Возвращает результат AudioMeterWidget->GetScaleHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает AudioMeterWidget->GetScaleHeight()
```

<a id="sym-596023"></a>

## SAudioMeter::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 53 · function

```
FVector2D SAudioMeter::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат AudioMeterWidget->ComputeDesiredSize с аргументами LayoutScaleMultiplier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает AudioMeterWidget->ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-596024"></a>

## SAudioMeter::ComputeVolatility

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 58 · function

```
bool SAudioMeter::ComputeVolatility() const
```

Возвращает результат AudioMeterWidget->ComputeVolatility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает AudioMeterWidget->ComputeVolatility()
```

<a id="sym-596025"></a>

## SAudioMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 63 · function

```
void SAudioMeter::SetMeterChannelInfo(const TAttribute<TArray<FMeterChannelInfo>> & InMeterChannelInfo)
```

AST · строки 63–66

```
65 Вызывает AudioMeterWidget->SetMeterChannelInfo(SAudioMeterPrivate::ConvertMeterChannelInfoAttribute(InMeterChannelInfo))
```

<a id="sym-596026"></a>

## SAudioMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 68 · function

```
TArray<FMeterChannelInfo> SAudioMeter::GetMeterChannelInfo() const
```

AST · строки 68–71

```
70 Возвращает static_cast<TArray<FMeterChannelInfo>>(AudioMeterWidget->GetMeterChannelInfo())
```

<a id="sym-596027"></a>

## SAudioMeter::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 73 · function

```
void SAudioMeter::SetOrientation(EOrientation InOrientation)
```

Передаёт управление AudioMeterWidget->SetOrientation с аргументами InOrientation. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает AudioMeterWidget->SetOrientation(InOrientation)
```

<a id="sym-596028"></a>

## SAudioMeter::SetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 78 · function

```
void SAudioMeter::SetBackgroundColor(FSlateColor InBackgroundColor)
```

Передаёт управление AudioMeterWidget->SetBackgroundColor с аргументами InBackgroundColor. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает AudioMeterWidget->SetBackgroundColor(InBackgroundColor)
```

<a id="sym-596029"></a>

## SAudioMeter::SetMeterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 83 · function

```
void SAudioMeter::SetMeterBackgroundColor(FSlateColor InMeterBackgroundColor)
```

Передаёт управление AudioMeterWidget->SetMeterBackgroundColor с аргументами InMeterBackgroundColor. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает AudioMeterWidget->SetMeterBackgroundColor(InMeterBackgroundColor)
```

<a id="sym-596030"></a>

## SAudioMeter::SetMeterValueColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 88 · function

```
void SAudioMeter::SetMeterValueColor(FSlateColor InMeterValueColor)
```

Передаёт управление AudioMeterWidget->SetMeterValueColor с аргументами InMeterValueColor. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает AudioMeterWidget->SetMeterValueColor(InMeterValueColor)
```

<a id="sym-596031"></a>

## SAudioMeter::SetMeterPeakColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 93 · function

```
void SAudioMeter::SetMeterPeakColor(FSlateColor InMeterPeakColor)
```

Передаёт управление AudioMeterWidget->SetMeterPeakColor с аргументами InMeterPeakColor. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает AudioMeterWidget->SetMeterPeakColor(InMeterPeakColor)
```

<a id="sym-596032"></a>

## SAudioMeter::SetMeterClippingColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 98 · function

```
void SAudioMeter::SetMeterClippingColor(FSlateColor InMeterClippingColor)
```

Передаёт управление AudioMeterWidget->SetMeterClippingColor с аргументами InMeterClippingColor. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает AudioMeterWidget->SetMeterClippingColor(InMeterClippingColor)
```

<a id="sym-596033"></a>

## SAudioMeter::SetMeterScaleColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 103 · function

```
void SAudioMeter::SetMeterScaleColor(FSlateColor InMeterScaleColor)
```

Передаёт управление AudioMeterWidget->SetMeterScaleColor с аргументами InMeterScaleColor. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AudioMeterWidget->SetMeterScaleColor(InMeterScaleColor)
```

<a id="sym-596034"></a>

## SAudioMeter::SetMeterScaleLabelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioMeter.cpp, строка 108 · function

```
void SAudioMeter::SetMeterScaleLabelColor(FSlateColor InMeterScaleLabelColor)
```

Передаёт управление AudioMeterWidget->SetMeterScaleLabelColor с аргументами InMeterScaleLabelColor. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает AudioMeterWidget->SetMeterScaleLabelColor(InMeterScaleLabelColor)
```

<a id="sym-596035"></a>

## AudioOscilloscopePanelWidgetPrivate::__anona98337dc0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 26 · function

```
AudioOscilloscopePanelWidgetPrivate::__anona98337dc0102(const double InLabelValue)
```

Лямбда AST · строки 26–32

```
25 Захват лямбды — []
27 Объявляет — const float LinearAmplitude = 1.0f - 2.0f * InLabelValue;
29 Объявляет — const FNumberFormattingOptions Formatting = FNumberFormattingOptions().SetMaximumFractionalDigits(2);
31 Возвращает FText::AsNumber(LinearAmplitude, &Formatting)
```

<a id="sym-596036"></a>

## AudioOscilloscopePanelWidgetPrivate::__anona98337dc0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 35 · function

```
AudioOscilloscopePanelWidgetPrivate::__anona98337dc0202(const double InLabelValue)
```

Лямбда AST · строки 35–44

```
34 Захват лямбды — []
36 Объявляет — const float AbsAmplitude = FMath::Abs(InLabelValue * 2.0f - 1.0f);
37 Объявляет — const float GridLineValue = Audio::ConvertToDecibels(AbsAmplitude);
39 Объявляет — const FNumberFormattingOptions Formatting = FNumberFormattingOptions().SetMaximumFractionalDigits(1);
41 Объявляет — const FText GridLineValueText = (GridLineValue <= MIN_VOLUME_DECIBELS) ? FText::FromString("-inf") : FText::AsNumber(GridLineValue, &Formatting);
43 Возвращает GridLineValueText
```

<a id="sym-596037"></a>

## AudioOscilloscopePanelWidgetPrivate::GetValueGridOverlayLabelGenerator

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 46 · function

```
const TFunction<FText (const double)> & AudioOscilloscopePanelWidgetPrivate::GetValueGridOverlayLabelGenerator(const EYAxisLabelsUnit InValueGridOverlayDisplayUnit)
```

Границы Ctags · строки 46–56

```
48 Выбор ветви — switch (InValueGridOverlayDisplayUnit)
50   Ветка default
51   Ветка EYAxisLabelsUnit::Linear
52     Возвращает AudioOscilloscopePanelWidgetPrivate::YAxisValueGeneratorLinear
53   Ветка EYAxisLabelsUnit::Db
54     Возвращает AudioOscilloscopePanelWidgetPrivate::YAxisValueGeneratorDb
```

<a id="sym-596038"></a>

## AudioOscilloscopePanelWidgetPrivate::ConvertEXAxisLabelsUnitToESampledSequenceDisplayUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 58 · function

```
ESampledSequenceDisplayUnit AudioOscilloscopePanelWidgetPrivate::ConvertEXAxisLabelsUnitToESampledSequenceDisplayUnit(EXAxisLabelsUnit InXAxisLabelsUnit)
```

AST · строки 58–68

```
60 Выбор ветви — switch (InXAxisLabelsUnit)
62   Ветка default
63   Ветка EXAxisLabelsUnit::Samples
64     Возвращает ESampledSequenceDisplayUnit::Samples
65   Ветка EXAxisLabelsUnit::Seconds
66     Возвращает ESampledSequenceDisplayUnit::Seconds
```

<a id="sym-596039"></a>

## SAudioOscilloscopePanelWidget::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 71 · function

```
void SAudioOscilloscopePanelWidget::Construct(const FArguments & InArgs,const FFixedSampledSequenceView & InData,const int32 InNumChannels)
```

AST · строки 71–85

```
73 Записывает в SequenceRulerDisplayUnit значение InArgs._SequenceRulerDisplayUnit
74 Записывает в ValueGridOverlayDisplayUnit значение InArgs._YAxisLabelsUnit.Get()
75 Записывает в ValueGridMaxDivisionParameter значение InArgs._ValueGridMaxDivisionParameter
76 Записывает в bHideSequenceRuler значение InArgs._HideSequenceRuler.Get()
77 Записывает в bHideSequenceGrid значение InArgs._HideSequenceGrid.Get()
78 Записывает в bHideValueGrid значение InArgs._HideValueGrid.Get()
79 Записывает в bHideTriggerThresholdLine значение InArgs._HideTriggerThresholdLine.Get()
81 Вызывает check(InArgs._PanelStyle)
82 Записывает в PanelStyle значение InArgs._PanelStyle
84 Вызывает BuildWidget(InData, InNumChannels, InArgs._PanelLayoutType)
```

<a id="sym-596040"></a>

## SAudioOscilloscopePanelWidget::BuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 87 · function

```
void SAudioOscilloscopePanelWidget::BuildWidget(const FFixedSampledSequenceView & InData,const int32 InNumChannels,const EAudioPanelLayoutType InPanelLayoutType)
```

AST · строки 87–108

```
89 Записывает в NumChannels значение InNumChannels
90 Записывает в PanelLayoutType значение InPanelLayoutType
92 Записывает в DataView значение InData
94 Вызывает CreateGridData(PanelStyle->TimeRulerStyle)
96 Вызывает CreateSequenceRuler(SequenceGridData.ToSharedRef(), PanelStyle->TimeRulerStyle)
97 Вызывает CreateBackground(PanelStyle->WaveViewerStyle)
98 Вызывает CreateValueGridOverlay(ValueGridMaxDivisionParameter, SampledSequenceValueGridOverlay::EGridDivideMode::MidSplit, ValueGridOverlayDisplayUnit, PanelStyle->ValueGridStyle)
99 Вызывает CreateSequenceViewer(SequenceGridData.ToSharedRef(), DataView, PanelStyle->WaveViewerStyle)
100 Вызывает CreateTriggerThresholdLine(PanelStyle->TriggerThresholdLineStyle)
102 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
104   Вызывает CreateOscilloscopeControls()
107 Вызывает CreateLayout()
```

<a id="sym-596041"></a>

## SAudioOscilloscopePanelWidget::CreateLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 110 · function

```
void SAudioOscilloscopePanelWidget::CreateLayout()
```

AST · строки 110–307

```
113 Объявляет — auto CreateOscilloscopeViewContainer = [this]() { TSharedRef<SOverlay> OscilloscopeViewOverlays = SNew(SOverlay); OscilloscopeViewOverlays->AddSlot() [ BackgroundBorder.ToSharedRef() ]; if (!bHideValueGrid) { OscilloscopeViewOverlays->AddSlot() [ ValueGridOverlay.ToSharedRef() ]; } OscilloscopeViewOverlays->AddSlot() [ SequenceViewer.ToSharedRef() ]; OscilloscopeViewOverlays->AddSlot() [ TriggerThresholdLineWidget.ToSharedRef() ]; TSharedPtr<SVerticalBox> OscilloscopeViewContainer = SNew(SVerticalBox); if (!bHideSequenceRuler) { OscilloscopeViewContainer->AddSlot().AutoHeight() [ SequenceRuler.ToSharedRef() ]; } OscilloscopeViewContainer->AddSlot() [ OscilloscopeViewOverlays ]; OscilloscopeViewContainer->SetClipping(EWidgetClipping::ClipToBounds); return OscilloscopeViewContainer; };
160 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
163   Объявляет — auto CreateOscilloscopeControlsContainer = [this]() { TSharedPtr<SVerticalBox> OscilloscopeControlsContainer = SNew(SVerticalBox); // Channel Combobox OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.3f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_Channel_Display_Label", "Channel")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.4f) .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ ChannelCombobox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(0.3f) [ SNew(SVerticalBox) ] ]; // Trigger Mode Combobox OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.3f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TriggerMode_Display_Label", "Trigger Mode")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.4f) .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ TriggerModeCombobox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(0.3f) [ SNew(SVerticalBox) ] ]; // Trigger Threshold knob OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TriggerThreshold_Display_Label", "Trigger Threshold")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ TriggerThresholdKnob.ToSharedRef() ] ]; // Time Window Knob OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TimeWindow_Display_Label", "Time Window")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ TimeWindowKnob.ToSharedRef() ] ]; // Analysis Period Knob OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_AnalysisPeriod_Display_Label", "Analysis Period")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ AnalysisPeriodKnob.ToSharedRef() ] ]; return OscilloscopeControlsContainer; };
283   Записывает в OscilloscopeViewProportion значение 0.9f
285   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(OscilloscopeViewProportion) [ CreateOscilloscopeViewContainer().ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f - OscilloscopeViewProportion) [ CreateOscilloscopeControlsContainer().ToSharedRef() ] ]
300 Иначе
302   Операция — ChildSlot [ CreateOscilloscopeViewContainer().ToSharedRef() ]
```

<a id="sym-596042"></a>

## SAudioOscilloscopePanelWidget::CreateLayout::__anona98337dc0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 114 · function

```
SAudioOscilloscopePanelWidget::CreateLayout::__anona98337dc0302()
```

Лямбда AST · строки 114–158

```
113 Захват лямбды — [this]
115 Объявляет — TSharedRef<SOverlay> OscilloscopeViewOverlays = SNew(SOverlay);
117 Операция — OscilloscopeViewOverlays->AddSlot() [ BackgroundBorder.ToSharedRef() ]
122 Если (!bHideValueGrid)
124   Операция — OscilloscopeViewOverlays->AddSlot() [ ValueGridOverlay.ToSharedRef() ]
130 Операция — OscilloscopeViewOverlays->AddSlot() [ SequenceViewer.ToSharedRef() ]
135 Операция — OscilloscopeViewOverlays->AddSlot() [ TriggerThresholdLineWidget.ToSharedRef() ]
140 Объявляет — TSharedPtr<SVerticalBox> OscilloscopeViewContainer = SNew(SVerticalBox);
142 Если (!bHideSequenceRuler)
144   Операция — OscilloscopeViewContainer->AddSlot().AutoHeight() [ SequenceRuler.ToSharedRef() ]
150 Операция — OscilloscopeViewContainer->AddSlot() [ OscilloscopeViewOverlays ]
155 Вызывает OscilloscopeViewContainer->SetClipping(EWidgetClipping::ClipToBounds)
157 Возвращает OscilloscopeViewContainer
```

<a id="sym-596043"></a>

## SAudioOscilloscopePanelWidget::CreateLayout::__anona98337dc0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 164 · function

```
SAudioOscilloscopePanelWidget::CreateLayout::__anona98337dc0402()
```

Лямбда AST · строки 164–281

```
163 Захват лямбды — [this]
165 Объявляет — TSharedPtr<SVerticalBox> OscilloscopeControlsContainer = SNew(SVerticalBox);
168 Операция — OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.3f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_Channel_Display_Label", "Channel")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.4f) .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ ChannelCombobox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(0.3f) [ SNew(SVerticalBox) ] ]
195 Операция — OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.3f) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TriggerMode_Display_Label", "Trigger Mode")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.4f) .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ TriggerModeCombobox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(0.3f) [ SNew(SVerticalBox) ] ]
221 Операция — OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TriggerThreshold_Display_Label", "Trigger Threshold")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ TriggerThresholdKnob.ToSharedRef() ] ]
241 Операция — OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_TimeWindow_Display_Label", "Time Window")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ TimeWindowKnob.ToSharedRef() ] ]
261 Операция — OscilloscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Oscilloscope_AnalysisPeriod_Display_Label", "Analysis Period")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ AnalysisPeriodKnob.ToSharedRef() ] ]
280 Возвращает OscilloscopeControlsContainer
```

<a id="sym-596044"></a>

## SAudioOscilloscopePanelWidget::CreateGridData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 309 · function

```
void SAudioOscilloscopePanelWidget::CreateGridData(const FFixedSampleSequenceRulerStyle & RulerStyle)
```

AST · строки 309–314

```
312 Объявляет — const uint32 TotalFrames = FMath::Max(DataView.SampleData.Num() / DataView.NumDimensions, 2U);
313 Записывает в SequenceGridData значение MakeShared<FFixedSampledSequenceGridData>(TotalFrames, DataView.SampleRate, RulerStyle.TicksTextFont, RulerStyle.DesiredWidth)
```

<a id="sym-596045"></a>

## SAudioOscilloscopePanelWidget::CreateSequenceRuler

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 316 · function

```
void SAudioOscilloscopePanelWidget::CreateSequenceRuler(TSharedRef<FFixedSampledSequenceGridData> InGridData,const FFixedSampleSequenceRulerStyle & RulerStyle)
```

AST · строки 316–325

```
318 Записывает в SequenceRuler значение SNew(SFixedSampledSequenceRuler, InGridData) .DisplayUnit(AudioOscilloscopePanelWidgetPrivate::ConvertEXAxisLabelsUnitToESampledSequenceDisplayUnit(SequenceRulerDisplayUnit)) .Style(&RulerStyle) .DisplayPlayhead(false) .Clipping(EWidgetClipping::ClipToBounds)
324 Вызывает SequenceGridData->OnGridMetricsUpdated.AddSP(SequenceRuler.ToSharedRef(), &SFixedSampledSequenceRuler::UpdateGridMetrics)
```

<a id="sym-596046"></a>

## SAudioOscilloscopePanelWidget::CreateBackground

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 327 · function

```
void SAudioOscilloscopePanelWidget::CreateBackground(const FSampledSequenceViewerStyle & ViewerStyle)
```

AST · строки 327–332

```
329 Записывает в BackgroundBorder значение SNew(SBorder) .BorderImage(&ViewerStyle.BackgroundBrush) .BorderBackgroundColor(ViewerStyle.SequenceBackgroundColor)
```

<a id="sym-596047"></a>

## SAudioOscilloscopePanelWidget::CreateValueGridOverlay

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 334 · function

```
void SAudioOscilloscopePanelWidget::CreateValueGridOverlay(const uint32 MaxDivisionParameter,const SampledSequenceValueGridOverlay::EGridDivideMode DivideMode,const EYAxisLabelsUnit InValueGridOverlayDisplayUnit,const FSampledSequenceValueGridOverlayStyle & ValueGridStyle)
```

AST · строки 334–347

```
339 Записывает в ValueGridOverlay значение SNew(SSampledSequenceValueGridOverlay) .MaxDivisionParameter(MaxDivisionParameter) .DivideMode(DivideMode) .ValueGridLabelGenerator(AudioOscilloscopePanelWidgetPrivate::GetValueGridOverlayLabelGenerator(InValueGridOverlayDisplayUnit)) .HideLabels(false) .Style(&ValueGridStyle) .SequenceDrawingParams(DrawingParams) .NumDimensions(DataView.NumDimensions)
```

<a id="sym-596048"></a>

## SAudioOscilloscopePanelWidget::CreateSequenceViewer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 349 · function

```
void SAudioOscilloscopePanelWidget::CreateSequenceViewer(TSharedRef<FFixedSampledSequenceGridData> InGridData,const FFixedSampledSequenceView & InData,const FSampledSequenceViewerStyle & ViewerStyle)
```

AST · строки 349–358

```
351 Записывает в SequenceViewer значение SNew(SFixedSampledSequenceViewer, InData.SampleData, InData.NumDimensions, InGridData) .Style(&ViewerStyle) .SequenceDrawingParams(DrawingParams) .HideBackground(true) .HideGrid(bHideSequenceGrid)
357 Вызывает SequenceGridData->OnGridMetricsUpdated.AddSP(SequenceViewer.ToSharedRef(), &SFixedSampledSequenceViewer::UpdateGridMetrics)
```

<a id="sym-596049"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdLine

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 360 · function

```
void SAudioOscilloscopePanelWidget::CreateTriggerThresholdLine(const FTriggerThresholdLineStyle & TriggerThresholdLineStyle)
```

AST · строки 360–366

```
362 Записывает в TriggerThresholdLineWidget значение SNew(STriggerThresholdLineWidget) .Style(&TriggerThresholdLineStyle) .Visibility(bHideTriggerThresholdLine ? EVisibility::Hidden : EVisibility::Visible) .SequenceDrawingParams(DrawingParams)
```

<a id="sym-596050"></a>

## SAudioOscilloscopePanelWidget::CreateChannelCombobox

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 368 · function

```
void SAudioOscilloscopePanelWidget::CreateChannelCombobox()
```

AST · строки 368–410

```
370 Объявляет — auto OnGenerateChannelCombobox = [this](TSharedPtr<FString> InChannel) { return SNew(STextBlock).Text(FText::FromString(*InChannel)); };
375 Объявляет — auto OnChannelSelectionChanged = [this](TSharedPtr<FString> InChannel, ESelectInfo::Type InSelectInfo) { if (!InChannel.IsValid()) { UE_LOGF(LogAudioWidgets, Verbose, "Oscilloscope channel selection changed but the TSharedPtr that carries the channel number FString is null."); return; } SelectedChannelPtr = InChannel; ChannelCombobox->SetSelectedItem(SelectedChannelPtr); OnSelectedChannelChanged.Broadcast(FCString::Atoi(**InChannel.Get())); };
389 Объявляет — auto GetSelectedChannel = [this]() { return SelectedChannelPtr.IsValid() ? FText::FromString(*SelectedChannelPtr) : FText::GetEmpty(); };
394 Вызывает ChannelComboboxOptionsSource.Empty()
395 Цикл — for (uint32 Index = 0; Index < NumChannels; ++Index)
397   Вызывает ChannelComboboxOptionsSource.Add(MakeShareable(new FString(FString::FromInt(Index + 1))))
400 Записывает в SelectedChannelPtr значение ChannelComboboxOptionsSource[0]
402 Записывает в ChannelCombobox значение SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&ChannelComboboxOptionsSource) .OnGenerateWidget_Lambda(OnGenerateChannelCombobox) .OnSelectionChanged_Lambda(OnChannelSelectionChanged) .InitiallySelectedItem(SelectedChannelPtr) [ SNew(STextBlock).Text_Lambda(GetSelectedChannel) ]
```

<a id="sym-596051"></a>

## SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 371 · function

```
SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0502(TSharedPtr<FString> InChannel)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Возвращает SNew(STextBlock).Text(FText::FromString(*InChannel))
```

<a id="sym-596052"></a>

## SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 376 · function

```
SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0602(TSharedPtr<FString> InChannel, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 376–387

```
375 Захват лямбды — [this]
377 Если (!InChannel.IsValid())
379   Вызывает UE_LOGF(LogAudioWidgets, Verbose, "Oscilloscope channel selection changed but the TSharedPtr that carries the channel number FString is null.")
380   Завершает вызов без значения
383 Записывает в SelectedChannelPtr значение InChannel
384 Вызывает ChannelCombobox->SetSelectedItem(SelectedChannelPtr)
386 Вызывает OnSelectedChannelChanged.Broadcast(FCString::Atoi(**InChannel.Get()))
```

<a id="sym-596053"></a>

## SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 390 · function

```
SAudioOscilloscopePanelWidget::CreateChannelCombobox::__anona98337dc0702()
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Возвращает SelectedChannelPtr.IsValid() ? FText::FromString(*SelectedChannelPtr) : FText::GetEmpty()
```

<a id="sym-596054"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 412 · function

```
void SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox()
```

AST · строки 412–461

```
414 Объявляет — auto OnGenerateTriggerModeCombobox = [this](TSharedPtr<EAudioOscilloscopeTriggerMode> InTriggerMode) { const FString InTriggerModeEnumStr = StaticEnum<EAudioOscilloscopeTriggerMode>()->GetNameStringByValue(static_cast<uint8>(*InTriggerMode)); return SNew(STextBlock).Text(FText::FromString(*InTriggerModeEnumStr)); };
421 Объявляет — auto OnTriggerModeSelectionChanged = [this](TSharedPtr<EAudioOscilloscopeTriggerMode> InTriggerMode, ESelectInfo::Type InSelectInfo) { if (!InTriggerMode.IsValid()) { UE_LOGF(LogAudioWidgets, Verbose, "Oscilloscope trigger mode selection changed but the TSharedPtr that carries the trigger mode is null."); return; } SelectedTriggerModePtr = InTriggerMode; TriggerModeCombobox->SetSelectedItem(SelectedTriggerModePtr); const EVisibility VisibilityMode = (*SelectedTriggerModePtr.Get() != EAudioOscilloscopeTriggerMode::None) ? EVisibility::Visible : EVisibility::Hidden; TriggerThresholdLineWidget->SetVisibility(VisibilityMode); OnTriggerModeChanged.Broadcast(*InTriggerMode.Get()); };
438 Объявляет — auto GetSelectedTriggerMode = [this]() { const FString SelectedTriggerModeEnumStr = StaticEnum<EAudioOscilloscopeTriggerMode>()->GetNameStringByValue(static_cast<uint8>(*SelectedTriggerModePtr)); return SelectedTriggerModePtr.IsValid() ? FText::FromString(*SelectedTriggerModeEnumStr) : FText::GetEmpty(); };
445 Вызывает TriggerModeComboboxOptionsSource.Empty()
446 Цикл — for (int64 Index = 0; Index < StaticEnum<EAudioOscilloscopeTriggerMode>()->GetMaxEnumValue(); ++Index)
448   Вызывает TriggerModeComboboxOptionsSource.Add(MakeShareable(new EAudioOscilloscopeTriggerMode(static_cast<EAudioOscilloscopeTriggerMode>(Index))))
451 Записывает в SelectedTriggerModePtr значение TriggerModeComboboxOptionsSource[0]
453 Записывает в TriggerModeCombobox значение SNew(SComboBox<TSharedPtr<EAudioOscilloscopeTriggerMode>>) .OptionsSource(&TriggerModeComboboxOptionsSource) .OnGenerateWidget_Lambda(OnGenerateTriggerModeCombobox) .OnSelectionChanged_Lambda(OnTriggerModeSelectionChanged) .InitiallySelectedItem(SelectedTriggerModePtr) [ SNew(STextBlock).Text_Lambda(GetSelectedTriggerMode) ]
```

<a id="sym-596055"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 415 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0802(TSharedPtr<EAudioOscilloscopeTriggerMode> InTriggerMode)
```

Лямбда AST · строки 415–419

```
414 Захват лямбды — [this]
416 Объявляет — const FString InTriggerModeEnumStr = StaticEnum<EAudioOscilloscopeTriggerMode>()->GetNameStringByValue(static_cast<uint8>(*InTriggerMode));
418 Возвращает SNew(STextBlock).Text(FText::FromString(*InTriggerModeEnumStr))
```

<a id="sym-596056"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 422 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0902(TSharedPtr<EAudioOscilloscopeTriggerMode> InTriggerMode, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 422–436

```
421 Захват лямбды — [this]
423 Если (!InTriggerMode.IsValid())
425   Вызывает UE_LOGF(LogAudioWidgets, Verbose, "Oscilloscope trigger mode selection changed but the TSharedPtr that carries the trigger mode is null.")
426   Завершает вызов без значения
429 Записывает в SelectedTriggerModePtr значение InTriggerMode
430 Вызывает TriggerModeCombobox->SetSelectedItem(SelectedTriggerModePtr)
432 Объявляет — const EVisibility VisibilityMode = (*SelectedTriggerModePtr.Get() != EAudioOscilloscopeTriggerMode::None) ? EVisibility::Visible : EVisibility::Hidden;
433 Вызывает TriggerThresholdLineWidget->SetVisibility(VisibilityMode)
435 Вызывает OnTriggerModeChanged.Broadcast(*InTriggerMode.Get())
```

<a id="sym-596057"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 439 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerModeCombobox::__anona98337dc0a02()
```

Лямбда AST · строки 439–443

```
438 Захват лямбды — [this]
440 Объявляет — const FString SelectedTriggerModeEnumStr = StaticEnum<EAudioOscilloscopeTriggerMode>()->GetNameStringByValue(static_cast<uint8>(*SelectedTriggerModePtr));
442 Возвращает SelectedTriggerModePtr.IsValid() ? FText::FromString(*SelectedTriggerModeEnumStr) : FText::GetEmpty()
```

<a id="sym-596058"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 463 · function

```
void SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob()
```

AST · строки 463–535

```
465 Объявляет — auto OnValueChangedLambda = [this](float Value) { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TriggerThreshold_Knob_Changed_Msg", "Set oscilloscope Trigger Threshold value.")); } #endif bIsInputWidgetTransacting = true; } if (const float TriggerThresholdKnobValue = TriggerThresholdKnob->GetOutputValue(Value); TriggerThresholdKnobValue != TriggerThresholdValue) { TriggerThresholdValue = TriggerThresholdKnobValue; TriggerThresholdLineWidget->SetTriggerThreshold(TriggerThresholdValue); } };
487 Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this]() { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TriggerThreshold_Knob_CaptureBegin_Msg", "Set oscilloscope Trigger Threshold value.")); } #endif bIsInputWidgetTransacting = true; } };
501 Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this]() { if (bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->EndTransaction(); } #endif bIsInputWidgetTransacting = false; OnTriggerThresholdChanged.Broadcast(TriggerThresholdValue); } else { UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction."); } };
521 Объявляет — auto OnRadialSliderEnabledLambda = [this]() { return SelectedTriggerModePtr.IsValid() ? *SelectedTriggerModePtr.Get() != EAudioOscilloscopeTriggerMode::None : false; };
526 Записывает в TriggerThresholdKnob значение SNew(SAudioRadialSlider) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda) .OnValueChanged_Lambda(OnValueChangedLambda) .SliderValue(0.5f) .IsEnabled_Lambda(OnRadialSliderEnabledLambda)
533 Вызывает TriggerThresholdKnob->SetShowUnitsText(false)
534 Вызывает TriggerThresholdKnob->SetOutputRange(TriggerThresholdKnobOutputRange)
```

<a id="sym-596059"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 466 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0b02(float Value)
```

Лямбда AST · строки 466–485

```
465 Захват лямбды — [this]
467 Если (!bIsInputWidgetTransacting)
469   Ветка препроцессора — #if WITH_EDITOR
470     Если (GEditor)
472       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TriggerThreshold_Knob_Changed_Msg", "Set oscilloscope Trigger Threshold value."))
475   Записывает в bIsInputWidgetTransacting значение true
478 Если (const float TriggerThresholdKnobValue = TriggerThresholdKnob->GetOutputValue(Value); TriggerThresholdKnobValue != TriggerThresholdValue)
481   Записывает в TriggerThresholdValue значение TriggerThresholdKnobValue
483   Вызывает TriggerThresholdLineWidget->SetTriggerThreshold(TriggerThresholdValue)
```

<a id="sym-596060"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 488 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0c02()
```

Лямбда AST · строки 488–499

```
487 Захват лямбды — [this]
489 Если (!bIsInputWidgetTransacting)
491   Ветка препроцессора — #if WITH_EDITOR
492     Если (GEditor)
494       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TriggerThreshold_Knob_CaptureBegin_Msg", "Set oscilloscope Trigger Threshold value."))
497   Записывает в bIsInputWidgetTransacting значение true
```

<a id="sym-596061"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 502 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0d02()
```

Лямбда AST · строки 502–519

```
501 Захват лямбды — [this]
503 Если (bIsInputWidgetTransacting)
505   Ветка препроцессора — #if WITH_EDITOR
506     Если (GEditor)
508       Вызывает GEditor->EndTransaction()
511   Записывает в bIsInputWidgetTransacting значение false
513   Вызывает OnTriggerThresholdChanged.Broadcast(TriggerThresholdValue)
515 Иначе
517   Вызывает UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction.")
```

<a id="sym-596062"></a>

## SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 522 · function

```
SAudioOscilloscopePanelWidget::CreateTriggerThresholdKnob::__anona98337dc0e02()
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [this]
523 Возвращает SelectedTriggerModePtr.IsValid() ? *SelectedTriggerModePtr.Get() != EAudioOscilloscopeTriggerMode::None : false
```

<a id="sym-596063"></a>

## SAudioOscilloscopePanelWidget::CreateTimeWindowKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 537 · function

```
void SAudioOscilloscopePanelWidget::CreateTimeWindowKnob()
```

AST · строки 537–601

```
539 Объявляет — auto OnValueChangedLambda = [this](float Value) { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TimeWindow_Knob_Changed_Msg", "Set oscilloscope Time Window value.")); } #endif bIsInputWidgetTransacting = true; } if (const float TimeWindowKnobValue = TimeWindowKnob->GetOutputValue(Value); TimeWindowKnobValue != TimeWindowValue) { TimeWindowValue = TimeWindowKnobValue; OnTimeWindowValueChanged.Broadcast(TimeWindowValue); } };
561 Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this]() { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TimeWindow_Knob_CaptureBegin_Msg", "Set oscilloscope Time Window value.")); } #endif bIsInputWidgetTransacting = true; } };
575 Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this]() { if (bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->EndTransaction(); } #endif bIsInputWidgetTransacting = false; } else { UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction."); } };
593 Записывает в TimeWindowKnob значение SNew(SAudioRadialSlider) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
597 Вызывает TimeWindowKnob->SetOutputRange(TimeWindowKnobOutputRange)
598 Вызывает TimeWindowKnob->SetUnitsText(FText::FromString("ms"))
600 Вызывает TimeWindowKnob->OnValueChanged.BindLambda(OnValueChangedLambda)
```

<a id="sym-596064"></a>

## SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc0f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 540 · function

```
SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc0f02(float Value)
```

Лямбда AST · строки 540–559

```
539 Захват лямбды — [this]
541 Если (!bIsInputWidgetTransacting)
543   Ветка препроцессора — #if WITH_EDITOR
544     Если (GEditor)
546       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TimeWindow_Knob_Changed_Msg", "Set oscilloscope Time Window value."))
549   Записывает в bIsInputWidgetTransacting значение true
552 Если (const float TimeWindowKnobValue = TimeWindowKnob->GetOutputValue(Value); TimeWindowKnobValue != TimeWindowValue)
555   Записывает в TimeWindowValue значение TimeWindowKnobValue
557   Вызывает OnTimeWindowValueChanged.Broadcast(TimeWindowValue)
```

<a id="sym-596065"></a>

## SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc1002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 562 · function

```
SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc1002()
```

Лямбда AST · строки 562–573

```
561 Захват лямбды — [this]
563 Если (!bIsInputWidgetTransacting)
565   Ветка препроцессора — #if WITH_EDITOR
566     Если (GEditor)
568       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_TimeWindow_Knob_CaptureBegin_Msg", "Set oscilloscope Time Window value."))
571   Записывает в bIsInputWidgetTransacting значение true
```

<a id="sym-596066"></a>

## SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc1102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 576 · function

```
SAudioOscilloscopePanelWidget::CreateTimeWindowKnob::__anona98337dc1102()
```

Лямбда AST · строки 576–591

```
575 Захват лямбды — [this]
577 Если (bIsInputWidgetTransacting)
579   Ветка препроцессора — #if WITH_EDITOR
580     Если (GEditor)
582       Вызывает GEditor->EndTransaction()
585   Записывает в bIsInputWidgetTransacting значение false
587 Иначе
589   Вызывает UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction.")
```

<a id="sym-596067"></a>

## SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 603 · function

```
void SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob()
```

AST · строки 603–667

```
605 Объявляет — auto OnValueChangedLambda = [this](float Value) { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_AnalysisPeriod_Knob_Changed_Msg", "Set oscilloscope Analysis Period value.")); } #endif bIsInputWidgetTransacting = true; } if (const float AnalysisPeriodKnobValue = AnalysisPeriodKnob->GetOutputValue(Value); AnalysisPeriodKnobValue != AnalysisPeriodValue) { AnalysisPeriodValue = AnalysisPeriodKnobValue; OnAnalysisPeriodChanged.Broadcast(AnalysisPeriodValue); } };
627 Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this]() { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Oscilloscope_AnalysisPeriod_Knob_CaptureBegin_Msg", "Set oscilloscope Analysis Period value.")); } #endif bIsInputWidgetTransacting = true; } };
641 Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this]() { if (bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->EndTransaction(); } #endif bIsInputWidgetTransacting = false; } else { UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction."); } };
659 Записывает в AnalysisPeriodKnob значение SNew(SAudioRadialSlider) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
663 Вызывает AnalysisPeriodKnob->SetOutputRange(AnalysisPeriodKnobOutputRange)
664 Вызывает AnalysisPeriodKnob->SetUnitsText(FText::FromString("ms"))
666 Вызывает AnalysisPeriodKnob->OnValueChanged.BindLambda(OnValueChangedLambda)
```

<a id="sym-596068"></a>

## SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 606 · function

```
SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1202(float Value)
```

Лямбда AST · строки 606–625

```
605 Захват лямбды — [this]
607 Если (!bIsInputWidgetTransacting)
609   Ветка препроцессора — #if WITH_EDITOR
610     Если (GEditor)
612       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_AnalysisPeriod_Knob_Changed_Msg", "Set oscilloscope Analysis Period value."))
615   Записывает в bIsInputWidgetTransacting значение true
618 Если (const float AnalysisPeriodKnobValue = AnalysisPeriodKnob->GetOutputValue(Value); AnalysisPeriodKnobValue != AnalysisPeriodValue)
621   Записывает в AnalysisPeriodValue значение AnalysisPeriodKnobValue
623   Вызывает OnAnalysisPeriodChanged.Broadcast(AnalysisPeriodValue)
```

<a id="sym-596069"></a>

## SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 628 · function

```
SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1302()
```

Лямбда AST · строки 628–639

```
627 Захват лямбды — [this]
629 Если (!bIsInputWidgetTransacting)
631   Ветка препроцессора — #if WITH_EDITOR
632     Если (GEditor)
634       Вызывает GEditor->BeginTransaction(LOCTEXT("Oscilloscope_AnalysisPeriod_Knob_CaptureBegin_Msg", "Set oscilloscope Analysis Period value."))
637   Записывает в bIsInputWidgetTransacting значение true
```

<a id="sym-596070"></a>

## SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 642 · function

```
SAudioOscilloscopePanelWidget::CreateAnalysisPeriodKnob::__anona98337dc1402()
```

Лямбда AST · строки 642–657

```
641 Захват лямбды — [this]
643 Если (bIsInputWidgetTransacting)
645   Ветка препроцессора — #if WITH_EDITOR
646     Если (GEditor)
648       Вызывает GEditor->EndTransaction()
651   Записывает в bIsInputWidgetTransacting значение false
653 Иначе
655   Вызывает UE_LOGF(LogAudioWidgets, Warning, "Unmatched oscilloscope widget transaction.")
```

<a id="sym-596071"></a>

## SAudioOscilloscopePanelWidget::CreateOscilloscopeControls

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 669 · function

```
void SAudioOscilloscopePanelWidget::CreateOscilloscopeControls()
```

AST · строки 669–676

```
671 Вызывает CreateChannelCombobox()
672 Вызывает CreateTriggerModeCombobox()
673 Вызывает CreateTriggerThresholdKnob()
674 Вызывает CreateTimeWindowKnob()
675 Вызывает CreateAnalysisPeriodKnob()
```

<a id="sym-596072"></a>

## SAudioOscilloscopePanelWidget::SetSequenceRulerDisplayUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 678 · function

```
void SAudioOscilloscopePanelWidget::SetSequenceRulerDisplayUnit(const EXAxisLabelsUnit InDisplayUnit)
```

AST · строки 678–682

```
680 Записывает в SequenceRulerDisplayUnit значение InDisplayUnit
681 Вызывает SequenceRuler->UpdateDisplayUnit(AudioOscilloscopePanelWidgetPrivate::ConvertEXAxisLabelsUnitToESampledSequenceDisplayUnit(SequenceRulerDisplayUnit))
```

<a id="sym-596073"></a>

## SAudioOscilloscopePanelWidget::SetXAxisGridVisibility

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 684 · function

```
void SAudioOscilloscopePanelWidget::SetXAxisGridVisibility(const bool InbIsVisible)
```

Передаёт управление SequenceViewer->SetHideGrid с аргументами !InbIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает SequenceViewer->SetHideGrid(!InbIsVisible)
```

<a id="sym-596074"></a>

## SAudioOscilloscopePanelWidget::SetValueGridOverlayDisplayUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 689 · function

```
void SAudioOscilloscopePanelWidget::SetValueGridOverlayDisplayUnit(const EYAxisLabelsUnit InDisplayUnit)
```

AST · строки 689–693

```
691 Записывает в ValueGridOverlayDisplayUnit значение InDisplayUnit
692 Вызывает ValueGridOverlay->SetLabelGenerator(AudioOscilloscopePanelWidgetPrivate::GetValueGridOverlayLabelGenerator(InDisplayUnit))
```

<a id="sym-596075"></a>

## SAudioOscilloscopePanelWidget::SetYAxisGridVisibility

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 695 · function

```
void SAudioOscilloscopePanelWidget::SetYAxisGridVisibility(const bool InbIsVisible)
```

Передаёт управление ValueGridOverlay->SetHideGrid с аргументами !InbIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает ValueGridOverlay->SetHideGrid(!InbIsVisible)
```

<a id="sym-596076"></a>

## SAudioOscilloscopePanelWidget::SetYAxisLabelsVisibility

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 700 · function

```
void SAudioOscilloscopePanelWidget::SetYAxisLabelsVisibility(const bool InbIsVisible)
```

Передаёт управление ValueGridOverlay->SetHideLabels с аргументами !InbIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает ValueGridOverlay->SetHideLabels(!InbIsVisible)
```

<a id="sym-596077"></a>

## SAudioOscilloscopePanelWidget::SetMaxTimeWindowMs

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 705 · function

```
void SAudioOscilloscopePanelWidget::SetMaxTimeWindowMs(const float InMaxTimeWindowMs)
```

AST · строки 705–713

```
707 Записывает в TimeWindowKnobOutputRange.Y значение InMaxTimeWindowMs
709 Если (TimeWindowKnob.IsValid())
711   Вызывает TimeWindowKnob->SetOutputRange(TimeWindowKnobOutputRange)
```

<a id="sym-596078"></a>

## SAudioOscilloscopePanelWidget::SetChannelToAnalyze

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 715 · function

```
void SAudioOscilloscopePanelWidget::SetChannelToAnalyze(const int32 InChannelToAnalyze)
```

AST · строки 715–721

```
717 Если (ChannelCombobox.IsValid())
719   Вызывает ChannelCombobox->SetSelectedItem(MakeShareable(new FString(FString::FromInt(InChannelToAnalyze))))
```

<a id="sym-596079"></a>

## SAudioOscilloscopePanelWidget::SetTriggerMode

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 723 · function

```
void SAudioOscilloscopePanelWidget::SetTriggerMode(const EAudioOscilloscopeTriggerMode InTriggerMode)
```

AST · строки 723–731

```
725 Вызывает TriggerThresholdLineWidget->SetVisibility(InTriggerMode != EAudioOscilloscopeTriggerMode::None ? EVisibility::Visible : EVisibility::Hidden)
727 Если (TriggerModeCombobox.IsValid())
729   Вызывает TriggerModeCombobox->SetSelectedItem(MakeShareable(new EAudioOscilloscopeTriggerMode(InTriggerMode)))
```

<a id="sym-596080"></a>

## SAudioOscilloscopePanelWidget::SetTriggerThreshold

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 733 · function

```
void SAudioOscilloscopePanelWidget::SetTriggerThreshold(const float InTriggerThreshold)
```

AST · строки 733–741

```
735 Вызывает TriggerThresholdLineWidget->SetTriggerThreshold(InTriggerThreshold)
737 Если (TriggerThresholdKnob.IsValid())
739   Вызывает TriggerThresholdKnob->SetSliderValue(FMath::GetMappedRangeValueUnclamped(TriggerThresholdKnobOutputRange, { 0.0, 1.0 }, InTriggerThreshold))
```

<a id="sym-596081"></a>

## SAudioOscilloscopePanelWidget::SetTimeWindow

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 743 · function

```
void SAudioOscilloscopePanelWidget::SetTimeWindow(const float InTimeWindow)
```

AST · строки 743–749

```
745 Если (TimeWindowKnob.IsValid())
747   Вызывает TimeWindowKnob->SetSliderValue(FMath::GetMappedRangeValueUnclamped(TimeWindowKnobOutputRange, { 0.0, 1.0 }, InTimeWindow))
```

<a id="sym-596082"></a>

## SAudioOscilloscopePanelWidget::SetAnalysisPeriod

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 751 · function

```
void SAudioOscilloscopePanelWidget::SetAnalysisPeriod(const float InAnalysisPeriod)
```

AST · строки 751–757

```
753 Если (AnalysisPeriodKnob.IsValid())
755   Вызывает AnalysisPeriodKnob->SetSliderValue(FMath::GetMappedRangeValueUnclamped(AnalysisPeriodKnobOutputRange, { 0.0, 1.0 }, InAnalysisPeriod))
```

<a id="sym-596083"></a>

## SAudioOscilloscopePanelWidget::UpdateSequenceRulerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 759 · function

```
void SAudioOscilloscopePanelWidget::UpdateSequenceRulerStyle(const FFixedSampleSequenceRulerStyle UpdatedStyle)
```

Передаёт управление SequenceRuler->OnStyleUpdated с аргументами UpdatedStyle. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает SequenceRuler->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596084"></a>

## SAudioOscilloscopePanelWidget::UpdateValueGridOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 764 · function

```
void SAudioOscilloscopePanelWidget::UpdateValueGridOverlayStyle(const FSampledSequenceValueGridOverlayStyle UpdatedStyle)
```

Передаёт управление ValueGridOverlay->OnStyleUpdated с аргументами UpdatedStyle. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает ValueGridOverlay->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596085"></a>

## SAudioOscilloscopePanelWidget::UpdateSequenceViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 769 · function

```
void SAudioOscilloscopePanelWidget::UpdateSequenceViewerStyle(const FSampledSequenceViewerStyle UpdatedStyle)
```

AST · строки 769–773

```
771 Вызывает SequenceViewer->OnStyleUpdated(UpdatedStyle)
772 Вызывает BackgroundBorder->SetBorderBackgroundColor(UpdatedStyle.SequenceBackgroundColor)
```

<a id="sym-596086"></a>

## SAudioOscilloscopePanelWidget::UpdateTriggerThresholdStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 775 · function

```
void SAudioOscilloscopePanelWidget::UpdateTriggerThresholdStyle(const FTriggerThresholdLineStyle UpdatedStyle)
```

Передаёт управление TriggerThresholdLineWidget->OnStyleUpdated с аргументами UpdatedStyle. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает TriggerThresholdLineWidget->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596087"></a>

## SAudioOscilloscopePanelWidget::Tick

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 780 · function

```
void SAudioOscilloscopePanelWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 780–789

```
782 Объявляет — const float PaintedWidth = AllottedGeometry.GetLocalSize().X;
784 Если (PaintedWidth != CachedPixelWidth)
786   Записывает в CachedPixelWidth значение PaintedWidth
787   Вызывает SequenceGridData->UpdateGridMetrics(PaintedWidth * OscilloscopeViewProportion)
```

<a id="sym-596088"></a>

## SAudioOscilloscopePanelWidget::ReceiveSequenceView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioOscilloscopePanelWidget.cpp, строка 791 · function

```
void SAudioOscilloscopePanelWidget::ReceiveSequenceView(const FFixedSampledSequenceView InData,const uint32 FirstSampleIndex)
```

AST · строки 791–799

```
793 Объявляет — const uint32 FirstRenderedFrame = FirstSampleIndex / InData.NumDimensions;
794 Объявляет — const uint32 NumFrames = InData.SampleData.Num() / InData.NumDimensions;
796 Вызывает SequenceGridData->UpdateDisplayRange(TRange<uint32>(FirstRenderedFrame, FirstRenderedFrame + NumFrames))
798 Вызывает SequenceViewer->UpdateView(InData.SampleData, InData.NumDimensions)
```

<a id="sym-596089"></a>

## SAudioRadialSlider::SAudioRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 16 · function

```
SAudioRadialSlider::SAudioRadialSlider()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-596090"></a>

## SAudioRadialSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 20 · function

```
void SAudioRadialSlider::Construct(const SAudioRadialSlider::FArguments & InArgs)
```

AST · строки 20–85

```
22 Записывает в Style значение InArgs._Style
23 Записывает в OnValueChanged значение InArgs._OnValueChanged
24 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
25 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
26 Записывает в SliderValue значение InArgs._SliderValue
27 Записывает в CenterBackgroundColor значение InArgs._CenterBackgroundColor
28 Записывает в SliderProgressColor значение InArgs._SliderProgressColor
29 Записывает в SliderBarColor значение InArgs._SliderBarColor
30 Записывает в HandStartEndRatio значение InArgs._HandStartEndRatio
31 Записывает в WidgetLayout значение InArgs._WidgetLayout
32 Записывает в DesiredSizeOverride значение InArgs._DesiredSizeOverride
33 Записывает в SliderCurve значение InArgs._SliderCurve
35 Вызывает SliderCurve.GetRichCurve()->AddKey(0.0f, 0.0f)
36 Вызывает SliderCurve.GetRichCurve()->AddKey(1.0f, 1.0f)
39 Объявляет — const ISlateStyle* AudioWidgetsStyle = FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle");
40 Если (AudioWidgetsStyle)
42   Записывает в Style значение &AudioWidgetsStyle->GetWidgetStyle<FAudioRadialSliderStyle>("AudioRadialSlider.Style")
46 Вызывает SAssignNew(Label, SAudioTextBox) .Style(&Style->TextBoxStyle) .OnValueTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { const float OutputValue = FCString::Atof(*Text.ToString()); const float NewSliderValue = GetSliderValueForText(OutputValue); if (!FMath::IsNearlyEqual(NewSliderValue, SliderValue.Get())) { SliderValue.Set(NewSliderValue); RadialSlider->SetValue(NewSliderValue); OnValueChanged.ExecuteIfBound(NewSliderValue); OnMouseCaptureEnd.ExecuteIfBound(); } })
61 Вызывает SAssignNew(RadialSlider, SRadialSlider) .OnValueChanged_Lambda([this](float InSliderValue) { SliderValue.Set(InSliderValue); OnValueChanged.ExecuteIfBound(InSliderValue); const float OutputValue = GetOutputValueForText(InSliderValue); Label->SetValueText(OutputValue); }) .OnMouseCaptureBegin(OnMouseCaptureBegin) .OnMouseCaptureEnd(OnMouseCaptureEnd) .UseVerticalDrag(true) .ShowSliderHand(true) .ShowSliderHandle(false)
74 Вызывает RadialSlider->SetCenterBackgroundColor(CenterBackgroundColor.Get())
75 Вызывает RadialSlider->SetSliderProgressColor(SliderProgressColor.Get())
76 Вызывает RadialSlider->SetSliderBarColor(SliderBarColor.Get())
77 Вызывает RadialSlider->SetSliderRange(SliderCurve)
79 Операция — ChildSlot [ CreateLayoutWidgetSwitcher() ]
84 Вызывает SetOutputRange(OutputRange)
```

<a id="sym-596091"></a>

## SAudioRadialSlider::Construct::__anon02c935290102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 49 · function

```
SAudioRadialSlider::Construct::__anon02c935290102(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — [this]
50 Объявляет — const float OutputValue = FCString::Atof(*Text.ToString());
51 Объявляет — const float NewSliderValue = GetSliderValueForText(OutputValue);
52 Если (!FMath::IsNearlyEqual(NewSliderValue, SliderValue.Get()))
54   Вызывает SliderValue.Set(NewSliderValue)
55   Вызывает RadialSlider->SetValue(NewSliderValue)
56   Вызывает OnValueChanged.ExecuteIfBound(NewSliderValue)
57   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
```

<a id="sym-596092"></a>

## SAudioRadialSlider::Construct::__anon02c935290202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 63 · function

```
SAudioRadialSlider::Construct::__anon02c935290202(float InSliderValue)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [this]
64 Вызывает SliderValue.Set(InSliderValue)
65 Вызывает OnValueChanged.ExecuteIfBound(InSliderValue)
66 Объявляет — const float OutputValue = GetOutputValueForText(InSliderValue);
67 Вызывает Label->SetValueText(OutputValue)
```

<a id="sym-596093"></a>

## SAudioRadialSlider::SetCenterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 87 · function

```
void SAudioRadialSlider::SetCenterBackgroundColor(FSlateColor InColor)
```

AST · строки 87–91

```
89 Вызывает SetAttribute(CenterBackgroundColor, TAttribute<FSlateColor>(InColor), EInvalidateWidgetReason::Paint)
90 Вызывает RadialSlider->SetCenterBackgroundColor(InColor)
```

<a id="sym-596094"></a>

## SAudioRadialSlider::SetSliderProgressColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 93 · function

```
void SAudioRadialSlider::SetSliderProgressColor(FSlateColor InColor)
```

AST · строки 93–97

```
95 Вызывает SetAttribute(SliderProgressColor, TAttribute<FSlateColor>(InColor), EInvalidateWidgetReason::Paint)
96 Вызывает RadialSlider->SetSliderProgressColor(InColor)
```

<a id="sym-596095"></a>

## SAudioRadialSlider::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 99 · function

```
void SAudioRadialSlider::SetSliderBarColor(FSlateColor InColor)
```

AST · строки 99–103

```
101 Вызывает SetAttribute(SliderBarColor, TAttribute<FSlateColor>(InColor), EInvalidateWidgetReason::Paint)
102 Вызывает RadialSlider->SetSliderBarColor(InColor)
```

<a id="sym-596096"></a>

## SAudioRadialSlider::SetHandStartEndRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 105 · function

```
void SAudioRadialSlider::SetHandStartEndRatio(const FVector2D InHandStartEndRatio)
```

AST · строки 105–109

```
107 Вызывает SetAttribute(HandStartEndRatio, TAttribute<FVector2D>(InHandStartEndRatio), EInvalidateWidgetReason::Paint)
108 Вызывает RadialSlider->SetHandStartEndRatio(InHandStartEndRatio)
```

<a id="sym-596097"></a>

## SAudioRadialSlider::SetWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 111 · function

```
void SAudioRadialSlider::SetWidgetLayout(EAudioRadialSliderLayout InLayout)
```

AST · строки 111–115

```
113 Вызывает SetAttribute(WidgetLayout, TAttribute<EAudioRadialSliderLayout>(InLayout), EInvalidateWidgetReason::Layout)
114 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(InLayout)
```

<a id="sym-596098"></a>

## SAudioRadialSlider::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 117 · function

```
FVector2D SAudioRadialSlider::ComputeDesiredSize(float) const
```

AST · строки 117–128

```
119 Объявляет — static const FVector2D DefaultDesiredSize = FVector2D(50.0f, 81.0f);
121 Если (DesiredSizeOverride.Get().IsSet())
123   Возвращает DesiredSizeOverride.Get().GetValue()
125 Объявляет — const float SliderRadius = Style->DefaultSliderRadius;
126 Объявляет — const FVector2D TextBoxImageSize = Style->TextBoxStyle.BackgroundImage.ImageSize;
127 Возвращает FVector2D(FMath::Max(SliderRadius, TextBoxImageSize.X), SliderRadius + TextBoxImageSize.Y + Style->LabelPadding)
```

<a id="sym-596099"></a>

## SAudioRadialSlider::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 130 · function

```
void SAudioRadialSlider::SetDesiredSizeOverride(const FVector2D Size)
```

AST · строки 130–133

```
132 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(Size), EInvalidateWidgetReason::Layout)
```

<a id="sym-596100"></a>

## SAudioRadialSlider::CreateLayoutWidgetSwitcher

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 135 · function

```
TSharedRef<SWidgetSwitcher> SAudioRadialSlider::CreateLayoutWidgetSwitcher()
```

AST · строки 135–198

```
137 Вызывает SAssignNew(LayoutWidgetSwitcher, SWidgetSwitcher)
139 Объявляет — float LabelVerticalPadding = Style->LabelPadding;
141 Операция — LayoutWidgetSwitcher->AddSlot(EAudioRadialSliderLayout::Layout_LabelTop) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, LabelVerticalPadding) [ Label.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ RadialSlider.ToSharedRef() ] ]
160 Операция — LayoutWidgetSwitcher->AddSlot(EAudioRadialSliderLayout::Layout_LabelCenter) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ RadialSlider.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Label.ToSharedRef() ] ]
177 Операция — LayoutWidgetSwitcher->AddSlot(EAudioRadialSliderLayout::Layout_LabelBottom) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ RadialSlider.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .AutoHeight() .Padding(0.0f, LabelVerticalPadding, 0.0f, 0.0f) [ Label.ToSharedRef() ] ]
196 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(WidgetLayout.Get())
197 Возвращает LayoutWidgetSwitcher.ToSharedRef()
```

<a id="sym-596101"></a>

## SAudioRadialSlider::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 200 · function

```
void SAudioRadialSlider::SetSliderValue(float InSliderValue)
```

AST · строки 200–206

```
202 Вызывает SliderValue.Set(InSliderValue)
203 Объявляет — const float OutputValueText = GetOutputValueForText(InSliderValue);
204 Вызывает Label->SetValueText(OutputValueText)
205 Вызывает RadialSlider->SetValue(InSliderValue)
```

<a id="sym-596102"></a>

## SAudioRadialSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 208 · function

```
const float SAudioRadialSlider::GetSliderValue(const float OutputValue)
```

Возвращает результат FMath::GetMappedRangeValueClamped с аргументами OutputRange, NormalizedLinearSliderRange, OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FMath::GetMappedRangeValueClamped(OutputRange, NormalizedLinearSliderRange, OutputValue)
```

<a id="sym-596103"></a>

## SAudioRadialSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 213 · function

```
const float SAudioRadialSlider::GetOutputValue(const float InSliderValue)
```

Возвращает результат FMath::GetMappedRangeValueClamped с аргументами NormalizedLinearSliderRange, OutputRange, InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, OutputRange, InSliderValue)
```

<a id="sym-596104"></a>

## SAudioRadialSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 218 · function

```
void SAudioRadialSlider::SetOutputRange(const FVector2D Range)
```

AST · строки 218–230

```
220 Записывает в OutputRange значение Range
222 Записывает в OutputRange.X значение FMath::Min(Range.X, Range.Y)
224 Объявляет — const float OutputValue = GetOutputValue(SliderValue.Get());
225 Объявляет — const float ClampedOutputValue = FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y);
226 Объявляет — const float ClampedSliderValue = GetSliderValue(ClampedOutputValue);
227 Вызывает SetSliderValue(ClampedSliderValue)
229 Вызывает Label->UpdateValueTextWidth(OutputRange)
```

<a id="sym-596105"></a>

## SAudioRadialSlider::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 232 · function

```
const float SAudioRadialSlider::GetOutputValueForText(const float InSliderValue)
```

Возвращает результат GetOutputValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает GetOutputValue(InSliderValue)
```

<a id="sym-596106"></a>

## SAudioRadialSlider::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 237 · function

```
const float SAudioRadialSlider::GetSliderValueForText(const float OutputValue)
```

Возвращает результат GetSliderValue с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает GetSliderValue(OutputValue)
```

<a id="sym-596107"></a>

## SAudioRadialSlider::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 242 · function

```
void SAudioRadialSlider::SetLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 242–246

```
244 Вызывает SetAttribute(LabelBackgroundColor, TAttribute<FSlateColor>(InColor), EInvalidateWidgetReason::Paint)
245 Вызывает Label->SetLabelBackgroundColor(InColor)
```

<a id="sym-596108"></a>

## SAudioRadialSlider::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 248 · function

```
void SAudioRadialSlider::SetUnitsText(const FText Units)
```

Передаёт управление Label->SetUnitsText с аргументами Units. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Label->SetUnitsText(Units)
```

<a id="sym-596109"></a>

## SAudioRadialSlider::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 253 · function

```
void SAudioRadialSlider::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetUnitsTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Label->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-596110"></a>

## SAudioRadialSlider::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 258 · function

```
void SAudioRadialSlider::SetValueTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetValueTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Label->SetValueTextReadOnly(bIsReadOnly)
```

<a id="sym-596111"></a>

## SAudioRadialSlider::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 263 · function

```
void SAudioRadialSlider::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

Передаёт управление Label->SetShowLabelOnlyOnHover с аргументами bShowLabelOnlyOnHover. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает Label->SetShowLabelOnlyOnHover(bShowLabelOnlyOnHover)
```

<a id="sym-596112"></a>

## SAudioRadialSlider::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 268 · function

```
void SAudioRadialSlider::SetShowUnitsText(const bool bShowUnitsText)
```

Передаёт управление Label->SetShowUnitsText с аргументами bShowUnitsText. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Label->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-596113"></a>

## SAudioRadialSlider::SetSliderThickness

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 273 · function

```
void SAudioRadialSlider::SetSliderThickness(const float Thickness)
```

AST · строки 273–276

```
275 Вызывает RadialSlider->SetThickness(FMath::Max(0.0f, Thickness))
```

<a id="sym-596114"></a>

## SAudioVolumeRadialSlider::SAudioVolumeRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 282 · function

```
SAudioVolumeRadialSlider::SAudioVolumeRadialSlider()
```

AST · строки 282–284

```
283 Пустое тело функции.
```

<a id="sym-596115"></a>

## SAudioVolumeRadialSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 286 · function

```
void SAudioVolumeRadialSlider::Construct(const SAudioRadialSlider::FArguments & InArgs)
```

AST · строки 286–292

```
288 Вызывает SAudioRadialSlider::Construct(InArgs)
290 Вызывает SAudioRadialSlider::SetOutputRange(FVector2D(SAudioVolumeRadialSlider::MinDbValue, 0.0f))
291 Вызывает Label->SetUnitsText(FText::FromString("dB"))
```

<a id="sym-596116"></a>

## SAudioVolumeRadialSlider::GetDbValueFromSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 294 · function

```
const float SAudioVolumeRadialSlider::GetDbValueFromSliderValue(const float InSliderValue)
```

AST · строки 294–302

```
297 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
298 Объявляет — const float LinearSliderValue = FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue);
300 Объявляет — float OutputValue = Audio::ConvertToDecibels(LinearSliderValue);
301 Возвращает FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y)
```

<a id="sym-596117"></a>

## SAudioVolumeRadialSlider::GetSliderValueFromDb

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 304 · function

```
const float SAudioVolumeRadialSlider::GetSliderValueFromDb(const float OutputValue)
```

AST · строки 304–312

```
306 Объявляет — float ClampedValue = FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y);
308 Объявляет — float LinearSliderValue = Audio::ConvertToLinear(ClampedValue);
310 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
311 Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, LinearSliderValue)
```

<a id="sym-596118"></a>

## SAudioVolumeRadialSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 314 · function

```
const float SAudioVolumeRadialSlider::GetOutputValue(const float InSliderValue)
```

AST · строки 314–326

```
316 Если (bUseLinearOutput)
319   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
320   Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue)
322 Иначе
324   Возвращает GetDbValueFromSliderValue(InSliderValue)
```

<a id="sym-596119"></a>

## SAudioVolumeRadialSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 328 · function

```
const float SAudioVolumeRadialSlider::GetSliderValue(const float OutputValue)
```

AST · строки 328–340

```
330 Если (bUseLinearOutput)
333   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
334   Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, OutputValue)
336 Иначе
338   Возвращает GetSliderValueFromDb(OutputValue)
```

<a id="sym-596120"></a>

## SAudioVolumeRadialSlider::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 342 · function

```
const float SAudioVolumeRadialSlider::GetOutputValueForText(const float InSliderValue)
```

Возвращает результат GetDbValueFromSliderValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает GetDbValueFromSliderValue(InSliderValue)
```

<a id="sym-596121"></a>

## SAudioVolumeRadialSlider::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 347 · function

```
const float SAudioVolumeRadialSlider::GetSliderValueForText(const float OutputValue)
```

Возвращает результат GetSliderValueFromDb с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает GetSliderValueFromDb(OutputValue)
```

<a id="sym-596122"></a>

## SAudioVolumeRadialSlider::SetUseLinearOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 352 · function

```
void SAudioVolumeRadialSlider::SetUseLinearOutput(bool InUseLinearOutput)
```

Выполняет присваивание bUseLinearOutput из InUseLinearOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в bUseLinearOutput значение InUseLinearOutput
```

<a id="sym-596123"></a>

## SAudioVolumeRadialSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 357 · function

```
void SAudioVolumeRadialSlider::SetOutputRange(const FVector2D Range)
```

AST · строки 357–373

```
360 Если (!(Range - OutputRange).IsNearlyZero())
362   Если (bUseLinearOutput)
365     Объявляет — FVector2D RangeInDecibels = FVector2D(Audio::ConvertToDecibels(Range.X), Audio::ConvertToDecibels(Range.Y));
366     Вызывает SAudioRadialSlider::SetOutputRange(FVector2D(FMath::Max(MinDbValue, RangeInDecibels.X), FMath::Min(MaxDbValue, RangeInDecibels.Y)))
368   Иначе
370     Вызывает SAudioRadialSlider::SetOutputRange(FVector2D(FMath::Max(MinDbValue, Range.X), FMath::Min(MaxDbValue, Range.Y)))
```

<a id="sym-596124"></a>

## SAudioFrequencyRadialSlider::SAudioFrequencyRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 376 · function

```
SAudioFrequencyRadialSlider::SAudioFrequencyRadialSlider()
```

AST · строки 376–378

```
377 Пустое тело функции.
```

<a id="sym-596125"></a>

## SAudioFrequencyRadialSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 380 · function

```
void SAudioFrequencyRadialSlider::Construct(const SAudioRadialSlider::FArguments & InArgs)
```

AST · строки 380–386

```
382 Вызывает SAudioRadialSlider::Construct(InArgs)
384 Вызывает SAudioRadialSlider::SetOutputRange(FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY))
385 Вызывает Label->SetUnitsText(FText::FromString("Hz"))
```

<a id="sym-596126"></a>

## SAudioFrequencyRadialSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 388 · function

```
const float SAudioFrequencyRadialSlider::GetOutputValue(const float InSliderValue)
```

Возвращает результат Audio::GetLogFrequencyClamped с аргументами InSliderValue, NormalizedLinearSliderRange, OutputRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает Audio::GetLogFrequencyClamped(InSliderValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596127"></a>

## SAudioFrequencyRadialSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioRadialSlider.cpp, строка 393 · function

```
const float SAudioFrequencyRadialSlider::GetSliderValue(const float OutputValue)
```

AST · строки 393–405

```
396 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.X))
398   Возвращает NormalizedLinearSliderRange.X
400 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.Y))
402   Возвращает NormalizedLinearSliderRange.Y
404 Возвращает Audio::GetLinearFrequencyClamped(OutputValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596128"></a>

## SAudioSliderBase::SAudioSliderBase

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 17 · function

```
SAudioSliderBase::SAudioSliderBase()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-596129"></a>

## SAudioSliderBase::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 21 · function

```
void SAudioSliderBase::Construct(const SAudioSliderBase::FArguments & InArgs)
```

AST · строки 21–96

```
23 Записывает в Style значение InArgs._Style
24 Записывает в OnValueChanged значение InArgs._OnValueChanged
25 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
26 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
27 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
28 Записывает в SliderValueAttribute значение InArgs._SliderValue
29 Записывает в SliderBackgroundColor значение InArgs._SliderBackgroundColor
30 Записывает в SliderBarColor значение InArgs._SliderBarColor
31 Записывает в SliderThumbColor значение InArgs._SliderThumbColor
32 Записывает в WidgetBackgroundColor значение InArgs._WidgetBackgroundColor
33 Записывает в Orientation значение InArgs._Orientation
34 Записывает в DesiredSizeOverride значение InArgs._DesiredSizeOverride
37 Объявляет — const ISlateStyle* AudioWidgetsStyle = FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle");
38 Если (AudioWidgetsStyle)
40   Записывает в Style значение &AudioWidgetsStyle->GetWidgetStyle<FAudioSliderStyle>("AudioSlider.Style")
44 Записывает в SliderBackgroundSize значение Style->SliderBackgroundSize
45 Записывает в SliderBackgroundBrush значение FSlateRoundedBoxBrush(SliderBarColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 2.0f, SliderBackgroundColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 3.0f, SliderBackgroundSize)
47 Вызывает SAssignNew(SliderBackgroundImage, SImage) .Image(&SliderBackgroundBrush)
49 Вызывает SAssignNew(WidgetBackgroundImage, SImage) .Image(&Style->WidgetBackgroundImage) .ColorAndOpacity(WidgetBackgroundColor)
54 Вызывает SAssignNew(Slider, SSlider) .Value(SliderValueAttribute) .Style(&Style->SliderStyle) .Orientation(Orientation.Get()) .IndentHandle(false) .OnValueChanged_Lambda([this](float Value) { SetSliderValue(Value); OnValueChanged.ExecuteIfBound(Value); const float OutputValue = GetOutputValueForText(Value); Label->SetValueText(OutputValue); }) .OnMouseCaptureBegin_Lambda([this]() { OnMouseCaptureBegin.ExecuteIfBound(); }) .OnMouseCaptureEnd_Lambda([this]() { OnValueCommitted.ExecuteIfBound(SliderValueAttribute.Get()); OnMouseCaptureEnd.ExecuteIfBound(); })
77 Вызывает SAssignNew(Label, SAudioTextBox) .Style(&Style->TextBoxStyle) .OnValueTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { const float OutputValue = FCString::Atof(*Text.ToString()); const float NewSliderValue = GetSliderValueForText(OutputValue); if (!FMath::IsNearlyEqual(NewSliderValue, SliderValueAttribute.Get())) { SetSliderValue(NewSliderValue); Slider->SetValue(NewSliderValue); OnValueChanged.ExecuteIfBound(NewSliderValue); OnValueCommitted.ExecuteIfBound(NewSliderValue); } })
92 Операция — ChildSlot [ CreateWidgetLayout() ]
```

<a id="sym-596130"></a>

## SAudioSliderBase::Construct::__anon44f6c4fc0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 60 · function

```
SAudioSliderBase::Construct::__anon44f6c4fc0102(float Value)
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — [this]
61 Вызывает SetSliderValue(Value)
62 Вызывает OnValueChanged.ExecuteIfBound(Value)
63 Объявляет — const float OutputValue = GetOutputValueForText(Value);
64 Вызывает Label->SetValueText(OutputValue)
```

<a id="sym-596131"></a>

## SAudioSliderBase::Construct::__anon44f6c4fc0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 67 · function

```
SAudioSliderBase::Construct::__anon44f6c4fc0202()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Вызывает OnMouseCaptureBegin.ExecuteIfBound()
```

<a id="sym-596132"></a>

## SAudioSliderBase::Construct::__anon44f6c4fc0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 71 · function

```
SAudioSliderBase::Construct::__anon44f6c4fc0302()
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this]
72 Вызывает OnValueCommitted.ExecuteIfBound(SliderValueAttribute.Get())
73 Вызывает OnMouseCaptureEnd.ExecuteIfBound()
```

<a id="sym-596133"></a>

## SAudioSliderBase::Construct::__anon44f6c4fc0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 80 · function

```
SAudioSliderBase::Construct::__anon44f6c4fc0402(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 80–90

```
79 Захват лямбды — [this]
81 Объявляет — const float OutputValue = FCString::Atof(*Text.ToString());
82 Объявляет — const float NewSliderValue = GetSliderValueForText(OutputValue);
83 Если (!FMath::IsNearlyEqual(NewSliderValue, SliderValueAttribute.Get()))
85   Вызывает SetSliderValue(NewSliderValue)
86   Вызывает Slider->SetValue(NewSliderValue)
87   Вызывает OnValueChanged.ExecuteIfBound(NewSliderValue)
88   Вызывает OnValueCommitted.ExecuteIfBound(NewSliderValue)
```

<a id="sym-596134"></a>

## SAudioSliderBase::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 98 · function

```
void SAudioSliderBase::SetSliderValue(float InSliderValue)
```

AST · строки 98–104

```
100 Вызывает SliderValueAttribute.Set(InSliderValue)
101 Объявляет — const float OutputValueForText = GetOutputValueForText(InSliderValue);
102 Вызывает Label->SetValueText(OutputValueForText)
103 Вызывает Slider->SetValue(InSliderValue)
```

<a id="sym-596135"></a>

## SAudioSliderBase::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 106 · function

```
void SAudioSliderBase::SetSliderValue(TAttribute<float> InSliderValue)
```

AST · строки 106–116

```
108 Записывает в SliderValueAttribute значение MoveTemp(InSliderValue)
109 Если (Slider.IsValid())
111   Вызывает Slider->SetValue(SliderValueAttribute)
114 Объявляет — const float Current = SliderValueAttribute.Get();
115 Вызывает Label->SetValueText(GetOutputValueForText(Current))
```

<a id="sym-596136"></a>

## SAudioSliderBase::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 118 · function

```
void SAudioSliderBase::SetOrientation(EOrientation InOrientation)
```

AST · строки 118–138

```
120 Вызывает SetAttribute(Orientation, TAttribute<EOrientation>(InOrientation), EInvalidateWidgetReason::Layout)
121 Вызывает Slider->SetOrientation(InOrientation)
122 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(Orientation.Get())
125 Объявляет — const FVector2D TextBoxImageSize = Style->TextBoxStyle.BackgroundImage.ImageSize;
126 Если (Orientation.Get() == Orient_Horizontal)
128   Объявляет — const FVector2D DesiredWidgetSizeHorizontal = FVector2D(SliderBackgroundSize.Y + TextBoxImageSize.X + Style->LabelPadding, SliderBackgroundSize.X);
130   Вызывает SliderBackgroundImage->SetDesiredSizeOverride(FVector2D(SliderBackgroundSize.Y, SliderBackgroundSize.X))
131   Вызывает WidgetBackgroundImage->SetDesiredSizeOverride(DesiredWidgetSizeHorizontal)
133 Иначе
133   Если (Orientation.Get() == Orient_Vertical)
135     Вызывает SliderBackgroundImage->SetDesiredSizeOverride(TOptional<FVector2D>())
136     Вызывает WidgetBackgroundImage->SetDesiredSizeOverride(TOptional<FVector2D>())
```

<a id="sym-596137"></a>

## SAudioSliderBase::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 140 · function

```
FVector2D SAudioSliderBase::ComputeDesiredSize(float) const
```

AST · строки 140–153

```
142 Если (DesiredSizeOverride.Get().IsSet())
144   Возвращает DesiredSizeOverride.Get().GetValue()
146 Объявляет — const FVector2D TextBoxImageSize = Style->TextBoxStyle.BackgroundImage.ImageSize;
148 Объявляет — const FVector2D DesiredWidgetSizeVertical = FVector2D(TextBoxImageSize.X, TextBoxImageSize.Y + Style->LabelPadding + SliderBackgroundSize.Y);
149 Объявляет — const FVector2D DesiredWidgetSizeHorizontal = FVector2D(SliderBackgroundSize.Y + TextBoxImageSize.X + Style->LabelPadding, SliderBackgroundSize.X);
151 Возвращает Orientation.Get() == Orient_Vertical ? DesiredWidgetSizeVertical : DesiredWidgetSizeHorizontal
```

<a id="sym-596138"></a>

## SAudioSliderBase::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 155 · function

```
void SAudioSliderBase::SetDesiredSizeOverride(const FVector2D Size)
```

AST · строки 155–158

```
157 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(Size), EInvalidateWidgetReason::Layout)
```

<a id="sym-596139"></a>

## SAudioSliderBase::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 160 · function

```
const float SAudioSliderBase::GetOutputValue(const float InSliderValue)
```

Возвращает результат FMath::Clamp с аргументами InSliderValue, OutputRange.X, OutputRange.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FMath::Clamp(InSliderValue, OutputRange.X, OutputRange.Y)
```

<a id="sym-596140"></a>

## SAudioSliderBase::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 165 · function

```
const float SAudioSliderBase::GetOutputValueForText(const float InSliderValue)
```

Возвращает результат GetOutputValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает GetOutputValue(InSliderValue)
```

<a id="sym-596141"></a>

## SAudioSliderBase::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 170 · function

```
const float SAudioSliderBase::GetSliderValueForText(const float OutputValue)
```

Возвращает результат GetSliderValue с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает GetSliderValue(OutputValue)
```

<a id="sym-596142"></a>

## SAudioSliderBase::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 175 · function

```
const float SAudioSliderBase::GetSliderValue(const float OutputValue)
```

AST · строки 175–178

```
177 Возвращает OutputValue
```

<a id="sym-596143"></a>

## SAudioSliderBase::SetSliderBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 180 · function

```
void SAudioSliderBase::SetSliderBackgroundColor(FSlateColor InSliderBackgroundColor)
```

AST · строки 180–185

```
182 Вызывает SetAttribute(SliderBackgroundColor, TAttribute<FSlateColor>(InSliderBackgroundColor), EInvalidateWidgetReason::Paint)
183 Записывает в SliderBackgroundBrush значение FSlateRoundedBoxBrush(SliderBarColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 2.0f, SliderBackgroundColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 3.0f, SliderBackgroundSize)
184 Вызывает SliderBackgroundImage->SetImage(&SliderBackgroundBrush)
```

<a id="sym-596144"></a>

## SAudioSliderBase::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 187 · function

```
void SAudioSliderBase::SetSliderBarColor(FSlateColor InSliderBarColor)
```

AST · строки 187–192

```
189 Вызывает SetAttribute(SliderBarColor, TAttribute<FSlateColor>(InSliderBarColor), EInvalidateWidgetReason::Paint)
190 Записывает в SliderBackgroundBrush значение FSlateRoundedBoxBrush(SliderBarColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 2.0f, SliderBackgroundColor.Get().GetSpecifiedColor(), SliderBackgroundSize.X / 3.0f, SliderBackgroundSize)
191 Вызывает SliderBackgroundImage->SetImage(&SliderBackgroundBrush)
```

<a id="sym-596145"></a>

## SAudioSliderBase::SetSliderThumbColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 194 · function

```
void SAudioSliderBase::SetSliderThumbColor(FSlateColor InSliderThumbColor)
```

AST · строки 194–198

```
196 Вызывает SetAttribute(SliderThumbColor, TAttribute<FSlateColor>(InSliderThumbColor), EInvalidateWidgetReason::Paint)
197 Вызывает Slider->SetSliderHandleColor(SliderThumbColor.Get())
```

<a id="sym-596146"></a>

## SAudioSliderBase::SetWidgetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 200 · function

```
void SAudioSliderBase::SetWidgetBackgroundColor(FSlateColor InWidgetBackgroundColor)
```

AST · строки 200–204

```
202 Вызывает SetAttribute(WidgetBackgroundColor, TAttribute<FSlateColor>(InWidgetBackgroundColor), EInvalidateWidgetReason::Paint)
203 Вызывает WidgetBackgroundImage->SetColorAndOpacity(WidgetBackgroundColor)
```

<a id="sym-596147"></a>

## SAudioSliderBase::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 206 · function

```
void SAudioSliderBase::SetOutputRange(const FVector2D Range)
```

AST · строки 206–241

```
208 Записывает в OutputRange значение Range
210 Записывает в OutputRange.X значение FMath::Min(Range.X, Range.Y)
213 Объявляет — const float OldOutputValueNormalized = SliderValueAttribute.Get();
214 Объявляет — const float OldOutputValueMapped = GetOutputValue(OldOutputValueNormalized);
216 Объявляет — const float NewClampedOutputValue = FMath::Clamp(OldOutputValueMapped, OutputRange.X, OutputRange.Y);
217 Объявляет — const float NewNormalizedValue = GetSliderValue(NewClampedOutputValue);
219 Вызывает Label->SetValueText(GetOutputValueForText(NewNormalizedValue))
220 Вызывает Label->UpdateValueTextWidth(OutputRange)
222 Если (!FMath::IsNearlyEqual(OldOutputValueNormalized, NewNormalizedValue))
225   Если (SliderValueAttribute.IsBound())
227     Вызывает OnValueChanged.ExecuteIfBound(NewNormalizedValue)
228     Вызывает OnValueCommitted.ExecuteIfBound(NewNormalizedValue)
230   Иначе
232     Вызывает SliderValueAttribute.Set(NewNormalizedValue)
233     Если (Slider.IsValid())
235       Вызывает Slider->SetValue(SliderValueAttribute)
237     Вызывает OnValueChanged.ExecuteIfBound(NewNormalizedValue)
238     Вызывает OnValueCommitted.ExecuteIfBound(NewNormalizedValue)
```

<a id="sym-596148"></a>

## SAudioSliderBase::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 243 · function

```
void SAudioSliderBase::SetLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 243–246

```
245 Вызывает Label->SetLabelBackgroundColor(InColor.GetSpecifiedColor())
```

<a id="sym-596149"></a>

## SAudioSliderBase::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 248 · function

```
void SAudioSliderBase::SetUnitsText(const FText Units)
```

Передаёт управление Label->SetUnitsText с аргументами Units. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Label->SetUnitsText(Units)
```

<a id="sym-596150"></a>

## SAudioSliderBase::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 253 · function

```
void SAudioSliderBase::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetUnitsTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Label->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-596151"></a>

## SAudioSliderBase::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 258 · function

```
void SAudioSliderBase::SetValueTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetValueTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Label->SetValueTextReadOnly(bIsReadOnly)
```

<a id="sym-596152"></a>

## SAudioSliderBase::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 263 · function

```
void SAudioSliderBase::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

Передаёт управление Label->SetShowLabelOnlyOnHover с аргументами bShowLabelOnlyOnHover. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает Label->SetShowLabelOnlyOnHover(bShowLabelOnlyOnHover)
```

<a id="sym-596153"></a>

## SAudioSliderBase::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 268 · function

```
void SAudioSliderBase::SetShowUnitsText(const bool bShowUnitsText)
```

Передаёт управление Label->SetShowUnitsText с аргументами bShowUnitsText. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Label->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-596154"></a>

## SAudioSliderBase::CreateWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 273 · function

```
TSharedRef<SWidgetSwitcher> SAudioSliderBase::CreateWidgetLayout()
```

AST · строки 273–379

```
275 Вызывает SAssignNew(LayoutWidgetSwitcher, SWidgetSwitcher)
278 Операция — LayoutWidgetSwitcher->AddSlot(EOrientation::Orient_Horizontal) [ SNew(SOverlay) // Widget background image + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ WidgetBackgroundImage.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // Slider + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SOverlay) // Slider background image + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SliderBackgroundImage.ToSharedRef() ] + SOverlay::Slot() // Actual SSlider .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Style->LabelPadding, 0.0f) [ Slider.ToSharedRef() ] ] // Text Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Style->LabelPadding, 0.0f, 0.0f, 0.0f) [ Label.ToSharedRef() ] ] ]
327 Операция — LayoutWidgetSwitcher->AddSlot(EOrientation::Orient_Vertical) [ SNew(SOverlay) // Widget background image + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ WidgetBackgroundImage.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // Text Label + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, Style->LabelPadding) .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Label.ToSharedRef() ] // Slider + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SOverlay) // Slider background image + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SliderBackgroundImage.ToSharedRef() ] + SOverlay::Slot() // Actual SSlider .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.0f, Style->LabelPadding) [ Slider.ToSharedRef() ] ] ] ]
375 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(Orientation.Get())
376 Вызывает SetOrientation(Orientation.Get())
378 Возвращает LayoutWidgetSwitcher.ToSharedRef()
```

<a id="sym-596155"></a>

## SAudioSlider::SAudioSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 382 · function

```
SAudioSlider::SAudioSlider()
```

AST · строки 382–384

```
383 Пустое тело функции.
```

<a id="sym-596156"></a>

## SAudioSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 386 · function

```
void SAudioSlider::Construct(const SAudioSliderBase::FArguments & InArgs)
```

Передаёт управление SAudioSliderBase::Construct с аргументами InArgs. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает SAudioSliderBase::Construct(InArgs)
```

<a id="sym-596157"></a>

## SAudioSlider::SetLinToOutputCurve

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 391 · function

```
void SAudioSlider::SetLinToOutputCurve(const TWeakObjectPtr<const UCurveFloat> InLinToOutputCurve)
```

AST · строки 391–395

```
393 Записывает в LinToOutputCurve значение InLinToOutputCurve
394 Вызывает Label->SetValueText(GetOutputValueForText(SliderValueAttribute.Get()))
```

<a id="sym-596158"></a>

## SAudioSlider::SetOutputToLinCurve

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 397 · function

```
void SAudioSlider::SetOutputToLinCurve(const TWeakObjectPtr<const UCurveFloat> InOutputToLinCurve)
```

Выполняет присваивание OutputToLinCurve из InOutputToLinCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в OutputToLinCurve значение InOutputToLinCurve
```

<a id="sym-596159"></a>

## SAudioSlider::GetOutputToLinCurve

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 402 · function

```
const TWeakObjectPtr<const UCurveFloat> SAudioSlider::GetOutputToLinCurve()
```

AST · строки 402–405

```
404 Возвращает OutputToLinCurve
```

<a id="sym-596160"></a>

## SAudioSlider::GetLinToOutputCurve

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 407 · function

```
const TWeakObjectPtr<const UCurveFloat> SAudioSlider::GetLinToOutputCurve()
```

AST · строки 407–410

```
409 Возвращает LinToOutputCurve
```

<a id="sym-596161"></a>

## SAudioSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 412 · function

```
const float SAudioSlider::GetOutputValue(const float InSliderValue)
```

AST · строки 412–420

```
414 Если (LinToOutputCurve.IsValid())
416   Объявляет — const float CurveOutputValue = LinToOutputCurve->GetFloatValue(InSliderValue);
417   Возвращает FMath::Clamp(CurveOutputValue, OutputRange.X, OutputRange.Y)
419 Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, OutputRange, InSliderValue)
```

<a id="sym-596162"></a>

## SAudioSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 422 · function

```
const float SAudioSlider::GetSliderValue(const float OutputValue)
```

AST · строки 422–430

```
424 Если (OutputToLinCurve.IsValid())
426   Объявляет — const float CurveSliderValue = OutputToLinCurve->GetFloatValue(OutputValue);
427   Возвращает FMath::Clamp(CurveSliderValue, OutputRange.X, OutputRange.Y)
429 Возвращает FMath::GetMappedRangeValueClamped(OutputRange, NormalizedLinearSliderRange, OutputValue)
```

<a id="sym-596163"></a>

## SAudioVolumeSlider::SAudioVolumeSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 435 · function

```
SAudioVolumeSlider::SAudioVolumeSlider()
```

AST · строки 435–437

```
436 Пустое тело функции.
```

<a id="sym-596164"></a>

## SAudioVolumeSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 439 · function

```
void SAudioVolumeSlider::Construct(const SAudioSlider::FArguments & InArgs)
```

AST · строки 439–444

```
441 Вызывает SAudioSliderBase::Construct(InArgs)
442 Вызывает SAudioSliderBase::SetOutputRange(FVector2D(-100.0f, 0.0f))
443 Вызывает Label->SetUnitsText(FText::FromString("dB"))
```

<a id="sym-596165"></a>

## SAudioVolumeSlider::GetDbValueFromSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 446 · function

```
const float SAudioVolumeSlider::GetDbValueFromSliderValue(const float InSliderValue)
```

AST · строки 446–454

```
449 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
450 Объявляет — const float LinearSliderValue = FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue);
452 Объявляет — float OutputValue = Audio::ConvertToDecibels(LinearSliderValue);
453 Возвращает FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y)
```

<a id="sym-596166"></a>

## SAudioVolumeSlider::GetSliderValueFromDb

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 456 · function

```
const float SAudioVolumeSlider::GetSliderValueFromDb(const float DbValue)
```

AST · строки 456–464

```
458 Объявляет — float ClampedValue = FMath::Clamp(DbValue, OutputRange.X, OutputRange.Y);
460 Объявляет — float LinearSliderValue = Audio::ConvertToLinear(ClampedValue);
462 Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
463 Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, LinearSliderValue)
```

<a id="sym-596167"></a>

## SAudioVolumeSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 466 · function

```
const float SAudioVolumeSlider::GetOutputValue(const float InSliderValue)
```

AST · строки 466–478

```
468 Если (bUseLinearOutput)
471   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
472   Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, LinearSliderRange, InSliderValue)
474 Иначе
476   Возвращает GetDbValueFromSliderValue(InSliderValue)
```

<a id="sym-596168"></a>

## SAudioVolumeSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 480 · function

```
const float SAudioVolumeSlider::GetSliderValue(const float OutputValue)
```

AST · строки 480–492

```
482 Если (bUseLinearOutput)
485   Объявляет — const FVector2D LinearSliderRange = FVector2D(Audio::ConvertToLinear(OutputRange.X), Audio::ConvertToLinear(OutputRange.Y));
486   Возвращает FMath::GetMappedRangeValueClamped(LinearSliderRange, NormalizedLinearSliderRange, OutputValue)
488 Иначе
490   Возвращает GetSliderValueFromDb(OutputValue)
```

<a id="sym-596169"></a>

## SAudioVolumeSlider::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 494 · function

```
const float SAudioVolumeSlider::GetOutputValueForText(const float InSliderValue)
```

Возвращает результат GetDbValueFromSliderValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает GetDbValueFromSliderValue(InSliderValue)
```

<a id="sym-596170"></a>

## SAudioVolumeSlider::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 499 · function

```
const float SAudioVolumeSlider::GetSliderValueForText(const float OutputValue)
```

Возвращает результат GetSliderValueFromDb с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает GetSliderValueFromDb(OutputValue)
```

<a id="sym-596171"></a>

## SAudioVolumeSlider::SetUseLinearOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 504 · function

```
void SAudioVolumeSlider::SetUseLinearOutput(bool InUseLinearOutput)
```

Выполняет присваивание bUseLinearOutput из InUseLinearOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–507

```
506 Записывает в bUseLinearOutput значение InUseLinearOutput
```

<a id="sym-596172"></a>

## SAudioVolumeSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 509 · function

```
void SAudioVolumeSlider::SetOutputRange(const FVector2D Range)
```

AST · строки 509–525

```
512 Если (!(Range - OutputRange).IsNearlyZero())
514   Если (bUseLinearOutput)
517     Объявляет — FVector2D RangeInDecibels = FVector2D(Audio::ConvertToDecibels(Range.X), Audio::ConvertToDecibels(Range.Y));
518     Вызывает SAudioSliderBase::SetOutputRange(FVector2D(FMath::Max(MinDbValue, RangeInDecibels.X), FMath::Min(MaxDbValue, RangeInDecibels.Y)))
520   Иначе
522     Вызывает SAudioSliderBase::SetOutputRange(FVector2D(FMath::Max(MinDbValue, Range.X), FMath::Min(MaxDbValue, Range.Y)))
```

<a id="sym-596173"></a>

## SAudioFrequencySlider::SAudioFrequencySlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 528 · function

```
SAudioFrequencySlider::SAudioFrequencySlider()
```

AST · строки 528–530

```
529 Пустое тело функции.
```

<a id="sym-596174"></a>

## SAudioFrequencySlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 532 · function

```
void SAudioFrequencySlider::Construct(const SAudioSlider::FArguments & InArgs)
```

AST · строки 532–537

```
534 Вызывает SAudioSliderBase::Construct(InArgs)
535 Вызывает SetOutputRange(FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY))
536 Вызывает Label->SetUnitsText(FText::FromString("Hz"))
```

<a id="sym-596175"></a>

## SAudioFrequencySlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 539 · function

```
const float SAudioFrequencySlider::GetOutputValue(const float InSliderValue)
```

Возвращает результат Audio::GetLogFrequencyClamped с аргументами InSliderValue, NormalizedLinearSliderRange, OutputRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает Audio::GetLogFrequencyClamped(InSliderValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596176"></a>

## SAudioFrequencySlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSlider.cpp, строка 544 · function

```
const float SAudioFrequencySlider::GetSliderValue(const float OutputValue)
```

AST · строки 544–556

```
547 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.X))
549   Возвращает NormalizedLinearSliderRange.X
551 Если (FMath::IsNearlyEqual(OutputValue, OutputRange.Y))
553   Возвращает NormalizedLinearSliderRange.Y
555 Возвращает Audio::GetLinearFrequencyClamped(OutputValue, NormalizedLinearSliderRange, OutputRange)
```

<a id="sym-596177"></a>

## SAudioSpectrogram::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 16 · function

```
void SAudioSpectrogram::Construct(const FArguments & InArgs)
```

AST · строки 16–35

```
18 Записывает в ViewMinFrequency значение InArgs._ViewMinFrequency
19 Записывает в ViewMaxFrequency значение InArgs._ViewMaxFrequency
20 Записывает в ColorMapMinSoundLevel значение InArgs._ColorMapMinSoundLevel
21 Записывает в ColorMapMaxSoundLevel значение InArgs._ColorMapMaxSoundLevel
22 Записывает в ColorMap значение InArgs._ColorMap
23 Записывает в FrequencyAxisScale значение InArgs._FrequencyAxisScale
24 Записывает в FrequencyAxisPixelBucketMode значение InArgs._FrequencyAxisPixelBucketMode
25 Записывает в Orientation значение InArgs._Orientation
26 Записывает в bAllowContextMenu значение InArgs._AllowContextMenu
27 Записывает в bFillBackground значение InArgs._FillBackground
28 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
29 Записывает в OnFrequencyAxisPixelBucketModeMenuEntryClicked значение InArgs._OnFrequencyAxisPixelBucketModeMenuEntryClicked
30 Записывает в OnFrequencyAxisScaleMenuEntryClicked значение InArgs._OnFrequencyAxisScaleMenuEntryClicked
31 Записывает в OnColorMapMenuEntryClicked значение InArgs._OnColorMapMenuEntryClicked
32 Записывает в OnOrientationMenuEntryClicked значение InArgs._OnOrientationMenuEntryClicked
34 Записывает в SpectrogramViewport значение MakeShareable(new FAudioSpectrogramViewport())
```

<a id="sym-596178"></a>

## SAudioSpectrogram::AddFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 37 · function

```
void SAudioSpectrogram::AddFrame(const FAudioSpectrogramFrameData & SpectrogramFrameData)
```

Передаёт управление SpectrogramViewport->AddFrame с аргументами SpectrogramFrameData. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SpectrogramViewport->AddFrame(SpectrogramFrameData)
```

<a id="sym-596179"></a>

## SAudioSpectrogram::AddFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 42 · function

```
void SAudioSpectrogram::AddFrame(const FSynesthesiaSpectrumResults & SpectrumResults,const EAudioSpectrumType SpectrumType,const float SampleRate)
```

AST · строки 42–62

```
44 Объявляет — const TConstArrayView<float> SpectrumValues(SpectrumResults.SpectrumValues);
45 Объявляет — const int32 FFTSize = 2 * (SpectrumValues.Num() - 1);
46 Объявляет — const float BinSize = SampleRate / FFTSize;
49 Вызывает ensure(FMath::IsPowerOfTwo(SpectrumValues.Num() - 1))
50 Объявляет — const TConstArrayView<float> SpectrumValuesNoNyquist = SpectrumValues.LeftChop(1);
52 Объявляет — const FAudioSpectrogramFrameData SpectrogramFrameData { .SpectrumValues = SpectrumValuesNoNyquist, .SpectrumType = SpectrumType, .MinFrequency = 0.0f, .MaxFrequency = (SpectrumValuesNoNyquist.Num() - 1) * BinSize, .bLogSpacedFreqencies = false, };
61 Вызывает AddFrame(SpectrogramFrameData)
```

<a id="sym-596180"></a>

## SAudioSpectrogram::AddFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 64 · function

```
void SAudioSpectrogram::AddFrame(const FConstantQResults & ConstantQResults,const float StartingFrequencyHz,const float NumBandsPerOctave,const EAudioSpectrumType SpectrumType)
```

AST · строки 64–78

```
66 Объявляет — const int32 NumBands = ConstantQResults.SpectrumValues.Num();
68 Объявляет — const FAudioSpectrogramFrameData SpectrogramFrameData { .SpectrumValues = ConstantQResults.SpectrumValues, .SpectrumType = SpectrumType, .MinFrequency = StartingFrequencyHz, .MaxFrequency = StartingFrequencyHz * FMath::Pow(2.0f, (NumBands - 1) / NumBandsPerOctave), .bLogSpacedFreqencies = true, };
77 Вызывает AddFrame(SpectrogramFrameData)
```

<a id="sym-596181"></a>

## SAudioSpectrogram::AddContextMenuExtension

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 80 · function

```
TSharedRef<const FExtensionBase> SAudioSpectrogram::AddContextMenuExtension(EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuExtensionDelegate & MenuExtensionDelegate)
```

AST · строки 80–88

```
82 Если (!ContextMenuExtender.IsValid())
84   Записывает в ContextMenuExtender значение MakeShared<FExtender>()
87 Возвращает ContextMenuExtender->AddMenuExtension(ContextMenuExtensionHook, HookPosition, CommandList, MenuExtensionDelegate)
```

<a id="sym-596182"></a>

## SAudioSpectrogram::RemoveContextMenuExtension

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 90 · function

```
void SAudioSpectrogram::RemoveContextMenuExtension(const TSharedRef<const FExtensionBase> & Extension)
```

AST · строки 90–96

```
92 Если (ensure(ContextMenuExtender.IsValid()))
94   Вызывает ContextMenuExtender->RemoveExtension(Extension)
```

<a id="sym-596183"></a>

## SAudioSpectrogram::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 98 · function

```
FReply SAudioSpectrogram::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 98–110

```
100 Если (!HasMouseCapture())
102   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
105     Возвращает FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), EFocusCause::Mouse)
109 Возвращает SCompoundWidget::OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-596184"></a>

## SAudioSpectrogram::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 112 · function

```
FReply SAudioSpectrogram::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 112–141

```
115 Если (HasMouseCapture())
117   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
119     Если (InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()) && bAllowContextMenu.Get())
121       Объявляет — TSharedPtr<SWidget> ContextMenu = OnContextMenuOpening.IsBound() ? OnContextMenuOpening.Execute() : BuildDefaultContextMenu();
123       Если (ContextMenu.IsValid())
125         Объявляет — const FWidgetPath WidgetPath = (InMouseEvent.GetEventPath() != nullptr) ? *InMouseEvent.GetEventPath() : FWidgetPath();
127         Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, ContextMenu.ToSharedRef(), InMouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ESlideDirection::ContextMenu)
136     Возвращает FReply::Handled().ReleaseMouseCapture()
140 Возвращает SCompoundWidget::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-596185"></a>

## SAudioSpectrogram::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 143 · function

```
int32 SAudioSpectrogram::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 143–191

```
146 Объявляет — const FVector2f AbsoluteSize = AllottedGeometry.GetAbsoluteSize();
149 Объявляет — const int RenderWidth = FMath::FloorToInt(AbsoluteSize.X);
150 Объявляет — const int RenderHeight = FMath::FloorToInt(AbsoluteSize.Y);
151 Объявляет — const FVector2f RenderSize(RenderWidth, RenderHeight);
152 Объявляет — const FVector2f AdjustedLocalSize = TransformVector(Inverse(AllottedGeometry.GetAccumulatedRenderTransform()), RenderSize);
155 Объявляет — const bool bRotateViewport = (Orientation.Get() == EOrientation::Orient_Horizontal);
156 Объявляет — const FMatrix2x2f ScaleAndRotate(0.0f, -RenderSize.Y / RenderSize.X, RenderSize.X / RenderSize.Y, 0.0f);
157 Объявляет — const FSlateRenderTransform ViewportRenderTransform = (bRotateViewport) ? FSlateRenderTransform(ScaleAndRotate) : FSlateRenderTransform();
158 Объявляет — const FVector2f ViewportRenderTransformPivot(0.5f);
161 Объявляет — const FGeometry ChildGeometry = AllottedGeometry.MakeChild(AdjustedLocalSize, FSlateLayoutTransform(), ViewportRenderTransform, ViewportRenderTransformPivot);
164 Объявляет — const FAudioSpectrogramViewportRenderParams RenderParams { .NumRows = FMath::Max((bRotateViewport) ? RenderWidth : RenderHeight, 1), .NumPixelsPerRow = FMath::Max((bRotateViewport) ? RenderHeight : RenderWidth, 2), .ViewMinFrequency = ViewMinFrequency.Get(), .ViewMaxFrequency = ViewMaxFrequency.Get(), .ColorMapMinSoundLevel = ColorMapMinSoundLevel.Get(), .ColorMapMaxSoundLevel = ColorMapMaxSoundLevel.Get(), .ColorMap = ColorMap.Get(), .FrequencyAxisScale = FrequencyAxisScale.Get(), .FrequencyAxisPixelBucketMode = FrequencyAxisPixelBucketMode.Get(), };
176 Вызывает SpectrogramViewport->SetRenderParams(RenderParams)
178 Если (bFillBackground.Get())
181   Объявляет — const FSlateBrush BackgroundBrush;
182   Объявляет — const FLinearColor BoxColor = FAudioColorMapper(0.0f, 1.0f, RenderParams.ColorMap).GetColorFromValue(0.0f);
183   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), &BackgroundBrush, ESlateDrawEffect::None, BoxColor)
184   Операция — LayerId++
188 Вызывает FSlateDrawElement::MakeViewport(OutDrawElements, LayerId, ChildGeometry.ToPaintGeometry(), SpectrogramViewport, ESlateDrawEffect::NoGamma)
190 Возвращает LayerId + 1
```

<a id="sym-596186"></a>

## SAudioSpectrogram::BuildDefaultContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 193 · function

```
TSharedRef<SWidget> SAudioSpectrogram::BuildDefaultContextMenu()
```

AST · строки 193–235

```
195 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
196 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, ContextMenuExtender);
198 Вызывает MenuBuilder.BeginSection(ContextMenuExtensionHook, LOCTEXT("DisplayOptions", "Display Options"))
200 Если (OnFrequencyAxisPixelBucketModeMenuEntryClicked.IsBound() || !FrequencyAxisPixelBucketMode.IsBound())
202   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FrequencyAxisPixelBucketMode", "Pixel Plot Mode"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu))
208 Если (OnFrequencyAxisScaleMenuEntryClicked.IsBound() || !FrequencyAxisScale.IsBound())
210   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FrequencyAxisScale", "Frequency Scale"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu))
216 Если (OnColorMapMenuEntryClicked.IsBound() || !ColorMap.IsBound())
218   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ColorMap", "Color Map"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrogram::BuildColorMapSubMenu))
224 Если (OnOrientationMenuEntryClicked.IsBound() || !Orientation.IsBound())
226   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Orientation", "Orientation"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrogram::BuildOrientationSubMenu))
232 Вызывает MenuBuilder.EndSection()
234 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-596187"></a>

## SAudioSpectrogram::BuildColorMapSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 237 · function

```
void SAudioSpectrogram::BuildColorMapSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 237–269

```
239 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioColorGradient>();
240 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
241 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
243   Объявляет — const auto EnumValue = static_cast<EAudioColorGradient>(EnumClass->GetValueByIndex(Index));
245   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
247   Ветка препроцессора — #if WITH_EDITOR
248     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!ColorMap.IsBound()) { ColorMap = EnumValue; } OnColorMapMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (ColorMap.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596188"></a>

## SAudioSpectrogram::BuildColorMapSubMenu::__anon600bbda00102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 255 · function

```
SAudioSpectrogram::BuildColorMapSubMenu::__anon600bbda00102()
```

Лямбда AST · строки 255–262

```
254 Захват лямбды — [this, EnumValue]
256 Если (!ColorMap.IsBound())
258   Записывает в ColorMap значение EnumValue
261 Вызывает OnColorMapMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596189"></a>

## SAudioSpectrogram::BuildColorMapSubMenu::__anon600bbda00202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 264 · function

```
SAudioSpectrogram::BuildColorMapSubMenu::__anon600bbda00202()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this, EnumValue]
264 Возвращает (ColorMap.Get() == EnumValue)
```

<a id="sym-596190"></a>

## SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 271 · function

```
void SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 271–303

```
273 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrogramFrequencyAxisScale>();
274 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
275 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
277   Объявляет — const auto EnumValue = static_cast<EAudioSpectrogramFrequencyAxisScale>(EnumClass->GetValueByIndex(Index));
279   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
281   Ветка препроцессора — #if WITH_EDITOR
282     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FrequencyAxisScale.IsBound()) { FrequencyAxisScale = EnumValue; } OnFrequencyAxisScaleMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FrequencyAxisScale.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596191"></a>

## SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu::__anon600bbda00302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 289 · function

```
SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu::__anon600bbda00302()
```

Лямбда AST · строки 289–296

```
288 Захват лямбды — [this, EnumValue]
290 Если (!FrequencyAxisScale.IsBound())
292   Записывает в FrequencyAxisScale значение EnumValue
295 Вызывает OnFrequencyAxisScaleMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596192"></a>

## SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu::__anon600bbda00402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 298 · function

```
SAudioSpectrogram::BuildFrequencyAxisScaleSubMenu::__anon600bbda00402()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [this, EnumValue]
298 Возвращает (FrequencyAxisScale.Get() == EnumValue)
```

<a id="sym-596193"></a>

## SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 305 · function

```
void SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 305–337

```
307 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrogramFrequencyAxisPixelBucketMode>();
308 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
309 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
311   Объявляет — const auto EnumValue = static_cast<EAudioSpectrogramFrequencyAxisPixelBucketMode>(EnumClass->GetValueByIndex(Index));
313   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
315   Ветка препроцессора — #if WITH_EDITOR
316     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FrequencyAxisPixelBucketMode.IsBound()) { FrequencyAxisPixelBucketMode = EnumValue; } OnFrequencyAxisPixelBucketModeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FrequencyAxisPixelBucketMode.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596194"></a>

## SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu::__anon600bbda00502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 323 · function

```
SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu::__anon600bbda00502()
```

Лямбда AST · строки 323–330

```
322 Захват лямбды — [this, EnumValue]
324 Если (!FrequencyAxisPixelBucketMode.IsBound())
326   Записывает в FrequencyAxisPixelBucketMode значение EnumValue
329 Вызывает OnFrequencyAxisPixelBucketModeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596195"></a>

## SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu::__anon600bbda00602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 332 · function

```
SAudioSpectrogram::BuildFrequencyAxisPixelBucketModeSubMenu::__anon600bbda00602()
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this, EnumValue]
332 Возвращает (FrequencyAxisPixelBucketMode.Get() == EnumValue)
```

<a id="sym-596196"></a>

## SAudioSpectrogram::BuildOrientationSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 339 · function

```
void SAudioSpectrogram::BuildOrientationSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 339–371

```
341 Объявляет — const UEnum* EnumClass = StaticEnum<EOrientation>();
342 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
343 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
345   Объявляет — const auto EnumValue = static_cast<EOrientation>(EnumClass->GetValueByIndex(Index));
347   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
349   Ветка препроцессора — #if WITH_EDITOR
350     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!Orientation.IsBound()) { Orientation = EnumValue; } OnOrientationMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (Orientation.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596197"></a>

## SAudioSpectrogram::BuildOrientationSubMenu::__anon600bbda00702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 357 · function

```
SAudioSpectrogram::BuildOrientationSubMenu::__anon600bbda00702()
```

Лямбда AST · строки 357–364

```
356 Захват лямбды — [this, EnumValue]
358 Если (!Orientation.IsBound())
360   Записывает в Orientation значение EnumValue
363 Вызывает OnOrientationMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596198"></a>

## SAudioSpectrogram::BuildOrientationSubMenu::__anon600bbda00802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrogram.cpp, строка 366 · function

```
SAudioSpectrogram::BuildOrientationSubMenu::__anon600bbda00802()
```

Лямбда AST · строки 366–366

```
366 Захват лямбды — [this, EnumValue]
366 Возвращает (Orientation.Get() == EnumValue)
```

<a id="sym-596199"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FAudioSpectrumPlotGridAndLabelDrawingHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 22 · prototype

```
FAudioSpectrumPlotGridAndLabelDrawingHelper::FAudioSpectrumPlotGridAndLabelDrawingHelper(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,const FAudioSpectrumPlotScaleInfo & InScaleInfo)
```

[Разбор связанной реализации](symbols-0597.md#sym-596212)

<a id="sym-596200"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelGridLines

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 24 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelGridLines(const int32 LayerId,TConstArrayView<float> GridLineSoundLevels,const FLinearColor & LineColor) const
```

[Разбор связанной реализации](symbols-0597.md#sym-596213)

<a id="sym-596201"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyGridLines

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 25 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyGridLines(const int32 LayerId,TConstArrayView<float> GridLineFrequencies,const FLinearColor & LineColor) const
```

[Разбор связанной реализации](symbols-0597.md#sym-596214)

<a id="sym-596202"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawCrosshairWithLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 27 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawCrosshairWithLabels(const int32 LayerId,float Frequency,float SoundLevel,const FSlateFontInfo & Font,const FLinearColor & TextColor,const FLinearColor & LineColor)
```

[Разбор связанной реализации](symbols-0597.md#sym-596215)

<a id="sym-596203"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelAxisLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 29 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelAxisLabels(const int32 LayerId,TConstArrayView<float> GridLineSoundLevels,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

[Разбор связанной реализации](symbols-0597.md#sym-596216)

<a id="sym-596204"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyAxisLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 30 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyAxisLabels(const int32 LayerId,TConstArrayView<float> GridLineFrequencies,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

[Разбор связанной реализации](symbols-0597.md#sym-596217)

<a id="sym-596205"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::HasDrawnLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 32 · function

```
bool FAudioSpectrumPlotGridAndLabelDrawingHelper::HasDrawnLabels() const
```

AST · строки 32–32

```
32 Возвращает !DrawnLabelRects.IsEmpty()
```

<a id="sym-596206"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatSoundLevelString

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 47 · prototype

```
FString FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatSoundLevelString(const float SoundLevel,const FSoundLevelFormattingOptions & SoundLevelFormattingOptions)
```

[Разбор связанной реализации](symbols-0597.md#sym-596218)

<a id="sym-596207"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatFreqString

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 48 · prototype

```
FString FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatFreqString(const float Freq,const FFreqFormattingOptions & FreqFormattingOptions)
```

[Разбор связанной реализации](symbols-0597.md#sym-596219)

<a id="sym-596208"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawVerticalArrowhead

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 50 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawVerticalArrowhead(int32 LayerId,FVector2f TipPosition,FVector2f Size,const FLinearColor & LineColor) const
```

[Разбор связанной реализации](symbols-0597.md#sym-596220)

<a id="sym-596209"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawLabelIfNoOverlap

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 51 · prototype

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawLabelIfNoOverlap(const int32 LayerId,const float LabelLeft,const float LabelTop,const FVector2f & LabelDrawSize,const FString LabelText,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

[Разбор связанной реализации](symbols-0597.md#sym-596221)

<a id="sym-596210"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::GetModifiedLabelRect

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 54 · prototype

```
FSlateRect FAudioSpectrumPlotGridAndLabelDrawingHelper::GetModifiedLabelRect(const FSlateRect & LabelRect) const
```

[Разбор связанной реализации](symbols-0597.md#sym-596222)

Комментарий исходника

```
Tweak the label Rect bounds to give space where it's needed for readability, while not wasting space where it's not needed.
```

<a id="sym-596211"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 56 · prototype

```
bool FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel(const FSlateRect & LabelRect) const
```

[Разбор связанной реализации](symbols-0597.md#sym-596223)

<a id="sym-596212"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FAudioSpectrumPlotGridAndLabelDrawingHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 67 · function

```
FAudioSpectrumPlotGridAndLabelDrawingHelper::FAudioSpectrumPlotGridAndLabelDrawingHelper(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,const FAudioSpectrumPlotScaleInfo & InScaleInfo)
```

AST · строки 67–76

```
68 Инициализирует — : AllottedGeometry(InAllottedGeometry) , ElementList(OutDrawElements) , ScaleInfo(InScaleInfo) , LocalBackgroundRect(FVector2f::ZeroVector, InAllottedGeometry.GetLocalSize()) , FontMeasureService(FSlateApplication::Get().GetRenderer()->GetFontMeasureService()) , SpaceDrawSize(FVector2f::ZeroVector)
74 Пустое тело функции.
```

<a id="sym-596213"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelGridLines

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 78 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelGridLines(const int32 LayerId,TConstArrayView<float> GridLineSoundLevels,const FLinearColor & LineColor) const
```

AST · строки 78–91

```
80 Объявляет — TArray<FVector2f> LinePoints;
81 Вызывает LinePoints.SetNum(2)
83 Перебор — for (float SoundLevel : GridLineSoundLevels)
86   Объявляет — const float GridLineLocalY = ScaleInfo.SoundLevelToLocalY(SoundLevel);
87   Записывает в LinePoints[0] значение { LocalBackgroundRect.Left, GridLineLocalY }
88   Записывает в LinePoints[1] значение { LocalBackgroundRect.Right, GridLineLocalY }
89   Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LineColor)
```

<a id="sym-596214"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyGridLines

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 93 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyGridLines(const int32 LayerId,TConstArrayView<float> GridLineFrequencies,const FLinearColor & LineColor) const
```

AST · строки 93–106

```
95 Объявляет — TArray<FVector2f> LinePoints;
96 Вызывает LinePoints.SetNum(2)
98 Перебор — for (const float Freq : GridLineFrequencies)
101   Объявляет — const float GridLineLocalX = ScaleInfo.FrequencyToLocalX(Freq);
102   Записывает в LinePoints[0] значение { GridLineLocalX, LocalBackgroundRect.Top }
103   Записывает в LinePoints[1] значение { GridLineLocalX, LocalBackgroundRect.Bottom }
104   Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LineColor)
```

<a id="sym-596215"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawCrosshairWithLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 108 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawCrosshairWithLabels(const int32 LayerId,float Frequency,float SoundLevel,const FSlateFontInfo & Font,const FLinearColor & TextColor,const FLinearColor & LineColor)
```

AST · строки 108–260

```
110 Записывает в SpaceDrawSize значение FontMeasureService->Measure(TEXT(" "), Font)
112 Объявляет — const float CrosshairPosX = ScaleInfo.FrequencyToLocalX(Frequency);
113 Объявляет — const float CrosshairPosY = ScaleInfo.SoundLevelToLocalY(SoundLevel);
114 Объявляет — const bool bIsHorizontalCrosshairWithinVisibleRange = (CrosshairPosY >= LocalBackgroundRect.Top && CrosshairPosY <= LocalBackgroundRect.Bottom);
115 Объявляет — const bool bIsVerticalCrosshairWithinVisibleRange = (CrosshairPosX >= LocalBackgroundRect.Left && CrosshairPosX <= LocalBackgroundRect.Right);
117 Если (!bIsVerticalCrosshairWithinVisibleRange)
119   Завершает вызов без значения
123 Объявляет — constexpr float ArrowheadHeight = 4.0f;
124 Объявляет — constexpr float ArrowheadWidth = 6.0f;
125 Объявляет — const float ArrowTipPosY = FMath::Clamp(CrosshairPosY, LocalBackgroundRect.Top, LocalBackgroundRect.Bottom);
126 Объявляет — const float ArrowDirection = FMath::Sign(CrosshairPosY - ArrowTipPosY);
128 Объявляет — TArray<FVector2f> VerticalCrosshairLinePoints;
129 Вызывает VerticalCrosshairLinePoints.Reserve(2)
131 Объявляет — const FString FreqString = FormatFreqString(Frequency, { .bAlwaysDisplayMaximumFractionalDigits = true, .bIncludeUnits = true });
132 Объявляет — const FVector2f FreqLabelDrawSize = FontMeasureService->Measure(FreqString, Font);
133 Объявляет — const float FreqLabelLeft = FMath::Clamp(CrosshairPosX - 0.5f * FreqLabelDrawSize.X, LocalBackgroundRect.Left, LocalBackgroundRect.Right - FreqLabelDrawSize.X);
134 Объявляет — const float TopLabelBottomSide = LocalBackgroundRect.Top + FreqLabelDrawSize.Y;
135 Объявляет — const float BottomLabelTopSide = LocalBackgroundRect.Bottom - FreqLabelDrawSize.Y;
137 Если (CrosshairPosY >= TopLabelBottomSide)
140   Вызывает DrawLabelIfNoOverlap(LayerId, FreqLabelLeft, LocalBackgroundRect.Top, FreqLabelDrawSize, FreqString, Font, TextColor)
143   Вызывает VerticalCrosshairLinePoints.Add({ CrosshairPosX, TopLabelBottomSide })
145 Иначе
150   Вызывает VerticalCrosshairLinePoints.Add({ CrosshairPosX, LocalBackgroundRect.Top })
153 Если (CrosshairPosY <= BottomLabelTopSide)
156   Вызывает DrawLabelIfNoOverlap(LayerId, FreqLabelLeft, BottomLabelTopSide, FreqLabelDrawSize, FreqString, Font, TextColor)
159   Вызывает VerticalCrosshairLinePoints.Add({ CrosshairPosX, BottomLabelTopSide })
161 Иначе
166   Вызывает VerticalCrosshairLinePoints.Add({ CrosshairPosX, LocalBackgroundRect.Bottom })
170 Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), VerticalCrosshairLinePoints, ESlateDrawEffect::None, LineColor)
172 Если (!bIsHorizontalCrosshairWithinVisibleRange)
175   Вызывает DrawVerticalArrowhead(LayerId, { CrosshairPosX, ArrowTipPosY }, { ArrowheadWidth, ArrowDirection * ArrowheadHeight }, LineColor)
180 Объявляет — TArray<FVector2f> HorizontalCrosshairLinePoints;
181 Вызывает HorizontalCrosshairLinePoints.Reserve(2)
183 Объявляет — const FString SoundLevelString = FormatSoundLevelString(SoundLevel, { .NumFractionalDigits = 1, .bIncludeUnits = true });
184 Объявляет — const FVector2f SoundLevelLabelDrawSize = FontMeasureService->Measure(SoundLevelString, Font);
185 Объявляет — const float SoundLevelLabelTop = FMath::Clamp(CrosshairPosY - 0.5f * SoundLevelLabelDrawSize.Y, LocalBackgroundRect.Top, LocalBackgroundRect.Bottom - SoundLevelLabelDrawSize.Y);
186 Объявляет — const float LeftLabelRightSide = LocalBackgroundRect.Left + SoundLevelLabelDrawSize.X;
187 Объявляет — const float RightLabelLeftSide = LocalBackgroundRect.Right - SoundLevelLabelDrawSize.X;
188 Объявляет — const float LeftLabelRightSidePadded = LeftLabelRightSide + SpaceDrawSize.X;
189 Объявляет — const float RightLabelLeftSidePadded = RightLabelLeftSide - SpaceDrawSize.X;
191 Если (bIsHorizontalCrosshairWithinVisibleRange)
193   Если (CrosshairPosX > LeftLabelRightSide)
196     Вызывает DrawLabelIfNoOverlap(LayerId, LocalBackgroundRect.Left, SoundLevelLabelTop, SoundLevelLabelDrawSize, SoundLevelString, Font, TextColor)
199     Вызывает HorizontalCrosshairLinePoints.Add({ FMath::Min(LeftLabelRightSidePadded, CrosshairPosX), CrosshairPosY })
201   Иначе
204     Вызывает HorizontalCrosshairLinePoints.Add({ LocalBackgroundRect.Left, CrosshairPosY })
207   Если (CrosshairPosX < RightLabelLeftSide)
210     Вызывает DrawLabelIfNoOverlap(LayerId, RightLabelLeftSide, SoundLevelLabelTop, SoundLevelLabelDrawSize, SoundLevelString, Font, TextColor)
213     Вызывает HorizontalCrosshairLinePoints.Add({ FMath::Max(RightLabelLeftSidePadded, CrosshairPosX), CrosshairPosY })
215   Иначе
218     Вызывает HorizontalCrosshairLinePoints.Add({ LocalBackgroundRect.Right, CrosshairPosY })
222   Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), HorizontalCrosshairLinePoints, ESlateDrawEffect::None, LineColor)
224 Иначе
226   Объявляет — const float ArrowTailPosY = SoundLevelLabelTop + 0.5f * SoundLevelLabelDrawSize.Y;
228   Если (CrosshairPosX > LeftLabelRightSidePadded + 1.5f * ArrowheadWidth)
231     Вызывает DrawLabelIfNoOverlap(LayerId, LocalBackgroundRect.Left, SoundLevelLabelTop, SoundLevelLabelDrawSize, SoundLevelString, Font, TextColor)
234     Объявляет — const float ArrowPosX = LeftLabelRightSidePadded + 0.5f * ArrowheadWidth;
235     Вызывает DrawVerticalArrowhead(LayerId, { ArrowPosX, ArrowTipPosY }, { ArrowheadWidth, ArrowDirection * ArrowheadHeight }, LineColor)
237     Объявляет — TArray<FVector2f> ArrowShaftPoints;
238     Вызывает ArrowShaftPoints.Reserve(2)
239     Вызывает ArrowShaftPoints.Add({ ArrowPosX, ArrowTailPosY })
240     Вызывает ArrowShaftPoints.Add({ ArrowPosX, ArrowTipPosY })
241     Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), ArrowShaftPoints, ESlateDrawEffect::None, LineColor)
244   Если (CrosshairPosX < RightLabelLeftSidePadded - 1.5f * ArrowheadWidth)
247     Вызывает DrawLabelIfNoOverlap(LayerId, RightLabelLeftSide, SoundLevelLabelTop, SoundLevelLabelDrawSize, SoundLevelString, Font, TextColor)
250     Объявляет — const float ArrowPosX = RightLabelLeftSidePadded - 0.5f * ArrowheadWidth;
251     Вызывает DrawVerticalArrowhead(LayerId, { ArrowPosX, ArrowTipPosY }, { ArrowheadWidth, ArrowDirection * ArrowheadHeight }, LineColor)
253     Объявляет — TArray<FVector2f> ArrowShaftPoints;
254     Вызывает ArrowShaftPoints.Reserve(2)
255     Вызывает ArrowShaftPoints.Add({ ArrowPosX, ArrowTailPosY })
256     Вызывает ArrowShaftPoints.Add({ ArrowPosX, ArrowTipPosY })
257     Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), ArrowShaftPoints, ESlateDrawEffect::None, LineColor)
```

<a id="sym-596216"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelAxisLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 262 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawSoundLevelAxisLabels(const int32 LayerId,TConstArrayView<float> GridLineSoundLevels,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

AST · строки 262–282

```
264 Записывает в SpaceDrawSize значение FontMeasureService->Measure(TEXT(" "), Font)
266 Перебор — for (const float SoundLevel : GridLineSoundLevels)
268   Объявляет — const FString SoundLevelString = FormatSoundLevelString(SoundLevel, { .NumFractionalDigits = 0, .bIncludeUnits = false });
269   Объявляет — const FVector2f LabelDrawSize = FontMeasureService->Measure(SoundLevelString, Font);
270   Объявляет — const float GridLineLocalY = ScaleInfo.SoundLevelToLocalY(SoundLevel);
271   Объявляет — const float LabelTop = GridLineLocalY - 0.5f * LabelDrawSize.Y;
272   Объявляет — const float LabelBottom = GridLineLocalY + 0.5f * LabelDrawSize.Y;
273   Если (LabelTop >= LocalBackgroundRect.Top && LabelBottom <= LocalBackgroundRect.Bottom)
276     Вызывает DrawLabelIfNoOverlap(LayerId, LocalBackgroundRect.Left, LabelTop, LabelDrawSize, SoundLevelString, Font, TextColor)
279     Вызывает DrawLabelIfNoOverlap(LayerId, LocalBackgroundRect.Right - LabelDrawSize.X, LabelTop, LabelDrawSize, SoundLevelString, Font, TextColor)
```

<a id="sym-596217"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyAxisLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 284 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawFrequencyAxisLabels(const int32 LayerId,TConstArrayView<float> GridLineFrequencies,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

AST · строки 284–304

```
286 Записывает в SpaceDrawSize значение FontMeasureService->Measure(TEXT(" "), Font)
288 Перебор — for (float Freq : GridLineFrequencies)
290   Объявляет — const FString FreqString = FormatFreqString(Freq, { .bAlwaysDisplayMaximumFractionalDigits = false, .bIncludeUnits = false });
291   Объявляет — const FVector2f LabelDrawSize = FontMeasureService->Measure(FreqString, Font);
292   Объявляет — const float GridLineLocalX = ScaleInfo.FrequencyToLocalX(Freq);
293   Объявляет — const float LabelLeft = GridLineLocalX - 0.5f * LabelDrawSize.X;
294   Объявляет — const float LabelRight = GridLineLocalX + 0.5f * LabelDrawSize.X;
295   Если (LabelLeft >= LocalBackgroundRect.Left && LabelRight <= LocalBackgroundRect.Right)
298     Вызывает DrawLabelIfNoOverlap(LayerId, LabelLeft, LocalBackgroundRect.Top, LabelDrawSize, FreqString, Font, TextColor)
301     Вызывает DrawLabelIfNoOverlap(LayerId, LabelLeft, LocalBackgroundRect.Bottom - LabelDrawSize.Y, LabelDrawSize, FreqString, Font, TextColor)
```

<a id="sym-596218"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatSoundLevelString

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 306 · function

```
FString FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatSoundLevelString(const float SoundLevel,const FSoundLevelFormattingOptions & SoundLevelFormattingOptions)
```

AST · строки 306–325

```
308 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
309 Записывает в NumberFormattingOptions.MinimumFractionalDigits значение SoundLevelFormattingOptions.NumFractionalDigits
310 Записывает в NumberFormattingOptions.MaximumFractionalDigits значение SoundLevelFormattingOptions.NumFractionalDigits
311 Если (SoundLevel != 0.0f)
313   Записывает в NumberFormattingOptions.AlwaysSign значение true
316 Объявляет — const FText NumberText = FText::AsNumber(SoundLevel, &NumberFormattingOptions);
317 Если (SoundLevelFormattingOptions.bIncludeUnits)
319   Возвращает NumberText.ToString() + TEXT(" dB")
321 Иначе
323   Возвращает NumberText.ToString()
```

<a id="sym-596219"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatFreqString

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 327 · function

```
FString FAudioSpectrumPlotGridAndLabelDrawingHelper::FormatFreqString(const float Freq,const FFreqFormattingOptions & FreqFormattingOptions)
```

AST · строки 327–364

```
329 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
331 Если (Freq >= 1000.0f)
333   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение (Freq < 10000.0f) ? 2 : 1
334   Если (FreqFormattingOptions.bAlwaysDisplayMaximumFractionalDigits)
336     Записывает в NumberFormattingOptions.MinimumFractionalDigits значение NumberFormattingOptions.MaximumFractionalDigits
339   Объявляет — const FText NumberText = FText::AsNumber(Freq / 1000.0f, &NumberFormattingOptions);
340   Если (FreqFormattingOptions.bIncludeUnits)
342     Возвращает NumberText.ToString() + TEXT(" kHz")
344   Иначе
346     Возвращает NumberText.ToString() + TEXT(" k")
349 Иначе
351   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 0
352   Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 0
354   Объявляет — const FText NumberText = FText::AsNumber(Freq, &NumberFormattingOptions);
355   Если (FreqFormattingOptions.bIncludeUnits)
357     Возвращает NumberText.ToString() + TEXT(" Hz")
359   Иначе
361     Возвращает NumberText.ToString()
```

<a id="sym-596220"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawVerticalArrowhead

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 366 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawVerticalArrowhead(int32 LayerId,FVector2f TipPosition,FVector2f Size,const FLinearColor & LineColor) const
```

AST · строки 366–374

```
368 Объявляет — TArray<FVector2f> LinePoints;
369 Вызывает LinePoints.Reserve(3)
370 Вызывает LinePoints.Add({ TipPosition.X - 0.5f * Size.X, TipPosition.Y - Size.Y })
371 Вызывает LinePoints.Add({ TipPosition.X, TipPosition.Y })
372 Вызывает LinePoints.Add({ TipPosition.X + 0.5f * Size.X, TipPosition.Y - Size.Y })
373 Вызывает FSlateDrawElement::MakeLines(ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LineColor)
```

<a id="sym-596221"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawLabelIfNoOverlap

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 376 · function

```
void FAudioSpectrumPlotGridAndLabelDrawingHelper::DrawLabelIfNoOverlap(const int32 LayerId,const float LabelLeft,const float LabelTop,const FVector2f & LabelDrawSize,const FString LabelText,const FSlateFontInfo & Font,const FLinearColor & TextColor)
```

AST · строки 376–387

```
378 Объявляет — const FSlateLayoutTransform LabelTransform(FVector2f(LabelLeft, LabelTop));
379 Объявляет — const FSlateRect LabelRect(LabelTransform.TransformPoint(FVector2f::ZeroVector), LabelTransform.TransformPoint(LabelDrawSize));
380 Объявляет — const FSlateRect ModifiedLabelRect = GetModifiedLabelRect(LabelRect);
381 Если (!IsOverlappingPreviouslyDrawnLabel(ModifiedLabelRect))
383   Объявляет — const FPaintGeometry LabelPaintGeometry = AllottedGeometry.MakeChild(LabelDrawSize, LabelTransform).ToPaintGeometry();
384   Вызывает FSlateDrawElement::MakeText(ElementList, LayerId, LabelPaintGeometry, LabelText, Font, ESlateDrawEffect::None, TextColor)
385   Вызывает DrawnLabelRects.Add(LabelRect)
```

<a id="sym-596222"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::GetModifiedLabelRect

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 389 · function

```
FSlateRect FAudioSpectrumPlotGridAndLabelDrawingHelper::GetModifiedLabelRect(const FSlateRect & LabelRect) const
```

AST · строки 389–396

```
391 Объявляет — const float TightLabelTop = FMath::Lerp(LabelRect.Top, LabelRect.Bottom, 0.1f);
392 Объявляет — const float TightLabelBottom = FMath::Lerp(LabelRect.Bottom, LabelRect.Top, 0.1f);
393 Объявляет — const float PaddedLabelLeft = LabelRect.Left - 0.5 * SpaceDrawSize.X;
394 Объявляет — const float PaddedLabelRight = LabelRect.Right + 0.5 * SpaceDrawSize.X;
395 Возвращает FSlateRect(PaddedLabelLeft, TightLabelTop, PaddedLabelRight, TightLabelBottom)
```

<a id="sym-596223"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 398 · function

```
bool FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel(const FSlateRect & LabelRect) const
```

AST · строки 398–409

```
400 Объявляет — const FSlateRect* OverlappingDrawnLabel = DrawnLabelRects.FindByPredicate([&LabelRect](const FSlateRect& PrevDrawnLabelRect) { return ( LabelRect.Top < PrevDrawnLabelRect.Bottom && LabelRect.Bottom > PrevDrawnLabelRect.Top && LabelRect.Left < PrevDrawnLabelRect.Right && LabelRect.Right > PrevDrawnLabelRect.Left ); });
408 Возвращает (OverlappingDrawnLabel != nullptr)
```

<a id="sym-596224"></a>

## FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel::__anon2c2f926b0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 401 · function

```
FAudioSpectrumPlotGridAndLabelDrawingHelper::IsOverlappingPreviouslyDrawnLabel::__anon2c2f926b0102(const FSlateRect& PrevDrawnLabelRect)
```

Лямбда AST · строки 401–406

```
400 Захват лямбды — [&LabelRect]
402 Возвращает ( LabelRect.Top < PrevDrawnLabelRect.Bottom && LabelRect.Bottom > PrevDrawnLabelRect.Top && LabelRect.Left < PrevDrawnLabelRect.Right && LabelRect.Right > PrevDrawnLabelRect.Left )
```

<a id="sym-596225"></a>

## SAudioSpectrumPlot::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 414 · function

```
void SAudioSpectrumPlot::Construct(const FArguments & InArgs)
```

AST · строки 414–446

```
416 Вызывает check(InArgs._Style)
418 Записывает в Style значение InArgs._Style
419 Записывает в ViewMinFrequency значение InArgs._ViewMinFrequency
420 Записывает в ViewMaxFrequency значение InArgs._ViewMaxFrequency
421 Записывает в ViewMinSoundLevel значение InArgs._ViewMinSoundLevel
422 Записывает в ViewMaxSoundLevel значение InArgs._ViewMaxSoundLevel
423 Записывает в TiltExponent значение InArgs._TiltExponent
424 Записывает в TiltPivotFrequency значение InArgs._TiltPivotFrequency
425 Записывает в SelectedFrequency значение InArgs._SelectedFrequency
426 Записывает в bDisplayCrosshair значение InArgs._DisplayCrosshair
427 Записывает в bDisplayFrequencyAxisLabels значение InArgs._DisplayFrequencyAxisLabels
428 Записывает в bDisplaySoundLevelAxisLabels значение InArgs._DisplaySoundLevelAxisLabels
429 Записывает в bDisplayFrequencyGridLines значение InArgs._DisplayFrequencyGridLines
430 Записывает в bDisplaySoundLevelGridLines значение InArgs._DisplaySoundLevelGridLines
431 Записывает в FrequencyAxisScale значение InArgs._FrequencyAxisScale
432 Записывает в FrequencyAxisPixelBucketMode значение InArgs._FrequencyAxisPixelBucketMode
433 Записывает в BackgroundColor значение InArgs._BackgroundColor
434 Записывает в GridColor значение InArgs._GridColor
435 Записывает в AxisLabelColor значение InArgs._AxisLabelColor
436 Записывает в CrosshairColor значение InArgs._CrosshairColor
437 Записывает в SpectrumColor значение InArgs._SpectrumColor
438 Записывает в bAllowContextMenu значение InArgs._AllowContextMenu
439 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
440 Записывает в OnTiltSpectrumMenuEntryClicked значение InArgs._OnTiltSpectrumMenuEntryClicked
441 Записывает в OnFrequencyAxisPixelBucketModeMenuEntryClicked значение InArgs._OnFrequencyAxisPixelBucketModeMenuEntryClicked
442 Записывает в OnFrequencyAxisScaleMenuEntryClicked значение InArgs._OnFrequencyAxisScaleMenuEntryClicked
443 Записывает в OnDisplayFrequencyAxisLabelsButtonToggled значение InArgs._OnDisplayFrequencyAxisLabelsButtonToggled
444 Записывает в OnDisplaySoundLevelAxisLabelsButtonToggled значение InArgs._OnDisplaySoundLevelAxisLabelsButtonToggled
445 Записывает в OnGetAudioSpectrumData значение InArgs._OnGetAudioSpectrumData
```

<a id="sym-596226"></a>

## SAudioSpectrumPlot::AddContextMenuExtension

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 448 · function

```
TSharedRef<const FExtensionBase> SAudioSpectrumPlot::AddContextMenuExtension(EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuExtensionDelegate & MenuExtensionDelegate)
```

AST · строки 448–456

```
450 Если (!ContextMenuExtender.IsValid())
452   Записывает в ContextMenuExtender значение MakeShared<FExtender>()
455 Возвращает ContextMenuExtender->AddMenuExtension(ContextMenuExtensionHook, HookPosition, CommandList, MenuExtensionDelegate)
```

<a id="sym-596227"></a>

## SAudioSpectrumPlot::RemoveContextMenuExtension

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 458 · function

```
void SAudioSpectrumPlot::RemoveContextMenuExtension(const TSharedRef<const FExtensionBase> & Extension)
```

AST · строки 458–464

```
460 Если (ensure(ContextMenuExtender.IsValid()))
462   Вызывает ContextMenuExtender->RemoveExtension(Extension)
```

<a id="sym-596228"></a>

## SAudioSpectrumPlot::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 466 · function

```
FReply SAudioSpectrumPlot::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 466–478

```
468 Если (!HasMouseCapture())
470   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
473     Возвращает FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), EFocusCause::Mouse)
477 Возвращает SCompoundWidget::OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-596229"></a>

## SAudioSpectrumPlot::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 480 · function

```
FReply SAudioSpectrumPlot::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 480–509

```
483 Если (HasMouseCapture())
485   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
487     Если (InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()) && bAllowContextMenu.Get())
489       Объявляет — TSharedPtr<SWidget> ContextMenu = OnContextMenuOpening.IsBound() ? OnContextMenuOpening.Execute() : BuildDefaultContextMenu();
491       Если (ContextMenu.IsValid())
493         Объявляет — const FWidgetPath WidgetPath = (InMouseEvent.GetEventPath() != nullptr) ? *InMouseEvent.GetEventPath() : FWidgetPath();
495         Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, ContextMenu.ToSharedRef(), InMouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ESlideDirection::ContextMenu)
504     Возвращает FReply::Handled().ReleaseMouseCapture()
508 Возвращает SCompoundWidget::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-596230"></a>

## SAudioSpectrumPlot::OnMouseMove

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 511 · function

```
FReply SAudioSpectrumPlot::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 511–522

```
513 Если (!SelectedFrequency.IsBound())
516   Объявляет — const FAudioSpectrumPlotScaleInfo ScaleInfo(MyGeometry.GetLocalSize(), FrequencyAxisScale.Get(), ViewMinFrequency.Get(), ViewMaxFrequency.Get(), ViewMinSoundLevel.Get(), ViewMaxSoundLevel.Get());
517   Объявляет — const FVector2f MouseMoveLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
518   Записывает в SelectedFrequency значение ScaleInfo.LocalXToFrequency(MouseMoveLocation.X)
521 Возвращает FReply::Unhandled()
```

<a id="sym-596231"></a>

## SAudioSpectrumPlot::OnMouseLeave

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 524 · function

```
void SAudioSpectrumPlot::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 524–531

```
526 Если (!SelectedFrequency.IsBound())
529   Записывает в SelectedFrequency значение NullOpt
```

<a id="sym-596232"></a>

## SAudioSpectrumPlot::GetScaleInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 533 · function

```
FAudioSpectrumPlotScaleInfo SAudioSpectrumPlot::GetScaleInfo() const
```

AST · строки 533–537

```
535 Объявляет — const FGeometry& AllottedGeometry = GetPaintSpaceGeometry();
536 Возвращает FAudioSpectrumPlotScaleInfo(AllottedGeometry.GetLocalSize(), FrequencyAxisScale.Get(), ViewMinFrequency.Get(), ViewMaxFrequency.Get(), ViewMinSoundLevel.Get(), ViewMaxSoundLevel.Get())
```

<a id="sym-596233"></a>

## SAudioSpectrumPlot::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 539 · function

```
int32 SAudioSpectrumPlot::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 539–550

```
541 Объявляет — const FAudioSpectrumPlotScaleInfo ScaleInfo(AllottedGeometry.GetLocalSize(), FrequencyAxisScale.Get(), ViewMinFrequency.Get(), ViewMaxFrequency.Get(), ViewMinSoundLevel.Get(), ViewMaxSoundLevel.Get());
543 Записывает в LayerId значение DrawSolidBackgroundRectangle(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle)
545 Записывает в LayerId значение DrawGrid(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, ScaleInfo)
547 Записывает в LayerId значение DrawPowerSpectrum(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, ScaleInfo)
549 Возвращает LayerId
```

<a id="sym-596234"></a>

## SAudioSpectrumPlot::DrawSolidBackgroundRectangle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 552 · function

```
int32 SAudioSpectrumPlot::DrawSolidBackgroundRectangle(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 552–559

```
554 Объявляет — const FSlateBrush BackgroundBrush;
555 Объявляет — const FLinearColor BoxColor = GetBackgroundColor(InWidgetStyle);
556 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), &BackgroundBrush, ESlateDrawEffect::None, BoxColor)
558 Возвращает LayerId + 1
```

<a id="sym-596235"></a>

## SAudioSpectrumPlot::DrawGrid

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 561 · function

```
int32 SAudioSpectrumPlot::DrawGrid(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FAudioSpectrumPlotScaleInfo & ScaleInfo) const
```

AST · строки 561–585

```
563 Объявляет — TArray<float> GridLineSoundLevels;
564 Вызывает GetGridLineSoundLevels(GridLineSoundLevels)
566 Объявляет — TArray<float> AllGridLineFrequencies;
567 Объявляет — TArray<float> MajorGridLineFrequencies;
568 Вызывает GetGridLineFrequencies(AllGridLineFrequencies, MajorGridLineFrequencies)
570 Объявляет — const FLinearColor LineColor = GetGridColor(InWidgetStyle);
572 Объявляет — FAudioSpectrumPlotGridAndLabelDrawingHelper GridAndLabelDrawingHelper(AllottedGeometry, OutDrawElements, ScaleInfo);
574 Если (bDisplaySoundLevelGridLines.Get())
576   Вызывает GridAndLabelDrawingHelper.DrawSoundLevelGridLines(LayerId, GridLineSoundLevels, LineColor)
579 Если (bDisplayFrequencyGridLines.Get())
581   Вызывает GridAndLabelDrawingHelper.DrawFrequencyGridLines(LayerId, AllGridLineFrequencies, LineColor)
584 Возвращает LayerId + 1
```

<a id="sym-596236"></a>

## SAudioSpectrumPlot::GetGridLineSoundLevels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 587 · function

```
void SAudioSpectrumPlot::GetGridLineSoundLevels(TArray<float> & GridLineSoundLevels) const
```

AST · строки 587–609

```
590 Объявляет — const float MaxSoundLevel = ViewMaxSoundLevel.Get();
591 Объявляет — const float MinSoundLevel = ViewMinSoundLevel.Get();
592 Объявляет — const float SoundLevelIncrement = 20.0f * FMath::LogX(10.0f, 2.0f);
595 Объявляет — float SoundLevel = 0.0f;
596 Цикл с условием — while (SoundLevel <= MaxSoundLevel)
598   Вызывает GridLineSoundLevels.Add(SoundLevel)
599   Обновляет SoundLevel операцией += с SoundLevelIncrement
603 Записывает в SoundLevel значение 0.0f - SoundLevelIncrement
604 Цикл с условием — while (SoundLevel >= MinSoundLevel)
606   Вызывает GridLineSoundLevels.Add(SoundLevel)
607   Обновляет SoundLevel операцией -= с SoundLevelIncrement
```

<a id="sym-596237"></a>

## SAudioSpectrumPlot::GetGridLineFrequencies

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 611 · function

```
void SAudioSpectrumPlot::GetGridLineFrequencies(TArray<float> & AllGridLineFrequencies,TArray<float> & MajorGridLineFrequencies) const
```

AST · строки 611–659

```
613 Если (FrequencyAxisScale.Get() == EAudioSpectrumPlotFrequencyAxisScale::Logarithmic)
617   Объявляет — const float MinGridFreq = ViewMinFrequency.Get();
618   Объявляет — const float MaxGridFreq = ViewMaxFrequency.Get();
619   Объявляет — const float Log10MinGridFreq = FMath::LogX(10.0f, MinGridFreq);
621   Объявляет — float Freq = FMath::Pow(10.0f, FMath::Floor(Log10MinGridFreq));
622   Цикл с условием — while (Freq <= MaxGridFreq)
624     Если (Freq >= MinGridFreq)
626       Вызывает MajorGridLineFrequencies.Add(Freq)
629     Объявляет — const float FreqIncrement = Freq;
630     Объявляет — const float NextJump = 10.0f * FreqIncrement;
631     Цикл с условием — while (Freq < NextJump && Freq <= MaxGridFreq)
633       Если (Freq >= MinGridFreq)
635         Вызывает AllGridLineFrequencies.Add(Freq)
638       Обновляет Freq операцией += с FreqIncrement
642 Иначе
645   Объявляет — const float ViewFrequencyRange = ViewMaxFrequency.Get() - ViewMinFrequency.Get();
648   Объявляет — const float Log10ApproxGridSpacing = FMath::LogX(10.0f, ViewFrequencyRange / 10.0f);
649   Объявляет — const float GridSpacing = FMath::Pow(10.0f, FMath::Floor(Log10ApproxGridSpacing));
652   Объявляет — const float StartFrequency = GridSpacing * FMath::CeilToDouble(ViewMinFrequency.Get() / GridSpacing);
653   Цикл — for (float Freq = StartFrequency; Freq <= ViewMaxFrequency.Get(); Freq += GridSpacing)
655     Вызывает AllGridLineFrequencies.Add(Freq)
656     Вызывает MajorGridLineFrequencies.Add(Freq)
```

<a id="sym-596238"></a>

## SAudioSpectrumPlot::DrawPowerSpectrum

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 661 · function

```
int32 SAudioSpectrumPlot::DrawPowerSpectrum(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FAudioSpectrumPlotScaleInfo & ScaleInfo) const
```

AST · строки 661–761

```
664 Объявляет — const FAudioPowerSpectrumData PowerSpectrum = GetPowerSpectrum();
665 Вызывает ensure(PowerSpectrum.CenterFrequencies.Num() == PowerSpectrum.SquaredMagnitudes.Num())
666 Объявляет — const int NumFrequencies = FMath::Min(PowerSpectrum.CenterFrequencies.Num(), PowerSpectrum.SquaredMagnitudes.Num());
667 Если (NumFrequencies > 0)
670   Объявляет — TArray<FVector2f> DataPoints;
671   Вызывает DataPoints.Reserve(NumFrequencies)
673   Объявляет — const float TiltExponentValue = TiltExponent.Get();
674   Объявляет — const float TiltPivotFrequencyValue = TiltPivotFrequency.Get();
675   Объявляет — const float ClampMinFrequency = (FrequencyAxisScale.Get() == EAudioSpectrumPlotFrequencyAxisScale::Logarithmic) ? 0.00001f : -FLT_MAX;
676   Объявляет — const float ClampMinMagnitudeSquared = FMath::Pow(10.0f, ClampMinSoundLevel / 10.0f);
677   Цикл — for (int Index = 0; Index < NumFrequencies; Index++)
679     Объявляет — const float Frequency = FMath::Max(PowerSpectrum.CenterFrequencies[Index], ClampMinFrequency);
680     Объявляет — const float TiltPowerGain = FMath::Pow(Frequency / TiltPivotFrequencyValue, TiltExponentValue);
681     Объявляет — const float MagnitudeSquared = FMath::Max(TiltPowerGain * PowerSpectrum.SquaredMagnitudes[Index], ClampMinMagnitudeSquared);
682     Объявляет — const float SoundLevel = 10.0f * FMath::LogX(10.0f, MagnitudeSquared);
683     Вызывает DataPoints.Add({ Frequency, SoundLevel })
687   Объявляет — TArray<FVector2f> LinePoints;
689   Выбор ветви — switch (FrequencyAxisPixelBucketMode.Get())
691     Ветка EAudioSpectrumPlotFrequencyAxisPixelBucketMode::Sample
694       Объявляет — const auto CostFunction = [&ScaleInfo](const FVector2f& DataPoint) { const float LocalX = ScaleInfo.FrequencyToLocalX(DataPoint.X); return FMath::Abs(LocalX - FMath::RoundToInt32(LocalX)); };
701       Вызывает GetSpectrumLinePoints(LinePoints, DataPoints, ScaleInfo, CostFunction)
703       Выходит из ближайшего цикла или switch — break;
704     Ветка EAudioSpectrumPlotFrequencyAxisPixelBucketMode::Peak
707       Объявляет — const auto CostFunction = [](const FVector2f& DataPoint) { return -DataPoint.Y; };
710       Вызывает GetSpectrumLinePoints(LinePoints, DataPoints, ScaleInfo, CostFunction)
712       Выходит из ближайшего цикла или switch — break;
713     Ветка EAudioSpectrumPlotFrequencyAxisPixelBucketMode::Average
717       Объявляет — int32 CurrFreqAxisPixelBucket = INT32_MIN;
718       Объявляет — FVector2f CurrSum = FVector2f::ZeroVector;
719       Объявляет — int CurrCount = 0;
720       Перебор — for (FVector2f DataPoint : DataPoints)
722         Объявляет — const float LocalX = ScaleInfo.FrequencyToLocalX(DataPoint.X);
723         Объявляет — const float LocalY = ScaleInfo.SoundLevelToLocalY(DataPoint.Y);
725         Объявляет — const int32 FreqAxisPixelBucket = FMath::RoundToInt32(LocalX);
726         Если (FreqAxisPixelBucket != CurrFreqAxisPixelBucket && CurrCount > 0)
731           Вызывает LinePoints.Add(CurrSum / CurrCount)
734           Записывает в CurrSum значение FVector2f::ZeroVector
735           Записывает в CurrCount значение 0
739         Записывает в CurrFreqAxisPixelBucket значение FreqAxisPixelBucket
740         Обновляет CurrSum операцией += с FVector2f(LocalX, LocalY)
741         Операция — CurrCount++
745       Вызывает check(CurrCount > 0)
746       Вызывает LinePoints.Add(CurrSum / CurrCount)
748       Выходит из ближайшего цикла или switch — break;
752   Записывает в LayerId значение DrawCrosshairAndAxisLabels(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle, ScaleInfo, LinePoints)
755   Объявляет — const FLinearColor& LineColor = GetSpectrumColor(InWidgetStyle);
756   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LineColor, true, 1.0f)
757   Операция — LayerId++
760 Возвращает LayerId
```

<a id="sym-596239"></a>

## SAudioSpectrumPlot::DrawPowerSpectrum::__anon2c2f926b0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 695 · function

```
SAudioSpectrumPlot::DrawPowerSpectrum::__anon2c2f926b0202(const FVector2f& DataPoint)
```

Лямбда AST · строки 695–698

```
694 Захват лямбды — [&ScaleInfo]
696 Объявляет — const float LocalX = ScaleInfo.FrequencyToLocalX(DataPoint.X);
697 Возвращает FMath::Abs(LocalX - FMath::RoundToInt32(LocalX))
```

<a id="sym-596240"></a>

## SAudioSpectrumPlot::DrawPowerSpectrum::__anon2c2f926b0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 707 · function

```
SAudioSpectrumPlot::DrawPowerSpectrum::__anon2c2f926b0302(const FVector2f& DataPoint)
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — []
707 Возвращает -DataPoint.Y
```

<a id="sym-596241"></a>

## SAudioSpectrumPlot::DrawCrosshairAndAxisLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 763 · function

```
int32 SAudioSpectrumPlot::DrawCrosshairAndAxisLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,const FAudioSpectrumPlotScaleInfo & ScaleInfo,TConstArrayView<FVector2f> LinePoints) const
```

AST · строки 763–828

```
765 Объявляет — FAudioSpectrumPlotGridAndLabelDrawingHelper GridAndLabelDrawingHelper(AllottedGeometry, OutDrawElements, ScaleInfo);
767 Объявляет — FLinearColor TextColor = GetAxisLabelColor(InWidgetStyle);
769 Если (bDisplayCrosshair.Get())
771   Объявляет — const TOptional<float> SelectedFrequencyOptional = SelectedFrequency.Get();
772   Если (SelectedFrequencyOptional.IsSet())
774     Объявляет — const float CrosshairFrequency = SelectedFrequencyOptional.GetValue();
775     Объявляет — const float CrosshairPosX = ScaleInfo.FrequencyToLocalX(CrosshairFrequency);
776     Объявляет — const int32 PointIndex = LinePoints.FindLastByPredicate([=](FVector2f Point) { return Point.X <= CrosshairPosX; });
777     Если (PointIndex != INDEX_NONE && PointIndex + 1 < LinePoints.Num())
779       Объявляет — const FVector2f& PointL = LinePoints[PointIndex];
780       Объявляет — const FVector2f& PointR = LinePoints[PointIndex + 1];
781       Объявляет — const float LerpParam = (CrosshairPosX - PointL.X) / (PointR.X - PointL.X);
782       Объявляет — const float CrosshairPosY = FMath::Lerp(PointL.Y, PointR.Y, LerpParam);
783       Объявляет — const float CrosshairSoundLevel = ScaleInfo.LocalYToSoundLevel(CrosshairPosY);
784       Если (CrosshairSoundLevel > ClampMinSoundLevel)
786         Объявляет — const FSlateFontInfo& CrosshairLabelFont = Style->CrosshairLabelFont;
787         Объявляет — const FLinearColor CrosshairLineColor = GetCrosshairColor(InWidgetStyle);
788         Вызывает GridAndLabelDrawingHelper.DrawCrosshairWithLabels(LayerId, CrosshairFrequency, CrosshairSoundLevel, CrosshairLabelFont, TextColor, CrosshairLineColor)
794 Объявляет — TArray<float> GridLineSoundLevels;
795 Вызывает GetGridLineSoundLevels(GridLineSoundLevels)
797 Объявляет — TArray<float> AllGridLineFrequencies;
798 Объявляет — TArray<float> MajorGridLineFrequencies;
799 Вызывает GetGridLineFrequencies(AllGridLineFrequencies, MajorGridLineFrequencies)
801 Объявляет — const FSlateFontInfo& AxisLabelFont = Style->AxisLabelFont;
803 Если (GridAndLabelDrawingHelper.HasDrawnLabels())
806   Обновляет TextColor.A операцией *= с 0.5
809 Если (bDisplaySoundLevelAxisLabels.Get())
812   Вызывает GridAndLabelDrawingHelper.DrawSoundLevelAxisLabels(LayerId, GridLineSoundLevels, AxisLabelFont, TextColor)
815 Если (bDisplayFrequencyAxisLabels.Get())
818   Вызывает GridAndLabelDrawingHelper.DrawFrequencyAxisLabels(LayerId, MajorGridLineFrequencies, AxisLabelFont, TextColor)
821 Если (GridAndLabelDrawingHelper.HasDrawnLabels())
824   Операция — LayerId++
827 Возвращает LayerId
```

<a id="sym-596242"></a>

## SAudioSpectrumPlot::DrawCrosshairAndAxisLabels::__anon2c2f926b0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 776 · function

```
SAudioSpectrumPlot::DrawCrosshairAndAxisLabels::__anon2c2f926b0402(FVector2f Point)
```

Лямбда AST · строки 776–776

```
776 Захват лямбды — [=]
776 Возвращает Point.X <= CrosshairPosX
```

<a id="sym-596243"></a>

## SAudioSpectrumPlot::GetPowerSpectrum

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 830 · function

```
FAudioPowerSpectrumData SAudioSpectrumPlot::GetPowerSpectrum() const
```

AST · строки 830–838

```
832 Если (OnGetAudioSpectrumData.IsBound())
834   Возвращает OnGetAudioSpectrumData.Execute()
837 Возвращает FAudioPowerSpectrumData()
```

<a id="sym-596244"></a>

## SAudioSpectrumPlot::GetSpectrumLinePoints

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 840 · function

```
void SAudioSpectrumPlot::GetSpectrumLinePoints(TArray<FVector2f> & OutLinePoints,TConstArrayView<FVector2f> DataPoints,const FAudioSpectrumPlotScaleInfo & ScaleInfo,TFunctionRef<float (const FVector2f & DataPoint)> CostFunction)
```

AST · строки 840–878

```
843 Объявляет — const auto IsSameFreqAxisPixelBucket = [&ScaleInfo](FVector2f DataPoint1, FVector2f DataPoint2) { const int32 PixelBucket1 = FMath::RoundToInt32(ScaleInfo.FrequencyToLocalX(DataPoint1.X)); const int32 PixelBucket2 = FMath::RoundToInt32(ScaleInfo.FrequencyToLocalX(DataPoint2.X)); return (PixelBucket1 == PixelBucket2); };
850 Объявляет — TOptional<FVector2f> CurrBestDataPoint;
852 Перебор — for (FVector2f DataPoint : DataPoints)
854   Если (CurrBestDataPoint.IsSet() && !IsSameFreqAxisPixelBucket(DataPoint, CurrBestDataPoint.GetValue()))
859     Объявляет — const FVector2f LocalPosCurrBestDataPoint = ScaleInfo.ToLocalPos(CurrBestDataPoint.GetValue());
860     Вызывает OutLinePoints.Add(LocalPosCurrBestDataPoint)
863     Вызывает CurrBestDataPoint.Reset()
866   Если (!CurrBestDataPoint.IsSet() || CostFunction(DataPoint) < CostFunction(CurrBestDataPoint.GetValue()))
869     Записывает в CurrBestDataPoint значение DataPoint
875 Объявляет — const FVector2f LocalPosCurrBestDataPoint = ScaleInfo.ToLocalPos(CurrBestDataPoint.GetValue());
876 Вызывает OutLinePoints.Add(LocalPosCurrBestDataPoint)
```

<a id="sym-596245"></a>

## SAudioSpectrumPlot::GetSpectrumLinePoints::__anon2c2f926b0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 844 · function

```
SAudioSpectrumPlot::GetSpectrumLinePoints::__anon2c2f926b0502(FVector2f DataPoint1, FVector2f DataPoint2)
```

Лямбда AST · строки 844–848

```
843 Захват лямбды — [&ScaleInfo]
845 Объявляет — const int32 PixelBucket1 = FMath::RoundToInt32(ScaleInfo.FrequencyToLocalX(DataPoint1.X));
846 Объявляет — const int32 PixelBucket2 = FMath::RoundToInt32(ScaleInfo.FrequencyToLocalX(DataPoint2.X));
847 Возвращает (PixelBucket1 == PixelBucket2)
```

<a id="sym-596246"></a>

## SAudioSpectrumPlot::GetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 880 · function

```
FLinearColor SAudioSpectrumPlot::GetBackgroundColor(const FWidgetStyle & InWidgetStyle) const
```

AST · строки 880–884

```
882 Объявляет — const FSlateColor& SlateColor = (BackgroundColor.Get() != FSlateColor::UseStyle()) ? BackgroundColor.Get() : Style->BackgroundColor;
883 Возвращает SlateColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint()
```

<a id="sym-596247"></a>

## SAudioSpectrumPlot::GetGridColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 886 · function

```
FLinearColor SAudioSpectrumPlot::GetGridColor(const FWidgetStyle & InWidgetStyle) const
```

AST · строки 886–890

```
888 Объявляет — const FSlateColor& SlateColor = (GridColor.Get() != FSlateColor::UseStyle()) ? GridColor.Get() : Style->GridColor;
889 Возвращает SlateColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint()
```

<a id="sym-596248"></a>

## SAudioSpectrumPlot::GetAxisLabelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 892 · function

```
FLinearColor SAudioSpectrumPlot::GetAxisLabelColor(const FWidgetStyle & InWidgetStyle) const
```

AST · строки 892–896

```
894 Объявляет — const FSlateColor& SlateColor = (AxisLabelColor.Get() != FSlateColor::UseStyle()) ? AxisLabelColor.Get() : Style->AxisLabelColor;
895 Возвращает SlateColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint()
```

<a id="sym-596249"></a>

## SAudioSpectrumPlot::GetCrosshairColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 898 · function

```
FLinearColor SAudioSpectrumPlot::GetCrosshairColor(const FWidgetStyle & InWidgetStyle) const
```

AST · строки 898–902

```
900 Объявляет — const FSlateColor& SlateColor = (CrosshairColor.Get() != FSlateColor::UseStyle()) ? CrosshairColor.Get() : Style->CrosshairColor;
901 Возвращает SlateColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint()
```

<a id="sym-596250"></a>

## SAudioSpectrumPlot::GetSpectrumColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 904 · function

```
FLinearColor SAudioSpectrumPlot::GetSpectrumColor(const FWidgetStyle & InWidgetStyle) const
```

AST · строки 904–908

```
906 Объявляет — const FSlateColor& SlateColor = (SpectrumColor.Get() != FSlateColor::UseStyle()) ? SpectrumColor.Get() : Style->SpectrumColor;
907 Возвращает SlateColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint()
```

<a id="sym-596251"></a>

## SAudioSpectrumPlot::GetTiltExponentValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 910 · function

```
float SAudioSpectrumPlot::GetTiltExponentValue(const EAudioSpectrumPlotTilt InTilt)
```

AST · строки 910–926

```
912 Выбор ветви — switch (InTilt)
914   Ветка default
915   Ветка EAudioSpectrumPlotTilt::NoTilt
916     Возвращает 0.0f
917   Ветка EAudioSpectrumPlotTilt::Plus1_5dBPerOctave
918     Возвращает 0.5f
919   Ветка EAudioSpectrumPlotTilt::Plus3dBPerOctave
920     Возвращает 1.0f
921   Ветка EAudioSpectrumPlotTilt::Plus4_5dBPerOctave
922     Возвращает 1.5f
923   Ветка EAudioSpectrumPlotTilt::Plus6dBPerOctave
924     Возвращает 2.0f
```

<a id="sym-596252"></a>

## SAudioSpectrumPlot::BuildDefaultContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 928 · function

```
TSharedRef<SWidget> SAudioSpectrumPlot::BuildDefaultContextMenu()
```

AST · строки 928–1008

```
930 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
931 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, ContextMenuExtender);
933 Вызывает MenuBuilder.BeginSection(ContextMenuExtensionHook, LOCTEXT("DisplayOptions", "Display Options"))
935 Если (OnTiltSpectrumMenuEntryClicked.IsBound() || !TiltExponent.IsBound())
937   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TiltSpectrum", "Tilt Spectrum"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrumPlot::BuildTiltSpectrumSubMenu))
943 Если (OnFrequencyAxisPixelBucketModeMenuEntryClicked.IsBound() || !FrequencyAxisPixelBucketMode.IsBound())
945   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FrequencyAxisPixelBucketMode", "Pixel Plot Mode"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu))
951 Если (OnFrequencyAxisScaleMenuEntryClicked.IsBound() || !FrequencyAxisScale.IsBound())
953   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FrequencyAxisScale", "Frequency Scale"), FText(), FNewMenuDelegate::CreateSP(this, &SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu))
959 Если (OnDisplayFrequencyAxisLabelsButtonToggled.IsBound() || !bDisplayFrequencyAxisLabels.IsBound())
961   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayFrequencyAxisLabels", "Display Frequency Axis Labels"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { if (!bDisplayFrequencyAxisLabels.IsBound()) { bDisplayFrequencyAxisLabels = !bDisplayFrequencyAxisLabels.Get(); } OnDisplayFrequencyAxisLabelsButtonToggled.ExecuteIfBound(); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return bDisplayFrequencyAxisLabels.Get(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
982 Если (OnDisplaySoundLevelAxisLabelsButtonToggled.IsBound() || !bDisplaySoundLevelAxisLabels.IsBound())
984   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplaySoundLevelAxisLabels", "Display Sound Level Axis Labels"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this]() { if (!bDisplaySoundLevelAxisLabels.IsBound()) { bDisplaySoundLevelAxisLabels = !bDisplaySoundLevelAxisLabels.Get(); } OnDisplaySoundLevelAxisLabelsButtonToggled.ExecuteIfBound(); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this]() { return bDisplaySoundLevelAxisLabels.Get(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1005 Вызывает MenuBuilder.EndSection()
1007 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-596253"></a>

## SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 967 · function

```
SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0602()
```

Лямбда AST · строки 967–974

```
966 Захват лямбды — [this]
968 Если (!bDisplayFrequencyAxisLabels.IsBound())
970   Записывает в bDisplayFrequencyAxisLabels значение !bDisplayFrequencyAxisLabels.Get()
973 Вызывает OnDisplayFrequencyAxisLabelsButtonToggled.ExecuteIfBound()
```

<a id="sym-596254"></a>

## SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 976 · function

```
SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0702()
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [this]
976 Возвращает bDisplayFrequencyAxisLabels.Get()
```

<a id="sym-596255"></a>

## SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 990 · function

```
SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0802()
```

Лямбда AST · строки 990–997

```
989 Захват лямбды — [this]
991 Если (!bDisplaySoundLevelAxisLabels.IsBound())
993   Записывает в bDisplaySoundLevelAxisLabels значение !bDisplaySoundLevelAxisLabels.Get()
996 Вызывает OnDisplaySoundLevelAxisLabelsButtonToggled.ExecuteIfBound()
```

<a id="sym-596256"></a>

## SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 999 · function

```
SAudioSpectrumPlot::BuildDefaultContextMenu::__anon2c2f926b0902()
```

Лямбда AST · строки 999–999

```
999 Захват лямбды — [this]
999 Возвращает bDisplaySoundLevelAxisLabels.Get()
```

<a id="sym-596257"></a>

## SAudioSpectrumPlot::BuildTiltSpectrumSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1010 · function

```
void SAudioSpectrumPlot::BuildTiltSpectrumSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 1010–1043

```
1012 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumPlotTilt>();
1013 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
1014 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
1016   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumPlotTilt>(EnumClass->GetValueByIndex(Index));
1017   Объявляет — const float TiltExponentValue = GetTiltExponentValue(EnumValue);
1019   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
1021   Ветка препроцессора — #if WITH_EDITOR
1022     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue, TiltExponentValue]() { if (!TiltExponent.IsBound()) { TiltExponent = TiltExponentValue; } OnTiltSpectrumMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, TiltExponentValue]() { return (TiltExponent.Get() == TiltExponentValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596258"></a>

## SAudioSpectrumPlot::BuildTiltSpectrumSubMenu::__anon2c2f926b0a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1029 · function

```
SAudioSpectrumPlot::BuildTiltSpectrumSubMenu::__anon2c2f926b0a02()
```

Лямбда AST · строки 1029–1036

```
1028 Захват лямбды — [this, EnumValue, TiltExponentValue]
1030 Если (!TiltExponent.IsBound())
1032   Записывает в TiltExponent значение TiltExponentValue
1035 Вызывает OnTiltSpectrumMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596259"></a>

## SAudioSpectrumPlot::BuildTiltSpectrumSubMenu::__anon2c2f926b0b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1038 · function

```
SAudioSpectrumPlot::BuildTiltSpectrumSubMenu::__anon2c2f926b0b02()
```

Лямбда AST · строки 1038–1038

```
1038 Захват лямбды — [this, TiltExponentValue]
1038 Возвращает (TiltExponent.Get() == TiltExponentValue)
```

<a id="sym-596260"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1045 · function

```
void SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 1045–1077

```
1047 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumPlotFrequencyAxisScale>();
1048 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
1049 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
1051   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumPlotFrequencyAxisScale>(EnumClass->GetValueByIndex(Index));
1053   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
1055   Ветка препроцессора — #if WITH_EDITOR
1056     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FrequencyAxisScale.IsBound()) { FrequencyAxisScale = EnumValue; } OnFrequencyAxisScaleMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FrequencyAxisScale.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596261"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu::__anon2c2f926b0c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1063 · function

```
SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu::__anon2c2f926b0c02()
```

Лямбда AST · строки 1063–1070

```
1062 Захват лямбды — [this, EnumValue]
1064 Если (!FrequencyAxisScale.IsBound())
1066   Записывает в FrequencyAxisScale значение EnumValue
1069 Вызывает OnFrequencyAxisScaleMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596262"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu::__anon2c2f926b0d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1072 · function

```
SAudioSpectrumPlot::BuildFrequencyAxisScaleSubMenu::__anon2c2f926b0d02()
```

Лямбда AST · строки 1072–1072

```
1072 Захват лямбды — [this, EnumValue]
1072 Возвращает (FrequencyAxisScale.Get() == EnumValue)
```

<a id="sym-596263"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1079 · function

```
void SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 1079–1111

```
1081 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumPlotFrequencyAxisPixelBucketMode>();
1082 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
1083 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
1085   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumPlotFrequencyAxisPixelBucketMode>(EnumClass->GetValueByIndex(Index));
1087   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
1089   Ветка препроцессора — #if WITH_EDITOR
1090     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FrequencyAxisPixelBucketMode.IsBound()) { FrequencyAxisPixelBucketMode = EnumValue; } OnFrequencyAxisPixelBucketModeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FrequencyAxisPixelBucketMode.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-596264"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu::__anon2c2f926b0e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1097 · function

```
SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu::__anon2c2f926b0e02()
```

Лямбда AST · строки 1097–1104

```
1096 Захват лямбды — [this, EnumValue]
1098 Если (!FrequencyAxisPixelBucketMode.IsBound())
1100   Записывает в FrequencyAxisPixelBucketMode значение EnumValue
1103 Вызывает OnFrequencyAxisPixelBucketModeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-596265"></a>

## SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu::__anon2c2f926b0f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioSpectrumPlot.cpp, строка 1106 · function

```
SAudioSpectrumPlot::BuildFrequencyAxisPixelBucketModeSubMenu::__anon2c2f926b0f02()
```

Лямбда AST · строки 1106–1106

```
1106 Захват лямбды — [this, EnumValue]
1106 Возвращает (FrequencyAxisPixelBucketMode.Get() == EnumValue)
```

<a id="sym-596266"></a>

## SAudioTextBox::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 12 · function

```
void SAudioTextBox::Construct(const SAudioTextBox::FArguments & InArgs)
```

AST · строки 12–72

```
14 Записывает в ShowLabelOnlyOnHover значение InArgs._ShowLabelOnlyOnHover
15 Записывает в ShowUnitsText значение InArgs._ShowUnitsText
16 Записывает в OnValueTextCommitted значение InArgs._OnValueTextCommitted
17 Записывает в Style значение InArgs._Style
18 Записывает в LabelBackgroundColor значение InArgs._LabelBackgroundColor
20 Объявляет — const ISlateStyle* AudioWidgetsStyle = FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle");
21 Если (AudioWidgetsStyle)
23   Записывает в Style значение &AudioWidgetsStyle->GetWidgetStyle<FAudioTextBoxStyle>("AudioTextBox.Style")
24   Записывает в LabelBackgroundColor значение Style->BackgroundColor
26   Вызывает SAssignNew(ValueText, SEditableText) .Text(FText::AsNumber(0.0f)) .Justification(ETextJustify::Right) .OnTextCommitted(OnValueTextCommitted) .OverflowPolicy(ETextOverflowPolicy::Ellipsis)
31   Вызывает SAssignNew(UnitsText, SEditableText) .Visibility_Lambda([this]() { return ShowUnitsText.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .Text(FText::FromString("units")) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis)
40   Операция — SAssignNew(LabelBorder, SBorder) .BorderImage(&Style->BackgroundImage) .BorderBackgroundColor(Style->BackgroundColor) .Padding(2.0f) .Visibility_Lambda([this]() { return (!ShowLabelOnlyOnHover.Get() || this->IsHovered()) ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Expose(ValueTextSlot) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ValueText.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ UnitsText.ToSharedRef() ] ]
68 Операция — ChildSlot [ LabelBorder.ToSharedRef() ]
```

<a id="sym-596267"></a>

## SAudioTextBox::Construct::__anon5c3215070102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 33 · function

```
SAudioTextBox::Construct::__anon5c3215070102()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [this]
34 Возвращает ShowUnitsText.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-596268"></a>

## SAudioTextBox::Construct::__anon5c3215070202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 45 · function

```
SAudioTextBox::Construct::__anon5c3215070202()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Возвращает (!ShowLabelOnlyOnHover.Get() || this->IsHovered()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-596269"></a>

## SAudioTextBox::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 74 · function

```
void SAudioTextBox::SetLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 74–78

```
76 Вызывает SetAttribute(LabelBackgroundColor, TAttribute<FSlateColor>(InColor), EInvalidateWidgetReason::Paint)
77 Вызывает LabelBorder->SetBorderBackgroundColor(InColor.GetSpecifiedColor())
```

<a id="sym-596270"></a>

## SAudioTextBox::SetValueText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 80 · function

```
void SAudioTextBox::SetValueText(const float OutputValue)
```

AST · строки 80–83

```
82 Вызывает ValueText->SetText(FText::FromString(NumericInterface.ToString(OutputValue)))
```

<a id="sym-596271"></a>

## SAudioTextBox::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 85 · function

```
void SAudioTextBox::SetUnitsText(const FText Units)
```

Передаёт управление UnitsText->SetText с аргументами Units. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UnitsText->SetText(Units)
```

<a id="sym-596272"></a>

## SAudioTextBox::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 90 · function

```
void SAudioTextBox::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление UnitsText->SetIsReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает UnitsText->SetIsReadOnly(bIsReadOnly)
```

<a id="sym-596273"></a>

## SAudioTextBox::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 95 · function

```
void SAudioTextBox::SetValueTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление ValueText->SetIsReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает ValueText->SetIsReadOnly(bIsReadOnly)
```

<a id="sym-596274"></a>

## SAudioTextBox::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 100 · function

```
void SAudioTextBox::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

AST · строки 100–103

```
102 Вызывает SetAttribute(ShowLabelOnlyOnHover, TAttribute<bool>(bShowLabelOnlyOnHover), EInvalidateWidgetReason::Visibility)
```

<a id="sym-596275"></a>

## SAudioTextBox::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 105 · function

```
void SAudioTextBox::SetShowUnitsText(const bool bShowUnitsText)
```

AST · строки 105–118

```
107 Вызывает SetAttribute(ShowUnitsText, TAttribute<bool>(bShowUnitsText), EInvalidateWidgetReason::Layout)
109 Если (bShowUnitsText)
111   Вызывает ValueText->SetJustification(ETextJustify::Right)
113 Иначе
115   Вызывает ValueText->SetJustification(ETextJustify::Center)
117 Вызывает UpdateValueTextWidth(OutputRange)
```

<a id="sym-596276"></a>

## SAudioTextBox::UpdateValueTextWidth

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioTextBox.cpp, строка 121 · function

```
void SAudioTextBox::UpdateValueTextWidth(const FVector2D InOutputRange)
```

AST · строки 121–150

```
123 Записывает в OutputRange значение InOutputRange
125 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
126 Объявляет — const FText OutputRangeXText = FText::FromString(SAudioTextBox::NumericInterface.ToString(OutputRange.X));
127 Объявляет — const FText OutputRangeYText = FText::FromString(SAudioTextBox::NumericInterface.ToString(OutputRange.Y));
128 Объявляет — const FSlateFontInfo Font = FTextBlockStyle::GetDefault().Font;
129 Объявляет — const float OutputRangeXTextWidth = FontMeasureService->Measure(OutputRangeXText, Font).X;
130 Объявляет — const float OutputRangeYTextWidth = FontMeasureService->Measure(OutputRangeYText, Font).X;
132 Объявляет — const float Padding = FontMeasureService->Measure(FText::FromString("-"), Font).X;
133 Объявляет — float MaxValueLabelWidth = FMath::Max(OutputRangeXTextWidth, OutputRangeYTextWidth) + Padding;
135 Если (!ShowUnitsText.Get())
138   Записывает в MaxValueLabelWidth значение FMath::Max(MaxValueLabelWidth, Style->BackgroundImage.ImageSize.X)
140 Иначе
142   Объявляет — const float UnitsTextWidth = FontMeasureService->Measure(UnitsText->GetText(), Font).X;
143   Записывает в MaxValueLabelWidth значение FMath::Max(MaxValueLabelWidth, Style->BackgroundImage.ImageSize.X - UnitsTextWidth)
145 Вызывает ValueText->SetMinDesiredWidth(MaxValueLabelWidth)
146 Если (ValueTextSlot)
148   Вызывает ValueTextSlot->SetMaxWidth(MaxValueLabelWidth)
```

<a id="sym-596277"></a>

## SAudioVectorscopePanelWidget::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 21 · function

```
void SAudioVectorscopePanelWidget::Construct(const FArguments & InArgs,const FFixedSampledSequenceView & InData)
```

AST · строки 21–30

```
23 Записывает в ValueGridMaxDivisionParameter значение InArgs._ValueGridMaxDivisionParameter
24 Записывает в bHideValueGrid значение InArgs._HideGrid.Get()
26 Вызывает check(InArgs._PanelStyle)
27 Записывает в PanelStyle значение InArgs._PanelStyle
29 Вызывает BuildWidget(InData, InArgs._PanelLayoutType)
```

<a id="sym-596278"></a>

## SAudioVectorscopePanelWidget::BuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 32 · function

```
void SAudioVectorscopePanelWidget::BuildWidget(const FFixedSampledSequenceView & InData,const EAudioPanelLayoutType InPanelLayoutType)
```

AST · строки 32–57

```
34 Записывает в DataView значение InData
35 Записывает в PanelLayoutType значение InPanelLayoutType
37 Вызывает CreateBackground(PanelStyle->VectorViewerStyle)
39 Записывает в ValueGridOverlayXAxis значение CreateValueGridOverlay(ValueGridMaxDivisionParameter, SampledSequenceValueGridOverlay::EGridDivideMode::MidSplit, PanelStyle->ValueGridStyle, SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Horizontal)
44 Записывает в ValueGridOverlayYAxis значение CreateValueGridOverlay(ValueGridMaxDivisionParameter, SampledSequenceValueGridOverlay::EGridDivideMode::MidSplit, PanelStyle->ValueGridStyle, SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Vertical)
49 Вызывает CreateSequenceVectorViewer(DataView, PanelStyle->VectorViewerStyle)
51 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
53   Вызывает CreateVectorscopeControls()
56 Вызывает CreateLayout()
```

<a id="sym-596279"></a>

## SAudioVectorscopePanelWidget::CreateLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 59 · function

```
void SAudioVectorscopePanelWidget::CreateLayout()
```

AST · строки 59–181

```
62 Объявляет — auto CreateVectorscopeViewContainer = [this]() { TSharedPtr<SOverlay> VectorscopeViewOverlays = SNew(SOverlay); VectorscopeViewOverlays->AddSlot() [ BackgroundBorder.ToSharedRef() ]; if (!bHideValueGrid) { VectorscopeViewOverlays->AddSlot() [ ValueGridOverlayXAxis.ToSharedRef() ]; VectorscopeViewOverlays->AddSlot() [ ValueGridOverlayYAxis.ToSharedRef() ]; } VectorscopeViewOverlays->AddSlot() [ SequenceVectorViewer.ToSharedRef() ]; TSharedPtr<SVerticalBox> VectorscopeViewContainer = SNew(SVerticalBox); VectorscopeViewContainer->AddSlot() [ VectorscopeViewOverlays.ToSharedRef() ]; VectorscopeViewContainer->SetClipping(EWidgetClipping::ClipToBounds); return VectorscopeViewContainer; };
101 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
104   Объявляет — auto CreateVectorscopeControlsContainer = [this]() { TSharedPtr<SVerticalBox> VectorscopeControlsContainer = SNew(SVerticalBox); // Time Window Knob VectorscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Vectorscope_DisplayPersistence_Display_Label", "Persistence")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ DisplayPersistenceKnob.ToSharedRef() ] ]; // Scale Knob VectorscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Vectorscope_Scale_Display_Label", "Scale")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ ScaleKnob.ToSharedRef() ] ]; VectorscopeControlsContainer->AddSlot() .FillHeight(0.6f) [ SNew(SVerticalBox) ]; return VectorscopeControlsContainer; };
157   Записывает в VectorscopeViewProportion значение 0.9f
159   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(VectorscopeViewProportion) [ CreateVectorscopeViewContainer().ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f - VectorscopeViewProportion) [ CreateVectorscopeControlsContainer().ToSharedRef() ] ]
174 Иначе
176   Операция — ChildSlot [ CreateVectorscopeViewContainer().ToSharedRef() ]
```

<a id="sym-596280"></a>

## SAudioVectorscopePanelWidget::CreateLayout::__anon3bd1493a0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 63 · function

```
SAudioVectorscopePanelWidget::CreateLayout::__anon3bd1493a0102()
```

Лямбда AST · строки 63–99

```
62 Захват лямбды — [this]
64 Объявляет — TSharedPtr<SOverlay> VectorscopeViewOverlays = SNew(SOverlay);
66 Операция — VectorscopeViewOverlays->AddSlot() [ BackgroundBorder.ToSharedRef() ]
71 Если (!bHideValueGrid)
73   Операция — VectorscopeViewOverlays->AddSlot() [ ValueGridOverlayXAxis.ToSharedRef() ]
78   Операция — VectorscopeViewOverlays->AddSlot() [ ValueGridOverlayYAxis.ToSharedRef() ]
84 Операция — VectorscopeViewOverlays->AddSlot() [ SequenceVectorViewer.ToSharedRef() ]
89 Объявляет — TSharedPtr<SVerticalBox> VectorscopeViewContainer = SNew(SVerticalBox);
91 Операция — VectorscopeViewContainer->AddSlot() [ VectorscopeViewOverlays.ToSharedRef() ]
96 Вызывает VectorscopeViewContainer->SetClipping(EWidgetClipping::ClipToBounds)
98 Возвращает VectorscopeViewContainer
```

<a id="sym-596281"></a>

## SAudioVectorscopePanelWidget::CreateLayout::__anon3bd1493a0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 105 · function

```
SAudioVectorscopePanelWidget::CreateLayout::__anon3bd1493a0202()
```

Лямбда AST · строки 105–155

```
104 Захват лямбды — [this]
106 Объявляет — TSharedPtr<SVerticalBox> VectorscopeControlsContainer = SNew(SVerticalBox);
109 Операция — VectorscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Vectorscope_DisplayPersistence_Display_Label", "Persistence")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ DisplayPersistenceKnob.ToSharedRef() ] ]
129 Операция — VectorscopeControlsContainer->AddSlot() .FillHeight(0.2f) .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.2f) [ SNew(STextBlock) .Text(LOCTEXT("Vectorscope_Scale_Display_Label", "Scale")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .FillHeight(0.8f) [ ScaleKnob.ToSharedRef() ] ]
148 Операция — VectorscopeControlsContainer->AddSlot() .FillHeight(0.6f) [ SNew(SVerticalBox) ]
154 Возвращает VectorscopeControlsContainer
```

<a id="sym-596282"></a>

## SAudioVectorscopePanelWidget::CreateBackground

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 183 · function

```
void SAudioVectorscopePanelWidget::CreateBackground(const FSampledSequenceVectorViewerStyle & VectorViewerStyle)
```

AST · строки 183–188

```
185 Записывает в BackgroundBorder значение SNew(SBorder) .BorderImage(&VectorViewerStyle.BackgroundBrush) .BorderBackgroundColor(VectorViewerStyle.BackgroundColor)
```

<a id="sym-596283"></a>

## SAudioVectorscopePanelWidget::CreateValueGridOverlay

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 190 · function

```
TSharedPtr<SSampledSequenceValueGridOverlay> SAudioVectorscopePanelWidget::CreateValueGridOverlay(const uint32 MaxDivisionParameter,const SampledSequenceValueGridOverlay::EGridDivideMode DivideMode,const FSampledSequenceValueGridOverlayStyle & ValueGridStyle,const SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation GridOrientation)
```

AST · строки 190–207

```
195 Объявляет — using namespace SampledSequenceDrawingUtils;
197 Объявляет — FSampledSequenceDrawingParams ValueGridOverlayDrawingParams;
198 Записывает в ValueGridOverlayDrawingParams.Orientation значение GridOrientation
200 Возвращает SNew(SSampledSequenceValueGridOverlay) .MaxDivisionParameter(MaxDivisionParameter) .DivideMode(DivideMode) .HideLabels(true) .Style(&ValueGridStyle) .SequenceDrawingParams(MoveTemp(ValueGridOverlayDrawingParams)) .NumDimensions(1)
```

<a id="sym-596284"></a>

## SAudioVectorscopePanelWidget::CreateSequenceVectorViewer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 209 · function

```
void SAudioVectorscopePanelWidget::CreateSequenceVectorViewer(const FFixedSampledSequenceView & InData,const FSampledSequenceVectorViewerStyle & VectorViewerStyle)
```

AST · строки 209–214

```
211 Записывает в SequenceVectorViewer значение SNew(SFixedSampledSequenceVectorViewer, InData.SampleData, InData.NumDimensions) .Style(&VectorViewerStyle) .SequenceDrawingParams(SampledSequenceDrawingUtils::FSampledSequenceDrawingParams())
```

<a id="sym-596285"></a>

## SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 216 · function

```
void SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob()
```

AST · строки 216–284

```
218 Объявляет — auto OnValueChangedLambda = [this](float Value) { if (DisplayPersistenceKnob.IsValid()) { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Vectorscope_DisplayPersistence_Knob_Changed_Msg", "Set vectorscope Time Window value.")); } #endif bIsInputWidgetTransacting = true; } if (const float DisplayPersistenceKnobValue = DisplayPersistenceKnob->GetOutputValue(Value); DisplayPersistenceKnobValue != DisplayPersistenceValue) { DisplayPersistenceValue = DisplayPersistenceKnobValue; OnDisplayPersistenceValueChanged.Broadcast(DisplayPersistenceValue); } } };
243 Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this]() { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Vectorscope_DisplayPersistence_Knob_CaptureBegin_Msg", "Set vectorscope Time Window value.")); } #endif bIsInputWidgetTransacting = true; } };
257 Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this]() { if (bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->EndTransaction(); } #endif bIsInputWidgetTransacting = false; } else { UE_LOGF(LogAudioWidgets, Warning, "Unmatched vectorscope widget transaction."); } };
275 Записывает в DisplayPersistenceKnob значение SNew(SAudioRadialSlider) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda) .SliderValue(0.0f)
280 Вызывает DisplayPersistenceKnob->SetOutputRange(DisplayPersistenceKnobOutputRange)
281 Вызывает DisplayPersistenceKnob->SetUnitsText(FText::FromString("ms"))
283 Вызывает DisplayPersistenceKnob->OnValueChanged.BindLambda(OnValueChangedLambda)
```

<a id="sym-596286"></a>

## SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 219 · function

```
SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0302(float Value)
```

Лямбда AST · строки 219–241

```
218 Захват лямбды — [this]
220 Если (DisplayPersistenceKnob.IsValid())
222   Если (!bIsInputWidgetTransacting)
224     Ветка препроцессора — #if WITH_EDITOR
225       Если (GEditor)
227         Вызывает GEditor->BeginTransaction(LOCTEXT("Vectorscope_DisplayPersistence_Knob_Changed_Msg", "Set vectorscope Time Window value."))
230     Записывает в bIsInputWidgetTransacting значение true
233   Если (const float DisplayPersistenceKnobValue = DisplayPersistenceKnob->GetOutputValue(Value); DisplayPersistenceKnobValue != DisplayPersistenceValue)
236     Записывает в DisplayPersistenceValue значение DisplayPersistenceKnobValue
238     Вызывает OnDisplayPersistenceValueChanged.Broadcast(DisplayPersistenceValue)
```

<a id="sym-596287"></a>

## SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 244 · function

```
SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0402()
```

Лямбда AST · строки 244–255

```
243 Захват лямбды — [this]
245 Если (!bIsInputWidgetTransacting)
247   Ветка препроцессора — #if WITH_EDITOR
248     Если (GEditor)
250       Вызывает GEditor->BeginTransaction(LOCTEXT("Vectorscope_DisplayPersistence_Knob_CaptureBegin_Msg", "Set vectorscope Time Window value."))
253   Записывает в bIsInputWidgetTransacting значение true
```

<a id="sym-596288"></a>

## SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 258 · function

```
SAudioVectorscopePanelWidget::CreateDisplayPersistenceKnob::__anon3bd1493a0502()
```

Лямбда AST · строки 258–273

```
257 Захват лямбды — [this]
259 Если (bIsInputWidgetTransacting)
261   Ветка препроцессора — #if WITH_EDITOR
262     Если (GEditor)
264       Вызывает GEditor->EndTransaction()
267   Записывает в bIsInputWidgetTransacting значение false
269 Иначе
271   Вызывает UE_LOGF(LogAudioWidgets, Warning, "Unmatched vectorscope widget transaction.")
```

<a id="sym-596289"></a>

## SAudioVectorscopePanelWidget::CreateScaleKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 286 · function

```
void SAudioVectorscopePanelWidget::CreateScaleKnob()
```

AST · строки 286–354

```
288 Объявляет — auto OnValueChangedLambda = [this](float Value) { if (ScaleKnob.IsValid()) { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Vectorscope_Scale_Knob_Changed_Msg", "Set vectorscope Scale value.")); } #endif bIsInputWidgetTransacting = true; } if (const float ScaleKnobValue = ScaleKnob->GetOutputValue(Value); ScaleKnobValue != ScaleValue) { ScaleValue = ScaleKnobValue; SequenceVectorViewer->SetScaleFactor(ScaleValue); } } };
313 Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this]() { if (!bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->BeginTransaction(LOCTEXT("Vectorscope_Scale_Knob_CaptureBegin_Msg", "Set vectorscope Scale value.")); } #endif bIsInputWidgetTransacting = true; } };
327 Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this]() { if (bIsInputWidgetTransacting) { #if WITH_EDITOR if (GEditor) { GEditor->EndTransaction(); } #endif bIsInputWidgetTransacting = false; } else { UE_LOGF(LogAudioWidgets, Warning, "Unmatched vectorscope widget transaction."); } };
345 Записывает в ScaleKnob значение SNew(SAudioRadialSlider) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda) .SliderValue(1.0f)
350 Вызывает ScaleKnob->SetOutputRange(ScaleFactorOutputKnobRange)
351 Вызывает ScaleKnob->SetShowUnitsText(false)
353 Вызывает ScaleKnob->OnValueChanged.BindLambda(OnValueChangedLambda)
```

<a id="sym-596290"></a>

## SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 289 · function

```
SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0602(float Value)
```

Лямбда AST · строки 289–311

```
288 Захват лямбды — [this]
290 Если (ScaleKnob.IsValid())
292   Если (!bIsInputWidgetTransacting)
294     Ветка препроцессора — #if WITH_EDITOR
295       Если (GEditor)
297         Вызывает GEditor->BeginTransaction(LOCTEXT("Vectorscope_Scale_Knob_Changed_Msg", "Set vectorscope Scale value."))
300     Записывает в bIsInputWidgetTransacting значение true
303   Если (const float ScaleKnobValue = ScaleKnob->GetOutputValue(Value); ScaleKnobValue != ScaleValue)
306     Записывает в ScaleValue значение ScaleKnobValue
308     Вызывает SequenceVectorViewer->SetScaleFactor(ScaleValue)
```

<a id="sym-596291"></a>

## SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 314 · function

```
SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0702()
```

Лямбда AST · строки 314–325

```
313 Захват лямбды — [this]
315 Если (!bIsInputWidgetTransacting)
317   Ветка препроцессора — #if WITH_EDITOR
318     Если (GEditor)
320       Вызывает GEditor->BeginTransaction(LOCTEXT("Vectorscope_Scale_Knob_CaptureBegin_Msg", "Set vectorscope Scale value."))
323   Записывает в bIsInputWidgetTransacting значение true
```

<a id="sym-596292"></a>

## SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 328 · function

```
SAudioVectorscopePanelWidget::CreateScaleKnob::__anon3bd1493a0802()
```

Лямбда AST · строки 328–343

```
327 Захват лямбды — [this]
329 Если (bIsInputWidgetTransacting)
331   Ветка препроцессора — #if WITH_EDITOR
332     Если (GEditor)
334       Вызывает GEditor->EndTransaction()
337   Записывает в bIsInputWidgetTransacting значение false
339 Иначе
341   Вызывает UE_LOGF(LogAudioWidgets, Warning, "Unmatched vectorscope widget transaction.")
```

<a id="sym-596293"></a>

## SAudioVectorscopePanelWidget::CreateVectorscopeControls

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 356 · function

```
void SAudioVectorscopePanelWidget::CreateVectorscopeControls()
```

AST · строки 356–360

```
358 Вызывает CreateDisplayPersistenceKnob()
359 Вызывает CreateScaleKnob()
```

<a id="sym-596294"></a>

## SAudioVectorscopePanelWidget::SetGridVisibility

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 362 · function

```
void SAudioVectorscopePanelWidget::SetGridVisibility(const bool InbIsVisible)
```

AST · строки 362–366

```
364 Вызывает ValueGridOverlayXAxis->SetHideGrid(!InbIsVisible)
365 Вызывает ValueGridOverlayYAxis->SetHideGrid(!InbIsVisible)
```

<a id="sym-596295"></a>

## SAudioVectorscopePanelWidget::SetValueGridOverlayMaxNumDivisions

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 368 · function

```
void SAudioVectorscopePanelWidget::SetValueGridOverlayMaxNumDivisions(const uint32 InGridMaxNumDivisions)
```

AST · строки 368–372

```
370 Вызывает ValueGridOverlayXAxis->SetMaxDivisionParameter(InGridMaxNumDivisions)
371 Вызывает ValueGridOverlayYAxis->SetMaxDivisionParameter(InGridMaxNumDivisions)
```

<a id="sym-596296"></a>

## SAudioVectorscopePanelWidget::SetMaxDisplayPersistence

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 374 · function

```
void SAudioVectorscopePanelWidget::SetMaxDisplayPersistence(const float InMaxDisplayPersistenceInMs)
```

AST · строки 374–382

```
376 Записывает в DisplayPersistenceKnobOutputRange.Y значение InMaxDisplayPersistenceInMs
378 Если (DisplayPersistenceKnob.IsValid())
380   Вызывает DisplayPersistenceKnob->SetOutputRange(DisplayPersistenceKnobOutputRange)
```

<a id="sym-596297"></a>

## SAudioVectorscopePanelWidget::SetDisplayPersistence

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 384 · function

```
void SAudioVectorscopePanelWidget::SetDisplayPersistence(const float InDisplayPersistenceInMs)
```

AST · строки 384–390

```
386 Если (DisplayPersistenceKnob.IsValid())
388   Вызывает DisplayPersistenceKnob->SetSliderValue(FMath::GetMappedRangeValueUnclamped(DisplayPersistenceKnobOutputRange, { 0.0, 1.0 }, InDisplayPersistenceInMs))
```

<a id="sym-596298"></a>

## SAudioVectorscopePanelWidget::SetVectorViewerScaleFactor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 392 · function

```
void SAudioVectorscopePanelWidget::SetVectorViewerScaleFactor(const float InScaleFactor)
```

AST · строки 392–400

```
394 Вызывает SequenceVectorViewer->SetScaleFactor(InScaleFactor)
396 Если (ScaleKnob.IsValid())
398   Вызывает ScaleKnob->SetSliderValue(FMath::GetMappedRangeValueUnclamped(ScaleFactorOutputKnobRange, { 0.0, 1.0 }, InScaleFactor))
```

<a id="sym-596299"></a>

## SAudioVectorscopePanelWidget::UpdateValueGridOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 402 · function

```
void SAudioVectorscopePanelWidget::UpdateValueGridOverlayStyle(const FSampledSequenceValueGridOverlayStyle UpdatedStyle)
```

AST · строки 402–406

```
404 Вызывает ValueGridOverlayXAxis->OnStyleUpdated(UpdatedStyle)
405 Вызывает ValueGridOverlayYAxis->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596300"></a>

## SAudioVectorscopePanelWidget::UpdateSequenceVectorViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 408 · function

```
void SAudioVectorscopePanelWidget::UpdateSequenceVectorViewerStyle(const FSampledSequenceVectorViewerStyle UpdatedStyle)
```

AST · строки 408–412

```
410 Вызывает SequenceVectorViewer->OnStyleUpdated(UpdatedStyle)
411 Вызывает BackgroundBorder->SetBorderBackgroundColor(UpdatedStyle.BackgroundColor)
```

<a id="sym-596301"></a>

## SAudioVectorscopePanelWidget::ReceiveSequenceView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SAudioVectorscopePanelWidget.cpp, строка 414 · function

```
void SAudioVectorscopePanelWidget::ReceiveSequenceView(const FFixedSampledSequenceView InData,const uint32 FirstSampleIndex)
```

AST · строки 414–420

```
416 Если (SequenceVectorViewer)
418   Вызывает SequenceVectorViewer->UpdateView(InData.SampleData, InData.NumDimensions)
```

<a id="sym-596302"></a>

## SFixedSampledSequenceRuler::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 11 · function

```
void SFixedSampledSequenceRuler::Construct(const FArguments & InArgs,TSharedRef<IFixedSampledSequenceGridService> InGridService)
```

AST · строки 11–35

```
13 Записывает в GridService значение InGridService
14 Вызывает UpdateGridMetrics()
15 Записывает в DisplayUnit значение InArgs._DisplayUnit
17 Если (InArgs._DisplayPlayhead.IsSet())
19   Записывает в bDisplayPlayhead значение InArgs._DisplayPlayhead.Get()
22 Вызывает check(InArgs._Style)
24 Записывает в HandleColor значение InArgs._Style->HandleColor
25 Записывает в HandleWidth значение InArgs._Style->HandleWidth
26 Записывает в HandleBrush значение InArgs._Style->HandleBrush
27 Записывает в BackgroundColor значение InArgs._Style->BackgroundColor
28 Записывает в BackgroundBrush значение InArgs._Style->BackgroundBrush
29 Записывает в TicksColor значение InArgs._Style->TicksColor
30 Записывает в TicksTextColor значение InArgs._Style->TicksTextColor
31 Записывает в TicksTextFont значение InArgs._Style->TicksTextFont
32 Записывает в DesiredWidth значение InArgs._Style->DesiredWidth
33 Записывает в DesiredHeight значение InArgs._Style->DesiredHeight
34 Записывает в TicksTextOffset значение InArgs._Style->TicksTextOffset
```

<a id="sym-596303"></a>

## SFixedSampledSequenceRuler::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 37 · function

```
FVector2D SFixedSampledSequenceRuler::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-596304"></a>

## SFixedSampledSequenceRuler::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 42 · function

```
int32 SFixedSampledSequenceRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 42–60

```
44 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), &BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetSpecifiedColor())
52 Вызывает DrawRulerTicks(AllottedGeometry, OutDrawElements, LayerId)
54 Если (bDisplayPlayhead)
56   Вызывает DrawPlayheadHandle(AllottedGeometry, OutDrawElements, LayerId)
59 Возвращает LayerId
```

<a id="sym-596305"></a>

## SFixedSampledSequenceRuler::DrawRulerTicks

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 62 · function

```
void SFixedSampledSequenceRuler::DrawRulerTicks(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & LayerId) const
```

AST · строки 62–109

```
64 Объявляет — const double MinorGridXStep = GridMetrics.MajorGridXStep / GridMetrics.NumMinorGridDivisions;
65 Объявляет — const double MajorTickY = AllottedGeometry.Size.Y * 0.25;
66 Объявляет — const double MinorTickY = AllottedGeometry.Size.Y * 0.75;
68 Объявляет — TArray<FVector2D> LinePoints;
69 Вызывает LinePoints.SetNumUninitialized(2)
71 Цикл — for (double CurrentMajorTickX = GridMetrics.FirstMajorTickX; CurrentMajorTickX < AllottedGeometry.Size.X; CurrentMajorTickX += GridMetrics.MajorGridXStep)
73   Объявляет — const double MajorTickX = CurrentMajorTickX;
74   Записывает в LinePoints[0] значение FVector2D(MajorTickX, MajorTickY)
75   Записывает в LinePoints[1] значение FVector2D(MajorTickX, AllottedGeometry.Size.Y)
77   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, TicksColor.GetSpecifiedColor(), false)
86   Цикл — for (int32 MinorTickIndex = 1; MinorTickIndex < GridMetrics.NumMinorGridDivisions; ++MinorTickIndex)
88     Объявляет — const double MinorTickX = MajorTickX + MinorGridXStep * MinorTickIndex;
90     Если (MinorTickX < AllottedGeometry.Size.X)
92       Записывает в LinePoints[0] значение FVector2D(MinorTickX, MinorTickY)
93       Записывает в LinePoints[1] значение FVector2D(MinorTickX, AllottedGeometry.Size.Y)
95       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, TicksColor.GetSpecifiedColor(), false)
106   Объявляет — uint32 TickFrame = FMath::RoundToInt32(MajorTickX / GridMetrics.PixelsPerFrame) + GridMetrics.StartFrame;
107   Вызывает DrawTickTimeString(TickFrame, MajorTickX, MajorTickY, OutDrawElements, LayerId, AllottedGeometry)
```

<a id="sym-596306"></a>

## SFixedSampledSequenceRuler::DrawTickTimeString

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 111 · function

```
void SFixedSampledSequenceRuler::DrawTickTimeString(uint32 TickFrame,const double TickX,const double TickY,FSlateWindowElementList & OutDrawElements,int32 & LayerId,const FGeometry & AllottedGeometry) const
```

AST · строки 111–142

```
113 Объявляет — FString TimeString;
115 Выбор ветви — switch (DisplayUnit)
117   Ветка ESampledSequenceDisplayUnit::Samples
119     Объявляет — uint32 SampleTime = TickFrame;
120     Записывает в TimeString значение FString::Printf(TEXT("%d"), SampleTime)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка ESampledSequenceDisplayUnit::Seconds
124     Записывает в TimeString значение FString::Printf(TEXT("%.3f"), TickFrame / (float) GridMetrics.SampleRate)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Записывает в TimeString значение FString::Printf(TEXT("%.3f"), TickFrame / (float)GridMetrics.SampleRate)
128     Выходит из ближайшего цикла или switch — break;
131 Объявляет — FVector2D TextOffset(TickX + TicksTextOffset, TickY);
133 Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), TimeString, TicksTextFont, ESlateDrawEffect::None, TicksTextColor.GetSpecifiedColor() )
```

<a id="sym-596307"></a>

## SFixedSampledSequenceRuler::MakeContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 144 · function

```
TSharedRef<SWidget> SFixedSampledSequenceRuler::MakeContextMenu()
```

AST · строки 144–159

```
146 Объявляет — const bool bCloseAfterSelection = false;
147 Объявляет — const bool bCloseSelfOnly = false;
148 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, NULL, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get());
149 Вызывает MenuBuilder.BeginSection("Ruler Options", LOCTEXT("RulerOptionsHeading", "Options"))
151 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TimeUnitsSubMenuLabel", "Time Unit"), LOCTEXT("TimeUnitsSubMenuLabelToolTip", "Select the time unit shown by the grid"), FNewMenuDelegate::CreateSP(this, &SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu) )
157 Вызывает MenuBuilder.EndSection()
158 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-596308"></a>

## SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 161 · function

```
void SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu(FMenuBuilder & SubMenuBuilder)
```

AST · строки 161–192

```
163 Вызывает SubMenuBuilder.BeginSection(NAME_None)
165 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("TimeUnitsSubMenuEntry_Seconds", "Seconds"), LOCTEXT("TimeUnitsSubMenuEntry_Seconds", "Seconds"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFixedSampledSequenceRuler::NotifyTimeUnitMenuSelection, ESampledSequenceDisplayUnit::Seconds), FCanExecuteAction::CreateLambda([this] { return DisplayUnit != ESampledSequenceDisplayUnit::Seconds; }), FIsActionChecked::CreateLambda([this] { return DisplayUnit == ESampledSequenceDisplayUnit::Seconds;}) ), NAME_None, EUserInterfaceActionType::ToggleButton )
178 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("TimeUnitsSubMenuEntry_Frames", "Frames"), LOCTEXT("TimeUnitsSubMenuEntry_Frames", "Frames"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFixedSampledSequenceRuler::NotifyTimeUnitMenuSelection, ESampledSequenceDisplayUnit::Samples), FCanExecuteAction::CreateLambda([this] { return DisplayUnit != ESampledSequenceDisplayUnit::Samples; }), FIsActionChecked::CreateLambda([this] { return DisplayUnit == ESampledSequenceDisplayUnit::Samples; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
191 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-596309"></a>

## SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 171 · function

```
SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600102
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Возвращает DisplayUnit != ESampledSequenceDisplayUnit::Seconds
```

<a id="sym-596310"></a>

## SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 172 · function

```
SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600202
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this]
172 Возвращает DisplayUnit == ESampledSequenceDisplayUnit::Seconds
```

<a id="sym-596311"></a>

## SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 184 · function

```
SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600302
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [this]
184 Возвращает DisplayUnit != ESampledSequenceDisplayUnit::Samples
```

<a id="sym-596312"></a>

## SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 185 · function

```
SFixedSampledSequenceRuler::MakeTimeUnitsSubMenu::__anona7a679600402
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — [this]
185 Возвращает DisplayUnit == ESampledSequenceDisplayUnit::Samples
```

<a id="sym-596313"></a>

## SFixedSampledSequenceRuler::NotifyTimeUnitMenuSelection

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 194 · function

```
void SFixedSampledSequenceRuler::NotifyTimeUnitMenuSelection(const ESampledSequenceDisplayUnit SelectedDisplayUnit) const
```

AST · строки 194–205

```
196 Если (SelectedDisplayUnit == DisplayUnit)
198   Завершает вызов без значения
201 Если (OnTimeUnitMenuSelection.IsBound())
203   Вызывает OnTimeUnitMenuSelection.Broadcast(SelectedDisplayUnit)
```

<a id="sym-596314"></a>

## SFixedSampledSequenceRuler::UpdateGridMetrics

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 207 · function

```
void SFixedSampledSequenceRuler::UpdateGridMetrics()
```

AST с фрагментами · строки 207–211

```
209 Вызывает check(GridService)
210 Записывает в GridMetrics значение GridService->GetGridMetrics()
```

<a id="sym-596315"></a>

## SFixedSampledSequenceRuler::UpdateDisplayUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 213 · function

```
void SFixedSampledSequenceRuler::UpdateDisplayUnit(const ESampledSequenceDisplayUnit InDisplayUnit)
```

Выполняет присваивание DisplayUnit из InDisplayUnit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в DisplayUnit значение InDisplayUnit
```

<a id="sym-596316"></a>

## SFixedSampledSequenceRuler::SetPlayheadPosition

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 218 · function

```
void SFixedSampledSequenceRuler::SetPlayheadPosition(const float InNewPosition)
```

Выполняет присваивание PlayheadPosition из InNewPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в PlayheadPosition значение InNewPosition
```

<a id="sym-596317"></a>

## SFixedSampledSequenceRuler::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 223 · function

```
void SFixedSampledSequenceRuler::OnStyleUpdated(const FFixedSampleSequenceRulerStyle UpdatedStyle)
```

AST · строки 223–236

```
225 Записывает в HandleColor значение UpdatedStyle.HandleColor
226 Записывает в HandleWidth значение UpdatedStyle.HandleWidth
227 Записывает в HandleBrush значение UpdatedStyle.HandleBrush
228 Записывает в BackgroundColor значение UpdatedStyle.BackgroundColor
229 Записывает в BackgroundBrush значение UpdatedStyle.BackgroundBrush
230 Записывает в TicksColor значение UpdatedStyle.TicksColor
231 Записывает в TicksTextColor значение UpdatedStyle.TicksTextColor
232 Записывает в TicksTextFont значение UpdatedStyle.TicksTextFont
233 Записывает в DesiredWidth значение UpdatedStyle.DesiredWidth
234 Записывает в DesiredHeight значение UpdatedStyle.DesiredHeight
235 Записывает в TicksTextOffset значение UpdatedStyle.TicksTextOffset
```

<a id="sym-596318"></a>

## SFixedSampledSequenceRuler::LaunchContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 238 · function

```
FReply SFixedSampledSequenceRuler::LaunchContextMenu()
```

AST · строки 238–242

```
240 Вызывает FSlateApplication::Get().PushMenu(AsShared(), FWidgetPath(), MakeContextMenu(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
241 Возвращает FReply::Handled()
```

<a id="sym-596319"></a>

## SFixedSampledSequenceRuler::SetPlayheadVisible

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 244 · function

```
void SFixedSampledSequenceRuler::SetPlayheadVisible(bool Enable)
```

Выполняет присваивание bDisplayPlayhead из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в bDisplayPlayhead значение Enable
```

<a id="sym-596320"></a>

## SFixedSampledSequenceRuler::DrawPlayheadHandle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceRuler.cpp, строка 249 · function

```
void SFixedSampledSequenceRuler::DrawPlayheadHandle(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & LayerId) const
```

AST · строки 249–265

```
251 Объявляет — const float WindowWidth = AllottedGeometry.Size.X;
252 Объявляет — const float PlayheadCenter = PlayheadPosition;
253 Объявляет — const float HandleStart = PlayheadCenter - HandleWidth / 2;
254 Объявляет — const float HandleEnd = HandleStart + HandleWidth;
255 Объявляет — FPaintGeometry HandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleEnd - HandleStart, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(HandleStart, 0)));
256 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, HandleGeometry, &HandleBrush, ESlateDrawEffect::None, HandleColor.GetSpecifiedColor() )
264 Операция — ++LayerId
```

<a id="sym-596321"></a>

## SFixedSampledSequenceVectorViewer::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 9 · function

```
void SFixedSampledSequenceVectorViewer::Construct(const FArguments & InArgs,TArrayView<const float> InSampleData,const uint8 InNumChannels)
```

AST · строки 9–21

```
11 Вызывает UpdateView(InSampleData, InNumChannels)
13 Вызывает check(InArgs._Style)
15 Записывает в DrawingParams значение InArgs._SequenceDrawingParams
17 Записывает в LineColor значение InArgs._Style->LineColor
18 Записывает в LineThickness значение InArgs._Style->LineThickness
20 Записывает в ScaleFactor значение InArgs._ScaleFactor
```

<a id="sym-596322"></a>

## SFixedSampledSequenceVectorViewer::UpdateView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 23 · function

```
void SFixedSampledSequenceVectorViewer::UpdateView(TArrayView<const float> InSampleData,const uint8 InNumChannels)
```

AST · строки 23–28

```
25 Записывает в SampleData значение InSampleData
26 Записывает в NumChannels значение InNumChannels
27 Записывает в bForceRedraw значение true
```

<a id="sym-596323"></a>

## SFixedSampledSequenceVectorViewer::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 30 · function

```
FVector2D SFixedSampledSequenceVectorViewer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-596324"></a>

## SFixedSampledSequenceVectorViewer::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 35 · function

```
int32 SFixedSampledSequenceVectorViewer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 35–85

```
43 Вызывает check(NumChannels > 0)
45 Объявляет — TArray<FVector2D> PointsToDraw;
47 Вызывает PointsToDraw.Reserve(SampleData.Num() / NumChannels)
49 Объявляет — const float MaxScaleFactor = DrawingParams.MaxSequenceHeightRatio * 0.5f;
50 Объявляет — const float FinalScaleFactor = ScaleFactor * MaxScaleFactor;
52 Объявляет — const FScale2D Scale(AllottedGeometry.GetLocalSize() * FVector2D(FinalScaleFactor, -FinalScaleFactor));
53 Объявляет — const FVector2D Translation(AllottedGeometry.GetLocalSize().X / 2.0, AllottedGeometry.GetLocalSize().Y / 2.0);
55 Объявляет — const FTransform2D PointsTransform(Scale, Translation);
57 Если (NumChannels == 1)
59   Цикл — for (int32 Index = 0; Index < SampleData.Num(); ++Index)
61     Вызывает PointsToDraw.Add(PointsTransform.TransformPoint(FVector2D(SampleData[Index], 0.0)))
64 Иначе
67   Цикл — for (int32 Index = 0; Index < SampleData.Num() - NumChannels + 1; Index += NumChannels)
69     Вызывает PointsToDraw.Add(PointsTransform.TransformPoint(FVector2D(SampleData[Index], SampleData[Index + 1])))
73 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), PointsToDraw, ESlateDrawEffect::None, LineColor, true, LineThickness)
82 Операция — ++LayerId
84 Возвращает LayerId
```

<a id="sym-596325"></a>

## SFixedSampledSequenceVectorViewer::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 87 · function

```
void SFixedSampledSequenceVectorViewer::OnStyleUpdated(const FSampledSequenceVectorViewerStyle UpdatedStyle)
```

AST · строки 87–91

```
89 Записывает в LineColor значение UpdatedStyle.LineColor
90 Записывает в LineThickness значение UpdatedStyle.LineThickness
```

<a id="sym-596326"></a>

## SFixedSampledSequenceVectorViewer::SetScaleFactor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceVectorViewer.cpp, строка 93 · function

```
void SFixedSampledSequenceVectorViewer::SetScaleFactor(const float InScaleFactor)
```

Выполняет присваивание ScaleFactor из InScaleFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в ScaleFactor значение InScaleFactor
```

<a id="sym-596327"></a>

## SFixedSampledSequenceViewer::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 5 · function

```
void SFixedSampledSequenceViewer::Construct(const FArguments & InArgs,TArrayView<const float> InSampleData,const uint8 InNumChannels,TSharedRef<IFixedSampledSequenceGridService> InGridService)
```

AST · строки 5–26

```
7 Записывает в GridService значение InGridService
8 Вызывает UpdateView(InSampleData, InNumChannels)
10 Записывает в DrawingParams значение InArgs._SequenceDrawingParams
11 Записывает в bHideBackground значение InArgs._HideBackground
12 Записывает в bHideGrid значение InArgs._HideGrid
14 Вызывает check(InArgs._Style)
15 Записывает в SequenceColor значение InArgs._Style->SequenceColor
16 Записывает в MajorGridLineColor значение InArgs._Style->MajorGridLineColor
17 Записывает в MinorGridLineColor значение InArgs._Style->MinorGridLineColor
18 Записывает в BackgroundColor значение InArgs._Style->SequenceBackgroundColor
19 Записывает в BackgroundBrush значение InArgs._Style->BackgroundBrush
20 Записывает в DesiredWidth значение InArgs._Style->DesiredWidth
21 Записывает в DesiredHeight значение InArgs._Style->DesiredHeight
22 Записывает в SampleMarkersSize значение InArgs._Style->SampleMarkersSize
23 Записывает в SequenceLineThickness значение InArgs._Style->SequenceLineThickness
24 Записывает в ZeroCrossingLineColor значение InArgs._Style->ZeroCrossingLineColor
25 Записывает в ZeroCrossingLineThickness значение InArgs._Style->ZeroCrossingLineThickness
```

<a id="sym-596328"></a>

## SFixedSampledSequenceViewer::UpdateView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 28 · function

```
void SFixedSampledSequenceViewer::UpdateView(TArrayView<const float> InSampleData,const uint8 InNumChannels)
```

AST · строки 28–36

```
30 Вызывает UpdateGridMetrics()
32 Записывает в SampleData значение InSampleData
33 Записывает в NumChannels значение InNumChannels
35 Записывает в bForceRedraw значение true
```

<a id="sym-596329"></a>

## SFixedSampledSequenceViewer::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 38 · function

```
int32 SFixedSampledSequenceViewer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 38–153

```
40 Объявляет — float PixelWidth = MyCullingRect.GetSize().X;
42 Если (!bHideBackground)
44   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), &BackgroundBrush, ESlateDrawEffect::None, BackgroundColor.GetSpecifiedColor() )
55 Если (PixelWidth > 0)
57   Если (!bHideGrid)
59     Вызывает DrawGridLines(AllottedGeometry, OutDrawElements, LayerId)
62   Если (SequenceDrawMode == ESequenceDrawMode::BinnedPeaks)
64     Объявляет — TArray<FVector2D> BinDrawPoints;
65     Вызывает BinDrawPoints.SetNumUninitialized(2)
67     Цикл — for (int32 i = 0; i < CachedBinsDrawCoordinates.Num(); ++i)
69       Записывает в BinDrawPoints[0] значение CachedBinsDrawCoordinates[i].A
70       Записывает в BinDrawPoints[1] значение CachedBinsDrawCoordinates[i].B
72       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BinDrawPoints, ESlateDrawEffect::None, SequenceColor.GetSpecifiedColor(), true, SequenceLineThickness )
83       Объявляет — const int32 NextBinCoordinates = i + NumChannels;
85       Если (NextBinCoordinates < CachedBinsDrawCoordinates.Num())
87         Записывает в BinDrawPoints[0] значение CachedBinsDrawCoordinates[i].B
88         Записывает в BinDrawPoints[1] значение CachedBinsDrawCoordinates[NextBinCoordinates].A
90         Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BinDrawPoints, ESlateDrawEffect::None, SequenceColor.GetSpecifiedColor(), true, SequenceLineThickness )
105   Иначе
105     Если (SequenceDrawMode == ESequenceDrawMode::SequenceLine)
107       Объявляет — TArray<FVector2D> SamplesDrawCoordinates;
108       Объявляет — const uint16 NChannels = NumChannels;
110       Цикл — for (uint16 Channel = 0; Channel < NChannels; ++Channel)
112         Цикл — for (int32 SampleIndex = Channel; SampleIndex < CachedSampleDrawCoordinates.Num(); SampleIndex += NChannels)
114           Вызывает SamplesDrawCoordinates.Add(CachedSampleDrawCoordinates[SampleIndex])
116           Объявляет — const FVector2D SampleBoxSize = FVector2D(SampleMarkersSize, SampleMarkersSize);
117           Объявляет — const FVector2D SampleBoxTransform = FVector2D(CachedSampleDrawCoordinates[SampleIndex] - (SampleBoxSize / 2.f));
119           Объявляет — const FPaintGeometry SampleBoxGeometry = AllottedGeometry.ToPaintGeometry( SampleBoxSize, FSlateLayoutTransform(SampleBoxTransform) );
124           Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SampleBoxGeometry, &BackgroundBrush, ESlateDrawEffect::None, SequenceColor.GetSpecifiedColor() )
134         Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), SamplesDrawCoordinates, ESlateDrawEffect::None, SequenceColor.GetSpecifiedColor(), true, SequenceLineThickness )
145         Вызывает SamplesDrawCoordinates.Empty()
149   Операция — ++LayerId
152 Возвращает LayerId
```

<a id="sym-596330"></a>

## SFixedSampledSequenceViewer::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 155 · function

```
FVector2D SFixedSampledSequenceViewer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-596331"></a>

## SFixedSampledSequenceViewer::Tick

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 160 · function

```
void SFixedSampledSequenceViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 160–200

```
162 Объявляет — uint32 DiscretePixelWidth = FMath::FloorToInt(AllottedGeometry.GetLocalSize().X);
163 Если (DiscretePixelWidth <= 0)
165   Завершает вызов без значения
168 Если (DiscretePixelWidth != CachedPixelWidth || bForceRedraw)
170   Записывает в CachedPixelWidth значение DiscretePixelWidth
171   Записывает в CachedPixelHeight значение AllottedGeometry.GetLocalSize().Y
172   Объявляет — const float NumSamplesToDisplay = SampleData.Num() / (float) NumChannels;
173   Записывает в SequenceDrawMode значение NumSamplesToDisplay > CachedPixelWidth ? ESequenceDrawMode::BinnedPeaks : ESequenceDrawMode::SequenceLine
175   Если (SequenceDrawMode == ESequenceDrawMode::BinnedPeaks)
177     Вызывает SampledSequenceDrawingUtils::GroupInterleavedSampledTSIntoMinMaxBins<float>(CachedPeaks, CachedPixelWidth, SampleData.GetData(), SampleData.Num(), GridMetrics.SampleRate, NumChannels)
178     Вызывает SampledSequenceDrawingUtils::GenerateSampleBinsCoordinatesForGeometry(CachedBinsDrawCoordinates, AllottedGeometry, CachedPeaks, NumChannels, DrawingParams)
180   Иначе
182     Вызывает SampledSequenceDrawingUtils::GenerateSequencedSamplesCoordinatesForGeometry(CachedSampleDrawCoordinates, SampleData, AllottedGeometry, NumChannels, GridMetrics, DrawingParams)
185   Записывает в bForceRedraw значение false
187 Иначе
187   Если (CachedPixelHeight != AllottedGeometry.GetLocalSize().Y)
189     Записывает в CachedPixelHeight значение AllottedGeometry.GetLocalSize().Y
191     Если (SequenceDrawMode == ESequenceDrawMode::BinnedPeaks)
193       Вызывает SampledSequenceDrawingUtils::GenerateSampleBinsCoordinatesForGeometry(CachedBinsDrawCoordinates, AllottedGeometry, CachedPeaks, NumChannels, DrawingParams)
195     Иначе
197       Вызывает SampledSequenceDrawingUtils::GenerateSequencedSamplesCoordinatesForGeometry(CachedSampleDrawCoordinates, SampleData, AllottedGeometry, NumChannels, GridMetrics, DrawingParams)
```

<a id="sym-596332"></a>

## SFixedSampledSequenceViewer::DrawGridLines

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 202 · function

```
void SFixedSampledSequenceViewer::DrawGridLines(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & LayerId) const
```

AST · строки 202–266

```
204 Объявляет — TArray<FVector2D> LinePoints;
205 Вызывает LinePoints.SetNumUninitialized(2)
207 Объявляет — const double MinorGridXStep = GridMetrics.MajorGridXStep / GridMetrics.NumMinorGridDivisions;
209 Цикл — for (double CurrentMajorLineX = GridMetrics.FirstMajorTickX; CurrentMajorLineX < AllottedGeometry.Size.X; CurrentMajorLineX += GridMetrics.MajorGridXStep)
211   Объявляет — const double MajorLineX = CurrentMajorLineX;
213   Записывает в LinePoints[0] значение FVector2D(MajorLineX, 0.f)
214   Записывает в LinePoints[1] значение FVector2D(MajorLineX, AllottedGeometry.Size.Y)
216   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, MajorGridLineColor.GetSpecifiedColor(), false)
225   Цикл — for (int32 MinorLineIndex = 1; MinorLineIndex < GridMetrics.NumMinorGridDivisions; ++MinorLineIndex)
227     Объявляет — const double MinorLineX = MajorLineX + MinorGridXStep * MinorLineIndex;
229     Если (MinorLineX < AllottedGeometry.Size.X)
231       Записывает в LinePoints[0] значение FVector2D(MinorLineX, 0.)
232       Записывает в LinePoints[1] значение FVector2D(MinorLineX, AllottedGeometry.Size.Y)
234       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, MinorGridLineColor.GetSpecifiedColor(), false)
246 Объявляет — const uint16 NChannels = NumChannels;
248 Цикл — for (uint16 Channel = 0; Channel < NChannels; ++Channel)
250   Объявляет — const SampledSequenceDrawingUtils::FDimensionSlot ChannelBoundaries(Channel, NChannels, AllottedGeometry, DrawingParams);
252   Записывает в LinePoints[0] значение FVector2D(0.f, ChannelBoundaries.Center)
253   Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.Size.X, ChannelBoundaries.Center)
255   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, ZeroCrossingLineColor.GetSpecifiedColor(), false, ZeroCrossingLineThickness)
```

<a id="sym-596333"></a>

## SFixedSampledSequenceViewer::UpdateGridMetrics

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 268 · function

```
void SFixedSampledSequenceViewer::UpdateGridMetrics()
```

AST с фрагментами · строки 268–272

```
270 Вызывает check(GridService)
271 Записывает в GridMetrics значение GridService->GetGridMetrics()
```

<a id="sym-596334"></a>

## SFixedSampledSequenceViewer::SetHideGrid

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 274 · function

```
void SFixedSampledSequenceViewer::SetHideGrid(const bool InHideGrid)
```

Выполняет присваивание bHideGrid из InHideGrid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в bHideGrid значение InHideGrid
```

<a id="sym-596335"></a>

## SFixedSampledSequenceViewer::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewer.cpp, строка 279 · function

```
void SFixedSampledSequenceViewer::OnStyleUpdated(const FSampledSequenceViewerStyle UpdatedStyle)
```

AST · строки 279–292

```
281 Записывает в SequenceColor значение UpdatedStyle.SequenceColor
282 Записывает в MajorGridLineColor значение UpdatedStyle.MajorGridLineColor
283 Записывает в MinorGridLineColor значение UpdatedStyle.MinorGridLineColor
284 Записывает в ZeroCrossingLineColor значение UpdatedStyle.ZeroCrossingLineColor
285 Записывает в ZeroCrossingLineThickness значение UpdatedStyle.ZeroCrossingLineThickness
286 Записывает в BackgroundColor значение UpdatedStyle.SequenceBackgroundColor
287 Записывает в BackgroundBrush значение UpdatedStyle.BackgroundBrush
288 Записывает в SampleMarkersSize значение UpdatedStyle.SampleMarkersSize
289 Записывает в SequenceLineThickness значение UpdatedStyle.SequenceLineThickness
290 Записывает в DesiredWidth значение UpdatedStyle.DesiredWidth
291 Записывает в DesiredHeight значение UpdatedStyle.DesiredHeight
```

<a id="sym-596336"></a>

## SFixedSampledSequenceViewerPanel::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 16 · function

```
void SFixedSampledSequenceViewerPanel::Construct(const FArguments & InArgs,const FFixedSampledSequenceView & InData)
```

AST · строки 16–35

```
18 Записывает в DataView значение InData
20 Записывает в DrawingParams значение InArgs._SequenceDrawingParams
21 Записывает в SamplesRulerDisplayUnit значение InArgs._SamplesRulerDisplayUnit
22 Записывает в bHidePlayhead значение InArgs._HidePlayhead.Get()
23 Записывает в bHideSamplesRuler значение InArgs._HideSamplesRuler.Get()
24 Записывает в bHideSamplesGrid значение InArgs._HideSamplesGrid.Get()
25 Записывает в bHideValueGrid значение InArgs._HideValueGrid.Get()
27 Вызывает CreateBackground(InArgs._SequenceViewerStyle)
28 Вызывает CreateGridData(InArgs._SamplesRulerStyle)
29 Вызывает CreateSequenceViewer(SamplesGridData.ToSharedRef(), DataView, InArgs._SequenceViewerStyle)
30 Вызывает CreatePlayheadOverlay(InArgs._PlayheadOverlayStyle)
31 Вызывает CreateSamplesRuler(SamplesGridData.ToSharedRef(), InArgs._SamplesRulerStyle)
32 Вызывает CreateValueGridOverlay(InArgs._ValueGridMaxDivisionParameter, InArgs._ValueGridDivideMode, InArgs._ValueGridLabelGenerator, InArgs._ValueGridStyle)
34 Вызывает CreateLayout()
```

<a id="sym-596337"></a>

## SFixedSampledSequenceViewerPanel::CreateLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 37 · function

```
void SFixedSampledSequenceViewerPanel::CreateLayout()
```

AST · строки 37–93

```
39 Вызывает check(SamplesRuler)
40 Вызывает check(SequenceViewer)
41 Вызывает check(PlayheadOverlay)
42 Вызывает check(ValueGridOverlay)
43 Вызывает check(BackgroundBorder)
45 Объявляет — TSharedPtr<SVerticalBox> MainBox = SNew(SVerticalBox);
47 Если (!bHideSamplesRuler)
49   Операция — MainBox->AddSlot().AutoHeight() [ SamplesRuler.ToSharedRef() ]
55 Объявляет — TSharedPtr<SOverlay> SequenceView = SNew(SOverlay);
57 Операция — SequenceView->AddSlot() [ BackgroundBorder.ToSharedRef() ]
62 Если (!bHideValueGrid)
64   Операция — SequenceView->AddSlot() [ ValueGridOverlay.ToSharedRef() ]
70 Операция — SequenceView->AddSlot() [ SequenceViewer.ToSharedRef() ]
75 Если (!bHidePlayhead)
77   Операция — SequenceView->AddSlot() [ PlayheadOverlay.ToSharedRef() ]
83 Операция — MainBox->AddSlot() [ SequenceView.ToSharedRef() ]
89 Операция — ChildSlot [ MainBox.ToSharedRef() ]
```

<a id="sym-596338"></a>

## SFixedSampledSequenceViewerPanel::CreateSamplesRuler

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 95 · function

```
void SFixedSampledSequenceViewerPanel::CreateSamplesRuler(TSharedRef<FFixedSampledSequenceGridData> InGridData,const FFixedSampleSequenceRulerStyle * RulerStyle)
```

AST с фрагментами · строки 95–101

```
97 Вызывает check(RulerStyle)
98 Записывает в SamplesRuler значение SNew(SFixedSampledSequenceRuler, InGridData).DisplayUnit(SamplesRulerDisplayUnit).Style(RulerStyle).DisplayPlayhead(!bHidePlayhead)
99 Вызывает SamplesGridData->OnGridMetricsUpdated.AddSP(SamplesRuler.ToSharedRef(), &SFixedSampledSequenceRuler::UpdateGridMetrics)
100 Вызывает SamplesRuler->OnTimeUnitMenuSelection.AddSP(this, &SFixedSampledSequenceViewerPanel::UpdateSamplesRulerDisplayUnit)
```

<a id="sym-596339"></a>

## SFixedSampledSequenceViewerPanel::CreatePlayheadOverlay

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 104 · function

```
void SFixedSampledSequenceViewerPanel::CreatePlayheadOverlay(const FPlayheadOverlayStyle * PlayheadOverlayStyle)
```

AST с фрагментами · строки 104–108

```
106 Вызывает check(PlayheadOverlayStyle)
107 Записывает в PlayheadOverlay значение SNew(SPlayheadOverlay).Style(PlayheadOverlayStyle)
```

<a id="sym-596340"></a>

## SFixedSampledSequenceViewerPanel::CreateValueGridOverlay

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 110 · function

```
void SFixedSampledSequenceViewerPanel::CreateValueGridOverlay(const uint32 MaxDivisionParameter,const SampledSequenceValueGridOverlay::EGridDivideMode DivideMode,const TFunction<FText (const double)> & LabelGenerator,const FSampledSequenceValueGridOverlayStyle * ValueGridStyle)
```

AST с фрагментами · строки 110–122

```
112 Вызывает check(ValueGridStyle)
114 Записывает в ValueGridOverlay значение SNew(SSampledSequenceValueGridOverlay) .MaxDivisionParameter(MaxDivisionParameter) .DivideMode(DivideMode) .ValueGridLabelGenerator(LabelGenerator) .Style(ValueGridStyle) .SequenceDrawingParams(DrawingParams) .NumDimensions(DataView.NumDimensions)
```

<a id="sym-596341"></a>

## SFixedSampledSequenceViewerPanel::CreateSequenceViewer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 124 · function

```
void SFixedSampledSequenceViewerPanel::CreateSequenceViewer(TSharedRef<FFixedSampledSequenceGridData> InGridData,const FFixedSampledSequenceView & InData,const FSampledSequenceViewerStyle * ViewerStyle)
```

AST с фрагментами · строки 124–135

```
126 Вызывает check(ViewerStyle)
128 Записывает в SequenceViewer значение SNew(SFixedSampledSequenceViewer, InData.SampleData, InData.NumDimensions, InGridData) .Style(ViewerStyle) .SequenceDrawingParams(DrawingParams) .HideBackground(true) .HideGrid(bHideSamplesGrid)
134 Вызывает SamplesGridData->OnGridMetricsUpdated.AddSP(SequenceViewer.ToSharedRef(), &SFixedSampledSequenceViewer::UpdateGridMetrics)
```

<a id="sym-596342"></a>

## SFixedSampledSequenceViewerPanel::CreateBackground

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 137 · function

```
void SFixedSampledSequenceViewerPanel::CreateBackground(const FSampledSequenceViewerStyle * ViewerStyle)
```

AST с фрагментами · строки 137–144

```
139 Вызывает check(ViewerStyle)
141 Записывает в BackgroundBorder значение SNew(SBorder) .BorderImage(&ViewerStyle->BackgroundBrush) .BorderBackgroundColor(ViewerStyle->SequenceBackgroundColor)
```

<a id="sym-596343"></a>

## SFixedSampledSequenceViewerPanel::CreateGridData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 146 · function

```
void SFixedSampledSequenceViewerPanel::CreateGridData(const FFixedSampleSequenceRulerStyle * RulerStyle)
```

AST с фрагментами · строки 146–151

```
148 Вызывает check(RulerStyle)
150 Записывает в SamplesGridData значение MakeShared<FFixedSampledSequenceGridData>(DataView.SampleData.Num() / DataView.NumDimensions, DataView.SampleRate, RulerStyle->TicksTextFont, RulerStyle->DesiredWidth)
```

<a id="sym-596344"></a>

## SFixedSampledSequenceViewerPanel::ReceiveSequenceView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 153 · function

```
void SFixedSampledSequenceViewerPanel::ReceiveSequenceView(const FFixedSampledSequenceView InData,const uint32 FirstSampleIndex)
```

AST · строки 153–166

```
155 Если (SamplesGridData)
157   Объявляет — const uint32 FirstRenderedFrame = FirstSampleIndex / InData.NumDimensions;
158   Объявляет — const uint32 NumFrames = InData.SampleData.Num() / InData.NumDimensions;
159   Вызывает SamplesGridData->UpdateDisplayRange(TRange<uint32>(FirstRenderedFrame, FirstRenderedFrame + NumFrames))
162 Если (SequenceViewer)
164   Вызывает SequenceViewer->UpdateView(InData.SampleData, InData.NumDimensions)
```

<a id="sym-596345"></a>

## SFixedSampledSequenceViewerPanel::SetPlayheadRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 168 · function

```
void SFixedSampledSequenceViewerPanel::SetPlayheadRatio(const float InRatio)
```

Выполняет присваивание CachedPlayheadRatio из InRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в CachedPlayheadRatio значение InRatio
```

<a id="sym-596346"></a>

## SFixedSampledSequenceViewerPanel::UpdateSequenceViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 173 · function

```
void SFixedSampledSequenceViewerPanel::UpdateSequenceViewerStyle(const FSampledSequenceViewerStyle UpdatedStyle)
```

AST · строки 173–177

```
175 Вызывает check(SequenceViewer)
176 Вызывает SequenceViewer->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596347"></a>

## SFixedSampledSequenceViewerPanel::UpdateRulerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 179 · function

```
void SFixedSampledSequenceViewerPanel::UpdateRulerStyle(const FFixedSampleSequenceRulerStyle UpdatedStyle)
```

AST · строки 179–183

```
181 Вызывает check(SamplesRuler)
182 Вызывает SamplesRuler->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596348"></a>

## SFixedSampledSequenceViewerPanel::UpdatePlayheadOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 185 · function

```
void SFixedSampledSequenceViewerPanel::UpdatePlayheadOverlayStyle(const FPlayheadOverlayStyle UpdatedStyle)
```

AST · строки 185–189

```
187 Вызывает check(PlayheadOverlay)
188 Вызывает PlayheadOverlay->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596349"></a>

## SFixedSampledSequenceViewerPanel::UpdateValueGridOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 191 · function

```
void SFixedSampledSequenceViewerPanel::UpdateValueGridOverlayStyle(const FSampledSequenceValueGridOverlayStyle UpdatedStyle)
```

AST · строки 191–195

```
193 Вызывает check(ValueGridOverlay)
194 Вызывает ValueGridOverlay->OnStyleUpdated(UpdatedStyle)
```

<a id="sym-596350"></a>

## SFixedSampledSequenceViewerPanel::UpdateSamplesRulerDisplayUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 197 · function

```
void SFixedSampledSequenceViewerPanel::UpdateSamplesRulerDisplayUnit(const ESampledSequenceDisplayUnit InDisplayUnit)
```

AST · строки 197–201

```
199 Записывает в SamplesRulerDisplayUnit значение InDisplayUnit
200 Вызывает SamplesRuler->UpdateDisplayUnit(SamplesRulerDisplayUnit)
```

<a id="sym-596351"></a>

## SFixedSampledSequenceViewerPanel::Tick

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 203 · function

```
void SFixedSampledSequenceViewerPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 203–218

```
205 Объявляет — const float PaintedWidth = AllottedGeometry.GetLocalSize().X;
207 Если (PaintedWidth != CachedPixelWidth)
209   Записывает в CachedPixelWidth значение PaintedWidth
211   Если (SamplesGridData)
213     Вызывает SamplesGridData->UpdateGridMetrics(PaintedWidth)
217 Вызывает UpdatePlayheadPosition(PaintedWidth)
```

<a id="sym-596352"></a>

## SFixedSampledSequenceViewerPanel::UpdatePlayheadPosition

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SFixedSampledSequenceViewerPanel.cpp, строка 220 · function

```
void SFixedSampledSequenceViewerPanel::UpdatePlayheadPosition(const float PaintedWidth)
```

AST · строки 220–235

```
222 Объявляет — float PlayheadX = CachedPlayheadRatio * PaintedWidth;
223 Записывает в PlayheadX значение SamplesGridData ? SamplesGridData->SnapPositionToClosestFrame(PlayheadX) : PlayheadX
226 Если (!bHidePlayhead && PlayheadOverlay)
228   Вызывает PlayheadOverlay->SetPlayheadPosition(PlayheadX)
231 Если (!bHideSamplesRuler && SamplesRuler)
233   Вызывает SamplesRuler->SetPlayheadPosition(PlayheadX)
```

<a id="sym-596353"></a>

## SPlayheadOverlay::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 5 · function

```
void SPlayheadOverlay::Construct(const FArguments & InArgs)
```

AST · строки 5–13

```
7 Вызывает check(InArgs._Style)
8 Записывает в PlayheadColor значение InArgs._Style->PlayheadColor
9 Записывает в PlayheadWidth значение InArgs._Style->PlayheadWidth
10 Записывает в DesiredWidth значение InArgs._Style->DesiredWidth
11 Записывает в DesiredHeight значение InArgs._Style->DesiredHeight
12 Записывает в bIsVisible значение true
```

<a id="sym-596354"></a>

## SPlayheadOverlay::SetPlayheadPosition

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 15 · function

```
void SPlayheadOverlay::SetPlayheadPosition(const float InNewPosition)
```

Выполняет присваивание PlayheadPosition из InNewPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в PlayheadPosition значение InNewPosition
```

<a id="sym-596355"></a>

## SPlayheadOverlay::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 20 · function

```
void SPlayheadOverlay::OnStyleUpdated(const FPlayheadOverlayStyle UpdatedStyle)
```

AST · строки 20–26

```
22 Записывает в PlayheadColor значение UpdatedStyle.PlayheadColor
23 Записывает в PlayheadWidth значение UpdatedStyle.PlayheadWidth
24 Записывает в DesiredWidth значение UpdatedStyle.DesiredWidth
25 Записывает в DesiredHeight значение UpdatedStyle.DesiredHeight
```

<a id="sym-596356"></a>

## SPlayheadOverlay::SetPlayheadVisible

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 28 · function

```
void SPlayheadOverlay::SetPlayheadVisible(bool Enable)
```

Выполняет присваивание bIsVisible из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bIsVisible значение Enable
```

<a id="sym-596357"></a>

## SPlayheadOverlay::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 33 · function

```
int32 SPlayheadOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 33–41

```
35 Если (bIsVisible)
37   Записывает в LayerId значение DrawPlayhead(AllottedGeometry, OutDrawElements, LayerId)
40 Возвращает LayerId
```

<a id="sym-596358"></a>

## SPlayheadOverlay::DrawPlayhead

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 43 · function

```
int32 SPlayheadOverlay::DrawPlayhead(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 43–62

```
45 Объявляет — const float PlayHeadX = PlayheadPosition;
47 Объявляет — TArray<FVector2D> LinePoints{ FVector2D(PlayHeadX, 0.0f), FVector2D(PlayHeadX, AllottedGeometry.Size.Y) };
50 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, PlayheadColor.GetSpecifiedColor(), true, PlayheadWidth )
61 Возвращает ++LayerId
```

<a id="sym-596359"></a>

## SPlayheadOverlay::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SPlayheadOverlay.cpp, строка 64 · function

```
FVector2D SPlayheadOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-596360"></a>

## SampledSequenceValueGridOverlayPrivate::__anon7eae9eab0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 11 · function

```
SampledSequenceValueGridOverlayPrivate::__anon7eae9eab0102(const double GridLineValue)
```

Лямбда AST · строки 11–14

```
10 Захват лямбды — []
12 Объявляет — FNumberFormattingOptions DefaultFormatting;
13 Возвращает FText::AsNumber(GridLineValue, &DefaultFormatting)
```

<a id="sym-596361"></a>

## SSampledSequenceValueGridOverlay::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 17 · function

```
void SSampledSequenceValueGridOverlay::Construct(const FArguments & InArgs)
```

AST · строки 17–34

```
19 Вызывает check(InArgs._Style)
21 Записывает в GridSplitMode значение InArgs._DivideMode
22 Записывает в MaxDivisionParameter значение InArgs._MaxDivisionParameter
23 Записывает в OnValueGridLabel значение InArgs._ValueGridLabelGenerator ? InArgs._ValueGridLabelGenerator : SampledSequenceValueGridOverlayPrivate::DefaultLabelGenerator
24 Записывает в NumDimensions значение InArgs._NumDimensions
25 Записывает в DrawingParams значение InArgs._SequenceDrawingParams
26 Записывает в bHideLabels значение InArgs._HideLabels
27 Записывает в bHideGrid значение InArgs._HideGrid
28 Записывает в GridColor значение InArgs._Style->GridColor
29 Записывает в LabelTextFont значение InArgs._Style->LabelTextFont
30 Записывает в LabelTextColor значение InArgs._Style->LabelTextColor
31 Записывает в DesiredWidth значение InArgs._Style->DesiredWidth
32 Записывает в DesiredHeight значение InArgs._Style->DesiredHeight
33 Записывает в GridThickness значение InArgs._Style->GridThickness
```

<a id="sym-596362"></a>

## SSampledSequenceValueGridOverlay::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 36 · function

```
int32 SSampledSequenceValueGridOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 36–113

```
38 Если (bHideGrid && bHideLabels)
40   Возвращает LayerId
43 Объявляет — TArray<FVector2D> LinePoints;
44 Вызывает LinePoints.SetNumUninitialized(2)
45 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
47 Цикл — for (int32 SlotIndex = 0; SlotIndex < CachedGridSlotData.Num(); ++SlotIndex)
49   Объявляет — const SampledSequenceDrawingUtils::FGridData& SlotData = CachedGridSlotData[SlotIndex];
51   Цикл — for (int32 LineIndex = 0; LineIndex < SlotData.DrawCoordinates.Num(); ++LineIndex)
53     Записывает в LinePoints[0] значение SlotData.DrawCoordinates[LineIndex].A
54     Записывает в LinePoints[1] значение SlotData.DrawCoordinates[LineIndex].B
56     Если (!bHideLabels)
58       Объявляет — const FGridLabelData& LabelData = CachedLabelData[SlotIndex];
59       Объявляет — const FVector2D LabelSize = FontMeasureService->Measure(LabelData.LabelTexts[LineIndex], FSlateFontInfo(FAppStyle::GetFontStyle("Regular")));
60       Объявляет — const FSlateLayoutTransform LabelLayoutTransform(1.0f, LabelData.LabelCoordinates[LineIndex]);
61       Объявляет — float LabelRotation = 0.f;
63       Выбор ветви — switch (DrawingParams.Orientation)
65         Ветка SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Horizontal
66           Записывает в LabelRotation значение 0.f
67           Выходит из ближайшего цикла или switch — break;
68         Ветка SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Vertical
69           Записывает в LabelRotation значение 90.f
70         Ветка default
71         Операция — static_assert(static_cast<int32>(SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::COUNT) == 2, "Possible missing switch case coverage for 'ESampledSequenceDrawOrientation'");
72         Выходит из ближайшего цикла или switch — break;
75       Объявляет — const FSlateRenderTransform LabelRotationTransform = FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(LabelRotation)));
78       Объявляет — const FGeometry LabelGeometry = AllottedGeometry.MakeChild( LabelSize, LabelLayoutTransform, LabelRotationTransform, FVector2D(0.0f, 0.0f) );
85       Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, LabelGeometry.ToPaintGeometry(), LabelData.LabelTexts[LineIndex], LabelTextFont, ESlateDrawEffect::None, LabelTextColor.GetSpecifiedColor() )
96     Если (!bHideGrid)
98       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, GridColor.GetSpecifiedColor(), false, GridThickness )
112 Возвращает ++LayerId
```

<a id="sym-596363"></a>

## SSampledSequenceValueGridOverlay::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 115 · function

```
FVector2D SSampledSequenceValueGridOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-596364"></a>

## SSampledSequenceValueGridOverlay::Tick

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 120 · function

```
void SSampledSequenceValueGridOverlay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 120–128

```
122 Если (AllottedGeometry.GetLocalSize() != CachedLocalSize || bForceRedraw)
124   Записывает в CachedLocalSize значение AllottedGeometry.GetLocalSize()
125   Вызывает CacheDrawElements(AllottedGeometry, MaxDivisionParameter)
126   Записывает в bForceRedraw значение false
```

<a id="sym-596365"></a>

## SSampledSequenceValueGridOverlay::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 130 · function

```
void SSampledSequenceValueGridOverlay::OnStyleUpdated(const FSampledSequenceValueGridOverlayStyle UpdatedStyle)
```

AST · строки 130–140

```
132 Записывает в GridColor значение UpdatedStyle.GridColor
133 Записывает в LabelTextFont значение UpdatedStyle.LabelTextFont
134 Записывает в LabelTextColor значение UpdatedStyle.LabelTextColor
135 Записывает в DesiredWidth значение UpdatedStyle.DesiredWidth
136 Записывает в DesiredHeight значение UpdatedStyle.DesiredHeight
137 Записывает в GridThickness значение UpdatedStyle.GridThickness
139 Вызывает ForceRedraw()
```

<a id="sym-596366"></a>

## SSampledSequenceValueGridOverlay::SetLabelGenerator

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 142 · function

```
void SSampledSequenceValueGridOverlay::SetLabelGenerator(TFunction<FText (const double)> InLabelGenerator)
```

AST · строки 142–146

```
144 Записывает в OnValueGridLabel значение InLabelGenerator
145 Вызывает ForceRedraw()
```

<a id="sym-596367"></a>

## SSampledSequenceValueGridOverlay::SetMaxDivisionParameter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 148 · function

```
void SSampledSequenceValueGridOverlay::SetMaxDivisionParameter(const uint32 InDivisionParameter)
```

AST · строки 148–152

```
150 Записывает в MaxDivisionParameter значение InDivisionParameter
151 Вызывает ForceRedraw()
```

<a id="sym-596368"></a>

## SSampledSequenceValueGridOverlay::SetHideLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 154 · function

```
void SSampledSequenceValueGridOverlay::SetHideLabels(const bool InHideLabels)
```

AST · строки 154–158

```
156 Записывает в bHideLabels значение InHideLabels
157 Вызывает ForceRedraw()
```

<a id="sym-596369"></a>

## SSampledSequenceValueGridOverlay::SetHideGrid

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 160 · function

```
void SSampledSequenceValueGridOverlay::SetHideGrid(const bool InHideGrid)
```

AST · строки 160–164

```
162 Записывает в bHideGrid значение InHideGrid
163 Вызывает ForceRedraw()
```

<a id="sym-596370"></a>

## SSampledSequenceValueGridOverlay::ForceRedraw

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 166 · function

```
void SSampledSequenceValueGridOverlay::ForceRedraw()
```

Выполняет присваивание bForceRedraw из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в bForceRedraw значение true
```

<a id="sym-596371"></a>

## SSampledSequenceValueGridOverlay::CacheDrawElements

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 171 · function

```
void SSampledSequenceValueGridOverlay::CacheDrawElements(const FGeometry & AllottedGeometry,const uint32 InDivisionParameter)
```

AST · строки 171–204

```
173 Выбор ветви — switch (GridSplitMode)
175   Ветка SampledSequenceValueGridOverlay::EGridDivideMode::EvenSplit
176     Вызывает SampledSequenceDrawingUtils::GenerateEvenlySplitGridForGeometry(CachedGridSlotData, AllottedGeometry, NumDimensions, InDivisionParameter, DrawingParams)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка SampledSequenceValueGridOverlay::EGridDivideMode::MidSplit
179     Вызывает SampledSequenceDrawingUtils::GenerateMidpointSplitGridForGeometry(CachedGridSlotData, AllottedGeometry, NumDimensions, InDivisionParameter, DrawingParams)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
182   Операция — static_assert(static_cast<int32>(SampledSequenceValueGridOverlay::EGridDivideMode::COUNT) == 2, "Possible missing switch case coverage for 'ValueGridOverlay::EGridDivideMode'");
183   Выходит из ближайшего цикла или switch — break;
186 Если (bHideLabels)
188   Завершает вызов без значения
191 Выбор ветви — switch (DrawingParams.Orientation)
193   Ветка SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Horizontal
194     Вызывает GenerateHorizontalGridLabels(InDivisionParameter, AllottedGeometry)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Vertical
197     Вызывает GenerateVerticalGridLabels(InDivisionParameter, AllottedGeometry)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200   Операция — static_assert(static_cast<int32>(SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::COUNT) == 2, "Possible missing switch case coverage for 'ESampledSequenceDrawOrientation'");
201   Выходит из ближайшего цикла или switch — break;
203 Завершает вызов без значения
```

<a id="sym-596372"></a>

## SSampledSequenceValueGridOverlay::GenerateVerticalGridLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 206 · function

```
void SSampledSequenceValueGridOverlay::GenerateVerticalGridLabels(const uint32 InDivisionParameter,const FGeometry & AllottedGeometry)
```

AST · строки 206–244

```
208 Вызывает CachedLabelData.Empty()
209 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
211 Цикл — for (int32 SlotIndex = 0; SlotIndex < CachedGridSlotData.Num(); ++SlotIndex)
213   Объявляет — FGridLabelData LabelData;
214   Объявляет — const SampledSequenceDrawingUtils::FGridData& SlotData = CachedGridSlotData[SlotIndex];
216   Цикл — for (int32 LineIndex = 0; LineIndex < SlotData.DrawCoordinates.Num(); ++LineIndex)
218     Объявляет — FText LabelText = OnValueGridLabel(SlotData.PositionRatios[LineIndex]);
219     Объявляет — const FVector2D TextSize = FontMeasureService->Measure(LabelText, LabelTextFont);
220     Объявляет — const FVector2D& DrawCoordinate = SlotData.DrawCoordinates[LineIndex].A;
222     Объявляет — const float TextX = SlotData.PositionRatios[LineIndex] <= 0.5 ? DrawCoordinate.X + LabelToGridPixelDistance + TextSize.Y : DrawCoordinate.X - LabelToGridPixelDistance;
223     Объявляет — const FVector2D TextOffset = FVector2D(TextX, DrawCoordinate.Y + LabelToGridPixelDistance);
225     Если (SlotData.DrawCoordinates.Num() > 1)
227       Объявляет — const int32 ComparedSlotIndex = LineIndex == SlotData.DrawCoordinates.Num() - 1 ? LineIndex - 1 : LineIndex + 1;
228       Объявляет — const float GridLinesSpacing = FMath::Abs(DrawCoordinate.X - SlotData.DrawCoordinates[ComparedSlotIndex].A.X);
230       Если (GridLinesSpacing < TextSize.Y * 2 && InDivisionParameter != 0)
232         Объявляет — const float NewDivisionParameter = FMath::Clamp(InDivisionParameter - 1, 0, MaxDivisionParameter);
233         Вызывает CacheDrawElements(AllottedGeometry, NewDivisionParameter)
234         Завершает вызов без значения
238     Вызывает LabelData.LabelTexts.Emplace(LabelText)
239     Вызывает LabelData.LabelCoordinates.Emplace(TextOffset)
242   Вызывает CachedLabelData.Emplace(LabelData)
```

<a id="sym-596373"></a>

## SSampledSequenceValueGridOverlay::GenerateHorizontalGridLabels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SSampledSequenceValueGridOverlay.cpp, строка 246 · function

```
void SSampledSequenceValueGridOverlay::GenerateHorizontalGridLabels(const uint32 InDivisionParameter,const FGeometry & AllottedGeometry)
```

AST · строки 246–284

```
248 Вызывает CachedLabelData.Empty()
249 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
251 Цикл — for (int32 SlotIndex = 0; SlotIndex < CachedGridSlotData.Num(); ++SlotIndex)
253   Объявляет — FGridLabelData LabelData;
254   Объявляет — const SampledSequenceDrawingUtils::FGridData& SlotData = CachedGridSlotData[SlotIndex];
256   Цикл — for (int32 LineIndex = 0; LineIndex < SlotData.DrawCoordinates.Num(); ++LineIndex)
258     Объявляет — FText LabelText = OnValueGridLabel(SlotData.PositionRatios[LineIndex]);
259     Объявляет — const FVector2D TextSize = FontMeasureService->Measure(LabelText, LabelTextFont);
260     Объявляет — const FVector2D& DrawCoordinate = SlotData.DrawCoordinates[LineIndex].A;
262     Объявляет — const float TextY = SlotData.PositionRatios[LineIndex] <= 0.5 ? DrawCoordinate.Y + LabelToGridPixelDistance : DrawCoordinate.Y - TextSize.Y - LabelToGridPixelDistance;
263     Объявляет — const FVector2D TextOffset = FVector2D(DrawCoordinate.X + LabelToGridPixelDistance, TextY);
265     Если (SlotData.DrawCoordinates.Num() > 1)
267       Объявляет — const int32 ComparedSlotIndex = LineIndex == SlotData.DrawCoordinates.Num() - 1 ? LineIndex - 1 : LineIndex + 1;
268       Объявляет — const float GridLinesSpacing = FMath::Abs(DrawCoordinate.Y - SlotData.DrawCoordinates[ComparedSlotIndex].A.Y);
270       Если (GridLinesSpacing < TextSize.Y * 2 && InDivisionParameter != 0)
272         Объявляет — const float NewDivisionParameter = FMath::Clamp(InDivisionParameter - 1, 0, MaxDivisionParameter);
273         Вызывает CacheDrawElements(AllottedGeometry, NewDivisionParameter)
274         Завершает вызов без значения
278     Вызывает LabelData.LabelTexts.Emplace(LabelText)
279     Вызывает LabelData.LabelCoordinates.Emplace(TextOffset)
282   Вызывает CachedLabelData.Emplace(LabelData)
```

<a id="sym-596374"></a>

## STriggerThresholdLineWidget::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/STriggerThresholdLineWidget.cpp, строка 5 · function

```
void STriggerThresholdLineWidget::Construct(const FArguments & InArgs)
```

AST · строки 5–11

```
7 Записывает в TriggerThreshold значение InArgs._TriggerThreshold
8 Записывает в LineColor значение InArgs._Style->LineColor
10 Записывает в DrawingParams значение InArgs._SequenceDrawingParams
```

<a id="sym-596375"></a>

## STriggerThresholdLineWidget::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/STriggerThresholdLineWidget.cpp, строка 13 · function

```
int32 STriggerThresholdLineWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 13–36

```
21 Объявляет — const SampledSequenceDrawingUtils::FDimensionSlot DimensionSlot(0, 1, AllottedGeometry, DrawingParams);
23 Объявляет — const FVector2D TriggerThresholdRange(-1.0, 1.0);
24 Объявляет — const FVector2D DrawingAreaRange(DimensionSlot.Bottom, DimensionSlot.Top);
26 Объявляет — const double TriggerThresholdMappedValue = FMath::GetMappedRangeValueUnclamped(TriggerThresholdRange, DrawingAreaRange, TriggerThreshold);
28 Объявляет — const FVector2D StartLinePoint(0.0, TriggerThresholdMappedValue);
29 Объявляет — const FVector2D EndLinePoint(AllottedGeometry.GetLocalSize().X, TriggerThresholdMappedValue);
31 Объявляет — const TArray<FVector2D> TriggerLine({ StartLinePoint, EndLinePoint });
33 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), TriggerLine, ESlateDrawEffect::None, LineColor, true, 1.0f)
35 Возвращает LayerId
```

<a id="sym-596376"></a>

## STriggerThresholdLineWidget::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/STriggerThresholdLineWidget.cpp, строка 38 · function

```
FVector2D STriggerThresholdLineWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FVector2D()
```

<a id="sym-596377"></a>

## STriggerThresholdLineWidget::OnStyleUpdated

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/STriggerThresholdLineWidget.cpp, строка 43 · function

```
void STriggerThresholdLineWidget::OnStyleUpdated(const FTriggerThresholdLineStyle UpdatedStyle)
```

Выполняет присваивание LineColor из UpdatedStyle.LineColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в LineColor значение UpdatedStyle.LineColor
```

<a id="sym-596378"></a>

## STriggerThresholdLineWidget::SetTriggerThreshold

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/STriggerThresholdLineWidget.cpp, строка 48 · function

```
void STriggerThresholdLineWidget::SetTriggerThreshold(float InTriggerThreshold)
```

Выполняет присваивание TriggerThreshold из InTriggerThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в TriggerThreshold значение InTriggerThreshold
```

<a id="sym-596379"></a>

## SampledSequenceDrawingUtilsPrivate::DivideLineIteratively

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 9 · function

```
void SampledSequenceDrawingUtilsPrivate::DivideLineIteratively(const float StartPoint,const float EndPoint,int32 Depth,TArray<double> & HalfPoints)
```

AST · строки 9–19

```
11 Объявляет — const double HalfPoint = (StartPoint + EndPoint) / 2.f;
12 Вызывает HalfPoints.Add(HalfPoint)
14 Если (--Depth > 0)
16   Вызывает SampledSequenceDrawingUtilsPrivate::DivideLineIteratively(StartPoint, HalfPoint, Depth, HalfPoints)
17   Вызывает SampledSequenceDrawingUtilsPrivate::DivideLineIteratively(HalfPoint, EndPoint, Depth, HalfPoints)
```

<a id="sym-596380"></a>

## SampledSequenceDrawingUtilsPrivate::GenerateGridDataFromMidPoints

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 21 · function

```
void SampledSequenceDrawingUtilsPrivate::GenerateGridDataFromMidPoints(const uint16 NDimensions,const FGeometry & InAllottedGeometry,const SampledSequenceDrawingUtils::FSampledSequenceDrawingParams & Params,const TArray<double> & MidPoints,const TArray<float> & MidPointsRatios,TArray<SampledSequenceDrawingUtils::FGridData> & OutGridData)
```

AST · строки 21–41

```
23 Цикл — for (uint16 Dimension = 0; Dimension < NDimensions; ++Dimension)
25   Объявляет — SampledSequenceDrawingUtils::FGridData DimensionGridData;
26   Объявляет — SampledSequenceDrawingUtils::FDimensionSlot DimensionSlot(Dimension, NDimensions, InAllottedGeometry, Params);
28   Цикл — for (int32 PointIndex = 0; PointIndex < MidPoints.Num(); ++PointIndex)
30     Объявляет — const float MidPointCoordinate = MidPoints[PointIndex] + DimensionSlot.Top;
32     Объявляет — FVector2D PointA = Params.Orientation == SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Horizontal ? FVector2D(0, MidPointCoordinate) : FVector2D(MidPointCoordinate, 0);
33     Объявляет — FVector2D PointB = Params.Orientation == SampledSequenceDrawingUtils::ESampledSequenceDrawOrientation::Horizontal ? FVector2D(InAllottedGeometry.GetLocalSize().X, MidPointCoordinate) : FVector2D(MidPointCoordinate, InAllottedGeometry.GetLocalSize().Y);
35     Вызывает DimensionGridData.DrawCoordinates.Add({ PointA, PointB })
36     Вызывает DimensionGridData.PositionRatios.Add(MidPointsRatios[PointIndex])
39   Вызывает OutGridData.Add(DimensionGridData)
```

<a id="sym-596381"></a>

## SampledSequenceDrawingUtils::FDimensionSlot::FDimensionSlot

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 44 · function

```
SampledSequenceDrawingUtils::FDimensionSlot::FDimensionSlot(const uint16 DimensionToDraw,const uint16 TotalNumDimensions,const FGeometry & InAllottedGeometry,const FSampledSequenceDrawingParams & Params)
```

Границы Ctags с фрагментами · строки 44–59

```
46 Вызывает check(TotalNumDimensions > 0)
48 Объявляет — const float& GeometryLength = Params.Orientation == ESampledSequenceDrawOrientation::Horizontal ? InAllottedGeometry.GetLocalSize().Y : InAllottedGeometry.GetLocalSize().X;
50 Объявляет — const double FullSlotHeight = GeometryLength / TotalNumDimensions;
51 Объявляет — const double MarginedTop = (FullSlotHeight * DimensionToDraw) + Params.DimensionSlotMargin;
52 Записывает в Height значение FMath::Clamp(FullSlotHeight - (Params.DimensionSlotMargin * 2), FullSlotHeight * Params.MinSequenceHeightRatio, FullSlotHeight)
53 Объявляет — const double MarginedBottom = MarginedTop + Height;
55 Записывает в Center значение MarginedTop + ((MarginedBottom - MarginedTop) / 2.f)
56 Обновляет Height операцией *= с Params.MaxSequenceHeightRatio
57 Записывает в Top значение Center - Height / 2
58 Записывает в Bottom значение Center + Height / 2
```

<a id="sym-596382"></a>

## SampledSequenceDrawingUtils::GenerateSampleBinsCoordinatesForGeometry

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 61 · function

```
void SampledSequenceDrawingUtils::GenerateSampleBinsCoordinatesForGeometry(TArray<F2DLineCoordinates> & OutDrawCoordinates,const FGeometry & InAllottedGeometry,const TArray<TRange<float>> & InSampleBins,const uint16 NDimensions,const FSampledSequenceDrawingParams Params)
```

AST · строки 61–105

```
63 Если (!ensure(NDimensions != 0))
65   Завершает вызов без значения
68 Объявляет — const uint32 PixelWidth = FMath::FloorToInt(InAllottedGeometry.GetLocalSize().X);
69 Вызывает check(PixelWidth * NDimensions == InSampleBins.Num())
71 Объявляет — const FDimensionSlot SampleSlotForScale(0, NDimensions, InAllottedGeometry, Params);
72 Объявляет — const float HeightScale = SampleSlotForScale.Height / (2.f * Params.MaxDisplayedValue) * Params.VerticalZoomFactor;
74 Вызывает OutDrawCoordinates.SetNumUninitialized(InSampleBins.Num())
75 Объявляет — F2DLineCoordinates* OutCoordinatesData = OutDrawCoordinates.GetData();
77 Цикл — for (uint16 Channel = 0; Channel < NDimensions; ++Channel)
79   Объявляет — const FDimensionSlot ChannelBoundaries(Channel, NDimensions, InAllottedGeometry, Params);
81   Цикл — for (uint32 Pixel = 0; Pixel < PixelWidth; ++Pixel)
83     Объявляет — uint32 PeakIndex = Pixel * NDimensions + Channel;
84     Объявляет — const TRange<float>& MinMaxBin = InSampleBins[PeakIndex];
86     Объявляет — const float SampleMaxScaled = MinMaxBin.GetUpperBoundValue() * HeightScale;
87     Объявляет — const float SampleMinScaled = MinMaxBin.GetLowerBoundValue() * HeightScale;
89     Объявляет — float Top = FMath::Max(ChannelBoundaries.Center - SampleMaxScaled, ChannelBoundaries.Top);
90     Объявляет — float Bottom = FMath::Min(ChannelBoundaries.Center - SampleMinScaled, ChannelBoundaries.Bottom);
92     Объявляет — const bool bResizeBin = FMath::Abs(Top - Bottom) < Params.MinScaledBinValue;
94     Если (bResizeBin)
96       Объявляет — const float MinHeightHalfSize = Params.MinScaledBinValue / 2.f;
97       Записывает в Top значение Top <= Bottom ? Top - MinHeightHalfSize : Top + MinHeightHalfSize
98       Записывает в Bottom значение Top <= Bottom ? Bottom + MinHeightHalfSize : Top - MinHeightHalfSize
101     Записывает в OutCoordinatesData[PeakIndex].A значение FVector2D(Pixel, Top)
102     Записывает в OutCoordinatesData[PeakIndex].B значение FVector2D(Pixel, Bottom)
```

<a id="sym-596383"></a>

## SampledSequenceDrawingUtils::GenerateSequencedSamplesCoordinatesForGeometry

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 107 · function

```
void SampledSequenceDrawingUtils::GenerateSequencedSamplesCoordinatesForGeometry(TArray<FVector2D> & OutDrawCoordinates,TArrayView<const float> InSampleData,const FGeometry & InAllottedGeometry,const uint16 NDimensions,const FFixedSampledSequenceGridMetrics InGridMetrics,const FSampledSequenceDrawingParams Params)
```

AST · строки 107–152

```
109 Вызывает OutDrawCoordinates.Empty()
111 Если (!ensure(NDimensions != 0))
113   Завершает вызов без значения
116 Объявляет — const uint32 NumFramesToDisplay = InSampleData.Num() / NDimensions;
118 Объявляет — TArray<FDimensionSlot> ChannelSlotsBoundaries;
120 Цикл — for (uint16 Channel = 0; Channel < NDimensions; ++Channel)
122   Вызывает ChannelSlotsBoundaries.Emplace(Channel, NDimensions, InAllottedGeometry, Params)
125 Объявляет — uint32 FrameIndex = 0;
126 Объявляет — const float XDrawMargin = InAllottedGeometry.Size.X + InGridMetrics.PixelsPerFrame;
128 Цикл — for (double FrameX = InGridMetrics.FirstMajorTickX; FrameX < XDrawMargin; FrameX += InGridMetrics.PixelsPerFrame)
130   Объявляет — const double XRatio = FrameX / InAllottedGeometry.Size.X;
132   Если (FrameX >= 0 && FrameIndex < NumFramesToDisplay)
134     Цикл — for (uint16 Channel = 0; Channel < NDimensions; ++Channel)
136       Объявляет — const FDimensionSlot& ChannelBoundaries = ChannelSlotsBoundaries[Channel];
137       Объявляет — const uint32 SampleIndex = FrameIndex * NDimensions + Channel;
138       Объявляет — const float SampleValue = InSampleData[SampleIndex];
140       Объявляет — const float SampleValueRatio = SampleValue / Params.MaxDisplayedValue * Params.VerticalZoomFactor;
141       Объявляет — const float HeightRatio = SampleValueRatio * ChannelBoundaries.Height / 2.f;
142       Объявляет — const float SampleY = FMath::Clamp(ChannelBoundaries.Center - HeightRatio, ChannelBoundaries.Top, ChannelBoundaries.Bottom);
144       Объявляет — const FVector2D SampleCoordinates(FrameX, SampleY);
146       Вызывает OutDrawCoordinates.Add(SampleCoordinates)
149     Операция — FrameIndex++
```

<a id="sym-596384"></a>

## SampledSequenceDrawingUtils::GenerateEvenlySplitGridForGeometry

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 154 · function

```
void SampledSequenceDrawingUtils::GenerateEvenlySplitGridForGeometry(TArray<FGridData> & OutGridData,const FGeometry & InAllottedGeometry,const uint16 NDimensions,const uint32 NumGridDivisions,const FSampledSequenceDrawingParams Params)
```

AST · строки 154–169

```
156 Если (!ensure(NDimensions != 0))
158   Завершает вызов без значения
161 Вызывает OutGridData.Empty()
163 Объявляет — FDimensionSlot FirstDimensionSlot(0, NDimensions, InAllottedGeometry, Params);
164 Объявляет — TArray<double> MidPoints;
165 Объявляет — TArray<float> MidPointsRatios;
166 Вызывает SampledSequenceDrawingUtils::GenerateEvenlySplitGridForLine(MidPoints, MidPointsRatios, FirstDimensionSlot.Height, NumGridDivisions)
167 Вызывает SampledSequenceDrawingUtilsPrivate::GenerateGridDataFromMidPoints(NDimensions, InAllottedGeometry, Params, MidPoints, MidPointsRatios, OutGridData)
```

<a id="sym-596385"></a>

## SampledSequenceDrawingUtils::GenerateMidpointSplitGridForGeometry

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 171 · function

```
void SampledSequenceDrawingUtils::GenerateMidpointSplitGridForGeometry(TArray<FGridData> & OutGridData,const FGeometry & InAllottedGeometry,const uint16 NDimensions,const uint32 DivisionDepth,const FSampledSequenceDrawingParams Params)
```

AST · строки 171–185

```
173 Если (!ensure(NDimensions != 0))
175   Завершает вызов без значения
178 Вызывает OutGridData.Empty()
180 Объявляет — FDimensionSlot FirstDimensionSlot(0, NDimensions, InAllottedGeometry, Params);
181 Объявляет — TArray<double> MidPoints;
182 Объявляет — TArray<float> MidPointsRatios;
183 Вызывает SampledSequenceDrawingUtils::GenerateMidpointSplitGridForLine(MidPoints, MidPointsRatios, FirstDimensionSlot.Height, DivisionDepth)
184 Вызывает SampledSequenceDrawingUtilsPrivate::GenerateGridDataFromMidPoints(NDimensions, InAllottedGeometry, Params, MidPoints, MidPointsRatios, OutGridData)
```

<a id="sym-596386"></a>

## SampledSequenceDrawingUtils::GenerateMidpointSplitGridForLine

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 188 · function

```
void SampledSequenceDrawingUtils::GenerateMidpointSplitGridForLine(TArray<double> & OutDrawCoordinates,TArray<float> & OutLinePositionRatios,const float LineLength,const uint32 DivisionDepth,bool bEmptyOutArrays)
```

AST · строки 188–224

```
190 Если (bEmptyOutArrays)
192   Вызывает OutDrawCoordinates.Empty()
193   Вызывает OutLinePositionRatios.Empty()
196 Объявляет — const bool bAddBorders = DivisionDepth > 0;
198 Если (bAddBorders)
200   Вызывает OutDrawCoordinates.Add(0)
201   Вызывает OutLinePositionRatios.Add(0.f)
205 Объявляет — TArray<double> MidPoints;
206 Вызывает SampledSequenceDrawingUtilsPrivate::DivideLineIteratively(0, LineLength, DivisionDepth, MidPoints)
208 Вызывает MidPoints.Sort()
210 Перебор — for (const double MidPoint : MidPoints)
212   Объявляет — const float MidPointRatio = MidPoint / LineLength;
213   Вызывает OutLinePositionRatios.Add(MidPointRatio)
214   Вызывает OutDrawCoordinates.Add(MidPoint)
217 Если (bAddBorders)
219   Вызывает OutDrawCoordinates.Add(LineLength)
220   Вызывает OutLinePositionRatios.Add(1)
```

<a id="sym-596387"></a>

## SampledSequenceDrawingUtils::GenerateEvenlySplitGridForLine

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SampledSequenceDrawingUtils.cpp, строка 226 · function

```
void SampledSequenceDrawingUtils::GenerateEvenlySplitGridForLine(TArray<double> & OutDrawCoordinates,TArray<float> & OutLinePositionRatios,const float LineLength,const uint32 NumGridDivisions,bool bEmptyOutArrays)
```

AST · строки 226–245

```
228 Если (bEmptyOutArrays)
230   Вызывает OutDrawCoordinates.Empty()
231   Вызывает OutLinePositionRatios.Empty()
234 Объявляет — const double GridStep = LineLength / NumGridDivisions;
236 Цикл — for (double GridLineCoordinate = 0; GridLineCoordinate < LineLength; GridLineCoordinate += GridStep)
238   Объявляет — const float GridValue = GridLineCoordinate / LineLength;
239   Вызывает OutLinePositionRatios.Add(GridValue)
240   Вызывает OutDrawCoordinates.Add(GridLineCoordinate)
243 Вызывает OutLinePositionRatios.Add(1.f)
244 Вызывает OutDrawCoordinates.Add(LineLength)
```

<a id="sym-596388"></a>

## FSparseSampledSequenceTransportCoordinator::UpdatePlaybackRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 28 · function

```
void FSparseSampledSequenceTransportCoordinator::UpdatePlaybackRange(const TRange<double> & NewRange)
```

Выполняет присваивание ProgressRange из NewRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в ProgressRange значение NewRange
```

<a id="sym-596389"></a>

## FSparseSampledSequenceTransportCoordinator::IsScrubbing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 33 · function

```
const bool FSparseSampledSequenceTransportCoordinator::IsScrubbing() const
```

AST · строки 33–36

```
35 Возвращает bIsScrubbing
```

<a id="sym-596390"></a>

## FSparseSampledSequenceTransportCoordinator::IsScrolling

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 38 · function

```
const bool FSparseSampledSequenceTransportCoordinator::IsScrolling() const
```

AST · строки 38–41

```
40 Возвращает bIsScrolling
```

<a id="sym-596391"></a>

## FSparseSampledSequenceTransportCoordinator::SetScrolling

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 43 · function

```
void FSparseSampledSequenceTransportCoordinator::SetScrolling(const bool bInIsScrolling)
```

Выполняет присваивание bIsScrolling из bInIsScrolling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bIsScrolling значение bInIsScrolling
```

<a id="sym-596392"></a>

## FSparseSampledSequenceTransportCoordinator::ConvertAbsoluteRatioToZoomed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 48 · function

```
float FSparseSampledSequenceTransportCoordinator::ConvertAbsoluteRatioToZoomed(const float InAbsoluteRatio) const
```

AST · строки 48–51

```
50 Возвращает (InAbsoluteRatio - DisplayRange.GetLowerBoundValue()) / ZoomRatio
```

<a id="sym-596393"></a>

## FSparseSampledSequenceTransportCoordinator::ConvertZoomedRatioToAbsolute

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 53 · function

```
float FSparseSampledSequenceTransportCoordinator::ConvertZoomedRatioToAbsolute(const float InZoomedRatio) const
```

AST · строки 53–56

```
55 Возвращает InZoomedRatio * ZoomRatio + DisplayRange.GetLowerBoundValue()
```

<a id="sym-596394"></a>

## FSparseSampledSequenceTransportCoordinator::GetDisplayRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 58 · function

```
const TRange<double> FSparseSampledSequenceTransportCoordinator::GetDisplayRange() const
```

AST · строки 58–61

```
60 Возвращает DisplayRange
```

<a id="sym-596395"></a>

## FSparseSampledSequenceTransportCoordinator::MoveFocusPoint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 63 · function

```
void FSparseSampledSequenceTransportCoordinator::MoveFocusPoint(const double InFocusPoint)
```

AST · строки 63–67

```
65 Записывает в FocusPoint значение InFocusPoint
66 Вызывает OnFocusPointMoved.Broadcast(FocusPoint)
```

<a id="sym-596396"></a>

## FSparseSampledSequenceTransportCoordinator::UpdateZoomRatioAndDisplayRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 69 · function

```
void FSparseSampledSequenceTransportCoordinator::UpdateZoomRatioAndDisplayRange(const float NewZoomRatio)
```

AST · строки 69–106

```
71 Объявляет — const float ClampedZoomRatio = FMath::Clamp(NewZoomRatio, UE_KINDA_SMALL_NUMBER, 1.f);
72 Объявляет — const float ZoomRatioDelta = ZoomRatio - ClampedZoomRatio;
74 Объявляет — const double DeltaOutsideBoundaries = DisplayRange.GetUpperBoundValue() - (DisplayRange.GetUpperBoundValue() - ZoomRatioDelta);
76 Объявляет — const double DeltaStepL = DeltaOutsideBoundaries * FocusPoint;
77 Объявляет — const double DeltaStepR = DeltaOutsideBoundaries * (1.f - FocusPoint);
79 Объявляет — double MinDisplayRangeValue = DeltaStepL + DisplayRange.GetLowerBoundValue();
80 Объявляет — double MaxDisplayRangeValue = DisplayRange.GetUpperBoundValue() - DeltaStepR;
82 Объявляет — const double CurrentPlaybackPosition = (ZoomRatio * FocusPoint) + DisplayRange.GetLowerBoundValue();
87 Если (MinDisplayRangeValue < 0.f)
89   Объявляет — const double ExceedingDelta = FMath::Abs(MinDisplayRangeValue);
90   Записывает в MaxDisplayRangeValue значение MaxDisplayRangeValue + ExceedingDelta
91   Записывает в MinDisplayRangeValue значение 0.f
94 Иначе
94   Если (MaxDisplayRangeValue > 1.f)
96     Объявляет — const double ExceedingDelta = MaxDisplayRangeValue - 1.f;
98     Записывает в MinDisplayRangeValue значение MinDisplayRangeValue - ExceedingDelta
99     Записывает в MaxDisplayRangeValue значение 1.f
102 Объявляет — const double NewPlayheadPosition = (CurrentPlaybackPosition - MinDisplayRangeValue) / ClampedZoomRatio;
104 Записывает в ZoomRatio значение ClampedZoomRatio
105 Вызывает UpdateDisplayRange(MinDisplayRangeValue, MaxDisplayRangeValue)
```

<a id="sym-596397"></a>

## FSparseSampledSequenceTransportCoordinator::Stop

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 108 · function

```
void FSparseSampledSequenceTransportCoordinator::Stop()
```

Передаёт управление SetProgressRatio с аргументами 0.f. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает SetProgressRatio(0.f)
```

<a id="sym-596398"></a>

## FSparseSampledSequenceTransportCoordinator::MoveWaveformView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 113 · function

```
void FSparseSampledSequenceTransportCoordinator::MoveWaveformView(float MoveAmount)
```

AST · строки 113–135

```
115 Объявляет — double MinDisplayRangeValue = DisplayRange.GetLowerBoundValue() + (MoveAmount * ZoomRatio);
116 Объявляет — double MaxDisplayRangeValue = DisplayRange.GetUpperBoundValue() + (MoveAmount * ZoomRatio);
119 Если (MinDisplayRangeValue < 0.0)
121   Объявляет — const double ExceedingDelta = FMath::Abs(MinDisplayRangeValue);
122   Записывает в MaxDisplayRangeValue значение FMath::Clamp(MaxDisplayRangeValue + ExceedingDelta, 0.0, 1.0)
123   Записывает в MinDisplayRangeValue значение 0.0
126 Если (MaxDisplayRangeValue > 1.0)
128   Объявляет — const double ExceedingDelta = MaxDisplayRangeValue - 1.0;
130   Записывает в MinDisplayRangeValue значение FMath::Clamp(MinDisplayRangeValue - ExceedingDelta, 0.0, 1.0)
131   Записывает в MaxDisplayRangeValue значение 1.0
134 Вызывает UpdateDisplayRange(MinDisplayRangeValue, MaxDisplayRangeValue)
```

<a id="sym-596399"></a>

## FSparseSampledSequenceTransportCoordinator::GetFocusPoint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 137 · function

```
const double FSparseSampledSequenceTransportCoordinator::GetFocusPoint() const
```

AST · строки 137–140

```
139 Возвращает FocusPoint
```

<a id="sym-596400"></a>

## FSparseSampledSequenceTransportCoordinator::ScrubFocusPoint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 142 · function

```
void FSparseSampledSequenceTransportCoordinator::ScrubFocusPoint(const float InTargetFocusPoint,const bool bIsMoving)
```

AST · строки 142–186

```
144 Объявляет — const float LowerPlaybackBoundPosition = (ProgressRange.GetLowerBoundValue() - DisplayRange.GetLowerBoundValue()) / ZoomRatio;
145 Объявляет — const float UpperPlaybackBoundPosition = (ProgressRange.GetUpperBoundValue() - DisplayRange.GetLowerBoundValue()) / ZoomRatio;
147 Объявляет — float ClampedTargetPosition = FMath::Clamp(InTargetFocusPoint, LowerPlaybackBoundPosition, UpperPlaybackBoundPosition);
148 Объявляет — float NewPosition = FMath::Clamp(ClampedTargetPosition, 0.f, 1.f);
150 Если (ClampedTargetPosition > FocusPointLockPosition)
152   Объявляет — const float BoundsDelta = (ClampedTargetPosition - FocusPointLockPosition) * ZoomRatio;
153   Объявляет — const float NewDisplayUpBound = FMath::Clamp(DisplayRange.GetUpperBoundValue() + BoundsDelta, 0.f, 1.f);
155   Если (NewDisplayUpBound < 1.f)
157     Объявляет — const float NewDisplayLowBound = FMath::Clamp(DisplayRange.GetLowerBoundValue() + BoundsDelta, 0.f, 1.f);
158     Вызывает UpdateDisplayRange(NewDisplayLowBound, NewDisplayUpBound)
159     Записывает в NewPosition значение FocusPointLockPosition
162 Если (ClampedTargetPosition < 0.f)
164   Объявляет — const float BoundsDelta = ClampedTargetPosition * ZoomRatio;
165   Объявляет — const float NewDisplayLowBound = FMath::Clamp(DisplayRange.GetLowerBoundValue() + BoundsDelta, 0.f, 1.f);
167   Если (NewDisplayLowBound > 0.f)
170     Объявляет — const float NewDisplayUpBound = FMath::Clamp(DisplayRange.GetUpperBoundValue() + BoundsDelta, 0.f, 1.f);
172     Вызывает UpdateDisplayRange(NewDisplayLowBound, NewDisplayUpBound)
174     Записывает в NewPosition значение 0.f
178 Вызывает MoveFocusPoint(NewPosition)
180 Если (OnFocusPointScrubUpdate.IsBound())
182   Вызывает OnFocusPointScrubUpdate.Broadcast(GetPlayBackRatioFromFocusPoint(NewPosition), bIsMoving)
185 Записывает в bIsScrubbing значение bIsMoving
```

<a id="sym-596401"></a>

## FSparseSampledSequenceTransportCoordinator::SetProgressRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 190 · function

```
void FSparseSampledSequenceTransportCoordinator::SetProgressRatio(const float NewRatio)
```

AST · строки 190–245

```
192 Если (bIsScrubbing || bIsScrolling)
194   Завершает вызов без значения
197 Вызывает check(NewRatio >= 0.f && NewRatio <= 1.f)
199 Объявляет — const double PlaybackRangeScale = ProgressRange.Size<double>();
200 Объявляет — const double ScaledPlaybackRatio = NewRatio * PlaybackRangeScale + ProgressRange.GetLowerBoundValue();
202 Объявляет — const double NewPlayheadPosition = (ScaledPlaybackRatio - DisplayRange.GetLowerBoundValue()) / ZoomRatio;
204 Если (NewPlayheadPosition < 0.f)
209   Объявляет — double NewDisplayLowBound = FMath::Clamp(ScaledPlaybackRatio, 0.0, 1.0 - ZoomRatio);
210   Объявляет — double NewDisplayUpBound = NewDisplayLowBound + ZoomRatio;
213   Вызывает UpdateDisplayRange(NewDisplayLowBound, NewDisplayUpBound)
215   Объявляет — constexpr double LeftBound = 0.0;
216   Вызывает MoveFocusPoint(LeftBound)
218 Иначе
218   Если (NewPlayheadPosition >= FocusPointLockPosition)
220     Объявляет — const double NewDisplayUpBound = FMath::Clamp(ScaledPlaybackRatio + (ZoomRatio * (1.f - FocusPointLockPosition)), 0.f, 1.f);
221     Объявляет — double NewDisplayLowBound = NewDisplayUpBound < 1.f ? ScaledPlaybackRatio - (ZoomRatio * FocusPointLockPosition) : 1.f - ZoomRatio;
223     Записывает в NewDisplayLowBound значение FMath::Clamp(NewDisplayLowBound, 0, 1)
225     Вызывает UpdateDisplayRange(NewDisplayLowBound, NewDisplayUpBound)
227     Если (NewDisplayUpBound < 1.f)
232       Вызывает MoveFocusPoint(FocusPointLockPosition)
234     Иначе
237       Объявляет — constexpr double RightBound = 1.0;
238       Вызывает MoveFocusPoint(FMath::Min(NewPlayheadPosition, RightBound))
241   Иначе
243     Вызывает MoveFocusPoint(NewPlayheadPosition)
```

<a id="sym-596402"></a>

## FSparseSampledSequenceTransportCoordinator::SetZoomRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 247 · function

```
void FSparseSampledSequenceTransportCoordinator::SetZoomRatio(const float NewLevel)
```

Передаёт управление UpdateZoomRatioAndDisplayRange с аргументами NewLevel. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает UpdateZoomRatioAndDisplayRange(NewLevel)
```

<a id="sym-596403"></a>

## FSparseSampledSequenceTransportCoordinator::UpdateDisplayRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 252 · function

```
void FSparseSampledSequenceTransportCoordinator::UpdateDisplayRange(const double MinValue,const double MaxValue)
```

AST · строки 252–263

```
254 Вызывает check(MinValue < MaxValue)
256 Вызывает DisplayRange.SetLowerBoundValue(FMath::Clamp(MinValue, 0.f, MaxValue))
257 Вызывает DisplayRange.SetUpperBoundValue(FMath::Clamp(MaxValue, MinValue, 1.f))
259 Если (OnDisplayRangeUpdated.IsBound())
261   Вызывает OnDisplayRangeUpdated.Broadcast(DisplayRange)
```

<a id="sym-596404"></a>

## FSparseSampledSequenceTransportCoordinator::IsRatioWithinDisplayRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 265 · function

```
bool FSparseSampledSequenceTransportCoordinator::IsRatioWithinDisplayRange(const double Ratio) const
```

Возвращает результат DisplayRange.Contains с аргументами Ratio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает DisplayRange.Contains(Ratio)
```

<a id="sym-596405"></a>

## FSparseSampledSequenceTransportCoordinator::GetPlayBackRatioFromFocusPoint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/SparseSampledSequenceTransportCoordinator.cpp, строка 270 · function

```
double FSparseSampledSequenceTransportCoordinator::GetPlayBackRatioFromFocusPoint(const double InFocusPoint) const
```

AST · строки 270–276

```
272 Вызывает check(InFocusPoint >= 0.f && InFocusPoint <= 1.f)
274 Объявляет — const double PlayBackRatio = ((InFocusPoint * ZoomRatio) + DisplayRange.GetLowerBoundValue() - ProgressRange.GetLowerBoundValue()) / ProgressRange.Size<float>();
275 Возвращает PlayBackRatio
```

<a id="sym-596406"></a>

## AudioWidgets::FWaveformAudioSamplesDataProviderPrivate::GetTriggerThresholdBufferIndex

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 14 · function

```
int32 AudioWidgets::FWaveformAudioSamplesDataProviderPrivate::GetTriggerThresholdBufferIndex(const EAudioOscilloscopeTriggerMode InTriggerMode,const float InTriggerThreshold,const TArray<float> & InAudioSamples)
```

AST · строки 14–35

```
16 Цикл — for (int32 Index = 1; Index < InAudioSamples.Num(); ++Index)
18   Если (InTriggerMode == EAudioOscilloscopeTriggerMode::Rising)
20     Если (InAudioSamples[Index - 1] < InTriggerThreshold && InAudioSamples[Index] >= InTriggerThreshold)
22       Возвращает Index - 1
25   Иначе
25     Если (InTriggerMode == EAudioOscilloscopeTriggerMode::Falling)
27       Если (InAudioSamples[Index - 1] > InTriggerThreshold && InAudioSamples[Index] <= InTriggerThreshold)
29         Возвращает Index - 1
34 Возвращает -1
```

<a id="sym-596407"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::FWaveformAudioSamplesDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 38 · function

```
AudioWidgets::FWaveformAudioSamplesDataProvider::FWaveformAudioSamplesDataProvider(const Audio::FDeviceId InAudioDeviceId,UAudioBus * InAudioBus,const uint32 InNumChannelToProvide,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs)
```

AST · строки 38–90

```
45 Если (!InAudioBus)
47   Вызывает UE_LOGF(LogAudioWidgets, Error, "Unable to obtain audio samples for visualization without a valid audio bus.")
48   Завершает вызов без значения
51 Объявляет — const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
52 Если (!AudioDeviceManager)
54   Вызывает UE_LOGF(LogAudioWidgets, Error, "Unable to obtain audio samples for visualization without a valid audio device manager.")
55   Завершает вызов без значения
58 Записывает в MixerDevice значение static_cast<const Audio::FMixerDevice*>(AudioDeviceManager->GetAudioDeviceRaw(InAudioDeviceId))
59 Если (!MixerDevice)
61   Вызывает UE_LOGF(LogAudioWidgets, Error, "Unable to obtain audio samples for visualization without a valid audio mixer.")
62   Завершает вызов без значения
65 Записывает в AudioBus значение InAudioBus
67 Записывает в NumChannelsToProvide значение InNumChannelToProvide
68 Записывает в NumChannels значение InAudioBus->GetNumChannels()
70 Записывает в SampleRate значение static_cast<uint32>(MixerDevice->GetSampleRate())
73 Если (!TickerHandle.IsValid())
75   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FWaveformAudioSamplesDataProvider::Tick), 0.0f)
79 Записывает в MaxTimeWindowMs значение InMaxTimeWindowMs
81 Объявляет — const float MaxTimeWindowSamples = FMath::RoundToInt(MaxTimeWindowMs / 1000.0f * NumChannelsToProvide * SampleRate);
83 Вызывает AudioSamplesForView.Init(0.0f, MaxTimeWindowSamples)
84 Записывает в DataView значение FFixedSampledSequenceView{ MakeArrayView(AudioSamplesForView.GetData(), AudioSamplesForView.Num()), NumChannelsToProvide, SampleRate }
86 Вызывает AudioSamplesCircularBuffer.SetCapacity(MaxTimeWindowSamples * 2)
88 Вызывает SetTimeWindow(InTimeWindowMs)
89 Вызывает SetAnalysisPeriod(InAnalysisPeriodMs)
```

<a id="sym-596408"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::~FWaveformAudioSamplesDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 93 · function

```
AudioWidgets::FWaveformAudioSamplesDataProvider::~FWaveformAudioSamplesDataProvider()
```

AST · строки 93–102

```
95 Если (TickerHandle.IsValid())
97   Вызывает FTSTicker::RemoveTicker(TickerHandle)
98   Вызывает TickerHandle.Reset()
101 Вызывает StopProcessing()
```

<a id="sym-596409"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::ResetAudioBuffers

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 104 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::ResetAudioBuffers()
```

AST · строки 104–112

```
106 Объявляет — const float MaxTimeWindowSamples = FMath::RoundToInt(MaxTimeWindowMs / 1000.0f * NumChannelsToProvide * SampleRate);
108 Вызывает AudioSamplesCircularBuffer.Reset(MaxTimeWindowSamples * 2)
109 Вызывает AudioSamplesForView.Init(0.0f, MaxTimeWindowSamples)
111 Вызывает AudioSamplesCircularBuffer.SetNum(FMath::Clamp(TimeWindowSamples, 0.0f, MaxTimeWindowSamples))
```

<a id="sym-596410"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 114 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::StartProcessing()
```

AST · строки 114–142

```
116 Если (bIsProcessing)
118   Завершает вызов без значения
121 Вызывает check(AudioBus)
122 Вызывает check(MixerDevice)
124 Вызывает ResetAudioBuffers()
127 Объявляет — const uint32 AudioBusId = AudioBus->GetUniqueID();
129 Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
130 Вызывает check(AudioBusSubsystem)
132 Объявляет — const Audio::FAudioBusKey AudioBusKey = Audio::FAudioBusKey(AudioBusId);
134 Объявляет — const FString WaveformAudioSamplesDataProviderAudioBusName = FString::Format(TEXT("_WaveformAudioSamplesDataProvider_AudioBusId_{0}"), { AudioBusId });
135 Вызывает AudioBusSubsystem->StartAudioBus(AudioBusKey, WaveformAudioSamplesDataProviderAudioBusName, NumChannels, false)
138 Объявляет — const uint32 NumFramesPerBufferToAnalyze = MixerDevice->GetNumOutputFrames();
139 Записывает в PatchOutput значение AudioBusSubsystem->AddPatchOutputForAudioBus(AudioBusKey, NumFramesPerBufferToAnalyze, NumChannels)
141 Записывает в bIsProcessing значение true
```

<a id="sym-596411"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 144 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::StopProcessing()
```

AST · строки 144–151

```
146 Если (bIsProcessing)
148   Записывает в PatchOutput значение nullptr
149   Записывает в bIsProcessing значение false
```

<a id="sym-596412"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetMaxTimeWindowMs

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 153 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetMaxTimeWindowMs(const float InMaxTimeWindowMs)
```

AST · строки 153–157

```
155 Записывает в MaxTimeWindowMs значение InMaxTimeWindowMs
156 Вызывает ResetAudioBuffers()
```

<a id="sym-596413"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetChannelToAnalyze

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 159 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetChannelToAnalyze(const int32 InChannel)
```

AST · строки 159–168

```
161 Объявляет — const int32 ChannelIndex = InChannel - 1;
163 Если (ChannelIndex != ChannelIndexToAnalyze)
165   Записывает в ChannelIndexToAnalyze значение ChannelIndex
166   Вызывает ResetAudioBuffers()
```

<a id="sym-596414"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetTriggerMode

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 170 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetTriggerMode(const EAudioOscilloscopeTriggerMode InTriggerMode)
```

AST · строки 170–174

```
172 Записывает в TriggerMode значение InTriggerMode
173 Записывает в bHasTriggered значение false
```

<a id="sym-596415"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetTriggerThreshold

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 176 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetTriggerThreshold(const float InTriggerThreshold)
```

AST · строки 176–180

```
178 Записывает в TriggerThreshold значение InTriggerThreshold
179 Записывает в bHasTriggered значение false
```

<a id="sym-596416"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetTimeWindow

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 182 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetTimeWindow(const float InTimeWindowMs)
```

AST · строки 182–199

```
184 Записывает в TimeWindowSamples значение FMath::RoundToInt(InTimeWindowMs / 1000.0f * NumChannelsToProvide * SampleRate)
185 Записывает в DataView значение FFixedSampledSequenceView{ MakeArrayView(AudioSamplesForView.GetData(), AudioSamplesForView.Num()).Slice(0, TimeWindowSamples), NumChannelsToProvide, SampleRate }
187 Если (NumChannelsToProvide == 1)
189   Вызывает AudioSamplesCircularBuffer.SetNum(TimeWindowSamples)
191 Иначе
194   Объявляет — const uint32 ChannelsModulo = TimeWindowSamples % NumChannelsToProvide;
195   Объявляет — const uint32 TimeWindowSamplesWithOffset = TimeWindowSamples - ChannelsModulo;
197   Вызывает AudioSamplesCircularBuffer.SetNum(TimeWindowSamplesWithOffset)
```

<a id="sym-596417"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::SetAnalysisPeriod

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 201 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::SetAnalysisPeriod(const float InAnalysisPeriodMs)
```

AST · строки 201–205

```
203 Записывает в AnalysisPeriodSamples значение InAnalysisPeriodMs * 0.001f * SampleRate
204 Вызывает AudioSamplesCircularBuffer.SetNum(TimeWindowSamples)
```

<a id="sym-596418"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::PushAudioSamplesToCircularBuffer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 207 · function

```
void AudioWidgets::FWaveformAudioSamplesDataProvider::PushAudioSamplesToCircularBuffer()
```

AST · строки 207–251

```
209 Если (const int32 NumSamplesAvailable = PatchOutput->GetNumSamplesAvailable(); NumSamplesAvailable > 0)
212   Вызывает TempAudioBuffer.Reset()
213   Вызывает TempAudioBuffer.AddUninitialized(NumSamplesAvailable)
215   Вызывает PatchOutput->PopAudio(TempAudioBuffer.GetData(), NumSamplesAvailable, false)
217   Если (NumChannelsToProvide == 1)
220     Объявляет — TArray<float> ArrayToFill;
221     Объявляет — Audio::TAutoDeinterleaveView<float> DeinterleaveView(TempAudioBuffer, ArrayToFill, NumChannels);
223     Перебор — for (auto Channel : DeinterleaveView)
225       Если (Channel.ChannelIndex == ChannelIndexToAnalyze)
227         Обновляет NumSamplesPushedToCircularBuffer операцией += с AudioSamplesCircularBuffer.Push(Channel.Values.GetData(), Channel.Values.Num())
230         Если (TriggerMode != EAudioOscilloscopeTriggerMode::None)
232           Если (const int32 TriggerThresholdBufferIndex = FWaveformAudioSamplesDataProviderPrivate::GetTriggerThresholdBufferIndex(TriggerMode, TriggerThreshold, Channel.Values); TriggerThresholdBufferIndex != -1 && !bHasTriggered)
235             Объявляет — const int32 TriggerScreenPosition = 0;
238             Вызывает AudioSamplesCircularBuffer.SetNum(NumSamplesPushedToCircularBuffer - TriggerThresholdBufferIndex + TriggerScreenPosition)
240             Записывает в bHasTriggered значение true
246   Иначе
248     Обновляет NumSamplesPushedToCircularBuffer операцией += с AudioSamplesCircularBuffer.Push(TempAudioBuffer.GetData(), TempAudioBuffer.Num())
```

<a id="sym-596419"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::Tick

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 253 · function

```
bool AudioWidgets::FWaveformAudioSamplesDataProvider::Tick(float DeltaTime)
```

AST · строки 253–297

```
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaveformAudioSamplesDataProvider::Tick)
257 Если (PatchOutput.IsValid())
259   Вызывает PushAudioSamplesToCircularBuffer()
261   Объявляет — const uint32 NumAvailableSamplesToReadCircularBuffer = AudioSamplesCircularBuffer.Num();
263   Если (TriggerMode == EAudioOscilloscopeTriggerMode::None || !bHasTriggered)
265     Если (NumAvailableSamplesToReadCircularBuffer >= TimeWindowSamples)
268       Вызывает AudioSamplesCircularBuffer.Peek(AudioSamplesForView.GetData(), TimeWindowSamples)
271       Вызывает AudioSamplesCircularBuffer.Pop(AnalysisPeriodSamples * NumChannelsToProvide)
274   Иначе
277     Если (NumAvailableSamplesToReadCircularBuffer < TimeWindowSamples)
279       Вызывает AudioSamplesCircularBuffer.Peek(AudioSamplesForView.GetData(), NumAvailableSamplesToReadCircularBuffer)
281     Иначе
283       Вызывает AudioSamplesCircularBuffer.Pop(AudioSamplesForView.GetData(), NumAvailableSamplesToReadCircularBuffer)
284       Записывает в bHasTriggered значение false
289   Если (NumSamplesPushedToCircularBuffer >= AnalysisPeriodSamples * NumChannelsToProvide)
291     Вызывает RequestSequenceView(TRange<double>::Inclusive(0, 1))
292     Записывает в NumSamplesPushedToCircularBuffer значение 0
296 Возвращает true
```

<a id="sym-596420"></a>

## AudioWidgets::FWaveformAudioSamplesDataProvider::RequestSequenceView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/WaveformAudioSamplesDataProvider.cpp, строка 299 · function

```
FFixedSampledSequenceView AudioWidgets::FWaveformAudioSamplesDataProvider::RequestSequenceView(const TRange<double> DataRatioRange)
```

AST · строки 299–305

```
302 Вызывает OnDataViewGenerated.Broadcast(DataView, /*FirstRenderedSample*/ 0)
304 Возвращает DataView
```

<a id="sym-596421"></a>

## AudioWidgets::FAudioBusInfo::GetNumChannels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 24 · function

```
int32 AudioWidgets::FAudioBusInfo::GetNumChannels() const
```

AST · строки 24–24

```
24 Возвращает (AudioBus) ? AudioBus->GetNumChannels() : 0
```

<a id="sym-596422"></a>

## AudioWidgets::IAudioAnalyzerRackUnit::~IAudioAnalyzerRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 33 · prototype

```
AudioWidgets::IAudioAnalyzerRackUnit::~IAudioAnalyzerRackUnit()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596423"></a>

## AudioWidgets::IAudioAnalyzerRackUnit::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 36 · prototype

```
void AudioWidgets::IAudioAnalyzerRackUnit::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-596424"></a>

## AudioWidgets::IAudioAnalyzerRackUnit::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 39 · prototype

```
TSharedRef<SDockTab> AudioWidgets::IAudioAnalyzerRackUnit::SpawnTab(const FSpawnTabArgs & Args) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-596425"></a>

## AudioWidgets::IAudioAnalyzerRackUnit::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 42 · function

```
void AudioWidgets::IAudioAnalyzerRackUnit::StartProcessing()
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-596426"></a>

## AudioWidgets::IAudioAnalyzerRackUnit::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 45 · function

```
void AudioWidgets::IAudioAnalyzerRackUnit::StopProcessing()
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-596427"></a>

## AudioWidgets::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 58 · prototype

```
AudioWidgets::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<IAudioAnalyzerRackUnit>,FOnMakeAudioAnalyzerRackUnit,const FAudioAnalyzerRackUnitConstructParams &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IAudioAnalyzerRackUnit>,FOnMakeAudioAnalyzerRackUnit,const FAudioAnalyzerRackUnitConstructParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-596428"></a>

## AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 93 · prototype

```
UE_API AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack(const FRackConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595393)

<a id="sym-596429"></a>

## AudioWidgets::FAudioAnalyzerRack::~FAudioAnalyzerRack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 94 · prototype

```
UE_API AudioWidgets::FAudioAnalyzerRack::~FAudioAnalyzerRack()
```

[Разбор связанной реализации](symbols-0596.md#sym-595395)

<a id="sym-596430"></a>

## AudioWidgets::FAudioAnalyzerRack::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 96 · prototype

```
UE_API void AudioWidgets::FAudioAnalyzerRack::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId)
```

[Разбор связанной реализации](symbols-0596.md#sym-595396)

<a id="sym-596431"></a>

## AudioWidgets::FAudioAnalyzerRack::DestroyAnalyzers

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 97 · prototype

```
UE_API void AudioWidgets::FAudioAnalyzerRack::DestroyAnalyzers()
```

[Разбор связанной реализации](symbols-0596.md#sym-595397)

<a id="sym-596432"></a>

## AudioWidgets::FAudioAnalyzerRack::CreateWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 99 · prototype

```
UE_API TSharedRef<SWidget> AudioWidgets::FAudioAnalyzerRack::CreateWidget(TSharedRef<SDockTab> DockTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0596.md#sym-595398)

<a id="sym-596433"></a>

## AudioWidgets::FAudioAnalyzerRack::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 101 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioAnalyzerRack::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595402)

<a id="sym-596434"></a>

## AudioWidgets::FAudioAnalyzerRack::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 103 · prototype

```
UE_API void AudioWidgets::FAudioAnalyzerRack::StartProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595403)

<a id="sym-596435"></a>

## AudioWidgets::FAudioAnalyzerRack::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 104 · prototype

```
UE_API void AudioWidgets::FAudioAnalyzerRack::StopProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595404)

<a id="sym-596436"></a>

## AudioWidgets::FAudioAnalyzerRack::CreatePrimaryArea

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 107 · prototype

```
UE_API TSharedRef<FTabManager::FArea> AudioWidgets::FAudioAnalyzerRack::CreatePrimaryArea(const TArray<const FAudioAnalyzerRackUnitTypeInfo * > & RackUnitTypes)
```

[Разбор связанной реализации](symbols-0596.md#sym-595411)

<a id="sym-596437"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 110 · prototype

```
TSharedRef<SWidget> AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<FWorkspaceItem> InWorkspaceGroup,TWeakPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0596.md#sym-595405)

<a id="sym-596438"></a>

## AudioWidgets::FAudioAnalyzerRack::SaveTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 112 · prototype

```
void AudioWidgets::FAudioAnalyzerRack::SaveTabLayout(const TSharedRef<FTabManager::FLayout> & InLayout)
```

[Разбор связанной реализации](symbols-0596.md#sym-595408)

<a id="sym-596439"></a>

## AudioWidgets::FAudioAnalyzerRack::LoadTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 113 · prototype

```
TSharedRef<FTabManager::FLayout> AudioWidgets::FAudioAnalyzerRack::LoadTabLayout()
```

[Разбор связанной реализации](symbols-0596.md#sym-595409)

<a id="sym-596440"></a>

## AudioWidgets::FAudioAnalyzerRack::GetDefaultTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 114 · prototype

```
TSharedRef<FTabManager::FLayout> AudioWidgets::FAudioAnalyzerRack::GetDefaultTabLayout()
```

[Разбор связанной реализации](symbols-0596.md#sym-595410)

<a id="sym-596441"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioAnalyzerRack.h, строка 116 · prototype

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioAnalyzerRack::MakeRackUnit(FName RackUnitTypeName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595412)

<a id="sym-596442"></a>

## FAudioColorMapper::FAudioColorMapper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioColorMapper.h, строка 22 · function

```
FAudioColorMapper::FAudioColorMapper(const float InMinValue,const float InMaxValue,const EAudioColorGradient InColorMap)
```

AST · строки 22–28

```
23 Инициализирует — : ValueScaling(1.0f / (InMaxValue - InMinValue)) , MinValue(InMinValue) , ColorMap(InColorMap)
26 Пустое тело функции.
```

<a id="sym-596443"></a>

## FAudioColorMapper::GetColorFromValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioColorMapper.h, строка 30 · prototype

```
FColor FAudioColorMapper::GetColorFromValue(const float Value) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595425)

<a id="sym-596444"></a>

## FAudioColorMapper::ColorMapBlackToWhite

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioColorMapper.h, строка 32 · prototype

```
FColor FAudioColorMapper::ColorMapBlackToWhite(const float T)
```

[Разбор связанной реализации](symbols-0596.md#sym-595426)

<a id="sym-596445"></a>

## FAudioColorMapper::ColorMapWhiteToBlack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioColorMapper.h, строка 33 · prototype

```
FColor FAudioColorMapper::ColorMapWhiteToBlack(const float T)
```

[Разбор связанной реализации](symbols-0596.md#sym-595427)

<a id="sym-596446"></a>

## AudioWidgets::FAudioLoudnessMeter::FAudioLoudnessMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 33 · prototype

```
UE_API AudioWidgets::FAudioLoudnessMeter::FAudioLoudnessMeter(const FAudioLoudnessMeterParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595432)

<a id="sym-596447"></a>

## AudioWidgets::FAudioLoudnessMeter::~FAudioLoudnessMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 34 · prototype

```
UE_API AudioWidgets::FAudioLoudnessMeter::~FAudioLoudnessMeter()
```

[Разбор связанной реализации](symbols-0596.md#sym-595433)

<a id="sym-596448"></a>

## AudioWidgets::FAudioLoudnessMeter::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 37 · prototype

```
UE_API void AudioWidgets::FAudioLoudnessMeter::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595434)

Комментарий исходника

```
Begin IAudioAnalyzerRackUnit overrides.
```

<a id="sym-596449"></a>

## AudioWidgets::FAudioLoudnessMeter::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 38 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioLoudnessMeter::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595435)

<a id="sym-596450"></a>

## AudioWidgets::FAudioLoudnessMeter::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 49 · prototype

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioLoudnessMeter::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595436)

<a id="sym-596451"></a>

## AudioWidgets::FAudioLoudnessMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 51 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus)
```

[Разбор связанной реализации](symbols-0596.md#sym-595437)

<a id="sym-596452"></a>

## AudioWidgets::FAudioLoudnessMeter::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 52 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::Teardown()
```

[Разбор связанной реализации](symbols-0596.md#sym-595438)

<a id="sym-596453"></a>

## AudioWidgets::FAudioLoudnessMeter::CreateLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 54 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::CreateLKFSAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595439)

<a id="sym-596454"></a>

## AudioWidgets::FAudioLoudnessMeter::ReleaseLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 55 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::ReleaseLKFSAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595440)

<a id="sym-596455"></a>

## AudioWidgets::FAudioLoudnessMeter::ResetLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 56 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::ResetLKFSAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595441)

<a id="sym-596456"></a>

## AudioWidgets::FAudioLoudnessMeter::CreateTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 58 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::CreateTruePeakAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595442)

<a id="sym-596457"></a>

## AudioWidgets::FAudioLoudnessMeter::ReleaseTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 59 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::ReleaseTruePeakAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595443)

<a id="sym-596458"></a>

## AudioWidgets::FAudioLoudnessMeter::ResetTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 60 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::ResetTruePeakAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595444)

<a id="sym-596459"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 62 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595445)

<a id="sym-596460"></a>

## AudioWidgets::FAudioLoudnessMeter::OnLoudnessOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 64 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::OnLoudnessOutput(ULKFSAnalyzer * InLKFSAnalyzer,const FLKFSResults & InLoudnessResults)
```

[Разбор связанной реализации](symbols-0596.md#sym-595497)

<a id="sym-596461"></a>

## AudioWidgets::FAudioLoudnessMeter::OnTruePeakOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 65 · prototype

```
void AudioWidgets::FAudioLoudnessMeter::OnTruePeakOutput(UMeterAnalyzer * InMeterAnalyzer,int32 InChannelIndex,const TArray<FMeterResults> & InMeterResultsArray)
```

[Разбор связанной реализации](symbols-0596.md#sym-595498)

<a id="sym-596462"></a>

## AudioWidgets::FAudioLoudnessMeter::GetAnalysisTime

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 67 · prototype

```
FTimespan AudioWidgets::FAudioLoudnessMeter::GetAnalysisTime() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595499)

<a id="sym-596463"></a>

## AudioWidgets::FAudioLoudnessMeter::HandleResetButtonClicked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioLoudnessMeter.h, строка 68 · prototype

```
FReply AudioWidgets::FAudioLoudnessMeter::HandleResetButtonClicked()
```

[Разбор связанной реализации](symbols-0596.md#sym-595500)

<a id="sym-596464"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonMouseCaptureBeginEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonMouseCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596465"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonMouseCaptureEndEvent)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonMouseCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596466"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnButtonPressedChangedEvent,bool,bIsPressed)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonPressedChangedEvent,bool,bIsPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-596467"></a>

## UAudioMaterialButton::UAudioMaterialButton

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 33 · prototype

```
UE_API UAudioMaterialButton::UAudioMaterialButton()
```

[Разбор связанной реализации](symbols-0596.md#sym-595501)

<a id="sym-596468"></a>

## UAudioMaterialButton::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 41 · prototype

```
UE_API const FText UAudioMaterialButton::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595502)

<a id="sym-596469"></a>

## UAudioMaterialButton::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 46 · prototype

```
UE_API void UAudioMaterialButton::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595503)

Комментарий исходника

```
UWidget
```

<a id="sym-596470"></a>

## UAudioMaterialButton::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 50 · prototype

```
UE_API void UAudioMaterialButton::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595504)

Комментарий исходника

```
UVisual
```

<a id="sym-596471"></a>

## UAudioMaterialButton::GetIsPressed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 55 · prototype

```
UE_API bool UAudioMaterialButton::GetIsPressed() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595505)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-596472"></a>

## UAudioMaterialButton::SetIsPressed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 59 · prototype

```
UE_API void UAudioMaterialButton::SetIsPressed(bool InPressed)
```

[Разбор связанной реализации](symbols-0596.md#sym-595506)

Комментарий исходника

```
Sets the current value of the slider. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596473"></a>

## UAudioMaterialButton::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 78 · prototype

```
UE_API TSharedRef<SWidget> UAudioMaterialButton::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595507)

Комментарий исходника

```
UWidget
```

<a id="sym-596474"></a>

## UAudioMaterialButton::HandleOnPressedValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 81 · prototype

```
UE_API void UAudioMaterialButton::HandleOnPressedValueChanged(bool InPressedSate)
```

[Разбор связанной реализации](symbols-0596.md#sym-595508)

<a id="sym-596475"></a>

## UAudioMaterialButton::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 82 · prototype

```
UE_API void UAudioMaterialButton::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0596.md#sym-595509)

<a id="sym-596476"></a>

## UAudioMaterialButton::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialButton.h, строка 83 · prototype

```
UE_API void UAudioMaterialButton::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0596.md#sym-595510)

<a id="sym-596477"></a>

## UAudioMaterialEnvelope::UAudioMaterialEnvelope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialEnvelope.h, строка 28 · prototype

```
UE_API UAudioMaterialEnvelope::UAudioMaterialEnvelope()
```

[Разбор связанной реализации](symbols-0596.md#sym-595511)

<a id="sym-596478"></a>

## UAudioMaterialEnvelope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialEnvelope.h, строка 41 · prototype

```
UE_API const FText UAudioMaterialEnvelope::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595512)

<a id="sym-596479"></a>

## UAudioMaterialEnvelope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialEnvelope.h, строка 45 · prototype

```
UE_API void UAudioMaterialEnvelope::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595513)

Комментарий исходника

```
UWidget
```

<a id="sym-596480"></a>

## UAudioMaterialEnvelope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialEnvelope.h, строка 49 · prototype

```
UE_API void UAudioMaterialEnvelope::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595514)

Комментарий исходника

```
UVisual
```

<a id="sym-596481"></a>

## UAudioMaterialEnvelope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialEnvelope.h, строка 55 · prototype

```
UE_API TSharedRef<SWidget> UAudioMaterialEnvelope::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595515)

Комментарий исходника

```
UWidget
```

<a id="sym-596482"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnKnobMouseCaptureBeginEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnKnobMouseCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596483"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnKnobMouseCaptureEndEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnKnobMouseCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596484"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnKnobValueChangedEvent,float,Value)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnKnobValueChangedEvent,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-596485"></a>

## UAudioMaterialKnob::UAudioMaterialKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 32 · prototype

```
UE_API UAudioMaterialKnob::UAudioMaterialKnob(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0596.md#sym-595516)

<a id="sym-596486"></a>

## UAudioMaterialKnob::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 40 · prototype

```
UE_API const FText UAudioMaterialKnob::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595517)

<a id="sym-596487"></a>

## UAudioMaterialKnob::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 44 · prototype

```
UE_API void UAudioMaterialKnob::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595518)

Комментарий исходника

```
UWidget
```

<a id="sym-596488"></a>

## UAudioMaterialKnob::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 48 · prototype

```
UE_API void UAudioMaterialKnob::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595519)

Комментарий исходника

```
UVisual
```

<a id="sym-596489"></a>

## UAudioMaterialKnob::GetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 53 · prototype

```
UE_API float UAudioMaterialKnob::GetValue()
```

[Разбор связанной реализации](symbols-0596.md#sym-595520)

Комментарий исходника

```
Get the current value of the knob.
```

<a id="sym-596490"></a>

## UAudioMaterialKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 57 · prototype

```
UE_API void UAudioMaterialKnob::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595521)

Комментарий исходника

```
Set the current value of the knob. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596491"></a>

## UAudioMaterialKnob::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 61 · prototype

```
UE_API void UAudioMaterialKnob::SetTuneSpeed(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595522)

Комментарий исходника

```
Set the knobs tune speed. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596492"></a>

## UAudioMaterialKnob::GetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 65 · prototype

```
UE_API float UAudioMaterialKnob::GetTuneSpeed() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595523)

Комментарий исходника

```
Get the Knobs tune speed
```

<a id="sym-596493"></a>

## UAudioMaterialKnob::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 69 · prototype

```
UE_API void UAudioMaterialKnob::SetFineTuneSpeed(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595524)

Комментарий исходника

```
Set the knobs fine-tune speed. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596494"></a>

## UAudioMaterialKnob::GetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 73 · prototype

```
UE_API float UAudioMaterialKnob::GetFineTuneSpeed() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595525)

Комментарий исходника

```
Get the Knobs fine-tune speed
```

<a id="sym-596495"></a>

## UAudioMaterialKnob::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 77 · prototype

```
UE_API void UAudioMaterialKnob::SetLocked(bool InLocked)
```

[Разбор связанной реализации](symbols-0596.md#sym-595526)

Комментарий исходника

```
Set the knob to be interactive or fixed
```

<a id="sym-596496"></a>

## UAudioMaterialKnob::GetIsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 81 · prototype

```
UE_API bool UAudioMaterialKnob::GetIsLocked() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595527)

Комментарий исходника

```
Get whether the knob is interactive or fixed.
```

<a id="sym-596497"></a>

## UAudioMaterialKnob::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 85 · prototype

```
UE_API void UAudioMaterialKnob::SetMouseUsesStep(bool InUsesStep)
```

[Разбор связанной реализации](symbols-0596.md#sym-595528)

Комментарий исходника

```
Set the knob to use steps when turning On Mouse move
```

<a id="sym-596498"></a>

## UAudioMaterialKnob::GetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 89 · prototype

```
UE_API bool UAudioMaterialKnob::GetMouseUsesStep() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595529)

Комментарий исходника

```
Get whether the knob uses steps when tuning On Mouse move
```

<a id="sym-596499"></a>

## UAudioMaterialKnob::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 93 · prototype

```
UE_API void UAudioMaterialKnob::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595530)

Комментарий исходника

```
Set the amount to adjust the value when using steps
```

<a id="sym-596500"></a>

## UAudioMaterialKnob::GetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 97 · prototype

```
UE_API float UAudioMaterialKnob::GetStepSize() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595531)

Комментарий исходника

```
Get Step Size
```

<a id="sym-596501"></a>

## UAudioMaterialKnob::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> UAudioMaterialKnob::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595532)

Комментарий исходника

```
UWidget
```

<a id="sym-596502"></a>

## UAudioMaterialKnob::HandleOnKnobValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 119 · prototype

```
UE_API void UAudioMaterialKnob::HandleOnKnobValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595535)

<a id="sym-596503"></a>

## UAudioMaterialKnob::HandleOnKnobCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 149 · prototype

```
void UAudioMaterialKnob::HandleOnKnobCaptureBegin()
```

[Разбор связанной реализации](symbols-0596.md#sym-595533)

<a id="sym-596504"></a>

## UAudioMaterialKnob::HandleOnKnobCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialKnob.h, строка 150 · prototype

```
void UAudioMaterialKnob::HandleOnKnobCaptureEnd()
```

[Разбор связанной реализации](symbols-0596.md#sym-595534)

<a id="sym-596505"></a>

## UAudioMaterialMeter::UAudioMaterialMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 29 · prototype

```
UE_API UAudioMaterialMeter::UAudioMaterialMeter()
```

[Разбор связанной реализации](symbols-0596.md#sym-595536)

<a id="sym-596506"></a>

## UAudioMaterialMeter::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 42 · prototype

```
UE_API const FText UAudioMaterialMeter::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595537)

<a id="sym-596507"></a>

## UAudioMaterialMeter::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 46 · prototype

```
UE_API void UAudioMaterialMeter::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595538)

Комментарий исходника

```
UWidget
```

<a id="sym-596508"></a>

## UAudioMaterialMeter::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 50 · prototype

```
UE_API void UAudioMaterialMeter::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595539)

Комментарий исходника

```
UVisual
```

<a id="sym-596509"></a>

## UAudioMaterialMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 55 · prototype

```
UE_API TArray<FMeterChannelInfo> UAudioMaterialMeter::GetMeterChannelInfo() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595540)

Комментарий исходника

```
Gets the current linear values of the meter.
```

<a id="sym-596510"></a>

## UAudioMaterialMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 59 · prototype

```
UE_API void UAudioMaterialMeter::SetMeterChannelInfo(const TArray<FMeterChannelInfo> & InMeterChannelInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595541)

Комментарий исходника

```
Sets the current meter values.
```

<a id="sym-596511"></a>

## UAudioMaterialMeter::DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 63 · prototype

```
UAudioMaterialMeter::DECLARE_DYNAMIC_DELEGATE_RetVal(TArray<FMeterChannelInfo>,FGetMeterChannelInfo)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FMeterChannelInfo>,FGetMeterChannelInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-596512"></a>

## UAudioMaterialMeter::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 72 · prototype

```
UE_API TSharedRef<SWidget> UAudioMaterialMeter::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595542)

Комментарий исходника

```
UWidget
```

<a id="sym-596513"></a>

## UAudioMaterialMeter::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialMeter.h, строка 75 · prototype

```
UAudioMaterialMeter::PROPERTY_BINDING_IMPLEMENTATION(TArray<FMeterChannelInfo>,MeterChannelInfo)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596514"></a>

## FAudioMaterialWidgetStyle::FAudioMaterialWidgetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 25 · prototype

```
UE_API FAudioMaterialWidgetStyle::FAudioMaterialWidgetStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595545)

<a id="sym-596515"></a>

## FAudioMaterialWidgetStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 37 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialWidgetStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595546)

<a id="sym-596516"></a>

## FAudioMaterialButtonStyle::FAudioMaterialButtonStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 49 · prototype

```
UE_API FAudioMaterialButtonStyle::FAudioMaterialButtonStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595547)

<a id="sym-596517"></a>

## FAudioMaterialButtonStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 52 · prototype

```
UE_API void FAudioMaterialButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595548)

Комментарий исходника

```
FSlateWidgetStyle
```

<a id="sym-596518"></a>

## FAudioMaterialButtonStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 54 · function

```
const FName FAudioMaterialButtonStyle::GetTypeName() const
```

AST · строки 54–54

```
54 Возвращает TypeName
```

<a id="sym-596519"></a>

## FAudioMaterialButtonStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 55 · prototype

```
UE_API const FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595549)

<a id="sym-596520"></a>

## FAudioMaterialButtonStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 56 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialButtonStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595550)

<a id="sym-596521"></a>

## FAudioMaterialButtonStyle::SetMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 58 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetMaterial(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 58–58

```
58 Записывает в Material значение InMaterialInterface
58 Возвращает *this
```

<a id="sym-596522"></a>

## FAudioMaterialButtonStyle::SetButtonMainColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 63 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonMainColor(const FLinearColor & InColor)
```

Границы Ctags · строки 63–63

```
63 Записывает в ButtonMainColor значение InColor
63 Возвращает *this
```

<a id="sym-596523"></a>

## FAudioMaterialButtonStyle::SetButtonMainColorTint_1

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 68 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonMainColorTint_1(const FLinearColor & InColor)
```

Границы Ctags · строки 68–68

```
68 Записывает в ButtonMainColorTint_1 значение InColor
68 Возвращает *this
```

<a id="sym-596524"></a>

## FAudioMaterialButtonStyle::SetButtonMainColorTint_2

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 73 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonMainColorTint_2(const FLinearColor & InColor)
```

Границы Ctags · строки 73–73

```
73 Записывает в ButtonMainColorTint_2 значение InColor
73 Возвращает *this
```

<a id="sym-596525"></a>

## FAudioMaterialButtonStyle::SetButtonAccentColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 78 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonAccentColor(const FLinearColor & InColor)
```

Границы Ctags · строки 78–78

```
78 Записывает в ButtonAccentColor значение InColor
78 Возвращает *this
```

<a id="sym-596526"></a>

## FAudioMaterialButtonStyle::SetButtonShadowColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 83 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonShadowColor(const FLinearColor & InColor)
```

Границы Ctags · строки 83–83

```
83 Записывает в ButtonShadowColor значение InColor
83 Возвращает *this
```

<a id="sym-596527"></a>

## FAudioMaterialButtonStyle::SetButtonUnpressedOutlineColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 88 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonUnpressedOutlineColor(const FLinearColor & InColor)
```

Границы Ctags · строки 88–88

```
88 Записывает в ButtonUnpressedOutlineColor значение InColor
88 Возвращает *this
```

<a id="sym-596528"></a>

## FAudioMaterialButtonStyle::SetButtonPressedOutlineColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 93 · function

```
FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::SetButtonPressedOutlineColor(const FLinearColor & InColor)
```

Границы Ctags · строки 93–93

```
93 Записывает в ButtonPressedOutlineColor значение InColor
93 Возвращает *this
```

<a id="sym-596529"></a>

## FAudioMaterialSliderStyle::FAudioMaterialSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 105 · prototype

```
UE_API FAudioMaterialSliderStyle::FAudioMaterialSliderStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595551)

<a id="sym-596530"></a>

## FAudioMaterialSliderStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 108 · prototype

```
UE_API void FAudioMaterialSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595552)

Комментарий исходника

```
FSlateWidgetStyle
```

<a id="sym-596531"></a>

## FAudioMaterialSliderStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 110 · function

```
const FName FAudioMaterialSliderStyle::GetTypeName() const
```

AST · строки 110–110

```
110 Возвращает TypeName
```

<a id="sym-596532"></a>

## FAudioMaterialSliderStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 111 · prototype

```
UE_API const FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595553)

<a id="sym-596533"></a>

## FAudioMaterialSliderStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 112 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialSliderStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595554)

<a id="sym-596534"></a>

## FAudioMaterialSliderStyle::SetMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 114 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetMaterial(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 114–114

```
114 Записывает в Material значение InMaterialInterface
114 Возвращает *this
```

<a id="sym-596535"></a>

## FAudioMaterialSliderStyle::SetSliderBarBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 119 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetSliderBarBackgroundColor(const FLinearColor & InColor)
```

Границы Ctags · строки 119–119

```
119 Записывает в SliderBackgroundColor значение InColor
119 Возвращает *this
```

<a id="sym-596536"></a>

## FAudioMaterialSliderStyle::SetSliderBarBackgroundAccentColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 124 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetSliderBarBackgroundAccentColor(const FLinearColor & InColor)
```

Границы Ctags · строки 124–124

```
124 Записывает в SliderBackgroundAccentColor значение InColor
124 Возвращает *this
```

<a id="sym-596537"></a>

## FAudioMaterialSliderStyle::SetSliderBarValueMainColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 129 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetSliderBarValueMainColor(const FLinearColor & InColor)
```

Границы Ctags · строки 129–129

```
129 Записывает в SliderValueMainColor значение InColor
129 Возвращает *this
```

<a id="sym-596538"></a>

## FAudioMaterialSliderStyle::SetSliderHandleMainColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 134 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetSliderHandleMainColor(const FLinearColor & InColor)
```

Границы Ctags · строки 134–134

```
134 Записывает в SliderHandleMainColor значение InColor
134 Возвращает *this
```

<a id="sym-596539"></a>

## FAudioMaterialSliderStyle::SetSliderHandleOutlineColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 139 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetSliderHandleOutlineColor(const FLinearColor & InColor)
```

Границы Ctags · строки 139–139

```
139 Записывает в SliderHandleOutlineColor значение InColor
139 Возвращает *this
```

<a id="sym-596540"></a>

## FAudioMaterialSliderStyle::SetTextBoxStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 144 · function

```
FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::SetTextBoxStyle(const FAudioTextBoxStyle & InTextBoxStyle)
```

Границы Ctags · строки 144–144

```
144 Записывает в TextBoxStyle значение InTextBoxStyle
144 Возвращает *this
```

<a id="sym-596541"></a>

## FAudioMaterialKnobStyle::FAudioMaterialKnobStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 156 · prototype

```
UE_API FAudioMaterialKnobStyle::FAudioMaterialKnobStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595555)

<a id="sym-596542"></a>

## FAudioMaterialKnobStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 159 · prototype

```
UE_API void FAudioMaterialKnobStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595557)

Комментарий исходника

```
FSlateWidgetStyle
```

<a id="sym-596543"></a>

## FAudioMaterialKnobStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 161 · function

```
const FName FAudioMaterialKnobStyle::GetTypeName() const
```

AST · строки 161–161

```
161 Возвращает TypeName
```

<a id="sym-596544"></a>

## FAudioMaterialKnobStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 162 · prototype

```
UE_API const FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595556)

<a id="sym-596545"></a>

## FAudioMaterialKnobStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 163 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialKnobStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595558)

<a id="sym-596546"></a>

## FAudioMaterialKnobStyle::SetMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 165 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetMaterial(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 165–165

```
165 Записывает в Material значение InMaterialInterface
165 Возвращает *this
```

<a id="sym-596547"></a>

## FAudioMaterialKnobStyle::SetKnobMainColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 170 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobMainColor(const FLinearColor & InColor)
```

Границы Ctags · строки 170–170

```
170 Записывает в KnobMainColor значение InColor
170 Возвращает *this
```

<a id="sym-596548"></a>

## FAudioMaterialKnobStyle::SetKnobAccentColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 175 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobAccentColor(const FLinearColor & InColor)
```

Границы Ctags · строки 175–175

```
175 Записывает в KnobAccentColor значение InColor
175 Возвращает *this
```

<a id="sym-596549"></a>

## FAudioMaterialKnobStyle::SetKnobShadowColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 180 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobShadowColor(const FLinearColor & InColor)
```

Границы Ctags · строки 180–180

```
180 Записывает в KnobShadowColor значение InColor
180 Возвращает *this
```

<a id="sym-596550"></a>

## FAudioMaterialKnobStyle::SetSmoothBevelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 185 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetSmoothBevelColor(const FLinearColor & InColor)
```

Границы Ctags · строки 185–185

```
185 Записывает в KnobSmoothBevelColor значение InColor
185 Возвращает *this
```

<a id="sym-596551"></a>

## FAudioMaterialKnobStyle::SetKnobIndicatorColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 190 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobIndicatorColor(const FLinearColor & InColor)
```

Границы Ctags · строки 190–190

```
190 Записывает в KnobIndicatorDotColor значение InColor
190 Возвращает *this
```

<a id="sym-596552"></a>

## FAudioMaterialKnobStyle::SetKnobEdgeFillColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 195 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobEdgeFillColor(const FLinearColor & InColor)
```

Границы Ctags · строки 195–195

```
195 Записывает в KnobEdgeFillColor значение InColor
195 Возвращает *this
```

<a id="sym-596553"></a>

## FAudioMaterialKnobStyle::SetKnobBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 200 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobBarColor(const FLinearColor & InColor)
```

Границы Ctags · строки 200–200

```
200 Записывает в KnobBarColor значение InColor
200 Возвращает *this
```

<a id="sym-596554"></a>

## FAudioMaterialKnobStyle::SetKnobBarShadowColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 205 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobBarShadowColor(const FLinearColor & InColor)
```

Границы Ctags · строки 205–205

```
205 Записывает в KnobBarShadowColor значение InColor
205 Возвращает *this
```

<a id="sym-596555"></a>

## FAudioMaterialKnobStyle::SetKnobBarFillMinColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 210 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobBarFillMinColor(const FLinearColor & InColor)
```

Границы Ctags · строки 210–210

```
210 Записывает в KnobBarFillMinColor значение InColor
210 Возвращает *this
```

<a id="sym-596556"></a>

## FAudioMaterialKnobStyle::SetKnobFillMidColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 215 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobFillMidColor(const FLinearColor & InColor)
```

Границы Ctags · строки 215–215

```
215 Записывает в KnobBarFillMidColor значение InColor
215 Возвращает *this
```

<a id="sym-596557"></a>

## FAudioMaterialKnobStyle::SetKnobBarFillMaxColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 220 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobBarFillMaxColor(const FLinearColor & InColor)
```

Границы Ctags · строки 220–220

```
220 Записывает в KnobBarFillMaxColor значение InColor
220 Возвращает *this
```

<a id="sym-596558"></a>

## FAudioMaterialKnobStyle::SetKnobBarFillTintColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 225 · function

```
FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::SetKnobBarFillTintColor(const FLinearColor & InColor)
```

Границы Ctags · строки 225–225

```
225 Записывает в KnobBarFillTintColor значение InColor
225 Возвращает *this
```

<a id="sym-596559"></a>

## FAudioMaterialKnobStyle::SetTextBoxStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 230 · function

```
void FAudioMaterialKnobStyle::SetTextBoxStyle(const FAudioTextBoxStyle & InTextBoxStyle)
```

Выполняет присваивание TextBoxStyle из InTextBoxStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–230

```
230 Записывает в TextBoxStyle значение InTextBoxStyle
```

<a id="sym-596560"></a>

## FAudioMaterialMeterStyle::FAudioMaterialMeterStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 242 · prototype

```
UE_API FAudioMaterialMeterStyle::FAudioMaterialMeterStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595559)

<a id="sym-596561"></a>

## FAudioMaterialMeterStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 245 · prototype

```
UE_API void FAudioMaterialMeterStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595561)

Комментарий исходника

```
FSlateWidgetStyle
```

<a id="sym-596562"></a>

## FAudioMaterialMeterStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 247 · function

```
const FName FAudioMaterialMeterStyle::GetTypeName() const
```

AST · строки 247–247

```
247 Возвращает TypeName
```

<a id="sym-596563"></a>

## FAudioMaterialMeterStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 248 · prototype

```
UE_API const FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595560)

<a id="sym-596564"></a>

## FAudioMaterialMeterStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 249 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialMeterStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595562)

<a id="sym-596565"></a>

## FAudioMaterialMeterStyle::SetMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 251 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMaterial(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 251–251

```
251 Записывает в Material значение InMaterialInterface
251 Возвращает *this
```

<a id="sym-596566"></a>

## FAudioMaterialMeterStyle::SetMeterFillMinColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 256 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMeterFillMinColor(const FLinearColor & InColor)
```

Границы Ctags · строки 256–256

```
256 Записывает в MeterFillMinColor значение InColor
256 Возвращает *this
```

<a id="sym-596567"></a>

## FAudioMaterialMeterStyle::SetMeterFillMidColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 261 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMeterFillMidColor(const FLinearColor & InColor)
```

Границы Ctags · строки 261–261

```
261 Записывает в MeterFillMidColor значение InColor
261 Возвращает *this
```

<a id="sym-596568"></a>

## FAudioMaterialMeterStyle::SetMeterFillMaxColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 266 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMeterFillMaxColor(const FLinearColor & InColor)
```

Границы Ctags · строки 266–266

```
266 Записывает в MeterFillMaxColor значение InColor
266 Возвращает *this
```

<a id="sym-596569"></a>

## FAudioMaterialMeterStyle::SetMeterOffFillColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 271 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMeterOffFillColor(const FLinearColor & InColor)
```

Границы Ctags · строки 271–271

```
271 Записывает в MeterFillBackgroundColor значение InColor
271 Возвращает *this
```

<a id="sym-596570"></a>

## FAudioMaterialMeterStyle::SetMeterpadding

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 276 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetMeterpadding(const FVector2D InPadding)
```

Границы Ctags · строки 276–276

```
276 Записывает в MeterPadding значение InPadding
276 Возвращает *this
```

<a id="sym-596571"></a>

## FAudioMaterialMeterStyle::SetValueRangeDb

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 281 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetValueRangeDb(const FVector2D & InValueRangeDb)
```

Границы Ctags · строки 281–281

```
281 Записывает в ValueRangeDb значение InValueRangeDb
281 Возвращает *this
```

<a id="sym-596572"></a>

## FAudioMaterialMeterStyle::SetShowScale

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 286 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetShowScale(bool bInShowScale)
```

Границы Ctags · строки 286–286

```
286 Записывает в bShowScale значение bInShowScale
286 Возвращает *this
```

<a id="sym-596573"></a>

## FAudioMaterialMeterStyle::SetScaleSide

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 291 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetScaleSide(bool bInScaleSide)
```

Границы Ctags · строки 291–291

```
291 Записывает в bScaleSide значение bInScaleSide
291 Возвращает *this
```

<a id="sym-596574"></a>

## FAudioMaterialMeterStyle::SetScaleHashOffset

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 296 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetScaleHashOffset(float InScaleHashOffset)
```

Границы Ctags · строки 296–296

```
296 Записывает в ScaleHashOffset значение InScaleHashOffset
296 Возвращает *this
```

<a id="sym-596575"></a>

## FAudioMaterialMeterStyle::SetScaleHashWidth

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 301 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetScaleHashWidth(float InScaleHashWidth)
```

Границы Ctags · строки 301–301

```
301 Записывает в ScaleHashWidth значение InScaleHashWidth
301 Возвращает *this
```

<a id="sym-596576"></a>

## FAudioMaterialMeterStyle::SetScaleHashHeight

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 306 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetScaleHashHeight(float InScaleHashHeight)
```

Границы Ctags · строки 306–306

```
306 Записывает в ScaleHashHeight значение InScaleHashHeight
306 Возвращает *this
```

<a id="sym-596577"></a>

## FAudioMaterialMeterStyle::SetDecibelsPerHash

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 311 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetDecibelsPerHash(float InDecibelsPerHash)
```

Границы Ctags · строки 311–311

```
311 Записывает в DecibelsPerHash значение InDecibelsPerHash
311 Возвращает *this
```

<a id="sym-596578"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 316 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const FSlateFontInfo & InFont)
```

Границы Ctags · строки 316–316

```
316 Записывает в Font значение InFont
316 Возвращает *this
```

<a id="sym-596579"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 317 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(TSharedPtr<const FCompositeFont> InCompositeFont,const int32 InSize,const FName & InTypefaceFontName=NAME_None)
```

Границы Ctags · строки 317–317

```
317 Записывает в Font значение FSlateFontInfo(InCompositeFont, InSize, InTypefaceFontName)
317 Возвращает *this
```

<a id="sym-596580"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 318 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const UObject * InFontObject,const int32 InSize,const FName & InTypefaceFontName=NAME_None)
```

Границы Ctags · строки 318–318

```
318 Записывает в Font значение FSlateFontInfo(InFontObject, InSize, InTypefaceFontName)
318 Возвращает *this
```

<a id="sym-596581"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 321 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const FName & InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595563)

<a id="sym-596582"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 323 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const FString & InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595564)

<a id="sym-596583"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 325 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const WIDECHAR * InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595565)

<a id="sym-596584"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 327 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const ANSICHAR * InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595566)

<a id="sym-596585"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 329 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const FName & InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595567)

<a id="sym-596586"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 331 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595568)

<a id="sym-596587"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 333 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const WIDECHAR * InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595569)

<a id="sym-596588"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 335 · prototype

```
UE_API FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const ANSICHAR * InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595570)

<a id="sym-596589"></a>

## FAudioMaterialMeterStyle::SetFontSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 337 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontSize(uint16 InSize)
```

Границы Ctags · строки 337–337

```
337 Записывает в Font.Size значение InSize
337 Возвращает *this
```

<a id="sym-596590"></a>

## FAudioMaterialMeterStyle::SetTypefaceFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 338 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetTypefaceFontName(const FName & InTypefaceFontName)
```

Границы Ctags · строки 338–338

```
338 Записывает в Font.TypefaceFontName значение InTypefaceFontName
338 Возвращает *this
```

<a id="sym-596591"></a>

## FAudioMaterialEnvelopeStyle::FAudioMaterialEnvelopeStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 350 · prototype

```
UE_API FAudioMaterialEnvelopeStyle::FAudioMaterialEnvelopeStyle()
```

[Разбор связанной реализации](symbols-0596.md#sym-595571)

<a id="sym-596592"></a>

## FAudioMaterialEnvelopeStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 353 · prototype

```
UE_API void FAudioMaterialEnvelopeStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595573)

Комментарий исходника

```
FSlateWidgetStyle
```

<a id="sym-596593"></a>

## FAudioMaterialEnvelopeStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 355 · function

```
const FName FAudioMaterialEnvelopeStyle::GetTypeName() const
```

AST · строки 355–355

```
355 Возвращает TypeName
```

<a id="sym-596594"></a>

## FAudioMaterialEnvelopeStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 356 · prototype

```
UE_API const FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595572)

<a id="sym-596595"></a>

## FAudioMaterialEnvelopeStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 357 · prototype

```
UE_API UMaterialInstanceDynamic * FAudioMaterialEnvelopeStyle::CreateDynamicMaterial(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595574)

<a id="sym-596596"></a>

## FAudioMaterialEnvelopeStyle::SetMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 359 · function

```
FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::SetMaterial(UMaterialInterface * InMaterialInterface)
```

Границы Ctags · строки 359–359

```
359 Записывает в Material значение InMaterialInterface
359 Возвращает *this
```

<a id="sym-596597"></a>

## FAudioMaterialEnvelopeStyle::SetEnvelopeCurveColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 363 · function

```
FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::SetEnvelopeCurveColor(const FLinearColor & InColor)
```

Границы Ctags · строки 363–363

```
363 Записывает в CurveColor значение InColor
363 Возвращает *this
```

<a id="sym-596598"></a>

## FAudioMaterialEnvelopeStyle::SetEnvelopeBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 367 · function

```
FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::SetEnvelopeBackgroundColor(const FLinearColor & InColor)
```

Границы Ctags · строки 367–367

```
367 Записывает в BackgroundColor значение InColor
367 Возвращает *this
```

<a id="sym-596599"></a>

## FAudioMaterialEnvelopeStyle::SetEnvelopeOutlineColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlateTypes.h, строка 371 · function

```
FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::SetEnvelopeOutlineColor(const FLinearColor & InColor)
```

Границы Ctags · строки 371–371

```
371 Записывает в OutlineColor значение InColor
371 Возвращает *this
```

<a id="sym-596600"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSliderMouseCaptureBeginEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSliderMouseCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596601"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSliderMouseCaptureEndEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSliderMouseCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596602"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnSliderFloatValueChangedEvent,float,Value)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSliderFloatValueChangedEvent,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-596603"></a>

## UAudioMaterialSlider::UAudioMaterialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 31 · prototype

```
UE_API UAudioMaterialSlider::UAudioMaterialSlider(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0596.md#sym-595575)

<a id="sym-596604"></a>

## UAudioMaterialSlider::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 40 · prototype

```
UE_API const FText UAudioMaterialSlider::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595576)

<a id="sym-596605"></a>

## UAudioMaterialSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 44 · prototype

```
UE_API void UAudioMaterialSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595577)

Комментарий исходника

```
UWidget
```

<a id="sym-596606"></a>

## UAudioMaterialSlider::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 48 · prototype

```
UE_API void UAudioMaterialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595578)

Комментарий исходника

```
UVisual
```

<a id="sym-596607"></a>

## UAudioMaterialSlider::GetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 53 · prototype

```
UE_API float UAudioMaterialSlider::GetValue() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595579)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-596608"></a>

## UAudioMaterialSlider::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 57 · prototype

```
UE_API void UAudioMaterialSlider::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595580)

Комментарий исходника

```
Sets the current value of the slider. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596609"></a>

## UAudioMaterialSlider::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 61 · prototype

```
UE_API void UAudioMaterialSlider::SetTuneSpeed(const float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595581)

Комментарий исходника

```
Set the tune speed of the slider. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596610"></a>

## UAudioMaterialSlider::GetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 65 · prototype

```
UE_API float UAudioMaterialSlider::GetTuneSpeed() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595582)

Комментарий исходника

```
Get slider tune speed
```

<a id="sym-596611"></a>

## UAudioMaterialSlider::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 69 · prototype

```
UE_API void UAudioMaterialSlider::SetFineTuneSpeed(const float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595583)

Комментарий исходника

```
Set the fine-tune speed of the slider. InValue is Clamped between 0.f - 1.f
```

<a id="sym-596612"></a>

## UAudioMaterialSlider::GetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 73 · prototype

```
UE_API float UAudioMaterialSlider::GetFineTuneSpeed() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595584)

Комментарий исходника

```
Get slider fine-tune speed
```

<a id="sym-596613"></a>

## UAudioMaterialSlider::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 77 · prototype

```
UE_API void UAudioMaterialSlider::SetLocked(bool bInLocked)
```

[Разбор связанной реализации](symbols-0596.md#sym-595585)

Комментарий исходника

```
Set the slider to be interactive or fixed
```

<a id="sym-596614"></a>

## UAudioMaterialSlider::GetIsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 81 · prototype

```
UE_API bool UAudioMaterialSlider::GetIsLocked() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595586)

Комментарий исходника

```
Get whether the slider is interactive or fixed.
```

<a id="sym-596615"></a>

## UAudioMaterialSlider::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 85 · prototype

```
UE_API void UAudioMaterialSlider::SetMouseUsesStep(bool bInUsesStep)
```

[Разбор связанной реализации](symbols-0596.md#sym-595587)

Комментарий исходника

```
Sets the slider to use steps when turning On Mouse move
```

<a id="sym-596616"></a>

## UAudioMaterialSlider::GetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 89 · prototype

```
UE_API bool UAudioMaterialSlider::GetMouseUsesStep() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595588)

Комментарий исходника

```
Get whether the slider uses steps when turning On Mouse move
```

<a id="sym-596617"></a>

## UAudioMaterialSlider::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 93 · prototype

```
UE_API void UAudioMaterialSlider::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595589)

Комментарий исходника

```
Sets the amount to adjust the value when using steps
```

<a id="sym-596618"></a>

## UAudioMaterialSlider::GetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 97 · prototype

```
UE_API float UAudioMaterialSlider::GetStepSize() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595590)

Комментарий исходника

```
Get Step Size
```

<a id="sym-596619"></a>

## UAudioMaterialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 116 · prototype

```
UE_API TSharedRef<SWidget> UAudioMaterialSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595591)

Комментарий исходника

```
UWidget
```

<a id="sym-596620"></a>

## UAudioMaterialSlider::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 119 · prototype

```
UE_API void UAudioMaterialSlider::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595592)

<a id="sym-596621"></a>

## UAudioMaterialSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 120 · prototype

```
UE_API void UAudioMaterialSlider::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0596.md#sym-595593)

<a id="sym-596622"></a>

## UAudioMaterialSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialSlider.h, строка 121 · prototype

```
UE_API void UAudioMaterialSlider::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0596.md#sym-595594)

<a id="sym-596623"></a>

## UAudioMaterialKnobWidgetStyle::GetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialStyleContainers.h, строка 21 · function

```
const struct FSlateWidgetStyle * const UAudioMaterialKnobWidgetStyle::GetStyle() const
```

AST · строки 21–24

```
23 Возвращает static_cast<const struct FSlateWidgetStyle*>(&KnobStyle)
```

<a id="sym-596624"></a>

## UAudioMaterialMeterWidgetStyle::GetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialStyleContainers.h, строка 38 · function

```
const struct FSlateWidgetStyle * const UAudioMaterialMeterWidgetStyle::GetStyle() const
```

AST · строки 38–41

```
40 Возвращает static_cast<const struct FSlateWidgetStyle*>(&MeterStyle)
```

<a id="sym-596625"></a>

## UAudioMaterialButtonWidgetStyle::GetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialStyleContainers.h, строка 55 · function

```
const struct FSlateWidgetStyle * const UAudioMaterialButtonWidgetStyle::GetStyle() const
```

AST · строки 55–58

```
57 Возвращает static_cast<const struct FSlateWidgetStyle*>(&ButtonStyle)
```

<a id="sym-596626"></a>

## UAudioMaterialSliderWidgetStyle::GetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/AudioMaterialStyleContainers.h, строка 72 · function

```
const struct FSlateWidgetStyle * const UAudioMaterialSliderWidgetStyle::GetStyle() const
```

AST · строки 72–75

```
74 Возвращает static_cast<const struct FSlateWidgetStyle*>(&SliderStyle)
```

<a id="sym-596627"></a>

## SAudioMaterialButton::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 24 · function

```
SAudioMaterialButton::SLATE_BEGIN_ARGS(SAudioMaterialButton)
```

AST · строки 24–26

```
25 Инициализирует — : _AudioMaterialButtonStyle(&FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialButtonStyle>("AudioMaterialButton.Style"))
26 Пустое тело функции.
```

<a id="sym-596628"></a>

## SAudioMaterialButton::SLATE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 29 · prototype

```
SAudioMaterialButton::SLATE_ARGUMENT(TWeakObjectPtr<UObject>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owner object
```

<a id="sym-596629"></a>

## SAudioMaterialButton::SetPressedState

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 52 · prototype

```
UE_API void SAudioMaterialButton::SetPressedState(bool InPressedState)
```

Комментарий исходника

```
Press the button
```

<a id="sym-596630"></a>

## SAudioMaterialButton::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 55 · prototype

```
UE_API UMaterialInstanceDynamic * SAudioMaterialButton::ApplyNewMaterial()
```

[Разбор связанной реализации](symbols-0596.md#sym-595597)

Комментарий исходника

```
Apply new material to be used to render the Slate.
```

<a id="sym-596631"></a>

## SAudioMaterialButton::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 58 · prototype

```
UE_API void SAudioMaterialButton::SetDesiredSizeOverride(const FVector2D InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595598)

Комментарий исходника

```
Set desired size of the Slate
```

<a id="sym-596632"></a>

## SAudioMaterialButton::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 73 · prototype

```
UE_API int32 SAudioMaterialButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595599)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-596633"></a>

## SAudioMaterialButton::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 74 · prototype

```
UE_API FVector2D SAudioMaterialButton::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595600)

<a id="sym-596634"></a>

## SAudioMaterialButton::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 75 · prototype

```
UE_API FReply SAudioMaterialButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595601)

<a id="sym-596635"></a>

## SAudioMaterialButton::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 76 · prototype

```
UE_API FReply SAudioMaterialButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595602)

<a id="sym-596636"></a>

## SAudioMaterialButton::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 77 · prototype

```
UE_API void SAudioMaterialButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595603)

<a id="sym-596637"></a>

## SAudioMaterialButton::CommitNewState

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialButton.h, строка 82 · prototype

```
void SAudioMaterialButton::CommitNewState(bool InPressedState)
```

[Разбор связанной реализации](symbols-0596.md#sym-595604)

Комментарий исходника

```
Commits new state
```

<a id="sym-596638"></a>

## SAudioMaterialEnvelope::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialEnvelope.h, строка 21 · function

```
SAudioMaterialEnvelope::SLATE_BEGIN_ARGS(SAudioMaterialEnvelope)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-596639"></a>

## SAudioMaterialEnvelope::SLATE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialEnvelope.h, строка 25 · prototype

```
SAudioMaterialEnvelope::SLATE_ARGUMENT(TWeakObjectPtr<UObject>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owner object
```

<a id="sym-596640"></a>

## SAudioMaterialEnvelope::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialEnvelope.h, строка 41 · prototype

```
UE_API int32 SAudioMaterialEnvelope::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Комментарий исходника

```
SWidget overrides
```

<a id="sym-596641"></a>

## SAudioMaterialEnvelope::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialEnvelope.h, строка 42 · prototype

```
UE_API FVector2D SAudioMaterialEnvelope::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595607)

<a id="sym-596642"></a>

## SAudioMaterialEnvelope::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialEnvelope.h, строка 45 · prototype

```
UE_API UMaterialInstanceDynamic * SAudioMaterialEnvelope::ApplyNewMaterial()
```

[Разбор связанной реализации](symbols-0596.md#sym-595608)

Комментарий исходника

```
Apply new material to be used to render the Slate.
```

<a id="sym-596643"></a>

## SAudioMaterialKnob::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 23 · function

```
SAudioMaterialKnob::SLATE_BEGIN_ARGS(SAudioMaterialKnob)
```

AST · строки 23–31

```
24 Инициализирует — : _TuneSpeed(0.2f) , _FineTuneSpeed(0.05f) , _IsFocusable(true) , _Locked(false) , _MouseUsesStep(false) , _StepSize(0.01f) , _AudioMaterialKnobStyle(&FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialKnobStyle>("AudioMaterialKnob.Style"))
31 Пустое тело функции.
```

<a id="sym-596644"></a>

## SAudioMaterialKnob::SLATE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 34 · prototype

```
SAudioMaterialKnob::SLATE_ARGUMENT(TWeakObjectPtr<UObject>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owner object
```

<a id="sym-596645"></a>

## SAudioMaterialKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 78 · prototype

```
UE_API void SAudioMaterialKnob::SetValue(const TAttribute<float> & InValueAttribute)
```

Комментарий исходника

```
Set the Value attribute
```

<a id="sym-596646"></a>

## SAudioMaterialKnob::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 81 · prototype

```
UE_API void SAudioMaterialKnob::SetTuneSpeed(const float InMouseSpeed)
```

[Разбор связанной реализации](symbols-0596.md#sym-595611)

Комментарий исходника

```
Set the TuneSpeed attribute
```

<a id="sym-596647"></a>

## SAudioMaterialKnob::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 84 · prototype

```
UE_API void SAudioMaterialKnob::SetFineTuneSpeed(const float InMouseFineTuneSpeed)
```

[Разбор связанной реализации](symbols-0596.md#sym-595612)

Комментарий исходника

```
Set the FineTuneSpeed attribute
```

<a id="sym-596648"></a>

## SAudioMaterialKnob::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 87 · prototype

```
UE_API void SAudioMaterialKnob::SetLocked(const bool InLocked)
```

[Разбор связанной реализации](symbols-0596.md#sym-595613)

Комментарий исходника

```
Set the bLocked attribute
```

<a id="sym-596649"></a>

## SAudioMaterialKnob::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 90 · prototype

```
UE_API void SAudioMaterialKnob::SetMouseUsesStep(const bool InUsesStep)
```

[Разбор связанной реализации](symbols-0596.md#sym-595614)

Комментарий исходника

```
See the bMouseUsesStep attribute
```

<a id="sym-596650"></a>

## SAudioMaterialKnob::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 93 · prototype

```
UE_API void SAudioMaterialKnob::SetStepSize(const float InStepSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595615)

Комментарий исходника

```
Set the StepSize attribute
```

<a id="sym-596651"></a>

## SAudioMaterialKnob::IsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 96 · prototype

```
UE_API bool SAudioMaterialKnob::IsLocked() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595616)

Комментарий исходника

```
@return Is the knob interaction locked or not?
```

<a id="sym-596652"></a>

## SAudioMaterialKnob::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 99 · prototype

```
UE_API UMaterialInstanceDynamic * SAudioMaterialKnob::ApplyNewMaterial()
```

[Разбор связанной реализации](symbols-0596.md#sym-595617)

Комментарий исходника

```
Apply new material to be used to render the Slate.
```

<a id="sym-596653"></a>

## SAudioMaterialKnob::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 101 · prototype

```
UE_API const float SAudioMaterialKnob::GetOutputValue(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595618)

<a id="sym-596654"></a>

## SAudioMaterialKnob::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 102 · prototype

```
UE_API const float SAudioMaterialKnob::GetSliderValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595619)

<a id="sym-596655"></a>

## SAudioMaterialKnob::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 105 · prototype

```
UE_API void SAudioMaterialKnob::SetOutputRange(const FVector2D Range)
```

[Разбор связанной реализации](symbols-0596.md#sym-595620)

Комментарий исходника

```
Set the output range of the Knob
```

<a id="sym-596656"></a>

## SAudioMaterialKnob::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 108 · prototype

```
UE_API void SAudioMaterialKnob::SetDesiredSizeOverride(const FVector2D Size)
```

[Разбор связанной реализации](symbols-0596.md#sym-595621)

Комментарий исходника

```
Set desired size of the Slate
```

<a id="sym-596657"></a>

## SAudioMaterialKnob::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 127 · prototype

```
UE_API int32 SAudioMaterialKnob::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595622)

Комментарий исходника

```
SWidget
```

<a id="sym-596658"></a>

## SAudioMaterialKnob::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 128 · prototype

```
UE_API FVector2D SAudioMaterialKnob::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595623)

<a id="sym-596659"></a>

## SAudioMaterialKnob::OnMouseMove

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 129 · prototype

```
UE_API FReply SAudioMaterialKnob::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595624)

<a id="sym-596660"></a>

## SAudioMaterialKnob::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 130 · prototype

```
UE_API FReply SAudioMaterialKnob::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595625)

<a id="sym-596661"></a>

## SAudioMaterialKnob::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 131 · prototype

```
UE_API FReply SAudioMaterialKnob::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595626)

<a id="sym-596662"></a>

## SAudioMaterialKnob::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 132 · prototype

```
UE_API void SAudioMaterialKnob::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595627)

<a id="sym-596663"></a>

## SAudioMaterialKnob::OnKeyDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 133 · prototype

```
UE_API FReply SAudioMaterialKnob::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595628)

<a id="sym-596664"></a>

## SAudioMaterialKnob::OnKeyUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 134 · prototype

```
UE_API FReply SAudioMaterialKnob::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595629)

<a id="sym-596665"></a>

## SAudioMaterialKnob::SupportsKeyboardFocus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 135 · prototype

```
UE_API bool SAudioMaterialKnob::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595630)

<a id="sym-596666"></a>

## SAudioMaterialKnob::IsInteractable

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 136 · prototype

```
UE_API bool SAudioMaterialKnob::IsInteractable() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595631)

<a id="sym-596667"></a>

## SAudioMaterialKnob::CommitValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialKnob.h, строка 151 · prototype

```
void SAudioMaterialKnob::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595632)

Комментарий исходника

```
Commits new value
```

<a id="sym-596668"></a>

## SAudioMaterialLabeledKnob::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 26 · function

```
SAudioMaterialLabeledKnob::SLATE_BEGIN_ARGS(SAudioMaterialLabeledKnob)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-596669"></a>

## SAudioMaterialLabeledKnob::SLATE_ATTRIBUTE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 30 · prototype

```
SAudioMaterialLabeledKnob::SLATE_ATTRIBUTE(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A value representing the normalized linear (0 - 1) knobs value position.
```

<a id="sym-596670"></a>

## SAudioMaterialLabeledKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 62 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetValue(float InValueAttribute)
```

Комментарий исходника

```
Set the Value attribute
```

<a id="sym-596671"></a>

## SAudioMaterialLabeledKnob::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 65 · prototype

```
UE_API const float SAudioMaterialLabeledKnob::GetOutputValue(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595637)

Комментарий исходника

```
SAudioInputWidget
```

<a id="sym-596672"></a>

## SAudioMaterialLabeledKnob::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 66 · prototype

```
UE_API const float SAudioMaterialLabeledKnob::GetSliderValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595638)

<a id="sym-596673"></a>

## SAudioMaterialLabeledKnob::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 67 · prototype

```
UE_API const float SAudioMaterialLabeledKnob::GetOutputValueForText(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595639)

<a id="sym-596674"></a>

## SAudioMaterialLabeledKnob::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 68 · prototype

```
UE_API const float SAudioMaterialLabeledKnob::GetSliderValueForText(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595640)

<a id="sym-596675"></a>

## SAudioMaterialLabeledKnob::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 73 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetSliderValue(float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595641)

Комментарий исходника

```
Set the knob's linear (0-1 normalized) value.
```

<a id="sym-596676"></a>

## SAudioMaterialLabeledKnob::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 74 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetOutputRange(const FVector2D InRange)
```

[Разбор связанной реализации](symbols-0596.md#sym-595642)

<a id="sym-596677"></a>

## SAudioMaterialLabeledKnob::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 75 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetDesiredSizeOverride(const FVector2D Size)
```

[Разбор связанной реализации](symbols-0596.md#sym-595644)

<a id="sym-596678"></a>

## SAudioMaterialLabeledKnob::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 76 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetLabelBackgroundColor(FSlateColor InColor)
```

[Разбор связанной реализации](symbols-0596.md#sym-595645)

<a id="sym-596679"></a>

## SAudioMaterialLabeledKnob::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 77 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetUnitsText(const FText Units)
```

[Разбор связанной реализации](symbols-0596.md#sym-595646)

<a id="sym-596680"></a>

## SAudioMaterialLabeledKnob::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 78 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595647)

<a id="sym-596681"></a>

## SAudioMaterialLabeledKnob::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 79 · prototype

```
UE_API void SAudioMaterialLabeledKnob::SetShowUnitsText(const bool bShowUnitsText)
```

[Разбор связанной реализации](symbols-0596.md#sym-595648)

<a id="sym-596682"></a>

## SAudioMaterialLabeledKnob::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledKnob.h, строка 99 · prototype

```
UE_API FVector2D SAudioMaterialLabeledKnob::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595643)

Комментарий исходника

```
SWidget
```

<a id="sym-596683"></a>

## SAudioMaterialLabeledSlider::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 27 · function

```
SAudioMaterialLabeledSlider::SLATE_BEGIN_ARGS(SAudioMaterialLabeledSlider)
```

AST · строки 27–29

```
28 Инициализирует — : _Style(&FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialSliderStyle>("AudioMaterialSlider.Style"))
29 Пустое тело функции.
```

<a id="sym-596684"></a>

## SAudioMaterialLabeledSlider::SLATE_STYLE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 32 · prototype

```
SAudioMaterialLabeledSlider::SLATE_STYLE_ARGUMENT(FAudioMaterialSliderStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The style used to draw the slider.
```

<a id="sym-596685"></a>

## SAudioMaterialLabeledSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 69 · prototype

```
UE_API void SAudioMaterialLabeledSlider::Construct(const SAudioMaterialLabeledSlider::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0596.md#sym-595649)

Комментарий исходника

```
Construct the widget.
```

<a id="sym-596686"></a>

## SAudioMaterialLabeledSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 70 · prototype

```
UE_API const float SAudioMaterialLabeledSlider::GetOutputValue(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595657)

<a id="sym-596687"></a>

## SAudioMaterialLabeledSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 71 · prototype

```
UE_API const float SAudioMaterialLabeledSlider::GetSliderValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595660)

<a id="sym-596688"></a>

## SAudioMaterialLabeledSlider::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 72 · prototype

```
UE_API const float SAudioMaterialLabeledSlider::GetOutputValueForText(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595658)

<a id="sym-596689"></a>

## SAudioMaterialLabeledSlider::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 73 · prototype

```
UE_API const float SAudioMaterialLabeledSlider::GetSliderValueForText(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595659)

<a id="sym-596690"></a>

## SAudioMaterialLabeledSlider::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 79 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetSliderValue(float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595653)

Комментарий исходника

```
Set the slider's linear (0-1 normalized) value.
```

<a id="sym-596691"></a>

## SAudioMaterialLabeledSlider::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 80 · prototype

```
UE_API FVector2D SAudioMaterialLabeledSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595655)

<a id="sym-596692"></a>

## SAudioMaterialLabeledSlider::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 81 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetDesiredSizeOverride(const FVector2D DesiredSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595656)

<a id="sym-596693"></a>

## SAudioMaterialLabeledSlider::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 83 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0596.md#sym-595654)

<a id="sym-596694"></a>

## SAudioMaterialLabeledSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 84 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetOutputRange(const FVector2D InRange)
```

[Разбор связанной реализации](symbols-0596.md#sym-595661)

<a id="sym-596695"></a>

## SAudioMaterialLabeledSlider::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 87 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetLabelBackgroundColor(FSlateColor InColor)
```

[Разбор связанной реализации](symbols-0596.md#sym-595662)

Комментарий исходника

```
Text label functions
```

<a id="sym-596696"></a>

## SAudioMaterialLabeledSlider::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 88 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetUnitsText(const FText Units)
```

[Разбор связанной реализации](symbols-0596.md#sym-595663)

<a id="sym-596697"></a>

## SAudioMaterialLabeledSlider::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 89 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595664)

<a id="sym-596698"></a>

## SAudioMaterialLabeledSlider::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 90 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetValueTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595665)

<a id="sym-596699"></a>

## SAudioMaterialLabeledSlider::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 91 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

[Разбор связанной реализации](symbols-0596.md#sym-595666)

<a id="sym-596700"></a>

## SAudioMaterialLabeledSlider::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 92 · prototype

```
UE_API void SAudioMaterialLabeledSlider::SetShowUnitsText(const bool bShowUnitsText)
```

[Разбор связанной реализации](symbols-0596.md#sym-595667)

<a id="sym-596701"></a>

## SAudioMaterialLabeledSlider::CreateWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialLabeledSlider.h, строка 130 · prototype

```
TSharedRef<SWidgetSwitcher> SAudioMaterialLabeledSlider::CreateWidgetLayout()
```

[Разбор связанной реализации](symbols-0596.md#sym-595668)

<a id="sym-596702"></a>

## SAudioMaterialMeter::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 25 · function

```
SAudioMaterialMeter::SLATE_BEGIN_ARGS(SAudioMaterialMeter)
```

AST · строки 25–28

```
26 Инициализирует — : _Orientation(EOrientation::Orient_Vertical) , _AudioMaterialMeterStyle(&FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialMeterStyle>("AudioMaterialMeter.Style"))
28 Пустое тело функции.
```

<a id="sym-596703"></a>

## SAudioMaterialMeter::SLATE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 31 · prototype

```
SAudioMaterialMeter::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The meter's orientation.
```

<a id="sym-596704"></a>

## SAudioMaterialMeter::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 50 · prototype

```
UE_API int32 SAudioMaterialMeter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Комментарий исходника

```
SWidget
```

<a id="sym-596705"></a>

## SAudioMaterialMeter::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 51 · prototype

```
UE_API FVector2D SAudioMaterialMeter::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595671)

<a id="sym-596706"></a>

## SAudioMaterialMeter::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 55 · prototype

```
UE_API void SAudioMaterialMeter::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0596.md#sym-595672)

Комментарий исходника

```
Set the Orientation attribute
```

<a id="sym-596707"></a>

## SAudioMaterialMeter::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 58 · prototype

```
UE_API TArray<TWeakObjectPtr<UMaterialInstanceDynamic>> SAudioMaterialMeter::ApplyNewMaterial()
```

[Разбор связанной реализации](symbols-0596.md#sym-595673)

Комментарий исходника

```
Apply new material to be used to render the Meter.
```

<a id="sym-596708"></a>

## SAudioMaterialMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 61 · prototype

```
UE_API void SAudioMaterialMeter::SetMeterChannelInfo(const TAttribute<TArray<FMeterChannelInfo>> & InMeterChannelInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595674)

Комментарий исходника

```
Set the MeterChannelInfo attribute
```

<a id="sym-596709"></a>

## SAudioMaterialMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 64 · prototype

```
UE_API TArray<FMeterChannelInfo> SAudioMaterialMeter::GetMeterChannelInfo() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595675)

Комментарий исходника

```
Get the MeterChannelInfo attribute
```

<a id="sym-596710"></a>

## SAudioMaterialMeter::GetScaleWidth

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialMeter.h, строка 69 · prototype

```
float SAudioMaterialMeter::GetScaleWidth() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595676)

Комментарий исходника

```
Returns the scale width based off font size and hash width
```

<a id="sym-596711"></a>

## SAudioMaterialSlider::SLATE_BEGIN_ARGS

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 22 · function

```
SAudioMaterialSlider::SLATE_BEGIN_ARGS(SAudioMaterialSlider)
```

AST · строки 22–29

```
23 Инициализирует — : _TuneSpeed(0.2f) , _FineTuneSpeed(0.05f) , _IsFocusable(true) , _Locked(false) , _MouseUsesStep(false) , _StepSize(0.01f)
29 Пустое тело функции.
```

<a id="sym-596712"></a>

## SAudioMaterialSlider::SLATE_ARGUMENT

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 32 · prototype

```
SAudioMaterialSlider::SLATE_ARGUMENT(TWeakObjectPtr<UObject>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owner object
```

<a id="sym-596713"></a>

## SAudioMaterialSlider::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 81 · prototype

```
UE_API int32 SAudioMaterialSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Комментарий исходника

```
SWidget overrides
```

<a id="sym-596714"></a>

## SAudioMaterialSlider::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 82 · prototype

```
UE_API FVector2D SAudioMaterialSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595679)

<a id="sym-596715"></a>

## SAudioMaterialSlider::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 85 · prototype

```
UE_API void SAudioMaterialSlider::SetValue(TAttribute<float> InValueAttribute)
```

[Разбор связанной реализации](symbols-0596.md#sym-595680)

Комментарий исходника

```
Set the Value attribute
```

<a id="sym-596716"></a>

## SAudioMaterialSlider::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 88 · prototype

```
UE_API void SAudioMaterialSlider::SetTuneSpeed(const float InMouseTuneSpeed)
```

[Разбор связанной реализации](symbols-0596.md#sym-595681)

Комментарий исходника

```
Set the TuneSpeed attribute
```

<a id="sym-596717"></a>

## SAudioMaterialSlider::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 91 · prototype

```
UE_API void SAudioMaterialSlider::SetFineTuneSpeed(const float InMouseFineTuneSpeed)
```

[Разбор связанной реализации](symbols-0596.md#sym-595682)

Комментарий исходника

```
Set the FineTuneSpeed attribute
```

<a id="sym-596718"></a>

## SAudioMaterialSlider::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 94 · prototype

```
UE_API void SAudioMaterialSlider::SetMouseUsesStep(const bool InUsesStep)
```

[Разбор связанной реализации](symbols-0596.md#sym-595683)

Комментарий исходника

```
See the bMouseUsesStep attribute
```

<a id="sym-596719"></a>

## SAudioMaterialSlider::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 97 · prototype

```
UE_API void SAudioMaterialSlider::SetStepSize(const float InStepSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595684)

Комментарий исходника

```
Set the StepSize attribute
```

<a id="sym-596720"></a>

## SAudioMaterialSlider::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 100 · prototype

```
UE_API void SAudioMaterialSlider::SetLocked(const bool bInLocked)
```

[Разбор связанной реализации](symbols-0596.md#sym-595685)

Комментарий исходника

```
Set the bLocked attribute
```

<a id="sym-596721"></a>

## SAudioMaterialSlider::IsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 103 · prototype

```
UE_API bool SAudioMaterialSlider::IsLocked() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595686)

Комментарий исходника

```
@return Is the knob interaction locked or not?
```

<a id="sym-596722"></a>

## SAudioMaterialSlider::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 106 · prototype

```
UE_API void SAudioMaterialSlider::ApplyNewMaterial()
```

[Разбор связанной реализации](symbols-0596.md#sym-595687)

Комментарий исходника

```
Apply new material to be used to render the Slate.
```

<a id="sym-596723"></a>

## SAudioMaterialSlider::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 109 · prototype

```
UE_API void SAudioMaterialSlider::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0596.md#sym-595688)

Комментарий исходника

```
Set the orientation of the slider
```

<a id="sym-596724"></a>

## SAudioMaterialSlider::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 112 · prototype

```
UE_API FReply SAudioMaterialSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595689)

Комментарий исходника

```
SWidget
```

<a id="sym-596725"></a>

## SAudioMaterialSlider::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 113 · prototype

```
UE_API FReply SAudioMaterialSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595690)

<a id="sym-596726"></a>

## SAudioMaterialSlider::OnMouseMove

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 114 · prototype

```
UE_API FReply SAudioMaterialSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595691)

<a id="sym-596727"></a>

## SAudioMaterialSlider::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 115 · prototype

```
UE_API void SAudioMaterialSlider::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595692)

<a id="sym-596728"></a>

## SAudioMaterialSlider::OnKeyDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 116 · prototype

```
UE_API FReply SAudioMaterialSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595693)

<a id="sym-596729"></a>

## SAudioMaterialSlider::OnKeyUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 117 · prototype

```
UE_API FReply SAudioMaterialSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0596.md#sym-595694)

<a id="sym-596730"></a>

## SAudioMaterialSlider::SupportsKeyboardFocus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 118 · prototype

```
UE_API bool SAudioMaterialSlider::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595695)

<a id="sym-596731"></a>

## SAudioMaterialSlider::IsInteractable

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 119 · prototype

```
UE_API bool SAudioMaterialSlider::IsInteractable() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595696)

<a id="sym-596732"></a>

## SAudioMaterialSlider::CommitValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMaterialSlate/SAudioMaterialSlider.h, строка 143 · prototype

```
void SAudioMaterialSlider::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595697)

Комментарий исходника

```
Commits the specified slider value.

@param NewValue The value to commit.
```

<a id="sym-596733"></a>

## FAudioMeterDefaultColorStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 41 · prototype

```
UE_API const FAudioMeterDefaultColorStyle & FAudioMeterDefaultColorStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595712)

<a id="sym-596734"></a>

## FAudioMeterDefaultColorStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 43 · function

```
const FName FAudioMeterDefaultColorStyle::GetTypeName() const
```

AST · строки 43–43

```
43 Возвращает TypeName
```

<a id="sym-596735"></a>

## UAudioMeter::DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 65 · prototype

```
UAudioMeter::DECLARE_DYNAMIC_DELEGATE_RetVal(TArray<FMeterChannelInfo>,FGetMeterChannelInfo)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FMeterChannelInfo>,FGetMeterChannelInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-596736"></a>

## UAudioMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 117 · prototype

```
UE_API TArray<FMeterChannelInfo> UAudioMeter::GetMeterChannelInfo() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595702)

Комментарий исходника

```
Gets the current linear value of the meter.
```

<a id="sym-596737"></a>

## UAudioMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 121 · prototype

```
UE_API void UAudioMeter::SetMeterChannelInfo(const TArray<FMeterChannelInfo> & InMeterChannelInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595703)

Комментарий исходника

```
Sets the current meter values.
```

<a id="sym-596738"></a>

## UAudioMeter::SetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 125 · prototype

```
UE_API void UAudioMeter::SetBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595704)

Комментарий исходника

```
Sets the background color
```

<a id="sym-596739"></a>

## UAudioMeter::SetMeterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 129 · prototype

```
UE_API void UAudioMeter::SetMeterBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595705)

Комментарий исходника

```
Sets the meter background color
```

<a id="sym-596740"></a>

## UAudioMeter::SetMeterValueColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 133 · prototype

```
UE_API void UAudioMeter::SetMeterValueColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595706)

Комментарий исходника

```
Sets the meter value color
```

<a id="sym-596741"></a>

## UAudioMeter::SetMeterPeakColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 137 · prototype

```
UE_API void UAudioMeter::SetMeterPeakColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595707)

Комментарий исходника

```
Sets the meter peak color
```

<a id="sym-596742"></a>

## UAudioMeter::SetMeterClippingColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 141 · prototype

```
UE_API void UAudioMeter::SetMeterClippingColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595708)

Комментарий исходника

```
Sets the meter clipping color
```

<a id="sym-596743"></a>

## UAudioMeter::SetMeterScaleColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 145 · prototype

```
UE_API void UAudioMeter::SetMeterScaleColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595709)

Комментарий исходника

```
Sets the meter scale color
```

<a id="sym-596744"></a>

## UAudioMeter::SetMeterScaleLabelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 149 · prototype

```
UE_API void UAudioMeter::SetMeterScaleLabelColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595710)

Комментарий исходника

```
Sets the meter scale color
```

<a id="sym-596745"></a>

## UAudioMeter::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 152 · prototype

```
UE_API void UAudioMeter::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595700)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596746"></a>

## UAudioMeter::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 156 · prototype

```
UE_API void UAudioMeter::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595701)

Комментарий исходника

```
UVisual interface
```

<a id="sym-596747"></a>

## UAudioMeter::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 160 · prototype

```
UE_API const FText UAudioMeter::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595711)

<a id="sym-596748"></a>

## UAudioMeter::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 168 · prototype

```
UE_API TSharedRef<SWidget> UAudioMeter::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595699)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596749"></a>

## UAudioMeter::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 171 · prototype

```
UAudioMeter::PROPERTY_BINDING_IMPLEMENTATION(TArray<FMeterChannelInfo>,MeterChannelInfo)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596750"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 182 · prototype

```
UE_API AudioWidgets::FAudioMeter::FAudioMeter(int32 InNumChannels,UWorld & InWorld,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595713)

<a id="sym-596751"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 185 · prototype

```
UE_API AudioWidgets::FAudioMeter::FAudioMeter(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr,const FAudioMeterDefaultColorStyle * AudioMeterColorStyle=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595714)

Комментарий исходника

```
** OPTIONAL PARAM InExternalAudioBus: An audio meter can be constructed from this audio bus.*/
```

<a id="sym-596752"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 188 · prototype

```
UE_API AudioWidgets::FAudioMeter::FAudioMeter(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,const FAudioMaterialMeterStyle & AudioMaterialMeterStyle,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595715)

Комментарий исходника

```
** Constructs the Meter using AudioMaterialMeter with the given style. OPTIONAL PARAM InExternalAudioBus: An audio meter can be constructed from this audio bus.
```

<a id="sym-596753"></a>

## AudioWidgets::FAudioMeter::~FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 190 · prototype

```
UE_API AudioWidgets::FAudioMeter::~FAudioMeter()
```

[Разбор связанной реализации](symbols-0596.md#sym-595716)

<a id="sym-596754"></a>

## AudioWidgets::FAudioMeter::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 192 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioMeter::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595717)

<a id="sym-596755"></a>

## AudioWidgets::FAudioMeter::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 194 · prototype

```
UE_API TSharedRef<SAudioMeter> AudioWidgets::FAudioMeter::GetWidget() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595718)

<a id="sym-596756"></a>

## AudioWidgets::FAudioMeter::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 197 · function

```
TSharedRef<T> AudioWidgets::FAudioMeter::GetWidget() const
```

AST · строки 197–200

```
199 Возвращает StaticCastSharedRef<T>(Widget->AsShared())
```

<a id="sym-596757"></a>

## AudioWidgets::FAudioMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 203 · prototype

```
UE_API void AudioWidgets::FAudioMeter::Init(int32 InNumChannels,UWorld & InWorld,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595719)

<a id="sym-596758"></a>

## AudioWidgets::FAudioMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 205 · prototype

```
UE_API void AudioWidgets::FAudioMeter::Init(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus)
```

[Разбор связанной реализации](symbols-0596.md#sym-595720)

<a id="sym-596759"></a>

## AudioWidgets::FAudioMeter::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 208 · function

```
void AudioWidgets::FAudioMeter::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 208–211

```
210 Вызывает Init(AudioBusInfo.AudioBus->GetNumChannels(), AudioBusInfo.AudioDeviceId, AudioBusInfo.AudioBus)
```

<a id="sym-596760"></a>

## AudioWidgets::FAudioMeter::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 213 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioMeter::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595723)

<a id="sym-596761"></a>

## AudioWidgets::FAudioMeter::OnMeterOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 217 · prototype

```
UE_API void AudioWidgets::FAudioMeter::OnMeterOutput(UMeterAnalyzer * InMeterAnalyzer,int32 ChannelIndex,const FMeterResults & InMeterResults)
```

[Разбор связанной реализации](symbols-0596.md#sym-595721)

<a id="sym-596762"></a>

## AudioWidgets::FAudioMeter::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 220 · prototype

```
UE_API TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioMeter::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595724)

<a id="sym-596763"></a>

## AudioWidgets::FAudioMeter::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeter.h, строка 222 · prototype

```
UE_API void AudioWidgets::FAudioMeter::Teardown()
```

[Разбор связанной реализации](symbols-0596.md#sym-595722)

<a id="sym-596764"></a>

## FAudioMeterStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 19 · prototype

```
UE_API const FAudioMeterStyle & FAudioMeterStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595725)

<a id="sym-596765"></a>

## FAudioMeterStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 21 · prototype

```
UE_API void FAudioMeterStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595726)

<a id="sym-596766"></a>

## FAudioMeterStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 23 · function

```
const FName FAudioMeterStyle::GetTypeName() const
```

AST · строки 23–23

```
23 Возвращает TypeName
```

<a id="sym-596767"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 28 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFont(const FName & InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595727)

<a id="sym-596768"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 30 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFont(const FString & InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595728)

<a id="sym-596769"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 32 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFont(const WIDECHAR * InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595729)

<a id="sym-596770"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 34 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFont(const ANSICHAR * InFontName,uint16 InSize)
```

[Разбор связанной реализации](symbols-0596.md#sym-595730)

<a id="sym-596771"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 36 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFontName(const FName & InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595731)

<a id="sym-596772"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 38 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFontName(const FString & InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595732)

<a id="sym-596773"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 40 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFontName(const WIDECHAR * InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595733)

<a id="sym-596774"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioMeterStyle.h, строка 42 · prototype

```
UE_API FAudioMeterStyle & FAudioMeterStyle::SetFontName(const ANSICHAR * InFontName)
```

[Разбор связанной реализации](symbols-0596.md#sym-595734)

<a id="sym-596775"></a>

## AudioWidgets::FAudioOscilloscope::FAudioOscilloscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 27 · prototype

```
UE_API AudioWidgets::FAudioOscilloscope::FAudioOscilloscope(Audio::FDeviceId InAudioDeviceId,const uint32 InNumChannels,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType,const FAudioOscilloscopePanelStyle * InOscilloscopePanelStyle=nullptr,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595735)

<a id="sym-596776"></a>

## AudioWidgets::FAudioOscilloscope::CreateAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 36 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::CreateAudioBus(const uint32 InNumChannels)
```

[Разбор связанной реализации](symbols-0596.md#sym-595736)

<a id="sym-596777"></a>

## AudioWidgets::FAudioOscilloscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 38 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::CreateDataProvider(Audio::FDeviceId InAudioDeviceId,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType)
```

[Разбор связанной реализации](symbols-0596.md#sym-595737)

<a id="sym-596778"></a>

## AudioWidgets::FAudioOscilloscope::CreateOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 44 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::CreateOscilloscopeWidget(const uint32 InNumChannels,const EAudioPanelLayoutType InPanelLayoutType,const FAudioOscilloscopePanelStyle * InOscilloscopePanelStyle=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595738)

<a id="sym-596779"></a>

## AudioWidgets::FAudioOscilloscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 46 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::StartProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595739)

<a id="sym-596780"></a>

## AudioWidgets::FAudioOscilloscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 47 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::StopProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595740)

<a id="sym-596781"></a>

## AudioWidgets::FAudioOscilloscope::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 49 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioOscilloscope::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595741)

<a id="sym-596782"></a>

## AudioWidgets::FAudioOscilloscope::GetPanelWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 50 · prototype

```
UE_API TSharedRef<SWidget> AudioWidgets::FAudioOscilloscope::GetPanelWidget() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595742)

<a id="sym-596783"></a>

## AudioWidgets::FAudioOscilloscope::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 53 · prototype

```
UE_API void AudioWidgets::FAudioOscilloscope::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595743)

Комментарий исходника

```
Begin IAudioAnalyzerRackUnit overrides.
```

<a id="sym-596784"></a>

## AudioWidgets::FAudioOscilloscope::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 54 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioOscilloscope::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595744)

<a id="sym-596785"></a>

## AudioWidgets::FAudioOscilloscope::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscope.h, строка 58 · prototype

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioOscilloscope::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595745)

<a id="sym-596786"></a>

## FAudioOscilloscopePanelStyle::FAudioOscilloscopePanelStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 28 · function

```
GENERATED_USTRUCT_BODY () FAudioOscilloscopePanelStyle::FAudioOscilloscopePanelStyle()
```

AST · строки 28–55

```
30 Записывает в TimeRulerStyle значение FFixedSampleSequenceRulerStyle() .SetHandleColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)) .SetTicksColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) .SetTicksTextColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) .SetHandleColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)) .SetFontSize(10)
37 Записывает в ValueGridStyle значение FSampledSequenceValueGridOverlayStyle() .SetGridColor(FLinearColor(0.05f, 0.05f, 0.05f, 0.5f)) .SetGridThickness(1.0f) .SetLabelTextColor(FLinearColor(0.442708f, 0.442708f, 0.442708f, 1.0f)) .SetLabelTextFontSize(10.0f)
43 Записывает в WaveViewerStyle значение FSampledSequenceViewerStyle() .SetSequenceColor(FLinearColor(0.1f, 1.0f, 0.55f, 1.0f)) .SetBackgroundColor(FLinearColor(0.01f, 0.01f, 0.01f, 1.0f)) .SetSequenceLineThickness(2.0f) .SetSampleMarkersSize(0.0f) .SetMajorGridLineColor(FLinearColor(0.1f, 0.1f, 0.1f, 1.0f)) .SetMinorGridLineColor(FLinearColor(0.05f, 0.05f, 0.05f, 1.0f)) .SetZeroCrossingLineColor(FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)) .SetZeroCrossingLineThickness(1.0f)
53 Записывает в TriggerThresholdLineStyle значение FTriggerThresholdLineStyle() .SetLineColor(FLinearColor(1.0f, 0.91f, 0.34f))
```

<a id="sym-596787"></a>

## FAudioOscilloscopePanelStyle::~FAudioOscilloscopePanelStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 57 · prototype

```
FAudioOscilloscopePanelStyle::~FAudioOscilloscopePanelStyle()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596788"></a>

## FAudioOscilloscopePanelStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 59 · function

```
const FName FAudioOscilloscopePanelStyle::GetTypeName() const
```

AST · строки 59–59

```
59 Возвращает TypeName
```

<a id="sym-596789"></a>

## FAudioOscilloscopePanelStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 60 · function

```
const FAudioOscilloscopePanelStyle & FAudioOscilloscopePanelStyle::GetDefault()
```

Границы Ctags · строки 60–60

```
60 Объявляет — static FAudioOscilloscopePanelStyle Default;
60 Возвращает Default
```

<a id="sym-596790"></a>

## FAudioOscilloscopePanelStyle::SetTimeRulerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 65 · function

```
FAudioOscilloscopePanelStyle & FAudioOscilloscopePanelStyle::SetTimeRulerStyle(const FFixedSampleSequenceRulerStyle & InTimeRulerStyle)
```

Границы Ctags · строки 65–65

```
65 Записывает в TimeRulerStyle значение InTimeRulerStyle
65 Возвращает *this
```

<a id="sym-596791"></a>

## FAudioOscilloscopePanelStyle::SetValueGridStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 70 · function

```
FAudioOscilloscopePanelStyle & FAudioOscilloscopePanelStyle::SetValueGridStyle(const FSampledSequenceValueGridOverlayStyle & InValueGridStyle)
```

Границы Ctags · строки 70–70

```
70 Записывает в ValueGridStyle значение InValueGridStyle
70 Возвращает *this
```

<a id="sym-596792"></a>

## FAudioOscilloscopePanelStyle::SetWaveViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 75 · function

```
FAudioOscilloscopePanelStyle & FAudioOscilloscopePanelStyle::SetWaveViewerStyle(const FSampledSequenceViewerStyle & InWaveViewerStyle)
```

Границы Ctags · строки 75–75

```
75 Записывает в WaveViewerStyle значение InWaveViewerStyle
75 Возвращает *this
```

<a id="sym-596793"></a>

## FAudioOscilloscopePanelStyle::SetTriggerThresholdLineStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopePanelStyle.h, строка 80 · function

```
FAudioOscilloscopePanelStyle & FAudioOscilloscopePanelStyle::SetTriggerThresholdLineStyle(const FTriggerThresholdLineStyle & InTriggerThresholdLineStyle)
```

Границы Ctags · строки 80–80

```
80 Записывает в TriggerThresholdLineStyle значение InTriggerThresholdLineStyle
80 Возвращает *this
```

<a id="sym-596794"></a>

## UAudioOscilloscope::DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 34 · prototype

```
UAudioOscilloscope::DECLARE_DYNAMIC_DELEGATE_RetVal(TArray<float>,FGetOscilloscopeAudioSamples)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<float>,FGetOscilloscopeAudioSamples). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-596795"></a>

## UAudioOscilloscope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 37 · prototype

```
UE_API void UAudioOscilloscope::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595751)

Комментарий исходника

```
UWidget overrides
```

<a id="sym-596796"></a>

## UAudioOscilloscope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 38 · prototype

```
UE_API void UAudioOscilloscope::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595752)

<a id="sym-596797"></a>

## UAudioOscilloscope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 41 · prototype

```
UE_API const FText UAudioOscilloscope::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595753)

<a id="sym-596798"></a>

## UAudioOscilloscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 46 · prototype

```
UE_API void UAudioOscilloscope::StartProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595755)

Комментарий исходника

```
Starts the oscilloscope processing.
```

<a id="sym-596799"></a>

## UAudioOscilloscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 50 · prototype

```
UE_API void UAudioOscilloscope::StopProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595756)

Комментарий исходника

```
Stops the oscilloscope processing.
```

<a id="sym-596800"></a>

## UAudioOscilloscope::CreateDummyOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 109 · prototype

```
void UAudioOscilloscope::CreateDummyOscilloscopeWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595747)

<a id="sym-596801"></a>

## UAudioOscilloscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 110 · prototype

```
void UAudioOscilloscope::CreateDataProvider()
```

[Разбор связанной реализации](symbols-0596.md#sym-595748)

<a id="sym-596802"></a>

## UAudioOscilloscope::CreateOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 111 · prototype

```
void UAudioOscilloscope::CreateOscilloscopeWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595749)

<a id="sym-596803"></a>

## UAudioOscilloscope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 114 · prototype

```
UE_API TSharedRef<SWidget> UAudioOscilloscope::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595750)

Комментарий исходника

```
UWidget overrides
```

<a id="sym-596804"></a>

## UAudioOscilloscope::CanTriggeringBeSet

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioOscilloscopeUMG.h, строка 117 · prototype

```
bool UAudioOscilloscope::CanTriggeringBeSet()
```

[Разбор связанной реализации](symbols-0596.md#sym-595754)

<a id="sym-596805"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAudioRadialSliderMouseCaptureBeginEvent)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioRadialSliderMouseCaptureBeginEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596806"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAudioRadialSliderMouseCaptureEndEvent)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioRadialSliderMouseCaptureEndEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-596807"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAudioRadialSliderValueChangedEvent,float,Value)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioRadialSliderValueChangedEvent,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-596808"></a>

## UAudioRadialSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 102 · prototype

```
UE_API float UAudioRadialSlider::GetOutputValue(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595758)

Комментарий исходника

```
Get output value from normalized linear (0 - 1) based on internal lin to output mapping.
```

<a id="sym-596809"></a>

## UAudioRadialSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 106 · prototype

```
UE_API float UAudioRadialSlider::GetSliderValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595759)

Комментарий исходника

```
Get normalized linear (0 - 1) slider value from output based on internal lin to output mapping.
```

<a id="sym-596810"></a>

## UAudioRadialSlider::SetWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 110 · prototype

```
UE_API void UAudioRadialSlider::SetWidgetLayout(EAudioRadialSliderLayout InLayout)
```

[Разбор связанной реализации](symbols-0596.md#sym-595760)

Комментарий исходника

```
Sets the widget layout
```

<a id="sym-596811"></a>

## UAudioRadialSlider::SetCenterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 114 · prototype

```
UE_API void UAudioRadialSlider::SetCenterBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595761)

Комментарий исходника

```
Sets the label background color
```

<a id="sym-596812"></a>

## UAudioRadialSlider::SetSliderProgressColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 118 · prototype

```
UE_API void UAudioRadialSlider::SetSliderProgressColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595762)

Комментарий исходника

```
Sets the slider progress color
```

<a id="sym-596813"></a>

## UAudioRadialSlider::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 122 · prototype

```
UE_API void UAudioRadialSlider::SetSliderBarColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595763)

Комментарий исходника

```
Sets the slider bar color
```

<a id="sym-596814"></a>

## UAudioRadialSlider::SetHandStartEndRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 126 · prototype

```
UE_API void UAudioRadialSlider::SetHandStartEndRatio(const FVector2D InHandStartEndRatio)
```

[Разбор связанной реализации](symbols-0596.md#sym-595764)

Комментарий исходника

```
Sets the start and end of the hand as a ratio to the slider radius (so 0.0 to 1.0 is from the slider center to the handle).
```

<a id="sym-596815"></a>

## UAudioRadialSlider::SetTextLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 130 · prototype

```
UE_API void UAudioRadialSlider::SetTextLabelBackgroundColor(FSlateColor InColor)
```

[Разбор связанной реализации](symbols-0596.md#sym-595765)

Комментарий исходника

```
Sets the label background color
```

<a id="sym-596816"></a>

## UAudioRadialSlider::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 134 · prototype

```
UE_API void UAudioRadialSlider::SetUnitsText(const FText Units)
```

[Разбор связанной реализации](symbols-0596.md#sym-595766)

Комментарий исходника

```
Sets the units text
```

<a id="sym-596817"></a>

## UAudioRadialSlider::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 138 · prototype

```
UE_API void UAudioRadialSlider::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595767)

Комментарий исходника

```
Sets whether the units text is read only
```

<a id="sym-596818"></a>

## UAudioRadialSlider::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 142 · prototype

```
UE_API void UAudioRadialSlider::SetValueTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595768)

Комментарий исходника

```
Sets whether the value text is read only
```

<a id="sym-596819"></a>

## UAudioRadialSlider::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 146 · prototype

```
UE_API void UAudioRadialSlider::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

[Разбор связанной реализации](symbols-0596.md#sym-595769)

Комментарий исходника

```
If true, show text label only on hover; if false always show label.
```

<a id="sym-596820"></a>

## UAudioRadialSlider::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 150 · prototype

```
UE_API void UAudioRadialSlider::SetShowUnitsText(const bool bShowUnitsText)
```

[Разбор связанной реализации](symbols-0596.md#sym-595770)

Комментарий исходника

```
Sets whether to show the units text
```

<a id="sym-596821"></a>

## UAudioRadialSlider::SetSliderThickness

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 154 · prototype

```
UE_API void UAudioRadialSlider::SetSliderThickness(const float InThickness)
```

[Разбор связанной реализации](symbols-0596.md#sym-595771)

Комментарий исходника

```
Sets the slider thickness
```

<a id="sym-596822"></a>

## UAudioRadialSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 158 · prototype

```
UE_API void UAudioRadialSlider::SetOutputRange(const FVector2D InOutputRange)
```

[Разбор связанной реализации](symbols-0596.md#sym-595772)

Комментарий исходника

```
Sets the output range
```

<a id="sym-596823"></a>

## UAudioRadialSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 161 · prototype

```
UE_API void UAudioRadialSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595773)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596824"></a>

## UAudioRadialSlider::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 165 · prototype

```
UE_API void UAudioRadialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595778)

Комментарий исходника

```
UVisual interface
```

<a id="sym-596825"></a>

## UAudioRadialSlider::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 169 · prototype

```
UE_API const FText UAudioRadialSlider::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595777)

<a id="sym-596826"></a>

## UAudioRadialSlider::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 178 · prototype

```
UE_API void UAudioRadialSlider::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595774)

<a id="sym-596827"></a>

## UAudioRadialSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 179 · prototype

```
UE_API void UAudioRadialSlider::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0596.md#sym-595775)

<a id="sym-596828"></a>

## UAudioRadialSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 180 · prototype

```
UE_API void UAudioRadialSlider::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0596.md#sym-595776)

<a id="sym-596829"></a>

## UAudioRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 183 · prototype

```
UE_API TSharedRef<SWidget> UAudioRadialSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595779)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596830"></a>

## UAudioRadialSlider::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 185 · prototype

```
UAudioRadialSlider::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

Комментарий исходника

```
End of UWidget interface
```

<a id="sym-596831"></a>

## UAudioVolumeRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 198 · prototype

```
UE_API TSharedRef<SWidget> UAudioVolumeRadialSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595781)

<a id="sym-596832"></a>

## UAudioFrequencyRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioRadialSlider.h, строка 210 · prototype

```
UE_API TSharedRef<SWidget> UAudioFrequencyRadialSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595783)

<a id="sym-596833"></a>

## UAudioSliderBase::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 96 · prototype

```
UE_API float UAudioSliderBase::GetOutputValue(const float InSliderValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595796)

Комментарий исходника

```
Get output value from normalized linear (0 - 1) based on internal lin to output mapping.
```

<a id="sym-596834"></a>

## UAudioSliderBase::GetLinValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 100 · prototype

```
UE_API float UAudioSliderBase::GetLinValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595797)

Комментарий исходника

```
Get normalized linear (0 - 1) value from output based on internal lin to output mapping.
```

<a id="sym-596835"></a>

## UAudioSliderBase::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 104 · prototype

```
UE_API float UAudioSliderBase::GetSliderValue(const float OutputValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595798)

Комментарий исходника

```
Get normalized linear (0 - 1) slider value from output based on internal lin to output mapping.
```

<a id="sym-596836"></a>

## UAudioSliderBase::SetTextLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 108 · prototype

```
UE_API void UAudioSliderBase::SetTextLabelBackgroundColor(FSlateColor InColor)
```

[Разбор связанной реализации](symbols-0596.md#sym-595790)

Комментарий исходника

```
Sets the label background color
```

<a id="sym-596837"></a>

## UAudioSliderBase::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 112 · prototype

```
UE_API void UAudioSliderBase::SetUnitsText(const FText Units)
```

[Разбор связанной реализации](symbols-0596.md#sym-595791)

Комментарий исходника

```
Sets the units text
```

<a id="sym-596838"></a>

## UAudioSliderBase::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 116 · prototype

```
UE_API void UAudioSliderBase::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595792)

Комментарий исходника

```
Sets whether the units text is read only
```

<a id="sym-596839"></a>

## UAudioSliderBase::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 120 · prototype

```
UE_API void UAudioSliderBase::SetValueTextReadOnly(const bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0596.md#sym-595793)

Комментарий исходника

```
Sets whether the value text is read only
```

<a id="sym-596840"></a>

## UAudioSliderBase::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 124 · prototype

```
UE_API void UAudioSliderBase::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

[Разбор связанной реализации](symbols-0596.md#sym-595794)

Комментарий исходника

```
If true, show text label only on hover; if false always show label.
```

<a id="sym-596841"></a>

## UAudioSliderBase::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 128 · prototype

```
UE_API void UAudioSliderBase::SetShowUnitsText(const bool bShowUnitsText)
```

[Разбор связанной реализации](symbols-0596.md#sym-595795)

Комментарий исходника

```
Sets whether to show the units text
```

<a id="sym-596842"></a>

## UAudioSliderBase::SetSliderBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 132 · prototype

```
UE_API void UAudioSliderBase::SetSliderBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595799)

Комментарий исходника

```
Sets the slider background color
```

<a id="sym-596843"></a>

## UAudioSliderBase::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 136 · prototype

```
UE_API void UAudioSliderBase::SetSliderBarColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595800)

Комментарий исходника

```
Sets the slider bar color
```

<a id="sym-596844"></a>

## UAudioSliderBase::SetSliderThumbColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 140 · prototype

```
UE_API void UAudioSliderBase::SetSliderThumbColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595801)

Комментарий исходника

```
Sets the slider thumb color
```

<a id="sym-596845"></a>

## UAudioSliderBase::SetWidgetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 144 · prototype

```
UE_API void UAudioSliderBase::SetWidgetBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595802)

Комментарий исходника

```
Sets the widget background color
```

<a id="sym-596846"></a>

## UAudioSliderBase::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 163 · prototype

```
UE_API void UAudioSliderBase::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595785)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596847"></a>

## UAudioSliderBase::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 167 · prototype

```
UE_API void UAudioSliderBase::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595786)

Комментарий исходника

```
UVisual interface
```

<a id="sym-596848"></a>

## UAudioSliderBase::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 171 · prototype

```
UE_API const FText UAudioSliderBase::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595804)

<a id="sym-596849"></a>

## UAudioSliderBase::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 180 · prototype

```
UE_API void UAudioSliderBase::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0596.md#sym-595787)

<a id="sym-596850"></a>

## UAudioSliderBase::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 181 · prototype

```
UE_API void UAudioSliderBase::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0596.md#sym-595788)

<a id="sym-596851"></a>

## UAudioSliderBase::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 182 · prototype

```
UE_API void UAudioSliderBase::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0596.md#sym-595789)

<a id="sym-596852"></a>

## UAudioSliderBase::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 185 · prototype

```
UE_API TSharedRef<SWidget> UAudioSliderBase::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595803)

Комментарий исходника

```
UWidget interface
```

<a id="sym-596853"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 188 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596854"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 189 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,TextLabelBackgroundColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596855"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 190 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,SliderBackgroundColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596856"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 191 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,SliderBarColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596857"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 192 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,SliderThumbColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596858"></a>

## UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 193 · prototype

```
UAudioSliderBase::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,WidgetBackgroundColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-596859"></a>

## UAudioSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 212 · prototype

```
UE_API void UAudioSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595806)

<a id="sym-596860"></a>

## UAudioSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 213 · prototype

```
UE_API TSharedRef<SWidget> UAudioSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595807)

<a id="sym-596861"></a>

## UAudioVolumeSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 224 · prototype

```
UE_API TSharedRef<SWidget> UAudioVolumeSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595809)

<a id="sym-596862"></a>

## UAudioFrequencySlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSlider.h, строка 239 · prototype

```
UE_API TSharedRef<SWidget> UAudioFrequencySlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595811)

<a id="sym-596863"></a>

## AudioWidgets::FAudioSpectrogram::FAudioSpectrogram

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 49 · prototype

```
UE_API AudioWidgets::FAudioSpectrogram::FAudioSpectrogram(const FAudioSpectrogramParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595816)

<a id="sym-596864"></a>

## AudioWidgets::FAudioSpectrogram::~FAudioSpectrogram

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 50 · prototype

```
UE_API AudioWidgets::FAudioSpectrogram::~FAudioSpectrogram()
```

[Разбор связанной реализации](symbols-0596.md#sym-595817)

<a id="sym-596865"></a>

## AudioWidgets::FAudioSpectrogram::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 52 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioSpectrogram::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595818)

<a id="sym-596866"></a>

## AudioWidgets::FAudioSpectrogram::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 54 · prototype

```
UE_API TSharedRef<SWidget> AudioWidgets::FAudioSpectrogram::GetWidget() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595819)

<a id="sym-596867"></a>

## AudioWidgets::FAudioSpectrogram::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 56 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595820)

<a id="sym-596868"></a>

## AudioWidgets::FAudioSpectrogram::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 59 · function

```
void AudioWidgets::FAudioSpectrogram::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 59–62

```
61 Вызывает Init(AudioBusInfo.AudioBus->GetNumChannels(), AudioBusInfo.AudioDeviceId, AudioBusInfo.AudioBus)
```

<a id="sym-596869"></a>

## AudioWidgets::FAudioSpectrogram::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 64 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioSpectrogram::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595840)

<a id="sym-596870"></a>

## AudioWidgets::FAudioSpectrogram::StartAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 68 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::StartAnalyzing(const EAudioSpectrumAnalyzerType InAnalyzerType)
```

[Разбор связанной реализации](symbols-0596.md#sym-595821)

<a id="sym-596871"></a>

## AudioWidgets::FAudioSpectrogram::StopAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 69 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::StopAnalyzing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595822)

<a id="sym-596872"></a>

## AudioWidgets::FAudioSpectrogram::OnSpectrumResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 71 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::OnSpectrumResults(USynesthesiaSpectrumAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FSynesthesiaSpectrumResults> & InSpectrumResultsArray)
```

[Разбор связанной реализации](symbols-0596.md#sym-595823)

<a id="sym-596873"></a>

## AudioWidgets::FAudioSpectrogram::OnConstantQResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 72 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::OnConstantQResults(UConstantQAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FConstantQResults> & InSpectrumResultsArray)
```

[Разбор связанной реализации](symbols-0596.md#sym-595824)

<a id="sym-596874"></a>

## AudioWidgets::FAudioSpectrogram::ExtendSpectrumPlotContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 74 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0596.md#sym-595826)

<a id="sym-596875"></a>

## AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 75 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0596.md#sym-595827)

<a id="sym-596876"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 76 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0596.md#sym-595830)

<a id="sym-596877"></a>

## AudioWidgets::FAudioSpectrogram::Update

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 78 · prototype

```
UE_API EActiveTimerReturnType AudioWidgets::FAudioSpectrogram::Update(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0596.md#sym-595835)

<a id="sym-596878"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 81 · prototype

```
UE_API TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioSpectrogram::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595841)

<a id="sym-596879"></a>

## AudioWidgets::FAudioSpectrogram::CreateSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 83 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::CreateSynesthesiaSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595836)

<a id="sym-596880"></a>

## AudioWidgets::FAudioSpectrogram::ReleaseSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 84 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::ReleaseSynesthesiaSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595837)

<a id="sym-596881"></a>

## AudioWidgets::FAudioSpectrogram::CreateConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 86 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::CreateConstantQAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595838)

<a id="sym-596882"></a>

## AudioWidgets::FAudioSpectrogram::ReleaseConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 87 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::ReleaseConstantQAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595839)

<a id="sym-596883"></a>

## AudioWidgets::FAudioSpectrogram::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogram.h, строка 89 · prototype

```
UE_API void AudioWidgets::FAudioSpectrogram::Teardown()
```

[Разбор связанной реализации](symbols-0596.md#sym-595825)

<a id="sym-596884"></a>

## FAudioSpectrogramViewport::FAudioSpectrogramViewport

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 62 · prototype

```
FAudioSpectrogramViewport::FAudioSpectrogramViewport()
```

[Разбор связанной реализации](symbols-0596.md#sym-595866)

<a id="sym-596885"></a>

## FAudioSpectrogramViewport::~FAudioSpectrogramViewport

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 63 · prototype

```
FAudioSpectrogramViewport::~FAudioSpectrogramViewport()
```

[Разбор связанной реализации](symbols-0596.md#sym-595867)

<a id="sym-596886"></a>

## FAudioSpectrogramViewport::GetSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 66 · prototype

```
FIntPoint FAudioSpectrogramViewport::GetSize() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595868)

Комментарий исходника

```
ISlateViewport interface
```

<a id="sym-596887"></a>

## FAudioSpectrogramViewport::GetViewportRenderTargetTexture

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 67 · function

```
class:FSlateShaderResource * FAudioSpectrogramViewport::GetViewportRenderTargetTexture() const
```

AST · строки 67–67

```
67 Возвращает (UpdatableTexture) ? UpdatableTexture->GetSlateResource() : nullptr
```

<a id="sym-596888"></a>

## FAudioSpectrogramViewport::RequiresVsync

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 68 · function

```
bool FAudioSpectrogramViewport::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-596889"></a>

## FAudioSpectrogramViewport::AllowScaling

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 69 · function

```
bool FAudioSpectrogramViewport::AllowScaling() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-596890"></a>

## FAudioSpectrogramViewport::SetRenderParams

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 72 · prototype

```
void FAudioSpectrogramViewport::SetRenderParams(const FAudioSpectrogramViewportRenderParams & InRenderParams)
```

[Разбор связанной реализации](symbols-0596.md#sym-595869)

Комментарий исходника

```
The render params must be set before the FAudioSpectrogramViewport will do anything.
```

<a id="sym-596891"></a>

## FAudioSpectrogramViewport::AddFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 75 · prototype

```
void FAudioSpectrogramViewport::AddFrame(const FAudioSpectrogramFrameData & SpectrogramFrameData)
```

[Разбор связанной реализации](symbols-0596.md#sym-595870)

Комментарий исходника

```
Add the given spectrum frame data to the history buffer.
```

<a id="sym-596892"></a>

## FAudioSpectrogramViewport::UpdateTextureData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 79 · prototype

```
void FAudioSpectrogramViewport::UpdateTextureData(const bool bInvalidateCachedPixelData=false)
```

[Разбор связанной реализации](symbols-0596.md#sym-595871)

Комментарий исходника

```
If row data or render params have changed, we must update the texture data. If render params change, we must also invalidate any previously cached pixel data for all rows.
```

<a id="sym-596893"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 88 · prototype

```
FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData(const FAudioSpectrogramFrameData & SpectrogramFrameData,const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode=EAudioSpectrogramFrequencyAxisPixelBucketMode::Sample)
```

[Разбор связанной реализации](symbols-0596.md#sym-595872)

Комментарий исходника

```
Construct a history row to store the given spectrum data. Optionally also specify the pixel bucket mode to pre-allocate space for mips if required.
```

<a id="sym-596894"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 91 · prototype

```
FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData(FHistoryFrameData && Other)
```

[Разбор связанной реализации](symbols-0596.md#sym-595873)

Комментарий исходника

```
Include a move constructor due to being non-copyable.
```

<a id="sym-596895"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::UpdateCachedPixels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 94 · prototype

```
void FAudioSpectrogramViewport::FHistoryFrameData::UpdateCachedPixels(const FAudioSpectrogramViewportRenderParams & InRenderParams)
```

[Разбор связанной реализации](symbols-0596.md#sym-595874)

Комментарий исходника

```
Generate pixel data for this frame according to the given render params.
```

<a id="sym-596896"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetCachedPixels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 97 · function

```
TConstArrayView<FColor> FAudioSpectrogramViewport::FHistoryFrameData::GetCachedPixels() const
```

AST · строки 97–97

```
97 Возвращает CachedPixels
```

<a id="sym-596897"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::SetMipChainLengthUninitialized

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 101 · prototype

```
void FAudioSpectrogramViewport::FHistoryFrameData::SetMipChainLengthUninitialized(const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode)
```

[Разбор связанной реализации](symbols-0596.md#sym-595875)

Комментарий исходника

```
Allocate the necessary space for the mip chain if required.
```

<a id="sym-596898"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::UpdateMipChain

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 104 · prototype

```
void FAudioSpectrogramViewport::FHistoryFrameData::UpdateMipChain(const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode)
```

[Разбор связанной реализации](symbols-0596.md#sym-595876)

Комментарий исходника

```
Generates mip maps if required.
```

<a id="sym-596899"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::HasMips

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 107 · function

```
bool FAudioSpectrogramViewport::FHistoryFrameData::HasMips() const
```

AST · строки 107–107

```
107 Возвращает (SoundLevelsMipChain.Num() > NumSoundLevels)
```

<a id="sym-596900"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetMipFromMipSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 110 · prototype

```
TConstArrayView<float> FAudioSpectrogramViewport::FHistoryFrameData::GetMipFromMipSize(const int MipSize) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595877)

Комментарий исходника

```
Get a read-only view of the mip data for the given mip size.
```

<a id="sym-596901"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetMipInterpolatedSoundLevel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 113 · prototype

```
float FAudioSpectrogramViewport::FHistoryFrameData::GetMipInterpolatedSoundLevel(const float DesiredMipSize,const float NormalizedDataPos) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595878)

Комментарий исходника

```
Sample a fully interpolated value from possibly between two mips, at the given normalized read position.
```

<a id="sym-596902"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetInterpolatedSoundLevel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 116 · prototype

```
float FAudioSpectrogramViewport::FHistoryFrameData::GetInterpolatedSoundLevel(const TConstArrayView<float> MipData,const float NormalizedDataPos)
```

[Разбор связанной реализации](symbols-0596.md#sym-595879)

Комментарий исходника

```
Helper function for sampling from the given mip data at the given normalized read position. Data is linearly interpolated.
```

<a id="sym-596903"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::ArrayMagnitudeToDecibel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 119 · prototype

```
void FAudioSpectrogramViewport::FHistoryFrameData::ArrayMagnitudeToDecibel(TConstArrayView<float> InValues,TArrayView<float> OutValues,float InMinimumDb)
```

[Разбор связанной реализации](symbols-0596.md#sym-595880)

Комментарий исходника

```
Convert magnitude values to decibel values. db = 20 * log10(val)
```

<a id="sym-596904"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::ArrayPowerToDecibel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrogramViewport.h, строка 122 · prototype

```
void FAudioSpectrogramViewport::FHistoryFrameData::ArrayPowerToDecibel(TConstArrayView<float> InValues,TArrayView<float> OutValues,float InMinimumDb)
```

[Разбор связанной реализации](symbols-0596.md#sym-595881)

Комментарий исходника

```
Convert power values to decibel values. db = 10 * log10(val)
```

<a id="sym-596905"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBallisticsMenuEntryClicked,EAudioSpectrumAnalyzerBallistics)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBallisticsMenuEntryClicked,EAudioSpectrumAnalyzerBallistics). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-596906"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAnalyzerTypeMenuEntryClicked,EAudioSpectrumAnalyzerType)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAnalyzerTypeMenuEntryClicked,EAudioSpectrumAnalyzerType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-596907"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFFTAnalyzerFFTSizeMenuEntryClicked,EFFTSize)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFFTAnalyzerFFTSizeMenuEntryClicked,EFFTSize). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-596908"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 33 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCQTAnalyzerFFTSizeMenuEntryClicked,EConstantQFFTSizeEnum)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCQTAnalyzerFFTSizeMenuEntryClicked,EConstantQFFTSizeEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-596909"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 79 · prototype

```
UE_API AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer(const FAudioSpectrumAnalyzerParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595887)

<a id="sym-596910"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 80 · prototype

```
UE_API AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595888)

<a id="sym-596911"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::~FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 81 · prototype

```
UE_API AudioWidgets::FAudioSpectrumAnalyzer::~FAudioSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595889)

<a id="sym-596912"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 83 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioSpectrumAnalyzer::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595890)

<a id="sym-596913"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 85 · prototype

```
UE_API TSharedRef<SWidget> AudioWidgets::FAudioSpectrumAnalyzer::GetWidget() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595891)

<a id="sym-596914"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 87 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595892)

<a id="sym-596915"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 90 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 90–93

```
92 Вызывает Init(AudioBusInfo.AudioBus->GetNumChannels(), AudioBusInfo.AudioDeviceId, AudioBusInfo.AudioBus)
```

<a id="sym-596916"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 95 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioSpectrumAnalyzer::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595917)

<a id="sym-596917"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::StartAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 99 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::StartAnalyzing(const EAudioSpectrumAnalyzerType InAnalyzerType)
```

[Разбор связанной реализации](symbols-0596.md#sym-595893)

<a id="sym-596918"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::StopAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 100 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::StopAnalyzing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595894)

<a id="sym-596919"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::OnSpectrumResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 102 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::OnSpectrumResults(USynesthesiaSpectrumAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FSynesthesiaSpectrumResults> & InSpectrumResultsArray)
```

[Разбор связанной реализации](symbols-0596.md#sym-595895)

<a id="sym-596920"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::OnConstantQResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 103 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::OnConstantQResults(UConstantQAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FConstantQResults> & InSpectrumResultsArray)
```

[Разбор связанной реализации](symbols-0596.md#sym-595896)

<a id="sym-596921"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::UpdateARSmoothing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 104 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::UpdateARSmoothing(const float TimeStamp,TConstArrayView<float> SquaredMagnitudes)
```

[Разбор связанной реализации](symbols-0596.md#sym-595897)

<a id="sym-596922"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetAudioSpectrumData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 106 · prototype

```
UE_API FAudioPowerSpectrumData AudioWidgets::FAudioSpectrumAnalyzer::GetAudioSpectrumData()
```

[Разбор связанной реализации](symbols-0596.md#sym-595899)

<a id="sym-596923"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ExtendSpectrumPlotContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 108 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0596.md#sym-595900)

<a id="sym-596924"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 109 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0596.md#sym-595901)

<a id="sym-596925"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 110 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0596.md#sym-595904)

<a id="sym-596926"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 111 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0596.md#sym-595907)

<a id="sym-596927"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::UpdateAnalyzerSettings

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 113 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::UpdateAnalyzerSettings()
```

[Разбор связанной реализации](symbols-0596.md#sym-595912)

<a id="sym-596928"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 116 · prototype

```
UE_API TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595918)

<a id="sym-596929"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::CreateSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 118 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::CreateSynesthesiaSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595913)

<a id="sym-596930"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ReleaseSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 119 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::ReleaseSynesthesiaSpectrumAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595914)

<a id="sym-596931"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::CreateConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 121 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::CreateConstantQAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595915)

<a id="sym-596932"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ReleaseConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 122 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::ReleaseConstantQAnalyzer()
```

[Разбор связанной реализации](symbols-0596.md#sym-595916)

<a id="sym-596933"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumAnalyzer.h, строка 124 · prototype

```
UE_API void AudioWidgets::FAudioSpectrumAnalyzer::Teardown()
```

[Разбор связанной реализации](symbols-0596.md#sym-595898)

<a id="sym-596934"></a>

## FAudioSpectrumPlotStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 19 · prototype

```
FAudioSpectrumPlotStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-596935"></a>

## FAudioSpectrumPlotStyle::~FAudioSpectrumPlotStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 23 · prototype

```
FAudioSpectrumPlotStyle::~FAudioSpectrumPlotStyle()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596936"></a>

## FAudioSpectrumPlotStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 26 · function

```
const FName FAudioSpectrumPlotStyle::GetTypeName() const
```

AST · строки 26–26

```
26 Возвращает TypeName
```

<a id="sym-596937"></a>

## FAudioSpectrumPlotStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 28 · prototype

```
UE_API const FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595938)

<a id="sym-596938"></a>

## FAudioSpectrumPlotStyle::SetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 32 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetBackgroundColor(const FSlateColor & InBackgroundColor)
```

Границы Ctags · строки 32–32

```
32 Записывает в BackgroundColor значение InBackgroundColor
32 Возвращает *this
```

<a id="sym-596939"></a>

## FAudioSpectrumPlotStyle::SetGridColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 36 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetGridColor(const FSlateColor & InGridColor)
```

Границы Ctags · строки 36–36

```
36 Записывает в GridColor значение InGridColor
36 Возвращает *this
```

<a id="sym-596940"></a>

## FAudioSpectrumPlotStyle::SetAxisLabelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 40 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetAxisLabelColor(const FSlateColor & InAxisLabelColor)
```

Границы Ctags · строки 40–40

```
40 Записывает в AxisLabelColor значение InAxisLabelColor
40 Возвращает *this
```

<a id="sym-596941"></a>

## FAudioSpectrumPlotStyle::SetAxisLabelFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 44 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetAxisLabelFont(const FSlateFontInfo & InAxisLabelFont)
```

Границы Ctags · строки 44–44

```
44 Записывает в AxisLabelFont значение InAxisLabelFont
44 Возвращает *this
```

<a id="sym-596942"></a>

## FAudioSpectrumPlotStyle::SetSpectrumColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 48 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetSpectrumColor(const FSlateColor & InSpectrumColor)
```

Границы Ctags · строки 48–48

```
48 Записывает в SpectrumColor значение InSpectrumColor
48 Возвращает *this
```

<a id="sym-596943"></a>

## FAudioSpectrumPlotStyle::SetCrosshairColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 52 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetCrosshairColor(const FSlateColor & InCrosshairColor)
```

Границы Ctags · строки 52–52

```
52 Записывает в CrosshairColor значение InCrosshairColor
52 Возвращает *this
```

<a id="sym-596944"></a>

## FAudioSpectrumPlotStyle::SetCrosshairLabelFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioSpectrumPlotStyle.h, строка 56 · function

```
FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::SetCrosshairLabelFont(const FSlateFontInfo & InCrosshairLabelFont)
```

Границы Ctags · строки 56–56

```
56 Записывает в CrosshairLabelFont значение InCrosshairLabelFont
56 Возвращает *this
```

<a id="sym-596945"></a>

## AudioWidgets::FAudioVectorscope::FAudioVectorscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 26 · prototype

```
UE_API AudioWidgets::FAudioVectorscope::FAudioVectorscope(Audio::FDeviceId InAudioDeviceId,const uint32 InNumChannels,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType,const FAudioVectorscopePanelStyle * PanelStyle=nullptr,TObjectPtr<UAudioBus> InExternalAudioBus=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595939)

<a id="sym-596946"></a>

## AudioWidgets::FAudioVectorscope::CreateAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 35 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::CreateAudioBus(const uint32 InNumChannels)
```

[Разбор связанной реализации](symbols-0596.md#sym-595940)

<a id="sym-596947"></a>

## AudioWidgets::FAudioVectorscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 36 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::CreateDataProvider(Audio::FDeviceId InAudioDeviceId,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs)
```

[Разбор связанной реализации](symbols-0596.md#sym-595941)

<a id="sym-596948"></a>

## AudioWidgets::FAudioVectorscope::CreateVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 37 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::CreateVectorscopeWidget(const EAudioPanelLayoutType InPanelLayoutType,const FAudioVectorscopePanelStyle * PanelStyle=nullptr)
```

[Разбор связанной реализации](symbols-0596.md#sym-595942)

<a id="sym-596949"></a>

## AudioWidgets::FAudioVectorscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 39 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::StartProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595943)

<a id="sym-596950"></a>

## AudioWidgets::FAudioVectorscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 40 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::StopProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595944)

<a id="sym-596951"></a>

## AudioWidgets::FAudioVectorscope::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 42 · prototype

```
UE_API UAudioBus * AudioWidgets::FAudioVectorscope::GetAudioBus() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595945)

<a id="sym-596952"></a>

## AudioWidgets::FAudioVectorscope::GetPanelWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 43 · prototype

```
UE_API TSharedRef<SWidget> AudioWidgets::FAudioVectorscope::GetPanelWidget() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595946)

<a id="sym-596953"></a>

## AudioWidgets::FAudioVectorscope::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 46 · prototype

```
UE_API void AudioWidgets::FAudioVectorscope::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595947)

Комментарий исходника

```
Begin IAudioAnalyzerRackUnit overrides.
```

<a id="sym-596954"></a>

## AudioWidgets::FAudioVectorscope::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 47 · prototype

```
UE_API TSharedRef<SDockTab> AudioWidgets::FAudioVectorscope::SpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595948)

<a id="sym-596955"></a>

## AudioWidgets::FAudioVectorscope::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscope.h, строка 51 · prototype

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioVectorscope::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595949)

<a id="sym-596956"></a>

## FAudioVectorscopePanelStyle::FAudioVectorscopePanelStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 24 · function

```
GENERATED_USTRUCT_BODY () FAudioVectorscopePanelStyle::FAudioVectorscopePanelStyle()
```

AST · строки 24–34

```
26 Записывает в ValueGridStyle значение FSampledSequenceValueGridOverlayStyle() .SetGridColor(FLinearColor(0.05f, 0.05f, 0.05f, 0.5f)) .SetGridThickness(1.0f)
30 Записывает в VectorViewerStyle значение FSampledSequenceVectorViewerStyle() .SetBackgroundColor(FLinearColor(0.00273f, 0.00478f, 0.00368f, 1.0f)) .SetLineColor(FLinearColor(0.0075f, 0.57758f, 0.05448f, 1.0f)) .SetLineThickness(2.5f)
```

<a id="sym-596957"></a>

## FAudioVectorscopePanelStyle::~FAudioVectorscopePanelStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 36 · prototype

```
FAudioVectorscopePanelStyle::~FAudioVectorscopePanelStyle()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596958"></a>

## FAudioVectorscopePanelStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 38 · function

```
const FName FAudioVectorscopePanelStyle::GetTypeName() const
```

AST · строки 38–38

```
38 Возвращает TypeName
```

<a id="sym-596959"></a>

## FAudioVectorscopePanelStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 39 · function

```
const FAudioVectorscopePanelStyle & FAudioVectorscopePanelStyle::GetDefault()
```

Границы Ctags · строки 39–39

```
39 Объявляет — static FAudioVectorscopePanelStyle Default;
39 Возвращает Default
```

<a id="sym-596960"></a>

## FAudioVectorscopePanelStyle::SetValueGridStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 44 · function

```
FAudioVectorscopePanelStyle & FAudioVectorscopePanelStyle::SetValueGridStyle(const FSampledSequenceValueGridOverlayStyle & InValueGridStyle)
```

Границы Ctags · строки 44–44

```
44 Записывает в ValueGridStyle значение InValueGridStyle
44 Возвращает *this
```

<a id="sym-596961"></a>

## FAudioVectorscopePanelStyle::SetVectorViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopePanelStyle.h, строка 49 · function

```
FAudioVectorscopePanelStyle & FAudioVectorscopePanelStyle::SetVectorViewerStyle(const FSampledSequenceVectorViewerStyle & InVectorViewerStyle)
```

Границы Ctags · строки 49–49

```
49 Записывает в VectorViewerStyle значение InVectorViewerStyle
49 Возвращает *this
```

<a id="sym-596962"></a>

## UAudioVectorscope::DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 30 · prototype

```
UAudioVectorscope::DECLARE_DYNAMIC_DELEGATE_RetVal(TArray<float>,FGetVectorscopeAudioSamples)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<float>,FGetVectorscopeAudioSamples). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-596963"></a>

## UAudioVectorscope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 33 · prototype

```
UE_API void UAudioVectorscope::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595955)

Комментарий исходника

```
UWidget overrides
```

<a id="sym-596964"></a>

## UAudioVectorscope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 34 · prototype

```
UE_API void UAudioVectorscope::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0596.md#sym-595956)

<a id="sym-596965"></a>

## UAudioVectorscope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 37 · prototype

```
UE_API const FText UAudioVectorscope::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0596.md#sym-595957)

<a id="sym-596966"></a>

## UAudioVectorscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 42 · prototype

```
UE_API void UAudioVectorscope::StartProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595958)

Комментарий исходника

```
Starts the vectorscope processing.
```

<a id="sym-596967"></a>

## UAudioVectorscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 46 · prototype

```
UE_API void UAudioVectorscope::StopProcessing()
```

[Разбор связанной реализации](symbols-0596.md#sym-595959)

Комментарий исходника

```
Stops the vectorscope processing.
```

<a id="sym-596968"></a>

## UAudioVectorscope::CreateDummyVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 81 · prototype

```
void UAudioVectorscope::CreateDummyVectorscopeWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595951)

<a id="sym-596969"></a>

## UAudioVectorscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 82 · prototype

```
void UAudioVectorscope::CreateDataProvider()
```

[Разбор связанной реализации](symbols-0596.md#sym-595952)

<a id="sym-596970"></a>

## UAudioVectorscope::CreateVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 83 · prototype

```
void UAudioVectorscope::CreateVectorscopeWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595953)

<a id="sym-596971"></a>

## UAudioVectorscope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioVectorscopeUMG.h, строка 86 · prototype

```
UE_API TSharedRef<SWidget> UAudioVectorscope::RebuildWidget()
```

[Разбор связанной реализации](symbols-0596.md#sym-595954)

Комментарий исходника

```
UWidget overrides
```

<a id="sym-596972"></a>

## FAudioWidgetsModule::StartupModule

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgets.h, строка 17 · prototype

```
void FAudioWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0596.md#sym-595960)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-596973"></a>

## FAudioWidgetsModule::ShutdownModule

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgets.h, строка 18 · prototype

```
void FAudioWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0596.md#sym-595961)

<a id="sym-596974"></a>

## FAudioWidgetsModule::RegisterAudioAnalyzerRackUnitType

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgets.h, строка 21 · prototype

```
void FAudioWidgetsModule::RegisterAudioAnalyzerRackUnitType(const AudioWidgets::FAudioAnalyzerRackUnitTypeInfo * RackUnitTypeInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595962)

Комментарий исходника

```
Register a custom audio analyzer rack unit type
```

<a id="sym-596975"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioWidgets,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-596976"></a>

## FAudioTextBoxStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 18 · prototype

```
FAudioTextBoxStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-596977"></a>

## FAudioTextBoxStyle::~FAudioTextBoxStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 22 · prototype

```
FAudioTextBoxStyle::~FAudioTextBoxStyle()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596978"></a>

## FAudioTextBoxStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 24 · prototype

```
UE_API void FAudioTextBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595965)

<a id="sym-596979"></a>

## FAudioTextBoxStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 27 · function

```
const FName FAudioTextBoxStyle::GetTypeName() const
```

AST · строки 27–27

```
27 Возвращает TypeName
```

<a id="sym-596980"></a>

## FAudioTextBoxStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 29 · prototype

```
UE_API const FAudioTextBoxStyle & FAudioTextBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595966)

<a id="sym-596981"></a>

## FAudioTextBoxStyle::SetBackgroundImage

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 34 · function

```
FAudioTextBoxStyle & FAudioTextBoxStyle::SetBackgroundImage(const FSlateBrush & InBackgroundImage)
```

Границы Ctags · строки 34–34

```
34 Записывает в BackgroundImage значение InBackgroundImage
34 Возвращает *this
```

<a id="sym-596982"></a>

## FAudioTextBoxStyle::SetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 39 · function

```
FAudioTextBoxStyle & FAudioTextBoxStyle::SetBackgroundColor(const FSlateColor & InBackgroundColor)
```

Границы Ctags · строки 39–39

```
39 Записывает в BackgroundColor значение InBackgroundColor
39 Возвращает *this
```

<a id="sym-596983"></a>

## FAudioTextBoxStyle::UnlinkColors

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 45 · function

```
void FAudioTextBoxStyle::UnlinkColors()
```

Передаёт управление BackgroundImage.UnlinkColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает BackgroundImage.UnlinkColors()
```

<a id="sym-596984"></a>

## FAudioSliderStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 57 · prototype

```
FAudioSliderStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-596985"></a>

## FAudioSliderStyle::~FAudioSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 61 · prototype

```
FAudioSliderStyle::~FAudioSliderStyle()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-596986"></a>

## FAudioSliderStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 63 · prototype

```
UE_API void FAudioSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595968)

<a id="sym-596987"></a>

## FAudioSliderStyle::GetTypeName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 66 · function

```
const FName FAudioSliderStyle::GetTypeName() const
```

AST · строки 66–66

```
66 Возвращает TypeName
```

<a id="sym-596988"></a>

## FAudioSliderStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 68 · prototype

```
UE_API const FAudioSliderStyle & FAudioSliderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0596.md#sym-595969)

<a id="sym-596989"></a>

## FAudioSliderStyle::SetSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 73 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetSliderStyle(const FSliderStyle & InSliderStyle)
```

Границы Ctags · строки 73–73

```
73 Записывает в SliderStyle значение InSliderStyle
73 Возвращает *this
```

<a id="sym-596990"></a>

## FAudioSliderStyle::SetTextBoxStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 78 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetTextBoxStyle(const FAudioTextBoxStyle & InTextBoxStyle)
```

Границы Ctags · строки 78–78

```
78 Записывает в TextBoxStyle значение InTextBoxStyle
78 Возвращает *this
```

<a id="sym-596991"></a>

## FAudioSliderStyle::SetWidgetBackgroundImage

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 83 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetWidgetBackgroundImage(const FSlateBrush & InWidgetBackgroundImage)
```

Границы Ctags · строки 83–83

```
83 Записывает в WidgetBackgroundImage значение InWidgetBackgroundImage
83 Возвращает *this
```

<a id="sym-596992"></a>

## FAudioSliderStyle::SetSliderBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 88 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetSliderBackgroundColor(const FSlateColor & InSliderBackgroundColor)
```

Границы Ctags · строки 88–88

```
88 Записывает в SliderBackgroundColor значение InSliderBackgroundColor
88 Возвращает *this
```

<a id="sym-596993"></a>

## FAudioSliderStyle::SetSliderBackgroundSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 93 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetSliderBackgroundSize(const FVector2D & InSliderBackgroundSize)
```

Границы Ctags · строки 93–93

```
93 Записывает в SliderBackgroundSize значение InSliderBackgroundSize
93 Возвращает *this
```

<a id="sym-596994"></a>

## FAudioSliderStyle::SetLabelPadding

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 98 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetLabelPadding(const float & InLabelPadding)
```

Границы Ctags · строки 98–98

```
98 Записывает в LabelPadding значение InLabelPadding
98 Возвращает *this
```

<a id="sym-596995"></a>

## FAudioSliderStyle::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 103 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetSliderBarColor(const FSlateColor & InSliderBarColor)
```

Границы Ctags · строки 103–103

```
103 Записывает в SliderBarColor значение InSliderBarColor
103 Возвращает *this
```

<a id="sym-596996"></a>

## FAudioSliderStyle::SetSliderThumbColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 108 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetSliderThumbColor(const FSlateColor & InSliderThumbColor)
```

Границы Ctags · строки 108–108

```
108 Записывает в SliderThumbColor значение InSliderThumbColor
108 Возвращает *this
```

<a id="sym-596997"></a>

## FAudioSliderStyle::SetWidgetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 113 · function

```
FAudioSliderStyle & FAudioSliderStyle::SetWidgetBackgroundColor(const FSlateColor & InWidgetBackgroundColor)
```

Границы Ctags · строки 113–113

```
113 Записывает в WidgetBackgroundColor значение InWidgetBackgroundColor
113 Возвращает *this
```

<a id="sym-596998"></a>

## FAudioSliderStyle::UnlinkColors

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 119 · function

```
void FAudioSliderStyle::UnlinkColors()
```

Передаёт управление WidgetBackgroundImage.UnlinkColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает WidgetBackgroundImage.UnlinkColors()
```

<a id="sym-596999"></a>

## FAudioRadialSliderStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 132 · prototype

```
FAudioRadialSliderStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-597000"></a>

## FAudioRadialSliderStyle::~FAudioRadialSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Public/AudioWidgetsSlateTypes.h, строка 136 · prototype

```
FAudioRadialSliderStyle::~FAudioRadialSliderStyle()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

