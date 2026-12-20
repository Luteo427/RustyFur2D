# Записи 1562001–1563000

[По модулям](README.md) · [Предыдущий том](symbols-1562.md) · [Следующий том](symbols-1564.md)

<a id="sym-1562001"></a>

## FSlateUserNavigationData::operator =

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 52 · prototype

```
FSlateUserNavigationData & FSlateUserNavigationData::operator =(const FSlateUserNavigationData &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1562002"></a>

## FSlateUserNavigationData::FSlateUserNavigationData

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 54 · prototype

```
FSlateUserNavigationData::FSlateUserNavigationData(FSlateUser & InSlateUser)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556899)

<a id="sym-1562003"></a>

## FSlateUserNavigationData::CanPaint

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 57 · prototype

```
bool FSlateUserNavigationData::CanPaint() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556898)

<a id="sym-1562004"></a>

## FSlateNavigationDebugger::Get

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 69 · prototype

```
FSlateNavigationDebugger & FSlateNavigationDebugger::Get()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556897)

<a id="sym-1562005"></a>

## FSlateNavigationDebugger::Paint

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 71 · prototype

```
int32 FSlateNavigationDebugger::Paint(FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556910)

<a id="sym-1562006"></a>

## FSlateNavigationDebugger::FSlateNavigationDebugger

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 74 · prototype

```
FSlateNavigationDebugger::FSlateNavigationDebugger()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1562007"></a>

## FSlateNavigationDebugger::FSlateNavigationDebugger

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 75 · prototype

```
FSlateNavigationDebugger::FSlateNavigationDebugger(const FSlateNavigationDebugger &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1562008"></a>

## FSlateNavigationDebugger::operator =

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 76 · prototype

```
FSlateNavigationDebugger & FSlateNavigationDebugger::operator =(const FSlateNavigationDebugger &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1562009"></a>

## FSlateNavigationDebugger::PaintForUser

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 79 · prototype

```
int32 FSlateNavigationDebugger::PaintForUser(FSlateUser & InSlateUser,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556909)

<a id="sym-1562010"></a>

## FSlateNavigationDebugger::PaintCandidateWidgets

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 81 · prototype

```
int32 FSlateNavigationDebugger::PaintCandidateWidgets(const FSlateUserNavigationData & InNavigationData,const TArray<FHittestGrid::FDebuggingFindNextFocusableWidgetArgs> & InCandidateWidgets,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556907)

<a id="sym-1562011"></a>

## FSlateNavigationDebugger::PaintFocusTargetArrowsAndLines

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 82 · prototype

```
int32 FSlateNavigationDebugger::PaintFocusTargetArrowsAndLines(const TPair<EUINavigation,TSharedRef<SWidget>> & FocusedToDestination,const FSlateUserNavigationData & InNavigationData,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556908)

<a id="sym-1562012"></a>

## FSlateNavigationDebugger::PaintGeometryOutline

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 83 · prototype

```
void FSlateNavigationDebugger::PaintGeometryOutline(const FGeometry & InGeometry,const FLinearColor & InColor,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556905)

<a id="sym-1562013"></a>

## FSlateNavigationDebugger::PaintDashedLine

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 84 · prototype

```
void FSlateNavigationDebugger::PaintDashedLine(const FSlateUserNavigationData & InNavigationData,TArray<FVector2f> && PointsToConnect,const FLinearColor & InColor,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556906)

<a id="sym-1562014"></a>

## FSlateNavigationDebugger::PaintOnScreenWidgetArrow

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 87 · prototype

```
FGeometry FSlateNavigationDebugger::PaintOnScreenWidgetArrow(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,const FGeometry & InWidgetGeometry,const FNavigationDebuggingStyle::EArrowType InArrowType,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556903)

Комментарий исходника

```
Returns Arrow Geometry
```

<a id="sym-1562015"></a>

## FSlateNavigationDebugger::PaintOffScreenWidgetArrow

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 90 · prototype

```
FGeometry FSlateNavigationDebugger::PaintOffScreenWidgetArrow(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,TSharedRef<const SWidget> InWidget,const FNavigationDebuggingStyle::EArrowType InArrowType,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556904)

Комментарий исходника

```
Returns Arrow Geometry
```

<a id="sym-1562016"></a>

## FSlateNavigationDebugger::SimulateNavigationDirection

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 93 · prototype

```
TMap<EUINavigation,TSharedRef<SWidget>> FSlateNavigationDebugger::SimulateNavigationDirection(const FSlateUserNavigationData & InNavigationData,const int32 SlateUserIndex) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556902)

<a id="sym-1562017"></a>

## FSlateNavigationDebugger::SetListenToHitTestGrid

Source/Runtime/Slate/Public/Navigation/SlateNavigationDebugger.h, строка 94 · prototype

```
void FSlateNavigationDebugger::SetListenToHitTestGrid(const bool bBind,TArray<FHittestGrid::FDebuggingFindNextFocusableWidgetArgs> & InContainer,FDelegateHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556900)

<a id="sym-1562018"></a>

## FSlateMaterialBrush::FSlateMaterialBrush

Source/Runtime/Slate/Public/SlateMaterialBrush.h, строка 26 · function

```
FSlateMaterialBrush::FSlateMaterialBrush(class UMaterialInterface & InMaterial,const UE::Slate::FDeprecateVector2DParameter & InImageSize)
```

AST · строки 26–30

```
27 Инициализирует — : FSlateBrush( ESlateBrushDrawType::Image, NAME_None, FMargin(0), ESlateBrushTileType::NoTile, ESlateBrushImageType::FullColor, InImageSize, FLinearColor::White, &InMaterial )
29 Записывает в ResourceName значение FName( *InMaterial.GetFullName() )
```

<a id="sym-1562019"></a>

## FSlateMaterialBrush::FSlateMaterialBrush

Source/Runtime/Slate/Public/SlateMaterialBrush.h, строка 37 · function

```
FSlateMaterialBrush::FSlateMaterialBrush(const UE::Slate::FDeprecateVector2DParameter & InImageSize)
```

AST · строки 37–39

```
38 Инициализирует — : FSlateBrush(ESlateBrushDrawType::Image, FName("None"), FMargin(0), ESlateBrushTileType::NoTile, ESlateBrushImageType::FullColor, InImageSize, FLinearColor::White)
39 Пустое тело функции.
```

<a id="sym-1562020"></a>

## FSlateMaterialBrush::SetMaterial

Source/Runtime/Slate/Public/SlateMaterialBrush.h, строка 42 · function

```
void FSlateMaterialBrush::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 42–46

```
44 Вызывает SetResourceObject(InMaterial)
45 Записывает в ResourceName значение InMaterial != nullptr ? FName(*InMaterial->GetFullName()) : NAME_None
```

<a id="sym-1562021"></a>

## FSlateAccessibleButton::FSlateAccessibleButton

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 16 · function

```
FSlateAccessibleButton::FSlateAccessibleButton(TWeakPtr<SWidget> InWidget)
```

AST · строки 16–16

```
16 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Button)
16 Пустое тело функции.
```

<a id="sym-1562022"></a>

## FSlateAccessibleButton::~FSlateAccessibleButton

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 17 · prototype

```
FSlateAccessibleButton::~FSlateAccessibleButton()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1562023"></a>

## FSlateAccessibleButton::AsActivatable

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 19 · function

```
IAccessibleActivatable * FSlateAccessibleButton::AsActivatable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 19–19

```
19 Возвращает this
```

<a id="sym-1562024"></a>

## FSlateAccessibleButton::Activate

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 22 · prototype

```
void FSlateAccessibleButton::Activate()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556976)

Комментарий исходника

```
IAccessibleActivatable
```

<a id="sym-1562025"></a>

## FSlateAccessibleCheckBox::FSlateAccessibleCheckBox

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 34 · function

```
FSlateAccessibleCheckBox::FSlateAccessibleCheckBox(TWeakPtr<SWidget> InWidget)
```

AST · строки 34–34

```
34 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::CheckBox)
34 Пустое тело функции.
```

<a id="sym-1562026"></a>

## FSlateAccessibleCheckBox::~FSlateAccessibleCheckBox

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 35 · prototype

```
FSlateAccessibleCheckBox::~FSlateAccessibleCheckBox()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1562027"></a>

## FSlateAccessibleCheckBox::AsActivatable

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 37 · function

```
IAccessibleActivatable * FSlateAccessibleCheckBox::AsActivatable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 37–37

```
37 Возвращает this
```

<a id="sym-1562028"></a>

## FSlateAccessibleCheckBox::AsProperty

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 38 · function

```
IAccessibleProperty * FSlateAccessibleCheckBox::AsProperty()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 38–38

```
38 Возвращает this
```

<a id="sym-1562029"></a>

## FSlateAccessibleCheckBox::Activate

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 41 · prototype

```
void FSlateAccessibleCheckBox::Activate()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556977)

Комментарий исходника

```
IAccessibleActivatable
```

<a id="sym-1562030"></a>

## FSlateAccessibleCheckBox::IsCheckable

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 42 · prototype

```
bool FSlateAccessibleCheckBox::IsCheckable() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556978)

<a id="sym-1562031"></a>

## FSlateAccessibleCheckBox::GetCheckedState

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 43 · prototype

```
bool FSlateAccessibleCheckBox::GetCheckedState() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556979)

<a id="sym-1562032"></a>

## FSlateAccessibleCheckBox::GetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 47 · prototype

```
FString FSlateAccessibleCheckBox::GetValue() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556980)

Комментарий исходника

```
IAccessibleProperty
```

<a id="sym-1562033"></a>

## FSlateAccessibleCheckBox::GetValueAsVariant

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 48 · prototype

```
FVariant FSlateAccessibleCheckBox::GetValueAsVariant() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556981)

<a id="sym-1562034"></a>

## FSlateAccessibleEditableText::FSlateAccessibleEditableText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 60 · function

```
FSlateAccessibleEditableText::FSlateAccessibleEditableText(TWeakPtr<SWidget> InWidget)
```

AST · строки 60–60

```
60 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::TextEdit)
60 Пустое тело функции.
```

<a id="sym-1562035"></a>

## FSlateAccessibleEditableText::AsText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 63 · function

```
IAccessibleText * FSlateAccessibleEditableText::AsText()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 63–63

```
63 Возвращает this
```

<a id="sym-1562036"></a>

## FSlateAccessibleEditableText::AsProperty

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 64 · function

```
IAccessibleProperty * FSlateAccessibleEditableText::AsProperty()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 64–64

```
64 Возвращает this
```

<a id="sym-1562037"></a>

## FSlateAccessibleEditableText::GetText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 68 · prototype

```
const FString & FSlateAccessibleEditableText::GetText() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556982)

Комментарий исходника

```
IAccessibleText
```

<a id="sym-1562038"></a>

## FSlateAccessibleEditableText::IsReadOnly

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 72 · prototype

```
bool FSlateAccessibleEditableText::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556984)

Комментарий исходника

```
IAccessibleProperty
```

<a id="sym-1562039"></a>

## FSlateAccessibleEditableText::IsPassword

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 73 · prototype

```
bool FSlateAccessibleEditableText::IsPassword() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556983)

<a id="sym-1562040"></a>

## FSlateAccessibleEditableText::GetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 74 · prototype

```
FString FSlateAccessibleEditableText::GetValue() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556985)

<a id="sym-1562041"></a>

## FSlateAccessibleEditableText::GetValueAsVariant

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 75 · prototype

```
FVariant FSlateAccessibleEditableText::GetValueAsVariant() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556986)

<a id="sym-1562042"></a>

## FSlateAccessibleEditableText::SetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 76 · prototype

```
void FSlateAccessibleEditableText::SetValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556987)

<a id="sym-1562043"></a>

## FSlateAccessibleEditableTextBox::FSlateAccessibleEditableTextBox

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 88 · function

```
FSlateAccessibleEditableTextBox::FSlateAccessibleEditableTextBox(TWeakPtr<SWidget> InWidget)
```

AST · строки 88–88

```
88 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::TextEdit)
88 Пустое тело функции.
```

<a id="sym-1562044"></a>

## FSlateAccessibleEditableTextBox::AsText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 91 · function

```
IAccessibleText * FSlateAccessibleEditableTextBox::AsText()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 91–91

```
91 Возвращает this
```

<a id="sym-1562045"></a>

## FSlateAccessibleEditableTextBox::AsProperty

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 92 · function

```
IAccessibleProperty * FSlateAccessibleEditableTextBox::AsProperty()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 92–92

```
92 Возвращает this
```

<a id="sym-1562046"></a>

## FSlateAccessibleEditableTextBox::GetText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 96 · prototype

```
const FString & FSlateAccessibleEditableTextBox::GetText() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556988)

Комментарий исходника

```
IAccessibleText
```

<a id="sym-1562047"></a>

## FSlateAccessibleEditableTextBox::IsReadOnly

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 100 · prototype

```
bool FSlateAccessibleEditableTextBox::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556990)

Комментарий исходника

```
IAccessibleProperty
```

<a id="sym-1562048"></a>

## FSlateAccessibleEditableTextBox::IsPassword

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 101 · prototype

```
bool FSlateAccessibleEditableTextBox::IsPassword() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556989)

<a id="sym-1562049"></a>

## FSlateAccessibleEditableTextBox::GetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 102 · prototype

```
FString FSlateAccessibleEditableTextBox::GetValue() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556991)

<a id="sym-1562050"></a>

## FSlateAccessibleEditableTextBox::GetValueAsVariant

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 103 · prototype

```
FVariant FSlateAccessibleEditableTextBox::GetValueAsVariant() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556992)

<a id="sym-1562051"></a>

## FSlateAccessibleEditableTextBox::SetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 104 · prototype

```
void FSlateAccessibleEditableTextBox::SetValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556993)

<a id="sym-1562052"></a>

## FSlateAccessibleHyperlink::FSlateAccessibleHyperlink

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 114 · function

```
FSlateAccessibleHyperlink::FSlateAccessibleHyperlink(TWeakPtr<SWidget> InWidget)
```

AST · строки 114–114

```
114 Инициализирует — : FSlateAccessibleButton(InWidget)
114 Записывает в WidgetType значение EAccessibleWidgetType::Hyperlink
```

<a id="sym-1562053"></a>

## FSlateAccessibleLayout::FSlateAccessibleLayout

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 125 · function

```
FSlateAccessibleLayout::FSlateAccessibleLayout(TWeakPtr<SWidget> InWidget)
```

AST · строки 125–125

```
125 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Layout)
125 Пустое тело функции.
```

<a id="sym-1562054"></a>

## FSlateAccessibleSlider::FSlateAccessibleSlider

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 135 · function

```
FSlateAccessibleSlider::FSlateAccessibleSlider(TWeakPtr<SWidget> InWidget)
```

AST · строки 135–135

```
135 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Slider)
135 Пустое тело функции.
```

<a id="sym-1562055"></a>

## FSlateAccessibleSlider::AsProperty

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 138 · function

```
IAccessibleProperty * FSlateAccessibleSlider::AsProperty()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 138–138

```
138 Возвращает this
```

<a id="sym-1562056"></a>

## FSlateAccessibleSlider::IsReadOnly

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 142 · prototype

```
bool FSlateAccessibleSlider::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556994)

Комментарий исходника

```
IAccessibleProperty
```

<a id="sym-1562057"></a>

## FSlateAccessibleSlider::GetStepSize

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 143 · prototype

```
float FSlateAccessibleSlider::GetStepSize() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556995)

<a id="sym-1562058"></a>

## FSlateAccessibleSlider::GetMaximum

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 144 · prototype

```
float FSlateAccessibleSlider::GetMaximum() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556996)

<a id="sym-1562059"></a>

## FSlateAccessibleSlider::GetMinimum

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 145 · prototype

```
float FSlateAccessibleSlider::GetMinimum() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556997)

<a id="sym-1562060"></a>

## FSlateAccessibleSlider::GetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 146 · prototype

```
FString FSlateAccessibleSlider::GetValue() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556998)

<a id="sym-1562061"></a>

## FSlateAccessibleSlider::GetValueAsVariant

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 147 · prototype

```
FVariant FSlateAccessibleSlider::GetValueAsVariant() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556999)

<a id="sym-1562062"></a>

## FSlateAccessibleSlider::SetValue

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 148 · prototype

```
void FSlateAccessibleSlider::SetValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1557.md#sym-1557000)

<a id="sym-1562063"></a>

## FSlateAccessibleTextBlock::FSlateAccessibleTextBlock

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 159 · function

```
FSlateAccessibleTextBlock::FSlateAccessibleTextBlock(TWeakPtr<SWidget> InWidget)
```

AST · строки 159–159

```
159 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::Text)
159 Пустое тело функции.
```

<a id="sym-1562064"></a>

## FSlateAccessibleTextBlock::GetText

Source/Runtime/Slate/Public/Widgets/Accessibility/SlateAccessibleWidgets.h, строка 166 · prototype

```
const FString & FSlateAccessibleTextBlock::GetText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557001)

Комментарий исходника

```
IAccessibleText
```

<a id="sym-1562065"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 31 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1562066"></a>

## SColorBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 40 · function

```
SColorBlock::SLATE_BEGIN_ARGS(SColorBlock)
```

AST · строки 40–50

```
41 Инициализирует — : _Color(FLinearColor::White) , _AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) , _CornerRadius(0.0f) , _ColorIsHSV(false) , _ShowBackgroundForAlpha(false) , _UseSRGB(true) , _AlphaDisplayMode(EColorBlockAlphaDisplayMode::Combined) , _Size(FVector2D(16, 16)) , _OnMouseButtonDown()
50 Пустое тело функции.
```

<a id="sym-1562067"></a>

## SColorBlock::SColorBlock

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 82 · prototype

```
SColorBlock::SColorBlock()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557003)

<a id="sym-1562068"></a>

## SColorBlock::~SColorBlock

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 83 · prototype

```
SColorBlock::~SColorBlock()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557004)

<a id="sym-1562069"></a>

## SColorBlock::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 90 · prototype

```
void SColorBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557005)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562070"></a>

## SColorBlock::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 94 · prototype

```
int32 SColorBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557006)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1562071"></a>

## SColorBlock::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 95 · prototype

```
FReply SColorBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557007)

<a id="sym-1562072"></a>

## SColorBlock::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 96 · prototype

```
FVector2D SColorBlock::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557008)

<a id="sym-1562073"></a>

## SColorBlock::MakeSection

Source/Runtime/Slate/Public/Widgets/Colors/SColorBlock.h, строка 98 · prototype

```
void SColorBlock::MakeSection(TArray<FSlateGradientStop> & OutGradientStops,FVector2D StartPt,FVector2D EndPt,FLinearColor Color,const FWidgetStyle & InWidgetStyle,bool bIgnoreAlpha) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557009)

<a id="sym-1562074"></a>

## SColorGradingWheel::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 22 · prototype

```
SColorGradingWheel::DECLARE_DELEGATE_OneParam(FOnColorGradingWheelMouseCapture,const FLinearColor &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingWheelMouseCapture,const FLinearColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562075"></a>

## SColorGradingWheel::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 23 · prototype

```
SColorGradingWheel::DECLARE_DELEGATE_OneParam(FOnColorGradingWheelValueChanged,const FLinearColor &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingWheelValueChanged,const FLinearColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562076"></a>

## SColorGradingWheel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 25 · function

```
SColorGradingWheel::SLATE_BEGIN_ARGS(SColorGradingWheel)
```

AST · строки 25–32

```
26 Инициализирует — : _SelectedColor() , _DesiredWheelSize() , _ExponentDisplacement() , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged()
32 Пустое тело функции.
```

<a id="sym-1562077"></a>

## SColorGradingWheel::SColorGradingWheel

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 53 · prototype

```
SColorGradingWheel::SColorGradingWheel()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557011)

<a id="sym-1562078"></a>

## SColorGradingWheel::~SColorGradingWheel

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 54 · prototype

```
SColorGradingWheel::~SColorGradingWheel()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557012)

<a id="sym-1562079"></a>

## SColorGradingWheel::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 61 · prototype

```
void SColorGradingWheel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557013)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
```

<a id="sym-1562080"></a>

## SColorGradingWheel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 67 · prototype

```
FVector2D SColorGradingWheel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557017)

<a id="sym-1562081"></a>

## SColorGradingWheel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 68 · prototype

```
FReply SColorGradingWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557018)

<a id="sym-1562082"></a>

## SColorGradingWheel::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 69 · prototype

```
FReply SColorGradingWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557019)

<a id="sym-1562083"></a>

## SColorGradingWheel::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 70 · prototype

```
FReply SColorGradingWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557020)

<a id="sym-1562084"></a>

## SColorGradingWheel::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 71 · prototype

```
FReply SColorGradingWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557021)

<a id="sym-1562085"></a>

## SColorGradingWheel::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 72 · prototype

```
int32 SColorGradingWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557022)

<a id="sym-1562086"></a>

## SColorGradingWheel::CalcRelativePositionFromCenter

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 81 · prototype

```
UE::Slate::FDeprecateVector2DResult SColorGradingWheel::CalcRelativePositionFromCenter() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557023)

Комментарий исходника

```
Calculates the position of the color selection indicator.

@return The position relative to the widget.
```

<a id="sym-1562087"></a>

## SColorGradingWheel::ProcessMouseAction

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 88 · prototype

```
bool SColorGradingWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557024)

Комментарий исходника

```
Performs actions according to mouse click / move

@return	True if the mouse action occurred within the color wheel radius
```

<a id="sym-1562088"></a>

## SColorGradingWheel::SetSelectedColorAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 91 · prototype

```
void SColorGradingWheel::SetSelectedColorAttribute(TAttribute<FLinearColor> InSelectedColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557014)

<a id="sym-1562089"></a>

## SColorGradingWheel::SetDesiredWheelSizeAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 94 · prototype

```
void SColorGradingWheel::SetDesiredWheelSizeAttribute(TAttribute<int32> InDesiredWheelSize)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557015)

<a id="sym-1562090"></a>

## SColorGradingWheel::SetExponentDisplacementAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 97 · prototype

```
void SColorGradingWheel::SetExponentDisplacementAttribute(TAttribute<float> InExponentDisplacement)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557016)

<a id="sym-1562091"></a>

## SColorGradingWheel::GetSelectedColorAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 100 · function

```
TSlateAttributeRef<FLinearColor> SColorGradingWheel::GetSelectedColorAttribute() const
```

AST · строки 100–100

```
100 Возвращает TSlateAttributeRef<FLinearColor>(SharedThis(this), SelectedColorAttribute)
```

<a id="sym-1562092"></a>

## SColorGradingWheel::GetDesiredWheelSizeAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 103 · function

```
TSlateAttributeRef<int32> SColorGradingWheel::GetDesiredWheelSizeAttribute() const
```

AST · строки 103–103

```
103 Возвращает TSlateAttributeRef<int32>(SharedThis(this), DesiredWheelSizeAttribute)
```

<a id="sym-1562093"></a>

## SColorGradingWheel::GetExponentDisplacementAttribute

Source/Runtime/Slate/Public/Widgets/Colors/SColorGradingWheel.h, строка 106 · function

```
TSlateAttributeRef<float> SColorGradingWheel::GetExponentDisplacementAttribute() const
```

AST · строки 106–106

```
106 Возвращает TSlateAttributeRef<float>(SharedThis(this), ExponentDisplacementAttribute)
```

<a id="sym-1562094"></a>

## SColorSpectrum::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 24 · function

```
SColorSpectrum::SLATE_BEGIN_ARGS(SColorSpectrum)
```

AST · строки 24–32

```
25 Инициализирует — : _SelectedColor() , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged() , _CtrlMultiplier(0.1f) , _PreventThrottling(false) , _ProcessMouseMoveImmediate(false)
32 Пустое тело функции.
```

<a id="sym-1562095"></a>

## SColorSpectrum::SColorSpectrum

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 58 · prototype

```
SColorSpectrum::SColorSpectrum()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557025)

<a id="sym-1562096"></a>

## SColorSpectrum::~SColorSpectrum

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 59 · prototype

```
SColorSpectrum::~SColorSpectrum()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557026)

<a id="sym-1562097"></a>

## SColorSpectrum::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 66 · prototype

```
void SColorSpectrum::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557027)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
```

<a id="sym-1562098"></a>

## SColorSpectrum::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 72 · prototype

```
FVector2D SColorSpectrum::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557028)

<a id="sym-1562099"></a>

## SColorSpectrum::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 73 · prototype

```
FReply SColorSpectrum::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557029)

<a id="sym-1562100"></a>

## SColorSpectrum::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 74 · prototype

```
FReply SColorSpectrum::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557030)

<a id="sym-1562101"></a>

## SColorSpectrum::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 75 · prototype

```
FReply SColorSpectrum::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557031)

<a id="sym-1562102"></a>

## SColorSpectrum::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 76 · prototype

```
FReply SColorSpectrum::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557032)

<a id="sym-1562103"></a>

## SColorSpectrum::OnFinishedPointerInput

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 77 · prototype

```
void SColorSpectrum::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557033)

<a id="sym-1562104"></a>

## SColorSpectrum::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 78 · prototype

```
int32 SColorSpectrum::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557034)

<a id="sym-1562105"></a>

## SColorSpectrum::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 79 · prototype

```
FCursorReply SColorSpectrum::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557037)

<a id="sym-1562106"></a>

## SColorSpectrum::CalcRelativeSelectedPosition

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 88 · prototype

```
FVector2D SColorSpectrum::CalcRelativeSelectedPosition() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557035)

Комментарий исходника

```
Calculates the position of the color selection indicator.

@return The position relative to the widget.
```

<a id="sym-1562107"></a>

## SColorSpectrum::ProcessMouseAction

Source/Runtime/Slate/Public/Widgets/Colors/SColorSpectrum.h, строка 93 · prototype

```
void SColorSpectrum::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557036)

Комментарий исходника

```
Performs actions according to mouse click / move
```

<a id="sym-1562108"></a>

## SColorWheel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 25 · function

```
SColorWheel::SLATE_BEGIN_ARGS(SColorWheel)
```

AST · строки 25–34

```
26 Инициализирует — : _SelectedColor() , _ColorWheelBrush(FCoreStyle::Get().GetBrush("ColorWheel.HueValueCircle")) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged() , _CtrlMultiplier(0.1f) , _PreventThrottling(false) , _ProcessMouseMoveImmediate(false)
34 Пустое тело функции.
```

<a id="sym-1562109"></a>

## SColorWheel::SColorWheel

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 63 · prototype

```
SColorWheel::SColorWheel()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557038)

<a id="sym-1562110"></a>

## SColorWheel::~SColorWheel

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 64 · prototype

```
SColorWheel::~SColorWheel()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557039)

<a id="sym-1562111"></a>

## SColorWheel::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 71 · prototype

```
void SColorWheel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557040)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
```

<a id="sym-1562112"></a>

## SColorWheel::ShowSelector

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 78 · function

```
void SColorWheel::ShowSelector(bool bShow=true)
```

Выполняет присваивание bShouldDrawSelector из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в bShouldDrawSelector значение bShow
```

<a id="sym-1562113"></a>

## SColorWheel::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 84 · prototype

```
FVector2D SColorWheel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557041)

<a id="sym-1562114"></a>

## SColorWheel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 85 · prototype

```
FReply SColorWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557042)

<a id="sym-1562115"></a>

## SColorWheel::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 86 · prototype

```
FReply SColorWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557043)

<a id="sym-1562116"></a>

## SColorWheel::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 87 · prototype

```
FReply SColorWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557044)

<a id="sym-1562117"></a>

## SColorWheel::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 88 · prototype

```
FReply SColorWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557045)

<a id="sym-1562118"></a>

## SColorWheel::OnFinishedPointerInput

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 89 · prototype

```
void SColorWheel::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557046)

<a id="sym-1562119"></a>

## SColorWheel::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 90 · prototype

```
int32 SColorWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557047)

<a id="sym-1562120"></a>

## SColorWheel::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 91 · prototype

```
FCursorReply SColorWheel::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557050)

<a id="sym-1562121"></a>

## SColorWheel::CalcRelativePositionFromCenter

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 100 · prototype

```
UE::Slate::FDeprecateVector2DResult SColorWheel::CalcRelativePositionFromCenter() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557048)

Комментарий исходника

```
Calculates the position of the color selection indicator.

@return The position relative to the widget.
```

<a id="sym-1562122"></a>

## SColorWheel::ProcessMouseAction

Source/Runtime/Slate/Public/Widgets/Colors/SColorWheel.h, строка 107 · prototype

```
bool SColorWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557049)

Комментарий исходника

```
Performs actions according to mouse click / move

@return	True if the mouse action occurred within the color wheel radius
```

<a id="sym-1562123"></a>

## SComplexGradient::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 21 · function

```
SComplexGradient::SLATE_BEGIN_ARGS(SComplexGradient)
```

AST · строки 21–27

```
22 Инициализирует — : _GradientColors() , _HasAlphaBackground(false) , _Orientation(Orient_Vertical)
26 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1562124"></a>

## SComplexGradient::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 30 · prototype

```
SComplexGradient::SLATE_ATTRIBUTE(TArray<FLinearColor>,GradientColors)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The colors used in the gradient
```

<a id="sym-1562125"></a>

## SComplexGradient::~SComplexGradient

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 44 · prototype

```
SComplexGradient::~SComplexGradient()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557052)

<a id="sym-1562126"></a>

## SComplexGradient::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 51 · prototype

```
void SComplexGradient::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557053)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-1562127"></a>

## SComplexGradient::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 57 · prototype

```
int32 SComplexGradient::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557054)

<a id="sym-1562128"></a>

## SComplexGradient::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Colors/SComplexGradient.h, строка 58 · prototype

```
FVector2D SComplexGradient::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557055)

<a id="sym-1562129"></a>

## SSimpleGradient::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Colors/SSimpleGradient.h, строка 21 · function

```
SSimpleGradient::SLATE_BEGIN_ARGS(SSimpleGradient)
```

AST · строки 21–26

```
22 Инициализирует — : _StartColor(FLinearColor(0.0f, 0.0f, 0.0f)) , _EndColor(FLinearColor(1.0f, 1.0f, 1.0f)) , _HasAlphaBackground(false) , _Orientation(Orient_Vertical)
26 Пустое тело функции.
```

<a id="sym-1562130"></a>

## SSimpleGradient::SSimpleGradient

Source/Runtime/Slate/Public/Widgets/Colors/SSimpleGradient.h, строка 43 · prototype

```
SSimpleGradient::SSimpleGradient()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557056)

<a id="sym-1562131"></a>

## SSimpleGradient::Construct

Source/Runtime/Slate/Public/Widgets/Colors/SSimpleGradient.h, строка 50 · prototype

```
void SSimpleGradient::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557057)

Комментарий исходника

```
Constructs the widget

@param InArgs The declaration data for this widget
```

<a id="sym-1562132"></a>

## SSimpleGradient::OnPaint

Source/Runtime/Slate/Public/Widgets/Colors/SSimpleGradient.h, строка 56 · prototype

```
int32 SSimpleGradient::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557058)

<a id="sym-1562133"></a>

## SDockTab::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 76 · prototype

```
SDockTab::DECLARE_DELEGATE_OneParam(FOnTabClosedCallback,TSharedRef<SDockTab>)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabClosedCallback,TSharedRef<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562134"></a>

## SDockTab::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 79 · prototype

```
SDockTab::DECLARE_DELEGATE_TwoParams(FOnTabActivatedCallback,TSharedRef<SDockTab>,ETabActivationCause)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabActivatedCallback,TSharedRef<SDockTab>,ETabActivationCause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562135"></a>

## SDockTab::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 82 · prototype

```
SDockTab::DECLARE_DELEGATE_OneParam(FOnTabRenamed,TSharedRef<SDockTab>)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabRenamed,TSharedRef<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562136"></a>

## SDockTab::DECLARE_DELEGATE

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 85 · prototype

```
SDockTab::DECLARE_DELEGATE(FOnPersistVisualState)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPersistVisualState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1562137"></a>

## SDockTab::DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 88 · prototype

```
SDockTab::DECLARE_DELEGATE_RetVal(bool,FCanCloseTab)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanCloseTab). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1562138"></a>

## SDockTab::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 91 · prototype

```
SDockTab::DECLARE_DELEGATE_OneParam(FExtendContextMenu,FMenuBuilder &)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtendContextMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562139"></a>

## SDockTab::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 93 · function

```
SDockTab::SLATE_BEGIN_ARGS(SDockTab)
```

AST · строки 93–114

```
94 Инициализирует — : _Content() , _TabWellContentLeft() , _TabWellContentRight() , _ContentPadding(0.f) , _TabRole(ETabRole::PanelTab) , _Label() , _LabelSuffix() , _OnTabClosed() , _OnTabActivated() , _OnTabRelocated() , _OnTabDraggedOverDockArea() , _ShouldAutosize(false) , _AutosizePolicy(EDockTabAutosizePolicy::None) , _OnCanCloseTab() , _CanEverClose(true) , _OnPersistVisualState() , _TabColorScale(FLinearColor::Transparent) , _ForegroundColor(FSlateColor::UseStyle()) , _IconColor() , _LabelOverflowPolicy(ETextOverflowPolicy::Ellipsis)
114 Пустое тело функции.
```

<a id="sym-1562140"></a>

## SDockTab::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 116 · function

```
SDockTab::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Возвращает результат Me без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–127

```
126 Возвращает Me()
```

<a id="sym-1562141"></a>

## SDockTab::SLATE_EVENT

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 129 · prototype

```
SDockTab::SLATE_EVENT(FOnTabClosedCallback,OnTabClosed)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1562142"></a>

## SDockTab::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 156 · prototype

```
FReply SDockTab::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557059)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1562143"></a>

## SDockTab::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 157 · prototype

```
FReply SDockTab::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557060)

<a id="sym-1562144"></a>

## SDockTab::OnDragDetected

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 158 · prototype

```
FReply SDockTab::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557061)

<a id="sym-1562145"></a>

## SDockTab::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 159 · prototype

```
FReply SDockTab::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557062)

<a id="sym-1562146"></a>

## SDockTab::OnDragEnter

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 160 · prototype

```
void SDockTab::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557063)

<a id="sym-1562147"></a>

## SDockTab::OnDragLeave

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 161 · prototype

```
void SDockTab::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557064)

<a id="sym-1562148"></a>

## SDockTab::OnDrop

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 162 · prototype

```
FReply SDockTab::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557065)

<a id="sym-1562149"></a>

## SDockTab::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 163 · prototype

```
FReply SDockTab::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557066)

<a id="sym-1562150"></a>

## SDockTab::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 164 · prototype

```
FReply SDockTab::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557067)

<a id="sym-1562151"></a>

## SDockTab::SetContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 168 · prototype

```
void SDockTab::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557068)

Комментарий исходника

```
SBorder interface
```

<a id="sym-1562152"></a>

## SDockTab::SetLeftContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 172 · prototype

```
void SDockTab::SetLeftContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557069)

Комментарий исходника

```
Content that appears in the TabWell to the left of the tabs
```

<a id="sym-1562153"></a>

## SDockTab::SetRightContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 174 · prototype

```
void SDockTab::SetRightContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557070)

Комментарий исходника

```
Content that appears in the TabWell to the right of the tabs
```

<a id="sym-1562154"></a>

## SDockTab::SetTitleBarRightContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 176 · prototype

```
void SDockTab::SetTitleBarRightContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557071)

Комментарий исходника

```
Content that appears on the right side of the title bar in the window this stack is in
```

<a id="sym-1562155"></a>

## SDockTab::IsActive

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 179 · prototype

```
bool SDockTab::IsActive() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557072)

Комментарий исходника

```
@return True if this tab is currently focused
```

<a id="sym-1562156"></a>

## SDockTab::IsForeground

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 182 · prototype

```
bool SDockTab::IsForeground() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557073)

Комментарий исходника

```
@return True if this tab appears active; False otherwise
```

<a id="sym-1562157"></a>

## SDockTab::GetForegroundColor

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 185 · prototype

```
FSlateColor SDockTab::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557074)

Комментарий исходника

```
@return the Foreground color that this widget sets; unset options if the widget does not set a foreground color
```

<a id="sym-1562158"></a>

## SDockTab::ExtendContextMenu

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 188 · prototype

```
void SDockTab::ExtendContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557136)

Комментарий исходника

```
Add any entries specific to this tab to the tab context menu
```

<a id="sym-1562159"></a>

## SDockTab::GetTabRole

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 191 · prototype

```
ETabRole SDockTab::GetTabRole() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557075)

Комментарий исходника

```
Is this an MajorTab? A tool panel tab?
```

<a id="sym-1562160"></a>

## SDockTab::GetVisualTabRole

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 194 · prototype

```
ETabRole SDockTab::GetVisualTabRole() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557076)

Комментарий исходника

```
Similar to GetTabRole() but returns the correct role for UI style and user input purposes
```

<a id="sym-1562161"></a>

## SDockTab::GetContentAreaBrush

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 200 · prototype

```
const FSlateBrush * SDockTab::GetContentAreaBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557077)

Комментарий исходника

```
What should the content area look like for this type of tab?
Documents, Apps, and Tool Panels have different backgrounds.
```

<a id="sym-1562162"></a>

## SDockTab::GetTabWellBrush

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 203 · prototype

```
const FSlateBrush * SDockTab::GetTabWellBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557078)

