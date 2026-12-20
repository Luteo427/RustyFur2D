# Записи 1563001–1564000

[По модулям](README.md) · [Предыдущий том](symbols-1563.md) · [Следующий том](symbols-1565.md)

<a id="sym-1563001"></a>

## SSlider::SetRequiresControllerLock

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 163 · prototype

```
void SSlider::SetRequiresControllerLock(bool RequiresControllerLock)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557702)

Комментарий исходника

```
Set the RequiresControllerLock attribute
```

<a id="sym-1563002"></a>

## SSlider::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 169 · prototype

```
int32 SSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557668)

<a id="sym-1563003"></a>

## SSlider::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 170 · prototype

```
FVector2D SSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557669)

<a id="sym-1563004"></a>

## SSlider::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 171 · prototype

```
FReply SSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557679)

<a id="sym-1563005"></a>

## SSlider::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 172 · prototype

```
FReply SSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557680)

<a id="sym-1563006"></a>

## SSlider::OnMouseCaptureLost

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 173 · prototype

```
void SSlider::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557681)

<a id="sym-1563007"></a>

## SSlider::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 174 · prototype

```
FReply SSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557682)

<a id="sym-1563008"></a>

## SSlider::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 175 · prototype

```
FReply SSlider::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557683)

<a id="sym-1563009"></a>

## SSlider::OnTouchMoved

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 176 · prototype

```
FReply SSlider::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557684)

<a id="sym-1563010"></a>

## SSlider::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 177 · prototype

```
FReply SSlider::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557685)

<a id="sym-1563011"></a>

## SSlider::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 178 · prototype

```
FReply SSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557676)

<a id="sym-1563012"></a>

## SSlider::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 179 · prototype

```
FReply SSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557677)

<a id="sym-1563013"></a>

## SSlider::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 180 · prototype

```
void SSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557678)

<a id="sym-1563014"></a>

## SSlider::OnNavigation

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 181 · prototype

```
FNavigationReply SSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557675)

<a id="sym-1563015"></a>

## SSlider::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 183 · prototype

```
bool SSlider::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557673)

<a id="sym-1563016"></a>

## SSlider::IsInteractable

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 184 · prototype

```
bool SSlider::IsInteractable() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557672)

<a id="sym-1563017"></a>

## SSlider::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 186 · prototype

```
TSharedRef<FSlateAccessibleWidget> SSlider::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557703)

<a id="sym-1563018"></a>

## SSlider::IsLocked

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 190 · prototype

```
bool SSlider::IsLocked() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557671)

Комментарий исходника

```
@return Is the handle locked or not? Defaults to false
```

<a id="sym-1563019"></a>

## SSlider::CommitValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 199 · prototype

```
void SSlider::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557686)

Комментарий исходника

```
Commits the specified slider value.

@param NewValue The value to commit.
```

<a id="sym-1563020"></a>

## SSlider::PositionToValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 208 · prototype

```
float SSlider::PositionToValue(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & AbsolutePosition)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557687)

Комментарий исходника

```
Calculates the new value based on the given absolute coordinates.

@param MyGeometry The slider's geometry.
@param AbsolutePosition The absolute position of the slider.
@return The new value.
```

<a id="sym-1563021"></a>

## SSlider::GetBarImage

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 210 · prototype

```
const FSlateBrush * SSlider::GetBarImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557688)

<a id="sym-1563022"></a>

## SSlider::GetThumbImage

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 211 · prototype

```
const FSlateBrush * SSlider::GetThumbImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557689)

<a id="sym-1563023"></a>

## SSlider::GetValueAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 215 · function

```
TSlateAttributeRef<float> SSlider::GetValueAttribute() const
```

AST · строки 215–218

```
217 Возвращает TSlateAttributeRef<float>(SharedThis(this), ValueSlateAttribute)
```

<a id="sym-1563024"></a>

## SSlider::GetIndentHandleAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 221 · function

```
TSlateAttributeRef<bool> SSlider::GetIndentHandleAttribute() const
```

AST · строки 221–224

```
223 Возвращает TSlateAttributeRef<bool>(SharedThis(this), IndentHandleSlateAttribute)
```

<a id="sym-1563025"></a>

## SSlider::GetLockedAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 227 · function

```
TSlateAttributeRef<bool> SSlider::GetLockedAttribute() const
```

AST · строки 227–230

```
229 Возвращает TSlateAttributeRef<bool>(SharedThis(this), LockedSlateAttribute)
```

<a id="sym-1563026"></a>

## SSlider::GetSliderBarColorAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 233 · function

```
TSlateAttributeRef<FSlateColor> SSlider::GetSliderBarColorAttribute() const
```

AST · строки 233–236

```
235 Возвращает TSlateAttributeRef<FSlateColor>(SharedThis(this), SliderBarColorSlateAttribute)
```

<a id="sym-1563027"></a>

## SSlider::GetSliderHandleColorAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 239 · function

```
TSlateAttributeRef<FSlateColor> SSlider::GetSliderHandleColorAttribute() const
```

AST · строки 239–242

```
241 Возвращает TSlateAttributeRef<FSlateColor>(SharedThis(this), SliderHandleColorSlateAttribute)
```

<a id="sym-1563028"></a>

## SSlider::ResetControllerState

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 284 · prototype

```
void SSlider::ResetControllerState()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557674)

Комментарий исходника

```
Resets controller input state. Fires delegates.
```

<a id="sym-1563029"></a>

## SpinBoxComputeExponentSliderFraction

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 53 · prototype

```
float SpinBoxComputeExponentSliderFraction(float FractionFilled,float StartFractionFilled,float SliderExponent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557704)

Комментарий исходника

```
This function compute a slider position by simulating two log on both side of the neutral value
Example a slider going from 0.0 to 2.0 with a neutral value of 1.0, the user will have a lot of precision around the neutral value
on both side.
|
||                              |
| -_                          _-
|   --__                  __--
|       ----__________----
----------------------------------
0              1               2

The function return a float representing the slider fraction used to position the slider handle
FractionFilled: this is the value slider position with no exponent
StartFractionFilled: this is the neutral value slider position with no exponent
SliderExponent: this is the slider exponent
```

<a id="sym-1563030"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 61 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-1563031"></a>

## SSpinBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 79 · prototype

```
SSpinBox::DECLARE_DELEGATE_OneParam(FOnValueChanged,NumericType)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563032"></a>

## SSpinBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 82 · prototype

```
SSpinBox::DECLARE_DELEGATE_TwoParams(FOnValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1563033"></a>

## SSpinBox::DECLARE_DELEGATE_FourParams

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 85 · prototype

```
SSpinBox::DECLARE_DELEGATE_FourParams(FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1563034"></a>

## SSpinBox::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 88 · prototype

```
SSpinBox::DECLARE_DELEGATE_RetVal_OneParam(TOptional<FText>,FOnGetDisplayValue,NumericType)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FText>,FOnGetDisplayValue,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1563035"></a>

## SSpinBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 90 · function

```
SSpinBox::SLATE_BEGIN_ARGS(SSpinBox<NumericType>)
```

AST · строки 90–119

```
91 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox")) , _Value(0) , _MinFractionalDigits(DefaultMinFractionalDigits) , _MaxFractionalDigits(DefaultMaxFractionalDigits) , _AlwaysUsesDeltaSnap(false) , _EnableSlider(true) , _Delta(0) , _ShiftMultiplier(10.f) , _CtrlMultiplier(0.1f) , _ShiftAltMultiplier(100.f) , _CtrlAltMultiplier(0.01f) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _SliderExponent(1.f) , _EnableWheel(true) , _BroadcastValueChangesPerKey(false) , _Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"))) , _ContentPadding(FMargin(2.0f, 1.0f)) , _OnValueChanged() , _OnValueCommitted() , _ClearKeyboardFocusOnCommit(false) , _SelectAllTextOnCommit(true) , _MinDesiredWidth(0.0f) , _Justification(ETextJustify::Left) , _KeyboardType(Keyboard_Default) , _VirtualKeyboardDismissAction(EVirtualKeyboardDismissAction::TextChangeOnDismiss) , _PreventThrottling(true) , _RevertTextOnEscape(true)
119 Пустое тело функции.
```

<a id="sym-1563036"></a>

## SSpinBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 122 · prototype

```
SSpinBox::SLATE_STYLE_ARGUMENT(FSpinBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The style used to draw this spinbox
```

<a id="sym-1563037"></a>

## SSpinBox::~SSpinBox

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 215 · prototype

```
SSpinBox::~SSpinBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557707)

<a id="sym-1563038"></a>

## SSpinBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 222 · prototype

```
void SSpinBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557708)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1563039"></a>

## SSpinBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 224 · prototype

```
int32 SSpinBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557709)

<a id="sym-1563040"></a>

## SSpinBox::Tick

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 226 · prototype

```
void SSpinBox::Tick(const FGeometry & AlottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557710)

<a id="sym-1563041"></a>

## SSpinBox::CommitWithMultiplier

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 228 · prototype

```
const bool SSpinBox::CommitWithMultiplier(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557711)

<a id="sym-1563042"></a>

## SSpinBox::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 237 · prototype

```
FReply SSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557712)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563043"></a>

## SSpinBox::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 246 · prototype

```
FReply SSpinBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557713)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563044"></a>

## SSpinBox::ApplySliderMaxValueChanged

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 248 · prototype

```
void SSpinBox::ApplySliderMaxValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557714)

<a id="sym-1563045"></a>

## SSpinBox::ApplySliderMinValueChanged

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 250 · prototype

```
void SSpinBox::ApplySliderMinValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557715)

<a id="sym-1563046"></a>

## SSpinBox::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 259 · prototype

```
FReply SSpinBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557716)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse moved within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563047"></a>

## SSpinBox::OnMouseWheel

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 267 · prototype

```
FReply SSpinBox::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557717)

Комментарий исходника

```
Called when the mouse wheel is spun. This event is bubbled.

@param  MouseEvent  Mouse event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-1563048"></a>

## SSpinBox::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 269 · prototype

```
FCursorReply SSpinBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557718)

<a id="sym-1563049"></a>

## SSpinBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 271 · prototype

```
bool SSpinBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557719)

<a id="sym-1563050"></a>

## SSpinBox::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 274 · prototype

```
FReply SSpinBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557720)

<a id="sym-1563051"></a>

## SSpinBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 276 · prototype

```
FReply SSpinBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557721)

<a id="sym-1563052"></a>

## SSpinBox::HasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 278 · prototype

```
bool SSpinBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557722)

<a id="sym-1563053"></a>

## SSpinBox::GetValueAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 281 · prototype

```
TAttribute<NumericType> SSpinBox::GetValueAttribute() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557723)

Комментарий исходника

```
Return the Value attribute
```

<a id="sym-1563054"></a>

## SSpinBox::GetValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 284 · prototype

```
NumericType SSpinBox::GetValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557724)

Комментарий исходника

```
See the Value attribute
```

<a id="sym-1563055"></a>

## SSpinBox::SetValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 286 · prototype

```
void SSpinBox::SetValue(TAttribute<NumericType> InValueAttribute,const bool bShouldCommit=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557725)

<a id="sym-1563056"></a>

## SSpinBox::GetMinValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 289 · prototype

```
NumericType SSpinBox::GetMinValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557726)

Комментарий исходника

```
See the MinValue attribute
```

<a id="sym-1563057"></a>

## SSpinBox::SetMinValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 291 · prototype

```
void SSpinBox::SetMinValue(TAttribute<TOptional<NumericType>> InMinValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557727)

<a id="sym-1563058"></a>

## SSpinBox::GetMaxValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 294 · prototype

```
NumericType SSpinBox::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557728)

Комментарий исходника

```
See the MaxValue attribute
```

<a id="sym-1563059"></a>

## SSpinBox::SetMaxValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 296 · prototype

```
void SSpinBox::SetMaxValue(TAttribute<TOptional<NumericType>> InMaxValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557729)

<a id="sym-1563060"></a>

## SSpinBox::IsMinSliderValueBound

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 299 · prototype

```
bool SSpinBox::IsMinSliderValueBound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557730)

Комментарий исходника

```
See the MinSliderValue attribute
```

<a id="sym-1563061"></a>

## SSpinBox::GetMinSliderValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 301 · prototype

```
NumericType SSpinBox::GetMinSliderValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557731)

<a id="sym-1563062"></a>

## SSpinBox::SetMinSliderValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 303 · prototype

```
void SSpinBox::SetMinSliderValue(TAttribute<TOptional<NumericType>> InMinSliderValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557732)

<a id="sym-1563063"></a>

## SSpinBox::IsMaxSliderValueBound

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 306 · prototype

```
bool SSpinBox::IsMaxSliderValueBound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557733)

Комментарий исходника

```
See the MaxSliderValue attribute
```

<a id="sym-1563064"></a>

## SSpinBox::GetMaxSliderValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 308 · prototype

```
NumericType SSpinBox::GetMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557734)

<a id="sym-1563065"></a>

## SSpinBox::SetMaxSliderValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 310 · prototype

```
void SSpinBox::SetMaxSliderValue(TAttribute<TOptional<NumericType>> InMaxSliderValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557735)

<a id="sym-1563066"></a>

## SSpinBox::GetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 313 · prototype

```
int32 SSpinBox::GetMinFractionalDigits() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557736)

Комментарий исходника

```
See the MinFractionalDigits attribute
```

<a id="sym-1563067"></a>

## SSpinBox::SetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 315 · prototype

```
void SSpinBox::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & InMinFractionalDigits)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557737)

<a id="sym-1563068"></a>

## SSpinBox::GetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 318 · prototype

```
int32 SSpinBox::GetMaxFractionalDigits() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557738)

Комментарий исходника

```
See the MaxFractionalDigits attribute
```

<a id="sym-1563069"></a>

## SSpinBox::SetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 320 · prototype

```
void SSpinBox::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & InMaxFractionalDigits)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557739)

<a id="sym-1563070"></a>

## SSpinBox::GetAlwaysUsesDeltaSnap

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 323 · prototype

```
bool SSpinBox::GetAlwaysUsesDeltaSnap() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557740)

Комментарий исходника

```
See the AlwaysUsesDeltaSnap attribute
```

<a id="sym-1563071"></a>

## SSpinBox::SetAlwaysUsesDeltaSnap

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 324 · prototype

```
void SSpinBox::SetAlwaysUsesDeltaSnap(bool bNewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557741)

<a id="sym-1563072"></a>

## SSpinBox::GetEnableSlider

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 327 · prototype

```
bool SSpinBox::GetEnableSlider() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557742)

Комментарий исходника

```
See the EnableSlider attribute
```

<a id="sym-1563073"></a>

## SSpinBox::SetEnableSlider

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 328 · prototype

```
void SSpinBox::SetEnableSlider(bool bNewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557743)

<a id="sym-1563074"></a>

## SSpinBox::GetDelta

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 331 · prototype

```
NumericType SSpinBox::GetDelta() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557744)

Комментарий исходника

```
See the Delta attribute
```

<a id="sym-1563075"></a>

## SSpinBox::SetDelta

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 332 · prototype

```
void SSpinBox::SetDelta(NumericType InDelta)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557745)

<a id="sym-1563076"></a>

## SSpinBox::GetSliderExponent

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 335 · prototype

```
float SSpinBox::GetSliderExponent() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557746)

Комментарий исходника

```
See the SliderExponent attribute
```

<a id="sym-1563077"></a>

## SSpinBox::SetSliderExponent

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 336 · prototype

```
void SSpinBox::SetSliderExponent(TAttribute<float> InSliderExponent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557747)

<a id="sym-1563078"></a>

## SSpinBox::GetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 339 · prototype

```
float SSpinBox::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557748)

Комментарий исходника

```
See the MinDesiredWidth attribute
```

<a id="sym-1563079"></a>

## SSpinBox::SetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 340 · prototype

```
void SSpinBox::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557749)

<a id="sym-1563080"></a>

## SSpinBox::GetWidgetStyle

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 342 · prototype

```
const FSpinBoxStyle * SSpinBox::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557750)

<a id="sym-1563081"></a>

## SSpinBox::SetWidgetStyle

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 343 · prototype

```
void SSpinBox::SetWidgetStyle(const FSpinBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557751)

<a id="sym-1563082"></a>

## SSpinBox::InvalidateStyle

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 344 · prototype

```
void SSpinBox::InvalidateStyle()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557752)

<a id="sym-1563083"></a>

## SSpinBox::SetTextBlockFont

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 346 · prototype

```
void SSpinBox::SetTextBlockFont(FSlateFontInfo InFont)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557753)

<a id="sym-1563084"></a>

## SSpinBox::SetTextJustification

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 347 · prototype

```
void SSpinBox::SetTextJustification(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557754)

<a id="sym-1563085"></a>

## SSpinBox::SetTextClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 348 · prototype

```
void SSpinBox::SetTextClearKeyboardFocusOnCommit(bool bNewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557755)

<a id="sym-1563086"></a>

## SSpinBox::SetTextRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 349 · prototype

```
void SSpinBox::SetTextRevertTextOnEscape(bool bNewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557757)

<a id="sym-1563087"></a>

## SSpinBox::SetTextSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 350 · prototype

```
void SSpinBox::SetTextSelectAllTextOnCommit(bool bNewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557756)

<a id="sym-1563088"></a>

## SSpinBox::ResetCachedValueString

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 353 · prototype

```
void SSpinBox::ResetCachedValueString()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557776)

Комментарий исходника

```
Reset the cached string. Typically used when the value is the same but the display format changed (through the callback).
```

<a id="sym-1563089"></a>

## SSpinBox::EnterTextMode

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 357 · prototype

```
void SSpinBox::EnterTextMode()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557758)

Комментарий исходника

```
Make the spinbox switch to keyboard-based input mode.
```

<a id="sym-1563090"></a>

## SSpinBox::ExitTextMode

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 360 · prototype

```
void SSpinBox::ExitTextMode()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557759)

Комментарий исходника

```
Make the spinbox switch to mouse-based input mode.
```

<a id="sym-1563091"></a>

## SSpinBox::GetValueAsString

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 363 · prototype

```
FString SSpinBox::GetValueAsString() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557760)

Комментарий исходника

```
@return the value being observed by the spinbox as a string
```

<a id="sym-1563092"></a>

## SSpinBox::GetValueAsText

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 366 · prototype

```
FText SSpinBox::GetValueAsText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557761)

Комментарий исходника

```
@return the value being observed by the spinbox as FText - todo: spinbox FText support (reimplement me)
```

<a id="sym-1563093"></a>

## SSpinBox::GetDisplayValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 369 · prototype

```
FText SSpinBox::GetDisplayValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557762)

Комментарий исходника

```
@return the value to be displayed when not manually editing text
```

<a id="sym-1563094"></a>

## SSpinBox::TextField_OnTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 376 · prototype

```
void SSpinBox::TextField_OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557763)

Комментарий исходника

```
Invoked when the text in the text field changes

@param NewText		The value of the text in the text field
```

<a id="sym-1563095"></a>

## SSpinBox::TextField_OnTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 384 · prototype

```
void SSpinBox::TextField_OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557764)

Комментарий исходника

```
Invoked when the text field commits its text.

@param NewText		The value of text coming from the editable text field.
@param CommitInfo	Information about the source of the commit
```

<a id="sym-1563096"></a>

## SSpinBox::CommitValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 405 · prototype

```
void SSpinBox::CommitValue(NumericType NewValue,double NewSpinValue,ECommitMethod CommitMethod,ETextCommit::Type OriginalCommitInfo,const bool bShouldCommit=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557765)

Комментарий исходника

```
Call this method when the user's interaction has changed the value

@param NewValue               Value resulting from the user's interaction
@param CommitMethod           Did the user type in the value or spin to it.
@param OriginalCommitInfo	 If the user typed in the value, information about the source of the commit
@param bShouldCommit          Should the value be committed (despite the CommitMethod parameter)
```

<a id="sym-1563097"></a>

## SSpinBox::NotifyValueCommitted

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 407 · prototype

```
void SSpinBox::NotifyValueCommitted(NumericType CurrentValue) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557766)

<a id="sym-1563098"></a>

## SSpinBox::IsInTextMode

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 410 · prototype

```
bool SSpinBox::IsInTextMode() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557767)

Комментарий исходника

```
@return true when we are in keyboard-based input mode; false otherwise
```

<a id="sym-1563099"></a>

## SSpinBox::Fraction

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 413 · prototype

```
float SSpinBox::Fraction(double InValue,double InMinValue,double InMaxValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557768)

Комментарий исходника

```
Calculates range fraction. Possible to use on full numeric range
```

<a id="sym-1563100"></a>

## SSpinBox::GetInputEventMultiplier

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 417 · prototype

```
float SSpinBox::GetInputEventMultiplier(const FInputEvent & InEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557769)

Комментарий исходника

```
Returns the specific step multiplier based on the modifier keys pressed
```

<a id="sym-1563101"></a>

## SSpinBox::GetTextMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 484 · prototype

```
float SSpinBox::GetTextMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557771)

<a id="sym-1563102"></a>

## SSpinBox::IsCharacterValid

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 487 · prototype

```
bool SSpinBox::IsCharacterValid(TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557772)

Комментарий исходника

```
Check whether a typed character is valid
```

<a id="sym-1563103"></a>

## SSpinBox::RoundIfIntegerValue

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 494 · prototype

```
NumericType SSpinBox::RoundIfIntegerValue(double ValueToRound) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557773)

Комментарий исходника

```
Rounds the submitted value to the correct value if it's an integer.
For int64, not all values can be represented by a double. We can only round until we reach that limit.
This function should only be used when we drag the value. We accept that we can't drag huge numbers.
```

<a id="sym-1563104"></a>

## SSpinBox::CancelMouseCapture

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 496 · prototype

```
void SSpinBox::CancelMouseCapture()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557774)

<a id="sym-1563105"></a>

## SSpinBox::UpdateIsSpinRangeUnlimited

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 531 · prototype

```
void SSpinBox::UpdateIsSpinRangeUnlimited()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557770)

<a id="sym-1563106"></a>

## SSpinBox::GetDefaultStepSize

Source/Runtime/Slate/Public/Widgets/Input/SSpinBox.h, строка 557 · prototype

```
double SSpinBox::GetDefaultStepSize(const FInputEvent & InputEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557775)

Комментарий исходника

```
Gets the default amount to change the slider when delta is not applicable. 
Control takes priority over shift
```

<a id="sym-1563107"></a>

## SSubMenuHandler::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 18 · function

```
SSubMenuHandler::SLATE_BEGIN_ARGS(SSubMenuHandler)
```

AST · строки 18–20

```
19 Инициализирует — : _Placement( EMenuPlacement::MenuPlacement_MenuRight )
20 Пустое тело функции.
```

<a id="sym-1563108"></a>

## SSubMenuHandler::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 21 · prototype

```
SSubMenuHandler::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1563109"></a>

## SSubMenuHandler::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 32 · prototype

```
void SSubMenuHandler::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557778)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563110"></a>

## SSubMenuHandler::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 33 · prototype

```
void SSubMenuHandler::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557779)

<a id="sym-1563111"></a>

## SSubMenuHandler::ShouldSubMenuAppearHovered

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 40 · prototype

```
bool SSubMenuHandler::ShouldSubMenuAppearHovered() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557780)

Комментарий исходника

```
Returns whether or the sub-menu entry should appear hovered.  If the sub-menu is open we will always show the menu as hovered to indicate which sub-menu is open
In the case that the user is interacting in this menu we do not show the menu as hovered because we need to show what the user is actually selecting
```

<a id="sym-1563112"></a>

## SSubMenuHandler::RequestSubMenuToggle

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 50 · prototype

```
void SSubMenuHandler::RequestSubMenuToggle(bool bOpenMenu,const bool bClobber,const bool bImmediate=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557781)

Комментарий исходника

```
Requests that the sub-menu associated with this widget be toggled on or off.
It does not immediately toggle the menu.  After a set amount of time is passed the menu will toggle

@param bOpenMenu					true to open the menu, false to close the menu if one is currently open
@param bClobber					true if we want to open a menu when another menu is already open
@param const bool bImmediate		Default false, when true the menu will open immediately
```

<a id="sym-1563113"></a>

## SSubMenuHandler::CancelPendingSubMenu

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 55 · prototype

```
void SSubMenuHandler::CancelPendingSubMenu()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557782)

Комментарий исходника

```
Cancels any open requests to toggle a sub-menu
```

<a id="sym-1563114"></a>

## SSubMenuHandler::HasSubMenu

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 58 · function

```
bool SSubMenuHandler::HasSubMenu() const
```

Возвращает результат MenuAnchor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает MenuAnchor.IsValid()
```

<a id="sym-1563115"></a>

## SSubMenuHandler::IsSubMenuOpen

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 64 · prototype

```
bool SSubMenuHandler::IsSubMenuOpen() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557783)

Комментарий исходника

```
Returns TRUE if the sub-menu is open
```

<a id="sym-1563116"></a>

## SSubMenuHandler::UpdateSubMenuState

Source/Runtime/Slate/Public/Widgets/Input/SSubMenuHandler.h, строка 68 · prototype

```
EActiveTimerReturnType SSubMenuHandler::UpdateSubMenuState(double InCurrentTime,float InDeltaTime,bool bWantsOpen)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557784)

Комментарий исходника

```
One-off delayed active timer to update the open/closed state of the sub menu.
```

<a id="sym-1563117"></a>

## SSuggestionTextBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 48 · function

```
SSuggestionTextBox::SLATE_BEGIN_ARGS(SSuggestionTextBox)
```

AST · строки 48–66

```
49 Инициализирует — : _BackgroundColor(FLinearColor::White) , _BackgroundImage(FCoreStyle::Get().GetBrush("SuggestionTextBox.Background")) , _ClearKeyboardFocusOnCommit(true) , _CommitOnSuggestionSelected(false) , _ErrorReporting() , _Font( FCoreStyle::Get().GetFontStyle( TEXT( "NormalFont" ) ) ) , _ForegroundColor( FCoreStyle::Get().GetSlateColor( "InvertedForeground" ) ) , _HintText() , _IsCaretMovedWhenGainFocus (true) , _MinDesiredWidth(0.0f) , _RevertTextOnEscape(false) , _SelectAllTextOnCommit(false) , _SelectAllTextWhenFocused(false) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox") ) , _SuggestionTextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SuggestionTextBox.Text") ) , _SuggestionListMaxHeight(250.0) , _Text()
66 Пустое тело функции.
```

<a id="sym-1563118"></a>

## SSuggestionTextBox::SSuggestionTextBox

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 136 · prototype

```
SSuggestionTextBox::SSuggestionTextBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557785)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1563119"></a>

## SSuggestionTextBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 145 · prototype

```
void SSuggestionTextBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557786)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param InArgs Declaration used by the SNew() macro to construct this widget.
```

<a id="sym-1563120"></a>

## SSuggestionTextBox::GetText

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 152 · function

```
FText SSuggestionTextBox::GetText() const
```

Возвращает результат TextBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TextBox->GetText()
```

<a id="sym-1563121"></a>

## SSuggestionTextBox::SetError

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 165 · function

```
void SSuggestionTextBox::SetError(const FString & InError)
```

Передаёт управление TextBox->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает TextBox->SetError(InError)
```

<a id="sym-1563122"></a>

## SSuggestionTextBox::SetText

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 175 · prototype

```
void SSuggestionTextBox::SetText(const TAttribute<FText> & InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557787)

Комментарий исходника

```
Sets the text string currently being edited 

@param InNewText The new text string.
```

<a id="sym-1563123"></a>

## SSuggestionTextBox::ClearSuggestions

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 180 · prototype

```
void SSuggestionTextBox::ClearSuggestions()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557788)

Комментарий исходника

```
Clears the list of suggestions and hides the suggestions list.
```

<a id="sym-1563124"></a>

## SSuggestionTextBox::FocusTextBox

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 183 · prototype

```
void SSuggestionTextBox::FocusTextBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557789)

Комментарий исходника

```
Sets the keyboard focus to the text box.
```

<a id="sym-1563125"></a>

## SSuggestionTextBox::GetSelectedSuggestionString

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 190 · prototype

```
FString SSuggestionTextBox::GetSelectedSuggestionString() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557790)

Комментарий исходника

```
Gets the string value of the currently selected suggestion.

@return Suggestion string, or empty if no suggestion is selected.
```

<a id="sym-1563126"></a>

## SSuggestionTextBox::MarkActiveSuggestion

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 193 · prototype

```
void SSuggestionTextBox::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557791)

Комментарий исходника

```
Highlights the selected suggestion in the suggestion list.
```

<a id="sym-1563127"></a>

## SSuggestionTextBox::SetSuggestions

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 201 · prototype

```
void SSuggestionTextBox::SetSuggestions(TArray<FString> & SuggestionStrings,bool InHistoryMode)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557792)

Комментарий исходника

```
Sets the list of suggestions.

@param SuggestionStrings The suggestion strings.
@param InHistoryMode Whether the suggestions represent the input history.
```

<a id="sym-1563128"></a>

## SSuggestionTextBox::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 207 · prototype

```
void SSuggestionTextBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557793)

<a id="sym-1563129"></a>

## SSuggestionTextBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 208 · prototype

```
FReply SSuggestionTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557794)

<a id="sym-1563130"></a>

## SSuggestionTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 209 · prototype

```
bool SSuggestionTextBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557795)

<a id="sym-1563131"></a>

## SSuggestionTextBox::HandleSuggestionListViewGenerateRow

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 214 · prototype

```
TSharedRef<ITableRow> SSuggestionTextBox::HandleSuggestionListViewGenerateRow(TSharedPtr<FString> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557796)

Комментарий исходника

```
Callback for generating a row widget for the suggestion list view.
```

<a id="sym-1563132"></a>

## SSuggestionTextBox::HandleSuggestionListViewSelectionChanged

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 217 · prototype

```
void SSuggestionTextBox::HandleSuggestionListViewSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557797)

Комментарий исходника

```
Callback for changing the selected suggestion.
```

<a id="sym-1563133"></a>

## SSuggestionTextBox::HandleSuggestionListWidgetHighlightText

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 220 · prototype

```
FText SSuggestionTextBox::HandleSuggestionListWidgetHighlightText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557798)

Комментарий исходника

```
Callback for getting the highlight string in a suggestion list row widget.
```

<a id="sym-1563134"></a>

## SSuggestionTextBox::HandleTextBoxTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 223 · prototype

```
void SSuggestionTextBox::HandleTextBoxTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557799)

Комментарий исходника

```
Callback for changing the text box input.
```

<a id="sym-1563135"></a>

## SSuggestionTextBox::HandleTextBoxTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 226 · prototype

```
void SSuggestionTextBox::HandleTextBoxTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557800)

Комментарий исходника

```
Callback committing the text box input.
```

<a id="sym-1563136"></a>

## SSuggestionTextBox::OnGlobalFocusChanging

Source/Runtime/Slate/Public/Widgets/Input/SSuggestionTextBox.h, строка 229 · prototype

```
void SSuggestionTextBox::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557801)

Комментарий исходника

```
Called when global focus changes so we can detect when to close the SuggestionList.
```

<a id="sym-1563137"></a>

## STextComboBox::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 25 · prototype

```
STextComboBox::DECLARE_DELEGATE_RetVal_OneParam(FString,FGetTextComboLabel,TSharedPtr<FString>)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetTextComboLabel,TSharedPtr<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1563138"></a>

## STextComboBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 28 · function

```
STextComboBox::SLATE_BEGIN_ARGS(STextComboBox)
```

AST · строки 28–34

```
29 Инициализирует — : _ComboBoxStyle(&FCoreStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox")) , _ButtonStyle(nullptr) , _ColorAndOpacity( FSlateColor::UseForeground() ) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _OnGetTextLabelForItem()
34 Пустое тело функции.
```

<a id="sym-1563139"></a>

## STextComboBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 36 · prototype

```
STextComboBox::SLATE_STYLE_ARGUMENT(FComboBoxStyle,ComboBoxStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1563140"></a>

## STextComboBox::MakeItemWidget

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 69 · prototype

```
TSharedRef<SWidget> STextComboBox::MakeItemWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557805)

Комментарий исходника

```
Called to create a widget for each string
```

<a id="sym-1563141"></a>

## STextComboBox::SetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 71 · prototype

```
void STextComboBox::SetSelectedItem(TSharedPtr<FString> NewSelection)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557807)

<a id="sym-1563142"></a>

## STextComboBox::GetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 74 · function

```
TSharedPtr<FString> STextComboBox::GetSelectedItem()
```

AST · строки 74–77

```
76 Возвращает SelectedItem
```

<a id="sym-1563143"></a>

## STextComboBox::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 80 · function

```
void STextComboBox::SetItemsSource(const TArray<TSharedPtr<FString>> * InListItemsSource)
```

Передаёт управление StringCombo->SetItemsSource с аргументами InListItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает StringCombo->SetItemsSource(InListItemsSource)
```

<a id="sym-1563144"></a>

## STextComboBox::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 86 · function

```
void STextComboBox::SetItemsSource(TSharedRef<::UE::Slate::Containers::TObservableArray<TSharedPtr<FString>>> InListItemsSource)
```

Передаёт управление StringCombo->SetItemsSource с аргументами InListItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает StringCombo->SetItemsSource(InListItemsSource)
```

<a id="sym-1563145"></a>

## STextComboBox::ClearItemsSource

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 92 · function

```
void STextComboBox::ClearItemsSource()
```

Передаёт управление StringCombo->ClearItemsSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает StringCombo->ClearItemsSource()
```

<a id="sym-1563146"></a>

## STextComboBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 98 · function

```
void STextComboBox::SetStyle(const FComboBoxStyle * InComboStyle)
```

Передаёт управление StringCombo->SetStyle с аргументами InComboStyle. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает StringCombo->SetStyle(InComboStyle)
```

<a id="sym-1563147"></a>

## STextComboBox::IsOpen

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 104 · function

```
bool STextComboBox::IsOpen() const
```

Возвращает результат StringCombo->IsOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает StringCombo->IsOpen()
```

<a id="sym-1563148"></a>

## STextComboBox::RefreshOptions

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 110 · prototype

```
void STextComboBox::RefreshOptions()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557808)

