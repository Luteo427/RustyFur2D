# Записи 1570001–1571000

[По модулям](README.md) · [Предыдущий том](symbols-1570.md) · [Следующий том](symbols-1572.md)

<a id="sym-1570001"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 258 · prototype

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const FLayoutGeometry & LayoutGeometry) const
```

[Разбор связанной реализации](symbols-1573.md#sym-1572875)

Комментарий исходника

```
Create a child geometry+widget relative to this one using the given LayoutGeometry.

@param ChildWidget		The child widget this geometry is being created for.
@param LayoutGeometry	Layout geometry of the child.

@return					The new child geometry.
```

<a id="sym-1570002"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 272 · prototype

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & LayoutTransform) const
```

[Разбор связанной реализации](symbols-1573.md#sym-1572874)

Комментарий исходника

```
Create a child geometry+widget relative to this one with a given local space size and layout transform.
The Geometry inherits the child widget's render transform.
For example, a widget with a 5x5 margin will create a geometry for it's child contents having a LayoutTransform of Translate(5,5) and a LocalSize 10 units smaller 
than it's own.

@param ChildWidget		The child widget this geometry is being created for.
@param LocalSize			The size of the child geometry in local space.
@param LayoutTransform	Layout transform of the new child relative to this Geometry. 

@return					The new child geometry+widget.
```

<a id="sym-1570003"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 287 · function

```
FGeometry FGeometry::MakeChild(const FVector2D & ChildOffset,const FVector2D & InLocalSize,float ChildScale=1.0f) const
```

AST · строки 287–292

```
291 Возвращает FGeometry(UE::Slate::CastToVector2f(InLocalSize), FSlateLayoutTransform(ChildScale, TransformPoint(ChildScale, UE::Slate::CastToVector2f(ChildOffset))), GetAccumulatedLayoutTransform(), GetAccumulatedRenderTransform(), bHasRenderTransform)
```

<a id="sym-1570004"></a>

## FGeometry::MakeChild

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 308 · prototype

```
FArrangedWidget FGeometry::MakeChild(const TSharedRef<SWidget> & ChildWidget,const UE::Slate::FDeprecateVector2DParameter & ChildOffset,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,float ChildScale=1.0f) const
```

[Разбор связанной реализации](symbols-1573.md#sym-1572876)

Комментарий исходника

```
!!! DEPRECATED FUNCTION !!! Use MakeChild taking a layout transform instead!
Create a child geometry+widget relative to this one with a given local space size and layout transform given by a scale+offset.
The Geometry inherits the child widget's render transform.

@param ChildWidget	The child widget this geometry is being created for.
@param ChildOffset	Offset of the child relative to the parent. Scale+Offset effectively define the layout transform.
@param LocalSize		The size of the child geometry in local space.
@param ChildScale	Scale of the child relative to the parent. Scale+Offset effectively define the layout transform.

@return				The new child geometry+widget.
```

<a id="sym-1570005"></a>

## FGeometry::ToPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 315 · function

```
FPaintGeometry FGeometry::ToPaintGeometry() const
```

AST · строки 315–318

```
317 Возвращает FPaintGeometry(GetAccumulatedLayoutTransform(), GetAccumulatedRenderTransform(), FVector2f(Size), bHasRenderTransform)
```

<a id="sym-1570006"></a>

## FGeometry::ToPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 329 · function

```
FPaintGeometry FGeometry::ToPaintGeometry(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & InLayoutTransform) const
```

AST · строки 329–333

```
331 Объявляет — FSlateLayoutTransform NewAccumulatedLayoutTransform = Concatenate(InLayoutTransform, GetAccumulatedLayoutTransform());
332 Возвращает FPaintGeometry(NewAccumulatedLayoutTransform, Concatenate(InLayoutTransform, GetAccumulatedRenderTransform()), UE::Slate::CastToVector2f(InLocalSize), bHasRenderTransform)
```

<a id="sym-1570007"></a>

## FGeometry::ToPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 344 · function

```
FPaintGeometry FGeometry::ToPaintGeometry(const UE::Slate::FDeprecateVector2DParameter & InLocalSize,const FSlateLayoutTransform & InLayoutTransform,const FSlateRenderTransform & RenderTransform,const UE::Slate::FDeprecateVector2DParameter & RenderTransformPivot=FVector2f (0.5f,0.5f)) const
```

AST · строки 344–347

```
346 Возвращает MakeChild(InLocalSize, InLayoutTransform, RenderTransform, RenderTransformPivot).ToPaintGeometry()
```

<a id="sym-1570008"></a>

## FGeometry::ToPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 357 · function

```
FPaintGeometry FGeometry::ToPaintGeometry(const FSlateLayoutTransform & LayoutTransform) const
```

AST · строки 357–360

```
359 Возвращает ToPaintGeometry(FVector2f(Size), LayoutTransform)
```

<a id="sym-1570009"></a>

## FGeometry::ToPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 376 · function

```
FPaintGeometry FGeometry::ToPaintGeometry(const UE::Slate::FDeprecateVector2DParameter & InLocalOffset,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,float InLocalScale=1.0f) const
```

AST · строки 376–381

```
380 Возвращает ToPaintGeometry(InLocalSize, FSlateLayoutTransform(InLocalScale, TransformPoint(InLocalScale, UE::Slate::CastToVector2f(InLocalOffset))))
```

<a id="sym-1570010"></a>

## FGeometry::ToOffsetPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 394 · function

```
FPaintGeometry FGeometry::ToOffsetPaintGeometry(const UE::Slate::FDeprecateVector2DParameter & LocalOffset) const
```

AST · строки 394–397

```
396 Возвращает ToPaintGeometry(FSlateLayoutTransform(UE::Slate::CastToVector2f(LocalOffset)))
```

<a id="sym-1570011"></a>

## FGeometry::ToInflatedPaintGeometry

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 407 · function

```
FPaintGeometry FGeometry::ToInflatedPaintGeometry(const UE::Slate::FDeprecateVector2DParameter & InflateAmount) const
```

AST · строки 407–414

```
409 Объявляет — FVector2f InflateAmount2f = UE::Slate::CastToVector2f(InflateAmount);
412 Объявляет — FVector2f NewSize = FVector2f(Size) + InflateAmount2f* 2;
413 Возвращает ToPaintGeometry(NewSize, FSlateLayoutTransform(-InflateAmount2f))
```

<a id="sym-1570012"></a>

## FGeometry::IsUnderLocation

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 421 · function

```
bool FGeometry::IsUnderLocation(const UE::Slate::FDeprecateVector2DParameter & AbsoluteCoordinate) const
```

AST · строки 421–426

```
424 Объявляет — FSlateRotatedRect Rect = TransformRect(GetAccumulatedRenderTransform(), FSlateRotatedRect(FSlateRect(FVector2f(0.0f, 0.0f), FVector2f(Size))));
425 Возвращает Rect.IsUnderLocation(AbsoluteCoordinate)
```

<a id="sym-1570013"></a>

## FGeometry::AbsoluteToLocal

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 433 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::AbsoluteToLocal(UE::Slate::FDeprecateVector2DParameter AbsoluteCoordinate) const
```

Границы Ctags · строки 433–437

```
436 Возвращает UE::Slate::FDeprecateVector2DResult(TransformPoint(Inverse(GetAccumulatedRenderTransform()), UE::Slate::CastToVector2f(AbsoluteCoordinate)))
```

<a id="sym-1570014"></a>

## FGeometry::LocalToAbsolute

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 446 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::LocalToAbsolute(UE::Slate::FDeprecateVector2DParameter LocalCoordinate) const
```

AST · строки 446–449

```
448 Возвращает UE::Slate::FDeprecateVector2DResult(TransformPoint(GetAccumulatedRenderTransform(), UE::Slate::CastToVector2f(LocalCoordinate)))
```

<a id="sym-1570015"></a>

## FGeometry::LocalToRoundedLocal

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 457 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::LocalToRoundedLocal(UE::Slate::FDeprecateVector2DParameter LocalCoordinate) const
```

AST · строки 457–463

```
459 Объявляет — const FVector2f AbsoluteCoordinate = LocalToAbsolute(UE::Slate::CastToVector2f(LocalCoordinate));
460 Объявляет — const FVector2f AbsoluteCoordinateRounded = FVector2f(FMath::RoundToFloat(AbsoluteCoordinate.X), FMath::RoundToFloat(AbsoluteCoordinate.Y));
462 Возвращает AbsoluteToLocal(AbsoluteCoordinateRounded)
```

<a id="sym-1570016"></a>

## FGeometry::GetLayoutBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 465 · function

```
FSlateRect FGeometry::GetLayoutBoundingRect() const
```

AST · строки 465–468

```
467 Возвращает GetLayoutBoundingRect(FSlateRect(FVector2f(0.0f, 0.0f), FVector2f(Size)))
```

<a id="sym-1570017"></a>

## FGeometry::GetLayoutBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 470 · function

```
FSlateRect FGeometry::GetLayoutBoundingRect(const FMargin & LocalSpaceExtendBy) const
```

AST · строки 470–473

```
472 Возвращает GetLayoutBoundingRect(FSlateRect(FVector2f::ZeroVector, FVector2f(Size)).ExtendBy(LocalSpaceExtendBy))
```

<a id="sym-1570018"></a>

## FGeometry::GetLayoutBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 475 · function

```
FSlateRect FGeometry::GetLayoutBoundingRect(const FSlateRect & LocalSpaceRect) const
```

AST · строки 475–478

```
477 Возвращает TransformRect(GetAccumulatedLayoutTransform(), FSlateRotatedRect(LocalSpaceRect)).ToBoundingRect()
```

<a id="sym-1570019"></a>

## FGeometry::GetRenderBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 480 · function

```
FSlateRect FGeometry::GetRenderBoundingRect() const
```

AST · строки 480–483

```
482 Возвращает GetRenderBoundingRect(FSlateRect(FVector2f(0.0f, 0.0f), FVector2f(Size)))
```

<a id="sym-1570020"></a>

## FGeometry::GetRenderBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 485 · function

```
FSlateRect FGeometry::GetRenderBoundingRect(const FMargin & LocalSpaceExtendBy) const
```

AST · строки 485–488

```
487 Возвращает GetRenderBoundingRect(FSlateRect(FVector2f::ZeroVector, FVector2f(Size)).ExtendBy(LocalSpaceExtendBy))
```

<a id="sym-1570021"></a>

## FGeometry::GetRenderBoundingRect

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 490 · function

```
FSlateRect FGeometry::GetRenderBoundingRect(const FSlateRect & LocalSpaceRect) const
```

AST · строки 490–493

```
492 Возвращает TransformRect(GetAccumulatedRenderTransform(), FSlateRotatedRect(LocalSpaceRect)).ToBoundingRect()
```

<a id="sym-1570022"></a>

## FGeometry::ToString

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 496 · prototype

```
FString FGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567074)

Комментарий исходника

```
@return A String representation of this Geometry
```

<a id="sym-1570023"></a>

## FGeometry::GetDrawSize

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 504 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetDrawSize() const
```

AST · строки 504–507

```
506 Возвращает UE::Slate::FDeprecateVector2DResult(TransformVector(GetAccumulatedLayoutTransform(), FVector2f(Size)))
```

<a id="sym-1570024"></a>

## FGeometry::GetLocalSize

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 510 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetLocalSize() const
```

AST · строки 510–510

```
510 Возвращает Size
```

<a id="sym-1570025"></a>

## FGeometry::GetAccumulatedRenderTransform

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 513 · function

```
const FSlateRenderTransform & FGeometry::GetAccumulatedRenderTransform() const
```

Границы Ctags · строки 513–513

```
513 Возвращает AccumulatedRenderTransform
```

<a id="sym-1570026"></a>

## FGeometry::GetAccumulatedLayoutTransform

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 516 · function

```
FSlateLayoutTransform FGeometry::GetAccumulatedLayoutTransform() const
```

Возвращает результат FSlateLayoutTransform с аргументами Scale, AbsolutePosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает FSlateLayoutTransform(Scale, AbsolutePosition)
```

<a id="sym-1570027"></a>

## FGeometry::AppendTransform

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 529 · function

```
void FGeometry::AppendTransform(const FSlateLayoutTransform & LayoutTransform)
```

AST · строки 529–535

```
531 Объявляет — FSlateLayoutTransform AccumulatedLayoutTransform = ::Concatenate(GetAccumulatedLayoutTransform(), LayoutTransform);
532 Записывает в AccumulatedRenderTransform значение ::Concatenate(AccumulatedRenderTransform, LayoutTransform)
533 Записывает в const_cast<FVector2f&>( AbsolutePosition ) значение FVector2f(AccumulatedLayoutTransform.GetTranslation())
534 Записывает в const_cast<float&>( Scale ) значение AccumulatedLayoutTransform.GetScale()
```

<a id="sym-1570028"></a>

## FGeometry::GetAbsolutePosition

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 540 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetAbsolutePosition() const
```

AST · строки 540–543

```
542 Возвращает UE::Slate::FDeprecateVector2DResult(AccumulatedRenderTransform.TransformPoint(FVector2f::ZeroVector))
```

<a id="sym-1570029"></a>

## FGeometry::GetAbsoluteSize

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 548 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetAbsoluteSize() const
```

AST · строки 548–551

```
550 Возвращает UE::Slate::FDeprecateVector2DResult(AccumulatedRenderTransform.TransformVector(FVector2f(GetLocalSize())))
```

<a id="sym-1570030"></a>

## FGeometry::GetAbsolutePositionAtCoordinates

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 560 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetAbsolutePositionAtCoordinates(const UE::Slate::FDeprecateVector2DParameter & NormalCoordinates) const
```

AST · строки 560–563

```
562 Возвращает UE::Slate::FDeprecateVector2DResult(AccumulatedRenderTransform.TransformPoint(FVector2f(NormalCoordinates) * FVector2f(GetLocalSize())))
```

<a id="sym-1570031"></a>

## FGeometry::GetLocalPositionAtCoordinates

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 572 · function

```
UE::Slate::FDeprecateVector2DResult FGeometry::GetLocalPositionAtCoordinates(const UE::Slate::FDeprecateVector2DParameter & NormalCoordinates) const
```

AST · строки 572–575

```
574 Возвращает UE::Slate::FDeprecateVector2DResult(Position + (FVector2f(NormalCoordinates) * GetLocalSize()))
```

<a id="sym-1570032"></a>

## FGeometry::HasRenderTransform

Source/Runtime/SlateCore/Public/Layout/Geometry.h, строка 577 · function

```
bool FGeometry::HasRenderTransform() const
```

AST · строки 577–577

```
577 Возвращает bHasRenderTransform
```

<a id="sym-1570033"></a>

## FLayoutGeometry::FLayoutGeometry

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 13 · function

```
FLayoutGeometry::FLayoutGeometry()
```

AST · строки 13–16

```
14 Инициализирует — : LocalSize(1.0f, 1.0f)
15 Пустое тело функции.
```

<a id="sym-1570034"></a>

## FLayoutGeometry::FLayoutGeometry

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 18 · function

```
FLayoutGeometry::FLayoutGeometry(const FSlateLayoutTransform & InLocalToParent,const UE::Slate::FDeprecateVector2DParameter & SizeInLocalSpace)
```

AST · строки 18–22

```
19 Инициализирует — : LocalToParent(InLocalToParent) , LocalSize(FVector2f(SizeInLocalSpace))
21 Пустое тело функции.
```

<a id="sym-1570035"></a>

## FLayoutGeometry::GetLocalToParentTransform

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 24 · function

```
const FSlateLayoutTransform & FLayoutGeometry::GetLocalToParentTransform() const
```

Границы Ctags · строки 24–27

```
26 Возвращает LocalToParent
```

<a id="sym-1570036"></a>

## FLayoutGeometry::GetSizeInLocalSpace

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 29 · function

```
UE::Slate::FDeprecateVector2DResult FLayoutGeometry::GetSizeInLocalSpace() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами LocalSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UE::Slate::FDeprecateVector2DResult(LocalSize)
```

<a id="sym-1570037"></a>

## FLayoutGeometry::GetSizeInParentSpace

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 34 · function

```
UE::Slate::FDeprecateVector2DResult FLayoutGeometry::GetSizeInParentSpace() const
```

AST · строки 34–37

```
36 Возвращает UE::Slate::FDeprecateVector2DResult(TransformVector(LocalToParent, LocalSize))
```

<a id="sym-1570038"></a>

## FLayoutGeometry::GetOffsetInParentSpace

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 39 · function

```
UE::Slate::FDeprecateVector2DResult FLayoutGeometry::GetOffsetInParentSpace() const
```

AST · строки 39–42

```
41 Возвращает UE::Slate::FDeprecateVector2DResult(LocalToParent.GetTranslation())
```

<a id="sym-1570039"></a>

## FLayoutGeometry::GetRectInLocalSpace

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 44 · function

```
FSlateRect FLayoutGeometry::GetRectInLocalSpace() const
```

AST · строки 44–47

```
46 Возвращает FSlateRect(FVector2f(0.0f, 0.0f), LocalSize)
```

<a id="sym-1570040"></a>

## FLayoutGeometry::GetRectInParentSpace

Source/Runtime/SlateCore/Public/Layout/LayoutGeometry.h, строка 49 · function

```
FSlateRect FLayoutGeometry::GetRectInParentSpace() const
```

AST · строки 49–52

```
51 Возвращает TransformRect(LocalToParent, GetRectInLocalSpace())
```

<a id="sym-1570041"></a>

## AlignmentArrangeResult::AlignmentArrangeResult

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 18 · function

```
AlignmentArrangeResult::AlignmentArrangeResult(float InOffset,float InSize)
```

AST · строки 18–22

```
19 Инициализирует — : Offset(InOffset) , Size(InSize)
21 Пустое тело функции.
```

<a id="sym-1570042"></a>

## FSlotProxy::FSlotProxy

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 34 · prototype

```
FSlotProxy::FSlotProxy()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570043"></a>

## FSlotProxy::FSlotProxy

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 38 · function

```
FSlotProxy::FSlotProxy(const int32 InSlotIndex,const SlotType & InSlot)
```

AST · строки 38–50

```
39 Инициализирует — : FSlotProxy(InSlot.GetWidget())
41 Записывает в SlotIndex значение InSlotIndex
42 Записывает в Padding значение InSlot.GetPadding()
43 Записывает в MinSize значение InSlot.GetMinSize()
44 Записывает в MaxSize значение InSlot.GetMaxSize()
45 Записывает в SizeParam.SizeRule значение InSlot.GetSizeRule()
46 Записывает в SizeParam.Value значение InSlot.GetSizeValue()
47 Записывает в SizeParam.ShrinkValue значение InSlot.GetShrinkSizeValue()
48 Записывает в HorizontalAlignment значение InSlot.GetHorizontalAlignment()
49 Записывает в VerticalAlignment значение InSlot.GetVerticalAlignment()
```

<a id="sym-1570044"></a>

## FSlotProxy::MakeGeometry

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 53 · prototype

```
FGeometry FSlotProxy::MakeGeometry(const FGeometry & InParentGeometry,const FVector2f & InChildOffset,const FVector2f & InLocalSize) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567077)

Комментарий исходника

```
Performs the same functionality as FGeometry::MakeChild, without the need for the original Widget reference.
```

<a id="sym-1570045"></a>

## FSlotProxy::UpdateFromSlot

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 61 · function

```
bool FSlotProxy::UpdateFromSlot(const int32 InSlotIndex,const SlotType & InSlot)
```

AST · строки 61–112

```
63 Объявляет — bool bAnyValueChanged = UpdateFromSlot(InSlot.GetWidget());
65 Объявляет — const FVector2f WidgetArrangedSize = InSlot.GetWidget()->GetTickSpaceGeometry().GetLocalSize();
66 Объявляет — const FVector2f WidgetDesiredSize = InSlot.GetWidget()->GetDesiredSize();
68 Если (CompareArranged)
70   Записывает в bAnyValueChanged значение bAnyValueChanged || (!ArrangedSize.Equals(WidgetArrangedSize))
72 Иначе
74   Записывает в bAnyValueChanged значение bAnyValueChanged || (!DesiredSize.Equals(WidgetDesiredSize))
77 Записывает в ArrangedSize значение WidgetArrangedSize
78 Записывает в DesiredSize значение WidgetDesiredSize
80 Записывает в bAnyValueChanged значение bAnyValueChanged || (SlotIndex != InSlotIndex)
81 Записывает в SlotIndex значение InSlotIndex
83 Записывает в bAnyValueChanged значение bAnyValueChanged || (Padding != InSlot.GetPadding())
84 Записывает в Padding значение InSlot.GetPadding()
86 Объявляет — const float SlotMinSize = InSlot.GetMinSize();
87 Записывает в bAnyValueChanged значение bAnyValueChanged || !FMath::IsNearlyEqual(MinSize, SlotMinSize)
88 Записывает в MinSize значение SlotMinSize
90 Объявляет — const float SlotMaxSize = InSlot.GetMaxSize();
91 Записывает в bAnyValueChanged значение bAnyValueChanged || !FMath::IsNearlyEqual(MaxSize, SlotMaxSize)
92 Записывает в MaxSize значение SlotMaxSize
94 Записывает в bAnyValueChanged значение bAnyValueChanged || (SizeParam.SizeRule != InSlot.GetSizeRule())
95 Записывает в SizeParam.SizeRule значение InSlot.GetSizeRule()
97 Объявляет — const float SlotSizeValue = InSlot.GetSizeValue();
98 Записывает в bAnyValueChanged значение bAnyValueChanged || !FMath::IsNearlyEqual(SizeParam.Value.Get(), SlotSizeValue)
99 Записывает в SizeParam.Value значение SlotSizeValue
101 Объявляет — const float SlotShrinkSizeValue = InSlot.GetShrinkSizeValue();
102 Записывает в bAnyValueChanged значение bAnyValueChanged || !FMath::IsNearlyEqual(SizeParam.ShrinkValue.Get(), SlotShrinkSizeValue)
103 Записывает в SizeParam.ShrinkValue значение SlotShrinkSizeValue
105 Записывает в bAnyValueChanged значение bAnyValueChanged || (HorizontalAlignment != InSlot.GetHorizontalAlignment())
106 Записывает в HorizontalAlignment значение InSlot.GetHorizontalAlignment()
108 Записывает в bAnyValueChanged значение bAnyValueChanged || (VerticalAlignment != InSlot.GetVerticalAlignment())
109 Записывает в VerticalAlignment значение InSlot.GetVerticalAlignment()
111 Возвращает bAnyValueChanged
```

<a id="sym-1570046"></a>

## FSlotProxy::operator ==

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 115 · function

```
bool FSlotProxy::operator ==(const int32 InSlotIndex) const
```

Результат определяет оператор == для левого операнда SlotIndex и правого операнда InSlotIndex.

AST · строки 115–118

```
117 Возвращает SlotIndex == InSlotIndex
```

<a id="sym-1570047"></a>

## FSlotProxy::operator <

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 121 · function

```
bool FSlotProxy::operator <(const FSlotProxy & InOtherSlot) const
```

Результат определяет оператор < для левого операнда SlotIndex и правого операнда InOtherSlot.SlotIndex.

AST · строки 121–124

```
123 Возвращает SlotIndex < InOtherSlot.SlotIndex
```

<a id="sym-1570048"></a>

## FSlotProxy::FSlotProxy

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 127 · prototype

```
FSlotProxy::FSlotProxy(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567075)

<a id="sym-1570049"></a>

## FSlotProxy::UpdateFromSlot

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 130 · prototype

```
bool FSlotProxy::UpdateFromSlot(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567076)

Комментарий исходника

```
Applies the given slot widget's values to this proxy. Will return true if any values have changed from those stored.
```

<a id="sym-1570050"></a>

## TSlotProxyIterator::TSlotProxyIterator

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 179 · function

```
TSlotProxyIterator::TSlotProxyIterator(const TArrayView<SlotProxyType> & InContainer,EFlowDirection InLayoutFlow)
```

AST · строки 179–184

```
180 Инициализирует — : Container(InContainer) , LayoutFlow(InLayoutFlow)
183 Вызывает Reset()
```

<a id="sym-1570051"></a>

## TSlotProxyIterator::TSlotProxyIterator

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 186 · function

```
TSlotProxyIterator::TSlotProxyIterator(const TArrayView<SlotProxyType> & InContainer,EOrientation InOrientation,EFlowDirection InLayoutFlow)
```

AST · строки 186–191

```
187 Инициализирует — : Container(InContainer) , LayoutFlow(InOrientation == Orient_Vertical ? EFlowDirection::LeftToRight : InLayoutFlow)
190 Вызывает Reset()
```

<a id="sym-1570052"></a>

## TSlotProxyIterator::operator ++

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 194 · function

```
TSlotProxyIterator & TSlotProxyIterator::operator ++()
```

Границы Ctags · строки 194–208

```
196 Выбор ветви — switch (LayoutFlow)
198   Ветка default
199   Ветка EFlowDirection::LeftToRight
200     Операция — ++Index
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EFlowDirection::RightToLeft
203     Операция — --Index
204     Выходит из ближайшего цикла или switch — break;
207 Возвращает *this
```

<a id="sym-1570053"></a>

## TSlotProxyIterator::operator --

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 211 · function

```
TSlotProxyIterator & TSlotProxyIterator::operator --()
```

Границы Ctags · строки 211–225

```
213 Выбор ветви — switch (LayoutFlow)
215   Ветка default
216   Ветка EFlowDirection::LeftToRight
217     Операция — --Index
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EFlowDirection::RightToLeft
220     Операция — ++Index
221     Выходит из ближайшего цикла или switch — break;
224 Возвращает *this
```

<a id="sym-1570054"></a>

## TSlotProxyIterator::operator *

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 227 · function

```
const SlotProxyType & TSlotProxyIterator::operator *() const
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 227–230

```
229 Возвращает Container[Index]
```

<a id="sym-1570055"></a>

## TSlotProxyIterator::operator *

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 232 · function

```
SlotProxyType & TSlotProxyIterator::operator *()
```

Возвращает результат индексирования Container значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Container.

Границы Ctags · строки 232–235

```
234 Возвращает Container[Index]
```

<a id="sym-1570056"></a>

## TSlotProxyIterator::operator ->

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 237 · function

```
const SlotProxyType * TSlotProxyIterator::operator ->() const
```

AST · строки 237–240

```
239 Возвращает &Container[Index]
```

<a id="sym-1570057"></a>

## TSlotProxyIterator::operator ->

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 242 · function

```
SlotProxyType * TSlotProxyIterator::operator ->()
```

AST · строки 242–245

```
244 Возвращает &Container[Index]
```

<a id="sym-1570058"></a>

## TSlotProxyIterator::operator bool

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 248 · function

```
TSlotProxyIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–251

```
250 Возвращает Container.IsValidIndex(Index)
```

<a id="sym-1570059"></a>

## TSlotProxyIterator::GetIndex

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 254 · function

```
int32 TSlotProxyIterator::GetIndex() const
```

AST · строки 254–257

```
256 Возвращает Index
```

<a id="sym-1570060"></a>

## TSlotProxyIterator::Reset

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 260 · function

```
void TSlotProxyIterator::Reset()
```

AST · строки 260–272

```
262 Выбор ветви — switch (LayoutFlow)
264   Ветка default
265   Ветка EFlowDirection::LeftToRight
266     Записывает в Index значение 0
267     Выходит из ближайшего цикла или switch — break;
268   Ветка EFlowDirection::RightToLeft
269     Записывает в Index значение Container.Num() - 1
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1570061"></a>

## TSlotProxyIterator::SetToEnd

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 275 · function

```
void TSlotProxyIterator::SetToEnd()
```

AST · строки 275–287

```
277 Выбор ветви — switch (LayoutFlow)
279   Ветка default
280   Ветка EFlowDirection::LeftToRight
281     Записывает в Index значение Container.Num() - 1
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EFlowDirection::RightToLeft
284     Записывает в Index значение 0
285     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1570062"></a>

## UE::Slate::TSlotAccessor::GetIndex

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 306 · prototype

```
int32 UE::Slate::TSlotAccessor::GetIndex(const SlotType & InSlot,const int32 InDefaultValue=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570074)

Комментарий исходника

```
Get the index of the slot within it's parent container.
```

<a id="sym-1570063"></a>

## UE::Slate::TSlotAccessor::GetWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 309 · prototype

```
TSharedRef<SWidget> UE::Slate::TSlotAccessor::GetWidget(const SlotType & InSlot) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570075)

Комментарий исходника

```
Get the contained widget. This should always be valid, and return SNullWidget by default.
```

<a id="sym-1570064"></a>

## UE::Slate::TSlotAccessor::GetVisibility

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 312 · prototype

```
EVisibility UE::Slate::TSlotAccessor::GetVisibility(const SlotType & InSlot,const EVisibility InDefaultValue=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570076)

Комментарий исходника

```
Get the current visibility state of the slot.
```

<a id="sym-1570065"></a>

## UE::Slate::TSlotAccessor::GetPadding

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 315 · prototype

```
FMargin UE::Slate::TSlotAccessor::GetPadding(const SlotType & InSlot,const FMargin & InDefaultValue=FMargin ()) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570077)

Комментарий исходника

```
Get the slot padding.
```

<a id="sym-1570066"></a>

## UE::Slate::TSlotAccessor::GetDesiredSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 318 · prototype

```
FVector2f UE::Slate::TSlotAccessor::GetDesiredSize(const SlotType & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570078)

Комментарий исходника

```
Get the slot's desired size as it was last calculated.
```

<a id="sym-1570067"></a>

## UE::Slate::TSlotAccessor::GetArrangedSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 321 · prototype

```
FVector2f UE::Slate::TSlotAccessor::GetArrangedSize(const SlotType & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570079)

Комментарий исходника

```
Get the slot's arranged size as it was last calculated.
```

<a id="sym-1570068"></a>

## UE::Slate::TSlotAccessor::GetSizeRule

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 324 · prototype

```
FSizeParam::ESizeRule UE::Slate::TSlotAccessor::GetSizeRule(const SlotType & InSlot,const FSizeParam::ESizeRule InDefaultValue=FSizeParam::SizeRule_Auto) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570080)

Комментарий исходника

```
Get the slot's applied size rule, ie. Auto, Fill.
```

<a id="sym-1570069"></a>

## UE::Slate::TSlotAccessor::GetSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 327 · prototype

```
float UE::Slate::TSlotAccessor::GetSizeValue(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570081)

Комментарий исходника

```
Get the slot's size value, applicable if the size rule is Fill or FillContent.
```

<a id="sym-1570070"></a>

## UE::Slate::TSlotAccessor::GetShrinkSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 330 · prototype

```
float UE::Slate::TSlotAccessor::GetShrinkSizeValue(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570082)

Комментарий исходника

```
Get the slot's shrink size value, applicable if the size rule is FillContent.
```

<a id="sym-1570071"></a>

## UE::Slate::TSlotAccessor::GetMinSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 333 · prototype

```
float UE::Slate::TSlotAccessor::GetMinSize(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570083)

Комментарий исходника

```
Get the slot's minimum size, if set. A value of 0.0f indicates this is not set.
```

<a id="sym-1570072"></a>

## UE::Slate::TSlotAccessor::GetMaxSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 336 · prototype

```
float UE::Slate::TSlotAccessor::GetMaxSize(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570084)

Комментарий исходника

```
Get the slot's maximum size, if set. A value of 0.0f indicates this is not set.
```

<a id="sym-1570073"></a>

## UE::Slate::TSlotAccessor::MakeArrangedWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 339 · prototype

```
FArrangedWidget UE::Slate::TSlotAccessor::MakeArrangedWidget(const SlotType & InSlot,const FGeometry & InAllottedGeometry,const FVector2f & InLocalOffset,const FVector2f & InLocalSize) const
```

[Разбор связанной реализации](symbols-1571.md#sym-1570085)

Комментарий исходника

```
Makes an arranged widget for the given Slot. This usually wraps FGeometry::MakeChild().
```

<a id="sym-1570074"></a>

## UE::Slate::TSlotAccessor::GetIndex

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 350 · function

```
int32 UE::Slate::TSlotAccessor::GetIndex(const SlotType & InSlot,const int32 InDefaultValue=INDEX_NONE) const
```

AST · строки 350–353

```
352 Возвращает InDefaultValue
```

<a id="sym-1570075"></a>

## UE::Slate::TSlotAccessor::GetWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 356 · function

```
TSharedRef<SWidget> UE::Slate::TSlotAccessor::GetWidget(const SlotType & InSlot) const
```

Возвращает результат InSlot.GetWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает InSlot.GetWidget()
```

<a id="sym-1570076"></a>

## UE::Slate::TSlotAccessor::GetVisibility

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 362 · function

```
EVisibility UE::Slate::TSlotAccessor::GetVisibility(const SlotType & InSlot,const EVisibility InDefaultValue=EVisibility::Visible) const
```

AST · строки 362–365

```
364 Возвращает InSlot.GetWidget()->GetVisibility()
```

<a id="sym-1570077"></a>

## UE::Slate::TSlotAccessor::GetPadding

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 368 · function

```
FMargin UE::Slate::TSlotAccessor::GetPadding(const SlotType & InSlot,const FMargin & InDefaultValue=FMargin ()) const
```

Возвращает результат InSlot.GetPadding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает InSlot.GetPadding()
```

<a id="sym-1570078"></a>

## UE::Slate::TSlotAccessor::GetDesiredSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 374 · function

```
FVector2f UE::Slate::TSlotAccessor::GetDesiredSize(const SlotType & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

AST · строки 374–377

```
376 Возвращает InSlot.GetWidget()->GetDesiredSize()
```

<a id="sym-1570079"></a>

## UE::Slate::TSlotAccessor::GetArrangedSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 380 · function

```
FVector2f UE::Slate::TSlotAccessor::GetArrangedSize(const SlotType & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

AST · строки 380–383

```
382 Возвращает InSlot.GetWidget()->GetTickSpaceGeometry().Size
```

<a id="sym-1570080"></a>

## UE::Slate::TSlotAccessor::GetSizeRule

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 386 · function

```
FSizeParam::ESizeRule UE::Slate::TSlotAccessor::GetSizeRule(const SlotType & InSlot,const FSizeParam::ESizeRule InDefaultValue=FSizeParam::SizeRule_Auto) const
```

Возвращает результат InSlot.GetSizeRule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает InSlot.GetSizeRule()
```

<a id="sym-1570081"></a>

## UE::Slate::TSlotAccessor::GetSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 392 · function

```
float UE::Slate::TSlotAccessor::GetSizeValue(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.GetSizeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает InSlot.GetSizeValue()
```

<a id="sym-1570082"></a>

## UE::Slate::TSlotAccessor::GetShrinkSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 398 · function

```
float UE::Slate::TSlotAccessor::GetShrinkSizeValue(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.GetShrinkSizeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает InSlot.GetShrinkSizeValue()
```

<a id="sym-1570083"></a>

## UE::Slate::TSlotAccessor::GetMinSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 404 · function

```
float UE::Slate::TSlotAccessor::GetMinSize(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.GetMinSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает InSlot.GetMinSize()
```

<a id="sym-1570084"></a>

## UE::Slate::TSlotAccessor::GetMaxSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 410 · function

```
float UE::Slate::TSlotAccessor::GetMaxSize(const SlotType & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.GetMaxSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает InSlot.GetMaxSize()
```

<a id="sym-1570085"></a>

## UE::Slate::TSlotAccessor::MakeArrangedWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 416 · function

```
FArrangedWidget UE::Slate::TSlotAccessor::MakeArrangedWidget(const SlotType & InSlot,const FGeometry & InAllottedGeometry,const FVector2f & InLocalOffset,const FVector2f & InLocalSize) const
```

AST · строки 416–426

```
418 Возвращает InAllottedGeometry.MakeChild( // The child widget being arranged GetWidget(InSlot), // Child's local position (i.e. position within parent)
				InLocalOffset,
				// Child's size InLocalSize )
```

<a id="sym-1570086"></a>

## UE::Slate::TSlotAccessor::GetIndex

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 436 · function

```
int32 UE::Slate::TSlotAccessor::GetIndex(const FSlotProxy & InSlot,const int32 InDefaultValue=INDEX_NONE) const
```

AST · строки 436–439

```
438 Возвращает InSlot.SlotIndex
```

<a id="sym-1570087"></a>

## UE::Slate::TSlotAccessor::GetWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 442 · function

```
TSharedRef<SWidget> UE::Slate::TSlotAccessor::GetWidget(const FSlotProxy & InSlot) const
```

AST · строки 442–445

```
444 Возвращает InSlot.Widget.IsValid() ? InSlot.Widget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1570088"></a>

## UE::Slate::TSlotAccessor::GetVisibility

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 448 · function

```
EVisibility UE::Slate::TSlotAccessor::GetVisibility(const FSlotProxy & InSlot,const EVisibility InDefaultValue=EVisibility::Visible) const
```

AST · строки 448–451

```
450 Возвращает InSlot.Visibility
```

<a id="sym-1570089"></a>

## UE::Slate::TSlotAccessor::GetPadding

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 454 · function

```
FMargin UE::Slate::TSlotAccessor::GetPadding(const FSlotProxy & InSlot,const FMargin & InDefaultValue=FMargin ()) const
```

AST · строки 454–457

```
456 Возвращает InSlot.Padding
```

<a id="sym-1570090"></a>

## UE::Slate::TSlotAccessor::GetDesiredSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 460 · function

```
FVector2f UE::Slate::TSlotAccessor::GetDesiredSize(const FSlotProxy & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

AST · строки 460–463

```
462 Возвращает InSlot.DesiredSize
```

<a id="sym-1570091"></a>

## UE::Slate::TSlotAccessor::GetArrangedSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 466 · function

```
FVector2f UE::Slate::TSlotAccessor::GetArrangedSize(const FSlotProxy & InSlot,const FVector2f & InDefaultValue=FVector2f::ZeroVector) const
```

AST · строки 466–469

```
468 Возвращает InSlot.ArrangedSize
```

<a id="sym-1570092"></a>

## UE::Slate::TSlotAccessor::GetSizeRule

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 472 · function

```
FSizeParam::ESizeRule UE::Slate::TSlotAccessor::GetSizeRule(const FSlotProxy & InSlot,const FSizeParam::ESizeRule InDefaultValue=FSizeParam::SizeRule_Auto) const
```

AST · строки 472–475

```
474 Возвращает InSlot.SizeParam.SizeRule
```

<a id="sym-1570093"></a>

## UE::Slate::TSlotAccessor::GetSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 478 · function

```
float UE::Slate::TSlotAccessor::GetSizeValue(const FSlotProxy & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.SizeParam.Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает InSlot.SizeParam.Value.Get()
```

<a id="sym-1570094"></a>

## UE::Slate::TSlotAccessor::GetShrinkSizeValue

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 484 · function

```
float UE::Slate::TSlotAccessor::GetShrinkSizeValue(const FSlotProxy & InSlot,const float & InDefaultValue=0.0f) const
```

Возвращает результат InSlot.SizeParam.ShrinkValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает InSlot.SizeParam.ShrinkValue.Get()
```

<a id="sym-1570095"></a>

## UE::Slate::TSlotAccessor::GetMinSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 490 · function

```
FVector2f::FReal UE::Slate::TSlotAccessor::GetMinSize(const FSlotProxy & InSlot,const FVector2f::FReal & InDefaultValue=0.0f) const
```

AST · строки 490–493

```
492 Возвращает InSlot.MinSize
```

<a id="sym-1570096"></a>

## UE::Slate::TSlotAccessor::GetMaxSize

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 496 · function

```
FVector2f::FReal UE::Slate::TSlotAccessor::GetMaxSize(const FSlotProxy & InSlot,const FVector2f::FReal & InDefaultValue=0.0f) const
```

AST · строки 496–499

```
498 Возвращает InSlot.MaxSize
```

<a id="sym-1570097"></a>

## UE::Slate::TSlotAccessor::MakeArrangedWidget

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 502 · function

```
FArrangedWidget UE::Slate::TSlotAccessor::MakeArrangedWidget(const FSlotProxy & InSlot,const FGeometry & InAllottedGeometry,const FVector2f & InLocalOffset,const FVector2f & InLocalSize) const
```

AST · строки 502–508

```
504 Возвращает InAllottedGeometry.MakeChild( GetWidget(InSlot), InLocalOffset, InLocalSize)
```

<a id="sym-1570098"></a>

## ArrangeUtils::GetChildAlignment::AsInt

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 540 · prototype

```
int32 ArrangeUtils::GetChildAlignment::AsInt(EFlowDirection InFlowDirection,const SlotType & InSlot)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1571.md#sym-1570099) · [вариант 2](symbols-1571.md#sym-1570100)

<a id="sym-1570099"></a>

## ArrangeUtils::GetChildAlignment::AsInt

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 547 · function

```
int32 ArrangeUtils::GetChildAlignment::AsInt(EFlowDirection InFlowDirection,const SlotType & InSlot)
```

AST · строки 547–575

```
549 Объявляет — EHorizontalAlignment HorizontalAlignment;
550 Если (std::is_base_of_v<FSlotProxy, std::decay_t<SlotType>>)
552   Записывает в HorizontalAlignment значение InSlot.HorizontalAlignment
554 Иначе
556   Записывает в HorizontalAlignment значение InSlot.GetHorizontalAlignment()
559 Выбор ветви — switch (InFlowDirection)
561   Ветка default
562   Ветка EFlowDirection::LeftToRight
563     Возвращает static_cast<int32>(HorizontalAlignment)
564   Ветка EFlowDirection::RightToLeft
565     Выбор ветви — switch (HorizontalAlignment)
567       Ветка HAlign_Left
568         Возвращает static_cast<int32>(HAlign_Right)
569       Ветка HAlign_Right
570         Возвращает static_cast<int32>(HAlign_Left)
571       Ветка default
572         Возвращает static_cast<int32>(HorizontalAlignment)
```

<a id="sym-1570100"></a>

## ArrangeUtils::GetChildAlignment::AsInt

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 582 · function

```
int32 ArrangeUtils::GetChildAlignment::AsInt(EFlowDirection InFlowDirection,const SlotType & InSlot)
```

AST · строки 582–596

```
584 Объявляет — EVerticalAlignment VerticalAlignment;
585 Если (std::is_base_of_v<FSlotProxy, std::decay_t<SlotType>>)
587   Записывает в VerticalAlignment значение InSlot.VerticalAlignment
589 Иначе
591   Записывает в VerticalAlignment значение InSlot.GetVerticalAlignment()
595 Возвращает static_cast<int32>(VerticalAlignment)
```

<a id="sym-1570101"></a>

## ArrangeUtils::AlignFill

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 604 · function

```
AlignmentArrangeResult ArrangeUtils::AlignFill(float AllottedSize,const FMargin & SlotPadding,const float ContentScale=1.0f)
```

AST · строки 604–610

```
606 Объявляет — const FMargin& Margin = SlotPadding;
607 Объявляет — const float TotalMargin = Margin.GetTotalSpaceAlong<Orientation>();
608 Объявляет — const float MarginPre = (Orientation == Orient_Horizontal) ? Margin.Left : Margin.Top;
609 Возвращает AlignmentArrangeResult(MarginPre, FMath::Max((AllottedSize - TotalMargin) * ContentScale, 0.f))
```

<a id="sym-1570102"></a>

## ArrangeUtils::AlignCenter

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 617 · function

```
AlignmentArrangeResult ArrangeUtils::AlignCenter(float AllottedSize,float ChildDesiredSize,const FMargin & SlotPadding,const float ContentScale=1.0f,bool bClampToParent=true)
```

AST · строки 617–625

```
619 Объявляет — const FMargin& Margin = SlotPadding;
620 Объявляет — const float TotalMargin = Margin.GetTotalSpaceAlong<Orientation>();
621 Объявляет — const float MarginPre = (Orientation == Orient_Horizontal) ? Margin.Left : Margin.Top;
622 Объявляет — const float MarginPost = (Orientation == Orient_Horizontal) ? Margin.Right : Margin.Bottom;
623 Объявляет — const float ChildSize = FMath::Max((bClampToParent ? FMath::Min(ChildDesiredSize, AllottedSize - TotalMargin) : ChildDesiredSize), 0.f);
624 Возвращает AlignmentArrangeResult((AllottedSize - ChildSize) / 2.0f + MarginPre - MarginPost, ChildSize)
```

<a id="sym-1570103"></a>

## LayoutPaddingWithFlow

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 628 · prototype

```
FMargin LayoutPaddingWithFlow(EFlowDirection InLayoutFlow,const FMargin & InPadding)
```

[Разбор связанной реализации](symbols-1571.md#sym-1570117)

<a id="sym-1570104"></a>

## AlignChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 642 · function

```
AlignmentArrangeResult AlignChild(EFlowDirection InLayoutFlow,float AllottedSize,float ChildDesiredSize,const SlotType & ChildToArrange,const FMargin & SlotPadding,const float & ContentScale=1.0f,bool bClampToParent=true)
```

AST · строки 642–671

```
644 Объявляет — const FMargin& Margin = SlotPadding;
645 Объявляет — const float TotalMargin = Margin.GetTotalSpaceAlong<Orientation>();
646 Объявляет — const float MarginPre = ( Orientation == Orient_Horizontal ) ? Margin.Left : Margin.Top;
647 Объявляет — const float MarginPost = ( Orientation == Orient_Horizontal ) ? Margin.Right : Margin.Bottom;
649 Объявляет — const int32 Alignment = ArrangeUtils::GetChildAlignment<Orientation>::AsInt(InLayoutFlow, ChildToArrange);
651 Выбор ветви — switch (Alignment)
653   Ветка HAlign_Fill
654     Возвращает AlignmentArrangeResult(MarginPre, FMath::Max((AllottedSize - TotalMargin) * ContentScale, 0.f))
657 Объявляет — const float ChildSize = FMath::Max((bClampToParent ? FMath::Min(ChildDesiredSize, AllottedSize - TotalMargin) : ChildDesiredSize), 0.f);
659 Выбор ветви — switch( Alignment )
661   Ветка HAlign_Left
662     Возвращает AlignmentArrangeResult(MarginPre, ChildSize)
663   Ветка HAlign_Center
664     Возвращает AlignmentArrangeResult(( AllottedSize - ChildSize ) / 2.0f + MarginPre - MarginPost, ChildSize)
665   Ветка HAlign_Right
666     Возвращает AlignmentArrangeResult(AllottedSize - ChildSize - MarginPost, ChildSize)
670 Возвращает AlignmentArrangeResult(MarginPre, FMath::Max(( AllottedSize - TotalMargin ) * ContentScale, 0.f))
```

<a id="sym-1570105"></a>

## AlignChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 674 · function

```
AlignmentArrangeResult AlignChild(float AllottedSize,float ChildDesiredSize,const SlotType & ChildToArrange,const FMargin & SlotPadding,const float & ContentScale=1.0f,bool bClampToParent=true)
```

AST · строки 674–677

```
676 Возвращает AlignChild<Orientation, SlotType>(EFlowDirection::LeftToRight, AllottedSize, ChildDesiredSize, ChildToArrange, SlotPadding, ContentScale, bClampToParent)
```

<a id="sym-1570106"></a>

## AlignChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 680 · function

```
AlignmentArrangeResult AlignChild(EFlowDirection InLayoutFlow,float AllottedSize,const SlotType & ChildToArrange,const FMargin & SlotPadding,const float & ContentScale=1.0f,bool bClampToParent=true)
```

AST · строки 680–723

```
682 Объявляет — const FMargin& Margin = SlotPadding;
683 Объявляет — const float TotalMargin = Margin.GetTotalSpaceAlong<Orientation>();
684 Объявляет — const float MarginPre = ( Orientation == Orient_Horizontal ) ? Margin.Left : Margin.Top;
685 Объявляет — const float MarginPost = ( Orientation == Orient_Horizontal ) ? Margin.Right : Margin.Bottom;
687 Объявляет — const int32 Alignment = ArrangeUtils::GetChildAlignment<Orientation>::AsInt(InLayoutFlow, ChildToArrange);
689 Выбор ветви — switch (Alignment)
691   Ветка HAlign_Fill
692     Возвращает AlignmentArrangeResult(MarginPre, FMath::Max((AllottedSize - TotalMargin) * ContentScale, 0.f))
695 Объявляет — float ChildDesiredSize = 0.0f;
696 Если (std::is_base_of_v<FSlotProxy, std::decay_t<SlotType>>)
698   Записывает в ChildDesiredSize значение ( Orientation == Orient_Horizontal ) ? ( ChildToArrange.DesiredSize.X * ContentScale ) : ( ChildToArrange.DesiredSize.Y * ContentScale )
702 Иначе
704   Записывает в ChildDesiredSize значение ( Orientation == Orient_Horizontal ) ? ( ChildToArrange.GetWidget()->GetDesiredSize().X * ContentScale ) : ( ChildToArrange.GetWidget()->GetDesiredSize().Y * ContentScale )
709 Объявляет — const float ChildSize = FMath::Max((bClampToParent ? FMath::Min(ChildDesiredSize, AllottedSize - TotalMargin) : ChildDesiredSize), 0.f);
711 Выбор ветви — switch ( Alignment )
713   Ветка HAlign_Left
714     Возвращает AlignmentArrangeResult(MarginPre, ChildSize)
715   Ветка HAlign_Center
716     Возвращает AlignmentArrangeResult(( AllottedSize - ChildSize ) / 2.0f + MarginPre - MarginPost, ChildSize)
717   Ветка HAlign_Right
718     Возвращает AlignmentArrangeResult(AllottedSize - ChildSize - MarginPost, ChildSize)
722 Возвращает AlignmentArrangeResult(MarginPre, FMath::Max((AllottedSize - TotalMargin) * ContentScale, 0.f))
```

<a id="sym-1570107"></a>

## AlignChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 726 · function

```
AlignmentArrangeResult AlignChild(float AllottedSize,const SlotType & ChildToArrange,const FMargin & SlotPadding,const float & ContentScale=1.0f,bool bClampToParent=true)
```

AST · строки 726–729

```
728 Возвращает AlignChild<Orientation, SlotType>(EFlowDirection::LeftToRight, AllottedSize, ChildToArrange, SlotPadding, ContentScale, bClampToParent)
```

<a id="sym-1570108"></a>

## ArrangeSingleChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 737 · function

```
void ArrangeSingleChild(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,const SlotType & ChildSlot,const TAttribute<FVector2D> & ContentScale)
```

AST · строки 737–740

```
739 Вызывает ArrangeSingleChild<SlotType>(EFlowDirection::LeftToRight, AllottedGeometry, ArrangedChildren, ChildSlot, ContentScale)
```

<a id="sym-1570109"></a>

## ArrangeSingleChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 743 · function

```
void ArrangeSingleChild(EFlowDirection InFlowDirection,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,const SlotType & ChildSlot,const TAttribute<FVector2D> & ContentScale)
```

AST · строки 743–759

```
745 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
746 Если ( ArrangedChildren.Accepts(ChildVisibility) )
748   Объявляет — const FVector2D ThisContentScale = ContentScale.Get();
749   Объявляет — const FMargin SlotPadding(LayoutPaddingWithFlow(InFlowDirection, ChildSlot.GetPadding()));
750   Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(InFlowDirection, AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding, ThisContentScale.X);
751   Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding, ThisContentScale.Y);
753   Вызывает ArrangedChildren.AddWidget( ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XResult.Offset, YResult.Offset), FVector2D(XResult.Size, YResult.Size) ) )
```

<a id="sym-1570110"></a>

## ArrangeSingleChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 762 · function

```
void ArrangeSingleChild(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,const SlotType & ChildSlot,const FVector2D & ContentScale)
```

AST · строки 762–765

```
764 Вызывает ArrangeSingleChild<SlotType>(EFlowDirection::LeftToRight, AllottedGeometry, ArrangedChildren, ChildSlot, ContentScale)
```

<a id="sym-1570111"></a>

## ArrangeSingleChild

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 768 · function

```
void ArrangeSingleChild(EFlowDirection InFlowDirection,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,const SlotType & ChildSlot,const FVector2D & ContentScale)
```

AST · строки 768–784

```
770 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
771 Если (ArrangedChildren.Accepts(ChildVisibility))
773   Объявляет — const FVector2D ThisContentScale = ContentScale;
774   Объявляет — const FMargin SlotPadding(LayoutPaddingWithFlow(InFlowDirection, ChildSlot.GetPadding()));
775   Объявляет — const AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(InFlowDirection, AllottedGeometry.GetLocalSize().X, ChildSlot, SlotPadding, ThisContentScale.X);
776   Объявляет — const AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.GetLocalSize().Y, ChildSlot, SlotPadding, ThisContentScale.Y);
778   Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2f(XResult.Size, YResult.Size), FSlateLayoutTransform(FVector2f(XResult.Offset, YResult.Offset)) ))
```

<a id="sym-1570112"></a>

## ArrangeChildrenInStack

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 798 · function

```
void ArrangeChildrenInStack(EFlowDirection InLayoutFlow,const InputChildrenType & InChildren,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,float InOffset,bool bInAllowShrink,FVector2D & OutArrangedSize)
```

AST · строки 798–1149

```
800 Если (InChildren.Num() == 0)
802   Завершает вызов без значения
810 Объявляет — auto ClampSize = [](const float Size, const float MinSize, const float MaxSize) { return FMath::Clamp( Size, MinSize > 0.0f ? MinSize : 0.0f, MaxSize > 0.0f ? MaxSize : std::numeric_limits<float>::max()); };
818 Объявляет — float GrowStretchCoefficientTotal = 0.0f;
819 Объявляет — float ShrinkStretchCoefficientTotal = 0.0f;
820 Объявляет — float FixedSizeTotal = 0.0f;
821 Объявляет — float StretchSizeTotal = 0.0f;
823 Операция — struct FStretchItem { // Size of the item float Size = 0.0f; // Initial size of the item float BasisSize = 0.0f; // Min size constraint of the item. float MinSize = 0.0f; // Max size constraint of the item. float MaxSize = 0.0f; // Stretch coefficient when the items are growing. float GrowStretchValue = 0.0f; // Stretch coefficient when the items are shrinking. float ShrinkStretchValue = 0.0f; // True if the constraints of the item has been satisfied. bool bFrozen = false; // Sizing rule for the item. FSizeParam::ESizeRule SizeRule = FSizeParam::ESizeRule::SizeRule_Auto; }
842 Объявляет — TArray<FStretchItem, TInlineAllocator<16>> StretchItems;
843 Вызывает StretchItems.Init({}, InChildren.Num())
845 Объявляет — bool bAnyChildVisible = false;
846 Объявляет — bool bAnyStretchContentItems = false;
847 Объявляет — bool bAnyStretchItems = false;
849 Объявляет — UE::Slate::TSlotAccessor<std::decay_t<InputSlotType>> SlotAccessor;
853 Цикл — for (int32 ChildIndex = 0; ChildIndex < InChildren.Num(); ++ChildIndex)
855   Объявляет — const InputSlotType& CurChild = InChildren[ChildIndex];
857   Если (SlotAccessor.GetVisibility(CurChild) != EVisibility::Collapsed)
859     Записывает в bAnyChildVisible значение true
862     Обновляет FixedSizeTotal операцией += с SlotAccessor.GetPadding(CurChild).template GetTotalSpaceAlong<Orientation>()
864     Объявляет — FVector2f ChildDesiredSize = SlotAccessor.GetDesiredSize(CurChild);
867     Объявляет — float ChildSize = (Orientation == Orient_Vertical) ? ChildDesiredSize.Y : ChildDesiredSize.X;
871     Объявляет — const float MinSize = SlotAccessor.GetMinSize(CurChild);
872     Объявляет — const float MaxSize = SlotAccessor.GetMaxSize(CurChild);
874     Объявляет — FStretchItem& Item = StretchItems[ChildIndex];
875     Записывает в Item.MinSize значение MinSize
876     Записывает в Item.MaxSize значение MaxSize
877     Записывает в Item.SizeRule значение SlotAccessor.GetSizeRule(CurChild)
880     Записывает в ChildSize значение ClampSize(ChildSize, MinSize, MaxSize)
882     Если (Item.SizeRule == FSizeParam::SizeRule_Stretch)
885       Записывает в Item.GrowStretchValue значение SlotAccessor.GetSizeValue(CurChild)
886       Записывает в Item.ShrinkStretchValue значение Item.GrowStretchValue
887       Записывает в Item.Size значение 0.0f
888       Записывает в Item.BasisSize значение 0.0f
891       Обновляет GrowStretchCoefficientTotal операцией += с Item.GrowStretchValue
892       Обновляет ShrinkStretchCoefficientTotal операцией += с Item.ShrinkStretchValue
893       Обновляет StretchSizeTotal операцией += с ChildSize
895       Записывает в bAnyStretchItems значение true
897     Иначе
897       Если (Item.SizeRule == FSizeParam::SizeRule_StretchContent)
900         Записывает в Item.GrowStretchValue значение FMath::Max(0.f, SlotAccessor.GetSizeValue(CurChild))
901         Записывает в Item.ShrinkStretchValue значение FMath::Max(0.f, SlotAccessor.GetShrinkSizeValue(CurChild))
902         Записывает в Item.Size значение ChildSize
903         Записывает в Item.BasisSize значение ChildSize
906         Обновляет GrowStretchCoefficientTotal операцией += с Item.GrowStretchValue
907         Обновляет ShrinkStretchCoefficientTotal операцией += с Item.ShrinkStretchValue
908         Обновляет StretchSizeTotal операцией += с ChildSize
910         Записывает в bAnyStretchContentItems значение true
912       Иначе
914         Обновляет FixedSizeTotal операцией += с ChildSize
916         Записывает в Item.GrowStretchValue значение 0.0f
917         Записывает в Item.ShrinkStretchValue значение 0.0f
918         Записывает в Item.Size значение ChildSize
919         Записывает в Item.BasisSize значение ChildSize
924 Если (!bAnyChildVisible)
926   Завершает вызов без значения
930 Объявляет — const float MinAvailableSpace = bInAllowShrink ? 0.0f : StretchSizeTotal;
932 Объявляет — const float AllottedSize = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
937 Объявляет — float AvailableSpace = FMath::Max(MinAvailableSpace, AllottedSize - FixedSizeTotal);
940 Если (bAnyStretchItems && GrowStretchCoefficientTotal > 0.0f)
943   Объявляет — float UsedSpace = 0.0f;
944   Перебор — for (FStretchItem& Item : StretchItems)
946     Если (Item.SizeRule == FSizeParam::SizeRule_Stretch)
950       Объявляет — const float Size = AvailableSpace * Item.GrowStretchValue / GrowStretchCoefficientTotal;
952       Записывает в Item.Size значение ClampSize(Size, Item.MinSize, Item.MaxSize)
954       Обновляет UsedSpace операцией += с Item.Size
957   Обновляет AvailableSpace операцией -= с UsedSpace
961 Объявляет — const bool bIsGrowing = AvailableSpace > StretchSizeTotal;
963 Объявляет — const bool bCanStretch = bIsGrowing ? (GrowStretchCoefficientTotal > 0.0f) : (ShrinkStretchCoefficientTotal > 0.0f);
967 Если (bAnyStretchContentItems && bCanStretch)
972   Объявляет — int32 NumStretchContentItems = 0;
973   Перебор — for (FStretchItem& Item : StretchItems)
975     Если (Item.SizeRule == FSizeParam::SizeRule_StretchContent)
977       Обновляет AvailableSpace операцией -= с Item.Size
978       Операция — NumStretchContentItems++
981       Если (bIsGrowing)
983         Обновляет Item.bFrozen операцией |= с FMath::IsNearlyZero(Item.GrowStretchValue)
985       Иначе
987         Обновляет Item.bFrozen операцией |= с FMath::IsNearlyZero(Item.ShrinkStretchValue)
998   Объявляет — const int32 MaxPasses = FMath::Min(NumStretchContentItems, 5);
999   Цикл — for (int32 Pass = 0; Pass < MaxPasses; Pass++)
1002     Если (FMath::IsNearlyZero(AvailableSpace))
1004       Выходит из ближайшего цикла или switch — break;
1008     Записывает в GrowStretchCoefficientTotal значение 0.0f
1009     Записывает в ShrinkStretchCoefficientTotal значение 0.0f
1011     Перебор — for (const FStretchItem& Item : StretchItems)
1013       Если (Item.SizeRule == FSizeParam::SizeRule_StretchContent && !Item.bFrozen)
1017         Обновляет GrowStretchCoefficientTotal операцией += с Item.GrowStretchValue
1019         Обновляет ShrinkStretchCoefficientTotal операцией += с Item.ShrinkStretchValue * Item.BasisSize
1023     Объявляет — const float StretchCoefficientTotal = bIsGrowing ? GrowStretchCoefficientTotal : ShrinkStretchCoefficientTotal;
1028     Если (StretchCoefficientTotal < UE_KINDA_SMALL_NUMBER)
1030       Выходит из ближайшего цикла или switch — break;
1033     Объявляет — float ConsumedSpace = 0.0f;
1035     Перебор — for (FStretchItem& Item : StretchItems)
1037       Если (Item.SizeRule == FSizeParam::SizeRule_StretchContent && !Item.bFrozen)
1040         Объявляет — const float SizeAdjust = bIsGrowing ? (AvailableSpace * (Item.GrowStretchValue / GrowStretchCoefficientTotal)) : (AvailableSpace * (Item.ShrinkStretchValue * Item.BasisSize / ShrinkStretchCoefficientTotal));
1045         Если (FMath::IsNearlyZero(SizeAdjust))
1047           Записывает в Item.bFrozen значение true
1048           Переходит к следующей итерации — continue;
1051         Объявляет — const float MinSize = Item.MinSize;
1052         Объявляет — const float MaxSize = Item.MaxSize;
1053         Объявляет — const bool bHasMaxConstraint = MaxSize > 0.0f;
1055         Если ((Item.Size + SizeAdjust) <= MinSize)
1058           Обновляет ConsumedSpace операцией += с MinSize - Item.Size
1059           Записывает в Item.Size значение MinSize
1060           Записывает в Item.bFrozen значение true
1062         Иначе
1062           Если (bHasMaxConstraint && (Item.Size + SizeAdjust) >= MaxSize)
1066             Обновляет ConsumedSpace операцией += с MaxSize - Item.Size
1067             Записывает в Item.Size значение MaxSize
1068             Записывает в Item.bFrozen значение true
1070           Иначе
1073             Обновляет ConsumedSpace операцией += с SizeAdjust
1074             Обновляет Item.Size операцией += с SizeAdjust
1079     Обновляет AvailableSpace операцией -= с ConsumedSpace
1085 Объявляет — float PositionSoFar = 0.0f;
1087 Вызывает ArrangedChildren.Reserve(ArrangedChildren.Num() + InChildren.Num())
1089 Операция — using SlotIteratorType = typename UE::Slate::TSlotIterator<InputSlotType>::Type;
1092 Объявляет — FVector2D ArrangedWidgetsMin = FVector2D(FLT_MAX, FLT_MAX);
1093 Объявляет — FVector2D ArrangedWidgetsMax = FVector2D(FLT_MIN, FLT_MIN);
1095 Цикл — for (SlotIteratorType It(InChildren, Orientation, InLayoutFlow); It; ++It)
1097   Объявляет — const InputSlotType& CurChild = *It;
1099   Объявляет — const EVisibility ChildVisibility = SlotAccessor.GetVisibility(CurChild);
1103   Объявляет — const float ChildSize = StretchItems[It.GetIndex()].Size;
1105   Объявляет — const FMargin SlotPadding(LayoutPaddingWithFlow(InLayoutFlow, SlotAccessor.GetPadding(CurChild)));
1107   Объявляет — FVector2f SlotSize = (Orientation == Orient_Vertical) ? FVector2f(AllottedGeometry.GetLocalSize().X, ChildSize + SlotPadding.template GetTotalSpaceAlong<Orient_Vertical>()) : FVector2f(ChildSize + SlotPadding.template GetTotalSpaceAlong<Orient_Horizontal>(), AllottedGeometry.GetLocalSize().Y);
1112   Объявляет — const AlignmentArrangeResult XAlignmentResult = AlignChild<Orient_Horizontal>(InLayoutFlow, SlotSize.X, CurChild, SlotPadding);
1113   Объявляет — const AlignmentArrangeResult YAlignmentResult = AlignChild<Orient_Vertical>(SlotSize.Y, CurChild, SlotPadding);
1115   Объявляет — const FVector2f LocalPosition = (Orientation == Orient_Vertical) ? FVector2f(XAlignmentResult.Offset, PositionSoFar + YAlignmentResult.Offset + InOffset) : FVector2f(PositionSoFar + XAlignmentResult.Offset + InOffset, YAlignmentResult.Offset);
1119   Объявляет — const FVector2f LocalSize = FVector2f(XAlignmentResult.Size, YAlignmentResult.Size);
1121   Записывает в ArrangedWidgetsMin значение FVector2D::Min(ArrangedWidgetsMin, static_cast<FVector2D>(LocalPosition))
1122   Записывает в ArrangedWidgetsMax значение FVector2D::Max(ArrangedWidgetsMax, static_cast<FVector2D>(LocalPosition + LocalSize))
1124   Вызывает ArrangedChildren.AddWidget( ChildVisibility, SlotAccessor.MakeArrangedWidget( CurChild, AllottedGeometry, LocalPosition, LocalSize))
1132   Если (std::is_same_v<TArrayView<InputSlotType>, std::decay_t<InputChildrenType>> && !std::is_const_v<typename TArrayView<InputSlotType>::ElementType>)
1135     Объявляет — InputSlotType& MutableChild = (*It);
1138     Записывает в MutableChild.ArrangedSize значение LocalSize
1141   Если (ChildVisibility != EVisibility::Collapsed)
1144     Обновляет PositionSoFar операцией += с (Orientation == Orient_Vertical) ? SlotSize.Y : SlotSize.X
1148 Записывает в OutArrangedSize значение ArrangedWidgetsMax - ArrangedWidgetsMin
```

<a id="sym-1570113"></a>

## ArrangeChildrenInStack::__anon9b373d890102

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 811 · function

```
ArrangeChildrenInStack::__anon9b373d890102(const float Size, const float MinSize, const float MaxSize)
```

Лямбда AST · строки 811–816

```
810 Захват лямбды — []
812 Возвращает FMath::Clamp( Size, MinSize > 0.0f ? MinSize : 0.0f, MaxSize > 0.0f ? MaxSize : std::numeric_limits<float>::max())
```

<a id="sym-1570114"></a>

## ArrangeChildrenInStack

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 1155 · function

```
void ArrangeChildrenInStack(EFlowDirection InLayoutFlow,const TConstArrayView<SlotType> & Children,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,float InOffset,bool bInAllowShrink,FVector2D & OutArrangedSize)
```

AST · строки 1155–1158

```
1157 Вызывает ArrangeChildrenInStack<Orientation, TConstArrayView<SlotType>, const SlotType>(InLayoutFlow, Children, AllottedGeometry, ArrangedChildren, InOffset, bInAllowShrink, OutArrangedSize)
```

<a id="sym-1570115"></a>

## ArrangeChildrenInStack

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 1164 · function

```
void ArrangeChildrenInStack(EFlowDirection InLayoutFlow,const TArrayView<SlotType> & Children,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,float InOffset,bool bInAllowShrink,FVector2D & OutArrangedSize)
```

AST · строки 1164–1167

```
1166 Вызывает ArrangeChildrenInStack<Orientation, TArrayView<SlotType>, SlotType>(InLayoutFlow, Children, AllottedGeometry, ArrangedChildren, InOffset, bInAllowShrink, OutArrangedSize)
```

<a id="sym-1570116"></a>

## ArrangeChildrenInStack

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 1173 · function

```
void ArrangeChildrenInStack(EFlowDirection InLayoutFlow,const TPanelChildren<SlotType> & Children,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,float InOffset,bool bInAllowShrink)
```

AST · строки 1173–1177

```
1175 Объявляет — FVector2D Unused;
1176 Вызывает ArrangeChildrenInStack<Orientation, TPanelChildren<SlotType>, SlotType>(InLayoutFlow, Children, AllottedGeometry, ArrangedChildren, InOffset, bInAllowShrink, Unused)
```

<a id="sym-1570117"></a>

## LayoutPaddingWithFlow

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 1179 · function

```
FMargin LayoutPaddingWithFlow(EFlowDirection InLayoutFlow,const FMargin & InPadding)
```

AST · строки 1179–1189

```
1181 Объявляет — FMargin ReturnPadding(InPadding);
1182 Если (InLayoutFlow == EFlowDirection::RightToLeft)
1184   Объявляет — float Temp = ReturnPadding.Left;
1185   Записывает в ReturnPadding.Left значение ReturnPadding.Right
1186   Записывает в ReturnPadding.Right значение Temp
1188 Возвращает ReturnPadding
```

<a id="sym-1570118"></a>

## ComputePopupFitInRect

Source/Runtime/SlateCore/Public/Layout/LayoutUtils.h, строка 1203 · prototype

```
UE::Slate::FDeprecateVector2DResult ComputePopupFitInRect(const FSlateRect & InAnchor,const FSlateRect & PopupRect,const EOrientation & Orientation,const FSlateRect & RectToFit,bool bAllowFlip=true)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567078)

Комментарий исходника

```
Given information about a popup and the space available for displaying that popup, compute best placement for it.

@param InAnchor          Area relative to which popup is being created (e.g. the button part of a combo box)
@param PopupRect         Proposed placement of popup; position may require adjustment.
@param Orientation       Are we trying to show the popup above/below or left/right relative to the anchor?
@param RectToFit         The space available for showing this popup; we want to fit entirely within it without clipping.
@param bAllowFlip        Determines whether the popup can be flipped to the other side of the anchor when there
                         is no space on the screen for it to fit at its preferred position.

@return A best position within the RectToFit such that none of the popup clips outside of the RectToFit.
```

<a id="sym-1570119"></a>

## FMargin::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 18 · prototype

```
FMargin::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1570120"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 43 · function

```
FMargin::FMargin()
```

AST · строки 43–48

```
44 Инициализирует — : Left(0.0f) , Top(0.0f) , Right(0.0f) , Bottom(0.0f)
48 Пустое тело функции.
```

<a id="sym-1570121"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 51 · function

```
FMargin::FMargin(float UniformMargin)
```

AST · строки 51–56

```
52 Инициализирует — : Left(UniformMargin) , Top(UniformMargin) , Right(UniformMargin) , Bottom(UniformMargin)
56 Пустое тело функции.
```

<a id="sym-1570122"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 59 · function

```
FMargin::FMargin(float Horizontal,float Vertical)
```

AST · строки 59–64

```
60 Инициализирует — : Left(Horizontal) , Top(Vertical) , Right(Horizontal) , Bottom(Vertical)
64 Пустое тело функции.
```

<a id="sym-1570123"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 67 · function

```
FMargin::FMargin(const FVector2f InVector)
```

AST · строки 67–72

```
68 Инициализирует — : Left(InVector.X) , Top(InVector.Y) , Right(InVector.X) , Bottom(InVector.Y)
72 Пустое тело функции.
```

<a id="sym-1570124"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 75 · function

```
FMargin::FMargin(const FVector2d InVector)
```

AST · строки 75–80

```
76 Инициализирует — : Left(UE_REAL_TO_FLOAT(InVector.X)) , Top(UE_REAL_TO_FLOAT(InVector.Y)) , Right(UE_REAL_TO_FLOAT(InVector.X)) , Bottom(UE_REAL_TO_FLOAT(InVector.Y))
80 Пустое тело функции.
```

<a id="sym-1570125"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 83 · function

```
FMargin::FMargin(double InLeft,double InTop,double InRight,double InBottom)
```

AST · строки 83–88

```
84 Инициализирует — : Left((float)InLeft) , Top((float)InTop) , Right((float)InRight) , Bottom((float)InBottom)
88 Пустое тело функции.
```

<a id="sym-1570126"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 91 · function

```
FMargin::FMargin(const FVector4f InVector)
```

AST · строки 91–96

```
92 Инициализирует — : Left(InVector.X) , Top(InVector.Y) , Right(InVector.Z) , Bottom(InVector.W)
96 Пустое тело функции.
```

<a id="sym-1570127"></a>

## FMargin::FMargin

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 99 · function

```
FMargin::FMargin(const FVector4d InVector)
```

AST · строки 99–104

```
100 Инициализирует — : Left(UE_REAL_TO_FLOAT(InVector.X)) , Top(UE_REAL_TO_FLOAT(InVector.Y)) , Right(UE_REAL_TO_FLOAT(InVector.Z)) , Bottom(UE_REAL_TO_FLOAT(InVector.W))
104 Пустое тело функции.
```

<a id="sym-1570128"></a>

## FMargin::operator *

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 114 · function

```
FMargin FMargin::operator *(float Scale) const
```

Возвращает результат FMargin с аргументами Left * Scale, Top * Scale, Right * Scale, Bottom * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FMargin(Left * Scale, Top * Scale, Right * Scale, Bottom * Scale)
```

<a id="sym-1570129"></a>

## FMargin::operator *

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 125 · function

```
FMargin FMargin::operator *(const FMargin & InScale) const
```

Возвращает результат FMargin с аргументами Left * InScale.Left, Top * InScale.Top, Right * InScale.Right, Bottom * InScale.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FMargin(Left * InScale.Left, Top * InScale.Top, Right * InScale.Right, Bottom * InScale.Bottom)
```

<a id="sym-1570130"></a>

## FMargin::operator +

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 136 · function

```
FMargin FMargin::operator +(const FMargin & InDelta) const
```

Возвращает результат FMargin с аргументами Left + InDelta.Left, Top + InDelta.Top, Right + InDelta.Right, Bottom + InDelta.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает FMargin(Left + InDelta.Left, Top + InDelta.Top, Right + InDelta.Right, Bottom + InDelta.Bottom)
```

<a id="sym-1570131"></a>

## FMargin::operator -

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 147 · function

```
FMargin FMargin::operator -(const FMargin & Other) const
```

Возвращает результат FMargin с аргументами Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FMargin(Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom)
```

<a id="sym-1570132"></a>

## FMargin::operator ==

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 158 · function

```
bool FMargin::operator ==(const FMargin & Other) const
```

AST · строки 158–161

```
160 Возвращает (Left == Other.Left) && (Right == Other.Right) && (Top == Other.Top) && (Bottom == Other.Bottom)
```

<a id="sym-1570133"></a>

## FMargin::operator !=

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 169 · function

```
bool FMargin::operator !=(const FMargin & Other) const
```

AST · строки 169–172

```
171 Возвращает Left != Other.Left || Right != Other.Right || Top != Other.Top || Bottom != Other.Bottom
```

<a id="sym-1570134"></a>

## FMargin::GetTopLeft

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 181 · function

```
UE::Slate::FDeprecateVector2DResult FMargin::GetTopLeft() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами Left, Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает UE::Slate::FDeprecateVector2DResult(Left, Top)
```

<a id="sym-1570135"></a>

## FMargin::GetTopLeft2f

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 185 · function

```
FVector2f FMargin::GetTopLeft2f() const
```

Возвращает результат FVector2f с аргументами Left, Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FVector2f(Left, Top)
```

<a id="sym-1570136"></a>

## FMargin::GetDesiredSize

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 195 · function

```
UE::Slate::FDeprecateVector2DResult FMargin::GetDesiredSize() const
```

AST · строки 195–198

```
197 Возвращает UE::Slate::FDeprecateVector2DResult(GetDesiredSize2f())
```

<a id="sym-1570137"></a>

## FMargin::GetDesiredSize2f

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 199 · function

```
FVector2f FMargin::GetDesiredSize2f() const
```

Возвращает результат FVector2f с аргументами Left + Right, Top + Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FVector2f(Left + Right, Top + Bottom)
```

<a id="sym-1570138"></a>

## FMargin::GetTotalSpaceAlong

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 210 · function

```
float FMargin::GetTotalSpaceAlong() const
```

AST · строки 210–213

```
212 Возвращает 0.0f
```

<a id="sym-1570139"></a>

## FMargin::GetTotalSpaceAlong

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 219 · function

```
float FMargin::GetTotalSpaceAlong() const
```

Границы Ctags · строки 219–219

```
219 Возвращает Left + Right
```

<a id="sym-1570140"></a>

## FMargin::GetTotalSpaceAlong

Source/Runtime/SlateCore/Public/Layout/Margin.h, строка 222 · function

```
float FMargin::GetTotalSpaceAlong() const
```

Границы Ctags · строки 222–222

```
222 Возвращает Top + Bottom
```

<a id="sym-1570141"></a>

## FPaintGeometry::GetLocalSize

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 44 · function

```
UE::Slate::FDeprecateVector2DResult FPaintGeometry::GetLocalSize() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами LocalSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает UE::Slate::FDeprecateVector2DResult(LocalSize)
```

<a id="sym-1570142"></a>

## FPaintGeometry::GetAccumulatedRenderTransform

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 47 · function

```
const FSlateRenderTransform & FPaintGeometry::GetAccumulatedRenderTransform() const
```

Границы Ctags · строки 47–47

```
47 Возвращает AccumulatedRenderTransform
```

<a id="sym-1570143"></a>

## FPaintGeometry::CommitTransformsIfUsingLegacyConstructor

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 54 · function

```
void FPaintGeometry::CommitTransformsIfUsingLegacyConstructor() const
```

AST · строки 54–61

```
56 Если (!bUsingLegacyConstructor)
56   Завершает вызов без значения
58 Записывает в AccumulatedRenderTransform значение FSlateRenderTransform(DrawScale, DrawPosition)
59 Объявляет — FSlateLayoutTransform AccumulatedLayoutTransform = FSlateLayoutTransform(DrawScale, DrawPosition);
60 Записывает в LocalSize значение TransformVector(Inverse(AccumulatedLayoutTransform), DrawSize)
```

<a id="sym-1570144"></a>

## FPaintGeometry::HasRenderTransform

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 63 · function

```
bool FPaintGeometry::HasRenderTransform() const
```

AST · строки 63–63

```
63 Возвращает bHasRenderTransform
```

<a id="sym-1570145"></a>

## FPaintGeometry::FPaintGeometry

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 83 · function

```
FPaintGeometry::FPaintGeometry()
```

AST · строки 83–91

```
84 Инициализирует — : DrawPosition(0.0f, 0.0f) , DrawScale(1.0f) , DrawSize(0.0f, 0.0f) , LocalSize(0.0f, 0.0f) , AccumulatedRenderTransform() , bUsingLegacyConstructor(true) , bHasRenderTransform(false)
91 Пустое тело функции.
```

<a id="sym-1570146"></a>

## FPaintGeometry::FPaintGeometry

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 100 · function

```
FPaintGeometry::FPaintGeometry(const FSlateLayoutTransform & InAccumulatedLayoutTransform,const FSlateRenderTransform & InAccumulatedRenderTransform,const UE::Slate::FDeprecateVector2DParameter & InLocalSize,bool bInHasRenderTransform)
```

AST · строки 100–109

```
101 Инициализирует — : DrawPosition(InAccumulatedLayoutTransform.GetTranslation()) , DrawScale(InAccumulatedLayoutTransform.GetScale()) , DrawSize(0.0f, 0.0f) , LocalSize(InLocalSize) , AccumulatedRenderTransform(InAccumulatedRenderTransform) , bUsingLegacyConstructor(false) , bHasRenderTransform(bInHasRenderTransform)
108 Пустое тело функции.
```

<a id="sym-1570147"></a>

## FPaintGeometry::FPaintGeometry

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 112 · function

```
FPaintGeometry::FPaintGeometry(UE::Slate::FDeprecateVector2DParameter InDrawPosition,UE::Slate::FDeprecateVector2DParameter InDrawSize,float InDrawScale)
```

AST · строки 112–121

```
113 Инициализирует — : DrawPosition(InDrawPosition) , DrawScale(InDrawScale) , DrawSize(InDrawSize) , LocalSize(0.0f, 0.0f) , AccumulatedRenderTransform() , bUsingLegacyConstructor(true) , bHasRenderTransform(false)
120 Пустое тело функции.
```

<a id="sym-1570148"></a>

## FPaintGeometry::AppendTransform

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 131 · function

```
void FPaintGeometry::AppendTransform(const FSlateLayoutTransform & LayoutTransform)
```

AST · строки 131–136

```
133 Записывает в AccumulatedRenderTransform значение ::Concatenate(AccumulatedRenderTransform, LayoutTransform)
134 Записывает в DrawPosition значение TransformPoint(LayoutTransform, DrawPosition)
135 Записывает в DrawScale значение ::Concatenate(LayoutTransform.GetScale(), DrawScale)
```

<a id="sym-1570149"></a>

## FPaintGeometry::SetRenderTransform

Source/Runtime/SlateCore/Public/Layout/PaintGeometry.h, строка 143 · function

```
void FPaintGeometry::SetRenderTransform(const FSlateRenderTransform & RenderTransform)
```

Выполняет присваивание AccumulatedRenderTransform из RenderTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в AccumulatedRenderTransform значение RenderTransform
```

<a id="sym-1570150"></a>

## FSlateRect::FSlateRect

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 34 · function

```
FSlateRect::FSlateRect(float InLeft=-1,float InTop=-1,float InRight=-1,float InBottom=-1)
```

AST · строки 34–39

```
35 Инициализирует — : Left(InLeft) , Top(InTop) , Right(InRight) , Bottom(InBottom)
39 Пустое тело функции.
```

<a id="sym-1570151"></a>

## FSlateRect::FSlateRect

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 41 · function

```
FSlateRect::FSlateRect(const UE::Slate::FDeprecateVector2DParameter & InStartPos,const UE::Slate::FDeprecateVector2DParameter & InEndPos)
```

AST · строки 41–46

```
42 Инициализирует — : Left(InStartPos.X) , Top(InStartPos.Y) , Right(InEndPos.X) , Bottom(InEndPos.Y)
46 Пустое тело функции.
```

<a id="sym-1570152"></a>

## FSlateRect::FromPointAndExtent

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 52 · function

```
FSlateRect FSlateRect::FromPointAndExtent(const UE::Slate::FDeprecateVector2DParameter & TopLeft,const UE::Slate::FDeprecateVector2DParameter & Size)
```

Возвращает результат FSlateRect с аргументами TopLeft, TopLeft + Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FSlateRect(TopLeft, TopLeft + Size)
```

<a id="sym-1570153"></a>

## FSlateRect::IsValid

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 62 · function

```
bool FSlateRect::IsValid() const
```

AST · строки 62–65

```
64 Возвращает !(Left == -1 && Right == -1 && Bottom == -1 && Top == -1) && Right >= Left && Bottom >= Top
```

<a id="sym-1570154"></a>

## FSlateRect::IsEmpty

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 70 · function

```
bool FSlateRect::IsEmpty() const
```

AST · строки 70–73

```
72 Возвращает GetArea() <= UE_SMALL_NUMBER
```

<a id="sym-1570155"></a>

## FSlateRect::GetSize

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 80 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetSize() const
```

AST · строки 80–83

```
82 Возвращает UE::Slate::FDeprecateVector2DResult(GetSize2f())
```

<a id="sym-1570156"></a>

## FSlateRect::GetSize2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 84 · function

```
FVector2f FSlateRect::GetSize2f() const
```

Возвращает результат FVector2f с аргументами Right - Left, Bottom - Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FVector2f(Right - Left, Bottom - Top)
```

<a id="sym-1570157"></a>

## FSlateRect::GetArea

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 92 · function

```
float FSlateRect::GetArea() const
```

AST · строки 92–95

```
94 Возвращает (Right - Left) * (Bottom - Top)
```

<a id="sym-1570158"></a>

## FSlateRect::GetCenter

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 102 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetCenter() const
```

AST · строки 102–105

```
104 Возвращает UE::Slate::FDeprecateVector2DResult(GetCenter2f())
```

<a id="sym-1570159"></a>

## FSlateRect::GetCenter2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 106 · function

```
FVector2f FSlateRect::GetCenter2f() const
```

AST · строки 106–109

```
108 Возвращает FVector2f(Left, Top) + GetSize2f() * 0.5f
```

<a id="sym-1570160"></a>

## FSlateRect::GetTopLeft

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 116 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetTopLeft() const
```

AST · строки 116–119

```
118 Возвращает UE::Slate::FDeprecateVector2DResult(GetTopLeft2f())
```

<a id="sym-1570161"></a>

## FSlateRect::GetTopLeft2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 120 · function

```
FVector2f FSlateRect::GetTopLeft2f() const
```

Возвращает результат FVector2f с аргументами Left, Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FVector2f(Left, Top)
```

<a id="sym-1570162"></a>

## FSlateRect::GetTopRight

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 130 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetTopRight() const
```

AST · строки 130–133

```
132 Возвращает UE::Slate::FDeprecateVector2DResult(GetTopRight2f())
```

<a id="sym-1570163"></a>

## FSlateRect::GetTopRight2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 134 · function

```
FVector2f FSlateRect::GetTopRight2f() const
```

Возвращает результат FVector2f с аргументами Right, Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FVector2f(Right, Top)
```

<a id="sym-1570164"></a>

## FSlateRect::GetBottomRight

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 144 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetBottomRight() const
```

AST · строки 144–147

```
146 Возвращает UE::Slate::FDeprecateVector2DResult(GetBottomRight2f())
```

<a id="sym-1570165"></a>

## FSlateRect::GetBottomRight2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 148 · function

```
FVector2f FSlateRect::GetBottomRight2f() const
```

Возвращает результат FVector2f с аргументами Right, Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FVector2f(Right, Bottom)
```

<a id="sym-1570166"></a>

## FSlateRect::GetBottomLeft

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 158 · function

```
UE::Slate::FDeprecateVector2DResult FSlateRect::GetBottomLeft() const
```

AST · строки 158–161

```
160 Возвращает UE::Slate::FDeprecateVector2DResult(GetBottomLeft2f())
```

<a id="sym-1570167"></a>

## FSlateRect::GetBottomLeft2f

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 162 · function

```
FVector2f FSlateRect::GetBottomLeft2f() const
```

Возвращает результат FVector2f с аргументами Left, Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FVector2f(Left, Bottom)
```

<a id="sym-1570168"></a>

## FSlateRect::InsetBy

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 174 · function

```
FSlateRect FSlateRect::InsetBy(const struct FMargin & InsetAmount) const
```

Возвращает результат FSlateRect с аргументами Left + InsetAmount.Left, Top + InsetAmount.Top, Right - InsetAmount.Right, Bottom - InsetAmount.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FSlateRect(Left + InsetAmount.Left, Top + InsetAmount.Top, Right - InsetAmount.Right, Bottom - InsetAmount.Bottom)
```

<a id="sym-1570169"></a>

## FSlateRect::ExtendBy

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 186 · function

```
FSlateRect FSlateRect::ExtendBy(const FMargin & ExtendAmount) const
```

Возвращает результат FSlateRect с аргументами Left - ExtendAmount.Left, Top - ExtendAmount.Top, Right + ExtendAmount.Right, Bottom + ExtendAmount.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FSlateRect(Left - ExtendAmount.Left, Top - ExtendAmount.Top, Right + ExtendAmount.Right, Bottom + ExtendAmount.Bottom)
```

<a id="sym-1570170"></a>

## FSlateRect::OffsetBy

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 198 · function

```
FSlateRect FSlateRect::OffsetBy(const UE::Slate::FDeprecateVector2DParameter & OffsetAmount) const
```

AST · строки 198–201

```
200 Возвращает FSlateRect(GetTopLeft2f() + OffsetAmount, GetBottomRight2f() + OffsetAmount)
```

<a id="sym-1570171"></a>

## FSlateRect::ScaleBy

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 210 · function

```
FSlateRect FSlateRect::ScaleBy(float ScaleBy) const
```

AST · строки 210–214

```
212 Объявляет — const FVector2f Delta = GetSize() * 0.5f * ScaleBy;
213 Возвращает ExtendBy(FMargin(Delta))
```

<a id="sym-1570172"></a>

## FSlateRect::Expand

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 223 · function

```
FSlateRect FSlateRect::Expand(const FSlateRect & Other) const
```

AST · строки 223–226

```
225 Возвращает FSlateRect( FMath::Min( Left, Other.Left ), FMath::Min( Top, Other.Top ), FMath::Max( Right, Other.Right ), FMath::Max( Bottom, Other.Bottom ) )
```

<a id="sym-1570173"></a>

## FSlateRect::Round

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 231 · function

```
FSlateRect FSlateRect::Round() const
```

AST · строки 231–238

```
233 Возвращает FSlateRect( FMath::RoundToFloat(Left), FMath::RoundToFloat(Top), FMath::RoundToFloat(Right), FMath::RoundToFloat(Bottom))
```

<a id="sym-1570174"></a>

## FSlateRect::IntersectionWith

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 247 · function

```
FSlateRect FSlateRect::IntersectionWith(const FSlateRect & Other) const
```

AST · строки 247–251

```
249 Объявляет — bool bOverlapping;
250 Возвращает IntersectionWith(Other, bOverlapping)
```

<a id="sym-1570175"></a>

## FSlateRect::IntersectionWith

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 261 · function

```
FSlateRect FSlateRect::IntersectionWith(const FSlateRect & Other,bool & OutOverlapping) const
```

AST · строки 261–275

```
263 Объявляет — FSlateRect Intersected( FMath::Max( this->Left, Other.Left ), FMath::Max(this->Top, Other.Top), FMath::Min( this->Right, Other.Right ), FMath::Min( this->Bottom, Other.Bottom ) );
264 Если ( (Intersected.Bottom < Intersected.Top) || (Intersected.Right < Intersected.Left) )
266   Записывает в OutOverlapping значение false
268   Возвращает FSlateRect(0,0,0,0)
270 Иначе
272   Записывает в OutOverlapping значение true
273   Возвращает Intersected
```

<a id="sym-1570176"></a>

## FSlateRect::ContainsPoint

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 283 · function

```
bool FSlateRect::ContainsPoint(const UE::Slate::FDeprecateVector2DParameter & Point) const
```

AST · строки 283–286

```
285 Возвращает Point.X >= Left && Point.X <= Right && Point.Y >= Top && Point.Y <= Bottom
```

<a id="sym-1570177"></a>

## FSlateRect::ContainsRect

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 294 · function

```
bool FSlateRect::ContainsRect(const FSlateRect & Other) const
```

AST · строки 294–297

```
296 Возвращает Other.Left >= Left && Other.Top >= Top && Other.Right <= Right && Other.Bottom <= Bottom
```

<a id="sym-1570178"></a>

## FSlateRect::operator ==

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 299 · function

```
bool FSlateRect::operator ==(const FSlateRect & Other) const
```

AST · строки 299–306

```
301 Возвращает Left == Other.Left && Top == Other.Top && Right == Other.Right && Bottom == Other.Bottom
```

<a id="sym-1570179"></a>

## FSlateRect::operator !=

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 308 · function

```
bool FSlateRect::operator !=(const FSlateRect & Other) const
```

AST · строки 308–311

```
310 Возвращает Left != Other.Left || Top != Other.Top || Right != Other.Right || Bottom != Other.Bottom
```

<a id="sym-1570180"></a>

## operator +

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 313 · function

```
FSlateRect operator +(const FSlateRect & A,const FSlateRect & B)
```

Возвращает результат FSlateRect с аргументами  A.Left + B.Left, A.Top + B.Top, A.Right + B.Right, A.Bottom + B.Bottom . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает FSlateRect( A.Left + B.Left, A.Top + B.Top, A.Right + B.Right, A.Bottom + B.Bottom )
```

<a id="sym-1570181"></a>

## operator -

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 318 · function

```
FSlateRect operator -(const FSlateRect & A,const FSlateRect & B)
```

Возвращает результат FSlateRect с аргументами  A.Left - B.Left, A.Top - B.Top, A.Right - B.Right, A.Bottom - B.Bottom . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает FSlateRect( A.Left - B.Left, A.Top - B.Top, A.Right - B.Right, A.Bottom - B.Bottom )
```

<a id="sym-1570182"></a>

## operator *

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 323 · function

```
FSlateRect operator *(float Scalar,const FSlateRect & Rect)
```

Возвращает результат FSlateRect с аргументами  Rect.Left * Scalar, Rect.Top * Scalar, Rect.Right * Scalar, Rect.Bottom * Scalar . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает FSlateRect( Rect.Left * Scalar, Rect.Top * Scalar, Rect.Right * Scalar, Rect.Bottom * Scalar )
```

<a id="sym-1570183"></a>

## FSlateRect::DoRectanglesIntersect

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 329 · function

```
bool FSlateRect::DoRectanglesIntersect(const FSlateRect & A,const FSlateRect & B)
```

AST · строки 329–346

```
341 Объявляет — const bool bDoNotOverlap = B.Right < A.Left || A.Right < B.Left || B.Bottom < A.Top || A.Bottom < B.Top;
345 Возвращает ! bDoNotOverlap
```

<a id="sym-1570184"></a>

## FSlateRect::IsRectangleContained

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 349 · function

```
bool FSlateRect::IsRectangleContained(const FSlateRect & A,const FSlateRect & B)
```

AST · строки 349–352

```
351 Возвращает (A.Left <= B.Left) && (A.Right >= B.Right) && (A.Top <= B.Top) && (A.Bottom >= B.Bottom)
```

<a id="sym-1570185"></a>

## FSlateRect::ToString

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 359 · prototype

```
FString FSlateRect::ToString() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567079)

Комментарий исходника

```
Returns a string of containing the coordinates of the rect

@return	A string of the rect coordinates
```

<a id="sym-1570186"></a>

## FSlateRect::InitFromString

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 368 · prototype

```
bool FSlateRect::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567080)

Комментарий исходника

```
Returns a string of containing the coordinates of the rect

@param InSourceString A string containing the values to initialize this rect in format Left=Value Top=Value...

@return	True if initialized successfully
```

<a id="sym-1570187"></a>

## GetTypeHash

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 371 · function

```
uint32 GetTypeHash(const FSlateRect & Key)
```

AST · строки 371–379

```
373 Объявляет — uint32 Hash = 0;
374 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Left))
375 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Right))
376 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Top))
377 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Bottom))
378 Возвращает Hash
```

<a id="sym-1570188"></a>

## TransformRect

Source/Runtime/SlateCore/Public/Layout/SlateRect.h, строка 389 · function

```
FSlateRect TransformRect(const TransformType & Transform,const FSlateRect & Rect)
```

AST · строки 389–403

```
391 Объявляет — FVector2f TopLeftTransformed = TransformPoint(Transform, FVector2f(Rect.Left, Rect.Top));
392 Объявляет — FVector2f BottomRightTransformed = TransformPoint(Transform, FVector2f(Rect.Right, Rect.Bottom));
394 Если (TopLeftTransformed.X > BottomRightTransformed.X)
396   Вызывает Swap(TopLeftTransformed.X, BottomRightTransformed.X)
398 Если (TopLeftTransformed.Y > BottomRightTransformed.Y)
400   Вызывает Swap(TopLeftTransformed.Y, BottomRightTransformed.Y)
402 Возвращает FSlateRect(TopLeftTransformed, BottomRightTransformed)
```

<a id="sym-1570189"></a>

## FSlateRotatedRect::FSlateRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 23 · function

```
FSlateRotatedRect::FSlateRotatedRect()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1570190"></a>

## FSlateRotatedRect::FSlateRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 26 · function

```
FSlateRotatedRect::FSlateRotatedRect(const FSlateRect & AlignedRect)
```

AST · строки 26–31

```
27 Инициализирует — : TopLeft(AlignedRect.Left, AlignedRect.Top) , ExtentX(AlignedRect.Right - AlignedRect.Left, 0.0f) , ExtentY(0.0f, AlignedRect.Bottom - AlignedRect.Top)
30 Пустое тело функции.
```

<a id="sym-1570191"></a>

## FSlateRotatedRect::FSlateRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 34 · function

```
FSlateRotatedRect::FSlateRotatedRect(const UE::Slate::FDeprecateVector2DParameter & InTopLeft,const UE::Slate::FDeprecateVector2DParameter & InExtentX,const UE::Slate::FDeprecateVector2DParameter & InExtentY)
```

AST · строки 34–39

```
35 Инициализирует — : TopLeft(InTopLeft) , ExtentX(InExtentX) , ExtentY(InExtentY)
38 Пустое тело функции.
```

<a id="sym-1570192"></a>

## FSlateRotatedRect::operator ==

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 51 · function

```
bool FSlateRotatedRect::operator ==(const FSlateRotatedRect & Other) const
```

AST · строки 51–57

```
53 Возвращает TopLeft == Other.TopLeft && ExtentX == Other.ExtentX && ExtentY == Other.ExtentY
```

<a id="sym-1570193"></a>

## FSlateRotatedRect::ToBoundingRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 62 · prototype

```
FSlateRect FSlateRotatedRect::ToBoundingRect() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567081)

Комментарий исходника

```
Convert to a bounding, aligned rect.
```

<a id="sym-1570194"></a>

## FSlateRotatedRect::IsUnderLocation

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 65 · prototype

```
bool FSlateRotatedRect::IsUnderLocation(const UE::Slate::FDeprecateVector2DParameter Location) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567082)

Комментарий исходника

```
Point-in-rect test.
```

<a id="sym-1570195"></a>

## FSlateRotatedRect::MakeRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 67 · function

```
FSlateRotatedRect FSlateRotatedRect::MakeRotatedRect(const FSlateRect & ClipRectInLayoutWindowSpace,const FSlateLayoutTransform & InverseLayoutTransform,const FSlateRenderTransform & RenderTransform)
```

AST · строки 67–70

```
69 Возвращает MakeRotatedRect(ClipRectInLayoutWindowSpace, Concatenate(InverseLayoutTransform, RenderTransform))
```

<a id="sym-1570196"></a>

## FSlateRotatedRect::MakeRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 72 · prototype

```
FSlateRotatedRect FSlateRotatedRect::MakeRotatedRect(const FSlateRect & ClipRectInLayoutWindowSpace,const FTransform2f & LayoutToRenderTransform)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567083)

<a id="sym-1570197"></a>

## FSlateRotatedRect::MakeSnappedRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 74 · function

```
FSlateRotatedRect FSlateRotatedRect::MakeSnappedRotatedRect(const FSlateRect & ClipRectInLayoutWindowSpace,const FSlateLayoutTransform & InverseLayoutTransform,const FSlateRenderTransform & RenderTransform)
```

AST · строки 74–77

```
76 Возвращает MakeSnappedRotatedRect(ClipRectInLayoutWindowSpace, Concatenate(InverseLayoutTransform, RenderTransform))
```

<a id="sym-1570198"></a>

## FSlateRotatedRect::MakeSnappedRotatedRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 82 · prototype

```
FSlateRotatedRect FSlateRotatedRect::MakeSnappedRotatedRect(const FSlateRect & ClipRectInLayoutWindowSpace,const FTransform2f & LayoutToRenderTransform)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567084)

Комментарий исходника

```
Used to construct a rotated rect from an aligned clip rect and a set of layout and render transforms from the geometry, snapped to pixel boundaries. Returns a float or float16 version of the rect based on the typedef.
```

<a id="sym-1570199"></a>

## TransformRect

Source/Runtime/SlateCore/Public/Layout/SlateRotatedRect.h, строка 89 · function

```
FSlateRotatedRect TransformRect(const TransformType & Transform,const FSlateRotatedRect & Rect)
```

AST · строки 89–97

```
91 Возвращает FSlateRotatedRect ( TransformPoint(Transform, Rect.TopLeft), TransformVector(Transform, Rect.ExtentX), TransformVector(Transform, Rect.ExtentY) )
```

<a id="sym-1570200"></a>

## EVisibility::EVisibility

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 38 · function

```
EVisibility::EVisibility()
```

AST · строки 38–40

```
39 Инициализирует — : Value(VIS_Visible)
40 Пустое тело функции.
```

<a id="sym-1570201"></a>

## EVisibility::operator ==

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 44 · function

```
bool EVisibility::operator ==(const EVisibility & Other) const
```

Результат определяет оператор == для левого операнда this->Value и правого операнда Other.Value.

AST · строки 44–47

```
46 Возвращает this->Value == Other.Value
```

<a id="sym-1570202"></a>

## EVisibility::operator !=

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 49 · function

```
bool EVisibility::operator !=(const EVisibility & Other) const
```

Результат определяет оператор != для левого операнда this->Value и правого операнда Other.Value.

AST · строки 49–52

```
51 Возвращает this->Value != Other.Value
```

<a id="sym-1570203"></a>

## EVisibility::AreChildrenHitTestVisible

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 56 · function

```
bool EVisibility::AreChildrenHitTestVisible() const
```

AST · строки 56–59

```
58 Возвращает 0 != (Value & VISPRIVATE_ChildrenHitTestVisible)
```

<a id="sym-1570204"></a>

## EVisibility::IsHitTestVisible

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 61 · function

```
bool EVisibility::IsHitTestVisible() const
```

AST · строки 61–64

```
63 Возвращает 0 != (Value & VISPRIVATE_SelfHitTestVisible)
```

<a id="sym-1570205"></a>

## EVisibility::IsVisible

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 66 · function

```
bool EVisibility::IsVisible() const
```

AST · строки 66–69

```
68 Возвращает 0 != (Value & VIS_Visible)
```

<a id="sym-1570206"></a>

## EVisibility::DoesVisibilityPassFilter

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 71 · function

```
bool EVisibility::DoesVisibilityPassFilter(const EVisibility InVisibility,const EVisibility InVisibilityFilter)
```

AST · строки 71–74

```
73 Возвращает 0 != (InVisibility.Value & InVisibilityFilter.Value)
```

<a id="sym-1570207"></a>

## EVisibility::ToString

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 76 · prototype

```
FString EVisibility::ToString() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567091)

<a id="sym-1570208"></a>

## EVisibility::EVisibility

Source/Runtime/SlateCore/Public/Layout/Visibility.h, строка 113 · function

```
EVisibility::EVisibility(Private InValue)
```

AST · строки 113–115

```
114 Инициализирует — : Value(InValue)
115 Пустое тело функции.
```

<a id="sym-1570209"></a>

## FWidgetMatcher::FWidgetMatcher

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 31 · function

```
FWidgetMatcher::FWidgetMatcher(const TSharedRef<const SWidget> InWidget)
```

AST · строки 31–33

```
32 Инициализирует — : WidgetToFind( InWidget )
33 Пустое тело функции.
```

<a id="sym-1570210"></a>

## FWidgetMatcher::IsMatch

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 35 · function

```
bool FWidgetMatcher::IsMatch(const TSharedRef<const SWidget> & InWidget) const
```

Результат определяет оператор == для левого операнда WidgetToFind и правого операнда InWidget.

AST · строки 35–38

```
37 Возвращает WidgetToFind == InWidget
```

<a id="sym-1570211"></a>

## FWidgetPath::FWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 53 · prototype

```
FWidgetPath::FWidgetPath()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567092)

<a id="sym-1570212"></a>

## FWidgetPath::FWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 55 · prototype

```
FWidgetPath::FWidgetPath(TSharedPtr<SWindow> InTopLevelWindow,const FArrangedChildren & InWidgetPath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567093)

<a id="sym-1570213"></a>

## FWidgetPath::FWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 57 · prototype

```
FWidgetPath::FWidgetPath(TArrayView<FWidgetAndPointer> InWidgetsAndPointers)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567094)

<a id="sym-1570214"></a>

## FWidgetPath::GetPathDownTo

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 64 · prototype

```
FWidgetPath FWidgetPath::GetPathDownTo(TSharedRef<const SWidget> MarkerWidget) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567095)

Комментарий исходника

```
@param MarkerWidget Copy the path up to and including this widget 

@return a copy of the widget path down to and including the MarkerWidget. If the MarkerWidget is not found in the path, return an invalid path.
```

<a id="sym-1570215"></a>

## FWidgetPath::GetVirtualPointerPosition

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 67 · function

```
TOptional<FVirtualPointerPosition> FWidgetPath::GetVirtualPointerPosition(int32 Index) const
```

Возвращает результат индексирования VirtualPointerPositions значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа VirtualPointerPositions.

AST · строки 67–70

```
69 Возвращает VirtualPointerPositions[Index]
```

<a id="sym-1570216"></a>

## FWidgetPath::ContainsWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 73 · prototype

```
bool FWidgetPath::ContainsWidget(const SWidget * WidgetToFind) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567096)

Комментарий исходника

```
@return true if the WidgetToFind is in this WidgetPath, false otherwise.
```

<a id="sym-1570217"></a>

## FWidgetPath::FindArrangedWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 75 · prototype

```
TOptional<FArrangedWidget> FWidgetPath::FindArrangedWidget(TSharedRef<const SWidget> WidgetToFind) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567097)

<a id="sym-1570218"></a>

## FWidgetPath::FindArrangedWidgetAndCursor

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 77 · prototype

```
TOptional<FWidgetAndPointer> FWidgetPath::FindArrangedWidgetAndCursor(TSharedRef<const SWidget> WidgetToFind) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567098)

<a id="sym-1570219"></a>

## FWidgetPath::GetWindow

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 84 · prototype

```
TSharedRef<SWindow> FWidgetPath::GetWindow() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567100)

Комментарий исходника

```
Get the first (top-most) widget in this path, which is always a window; assumes path is valid.

@return Window at the top of this path.
```

<a id="sym-1570220"></a>

## FWidgetPath::GetDeepestWindow

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 91 · prototype

```
TSharedRef<SWindow> FWidgetPath::GetDeepestWindow() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567101)

Комментарий исходника

```
Get the deepest (bottom-most) window in this path; assumes path is valid.

@return Window at the bottom of this path.
```

<a id="sym-1570221"></a>

## FWidgetPath::IsValid

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 94 · prototype

```
bool FWidgetPath::IsValid() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567103)

Комментарий исходника

```
A valid path has at least one widget in it
```

<a id="sym-1570222"></a>

## FWidgetPath::ToString

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 99 · prototype

```
FString FWidgetPath::ToString() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567104)

Комментарий исходника

```
Builds a string representation of the widget path.
```

<a id="sym-1570223"></a>

## FWidgetPath::ExtendPathTo

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 112 · function

```
bool FWidgetPath::ExtendPathTo(const MatcherType & Matcher,EVisibility VisibilityFilter=EVisibility::Visible,EWidgetPathSearchPurpose SearchPurpose=EWidgetPathSearchPurpose::Standard)
```

AST · строки 112–124

```
114 Объявляет — const FArrangedWidget& LastWidget = Widgets.Last();
116 Объявляет — FArrangedChildren Extension = GeneratePathToWidget(Matcher, LastWidget, EUINavigation::Next, VisibilityFilter, SearchPurpose);
118 Цикл — for( int32 WidgetIndex=0; WidgetIndex < Extension.Num(); ++WidgetIndex )
120   Вызывает this->Widgets.AddWidget( Extension[WidgetIndex] )
123 Возвращает Extension.Num() > 0
```

<a id="sym-1570224"></a>

## FWidgetPath::GeneratePathToWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 137 · function

```
FArrangedChildren FWidgetPath::GeneratePathToWidget(const MatcherType & Matcher,const FArrangedWidget & FromWidget,EUINavigation NavigationType=EUINavigation::Next,EVisibility VisibilityFilter=EVisibility::Visible,EWidgetPathSearchPurpose SearchPurpose=EWidgetPathSearchPurpose::Standard)
```

AST · строки 137–155

```
139 Объявляет — FArrangedChildren PathResult(VisibilityFilter);
141 Если (NavigationType == EUINavigation::Next)
143   Вызывает SearchForWidgetRecursively( Matcher, FromWidget, PathResult, VisibilityFilter, SearchPurpose)
145 Иначе
147   Вызывает SearchForWidgetRecursively_Reverse( Matcher, FromWidget, PathResult, VisibilityFilter, SearchPurpose)
152 Вызывает PathResult.Reverse()
154 Возвращает PathResult
```

<a id="sym-1570225"></a>

## FWidgetPath::MoveFocus

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 167 · prototype

```
bool FWidgetPath::MoveFocus(int32 PathLevel,EUINavigation NavigationType,bool bSearchFromPathWidget=true)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567106)

Комментарий исходника

```
Move focus either forward on backward in the path level specified by PathLevel.
That is, this movement of focus will modify the subtree under Widgets(PathLevel).

@param PathLevel					The level in this WidgetPath whose focus to move.
@param MoveDirectin				Move focus forward or backward?
@param bSearchFromPathWidget		if set false the search for the next will simply start at the beginning or end of the list of children dependant on the direction

@return true if the focus moved successfully, false if we were unable to move focus
```

<a id="sym-1570226"></a>

## FWidgetPath::GetLastWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 170 · function

```
TSharedRef<SWidget> FWidgetPath::GetLastWidget() const
```

AST · строки 170–174

```
172 Вызывает check(IsValid())
173 Возвращает Widgets[Widgets.Num() - 1].Widget
```

<a id="sym-1570227"></a>

## FWidgetPath::SearchForWidgetRecursively

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 202 · prototype

```
bool FWidgetPath::SearchForWidgetRecursively(const MatchRuleType & MatchRule,const FArrangedWidget & InCandidate,FArrangedChildren & OutReversedPath,EVisibility VisibilityFilter=EVisibility::Visible,EWidgetPathSearchPurpose SearchPurpose=EWidgetPathSearchPurpose::Standard)
```

[Разбор связанной реализации](symbols-1571.md#sym-1570238)

Комментарий исходника

```
Utility function to search recursively through a widget hierarchy for a specific widget

@param  Matcher          Some struct that has a "bool IsMatch( const TSharedRef<const SWidget>& InWidget ) const" method
@param  InCandidate      The current widget-geometry pair we're testing
@param  OutReversedPath  The resulting path in reversed order (canonical order is Windows @ index 0, Leafmost widget is last.)
@param  VisibilityFilter	Widgets must have this type of visibility to be included the path
@param  SearchPurpose	The purpose for searching for the widget in the path

@return  true if the child widget was found; false otherwise
```

<a id="sym-1570228"></a>

## FWidgetPath::SearchForWidgetRecursively_Reverse

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 206 · prototype

```
bool FWidgetPath::SearchForWidgetRecursively_Reverse(const MatchRuleType & MatchRule,const FArrangedWidget & InCandidate,FArrangedChildren & OutReversedPath,EVisibility VisibilityFilter=EVisibility::Visible,EWidgetPathSearchPurpose SearchPurpose=EWidgetPathSearchPurpose::Standard)
```

[Разбор связанной реализации](symbols-1571.md#sym-1570239)

Комментарий исходника

```
Identical to SearchForWidgetRecursively, but iterates in reverse order
```

<a id="sym-1570229"></a>

## FWeakWidgetPath::FWeakWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 216 · prototype

```
FWeakWidgetPath::FWeakWidgetPath(const FWidgetPath & InWidgetPath=FWidgetPath ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567108)

Комментарий исходника

```
Construct a weak widget path from a widget path. Defaults to an invalid path.
```

<a id="sym-1570230"></a>

## FWeakWidgetPath::ToWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 233 · prototype

```
FWidgetPath FWeakWidgetPath::ToWidgetPath(EInterruptedPathHandling::Type InterruptedPathHandling=EInterruptedPathHandling::Truncate,const FPointerEvent * PointerEvent=nullptr,const EVisibility VisibilityFilter=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567109)

Комментарий исходника

```
Make a non-weak WidgetPath out of this WeakWidgetPath. Do this by computing all the relevant geometries and converting the weak pointers to TSharedPtr.

@param InterruptedPathHandling  Should interrupted paths result in a truncated path or an invalid path
```

<a id="sym-1570231"></a>

## FWeakWidgetPath::ToWidgetPathRef

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 240 · prototype

```
TSharedRef<FWidgetPath> FWeakWidgetPath::ToWidgetPathRef(EInterruptedPathHandling::Type InterruptedPathHandling=EInterruptedPathHandling::Truncate,const FPointerEvent * PointerEvent=nullptr,const EVisibility VisibilityFilter=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567110)

Комментарий исходника

```
Make a non-weak WidgetPath out of this WeakWidgetPath. Do this by computing all the relevant geometries and converting the weak pointers to TSharedPtr.

@param InterruptedPathHandling  Should interrupted paths result in a truncated path or an invalid path
```

<a id="sym-1570232"></a>

## FWeakWidgetPath::ContainsWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 252 · prototype

```
bool FWeakWidgetPath::ContainsWidget(const SWidget * WidgetToFind) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567112)

Комментарий исходника

```
@return true if the WidgetToFind is in this WidgetPath, false otherwise.
```

<a id="sym-1570233"></a>

## FWeakWidgetPath::ToWidgetPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 261 · prototype

```
EPathResolutionResult::Result FWeakWidgetPath::ToWidgetPath(FWidgetPath & WidgetPath,EInterruptedPathHandling::Type InterruptedPathHandling=EInterruptedPathHandling::Truncate,const FPointerEvent * PointerEvent=nullptr,const EVisibility VisibilityFilter=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567111)

Комментарий исходника

```
Make a non-weak WidgetPath out of this WeakWidgetPath. Do this by computing all the relevant geometries and converting the weak pointers to TSharedPtr.

@param WidgetPath				The non-weak path is returned via this.
@param InterruptedPathHandling	Should interrupted paths result in a truncated path or an invalid path.
@return Whether the path is truncated or live - a live path refers to a widget that is currently active and visible, a widget with a truncated path is not.
```

<a id="sym-1570234"></a>

## FWeakWidgetPath::ToNextFocusedPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 268 · prototype

```
FWidgetPath FWeakWidgetPath::ToNextFocusedPath(EUINavigation NavigationType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567113)

Комментарий исходника

```
@param NavigationType      Direction in which to move the focus (only for use with EUINavigation::Next and EUINavigation::Previous).

@return The widget path to the resulting widget
```

<a id="sym-1570235"></a>

## FWeakWidgetPath::ToNextFocusedPath

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 277 · prototype

```
FWidgetPath FWeakWidgetPath::ToNextFocusedPath(EUINavigation NavigationType,const FNavigationReply & NavigationReply,const FArrangedWidget & RuleWidget) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567114)

Комментарий исходника

```
@param NavigationType      Direction in which to move the focus (only for use with EUINavigation::Next and EUINavigation::Previous).
@param NavigationReply	  The NavigationReply that the RuleWidget provided during the bubbled navigation event
@param RuleWidget		  The ArrangedWidget or the widget that provided the NavigationReply 

@return The widget path to the resulting widget
```

<a id="sym-1570236"></a>

## FWeakWidgetPath::GetLastWidget

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 280 · function

```
TWeakPtr<SWidget> FWeakWidgetPath::GetLastWidget() const
```

AST · строки 280–284

```
282 Вызывает check( IsValid() )
283 Возвращает Widgets[Widgets.Num()-1]
```

<a id="sym-1570237"></a>

## FWeakWidgetPath::IsValid

Source/Runtime/SlateCore/Public/Layout/WidgetPath.h, строка 287 · function

```
bool FWeakWidgetPath::IsValid() const
```

AST · строки 287–287

```
287 Возвращает Widgets.Num() > 0
```

<a id="sym-1570238"></a>

## FWidgetPath::SearchForWidgetRecursively

Source/Runtime/SlateCore/Public/Layout/WidgetPath.inl, строка 23 · function

```
bool FWidgetPath::SearchForWidgetRecursively(const MatchRuleType & MatchRule,const FArrangedWidget & InCandidate,FArrangedChildren & OutReversedPath,EVisibility VisibilityFilter,EWidgetPathSearchPurpose SearchPurpose)
```

AST · строки 23–52

```
26 Если (SearchPurpose == EWidgetPathSearchPurpose::FocusHandling && VisibilityFilter == EVisibility::Visible && !InCandidate.Widget->IsEnabled())
28   Возвращает false
31 Объявляет — const bool bAllow3DWidgets = true;
32 Объявляет — const bool bUpdateVisibilityAttributes = SearchPurpose == EWidgetPathSearchPurpose::FocusHandling ? false : true;
33 Объявляет — FArrangedChildren ArrangedChildren(VisibilityFilter, bAllow3DWidgets);
34 Вызывает InCandidate.Widget->ArrangeChildren( InCandidate.Geometry, ArrangedChildren, bUpdateVisibilityAttributes )
36 Цикл — for( int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex )
38   Объявляет — const FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
39   Если ( MatchRule.IsMatch(SomeChild.Widget) )
41     Вызывает OutReversedPath.AddWidget( SomeChild )
42     Возвращает true
44   Иначе
44     Если ( SearchForWidgetRecursively( MatchRule, SomeChild, OutReversedPath, VisibilityFilter, SearchPurpose) )
46       Вызывает OutReversedPath.AddWidget( SomeChild )
47       Возвращает true
51 Возвращает false
```

<a id="sym-1570239"></a>

## FWidgetPath::SearchForWidgetRecursively_Reverse

Source/Runtime/SlateCore/Public/Layout/WidgetPath.inl, строка 56 · function

```
bool FWidgetPath::SearchForWidgetRecursively_Reverse(const MatchRuleType & MatchRule,const FArrangedWidget & InCandidate,FArrangedChildren & OutReversedPath,EVisibility VisibilityFilter,EWidgetPathSearchPurpose SearchPurpose)
```

AST · строки 56–85

```
59 Если (SearchPurpose == EWidgetPathSearchPurpose::FocusHandling && VisibilityFilter == EVisibility::Visible && !InCandidate.Widget->IsEnabled())
61   Возвращает false
64 Объявляет — const bool bAllow3DWidgets = true;
65 Объявляет — const bool bUpdateVisibilityAttributes = SearchPurpose == EWidgetPathSearchPurpose::FocusHandling ? false : true;
66 Объявляет — FArrangedChildren ArrangedChildren(VisibilityFilter, bAllow3DWidgets);
67 Вызывает InCandidate.Widget->ArrangeChildren( InCandidate.Geometry, ArrangedChildren, bUpdateVisibilityAttributes )
69 Цикл — for( int32 ChildIndex = ArrangedChildren.Num()-1; ChildIndex >=0 ; --ChildIndex )
71   Объявляет — const FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
72   Если ( MatchRule.IsMatch(SomeChild.Widget) )
74     Вызывает OutReversedPath.AddWidget( SomeChild )
75     Возвращает true
77   Иначе
77     Если ( SearchForWidgetRecursively_Reverse( MatchRule, SomeChild, OutReversedPath, VisibilityFilter, SearchPurpose) )
79       Вызывает OutReversedPath.AddWidget( SomeChild )
80       Возвращает true
84 Возвращает false
```

<a id="sym-1570240"></a>

## TWidgetSlotWithAttributeSupport::~TWidgetSlotWithAttributeSupport

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 38 · function

```
TWidgetSlotWithAttributeSupport::~TWidgetSlotWithAttributeSupport()
```

AST · строки 38–44

```
40 Если (SWidget* WidgetPtr = Super::GetOwnerWidget())
42   Вызывает RemoveContainerWidget(*WidgetPtr)
```

<a id="sym-1570241"></a>

## TWidgetSlotWithAttributeSupport::Construct

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 46 · function

```
void TWidgetSlotWithAttributeSupport::Construct(const FChildren & SlotOwner,typename Super::FSlotArguments && InArgs)
```

AST · строки 46–51

```
48 Вызывает checkf(SlotOwner.SupportSlotWithSlateAttribute(), TEXT("The FChildren '%s' does not support SlateSlotAttribute but use a Slot type that does."), *SlotOwner.GetName().ToString())
49 Вызывает checkf(SlotOwner.GetName().IsValid(), TEXT("The FChildren '%s' does not have a valid name."), *SlotOwner.GetName().ToString())
50 Вызывает Super::Construct(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1570242"></a>

## TWidgetSlotWithAttributeSupport::RegisterAttributes

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 53 · function

```
void TWidgetSlotWithAttributeSupport::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1570243"></a>

## TWidgetSlotWithAttributeSupport::RequestSortAttribute

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 57 · function

```
void TWidgetSlotWithAttributeSupport::RequestSortAttribute()
```

AST · строки 57–65

```
59 Объявляет — SWidget* WidgetPtr = Super::GetOwnerWidget();
60 Вызывает ensureAlwaysMsgf(WidgetPtr, TEXT("FSlot needs to be constructed before we modify the FChildren."))
61 Если (WidgetPtr)
63   Вызывает UpdateContainerSortOrder(*WidgetPtr)
```

<a id="sym-1570244"></a>

## TWidgetSlotWithAttributeSupport::GetContainerWidget

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 69 · function

```
SWidget & TWidgetSlotWithAttributeSupport::GetContainerWidget() const
```

Границы Ctags · строки 69–74

```
71 Объявляет — SWidget* WidgetPtr = TSlotBase<SlotType>::GetOwnerWidget();
72 Вызывает checkf(WidgetPtr, TEXT("Slot Attributes has to be registered after the FSlot is constructed."))
73 Возвращает *WidgetPtr
```

<a id="sym-1570245"></a>

## TWidgetSlotWithAttributeSupport::GetContainerName

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 76 · function

```
FName TWidgetSlotWithAttributeSupport::GetContainerName() const
```

AST · строки 76–79

```
78 Возвращает FSlotBase::GetOwner()->GetName()
```

<a id="sym-1570246"></a>

## TWidgetSlotWithAttributeSupport::GetContainerSortOrder

Source/Runtime/SlateCore/Public/Layout/WidgetSlotWithAttributeSupport.h, строка 81 · function

```
uint32 TWidgetSlotWithAttributeSupport::GetContainerSortOrder() const
```

AST · строки 81–96

```
83 Вызывает check(FSlotBase::GetOwner())
84 Объявляет — const int32 NumSlot = FSlotBase::GetOwner()->NumSlot();
85 Цикл — for (int32 Index = 0; Index < NumSlot; ++Index)
87   Если (&FSlotBase::GetOwner()->GetSlotAt(Index) == this)
89     Возвращает Index
92 Операция — #pragma push_macro("UNDEF_MAX")
93 Операция — #undef max
94 Возвращает std::numeric_limits<uint32>::max()
95 Операция — #pragma pop_macro("UNDEF_MAX")
```

<a id="sym-1570247"></a>

## FRenderingBufferStatTracker::MemoryAllocated

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 63 · function

```
void FRenderingBufferStatTracker::MemoryAllocated(int32 SizeBytes)
```

Передаёт управление INC_DWORD_STAT_BY с аргументами STAT_SlateBufferPoolMemory, SizeBytes. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает INC_DWORD_STAT_BY(STAT_SlateBufferPoolMemory, SizeBytes)
```

<a id="sym-1570248"></a>

## FRenderingBufferStatTracker::MemoryFreed

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 68 · function

```
void FRenderingBufferStatTracker::MemoryFreed(int32 SizeBytes)
```

Передаёт управление DEC_DWORD_STAT_BY с аргументами STAT_SlateBufferPoolMemory, SizeBytes. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает DEC_DWORD_STAT_BY(STAT_SlateBufferPoolMemory, SizeBytes)
```

<a id="sym-1570249"></a>

## FDrawElementStatTracker::MemoryAllocated

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 76 · function

```
void FDrawElementStatTracker::MemoryAllocated(int32 SizeBytes)
```

Передаёт управление INC_DWORD_STAT_BY с аргументами STAT_SlateCachedDrawElementMemory, SizeBytes. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает INC_DWORD_STAT_BY(STAT_SlateCachedDrawElementMemory, SizeBytes)
```

<a id="sym-1570250"></a>

## FDrawElementStatTracker::MemoryFreed

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 81 · function

```
void FDrawElementStatTracker::MemoryFreed(int32 SizeBytes)
```

Передаёт управление DEC_DWORD_STAT_BY с аргументами STAT_SlateCachedDrawElementMemory, SizeBytes. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает DEC_DWORD_STAT_BY(STAT_SlateCachedDrawElementMemory, SizeBytes)
```

<a id="sym-1570251"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 98 · function

```
FSlateStatTrackingMemoryAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 98–102

```
99 Инициализирует — : AllocatedSize(0)
100 Пустое тело функции.
```

<a id="sym-1570252"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 109 · function

```
void FSlateStatTrackingMemoryAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 109–115

```
111 Вызывает Super::MoveToEmpty(Other)
113 Записывает в AllocatedSize значение Other.AllocatedSize
114 Записывает в Other.AllocatedSize значение 0
```

<a id="sym-1570253"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 118 · function

```
FSlateStatTrackingMemoryAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 118–124

```
120 Если (AllocatedSize)
122   Вызывает StatTracker::MemoryFreed(AllocatedSize)
```

<a id="sym-1570254"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 126 · function

```
void FSlateStatTrackingMemoryAllocator::ForAnyElementType::ResizeAllocation(int32 PreviousNumElements,int32 NumElements,int32 NumBytesPerElement)
```

AST · строки 126–134

```
128 Объявляет — const int32 NewSize = NumElements * NumBytesPerElement;
129 Вызывает StatTracker::MemoryAllocated(NewSize - AllocatedSize)
131 Записывает в AllocatedSize значение NewSize
133 Вызывает Super::ResizeAllocation(PreviousNumElements, NumElements, NumBytesPerElement)
```

<a id="sym-1570255"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 137 · prototype

```
FSlateStatTrackingMemoryAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570256"></a>

## FSlateStatTrackingMemoryAllocator::ForAnyElementType::operator =

Source/Runtime/SlateCore/Public/Rendering/DrawElementCoreTypes.h, строка 138 · prototype

```
ForAnyElementType & FSlateStatTrackingMemoryAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570257"></a>

## FSlateDataPayload::~FSlateDataPayload

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 23 · function

```
FSlateDataPayload::~FSlateDataPayload()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1570258"></a>

## FSlateDataPayload::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 24 · function

```
void FSlateDataPayload::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1570259"></a>

## FSlateBoxPayload::GetBrushMargin

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 36 · function

```
const FMargin & FSlateBoxPayload::GetBrushMargin() const
```

Границы Ctags · строки 36–36

```
36 Возвращает Margin
```

<a id="sym-1570260"></a>

## FSlateBoxPayload::GetBrushUVRegion

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 37 · function

```
const FBox2f & FSlateBoxPayload::GetBrushUVRegion() const
```

Границы Ctags · строки 37–37

```
37 Возвращает UVRegion
```

<a id="sym-1570261"></a>

## FSlateBoxPayload::GetBrushTiling

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 38 · function

```
ESlateBrushTileType::Type FSlateBoxPayload::GetBrushTiling() const
```

AST · строки 38–38

```
38 Возвращает Tiling
```

<a id="sym-1570262"></a>

## FSlateBoxPayload::GetBrushMirroring

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 39 · function

```
ESlateBrushMirrorType::Type FSlateBoxPayload::GetBrushMirroring() const
```

AST · строки 39–39

```
39 Возвращает Mirroring
```

<a id="sym-1570263"></a>

## FSlateBoxPayload::GetBrushDrawType

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 40 · function

```
ESlateBrushDrawType::Type FSlateBoxPayload::GetBrushDrawType() const
```

AST · строки 40–40

```
40 Возвращает DrawType
```

<a id="sym-1570264"></a>

## FSlateBoxPayload::GetResourceProxy

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 41 · function

```
const FSlateShaderResourceProxy * FSlateBoxPayload::GetResourceProxy() const
```

AST · строки 41–41

```
41 Возвращает ResourceProxy
```

<a id="sym-1570265"></a>

## FSlateBoxPayload::SetBrush

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 43 · function

```
void FSlateBoxPayload::SetBrush(const FSlateBrush * InBrush,UE::Slate::FDeprecateVector2DParameter LocalSize,float DrawScale)
```

AST · строки 43–63

```
45 Вызывает check(InBrush)
46 Вызывает ensureMsgf(InBrush->GetDrawType() != ESlateBrushDrawType::NoDrawType, TEXT("This should have been filtered out earlier in the Make... call."))
49 Записывает в Margin значение InBrush->GetMargin()
50 Записывает в UVRegion значение InBrush->GetUVRegion()
51 Записывает в Tiling значение InBrush->GetTiling()
52 Записывает в Mirroring значение InBrush->GetMirroring()
53 Записывает в DrawType значение InBrush->GetDrawType()
54 Объявляет — const FSlateResourceHandle& Handle = InBrush->GetRenderingResource(LocalSize, DrawScale);
55 Если (Handle.IsValid())
57   Записывает в ResourceProxy значение Handle.GetResourceProxy()
59 Иначе
61   Записывает в ResourceProxy значение nullptr
```

<a id="sym-1570266"></a>

## FSlateBoxPayload::~FSlateBoxPayload

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 65 · function

```
FORCENOINLINE FSlateBoxPayload::~FSlateBoxPayload()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1570267"></a>

## FSlateRoundedBoxPayload::SetRadius

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 76 · function

```
void FSlateRoundedBoxPayload::SetRadius(FVector4f InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в Radius значение InRadius
```

<a id="sym-1570268"></a>

## FSlateRoundedBoxPayload::GetRadius

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 77 · function

```
FVector4f FSlateRoundedBoxPayload::GetRadius() const
```

AST · строки 77–77

```
77 Возвращает Radius
```

<a id="sym-1570269"></a>

## FSlateRoundedBoxPayload::SetOutline

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 79 · function

```
void FSlateRoundedBoxPayload::SetOutline(const FLinearColor & InOutlineColor,float InOutlineWeight)
```

AST · строки 79–79

```
79 Записывает в OutlineColor значение InOutlineColor
79 Записывает в OutlineWeight значение InOutlineWeight
```

<a id="sym-1570270"></a>

## FSlateRoundedBoxPayload::GetOutlineColor

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 80 · function

```
FLinearColor FSlateRoundedBoxPayload::GetOutlineColor() const
```

AST · строки 80–80

```
80 Возвращает OutlineColor
```

<a id="sym-1570271"></a>

## FSlateRoundedBoxPayload::GetOutlineWeight

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 81 · function

```
float FSlateRoundedBoxPayload::GetOutlineWeight() const
```

AST · строки 81–81

```
81 Возвращает OutlineWeight
```

<a id="sym-1570272"></a>

## FSlateTextPayload::GetFontInfo

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 91 · function

```
const FSlateFontInfo & FSlateTextPayload::GetFontInfo() const
```

Границы Ctags · строки 91–91

```
91 Возвращает FontInfo
```

<a id="sym-1570273"></a>

## FSlateTextPayload::GetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 92 · function

```
const TCHAR * FSlateTextPayload::GetText() const
```

AST · строки 92–92

```
92 Возвращает *ImmutableText
```

<a id="sym-1570274"></a>

## FSlateTextPayload::GetTextLength

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 93 · function

```
int32 FSlateTextPayload::GetTextLength() const
```

Возвращает результат ImmutableText.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ImmutableText.Len()
```

<a id="sym-1570275"></a>

## FSlateTextPayload::SetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 95 · function

```
void FSlateTextPayload::SetText(const FString & InText,const FSlateFontInfo & InFontInfo,int32 InStartIndex,int32 InEndIndex)
```

AST · строки 95–105

```
97 Записывает в FontInfo значение InFontInfo
98 Объявляет — const int32 StartIndex = FMath::Min<int32>(InStartIndex, InText.Len());
99 Объявляет — const int32 EndIndex = FMath::Min<int32>(InEndIndex, InText.Len());
100 Объявляет — const int32 TextLength = (EndIndex > StartIndex) ? EndIndex - StartIndex : 0;
101 Если (TextLength > 0)
103   Записывает в ImmutableText значение InText.Mid(StartIndex, TextLength)
```

<a id="sym-1570276"></a>

## FSlateTextPayload::SetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 107 · function

```
void FSlateTextPayload::SetText(const FString & InText,const FSlateFontInfo & InFontInfo)
```

AST · строки 107–111

```
109 Записывает в FontInfo значение InFontInfo
110 Записывает в ImmutableText значение InText
```

<a id="sym-1570277"></a>

## FSlateTextPayload::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 114 · function

```
void FSlateTextPayload::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FontInfo.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает FontInfo.AddReferencedObjects(Collector)
```

<a id="sym-1570278"></a>

## FSlateShapedTextPayload::GetShapedGlyphSequence

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 129 · function

```
const FShapedGlyphSequencePtr & FSlateShapedTextPayload::GetShapedGlyphSequence() const
```

Границы Ctags · строки 129–129

```
129 Возвращает ShapedGlyphSequence
```

<a id="sym-1570279"></a>

## FSlateShapedTextPayload::GetOutlineTint

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 130 · function

```
FLinearColor FSlateShapedTextPayload::GetOutlineTint() const
```

AST · строки 130–130

```
130 Возвращает OutlineTint
```

<a id="sym-1570280"></a>

## FSlateShapedTextPayload::SetShapedText

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 132 · function

```
void FSlateShapedTextPayload::SetShapedText(FSlateWindowElementList & ElementList,const FShapedGlyphSequencePtr & InShapedGlyphSequence,const FLinearColor & InOutlineTint)
```

AST · строки 132–136

```
134 Записывает в ShapedGlyphSequence значение InShapedGlyphSequence
135 Записывает в OutlineTint значение InOutlineTint
```

<a id="sym-1570281"></a>

## FSlateShapedTextPayload::SetOverflowArgs

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 138 · function

```
void FSlateShapedTextPayload::SetOverflowArgs(const FTextOverflowArgs & InArgs)
```

AST · строки 138–142

```
140 Записывает в OverflowArgs значение InArgs
141 Вызывает check(InArgs.OverflowDirection == ETextOverflowDirection::NoOverflow || InArgs.OverflowTextPtr.IsValid())
```

<a id="sym-1570282"></a>

## FSlateShapedTextPayload::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 144 · function

```
void FSlateShapedTextPayload::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 144–155

```
146 Если (ShapedGlyphSequence.IsValid())
148   Вызывает const_cast<FShapedGlyphSequence*>(ShapedGlyphSequence.Get())->AddReferencedObjects(Collector)
151 Если (OverflowArgs.OverflowTextPtr.IsValid())
153   Вызывает const_cast<FShapedGlyphSequence*>(OverflowArgs.OverflowTextPtr.Get())->AddReferencedObjects(Collector)
```

<a id="sym-1570283"></a>

## FSlateGradientPayload::SetGradient

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 164 · function

```
void FSlateGradientPayload::SetGradient(TArray<FSlateGradientStop> InGradientStops,EOrientation InGradientType,FVector4f InCornerRadius)
```

AST · строки 164–169

```
166 Записывает в GradientStops значение MoveTemp(InGradientStops)
167 Записывает в GradientType значение InGradientType
168 Записывает в CornerRadius значение InCornerRadius
```

<a id="sym-1570284"></a>

## FSlateSplinePayload::SetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 190 · function

```
void FSlateSplinePayload::SetThickness(float InThickness)
```

Выполняет присваивание Thickness из InThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в Thickness значение InThickness
```

<a id="sym-1570285"></a>

## FSlateSplinePayload::GetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 191 · function

```
float FSlateSplinePayload::GetThickness() const
```

AST · строки 191–191

```
191 Возвращает Thickness
```

<a id="sym-1570286"></a>

## FSlateSplinePayload::SetCubicBezier

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 193 · function

```
void FSlateSplinePayload::SetCubicBezier(const UE::Slate::FDeprecateVector2DParameter InP0,const UE::Slate::FDeprecateVector2DParameter InP1,const UE::Slate::FDeprecateVector2DParameter InP2,const UE::Slate::FDeprecateVector2DParameter InP3,float InThickness,const FLinearColor InTint)
```

AST · строки 193–201

```
195 Записывает в Tint значение InTint
196 Записывает в P0 значение InP0
197 Записывает в P1 значение InP1
198 Записывает в P2 значение InP2
199 Записывает в P3 значение InP3
200 Записывает в Thickness значение InThickness
```

<a id="sym-1570287"></a>

## FSlateSplinePayload::SetHermiteSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 203 · function

```
void FSlateSplinePayload::SetHermiteSpline(const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness,const FLinearColor InTint)
```

AST · строки 203–211

```
205 Записывает в Tint значение InTint
206 Записывает в P0 значение InStart
207 Записывает в P1 значение InStart + InStartDir / 3.0f
208 Записывает в P2 значение InEnd - InEndDir / 3.0f
209 Записывает в P3 значение InEnd
210 Записывает в Thickness значение InThickness
```

<a id="sym-1570288"></a>

## FSlateSplinePayload::SetGradientHermiteSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 213 · function

```
void FSlateSplinePayload::SetGradientHermiteSpline(const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness,TArray<FSlateGradientStop> InGradientStops)
```

AST · строки 213–221

```
215 Записывает в P0 значение InStart
216 Записывает в P1 значение InStart + InStartDir / 3.0f
217 Записывает в P2 значение InEnd - InEndDir / 3.0f
218 Записывает в P3 значение InEnd
219 Записывает в Thickness значение InThickness
220 Записывает в GradientStops значение MoveTemp(InGradientStops)
```

<a id="sym-1570289"></a>

## FSlateLinePayload::IsAntialiased

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 233 · function

```
bool FSlateLinePayload::IsAntialiased() const
```

AST · строки 233–233

```
233 Возвращает bAntialias
```

<a id="sym-1570290"></a>

## FSlateLinePayload::GetPoints

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 234 · function

```
const TArray<FVector2f> & FSlateLinePayload::GetPoints() const
```

Границы Ctags · строки 234–234

```
234 Возвращает Points
```

<a id="sym-1570291"></a>

## FSlateLinePayload::GetPointColors

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 235 · function

```
const TArray<FLinearColor> & FSlateLinePayload::GetPointColors() const
```

Границы Ctags · строки 235–235

```
235 Возвращает PointColors
```

<a id="sym-1570292"></a>

## FSlateLinePayload::GetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 236 · function

```
float FSlateLinePayload::GetThickness() const
```

AST · строки 236–236

```
236 Возвращает Thickness
```

<a id="sym-1570293"></a>

## FSlateLinePayload::SetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 238 · function

```
void FSlateLinePayload::SetThickness(float InThickness)
```

Выполняет присваивание Thickness из InThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в Thickness значение InThickness
```

<a id="sym-1570294"></a>

## FSlateLinePayload::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 244 · function

```
void FSlateLinePayload::SetLines(const TArray<FVector2D> & InPoints,bool bInAntialias,const TArray<FLinearColor> * InPointColors=nullptr)
```

AST · строки 244–260

```
246 Объявляет — TArray<FVector2f> NewPoints;
247 Вызывает NewPoints.Reserve(InPoints.Num())
248 Перебор — for (FVector2D Vect : InPoints)
250   Вызывает NewPoints.Add(UE::Slate::CastToVector2f(Vect))
252 Если (InPointColors)
254   Вызывает SetLines(MoveTemp(NewPoints), bInAntialias, *InPointColors)
256 Иначе
258   Вызывает SetLines(MoveTemp(NewPoints), bInAntialias)
```

<a id="sym-1570295"></a>

## FSlateLinePayload::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 263 · function

```
void FSlateLinePayload::SetLines(TArray<FVector2f> InPoints,bool bInAntialias)
```

AST · строки 263–268

```
265 Записывает в bAntialias значение bInAntialias
266 Записывает в Points значение MoveTemp(InPoints)
267 Вызывает PointColors.Reset()
```

<a id="sym-1570296"></a>

## FSlateLinePayload::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 270 · function

```
void FSlateLinePayload::SetLines(TArray<FVector2f> InPoints,bool bInAntialias,TArray<FLinearColor> InPointColors)
```

AST · строки 270–275

```
272 Записывает в bAntialias значение bInAntialias
273 Записывает в Points значение MoveTemp(InPoints)
274 Записывает в PointColors значение MoveTemp(InPointColors)
```

<a id="sym-1570297"></a>

## FSlateViewportPayload::SetViewport

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 285 · function

```
void FSlateViewportPayload::SetViewport(const TSharedPtr<const ISlateViewport> & InViewport,const FLinearColor & InTint)
```

AST · строки 285–292

```
287 Записывает в Tint значение InTint
288 Записывает в RenderTargetResource значение InViewport->GetViewportRenderTargetTexture()
289 Записывает в bAllowViewportScaling значение InViewport->AllowScaling()
290 Записывает в bViewportTextureAlphaOnly значение InViewport->IsViewportTextureAlphaOnly()
291 Записывает в bRequiresVSync значение InViewport->RequiresVsync()
```

<a id="sym-1570298"></a>

## FSlateCustomDrawerPayload::SetCustomDrawer

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 300 · function

```
void FSlateCustomDrawerPayload::SetCustomDrawer(const TSharedPtr<ICustomSlateElement,ESPMode::ThreadSafe> & InCustomDrawer)
```

Выполняет присваивание CustomDrawer из InCustomDrawer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в CustomDrawer значение InCustomDrawer
```

<a id="sym-1570299"></a>

## FSlateLayerPayload::SetLayer

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 310 · function

```
void FSlateLayerPayload::SetLayer(FSlateDrawLayerHandle * InLayerHandle)
```

AST · строки 310–314

```
312 Записывает в LayerHandle значение InLayerHandle
313 Вызывает checkSlow(LayerHandle)
```

<a id="sym-1570300"></a>

## FSlateCachedBufferPayload::SetCachedBuffer

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 325 · function

```
void FSlateCachedBufferPayload::SetCachedBuffer(FSlateRenderDataHandle * InRenderDataHandle,const UE::Slate::FDeprecateVector2DParameter Offset)
```

AST · строки 325–331

```
327 Вызывает check(InRenderDataHandle)
329 Записывает в CachedRenderData значение InRenderDataHandle
330 Записывает в CachedRenderDataOffset значение Offset
```

<a id="sym-1570301"></a>

## FSlateCustomVertsPayload::SetCustomVerts

Source/Runtime/SlateCore/Public/Rendering/DrawElementPayloads.h, строка 346 · function

```
void FSlateCustomVertsPayload::SetCustomVerts(const FSlateShaderResourceProxy * InRenderProxy,TArray<FSlateVertex> InVerts,TArray<SlateIndex> InIndices,ISlateUpdatableInstanceBufferRenderProxy * InInstanceData,uint32 InInstanceOffset,uint32 InNumInstances)
```

AST · строки 346–356

```
348 Записывает в ResourceProxy значение InRenderProxy
350 Записывает в Vertices значение MoveTemp(InVerts)
351 Записывает в Indices значение MoveTemp(InIndices)
353 Записывает в InstanceData значение InInstanceData
354 Записывает в InstanceOffset значение InInstanceOffset
355 Записывает в NumInstances значение InNumInstances
```

<a id="sym-1570302"></a>

## FTextOverflowArgs::FTextOverflowArgs

Source/Runtime/SlateCore/Public/Rendering/DrawElementTextOverflowArgs.h, строка 20 · function

```
FTextOverflowArgs::FTextOverflowArgs(FShapedGlyphSequencePtr & InOverflowText,ETextOverflowDirection InOverflowDirection,ETextOverflowPolicy InOverflowPolicy)
```

AST · строки 20–26

```
21 Инициализирует — : OverflowTextPtr(InOverflowText) , OverflowDirection(InOverflowDirection) , OverflowPolicy(InOverflowPolicy) , bIsLastVisibleBlock(false) , bIsNextBlockClipped(false)
26 Пустое тело функции.
```

<a id="sym-1570303"></a>

## FTextOverflowArgs::FTextOverflowArgs

Source/Runtime/SlateCore/Public/Rendering/DrawElementTextOverflowArgs.h, строка 28 · function

```
FTextOverflowArgs::FTextOverflowArgs(FShapedGlyphSequencePtr & InOverflowText,ETextOverflowDirection InOverflowDirection)
```

AST · строки 28–34

```
29 Инициализирует — : OverflowTextPtr(InOverflowText) , OverflowDirection(InOverflowDirection) , OverflowPolicy(ETextOverflowPolicy::Clip) , bIsLastVisibleBlock(false) , bIsNextBlockClipped(false)
34 Пустое тело функции.
```

<a id="sym-1570304"></a>

## FTextOverflowArgs::FTextOverflowArgs

Source/Runtime/SlateCore/Public/Rendering/DrawElementTextOverflowArgs.h, строка 36 · function

```
FTextOverflowArgs::FTextOverflowArgs()
```

AST · строки 36–41

```
37 Инициализирует — : OverflowDirection(ETextOverflowDirection::NoOverflow) , OverflowPolicy(ETextOverflowPolicy::Clip) , bIsLastVisibleBlock(false) , bIsNextBlockClipped(false)
41 Пустое тело функции.
```

<a id="sym-1570305"></a>

## FSlateDrawElement::MakeDebugQuad

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 66 · prototype

```
void FSlateDrawElement::MakeDebugQuad(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,FLinearColor Tint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567127)

Комментарий исходника

```
Creates a solid quad for debug purposes

@param ElementList			The list in which to add elements
@param InLayer				The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param Tint					The color to tint the quad
```

<a id="sym-1570306"></a>

## FSlateDrawElement::MakeGeometryOutline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 79 · prototype

```
void FSlateDrawElement::MakeGeometryOutline(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,FLinearColor Tint=FLinearColor::White,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,bool bAntialias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567128)

Комментарий исходника

```
Creates an outline of the specific Paint Geometry

@param ElementList			The list in which to add elements
@param InLayer				The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param Tint					The color to tint the outline
@param InDrawEffects			Which effects to apply to the outline
@param bAntialias			Whether to anti-alias the outline
@param Thickness				How thick the outline should be
```

<a id="sym-1570307"></a>

## FSlateDrawElement::MakeBox

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 102 · prototype

```
void FSlateDrawElement::MakeBox(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FSlateBrush * InBrush,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567130)

Комментарий исходника

```
Creates a box element based on the following diagram.  Allows for this element to be resized while maintain the border of the image
If there are no margins the resulting box is simply a quad
    ___LeftMargin    ___RightMargin
   /                /
 +--+-------------+--+
 |  |c1           |c2| ___TopMargin
 +--o-------------o--+
 |  |             |  |
 |  |c3           |c4|
 +--o-------------o--+
 |  |             |  | ___BottomMargin
 +--+-------------+--+

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InBrush               Brush to apply to this element
@param InDrawEffects         Optional draw effects to apply
@param InTint                Color to tint the element
```

<a id="sym-1570308"></a>

## FSlateDrawElement::MakeRotatedBox

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 110 · prototype

```
void FSlateDrawElement::MakeRotatedBox(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FSlateBrush * InBrush,ESlateDrawEffect,float Angle,UE::Slate::FDeprecateOptionalVector2DParameter InRotationPoint=TOptional<FVector2f> (),ERotationSpace RotationSpace=RelativeToElement,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567131)

<a id="sym-1570309"></a>

## FSlateDrawElement::MakeText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 134 · prototype

```
void FSlateDrawElement::MakeText(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FString & InText,const int32 StartIndex,const int32 EndIndex,const FSlateFontInfo & InFontInfo,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567132)

Комментарий исходника

```
Creates a text element which displays a string of a rendered in a certain font on the screen

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InText                The string to draw
@param StartIndex            Inclusive index to start rendering from on the specified text
@param EndIndex				Exclusive index to stop rendering on the specified text
@param InFontInfo            The font to draw the string with
@param InDrawEffects         Optional draw effects to apply
@param InTint                Color to tint the element
```

<a id="sym-1570310"></a>

## FSlateDrawElement::MakeText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 136 · prototype

```
void FSlateDrawElement::MakeText(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FString & InText,const FSlateFontInfo & InFontInfo,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567133)

<a id="sym-1570311"></a>

## FSlateDrawElement::MakeText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 138 · function

```
void FSlateDrawElement::MakeText(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FText & InText,const FSlateFontInfo & InFontInfo,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

AST · строки 138–141

```
140 Вызывает MakeText(ElementList, InLayer, PaintGeometry, InText.ToString(), InFontInfo, InDrawEffects, InTint)
```

<a id="sym-1570312"></a>

## FSlateDrawElement::MakeShapedText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 153 · prototype

```
void FSlateDrawElement::MakeShapedText(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FShapedGlyphSequenceRef & InShapedGlyphSequence,ESlateDrawEffect InDrawEffects,const FLinearColor & BaseTint,const FLinearColor & OutlineTint,FTextOverflowArgs TextOverflowArgs=FTextOverflowArgs ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567135)

Комментарий исходника

```
Creates a text element which displays a series of shaped glyphs on the screen

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InShapedGlyphSequence The shaped glyph sequence to draw
@param InDrawEffects         Optional draw effects to apply
@param InTint                Color to tint the element
```

<a id="sym-1570313"></a>

## FSlateDrawElement::MakeRotatedShapedText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 167 · prototype

```
void FSlateDrawElement::MakeRotatedShapedText(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FShapedGlyphSequenceRef & InShapedGlyphSequence,ESlateDrawEffect InDrawEffects,const FLinearColor & BaseTint,const FLinearColor & OutlineTint,float Angle2D,const UE::Slate::FDeprecateOptionalVector2DParameter & InRotationPoint=TOptional<FVector2f> (),ERotationSpace RotationSpace=RelativeToElement,const FTextOverflowArgs & TextOverflowArgs=FTextOverflowArgs ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567136)

Комментарий исходника

```
Creates a text element which displays a series of shaped glyphs on the screen

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InShapedGlyphSequence The shaped glyph sequence to draw
@param InDrawEffects         Optional draw effects to apply
@param BaseTint              Color to tint the element
@param OutlineTint           Color to tint the outline
@param Angle2D               The rotation of the element in radians
```

<a id="sym-1570314"></a>

## FSlateDrawElement::MakeGradient

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 180 · prototype

```
void FSlateDrawElement::MakeGradient(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TArray<FSlateGradientStop> InGradientStops,EOrientation InGradientType,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,FVector4f CornerRadius=FVector4f (0.0f))
```

[Разбор связанной реализации](symbols-1568.md#sym-1567137)

Комментарий исходника

```
Creates a gradient element

@param ElementList			   The list in which to add elements
@param InLayer                  The layer to draw the element on
@param PaintGeometry            DrawSpace position and dimensions; see FPaintGeometry
@param InGradientStops          List of gradient stops which define the element
@param InGradientType           The type of gradient (I.E Horizontal, vertical)
@param InDrawEffects            Optional draw effects to apply
@param CornerRadius			   Rounds the corners of the box created by the gradient by the specified radius
```

<a id="sym-1570315"></a>

## FSlateDrawElement::MakeSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 195 · prototype

```
void FSlateDrawElement::MakeSpline(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness=0.0f,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567138)

Комментарий исходника

```
Creates a Hermite Spline element

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InStart               The start point of the spline (local space)
@param InStartDir            The direction of the spline from the start point
@param InEnd                 The end point of the spline (local space)
@param InEndDir              The direction of the spline to the end point
@param InDrawEffects         Optional draw effects to apply
@param InTint                Color to tint the element
```

<a id="sym-1570316"></a>

## FSlateDrawElement::MakeCubicBezierSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 210 · prototype

```
void FSlateDrawElement::MakeCubicBezierSpline(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const UE::Slate::FDeprecateVector2DParameter P0,const UE::Slate::FDeprecateVector2DParameter P1,const UE::Slate::FDeprecateVector2DParameter P2,const UE::Slate::FDeprecateVector2DParameter P3,float InThickness=0.0f,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567139)

Комментарий исходника

```
Creates a Bezier Spline element

@param ElementList			The list in which to add elements
@param InLayer               The layer to draw the element on
@param PaintGeometry         DrawSpace position and dimensions; see FPaintGeometry
@param InStart               The start point of the spline (local space)
@param InStartDir            The direction of the spline from the start point
@param InEnd                 The end point of the spline (local space)
@param InEndDir              The direction of the spline to the end point
@param InDrawEffects         Optional draw effects to apply
@param InTint                Color to tint the element
```

<a id="sym-1570317"></a>

## FSlateDrawElement::MakeDrawSpaceSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 213 · prototype

```
void FSlateDrawElement::MakeDrawSpaceSpline(FSlateWindowElementList & ElementList,uint32 InLayer,const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness=0.0f,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567140)

Комментарий исходника

```
Just like MakeSpline but in draw-space coordinates. This is useful for connecting already-transformed widgets together.
```

<a id="sym-1570318"></a>

## FSlateDrawElement::MakeLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 228 · prototype

```
void FSlateDrawElement::MakeLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const TArray<FVector2d> & Points,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567141)

<a id="sym-1570319"></a>

## FSlateDrawElement::MakeLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 230 · prototype

```
void FSlateDrawElement::MakeLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TArray<FVector2f> Points,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567142)

<a id="sym-1570320"></a>

## FSlateDrawElement::MakeDashedLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 246 · prototype

```
void FSlateDrawElement::MakeDashedLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TArray<FVector2f> && Points,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,float Thickness=1.0f,float DashLengthPx=10.0f,float DashScreenOffset=0.f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567143)

Комментарий исходника

```
Creates a dashed or dotted line defined by the provided points. Such lines are always renderd using the anti-aliased shader method.

@param ElementList              The list in which to add elements
@param InLayer                  The layer to draw the element on
@param PaintGeometry            DrawSpace position and dimensions; see FPaintGeometry
@param Points                   Points that make up the lines.  The points are joined together. I.E if Points has A,B,C there the line is A-B-C.  To draw non-joining line segments call MakeLines multiple times
@param InDrawEffects            Optional draw effects to apply
@param InTint                   Color to tint the element
@param Thickness                The thickness of the line
@param DashLengthPx             The screen-space length of each dash (and each gap - irregular spacings are not supported)
@param DashScreenOffset         A screen space offset that can be used to 'anchor' dashes to prevent them sliding when moving lines drawn in a virtual space.
```

<a id="sym-1570321"></a>

## FSlateDrawElement::MakeLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 262 · prototype

```
void FSlateDrawElement::MakeLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const TArray<FVector2d> & Points,const TArray<FLinearColor> & PointColors,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567144)

<a id="sym-1570322"></a>

## FSlateDrawElement::MakeLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 264 · prototype

```
void FSlateDrawElement::MakeLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TArray<FVector2f> Points,TArray<FLinearColor> PointColors,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567145)

<a id="sym-1570323"></a>

## FSlateDrawElement::MakeDashedLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 280 · prototype

```
void FSlateDrawElement::MakeDashedLines(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TArray<FVector2f> && Points,TArray<FLinearColor> && PointColors,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,float Thickness=1.0f,float DashLengthPx=10.0f,float DashScreenOffset=0.f)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567146)

Комментарий исходника

```
Creates a dashed or dotted line defined by the provided points. Such lines are always renderd using the anti-aliased shader method.

@param ElementList              The list in which to add elements
@param InLayer                  The layer to draw the element on
@param PaintGeometry            DrawSpace position and dimensions; see FPaintGeometry
@param Points                   Points that make up the lines.  The points are joined together. I.E if Points has A,B,C there the line is A-B-C.  To draw non-joining line segments call MakeLines multiple times
@param PointColors              Vertex Color for each defined points
@param InDrawEffects            Optional draw effects to apply
@param InTint                   Color to tint the element
@param Thickness                The thickness of the line
@param DashLengthPx             The screen-space length of each dash (and each gap - irregular spacings are not supported)
@param DashScreenOffset         A screen space offset that can be used to 'anchor' dashes to prevent them sliding when moving lines drawn in a virtual space.
```

<a id="sym-1570324"></a>

## FSlateDrawElement::MakeViewport

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 293 · prototype

```
void FSlateDrawElement::MakeViewport(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,TSharedPtr<const ISlateViewport> Viewport,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567147)

Комментарий исходника

```
Creates a viewport element which is useful for rendering custom data in a texture into Slate

@param ElementList		   The list in which to add elements
@param InLayer                  The layer to draw the element on
@param PaintGeometry            DrawSpace position and dimensions; see FPaintGeometry
@param Viewport                 Interface for drawing the viewport
@param InScale                  Draw scale to apply to the entire element
@param InDrawEffects            Optional draw effects to apply
@param InTint                   Color to tint the element
```

<a id="sym-1570325"></a>

## FSlateDrawElement::MakeCustom

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 303 · prototype

```
void FSlateDrawElement::MakeCustom(FSlateWindowElementList & ElementList,uint32 InLayer,TSharedPtr<ICustomSlateElement,ESPMode::ThreadSafe> CustomDrawer)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567148)

Комментарий исходника

```
Creates a custom element which can be used to manually draw into the Slate render target with graphics API calls rather than Slate elements

@param ElementList		   The list in which to add elements
@param InLayer                  The layer to draw the element on
@param PaintGeometry            DrawSpace position and dimensions; see FPaintGeometry
@param CustomDrawer		   Interface to a drawer which will be called when Slate renders this element
```

<a id="sym-1570326"></a>

## FSlateDrawElement::MakeCustomVerts

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 305 · prototype

```
void FSlateDrawElement::MakeCustomVerts(FSlateWindowElementList & ElementList,uint32 InLayer,const FSlateResourceHandle & InRenderResourceHandle,const TArray<FSlateVertex> & InVerts,const TArray<SlateIndex> & InIndexes,ISlateUpdatableInstanceBuffer * InInstanceData,uint32 InInstanceOffset,uint32 InNumInstances,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,ESlateBatchDrawFlag InBatchFlags=ESlateBatchDrawFlag::None)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567149)

<a id="sym-1570327"></a>

## FSlateDrawElement::MakePostProcessPass

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 308 · prototype

```
void FSlateDrawElement::MakePostProcessPass(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FVector4f & Params,int32 DownsampleAmount,const FVector4f CornerRadius=FVector4f (0.0f))
```

[Разбор связанной реализации](symbols-1568.md#sym-1567150)

<a id="sym-1570328"></a>

## FSlateDrawElement::MakePostProcessBlur

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 320 · prototype

```
void FSlateDrawElement::MakePostProcessBlur(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FVector4f & Params,int32 DownsampleAmount,const FVector4f CornerRadius=FVector4f (0.0f))
```

[Разбор связанной реализации](symbols-1568.md#sym-1567151)

Комментарий исходника

```
Creates an element that performs a blur pass

@param ElementList			The list in which to add elements
@param InLayer				The layer to draw the element on
@param PaintGeometry			DrawSpace position and dimensions; see FPaintGeometry
@param Params				Shader params for blur, should be tuple of KernelSize, Strength, Width, & Height
@param DownSampleAmount		Amount we can downsample for the blur based on kernel size / strength
@param CornerRadius			Amount pixels will be weighted in any direction
```

<a id="sym-1570329"></a>

## FSlateDrawElement::FSlateDrawElement

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 322 · prototype

```
FSlateDrawElement::FSlateDrawElement()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567152)

<a id="sym-1570330"></a>

## FSlateDrawElement::GetLayer

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 324 · function

```
int32 FSlateDrawElement::GetLayer() const
```

AST · строки 324–324

```
324 Возвращает LayerId
```

<a id="sym-1570331"></a>

## FSlateDrawElement::GetRenderTransform

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 326 · function

```
const FSlateRenderTransform & FSlateDrawElement::GetRenderTransform() const
```

Границы Ctags · строки 326–326

```
326 Возвращает RenderTransform
```

<a id="sym-1570332"></a>

## FSlateDrawElement::SetRenderTransform

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 327 · function

```
void FSlateDrawElement::SetRenderTransform(const FSlateRenderTransform & InRenderTransform)
```

Выполняет присваивание RenderTransform из InRenderTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–327

```
327 Записывает в RenderTransform значение InRenderTransform
```

<a id="sym-1570333"></a>

## FSlateDrawElement::GetPosition

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 329 · function

```
UE::Slate::FDeprecateVector2DResult FSlateDrawElement::GetPosition() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает UE::Slate::FDeprecateVector2DResult(Position)
```

<a id="sym-1570334"></a>

## FSlateDrawElement::SetPosition

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 334 · function

```
void FSlateDrawElement::SetPosition(UE::Slate::FDeprecateVector2DParameter InPosition)
```

Выполняет присваивание Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в Position значение InPosition
```

<a id="sym-1570335"></a>

## FSlateDrawElement::GetLocalSize

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 339 · function

```
UE::Slate::FDeprecateVector2DResult FSlateDrawElement::GetLocalSize() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами LocalSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает UE::Slate::FDeprecateVector2DResult(LocalSize)
```

<a id="sym-1570336"></a>

## FSlateDrawElement::GetScale

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 344 · function

```
float FSlateDrawElement::GetScale() const
```

AST · строки 344–344

```
344 Возвращает Scale
```

<a id="sym-1570337"></a>

## FSlateDrawElement::GetDrawEffects

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 345 · function

```
ESlateDrawEffect FSlateDrawElement::GetDrawEffects() const
```

AST · строки 345–345

```
345 Возвращает DrawEffects
```

<a id="sym-1570338"></a>

## FSlateDrawElement::GetBatchFlags

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 346 · function

```
ESlateBatchDrawFlag FSlateDrawElement::GetBatchFlags() const
```

AST · строки 346–346

```
346 Возвращает BatchFlags
```

<a id="sym-1570339"></a>

## FSlateDrawElement::SetBatchFlags

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 347 · function

```
void FSlateDrawElement::SetBatchFlags(ESlateBatchDrawFlag InFlags)
```

Выполняет присваивание BatchFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в BatchFlags значение InFlags
```

<a id="sym-1570340"></a>

## FSlateDrawElement::AddBatchFlags

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 348 · function

```
void FSlateDrawElement::AddBatchFlags(ESlateBatchDrawFlag InFlags)
```

AST · строки 348–348

```
348 Обновляет BatchFlags операцией |= с InFlags
```

<a id="sym-1570341"></a>

## FSlateDrawElement::IsPixelSnapped

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 349 · function

```
bool FSlateDrawElement::IsPixelSnapped() const
```

AST · строки 349–349

```
349 Возвращает !EnumHasAllFlags(DrawEffects, ESlateDrawEffect::NoPixelSnapping)
```

<a id="sym-1570342"></a>

## FSlateDrawElement::GetPrecachedClippingIndex

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 351 · function

```
int32 FSlateDrawElement::GetPrecachedClippingIndex() const
```

Возвращает результат ClipStateHandle.GetPrecachedClipIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает ClipStateHandle.GetPrecachedClipIndex()
```

<a id="sym-1570343"></a>

## FSlateDrawElement::SetPrecachedClippingIndex

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 352 · function

```
void FSlateDrawElement::SetPrecachedClippingIndex(int32 InClippingIndex)
```

Передаёт управление ClipStateHandle.SetPreCachedClipIndex с аргументами InClippingIndex. Сам вызов записан как отдельная инструкция.

AST · строки 352–352

```
352 Вызывает ClipStateHandle.SetPreCachedClipIndex(InClippingIndex)
```

<a id="sym-1570344"></a>

## FSlateDrawElement::SetCachedClippingState

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 354 · function

```
void FSlateDrawElement::SetCachedClippingState(const FSlateClippingState * CachedState)
```

Передаёт управление ClipStateHandle.SetCachedClipState с аргументами CachedState. Сам вызов записан как отдельная инструкция.

AST · строки 354–354

```
354 Вызывает ClipStateHandle.SetCachedClipState(CachedState)
```

<a id="sym-1570345"></a>

## FSlateDrawElement::GetClippingHandle

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 355 · function

```
const FClipStateHandle & FSlateDrawElement::GetClippingHandle() const
```

Границы Ctags · строки 355–355

```
355 Возвращает ClipStateHandle
```

<a id="sym-1570346"></a>

## FSlateDrawElement::GetSceneIndex

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 356 · function

```
const int8 FSlateDrawElement::GetSceneIndex() const
```

AST · строки 356–356

```
356 Возвращает SceneIndex
```

<a id="sym-1570347"></a>

## FSlateDrawElement::SetIsCached

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 358 · function

```
void FSlateDrawElement::SetIsCached(bool bInIsCached)
```

Выполняет присваивание bIsCached из bInIsCached. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–358

```
358 Записывает в bIsCached значение bInIsCached
```

<a id="sym-1570348"></a>

## FSlateDrawElement::IsCached

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 359 · function

```
bool FSlateDrawElement::IsCached() const
```

AST · строки 359–359

```
359 Возвращает bIsCached
```

<a id="sym-1570349"></a>

## FSlateDrawElement::GetInverseLayoutTransform

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 361 · function

```
FSlateLayoutTransform FSlateDrawElement::GetInverseLayoutTransform() const
```

AST · строки 361–364

```
363 Возвращает Inverse(FSlateLayoutTransform(Scale, Position))
```

<a id="sym-1570350"></a>

## FSlateDrawElement::ApplyPositionOffset

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 372 · prototype

```
void FSlateDrawElement::ApplyPositionOffset(UE::Slate::FDeprecateVector2DParameter InOffset)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567126)

Комментарий исходника

```
Update element cached position with an arbitrary offset

@param Element		   Element to update
@param InOffset         Absolute translation delta
```

<a id="sym-1570351"></a>

## FSlateDrawElement::Init

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 375 · prototype

```
void FSlateDrawElement::Init(FSlateWindowElementList & ElementList,EElementType InElementType,uint32 InLayer,const FPaintGeometry & PaintGeometry,ESlateDrawEffect InDrawEffects)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567125)

<a id="sym-1570352"></a>

## FSlateDrawElement::GetRotationPoint

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 377 · prototype

```
FVector2f FSlateDrawElement::GetRotationPoint(const FPaintGeometry & PaintGeometry,const TOptional<FVector2f> & UserRotationPoint,ERotationSpace RotationSpace)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567153)

<a id="sym-1570353"></a>

## FSlateDrawElement::MakeBoxInternal

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 378 · prototype

```
FSlateDrawElement & FSlateDrawElement::MakeBoxInternal(FSlateWindowElementList & ElementList,uint32 InLayer,const FPaintGeometry & PaintGeometry,const FSlateBrush * InBrush,ESlateDrawEffect InDrawEffects,const FLinearColor & InTint)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567129)

<a id="sym-1570354"></a>

## FSlateGradientStop::FSlateGradientStop

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 408 · function

```
FSlateGradientStop::FSlateGradientStop(const VectorType & InPosition,const FLinearColor InColor)
```

AST · строки 408–412

```
409 Инициализирует — : Position(UE::Slate::CastToVector2f(InPosition)) , Color(InColor)
411 Пустое тело функции.
```

<a id="sym-1570355"></a>

## FSlateTintableElement::SetTint

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 420 · function

```
void FSlateTintableElement::SetTint(const FLinearColor & InTint)
```

Выполняет присваивание Tint из InTint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–420

```
420 Записывает в Tint значение InTint
```

<a id="sym-1570356"></a>

## FSlateTintableElement::GetTint

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 421 · function

```
FLinearColor FSlateTintableElement::GetTint() const
```

AST · строки 421–421

```
421 Возвращает Tint
```

<a id="sym-1570357"></a>

## FSlateBoxElement::GetBrushMargin

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 433 · function

```
const FMargin & FSlateBoxElement::GetBrushMargin() const
```

Границы Ctags · строки 433–433

```
433 Возвращает Margin
```

<a id="sym-1570358"></a>

## FSlateBoxElement::GetBrushUVRegion

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 434 · function

```
const FBox2f & FSlateBoxElement::GetBrushUVRegion() const
```

Границы Ctags · строки 434–434

```
434 Возвращает UVRegion
```

<a id="sym-1570359"></a>

## FSlateBoxElement::GetBrushTiling

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 435 · function

```
ESlateBrushTileType::Type FSlateBoxElement::GetBrushTiling() const
```

AST · строки 435–435

```
435 Возвращает Tiling
```

<a id="sym-1570360"></a>

## FSlateBoxElement::GetBrushMirroring

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 436 · function

```
ESlateBrushMirrorType::Type FSlateBoxElement::GetBrushMirroring() const
```

AST · строки 436–436

```
436 Возвращает Mirroring
```

<a id="sym-1570361"></a>

## FSlateBoxElement::GetBrushDrawType

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 437 · function

```
ESlateBrushDrawType::Type FSlateBoxElement::GetBrushDrawType() const
```

AST · строки 437–437

```
437 Возвращает DrawType
```

<a id="sym-1570362"></a>

## FSlateBoxElement::GetResourceProxy

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 438 · function

```
const FSlateShaderResourceProxy * FSlateBoxElement::GetResourceProxy() const
```

AST · строки 438–438

```
438 Возвращает ResourceProxy
```

<a id="sym-1570363"></a>

## FSlateBoxElement::SetBrush

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 440 · function

```
void FSlateBoxElement::SetBrush(const FSlateBrush * InBrush,UE::Slate::FDeprecateVector2DParameter InLocalSize,float DrawScale)
```

AST · строки 440–460

```
442 Вызывает check(InBrush)
443 Вызывает ensureMsgf(InBrush->GetDrawType() != ESlateBrushDrawType::NoDrawType, TEXT("This should have been filtered out earlier in the Make... call."))
446 Записывает в Margin значение InBrush->GetMargin()
447 Записывает в UVRegion значение InBrush->GetUVRegion()
448 Записывает в Tiling значение InBrush->GetTiling()
449 Записывает в Mirroring значение InBrush->GetMirroring()
450 Записывает в DrawType значение InBrush->GetDrawType()
451 Объявляет — const FSlateResourceHandle& Handle = InBrush->GetRenderingResource(InLocalSize, DrawScale);
452 Если (Handle.IsValid())
454   Записывает в ResourceProxy значение Handle.GetResourceProxy()
456 Иначе
458   Записывает в ResourceProxy значение nullptr
```

<a id="sym-1570364"></a>

## FSlateRoundedBoxElement::SetRadius

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 469 · function

```
void FSlateRoundedBoxElement::SetRadius(FVector4f InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–469

```
469 Записывает в Radius значение InRadius
```

<a id="sym-1570365"></a>

## FSlateRoundedBoxElement::GetRadius

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 470 · function

```
FVector4f FSlateRoundedBoxElement::GetRadius() const
```

AST · строки 470–470

```
470 Возвращает Radius
```

<a id="sym-1570366"></a>

## FSlateRoundedBoxElement::SetOutline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 472 · function

```
void FSlateRoundedBoxElement::SetOutline(const FLinearColor & InOutlineColor,float InOutlineWeight)
```

AST · строки 472–472

```
472 Записывает в OutlineColor значение InOutlineColor
472 Записывает в OutlineWeight значение InOutlineWeight
```

<a id="sym-1570367"></a>

## FSlateRoundedBoxElement::GetOutlineColor

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 473 · function

```
FLinearColor FSlateRoundedBoxElement::GetOutlineColor() const
```

AST · строки 473–473

```
473 Возвращает OutlineColor
```

<a id="sym-1570368"></a>

## FSlateRoundedBoxElement::GetOutlineWeight

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 474 · function

```
float FSlateRoundedBoxElement::GetOutlineWeight() const
```

AST · строки 474–474

```
474 Возвращает OutlineWeight
```

<a id="sym-1570369"></a>

## FSlateTextElement::GetFontInfo

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 484 · function

```
const FSlateFontInfo & FSlateTextElement::GetFontInfo() const
```

Границы Ctags · строки 484–484

```
484 Возвращает FontInfo
```

<a id="sym-1570370"></a>

## FSlateTextElement::GetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 485 · function

```
const TCHAR * FSlateTextElement::GetText() const
```

AST · строки 485–485

```
485 Возвращает *ImmutableText
```

<a id="sym-1570371"></a>

## FSlateTextElement::GetTextLength

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 486 · function

```
int32 FSlateTextElement::GetTextLength() const
```

Возвращает результат ImmutableText.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–486

```
486 Возвращает ImmutableText.Len()
```

<a id="sym-1570372"></a>

## FSlateTextElement::SetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 488 · function

```
void FSlateTextElement::SetText(const FString & InText,const FSlateFontInfo & InFontInfo,int32 InStartIndex,int32 InEndIndex)
```

AST · строки 488–498

```
490 Записывает в FontInfo значение InFontInfo
491 Объявляет — const int32 StartIndex = FMath::Min<int32>(InStartIndex, InText.Len());
492 Объявляет — const int32 EndIndex = FMath::Min<int32>(InEndIndex, InText.Len());
493 Объявляет — const int32 TextLength = (EndIndex > StartIndex) ? EndIndex - StartIndex : 0;
494 Если (TextLength > 0)
496   Записывает в ImmutableText значение InText.Mid(StartIndex, TextLength)
```

<a id="sym-1570373"></a>

## FSlateTextElement::SetText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 500 · function

```
void FSlateTextElement::SetText(const FString & InText,const FSlateFontInfo & InFontInfo)
```

AST · строки 500–504

```
502 Записывает в FontInfo значение InFontInfo
503 Записывает в ImmutableText значение InText
```

<a id="sym-1570374"></a>

## FSlateTextElement::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 507 · function

```
void FSlateTextElement::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FontInfo.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает FontInfo.AddReferencedObjects(Collector)
```

<a id="sym-1570375"></a>

## FSlateShapedTextElement::GetShapedGlyphSequence

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 522 · function

```
const FShapedGlyphSequencePtr & FSlateShapedTextElement::GetShapedGlyphSequence() const
```

Границы Ctags · строки 522–522

```
522 Возвращает ShapedGlyphSequence
```

<a id="sym-1570376"></a>

## FSlateShapedTextElement::GetOutlineTint

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 523 · function

```
FLinearColor FSlateShapedTextElement::GetOutlineTint() const
```

AST · строки 523–523

```
523 Возвращает OutlineTint
```

<a id="sym-1570377"></a>

## FSlateShapedTextElement::SetShapedText

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 525 · function

```
void FSlateShapedTextElement::SetShapedText(const FShapedGlyphSequencePtr & InShapedGlyphSequence,const FLinearColor & InOutlineTint)
```

AST · строки 525–529

```
527 Записывает в ShapedGlyphSequence значение InShapedGlyphSequence
528 Записывает в OutlineTint значение InOutlineTint
```

<a id="sym-1570378"></a>

## FSlateShapedTextElement::SetOverflowArgs

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 531 · function

```
void FSlateShapedTextElement::SetOverflowArgs(const FTextOverflowArgs & InArgs)
```

AST · строки 531–535

```
533 Записывает в OverflowArgs значение InArgs
534 Вызывает check(InArgs.OverflowDirection == ETextOverflowDirection::NoOverflow || InArgs.OverflowTextPtr.IsValid())
```

<a id="sym-1570379"></a>

## FSlateShapedTextElement::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 537 · function

```
void FSlateShapedTextElement::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 537–548

```
539 Если (ShapedGlyphSequence.IsValid())
541   Вызывает const_cast<FShapedGlyphSequence*>(ShapedGlyphSequence.Get())->AddReferencedObjects(Collector)
544 Если (OverflowArgs.OverflowTextPtr.IsValid())
546   Вызывает const_cast<FShapedGlyphSequence*>(OverflowArgs.OverflowTextPtr.Get())->AddReferencedObjects(Collector)
```

<a id="sym-1570380"></a>

## FSlateGradientElement::SetGradient

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 557 · function

```
void FSlateGradientElement::SetGradient(TArray<FSlateGradientStop> InGradientStops,EOrientation InGradientType,FVector4f InCornerRadius)
```

AST · строки 557–562

```
559 Записывает в GradientStops значение MoveTemp(InGradientStops)
560 Записывает в GradientType значение InGradientType
561 Записывает в CornerRadius значение InCornerRadius
```

<a id="sym-1570381"></a>

## FSlateSplineElement::SetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 583 · function

```
void FSlateSplineElement::SetThickness(float InThickness)
```

Выполняет присваивание Thickness из InThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 583–583

```
583 Записывает в Thickness значение InThickness
```

<a id="sym-1570382"></a>

## FSlateSplineElement::GetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 584 · function

```
float FSlateSplineElement::GetThickness() const
```

AST · строки 584–584

```
584 Возвращает Thickness
```

<a id="sym-1570383"></a>

## FSlateSplineElement::SetCubicBezier

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 586 · function

```
void FSlateSplineElement::SetCubicBezier(const UE::Slate::FDeprecateVector2DParameter InP0,const UE::Slate::FDeprecateVector2DParameter InP1,const UE::Slate::FDeprecateVector2DParameter InP2,const UE::Slate::FDeprecateVector2DParameter InP3,float InThickness,const FLinearColor InTint)
```

AST · строки 586–594

```
588 Записывает в Tint значение InTint
589 Записывает в P0 значение InP0
590 Записывает в P1 значение InP1
591 Записывает в P2 значение InP2
592 Записывает в P3 значение InP3
593 Записывает в Thickness значение InThickness
```

<a id="sym-1570384"></a>

## FSlateSplineElement::SetHermiteSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 596 · function

```
void FSlateSplineElement::SetHermiteSpline(const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness,const FLinearColor InTint)
```

AST · строки 596–604

```
598 Записывает в Tint значение InTint
599 Записывает в P0 значение InStart
600 Записывает в P1 значение InStart + InStartDir / 3.0f
601 Записывает в P2 значение InEnd - InEndDir / 3.0f
602 Записывает в P3 значение InEnd
603 Записывает в Thickness значение InThickness
```

<a id="sym-1570385"></a>

## FSlateSplineElement::SetGradientHermiteSpline

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 606 · function

```
void FSlateSplineElement::SetGradientHermiteSpline(const UE::Slate::FDeprecateVector2DParameter InStart,const UE::Slate::FDeprecateVector2DParameter InStartDir,const UE::Slate::FDeprecateVector2DParameter InEnd,const UE::Slate::FDeprecateVector2DParameter InEndDir,float InThickness,TArray<FSlateGradientStop> InGradientStops)
```

AST · строки 606–614

```
608 Записывает в P0 значение InStart
609 Записывает в P1 значение InStart + InStartDir / 3.0f
610 Записывает в P2 значение InEnd - InEndDir / 3.0f
611 Записывает в P3 значение InEnd
612 Записывает в Thickness значение InThickness
613 Записывает в GradientStops значение MoveTemp(InGradientStops)
```

<a id="sym-1570386"></a>

## FSlateLineElement::IsAntialiased

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 627 · function

```
bool FSlateLineElement::IsAntialiased() const
```

AST · строки 627–627

```
627 Возвращает bAntialias
```

<a id="sym-1570387"></a>

## FSlateLineElement::GetPoints

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 628 · function

```
const TArray<FVector2f> & FSlateLineElement::GetPoints() const
```

Границы Ctags · строки 628–628

```
628 Возвращает Points
```

<a id="sym-1570388"></a>

## FSlateLineElement::GetPointColors

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 629 · function

```
const TArray<FLinearColor> & FSlateLineElement::GetPointColors() const
```

Границы Ctags · строки 629–629

```
629 Возвращает PointColors
```

<a id="sym-1570389"></a>

## FSlateLineElement::GetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 630 · function

```
float FSlateLineElement::GetThickness() const
```

AST · строки 630–630

```
630 Возвращает Thickness
```

<a id="sym-1570390"></a>

## FSlateLineElement::SetThickness

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 632 · function

```
void FSlateLineElement::SetThickness(float InThickness)
```

Выполняет присваивание Thickness из InThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 632–635

```
634 Записывает в Thickness значение InThickness
```

<a id="sym-1570391"></a>

## FSlateLineElement::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 638 · function

```
void FSlateLineElement::SetLines(const TArray<FVector2D> & InPoints,bool bInAntialias,const TArray<FLinearColor> * InPointColors=nullptr)
```

AST · строки 638–654

```
640 Объявляет — TArray<FVector2f> NewPoints;
641 Вызывает NewPoints.Reserve(InPoints.Num())
642 Перебор — for (FVector2D Vect : InPoints)
644   Вызывает NewPoints.Add(UE::Slate::CastToVector2f(Vect))
646 Если (InPointColors)
648   Вызывает SetLines(MoveTemp(NewPoints), bInAntialias, *InPointColors)
650 Иначе
652   Вызывает SetLines(MoveTemp(NewPoints), bInAntialias)
```

<a id="sym-1570392"></a>

## FSlateLineElement::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 657 · function

```
void FSlateLineElement::SetLines(TArray<FVector2f> InPoints,bool bInAntialias)
```

AST · строки 657–662

```
659 Записывает в bAntialias значение bInAntialias
660 Записывает в Points значение MoveTemp(InPoints)
661 Вызывает PointColors.Reset()
```

<a id="sym-1570393"></a>

## FSlateLineElement::SetLines

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 664 · function

```
void FSlateLineElement::SetLines(TArray<FVector2f> InPoints,bool bInAntialias,TArray<FLinearColor> InPointColors)
```

AST · строки 664–669

```
666 Записывает в bAntialias значение bInAntialias
667 Записывает в Points значение MoveTemp(InPoints)
668 Записывает в PointColors значение MoveTemp(InPointColors)
```

<a id="sym-1570394"></a>

## FSlateViewportElement::SetViewport

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 679 · function

```
void FSlateViewportElement::SetViewport(const TSharedPtr<const ISlateViewport> & InViewport,const FLinearColor & InTint)
```

AST · строки 679–686

```
681 Записывает в Tint значение InTint
682 Записывает в RenderTargetResource значение InViewport->GetViewportRenderTargetTexture()
683 Записывает в bAllowViewportScaling значение InViewport->AllowScaling()
684 Записывает в bViewportTextureAlphaOnly значение InViewport->IsViewportTextureAlphaOnly()
685 Записывает в bRequiresVSync значение InViewport->RequiresVsync()
```

<a id="sym-1570395"></a>

## FSlateCustomDrawerElement::SetCustomDrawer

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 694 · function

```
void FSlateCustomDrawerElement::SetCustomDrawer(const TSharedPtr<ICustomSlateElement,ESPMode::ThreadSafe> & InCustomDrawer)
```

Выполняет присваивание CustomDrawer из InCustomDrawer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 694–697

```
696 Записывает в CustomDrawer значение InCustomDrawer
```

<a id="sym-1570396"></a>

## FSlateLayerElement::SetLayer

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 704 · function

```
void FSlateLayerElement::SetLayer(FSlateDrawLayerHandle * InLayerHandle)
```

AST · строки 704–708

```
706 Записывает в LayerHandle значение InLayerHandle
707 Вызывает checkSlow(LayerHandle)
```

<a id="sym-1570397"></a>

## FSlateCachedBufferElement::SetCachedBuffer

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 719 · function

```
void FSlateCachedBufferElement::SetCachedBuffer(FSlateRenderDataHandle * InRenderDataHandle,const UE::Slate::FDeprecateVector2DParameter Offset)
```

AST · строки 719–725

```
721 Вызывает check(InRenderDataHandle)
723 Записывает в CachedRenderData значение InRenderDataHandle
724 Записывает в CachedRenderDataOffset значение Offset
```

<a id="sym-1570398"></a>

## FSlateCustomVertsElement::SetCustomVerts

Source/Runtime/SlateCore/Public/Rendering/DrawElementTypes.h, строка 740 · function

```
void FSlateCustomVertsElement::SetCustomVerts(const FSlateShaderResourceProxy * InRenderProxy,TArray<FSlateVertex> InVerts,TArray<SlateIndex> InIndices,ISlateUpdatableInstanceBufferRenderProxy * InInstanceData,uint32 InInstanceOffset,uint32 InNumInstances)
```

AST · строки 740–750

```
742 Записывает в ResourceProxy значение InRenderProxy
744 Записывает в Vertices значение MoveTemp(InVerts)
745 Записывает в Indices значение MoveTemp(InIndices)
747 Записывает в InstanceData значение InInstanceData
748 Записывает в InstanceOffset значение InInstanceOffset
749 Записывает в NumInstances значение InNumInstances
```

<a id="sym-1570399"></a>

## FSlateCachedFastPathRenderingData::~FSlateCachedFastPathRenderingData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 30 · function

```
FSlateCachedFastPathRenderingData::~FSlateCachedFastPathRenderingData()
```

Передаёт управление CachedClipStates.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает CachedClipStates.Reset()
```

<a id="sym-1570400"></a>

## FSlateCachedElementList::FSlateCachedElementList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 49 · function

```
FSlateCachedElementList::FSlateCachedElementList(FSlateCachedElementData * InParentData,const SWidget * InWidget)
```

AST · строки 49–54

```
50 Инициализирует — : OwningWidget(InWidget) , ParentData(InParentData) , CachedRenderingData(nullptr)
53 Пустое тело функции.
```

<a id="sym-1570401"></a>

## FSlateCachedElementList::Initialize

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 56 · function

```
void FSlateCachedElementList::Initialize()
```

AST · строки 56–59

```
58 Записывает в CachedRenderingData значение new FSlateCachedFastPathRenderingData
```

<a id="sym-1570402"></a>

## FSlateCachedElementList::~FSlateCachedElementList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 61 · prototype

```
FSlateCachedElementList::~FSlateCachedElementList()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567198)

<a id="sym-1570403"></a>

## FSlateCachedElementList::ClearCachedElements

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 63 · prototype

```
void FSlateCachedElementList::ClearCachedElements()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567199)

<a id="sym-1570404"></a>

## FSlateCachedElementList::GetOwningData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 65 · function

```
FSlateCachedElementData * FSlateCachedElementList::GetOwningData()
```

AST · строки 65–65

```
65 Возвращает ParentData
```

<a id="sym-1570405"></a>

## FSlateCachedElementList::AddRenderBatch

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 67 · prototype

```
FSlateRenderBatch & FSlateCachedElementList::AddRenderBatch(int32 InLayer,const FShaderParams & InShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive InPrimitiveType,ESlateShader InShaderType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InDrawFlags,int8 SceneIndex)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567200)

<a id="sym-1570406"></a>

## FSlateCachedElementList::AddCachedClipState

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 69 · prototype

```
void FSlateCachedElementList::AddCachedClipState(FSlateCachedClipState & ClipStateToCache)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567201)

<a id="sym-1570407"></a>

## FSlateCachedElementList::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 71 · prototype

```
void FSlateCachedElementList::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567202)

<a id="sym-1570408"></a>

## FSlateCachedElementList::IsEmpty

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 76 · prototype

```
bool FSlateCachedElementList::IsEmpty()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567204)

Комментарий исходника

```
Returns true if all typed containers are empty, else false
```

<a id="sym-1570409"></a>

## FSlateCachedElementList::NumElements

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 81 · prototype

```
int32 FSlateCachedElementList::NumElements()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567206)

Комментарий исходника

```
Returns number of elements in all containers summed
```

<a id="sym-1570410"></a>

## FSlateCachedElementList::DestroyCachedData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 83 · prototype

```
void FSlateCachedElementList::DestroyCachedData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567208)

<a id="sym-1570411"></a>

## FSlateCachedElementsHandle::ClearCachedElements

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 110 · prototype

```
void FSlateCachedElementsHandle::ClearCachedElements()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567210)

<a id="sym-1570412"></a>

## FSlateCachedElementsHandle::RemoveFromCache

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 111 · prototype

```
void FSlateCachedElementsHandle::RemoveFromCache()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567211)

<a id="sym-1570413"></a>

## FSlateCachedElementsHandle::IsOwnedByWidget

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 113 · prototype

```
bool FSlateCachedElementsHandle::IsOwnedByWidget(const SWidget * Widget) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567212)

<a id="sym-1570414"></a>

## FSlateCachedElementsHandle::IsValid

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 115 · function

```
bool FSlateCachedElementsHandle::IsValid() const
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Ptr.IsValid()
```

<a id="sym-1570415"></a>

## FSlateCachedElementsHandle::HasCachedElements

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 116 · prototype

```
bool FSlateCachedElementsHandle::HasCachedElements() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567213)

<a id="sym-1570416"></a>

## FSlateCachedElementsHandle::operator !=

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 118 · function

```
bool FSlateCachedElementsHandle::operator !=(FSlateCachedElementsHandle & Other) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда Other.Ptr.

AST · строки 118–118

```
118 Возвращает Ptr != Other.Ptr
```

<a id="sym-1570417"></a>

## FSlateCachedElementsHandle::FSlateCachedElementsHandle

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 120 · function

```
FSlateCachedElementsHandle::FSlateCachedElementsHandle()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1570418"></a>

## FSlateCachedElementsHandle::FSlateCachedElementsHandle

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 122 · function

```
FSlateCachedElementsHandle::FSlateCachedElementsHandle(TSharedRef<FSlateCachedElementList> & DataPtr)
```

AST · строки 122–125

```
123 Инициализирует — : Ptr(DataPtr)
124 Пустое тело функции.
```

<a id="sym-1570419"></a>

## FSlateCachedElementData::Empty

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 145 · prototype

```
void FSlateCachedElementData::Empty()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567190)

Комментарий исходника

```
Reset all cached data, except num elements, call EmptyCachedNumElements for that
```

<a id="sym-1570420"></a>

## FSlateCachedElementData::AddCache

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 148 · prototype

```
FSlateCachedElementsHandle FSlateCachedElementData::AddCache(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567191)

Комментарий исходника

```
Create a new CachedElementList, occurs when adding a cached element whose top level draw widget is not already part of some cache
```

<a id="sym-1570421"></a>

## FSlateCachedElementData::GetClipStateFromParent

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 150 · prototype

```
const FSlateClippingState * FSlateCachedElementData::GetClipStateFromParent(const FSlateClippingManager & ParentClipManager)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567188)

<a id="sym-1570422"></a>

## FSlateCachedElementData::ValidateWidgetOwner

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 152 · prototype

```
void FSlateCachedElementData::ValidateWidgetOwner(TSharedPtr<FSlateCachedElementList> List,const SWidget * CurrentWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567189)

<a id="sym-1570423"></a>

## FSlateCachedElementData::AddCachedElement

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 155 · function

```
TSlateDrawElement<ElementType> & FSlateCachedElementData::AddCachedElement(FSlateCachedElementsHandle & CacheHandle,const FSlateClippingManager & ParentClipManager,const SWidget * CurrentWidget)
```

Границы Ctags · строки 155–183

```
157 Операция — using FSlateElementType = TSlateDrawElement<ElementType>;
159 Объявляет — TSharedPtr<FSlateCachedElementList> List = CacheHandle.Ptr.Pin();
161 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
162   Вызывает ValidateWidgetOwner(List, CurrentWidget)
165 Объявляет — FSlateDrawElementArray<FSlateElementType>& Container = List->DrawElements.Get<(uint8)ElementType>();
166 Объявляет — FSlateElementType& NewElement = Container.AddDefaulted_GetRef();
167 Вызывает NewElement.SetIsCached(true)
170 Вызывает ListsWithNewData.AddUnique(List.Get())
172 Объявляет — const FSlateClippingState* ExistingClipState = FSlateCachedElementData::GetClipStateFromParent(ParentClipManager);
174 Если (ExistingClipState)
177   Объявляет — FSlateCachedClipState& CachedClipState = FindOrAddCachedClipState(ExistingClipState);
178   Вызывает List->AddCachedClipState(CachedClipState)
179   Вызывает NewElement.SetCachedClippingState(&CachedClipState.ClippingState.Get())
182 Возвращает NewElement
```

<a id="sym-1570424"></a>

## FSlateCachedElementData::AddCachedRenderBatch

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 185 · prototype

```
FSlateRenderBatch & FSlateCachedElementData::AddCachedRenderBatch(FSlateRenderBatch && NewBatch,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567192)

<a id="sym-1570425"></a>

## FSlateCachedElementData::RemoveCachedRenderBatches

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 186 · prototype

```
void FSlateCachedElementData::RemoveCachedRenderBatches(const TArray<int32> & CachedRenderBatchIndices)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567193)

<a id="sym-1570426"></a>

## FSlateCachedElementData::FindOrAddCachedClipState

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 188 · prototype

```
FSlateCachedClipState & FSlateCachedElementData::FindOrAddCachedClipState(const FSlateClippingState * RefClipState)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567194)

<a id="sym-1570427"></a>

## FSlateCachedElementData::CleanupUnusedClipStates

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 189 · prototype

```
void FSlateCachedElementData::CleanupUnusedClipStates()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567195)

<a id="sym-1570428"></a>

## FSlateCachedElementData::GetCachedBatches

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 191 · function

```
const TSparseArray<FSlateRenderBatch> & FSlateCachedElementData::GetCachedBatches() const
```

Границы Ctags · строки 191–191

```
191 Возвращает CachedBatches
```

<a id="sym-1570429"></a>

## FSlateCachedElementData::GetCachedElementLists

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 192 · function

```
const TArray<TSharedPtr<FSlateCachedElementList>> & FSlateCachedElementData::GetCachedElementLists() const
```

Границы Ctags · строки 192–192

```
192 Возвращает CachedElementLists
```

<a id="sym-1570430"></a>

## FSlateCachedElementData::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 194 · prototype

```
void FSlateCachedElementData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567197)

<a id="sym-1570431"></a>

## FSlateCachedElementData::GetListsWithNewData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 196 · function

```
TArrayView<FSlateCachedElementList * const> FSlateCachedElementData::GetListsWithNewData() const
```

AST · строки 196–196

```
196 Возвращает MakeArrayView(ListsWithNewData.GetData(), ListsWithNewData.Num())
```

<a id="sym-1570432"></a>

## FSlateCachedElementData::RemoveList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 199 · prototype

```
void FSlateCachedElementData::RemoveList(FSlateCachedElementsHandle & CacheHandle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567196)

Комментарий исходника

```
Removes a cache node completely from the cache
```

<a id="sym-1570433"></a>

## FSlateWindowElementList::FSlateWindowElementList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 229 · prototype

```
FSlateWindowElementList::FSlateWindowElementList(const TSharedPtr<SWindow> & InPaintWindow)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567154)

Комментарий исходника

```
Construct a new list of elements with which to paint a window.

@param InPaintWindow		The window that owns the widgets being painted.  This is almost most always the same window that is being rendered to
@param InRenderWindow	The window that we will be rendering to.
```

<a id="sym-1570434"></a>

## FSlateWindowElementList::~FSlateWindowElementList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 231 · prototype

```
FSlateWindowElementList::~FSlateWindowElementList()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567155)

<a id="sym-1570435"></a>

## FSlateWindowElementList::GetPaintWindow

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 234 · function

```
SWindow * FSlateWindowElementList::GetPaintWindow() const
```

AST · строки 234–238

```
236 Вызывает check(IsInGameThread() || IsInSlateThread())
237 Возвращает WeakPaintWindow.IsValid() ? RawPaintWindow : nullptr
```

<a id="sym-1570436"></a>

## FSlateWindowElementList::GetRenderWindow

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 241 · function

```
SWindow * FSlateWindowElementList::GetRenderWindow() const
```

AST · строки 241–246

```
243 Вызывает check(IsInGameThread() || IsInSlateThread())
245 Возвращает RenderTargetWindow != nullptr ? RenderTargetWindow : GetPaintWindow()
```

<a id="sym-1570437"></a>

## FSlateWindowElementList::GetUncachedDrawElements

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 249 · function

```
const FSlateDrawElementMap & FSlateWindowElementList::GetUncachedDrawElements() const
```

Границы Ctags · строки 249–252

```
251 Возвращает UncachedDrawElements
```

<a id="sym-1570438"></a>

## FSlateWindowElementList::GetWindowSize

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 255 · function

```
UE::Slate::FDeprecateVector2DResult FSlateWindowElementList::GetWindowSize() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами WindowSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает UE::Slate::FDeprecateVector2DResult(WindowSize)
```

<a id="sym-1570439"></a>

## FSlateWindowElementList::AddUninitialized

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 265 · function

```
TSlateDrawElement<ElementType> & FSlateWindowElementList::AddUninitialized()
```

Границы Ctags · строки 265–290

```
267 Операция — using FSlateElementType = TSlateDrawElement<ElementType>;
269 Объявляет — const bool bAllowCache = CachedElementDataListStack.Num() > 0 && WidgetDrawStack.Num() && !WidgetDrawStack.Top().bIsVolatile;
271 Если (bAllowCache)
274   Возвращает AddCachedElement<ElementType>()
276 Иначе
278   Объявляет — FSlateDrawElementMap& Elements = UncachedDrawElements;
279   Объявляет — FSlateDrawElementArray<FSlateElementType>& Container = Elements.Get<(uint8)ElementType>();
280   Объявляет — const int32 InsertIdx = Container.AddDefaulted();
282   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
283     Объявляет — FSlateDebuggingElementTypeAddedEventArgs ElementTypeAddedArgs{*this, InsertIdx, ElementType};
284     Вызывает FSlateDebugging::ElementTypeAdded.Broadcast(ElementTypeAddedArgs)
287   Объявляет — FSlateElementType& NewElement = Container[InsertIdx];
288   Возвращает NewElement
```

<a id="sym-1570440"></a>

## FSlateWindowElementList::AddUninitializedLookup

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 295 · prototype

```
FSlateDrawElement & FSlateWindowElementList::AddUninitializedLookup(EElementType InElementType=EElementType::ET_NonMapped)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567174)

Комментарий исходника

```
Calls AddUninitialized, resolving template version based on enum
```

<a id="sym-1570441"></a>

## FSlateWindowElementList::PushClip

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 302 · prototype

```
int32 FSlateWindowElementList::PushClip(const FSlateClippingZone & InClipZone)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567175)

<a id="sym-1570442"></a>

## FSlateWindowElementList::GetClippingIndex

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 303 · prototype

```
int32 FSlateWindowElementList::GetClippingIndex() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567176)

<a id="sym-1570443"></a>

## FSlateWindowElementList::GetClippingStackDepth

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 304 · function

```
int32 FSlateWindowElementList::GetClippingStackDepth() const
```

Возвращает результат ClippingManager.GetStackDepth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает ClippingManager.GetStackDepth()
```

<a id="sym-1570444"></a>

## FSlateWindowElementList::GetClippingState

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 305 · prototype

```
TOptional<FSlateClippingState> FSlateWindowElementList::GetClippingState() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567177)

<a id="sym-1570445"></a>

## FSlateWindowElementList::PopClip

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 306 · prototype

```
void FSlateWindowElementList::PopClip()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567178)

<a id="sym-1570446"></a>

## FSlateWindowElementList::PopClipToStackIndex

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 307 · prototype

```
void FSlateWindowElementList::PopClipToStackIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567179)

<a id="sym-1570447"></a>

## FSlateWindowElementList::GetClippingManager

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 310 · function

```
FSlateClippingManager & FSlateWindowElementList::GetClippingManager()
```

Границы Ctags · строки 310–310

```
310 Возвращает ClippingManager
```

<a id="sym-1570448"></a>

## FSlateWindowElementList::GetClippingManager

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 311 · function

```
const FSlateClippingManager & FSlateWindowElementList::GetClippingManager() const
```

Границы Ctags · строки 311–311

```
311 Возвращает ClippingManager
```

<a id="sym-1570449"></a>

## FSlateWindowElementList::PushPixelSnappingMethod

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 317 · prototype

```
int32 FSlateWindowElementList::PushPixelSnappingMethod(EWidgetPixelSnapping InPixelSnappingMethod)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567180)

<a id="sym-1570450"></a>

## FSlateWindowElementList::PopPixelSnappingMethod

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 318 · prototype

```
void FSlateWindowElementList::PopPixelSnappingMethod()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567181)

<a id="sym-1570451"></a>

## FSlateWindowElementList::GetPixelSnappingMethod

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 319 · prototype

```
EWidgetPixelSnapping FSlateWindowElementList::GetPixelSnappingMethod() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567182)

<a id="sym-1570452"></a>

## FSlateWindowElementList::FDeferredPaint::FDeferredPaint

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 332 · prototype

```
FSlateWindowElementList::FDeferredPaint::FDeferredPaint(const TSharedRef<const SWidget> & InWidgetToPaint,const FPaintArgs & InArgs,const FGeometry InAllottedGeometry,const FWidgetStyle & InWidgetStyle,bool InParentEnabled)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567162)

<a id="sym-1570453"></a>

## FSlateWindowElementList::FDeferredPaint::ExecutePaint

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 334 · prototype

```
int32 FSlateWindowElementList::FDeferredPaint::ExecutePaint(int32 LayerId,FSlateWindowElementList & OutDrawElements,const FSlateRect & MyCullingRect) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567164)

<a id="sym-1570454"></a>

## FSlateWindowElementList::FDeferredPaint::Copy

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 336 · prototype

```
FDeferredPaint FSlateWindowElementList::FDeferredPaint::Copy(const FPaintArgs & InArgs)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567165)

<a id="sym-1570455"></a>

## FSlateWindowElementList::FDeferredPaint::FDeferredPaint

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 340 · prototype

```
FSlateWindowElementList::FDeferredPaint::FDeferredPaint(const FDeferredPaint & Copy,const FPaintArgs & InArgs)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567163)

Комментарий исходника

```
Used for making copies.
```

<a id="sym-1570456"></a>

## FSlateWindowElementList::QueueDeferredPainting

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 349 · prototype

```
void FSlateWindowElementList::QueueDeferredPainting(const FDeferredPaint & InDeferredPaint)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567166)

<a id="sym-1570457"></a>

## FSlateWindowElementList::PaintDeferred

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 351 · prototype

```
int32 FSlateWindowElementList::PaintDeferred(int32 LayerId,const FSlateRect & MyCullingRect)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567167)

<a id="sym-1570458"></a>

## FSlateWindowElementList::ShouldResolveDeferred

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 353 · function

```
bool FSlateWindowElementList::ShouldResolveDeferred() const
```

AST · строки 353–353

```
353 Возвращает bNeedsDeferredResolve
```

<a id="sym-1570459"></a>

## FSlateWindowElementList::BeginDeferredGroup

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 355 · prototype

```
void FSlateWindowElementList::BeginDeferredGroup()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567168)

<a id="sym-1570460"></a>

## FSlateWindowElementList::EndDeferredGroup

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 356 · prototype

```
void FSlateWindowElementList::EndDeferredGroup()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567169)

<a id="sym-1570461"></a>

## FSlateWindowElementList::GetDeferredPaintList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 358 · function

```
TArray<TSharedPtr<FDeferredPaint>> FSlateWindowElementList::GetDeferredPaintList() const
```

AST · строки 358–358

```
358 Возвращает DeferredPaintList
```

<a id="sym-1570462"></a>

## FSlateWindowElementList::PushPaintingWidget

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 370 · prototype

```
void FSlateWindowElementList::PushPaintingWidget(const SWidget & CurrentWidget,int32 StartingLayerId,FSlateCachedElementsHandle & CurrentCacheHandle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567170)

Комментарий исходника

```
Pushes the current widget that is painting onto the widget stack so we know what elements belong to each widget
This information is used for caching later.
```

<a id="sym-1570463"></a>

## FSlateWindowElementList::PopPaintingWidget

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 376 · prototype

```
FSlateCachedElementsHandle FSlateWindowElementList::PopPaintingWidget(const SWidget & CurrentWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567171)

Комментарий исходника

```
Pops the current painted widget off the stack
@return true if an element was added while the widget was pushed
```

<a id="sym-1570464"></a>

## FSlateWindowElementList::PushCachedElementData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 379 · prototype

```
void FSlateWindowElementList::PushCachedElementData(FSlateCachedElementData & CachedElementData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567172)

Комментарий исходника

```
Pushes cached element data onto the stack.  Any draw elements cached after will use this cached element data until popped
```

<a id="sym-1570465"></a>

## FSlateWindowElementList::PopCachedElementData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 380 · prototype

```
void FSlateWindowElementList::PopCachedElementData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567173)

<a id="sym-1570466"></a>

## FSlateWindowElementList::ResetElementList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 389 · prototype

```
void FSlateWindowElementList::ResetElementList()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567184)

Комментарий исходника

```
Remove all the elements from this draw list.
```

<a id="sym-1570467"></a>

## FSlateWindowElementList::GetBatchData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 392 · function

```
FSlateBatchData & FSlateWindowElementList::GetBatchData()
```

Границы Ctags · строки 392–396

```
394 Вызывает FinishMergeRenderBatches()
395 Возвращает BatchData
```

<a id="sym-1570468"></a>

## FSlateWindowElementList::GetBatchDataHDR

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 398 · function

```
FSlateBatchData & FSlateWindowElementList::GetBatchDataHDR()
```

Границы Ctags · строки 398–402

```
400 Вызывает FinishMergeRenderBatches()
401 Возвращает BatchDataHDR
```

<a id="sym-1570469"></a>

## FSlateWindowElementList::SetRenderTargetWindow

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 404 · prototype

```
void FSlateWindowElementList::SetRenderTargetWindow(SWindow * InRenderTargetWindow)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567183)

<a id="sym-1570470"></a>

## FSlateWindowElementList::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 406 · prototype

```
void FSlateWindowElementList::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567186)

<a id="sym-1570471"></a>

## FSlateWindowElementList::SetIsInGameLayer

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 409 · prototype

```
void FSlateWindowElementList::SetIsInGameLayer(bool bInGameLayer)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567156)

<a id="sym-1570472"></a>

## FSlateWindowElementList::GetIsInGameLayer

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 412 · prototype

```
bool FSlateWindowElementList::GetIsInGameLayer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567157)

<a id="sym-1570473"></a>

## FSlateWindowElementList::SetIsInProjectContent

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 414 · prototype

```
void FSlateWindowElementList::SetIsInProjectContent(bool bIsInProjectContent)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567158)

<a id="sym-1570474"></a>

## FSlateWindowElementList::IsInProjectContent

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 417 · function

```
bool FSlateWindowElementList::IsInProjectContent() const
```

AST · строки 417–420

```
419 Возвращает bIsProjectContent
```

<a id="sym-1570475"></a>

## FSlateWindowElementList::GetCurrentCachedElementWithNewData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 422 · function

```
TArrayView<FSlateCachedElementList * const> FSlateWindowElementList::GetCurrentCachedElementWithNewData() const
```

AST · строки 422–432

```
424 Если (GetCurrentCachedElementData() != nullptr)
426   Возвращает CachedElementDataList[CachedElementDataListStack.Top()]->GetListsWithNewData()
428 Иначе
430   Возвращает TArrayView<FSlateCachedElementList* const>()
```

<a id="sym-1570476"></a>

## FSlateWindowElementList::AddCachedElement

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 436 · function

```
TSlateDrawElement<ElementType> & FSlateWindowElementList::AddCachedElement()
```

Границы Ctags · строки 436–450

```
438 Объявляет — FSlateCachedElementData* CurrentCachedElementData = GetCurrentCachedElementData();
439 Вызывает check(CurrentCachedElementData)
441 Объявляет — FWidgetDrawElementState& CurrentWidgetState = WidgetDrawStack.Top();
442 Вызывает check(!CurrentWidgetState.bIsVolatile)
444 Если (!CurrentWidgetState.CacheHandle.IsValid())
446   Записывает в CurrentWidgetState.CacheHandle значение CurrentCachedElementData->AddCache(CurrentWidgetState.Widget)
449 Возвращает CurrentCachedElementData->AddCachedElement<ElementType>(CurrentWidgetState.CacheHandle, GetClippingManager(), CurrentWidgetState.Widget)
```

<a id="sym-1570477"></a>

## FSlateWindowElementList::GetCachedElementDataList

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 452 · function

```
TArrayView<FSlateCachedElementData * const> FSlateWindowElementList::GetCachedElementDataList() const
```

AST · строки 452–452

```
452 Возвращает MakeArrayView(CachedElementDataList.GetData(), CachedElementDataList.Num())
```

<a id="sym-1570478"></a>

## FSlateWindowElementList::GetCurrentCachedElementData

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 454 · function

```
FSlateCachedElementData * FSlateWindowElementList::GetCurrentCachedElementData() const
```

AST · строки 454–454

```
454 Возвращает CachedElementDataListStack.Num() ? CachedElementDataList[CachedElementDataListStack.Top()] : nullptr
```

<a id="sym-1570479"></a>

## FSlateWindowElementList::StartMergeRenderBatches

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 456 · prototype

```
void FSlateWindowElementList::StartMergeRenderBatches()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567159)

<a id="sym-1570480"></a>

## FSlateWindowElementList::FinishMergeRenderBatches

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 457 · prototype

```
void FSlateWindowElementList::FinishMergeRenderBatches()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567161)

<a id="sym-1570481"></a>

## FSlateWindowElementList::STAT

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 468 · prototype

```
FSlateWindowElementList::STAT(int32 MemManagerAllocatedMemory;)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570482"></a>

## FSlateWindowElementList::FWidgetDrawElementState::FWidgetDrawElementState

Source/Runtime/SlateCore/Public/Rendering/DrawElements.h, строка 507 · function

```
FSlateWindowElementList::FWidgetDrawElementState::FWidgetDrawElementState(FSlateCachedElementsHandle & InCurrentHandle,bool bInIsVolatile,const SWidget * InWidget)
```

AST · строки 507–512

```
508 Инициализирует — : CacheHandle(InCurrentHandle) , Widget(InWidget) , bIsVolatile(bInIsVolatile)
511 Пустое тело функции.
```

<a id="sym-1570483"></a>

## FSlateElementBatch::FSlateElementBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 46 · prototype

```
FSlateElementBatch::FSlateElementBatch(const FSlateShaderResource * InShaderResource,const FShaderParams & InShaderParams,ESlateShader ShaderType,ESlateDrawPrimitive PrimitiveType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InBatchFlags,const FSlateDrawElement & InDrawElement,int32 InstanceCount=0,uint32 InstanceOffset=0,ISlateUpdatableInstanceBuffer * InstanceData=nullptr)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567224)

<a id="sym-1570484"></a>

## FSlateElementBatch::FSlateElementBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 47 · prototype

```
FSlateElementBatch::FSlateElementBatch(TWeakPtr<ICustomSlateElement,ESPMode::ThreadSafe> InCustomDrawer,const FSlateDrawElement & InDrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567225)

<a id="sym-1570485"></a>

## FSlateElementBatch::operator ==

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 49 · function

```
bool FSlateElementBatch::operator ==(const FSlateElementBatch & Other) const
```

AST · строки 49–52

```
51 Возвращает BatchKey == Other.BatchKey && ShaderResource == Other.ShaderResource
```

<a id="sym-1570486"></a>

## FSlateElementBatch::GetShaderResource

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 54 · function

```
const FSlateShaderResource * FSlateElementBatch::GetShaderResource() const
```

AST · строки 54–54

```
54 Возвращает ShaderResource
```

<a id="sym-1570487"></a>

## FSlateElementBatch::GetShaderParams

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 55 · function

```
const FShaderParams & FSlateElementBatch::GetShaderParams() const
```

Границы Ctags · строки 55–55

```
55 Возвращает BatchKey.ShaderParams
```

<a id="sym-1570488"></a>

## FSlateElementBatch::GetDrawFlags

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 56 · function

```
ESlateBatchDrawFlag FSlateElementBatch::GetDrawFlags() const
```

AST · строки 56–56

```
56 Возвращает BatchKey.DrawFlags
```

<a id="sym-1570489"></a>

## FSlateElementBatch::GetPrimitiveType

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 57 · function

```
ESlateDrawPrimitive FSlateElementBatch::GetPrimitiveType() const
```

AST · строки 57–57

```
57 Возвращает BatchKey.DrawPrimitiveType
```

<a id="sym-1570490"></a>

## FSlateElementBatch::GetShaderType

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 58 · function

```
ESlateShader FSlateElementBatch::GetShaderType() const
```

AST · строки 58–58

```
58 Возвращает BatchKey.ShaderType
```

<a id="sym-1570491"></a>

## FSlateElementBatch::GetDrawEffects

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 59 · function

```
ESlateDrawEffect FSlateElementBatch::GetDrawEffects() const
```

AST · строки 59–59

```
59 Возвращает BatchKey.DrawEffects
```

<a id="sym-1570492"></a>

## FSlateElementBatch::GetCustomDrawer

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 60 · function

```
const TWeakPtr<ICustomSlateElement,ESPMode::ThreadSafe> FSlateElementBatch::GetCustomDrawer() const
```

AST · строки 60–60

```
60 Возвращает BatchKey.CustomDrawer
```

<a id="sym-1570493"></a>

## FSlateElementBatch::GetInstanceCount

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 61 · function

```
int32 FSlateElementBatch::GetInstanceCount() const
```

AST · строки 61–61

```
61 Возвращает BatchKey.InstanceCount
```

<a id="sym-1570494"></a>

## FSlateElementBatch::GetInstanceOffset

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 62 · function

```
uint32 FSlateElementBatch::GetInstanceOffset() const
```

AST · строки 62–62

```
62 Возвращает BatchKey.InstanceOffset
```

<a id="sym-1570495"></a>

## FSlateElementBatch::GetInstanceData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 63 · function

```
const ISlateUpdatableInstanceBuffer * FSlateElementBatch::GetInstanceData() const
```

AST · строки 63–63

```
63 Возвращает BatchKey.InstanceData
```

<a id="sym-1570496"></a>

## FSlateElementBatch::GetSceneIndex

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 64 · function

```
int8 FSlateElementBatch::GetSceneIndex() const
```

AST · строки 64–64

```
64 Возвращает BatchKey.SceneIndex
```

<a id="sym-1570497"></a>

## FSlateElementBatch::FBatchKey::FBatchKey

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 80 · function

```
FSlateElementBatch::FBatchKey::FBatchKey(const FShaderParams & InShaderParams,ESlateShader InShaderType,ESlateDrawPrimitive InDrawPrimitiveType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InDrawFlags,const FClipStateHandle InClipStateHandle,int32 InInstanceCount,uint32 InInstanceOffset,ISlateUpdatableInstanceBuffer * InInstanceBuffer,int8 InSceneIndex)
```

AST · строки 80–92

```
81 Инициализирует — : ShaderParams(InShaderParams) , DrawFlags(InDrawFlags) , ShaderType(InShaderType) , DrawPrimitiveType(InDrawPrimitiveType) , DrawEffects(InDrawEffects) , ClipStateHandle(InClipStateHandle) , InstanceCount(InInstanceCount) , InstanceOffset(InInstanceOffset) , InstanceData(InInstanceBuffer) , SceneIndex(InSceneIndex)
91 Пустое тело функции.
```

<a id="sym-1570498"></a>

## FSlateElementBatch::FBatchKey::FBatchKey

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 94 · function

```
FSlateElementBatch::FBatchKey::FBatchKey(const FShaderParams & InShaderParams,ESlateShader InShaderType,ESlateDrawPrimitive InDrawPrimitiveType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InDrawFlags,const FClipStateHandle InClipStateHandle,int32 InInstanceCount,uint32 InInstanceOffset,ISlateUpdatableInstanceBuffer * InInstanceBuffer)
```

AST · строки 94–106

```
95 Инициализирует — : ShaderParams(InShaderParams) , DrawFlags(InDrawFlags) , ShaderType(InShaderType) , DrawPrimitiveType(InDrawPrimitiveType) , DrawEffects(InDrawEffects) , ClipStateHandle(InClipStateHandle) , InstanceCount(InInstanceCount) , InstanceOffset(InInstanceOffset) , InstanceData(InInstanceBuffer) , SceneIndex(-1)
105 Пустое тело функции.
```

<a id="sym-1570499"></a>

## FSlateElementBatch::FBatchKey::FBatchKey

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 108 · function

```
FSlateElementBatch::FBatchKey::FBatchKey(TWeakPtr<ICustomSlateElement,ESPMode::ThreadSafe> InCustomDrawer,const FClipStateHandle InClipStateHandle)
```

AST · строки 108–119

```
109 Инициализирует — : CustomDrawer(InCustomDrawer) , ShaderParams() , DrawFlags(ESlateBatchDrawFlag::None) , ShaderType(ESlateShader::Default) , DrawPrimitiveType(ESlateDrawPrimitive::TriangleList) , DrawEffects(ESlateDrawEffect::None) , ClipStateHandle(InClipStateHandle) , InstanceCount(0) , InstanceOffset(0) , SceneIndex(-1)
119 Пустое тело функции.
```

<a id="sym-1570500"></a>

## FSlateElementBatch::FBatchKey::operator ==

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 121 · function

```
bool FSlateElementBatch::FBatchKey::operator ==(const FBatchKey & Other) const
```

AST · строки 121–134

```
123 Возвращает DrawFlags == Other.DrawFlags && ShaderType == Other.ShaderType && DrawPrimitiveType == Other.DrawPrimitiveType && DrawEffects == Other.DrawEffects && ShaderParams == Other.ShaderParams && ClipStateHandle == Other.ClipStateHandle && CustomDrawer == Other.CustomDrawer && InstanceCount == Other.InstanceCount && InstanceOffset == Other.InstanceOffset && InstanceData == Other.InstanceData && SceneIndex == Other.SceneIndex
```

<a id="sym-1570501"></a>

## FSlateBatchData::FSlateBatchData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 156 · prototype

```
FSlateBatchData::FSlateBatchData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567226)

<a id="sym-1570502"></a>

## FSlateBatchData::~FSlateBatchData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 157 · prototype

```
FSlateBatchData::~FSlateBatchData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567227)

<a id="sym-1570503"></a>

## FSlateBatchData::ResetData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 159 · prototype

```
void FSlateBatchData::ResetData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567228)

<a id="sym-1570504"></a>

## FSlateBatchData::GetRenderBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 162 · function

```
const TArray<FSlateRenderBatch> & FSlateBatchData::GetRenderBatches() const
```

Границы Ctags · строки 162–162

```
162 Возвращает RenderBatches
```

<a id="sym-1570505"></a>

## FSlateBatchData::IsStencilClippingRequired

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 165 · prototype

```
bool FSlateBatchData::IsStencilClippingRequired() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567229)

Комментарий исходника

```
True if stencil buffer / clipping is needed.
```

<a id="sym-1570506"></a>

## FSlateBatchData::IsVirtualTextureFeedbackRequired

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 168 · prototype

```
bool FSlateBatchData::IsVirtualTextureFeedbackRequired() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567230)

Комментарий исходника

```
True if virtual texture feedback is needed.
```

<a id="sym-1570507"></a>

## FSlateBatchData::GetFirstRenderBatchIndex

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 170 · function

```
int32 FSlateBatchData::GetFirstRenderBatchIndex() const
```

AST · строки 170–170

```
170 Возвращает FirstRenderBatchIndex
```

<a id="sym-1570508"></a>

## FSlateBatchData::GetNumLayers

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 172 · function

```
int32 FSlateBatchData::GetNumLayers() const
```

AST · строки 172–172

```
172 Возвращает NumLayers
```

<a id="sym-1570509"></a>

## FSlateBatchData::GetNumFinalBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 174 · function

```
int32 FSlateBatchData::GetNumFinalBatches() const
```

AST · строки 174–174

```
174 Возвращает NumBatches
```

<a id="sym-1570510"></a>

## FSlateBatchData::GetMaxNumFinalVertices

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 176 · function

```
int32 FSlateBatchData::GetMaxNumFinalVertices() const
```

AST · строки 176–176

```
176 Возвращает MaxNumFinalVertices
```

<a id="sym-1570511"></a>

## FSlateBatchData::GetMaxNumFinalIndices

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 177 · function

```
int32 FSlateBatchData::GetMaxNumFinalIndices() const
```

AST · строки 177–177

```
177 Возвращает MaxNumFinalIndices
```

<a id="sym-1570512"></a>

## FSlateBatchData::GetFinalVertexData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 179 · function

```
const FSlateVertexArray & FSlateBatchData::GetFinalVertexData() const
```

Границы Ctags · строки 179–179

```
179 Возвращает FinalVertexData
```

<a id="sym-1570513"></a>

## FSlateBatchData::GetFinalIndexData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 180 · function

```
const FSlateIndexArray & FSlateBatchData::GetFinalIndexData() const
```

Границы Ctags · строки 180–180

```
180 Возвращает FinalIndexData
```

<a id="sym-1570514"></a>

## FSlateBatchData::FillVertexAndIndexBuffer

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 189 · prototype

```
void FSlateBatchData::FillVertexAndIndexBuffer(uint8 * VertexBuffer,uint8 * IndexBuffer,bool bAbsoluteIndices)
```

Комментарий исходника

```
Fills batch data into the actual vertex and index buffer

@param VertexBuffer	Pointer to the actual memory for the vertex buffer
@param IndexBuffer	Pointer to the actual memory for an index buffer
@param bAbsoluteIndices	Whether to write absolute indices (simplifies draw call setup on RHIs that do not support BaseVertex)
```

<a id="sym-1570515"></a>

## FSlateBatchData::MergeRenderBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 192 · prototype

```
void FSlateBatchData::MergeRenderBatches()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567234)

Комментарий исходника

```
Merges render batches across all elements where possible for final submit to GPU
```

<a id="sym-1570516"></a>

## FSlateBatchData::AddRenderBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 195 · prototype

```
FSlateRenderBatch & FSlateBatchData::AddRenderBatch(int32 InLayer,const FShaderParams & InShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive InPrimitiveType,ESlateShader InShaderType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InDrawFlags,int8 SceneIndex)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567231)

Комментарий исходника

```
Adds a new render batch to list of batches
```

<a id="sym-1570517"></a>

## FSlateBatchData::FillBuffersFromNewBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 209 · prototype

```
void FSlateBatchData::FillBuffersFromNewBatch(FSlateRenderBatch & Batch,FSlateVertexArray & FinalVertices,FSlateIndexArray & FinalIndices)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567232)

<a id="sym-1570518"></a>

## FSlateBatchData::CombineBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 210 · prototype

```
void FSlateBatchData::CombineBatches(FSlateRenderBatch & FirstBatch,FSlateRenderBatch & SecondBatch,FSlateVertexArray & FinalVertices,FSlateIndexArray & FinalIndices)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567233)

<a id="sym-1570519"></a>

## FSlateElementBatcher::FSlateElementBatcher

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 249 · prototype

```
FSlateElementBatcher::FSlateElementBatcher(TSharedRef<FSlateRenderingPolicy> InRenderingPolicy)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567236)

<a id="sym-1570520"></a>

## FSlateElementBatcher::~FSlateElementBatcher

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 250 · prototype

```
FSlateElementBatcher::~FSlateElementBatcher()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567237)

<a id="sym-1570521"></a>

## FSlateElementBatcher::AddElements

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 257 · prototype

```
void FSlateElementBatcher::AddElements(FSlateWindowElementList & ElementList)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567238)

Комментарий исходника

```
Batches elements to be rendered 

@param DrawElements	The elements to batch
```

<a id="sym-1570522"></a>

## FSlateElementBatcher::RequiresVsync

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 262 · function

```
bool FSlateElementBatcher::RequiresVsync() const
```

AST · строки 262–262

```
262 Возвращает bRequiresVsync
```

<a id="sym-1570523"></a>

## FSlateElementBatcher::HasFXPassses

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 265 · function

```
bool FSlateElementBatcher::HasFXPassses() const
```

Результат определяет оператор > для левого операнда NumPostProcessPasses и правого операнда 0.

AST · строки 265–265

```
265 Возвращает NumPostProcessPasses > 0
```

<a id="sym-1570524"></a>

## FSlateElementBatcher::CompositeHDRViewports

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 267 · function

```
bool FSlateElementBatcher::CompositeHDRViewports() const
```

AST · строки 267–267

```
267 Возвращает bCompositeHDRViewports
```

<a id="sym-1570525"></a>

## FSlateElementBatcher::GetUsedSlatePostBuffers

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 269 · function

```
ESlatePostRT FSlateElementBatcher::GetUsedSlatePostBuffers() const
```

AST · строки 269–269

```
269 Возвращает UsedSlatePostBuffers
```

<a id="sym-1570526"></a>

## FSlateElementBatcher::GetResourceUpdatingPostBuffers

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 271 · function

```
ESlatePostRT FSlateElementBatcher::GetResourceUpdatingPostBuffers() const
```

AST · строки 271–271

```
271 Возвращает ResourceUpdatingPostBuffers
```

<a id="sym-1570527"></a>

## FSlateElementBatcher::SetResourceUpdatingPostBuffers

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 273 · function

```
void FSlateElementBatcher::SetResourceUpdatingPostBuffers(ESlatePostRT InResourceUpdatingPostBuffers)
```

Выполняет присваивание ResourceUpdatingPostBuffers из InResourceUpdatingPostBuffers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–273

```
273 Записывает в ResourceUpdatingPostBuffers значение InResourceUpdatingPostBuffers
```

<a id="sym-1570528"></a>

## FSlateElementBatcher::SetCompositeHDRViewports

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 275 · function

```
void FSlateElementBatcher::SetCompositeHDRViewports(bool bInCompositeHDRViewports)
```

Выполняет присваивание bCompositeHDRViewports из bInCompositeHDRViewports. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–275

```
275 Записывает в bCompositeHDRViewports значение bInCompositeHDRViewports
```

<a id="sym-1570529"></a>

## FSlateElementBatcher::ResetBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 280 · prototype

```
void FSlateElementBatcher::ResetBatches()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567296)

Комментарий исходника

```
Resets all stored data accumulated during the batching process
```

<a id="sym-1570530"></a>

## FSlateElementBatcher::PackVertexColor

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 282 · function

```
FColor FSlateElementBatcher::PackVertexColor(const FLinearColor & InLinearColor) const
```

Возвращает результат InLinearColor.ToFColor с аргументами bSRGBVertexColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–287

```
286 Возвращает InLinearColor.ToFColor(bSRGBVertexColor)
```

<a id="sym-1570531"></a>

## FSlateElementBatcher::AddElementsInternal

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 290 · prototype

```
void FSlateElementBatcher::AddElementsInternal(const FSlateDrawElementMap & DrawElements,FVector2f ViewportSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567239)

<a id="sym-1570532"></a>

## FSlateElementBatcher::AddCachedElements

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 291 · prototype

```
void FSlateElementBatcher::AddCachedElements(FSlateCachedElementData & CachedElementData,FVector2f ViewportSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567240)

<a id="sym-1570533"></a>

## FSlateElementBatcher::GenerateIndexedVertexBatches

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 305 · prototype

```
void FSlateElementBatcher::GenerateIndexedVertexBatches(const FSlateDrawElementArray<ElementType> & DrawElements,ElementAdder && InElementAdder,ElementBatchParamCreator && InElementBatchParamCreator,ElementBatchReserver && InElementBatchReserver)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567242)

Комментарий исходника

```
Generates Vertices, Indices, Renderbatches, & associates each of these together correctly
Attempts to reuse renderbatches across elements if possible. 

Note: Future more efficient and less generic reuse is something we may consider.

@param DrawElements - Elements to iterate over
@param InElementAdder - Functor to add an individual slate draw element
@param InElementBatchParamCreator - Functor that generates batch params given a slate draw element, used during batch-reuse
@param InElementBatchReserver - Functor that reserves vertexes and indicies given an element range and list of elements
```

<a id="sym-1570534"></a>

## FSlateElementBatcher::AddDebugQuadElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 314 · prototype

```
void FSlateElementBatcher::AddDebugQuadElement(const FSlateBoxElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567243)

Комментарий исходника

```
Creates vertices necessary to draw a Quad element
```

<a id="sym-1570535"></a>

## FSlateElementBatcher::AddBoxElements

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 320 · prototype

```
void FSlateElementBatcher::AddBoxElements(const FSlateDrawElementArray<ElementType> & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567245)

Комментарий исходника

```
Creates vertices necessary to draw multiple 3x3 elements
```

<a id="sym-1570536"></a>

## FSlateElementBatcher::AddTextElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 326 · prototype

```
void FSlateElementBatcher::AddTextElement(const FSlateTextElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567251)

Комментарий исходника

```
Creates vertices necessary to draw a string (one quad per character)
```

<a id="sym-1570537"></a>

## FSlateElementBatcher::AddShapedTextElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 332 · prototype

```
void FSlateElementBatcher::AddShapedTextElement(const FSlateShapedTextElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567255)

Комментарий исходника

```
Creates vertices necessary to draw a shaped glyph sequence (one quad per glyph)
```

<a id="sym-1570538"></a>

## FSlateElementBatcher::AddGradientElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 338 · prototype

```
void FSlateElementBatcher::AddGradientElement(const FSlateGradientElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567257)

Комментарий исходника

```
Creates vertices necessary to draw a gradient box (horizontal or vertical)
```

<a id="sym-1570539"></a>

## FSlateElementBatcher::AddSplineElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 343 · prototype

```
void FSlateElementBatcher::AddSplineElement(const FSlateSplineElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567268)

Комментарий исходника

```
Creates vertices necessary to draw a spline (Bezier curve)
```

<a id="sym-1570540"></a>

## FSlateElementBatcher::AddLineElements

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 348 · prototype

```
void FSlateElementBatcher::AddLineElements(const FSlateDrawElementArray<FSlateLineElement> & DrawElements)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567280)

Комментарий исходника

```
Creates vertices necessary to draw a multiple attached line segments
```

<a id="sym-1570541"></a>

## FSlateElementBatcher::AddViewportElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 354 · prototype

```
void FSlateElementBatcher::AddViewportElement(const FSlateViewportElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567284)

Комментарий исходника

```
Creates vertices necessary to draw a viewport (just a textured quad)
```

<a id="sym-1570542"></a>

## FSlateElementBatcher::AddBorderElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 360 · prototype

```
void FSlateElementBatcher::AddBorderElement(const FSlateBoxElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567285)

Комментарий исходника

```
Creates vertices necessary to draw a border element
```

<a id="sym-1570543"></a>

## FSlateElementBatcher::AddCustomElement

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 362 · prototype

```
void FSlateElementBatcher::AddCustomElement(const FSlateCustomDrawerElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567287)

<a id="sym-1570544"></a>

## FSlateElementBatcher::AddCustomVerts

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 364 · prototype

```
void FSlateElementBatcher::AddCustomVerts(const FSlateCustomVertsElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567288)

<a id="sym-1570545"></a>

## FSlateElementBatcher::AddPostProcessPass

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 366 · prototype

```
void FSlateElementBatcher::AddPostProcessPass(const FSlatePostProcessElement & DrawElement,FVector2f WindowSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567289)

<a id="sym-1570546"></a>

## FSlateElementBatcher::CreateRenderBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 368 · function

```
FSlateRenderBatch & FSlateElementBatcher::CreateRenderBatch(int32 Layer,const FShaderParams & ShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive PrimitiveType,ESlateShader ShaderType,ESlateDrawEffect DrawEffects,ESlateBatchDrawFlag DrawFlags,int8 SceneIndex,const FSlateClippingState * ClippingState)
```

Возвращает результат CreateRenderBatch с аргументами BatchData, Layer, ShaderParams, InResource, PrimitiveType, ShaderType, DrawEffects, DrawFlags, SceneIndex, ClippingState. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 368–380

```
379 Возвращает CreateRenderBatch(BatchData, Layer, ShaderParams, InResource, PrimitiveType, ShaderType, DrawEffects, DrawFlags, SceneIndex, ClippingState)
```

<a id="sym-1570547"></a>

## FSlateElementBatcher::CreateRenderBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 382 · function

```
FSlateRenderBatch & FSlateElementBatcher::CreateRenderBatch(int32 Layer,const FShaderParams & ShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive PrimitiveType,ESlateShader ShaderType,ESlateDrawEffect DrawEffects,ESlateBatchDrawFlag DrawFlags,const FSlateDrawElement & DrawElement)
```

Возвращает результат CreateRenderBatch с аргументами BatchData, Layer, ShaderParams, InResource, PrimitiveType, ShaderType, DrawEffects, DrawFlags, DrawElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 382–393

```
392 Возвращает CreateRenderBatch(BatchData, Layer, ShaderParams, InResource, PrimitiveType, ShaderType, DrawEffects, DrawFlags, DrawElement)
```

<a id="sym-1570548"></a>

## FSlateElementBatcher::CreateRenderBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 395 · prototype

```
FSlateRenderBatch & FSlateElementBatcher::CreateRenderBatch(FSlateBatchData * SlateBatchData,int32 Layer,const FShaderParams & ShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive PrimitiveType,ESlateShader ShaderType,ESlateDrawEffect DrawEffects,ESlateBatchDrawFlag DrawFlags,int8 SceneIndex,const FSlateClippingState * ClippingState)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567290)

<a id="sym-1570549"></a>

## FSlateElementBatcher::CreateRenderBatch

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 407 · prototype

```
FSlateRenderBatch & FSlateElementBatcher::CreateRenderBatch(FSlateBatchData * SlateBatchData,int32 Layer,const FShaderParams & ShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive PrimitiveType,ESlateShader ShaderType,ESlateDrawEffect DrawEffects,ESlateBatchDrawFlag DrawFlags,const FSlateDrawElement & DrawElement)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567291)

<a id="sym-1570550"></a>

## FSlateElementBatcher::ResolveClippingState

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 418 · prototype

```
const FSlateClippingState * FSlateElementBatcher::ResolveClippingState(const FSlateDrawElement & DrawElement) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567292)

<a id="sym-1570551"></a>

## FSlateElementBatcher::BuildShapedTextSequence

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 446 · prototype

```
int32 FSlateElementBatcher::BuildShapedTextSequence(const FShapedTextBuildContext & Context)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567294)

<a id="sym-1570552"></a>

## FSlateElementBatcher::FMiddleEllipsisOverflowData::FMiddleEllipsisOverflowData

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 451 · function

```
FSlateElementBatcher::FMiddleEllipsisOverflowData::FMiddleEllipsisOverflowData()
```

AST · строки 451–458

```
452 Инициализирует — : SkipIndexStart(INDEX_NONE) , SkipIndexEnd(INDEX_NONE) , LineX(0.f) , LineY(0.f) , EllipsisLineX(0.f) , EllipsisLineY(0.f)
458 Пустое тело функции.
```

<a id="sym-1570553"></a>

## FSlateElementBatcher::CalculateMiddleEllipsisSkipIndexAndOffset

Source/Runtime/SlateCore/Public/Rendering/ElementBatcher.h, строка 469 · prototype

```
void FSlateElementBatcher::CalculateMiddleEllipsisSkipIndexAndOffset(const FShapedTextBuildContext & InContext,ETextOverflowDirection InOverflowDirection,FMiddleEllipsisOverflowData & OutMiddleEllipsisData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567293)

Комментарий исходника

```
Retrieve information for the middle ellipsis, like offset to use and Glyphs to skip
```

<a id="sym-1570554"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 116 · prototype

```
ENUM_CLASS_FLAGS(ESlateDrawEffect)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1570555"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 146 · prototype

```
ENUM_CLASS_FLAGS(ESlateBatchDrawFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1570556"></a>

## FShaderParams::FShaderParams

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 195 · function

```
FShaderParams::FShaderParams()
```

AST · строки 195–199

```
196 Инициализирует — : PixelParams(0, 0, 0, 0) , PixelParams2(0, 0, 0, 0) , PixelParams3(0, 0, 0, 0)
199 Пустое тело функции.
```

<a id="sym-1570557"></a>

## FShaderParams::FShaderParams

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 201 · function

```
FShaderParams::FShaderParams(const FVector4f & InPixelParams,const FVector4f & InPixelParams2=FVector4f (0),const FVector4f & InPixelParams3=FVector4f (0))
```

AST · строки 201–205

```
202 Инициализирует — : PixelParams(InPixelParams) , PixelParams2(InPixelParams2) , PixelParams3(InPixelParams3)
205 Пустое тело функции.
```

<a id="sym-1570558"></a>

## FShaderParams::operator ==

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 207 · function

```
bool FShaderParams::operator ==(const FShaderParams & Other) const
```

AST · строки 207–210

```
209 Возвращает PixelParams == Other.PixelParams && PixelParams2 == Other.PixelParams2 && PixelParams3 == Other.PixelParams3
```

<a id="sym-1570559"></a>

## FShaderParams::MakePixelShaderParams

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 212 · function

```
FShaderParams FShaderParams::MakePixelShaderParams(const FVector4f & PixelShaderParams,const FVector4f & InPixelShaderParams2=FVector4f (0),const FVector4f & InPixelShaderParams3=FVector4f (0))
```

Возвращает результат FShaderParams с аргументами PixelShaderParams, InPixelShaderParams2, InPixelShaderParams3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FShaderParams(PixelShaderParams, InPixelShaderParams2, InPixelShaderParams3)
```

<a id="sym-1570560"></a>

## FSlateVertex::FSlateVertex

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 242 · function

```
FSlateVertex::FSlateVertex()
```

AST · строки 242–243

```
243 Пустое тело функции.
```

<a id="sym-1570561"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 248 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InTexCoord,const FVector2f InTexCoord2,const FColor InColor,const FColor SecondaryColor=FColor ())
```

AST · строки 248–258

```
250 Объявляет — FSlateVertex Vertex;
251 Записывает в Vertex.TexCoords[0] значение InTexCoord.X
252 Записывает в Vertex.TexCoords[1] значение InTexCoord.Y
253 Записывает в Vertex.TexCoords[2] значение InTexCoord2.X
254 Записывает в Vertex.TexCoords[3] значение InTexCoord2.Y
255 Вызывает Vertex.InitCommon<Rounding>(RenderTransform, InLocalPosition, InColor, SecondaryColor)
257 Возвращает Vertex
```

<a id="sym-1570562"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 261 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InTexCoord,const FColor & InColor,const FColor SecondaryColor=FColor ())
```

AST · строки 261–271

```
263 Объявляет — FSlateVertex Vertex;
264 Записывает в Vertex.TexCoords[0] значение InTexCoord.X
265 Записывает в Vertex.TexCoords[1] значение InTexCoord.Y
266 Записывает в Vertex.TexCoords[2] значение 1.0f
267 Записывает в Vertex.TexCoords[3] значение 1.0f
268 Вызывает Vertex.InitCommon<Rounding>(RenderTransform, InLocalPosition, InColor, SecondaryColor)
270 Возвращает Vertex
```

<a id="sym-1570563"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 274 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector4f InTexCoords,const FVector2f InMaterialTexCoords,const FColor InColor,const FColor SecondaryColor=FColor ())
```

AST · строки 274–285

```
276 Объявляет — FSlateVertex Vertex;
277 Записывает в Vertex.TexCoords[0] значение InTexCoords.X
278 Записывает в Vertex.TexCoords[1] значение InTexCoords.Y
279 Записывает в Vertex.TexCoords[2] значение InTexCoords.Z
280 Записывает в Vertex.TexCoords[3] значение InTexCoords.W
281 Записывает в Vertex.MaterialTexCoords значение InMaterialTexCoords
282 Вызывает Vertex.InitCommon<Rounding>(RenderTransform, InLocalPosition, InColor, SecondaryColor)
284 Возвращает Vertex
```

<a id="sym-1570564"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 288 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InLocalSize,float Scale,const FVector4f InTexCoords,const FColor InColor,const FColor SecondaryColor=FColor ())
```

AST · строки 288–311

```
290 Объявляет — FSlateVertex Vertex;
291 Записывает в Vertex.TexCoords[0] значение InTexCoords.X
292 Записывает в Vertex.TexCoords[1] значение InTexCoords.Y
293 Записывает в Vertex.TexCoords[2] значение InTexCoords.Z
294 Записывает в Vertex.TexCoords[3] значение InTexCoords.W
295 Записывает в Vertex.MaterialTexCoords значение FVector2f(InLocalPosition.X / InLocalSize.X, InLocalPosition.Y / InLocalSize.Y)
296 Вызывает Vertex.InitCommon<Rounding>(RenderTransform, InLocalPosition, InColor, SecondaryColor)
298 Объявляет — const int32 PixelSizeX = FMath::RoundToInt(InLocalSize.X * Scale);
299 Объявляет — const int32 PixelSizeY = FMath::RoundToInt(InLocalSize.Y * Scale);
300 Записывает в Vertex.PixelSize[0] значение (uint16)PixelSizeX
301 Записывает в Vertex.PixelSize[1] значение (uint16)PixelSizeY
303 Ветка препроцессора — #if UE_SLATE_VERIFY_PIXELSIZE
304   Вызывает ensureMsgf((int32)Vertex.PixelSize[0] == PixelSizeX, TEXT("Conversion of PixelSizeX is bigger than 16. Cast:%d, int16:%d, int32:%d") , (int32)Vertex.PixelSize[0], Vertex.PixelSize[0], PixelSizeX)
306   Вызывает ensureMsgf((int32)Vertex.PixelSize[1] == PixelSizeY, TEXT("Conversion of PixelSizeY is bigger than 16. Cast:%d, int16:%d, int32:%d") , (int32)Vertex.PixelSize[1], Vertex.PixelSize[1], PixelSizeY)
310 Возвращает Vertex
```

<a id="sym-1570565"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 313 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InTexCoord,const FVector2f InTexCoord2,const FColor InColor,const FColor SecondaryColor=FColor (),const ESlateVertexRounding InRounding=ESlateVertexRounding::Disabled)
```

AST · строки 313–318

```
315 Возвращает InRounding == ESlateVertexRounding::Enabled ? FSlateVertex::Make<ESlateVertexRounding::Enabled>(RenderTransform, InLocalPosition, InTexCoord, InTexCoord2, InColor, SecondaryColor) : FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, InLocalPosition, InTexCoord, InTexCoord2, InColor, SecondaryColor)
```

<a id="sym-1570566"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 321 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InTexCoord,const FColor & InColor,const FColor SecondaryColor=FColor (),const ESlateVertexRounding InRounding=ESlateVertexRounding::Disabled)
```

AST · строки 321–326

```
323 Возвращает InRounding == ESlateVertexRounding::Enabled ? FSlateVertex::Make<ESlateVertexRounding::Enabled>(RenderTransform, InLocalPosition, InTexCoord, InColor, SecondaryColor) : FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, InLocalPosition, InTexCoord, InColor, SecondaryColor)
```

<a id="sym-1570567"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 329 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector4f InTexCoords,const FVector2f InMaterialTexCoords,const FColor InColor,const FColor SecondaryColor=FColor (),const ESlateVertexRounding InRounding=ESlateVertexRounding::Disabled)
```

AST · строки 329–334

```
331 Возвращает InRounding == ESlateVertexRounding::Enabled ? FSlateVertex::Make<ESlateVertexRounding::Enabled>(RenderTransform, InLocalPosition, InTexCoords, InMaterialTexCoords, InColor, SecondaryColor) : FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, InLocalPosition, InTexCoords, InMaterialTexCoords, InColor, SecondaryColor)
```

<a id="sym-1570568"></a>

## FSlateVertex::Make

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 337 · function

```
FSlateVertex FSlateVertex::Make(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FVector2f InLocalSize,float Scale,const FVector4f InTexCoords,const FColor InColor,const FColor SecondaryColor=FColor (),const ESlateVertexRounding InRounding=ESlateVertexRounding::Disabled)
```

AST · строки 337–342

```
339 Возвращает InRounding == ESlateVertexRounding::Enabled ? FSlateVertex::Make<ESlateVertexRounding::Enabled>(RenderTransform, InLocalPosition, InLocalSize, Scale, InTexCoords, InColor, SecondaryColor) : FSlateVertex::Make<ESlateVertexRounding::Disabled>(RenderTransform, InLocalPosition, InLocalSize, Scale, InTexCoords, InColor, SecondaryColor)
```

<a id="sym-1570569"></a>

## FSlateVertex::SetTexCoords

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 344 · function

```
void FSlateVertex::SetTexCoords(const FVector4f InTexCoords)
```

AST · строки 344–350

```
346 Записывает в TexCoords[0] значение InTexCoords.X
347 Записывает в TexCoords[1] значение InTexCoords.Y
348 Записывает в TexCoords[2] значение InTexCoords.Z
349 Записывает в TexCoords[3] значение InTexCoords.W
```

<a id="sym-1570570"></a>

## FSlateVertex::SetPosition

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 352 · function

```
void FSlateVertex::SetPosition(const FVector2f InPosition)
```

Выполняет присваивание Position из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в Position значение InPosition
```

<a id="sym-1570571"></a>

## FSlateVertex::InitCommon

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 360 · function

```
void FSlateVertex::InitCommon(const FSlateRenderTransform & RenderTransform,const FVector2f InLocalPosition,const FColor InColor,const FColor InSecondaryColor)
```

AST · строки 360–372

```
362 Записывает в Position значение TransformPoint(RenderTransform, InLocalPosition)
364 Если ( Rounding == ESlateVertexRounding::Enabled )
366   Записывает в Position.X значение FMath::RoundToFloat(Position.X)
367   Записывает в Position.Y значение FMath::RoundToFloat(Position.Y)
370 Записывает в Color значение InColor
371 Записывает в SecondaryColor значение InSecondaryColor
```

<a id="sym-1570572"></a>

## FShortRect::FShortRect

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 382 · function

```
FShortRect::FShortRect()
```

AST · строки 382–388

```
383 Инициализирует — : Left(0) , Top(0) , Right(0) , Bottom(0)
387 Пустое тело функции.
```

<a id="sym-1570573"></a>

## FShortRect::FShortRect

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 390 · function

```
FShortRect::FShortRect(uint16 InLeft,uint16 InTop,uint16 InRight,uint16 InBottom)
```

AST · строки 390–396

```
391 Инициализирует — : Left(InLeft) , Top(InTop) , Right(InRight) , Bottom(InBottom)
395 Пустое тело функции.
```

<a id="sym-1570574"></a>

## FShortRect::FShortRect

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 398 · function

```
FShortRect::FShortRect(const FSlateRect & Rect)
```

AST · строки 398–404

```
399 Инициализирует — : Left((uint16)FMath::Clamp(Rect.Left, 0.0f, 65535.0f)) , Top((uint16)FMath::Clamp(Rect.Top, 0.0f, 65535.0f)) , Right((uint16)FMath::Clamp(Rect.Right, 0.0f, 65535.0f)) , Bottom((uint16)FMath::Clamp(Rect.Bottom, 0.0f, 65535.0f))
403 Пустое тело функции.
```

<a id="sym-1570575"></a>

## FShortRect::operator ==

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 406 · function

```
bool FShortRect::operator ==(const FShortRect & RHS) const
```

AST · строки 406–406

```
406 Возвращает Left == RHS.Left && Top == RHS.Top && Right == RHS.Right && Bottom == RHS.Bottom
```

<a id="sym-1570576"></a>

## FShortRect::operator !=

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 407 · function

```
bool FShortRect::operator !=(const FShortRect & RHS) const
```

AST · строки 407–407

```
407 Возвращает !(*this == RHS)
```

<a id="sym-1570577"></a>

## FShortRect::DoesIntersect

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 408 · function

```
bool FShortRect::DoesIntersect(const FShortRect & B) const
```

AST · строки 408–415

```
410 Объявляет — const bool bDoNotOverlap = B.Right < Left || Right < B.Left || B.Bottom < Top || Bottom < B.Top;
414 Возвращает ! bDoNotOverlap
```

<a id="sym-1570578"></a>

## FShortRect::DoesIntersect

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 417 · function

```
bool FShortRect::DoesIntersect(const FSlateRect & B) const
```

AST · строки 417–424

```
419 Объявляет — const bool bDoNotOverlap = B.Right < Left || Right < B.Left || B.Bottom < Top || Bottom < B.Top;
423 Возвращает !bDoNotOverlap
```

<a id="sym-1570579"></a>

## FShortRect::GetTopLeft

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 426 · function

```
FVector2f FShortRect::GetTopLeft() const
```

Возвращает результат FVector2f с аргументами Left, Top. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает FVector2f(Left, Top)
```

<a id="sym-1570580"></a>

## FShortRect::GetBottomRight

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 427 · function

```
FVector2f FShortRect::GetBottomRight() const
```

Возвращает результат FVector2f с аргументами Right, Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает FVector2f(Right, Bottom)
```

<a id="sym-1570581"></a>

## UE::Slate::MakeTupleIndiciesInner

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 441 · function

```
auto UE::Slate::MakeTupleIndiciesInner(std::integer_sequence<IndexType,Indices...>)
```

AST · строки 441–444

```
443 Возвращает MakeTuple<IndexType>(Indices...)
```

<a id="sym-1570582"></a>

## UE::Slate::MakeTupleIndicies

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 447 · function

```
auto UE::Slate::MakeTupleIndicies()
```

Возвращает результат MakeTupleIndiciesInner с аргументами Indices{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает MakeTupleIndiciesInner(Indices{})
```

<a id="sym-1570583"></a>

## UE::Slate::FPaintScope::~FPaintScope

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 479 · prototype

```
UE::Slate::FPaintScope::~FPaintScope()
```

Явное объявление · строки 479–479

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570584"></a>

## ISlateViewport::~ISlateViewport

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 489 · prototype

```
ISlateViewport::~ISlateViewport()
```

Явное объявление · строки 489–489

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570585"></a>

## ISlateViewport::OnDrawViewport

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 499 · function

```
void ISlateViewport::OnDrawViewport(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,class FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-1570586"></a>

## ISlateViewport::Paint

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 505 · function

```
TUniquePtr<UE::Slate::FPaintScope> ISlateViewport::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 505–508

```
507 Возвращает nullptr
```

<a id="sym-1570587"></a>

## ISlateViewport::GetSize

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 513 · prototype

```
FIntPoint ISlateViewport::GetSize() const
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570588"></a>

## ISlateViewport::GetViewportRenderTargetTexture

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 518 · prototype

```
class:FSlateShaderResource * ISlateViewport::GetViewportRenderTargetTexture() const
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570589"></a>

## ISlateViewport::GetSceneTargetFormat

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 523 · function

```
EPixelFormat ISlateViewport::GetSceneTargetFormat() const
```

AST · строки 523–523

```
523 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-1570590"></a>

## ISlateViewport::IsViewportTextureAlphaOnly

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 528 · function

```
bool ISlateViewport::IsViewportTextureAlphaOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 528–531

```
530 Возвращает false
```

<a id="sym-1570591"></a>

## ISlateViewport::IsStereoscopic3D

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 536 · function

```
bool ISlateViewport::IsStereoscopic3D() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 536–539

```
538 Возвращает false
```

<a id="sym-1570592"></a>

## ISlateViewport::IsCameraCut

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 544 · function

```
bool ISlateViewport::IsCameraCut() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–547

```
546 Возвращает false
```

<a id="sym-1570593"></a>

## ISlateViewport::UseSeparateRenderTarget

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 553 · function

```
bool ISlateViewport::UseSeparateRenderTarget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 553–556

```
555 Возвращает false
```

<a id="sym-1570594"></a>

## ISlateViewport::GetViewportDynamicRange

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 561 · function

```
ESlateViewportDynamicRange ISlateViewport::GetViewportDynamicRange() const
```

AST · строки 561–564

```
563 Возвращает ESlateViewportDynamicRange::SDR
```

<a id="sym-1570595"></a>

## ISlateViewport::Tick

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 569 · function

```
void ISlateViewport::Tick(const FGeometry & AllottedGeometry,double InCurrentTime,float DeltaTime)
```

AST · строки 569–571

```
570 Пустое тело функции.
```

<a id="sym-1570596"></a>

## ISlateViewport::RequiresVsync

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 576 · prototype

```
bool ISlateViewport::RequiresVsync() const
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570597"></a>

## ISlateViewport::AllowScaling

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 581 · function

```
bool ISlateViewport::AllowScaling() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 581–584

```
583 Возвращает true
```

<a id="sym-1570598"></a>

## ISlateViewport::OnCursorQuery

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 591 · function

```
FCursorReply ISlateViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1570599"></a>

## ISlateViewport::OnMapCursor

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 601 · function

```
TOptional<TSharedRef<SWidget>> ISlateViewport::OnMapCursor(const FCursorReply & CursorReply)
```

AST · строки 601–604

```
603 Возвращает TOptional<TSharedRef<SWidget>>()
```

<a id="sym-1570600"></a>

## ISlateViewport::IsSoftwareCursorVisible

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 609 · function

```
bool ISlateViewport::IsSoftwareCursorVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 609–612

```
611 Возвращает false
```

<a id="sym-1570601"></a>

## ISlateViewport::GetSoftwareCursorPosition

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 617 · function

```
FVector2D ISlateViewport::GetSoftwareCursorPosition() const
```

AST · строки 617–620

```
619 Возвращает FVector2D::ZeroVector
```

<a id="sym-1570602"></a>

## ISlateViewport::OnMouseButtonDown

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 630 · function

```
FReply ISlateViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает FReply::Unhandled()
```

<a id="sym-1570603"></a>

## ISlateViewport::OnMouseButtonUp

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 643 · function

```
FReply ISlateViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает FReply::Unhandled()
```

<a id="sym-1570604"></a>

## ISlateViewport::OnMouseEnter

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 649 · function

```
void ISlateViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 649–652

```
650 Пустое тело функции.
```

<a id="sym-1570605"></a>

## ISlateViewport::OnMouseLeave

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 654 · function

```
void ISlateViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 654–657

```
655 Пустое тело функции.
```

<a id="sym-1570606"></a>

## ISlateViewport::OnMouseMove

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 667 · function

```
FReply ISlateViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает FReply::Unhandled()
```

<a id="sym-1570607"></a>

## ISlateViewport::OnMouseWheel

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 680 · function

```
FReply ISlateViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает FReply::Unhandled()
```

<a id="sym-1570608"></a>

## ISlateViewport::OnMouseButtonDoubleClick

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 693 · function

```
FReply ISlateViewport::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает FReply::Unhandled()
```

<a id="sym-1570609"></a>

## ISlateViewport::OnKeyDown

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 706 · function

```
FReply ISlateViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает FReply::Unhandled()
```

<a id="sym-1570610"></a>

## ISlateViewport::OnKeyUp

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 719 · function

```
FReply ISlateViewport::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–722

```
721 Возвращает FReply::Unhandled()
```

<a id="sym-1570611"></a>

## ISlateViewport::OnAnalogValueChanged

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 731 · function

```
FReply ISlateViewport::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает FReply::Unhandled()
```

<a id="sym-1570612"></a>

## ISlateViewport::OnKeyChar

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 744 · function

```
FReply ISlateViewport::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает FReply::Unhandled()
```

<a id="sym-1570613"></a>

## ISlateViewport::OnFocusReceived

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 754 · function

```
FReply ISlateViewport::OnFocusReceived(const FFocusEvent & InFocusEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает FReply::Unhandled()
```

<a id="sym-1570614"></a>

## ISlateViewport::OnTouchStarted

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 764 · function

```
FReply ISlateViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает FReply::Unhandled()
```

<a id="sym-1570615"></a>

## ISlateViewport::OnTouchMoved

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 774 · function

```
FReply ISlateViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает FReply::Unhandled()
```

<a id="sym-1570616"></a>

## ISlateViewport::OnTouchEnded

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 784 · function

```
FReply ISlateViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–787

```
786 Возвращает FReply::Unhandled()
```

<a id="sym-1570617"></a>

## ISlateViewport::OnTouchForceChanged

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 794 · function

```
FReply ISlateViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает FReply::Unhandled()
```

<a id="sym-1570618"></a>

## ISlateViewport::OnTouchFirstMove

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 804 · function

```
FReply ISlateViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает FReply::Unhandled()
```

<a id="sym-1570619"></a>

## ISlateViewport::OnTouchGesture

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 814 · function

```
FReply ISlateViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & InGestureEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–817

```
816 Возвращает FReply::Unhandled()
```

<a id="sym-1570620"></a>

## ISlateViewport::OnMotionDetected

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 825 · function

```
FReply ISlateViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает FReply::Unhandled()
```

<a id="sym-1570621"></a>

## ISlateViewport::OnQueryShowFocus

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 835 · function

```
TOptional<bool> ISlateViewport::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 835–838

```
837 Возвращает TOptional<bool>()
```

<a id="sym-1570622"></a>

## ISlateViewport::OnFinishedPointerInput

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 843 · function

```
void ISlateViewport::OnFinishedPointerInput()
```

AST · строки 843–845

```
844 Пустое тело функции.
```

<a id="sym-1570623"></a>

## ISlateViewport::OnQueryPopupMethod

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 852 · function

```
FPopupMethodReply ISlateViewport::OnQueryPopupMethod() const
```

Возвращает результат FPopupMethodReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает FPopupMethodReply::Unhandled()
```

<a id="sym-1570624"></a>

## ISlateViewport::OnNavigation

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 863 · function

```
FNavigationReply ISlateViewport::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

Возвращает результат FNavigationReply::Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает FNavigationReply::Stop()
```

<a id="sym-1570625"></a>

## ISlateViewport::HandleNavigation

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 875 · function

```
bool ISlateViewport::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 875–878

```
877 Возвращает false
```

<a id="sym-1570626"></a>

## ISlateViewport::OnFocusLost

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 885 · function

```
void ISlateViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 885–887

```
886 Пустое тело функции.
```

<a id="sym-1570627"></a>

## ISlateViewport::OnRequestWindowClose

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 898 · function

```
FReply ISlateViewport::OnRequestWindowClose()
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает FReply::Unhandled()
```

<a id="sym-1570628"></a>

## ISlateViewport::OnViewportClosed

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 906 · function

```
void ISlateViewport::OnViewportClosed()
```

AST · строки 906–908

```
907 Пустое тело функции.
```

<a id="sym-1570629"></a>

## ISlateViewport::GetWidget

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 913 · function

```
TWeakPtr<SWidget> ISlateViewport::GetWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 913–916

```
915 Возвращает nullptr
```

<a id="sym-1570630"></a>

## ISlateViewport::OnViewportActivated

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 921 · function

```
FReply ISlateViewport::OnViewportActivated(const FWindowActivateEvent & InActivateEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает FReply::Unhandled()
```

<a id="sym-1570631"></a>

## ISlateViewport::OnViewportDeactivated

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 929 · function

```
void ISlateViewport::OnViewportDeactivated(const FWindowActivateEvent & InActivateEvent)
```

AST · строки 929–931

```
930 Пустое тело функции.
```

<a id="sym-1570632"></a>

## ICustomSlateElement::~ICustomSlateElement

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 940 · prototype

```
ICustomSlateElement::~ICustomSlateElement()
```

Явное объявление · строки 940–940

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570633"></a>

## ICustomSlateElement::PostCustomElementAdded

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 943 · function

```
void ICustomSlateElement::PostCustomElementAdded(FSlateElementBatcher & ElementBatcher) const
```

AST · строки 943–943

```
943 Пустое тело функции.
```

<a id="sym-1570634"></a>

## ICustomSlateElement::Draw_RenderThread

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 958 · function

```
void ICustomSlateElement::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

Границы Ctags · строки 958–958

```
958 Пустое тело функции.
```

<a id="sym-1570635"></a>

## ICustomSlateElement::DrawRenderThread

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 975 · function

```
void ICustomSlateElement::DrawRenderThread(FRHICommandListImmediate & RHICmdList,const void * RenderTarget)
```

AST · строки 975–975

```
975 Пустое тело функции.
```

<a id="sym-1570636"></a>

## ICustomSlateElement::Draw_RenderThread

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 979 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void ICustomSlateElement::Draw_RenderThread(FRHICommandListImmediate & RHICmdList,const void * RenderTarget,const FSlateCustomDrawParams & Params)
```

AST · строки 979–979

```
979 Пустое тело функции.
```

<a id="sym-1570637"></a>

## ICustomSlateElement::UsesAdditionalRHIParams

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 983 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool ICustomSlateElement::UsesAdditionalRHIParams() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 983–983

```
983 Возвращает false
```

<a id="sym-1570638"></a>

## ISlateUpdatableInstanceBufferRenderProxy::~ISlateUpdatableInstanceBufferRenderProxy

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 994 · prototype

```
ISlateUpdatableInstanceBufferRenderProxy::~ISlateUpdatableInstanceBufferRenderProxy()
```

Явное объявление · строки 994–994

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570639"></a>

## ISlateUpdatableInstanceBufferRenderProxy::GetRHI

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 997 · prototype

```
FRHIBuffer * ISlateUpdatableInstanceBufferRenderProxy::GetRHI() const
```

Явное объявление · строки 997–997

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570640"></a>

## ISlateUpdatableInstanceBufferRenderProxy::BindStreamSource

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 1000 · function

```
void ISlateUpdatableInstanceBufferRenderProxy::BindStreamSource(class FRHICommandList & RHICmdList,int32 StreamIndex,uint32 InstanceOffset)
```

AST · строки 1000–1000

```
1000 Пустое тело функции.
```

<a id="sym-1570641"></a>

## ISlateUpdatableInstanceBuffer::~ISlateUpdatableInstanceBuffer

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 1011 · prototype

```
ISlateUpdatableInstanceBuffer::~ISlateUpdatableInstanceBuffer()
```

Явное объявление · строки 1011–1011

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570642"></a>

## ISlateUpdatableInstanceBuffer::GetNumInstances

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 1015 · prototype

```
uint32 ISlateUpdatableInstanceBuffer::GetNumInstances() const
```

Явное объявление · строки 1015–1015

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570643"></a>

## ISlateUpdatableInstanceBuffer::GetRenderProxy

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 1018 · prototype

```
ISlateUpdatableInstanceBufferRenderProxy * ISlateUpdatableInstanceBuffer::GetRenderProxy() const
```

Явное объявление · строки 1018–1018

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570644"></a>

## ISlateUpdatableInstanceBuffer::Update

Source/Runtime/SlateCore/Public/Rendering/RenderingCommon.h, строка 1021 · prototype

```
void ISlateUpdatableInstanceBuffer::Update(FSlateInstanceBufferData & Data)
```

Явное объявление · строки 1021–1021

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570645"></a>

## FSlateRenderingPolicy::FSlateRenderingPolicy

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 27 · function

```
FSlateRenderingPolicy::FSlateRenderingPolicy(const TSharedRef<class FSlateFontServices> & InFontServices,float InPixelCenterOffset)
```

AST · строки 27–30

```
28 Инициализирует — : FontServices(InFontServices) , PixelCenterOffset(InPixelCenterOffset)
30 Пустое тело функции.
```

<a id="sym-1570646"></a>

## FSlateRenderingPolicy::~FSlateRenderingPolicy

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 33 · prototype

```
FSlateRenderingPolicy::~FSlateRenderingPolicy()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570647"></a>

## FSlateRenderingPolicy::GetFontCache

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 35 · prototype

```
TSharedRef<class FSlateFontCache> FSlateRenderingPolicy::GetFontCache() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567297)

<a id="sym-1570648"></a>

## FSlateRenderingPolicy::GetFontServices

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 36 · prototype

```
TSharedRef<class FSlateFontServices> FSlateRenderingPolicy::GetFontServices() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567298)

<a id="sym-1570649"></a>

## FSlateRenderingPolicy::GetResourceManager

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 38 · prototype

```
TSharedRef<class FSlateShaderResourceManager> FSlateRenderingPolicy::GetResourceManager() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570650"></a>

## FSlateRenderingPolicy::IsVertexColorInLinearSpace

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 40 · prototype

```
bool FSlateRenderingPolicy::IsVertexColorInLinearSpace() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570651"></a>

## FSlateRenderingPolicy::GetPixelCenterOffset

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 42 · function

```
float FSlateRenderingPolicy::GetPixelCenterOffset() const
```

AST · строки 42–45

```
44 Возвращает PixelCenterOffset
```

<a id="sym-1570652"></a>

## FSlateRenderingPolicy::AddSceneAt

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 48 · function

```
void FSlateRenderingPolicy::AddSceneAt(FSceneInterface * Scene,int32 Index)
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1570653"></a>

## FSlateRenderingPolicy::ClearScenes

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 49 · function

```
void FSlateRenderingPolicy::ClearScenes()
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1570654"></a>

## FSlateRenderingPolicy::FSlateRenderingPolicy

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 53 · prototype

```
FSlateRenderingPolicy::FSlateRenderingPolicy(const FSlateRenderingPolicy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570655"></a>

## FSlateRenderingPolicy::operator =

Source/Runtime/SlateCore/Public/Rendering/RenderingPolicy.h, строка 54 · prototype

```
FSlateRenderingPolicy & FSlateRenderingPolicy::operator =(const FSlateRenderingPolicy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570656"></a>

## FNewTextureInfo::FNewTextureInfo

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 23 · function

```
FNewTextureInfo::FNewTextureInfo()
```

AST · строки 23–28

```
24 Инициализирует — : bShouldAtlas(true) , bSrgb(true)
26 Пустое тело функции.
```

<a id="sym-1570657"></a>

## FCompareFNewTextureInfoByTextureSize::operator ()

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 33 · function

```
bool FCompareFNewTextureInfoByTextureSize::operator ()(const FNewTextureInfo & A,const FNewTextureInfo & B) const
```

AST · строки 33–36

```
35 Возвращает (B.TextureData->GetWidth()+B.TextureData->GetHeight()) < (A.TextureData->GetWidth()+A.TextureData->GetHeight())
```

<a id="sym-1570658"></a>

## FSlateShaderResourceManager::FSlateShaderResourceManager

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 46 · prototype

```
FSlateShaderResourceManager::FSlateShaderResourceManager()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567303)

<a id="sym-1570659"></a>

## FSlateShaderResourceManager::~FSlateShaderResourceManager

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 47 · prototype

```
FSlateShaderResourceManager::~FSlateShaderResourceManager()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567304)

<a id="sym-1570660"></a>

## FSlateShaderResourceManager::GetShaderResource

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 52 · prototype

```
FSlateShaderResourceProxy * FSlateShaderResourceManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570661"></a>

## FSlateShaderResourceManager::GetResourceHandle

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 65 · prototype

```
FSlateResourceHandle FSlateShaderResourceManager::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567305)

Комментарий исходника

```
Creates a handle to a Slate resource
A handle is used as fast path for looking up a rendering resource for a given brush when adding Slate draw elements
This can be cached and stored safely in code.  It will become invalid when a resource is destroyed
It is expensive to create a resource so do not do it in time sensitive areas

@param	Brush		The brush to get a rendering resource handle 
@param	LocalSize	The unscaled size of the draw element using this brush.  This size is used to rescale vector graphics only
@param	DrawScale	The scale of the draw element using this brush.  This scale is used to rescale vector graphics only
@return	The created resource handle.
```

<a id="sym-1570662"></a>

## FSlateShaderResourceManager::GetResourceHandle

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 66 · prototype

```
FSlateResourceHandle FSlateShaderResourceManager::GetResourceHandle(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567306)

<a id="sym-1570663"></a>

## FSlateShaderResourceManager::GetFontShaderResource

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 68 · function

```
FSlateShaderResource * FSlateShaderResourceManager::GetFontShaderResource(int32 InTextureAtlasIndex,FSlateShaderResource * FontTextureAtlas,const class UObject * FontMaterial)
```

AST · строки 68–68

```
68 Возвращает FontTextureAtlas
```

<a id="sym-1570664"></a>

## FSlateShaderResourceManager::GetTextureAtlasProvider

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 73 · prototype

```
ISlateAtlasProvider * FSlateShaderResourceManager::GetTextureAtlasProvider()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570665"></a>

## FSlateShaderResourceManager::ClearTextureMap

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 77 · function

```
void FSlateShaderResourceManager::ClearTextureMap()
```

AST · строки 77–88

```
80 Цикл — for( TMap<FName,FSlateShaderResourceProxy*>::TIterator It(ResourceMap); It; ++It )
82   Операция — delete It.Value()
84 Вызывает ResourceMap.Empty()
85 Ветка препроцессора — #if WITH_ATLAS_DEBUGGING
86   Вызывает AtlasDebugData.Empty()
```

<a id="sym-1570666"></a>

## FSlateShaderResourceManager::GetResourcePath

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 90 · function

```
FString FSlateShaderResourceManager::GetResourcePath(const FSlateBrush & InBrush) const
```

AST · строки 90–94

```
93 Возвращает InBrush.GetResourceName().ToString()
```

<a id="sym-1570667"></a>

## FSlateShaderResourceManager::FSlateShaderResourceManager

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 104 · prototype

```
FSlateShaderResourceManager::FSlateShaderResourceManager(const FSlateShaderResourceManager &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1570668"></a>

## FSlateShaderResourceManager::operator =

Source/Runtime/SlateCore/Public/Rendering/ShaderResourceManager.h, строка 105 · prototype

```
FSlateShaderResourceManager & FSlateShaderResourceManager::operator =(const FSlateShaderResourceManager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570669"></a>

## FSlateDrawBuffer::FSlateDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 23 · prototype

```
FSlateDrawBuffer::FSlateDrawBuffer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567307)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1570670"></a>

## FSlateDrawBuffer::~FSlateDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 24 · prototype

```
FSlateDrawBuffer::~FSlateDrawBuffer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567308)

<a id="sym-1570671"></a>

## FSlateDrawBuffer::ClearBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 27 · prototype

```
void FSlateDrawBuffer::ClearBuffer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567315)

Комментарий исходника

```
Removes all data from the buffer.
```

<a id="sym-1570672"></a>

## FSlateDrawBuffer::UpdateResourceVersion

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 30 · prototype

```
void FSlateDrawBuffer::UpdateResourceVersion(uint32 NewResourceVersion)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567316)

Комментарий исходника

```
Updates renderer resource version to allow the draw buffer to clean up cached resources
```

<a id="sym-1570673"></a>

## FSlateDrawBuffer::AddWindowElementList

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 37 · prototype

```
FSlateWindowElementList & FSlateDrawBuffer::AddWindowElementList(TSharedRef<SWindow> ForWindow)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567309)

Комментарий исходника

```
Creates a new FSlateWindowElementList and returns a reference to it so it can have draw elements added to it

@param ForWindow    The window for which we are creating a list of paint elements.
```

<a id="sym-1570674"></a>

## FSlateDrawBuffer::RemoveUnusedWindowElement

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 40 · prototype

```
void FSlateDrawBuffer::RemoveUnusedWindowElement(const TArray<SWindow * > & AllWindows)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567310)

Комментарий исходника

```
Removes any window from the draw buffer that's not in this list or whose window has become invalid.
```

<a id="sym-1570675"></a>

## FSlateDrawBuffer::GetWindowElementLists

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 45 · function

```
const TArray<TSharedRef<FSlateWindowElementList>> & FSlateDrawBuffer::GetWindowElementLists()
```

Границы Ctags · строки 45–48

```
47 Возвращает WindowElementLists
```

<a id="sym-1570676"></a>

## FSlateDrawBuffer::Lock

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 56 · prototype

```
bool FSlateDrawBuffer::Lock()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567311)

Комментарий исходника

```
Locks the draw buffer.  Indicates that the viewport is in use.

@return true if the buffer could be locked.  False otherwise.
@see Unlock
```

<a id="sym-1570677"></a>

## FSlateDrawBuffer::Unlock

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 63 · prototype

```
void FSlateDrawBuffer::Unlock(const UE::Tasks::FTask & PrerequisiteTask)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567312)

Комментарий исходника

```
Unlocks the buffer.  Indicates that the buffer is free.

@see Lock
```

<a id="sym-1570678"></a>

## FSlateDrawBuffer::Unlock

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 65 · function

```
void FSlateDrawBuffer::Unlock()
```

Передаёт управление Unlock с аргументами UE::Tasks::FTask{}. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Unlock(UE::Tasks::FTask{})
```

<a id="sym-1570679"></a>

## FSlateDrawBuffer::IsLocked

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 71 · function

```
bool FSlateDrawBuffer::IsLocked() const
```

AST · строки 71–74

```
73 Возвращает bIsLocked
```

<a id="sym-1570680"></a>

## FSlateDrawBuffer::AddReferencedObjects

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 77 · prototype

```
void FSlateDrawBuffer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567314)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-1570681"></a>

## FSlateDrawBuffer::GetReferencerName

Source/Runtime/SlateCore/Public/Rendering/SlateDrawBuffer.h, строка 78 · function

```
FString FSlateDrawBuffer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSlateDrawBuffer for Uncached Elements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TEXT("FSlateDrawBuffer for Uncached Elements")
```

<a id="sym-1570682"></a>

## FSlateLayoutTransform::FSlateLayoutTransform

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 22 · function

```
FSlateLayoutTransform::FSlateLayoutTransform(float InScale=1.0f)
```

AST · строки 22–26

```
23 Инициализирует — : Scale(InScale) , Translation(FVector2f(ForceInit))
25 Пустое тело функции.
```

<a id="sym-1570683"></a>

## FSlateLayoutTransform::FSlateLayoutTransform

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 29 · function

```
FSlateLayoutTransform::FSlateLayoutTransform(float InScale,const UE::Slate::FDeprecateVector2DParameter & InTranslation)
```

AST · строки 29–33

```
30 Инициализирует — : Scale(InScale) , Translation(FVector2f(InTranslation))
32 Пустое тело функции.
```

<a id="sym-1570684"></a>

## FSlateLayoutTransform::FSlateLayoutTransform

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 35 · function

```
FSlateLayoutTransform::FSlateLayoutTransform(const UE::Slate::FDeprecateVector2DParameter & InTranslation)
```

AST · строки 35–39

```
36 Инициализирует — :Scale(1.0f) ,Translation(FVector2f(InTranslation))
38 Пустое тело функции.
```

<a id="sym-1570685"></a>

## FSlateLayoutTransform::GetTranslation

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 42 · function

```
UE::Slate::FDeprecateVector2DResult FSlateLayoutTransform::GetTranslation() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UE::Slate::FDeprecateVector2DResult(Translation)
```

<a id="sym-1570686"></a>

## FSlateLayoutTransform::GetScale

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 48 · function

```
float FSlateLayoutTransform::GetScale() const
```

AST · строки 48–51

```
50 Возвращает Scale
```

<a id="sym-1570687"></a>

## FSlateLayoutTransform::ToMatrix

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 54 · function

```
FMatrix FSlateLayoutTransform::ToMatrix() const
```

AST · строки 54–59

```
56 Объявляет — FMatrix Matrix = FScaleMatrix(GetScale());
57 Вызывает Matrix.SetOrigin(FVector(FVector2d(Translation), 0.0f))
58 Возвращает Matrix
```

<a id="sym-1570688"></a>

## FSlateLayoutTransform::TransformPoint

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 61 · function

```
UE::Slate::FDeprecateVector2DResult FSlateLayoutTransform::TransformPoint(const UE::Slate::FDeprecateVector2DParameter & Point) const
```

AST · строки 61–64

```
63 Возвращает UE::Slate::FDeprecateVector2DResult(::TransformPoint(Translation, ::TransformPoint(Scale, FVector2f(Point))))
```

<a id="sym-1570689"></a>

## FSlateLayoutTransform::TransformVector

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 66 · function

```
UE::Slate::FDeprecateVector2DResult FSlateLayoutTransform::TransformVector(const UE::Slate::FDeprecateVector2DParameter & Vector) const
```

AST · строки 66–69

```
68 Возвращает UE::Slate::FDeprecateVector2DResult(::TransformVector(Translation, ::TransformVector(Scale, FVector2f(Vector))))
```

<a id="sym-1570690"></a>

## FSlateLayoutTransform::Concatenate

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 78 · function

```
FSlateLayoutTransform FSlateLayoutTransform::Concatenate(const FSlateLayoutTransform & RHS) const
```

AST · строки 78–83

```
82 Возвращает FSlateLayoutTransform(::Concatenate(Scale, RHS.Scale), RHS.TransformPoint(Translation))
```

<a id="sym-1570691"></a>

## FSlateLayoutTransform::Inverse

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 86 · function

```
FSlateLayoutTransform FSlateLayoutTransform::Inverse() const
```

AST · строки 86–89

```
88 Возвращает FSlateLayoutTransform(::Inverse(Scale), ::Inverse(Translation) * ::Inverse(Scale))
```

<a id="sym-1570692"></a>

## FSlateLayoutTransform::operator ==

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 92 · function

```
bool FSlateLayoutTransform::operator ==(const FSlateLayoutTransform & Other) const
```

AST · строки 92–95

```
94 Возвращает Scale == Other.Scale && Translation == Other.Translation
```

<a id="sym-1570693"></a>

## FSlateLayoutTransform::operator !=

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 98 · function

```
bool FSlateLayoutTransform::operator !=(const FSlateLayoutTransform & Other) const
```

AST · строки 98–101

```
100 Возвращает !operator==(Other)
```

<a id="sym-1570694"></a>

## Concatenate

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 110 · function

```
FSlateLayoutTransform Concatenate(float Scale,const UE::Math::TVector2<T> & Translation)
```

Возвращает результат FSlateLayoutTransform с аргументами Scale, Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FSlateLayoutTransform(Scale, Translation)
```

<a id="sym-1570695"></a>

## Concatenate

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 116 · function

```
FSlateLayoutTransform Concatenate(double Scale,const UE::Math::TVector2<T> & Translation)
```

AST · строки 116–119

```
118 Возвращает FSlateLayoutTransform((float)Scale, Translation)
```

<a id="sym-1570696"></a>

## Concatenate

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 123 · function

```
FSlateLayoutTransform Concatenate(const UE::Math::TVector2<T> & Translation,float Scale)
```

AST · строки 123–126

```
125 Возвращает FSlateLayoutTransform(Scale, TransformPoint(Scale, Translation))
```

<a id="sym-1570697"></a>

## Concatenate

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 129 · function

```
FSlateLayoutTransform Concatenate(const UE::Math::TVector2<T> & Translation,double Scale)
```

AST · строки 129–132

```
131 Возвращает FSlateLayoutTransform((float)Scale, TransformPoint(Scale, Translation))
```

<a id="sym-1570698"></a>

## TransformConverter::Convert

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 159 · function

```
TTransform2<float> TransformConverter::Convert(const FSlateLayoutTransform & Transform)
```

Границы Ctags · строки 159–162

```
161 Возвращает TTransform2<float>(TScale2<float>((float)Transform.GetScale()), Transform.GetTranslation())
```

<a id="sym-1570699"></a>

## TransformConverter::Convert

Source/Runtime/SlateCore/Public/Rendering/SlateLayoutTransform.h, строка 164 · function

```
TTransform2<double> TransformConverter::Convert(const FSlateLayoutTransform & Transform)
```

Границы Ctags · строки 164–167

```
166 Возвращает TTransform2<double>(TScale2<double>(Transform.GetScale()), UE::Math::TVector2<double>(UE::Slate::CastToVector2f(Transform.GetTranslation())))
```

<a id="sym-1570700"></a>

## FSlateObjectReferenceCollector::FSlateObjectReferenceCollector

Source/Runtime/SlateCore/Public/Rendering/SlateObjectReferenceCollector.h, строка 17 · function

```
FSlateObjectReferenceCollector::FSlateObjectReferenceCollector(TArray<UObject * > & InReferencedSet)
```

AST · строки 17–20

```
18 Инициализирует — : ReferencedObjects(InReferencedSet)
19 Пустое тело функции.
```

<a id="sym-1570701"></a>

## FSlateObjectReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/SlateCore/Public/Rendering/SlateObjectReferenceCollector.h, строка 22 · function

```
bool FSlateObjectReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-1570702"></a>

## FSlateObjectReferenceCollector::IsIgnoringTransient

Source/Runtime/SlateCore/Public/Rendering/SlateObjectReferenceCollector.h, строка 27 · function

```
bool FSlateObjectReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1570703"></a>

## FSlateObjectReferenceCollector::HandleObjectReference

Source/Runtime/SlateCore/Public/Rendering/SlateObjectReferenceCollector.h, строка 32 · function

```
void FSlateObjectReferenceCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 32–38

```
34 Если (InObject)
36   Вызывает ReferencedObjects.Add(InObject)
```

<a id="sym-1570704"></a>

## FSlateRenderBatchParams::IsBatchableWith

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 30 · function

```
bool FSlateRenderBatchParams::IsBatchableWith(const FSlateRenderBatchParams & Other) const
```

AST · строки 30–41

```
32 Возвращает Layer == Other.Layer && ShaderParams == Other.ShaderParams && Resource == Other.Resource && PrimitiveType == Other.PrimitiveType && ShaderType == Other.ShaderType && DrawEffects == Other.DrawEffects && DrawFlags == Other.DrawFlags && SceneIndex == Other.SceneIndex && ClippingState == Other.ClippingState
```

<a id="sym-1570705"></a>

## FSlateRenderBatch::FSlateRenderBatch

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 47 · prototype

```
FSlateRenderBatch::FSlateRenderBatch(int32 InLayer,const FShaderParams & InShaderParams,const FSlateShaderResource * InResource,ESlateDrawPrimitive InPrimitiveType,ESlateShader InShaderType,ESlateDrawEffect InDrawEffects,ESlateBatchDrawFlag InDrawFlags,int8 InSceneIndex,FSlateVertexArray * InSourceVertArray,FSlateIndexArray * InSourceIndexArray,int32 InVertexOffset,int32 InIndexOffset)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567317)

<a id="sym-1570706"></a>

## FSlateRenderBatch::ReserveVertices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 61 · function

```
void FSlateRenderBatch::ReserveVertices(uint32 Num)
```

AST · строки 61–64

```
63 Вызывает SourceVertices->Reserve(SourceVertices->Num() + Num)
```

<a id="sym-1570707"></a>

## FSlateRenderBatch::ReserveIndices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 66 · function

```
void FSlateRenderBatch::ReserveIndices(uint32 Num)
```

AST · строки 66–69

```
68 Вызывает SourceIndices->Reserve(SourceIndices->Num() + Num)
```

<a id="sym-1570708"></a>

## FSlateRenderBatch::AddVertex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 71 · function

```
void FSlateRenderBatch::AddVertex(FSlateVertex && Vertex)
```

AST · строки 71–76

```
73 Объявляет — const int32 Index = SourceVertices->AddUninitialized(1);
74 Операция — new(SourceVertices->GetData()+Index) FSlateVertex(Forward<FSlateVertex>(Vertex))
75 Операция — ++NumVertices
```

<a id="sym-1570709"></a>

## FSlateRenderBatch::AddIndex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 78 · function

```
void FSlateRenderBatch::AddIndex(SlateIndex Index)
```

AST · строки 78–82

```
80 Вызывает SourceIndices->Add(Index)
81 Операция — ++NumIndices
```

<a id="sym-1570710"></a>

## FSlateRenderBatch::EmplaceVertex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 84 · function

```
void FSlateRenderBatch::EmplaceVertex(FSlateVertex && Vertex)
```

AST · строки 84–88

```
86 Вызывает SourceVertices->Emplace(Vertex)
87 Операция — ++NumVertices
```

<a id="sym-1570711"></a>

## FSlateRenderBatch::EmplaceIndex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 90 · function

```
void FSlateRenderBatch::EmplaceIndex(SlateIndex Index)
```

AST · строки 90–94

```
92 Вызывает SourceIndices->Emplace(Index)
93 Операция — ++NumIndices
```

<a id="sym-1570712"></a>

## FSlateRenderBatch::AddVertices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 96 · function

```
void FSlateRenderBatch::AddVertices(const TArray<FSlateVertex> & InVertices)
```

AST · строки 96–100

```
98 Вызывает SourceVertices->Append(InVertices)
99 Обновляет NumVertices операцией += с InVertices.Num()
```

<a id="sym-1570713"></a>

## FSlateRenderBatch::AddIndices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 102 · function

```
void FSlateRenderBatch::AddIndices(const TArray<SlateIndex> & InIndices)
```

AST · строки 102–106

```
104 Вызывает SourceIndices->Append(InIndices)
105 Обновляет NumIndices операцией += с InIndices.Num()
```

<a id="sym-1570714"></a>

## FSlateRenderBatch::AddVertices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 108 · function

```
void FSlateRenderBatch::AddVertices(TArray<FSlateVertex> && InVertices)
```

AST · строки 108–112

```
110 Вызывает SourceVertices->Append(InVertices)
111 Обновляет NumVertices операцией += с InVertices.Num()
```

<a id="sym-1570715"></a>

## FSlateRenderBatch::AddIndices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 114 · function

```
void FSlateRenderBatch::AddIndices(TArray<SlateIndex> && InIndices)
```

AST · строки 114–118

```
116 Вызывает SourceIndices->Append(InIndices)
117 Обновляет NumIndices операцией += с InIndices.Num()
```

<a id="sym-1570716"></a>

## FSlateRenderBatch::GetNumVertices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 120 · function

```
uint32 FSlateRenderBatch::GetNumVertices() const
```

AST · строки 120–123

```
122 Возвращает NumVertices
```

<a id="sym-1570717"></a>

## FSlateRenderBatch::GetNumIndices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 125 · function

```
uint32 FSlateRenderBatch::GetNumIndices() const
```

AST · строки 125–128

```
127 Возвращает NumIndices
```

<a id="sym-1570718"></a>

## FSlateRenderBatch::GetVertexOffset

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 130 · function

```
uint32 FSlateRenderBatch::GetVertexOffset() const
```

AST · строки 130–133

```
132 Возвращает VertexOffset
```

<a id="sym-1570719"></a>

## FSlateRenderBatch::GetIndexOffset

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 135 · function

```
uint32 FSlateRenderBatch::GetIndexOffset() const
```

AST · строки 135–138

```
137 Возвращает IndexOffset
```

<a id="sym-1570720"></a>

## FSlateRenderBatch::HasVertexData

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 140 · function

```
bool FSlateRenderBatch::HasVertexData() const
```

AST · строки 140–143

```
142 Возвращает NumVertices > 0 && NumIndices > 0
```

<a id="sym-1570721"></a>

## FSlateRenderBatch::IsBatchableWith

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 145 · function

```
bool FSlateRenderBatch::IsBatchableWith(const FSlateRenderBatch & Other) const
```

AST · строки 145–161

```
147 Возвращает ShaderResource == Other.ShaderResource && DrawFlags == Other.DrawFlags && ShaderType == Other.ShaderType && DrawPrimitiveType == Other.DrawPrimitiveType && DrawEffects == Other.DrawEffects && ShaderParams == Other.ShaderParams && InstanceData == Other.InstanceData && InstanceCount == Other.InstanceCount && InstanceOffset == Other.InstanceOffset && DynamicOffset == Other.DynamicOffset && CustomDrawer == Other.CustomDrawer && SceneIndex == Other.SceneIndex && ClippingState == Other.ClippingState
```

<a id="sym-1570722"></a>

## FSlateRenderBatch::GetLayer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 163 · function

```
int32 FSlateRenderBatch::GetLayer() const
```

AST · строки 163–163

```
163 Возвращает LayerId
```

<a id="sym-1570723"></a>

## FSlateRenderBatch::GetClippingState

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 165 · function

```
const FSlateClippingState * FSlateRenderBatch::GetClippingState() const
```

AST · строки 165–165

```
165 Возвращает ClippingState
```

<a id="sym-1570724"></a>

## FSlateRenderBatch::GetShaderResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 167 · function

```
const FSlateShaderResource * FSlateRenderBatch::GetShaderResource() const
```

AST · строки 167–167

```
167 Возвращает ShaderResource
```

<a id="sym-1570725"></a>

## FSlateRenderBatch::GetDrawPrimitiveType

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 169 · function

```
ESlateDrawPrimitive FSlateRenderBatch::GetDrawPrimitiveType() const
```

AST · строки 169–169

```
169 Возвращает DrawPrimitiveType
```

<a id="sym-1570726"></a>

## FSlateRenderBatch::GetDrawFlags

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 171 · function

```
ESlateBatchDrawFlag FSlateRenderBatch::GetDrawFlags() const
```

AST · строки 171–171

```
171 Возвращает DrawFlags
```

<a id="sym-1570727"></a>

## FSlateRenderBatch::GetDrawEffects

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 173 · function

```
ESlateDrawEffect FSlateRenderBatch::GetDrawEffects() const
```

AST · строки 173–173

```
173 Возвращает DrawEffects
```

<a id="sym-1570728"></a>

## FSlateRenderBatch::GetShaderType

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 175 · function

```
ESlateShader FSlateRenderBatch::GetShaderType() const
```

AST · строки 175–175

```
175 Возвращает ShaderType
```

<a id="sym-1570729"></a>

## FSlateRenderBatch::GetShaderParams

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 177 · function

```
const FShaderParams & FSlateRenderBatch::GetShaderParams() const
```

Границы Ctags · строки 177–177

```
177 Возвращает ShaderParams
```

<a id="sym-1570730"></a>

## FSlateRenderBatch::IsValidForRendering

Source/Runtime/SlateCore/Public/Rendering/SlateRenderBatch.h, строка 179 · function

```
bool FSlateRenderBatch::IsValidForRendering() const
```

AST · строки 179–182

```
181 Возвращает (NumVertices > 0 && NumIndices > 0) || CustomDrawer != nullptr || ShaderType == ESlateShader::PostProcess
```

<a id="sym-1570731"></a>

## TransformVector

Source/Runtime/SlateCore/Public/Rendering/SlateRenderTransform.h, строка 14 · function

```
UE::Slate::FDeprecateVector2DResult TransformVector(const FSlateRenderTransform & Transform,const UE::Slate::FDeprecateVector2DParameter & Vector)
```

AST · строки 14–17

```
16 Возвращает UE::Slate::FDeprecateVector2DResult(TransformVector(Transform, FVector2f(Vector)))
```

<a id="sym-1570732"></a>

## TransformVector

Source/Runtime/SlateCore/Public/Rendering/SlateRenderTransform.h, строка 18 · function

```
UE::Slate::FDeprecateVector2DResult TransformVector(const FSlateRenderTransform & Transform,const UE::Slate::FDeprecateVector2DResult & Vector)
```

AST · строки 18–21

```
20 Возвращает UE::Slate::FDeprecateVector2DResult(TransformVector(Transform, FVector2f(Vector)))
```

<a id="sym-1570733"></a>

## UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 36 · function

```
UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope()
```

AST · строки 36–41

```
37 Инициализирует — : Renderer(nullptr) , CurrentSceneIndex(INDEX_NONE) , PreviousSceneIndex(INDEX_NONE)
40 Пустое тело функции.
```

<a id="sym-1570734"></a>

## UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 43 · function

```
UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope(FSceneRegistrationScope && Other)
```

AST · строки 43–49

```
44 Инициализирует — : Renderer(Other.Renderer) , CurrentSceneIndex(Other.CurrentSceneIndex) , PreviousSceneIndex(Other.PreviousSceneIndex)
48 Записывает в Other.Renderer значение nullptr
```

<a id="sym-1570735"></a>

## UE::Slate::FSceneRegistrationScope::operator =

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 51 · prototype

```
FSceneRegistrationScope & UE::Slate::FSceneRegistrationScope::operator =(FSceneRegistrationScope && Other)
```

[Разбор связанной реализации](symbols-1571.md#sym-1570833)

<a id="sym-1570736"></a>

## UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 53 · prototype

```
UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope(const FSceneRegistrationScope &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1570737"></a>

## UE::Slate::FSceneRegistrationScope::operator =

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 54 · prototype

```
FSceneRegistrationScope & UE::Slate::FSceneRegistrationScope::operator =(const FSceneRegistrationScope &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1570738"></a>

## UE::Slate::FSceneRegistrationScope::~FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 56 · prototype

```
UE::Slate::FSceneRegistrationScope::~FSceneRegistrationScope()
```

[Разбор связанной реализации](symbols-1571.md#sym-1570832)

<a id="sym-1570739"></a>

## UE::Slate::FSceneRegistrationScope::operator int32

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 59 · function

```
UE::Slate::FSceneRegistrationScope::operator int32() const
```

Границы Ctags · строки 59–62

```
61 Возвращает CurrentSceneIndex
```

<a id="sym-1570740"></a>

## UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 67 · function

```
UE::Slate::FSceneRegistrationScope::FSceneRegistrationScope(FSlateRenderer & InRenderer,int32 InCurrentSceneIndex,int32 InPreviousSceneIndex)
```

AST · строки 67–72

```
68 Инициализирует — : Renderer(&InRenderer) , CurrentSceneIndex(InCurrentSceneIndex) , PreviousSceneIndex(InPreviousSceneIndex)
71 Пустое тело функции.
```

<a id="sym-1570741"></a>

## FSlateFontServices::FSlateFontServices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 105 · prototype

```
FSlateFontServices::FSlateFontServices(TSharedRef<class FSlateFontCache> InGameThreadFontCache,TSharedRef<class FSlateFontCache> InRenderThreadFontCache)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567319)

Комментарий исходника

```
Construct the font services from the font caches (we'll create corresponding measure services ourselves)
These pointers may be the same if your renderer doesn't need a separate render thread font cache
```

<a id="sym-1570742"></a>

## FSlateFontServices::~FSlateFontServices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 110 · prototype

```
FSlateFontServices::~FSlateFontServices()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567320)

Комментарий исходника

```
Destruct the font services
```

<a id="sym-1570743"></a>

## FSlateFontServices::GetFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 115 · prototype

```
TSharedRef<class FSlateFontCache> FSlateFontServices::GetFontCache() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567321)

Комментарий исходника

```
Get the font cache to use for the current thread
```

<a id="sym-1570744"></a>

## FSlateFontServices::GetGameThreadFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 120 · function

```
TSharedRef<class FSlateFontCache> FSlateFontServices::GetGameThreadFontCache() const
```

AST · строки 120–123

```
122 Возвращает GameThreadFontCache
```

<a id="sym-1570745"></a>

## FSlateFontServices::GetRenderThreadFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 128 · function

```
TSharedRef<class FSlateFontCache> FSlateFontServices::GetRenderThreadFontCache() const
```

AST · строки 128–131

```
130 Возвращает RenderThreadFontCache
```

<a id="sym-1570746"></a>

## FSlateFontServices::GetFontMeasureService

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 136 · prototype

```
TSharedRef<class FSlateFontMeasure> FSlateFontServices::GetFontMeasureService() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567322)

Комментарий исходника

```
Get access to the font measure service for the current thread
```

<a id="sym-1570747"></a>

## FSlateFontServices::GetGameThreadFontMeasureService

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 141 · function

```
TSharedRef<class FSlateFontMeasure> FSlateFontServices::GetGameThreadFontMeasureService() const
```

AST · строки 141–144

```
143 Возвращает GameThreadFontMeasure
```

<a id="sym-1570748"></a>

## FSlateFontServices::GetRenderThreadFontMeasureService

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 149 · function

```
TSharedRef<class FSlateFontMeasure> FSlateFontServices::GetRenderThreadFontMeasureService() const
```

AST · строки 149–152

```
151 Возвращает RenderThreadFontMeasure
```

<a id="sym-1570749"></a>

## FSlateFontServices::FlushFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 157 · prototype

```
void FSlateFontServices::FlushFontCache(const FString & FlushReason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567323)

Комментарий исходника

```
Flushes all cached data from the font cache for the current thread
```

<a id="sym-1570750"></a>

## FSlateFontServices::FlushGameThreadFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 162 · prototype

```
void FSlateFontServices::FlushGameThreadFontCache(const FString & FlushReason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567324)

Комментарий исходника

```
Flushes all cached data from the font cache for the game thread
```

<a id="sym-1570751"></a>

## FSlateFontServices::FlushRenderThreadFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 167 · prototype

```
void FSlateFontServices::FlushRenderThreadFontCache(const FString & FlushReason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567325)

Комментарий исходника

```
Flushes all cached data from the font cache for the render thread
```

<a id="sym-1570752"></a>

## FSlateFontServices::ReleaseResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 172 · prototype

```
void FSlateFontServices::ReleaseResources()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567326)

Комментарий исходника

```
Release any rendering resources owned by this font service
```

<a id="sym-1570753"></a>

## FSlateFontServices::OnReleaseResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 177 · prototype

```
FOnReleaseFontResources & FSlateFontServices::OnReleaseResources()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567327)

Комментарий исходника

```
Delegate called after releasing the rendering resources used by this font service
```

<a id="sym-1570754"></a>

## FSlateFontServices::HandleFontCacheReleaseResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 180 · prototype

```
void FSlateFontServices::HandleFontCacheReleaseResources(const class FSlateFontCache & InFontCache)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567328)

<a id="sym-1570755"></a>

## FMappedTextureBuffer::FMappedTextureBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 198 · function

```
FMappedTextureBuffer::FMappedTextureBuffer()
```

AST · строки 198–203

```
199 Инициализирует — : Data(nullptr) , Width(0) , Height(0)
202 Пустое тело функции.
```

<a id="sym-1570756"></a>

## FMappedTextureBuffer::IsValid

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 205 · function

```
bool FMappedTextureBuffer::IsValid() const
```

AST · строки 205–208

```
207 Возвращает Data && Width > 0 && Height > 0
```

<a id="sym-1570757"></a>

## FMappedTextureBuffer::Reset

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 210 · function

```
void FMappedTextureBuffer::Reset()
```

AST · строки 210–214

```
212 Записывает в Data значение nullptr
213 Записывает в Width значение Height = 0
```

<a id="sym-1570758"></a>

## FSlateRenderer::FSlateRenderer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 226 · prototype

```
FSlateRenderer::FSlateRenderer(const TSharedRef<FSlateFontServices> & InSlateFontServices)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567329)

Комментарий исходника

```
Constructor.
```

<a id="sym-1570759"></a>

## FSlateRenderer::~FSlateRenderer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 229 · prototype

```
FSlateRenderer::~FSlateRenderer()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567330)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1570760"></a>

## FSlateRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 235 · function

```
FSlateRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer(FSlateRenderer & InSlateRenderer)
```

AST · строки 235–239

```
236 Инициализирует — : SlateRenderer(InSlateRenderer) , DrawBuffer(InSlateRenderer.AcquireDrawBuffer())
238 Пустое тело функции.
```

<a id="sym-1570761"></a>

## FSlateRenderer::FScopedAcquireDrawBuffer::~FScopedAcquireDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 240 · function

```
FSlateRenderer::FScopedAcquireDrawBuffer::~FScopedAcquireDrawBuffer()
```

Передаёт управление SlateRenderer.ReleaseDrawBuffer с аргументами DrawBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает SlateRenderer.ReleaseDrawBuffer(DrawBuffer)
```

<a id="sym-1570762"></a>

## FSlateRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 244 · prototype

```
FSlateRenderer::FScopedAcquireDrawBuffer::FScopedAcquireDrawBuffer(const FScopedAcquireDrawBuffer &)
```

Явное объявление · строки 244–244

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1570763"></a>

## FSlateRenderer::FScopedAcquireDrawBuffer::operator =

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 245 · prototype

```
FScopedAcquireDrawBuffer & FSlateRenderer::FScopedAcquireDrawBuffer::operator =(const FScopedAcquireDrawBuffer &)
```

Явное объявление · строки 245–245

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1570764"></a>

## FSlateRenderer::FScopedAcquireDrawBuffer::GetDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 247 · function

```
FSlateDrawBuffer & FSlateRenderer::FScopedAcquireDrawBuffer::GetDrawBuffer()
```

Границы Ctags · строки 247–250

```
249 Возвращает DrawBuffer
```

<a id="sym-1570765"></a>

## FSlateRenderer::GetDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 260 · function

```
FSlateDrawBuffer & FSlateRenderer::GetDrawBuffer()
```

Возвращает результат AcquireDrawBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–263

```
262 Возвращает AcquireDrawBuffer()
```

<a id="sym-1570766"></a>

## FSlateRenderer::AcquireDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 266 · prototype

```
FSlateDrawBuffer & FSlateRenderer::AcquireDrawBuffer()
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570767"></a>

## FSlateRenderer::ReleaseDrawBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 269 · prototype

```
void FSlateRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570768"></a>

## FSlateRenderer::Initialize

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 271 · prototype

```
bool FSlateRenderer::Initialize()
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570769"></a>

## FSlateRenderer::Destroy

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 273 · prototype

```
void FSlateRenderer::Destroy()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570770"></a>

## FSlateRenderer::CreateViewport

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 280 · prototype

```
void FSlateRenderer::CreateViewport(const TSharedRef<SWindow> InWindow)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570771"></a>

## FSlateRenderer::RequestResize

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 289 · prototype

```
void FSlateRenderer::RequestResize(const TSharedPtr<SWindow> & InWindow,uint32 NewSizeX,uint32 NewSizeY)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570772"></a>

## FSlateRenderer::UpdateFullscreenState

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 298 · prototype

```
void FSlateRenderer::UpdateFullscreenState(const TSharedRef<SWindow> InWindow,uint32 OverrideResX=0,uint32 OverrideResY=0)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570773"></a>

## FSlateRenderer::SetSystemResolution

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 307 · prototype

```
void FSlateRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570774"></a>

## FSlateRenderer::RestoreSystemResolution

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 315 · prototype

```
void FSlateRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570775"></a>

## FSlateRenderer::DrawWindows

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 322 · prototype

```
void FSlateRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570776"></a>

## FSlateRenderer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 325 · prototype

```
FSlateRenderer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSlateWindowRendered,SWindow &)
```

Явное объявление · строки 325–325

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSlateWindowRendered,SWindow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1570777"></a>

## FSlateRenderer::OnSlateWindowRendered

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 326 · function

```
FOnSlateWindowRendered & FSlateRenderer::OnSlateWindowRendered()
```

Границы Ctags · строки 326–326

```
326 Возвращает SlateWindowRendered
```

<a id="sym-1570778"></a>

## FSlateRenderer::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 329 · prototype

```
FSlateRenderer::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnBackBufferReadyToPresent,SWindow &,class ISlateViewportProvider &)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Callback on the render thread after slate rendering finishes and right before present is called.
```

<a id="sym-1570779"></a>

## FSlateRenderer::OnBackBufferReadyToPresent

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 330 · function

```
FOnBackBufferReadyToPresent & FSlateRenderer::OnBackBufferReadyToPresent()
```

Границы Ctags · строки 330–330

```
330 Возвращает OnBackBufferReadyToPresentDelegate
```

<a id="sym-1570780"></a>

## FSlateRenderer::SetColorVisionDeficiencyType

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 335 · function

```
void FSlateRenderer::SetColorVisionDeficiencyType(EColorVisionDeficiency Type,int32 Severity,bool bCorrectDeficiency,bool bShowCorrectionWithDeficiency)
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-1570781"></a>

## FSlateRenderer::GenerateDynamicImageResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 343 · function

```
FIntPoint FSlateRenderer::GenerateDynamicImageResource(const FName InTextureName)
```

AST · строки 343–343

```
343 Вызывает check(0)
343 Возвращает FIntPoint( 0, 0 )
```

<a id="sym-1570782"></a>

## FSlateRenderer::GenerateDynamicImageResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 354 · function

```
bool FSlateRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 354–354

```
354 Возвращает false
```

<a id="sym-1570783"></a>

## FSlateRenderer::GenerateDynamicImageResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 356 · function

```
bool FSlateRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 356–356

```
356 Возвращает false
```

<a id="sym-1570784"></a>

## FSlateRenderer::GetResourceHandle

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 358 · prototype

```
FSlateResourceHandle FSlateRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570785"></a>

## FSlateRenderer::GetResourceHandle

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 369 · function

```
FSlateResourceHandle FSlateRenderer::GetResourceHandle(const FSlateBrush & Brush)
```

Возвращает результат GetResourceHandle с аргументами Brush, FVector2f::ZeroVector, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает GetResourceHandle(Brush, FVector2f::ZeroVector, 1.0f)
```

<a id="sym-1570786"></a>

## FSlateRenderer::CanRenderResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 376 · function

```
bool FSlateRenderer::CanRenderResource(UObject & InResourceObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 376–376

```
376 Возвращает true
```

<a id="sym-1570787"></a>

## FSlateRenderer::RemoveDynamicBrushResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 383 · prototype

```
void FSlateRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570788"></a>

## FSlateRenderer::ReleaseDynamicResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 389 · prototype

```
void FSlateRenderer::ReleaseDynamicResource(const FSlateBrush & Brush)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570789"></a>

## FSlateRenderer::OnWindowDestroyed

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 393 · prototype

```
void FSlateRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570790"></a>

## FSlateRenderer::GetViewportResource

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 400 · function

```
void * FSlateRenderer::GetViewportResource(const SWindow & Window)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 400–400

```
400 Возвращает nullptr
```

<a id="sym-1570791"></a>

## FSlateRenderer::GetViewportProvider

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 406 · function

```
class:ISlateViewportProvider * FSlateRenderer::GetViewportProvider(const SWindow & Window)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 406–406

```
406 Возвращает nullptr
```

<a id="sym-1570792"></a>

## FSlateRenderer::GetFontServices

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 411 · function

```
TSharedRef<FSlateFontServices> FSlateRenderer::GetFontServices() const
```

Возвращает результат SlateFontServices.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает SlateFontServices.ToSharedRef()
```

<a id="sym-1570793"></a>

## FSlateRenderer::GetFontMeasureService

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 419 · function

```
TSharedRef<class FSlateFontMeasure> FSlateRenderer::GetFontMeasureService() const
```

Возвращает результат SlateFontServices->GetFontMeasureService без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает SlateFontServices->GetFontMeasureService()
```

<a id="sym-1570794"></a>

## FSlateRenderer::GetFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 427 · function

```
TSharedRef<class FSlateFontCache> FSlateRenderer::GetFontCache() const
```

Возвращает результат SlateFontServices->GetFontCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает SlateFontServices->GetFontCache()
```

<a id="sym-1570795"></a>

## FSlateRenderer::FlushFontCache

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 435 · function

```
void FSlateRenderer::FlushFontCache(const FString & FlushReason)
```

Передаёт управление SlateFontServices->FlushFontCache с аргументами FlushReason. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает SlateFontServices->FlushFontCache(FlushReason)
```

<a id="sym-1570796"></a>

## FSlateRenderer::FlushCommands

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 443 · function

```
void FSlateRenderer::FlushCommands() const
```

Границы Ctags · строки 443–443

```
443 Пустое тело функции.
```

<a id="sym-1570797"></a>

## FSlateRenderer::Sync

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 449 · function

```
void FSlateRenderer::Sync() const
```

Границы Ctags · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-1570798"></a>

## FSlateRenderer::EndFrame

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 455 · function

```
void FSlateRenderer::EndFrame() const
```

Границы Ctags · строки 455–455

```
455 Пустое тело функции.
```

<a id="sym-1570799"></a>

## FSlateRenderer::ReloadTextureResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 460 · function

```
void FSlateRenderer::ReloadTextureResources()
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-1570800"></a>

## FSlateRenderer::LoadStyleResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 465 · function

```
void FSlateRenderer::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-1570801"></a>

## FSlateRenderer::IsViewportFullscreen

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 473 · prototype

```
bool FSlateRenderer::IsViewportFullscreen(const SWindow & Window) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567332)

Комментарий исходника

```
Returns whether or not a viewport should be in  fullscreen

@Window	The window to check for fullscreen
@return true if the window's viewport should be fullscreen
```

<a id="sym-1570802"></a>

## FSlateRenderer::AreShadersInitialized

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 476 · function

```
bool FSlateRenderer::AreShadersInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 476–476

```
476 Возвращает true
```

<a id="sym-1570803"></a>

## FSlateRenderer::ReleaseAccessedResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 483 · function

```
void FSlateRenderer::ReleaseAccessedResources(bool bImmediatelyFlush)
```

AST · строки 483–483

```
483 Пустое тело функции.
```

<a id="sym-1570804"></a>

## FSlateRenderer::PrepareToTakeScreenshot

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 489 · function

```
void FSlateRenderer::PrepareToTakeScreenshot(const FIntRect & Rect,TArray<FColor> * OutColorData,SWindow * InScreenshotWindow)
```

AST · строки 489–489

```
489 Пустое тело функции.
```

<a id="sym-1570805"></a>

## FSlateRenderer::PrepareToTakeHDRScreenshot

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 495 · function

```
void FSlateRenderer::PrepareToTakeHDRScreenshot(const FIntRect & Rect,TArray<FLinearColor> * OutColorData,SWindow * InScreenshotWindow)
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1570806"></a>

## FSlateRenderer::CreateUpdatableTexture

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 505 · prototype

```
FSlateUpdatableTexture * FSlateRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570807"></a>

## FSlateRenderer::CreateSharedHandleTexture

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 514 · prototype

```
FSlateUpdatableTexture * FSlateRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570808"></a>

## FSlateRenderer::CreateNativeLayer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 516 · function

```
void FSlateRenderer::CreateNativeLayer(int32 NewNativeLayer,SWindow & InWindow,void * NativeViewHandle)
```

Границы Ctags · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-1570809"></a>

## FSlateRenderer::DeleteNativeLayer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 518 · function

```
void FSlateRenderer::DeleteNativeLayer(int32 OldNativeLayer,SWindow & InWindow)
```

Границы Ctags · строки 518–518

```
518 Пустое тело функции.
```

<a id="sym-1570810"></a>

## FSlateRenderer::ReleaseUpdatableTexture

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 525 · prototype

```
void FSlateRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570811"></a>

## FSlateRenderer::GetTextureAtlasProvider

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 530 · prototype

```
ISlateAtlasProvider * FSlateRenderer::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567333)

Комментарий исходника

```
Returns the way to access the texture atlas information for this renderer
```

<a id="sym-1570812"></a>

## FSlateRenderer::GetFontAtlasProvider

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 535 · prototype

```
ISlateAtlasProvider * FSlateRenderer::GetFontAtlasProvider()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567334)

Комментарий исходника

```
Returns the way to access the font atlas information for this renderer
```

<a id="sym-1570813"></a>

## FSlateRenderer::CopyWindowsToVirtualScreenBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 541 · function

```
void FSlateRenderer::CopyWindowsToVirtualScreenBuffer(const TArray<FString> & KeypressBuffer)
```

AST · строки 541–541

```
541 Пустое тело функции.
```

<a id="sym-1570814"></a>

## FSlateRenderer::MapVirtualScreenBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 544 · function

```
void FSlateRenderer::MapVirtualScreenBuffer(FMappedTextureBuffer * OutImageData)
```

AST · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-1570815"></a>

## FSlateRenderer::UnmapVirtualScreenBuffer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 545 · function

```
void FSlateRenderer::UnmapVirtualScreenBuffer()
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1570816"></a>

## FSlateRenderer::GetResourceCriticalSection

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 551 · prototype

```
FCriticalSection * FSlateRenderer::GetResourceCriticalSection()
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570817"></a>

## FSlateRenderer::RegisterCurrentScene

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 557 · prototype

```
UE::Slate::FSceneRegistrationScope FSlateRenderer::RegisterCurrentScene(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1571.md#sym-1570831)

Комментарий исходника

```
Register the active scene pointer with the renderer.  The returned scope captures the previously registered scene index and restores it when
destroyed.
```

<a id="sym-1570818"></a>

## FSlateRenderer::GetCurrentSceneIndex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 560 · prototype

```
int32 FSlateRenderer::GetCurrentSceneIndex() const
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570819"></a>

## FSlateRenderer::SetCurrentSceneIndex

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 563 · prototype

```
void FSlateRenderer::SetCurrentSceneIndex(int32 InIndex)
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570820"></a>

## FSlateRenderer::ClearScenes

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 566 · prototype

```
void FSlateRenderer::ClearScenes()
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570821"></a>

## FSlateRenderer::RegisterCurrentScene_Impl

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 569 · prototype

```
void FSlateRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570822"></a>

## FSlateRenderer::DestroyCachedFastPathRenderingData

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 573 · prototype

```
void FSlateRenderer::DestroyCachedFastPathRenderingData(struct FSlateCachedFastPathRenderingData * VertexData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567335)

<a id="sym-1570823"></a>

## FSlateRenderer::DestroyCachedFastPathElementData

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 574 · prototype

```
void FSlateRenderer::DestroyCachedFastPathElementData(struct FSlateCachedElementData * ElementData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567336)

<a id="sym-1570824"></a>

## FSlateRenderer::HasLostDevice

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 576 · function

```
bool FSlateRenderer::HasLostDevice() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 576–576

```
576 Возвращает false
```

<a id="sym-1570825"></a>

## FSlateRenderer::AddWidgetRendererUpdate

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 586 · function

```
void FSlateRenderer::AddWidgetRendererUpdate(const struct FRenderThreadUpdateContext & Context,bool bDeferredRenderTargetUpdate)
```

AST · строки 586–586

```
586 Пустое тело функции.
```

<a id="sym-1570826"></a>

## FSlateRenderer::GetSlateRecommendedColorFormat

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 588 · function

```
EPixelFormat FSlateRenderer::GetSlateRecommendedColorFormat()
```

AST · строки 588–588

```
588 Возвращает PF_B8G8R8A8
```

<a id="sym-1570827"></a>

## FSlateRenderer::OnVirtualDesktopSizeChanged

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 590 · function

```
void FSlateRenderer::OnVirtualDesktopSizeChanged(const FDisplayMetrics & NewDisplayMetric)
```

AST · строки 590–590

```
590 Пустое тело функции.
```

<a id="sym-1570828"></a>

## FSlateRenderer::FSlateRenderer

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 594 · prototype

```
FSlateRenderer::FSlateRenderer(const FSlateRenderer &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1570829"></a>

## FSlateRenderer::operator =

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 595 · prototype

```
FSlateRenderer & FSlateRenderer::operator =(const FSlateRenderer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1570830"></a>

## FSlateRenderer::HandleFontCacheReleaseResources

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 597 · prototype

```
void FSlateRenderer::HandleFontCacheReleaseResources(const class FSlateFontCache & InFontCache)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567331)

<a id="sym-1570831"></a>

## FSlateRenderer::RegisterCurrentScene

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 618 · function

```
UE::Slate::FSceneRegistrationScope FSlateRenderer::RegisterCurrentScene(FSceneInterface * Scene)
```

AST · строки 618–623

```
620 Объявляет — const int32 PreviousIndex = GetCurrentSceneIndex();
621 Вызывает RegisterCurrentScene_Impl(Scene)
622 Возвращает UE::Slate::FSceneRegistrationScope(*this, GetCurrentSceneIndex(), PreviousIndex)
```

<a id="sym-1570832"></a>

## UE::Slate::FSceneRegistrationScope::~FSceneRegistrationScope

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 627 · function

```
UE::Slate::FSceneRegistrationScope::~FSceneRegistrationScope()
```

AST · строки 627–633

```
629 Если (Renderer)
631   Вызывает Renderer->SetCurrentSceneIndex(PreviousSceneIndex)
```

<a id="sym-1570833"></a>

## UE::Slate::FSceneRegistrationScope::operator =

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 635 · function

```
FSceneRegistrationScope & UE::Slate::FSceneRegistrationScope::operator =(FSceneRegistrationScope && Other)
```

Границы Ctags · строки 635–649

```
637 Если (this != &Other)
639   Если (Renderer)
641     Вызывает Renderer->SetCurrentSceneIndex(PreviousSceneIndex)
643   Записывает в Renderer значение Other.Renderer
644   Записывает в CurrentSceneIndex значение Other.CurrentSceneIndex
645   Записывает в PreviousSceneIndex значение Other.PreviousSceneIndex
646   Записывает в Other.Renderer значение nullptr
648 Возвращает *this
```

<a id="sym-1570834"></a>

## IsThreadSafeForSlateRendering

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 658 · prototype

```
bool IsThreadSafeForSlateRendering()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567337)

Комментарий исходника

```
Is this thread valid for sending out rendering commands?
If the slate loading thread exists, then yes, it is always safe
Otherwise, we have to be on the game thread
```

<a id="sym-1570835"></a>

## DoesThreadOwnSlateRendering

Source/Runtime/SlateCore/Public/Rendering/SlateRenderer.h, строка 664 · prototype

```
bool DoesThreadOwnSlateRendering()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567338)

Комментарий исходника

```
If it's the game thread, and there's no loading thread, then it owns slate rendering.
However if there's a loading thread, it is the exlusive owner of slate rendering.
```

<a id="sym-1570836"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SlateCore/Public/Rendering/SlateRendererTypes.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(ESlatePostRT)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1570837"></a>

## ENUM_RANGE_BY_VALUES

Source/Runtime/SlateCore/Public/Rendering/SlateRendererTypes.h, строка 28 · prototype

```
ENUM_RANGE_BY_VALUES(ESlatePostRT,ESlatePostRT::ESlatePostRT_0,ESlatePostRT::ESlatePostRT_1,ESlatePostRT::ESlatePostRT_2,ESlatePostRT::ESlatePostRT_3,ESlatePostRT::ESlatePostRT_4)
```

[Одноимённые определения макроса](macros.md#macro-513)

<a id="sym-1570838"></a>

## FSlateResourceHandle::FSlateResourceHandle

Source/Runtime/SlateCore/Public/Rendering/SlateResourceHandle.h, строка 20 · prototype

```
FSlateResourceHandle::FSlateResourceHandle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567299)

<a id="sym-1570839"></a>

## FSlateResourceHandle::IsValid

Source/Runtime/SlateCore/Public/Rendering/SlateResourceHandle.h, строка 25 · prototype

```
bool FSlateResourceHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567300)

Комментарий исходника

```
@return true if the handle still points to a valid rendering resource
```

<a id="sym-1570840"></a>

## FSlateResourceHandle::GetResourceProxy

Source/Runtime/SlateCore/Public/Rendering/SlateResourceHandle.h, строка 30 · prototype

```
const FSlateShaderResourceProxy * FSlateResourceHandle::GetResourceProxy() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567301)

Комментарий исходника

```
@return the resource proxy used to render.
```

<a id="sym-1570841"></a>

## FSlateResourceHandle::FSlateResourceHandle

Source/Runtime/SlateCore/Public/Rendering/SlateResourceHandle.h, строка 33 · prototype

```
FSlateResourceHandle::FSlateResourceHandle(const TSharedPtr<FSlateSharedHandleData> & InData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567302)

<a id="sym-1570842"></a>

## FSlateSVGRasterizer::RasterizeSVGFromFile

Source/Runtime/SlateCore/Public/Rendering/SlateSVGRasterizer.h, строка 12 · prototype

```
TArray<uint8> FSlateSVGRasterizer::RasterizeSVGFromFile(const FString & Filename,FIntPoint PixelSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567339)

<a id="sym-1570843"></a>

## FSlateVectorGraphicsCache::FSlateVectorGraphicsCache

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 17 · prototype

```
FSlateVectorGraphicsCache::FSlateVectorGraphicsCache(TSharedPtr<ISlateTextureAtlasFactory> InAtlasFactory)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567340)

<a id="sym-1570844"></a>

## FSlateVectorGraphicsCache::GetShaderResource

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 19 · prototype

```
FSlateShaderResourceProxy * FSlateVectorGraphicsCache::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567341)

<a id="sym-1570845"></a>

## FSlateVectorGraphicsCache::UpdateCache

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 21 · prototype

```
void FSlateVectorGraphicsCache::UpdateCache()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567342)

<a id="sym-1570846"></a>

## FSlateVectorGraphicsCache::ConditionalFlushCache

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 22 · prototype

```
void FSlateVectorGraphicsCache::ConditionalFlushCache()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567344)

<a id="sym-1570847"></a>

## FSlateVectorGraphicsCache::ReleaseResources

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 24 · prototype

```
void FSlateVectorGraphicsCache::ReleaseResources(bool bWaitForRelease=false)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567347)

<a id="sym-1570848"></a>

## FSlateVectorGraphicsCache::DeleteResources

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 25 · prototype

```
void FSlateVectorGraphicsCache::DeleteResources()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567348)

<a id="sym-1570849"></a>

## FSlateVectorGraphicsCache::RequestFlushCache

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 27 · prototype

```
void FSlateVectorGraphicsCache::RequestFlushCache(const FString & Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567345)

<a id="sym-1570850"></a>

## FSlateVectorGraphicsCache::GetNumAtlasPages

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 30 · function

```
int32 FSlateVectorGraphicsCache::GetNumAtlasPages() const
```

Возвращает результат Atlases.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Atlases.Num()
```

<a id="sym-1570851"></a>

## FSlateVectorGraphicsCache::GetAtlasPageResource

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 31 · function

```
FSlateShaderResource * FSlateVectorGraphicsCache::GetAtlasPageResource(const int32 InIndex) const
```

AST · строки 31–31

```
31 Возвращает Atlases[InIndex]->GetAtlasTexture()
```

<a id="sym-1570852"></a>

## FSlateVectorGraphicsCache::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 32 · function

```
bool FSlateVectorGraphicsCache::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1570853"></a>

## FSlateVectorGraphicsCache::GetAtlas

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 33 · function

```
const FSlateTextureAtlas * FSlateVectorGraphicsCache::GetAtlas(const int32 InIndex) const
```

AST · строки 33–33

```
33 Возвращает Atlases[InIndex].Get()
```

<a id="sym-1570854"></a>

## FSlateVectorGraphicsCache::GetAtlasDebugData

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 36 · function

```
FName FSlateVectorGraphicsCache::GetAtlasDebugData(const FAtlasedTextureSlot * InSlot) const
```

Возвращает результат AtlasDebugData.FindRef с аргументами InSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает AtlasDebugData.FindRef(InSlot)
```

<a id="sym-1570855"></a>

## FSlateVectorGraphicsCache::FlushCache

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 40 · prototype

```
void FSlateVectorGraphicsCache::FlushCache()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567346)

<a id="sym-1570856"></a>

## FSlateVectorGraphicsCache::FVectorCacheKey::FVectorCacheKey

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 48 · function

```
FSlateVectorGraphicsCache::FVectorCacheKey::FVectorCacheKey(FName InBrushName,FVector2f LocalSize,float DrawScale)
```

AST · строки 48–53

```
49 Инициализирует — : BrushName(InBrushName) , PixelSize((LocalSize*DrawScale).IntPoint())
52 Записывает в KeyHash значение HashCombine(GetTypeHash(BrushName), GetTypeHash(PixelSize))
```

<a id="sym-1570857"></a>

## FSlateVectorGraphicsCache::FVectorCacheKey::operator ==

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 55 · function

```
bool FSlateVectorGraphicsCache::FVectorCacheKey::operator ==(const FVectorCacheKey & Other) const
```

AST · строки 55–59

```
57 Возвращает BrushName == Other.BrushName && PixelSize == Other.PixelSize
```

<a id="sym-1570858"></a>

## FSlateVectorGraphicsCache::GetTypeHash

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 61 · function

```
uint32 FSlateVectorGraphicsCache::GetTypeHash(const FVectorCacheKey & Key)
```

AST · строки 61–64

```
63 Возвращает Key.KeyHash
```

<a id="sym-1570859"></a>

## FSlateVectorGraphicsCache::FRasterRequest::FRasterRequest

Source/Runtime/SlateCore/Public/Rendering/SlateVectorGraphicsCache.h, строка 75 · function

```
FSlateVectorGraphicsCache::FRasterRequest::FRasterRequest(FName InBrushName,FVector2f InLocalSize,float InDrawScale)
```

AST · строки 75–77

```
76 Инициализирует — : Key(InBrushName, InLocalSize, InDrawScale)
77 Пустое тело функции.
```

<a id="sym-1570860"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateCore/Public/SlateGlobals.h, строка 59 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlate,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1570861"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateCore/Public/SlateGlobals.h, строка 60 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateStyles,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1570862"></a>

## FSlotBase::FSlotBase

Source/Runtime/SlateCore/Public/SlotBase.h, строка 16 · prototype

```
FSlotBase::FSlotBase()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567369)

<a id="sym-1570863"></a>

## FSlotBase::FSlotBase

Source/Runtime/SlateCore/Public/SlotBase.h, строка 17 · prototype

```
FSlotBase::FSlotBase(const FChildren & InParent)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567370)

<a id="sym-1570864"></a>

## FSlotBase::FSlotBase

Source/Runtime/SlateCore/Public/SlotBase.h, строка 18 · prototype

```
FSlotBase::FSlotBase(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567371)

<a id="sym-1570865"></a>

## FSlotBase::operator =

Source/Runtime/SlateCore/Public/SlotBase.h, строка 19 · prototype

```
FSlotBase & FSlotBase::operator =(const FSlotBase &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1570866"></a>

## FSlotBase::FSlotBase

Source/Runtime/SlateCore/Public/SlotBase.h, строка 20 · prototype

```
FSlotBase::FSlotBase(const FSlotBase &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1570867"></a>

## FSlotBase::~FSlotBase

Source/Runtime/SlateCore/Public/SlotBase.h, строка 22 · prototype

```
FSlotBase::~FSlotBase()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567378)

<a id="sym-1570868"></a>

## FSlotBase::GetOwner

Source/Runtime/SlateCore/Public/SlotBase.h, строка 32 · function

```
const FChildren * FSlotBase::GetOwner() const
```

AST · строки 32–32

```
32 Возвращает Owner
```

<a id="sym-1570869"></a>

## FSlotBase::GetOwnerWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 38 · prototype

```
SWidget * FSlotBase::GetOwnerWidget() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567372)

Комментарий исходника

```
Access the widget that own the slot.
The owner can be invalid when the slot is not attached.
```

<a id="sym-1570870"></a>

## FSlotBase::SetOwner

Source/Runtime/SlateCore/Public/SlotBase.h, строка 44 · prototype

```
void FSlotBase::SetOwner(const FChildren & Children)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567373)

Комментарий исходника

```
Set the owner of the slot.
Slots cannot be reassigned to different parents.
```

<a id="sym-1570871"></a>

## FSlotBase::AttachWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 47 · function

```
void FSlotBase::AttachWidget(TSharedRef<SWidget> && InWidget)
```

AST · строки 47–52

```
49 Вызывает DetatchParentFromContent()
50 Записывает в Widget значение MoveTemp(InWidget)
51 Вызывает AfterContentOrOwnerAssigned()
```

<a id="sym-1570872"></a>

## FSlotBase::AttachWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 53 · function

```
void FSlotBase::AttachWidget(const TSharedRef<SWidget> & InWidget)
```

AST · строки 53–58

```
55 Вызывает DetatchParentFromContent()
56 Записывает в Widget значение InWidget
57 Вызывает AfterContentOrOwnerAssigned()
```

<a id="sym-1570873"></a>

## FSlotBase::GetWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 65 · function

```
const TSharedRef<SWidget> & FSlotBase::GetWidget() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Widget
```

<a id="sym-1570874"></a>

## FSlotBase::DetachWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 75 · prototype

```
const TSharedPtr<SWidget> FSlotBase::DetachWidget()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567374)

Комментарий исходника

```
Remove the widget from its current slot.
The removed widget is returned so that operations could be performed on it.
If the null widget was being stored, an invalid shared ptr is returned instead.
```

<a id="sym-1570875"></a>

## FSlotBase::Invalidate

Source/Runtime/SlateCore/Public/SlotBase.h, строка 78 · prototype

```
void FSlotBase::Invalidate(EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567375)

Комментарий исходника

```
Invalidate the widget's owner.
```

<a id="sym-1570876"></a>

## FSlotBase::SetAttribute

Source/Runtime/SlateCore/Public/SlotBase.h, строка 86 · function

```
bool FSlotBase::SetAttribute(TAttribute<TargetValueType> & TargetValue,const TAttribute<SourceValueType> & SourceValue,EInvalidateWidgetReason BaseInvalidationReason)
```

AST · строки 86–105

```
88 Если (!TargetValue.IdenticalTo(SourceValue))
90   Объявляет — const bool bWasBound = TargetValue.IsBound();
91   Объявляет — const bool bBoundnessChanged = bWasBound != SourceValue.IsBound();
92   Записывает в TargetValue значение SourceValue
94   Объявляет — EInvalidateWidgetReason InvalidateReason = BaseInvalidationReason;
95   Если (bBoundnessChanged)
97     Обновляет InvalidateReason операцией |= с EInvalidateWidgetReason::Volatility
100   Вызывает Invalidate(InvalidateReason)
101   Возвращает true
104 Возвращает false
```

<a id="sym-1570877"></a>

## FSlotBase::DetatchParentFromContent

Source/Runtime/SlateCore/Public/SlotBase.h, строка 108 · prototype

```
void FSlotBase::DetatchParentFromContent()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567376)

<a id="sym-1570878"></a>

## FSlotBase::AfterContentOrOwnerAssigned

Source/Runtime/SlateCore/Public/SlotBase.h, строка 109 · prototype

```
void FSlotBase::AfterContentOrOwnerAssigned()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567377)

<a id="sym-1570879"></a>

## TSlotBase::operator []

Source/Runtime/SlateCore/Public/SlotBase.h, строка 126 · function

```
SlotType & TSlotBase::operator [](TSharedRef<SWidget> && InChildWidget)
```

Границы Ctags · строки 126–130

```
128 Вызывает this->AttachWidget(MoveTemp(InChildWidget))
129 Возвращает static_cast<SlotType&>(*this)
```

<a id="sym-1570880"></a>

## TSlotBase::operator []

Source/Runtime/SlateCore/Public/SlotBase.h, строка 131 · function

```
SlotType & TSlotBase::operator [](const TSharedRef<SWidget> & InChildWidget)
```

Границы Ctags · строки 131–135

```
133 Вызывает this->AttachWidget(InChildWidget)
134 Возвращает static_cast<SlotType&>(*this)
```

<a id="sym-1570881"></a>

## TSlotBase::Expose

Source/Runtime/SlateCore/Public/SlotBase.h, строка 137 · function

```
SlotType & TSlotBase::Expose(SlotType * & OutVarToInit)
```

Границы Ctags · строки 137–141

```
139 Записывает в OutVarToInit значение static_cast<SlotType*>(this)
140 Возвращает static_cast<SlotType&>(*this)
```

<a id="sym-1570882"></a>

## TSlotBase::FSlotArguments::FSlotArguments

Source/Runtime/SlateCore/Public/SlotBase.h, строка 151 · function

```
TSlotBase::FSlotArguments::FSlotArguments(EConstructSlotIsFChildren)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1570883"></a>

## TSlotBase::FSlotArguments::FSlotArguments

Source/Runtime/SlateCore/Public/SlotBase.h, строка 152 · function

```
TSlotBase::FSlotArguments::FSlotArguments(TUniquePtr<SlotType> InSlot)
```

AST · строки 152–156

```
153 Инициализирует — : Slot(MoveTemp(InSlot))
155 Вызывает check(Slot.Get())
```

<a id="sym-1570884"></a>

## TSlotBase::FSlotArguments::FSlotArguments

Source/Runtime/SlateCore/Public/SlotBase.h, строка 157 · prototype

```
TSlotBase::FSlotArguments::FSlotArguments(const FSlotArguments &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1570885"></a>

## TSlotBase::FSlotArguments::operator =

Source/Runtime/SlateCore/Public/SlotBase.h, строка 158 · prototype

```
FSlotArguments & TSlotBase::FSlotArguments::operator =(const FSlotArguments &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1570886"></a>

## TSlotBase::FSlotArguments::FSlotArguments

Source/Runtime/SlateCore/Public/SlotBase.h, строка 159 · prototype

```
TSlotBase::FSlotArguments::FSlotArguments(FSlotArguments &&)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570887"></a>

## TSlotBase::FSlotArguments::operator =

Source/Runtime/SlateCore/Public/SlotBase.h, строка 160 · prototype

```
FSlotArguments & TSlotBase::FSlotArguments::operator =(FSlotArguments &&)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1570888"></a>

## TSlotBase::FSlotArguments::operator []

Source/Runtime/SlateCore/Public/SlotBase.h, строка 165 · function

```
SlotType::FSlotArguments & TSlotBase::FSlotArguments::operator [](TSharedRef<SWidget> && InChildWidget)
```

Границы Ctags · строки 165–169

```
167 Записывает в ChildWidget значение MoveTemp(InChildWidget)
168 Возвращает Me()
```

<a id="sym-1570889"></a>

## TSlotBase::FSlotArguments::operator []

Source/Runtime/SlateCore/Public/SlotBase.h, строка 170 · function

```
SlotType::FSlotArguments & TSlotBase::FSlotArguments::operator [](const TSharedRef<SWidget> & InChildWidget)
```

Границы Ctags · строки 170–174

```
172 Записывает в ChildWidget значение InChildWidget
173 Возвращает Me()
```

<a id="sym-1570890"></a>

## TSlotBase::FSlotArguments::Expose

Source/Runtime/SlateCore/Public/SlotBase.h, строка 177 · function

```
SlotType::FSlotArguments & TSlotBase::FSlotArguments::Expose(SlotType * & OutVarToInit)
```

Границы Ctags · строки 177–181

```
179 Записывает в OutVarToInit значение Slot.Get()
180 Возвращает Me()
```

<a id="sym-1570891"></a>

## TSlotBase::FSlotArguments::AttachWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 184 · function

```
void TSlotBase::FSlotArguments::AttachWidget(const TSharedRef<SWidget> & InChildWidget)
```

Выполняет присваивание ChildWidget из InChildWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в ChildWidget значение InChildWidget
```

<a id="sym-1570892"></a>

## TSlotBase::FSlotArguments::GetAttachedWidget

Source/Runtime/SlateCore/Public/SlotBase.h, строка 190 · function

```
const TSharedPtr<SWidget> & TSlotBase::FSlotArguments::GetAttachedWidget() const
```

Границы Ctags · строки 190–190

```
190 Возвращает ChildWidget
```

<a id="sym-1570893"></a>

## TSlotBase::FSlotArguments::GetSlot

Source/Runtime/SlateCore/Public/SlotBase.h, строка 193 · function

```
SlotType * TSlotBase::FSlotArguments::GetSlot() const
```

Возвращает результат Slot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает Slot.Get()
```

<a id="sym-1570894"></a>

## TSlotBase::FSlotArguments::StealSlot

Source/Runtime/SlateCore/Public/SlotBase.h, строка 196 · function

```
TUniquePtr<SlotType> TSlotBase::FSlotArguments::StealSlot()
```

Возвращает результат MoveTemp с аргументами Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает MoveTemp(Slot)
```

<a id="sym-1570895"></a>

## TSlotBase::FSlotArguments::Me

Source/Runtime/SlateCore/Public/SlotBase.h, строка 202 · function

```
SlotType::FSlotArguments & TSlotBase::FSlotArguments::Me()
```

Границы Ctags · строки 202–205

```
204 Возвращает static_cast<typename SlotType::FSlotArguments&>(*this)
```

<a id="sym-1570896"></a>

## TSlotBase::Construct

Source/Runtime/SlateCore/Public/SlotBase.h, строка 212 · function

```
void TSlotBase::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

AST · строки 212–219

```
214 Если (InArgs.GetAttachedWidget())
216   Вызывает AttachWidget(InArgs.GetAttachedWidget().ToSharedRef())
218 Вызывает SetOwner(SlotOwner)
```

<a id="sym-1570897"></a>

## ISlateSoundDevice::PlaySound

Source/Runtime/SlateCore/Public/Sound/ISlateSoundDevice.h, строка 13 · prototype

```
void ISlateSoundDevice::PlaySound(const FSlateSound & Sound,int32 UserIndex=0) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570898"></a>

## ISlateSoundDevice::GetSoundDuration

Source/Runtime/SlateCore/Public/Sound/ISlateSoundDevice.h, строка 16 · prototype

```
float ISlateSoundDevice::GetSoundDuration(const FSlateSound & Sound) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570899"></a>

## ISlateSoundDevice::~ISlateSoundDevice

Source/Runtime/SlateCore/Public/Sound/ISlateSoundDevice.h, строка 19 · prototype

```
ISlateSoundDevice::~ISlateSoundDevice()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570900"></a>

## FNullSlateSoundDevice::PlaySound

Source/Runtime/SlateCore/Public/Sound/NullSlateSoundDevice.h, строка 15 · prototype

```
void FNullSlateSoundDevice::PlaySound(const FSlateSound &,int32) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567379)

<a id="sym-1570901"></a>

## FNullSlateSoundDevice::GetSoundDuration

Source/Runtime/SlateCore/Public/Sound/NullSlateSoundDevice.h, строка 16 · prototype

```
float FNullSlateSoundDevice::GetSoundDuration(const FSlateSound & Sound) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567380)

<a id="sym-1570902"></a>

## FNullSlateSoundDevice::~FNullSlateSoundDevice

Source/Runtime/SlateCore/Public/Sound/NullSlateSoundDevice.h, строка 17 · prototype

```
FNullSlateSoundDevice::~FNullSlateSoundDevice()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567381)

<a id="sym-1570903"></a>

## FSlateSound::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 17 · prototype

```
FSlateSound::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1570904"></a>

## FSlateSound::FSlateSound

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 25 · prototype

```
FSlateSound::FSlateSound(const FSlateSound &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567383)

Комментарий исходника

```
Default copy constructor.
```

<a id="sym-1570905"></a>

## FSlateSound::operator =

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 28 · prototype

```
FSlateSound & FSlateSound::operator =(const FSlateSound &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567384)

Комментарий исходника

```
Default copy-assignment operator.
```

<a id="sym-1570906"></a>

## FSlateSound::GetResourceObject

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 37 · prototype

```
UObject * FSlateSound::GetResourceObject() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567385)

Комментарий исходника

```
Get the resource object associated with this sound

@note Ensure that you only access the resource as a USoundBase 
@return The resource object, or null if this sound resource is empty
```

<a id="sym-1570907"></a>

## FSlateSound::SetResourceObject

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 42 · function

```
void FSlateSound::SetResourceObject(class UObject * InResourceObject)
```

Выполняет присваивание ResourceObject из InResourceObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в ResourceObject значение InResourceObject
```

<a id="sym-1570908"></a>

## FSlateSound::StripLegacyData_DEPRECATED

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 50 · prototype

```
void FSlateSound::StripLegacyData_DEPRECATED()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567387)

Комментарий исходника

```
Used when updating the ResourceObject within an FSlateSound from the editor to clear out any legacy data that may be set.
```

<a id="sym-1570909"></a>

## FSlateSound::SerializeFromMismatchedTag

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 55 · prototype

```
bool FSlateSound::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567386)

Комментарий исходника

```
Used to upgrade a FName property to a FSlateSound property
```

<a id="sym-1570910"></a>

## FSlateSound::FromName_DEPRECATED

Source/Runtime/SlateCore/Public/Sound/SlateSound.h, строка 66 · prototype

```
FSlateSound FSlateSound::FromName_DEPRECATED(const FName & SoundName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567388)

Комментарий исходника

```
Construct a FSlateSound from a FName

@note This functionality is deprecated and should only be used for upgrading old data
@param SoundName The name of the sound to load, eg) SoundCue'/Game/QA_Assets/Sound/TEST_Music_Ambient.TEST_Music_Ambient'
@return An FSlateSound object with a ResourceObject pointer that's either set the given sound, or points to null if the sound could not be found
```

<a id="sym-1570911"></a>

## FAppStyle::Get

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 28 · prototype

```
const ISlateStyle & FAppStyle::Get()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567389)

<a id="sym-1570912"></a>

## FAppStyle::GetAppStyleSetName

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 30 · prototype

```
const FName FAppStyle::GetAppStyleSetName()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567391)

<a id="sym-1570913"></a>

## FAppStyle::SetAppStyleSetName

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 31 · prototype

```
void FAppStyle::SetAppStyleSetName(const FName & InName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567390)

<a id="sym-1570914"></a>

## FAppStyle::SetAppStyleSet

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 33 · prototype

```
void FAppStyle::SetAppStyleSet(const ISlateStyle & InStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567392)

<a id="sym-1570915"></a>

## FAppStyle::GetWidgetStyle

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 36 · function

```
const T & FAppStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Границы Ctags · строки 36–39

```
38 Возвращает FAppStyle::Get().GetWidgetStyle< T >(PropertyName, Specifier)
```

<a id="sym-1570916"></a>

## FAppStyle::GetFloat

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 41 · function

```
float FAppStyle::GetFloat(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

AST · строки 41–44

```
43 Возвращает FAppStyle::Get().GetFloat(PropertyName, Specifier)
```

<a id="sym-1570917"></a>

## FAppStyle::GetVector

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 46 · function

```
UE::Slate::FDeprecateVector2DResult FAppStyle::GetVector(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

AST · строки 46–49

```
48 Возвращает FAppStyle::Get().GetVector(PropertyName, Specifier)
```

<a id="sym-1570918"></a>

## FAppStyle::GetColor

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 51 · function

```
const FLinearColor & FAppStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Границы Ctags · строки 51–54

```
53 Возвращает FAppStyle::Get().GetColor(PropertyName, Specifier)
```

<a id="sym-1570919"></a>

## FAppStyle::GetSlateColor

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 56 · function

```
const FSlateColor FAppStyle::GetSlateColor(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

AST · строки 56–59

```
58 Возвращает FAppStyle::Get().GetSlateColor(PropertyName, Specifier)
```

<a id="sym-1570920"></a>

## FAppStyle::GetMargin

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 61 · function

```
const FMargin & FAppStyle::GetMargin(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Границы Ctags · строки 61–64

```
63 Возвращает FAppStyle::Get().GetMargin(PropertyName, Specifier)
```

<a id="sym-1570921"></a>

## FAppStyle::GetBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 66 · function

```
const FSlateBrush * FAppStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

AST · строки 66–69

```
68 Возвращает FAppStyle::Get().GetBrush(PropertyName, Specifier)
```

<a id="sym-1570922"></a>

## FAppStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 71 · function

```
const TSharedPtr<FSlateDynamicImageBrush> FAppStyle::GetDynamicImageBrush(FName BrushTemplate,FName TextureName,const ANSICHAR * Specifier=NULL)
```

AST · строки 71–74

```
73 Возвращает FAppStyle::Get().GetDynamicImageBrush(BrushTemplate, TextureName, Specifier)
```

<a id="sym-1570923"></a>

## FAppStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 76 · function

```
const TSharedPtr<FSlateDynamicImageBrush> FAppStyle::GetDynamicImageBrush(FName BrushTemplate,const ANSICHAR * Specifier,class UTexture2D * TextureResource,FName TextureName)
```

AST · строки 76–79

```
78 Возвращает FAppStyle::Get().GetDynamicImageBrush(BrushTemplate, Specifier, TextureResource, TextureName)
```

<a id="sym-1570924"></a>

## FAppStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 81 · function

```
const TSharedPtr<FSlateDynamicImageBrush> FAppStyle::GetDynamicImageBrush(FName BrushTemplate,class UTexture2D * TextureResource,FName TextureName)
```

AST · строки 81–84

```
83 Возвращает FAppStyle::Get().GetDynamicImageBrush(BrushTemplate, TextureResource, TextureName)
```

<a id="sym-1570925"></a>

## FAppStyle::GetSound

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 86 · function

```
const FSlateSound & FAppStyle::GetSound(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Границы Ctags · строки 86–89

```
88 Возвращает FAppStyle::Get().GetSound(PropertyName, Specifier)
```

<a id="sym-1570926"></a>

## FAppStyle::GetFontStyle

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 91 · function

```
FSlateFontInfo FAppStyle::GetFontStyle(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

AST · строки 91–94

```
93 Возвращает FAppStyle::Get().GetFontStyle(PropertyName, Specifier)
```

<a id="sym-1570927"></a>

## FAppStyle::GetDefaultBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 96 · function

```
const FSlateBrush * FAppStyle::GetDefaultBrush()
```

AST · строки 96–99

```
98 Возвращает FAppStyle::Get().GetDefaultBrush()
```

<a id="sym-1570928"></a>

## FAppStyle::GetNoBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 101 · function

```
const FSlateBrush * FAppStyle::GetNoBrush()
```

Возвращает результат FStyleDefaults::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1570929"></a>

## FAppStyle::GetOptionalBrush

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 106 · function

```
const FSlateBrush * FAppStyle::GetOptionalBrush(FName PropertyName,const ANSICHAR * Specifier=NULL,const FSlateBrush * const DefaultBrush=FStyleDefaults::GetNoBrush ())
```

AST · строки 106–109

```
108 Возвращает FAppStyle::Get().GetOptionalBrush(PropertyName, Specifier, DefaultBrush)
```

<a id="sym-1570930"></a>

## FAppStyle::Join

Source/Runtime/SlateCore/Public/Styling/AppStyle.h, строка 120 · function

```
FName FAppStyle::Join(FName A,const ANSICHAR * B)
```

AST · строки 120–130

```
122 Если (B == NULL)
124   Возвращает A
126 Иначе
128   Возвращает FName(*(A.ToString() + B))
```

<a id="sym-1570931"></a>

## FCoreStyle::Create

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 18 · prototype

```
TSharedRef<class ISlateStyle> FCoreStyle::Create(const FName & InStyleSetName="CoreStyle")
```

Реализация для этой записи пока не установлена.

<a id="sym-1570932"></a>

## FCoreStyle::Get

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 33 · function

```
const ISlateStyle & FCoreStyle::Get()
```

Возвращает результат FAppStyle::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–36

```
35 Возвращает FAppStyle::Get()
```

<a id="sym-1570933"></a>

## FCoreStyle::GetCoreStyle

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 39 · function

```
const ISlateStyle & FCoreStyle::GetCoreStyle()
```

Границы Ctags · строки 39–42

```
41 Возвращает *(Instance.Get())
```

<a id="sym-1570934"></a>

## FCoreStyle::GetDefaultFont

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 45 · prototype

```
TSharedRef<const FCompositeFont> FCoreStyle::GetDefaultFont()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567395)

Комментарий исходника

```
Get the default font for Slate
```

<a id="sym-1570935"></a>

## FCoreStyle::GetIconFont

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 48 · prototype

```
TSharedRef<const FCompositeFont> FCoreStyle::GetIconFont()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567396)

Комментарий исходника

```
Get the icon font for Slate (works only in Editor, otherwise the DefaultFont is returned)
```

<a id="sym-1570936"></a>

## FCoreStyle::GetDefaultFontStyle

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 51 · prototype

```
FSlateFontInfo FCoreStyle::GetDefaultFontStyle(const FName InTypefaceFontName,const float InSize,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567397)

Комментарий исходника

```
Get a font style using the default font for Slate
```

<a id="sym-1570937"></a>

## FCoreStyle::GetRegularIconFontStyle

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 54 · prototype

```
FSlateFontInfo FCoreStyle::GetRegularIconFontStyle(const float InSize,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567398)

Комментарий исходника

```
Get a font style using the icon font for Slate (always using "Regular" typeface
```

<a id="sym-1570938"></a>

## FCoreStyle::ResetToDefault

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 56 · prototype

```
void FCoreStyle::ResetToDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567399)

<a id="sym-1570939"></a>

## FCoreStyle::SetSelectorColor

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 59 · prototype

```
void FCoreStyle::SetSelectorColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567400)

Комментарий исходника

```
Used to override the default selection colors
```

<a id="sym-1570940"></a>

## FCoreStyle::SetSelectionColor

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 60 · prototype

```
void FCoreStyle::SetSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567401)

<a id="sym-1570941"></a>

## FCoreStyle::SetInactiveSelectionColor

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 61 · prototype

```
void FCoreStyle::SetInactiveSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567402)

<a id="sym-1570942"></a>

## FCoreStyle::SetPressedSelectionColor

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 62 · prototype

```
void FCoreStyle::SetPressedSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567403)

<a id="sym-1570943"></a>

## FCoreStyle::SetFocusBrush

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 63 · prototype

```
void FCoreStyle::SetFocusBrush(FSlateBrush * NewBrush)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567404)

<a id="sym-1570944"></a>

## FCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 66 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FCoreStyle::GetDynamicImageBrush(FName BrushTemplate,FName TextureName,const ANSICHAR * Specifier=nullptr)
```

Комментарий исходника

```
todo: jdale - These are only here because of UTouchInterface::Activate and the fact that GetDynamicImageBrush is non-const
```

<a id="sym-1570945"></a>

## FCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 67 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FCoreStyle::GetDynamicImageBrush(FName BrushTemplate,const ANSICHAR * Specifier,class UTexture2D * TextureResource,FName TextureName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567407)

<a id="sym-1570946"></a>

## FCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 68 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FCoreStyle::GetDynamicImageBrush(FName BrushTemplate,class UTexture2D * TextureResource,FName TextureName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567408)

<a id="sym-1570947"></a>

## FCoreStyle::IsStarshipStyle

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 74 · function

```
bool FCoreStyle::IsStarshipStyle()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1570948"></a>

## FCoreStyle::IsInitialized

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 76 · function

```
bool FCoreStyle::IsInitialized()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Instance.IsValid()
```

<a id="sym-1570949"></a>

## FCoreStyle::SetStyle

Source/Runtime/SlateCore/Public/Styling/CoreStyle.h, строка 80 · prototype

```
void FCoreStyle::SetStyle(const TSharedRef<class ISlateStyle> & NewStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567409)

<a id="sym-1570950"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetButtonStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 24 · function

```
const FButtonStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetButtonStyle() const
```

Границы Ctags · строки 24–24

```
24 Возвращает ButtonStyle
```

<a id="sym-1570951"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetCheckboxStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 26 · function

```
const FCheckBoxStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetCheckboxStyle() const
```

Границы Ctags · строки 26–26

```
26 Возвращает CheckboxStyle
```

<a id="sym-1570952"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetCircularThrobberBrushStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 28 · function

```
const FSlateBrush & UE::Slate::Private::FDefaultStyleCache::FStyles::GetCircularThrobberBrushStyle() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CircularThrobberBrushStyle
```

<a id="sym-1570953"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetComboBoxStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 30 · function

```
const FComboBoxStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetComboBoxStyle() const
```

Границы Ctags · строки 30–30

```
30 Возвращает ComboBoxStyle
```

<a id="sym-1570954"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetEditableTextStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 32 · function

```
const FEditableTextStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetEditableTextStyle() const
```

Границы Ctags · строки 32–32

```
32 Возвращает EditableTextStyle
```

<a id="sym-1570955"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetEditableTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 34 · function

```
const FEditableTextBoxStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetEditableTextBoxStyle() const
```

Границы Ctags · строки 34–34

```
34 Возвращает EditableTextBoxStyle
```

<a id="sym-1570956"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetExpandableAreaStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 36 · function

```
const FExpandableAreaStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetExpandableAreaStyle() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ExpandableAreaStyle
```

<a id="sym-1570957"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetExpandableAreaBorderBrush

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 37 · function

```
const FSlateBrush & UE::Slate::Private::FDefaultStyleCache::FStyles::GetExpandableAreaBorderBrush() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ExpandableAreaBorderBrush
```

<a id="sym-1570958"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetListViewStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 39 · function

```
const FTableViewStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetListViewStyle() const
```

Границы Ctags · строки 39–39

```
39 Возвращает ListViewStyle
```

<a id="sym-1570959"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetProgressBarStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 41 · function

```
const FProgressBarStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetProgressBarStyle() const
```

Границы Ctags · строки 41–41

```
41 Возвращает ProgressBarStyle
```

<a id="sym-1570960"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetScrollBarStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 43 · function

```
const FScrollBarStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetScrollBarStyle() const
```

Границы Ctags · строки 43–43

```
43 Возвращает ScrollBarStyle
```

<a id="sym-1570961"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetScrollBoxStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 45 · function

```
const FScrollBoxStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetScrollBoxStyle() const
```

Границы Ctags · строки 45–45

```
45 Возвращает ScrollBoxStyle
```

<a id="sym-1570962"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetSliderStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 47 · function

```
const FSliderStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetSliderStyle() const
```

Границы Ctags · строки 47–47

```
47 Возвращает SliderStyle
```

<a id="sym-1570963"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetSpinBoxStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 49 · function

```
const FSpinBoxStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetSpinBoxStyle() const
```

Границы Ctags · строки 49–49

```
49 Возвращает SpinBoxStyle
```

<a id="sym-1570964"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetTableRowStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 51 · function

```
const FTableRowStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetTableRowStyle() const
```

Границы Ctags · строки 51–51

```
51 Возвращает TableRowStyle
```

<a id="sym-1570965"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetThrobberBrush

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 53 · function

```
const FSlateBrush & UE::Slate::Private::FDefaultStyleCache::FStyles::GetThrobberBrush() const
```

Границы Ctags · строки 53–53

```
53 Возвращает ThrobberBrush
```

<a id="sym-1570966"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 55 · function

```
const FTextBlockStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetTextBlockStyle() const
```

Границы Ctags · строки 55–55

```
55 Возвращает TextBlockStyle
```

<a id="sym-1570967"></a>

## UE::Slate::Private::FDefaultStyleCache::FStyles::GetTreeViewStyle

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 57 · function

```
const FTableViewStyle & UE::Slate::Private::FDefaultStyleCache::FStyles::GetTreeViewStyle() const
```

Границы Ctags · строки 57–57

```
57 Возвращает TreeViewStyle
```

<a id="sym-1570968"></a>

## UE::Slate::Private::FDefaultStyleCache::GetRuntime

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 101 · function

```
const FStyles & UE::Slate::Private::FDefaultStyleCache::GetRuntime()
```

Границы Ctags · строки 101–101

```
101 Возвращает Get().Runtime
```

<a id="sym-1570969"></a>

## UE::Slate::Private::FDefaultStyleCache::GetEditor

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 104 · function

```
const FStyles & UE::Slate::Private::FDefaultStyleCache::GetEditor()
```

Границы Ctags · строки 104–104

```
104 Возвращает Get().Editor
```

<a id="sym-1570970"></a>

## UE::Slate::Private::FDefaultStyleCache::Get

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 110 · prototype

```
FDefaultStyleCache & UE::Slate::Private::FDefaultStyleCache::Get()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567410)

Комментарий исходника

```
Singleton getter, however private used since GetRuntime & GetEditor is preferred for styles
```

<a id="sym-1570971"></a>

## UE::Slate::Private::FDefaultStyleCache::FDefaultStyleCache

Source/Runtime/SlateCore/Public/Styling/DefaultStyleCache.h, строка 114 · prototype

```
UE::Slate::Private::FDefaultStyleCache::FDefaultStyleCache()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567411)

<a id="sym-1570972"></a>

## ISlateStyle::ISlateStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 21 · function

```
ISlateStyle::ISlateStyle()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1570973"></a>

## ISlateStyle::~ISlateStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 25 · prototype

```
ISlateStyle::~ISlateStyle()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1570974"></a>

## ISlateStyle::GetStyleSetName

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 28 · prototype

```
const FName & ISlateStyle::GetStyleSetName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570975"></a>

## ISlateStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 34 · prototype

```
void ISlateStyle::GetResources(TArray<const FSlateBrush * > & OutResources) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570976"></a>

## ISlateStyle::GetContentRootDir

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 35 · prototype

```
FString ISlateStyle::GetContentRootDir() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570977"></a>

## ISlateStyle::GetEntriesUsingBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 44 · prototype

```
TArray<FName> ISlateStyle::GetEntriesUsingBrush(const FName BrushName) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570978"></a>

## ISlateStyle::GetWidgetStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 52 · function

```
const WidgetStyleType & ISlateStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier,const WidgetStyleType * DefaultValue,bool bWarnIfNotFound) const
```

Границы Ctags · строки 52–62

```
54 Объявляет — const FSlateWidgetStyle* ExistingStyle = GetWidgetStyleInternal(WidgetStyleType::TypeName, Join( PropertyName, Specifier ), DefaultValue, bWarnIfNotFound);
56 Если ( ExistingStyle == nullptr )
58   Возвращает WidgetStyleType::GetDefault()
61 Возвращает *static_cast< const WidgetStyleType* >( ExistingStyle )
```

<a id="sym-1570979"></a>

## ISlateStyle::GetWidgetStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 70 · function

```
const WidgetStyleType & ISlateStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr,const WidgetStyleType * DefaultValue=nullptr) const
```

Границы Ctags · строки 70–73

```
72 Возвращает GetWidgetStyle< WidgetStyleType >( PropertyName, Specifier, DefaultValue, DefaultValue == nullptr )
```

<a id="sym-1570980"></a>

## ISlateStyle::HasWidgetStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 76 · function

```
bool ISlateStyle::HasWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr) const
```

AST · строки 76–80

```
78 Объявляет — const bool bWarnIfNotFound = false;
79 Возвращает GetWidgetStyleInternal( WidgetStyleType::TypeName, Join( PropertyName, Specifier ), nullptr, bWarnIfNotFound) != nullptr
```

<a id="sym-1570981"></a>

## ISlateStyle::GetWidgetStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 82 · function

```
const FSlateWidgetStyle * ISlateStyle::GetWidgetStyle(const FName & WidgetStyleTypeName,FName PropertyName,const ANSICHAR * Specifier=nullptr,const FSlateWidgetStyle * DefaultValue=nullptr,bool bWarnIfNotFound=true) const
```

AST · строки 82–92

```
84 Объявляет — const FSlateWidgetStyle* ExistingStyle = GetWidgetStyleInternal(WidgetStyleTypeName, Join( PropertyName, Specifier ), DefaultValue, bWarnIfNotFound);
86 Если ( ExistingStyle == nullptr )
88   Возвращает DefaultValue
91 Возвращает ExistingStyle ? ExistingStyle : DefaultValue
```

<a id="sym-1570982"></a>

## ISlateStyle::GetFloat

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 101 · prototype

```
float ISlateStyle::GetFloat(const FName PropertyName,const ANSICHAR * Specifier=nullptr,float DefaultValue=FStyleDefaults::GetFloat (),const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570983"></a>

## ISlateStyle::GetVector

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 110 · prototype

```
UE::Slate::FDeprecateVector2DResult ISlateStyle::GetVector(const FName PropertyName,const ANSICHAR * Specifier=nullptr,UE::Slate::FDeprecateVector2DParameter DefaultValue=FStyleDefaults::GetVector2D (),const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570984"></a>

## ISlateStyle::GetColor

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 119 · prototype

```
const FLinearColor & ISlateStyle::GetColor(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FLinearColor & DefaultValue=FStyleDefaults::GetColor (),const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570985"></a>

## ISlateStyle::GetSlateColor

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 128 · prototype

```
const FSlateColor ISlateStyle::GetSlateColor(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FSlateColor & DefaultValue=FStyleDefaults::GetSlateColor (),const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570986"></a>

## ISlateStyle::GetMargin

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 137 · prototype

```
const FMargin & ISlateStyle::GetMargin(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FMargin & DefaultValue=FStyleDefaults::GetMargin (),const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570987"></a>

## ISlateStyle::GetBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 145 · prototype

```
const FSlateBrush * ISlateStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570988"></a>

## ISlateStyle::GetOptionalBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 156 · prototype

```
const FSlateBrush * ISlateStyle::GetOptionalBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FSlateBrush * const DefaultBrush=FStyleDefaults::GetNoBrush ()) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570989"></a>

## ISlateStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 158 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> ISlateStyle::GetDynamicImageBrush(const FName BrushTemplate,const FName TextureName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570990"></a>

## ISlateStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 160 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> ISlateStyle::GetDynamicImageBrush(const FName BrushTemplate,const ANSICHAR * Specifier,UTexture2D * TextureResource,const FName TextureName,const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570991"></a>

## ISlateStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 162 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> ISlateStyle::GetDynamicImageBrush(const FName BrushTemplate,UTexture2D * TextureResource,const FName TextureName,const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570992"></a>

## ISlateStyle::GetDefaultBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 168 · prototype

```
FSlateBrush * ISlateStyle::GetDefaultBrush() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570993"></a>

## ISlateStyle::GetSound

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 171 · prototype

```
const FSlateSound & ISlateStyle::GetSound(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570994"></a>

## ISlateStyle::GetFontStyle

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 179 · prototype

```
FSlateFontInfo ISlateStyle::GetFontStyle(const FName PropertyName,const ANSICHAR * Specifier=nullptr) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570995"></a>

## ISlateStyle::Join

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 181 · function

```
FName ISlateStyle::Join(FName A,const ANSICHAR * B)
```

AST · строки 181–191

```
183 Если ( B == nullptr )
185   Возвращает A
187 Иначе
189   Возвращает FName( *( A.ToString() + B ) )
```

<a id="sym-1570996"></a>

## ISlateStyle::GetStyleKeys

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 193 · prototype

```
TSet<FName> ISlateStyle::GetStyleKeys() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570997"></a>

## ISlateStyle::GetWidgetStyleNames

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 195 · function

```
const TSet<FName> & ISlateStyle::GetWidgetStyleNames() const
```

Границы Ctags · строки 195–199

```
197 Объявляет — static TSet<FName> Dummy;
198 Возвращает Dummy
```

<a id="sym-1570998"></a>

## ISlateStyle::GetWidgetStyleInternal

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 224 · prototype

```
const FSlateWidgetStyle * ISlateStyle::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1570999"></a>

## ISlateStyle::Log

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 229 · prototype

```
void ISlateStyle::Log(EStyleMessageSeverity Severity,const FText & Message) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571000"></a>

## ISlateStyle::LogMissingResource

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 231 · prototype

```
void ISlateStyle::LogMissingResource(EStyleMessageSeverity Severity,const FText & Message,const FName & MissingResource) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