Комментарий исходника

```
Depending on the tabs we put into the tab well, we want a different background brush.
```

<a id="sym-1562163"></a>

## SDockTab::GetContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 206 · prototype

```
TSharedRef<SWidget> SDockTab::GetContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557079)

Комментарий исходника

```
@return the content associated with this tab
```

<a id="sym-1562164"></a>

## SDockTab::GetLeftContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 207 · prototype

```
TSharedRef<SWidget> SDockTab::GetLeftContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557080)

<a id="sym-1562165"></a>

## SDockTab::GetRightContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 208 · prototype

```
TSharedRef<SWidget> SDockTab::GetRightContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557081)

<a id="sym-1562166"></a>

## SDockTab::GetTitleBarRightContent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 209 · prototype

```
TSharedRef<SWidget> SDockTab::GetTitleBarRightContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557082)

<a id="sym-1562167"></a>

## SDockTab::GetContentPadding

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 212 · prototype

```
FMargin SDockTab::GetContentPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557083)

Комментарий исходника

```
Padding around the content when it is presented by the SDockingTabStack
```

<a id="sym-1562168"></a>

## SDockTab::GetLayoutIdentifier

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 215 · prototype

```
const FTabId SDockTab::GetLayoutIdentifier() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557085)

Комментарий исходника

```
Gets this tab's layout identifier
```

<a id="sym-1562169"></a>

## SDockTab::SetParent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 218 · prototype

```
void SDockTab::SetParent(TSharedPtr<SDockingTabWell> Parent=TSharedPtr<SDockingTabWell> ())
```

[Разбор связанной реализации](symbols-1558.md#sym-1557086)

Комментарий исходника

```
Sets the tab's tab well parent, or resets it if nothing is passed in
```

<a id="sym-1562170"></a>

## SDockTab::SetParentDockingArea

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 221 · prototype

```
void SDockTab::SetParentDockingArea(TSharedPtr<SDockingArea> Parent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557087)

Комментарий исходника

```
Set the tab parent when the tab live outside of a tab well (PanelDrawer for example)
```

<a id="sym-1562171"></a>

## SDockTab::GetParent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 224 · prototype

```
TSharedPtr<SDockingTabWell> SDockTab::GetParent() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557088)

Комментарий исходника

```
Gets the tab's tab well parent, or nothing, if it has none
```

<a id="sym-1562172"></a>

## SDockTab::GetParentDockTabStack

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 227 · prototype

```
TSharedPtr<SDockingTabStack> SDockTab::GetParentDockTabStack() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557089)

Комментарий исходника

```
Gets the dock tab stack this dockable tab resides within, if any
```

<a id="sym-1562173"></a>

## SDockTab::GetDockArea

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 230 · prototype

```
TSharedPtr<class SDockingArea> SDockTab::GetDockArea() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557091)

Комментарий исходника

```
Gets the dock area that this resides in
```

<a id="sym-1562174"></a>

## SDockTab::IsInSidebar

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 233 · prototype

```
bool SDockTab::IsInSidebar() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557092)

Комментарий исходника

```
Returns true if this docktab is in a sidebar.
```

<a id="sym-1562175"></a>

## SDockTab::GetParentWindow

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 236 · prototype

```
TSharedPtr<SWindow> SDockTab::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557093)

Комментарий исходника

```
Get the window in which this tab's tabmanager has placed it
```

<a id="sym-1562176"></a>

## SDockTab::GetOverlapWidth

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 239 · prototype

```
float SDockTab::GetOverlapWidth() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557138)

Комментарий исходника

```
The width that this tab will overlap with side-by-side tabs.
```

<a id="sym-1562177"></a>

## SDockTab::GetTabLabel

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 242 · prototype

```
FText SDockTab::GetTabLabel() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557139)

Комментарий исходника

```
The label on the tab
```

<a id="sym-1562178"></a>

## SDockTab::SetLabel

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 245 · prototype

```
void SDockTab::SetLabel(const TAttribute<FText> & InTabLabel)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557140)

Комментарий исходника

```
The label that appears on the tab.
```

<a id="sym-1562179"></a>

## SDockTab::GetTabLabelSuffix

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 248 · prototype

```
FText SDockTab::GetTabLabelSuffix() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557141)

Комментарий исходника

```
Get Label Suffix
```

<a id="sym-1562180"></a>

## SDockTab::SetTabLabelSuffix

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 251 · prototype

```
void SDockTab::SetTabLabelSuffix(const TAttribute<FText> & InTabLabelSuffix)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557142)

Комментарий исходника

```
Set Label Suffix.  A second text field at the end of the Label that takes precedence and isn't lost when space is restricted
```

<a id="sym-1562181"></a>

## SDockTab::SetTabLabelOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 254 · prototype

```
void SDockTab::SetTabLabelOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557143)

Комментарий исходника

```
Set the Label overflow policy
```

<a id="sym-1562182"></a>

## SDockTab::SetTabToolTipWidget

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 257 · prototype

```
void SDockTab::SetTabToolTipWidget(TSharedPtr<SToolTip> InTabToolTipWidget)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557145)

Комментарий исходника

```
The tooltip text that appears on the tab.
```

<a id="sym-1562183"></a>

## SDockTab::GetTabIcon

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 260 · prototype

```
const FSlateBrush * SDockTab::GetTabIcon() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557144)

Комментарий исходника

```
Gets the tab icon
```

<a id="sym-1562184"></a>

## SDockTab::SetTabIcon

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 263 · prototype

```
void SDockTab::SetTabIcon(const TAttribute<const FSlateBrush * > InTabIcon)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557146)

Комментарий исходника

```
Sets the tab icon
```

<a id="sym-1562185"></a>

## SDockTab::ShouldAutosize

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 266 · prototype

```
bool SDockTab::ShouldAutosize() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557147)

Комментарий исходника

```
Should this tab be sized based on its content.
```

<a id="sym-1562186"></a>

## SDockTab::SetShouldAutosize

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 269 · prototype

```
void SDockTab::SetShouldAutosize(const bool bNewShouldAutosize)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557148)

Комментарий исходника

```
Set whether this tab should be sized based on its content.
```

<a id="sym-1562187"></a>

## SDockTab::GetAutosizePolicy

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 272 · prototype

```
EDockTabAutosizePolicy SDockTab::GetAutosizePolicy() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557149)

Комментарий исходника

```
Gets the policy for how its content is auto-sized
```

<a id="sym-1562188"></a>

## SDockTab::SetAutosizePolicy

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 275 · prototype

```
void SDockTab::SetAutosizePolicy(const EDockTabAutosizePolicy InNewPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557150)

Комментарий исходника

```
Overrides ShouldAutosize() and sets the policy for how the tab should be auto-sized to its content.
```

<a id="sym-1562189"></a>

## SDockTab::CanCloseTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 278 · prototype

```
bool SDockTab::CanCloseTab() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557155)

Комментарий исходника

```
@return true if the tab can be closed right now. Example: Callback could ask user via dialog.
```

<a id="sym-1562190"></a>

## SDockTab::CanCloseTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 281 · prototype

```
bool SDockTab::CanCloseTab(bool bIgnoreLockedTabs) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557156)

Комментарий исходника

```
@return true if the tab can be closed right now. Example: Callback could ask user via dialog.
```

<a id="sym-1562191"></a>

## SDockTab::RequestCloseTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 284 · prototype

```
bool SDockTab::RequestCloseTab()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557157)

Комментарий исходника

```
Requests that the tab be closed.  Tabs may prevent closing depending on their state
```

<a id="sym-1562192"></a>

## SDockTab::IsTabLocked

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 287 · prototype

```
bool SDockTab::IsTabLocked() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557158)

Комментарий исходника

```
@return True if this tab is currently locked
```

<a id="sym-1562193"></a>

## SDockTab::PersistVisualState

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 290 · prototype

```
void SDockTab::PersistVisualState()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557159)

Комментарий исходника

```
A chance for the tab's content to save any internal layout info
```

<a id="sym-1562194"></a>

## SDockTab::RemoveTabFromParent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 296 · prototype

```
void SDockTab::RemoveTabFromParent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557090)

Комментарий исходника

```
Pulls this tab out of it's parent tab stack and destroys it
Note: This does not check if its safe to remove the tab.  Use RequestCloseTab to do this safely.
```

<a id="sym-1562195"></a>

## SDockTab::SDockTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 299 · prototype

```
SDockTab::SDockTab()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557094)

Комментарий исходника

```
Protected constructor; Widgets may only be constructed via a FArguments (i.e.: SNew(SDockTab) )
```

<a id="sym-1562196"></a>

## SDockTab::ActivateInParent

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 305 · prototype

```
void SDockTab::ActivateInParent(ETabActivationCause InActivationCause)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557095)

Комментарий исходника

```
Make this tab active in its tabwell 
@param	InActivationMethod	How this tab was activated.
```

<a id="sym-1562197"></a>

## SDockTab::SetTabManager

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 308 · prototype

```
void SDockTab::SetTabManager(const TSharedPtr<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557096)

Комментарий исходника

```
Set the tab manager that is controlling this tab
```

<a id="sym-1562198"></a>

## SDockTab::SetOnPersistVisualState

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 314 · prototype

```
void SDockTab::SetOnPersistVisualState(const FOnPersistVisualState & Handler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557097)

Комментарий исходника

```
Set the custom code to execute for saving visual state in this tab.
e.g. ContentBrowser saves the visible filters.OnExtendContextMenu
```

<a id="sym-1562199"></a>

## SDockTab::SetCanCloseTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 317 · prototype

```
void SDockTab::SetCanCloseTab(const FCanCloseTab & InOnTabClosing)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557099)

Комментарий исходника

```
Set the handler to be invoked when the user requests that this tab be closed.
```

<a id="sym-1562200"></a>

## SDockTab::SetOnTabClosed

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 320 · prototype

```
void SDockTab::SetOnTabClosed(const FOnTabClosedCallback & InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557100)

Комментарий исходника

```
Set the handler that will be invoked when the tab is closed
```

<a id="sym-1562201"></a>

## SDockTab::SetOnTabActivated

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 323 · prototype

```
void SDockTab::SetOnTabActivated(const FOnTabActivatedCallback & InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557101)

Комментарий исходника

```
Set the handler that will be invoked when the tab is activated
```

<a id="sym-1562202"></a>

## SDockTab::SetOnTabRelocated

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 326 · prototype

```
void SDockTab::SetOnTabRelocated(const FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557105)

Комментарий исходника

```
Set the handler that will be invoked when the tab is relocated to a new tab well
```

<a id="sym-1562203"></a>

## SDockTab::SetOnTabDraggedOverDockArea

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 329 · prototype

```
void SDockTab::SetOnTabDraggedOverDockArea(const FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557106)

Комментарий исходника

```
Set the handler that will be invoked when the tab is dragged over dock area
```

<a id="sym-1562204"></a>

## SDockTab::SetOnTabRenamed

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 332 · prototype

```
void SDockTab::SetOnTabRenamed(const FOnTabRenamed & InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557102)

Комментарий исходника

```
Set the handler that will be invoked when the tab is renamed
```

<a id="sym-1562205"></a>

## SDockTab::SetOnTabDrawerOpened

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 335 · prototype

```
void SDockTab::SetOnTabDrawerOpened(const FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557103)

Комментарий исходника

```
Set the handler that will be invoked when the tab is opened from a drawer
```

<a id="sym-1562206"></a>

## SDockTab::SetOnTabDrawerClosed

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 338 · prototype

```
void SDockTab::SetOnTabDrawerClosed(const FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557104)

Комментарий исходника

```
Set the handler that will be invoked when the tab is closed from a drawer
```

<a id="sym-1562207"></a>

## SDockTab::SetOnExtendContextMenu

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 341 · prototype

```
void SDockTab::SetOnExtendContextMenu(const FExtendContextMenu & Handler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557098)

Комментарий исходника

```
Set the handler for extending the tab context menu
```

<a id="sym-1562208"></a>

## SDockTab::GetTabManager

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 345 · prototype

```
TSharedRef<FTabManager> SDockTab::GetTabManager() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557107)

Комментарий исходника

```
Get the tab manager currently managing this tab. Note that a user move the tab between Tab Managers, so this return value may change.
```

<a id="sym-1562209"></a>

## SDockTab::GetTabManagerPtr

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 348 · prototype

```
TSharedPtr<FTabManager> SDockTab::GetTabManagerPtr() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557108)

Комментарий исходника

```
Get the tab manager currently managing this tab. Note that a user move the tab between Tab Managers, so this return value may change.
```

<a id="sym-1562210"></a>

## SDockTab::DrawAttention

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 351 · prototype

```
void SDockTab::DrawAttention()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557109)

Комментарий исходника

```
Draws attention to the tab.
```

<a id="sym-1562211"></a>

## SDockTab::ProvideDefaultLabel

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 354 · prototype

```
void SDockTab::ProvideDefaultLabel(const FText & InDefaultLabel)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557110)

Комментарий исходника

```
Provide a default tab label in case the spawner did not set one.
```

<a id="sym-1562212"></a>

## SDockTab::PlaySpawnAnim

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 357 · prototype

```
void SDockTab::PlaySpawnAnim()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557112)

Комментарий исходника

```
Play an animation showing this tab as opening
```

<a id="sym-1562213"></a>

## SDockTab::FlashTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 360 · prototype

```
void SDockTab::FlashTab()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557113)

Комментарий исходника

```
Flash the tab, used for drawing attention to it
```

<a id="sym-1562214"></a>

## SDockTab::SetDraggedOverDockArea

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 363 · prototype

```
void SDockTab::SetDraggedOverDockArea(const TSharedPtr<SDockingArea> & Area)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557115)

Комментарий исходника

```
Used by the drag/drop operation to signal to this tab what it is dragging over.
```

<a id="sym-1562215"></a>

## SDockTab::HasSiblingTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 373 · prototype

```
bool SDockTab::HasSiblingTab(const FTabId & SiblingTabId,const bool TreatIndexNoneAsWildcard=true) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557116)

Комментарий исходника

```
Check to see whether this tab has a sibling tab with the given tab ID

@param	SiblingTabId				The ID of the tab we want to find
@param	TreatIndexNoneAsWildcard	Note that this variable only takes effect if SiblingTabId has an InstanceId of INDEX_NONE.
									If true, we will consider this a "wildcard" search (matching any tab with the correct TabType, regardless 
									of its InstanceId). If false, we will explicitly look for a tab with an InstanceId of INDEX_NONE
```

<a id="sym-1562216"></a>

## SDockTab::UpdateActivationTime

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 376 · prototype

```
void SDockTab::UpdateActivationTime()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557161)

Комментарий исходника

```
Updates the 'last activated' time to the current time
```

<a id="sym-1562217"></a>

## SDockTab::GetLastActivationTime

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 379 · function

```
double SDockTab::GetLastActivationTime()
```

AST · строки 379–382

```
381 Возвращает LastActivationTime
```

<a id="sym-1562218"></a>

## SDockTab::SetParentDockTabStackTabWellHidden

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 384 · prototype

```
void SDockTab::SetParentDockTabStackTabWellHidden(bool bIsTabWellHidden)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557162)

<a id="sym-1562219"></a>

## SDockTab::IsTabNameHidden

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 387 · prototype

```
bool SDockTab::IsTabNameHidden() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557163)

Комментарий исходника

```
Get if the TabName should be hidden and not take up space for this Tab
```

<a id="sym-1562220"></a>

## SDockTab::ProvideDefaultIcon

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 391 · prototype

```
void SDockTab::ProvideDefaultIcon(const FSlateBrush * InDefaultIcon)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557111)

Комментарий исходника

```
Provide a default tab icon.
```

<a id="sym-1562221"></a>

## SDockTab::GetCurrentStyle

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 394 · prototype

```
const FDockTabStyle & SDockTab::GetCurrentStyle() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557127)

Комментарий исходника

```
@return the style currently applied to the dock tab
```

<a id="sym-1562222"></a>

## SDockTab::GetImageBrush

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 397 · prototype

```
const FSlateBrush * SDockTab::GetImageBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557128)

Комментарий исходника

```
@return the image brush that best represents this tab's in its current state
```

<a id="sym-1562223"></a>

## SDockTab::GetTabPadding

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 400 · prototype

```
FMargin SDockTab::GetTabPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557129)

Комментарий исходника

```
@return the padding for the tab widget
```

<a id="sym-1562224"></a>

## SDockTab::GetColorOverlayImageBrush

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 403 · prototype

```
const FSlateBrush * SDockTab::GetColorOverlayImageBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557131)

Комментарий исходника

```
@return the image brush for the tab's color overlay
```

<a id="sym-1562225"></a>

## SDockTab::GetActiveTabIndicatorVisibility

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 406 · prototype

```
EVisibility SDockTab::GetActiveTabIndicatorVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557132)

Комментарий исходника

```
@return The visibility of the active tab indicator
```

<a id="sym-1562226"></a>

## SDockTab::GetTabColor

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 409 · prototype

```
FSlateColor SDockTab::GetTabColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557134)

Комментарий исходника

```
@return Returns a color to scale the background of this tab by
```

<a id="sym-1562227"></a>

## SDockTab::GetIconColor

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 412 · prototype

```
FSlateColor SDockTab::GetIconColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557133)

Комментарий исходника

```
@return Returns the color of this tab's icon
```

<a id="sym-1562228"></a>

## SDockTab::GetFlashOverlayImageBrush

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 415 · prototype

```
const FSlateBrush * SDockTab::GetFlashOverlayImageBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557135)

Комментарий исходника

```
@return the image brush for the tab's flasher overlay
```

<a id="sym-1562229"></a>

## SDockTab::GetFlashColor

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 418 · prototype

```
FSlateColor SDockTab::GetFlashColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557137)

Комментарий исходника

```
@return Returns a color to flash the background of this tab with
```

<a id="sym-1562230"></a>

## SDockTab::OnCloseButtonClicked

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 421 · prototype

```
FReply SDockTab::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557151)

Комментарий исходника

```
Called when the close button is clicked on the tab.
```

<a id="sym-1562231"></a>

## SDockTab::GetCloseButtonToolTipText

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 424 · prototype

```
FText SDockTab::GetCloseButtonToolTipText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557152)

Комментарий исходника

```
The close button tooltip showing the appropriate close command shortcut
```

<a id="sym-1562232"></a>

## SDockTab::SetLayoutIdentifier

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 427 · prototype

```
void SDockTab::SetLayoutIdentifier(const FTabId & TabId)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557084)

Комментарий исходника

```
Specify the TabId that was used to spawn this tab.
```

<a id="sym-1562233"></a>

## SDockTab::HandleIsCloseButtonVisible

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 430 · prototype

```
EVisibility SDockTab::HandleIsCloseButtonVisible() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557153)

Комментарий исходника

```
@return if the close button should be visible.
```

<a id="sym-1562234"></a>

## SDockTab::GetTabIconSize

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 433 · prototype

```
TOptional<FVector2D> SDockTab::GetTabIconSize() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557154)

Комментарий исходника

```
@return the size the tab icon should be
```

<a id="sym-1562235"></a>

## SDockTab::GetTabIconBorderPadding

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 436 · prototype

```
FMargin SDockTab::GetTabIconBorderPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557130)

Комментарий исходника

```
@return the padding for the tab icon border
```

<a id="sym-1562236"></a>

## SDockTab::SetIsTabNameHidden

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 440 · prototype

```
void SDockTab::SetIsTabNameHidden(bool bInIsTabNameHidden)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557164)

Комментарий исходника

```
Set whether the TabName should be hidden and not take up space for this Tab
```

<a id="sym-1562237"></a>

## SDockTab::TriggerActivateTab

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 443 · prototype

```
EActiveTimerReturnType SDockTab::TriggerActivateTab(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557118)

Комментарий исходника

```
Activates the tab in its tab well
```

<a id="sym-1562238"></a>

## SDockTab::OnHandleUpdateStyle

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 445 · prototype

```
EActiveTimerReturnType SDockTab::OnHandleUpdateStyle(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557119)

<a id="sym-1562239"></a>

## SDockTab::OnParentSet

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 447 · prototype

```
void SDockTab::OnParentSet()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557120)

<a id="sym-1562240"></a>

## SDockTab::UpdateTabStyle

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 449 · prototype

```
void SDockTab::UpdateTabStyle()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557121)

<a id="sym-1562241"></a>

## SDockTab::OnTabDrawerOpened

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 451 · prototype

```
void SDockTab::OnTabDrawerOpened()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557122)

<a id="sym-1562242"></a>

## SDockTab::OnTabDrawerClosed

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 452 · prototype

```
void SDockTab::OnTabDrawerClosed()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557123)

<a id="sym-1562243"></a>

## SDockTab::NotifyTabRelocated

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 454 · prototype

```
void SDockTab::NotifyTabRelocated()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557124)

<a id="sym-1562244"></a>

## SDockTab::CheckTabAllowed

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 457 · prototype

```
void SDockTab::CheckTabAllowed()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557125)

Комментарий исходника

```
Closes tab if permissions filter no longer allows this tab to be open.
```

<a id="sym-1562245"></a>

## SDockTab::RemoveTabFromParent_Internal

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 460 · prototype

```
void SDockTab::RemoveTabFromParent_Internal()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557126)

Комментарий исходника

```
Do the removal of the tab but doesn't emit tab close events
```

<a id="sym-1562246"></a>

## SDockTab::GetAnimatedScale

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 547 · prototype

```
UE::Slate::FDeprecateVector2DResult SDockTab::GetAnimatedScale() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557160)

Комментарий исходника

```
@return the scaling of the tab based on the opening/closing animation
```

<a id="sym-1562247"></a>

## SDockTab::GetFlashValue

Source/Runtime/Slate/Public/Widgets/Docking/SDockTab.h, строка 556 · prototype

```
float SDockTab::GetFlashValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557114)

Комментарий исходника

```
Get the desired color of tab. These change during flashing.
```

<a id="sym-1562248"></a>

## SSpinningImage::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Images/SSpinningImage.h, строка 19 · function

```
SSpinningImage::SLATE_BEGIN_ARGS(SSpinningImage)
```

AST · строки 19–24

```
20 Инициализирует — : _Image( FCoreStyle::Get().GetDefaultBrush() ) , _ColorAndOpacity( FLinearColor::White ) , _OnMouseButtonDown() , _Period( 1.0f )
24 Пустое тело функции.
```

<a id="sym-1562249"></a>

## SSpinningImage::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Images/SSpinningImage.h, строка 27 · prototype

```
SSpinningImage::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Image resource
```

<a id="sym-1562250"></a>

## SSpinningImage::OnPaint

Source/Runtime/Slate/Public/Widgets/Images/SSpinningImage.h, строка 44 · prototype

```
int32 SSpinningImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557166)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1562251"></a>

## SSpinningImage::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Images/SSpinningImage.h, строка 45 · prototype

```
bool SSpinningImage::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557167)

<a id="sym-1562252"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1562253"></a>

## SThrobber::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 44 · function

```
SThrobber::SLATE_BEGIN_ARGS(SThrobber)
```

AST · строки 44–48

```
45 Инициализирует — : _PieceImage( FCoreStyle::Get().GetBrush( "Throbber.Chunk" ) ) , _NumPieces( DefaultNumPieces ) , _Animate( SThrobber::All )
48 Пустое тело функции.
```

<a id="sym-1562254"></a>

## SThrobber::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 51 · prototype

```
SThrobber::SLATE_ARGUMENT(const FSlateBrush *,PieceImage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
What each segment of the throbber looks like
```

<a id="sym-1562255"></a>

## SThrobber::SetPieceImage

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 61 · prototype

```
void SThrobber::SetPieceImage(const FSlateBrush * InPieceImage)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557172)

Комментарий исходника

```
Sets what each segment of the throbber looks like.
```

<a id="sym-1562256"></a>

## SThrobber::InvalidatePieceImage

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 67 · prototype

```
void SThrobber::InvalidatePieceImage()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557173)

Комментарий исходника

```
Invalidate the SCircularThrobber with the correct reason.
You should invalidate when you are changing a property of SlateBrush after the SlateBrush was set to the SCircularThrobber.
```

<a id="sym-1562257"></a>

## SThrobber::SetNumPieces

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 70 · prototype

```
void SThrobber::SetNumPieces(int InNumPieces)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557174)

Комментарий исходника

```
Sets how many pieces there are
```

<a id="sym-1562258"></a>

## SThrobber::SetAnimate

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 73 · prototype

```
void SThrobber::SetAnimate(EAnimation InAnimate)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557175)

Комментарий исходника

```
Sets which aspects of the throbber to animate
```

<a id="sym-1562259"></a>

## SThrobber::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 76 · prototype

```
bool SThrobber::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557170)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1562260"></a>

## SThrobber::GetPieceScale

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 81 · prototype

```
FVector2D SThrobber::GetPieceScale(int32 PieceIndex) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557176)

<a id="sym-1562261"></a>

## SThrobber::GetPieceColor

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 82 · prototype

```
FLinearColor SThrobber::GetPieceColor(int32 PieceIndex) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557177)

<a id="sym-1562262"></a>

## SThrobber::ConstructPieces

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 85 · prototype

```
void SThrobber::ConstructPieces()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557169)

Комментарий исходника

```
Constructs the curves and widgets for the pieces which make up the throbber.
```

<a id="sym-1562263"></a>

## SThrobber::GetPieceBrush

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 88 · prototype

```
const FSlateBrush * SThrobber::GetPieceBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557171)

Комментарий исходника

```
Gets the brush used to draw each piece of the throbber.
```

<a id="sym-1562264"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 112 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-1562265"></a>

## SCircularThrobber::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 126 · function

```
SCircularThrobber::SLATE_BEGIN_ARGS(SCircularThrobber)
```

AST · строки 126–131

```
127 Инициализирует — : _PieceImage( FCoreStyle::Get().GetBrush( "Throbber.CircleChunk" ) ) , _NumPieces( 6 ) , _Period( 0.75f ) , _Radius( 16.f )
131 Пустое тело функции.
```

<a id="sym-1562266"></a>

## SCircularThrobber::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 134 · prototype

```
SCircularThrobber::SLATE_ARGUMENT(const FSlateBrush *,PieceImage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
What each segment of the throbber looks like
```

<a id="sym-1562267"></a>

## SCircularThrobber::~SCircularThrobber

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 147 · prototype

```
SCircularThrobber::~SCircularThrobber()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557180)

<a id="sym-1562268"></a>

## SCircularThrobber::Construct

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 150 · prototype

```
void SCircularThrobber::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557181)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-1562269"></a>

## SCircularThrobber::SetPieceImage

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 153 · prototype

```
void SCircularThrobber::SetPieceImage(const FSlateBrush * InPieceImage)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557182)

Комментарий исходника

```
Sets what each segment of the throbber looks like
```

<a id="sym-1562270"></a>

## SCircularThrobber::InvalidatePieceImage

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 159 · prototype

```
void SCircularThrobber::InvalidatePieceImage()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557183)

Комментарий исходника

```
Invalidate the SCircularThrobber with the correct reason. 
You should invalidate when you are changing a property of SlateBrush after the SlateBrush was set to the SCircularThrobber.
```

<a id="sym-1562271"></a>

## SCircularThrobber::SetNumPieces

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 162 · prototype

```
void SCircularThrobber::SetNumPieces(int32 InNumPieces)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557184)

Комментарий исходника

```
Sets how many pieces there are
```

<a id="sym-1562272"></a>

## SCircularThrobber::SetPeriod

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 165 · prototype

```
void SCircularThrobber::SetPeriod(float InPeriod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557185)

Комментарий исходника

```
Sets the amount of time in seconds for a full circle
```

<a id="sym-1562273"></a>

## SCircularThrobber::SetRadius

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 168 · prototype

```
void SCircularThrobber::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557186)

Комментарий исходника

```
Sets the radius of the circle
```

<a id="sym-1562274"></a>

## SCircularThrobber::OnPaint

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 171 · prototype

```
int32 SCircularThrobber::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557188)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1562275"></a>

## SCircularThrobber::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 172 · prototype

```
FVector2D SCircularThrobber::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557189)

<a id="sym-1562276"></a>

## SCircularThrobber::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 173 · prototype

```
bool SCircularThrobber::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557190)

<a id="sym-1562277"></a>

## SCircularThrobber::ConstructSequence

Source/Runtime/Slate/Public/Widgets/Images/SThrobber.h, строка 179 · prototype

```
void SCircularThrobber::ConstructSequence()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557187)

Комментарий исходника

```
Constructs the sequence used to animate the throbber.
```

<a id="sym-1562278"></a>

## FVirtualKeyboardOptions::FVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 43 · function

```
FVirtualKeyboardOptions::FVirtualKeyboardOptions()
```

AST · строки 43–46

```
44 Инициализирует — : bEnableAutocorrect(false)
45 Пустое тело функции.
```

<a id="sym-1562279"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 49 · prototype

```
DECLARE_DELEGATE(FOnSelectionChangedDelegateVK)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChangedDelegateVK). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1562280"></a>

## IVirtualKeyboardEntry::~IVirtualKeyboardEntry

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 55 · prototype

```
IVirtualKeyboardEntry::~IVirtualKeyboardEntry()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1562281"></a>

## IVirtualKeyboardEntry::SetTextFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 64 · prototype

```
void IVirtualKeyboardEntry::SetTextFromVirtualKeyboard(const FText & InNewText,ETextEntryType TextEntryType)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562282"></a>

## IVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 66 · prototype

```
void IVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard(int InSelStart,int SelEnd)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562283"></a>

## IVirtualKeyboardEntry::GetText

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 73 · prototype

```
FText IVirtualKeyboardEntry::GetText() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562284"></a>

## IVirtualKeyboardEntry::GetSelection

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 75 · prototype

```
bool IVirtualKeyboardEntry::GetSelection(int & OutSelStart,int & OutSelEnd)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562285"></a>

## IVirtualKeyboardEntry::GetHintText

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 84 · prototype

```
FText IVirtualKeyboardEntry::GetHintText() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562286"></a>

## IVirtualKeyboardEntry::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 91 · prototype

```
EKeyboardType IVirtualKeyboardEntry::GetVirtualKeyboardType() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562287"></a>

## IVirtualKeyboardEntry::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 96 · prototype

```
FVirtualKeyboardOptions IVirtualKeyboardEntry::GetVirtualKeyboardOptions() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562288"></a>

## IVirtualKeyboardEntry::IsMultilineEntry

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 103 · prototype

```
bool IVirtualKeyboardEntry::IsMultilineEntry() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562289"></a>

## IVirtualKeyboardEntry::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Input/IVirtualKeyboardEntry.h, строка 110 · function

```
bool IVirtualKeyboardEntry::IsIntegratedKeyboardEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1562290"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSettingChanged)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSettingChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1562291"></a>

## INumericTypeInterface::~INumericTypeInterface

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 22 · prototype

```
INumericTypeInterface::~INumericTypeInterface()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1562292"></a>

## INumericTypeInterface::GetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 25 · prototype

```
int32 INumericTypeInterface::GetMinFractionalDigits() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562293"></a>

## INumericTypeInterface::GetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 26 · prototype

```
int32 INumericTypeInterface::GetMaxFractionalDigits() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562294"></a>

## INumericTypeInterface::GetIndicateNearlyInteger

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 27 · function

```
bool INumericTypeInterface::GetIndicateNearlyInteger() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1562295"></a>

## INumericTypeInterface::SetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 30 · prototype

```
void INumericTypeInterface::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562296"></a>

## INumericTypeInterface::SetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 31 · prototype

```
void INumericTypeInterface::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562297"></a>

## INumericTypeInterface::SetIndicateNearlyInteger

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 34 · function

```
void INumericTypeInterface::SetIndicateNearlyInteger(const TAttribute<TOptional<bool>> & NewValue)
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1562298"></a>

## INumericTypeInterface::ToString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 37 · prototype

```
FString INumericTypeInterface::ToString(const NumericType & Value) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562299"></a>

## INumericTypeInterface::FromString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 38 · prototype

```
TOptional<NumericType> INumericTypeInterface::FromString(const FString & InString,const NumericType & ExistingValue)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562300"></a>

## INumericTypeInterface::IsCharacterValid

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 41 · prototype

```
bool INumericTypeInterface::IsCharacterValid(TCHAR InChar) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1562301"></a>

## INumericTypeInterface::GetOnSettingChanged

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 44 · function

```
FOnSettingChanged * INumericTypeInterface::GetOnSettingChanged()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1562302"></a>

## TDefaultNumericTypeInterface::GetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 71 · function

```
int32 TDefaultNumericTypeInterface::GetMinFractionalDigits() const
```

AST · строки 71–74

```
73 Возвращает IntCastChecked<int32>(MinFractionalDigits)
```

<a id="sym-1562303"></a>

## TDefaultNumericTypeInterface::GetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 75 · function

```
int32 TDefaultNumericTypeInterface::GetMaxFractionalDigits() const
```

AST · строки 75–78

```
77 Возвращает IntCastChecked<int32>(MaxFractionalDigits)
```

<a id="sym-1562304"></a>

## TDefaultNumericTypeInterface::GetIndicateNearlyInteger

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 81 · function

```
bool TDefaultNumericTypeInterface::GetIndicateNearlyInteger() const
```

AST · строки 81–84

```
83 Возвращает bIndicateNearlyInteger
```

<a id="sym-1562305"></a>

## TDefaultNumericTypeInterface::SetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 87 · function

```
void TDefaultNumericTypeInterface::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 87–91

```
89 Записывает в MinFractionalDigits значение NewValue.Get().IsSet() ? IntCastChecked<int16>(FMath::Max(0, NewValue.Get().GetValue())) : DefaultMinFractionalDigits
```

<a id="sym-1562306"></a>

## TDefaultNumericTypeInterface::SetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 93 · function

```
void TDefaultNumericTypeInterface::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 93–97

```
95 Записывает в MaxFractionalDigits значение NewValue.Get().IsSet() ? IntCastChecked<int16>(FMath::Max(0, NewValue.Get().GetValue())) : DefaultMaxFractionalDigits
```

<a id="sym-1562307"></a>

## TDefaultNumericTypeInterface::SetIndicateNearlyInteger

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 99 · function

```
void TDefaultNumericTypeInterface::SetIndicateNearlyInteger(const TAttribute<TOptional<bool>> & NewValue)
```

AST · строки 99–103

```
101 Записывает в bIndicateNearlyInteger значение NewValue.Get().IsSet() ? NewValue.Get().GetValue() : DefaultIndicateNearlyInteger
```

<a id="sym-1562308"></a>

## TDefaultNumericTypeInterface::ToString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 106 · function

```
FString TDefaultNumericTypeInterface::ToString(const NumericType & Value) const
```

AST · строки 106–114

```
108 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumFractionalDigits(TIsIntegral<NumericType>::Value ? 0 : MinFractionalDigits) .SetMaximumFractionalDigits(TIsIntegral<NumericType>::Value ? 0 : FMath::Max(MaxFractionalDigits, MinFractionalDigits)) .SetIndicateNearlyInteger(TIsIntegral<NumericType>::Value ? false : bIndicateNearlyInteger);
113 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-1562309"></a>

## TDefaultNumericTypeInterface::FromString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 116 · function

```
TOptional<NumericType> TDefaultNumericTypeInterface::FromString(const FString & InString,const NumericType & InExistingValue)
```

AST · строки 116–151

```
119 Объявляет — FNumberParsingOptions ParsingOption = FNumberParsingOptions().SetUseGrouping(false).SetUseClamping(true);
122 Объявляет — NumericType PrimaryValue{};
123 Объявляет — int32 PrimaryParsedLen = 0;
124 Объявляет — bool PrimaryResult = FastDecimalFormat::StringToNumber(*InString, InString.Len(), ExpressionParser::GetLocalizedNumberFormattingRules(), ParsingOption, PrimaryValue, &PrimaryParsedLen);
125 Если (PrimaryResult && PrimaryParsedLen == InString.Len())
127   Возвращает PrimaryValue
132 Объявляет — NumericType FallbackValue{};
133 Объявляет — int32 FallbackParsedLen = 0;
134 Объявляет — bool FallbackResult = FastDecimalFormat::StringToNumber(*InString, InString.Len(), FastDecimalFormat::GetCultureAgnosticFormattingRules(), ParsingOption, FallbackValue, &FallbackParsedLen);
135 Если (FallbackResult && FallbackParsedLen == InString.Len())
137   Возвращает FallbackValue
142 Объявляет — static FBasicMathExpressionEvaluator Parser;
144 Объявляет — TValueOrError<double, FExpressionError> Result = Parser.Evaluate(*InString, static_cast<double>(InExistingValue));
145 Если (Result.IsValid())
147   Возвращает FMath::Clamp((NumericType)Result.GetValue(), TNumericLimits<NumericType>::Lowest(), TNumericLimits<NumericType>::Max())
150 Возвращает TOptional<NumericType>()
```

<a id="sym-1562310"></a>

## TDefaultNumericTypeInterface::IsCharacterValid

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 154 · function

```
bool TDefaultNumericTypeInterface::IsCharacterValid(TCHAR InChar) const
```