Комментарий исходника

```
Request to reload the text options in the combobox from the OptionsSource attribute
```

<a id="sym-1563149"></a>

## STextComboBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 113 · prototype

```
void STextComboBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557809)

Комментарий исходника

```
Clears the selected item in the text combo
```

<a id="sym-1563150"></a>

## STextComboBox::OnGetSelection

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 116 · function

```
TSharedPtr<FString> STextComboBox::OnGetSelection() const
```

AST · строки 116–116

```
116 Возвращает SelectedItem
```

<a id="sym-1563151"></a>

## STextComboBox::OnSelectionChanged

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 119 · prototype

```
void STextComboBox::OnSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557806)

Комментарий исходника

```
Called when selection changes in the combo pop-up
```

<a id="sym-1563152"></a>

## STextComboBox::GetSelectedTextLabel

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 122 · prototype

```
FText STextComboBox::GetSelectedTextLabel() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557804)

Комментарий исходника

```
Helper method to get the text for a given item in the combo box
```

<a id="sym-1563153"></a>

## STextComboBox::GetItemTextLabel

Source/Runtime/Slate/Public/Widgets/Input/STextComboBox.h, строка 124 · prototype

```
FText STextComboBox::GetItemTextLabel(TSharedPtr<FString> StringItem) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557803)

<a id="sym-1563154"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTextChosen,const FString &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextChosen,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563155"></a>

## STextComboPopup::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 31 · function

```
STextComboPopup::SLATE_BEGIN_ARGS(STextComboPopup)
```

AST · строки 31–31

```
31 Инициализирует — : _AutoFocus(true)
31 Пустое тело функции.
```

<a id="sym-1563156"></a>

## STextComboPopup::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 34 · prototype

```
STextComboPopup::SLATE_ARGUMENT(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Label, placed before combo box
```

<a id="sym-1563157"></a>

## STextComboPopup::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 50 · prototype

```
FReply STextComboPopup::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557817)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563158"></a>

## STextComboPopup::MakeItemWidget

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 53 · prototype

```
TSharedRef<SWidget> STextComboPopup::MakeItemWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557812)

Комментарий исходника

```
Called to create a widget for each string
```

<a id="sym-1563159"></a>

## STextComboPopup::OnOK

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 55 · prototype

```
FReply STextComboPopup::OnOK()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557815)

Комментарий исходника

```
Called when 'OK' button is pressed
```

<a id="sym-1563160"></a>

## STextComboPopup::FocusDefaultWidget

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 58 · prototype

```
void STextComboPopup::FocusDefaultWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557816)

Комментарий исходника

```
focuses the control on the OK button
```

<a id="sym-1563161"></a>

## STextComboPopup::OnGetSelection

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 61 · function

```
TSharedPtr<FString> STextComboPopup::OnGetSelection() const
```

AST · строки 61–61

```
61 Возвращает SelectedItem
```

<a id="sym-1563162"></a>

## STextComboPopup::OnSelectionChanged

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 64 · prototype

```
void STextComboPopup::OnSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557814)

Комментарий исходника

```
Called when selection changes in the combo popup
```

<a id="sym-1563163"></a>

## STextComboPopup::GetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 67 · prototype

```
FText STextComboPopup::GetSelectedItem() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557813)

Комментарий исходника

```
Returns the item to select in the combo popup
```

<a id="sym-1563164"></a>

## STextComboPopup::TickAutoFocus

Source/Runtime/Slate/Public/Widgets/Input/STextComboPopup.h, строка 70 · prototype

```
EActiveTimerReturnType STextComboPopup::TickAutoFocus(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557811)

Комментарий исходника

```
Called when AutoFocussing to automatically set focus to this widget
```

<a id="sym-1563165"></a>

## STextEntryPopup::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 17 · function

```
STextEntryPopup::SLATE_BEGIN_ARGS(STextEntryPopup)
```

AST · строки 17–21

```
18 Инициализирует — : _SelectAllTextWhenFocused( false ) , _MaxWidth( 0.0f ) , _AutoFocus(true)
21 Пустое тело функции.
```

<a id="sym-1563166"></a>

## STextEntryPopup::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 24 · prototype

```
STextEntryPopup::SLATE_ARGUMENT(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Label, placed before text entry box
```

<a id="sym-1563167"></a>

## STextEntryPopup::FocusDefaultWidget

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 61 · prototype

```
void STextEntryPopup::FocusDefaultWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557820)

Комментарий исходника

```
@return the widget that we want to be focused when the popup is shown
```

<a id="sym-1563168"></a>

## STextEntryPopup::SetError

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 68 · prototype

```
void STextEntryPopup::SetError(const FText & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557821)

Комментарий исходника

```
If InError is a non-empty string the TextBox will use the ErrorReporting widget provided during construction
If no error reporting was provided, the TextBox will create a default error reporter.
@param InError An error string used to give extra information about an error
```

<a id="sym-1563169"></a>

## STextEntryPopup::SetError

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 69 · prototype

```
void STextEntryPopup::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557822)

<a id="sym-1563170"></a>

## STextEntryPopup::TickAutoFocus

Source/Runtime/Slate/Public/Widgets/Input/STextEntryPopup.h, строка 80 · prototype

```
EActiveTimerReturnType STextEntryPopup::TickAutoFocus(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557819)

Комментарий исходника

```
Called when AutoFocussing to automatically set focus to this widget
```

<a id="sym-1563171"></a>

## SNumericVectorInputBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 30 · prototype

```
SNumericVectorInputBox::DECLARE_DELEGATE_OneParam(FOnNumericValueChanged,NumericType)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563172"></a>

## SNumericVectorInputBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 33 · prototype

```
SNumericVectorInputBox::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1563173"></a>

## SNumericVectorInputBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 36 · prototype

```
SNumericVectorInputBox::DECLARE_DELEGATE_OneParam(FOnVectorValueChanged,VectorType)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVectorValueChanged,VectorType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563174"></a>

## SNumericVectorInputBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 39 · prototype

```
SNumericVectorInputBox::DECLARE_DELEGATE_TwoParams(FOnVectorValueCommitted,VectorType,ETextCommit::Type)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVectorValueCommitted,VectorType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1563175"></a>

## SNumericVectorInputBox::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 42 · prototype

```
SNumericVectorInputBox::DECLARE_DELEGATE_ThreeParams(FOnConstrainVector,int32,VectorType,VectorType &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConstrainVector,int32,VectorType,VectorType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1563176"></a>

## SNumericVectorInputBox::FVectorXArguments::FVectorXArguments

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 55 · function

```
FORCENOINLINE SNumericVectorInputBox::FVectorXArguments::FVectorXArguments()
```

Границы Ctags · строки 55–67

```
59 Если (NumberOfComponents == 3)
61   Если (AxisDisplayInfo::UseForwardRightUpDisplayNames())
63     Вызывает _XDisplayName.Set(AxisDisplayInfo::GetAxisDisplayName(EAxisList::X))
66 Вызывает _XColor.Set(AxisDisplayInfo::GetAxisColor(EAxisList::X))
```

<a id="sym-1563177"></a>

## SNumericVectorInputBox::FVectorYArguments::FVectorYArguments

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 105 · function

```
FORCENOINLINE SNumericVectorInputBox::FVectorYArguments::FVectorYArguments()
```

Границы Ctags · строки 105–117

```
109 Если (NumberOfComponents == 3)
111   Если (AxisDisplayInfo::UseForwardRightUpDisplayNames())
113     Вызывает _YDisplayName.Set(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Y))
116 Вызывает _YColor.Set(AxisDisplayInfo::GetAxisColor(EAxisList::Y))
```

<a id="sym-1563178"></a>

## SNumericVectorInputBox::FVectorZArguments::FVectorZArguments

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 155 · function

```
FORCENOINLINE SNumericVectorInputBox::FVectorZArguments::FVectorZArguments()
```

Границы Ctags · строки 155–167

```
159 Если (NumberOfComponents == 3)
161   Если (AxisDisplayInfo::UseForwardRightUpDisplayNames())
163     Вызывает _ZDisplayName.Set(AxisDisplayInfo::GetAxisDisplayName(EAxisList::Z))
166 Вызывает _ZColor.Set(AxisDisplayInfo::GetAxisColor(EAxisList::Z))
```

<a id="sym-1563179"></a>

## SNumericVectorInputBox::FVectorWArguments::FVectorWArguments

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 205 · function

```
FORCENOINLINE SNumericVectorInputBox::FVectorWArguments::FVectorWArguments()
```

Границы Ctags · строки 205–213

```
209 Если (NumberOfComponents >= 4)
211   Вызывает _WColor.Set(SNumericEntryBox<NumericType>::LilacLabelBackgroundColor)
```

<a id="sym-1563180"></a>

## SNumericVectorInputBox::FArguments::FArguments

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 254 · function

```
FORCENOINLINE SNumericVectorInputBox::FArguments::FArguments()
```

Границы Ctags · строки 254–266

```
266 Пустое тело функции.
```

<a id="sym-1563181"></a>

## SNumericVectorInputBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 341 · function

```
void SNumericVectorInputBox::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 341–471

```
343 Записывает в bUseVectorGetter значение true
345 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
347 Операция — ChildSlot [ HorizontalBox ]
352 Записывает в VectorAttribute значение InArgs._Vector
353 Записывает в OnVectorValueChanged значение InArgs._OnVectorChanged
354 Записывает в OnVectorValueCommitted значение InArgs._OnVectorCommitted
356 Если (!VectorAttribute.IsBound() && !VectorAttribute.IsSet())
358   Записывает в bUseVectorGetter значение false
360   Записывает в VectorAttribute значение TAttribute<TOptional<VectorType>>::CreateLambda([InArgs]() -> TOptional<VectorType> { if constexpr (NumberOfComponents == 2) { TOptional<NumericType> X = InArgs._X.Get(); TOptional<NumericType> Y = InArgs._Y.Get(); if(X.IsSet() && Y.IsSet()) { return VectorType(X.GetValue(), Y.GetValue()); } } if constexpr (NumberOfComponents == 3) { TOptional<NumericType> X = InArgs._X.Get(); TOptional<NumericType> Y = InArgs._Y.Get(); TOptional<NumericType> Z = InArgs._Z.Get(); if(X.IsSet() && Y.IsSet() && Z.IsSet()) { return VectorType(X.GetValue(), Y.GetValue(), Z.GetValue()); } } if constexpr (NumberOfComponents == 4) { TOptional<NumericType> X = InArgs._X.Get(); TOptional<NumericType> Y = InArgs._Y.Get(); TOptional<NumericType> Z = InArgs._Z.Get(); TOptional<NumericType> W = InArgs._W.Get(); if(X.IsSet() && Y.IsSet() && Z.IsSet() && W.IsSet()) { return VectorType(X.GetValue(), Y.GetValue(), Z.GetValue(), W.GetValue()); } } return TOptional<VectorType>(); })
397 Если (!OnVectorValueChanged.IsBound())
399   Записывает в OnVectorValueChanged значение FOnVectorValueChanged::CreateLambda([InArgs](VectorType Vector) { if constexpr (NumberOfComponents >= 1) { InArgs._OnXChanged.ExecuteIfBound(Vector.X); } if constexpr (NumberOfComponents >= 2) { InArgs._OnYChanged.ExecuteIfBound(Vector.Y); } if constexpr (NumberOfComponents >= 3) { InArgs._OnZChanged.ExecuteIfBound(Vector.Z); } if constexpr (NumberOfComponents >= 4) { InArgs._OnWChanged.ExecuteIfBound(Vector.W); } })
419 Если (!OnVectorValueCommitted.IsBound())
421   Записывает в OnVectorValueCommitted значение FOnVectorValueCommitted::CreateLambda([InArgs](VectorType Vector, ETextCommit::Type CommitType) { if constexpr (NumberOfComponents >= 1) { InArgs._OnXCommitted.ExecuteIfBound(Vector.X, CommitType); } if constexpr (NumberOfComponents >= 2) { InArgs._OnYCommitted.ExecuteIfBound(Vector.Y, CommitType); } if constexpr (NumberOfComponents >= 3) { InArgs._OnZCommitted.ExecuteIfBound(Vector.Z, CommitType); } if constexpr (NumberOfComponents >= 4) { InArgs._OnWCommitted.ExecuteIfBound(Vector.W, CommitType); } })
442 Операция — using ComponentConstructorFn = void (ThisClass::*)(const FArguments&, TSharedRef<SHorizontalBox>);
443 Объявляет — TStaticArray<ComponentConstructorFn, NumberOfComponents> ComponentConstructors;
445 Если (NumberOfComponents >= 1)
447   Записывает в ComponentConstructors[0] значение ComponentConstructorFn(&ThisClass::ConstructX)
449 Если (NumberOfComponents >= 2)
451   Записывает в ComponentConstructors[1] значение ComponentConstructorFn(&ThisClass::ConstructY)
453 Если (NumberOfComponents >= 3)
455   Записывает в ComponentConstructors[2] значение ComponentConstructorFn(&ThisClass::ConstructZ)
457 Если (NumberOfComponents >= 4)
459   Записывает в ComponentConstructors[3] значение ComponentConstructorFn(&ThisClass::ConstructW)
463 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumberOfComponents; ++ComponentIndex)
465   Объявляет — int32 ConstructorIndex = InArgs._Swizzle[ComponentIndex];
466   Если (ensureMsgf(ConstructorIndex < NumberOfComponents, TEXT("Invalid swizzle index (%d >= %d)"), ConstructorIndex, NumberOfComponents))
468     Вызывает (this->*ComponentConstructors[ConstructorIndex])(InArgs, HorizontalBox)
```

<a id="sym-1563182"></a>

## SNumericVectorInputBox::Construct::__anon924aec280102

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 361 · function

```
TOptional<VectorType> SNumericVectorInputBox::Construct::__anon924aec280102()
```

Лямбда AST · строки 361–394

```
360 Захват лямбды — [InArgs]
362 Если (NumberOfComponents == 2)
364   Объявляет — TOptional<NumericType> X = InArgs._X.Get();
365   Объявляет — TOptional<NumericType> Y = InArgs._Y.Get();
366   Если (X.IsSet() && Y.IsSet())
368     Возвращает VectorType(X.GetValue(), Y.GetValue())
371 Если (NumberOfComponents == 3)
373   Объявляет — TOptional<NumericType> X = InArgs._X.Get();
374   Объявляет — TOptional<NumericType> Y = InArgs._Y.Get();
375   Объявляет — TOptional<NumericType> Z = InArgs._Z.Get();
376   Если (X.IsSet() && Y.IsSet() && Z.IsSet())
378     Возвращает VectorType(X.GetValue(), Y.GetValue(), Z.GetValue())
381 Если (NumberOfComponents == 4)
383   Объявляет — TOptional<NumericType> X = InArgs._X.Get();
384   Объявляет — TOptional<NumericType> Y = InArgs._Y.Get();
385   Объявляет — TOptional<NumericType> Z = InArgs._Z.Get();
386   Объявляет — TOptional<NumericType> W = InArgs._W.Get();
387   Если (X.IsSet() && Y.IsSet() && Z.IsSet() && W.IsSet())
389     Возвращает VectorType(X.GetValue(), Y.GetValue(), Z.GetValue(), W.GetValue())
393 Возвращает TOptional<VectorType>()
```

<a id="sym-1563183"></a>

## SNumericVectorInputBox::Construct::__anon924aec280202

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 400 · function

```
SNumericVectorInputBox::Construct::__anon924aec280202(VectorType Vector)
```

Лямбда AST · строки 400–417

```
399 Захват лямбды — [InArgs]
401 Если (NumberOfComponents >= 1)
403   Вызывает InArgs._OnXChanged.ExecuteIfBound(Vector.X)
405 Если (NumberOfComponents >= 2)
407   Вызывает InArgs._OnYChanged.ExecuteIfBound(Vector.Y)
409 Если (NumberOfComponents >= 3)
411   Вызывает InArgs._OnZChanged.ExecuteIfBound(Vector.Z)
413 Если (NumberOfComponents >= 4)
415   Вызывает InArgs._OnWChanged.ExecuteIfBound(Vector.W)
```

<a id="sym-1563184"></a>

## SNumericVectorInputBox::Construct::__anon924aec280302

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 422 · function

```
SNumericVectorInputBox::Construct::__anon924aec280302(VectorType Vector, ETextCommit::Type CommitType)
```

Лямбда AST · строки 422–439

```
421 Захват лямбды — [InArgs]
423 Если (NumberOfComponents >= 1)
425   Вызывает InArgs._OnXCommitted.ExecuteIfBound(Vector.X, CommitType)
427 Если (NumberOfComponents >= 2)
429   Вызывает InArgs._OnYCommitted.ExecuteIfBound(Vector.Y, CommitType)
431 Если (NumberOfComponents >= 3)
433   Вызывает InArgs._OnZCommitted.ExecuteIfBound(Vector.Z, CommitType)
435 Если (NumberOfComponents >= 4)
437   Вызывает InArgs._OnWCommitted.ExecuteIfBound(Vector.W, CommitType)
```

<a id="sym-1563185"></a>

## SNumericVectorInputBox::ConstructComponent

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 477 · function

```
void SNumericVectorInputBox::ConstructComponent(int32 ComponentIndex,const FArguments & InArgs,const TAttribute<FLinearColor> & LabelColor,const TAttribute<FText> & ComponentDisplayName,TSharedRef<SHorizontalBox> & HorizontalBox,const TAttribute<TOptional<NumericType>> & Component,const FOnNumericValueChanged & OnComponentChanged,const FOnNumericValueCommitted & OnComponentCommitted,const TAttribute<ECheckBoxState> ToggleChecked,const FOnCheckStateChanged & OnToggleChanged,const FMenuExtensionDelegate & OnContextMenuExtenderComponent,const FSimpleDelegate & OnComponentBeginSliderMovement,const FOnNumericValueChanged & OnComponentEndSliderMovement)
```

AST · строки 477–545

```
491 Объявляет — TSharedRef<SWidget> LabelWidget = SNullWidget::NullWidget;
492 Если (InArgs._bColorAxisLabels)
494   Записывает в LabelWidget значение SNumericEntryBox<NumericType>::BuildNarrowColorLabel(LabelColor.Get())
497 Объявляет — TStringBuilder<32> ToolTipTextFormatString;
498 Если (ComponentDisplayName.IsSet())
500   Вызывает ToolTipTextFormatString.Append(FText::Format(NSLOCTEXT("SVectorInputBox", "ToolTipTextFormatDisplayName", "{0}: "), ComponentDisplayName.Get()).ToString())
502 Вызывает ToolTipTextFormatString.Append(TEXT("{0}"))
504 Объявляет — TAttribute<TOptional<NumericType>> Value = CreatePerComponentGetter(ComponentIndex, Component, VectorAttribute);
507 Объявляет — TGuardValue<bool> UseVectorGetterGuard(bUseVectorGetter, true);
509 Операция — HorizontalBox->AddSlot() [ SNew(SNumericEntryBox<NumericType>) .AllowSpin(InArgs._AllowSpin) .EditableTextBoxStyle(InArgs._EditableTextBoxStyle) .SpinBoxStyle(InArgs._SpinBoxStyle) .Font(InArgs._Font) .Value(Value) .OnValueChanged(CreatePerComponentChanged(ComponentIndex, OnComponentChanged, InArgs._ConstrainVector)) .OnValueCommitted(CreatePerComponentCommitted(ComponentIndex, OnComponentCommitted, InArgs._ConstrainVector)) .ToolTipTextFormat(TAttribute<TOptional<FTextFormat>>(FText::FromString(ToolTipTextFormatString.ToString()))) .UndeterminedString(NSLOCTEXT("SVectorInputBox", "MultipleValues", "Multiple Values")) .ContextMenuExtender(OnContextMenuExtenderComponent) .TypeInterface(InArgs._TypeInterface) .MinFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMinFractionalDigits() : TOptional<int32>()) .MaxFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMaxFractionalDigits() : TOptional<int32>()) .MinValue(CreatePerComponentGetter(ComponentIndex, TOptional<NumericType>(), InArgs._MinVector)) .MaxValue(CreatePerComponentGetter(ComponentIndex, TOptional<NumericType>(), InArgs._MaxVector)) .MinSliderValue(CreatePerComponentGetter(ComponentIndex, TOptional<NumericType>(), InArgs._MinSliderVector)) .MaxSliderValue(CreatePerComponentGetter(ComponentIndex, TOptional<NumericType>(), InArgs._MaxSliderVector)) .LinearDeltaSensitivity(InArgs._LinearDeltaSensitivity) .Delta(InArgs._SpinDelta) .OnBeginSliderMovement(CreatePerComponentSliderMovementEvent(InArgs._OnBeginSliderMovement, OnComponentBeginSliderMovement)) .OnEndSliderMovement(CreatePerComponentSliderMovementEvent<FOnNumericValueChanged, NumericType>(InArgs._OnEndSliderMovement, OnComponentEndSliderMovement)) .LabelPadding(FMargin(3.f)) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ LabelWidget ] .DisplayToggle(InArgs._DisplayToggle) .TogglePadding(InArgs._TogglePadding) .ToggleChecked(ToggleChecked) .OnToggleChanged(OnToggleChanged) .PreventThrottling(InArgs._PreventThrottling) ]
```

<a id="sym-1563186"></a>

## SNumericVectorInputBox::ConstructX

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 550 · function

```
void SNumericVectorInputBox::ConstructX(const FArguments & InArgs,TSharedRef<SHorizontalBox> HorizontalBox)
```

Передаёт управление ConstructComponent с аргументами 0, InArgs, InArgs._XColor, InArgs._XDisplayName, HorizontalBox, InArgs._X, InArgs._OnXChanged, InArgs._OnXCommitted, InArgs._ToggleXChecked, InArgs._OnToggleXChanged, InArgs._ContextMenuExtenderX, InArgs._OnXBeginSliderMovement, InArgs._OnXEndSliderMovement . Сам вызов записан как отдельная инструкция.

AST · строки 550–566

```
552 Вызывает ConstructComponent(0, InArgs, InArgs._XColor, InArgs._XDisplayName, HorizontalBox, InArgs._X, InArgs._OnXChanged, InArgs._OnXCommitted, InArgs._ToggleXChecked, InArgs._OnToggleXChanged, InArgs._ContextMenuExtenderX, InArgs._OnXBeginSliderMovement, InArgs._OnXEndSliderMovement )
```

<a id="sym-1563187"></a>

## SNumericVectorInputBox::ConstructY

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 571 · function

```
void SNumericVectorInputBox::ConstructY(const FArguments & InArgs,TSharedRef<SHorizontalBox> HorizontalBox)
```

Передаёт управление ConstructComponent с аргументами 1, InArgs, InArgs._YColor, InArgs._YDisplayName, HorizontalBox, InArgs._Y, InArgs._OnYChanged, InArgs._OnYCommitted, InArgs._ToggleYChecked, InArgs._OnToggleYChanged, InArgs._ContextMenuExtenderY, InArgs._OnYBeginSliderMovement, InArgs._OnYEndSliderMovement . Сам вызов записан как отдельная инструкция.

AST · строки 571–587

```
573 Вызывает ConstructComponent(1, InArgs, InArgs._YColor, InArgs._YDisplayName, HorizontalBox, InArgs._Y, InArgs._OnYChanged, InArgs._OnYCommitted, InArgs._ToggleYChecked, InArgs._OnToggleYChanged, InArgs._ContextMenuExtenderY, InArgs._OnYBeginSliderMovement, InArgs._OnYEndSliderMovement )
```

<a id="sym-1563188"></a>

## SNumericVectorInputBox::ConstructZ

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 592 · function

```
void SNumericVectorInputBox::ConstructZ(const FArguments & InArgs,TSharedRef<SHorizontalBox> HorizontalBox)
```

Передаёт управление ConstructComponent с аргументами 2, InArgs, InArgs._ZColor, InArgs._ZDisplayName, HorizontalBox, InArgs._Z, InArgs._OnZChanged, InArgs._OnZCommitted, InArgs._ToggleZChecked, InArgs._OnToggleZChanged, InArgs._ContextMenuExtenderZ, InArgs._OnZBeginSliderMovement, InArgs._OnZEndSliderMovement . Сам вызов записан как отдельная инструкция.

AST · строки 592–608

```
594 Вызывает ConstructComponent(2, InArgs, InArgs._ZColor, InArgs._ZDisplayName, HorizontalBox, InArgs._Z, InArgs._OnZChanged, InArgs._OnZCommitted, InArgs._ToggleZChecked, InArgs._OnToggleZChanged, InArgs._ContextMenuExtenderZ, InArgs._OnZBeginSliderMovement, InArgs._OnZEndSliderMovement )
```

<a id="sym-1563189"></a>

## SNumericVectorInputBox::ConstructW

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 613 · function

```
void SNumericVectorInputBox::ConstructW(const FArguments & InArgs,TSharedRef<SHorizontalBox> HorizontalBox)
```

Передаёт управление ConstructComponent с аргументами 3, InArgs, InArgs._WColor, InArgs._WDisplayName, HorizontalBox, InArgs._W, InArgs._OnWChanged, InArgs._OnWCommitted, InArgs._ToggleWChecked, InArgs._OnToggleWChanged, InArgs._ContextMenuExtenderW, InArgs._OnWBeginSliderMovement, InArgs._OnWEndSliderMovement . Сам вызов записан как отдельная инструкция.

AST · строки 613–629

```
615 Вызывает ConstructComponent(3, InArgs, InArgs._WColor, InArgs._WDisplayName, HorizontalBox, InArgs._W, InArgs._OnWChanged, InArgs._OnWCommitted, InArgs._ToggleWChecked, InArgs._OnToggleWChanged, InArgs._ContextMenuExtenderW, InArgs._OnWBeginSliderMovement, InArgs._OnWEndSliderMovement )
```

<a id="sym-1563190"></a>

## SNumericVectorInputBox::CreatePerComponentGetter

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 634 · function

```
TAttribute<TOptional<NumericType>> SNumericVectorInputBox::CreatePerComponentGetter(int32 ComponentIndex,const TAttribute<TOptional<NumericType>> & Component,const TAttribute<TOptional<VectorType>> & Vector)
```

AST · строки 634–653

```
639 Если (bUseVectorGetter && (Vector.IsBound() || Vector.IsSet()))
641   Возвращает TAttribute<TOptional<NumericType>>::CreateLambda( [ComponentIndex, Component, Vector]() -> TOptional<NumericType> { const TOptional<VectorType> OptionalVectorValue = Vector.Get(); if(OptionalVectorValue.IsSet()) { return OptionalVectorValue.GetValue()[ComponentIndex]; } return Component.Get(); })
652 Возвращает Component
```

<a id="sym-1563191"></a>

## SNumericVectorInputBox::CreatePerComponentGetter::__anon924aec280402

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 643 · function

```
TOptional<NumericType> SNumericVectorInputBox::CreatePerComponentGetter::__anon924aec280402()
```

Лямбда AST · строки 643–650

```
642 Захват лямбды — [ComponentIndex, Component, Vector]
644 Объявляет — const TOptional<VectorType> OptionalVectorValue = Vector.Get();
645 Если (OptionalVectorValue.IsSet())
647   Возвращает OptionalVectorValue.GetValue()[ComponentIndex]
649 Возвращает Component.Get()
```

<a id="sym-1563192"></a>

## SNumericVectorInputBox::CreatePerComponentChanged

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 658 · function

```
FOnNumericValueChanged SNumericVectorInputBox::CreatePerComponentChanged(int32 ComponentIndex,const FOnNumericValueChanged OnComponentChanged,const FOnConstrainVector ConstrainVector)
```

AST · строки 658–684

```
663 Если (ConstrainVector.IsBound() && OnVectorValueChanged.IsBound())
665   Возвращает FOnNumericValueChanged::CreateLambda( [ComponentIndex, OnComponentChanged, this, ConstrainVector](NumericType InValue) { const TOptional<VectorType> OptionalVectorValue = VectorAttribute.Get(); if(OptionalVectorValue.IsSet()) { VectorType VectorValue = OptionalVectorValue.GetValue(); VectorValue[ComponentIndex] = InValue; ConstrainVector.ExecuteIfBound(ComponentIndex, OptionalVectorValue.GetValue(), VectorValue); OnVectorValueChanged.Execute(VectorValue); } else { OnComponentChanged.ExecuteIfBound(InValue); } })
683 Возвращает OnComponentChanged
```

<a id="sym-1563193"></a>

## SNumericVectorInputBox::CreatePerComponentChanged::__anon924aec280502

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 667 · function

```
SNumericVectorInputBox::CreatePerComponentChanged::__anon924aec280502(NumericType InValue)
```

Лямбда AST · строки 667–681

```
666 Захват лямбды — [ComponentIndex, OnComponentChanged, this, ConstrainVector]
668 Объявляет — const TOptional<VectorType> OptionalVectorValue = VectorAttribute.Get();
669 Если (OptionalVectorValue.IsSet())
671   Объявляет — VectorType VectorValue = OptionalVectorValue.GetValue();
672   Записывает в VectorValue[ComponentIndex] значение InValue
674   Вызывает ConstrainVector.ExecuteIfBound(ComponentIndex, OptionalVectorValue.GetValue(), VectorValue)
675   Вызывает OnVectorValueChanged.Execute(VectorValue)
677 Иначе
679   Вызывает OnComponentChanged.ExecuteIfBound(InValue)
```

<a id="sym-1563194"></a>

## SNumericVectorInputBox::CreatePerComponentCommitted

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 689 · function

```
FOnNumericValueCommitted SNumericVectorInputBox::CreatePerComponentCommitted(int32 ComponentIndex,const FOnNumericValueCommitted OnComponentCommitted,const FOnConstrainVector ConstrainVector)
```

AST · строки 689–719

```
694 Если (ConstrainVector.IsBound() && OnVectorValueCommitted.IsBound())
696   Возвращает FOnNumericValueCommitted::CreateLambda( [ComponentIndex, OnComponentCommitted, this, ConstrainVector](NumericType InValue, ETextCommit::Type CommitType) { const TOptional<VectorType> OptionalVectorValue = VectorAttribute.Get(); if(OptionalVectorValue.IsSet()) { VectorType VectorValue = OptionalVectorValue.GetValue(); VectorValue[ComponentIndex] = InValue; if(ConstrainVector.IsBound()) { ConstrainVector.Execute(ComponentIndex, OptionalVectorValue.GetValue(), VectorValue); } OnVectorValueCommitted.ExecuteIfBound(VectorValue, CommitType); } else { OnComponentCommitted.ExecuteIfBound(InValue, CommitType); } })
718 Возвращает OnComponentCommitted
```

<a id="sym-1563195"></a>

## SNumericVectorInputBox::CreatePerComponentCommitted::__anon924aec280602

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 698 · function

```
SNumericVectorInputBox::CreatePerComponentCommitted::__anon924aec280602(NumericType InValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 698–716

```
697 Захват лямбды — [ComponentIndex, OnComponentCommitted, this, ConstrainVector]
699 Объявляет — const TOptional<VectorType> OptionalVectorValue = VectorAttribute.Get();
700 Если (OptionalVectorValue.IsSet())
702   Объявляет — VectorType VectorValue = OptionalVectorValue.GetValue();
703   Записывает в VectorValue[ComponentIndex] значение InValue
705   Если (ConstrainVector.IsBound())
707     Вызывает ConstrainVector.Execute(ComponentIndex, OptionalVectorValue.GetValue(), VectorValue)
710   Вызывает OnVectorValueCommitted.ExecuteIfBound(VectorValue, CommitType)
712 Иначе
714   Вызывает OnComponentCommitted.ExecuteIfBound(InValue, CommitType)
```

<a id="sym-1563196"></a>

## SNumericVectorInputBox::CreatePerComponentSliderMovementEvent

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 725 · function

```
EventType SNumericVectorInputBox::CreatePerComponentSliderMovementEvent(const EventType OnSliderMovement,const EventType OnComponentSliderMovement)
```

AST · строки 725–739

```
729 Если (OnSliderMovement.IsBound())
731   Возвращает EventType::CreateLambda( [OnSliderMovement, OnComponentSliderMovement](ArgsType... Args) { OnSliderMovement.ExecuteIfBound(Args...); OnComponentSliderMovement.ExecuteIfBound(Args...); })
738 Возвращает OnComponentSliderMovement
```

<a id="sym-1563197"></a>

## SNumericVectorInputBox::CreatePerComponentSliderMovementEvent::__anon924aec280702

Source/Runtime/Slate/Public/Widgets/Input/SVectorInputBox.h, строка 733 · function

```
SNumericVectorInputBox::CreatePerComponentSliderMovementEvent::__anon924aec280702(ArgsType... Args)
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — [OnSliderMovement, OnComponentSliderMovement]
734 Вызывает OnSliderMovement.ExecuteIfBound(Args...)
735 Вызывает OnComponentSliderMovement.ExecuteIfBound(Args...)
```

<a id="sym-1563198"></a>

## SVirtualJoystick::FControlData::Reset

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 67 · prototype

```
void SVirtualJoystick::FControlData::Reset()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557825)

Комментарий исходника

```
Reset the control to a centered/inactive state
```

<a id="sym-1563199"></a>

## SVirtualJoystick::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 111 · function

```
SVirtualJoystick::SLATE_BEGIN_ARGS(SVirtualJoystick)
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-1563200"></a>

## SVirtualJoystick::SLATE_END_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 113 · prototype

```
SVirtualJoystick::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1563201"></a>

## SVirtualJoystick::ShouldDisplayTouchInterface

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 122 · prototype

```
bool SVirtualJoystick::ShouldDisplayTouchInterface()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557829)

