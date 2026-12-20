# Записи 1040001–1041000

[По модулям](README.md) · [Предыдущий том](symbols-1040.md) · [Следующий том](symbols-1042.md)

<a id="sym-1040001"></a>

## SVector2DSlider::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 204 · function

```
NumericType SVector2DSlider::GetValueType(const FString & InString) const
```

AST · строки 204–220

```
206 Операция — static_assert(std::is_floating_point_v<NumericType>);
208 Если (std::is_same_v<float, NumericType>)
210   Возвращает FCString::Atof(*InString)
212 Иначе
212   Если (std::is_same_v<double, NumericType>)
214     Возвращает FCString::Atod(*InString)
216   Иначе
218     Возвращает NumericType{}
```

<a id="sym-1040002"></a>

## SVector2DSlider::GetTypeInValue_X

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 223 · function

```
TOptional<NumericType> SVector2DSlider::GetTypeInValue_X() const
```

AST · строки 223–226

```
225 Возвращает bIsUsingSlider ? SliderValue_X : GetValueType(VisibleText_X.Get())
```

<a id="sym-1040003"></a>

## SVector2DSlider::GetTypeInValue_Y

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 229 · function

```
TOptional<NumericType> SVector2DSlider::GetTypeInValue_Y() const
```

AST · строки 229–232

```
231 Возвращает bIsUsingSlider ? SliderValue_Y : GetValueType(VisibleText_Y.Get())
```

<a id="sym-1040004"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1040005"></a>

## SVector2DTextBox::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 29 · prototype

```
SVector2DTextBox::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040006"></a>

## SVector2DTextBox::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 31 · function

```
SVector2DTextBox::SLATE_BEGIN_ARGS(SVector2DTextBox)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1040007"></a>

## SVector2DTextBox::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 32 · function

```
SVector2DTextBox::SLATE_ATTRIBUTE(FString,VisibleText_X)
```

Границы Ctags · строки 32–99

```
41 Записывает в VisibleText_X значение InArgs._VisibleText_X
42 Записывает в VisibleText_Y значение InArgs._VisibleText_Y
43 Объявляет — const FLinearColor LabelClr = FLinearColor( 1.f, 1.f, 1.f, 0.4f );
45 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 0 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( LOCTEXT("VectorNodeXAxisValueLabel", "X") ) .ColorAndOpacity( LabelClr ) ] .Value( this, &SVector2DTextBox::GetTypeInValue_X ) .OnValueCommitted( InArgs._OnNumericCommitted_Box_X ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value") ) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 1 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( LOCTEXT("VectorNodeYAxisValueLabel", "Y") ) .ColorAndOpacity( LabelClr ) ] .Value( this, &SVector2DTextBox::GetTypeInValue_Y ) .OnValueCommitted( InArgs._OnNumericCommitted_Box_Y ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] ] ]
```

<a id="sym-1040008"></a>

## SVector2DTextBox::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 103 · function

```
NumericType SVector2DTextBox::GetValueType(const FString & InString) const
```

AST · строки 103–119

```
105 Операция — static_assert(std::is_floating_point_v<NumericType>);
107 Если (std::is_same_v<float, NumericType>)
109   Возвращает FCString::Atof(*InString)
111 Иначе
111   Если (std::is_same_v<double, NumericType>)
113     Возвращает FCString::Atod(*InString)
115   Иначе
117     Возвращает NumericType{}
```

<a id="sym-1040009"></a>

## SVector2DTextBox::GetTypeInValue_X

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 122 · function

```
TOptional<NumericType> SVector2DTextBox::GetTypeInValue_X() const
```

AST · строки 122–125

```
124 Возвращает GetValueType(VisibleText_X.Get())
```

<a id="sym-1040010"></a>

## SVector2DTextBox::GetTypeInValue_Y

Source/Editor/GraphEditor/Public/KismetPins/SVector2DTextBox.h, строка 128 · function

```
TOptional<NumericType> SVector2DTextBox::GetTypeInValue_Y() const
```

AST · строки 128–131

```
130 Возвращает GetValueType(VisibleText_Y.Get())
```

<a id="sym-1040011"></a>

## SVector4Slider::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 22 · prototype

```
SVector4Slider::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040012"></a>

## SVector4Slider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 24 · function

```
SVector4Slider::SLATE_BEGIN_ARGS(SVector4Slider)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1040013"></a>

## SVector4Slider::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 25 · function

```
SVector4Slider::SLATE_ATTRIBUTE(FString,VisibleText_0)
```

Границы Ctags · строки 25–216

```
38 Записывает в PinProperty значение InProperty
39 Записывает в VisibleText_0 значение InArgs._VisibleText_0
40 Записывает в VisibleText_1 значение InArgs._VisibleText_1
41 Записывает в VisibleText_2 значение InArgs._VisibleText_2
42 Записывает в VisibleText_3 значение InArgs._VisibleText_3
43 Объявляет — const FLinearColor LabelClr = FLinearColor(1.f, 1.f, 1.f, 0.4f);
45 Записывает в OnNumericCommitted_0 значение InArgs._OnNumericCommitted_Box_0
46 Записывает в OnNumericCommitted_1 значение InArgs._OnNumericCommitted_Box_1
47 Записывает в OnNumericCommitted_2 значение InArgs._OnNumericCommitted_Box_2
48 Записывает в OnNumericCommitted_3 значение InArgs._OnNumericCommitted_Box_3
50 Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { return PinProperty->GetMetaData(Key); });
55 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(PinProperty, PinProperty ? MetaDataGetter : nullptr);
57 Объявляет — const bool bAllowSpin = !(PinProperty && PinProperty->GetBoolMetaData("NoSpinbox"));
59 Операция — this->ChildSlot [ SNew(SBox) .MinDesiredWidth(275) .MaxDesiredWidth(400) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 0 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeXAxisValueLabel", "X")) .ColorAndOpacity(LabelClr) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value(this, &SVector4Slider::GetTypeInValue_0) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(InArgs._OnNumericCommitted_Box_0) .OnValueChanged(this, &SVector4Slider::OnValueChanged_0) .OnBeginSliderMovement(this, &SVector4Slider::OnBeginSliderMovement_0) .OnEndSliderMovement(this, &SVector4Slider::OnEndSliderMovement_0) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 1 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeYAxisValueLabel", "Y")) .ColorAndOpacity(LabelClr) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value(this, &SVector4Slider::GetTypeInValue_1) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(InArgs._OnNumericCommitted_Box_1) .OnValueChanged(this, &SVector4Slider::OnValueChanged_1) .OnBeginSliderMovement(this, &SVector4Slider::OnBeginSliderMovement_1) .OnEndSliderMovement(this, &SVector4Slider::OnEndSliderMovement_1) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 2 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeZAxisValueLabel", "Z")) .ColorAndOpacity(LabelClr) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value(this, &SVector4Slider::GetTypeInValue_2) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(InArgs._OnNumericCommitted_Box_2) .OnValueChanged(this, &SVector4Slider::OnValueChanged_2) .OnBeginSliderMovement(this, &SVector4Slider::OnBeginSliderMovement_2) .OnEndSliderMovement(this, &SVector4Slider::OnEndSliderMovement_2) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeZAxisValueLabel_ToolTip", "Z value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 3 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeWAxisValueLabel", "W")) .ColorAndOpacity(LabelClr) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value(this, &SVector4Slider::GetTypeInValue_3) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(InArgs._OnNumericCommitted_Box_3) .OnValueChanged(this, &SVector4Slider::OnValueChanged_3) .OnBeginSliderMovement(this, &SVector4Slider::OnBeginSliderMovement_3) .OnEndSliderMovement(this, &SVector4Slider::OnEndSliderMovement_3) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeWAxisValueLabel_ToolTip", "W value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] ] ]
```

<a id="sym-1040014"></a>

## SVector4Slider::SLATE_ATTRIBUTE::__anone909c75a0102

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 51 · function

```
SVector4Slider::SLATE_ATTRIBUTE::__anone909c75a0102(const FName& Key)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&]
52 Возвращает PinProperty->GetMetaData(Key)
```

<a id="sym-1040015"></a>

## SVector4Slider::OnBeginSliderMovement_0

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 223 · function

```
void SVector4Slider::OnBeginSliderMovement_0()
```

AST · строки 223–227

```
225 Вызывает SyncValues()
226 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040016"></a>

## SVector4Slider::OnEndSliderMovement_0

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 232 · function

```
void SVector4Slider::OnEndSliderMovement_0(NumericType NewValue)
```

AST · строки 232–240

```
234 Записывает в bIsUsingSlider значение false
235 Если (LastSliderCommittedValue_0 != NewValue)
237   Вызывает OnNumericCommitted_0.ExecuteIfBound(NewValue, ETextCommit::Default)
238   Записывает в LastSliderCommittedValue_0 значение NewValue
```

<a id="sym-1040017"></a>

## SVector4Slider::OnBeginSliderMovement_1

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 245 · function

```
void SVector4Slider::OnBeginSliderMovement_1()
```

AST · строки 245–249

```
247 Вызывает SyncValues()
248 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040018"></a>

## SVector4Slider::OnEndSliderMovement_1

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 254 · function

```
void SVector4Slider::OnEndSliderMovement_1(NumericType NewValue)
```

AST · строки 254–262

```
256 Записывает в bIsUsingSlider значение false
257 Если (LastSliderCommittedValue_1 != NewValue)
259   Вызывает OnNumericCommitted_1.ExecuteIfBound(NewValue, ETextCommit::Default)
260   Записывает в LastSliderCommittedValue_1 значение NewValue
```

<a id="sym-1040019"></a>

## SVector4Slider::OnBeginSliderMovement_2

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 267 · function

```
void SVector4Slider::OnBeginSliderMovement_2()
```

AST · строки 267–271

```
269 Вызывает SyncValues()
270 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040020"></a>

## SVector4Slider::OnEndSliderMovement_2

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 276 · function

```
void SVector4Slider::OnEndSliderMovement_2(NumericType NewValue)
```

AST · строки 276–284

```
278 Записывает в bIsUsingSlider значение false
279 Если (LastSliderCommittedValue_2 != NewValue)
281   Вызывает OnNumericCommitted_2.ExecuteIfBound(NewValue, ETextCommit::Default)
282   Записывает в LastSliderCommittedValue_2 значение NewValue
```

<a id="sym-1040021"></a>

## SVector4Slider::OnBeginSliderMovement_3

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 289 · function

```
void SVector4Slider::OnBeginSliderMovement_3()
```

AST · строки 289–293

```
291 Вызывает SyncValues()
292 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040022"></a>

## SVector4Slider::OnEndSliderMovement_3

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 298 · function

```
void SVector4Slider::OnEndSliderMovement_3(NumericType NewValue)
```

AST · строки 298–306

```
300 Записывает в bIsUsingSlider значение false
301 Если (LastSliderCommittedValue_3 != NewValue)
303   Вызывает OnNumericCommitted_3.ExecuteIfBound(NewValue, ETextCommit::Default)
304   Записывает в LastSliderCommittedValue_3 значение NewValue
```

<a id="sym-1040023"></a>

## SVector4Slider::OnValueChanged_0

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 311 · function

```
void SVector4Slider::OnValueChanged_0(NumericType NewValue)
```

Выполняет присваивание SliderValue_0 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в SliderValue_0 значение NewValue
```

<a id="sym-1040024"></a>

## SVector4Slider::OnValueChanged_1

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 319 · function

```
void SVector4Slider::OnValueChanged_1(NumericType NewValue)
```

Выполняет присваивание SliderValue_1 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–322

```
321 Записывает в SliderValue_1 значение NewValue
```

<a id="sym-1040025"></a>

## SVector4Slider::OnValueChanged_2

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 327 · function

```
void SVector4Slider::OnValueChanged_2(NumericType NewValue)
```

Выполняет присваивание SliderValue_2 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в SliderValue_2 значение NewValue
```

<a id="sym-1040026"></a>

## SVector4Slider::OnValueChanged_3

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 335 · function

```
void SVector4Slider::OnValueChanged_3(NumericType NewValue)
```

Выполняет присваивание SliderValue_3 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в SliderValue_3 значение NewValue
```

<a id="sym-1040027"></a>

## SVector4Slider::SyncValues

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 340 · function

```
void SVector4Slider::SyncValues()
```

AST · строки 340–346

```
342 Записывает в SliderValue_0 значение LastSliderCommittedValue_0 = GetTypeInValue_0().GetValue()
343 Записывает в SliderValue_1 значение LastSliderCommittedValue_1 = GetTypeInValue_1().GetValue()
344 Записывает в SliderValue_2 значение LastSliderCommittedValue_2 = GetTypeInValue_2().GetValue()
345 Записывает в SliderValue_3 значение LastSliderCommittedValue_3 = GetTypeInValue_3().GetValue()
```

<a id="sym-1040028"></a>

## SVector4Slider::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 347 · function

```
NumericType SVector4Slider::GetValueType(const FString & InString) const
```

AST · строки 347–363

```
349 Операция — static_assert(std::is_floating_point_v<NumericType>);
351 Если (std::is_same_v<float, NumericType>)
353   Возвращает FCString::Atof(*InString)
355 Иначе
355   Если (std::is_same_v<double, NumericType>)
357     Возвращает FCString::Atod(*InString)
359   Иначе
361     Возвращает NumericType{}
```

<a id="sym-1040029"></a>

## SVector4Slider::GetTypeInValue_0

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 365 · function

```
TOptional<NumericType> SVector4Slider::GetTypeInValue_0() const
```

AST · строки 365–368

```
367 Возвращает bIsUsingSlider ? SliderValue_0 : GetValueType(VisibleText_0.Get())
```

<a id="sym-1040030"></a>

## SVector4Slider::GetTypeInValue_1

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 370 · function

```
TOptional<NumericType> SVector4Slider::GetTypeInValue_1() const
```

AST · строки 370–373

```
372 Возвращает bIsUsingSlider ? SliderValue_1 : GetValueType(VisibleText_1.Get())
```

<a id="sym-1040031"></a>

## SVector4Slider::GetTypeInValue_2

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 375 · function

```
TOptional<NumericType> SVector4Slider::GetTypeInValue_2() const
```

AST · строки 375–378

```
377 Возвращает bIsUsingSlider ? SliderValue_2 : GetValueType(VisibleText_2.Get())
```

<a id="sym-1040032"></a>

## SVector4Slider::GetTypeInValue_3

Source/Editor/GraphEditor/Public/KismetPins/SVector4Slider.h, строка 380 · function

```
TOptional<NumericType> SVector4Slider::GetTypeInValue_3() const
```

AST · строки 380–383

```
382 Возвращает bIsUsingSlider ? SliderValue_3 : GetValueType(VisibleText_3.Get())
```

<a id="sym-1040033"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1040034"></a>

## SVector4TextBox::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 30 · prototype

```
SVector4TextBox::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040035"></a>

## SVector4TextBox::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 32 · function

```
SVector4TextBox::SLATE_BEGIN_ARGS(SVector4TextBox)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1040036"></a>

## SVector4TextBox::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 33 · function

```
SVector4TextBox::SLATE_ATTRIBUTE(FString,VisibleText_0)
```

Границы Ctags · строки 33–151

```
46 Записывает в VisibleText_0 значение InArgs._VisibleText_0
47 Записывает в VisibleText_1 значение InArgs._VisibleText_1
48 Записывает в VisibleText_2 значение InArgs._VisibleText_2
49 Записывает в VisibleText_3 значение InArgs._VisibleText_3
50 Объявляет — const FLinearColor LabelClr = FLinearColor(1.f, 1.f, 1.f, 0.4f);
52 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 0 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeXAxisValueLabel", "X")) .ColorAndOpacity(LabelClr) ] .Value(this, &SVector4TextBox::GetTypeInValue_0) .OnValueCommitted(InArgs._OnNumericCommitted_Box_0) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 1 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeYAxisValueLabel", "Y")) .ColorAndOpacity(LabelClr) ] .Value(this, &SVector4TextBox::GetTypeInValue_1) .OnValueCommitted(InArgs._OnNumericCommitted_Box_1) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 2 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeZAxisValueLabel", "Z")) .ColorAndOpacity(LabelClr) ] .Value(this, &SVector4TextBox::GetTypeInValue_2) .OnValueCommitted(InArgs._OnNumericCommitted_Box_2) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeZAxisValueLabel_ToolTip", "Z value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 3 SNew(SNumericEntryBox<NumericType>) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(LOCTEXT("VectorNodeWAxisValueLabel", "W")) .ColorAndOpacity(LabelClr) ] .Value(this, &SVector4TextBox::GetTypeInValue_3) .OnValueCommitted(InArgs._OnNumericCommitted_Box_3) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(LOCTEXT("VectorNodeWAxisValueLabel_ToolTip", "W value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] ] ]
```

<a id="sym-1040037"></a>

## SVector4TextBox::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 155 · function

```
NumericType SVector4TextBox::GetValueType(const FString & InString) const
```

AST · строки 155–171

```
157 Операция — static_assert(std::is_floating_point_v<NumericType>);
159 Если (std::is_same_v<float, NumericType>)
161   Возвращает FCString::Atof(*InString)
163 Иначе
163   Если (std::is_same_v<double, NumericType>)
165     Возвращает FCString::Atod(*InString)
167   Иначе
169     Возвращает NumericType{}
```

<a id="sym-1040038"></a>

## SVector4TextBox::GetTypeInValue_0

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 173 · function

```
TOptional<NumericType> SVector4TextBox::GetTypeInValue_0() const
```

AST · строки 173–176

```
175 Возвращает GetValueType(VisibleText_0.Get())
```

<a id="sym-1040039"></a>

## SVector4TextBox::GetTypeInValue_1

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 178 · function

```
TOptional<NumericType> SVector4TextBox::GetTypeInValue_1() const
```

AST · строки 178–181

```
180 Возвращает GetValueType(VisibleText_1.Get())
```

<a id="sym-1040040"></a>

## SVector4TextBox::GetTypeInValue_2

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 183 · function

```
TOptional<NumericType> SVector4TextBox::GetTypeInValue_2() const
```

AST · строки 183–186

```
185 Возвращает GetValueType(VisibleText_2.Get())
```

<a id="sym-1040041"></a>

## SVector4TextBox::GetTypeInValue_3

Source/Editor/GraphEditor/Public/KismetPins/SVector4TextBox.h, строка 188 · function

```
TOptional<NumericType> SVector4TextBox::GetTypeInValue_3() const
```

AST · строки 188–191

```
190 Возвращает GetValueType(VisibleText_3.Get())
```

<a id="sym-1040042"></a>

## SVectorSlider::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 21 · prototype

```
SVectorSlider::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040043"></a>

## SVectorSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 23 · function

```
SVectorSlider::SLATE_BEGIN_ARGS(SVectorSlider)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1040044"></a>

## SVectorSlider::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 24 · function

```
SVectorSlider::SLATE_ATTRIBUTE(FString,VisibleText_0)
```

Границы Ctags · строки 24–180

```
35 Записывает в bIsRotator значение bInIsRotator
36 Объявляет — const bool bUseRPY = false;
38 Записывает в PinProperty значение InProperty
39 Записывает в VisibleText_0 значение InArgs._VisibleText_0
40 Записывает в VisibleText_1 значение InArgs._VisibleText_1
41 Записывает в VisibleText_2 значение InArgs._VisibleText_2
42 Объявляет — const FLinearColor LabelClr = FLinearColor(1.f, 1.f, 1.f, 0.4f);
44 Записывает в OnNumericCommitted_0 значение InArgs._OnNumericCommitted_Box_0
45 Записывает в OnNumericCommitted_1 значение InArgs._OnNumericCommitted_Box_1
46 Записывает в OnNumericCommitted_2 значение InArgs._OnNumericCommitted_Box_2
48 Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { return PinProperty->GetMetaData(Key); });
53 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(PinProperty, PinProperty ? MetaDataGetter : nullptr);
55 Объявляет — const bool bAllowSpin = !(PinProperty && PinProperty->GetBoolMetaData("NoSpinbox"));
57 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 0 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( bIsRotator && bUseRPY ? LOCTEXT("VectorNodeRollValueLabel", "R") : LOCTEXT("VectorNodeXAxisValueLabel", "X") ) .ColorAndOpacity( LabelClr ) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value( this, &SVectorSlider::GetTypeInValue_0 ) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted( InArgs._OnNumericCommitted_Box_0 ) .OnValueChanged(this, &SVectorSlider::OnValueChanged_0) .OnBeginSliderMovement(this, &SVectorSlider::OnBeginSliderMovement_0) .OnEndSliderMovement(this, &SVectorSlider::OnEndSliderMovement_0) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(bIsRotator ? LOCTEXT("VectorNodeRollValueLabel_ToolTip", "Roll value (around X)") : LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 1 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( bIsRotator && bUseRPY ? LOCTEXT("VectorNodePitchValueLabel", "P") : LOCTEXT("VectorNodeYAxisValueLabel", "Y") ) .ColorAndOpacity( LabelClr ) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value( this, &SVectorSlider::GetTypeInValue_1 ) // LinearDeltaSensitivity needs to be left unset if not provided, rather than being set to some default .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted( InArgs._OnNumericCommitted_Box_1 ) .OnValueChanged(this, &SVectorSlider::OnValueChanged_1) .OnBeginSliderMovement(this, &SVectorSlider::OnBeginSliderMovement_1) .OnEndSliderMovement(this, &SVectorSlider::OnEndSliderMovement_1) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(bIsRotator ? LOCTEXT("VectorNodePitchValueLabel_ToolTip", "Pitch value (around Y)") : LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] + SHorizontalBox::Slot() .AutoWidth().Padding(2).HAlign(HAlign_Fill) [ // Create Text box 2 SNew(SNumericEntryBox<NumericType>) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .Text(bIsRotator && bUseRPY ? LOCTEXT("VectorNodeYawValueLabel", "Y") : LOCTEXT("VectorNodeZAxisValueLabel", "Z")) .ColorAndOpacity(LabelClr) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value(this, &SVectorSlider::GetTypeInValue_2) // LinearDeltaSensitivity needs to be left unset if not provided, rather than being set to some default .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(InArgs._OnNumericCommitted_Box_2) .OnValueChanged(this, &SVectorSlider::OnValueChanged_2) .OnBeginSliderMovement(this, &SVectorSlider::OnBeginSliderMovement_2) .OnEndSliderMovement(this, &SVectorSlider::OnEndSliderMovement_2) .Font(FAppStyle::GetFontStyle("Graph.VectorEditableTextBox")) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .ToolTipText(bIsRotator ? LOCTEXT("VectorNodeYawValueLabel_Tooltip", "Yaw value (around Z)") : LOCTEXT("VectorNodeZAxisValueLabel_ToolTip", "Z value")) .EditableTextBoxStyle(&FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("Graph.VectorEditableTextBox")) .BorderForegroundColor(FLinearColor::White) .BorderBackgroundColor(FLinearColor::White) ] ] ]
```

<a id="sym-1040045"></a>

## SVectorSlider::SLATE_ATTRIBUTE::__anon2fa32d860102

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 49 · function

```
SVectorSlider::SLATE_ATTRIBUTE::__anon2fa32d860102(const FName& Key)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&]
50 Возвращает PinProperty->GetMetaData(Key)
```

<a id="sym-1040046"></a>

## SVectorSlider::OnBeginSliderMovement_0

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 187 · function

```
void SVectorSlider::OnBeginSliderMovement_0()
```

AST · строки 187–191

```
189 Вызывает SyncValues()
190 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040047"></a>

## SVectorSlider::OnEndSliderMovement_0

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 196 · function

```
void SVectorSlider::OnEndSliderMovement_0(NumericType NewValue)
```

AST · строки 196–204

```
198 Записывает в bIsUsingSlider значение false
199 Если (LastSliderCommittedValue_0 != NewValue)
201   Вызывает OnNumericCommitted_0.ExecuteIfBound(NewValue, ETextCommit::Default)
202   Записывает в LastSliderCommittedValue_0 значение NewValue
```

<a id="sym-1040048"></a>

## SVectorSlider::OnBeginSliderMovement_1

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 209 · function

```
void SVectorSlider::OnBeginSliderMovement_1()
```

AST · строки 209–213

```
211 Вызывает SyncValues()
212 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040049"></a>

## SVectorSlider::OnEndSliderMovement_1

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 218 · function

```
void SVectorSlider::OnEndSliderMovement_1(NumericType NewValue)
```

AST · строки 218–226

```
220 Записывает в bIsUsingSlider значение false
221 Если (LastSliderCommittedValue_1 != NewValue)
223   Вызывает OnNumericCommitted_1.ExecuteIfBound(NewValue, ETextCommit::Default)
224   Записывает в LastSliderCommittedValue_1 значение NewValue
```

<a id="sym-1040050"></a>

## SVectorSlider::OnBeginSliderMovement_2

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 231 · function

```
void SVectorSlider::OnBeginSliderMovement_2()
```

AST · строки 231–235

```
233 Вызывает SyncValues()
234 Записывает в bIsUsingSlider значение true
```

<a id="sym-1040051"></a>

## SVectorSlider::OnEndSliderMovement_2

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 240 · function

```
void SVectorSlider::OnEndSliderMovement_2(NumericType NewValue)
```

AST · строки 240–248

```
242 Записывает в bIsUsingSlider значение false
243 Если (LastSliderCommittedValue_2 != NewValue)
245   Вызывает OnNumericCommitted_2.ExecuteIfBound(NewValue, ETextCommit::Default)
246   Записывает в LastSliderCommittedValue_2 значение NewValue
```

<a id="sym-1040052"></a>

## SVectorSlider::OnValueChanged_0

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 253 · function

```
void SVectorSlider::OnValueChanged_0(NumericType NewValue)
```

Выполняет присваивание SliderValue_0 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в SliderValue_0 значение NewValue
```

<a id="sym-1040053"></a>

## SVectorSlider::OnValueChanged_1

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 261 · function

```
void SVectorSlider::OnValueChanged_1(NumericType NewValue)
```

Выполняет присваивание SliderValue_1 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в SliderValue_1 значение NewValue
```

<a id="sym-1040054"></a>

## SVectorSlider::OnValueChanged_2

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 269 · function

```
void SVectorSlider::OnValueChanged_2(NumericType NewValue)
```

Выполняет присваивание SliderValue_2 из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–272

```
271 Записывает в SliderValue_2 значение NewValue
```

<a id="sym-1040055"></a>

## SVectorSlider::SyncValues

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 274 · function

```
void SVectorSlider::SyncValues()
```

AST · строки 274–279

```
276 Записывает в SliderValue_0 значение LastSliderCommittedValue_0 = GetTypeInValue_0().GetValue()
277 Записывает в SliderValue_1 значение LastSliderCommittedValue_1 = GetTypeInValue_1().GetValue()
278 Записывает в SliderValue_2 значение LastSliderCommittedValue_2 = GetTypeInValue_2().GetValue()
```

<a id="sym-1040056"></a>

## SVectorSlider::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 281 · function

```
NumericType SVectorSlider::GetValueType(const FString & InString) const
```

AST · строки 281–297

```
283 Операция — static_assert(std::is_floating_point_v<NumericType>);
285 Если (std::is_same_v<float, NumericType>)
287   Возвращает FCString::Atof(*InString)
289 Иначе
289   Если (std::is_same_v<double, NumericType>)
291     Возвращает FCString::Atod(*InString)
293   Иначе
295     Возвращает NumericType{}
```

<a id="sym-1040057"></a>

## SVectorSlider::GetTypeInValue_0

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 300 · function

```
TOptional<NumericType> SVectorSlider::GetTypeInValue_0() const
```

AST · строки 300–303

```
302 Возвращает bIsUsingSlider ? SliderValue_0 :GetValueType(VisibleText_0.Get())
```

<a id="sym-1040058"></a>

## SVectorSlider::GetTypeInValue_1

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 306 · function

```
TOptional<NumericType> SVectorSlider::GetTypeInValue_1() const
```

AST · строки 306–309

```
308 Возвращает bIsUsingSlider ? SliderValue_1 : GetValueType(VisibleText_1.Get())
```

<a id="sym-1040059"></a>

## SVectorSlider::GetTypeInValue_2

Source/Editor/GraphEditor/Public/KismetPins/SVectorSlider.h, строка 311 · function

```
TOptional<NumericType> SVectorSlider::GetTypeInValue_2() const
```

AST · строки 311–314

```
313 Возвращает bIsUsingSlider ? SliderValue_2 : GetValueType(VisibleText_2.Get())
```

<a id="sym-1040060"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1040061"></a>

## SVectorTextBox::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 28 · prototype

```
SVectorTextBox::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040062"></a>

## SVectorTextBox::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 30 · function

```
SVectorTextBox::SLATE_BEGIN_ARGS(SVectorTextBox)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1040063"></a>

## SVectorTextBox::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 31 · function

```
SVectorTextBox::SLATE_ATTRIBUTE(FString,VisibleText_0)
```

Границы Ctags · строки 31–126

```
42 Записывает в bIsRotator значение bInIsRotator
43 Объявляет — const bool bUseRPY = false;
45 Записывает в VisibleText_0 значение InArgs._VisibleText_0
46 Записывает в VisibleText_1 значение InArgs._VisibleText_1
47 Записывает в VisibleText_2 значение InArgs._VisibleText_2
48 Объявляет — const FLinearColor LabelClr = FLinearColor( 1.f, 1.f, 1.f, 0.4f );
50 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 0 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( bIsRotator && bUseRPY ? LOCTEXT("VectorNodeRollValueLabel", "R") : LOCTEXT("VectorNodeXAxisValueLabel", "X") ) .ColorAndOpacity( LabelClr ) ] .Value( this, &SVectorTextBox::GetTypeInValue_0 ) .OnValueCommitted( InArgs._OnNumericCommitted_Box_0 ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText( bIsRotator ? LOCTEXT("VectorNodeRollValueLabel_ToolTip", "Roll value (around X)") : LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 1 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( bIsRotator && bUseRPY ? LOCTEXT("VectorNodePitchValueLabel", "P") : LOCTEXT("VectorNodeYAxisValueLabel", "Y") ) .ColorAndOpacity( LabelClr ) ] .Value( this, &SVectorTextBox::GetTypeInValue_1 ) .OnValueCommitted( InArgs._OnNumericCommitted_Box_1 ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(bIsRotator ? LOCTEXT("VectorNodePitchValueLabel_ToolTip", "Pitch value (around Y)") : LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 2 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( bIsRotator && bUseRPY ? LOCTEXT("VectorNodeYawValueLabel", "Y") : LOCTEXT("VectorNodeZAxisValueLabel", "Z") ) .ColorAndOpacity( LabelClr ) ] .Value( this, &SVectorTextBox::GetTypeInValue_2 ) .OnValueCommitted( InArgs._OnNumericCommitted_Box_2 ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(bIsRotator ? LOCTEXT("VectorNodeYawValueLabel_Tooltip", "Yaw value (around Z)") : LOCTEXT("VectorNodeZAxisValueLabel_ToolTip", "Z value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] ] ]
```

<a id="sym-1040064"></a>

## SVectorTextBox::GetValueType

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 130 · function

```
NumericType SVectorTextBox::GetValueType(const FString & InString) const
```

AST · строки 130–146

```
132 Операция — static_assert(std::is_floating_point_v<NumericType>);
134 Если (std::is_same_v<float, NumericType>)
136   Возвращает FCString::Atof(*InString)
138 Иначе
138   Если (std::is_same_v<double, NumericType>)
140     Возвращает FCString::Atod(*InString)
142   Иначе
144     Возвращает NumericType{}
```

<a id="sym-1040065"></a>

## SVectorTextBox::GetTypeInValue_0

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 149 · function

```
TOptional<NumericType> SVectorTextBox::GetTypeInValue_0() const
```

AST · строки 149–152

```
151 Возвращает GetValueType(VisibleText_0.Get())
```

<a id="sym-1040066"></a>

## SVectorTextBox::GetTypeInValue_1

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 155 · function

```
TOptional<NumericType> SVectorTextBox::GetTypeInValue_1() const
```

AST · строки 155–158

```
157 Возвращает GetValueType(VisibleText_1.Get())
```

<a id="sym-1040067"></a>

## SVectorTextBox::GetTypeInValue_2

Source/Editor/GraphEditor/Public/KismetPins/SVectorTextBox.h, строка 161 · function

```
TOptional<NumericType> SVectorTextBox::GetTypeInValue_2() const
```

AST · строки 161–164

```
163 Возвращает GetValueType(VisibleText_2.Get())
```

<a id="sym-1040068"></a>

## FMarqueeOperation::FMarqueeOperation

Source/Editor/GraphEditor/Public/MarqueeOperation.h, строка 15 · function

```
FMarqueeOperation::FMarqueeOperation()
```

AST · строки 15–18

```
16 Инициализирует — : Operation(Add)
17 Пустое тело функции.
```

<a id="sym-1040069"></a>

## FMarqueeOperation::IsValid

Source/Editor/GraphEditor/Public/MarqueeOperation.h, строка 32 · function

```
bool FMarqueeOperation::IsValid() const
```

Возвращает результат Rect.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Rect.IsValid()
```

<a id="sym-1040070"></a>

## FMarqueeOperation::Start

Source/Editor/GraphEditor/Public/MarqueeOperation.h, строка 37 · function

```
void FMarqueeOperation::Start(const UE::Slate::FDeprecateVector2DParameter & InStartLocation,FMarqueeOperation::Type InOperationType)
```

AST · строки 37–41

```
39 Записывает в Rect значение FMarqueeRect(InStartLocation)
40 Записывает в Operation значение InOperationType
```

<a id="sym-1040071"></a>

## FMarqueeOperation::End

Source/Editor/GraphEditor/Public/MarqueeOperation.h, строка 43 · function

```
void FMarqueeOperation::End()
```

AST · строки 43–46

```
45 Записывает в Rect значение FMarqueeRect()
```

<a id="sym-1040072"></a>

## FMarqueeOperation::OperationTypeFromMouseEvent

Source/Editor/GraphEditor/Public/MarqueeOperation.h, строка 50 · function

```
FMarqueeOperation::Type FMarqueeOperation::OperationTypeFromMouseEvent(const FPointerEvent & MouseEvent)
```

AST · строки 50–68

```
52 Если (MouseEvent.IsControlDown())
54   Возвращает FMarqueeOperation::Invert
56 Иначе
56   Если (MouseEvent.IsShiftDown())
58     Возвращает FMarqueeOperation::Add
60   Иначе
60     Если (MouseEvent.IsAltDown())
62       Возвращает FMarqueeOperation::Remove
64     Иначе
66       Возвращает FMarqueeOperation::Replace
```

<a id="sym-1040073"></a>

## FNodeFactory::CreateNodeWidget

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 26 · prototype

```
UE_API TSharedPtr<SGraphNode> FNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038739)

Комментарий исходника

```
Create a widget for the supplied node
```

<a id="sym-1040074"></a>

## FNodeFactory::CreatePinWidget

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 29 · prototype

```
UE_API TSharedPtr<SGraphPin> FNodeFactory::CreatePinWidget(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038740)

Комментарий исходника

```
Create a widget for the supplied pin
```

<a id="sym-1040075"></a>

## FNodeFactory::CreateK2PinWidget

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 32 · prototype

```
UE_API TSharedPtr<SGraphPin> FNodeFactory::CreateK2PinWidget(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038741)

Комментарий исходника

```
Create a K2 schema default widget for the supplied pin
```

<a id="sym-1040076"></a>

## FNodeFactory::CreateConnectionPolicy

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 35 · prototype

```
UE_API FConnectionDrawingPolicy * FNodeFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038742)

Комментарий исходника

```
Create a pin connection factory for the supplied schema
```

<a id="sym-1040077"></a>

## FGraphNodeFactory::CreateNodeWidget

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 43 · prototype

```
UE_API TSharedPtr<SGraphNode> FGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038743)

Комментарий исходника

```
Create a widget for the supplied node
```

<a id="sym-1040078"></a>

## FGraphNodeFactory::CreatePinWidget

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 46 · prototype

```
UE_API TSharedPtr<SGraphPin> FGraphNodeFactory::CreatePinWidget(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038744)

Комментарий исходника

```
Create a widget for the supplied pin
```

<a id="sym-1040079"></a>

## FGraphNodeFactory::CreateConnectionPolicy

Source/Editor/GraphEditor/Public/NodeFactory.h, строка 49 · prototype

```
UE_API FConnectionDrawingPolicy * FGraphNodeFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038745)

Комментарий исходника

```
Create a pin connection factory for the supplied schema
```

<a id="sym-1040080"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 31 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsGraphNodeHovered)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsGraphNodeHovered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1040081"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCommentBubbleToggled,bool)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCommentBubbleToggled,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1040082"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 38 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1040083"></a>

## SCommentBubble::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 43 · function

```
SCommentBubble::SLATE_BEGIN_ARGS(SCommentBubble)
```

AST · строки 43–51

```
44 Инициализирует — : _GraphNode( NULL ) , _ColorAndOpacity( FLinearColor::White ) , _AllowPinning( false ) , _EnableTitleBarBubble( false ) , _EnableBubbleCtrls( false ) , _InvertLODCulling( false ) , _GraphLOD( EGraphRenderingLOD::DefaultDetail )
51 Пустое тело функции.
```

<a id="sym-1040084"></a>

## SCommentBubble::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 54 · prototype

```
SCommentBubble::SLATE_ARGUMENT(UEdGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
the GraphNode this bubble should interact with
```

<a id="sym-1040085"></a>

## SCommentBubble::OnCursorQuery

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 103 · prototype

```
UE_API FCursorReply SCommentBubble::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038747)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1040086"></a>

## SCommentBubble::Tick

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 104 · prototype

```
UE_API void SCommentBubble::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038748)

<a id="sym-1040087"></a>

## SCommentBubble::TickVisibility

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 108 · prototype

```
UE_API void SCommentBubble::TickVisibility(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038749)

Комментарий исходника

```
Updates the comment Visibility
```

<a id="sym-1040088"></a>

## SCommentBubble::GetOffset

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 112 · prototype

```
UE_API FVector2D SCommentBubble::GetOffset() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038753)

Комментарий исходника

```
Returns the offset from the SNode center slot
```

<a id="sym-1040089"></a>

## SCommentBubble::GetOffset2f

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 113 · prototype

```
UE_API FVector2f SCommentBubble::GetOffset2f() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038754)

<a id="sym-1040090"></a>

## SCommentBubble::GetArrowCenterOffset

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 116 · prototype

```
UE_API float SCommentBubble::GetArrowCenterOffset() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038755)

Комментарий исходника

```
Returns the offset to the arrow center accounting for zoom on either the comment bubble or the title bar button based on current state
```

<a id="sym-1040091"></a>

## SCommentBubble::GetSize

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 120 · prototype

```
UE_API FVector2D SCommentBubble::GetSize() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038756)

Комментарий исходника

```
Returns the bubble size
```

<a id="sym-1040092"></a>

## SCommentBubble::GetSize2f

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 121 · prototype

```
UE_API FVector2f SCommentBubble::GetSize2f() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038757)

<a id="sym-1040093"></a>

## SCommentBubble::IsBubbleVisible

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 124 · prototype

```
UE_API bool SCommentBubble::IsBubbleVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038758)

Комментарий исходника

```
Returns if comment bubble is visible
```

<a id="sym-1040094"></a>

## SCommentBubble::IsScalingAllowed

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 127 · prototype

```
UE_API bool SCommentBubble::IsScalingAllowed() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038759)

Комментарий исходника

```
Returns if graph scaling can be applied to this bubble
```

<a id="sym-1040095"></a>

## SCommentBubble::OnCommentBubbleToggle

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 130 · prototype

```
UE_API void SCommentBubble::OnCommentBubbleToggle(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038770)

Комментарий исходника

```
Called to display/hide the comment bubble
```

<a id="sym-1040096"></a>

## SCommentBubble::SetCommentBubbleVisibility

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 133 · prototype

```
UE_API void SCommentBubble::SetCommentBubbleVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038771)

Комментарий исходника

```
Directly sets the bubble's visibility, without assuming it was from a user action (no undo transaction, or OnToggled callback)
```

<a id="sym-1040097"></a>

## SCommentBubble::OnPinStateToggle

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 136 · prototype

```
UE_API void SCommentBubble::OnPinStateToggle(ECheckBoxState State) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038773)

Комментарий исходника

```
Called when a node's comment bubble pinned state is changed
```

<a id="sym-1040098"></a>

## SCommentBubble::UpdateBubble

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 139 · prototype

```
UE_API void SCommentBubble::UpdateBubble()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038750)

Комментарий исходника

```
Called to update the bubble widget layout
```

<a id="sym-1040099"></a>

## SCommentBubble::TextBlockHasKeyboardFocus

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 142 · prototype

```
UE_API bool SCommentBubble::TextBlockHasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038752)

Комментарий исходника

```
Returns if the text block currently has keyboard focus
```

<a id="sym-1040100"></a>

## SCommentBubble::GetScaleButtonTooltip

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 147 · prototype

```
UE_API FText SCommentBubble::GetScaleButtonTooltip() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038760)

Комментарий исходника

```
Returns the current scale button tooltip
```

<a id="sym-1040101"></a>

## SCommentBubble::GetBubbleVisibility

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 150 · prototype

```
UE_API EVisibility SCommentBubble::GetBubbleVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038768)

Комментарий исходника

```
Called to determine if the comment bubble's current visibility
```

<a id="sym-1040102"></a>

## SCommentBubble::GetToggleButtonVisibility

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 153 · prototype

```
UE_API EVisibility SCommentBubble::GetToggleButtonVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038767)

Комментарий исходника

```
Called to determine if the toggle button's current visibility
```

<a id="sym-1040103"></a>

## SCommentBubble::GetToggleButtonColor

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 156 · prototype

```
UE_API FSlateColor SCommentBubble::GetToggleButtonColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038761)

Комментарий исходника

```
Returns the color for the toggle bubble including the opacity value
```

<a id="sym-1040104"></a>

## SCommentBubble::GetBubbleColor

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 159 · prototype

```
UE_API FSlateColor SCommentBubble::GetBubbleColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038762)

Комментарий исходника

```
Returns the color of the main bubble
```

<a id="sym-1040105"></a>

## SCommentBubble::OnCommentTextCommitted

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 162 · prototype

```
UE_API void SCommentBubble::OnCommentTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038763)

Комментарий исходника

```
Called when the comment text is committed
```

<a id="sym-1040106"></a>

## SCommentBubble::GetTextBackgroundColor

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 164 · prototype

```
UE_API FSlateColor SCommentBubble::GetTextBackgroundColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038764)

<a id="sym-1040107"></a>

## SCommentBubble::GetTextForegroundColor

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 165 · prototype

```
UE_API FSlateColor SCommentBubble::GetTextForegroundColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038765)

<a id="sym-1040108"></a>

## SCommentBubble::GetReadOnlyTextForegroundColor

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 166 · prototype

```
UE_API FSlateColor SCommentBubble::GetReadOnlyTextForegroundColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038766)

<a id="sym-1040109"></a>

## SCommentBubble::GetToggleButtonCheck

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 168 · prototype

```
UE_API ECheckBoxState SCommentBubble::GetToggleButtonCheck() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038769)

Комментарий исходника

```
Returns bubble toggle check state
```

<a id="sym-1040110"></a>

## SCommentBubble::GetPinnedButtonCheck

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 171 · prototype

```
UE_API ECheckBoxState SCommentBubble::GetPinnedButtonCheck() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038772)

Комментарий исходника

```
Returns pinned check state
```

<a id="sym-1040111"></a>

## SCommentBubble::IsReadOnly

Source/Editor/GraphEditor/Public/SCommentBubble.h, строка 174 · prototype

```
UE_API bool SCommentBubble::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038774)

Комментарий исходника

```
Called to determine if the comment bubble is readonly
```

<a id="sym-1040112"></a>

## DECLARE_DELEGATE

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 56 · prototype

```
DECLARE_DELEGATE(FOnRenameRequestActionNode)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequestActionNode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1040113"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 58 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FCreateWidgetMouseButtonDown,TWeakPtr<FEdGraphSchemaAction>)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCreateWidgetMouseButtonDown,TWeakPtr<FEdGraphSchemaAction>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040114"></a>

## SDefaultGraphActionWidget::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 63 · function

```
SDefaultGraphActionWidget::SLATE_BEGIN_ARGS(SDefaultGraphActionWidget)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1040115"></a>

## SDefaultGraphActionWidget::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 64 · prototype

```
SDefaultGraphActionWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1040116"></a>

## SDefaultGraphActionWidget::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 68 · prototype

```
UE_API FReply SDefaultGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038784)

<a id="sym-1040117"></a>

## FCreateWidgetForActionData::FCreateWidgetForActionData

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 93 · function

```
FCreateWidgetForActionData::FCreateWidgetForActionData(FOnRenameRequestActionNode * const InOnRenameRequest)
```

AST · строки 93–98

```
94 Инициализирует — : OnRenameRequest(InOnRenameRequest) , bIsReadOnly(false)
96 Пустое тело функции.
```

<a id="sym-1040118"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 118 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnCreateWidgetForAction,FCreateWidgetForActionData * const)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnCreateWidgetForAction,FCreateWidgetForActionData * const). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040119"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 120 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SExpanderArrow>,FOnCreateCustomRowExpander,FCustomExpanderData const &)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SExpanderArrow>,FOnCreateCustomRowExpander,FCustomExpanderData const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040120"></a>

## SGraphActionMenu::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 122 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_TwoParams(FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1040121"></a>

## SGraphActionMenu::DECLARE_DELEGATE_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 124 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_OneParam(FOnActionDoubleClicked,const TArray<TSharedPtr<FEdGraphSchemaAction>> &)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionDoubleClicked,const TArray<TSharedPtr<FEdGraphSchemaAction>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1040122"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 126 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnActionDragged,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,const FPointerEvent &)
```

Явное объявление · строки 126–126

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnActionDragged,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1040123"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 128 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnCategoryDragged,const FText &,const FPointerEvent &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnCategoryDragged,const FText &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1040124"></a>

## SGraphActionMenu::DECLARE_DELEGATE_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 130 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_OneParam(FOnCollectAllActions,FGraphActionListBuilderBase &)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectAllActions,FGraphActionListBuilderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1040125"></a>

## SGraphActionMenu::DECLARE_DELEGATE_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 132 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_OneParam(FOnCollectStaticSections,TArray<int32> &)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectStaticSections,TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1040126"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 136 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanRenameSelectedAction,TWeakPtr<FGraphActionNode>)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRenameSelectedAction,TWeakPtr<FGraphActionNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040127"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 138 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetSectionTitle,int32)
```

Явное объявление · строки 138–138

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetSectionTitle,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040128"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 140 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IToolTip>,FGetSectionToolTip,int32)
```

Явное объявление · строки 140–140

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IToolTip>,FGetSectionToolTip,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040129"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 142 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FGetSectionWidget,TSharedRef<SWidget>,int32)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetSectionWidget,TSharedRef<SWidget>,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1040130"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 144 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal(FText,FGetFilterText)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetFilterText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1040131"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 146 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnActionMatchesName,FEdGraphSchemaAction *,const FName &)
```

Явное объявление · строки 146–146

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnActionMatchesName,FEdGraphSchemaAction *,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1040132"></a>

## SGraphActionMenu::DECLARE_DELEGATE_RetVal

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 148 · prototype

```
SGraphActionMenu::DECLARE_DELEGATE_RetVal(TSharedRef<FGraphActionListBuilderBase>,FOnGetActionList)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FGraphActionListBuilderBase>,FOnGetActionList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1040133"></a>

## SGraphActionMenu::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 150 · function

```
SGraphActionMenu::SLATE_BEGIN_ARGS(SGraphActionMenu)
```

AST · строки 150–160

```
151 Инициализирует — : _AutoExpandActionMenu(false) , _AlphaSortItems(true) , _SortItemsRecursively(true) , _ShowFilterTextBox(true) , _UseSectionStyling(false) , _bAllowPreselectedItemActivation(false) , _DefaultRowExpanderBaseIndentLevel(0) , _GraphObj(nullptr) , _bAutomaticallySelectSingleAction(false)
160 Пустое тело функции.
```

<a id="sym-1040134"></a>

## SGraphActionMenu::SLATE_EVENT

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 162 · prototype

```
SGraphActionMenu::SLATE_EVENT(FOnActionSelected,OnActionSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1040135"></a>

## SGraphActionMenu::AddReferencedObjects

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 195 · prototype

```
UE_API void SGraphActionMenu::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038826)

Комментарий исходника

```
FGCObject override
```

<a id="sym-1040136"></a>

## SGraphActionMenu::GetReferencerName

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 196 · prototype

```
UE_API FString SGraphActionMenu::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038827)

<a id="sym-1040137"></a>

## SGraphActionMenu::RefreshAllActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 203 · prototype

```
UE_API void SGraphActionMenu::RefreshAllActions(bool bPreserveExpansion,bool bHandleOnSelectionEvent=true)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038793)

Комментарий исходника

```
Refreshes the actions that this widget should display

@param bPreserveExpansion		TRUE if the expansion state of the tree should be preserved
@param bHandleOnSelectionEvent		TRUE if the item should be selected and any actions that occur with selection will be handled. FALSE and only selection will occur
```

<a id="sym-1040138"></a>

## SGraphActionMenu::GetSectionExpansion

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 206 · prototype

```
UE_API void SGraphActionMenu::GetSectionExpansion(TMap<int32,bool> & SectionExpansion) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038794)

Комментарий исходника

```
Returns a map of all top level sections and their current expansion state.
```

<a id="sym-1040139"></a>

## SGraphActionMenu::SetSectionExpansion

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 209 · prototype

```
UE_API void SGraphActionMenu::SetSectionExpansion(const TMap<int32,bool> & SectionExpansion)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038795)

Комментарий исходника

```
Sets the sections to be expanded of all top level sections.
```

<a id="sym-1040140"></a>

## SGraphActionMenu::OnKeyDown

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 291 · prototype

```
UE_API FReply SGraphActionMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038824)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040141"></a>

## SGraphActionMenu::GetFilterTextBox

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 295 · prototype

```
UE_API TSharedRef<SEditableTextBox> SGraphActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038796)

Комментарий исходника

```
Get filter text box widget
```

<a id="sym-1040142"></a>

## SGraphActionMenu::GetSelectedActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 298 · prototype

```
UE_API void SGraphActionMenu::GetSelectedActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutSelectedActions) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038797)

Комментарий исходника

```
Get action that is currently selected
```

<a id="sym-1040143"></a>

## SGraphActionMenu::OnRequestRenameOnActionNode

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 301 · prototype

```
UE_API void SGraphActionMenu::OnRequestRenameOnActionNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038798)

Комментарий исходника

```
Initiates a rename on the selected action node, if possible
```

<a id="sym-1040144"></a>

## SGraphActionMenu::CanRequestRenameOnActionNode

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 304 · prototype

```
UE_API bool SGraphActionMenu::CanRequestRenameOnActionNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038799)

Комментарий исходника

```
Queries if a rename on the selected action node is possible
```

<a id="sym-1040145"></a>

## SGraphActionMenu::GetSelectedCategoryName

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 307 · prototype

```
UE_API FString SGraphActionMenu::GetSelectedCategoryName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038800)

Комментарий исходника

```
Get category that is currently selected
```

<a id="sym-1040146"></a>

## SGraphActionMenu::GetSelectedCategorySubActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 310 · prototype

```
UE_API void SGraphActionMenu::GetSelectedCategorySubActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038801)

Комментарий исходника

```
Get category child actions that is currently selected
```

<a id="sym-1040147"></a>

## SGraphActionMenu::GetCategorySubActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 313 · prototype

```
UE_API void SGraphActionMenu::GetCategorySubActions(TWeakPtr<FGraphActionNode> InAction,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038802)

Комментарий исходника

```
Get category child actions for the passed in action
```

<a id="sym-1040148"></a>

## SGraphActionMenu::SelectItemByName

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 324 · prototype

```
UE_API bool SGraphActionMenu::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct,int32 SectionId=INDEX_NONE,bool bIsCategory=false)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038803)

Комментарий исходника

```
Selects an non-creation item in the list, searching by FName, deselects if name is none 

@param	ItemName		The name of the item to select
@param	SelectInfo		The selection type
@param	SectionId		If known, the section Id to restrict the selection to, useful in the case of categories where they can exist multiple times
@param	bIsCategory		TRUE if the selection is a category, categories obey different rules and it's hard to re-select properly without this knowledge
@return					TRUE if the item was successfully selected or the tree cleared, FALSE if unsuccessful
```

<a id="sym-1040149"></a>

## SGraphActionMenu::ExpandCategory

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 327 · prototype

```
UE_API void SGraphActionMenu::ExpandCategory(const FText & CategoryName)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038804)

Комментарий исходника

```
Expands any category with the associated name
```

<a id="sym-1040150"></a>

## SGraphActionMenu::OnMouseButtonDownEvent

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 330 · prototype

```
UE_API bool SGraphActionMenu::OnMouseButtonDownEvent(TWeakPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038823)

Комментарий исходника

```
Handler for mouse button going down
```

<a id="sym-1040151"></a>

## SGraphActionMenu::UpdateForNewActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 333 · prototype

```
UE_API void SGraphActionMenu::UpdateForNewActions(int32 IdxStart)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038807)

Комментарий исходника

```
Updates the displayed list starting from IdxStart, useful for async building the display list of actions
```

<a id="sym-1040152"></a>

## SGraphActionMenu::GenerateFilteredItems

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 335 · prototype

```
UE_API void SGraphActionMenu::GenerateFilteredItems(bool bPreserveExpansion)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038808)

Комментарий исходника

```
Regenerated filtered results (FilteredRootAction) based on filter text
```

<a id="sym-1040153"></a>

## SGraphActionMenu::GetFilterText

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 342 · prototype

```
UE_API FText SGraphActionMenu::GetFilterText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038819)

Комментарий исходника

```
Get current filter text
```

<a id="sym-1040154"></a>

## SGraphActionMenu::MarkActiveSuggestion

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 345 · prototype

```
UE_API void SGraphActionMenu::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038825)

Комментарий исходника

```
Change the selection to reflect the active suggestion
```

<a id="sym-1040155"></a>

## SGraphActionMenu::TryToSpawnActiveSuggestion

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 348 · prototype

```
UE_API bool SGraphActionMenu::TryToSpawnActiveSuggestion()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038813)

Комментарий исходника

```
Try to spawn the node reflected by the active suggestion
```

<a id="sym-1040156"></a>

## SGraphActionMenu::ShouldExpandNodes

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 351 · prototype

```
UE_API bool SGraphActionMenu::ShouldExpandNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038809)

Комментарий исходника

```
Returns true if the tree should be autoexpanded
```

<a id="sym-1040157"></a>

## SGraphActionMenu::CanRenameNode

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 354 · prototype

```
UE_API bool SGraphActionMenu::CanRenameNode(TWeakPtr<FGraphActionNode> InNode) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038810)

Комментарий исходника

```
Checks if the passed in node is safe for renaming
```

<a id="sym-1040158"></a>

## SGraphActionMenu::OnFilterTextChanged

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 359 · prototype

```
UE_API void SGraphActionMenu::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038811)

Комментарий исходника

```
Called when filter text changes
```

<a id="sym-1040159"></a>

## SGraphActionMenu::OnFilterTextCommitted

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 361 · prototype

```
UE_API void SGraphActionMenu::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038812)

Комментарий исходника

```
Called when enter is hit in search box
```

<a id="sym-1040160"></a>

## SGraphActionMenu::OnGetChildrenForCategory

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 363 · prototype

```
UE_API void SGraphActionMenu::OnGetChildrenForCategory(TSharedPtr<FGraphActionNode> InItem,TArray<TSharedPtr<FGraphActionNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038814)

Комментарий исходника

```
Get children
```

<a id="sym-1040161"></a>

## SGraphActionMenu::MakeWidget

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 365 · prototype

```
UE_API TSharedRef<ITableRow> SGraphActionMenu::MakeWidget(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038817)

Комментарий исходника

```
Create widget for the supplied node
```

<a id="sym-1040162"></a>

## SGraphActionMenu::OnItemSelected

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 373 · prototype

```
UE_API void SGraphActionMenu::OnItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038820)

Комментарий исходника

```
Called when tree item is selected 

@param	InSelectedItem	The action node that is being selected
@param	SelectInfo		Selection type - Only OnMouseClick and OnKeyPress will trigger a call to HandleSelection
```

<a id="sym-1040163"></a>

## SGraphActionMenu::HandleSelection

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 382 · prototype

```
UE_API bool SGraphActionMenu::HandleSelection(TSharedPtr<FGraphActionNode> & InSelectedItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038828)

Комментарий исходника

```
Executes the selection delegate providing it has been bound, and the provided action node given is valid and is an action node

@param InselectedItem	The graph action node selected

@return true if item selection delegate was executed
```

<a id="sym-1040164"></a>

## SGraphActionMenu::OnItemDoubleClicked

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 385 · prototype

```
UE_API void SGraphActionMenu::OnItemDoubleClicked(TSharedPtr<FGraphActionNode> InClickedItem)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038821)

Комментарий исходника

```
Called when tree item is double clicked
```

<a id="sym-1040165"></a>

## SGraphActionMenu::OnItemDragDetected

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 387 · prototype

```
UE_API FReply SGraphActionMenu::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038822)

Комментарий исходника

```
Called when tree item dragged
```

<a id="sym-1040166"></a>

## SGraphActionMenu::OnNameTextCommitted

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 389 · prototype

```
UE_API void SGraphActionMenu::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FGraphActionNode> InAction)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038815)

Комментарий исходника

```
Callback when rename text is committed
```

<a id="sym-1040167"></a>

## SGraphActionMenu::OnItemScrolledIntoView

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 391 · prototype

```
UE_API void SGraphActionMenu::OnItemScrolledIntoView(TSharedPtr<FGraphActionNode> InActionNode,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038816)

Комментарий исходника

```
Handler for when an item has scrolled into view after having been requested to do so
```

<a id="sym-1040168"></a>

## SGraphActionMenu::OnSetExpansionRecursive

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 393 · prototype

```
UE_API void SGraphActionMenu::OnSetExpansionRecursive(TSharedPtr<FGraphActionNode> InTreeNode,bool bInIsItemExpanded)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038829)

Комментарий исходника

```
Callback for expanding tree items recursively
```

<a id="sym-1040169"></a>

## SGraphActionMenu::ScoreAndAddActions

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 395 · prototype

```
UE_API void SGraphActionMenu::ScoreAndAddActions(int32 StartingIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038830)

Комментарий исходника

```
Helper function for adding and scoring actions from our builder
```

<a id="sym-1040170"></a>

## SGraphActionMenu::SelectPreviousAction

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 398 · prototype

```
UE_API void SGraphActionMenu::SelectPreviousAction(int32 Num=1)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038831)

Комментарий исходника

```
Helper functions for keyboard interaction
```

<a id="sym-1040171"></a>

## SGraphActionMenu::SelectNextAction

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 399 · prototype

```
UE_API void SGraphActionMenu::SelectNextAction(int32 Num=1)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038832)

<a id="sym-1040172"></a>

## SGraphActionMenu::SelectFirstAction

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 400 · prototype

```
UE_API void SGraphActionMenu::SelectFirstAction()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038833)

<a id="sym-1040173"></a>

## SGraphActionMenu::SelectLastAction

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 401 · prototype

```
UE_API void SGraphActionMenu::SelectLastAction()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038834)

<a id="sym-1040174"></a>

## SGraphActionMenu::GetFirstAction

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 403 · prototype

```
UE_API TSharedPtr<FGraphActionNode> SGraphActionMenu::GetFirstAction()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038835)

Комментарий исходника

```
General helper functions for accessing the filtered tree
```

<a id="sym-1040175"></a>

## SGraphActionMenu::GetFilteredActionNodes

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 404 · prototype

```
UE_API const TArray<TSharedPtr<FGraphActionNode>> & SGraphActionMenu::GetFilteredActionNodes(int32 * OutSelectedIndex=nullptr)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038836)

<a id="sym-1040176"></a>

## SGraphActionMenu::GetTotalLeafNodes

Source/Editor/GraphEditor/Public/SGraphActionMenu.h, строка 405 · prototype

```
UE_API int32 SGraphActionMenu::GetTotalLeafNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038837)

<a id="sym-1040177"></a>

## SGraphEditorActionMenu::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 32 · function

```
SGraphEditorActionMenu::SLATE_BEGIN_ARGS(SGraphEditorActionMenu)
```

AST · строки 32–36

```
33 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) , _NewNodePosition( FVector2f::ZeroVector ) , _AutoExpandActionMenu( false )
36 Пустое тело функции.
```

<a id="sym-1040178"></a>

## SGraphEditorActionMenu::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 38 · prototype

```
SGraphEditorActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1040179"></a>

## SGraphEditorActionMenu::~SGraphEditorActionMenu

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 48 · prototype

```
SGraphEditorActionMenu::~SGraphEditorActionMenu()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038838)

<a id="sym-1040180"></a>

## SGraphEditorActionMenu::RefreshAllActions

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 50 · prototype

```
void SGraphEditorActionMenu::RefreshAllActions()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038840)

<a id="sym-1040181"></a>

## SGraphEditorActionMenu::GetFilterTextBox

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 52 · prototype

```
TSharedRef<SEditableTextBox> SGraphEditorActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038842)

<a id="sym-1040182"></a>

## SGraphEditorActionMenu::OnActionSelected

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 65 · prototype

```
void SGraphEditorActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038843)

<a id="sym-1040183"></a>

## SGraphEditorActionMenu::CollectAllActions

Source/Editor/GraphEditor/Public/SGraphEditorActionMenu.h, строка 68 · prototype

```
void SGraphEditorActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038841)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1040184"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 66 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-1040185"></a>

## SNodeTitle::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 72 · function

```
SNodeTitle::SLATE_BEGIN_ARGS(SNodeTitle)
```

AST · строки 72–76

```
73 Инициализирует — : _StyleSet(&FAppStyle::Get()) , _Style(TEXT("Graph.Node.NodeTitle")) , _ExtraLineStyle(TEXT("Graph.Node.NodeTitleExtraLines"))
76 Пустое тело функции.
```

<a id="sym-1040186"></a>

## SNodeTitle::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 78 · prototype

```
SNodeTitle::SLATE_ARGUMENT(const ISlateStyle *,StyleSet)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1040187"></a>

## SNodeTitle::Tick

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 93 · prototype

```
UE_API void SNodeTitle::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039060)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040188"></a>

## SNodeTitle::GetHeadTitle

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 97 · prototype

```
UE_API FText SNodeTitle::GetHeadTitle() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039062)

Комментарий исходника

```
Returns the main title for the node
```

<a id="sym-1040189"></a>

## SNodeTitle::GetTitleSize

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 100 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SNodeTitle::GetTitleSize() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039063)

Комментарий исходника

```
Get the size of this title the last time it was drawn
```

<a id="sym-1040190"></a>

## SNodeTitle::MarkDirty

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 103 · prototype

```
UE_API void SNodeTitle::MarkDirty()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039064)

Комментарий исходника

```
Mark the cached title dirty
```

<a id="sym-1040191"></a>

## SNodeTitle::GetNodeTitle

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 122 · prototype

```
UE_API FText SNodeTitle::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039061)

Комментарий исходника

```
Gets the expected node title
```

<a id="sym-1040192"></a>

## SNodeTitle::RebuildWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 125 · prototype

```
UE_API void SNodeTitle::RebuildWidget()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039065)

Комментарий исходника

```
Rebuilds the widget if needed
```

<a id="sym-1040193"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 134 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-1040194"></a>

## SGraphNode::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 141 · prototype

```
UE_API void SGraphNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039075)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040195"></a>

## SGraphNode::OnDragLeave

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 142 · prototype

```
UE_API void SGraphNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039076)

<a id="sym-1040196"></a>

## SGraphNode::OnDragOver

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 143 · prototype

```
UE_API FReply SGraphNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039077)

<a id="sym-1040197"></a>

## SGraphNode::OnDrop

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 144 · prototype

```
UE_API FReply SGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039079)

<a id="sym-1040198"></a>

## SGraphNode::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 146 · prototype

```
UE_API FReply SGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039080)

<a id="sym-1040199"></a>

## SGraphNode::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 147 · prototype

```
UE_API FReply SGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039081)

<a id="sym-1040200"></a>

## SGraphNode::OnMouseButtonDoubleClick

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 148 · prototype

```
UE_API FReply SGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039082)

<a id="sym-1040201"></a>

## SGraphNode::GetToolTip

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 150 · prototype

```
UE_API TSharedPtr<IToolTip> SGraphNode::GetToolTip()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039083)

<a id="sym-1040202"></a>

## SGraphNode::OnToolTipClosing

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 151 · prototype

```
UE_API void SGraphNode::OnToolTipClosing()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039084)

<a id="sym-1040203"></a>

## SGraphNode::Tick

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 153 · prototype

```
UE_API void SGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039085)

<a id="sym-1040204"></a>

## SGraphNode::MoveTo

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 157 · prototype

```
UE_API void SGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039088)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1040205"></a>

## SGraphNode::GetPosition2f

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 158 · prototype

```
UE_API FVector2f SGraphNode::GetPosition2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039089)

<a id="sym-1040206"></a>

## SGraphNode::GetDesiredSizeForMarquee2f

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 159 · prototype

```
UE_API FVector2f SGraphNode::GetDesiredSizeForMarquee2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039090)

<a id="sym-1040207"></a>

## SGraphNode::GetNodeComment

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 160 · prototype

```
UE_API FString SGraphNode::GetNodeComment() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039093)

<a id="sym-1040208"></a>

## SGraphNode::GetObjectBeingDisplayed

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 161 · prototype

```
UE_API UObject * SGraphNode::GetObjectBeingDisplayed() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039094)

<a id="sym-1040209"></a>

## SGraphNode::SetIsEditable

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 165 · prototype

```
UE_API void SGraphNode::SetIsEditable(TAttribute<bool> InIsEditable)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039067)

Комментарий исходника

```
Set attribute for determining if widget is editable
```

<a id="sym-1040210"></a>

## SGraphNode::IsNodeEditable

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 168 · prototype

```
UE_API bool SGraphNode::IsNodeEditable() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039068)

Комментарий исходника

```
Returns if widget is editable, additionally considers if the owning graph is read only
```

<a id="sym-1040211"></a>

## SGraphNode::SetDoubleClickEvent

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 171 · prototype

```
UE_API void SGraphNode::SetDoubleClickEvent(FSingleNodeEvent InDoubleClickEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039069)

Комментарий исходника

```
Set event when node is double clicked
```

<a id="sym-1040212"></a>

## SGraphNode::SetOwner

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 174 · prototype

```
UE_API void SGraphNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039087)

Комментарий исходника

```
@param OwnerPanel  The GraphPanel that this node belongs to
```

<a id="sym-1040213"></a>

## SGraphNode::GetEditableNodeTitle

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 177 · prototype

```
UE_API FString SGraphNode::GetEditableNodeTitle() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039091)

Комментарий исходника

```
@return the editable title for a node
```

<a id="sym-1040214"></a>

## SGraphNode::GetEditableNodeTitleAsText

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 180 · prototype

```
UE_API FText SGraphNode::GetEditableNodeTitleAsText() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039092)

Комментарий исходника

```
@return the editable title for a node
```

<a id="sym-1040215"></a>

## SGraphNode::GetNodeTitleColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 183 · prototype

```
UE_API FSlateColor SGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039095)

Комментарий исходника

```
@return the tint for the node's title image
```

<a id="sym-1040216"></a>

## SGraphNode::GetNodeCommentColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 186 · prototype

```
UE_API FSlateColor SGraphNode::GetNodeCommentColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039100)

Комментарий исходника

```
@return the tint for the node's comment
```

<a id="sym-1040217"></a>

## SGraphNode::GetNodeBodyColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 189 · prototype

```
UE_API FSlateColor SGraphNode::GetNodeBodyColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039096)

Комментарий исходника

```
@return the tint for the node's main body
```

<a id="sym-1040218"></a>

## SGraphNode::GetNodeBodyBrush

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 192 · prototype

```
UE_API const FSlateBrush * SGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039097)

Комментарий исходника

```
@return the image brush to use for the node
```

<a id="sym-1040219"></a>

## SGraphNode::GetNodeTitleIconColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 195 · prototype

```
UE_API FSlateColor SGraphNode::GetNodeTitleIconColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039098)

Комментарий исходника

```
@return the tint for the node's title icon
```

<a id="sym-1040220"></a>

## SGraphNode::GetNodeTitleTextColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 198 · prototype

```
UE_API FLinearColor SGraphNode::GetNodeTitleTextColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039099)

Комментарий исходника

```
@return the tint for the node's title text
```

<a id="sym-1040221"></a>

## SGraphNode::GetNodeTooltip

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 201 · prototype

```
UE_API FText SGraphNode::GetNodeTooltip() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039101)

Комментарий исходника

```
@return the tooltip to display when over the node
```

<a id="sym-1040222"></a>

## SGraphNode::GetNodeObj

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 204 · prototype

```
UE_API UEdGraphNode * SGraphNode::GetNodeObj() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039102)

Комментарий исходника

```
@return the node being observed by this widget
```

<a id="sym-1040223"></a>

## SGraphNode::GetNodeUnderMouse

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 207 · prototype

```
UE_API TSharedRef<SGraphNode> SGraphNode::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039103)

Комментарий исходника

```
@return the node under the mouse (either this node or one of its children)
```

<a id="sym-1040224"></a>

## SGraphNode::GetOwnerPanel

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 209 · prototype

```
UE_API TSharedPtr<SGraphPanel> SGraphNode::GetOwnerPanel() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039104)

<a id="sym-1040225"></a>

## SGraphNode::UpdateGraphNode

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 214 · prototype

```
UE_API void SGraphNode::UpdateGraphNode()
```

Комментарий исходника

```
Update this GraphNode to match the data that it is observing
```

<a id="sym-1040226"></a>

## SGraphNode::CreatePinWidgets

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 217 · prototype

```
UE_API void SGraphNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039119)

Комментарий исходника

```
Create the widgets for pins on the node
```

<a id="sym-1040227"></a>

## SGraphNode::CreateStandardPinWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 220 · prototype

```
UE_API void SGraphNode::CreateStandardPinWidget(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039118)

Комментарий исходника

```
Create a single pin widget
```

<a id="sym-1040228"></a>

## SGraphNode::GetPins

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 227 · prototype

```
UE_API void SGraphNode::GetPins(TSet<TSharedRef<SWidget>> & AllPins) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039122)

Комментарий исходника

```
Get all the pins found on this node.

@param AllPins  The set of pins found on this node.
```

<a id="sym-1040229"></a>

## SGraphNode::GetPins

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 228 · prototype

```
UE_API void SGraphNode::GetPins(TArray<TSharedRef<SWidget>> & AllPins) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039123)

<a id="sym-1040230"></a>

## SGraphNode::GetHoveredPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 238 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNode::GetHoveredPin(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039124)

Комментарий исходника

```
Find the pin that is hovered.

@param MyGeometry  The geometry of the node
@param MouseEvent  Information about the mouse

@return A pointer to the pin widget hovered in this node, or invalid pointer if none.
```

<a id="sym-1040231"></a>

## SGraphNode::FindWidgetForPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 240 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNode::FindWidgetForPin(UEdGraphPin * ThePin) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039125)

<a id="sym-1040232"></a>

## SGraphNode::PlaySpawnEffect

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 242 · prototype

```
UE_API void SGraphNode::PlaySpawnEffect()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039126)

<a id="sym-1040233"></a>

## SGraphNode::NodeCoordToGraphCoord

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 245 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SGraphNode::NodeCoordToGraphCoord(const UE::Slate::FDeprecateVector2DParameter & PanelSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039078)

Комментарий исходника

```
Given a coordinate in SGraphNode space, return the same coordinate in graph space while taking zoom and panning of the parent graph into account
```

<a id="sym-1040234"></a>

## SGraphNode::GetContentScale

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 247 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SGraphNode::GetContentScale() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039127)

<a id="sym-1040235"></a>

## SGraphNode::GetColorAndOpacity

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 248 · prototype

```
UE_API FLinearColor SGraphNode::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039128)

<a id="sym-1040236"></a>

## SGraphNode::GetPinLabelColorAndOpacity

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 249 · prototype

```
UE_API FLinearColor SGraphNode::GetPinLabelColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039129)

<a id="sym-1040237"></a>

## SGraphNode::SetVerifyTextCommitEvent

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 252 · prototype

```
UE_API void SGraphNode::SetVerifyTextCommitEvent(FOnNodeVerifyTextCommit InOnVerifyTextCommit)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039070)

Комментарий исходника

```
Set event when text is committed on the node
```

<a id="sym-1040238"></a>

## SGraphNode::SetTextCommittedEvent

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 254 · prototype

```
UE_API void SGraphNode::SetTextCommittedEvent(FOnNodeTextCommitted InDelegate)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039071)

Комментарий исходника

```
Set event when text is committed on the node
```

<a id="sym-1040239"></a>

## SGraphNode::SetDisallowedPinConnectionEvent

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 256 · prototype

```
UE_API void SGraphNode::SetDisallowedPinConnectionEvent(SGraphEditor::FOnDisallowedPinConnection InOnDisallowedPinConnection)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039074)

Комментарий исходника

```
Set event when the user generates a warning tooltip because a connection was invalid
```

<a id="sym-1040240"></a>

## SGraphNode::OnCommentTextCommitted

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 258 · prototype

```
UE_API void SGraphNode::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039072)

Комментарий исходника

```
called to replace this nodes comment text
```

<a id="sym-1040241"></a>

## SGraphNode::OnCommentBubbleToggled

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 260 · prototype

```
UE_API void SGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039073)

Комментарий исходника

```
called when the node's comment bubble is toggled
```

<a id="sym-1040242"></a>

## SGraphNode::IsRenamePending

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 262 · function

```
bool SGraphNode::IsRenamePending() const
```

AST · строки 262–262

```
262 Возвращает bRenameIsPending
```

<a id="sym-1040243"></a>

## SGraphNode::RequestRenameOnSpawn

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 265 · function

```
void SGraphNode::RequestRenameOnSpawn()
```

Передаёт управление RequestRename без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает RequestRename()
```

<a id="sym-1040244"></a>

## SGraphNode::RequestRename

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 271 · prototype

```
UE_API void SGraphNode::RequestRename()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039141)

Комментарий исходника

```
flags node as rename pending if supported
```

<a id="sym-1040245"></a>

## SGraphNode::ApplyRename

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 274 · prototype

```
UE_API void SGraphNode::ApplyRename()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039142)

Комментарий исходника

```
Sets node into rename state if supported
```

<a id="sym-1040246"></a>

## SGraphNode::CancelRename

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 277 · prototype

```
UE_API void SGraphNode::CancelRename()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039143)

Комментарий исходника

```
Cancels the rename editing mode
```

<a id="sym-1040247"></a>

## SGraphNode::GetTitleRect

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 280 · prototype

```
UE_API FSlateRect SGraphNode::GetTitleRect() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039144)

Комментарий исходника

```
return rect of the title area
```

<a id="sym-1040248"></a>

## SGraphNode::NotifyDisallowedPinConnection

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 283 · prototype

```
UE_API void SGraphNode::NotifyDisallowedPinConnection(const class UEdGraphPin * PinA,const class UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039145)

Комментарий исходника

```
Called from drag drop code when a disallowed connection is hovered
```

<a id="sym-1040249"></a>

## SGraphNode::GetUnscaledPosition

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 286 · function

```
UE::Slate::FDeprecateVector2DResult SGraphNode::GetUnscaledPosition() const
```

AST · строки 286–286

```
286 Возвращает CachedUnscaledPosition
```

<a id="sym-1040250"></a>

## SGraphNode::GetCurrentLOD

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 289 · prototype

```
UE_API EGraphRenderingLOD::Type SGraphNode::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039150)

Комментарий исходника

```
Returns the current Node LOD or Highest LOD if unable to query
```

<a id="sym-1040251"></a>

## SGraphNode::RefreshErrorInfo

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 292 · prototype

```
UE_API void SGraphNode::RefreshErrorInfo()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039151)

Комментарий исходника

```
Called when GraphNode changes its error information, may be called when no change has actually occurred:
```

<a id="sym-1040252"></a>

## SGraphNode::InvalidateGraphData

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 295 · prototype

```
UE_API void SGraphNode::InvalidateGraphData()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039152)

Комментарий исходника

```
Called when ed graph data is cleared, indicating this widget can no longer safely access GraphNode - forwards call to owned pins:
```

<a id="sym-1040253"></a>

## SGraphNode::IsHidingPinWidgets

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 298 · function

```
bool SGraphNode::IsHidingPinWidgets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–298

```
298 Возвращает false
```

<a id="sym-1040254"></a>

## SGraphNode::GetPinBorder

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 301 · function

```
TOptional<const FSlateBrush * > SGraphNode::GetPinBorder(const SGraphPin * InGraphPin) const
```

AST · строки 301–301

```
301 Возвращает TOptional<const FSlateBrush*>()
```

<a id="sym-1040255"></a>

## SGraphNode::GetHighlightColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 304 · function

```
TOptional<FSlateColor> SGraphNode::GetHighlightColor(const SGraphPin * InGraphPin) const
```

AST · строки 304–304

```
304 Возвращает TOptional<FSlateColor>()
```

<a id="sym-1040256"></a>

## SGraphNode::GetPinTextColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 307 · function

```
TOptional<FSlateColor> SGraphNode::GetPinTextColor(const SGraphPin * InGraphPin) const
```

AST · строки 307–307

```
307 Возвращает TOptional<FSlateColor>()
```

<a id="sym-1040257"></a>

## SGraphNode::GetArrangedSnappedChildNodes

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 310 · prototype

```
TArray<FArrangedWidget> SGraphNode::GetArrangedSnappedChildNodes(const FGeometry & Geometry)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039155)

Комментарий исходника

```
snapping:
```

<a id="sym-1040258"></a>

## SGraphNode::GetSnappedChildForPosition

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 311 · prototype

```
TSharedPtr<SGraphNode> SGraphNode::GetSnappedChildForPosition(const FGeometry & Geometry,const FVector2f & Position,FVector2f & OutPositionInNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039156)

<a id="sym-1040259"></a>

## SGraphNode::GetNodeGeometry

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 312 · prototype

```
FGeometry SGraphNode::GetNodeGeometry(const FGeometry & Geometry) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039157)

<a id="sym-1040260"></a>

## SGraphNode::DrawChildrenNodeShadow

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 313 · prototype

```
void SGraphNode::DrawChildrenNodeShadow(const FGraphPanelSelectionSet & SelectionSet,FSlateWindowElementList & OutDrawElements,int32 NodeShadowsLayerId,const FGeometry & Geometry,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039158)

<a id="sym-1040261"></a>

## SGraphNode::GetPinsToDraw

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 315 · prototype

```
void SGraphNode::GetPinsToDraw(TSet<TSharedRef<SWidget>> & AllPins) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039161)

Комментарий исходника

```
Returns the set of pins that should have their connections drawn, including nested pins
```

<a id="sym-1040262"></a>

## SGraphNode::GetPinsIncludingSnappedChildren

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 317 · prototype

```
void SGraphNode::GetPinsIncludingSnappedChildren(TSet<TSharedRef<SWidget>> & AllPins) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039159)

Комментарий исходника

```
Returns all of the pins, including those nested within this node
```

<a id="sym-1040263"></a>

## SGraphNode::ForEachNodeIncludingChildren

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 318 · prototype

```
void SGraphNode::ForEachNodeIncludingChildren(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039163)

<a id="sym-1040264"></a>

## SGraphNode::ForEachPinOnSnappedChild

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 319 · prototype

```
void SGraphNode::ForEachPinOnSnappedChild(TFunctionRef<void (const TSharedRef<SGraphPin> &)> Ftor) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039164)

<a id="sym-1040265"></a>

## SGraphNode::ForEachNodeSnappedToControlFlowPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 320 · prototype

```
void SGraphNode::ForEachNodeSnappedToControlFlowPin(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039166)

<a id="sym-1040266"></a>

## SGraphNode::ForEachNodeSnappedToDataPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 321 · prototype

```
void SGraphNode::ForEachNodeSnappedToDataPin(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039167)

<a id="sym-1040267"></a>

## SGraphNode::SGraphNode

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 323 · prototype

```
UE_API SGraphNode::SGraphNode()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039130)

<a id="sym-1040268"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 325 · prototype

```
UE_API void SGraphNode::PositionThisNodeBetweenOtherNodes(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup,UEdGraphNode * PreviousNode,UEdGraphNode * NextNode,float HeightAboveWire) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039131)

<a id="sym-1040269"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 326 · prototype

```
UE_API void SGraphNode::PositionThisNodeBetweenOtherNodes(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup,TSet<UEdGraphNode * > & PreviousNodes,TSet<UEdGraphNode * > & NextNodes,float HeightAboveWire) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039132)

<a id="sym-1040270"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 327 · prototype

```
UE_API void SGraphNode::PositionThisNodeBetweenOtherNodes(const FVector2f & PrevPos,const FVector2f & NextPos,float HeightAboveWire) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039133)

<a id="sym-1040271"></a>

## SGraphNode::CanAllowInteractionUsingDragDropOp

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 332 · prototype

```
UE_API bool SGraphNode::CanAllowInteractionUsingDragDropOp(const UEdGraphNode * GraphNodePtr,const TSharedPtr<FActorDragDropOp> & DragDropOp)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039066)

Комментарий исходника

```
Check whether drag and drop functionality is permitted on the given node
```

<a id="sym-1040272"></a>

## SGraphNode::GetErrorMsgToolTip

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 339 · prototype

```
UE_API FText SGraphNode::GetErrorMsgToolTip() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039134)

Комментарий исходника

```
Function to get error description string

@return string to be displayed as tooltip.
```

<a id="sym-1040273"></a>

## SGraphNode::AddPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 346 · prototype

```
UE_API void SGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039121)

Комментарий исходника

```
Add a new pin to this graph node. The pin must be newly created.

@param PinToAdd   A new pin to add to this GraphNode.
```

<a id="sym-1040274"></a>

## SGraphNode::CreatePinWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 349 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039120)

Комментарий исходника

```
Hook that allows derived classes to supply their own SGraphPin derivatives for any pin.
```

<a id="sym-1040275"></a>

## SGraphNode::GetComplexTooltip

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 354 · function

```
TSharedPtr<SToolTip> SGraphNode::GetComplexTooltip()
```

AST · строки 354–354

```
354 Возвращает NULL
```

<a id="sym-1040276"></a>

## SGraphNode::CreateBelowWidgetControls

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 357 · function

```
void SGraphNode::CreateBelowWidgetControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 357–357

```
357 Пустое тело функции.
```

<a id="sym-1040277"></a>

## SGraphNode::CreateBelowPinControls

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 360 · function

```
void SGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-1040278"></a>

## SGraphNode::GetNameOverflowPolicy

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 363 · function

```
TOptional<ETextOverflowPolicy> SGraphNode::GetNameOverflowPolicy() const
```

AST · строки 363–363

```
363 Возвращает {}
```

<a id="sym-1040279"></a>

## SGraphNode::IsNameReadOnly

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 366 · prototype

```
UE_API bool SGraphNode::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039138)

Комментарий исходника

```
Helper function to check if node can be renamed
```

<a id="sym-1040280"></a>

## SGraphNode::OnVerifyNameTextChanged

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 369 · prototype

```
UE_API bool SGraphNode::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039139)

Комментарий исходника

```
Called when text is being committed to check for validity
```

<a id="sym-1040281"></a>

## SGraphNode::OnNameTextCommited

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 372 · prototype

```
UE_API void SGraphNode::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039140)

Комментарий исходника

```
Called when text is committed on the node
```

<a id="sym-1040282"></a>

## SGraphNode::GetErrorColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 375 · function

```
FSlateColor SGraphNode::GetErrorColor() const
```

AST · строки 375–375

```
375 Возвращает ErrorColor
```

<a id="sym-1040283"></a>

## SGraphNode::VisualWarningVisibility

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 378 · prototype

```
UE_API EVisibility SGraphNode::VisualWarningVisibility() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039135)

Комментарий исходника

```
Controls wether to show or not the visual warning message
```

<a id="sym-1040284"></a>

## SGraphNode::GetVisualWarningMsgToolTip

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 381 · prototype

```
UE_API FText SGraphNode::GetVisualWarningMsgToolTip() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039137)

Комментарий исходника

```
Function to get a visual warning description string(visual warnings does not break the build)
```

<a id="sym-1040285"></a>

## SGraphNode::GetVisualWarningColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 384 · prototype

```
UE_API FSlateColor SGraphNode::GetVisualWarningColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039136)

Комментарий исходника

```
Helper function to set the error color for the node
```

<a id="sym-1040286"></a>

## SGraphNode::GetErrorMessage

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 387 · function

```
FString SGraphNode::GetErrorMessage() const
```

AST · строки 387–387

```
387 Возвращает ErrorMsg
```

<a id="sym-1040287"></a>

## SGraphNode::UpdateErrorInfo

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 390 · prototype

```
UE_API void SGraphNode::UpdateErrorInfo()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039105)

Комментарий исходника

```
Called to set error text on the node
```

<a id="sym-1040288"></a>

## SGraphNode::SetupErrorReporting

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 393 · prototype

```
UE_API void SGraphNode::SetupErrorReporting()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039106)

Комментарий исходника

```
Set-up the error reporting widget for the node
```

<a id="sym-1040289"></a>

## SGraphNode::UseLowDetailNodeTitles

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 396 · prototype

```
UE_API bool SGraphNode::UseLowDetailNodeTitles() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039146)

Комментарий исходника

```
Should we use low-detail node titles?
```

<a id="sym-1040290"></a>

## SGraphNode::UseLowDetailPinNames

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 401 · function

```
bool SGraphNode::UseLowDetailPinNames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-1040291"></a>

## SGraphNode::GetCommentColor

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 406 · function

```
FSlateColor SGraphNode::GetCommentColor() const
```

AST · строки 406–406

```
406 Возвращает FLinearColor::White
```

<a id="sym-1040292"></a>

## SGraphNode::CreateAdvancedViewArrow

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 411 · prototype

```
UE_API void SGraphNode::CreateAdvancedViewArrow(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039116)

Комментарий исходника

```
Create button to show/hide advanced pins
```

<a id="sym-1040293"></a>

## SGraphNode::AdvancedViewArrowVisibility

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 414 · prototype

```
UE_API EVisibility SGraphNode::AdvancedViewArrowVisibility() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039112)

Комментарий исходника

```
Returns visibility of AdvancedViewButton
```

<a id="sym-1040294"></a>

## SGraphNode::OnAdvancedViewChanged

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 417 · prototype

```
UE_API void SGraphNode::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039113)

Комментарий исходника

```
Show/hide advanced view
```

<a id="sym-1040295"></a>

## SGraphNode::IsAdvancedViewChecked

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 420 · prototype

```
UE_API ECheckBoxState SGraphNode::IsAdvancedViewChecked() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039114)

Комментарий исходника

```
hidden == unchecked, shown == checked
```

<a id="sym-1040296"></a>

## SGraphNode::GetAdvancedViewArrow

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 423 · prototype

```
UE_API const FSlateBrush * SGraphNode::GetAdvancedViewArrow() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039115)

Комментарий исходника

```
Up when shown, down when hidden
```

<a id="sym-1040297"></a>

## SGraphNode::IsSelectedExclusively

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 426 · prototype

```
UE_API bool SGraphNode::IsSelectedExclusively() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039086)

Комментарий исходника

```
Checks if the node is the only node selected
```

<a id="sym-1040298"></a>

## SGraphNode::SetDefaultTitleAreaWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 428 · function

```
void SGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-1040299"></a>

## SGraphNode::CreateTitleWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 429 · prototype

```
UE_API TSharedRef<SWidget> SGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039107)

<a id="sym-1040300"></a>

## SGraphNode::CreateTitleRightWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 432 · prototype

```
UE_API TSharedRef<SWidget> SGraphNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039108)

Комментарий исходника

```
Optionally create a widget to dock to the right in the title bar of the node.
```

<a id="sym-1040301"></a>

## SGraphNode::CreateNodeContentArea

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 435 · prototype

```
UE_API TSharedRef<SWidget> SGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039111)

Комментарий исходника

```
Create the inner node content area, including the left/right pin boxes
```

<a id="sym-1040302"></a>

## SGraphNode::CreateInputSideAddButton

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 440 · function

```
void SGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

Границы Ctags · строки 440–440

```
440 Пустое тело функции.
```

<a id="sym-1040303"></a>

## SGraphNode::CreateOutputSideAddButton

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 443 · function

```
void SGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

Границы Ctags · строки 443–443

```
443 Пустое тело функции.
```

<a id="sym-1040304"></a>

## SGraphNode::AddPinButtonContent

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 446 · prototype

```
UE_API TSharedRef<SWidget> SGraphNode::AddPinButtonContent(FText PinText,FText PinTooltipText,bool bRightSide=true,FString DocumentationExcerpt=FString (),TSharedPtr<SToolTip> CustomTooltip=NULL)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039147)

Комментарий исходника

```
Creates widget for an Add pin button, which can then be added to the node
```

<a id="sym-1040305"></a>

## SGraphNode::IsAddPinButtonVisible

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 449 · prototype

```
UE_API EVisibility SGraphNode::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039148)

Комментарий исходника

```
Checks whether Add pin button should currently be visible
```

<a id="sym-1040306"></a>

## SGraphNode::OnAddPin

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 452 · function

```
FReply SGraphNode::OnAddPin()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает FReply::Handled()
```

<a id="sym-1040307"></a>

## SGraphNode::PopulateMetaTag

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 455 · prototype

```
UE_API void SGraphNode::PopulateMetaTag(class FGraphNodeMetaData * TagMeta) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039149)

Комментарий исходника

```
Populate a meta data tag with information about this graph node
```

<a id="sym-1040308"></a>

## SGraphNode::ShouldPinBeHidden

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 458 · prototype

```
UE_API bool SGraphNode::ShouldPinBeHidden(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039117)

Комментарий исходника

```
Returns TRUE if the input pin should be hidden from view
```

<a id="sym-1040309"></a>

## SGraphNode::GetEnabledStateWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 461 · prototype

```
UE_API TSharedPtr<SWidget> SGraphNode::GetEnabledStateWidget() const
```

Комментарий исходника

```
Returns the widget to use for the enabled state of the node
```

<a id="sym-1040310"></a>

## SGraphNode::CreateIconWidget

Source/Editor/GraphEditor/Public/SGraphNode.h, строка 464 · prototype

```
UE_API TSharedRef<SWidget> SGraphNode::CreateIconWidget()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039154)

Комментарий исходника

```
Returns the widget to use for the corner icon of the node
```

<a id="sym-1040311"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 34 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1040312"></a>

## SGraphNodeComment::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 40 · function

```
SGraphNodeComment::SLATE_BEGIN_ARGS(SGraphNodeComment)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1040313"></a>

## SGraphNodeComment::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 41 · prototype

```
SGraphNodeComment::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040314"></a>

## SGraphNodeComment::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 45 · prototype

```
UE_API FReply SGraphNodeComment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039178)

<a id="sym-1040315"></a>

## SGraphNodeComment::Tick

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 46 · prototype

```
UE_API void SGraphNodeComment::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039169)

<a id="sym-1040316"></a>

## SGraphNodeComment::OnDrop

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 47 · prototype

```
UE_API FReply SGraphNodeComment::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039170)

<a id="sym-1040317"></a>

## SGraphNodeComment::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 48 · prototype

```
UE_API void SGraphNodeComment::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039171)

<a id="sym-1040318"></a>

## SGraphNodeComment::GetShadowBrush

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 52 · prototype

```
UE_API const FSlateBrush * SGraphNodeComment::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039182)

Комментарий исходника

```
~ Begin SNodePanel::SNode Interface
```

<a id="sym-1040319"></a>

## SGraphNodeComment::GetOverlayBrushes

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 53 · prototype

```
UE_API void SGraphNodeComment::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039183)

<a id="sym-1040320"></a>

## SGraphNodeComment::ShouldAllowCulling

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 54 · function

```
bool SGraphNodeComment::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1040321"></a>

## SGraphNodeComment::GetSortDepth

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 55 · prototype

```
UE_API int32 SGraphNodeComment::GetSortDepth() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039179)

<a id="sym-1040322"></a>

## SGraphNodeComment::EndUserInteraction

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 56 · prototype

```
UE_API void SGraphNodeComment::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039185)

<a id="sym-1040323"></a>

## SGraphNodeComment::GetNodeComment

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 57 · prototype

```
UE_API FString SGraphNodeComment::GetNodeComment() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039176)

<a id="sym-1040324"></a>

## SGraphNodeComment::ComputeDesiredSize

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 61 · prototype

```
UE_API FVector2D SGraphNodeComment::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039175)

Комментарий исходника

```
~ Begin SPanel Interface
```

<a id="sym-1040325"></a>

## SGraphNodeComment::IsNameReadOnly

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 65 · prototype

```
UE_API bool SGraphNodeComment::IsNameReadOnly() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039173)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1040326"></a>

## SGraphNodeComment::GetCommentColor

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 66 · function

```
FSlateColor SGraphNodeComment::GetCommentColor() const
```

Возвращает результат GetCommentBodyColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает GetCommentBodyColor()
```

<a id="sym-1040327"></a>

## SGraphNodeComment::RequestRenameOnSpawn

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 68 · function

```
void SGraphNodeComment::RequestRenameOnSpawn()
```

AST · строки 68–72

```
70 Вызывает RequestRename()
71 Вызывает ApplyRename()
```

<a id="sym-1040328"></a>

## SGraphNodeComment::Construct

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 75 · prototype

```
UE_API void SGraphNodeComment::Construct(const FArguments & InArgs,UEdGraphNode_Comment * InNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039168)

<a id="sym-1040329"></a>

## SGraphNodeComment::CanBeSelected

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 78 · prototype

```
UE_API bool SGraphNodeComment::CanBeSelected(const FVector2f & MousePositionInNode) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039192)

Комментарий исходника

```
return if the node can be selected, by pointing given location
```

<a id="sym-1040330"></a>

## SGraphNodeComment::GetDesiredSizeForMarquee2f

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 81 · prototype

```
UE_API FVector2f SGraphNodeComment::GetDesiredSizeForMarquee2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039193)

Комментарий исходника

```
return size of the title bar
```

<a id="sym-1040331"></a>

## SGraphNodeComment::GetTitleRect

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 84 · prototype

```
UE_API FSlateRect SGraphNodeComment::GetTitleRect() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039194)

Комментарий исходника

```
return rect of the title bar
```

<a id="sym-1040332"></a>

## SGraphNodeComment::UpdateGraphNode

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 88 · prototype

```
UE_API void SGraphNodeComment::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039174)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1040333"></a>

## SGraphNodeComment::PopulateMetaTag

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 89 · prototype

```
UE_API void SGraphNodeComment::PopulateMetaTag(class FGraphNodeMetaData * TagMeta) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039195)

<a id="sym-1040334"></a>

## SGraphNodeComment::HandleSelection

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 96 · prototype

```
UE_API void SGraphNodeComment::HandleSelection(bool bIsSelected,bool bUpdateNodesUnderComment=false) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039180)

Комментарий исходника

```
Helper method to update selection state of comment and any nodes 'contained' within it
@param bSelected	If true comment is being selected, false otherwise
@param bUpdateNodesUnderComment If true then force the rebuild of the list of nodes under the comment
```

<a id="sym-1040335"></a>

## SGraphNodeComment::IsNodeUnderComment

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 99 · prototype

```
UE_API bool SGraphNodeComment::IsNodeUnderComment(UEdGraphNode_Comment * InCommentNode,const TSharedRef<SGraphNode> InNodeWidget) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039181)

Комментарий исходника

```
Helper function to determine if a node is under this comment widget or not
```

<a id="sym-1040336"></a>

## SGraphNodeComment::MoveTo

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 102 · prototype

```
UE_API void SGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039184)

Комментарий исходника

```
called when user is moving the comment node
```

<a id="sym-1040337"></a>

## SGraphNodeComment::GetTitleBarHeight

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 105 · prototype

```
UE_API float SGraphNodeComment::GetTitleBarHeight() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039186)

Комментарий исходника

```
~ Begin SGraphNodeResizable Interface
```

<a id="sym-1040338"></a>

## SGraphNodeComment::GetHitTestingBorder

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 106 · prototype

```
UE_API FSlateRect SGraphNodeComment::GetHitTestingBorder() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039187)

<a id="sym-1040339"></a>

## SGraphNodeComment::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 107 · prototype

```
UE_API FVector2f SGraphNodeComment::GetNodeMaximumSize2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039188)

<a id="sym-1040340"></a>

## SGraphNodeComment::GetCommentBodyColor

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 111 · prototype

```
UE_API FSlateColor SGraphNodeComment::GetCommentBodyColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039189)

Комментарий исходника

```
@return the color to tint the comment body
```

<a id="sym-1040341"></a>

## SGraphNodeComment::GetCommentTitleBarColor

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 114 · prototype

```
UE_API FSlateColor SGraphNodeComment::GetCommentTitleBarColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039190)

Комментарий исходника

```
@return the color to tint the title bar
```

<a id="sym-1040342"></a>

## SGraphNodeComment::GetCommentBubbleColor

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 117 · prototype

```
UE_API FSlateColor SGraphNodeComment::GetCommentBubbleColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039191)

Комментарий исходника

```
@return the color to tint the comment bubble
```

<a id="sym-1040343"></a>

## SGraphNodeComment::GetWrapAt

Source/Editor/GraphEditor/Public/SGraphNodeComment.h, строка 122 · prototype

```
UE_API float SGraphNodeComment::GetWrapAt() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039172)

Комментарий исходника

```
Returns the width to wrap the text of the comment at
```

<a id="sym-1040344"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNodeDefault.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1040345"></a>

## SGraphNodeDefault::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeDefault.h, строка 25 · function

```
SGraphNodeDefault::SLATE_BEGIN_ARGS(SGraphNodeDefault)
```

AST · строки 25–27

```
26 Инициализирует — : _GraphNodeObj( static_cast<UEdGraphNode*>(NULL) )
27 Пустое тело функции.
```

<a id="sym-1040346"></a>

## SGraphNodeDefault::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SGraphNodeDefault.h, строка 29 · prototype

```
SGraphNodeDefault::SLATE_ARGUMENT(UEdGraphNode *,GraphNodeObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1040347"></a>

## SGraphNodeDocumentation::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 28 · function

```
SGraphNodeDocumentation::SLATE_BEGIN_ARGS(SGraphNodeDocumentation)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1040348"></a>

## SGraphNodeDocumentation::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 29 · prototype

```
SGraphNodeDocumentation::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040349"></a>

## SGraphNodeDocumentation::Construct

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 36 · prototype

```
UE_API void SGraphNodeDocumentation::Construct(const FArguments & InArgs,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039197)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1040350"></a>

## SGraphNodeDocumentation::OnMouseWheel

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 37 · prototype

```
UE_API FReply SGraphNodeDocumentation::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039207)

<a id="sym-1040351"></a>

## SGraphNodeDocumentation::Tick

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 38 · prototype

```
UE_API void SGraphNodeDocumentation::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039211)

<a id="sym-1040352"></a>

## SGraphNodeDocumentation::GetNodeMinimumSize2f

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 42 · prototype

```
UE_API FVector2f SGraphNodeDocumentation::GetNodeMinimumSize2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039205)

Комментарий исходника

```
~ Begin SGraphNodeResizable Interface
```

<a id="sym-1040353"></a>

## SGraphNodeDocumentation::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 43 · prototype

```
UE_API FVector2f SGraphNodeDocumentation::GetNodeMaximumSize2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039206)

<a id="sym-1040354"></a>

## SGraphNodeDocumentation::GetTitleBarHeight

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 44 · prototype

```
UE_API float SGraphNodeDocumentation::GetTitleBarHeight() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039209)

<a id="sym-1040355"></a>

## SGraphNodeDocumentation::GetHitTestingBorder

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 45 · prototype

```
UE_API FSlateRect SGraphNodeDocumentation::GetHitTestingBorder() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039210)

<a id="sym-1040356"></a>

## SGraphNodeDocumentation::UpdateGraphNode

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 51 · prototype

```
UE_API void SGraphNodeDocumentation::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039198)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1040357"></a>

## SGraphNodeDocumentation::IsNameReadOnly

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 52 · function

```
bool SGraphNodeDocumentation::IsNameReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1040358"></a>

## SGraphNodeDocumentation::GetDocumentationTitle

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 56 · prototype

```
UE_API FText SGraphNodeDocumentation::GetDocumentationTitle() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039199)

Комментарий исходника

```
Retrieves the current documentation title based on the chosen excerpt
```

<a id="sym-1040359"></a>

## SGraphNodeDocumentation::CreateDocumentationPage

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 58 · prototype

```
UE_API TSharedPtr<SWidget> SGraphNodeDocumentation::CreateDocumentationPage()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039200)

Комментарий исходника

```
Create documentation page from link and excerpt
```

<a id="sym-1040360"></a>

## SGraphNodeDocumentation::GetContentWidth

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 60 · prototype

```
UE_API FOptionalSize SGraphNodeDocumentation::GetContentWidth() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039201)

Комментарий исходника

```
Returns the width the documentation content must adhere to, used as a delegate in child widgets
```

<a id="sym-1040361"></a>

## SGraphNodeDocumentation::GetContentHeight

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 62 · prototype

```
UE_API FOptionalSize SGraphNodeDocumentation::GetContentHeight() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039202)

Комментарий исходника

```
Returns the height the documentation content must adhere to, used as a delegate in child widgets
```

<a id="sym-1040362"></a>

## SGraphNodeDocumentation::GetDocumentationWrapWidth

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 64 · prototype

```
UE_API float SGraphNodeDocumentation::GetDocumentationWrapWidth() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039203)

Комментарий исходника

```
Returns the child widget text wrapat size, used as a delegate during creation of documentation page
```

<a id="sym-1040363"></a>

## SGraphNodeDocumentation::GetWidgetVisibility

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 66 · prototype

```
UE_API EVisibility SGraphNodeDocumentation::GetWidgetVisibility() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039208)

Комментарий исходника

```
Returns the current child widgets visibility for hit testing
```

<a id="sym-1040364"></a>

## SGraphNodeDocumentation::GetPageGradientStartColor

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 68 · prototype

```
UE_API FLinearColor SGraphNodeDocumentation::GetPageGradientStartColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039212)

Комментарий исходника

```
Color of the page gradient start
```

<a id="sym-1040365"></a>

## SGraphNodeDocumentation::GetPageGradientEndColor

Source/Editor/GraphEditor/Public/SGraphNodeDocumentation.h, строка 70 · prototype

```
UE_API FLinearColor SGraphNodeDocumentation::GetPageGradientEndColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039213)

Комментарий исходника

```
Color of the page gradient end
```

<a id="sym-1040366"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 25 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1040367"></a>

## SGraphNodeKnot::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 34 · function

```
SGraphNodeKnot::SLATE_BEGIN_ARGS(SGraphNodeKnot)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1040368"></a>

## SGraphNodeKnot::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 35 · prototype

```
SGraphNodeKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040369"></a>

## SGraphNodeKnot::UpdateGraphNode

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 40 · prototype

```
UE_API void SGraphNodeKnot::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039229)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1040370"></a>

## SGraphNodeKnot::GetShadowBrush

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 41 · prototype

```
UE_API const FSlateBrush * SGraphNodeKnot::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039230)

<a id="sym-1040371"></a>

## SGraphNodeKnot::CreatePinWidget

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 42 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039231)

<a id="sym-1040372"></a>

## SGraphNodeKnot::AddPin

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 43 · prototype

```
UE_API void SGraphNodeKnot::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039232)

<a id="sym-1040373"></a>

## SGraphNodeKnot::RequestRenameOnSpawn

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 44 · function

```
void SGraphNodeKnot::RequestRenameOnSpawn()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1040374"></a>

## SGraphNodeKnot::GetCommentOffset

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 49 · prototype

```
UE_API FVector2f SGraphNodeKnot::GetCommentOffset() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039233)

Комментарий исходника

```
Returns Offset to center comment on the node's only pin
```

<a id="sym-1040375"></a>

## SGraphNodeKnot::OnCommentBubbleToggled

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 53 · prototype

```
UE_API void SGraphNodeKnot::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039234)

Комментарий исходника

```
Toggles the hovered visibility state
```

<a id="sym-1040376"></a>

## SGraphNodeKnot::OnCommentTextCommitted

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 56 · prototype

```
UE_API void SGraphNodeKnot::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039235)

Комментарий исходника

```
If bHoveredCommentVisibility is true, hides the comment bubble after a change is committed
```

<a id="sym-1040377"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 72 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1040378"></a>

## SGraphPinKnot::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 78 · function

```
SGraphPinKnot::SLATE_BEGIN_ARGS(SGraphPinKnot)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1040379"></a>

## SGraphPinKnot::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 79 · prototype

```
SGraphPinKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040380"></a>

## SGraphPinKnot::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 84 · prototype

```
UE_API void SGraphPinKnot::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039223)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040381"></a>

## SGraphPinKnot::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 89 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinKnot::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039225)

Комментарий исходника

```
Begin SGraphPin interface
```

<a id="sym-1040382"></a>

## SGraphPinKnot::SpawnPinDragEvent

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 90 · prototype

```
UE_API TSharedRef<FDragDropOperation> SGraphPinKnot::SpawnPinDragEvent(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphPin>> & InStartingPins)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039226)

<a id="sym-1040383"></a>

## SGraphPinKnot::OnPinMouseDown

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 91 · prototype

```
UE_API FReply SGraphPinKnot::OnPinMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039227)

<a id="sym-1040384"></a>

## SGraphPinKnot::GetPinColor

Source/Editor/GraphEditor/Public/SGraphNodeKnot.h, строка 92 · prototype

```
UE_API FSlateColor SGraphPinKnot::GetPinColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039224)

<a id="sym-1040385"></a>

## SGraphNodePromotableOperator::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphNodePromotableOperator.h, строка 24 · function

```
SGraphNodePromotableOperator::SLATE_BEGIN_ARGS(SGraphNodePromotableOperator)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1040386"></a>

## SGraphNodePromotableOperator::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphNodePromotableOperator.h, строка 25 · prototype

```
SGraphNodePromotableOperator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040387"></a>

## SGraphNodePromotableOperator::CreatePinWidgets

Source/Editor/GraphEditor/Public/SGraphNodePromotableOperator.h, строка 30 · prototype

```
void SGraphNodePromotableOperator::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039237)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1040388"></a>

## SGraphNodePromotableOperator::LoadCachedIcons

Source/Editor/GraphEditor/Public/SGraphNodePromotableOperator.h, строка 35 · prototype

```
void SGraphNodePromotableOperator::LoadCachedIcons()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039238)

<a id="sym-1040389"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 23 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1040390"></a>

## SGraphNodeResizable::OnMouseMove

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 49 · prototype

```
UE_API FReply SGraphNodeResizable::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039245)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1040391"></a>

## SGraphNodeResizable::OnMouseEnter

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 50 · prototype

```
UE_API void SGraphNodeResizable::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039240)

<a id="sym-1040392"></a>

## SGraphNodeResizable::OnMouseLeave

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 51 · prototype

```
UE_API void SGraphNodeResizable::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039241)

<a id="sym-1040393"></a>

## SGraphNodeResizable::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 52 · prototype

```
UE_API FReply SGraphNodeResizable::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039243)

<a id="sym-1040394"></a>

## SGraphNodeResizable::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 53 · prototype

```
UE_API FReply SGraphNodeResizable::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039244)

<a id="sym-1040395"></a>

## SGraphNodeResizable::OnCursorQuery

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 54 · prototype

```
UE_API FCursorReply SGraphNodeResizable::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039242)

<a id="sym-1040396"></a>

## SGraphNodeResizable::FindMouseZone

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 61 · prototype

```
UE_API SGraphNodeResizable::EResizableWindowZone SGraphNodeResizable::FindMouseZone(const FVector2D & LocalMouseCoordinates) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039249)

Комментарий исходника

```
Find the current window zone the mouse is in
```

<a id="sym-1040397"></a>

## SGraphNodeResizable::FindMouseZone

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 62 · prototype

```
UE_API SGraphNodeResizable::EResizableWindowZone SGraphNodeResizable::FindMouseZone(const FVector2f & LocalMouseCoordinates) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039248)

<a id="sym-1040398"></a>

## SGraphNodeResizable::InSelectionArea

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 65 · function

```
bool SGraphNodeResizable::InSelectionArea() const
```

Возвращает результат InSelectionArea с аргументами MouseZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает InSelectionArea(MouseZone)
```

<a id="sym-1040399"></a>

## SGraphNodeResizable::InSelectionArea

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 68 · prototype

```
UE_API bool SGraphNodeResizable::InSelectionArea(EResizableWindowZone InZone) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039239)

Комментарий исходника

```
@return true if the passed zone is a selection area
```

<a id="sym-1040400"></a>

## SGraphNodeResizable::InitNodeAnchorPoint

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 71 · prototype

```
UE_API void SGraphNodeResizable::InitNodeAnchorPoint()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039246)

Комментарий исходника

```
Function to store anchor point before resizing the node. The node will be anchored to this point when resizing happens
```

<a id="sym-1040401"></a>

## SGraphNodeResizable::GetCorrectedNodePosition

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 74 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SGraphNodeResizable::GetCorrectedNodePosition() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039247)

Комментарий исходника

```
Function to fetch the corrected node position based on anchor point
```

<a id="sym-1040402"></a>

## SGraphNodeResizable::GetTitleBarHeight

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 77 · prototype

```
UE_API float SGraphNodeResizable::GetTitleBarHeight() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039250)

Комментарий исходника

```
Get the current titlebar size
```

<a id="sym-1040403"></a>

## SGraphNodeResizable::GetNodeMinimumSize

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 81 · prototype

```
UE_API FVector2D SGraphNodeResizable::GetNodeMinimumSize() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039251)

Комментарий исходника

```
Return smallest desired node size
```

<a id="sym-1040404"></a>

## SGraphNodeResizable::GetNodeMinimumSize2f

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 82 · prototype

```
UE_API FVector2f SGraphNodeResizable::GetNodeMinimumSize2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039252)

<a id="sym-1040405"></a>

## SGraphNodeResizable::GetNodeMaximumSize

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 86 · prototype

```
UE_API FVector2D SGraphNodeResizable::GetNodeMaximumSize() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039253)

Комментарий исходника

```
Return largest desired node size
```

<a id="sym-1040406"></a>

## SGraphNodeResizable::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 87 · prototype

```
UE_API FVector2f SGraphNodeResizable::GetNodeMaximumSize2f() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039254)

<a id="sym-1040407"></a>

## SGraphNodeResizable::GetHitTestingBorder

Source/Editor/GraphEditor/Public/SGraphNodeResizable.h, строка 90 · prototype

```
UE_API FSlateRect SGraphNodeResizable::GetHitTestingBorder() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039255)

Комментарий исходника

```
** Return slate rect border for hit testing */
```

<a id="sym-1040408"></a>

## SGraphPaletteItem::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 47 · function

```
SGraphPaletteItem::SLATE_BEGIN_ARGS(SGraphPaletteItem)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1040409"></a>

## SGraphPaletteItem::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 48 · prototype

```
SGraphPaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040410"></a>

## SGraphPaletteItem::OnDrop

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 53 · prototype

```
UE_API FReply SGraphPaletteItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039257)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040411"></a>

## SGraphPaletteItem::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 54 · prototype

```
UE_API void SGraphPaletteItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039258)

<a id="sym-1040412"></a>

## SGraphPaletteItem::OnDragLeave

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 55 · prototype

```
UE_API void SGraphPaletteItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039259)

<a id="sym-1040413"></a>

## SGraphPaletteItem::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 56 · prototype

```
UE_API FReply SGraphPaletteItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039260)

<a id="sym-1040414"></a>

## SGraphPaletteItem::CreateIconWidget

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 61 · prototype

```
UE_API TSharedRef<SWidget> SGraphPaletteItem::CreateIconWidget(const FText & IconToolTip,const FSlateBrush * IconBrush,const FSlateColor & IconColor,const FString & DocLink,const FString & DocExcerpt,const FSlateBrush * SecondaryIconBrush,const FSlateColor & SecondaryColor)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039262)

Комментарий исходника

```
Creates an icon type widget, including big tooltip link
```

<a id="sym-1040415"></a>

## SGraphPaletteItem::CreateIconWidget

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 63 · prototype

```
UE_API TSharedRef<SWidget> SGraphPaletteItem::CreateIconWidget(const FText & IconToolTip,const FSlateBrush * IconBrush,const FSlateColor & IconColor)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039261)

Комментарий исходника

```
Create an icon type widget
```

<a id="sym-1040416"></a>

## SGraphPaletteItem::CreateTextSlotWidget

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 66 · function

```
TSharedRef<SWidget> SGraphPaletteItem::CreateTextSlotWidget(const FSlateFontInfo & NameFont,FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

Возвращает результат CreateTextSlotWidget с аргументами InCreateData, bIsReadOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает CreateTextSlotWidget(InCreateData, bIsReadOnly)
```

<a id="sym-1040417"></a>

## SGraphPaletteItem::CreateTextSlotWidget

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 72 · prototype

```
UE_API TSharedRef<SWidget> SGraphPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039263)

Комментарий исходника

```
Create the text widget
```

<a id="sym-1040418"></a>

## SGraphPaletteItem::OnNameTextVerifyChanged

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 75 · prototype

```
UE_API bool SGraphPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039264)

Комментарий исходника

```
Callback when rename text is being verified on text changed
```

<a id="sym-1040419"></a>

## SGraphPaletteItem::OnNameTextCommitted

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 78 · prototype

```
UE_API void SGraphPaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039265)

Комментарий исходника

```
Callback when rename text is committed
```

<a id="sym-1040420"></a>

## SGraphPaletteItem::GetDisplayText

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 81 · prototype

```
UE_API FText SGraphPaletteItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039266)

Комментарий исходника

```
Callback to get the display text
```

<a id="sym-1040421"></a>

## SGraphPaletteItem::GetItemTooltip

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 84 · prototype

```
UE_API FText SGraphPaletteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039267)

Комментарий исходника

```
Callback to get the tooltip
```

<a id="sym-1040422"></a>

## SGraphPalette::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 92 · function

```
SGraphPalette::SLATE_BEGIN_ARGS(SGraphPalette)
```

Выполняет присваивание _AutoExpandActionMenu из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в _AutoExpandActionMenu значение false
```

<a id="sym-1040423"></a>

## SGraphPalette::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 96 · prototype

```
SGraphPalette::SLATE_ARGUMENT(bool,AutoExpandActionMenu)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1040424"></a>

## SGraphPalette::~SGraphPalette

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 100 · prototype

```
SGraphPalette::~SGraphPalette()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1040425"></a>

## SGraphPalette::OnCreateWidgetForAction

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 103 · prototype

```
UE_API TSharedRef<SWidget> SGraphPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039269)

<a id="sym-1040426"></a>

## SGraphPalette::OnActionDragged

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 105 · prototype

```
UE_API FReply SGraphPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039270)

<a id="sym-1040427"></a>

## SGraphPalette::RefreshActionsList

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 107 · prototype

```
UE_API void SGraphPalette::RefreshActionsList(bool bPreserveExpansion)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039271)

<a id="sym-1040428"></a>

## SGraphPalette::CollectAllActions

Source/Editor/GraphEditor/Public/SGraphPalette.h, строка 110 · prototype

```
void SGraphPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040429"></a>

## FConnectionSlice::FConnectionSlice

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 86 · function

```
FConnectionSlice::FConnectionSlice(const FVector2f StartPosition)
```

AST · строки 86–87

```
87 Инициализирует — : Line(StartPosition)
87 Пустое тело функции.
```

<a id="sym-1040430"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 94 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1040431"></a>

## SGraphPanel::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 101 · function

```
SGraphPanel::DECLARE_DELEGATE_RetVal_OneParam(FActionMenuContent,FOnGetContextMenuFor,const FGraphContextMenuArguments &)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 101–120

```
119 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1040432"></a>

## SGraphPanel::SLATE_EVENT

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 122 · function

```
SGraphPanel::SLATE_EVENT(FOnGetContextMenuFor,OnGetContextMenuFor)
```

Границы Ctags · строки 122–139

```
130 Если (LegacyDelegate.IsBound())
132   Возвращает SGraphEditor::FOnDropActors::CreateLambda([LegacyDelegate](const TArray< TWeakObjectPtr<AActor> >& Actors, UEdGraph* InGraph, const FVector2f& InDropLocation) { LegacyDelegate.Execute(Actors, InGraph, FVector2D(InDropLocation)); })
138 Возвращает SGraphEditor::FOnDropActors()
```

<a id="sym-1040433"></a>

## SGraphPanel::SLATE_EVENT::__anon761284dc0102

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 133 · function

```
SGraphPanel::SLATE_EVENT::__anon761284dc0102(const TArray< TWeakObjectPtr<AActor> >& Actors, UEdGraph* InGraph, const FVector2f& InDropLocation)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [LegacyDelegate]
134 Вызывает LegacyDelegate.Execute(Actors, InGraph, FVector2D(InDropLocation))
```

<a id="sym-1040434"></a>

## SGraphPanel::ConvertOnDropStreamingLevelDelegate

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 143 · function

```
SGraphPanel::ConvertOnDropStreamingLevelDelegate(const SGraphEditor::FOnDropStreamingLevel & LegacyDelegate)
```

AST · строки 143–154

```
145 Если (LegacyDelegate.IsBound())
147   Возвращает SGraphEditor::FOnDropStreamingLevels::CreateLambda([LegacyDelegate](const TArray< TWeakObjectPtr<ULevelStreaming> >& Levels, UEdGraph* InGraph, const FVector2f& InDropLocation) { LegacyDelegate.Execute(Levels, InGraph, FVector2D(InDropLocation)); })
153 Возвращает SGraphEditor::FOnDropStreamingLevels()
```

<a id="sym-1040435"></a>

## SGraphPanel::ConvertOnDropStreamingLevelDelegate::__anon761284dc0202

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 148 · function

```
SGraphPanel::ConvertOnDropStreamingLevelDelegate::__anon761284dc0202(const TArray< TWeakObjectPtr<ULevelStreaming> >& Levels, UEdGraph* InGraph, const FVector2f& InDropLocation)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [LegacyDelegate]
149 Вызывает LegacyDelegate.Execute(Levels, InGraph, FVector2D(InDropLocation))
```

<a id="sym-1040436"></a>

## SGraphPanel::SLATE_EVENT

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 160 · function

```
SGraphPanel::SLATE_EVENT(SGraphEditor::FOnDropStreamingLevels,OnDropStreamingLevels)
```

Границы Ctags · строки 160–187

```
178 Если (LegacyDelegate.IsBound())
180   Возвращает SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateLambda([LegacyDelegate](FInputChord InInputChord, const FVector2f& InLocation) { return LegacyDelegate.Execute(InInputChord, FVector2D(InLocation)); })
186 Возвращает SGraphEditor::FOnSpawnNodeByShortcutAtLocation()
```

<a id="sym-1040437"></a>

## SGraphPanel::SLATE_EVENT::__anon761284dc0302

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 181 · function

```
SGraphPanel::SLATE_EVENT::__anon761284dc0302(FInputChord InInputChord, const FVector2f& InLocation)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [LegacyDelegate]
182 Возвращает LegacyDelegate.Execute(InInputChord, FVector2D(InLocation))
```

<a id="sym-1040438"></a>

## SGraphPanel::SLATE_EVENT

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 192 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS SLATE_EVENT_DEPRECATED (5.6,"Use SGraphEditor::FOnSpawnNodeByShortcutAtLocation.",PRAGMA_DISABLE_DEPRECATION_WARNINGS SGraphEditor::FOnSpawnNodeByShortcut PRAGMA_ENABLE_DEPRECATION_WARNINGS,OnSpawnNodeByShortcut,OnSpawnNodeByShortcutAtLocation,ConvertOnSpawnNodeByShortcutDelegate) SGraphPanel::SLATE_EVENT(SGraphEditor::FOnSpawnNodeByShortcutAtLocation,OnSpawnNodeByShortcutAtLocation)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1040439"></a>

## SGraphPanel::Construct

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 210 · prototype

```
UE_API void SGraphPanel::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct a widget

@param InArgs    The declaration describing how the widgets should be constructed.
```

<a id="sym-1040440"></a>

## SGraphPanel::~SGraphPanel

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 213 · prototype

```
UE_API SGraphPanel::~SGraphPanel()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039276)

Комментарий исходника

```
Destructor
```

<a id="sym-1040441"></a>

## SGraphPanel::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 216 · prototype

```
UE_API FReply SGraphPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039285)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040442"></a>

## SGraphPanel::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 217 · prototype

```
UE_API FReply SGraphPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039287)

<a id="sym-1040443"></a>

## SGraphPanel::OnMouseButtonDoubleClick

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 218 · prototype

```
UE_API FReply SGraphPanel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039288)

<a id="sym-1040444"></a>

## SGraphPanel::OnMouseMove

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 219 · prototype

```
UE_API FReply SGraphPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039296)

<a id="sym-1040445"></a>

## SGraphPanel::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 220 · prototype

```
UE_API void SGraphPanel::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039297)

<a id="sym-1040446"></a>

## SGraphPanel::OnDragLeave

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 221 · prototype

```
UE_API void SGraphPanel::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039298)

<a id="sym-1040447"></a>

## SGraphPanel::OnDragOver

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 222 · prototype

```
UE_API FReply SGraphPanel::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039299)

<a id="sym-1040448"></a>

## SGraphPanel::OnDrop

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 223 · prototype

```
UE_API FReply SGraphPanel::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039300)

<a id="sym-1040449"></a>

## SGraphPanel::OnPaint

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 224 · prototype

```
UE_API int32 SGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039277)

<a id="sym-1040450"></a>

## SGraphPanel::OnKeyDown

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 225 · prototype

```
UE_API FReply SGraphPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039283)

<a id="sym-1040451"></a>

## SGraphPanel::SupportsKeyboardFocus

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 226 · prototype

```
UE_API bool SGraphPanel::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039279)

<a id="sym-1040452"></a>

## SGraphPanel::OnArrangeChildren

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 227 · prototype

```
UE_API void SGraphPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039280)

<a id="sym-1040453"></a>

## SGraphPanel::CustomPrepass

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 228 · prototype

```
UE_API bool SGraphPanel::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039281)

<a id="sym-1040454"></a>

## SGraphPanel::OnSummonContextMenu

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 232 · prototype

```
UE_API TSharedPtr<SWidget> SGraphPanel::OnSummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039294)

Комментарий исходника

```
SNodePanel interface
```

<a id="sym-1040455"></a>

## SGraphPanel::OnHandleLeftMouseRelease

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 233 · prototype

```
UE_API bool SGraphPanel::OnHandleLeftMouseRelease(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039295)

<a id="sym-1040456"></a>

## SGraphPanel::AddGraphNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 234 · prototype

```
UE_API void SGraphPanel::AddGraphNode(const TSharedRef<SNode> & NodeToAdd)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2347](symbols-1040.md#sym-1039339)

<a id="sym-1040457"></a>

## SGraphPanel::RemoveAllNodes

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 235 · prototype

```
UE_API void SGraphPanel::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039319)

<a id="sym-1040458"></a>

## SGraphPanel::AddReferencedObjects

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 239 · prototype

```
UE_API void SGraphPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039359)

Комментарий исходника

```
FGCObject interface.
```

<a id="sym-1040459"></a>

## SGraphPanel::GetReferencerName

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 240 · prototype

```
UE_API FString SGraphPanel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039360)

<a id="sym-1040460"></a>

## SGraphPanel::ArrangeChildrenForContextMenuSummon

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 243 · prototype

```
UE_API void SGraphPanel::ArrangeChildrenForContextMenuSummon(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039293)

<a id="sym-1040461"></a>

## SGraphPanel::SummonContextMenu

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 244 · prototype

```
UE_API TSharedPtr<SWidget> SGraphPanel::SummonContextMenu(const UE::Slate::FDeprecateVector2DParameter & WhereToSummon,const UE::Slate::FDeprecateVector2DParameter & WhereToAddNode,UEdGraphNode * ForNode,UEdGraphPin * ForPin,const TArray<UEdGraphPin * > & DragFromPins)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039320)

<a id="sym-1040462"></a>

## SGraphPanel::SummonCreateNodeMenuFromUICommand

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 245 · prototype

```
UE_API void SGraphPanel::SummonCreateNodeMenuFromUICommand(uint32 NumNodesAdded)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039322)

<a id="sym-1040463"></a>

## SGraphPanel::DismissContextMenu

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 246 · prototype

```
UE_API void SGraphPanel::DismissContextMenu()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039323)

<a id="sym-1040464"></a>

## SGraphPanel::OnBeginMakingConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 248 · prototype

```
UE_API void SGraphPanel::OnBeginMakingConnection(UEdGraphPin * InOriginatingPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039311)

<a id="sym-1040465"></a>

## SGraphPanel::OnBeginMakingConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 249 · prototype

```
UE_API void SGraphPanel::OnBeginMakingConnection(FGraphPinHandle PinHandle)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039312)

<a id="sym-1040466"></a>

## SGraphPanel::OnStopMakingConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 250 · prototype

```
UE_API void SGraphPanel::OnStopMakingConnection(bool bForceStop=false)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039313)

<a id="sym-1040467"></a>

## SGraphPanel::PreservePinPreviewUntilForced

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 251 · prototype

```
UE_API void SGraphPanel::PreservePinPreviewUntilForced()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039317)

<a id="sym-1040468"></a>

## SGraphPanel::OnBeginRelinkConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 254 · prototype

```
UE_API void SGraphPanel::OnBeginRelinkConnection(const FGraphPinHandle & InSourcePinHandle,const FGraphPinHandle & InTargetPinHandle)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039314)

Комментарий исходника

```
Indicate that the connection from the given start to the given end pins is being relinked. A preview connection is being drawn for the relinked connection.
```

<a id="sym-1040469"></a>

## SGraphPanel::OnEndRelinkConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 257 · prototype

```
UE_API void SGraphPanel::OnEndRelinkConnection(bool bForceStop=false)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039315)

Комментарий исходника

```
The relink connection operation either got cancelled or has successfully been executed. Preview connection won't be drawn anymore.
```

<a id="sym-1040470"></a>

## SGraphPanel::IsRelinkingConnection

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 260 · prototype

```
UE_API bool SGraphPanel::IsRelinkingConnection() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039316)

Комментарий исходника

```
True in case a connection is currently being relinked, false if not.
```

<a id="sym-1040471"></a>

## SGraphPanel::Update

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 263 · prototype

```
UE_API void SGraphPanel::Update()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039344)

Комментарий исходника

```
Update this GraphPanel to match the data that it is observing. Expected to be called during ticking.
```

<a id="sym-1040472"></a>

## SGraphPanel::PurgeVisualRepresentation

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 266 · prototype

```
UE_API void SGraphPanel::PurgeVisualRepresentation()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039345)

Комментарий исходника

```
Purges the existing visual representation (typically followed by an Update call in the next tick)
```

<a id="sym-1040473"></a>

## SGraphPanel::IsNodeTitleVisible

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 269 · prototype

```
UE_API bool SGraphPanel::IsNodeTitleVisible(const class UEdGraphNode * Node,bool bRequestRename)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039346)

Комментарий исходника

```
Use to determine if a comment title is currently visible
```

<a id="sym-1040474"></a>

## SGraphPanel::IsRectVisible

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 272 · prototype

```
UE_API bool SGraphPanel::IsRectVisible(const UE::Slate::FDeprecateVector2DParameter & TopLeft,const UE::Slate::FDeprecateVector2DParameter & BottomRight)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039347)

Комментарий исходника

```
Use to determine if a rectangle is currently visible
```

<a id="sym-1040475"></a>

## SGraphPanel::JumpToRect

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 275 · prototype

```
UE_API bool SGraphPanel::JumpToRect(const UE::Slate::FDeprecateVector2DParameter & BottomLeft,const UE::Slate::FDeprecateVector2DParameter & TopRight)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039348)

Комментарий исходника

```
Focuses the view on rectangle, zooming if neccesary
```

<a id="sym-1040476"></a>

## SGraphPanel::JumpToNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 277 · prototype

```
UE_API void SGraphPanel::JumpToNode(const class UEdGraphNode * JumpToMe,bool bRequestRename,bool bSelectNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039349)

<a id="sym-1040477"></a>

## SGraphPanel::JumpToPin

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 279 · prototype

```
UE_API void SGraphPanel::JumpToPin(const class UEdGraphPin * JumptToMe)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039350)

<a id="sym-1040478"></a>

## SGraphPanel::GetAllPins

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 281 · prototype

```
UE_API void SGraphPanel::GetAllPins(TSet<TSharedRef<SWidget>> & AllPins)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039290)

<a id="sym-1040479"></a>

## SGraphPanel::AddPinToHoverSet

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 283 · prototype

```
UE_API void SGraphPanel::AddPinToHoverSet(UEdGraphPin * HoveredPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039291)

<a id="sym-1040480"></a>

## SGraphPanel::RemovePinFromHoverSet

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 284 · prototype

```
UE_API void SGraphPanel::RemovePinFromHoverSet(UEdGraphPin * UnhoveredPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039292)

<a id="sym-1040481"></a>

## SGraphPanel::GetPinVisibility

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 286 · function

```
SGraphEditor::EPinVisibility SGraphPanel::GetPinVisibility() const
```

AST · строки 286–286

```
286 Возвращает PinVisibility
```

<a id="sym-1040482"></a>

## SGraphPanel::SetPinVisibility

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 287 · function

```
void SGraphPanel::SetPinVisibility(SGraphEditor::EPinVisibility InVisibility)
```

Выполняет присваивание PinVisibility из InVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в PinVisibility значение InVisibility
```

<a id="sym-1040483"></a>

## SGraphPanel::GetGraphObj

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 289 · function

```
UEdGraph * SGraphPanel::GetGraphObj() const
```

AST · строки 289–289

```
289 Возвращает GraphObj
```

<a id="sym-1040484"></a>

## SGraphPanel::AttachGraphEvents

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 292 · prototype

```
UE_API void SGraphPanel::AttachGraphEvents(TSharedPtr<SGraphNode> CreatedSubNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039324)

Комментарий исходника

```
helper to attach graph events to sub node, which won't be placed directly on the graph
```

<a id="sym-1040485"></a>

## SGraphPanel::IsGraphEditable

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 295 · function

```
bool SGraphPanel::IsGraphEditable() const
```

Возвращает результат GetIsEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает GetIsEditable()
```

<a id="sym-1040486"></a>

## SGraphPanel::GetBoundsForNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 299 · prototype

```
UE_API bool SGraphPanel::GetBoundsForNode(const UObject * InNode,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039325)

Комментарий исходника

```
Attempt to retrieve the bounds for the specified node
```

<a id="sym-1040487"></a>

## SGraphPanel::GetBoundsForNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 300 · prototype

```
UE_API bool SGraphPanel::GetBoundsForNode(const UObject * InNode,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039326)

<a id="sym-1040488"></a>

## SGraphPanel::StraightenConnections

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 303 · prototype

```
UE_API void SGraphPanel::StraightenConnections()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039334)

Комментарий исходника

```
Straighten all connections between the selected nodes
```

<a id="sym-1040489"></a>

## SGraphPanel::StraightenConnections

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 306 · prototype

```
UE_API void SGraphPanel::StraightenConnections(UEdGraphPin * SourcePin,UEdGraphPin * PinToAlign=nullptr)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039335)

Комментарий исходника

```
Straighten any connections attached to the specified pin, optionally limiting to the specified pin to align
```

<a id="sym-1040490"></a>

## SGraphPanel::RefreshNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 309 · prototype

```
UE_API void SGraphPanel::RefreshNode(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039337)

Комментарий исходника

```
Refresh the visual state of a single node
```

<a id="sym-1040491"></a>

## SGraphPanel::InvalidatePerTick

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 312 · prototype

```
UE_API EActiveTimerReturnType SGraphPanel::InvalidatePerTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039361)

Комментарий исходника

```
When the graph panel needs to be dynamically refreshing for animations, this function is registered to tick and invalidate the UI.
```

<a id="sym-1040492"></a>

## SGraphPanel::SetNodeFactory

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 315 · prototype

```
UE_API void SGraphPanel::SetNodeFactory(const TSharedRef<class FGraphNodeFactory> & NewNodeFactory)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039362)

Комментарий исходника

```
Sets the current widget factory.
```

<a id="sym-1040493"></a>

## SGraphPanel::IsSnappingEnabled

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 317 · prototype

```
bool SGraphPanel::IsSnappingEnabled()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039363)

<a id="sym-1040494"></a>

## SGraphPanel::NotifyGraphChanged

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 320 · prototype

```
UE_API void SGraphPanel::NotifyGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039358)

<a id="sym-1040495"></a>

## SGraphPanel::GetChild

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 322 · prototype

```
UE_API const TSharedRef<SGraphNode> SGraphPanel::GetChild(int32 ChildIndex)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039338)

<a id="sym-1040496"></a>

## SGraphPanel::AddNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 333 · prototype

```
UE_API void SGraphPanel::AddNode(class UEdGraphNode * Node,AddNodeBehavior Behavior)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039339)

Комментарий исходника

```
Helper method to add a new node to the panel
```

<a id="sym-1040497"></a>

## SGraphPanel::RemoveNode

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 336 · prototype

```
UE_API void SGraphPanel::RemoveNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039340)

Комментарий исходника

```
Helper method to remove a node from the panel
```

<a id="sym-1040498"></a>

## SGraphPanel::RemoveAllNodesWithInvalidPointers

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 339 · prototype

```
UE_API void SGraphPanel::RemoveAllNodesWithInvalidPointers()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039341)

Комментарий исходника

```
Helper method to remove all nodes from the panel holding garbage / invalid pointers
```

<a id="sym-1040499"></a>

## SGraphPanel::OnSelectionChanged

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 342 · prototype

```
UE_API void SGraphPanel::OnSelectionChanged(const TSet<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039342)

Комментарий исходника

```
Called when the graph selection changed
```

<a id="sym-1040500"></a>

## SGraphPanel::GetNodeWidgetFromGuid

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 349 · prototype

```
UE_API TSharedPtr<SGraphNode> SGraphPanel::GetNodeWidgetFromGuid(FGuid Guid) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039343)

Комментарий исходника

```
Get a graph node widget from the specified GUID, if it applies to any nodes in this graph
```

<a id="sym-1040501"></a>

## SGraphPanel::GetSelectedGraphNodes

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 352 · prototype

```
UE_API TArray<UEdGraphNode * > SGraphPanel::GetSelectedGraphNodes() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039286)

Комментарий исходника

```
Get a list of selected editor graph nodes from the selection manager.
```

<a id="sym-1040502"></a>

## SGraphPanel::GetPreviousFrameSplineOverlap

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 354 · function

```
const FGraphSplineOverlapResult & SGraphPanel::GetPreviousFrameSplineOverlap() const
```

Границы Ctags · строки 354–354

```
354 Возвращает PreviousFrameSplineOverlap
```

<a id="sym-1040503"></a>

## SGraphPanel::SetShowGraphStateOverlay

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 357 · function

```
void SGraphPanel::SetShowGraphStateOverlay(TAttribute<bool> InShowGraphStateOverlayAttribute)
```

AST · строки 357–357

```
357 Вызывает ShowGraphStateOverlayAttribute.Assign(*this, MoveTemp(InShowGraphStateOverlayAttribute))
```

<a id="sym-1040504"></a>

## SGraphPanel::GetShowGraphStateOverlay

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 358 · function

```
bool SGraphPanel::GetShowGraphStateOverlay() const
```

Возвращает результат ShowGraphStateOverlayAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает ShowGraphStateOverlayAttribute.Get()
```

<a id="sym-1040505"></a>

## SGraphPanel::GetShowGraphStateOverlayAttribute

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 359 · function

```
TSlateAttributeRef<bool> SGraphPanel::GetShowGraphStateOverlayAttribute() const
```

AST · строки 359–359

```
359 Возвращает TSlateAttributeRef<bool>{SharedThis(this), ShowGraphStateOverlayAttribute}
```

<a id="sym-1040506"></a>

## SGraphPanel::SetShouldDrawBackground

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 361 · function

```
void SGraphPanel::SetShouldDrawBackground(TAttribute<bool> InShouldDrawBackgroundAttribute)
```

AST · строки 361–361

```
361 Вызывает ShouldDrawBackgroundAttribute.Assign(*this, MoveTemp(InShouldDrawBackgroundAttribute))
```

<a id="sym-1040507"></a>

## SGraphPanel::GetShouldDrawBackground

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 362 · function

```
bool SGraphPanel::GetShouldDrawBackground() const
```

Возвращает результат ShouldDrawBackgroundAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает ShouldDrawBackgroundAttribute.Get()
```

<a id="sym-1040508"></a>

## SGraphPanel::GetShouldDrawBackgroundAttribute

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 363 · function

```
TSlateAttributeRef<bool> SGraphPanel::GetShouldDrawBackgroundAttribute() const
```

AST · строки 363–363

```
363 Возвращает TSlateAttributeRef<bool>{SharedThis(this), ShouldDrawBackgroundAttribute}
```

<a id="sym-1040509"></a>

## SGraphPanel::SetShouldDrawSurroundingShadow

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 365 · function

```
void SGraphPanel::SetShouldDrawSurroundingShadow(TAttribute<bool> InShouldDrawSurroundingShadowAttribute)
```

AST · строки 365–365

```
365 Вызывает ShouldDrawSurroundingShadowAttribute.Assign(*this, MoveTemp(InShouldDrawSurroundingShadowAttribute))
```

<a id="sym-1040510"></a>

## SGraphPanel::GetShouldDrawSurroundingShadow

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 366 · function

```
bool SGraphPanel::GetShouldDrawSurroundingShadow() const
```

Возвращает результат ShouldDrawSurroundingShadowAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает ShouldDrawSurroundingShadowAttribute.Get()
```

<a id="sym-1040511"></a>

## SGraphPanel::GetShouldDrawSurroundingShadowAttribute

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 367 · function

```
TSlateAttributeRef<bool> SGraphPanel::GetShouldDrawSurroundingShadowAttribute() const
```

AST · строки 367–367

```
367 Возвращает TSlateAttributeRef<bool>{SharedThis(this), ShouldDrawSurroundingShadowAttribute}
```

<a id="sym-1040512"></a>

## SGraphPanel::SetDisplayAsReadOnly

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 369 · function

```
void SGraphPanel::SetDisplayAsReadOnly(TAttribute<bool> InDisplayAsReadOnlyAttribute)
```

AST · строки 369–369

```
369 Вызывает DisplayAsReadOnlyAttribute.Assign(*this, MoveTemp(InDisplayAsReadOnlyAttribute))
```

<a id="sym-1040513"></a>

## SGraphPanel::GetDisplayAsReadOnly

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 370 · function

```
bool SGraphPanel::GetDisplayAsReadOnly() const
```

Возвращает результат DisplayAsReadOnlyAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает DisplayAsReadOnlyAttribute.Get()
```

<a id="sym-1040514"></a>

## SGraphPanel::GetDisplayAsReadOnlyAttribute

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 371 · function

```
TSlateAttributeRef<bool> SGraphPanel::GetDisplayAsReadOnlyAttribute() const
```

AST · строки 371–371

```
371 Возвращает TSlateAttributeRef<bool>{SharedThis(this), DisplayAsReadOnlyAttribute}
```

<a id="sym-1040515"></a>

## SGraphPanel::OnBeginPIE

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 507 · prototype

```
UE_API void SGraphPanel::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039351)

Комментарий исходника

```
Called when PIE begins
```

<a id="sym-1040516"></a>

## SGraphPanel::OnEndPIE

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 510 · prototype

```
UE_API void SGraphPanel::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039352)

Комментарий исходника

```
Called when PIE ends
```

<a id="sym-1040517"></a>

## SGraphPanel::OnGraphChanged

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 513 · prototype

```
UE_API void SGraphPanel::OnGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039353)

Комментарий исходника

```
Called when watched graph changes
```

<a id="sym-1040518"></a>

## SGraphPanel::UpdateSelectedNodesPositions

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 516 · prototype

```
UE_API void SGraphPanel::UpdateSelectedNodesPositions(const FVector2f & PositionIncrement)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039282)

Комментарий исходника

```
Update all selected nodes position by provided vector2d
```

<a id="sym-1040519"></a>

## SGraphPanel::OnSplineHoverStateChanged

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 519 · prototype

```
UE_API bool SGraphPanel::OnSplineHoverStateChanged(const FGraphSplineOverlapResult & NewSplineHoverState)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039278)

Комментарий исходника

```
Handle updating the spline hover state
```

<a id="sym-1040520"></a>

## SGraphPanel::GetBestPinFromHoveredSpline

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 522 · prototype

```
UE_API class SGraphPin * SGraphPanel::GetBestPinFromHoveredSpline() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039289)

Комментарий исходника

```
Returns the pin that we're considering as hovered if we are hovering over a spline; may be null
```

<a id="sym-1040521"></a>

## SGraphPanel::GetGraphNodeUnderMouse

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 525 · prototype

```
UE_API TSharedPtr<SGraphNode> SGraphPanel::GetGraphNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039301)

Комментарий исходника

```
Returns the top most graph node under the mouse pointer. Returns nullptr if no node found
```

<a id="sym-1040522"></a>

## SGraphPanel::GetPinUnderMouse

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 528 · prototype

```
UE_API UEdGraphPin * SGraphPanel::GetPinUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<SGraphNode> GraphNode) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039302)

Комментарий исходника

```
Returns a pin that is under the mouse, given a specified node. Returns nullptr if no valid node is given or no pin found
```

<a id="sym-1040523"></a>

## SGraphPanel::AdjustNewlySpawnedNodePositions

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 531 · prototype

```
UE_API void SGraphPanel::AdjustNewlySpawnedNodePositions(TArrayView<UEdGraphNode * const> SpawnedNodes,TArrayView<UEdGraphPin * > DraggedFromPins,FVector2f SpawnGraphPosition)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039303)

Комментарий исходника

```
If the spawned nodes were auto-wired from any of the dragged pins, then this will try to make the newly connected pin end up at SpawnGraphPosition
```

<a id="sym-1040524"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 534 · prototype

```
UE_API void SGraphPanel::MoveNodesToAnchorPinAtGraphPosition(TArrayView<UEdGraphNode * const> NodesToMove,FGraphPinHandle PinToAnchor,FVector2f DesiredPinGraphPosition)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039305)

Комментарий исходника

```
Will move a group of nodes by the amount needed for an anchor pin to be at a certain position
```

<a id="sym-1040525"></a>

## SGraphPanel::OnMouseDownDisconnectClosestPinFromWire

Source/Editor/GraphEditor/Public/SGraphPanel.h, строка 537 · prototype

```
UE_API FReply SGraphPanel::OnMouseDownDisconnectClosestPinFromWire(TSharedRef<class SGraphPin> ClosestPin,TSharedRef<class SGraphPin> ConnectedPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039310)

Комментарий исходника

```
Begins a drag operation that disconnects the pin at ClosestPin, but only from the ConnectedPin, rather than all connections
```

<a id="sym-1040526"></a>

## FGraphPinHandle::FGraphPinHandle

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 69 · prototype

```
FGraphPinHandle::FGraphPinHandle()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1040527"></a>

## FGraphPinHandle::FGraphPinHandle

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 72 · prototype

```
UE_API FGraphPinHandle::FGraphPinHandle(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039364)

Комментарий исходника

```
Constructor
```

<a id="sym-1040528"></a>

## FGraphPinHandle::GetPinObj

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 75 · prototype

```
UE_API UEdGraphPin * FGraphPinHandle::GetPinObj(const SGraphPanel & InPanel) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039365)

<a id="sym-1040529"></a>

## FGraphPinHandle::FindInGraphPanel

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 78 · prototype

```
UE_API TSharedPtr<class SGraphPin> FGraphPinHandle::FindInGraphPanel(const class SGraphPanel & InPanel) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039366)

Комментарий исходника

```
Find a pin widget in the specified panel from this handle
```

<a id="sym-1040530"></a>

## FGraphPinHandle::IsValid

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 81 · function

```
bool FGraphPinHandle::IsValid() const
```

AST · строки 81–84

```
83 Возвращает PinId.IsValid() && NodeGuid.IsValid()
```

<a id="sym-1040531"></a>

## FGraphPinHandle::operator ==

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 87 · function

```
bool FGraphPinHandle::operator ==(const FGraphPinHandle & Other) const
```

AST · строки 87–90

```
89 Возвращает PinId == Other.PinId && NodeGuid == Other.NodeGuid
```

<a id="sym-1040532"></a>

## GetTypeHash

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 93 · function

```
uint32 GetTypeHash(const FGraphPinHandle & Handle)
```

AST · строки 93–96

```
95 Возвращает HashCombine(GetTypeHash(Handle.PinId), GetTypeHash(Handle.NodeGuid))
```

<a id="sym-1040533"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 106 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1040534"></a>

## SGraphPin::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 116 · function

```
SGraphPin::SLATE_BEGIN_ARGS(SGraphPin)
```

AST · строки 116–120

```
117 Инициализирует — : _PinLabelStyle(NAME_DefaultPinLabelStyle) , _UsePinColorForText(false) , _SideToSideMargin(5.0f)
120 Пустое тело функции.
```

<a id="sym-1040535"></a>

## SGraphPin::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 121 · prototype

```
SGraphPin::SLATE_ARGUMENT(FName,PinLabelStyle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1040536"></a>

## SGraphPin::SGraphPin

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 134 · prototype

```
UE_API SGraphPin::SGraphPin()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039367)

<a id="sym-1040537"></a>

## SGraphPin::~SGraphPin

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 135 · prototype

```
UE_API SGraphPin::~SGraphPin()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039368)

<a id="sym-1040538"></a>

## SGraphPin::SetIsEditable

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 138 · prototype

```
UE_API void SGraphPin::SetIsEditable(TAttribute<bool> InIsEditable)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039373)

Комментарий исходника

```
Set attribute for determining if pin is editable
```

<a id="sym-1040539"></a>

## SGraphPin::GetFullPinHorizontalRowWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 141 · function

```
TWeakPtr<SHorizontalBox> SGraphPin::GetFullPinHorizontalRowWidget()
```

AST · строки 141–144

```
143 Возвращает FullPinHorizontalRowWidget
```

<a id="sym-1040540"></a>

## SGraphPin::OnPinMouseDown

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 147 · prototype

```
UE_API FReply SGraphPin::OnPinMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039374)

Комментарий исходника

```
Handle clicking on the pin
```

<a id="sym-1040541"></a>

## SGraphPin::OnPinNameMouseDown

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 150 · prototype

```
UE_API FReply SGraphPin::OnPinNameMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039375)

Комментарий исходника

```
Handle clicking on the pin name
```

<a id="sym-1040542"></a>

## SGraphPin::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 153 · prototype

```
UE_API FReply SGraphPin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039379)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040543"></a>

## SGraphPin::OnMouseMove

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 154 · prototype

```
UE_API FReply SGraphPin::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039376)

<a id="sym-1040544"></a>

## SGraphPin::OnMouseEnter

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 155 · prototype

```
UE_API void SGraphPin::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039380)

<a id="sym-1040545"></a>

## SGraphPin::OnMouseLeave

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 156 · prototype

```
UE_API void SGraphPin::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039384)

<a id="sym-1040546"></a>

## SGraphPin::OnDragEnter

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 157 · prototype

```
UE_API void SGraphPin::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039385)

<a id="sym-1040547"></a>

## SGraphPin::OnDragLeave

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 158 · prototype

```
UE_API void SGraphPin::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039386)

<a id="sym-1040548"></a>

## SGraphPin::OnDragOver

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 159 · prototype

```
UE_API FReply SGraphPin::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039387)

<a id="sym-1040549"></a>

## SGraphPin::OnDrop

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 160 · prototype

```
UE_API FReply SGraphPin::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039389)

<a id="sym-1040550"></a>

## SGraphPin::Tick

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 161 · prototype

```
UE_API void SGraphPin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039390)

<a id="sym-1040551"></a>

## SGraphPin::GetToolTip

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 162 · prototype

```
UE_API TSharedPtr<IToolTip> SGraphPin::GetToolTip()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039419)

<a id="sym-1040552"></a>

## SGraphPin::RefreshLOD

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 166 · prototype

```
UE_API void SGraphPin::RefreshLOD()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039372)

Комментарий исходника

```
Refresh the level of detail applied to the pin name
```

<a id="sym-1040553"></a>

## SGraphPin::GetPinObj

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 169 · prototype

```
UE_API UEdGraphPin * SGraphPin::GetPinObj() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039391)

<a id="sym-1040554"></a>

## SGraphPin::SetOwner

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 172 · prototype

```
UE_API void SGraphPin::SetOwner(const TSharedRef<SGraphNode> OwnerNode)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039392)

Комментарий исходника

```
@param OwnerNode  The SGraphNode that this pin belongs to
```

<a id="sym-1040555"></a>

## SGraphPin::SetPinObj

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 175 · prototype

```
UE_API void SGraphPin::SetPinObj(UEdGraphPin * PinObj)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039393)

Комментарий исходника

```
@param PinObj The UEdGraphPin object this pin widget represents
```

<a id="sym-1040556"></a>

## SGraphPin::GetDirection

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 178 · prototype

```
UE_API EEdGraphPinDirection SGraphPin::GetDirection() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039397)

Комментарий исходника

```
@return whether this pin is incoming or outgoing
```

<a id="sym-1040557"></a>

## SGraphPin::IsArray

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 181 · prototype

```
UE_API bool SGraphPin::IsArray() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039398)

Комментарий исходника

```
@return whether this pin is an array value
```

<a id="sym-1040558"></a>

## SGraphPin::IsSet

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 184 · prototype

```
UE_API bool SGraphPin::IsSet() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039399)

Комментарий исходника

```
@return whether this pin is a set value
```

<a id="sym-1040559"></a>

## SGraphPin::IsMap

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 187 · prototype

```
UE_API bool SGraphPin::IsMap() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039400)

Комментарий исходника

```
@return whether this pin is a map value
```

<a id="sym-1040560"></a>

## SGraphPin::IsByMutableRef

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 190 · prototype

```
UE_API bool SGraphPin::IsByMutableRef() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039401)

Комментарий исходника

```
@return whether this pin is passed by mutable ref
```

<a id="sym-1040561"></a>

## SGraphPin::IsDelegate

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 193 · prototype

```
UE_API bool SGraphPin::IsDelegate() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039402)

Комментарий исходника

```
@return whether this pin is passed by mutable ref
```

<a id="sym-1040562"></a>

## SGraphPin::IsConnected

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 196 · prototype

```
UE_API bool SGraphPin::IsConnected() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039403)

Комментарий исходника

```
@return whether this pin is connected to another pin
```

<a id="sym-1040563"></a>

## SGraphPin::AreConnectionsFaded

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 199 · prototype

```
UE_API bool SGraphPin::AreConnectionsFaded() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039404)

Комментарий исходника

```
@return whether to fade out the pin's connections
```

<a id="sym-1040564"></a>

## SGraphPin::TryHandlePinConnection

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 207 · prototype

```
UE_API bool SGraphPin::TryHandlePinConnection(SGraphPin & OtherSPin)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039388)

Комментарий исходника

```
Tries to handle making a connection to another pin, depending on the schema and the pins it may do:  
- Nothing
- Break existing links on either side while making the new one
- Just make the new one
@return Whether a connection was actually made or not
```

<a id="sym-1040565"></a>

## SGraphPin::GetDefaultValueVisibility

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 210 · prototype

```
UE_API EVisibility SGraphPin::GetDefaultValueVisibility() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039416)

Комментарий исходника

```
@return Visibility based on whether or not we should show the inline editable text field for this pin
```

<a id="sym-1040566"></a>

## SGraphPin::SetShowLabel

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 213 · prototype

```
UE_API void SGraphPin::SetShowLabel(bool bNewDrawLabel)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039417)

Комментарий исходника

```
Control whether we draw the label on this pin
```

<a id="sym-1040567"></a>

## SGraphPin::SetPinColorModifier

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 216 · function

```
void SGraphPin::SetPinColorModifier(FLinearColor InColor)
```

Выполняет присваивание PinColorModifier из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в PinColorModifier значение InColor
```

<a id="sym-1040568"></a>

## SGraphPin::SetDiffHighlighted

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 221 · function

```
void SGraphPin::SetDiffHighlighted(bool bHighlighted)
```

Выполняет присваивание bIsDiffHighlighted из bHighlighted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в bIsDiffHighlighted значение bHighlighted
```

<a id="sym-1040569"></a>

## SGraphPin::SetPinDiffColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 227 · function

```
void SGraphPin::SetPinDiffColor(TOptional<FLinearColor> InColor)
```

Выполняет присваивание PinDiffColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–230

```
229 Записывает в PinDiffColor значение InColor
```

<a id="sym-1040570"></a>

## SGraphPin::SetFadeConnections

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 233 · function

```
void SGraphPin::SetFadeConnections(bool bInFadeConnections)
```

Выполняет присваивание bFadeConnections из bInFadeConnections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в bFadeConnections значение bInFadeConnections
```

<a id="sym-1040571"></a>

## SGraphPin::SetOnlyShowDefaultValue

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 239 · prototype

```
UE_API void SGraphPin::SetOnlyShowDefaultValue(bool bNewOnlyShowDefaultValue)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039418)

Комментарий исходника

```
Set this pin to only be used to display default value
```

<a id="sym-1040572"></a>

## SGraphPin::IsPinVisibleAsAdvanced

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 242 · prototype

```
UE_API EVisibility SGraphPin::IsPinVisibleAsAdvanced() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039394)

Комментарий исходника

```
If pin in node is visible at all
```

<a id="sym-1040573"></a>

## SGraphPin::GetNodeOffset

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 245 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SGraphPin::GetNodeOffset() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039395)

Комментарий исходника

```
Gets Node Offset
```

<a id="sym-1040574"></a>

## SGraphPin::GetIsConnectable

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 248 · prototype

```
UE_API bool SGraphPin::GetIsConnectable() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039437)

Комментарий исходника

```
Returns whether or not this pin is currently connectable
```

<a id="sym-1040575"></a>

## SGraphPin::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 251 · prototype

```
UE_API TSharedRef<SWidget> SGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039370)

Комментарий исходника

```
Build the widget we should put into the 'default value' space, shown when nothing connected
```

<a id="sym-1040576"></a>

## SGraphPin::GetValueWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 254 · function

```
TSharedRef<SWidget> SGraphPin::GetValueWidget() const
```

Возвращает результат ValueWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает ValueWidget.ToSharedRef()
```

<a id="sym-1040577"></a>

## SGraphPin::GetLabelAndValue

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 257 · function

```
TSharedRef<SWrapBox> SGraphPin::GetLabelAndValue() const
```

Возвращает результат LabelAndValue.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает LabelAndValue.ToSharedRef()
```

<a id="sym-1040578"></a>

## SGraphPin::IsEditingEnabled

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 260 · prototype

```
UE_API bool SGraphPin::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039423)

Комментарий исходника

```
True if pin can be edited
```

<a id="sym-1040579"></a>

## SGraphPin::GetDefaultValueIsEditable

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 263 · function

```
bool SGraphPin::GetDefaultValueIsEditable() const
```

Возвращает результат применения оператора ! к GraphPinObj->bDefaultValueIsReadOnly.

AST · строки 263–263

```
263 Возвращает !GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-1040580"></a>

## SGraphPin::InvalidateGraphData

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 272 · function

```
void SGraphPin::InvalidateGraphData()
```

Выполняет присваивание bGraphDataInvalid из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в bGraphDataInvalid значение true
```

<a id="sym-1040581"></a>

## SGraphPin::SetCustomPinIcon

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 275 · prototype

```
UE_API void SGraphPin::SetCustomPinIcon(const FSlateBrush * InConnectedBrush,const FSlateBrush * InDisconnectedBrush)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039429)

Комментарий исходника

```
Override the visual look of the pin by providing two custom brushes
```

<a id="sym-1040582"></a>

## SGraphPin::HasInteractiveTooltip

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 278 · prototype

```
UE_API bool SGraphPin::HasInteractiveTooltip() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039430)

Комментарий исходника

```
@returns true if we have a valid PinValueInspector tooltip
```

<a id="sym-1040583"></a>

## SGraphPin::EnableDragAndDrop

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 281 · function

```
void SGraphPin::EnableDragAndDrop(bool bEnable)
```

Выполняет присваивание bDragAndDropEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–281

```
281 Записывает в bDragAndDropEnabled значение bEnable
```

<a id="sym-1040584"></a>

## SGraphPin::SnapSGraphNode

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 283 · prototype

```
bool SGraphPin::SnapSGraphNode(TSharedRef<SGraphNode> Node)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039431)

<a id="sym-1040585"></a>

## SGraphPin::ClearSnappedSGraphNode

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 284 · prototype

```
void SGraphPin::ClearSnappedSGraphNode()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039432)

<a id="sym-1040586"></a>

## SGraphPin::IsSnapped

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 285 · prototype

```
bool SGraphPin::IsSnapped() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039433)

<a id="sym-1040587"></a>

## SGraphPin::GetSnappedChildForPosition

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 286 · prototype

```
TSharedPtr<SGraphNode> SGraphPin::GetSnappedChildForPosition(const FGeometry & MyGeometry,const FVector2f & Position,FVector2f & OutPositionInNode) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039434)

<a id="sym-1040588"></a>

## SGraphPin::GetArrangedSnappedChildNode

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 287 · prototype

```
TOptional<FArrangedWidget> SGraphPin::GetArrangedSnappedChildNode(const FGeometry & MyGeometry) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039435)

<a id="sym-1040589"></a>

## SGraphPin::GetSnappedNode

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 288 · prototype

```
TSharedPtr<SGraphNode> SGraphPin::GetSnappedNode() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039436)

<a id="sym-1040590"></a>

## SGraphPin::DoesWidgetHandleSettingEditingEnabled

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 292 · function

```
bool SGraphPin::DoesWidgetHandleSettingEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 292–292

```
292 Возвращает false
```

<a id="sym-1040591"></a>

## SGraphPin::GetPinLabel

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 294 · prototype

```
UE_API FText SGraphPin::GetPinLabel() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039396)

<a id="sym-1040592"></a>

## SGraphPin::GetPinLabelVisibility

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 297 · function

```
EVisibility SGraphPin::GetPinLabelVisibility() const
```

Выбирает возвращаемое выражение по условию bShowLabel. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 297–300

```
299 Возвращает bShowLabel ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1040593"></a>

## SGraphPin::GetLabelWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 303 · prototype

```
UE_API TSharedRef<SWidget> SGraphPin::GetLabelWidget(const FName & InPinLabelStyle)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039371)

Комментарий исходника

```
Get the widget we should put in the label space, which displays the name of the pin.
```

<a id="sym-1040594"></a>

## SGraphPin::GetPinIcon

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 306 · prototype

```
UE_API const FSlateBrush * SGraphPin::GetPinIcon() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039405)

Комментарий исходника

```
@return The brush with which to paint this graph pin's incoming/outgoing bullet point
```

<a id="sym-1040595"></a>

## SGraphPin::GetSecondaryPinIcon

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 309 · prototype

```
UE_API const FSlateBrush * SGraphPin::GetSecondaryPinIcon() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039406)

Комментарий исходника

```
@return the brush which is to paint the 'secondary icon' for this pin, (e.g. value type for Map pins
```

<a id="sym-1040596"></a>

## SGraphPin::GetPinBorder

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 311 · prototype

```
UE_API const FSlateBrush * SGraphPin::GetPinBorder() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039407)

<a id="sym-1040597"></a>

## SGraphPin::GetPinStatusIcon

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 314 · prototype

```
UE_API const FSlateBrush * SGraphPin::GetPinStatusIcon() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039413)

Комментарий исходника

```
@return The status brush to show after/before the name (on an input/output)
```

<a id="sym-1040598"></a>

## SGraphPin::GetPinStatusIconVisibility

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 317 · prototype

```
UE_API EVisibility SGraphPin::GetPinStatusIconVisibility() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039414)

Комментарий исходника

```
@return Should we show a status brush after/before the name (on an input/output)
```

<a id="sym-1040599"></a>

## SGraphPin::ClickedOnPinStatusIcon

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 320 · prototype

```
UE_API FReply SGraphPin::ClickedOnPinStatusIcon()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039415)

Комментарий исходника

```
Toggle the watch pinning
```

<a id="sym-1040600"></a>

## SGraphPin::GetPinColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 323 · prototype

```
UE_API FSlateColor SGraphPin::GetPinColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039408)

Комментарий исходника

```
@return The color that we should use to draw this pin
```

<a id="sym-1040601"></a>

## SGraphPin::GetHighlightColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 326 · prototype

```
UE_API FSlateColor SGraphPin::GetHighlightColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039409)

Комментарий исходника

```
@return The color that we should use to draw the highlight for this pin
```

<a id="sym-1040602"></a>

## SGraphPin::GetPinDiffColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 328 · prototype

```
UE_API FSlateColor SGraphPin::GetPinDiffColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039410)

<a id="sym-1040603"></a>

## SGraphPin::GetSecondaryPinColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 331 · prototype

```
UE_API FSlateColor SGraphPin::GetSecondaryPinColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039411)

Комментарий исходника

```
@return The secondary color that we should use to draw this pin (e.g. value color for Map pins)
```

<a id="sym-1040604"></a>

## SGraphPin::GetPinTextColor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 334 · prototype

```
UE_API FSlateColor SGraphPin::GetPinTextColor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039412)

Комментарий исходника

```
@return The color that we should use to draw this pin's text
```

<a id="sym-1040605"></a>

## SGraphPin::GetTooltipText

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 337 · prototype

```
UE_API FText SGraphPin::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039420)

Комментарий исходника

```
@return The tooltip to display for this pin
```

<a id="sym-1040606"></a>

## SGraphPin::GetInteractiveTooltipLocation

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 341 · prototype

```
UE_API void SGraphPin::GetInteractiveTooltipLocation(FVector2D & InOutDesiredLocation) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039421)

Комментарий исходника

```
Gets the window location (in screen coords) for an interactive tooltip (e.g. pin value inspector)
```

<a id="sym-1040607"></a>

## SGraphPin::GetInteractiveTooltipLocation

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 342 · prototype

```
UE_API void SGraphPin::GetInteractiveTooltipLocation(FVector2f & InOutDesiredLocation) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039422)

<a id="sym-1040608"></a>

## SGraphPin::GetPinCursor

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 344 · prototype

```
UE_API TOptional<EMouseCursor::Type> SGraphPin::GetPinCursor() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039377)

<a id="sym-1040609"></a>

## SGraphPin::SpawnPinDragEvent

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 347 · prototype

```
UE_API TSharedRef<FDragDropOperation> SGraphPin::SpawnPinDragEvent(const TSharedRef<class SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphPin>> & InStartingPins)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039378)

Комментарий исходника

```
Spawns a FDragConnection or similar class for the pin drag event
```

<a id="sym-1040610"></a>

## SGraphPin::UseLowDetailPinNames

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 350 · prototype

```
UE_API bool SGraphPin::UseLowDetailPinNames() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039424)

Комментарий исходника

```
Should we use low-detail pin names?
```

<a id="sym-1040611"></a>

## SGraphPin::OnGetActiveDetailSlotContent

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 353 · prototype

```
UE_API TSharedRef<SWidget> SGraphPin::OnGetActiveDetailSlotContent(bool bChangedToHighDetail) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039425)

Комментарий исходника

```
What widget should we show when we change detail slot?
```

<a id="sym-1040612"></a>

## SGraphPin::GetPinVisiblity

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 356 · prototype

```
UE_API EVisibility SGraphPin::GetPinVisiblity() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039426)

Комментарий исходника

```
Determines the pin's visibility based on the LOD factor, when it is low LOD, no hit test will occur
```

<a id="sym-1040613"></a>

## SGraphPin::GetPinImageWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 361 · prototype

```
UE_API TSharedPtr<SWidget> SGraphPin::GetPinImageWidget() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039427)

Комментарий исходника

```
Returns the current pin image widget that is being used
```

<a id="sym-1040614"></a>

## SGraphPin::SetPinImageWidget

Source/Editor/GraphEditor/Public/SGraphPin.h, строка 364 · prototype

```
UE_API void SGraphPin::SetPinImageWidget(TSharedRef<SWidget> NewWidget)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039428)

Комментарий исходника

```
Sets the pin widget for this pin
```

<a id="sym-1040615"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FGetComboItemDisplayString,int32)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetComboItemDisplayString,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040616"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1040617"></a>

## SPinComboBox::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 34 · function

```
SPinComboBox::SLATE_BEGIN_ARGS(SPinComboBox)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1040618"></a>

## SPinComboBox::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 35 · prototype

```
SPinComboBox::SLATE_ATTRIBUTE(TArray<TSharedPtr<int32>>,ComboItemList)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1040619"></a>

## SPinComboBox::GetSelectedItem

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 46 · function

```
const TSharedPtr<int32> SPinComboBox::GetSelectedItem()
```

Возвращает результат CurrentSelection.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает CurrentSelection.Pin()
```

<a id="sym-1040620"></a>

## SPinComboBox::RemoveItemByIndex

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 51 · prototype

```
UE_API void SPinComboBox::RemoveItemByIndex(int32 InIndexToRemove)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038611)

<a id="sym-1040621"></a>

## SPinComboBox::OnSelectionChangedInternal

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 56 · prototype

```
UE_API void SPinComboBox::OnSelectionChangedInternal(TSharedPtr<int32> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038612)

Комментарий исходника

```
Function to set the newly selected item
```

<a id="sym-1040622"></a>

## SPinComboBox::OnGetVisibleTextInternal

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 59 · function

```
FText SPinComboBox::OnGetVisibleTextInternal() const
```

AST · строки 59–62

```
61 Возвращает FText::FromString(VisibleText.Get())
```

<a id="sym-1040623"></a>

## SPinComboBox::OnGenerateComboWidget

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 65 · prototype

```
UE_API TSharedRef<ITableRow> SPinComboBox::OnGenerateComboWidget(TSharedPtr<int32> InComboIndex,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038613)

Комментарий исходника

```
Function to create each row of the combo widget
```

<a id="sym-1040624"></a>

## SPinComboBox::GetMenuDesiredWidth

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 68 · prototype

```
UE_API FOptionalSize SPinComboBox::GetMenuDesiredWidth() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038610)

Комментарий исходника

```
Returns the target width of the enum selection menu.
```

<a id="sym-1040625"></a>

## SPinComboBox::GetRowString

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 70 · function

```
FText SPinComboBox::GetRowString(int32 RowIndex) const
```

Возвращает результат OnGetDisplayName.Execute с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает OnGetDisplayName.Execute(RowIndex)
```

<a id="sym-1040626"></a>

## SPinComboBox::GetRowTooltip

Source/Editor/GraphEditor/Public/SGraphPinComboBox.h, строка 76 · function

```
FText SPinComboBox::GetRowTooltip(int32 RowIndex) const
```

Возвращает результат OnGetTooltip.Execute с аргументами RowIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает OnGetTooltip.Execute(RowIndex)
```

<a id="sym-1040627"></a>

## SGraphPinDataTableRowName::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 20 · function

```
SGraphPinDataTableRowName::SLATE_BEGIN_ARGS(SGraphPinDataTableRowName)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1040628"></a>

## SGraphPinDataTableRowName::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 21 · prototype

```
SGraphPinDataTableRowName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040629"></a>

## SGraphPinDataTableRowName::SGraphPinDataTableRowName

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 25 · prototype

```
UE_API SGraphPinDataTableRowName::SGraphPinDataTableRowName()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038604)

<a id="sym-1040630"></a>

## SGraphPinDataTableRowName::~SGraphPinDataTableRowName

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 26 · prototype

```
UE_API SGraphPinDataTableRowName::~SGraphPinDataTableRowName()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038605)

<a id="sym-1040631"></a>

## SGraphPinDataTableRowName::PreChange

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 29 · prototype

```
UE_API void SGraphPinDataTableRowName::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038606)

Комментарий исходника

```
FDataTableEditorUtils::INotifyOnDataTableChanged
```

<a id="sym-1040632"></a>

## SGraphPinDataTableRowName::PostChange

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 30 · prototype

```
UE_API void SGraphPinDataTableRowName::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038607)

<a id="sym-1040633"></a>

## SGraphPinDataTableRowName::RefreshNameList

Source/Editor/GraphEditor/Public/SGraphPinDataTableRowName.h, строка 34 · prototype

```
UE_API void SGraphPinDataTableRowName::RefreshNameList()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038608)

<a id="sym-1040634"></a>

## SGraphPinNameList::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPinNameList.h, строка 23 · function

```
SGraphPinNameList::SLATE_BEGIN_ARGS(SGraphPinNameList)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1040635"></a>

## SGraphPinNameList::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/SGraphPinNameList.h, строка 24 · prototype

```
SGraphPinNameList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040636"></a>

## SGraphPinNameList::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/SGraphPinNameList.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinNameList::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038658)

Комментарий исходника

```
Function to create class specific widget.

@return Reference to the newly created widget object
```

<a id="sym-1040637"></a>

## SGraphPinNameList::ComboBoxSelectionChanged

Source/Editor/GraphEditor/Public/SGraphPinNameList.h, строка 43 · prototype

```
UE_API void SGraphPinNameList::ComboBoxSelectionChanged(TSharedPtr<FName> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038659)

Комментарий исходника

```
Function to set the newly selected index

@param NewSelection The newly selected item in the combo box
@param SelectInfo Provides context on how the selection changed
```

<a id="sym-1040638"></a>

## SGraphPreviewer::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SGraphPreviewer.h, строка 24 · function

```
SGraphPreviewer::SLATE_BEGIN_ARGS(SGraphPreviewer)
```

AST · строки 24–26

```
25 Инициализирует — : _ShowGraphStateOverlay(true)
26 Пустое тело функции.
```

<a id="sym-1040639"></a>

## SGraphPreviewer::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/SGraphPreviewer.h, строка 27 · prototype

```
SGraphPreviewer::SLATE_ATTRIBUTE(FText,CornerOverlayText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1040640"></a>

## SGraphPreviewer::OnUpdateGraphPanel

Source/Editor/GraphEditor/Public/SGraphPreviewer.h, строка 37 · prototype

```
UE_API void SGraphPreviewer::OnUpdateGraphPanel()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039440)

Комментарий исходника

```
Delegate handler for graph panel updates
```

<a id="sym-1040641"></a>

## SGraphPreviewer::RefreshGraphTimer

Source/Editor/GraphEditor/Public/SGraphPreviewer.h, строка 41 · prototype

```
UE_API EActiveTimerReturnType SGraphPreviewer::RefreshGraphTimer(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039438)

Комментарий исходника

```
Helper function used to refresh the graph
```

<a id="sym-1040642"></a>

## SNameComboBox::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 47 · prototype

```
SNameComboBox::DECLARE_DELEGATE_RetVal_OneParam(FString,FGetNameComboLabel,TSharedPtr<FName>)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetNameComboLabel,TSharedPtr<FName>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1040643"></a>

## SNameComboBox::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 50 · function

```
SNameComboBox::SLATE_BEGIN_ARGS(SNameComboBox)
```

AST · строки 50–55

```
51 Инициализирует — : _ComboBoxStyle(&FCoreStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox")) , _ColorAndOpacity( FSlateColor::UseForeground() ) , _ContentPadding(FMargin(4.0, 2.0)) , _OnGetNameLabelForItem()
55 Пустое тело функции.
```

<a id="sym-1040644"></a>

## SNameComboBox::SLATE_STYLE_ARGUMENT

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 57 · prototype

```
SNameComboBox::SLATE_STYLE_ARGUMENT(FComboBoxStyle,ComboBoxStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1040645"></a>

## SNameComboBox::MakeItemWidget

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 87 · prototype

```
UE_API TSharedRef<SWidget> SNameComboBox::MakeItemWidget(TSharedPtr<FName> StringItem)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038734)

Комментарий исходника

```
Called to create a widget for each FName
```

<a id="sym-1040646"></a>

## SNameComboBox::SetSelectedItem

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 89 · prototype

```
UE_API void SNameComboBox::SetSelectedItem(TSharedPtr<FName> NewSelection)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038736)

<a id="sym-1040647"></a>

## SNameComboBox::GetSelectedItem

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 92 · function

```
TSharedPtr<FName> SNameComboBox::GetSelectedItem()
```

AST · строки 92–95

```
94 Возвращает SelectedItem
```

<a id="sym-1040648"></a>

## SNameComboBox::RefreshOptions

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 98 · prototype

```
UE_API void SNameComboBox::RefreshOptions()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038737)

Комментарий исходника

```
Request to reload the name options in the combobox from the OptionsSource attribute
```

<a id="sym-1040649"></a>

## SNameComboBox::ClearSelection

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 101 · prototype

```
UE_API void SNameComboBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038738)

Комментарий исходника

```
Clears the selected item in the name combo
```

<a id="sym-1040650"></a>

## SNameComboBox::OnGetSelection

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 104 · function

```
TSharedPtr<FName> SNameComboBox::OnGetSelection() const
```

AST · строки 104–104

```
104 Возвращает SelectedItem
```

<a id="sym-1040651"></a>

## SNameComboBox::OnSelectionChanged

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 107 · prototype

```
UE_API void SNameComboBox::OnSelectionChanged(TSharedPtr<FName> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038735)

Комментарий исходника

```
Called when selection changes in the combo pop-up
```

<a id="sym-1040652"></a>

## SNameComboBox::GetSelectedNameLabel

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 110 · prototype

```
UE_API FText SNameComboBox::GetSelectedNameLabel() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038733)

Комментарий исходника

```
Helper method to get the text for a given item in the combo box
```

<a id="sym-1040653"></a>

## SNameComboBox::GetItemNameLabel

Source/Editor/GraphEditor/Public/SNameComboBox.h, строка 112 · prototype

```
UE_API FText SNameComboBox::GetItemNameLabel(TSharedPtr<FName> StringItem) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038732)

<a id="sym-1040654"></a>

## FOverlayBrushInfo::FOverlayBrushInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 124 · function

```
FOverlayBrushInfo::FOverlayBrushInfo()
```

AST · строки 124–129

```
125 Инициализирует — : Brush(NULL) , AnimationEnvelope(0.0f, 0.0f) , OverlayOffset(0.f, 0.f)
128 Пустое тело функции.
```

<a id="sym-1040655"></a>

## FOverlayBrushInfo::FOverlayBrushInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 131 · function

```
FOverlayBrushInfo::FOverlayBrushInfo(const FSlateBrush * InBrush)
```

AST · строки 131–136

```
132 Инициализирует — : Brush(InBrush) , AnimationEnvelope(0.0f, 0.0f) , OverlayOffset(0.f, 0.f)
135 Пустое тело функции.
```

<a id="sym-1040656"></a>

## FOverlayBrushInfo::FOverlayBrushInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 138 · function

```
FOverlayBrushInfo::FOverlayBrushInfo(const FSlateBrush * InBrush,float HorizontalBounce)
```

AST · строки 138–143

```
139 Инициализирует — : Brush(InBrush) , AnimationEnvelope(HorizontalBounce, 0.0f) , OverlayOffset(0.f, 0.f)
142 Пустое тело функции.
```

<a id="sym-1040657"></a>

## FOverlayWidgetInfo::FOverlayWidgetInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 157 · function

```
FOverlayWidgetInfo::FOverlayWidgetInfo()
```

AST · строки 157–161

```
158 Инициализирует — : Widget(nullptr) , OverlayOffset(0.f, 0.f)
160 Пустое тело функции.
```

<a id="sym-1040658"></a>

## FOverlayWidgetInfo::FOverlayWidgetInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 163 · function

```
FOverlayWidgetInfo::FOverlayWidgetInfo(TSharedPtr<SWidget> InWidget)
```

AST · строки 163–167

```
164 Инициализирует — : Widget(InWidget) , OverlayOffset(0.f, 0.f)
166 Пустое тело функции.
```

<a id="sym-1040659"></a>

## FGraphInformationPopupInfo::FGraphInformationPopupInfo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 178 · function

```
FGraphInformationPopupInfo::FGraphInformationPopupInfo(const FSlateBrush * InIcon,FLinearColor InBackgroundColor,const FString & InMessage)
```

AST · строки 178–183

```
179 Инициализирует — : Icon(InIcon) , BackgroundColor(InBackgroundColor) , Message(InMessage)
182 Пустое тело функции.
```

<a id="sym-1040660"></a>

## FZoomLevelsContainer::GetZoomAmount

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 197 · prototype

```
float FZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040661"></a>

## FZoomLevelsContainer::GetNearestZoomLevel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 204 · prototype

```
int32 FZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040662"></a>

## FZoomLevelsContainer::GetZoomText

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 211 · prototype

```
FText FZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040663"></a>

## FZoomLevelsContainer::GetNumZoomLevels

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 216 · prototype

```
int32 FZoomLevelsContainer::GetNumZoomLevels() const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040664"></a>

## FZoomLevelsContainer::GetDefaultZoomLevel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 221 · prototype

```
int32 FZoomLevelsContainer::GetDefaultZoomLevel() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040665"></a>

## FZoomLevelsContainer::GetLOD

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 228 · prototype

```
EGraphRenderingLOD::Type FZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040666"></a>

## FZoomLevelsContainer::GetZoomLimitHandling

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 230 · function

```
EGraphZoomLimitHandling FZoomLevelsContainer::GetZoomLimitHandling() const
```

AST · строки 230–230

```
230 Возвращает EGraphZoomLimitHandling::Default
```

<a id="sym-1040667"></a>

## FZoomLevelsContainer::~FZoomLevelsContainer

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 233 · prototype

```
FZoomLevelsContainer::~FZoomLevelsContainer(void)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1040668"></a>

## FGraphSelectionManager::GetSelectedNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 244 · prototype

```
UE_API const FGraphPanelSelectionSet & FGraphSelectionManager::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039449)

Комментарий исходника

```
@return the set of selected nodes
```

<a id="sym-1040669"></a>

## FGraphSelectionManager::SelectSingleNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 247 · prototype

```
UE_API void FGraphSelectionManager::SelectSingleNode(SelectedItemType Node)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039450)

Комментарий исходника

```
Select just the specified node
```

<a id="sym-1040670"></a>

## FGraphSelectionManager::ClearSelectionSet

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 250 · prototype

```
UE_API void FGraphSelectionManager::ClearSelectionSet()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039451)

Комментарий исходника

```
Reset the selection state of all nodes
```

<a id="sym-1040671"></a>

## FGraphSelectionManager::AreAnyNodesSelected

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 253 · function

```
bool FGraphSelectionManager::AreAnyNodesSelected() const
```

AST · строки 253–256

```
255 Возвращает SelectedNodes.Num() > 0
```

<a id="sym-1040672"></a>

## FGraphSelectionManager::SetSelectionSet

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 259 · prototype

```
UE_API void FGraphSelectionManager::SetSelectionSet(FGraphPanelSelectionSet & NewSet)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039452)

Комментарий исходника

```
Changes the selection set to contain exactly all of the passed in nodes
```

<a id="sym-1040673"></a>

## FGraphSelectionManager::SetNodeSelection

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 267 · prototype

```
UE_API void FGraphSelectionManager::SetNodeSelection(SelectedItemType Node,bool bSelect)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039453)

Комментарий исходника

```
Add or remove a node from the selection set

@param Node      Node the affect.
@param bSelect   true to select the node; false to unselect.
```

<a id="sym-1040674"></a>

## FGraphSelectionManager::IsNodeSelected

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 270 · prototype

```
UE_API bool FGraphSelectionManager::IsNodeSelected(SelectedItemType Node) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039454)

Комментарий исходника

```
@return true if Node is selected; false otherwise
```

<a id="sym-1040675"></a>

## FGraphSelectionManager::StartDraggingNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 273 · prototype

```
UE_API void FGraphSelectionManager::StartDraggingNode(SelectedItemType NodeBeingDragged,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039455)

Комментарий исходника

```
Handle the selection mechanics of starting to drag a node
```

<a id="sym-1040676"></a>

## FGraphSelectionManager::ClickedOnNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 276 · prototype

```
UE_API void FGraphSelectionManager::ClickedOnNode(SelectedItemType Node,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039456)

Комментарий исходника

```
Handle the selection mechanics when a node is clicked on
```

<a id="sym-1040677"></a>

## FGraphSelectionManager::AddReferencedObjects

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 278 · prototype

```
UE_API void FGraphSelectionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039457)

<a id="sym-1040678"></a>

## FGraphSelectionManager::GetReferencerName

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 279 · function

```
FString FGraphSelectionManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGraphSelectionManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает TEXT("FGraphSelectionManager")
```

<a id="sym-1040679"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 317 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–317

```
317 Возвращает true
```

<a id="sym-1040680"></a>

## SNodePanel::SNode::FNodeSlot::FNodeSlot

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 336 · function

```
SNodePanel::SNode::FNodeSlot::FNodeSlot()
```

AST · строки 336–338

```
337 Инициализирует — : FNodeSlot(ENodeZone::TopLeft)
338 Пустое тело функции.
```

<a id="sym-1040681"></a>

## SNodePanel::SNode::FNodeSlot::FNodeSlot

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 340 · function

```
SNodePanel::SNode::FNodeSlot::FNodeSlot(ENodeZone::Type InZone)
```

AST · строки 340–348

```
341 Инициализирует — : TBasicLayoutWidgetSlot<FNodeSlot>() , Zone(InZone) , Offset(*this, FVector2f::ZeroVector) , Size(*this, FVector2f::ZeroVector) , AllowScale(*this, true) , bSizeAttrIsSet(false)
347 Пустое тело функции.
```

<a id="sym-1040682"></a>

## SNodePanel::SNode::FNodeSlot::SLATE_SLOT_BEGIN_ARGS

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 350 · prototype

```
SNodePanel::SNode::FNodeSlot::SLATE_SLOT_BEGIN_ARGS(FNodeSlot,TBasicLayoutWidgetSlot<FNodeSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1040683"></a>

## SNodePanel::SNode::FNodeSlot::RegisterAttributes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 359 · prototype

```
UE_API void SNodePanel::SNode::FNodeSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039460)

<a id="sym-1040684"></a>

## SNodePanel::SNode::FNodeSlot::GetZoneType

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 362 · function

```
ENodeZone::Type SNodePanel::SNode::FNodeSlot::GetZoneType() const
```

AST · строки 362–365

```
364 Возвращает Zone
```

<a id="sym-1040685"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 368 · function

```
void SNodePanel::SNode::FNodeSlot::SetSlotOffset(TAttribute<FVector2D> InOffset)
```

AST с фрагментами · строки 368–377

```
370 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Offset_Deprecated = MoveTemp(InOffset);
372 Вызывает SetSlotOffset(TAttribute<FVector2f>::CreateLambda([this]() { return UE::Slate::CastToVector2f(Offset_Deprecated.Get()); }))
376 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1040686"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotOffset::__anondbfc9a700102

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 373 · function

```
SNodePanel::SNode::FNodeSlot::SetSlotOffset::__anondbfc9a700102()
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [this]
374 Возвращает UE::Slate::CastToVector2f(Offset_Deprecated.Get())
```

<a id="sym-1040687"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 378 · function

```
void SNodePanel::SNode::FNodeSlot::SetSlotOffset(TAttribute<FVector2f> InOffset)
```

AST · строки 378–381

```
380 Вызывает Offset.Assign(*this, MoveTemp(InOffset))
```

<a id="sym-1040688"></a>

## SNodePanel::SNode::FNodeSlot::GetSlotOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 383 · function

```
UE::Slate::FDeprecateVector2DResult SNodePanel::SNode::FNodeSlot::GetSlotOffset() const
```

Возвращает результат Offset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает Offset.Get()
```

<a id="sym-1040689"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 389 · function

```
void SNodePanel::SNode::FNodeSlot::SetSlotSize(TAttribute<FVector2D> InSize)
```

AST с фрагментами · строки 389–398

```
391 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Size_Deprecated = MoveTemp(InSize);
393 Вызывает SetSlotSize(TAttribute<FVector2f>::CreateLambda([this]() { return UE::Slate::CastToVector2f(Size_Deprecated.Get()); }))
397 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1040690"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotSize::__anondbfc9a700202

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 394 · function

```
SNodePanel::SNode::FNodeSlot::SetSlotSize::__anondbfc9a700202()
```

Лямбда AST · строки 394–396

```
393 Захват лямбды — [this]
395 Возвращает UE::Slate::CastToVector2f(Size_Deprecated.Get())
```

<a id="sym-1040691"></a>

## SNodePanel::SNode::FNodeSlot::SetSlotSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 399 · function

```
void SNodePanel::SNode::FNodeSlot::SetSlotSize(TAttribute<FVector2f> InSize)
```

AST · строки 399–403

```
401 Записывает в bSizeAttrIsSet значение InSize.IsSet()
402 Вызывает Size.Assign(*this, MoveTemp(InSize))
```

<a id="sym-1040692"></a>

## SNodePanel::SNode::FNodeSlot::GetSlotSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 405 · function

```
UE::Slate::FDeprecateVector2DResult SNodePanel::SNode::FNodeSlot::GetSlotSize() const
```

Возвращает результат Size.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает Size.Get()
```

<a id="sym-1040693"></a>

## SNodePanel::SNode::FNodeSlot::SetAllowScaling

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 410 · function

```
void SNodePanel::SNode::FNodeSlot::SetAllowScaling(TAttribute<bool> InAllowScaling)
```

AST · строки 410–413

```
412 Вызывает AllowScale.Assign(*this, MoveTemp(InAllowScaling))
```

<a id="sym-1040694"></a>

## SNodePanel::SNode::FNodeSlot::GetAllowScaling

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 415 · function

```
bool SNodePanel::SNode::FNodeSlot::GetAllowScaling() const
```

Возвращает результат AllowScale.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает AllowScale.Get()
```

<a id="sym-1040695"></a>

## SNodePanel::SNode::OnMouseEnter

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 436 · function

```
void SNodePanel::SNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 436–444

```
438 Вызывает SPanel::OnMouseEnter(InGeometry, InMouseEvent)
440 Если (TSharedPtr<SNodePanel> ParentPanel = GetParentPanel())
442   Вызывает ParentPanel->SetCurrentHoveredNode(GetObjectBeingDisplayed())
```

<a id="sym-1040696"></a>

## SNodePanel::SNode::OnMouseLeave

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 446 · function

```
void SNodePanel::SNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 446–460

```
448 Вызывает SPanel::OnMouseLeave(InMouseEvent)
450 Если (TSharedPtr<SNodePanel> ParentPanel = GetParentPanel())
452   Объявляет — UObject* PreviousHoveredNode = ParentPanel->GetCurrentHoveredNode();
455   Если (PreviousHoveredNode == GetObjectBeingDisplayed())
457     Вызывает ParentPanel->SetCurrentHoveredNode(nullptr)
```

<a id="sym-1040697"></a>

## SNodePanel::SNode::GetChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 464 · function

```
FChildren * SNodePanel::SNode::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 464–467

```
466 Возвращает &Children
```

<a id="sym-1040698"></a>

## SNodePanel::SNode::ComputeDesiredSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 469 · function

```
FVector2D SNodePanel::SNode::ComputeDesiredSize(float) const
```

AST · строки 469–484

```
471 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
473   Если ( Children[ ChildIndex ].Zone == ENodeZone::Center )
475     Объявляет — const FNodeSlot& CenterZone = Children[ ChildIndex ];
476     Объявляет — const EVisibility ChildVisibility = CenterZone.GetWidget()->GetVisibility();
477     Если ( ChildVisibility != EVisibility::Collapsed )
479       Возвращает ( FVector2D(CenterZone.GetWidget()->GetDesiredSize() + CenterZone.GetPadding().GetDesiredSize()) ) * FVector2D(GetDesiredSizeScale())
483 Возвращает FVector2D::ZeroVector
```

<a id="sym-1040699"></a>

## SNodePanel::SNode::GetRelativeLayoutScale

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 486 · function

```
float SNodePanel::SNode::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

AST · строки 486–500

```
488 Объявляет — const FNodeSlot& ThisSlot = Children[ChildIndex];
489 Если (!ThisSlot.AllowScale.Get())
492   Объявляет — TSharedPtr<SNodePanel> ParentPanel = GetParentPanel();
493   Если (ParentPanel.IsValid())
495     Возвращает 1.0f / ParentPanel->GetZoomAmount()
499 Возвращает 1.0f
```

<a id="sym-1040700"></a>

## SNodePanel::SNode::OnArrangeChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 502 · function

```
void SNodePanel::SNode::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 502–534

```
504 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
506   Объявляет — const FNodeSlot& CurChild = Children[ChildIndex];
507   Объявляет — const EVisibility ChildVisibility = CurChild.GetWidget()->GetVisibility();
508   Если ( ArrangedChildren.Accepts(ChildVisibility) )
510     Объявляет — const FMargin SlotPadding(CurChild.GetPadding());
512     Объявляет — FVector2f Size;
514     Если ( CurChild.bSizeAttrIsSet )
516       Записывает в Size значение CurChild.Size.Get()
518     Иначе
520       Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedGeometry.GetLocalSize().X, CurChild, SlotPadding);
521       Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, CurChild, SlotPadding);
522       Записывает в Size значение FVector2f( XResult.Size, YResult.Size )
524     Объявляет — const FArrangedWidget ChildGeom = AllottedGeometry.MakeChild( CurChild.GetWidget(), CurChild.Offset.Get(), Size, GetRelativeLayoutScale(ChildIndex, AllottedGeometry.Scale) );
531     Вызывает ArrangedChildren.AddWidget( ChildVisibility, ChildGeom )
```

<a id="sym-1040701"></a>

## SNodePanel::SNode::OnPaint

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 536 · function

```
int32 SNodePanel::SNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 536–560

```
538 Объявляет — FArrangedChildren ArrangedChildren( EVisibility::Visible );
540 Вызывает ArrangeChildren( AllottedGeometry, ArrangedChildren )
543 Объявляет — int32 MaxLayerId = LayerId;
544 Цикл — for( int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex )
546   Объявляет — const FArrangedWidget& CurWidget = ArrangedChildren[ ChildIndex ];
548   Если (!IsChildWidgetCulled(MyCullingRect, CurWidget))
550     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(Args.WithNewParent(this), CurWidget.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled));
551     Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
553   Иначе
559 Возвращает MaxLayerId
```

<a id="sym-1040702"></a>

## SNodePanel::SNode::GetOrAddSlot

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 565 · function

```
FScopedWidgetSlotArguments SNodePanel::SNode::GetOrAddSlot(const ENodeZone::Type SlotId)
```

AST · строки 565–580

```
568 Объявляет — int32 InsertIndex = INDEX_NONE;
569 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
571   Если ( Children[ ChildIndex ].Zone == SlotId )
573     Вызывает Children.RemoveAt(ChildIndex)
574     Записывает в InsertIndex значение ChildIndex
579 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FNodeSlot>(SlotId), Children, InsertIndex }
```

<a id="sym-1040703"></a>

## SNodePanel::SNode::GetSlot

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 582 · function

```
FNodeSlot * SNodePanel::SNode::GetSlot(const ENodeZone::Type SlotId)
```

AST · строки 582–595

```
584 Объявляет — FNodeSlot* Result = nullptr;
586 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
588   Если ( Children[ ChildIndex ].Zone == SlotId )
590     Записывает в Result значение &Children[ ChildIndex ]
591     Выходит из ближайшего цикла или switch — break;
594 Возвращает Result
```

<a id="sym-1040704"></a>

## SNodePanel::SNode::RemoveSlot

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 597 · function

```
void SNodePanel::SNode::RemoveSlot(const ENodeZone::Type SlotId)
```

AST · строки 597–607

```
599 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex )
601   Если ( Children[ ChildIndex ].Zone == SlotId )
603     Вызывает Children.RemoveAt( ChildIndex )
604     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1040705"></a>

## SNodePanel::SNode::MoveTo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 615 · function

```
void SNodePanel::SNode::MoveTo(const FVector2D & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

AST · строки 615–618

```
617 Вызывает MoveTo(UE::Slate::CastToVector2f(NewPosition), NodeFilter, bMarkDirty)
```

<a id="sym-1040706"></a>

## SNodePanel::SNode::MoveTo

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 619 · function

```
void SNodePanel::SNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

AST · строки 619–621

```
620 Пустое тело функции.
```

<a id="sym-1040707"></a>

## SNodePanel::SNode::GetPosition

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 625 · function

```
FVector2D SNodePanel::SNode::GetPosition() const
```

Границы Ctags · строки 625–628

```
627 Возвращает FVector2D(GetPosition2f())
```

<a id="sym-1040708"></a>

## SNodePanel::SNode::GetPosition2f

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 629 · function

```
FVector2f SNodePanel::SNode::GetPosition2f() const
```

AST · строки 629–632

```
631 Возвращает FVector2f::ZeroVector
```

<a id="sym-1040709"></a>

## SNodePanel::SNode::GetNodeComment

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 635 · function

```
FString SNodePanel::SNode::GetNodeComment() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает FString()
```

<a id="sym-1040710"></a>

## SNodePanel::SNode::GetObjectBeingDisplayed

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 641 · function

```
UObject * SNodePanel::SNode::GetObjectBeingDisplayed() const
```

AST · строки 641–644

```
643 Возвращает NULL
```

<a id="sym-1040711"></a>

## SNodePanel::SNode::GetShadowBrush

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 647 · function

```
const FSlateBrush * SNodePanel::SNode::GetShadowBrush(bool bSelected) const
```

AST · строки 647–650

```
649 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-1040712"></a>

## SNodePanel::SNode::GetDiffHighlights

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 659 · prototype

```
TArray<SNodePanel::SNode::DiffHighlightInfo> SNodePanel::SNode::GetDiffHighlights(const FDiffSingleResult & DiffResult) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039462)

Комментарий исходника

```
@return Collection of brushes layered to outline node with the DiffResult color
```

<a id="sym-1040713"></a>

## SNodePanel::SNode::GetDiffHighlightBrushes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 662 · function

```
void SNodePanel::SNode::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

AST · строки 662–666

```
664 Записывает в BackgroundOut значение FAppStyle::GetBrush(TEXT("Graph.Node.DiffHighlight"))
665 Записывает в ForegroundOut значение FAppStyle::GetBrush(TEXT("Graph.Node.DiffHighlightShading"))
```

<a id="sym-1040714"></a>

## SNodePanel::SNode::GetOverlayBrushes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 670 · function

```
void SNodePanel::SNode::GetOverlayBrushes(bool bSelected,const FVector2D WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 670–673

```
672 Вызывает GetOverlayBrushes(bSelected, UE::Slate::CastToVector2f(WidgetSize), Brushes)
```

<a id="sym-1040715"></a>

## SNodePanel::SNode::GetOverlayBrushes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 674 · function

```
void SNodePanel::SNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 674–676

```
675 Пустое тело функции.
```

<a id="sym-1040716"></a>

## SNodePanel::SNode::GetOverlayWidgets

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 680 · function

```
TArray<FOverlayWidgetInfo> SNodePanel::SNode::GetOverlayWidgets(bool bSelected,const FVector2D & WidgetSize) const
```

AST · строки 680–683

```
682 Возвращает GetOverlayWidgets(bSelected, UE::Slate::CastToVector2f(WidgetSize))
```

<a id="sym-1040717"></a>

## SNodePanel::SNode::GetOverlayWidgets

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 684 · function

```
TArray<FOverlayWidgetInfo> SNodePanel::SNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 684–687

```
686 Возвращает TArray<FOverlayWidgetInfo>()
```

<a id="sym-1040718"></a>

## SNodePanel::SNode::GetNodeInfoPopups

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 690 · function

```
void SNodePanel::SNode::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 690–692

```
691 Пустое тело функции.
```

<a id="sym-1040719"></a>

## SNodePanel::SNode::RequiresSecondPassLayout

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 695 · function

```
bool SNodePanel::SNode::RequiresSecondPassLayout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 695–698

```
697 Возвращает false
```

<a id="sym-1040720"></a>

## SNodePanel::SNode::PerformSecondPassLayout

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 701 · function

```
void SNodePanel::SNode::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & InNodeToWidgetLookup) const
```

AST · строки 701–703

```
702 Пустое тело функции.
```

<a id="sym-1040721"></a>

## SNodePanel::SNode::ShouldAllowCulling

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 706 · function

```
bool SNodePanel::SNode::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 706–709

```
708 Возвращает true
```

<a id="sym-1040722"></a>

## SNodePanel::SNode::CanBeSelected

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 713 · function

```
bool SNodePanel::SNode::CanBeSelected(const FVector2D & MousePositionInNode) const
```

AST · строки 713–716

```
715 Возвращает CanBeSelected(UE::Slate::CastToVector2f(MousePositionInNode))
```

<a id="sym-1040723"></a>

## SNodePanel::SNode::CanBeSelected

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 717 · function

```
bool SNodePanel::SNode::CanBeSelected(const FVector2f & MousePositionInNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 717–720

```
719 Возвращает true
```

<a id="sym-1040724"></a>

## SNodePanel::SNode::EndUserInteraction

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 723 · function

```
void SNodePanel::SNode::EndUserInteraction() const
```

AST · строки 723–723

```
723 Пустое тело функции.
```

<a id="sym-1040725"></a>

## SNodePanel::SNode::GetDesiredSizeForMarquee

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 731 · function

```
FVector2D SNodePanel::SNode::GetDesiredSizeForMarquee() const
```

Границы Ctags · строки 731–734

```
733 Возвращает FVector2D(GetDesiredSizeForMarquee2f())
```

<a id="sym-1040726"></a>

## SNodePanel::SNode::GetDesiredSizeForMarquee2f

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 735 · function

```
FVector2f SNodePanel::SNode::GetDesiredSizeForMarquee2f() const
```

AST · строки 735–738

```
737 Возвращает UE::Slate::CastToVector2f(GetDesiredSize())
```

<a id="sym-1040727"></a>

## SNodePanel::SNode::GetSortDepth

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 741 · function

```
int32 SNodePanel::SNode::GetSortDepth() const
```

AST · строки 741–741

```
741 Возвращает 0
```

<a id="sym-1040728"></a>

## SNodePanel::SNode::operator <

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 744 · function

```
bool SNodePanel::SNode::operator <(const SNodePanel::SNode & NodeIn) const
```

AST · строки 744–747

```
746 Возвращает GetSortDepth() < NodeIn.GetSortDepth()
```

<a id="sym-1040729"></a>

## SNodePanel::SNode::SetParentPanel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 749 · function

```
void SNodePanel::SNode::SetParentPanel(const TSharedPtr<SNodePanel> & InParent)
```

Выполняет присваивание ParentPanelPtr из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 749–752

```
751 Записывает в ParentPanelPtr значение InParent
```

<a id="sym-1040730"></a>

## SNodePanel::SNode::SNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 755 · function

```
SNodePanel::SNode::SNode()
```

AST · строки 755–760

```
756 Инициализирует — : DesiredSizeScaleAttribute(*this, FVector2f::UnitVector) , Children(this)
759 Записывает в bHasRelativeLayoutScale значение true
```

<a id="sym-1040731"></a>

## SNodePanel::SNode::SetDesiredSizeScale

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 763 · function

```
void SNodePanel::SNode::SetDesiredSizeScale(TAttribute<FDeprecateSlateVector2D> InDesiredSizeScale)
```

AST · строки 763–766

```
765 Вызывает DesiredSizeScaleAttribute.Assign(*this, MoveTemp(InDesiredSizeScale))
```

<a id="sym-1040732"></a>

## SNodePanel::SNode::GetDesiredSizeScaleAttribute

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 767 · function

```
TSlateAttributeRef<FDeprecateSlateVector2D> SNodePanel::SNode::GetDesiredSizeScaleAttribute() const
```

AST · строки 767–770

```
769 Возвращает TSlateAttributeRef<FDeprecateSlateVector2D>{SharedThis(this), DesiredSizeScaleAttribute}
```

<a id="sym-1040733"></a>

## SNodePanel::SNode::GetDesiredSizeScale

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 771 · function

```
FDeprecateSlateVector2D SNodePanel::SNode::GetDesiredSizeScale() const
```

Возвращает результат DesiredSizeScaleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает DesiredSizeScaleAttribute.Get()
```

<a id="sym-1040734"></a>

## SNodePanel::SNode::GetParentPanel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 818 · function

```
TSharedPtr<SNodePanel> SNodePanel::SNode::GetParentPanel() const
```

Возвращает результат ParentPanelPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает ParentPanelPtr.Pin()
```

<a id="sym-1040735"></a>

## SNodePanel::SNodePanel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 828 · prototype

```
UE_API SNodePanel::SNodePanel()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039463)

<a id="sym-1040736"></a>

## SNodePanel::OnArrangeChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 831 · prototype

```
UE_API void SNodePanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039464)

Комментарий исходника

```
SPanel interface
```

<a id="sym-1040737"></a>

## SNodePanel::ComputeDesiredSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 832 · prototype

```
UE_API FVector2D SNodePanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039468)

<a id="sym-1040738"></a>

## SNodePanel::GetChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 835 · prototype

```
UE_API FChildren * SNodePanel::GetChildren()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039469)

<a id="sym-1040739"></a>

## SNodePanel::Tick

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 839 · prototype

```
UE_API void SNodePanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039492)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1040740"></a>

## SNodePanel::OnMouseButtonDown

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 840 · prototype

```
UE_API FReply SNodePanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039493)

<a id="sym-1040741"></a>

## SNodePanel::OnMouseButtonUp

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 841 · prototype

```
UE_API FReply SNodePanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039496)

<a id="sym-1040742"></a>

## SNodePanel::OnMouseCaptureLost

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 842 · prototype

```
UE_API void SNodePanel::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039497)

<a id="sym-1040743"></a>

## SNodePanel::OnMouseMove

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 843 · prototype

```
UE_API FReply SNodePanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039495)

<a id="sym-1040744"></a>

## SNodePanel::OnMouseWheel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 844 · prototype

```
UE_API FReply SNodePanel::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039498)

<a id="sym-1040745"></a>

## SNodePanel::OnCursorQuery

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 845 · prototype

```
UE_API FCursorReply SNodePanel::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039499)

<a id="sym-1040746"></a>

## SNodePanel::OnKeyDown

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 846 · prototype

```
UE_API FReply SNodePanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039500)

<a id="sym-1040747"></a>

## SNodePanel::OnKeyUp

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 847 · prototype

```
UE_API FReply SNodePanel::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039501)

<a id="sym-1040748"></a>

## SNodePanel::OnFocusLost

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 848 · prototype

```
UE_API void SNodePanel::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039502)

<a id="sym-1040749"></a>

## SNodePanel::OnTouchGesture

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 849 · prototype

```
UE_API FReply SNodePanel::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039503)

<a id="sym-1040750"></a>

## SNodePanel::OnTouchEnded

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 850 · prototype

```
UE_API FReply SNodePanel::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039504)

<a id="sym-1040751"></a>

## SNodePanel::GetRelativeLayoutScale

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 851 · prototype

```
UE_API float SNodePanel::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039505)

<a id="sym-1040752"></a>

## SNodePanel::Contains

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 861 · prototype

```
UE_API bool SNodePanel::Contains(UObject * Node) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039516)

Комментарий исходника

```
Is the given node being observed by a widget in this panel?

@param Node   The node to look for.

@return True if the node is being observed by some widget in this panel; false otherwise.
```

<a id="sym-1040753"></a>

## SNodePanel::GetZoomAmount

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 864 · prototype

```
UE_API float SNodePanel::GetZoomAmount() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039473)

Комментарий исходника

```
@retun the zoom amount; e.g. a value of 0.25f results in quarter-sized nodes
```

<a id="sym-1040754"></a>

## SNodePanel::GetZoomText

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 866 · prototype

```
UE_API FText SNodePanel::GetZoomText() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039474)

Комментарий исходника

```
@return Zoom level as a pretty string
```

<a id="sym-1040755"></a>

## SNodePanel::GetZoomTextColorAndOpacity

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 867 · prototype

```
UE_API FSlateColor SNodePanel::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039475)

<a id="sym-1040756"></a>

## SNodePanel::GetViewOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 870 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SNodePanel::GetViewOffset() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039476)

Комментарий исходника

```
@return the view offset in graph space
```

<a id="sym-1040757"></a>

## SNodePanel::SetViewOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 873 · function

```
void SNodePanel::SetViewOffset(const UE::Slate::FDeprecateVector2DResult & InViewOffset)
```

Передаёт управление ViewOffsetAttribute.Assign с аргументами *this, InViewOffset. Сам вызов записан как отдельная инструкция.

AST · строки 873–873

```
873 Вызывает ViewOffsetAttribute.Assign(*this, InViewOffset)
```

<a id="sym-1040758"></a>

## SNodePanel::GetZoomTargetRect

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 882 · prototype

```
UE_API bool SNodePanel::GetZoomTargetRect(FVector2D & TopLeft,FVector2D & BottomRight) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039477)

Комментарий исходника

```
when a panel is scrolling/zooming to a target, this can be called to get it's destination
@param TopLeft top left corner of the destination
@param BottomRight bottom right corner of the destination
@return true if there's a scrolling/zooming target and false if there is no destination
```

<a id="sym-1040759"></a>

## SNodePanel::GetZoomTargetRect

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 883 · prototype

```
UE_API bool SNodePanel::GetZoomTargetRect(FVector2f & TopLeft,FVector2f & BottomRight) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039478)

<a id="sym-1040760"></a>

## SNodePanel::GetZoomLevel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 886 · function

```
int32 SNodePanel::GetZoomLevel() const
```

AST · строки 886–886

```
886 Возвращает ZoomLevel
```

<a id="sym-1040761"></a>

## SNodePanel::SetZoomLevel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 889 · prototype

```
UE_API void SNodePanel::SetZoomLevel(int32 InZoomLevel)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039535)

Комментарий исходника

```
Sets the current zoom level
```

<a id="sym-1040762"></a>

## SNodePanel::GetViewBookmarkId

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 892 · function

```
const FGuid & SNodePanel::GetViewBookmarkId() const
```

Границы Ctags · строки 892–892

```
892 Возвращает CurrentBookmarkGuid
```

<a id="sym-1040763"></a>

## SNodePanel::PanelCoordToGraphCoord

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 895 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SNodePanel::PanelCoordToGraphCoord(const UE::Slate::FDeprecateVector2DParameter & PanelSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039484)

Комментарий исходника

```
Given a coordinate in panel space (i.e. panel widget space), return the same coordinate in graph space while taking zoom and panning into account
```

<a id="sym-1040764"></a>

## SNodePanel::RestoreViewSettings

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 898 · prototype

```
UE_API void SNodePanel::RestoreViewSettings(const UE::Slate::FDeprecateVector2DParameter & InViewOffset,float InZoomAmount,const FGuid & InBookmarkGuid=FGuid ())
```

[Разбор связанной реализации](symbols-1040.md#sym-1039517)

Комментарий исходника

```
Restore the graph panel to the supplied view offset/zoom. Also, optionally set the current bookmark ID.
```

<a id="sym-1040765"></a>

## SNodePanel::GetSnapGridSize

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 901 · prototype

```
UE_API uint32 SNodePanel::GetSnapGridSize()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039518)

Комментарий исходника

```
Get the grid snap size
```

<a id="sym-1040766"></a>

## SNodePanel::ZoomToFit

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 907 · prototype

```
UE_API void SNodePanel::ZoomToFit(bool bOnlySelection)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039532)

Комментарий исходника

```
Zooms out to fit either all nodes or only the selected ones.
@param bOnlySelection Whether to zoom to fit around only the current selection (if false, will zoom to the extents of all nodes)
```

<a id="sym-1040767"></a>

## SNodePanel::GetBoundsForSelectedNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 911 · prototype

```
UE_API bool SNodePanel::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding=0.0f)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039536)

Комментарий исходника

```
Get the bounding area for the currently selected nodes 
@return false if nothing is selected
```

<a id="sym-1040768"></a>

## SNodePanel::GetPastePosition

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 914 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SNodePanel::GetPastePosition() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039537)

Комментарий исходника

```
@return the position where where nodes should be pasted (i.e. from the clipboard)
```

<a id="sym-1040769"></a>

## SNodePanel::RequestDeferredPan

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 917 · prototype

```
UE_API void SNodePanel::RequestDeferredPan(const UE::Slate::FDeprecateVector2DParameter & TargetPosition)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039482)

Комментарий исходника

```
Ask panel to scroll to location
```

<a id="sym-1040770"></a>

## SNodePanel::HasDeferredObjectFocus

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 920 · prototype

```
UE_API bool SNodePanel::HasDeferredObjectFocus() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039538)

Комментарий исходника

```
If it is focusing on a particular object
```

<a id="sym-1040771"></a>

## SNodePanel::HasDeferredZoomDestination

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 923 · prototype

```
UE_API bool SNodePanel::HasDeferredZoomDestination() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039539)

Комментарий исходника

```
Query whether this graph is about to start panning/zooming towards a destination
```

<a id="sym-1040772"></a>

## SNodePanel::FinalizeNodeMovements

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 926 · prototype

```
UE_API void SNodePanel::FinalizeNodeMovements()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039540)

Комментарий исходника

```
Commit transactions for any node movements
```

<a id="sym-1040773"></a>

## SNodePanel::GetCurrentLOD

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 929 · function

```
EGraphRenderingLOD::Type SNodePanel::GetCurrentLOD() const
```

AST · строки 929–929

```
929 Возвращает CurrentLOD
```

<a id="sym-1040774"></a>

## SNodePanel::HasMoved

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 932 · prototype

```
UE_API bool SNodePanel::HasMoved() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039545)

Комментарий исходника

```
Returns if the panel has been panned or zoomed since the last update
```

<a id="sym-1040775"></a>

## SNodePanel::GetAllChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 936 · prototype

```
UE_API FChildren * SNodePanel::GetAllChildren()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039470)

Комментарий исходника

```
Returns only the visible children as this is the function called by the invalidation system
```

<a id="sym-1040776"></a>

## SNodePanel::GetVisibleChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 939 · prototype

```
UE_API FChildren * SNodePanel::GetVisibleChildren()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039471)

Комментарий исходника

```
Returns all the visible panel children
```

<a id="sym-1040777"></a>

## SNodePanel::GetManagedChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 940 · prototype

```
UE_API FChildren * SNodePanel::GetManagedChildren()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039472)

<a id="sym-1040778"></a>

## SNodePanel::Construct

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 944 · prototype

```
UE_API void SNodePanel::Construct()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039479)

Комментарий исходника

```
Initialize members
```

<a id="sym-1040779"></a>

## SNodePanel::ZoomToTarget

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 951 · prototype

```
UE_API void SNodePanel::ZoomToTarget(const FVector2f & TopLeft,const FVector2f & BottomRight)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039533)

Комментарий исходника

```
Zooms to the specified target rect
@param TopLeft The top left corner of the target rect
@param BottomRight The bottom right corner of the target rect
```

<a id="sym-1040780"></a>

## SNodePanel::UpdateViewOffset

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 954 · prototype

```
UE_API void SNodePanel::UpdateViewOffset(const FGeometry & MyGeometry,const FVector2f & TargetPosition)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039481)

Комментарий исходника

```
Update the new view offset location
```

<a id="sym-1040781"></a>

## SNodePanel::ComputeEdgePanAmount

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 957 · prototype

```
UE_API FVector2f SNodePanel::ComputeEdgePanAmount(const FGeometry & MyGeometry,const FVector2f & MouseEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039480)

Комментарий исходника

```
Compute much panel needs to change to pan to location
```

<a id="sym-1040782"></a>

## SNodePanel::GraphCoordToPanelCoord

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 960 · prototype

```
UE_API FVector2f SNodePanel::GraphCoordToPanelCoord(const UE::Slate::FDeprecateVector2DParameter & GraphSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039483)

Комментарий исходника

```
Given a coordinate in graph space (e.g. a node's position), return the same coordinate in widget space while taking zoom and panning into account
```

<a id="sym-1040783"></a>

## SNodePanel::PanelRectToGraphRect

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 963 · prototype

```
UE_API FSlateRect SNodePanel::PanelRectToGraphRect(const FSlateRect & PanelSpaceRect) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039485)

Комментарий исходника

```
Given a rectangle in panel space, return a rectangle in graph space.
```

<a id="sym-1040784"></a>

## SNodePanel::OnBeginNodeInteraction

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 971 · prototype

```
UE_API void SNodePanel::OnBeginNodeInteraction(const TSharedRef<SNode> & InNodeToDrag,const FVector2D & GrabOffset)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039486)

Комментарий исходника

```
Lets the CanvasPanel know that the user is interacting with a node.

@param InNodeToDrag   The node that the user wants to drag
@param GrabOffset     Where within the node the user grabbed relative to split between inputs and outputs.
```

<a id="sym-1040785"></a>

## SNodePanel::OnBeginNodeInteraction

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 972 · prototype

```
UE_API void SNodePanel::OnBeginNodeInteraction(const TSharedRef<SNode> & InNodeToDrag,const FVector2f & GrabOffset)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039487)

<a id="sym-1040786"></a>

## SNodePanel::OnEndNodeInteraction

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 979 · prototype

```
UE_API void SNodePanel::OnEndNodeInteraction(const TSharedRef<SNode> & InNodeToDrag)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039488)

Комментарий исходника

```
Lets the CanvasPanel know that the user has ended interacting with a node.

@param InNodeToDrag   The node that the user was to dragging
```

<a id="sym-1040787"></a>

## SNodePanel::FindNodesAffectedByMarquee

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 982 · prototype

```
UE_API void SNodePanel::FindNodesAffectedByMarquee(FGraphPanelSelectionSet & OutAffectedNodes) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039506)

Комментарий исходника

```
Figure out which nodes intersect the marquee rectangle
```

<a id="sym-1040788"></a>

## SNodePanel::ApplyMarqueeSelection

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 991 · prototype

```
UE_API void SNodePanel::ApplyMarqueeSelection(const FMarqueeOperation & InMarquee,const FGraphPanelSelectionSet & CurrentSelection,TSet<TObjectPtr<UObject>> & OutNewSelection)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039509)

Комментарий исходника

```
Apply the marquee operation to the current selection

@param InMarquee            The marquee operation to apply.
@param CurrentSelection     The selection before the marquee operation.
@param OutNewSelection      The selection resulting from Marquee being applied to CurrentSelection.
```

<a id="sym-1040789"></a>

## SNodePanel::SelectAndCenterObject

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 999 · prototype

```
UE_API void SNodePanel::SelectAndCenterObject(const UObject * ObjectToSelect,bool bCenter)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039510)

Комментарий исходника

```
On the next tick, centers and selects the widget associated with the object if it exists

@param ObjectToSelect	The object to select, and potentially center on
@param bCenter			Whether or not to center the graph node
```

<a id="sym-1040790"></a>

## SNodePanel::CenterObject

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1006 · prototype

```
UE_API void SNodePanel::CenterObject(const UObject * ObjectToCenter)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039511)

Комментарий исходника

```
On the next tick, centers the widget associated with the object if it exists

@param ObjectToCenter	The object to center
```

<a id="sym-1040791"></a>

## SNodePanel::AddGraphNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1009 · prototype

```
UE_API void SNodePanel::AddGraphNode(const TSharedRef<SNode> & NodeToAdd)
```

Комментарий исходника

```
Add a slot to the CanvasPanel dynamically
```

<a id="sym-1040792"></a>

## SNodePanel::RemoveAllNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1012 · prototype

```
UE_API void SNodePanel::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039513)

Комментарий исходника

```
Remove all nodes from the panel
```

<a id="sym-1040793"></a>

## SNodePanel::PopulateVisibleChildren

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1015 · prototype

```
UE_API void SNodePanel::PopulateVisibleChildren(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039514)

Комментарий исходника

```
Populate visibile children array
```

<a id="sym-1040794"></a>

## SNodePanel::ArrangeChildNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1018 · prototype

```
UE_API void SNodePanel::ArrangeChildNodes(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039465)

Комментарий исходника

```
Arrange child nodes - allows derived classes to supply non-node children in OnArrangeChildren
```

<a id="sym-1040795"></a>

## SNodePanel::PaintBackgroundAsLines

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1021 · prototype

```
UE_API void SNodePanel::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039520)

Комментарий исходника

```
Paint the background as lines
```

<a id="sym-1040796"></a>

## SNodePanel::PaintSurroundSunkenShadow

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1024 · prototype

```
UE_API void SNodePanel::PaintSurroundSunkenShadow(const FSlateBrush * ShadowImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039521)

Комментарий исходника

```
Paint the well shadow (around the perimeter)
```

<a id="sym-1040797"></a>

## SNodePanel::PaintMarquee

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1027 · prototype

```
UE_API void SNodePanel::PaintMarquee(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039522)

Комментарий исходника

```
Paint the marquee selection rectangle
```

<a id="sym-1040798"></a>

## SNodePanel::PaintSoftwareCursor

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1030 · prototype

```
UE_API void SNodePanel::PaintSoftwareCursor(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039523)

Комментарий исходника

```
Paint the software mouse if necessary
```

<a id="sym-1040799"></a>

## SNodePanel::PaintComment

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1033 · prototype

```
UE_API void SNodePanel::PaintComment(const FString & CommentText,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId,const FLinearColor & CommentTinting,float & HeightAboveNode,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039524)

Комментарий исходника

```
Paint a comment bubble
```

<a id="sym-1040800"></a>

## SNodePanel::IsNodeCulled

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1036 · prototype

```
UE_API bool SNodePanel::IsNodeCulled(const TSharedRef<SNode> & Node,const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039525)

Комментарий исходника

```
Determines if a specified node is not visually relevant.
```

<a id="sym-1040801"></a>

## SNodePanel::OnSummonContextMenu

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1043 · function

```
TSharedPtr<SWidget> SNodePanel::OnSummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1043–1043

```
1043 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1040802"></a>

## SNodePanel::OnHandleLeftMouseRelease

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1044 · function

```
bool SNodePanel::OnHandleLeftMouseRelease(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1044–1044

```
1044 Возвращает false
```

<a id="sym-1040803"></a>

## SNodePanel::GetBoundsForNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1051 · prototype

```
UE_API bool SNodePanel::GetBoundsForNode(const UObject * InNode,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039526)

Комментарий исходника

```
Get the bounds of the given node
@return True if successful
```

<a id="sym-1040804"></a>

## SNodePanel::GetBoundsForNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1052 · prototype

```
UE_API bool SNodePanel::GetBoundsForNode(const UObject * InNode,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039527)

<a id="sym-1040805"></a>

## SNodePanel::GetBoundsForNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1060 · prototype

```
UE_API bool SNodePanel::GetBoundsForNodes(bool bSelectionSetOnly,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039528)

Комментарий исходника

```
Get the bounds of the selected nodes 
@param bSelectionSetOnly If true, limits the query to just the selected nodes.  Otherwise it does all nodes.
@return True if successful
```

<a id="sym-1040806"></a>

## SNodePanel::GetBoundsForNodes

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1061 · prototype

```
UE_API bool SNodePanel::GetBoundsForNodes(bool bSelectionSetOnly,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding=0.0f) const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039529)

<a id="sym-1040807"></a>

## SNodePanel::ScrollToLocation

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1067 · prototype

```
UE_API bool SNodePanel::ScrollToLocation(const FGeometry & MyGeometry,FVector2f DesiredCenterPosition,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039530)

Комментарий исходника

```
Scroll the view to the desired location 
@return true when the desired location is reached
```

<a id="sym-1040808"></a>

## SNodePanel::ZoomToLocation

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1073 · prototype

```
UE_API bool SNodePanel::ZoomToLocation(const FVector2f & CurrentSizeWithoutZoom,const FVector2f & DesiredSize,bool bDoneScrolling)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039531)

Комментарий исходника

```
Zoom to fit the desired size 
@return true when zoom fade has completed & fits the desired size
```

<a id="sym-1040809"></a>

## SNodePanel::ChangeZoomLevel

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1078 · prototype

```
UE_API void SNodePanel::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2f & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039534)

Комментарий исходника

```
Change zoom level by the specified zoom level delta, about the specified origin.
```

<a id="sym-1040810"></a>

## SNodePanel::PostChangedZoom

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1081 · prototype

```
UE_API void SNodePanel::PostChangedZoom()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039541)

Комментарий исходника

```
Should be called whenever the zoom level has changed
```

<a id="sym-1040811"></a>

## SNodePanel::RequestZoomToFit

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1084 · prototype

```
UE_API void SNodePanel::RequestZoomToFit()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039542)

Комментарий исходника

```
Fires up a per-tick function to zoom the graph to fit
```

<a id="sym-1040812"></a>

## SNodePanel::CancelZoomToFit

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1087 · prototype

```
UE_API void SNodePanel::CancelZoomToFit()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039543)

Комментарий исходника

```
Cancels any active zoom-to-fit action
```

<a id="sym-1040813"></a>

## SNodePanel::OnSelectionChanged

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1090 · prototype

```
UE_API void SNodePanel::OnSelectionChanged(const TSet<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039544)

Комментарий исходника

```
Called when the graph selection changed
```

<a id="sym-1040814"></a>

## SNodePanel::SetZoomLevelsContainer

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1096 · function

```
void SNodePanel::SetZoomLevelsContainer()
```

AST · строки 1096–1099

```
1098 Вызывает SetZoomLevelsContainer(MakeShared<T>())
```

<a id="sym-1040815"></a>

## SNodePanel::SetZoomLevelsContainer

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1101 · function

```
void SNodePanel::SetZoomLevelsContainer(const TSharedPtr<FZoomLevelsContainer> & InZoomLevels)
```

AST · строки 1101–1107

```
1103 Записывает в ZoomLevels значение InZoomLevels
1104 Записывает в OldZoomAmount значение InZoomLevels->GetZoomAmount(ZoomLevel)
1105 Записывает в ZoomLevel значение PreviousZoomLevel = InZoomLevels->GetNearestZoomLevel(OldZoomAmount)
1106 Вызывает PostChangedZoom()
```

<a id="sym-1040816"></a>

## SNodePanel::GetZoomLevels

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1109 · function

```
const TSharedPtr<FZoomLevelsContainer> & SNodePanel::GetZoomLevels() const
```

Границы Ctags · строки 1109–1109

```
1109 Возвращает ZoomLevels
```

<a id="sym-1040817"></a>

## SNodePanel::SetCurrentHoveredNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1111 · function

```
void SNodePanel::SetCurrentHoveredNode(UObject * InNode)
```

Выполняет присваивание CurrentHoveredNode из InNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1111–1111

```
1111 Записывает в CurrentHoveredNode значение InNode
```

<a id="sym-1040818"></a>

## SNodePanel::GetCurrentHoveredNode

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1112 · function

```
UObject * SNodePanel::GetCurrentHoveredNode()
```

AST · строки 1112–1112

```
1112 Возвращает CurrentHoveredNode
```

<a id="sym-1040819"></a>

## SNodePanel::SetIsEditable

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1115 · function

```
void SNodePanel::SetIsEditable(TAttribute<bool> InIsEditableAttribute)
```

AST · строки 1115–1115

```
1115 Вызывает IsEditableAttribute.Assign(*this, MoveTemp(InIsEditableAttribute))
```

<a id="sym-1040820"></a>

## SNodePanel::GetIsEditable

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1116 · function

```
bool SNodePanel::GetIsEditable() const
```

Возвращает результат IsEditableAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1116

```
1116 Возвращает IsEditableAttribute.Get()
```

<a id="sym-1040821"></a>

## SNodePanel::GetIsEditableAttribute

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1117 · function

```
TSlateAttributeRef<bool> SNodePanel::GetIsEditableAttribute() const
```

AST · строки 1117–1120

```
1119 Возвращает TSlateAttributeRef<bool>{SharedThis(this), IsEditableAttribute}
```

<a id="sym-1040822"></a>

## SNodePanel::GetViewOffsetAttribute

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1122 · function

```
TSlateAttributeRef<FVector2f> SNodePanel::GetViewOffsetAttribute() const
```

AST · строки 1122–1125

```
1124 Возвращает TSlateAttributeRef<FVector2f>{SharedThis(this), ViewOffsetAttribute}
```

<a id="sym-1040823"></a>

## SNodePanel::GetSnappingManager

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1267 · prototype

```
struct:FNodeSnappingManager * SNodePanel::GetSnappingManager()
```

[Разбор связанной реализации](symbols-1040.md#sym-1039489)

<a id="sym-1040824"></a>

## SNodePanel::GetSnappingManager

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1268 · prototype

```
const struct FNodeSnappingManager * SNodePanel::GetSnappingManager() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039490)

<a id="sym-1040825"></a>

## SNodePanel::HandleZoomToFit

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1272 · prototype

```
UE_API EActiveTimerReturnType SNodePanel::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039491)

Комментарий исходника

```
Active timer that handles deferred zooming until the target zoom is reached
```

<a id="sym-1040826"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/SNodePanel.h, строка 1295 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1295–1295

```
1295 Возвращает true
```

<a id="sym-1040827"></a>

## FMetaSettingGatherer::FMetaSettingGatherer

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 54 · function

```
FMetaSettingGatherer::FMetaSettingGatherer()
```

AST · строки 54–58

```
55 Инициализирует — : bReadOnly(false) , bIncludeUnmodifiedProperties(false)
57 Пустое тело функции.
```

<a id="sym-1040828"></a>

## FMetaSettingGatherer::AddEntry

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 60 · function

```
void FMetaSettingGatherer::AddEntry(UObject * SettingsObject,FProperty * Property,FText NewValue,bool bModified)
```

AST · строки 60–86

```
62 Если (bModified || bIncludeUnmodifiedProperties)
64   Объявляет — FTextBuilder& SettingsDescriptionBuffer = DescriptionBuffers.FindOrAdd(SettingsObject);
66   Если (!bReadOnly)
68     Объявляет — FPropertyChangedEvent ChangeEvent(Property, EPropertyChangeType::ValueSet);
69     Вызывает SettingsObject->PostEditChangeProperty(ChangeEvent)
71   Иначе
73     Объявляет — FText SettingDisplayName = Property->GetDisplayNameText();
75     Объявляет — FFormatNamedArguments Args;
76     Вызывает Args.Add(TEXT("SettingName"), SettingDisplayName)
77     Вызывает Args.Add(TEXT("SettingValue"), NewValue)
79     Объявляет — FText FormatString = bModified ? LOCTEXT("MetaSettingDisplayStringModified", "{SettingName} is {SettingValue} <HardwareTargets.Strong>(modified)</>") : LOCTEXT("MetaSettingDisplayStringUnmodified", "{SettingName} is {SettingValue}");
83     Вызывает SettingsDescriptionBuffer.AppendLine(FText::Format(FormatString, Args))
```

<a id="sym-1040829"></a>

## FMetaSettingGatherer::ValueToString

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 89 · prototype

```
FText FMetaSettingGatherer::ValueToString(ValueType Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1040830"></a>

## FMetaSettingGatherer::Finalize

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 91 · function

```
bool FMetaSettingGatherer::Finalize()
```

AST · строки 91–108

```
93 Вызывает check(!bReadOnly)
95 Объявляет — bool bSuccess = true;
96 Перебор — for (auto& Pair : DescriptionBuffers)
98   Объявляет — const FString Filename = Pair.Key->GetDefaultConfigFilename();
99   Объявляет — const FDateTime BeforeTime = IFileManager::Get().GetTimeStamp(*Filename);
101   Вызывает Pair.Key->TryUpdateDefaultConfigFile()
103   Объявляет — const FDateTime AfterTime = IFileManager::Get().GetTimeStamp(*Filename);
104   Записывает в bSuccess значение BeforeTime != AfterTime && bSuccess
107 Возвращает bSuccess
```

<a id="sym-1040831"></a>

## FMetaSettingGatherer::ValueToString

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 113 · function

```
FText FMetaSettingGatherer::ValueToString(bool Value)
```

AST · строки 113–116

```
115 Возвращает Value ? LOCTEXT("BoolEnabled", "enabled") : LOCTEXT("BoolDisabled", "disabled")
```

<a id="sym-1040832"></a>

## FMetaSettingGatherer::ValueToString

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 119 · function

```
FText FMetaSettingGatherer::ValueToString(EAntiAliasingMethod Value)
```

AST · строки 119–138

```
121 Выбор ветви — switch (Value)
123   Ветка AAM_None
124     Возвращает LOCTEXT("AA_None", "None")
125   Ветка AAM_FXAA
126     Возвращает LOCTEXT("AA_FXAA", "Fast Approximate Anti-Aliasing (FXAA)")
127   Ветка AAM_TemporalAA
128     Возвращает LOCTEXT("AA_TemporalAA", "Temporal Anti-Aliasing (TAA)")
129   Ветка AAM_MSAA
130     Возвращает LOCTEXT("AA_MSAA", "Multisample Anti-Aliasing (MSAA)")
131   Ветка AAM_TSR
132     Возвращает LOCTEXT("AAM_TSR", "Temporal Super-Resolution (TSR)")
133   Ветка AAM_SMAA
134     Возвращает LOCTEXT("AA_SMAA", "Subpixel Morphological Anti-Aliasing (SMAA)")
135   Ветка default
136     Возвращает FText::AsNumber((int32)Value)
```

<a id="sym-1040833"></a>

## FHardwareTargetingModule::StartupModule

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 162 · prototype

```
void FHardwareTargetingModule::StartupModule()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040840)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-1040834"></a>

## FHardwareTargetingModule::ShutdownModule

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 163 · prototype

```
void FHardwareTargetingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040841)

<a id="sym-1040835"></a>

## FHardwareTargetingModule::ApplyHardwareTargetingSettings

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 167 · prototype

```
void FHardwareTargetingModule::ApplyHardwareTargetingSettings()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040844)

Комментарий исходника

```
IHardwareTargetingModule interface
```

<a id="sym-1040836"></a>

## FHardwareTargetingModule::GetPendingSettingsChanges

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 168 · prototype

```
TArray<FModifiedDefaultConfig> FHardwareTargetingModule::GetPendingSettingsChanges()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040842)

<a id="sym-1040837"></a>

## FHardwareTargetingModule::MakeHardwareClassTargetCombo

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 169 · prototype

```
TSharedRef<SWidget> FHardwareTargetingModule::MakeHardwareClassTargetCombo(FOnHardwareClassChanged OnChanged,TAttribute<EHardwareClass> SelectedEnum)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040845)

<a id="sym-1040838"></a>

## FHardwareTargetingModule::MakeGraphicsPresetTargetCombo

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 170 · prototype

```
TSharedRef<SWidget> FHardwareTargetingModule::MakeGraphicsPresetTargetCombo(FOnGraphicsPresetChanged OnChanged,TAttribute<EGraphicsPreset> SelectedEnum)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040848)

<a id="sym-1040839"></a>

## FHardwareTargetingModule::GatherSettings

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 174 · prototype

```
void FHardwareTargetingModule::GatherSettings(FMetaSettingGatherer & Builder)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040843)

<a id="sym-1040840"></a>

## FHardwareTargetingModule::StartupModule

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 177 · function

```
void FHardwareTargetingModule::StartupModule()
```

AST · строки 177–192

```
179 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
181 Если (SettingsModule != nullptr)
183   Вызывает SettingsModule->RegisterSettings("Project", "Project", "HardwareTargeting", LOCTEXT("HardwareTargetingSettingsName", "Target Hardware"), LOCTEXT("HardwareTargetingSettingsDescription", "Options for choosing which class of hardware to target"), GetMutableDefault<UHardwareTargetingSettings>() )
191 Вызывает ApplyHardwareTargetingSettings()
```

<a id="sym-1040841"></a>

## FHardwareTargetingModule::ShutdownModule

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 194 · function

```
void FHardwareTargetingModule::ShutdownModule()
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-1040842"></a>

## FHardwareTargetingModule::GetPendingSettingsChanges

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 198 · function

```
TArray<FModifiedDefaultConfig> FHardwareTargetingModule::GetPendingSettingsChanges()
```

AST · строки 198–217

```
201 Объявляет — FMetaSettingGatherer Gatherer;
202 Записывает в Gatherer.bReadOnly значение true
203 Записывает в Gatherer.bIncludeUnmodifiedProperties значение true
204 Вызывает GatherSettings(Gatherer)
206 Объявляет — TArray<FModifiedDefaultConfig> OutArray;
207 Перебор — for (auto& Pair : Gatherer.DescriptionBuffers)
209   Объявляет — FModifiedDefaultConfig ModifiedConfig;
210   Записывает в ModifiedConfig.SettingsObject значение Pair.Key
211   Записывает в ModifiedConfig.Description значение Pair.Value.ToText()
212   Записывает в ModifiedConfig.CategoryHeading значение Gatherer.CategoryNames.FindChecked(Pair.Key)
214   Вызывает OutArray.Add(ModifiedConfig)
216 Возвращает OutArray
```

<a id="sym-1040843"></a>

## FHardwareTargetingModule::GatherSettings

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 219 · function

```
void FHardwareTargetingModule::GatherSettings(FMetaSettingGatherer & Builder)
```

AST · строки 219–272

```
221 Объявляет — UHardwareTargetingSettings* Settings = GetMutableDefault<UHardwareTargetingSettings>();
224 Если (Builder.bReadOnly)
227   Вызывает Builder.CategoryNames.Add(GetMutableDefault<URendererSettings>(), LOCTEXT("RenderingCategoryHeader", "Engine - Rendering"))
228   Вызывает Builder.CategoryNames.Add(GetMutableDefault<UInputSettings>(), LOCTEXT("InputCategoryHeader", "Engine - Input"))
229   Вызывает Builder.CategoryNames.Add(GetMutableDefault<UGameMapsSettings>(), LOCTEXT("MapsAndModesCategoryHeader", "Project - Maps & Modes"))
230   Вызывает Builder.CategoryNames.Add(GetMutableDefault<ULevelEditor2DSettings>(), LOCTEXT("EditorSettings2D", "Editor - 2D"))
231   Вызывает Builder.CategoryNames.Add(GetMutableDefault<USlateSettings>(), LOCTEXT("SlateCategoryHeader", "Slate"))
235 Объявляет — const bool bLowEndMobile = (Settings->TargetedHardwareClass == EHardwareClass::Mobile) && (Settings->DefaultGraphicsPerformance == EGraphicsPreset::Scalable);
236 Объявляет — const bool bAnyMobile = (Settings->TargetedHardwareClass == EHardwareClass::Mobile);
237 Объявляет — const bool bHighEndMobile = (Settings->TargetedHardwareClass == EHardwareClass::Mobile) && (Settings->DefaultGraphicsPerformance == EGraphicsPreset::Maximum);
238 Объявляет — const bool bAnyPC = (Settings->TargetedHardwareClass == EHardwareClass::Desktop);
239 Объявляет — const bool bHighEndPC = (Settings->TargetedHardwareClass == EHardwareClass::Desktop) && (Settings->DefaultGraphicsPerformance == EGraphicsPreset::Maximum);
240 Объявляет — const bool bAnyScalable = Settings->DefaultGraphicsPerformance == EGraphicsPreset::Scalable;
244 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bDefaultFeatureBloom, !bLowEndMobile)
247 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bSeparateTranslucency, !bAnyMobile)
250 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bDefaultFeatureMotionBlur, bHighEndPC)
251 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bDefaultFeatureAutoExposure, bHighEndPC)
252 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bDefaultFeatureAmbientOcclusion, bAnyPC)
255 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, bDefaultFeatureLensFlare, false)
260 Вызывает UE_META_SETTING_ENTRY(Builder, URendererSettings, DefaultFeatureAntiAliasing, bHighEndPC ? AAM_TSR : AAM_None)
265 Вызывает UE_META_SETTING_ENTRY(Builder, UGameMapsSettings, bUseSplitscreen, bAnyPC)
270 Вызывает UE_META_SETTING_ENTRY(Builder, USlateSettings, bExplicitCanvasChildZOrder, bAnyMobile)
```

<a id="sym-1040844"></a>

## FHardwareTargetingModule::ApplyHardwareTargetingSettings

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 274 · function

```
void FHardwareTargetingModule::ApplyHardwareTargetingSettings()
```

AST · строки 274–296

```
276 Объявляет — UHardwareTargetingSettings* Settings = GetMutableDefault<UHardwareTargetingSettings>();
279 Если (Settings->HasPendingChanges())
282   Объявляет — FMetaSettingGatherer Builder;
283   Записывает в Builder.bReadOnly значение false
284   Вызывает GatherSettings(Builder)
286   Объявляет — const bool bSuccess = Builder.Finalize();
289   Если (bSuccess)
291     Записывает в Settings->AppliedTargetedHardwareClass значение Settings->TargetedHardwareClass
292     Записывает в Settings->AppliedDefaultGraphicsPerformance значение Settings->DefaultGraphicsPerformance
293     Вызывает Settings->TryUpdateDefaultConfigFile()
```

<a id="sym-1040845"></a>

## FHardwareTargetingModule::MakeHardwareClassTargetCombo

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 298 · function

```
TSharedRef<SWidget> FHardwareTargetingModule::MakeHardwareClassTargetCombo(FOnHardwareClassChanged OnChanged,TAttribute<EHardwareClass> SelectedEnum)
```

AST · строки 298–311

```
300 Объявляет — const UEnum* HardwareClassEnum = StaticEnum<EHardwareClass>();
302 Возвращает SNew(SEnumComboBox, HardwareClassEnum) .ContentPadding(FMargin(4.0f, 0.0f)) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("HardwareClassTooltip", "Choose the overall class of hardware to target (desktop/console or mobile/tablet)."), NULL, TEXT("Shared/Editor/Settings/TargetHardware"), TEXT("HardwareClass"))) .OnEnumSelectionChanged_Lambda([OnChanged](int32 NewSelection, ESelectInfo::Type) { OnChanged.ExecuteIfBound(static_cast<EHardwareClass>(NewSelection)); }) .CurrentValue_Lambda([SelectedEnum]() { return static_cast<int32>(SelectedEnum.Get()); })
```

<a id="sym-1040846"></a>

## FHardwareTargetingModule::MakeHardwareClassTargetCombo::__anonb046c7f10102

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 306 · function

```
FHardwareTargetingModule::MakeHardwareClassTargetCombo::__anonb046c7f10102(int32 NewSelection, ESelectInfo::Type)
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [OnChanged]
306 Вызывает OnChanged.ExecuteIfBound(static_cast<EHardwareClass>(NewSelection))
```

<a id="sym-1040847"></a>

## FHardwareTargetingModule::MakeHardwareClassTargetCombo::__anonb046c7f10202

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 307 · function

```
FHardwareTargetingModule::MakeHardwareClassTargetCombo::__anonb046c7f10202()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [SelectedEnum]
307 Возвращает static_cast<int32>(SelectedEnum.Get())
```

<a id="sym-1040848"></a>

## FHardwareTargetingModule::MakeGraphicsPresetTargetCombo

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 313 · function

```
TSharedRef<SWidget> FHardwareTargetingModule::MakeGraphicsPresetTargetCombo(FOnGraphicsPresetChanged OnChanged,TAttribute<EGraphicsPreset> SelectedEnum)
```

AST · строки 313–323

```
315 Объявляет — const UEnum* GraphicsPresetEnum = StaticEnum<EGraphicsPreset>();
317 Возвращает SNew(SEnumComboBox, GraphicsPresetEnum) .ContentPadding(FMargin(4.0f, 0.0f)) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("GraphicsPresetTooltip", "Choose the graphical level to target (high-end only or scalable from low-end on up)."), NULL, TEXT("Shared/Editor/Settings/TargetHardware"), TEXT("GraphicalLevel"))) .OnEnumSelectionChanged_Lambda([OnChanged](int32 NewSelection, ESelectInfo::Type) { OnChanged.ExecuteIfBound(static_cast<EGraphicsPreset>(NewSelection)); }) .CurrentValue_Lambda([SelectedEnum]() { return static_cast<int32>(SelectedEnum.Get()); })
```

<a id="sym-1040849"></a>

## FHardwareTargetingModule::MakeGraphicsPresetTargetCombo::__anonb046c7f10302

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 321 · function

```
FHardwareTargetingModule::MakeGraphicsPresetTargetCombo::__anonb046c7f10302(int32 NewSelection, ESelectInfo::Type)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [OnChanged]
321 Вызывает OnChanged.ExecuteIfBound(static_cast<EGraphicsPreset>(NewSelection))
```

<a id="sym-1040850"></a>

## FHardwareTargetingModule::MakeGraphicsPresetTargetCombo::__anonb046c7f10402

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 322 · function

```
FHardwareTargetingModule::MakeGraphicsPresetTargetCombo::__anonb046c7f10402()
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — [SelectedEnum]
322 Возвращает static_cast<int32>(SelectedEnum.Get())
```

<a id="sym-1040851"></a>

## IHardwareTargetingModule::Get

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 325 · function

```
IHardwareTargetingModule & IHardwareTargetingModule::Get()
```

Границы Ctags · строки 325–329

```
327 Объявляет — static FHardwareTargetingModule Instance;
328 Возвращает Instance
```

<a id="sym-1040852"></a>

## IMPLEMENT_MODULE

Source/Editor/HardwareTargeting/Private/HardwareTargetingModule.cpp, строка 331 · prototype

```
IMPLEMENT_MODULE(FHardwareTargetingModule,HardwareTargeting)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1040853"></a>

## UHardwareTargetingSettings::UHardwareTargetingSettings

Source/Editor/HardwareTargeting/Private/HardwareTargetingSettings.cpp, строка 8 · function

```
UHardwareTargetingSettings::UHardwareTargetingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer) , TargetedHardwareClass(EHardwareClass::Unspecified) , AppliedTargetedHardwareClass(EHardwareClass::Unspecified) , DefaultGraphicsPerformance(EGraphicsPreset::Unspecified) , AppliedDefaultGraphicsPerformance(EGraphicsPreset::Unspecified)
14 Пустое тело функции.
```

<a id="sym-1040854"></a>

## UHardwareTargetingSettings::HasPendingChanges

Source/Editor/HardwareTargeting/Private/HardwareTargetingSettings.cpp, строка 17 · function

```
bool UHardwareTargetingSettings::HasPendingChanges() const
```

AST · строки 17–25

```
19 Если (TargetedHardwareClass == EHardwareClass::Unspecified || DefaultGraphicsPerformance == EGraphicsPreset::Unspecified)
21   Возвращает false
24 Возвращает AppliedTargetedHardwareClass != TargetedHardwareClass || AppliedDefaultGraphicsPerformance != DefaultGraphicsPerformance
```

<a id="sym-1040855"></a>

## UHardwareTargetingSettings::PostEditChangeProperty

Source/Editor/HardwareTargeting/Private/HardwareTargetingSettings.cpp, строка 28 · function

```
void UHardwareTargetingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление SettingChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает SettingChangedEvent.Broadcast()
```

<a id="sym-1040856"></a>

## IHardwareTargetingModule::Get

Source/Editor/HardwareTargeting/Public/HardwareTargetingModule.h, строка 41 · prototype

```
IHardwareTargetingModule & IHardwareTargetingModule::Get()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040851)

Комментарий исходника

```
Singleton access to this module
```

<a id="sym-1040857"></a>

## IHardwareTargetingModule::ApplyHardwareTargetingSettings

Source/Editor/HardwareTargeting/Public/HardwareTargetingModule.h, строка 44 · prototype

```
void IHardwareTargetingModule::ApplyHardwareTargetingSettings()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040858"></a>

## IHardwareTargetingModule::GetPendingSettingsChanges

Source/Editor/HardwareTargeting/Public/HardwareTargetingModule.h, строка 47 · prototype

```
TArray<FModifiedDefaultConfig> IHardwareTargetingModule::GetPendingSettingsChanges()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040859"></a>

## IHardwareTargetingModule::MakeHardwareClassTargetCombo

Source/Editor/HardwareTargeting/Public/HardwareTargetingModule.h, строка 50 · prototype

```
TSharedRef<SWidget> IHardwareTargetingModule::MakeHardwareClassTargetCombo(FOnHardwareClassChanged OnChanged,TAttribute<EHardwareClass> SelectedEnum)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040860"></a>

## IHardwareTargetingModule::MakeGraphicsPresetTargetCombo

Source/Editor/HardwareTargeting/Public/HardwareTargetingModule.h, строка 53 · prototype

```
TSharedRef<SWidget> IHardwareTargetingModule::MakeGraphicsPresetTargetCombo(FOnGraphicsPresetChanged OnChanged,TAttribute<EGraphicsPreset> SelectedEnum)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1040861"></a>

## UHardwareTargetingSettings::HasPendingChanges

Source/Editor/HardwareTargeting/Public/HardwareTargetingSettings.h, строка 67 · prototype

```
UE_API bool UHardwareTargetingSettings::HasPendingChanges() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040854)

Комментарий исходника

```
Check if these settings have any pending changes that require action
```

<a id="sym-1040862"></a>

## UHardwareTargetingSettings::DECLARE_EVENT

Source/Editor/HardwareTargeting/Public/HardwareTargetingSettings.h, строка 72 · prototype

```
UHardwareTargetingSettings::DECLARE_EVENT(UHardwareTargetingSettings,FSettingChangedEvent)
```

Явное объявление · строки 72–72

```
Объявляет событие. Аргументы объявления — (UHardwareTargetingSettings,FSettingChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1040863"></a>

## UHardwareTargetingSettings::OnSettingChanged

Source/Editor/HardwareTargeting/Public/HardwareTargetingSettings.h, строка 73 · function

```
FSettingChangedEvent & UHardwareTargetingSettings::OnSettingChanged()
```

Границы Ctags · строки 73–73

```
73 Возвращает SettingChangedEvent
```

<a id="sym-1040864"></a>

## UHardwareTargetingSettings::PostEditChangeProperty

Source/Editor/HardwareTargeting/Public/HardwareTargetingSettings.h, строка 77 · prototype

```
UE_API void UHardwareTargetingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040855)

Комментарий исходника

```
Called when a property on this object is changed
```

<a id="sym-1040865"></a>

## HLODOutliner::SHLODOutliner::SHLODOutliner

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 108 · function

```
HLODOutliner::SHLODOutliner::SHLODOutliner()
```

AST · строки 108–118

```
110 Записывает в bNeedsRefresh значение true
111 Записывает в CurrentWorld значение nullptr
112 Записывает в CurrentWorldSettings значение nullptr
113 Записывает в ForcedLODLevel значение LOD_AUTO
114 Записывает в bArrangeHorizontally значение false
116 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
117 Записывает в HierarchicalLODUtilities значение Module.GetUtilities()
```

<a id="sym-1040866"></a>

## HLODOutliner::SHLODOutliner::~SHLODOutliner

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 120 · function

```
HLODOutliner::SHLODOutliner::~SHLODOutliner()
```

AST · строки 120–135

```
122 Вызывает DeregisterDelegates()
123 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
124 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
126 Вызывает DestroySelectionActors()
127 Записывает в CurrentWorld значение nullptr
128 Вызывает HLODTreeRoot.Empty()
129 Вызывает SelectedNodes.Empty()
130 Вызывает AllNodes.Empty()
131 Вызывает SelectedLODActors.Empty()
132 Вызывает LODLevelBuildFlags.Empty()
133 Вызывает LODLevelActors.Empty()
134 Вызывает PendingActions.Empty()
```

<a id="sym-1040867"></a>

## HLODOutliner::SHLODOutliner::Construct

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 138 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void HLODOutliner::SHLODOutliner::Construct(const FArguments & InArgs)
```

AST · строки 138–375

```
140 Вызывает CreateSettingsView()
143 Записывает в MainContentPanel значение SNew(SVerticalBox)
144 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FColor(166,137,0)) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() -> EVisibility { bool bVisible = !bNeedsRefresh && CurrentWorld.IsValid() && HierarchicalLODUtilities->IsWorldUsedForStreaming(CurrentWorld.Get()); return bVisible ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.WarningIcon")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("HLODDisabledSublevel", "Changing the HLOD settings is disabled for sub-levels")) ] ] ] // Overlay slot for the main HLOD window area + SVerticalBox::Slot() [ MainContentPanel.ToSharedRef() ] ]
189 Вызывает MainContentPanel->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SHLODOutliner::OutlinerEnabled)))
191 Вызывает SettingsView->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([]() -> bool { return !GetDefault<UHierarchicalLODSettings>()->bForceSettingsInAllMaps; })))
193 Операция — MainContentPanel->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 4.0f, 4.0f, 0.0f)) [ CreateMainButtonWidgets() ] ]
204 Объявляет — TSharedRef<SHLODTree> TreeViewWidget = CreateTreeviewWidget();
206 Объявляет — TSharedRef<SWidget> ClusterWidgets = SNew(SBorder) .BorderImage(&FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.Row").EvenRowBackgroundBrush) .Padding(0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CreateClusterButtonWidgets() ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, TreeViewWidget) [ TreeViewWidget ] ] ];
227 Объявляет — TSharedRef<SWidget> DetailsWidgets = SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FColor(166,137,0)) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() -> EVisibility { return GetDefault<UHierarchicalLODSettings>()->bForceSettingsInAllMaps ? EVisibility::Visible : EVisibility::Collapsed; }) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("HLODForcedGlobally", "Project level HLOD Settings forced, changing the HLOD settings is disabled")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] ] ] +SVerticalBox::Slot() .Padding(2.0f, 1.0f) [ SettingsView.ToSharedRef() ] ];
274 Операция — MainContentPanel->AddSlot() .FillHeight(1.0f) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SHLODOutliner::GetSpitterWidgetIndex) +SWidgetSwitcher::Slot() [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.5) [ ClusterWidgets ] +SSplitter::Slot() .Value(0.5) [ DetailsWidgets ] ] +SWidgetSwitcher::Slot() [ SNew(SSplitter) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.5) [ ClusterWidgets ] +SSplitter::Slot() .Value(0.5) [ DetailsWidgets ] ] ]
313 Операция — MainContentPanel->AddSlot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FColor(166,137,0)) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() -> EVisibility { return bCachedNeedsBuild ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("HLODNeedsBuild", "Actors represented in HLOD have changed, generate proxy meshes to update.")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] ] ]
349 Операция — MainContentPanel->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(8.0f, 8.0f, 0.0f, 8.0f)) [ SNew(SCheckBox) .Type(ESlateCheckBoxType::CheckBox) .IsChecked_Lambda([this]() { return (CurrentWorldSettings && CurrentWorldSettings->bGenerateSingleClusterForLevel) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (CurrentWorldSettings) { CurrentWorldSettings->bGenerateSingleClusterForLevel = (NewState == ECheckBoxState::Checked); } }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("GenerateSingleClusterLabel", "Generate Single Cluster for Level")) ] ] ]
368 Если (!CurrentWorld.IsValid() || !CurrentWorld->IsPlayInEditor())
370   Вызывает RegisterDelegates()
373 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &SHLODOutliner::OnBeginPieEvent)
374 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &SHLODOutliner::OnEndPieEvent)
```

<a id="sym-1040868"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0102

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 156 · function

```
EVisibility HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0102()
```

Лямбда AST · строки 156–159

```
155 Захват лямбды — [this]
157 Объявляет — bool bVisible = !bNeedsRefresh && CurrentWorld.IsValid() && HierarchicalLODUtilities->IsWorldUsedForStreaming(CurrentWorld.Get());
158 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1040869"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0202

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 191 · function

```
bool HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0202()
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает !GetDefault<UHierarchicalLODSettings>()->bForceSettingsInAllMaps
```

<a id="sym-1040870"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0302

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 242 · function

```
EVisibility HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0302()
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [this]
243 Возвращает GetDefault<UHierarchicalLODSettings>()->bForceSettingsInAllMaps ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1040871"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0402

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 323 · function

```
EVisibility HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0402()
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [this]
324 Возвращает bCachedNeedsBuild ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1040872"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0502

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 358 · function

```
HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0502()
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [this]
358 Возвращает (CurrentWorldSettings && CurrentWorldSettings->bGenerateSingleClusterForLevel) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1040873"></a>

## HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0602

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 359 · function

```
HLODOutliner::SHLODOutliner::Construct::__anon1a3b2cae0602(ECheckBoxState NewState)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Если (CurrentWorldSettings)
359   Записывает в CurrentWorldSettings->bGenerateSingleClusterForLevel значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1040874"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 377 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::MakeToolBar()
```

AST · строки 377–418

```
379 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
381 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this](){ GenerateClustersFromUI(); })), NAME_None, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetRegenerateClustersText)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetRegenerateClustersTooltip)), TAttribute<FSlateIcon>() )
390 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this](){ GenerateProxyMeshesFromUI(); }), FCanExecuteAction::CreateSP(this, &SHLODOutliner::CanBuildLODActors)), NAME_None, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetBuildText)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetBuildLODActorsTooltipText)), TAttribute<FSlateIcon>() )
400 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { BuildClustersAndMeshesFromUI(); })), NAME_None, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetForceBuildText)), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SHLODOutliner::GetForceBuildToolTip)), TAttribute<FSlateIcon>() )
409 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { HandleSaveAll(); })), NAME_None, FText(), LOCTEXT("SaveAllToolTip", "Saves all external HLOD data: Meshes, materials etc."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset") )
417 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-1040875"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0702

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 383 · function

```
HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0702()
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — [this]
383 Вызывает GenerateClustersFromUI()
```

<a id="sym-1040876"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0802

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 392 · function

```
HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0802()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [this]
392 Вызывает GenerateProxyMeshesFromUI()
```

<a id="sym-1040877"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0902

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 402 · function

```
HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0902
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [this]
402 Вызывает BuildClustersAndMeshesFromUI()
```

<a id="sym-1040878"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0a02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 410 · function

```
HLODOutliner::SHLODOutliner::MakeToolBar::__anon1a3b2cae0a02()
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [this]
410 Вызывает HandleSaveAll()
```

<a id="sym-1040879"></a>

## HLODOutliner::SHLODOutliner::CreateMainButtonWidgets

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 420 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateMainButtonWidgets()
```

AST · строки 420–440

```
422 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(2.0f, 4.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .AutoWidth() [ MakeToolBar() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(FMargin(2.0f)) [ CreateForcedViewWidget() ] ]
```

<a id="sym-1040880"></a>

## HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 442 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets()
```

AST · строки 442–500

```
444 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("ClustersLabel", "Clusters")) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .HAlign(HAlign_Center) .OnClicked(this, &SHLODOutliner::GenerateClustersFromUI) .ToolTipText(LOCTEXT("GenerateClusterToolTip", "Generates clusters (but not proxy meshes) for meshes in the level")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) ] ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { return HandleDeleteHLODs(); }) .IsEnabled(this, &SHLODOutliner::CanDeleteHLODs) .ToolTipText(LOCTEXT("DeleteClusterToolTip", "Deletes all clusters in the level")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ] ]
```

<a id="sym-1040881"></a>

## HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets::__anon1a3b2cae0b02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 490 · function

```
HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets::__anon1a3b2cae0b02()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [this]
490 Возвращает HandleDeleteHLODs()
```

<a id="sym-1040882"></a>

## HLODOutliner::SHLODOutliner::CreateTreeviewWidget

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 502 · function

```
TSharedRef<SHLODOutliner::SHLODTree> HLODOutliner::SHLODOutliner::CreateTreeviewWidget()
```

AST · строки 502–540

```
504 Возвращает SAssignNew(TreeView, SHLODTree) .TreeItemsSource(&HLODTreeRoot) .OnGenerateRow(this, &SHLODOutliner::OnOutlinerGenerateRow) .OnGetChildren(this, &SHLODOutliner::OnOutlinerGetChildren) .OnSelectionChanged(this, &SHLODOutliner::OnOutlinerSelectionChanged) .OnMouseButtonDoubleClick(this, &SHLODOutliner::OnOutlinerDoubleClick) .OnContextMenuOpening(this, &SHLODOutliner::OnOpenContextMenu) .OnExpansionChanged(this, &SHLODOutliner::OnItemExpansionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("SceneActorName") .DefaultLabel(LOCTEXT("SceneActorName", "Actor Name")) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(0.3f) + SHeaderRow::Column("RawTriangleCount") .DefaultLabel(LOCTEXT("RawTriangleCount", "Tri Original")) .DefaultTooltip(LOCTEXT("RawTriangleCountToolTip", "Original Number of Triangles in a LOD Mesh")) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(0.2f) + SHeaderRow::Column("ReducedTriangleCount") .DefaultLabel(LOCTEXT("ReducedTriangleCount", "Tri Reduced")) .DefaultTooltip(LOCTEXT("ReducedTriangleCountToolTip", "Reduced Number of Triangles in a LOD Mesh")) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(0.2f) + SHeaderRow::Column("ReductionPercentage") .DefaultLabel(LOCTEXT("ReductionPercentage", "% Retained")) .DefaultTooltip(LOCTEXT("ReductionPercentageToolTip", "Percentage of Triangle Reduction in a LOD Mesh")) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(0.2f) + SHeaderRow::Column("Level") .DefaultLabel(LOCTEXT("Level", "Level")) .DefaultTooltip(LOCTEXT("LevelToolTip", "Persistent Level of a LOD Mesh")) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(0.1f) )
```

<a id="sym-1040883"></a>

## HLODOutliner::SHLODOutliner::CreateForcedViewWidget

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 542 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateForcedViewWidget()
```

AST · строки 542–557

```
544 Возвращает SNew(SComboButton) .ContentPadding(FMargin(4.0f, 2.0f)) .ForegroundColor(FLinearColor::White) .ButtonStyle(FAppStyle::Get(), "FlatButton") .HasDownArrow(true) .OnGetMenuContent(this, &SHLODOutliner::GetForceLevelMenuContent) .ToolTipText(LOCTEXT("ForcedLODButtonTooltip", "Choose the LOD level to view.")) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(this, &SHLODOutliner::HandleForceLevelText) ]
```

<a id="sym-1040884"></a>

## HLODOutliner::SHLODOutliner::CreateSettingsView

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 559 · function

```
void HLODOutliner::SHLODOutliner::CreateSettingsView()
```

AST · строки 559–612

```
562 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
564 Объявляет — FDetailsViewArgs DetailsViewArgs;
565 Записывает в DetailsViewArgs.bAllowSearch значение false
566 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
567 Записывает в DetailsViewArgs.bHideSelectionTip значение true
568 Записывает в DetailsViewArgs.NotifyHook значение this
569 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
570 Записывает в DetailsViewArgs.bShowOptions значение false
572 Записывает в SettingsView значение EditModule.CreateDetailView(DetailsViewArgs)
574 Операция — struct Local { /** Delegate to show all properties */ static bool IsPropertyVisible(const FPropertyAndParent& PropertyAndParent, bool bInShouldShowNonEditable) { const char* CategoryNames[5] = { "HLODSystem", "ProxySettings", "LandscapeCulling", "MeshSettings", "MaterialSettings" }; FString CategoryName = PropertyAndParent.Property.GetMetaData("Category"); // Exceptions // This one is shown at the bottom of the windows, outside of the properties if (CategoryName == "HLODSystem" && PropertyAndParent.Property.GetName() == "bGenerateSingleClusterForLevel") { return false; } // General case for (uint32 CategoryIndex = 0; CategoryIndex < 5; ++CategoryIndex) { if (CategoryName == CategoryNames[CategoryIndex]) { return true; } } return false; } }
610 Вызывает SettingsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&Local::IsPropertyVisible, true))
611 Вызывает SettingsView->SetDisableCustomDetailLayouts(true)
```

<a id="sym-1040885"></a>

## HLODOutliner::SHLODOutliner::CreateSettingsView::Local::IsPropertyVisible

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 577 · function

```
bool HLODOutliner::SHLODOutliner::CreateSettingsView::Local::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent,bool bInShouldShowNonEditable)
```

AST · строки 577–607

```
579 Объявляет — const char* CategoryNames[5] = { "HLODSystem", "ProxySettings", "LandscapeCulling", "MeshSettings", "MaterialSettings" };
588 Объявляет — FString CategoryName = PropertyAndParent.Property.GetMetaData("Category");
592 Если (CategoryName == "HLODSystem" && PropertyAndParent.Property.GetName() == "bGenerateSingleClusterForLevel")
594   Возвращает false
598 Цикл — for (uint32 CategoryIndex = 0; CategoryIndex < 5; ++CategoryIndex)
600   Если (CategoryName == CategoryNames[CategoryIndex])
602     Возвращает true
606 Возвращает false
```

<a id="sym-1040886"></a>

## HLODOutliner::SHLODOutliner::Tick

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 614 · function

```
void HLODOutliner::SHLODOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 614–672

```
617 Объявляет — const FParentsExpansionState ExpansionStateInfo = GetParentsExpansionState();
619 Если (bNeedsRefresh)
621   Вызывает Populate()
625 Перебор — for (AActor* Actor : SelectedLODActors)
627   Объявляет — const FBox BoundingBox = Actor->GetComponentsBoundingBox(true);
628   Вызывает DrawCircle(CurrentWorld.Get(), BoundingBox.GetCenter(), FVector(1, 0, 0), FVector(0, 1, 0), FColor::Red, BoundingBox.GetExtent().Size(), 32)
629   Вызывает DrawCircle(CurrentWorld.Get(), BoundingBox.GetCenter(), FVector(1, 0, 0), FVector(0, 0, 1), FColor::Red, BoundingBox.GetExtent().Size(), 32)
630   Вызывает DrawCircle(CurrentWorld.Get(), BoundingBox.GetCenter(), FVector(0, 1, 0), FVector(0, 0, 1), FColor::Red, BoundingBox.GetExtent().Size(), 32)
633 Объявляет — bool bChangeMade = false;
636 Объявляет — const int32 End = FMath::Min(PendingActions.Num(), 512);
637 Цикл — for (int32 Index = 0; Index < End; ++Index)
639   Объявляет — auto& PendingAction = PendingActions[Index];
640   Выбор ветви — switch (PendingAction.Type)
642     Ветка FOutlinerAction::AddItem
643       Обновляет bChangeMade операцией |= с AddItemToTree(PendingAction.Item, PendingAction.ParentItem)
644       Выходит из ближайшего цикла или switch — break;
646     Ветка FOutlinerAction::MoveItem
647       Вызывает MoveItemInTree(PendingAction.Item, PendingAction.ParentItem)
648       Записывает в bChangeMade значение true
649       Выходит из ближайшего цикла или switch — break;
651     Ветка FOutlinerAction::RemoveItem
652       Вызывает RemoveItemFromTree(PendingAction.Item)
653       Записывает в bChangeMade значение true
654       Выходит из ближайшего цикла или switch — break;
655     Ветка default
656       Вызывает check(false)
657       Выходит из ближайшего цикла или switch — break;
660 Вызывает PendingActions.RemoveAt(0, End)
662 Если (bChangeMade)
665   Вызывает SetParentsExpansionState(ExpansionStateInfo)
668   Вызывает TreeView->RequestTreeRefresh()
671 Записывает в bArrangeHorizontally значение AllottedGeometry.Size.X > AllottedGeometry.Size.Y
```

<a id="sym-1040887"></a>

## HLODOutliner::SHLODOutliner::OnMouseEnter

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 674 · function

```
void HLODOutliner::SHLODOutliner::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление SCompoundWidget::OnMouseEnter с аргументами MyGeometry, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1040888"></a>

## HLODOutliner::SHLODOutliner::OnMouseLeave

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 679 · function

```
void HLODOutliner::SHLODOutliner::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление SCompoundWidget::OnMouseLeave с аргументами MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1040889"></a>

## HLODOutliner::SHLODOutliner::OnKeyDown

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 684 · function

```
FReply HLODOutliner::SHLODOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат SCompoundWidget::OnKeyDown с аргументами MyGeometry, InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1040890"></a>

## HLODOutliner::SHLODOutliner::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 689 · function

```
FReply HLODOutliner::SHLODOutliner::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SCompoundWidget::OnDrop с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-1040891"></a>

## HLODOutliner::SHLODOutliner::OnDragOver

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 694 · function

```
FReply HLODOutliner::SHLODOutliner::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат SCompoundWidget::OnDragOver с аргументами MyGeometry, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-1040892"></a>

## HLODOutliner::SHLODOutliner::PostUndo

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 699 · function

```
void HLODOutliner::SHLODOutliner::PostUndo(bool bSuccess)
```

Передаёт управление FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает FullRefresh()
```

<a id="sym-1040893"></a>

## HLODOutliner::SHLODOutliner::GetSpitterWidgetIndex

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 704 · function

```
int32 HLODOutliner::SHLODOutliner::GetSpitterWidgetIndex() const
```

Выбирает возвращаемое выражение по условию bArrangeHorizontally. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 704–708

```
707 Возвращает bArrangeHorizontally ? 0 : 1
```

<a id="sym-1040894"></a>

## HLODOutliner::SHLODOutliner::HasHLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 710 · function

```
bool HLODOutliner::SHLODOutliner::HasHLODActors() const
```

AST · строки 710–724

```
712 Перебор — for(const TArray<TWeakObjectPtr<ALODActor>>& LODActorArray : LODLevelActors)
714   Перебор — for(TWeakObjectPtr<ALODActor> LODActor : LODActorArray)
716     Если (LODActor.IsValid())
718       Возвращает true
723 Возвращает false
```

<a id="sym-1040895"></a>

## HLODOutliner::SHLODOutliner::UpdateNeedsBuildFlagTimer

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 726 · function

```
EActiveTimerReturnType HLODOutliner::SHLODOutliner::UpdateNeedsBuildFlagTimer(double InCurrentTime,float InDeltaTime)
```

AST · строки 726–731

```
728 Записывает в bCachedNeedsBuild значение (CurrentWorld.IsValid() && CurrentWorld->HierarchicalLODBuilder && CurrentWorld->HierarchicalLODBuilder->NeedsBuild())
730 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1040896"></a>

## HLODOutliner::SHLODOutliner::GetBuildText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 733 · function

```
FText HLODOutliner::SHLODOutliner::GetBuildText() const
```

Возвращает результат LOCTEXT с аргументами "BuildMeshes", "Generate Proxy Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает LOCTEXT("BuildMeshes", "Generate Proxy Meshes")
```

<a id="sym-1040897"></a>

## HLODOutliner::SHLODOutliner::GetForceBuildText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 738 · function

```
FText HLODOutliner::SHLODOutliner::GetForceBuildText() const
```

Возвращает результат LOCTEXT с аргументами "RebuildAllClustersAndMeshes", "Build All". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает LOCTEXT("RebuildAllClustersAndMeshes", "Build All")
```

<a id="sym-1040898"></a>

## HLODOutliner::SHLODOutliner::GetForceBuildToolTip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 743 · function

```
FText HLODOutliner::SHLODOutliner::GetForceBuildToolTip() const
```

Возвращает результат LOCTEXT с аргументами "BuildClustersAndMeshesToolTip", "Re-generates clusters and then proxy meshes for each of the generated clusters in the level. This dirties the level.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает LOCTEXT("BuildClustersAndMeshesToolTip", "Re-generates clusters and then proxy meshes for each of the generated clusters in the level. This dirties the level.")
```

<a id="sym-1040899"></a>

## HLODOutliner::SHLODOutliner::HandleDeleteHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 748 · function

```
FReply HLODOutliner::SHLODOutliner::HandleDeleteHLODs()
```

AST · строки 748–761

```
750 Если (CurrentWorld.IsValid())
752   Вызывает LODLevelActors.Empty()
753   Вызывает CurrentWorld->HierarchicalLODBuilder->ClearHLODs()
756 Вызывает ResetLODLevelForcing()
757 Вызывает SelectedLODActors.Empty()
759 Вызывает FullRefresh()
760 Возвращает FReply::Handled()
```

<a id="sym-1040900"></a>

## HLODOutliner::SHLODOutliner::CanDeleteHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 763 · function

```
bool HLODOutliner::SHLODOutliner::CanDeleteHLODs() const
```

Возвращает результат HasHLODActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает HasHLODActors()
```

<a id="sym-1040901"></a>

## HLODOutliner::SHLODOutliner::HandlePreviewHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 768 · function

```
FReply HLODOutliner::SHLODOutliner::HandlePreviewHLODs()
```

AST · строки 768–779

```
770 Если (CurrentWorld.IsValid())
772   Вызывает CurrentWorld->HierarchicalLODBuilder->PreviewBuild()
775 Вызывает FMessageLog("HLODResults").Open()
777 Вызывает FullRefresh()
778 Возвращает FReply::Handled()
```

<a id="sym-1040902"></a>

## HLODOutliner::SHLODOutliner::HandleBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 781 · function

```
FReply HLODOutliner::SHLODOutliner::HandleBuildLODActors()
```

AST · строки 781–816

```
783 Если (CurrentWorld.IsValid())
785   Объявляет — auto Build = [this](bool bForce = true) { CloseOpenAssetEditors(); DestroySelectionActors(); CurrentWorld->HierarchicalLODBuilder->BuildMeshesForLODActors(bForce); SetForcedLODLevel(ForcedLODLevel); };
796   Если (!CurrentWorld->HierarchicalLODBuilder->NeedsBuild(true))
798     Объявляет — FNotificationInfo Info(LOCTEXT("NoLODActorsNeedBuilding", "No LOD actors need building."));
799     Вызывает Info.ButtonDetails.Add( FNotificationButtonInfo( LOCTEXT("ForceBuildButtonLabel", "Force Build"), LOCTEXT("ForceBuildButtonTooltip", "Force a rebuild of all LOD actors."), FSimpleDelegate::CreateLambda(Build), SNotificationItem::CS_None))
804     Записывает в Info.ExpireDuration значение 6.0f
805     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
807   Иначе
809     Вызывает Build(false)
813 Вызывает FMessageLog("HLODResults").Open()
815 Возвращает FReply::Handled()
```

<a id="sym-1040903"></a>

## HLODOutliner::SHLODOutliner::HandleBuildLODActors::__anon1a3b2cae0c02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 786 · function

```
HLODOutliner::SHLODOutliner::HandleBuildLODActors::__anon1a3b2cae0c02(bool bForce = true)
```

Лямбда AST · строки 786–793

```
785 Захват лямбды — [this]
787 Вызывает CloseOpenAssetEditors()
789 Вызывает DestroySelectionActors()
791 Вызывает CurrentWorld->HierarchicalLODBuilder->BuildMeshesForLODActors(bForce)
792 Вызывает SetForcedLODLevel(ForcedLODLevel)
```

<a id="sym-1040904"></a>

## HLODOutliner::SHLODOutliner::CanBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 818 · function

```
bool HLODOutliner::SHLODOutliner::CanBuildLODActors() const
```

Возвращает результат HasHLODActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает HasHLODActors()
```

<a id="sym-1040905"></a>

## HLODOutliner::SHLODOutliner::GetBuildLODActorsTooltipText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 823 · function

```
FText HLODOutliner::SHLODOutliner::GetBuildLODActorsTooltipText() const
```

AST · строки 823–826

```
825 Возвращает bCachedNeedsBuild ? LOCTEXT("GenerateProxyMeshesToolTip", "Generates a proxy mesh for each cluster in the level. This only dirties the generated mesh.") : LOCTEXT("GenerateProxyMeshesNoBuildNeededToolTip", "Generates a proxy mesh for each cluster in the level. This only dirties the generated mesh.\nCurrently no actors are dirty, so no build is necessary.")
```

<a id="sym-1040906"></a>

## HLODOutliner::SHLODOutliner::HandleForceBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 828 · function

```
FReply HLODOutliner::SHLODOutliner::HandleForceBuildLODActors()
```

AST · строки 828–848

```
830 Вызывает CloseOpenAssetEditors()
832 Если (CurrentWorld.IsValid())
834   Вызывает DestroySelectionActors()
835   Вызывает LODLevelActors.Empty()
836   Вызывает CurrentWorld->HierarchicalLODBuilder->ClearHLODs()
837   Вызывает CurrentWorld->HierarchicalLODBuilder->PreviewBuild()
838   Вызывает CurrentWorld->HierarchicalLODBuilder->BuildMeshesForLODActors(true)
841 Вызывает SelectedLODActors.Empty()
842 Вызывает ResetLODLevelForcing()
843 Вызывает FullRefresh()
845 Вызывает FMessageLog("HLODResults").Open()
847 Возвращает FReply::Handled()
```

<a id="sym-1040907"></a>

## HLODOutliner::SHLODOutliner::HandleForceRefresh

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 850 · function

```
FReply HLODOutliner::SHLODOutliner::HandleForceRefresh()
```

AST · строки 850–855

```
852 Вызывает FullRefresh()
854 Возвращает FReply::Handled()
```

<a id="sym-1040908"></a>

## HLODOutliner::SHLODOutliner::HandleSaveAll

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 857 · function

```
FReply HLODOutliner::SHLODOutliner::HandleSaveAll()
```

AST · строки 857–865

```
859 Если (CurrentWorld.IsValid())
861   Вызывает CurrentWorld->HierarchicalLODBuilder->SaveMeshesForActors()
864 Возвращает FReply::Handled()
```

<a id="sym-1040909"></a>

## HLODOutliner::SHLODOutliner::GenerateClustersFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 869 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply HLODOutliner::SHLODOutliner::GenerateClustersFromUI()
```

Возвращает результат HandlePreviewHLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает HandlePreviewHLODs()
```

<a id="sym-1040910"></a>

## HLODOutliner::SHLODOutliner::GenerateProxyMeshesFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 874 · function

```
FReply HLODOutliner::SHLODOutliner::GenerateProxyMeshesFromUI()
```

Возвращает результат HandleBuildLODActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает HandleBuildLODActors()
```

<a id="sym-1040911"></a>

## HLODOutliner::SHLODOutliner::BuildClustersAndMeshesFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 879 · function

```
FReply HLODOutliner::SHLODOutliner::BuildClustersAndMeshesFromUI()
```

Возвращает результат HandleForceBuildLODActors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает HandleForceBuildLODActors()
```

<a id="sym-1040912"></a>

## HLODOutliner::SHLODOutliner::GetGenerateClustersText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 884 · function

```
FText HLODOutliner::SHLODOutliner::GetGenerateClustersText() const
```

Возвращает результат LOCTEXT с аргументами "GenerateClustersLabel", "Generate Clusters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает LOCTEXT("GenerateClustersLabel", "Generate Clusters")
```

<a id="sym-1040913"></a>

## HLODOutliner::SHLODOutliner::GetGenerateClustersTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 889 · function

```
FText HLODOutliner::SHLODOutliner::GetGenerateClustersTooltip() const
```

AST · строки 889–892

```
891 Возвращает LOCTEXT("GenerateClusterToolTip", "Generates clusters (but not proxy meshes) for meshes in the level")
```

<a id="sym-1040914"></a>

## HLODOutliner::SHLODOutliner::GetRegenerateClustersText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 894 · function

```
FText HLODOutliner::SHLODOutliner::GetRegenerateClustersText() const
```

Возвращает результат LOCTEXT с аргументами "RegenerateClustersLabel", "Regenerate Clusters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает LOCTEXT("RegenerateClustersLabel", "Regenerate Clusters")
```

<a id="sym-1040915"></a>

## HLODOutliner::SHLODOutliner::GetRegenerateClustersTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 899 · function

```
FText HLODOutliner::SHLODOutliner::GetRegenerateClustersTooltip() const
```

AST · строки 899–902

```
901 Возвращает LOCTEXT("RegenerateClusterToolTip", "Regenerates clusters (but not proxy meshes) for meshes in the level")
```

<a id="sym-1040916"></a>

## HLODOutliner::SHLODOutliner::OnBeginPieEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 904 · function

```
void HLODOutliner::SHLODOutliner::OnBeginPieEvent(bool bIsSimulating)
```

AST · строки 904–908

```
906 Вызывает DeregisterDelegates()
907 Вызывает FullRefresh()
```

<a id="sym-1040917"></a>

## HLODOutliner::SHLODOutliner::OnEndPieEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 910 · function

```
void HLODOutliner::SHLODOutliner::OnEndPieEvent(bool bIsSimulating)
```

AST · строки 910–914

```
912 Вызывает RegisterDelegates()
913 Вызывает FullRefresh()
```

<a id="sym-1040918"></a>

## HLODOutliner::SHLODOutliner::RegisterDelegates

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 916 · function

```
void HLODOutliner::SHLODOutliner::RegisterDelegates()
```

AST · строки 916–945

```
918 Вызывает FEditorDelegates::MapChange.AddSP(this, &SHLODOutliner::OnMapChange)
919 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &SHLODOutliner::OnNewCurrentLevel)
920 Вызывает FEditorDelegates::OnMapOpened.AddSP(this, &SHLODOutliner::OnMapLoaded)
922 Вызывает FWorldDelegates::LevelAddedToWorld.AddSP(this, &SHLODOutliner::OnLevelAdded)
923 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &SHLODOutliner::OnLevelRemoved)
925 Вызывает GEngine->OnLevelActorListChanged().AddSP(this, &SHLODOutliner::FullRefresh)
926 Вызывает GEngine->OnLevelActorAdded().AddSP(this, &SHLODOutliner::OnLevelActorsAdded)
927 Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SHLODOutliner::OnLevelActorsRemoved)
928 Вызывает GEngine->OnActorMoved().AddSP(this, &SHLODOutliner::OnActorMovedEvent)
931 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &SHLODOutliner::OnLevelSelectionChanged)
932 Вызывает USelection::SelectObjectEvent.AddRaw(this, &SHLODOutliner::OnLevelSelectionChanged)
935 Вызывает GEditor->OnHLODActorMoved().AddSP(this, &SHLODOutliner::OnHLODActorMovedEvent)
936 Вызывает GEditor->OnHLODActorAdded().AddSP(this, &SHLODOutliner::OnHLODActorAddedEvent)
937 Вызывает GEditor->OnHLODTransitionScreenSizeChanged().AddSP(this, &SHLODOutliner::OnHLODTransitionScreenSizeChangedEvent)
938 Вызывает GEditor->OnHLODLevelsArrayChanged().AddSP(this, &SHLODOutliner::OnHLODLevelsArrayChangedEvent)
939 Вызывает GEditor->OnHLODActorRemovedFromCluster().AddSP(this, &SHLODOutliner::OnHLODActorRemovedFromClusterEvent)
942 Вызывает GEditor->RegisterForUndo(this)
944 Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.1f, FWidgetActiveTimerDelegate::CreateSP(this, &SHLODOutliner::UpdateNeedsBuildFlagTimer))
```

<a id="sym-1040919"></a>

## HLODOutliner::SHLODOutliner::DeregisterDelegates

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 947 · function

```
void HLODOutliner::SHLODOutliner::DeregisterDelegates()
```

AST · строки 947–980

```
949 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
950 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
951 Вызывает FEditorDelegates::OnMapOpened.RemoveAll(this)
953 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
954 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
956 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
957 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
959 Если (GEngine)
961   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
962   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
963   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
964   Вызывает GEngine->OnActorMoved().RemoveAll(this)
967 Если (GEditor && UObjectInitialized())
969   Вызывает GEditor->OnHLODActorMoved().RemoveAll(this)
970   Вызывает GEditor->OnHLODActorAdded().RemoveAll(this)
971   Вызывает GEditor->OnHLODTransitionScreenSizeChanged().RemoveAll(this)
972   Вызывает GEditor->OnHLODLevelsArrayChanged().RemoveAll(this)
973   Вызывает GEditor->OnHLODActorRemovedFromCluster().RemoveAll(this)
976   Вызывает GEditor->UnregisterForUndo(this)
979 Вызывает UnRegisterActiveTimer(ActiveTimerHandle.ToSharedRef())
```

<a id="sym-1040920"></a>

## HLODOutliner::SHLODOutliner::ForceViewLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 982 · function

```
void HLODOutliner::SHLODOutliner::ForceViewLODActor()
```

AST · строки 982–1003

```
984 Если (CurrentWorld.IsValid())
986   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_LODLevelForcedView", "LOD Level Forced View"));
989   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
992   Перебор — for (auto SelectedItem : SelectedItems)
994     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
996     Если (ActorItem->LODActor.IsValid())
998       Вызывает ActorItem->LODActor->Modify()
999       Вызывает ActorItem->LODActor->ToggleForceView()
```

<a id="sym-1040921"></a>

## HLODOutliner::SHLODOutliner::AreHLODsBuild

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1005 · function

```
bool HLODOutliner::SHLODOutliner::AreHLODsBuild() const
```

AST · строки 1005–1014

```
1007 Объявляет — bool bHLODsBuild = true;
1008 Перебор — for (bool Build : LODLevelBuildFlags)
1010   Обновляет bHLODsBuild операцией &= с Build
1013 Возвращает (LODLevelTransitionScreenSizes.Num() > 0 && bHLODsBuild)
```

<a id="sym-1040922"></a>

## HLODOutliner::SHLODOutliner::HandleForceLevelText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1016 · function

```
FText HLODOutliner::SHLODOutliner::HandleForceLevelText() const
```

AST · строки 1016–1021

```
1018 Возвращает ForcedLODLevel == LOD_AUTO ? LOCTEXT("AutoLOD", "LOD Auto") : ForcedLODLevel == LOD_DISABLED ? LOCTEXT("DisabledLOD", "LOD Disabled") : FText::Format(LOCTEXT("LODLevelFormat", "LOD {0}"), FText::AsNumber(ForcedLODLevel))
```

<a id="sym-1040923"></a>

## HLODOutliner::SHLODOutliner::GetForceLevelMenuContent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1023 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::GetForceLevelMenuContent() const
```

AST · строки 1023–1074

```
1025 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1028 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoLOD", "LOD Auto"), LOCTEXT("AutoLODTooltip", "Determine LOD level automatically"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SHLODOutliner*>(this), &SHLODOutliner::SetForcedLODLevel, LOD_AUTO), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this](){ return ForcedLODLevel == LOD_AUTO ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::RadioButton)
1040 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisabledLOD", "LOD Disabled"), LOCTEXT("DisabledLODTooltip", "Disable LOD and show original scene"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SHLODOutliner*>(this), &SHLODOutliner::SetForcedLODLevel, LOD_DISABLED), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return ForcedLODLevel == LOD_DISABLED ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::RadioButton)
1051 Если (LODLevelTransitionScreenSizes.Num() > 0)
1053   Вызывает MenuBuilder.BeginSection("ForcedLODLevels", LOCTEXT("ForcedLODLevel", "Forced LOD Level"))
1056   Цикл — for(int32 LODIndex = 0; LODIndex < LODLevelTransitionScreenSizes.Num(); ++LODIndex)
1058     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("LODLevelFormat", "LOD {0}"), FText::AsNumber(LODIndex)), FText::Format(LOCTEXT("LODLevelTooltipFormat", "Force LOD to level {0}"), FText::AsNumber(LODIndex)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SHLODOutliner*>(this), &SHLODOutliner::SetForcedLODLevel, LODIndex), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, LODIndex](){ return ForcedLODLevel == LODIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::RadioButton)
1070   Вызывает MenuBuilder.EndSection()
1073 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1040924"></a>

## HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0d02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1035 · function

```
HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0d02()
```

Лямбда AST · строки 1035–1035

```
1035 Захват лямбды — [this]
1035 Возвращает ForcedLODLevel == LOD_AUTO ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1040925"></a>

## HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0e02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1047 · function

```
HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0e02()
```

Лямбда AST · строки 1047–1047

```
1047 Захват лямбды — [this]
1047 Возвращает ForcedLODLevel == LOD_DISABLED ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1040926"></a>

## HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0f02

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1065 · function

```
HLODOutliner::SHLODOutliner::GetForceLevelMenuContent::__anon1a3b2cae0f02()
```

Лямбда AST · строки 1065–1065

```
1065 Захват лямбды — [this, LODIndex]
1065 Возвращает ForcedLODLevel == LODIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1040927"></a>

## HLODOutliner::SHLODOutliner::RestoreForcedLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1076 · function

```
void HLODOutliner::SHLODOutliner::RestoreForcedLODLevel(int32 LODLevel)
```

AST · строки 1076–1100

```
1078 Если (LODLevel == LOD_AUTO)
1080   Завершает вызов без значения
1083 Если (CurrentWorld.IsValid())
1085   Перебор — for (auto LevelActors : LODLevelActors)
1087     Перебор — for (auto LODActor : LevelActors)
1089       Если (LODActor->LODLevel == LODLevel + 1)
1091         Вызывает LODActor->SetForcedView(false)
1093       Иначе
1095         Вызывает LODActor->SetHiddenFromEditorView(false, LODLevel + 1)
```

<a id="sym-1040928"></a>

## HLODOutliner::SHLODOutliner::SetForcedLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1102 · function

```
void HLODOutliner::SHLODOutliner::SetForcedLODLevel(int32 LODLevel)
```

AST · строки 1102–1131

```
1104 Вызывает RestoreForcedLODLevel(ForcedLODLevel)
1106 Если (LODLevel == LOD_AUTO)
1108   Записывает в ForcedLODLevel значение LODLevel
1109   Завершает вызов без значения
1112 Если (CurrentWorld.IsValid())
1114   Объявляет — auto Level = CurrentWorld->GetCurrentLevel();
1115   Перебор — for (auto LevelActors : LODLevelActors)
1117     Перебор — for (auto LODActor : LevelActors )
1119       Если (LODActor->LODLevel == LODLevel + 1)
1121         Вызывает LODActor->SetForcedView(true)
1123       Иначе
1125         Вызывает LODActor->SetHiddenFromEditorView(true, LODLevel + 1)
1130 Записывает в ForcedLODLevel значение LODLevel
```

<a id="sym-1040929"></a>

## HLODOutliner::SHLODOutliner::ResetLODLevelForcing

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1133 · function

```
void HLODOutliner::SHLODOutliner::ResetLODLevelForcing()
```

AST · строки 1133–1137

```
1135 Вызывает RestoreForcedLODLevel(ForcedLODLevel)
1136 Вызывает SetForcedLODLevel(LOD_AUTO)
```

<a id="sym-1040930"></a>

## HLODOutliner::SHLODOutliner::CreateHierarchicalVolumeForActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1139 · function

```
void HLODOutliner::SHLODOutliner::CreateHierarchicalVolumeForActor()
```

AST · строки 1139–1153

```
1142 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1145 Перебор — for (auto SelectedItem : SelectedItems)
1147   Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1148   Объявляет — ALODActor* LODActor = ActorItem->LODActor.Get();
1150   Объявляет — AHierarchicalLODVolume* Volume = HierarchicalLODUtilities->CreateVolumeForLODActor(LODActor, nullptr);
1151   Вызывает check(Volume)
```

<a id="sym-1040931"></a>

## HLODOutliner::SHLODOutliner::BuildLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1155 · function

```
void HLODOutliner::SHLODOutliner::BuildLODActor()
```

AST · строки 1155–1193

```
1157 Если (CurrentWorld.IsValid())
1160   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1162   Объявляет — FScopedSlowTask SlowTask((float)SelectedItems.Num(), FText::Format(LOCTEXT("SHLODOutliner_BuildProxy", "Building Proxy {0}|plural(one=Mesh,other=Meshes)"), SelectedItems.Num()));
1163   Вызывает SlowTask.MakeDialog()
1166   Перебор — for (auto SelectedItem : SelectedItems )
1168     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1169     Если (ActorItem->LODActor->HasValidSubActors())
1171       Объявляет — auto Parent = ActorItem->GetParent();
1173       Объявляет — ITreeItem::TreeItemType Type = Parent->GetTreeItemType();
1174       Если (Type == ITreeItem::HierarchicalLODLevel)
1176         Объявляет — FLODLevelItem* LevelItem = (FLODLevelItem*)(Parent.Get());
1177         Если (!ActorItem->LODActor->IsBuilt(true))
1179           Вызывает CurrentWorld->HierarchicalLODBuilder->BuildMeshForLODActor(ActorItem->LODActor.Get(), LevelItem->LODLevelIndex)
1184     Вызывает SlowTask.EnterProgressFrame()
1187   Вызывает SetForcedLODLevel(ForcedLODLevel)
1188   Вызывает TreeView->RequestScrollIntoView(SelectedItems[0])
1192 Вызывает FMessageLog("HLODResults").Open()
```

<a id="sym-1040932"></a>

## HLODOutliner::SHLODOutliner::RebuildLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1195 · function

```
void HLODOutliner::SHLODOutliner::RebuildLODActor()
```

AST · строки 1195–1232

```
1197 Если (CurrentWorld.IsValid())
1199   Вызывает CloseOpenAssetEditors()
1202   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1204   Объявляет — FScopedSlowTask SlowTask((float)SelectedItems.Num(), FText::Format(LOCTEXT("SHLODOutliner_RebuildProxy", "Rebuild Proxy {0}|plural(one=Mesh,other=Meshes)"), SelectedItems.Num()));
1205   Вызывает SlowTask.MakeDialog()
1208   Перебор — for (auto SelectedItem : SelectedItems)
1210     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1211     Если (ActorItem->LODActor->HasValidSubActors())
1213       Объявляет — auto Parent = ActorItem->GetParent();
1215       Объявляет — ITreeItem::TreeItemType Type = Parent->GetTreeItemType();
1216       Если (Type == ITreeItem::HierarchicalLODLevel)
1218         Объявляет — FLODLevelItem* LevelItem = (FLODLevelItem*)(Parent.Get());
1219         Вызывает CurrentWorld->HierarchicalLODBuilder->BuildMeshForLODActor(ActorItem->LODActor.Get(), LevelItem->LODLevelIndex)
1223     Вызывает SlowTask.EnterProgressFrame()
1226   Вызывает SetForcedLODLevel(ForcedLODLevel)
1227   Вызывает TreeView->RequestScrollIntoView(SelectedItems[0])
1231 Вызывает FMessageLog("HLODResults").Open()
```

<a id="sym-1040933"></a>

## HLODOutliner::SHLODOutliner::SelectLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1234 · function

```
void HLODOutliner::SHLODOutliner::SelectLODActor()
```

AST · строки 1234–1262

```
1236 Если (CurrentWorld.IsValid())
1239   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1242   Вызывает EmptySelection()
1243   Вызывает StartSelection()
1246   Объявляет — bool bChanged = false;
1248   Перебор — for (auto SelectedItem : SelectedItems)
1250     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1252     Если (ActorItem->LODActor.IsValid())
1254       Вызывает SelectActorInViewport(ActorItem->LODActor.Get(), 0)
1255       Записывает в bChanged значение true
1260   Вызывает EndSelection(bChanged)
```

<a id="sym-1040934"></a>

## HLODOutliner::SHLODOutliner::DeleteCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1264 · function

```
void HLODOutliner::SHLODOutliner::DeleteCluster()
```

AST · строки 1264–1281

```
1267 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1269 Перебор — for (auto SelectedItem : SelectedItems)
1271   Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1272   Объявляет — ALODActor* LODActor = ActorItem->LODActor.Get();
1274   Вызывает SelectedLODActors.RemoveAll([LODActor](const AActor* Actor) { return Actor == LODActor; })
1276   Вызывает HierarchicalLODUtilities->DestroyLODActor(LODActor)
1279 Вызывает ResetLODLevelForcing()
1280 Вызывает FullRefresh()
```

<a id="sym-1040935"></a>

## HLODOutliner::SHLODOutliner::DeleteCluster::__anon1a3b2cae1002

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1274 · function

```
HLODOutliner::SHLODOutliner::DeleteCluster::__anon1a3b2cae1002(const AActor* Actor)
```

Лямбда AST · строки 1274–1274

```
1274 Захват лямбды — [LODActor]
1274 Возвращает Actor == LODActor
```

<a id="sym-1040936"></a>

## HLODOutliner::SHLODOutliner::RemoveStaticMeshActorFromCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1283 · function

```
void HLODOutliner::SHLODOutliner::RemoveStaticMeshActorFromCluster()
```

AST · строки 1283–1310

```
1285 Если (CurrentWorld.IsValid())
1287   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_RemoveStaticMeshActorFromCluster", "Removed Static Mesh Actor From Cluster"));
1290   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1293   Перебор — for (auto SelectedItem : SelectedItems)
1295     Объявляет — FStaticMeshActorItem* ActorItem = (FStaticMeshActorItem*)(SelectedItem.Get());
1296     Объявляет — auto Parent = ActorItem->GetParent();
1298     Объявляет — ITreeItem::TreeItemType Type = Parent->GetTreeItemType();
1299     Если (Type == ITreeItem::HierarchicalLODActor)
1301       Объявляет — AActor* Actor = ActorItem->StaticMeshActor.Get();
1303       Если (HierarchicalLODUtilities->RemoveActorFromCluster(Actor))
1305         Вызывает PendingActions.Emplace(FOutlinerAction::RemoveItem, SelectedItem)
```

<a id="sym-1040937"></a>

## HLODOutliner::SHLODOutliner::ExcludeFromClusterGeneration

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1312 · function

```
void HLODOutliner::SHLODOutliner::ExcludeFromClusterGeneration()
```

AST · строки 1312–1323

```
1315 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1318 Перебор — for (auto SelectedItem : SelectedItems)
1320   Объявляет — FStaticMeshActorItem* ActorItem = (FStaticMeshActorItem*)(SelectedItem.Get());
1321   Вызывает HierarchicalLODUtilities->ExcludeActorFromClusterGeneration(ActorItem->StaticMeshActor.Get())
```

<a id="sym-1040938"></a>

## HLODOutliner::SHLODOutliner::RemoveLODActorFromCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1325 · function

```
void HLODOutliner::SHLODOutliner::RemoveLODActorFromCluster()
```

AST · строки 1325–1351

```
1327 Если (CurrentWorld.IsValid())
1330   Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1333   Перебор — for (auto SelectedItem : SelectedItems)
1335     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1336     Объявляет — auto Parent = ActorItem->GetParent();
1338     Объявляет — ITreeItem::TreeItemType Type = Parent->GetTreeItemType();
1339     Если (Type == ITreeItem::HierarchicalLODActor)
1341       Объявляет — AActor* Actor = ActorItem->LODActor.Get();
1342       Вызывает checkf(Actor != nullptr, TEXT("Invalid actor in tree view"))
1344       Если (HierarchicalLODUtilities->RemoveActorFromCluster(Actor))
1346         Вызывает PendingActions.Emplace(FOutlinerAction::RemoveItem, SelectedItem)
```

<a id="sym-1040939"></a>

## HLODOutliner::SHLODOutliner::CreateClusterFromActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1353 · function

```
void HLODOutliner::SHLODOutliner::CreateClusterFromActors(const TArray<AActor * > & Actors,uint32 LODLevelIndex)
```

AST · строки 1353–1356

```
1355 Вызывает HierarchicalLODUtilities->CreateNewClusterFromActors(CurrentWorld.Get(), CurrentWorldSettings, Actors, LODLevelIndex)
```

<a id="sym-1040940"></a>

## HLODOutliner::SHLODOutliner::SelectContainedActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1358 · function

```
void HLODOutliner::SHLODOutliner::SelectContainedActors()
```

AST · строки 1358–1378

```
1361 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1364 Вызывает EmptySelection()
1365 Вызывает StartSelection()
1368 Перебор — for (auto SelectedItem : SelectedItems)
1370   Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1372   Объявляет — ALODActor* LODActor = ActorItem->LODActor.Get();
1373   Вызывает SelectContainedActorsInViewport(LODActor, 0)
1377 Вызывает EndSelection(true)
```

<a id="sym-1040941"></a>

## HLODOutliner::SHLODOutliner::UpdateDrawDistancesForLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1380 · function

```
void HLODOutliner::SHLODOutliner::UpdateDrawDistancesForLODLevel(const uint32 LODLevelIndex)
```

AST · строки 1380–1405

```
1382 Если (CurrentWorld.IsValid())
1385   Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
1388     Перебор — for (AActor* Actor : Level->Actors)
1390       Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
1391       Если (LODActor)
1393         Если (LODActor->LODLevel == LODLevelIndex + 1)
1395           Если (LODActor->IsBuilt(true) && LODActor->GetStaticMeshComponent())
1397             Объявляет — const float ScreenSize = LODActor->bOverrideTransitionScreenSize ? LODActor->TransitionScreenSize : LODLevelTransitionScreenSizes[LODLevelIndex];
1398             Вызывает LODActor->RecalculateDrawingDistance(ScreenSize)
```

<a id="sym-1040942"></a>

## HLODOutliner::SHLODOutliner::RemoveLODLevelActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1407 · function

```
void HLODOutliner::SHLODOutliner::RemoveLODLevelActors(const int32 HLODLevelIndex)
```

AST · строки 1407–1413

```
1409 Если (CurrentWorld.IsValid())
1411   Вызывает HierarchicalLODUtilities->DeleteLODActorsInHLODLevel(CurrentWorld.Get(), HLODLevelIndex)
```

<a id="sym-1040943"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerGenerateRow

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1415 · function

```
TSharedRef<ITableRow> HLODOutliner::SHLODOutliner::OnOutlinerGenerateRow(FTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1415–1423

```
1417 Объявляет — TSharedRef<ITableRow> Widget = SNew(SHLODWidgetItem, OwnerTable) .TreeItemToVisualize(InTreeItem) .Outliner(this) .World(CurrentWorld.Get());
1422 Возвращает Widget
```

<a id="sym-1040944"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerGetChildren

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1425 · function

```
void HLODOutliner::SHLODOutliner::OnOutlinerGetChildren(FTreeItemPtr InParent,TArray<FTreeItemPtr> & OutChildren)
```

AST · строки 1425–1434

```
1427 Перебор — for (auto& WeakChild : InParent->GetChildren())
1429   Объявляет — auto Child = WeakChild.Pin();
1431   Вызывает check(Child.IsValid())
1432   Вызывает OutChildren.Add(Child)
```

<a id="sym-1040945"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1436 · function

```
void HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged(FTreeItemPtr TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1436–1492

```
1438 Если (SelectInfo == ESelectInfo::Direct)
1440   Завершает вызов без значения
1443 Объявляет — TArray<FTreeItemPtr> NewSelectedNodes = TreeView->GetSelectedItems();
1445 Если (NewSelectedNodes.ContainsByPredicate([](FTreeItemPtr Item) -> bool { return Item.IsValid() && Item->GetTreeItemType() != ITreeItem::HierarchicalLODLevel; }))
1447   Вызывает EmptySelection()
1450   Вызывает StartSelection()
1452   Объявляет — bool bChanged = false;
1454   Перебор — for (FTreeItemPtr SelectedItem : NewSelectedNodes)
1456     Если (SelectedItem.IsValid())
1458       Объявляет — ITreeItem::TreeItemType Type = SelectedItem->GetTreeItemType();
1459       Выбор ветви — switch (Type)
1461         Ветка ITreeItem::HierarchicalLODLevel
1464           Выходит из ближайшего цикла или switch — break;
1467         Ветка ITreeItem::HierarchicalLODActor
1469           Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(SelectedItem.Get());
1470           Если (ActorItem->GetParent()->GetTreeItemType() == ITreeItem::HierarchicalLODLevel)
1472             Вызывает SelectActorInViewport(ActorItem->LODActor.Get(), 0)
1473             Записывает в bChanged значение true
1475           Выходит из ближайшего цикла или switch — break;
1478         Ветка ITreeItem::StaticMeshActor
1480           Объявляет — FStaticMeshActorItem* StaticMeshActorItem = (FStaticMeshActorItem*)(SelectedItem.Get());
1481           Вызывает SelectActorInViewport(StaticMeshActorItem->StaticMeshActor.Get(), 0)
1482           Записывает в bChanged значение true
1483           Выходит из ближайшего цикла или switch — break;
1488   Вызывает EndSelection(bChanged)
1491 Записывает в SelectedNodes значение TreeView->GetSelectedItems()
```

<a id="sym-1040946"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged::__anon1a3b2cae1102

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1445 · function

```
bool HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged::__anon1a3b2cae1102(FTreeItemPtr Item)
```

Лямбда AST · строки 1445–1445

```
1445 Захват лямбды — []
1445 Возвращает Item.IsValid() && Item->GetTreeItemType() != ITreeItem::HierarchicalLODLevel
```

<a id="sym-1040947"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerDoubleClick

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1494 · function

```
void HLODOutliner::SHLODOutliner::OnOutlinerDoubleClick(FTreeItemPtr TreeItem)
```

AST · строки 1494–1522

```
1496 Объявляет — ITreeItem::TreeItemType Type = TreeItem->GetTreeItemType();
1497 Объявляет — const bool bActiveViewportOnly = false;
1499 Выбор ветви — switch (Type)
1501   Ветка ITreeItem::HierarchicalLODLevel
1503     Выходит из ближайшего цикла или switch — break;
1506   Ветка ITreeItem::HierarchicalLODActor
1508     Объявляет — FLODActorItem* ActorItem = (FLODActorItem*)(TreeItem.Get());
1509     Вызывает SelectActorInViewport(ActorItem->LODActor.Get(), 0)
1510     Вызывает GEditor->MoveViewportCamerasToActor(*ActorItem->LODActor.Get(), bActiveViewportOnly)
1511     Выходит из ближайшего цикла или switch — break;
1514   Ветка ITreeItem::StaticMeshActor
1516     Объявляет — FStaticMeshActorItem* StaticMeshActorItem = (FStaticMeshActorItem*)(TreeItem.Get());
1517     Вызывает SelectActorInViewport(StaticMeshActorItem->StaticMeshActor.Get(), 0)
1518     Вызывает GEditor->MoveViewportCamerasToActor(*StaticMeshActorItem->StaticMeshActor.Get(), bActiveViewportOnly)
1519     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1040948"></a>

## HLODOutliner::SHLODOutliner::OnOpenContextMenu

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1524 · function

```
TSharedPtr<SWidget> HLODOutliner::SHLODOutliner::OnOpenContextMenu()
```

AST · строки 1524–1569

```
1526 Если (!CurrentWorld.IsValid())
1528   Возвращает nullptr
1532 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1533 Объявляет — ITreeItem::TreeItemType Type = ITreeItem::Invalid;
1534 Объявляет — bool bSameType = true;
1535 Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedItems.Num(); ++SelectedIndex)
1537   Если (SelectedIndex == 0)
1539     Записывает в Type значение SelectedItems[SelectedIndex]->GetTreeItemType()
1541   Иначе
1544     Если (SelectedItems[SelectedIndex]->GetTreeItemType() != Type)
1546       Записывает в bSameType значение false
1547       Выходит из ближайшего цикла или switch — break;
1552 Если (SelectedItems.Num() && bSameType)
1554   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1555   Объявляет — static const FName MenuName = "HierarchicalLODOutliner.HLODOutlinerContextMenu";
1556   Если (!ToolMenus->IsMenuRegistered(MenuName))
1558     Вызывает ToolMenus->RegisterMenu(MenuName)
1562   Объявляет — FToolMenuContext Context;
1563   Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
1564   Вызывает TreeView->GetSelectedItems()[0]->GenerateContextMenu(Menu, *this)
1565   Возвращает ToolMenus->GenerateWidget(Menu)
1568 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1040949"></a>

## HLODOutliner::SHLODOutliner::OnItemExpansionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1571 · function

```
void HLODOutliner::SHLODOutliner::OnItemExpansionChanged(FTreeItemPtr TreeItem,bool bIsExpanded)
```

AST · строки 1571–1584

```
1573 Записывает в TreeItem->bIsExpanded значение bIsExpanded
1576 Перебор — for (auto WeakChild : TreeItem->GetChildren())
1578   Объявляет — auto Child = WeakChild.Pin();
1579   Если (Child->bIsExpanded)
1581     Вызывает TreeView->SetItemExpansion(Child, true)
```

<a id="sym-1040950"></a>

## HLODOutliner::SHLODOutliner::StartSelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1586 · function

```
void HLODOutliner::SHLODOutliner::StartSelection()
```

AST · строки 1586–1589

```
1588 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
```

<a id="sym-1040951"></a>

## HLODOutliner::SHLODOutliner::EmptySelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1591 · function

```
void HLODOutliner::SHLODOutliner::EmptySelection()
```

AST · строки 1591–1595

```
1593 Вызывает GEditor->SelectNone(false, true, true)
1594 Вызывает DestroySelectionActors()
```

<a id="sym-1040952"></a>

## HLODOutliner::SHLODOutliner::DestroySelectionActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1597 · function

```
void HLODOutliner::SHLODOutliner::DestroySelectionActors()
```

Передаёт управление SelectedLODActors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1597–1600

```
1599 Вызывает SelectedLODActors.Empty()
```

<a id="sym-1040953"></a>

## HLODOutliner::SHLODOutliner::SelectActorInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1602 · function

```
void HLODOutliner::SHLODOutliner::SelectActorInViewport(AActor * Actor,const uint32 SelectionDepth)
```

AST · строки 1602–1610

```
1604 Вызывает GEditor->SelectActor(Actor, true, false)
1606 Если (Actor->IsA<ALODActor>() && SelectionDepth == 0)
1608   Вызывает AddLODActorForBoundsDrawing(Actor)
```

<a id="sym-1040954"></a>

## HLODOutliner::SHLODOutliner::SelectLODActorAndContainedActorsInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1612 · function

```
void HLODOutliner::SHLODOutliner::SelectLODActorAndContainedActorsInViewport(ALODActor * LODActor,const uint32 SelectionDepth)
```

AST · строки 1612–1622

```
1614 Объявляет — TArray<AActor*> SubActors;
1615 Вызывает HierarchicalLODUtilities->ExtractStaticMeshActorsFromLODActor(LODActor, SubActors)
1616 Перебор — for (AActor* SubActor : SubActors)
1618   Вызывает SelectActorInViewport(SubActor, SelectionDepth + 1)
1621 Вызывает SelectActorInViewport(LODActor, SelectionDepth)
```

<a id="sym-1040955"></a>

## HLODOutliner::SHLODOutliner::SelectContainedActorsInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1624 · function

```
void HLODOutliner::SHLODOutliner::SelectContainedActorsInViewport(ALODActor * LODActor,const uint32 SelectionDepth)
```

AST · строки 1624–1632

```
1626 Объявляет — TArray<AActor*> SubActors;
1627 Вызывает HierarchicalLODUtilities->ExtractStaticMeshActorsFromLODActor(LODActor, SubActors)
1628 Перебор — for (AActor* SubActor : SubActors)
1630   Вызывает SelectActorInViewport(SubActor, SelectionDepth + 1)
```

<a id="sym-1040956"></a>

## HLODOutliner::SHLODOutliner::AddLODActorForBoundsDrawing

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1634 · function

```
void HLODOutliner::SHLODOutliner::AddLODActorForBoundsDrawing(AActor * Actor)
```

Передаёт управление SelectedLODActors.AddUnique с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 1634–1637

```
1636 Вызывает SelectedLODActors.AddUnique(Actor)
```

<a id="sym-1040957"></a>

## HLODOutliner::SHLODOutliner::EndSelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1639 · function

```
void HLODOutliner::SHLODOutliner::EndSelection(const bool bChange)
```

AST · строки 1639–1649

```
1642 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
1644 Если (bChange)
1647   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1040958"></a>

## HLODOutliner::SHLODOutliner::OnLevelSelectionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1651 · function

```
void HLODOutliner::SHLODOutliner::OnLevelSelectionChanged(UObject * Obj)
```

AST · строки 1651–1695

```
1653 Объявляет — USelection* Selection = Cast<USelection>(Obj);
1654 Объявляет — AActor* SelectedActor = Cast<AActor>(Obj);
1655 Вызывает TreeView->ClearSelection()
1656 Вызывает DestroySelectionActors()
1657 Если (Selection)
1659   Объявляет — int32 NumSelected = Selection->Num();
1661   Цикл — for (int32 SelectionIndex = 0; SelectionIndex < NumSelected; ++SelectionIndex)
1663     Объявляет — AActor* Actor = Cast<AActor>(Selection->GetSelectedObject(SelectionIndex));
1664     Если (Actor)
1666       Объявляет — auto Item = TreeItemsMap.Find(Actor);
1667       Если (Item)
1669         Вызывает SelectItemInTree(*Item)
1670         Вызывает TreeView->RequestScrollIntoView(*Item)
1673       Если (Actor->IsA<ALODActor>())
1675         Вызывает AddLODActorForBoundsDrawing(Actor)
1680 Иначе
1680   Если (SelectedActor)
1682     Объявляет — auto Item = TreeItemsMap.Find(SelectedActor);
1683     Если (Item)
1685       Вызывает SelectItemInTree(*Item)
1687       Вызывает TreeView->RequestScrollIntoView(*Item)
1690     Если (SelectedActor->IsA<ALODActor>())
1692       Вызывает AddLODActorForBoundsDrawing(SelectedActor)
```

<a id="sym-1040959"></a>

## HLODOutliner::SHLODOutliner::OnLevelAdded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1697 · function

```
void HLODOutliner::SHLODOutliner::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 1697–1701

```
1699 Вызывает ResetCachedData()
1700 Вызывает FullRefresh()
```

<a id="sym-1040960"></a>

## HLODOutliner::SHLODOutliner::OnLevelRemoved

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1703 · function

```
void HLODOutliner::SHLODOutliner::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 1703–1709

```
1705 Вызывает ResetCachedData()
1706 Вызывает FullRefresh()
1708 Вызывает SelectedLODActors.RemoveAll([InLevel](const AActor* Actor) { return Actor->GetLevel() == InLevel; })
```

<a id="sym-1040961"></a>

## HLODOutliner::SHLODOutliner::OnLevelRemoved::__anon1a3b2cae1202

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1708 · function

```
HLODOutliner::SHLODOutliner::OnLevelRemoved::__anon1a3b2cae1202(const AActor* Actor)
```

Лямбда AST · строки 1708–1708

```
1708 Захват лямбды — [InLevel]
1708 Возвращает Actor->GetLevel() == InLevel
```

<a id="sym-1040962"></a>

## HLODOutliner::SHLODOutliner::OnLevelActorsAdded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1711 · function

```
void HLODOutliner::SHLODOutliner::OnLevelActorsAdded(AActor * InActor)
```

AST · строки 1711–1717

```
1713 Если (InActor->GetWorld() == CurrentWorld.Get() && !InActor->IsA<AWorldSettings>())
1715   Вызывает FullRefresh()
```

<a id="sym-1040963"></a>

## HLODOutliner::SHLODOutliner::OnLevelActorsRemoved

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1719 · function

```
void HLODOutliner::SHLODOutliner::OnLevelActorsRemoved(AActor * InActor)
```

AST · строки 1719–1749

```
1721 Если (!InActor->IsA<AWorldSettings>())
1724   Если (InActor->IsA<ALODActor>())
1726     Вызывает SelectedLODActors.Remove(InActor)
1730   Перебор — for (TArray<TWeakObjectPtr<ALODActor>>& ActorArray : LODLevelActors)
1732     Перебор — for (TWeakObjectPtr<ALODActor> Actor : ActorArray)
1735       Если (Actor.IsValid() && Actor != InActor)
1737         Вызывает Actor->CleanSubActorArray()
1738         Вызывает Actor->RemoveSubActor(InActor)
1740         Если (Actor->SubActors.Num() == 0)
1742           Вызывает HierarchicalLODUtilities->DestroyCluster(Actor.Get())
1747   Вызывает FullRefresh()
```

<a id="sym-1040964"></a>

## HLODOutliner::SHLODOutliner::OnMapChange

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1751 · function

```
void HLODOutliner::SHLODOutliner::OnMapChange(uint32 MapFlags)
```

AST · строки 1751–1756

```
1753 Записывает в CurrentWorld значение nullptr
1754 Вызывает ResetCachedData()
1755 Вызывает FullRefresh()
```

<a id="sym-1040965"></a>

## HLODOutliner::SHLODOutliner::OnNewCurrentLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1758 · function

```
void HLODOutliner::SHLODOutliner::OnNewCurrentLevel()
```

AST · строки 1758–1763

```
1760 Записывает в CurrentWorld значение nullptr
1761 Вызывает ResetCachedData()
1762 Вызывает FullRefresh()
```

<a id="sym-1040966"></a>

## HLODOutliner::SHLODOutliner::OnMapLoaded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1765 · function

```
void HLODOutliner::SHLODOutliner::OnMapLoaded(const FString & Filename,bool bAsTemplate)
```

AST · строки 1765–1770

```
1767 Записывает в CurrentWorld значение nullptr
1768 Вызывает ResetCachedData()
1769 Вызывает FullRefresh()
```

<a id="sym-1040967"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorMovedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1772 · function

```
void HLODOutliner::SHLODOutliner::OnHLODActorMovedEvent(const AActor * InActor,const AActor * ParentActor)
```

AST · строки 1772–1795

```
1774 Объявляет — FTreeItemPtr* TreeItem = TreeItemsMap.Find(InActor);
1775 Объявляет — FTreeItemPtr* ParentItem = TreeItemsMap.Find(ParentActor);
1776 Если (TreeItem && ParentItem)
1778   Вызывает PendingActions.Emplace(FOutlinerAction::MoveItem, *TreeItem, *ParentItem)
1780   Объявляет — auto CurrentParent = (*TreeItem)->GetParent();
1782   Если (CurrentParent.IsValid())
1784     Если (CurrentParent->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
1786       Объявляет — FLODActorItem* ParentLODActorItem = (FLODActorItem*)CurrentParent.Get();
1787       Если (!ParentLODActorItem->LODActor->HasAnySubActors())
1789         Вызывает HierarchicalLODUtilities->DestroyLODActor(ParentLODActorItem->LODActor.Get())
1790         Вызывает PendingActions.Emplace(FOutlinerAction::RemoveItem, CurrentParent)
```

<a id="sym-1040968"></a>

## HLODOutliner::SHLODOutliner::OnActorMovedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1797 · function

```
void HLODOutliner::SHLODOutliner::OnActorMovedEvent(AActor * InActor)
```

AST · строки 1797–1809

```
1799 Если (InActor->IsA<ALODActor>())
1801   Завершает вызов без значения
1804 Объявляет — ALODActor* ParentActor = HierarchicalLODUtilities->GetParentLODActor(InActor);
1805 Если (ParentActor)
1807   Вызывает ParentActor->Modify()
```

<a id="sym-1040969"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorAddedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1811 · function

```
void HLODOutliner::SHLODOutliner::OnHLODActorAddedEvent(const AActor * InActor,const AActor * ParentActor)
```

AST · строки 1811–1853

```
1813 Вызывает checkf(InActor != nullptr, TEXT("Invalid InActor found"))
1814 Вызывает checkf(ParentActor != nullptr, TEXT("Invalid ParentActor found"))
1816 Объявляет — FTreeItemPtr* ParentItem = TreeItemsMap.Find(ParentActor);
1817 Если (ParentItem->IsValid())
1819   Объявляет — const ALODActor* ParentLODActor = Cast<ALODActor>(ParentActor);
1821   Объявляет — FTreeItemPtr* ChildItemPtr = TreeItemsMap.Find(InActor);
1822   Если (ChildItemPtr)
1824     Если (!InActor->IsA<ALODActor>())
1826       Вызывает PendingActions.Emplace(FOutlinerAction::MoveItem, *ChildItemPtr, *ParentItem)
1828     Иначе
1830       Вызывает FullRefresh()
1842   Иначе
1845     Объявляет — FTreeItemRef ChildItem = MakeShared<FStaticMeshActorItem>(const_cast<AActor*>(InActor));
1846     Вызывает AllNodes.Add(ChildItem->AsShared())
1847     Вызывает PendingActions.Emplace(FOutlinerAction::AddItem, ChildItem, *ParentItem)
1851   Обновляет LODLevelBuildFlags[ParentLODActor->LODLevel - 1] операцией &= с ParentLODActor->IsBuilt(true)
```

<a id="sym-1040970"></a>

## HLODOutliner::SHLODOutliner::OnHLODTransitionScreenSizeChangedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1855 · function

```
void HLODOutliner::SHLODOutliner::OnHLODTransitionScreenSizeChangedEvent()
```

AST · строки 1855–1870

```
1857 Если (CurrentWorld.IsValid())
1859   Объявляет — const TArray<struct FHierarchicalSimplification>& HierarchicalLODSetups = CurrentWorldSettings->GetHierarchicalLODSetup();
1860   Объявляет — int32 MaxLODLevel = FMath::Min(HierarchicalLODSetups.Num(), LODLevelTransitionScreenSizes.Num());
1861   Цикл — for (int32 LODLevelIndex = 0; LODLevelIndex < MaxLODLevel; ++LODLevelIndex)
1863     Если (LODLevelTransitionScreenSizes[LODLevelIndex] != HierarchicalLODSetups[LODLevelIndex].TransitionScreenSize)
1865       Записывает в LODLevelTransitionScreenSizes[LODLevelIndex] значение HierarchicalLODSetups[LODLevelIndex].TransitionScreenSize
1866       Вызывает UpdateDrawDistancesForLODLevel(LODLevelIndex)
```

<a id="sym-1040971"></a>

## HLODOutliner::SHLODOutliner::OnHLODLevelsArrayChangedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1872 · function

```
void HLODOutliner::SHLODOutliner::OnHLODLevelsArrayChangedEvent()
```

AST · строки 1872–1878

```
1874 Если (CurrentWorld.IsValid())
1876   Вызывает FullRefresh()
```

<a id="sym-1040972"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorRemovedFromClusterEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1880 · function

```
void HLODOutliner::SHLODOutliner::OnHLODActorRemovedFromClusterEvent(const AActor * InActor,const AActor * ParentActor)
```

AST · строки 1880–1890

```
1882 Объявляет — FTreeItemPtr* TreeItem = TreeItemsMap.Find(InActor);
1883 Объявляет — FTreeItemPtr* ParentItem = TreeItemsMap.Find(ParentActor);
1884 Если (TreeItem->IsValid() && ParentItem->IsValid())
1886   Вызывает checkf((*TreeItem)->GetTreeItemType() == ITreeItem::StaticMeshActor, TEXT("Incorrect InActor"))
1887   Вызывает checkf((*ParentItem)->GetTreeItemType() == ITreeItem::HierarchicalLODActor, TEXT("Incorrect ParentActor"))
1888   Вызывает PendingActions.Emplace(FOutlinerAction::RemoveItem, *TreeItem)
```

<a id="sym-1040973"></a>

## HLODOutliner::SHLODOutliner::FullRefresh

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1892 · function

```
void HLODOutliner::SHLODOutliner::FullRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1892–1895

```
1894 Записывает в bNeedsRefresh значение true
```

<a id="sym-1040974"></a>

## HLODOutliner::SHLODOutliner::UpdateCurrentWorldAndSettings

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1897 · function

```
const bool HLODOutliner::SHLODOutliner::UpdateCurrentWorldAndSettings()
```

AST · строки 1897–1925

```
1899 Записывает в CurrentWorld значение nullptr
1900 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1902   Если (Context.WorldType == EWorldType::PIE)
1904     Записывает в CurrentWorld значение Context.World()
1905     Выходит из ближайшего цикла или switch — break;
1907   Иначе
1907     Если (Context.WorldType == EWorldType::Editor)
1909       Записывает в CurrentWorld значение Context.World()
1913 Если (CurrentWorld.IsValid())
1916   Записывает в CurrentWorldSettings значение CurrentWorld->GetWorldSettings()
1917   Вызывает ensureMsgf(CurrentWorldSettings != nullptr, TEXT("CurrentWorld (%s) does not contain a valid WorldSettings actor"), *CurrentWorld->GetName())
1920   Вызывает SettingsView->SetObject(CurrentWorldSettings)
1924 Возвращает (CurrentWorld.IsValid())
```

<a id="sym-1040975"></a>

## HLODOutliner::SHLODOutliner::Populate

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1927 · function

```
void HLODOutliner::SHLODOutliner::Populate()
```

AST · строки 1927–2049

```
1929 Вызывает ResetCachedData()
1930 Объявляет — const bool bUpdatedWorld = UpdateCurrentWorldAndSettings();
1931 Вызывает checkf(bUpdatedWorld == true, TEXT("Could not find UWorld* instance in Engine world contexts"))
1933 Объявляет — TArray<FTreeItemRef> LevelNodes;
1934 Если (OutlinerEnabled())
1937   Объявляет — const TArray<struct FHierarchicalSimplification>& HierarchicalLODSetups = CurrentWorldSettings->GetHierarchicalLODSetup();
1938   Объявляет — const uint32 LODLevels = HierarchicalLODSetups.Num();
1940   Объявляет — auto AddHLODLevelItem = [&](const int32 HLODLevelIndex) { FTreeItemRef LevelItem = MakeShareable(new FLODLevelItem(HLODLevelIndex)); PendingActions.Emplace(FOutlinerAction::AddItem, LevelItem); HLODTreeRoot.Add(LevelItem->AsShared()); AllNodes.Add(LevelItem->AsShared()); const int32 RequiredLevelEntries = HLODLevelIndex + 1; if (LODLevelActors.Num() < RequiredLevelEntries) { // Add new HLOD level item to maps and arrays holding cached items LODLevelActors.SetNum(RequiredLevelEntries); LevelNodes.SetNumZeroed(RequiredLevelEntries); LODLevelBuildFlags.SetNum(RequiredLevelEntries); LODLevelTransitionScreenSizes.SetNum(RequiredLevelEntries); LevelNodes[HLODLevelIndex] = LevelItem->AsShared(); // Initialize lod level actors/screen size and build flag LODLevelBuildFlags[HLODLevelIndex] = true; LODLevelTransitionScreenSizes[HLODLevelIndex] = (HierarchicalLODSetups.IsValidIndex(HLODLevelIndex) ? HierarchicalLODSetups[HLODLevelIndex].TransitionScreenSize : 1.0f); } TreeItemsMap.Add(LevelItem->GetID(), LevelItem); // Expand level items by default LevelItem->bIsExpanded = true; };
1970   Цикл — for (uint32 LODLevelIndex = 0; LODLevelIndex < LODLevels; ++LODLevelIndex)
1972     Вызывает AddHLODLevelItem(LODLevelIndex)
1976   Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
1979     Если (Level->bIsVisible)
1981       Перебор — for (AActor* Actor : Level->Actors)
1984         Если (Actor)
1986           Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
1988           Если (LODActor)
1991             Если (!LODLevelActors.IsValidIndex(LODActor->LODLevel - 1))
1993               Вызывает AddHLODLevelItem(LODActor->LODLevel - 1)
1997             Вызывает LODActor->CleanSubActorArray()
2000             Вызывает LODActor->UpdateSubActorLODParents()
2002             Объявляет — FTreeItemRef Item = MakeShareable(new FLODActorItem(LODActor));
2003             Вызывает AllNodes.Add(Item->AsShared())
2005             Вызывает PendingActions.Emplace(FOutlinerAction::AddItem, Item, LevelNodes[LODActor->LODLevel - 1])
2007             Перебор — for (AActor* ChildActor : LODActor->SubActors)
2009               Если (ChildActor->IsA<ALODActor>())
2011                 Объявляет — FTreeItemRef ChildItem = MakeShareable(new FLODActorItem(CastChecked<ALODActor>(ChildActor)));
2012                 Вызывает AllNodes.Add(ChildItem->AsShared())
2013                 Вызывает Item->AddChild(ChildItem)
2015               Иначе
2017                 Объявляет — FTreeItemRef ChildItem = MakeShareable(new FStaticMeshActorItem(ChildActor));
2018                 Вызывает AllNodes.Add(ChildItem->AsShared())
2020                 Вызывает PendingActions.Emplace(FOutlinerAction::AddItem, ChildItem, Item)
2025             Обновляет LODLevelBuildFlags[LODActor->LODLevel - 1] операцией &= с LODActor->IsBuilt(true)
2027             Вызывает LODLevelActors[LODActor->LODLevel - 1].Add(LODActor)
2035   Цикл — for (uint32 LODLevelIndex = 0; LODLevelIndex < LODLevels; ++LODLevelIndex)
2037     Если (LODLevelActors[LODLevelIndex].Num() == 0)
2039       Записывает в LODLevelBuildFlags[LODLevelIndex] значение true
2045 Вызывает TreeView->RequestTreeRefresh()
2048 Записывает в bNeedsRefresh значение false
```

<a id="sym-1040976"></a>

## HLODOutliner::SHLODOutliner::Populate::__anon1a3b2cae1302

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 1941 · function

```
HLODOutliner::SHLODOutliner::Populate::__anon1a3b2cae1302(const int32 HLODLevelIndex)
```

Лямбда AST · строки 1941–1967

```
1940 Захват лямбды — [&]
1942 Объявляет — FTreeItemRef LevelItem = MakeShareable(new FLODLevelItem(HLODLevelIndex));
1944 Вызывает PendingActions.Emplace(FOutlinerAction::AddItem, LevelItem)
1945 Вызывает HLODTreeRoot.Add(LevelItem->AsShared())
1946 Вызывает AllNodes.Add(LevelItem->AsShared())
1948 Объявляет — const int32 RequiredLevelEntries = HLODLevelIndex + 1;
1949 Если (LODLevelActors.Num() < RequiredLevelEntries)
1952   Вызывает LODLevelActors.SetNum(RequiredLevelEntries)
1953   Вызывает LevelNodes.SetNumZeroed(RequiredLevelEntries)
1954   Вызывает LODLevelBuildFlags.SetNum(RequiredLevelEntries)
1955   Вызывает LODLevelTransitionScreenSizes.SetNum(RequiredLevelEntries)
1957   Записывает в LevelNodes[HLODLevelIndex] значение LevelItem->AsShared()
1959   Записывает в LODLevelBuildFlags[HLODLevelIndex] значение true
1960   Записывает в LODLevelTransitionScreenSizes[HLODLevelIndex] значение (HierarchicalLODSetups.IsValidIndex(HLODLevelIndex) ? HierarchicalLODSetups[HLODLevelIndex].TransitionScreenSize : 1.0f)
1963 Вызывает TreeItemsMap.Add(LevelItem->GetID(), LevelItem)
1966 Записывает в LevelItem->bIsExpanded значение true
```

<a id="sym-1040977"></a>

## HLODOutliner::SHLODOutliner::ResetCachedData

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2051 · function

```
void HLODOutliner::SHLODOutliner::ResetCachedData()
```

AST · строки 2051–2064

```
2053 Вызывает HLODTreeRoot.Reset()
2054 Вызывает TreeItemsMap.Reset()
2055 Вызывает LODLevelBuildFlags.Reset()
2056 Вызывает LODLevelTransitionScreenSizes.Reset()
2058 Перебор — for (auto& ActorArray : LODLevelActors)
2060   Вызывает ActorArray.Reset()
2063 Вызывает LODLevelActors.Reset()
```

<a id="sym-1040978"></a>

## HLODOutliner::SHLODOutliner::GetParentsExpansionState

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2066 · function

```
TMap<FTreeItemID,bool> HLODOutliner::SHLODOutliner::GetParentsExpansionState() const
```

AST · строки 2066–2078

```
2068 Объявляет — FParentsExpansionState States;
2069 Перебор — for (const auto& Pair : TreeItemsMap)
2071   Если (Pair.Value->GetChildren().Num())
2073     Вызывает States.Add(Pair.Key, Pair.Value->bIsExpanded)
2077 Возвращает States
```

<a id="sym-1040979"></a>

## HLODOutliner::SHLODOutliner::SetParentsExpansionState

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2080 · function

```
void HLODOutliner::SHLODOutliner::SetParentsExpansionState(const FParentsExpansionState & ExpansionStateInfo) const
```

AST · строки 2080–2098

```
2082 Перебор — for (const auto& Pair : TreeItemsMap)
2084   Объявляет — auto& Item = Pair.Value;
2085   Если (Item->GetChildren().Num())
2087     Объявляет — const bool* bIsExpanded = ExpansionStateInfo.Find(Pair.Key);
2088     Если (bIsExpanded)
2090       Вызывает TreeView->SetItemExpansion(Item, *bIsExpanded)
2092     Иначе
2094       Вызывает TreeView->SetItemExpansion(Item, Item->bIsExpanded)
```

<a id="sym-1040980"></a>

## HLODOutliner::SHLODOutliner::AddItemToTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2100 · function

```
const bool HLODOutliner::SHLODOutliner::AddItemToTree(FTreeItemPtr InItem,FTreeItemPtr InParentItem)
```

AST · строки 2100–2112

```
2102 Объявляет — const auto ItemID = InItem->GetID();
2104 Вызывает TreeItemsMap.Add(ItemID, InItem)
2106 Если (InParentItem.Get())
2108   Вызывает InParentItem->AddChild(InItem->AsShared())
2111 Возвращает true
```

<a id="sym-1040981"></a>

## HLODOutliner::SHLODOutliner::MoveItemInTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2114 · function

```
void HLODOutliner::SHLODOutliner::MoveItemInTree(FTreeItemPtr InItem,FTreeItemPtr InParentItem)
```

AST · строки 2114–2126

```
2116 Объявляет — auto CurrentParent = InItem->Parent;
2117 Если (CurrentParent.IsValid())
2119   Вызывает CurrentParent.Pin()->RemoveChild(InItem->AsShared())
2122 Если (InParentItem.Get())
2124   Вызывает InParentItem->AddChild(InItem->AsShared())
```

<a id="sym-1040982"></a>

## HLODOutliner::SHLODOutliner::RemoveItemFromTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2128 · function

```
void HLODOutliner::SHLODOutliner::RemoveItemFromTree(FTreeItemPtr InItem)
```

AST · строки 2128–2142

```
2130 Объявляет — const int32 NumRemoved = TreeItemsMap.Remove(InItem->GetID());
2132 Если (!NumRemoved)
2134   Завершает вызов без значения
2137 Объявляет — auto ParentItem = InItem->GetParent();
2138 Если (ParentItem.IsValid())
2140   Вызывает ParentItem->RemoveChild(InItem->AsShared())
```

<a id="sym-1040983"></a>

## HLODOutliner::SHLODOutliner::SelectItemInTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2144 · function

```
void HLODOutliner::SHLODOutliner::SelectItemInTree(FTreeItemPtr InItem)
```

AST · строки 2144–2156

```
2146 Объявляет — auto Parent = InItem->GetParent();
2147 Цикл с условием — while (Parent.IsValid() && !Parent->bIsExpanded)
2149   Записывает в Parent->bIsExpanded значение true
2150   Вызывает TreeView->SetItemExpansion(Parent, true)
2151   Записывает в Parent значение InItem->GetParent()
2153 Вызывает TreeView->SetItemSelection(InItem, true)
2155 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1040984"></a>

## HLODOutliner::SHLODOutliner::RetrieveActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2158 · function

```
FReply HLODOutliner::SHLODOutliner::RetrieveActors()
```

AST · строки 2158–2162

```
2160 Записывает в bNeedsRefresh значение true
2161 Возвращает FReply::Handled()
```

<a id="sym-1040985"></a>

## HLODOutliner::SHLODOutliner::OutlinerEnabled

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2164 · function

```
bool HLODOutliner::SHLODOutliner::OutlinerEnabled() const
```

AST · строки 2164–2180

```
2166 Объявляет — bool bHLODEnabled = CurrentWorldSettings != nullptr;
2168 Если (bHLODEnabled && CurrentWorld.IsValid())
2170   Записывает в bHLODEnabled значение !HierarchicalLODUtilities->IsWorldUsedForStreaming(CurrentWorld.Get())
2174 Если (bHLODEnabled && CurrentWorld.IsValid())
2176   Записывает в bHLODEnabled значение !CurrentWorld->IsPlayInEditor()
2179 Возвращает bHLODEnabled
```

<a id="sym-1040986"></a>

## HLODOutliner::SHLODOutliner::CloseOpenAssetEditors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.cpp, строка 2182 · function

```
void HLODOutliner::SHLODOutliner::CloseOpenAssetEditors()
```

AST · строки 2182–2209

```
2185 Если (CurrentWorld.IsValid())
2187   Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
2189     Перебор — for (AActor* Actor : Level->Actors)
2191       Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
2193         Если (UHLODProxy* Proxy = LODActor->GetProxy())
2195           Если (UPackage* HLODPackage = Proxy->GetOutermost())
2197             Объявляет — TArray<UObject*> Objects;
2198             Вызывает GetObjectsWithOuter(HLODPackage, Objects)
2199             Перебор — for(UObject* PackageObject : Objects)
2201               Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(PackageObject)
```

<a id="sym-1040987"></a>

## HLODOutliner::FOutlinerAction::FOutlinerAction

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 68 · function

```
HLODOutliner::FOutlinerAction::FOutlinerAction(ActionType InType,FTreeItemPtr InItem)
```

AST · строки 68–68

```
68 Инициализирует — : Type(InType), Item(InItem)
68 Пустое тело функции.
```

<a id="sym-1040988"></a>

## HLODOutliner::FOutlinerAction::FOutlinerAction

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 69 · function

```
HLODOutliner::FOutlinerAction::FOutlinerAction(ActionType InType,FTreeItemPtr InItem,FTreeItemPtr InParentItem)
```

AST · строки 69–69

```
69 Инициализирует — : Type(InType), Item(InItem), ParentItem( InParentItem)
69 Пустое тело функции.
```

<a id="sym-1040989"></a>

## HLODOutliner::SHLODOutliner::SHLODOutliner

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 90 · prototype

```
HLODOutliner::SHLODOutliner::SHLODOutliner()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040865)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1040990"></a>

## HLODOutliner::SHLODOutliner::~SHLODOutliner

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 93 · prototype

```
HLODOutliner::SHLODOutliner::~SHLODOutliner()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040866)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1040991"></a>

## HLODOutliner::SHLODOutliner::SLATE_BEGIN_ARGS

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 95 · function

```
HLODOutliner::SHLODOutliner::SLATE_BEGIN_ARGS(SHLODOutliner)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1040992"></a>

## HLODOutliner::SHLODOutliner::SLATE_END_ARGS

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 96 · prototype

```
HLODOutliner::SHLODOutliner::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1040993"></a>

## HLODOutliner::SHLODOutliner::CreateForcedViewWidget

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 104 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateForcedViewWidget()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040883)

Комментарий исходника

```
Create the panel's forced HLOD level viewer
```

<a id="sym-1040994"></a>

## HLODOutliner::SHLODOutliner::CreateMainButtonWidgets

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 107 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateMainButtonWidgets()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040879)

Комментарий исходника

```
Creates the panel's main button widget rows
```

<a id="sym-1040995"></a>

## HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 110 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::CreateClusterButtonWidgets()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040880)

Комментарий исходника

```
Creates the panel's button widgets for cluster operations
```

<a id="sym-1040996"></a>

## HLODOutliner::SHLODOutliner::CreateTreeviewWidget

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 113 · prototype

```
TSharedRef<SHLODTree> HLODOutliner::SHLODOutliner::CreateTreeviewWidget()
```

Комментарий исходника

```
Creates the panel's Tree view widget
```

<a id="sym-1040997"></a>

## HLODOutliner::SHLODOutliner::CreateSettingsView

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 116 · prototype

```
void HLODOutliner::SHLODOutliner::CreateSettingsView()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040884)

Комментарий исходника

```
Initializes and creates the settings view
```

<a id="sym-1040998"></a>

## HLODOutliner::SHLODOutliner::Tick

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 119 · prototype

```
void HLODOutliner::SHLODOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040886)

Комментарий исходника

```
~ Begin SCompoundWidget Interface
```

<a id="sym-1040999"></a>

## HLODOutliner::SHLODOutliner::OnMouseEnter

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 120 · prototype

```
void HLODOutliner::SHLODOutliner::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040887)

<a id="sym-1041000"></a>

## HLODOutliner::SHLODOutliner::OnMouseLeave

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 121 · prototype

```
void HLODOutliner::SHLODOutliner::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040888)