AST · строки 154–166

```
156 Объявляет — auto IsValidLocalizedCharacter = [InChar]() -> bool { const FDecimalNumberFormattingRules& NumberFormattingRules = ExpressionParser::GetLocalizedNumberFormattingRules(); return InChar == NumberFormattingRules.GroupingSeparatorCharacter || InChar == NumberFormattingRules.DecimalSeparatorCharacter || Algo::Find(NumberFormattingRules.DigitCharacters, InChar) != 0; };
164 Объявляет — static const FString ValidChars = "1234567890()-+=\\/.,*^%%";
165 Возвращает InChar != 0 && (ValidChars.GetCharArray().Contains(InChar) || IsValidLocalizedCharacter())
```

<a id="sym-1562311"></a>

## TDefaultNumericTypeInterface::IsCharacterValid::__anonbf54784f0102

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 157 · function

```
bool TDefaultNumericTypeInterface::IsCharacterValid::__anonbf54784f0102()
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [InChar]
158 Объявляет — const FDecimalNumberFormattingRules& NumberFormattingRules = ExpressionParser::GetLocalizedNumberFormattingRules();
159 Возвращает InChar == NumberFormattingRules.GroupingSeparatorCharacter || InChar == NumberFormattingRules.DecimalSeparatorCharacter || Algo::Find(NumberFormattingRules.DigitCharacters, InChar) != 0
```

<a id="sym-1562312"></a>

## TNumericUnitTypeInterface::TNumericUnitTypeInterface

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 190 · prototype

```
TNumericUnitTypeInterface::TNumericUnitTypeInterface(EUnit InUnits)
```

[Разбор связанной реализации](symbols-1563.md#sym-1562317)

Комментарий исходника

```
Constructor
```

<a id="sym-1562313"></a>

## TNumericUnitTypeInterface::ToString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 193 · prototype

```
FString TNumericUnitTypeInterface::ToString(const NumericType & Value) const
```

[Разбор связанной реализации](symbols-1563.md#sym-1562318)

Комментарий исходника

```
Convert this type to a string
```

<a id="sym-1562314"></a>

## TNumericUnitTypeInterface::FromString

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 196 · prototype

```
TOptional<NumericType> TNumericUnitTypeInterface::FromString(const FString & ValueString,const NumericType & InExistingValue)
```

[Разбор связанной реализации](symbols-1563.md#sym-1562320)

Комментарий исходника

```
Attempt to parse a numeral with our units from the specified string.
```

<a id="sym-1562315"></a>

## TNumericUnitTypeInterface::IsCharacterValid

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 199 · prototype

```
bool TNumericUnitTypeInterface::IsCharacterValid(TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1563.md#sym-1562321)

Комментарий исходника

```
Check whether the specified typed character is valid
```

<a id="sym-1562316"></a>

## TNumericUnitTypeInterface::SetupFixedDisplay

Source/Runtime/Slate/Public/Widgets/Input/NumericTypeInterface.h, строка 203 · prototype

```
void TNumericUnitTypeInterface::SetupFixedDisplay(const NumericType & InValue)
```

[Разбор связанной реализации](symbols-1563.md#sym-1562322)

Комментарий исходника

```
Set up this interface to use a fixed display unit, calculated based on the specified value.
For example, if underlying units are cm/s, but the provided value is over 100, it will use m/s instead.
```

<a id="sym-1562317"></a>

## TNumericUnitTypeInterface::TNumericUnitTypeInterface

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 15 · function

```
TNumericUnitTypeInterface::TNumericUnitTypeInterface(EUnit InUnits)
```

AST · строки 15–17

```
16 Инициализирует — : UnderlyingUnits(InUnits)
17 Пустое тело функции.
```

<a id="sym-1562318"></a>

## TNumericUnitTypeInterface::ToString

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 20 · function

```
FString TNumericUnitTypeInterface::ToString(const NumericType & Value) const
```

AST · строки 20–56

```
22 Если (UnderlyingUnits == EUnit::Unspecified)
24   Возвращает TDefaultNumericTypeInterface<NumericType>::ToString(Value)
27 Объявляет — auto ToUnitString = [this](const FNumericUnit<NumericType>& InNumericUnit) -> FString { FString String = TDefaultNumericTypeInterface<NumericType>::ToString(InNumericUnit.Value); String += TEXT(" "); String += FUnitConversion::GetUnitDisplayString(InNumericUnit.Units); return String; };
35 Объявляет — FNumericUnit<NumericType> FinalValue(Value, UnderlyingUnits);
37 Если (UserDisplayUnits.IsSet())
39   Объявляет — auto Converted = FinalValue.ConvertTo(UserDisplayUnits.GetValue());
40   Если (Converted.IsSet())
42     Возвращает ToUnitString(Converted.GetValue())
46 Если (FixedDisplayUnits.IsSet())
48   Объявляет — auto Converted = FinalValue.ConvertTo(FixedDisplayUnits.GetValue());
49   Если (Converted.IsSet())
51     Возвращает ToUnitString(Converted.GetValue())
55 Возвращает ToUnitString(FinalValue)
```

<a id="sym-1562319"></a>

## TNumericUnitTypeInterface::ToString::__anon18a7100a0102

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 28 · function

```
FString TNumericUnitTypeInterface::ToString::__anon18a7100a0102(const FNumericUnit<NumericType>& InNumericUnit)
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — [this]
29 Объявляет — FString String = TDefaultNumericTypeInterface<NumericType>::ToString(InNumericUnit.Value);
30 Обновляет String операцией += с TEXT(" ")
31 Обновляет String операцией += с FUnitConversion::GetUnitDisplayString(InNumericUnit.Units)
32 Возвращает String
```

<a id="sym-1562320"></a>

## TNumericUnitTypeInterface::FromString

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 59 · function

```
TOptional<NumericType> TNumericUnitTypeInterface::FromString(const FString & InString,const NumericType & InExistingValue)
```

AST · строки 59–97

```
61 Если (UnderlyingUnits == EUnit::Unspecified)
63   Возвращает TDefaultNumericTypeInterface<NumericType>::FromString(InString, InExistingValue)
67 Объявляет — EUnit DefaultUnits = UserDisplayUnits.IsSet() ? UserDisplayUnits.GetValue() : FixedDisplayUnits.IsSet() ? FixedDisplayUnits.GetValue() : UnderlyingUnits;
74 Объявляет — TValueOrError<FNumericUnit<double>, FText> NewValue = FNumericUnit<double>::TryParseExpression( *InString, DefaultUnits, InExistingValue );
75 Если (NewValue.IsValid())
78   Объявляет — EUnit SourceUnits = NewValue.GetValue().Units;
79   Если (SourceUnits == EUnit::Unspecified)
82     Если (UserDisplayUnits.IsSet())
84       Записывает в SourceUnits значение UserDisplayUnits.GetValue()
87     Иначе
87       Если (FixedDisplayUnits.IsSet())
89         Записывает в SourceUnits значение FixedDisplayUnits.GetValue()
92   Объявляет — double ConvertedValue = FUnitConversion::Convert(NewValue.GetValue().Value, SourceUnits, UnderlyingUnits);
93   Возвращает FMath::Clamp((NumericType)ConvertedValue, TNumericLimits<NumericType>::Lowest(), TNumericLimits<NumericType>::Max())
96 Возвращает TOptional<NumericType>()
```

<a id="sym-1562321"></a>

## TNumericUnitTypeInterface::IsCharacterValid

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 100 · function

```
bool TNumericUnitTypeInterface::IsCharacterValid(TCHAR InChar) const
```

AST · строки 100–103

```
102 Возвращает (UnderlyingUnits == EUnit::Unspecified) ? TDefaultNumericTypeInterface<NumericType>::IsCharacterValid(InChar) : InChar != TEXT('\t')
```

<a id="sym-1562322"></a>

## TNumericUnitTypeInterface::SetupFixedDisplay

Source/Runtime/Slate/Public/Widgets/Input/NumericUnitTypeInterface.inl, строка 106 · function

```
void TNumericUnitTypeInterface::SetupFixedDisplay(const NumericType & InValue)
```

AST · строки 106–114

```
109 Объявляет — EUnit DisplayUnit = FUnitConversion::CalculateDisplayUnit(InValue, UnderlyingUnits);
110 Если (DisplayUnit != EUnit::Unspecified)
112   Записывает в FixedDisplayUnits значение DisplayUnit
```

<a id="sym-1562323"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1562324"></a>

## SButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 42 · function

```
SButton::SLATE_BEGIN_ARGS(SButton)
```

AST · строки 42–65

```
43 Инициализирует — : _Content() , _ButtonStyle( &FCoreStyle::Get().GetWidgetStyle< FButtonStyle >( "Button" ) ) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle< FTextBlockStyle >("ButtonText") ) , _HAlign( HAlign_Fill ) , _VAlign( VAlign_Fill ) , _ContentPadding(FMargin(4.0, 2.0)) , _Text() , _OnSlateButtonDragDetected() , _OnSlateButtonDragEnter() , _OnSlateButtonDragLeave() , _OnSlateButtonDragOver() , _OnSlateButtonDrop() , _ClickMethod( EButtonClickMethod::DownAndUp ) , _TouchMethod( EButtonTouchMethod::DownAndUp ) , _PressMethod( EButtonPressMethod::DownAndUp ) , _DesiredSizeScale( FVector2D(1,1) ) , _ContentScale( FVector2D(1,1) ) , _ButtonColorAndOpacity(FLinearColor::White) , _ForegroundColor(FSlateColor::UseStyle()) , _IsFocusable( true ) , _AllowDragDrop( false )
64 Пустое тело функции.
```

<a id="sym-1562325"></a>

## SButton::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 68 · prototype

```
SButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-1562326"></a>

## SButton::SButton

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 166 · prototype

```
SButton::SButton()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557199)

<a id="sym-1562327"></a>

## SButton::GetForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 170 · function

```
FSlateColor SButton::GetForegroundColor() const
```

Возвращает результат Super::GetForegroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Super::GetForegroundColor()
```

<a id="sym-1562328"></a>

## SButton::GetDisabledForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 176 · prototype

```
FSlateColor SButton::GetDisabledForegroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557255)

Комментарий исходника

```
@return the Foreground color that this widget sets when this widget or any of its ancestors are disabled; unset options if the widget does not set a foreground color
```

<a id="sym-1562329"></a>

## SButton::IsPressed

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 184 · function

```
bool SButton::IsPressed() const
```

AST · строки 184–187

```
186 Возвращает bIsPressed || AppearPressedAttribute.Get()
```

<a id="sym-1562330"></a>

## SButton::Construct

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 194 · prototype

```
void SButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557201)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562331"></a>

## SButton::SetContentPadding

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 197 · prototype

```
void SButton::SetContentPadding(TAttribute<FMargin> InContentPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557239)

Комментарий исходника

```
See ContentPadding attribute
```

<a id="sym-1562332"></a>

## SButton::SetHoveredSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 200 · prototype

```
void SButton::SetHoveredSound(TOptional<FSlateSound> InHoveredSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557240)

Комментарий исходника

```
See HoveredSound attribute
```

<a id="sym-1562333"></a>

## SButton::SetPressedSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 203 · prototype

```
void SButton::SetPressedSound(TOptional<FSlateSound> InPressedSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557241)

Комментарий исходника

```
See PressedSound attribute
```

<a id="sym-1562334"></a>

## SButton::SetClickedSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 206 · prototype

```
void SButton::SetClickedSound(TOptional<FSlateSound> InClickedSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557242)

Комментарий исходника

```
See ClickedSound attribute
```

<a id="sym-1562335"></a>

## SButton::SetOnClicked

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 209 · prototype

```
void SButton::SetOnClicked(FOnClicked InOnClicked)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557243)

Комментарий исходника

```
See OnClicked event
```

<a id="sym-1562336"></a>

## SButton::SetOnHovered

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 212 · prototype

```
void SButton::SetOnHovered(FSimpleDelegate InOnHovered)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557244)

Комментарий исходника

```
Set OnHovered event
```

<a id="sym-1562337"></a>

## SButton::SetOnUnhovered

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 215 · prototype

```
void SButton::SetOnUnhovered(FSimpleDelegate InOnUnhovered)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557245)

Комментарий исходника

```
Set OnUnhovered event
```

<a id="sym-1562338"></a>

## SButton::SetOnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 218 · prototype

```
void SButton::SetOnFocusReceived(FSimpleDelegate InOnFocusReceived)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557246)

Комментарий исходника

```
Set OnFocusReceived event
```

<a id="sym-1562339"></a>

## SButton::SetOnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 221 · prototype

```
void SButton::SetOnFocusLost(FSimpleDelegate InOnFocusLost)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557247)

Комментарий исходника

```
Set OnFocusLost event
```

<a id="sym-1562340"></a>

## SButton::SetButtonStyle

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 224 · prototype

```
void SButton::SetButtonStyle(const FButtonStyle * ButtonStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557249)

Комментарий исходника

```
See ButtonStyle attribute
```

<a id="sym-1562341"></a>

## SButton::SetClickMethod

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 226 · prototype

```
void SButton::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557250)

<a id="sym-1562342"></a>

## SButton::SetTouchMethod

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 227 · prototype

```
void SButton::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557251)

<a id="sym-1562343"></a>

## SButton::SetPressMethod

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 228 · prototype

```
void SButton::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557252)

<a id="sym-1562344"></a>

## SButton::SetAllowDragDrop

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 231 · prototype

```
void SButton::SetAllowDragDrop(bool bAllowDragDrop)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557253)

Комментарий исходника

```
Set if this button can be dragged
```

<a id="sym-1562345"></a>

## SButton::SimulateClick

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 234 · prototype

```
void SButton::SimulateClick()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557254)

<a id="sym-1562346"></a>

## SButton::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 240 · prototype

```
int32 SButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557203)

Комментарий исходника

```
~ SWidget overrides
```

<a id="sym-1562347"></a>

## SButton::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 241 · prototype

```
bool SButton::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557211)

<a id="sym-1562348"></a>

## SButton::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 242 · prototype

```
void SButton::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557212)

<a id="sym-1562349"></a>

## SButton::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 243 · prototype

```
FReply SButton::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557213)

<a id="sym-1562350"></a>

## SButton::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 244 · prototype

```
FReply SButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557214)

<a id="sym-1562351"></a>

## SButton::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 245 · prototype

```
FReply SButton::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557215)

<a id="sym-1562352"></a>

## SButton::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 246 · prototype

```
FReply SButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557216)

<a id="sym-1562353"></a>

## SButton::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 247 · prototype

```
FReply SButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557217)

<a id="sym-1562354"></a>

## SButton::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 248 · prototype

```
FReply SButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557218)

<a id="sym-1562355"></a>

## SButton::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 249 · prototype

```
FReply SButton::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557219)

<a id="sym-1562356"></a>

## SButton::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 250 · prototype

```
void SButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557220)

<a id="sym-1562357"></a>

## SButton::OnDragDetected

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 251 · prototype

```
FReply SButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557221)

<a id="sym-1562358"></a>

## SButton::OnDragEnter

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 252 · prototype

```
void SButton::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557222)

<a id="sym-1562359"></a>

## SButton::OnDragLeave

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 253 · prototype

```
void SButton::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557223)

<a id="sym-1562360"></a>

## SButton::OnDragOver

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 254 · prototype

```
FReply SButton::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557224)

<a id="sym-1562361"></a>

## SButton::OnDrop

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 255 · prototype

```
FReply SButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557225)

<a id="sym-1562362"></a>

## SButton::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 256 · prototype

```
void SButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557226)

<a id="sym-1562363"></a>

## SButton::OnMouseCaptureLost

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 257 · prototype

```
void SButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557227)

<a id="sym-1562364"></a>

## SButton::IsInteractable

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 258 · prototype

```
bool SButton::IsInteractable() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557232)

<a id="sym-1562365"></a>

## SButton::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 261 · prototype

```
TSharedRef<FSlateAccessibleWidget> SButton::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557256)

<a id="sym-1562366"></a>

## SButton::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 264 · prototype

```
FVector2D SButton::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557238)

<a id="sym-1562367"></a>

## SButton::Press

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 269 · prototype

```
void SButton::Press()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557229)

Комментарий исходника

```
Press the button
```

<a id="sym-1562368"></a>

## SButton::Release

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 272 · prototype

```
void SButton::Release()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557230)

Комментарий исходника

```
Release the button
```

<a id="sym-1562369"></a>

## SButton::ExecuteOnClick

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 275 · prototype

```
FReply SButton::ExecuteOnClick()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557228)

Комментарий исходника

```
Execute the "OnClicked" delegate, and get the reply
```

<a id="sym-1562370"></a>

## SButton::GetCombinedPadding

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 278 · prototype

```
FMargin SButton::GetCombinedPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557204)

Комментарий исходника

```
@return combines the user-specified margin and the button's internal margin.
```

<a id="sym-1562371"></a>

## SButton::GetShowDisabledEffect

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 281 · prototype

```
bool SButton::GetShowDisabledEffect() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557206)

Комментарий исходника

```
@return True if the disabled effect should be shown.
```

<a id="sym-1562372"></a>

## SButton::GetClickMethodFromInputType

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 284 · prototype

```
TEnumAsByte<EButtonClickMethod::Type> SButton::GetClickMethodFromInputType(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557233)

Комментарий исходника

```
Utility function to translate other input click methods to regular ones.
```

<a id="sym-1562373"></a>

## SButton::IsPreciseTapOrClick

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 287 · prototype

```
bool SButton::IsPreciseTapOrClick(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557234)

Комментарий исходника

```
Utility function to determine if the incoming mouse event is for a precise tap or click
```

<a id="sym-1562374"></a>

## SButton::PlayPressedSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 290 · prototype

```
void SButton::PlayPressedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557235)

Комментарий исходника

```
Play the pressed sound
```

<a id="sym-1562375"></a>

## SButton::PlayClickedSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 293 · prototype

```
void SButton::PlayClickedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557236)

Комментарий исходника

```
Play the clicked sound
```

<a id="sym-1562376"></a>

## SButton::PlayHoverSound

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 296 · prototype

```
void SButton::PlayHoverSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557237)

Комментарий исходника

```
Play the hovered sound
```

<a id="sym-1562377"></a>

## SButton::SetIsFocusable

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 299 · function

```
void SButton::SetIsFocusable(bool bInIsFocusable)
```

Выполняет присваивание bIsFocusable из bInIsFocusable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в bIsFocusable значение bInIsFocusable
```

<a id="sym-1562378"></a>

## SButton::ExecuteHoverStateChanged

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 304 · prototype

```
void SButton::ExecuteHoverStateChanged(bool bPlaySound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557248)

<a id="sym-1562379"></a>

## SButton::GetBorderForegroundColorAttribute

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 308 · function

```
TSlateAttributeRef<FSlateColor> SButton::GetBorderForegroundColorAttribute() const
```

AST · строки 308–308

```
308 Возвращает TSlateAttributeRef<FSlateColor>(SharedThis(this), BorderForegroundColorAttribute)
```

<a id="sym-1562380"></a>

## SButton::GetContentPaddingAttribute

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 311 · function

```
TSlateAttributeRef<FMargin> SButton::GetContentPaddingAttribute() const
```

AST · строки 311–311

```
311 Возвращает TSlateAttributeRef<FMargin>(SharedThis(this), ContentPaddingAttribute)
```

<a id="sym-1562381"></a>

## SButton::SetAppearPressed

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 314 · function

```
void SButton::SetAppearPressed(TAttribute<bool> InValue)
```

AST · строки 314–317

```
316 Вызывает AppearPressedAttribute.Assign(*this, MoveTemp(InValue))
```

<a id="sym-1562382"></a>

## SButton::GetAppearPressedAttribute

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 320 · function

```
TSlateAttributeRef<bool> SButton::GetAppearPressedAttribute() const
```

AST · строки 320–320

```
320 Возвращает TSlateAttributeRef<bool>(SharedThis(this), AppearPressedAttribute)
```

<a id="sym-1562383"></a>

## SButton::UpdatePressStateChanged

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 323 · prototype

```
void SButton::UpdatePressStateChanged()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557231)

<a id="sym-1562384"></a>

## SButton::UpdatePadding

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 325 · prototype

```
void SButton::UpdatePadding()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557205)

<a id="sym-1562385"></a>

## SButton::UpdateShowDisabledEffect

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 326 · prototype

```
void SButton::UpdateShowDisabledEffect()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557207)

<a id="sym-1562386"></a>

## SButton::UpdateBorderImage

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 327 · prototype

```
void SButton::UpdateBorderImage()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557208)

<a id="sym-1562387"></a>

## SButton::UpdateForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 328 · prototype

```
void SButton::UpdateForegroundColor()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557209)

<a id="sym-1562388"></a>

## SButton::UpdateDisabledForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SButton.h, строка 329 · prototype

```
void SButton::UpdateDisabledForegroundColor()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557210)

<a id="sym-1562389"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 23 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCheckStateChanged,ECheckBoxState)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckStateChanged,ECheckBoxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562390"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 28 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1562391"></a>

## SCheckBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 39 · function

```
SCheckBox::SLATE_BEGIN_ARGS(SCheckBox)
```

AST · строки 39–68

```
40 Инициализирует — : _Content() , _Style( &FCoreStyle::Get().GetWidgetStyle< FCheckBoxStyle >("Checkbox") ) , _Type() , _OnCheckStateChanged() , _IsChecked( ECheckBoxState::Unchecked ) , _HAlign( HAlign_Fill ) , _CheckBoxImageVAlign( VAlign_Center ) , _CheckBoxContentUsesAutoWidth(true) , _Padding() , _ClickMethod( EButtonClickMethod::DownAndUp ) , _TouchMethod(EButtonTouchMethod::DownAndUp) , _PressMethod(EButtonPressMethod::DownAndUp) , _ForegroundColor(FSlateColor::UseStyle()) , _BorderBackgroundColor () , _IsFocusable( true ) , _UncheckedImage( nullptr ) , _UncheckedHoveredImage( nullptr ) , _UncheckedPressedImage( nullptr ) , _CheckedImage( nullptr ) , _CheckedHoveredImage( nullptr ) , _CheckedPressedImage( nullptr ) , _UndeterminedImage( nullptr ) , _UndeterminedHoveredImage( nullptr ) , _UndeterminedPressedImage( nullptr ) , _BackgroundImage( nullptr ) , _BackgroundHoveredImage( nullptr ) , _BackgroundPressedImage( nullptr )
67 Пустое тело функции.
```

<a id="sym-1562392"></a>

## SCheckBox::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 71 · prototype

```
SCheckBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Content to be placed next to the check box, or for a toggle button, the content to be placed inside the button
```

<a id="sym-1562393"></a>

## SCheckBox::~SCheckBox

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 167 · prototype

```
SCheckBox::~SCheckBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557259)

<a id="sym-1562394"></a>

## SCheckBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 174 · prototype

```
void SCheckBox::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562395"></a>

## SCheckBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 177 · prototype

```
bool SCheckBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557261)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1562396"></a>

## SCheckBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 178 · prototype

```
FReply SCheckBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557262)

<a id="sym-1562397"></a>

## SCheckBox::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 179 · prototype

```
FReply SCheckBox::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557263)

<a id="sym-1562398"></a>

## SCheckBox::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 180 · prototype

```
FReply SCheckBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557264)

<a id="sym-1562399"></a>

## SCheckBox::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 181 · prototype

```
FReply SCheckBox::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557265)

<a id="sym-1562400"></a>

## SCheckBox::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 182 · prototype

```
FReply SCheckBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557266)

<a id="sym-1562401"></a>

## SCheckBox::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 183 · prototype

```
void SCheckBox::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557267)

<a id="sym-1562402"></a>

## SCheckBox::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 184 · prototype

```
void SCheckBox::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557268)

<a id="sym-1562403"></a>

## SCheckBox::IsInteractable

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 185 · prototype

```
bool SCheckBox::IsInteractable() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557269)

<a id="sym-1562404"></a>

## SCheckBox::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 187 · prototype

```
TSharedRef<FSlateAccessibleWidget> SCheckBox::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557320)

<a id="sym-1562405"></a>

## SCheckBox::IsChecked

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 196 · function

```
bool SCheckBox::IsChecked() const
```

AST · строки 196–199

```
198 Возвращает ( GetCheckedState() == ECheckBoxState::Checked )
```

<a id="sym-1562406"></a>

## SCheckBox::GetCheckedState

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 202 · prototype

```
ECheckBoxState SCheckBox::GetCheckedState() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557273)

Комментарий исходника

```
@return The current checked state of the checkbox.
```

<a id="sym-1562407"></a>

## SCheckBox::IsPressed

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 209 · function

```
bool SCheckBox::IsPressed() const
```

AST · строки 209–212

```
211 Возвращает bIsPressed
```

<a id="sym-1562408"></a>

## SCheckBox::ToggleCheckedState

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 217 · prototype

```
void SCheckBox::ToggleCheckedState()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557274)

Комментарий исходника

```
Toggles the checked state for this check box, fire events as needed
```

<a id="sym-1562409"></a>

## SCheckBox::SetIsChecked

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 220 · prototype

```
void SCheckBox::SetIsChecked(TAttribute<ECheckBoxState> InIsChecked)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557275)

Комментарий исходника

```
See the IsChecked attribute
```

<a id="sym-1562410"></a>

## SCheckBox::SetContent

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 223 · prototype

```
void SCheckBox::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557281)

Комментарий исходника

```
See the Content slot
```

<a id="sym-1562411"></a>

## SCheckBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 226 · prototype

```
void SCheckBox::SetStyle(const FCheckBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557282)

Комментарий исходника

```
See the Style attribute
```

<a id="sym-1562412"></a>

## SCheckBox::SetUncheckedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 229 · prototype

```
void SCheckBox::SetUncheckedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557283)

Комментарий исходника

```
See the UncheckedImage attribute
```

<a id="sym-1562413"></a>

## SCheckBox::SetUncheckedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 231 · prototype

```
void SCheckBox::SetUncheckedHoveredImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557284)

Комментарий исходника

```
See the UncheckedHoveredImage attribute
```

<a id="sym-1562414"></a>

## SCheckBox::SetUncheckedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 233 · prototype

```
void SCheckBox::SetUncheckedPressedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557285)

Комментарий исходника

```
See the UncheckedPressedImage attribute
```

<a id="sym-1562415"></a>

## SCheckBox::SetCheckedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 236 · prototype

```
void SCheckBox::SetCheckedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557286)

Комментарий исходника

```
See the CheckedImage attribute
```

<a id="sym-1562416"></a>

## SCheckBox::SetCheckedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 238 · prototype

```
void SCheckBox::SetCheckedHoveredImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557287)

Комментарий исходника

```
See the CheckedHoveredImage attribute
```

<a id="sym-1562417"></a>

## SCheckBox::SetCheckedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 240 · prototype

```
void SCheckBox::SetCheckedPressedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557288)

Комментарий исходника

```
See the CheckedPressedImage attribute
```

<a id="sym-1562418"></a>

## SCheckBox::SetUndeterminedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 243 · prototype

```
void SCheckBox::SetUndeterminedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557289)

Комментарий исходника

```
See the UndeterminedImage attribute
```

<a id="sym-1562419"></a>

## SCheckBox::SetUndeterminedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 245 · prototype

```
void SCheckBox::SetUndeterminedHoveredImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557290)

Комментарий исходника

```
See the UndeterminedHoveredImage attribute
```

<a id="sym-1562420"></a>

## SCheckBox::SetUndeterminedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 247 · prototype

```
void SCheckBox::SetUndeterminedPressedImage(const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557291)

Комментарий исходника

```
See the UndeterminedPressedImage attribute
```

<a id="sym-1562421"></a>

## SCheckBox::SetClickMethod

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 249 · prototype

```
void SCheckBox::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557317)

<a id="sym-1562422"></a>

## SCheckBox::SetTouchMethod

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 250 · prototype

```
void SCheckBox::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557318)

<a id="sym-1562423"></a>

## SCheckBox::SetPressMethod

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 251 · prototype

```
void SCheckBox::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557319)

<a id="sym-1562424"></a>

## SCheckBox::BuildCheckBox

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 256 · prototype

```
void SCheckBox::BuildCheckBox(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557292)

Комментарий исходника

```
Rebuilds the checkbox based on the current ESlateCheckBoxType
```

<a id="sym-1562425"></a>

## SCheckBox::OnGetPadding

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 259 · prototype

```
FMargin SCheckBox::OnGetPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557293)

Комментарий исходника

```
Attribute getter for the padding
```

<a id="sym-1562426"></a>

## SCheckBox::OnGetBorderBackgroundColor

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 261 · prototype

```
FSlateColor SCheckBox::OnGetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557294)

Комментарий исходника

```
Attribute getter for the border background color
```

<a id="sym-1562427"></a>

## SCheckBox::OnGetCheckBoxType

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 263 · prototype

```
ESlateCheckBoxType::Type SCheckBox::OnGetCheckBoxType() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557295)

Комментарий исходника

```
Attribute getter for the checkbox type
```

<a id="sym-1562428"></a>

## SCheckBox::OnGetCheckImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 269 · prototype

```
const FSlateBrush * SCheckBox::OnGetCheckImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557271)

Комментарий исходника

```
Gets the check image to display for the current state of the check box
@return	The name of the image to display
```

<a id="sym-1562429"></a>

## SCheckBox::GetUncheckedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 271 · prototype

```
const FSlateBrush * SCheckBox::GetUncheckedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557296)

<a id="sym-1562430"></a>

## SCheckBox::GetUncheckedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 272 · prototype

```
const FSlateBrush * SCheckBox::GetUncheckedHoveredImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557297)

<a id="sym-1562431"></a>

## SCheckBox::GetUncheckedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 273 · prototype

```
const FSlateBrush * SCheckBox::GetUncheckedPressedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557298)

<a id="sym-1562432"></a>

## SCheckBox::GetCheckedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 275 · prototype

```
const FSlateBrush * SCheckBox::GetCheckedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557299)

<a id="sym-1562433"></a>

## SCheckBox::GetCheckedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 276 · prototype

```
const FSlateBrush * SCheckBox::GetCheckedHoveredImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557300)

<a id="sym-1562434"></a>

## SCheckBox::GetCheckedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 277 · prototype

```
const FSlateBrush * SCheckBox::GetCheckedPressedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557301)

<a id="sym-1562435"></a>

## SCheckBox::GetUndeterminedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 279 · prototype

```
const FSlateBrush * SCheckBox::GetUndeterminedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557302)

<a id="sym-1562436"></a>

## SCheckBox::GetUndeterminedHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 280 · prototype

```
const FSlateBrush * SCheckBox::GetUndeterminedHoveredImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557303)

<a id="sym-1562437"></a>

## SCheckBox::GetUndeterminedPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 281 · prototype

```
const FSlateBrush * SCheckBox::GetUndeterminedPressedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557304)

<a id="sym-1562438"></a>

## SCheckBox::OnGetBackgroundImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 284 · prototype

```
const FSlateBrush * SCheckBox::OnGetBackgroundImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557272)

Комментарий исходника

```
Attribute getter for the background image
```

<a id="sym-1562439"></a>

## SCheckBox::GetBackgroundImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 286 · prototype

```
const FSlateBrush * SCheckBox::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557305)

<a id="sym-1562440"></a>

## SCheckBox::GetBackgroundHoveredImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 287 · prototype

```
const FSlateBrush * SCheckBox::GetBackgroundHoveredImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557306)

<a id="sym-1562441"></a>

## SCheckBox::GetBackgroundPressedImage

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 288 · prototype

```
const FSlateBrush * SCheckBox::GetBackgroundPressedImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557307)

<a id="sym-1562442"></a>

## SCheckBox::SetPaddingOverride

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 291 · prototype

```
void SCheckBox::SetPaddingOverride(TAttribute<FMargin> InPaddingOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557308)

<a id="sym-1562443"></a>

## SCheckBox::GetPaddingOverrideAttribute

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 292 · function

```
TSlateAttributeRef<FMargin> SCheckBox::GetPaddingOverrideAttribute() const
```

AST · строки 292–295

```
294 Возвращает TSlateAttributeRef<FMargin>{SharedThis(this), PaddingOverrideAttribute}
```

<a id="sym-1562444"></a>

## SCheckBox::SetForegroundColorOverride

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 297 · prototype

```
void SCheckBox::SetForegroundColorOverride(TAttribute<FSlateColor> InForegroundColorOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557309)

<a id="sym-1562445"></a>

## SCheckBox::GetForegroundColorOverrideAttribute

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 298 · function

```
TSlateAttributeRef<FSlateColor> SCheckBox::GetForegroundColorOverrideAttribute() const
```

AST · строки 298–301

```
300 Возвращает TSlateAttributeRef<FSlateColor>{SharedThis(this), ForegroundColorOverrideAttribute}
```

<a id="sym-1562446"></a>

## SCheckBox::SetBorderBackgroundColorOverride

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 303 · prototype

```
void SCheckBox::SetBorderBackgroundColorOverride(TAttribute<FSlateColor> InBorderBackgroundColorOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557310)

<a id="sym-1562447"></a>

## SCheckBox::GetBorderBackgroundColorOverrideAttribute

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 304 · function

```
TSlateAttributeRef<FSlateColor> SCheckBox::GetBorderBackgroundColorOverrideAttribute() const
```

AST · строки 304–307

```
306 Возвращает TSlateAttributeRef<FSlateColor>{SharedThis(this), BorderBackgroundColorOverrideAttribute}
```

<a id="sym-1562448"></a>

## SCheckBox::SetHoveredSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 310 · prototype

```
void SCheckBox::SetHoveredSound(TOptional<FSlateSound> InHoveredSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557311)

Комментарий исходника

```
The Sound to play when the check box is hovered
```

<a id="sym-1562449"></a>

## SCheckBox::GetHoveredSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 311 · prototype

```
FSlateSound SCheckBox::GetHoveredSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557312)

<a id="sym-1562450"></a>

## SCheckBox::SetCheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 314 · prototype

```
void SCheckBox::SetCheckedSound(TOptional<FSlateSound> InCheckedSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557313)

Комментарий исходника

```
The Sound to play when the check box is checked
```

<a id="sym-1562451"></a>

## SCheckBox::GetCheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 315 · prototype

```
FSlateSound SCheckBox::GetCheckedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557314)

<a id="sym-1562452"></a>

## SCheckBox::SetUncheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 318 · prototype

```
void SCheckBox::SetUncheckedSound(TOptional<FSlateSound> InUncheckedSound)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557315)

Комментарий исходника

```
The Sound to play when the check box is unchecked
```

<a id="sym-1562453"></a>

## SCheckBox::GetUncheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 319 · prototype

```
FSlateSound SCheckBox::GetUncheckedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557316)

<a id="sym-1562454"></a>

## SCheckBox::GetForegroundColorInternal

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 326 · prototype

```
FSlateColor SCheckBox::GetForegroundColorInternal() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557270)

Комментарий исходника

```
Returns the Foreground Color of this widget.
Used to avoid overriding SCompoundWidget::GetForegroundColor for invalidation to work properly.
```

<a id="sym-1562455"></a>

## SCheckBox::PlayCheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 405 · prototype

```
void SCheckBox::PlayCheckedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557278)

Комментарий исходника

```
Play the checked sound
```

<a id="sym-1562456"></a>

## SCheckBox::PlayUncheckedSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 408 · prototype

```
void SCheckBox::PlayUncheckedSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557279)

Комментарий исходника

```
Play the unchecked sound
```

<a id="sym-1562457"></a>

## SCheckBox::PlayHoverSound

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 411 · prototype

```
void SCheckBox::PlayHoverSound() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557280)

Комментарий исходника

```
Play the hovered sound
```

<a id="sym-1562458"></a>

## SCheckBox::GetClickMethodFromInputType

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 414 · prototype

```
TEnumAsByte<EButtonClickMethod::Type> SCheckBox::GetClickMethodFromInputType(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557276)

Комментарий исходника

```
Utility function to translate other input click methods to regular ones.
```

<a id="sym-1562459"></a>

## SCheckBox::IsPreciseTapOrClick

Source/Runtime/Slate/Public/Widgets/Input/SCheckBox.h, строка 417 · prototype

```
bool SCheckBox::IsPreciseTapOrClick(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557277)

Комментарий исходника

```
Utility function to determine if the incoming mouse event is for a precise tap or click
```

<a id="sym-1562460"></a>

## SComboRow::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 45 · function

```
SComboRow::SLATE_BEGIN_ARGS(SComboRow)
```

AST · строки 45–49

```
46 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _Content() , _Padding(FMargin(0))
49 Пустое тело функции.
```

<a id="sym-1562461"></a>

## SComboRow::Construct

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 60 · function

```
void SComboRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST с фрагментами · строки 60–73

```
62 Фрагмент с неоднозначным синтаксисом — STableRow< OptionType >::Construct( typename STableRow<OptionType>::FArguments() .Style(InArgs._Style) .Padding(InArgs._Padding) .bAllowPreselectedItemActivation(SlateComboRow::bMouseButtonHandlingV2) .Content() [ InArgs._Content.Widget ] , InOwnerTable )
72 Операция — ;
```

<a id="sym-1562462"></a>

## SComboRow::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 76 · function

```
FReply SComboRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–96