Комментарий исходника

```
Static function to return if external users should create/activate/etc a touch interface
Note that this function is also used internally, so even if this returns false but an SVirtualJoystick
is created, it won't actually show any controls
```

<a id="sym-1563202"></a>

## SVirtualJoystick::SetJoystickVisibility

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 127 · prototype

```
void SVirtualJoystick::SetJoystickVisibility(const bool bVisible,const bool bFade)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557842)

Комментарий исходника

```
Shows or hides the controls (for instance during cinematics)
```

<a id="sym-1563203"></a>

## SVirtualJoystick::AddControl

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 129 · prototype

```
void SVirtualJoystick::AddControl(const FControlInfo & Control)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557843)

<a id="sym-1563204"></a>

## SVirtualJoystick::ClearControls

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 130 · prototype

```
void SVirtualJoystick::ClearControls()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557844)

<a id="sym-1563205"></a>

## SVirtualJoystick::SetControls

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 131 · prototype

```
void SVirtualJoystick::SetControls(const TArray<FControlInfo> & InControls)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557845)

<a id="sym-1563206"></a>

## SVirtualJoystick::SetGlobalParameters

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 136 · prototype

```
void SVirtualJoystick::SetGlobalParameters(float InActiveOpacity,float InInactiveOpacity,float InTimeUntilDeactive,float InTimeUntilReset,float InActivationDelay,bool InbPreventReCenter,float InStartupDelay)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557828)

Комментарий исходника

```
Sets parameters that control all controls
```

<a id="sym-1563207"></a>

## SVirtualJoystick::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 138 · prototype

```
int32 SVirtualJoystick::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557832)

<a id="sym-1563208"></a>

## SVirtualJoystick::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 140 · prototype

```
FVector2D SVirtualJoystick::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557833)

<a id="sym-1563209"></a>

## SVirtualJoystick::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 142 · prototype

```
FReply SVirtualJoystick::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557835)

<a id="sym-1563210"></a>

## SVirtualJoystick::OnTouchMoved

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 143 · prototype

```
FReply SVirtualJoystick::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557836)

<a id="sym-1563211"></a>

## SVirtualJoystick::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 144 · prototype

```
FReply SVirtualJoystick::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557837)

<a id="sym-1563212"></a>

## SVirtualJoystick::Tick

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 146 · prototype

```
void SVirtualJoystick::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557840)

<a id="sym-1563213"></a>

## SVirtualJoystick::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 148 · prototype

```
bool SVirtualJoystick::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557834)

<a id="sym-1563214"></a>

## SVirtualJoystick::HandleDisplayMetricsChanged

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 152 · prototype

```
void SVirtualJoystick::HandleDisplayMetricsChanged(const FDisplayMetrics & NewDisplayMetric)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557827)

Комментарий исходника

```
Callback for handling display metrics changes.
```

<a id="sym-1563215"></a>

## SVirtualJoystick::AlignBoxIntoScreen

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 154 · prototype

```
void SVirtualJoystick::AlignBoxIntoScreen(FVector2D & Position,const FVector2D & Size,const FVector2D & ScreenSize)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557846)

<a id="sym-1563216"></a>

## SVirtualJoystick::ComputeThumbPosition

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 155 · prototype

```
FVector2D SVirtualJoystick::ComputeThumbPosition(int32 ControlIndex,const FVector2D & LocalCoord,float * OutDistanceToTouchSqr=nullptr,float * OutDistanceToEdgeSqr=nullptr)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557838)

<a id="sym-1563217"></a>

## SVirtualJoystick::HandleTouch

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 162 · prototype

```
bool SVirtualJoystick::HandleTouch(int32 ControlIndex,const FVector2D & LocalCoord,const FVector2D & ScreenSize)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557839)

Комментарий исходника

```
Process a touch event (on movement and possibly on initial touch)

@return true if the touch was successful
```

<a id="sym-1563218"></a>

## SVirtualJoystick::GetBaseOpacity

Source/Runtime/Slate/Public/Widgets/Input/SVirtualJoystick.h, строка 167 · prototype

```
float SVirtualJoystick::GetBaseOpacity()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557824)

Комментарий исходника

```
Return the target opacity to lerp to given the current state
```

<a id="sym-1563219"></a>

## SVirtualKeyboardEntry::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 25 · function

```
SVirtualKeyboardEntry::SLATE_BEGIN_ARGS(SVirtualKeyboardEntry)
```

AST · строки 25–36

```
26 Инициализирует — : _Text() , _HintText() , _Font( FCoreStyle::Get().GetFontStyle("NormalFont") ) , _ColorAndOpacity( FSlateColor::UseForeground() ) , _IsReadOnly( false ) , _ClearKeyboardFocusOnCommit( true ) , _MinDesiredWidth( 0.0f ) , _KeyboardType ( EKeyboardType::Keyboard_Default ) , _VirtualKeyboardOptions ( FVirtualKeyboardOptions() ) , _EnableIntegratedKeyboard ( false )
36 Пустое тело функции.
```

<a id="sym-1563220"></a>

## SVirtualKeyboardEntry::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 39 · prototype

```
SVirtualKeyboardEntry::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets the text content for this editable text widget
```

<a id="sym-1563221"></a>

## SVirtualKeyboardEntry::Construct

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 85 · prototype

```
void SVirtualKeyboardEntry::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557848)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1563222"></a>

## SVirtualKeyboardEntry::RestoreOriginalText

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 88 · prototype

```
void SVirtualKeyboardEntry::RestoreOriginalText()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557852)

Комментарий исходника

```
Restores the text to the original state
```

<a id="sym-1563223"></a>

## SVirtualKeyboardEntry::HasTextChangedFromOriginal

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 91 · prototype

```
bool SVirtualKeyboardEntry::HasTextChangedFromOriginal() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557853)

Комментарий исходника

```
@return whether the current text varies from the original
```

<a id="sym-1563224"></a>

## SVirtualKeyboardEntry::SetText

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 98 · prototype

```
void SVirtualKeyboardEntry::SetText(const TAttribute<FText> & InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557849)

Комментарий исходника

```
Sets the text currently being edited

@param  InNewText  The new text
```

<a id="sym-1563225"></a>

## SVirtualKeyboardEntry::SetFont

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 105 · prototype

```
void SVirtualKeyboardEntry::SetFont(const TAttribute<FSlateFontInfo> & InNewFont)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557854)

Комментарий исходника

```
Sets the font used to draw the text

@param  InNewFont	The new font to use
```

<a id="sym-1563226"></a>

## SVirtualKeyboardEntry::GetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 108 · prototype

```
bool SVirtualKeyboardEntry::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557856)

Комментарий исходника

```
@return Whether the user can edit the text.
```

<a id="sym-1563227"></a>

## SVirtualKeyboardEntry::SetTextFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 112 · prototype

```
void SVirtualKeyboardEntry::SetTextFromVirtualKeyboard(const FText & InNewText,ETextEntryType TextEntryType)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557850)

Комментарий исходника

```
~ Begin IVirtualKeyboardEntry Interface
```

<a id="sym-1563228"></a>

## SVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 113 · prototype

```
void SVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard(int InSelStart,int InSelEnd)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557851)

<a id="sym-1563229"></a>

## SVirtualKeyboardEntry::GetSelection

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 115 · function

```
bool SVirtualKeyboardEntry::GetSelection(int & OutSelStart,int & OutSelEnd)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1563230"></a>

## SVirtualKeyboardEntry::GetText

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 120 · function

```
FText SVirtualKeyboardEntry::GetText() const
```

AST · строки 120–125

```
122 Вызывает check(IsInGameThread())
124 Возвращает Text.Get()
```

<a id="sym-1563231"></a>

## SVirtualKeyboardEntry::GetHintText

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 127 · function

```
FText SVirtualKeyboardEntry::GetHintText() const
```

AST · строки 127–132

```
129 Вызывает check(IsInGameThread())
131 Возвращает HintText.Get()
```

<a id="sym-1563232"></a>

## SVirtualKeyboardEntry::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 134 · function

```
EKeyboardType SVirtualKeyboardEntry::GetVirtualKeyboardType() const
```

AST · строки 134–139

```
136 Вызывает check(IsInGameThread())
138 Возвращает KeyboardType.Get()
```

<a id="sym-1563233"></a>

## SVirtualKeyboardEntry::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 141 · function

```
FVirtualKeyboardOptions SVirtualKeyboardEntry::GetVirtualKeyboardOptions() const
```

AST · строки 141–146

```
143 Вызывает check(IsInGameThread())
145 Возвращает VirtualKeyboardOptions
```

<a id="sym-1563234"></a>

## SVirtualKeyboardEntry::IsMultilineEntry

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 148 · function

```
bool SVirtualKeyboardEntry::IsMultilineEntry() const
```

AST · строки 148–153

```
150 Вызывает check(IsInGameThread())
152 Возвращает false
```

<a id="sym-1563235"></a>

## SVirtualKeyboardEntry::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 155 · function

```
bool SVirtualKeyboardEntry::IsIntegratedKeyboardEnabled() const
```

AST · строки 155–160

```
157 Вызывает check(IsInGameThread())
159 Возвращает bEnableIntegratedKeyboard.Get()
```

<a id="sym-1563236"></a>

## SVirtualKeyboardEntry::Tick

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 166 · prototype

```
void SVirtualKeyboardEntry::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557857)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1563237"></a>

## SVirtualKeyboardEntry::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 167 · prototype

```
FVector2D SVirtualKeyboardEntry::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557858)

<a id="sym-1563238"></a>

## SVirtualKeyboardEntry::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 168 · prototype

```
int32 SVirtualKeyboardEntry::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557859)

<a id="sym-1563239"></a>

## SVirtualKeyboardEntry::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 169 · prototype

```
bool SVirtualKeyboardEntry::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557855)

<a id="sym-1563240"></a>

## SVirtualKeyboardEntry::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 170 · prototype

```
FReply SVirtualKeyboardEntry::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557860)

<a id="sym-1563241"></a>

## SVirtualKeyboardEntry::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 171 · prototype

```
void SVirtualKeyboardEntry::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557861)

<a id="sym-1563242"></a>

## SVirtualKeyboardEntry::GetStringToRender

Source/Runtime/Slate/Public/Widgets/Input/SVirtualKeyboardEntry.h, строка 177 · prototype

```
FString SVirtualKeyboardEntry::GetStringToRender() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557862)

Комментарий исходника

```
@return The string that needs to be rendered
```

<a id="sym-1563243"></a>

## SVolumeControl::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 23 · prototype

```
SVolumeControl::DECLARE_DELEGATE_OneParam(FOnMuted,bool)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMuted,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563244"></a>

## SVolumeControl::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 25 · function

```
SVolumeControl::SLATE_BEGIN_ARGS(SVolumeControl)
```

AST · строки 25–29

```
26 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FVolumeControlStyle>("VolumeControl") ) , _Volume(1.f) , _Muted(false)
29 Пустое тело функции.
```

<a id="sym-1563245"></a>

## SVolumeControl::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 32 · prototype

```
SVolumeControl::SLATE_STYLE_ARGUMENT(FVolumeControlStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The style to use to draw this volume control
```

<a id="sym-1563246"></a>

## SVolumeControl::GetVolume

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 53 · function

```
float SVolumeControl::GetVolume() const
```

Возвращает результат VolumeAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает VolumeAttribute.Get()
```

<a id="sym-1563247"></a>

## SVolumeControl::IsMuted

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 54 · function

```
bool SVolumeControl::IsMuted() const
```

Возвращает результат MutedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает MutedAttribute.Get()
```

<a id="sym-1563248"></a>

## SVolumeControl::GetSliderPosition

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 78 · function

```
float SVolumeControl::GetSliderPosition() const
```

AST · строки 78–78

```
78 Возвращает IsMuted() ? 0.f : GetVolume()
```

<a id="sym-1563249"></a>

## SVolumeControl::GetSpeakerImage

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 79 · prototype

```
const FSlateBrush * SVolumeControl::GetSpeakerImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557864)

<a id="sym-1563250"></a>

## SVolumeControl::OnMuteClicked

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 80 · prototype

```
FReply SVolumeControl::OnMuteClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557865)

<a id="sym-1563251"></a>

## SVolumeControl::OnWriteValue

Source/Runtime/Slate/Public/Widgets/Input/SVolumeControl.h, строка 81 · prototype

```
void SVolumeControl::OnWriteValue(float NewValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557866)

<a id="sym-1563252"></a>

## STooltipPresenter::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 18 · function

```
STooltipPresenter::SLATE_BEGIN_ARGS(STooltipPresenter)
```

Выполняет присваивание _Visibility из EVisibility::HitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в _Visibility значение EVisibility::HitTestInvisible
```

<a id="sym-1563253"></a>

## STooltipPresenter::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 23 · function

```
STooltipPresenter::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Выполняет присваивание bCanSupportFocus из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 23–32

```
31 Записывает в bCanSupportFocus значение false
```

<a id="sym-1563254"></a>

## STooltipPresenter::Construct

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 34 · prototype

```
void STooltipPresenter::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557867)

<a id="sym-1563255"></a>

## STooltipPresenter::SetContent

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 36 · prototype

```
void STooltipPresenter::SetContent(TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557868)

<a id="sym-1563256"></a>

## STooltipPresenter::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 39 · prototype

```
bool STooltipPresenter::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557869)

<a id="sym-1563257"></a>

## STooltipPresenter::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 40 · prototype

```
void STooltipPresenter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557870)

<a id="sym-1563258"></a>

## STooltipPresenter::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 42 · prototype

```
FVector2D STooltipPresenter::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557871)

<a id="sym-1563259"></a>

## STooltipPresenter::GetChildren

Source/Runtime/Slate/Public/Widgets/LayerManager/STooltipPresenter.h, строка 44 · prototype

```
FChildren * STooltipPresenter::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557872)

<a id="sym-1563260"></a>

## FAnchors::GENERATED_USTRUCT_BODY

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 15 · prototype

```
FAnchors::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1563261"></a>

## FAnchors::FAnchors

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 32 · function

```
FAnchors::FAnchors()
```

AST · строки 32–35

```
33 Инициализирует — : Minimum(0.0f, 0.0f) , Maximum(0.0f, 0.0f)
35 Пустое тело функции.
```

<a id="sym-1563262"></a>

## FAnchors::FAnchors

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 38 · function

```
FAnchors::FAnchors(float UnifromAnchors)
```

AST · строки 38–41

```
39 Инициализирует — : Minimum(UnifromAnchors, UnifromAnchors) , Maximum(UnifromAnchors, UnifromAnchors)
41 Пустое тело функции.
```

<a id="sym-1563263"></a>

## FAnchors::FAnchors

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 44 · function

```
FAnchors::FAnchors(float Horizontal,float Vertical)
```

AST · строки 44–47

```
45 Инициализирует — : Minimum(Horizontal, Vertical) , Maximum(Horizontal, Vertical)
47 Пустое тело функции.
```

<a id="sym-1563264"></a>

## FAnchors::FAnchors

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 50 · function

```
FAnchors::FAnchors(float MinX,float MinY,float MaxX,float MaxY)
```

AST · строки 50–53

```
51 Инициализирует — : Minimum(MinX, MinY) , Maximum(MaxX, MaxY)
53 Пустое тело функции.
```

<a id="sym-1563265"></a>

## FAnchors::operator ==

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 61 · function

```
bool FAnchors::operator ==(const FAnchors & Other) const
```

AST · строки 61–64

```
63 Возвращает Minimum == Other.Minimum && Maximum == Other.Maximum
```

<a id="sym-1563266"></a>

## FAnchors::operator !=

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 72 · function

```
bool FAnchors::operator !=(const FAnchors & Other) const
```

AST · строки 72–75

```
74 Возвращает !(*this == Other)
```

<a id="sym-1563267"></a>

## FAnchors::IsStretchedVertical

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 78 · function

```
bool FAnchors::IsStretchedVertical() const
```

Результат определяет оператор != для левого операнда Minimum.Y и правого операнда Maximum.Y.

AST · строки 78–78

```
78 Возвращает Minimum.Y != Maximum.Y
```

<a id="sym-1563268"></a>

## FAnchors::IsStretchedHorizontal

Source/Runtime/Slate/Public/Widgets/Layout/Anchors.h, строка 81 · function

```
bool FAnchors::IsStretchedHorizontal() const
```

Результат определяет оператор != для левого операнда Minimum.X и правого операнда Maximum.X.

AST · строки 81–81

```
81 Возвращает Minimum.X != Maximum.X
```

<a id="sym-1563269"></a>

## SLinkableScrollBar::SetState

Source/Runtime/Slate/Public/Widgets/Layout/LinkableScrollBar.h, строка 12 · prototype

```
void SLinkableScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction,bool bCallOnUserScrolled=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557873)

<a id="sym-1563270"></a>

## SLinkableScrollBar::LinkScrollBars

Source/Runtime/Slate/Public/Widgets/Layout/LinkableScrollBar.h, строка 14 · prototype

```
void SLinkableScrollBar::LinkScrollBars(TSharedRef<SLinkableScrollBar> Left,TSharedRef<SLinkableScrollBar> Right,TAttribute<TArray<FVector2f>> ScrollSyncRate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557875)

<a id="sym-1563271"></a>

## SBackgroundBlur::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 23 · function

```
SBackgroundBlur::SLATE_BEGIN_ARGS(SBackgroundBlur)
```

AST · строки 23–34

```
24 Инициализирует — : _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _Padding(FMargin(2.0f)) , _bApplyAlphaToBlur(true) , _BlurStrength(0.f) , _BlurRadius() , _CornerRadius(FVector4(0,0,0,0)) , _LowQualityFallbackBrush(nullptr)
33 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563272"></a>

## SBackgroundBlur::SBackgroundBlur

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 49 · prototype

```
SBackgroundBlur::SBackgroundBlur()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557877)

<a id="sym-1563273"></a>

## SBackgroundBlur::~SBackgroundBlur

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 50 · prototype

```
SBackgroundBlur::~SBackgroundBlur()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557878)

<a id="sym-1563274"></a>

## SBackgroundBlur::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 51 · prototype

```
void SBackgroundBlur::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557879)

<a id="sym-1563275"></a>

## SBackgroundBlur::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 52 · prototype

```
int32 SBackgroundBlur::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557890)

<a id="sym-1563276"></a>

## SBackgroundBlur::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 54 · prototype

```
void SBackgroundBlur::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557880)

<a id="sym-1563277"></a>

## SBackgroundBlur::SetApplyAlphaToBlur

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 55 · prototype

```
void SBackgroundBlur::SetApplyAlphaToBlur(bool bInApplyAlphaToBlur)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557881)

<a id="sym-1563278"></a>

## SBackgroundBlur::SetBlurRadius

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 56 · prototype

```
void SBackgroundBlur::SetBlurRadius(TAttribute<TOptional<int32>> InBlurRadius)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557882)

<a id="sym-1563279"></a>

## SBackgroundBlur::SetBlurStrength

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 57 · prototype

```
void SBackgroundBlur::SetBlurStrength(TAttribute<float> InStrength)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557883)

<a id="sym-1563280"></a>

## SBackgroundBlur::SetCornerRadius

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 58 · prototype

```
void SBackgroundBlur::SetCornerRadius(TAttribute<FVector4> InCornerRadius)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557885)

<a id="sym-1563281"></a>

## SBackgroundBlur::SetLowQualityBackgroundBrush

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 59 · prototype

```
void SBackgroundBlur::SetLowQualityBackgroundBrush(const FSlateBrush * InBrush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557884)

<a id="sym-1563282"></a>

## SBackgroundBlur::SetHAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 61 · prototype

```
void SBackgroundBlur::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557886)

<a id="sym-1563283"></a>

## SBackgroundBlur::SetVAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 62 · prototype

```
void SBackgroundBlur::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557887)

<a id="sym-1563284"></a>

## SBackgroundBlur::SetPadding

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 63 · prototype

```
void SBackgroundBlur::SetPadding(TAttribute<FMargin> InPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557888)

<a id="sym-1563285"></a>

## SBackgroundBlur::IsUsingLowQualityFallbackBrush

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 65 · prototype

```
bool SBackgroundBlur::IsUsingLowQualityFallbackBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557889)

<a id="sym-1563286"></a>

## SBackgroundBlur::ComputeEffectiveKernelSize

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 68 · prototype

```
void SBackgroundBlur::ComputeEffectiveKernelSize(float Strength,int32 & OutKernelSize,int32 & OutDownsampleAmount) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557891)

<a id="sym-1563287"></a>

## SBackgroundBlur::GetBlurStrengthAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 72 · function

```
TSlateAttributeRef<float> SBackgroundBlur::GetBlurStrengthAttribute() const
```

AST · строки 72–72

```
72 Возвращает TSlateAttributeRef<float>{SharedThis(this), BlurStrengthAttribute}
```

<a id="sym-1563288"></a>

## SBackgroundBlur::GetBlurRadiusAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBackgroundBlur.h, строка 75 · function

```
TSlateAttributeRef<TOptional<int32>> SBackgroundBlur::GetBlurRadiusAttribute() const
```

AST · строки 75–75

```
75 Возвращает TSlateAttributeRef<TOptional<int32>>{SharedThis(this), BlurRadiusAttribute}
```

<a id="sym-1563289"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1563290"></a>

## SBorder::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 36 · function

```
SBorder::SLATE_BEGIN_ARGS(SBorder)
```

AST · строки 36–53

```
37 Инициализирует — : _Content() , _HAlign( HAlign_Fill ) , _VAlign( VAlign_Fill ) , _Padding( FMargin(2.0f) ) , _OnMouseButtonDown() , _OnMouseButtonUp() , _OnMouseMove() , _OnMouseDoubleClick() , _BorderImage( FCoreStyle::Get().GetBrush( "Border" ) ) , _ContentScale( FVector2D(1,1) ) , _DesiredSizeScale( FVector2D(1,1) ) , _ColorAndOpacity( FLinearColor(1,1,1,1) ) , _BorderBackgroundColor( FLinearColor::White ) , _ForegroundColor( FSlateColor::UseForeground() ) , _ShowEffectWhenDisabled( true ) , _FlipForRightToLeftFlowDirection(false)
53 Пустое тело функции.
```

<a id="sym-1563291"></a>

## SBorder::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 55 · function

```
SBorder::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 55–88

```
86 Записывает в _Padding значение FMargin(Uniform)
87 Возвращает *this
```

<a id="sym-1563292"></a>

## SBorder::Padding

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 90 · function

```
FArguments & SBorder::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 90–94

```
92 Записывает в _Padding значение FMargin(Horizontal, Vertical)
93 Возвращает *this
```

<a id="sym-1563293"></a>

## SBorder::Padding

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 96 · function

```
FArguments & SBorder::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 96–100

```
98 Записывает в _Padding значение FMargin(Left, Top, Right, Bottom)
99 Возвращает *this
```

<a id="sym-1563294"></a>

## SBorder::SBorder

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 107 · prototype

```
SLATE_END_ARGS () SBorder::SBorder()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1563295"></a>

## SBorder::~SBorder

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 108 · prototype

```
SBorder::~SBorder()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557894)

<a id="sym-1563296"></a>

## SBorder::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 115 · prototype

```
void SBorder::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1563297"></a>

## SBorder::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 122 · prototype

```
void SBorder::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557896)

Комментарий исходника

```
Sets the content for this border

@param	InContent	The widget to use as content for the border
```

<a id="sym-1563298"></a>

## SBorder::GetContent

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 129 · prototype

```
const TSharedRef<SWidget> & SBorder::GetContent() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557897)

Комментарий исходника

```
Gets the content for this border

@return The widget used as content for the border
```

<a id="sym-1563299"></a>

## SBorder::ClearContent

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 132 · prototype

```
void SBorder::ClearContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557898)

Комментарий исходника

```
Clears out the content for the border
```

<a id="sym-1563300"></a>

## SBorder::SetBorderBackgroundColor

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 135 · prototype

```
void SBorder::SetBorderBackgroundColor(TAttribute<FSlateColor> InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557901)

Комментарий исходника

```
Sets the color and opacity of the background image of this border.
```

<a id="sym-1563301"></a>

## SBorder::GetBorderBackgroundColor

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 138 · function

```
FSlateColor SBorder::GetBorderBackgroundColor() const
```

Возвращает результат BorderBackgroundColorAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает BorderBackgroundColorAttribute.Get()
```

<a id="sym-1563302"></a>

## SBorder::SetDesiredSizeScale

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 141 · prototype

```
void SBorder::SetDesiredSizeScale(TAttribute<FVector2D> InDesiredSizeScale)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557902)

Комментарий исходника

```
Set the desired size scale multiplier
```

<a id="sym-1563303"></a>

## SBorder::SetHAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 144 · prototype

```
void SBorder::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557903)

Комментарий исходника

```
See HAlign argument
```

<a id="sym-1563304"></a>

## SBorder::SetVAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 147 · prototype

```
void SBorder::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557904)

Комментарий исходника

```
See VAlign argument
```

<a id="sym-1563305"></a>

## SBorder::SetPadding

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 150 · prototype

```
void SBorder::SetPadding(TAttribute<FMargin> InPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557905)

Комментарий исходника

```
See Padding attribute
```

<a id="sym-1563306"></a>

## SBorder::SetShowEffectWhenDisabled

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 153 · prototype

```
void SBorder::SetShowEffectWhenDisabled(TAttribute<bool> InShowEffectWhenDisabled)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557906)

Комментарий исходника

```
Set whether or not to show the disabled effect when this border is disabled
```

<a id="sym-1563307"></a>

## SBorder::SetBorderImage

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 156 · prototype

```
void SBorder::SetBorderImage(TAttribute<const FSlateBrush * > InBorderImage)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557907)

Комментарий исходника

```
Set the image to draw for this border.
```

<a id="sym-1563308"></a>

## SBorder::GetBorderImage

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 159 · function

```
const FSlateBrush * SBorder::GetBorderImage() const
```

Возвращает результат BorderImageAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает BorderImageAttribute.Get()
```

<a id="sym-1563309"></a>

## SBorder::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 163 · prototype

```
int32 SBorder::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557899)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563310"></a>

## SBorder::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 168 · prototype

```
FVector2D SBorder::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557900)

Комментарий исходника

```
~Begin SWidget overrides.
```

<a id="sym-1563311"></a>

## SBorder::GetShowDisabledEffect

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 172 · function

```
bool SBorder::GetShowDisabledEffect() const
```

Возвращает результат ShowDisabledEffectAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает ShowDisabledEffectAttribute.Get()
```

<a id="sym-1563312"></a>

## SBorder::GetDesiredSizeScale

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 175 · function

```
FVector2D SBorder::GetDesiredSizeScale() const
```

Возвращает результат DesiredSizeScaleAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает DesiredSizeScaleAttribute.Get()
```

<a id="sym-1563313"></a>

## SBorder::GetBorderImageAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 177 · function

```
TSlateAttributeRef<const FSlateBrush * > SBorder::GetBorderImageAttribute() const
```

AST · строки 177–177

```
177 Возвращает TSlateAttributeRef<const FSlateBrush*>(SharedThis(this), BorderImageAttribute)
```

<a id="sym-1563314"></a>

## SBorder::GetBorderBackgroundColorAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 178 · function

```
TSlateAttributeRef<FSlateColor> SBorder::GetBorderBackgroundColorAttribute() const
```

AST · строки 178–178

```
178 Возвращает TSlateAttributeRef<FSlateColor>(SharedThis(this), BorderBackgroundColorAttribute)
```

<a id="sym-1563315"></a>

## SBorder::GetDesiredSizeScaleAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 179 · function

```
TSlateAttributeRef<FVector2D> SBorder::GetDesiredSizeScaleAttribute() const
```

AST · строки 179–179

```
179 Возвращает TSlateAttributeRef<FVector2D>(SharedThis(this), DesiredSizeScaleAttribute)
```

<a id="sym-1563316"></a>

## SBorder::GetShowDisabledEffectAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SBorder.h, строка 180 · function

```
TSlateAttributeRef<bool> SBorder::GetShowDisabledEffectAttribute() const
```

AST · строки 180–180

```
180 Возвращает TSlateAttributeRef<bool>(SharedThis(this), ShowDisabledEffectAttribute)
```

<a id="sym-1563317"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 22 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1563318"></a>

## SBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 33 · function

```
SBox::SLATE_BEGIN_ARGS(SBox)
```

AST · строки 33–46

```
34 Инициализирует — : _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _Padding(0.0f) , _Content() , _WidthOverride(FOptionalSize()) , _HeightOverride(FOptionalSize()) , _MinDesiredWidth(FOptionalSize()) , _MinDesiredHeight(FOptionalSize()) , _MaxDesiredWidth(FOptionalSize()) , _MaxDesiredHeight(FOptionalSize())
45 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563319"></a>

## SBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 49 · function

```
SBox::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

Границы Ctags · строки 49–86

```
84 Записывает в _Padding значение FMargin(Uniform)
85 Возвращает *this
```

<a id="sym-1563320"></a>

## SBox::Padding

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 88 · function

```
FArguments & SBox::Padding(float Horizontal,float Vertical)
```

Границы Ctags · строки 88–92

```
90 Записывает в _Padding значение FMargin(Horizontal, Vertical)
91 Возвращает *this
```

<a id="sym-1563321"></a>

## SBox::Padding

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 94 · function

```
FArguments & SBox::Padding(float Left,float Top,float Right,float Bottom)
```

Границы Ctags · строки 94–98

```
96 Записывает в _Padding значение FMargin(Left, Top, Right, Bottom)
97 Возвращает *this
```

<a id="sym-1563322"></a>

## SBox::SBox

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 102 · prototype

```
SLATE_END_ARGS () SBox::SBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-1563323"></a>

## SBox::~SBox

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 103 · prototype

```
SBox::~SBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557910)

<a id="sym-1563324"></a>

## SBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 105 · prototype

```
void SBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557911)

<a id="sym-1563325"></a>

## SBox::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 107 · prototype

```
void SBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557927)

<a id="sym-1563326"></a>

## SBox::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 108 · prototype

```
FChildren * SBox::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557929)

<a id="sym-1563327"></a>

## SBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 109 · prototype

```
int32 SBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557930)

<a id="sym-1563328"></a>

## SBox::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 114 · prototype

```
void SBox::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557912)

Комментарий исходника

```
See the Content slot.
```

<a id="sym-1563329"></a>

## SBox::SetHAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 117 · prototype

```
void SBox::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557913)

Комментарий исходника

```
See HAlign argument
```

<a id="sym-1563330"></a>

## SBox::SetVAlign

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 120 · prototype