```
78 Если (!STableRow<OptionType>::bAllowPreselectedItemActivation)
80   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
82     Объявляет — TSharedPtr< ITypedTableView<OptionType> > OwnerWidget = this->OwnerTablePtr.Pin();
84     Объявляет — const TObjectPtrWrapTypeOf<OptionType>* MyItem = OwnerWidget->Private_ItemFromWidget( this );
85     Объявляет — const bool bIsSelected = OwnerWidget->Private_IsItemSelected( *MyItem );
87     Если (bIsSelected)
90       Вызывает OwnerWidget->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
91       Возвращает FReply::Handled()
95 Возвращает STableRow<OptionType>::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1562463"></a>

## SComboBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 117 · function

```
SComboBox::SLATE_BEGIN_ARGS(SComboBox)
```

AST · строки 117–134

```
118 Инициализирует — : _Content() , _ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox")) , _ButtonStyle(nullptr) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle< FTableRowStyle >("ComboBox.Row")) , _ScrollBarStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _ForegroundColor(FSlateColor::UseStyle()) , _OnSelectionChanged() , _OnGenerateWidget() , _InitiallySelectedItem(ListTypeTraits::MakeNullPtr()) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow( true ) , _EnableGamepadNavigationMode(false) , _IsFocusable( true ) , _ReselectionTriggersOnSelectionChanged(false)
134 Пустое тело функции.
```

<a id="sym-1562464"></a>

## SComboBox::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 137 · function

```
SComboBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 137–288

```
205 Вызывает check(InArgs._ComboBoxStyle)
207 Записывает в ItemStyle значение InArgs._ItemStyle
208 Записывает в ComboBoxStyle значение InArgs._ComboBoxStyle
209 Записывает в MenuRowPadding значение ComboBoxStyle->MenuRowPadding
212 Объявляет — const FComboButtonStyle& OurComboButtonStyle = ComboBoxStyle->ComboButtonStyle;
213 Объявляет — const FButtonStyle* const OurButtonStyle = InArgs._ButtonStyle ? InArgs._ButtonStyle : &OurComboButtonStyle.ButtonStyle;
214 Записывает в PressedSound значение InArgs._PressedSoundOverride.Get(ComboBoxStyle->PressedSlateSound)
215 Записывает в SelectionChangeSound значение InArgs._SelectionChangeSoundOverride.Get(ComboBoxStyle->SelectionChangeSlateSound)
217 Записывает в this->OnComboBoxOpening значение InArgs._OnComboBoxOpening
218 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
219 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
220 Записывает в this->EnableGamepadNavigationMode значение InArgs._EnableGamepadNavigationMode
221 Записывает в this->bControllerInputCaptured значение false
222 Записывает в this->bReselectionTriggersOnSelectionChanged значение InArgs._ReselectionTriggersOnSelectionChanged
224 Записывает в CustomScrollbar значение InArgs._CustomScrollbar
226 Записывает в ComboBoxMenuContent значение SNew(SBox) .MaxDesiredHeight(InArgs._MaxListHeight) [ SAssignNew(this->ComboListView, SComboListType) .ListItemsSource(InArgs.GetOptionsSource()) .OnGenerateRow(this, &SComboBox< OptionType >::GenerateMenuItemRow) .OnSelectionChanged(this, &SComboBox< OptionType >::OnSelectionChanged_Internal) .OnKeyDownHandler(this, &SComboBox< OptionType >::OnKeyDownHandler) .SelectionMode(ESelectionMode::Single) .ScrollBarStyle(InArgs._ScrollBarStyle) .ExternalScrollbar(InArgs._CustomScrollbar) ]
242 Вызывает ComboListView->EnableToolTipForceField(true)
245 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
246 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
248   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SComboBox", "ContentWarning", "No Content Provided")) .ColorAndOpacity( FLinearColor::Red)
254 Вызывает SComboButton::Construct( SComboButton::FArguments() .ComboButtonStyle(&OurComboButtonStyle) .ButtonStyle(OurButtonStyle) .Method( InArgs._Method ) .ButtonContent() [ ButtonContent.ToSharedRef() ] .MenuContent() [ ComboBoxMenuContent.ToSharedRef() ] .HasDownArrow( InArgs._HasDownArrow ) .ContentPadding( InArgs._ContentPadding ) .ForegroundColor( InArgs._ForegroundColor ) .OnMenuOpenChanged(this, &SComboBox< OptionType >::OnMenuOpenChanged) .IsFocusable(InArgs._IsFocusable) .CollapseMenuOnParentFocus(InArgs._CollapseMenuOnParentFocus) )
273 Вызывает SetMenuContentWidgetToFocus(ComboListView)
275 Записывает в bShowMenuBackground значение false
279 Записывает в SelectedItem значение InArgs._InitiallySelectedItem
280 Если ( TListTypeTraits<OptionType>::IsPtrValid( SelectedItem ) )
282   Объявляет — OptionType ValidatedItem = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(SelectedItem);
283   Вызывает ComboListView->Private_SetItemSelection(ValidatedItem, true)
284   Вызывает ComboListView->RequestScrollIntoView(ValidatedItem, 0)
287 Вызывает ComboListView->SetBackgroundBrush(FStyleDefaults::GetNoBrush())
```

<a id="sym-1562465"></a>

## SComboBox::SComboBox

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 290 · function

```
SComboBox::SComboBox()
```

AST · строки 290–296

```
292 Ветка препроцессора — #if WITH_ACCESSIBILITY
293   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
294   Записывает в bCanChildrenBeAccessible значение true
```

<a id="sym-1562466"></a>

## SComboBox::FSlateAccessibleComboBox::FSlateAccessibleComboBox

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 312 · function

```
SComboBox::FSlateAccessibleComboBox::FSlateAccessibleComboBox(TWeakPtr<SWidget> InWidget)
```

AST · строки 312–314

```
313 Инициализирует — : FSlateAccessibleWidget(InWidget, EAccessibleWidgetType::ComboBox)
314 Пустое тело функции.
```

<a id="sym-1562467"></a>

## SComboBox::FSlateAccessibleComboBox::AsProperty

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 317 · function

```
IAccessibleProperty * SComboBox::FSlateAccessibleComboBox::AsProperty()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 317–320

```
319 Возвращает this
```

<a id="sym-1562468"></a>

## SComboBox::FSlateAccessibleComboBox::GetValue

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 324 · function

```
FString SComboBox::FSlateAccessibleComboBox::GetValue() const
```

AST · строки 324–341

```
326 Если (Widget.IsValid())
328   Объявляет — TSharedPtr<SComboBox<OptionType>> ComboBox = StaticCastSharedPtr<SComboBox<OptionType>>(Widget.Pin());
329   Если (TListTypeTraits<OptionType>::IsPtrValid(ComboBox->SelectedItem))
331     Объявляет — OptionType SelectedOption = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(ComboBox->SelectedItem);
332     Объявляет — TSharedPtr<ITableRow> SelectedTableRow = ComboBox->ComboListView->WidgetFromItem(SelectedOption);
333     Если (SelectedTableRow.IsValid())
335       Объявляет — TSharedRef<SWidget> TableRowWidget = SelectedTableRow->AsWidget();
336       Возвращает TableRowWidget->GetAccessibleText().ToString()
340 Возвращает FText::GetEmpty().ToString()
```

<a id="sym-1562469"></a>

## SComboBox::FSlateAccessibleComboBox::GetValueAsVariant

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 343 · function

```
FVariant SComboBox::FSlateAccessibleComboBox::GetValueAsVariant() const
```

AST · строки 343–346

```
345 Возвращает FVariant(GetValue())
```

<a id="sym-1562470"></a>

## SComboBox::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 351 · function

```
TSharedRef<FSlateAccessibleWidget> SComboBox::CreateAccessibleWidget()
```

AST · строки 351–354

```
353 Возвращает MakeShareable<FSlateAccessibleWidget>(new SComboBox<OptionType>::FSlateAccessibleComboBox(SharedThis(this)))
```

<a id="sym-1562471"></a>

## SComboBox::GetDefaultAccessibleText

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 356 · function

```
TOptional<FText> SComboBox::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

AST · строки 356–363

```
361 Объявляет — static FString Name("Combo Box");
362 Возвращает FText::FromString(Name)
```

<a id="sym-1562472"></a>

## SComboBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 366 · function

```
void SComboBox::ClearSelection()
```

Передаёт управление ComboListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает ComboListView->ClearSelection()
```

<a id="sym-1562473"></a>

## SComboBox::SetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 371 · function

```
void SComboBox::SetSelectedItem(NullableOptionType InSelectedItem)
```

AST · строки 371–382

```
373 Если (TListTypeTraits<OptionType>::IsPtrValid(InSelectedItem))
375   Объявляет — OptionType InSelected = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(InSelectedItem);
376   Вызывает ComboListView->SetSelection(InSelected)
378 Иначе
380   Вызывает ComboListView->ClearSelection()
```

<a id="sym-1562474"></a>

## SComboBox::SetEnableGamepadNavigationMode

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 384 · function

```
void SComboBox::SetEnableGamepadNavigationMode(bool InEnableGamepadNavigationMode)
```

Выполняет присваивание this->EnableGamepadNavigationMode из InEnableGamepadNavigationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в this->EnableGamepadNavigationMode значение InEnableGamepadNavigationMode
```

<a id="sym-1562475"></a>

## SComboBox::SetMaxHeight

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 389 · function

```
void SComboBox::SetMaxHeight(float InMaxHeight)
```

Передаёт управление ComboBoxMenuContent->SetMaxDesiredHeight с аргументами InMaxHeight. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает ComboBoxMenuContent->SetMaxDesiredHeight(InMaxHeight)
```

<a id="sym-1562476"></a>

## SComboBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 394 · function

```
void SComboBox::SetStyle(const FComboBoxStyle * InStyle)
```

AST · строки 394–401

```
396 Если (ComboBoxStyle != InStyle)
398   Записывает в ComboBoxStyle значение InStyle
399   Вызывает InvalidateStyle()
```

<a id="sym-1562477"></a>

## SComboBox::InvalidateStyle

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 403 · function

```
void SComboBox::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1562478"></a>

## SComboBox::SetItemStyle

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 408 · function

```
void SComboBox::SetItemStyle(const FTableRowStyle * InItemStyle)
```

AST · строки 408–415

```
410 Если (ItemStyle != InItemStyle)
412   Записывает в ItemStyle значение InItemStyle
413   Вызывает InvalidateItemStyle()
```

<a id="sym-1562479"></a>

## SComboBox::InvalidateItemStyle

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 417 · function

```
void SComboBox::InvalidateItemStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1562480"></a>

## SComboBox::GetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 423 · function

```
NullableOptionType SComboBox::GetSelectedItem()
```

AST · строки 423–426

```
425 Возвращает SelectedItem
```

<a id="sym-1562481"></a>

## SComboBox::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 429 · function

```
void SComboBox::SetItemsSource(const TArray<OptionType> * InListItemsSource)
```

Передаёт управление ComboListView->SetItemsSource с аргументами InListItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает ComboListView->SetItemsSource(InListItemsSource)
```

<a id="sym-1562482"></a>

## SComboBox::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 435 · function

```
void SComboBox::SetItemsSource(TSharedRef<::UE::Slate::Containers::TObservableArray<OptionType>> InListItemsSource)
```

Передаёт управление ComboListView->SetItemsSource с аргументами InListItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает ComboListView->SetItemsSource(InListItemsSource)
```

<a id="sym-1562483"></a>

## SComboBox::ClearItemsSource

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 441 · function

```
void SComboBox::ClearItemsSource()
```

Передаёт управление ComboListView->ClearItemsSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает ComboListView->ClearItemsSource()
```

<a id="sym-1562484"></a>

## SComboBox::RefreshOptions

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 451 · function

```
void SComboBox::RefreshOptions()
```

Передаёт управление ComboListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-1562485"></a>

## SComboBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 458 · function

```
FReply SComboBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 458–555

```
460 Если (IsInteractable())
462   Объявляет — const EUINavigationAction NavAction = FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent);
463   Объявляет — const EUINavigation NavDirection = FSlateApplication::Get().GetNavigationDirectionFromKey(InKeyEvent);
464   Если (EnableGamepadNavigationMode)
468     Если (NavAction == EUINavigationAction::Accept)
470       Если (bControllerInputCaptured == false)
473         Записывает в bControllerInputCaptured значение true
474         Вызывает PlayPressedSound()
475         Вызывает OnComboBoxOpening.ExecuteIfBound()
476         Возвращает SComboButton::OnButtonClicked()
478       Иначе
481         Записывает в bControllerInputCaptured значение false
484         Объявляет — TArray<OptionType> SelectedItems = ComboListView->GetSelectedItems();
485         Если (SelectedItems.Num() > 0)
487           Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
491         Объявляет — FReply Reply = FReply::Handled();
492         Вызывает Reply.SetUserFocus(this->AsShared(), EFocusCause::SetDirectly)
493         Возвращает Reply
497     Иначе
497       Если (NavAction == EUINavigationAction::Back || InKeyEvent.GetKey() == EKeys::BackSpace)
499         Объявляет — const bool bWasInputCaptured = bControllerInputCaptured;
501         Вызывает OnMenuOpenChanged(false)
502         Если (bWasInputCaptured)
504           Возвращает FReply::Handled()
507       Иначе
509         Если (bControllerInputCaptured)
511           Возвращает FReply::Handled()
515   Иначе
517     Если (NavDirection == EUINavigation::Up)
519       Объявляет — NullableOptionType NullableSelected = GetSelectedItem();
520       Если (TListTypeTraits<OptionType>::IsPtrValid(NullableSelected))
522         Объявляет — OptionType ActuallySelected = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(NullableSelected);
523         Объявляет — const TArrayView<const OptionType> OptionsSource = ComboListView->GetItems();
524         Объявляет — const int32 SelectionIndex = OptionsSource.Find(ActuallySelected);
525         Если (SelectionIndex >= 1)
528           Вызывает SetSelectedItem(OptionsSource[SelectionIndex - 1])
532       Возвращает FReply::Handled()
534     Иначе
534       Если (NavDirection == EUINavigation::Down)
536         Объявляет — NullableOptionType NullableSelected = GetSelectedItem();
537         Если (TListTypeTraits<OptionType>::IsPtrValid(NullableSelected))
539           Объявляет — OptionType ActuallySelected = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(NullableSelected);
540           Объявляет — const TArrayView<const OptionType> OptionsSource = ComboListView->GetItems();
541           Объявляет — const int32 SelectionIndex = OptionsSource.Find(ActuallySelected);
542           Если (SelectionIndex < OptionsSource.Num() - 1)
545             Вызывает SetSelectedItem(OptionsSource[SelectionIndex + 1])
548         Возвращает FReply::Handled()
551     Возвращает SComboButton::OnKeyDown(MyGeometry, InKeyEvent)
554 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1562486"></a>

## SComboBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 557 · function

```
bool SComboBox::SupportsKeyboardFocus() const
```

AST · строки 557–560

```
559 Возвращает bIsFocusable
```

<a id="sym-1562487"></a>

## SComboBox::IsInteractable

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 562 · function

```
bool SComboBox::IsInteractable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает IsEnabled()
```

<a id="sym-1562488"></a>

## SComboBox::GenerateMenuItemRow

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 570 · function

```
TSharedRef<ITableRow> SComboBox::GenerateMenuItemRow(OptionType InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 570–589

```
572 Если (OnGenerateWidget.IsBound())
574   Возвращает SNew(SComboRow<OptionType>, OwnerTable) .Style(ItemStyle) .Padding(MenuRowPadding) [ OnGenerateWidget.Execute(InItem) ]
581 Иначе
583   Возвращает SNew(SComboRow<OptionType>, OwnerTable) [ SNew(STextBlock).Text(NSLOCTEXT("SlateCore", "ComboBoxMissingOnGenerateWidgetMethod", "Please provide a .OnGenerateWidget() handler.")) ]
```

<a id="sym-1562489"></a>

## SComboBox::OnMenuOpenChanged

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 592 · function

```
void SComboBox::OnMenuOpenChanged(bool bOpen)
```

AST · строки 592–618

```
594 Если (bOpen == false)
596   Записывает в bControllerInputCaptured значение false
598   Если (TListTypeTraits<OptionType>::IsPtrValid(SelectedItem))
601     Объявляет — OptionType ActuallySelected = TListTypeTraits<OptionType>::NullableItemTypeConvertToItemType(SelectedItem);
603     Вызывает ComboListView->SetSelection(ActuallySelected, ESelectInfo::OnNavigation)
604     Вызывает ComboListView->RequestScrollIntoView(ActuallySelected, 0)
608   Вызывает FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { TSharedRef<SWidget> ThisRef = this->AsShared(); if (User.IsWidgetInFocusPath(this->ComboListView)) { User.SetFocus(ThisRef); } })
```

<a id="sym-1562490"></a>

## SComboBox::OnMenuOpenChanged::__anon7114f3550102

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 609 · function

```
SComboBox::OnMenuOpenChanged::__anon7114f3550102(FSlateUser& User)
```

Лямбда AST · строки 609–615

```
608 Захват лямбды — [this]
610 Объявляет — TSharedRef<SWidget> ThisRef = this->AsShared();
611 Если (User.IsWidgetInFocusPath(this->ComboListView))
613   Вызывает User.SetFocus(ThisRef)
```

<a id="sym-1562491"></a>

## SComboBox::OnSelectionChanged_Internal

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 621 · function

```
void SComboBox::OnSelectionChanged_Internal(NullableOptionType ProposedSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 621–636

```
624 Если (SelectInfo != ESelectInfo::OnNavigation)
627   Если (bReselectionTriggersOnSelectionChanged || ProposedSelection != SelectedItem)
629     Вызывает PlaySelectionChangeSound()
630     Записывает в SelectedItem значение ProposedSelection
631     Вызывает OnSelectionChanged.ExecuteIfBound( ProposedSelection, SelectInfo )
634   Вызывает this->SetIsOpen( false )
```

<a id="sym-1562492"></a>

## SComboBox::OnButtonClicked

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 639 · function

```
FReply SComboBox::OnButtonClicked()
```

AST · строки 639–658

```
642 Если (this->IsOpen())
645   Объявляет — TArray<OptionType> SelectedItems = ComboListView->GetSelectedItems();
646   Если (SelectedItems.Num() > 0)
648     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
651 Иначе
653   Вызывает PlayPressedSound()
654   Вызывает OnComboBoxOpening.ExecuteIfBound()
657 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-1562493"></a>

## SComboBox::OnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 660 · function

```
FReply SComboBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 660–674

```
662 Если (InKeyEvent.GetKey() == EKeys::Enter)
665   Объявляет — TArray<OptionType> SelectedItems = ComboListView->GetSelectedItems();
666   Если (SelectedItems.Num() > 0)
668     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::OnKeyPress)
669     Возвращает FReply::Handled()
673 Возвращает FReply::Unhandled()
```

<a id="sym-1562494"></a>

## SComboBox::PlayPressedSound

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 678 · function

```
void SComboBox::PlayPressedSound() const
```

AST · строки 678–681

```
680 Вызывает FSlateApplication::Get().PlaySound( PressedSound )
```

<a id="sym-1562495"></a>

## SComboBox::PlaySelectionChangeSound

Source/Runtime/Slate/Public/Widgets/Input/SComboBox.h, строка 684 · function

```
void SComboBox::PlaySelectionChangeSound() const
```

AST · строки 684–687

```
686 Вызывает FSlateApplication::Get().PlaySound( SelectionChangeSound )
```

<a id="sym-1562496"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1562497"></a>

## SComboButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 34 · function

```
SComboButton::SLATE_BEGIN_ARGS(SComboButton)
```

AST · строки 34–48

```
35 Инициализирует — : _ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle< FComboButtonStyle >( "ComboButton" )) , _ButtonStyle(nullptr) , _ButtonContent() , _MenuContent() , _IsFocusable(true) , _HasDownArrow(true) , _ForegroundColor(FSlateColor::UseStyle()) , _ButtonColorAndOpacity(FLinearColor::White) , _MenuPlacement(MenuPlacement_ComboBox) , _HAlign(HAlign_Fill) , _VAlign(VAlign_Center) , _Method() , _CollapseMenuOnParentFocus(false)
48 Пустое тело функции.
```

<a id="sym-1562498"></a>

## SComboButton::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 50 · prototype

```
SComboButton::SLATE_STYLE_ARGUMENT(FComboButtonStyle,ComboButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1562499"></a>

## SComboButton::SetOnGetMenuContent

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 88 · prototype

```
void SComboButton::SetOnGetMenuContent(FOnGetContent InOnGetMenuContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557328)

Комментарий исходника

```
See the OnGetMenuContent event
```

<a id="sym-1562500"></a>

## SComboButton::Construct

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 95 · prototype

```
void SComboButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557321)

Комментарий исходника

```
Construct the widget from a declaration

@param InArgs  The declaration from which to construct
```

<a id="sym-1562501"></a>

## SComboButton::SetMenuContentWidgetToFocus

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 97 · function

```
void SComboButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidgetToFocusPtr)
```

Выполняет присваивание WidgetToFocusPtr из InWidgetToFocusPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в WidgetToFocusPtr значение InWidgetToFocusPtr
```

<a id="sym-1562502"></a>

## SComboButton::SetButtonContentPadding

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 103 · prototype

```
void SComboButton::SetButtonContentPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557329)

Комментарий исходника

```
See the padding for button content.
```

<a id="sym-1562503"></a>

## SComboButton::SetHasDownArrow

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 106 · prototype

```
void SComboButton::SetHasDownArrow(bool InHasArrowDown)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557330)

Комментарий исходника

```
add/remove the expanding arrow.
```

<a id="sym-1562504"></a>

## SComboButton::OnButtonClicked

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 112 · prototype

```
FReply SComboButton::OnButtonClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557325)

Комментарий исходника

```
Handle the button being clicked by summoning the ComboButton.
```

<a id="sym-1562505"></a>

## SComboButton::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 113 · prototype

```
FReply SComboButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557326)

<a id="sym-1562506"></a>

## SComboButton::GetFilteredToolTipText

Source/Runtime/Slate/Public/Widgets/Input/SComboButton.h, строка 122 · prototype

```
FText SComboButton::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557324)

Комментарий исходника

```
Called to query the tool tip text for this widget, but will return an empty text when the menu is already open

@param	ToolTipText	Tool tip text to display, if possible

@return	Tool tip text, or an empty text if filtered out
```

<a id="sym-1562507"></a>

## SEditableComboBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 44 · function

```
SEditableComboBox::SLATE_BEGIN_ARGS(SEditableComboBox)
```

AST · строки 44–56

```
45 Инициализирует — : _ButtonStyle( &FCoreStyle::Get().GetWidgetStyle< FButtonStyle >( "Button" ) ) , _Content() , _ContentPadding(FMargin(4.0, 2.0)) , _InitiallySelectedItem(nullptr) , _MaxListHeight(450.0f) , _IsRenameVisible(EVisibility::Visible) , _OnGetEditableText() , _OnRemoveClicked() , _OnSelectionChanged() , _OnSelectionRenamed() , _OptionsSource()
56 Пустое тело функции.
```

<a id="sym-1562508"></a>

## SEditableComboBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 96 · function

```
void SEditableComboBox::ClearSelection()
```

Передаёт управление ComboBox->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает ComboBox->ClearSelection()
```

<a id="sym-1562509"></a>

## SEditableComboBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 106 · function

```
void SEditableComboBox::Construct(const FArguments & InArgs)
```

AST · строки 106–244

```
108 Записывает в OnSelectionRenamed значение InArgs._OnSelectionRenamed
109 Записывает в OnGetEditableText значение InArgs._OnGetEditableText
111 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(this, &SEditableComboBox::HandleNormalModeBoxVisibility) + SHorizontalBox::Slot() .FillWidth(1.0) [ // combo box SAssignNew(ComboBox, SComboBox<OptionType>) .ButtonStyle(InArgs._ButtonStyle) .ContentPadding(InArgs._ContentPadding) .InitiallySelectedItem(InArgs._InitiallySelectedItem) .MaxListHeight(InArgs._MaxListHeight) .OptionsSource(InArgs._OptionsSource) .OnGenerateWidget(InArgs._OnGenerateWidget) .OnSelectionChanged(InArgs._OnSelectionChanged) .Content() [ InArgs._Content.Widget ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0) [ // rename button SNew(SButton) .ContentPadding(2.f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &SEditableComboBox::HandleRemoveRenameButtonIsEnabled) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .OnClicked(this, &SEditableComboBox::HandleRenameButtonClicked) .ToolTipText(InArgs._RenameButtonToolTip) .VAlign(VAlign_Center) .Visibility(InArgs._IsRenameVisible) .Content() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("EditableComboBox.Rename")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(this, &SEditableComboBox::HandleEditModeBoxVisibility) + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(0.0, 0.0, 0.0, 3.0) [ // text box SAssignNew(TextBox, SEditableTextBox) .OnTextCommitted(this, &SEditableComboBox::HandleTextBoxTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0) [ // accept button SNew(SButton) .ContentPadding(2.f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .OnClicked(this, &SEditableComboBox::HandleAcceptButtonClicked) .ToolTipText(LOCTEXT("AcceptButtonTooltip", "Accept")) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("EditableComboBox.Accept")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0) [ // add button SNew(SButton) .ContentPadding(2.f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &SEditableComboBox::HandleAddButtonIsEnabled) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .OnClicked(InArgs._OnAddClicked) .ToolTipText(InArgs._AddButtonToolTip) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("EditableComboBox.Add")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0) [ // remove button SNew(SButton) .ContentPadding(2.f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &SEditableComboBox::HandleRemoveRenameButtonIsEnabled) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .OnClicked(InArgs._OnRemoveClicked) .ToolTipText(InArgs._RemoveButtonToolTip) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("EditableComboBox.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1562510"></a>

## SEditableComboBox::GetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 251 · function

```
OptionType SEditableComboBox::GetSelectedItem()
```

Возвращает результат ComboBox->GetSelectedItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает ComboBox->GetSelectedItem()
```

<a id="sym-1562511"></a>

## SEditableComboBox::RefreshOptions

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 263 · function

```
void SEditableComboBox::RefreshOptions()
```

AST · строки 263–268

```
265 Вызывает EditedItem.Reset()
267 Вызывает ComboBox->RefreshOptions()
```

<a id="sym-1562512"></a>

## SEditableComboBox::SetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 275 · function

```
void SEditableComboBox::SetSelectedItem(OptionType InSelectedItem)
```

AST · строки 275–280

```
277 Вызывает EditedItem.Reset()
279 Вызывает ComboBox->SetSelectedItem(InSelectedItem)
```

<a id="sym-1562513"></a>

## SEditableComboBox::HandleAddButtonIsEnabled

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 285 · function

```
bool SEditableComboBox::HandleAddButtonIsEnabled() const
```

AST · строки 285–288

```
287 Возвращает !EditedItem.IsValid()
```

<a id="sym-1562514"></a>

## SEditableComboBox::HandleAcceptButtonClicked

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 291 · function

```
FReply SEditableComboBox::HandleAcceptButtonClicked()
```

AST · строки 291–294

```
293 Возвращает FReply::Handled().SetUserFocus(ComboBox->AsShared(), EFocusCause::Mouse)
```

<a id="sym-1562515"></a>

## SEditableComboBox::HandleEditModeBoxVisibility

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 297 · function

```
EVisibility SEditableComboBox::HandleEditModeBoxVisibility() const
```

AST · строки 297–300

```
299 Возвращает EditedItem.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1562516"></a>

## SEditableComboBox::HandleNormalModeBoxVisibility

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 303 · function

```
EVisibility SEditableComboBox::HandleNormalModeBoxVisibility() const
```

AST · строки 303–306

```
305 Возвращает EditedItem.IsValid() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1562517"></a>

## SEditableComboBox::HandleRemoveRenameButtonIsEnabled

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 309 · function

```
bool SEditableComboBox::HandleRemoveRenameButtonIsEnabled() const
```

AST · строки 309–312

```
311 Возвращает (!EditedItem.IsValid() && ComboBox->GetSelectedItem().IsValid())
```

<a id="sym-1562518"></a>

## SEditableComboBox::HandleRenameButtonClicked

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 315 · function

```
FReply SEditableComboBox::HandleRenameButtonClicked()
```

AST · строки 315–325

```
317 Если (OnGetEditableText.IsBound())
319   Записывает в EditedItem значение ComboBox->GetSelectedItem()
321   Вызывает TextBox->SetText( FText::FromString( OnGetEditableText.Execute() ))
324 Возвращает FReply::Handled().SetUserFocus(TextBox->AsShared(), EFocusCause::Mouse)
```

<a id="sym-1562519"></a>

## SEditableComboBox::HandleTextBoxTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SEditableComboBox.h, строка 328 · function

```
void SEditableComboBox::HandleTextBoxTextCommitted(const FText & CommittedText,ETextCommit::Type CommitType)
```

AST · строки 328–339

```
330 Если (EditedItem.IsValid())
332   Если (CommitType != ETextCommit::OnCleared)
334     Вызывает OnSelectionRenamed.ExecuteIfBound(TextBox->GetText(), CommitType)
337   Вызывает EditedItem.Reset()
```

<a id="sym-1562520"></a>

## SEditableLabel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 28 · function

```
SEditableLabel::SLATE_BEGIN_ARGS(SEditableLabel)
```

AST · строки 28–41

```
29 Инициализирует — : _CanEdit(true) , _EditableTextStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextStyle>("NormalEditableText")) , _Font( FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"))) , _HighlightColor() , _HighlightShape() , _HighlightText() , _MinDesiredWidth(0.0f) , _ShadowColorAndOpacity() , _ShadowOffset() , _TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _Text() , _ColorAndOpacity()
41 Пустое тело функции.
```

<a id="sym-1562521"></a>

## SEditableLabel::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 44 · function

```
SEditableLabel::SLATE_ATTRIBUTE(bool,CanEdit)
```

Границы Ctags · строки 44–85

```
85 Пустое тело функции.
```

<a id="sym-1562522"></a>

## SEditableLabel::Construct

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 90 · prototype

```
void SEditableLabel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557331)

Комментарий исходника

```
Constructs the widget.
```

<a id="sym-1562523"></a>

## SEditableLabel::EnterTextMode

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 93 · prototype

```
void SEditableLabel::EnterTextMode()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557332)

Комментарий исходника

```
Make the label switch to keyboard-based input mode.
```

<a id="sym-1562524"></a>

## SEditableLabel::ExitTextMode

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 96 · prototype

```
void SEditableLabel::ExitTextMode()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557333)

Комментарий исходника

```
Make the label switch to mouse-based input mode.
```

<a id="sym-1562525"></a>

## SEditableLabel::HasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 102 · prototype

```
bool SEditableLabel::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557334)

<a id="sym-1562526"></a>

## SEditableLabel::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 103 · prototype

```
FReply SEditableLabel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557335)

<a id="sym-1562527"></a>

## SEditableLabel::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 104 · prototype

```
FReply SEditableLabel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557336)

<a id="sym-1562528"></a>

## SEditableLabel::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 105 · prototype

```
bool SEditableLabel::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557337)

<a id="sym-1562529"></a>

## SEditableLabel::HandleEditableTextTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 109 · prototype

```
void SEditableLabel::HandleEditableTextTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557338)

<a id="sym-1562530"></a>

## SEditableLabel::HandleTextBlockDoubleClicked

Source/Runtime/Slate/Public/Widgets/Input/SEditableLabel.h, строка 110 · prototype

```
FReply SEditableLabel::HandleTextBlockDoubleClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557339)

<a id="sym-1562531"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 35 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCursorMovedWithSelection,const FTextLocation &,const FTextSelection &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCursorMovedWithSelection,const FTextLocation &,const FTextSelection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562532"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 40 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1562533"></a>

## SEditableText::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 50 · function

```
SEditableText::SLATE_BEGIN_ARGS(SEditableText)
```

AST · строки 50–82

```
51 Инициализирует — : _Text() , _HintText() , _SearchText() , _Style(&FCoreStyle::Get().GetWidgetStyle< FEditableTextStyle >("NormalEditableText")) , _Font() , _ColorAndOpacity() , _HintTextOpacity() , _BackgroundImageSelected() , _BackgroundImageComposing() , _CaretImage() , _IsReadOnly( false ) , _IsPassword( false ) , _IsCaretMovedWhenGainFocus( true ) , _SelectAllTextWhenFocused( false ) , _SelectWordOnMouseDoubleClick(true) , _RevertTextOnEscape( false ) , _ClearKeyboardFocusOnCommit(true) , _Justification(ETextJustify::Left) , _AllowContextMenu(true) , _MinDesiredWidth(0.0f) , _SelectAllTextOnCommit( false ) , _VirtualKeyboardType(EKeyboardType::Keyboard_Default) , _VirtualKeyboardOptions(FVirtualKeyboardOptions()) , _VirtualKeyboardTrigger(EVirtualKeyboardTrigger::OnFocusByPointer) , _VirtualKeyboardDismissAction(EVirtualKeyboardDismissAction::TextChangeOnDismiss) , _TextShapingMethod() , _TextFlowDirection() , _OverflowPolicy() , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
81 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1562534"></a>

## SEditableText::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 85 · prototype

```
SEditableText::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets the text content for this editable text widget
```

<a id="sym-1562535"></a>

## SEditableText::Construct

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 218 · prototype

```
void SEditableText::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557344)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562536"></a>

## SEditableText::SetText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 225 · prototype

```
void SEditableText::SetText(TAttribute<FText> InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557346)

Комментарий исходника

```
Sets the text currently being edited 

@param  InNewText  The new text
```

<a id="sym-1562537"></a>

## SEditableText::GetText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 232 · prototype

```
FText SEditableText::GetText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557347)

Комментарий исходника

```
Returns the text string

@return  Text string
```

<a id="sym-1562538"></a>

## SEditableText::SetEditableText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 242 · prototype

```
bool SEditableText::SetEditableText(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557348)

Комментарий исходника

```
Sets the text currently being edited
Note: Doesn't override the bound Text attribute, nor does it call OnTextChanged

@param InNewText	The new editable text

@return true if the text was updated, false if the text was already up-to-date
```

<a id="sym-1562539"></a>

## SEditableText::SetHintText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 245 · prototype

```
void SEditableText::SetHintText(TAttribute<FText> InHintText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557375)

Комментарий исходника

```
See the HintText attribute
```

<a id="sym-1562540"></a>

## SEditableText::GetHintText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 248 · prototype

```
FText SEditableText::GetHintText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557376)

Комментарий исходника

```
Get the text that appears when there is no text in the text box
```

<a id="sym-1562541"></a>

## SEditableText::SetHintTextOpacity

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 251 · prototype

```
void SEditableText::SetHintTextOpacity(TAttribute<float> InHintTextOpacity)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557377)

Комментарий исходника

```
Sets the hint text opacity
```

<a id="sym-1562542"></a>

## SEditableText::GetHintTextOpacity

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 254 · prototype

```
float SEditableText::GetHintTextOpacity() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557378)

Комментарий исходника

```
Get the hint text opacity
```

<a id="sym-1562543"></a>

## SEditableText::SetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 257 · prototype

```
void SEditableText::SetSearchText(TAttribute<FText> InSearchText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557379)

Комментарий исходника

```
Set the text that is currently being searched for (if any)
```

<a id="sym-1562544"></a>

## SEditableText::GetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 260 · prototype

```
FText SEditableText::GetSearchText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557380)

Комментарий исходника

```
Get the text that is currently being searched for (if any)
```

<a id="sym-1562545"></a>

## SEditableText::SetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 263 · prototype

```
void SEditableText::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557381)

Комментарий исходника

```
See the IsReadOnly attribute
```

<a id="sym-1562546"></a>

## SEditableText::SetIsPassword

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 266 · prototype

```
void SEditableText::SetIsPassword(TAttribute<bool> InIsPassword)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557382)

Комментарий исходника

```
See the IsPassword attribute
```

<a id="sym-1562547"></a>

## SEditableText::SetColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 269 · prototype

```
void SEditableText::SetColorAndOpacity(TAttribute<FSlateColor> Color)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557383)

Комментарий исходника

```
See the ColorAndOpacity attribute
```

<a id="sym-1562548"></a>

## SEditableText::SetBackgroundImageSelected

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 272 · prototype

```
void SEditableText::SetBackgroundImageSelected(TAttribute<const FSlateBrush * > InBackgroundImageSelected)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557384)

Комментарий исходника

```
See the BackgroundImageSelected attribute
```

<a id="sym-1562549"></a>

## SEditableText::SetAllowContextMenu

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 275 · prototype

```
void SEditableText::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557393)

Комментарий исходника

```
See the AllowContextMenu attribute
```

<a id="sym-1562550"></a>

## SEditableText::SetEnableIntegratedKeyboard

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 278 · prototype

```
void SEditableText::SetEnableIntegratedKeyboard(TAttribute<bool> InEnableIntegratedKeyboard)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557394)

Комментарий исходника

```
See the EnableIntegratedKeyboard attribute
```

<a id="sym-1562551"></a>

## SEditableText::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 281 · prototype