```
void SBox::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557914)

Комментарий исходника

```
See VAlign argument
```

<a id="sym-1563331"></a>

## SBox::SetPadding

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 123 · prototype

```
void SBox::SetPadding(TAttribute<FMargin> InPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557915)

Комментарий исходника

```
See Padding attribute
```

<a id="sym-1563332"></a>

## SBox::SetWidthOverride

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 126 · prototype

```
void SBox::SetWidthOverride(TAttribute<FOptionalSize> InWidthOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557916)

Комментарий исходника

```
See WidthOverride attribute
```

<a id="sym-1563333"></a>

## SBox::SetHeightOverride

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 129 · prototype

```
void SBox::SetHeightOverride(TAttribute<FOptionalSize> InHeightOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557917)

Комментарий исходника

```
See HeightOverride attribute
```

<a id="sym-1563334"></a>

## SBox::SetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 132 · prototype

```
void SBox::SetMinDesiredWidth(TAttribute<FOptionalSize> InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557918)

Комментарий исходника

```
See MinDesiredWidth attribute
```

<a id="sym-1563335"></a>

## SBox::SetMinDesiredHeight

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 135 · prototype

```
void SBox::SetMinDesiredHeight(TAttribute<FOptionalSize> InMinDesiredHeight)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557919)

Комментарий исходника

```
See MinDesiredHeight attribute
```

<a id="sym-1563336"></a>

## SBox::SetMaxDesiredWidth

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 138 · prototype

```
void SBox::SetMaxDesiredWidth(TAttribute<FOptionalSize> InMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557920)

Комментарий исходника

```
See MaxDesiredWidth attribute
```

<a id="sym-1563337"></a>

## SBox::SetMaxDesiredHeight

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 141 · prototype

```
void SBox::SetMaxDesiredHeight(TAttribute<FOptionalSize> InMaxDesiredHeight)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557921)

Комментарий исходника

```
See MaxDesiredHeight attribute
```

<a id="sym-1563338"></a>

## SBox::SetMinAspectRatio

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 143 · prototype

```
void SBox::SetMinAspectRatio(TAttribute<FOptionalSize> InMinAspectRatio)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557922)

<a id="sym-1563339"></a>

## SBox::SetMaxAspectRatio

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 145 · prototype

```
void SBox::SetMaxAspectRatio(TAttribute<FOptionalSize> InMaxAspectRatio)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557923)

<a id="sym-1563340"></a>

## SBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 149 · prototype

```
FVector2D SBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557924)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563341"></a>

## SBox::ComputeDesiredWidth

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 150 · prototype

```
float SBox::ComputeDesiredWidth() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557925)

<a id="sym-1563342"></a>

## SBox::ComputeDesiredHeight

Source/Runtime/Slate/Public/Widgets/Layout/SBox.h, строка 151 · prototype

```
float SBox::ComputeDesiredHeight() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557926)

<a id="sym-1563343"></a>

## SConstraintCanvas::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 38 · function

```
SConstraintCanvas::FSlot::FSlot()
```

AST · строки 38–45

```
39 Инициализирует — : TSlotBase<FSlot>() , OffsetAttr(FMargin(0, 0, 1, 1)) , AnchorsAttr(FAnchors(0.0f, 0.0f)) , AlignmentAttr(FVector2D(0.5f, 0.5f)) , AutoSizeAttr(false) , ZOrder(0)
45 Пустое тело функции.
```

<a id="sym-1563344"></a>

## SConstraintCanvas::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 47 · prototype

```
SConstraintCanvas::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TSlotBase<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1563345"></a>

## SConstraintCanvas::FSlot::SetOffset

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 57 · function

```
void SConstraintCanvas::FSlot::SetOffset(const TAttribute<FMargin> & InOffset)
```

Передаёт управление SetAttribute с аргументами OffsetAttr, InOffset, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetAttribute(OffsetAttr, InOffset, EInvalidateWidgetReason::Layout)
```

<a id="sym-1563346"></a>

## SConstraintCanvas::FSlot::GetOffset

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 62 · function

```
FMargin SConstraintCanvas::FSlot::GetOffset() const
```

Возвращает результат OffsetAttr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает OffsetAttr.Get()
```

<a id="sym-1563347"></a>

## SConstraintCanvas::FSlot::SetAnchors

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 67 · function

```
void SConstraintCanvas::FSlot::SetAnchors(const TAttribute<FAnchors> & InAnchors)
```

Передаёт управление SetAttribute с аргументами AnchorsAttr, InAnchors, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SetAttribute(AnchorsAttr, InAnchors, EInvalidateWidgetReason::Layout)
```

<a id="sym-1563348"></a>

## SConstraintCanvas::FSlot::GetAnchors

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 72 · function

```
FAnchors SConstraintCanvas::FSlot::GetAnchors() const
```

Возвращает результат AnchorsAttr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает AnchorsAttr.Get()
```

<a id="sym-1563349"></a>

## SConstraintCanvas::FSlot::SetAlignment

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 77 · function

```
void SConstraintCanvas::FSlot::SetAlignment(const TAttribute<FVector2D> & InAlignment)
```

Передаёт управление SetAttribute с аргументами AlignmentAttr, InAlignment, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает SetAttribute(AlignmentAttr, InAlignment, EInvalidateWidgetReason::Layout)
```

<a id="sym-1563350"></a>

## SConstraintCanvas::FSlot::GetAlignment

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 82 · function

```
FVector2D SConstraintCanvas::FSlot::GetAlignment() const
```

Возвращает результат AlignmentAttr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает AlignmentAttr.Get()
```

<a id="sym-1563351"></a>

## SConstraintCanvas::FSlot::SetAutoSize

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 87 · function

```
void SConstraintCanvas::FSlot::SetAutoSize(const TAttribute<bool> & InAutoSize)
```

Передаёт управление SetAttribute с аргументами AutoSizeAttr, InAutoSize, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SetAttribute(AutoSizeAttr, InAutoSize, EInvalidateWidgetReason::Layout)
```

<a id="sym-1563352"></a>

## SConstraintCanvas::FSlot::GetAutoSize

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 92 · function

```
bool SConstraintCanvas::FSlot::GetAutoSize() const
```

Возвращает результат AutoSizeAttr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает AutoSizeAttr.Get()
```

<a id="sym-1563353"></a>

## SConstraintCanvas::FSlot::SetZOrder

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 97 · prototype

```
UE_API void SConstraintCanvas::FSlot::SetZOrder(float InZOrder)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557932)

<a id="sym-1563354"></a>

## SConstraintCanvas::FSlot::GetZOrder

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 99 · function

```
float SConstraintCanvas::FSlot::GetZOrder() const
```

AST · строки 99–102

```
101 Возвращает ZOrder
```

<a id="sym-1563355"></a>

## SConstraintCanvas::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 118 · function

```
SConstraintCanvas::SLATE_BEGIN_ARGS(SConstraintCanvas)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563356"></a>

## SConstraintCanvas::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 123 · prototype

```
SConstraintCanvas::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1563357"></a>

## SConstraintCanvas::~SConstraintCanvas

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 128 · prototype

```
SConstraintCanvas::~SConstraintCanvas()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557934)

<a id="sym-1563358"></a>

## SConstraintCanvas::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 135 · prototype

```
void SConstraintCanvas::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1563359"></a>

## SConstraintCanvas::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 137 · prototype

```
FSlot::FSlotArguments SConstraintCanvas::Slot()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557937)

<a id="sym-1563360"></a>

## SConstraintCanvas::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 145 · prototype

```
FScopedWidgetSlotArguments SConstraintCanvas::AddSlot()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557938)

Комментарий исходника

```
Adds a content slot.

@return The added slot.
```

<a id="sym-1563361"></a>

## SConstraintCanvas::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 152 · prototype

```
int32 SConstraintCanvas::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557941)

Комментарий исходника

```
Removes a particular content slot.

@param SlotWidget The widget in the slot to remove.
```

<a id="sym-1563362"></a>

## SConstraintCanvas::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 157 · prototype

```
void SConstraintCanvas::ClearChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557940)

Комментарий исходника

```
Removes all slots from the panel.
```

<a id="sym-1563363"></a>

## SConstraintCanvas::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 162 · prototype

```
void SConstraintCanvas::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557942)

Комментарий исходника

```
Begin SWidget overrides
```

<a id="sym-1563364"></a>

## SConstraintCanvas::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 163 · prototype

```
int32 SConstraintCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557944)

<a id="sym-1563365"></a>

## SConstraintCanvas::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 164 · prototype

```
FChildren * SConstraintCanvas::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557946)

<a id="sym-1563366"></a>

## SConstraintCanvas::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 169 · prototype

```
FVector2D SConstraintCanvas::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557945)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563367"></a>

## SConstraintCanvas::ArrangeLayeredChildren

Source/Runtime/Slate/Public/Widgets/Layout/SConstraintCanvas.h, строка 178 · prototype

```
void SConstraintCanvas::ArrangeLayeredChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,FArrangedChildLayers & ArrangedChildLayers) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557943)

Комментарий исходника

```
Like ArrangeChildren but also generates an array of layering information (see FArrangedChildLayers).
```

<a id="sym-1563368"></a>

## SDPIScaler::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 23 · function

```
SDPIScaler::SLATE_BEGIN_ARGS(SDPIScaler)
```

AST · строки 23–28

```
24 Инициализирует — : _DPIScale( 1.0f ) , _Content()
27 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563369"></a>

## SDPIScaler::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 34 · prototype

```
SDPIScaler::SLATE_ATTRIBUTE(float,DPIScale)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The scaling factor between Pixels and Slate Units (SU).
For example, a value of 2 means 2 pixels for every linear Slate Unit and 4 pixels for every square Slate Unit.
```

<a id="sym-1563370"></a>

## SDPIScaler::~SDPIScaler

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 42 · prototype

```
SDPIScaler::~SDPIScaler()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557949)

<a id="sym-1563371"></a>

## SDPIScaler::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 44 · prototype

```
void SDPIScaler::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557950)

<a id="sym-1563372"></a>

## SDPIScaler::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 46 · prototype

```
void SDPIScaler::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557951)

<a id="sym-1563373"></a>

## SDPIScaler::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 48 · prototype

```
FVector2D SDPIScaler::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557952)

<a id="sym-1563374"></a>

## SDPIScaler::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 50 · prototype

```
FChildren * SDPIScaler::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557953)

<a id="sym-1563375"></a>

## SDPIScaler::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 53 · prototype

```
void SDPIScaler::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557954)

Комментарий исходника

```
See the Content attribute
```

<a id="sym-1563376"></a>

## SDPIScaler::SetDPIScale

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 56 · prototype

```
void SDPIScaler::SetDPIScale(TAttribute<float> InDPIScale)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557955)

Комментарий исходника

```
See the DPIScale attribute
```

<a id="sym-1563377"></a>

## SDPIScaler::GetRelativeLayoutScale

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 60 · prototype

```
float SDPIScaler::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557956)

<a id="sym-1563378"></a>

## SDPIScaler::GetDPIScaleAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SDPIScaler.h, строка 62 · function

```
TSlateAttributeRef<float> SDPIScaler::GetDPIScaleAttribute() const
```

AST · строки 62–62

```
62 Возвращает TSlateAttributeRef<float>(SharedThis(this), DPIScaleAttribute)
```

<a id="sym-1563379"></a>

## SEnableBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SEnableBox.h, строка 18 · function

```
SEnableBox::SLATE_BEGIN_ARGS(SEnableBox)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1563380"></a>

## SEnableBox::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SEnableBox.h, строка 20 · function

```
SEnableBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 20–26

```
25 Вызывает SBox::Construct(SBox::FArguments().Content()[InArgs._Content.Widget])
```

<a id="sym-1563381"></a>

## SEnableBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SEnableBox.h, строка 32 · function

```
int32 SEnableBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат SBox::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, /*bParentEnabled=*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает SBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, /*bParentEnabled=*/ true)
```

<a id="sym-1563382"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1563383"></a>

## SExpandableArea::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 36 · function

```
SExpandableArea::SLATE_BEGIN_ARGS(SExpandableArea)
```

AST · строки 36–52

```
37 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FExpandableAreaStyle>("ExpandableArea") ) , _BorderBackgroundColor( FLinearColor::White ) , _BorderImage( FCoreStyle::Get().GetBrush("ExpandableArea.Border") ) , _BodyBorderBackgroundColor(FLinearColor::White) , _BodyBorderImage() , _AreaTitle( ) , _InitiallyCollapsed( false ) , _MinWidth( 0.0f ) , _MaxHeight( 0.0f ) , _AreaTitlePadding(FMargin(0.0f, 0.0f, 3.0f, 0.0f)) , _HeaderPadding(FMargin(4.0f, 2.0f)) , _Padding( 1.0f ) , _AreaTitleFont( FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont") ) , _HeaderCursor( ) , _AllowAnimatedTransition(true)
52 Пустое тело функции.
```

<a id="sym-1563384"></a>

## SExpandableArea::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 101 · prototype

```
void SExpandableArea::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557957)

Комментарий исходника

```
Constructs a new widget.

@param InArgs Construction arguments.
```

<a id="sym-1563385"></a>

## SExpandableArea::IsExpanded

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 106 · function

```
bool SExpandableArea::IsExpanded() const
```

Возвращает результат применения оператора ! к bAreaCollapsed.

AST · строки 106–106

```
106 Возвращает !bAreaCollapsed
```

<a id="sym-1563386"></a>

## SExpandableArea::SetExpanded

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 111 · prototype

```
void SExpandableArea::SetExpanded(bool bExpanded)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557958)

Комментарий исходника

```
Instantly sets the expanded state of the area
```

<a id="sym-1563387"></a>

## SExpandableArea::SetExpanded_Animated

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 113 · prototype

```
void SExpandableArea::SetExpanded_Animated(bool bExpanded)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557959)

<a id="sym-1563388"></a>

## SExpandableArea::IsTitleHovered

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 118 · prototype

```
bool SExpandableArea::IsTitleHovered() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557967)

Комментарий исходника

```
Returns true if area title is hovered, false otherwise.
```

<a id="sym-1563389"></a>

## SExpandableArea::SetMaxHeight

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 123 · prototype

```
void SExpandableArea::SetMaxHeight(float InMaxHeight)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557968)

Комментарий исходника

```
Sets the max height of the area
```

<a id="sym-1563390"></a>

## SExpandableArea::SetBorderBackgroundColor

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 128 · prototype

```
void SExpandableArea::SetBorderBackgroundColor(const FSlateColor & InBorderColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557973)

Комментарий исходника

```
Sets the color of all borders
```

<a id="sym-1563391"></a>

## SExpandableArea::SetHeaderPadding

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 133 · prototype

```
void SExpandableArea::SetHeaderPadding(FMargin InHeaderPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557974)

Комментарий исходника

```
Sets the header padding
```

<a id="sym-1563392"></a>

## SExpandableArea::SetAreaPadding

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 138 · prototype

```
void SExpandableArea::SetAreaPadding(FMargin InAreaPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557975)

Комментарий исходника

```
Sets the body padding
```

<a id="sym-1563393"></a>

## SExpandableArea::SetStyle

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 143 · prototype

```
void SExpandableArea::SetStyle(const FExpandableAreaStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557969)

Комментарий исходника

```
Sets the style of the widget
```

<a id="sym-1563394"></a>

## SExpandableArea::InvalidateStyle

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 149 · prototype

```
void SExpandableArea::InvalidateStyle()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557971)

Комментарий исходника

```
Invalidates the style
```

<a id="sym-1563395"></a>

## SExpandableArea::InvalidateBorderBrush

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 155 · prototype

```
void SExpandableArea::InvalidateBorderBrush()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557972)

Комментарий исходника

```
Invalidates the border brush
```

<a id="sym-1563396"></a>

## SExpandableArea::SetBorderBrush

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 160 · prototype

```
void SExpandableArea::SetBorderBrush(const FSlateBrush * InBorderBrush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557970)

Комментарий исходника

```
Sets the brush of all borders
```

<a id="sym-1563397"></a>

## SExpandableArea::ConstructHeaderWidget

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 170 · prototype

```
TSharedRef<SWidget> SExpandableArea::ConstructHeaderWidget(const FArguments & InArgs,TSharedRef<SWidget> HeaderContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557960)

Комментарий исходника

```
Constructs the header area widget

@param InArgs	Construction arguments
@param HeaderContent	User specified header content to display
```

<a id="sym-1563398"></a>

## SExpandableArea::OnGetContentVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 175 · prototype

```
EVisibility SExpandableArea::OnGetContentVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557961)

Комментарий исходника

```
@return The visibility of this section
```

<a id="sym-1563399"></a>

## SExpandableArea::OnHeaderClicked

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 177 · prototype

```
FReply SExpandableArea::OnHeaderClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557962)

<a id="sym-1563400"></a>

## SExpandableArea::OnToggleContentVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 180 · prototype

```
void SExpandableArea::OnToggleContentVisibility()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557963)

Комментарий исходника

```
Toggles selection visibility when the panel is clicked.
```

<a id="sym-1563401"></a>

## SExpandableArea::OnGetCollapseImage

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 185 · prototype

```
const FSlateBrush * SExpandableArea::OnGetCollapseImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557964)

Комментарий исходника

```
@return The collapsed/expanded image we should show.
```

<a id="sym-1563402"></a>

## SExpandableArea::GetSectionScale

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 190 · prototype

```
FVector2D SExpandableArea::GetSectionScale() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557965)

Комментарий исходника

```
@return The scale of the content inside this section.  Animated
```

<a id="sym-1563403"></a>

## SExpandableArea::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SExpandableArea.h, строка 195 · prototype

```
FVector2D SExpandableArea::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557966)

Комментарий исходника

```
Computes the desired size of this area. Optionally clamping to Max height
```

<a id="sym-1563404"></a>

## SFxWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 22 · function

```
SFxWidget::SLATE_BEGIN_ARGS(SFxWidget)
```

AST · строки 22–32

```
23 Инициализирует — : _RenderScale( 1.0f ) , _RenderScaleOrigin( FVector2D::ZeroVector ) , _LayoutScale( 1.0f ) , _VisualOffset( FVector2D::ZeroVector ) , _IgnoreClipping( true ) , _ColorAndOpacity( FLinearColor::White ) , _HAlign( HAlign_Center ) , _VAlign( VAlign_Center ) , _Content()
32 Пустое тело функции.
```

<a id="sym-1563405"></a>

## SFxWidget::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 35 · prototype

```
SFxWidget::SLATE_ATTRIBUTE(float,RenderScale)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Scale the visuals of this widget. Geometry is not affected.
```

<a id="sym-1563406"></a>

## SFxWidget::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 65 · prototype

```
void SFxWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557977)

<a id="sym-1563407"></a>

## SFxWidget::SetVisualOffset

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 68 · prototype

```
void SFxWidget::SetVisualOffset(TAttribute<FVector2D> InOffset)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557978)

Комментарий исходника

```
@see VisualOffset
```

<a id="sym-1563408"></a>

## SFxWidget::SetVisualOffset

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 71 · prototype

```
void SFxWidget::SetVisualOffset(FVector InOffset)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557979)

Комментарий исходника

```
@see VisualOffset
```

<a id="sym-1563409"></a>

## SFxWidget::SetRenderScale

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 74 · prototype

```
void SFxWidget::SetRenderScale(TAttribute<float> InScale)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557980)

Комментарий исходника

```
@see RenderScale
```

<a id="sym-1563410"></a>

## SFxWidget::SetRenderScale

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 77 · prototype

```
void SFxWidget::SetRenderScale(float InScale)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557981)

Комментарий исходника

```
@see RenderScale
```

<a id="sym-1563411"></a>

## SFxWidget::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 82 · prototype

```
int32 SFxWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557982)

<a id="sym-1563412"></a>

## SFxWidget::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 83 · prototype

```
FVector2D SFxWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557983)

<a id="sym-1563413"></a>

## SFxWidget::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SFxWidget.h, строка 84 · prototype

```
void SFxWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557984)

<a id="sym-1563414"></a>

## SGridPanel::Layer::Layer

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 27 · function

```
SGridPanel::Layer::Layer(int32 InLayer)
```

AST · строки 27–31

```
28 Инициализирует — : TheLayer(InLayer)
29 Пустое тело функции.
```

<a id="sym-1563415"></a>

## SGridPanel::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 42 · function

```
SGridPanel::FSlot::FSlot(int32 Column,int32 Row,int32 InLayer)
```

AST · строки 42–51

```
43 Инициализирует — : TBasicLayoutWidgetSlot<FSlot>(HAlign_Fill, VAlign_Fill) , ColumnParam( Column ) , ColumnSpanParam( 1 ) , RowParam( Row ) , RowSpanParam( 1 ) , LayerParam( InLayer ) , NudgeParam( FVector2D::ZeroVector )
50 Пустое тело функции.
```

<a id="sym-1563416"></a>

## SGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 53 · prototype

```
SGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TBasicLayoutWidgetSlot<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1563417"></a>

## SGridPanel::FSlot::GetColumn

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 72 · function

```
int32 SGridPanel::FSlot::GetColumn() const
```

AST · строки 72–75

```
74 Возвращает ColumnParam
```

<a id="sym-1563418"></a>

## SGridPanel::FSlot::SetColumn

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 77 · function

```
void SGridPanel::FSlot::SetColumn(int32 Column)
```

AST · строки 77–85

```
79 Записывает в Column значение FMath::Max(0, Column)
80 Если (Column != ColumnParam)
82   Записывает в ColumnParam значение Column
83   Вызывает NotifySlotChanged()
```

<a id="sym-1563419"></a>

## SGridPanel::FSlot::GetColumnSpan

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 88 · function

```
int32 SGridPanel::FSlot::GetColumnSpan() const
```

AST · строки 88–91

```
90 Возвращает ColumnSpanParam
```

<a id="sym-1563420"></a>

## SGridPanel::FSlot::SetColumnSpan

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 93 · function

```
void SGridPanel::FSlot::SetColumnSpan(int32 ColumnSpan)
```

AST · строки 93–102

```
96 Записывает в ColumnSpan значение FMath::Clamp(ColumnSpan, 1, 10000)
97 Если (ColumnSpan != ColumnSpanParam)
99   Записывает в ColumnSpanParam значение ColumnSpan
100   Вызывает NotifySlotChanged()
```

<a id="sym-1563421"></a>

## SGridPanel::FSlot::GetRow

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 105 · function

```
int32 SGridPanel::FSlot::GetRow() const
```

AST · строки 105–108

```
107 Возвращает RowParam
```

<a id="sym-1563422"></a>

## SGridPanel::FSlot::SetRow

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 110 · function

```
void SGridPanel::FSlot::SetRow(int32 Row)
```

AST · строки 110–118

```
112 Записывает в Row значение FMath::Max(0, Row)
113 Если (Row != RowParam)
115   Записывает в RowParam значение Row
116   Вызывает NotifySlotChanged()
```

<a id="sym-1563423"></a>

## SGridPanel::FSlot::GetRowSpan

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 121 · function

```
int32 SGridPanel::FSlot::GetRowSpan() const
```

AST · строки 121–124

```
123 Возвращает RowSpanParam
```

<a id="sym-1563424"></a>

## SGridPanel::FSlot::SetRowSpan

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 126 · function

```
void SGridPanel::FSlot::SetRowSpan(int32 RowSpan)
```

AST · строки 126–135

```
129 Записывает в RowSpan значение FMath::Clamp(RowSpan, 1, 10000)
130 Если (RowSpan != RowSpanParam)
132   Записывает в RowSpanParam значение RowSpan
133   Вызывает NotifySlotChanged()
```

<a id="sym-1563425"></a>

## SGridPanel::FSlot::GetLayer

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 138 · function

```
int32 SGridPanel::FSlot::GetLayer() const
```

AST · строки 138–141

```
140 Возвращает LayerParam
```

<a id="sym-1563426"></a>

## SGridPanel::FSlot::SetLayer

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 143 · function

```
void SGridPanel::FSlot::SetLayer(int32 Layer)
```

AST · строки 143–151

```
145 Если (Layer != LayerParam)
147   Записывает в LayerParam значение Layer
148   Объявляет — const bool bSlotLayerChanged = true;
149   Вызывает NotifySlotChanged(bSlotLayerChanged)
```

<a id="sym-1563427"></a>

## SGridPanel::FSlot::GetNudge

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 154 · function

```
FVector2D SGridPanel::FSlot::GetNudge() const
```

AST · строки 154–157

```
156 Возвращает NudgeParam
```

<a id="sym-1563428"></a>

## SGridPanel::FSlot::SetNudge

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 159 · function

```
void SGridPanel::FSlot::SetNudge(const FVector2D & Nudge)
```

AST · строки 159–163

```
161 Записывает в NudgeParam значение Nudge
162 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1563429"></a>

## SGridPanel::FSlot::NotifySlotChanged

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 177 · function

```
void SGridPanel::FSlot::NotifySlotChanged(bool bSlotLayerChanged=false)
```

AST · строки 177–183

```
179 Если ( Panel.IsValid() )
181   Вызывает Panel.Pin()->NotifySlotChanged(this, bSlotLayerChanged)
```

<a id="sym-1563430"></a>

## SGridPanel::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 189 · prototype

```
FSlot::FSlotArguments SGridPanel::Slot(int32 Column,int32 Row,Layer InLayer=Layer (0))
```

Комментарий исходника

```
Used by declarative syntax to create a Slot in the specified Column, Row and Layer.
```

<a id="sym-1563431"></a>

## SGridPanel::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 197 · prototype

```
FScopedWidgetSlotArguments SGridPanel::AddSlot(int32 Column,int32 Row,Layer InLayer=Layer (0))
```

Комментарий исходника

```
Dynamically add a new slot to the UI at specified Column and Row. Optionally, specify a layer at which this slot should be added.

@return A reference to the newly-added slot
```

<a id="sym-1563432"></a>

## SGridPanel::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 205 · prototype

```
bool SGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557992)

Комментарий исходника

```
Removes a slot from this panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The true if the slot was removed and false if no slot was found matching the widget
```

<a id="sym-1563433"></a>

## SGridPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 207 · function

```
SGridPanel::SLATE_BEGIN_ARGS(SGridPanel)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563434"></a>

## SGridPanel::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 212 · function

```
SGridPanel::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

Границы Ctags · строки 212–223

```
217 Цикл с условием — while (ColFillCoefficients.Num() <= ColumnId)
219   Вызывает ColFillCoefficients.Emplace( 0 )
221 Записывает в ColFillCoefficients[ColumnId] значение Coefficient
222 Возвращает Me()
```

<a id="sym-1563435"></a>

## SGridPanel::FillRow

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 226 · function

```
FArguments & SGridPanel::FillRow(int32 RowId,const TAttribute<float> & Coefficient)
```

Границы Ctags · строки 226–234

```
228 Цикл с условием — while (RowFillCoefficients.Num() <= RowId)
230   Вызывает RowFillCoefficients.Emplace( 0 )
232 Записывает в RowFillCoefficients[RowId] значение Coefficient
233 Возвращает Me()
```

<a id="sym-1563436"></a>

## SGridPanel::SGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 244 · prototype

```
SLATE_END_ARGS () SGridPanel::SGridPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1563437"></a>

## SGridPanel::~SGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 245 · prototype

```
SGridPanel::~SGridPanel()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557988)

<a id="sym-1563438"></a>

## SGridPanel::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 248 · prototype

```
void SGridPanel::ClearChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557993)

Комментарий исходника

```
Removes all slots from the panel
```

<a id="sym-1563439"></a>

## SGridPanel::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 250 · prototype

```
void SGridPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557994)

<a id="sym-1563440"></a>

## SGridPanel::GetDesiredRegionSize

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 260 · prototype

```
FVector2D SGridPanel::GetDesiredRegionSize(const FIntPoint & StartCell,int32 Width,int32 Height) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558001)

Комментарий исходника

```
GetDesiredSize of a subregion in the graph.

@param StartCell   The cell (inclusive) in the upper left of the region.
@param Size        Number of cells in the X and Y directions to get the size for.

@return FVector2D  The desired size of the region of cells specified.
```

<a id="sym-1563441"></a>

## SGridPanel::SetColumnFill

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 263 · prototype

```
void SGridPanel::SetColumnFill(int32 ColumnId,const TAttribute<float> & Coefficient)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558002)

Комментарий исходника

```
Specify a column to stretch instead of sizing to content.
```

<a id="sym-1563442"></a>

## SGridPanel::SetRowFill

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 266 · prototype

```
void SGridPanel::SetRowFill(int32 RowId,const TAttribute<float> & Coefficient)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558003)

Комментарий исходника

```
Specify a row to stretch instead of sizing to content.
```

<a id="sym-1563443"></a>

## SGridPanel::ClearFill

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 269 · prototype

```
void SGridPanel::ClearFill()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558004)

Комментарий исходника

```
Clear the row and column fill rules.
```

<a id="sym-1563444"></a>

## SGridPanel::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 275 · prototype

```
int32 SGridPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557995)

<a id="sym-1563445"></a>

## SGridPanel::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 276 · prototype

```
void SGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557997)

<a id="sym-1563446"></a>

## SGridPanel::CacheDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 277 · prototype

```
void SGridPanel::CacheDesiredSize(float)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557998)

<a id="sym-1563447"></a>

## SGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 278 · prototype

```
FVector2D SGridPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557999)

<a id="sym-1563448"></a>

## SGridPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 279 · prototype

```
FChildren * SGridPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1558000)

<a id="sym-1563449"></a>

## SGridPanel::ComputePartialSums

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 289 · prototype

```
void SGridPanel::ComputePartialSums(TArray<float> & TurnMeIntoPartialSums)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558005)

Комментарий исходника

```
Given an array of values, re-populate the array such that every contains the partial sums up to that element.
i.e. Array[N] = Array.Sum(0 .. N-1)

The resulting array is 1-element longer.
```

<a id="sym-1563450"></a>

## SGridPanel::DistributeSizeContributions

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 292 · prototype

```
void SGridPanel::DistributeSizeContributions(float SizeContribution,TArray<float> & DistributeOverMe,int32 StartIndex,int32 UpperBound)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558006)

Комментарий исходника

```
Given a SizeContribution, distribute it to the elements in DistributeOverMe at indexes from [StartIndex .. UpperBound)
```

<a id="sym-1563451"></a>

## SGridPanel::FindInsertSlotLocation

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 300 · prototype

```
int32 SGridPanel::FindInsertSlotLocation(const FSlot * InSlot)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558007)

Комментарий исходника

```
Find the index where the given slot should be inserted into the list of Slots based on its LayerParam, such that Slots are sorter by layer.

@param The newly-allocated slot to insert.
@return The index where the slot should be inserted.
```

<a id="sym-1563452"></a>

## SGridPanel::ComputeDesiredCellSizes

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 303 · prototype

```
void SGridPanel::ComputeDesiredCellSizes(TArray<float> & OutColumns,TArray<float> & OutRows) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558010)

Комментарий исходника

```
Compute the sizes of columns and rows needed to fit all the slots in this grid.
```

<a id="sym-1563453"></a>

## SGridPanel::LayoutDebugPaint

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 306 · prototype

```
int32 SGridPanel::LayoutDebugPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558011)

Комментарий исходника

```
Draw the debug grid of rows and colummns; useful for inspecting the GridPanel's logic. See OnPaint() for parameter meaning
```

<a id="sym-1563454"></a>

## SGridPanel::NotifySlotChanged

Source/Runtime/Slate/Public/Widgets/Layout/SGridPanel.h, строка 314 · prototype

```
void SGridPanel::NotifySlotChanged(const FSlot * InSlot,bool bSlotLayerChanged=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558008)

Комментарий исходника

```
Callback used to resize our internal arrays if a slot (or slot span) is changed. 

@param InSlot The slot that has just changed.
@param bSlotLayerChanged Whether the slot layer changed.
```

<a id="sym-1563455"></a>

## SHeader::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SHeader.h, строка 16 · function

```
SHeader::SLATE_BEGIN_ARGS(SHeader)
```

AST · строки 16–19

```
17 Инициализирует — : _HAlign( HAlign_Left ) , _Content()
19 Пустое тело функции.
```

<a id="sym-1563456"></a>

## SHeader::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SHeader.h, строка 27 · prototype

```
SHeader::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
How the content should be aligned:
HAlign_Left : -- Content -----------
HAlign_Right: ----------- Content --
Otherwise: ----- Content -----
```

<a id="sym-1563457"></a>

## FLinkedBoxManager::FLinkedBoxManager

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 12 · function

```
FLinkedBoxManager::FLinkedBoxManager()
```

AST · строки 12–15

```
13 Инициализирует — : CachedUniformSize(FVector2D::ZeroVector)
14 Пустое тело функции.
```

<a id="sym-1563458"></a>

## FLinkedBoxManager::~FLinkedBoxManager

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 17 · function

```
FLinkedBoxManager::~FLinkedBoxManager()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1563459"></a>

## FLinkedBoxManager::RegisterLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 21 · function

```
void FLinkedBoxManager::RegisterLinkedBox(SLinkedBox * InBox)
```

Передаёт управление Siblings.Add с аргументами InBox. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Siblings.Add(InBox)
```

<a id="sym-1563460"></a>

## FLinkedBoxManager::UnregisterLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 26 · function

```
void FLinkedBoxManager::UnregisterLinkedBox(SLinkedBox * InBox)
```

Передаёт управление Siblings.Remove с аргументами InBox. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Siblings.Remove(InBox)
```

<a id="sym-1563461"></a>

## FLinkedBoxManager::GetUniformCellSize

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 31 · function

```
FVector2D FLinkedBoxManager::GetUniformCellSize() const
```

AST · строки 31–58

```
33 Объявляет — const uint32 CurrentDrawId = FSlateApplication::Get().GetCurrentDrawId();
35 Если (SlateApplicationDrawIdLastCached == CurrentDrawId)
37   Возвращает CachedUniformSize
40 Объявляет — FVector2D MaxDesiredSize = FVector2D::ZeroVector;
41 Перебор — for (auto Sibling : Siblings)
43   Если (Sibling->GetVisibility() != EVisibility::Collapsed)
45     Вызывает Sibling->CustomChildPrepass()
46     Объявляет — FVector2D SiblingDesiredSize = Sibling->GetChildrensDesiredSize();
47     Если (!SiblingDesiredSize.IsZero())
49       Записывает в MaxDesiredSize.X значение FMath::Max( MaxDesiredSize.X, SiblingDesiredSize.X )
50       Записывает в MaxDesiredSize.Y значение FMath::Max( MaxDesiredSize.Y, SiblingDesiredSize.Y )
55 Записывает в SlateApplicationDrawIdLastCached значение CurrentDrawId
56 Записывает в CachedUniformSize значение MaxDesiredSize
57 Возвращает CachedUniformSize
```

<a id="sym-1563462"></a>

## SLinkedBox::SLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 60 · function

```
SLinkedBox::SLinkedBox()
```

Выполняет присваивание bHasCustomPrepass из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в bHasCustomPrepass значение true
```

<a id="sym-1563463"></a>

## SLinkedBox::~SLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 65 · function

```
SLinkedBox::~SLinkedBox()
```

Передаёт управление Manager->UnregisterLinkedBox с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Manager->UnregisterLinkedBox(this)
```

<a id="sym-1563464"></a>

## SLinkedBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 70 · function

```
void SLinkedBox::Construct(const FArguments & InArgs,TSharedRef<FLinkedBoxManager> InManager)
```

AST · строки 70–91

```
72 Записывает в Manager значение InManager
73 Вызывает Manager->RegisterLinkedBox(this)
75 Вызывает SBox::Construct( SBox::FArguments() .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .Padding(InArgs._Padding) .WidthOverride(InArgs._WidthOverride) .HeightOverride(InArgs._HeightOverride) .MinDesiredWidth(InArgs._MinDesiredWidth) .MinDesiredHeight(InArgs._MinDesiredHeight) .MaxDesiredWidth(InArgs._MaxDesiredWidth) .MaxDesiredHeight(InArgs._MaxDesiredHeight) .MinAspectRatio(InArgs._MinAspectRatio) .MaxAspectRatio(InArgs._MaxAspectRatio) [ InArgs._Content.Widget ] )
```

<a id="sym-1563465"></a>

## SLinkedBox::CustomChildPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 93 · function

```
void SLinkedBox::CustomChildPrepass()
```

AST · строки 93–96

```
95 Вызывает ChildSlot.GetWidget()->SlatePrepass()
```

<a id="sym-1563466"></a>

## SLinkedBox::CustomPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 98 · function

```
bool SLinkedBox::CustomPrepass(float LayoutScaleMultiplier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-1563467"></a>

## SLinkedBox::GetChildrensDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 103 · function

```
FVector2D SLinkedBox::GetChildrensDesiredSize() const
```

AST · строки 103–111

```
105 Объявляет — EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
106 Если ( ChildVisibility != EVisibility::Collapsed )
108   Возвращает ChildSlot.GetWidget()->GetDesiredSize() + ChildSlot.GetPadding().GetDesiredSize()
110 Возвращает FVector2D::ZeroVector
```

<a id="sym-1563468"></a>

## SLinkedBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.cpp, строка 113 · function

```
FVector2D SLinkedBox::ComputeDesiredSize(float) const
```

Возвращает результат Manager->GetUniformCellSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Manager->GetUniformCellSize()
```

<a id="sym-1563469"></a>

## FLinkedBoxManager::FLinkedBoxManager

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 32 · prototype

```
FLinkedBoxManager::FLinkedBoxManager()
```

[Разбор связанной реализации](symbols-1564.md#sym-1563457)

<a id="sym-1563470"></a>

## FLinkedBoxManager::~FLinkedBoxManager

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 33 · prototype

```
FLinkedBoxManager::~FLinkedBoxManager()
```

[Разбор связанной реализации](symbols-1564.md#sym-1563458)

<a id="sym-1563471"></a>

## FLinkedBoxManager::RegisterLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 36 · prototype

```
void FLinkedBoxManager::RegisterLinkedBox(SLinkedBox * InBox)
```

[Разбор связанной реализации](symbols-1564.md#sym-1563459)

Комментарий исходника

```
Add an SLinkedBox
```

<a id="sym-1563472"></a>

## FLinkedBoxManager::UnregisterLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 39 · prototype

```
void FLinkedBoxManager::UnregisterLinkedBox(SLinkedBox * InBox)
```

[Разбор связанной реализации](symbols-1564.md#sym-1563460)

Комментарий исходника

```
Remove an SLinkedBox
```

<a id="sym-1563473"></a>

## FLinkedBoxManager::GetUniformCellSize

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 42 · prototype

```
FVector2D FLinkedBoxManager::GetUniformCellSize() const
```

[Разбор связанной реализации](symbols-1564.md#sym-1563461)

Комментарий исходника

```
Used by the individual SLinkedBoxes to acquire the computed uniform size
```

<a id="sym-1563474"></a>

## SLinkedBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 61 · function

```
SLinkedBox::SLATE_BEGIN_ARGS(SLinkedBox)
```

AST · строки 61–74

```
62 Инициализирует — : _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _Padding(0.0f) , _Content() , _WidthOverride(FOptionalSize()) , _HeightOverride(FOptionalSize()) , _MinDesiredWidth(FOptionalSize()) , _MinDesiredHeight(FOptionalSize()) , _MaxDesiredWidth(FOptionalSize()) , _MaxDesiredHeight(FOptionalSize())
73 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563475"></a>

## SLinkedBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 77 · prototype

```
SLinkedBox::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Horizontal alignment of content in the area allotted to the SBox by its parent
```

<a id="sym-1563476"></a>

## SLinkedBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 114 · prototype

```
FVector2D SLinkedBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1564.md#sym-1563468)

<a id="sym-1563477"></a>

## SLinkedBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 120 · prototype

```
void SLinkedBox::Construct(const FArguments & InArgs,TSharedRef<FLinkedBoxManager> InManager)
```

[Разбор связанной реализации](symbols-1564.md#sym-1563464)

Комментарий исходника

```
Most panels do not create widgets as part of their implementation, so
they do not need to implement a Construct()
```

<a id="sym-1563478"></a>

## SLinkedBox::SLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 122 · prototype

```
SLinkedBox::SLinkedBox()
```

[Разбор связанной реализации](symbols-1564.md#sym-1563462)

<a id="sym-1563479"></a>

## SLinkedBox::~SLinkedBox

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 123 · prototype

```
SLinkedBox::~SLinkedBox()
```

[Разбор связанной реализации](symbols-1564.md#sym-1563463)

<a id="sym-1563480"></a>

## SLinkedBox::CustomPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 133 · prototype

```
bool SLinkedBox::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1564.md#sym-1563466)

Комментарий исходника

```
CustomPrepass - Returns false so instead of
 each SLinkedBox prepass being called in the usual depth first order, 
 the Manager can call a prepass on all of the sibling 
 LinkedBoxes at once.
```

<a id="sym-1563481"></a>

## SLinkedBox::CustomChildPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SLinkedBox.h, строка 135 · prototype

```
void SLinkedBox::CustomChildPrepass()
```

[Разбор связанной реализации](symbols-1564.md#sym-1563465)

<a id="sym-1563482"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 13 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1563483"></a>

## SMenuOwner::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 23 · function

```
SMenuOwner::SLATE_BEGIN_ARGS(SMenuOwner)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1563484"></a>

## SMenuOwner::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 25 · prototype

```
SMenuOwner::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1563485"></a>

## SMenuOwner::SetSummonedMenu

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 36 · prototype

```
void SMenuOwner::SetSummonedMenu(TSharedRef<SMenuAnchor> InMenuAnchor)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558014)

Комментарий исходника

```
For menu widgets, tells the owner widget about a currently active pull-down menu

@param	InMenuAnchor	Menu anchor for active pull-down menu or sub-menu
```

<a id="sym-1563486"></a>

## SMenuOwner::GetOpenMenu

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 44 · prototype

```
TSharedPtr<const SMenuAnchor> SMenuOwner::GetOpenMenu() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558015)

Комментарий исходника

```
For menu bar or sub-menu widgets, returns the currently open menu, if there is one open

@return	Menu anchor, or null pointer
```

<a id="sym-1563487"></a>

## SMenuOwner::CloseSummonedMenus

Source/Runtime/Slate/Public/Widgets/Layout/SMenuOwner.h, строка 49 · prototype

```
void SMenuOwner::CloseSummonedMenus()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558016)

Комментарий исходника

```
For menu bar widget, closes any open pull-down or sub menus
```

<a id="sym-1563488"></a>

## SMissingWidget::MakeMissingWidget

Source/Runtime/Slate/Public/Widgets/Layout/SMissingWidget.h, строка 19 · prototype

```
TSharedRef<class SWidget> SMissingWidget::MakeMissingWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558017)

Комментарий исходника

```
Creates a new instance.

@return The widget.
```

<a id="sym-1563489"></a>

## SPopup::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SPopup.h, строка 17 · function

```
SPopup::SLATE_BEGIN_ARGS(SPopup)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563490"></a>

## SPopup::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SPopup.h, строка 22 · function

```
SPopup::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 22–30

```
28 Вызывает SetCanTick(false)
29 Записывает в bCanSupportFocus значение false
```

<a id="sym-1563491"></a>

## SPopup::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SPopup.h, строка 32 · prototype

```
void SPopup::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558018)

<a id="sym-1563492"></a>

## SPopup::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SPopup.h, строка 36 · prototype

```
int32 SPopup::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558019)

<a id="sym-1563493"></a>

## SRadialBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 36 · function

```
SRadialBox::SLATE_BEGIN_ARGS(SRadialBox)
```

AST · строки 36–47

```
37 Инициализирует — : _PreferredWidth( 100.f ) , _UseAllottedWidth( false ) , _StartingAngle(0.f) , _bDistributeItemsEvenly(true) , _AngleBetweenItems(0.f) , _SectorCentralAngle(360.f) , _bClockwiseOrder(false) , _MarginSize(0.f)
46 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563494"></a>

## SRadialBox::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 50 · prototype

```
SRadialBox::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

Комментарий исходника

```
The slot supported by this panel
```

<a id="sym-1563495"></a>

## SRadialBox::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 80 · prototype

```
FSlot::FSlotArguments SRadialBox::Slot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558021)

<a id="sym-1563496"></a>

## SRadialBox::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 83 · prototype

```
FScopedWidgetSlotArguments SRadialBox::AddSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558022)

<a id="sym-1563497"></a>

## SRadialBox::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 90 · prototype

```
int32 SRadialBox::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558023)

Комментарий исходника

```
Removes a slot from this radial box which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The index in the children array where the slot was removed and -1 if no slot was found matching the widget
```

<a id="sym-1563498"></a>

## SRadialBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 92 · prototype

```
void SRadialBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558024)

<a id="sym-1563499"></a>

## SRadialBox::Tick

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 94 · prototype

```
void SRadialBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558025)

<a id="sym-1563500"></a>

## SRadialBox::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 96 · prototype

```
void SRadialBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558032)

<a id="sym-1563501"></a>

## SRadialBox::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 98 · prototype

```
void SRadialBox::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558034)

<a id="sym-1563502"></a>

## SRadialBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 100 · prototype

```
FVector2D SRadialBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558035)

<a id="sym-1563503"></a>

## SRadialBox::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 102 · prototype

```
FChildren * SRadialBox::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558037)

<a id="sym-1563504"></a>

## SRadialBox::SetStartingAngle

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 104 · function

```
void SRadialBox::SetStartingAngle(float InStartingAngle)
```

Выполняет присваивание StartingAngle из InStartingAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в StartingAngle значение InStartingAngle
```

<a id="sym-1563505"></a>

## SRadialBox::SetAngleBetweenItems

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 105 · function

```
void SRadialBox::SetAngleBetweenItems(float InAngleBetweenItems)
```

Выполняет присваивание AngleBetweenItems из InAngleBetweenItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в AngleBetweenItems значение InAngleBetweenItems
```

<a id="sym-1563506"></a>

## SRadialBox::SetDistributeItemsEvenly

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 106 · function

```
void SRadialBox::SetDistributeItemsEvenly(bool bInDistributeItemsEvenly)
```

Выполняет присваивание bDistributeItemsEvenly из bInDistributeItemsEvenly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в bDistributeItemsEvenly значение bInDistributeItemsEvenly
```

<a id="sym-1563507"></a>

## SRadialBox::SetClockwiseOrder

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 107 · function

```
void SRadialBox::SetClockwiseOrder(bool bInClockwiseOrder)
```

Выполняет присваивание bClockwiseOrder из bInClockwiseOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bClockwiseOrder значение bInClockwiseOrder
```

<a id="sym-1563508"></a>

## SRadialBox::SetSectorCentralAngle

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 108 · prototype

```
void SRadialBox::SetSectorCentralAngle(float InSectorCentralAngle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558038)

<a id="sym-1563509"></a>

## SRadialBox::SetMarginSize

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 109 · function

```
void SRadialBox::SetMarginSize(float InMarginSize)
```

Выполняет присваивание MarginSize из InMarginSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в MarginSize значение InMarginSize
```

<a id="sym-1563510"></a>

## SRadialBox::SetUseAllottedWidth

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 111 · prototype

```
void SRadialBox::SetUseAllottedWidth(bool bInUseAllottedWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558039)

<a id="sym-1563511"></a>

## SRadialBox::InternalNormalizeAngle

Source/Runtime/Slate/Public/Widgets/Layout/SRadialBox.h, строка 116 · prototype

```
float SRadialBox::InternalNormalizeAngle(float Angle) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558040)

Комментарий исходника

```
Mods the angle so it's between 0-360
```

<a id="sym-1563512"></a>

## SResponsiveGridPanel::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 54 · function

```
SResponsiveGridPanel::FSlot::FSlot(int32 Row)
```

AST · строки 54–58

```
55 Инициализирует — : TBasicLayoutWidgetSlot<FSlot>(HAlign_Fill, VAlign_Fill) , RowParam(FMath::Max(0, Row)) , ColumnLayouts()
58 Пустое тело функции.
```

<a id="sym-1563513"></a>

## SResponsiveGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 61 · function

```
SResponsiveGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TBasicLayoutWidgetSlot<FSlot>)
```

Границы Ctags · строки 61–87

```
65 Объявляет — FColumnLayout ColumnLayout;
66 Записывает в ColumnLayout.LayoutSize значение LayoutSize
67 Записывает в ColumnLayout.Span значение FMath::Max(0, ColumnSpan)
68 Записывает в ColumnLayout.Offset значение ColumnOffset
70 Объявляет — bool Inserted = false;
71 Цикл — for (int32 Index = 0; Index < ColumnLayouts.Num(); Index++)
73   Если (ColumnLayout.LayoutSize < ColumnLayouts[Index].LayoutSize)
75     Вызывает ColumnLayouts.Insert(ColumnLayout, Index)
76     Записывает в Inserted значение true
77     Выходит из ближайшего цикла или switch — break;
81 Если (!Inserted)
83   Вызывает ColumnLayouts.Add(ColumnLayout)
86 Возвращает *this
```

<a id="sym-1563514"></a>

## SResponsiveGridPanel::FSlot::SLATE_SLOT_END_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 91 · function

```
SResponsiveGridPanel::FSlot::SLATE_SLOT_END_ARGS()
```

Границы Ctags · строки 91–97

```
95 Вызывает TBasicLayoutWidgetSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
96 Записывает в ColumnLayouts значение MoveTemp(InArgs.ColumnLayouts)
```

<a id="sym-1563515"></a>

## SResponsiveGridPanel::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 113 · function

```
FSlot::FSlotArguments SResponsiveGridPanel::Slot(int32 Row)
```

AST · строки 113–116

```
115 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>(Row))
```

<a id="sym-1563516"></a>

## SResponsiveGridPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 118 · function

```
SResponsiveGridPanel::SLATE_BEGIN_ARGS(SResponsiveGridPanel)
```

AST · строки 118–123

```
119 Инициализирует — : _ColumnGutter(0) , _RowGutter(0)
122 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563517"></a>

## SResponsiveGridPanel::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 125 · function

```
SResponsiveGridPanel::SLATE_ARGUMENT(float,ColumnGutter)
```

Границы Ctags · строки 125–139

```
133 Если (RowFillCoefficients.Num() <= RowId)
135   Вызывает RowFillCoefficients.AddZeroed(RowId - RowFillCoefficients.Num() + 1)
137 Записывает в RowFillCoefficients[RowId] значение Coefficient
138 Возвращает Me()
```

<a id="sym-1563518"></a>

## SResponsiveGridPanel::SResponsiveGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 146 · prototype

```
SLATE_END_ARGS () SResponsiveGridPanel::SResponsiveGridPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1563519"></a>

## SResponsiveGridPanel::~SResponsiveGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 147 · prototype

```
SResponsiveGridPanel::~SResponsiveGridPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558043)

<a id="sym-1563520"></a>

## SResponsiveGridPanel::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 150 · prototype

```
void SResponsiveGridPanel::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558046)

Комментарий исходника

```
Removes all rows from the panel
```

<a id="sym-1563521"></a>

## SResponsiveGridPanel::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 152 · prototype

```
void SResponsiveGridPanel::Construct(const FArguments & InArgs,int32 TotalColumns)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558047)

<a id="sym-1563522"></a>

## SResponsiveGridPanel::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 155 · prototype

```
FScopedWidgetSlotArguments SResponsiveGridPanel::AddSlot(int32 Row)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558044)

<a id="sym-1563523"></a>

## SResponsiveGridPanel::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 157 · prototype

```
bool SResponsiveGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558045)

<a id="sym-1563524"></a>

## SResponsiveGridPanel::SetRowFill

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 159 · prototype

```
void SResponsiveGridPanel::SetRowFill(int32 RowId,float Coefficient)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558056)

<a id="sym-1563525"></a>

## SResponsiveGridPanel::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 165 · prototype

```
int32 SResponsiveGridPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558048)

<a id="sym-1563526"></a>

## SResponsiveGridPanel::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 166 · prototype

```
void SResponsiveGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558049)

<a id="sym-1563527"></a>

## SResponsiveGridPanel::CacheDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 167 · prototype

```
void SResponsiveGridPanel::CacheDesiredSize(float)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558050)

<a id="sym-1563528"></a>

## SResponsiveGridPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 168 · prototype

```
FChildren * SResponsiveGridPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558054)

<a id="sym-1563529"></a>

## SResponsiveGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 172 · prototype

```
FVector2D SResponsiveGridPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558051)

Комментарий исходника

```
~ Begin SWidget overrides.
```

<a id="sym-1563530"></a>

## SResponsiveGridPanel::ComputePartialSums

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 183 · prototype

```
void SResponsiveGridPanel::ComputePartialSums(TArray<float> & TurnMeIntoPartialSums)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558055)

Комментарий исходника

```
Given an array of values, re-populate the array such that every contains the partial sums up to that element.
i.e. Array[N] = Array.Sum(0 .. N-1)

The resulting array is 1-element longer.
```

<a id="sym-1563531"></a>

## SResponsiveGridPanel::DistributeSizeContributions

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 186 · prototype

```
void SResponsiveGridPanel::DistributeSizeContributions(float SizeContribution,TArray<float> & DistributeOverMe,int32 StartIndex,int32 UpperBound)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558053)

Комментарий исходника

```
Given a SizeContribution, distribute it to the elements in DistributeOverMe at indexes from [StartIndex .. UpperBound)
```

<a id="sym-1563532"></a>

## SResponsiveGridPanel::FindInsertSlotLocation

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 191 · prototype

```
int32 SResponsiveGridPanel::FindInsertSlotLocation(SResponsiveGridPanel::FSlot * InSlot) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558057)

Комментарий исходника

```
Return the location where to insert the slot. INDEX_NONE if we insert it at the end.
```

<a id="sym-1563533"></a>

## SResponsiveGridPanel::ComputeDesiredCellSizes

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 194 · prototype

```
void SResponsiveGridPanel::ComputeDesiredCellSizes(float AvailableWidth,TArray<float> & OutColumns,TArray<float> & OutRows,TArray<float> & OutRowToSlot) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558052)

Комментарий исходника

```
Compute the sizes of columns and rows needed to fit all the slots in this grid.
```

<a id="sym-1563534"></a>

## SResponsiveGridPanel::LayoutDebugPaint

Source/Runtime/Slate/Public/Widgets/Layout/SResponsiveGridPanel.h, строка 197 · prototype

```
int32 SResponsiveGridPanel::LayoutDebugPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558058)

Комментарий исходника

```
Draw the debug grid of rows and colummns; useful for inspecting the GridPanel's logic. See OnPaint() for parameter meaning
```

<a id="sym-1563535"></a>

## SSafeZone::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 31 · function

```
SSafeZone::SLATE_BEGIN_ARGS(SSafeZone)
```

AST · строки 31–46

```
32 Инициализирует — : _HAlign( HAlign_Fill ) , _VAlign( VAlign_Fill ) , _Padding( 0.0f ) , _Content() , _IsTitleSafe( false ) , _SafeAreaScale(1,1,1,1) , _PadLeft( true ) , _PadRight( true ) , _PadTop( true ) , _PadBottom( true ) #if WITH_EDITOR , _OverrideScreenSize() , _OverrideDpiScale()
46 Пустое тело функции.
```

<a id="sym-1563536"></a>

## SSafeZone::SSafeZone

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 93 · prototype

```
SSafeZone::SSafeZone()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558059)

<a id="sym-1563537"></a>

## SSafeZone::~SSafeZone

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 94 · prototype

```
SSafeZone::~SSafeZone()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558063)

<a id="sym-1563538"></a>

## SSafeZone::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 96 · prototype

```
void SSafeZone::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558062)

<a id="sym-1563539"></a>

## SSafeZone::SetTitleSafe

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 98 · prototype

```
void SSafeZone::SetTitleSafe(bool bIsTitleSafe)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558064)

<a id="sym-1563540"></a>

## SSafeZone::SetSafeAreaScale

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 99 · prototype

```
void SSafeZone::SetSafeAreaScale(FMargin InSafeAreaScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558070)

<a id="sym-1563541"></a>

## SSafeZone::SetSidesToPad

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 101 · prototype

```
void SSafeZone::SetSidesToPad(bool InPadLeft,bool InPadRight,bool InPadTop,bool InPadBottom)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558066)

<a id="sym-1563542"></a>

## SSafeZone::GetSafeMargin

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 103 · prototype

```
FMargin SSafeZone::GetSafeMargin(float InLayoutScale) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558069)

<a id="sym-1563543"></a>

## SSafeZone::SetOverrideScreenInformation

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 106 · prototype

```
void SSafeZone::SetOverrideScreenInformation(TOptional<FVector2D> InScreenSize,TOptional<float> InOverrideDpiScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558067)

<a id="sym-1563544"></a>

## SSafeZone::DebugSafeAreaUpdated

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 107 · prototype

```
void SSafeZone::DebugSafeAreaUpdated(const FMargin & NewSafeZone,bool bShouldRecacheMetrics)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558068)

<a id="sym-1563545"></a>

## SSafeZone::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 110 · prototype

```
void SSafeZone::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558072)

<a id="sym-1563546"></a>

## SSafeZone::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 111 · prototype

```
FVector2D SSafeZone::ComputeDesiredSize(float LayoutScale) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558073)

<a id="sym-1563547"></a>

## SSafeZone::SetGlobalSafeZoneScale

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 113 · prototype

```
void SSafeZone::SetGlobalSafeZoneScale(TOptional<float> InScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558060)

<a id="sym-1563548"></a>

## SSafeZone::GetGlobalSafeZoneScale

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 114 · prototype

```
TOptional<float> SSafeZone::GetGlobalSafeZoneScale()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558061)

<a id="sym-1563549"></a>

## SSafeZone::UpdateSafeMargin

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 118 · prototype

```
void SSafeZone::UpdateSafeMargin()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558065)

<a id="sym-1563550"></a>

## SSafeZone::ComputeScaledSafeMargin

Source/Runtime/Slate/Public/Widgets/Layout/SSafeZone.h, строка 119 · prototype

```
FMargin SSafeZone::ComputeScaledSafeMargin(float Scale) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558071)

<a id="sym-1563551"></a>

## SScaleBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 81 · function

```
SScaleBox::SLATE_BEGIN_ARGS(SScaleBox)
```

AST · строки 81–89

```
82 Инициализирует — : _Content() , _HAlign(HAlign_Center) , _VAlign(VAlign_Center) , _StretchDirection(EStretchDirection::Both) , _Stretch(EStretch::None) , _UserSpecifiedScale(1.0f) , _IgnoreInheritedScale(false)
89 Пустое тело функции.
```

<a id="sym-1563552"></a>

## SScaleBox::SScaleBox

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 120 · prototype

```
SScaleBox::SScaleBox()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558076)

Комментарий исходника

```
Constructor
```

<a id="sym-1563553"></a>

## SScaleBox::~SScaleBox

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 123 · prototype

```
SScaleBox::~SScaleBox()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558078)

<a id="sym-1563554"></a>

## SScaleBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 125 · prototype

```
void SScaleBox::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1563555"></a>

## SScaleBox::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 128 · prototype

```
void SScaleBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558083)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563556"></a>

## SScaleBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 129 · prototype

```
int32 SScaleBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558084)

<a id="sym-1563557"></a>

## SScaleBox::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 133 · prototype

```
void SScaleBox::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558085)

Комментарий исходника

```
See Content slot
```

<a id="sym-1563558"></a>

## SScaleBox::SetHAlign

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 136 · prototype

```
void SScaleBox::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558086)

Комментарий исходника

```
See HAlign argument
```

<a id="sym-1563559"></a>

## SScaleBox::SetVAlign

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 139 · prototype

```
void SScaleBox::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558087)

Комментарий исходника

```
See VAlign argument
```

<a id="sym-1563560"></a>

## SScaleBox::SetStretchDirection

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 142 · prototype

```
void SScaleBox::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558088)

Комментарий исходника

```
See StretchDirection argument
```

<a id="sym-1563561"></a>

## SScaleBox::SetStretch

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 145 · prototype

```
void SScaleBox::SetStretch(EStretch::Type InStretch)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558089)

Комментарий исходника

```
See Stretch argument
```

<a id="sym-1563562"></a>

## SScaleBox::SetUserSpecifiedScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 148 · prototype

```
void SScaleBox::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558090)

Комментарий исходника

```
See UserSpecifiedScale argument
```

<a id="sym-1563563"></a>

## SScaleBox::SetIgnoreInheritedScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 151 · prototype

```
void SScaleBox::SetIgnoreInheritedScale(bool InIgnoreInheritedScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558091)

Комментарий исходника

```
Set IgnoreInheritedScale argument
```

<a id="sym-1563564"></a>

## SScaleBox::SetOverrideScreenInformation

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 154 · prototype

```
void SScaleBox::SetOverrideScreenInformation(TOptional<FVector2D> InScreenSize)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558097)

<a id="sym-1563565"></a>

## SScaleBox::CustomPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 159 · prototype

```
bool SScaleBox::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558079)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563566"></a>

## SScaleBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 160 · prototype

```
FVector2D SScaleBox::ComputeDesiredSize(float InScale) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558092)

<a id="sym-1563567"></a>

## SScaleBox::GetRelativeLayoutScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 161 · prototype

```
float SScaleBox::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558093)

<a id="sym-1563568"></a>

## SScaleBox::DoesScaleRequireNormalizingPrepassOrLocalGeometry

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 164 · prototype

```
bool SScaleBox::DoesScaleRequireNormalizingPrepassOrLocalGeometry() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558080)

<a id="sym-1563569"></a>

## SScaleBox::IsDesiredSizeDependentOnAreaAndScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 165 · prototype

```
bool SScaleBox::IsDesiredSizeDependentOnAreaAndScale() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558081)

<a id="sym-1563570"></a>

## SScaleBox::ComputeContentScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 166 · prototype

```
float SScaleBox::ComputeContentScale(const FGeometry & PaintGeometry) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558082)

<a id="sym-1563571"></a>

## SScaleBox::RefreshSafeZoneScale

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 168 · prototype

```
void SScaleBox::RefreshSafeZoneScale()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558094)

<a id="sym-1563572"></a>

## SScaleBox::HandleSafeFrameChangedEvent

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 169 · prototype

```
void SScaleBox::HandleSafeFrameChangedEvent()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558095)

<a id="sym-1563573"></a>

## SScaleBox::DebugSafeAreaUpdated

Source/Runtime/Slate/Public/Widgets/Layout/SScaleBox.h, строка 172 · prototype

```
void SScaleBox::DebugSafeAreaUpdated(const FMargin & NewSafeZone,bool bShouldRecacheMetrics)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558096)

<a id="sym-1563574"></a>

## SScissorRectBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 36 · function

```
SScissorRectBox::SLATE_BEGIN_ARGS(SScissorRectBox)
```

AST · строки 36–40

```
38 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
39 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1563575"></a>

## SScissorRectBox::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 41 · prototype

```
SScissorRectBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1563576"></a>

## SScissorRectBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 46 · prototype

```
void SScissorRectBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558099)

<a id="sym-1563577"></a>

## SScissorRectBox::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 51 · prototype

```
void SScissorRectBox::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558104)

Комментарий исходника

```
See the Content slot.
```

<a id="sym-1563578"></a>

## SScissorRectBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 54 · prototype

```
FVector2D SScissorRectBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558100)

<a id="sym-1563579"></a>

## SScissorRectBox::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 55 · prototype

```
void SScissorRectBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558101)

<a id="sym-1563580"></a>

## SScissorRectBox::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 56 · prototype

```
FChildren * SScissorRectBox::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558102)

<a id="sym-1563581"></a>

## SScissorRectBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SScissorRectBox.h, строка 57 · prototype

```
int32 SScissorRectBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558103)

<a id="sym-1563582"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUserScrolled,float)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUserScrolled,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563583"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnScrollBarVisibilityChanged,EVisibility)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScrollBarVisibilityChanged,EVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563584"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 31 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1563585"></a>

## SScrollBar::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 41 · function

```
SScrollBar::SLATE_BEGIN_ARGS(SScrollBar)
```

AST · строки 41–57

```
42 Инициализирует — : _Style( &FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("Scrollbar") ) , _OnUserScrolled() , _AlwaysShowScrollbar(false) , _AlwaysShowScrollbarTrack(true) , _ScrollbarDisabledVisibility(EVisibility::Collapsed) #if PLATFORM_UI_HAS_MOBILE_SCROLLBARS , _HideWhenNotInUse(true) #else , _HideWhenNotInUse(false) #endif , _PreventThrottling(false) , _Orientation( Orient_Vertical ) , _DragFocusCause( EFocusCause::Mouse ) , _Thickness() , _Padding( DefaultUniformPadding )
57 Пустое тело функции.
```

<a id="sym-1563586"></a>

## SScrollBar::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 60 · prototype

```
SScrollBar::SLATE_STYLE_ARGUMENT(FScrollBarStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The style to use for this scrollbar
```

<a id="sym-1563587"></a>

## SScrollBar::SetOnUserScrolled

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 88 · prototype

```
void SScrollBar::SetOnUserScrolled(const FOnUserScrolled & InHandler)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558108)

Комментарий исходника

```
Set the handler to be invoked when the user scrolls.

@param InHandler   Method to execute when the user scrolls the scrollbar
```

<a id="sym-1563588"></a>

## SScrollBar::SetOnScrollBarVisibilityChanged

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 95 · prototype

```
void SScrollBar::SetOnScrollBarVisibilityChanged(const FOnScrollBarVisibilityChanged & InHandler)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558109)

Комментарий исходника

```
Set the handler to be invoked when scroll bar visibility changes.

@param InHandler   Method to execute when scroll bar visibility changed
```