```
void SEditableText::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557395)

Комментарий исходника

```
Set the VirtualKeyboardDismissAction attribute
```

<a id="sym-1562552"></a>

## SEditableText::SetFont

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 288 · prototype

```
void SEditableText::SetFont(TAttribute<FSlateFontInfo> InNewFont)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557349)

Комментарий исходника

```
Sets the font used to draw the text

@param  InNewFont	The new font to use
```

<a id="sym-1562553"></a>

## SEditableText::GetFont

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 291 · prototype

```
FSlateFontInfo SEditableText::GetFont() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557350)

Комментарий исходника

```
Gets the font used to draw the text.
```

<a id="sym-1562554"></a>

## SEditableText::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 298 · prototype

```
void SEditableText::SetTextStyle(const FEditableTextStyle & InNewTextStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557351)

Комментарий исходника

```
Sets the text style used to draw the text

@param  InNewTextStyle	The new text style to use
```

<a id="sym-1562555"></a>

## SEditableText::SetTextBlockStyle

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 306 · prototype

```
void SEditableText::SetTextBlockStyle(const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557352)

Комментарий исходника

```
Sets the text block style used to draw the text

@param  InTextStyle	The new text block style to use
```

<a id="sym-1562556"></a>

## SEditableText::SetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 313 · prototype

```
void SEditableText::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557385)

Комментарий исходника

```
Sets the minimum width that a text block should be.

@param  InMinDesiredWidth	The minimum width
```

<a id="sym-1562557"></a>

## SEditableText::SetIsCaretMovedWhenGainFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 320 · prototype

```
void SEditableText::SetIsCaretMovedWhenGainFocus(TAttribute<bool> InIsCaretMovedWhenGainFocus)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557386)

Комментарий исходника

```
Workaround as we loose focus when the auto completion closes.

@param  InIsCaretMovedWhenGainFocus	Workaround
```

<a id="sym-1562558"></a>

## SEditableText::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 327 · prototype

```
void SEditableText::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557387)

Комментарий исходника

```
Sets whether to select all text when the user clicks to give focus on the widget

@param  InSelectAllTextWhenFocused	Select all text when the user clicks?
```

<a id="sym-1562559"></a>

## SEditableText::SetRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 334 · prototype

```
void SEditableText::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557388)

Комментарий исходника

```
Sets whether to allow the user to back out of changes when they press the escape key

@param  InRevertTextOnEscape			Allow the user to back out of changes?
```

<a id="sym-1562560"></a>

## SEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 341 · prototype

```
void SEditableText::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557389)

Комментарий исходника

```
Sets whether to clear keyboard focus when pressing enter to commit changes

@param  InClearKeyboardFocusOnCommit		Clear keyboard focus when pressing enter?
```

<a id="sym-1562561"></a>

## SEditableText::SetSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 348 · prototype

```
void SEditableText::SetSelectAllTextOnCommit(TAttribute<bool> InSelectAllTextOnCommit)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557390)

Комментарий исходника

```
Sets whether to select all text when pressing enter to commit changes

@param  InSelectAllTextOnCommit		Select all text when pressing enter?
```

<a id="sym-1562562"></a>

## SEditableText::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 355 · prototype

```
void SEditableText::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557391)

Комментарий исходника

```
Sets whether to select word on the mouse double click

@param  InSelectWordOnMouseDoubleClick		Select word on the mouse double click
```

<a id="sym-1562563"></a>

## SEditableText::SetJustification

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 358 · prototype

```
void SEditableText::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557392)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1562564"></a>

## SEditableText::SetOnKeyCharHandler

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 365 · function

```
void SEditableText::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

AST · строки 365–368

```
367 Записывает в OnKeyCharHandler значение MoveTemp(InOnKeyCharHandler)
```

<a id="sym-1562565"></a>

## SEditableText::SetOnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 375 · function

```
void SEditableText::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

AST · строки 375–378

```
377 Записывает в OnKeyDownHandler значение MoveTemp(InOnKeyDownHandler)
```

<a id="sym-1562566"></a>

## SEditableText::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 381 · prototype

```
void SEditableText::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557396)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1562567"></a>

## SEditableText::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 384 · prototype

```
void SEditableText::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557397)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1562568"></a>

## SEditableText::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 387 · prototype

```
void SEditableText::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557398)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1562569"></a>

## SEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 390 · prototype

```
void SEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557399)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1562570"></a>

## SEditableText::AnyTextSelected

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 392 · prototype

```
bool SEditableText::AnyTextSelected() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557400)

Комментарий исходника

```
Query to see if any text is selected within the document
```

<a id="sym-1562571"></a>

## SEditableText::SelectAllText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 395 · prototype

```
void SEditableText::SelectAllText()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557401)

Комментарий исходника

```
Select all the text in the document
```

<a id="sym-1562572"></a>

## SEditableText::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 398 · prototype

```
void SEditableText::ClearSelection()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557402)

Комментарий исходника

```
Clear the active text selection
```

<a id="sym-1562573"></a>

## SEditableText::GetSelectedText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 401 · prototype

```
FText SEditableText::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557403)

Комментарий исходника

```
Get the currently selected text
```

<a id="sym-1562574"></a>

## SEditableText::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 404 · prototype

```
void SEditableText::GoTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557404)

Комментарий исходника

```
Move the cursor to the given location in the document (will also scroll to this point)
```

<a id="sym-1562575"></a>

## SEditableText::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 407 · prototype

```
void SEditableText::GoTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557405)

Комментарий исходника

```
Move the cursor specified location
```

<a id="sym-1562576"></a>

## SEditableText::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 410 · prototype

```
void SEditableText::ScrollTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557406)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1562577"></a>

## SEditableText::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 413 · prototype

```
void SEditableText::ScrollTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557407)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1562578"></a>

## SEditableText::BeginSearch

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 416 · prototype

```
void SEditableText::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase,const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557408)

Комментарий исходника

```
Begin a new text search (this is called automatically when the bound search text changes)
```

<a id="sym-1562579"></a>

## SEditableText::AdvanceSearch

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 419 · prototype

```
void SEditableText::AdvanceSearch(const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557409)

Комментарий исходника

```
Advance the current search to the next match (does nothing if not currently searching)
```

<a id="sym-1562580"></a>

## SEditableText::EnableTextInputMethodContext

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 422 · prototype

```
void SEditableText::EnableTextInputMethodContext()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557410)

Комментарий исходника

```
Register and activate the IME context for this text layout
```

<a id="sym-1562581"></a>

## SEditableText::GetSelection

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 425 · prototype

```
FTextSelection SEditableText::GetSelection() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557411)

Комментарий исходника

```
Get the current selection
```

<a id="sym-1562582"></a>

## SEditableText::SelectText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 428 · prototype

```
void SEditableText::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557412)

Комментарий исходника

```
Select a block of text
```

<a id="sym-1562583"></a>

## SEditableText::ToggleVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 431 · prototype

```
void SEditableText::ToggleVirtualKeyboard(bool bShow,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557449)

Комментарий исходника

```
Function to spawn virtual keyboard on demand
```

<a id="sym-1562584"></a>

## SEditableText::Tick

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 435 · prototype

```
void SEditableText::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557353)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1562585"></a>

## SEditableText::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 436 · prototype

```
int32 SEditableText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557354)

<a id="sym-1562586"></a>

## SEditableText::CacheDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 437 · prototype

```
void SEditableText::CacheDesiredSize(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557355)

<a id="sym-1562587"></a>

## SEditableText::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 438 · prototype

```
FVector2D SEditableText::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557356)

<a id="sym-1562588"></a>

## SEditableText::GetChildren

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 439 · prototype

```
FChildren * SEditableText::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557357)

<a id="sym-1562589"></a>

## SEditableText::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 440 · prototype

```
void SEditableText::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557358)

<a id="sym-1562590"></a>

## SEditableText::OnDragOver

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 441 · prototype

```
FReply SEditableText::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557359)

<a id="sym-1562591"></a>

## SEditableText::OnDrop

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 442 · prototype

```
FReply SEditableText::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557360)

<a id="sym-1562592"></a>

## SEditableText::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 443 · prototype

```
bool SEditableText::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557361)

<a id="sym-1562593"></a>

## SEditableText::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 444 · prototype

```
FReply SEditableText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557362)

<a id="sym-1562594"></a>

## SEditableText::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 445 · prototype

```
void SEditableText::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557363)

<a id="sym-1562595"></a>

## SEditableText::OnKeyChar

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 446 · prototype

```
FReply SEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557364)

<a id="sym-1562596"></a>

## SEditableText::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 447 · prototype

```
FReply SEditableText::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557365)

<a id="sym-1562597"></a>

## SEditableText::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 448 · prototype

```
FReply SEditableText::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557366)

<a id="sym-1562598"></a>

## SEditableText::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 449 · prototype

```
FReply SEditableText::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557367)

<a id="sym-1562599"></a>

## SEditableText::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 450 · prototype

```
FReply SEditableText::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557368)

<a id="sym-1562600"></a>

## SEditableText::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 451 · prototype

```
FReply SEditableText::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557369)

<a id="sym-1562601"></a>

## SEditableText::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 452 · prototype

```
FReply SEditableText::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557370)

<a id="sym-1562602"></a>

## SEditableText::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 453 · prototype

```
FCursorReply SEditableText::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557371)

<a id="sym-1562603"></a>

## SEditableText::GetFocusBrush

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 454 · prototype

```
const FSlateBrush * SEditableText::GetFocusBrush() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557372)

<a id="sym-1562604"></a>

## SEditableText::IsInteractable

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 455 · prototype

```
bool SEditableText::IsInteractable() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557373)

<a id="sym-1562605"></a>

## SEditableText::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 456 · prototype

```
bool SEditableText::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557374)

<a id="sym-1562606"></a>

## SEditableText::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 458 · prototype

```
TSharedRef<FSlateAccessibleWidget> SEditableText::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557447)

<a id="sym-1562607"></a>

## SEditableText::GetDefaultAccessibleText

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 459 · prototype

```
TOptional<FText> SEditableText::GetDefaultAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557448)

<a id="sym-1562608"></a>

## SEditableText::SynchronizeTextStyle

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 465 · prototype

```
void SEditableText::SynchronizeTextStyle()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557413)

Комментарий исходника

```
Synchronize the text style currently set (including from overrides) and update the text layout if required
```

<a id="sym-1562609"></a>

## SEditableText::IsWidgetConstructed

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 469 · prototype

```
bool SEditableText::IsWidgetConstructed() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557414)

Комментарий исходника

```
~ Begin ISlateEditableTextWidget Interface
```

<a id="sym-1562610"></a>

## SEditableText::IsTextReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 470 · prototype

```
bool SEditableText::IsTextReadOnly() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557415)

<a id="sym-1562611"></a>

## SEditableText::IsTextPassword

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 471 · prototype

```
bool SEditableText::IsTextPassword() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557416)

<a id="sym-1562612"></a>

## SEditableText::IsMultiLineTextEdit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 472 · prototype

```
bool SEditableText::IsMultiLineTextEdit() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557417)

<a id="sym-1562613"></a>

## SEditableText::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 473 · prototype

```
bool SEditableText::IsIntegratedKeyboardEnabled() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557418)

<a id="sym-1562614"></a>

## SEditableText::ShouldJumpCursorToEndWhenFocused

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 478 · prototype

```
bool SEditableText::ShouldJumpCursorToEndWhenFocused() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557419)

Комментарий исходника

```
~ Begin ISlateEditableTextWidget Interface
```

<a id="sym-1562615"></a>

## SEditableText::ShouldSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 479 · prototype

```
bool SEditableText::ShouldSelectAllTextWhenFocused() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557420)

<a id="sym-1562616"></a>

## SEditableText::ShouldClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 480 · prototype

```
bool SEditableText::ShouldClearTextSelectionOnFocusLoss() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557421)

<a id="sym-1562617"></a>

## SEditableText::ShouldRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 481 · prototype

```
bool SEditableText::ShouldRevertTextOnEscape() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557422)

<a id="sym-1562618"></a>

## SEditableText::ShouldClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 482 · prototype

```
bool SEditableText::ShouldClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557423)

<a id="sym-1562619"></a>

## SEditableText::ShouldSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 483 · prototype

```
bool SEditableText::ShouldSelectAllTextOnCommit() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557424)

<a id="sym-1562620"></a>

## SEditableText::ShouldSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 484 · prototype

```
bool SEditableText::ShouldSelectWordOnMouseDoubleClick() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557425)

<a id="sym-1562621"></a>

## SEditableText::CanInsertCarriageReturn

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 485 · prototype

```
bool SEditableText::CanInsertCarriageReturn() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557426)

<a id="sym-1562622"></a>

## SEditableText::CanTypeCharacter

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 486 · prototype

```
bool SEditableText::CanTypeCharacter(const TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557427)

<a id="sym-1562623"></a>

## SEditableText::EnsureActiveTick

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 487 · prototype

```
void SEditableText::EnsureActiveTick()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557428)

<a id="sym-1562624"></a>

## SEditableText::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 488 · prototype

```
EKeyboardType SEditableText::GetVirtualKeyboardType() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557430)

<a id="sym-1562625"></a>

## SEditableText::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 489 · prototype

```
FVirtualKeyboardOptions SEditableText::GetVirtualKeyboardOptions() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557431)

<a id="sym-1562626"></a>

## SEditableText::GetVirtualKeyboardTrigger

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 490 · prototype

```
EVirtualKeyboardTrigger SEditableText::GetVirtualKeyboardTrigger() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557432)

<a id="sym-1562627"></a>

## SEditableText::GetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 491 · prototype

```
EVirtualKeyboardDismissAction SEditableText::GetVirtualKeyboardDismissAction() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557433)

<a id="sym-1562628"></a>

## SEditableText::GetSlateWidget

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 492 · prototype

```
TSharedRef<SWidget> SEditableText::GetSlateWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557434)

<a id="sym-1562629"></a>

## SEditableText::GetSlateWidgetPtr

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 493 · prototype

```
TSharedPtr<SWidget> SEditableText::GetSlateWidgetPtr()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557435)

<a id="sym-1562630"></a>

## SEditableText::BuildContextMenuContent

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 494 · prototype

```
TSharedPtr<SWidget> SEditableText::BuildContextMenuContent() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557436)

<a id="sym-1562631"></a>

## SEditableText::OnBeginTextEdit

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 495 · prototype

```
void SEditableText::OnBeginTextEdit(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557437)

<a id="sym-1562632"></a>

## SEditableText::OnTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 496 · prototype

```
void SEditableText::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557438)

<a id="sym-1562633"></a>

## SEditableText::OnTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 497 · prototype

```
void SEditableText::OnTextCommitted(const FText & InText,const ETextCommit::Type InTextAction)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557439)

<a id="sym-1562634"></a>

## SEditableText::OnCursorMoved

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 498 · prototype

```
void SEditableText::OnCursorMoved(const FTextLocation & InLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557440)

<a id="sym-1562635"></a>

## SEditableText::UpdateAndClampHorizontalScrollBar

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 499 · prototype

```
float SEditableText::UpdateAndClampHorizontalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557441)

<a id="sym-1562636"></a>

## SEditableText::UpdateAndClampVerticalScrollBar

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 500 · prototype

```
float SEditableText::UpdateAndClampVerticalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557442)

<a id="sym-1562637"></a>

## SEditableText::GetJustification

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 504 · prototype

```
ETextJustify::Type SEditableText::GetJustification() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557443)

<a id="sym-1562638"></a>

## SEditableText::GetFontAttribute

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 506 · function

```
TSlateAttributeRef<FSlateFontInfo> SEditableText::GetFontAttribute() const
```

AST · строки 506–509

```
508 Возвращает TSlateAttributeRef<FSlateFontInfo>{SharedThis(this), FontAttribute}
```

<a id="sym-1562639"></a>

## SEditableText::GetColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 511 · prototype

```
FSlateColor SEditableText::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557444)

<a id="sym-1562640"></a>

## SEditableText::GetColorAndOpacityAttribute

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 512 · function

```
TSlateAttributeRef<FSlateColor> SEditableText::GetColorAndOpacityAttribute() const
```

AST · строки 512–515

```
514 Возвращает TSlateAttributeRef<FSlateColor>{SharedThis(this), ColorAndOpacityAttribute}
```

<a id="sym-1562641"></a>

## SEditableText::GetBackgroundImageSelected

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 517 · prototype

```
const FSlateBrush * SEditableText::GetBackgroundImageSelected() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557445)

<a id="sym-1562642"></a>

## SEditableText::GetBackgroundImageSelectedAttribute

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 518 · function

```
TSlateAttributeRef<const FSlateBrush * > SEditableText::GetBackgroundImageSelectedAttribute() const
```

AST · строки 518–521

```
520 Возвращает TSlateAttributeRef<const FSlateBrush*>{SharedThis(this), BackgroundImageSelectedAttribute}
```

<a id="sym-1562643"></a>

## SEditableText::GetIsPasswordAttribute

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 523 · function

```
TSlateAttributeRef<bool> SEditableText::GetIsPasswordAttribute() const
```

AST · строки 523–526

```
525 Возвращает TSlateAttributeRef<bool>{SharedThis(this), bIsPasswordAttribute}
```

<a id="sym-1562644"></a>

## SEditableText::GetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 528 · prototype

```
float SEditableText::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557446)

<a id="sym-1562645"></a>

## SEditableText::GetMinDesiredWidthAttribute

Source/Runtime/Slate/Public/Widgets/Input/SEditableText.h, строка 529 · function

```
TSlateAttributeRef<float> SEditableText::GetMinDesiredWidthAttribute() const
```

AST · строки 529–532

```
531 Возвращает TSlateAttributeRef<float>{SharedThis(this), MinDesiredWidthAttribute}
```

<a id="sym-1562646"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 29 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1562647"></a>

## SEditableTextBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 40 · function

```
SEditableTextBox::SLATE_BEGIN_ARGS(SEditableTextBox)
```

AST · строки 40–70

```
41 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle< FEditableTextBoxStyle >("NormalEditableTextBox")) , _Text() , _HintText() , _SearchText() , _Font() , _ForegroundColor() , _ReadOnlyForegroundColor() , _FocusedForegroundColor() , _IsReadOnly( false ) , _IsPassword( false ) , _IsCaretMovedWhenGainFocus ( true ) , _SelectAllTextWhenFocused( false ) , _RevertTextOnEscape( false ) , _ClearKeyboardFocusOnCommit( true ) , _Justification(ETextJustify::Left) , _MaximumLength(-1) , _AllowContextMenu(true) , _MinDesiredWidth( 0.0f ) , _SelectAllTextOnCommit( false ) , _SelectWordOnMouseDoubleClick(true) , _BackgroundColor() , _Padding() , _ErrorReporting() , _VirtualKeyboardOptions(FVirtualKeyboardOptions()) , _VirtualKeyboardTrigger(EVirtualKeyboardTrigger::OnFocusByPointer) , _VirtualKeyboardDismissAction(EVirtualKeyboardDismissAction::TextChangeOnDismiss) , _OverflowPolicy() , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
69 Пустое тело функции.
```

<a id="sym-1562648"></a>

## SEditableTextBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 73 · prototype

```
SEditableTextBox::SLATE_STYLE_ARGUMENT(FEditableTextBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The styling of the textbox
```

<a id="sym-1562649"></a>

## SEditableTextBox::~SEditableTextBox

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 197 · prototype

```
SEditableTextBox::~SEditableTextBox()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557451)

<a id="sym-1562650"></a>

## SEditableTextBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 204 · prototype

```
void SEditableTextBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557452)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562651"></a>

## SEditableTextBox::GetText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 211 · function

```
FText SEditableTextBox::GetText() const
```

Возвращает результат EditableText->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает EditableText->GetText()
```

<a id="sym-1562652"></a>

## SEditableTextBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 217 · prototype

```
void SEditableTextBox::SetStyle(const FEditableTextBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557453)

Комментарий исходника

```
See attribute Style
```

<a id="sym-1562653"></a>

## SEditableTextBox::SetTextBlockStyle

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 224 · prototype

```
void SEditableTextBox::SetTextBlockStyle(const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557454)

Комментарий исходника

```
Sets the text block style currently used

@param  InTextStyle  The new text string
```

<a id="sym-1562654"></a>

## SEditableTextBox::SetText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 231 · prototype

```
void SEditableTextBox::SetText(TAttribute<FText> InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557455)

Комментарий исходника

```
Sets the text string currently being edited 

@param  InNewText  The new text string
```

<a id="sym-1562655"></a>

## SEditableTextBox::GetHintText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 238 · function

```
FText SEditableTextBox::GetHintText() const
```

Возвращает результат EditableText->GetHintText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает EditableText->GetHintText()
```

<a id="sym-1562656"></a>

## SEditableTextBox::SetHintText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 244 · prototype

```
void SEditableTextBox::SetHintText(TAttribute<FText> InHintText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557483)

Комментарий исходника

```
See the HintText attribute
```

<a id="sym-1562657"></a>

## SEditableTextBox::SetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 247 · prototype

```
void SEditableTextBox::SetSearchText(TAttribute<FText> InSearchText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557484)

Комментарий исходника

```
Set the text that is currently being searched for (if any)
```

<a id="sym-1562658"></a>

## SEditableTextBox::GetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 250 · prototype

```
FText SEditableTextBox::GetSearchText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557485)

Комментарий исходника

```
Get the text that is currently being searched for (if any)
```

<a id="sym-1562659"></a>

## SEditableTextBox::SetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 253 · prototype

```
void SEditableTextBox::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557486)

Комментарий исходника

```
See the IsReadOnly attribute
```

<a id="sym-1562660"></a>

## SEditableTextBox::IsReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 255 · function

```
bool SEditableTextBox::IsReadOnly() const
```

Возвращает результат EditableText->IsTextReadOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает EditableText->IsTextReadOnly()
```

<a id="sym-1562661"></a>

## SEditableTextBox::SetIsPassword

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 258 · prototype

```
void SEditableTextBox::SetIsPassword(TAttribute<bool> InIsPassword)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557487)

Комментарий исходника

```
See the IsPassword attribute
```

<a id="sym-1562662"></a>

## SEditableTextBox::IsPassword

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 260 · function

```
bool SEditableTextBox::IsPassword() const
```

Возвращает результат EditableText->IsTextPassword без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает EditableText->IsTextPassword()
```

<a id="sym-1562663"></a>

## SEditableTextBox::SetAllowContextMenu

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 263 · prototype

```
void SEditableTextBox::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557502)

Комментарий исходника

```
See the AllowContextMenu attribute
```

<a id="sym-1562664"></a>

## SEditableTextBox::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 266 · prototype

```
void SEditableTextBox::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557503)

Комментарий исходника

```
Set the VirtualKeyboardDismissAction attribute
```

<a id="sym-1562665"></a>

## SEditableTextBox::SetFont

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 273 · prototype

```
void SEditableTextBox::SetFont(TAttribute<FSlateFontInfo> InFont)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557488)

Комментарий исходника

```
Sets the font used to draw the text

@param  InFont	The new font to use
```

<a id="sym-1562666"></a>

## SEditableTextBox::SetTextBoxForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 280 · prototype

```
void SEditableTextBox::SetTextBoxForegroundColor(TAttribute<FSlateColor> InForegroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557489)

Комментарий исходника

```
Sets the text color and opacity (overrides Style)

@param  InForegroundColor 	The text color and opacity
```

<a id="sym-1562667"></a>

## SEditableTextBox::SetTextBoxBackgroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 287 · prototype

```
void SEditableTextBox::SetTextBoxBackgroundColor(TAttribute<FSlateColor> InBackgroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557490)

Комментарий исходника

```
Sets the color of the background/border around the editable text (overrides Style) 

@param  InBackgroundColor 	The background/border color
```

<a id="sym-1562668"></a>

## SEditableTextBox::SetReadOnlyForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 294 · prototype

```
void SEditableTextBox::SetReadOnlyForegroundColor(TAttribute<FSlateColor> InReadOnlyForegroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557491)

Комментарий исходника

```
Sets the text color and opacity when read-only (overrides Style) 

@param  InReadOnlyForegroundColor 	The read-only text color and opacity
```

<a id="sym-1562669"></a>

## SEditableTextBox::SetFocusedForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 301 · prototype

```
void SEditableTextBox::SetFocusedForegroundColor(TAttribute<FSlateColor> InFocusedForegroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557492)

Комментарий исходника

```
Sets the text color and opacity when this box has keyboard focus(overrides Style)

@param  InFocusedForegroundColor 	The focused color and opacity
```

<a id="sym-1562670"></a>

## SEditableTextBox::SetMaximumLength

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 308 · prototype

```
void SEditableTextBox::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557493)

Комментарий исходника

```
Sets the maximum text length that will be accepted by the widget

@param  InMaximumLength		Length to check for. Only values superior to 0 will be taken into account, otherwise no length check will occur.
```

<a id="sym-1562671"></a>

## SEditableTextBox::SetMinimumDesiredWidth

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 315 · prototype

```
void SEditableTextBox::SetMinimumDesiredWidth(TAttribute<float> InMinimumDesiredWidth)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557494)

Комментарий исходника

```
Sets the minimum width that a text box should be.

@param  InMinimumDesiredWidth	The minimum width
```

<a id="sym-1562672"></a>

## SEditableTextBox::SetIsCaretMovedWhenGainFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 322 · prototype

```
void SEditableTextBox::SetIsCaretMovedWhenGainFocus(TAttribute<bool> InIsCaretMovedWhenGainFocus)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557495)

Комментарий исходника

```
Workaround as we loose focus when the auto completion closes.

@param  InIsCaretMovedWhenGainFocus	Workaround
```

<a id="sym-1562673"></a>

## SEditableTextBox::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 329 · prototype

```
void SEditableTextBox::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557496)

Комментарий исходника

```
Sets whether to select all text when the user clicks to give focus on the widget

@param  InSelectAllTextWhenFocused	Select all text when the user clicks?
```

<a id="sym-1562674"></a>

## SEditableTextBox::SetRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 336 · prototype

```
void SEditableTextBox::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557497)

Комментарий исходника

```
Sets whether to allow the user to back out of changes when they press the escape key

@param  InRevertTextOnEscape			Allow the user to back out of changes?
```

<a id="sym-1562675"></a>

## SEditableTextBox::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 343 · prototype

```
void SEditableTextBox::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557498)

Комментарий исходника

```
Sets whether to clear keyboard focus when pressing enter to commit changes

@param  InClearKeyboardFocusOnCommit		Clear keyboard focus when pressing enter?
```

<a id="sym-1562676"></a>

## SEditableTextBox::SetSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 350 · prototype

```
void SEditableTextBox::SetSelectAllTextOnCommit(TAttribute<bool> InSelectAllTextOnCommit)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557499)

Комментарий исходника

```
Sets whether to select all text when pressing enter to commit changes

@param  InSelectAllTextOnCommit		Select all text when pressing enter?
```

<a id="sym-1562677"></a>

## SEditableTextBox::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 357 · prototype

```
void SEditableTextBox::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557500)

Комментарий исходника

```
Sets whether to select select word on mouse double click

@param  InSelectWordOnMouseDoubleClick		Select select word on mouse double click?
```

<a id="sym-1562678"></a>

## SEditableTextBox::SetJustification

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 360 · prototype

```
void SEditableTextBox::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557501)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1562679"></a>

## SEditableTextBox::SetError

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 366 · prototype

```
void SEditableTextBox::SetError(const FText & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557456)

Комментарий исходника

```
If InError is a non-empty string the TextBox will the ErrorReporting provided during construction
If no error reporting was provided, the TextBox will create a default error reporter.
```

<a id="sym-1562680"></a>

## SEditableTextBox::SetError

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 367 · prototype

```
void SEditableTextBox::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557457)

<a id="sym-1562681"></a>

## SEditableTextBox::SetOnKeyCharHandler

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 374 · prototype

```
void SEditableTextBox::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557459)

Комментарий исходника

```
Sets the OnKeyCharHandler to provide first chance handling of the SEditableText's OnKeyChar event

@param InOnKeyCharHandler			Delegate to call during OnKeyChar event
```

<a id="sym-1562682"></a>

## SEditableTextBox::SetOnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 381 · prototype

```
void SEditableTextBox::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557460)

Комментарий исходника

```
Sets the OnKeyDownHandler to provide first chance handling of the SEditableText's OnKeyDown event

@param InOnKeyDownHandler			Delegate to call during OnKeyDown event
```

<a id="sym-1562683"></a>

## SEditableTextBox::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 384 · prototype

```
void SEditableTextBox::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557461)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1562684"></a>

## SEditableTextBox::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 387 · prototype

```
void SEditableTextBox::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557462)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1562685"></a>

## SEditableTextBox::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 390 · prototype

```
void SEditableTextBox::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557463)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1562686"></a>

## SEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 393 · prototype

```
void SEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557464)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1562687"></a>

## SEditableTextBox::AnyTextSelected

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 396 · prototype

```
bool SEditableTextBox::AnyTextSelected() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557465)

Комментарий исходника

```
Query to see if any text is selected within the document
```

<a id="sym-1562688"></a>

## SEditableTextBox::SelectAllText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 399 · prototype

```
void SEditableTextBox::SelectAllText()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557466)

Комментарий исходника

```
Select all the text in the document
```

<a id="sym-1562689"></a>

## SEditableTextBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 402 · prototype

```
void SEditableTextBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557467)

Комментарий исходника

```
Clear the active text selection
```

<a id="sym-1562690"></a>

## SEditableTextBox::GetSelectedText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 405 · prototype

```
FText SEditableTextBox::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557468)

Комментарий исходника

```
Get the currently selected text
```

<a id="sym-1562691"></a>

## SEditableTextBox::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 408 · prototype

```
void SEditableTextBox::GoTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557469)

Комментарий исходника

```
Move the cursor to the given location in the document
```

<a id="sym-1562692"></a>

## SEditableTextBox::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 411 · function

```
void SEditableTextBox::GoTo(const ETextLocation NewLocation)
```

Передаёт управление EditableText->GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает EditableText->GoTo(NewLocation)
```

<a id="sym-1562693"></a>

## SEditableTextBox::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 417 · prototype

```
void SEditableTextBox::ScrollTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557470)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1562694"></a>

## SEditableTextBox::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 420 · function

```
void SEditableTextBox::ScrollTo(const ETextLocation NewLocation)
```

Передаёт управление EditableText->ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает EditableText->ScrollTo(NewLocation)
```

<a id="sym-1562695"></a>

## SEditableTextBox::BeginSearch

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 426 · prototype

```
void SEditableTextBox::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase,const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557471)

Комментарий исходника

```
Begin a new text search (this is called automatically when the bound search text changes)
```

<a id="sym-1562696"></a>

## SEditableTextBox::AdvanceSearch

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 429 · prototype

```
void SEditableTextBox::AdvanceSearch(const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557472)

Комментарий исходника

```
Advance the current search to the next match (does nothing if not currently searching)
```

<a id="sym-1562697"></a>

## SEditableTextBox::EnableTextInputMethodContext

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 432 · prototype

```
void SEditableTextBox::EnableTextInputMethodContext()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557504)

Комментарий исходника

```
Register and activate the IME context for the text layout of this textbox
```

<a id="sym-1562698"></a>

## SEditableTextBox::HasError

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 434 · prototype

```
bool SEditableTextBox::HasError() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557473)

<a id="sym-1562699"></a>

## SEditableTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 437 · prototype

```
bool SEditableTextBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557475)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1562700"></a>

## SEditableTextBox::HasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 438 · prototype

```
bool SEditableTextBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557476)

<a id="sym-1562701"></a>

## SEditableTextBox::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 439 · prototype

```
FReply SEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557477)

<a id="sym-1562702"></a>

## SEditableTextBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 440 · prototype

```
FReply SEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557478)

<a id="sym-1562703"></a>

## SEditableTextBox::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 444 · prototype

```
TSharedRef<FSlateAccessibleWidget> SEditableTextBox::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557505)

<a id="sym-1562704"></a>

## SEditableTextBox::GetDefaultAccessibleText

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 445 · prototype

```
TOptional<FText> SEditableTextBox::GetDefaultAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557506)

<a id="sym-1562705"></a>

## SEditableTextBox::OnEditableTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 448 · prototype

```
void SEditableTextBox::OnEditableTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557507)

Комментарий исходника

```
Callback for the editable text's OnTextChanged event
```

<a id="sym-1562706"></a>

## SEditableTextBox::OnEditableTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 451 · prototype

```
void SEditableTextBox::OnEditableTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557508)

Комментарий исходника

```
Callback when the editable text is committed.
```

<a id="sym-1562707"></a>

## SEditableTextBox::OnEditableTextCursorMovedWithSelection

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 454 · prototype

```
void SEditableTextBox::OnEditableTextCursorMovedWithSelection(const FTextLocation & InLocation,const FTextSelection & TextSelection)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557509)

Комментарий исходника

```
Callback when the user's cursor position and/or selection has changed.
```

<a id="sym-1562708"></a>

## SEditableTextBox::DeterminePadding

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 505 · prototype

```
FMargin SEditableTextBox::DeterminePadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557479)

<a id="sym-1562709"></a>

## SEditableTextBox::DetermineFont

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 506 · prototype

```
FSlateFontInfo SEditableTextBox::DetermineFont() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557480)

<a id="sym-1562710"></a>

## SEditableTextBox::DetermineBackgroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 507 · prototype

```
FSlateColor SEditableTextBox::DetermineBackgroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557481)

<a id="sym-1562711"></a>

## SEditableTextBox::DetermineForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 508 · prototype

```
FSlateColor SEditableTextBox::DetermineForegroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557482)

<a id="sym-1562712"></a>

## SEditableTextBox::DetermineBorderImage

Source/Runtime/Slate/Public/Widgets/Input/SEditableTextBox.h, строка 520 · prototype

```
const FSlateBrush * SEditableTextBox::DetermineBorderImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557474)

Комментарий исходника

```
@return Border image for the text box based on the hovered and focused state
```

<a id="sym-1562713"></a>

## SExpandableButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 22 · function

```
SExpandableButton::SLATE_BEGIN_ARGS(SExpandableButton)
```

AST · строки 22–24

```
23 Инициализирует — : _IsExpanded( true )
24 Пустое тело функции.
```

<a id="sym-1562714"></a>

## SExpandableButton::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 27 · prototype

```
SExpandableButton::SLATE_ATTRIBUTE(FText,CollapsedText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to display in this button in it's collapsed state (if nothing is specified for CollapsedButtonContent)
```

<a id="sym-1562715"></a>

## SExpandableButton::Construct

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 58 · prototype

```
void SExpandableButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557515)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562716"></a>

## SExpandableButton::GetCollapsedVisibility

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 63 · prototype

```
EVisibility SExpandableButton::GetCollapsedVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557513)

Комментарий исходника

```
Callbacks to determine visibility of parts that should be shown when the button state is collapsed or expanded
```

<a id="sym-1562717"></a>

## SExpandableButton::GetExpandedVisibility

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 64 · prototype

```
EVisibility SExpandableButton::GetExpandedVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557514)

<a id="sym-1562718"></a>

## SExpandableButton::UpdateVisibility

Source/Runtime/Slate/Public/Widgets/Input/SExpandableButton.h, строка 66 · prototype

```
void SExpandableButton::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557516)

<a id="sym-1562719"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1562720"></a>

## SHyperlink::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 38 · function

```
SHyperlink::SLATE_BEGIN_ARGS(SHyperlink)
```

AST · строки 38–51

```
39 Инициализирует — : _Text() , _Style(&FCoreStyle::Get().GetWidgetStyle< FHyperlinkStyle >("Hyperlink")) , _TextStyle(nullptr) , _UnderlineStyle(nullptr) , _Padding() , _OnNavigate() , _TextShapingMethod() , _TextFlowDirection() , _HighlightColor() , _HighlightShape() , _HighlightText() , _OverflowPolicy()
51 Пустое тело функции.
```

<a id="sym-1562721"></a>

## SHyperlink::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 53 · function

```
SHyperlink::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 53–99

```
74 Записывает в this->OnNavigate значение InArgs._OnNavigate
76 Вызывает check (InArgs._Style)
77 Объявляет — const FButtonStyle* UnderlineStyle = InArgs._UnderlineStyle != nullptr ? InArgs._UnderlineStyle : &InArgs._Style->UnderlineStyle;
78 Объявляет — const FTextBlockStyle* TextStyle = InArgs._TextStyle != nullptr ? InArgs._TextStyle : &InArgs._Style->TextStyle;
79 Объявляет — TAttribute<FMargin> Padding = InArgs._Padding.IsSet() ? InArgs._Padding : InArgs._Style->Padding;
81 Вызывает SButton::Construct( SButton::FArguments() .ContentPadding(Padding) .ButtonStyle(UnderlineStyle) .OnClicked(this, &SHyperlink::Hyperlink_OnClicked) .ForegroundColor(FSlateColor::UseForeground()) .TextShapingMethod(InArgs._TextShapingMethod) .TextFlowDirection(InArgs._TextFlowDirection) [ SNew(STextBlock) .TextStyle(TextStyle) .Text(InArgs._Text) .HighlightColor(InArgs._HighlightColor) .HighlightShape(InArgs._HighlightShape) .HighlightText(InArgs._HighlightText) .OverflowPolicy(InArgs._OverflowPolicy) ] )
```

<a id="sym-1562722"></a>

## SHyperlink::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 105 · function

```
FCursorReply SHyperlink::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::Hand . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FCursorReply::Cursor( EMouseCursor::Hand )
```

<a id="sym-1562723"></a>

## SHyperlink::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 110 · function

```
TSharedRef<FSlateAccessibleWidget> SHyperlink::CreateAccessibleWidget()
```

AST · строки 110–113

```
112 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleHyperlink(SharedThis(this)))
```

<a id="sym-1562724"></a>

## SHyperlink::Hyperlink_OnClicked

Source/Runtime/Slate/Public/Widgets/Input/SHyperlink.h, строка 119 · function

```
FReply SHyperlink::Hyperlink_OnClicked()
```

AST · строки 119–124

```
121 Вызывает OnNavigate.ExecuteIfBound()
123 Возвращает FReply::Handled()
```

<a id="sym-1562725"></a>

## SInputKeySelector::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 29 · function

```
SInputKeySelector::DECLARE_DELEGATE_OneParam(FOnKeySelected,const FInputChord &)
```

Границы Ctags · строки 29–42

```
42 Пустое тело функции.
```

<a id="sym-1562726"></a>

## SInputKeySelector::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 45 · prototype

```
SInputKeySelector::SLATE_ATTRIBUTE(FInputChord,SelectedKey)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The currently selected key
```

<a id="sym-1562727"></a>

## SInputKeySelector::GetSelectedKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 92 · prototype

```
FInputChord SInputKeySelector::GetSelectedKey() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557519)

Комментарий исходника

```
Gets the currently selected key chord.
```

<a id="sym-1562728"></a>

## SInputKeySelector::SetSelectedKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 95 · prototype

```
void SInputKeySelector::SetSelectedKey(TAttribute<FInputChord> InSelectedKey)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557520)

Комментарий исходника

```
Sets the currently selected key chord.
```

<a id="sym-1562729"></a>

## SInputKeySelector::SetMargin

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 98 · prototype

```
void SInputKeySelector::SetMargin(TAttribute<FMargin> InMargin)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557522)

Комментарий исходника

```
Sets the margin around the text used to display the currently selected key
```

<a id="sym-1562730"></a>

## SInputKeySelector::SetButtonStyle

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 101 · prototype

```
void SInputKeySelector::SetButtonStyle(const FButtonStyle * ButtonStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557523)

Комментарий исходника

```
Sets the style of the button which is used enter key selection mode.
```

<a id="sym-1562731"></a>

## SInputKeySelector::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 104 · prototype

```
void SInputKeySelector::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557524)

Комментарий исходника

```
Sets the style of the text on the button which is used enter key selection mode.
```

<a id="sym-1562732"></a>

## SInputKeySelector::SetKeySelectionText

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 107 · function

```
void SInputKeySelector::SetKeySelectionText(FText InKeySelectionText)
```

AST · строки 107–107

```
107 Записывает в KeySelectionText значение MoveTemp(InKeySelectionText)
```

<a id="sym-1562733"></a>

## SInputKeySelector::SetNoKeySpecifiedText

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 110 · function

```
void SInputKeySelector::SetNoKeySpecifiedText(FText InNoKeySpecifiedText)
```

AST · строки 110–110

```
110 Записывает в NoKeySpecifiedText значение MoveTemp(InNoKeySpecifiedText)
```

<a id="sym-1562734"></a>

## SInputKeySelector::SetAllowModifierKeys

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 113 · function

```
void SInputKeySelector::SetAllowModifierKeys(const bool bInAllowModifierKeys)
```

Выполняет присваивание bAllowModifierKeys из bInAllowModifierKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в bAllowModifierKeys значение bInAllowModifierKeys
```

<a id="sym-1562735"></a>

## SInputKeySelector::SetAllowGamepadKeys

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 116 · function

```
void SInputKeySelector::SetAllowGamepadKeys(const bool bInAllowGamepadKeys)
```

Выполняет присваивание bAllowGamepadKeys из bInAllowGamepadKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bAllowGamepadKeys значение bInAllowGamepadKeys
```

<a id="sym-1562736"></a>

## SInputKeySelector::SetEscapeKeys

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 119 · function

```
void SInputKeySelector::SetEscapeKeys(TArray<FKey> InEscapeKeys)
```

AST · строки 119–119

```
119 Записывает в EscapeKeys значение MoveTemp(InEscapeKeys)
```

<a id="sym-1562737"></a>

## SInputKeySelector::GetIsSelectingKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 122 · function

```
bool SInputKeySelector::GetIsSelectingKey() const
```

AST · строки 122–122

```
122 Возвращает bIsSelectingKey
```

<a id="sym-1562738"></a>

## SInputKeySelector::SetTextBlockVisibility

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 125 · prototype

```
void SInputKeySelector::SetTextBlockVisibility(EVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557536)

Комментарий исходника

```
Sets the visibility of the text block.
```

<a id="sym-1562739"></a>

## SInputKeySelector::OnPreviewKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 129 · prototype

```
FReply SInputKeySelector::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557529)

<a id="sym-1562740"></a>

## SInputKeySelector::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 130 · prototype

```
FReply SInputKeySelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557530)

<a id="sym-1562741"></a>

## SInputKeySelector::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 131 · prototype

```
FReply SInputKeySelector::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557531)

<a id="sym-1562742"></a>

## SInputKeySelector::OnPreviewMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 132 · prototype

```
FReply SInputKeySelector::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557532)

<a id="sym-1562743"></a>

## SInputKeySelector::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 133 · prototype

```
FReply SInputKeySelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557533)

<a id="sym-1562744"></a>

## SInputKeySelector::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 134 · prototype

```
void SInputKeySelector::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557535)

<a id="sym-1562745"></a>

## SInputKeySelector::OnNavigation

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 135 · prototype

```
FNavigationReply SInputKeySelector::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557534)

<a id="sym-1562746"></a>

## SInputKeySelector::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 136 · function

```
bool SInputKeySelector::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-1562747"></a>

## SInputKeySelector::GetSelectedKeyText

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 141 · prototype

```
FText SInputKeySelector::GetSelectedKeyText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557518)

Комментарий исходника

```
Gets the display text for the currently selected key.
```

<a id="sym-1562748"></a>

## SInputKeySelector::GetMargin

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 144 · prototype

```
FMargin SInputKeySelector::GetMargin() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557521)

Комментарий исходника

```
Gets the margin around the text used to display the currently selected key.
```

<a id="sym-1562749"></a>

## SInputKeySelector::OnClicked

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 147 · prototype

```
FReply SInputKeySelector::OnClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557525)

Комментарий исходника

```
Handles the OnClicked event from the button which enables key selection mode.
```

<a id="sym-1562750"></a>

## SInputKeySelector::SelectKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 150 · prototype

```
void SInputKeySelector::SelectKey(FKey Key,bool bShiftDown,bool bControllDown,bool bAltDown,bool bCommandDown)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557526)

Комментарий исходника

```
Sets the currently selected key and invokes the associated events.
```

<a id="sym-1562751"></a>

## SInputKeySelector::SetIsSelectingKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 153 · prototype

```
void SInputKeySelector::SetIsSelectingKey(bool bInIsSelectingKey)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557527)

Комментарий исходника

```
Sets bIsSelectingKey and invokes the associated events.
```

<a id="sym-1562752"></a>

## SInputKeySelector::IsEscapeKey

Source/Runtime/Slate/Public/Widgets/Input/SInputKeySelector.h, строка 156 · prototype

```
bool SInputKeySelector::IsEscapeKey(const FKey & InKey) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557528)

Комментарий исходника

```
Returns true, if the key has been specified as an escape key, else false.
```

<a id="sym-1562753"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 29 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1562754"></a>

## SMenuAnchor::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 40 · function

```
SMenuAnchor::SLATE_BEGIN_ARGS(SMenuAnchor)
```

AST · строки 40–53

```
41 Инициализирует — : _Content() , _Padding(FMargin(0.f)) , _MenuContent( SNew(STextBlock) .Text( NSLOCTEXT("SMenuAnchor", "NoMenuContent", "No Menu Content Assigned; use .MenuContent") ) ) , _OnGetMenuContent() , _Placement( MenuPlacement_BelowAnchor ) , _FitInWindow( true ) , _Method() , _ShouldDeferPaintingAfterWindowContent(true) , _UseApplicationMenuStack(true) , _ShowMenuBackground(true) , _IsCollapsedByParent(false) , _ApplyWidgetStyleToMenu(true)
53 Пустое тело функции.
```

<a id="sym-1562755"></a>

## SMenuAnchor::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 55 · prototype

```
SMenuAnchor::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1562756"></a>

## SMenuAnchor::Construct

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 92 · prototype

```
void SMenuAnchor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557540)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1562757"></a>

## SMenuAnchor::SMenuAnchor

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 94 · prototype

```
SMenuAnchor::SMenuAnchor()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557567)

<a id="sym-1562758"></a>

## SMenuAnchor::SetContent

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 97 · prototype

```
void SMenuAnchor::SetContent(TSharedRef<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557551)

Комментарий исходника

```
See Content Slot attribute
```

<a id="sym-1562759"></a>

## SMenuAnchor::SetMenuContent

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 100 · prototype

```
void SMenuAnchor::SetMenuContent(TSharedRef<SWidget> InMenuContent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557552)

Комментарий исходника

```
See MenuContent attribute
```

<a id="sym-1562760"></a>

## SMenuAnchor::SetIsOpen

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 108 · prototype

```
void SMenuAnchor::SetIsOpen(bool InIsOpen,const bool bFocusMenu=true,const int32 FocusUserIndex=0)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557554)

Комментарий исходника

```
Open or close the popup

@param InIsOpen    If true, open the popup. Otherwise close it.
@param bFocusMenu  Should we focus the popup as soon as it opens?
```

<a id="sym-1562761"></a>

## SMenuAnchor::IsOpen

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 111 · prototype

```
bool SMenuAnchor::IsOpen() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557557)

Комментарий исходника

```
@return true if the popup is open; false otherwise.
```

<a id="sym-1562762"></a>

## SMenuAnchor::ShouldOpenDueToClick

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 115 · prototype

```
bool SMenuAnchor::ShouldOpenDueToClick() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557558)

Комментарий исходника

```
@return true if we should open the menu due to a click. Sometimes we should not, if
the same MouseDownEvent that just closed the menu is about to re-open it because it happens to land on the button.
```

<a id="sym-1562763"></a>

## SMenuAnchor::GetMenuPosition

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 118 · prototype

```
FVector2D SMenuAnchor::GetMenuPosition() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557559)

Комментарий исходника

```
@return The current menu position
```

<a id="sym-1562764"></a>

## SMenuAnchor::SetMenuPlacement

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 120 · prototype

```
void SMenuAnchor::SetMenuPlacement(TAttribute<EMenuPlacement> InMenuPlacement)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557560)

<a id="sym-1562765"></a>

## SMenuAnchor::SetFitInWindow

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 122 · prototype

```
void SMenuAnchor::SetFitInWindow(bool bFit)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557561)

<a id="sym-1562766"></a>

## SMenuAnchor::HasOpenSubMenus

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 125 · prototype

```
bool SMenuAnchor::HasOpenSubMenus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557562)

Комментарий исходника

```
@return Whether this menu has open submenus
```

<a id="sym-1562767"></a>

## SMenuAnchor::GetMenuWindow

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 128 · prototype

```
TSharedPtr<SWindow> SMenuAnchor::GetMenuWindow() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557563)

Комментарий исходника

```
IMenuHost interface
```

<a id="sym-1562768"></a>

## SMenuAnchor::OnMenuDismissed

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 129 · prototype

```
void SMenuAnchor::OnMenuDismissed()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557564)

<a id="sym-1562769"></a>

## SMenuAnchor::UsingApplicationMenuStack

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 130 · prototype

```
bool SMenuAnchor::UsingApplicationMenuStack() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557565)

<a id="sym-1562770"></a>

## SMenuAnchor::DismissAllApplicationMenus

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 133 · prototype

```
void SMenuAnchor::DismissAllApplicationMenus()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557566)

<a id="sym-1562771"></a>

## SMenuAnchor::Tick

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 137 · prototype

```
void SMenuAnchor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557543)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1562772"></a>

## SMenuAnchor::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 138 · prototype

```
bool SMenuAnchor::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557544)

<a id="sym-1562773"></a>

## SMenuAnchor::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 139 · prototype

```
void SMenuAnchor::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557545)

<a id="sym-1562774"></a>

## SMenuAnchor::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 140 · prototype

```
FVector2D SMenuAnchor::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557546)

<a id="sym-1562775"></a>

## SMenuAnchor::GetChildren

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 141 · prototype

```
FChildren * SMenuAnchor::GetChildren()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557547)

<a id="sym-1562776"></a>

## SMenuAnchor::OnPaint

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 142 · prototype

```
int32 SMenuAnchor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557548)

<a id="sym-1562777"></a>

## SMenuAnchor::IsOpenAndReusingWindow

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 146 · prototype

```
bool SMenuAnchor::IsOpenAndReusingWindow() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557549)

Комментарий исходника

```
@return true if the popup is currently open and reusing an existing window
```

<a id="sym-1562778"></a>

## SMenuAnchor::IsOpenViaCreatedWindow

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 149 · prototype

```
bool SMenuAnchor::IsOpenViaCreatedWindow() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557550)

Комментарий исходника

```
@return true if the popup is currently open and we created a dedicated window for it
```

<a id="sym-1562779"></a>

## SMenuAnchor::OnMenuClosed

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 152 · prototype

```
void SMenuAnchor::OnMenuClosed(TSharedRef<IMenu> InMenu)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557555)

Комментарий исходника

```
Handler/callback called by menus created by this anchor, when they are dismissed
```

<a id="sym-1562780"></a>

## SMenuAnchor::ResetPopupMenuContent

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 155 · prototype

```
void SMenuAnchor::ResetPopupMenuContent()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557556)

Комментарий исходника

```
Reset the popup state to prepopup.
```

<a id="sym-1562781"></a>

## SMenuAnchor::ComputeNewWindowMenuPlacement

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 158 · prototype

```
FGeometry SMenuAnchor::ComputeNewWindowMenuPlacement(const FGeometry & AllottedGeometry,const FVector2D & PopupDesiredSize,EMenuPlacement PlacementMode) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557541)

Комментарий исходника

```
Computes the placement geometry for menus displayed in a separately created window
```

<a id="sym-1562782"></a>

## SMenuAnchor::GetMenuContentVisibility

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 164 · prototype

```
EVisibility SMenuAnchor::GetMenuContentVisibility(TAttribute<EVisibility> OriginalVisibilityAttribute) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557542)

Комментарий исходника

```
Checks if any parent of the current SMenuAnchor is hidden (in which case this returns EVisibility::Collapsed).
If all the ancestors are visible, this returns the value of the OriginalVisibilityAttribute.
```

<a id="sym-1562783"></a>

## SMenuAnchor::GetPlacementAttribute

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 168 · function

```
TSlateAttributeRef<EMenuPlacement> SMenuAnchor::GetPlacementAttribute() const
```

AST · строки 168–171

```
170 Возвращает TSlateAttributeRef<EMenuPlacement>{SharedThis(this), PlacementAttribute}
```

<a id="sym-1562784"></a>

## SMenuAnchor::FPopupPlacement::FPopupPlacement

Source/Runtime/Slate/Public/Widgets/Input/SMenuAnchor.h, строка 176 · prototype

```
SMenuAnchor::FPopupPlacement::FPopupPlacement(const FGeometry & PlacementGeometry,const FVector2D & PopupDesiredSize,EMenuPlacement PlacementMode)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557539)

<a id="sym-1562785"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 33 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1562786"></a>

## SMultiLineEditableTextBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 44 · function

```
SMultiLineEditableTextBox::SLATE_BEGIN_ARGS(SMultiLineEditableTextBox)
```

AST · строки 44–85

```
45 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) , _Marshaller() , _Text() , _HintText() , _SearchText() , _Font() , _ForegroundColor() , _ReadOnlyForegroundColor() , _FocusedForegroundColor() , _Justification(ETextJustify::Left) , _MaximumLength(-1) , _LineHeightPercentage(1.0f) , _IsReadOnly( false ) , _AllowMultiLine( true ) , _IsCaretMovedWhenGainFocus ( true ) , _SelectAllTextWhenFocused( false ) , _ClearTextSelectionOnFocusLoss( true ) , _RevertTextOnEscape( false ) , _ClearKeyboardFocusOnCommit( true ) , _AllowContextMenu(true) , _AlwaysShowScrollbars( false ) , _HScrollBar() , _VScrollBar() , _WrapTextAt(0.0f) , _AutoWrapText(false) , _WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) , _SelectAllTextOnCommit( false ) , _SelectWordOnMouseDoubleClick( true ) , _BackgroundColor() , _Padding() , _Margin() , _ErrorReporting() , _ModiferKeyForNewLine(EModifierKey::None) , _VirtualKeyboardOptions(FVirtualKeyboardOptions()) , _VirtualKeyboardTrigger(EVirtualKeyboardTrigger::OnFocusByPointer) , _VirtualKeyboardDismissAction(EVirtualKeyboardDismissAction::TextChangeOnDismiss) , _TextShapingMethod() , _TextFlowDirection() , _OverflowPolicy() , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
85 Пустое тело функции.
```

<a id="sym-1562787"></a>

## SMultiLineEditableTextBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 88 · prototype

```
SMultiLineEditableTextBox::SLATE_STYLE_ARGUMENT(FEditableTextBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The styling of the textbox
```

<a id="sym-1562788"></a>

## SMultiLineEditableTextBox::GetText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 279 · function

```
FText SMultiLineEditableTextBox::GetText() const
```

Возвращает результат EditableText->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает EditableText->GetText()
```

<a id="sym-1562789"></a>

## SMultiLineEditableTextBox::GetPlainText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 289 · function

```
FText SMultiLineEditableTextBox::GetPlainText() const
```

Возвращает результат EditableText->GetPlainText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает EditableText->GetPlainText()
```

<a id="sym-1562790"></a>

## SMultiLineEditableTextBox::GetCurrentTextLine

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 299 · prototype

```
void SMultiLineEditableTextBox::GetCurrentTextLine(FString & OutTextLine) const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557571)

Комментарий исходника

```
Return the text line where the current cursor location is at.

@param  OutTextLine	Text string
```

<a id="sym-1562791"></a>

## SMultiLineEditableTextBox::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 302 · prototype

```
void SMultiLineEditableTextBox::SetStyle(const FEditableTextBoxStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557572)

Комментарий исходника

```
See attribute Style
```

<a id="sym-1562792"></a>

## SMultiLineEditableTextBox::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 305 · prototype

```
void SMultiLineEditableTextBox::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557573)

Комментарий исходника

```
See attribute TextStyle
```

<a id="sym-1562793"></a>

## SMultiLineEditableTextBox::SetText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 312 · prototype

```
void SMultiLineEditableTextBox::SetText(TAttribute<FText> InNewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557580)

Комментарий исходника

```
Sets the text string currently being edited 

@param  InNewText  The new text string
```

<a id="sym-1562794"></a>

## SMultiLineEditableTextBox::GetHintText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 319 · function

```
FText SMultiLineEditableTextBox::GetHintText() const
```

Возвращает результат EditableText->GetHintText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает EditableText->GetHintText()
```

<a id="sym-1562795"></a>

## SMultiLineEditableTextBox::SetHintText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 329 · prototype

```
void SMultiLineEditableTextBox::SetHintText(TAttribute<FText> InHintText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557581)

Комментарий исходника

```
Sets the text that appears when there is no text in the text box

@param  InHintText The hint text string
```

<a id="sym-1562796"></a>

## SMultiLineEditableTextBox::SetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 332 · prototype

```
void SMultiLineEditableTextBox::SetSearchText(TAttribute<FText> InSearchText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557582)

Комментарий исходника

```
Set the text that is currently being searched for (if any)
```

<a id="sym-1562797"></a>

## SMultiLineEditableTextBox::GetSearchText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 335 · prototype

```
FText SMultiLineEditableTextBox::GetSearchText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557583)

Комментарий исходника

```
Get the text that is currently being searched for (if any)
```

<a id="sym-1562798"></a>

## SMultiLineEditableTextBox::SetTextBoxForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 342 · prototype

```
void SMultiLineEditableTextBox::SetTextBoxForegroundColor(TAttribute<FSlateColor> InForegroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557584)

Комментарий исходника

```
Sets the text color and opacity (overrides Style)

@param  InForegroundColor 	The text color and opacity
```

<a id="sym-1562799"></a>

## SMultiLineEditableTextBox::SetTextBoxBackgroundColor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 349 · prototype

```
void SMultiLineEditableTextBox::SetTextBoxBackgroundColor(TAttribute<FSlateColor> InBackgroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557585)

Комментарий исходника

```
Sets the color of the background/border around the editable text (overrides Style) 

@param  InBackgroundColor 	The background/border color
```

<a id="sym-1562800"></a>

## SMultiLineEditableTextBox::SetReadOnlyForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 356 · prototype

```
void SMultiLineEditableTextBox::SetReadOnlyForegroundColor(TAttribute<FSlateColor> InReadOnlyForegroundColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557586)

Комментарий исходника

```
Sets the text color and opacity when read-only (overrides Style) 

@param  InReadOnlyForegroundColor 	The read-only text color and opacity
```

<a id="sym-1562801"></a>

## SMultiLineEditableTextBox::SetMaximumLength

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 363 · prototype

```
void SMultiLineEditableTextBox::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557587)

Комментарий исходника

```
Sets the maximum text length that will be accepted by the widget

@param  InMaximumLength		Length to check for. Only values superior to 0 will be taken into account, otherwise no length check will occur.
```

<a id="sym-1562802"></a>

## SMultiLineEditableTextBox::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 370 · prototype

```
void SMultiLineEditableTextBox::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557588)

Комментарий исходника

```
Sets whether to select word on the mouse double click

@param  InSelectWordOnMouseDoubleClick		Select word on the mouse double click
```

<a id="sym-1562803"></a>

## SMultiLineEditableTextBox::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 373 · prototype

```
void SMultiLineEditableTextBox::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557589)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1562804"></a>

## SMultiLineEditableTextBox::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 376 · prototype

```
void SMultiLineEditableTextBox::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557590)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1562805"></a>

## SMultiLineEditableTextBox::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 379 · prototype

```
void SMultiLineEditableTextBox::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557591)

Комментарий исходника

```
See WrapTextAt attribute
```

<a id="sym-1562806"></a>

## SMultiLineEditableTextBox::SetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 382 · prototype

```
void SMultiLineEditableTextBox::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557592)

Комментарий исходника

```
See AutoWrapText attribute
```

<a id="sym-1562807"></a>

## SMultiLineEditableTextBox::SetWrappingPolicy

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 385 · prototype

```
void SMultiLineEditableTextBox::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557593)

Комментарий исходника

```
Set WrappingPolicy attribute
```

<a id="sym-1562808"></a>

## SMultiLineEditableTextBox::SetLineHeightPercentage

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 388 · prototype

```
void SMultiLineEditableTextBox::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557594)

Комментарий исходника

```
See LineHeightPercentage attribute
```

<a id="sym-1562809"></a>

## SMultiLineEditableTextBox::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 391 · prototype

```
void SMultiLineEditableTextBox::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557595)

Комментарий исходника

```
See ApplyLineHeightToBottomLine attribute
```

<a id="sym-1562810"></a>

## SMultiLineEditableTextBox::SetMargin

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 394 · prototype

```
void SMultiLineEditableTextBox::SetMargin(TAttribute<FMargin> InMargin)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557596)

Комментарий исходника

```
See Margin attribute
```

<a id="sym-1562811"></a>

## SMultiLineEditableTextBox::SetJustification

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 397 · prototype

```
void SMultiLineEditableTextBox::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557597)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1562812"></a>

## SMultiLineEditableTextBox::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 400 · prototype

```
void SMultiLineEditableTextBox::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557598)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1562813"></a>

## SMultiLineEditableTextBox::SetAllowContextMenu

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 403 · prototype

```
void SMultiLineEditableTextBox::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557599)

Комментарий исходника

```
See the AllowContextMenu attribute
```

<a id="sym-1562814"></a>

## SMultiLineEditableTextBox::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 406 · prototype

```
void SMultiLineEditableTextBox::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557600)

Комментарий исходника

```
Set the VirtualKeyboardDismissAction attribute
```

<a id="sym-1562815"></a>

## SMultiLineEditableTextBox::SetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 409 · prototype

```
void SMultiLineEditableTextBox::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557601)

Комментарий исходника

```
Set the ReadOnly attribute
```

<a id="sym-1562816"></a>

## SMultiLineEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 412 · prototype

```
void SMultiLineEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557602)

Комментарий исходника

```
Set the FontFacesLoadingPaintPolicy argument
```

<a id="sym-1562817"></a>

## SMultiLineEditableTextBox::SetError

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 418 · prototype

```
void SMultiLineEditableTextBox::SetError(const FText & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557603)

Комментарий исходника

```
If InError is a non-empty string the TextBox will the ErrorReporting provided during construction
If no error reporting was provided, the TextBox will create a default error reporter.
```

<a id="sym-1562818"></a>

## SMultiLineEditableTextBox::SetError

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 419 · prototype

```
void SMultiLineEditableTextBox::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557604)

<a id="sym-1562819"></a>

## SMultiLineEditableTextBox::HasError

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 420 · prototype

```
bool SMultiLineEditableTextBox::HasError() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557606)

<a id="sym-1562820"></a>

## SMultiLineEditableTextBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 423 · prototype

```
bool SMultiLineEditableTextBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557608)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1562821"></a>

## SMultiLineEditableTextBox::HasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 424 · prototype

```
bool SMultiLineEditableTextBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557609)

<a id="sym-1562822"></a>

## SMultiLineEditableTextBox::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 425 · prototype

```
FReply SMultiLineEditableTextBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557610)

<a id="sym-1562823"></a>

## SMultiLineEditableTextBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 426 · prototype

```
FReply SMultiLineEditableTextBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557611)

<a id="sym-1562824"></a>

## SMultiLineEditableTextBox::AnyTextSelected

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 430 · prototype

```
bool SMultiLineEditableTextBox::AnyTextSelected() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557612)

Комментарий исходника

```
Query to see if any text is selected within the document
```

<a id="sym-1562825"></a>

## SMultiLineEditableTextBox::SelectAllText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 433 · prototype

```
void SMultiLineEditableTextBox::SelectAllText()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557613)

Комментарий исходника

```
Select all the text in the document
```

<a id="sym-1562826"></a>

## SMultiLineEditableTextBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 436 · prototype

```
void SMultiLineEditableTextBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557614)

Комментарий исходника

```
Clear the active text selection
```

<a id="sym-1562827"></a>

## SMultiLineEditableTextBox::GetSelectedText

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 439 · prototype

```
FText SMultiLineEditableTextBox::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557615)

Комментарий исходника

```
Get the currently selected text
```

<a id="sym-1562828"></a>

## SMultiLineEditableTextBox::InsertTextAtCursor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 442 · prototype

```
void SMultiLineEditableTextBox::InsertTextAtCursor(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557616)

Комментарий исходника

```
Insert the given text at the current cursor position, correctly taking into account new line characters
```

<a id="sym-1562829"></a>

## SMultiLineEditableTextBox::InsertTextAtCursor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 443 · prototype

```
void SMultiLineEditableTextBox::InsertTextAtCursor(const FString & InString)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557617)

<a id="sym-1562830"></a>

## SMultiLineEditableTextBox::InsertRunAtCursor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 446 · prototype

```
void SMultiLineEditableTextBox::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557618)

Комментарий исходника

```
Insert the given run at the current cursor position
```

<a id="sym-1562831"></a>

## SMultiLineEditableTextBox::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 449 · prototype

```
void SMultiLineEditableTextBox::GoTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557619)

Комментарий исходника

```
Move the cursor to the given location in the document
```

<a id="sym-1562832"></a>

## SMultiLineEditableTextBox::GoTo

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 452 · function

```
void SMultiLineEditableTextBox::GoTo(const ETextLocation NewLocation)
```

Передаёт управление EditableText->GoTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает EditableText->GoTo(NewLocation)
```

<a id="sym-1562833"></a>

## SMultiLineEditableTextBox::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 458 · prototype

```
void SMultiLineEditableTextBox::ScrollTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557620)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1562834"></a>

## SMultiLineEditableTextBox::ScrollTo

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 461 · function

```
void SMultiLineEditableTextBox::ScrollTo(const ETextLocation NewLocation)
```

Передаёт управление EditableText->ScrollTo с аргументами NewLocation. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает EditableText->ScrollTo(NewLocation)
```

<a id="sym-1562835"></a>

## SMultiLineEditableTextBox::ApplyToSelection

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 467 · prototype

```
void SMultiLineEditableTextBox::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557621)

Комментарий исходника

```
Apply the given style to the currently selected text (or insert a new run at the current cursor position if no text is selected)
```

<a id="sym-1562836"></a>

## SMultiLineEditableTextBox::BeginSearch

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 470 · prototype

```
void SMultiLineEditableTextBox::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase,const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557622)

Комментарий исходника

```
Begin a new text search (this is called automatically when the bound search text changes)
```

<a id="sym-1562837"></a>

## SMultiLineEditableTextBox::AdvanceSearch

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 473 · prototype

```
void SMultiLineEditableTextBox::AdvanceSearch(const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557623)

Комментарий исходника

```
Advance the current search to the next match (does nothing if not currently searching)
```

<a id="sym-1562838"></a>

## SMultiLineEditableTextBox::GetRunUnderCursor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 476 · prototype

```
TSharedPtr<const IRun> SMultiLineEditableTextBox::GetRunUnderCursor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557624)

Комментарий исходника

```
Get the run currently under the cursor, or null if there is no run currently under the cursor
```

<a id="sym-1562839"></a>

## SMultiLineEditableTextBox::GetSelectedRuns

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 479 · prototype

```
TArray<TSharedRef<const IRun>> SMultiLineEditableTextBox::GetSelectedRuns() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557625)

Комментарий исходника

```
Get the runs currently that are current selected, some of which may be only partially selected
```

<a id="sym-1562840"></a>

## SMultiLineEditableTextBox::GetCursorLocation

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 482 · prototype

```
FTextLocation SMultiLineEditableTextBox::GetCursorLocation() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557626)

Комментарий исходника

```
Get the interaction position of the cursor (where to insert, delete, etc, text from/to)
```

<a id="sym-1562841"></a>

## SMultiLineEditableTextBox::GetHScrollBar

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 485 · prototype

```
TSharedPtr<const SScrollBar> SMultiLineEditableTextBox::GetHScrollBar() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557627)

Комментарий исходника

```
Get the horizontal scroll bar widget
```

<a id="sym-1562842"></a>

## SMultiLineEditableTextBox::GetVScrollBar

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 488 · prototype

```
TSharedPtr<const SScrollBar> SMultiLineEditableTextBox::GetVScrollBar() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557628)

Комментарий исходника

```
Get the vertical scroll bar widget
```

<a id="sym-1562843"></a>

## SMultiLineEditableTextBox::Refresh

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 491 · prototype

```
void SMultiLineEditableTextBox::Refresh()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557629)

Комментарий исходника

```
Refresh this text box immediately, rather than wait for the usual caching mechanisms to take affect on the text Tick
```

<a id="sym-1562844"></a>

## SMultiLineEditableTextBox::SetOnKeyCharHandler

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 498 · prototype

```
void SMultiLineEditableTextBox::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557630)

Комментарий исходника

```
Sets the OnKeyCharHandler to provide first chance handling of the SMultiLineEditableText's OnKeyChar event

@param InOnKeyCharHandler			Delegate to call during OnKeyChar event
```

<a id="sym-1562845"></a>

## SMultiLineEditableTextBox::SetOnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 505 · prototype

```
void SMultiLineEditableTextBox::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557631)

Комментарий исходника

```
Sets the OnKeyDownHandler to provide first chance handling of the SMultiLineEditableText's OnKeyDown event

@param InOnKeyDownHandler			Delegate to call during OnKeyDown event
```

<a id="sym-1562846"></a>

## SMultiLineEditableTextBox::ForceScroll

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 511 · prototype

```
void SMultiLineEditableTextBox::ForceScroll(int32 UserIndex,float ScrollAxisMagnitude)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557632)

<a id="sym-1562847"></a>

## SMultiLineEditableTextBox::OnEditableTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 515 · prototype

```
void SMultiLineEditableTextBox::OnEditableTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557633)

Комментарий исходника

```
Callback for the editable text's OnTextChanged event
```

<a id="sym-1562848"></a>

## SMultiLineEditableTextBox::OnEditableTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 518 · prototype

```
void SMultiLineEditableTextBox::OnEditableTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557634)

Комментарий исходника

```
Callback when the editable text is committed.
```

<a id="sym-1562849"></a>

## SMultiLineEditableTextBox::DeterminePadding

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 595 · prototype

```
FMargin SMultiLineEditableTextBox::DeterminePadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557574)

<a id="sym-1562850"></a>

## SMultiLineEditableTextBox::DetermineHScrollBarPadding

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 596 · prototype

```
FMargin SMultiLineEditableTextBox::DetermineHScrollBarPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557575)

<a id="sym-1562851"></a>

## SMultiLineEditableTextBox::DetermineVScrollBarPadding

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 597 · prototype

```
FMargin SMultiLineEditableTextBox::DetermineVScrollBarPadding() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557576)

<a id="sym-1562852"></a>

## SMultiLineEditableTextBox::DetermineFont

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 598 · prototype

```
FSlateFontInfo SMultiLineEditableTextBox::DetermineFont() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557577)

<a id="sym-1562853"></a>

## SMultiLineEditableTextBox::DetermineBackgroundColor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 599 · prototype

```
FSlateColor SMultiLineEditableTextBox::DetermineBackgroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557578)

<a id="sym-1562854"></a>

## SMultiLineEditableTextBox::DetermineForegroundColor

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 600 · prototype

```
FSlateColor SMultiLineEditableTextBox::DetermineForegroundColor() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557579)

<a id="sym-1562855"></a>

## SMultiLineEditableTextBox::DetermineBorderImage

Source/Runtime/Slate/Public/Widgets/Input/SMultiLineEditableTextBox.h, строка 612 · prototype

```
const FSlateBrush * SMultiLineEditableTextBox::DetermineBorderImage() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557607)

Комментарий исходника

```
@return Border image for the text box based on the hovered and focused state
```

<a id="sym-1562856"></a>

## SNumericDropDown::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 27 · prototype