<a id="sym-1563589"></a>

## SScrollBar::SetState

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 106 · prototype

```
void SScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction,bool bCallOnUserScrolled=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558110)

Комментарий исходника

```
Set the offset and size of the track's thumb.
Note that the maximum offset is 1.0-ThumbSizeFraction.
If the user can view 1/3 of the items in a single page, the maximum offset will be ~0.667f

@param InOffsetFraction     Offset of the thumbnail from the top as a fraction of the total available scroll space.
@param InThumbSizeFraction  Size of thumbnail as a fraction of the total available scroll space.
@param bCallOnUserScrolled  If true, OnUserScrolled will be called with InOffsetFraction
```

<a id="sym-1563590"></a>

## SScrollBar::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 109 · prototype

```
FReply SScrollBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558111)

Комментарий исходника

```
SWidget
```

<a id="sym-1563591"></a>

## SScrollBar::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 110 · prototype

```
FReply SScrollBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558112)

<a id="sym-1563592"></a>

## SScrollBar::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 111 · prototype

```
FReply SScrollBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558113)

<a id="sym-1563593"></a>

## SScrollBar::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 112 · prototype

```
void SScrollBar::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558114)

<a id="sym-1563594"></a>

## SScrollBar::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 113 · prototype

```
void SScrollBar::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558115)

<a id="sym-1563595"></a>

## SScrollBar::IsNeeded

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 117 · prototype

```
bool SScrollBar::IsNeeded() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558117)

Комментарий исходника

```
@return true if scrolling is possible; false if the view is big enough to fit all the content
```

<a id="sym-1563596"></a>

## SScrollBar::DistanceFromTop

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 120 · prototype

```
float SScrollBar::DistanceFromTop() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558118)

Комментарий исходника

```
@return normalized distance from top
```

<a id="sym-1563597"></a>

## SScrollBar::DistanceFromBottom

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 123 · prototype

```
float SScrollBar::DistanceFromBottom() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558119)

Комментарий исходника

```
@return normalized distance from bottom
```

<a id="sym-1563598"></a>

## SScrollBar::ThumbSizeFraction

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 126 · prototype

```
float SScrollBar::ThumbSizeFraction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558120)

Комментарий исходника

```
@return normalized percentage of track covered by thumb bar
```

<a id="sym-1563599"></a>

## SScrollBar::ShouldBeVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 129 · prototype

```
EVisibility SScrollBar::ShouldBeVisible() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558128)

Комментарий исходника

```
@return the scrollbar's visibility as a product of internal rules and user-specified visibility
```

<a id="sym-1563600"></a>

## SScrollBar::IsScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 132 · prototype

```
bool SScrollBar::IsScrolling() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558129)

Комментарий исходника

```
@return True if the user is scrolling by dragging the scroll bar thumb.
```

<a id="sym-1563601"></a>

## SScrollBar::GetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 135 · prototype

```
EOrientation SScrollBar::GetOrientation() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558130)

Комментарий исходника

```
@return the orientation in which the scrollbar is scrolling.
```

<a id="sym-1563602"></a>

## SScrollBar::SetStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 138 · prototype

```
void SScrollBar::SetStyle(const FScrollBarStyle * InStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558131)

Комментарий исходника

```
Set argument Style
```

<a id="sym-1563603"></a>

## SScrollBar::InvalidateStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 141 · prototype

```
void SScrollBar::InvalidateStyle()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558132)

Комментарий исходника

```
Invalidate the style
```

<a id="sym-1563604"></a>

## SScrollBar::SetUserVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 144 · prototype

```
void SScrollBar::SetUserVisibility(TAttribute<EVisibility> InUserVisibility)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558133)

Комментарий исходника

```
Set UserVisibility attribute
```

<a id="sym-1563605"></a>

## SScrollBar::SetDragFocusCause

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 147 · prototype

```
void SScrollBar::SetDragFocusCause(EFocusCause InDragFocusCause)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558134)

Комментарий исходника

```
Set DragFocusCause attribute
```

<a id="sym-1563606"></a>

## SScrollBar::SetThickness

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 150 · prototype

```
void SScrollBar::SetThickness(TAttribute<FVector2D> InThickness)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558135)

Комментарий исходника

```
Set Thickness attribute
```

<a id="sym-1563607"></a>

## SScrollBar::SetScrollBarAlwaysVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 153 · prototype

```
void SScrollBar::SetScrollBarAlwaysVisible(bool InAlwaysVisible)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558136)

Комментарий исходника

```
Set ScrollBarAlwaysVisible attribute
```

<a id="sym-1563608"></a>

## SScrollBar::SetScrollBarTrackAlwaysVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 160 · prototype

```
void SScrollBar::SetScrollBarTrackAlwaysVisible(bool InAlwaysVisible)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558137)

Комментарий исходника

```
Set ScrollBarTrackAlwaysVisible attribute.
Even if true, tracks will only be visible if the brush from the style has an ImageSize.
See FScrollBarStyle::VerticalBottomSlotImage and equivalents
```

<a id="sym-1563609"></a>

## SScrollBar::SetScrollbarDisabledVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 163 · prototype

```
void SScrollBar::SetScrollbarDisabledVisibility(EVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558138)

Комментарий исходника

```
Set the visibility of the ScrollBar when it is not needed. The default value is EVisibility::Collapsed.
```

<a id="sym-1563610"></a>

## SScrollBar::AlwaysShowScrollbar

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 166 · prototype

```
bool SScrollBar::AlwaysShowScrollbar() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558139)

Комментарий исходника

```
Returns True when the scrollbar should always be shown, else False
```

<a id="sym-1563611"></a>

## SScrollBar::BeginScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 169 · prototype

```
void SScrollBar::BeginScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558125)

Комментарий исходника

```
Allows external scrolling panels to notify the scrollbar when scrolling begins.
```

<a id="sym-1563612"></a>

## SScrollBar::EndScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 172 · prototype

```
void SScrollBar::EndScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558126)

Комментарий исходника

```
Allows external scrolling panels to notify the scrollbar when scrolling ends.
```

<a id="sym-1563613"></a>

## SScrollBar::SScrollBar

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 174 · prototype

```
SScrollBar::SScrollBar()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558121)

<a id="sym-1563614"></a>

## SScrollBar::~SScrollBar

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 175 · prototype

```
SScrollBar::~SScrollBar()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558122)

<a id="sym-1563615"></a>

## SScrollBar::ExecuteOnUserScrolled

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 180 · prototype

```
void SScrollBar::ExecuteOnUserScrolled(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558116)

Комментарий исходника

```
Execute the on user scrolled delegate
```

<a id="sym-1563616"></a>

## SScrollBar::GetTrackOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 183 · prototype

```
FSlateColor SScrollBar::GetTrackOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558123)

Комментарий исходника

```
We fade the scroll track unless it is being hovered
```

<a id="sym-1563617"></a>

## SScrollBar::GetThumbOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 186 · prototype

```
FLinearColor SScrollBar::GetThumbOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558124)

Комментарий исходника

```
We always show a subtle scroll thumb, but highlight it extra when dragging
```

<a id="sym-1563618"></a>

## SScrollBar::GetDragThumbImage

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 189 · prototype

```
const FSlateBrush * SScrollBar::GetDragThumbImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558127)

Комментарий исходника

```
@return the name of an image for the scrollbar thumb based on whether the user is dragging or hovering it.
```

<a id="sym-1563619"></a>

## SScrollBar::GetUserVisibilityAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBar.h, строка 191 · function

```
TSlateAttributeRef<EVisibility> SScrollBar::GetUserVisibilityAttribute() const
```

AST · строки 191–194

```
193 Возвращает TSlateAttributeRef<EVisibility>{SharedThis(this), UserVisibilityAttribute}
```

<a id="sym-1563620"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 17 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1563621"></a>

## SScrollBarTrack::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 28 · function

```
SScrollBarTrack::FSlot::FSlot()
```

AST · строки 28–30

```
29 Инициализирует — : TSlotBase<FSlot>()
30 Пустое тело функции.
```

<a id="sym-1563622"></a>

## SScrollBarTrack::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 33 · function

```
SScrollBarTrack::SLATE_BEGIN_ARGS(SScrollBarTrack)
```

AST · строки 33–40

```
34 Инициализирует — : _TopSlot() , _ThumbSlot() , _BottomSlot() , _Orientation(Orient_Vertical)
39 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563623"></a>

## SScrollBarTrack::SLATE_NAMED_SLOT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 42 · function

```
SScrollBarTrack::SLATE_NAMED_SLOT(FArguments,TopSlot)
```

Границы Ctags · строки 42–52

```
51 Пустое тело функции.
```

<a id="sym-1563624"></a>

## SScrollBarTrack::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 59 · prototype

```
void SScrollBarTrack::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558140)

Комментарий исходника

```
Construct the widget from a Declaration

@param InArgs  Declaration from which to construct the widget.
```

<a id="sym-1563625"></a>

## SScrollBarTrack::FTrackSizeInfo::FTrackSizeInfo

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 63 · function

```
SScrollBarTrack::FTrackSizeInfo::FTrackSizeInfo(const FGeometry & TrackGeometry,EOrientation InOrientation,float InMinThumbSize,float ThumbSizeAsFractionOfTrack,float ThumbOffsetAsFractionOfTrack)
```

AST · строки 63–70

```
65 Записывает в BiasedTrackSize значение ((InOrientation == Orient_Horizontal) ? TrackGeometry.GetLocalSize().X : TrackGeometry.GetLocalSize().Y) - InMinThumbSize
66 Объявляет — const float AccurateThumbSize = ThumbSizeAsFractionOfTrack * (BiasedTrackSize);
67 Записывает в ThumbStart значение BiasedTrackSize * ThumbOffsetAsFractionOfTrack
68 Записывает в ThumbSize значение InMinThumbSize + AccurateThumbSize
```

<a id="sym-1563626"></a>

## SScrollBarTrack::FTrackSizeInfo::GetThumbEnd

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 75 · function

```
float SScrollBarTrack::FTrackSizeInfo::GetThumbEnd()
```

AST · строки 75–78

```
77 Возвращает ThumbStart + ThumbSize
```

<a id="sym-1563627"></a>

## SScrollBarTrack::GetTrackSizeInfo

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 81 · prototype

```
FTrackSizeInfo SScrollBarTrack::GetTrackSizeInfo(const FGeometry & InTrackGeometry) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558141)

<a id="sym-1563628"></a>

## SScrollBarTrack::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 90 · prototype

```
void SScrollBarTrack::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558142)

Комментарий исходника

```
Panels arrange their children in a space described by the AllottedGeometry parameter. The results of the arrangement
should be returned by appending a FArrangedWidget pair for every child widget. See StackPanel for an example

@param AllottedGeometry    The geometry allotted for this widget by its parent.
@param ArrangedChildren    The array to which to add the WidgetGeometries that represent the arranged children.
```

<a id="sym-1563629"></a>

## SScrollBarTrack::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 98 · prototype

```
FVector2D SScrollBarTrack::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558143)

Комментарий исходника

```
A Panel's desired size in the space required to arrange of its children on the screen while respecting all of
the children's desired sizes and any layout-related options specified by the user. See StackPanel for an example.

@return The desired size.
```

<a id="sym-1563630"></a>

## SScrollBarTrack::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 101 · prototype

```
FChildren * SScrollBarTrack::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558144)

Комментарий исходника

```
@return  The children of a panel in a slot-agnostic way.
```

<a id="sym-1563631"></a>

## SScrollBarTrack::SetSizes

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 103 · prototype

```
void SScrollBarTrack::SetSizes(float InThumbOffsetFraction,float InThumbSizeFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558145)

<a id="sym-1563632"></a>

## SScrollBarTrack::IsNeeded

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 105 · prototype

```
bool SScrollBarTrack::IsNeeded() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558146)

<a id="sym-1563633"></a>

## SScrollBarTrack::DistanceFromTop

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 107 · prototype

```
float SScrollBarTrack::DistanceFromTop() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558147)

<a id="sym-1563634"></a>

## SScrollBarTrack::DistanceFromBottom

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 109 · prototype

```
float SScrollBarTrack::DistanceFromBottom() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558148)

<a id="sym-1563635"></a>

## SScrollBarTrack::GetMinThumbSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 111 · prototype

```
float SScrollBarTrack::GetMinThumbSize() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558149)

<a id="sym-1563636"></a>

## SScrollBarTrack::GetThumbSizeFraction

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 113 · prototype

```
float SScrollBarTrack::GetThumbSizeFraction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558150)

<a id="sym-1563637"></a>

## SScrollBarTrack::SetIsAlwaysVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 115 · prototype

```
void SScrollBarTrack::SetIsAlwaysVisible(bool InIsAlwaysVisible)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558151)

<a id="sym-1563638"></a>

## SScrollBarTrack::InvalidateIsNeeded

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBarTrack.h, строка 118 · prototype

```
void SScrollBarTrack::InvalidateIsNeeded(bool bWasNeeded)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558152)

<a id="sym-1563639"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1563640"></a>

## SScrollBorder::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 29 · function

```
SScrollBorder::SLATE_BEGIN_ARGS(SScrollBorder)
```

AST · строки 29–32

```
30 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FScrollBorderStyle>("ScrollBorder") ) , _BorderFadeDistance( FVector2D(0.01f, 0.01f) )
32 Пустое тело функции.
```

<a id="sym-1563641"></a>

## SScrollBorder::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 35 · prototype

```
SScrollBorder::SLATE_STYLE_ARGUMENT(FScrollBorderStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Style used to draw this scroll border
```

<a id="sym-1563642"></a>

## SScrollBorder::~SScrollBorder

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 45 · prototype

```
SScrollBorder::~SScrollBorder()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558155)

<a id="sym-1563643"></a>

## SScrollBorder::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 50 · prototype

```
void SScrollBorder::Construct(const FArguments & InArgs,TSharedRef<IScrollableWidget> InScrollableWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558156)

Комментарий исходника

```
Constructs a scrollable border overlay for the specified ScrollableWidget
```

<a id="sym-1563644"></a>

## SScrollBorder::SetBorderFadeDistance

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 53 · prototype

```
void SScrollBorder::SetBorderFadeDistance(TAttribute<FVector2D> InBorderFadeDistance)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558157)

<a id="sym-1563645"></a>

## SScrollBorder::GetBorderFadeDistanceAttribute

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 54 · function

```
TSlateAttributeRef<FVector2D> SScrollBorder::GetBorderFadeDistanceAttribute() const
```

AST · строки 54–57

```
56 Возвращает TSlateAttributeRef<FVector2D>{SharedThis(this), BorderFadeDistanceAttribute}
```

<a id="sym-1563646"></a>

## SScrollBorder::GetTopBorderOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 60 · prototype

```
FSlateColor SScrollBorder::GetTopBorderOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558158)

Комментарий исходника

```
Gets the top border opacity.
```

<a id="sym-1563647"></a>

## SScrollBorder::GetBottomBorderOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBorder.h, строка 63 · prototype

```
FSlateColor SScrollBorder::GetBottomBorderOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558159)

Комментарий исходника

```
Gets the bottom border opacity.
```

<a id="sym-1563648"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 32 · prototype

```
DECLARE_DELEGATE(FOnScrollBoxFocusReceived)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScrollBoxFocusReceived). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1563649"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 33 · prototype

```
DECLARE_DELEGATE(FOnScrollBoxFocusLost)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScrollBoxFocusLost). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1563650"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 34 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnScrollBoxFocusChanging,const FWeakWidgetPath &,const FWidgetPath &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScrollBoxFocusChanging,const FWeakWidgetPath &,const FWidgetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1563651"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 78 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1563652"></a>

## SScrollBox::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 89 · function

```
SScrollBox::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TBasicLayoutWidgetSlot<FSlot>,TResizingWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 89–95

```
93 Записывает в _SizeParam значение FAuto()
94 Возвращает Me()
```

<a id="sym-1563653"></a>

## SScrollBox::FSlot::FillSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 98 · function

```
FSlotArguments & SScrollBox::FSlot::FillSize(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 98–102

```
100 Записывает в _SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
101 Возвращает Me()
```

<a id="sym-1563654"></a>

## SScrollBox::FSlot::FillContentSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 110 · function

```
FSlotArguments & SScrollBox::FSlot::FillContentSize(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 110–114

```
112 Записывает в _SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
113 Возвращает Me()
```

<a id="sym-1563655"></a>

## SScrollBox::FSlot::MinSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 117 · function

```
FSlotArguments & SScrollBox::FSlot::MinSize(TAttribute<float> InMinHeight)
```

Границы Ctags · строки 117–121

```
119 Записывает в _MinSize значение MoveTemp(InMinHeight)
120 Возвращает Me()
```

<a id="sym-1563656"></a>

## SScrollBox::FSlot::MaxSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 124 · function

```
FSlotArguments & SScrollBox::FSlot::MaxSize(TAttribute<float> InMaxHeight)
```

Границы Ctags · строки 124–128

```
126 Записывает в _MaxSize значение MoveTemp(InMaxHeight)
127 Возвращает Me()
```

<a id="sym-1563657"></a>

## SScrollBox::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 132 · function

```
SLATE_SLOT_END_ARGS () SScrollBox::FSlot::FSlot()
```

AST · строки 132–137

```
133 Инициализирует — : TBasicLayoutWidgetSlot<FSlot>(HAlign_Fill, VAlign_Fill) , TResizingWidgetSlotMixin<SScrollBox::FSlot>()
136 Записывает в this->SizeRule значение FSizeParam::SizeRule_Auto
```

<a id="sym-1563658"></a>

## SScrollBox::FSlot::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 139 · prototype

```
void SScrollBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558164)

<a id="sym-1563659"></a>

## SScrollBox::FSlot::RegisterAttributes

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 140 · prototype

```
void SScrollBox::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558165)

<a id="sym-1563660"></a>

## SScrollBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 155 · function

```
SScrollBox::SLATE_BEGIN_ARGS(SScrollBox)
```

AST · строки 155–186

```
156 Инициализирует — : _Style( &FAppStyle::Get().GetWidgetStyle<FScrollBoxStyle>("ScrollBox") ) , _ScrollBarStyle( &FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar") ) , _ExternalScrollbar() , _Orientation(Orient_Vertical) , _ScrollBarVisibility(EVisibility::Visible) , _ScrollBarAlwaysVisible(false) , _ScrollBarDragFocusCause(EFocusCause::Mouse) , _ScrollBarThickness(FVector2f(_Style->BarThickness, _Style->BarThickness)) , _ScrollBarPadding(2.0f) , _AllowOverscroll(EAllowOverscroll::Yes) , _BackPadScrolling(false) , _FrontPadScrolling(false) , _AnimateWheelScrolling(false) , _ScrollAnimationInterpSpeed(15.f) , _WheelScrollMultiplier(1.f) , _EnableTouchScrolling(true) , _ConsumePointerInput (true) , _NavigationDestination(EDescendantScrollDestination::IntoView) , _NavigationScrollPadding(0.0f) , _ScrollWhenFocusChanges(EScrollWhenFocusChanges::NoScroll) , _ScrollBarRightClickDragAllowed(false) , _OnUserScrolled() , _OnScrollBarVisibilityChanged() , _OnFocusReceived() , _OnFocusLost() , _OnFocusChanging() , _ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) , _AllowContentToShrink(false)
185 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1563661"></a>

## SScrollBox::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 188 · prototype

```
SScrollBox::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1563662"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 215 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,BackPadScrolling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563663"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 217 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,FrontPadScrolling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563664"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 219 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,AnimateWheelScrolling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563665"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 221 · prototype

```
SScrollBox::SLATE_ARGUMENT(float,ScrollAnimationInterpSpeed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563666"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 223 · prototype

```
SScrollBox::SLATE_ARGUMENT(float,WheelScrollMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563667"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 225 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,EnableTouchScrolling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563668"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 227 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,ConsumePointerInput)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563669"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 229 · prototype

```
SScrollBox::SLATE_ARGUMENT(EDescendantScrollDestination,NavigationDestination)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563670"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 235 · prototype

```
SScrollBox::SLATE_ARGUMENT(float,NavigationScrollPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The amount of padding to ensure exists between the item being navigated to, at the edge of the
scrollbox.  Use this if you want to ensure there's a preview of the next item the user could scroll to.
```

<a id="sym-1563671"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 237 · prototype

```
SScrollBox::SLATE_ARGUMENT(EScrollWhenFocusChanges,ScrollWhenFocusChanges)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563672"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 239 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,ScrollBarRightClickDragAllowed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563673"></a>

## SScrollBox::SLATE_EVENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 242 · prototype

```
SScrollBox::SLATE_EVENT(FOnUserScrolled,OnUserScrolled)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the button is clicked
```

<a id="sym-1563674"></a>

## SScrollBox::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 259 · prototype

```
SScrollBox::SLATE_ARGUMENT(bool,AllowContentToShrink)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If enabled, content in the underlying panel will be allowed to shrink with the overall size of the ScrollBox instead of always taking up maximum space
```

<a id="sym-1563675"></a>

## SScrollBox::SScrollBox

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 263 · prototype

```
SLATE_END_ARGS () SScrollBox::SScrollBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-1563676"></a>

## SScrollBox::~SScrollBox

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 264 · prototype

```
SScrollBox::~SScrollBox()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558173)

<a id="sym-1563677"></a>

## SScrollBox::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 267 · prototype

```
FSlot::FSlotArguments SScrollBox::Slot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558166)

Комментарий исходника

```
@return a new slot. Slots contain children for SScrollBox
```

<a id="sym-1563678"></a>

## SScrollBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 269 · prototype

```
void SScrollBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558174)

<a id="sym-1563679"></a>

## SScrollBox::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 273 · prototype

```
FScopedWidgetSlotArguments SScrollBox::AddSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558179)

Комментарий исходника

```
Adds a slot to SScrollBox
```

<a id="sym-1563680"></a>

## SScrollBox::InsertSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 276 · prototype

```
FScopedWidgetSlotArguments SScrollBox::InsertSlot(int32 Index)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558180)

Комментарий исходника

```
Insert a slot at a given position.
```

<a id="sym-1563681"></a>

## SScrollBox::GetSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 279 · prototype

```
const FSlot & SScrollBox::GetSlot(int32 SlotIndex) const
```

Комментарий исходника

```
Returns the slot at the given index.
```

<a id="sym-1563682"></a>

## SScrollBox::GetSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 280 · prototype

```
FSlot & SScrollBox::GetSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558182)

<a id="sym-1563683"></a>

## SScrollBox::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 283 · prototype

```
void SScrollBox::RemoveSlot(const TSharedRef<SWidget> & WidgetToRemove)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558183)

Комментарий исходника

```
Removes the corresponding widget from the set of slots if it exists.
```

<a id="sym-1563684"></a>

## SScrollBox::NumSlots

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 286 · prototype

```
int32 SScrollBox::NumSlots() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558184)

Комментарий исходника

```
@return the number of slots.
```

<a id="sym-1563685"></a>

## SScrollBox::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 289 · prototype

```
void SScrollBox::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558185)

Комментарий исходника

```
Removes all children from the box
```

<a id="sym-1563686"></a>

## SScrollBox::IsRightClickScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 293 · prototype

```
bool SScrollBox::IsRightClickScrolling() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558186)

Комментарий исходника

```
@return Returns true if the user is currently interactively scrolling the view by holding
the right mouse button and dragging.
```

<a id="sym-1563687"></a>

## SScrollBox::GetAllowOverscroll

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 295 · prototype

```
EAllowOverscroll SScrollBox::GetAllowOverscroll() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558246)

<a id="sym-1563688"></a>

## SScrollBox::SetAllowOverscroll

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 297 · prototype

```
void SScrollBox::SetAllowOverscroll(EAllowOverscroll NewAllowOverscroll)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558247)

<a id="sym-1563689"></a>

## SScrollBox::SetAnimateWheelScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 299 · prototype

```
void SScrollBox::SetAnimateWheelScrolling(bool bInAnimateWheelScrolling)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558248)

<a id="sym-1563690"></a>

## SScrollBox::SetScrollingAnimationInterpolationSpeed

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 301 · prototype

```
void SScrollBox::SetScrollingAnimationInterpolationSpeed(float NewScrollingAnimationInterpolationSpeed)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558249)

<a id="sym-1563691"></a>

## SScrollBox::SetWheelScrollMultiplier

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 303 · prototype

```
void SScrollBox::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558250)

<a id="sym-1563692"></a>

## SScrollBox::SetIsTouchScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 306 · prototype

```
void SScrollBox::SetIsTouchScrollingEnabled(const bool bInEnableTouchScrolling)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558251)

Комментарий исходника

```
Enables/disables being able to scroll using touch input.
```

<a id="sym-1563693"></a>

## SScrollBox::SetConsumePointerInput

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 308 · function

```
void SScrollBox::SetConsumePointerInput(bool bInConsumePointerInput)
```

Выполняет присваивание bConsumePointerInput из bInConsumePointerInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–308

```
308 Записывает в bConsumePointerInput значение bInConsumePointerInput
```

<a id="sym-1563694"></a>

## SScrollBox::SetScrollWhenFocusChanges

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 310 · prototype

```
void SScrollBox::SetScrollWhenFocusChanges(EScrollWhenFocusChanges NewScrollWhenFocusChanges)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558252)

<a id="sym-1563695"></a>

## SScrollBox::GetScrollOffset

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 312 · prototype

```
float SScrollBox::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558187)

<a id="sym-1563696"></a>

## SScrollBox::GetScrollPanelContentSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 314 · prototype

```
UE::Slate::FDeprecateVector2DResult SScrollBox::GetScrollPanelContentSize() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558188)

<a id="sym-1563697"></a>

## SScrollBox::GetOverscrollOffset

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 316 · prototype

```
float SScrollBox::GetOverscrollOffset() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558189)

<a id="sym-1563698"></a>

## SScrollBox::GetOverscrollPercentage

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 318 · prototype

```
float SScrollBox::GetOverscrollPercentage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558190)

<a id="sym-1563699"></a>

## SScrollBox::GetViewFraction

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 320 · prototype

```
float SScrollBox::GetViewFraction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558192)

<a id="sym-1563700"></a>

## SScrollBox::GetViewOffsetFraction

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 322 · prototype

```
float SScrollBox::GetViewOffsetFraction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558193)

<a id="sym-1563701"></a>

## SScrollBox::GetScrollOffsetOfEnd

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 325 · prototype

```
float SScrollBox::GetScrollOffsetOfEnd() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558191)

Комментарий исходника

```
Gets the scroll offset of the bottom of the ScrollBox in Slate Units.
```

<a id="sym-1563702"></a>

## SScrollBox::GetIsScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 327 · function

```
bool SScrollBox::GetIsScrolling() const
```

AST · строки 327–327

```
327 Возвращает bIsScrolling
```

<a id="sym-1563703"></a>

## SScrollBox::SetScrollOffset

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 329 · prototype

```
void SScrollBox::SetScrollOffset(float NewScrollOffset)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558194)

<a id="sym-1563704"></a>

## SScrollBox::ScrollToStart

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 331 · prototype

```
void SScrollBox::ScrollToStart()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558195)

<a id="sym-1563705"></a>

## SScrollBox::ScrollToEnd

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 333 · prototype

```
void SScrollBox::ScrollToEnd()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558196)

<a id="sym-1563706"></a>

## SScrollBox::EndInertialScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 335 · prototype

```
void SScrollBox::EndInertialScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558254)

<a id="sym-1563707"></a>

## SScrollBox::ScrollDescendantIntoView

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 344 · prototype

```
void SScrollBox::ScrollDescendantIntoView(const TSharedPtr<SWidget> & WidgetToFind,bool InAnimateScroll=true,EDescendantScrollDestination InDestination=EDescendantScrollDestination::IntoView,float Padding=0)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558197)

Комментарий исходника

```
Attempt to scroll a widget into view, will safely handle non-descendant widgets 

@param WidgetToFind The widget whose geometry we wish to discover.
@param InAnimateScroll	Whether or not to animate the scroll
@param InDestination		Where we want the child widget to stop.
```

<a id="sym-1563708"></a>

## SScrollBox::GetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 347 · prototype

```
EOrientation SScrollBox::GetOrientation()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558204)

Комментарий исходника

```
Get the current orientation of the scrollbox.
```

<a id="sym-1563709"></a>

## SScrollBox::SetNavigationDestination

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 349 · prototype

```
void SScrollBox::SetNavigationDestination(const EDescendantScrollDestination NewNavigationDestination)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558205)

<a id="sym-1563710"></a>

## SScrollBox::SetConsumeMouseWheel

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 351 · prototype

```
void SScrollBox::SetConsumeMouseWheel(EConsumeMouseWheel NewConsumeMouseWheel)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558206)

<a id="sym-1563711"></a>

## SScrollBox::SetAnalogMouseWheelKey

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 353 · prototype

```
void SScrollBox::SetAnalogMouseWheelKey(FKey InAnalogKey)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558207)

<a id="sym-1563712"></a>

## SScrollBox::SetIsFocusable

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 355 · prototype

```
void SScrollBox::SetIsFocusable(bool bInIsFocusable)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558208)

<a id="sym-1563713"></a>

## SScrollBox::SetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 358 · prototype

```
void SScrollBox::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558209)

Комментарий исходника

```
Sets the current orientation of the scrollbox and updates the layout
```

<a id="sym-1563714"></a>

## SScrollBox::SetScrollBarVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 360 · prototype

```
void SScrollBox::SetScrollBarVisibility(EVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558210)

<a id="sym-1563715"></a>

## SScrollBox::SetScrollBarAlwaysVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 362 · prototype

```
void SScrollBox::SetScrollBarAlwaysVisible(bool InAlwaysVisible)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558211)

<a id="sym-1563716"></a>

## SScrollBox::SetScrollBarTrackAlwaysVisible

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 364 · prototype

```
void SScrollBox::SetScrollBarTrackAlwaysVisible(bool InAlwaysVisible)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558212)

<a id="sym-1563717"></a>

## SScrollBox::SetScrollBarThickness

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 366 · prototype

```
void SScrollBox::SetScrollBarThickness(UE::Slate::FDeprecateVector2DParameter InThickness)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558213)

<a id="sym-1563718"></a>

## SScrollBox::SetScrollBarPadding

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 368 · prototype

```
void SScrollBox::SetScrollBarPadding(const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558214)

<a id="sym-1563719"></a>

## SScrollBox::SetScrollBarRightClickDragAllowed

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 370 · prototype

```
void SScrollBox::SetScrollBarRightClickDragAllowed(bool bIsAllowed)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558215)

<a id="sym-1563720"></a>

## SScrollBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 372 · prototype

```
void SScrollBox::SetStyle(const FScrollBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558200)

<a id="sym-1563721"></a>

## SScrollBox::SetScrollBarStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 374 · prototype

```
void SScrollBox::SetScrollBarStyle(const FScrollBarStyle * InBarStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558201)

<a id="sym-1563722"></a>

## SScrollBox::InvalidateStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 376 · prototype

```
void SScrollBox::InvalidateStyle()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558202)

<a id="sym-1563723"></a>

## SScrollBox::InvalidateScrollBarStyle

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 378 · prototype

```
void SScrollBox::InvalidateScrollBarStyle()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558203)

<a id="sym-1563724"></a>

## SScrollBox::Tick

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 383 · prototype

```
void SScrollBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558217)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563725"></a>

## SScrollBox::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 384 · prototype

```
bool SScrollBox::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558218)

<a id="sym-1563726"></a>

## SScrollBox::OnPreviewMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 385 · prototype

```
FReply SScrollBox::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558219)

<a id="sym-1563727"></a>

## SScrollBox::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 386 · prototype

```
FReply SScrollBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558220)

<a id="sym-1563728"></a>

## SScrollBox::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 387 · prototype

```
FReply SScrollBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558221)

<a id="sym-1563729"></a>

## SScrollBox::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 388 · prototype

```
FReply SScrollBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558222)

<a id="sym-1563730"></a>

## SScrollBox::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 389 · prototype

```
void SScrollBox::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558223)

<a id="sym-1563731"></a>

## SScrollBox::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 390 · prototype

```
void SScrollBox::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558224)

<a id="sym-1563732"></a>

## SScrollBox::OnMouseWheel

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 391 · prototype

```
FReply SScrollBox::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558225)

<a id="sym-1563733"></a>

## SScrollBox::OnAnalogValueChanged

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 392 · prototype

```
FReply SScrollBox::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558226)

<a id="sym-1563734"></a>

## SScrollBox::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 393 · prototype

```
FCursorReply SScrollBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558228)

<a id="sym-1563735"></a>

## SScrollBox::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 394 · prototype

```
int32 SScrollBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558240)

<a id="sym-1563736"></a>

## SScrollBox::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 395 · prototype