```
SNumericDropDown::DECLARE_DELEGATE_OneParam(FOnValueChanged,NumericType)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562857"></a>

## SNumericDropDown::FNamedValue::FNamedValue

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 38 · function

```
SNumericDropDown::FNamedValue::FNamedValue(NumericType InValue,FText InName,FText InDescription)
```

AST · строки 38–43

```
40 Записывает в Value значение InValue
41 Записывает в Name значение InName
42 Записывает в Description значение InDescription
```

<a id="sym-1562858"></a>

## SNumericDropDown::FNamedValue::GetValue

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 45 · function

```
NumericType SNumericDropDown::FNamedValue::GetValue() const
```

AST · строки 45–48

```
47 Возвращает Value
```

<a id="sym-1562859"></a>

## SNumericDropDown::FNamedValue::GetName

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 50 · function

```
FText SNumericDropDown::FNamedValue::GetName() const
```

AST · строки 50–53

```
52 Возвращает Name
```

<a id="sym-1562860"></a>

## SNumericDropDown::FNamedValue::GetDescription

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 55 · function

```
FText SNumericDropDown::FNamedValue::GetDescription() const
```

AST · строки 55–58

```
57 Возвращает Description
```

<a id="sym-1562861"></a>

## SNumericDropDown::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 67 · function

```
SNumericDropDown::SLATE_BEGIN_ARGS(SNumericDropDown<NumericType>)
```

AST · строки 67–73

```
68 Инициализирует — : _DropDownValues() , _LabelText() , _Orientation( EOrientation::Orient_Horizontal ) , _MinDesiredValueWidth( 40 ) , _bShowNamedValue(false)
73 Пустое тело функции.
```

<a id="sym-1562862"></a>

## SNumericDropDown::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 76 · function

```
SNumericDropDown::SLATE_ARGUMENT(TArray<FNamedValue>,DropDownValues)
```

Границы Ctags · строки 76–145

```
94 Записывает в DropDownValues значение InArgs._DropDownValues
95 Записывает в LabelText значение InArgs._LabelText
96 Записывает в Orientation значение InArgs._Orientation
97 Записывает в bShowNamedValue значение InArgs._bShowNamedValue
98 Записывает в Value значение InArgs._Value
99 Записывает в OnValueChanged значение InArgs._OnValueChanged
101 Операция — ChildSlot [ SNew( SVerticalBox ) // Vertical Label + SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 0, 0, 0, 3 ) ) [ SNew( STextBlock ) .Text(LabelText) .Visibility(this, &SNumericDropDown<NumericType>::GetLabelVisibility, EOrientation::Orient_Vertical) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) // Horizontal Icon Label + SHorizontalBox::Slot() .VAlign( EVerticalAlignment::VAlign_Center ) .AutoWidth() .Padding( FMargin( 0, 0, 3, 0 ) ) [ SNew( STextBlock ) .Text(LabelText) .Visibility( this, &SNumericDropDown<NumericType>::GetLabelVisibility, EOrientation::Orient_Horizontal ) ] + SHorizontalBox::Slot() [ SNew( SComboButton ) .ContentPadding( 1 ) .OnGetMenuContent( this, &SNumericDropDown<NumericType>::BuildMenu ) .ButtonContent() [ SNew( SEditableTextBox ) .MinDesiredWidth( InArgs._MinDesiredValueWidth ) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text( this, &SNumericDropDown<NumericType>::GetValueText ) .OnTextCommitted( this, &SNumericDropDown<NumericType>::ValueTextComitted ) ] ] ] ]
```

<a id="sym-1562863"></a>

## SNumericDropDown::GetLabelVisibility

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 148 · function

```
EVisibility SNumericDropDown::GetLabelVisibility(EOrientation LabelOrientation) const
```

AST · строки 148–153

```
150 Возвращает Orientation.Get() == LabelOrientation ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1562864"></a>

## SNumericDropDown::GetValueText

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 155 · function

```
FText SNumericDropDown::GetValueText() const
```

AST · строки 155–168

```
157 Если (bShowNamedValue.Get())
159   Перебор — for ( FNamedValue DropDownValue : DropDownValues )
161     Если (FMath::IsNearlyEqual(DropDownValue.GetValue(), Value.Get()))
163       Возвращает DropDownValue.GetName()
167 Возвращает FText::AsNumber( Value.Get() )
```

<a id="sym-1562865"></a>

## SNumericDropDown::ValueTextComitted

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 170 · function

```
void SNumericDropDown::ValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 170–178

```
172 Если ( InNewText.IsNumeric() )
174   Объявляет — NumericType NewValue;
175   Вызывает TTypeFromString<NumericType>::FromString( NewValue, *InNewText.ToString() )
176   Вызывает OnValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-1562866"></a>

## SNumericDropDown::BuildMenu

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 180 · function

```
TSharedRef<SWidget> SNumericDropDown::BuildMenu()
```

AST · строки 180–191

```
182 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
184 Перебор — for ( FNamedValue DropDownValue : DropDownValues )
186   Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SNumericDropDown::SetValue, DropDownValue.GetValue()));
187   Вызывает MenuBuilder.AddMenuEntry(DropDownValue.GetName(), DropDownValue.GetDescription(), FSlateIcon(), MenuAction)
190 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1562867"></a>

## SNumericDropDown::SetValue

Source/Runtime/Slate/Public/Widgets/Input/SNumericDropDown.h, строка 193 · function

```
void SNumericDropDown::SetValue(NumericType InValue)
```

AST · строки 193–197

```
195 Вызывает FSlateApplication::Get().ClearKeyboardFocus( EFocusCause::Cleared )
196 Вызывает OnValueChanged.ExecuteIfBound(InValue)
```

<a id="sym-1562868"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 37 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1562869"></a>

## SNumericEntryBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 57 · prototype

```
SNumericEntryBox::DECLARE_DELEGATE_OneParam(FOnValueChanged,NumericType)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562870"></a>

## SNumericEntryBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 60 · prototype

```
SNumericEntryBox::DECLARE_DELEGATE_TwoParams(FOnValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562871"></a>

## SNumericEntryBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 63 · prototype

```
SNumericEntryBox::DECLARE_DELEGATE_OneParam(FOnUndeterminedValueChanged,FText)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUndeterminedValueChanged,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562872"></a>

## SNumericEntryBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 66 · prototype

```
SNumericEntryBox::DECLARE_DELEGATE_TwoParams(FOnUndeterminedValueCommitted,FText,ETextCommit::Type)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUndeterminedValueCommitted,FText,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562873"></a>

## SNumericEntryBox::DECLARE_DELEGATE_FourParams

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 69 · prototype

```
SNumericEntryBox::DECLARE_DELEGATE_FourParams(FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDynamicSliderMinMaxValueChanged,NumericType,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1562874"></a>

## SNumericEntryBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 81 · function

```
SNumericEntryBox::SLATE_BEGIN_ARGS(SNumericEntryBox<NumericType>)
```

AST · строки 81–113

```
82 Инициализирует — : _EditableTextBoxStyle( &FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox") ) , _SpinBoxStyle(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("NumericEntrySpinBox") ) , _Label() , _LabelVAlign( VAlign_Fill ) , _Justification(ETextJustify::Left) , _LabelLocation(ELabelLocation::Outside) , _LabelPadding(FMargin(3.f,0.f) ) , _BorderForegroundColor(FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("NumericEntrySpinBox").ForegroundColor) , _BorderBackgroundColor(FLinearColor::White) , _UndeterminedString( SNumericEntryBox<NumericType>::DefaultUndeterminedString ) , _AllowSpin(false) , _ShiftMultiplier(10.f) , _CtrlMultiplier(0.1f) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _Delta(NumericType(0)) , _MinFractionalDigits(DefaultMinFractionalDigits) , _MaxFractionalDigits(DefaultMaxFractionalDigits) , _MinValue(TNumericLimits<NumericType>::Lowest()) , _MaxValue(TNumericLimits<NumericType>::Max()) , _MinSliderValue(NumericType(0)) , _MaxSliderValue(NumericType(100)) , _SliderExponent(1.f) , _AllowWheel(true) , _PreventThrottling(false) , _BroadcastValueChangesPerKey(false) , _MinDesiredValueWidth(0.f) , _DisplayToggle(false) , _ToggleChecked(ECheckBoxState::Checked) , _TogglePadding(FMargin(1.f,0.f,1.f,0.f) ) , _ToolTipTextFormat(TOptional<FTextFormat>())
113 Пустое тело функции.
```

<a id="sym-1562875"></a>

## SNumericEntryBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 116 · function

```
SNumericEntryBox::SLATE_STYLE_ARGUMENT(FEditableTextBoxStyle,EditableTextBoxStyle)
```

Границы Ctags · строки 116–218

```
217 Пустое тело функции.
```

<a id="sym-1562876"></a>

## SNumericEntryBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 220 · function

```
void SNumericEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 220–448

```
222 Вызывает check(InArgs._EditableTextBoxStyle)
224 Записывает в OnValueChanged значение InArgs._OnValueChanged
225 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
226 Записывает в OnUndeterminedValueChanged значение InArgs._OnUndeterminedValueChanged
227 Записывает в OnUndeterminedValueCommitted значение InArgs._OnUndeterminedValueCommitted
228 Записывает в ValueAttribute значение InArgs._Value
229 Записывает в UndeterminedString значение InArgs._UndeterminedString
230 Записывает в MinDesiredValueWidth значение InArgs._MinDesiredValueWidth
231 Записывает в BorderImageNormal значение &InArgs._EditableTextBoxStyle->BackgroundImageNormal
232 Записывает в BorderImageHovered значение &InArgs._EditableTextBoxStyle->BackgroundImageHovered
233 Записывает в BorderImageFocused значение &InArgs._EditableTextBoxStyle->BackgroundImageFocused
234 Записывает в Interface значение InArgs._TypeInterface.IsValid() ? InArgs._TypeInterface : MakeShareable( new TDefaultNumericTypeInterface<NumericType> )
236 Если (InArgs._TypeInterface.IsValid() && Interface->GetOnSettingChanged())
238   Вызывает Interface->GetOnSettingChanged()->AddSP(this, &SNumericEntryBox::ResetCachedValueString)
241 Записывает в MinFractionalDigits значение (InArgs._MinFractionalDigits.Get().IsSet()) ? InArgs._MinFractionalDigits : DefaultMinFractionalDigits
242 Записывает в MaxFractionalDigits значение (InArgs._MaxFractionalDigits.Get().IsSet()) ? InArgs._MaxFractionalDigits : DefaultMaxFractionalDigits
243 Вызывает SetMinFractionalDigits(MinFractionalDigits)
244 Вызывает SetMaxFractionalDigits(MaxFractionalDigits)
246 Записывает в ToolTipTextFormat значение InArgs._ToolTipTextFormat
248 Записывает в CachedExternalValue значение ValueAttribute.Get()
249 Если (CachedExternalValue.IsSet())
251   Записывает в CachedValueString значение Interface->ToString(CachedExternalValue.GetValue())
253 Записывает в bCachedValueStringDirty значение false
255 Объявляет — const bool bDisplayToggle = InArgs._DisplayToggle;
256 Если (bDisplayToggle)
258   Вызывает SAssignNew(ToggleCheckBox, SCheckBox) .Padding(FMargin(0.f, 0.f, 2.f, 0.f)) .IsChecked(InArgs._ToggleChecked) .OnCheckStateChanged(this, &SNumericEntryBox::HandleToggleCheckBoxChanged, InArgs._OnToggleChanged)
264 Объявляет — const bool bAllowSpin = InArgs._AllowSpin;
265 Объявляет — TSharedPtr<SWidget> FinalWidget;
267 Если ( bAllowSpin )
269   Вызывает SAssignNew(SpinBox, SSpinBox<NumericType>) .Style(InArgs._SpinBoxStyle) .Font(InArgs._Font.IsSet() ? InArgs._Font : InArgs._EditableTextBoxStyle->TextStyle.Font) .Value(this, &SNumericEntryBox<NumericType>::OnGetValueForSpinBox) .Delta(InArgs._Delta) .ShiftMultiplier(InArgs._ShiftMultiplier) .CtrlMultiplier(InArgs._CtrlMultiplier) .LinearDeltaSensitivity(InArgs._LinearDeltaSensitivity) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(InArgs._SupportDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(InArgs._OnDynamicSliderMaxValueChanged) .OnDynamicSliderMinValueChanged(InArgs._OnDynamicSliderMinValueChanged) .OnValueChanged(OnValueChanged) .OnValueCommitted(OnValueCommitted) .MinFractionalDigits(MinFractionalDigits) .MaxFractionalDigits(MaxFractionalDigits) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .MaxValue(InArgs._MaxValue) .MinValue(InArgs._MinValue) .ContextMenuExtender(InArgs._ContextMenuExtender) .SliderExponent(InArgs._SliderExponent) .SliderExponentNeutralValue(InArgs._SliderExponentNeutralValue) .EnableWheel(InArgs._AllowWheel) .PreventThrottling(InArgs._PreventThrottling) .BroadcastValueChangesPerKey(InArgs._BroadcastValueChangesPerKey) .WheelStep(InArgs._WheelStep) .OnBeginSliderMovement(InArgs._OnBeginSliderMovement) .OnEndSliderMovement(InArgs._OnEndSliderMovement) .MinDesiredWidth(InArgs._MinDesiredValueWidth) .TypeInterface(Interface) .ToolTipText(this, &SNumericEntryBox<NumericType>::GetToolTipText)
304 Вызывает SAssignNew(EditableText, SEditableText) .Text(this, &SNumericEntryBox<NumericType>::OnGetValueForTextBox) .ToolTipText(this, &SNumericEntryBox<NumericType>::GetToolTipText) .ColorAndOpacity(InArgs._EditableTextBoxStyle->ForegroundColor) .Visibility(bAllowSpin ? EVisibility::Collapsed : EVisibility::Visible) .Font(InArgs._Font.IsSet() ? InArgs._Font : InArgs._EditableTextBoxStyle->TextStyle.Font) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextChanged(this, &SNumericEntryBox<NumericType>::OnTextChanged) .OnTextCommitted(this, &SNumericEntryBox<NumericType>::OnTextCommitted) .SelectAllTextOnCommit(true) .ContextMenuExtender(InArgs._ContextMenuExtender) .Justification(InArgs._Justification) .MinDesiredWidth(InArgs._MinDesiredValueWidth)
319 Объявляет — TSharedRef<SOverlay> Overlay = SNew(SOverlay);
322 Если ( bAllowSpin )
324   Операция — Overlay->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SpinBox.ToSharedRef() ]
333 Объявляет — TAttribute<FMargin> TextMargin = InArgs._OverrideTextMargin.IsSet() ? InArgs._OverrideTextMargin : InArgs._EditableTextBoxStyle->Padding;
335 Операция — Overlay->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(TextMargin) [ EditableText.ToSharedRef() ]
343 Объявляет — TSharedPtr<SWidget> MainContents;
345 Объявляет — const bool bHasLabel = InArgs._Label.Widget != SNullWidget::NullWidget;
347 Объявляет — bool bHasInsideLabel = false;
348 Если (bHasLabel && InArgs._LabelLocation == ELabelLocation::Inside)
350   Записывает в bHasInsideLabel значение true
352   Операция — Overlay->AddSlot() .HAlign(HAlign_Left) .VAlign(InArgs._LabelVAlign) .Padding(InArgs._LabelPadding) [ InArgs._Label.Widget ]
362 Если (bAllowSpin && !bHasInsideLabel)
364   Записывает в MainContents значение Overlay
366 Иначе
368   Записывает в MainContents значение SNew(SBorder) .BorderImage(this, &SNumericEntryBox<NumericType>::GetBorderImage) .BorderBackgroundColor(InArgs._BorderBackgroundColor) .ForegroundColor(InArgs._BorderForegroundColor) .Padding(0.f) [ Overlay ]
379 Если (!bHasLabel || bHasInsideLabel)
381   Если (bDisplayToggle)
383     Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(InArgs._TogglePadding) [ ToggleCheckBox.ToSharedRef() ] + SHorizontalBox::Slot() [ MainContents.ToSharedRef() ] ]
400   Иначе
402     Операция — ChildSlot [ MainContents.ToSharedRef() ]
408 Иначе
410   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
412   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(InArgs._LabelVAlign) .Padding(InArgs._LabelPadding) [ InArgs._Label.Widget ]
421   Если (bDisplayToggle)
423     Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(InArgs._TogglePadding) [ ToggleCheckBox.ToSharedRef() ]
433   Операция — HorizontalBox->AddSlot() [ MainContents.ToSharedRef() ]
438   Операция — ChildSlot [ HorizontalBox ]
444 Если (bDisplayToggle)
446   Вызывает HandleToggleCheckBoxChanged(InArgs._ToggleChecked.Get(), FOnCheckStateChanged())
```

<a id="sym-1562877"></a>

## SNumericEntryBox::BuildLabel

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 450 · function

```
TSharedRef<SWidget> SNumericEntryBox::BuildLabel(TAttribute<FText> LabelText,const FSlateColor & ForegroundColor,const FSlateColor & BackgroundColor)
```

AST · строки 450–465

```
452 Возвращает SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FCoreStyle::Get().GetBrush("NumericEntrySpinBox.Decorator")) .BorderBackgroundColor(BackgroundColor) .ForegroundColor(ForegroundColor) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(1.f, 0.f, 6.f, 0.f)) [ SNew(STextBlock) .Text(LabelText) ]
```

<a id="sym-1562878"></a>

## SNumericEntryBox::BuildNarrowColorLabel

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 468 · function

```
TSharedRef<SWidget> SNumericEntryBox::BuildNarrowColorLabel(FLinearColor LabelColor)
```

AST · строки 468–477

```
470 Возвращает SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FAppStyle::Get().GetBrush("NumericEntrySpinBox.NarrowDecorator")) .BorderBackgroundColor(LabelColor) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-1562879"></a>

## SNumericEntryBox::GetSpinBox

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 481 · function

```
TSharedPtr<SWidget> SNumericEntryBox::GetSpinBox() const
```

AST · строки 481–481

```
481 Возвращает SpinBox
```

<a id="sym-1562880"></a>

## SNumericEntryBox::GetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 484 · function

```
int32 SNumericEntryBox::GetMinFractionalDigits() const
```

Возвращает результат Interface->GetMinFractionalDigits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает Interface->GetMinFractionalDigits()
```

<a id="sym-1562881"></a>

## SNumericEntryBox::SetMinFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 485 · function

```
void SNumericEntryBox::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & InMinFractionalDigits)
```

AST · строки 485–489

```
487 Вызывает Interface->SetMinFractionalDigits((InMinFractionalDigits.Get().IsSet()) ? InMinFractionalDigits.Get() : MinFractionalDigits)
488 Записывает в bCachedValueStringDirty значение true
```

<a id="sym-1562882"></a>

## SNumericEntryBox::GetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 492 · function

```
int32 SNumericEntryBox::GetMaxFractionalDigits() const
```

Возвращает результат Interface->GetMaxFractionalDigits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает Interface->GetMaxFractionalDigits()
```

<a id="sym-1562883"></a>

## SNumericEntryBox::SetMaxFractionalDigits

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 493 · function

```
void SNumericEntryBox::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & InMaxFractionalDigits)
```

AST · строки 493–497

```
495 Вызывает Interface->SetMaxFractionalDigits((InMaxFractionalDigits.Get().IsSet()) ? InMaxFractionalDigits.Get() : MaxFractionalDigits)
496 Записывает в bCachedValueStringDirty значение true
```

<a id="sym-1562884"></a>

## SNumericEntryBox::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 503 · function

```
bool SNumericEntryBox::SupportsKeyboardFocus() const
```

AST · строки 503–506

```
505 Возвращает StaticCastSharedPtr<SWidget>(EditableText)->SupportsKeyboardFocus()
```

<a id="sym-1562885"></a>

## SNumericEntryBox::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 508 · function

```
FReply SNumericEntryBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 508–530

```
510 Объявляет — FReply Reply = FReply::Handled();
513 Объявляет — TSharedPtr<SWidget> FocusWidget;
514 Если (SpinBox.IsValid() && SpinBox->GetVisibility() == EVisibility::Visible)
516   Записывает в FocusWidget значение SpinBox
518 Иначе
520   Записывает в FocusWidget значение EditableText
523 Если ( InFocusEvent.GetCause() != EFocusCause::Cleared )
526   Вызывает Reply.SetUserFocus(FocusWidget.ToSharedRef(), InFocusEvent.GetCause())
529 Возвращает Reply
```

<a id="sym-1562886"></a>

## SNumericEntryBox::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 532 · function

```
FReply SNumericEntryBox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 532–542

```
534 Объявляет — FKey Key = InKeyEvent.GetKey();
536 Если ( Key == EKeys::Escape && EditableText->HasKeyboardFocus() )
538   Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Cleared)
541 Возвращает FReply::Unhandled()
```

<a id="sym-1562887"></a>

## SNumericEntryBox::GetLabel

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 549 · function

```
FString SNumericEntryBox::GetLabel() const
```

AST · строки 549–553

```
552 Возвращает LabelAttribute.Get().GetValue()
```

<a id="sym-1562888"></a>

## SNumericEntryBox::OnGetValueForSpinBox

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 558 · function

```
NumericType SNumericEntryBox::OnGetValueForSpinBox() const
```

AST · строки 558–569

```
560 Объявляет — const auto& Value = ValueAttribute.Get();
563 Если ( Value.IsSet() == true )
565   Возвращает Value.GetValue()
568 Возвращает 0
```

<a id="sym-1562889"></a>

## SNumericEntryBox::SetCachedString

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 571 · function

```
void SNumericEntryBox::SetCachedString(const NumericType CurrentValue)
```

AST · строки 571–579

```
573 Если (!CachedExternalValue.IsSet() || CachedExternalValue.GetValue() != CurrentValue || bCachedValueStringDirty)
575   Записывает в CachedExternalValue значение CurrentValue
576   Записывает в CachedValueString значение Interface->ToString(CurrentValue)
577   Записывает в bCachedValueStringDirty значение false
```

<a id="sym-1562890"></a>

## SNumericEntryBox::GetCachedString

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 581 · function

```
FString SNumericEntryBox::GetCachedString(const NumericType CurrentValue) const
```

AST · строки 581–585

```
583 Объявляет — const bool bUseCachedString = CachedExternalValue.IsSet() && CurrentValue == CachedExternalValue.GetValue() && !bCachedValueStringDirty;
584 Возвращает bUseCachedString ? CachedValueString : Interface->ToString(CurrentValue)
```

<a id="sym-1562891"></a>

## SNumericEntryBox::GetToolTipText

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 587 · function

```
FText SNumericEntryBox::GetToolTipText() const
```

AST · строки 587–625

```
589 Объявляет — const TOptional<NumericType>& Value = ValueAttribute.Get();
591 Ветка препроцессора — #if WITH_EDITOR
592   Если (std::is_floating_point_v<NumericType>)
594     Если (Value.IsSet() && CachedValueString.Contains(TEXT("...")))
596       Объявляет — NumericType NumericValue = Value.GetValue();
597       Объявляет — FString ValueScientificStr = FString::Printf(TEXT("%e"), NumericValue);
605       Возвращает FText::Format(NSLOCTEXT("SNumericEntryBox", "NearZeroWarning_ToolTip", "Exact value: {0}. Set value or reimport after updating source content to change."), FText::FromString(ValueScientificStr))
610 Если (Value.IsSet() == true)
612   Объявляет — NumericType CurrentValue = Value.GetValue();
614   Объявляет — FText CurrentValueText = FText::FromString(GetCachedString(CurrentValue));
616   Если (ToolTipTextFormat.Get().IsSet())
618     Возвращает FText::Format(ToolTipTextFormat.Get().GetValue(), CurrentValueText)
621   Возвращает CurrentValueText
624 Возвращает FText::GetEmpty()
```

<a id="sym-1562892"></a>

## SNumericEntryBox::OnGetValueForTextBox

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 630 · function

```
FText SNumericEntryBox::OnGetValueForTextBox() const
```

AST · строки 630–647

```
632 Если ( EditableText->GetVisibility() == EVisibility::Visible )
634   Объявляет — const TOptional<NumericType>& Value = ValueAttribute.Get();
635   Если (Value.IsSet() == true)
637     Возвращает FText::FromString(GetCachedString(Value.GetValue()))
639   Иначе
641     Возвращает UndeterminedString
646 Возвращает FText::GetEmpty()
```

<a id="sym-1562893"></a>

## SNumericEntryBox::OnTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 653 · function

```
void SNumericEntryBox::OnTextChanged(const FText & NewValue)
```

AST · строки 653–665

```
655 Объявляет — const auto& Value = ValueAttribute.Get();
657 Если (Value.IsSet() || !OnUndeterminedValueChanged.IsBound())
659   Вызывает SendChangesFromText( NewValue, false, ETextCommit::Default )
661 Иначе
663   Вызывает OnUndeterminedValueChanged.Execute(NewValue)
```

<a id="sym-1562894"></a>

## SNumericEntryBox::OnTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 670 · function

```
void SNumericEntryBox::OnTextCommitted(const FText & NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 670–682

```
672 Объявляет — const auto& Value = ValueAttribute.Get();
674 Если (Value.IsSet() || !OnUndeterminedValueCommitted.IsBound())
676   Вызывает SendChangesFromText( NewValue, true, CommitInfo )
678 Иначе
680   Вызывает OnUndeterminedValueCommitted.Execute(NewValue, CommitInfo)
```

<a id="sym-1562895"></a>

## SNumericEntryBox::GetBorderImage

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 687 · function

```
const FSlateBrush * SNumericEntryBox::GetBorderImage() const
```

AST · строки 687–711

```
689 Объявляет — TSharedPtr<const SWidget> EditingWidget;
691 Если (SpinBox.IsValid() && SpinBox->GetVisibility() == EVisibility::Visible)
693   Записывает в EditingWidget значение SpinBox
695 Иначе
697   Записывает в EditingWidget значение EditableText
700 Если ( EditingWidget->HasKeyboardFocus() )
702   Возвращает BorderImageFocused
705 Если ( EditingWidget->IsHovered() )
707   Возвращает BorderImageHovered
710 Возвращает BorderImageNormal
```

<a id="sym-1562896"></a>

## SNumericEntryBox::SendChangesFromText

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 719 · function

```
void SNumericEntryBox::SendChangesFromText(const FText & NewValue,bool bCommit,ETextCommit::Type CommitInfo)
```

AST · строки 719–742

```
721 Если (NewValue.IsEmpty())
723   Завершает вызов без значения
726 Объявляет — TOptional<NumericType> ExistingValue = ValueAttribute.Get();
727 Объявляет — TOptional<NumericType> NumericValue = Interface->FromString(NewValue.ToString(), ExistingValue.Get(0));
729 Если (NumericValue.IsSet())
731   Вызывает SetCachedString(NumericValue.GetValue())
733   Если (bCommit)
735     Вызывает OnValueCommitted.ExecuteIfBound(NumericValue.GetValue(), CommitInfo)
737   Иначе
739     Вызывает OnValueChanged.ExecuteIfBound(NumericValue.GetValue())
```

<a id="sym-1562897"></a>

## SNumericEntryBox::Tick

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 747 · function

```
void SNumericEntryBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 747–792

```
750 Ветка препроцессора — #if WITH_EDITOR
751   Если (std::is_floating_point_v<NumericType>)
753     Если (!GetPersistentState().IsProjectContent() && !Interface->GetIndicateNearlyInteger())
755       Вызывает Interface->SetIndicateNearlyInteger(true)
756       Записывает в bCachedValueStringDirty значение true
758       Если (SpinBox.IsValid())
760         Вызывает SpinBox->ResetCachedValueString()
766 Объявляет — const TOptional<NumericType>& Value = ValueAttribute.Get();
767 Если (Value.IsSet() == true)
769   Вызывает SetCachedString(Value.GetValue())
773 Если (SpinBox.IsValid())
775   Если (Value.IsSet() == true)
777     Если (SpinBox->GetVisibility() != EVisibility::Visible)
780       Вызывает SpinBox->SetVisibility( EVisibility::Visible )
782       Вызывает EditableText->SetVisibility( EVisibility::Collapsed )
785   Иначе
788     Вызывает SpinBox->SetVisibility(EVisibility::Collapsed)
789     Вызывает EditableText->SetVisibility(EVisibility::Visible)
```

<a id="sym-1562898"></a>

## SNumericEntryBox::IsToggleEnabled

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 794 · function

```
bool SNumericEntryBox::IsToggleEnabled() const
```

AST · строки 794–801

```
796 Если (!IsEnabled())
798   Возвращает false
800 Возвращает ToggleCheckBox->IsChecked()
```

<a id="sym-1562899"></a>

## SNumericEntryBox::HandleToggleCheckBoxChanged

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 803 · function

```
void SNumericEntryBox::HandleToggleCheckBoxChanged(ECheckBoxState InCheckState,FOnCheckStateChanged OnToggleChanged) const
```

AST · строки 803–817

```
805 Если (SpinBox.IsValid())
807   Вызывает SpinBox->SetEnabled(InCheckState == ECheckBoxState::Checked)
809 Если (EditableText.IsValid())
811   Вызывает EditableText->SetEnabled(InCheckState == ECheckBoxState::Checked)
813 Если (OnToggleChanged.IsBound())
815   Вызывает OnToggleChanged.Execute(InCheckState)
```

<a id="sym-1562900"></a>

## SNumericEntryBox::ResetCachedValueString

Source/Runtime/Slate/Public/Widgets/Input/SNumericEntryBox.h, строка 819 · function

```
void SNumericEntryBox::ResetCachedValueString()
```

AST · строки 819–825

```
821 Если (ValueAttribute.Get().IsSet())
823   Записывает в bCachedValueStringDirty значение true
```

<a id="sym-1562901"></a>

## SRichTextHyperlink::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 23 · function

```
SRichTextHyperlink::SLATE_BEGIN_ARGS(SRichTextHyperlink)
```

AST · строки 23–29

```
24 Инициализирует — : _Text() , _Style(&FCoreStyle::Get().GetWidgetStyle< FHyperlinkStyle >("Hyperlink")) , _OnNavigate() , _TextShapingMethod() , _TextFlowDirection()
29 Пустое тело функции.
```

<a id="sym-1562902"></a>

## SRichTextHyperlink::Construct

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 39 · function

```
void SRichTextHyperlink::Construct(const FArguments & InArgs,const TSharedRef<FSlateHyperlinkRun::FWidgetViewModel> & InViewModel)
```

AST · строки 39–52

```
41 Записывает в ViewModel значение InViewModel
43 Вызывает SHyperlink::Construct( SHyperlink::FArguments() .Text( InArgs._Text ) .Style( InArgs._Style ) .Padding( FMargin(0)) .OnNavigate( InArgs._OnNavigate ) .TextShapingMethod( InArgs._TextShapingMethod ) .TextFlowDirection( InArgs._TextFlowDirection ) )
```

<a id="sym-1562903"></a>

## SRichTextHyperlink::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 54 · function

```
void SRichTextHyperlink::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–58

```
56 Вызывает SHyperlink::OnMouseEnter( MyGeometry, MouseEvent )
57 Вызывает ViewModel->SetIsHovered( IsHovered() )
```

<a id="sym-1562904"></a>

## SRichTextHyperlink::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 60 · function

```
void SRichTextHyperlink::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 60–64

```
62 Вызывает SHyperlink::OnMouseLeave( MouseEvent )
63 Вызывает ViewModel->SetIsHovered( IsHovered() )
```

<a id="sym-1562905"></a>

## SRichTextHyperlink::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 66 · function

```
FReply SRichTextHyperlink::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 66–72

```
68 Объявляет — FReply Reply = SHyperlink::OnMouseButtonDown( MyGeometry, MouseEvent );
69 Вызывает ViewModel->SetIsPressed( IsPressed() )
71 Возвращает Reply
```

<a id="sym-1562906"></a>

## SRichTextHyperlink::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Input/SRichTextHyperlink.h, строка 74 · function

```
FReply SRichTextHyperlink::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–80

```
76 Объявляет — FReply Reply = SHyperlink::OnMouseButtonUp( MyGeometry, MouseEvent );
77 Вызывает ViewModel->SetIsPressed( IsPressed() )
79 Возвращает Reply
```

<a id="sym-1562907"></a>

## SNumericRotatorInputBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 29 · prototype

```
SNumericRotatorInputBox::DECLARE_DELEGATE_OneParam(FOnNumericValueChanged,NumericType)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueChanged,NumericType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562908"></a>

## SNumericRotatorInputBox::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 32 · prototype

```
SNumericRotatorInputBox::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562909"></a>

## SNumericRotatorInputBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 34 · function

```
SNumericRotatorInputBox::SLATE_BEGIN_ARGS(SNumericRotatorInputBox<NumericType>)
```

AST · строки 34–52

```
35 Инициализирует — : _RollDisplayName(AxisDisplayInfo::GetRotationAxisNameShort(EAxisList::X)) , _PitchDisplayName(AxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Y)) , _YawDisplayName(AxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Z)) , _bColorAxisLabels(false) , _Swizzle(FIntVector4(0, 1, 2, 3)) , _Font(FAppStyle::Get().GetFontStyle("NormalFont")) , _AllowSpin(true) , _SpinDelta(1.f) , _LinearDeltaSensitivity(1) , _MinSliderValue(TOptional<NumericType>()) , _MaxSliderValue(TOptional<NumericType>()) , _DisplayToggle( false ) , _TogglePitchChecked( ECheckBoxState::Checked ) , _ToggleYawChecked( ECheckBoxState::Checked ) , _ToggleRollChecked( ECheckBoxState::Checked ) , _TogglePadding( FMargin( 1.f,0.f,1.f,0.f ) ) , _PreventThrottling(false)
52 Пустое тело функции.
```

<a id="sym-1562910"></a>

## SNumericRotatorInputBox::BuildToolTipTextFormatString

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 171 · function

```
TAttribute<TOptional<FTextFormat>> SNumericRotatorInputBox::BuildToolTipTextFormatString(FStringView DisplayNameString)
```

AST · строки 171–178

```
173 Объявляет — TStringBuilder<32> ToolTipTextFormatString;
174 Вызывает ToolTipTextFormatString.Append(DisplayNameString)
175 Вызывает ToolTipTextFormatString.Append(TEXT(": {0}"))
176 Объявляет — TAttribute<TOptional<FTextFormat>> Attribute(FText::FromString(ToolTipTextFormatString.ToString()));
177 Возвращает Attribute
```

<a id="sym-1562911"></a>

## SNumericRotatorInputBox::ConstructRoll

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 180 · function

```
TSharedRef<SWidget> SNumericRotatorInputBox::ConstructRoll(const FArguments & InArgs)
```

AST · строки 180–214

```
182 Объявляет — TSharedRef<SWidget> Widget = SNew(SNumericEntryBox<NumericType>) .AllowSpin(InArgs._AllowSpin) .Delta(InArgs._SpinDelta) .LinearDeltaSensitivity(InArgs._LinearDeltaSensitivity) .MinValue(InArgs._MinSliderValue) .MaxValue(InArgs._MaxSliderValue) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .LabelPadding(FMargin(3.0f)) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ InArgs._bColorAxisLabels ? SNumericEntryBox<NumericType>::BuildNarrowColorLabel(AxisDisplayInfo::GetAxisColor(EAxisList::X)) : SNullWidget::NullWidget ] .Font( InArgs._Font ) .Value( InArgs._Roll ) .OnValueChanged( InArgs._OnRollChanged ) .OnValueCommitted( InArgs._OnRollCommitted ) .OnBeginSliderMovement( CreatePerComponentSliderMovementEvent(InArgs._OnBeginSliderMovement, InArgs._OnRollBeginSliderMovement) ) .OnEndSliderMovement( CreatePerComponentSliderMovementEvent< FOnNumericValueChanged, NumericType >(InArgs._OnEndSliderMovement, InArgs._OnRollEndSliderMovement) ) .UndeterminedString( NSLOCTEXT("SRotatorInputBox", "MultipleValues", "Multiple Values") ) .ToolTipTextFormat(BuildToolTipTextFormatString(InArgs._RollDisplayName.Get().ToString())) .TypeInterface(InArgs._TypeInterface) .MinFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMinFractionalDigits() : TOptional<int32>()) .MaxFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMaxFractionalDigits() : TOptional<int32>()) .DisplayToggle(InArgs._DisplayToggle) .ToggleChecked(InArgs._ToggleRollChecked) .OnToggleChanged(InArgs._OnToggleRollChanged) .TogglePadding(InArgs._TogglePadding) .PreventThrottling(InArgs._PreventThrottling);
213 Возвращает Widget
```

<a id="sym-1562912"></a>

## SNumericRotatorInputBox::ConstructPitch

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 216 · function

```
TSharedRef<SWidget> SNumericRotatorInputBox::ConstructPitch(const FArguments & InArgs)
```

AST · строки 216–250

```
218 Объявляет — TSharedRef<SWidget> Widget = SNew(SNumericEntryBox<NumericType>) .AllowSpin(InArgs._AllowSpin) .Delta(InArgs._SpinDelta) .LinearDeltaSensitivity(InArgs._LinearDeltaSensitivity) .MinValue(InArgs._MinSliderValue) .MaxValue(InArgs._MaxSliderValue) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .LabelPadding(FMargin(3.0f)) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ InArgs._bColorAxisLabels ? SNumericEntryBox<NumericType>::BuildNarrowColorLabel(AxisDisplayInfo::GetAxisColor(EAxisList::Y)) : SNullWidget::NullWidget ] .Font( InArgs._Font ) .Value( InArgs._Pitch ) .OnValueChanged( InArgs._OnPitchChanged ) .OnValueCommitted( InArgs._OnPitchCommitted ) .OnBeginSliderMovement( CreatePerComponentSliderMovementEvent( InArgs._OnBeginSliderMovement, InArgs._OnPitchBeginSliderMovement ) ) .OnEndSliderMovement( CreatePerComponentSliderMovementEvent< FOnNumericValueChanged, NumericType >( InArgs._OnEndSliderMovement, InArgs._OnPitchEndSliderMovement ) ) .UndeterminedString( NSLOCTEXT("SRotatorInputBox", "MultipleValues", "Multiple Values") ) .ToolTipTextFormat(BuildToolTipTextFormatString(InArgs._PitchDisplayName.Get().ToString())) .TypeInterface(InArgs._TypeInterface) .MinFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMinFractionalDigits() : TOptional<int32>()) .MaxFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMaxFractionalDigits() : TOptional<int32>()) .DisplayToggle(InArgs._DisplayToggle) .ToggleChecked(InArgs._TogglePitchChecked) .OnToggleChanged(InArgs._OnTogglePitchChanged) .TogglePadding(InArgs._TogglePadding) .PreventThrottling(InArgs._PreventThrottling);
249 Возвращает Widget
```

<a id="sym-1562913"></a>

## SNumericRotatorInputBox::ConstructYaw

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 252 · function

```
TSharedRef<SWidget> SNumericRotatorInputBox::ConstructYaw(const FArguments & InArgs)
```

AST · строки 252–286