```
FReply SScrollBox::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558229)

<a id="sym-1563737"></a>

## SScrollBox::OnMouseCaptureLost

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 396 · prototype

```
void SScrollBox::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558230)

<a id="sym-1563738"></a>

## SScrollBox::OnNavigation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 397 · prototype

```
FNavigationReply SScrollBox::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558231)

<a id="sym-1563739"></a>

## SScrollBox::OnFocusChanging

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 398 · prototype

```
void SScrollBox::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558238)

<a id="sym-1563740"></a>

## SScrollBox::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 399 · prototype

```
FReply SScrollBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558236)

<a id="sym-1563741"></a>

## SScrollBox::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 400 · prototype

```
void SScrollBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558237)

<a id="sym-1563742"></a>

## SScrollBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 401 · function

```
bool SScrollBox::SupportsKeyboardFocus() const
```

AST · строки 401–401

```
401 Возвращает bIsFocusable
```

<a id="sym-1563743"></a>

## SScrollBox::GetHitTestBoundingRect

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 402 · prototype

```
FSlateRect SScrollBox::GetHitTestBoundingRect() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558233)

<a id="sym-1563744"></a>

## SScrollBox::OnAddedMetadata

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 403 · prototype

```
void SScrollBox::OnAddedMetadata(const TSharedRef<ISlateMetaData> & AddedMetaData)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558234)

<a id="sym-1563745"></a>

## SScrollBox::OnRemovedMetadata

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 404 · prototype

```
void SScrollBox::OnRemovedMetadata(const TSharedRef<ISlateMetaData> & RemovedMetaData)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558235)

<a id="sym-1563746"></a>

## SScrollBox::OnNavigation_Default

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 408 · prototype

```
FNavigationReply SScrollBox::OnNavigation_Default(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558232)

<a id="sym-1563747"></a>

## SScrollBox::OnClippingChanged

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 411 · prototype

```
void SScrollBox::OnClippingChanged()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558175)

<a id="sym-1563748"></a>

## SScrollBox::HasNavigationMetaData

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 414 · function

```
bool SScrollBox::HasNavigationMetaData() const
```

AST · строки 414–417

```
416 Возвращает bNavigationDataExists
```

<a id="sym-1563749"></a>

## SScrollBox::ConstructScrollBar

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 421 · prototype

```
TSharedPtr<SScrollBar> SScrollBox::ConstructScrollBar()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558176)

Комментарий исходника

```
Builds a default Scrollbar
```

<a id="sym-1563750"></a>

## SScrollBox::ConstructVerticalLayout

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 424 · prototype

```
void SScrollBox::ConstructVerticalLayout()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558177)

Комментарий исходника

```
Constructs internal layout widgets for scrolling vertically using the existing ScrollPanel and ScrollBar.
```

<a id="sym-1563751"></a>

## SScrollBox::ConstructHorizontalLayout

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 427 · prototype

```
void SScrollBox::ConstructHorizontalLayout()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558178)

Комментарий исходника

```
Constructs internal layout widgets for scrolling horizontally using the existing ScrollPanel and ScrollBar.
```

<a id="sym-1563752"></a>

## SScrollBox::GetScrollComponentFromVector

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 430 · function

```
float SScrollBox::GetScrollComponentFromVector(FVector2f Vector) const
```

Возвращает результат float с аргументами Orientation == Orient_Vertical ? Vector.Y : Vector.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает float(Orientation == Orient_Vertical ? Vector.Y : Vector.X)
```

<a id="sym-1563753"></a>

## SScrollBox::SetScrollComponentOnVector

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 436 · function

```
void SScrollBox::SetScrollComponentOnVector(FVector2f & InVector,float Value) const
```

AST · строки 436–446

```
438 Если (Orientation == Orient_Vertical)
440   Записывает в InVector.Y значение Value
442 Иначе
444   Записывает в InVector.X значение Value
```

<a id="sym-1563754"></a>

## SScrollBox::ScrollBy

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 460 · prototype

```
bool SScrollBox::ScrollBy(const FGeometry & AllottedGeometry,float LocalScrollAmount,EAllowOverscroll Overscroll,bool InAnimateScroll)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558227)

Комментарий исходника

```
Scroll the view by ScrollAmount given its currently AllottedGeometry.

@param AllottedGeometry  The geometry allotted for this SScrollBox by the parent
@param LocalScrollAmount
@param Overscroll      
@param InAnimateScroll	Whether or not to animate the scroll
@return Whether or not the scroll was fully handled
```

<a id="sym-1563755"></a>

## SScrollBox::ScrollBar_OnUserScrolled

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 463 · prototype

```
void SScrollBox::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558241)

Комментарий исходника

```
Invoked when the user scroll via the scrollbar
```

<a id="sym-1563756"></a>

## SScrollBox::ScrollBar_OnScrollBarVisibilityChanged

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 465 · prototype

```
void SScrollBox::ScrollBar_OnScrollBarVisibilityChanged(EVisibility NewVisibility)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558242)

<a id="sym-1563757"></a>

## SScrollBox::GetStartShadowOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 468 · prototype

```
FSlateColor SScrollBox::GetStartShadowOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558243)

Комментарий исходника

```
Does the user need a hint that they can scroll to the start of the list?
```

<a id="sym-1563758"></a>

## SScrollBox::GetEndShadowOpacity

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 471 · prototype

```
FSlateColor SScrollBox::GetEndShadowOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558244)

Комментарий исходника

```
Does the user need a hint that they can scroll to the end of the list?
```

<a id="sym-1563759"></a>

## SScrollBox::UpdateInertialScroll

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 474 · prototype

```
EActiveTimerReturnType SScrollBox::UpdateInertialScroll(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558216)

Комментарий исходника

```
Active timer to update inertial scrolling as needed
```

<a id="sym-1563760"></a>

## SScrollBox::CanUseInertialScroll

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 477 · prototype

```
bool SScrollBox::CanUseInertialScroll(float ScrollAmount) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558245)

Комментарий исходника

```
Check whether the current state of the table warrants inertial scroll by the specified amount
```

<a id="sym-1563761"></a>

## SScrollBox::BeginInertialScrolling

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 479 · prototype

```
void SScrollBox::BeginInertialScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558253)

<a id="sym-1563762"></a>

## SScrollBox::InternalScrollDescendantIntoView

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 493 · prototype

```
bool SScrollBox::InternalScrollDescendantIntoView(const FGeometry & MyGeometry,const TSharedPtr<SWidget> & WidgetToFind,bool InAnimateScroll=true,EDescendantScrollDestination InDestination=EDescendantScrollDestination::IntoView,float Padding=0)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558199)

Комментарий исходника

```
Scrolls or begins scrolling a widget into view, only valid to call when we have layout geometry.
```

<a id="sym-1563763"></a>

## SScrollBox::GetKeyboardFocusableWidget

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 496 · prototype

```
TSharedPtr<SWidget> SScrollBox::GetKeyboardFocusableWidget(TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558239)

Комментарий исходника

```
returns widget that can receive keyboard focus or nullptr *
```

<a id="sym-1563764"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 641 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 641–641

```
641 Возвращает true
```

<a id="sym-1563765"></a>

## SScrollPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 649 · function

```
SScrollPanel::SLATE_BEGIN_ARGS(SScrollPanel)
```

AST · строки 649–656

```
650 Инициализирует — : _Orientation(EOrientation::Orient_Horizontal) , _BackPadScrolling(false) , _FrontPadScrolling(false) , _AllowContentToShrink(false)
655 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563766"></a>

## SScrollPanel::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 658 · function

```
SScrollPanel::SLATE_ARGUMENT(EOrientation,Orientation)
```

Границы Ctags · строки 658–668

```
667 Пустое тело функции.
```

<a id="sym-1563767"></a>

## SScrollPanel::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 670 · prototype

```
void SScrollPanel::Construct(const FArguments & InArgs,TArray<SScrollBox::FSlot::FSlotArguments> InSlots,TSharedRef<SScrollBox> InScrollBox)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558168)

<a id="sym-1563768"></a>

## SScrollPanel::GetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 674 · function

```
EOrientation SScrollPanel::GetOrientation()
```

AST · строки 674–677

```
676 Возвращает Orientation
```

<a id="sym-1563769"></a>

## SScrollPanel::SetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 679 · function

```
void SScrollPanel::SetOrientation(EOrientation InOrientation)
```

AST · строки 679–683

```
681 Записывает в Orientation значение InOrientation
682 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563770"></a>

## SScrollPanel::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 685 · prototype

```
void SScrollPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558169)

<a id="sym-1563771"></a>

## SScrollPanel::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 686 · prototype

```
int32 SScrollPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558170)

<a id="sym-1563772"></a>

## SScrollPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 688 · function

```
FChildren * SScrollPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 688–691

```
690 Возвращает &Children
```

<a id="sym-1563773"></a>

## SScrollPanel::GetArrangedSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 693 · function

```
const FVector2D & SScrollPanel::GetArrangedSize() const
```

Границы Ctags · строки 693–696

```
695 Возвращает ArrangedSize
```

<a id="sym-1563774"></a>

## SScrollPanel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SScrollBox.h, строка 703 · prototype

```
FVector2D SScrollPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558171)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563775"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SSeparator.h, строка 14 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-1563776"></a>

## SSeparator::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSeparator.h, строка 20 · function

```
SSeparator::SLATE_BEGIN_ARGS(SSeparator)
```

AST · строки 20–25

```
21 Инициализирует — : _SeparatorImage( FCoreStyle::Get().GetBrush("Separator") ) , _Orientation(Orient_Horizontal) , _Thickness(3.0f) , _ColorAndOpacity(FLinearColor::White)
25 Пустое тело функции.
```

<a id="sym-1563777"></a>

## SSeparator::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SSeparator.h, строка 27 · prototype

```
SSeparator::SLATE_ARGUMENT(const FSlateBrush *,SeparatorImage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1563778"></a>

## SSeparator::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SSeparator.h, строка 45 · prototype

```
FVector2D SSeparator::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558256)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563779"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 17 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1563780"></a>

## SSpacer::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 26 · function

```
SSpacer::SLATE_BEGIN_ARGS(SSpacer)
```

AST · строки 26–30

```
27 Инициализирует — : _Size(FVector2D::ZeroVector)
29 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563781"></a>

## SSpacer::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 32 · prototype

```
SSpacer::SLATE_ATTRIBUTE(FVector2D,Size)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1563782"></a>

## SSpacer::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 42 · prototype

```
void SSpacer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558259)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1563783"></a>

## SSpacer::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 45 · prototype

```
int32 SSpacer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558260)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1563784"></a>

## SSpacer::GetSize

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 48 · function

```
FVector2D SSpacer::GetSize() const
```

AST · строки 48–56

```
50 Если (bIsSpacerSizeBound)
52   Объявляет — SSpacer& MutableSelf = const_cast<SSpacer&>(*this);
53   Вызывает MutableSelf.SpacerSize.UpdateNow(MutableSelf)
55 Возвращает SpacerSize.Get()
```

<a id="sym-1563785"></a>

## SSpacer::SetSize

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 58 · function

```
void SSpacer::SetSize(TAttribute<FVector2D> InSpacerSize)
```

AST · строки 58–62

```
60 Записывает в bIsSpacerSizeBound значение InSpacerSize.IsBound()
61 Вызывает SpacerSize.Assign(*this, InSpacerSize)
```

<a id="sym-1563786"></a>

## SSpacer::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SSpacer.h, строка 66 · prototype

```
FVector2D SSpacer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558261)

Комментарий исходника

```
~ Begin SWidget overrides.
```

<a id="sym-1563787"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 45 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1563788"></a>

## SSplitter::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 65 · prototype

```
SSplitter::DECLARE_DELEGATE_OneParam(FOnSlotResized,float)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSlotResized,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563789"></a>

## SSplitter::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 70 · prototype

```
SSplitter::DECLARE_DELEGATE_RetVal_OneParam(FVector2D,FOnGetMaxSlotSize,int32)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector2D,FOnGetMaxSlotSize,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1563790"></a>

## SSplitter::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 76 · prototype

```
SSplitter::FSlot::FSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558263)

<a id="sym-1563791"></a>

## SSplitter::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 78 · prototype

```
SSplitter::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TWidgetSlotWithAttributeSupport<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1816)

<a id="sym-1563792"></a>

## SSplitter::FSlot::RegisterAttributes

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 92 · prototype

```
UE_API void SSplitter::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558265)

<a id="sym-1563793"></a>

## SSplitter::FSlot::SetSizeValue

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 95 · prototype

```
UE_API void SSplitter::FSlot::SetSizeValue(TAttribute<float> InValue)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558266)

Комментарий исходника

```
When the SizeRule is set to FractionOfParent, the size of the slot is the Value percentage of its parent size.
```

<a id="sym-1563794"></a>

## SSplitter::FSlot::GetSizeValue

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 96 · function

```
float SSplitter::FSlot::GetSizeValue() const
```

Возвращает результат SizeValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SizeValue.Get()
```

<a id="sym-1563795"></a>

## SSplitter::FSlot::SetResizable

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 105 · function

```
void SSplitter::FSlot::SetResizable(bool bInIsResizable)
```

Выполняет присваивание bIsResizable из bInIsResizable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в bIsResizable значение bInIsResizable
```

<a id="sym-1563796"></a>

## SSplitter::FSlot::IsResizable

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 109 · function

```
bool SSplitter::FSlot::IsResizable() const
```

Возвращает результат bIsResizable.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает bIsResizable.Get(false)
```

<a id="sym-1563797"></a>

## SSplitter::FSlot::SetMinSize

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 115 · prototype

```
UE_API void SSplitter::FSlot::SetMinSize(TAttribute<float> InMinSize)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558268)

Комментарий исходника

```
Minimum slot size when resizing.
```

<a id="sym-1563798"></a>

## SSplitter::FSlot::GetMinSize

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 116 · function

```
float SSplitter::FSlot::GetMinSize() const
```

Возвращает результат MinSizeValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает MinSizeValue.Get()
```

<a id="sym-1563799"></a>

## SSplitter::FSlot::OnSlotResized

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 125 · function

```
FOnSlotResized & SSplitter::FSlot::OnSlotResized()
```

Границы Ctags · строки 125–128

```
127 Возвращает OnSlotResized_Handler
```

<a id="sym-1563800"></a>

## SSplitter::FSlot::OnSlotResized

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 129 · function

```
const FOnSlotResized & SSplitter::FSlot::OnSlotResized() const
```

Границы Ctags · строки 129–132

```
131 Возвращает OnSlotResized_Handler
```

<a id="sym-1563801"></a>

## SSplitter::FSlot::SetSizingRule

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 135 · prototype

```
UE_API void SSplitter::FSlot::SetSizingRule(TAttribute<ESizeRule> InSizeRule)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558267)

Комментарий исходника

```
The size rule used by the slot.
```

<a id="sym-1563802"></a>

## SSplitter::FSlot::GetSizingRule

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 136 · function

```
ESizeRule SSplitter::FSlot::GetSizingRule() const
```

Возвращает результат SizingRule.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает SizingRule.Get()
```

<a id="sym-1563803"></a>

## SSplitter::FSlot::CanBeResized

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 143 · prototype

```
UE_API bool SSplitter::FSlot::CanBeResized() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558269)

Комментарий исходника

```
A slot can be resize if bIsResizable and the SizeRule is a FractionOfParent or the OnSlotResized delegate is set.
```

<a id="sym-1563804"></a>

## SSplitter::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 155 · prototype

```
FSlot::FSlotArguments SSplitter::Slot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558270)

Комментарий исходника

```
@return Add a new FSlot()
```

<a id="sym-1563805"></a>

## SSplitter::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 168 · prototype

```
FScopedWidgetSlotArguments SSplitter::AddSlot(int32 AtIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558271)

Комментарий исходника

```
Add a slot to the splitter at the specified index
Sample usage:
    SomeSplitter->AddSlot()
    [
      SNew(SSomeWidget)
    ];

@return the new slot.
```

<a id="sym-1563806"></a>

## SSplitter::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 170 · prototype

```
SSplitter::DECLARE_DELEGATE_OneParam(FOnHandleHovered,int32)
```

Явное объявление · строки 170–170

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHandleHovered,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563807"></a>

## SSplitter::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 172 · function

```
SSplitter::SLATE_BEGIN_ARGS(SSplitter)
```

AST · строки 172–181

```
173 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter") ) , _Orientation( Orient_Horizontal ) , _ResizeMode( ESplitterResizeMode::FixedPosition ) , _PhysicalSplitterHandleSize( 5.0f ) , _HitDetectionSplitterHandleSize( 5.0f ) , _MinimumSlotHeight( 20.0f ) , _OnSplitterFinishedResizing()
180 Пустое тело функции.
```

<a id="sym-1563808"></a>

## SSplitter::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 183 · prototype

```
SSplitter::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1563809"></a>

## SSplitter::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 215 · prototype

```
void SSplitter::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1563810"></a>

## SSplitter::SlotAt

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 226 · prototype

```
SSplitter::FSlot & SSplitter::SlotAt(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558272)

Комментарий исходника

```
Get the slot at the specified index

@param SlotIndex    Replace the child at this index.

@return Slot at the index specified by SlotIndex
```

<a id="sym-1563811"></a>

## SSplitter::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 233 · prototype

```
int32 SSplitter::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558273)

Комментарий исходника

```
Removes a slot from this splitter panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The index in the children array where the slot was removed and -1 if no slot was found matching the widget
```

<a id="sym-1563812"></a>

## SSplitter::RemoveAt

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 240 · prototype

```
void SSplitter::RemoveAt(int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558274)

Комментарий исходника

```
Remove the child at IndexToRemove

@param IndexToRemove     Remove the slot and child at this index.
```

<a id="sym-1563813"></a>

## SSplitter::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 243 · prototype

```
void SSplitter::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558275)

Комментарий исходника

```
Removes all children from the splitter.
```

<a id="sym-1563814"></a>

## SSplitter::NumSlots

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 246 · prototype

```
int32 SSplitter::NumSlots() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558276)

Комментарий исходника

```
@return the number of slots.
```

<a id="sym-1563815"></a>

## SSplitter::IsValidSlotIndex

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 249 · prototype

```
bool SSplitter::IsValidSlotIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558277)

Комментарий исходника

```
@return if it's a valid index slot index.
```

<a id="sym-1563816"></a>

## SSplitter::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 253 · prototype

```
void SSplitter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558281)

<a id="sym-1563817"></a>

## SSplitter::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 256 · prototype

```
int32 SSplitter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558282)

<a id="sym-1563818"></a>

## SSplitter::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 263 · prototype

```
FVector2D SSplitter::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558286)

Комментарий исходника

```
A Panel's desired size in the space required to arrange of its children on the screen while respecting all of
the children's desired sizes and any layout-related options specified by the user. See StackPanel for an example.
```

<a id="sym-1563819"></a>

## SSplitter::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 272 · prototype

```
FChildren * SSplitter::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558287)

Комментарий исходника

```
All widgets must provide a way to access their children in a layout-agnostic way.
Panels store their children in Slots, which creates a dilemma. Most panels
can store their children in a TPanelChildren<Slot>, where the Slot class
provides layout information about the child it stores. In that case
GetChildren should simply return the TPanelChildren<Slot>. See StackPanel for an example.
```

<a id="sym-1563820"></a>

## SSplitter::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 282 · prototype

```
FReply SSplitter::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558288)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563821"></a>

## SSplitter::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 292 · prototype

```
FReply SSplitter::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558289)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563822"></a>

## SSplitter::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 294 · prototype

```
FReply SSplitter::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558291)

<a id="sym-1563823"></a>

## SSplitter::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 296 · prototype

```
FReply SSplitter::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558290)

<a id="sym-1563824"></a>

## SSplitter::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 298 · prototype

```
void SSplitter::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558292)

<a id="sym-1563825"></a>

## SSplitter::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 305 · prototype

```
FCursorReply SSplitter::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558293)

Комментарий исходника

```
The system asks each widget under the mouse to provide a cursor. This event is bubbled.

@return FCursorReply::Unhandled() if the event is not handled; return FCursorReply::Cursor() otherwise.
```

<a id="sym-1563826"></a>

## SSplitter::SetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 312 · prototype

```
void SSplitter::SetOrientation(EOrientation NewOrientation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558294)

Комментарий исходника

```
Change the orientation of the splitter

@param NewOrientation  Should the splitter be horizontal or vertical
```

<a id="sym-1563827"></a>

## SSplitter::GetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 317 · prototype

```
EOrientation SSplitter::GetOrientation() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558295)

Комментарий исходника

```
@return the current orientation of the splitter.
```

<a id="sym-1563828"></a>

## SSplitter::ArrangeChildrenForLayout

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 320 · prototype

```
TArray<FLayoutGeometry> SSplitter::ArrangeChildrenForLayout(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558279)

<a id="sym-1563829"></a>

## SSplitter::FindResizeableSlotBeforeHandle

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 329 · prototype

```
int32 SSplitter::FindResizeableSlotBeforeHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558297)

Комментарий исходника

```
Given the index of the dragged handle and the children, find a child above/left_of of the dragged handle that can be resized.

@return INDEX_NONE if no such child can be found.
```

<a id="sym-1563830"></a>

## SSplitter::FindResizeableSlotAfterHandle

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 336 · prototype

```
int32 SSplitter::FindResizeableSlotAfterHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558298)

Комментарий исходника

```
Given the index of the dragged handle and the children, find a child below/right_of the dragged handle that can be resized

@return Children.Num() if no such child can be found.
```

<a id="sym-1563831"></a>

## SSplitter::FindAllResizeableSlotsAfterHandle

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 338 · prototype

```
void SSplitter::FindAllResizeableSlotsAfterHandle(int32 DraggedHandle,const TPanelChildren<FSlot> & Children,TArray<int32,FConcurrentLinearArrayAllocator> & OutSlotIndicies)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558299)

<a id="sym-1563832"></a>

## SSplitter::HandleResizingByMousePosition

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 348 · prototype

```
void SSplitter::HandleResizingByMousePosition(EOrientation Orientation,const float PhysicalSplitterHandleSize,const ESplitterResizeMode::Type ResizeMode,int32 DraggedHandle,const FVector2D & LocalMousePos,TPanelChildren<FSlot> & Children,const TArray<FLayoutGeometry> & ChildGeometries)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558303)

Комментарий исходника

```
Resizes the children based on user input. The template parameter Orientation corresponds to the splitter being horizontal or vertical.

@param DraggedHandle    The index of the handle that the user is dragging.
@param LocalMousePos    The position of the mouse in this widgets local space.
@param Children         A reference to this splitter's children array; we will modify the children's layout values.
@param ChildGeometries  The arranged children; we need their sizes and positions so that we can perform a resizing.
```

<a id="sym-1563833"></a>

## SSplitter::HandleResizingDelta

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 349 · prototype

```
void SSplitter::HandleResizingDelta(EOrientation Orientation,const float PhysicalSplitterHandleSize,const ESplitterResizeMode::Type ResizeMode,int32 DraggedHandle,float Delta,TPanelChildren<FSlot> & Children,const TArray<FLayoutGeometry> & ChildGeometries)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558300)

<a id="sym-1563834"></a>

## SSplitter::HandleResizingBySize

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 350 · prototype

```
void SSplitter::HandleResizingBySize(EOrientation Orientation,const float PhysicalSplitterHandleSize,const ESplitterResizeMode::Type ResizeMode,int32 DraggedHandle,const FVector2D & DesiredSize,TPanelChildren<FSlot> & Children,const TArray<FLayoutGeometry> & ChildGeometries)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558302)

<a id="sym-1563835"></a>

## SSplitter::ClampChild

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 357 · prototype

```
float SSplitter::ClampChild(const FSlot & ChildSlot,float ProposedSize) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558304)

Комментарий исходника

```
@param ProposedSize  A size that a child would like to be

@return A size that is clamped against the minimum size allowed for children.
```

<a id="sym-1563836"></a>

## SSplitter::GetHandleBeingResizedFromMousePosition

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 369 · prototype

```
int32 SSplitter::GetHandleBeingResizedFromMousePosition(float PhysicalSplitterHandleSize,float HitDetectionSplitterHandleSize,FVector2D LocalMousePos,const TArray<FLayoutGeometry> & ChildGeometries)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558305)

Комментарий исходника

```
Given a mouse position within the splitter, figure out which resize handle we are hovering (if any).


@param LocalMousePos  The mouse position within this splitter.
@param ChildGeometris The arranged children and their geometries; we need to test the mouse against them.

@return The index of the handle being hovered, or INDEX_NONE if we are not hovering a handle.
```

<a id="sym-1563837"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 400 · prototype

```
ENUM_CLASS_FLAGS(EResizingAxis)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1563838"></a>

## SSplitter2x2::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 414 · function

```
SSplitter2x2::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TSlotBase<FSlot>)
```

Передаёт управление PercentageAttribute.Set с аргументами  Value . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 414–426

```
425 Вызывает PercentageAttribute.Set( Value )
```

<a id="sym-1563839"></a>

## SSplitter2x2::FSlot::GetPercentage

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 428 · function

```
FVector2D SSplitter2x2::FSlot::GetPercentage() const
```

Возвращает результат PercentageAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает PercentageAttribute.Get()
```

<a id="sym-1563840"></a>

## SSplitter2x2::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 433 · prototype

```
SSplitter2x2::FSlot::FSlot(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558306)

<a id="sym-1563841"></a>

## SSplitter2x2::FSlot::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 435 · prototype

```
void SSplitter2x2::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArg)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558307)

<a id="sym-1563842"></a>

## SSplitter2x2::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 442 · function

```
SSplitter2x2::SLATE_BEGIN_ARGS(SSplitter2x2)
```

AST · строки 442–445

```
443 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter"))
444 Пустое тело функции.
```

<a id="sym-1563843"></a>

## SSplitter2x2::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 447 · prototype

```
SSplitter2x2::SLATE_STYLE_ARGUMENT(FSplitterStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Style used to draw this splitter
```

<a id="sym-1563844"></a>

## SSplitter2x2::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 456 · prototype

```
void SSplitter2x2::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558309)

<a id="sym-1563845"></a>

## SSplitter2x2::GetTopLeftContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 463 · prototype

```
TSharedRef<SWidget> SSplitter2x2::GetTopLeftContent()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558321)

Комментарий исходника

```
Returns the widget displayed in the splitter top left area

@return	Top left widget
```

<a id="sym-1563846"></a>

## SSplitter2x2::GetBottomLeftContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 470 · prototype

```
TSharedRef<SWidget> SSplitter2x2::GetBottomLeftContent()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558322)

Комментарий исходника

```
Returns the widget displayed in the splitter bottom left area

@return	Bottom left widget
```

<a id="sym-1563847"></a>

## SSplitter2x2::GetTopRightContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 477 · prototype

```
TSharedRef<SWidget> SSplitter2x2::GetTopRightContent()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558323)

Комментарий исходника

```
Returns the widget displayed in the splitter top right area

@return	Top right widget
```

<a id="sym-1563848"></a>

## SSplitter2x2::GetBottomRightContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 484 · prototype

```
TSharedRef<SWidget> SSplitter2x2::GetBottomRightContent()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558324)

Комментарий исходника

```
Returns the widget displayed in the splitter bottom right area

@return	Bottom right widget
```

<a id="sym-1563849"></a>

## SSplitter2x2::SetTopLeftContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 491 · prototype

```
void SSplitter2x2::SetTopLeftContent(TSharedRef<SWidget> TopLeftContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558325)

Комментарий исходника

```
Sets the widget to be displayed in the splitter top left area

@param	TopLeftContent	The top left widget
```

<a id="sym-1563850"></a>

## SSplitter2x2::SetBottomLeftContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 498 · prototype

```
void SSplitter2x2::SetBottomLeftContent(TSharedRef<SWidget> BottomLeftContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558326)

Комментарий исходника

```
Sets the widget to be displayed in the splitter bottom left area

@param	BottomLeftContent	The bottom left widget
```

<a id="sym-1563851"></a>

## SSplitter2x2::SetTopRightContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 505 · prototype

```
void SSplitter2x2::SetTopRightContent(TSharedRef<SWidget> TopRightContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558327)

Комментарий исходника

```
Sets the widget to be displayed in the splitter top right area

@param	TopRightContent	The top right widget
```

<a id="sym-1563852"></a>

## SSplitter2x2::SetBottomRightContent

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 512 · prototype

```
void SSplitter2x2::SetBottomRightContent(TSharedRef<SWidget> BottomRightContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558328)

Комментарий исходника

```
Sets the widget to be displayed in the splitter bottom right area

@param	BottomRightContent	The bottom right widget
```

<a id="sym-1563853"></a>

## SSplitter2x2::GetSplitterPercentages

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 515 · prototype

```
void SSplitter2x2::GetSplitterPercentages(TArray<FVector2D> & OutPercentages) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558329)

Комментарий исходника

```
Returns an array of size percentages for the children in this order: TopLeft, BottomLeft, TopRight, BottomRight
```

<a id="sym-1563854"></a>

## SSplitter2x2::SetSplitterPercentages

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 518 · prototype

```
void SSplitter2x2::SetSplitterPercentages(TArrayView<FVector2D> InPercentages)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558330)

Комментарий исходника

```
Sets the size percentages for the children in this order: TopLeft, BottomLeft, TopRight, BottomRight
```

<a id="sym-1563855"></a>

## SSplitter2x2::ArrangeChildrenForLayout

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 523 · prototype

```
TArray<FLayoutGeometry> SSplitter2x2::ArrangeChildrenForLayout(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558310)

<a id="sym-1563856"></a>

## SSplitter2x2::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 525 · prototype

```
void SSplitter2x2::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558311)

<a id="sym-1563857"></a>

## SSplitter2x2::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 527 · prototype

```
int32 SSplitter2x2::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558312)

<a id="sym-1563858"></a>

## SSplitter2x2::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 533 · prototype

```
FVector2D SSplitter2x2::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558313)

Комментарий исходника

```
A Panel's desired size in the space required to arrange of its children on the screen while respecting all of
the children's desired sizes and any layout-related options specified by the user. See StackPanel for an example.
```

<a id="sym-1563859"></a>

## SSplitter2x2::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 542 · prototype

```
FChildren * SSplitter2x2::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558314)

Комментарий исходника

```
All widgets must provide a way to access their children in a layout-agnostic way.
Panels store their children in Slots, which creates a dilemma. Most panels
can store their children in a TPanelChildren<Slot>, where the Slot class
provides layout information about the child it stores. In that case
GetChildren should simply return the TPanelChildren<Slot>. See StackPanel for an example.
```

<a id="sym-1563860"></a>

## SSplitter2x2::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 552 · prototype

```
FReply SSplitter2x2::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558315)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563861"></a>

## SSplitter2x2::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 562 · prototype

```
FReply SSplitter2x2::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558316)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563862"></a>

## SSplitter2x2::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 572 · prototype

```
FReply SSplitter2x2::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558317)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse moved within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1563863"></a>

## SSplitter2x2::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 577 · prototype

```
FCursorReply SSplitter2x2::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558318)

Комментарий исходника

```
@return The cursor that should be visible
```

<a id="sym-1563864"></a>

## SSplitter2x2::CalculateResizingAxis

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 585 · prototype

```
EResizingAxis SSplitter2x2::CalculateResizingAxis(const FGeometry & MyGeometry,const FVector2D & LocalMousePos) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558320)

Комментарий исходника

```
Calculates the axis being resized

@param MyGeometry	The geometry of this widget
@param LocalMousePos	The local space current mouse position
```

<a id="sym-1563865"></a>

## SSplitter2x2::ResizeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SSplitter.h, строка 593 · prototype

```
void SSplitter2x2::ResizeChildren(const FGeometry & MyGeometry,const TArray<FLayoutGeometry> & ArrangedChildren,const FVector2D & LocalMousePos)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558319)

Комментарий исходника

```
Resizes all children based on a user moving the splitter handles

@param ArrangedChildren	The current geometry of all arranged children before the user moved the splitter
@param LocalMousePos		The current mouse position
```

<a id="sym-1563866"></a>

## SUniformGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 24 · function

```
SUniformGridPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TSlotBase<FSlot>,TAlignmentWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 24–33

```
32 Пустое тело функции.
```

<a id="sym-1563867"></a>

## SUniformGridPanel::FSlot::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 35 · function

```
void SUniformGridPanel::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 35–39

```
37 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
38 Вызывает TAlignmentWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1563868"></a>

## SUniformGridPanel::FSlot::SetColumn

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 41 · function

```
void SUniformGridPanel::FSlot::SetColumn(int32 InColumn)
```

AST · строки 41–48

```
43 Если (InColumn != Column)
45   Записывает в Column значение InColumn
46   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563869"></a>

## SUniformGridPanel::FSlot::GetColumn

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 50 · function

```
int32 SUniformGridPanel::FSlot::GetColumn() const
```

AST · строки 50–53

```
52 Возвращает Column
```

<a id="sym-1563870"></a>

## SUniformGridPanel::FSlot::GetRow

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 55 · function

```
int32 SUniformGridPanel::FSlot::GetRow() const
```

AST · строки 55–58

```
57 Возвращает Row
```

<a id="sym-1563871"></a>

## SUniformGridPanel::FSlot::SetRow

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 60 · function

```
void SUniformGridPanel::FSlot::SetRow(int32 InRow)
```

AST · строки 60–67

```
62 Если (InRow != Row)
64   Записывает в Row значение InRow
65   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563872"></a>

## SUniformGridPanel::SUniformGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 74 · prototype

```
SUniformGridPanel::SUniformGridPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558332)

<a id="sym-1563873"></a>

## SUniformGridPanel::~SUniformGridPanel

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 75 · prototype

```
SUniformGridPanel::~SUniformGridPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558333)

<a id="sym-1563874"></a>

## SUniformGridPanel::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 80 · prototype

```
FSlot::FSlotArguments SUniformGridPanel::Slot(int32 Column,int32 Row)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558334)

Комментарий исходника

```
Used by declarative syntax to create a Slot in the specified Column, Row.
```

<a id="sym-1563875"></a>

## SUniformGridPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 82 · function

```
SUniformGridPanel::SLATE_BEGIN_ARGS(SUniformGridPanel)
```

AST · строки 82–88

```
83 Инициализирует — : _SlotPadding( FMargin(0.0f) ) , _MinDesiredSlotWidth( 0.0f ) , _MinDesiredSlotHeight( 0.0f )
87 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563876"></a>

## SUniformGridPanel::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 91 · prototype

```
SUniformGridPanel::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

Комментарий исходника

```
Slot type supported by this panel
```

<a id="sym-1563877"></a>

## SUniformGridPanel::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 107 · prototype

```
void SUniformGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558336)

Комментарий исходника

```
~ Begin SPanel Interface
```

<a id="sym-1563878"></a>

## SUniformGridPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 108 · prototype

```
FChildren * SUniformGridPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558338)

<a id="sym-1563879"></a>

## SUniformGridPanel::SetSlotPadding

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 112 · prototype

```
void SUniformGridPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558339)

Комментарий исходника

```
See SlotPadding attribute
```

<a id="sym-1563880"></a>

## SUniformGridPanel::SetMinDesiredSlotWidth

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 115 · prototype

```
void SUniformGridPanel::SetMinDesiredSlotWidth(TAttribute<float> InMinDesiredSlotWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558340)

Комментарий исходника

```
See MinDesiredSlotWidth attribute
```

<a id="sym-1563881"></a>

## SUniformGridPanel::SetMinDesiredSlotHeight

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 118 · prototype

```
void SUniformGridPanel::SetMinDesiredSlotHeight(TAttribute<float> InMinDesiredSlotHeight)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558341)

Комментарий исходника

```
See MinDesiredSlotHeight attribute
```

<a id="sym-1563882"></a>

## SUniformGridPanel::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 126 · prototype

```
FScopedWidgetSlotArguments SUniformGridPanel::AddSlot(int32 Column,int32 Row)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558342)

Комментарий исходника

```
Dynamically add a new slot to the UI at specified Column and Row.

@return A reference to the newly-added slot
```

<a id="sym-1563883"></a>

## SUniformGridPanel::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 134 · prototype

```
bool SUniformGridPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558343)

Комментарий исходника

```
Removes a slot from this panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The true if the slot was removed and false if no slot was found matching the widget
```

<a id="sym-1563884"></a>

## SUniformGridPanel::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 137 · prototype

```
void SUniformGridPanel::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558344)

Комментарий исходника

```
Removes all slots from the panel
```

<a id="sym-1563885"></a>

## SUniformGridPanel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SUniformGridPanel.h, строка 141 · prototype

```
FVector2D SUniformGridPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558337)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563886"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1563887"></a>

## SUniformWrapPanel::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 32 · function

```
SUniformWrapPanel::FSlot::FSlot()
```

AST · строки 32–35

```
33 Инициализирует — : TWidgetSlotWithAttributeSupport<FSlot>() , TAlignmentWidgetSlotMixin<FSlot>(HAlign_Fill, VAlign_Fill)
35 Пустое тело функции.
```

<a id="sym-1563888"></a>

## SUniformWrapPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 37 · function

```
SUniformWrapPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TWidgetSlotWithAttributeSupport<FSlot>,TAlignmentWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 37–44

```
42 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
43 Вызывает TAlignmentWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1563889"></a>

## SUniformWrapPanel::FSlot::RegisterAttributes

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 45 · function

```
void SUniformWrapPanel::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Передаёт управление TWidgetSlotWithAttributeSupport::RegisterAttributes с аргументами AttributeInitializer. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TWidgetSlotWithAttributeSupport::RegisterAttributes(AttributeInitializer)
```

<a id="sym-1563890"></a>

## SUniformWrapPanel::SUniformWrapPanel

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 51 · prototype

```
SUniformWrapPanel::SUniformWrapPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558346)

<a id="sym-1563891"></a>

## SUniformWrapPanel::~SUniformWrapPanel

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 52 · prototype

```
SUniformWrapPanel::~SUniformWrapPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558347)

<a id="sym-1563892"></a>

## SUniformWrapPanel::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 57 · function

```
FSlot::FSlotArguments SUniformWrapPanel::Slot()
```

AST · строки 57–60

```
59 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1563893"></a>

## SUniformWrapPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 62 · function

```
SUniformWrapPanel::SLATE_BEGIN_ARGS(SUniformWrapPanel)
```

AST · строки 62–73

```
63 Инициализирует — : _SlotPadding( FMargin(0.0f) ) , _NumColumnsOverride( 0 ) , _MinDesiredSlotWidth( 0.0f ) , _MinDesiredSlotHeight( 0.0f ) , _MaxDesiredSlotWidth( FLT_MAX ) , _MaxDesiredSlotHeight( FLT_MAX ) , _EvenRowDistribution(false) , _HAlign(EHorizontalAlignment::HAlign_Left)
72 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563894"></a>

## SUniformWrapPanel::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 76 · prototype

```
SUniformWrapPanel::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

Комментарий исходника

```
Slot type supported by this panel
```

<a id="sym-1563895"></a>

## SUniformWrapPanel::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 107 · prototype

```
void SUniformWrapPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558349)

Комментарий исходника

```
~ Begin SPanel Interface
```

<a id="sym-1563896"></a>

## SUniformWrapPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 108 · prototype

```
FChildren * SUniformWrapPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558352)

<a id="sym-1563897"></a>

## SUniformWrapPanel::SetSlotPadding

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 112 · prototype

```
void SUniformWrapPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558353)

Комментарий исходника

```
See SlotPadding attribute
```

<a id="sym-1563898"></a>

## SUniformWrapPanel::SetMinDesiredSlotWidth

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 115 · prototype

```
void SUniformWrapPanel::SetMinDesiredSlotWidth(TAttribute<float> InMinDesiredSlotWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558354)

Комментарий исходника

```
See MinDesiredSlotWidth attribute
```

<a id="sym-1563899"></a>

## SUniformWrapPanel::SetMinDesiredSlotHeight

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 118 · prototype

```
void SUniformWrapPanel::SetMinDesiredSlotHeight(TAttribute<float> InMinDesiredSlotHeight)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558355)

Комментарий исходника

```
See MinDesiredSlotHeight attribute
```

<a id="sym-1563900"></a>

## SUniformWrapPanel::SetNumColumnsOverride

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 121 · prototype

```
void SUniformWrapPanel::SetNumColumnsOverride(TAttribute<int32> InNumColumnsOverride)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558357)

Комментарий исходника

```
See NumColumnsOverride attribute
```

<a id="sym-1563901"></a>

## SUniformWrapPanel::SetMaxDesiredSlotWidth

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 124 · prototype

```
void SUniformWrapPanel::SetMaxDesiredSlotWidth(TAttribute<float> InMaxDesiredSlotWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558356)

Комментарий исходника

```
See MinDesiredSlotWidth attribute
```

<a id="sym-1563902"></a>

## SUniformWrapPanel::SetMaxDesiredSlotHeight

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 127 · prototype

```
void SUniformWrapPanel::SetMaxDesiredSlotHeight(TAttribute<float> InMaxDesiredSlotHeight)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558358)

Комментарий исходника

```
See MinDesiredSlotHeight attribute
```

<a id="sym-1563903"></a>

## SUniformWrapPanel::SetHorizontalAlignment

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 130 · prototype

```
void SUniformWrapPanel::SetHorizontalAlignment(TAttribute<EHorizontalAlignment> InHAlignment)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558359)

Комментарий исходника

```
See HAlign attribute
```

<a id="sym-1563904"></a>

## SUniformWrapPanel::GetHorizontalAlignment

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 131 · function

```
EHorizontalAlignment SUniformWrapPanel::GetHorizontalAlignment()
```

Возвращает результат HAlign.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает HAlign.Get()
```

<a id="sym-1563905"></a>

## SUniformWrapPanel::SetEvenRowDistribution

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 134 · prototype

```
void SUniformWrapPanel::SetEvenRowDistribution(TAttribute<bool> InEvenRowDistribution)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558360)

Комментарий исходника

```
See EvenRowDistribution attribute
```

<a id="sym-1563906"></a>

## SUniformWrapPanel::GetEvenRowDistribution

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 135 · function

```
bool SUniformWrapPanel::GetEvenRowDistribution()
```

Возвращает результат EvenRowDistribution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает EvenRowDistribution.Get()
```

<a id="sym-1563907"></a>

## SUniformWrapPanel::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 138 · prototype

```
FScopedWidgetSlotArguments SUniformWrapPanel::AddSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558361)

<a id="sym-1563908"></a>

## SUniformWrapPanel::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 146 · prototype

```
bool SUniformWrapPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558362)

Комментарий исходника

```
Removes a slot from this panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The true if the slot was removed and false if no slot was found matching the widget
```

<a id="sym-1563909"></a>

## SUniformWrapPanel::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 149 · prototype

```
void SUniformWrapPanel::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558363)

Комментарий исходника

```
Removes all slots from the panel
```

<a id="sym-1563910"></a>

## SUniformWrapPanel::NumSlots

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 152 · function

```
int32 SUniformWrapPanel::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает Children.Num()
```

<a id="sym-1563911"></a>

## SUniformWrapPanel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 156 · prototype

```
FVector2D SUniformWrapPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558351)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1563912"></a>

## SUniformWrapPanel::ComputeUniformCellSize

Source/Runtime/Slate/Public/Widgets/Layout/SUniformWrapPanel.h, строка 159 · prototype

```
FVector2D SUniformWrapPanel::ComputeUniformCellSize() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558350)

<a id="sym-1563913"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1563914"></a>

## SWidgetSwitcher::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 35 · function

```
SWidgetSwitcher::SLATE_BEGIN_ARGS(SWidgetSwitcher)
```

AST · строки 35–39

```
36 Инициализирует — : _WidgetIndex(0)
38 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563915"></a>

## SWidgetSwitcher::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 41 · prototype

```
SWidgetSwitcher::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1563916"></a>

## SWidgetSwitcher::~SWidgetSwitcher

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 49 · prototype

```
SWidgetSwitcher::~SWidgetSwitcher()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558367)

<a id="sym-1563917"></a>

## SWidgetSwitcher::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 59 · prototype

```
FScopedWidgetSlotArguments SWidgetSwitcher::AddSlot(int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558370)

Комментарий исходника

```
Adds a slot to the widget switcher at the specified location.

@param SlotIndex The index at which to insert the slot, or INDEX_NONE to append.
```

<a id="sym-1563918"></a>

## SWidgetSwitcher::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 64 · prototype

```
void SWidgetSwitcher::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558373)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-1563919"></a>

## SWidgetSwitcher::GetActiveWidget

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 71 · prototype

```
TSharedPtr<SWidget> SWidgetSwitcher::GetActiveWidget() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558374)

Комментарий исходника

```
Gets the active widget.

@return Active widget.
```

<a id="sym-1563920"></a>

## SWidgetSwitcher::GetActiveWidgetIndex

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 78 · function

```
int32 SWidgetSwitcher::GetActiveWidgetIndex() const
```

Возвращает результат WidgetIndex.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает WidgetIndex.Get()
```

<a id="sym-1563921"></a>

## SWidgetSwitcher::GetNumWidgets

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 88 · function

```
int32 SWidgetSwitcher::GetNumWidgets() const
```

Возвращает результат AllChildren.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает AllChildren.Num()
```

<a id="sym-1563922"></a>

## SWidgetSwitcher::GetWidget

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 99 · prototype

```
TSharedPtr<SWidget> SWidgetSwitcher::GetWidget(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558375)

Комментарий исходника

```
Gets the widget in the specified slot.

@param SlotIndex The slot index of the widget to get.
@return The widget, or nullptr if the slot does not exist.
```

<a id="sym-1563923"></a>

## SWidgetSwitcher::GetWidgetIndex

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 107 · prototype

```
int32 SWidgetSwitcher::GetWidgetIndex(TSharedRef<SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558376)

Комментарий исходника

```
Gets the slot index of the specified widget.

@param Widget The widget to get the index for.
@return The slot index, or INDEX_NONE if the widget does not exist.
```

<a id="sym-1563924"></a>

## SWidgetSwitcher::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 114 · prototype

```
int32 SWidgetSwitcher::RemoveSlot(TSharedRef<SWidget> WidgetToRemove)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558377)

Комментарий исходника

```
Removes a slot with the corresponding widget in it.  Returns the index where the widget was found, otherwise -1.

@param Widget The widget to find and remove.
```

<a id="sym-1563925"></a>

## SWidgetSwitcher::SetActiveWidget

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 121 · function

```
void SWidgetSwitcher::SetActiveWidget(TSharedRef<SWidget> Widget)
```

AST · строки 121–124

```
123 Вызывает SetActiveWidgetIndex(GetWidgetIndex(Widget))
```

<a id="sym-1563926"></a>

## SWidgetSwitcher::SetActiveWidgetIndex

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 131 · prototype

```
void SWidgetSwitcher::SetActiveWidgetIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558378)

Комментарий исходника

```
Activates the widget at the specified index.

@param Index The slot index.
```

<a id="sym-1563927"></a>

## SWidgetSwitcher::ValidatePathToChild

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 133 · prototype

```
bool SWidgetSwitcher::ValidatePathToChild(SWidget * InChild)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558379)

<a id="sym-1563928"></a>

## SWidgetSwitcher::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 142 · prototype

```
FSlot::FSlotArguments SWidgetSwitcher::Slot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558368)

Комментарий исходника

```
Creates a new widget slot.

@return A new slot.
```

<a id="sym-1563929"></a>

## SWidgetSwitcher::CustomPrepass

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 145 · prototype

```
bool SWidgetSwitcher::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558369)

<a id="sym-1563930"></a>

## SWidgetSwitcher::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 146 · prototype

```
void SWidgetSwitcher::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558380)

<a id="sym-1563931"></a>

## SWidgetSwitcher::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 147 · prototype

```
FVector2D SWidgetSwitcher::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558381)

<a id="sym-1563932"></a>

## SWidgetSwitcher::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 148 · prototype

```
FChildren * SWidgetSwitcher::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558382)

<a id="sym-1563933"></a>

## SWidgetSwitcher::OnSlotAdded

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 149 · function

```
void SWidgetSwitcher::OnSlotAdded(int32 AddedIndex)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1563934"></a>

## SWidgetSwitcher::OnSlotRemoved

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 150 · function

```
void SWidgetSwitcher::OnSlotRemoved(int32 RemovedIndex,TSharedRef<SWidget> RemovedWidget,bool bWasActiveSlot)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1563935"></a>

## SWidgetSwitcher::GetActiveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 151 · prototype

```
const FSlot * SWidgetSwitcher::GetActiveSlot() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1563936"></a>

## SWidgetSwitcher::GetTypedChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 153 · function

```
TPanelChildren<FSlot> & SWidgetSwitcher::GetTypedChildren()
```

Границы Ctags · строки 153–153

```
153 Возвращает AllChildren
```

<a id="sym-1563937"></a>

## SWidgetSwitcher::SetActiveWidgetIndexInternal

Source/Runtime/Slate/Public/Widgets/Layout/SWidgetSwitcher.h, строка 156 · prototype

```
void SWidgetSwitcher::SetActiveWidgetIndexInternal()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558384)

<a id="sym-1563938"></a>

## SWindowTitleBarArea::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 30 · function

```
SWindowTitleBarArea::SLATE_BEGIN_ARGS(SWindowTitleBarArea)
```

AST · строки 30–35

```
31 Инициализирует — : _HAlign( HAlign_Fill ) , _VAlign( VAlign_Fill ) , _Padding( 0.0f ) , _Content()
35 Пустое тело функции.
```

<a id="sym-1563939"></a>

## SWindowTitleBarArea::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 38 · prototype

```
SWindowTitleBarArea::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Horizontal alignment of content in the area allotted to the SWindowTitleBarArea by its parent
```

<a id="sym-1563940"></a>

## SWindowTitleBarArea::~SWindowTitleBarArea

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 55 · prototype

```
SWindowTitleBarArea::~SWindowTitleBarArea()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558386)

<a id="sym-1563941"></a>

## SWindowTitleBarArea::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 57 · prototype

```
void SWindowTitleBarArea::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558387)

<a id="sym-1563942"></a>

## SWindowTitleBarArea::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 59 · prototype

```
FVector2D SWindowTitleBarArea::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558392)

<a id="sym-1563943"></a>

## SWindowTitleBarArea::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 60 · prototype

```
void SWindowTitleBarArea::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558393)

<a id="sym-1563944"></a>

## SWindowTitleBarArea::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 61 · prototype

```
FChildren * SWindowTitleBarArea::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558394)

<a id="sym-1563945"></a>

## SWindowTitleBarArea::OnPaint

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 62 · prototype

```
int32 SWindowTitleBarArea::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558395)

<a id="sym-1563946"></a>

## SWindowTitleBarArea::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 64 · prototype

```
FReply SWindowTitleBarArea::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558396)

<a id="sym-1563947"></a>

## SWindowTitleBarArea::GetWindowZoneOverride

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 66 · prototype

```
EWindowZone::Type SWindowTitleBarArea::GetWindowZoneOverride() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558397)

<a id="sym-1563948"></a>

## SWindowTitleBarArea::SetContent

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 69 · prototype

```
void SWindowTitleBarArea::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558388)

Комментарий исходника

```
See the Content slot.
```

<a id="sym-1563949"></a>

## SWindowTitleBarArea::SetHAlign

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 72 · prototype

```
void SWindowTitleBarArea::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558389)

Комментарий исходника

```
See HAlign argument
```

<a id="sym-1563950"></a>

## SWindowTitleBarArea::SetVAlign

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 75 · prototype

```
void SWindowTitleBarArea::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558390)

Комментарий исходника

```
See VAlign argument
```

<a id="sym-1563951"></a>

## SWindowTitleBarArea::SetPadding

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 78 · prototype

```
void SWindowTitleBarArea::SetPadding(TAttribute<FMargin> InPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558391)

Комментарий исходника

```
See Padding attribute
```

<a id="sym-1563952"></a>

## SWindowTitleBarArea::SetGameWindow

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 80 · function

```
void SWindowTitleBarArea::SetGameWindow(TSharedPtr<SWindow> Window)
```

Выполняет присваивание GameWindow из Window. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в GameWindow значение Window
```

<a id="sym-1563953"></a>

## SWindowTitleBarArea::SetRequestToggleFullscreenCallback

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 85 · function

```
void SWindowTitleBarArea::SetRequestToggleFullscreenCallback(FSimpleDelegate InRequestToggleFullscreen)
```

Выполняет присваивание RequestToggleFullscreen из InRequestToggleFullscreen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в RequestToggleFullscreen значение InRequestToggleFullscreen
```

<a id="sym-1563954"></a>

## SWindowTitleBarArea::SetOnCloseButtonClickedDelegate

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 90 · function

```
void SWindowTitleBarArea::SetOnCloseButtonClickedDelegate(FSimpleDelegate InOnCloseCuttonClicked)
```

Выполняет присваивание OnCloseButtonClicked из InOnCloseCuttonClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в OnCloseButtonClicked значение InOnCloseCuttonClicked
```

<a id="sym-1563955"></a>

## SWindowTitleBarArea::SetIsCloseButtonActive

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 95 · function

```
void SWindowTitleBarArea::SetIsCloseButtonActive(bool bIsAcive)
```

Выполняет присваивание bIsCloseButtonActive из bIsAcive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bIsCloseButtonActive значение bIsAcive
```

<a id="sym-1563956"></a>

## SWindowTitleBarArea::SetWindowButtonsVisibility

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 100 · function

```
void SWindowTitleBarArea::SetWindowButtonsVisibility(bool bIsVisible)
```

Передаёт управление WindowButtonsBox->SetVisibility с аргументами bIsVisible && PLATFORM_DESKTOP ? EVisibility::Visible : EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает WindowButtonsBox->SetVisibility(bIsVisible && PLATFORM_DESKTOP ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-1563957"></a>

## SWindowTitleBarArea::SetCustomStyleForWindowButtons

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 105 · function

```
void SWindowTitleBarArea::SetCustomStyleForWindowButtons(const FButtonStyle & InMinimizeButtonStyle,const FButtonStyle & InMaximizeButtonStyle,const FButtonStyle & InRestoreButtonStyle,const FButtonStyle & InCloseButtonStyle)
```

AST · строки 105–111

```
107 Записывает в MinimizeButtonStyle значение InMinimizeButtonStyle
108 Записывает в MaximizeButtonStyle значение InMaximizeButtonStyle
109 Записывает в RestoreButtonStyle значение InRestoreButtonStyle
110 Записывает в CloseButtonStyle значение InCloseButtonStyle
```

<a id="sym-1563958"></a>

## SWindowTitleBarArea::MinimizeButton_OnClicked

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 134 · prototype

```
FReply SWindowTitleBarArea::MinimizeButton_OnClicked()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558398)

<a id="sym-1563959"></a>

## SWindowTitleBarArea::MaximizeRestoreButton_OnClicked

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 135 · prototype

```
FReply SWindowTitleBarArea::MaximizeRestoreButton_OnClicked()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558399)

<a id="sym-1563960"></a>

## SWindowTitleBarArea::CloseButton_OnClicked

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 136 · prototype

```
FReply SWindowTitleBarArea::CloseButton_OnClicked()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558400)

<a id="sym-1563961"></a>

## SWindowTitleBarArea::GetMinimizeImage

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 138 · prototype

```
const FSlateBrush * SWindowTitleBarArea::GetMinimizeImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558401)

<a id="sym-1563962"></a>

## SWindowTitleBarArea::GetMaximizeRestoreImage

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 139 · prototype

```
const FSlateBrush * SWindowTitleBarArea::GetMaximizeRestoreImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558402)

<a id="sym-1563963"></a>

## SWindowTitleBarArea::GetCloseImage

Source/Runtime/Slate/Public/Widgets/Layout/SWindowTitleBarArea.h, строка 140 · prototype

```
const FSlateBrush * SWindowTitleBarArea::GetCloseImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558403)

<a id="sym-1563964"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1563965"></a>

## SWrapBox::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 65 · function

```
SWrapBox::FSlot::FSlot()
```

AST · строки 65–71

```
66 Инициализирует — : TBasicLayoutWidgetSlot<FSlot>(HAlign_Fill, VAlign_Fill) , SlotFillLineWhenSizeLessThan() , bSlotFillEmptySpace(false) , bSlotForceNewLine(false)
70 Пустое тело функции.
```

<a id="sym-1563966"></a>

## SWrapBox::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 73 · function

```
SWrapBox::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TBasicLayoutWidgetSlot<FSlot>)
```

Границы Ctags · строки 73–88

```
81 Вызывает TBasicLayoutWidgetSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
82 Если (InArgs._FillLineWhenSizeLessThan.IsSet())
84   Записывает в SlotFillLineWhenSizeLessThan значение InArgs._FillLineWhenSizeLessThan
86 Записывает в bSlotFillEmptySpace значение InArgs._FillEmptySpace.Get(bSlotFillEmptySpace)
87 Записывает в bSlotForceNewLine значение InArgs._ForceNewLine.Get(bSlotForceNewLine)
```

<a id="sym-1563967"></a>

## SWrapBox::FSlot::SetFillLineWhenSizeLessThan

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 91 · function

```
void SWrapBox::FSlot::SetFillLineWhenSizeLessThan(TOptional<float> InFillLineWhenSizeLessThan)
```

AST · строки 91–98

```
93 Если (SlotFillLineWhenSizeLessThan != InFillLineWhenSizeLessThan)
95   Записывает в SlotFillLineWhenSizeLessThan значение InFillLineWhenSizeLessThan
96   Вызывает FSlotBase::Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563968"></a>

## SWrapBox::FSlot::GetFillLineWhenSizeLessThan

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 100 · function

```
TOptional<float> SWrapBox::FSlot::GetFillLineWhenSizeLessThan() const
```

AST · строки 100–103

```
102 Возвращает SlotFillLineWhenSizeLessThan
```

<a id="sym-1563969"></a>

## SWrapBox::FSlot::SetFillEmptySpace

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 106 · function

```
void SWrapBox::FSlot::SetFillEmptySpace(bool bInFillEmptySpace)
```

AST · строки 106–113

```
108 Если (bSlotFillEmptySpace != bInFillEmptySpace)
110   Записывает в bSlotFillEmptySpace значение bInFillEmptySpace
111   Вызывает FSlotBase::Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563970"></a>

## SWrapBox::FSlot::GetFillEmptySpace

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 115 · function

```
bool SWrapBox::FSlot::GetFillEmptySpace() const
```

AST · строки 115–118

```
117 Возвращает bSlotFillEmptySpace
```

<a id="sym-1563971"></a>

## SWrapBox::FSlot::SetForceNewLine

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 120 · function

```
void SWrapBox::FSlot::SetForceNewLine(bool bInForceNewLine)
```

AST · строки 120–127

```
122 Если (bSlotForceNewLine != bInForceNewLine)
124   Записывает в bSlotForceNewLine значение bInForceNewLine
125   Вызывает FSlotBase::Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1563972"></a>

## SWrapBox::FSlot::GetForceNewLine

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 129 · function

```
bool SWrapBox::FSlot::GetForceNewLine() const
```

AST · строки 129–132

```
131 Возвращает bSlotForceNewLine
```

<a id="sym-1563973"></a>

## SWrapBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 141 · function

```
SWrapBox::SLATE_BEGIN_ARGS(SWrapBox)
```

AST · строки 141–149

```
142 Инициализирует — : _PreferredSize(100.f) , _HAlign(HAlign_Left) , _InnerSlotPadding(FVector2D::ZeroVector) , _UseAllottedSize(false) , _Orientation(EOrientation::Orient_Horizontal)
148 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1563974"></a>

## SWrapBox::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 152 · prototype

```
SWrapBox::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

Комментарий исходника

```
The slot supported by this panel
```

<a id="sym-1563975"></a>

## SWrapBox::SWrapBox

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 170 · prototype

```
SLATE_END_ARGS () SWrapBox::SWrapBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-1563976"></a>

## SWrapBox::~SWrapBox

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 171 · prototype

```
SWrapBox::~SWrapBox()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558406)

<a id="sym-1563977"></a>

## SWrapBox::Slot

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 173 · function

```
FSlot::FSlotArguments SWrapBox::Slot()
```

AST · строки 173–176

```
175 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1563978"></a>

## SWrapBox::AddSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 179 · prototype

```
FScopedWidgetSlotArguments SWrapBox::AddSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558407)

<a id="sym-1563979"></a>

## SWrapBox::RemoveSlot

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 186 · prototype

```
int32 SWrapBox::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558408)

Комментарий исходника

```
Removes a slot from this box panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The index in the children array where the slot was removed and -1 if no slot was found matching the widget
```

<a id="sym-1563980"></a>

## SWrapBox::Construct

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 188 · prototype

```
void SWrapBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558409)

<a id="sym-1563981"></a>

## SWrapBox::Tick

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 190 · prototype

```
void SWrapBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558410)

<a id="sym-1563982"></a>

## SWrapBox::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 192 · prototype

```
void SWrapBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558421)

<a id="sym-1563983"></a>

## SWrapBox::ClearChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 194 · prototype

```
void SWrapBox::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558423)

<a id="sym-1563984"></a>

## SWrapBox::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 196 · prototype

```
FVector2D SWrapBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558424)

<a id="sym-1563985"></a>

## SWrapBox::GetChildren

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 198 · prototype

```
FChildren * SWrapBox::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558426)

<a id="sym-1563986"></a>

## SWrapBox::SetInnerSlotPadding

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 201 · prototype

```
void SWrapBox::SetInnerSlotPadding(FVector2D InInnerSlotPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558427)

Комментарий исходника

```
See InnerSlotPadding Attribute
```

<a id="sym-1563987"></a>

## SWrapBox::SetWrapSize

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 204 · prototype

```
void SWrapBox::SetWrapSize(TAttribute<float> InWrapSize)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558428)

Комментарий исходника

```
Set the size at which the wrap panel should wrap its content.
```

<a id="sym-1563988"></a>

## SWrapBox::SetUseAllottedSize

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 207 · prototype

```
void SWrapBox::SetUseAllottedSize(bool bInUseAllottedSize)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558429)

Комментарий исходника

```
When true, use the WrapSize property to determine where to wrap to the next line.
```

<a id="sym-1563989"></a>

## SWrapBox::SetOrientation

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 210 · prototype

```
void SWrapBox::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558430)

Комментарий исходника

```
Set the Orientation to determine if the wrap box needs to arrange the slots left-to-right or top-to-bottom
```

<a id="sym-1563990"></a>

## SWrapBox::SetHorizontalAlignment

Source/Runtime/Slate/Public/Widgets/Layout/SWrapBox.h, строка 213 · prototype

```
void SWrapBox::SetHorizontalAlignment(TAttribute<EHorizontalAlignment> InHAlignment)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558431)

Комментарий исходника

```
How to distribute the elements among any extra space in a given row
```

<a id="sym-1563991"></a>

## SBreadcrumbTrailBase::ScrollToStart

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 27 · prototype

```
void SBreadcrumbTrailBase::ScrollToStart()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558432)

<a id="sym-1563992"></a>

## SBreadcrumbTrailBase::ScrollToEnd

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 28 · prototype

```
void SBreadcrumbTrailBase::ScrollToEnd()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558433)

<a id="sym-1563993"></a>

## SBreadcrumbTrail::FCrumbItem::FCrumbItem

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 52 · function

```
SBreadcrumbTrail::FCrumbItem::FCrumbItem(int32 InCrumbID,TSharedRef<SButton> InButton,TSharedRef<SMenuAnchor> InDelimiter,TSharedRef<SVerticalBox> InButtonBox,TSharedRef<SVerticalBox> InDelimiterBox,ItemType InCrumbData)
```

AST · строки 52–59

```
53 Инициализирует — : CrumbID(InCrumbID) , Button(InButton) , Delimiter(InDelimiter) , ButtonBox(InButtonBox) , DelimiterBox(InDelimiterBox) , CrumbData(InCrumbData)
59 Пустое тело функции.
```

<a id="sym-1563994"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 64 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_OneParam(FOnCrumbPushed,const ItemType &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCrumbPushed,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563995"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 67 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_OneParam(FOnCrumbPopped,const ItemType &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCrumbPopped,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563996"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 70 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_OneParam(FOnCrumbClicked,const ItemType &)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCrumbClicked,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1563997"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 73 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_OneParam(bool,FHasCrumbMenuContent,const ItemType &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FHasCrumbMenuContent,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1563998"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 76 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FGetCrumbMenuContent,const ItemType &)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetCrumbMenuContent,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1563999"></a>

## SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 79 · prototype

```
SBreadcrumbTrail::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FGetCrumbButtonContent,const ItemType &,const FTextBlockStyle * InTextStyle)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetCrumbButtonContent,const ItemType &,const FTextBlockStyle * InTextStyle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1564000"></a>

## SBreadcrumbTrail::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 81 · function

```
SBreadcrumbTrail::SLATE_BEGIN_ARGS(SBreadcrumbTrail)
```

AST · строки 81–90

```
82 Инициализирует — : _ButtonStyle( &FCoreStyle::Get().GetWidgetStyle< FButtonStyle >( "BreadcrumbButton" ) ) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText") ) , _ButtonContentPadding(FMargin(4.0, 2.0)) , _DelimiterImage( FCoreStyle::Get().GetBrush("BreadcrumbTrail.Delimiter") ) , _ShowLeadingDelimiter(false) , _PersistentBreadcrumbs(false) , _HasCrumbMenuContent() , _GetCrumbMenuContent()
90 Пустое тело функции.
```