```
254 Объявляет — TSharedRef<SWidget> Widget = SNew(SNumericEntryBox<NumericType>) .AllowSpin(InArgs._AllowSpin) .Delta(InArgs._SpinDelta) .LinearDeltaSensitivity(InArgs._LinearDeltaSensitivity) .MinValue(InArgs._MinSliderValue) .MaxValue(InArgs._MaxSliderValue) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .LabelPadding(FMargin(3.0f)) .LabelLocation(SNumericEntryBox<NumericType>::ELabelLocation::Inside) .Label() [ InArgs._bColorAxisLabels ? SNumericEntryBox<NumericType>::BuildNarrowColorLabel(AxisDisplayInfo::GetAxisColor(EAxisList::Z)) : SNullWidget::NullWidget ] .Font( InArgs._Font ) .Value( InArgs._Yaw ) .OnValueChanged( InArgs._OnYawChanged ) .OnValueCommitted( InArgs._OnYawCommitted ) .OnBeginSliderMovement( CreatePerComponentSliderMovementEvent(InArgs._OnBeginSliderMovement, InArgs._OnYawBeginSliderMovement) ) .OnEndSliderMovement( CreatePerComponentSliderMovementEvent< FOnNumericValueChanged, NumericType >(InArgs._OnEndSliderMovement, InArgs._OnYawEndSliderMovement) ) .UndeterminedString( NSLOCTEXT("SRotatorInputBox", "MultipleValues", "Multiple Values") ) .ToolTipTextFormat(BuildToolTipTextFormatString(InArgs._YawDisplayName.Get().ToString())) .TypeInterface(InArgs._TypeInterface) .MinFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMinFractionalDigits() : TOptional<int32>()) .MaxFractionalDigits(InArgs._TypeInterface ? InArgs._TypeInterface->GetMaxFractionalDigits() : TOptional<int32>()) .DisplayToggle(InArgs._DisplayToggle) .ToggleChecked(InArgs._ToggleYawChecked) .OnToggleChanged(InArgs._OnToggleYawChanged) .TogglePadding(InArgs._TogglePadding) .PreventThrottling(InArgs._PreventThrottling);
285 Возвращает Widget
```

<a id="sym-1562914"></a>

## SNumericRotatorInputBox::Construct

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 295 · function

```
void SNumericRotatorInputBox::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 295–329

```
297 Операция — using WidgetConstructorFn = TSharedRef<SWidget> (ThisClass::*)(const FArguments&);
298 Объявляет — constexpr TStaticArray<WidgetConstructorFn, ComponentNum> Constructors = { &ThisClass::ConstructRoll, &ThisClass::ConstructPitch, &ThisClass::ConstructYaw };
305 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
307 Цикл — for (int32 SwizzleIndex = 0; SwizzleIndex < ComponentNum; SwizzleIndex++)
309   Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
310   Объявляет — const auto& Swizzle = InArgs._Swizzle;
311   Объявляет — int32 SwizzleValue = Swizzle[SwizzleIndex];
312   Если (ensureMsgf(SwizzleValue < 3 && SwizzleValue >= 0, TEXT("Invalid Swizzle Value")))
314     Записывает в Widget значение (this->*Constructors[SwizzleValue])(InArgs)
317   Объявляет — TSharedRef<SWidget> WidgetRef = Widget.ToSharedRef();
319   Операция — HorizontalBox->AddSlot() [ WidgetRef ]
325 Операция — ChildSlot [ HorizontalBox ]
```

<a id="sym-1562915"></a>

## SNumericRotatorInputBox::CreatePerComponentSliderMovementEvent

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 335 · function

```
EventType SNumericRotatorInputBox::CreatePerComponentSliderMovementEvent(const EventType OnSliderMovement,const EventType OnComponentSliderMovement)
```

AST · строки 335–349

```
339 Если (OnSliderMovement.IsBound())
341   Возвращает EventType::CreateLambda( [OnSliderMovement, OnComponentSliderMovement](ArgsType... Args) { OnSliderMovement.ExecuteIfBound(Args...); OnComponentSliderMovement.ExecuteIfBound(Args...); })
348 Возвращает OnComponentSliderMovement
```

<a id="sym-1562916"></a>

## SNumericRotatorInputBox::CreatePerComponentSliderMovementEvent::__anon74c9a3400102

Source/Runtime/Slate/Public/Widgets/Input/SRotatorInputBox.h, строка 343 · function

```
SNumericRotatorInputBox::CreatePerComponentSliderMovementEvent::__anon74c9a3400102(ArgsType... Args)
```

Лямбда AST · строки 343–346

```
342 Захват лямбды — [OnSliderMovement, OnComponentSliderMovement]
344 Вызывает OnSliderMovement.ExecuteIfBound(Args...)
345 Вызывает OnComponentSliderMovement.ExecuteIfBound(Args...)
```

<a id="sym-1562917"></a>

## SSearchBox::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 40 · prototype

```
SSearchBox::DECLARE_DELEGATE_OneParam(FOnSearch,SSearchBox::SearchDirection)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSearch,SSearchBox::SearchDirection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562918"></a>

## SSearchBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 42 · function

```
SSearchBox::SLATE_BEGIN_ARGS(SSearchBox)
```

AST · строки 42–55

```
43 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox") ) , _HintText( LOCTEXT("SearchHint", "Search") ) , _InitialText() , _SearchResultData() , _IsSearching(false) , _OnTextChanged() , _OnTextCommitted() , _OnVerifyTextChanged() , _OnSearch() , _SelectAllTextWhenFocused( true ) , _DelayChangeNotificationsWhileTyping( true ) , _DelayChangeNotificationsWhileTypingSeconds(0.25f)
55 Пустое тело функции.
```

<a id="sym-1562919"></a>

## SSearchBox::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 58 · prototype

```
SSearchBox::SLATE_STYLE_ARGUMENT(FSearchBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Style used to draw this search box
```

<a id="sym-1562920"></a>

## SSearchBox::GetSelection

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 109 · prototype

```
FTextSelection SSearchBox::GetSelection() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557648)

Комментарий исходника

```
Get the current selection
```

<a id="sym-1562921"></a>

## SSearchBox::SelectText

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 112 · prototype

```
void SSearchBox::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557649)

Комментарий исходника

```
Select a block of text
```

<a id="sym-1562922"></a>

## SSearchBox::HandleTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 117 · prototype

```
void SSearchBox::HandleTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557637)

Комментарий исходника

```
Callback for changes in the editable text box.
```

<a id="sym-1562923"></a>

## SSearchBox::HandleTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 120 · prototype

```
void SSearchBox::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557638)

Комментарий исходника

```
Callback for committing changes in the editable text box.
```

<a id="sym-1562924"></a>

## SSearchBox::TriggerOnTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 125 · prototype

```
EActiveTimerReturnType SSearchBox::TriggerOnTextChanged(double InCurrentTime,float InDeltaTime,FText NewText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557636)

Комментарий исходника

```
Fires the text changed delegate on a delay
```

<a id="sym-1562925"></a>

## SSearchBox::GetSearchResultText

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 128 · prototype

```
FText SSearchBox::GetSearchResultText() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557639)

Комментарий исходника

```
Gets the display text for the current search results.
```

<a id="sym-1562926"></a>

## SSearchBox::GetSearchResultNavigationButtonVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 131 · prototype

```
EVisibility SSearchBox::GetSearchResultNavigationButtonVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557640)

Комментарий исходника

```
@return should we show the search result navigation buttons.
```

<a id="sym-1562927"></a>

## SSearchBox::GetXVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 134 · prototype

```
EVisibility SSearchBox::GetXVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557641)

Комментарий исходника

```
@return should we show the X to clear search?
```

<a id="sym-1562928"></a>

## SSearchBox::GetSearchResultDataVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 137 · prototype

```
EVisibility SSearchBox::GetSearchResultDataVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557642)

Комментарий исходника

```
@return should we show the search results text.
```

<a id="sym-1562929"></a>

## SSearchBox::GetIsSearchingThrobberVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 140 · prototype

```
EVisibility SSearchBox::GetIsSearchingThrobberVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557643)

Комментарий исходника

```
@return should we show the is searching throbber.
```

<a id="sym-1562930"></a>

## SSearchBox::GetSearchGlassVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 143 · prototype

```
EVisibility SSearchBox::GetSearchGlassVisibility() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557644)

Комментарий исходника

```
@return should we show the search glass icon?
```

<a id="sym-1562931"></a>

## SSearchBox::OnClickedSearch

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 145 · prototype

```
FReply SSearchBox::OnClickedSearch(SSearchBox::SearchDirection Direction)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557645)

<a id="sym-1562932"></a>

## SSearchBox::OnClearSearch

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 148 · prototype

```
FReply SSearchBox::OnClearSearch()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557646)

Комментарий исходника

```
Invoked when user clicks the X
```

<a id="sym-1562933"></a>

## SSearchBox::GetWidgetFont

Source/Runtime/Slate/Public/Widgets/Input/SSearchBox.h, строка 151 · prototype

```
FSlateFontInfo SSearchBox::GetWidgetFont() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557647)

Комментарий исходника

```
Invoked to get the font to use for the editable text box
```

<a id="sym-1562934"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1562935"></a>

## SSearchableComboBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 35 · function

```
SSearchableComboBox::SLATE_BEGIN_ARGS(SSearchableComboBox)
```

AST · строки 35–51

```
36 Инициализирует — : _Content() , _ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox")) , _ButtonStyle(nullptr) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _ForegroundColor(FSlateColor::UseStyle()) , _OptionsSource() , _OnSelectionChanged() , _bAlwaysSelectItem(false) , _OnGenerateWidget() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true) , _SearchVisibility()
51 Пустое тело функции.
```

<a id="sym-1562936"></a>

## SSearchableComboBox::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 54 · prototype

```
SSearchableComboBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-1562937"></a>

## SSearchableComboBox::ClearSelection

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 103 · prototype

```
void SSearchableComboBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557651)

<a id="sym-1562938"></a>

## SSearchableComboBox::SetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 112 · prototype

```
void SSearchableComboBox::SetSelectedItem(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type InSelectInfo=ESelectInfo::OnNavigation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557652)

Комментарий исходника

```
Sets the selected item.  By default, registers as a navigation request, which *does not*
set the cached selected item, only updating the visually selected item.

@param InSelectedItem Item to select
@param InSelectInfo (optional) How the selected item is being committed (default: OnNavigation)
```

<a id="sym-1562939"></a>

## SSearchableComboBox::GetSelectedItem

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 115 · prototype

```
TSharedPtr<FString> SSearchableComboBox::GetSelectedItem()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557653)

Комментарий исходника

```
@return the item currently selected by the combo box.
```

<a id="sym-1562940"></a>

## SSearchableComboBox::RefreshOptions

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 122 · prototype

```
void SSearchableComboBox::RefreshOptions()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557654)

Комментарий исходника

```
Requests a list refresh after updating options
Call SetSelectedItem to update the selected item if required
@see SetSelectedItem
```

<a id="sym-1562941"></a>

## SSearchableComboBox::SetOptionsSource

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 126 · prototype

```
void SSearchableComboBox::SetOptionsSource(const TArray<TSharedPtr<FString>> * InOptionsSource)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557655)

Комментарий исходника

```
Set ths source data for this combo box
```

<a id="sym-1562942"></a>

## SSearchableComboBox::GenerateMenuItemRow

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 131 · prototype

```
TSharedRef<ITableRow> SSearchableComboBox::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557656)

Комментарий исходника

```
Generate a row for the InItem in the combo box's list (passed in as OwnerTable). Do this by calling the user-specified OnGenerateWidget
```

<a id="sym-1562943"></a>

## SSearchableComboBox::OnMenuOpenChanged

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 134 · prototype

```
void SSearchableComboBox::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557657)

Комментарий исходника

```
Called if the menu is closed
```

<a id="sym-1562944"></a>

## SSearchableComboBox::OnSelectionChanged_Internal

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 137 · prototype

```
void SSearchableComboBox::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557659)

Комментарий исходника

```
Invoked when the selection in the list changes
```

<a id="sym-1562945"></a>

## SSearchableComboBox::OnSearchTextChanged

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 140 · prototype

```
void SSearchableComboBox::OnSearchTextChanged(const FText & ChangedText)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557660)

Комментарий исходника

```
Invoked when the search text changes
```

<a id="sym-1562946"></a>

## SSearchableComboBox::OnSearchTextCommitted

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 143 · prototype

```
void SSearchableComboBox::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557661)

Комментарий исходника

```
Sets the current selection to the first valid match when user presses enter in the filter box
```

<a id="sym-1562947"></a>

## SSearchableComboBox::OnButtonClicked

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 146 · prototype

```
FReply SSearchableComboBox::OnButtonClicked()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557662)

Комментарий исходника

```
Handle clicking on the content menu
```

<a id="sym-1562948"></a>

## SSearchableComboBox::OnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Input/SSearchableComboBox.h, строка 148 · prototype

```
FReply SSearchableComboBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557663)

<a id="sym-1562949"></a>

## SSegmentedControl::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 35 · function

```
SSegmentedControl::FSlot::FSlot(const OptionType & InValue)
```

AST · строки 35–43

```
36 Инициализирует — : TSlotBase<FSlot>() , TAlignmentWidgetSlotMixin<FSlot>(HAlign_Center, VAlign_Fill) , _Text() , _Tooltip() , _Icon(nullptr) , _Visibility(EVisibility::Visible) , _Value(InValue)
43 Пустое тело функции.
```

<a id="sym-1562950"></a>

## SSegmentedControl::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 45 · function

```
SSegmentedControl::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TSlotBase<FSlot>,TAlignmentWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 45–82

```
56 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
57 Вызывает TAlignmentWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
58 Если (InArgs._Text.IsSet())
60   Записывает в _Text значение MoveTemp(InArgs._Text)
62 Если (InArgs._ToolTip.IsSet())
64   Записывает в _Tooltip значение MoveTemp(InArgs._ToolTip)
66 Если (InArgs._ToolTipWidget.IsSet())
68   Записывает в _ToolTipWidget значение MoveTemp(InArgs._ToolTipWidget)
70 Если (InArgs._Icon.IsSet())
72   Записывает в _Icon значение MoveTemp(InArgs._Icon)
74 Если (InArgs._Visibility.IsSet())
76   Записывает в _Visibility значение MoveTemp(InArgs._Visibility)
78 Если (InArgs._Value.IsSet())
80   Записывает в _Value значение MoveTemp(InArgs._Value.GetValue())
```

<a id="sym-1562951"></a>

## SSegmentedControl::FSlot::SetText

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 84 · function

```
void SSegmentedControl::FSlot::SetText(TAttribute<FText> InText)
```

AST · строки 84–87

```
86 Записывает в _Text значение MoveTemp(InText)
```

<a id="sym-1562952"></a>

## SSegmentedControl::FSlot::GetText

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 89 · function

```
FText SSegmentedControl::FSlot::GetText() const
```

Возвращает результат _Text.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает _Text.Get()
```

<a id="sym-1562953"></a>

## SSegmentedControl::FSlot::SetIcon

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 94 · function

```
void SSegmentedControl::FSlot::SetIcon(TAttribute<const FSlateBrush * > InBrush)
```

AST · строки 94–97

```
96 Записывает в _Icon значение MoveTemp(InBrush)
```

<a id="sym-1562954"></a>

## SSegmentedControl::FSlot::GetIcon

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 99 · function

```
const FSlateBrush * SSegmentedControl::FSlot::GetIcon() const
```

Возвращает результат _Icon.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает _Icon.Get()
```

<a id="sym-1562955"></a>

## SSegmentedControl::FSlot::SetToolTip

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 104 · function

```
void SSegmentedControl::FSlot::SetToolTip(TAttribute<FText> InTooltip)
```

AST · строки 104–107

```
106 Записывает в _Tooltip значение MoveTemp(InTooltip)
```

<a id="sym-1562956"></a>

## SSegmentedControl::FSlot::GetToolTip

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 109 · function

```
FText SSegmentedControl::FSlot::GetToolTip() const
```

Возвращает результат _Tooltip.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает _Tooltip.Get()
```

<a id="sym-1562957"></a>

## SSegmentedControl::FSlot::SetVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 114 · function

```
void SSegmentedControl::FSlot::SetVisibility(EVisibility InVisibility)
```

AST · строки 114–117

```
116 Записывает в _Visibility значение MoveTemp(InVisibility)
```

<a id="sym-1562958"></a>

## SSegmentedControl::FSlot::GetVisibility

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 119 · function

```
EVisibility SSegmentedControl::FSlot::GetVisibility() const
```

Возвращает результат _Visibility.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает _Visibility.Get()
```

<a id="sym-1562959"></a>

## SSegmentedControl::Slot

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 137 · function

```
FSlot::FSlotArguments SSegmentedControl::Slot(const OptionType & InValue)
```

AST с фрагментами · строки 137–140

```
139 Возвращает typename FSlot::FSlotArguments(MakeUnique<FSlot>(InValue))
```

<a id="sym-1562960"></a>

## SSegmentedControl::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 142 · prototype

```
SSegmentedControl::DECLARE_DELEGATE_OneParam(FOnValueChanged,OptionType)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,OptionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562961"></a>

## SSegmentedControl::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 143 · prototype

```
SSegmentedControl::DECLARE_DELEGATE_OneParam(FOnValuesChanged,TArray<OptionType>)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValuesChanged,TArray<OptionType>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1562962"></a>

## SSegmentedControl::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 144 · prototype

```
SSegmentedControl::DECLARE_DELEGATE_TwoParams(FOnValueChecked,OptionType,ECheckBoxState)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChecked,OptionType,ECheckBoxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1562963"></a>

## SSegmentedControl::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 146 · function

```
SSegmentedControl::SLATE_BEGIN_ARGS(SSegmentedControl<OptionType>)
```

AST · строки 146–152

```
147 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl")) , _TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallButtonText")) , _SupportsMultiSelection(false) , _SupportsEmptySelection(false) , _MaxSegmentsPerLine(0)
152 Пустое тело функции.
```

<a id="sym-1562964"></a>

## SSegmentedControl::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 154 · function

```
SSegmentedControl::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

Границы Ctags · строки 154–200

```
200 Пустое тело функции.
```

<a id="sym-1562965"></a>

## SSegmentedControl::Construct

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 202 · function

```
void SSegmentedControl::Construct(const FArguments & InArgs)
```

AST · строки 202–231

```
204 Вызывает check(InArgs._Style)
206 Записывает в Style значение InArgs._Style
207 Записывает в TextStyle значение InArgs._TextStyle
209 Записывает в SupportsMultiSelection значение InArgs._SupportsMultiSelection
210 Записывает в SupportsEmptySelection значение InArgs._SupportsEmptySelection
211 Записывает в CurrentValuesIsBound значение false
213 Если (InArgs._Value.IsBound() || InArgs._Value.IsSet())
215   Вызывает SetValue(InArgs._Value, false)
217 Иначе
217   Если (InArgs._Values.IsBound() || InArgs._Values.IsSet())
219     Вызывает SetValues(InArgs._Values, false)
222 Записывает в OnValueChanged значение InArgs._OnValueChanged
223 Записывает в OnValuesChanged значение InArgs._OnValuesChanged
224 Записывает в OnValueChecked значение InArgs._OnValueChecked
226 Записывает в UniformPadding значение InArgs._UniformPadding
228 Записывает в MaxSegmentsPerLine значение InArgs._MaxSegmentsPerLine
229 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<typename FSlot::FSlotArguments>&>(InArgs._Slots)))
230 Вызывает RebuildChildren()
```

<a id="sym-1562966"></a>

## SSegmentedControl::RebuildChildren

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 233 · function

```
void SSegmentedControl::RebuildChildren()
```

AST · строки 233–332

```
236 Объявляет — FMargin SlotPadding = Style->UniformPadding;
237 Записывает в SlotPadding.Right значение 0.0f
239 Объявляет — TSharedPtr<SUniformGridPanel> UniformBox = SNew(SUniformGridPanel).SlotPadding(SlotPadding);
241 Объявляет — const int32 NumSlots = Children.Num();
242 Цикл — for ( int32 SlotIndex = 0; SlotIndex < NumSlots; ++SlotIndex )
244   Объявляет — TSharedRef<SWidget> Child = Children[SlotIndex].GetWidget();
245   Объявляет — FSlot* ChildSlotPtr = &Children[SlotIndex];
246   Объявляет — const OptionType ChildValue = ChildSlotPtr->_Value;
248   Объявляет — TAttribute<FVector2D> SpacerLambda = FVector::ZeroVector;
249   Если (ChildSlotPtr->_Icon.IsBound() || ChildSlotPtr->_Text.IsBound())
251     Записывает в SpacerLambda значение MakeAttributeLambda([ChildSlotPtr]() { return (ChildSlotPtr->_Icon.Get() != nullptr && !ChildSlotPtr->_Text.Get().IsEmpty()) ? FVector2D(8.0f, 1.0f) : FVector2D::ZeroVector; })
253   Иначе
255     Записывает в SpacerLambda значение (ChildSlotPtr->_Icon.Get() != nullptr && !ChildSlotPtr->_Text.Get().IsEmpty()) ? FVector2D(8.0f, 1.0f) : FVector2D::ZeroVector
258   Если (Child == SNullWidget::NullWidget)
260     Записывает в Child значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ChildSlotPtr->_Icon) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(SpacerLambda) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(TextStyle) .Text(ChildSlotPtr->_Text) ]
288   Объявляет — const FCheckBoxStyle* CheckBoxStyle = &Style->ControlStyle;
289   Если (SlotIndex == 0)
291     Записывает в CheckBoxStyle значение &Style->FirstControlStyle
293   Иначе
293     Если (SlotIndex == NumSlots - 1)
295       Записывает в CheckBoxStyle значение &Style->LastControlStyle
298   Объявляет — const int32 ColumnIndex = MaxSegmentsPerLine > 0 ? SlotIndex % MaxSegmentsPerLine : SlotIndex;
299   Объявляет — const int32 RowIndex = MaxSegmentsPerLine > 0 ? SlotIndex / MaxSegmentsPerLine : 0;
302   Операция — UniformBox->AddSlot(ColumnIndex, RowIndex) .VAlign(ChildSlotPtr->GetVerticalAlignment()) [ SAssignNew(ChildSlotPtr->_CheckBox, SCheckBox) .Clipping(EWidgetClipping::ClipToBounds) .HAlign(ChildSlotPtr->GetHorizontalAlignment()) .ToolTipText(ChildSlotPtr->_Tooltip) .ToolTip(ChildSlotPtr->_ToolTipWidget) .Style(CheckBoxStyle) .IsChecked(GetCheckBoxStateAttribute(ChildValue)) .OnCheckStateChanged(this, &SSegmentedControl::CommitValue, ChildValue) .Padding(UniformPadding) .Visibility(ChildSlotPtr->_Visibility) [ Child ] ]
321 Операция — ChildSlot [ SNew(SBorder) .BorderImage(&Style->BackgroundBrush) .Padding(FMargin(0,0,Style->UniformPadding.Right,0)) [ UniformBox.ToSharedRef() ] ]
331 Вызывает UpdateCheckboxValuesIfNeeded()
```

<a id="sym-1562967"></a>

## SSegmentedControl::RebuildChildren::__anonf3420dd90102

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 251 · function

```
SSegmentedControl::RebuildChildren::__anonf3420dd90102()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [ChildSlotPtr]
251 Возвращает (ChildSlotPtr->_Icon.Get() != nullptr && !ChildSlotPtr->_Text.Get().IsEmpty()) ? FVector2D(8.0f, 1.0f) : FVector2D::ZeroVector
```

<a id="sym-1562968"></a>

## SSegmentedControl::AddSlot

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 336 · function

```
FScopedWidgetSlotArguments SSegmentedControl::AddSlot(const OptionType & InValue,bool bRebuildChildren=true)
```

AST · строки 336–353

```
338 Если (bRebuildChildren)
340   Объявляет — TWeakPtr<SSegmentedControl> AsWeak = SharedThis(this);
341   Возвращает FScopedWidgetSlotArguments { MakeUnique<FSlot>(InValue), this->Children, INDEX_NONE, [AsWeak](const FSlot*, int32) { if (TSharedPtr<SSegmentedControl> SharedThis = AsWeak.Pin()) { SharedThis->RebuildChildren(); } }}
349 Иначе
351   Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(InValue), this->Children, INDEX_NONE }
```

<a id="sym-1562969"></a>

## SSegmentedControl::AddSlot::__anonf3420dd90202

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 342 · function

```
SSegmentedControl::AddSlot::__anonf3420dd90202()
```

Лямбда AST · строки 342–347

```
341 Захват лямбды — [AsWeak]
343 Если (TSharedPtr<SSegmentedControl> SharedThis = AsWeak.Pin())
345   Вызывает SharedThis->RebuildChildren()
```

<a id="sym-1562970"></a>

## SSegmentedControl::NumSlots

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 355 · function

```
int32 SSegmentedControl::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает Children.Num()
```

<a id="sym-1562971"></a>

## SSegmentedControl::GetValue

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 360 · function

```
OptionType SSegmentedControl::GetValue() const
```

AST · строки 360–368

```
362 Объявляет — const TArray<OptionType> Values = GetValues();
363 Если (Values.IsEmpty())
365   Возвращает OptionType()
367 Возвращает Values[0]
```

<a id="sym-1562972"></a>

## SSegmentedControl::GetValues

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 370 · function

```
TArray<OptionType> SSegmentedControl::GetValues() const
```

Возвращает результат CurrentValues.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает CurrentValues.Get()
```

<a id="sym-1562973"></a>

## SSegmentedControl::HasValue

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 375 · function

```
bool SSegmentedControl::HasValue(OptionType InValue)
```

AST · строки 375–379

```
377 Объявляет — const TArray<OptionType> Values = GetValues();
378 Возвращает Values.Contains(InValue)
```

<a id="sym-1562974"></a>

## SSegmentedControl::SetValue

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 382 · function

```
void SSegmentedControl::SetValue(TAttribute<OptionType> InValue,bool bUpdateChildren=true)
```

AST · строки 382–402

```
384 Если (InValue.IsBound())
386   Вызывает SetValues(TAttribute<TArray<OptionType>>::CreateLambda([InValue]() -> TArray<OptionType> { TArray<OptionType> Values; Values.Add(InValue.Get()); return Values; }), bUpdateChildren)
393 Иначе
393   Если (InValue.IsSet())
395     Объявляет — TArray<OptionType> Values = {InValue.Get()};
396     Вызывает SetValues(TAttribute<TArray<OptionType>>(Values), bUpdateChildren)
398   Иначе
400     Вызывает SetValues(TAttribute<TArray<OptionType>>(), bUpdateChildren)
```

<a id="sym-1562975"></a>

## SSegmentedControl::SetValue::__anonf3420dd90302

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 387 · function

```
TArray<OptionType> SSegmentedControl::SetValue::__anonf3420dd90302()
```

Лямбда AST · строки 387–391

```
386 Захват лямбды — [InValue]
388 Объявляет — TArray<OptionType> Values;
389 Вызывает Values.Add(InValue.Get())
390 Возвращает Values
```

<a id="sym-1562976"></a>

## SSegmentedControl::SetValues

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 405 · function

```
void SSegmentedControl::SetValues(TAttribute<TArray<OptionType>> InValues,bool bUpdateChildren=true)
```

AST · строки 405–426

```
407 Записывает в CurrentValuesIsBound значение InValues.IsBound()
409 Если (CurrentValuesIsBound)
411   Вызывает CurrentValues.Assign(*this, InValues)
413 Иначе
413   Если (InValues.IsSet())
415     Вызывает CurrentValues.Set(*this, InValues.Get())
417   Иначе
419     Вызывает CurrentValues.Unbind(*this)
420 Операция — ;
422 Если (bUpdateChildren)
424   Вызывает UpdateCheckboxValuesIfNeeded()
```

<a id="sym-1562977"></a>

## SSegmentedControl::Create

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 428 · function

```
TSharedPtr<SSegmentedControl<OptionType>> SSegmentedControl::Create(const TArray<OptionType> & InKeys,const TArray<FText> & InLabels,const TArray<FText> & InTooltips,const TAttribute<TArray<OptionType>> & InValues,bool bSupportsMultiSelection=true,FOnValuesChanged OnValuesChanged=FOnValuesChanged ())
```

AST · строки 428–456

```
436 Объявляет — TSharedPtr<SSegmentedControl<OptionType>> Widget;
438 Вызывает SAssignNew(Widget, SSegmentedControl<OptionType>) .SupportsMultiSelection(bSupportsMultiSelection) .Values(InValues) .OnValuesChanged(OnValuesChanged)
443 Вызывает ensure(InKeys.Num() == InLabels.Num())
444 Вызывает ensure(InKeys.Num() == InTooltips.Num())
446 Цикл — for(int32 Index = 0; Index < InKeys.Num(); Index++)
448   Вызывает Widget->AddSlot(InKeys[Index], false) .Text(InLabels[Index]) .ToolTip(InTooltips[Index])
453 Вызывает Widget->RebuildChildren()
455 Возвращает Widget
```

<a id="sym-1562978"></a>

## SSegmentedControl::GetCheckBoxStateAttribute

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 460 · function

```
TAttribute<ECheckBoxState> SSegmentedControl::GetCheckBoxStateAttribute(OptionType InValue) const
```

AST · строки 460–474

```
462 Объявляет — auto Lambda = [this, InValue]() { const TArray<OptionType> Values = GetValues(); return Values.Contains(InValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
468 Если (CurrentValuesIsBound)
470   Возвращает MakeAttributeLambda(Lambda)
473 Возвращает Lambda()
```

<a id="sym-1562979"></a>

## SSegmentedControl::GetCheckBoxStateAttribute::__anonf3420dd90402

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 463 · function

```
SSegmentedControl::GetCheckBoxStateAttribute::__anonf3420dd90402()
```

Лямбда AST · строки 463–466

```
462 Захват лямбды — [this, InValue]
464 Объявляет — const TArray<OptionType> Values = GetValues();
465 Возвращает Values.Contains(InValue) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1562980"></a>

## SSegmentedControl::UpdateCheckboxValuesIfNeeded

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 476 · function

```
void SSegmentedControl::UpdateCheckboxValuesIfNeeded()
```

AST · строки 476–491

```
478 Если (!CurrentValuesIsBound)
480   Объявляет — const TArray<OptionType> Values = GetValues();
482   Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
484     Объявляет — const FSlot& Slot = Children[Index];
485     Если (const TSharedPtr<SCheckBox> CheckBox = Slot._CheckBox.Pin())
487       Вызывает CheckBox->SetIsChecked(Values.Contains(Slot._Value) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-1562981"></a>

## SSegmentedControl::CommitValue

Source/Runtime/Slate/Public/Widgets/Input/SSegmentedControl.h, строка 493 · function

```
void SSegmentedControl::CommitValue(const ECheckBoxState InCheckState,OptionType InValue)
```

AST · строки 493–566

```
495 Объявляет — const TArray<OptionType> PreviousValues = CurrentValues.Get();
496 Объявляет — TArray<OptionType> Values = PreviousValues;
499 Если (InCheckState != ECheckBoxState::Checked && Values.Num() == 1)
501   Если (!SupportsEmptySelection)
503     Вызывает UpdateCheckboxValuesIfNeeded()
504     Завершает вызов без значения
508 Объявляет — bool bModifierIsDown = false;
509 Если (SupportsMultiSelection)
511   Записывает в bModifierIsDown значение FSlateApplication::Get().GetModifierKeys().IsShiftDown() || FSlateApplication::Get().GetModifierKeys().IsControlDown()
517 Если (bModifierIsDown)
519   Если (InCheckState == ECheckBoxState::Checked)
521     Вызывает Values.AddUnique(InValue)
523   Иначе
525     Вызывает Values.Remove(InValue)
528 Иначе
530   Если ((InCheckState == ECheckBoxState::Checked) || Values.Contains(InValue))
532     Вызывает Values.Reset()
533     Вызывает Values.Add(InValue)
537 Если (!CurrentValuesIsBound)
539   Вызывает CurrentValues.Set(*this, Values)
541   Вызывает UpdateCheckboxValuesIfNeeded()
544 Если (OnValueChecked.IsBound())
546   Если (!bModifierIsDown && InCheckState == ECheckBoxState::Checked)
548     Перебор — for(const OptionType PreviousValue : PreviousValues)
550       Если (!Values.Contains(PreviousValue))
552         Вызывает OnValueChecked.Execute(PreviousValue, ECheckBoxState::Unchecked)
557   Вызывает OnValueChecked.Execute(InValue, InCheckState)
560 Если (InCheckState == ECheckBoxState::Checked)
562   Вызывает OnValueChanged.ExecuteIfBound(InValue)
565 Вызывает OnValuesChanged.ExecuteIfBound(Values)
```

<a id="sym-1562982"></a>

## SSlider::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 28 · function

```
SSlider::SLATE_BEGIN_ARGS(SSlider)
```

AST · строки 28–47

```
29 Инициализирует — : _IndentHandle(true) , _MouseUsesStep(false) , _RequiresControllerLock(true) , _Locked(false) , _Orientation(EOrientation::Orient_Horizontal) , _SliderBarColor(FLinearColor::White) , _SliderHandleColor(FLinearColor::White) , _Style(&FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider")) , _StepSize(0.01f) , _Value(1.f) , _MinValue(0.0f) , _MaxValue(1.0f) , _IsFocusable(true) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged() , _PreventThrottling(false)
46 Пустое тело функции.
```

<a id="sym-1562983"></a>

## SSlider::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 50 · prototype

```
SSlider::SLATE_ATTRIBUTE(bool,IndentHandle)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether the slidable area should be indented to fit the handle.
```

<a id="sym-1562984"></a>

## SSlider::~SSlider

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 108 · prototype

```
SSlider::~SSlider()
```

[Разбор связанной реализации](symbols-1558.md#sym-1557666)

<a id="sym-1562985"></a>

## SSlider::Construct

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 115 · prototype

```
void SSlider::Construct(const SSlider::FArguments & InDeclaration)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557667)

Комментарий исходника

```
Construct the widget.

@param InDeclaration A declaration from which to construct the widget.
```

<a id="sym-1562986"></a>

## SSlider::SetStyle

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 118 · prototype

```
void SSlider::SetStyle(const FSliderStyle * InStyle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557670)

Комментарий исходника

```
Set the widget style.
```

<a id="sym-1562987"></a>

## SSlider::GetMinValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 121 · function

```
float SSlider::GetMinValue() const
```

AST · строки 121–121

```
121 Возвращает MinValue
```

<a id="sym-1562988"></a>

## SSlider::GetMaxValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 124 · function

```
float SSlider::GetMaxValue() const
```

AST · строки 124–124

```
124 Возвращает MaxValue
```

<a id="sym-1562989"></a>

## SSlider::GetValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 127 · prototype

```
float SSlider::GetValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557690)

Комментарий исходника

```
Get the Value attribute
```

<a id="sym-1562990"></a>

## SSlider::GetNormalizedValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 130 · prototype

```
float SSlider::GetNormalizedValue() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557691)

Комментарий исходника

```
Get the Value attribute scaled from 0 to 1
```

<a id="sym-1562991"></a>

## SSlider::SetValue

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 133 · prototype

```
void SSlider::SetValue(TAttribute<float> InValueAttribute)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557692)

Комментарий исходника

```
Set the Value attribute
```

<a id="sym-1562992"></a>

## SSlider::SetMinAndMaxValues

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 136 · prototype

```
void SSlider::SetMinAndMaxValues(float InMinValue,float InMaxValue)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557693)

Комментарий исходника

```
Set the MinValue and MaxValue attributes. If the new MinValue is more than the new MaxValue, MaxValue will be changed to equal MinValue.
```

<a id="sym-1562993"></a>

## SSlider::SetIndentHandle

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 139 · prototype

```
void SSlider::SetIndentHandle(TAttribute<bool> InIndentHandle)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557694)

Комментарий исходника

```
Set the IndentHandle attribute
```

<a id="sym-1562994"></a>

## SSlider::SetLocked

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 142 · prototype

```
void SSlider::SetLocked(TAttribute<bool> InLocked)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557695)

Комментарий исходника

```
Set the Locked attribute
```

<a id="sym-1562995"></a>

## SSlider::SetOrientation

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 145 · prototype

```
void SSlider::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557696)

Комментарий исходника

```
Set the Orientation attribute
```

<a id="sym-1562996"></a>

## SSlider::SetSliderBarColor

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 148 · prototype

```
void SSlider::SetSliderBarColor(TAttribute<FSlateColor> InSliderBarColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557697)

Комментарий исходника

```
Set the SliderBarColor attribute
```

<a id="sym-1562997"></a>

## SSlider::SetSliderHandleColor

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 151 · prototype

```
void SSlider::SetSliderHandleColor(TAttribute<FSlateColor> InSliderHandleColor)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557698)

Комментарий исходника

```
Set the SliderHandleColor attribute
```

<a id="sym-1562998"></a>

## SSlider::GetStepSize

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 154 · prototype

```
float SSlider::GetStepSize() const
```

[Разбор связанной реализации](symbols-1558.md#sym-1557699)

Комментарий исходника

```
Get the StepSize attribute
```

<a id="sym-1562999"></a>

## SSlider::SetStepSize

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 157 · prototype

```
void SSlider::SetStepSize(TAttribute<float> InStepSize)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557700)

Комментарий исходника

```
Set the StepSize attribute
```

<a id="sym-1563000"></a>

## SSlider::SetMouseUsesStep

Source/Runtime/Slate/Public/Widgets/Input/SSlider.h, строка 160 · prototype

```
void SSlider::SetMouseUsesStep(bool MouseUsesStep)
```

[Разбор связанной реализации](symbols-1558.md#sym-1557701)

Комментарий исходника

```
Set the MouseUsesStep attribute
```

