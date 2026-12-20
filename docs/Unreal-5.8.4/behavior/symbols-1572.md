# Записи 1571001–1572000

[По модулям](README.md) · [Предыдущий том](symbols-1571.md) · [Следующий том](symbols-1573.md)

<a id="sym-1571001"></a>

## ISlateStyle::MakeDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/ISlateStyle.h, строка 233 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> ISlateStyle::MakeDynamicImageBrush(const FName BrushTemplate,UTexture2D * TextureResource,const FName TextureName) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571002"></a>

## FSegmentedControlStyle::FSegmentedControlStyle

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 19 · prototype

```
GENERATED_USTRUCT_BODY () FSegmentedControlStyle::FSegmentedControlStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571003"></a>

## FSegmentedControlStyle::~FSegmentedControlStyle

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 21 · prototype

```
FSegmentedControlStyle::~FSegmentedControlStyle()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571004"></a>

## FSegmentedControlStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 23 · prototype

```
void FSegmentedControlStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567413)

<a id="sym-1571005"></a>

## FSegmentedControlStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 26 · function

```
const FName FSegmentedControlStyle::GetTypeName() const
```

AST · строки 26–26

```
26 Возвращает TypeName
```

<a id="sym-1571006"></a>

## FSegmentedControlStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 28 · prototype

```
const FSegmentedControlStyle & FSegmentedControlStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567414)

<a id="sym-1571007"></a>

## FSegmentedControlStyle::SetControlStyle

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 35 · function

```
FSegmentedControlStyle & FSegmentedControlStyle::SetControlStyle(const FCheckBoxStyle & InStyle)
```

Границы Ctags · строки 35–35

```
35 Записывает в ControlStyle значение InStyle
35 Возвращает *this
```

<a id="sym-1571008"></a>

## FSegmentedControlStyle::SetFirstControlStyle

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 42 · function

```
FSegmentedControlStyle & FSegmentedControlStyle::SetFirstControlStyle(const FCheckBoxStyle & InStyle)
```

Границы Ctags · строки 42–42

```
42 Записывает в FirstControlStyle значение InStyle
42 Возвращает *this
```

<a id="sym-1571009"></a>

## FSegmentedControlStyle::SetLastControlStyle

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 49 · function

```
FSegmentedControlStyle & FSegmentedControlStyle::SetLastControlStyle(const FCheckBoxStyle & InStyle)
```

Границы Ctags · строки 49–49

```
49 Записывает в LastControlStyle значение InStyle
49 Возвращает *this
```

<a id="sym-1571010"></a>

## FSegmentedControlStyle::SetBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 54 · function

```
FSegmentedControlStyle & FSegmentedControlStyle::SetBackgroundBrush(const FSlateBrush & InBrush)
```

Границы Ctags · строки 54–54

```
54 Записывает в BackgroundBrush значение InBrush
54 Возвращает *this
```

<a id="sym-1571011"></a>

## FSegmentedControlStyle::SetUniformPadding

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 61 · function

```
FSegmentedControlStyle & FSegmentedControlStyle::SetUniformPadding(const FMargin & InMargin)
```

Границы Ctags · строки 61–61

```
61 Записывает в UniformPadding значение InMargin
61 Возвращает *this
```

<a id="sym-1571012"></a>

## FSegmentedControlStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SegmentedControlStyle.h, строка 67 · function

```
void FSegmentedControlStyle::UnlinkColors()
```

AST · строки 67–73

```
69 Вызывает ControlStyle.UnlinkColors()
70 Вызывает FirstControlStyle.UnlinkColors()
71 Вызывает LastControlStyle.UnlinkColors()
72 Вызывает BackgroundBrush.UnlinkColors()
```

<a id="sym-1571013"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 134 · function

```
GENERATED_USTRUCT_BODY () FSlateBrushOutlineSettings::FSlateBrushOutlineSettings()
```

AST · строки 134–140

```
135 Инициализирует — : CornerRadii(FVector4(0.0, 0.0, 0.0, 0.0)) , Color(FLinearColor::Transparent) , Width(0.0) , RoundingType(ESlateBrushRoundingType::HalfHeightRadius) , bUseBrushTransparency(false)
140 Пустое тело функции.
```

<a id="sym-1571014"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 142 · function

```
FSlateBrushOutlineSettings::FSlateBrushOutlineSettings(float InUniformRadius)
```

AST · строки 142–148

```
143 Инициализирует — : CornerRadii(FVector4(InUniformRadius, InUniformRadius, InUniformRadius, InUniformRadius)) , Color(FLinearColor::Transparent) , Width(0.0) , RoundingType(ESlateBrushRoundingType::FixedRadius) , bUseBrushTransparency(false)
148 Пустое тело функции.
```

<a id="sym-1571015"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 150 · function

```
FSlateBrushOutlineSettings::FSlateBrushOutlineSettings(FVector4 InRadius)
```

AST · строки 150–156

```
151 Инициализирует — : CornerRadii(InRadius) , Color(FLinearColor::Transparent) , Width(0.0) , RoundingType(ESlateBrushRoundingType::FixedRadius) , bUseBrushTransparency(false)
156 Пустое тело функции.
```

<a id="sym-1571016"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 158 · function

```
FSlateBrushOutlineSettings::FSlateBrushOutlineSettings(const FSlateColor & InColor,float InWidth)
```

AST · строки 158–164

```
159 Инициализирует — : CornerRadii(FVector4(0.0, 0.0, 0.0, 0.0)) , Color(InColor) , Width(InWidth) , RoundingType(ESlateBrushRoundingType::HalfHeightRadius) , bUseBrushTransparency(false)
164 Пустое тело функции.
```

<a id="sym-1571017"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 166 · function

```
FSlateBrushOutlineSettings::FSlateBrushOutlineSettings(float InUniformRadius,const FSlateColor & InColor,float InWidth)
```

AST · строки 166–172

```
167 Инициализирует — : CornerRadii(FVector4(InUniformRadius, InUniformRadius, InUniformRadius, InUniformRadius)) , Color(InColor) , Width(InWidth) , RoundingType(ESlateBrushRoundingType::FixedRadius) , bUseBrushTransparency(false)
172 Пустое тело функции.
```

<a id="sym-1571018"></a>

## FSlateBrushOutlineSettings::FSlateBrushOutlineSettings

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 174 · function

```
FSlateBrushOutlineSettings::FSlateBrushOutlineSettings(FVector4 InRadius,const FSlateColor & InColor,float InWidth)
```

AST · строки 174–180

```
175 Инициализирует — : CornerRadii(InRadius) , Color(InColor) , Width(InWidth) , RoundingType(ESlateBrushRoundingType::FixedRadius) , bUseBrushTransparency(false)
180 Пустое тело функции.
```

<a id="sym-1571019"></a>

## FSlateBrushOutlineSettings::operator ==

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 189 · function

```
bool FSlateBrushOutlineSettings::operator ==(const FSlateBrushOutlineSettings & Other) const
```

AST · строки 189–196

```
191 Возвращает CornerRadii == Other.CornerRadii && Color == Other.Color && Width == Other.Width && RoundingType == Other.RoundingType && bUseBrushTransparency == Other.bUseBrushTransparency
```

<a id="sym-1571020"></a>

## FSlateBrushFixLayout::~FSlateBrushFixLayout

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 228 · prototype

```
FSlateBrushFixLayout::~FSlateBrushFixLayout()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571021"></a>

## FSlateBrush::FSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 285 · prototype

```
FSlateBrush::FSlateBrush()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567415)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1571022"></a>

## FSlateBrush::~FSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 287 · prototype

```
FSlateBrush::~FSlateBrush()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571023"></a>

## FSlateBrush::GetImageSize

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 291 · function

```
UE::Slate::FDeprecateVector2DResult FSlateBrush::GetImageSize() const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами ImageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает UE::Slate::FDeprecateVector2DResult(ImageSize)
```

<a id="sym-1571024"></a>

## FSlateBrush::SetImageSize

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 292 · function

```
void FSlateBrush::SetImageSize(UE::Slate::FDeprecateVector2DParameter InImageSize)
```

Выполняет присваивание ImageSize из InImageSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в ImageSize значение InImageSize
```

<a id="sym-1571025"></a>

## FSlateBrush::GetMargin

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 294 · function

```
const FMargin & FSlateBrush::GetMargin() const
```

Границы Ctags · строки 294–294

```
294 Возвращает Margin
```

<a id="sym-1571026"></a>

## FSlateBrush::GetTiling

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 296 · function

```
ESlateBrushTileType::Type FSlateBrush::GetTiling() const
```

AST · строки 296–296

```
296 Возвращает Tiling
```

<a id="sym-1571027"></a>

## FSlateBrush::GetMirroring

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 298 · function

```
ESlateBrushMirrorType::Type FSlateBrush::GetMirroring() const
```

AST · строки 298–298

```
298 Возвращает Mirroring
```

<a id="sym-1571028"></a>

## FSlateBrush::GetImageType

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 300 · function

```
ESlateBrushImageType::Type FSlateBrush::GetImageType() const
```

AST · строки 300–300

```
300 Возвращает ImageType
```

<a id="sym-1571029"></a>

## FSlateBrush::GetDrawType

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 302 · function

```
ESlateBrushDrawType::Type FSlateBrush::GetDrawType() const
```

AST · строки 302–302

```
302 Возвращает DrawAs
```

<a id="sym-1571030"></a>

## FSlateBrush::GetResourceName

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 309 · function

```
const FName FSlateBrush::GetResourceName() const
```

AST · строки 309–314

```
311 Возвращает ( ( ResourceName != NAME_None ) || ( ResourceObject == nullptr ) ) ? ResourceName : ResourceObject->GetFName()
```

<a id="sym-1571031"></a>

## FSlateBrush::GetResourceObject

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 323 · function

```
class:UObject * FSlateBrush::GetResourceObject() const
```

AST · строки 323–326

```
325 Возвращает ResourceObject
```

<a id="sym-1571032"></a>

## FSlateBrush::SetResourceObject

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 331 · prototype

```
void FSlateBrush::SetResourceObject(class UObject * InResourceObject)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567423)

Комментарий исходника

```
Sets the UObject that represents the brush resource.
```

<a id="sym-1571033"></a>

## FSlateBrush::GetTint

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 339 · function

```
FLinearColor FSlateBrush::GetTint(const FWidgetStyle & InWidgetStyle) const
```

Возвращает результат TintColor.GetColor с аргументами InWidgetStyle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает TintColor.GetColor(InWidgetStyle)
```

<a id="sym-1571034"></a>

## FSlateBrush::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 348 · function

```
void FSlateBrush::UnlinkColors()
```

Передаёт управление TintColor.Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает TintColor.Unlink()
```

<a id="sym-1571035"></a>

## FSlateBrush::HasUObject

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 358 · function

```
bool FSlateBrush::HasUObject() const
```

AST · строки 358–361

```
360 Возвращает (ResourceObject != nullptr) || (bHasUObject_DEPRECATED)
```

<a id="sym-1571036"></a>

## FSlateBrush::IsDynamicallyLoaded

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 368 · function

```
bool FSlateBrush::IsDynamicallyLoaded() const
```

AST · строки 368–371

```
370 Возвращает bIsDynamicallyLoaded
```

<a id="sym-1571037"></a>

## FSlateBrush::GetUVRegion

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 378 · function

```
UE::Slate::FDeprecateBox2D FSlateBrush::GetUVRegion() const
```

AST · строки 378–381

```
380 Возвращает UVRegion
```

<a id="sym-1571038"></a>

## FSlateBrush::SetUVRegion

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 388 · function

```
void FSlateBrush::SetUVRegion(const FBox2d & InUVRegion)
```

AST · строки 388–391

```
390 Записывает в UVRegion значение FBox2f(InUVRegion)
```

<a id="sym-1571039"></a>

## FSlateBrush::SetUVRegion

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 393 · function

```
void FSlateBrush::SetUVRegion(const FBox2f & InUVRegion)
```

Выполняет присваивание UVRegion из InUVRegion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в UVRegion значение InUVRegion
```

<a id="sym-1571040"></a>

## FSlateBrush::operator ==

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 405 · function

```
bool FSlateBrush::operator ==(const FSlateBrush & Other) const
```

AST · строки 405–418

```
407 Возвращает ImageSize == Other.ImageSize && DrawAs == Other.DrawAs && Margin == Other.Margin && TintColor == Other.TintColor && Tiling == Other.Tiling && Mirroring == Other.Mirroring && ResourceObject == Other.ResourceObject && ResourceName == Other.ResourceName && bIsDynamicallyLoaded == Other.bIsDynamicallyLoaded && UVRegion == Other.UVRegion && (DrawAs != ESlateBrushDrawType::RoundedBox || OutlineSettings == Other.OutlineSettings)
```

<a id="sym-1571041"></a>

## FSlateBrush::operator !=

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 427 · function

```
bool FSlateBrush::operator !=(const FSlateBrush & Other) const
```

AST · строки 427–430

```
429 Возвращает !(*this == Other)
```

<a id="sym-1571042"></a>

## FSlateBrush::AddReferencedObjects

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 433 · function

```
void FSlateBrush::AddReferencedObjects(FReferenceCollector & Collector,UObject * ReferencingObject=nullptr)
```

Передаёт управление Collector.AddReferencedObject с аргументами ResourceObject, ReferencingObject. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает Collector.AddReferencedObject(ResourceObject, ReferencingObject)
```

<a id="sym-1571043"></a>

## FSlateBrush::UTextureIdentifier

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 443 · prototype

```
const FString FSlateBrush::UTextureIdentifier()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567419)

Комментарий исходника

```
Gets the identifier for UObject based texture paths.

@return Texture identifier string.
```

<a id="sym-1571044"></a>

## FSlateBrush::GetRenderingResource

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 445 · function

```
const FSlateResourceHandle & FSlateBrush::GetRenderingResource(UE::Slate::FDeprecateVector2DParameter LocalSize,float DrawScale) const
```

Границы Ctags · строки 445–450

```
447 Вызывает UpdateRenderingResource(LocalSize, DrawScale)
449 Возвращает ResourceHandle
```

<a id="sym-1571045"></a>

## FSlateBrush::GetRenderingResource

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 452 · prototype

```
const FSlateResourceHandle & FSlateBrush::GetRenderingResource() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567420)

<a id="sym-1571046"></a>

## FSlateBrush::IsSet

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 454 · function

```
bool FSlateBrush::IsSet() const
```

AST · строки 454–454

```
454 Возвращает bIsSet
```

<a id="sym-1571047"></a>

## FSlateBrush::InvalidateResourceHandle

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 457 · function

```
void FSlateBrush::InvalidateResourceHandle()
```

AST · строки 457–460

```
459 Записывает в ResourceHandle значение FSlateResourceHandle()
```

<a id="sym-1571048"></a>

## FSlateBrush::UpdateRenderingResource

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 464 · prototype

```
void FSlateBrush::UpdateRenderingResource(FVector2f LocalSize,float DrawScale) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567421)

<a id="sym-1571049"></a>

## FSlateBrush::CanRenderResourceObject

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 465 · prototype

```
bool FSlateBrush::CanRenderResourceObject(UObject * InResourceObject) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567422)

<a id="sym-1571050"></a>

## FSlateBrush::FSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 521 · prototype

```
FORCENOINLINE FSlateBrush::FSlateBrush(ESlateBrushDrawType::Type InDrawType,const FName InResourceName,const FMargin & InMargin,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FLinearColor & InTint=FLinearColor::White,UObject * InObjectResource=nullptr,bool bInDynamicallyLoaded=false)
```

Комментарий исходника

```
This constructor is protected; use one of the deriving classes instead.

@param InDrawType      How to draw the texture
@param InResourceName  The name of the resource
@param InMargin        Margin to use in border and box modes
@param InTiling        Tile horizontally/vertically or both? (only in image mode)
@param InImageType	  The type of image
@param InTint		  Tint to apply to the element.
@param InOutlineSettings Optional Outline Border Settings for RoundedBox mode
```

<a id="sym-1571051"></a>

## FSlateBrush::FSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 523 · prototype

```
FORCENOINLINE FSlateBrush::FSlateBrush(ESlateBrushDrawType::Type InDrawType,const FName InResourceName,const FMargin & InMargin,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TSharedRef<FLinearColor> & InTint,UObject * InObjectResource=nullptr,bool bInDynamicallyLoaded=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1571052"></a>

## FSlateBrush::FSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 525 · prototype

```
FORCENOINLINE FSlateBrush::FSlateBrush(ESlateBrushDrawType::Type InDrawType,const FName InResourceName,const FMargin & InMargin,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const FSlateColor & InTint,UObject * InObjectResource=nullptr,bool bInDynamicallyLoaded=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1571053"></a>

## ISlateBrushSource::~ISlateBrushSource

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 533 · prototype

```
ISlateBrushSource::~ISlateBrushSource()
```

Явное объявление · строки 533–533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571054"></a>

## ISlateBrushSource::GetSlateBrush

Source/Runtime/SlateCore/Public/Styling/SlateBrush.h, строка 534 · prototype

```
const FSlateBrush * ISlateBrushSource::GetSlateBrush() const
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571055"></a>

## FSlateColor::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 43 · function

```
FSlateColor::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 43–55

```
55 Пустое тело функции.
```

<a id="sym-1571056"></a>

## FSlateColor::FSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 62 · function

```
FSlateColor::FSlateColor(const FLinearColor & InColor)
```

AST · строки 62–65

```
63 Инициализирует — : SpecifiedColor(InColor) , ColorUseRule(ESlateColorStylingMode::UseColor_Specified)
65 Пустое тело функции.
```

<a id="sym-1571057"></a>

## FSlateColor::FSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 73 · function

```
FSlateColor::FSlateColor(const FColor InColor)
```

AST · строки 73–76

```
74 Инициализирует — : SpecifiedColor(InColor.ReinterpretAsLinear()) , ColorUseRule(ESlateColorStylingMode::UseColor_Specified)
76 Пустое тело функции.
```

<a id="sym-1571058"></a>

## FSlateColor::FSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 84 · function

```
FSlateColor::FSlateColor(const TSharedRef<FLinearColor> & InColor)
```

AST · строки 84–87

```
85 Инициализирует — : SpecifiedColor(*InColor) , ColorUseRule(ESlateColorStylingMode::UseColor_Specified)
87 Пустое тело функции.
```

<a id="sym-1571059"></a>

## FSlateColor::FSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 89 · function

```
FSlateColor::FSlateColor(EStyleColor InColorTableId)
```

AST · строки 89–93

```
90 Инициализирует — : SpecifiedColor() , ColorUseRule(ESlateColorStylingMode::UseColor_ColorTable) , ColorTableId(InColorTableId)
93 Пустое тело функции.
```

<a id="sym-1571060"></a>

## FSlateColor::GetColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 104 · function

```
const FLinearColor & FSlateColor::GetColor(const FWidgetStyle & InWidgetStyle) const
```

Границы Ctags · строки 104–126

```
106 Выбор ветви — switch(ColorUseRule)
108   Ветка default
109   Ветка ESlateColorStylingMode::UseColor_Foreground
110   Ветка ESlateColorStylingMode::UseColor_UseStyle
111     Возвращает InWidgetStyle.GetForegroundColor()
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ESlateColorStylingMode::UseColor_Specified
115     Возвращает SpecifiedColor
116     Выходит из ближайшего цикла или switch — break;
118   Ветка ESlateColorStylingMode::UseColor_ColorTable
119     Возвращает GetColorFromTable()
120     Выходит из ближайшего цикла или switch — break;
122   Ветка ESlateColorStylingMode::UseColor_Foreground_Subdued
123     Возвращает InWidgetStyle.GetSubduedForegroundColor()
124     Выходит из ближайшего цикла или switch — break;
125 Операция — ;
```

<a id="sym-1571061"></a>

## FSlateColor::GetSpecifiedColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 134 · function

```
FLinearColor FSlateColor::GetSpecifiedColor() const
```

AST · строки 134–142

```
136 Если (ColorUseRule == ESlateColorStylingMode::UseColor_ColorTable)
138   Возвращает GetColorFromTable()
141 Возвращает SpecifiedColor
```

<a id="sym-1571062"></a>

## FSlateColor::IsColorSpecified

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 150 · function

```
bool FSlateColor::IsColorSpecified() const
```

AST · строки 150–153

```
152 Возвращает (ColorUseRule == ESlateColorStylingMode::UseColor_Specified) || (ColorUseRule == ESlateColorStylingMode::UseColor_ColorTable)
```

<a id="sym-1571063"></a>

## FSlateColor::Unlink

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 160 · function

```
void FSlateColor::Unlink()
```

AST · строки 160–167

```
162 Если (ColorUseRule == ESlateColorStylingMode::UseColor_ColorTable)
164   Записывает в SpecifiedColor значение GetColorFromTable()
165   Записывает в ColorUseRule значение ESlateColorStylingMode::UseColor_Specified
```

<a id="sym-1571064"></a>

## FSlateColor::operator ==

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 176 · function

```
bool FSlateColor::operator ==(const FSlateColor & Other) const
```

AST · строки 176–181

```
178 Возвращает SpecifiedColor == Other.SpecifiedColor && ColorUseRule == Other.ColorUseRule && (ColorUseRule != ESlateColorStylingMode::UseColor_ColorTable || ColorTableId == Other.ColorTableId)
```

<a id="sym-1571065"></a>

## FSlateColor::operator !=

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 190 · function

```
bool FSlateColor::operator !=(const FSlateColor & Other) const
```

AST · строки 190–193

```
192 Возвращает !(*this == Other)
```

<a id="sym-1571066"></a>

## FSlateColor::UseForeground

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 198 · function

```
FSlateColor FSlateColor::UseForeground()
```

Возвращает результат FSlateColor с аргументами  ESlateColorStylingMode::UseColor_Foreground . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FSlateColor( ESlateColorStylingMode::UseColor_Foreground )
```

<a id="sym-1571067"></a>

## FSlateColor::UseSubduedForeground

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 204 · function

```
FSlateColor FSlateColor::UseSubduedForeground()
```

Возвращает результат FSlateColor с аргументами  ESlateColorStylingMode::UseColor_Foreground_Subdued . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает FSlateColor( ESlateColorStylingMode::UseColor_Foreground_Subdued )
```

<a id="sym-1571068"></a>

## FSlateColor::UseStyle

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 210 · function

```
FSlateColor FSlateColor::UseStyle()
```

Возвращает результат FSlateColor с аргументами ESlateColorStylingMode::UseColor_UseStyle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает FSlateColor(ESlateColorStylingMode::UseColor_UseStyle)
```

<a id="sym-1571069"></a>

## FSlateColor::SerializeFromMismatchedTag

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 217 · prototype

```
bool FSlateColor::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567424)

Комментарий исходника

```
Used to upgrade an FColor or FLinearColor property to an FSlateColor property
```

<a id="sym-1571070"></a>

## FSlateColor::FSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 222 · function

```
FSlateColor::FSlateColor(ESlateColorStylingMode InColorUseRule)
```

AST · строки 222–226

```
223 Инициализирует — : SpecifiedColor(FLinearColor(1.0f, 0.0f, 1.0f)) , ColorUseRule(InColorUseRule) , ColorTableId()
226 Пустое тело функции.
```

<a id="sym-1571071"></a>

## FSlateColor::GetColorFromTable

Source/Runtime/SlateCore/Public/Styling/SlateColor.h, строка 228 · prototype

```
const FLinearColor & FSlateColor::GetColorFromTable() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567425)

<a id="sym-1571072"></a>

## FSlateIconFinder::FindIconForClass

Source/Runtime/SlateCore/Public/Styling/SlateIconFinder.h, строка 22 · prototype

```
FSlateIcon FSlateIconFinder::FindIconForClass(const UStruct * InStruct,const FName & InDefaultName=FName ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567426)

Комментарий исходника

```
Find the icon to use for the supplied struct

@param InStruct			The struct to locate an icon for
@param InDefaultName		The default icon name to use, if no specialized icon could be found
@return An FSlateIcon structure defining the struct's icon
```

<a id="sym-1571073"></a>

## FSlateIconFinder::FindCustomIconForClass

Source/Runtime/SlateCore/Public/Styling/SlateIconFinder.h, строка 32 · prototype

```
FSlateIcon FSlateIconFinder::FindCustomIconForClass(const UStruct * InStruct,const TCHAR * InStyleBasePath,const FName & InDefaultName=FName ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567427)

Комментарий исходника

```
Find a custom icon to use for the supplied struct, according to the specified base style

@param InStruct			The struct to locate an icon for
@param InStyleBasePath	Style base path to use for the search (e.g. ClassIcon, or ClassThumbnail)
@param InDefaultName		The default icon name to use, if no specialized icon could be found
@return An FSlateIcon structure defining the struct's icon
```

<a id="sym-1571074"></a>

## FSlateIconFinder::FindIconBrushForClass

Source/Runtime/SlateCore/Public/Styling/SlateIconFinder.h, строка 41 · function

```
const FSlateBrush * FSlateIconFinder::FindIconBrushForClass(const UStruct * InStruct,const FName & InDefaultName=FName ())
```

AST · строки 41–44

```
43 Возвращает FindIconForClass(InStruct, InDefaultName).GetIcon()
```

<a id="sym-1571075"></a>

## FSlateIconFinder::FindCustomIconBrushForClass

Source/Runtime/SlateCore/Public/Styling/SlateIconFinder.h, строка 54 · function

```
const FSlateBrush * FSlateIconFinder::FindCustomIconBrushForClass(const UStruct * InStruct,const TCHAR * InStyleBasePath,const FName & InDefaultName=FName ())
```

AST · строки 54–57

```
56 Возвращает FindCustomIconForClass(InStruct, InStyleBasePath, InDefaultName).GetIcon()
```

<a id="sym-1571076"></a>

## FSlateIconFinder::FindIcon

Source/Runtime/SlateCore/Public/Styling/SlateIconFinder.h, строка 64 · prototype

```
FSlateIcon FSlateIconFinder::FindIcon(const FName & InIconName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567428)

Комментарий исходника

```
Find the first occurrence of a brush represented by the specified IconName in any of the registered style sets
@param InIconName 		The fully qualified style name of the icon to find
@return An FSlateIcon structure
```

<a id="sym-1571077"></a>

## FSlateStyleSet::FSlateStyleSet

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 34 · prototype

```
FSlateStyleSet::FSlateStyleSet(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567437)

Комментарий исходника

```
Construct a style chunk.
@param InStyleSetName The name used to identity this style set
```

<a id="sym-1571078"></a>

## FSlateStyleSet::FSlateStyleSet

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 35 · prototype

```
FSlateStyleSet::FSlateStyleSet(FSlateStyleSet &&)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567438)

<a id="sym-1571079"></a>

## FSlateStyleSet::FSlateStyleSet

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 36 · prototype

```
FSlateStyleSet::FSlateStyleSet(const FSlateStyleSet &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567439)

<a id="sym-1571080"></a>

## FSlateStyleSet::~FSlateStyleSet

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 39 · prototype

```
FSlateStyleSet::~FSlateStyleSet()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567440)

Комментарий исходника

```
Destructor.
```

<a id="sym-1571081"></a>

## FSlateStyleSet::GetStyleSetName

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 41 · prototype

```
const FName & FSlateStyleSet::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567441)

<a id="sym-1571082"></a>

## FSlateStyleSet::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 42 · prototype

```
void FSlateStyleSet::GetResources(TArray<const FSlateBrush * > & OutResources) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567442)

<a id="sym-1571083"></a>

## FSlateStyleSet::GetEntriesUsingBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 43 · prototype

```
TArray<FName> FSlateStyleSet::GetEntriesUsingBrush(const FName BrushName) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567443)

<a id="sym-1571084"></a>

## FSlateStyleSet::SetContentRoot

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 44 · prototype

```
void FSlateStyleSet::SetContentRoot(const FString & InContentRootDir)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567444)

<a id="sym-1571085"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 45 · prototype

```
FString FSlateStyleSet::RootToContentDir(const ANSICHAR * RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567445)

<a id="sym-1571086"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 46 · prototype

```
FString FSlateStyleSet::RootToContentDir(const WIDECHAR * RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567446)

<a id="sym-1571087"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 47 · prototype

```
FString FSlateStyleSet::RootToContentDir(const FString & RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567447)

<a id="sym-1571088"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 48 · prototype

```
FString FSlateStyleSet::RootToContentDir(const ANSICHAR * RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567448)

<a id="sym-1571089"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 49 · prototype

```
FString FSlateStyleSet::RootToContentDir(const WIDECHAR * RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567449)

<a id="sym-1571090"></a>

## FSlateStyleSet::RootToContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 50 · prototype

```
FString FSlateStyleSet::RootToContentDir(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567450)

<a id="sym-1571091"></a>

## FSlateStyleSet::GetContentRootDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 51 · function

```
FString FSlateStyleSet::GetContentRootDir() const
```

AST · строки 51–51

```
51 Возвращает ContentRootDir
```

<a id="sym-1571092"></a>

## FSlateStyleSet::SetCoreContentRoot

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 53 · prototype

```
void FSlateStyleSet::SetCoreContentRoot(const FString & InCoreContentRootDir)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567451)

<a id="sym-1571093"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 55 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const ANSICHAR * RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567452)

<a id="sym-1571094"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 56 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const WIDECHAR * RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567453)

<a id="sym-1571095"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 57 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const FString & RelativePath,const TCHAR * Extension)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567454)

<a id="sym-1571096"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 58 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const ANSICHAR * RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567455)

<a id="sym-1571097"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 59 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const WIDECHAR * RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567456)

<a id="sym-1571098"></a>

## FSlateStyleSet::RootToCoreContentDir

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 60 · prototype

```
FString FSlateStyleSet::RootToCoreContentDir(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567457)

<a id="sym-1571099"></a>

## FSlateStyleSet::GetFloat

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 62 · prototype

```
float FSlateStyleSet::GetFloat(const FName PropertyName,const ANSICHAR * Specifier=nullptr,float DefaultValue=FStyleDefaults::GetFloat (),const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567460)

<a id="sym-1571100"></a>

## FSlateStyleSet::GetVector

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 63 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateStyleSet::GetVector(const FName PropertyName,const ANSICHAR * Specifier=nullptr,UE::Slate::FDeprecateVector2DParameter DefaultValue=FStyleDefaults::GetVector2D (),const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567461)

<a id="sym-1571101"></a>

## FSlateStyleSet::GetColor

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 64 · prototype

```
const FLinearColor & FSlateStyleSet::GetColor(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FLinearColor & DefaultValue=FStyleDefaults::GetColor (),const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567462)

<a id="sym-1571102"></a>

## FSlateStyleSet::GetSlateColor

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 65 · prototype

```
const FSlateColor FSlateStyleSet::GetSlateColor(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FSlateColor & DefaultValue=FStyleDefaults::GetSlateColor (),const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567463)

<a id="sym-1571103"></a>

## FSlateStyleSet::GetMargin

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 66 · prototype

```
const FMargin & FSlateStyleSet::GetMargin(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FMargin & DefaultValue=FStyleDefaults::GetMargin (),const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567464)

<a id="sym-1571104"></a>

## FSlateStyleSet::GetBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 68 · prototype

```
const FSlateBrush * FSlateStyleSet::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567465)

<a id="sym-1571105"></a>

## FSlateStyleSet::GetOptionalBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 69 · prototype

```
const FSlateBrush * FSlateStyleSet::GetOptionalBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const FSlateBrush * const DefaultBrush=FStyleDefaults::GetNoBrush ()) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567466)

<a id="sym-1571106"></a>

## FSlateStyleSet::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 71 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FSlateStyleSet::GetDynamicImageBrush(const FName BrushTemplate,const FName TextureName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567467)

<a id="sym-1571107"></a>

## FSlateStyleSet::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 72 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FSlateStyleSet::GetDynamicImageBrush(const FName BrushTemplate,const ANSICHAR * Specifier,UTexture2D * TextureResource,const FName TextureName,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567468)

<a id="sym-1571108"></a>

## FSlateStyleSet::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 73 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FSlateStyleSet::GetDynamicImageBrush(const FName BrushTemplate,UTexture2D * TextureResource,const FName TextureName,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567469)

<a id="sym-1571109"></a>

## FSlateStyleSet::GetDefaultBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 75 · prototype

```
FSlateBrush * FSlateStyleSet::GetDefaultBrush() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567470)

<a id="sym-1571110"></a>

## FSlateStyleSet::GetSound

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 77 · prototype

```
const FSlateSound & FSlateStyleSet::GetSound(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567471)

<a id="sym-1571111"></a>

## FSlateStyleSet::GetFontStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 78 · prototype

```
FSlateFontInfo FSlateStyleSet::GetFontStyle(const FName PropertyName,const ANSICHAR * Specifier=nullptr) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567472)

<a id="sym-1571112"></a>

## FSlateStyleSet::SetParentStyleName

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 81 · prototype

```
void FSlateStyleSet::SetParentStyleName(const FName & InParentStyleName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567458)

Комментарий исходника

```
Name a Parent Style to fallback on if the requested styles are specified in this style *
```

<a id="sym-1571113"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 85 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const DefinitionType & InStyleDefintion)
```

AST · строки 85–90

```
87 Вызывает LLM_SCOPE_BYTAG(UI_Style)
88 Вызывает WidgetStyleValues.Add(PropertyName, MakeShared<DefinitionType>(InStyleDefintion))
89 Вызывает KnownWidgetStyles.Add(DefinitionType::TypeName)
```

<a id="sym-1571114"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 97 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const float InFloat)
```

AST · строки 97–101

```
99 Вызывает LLM_SCOPE_BYTAG(UI_Style)
100 Вызывает FloatValues.Add(PropertyName, InFloat)
```

<a id="sym-1571115"></a>

## FSlateStyleSet::UE_SLATE_VECTOR_DEPRECATED_DEFAULT

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 108 · function

```
FSlateStyleSet::UE_SLATE_VECTOR_DEPRECATED_DEFAULT()
```

Границы Ctags · строки 108–113

```
111 Вызывает LLM_SCOPE_BYTAG(UI_Style)
112 Вызывает Vector2DValues.Add(PropertyName, UE::Slate::CastToVector2f(InVector))
```

<a id="sym-1571116"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 114 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const UE::Slate::FDeprecateVector2DResult & InVector)
```

AST · строки 114–118

```
116 Вызывает LLM_SCOPE_BYTAG(UI_Style)
117 Вызывает Vector2DValues.Add(PropertyName, InVector)
```

<a id="sym-1571117"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 119 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const FVector2f & InVector)
```

AST · строки 119–123

```
121 Вызывает LLM_SCOPE_BYTAG(UI_Style)
122 Вызывает Vector2DValues.Add(PropertyName, InVector)
```

<a id="sym-1571118"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 130 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const FLinearColor & InColor)
```

AST · строки 130–134

```
132 Вызывает LLM_SCOPE_BYTAG(UI_Style)
133 Вызывает ColorValues.Add(PropertyName, InColor)
```

<a id="sym-1571119"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 136 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const FColor & InColor)
```

AST · строки 136–140

```
138 Вызывает LLM_SCOPE_BYTAG(UI_Style)
139 Вызывает ColorValues.Add(PropertyName, InColor)
```

<a id="sym-1571120"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 147 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const FSlateColor & InColor)
```

AST · строки 147–151

```
149 Вызывает LLM_SCOPE_BYTAG(UI_Style)
150 Вызывает SlateColorValues.Add(PropertyName, InColor)
```

<a id="sym-1571121"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 158 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,const FMargin & InMargin)
```

AST · строки 158–162

```
160 Вызывает LLM_SCOPE_BYTAG(UI_Style)
161 Вызывает MarginValues.Add(PropertyName, InMargin)
```

<a id="sym-1571122"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 170 · function

```
FORCENOINLINE void FSlateStyleSet::Set(const FName PropertyName,BrushType * InBrush)
```

AST · строки 170–176

```
174 Вызывает LLM_SCOPE_BYTAG(UI_Style)
175 Вызывает BrushResources.Add(PropertyName, InBrush)
```

<a id="sym-1571123"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 183 · function

```
FORCENOINLINE void FSlateStyleSet::Set(FName PropertyName,const FSlateSound & InSound)
```

AST · строки 183–187

```
185 Вызывает LLM_SCOPE_BYTAG(UI_Style)
186 Вызывает Sounds.Add(PropertyName, InSound)
```

<a id="sym-1571124"></a>

## FSlateStyleSet::Set

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 195 · function

```
FORCENOINLINE void FSlateStyleSet::Set(FName PropertyName,const FSlateFontInfo & InFontInfo)
```

AST · строки 195–199

```
197 Вызывает LLM_SCOPE_BYTAG(UI_Style)
198 Вызывает FontInfoResources.Add(PropertyName, InFontInfo)
```

<a id="sym-1571125"></a>

## FSlateStyleSet::GetWidgetStyleInternal

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 206 · prototype

```
const FSlateWidgetStyle * FSlateStyleSet::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567473)

<a id="sym-1571126"></a>

## FSlateStyleSet::Log

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 208 · prototype

```
void FSlateStyleSet::Log(ISlateStyle::EStyleMessageSeverity Severity,const FText & Message) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567476)

<a id="sym-1571127"></a>

## FSlateStyleSet::LogMissingResource

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 210 · prototype

```
void FSlateStyleSet::LogMissingResource(EStyleMessageSeverity Severity,const FText & Message,const FName & MissingResource) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567477)

<a id="sym-1571128"></a>

## FSlateStyleSet::MakeDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 212 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FSlateStyleSet::MakeDynamicImageBrush(const FName BrushTemplate,UTexture2D * TextureResource,const FName TextureName) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567478)

<a id="sym-1571129"></a>

## FSlateStyleSet::LogUnusedBrushResources

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 214 · prototype

```
void FSlateStyleSet::LogUnusedBrushResources()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567479)

<a id="sym-1571130"></a>

## FSlateStyleSet::GetStyleKeys

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 216 · prototype

```
TSet<FName> FSlateStyleSet::GetStyleKeys() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567474)

<a id="sym-1571131"></a>

## FSlateStyleSet::GetWidgetStyleNames

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 218 · prototype

```
const TSet<FName> & FSlateStyleSet::GetWidgetStyleNames() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567475)

<a id="sym-1571132"></a>

## FSlateStyleSet::IsBrushFromFile

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 222 · prototype

```
bool FSlateStyleSet::IsBrushFromFile(const FString & FilePath,const FSlateBrush * Brush)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567480)

<a id="sym-1571133"></a>

## FSlateStyleSet::GetParentStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyle.h, строка 268 · prototype

```
const ISlateStyle * FSlateStyleSet::GetParentStyle() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567459)

<a id="sym-1571134"></a>

## FSlateStyleRegistry::RegisterSlateStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 22 · prototype

```
void FSlateStyleRegistry::RegisterSlateStyle(const ISlateStyle & InSlateStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567430)

Комментарий исходника

```
Add a slate style to the repository.

@param ISlateStyle interface to a user-definable style to add.
```

<a id="sym-1571135"></a>

## FSlateStyleRegistry::UnRegisterSlateStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 29 · prototype

```
void FSlateStyleRegistry::UnRegisterSlateStyle(const ISlateStyle & InSlateStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567431)

Комментарий исходника

```
Remove a slate style from the repository.

@param ISlateStyle Interface to the style to remove.
```

<a id="sym-1571136"></a>

## FSlateStyleRegistry::UnRegisterSlateStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 36 · prototype

```
void FSlateStyleRegistry::UnRegisterSlateStyle(const FName StyleSetName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567432)

Комментарий исходника

```
Removes a slate style from the repository (by name).

@param StyleSetName The name of the style set to remove.
```

<a id="sym-1571137"></a>

## FSlateStyleRegistry::FindSlateStyle

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 44 · prototype

```
const ISlateStyle * FSlateStyleRegistry::FindSlateStyle(const FName & InSlateStyleName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567433)

Комментарий исходника

```
Find a slate style in the repository.

@param InSlateStyleName The name of the slate style to find.
@return The slate style, or null if it couldn't be found
```

<a id="sym-1571138"></a>

## FSlateStyleRegistry::IterateAllStyles

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 52 · prototype

```
bool FSlateStyleRegistry::IterateAllStyles(const TFunctionRef<bool (const ISlateStyle &)> & Iter)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567434)

Комментарий исходника

```
Iterate all the slate style known to this registry

@param Iter A predicate to call for each known style that returns true to continue iteration, and false to terminate iteration
@return true where to loop completed, of false if it was terminated by the predicate
```

<a id="sym-1571139"></a>

## FSlateStyleRegistry::GetAllResources

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 59 · prototype

```
void FSlateStyleRegistry::GetAllResources(TArray<const FSlateBrush * > & OutResources)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567435)

Комментарий исходника

```
Populate an array of slate brushes with all of the resources used by the registered styles.

@param OutResources Array of slate brushes to populate.
```

<a id="sym-1571140"></a>

## FSlateStyleRegistry::GetSylesUsingBrush

Source/Runtime/SlateCore/Public/Styling/SlateStyleRegistry.h, строка 68 · prototype

```
TArray<FName> FSlateStyleRegistry::GetSylesUsingBrush(const FName BrushName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567436)

Комментарий исходника

```
Gets the names of every style entry using a brush
Note: this function is expensive and is not designed to be used in performance critical situations

@param BrushName The name of the brush to find style entries from
@return Array of style names using the brush
```

<a id="sym-1571141"></a>

## FCheckBoxStyle::FCheckBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 108 · prototype

```
GENERATED_USTRUCT_BODY () FCheckBoxStyle::FCheckBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571142"></a>

## FCheckBoxStyle::FCheckBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 109 · prototype

```
FCheckBoxStyle::FCheckBoxStyle(const FCheckBoxStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567482)

<a id="sym-1571143"></a>

## FCheckBoxStyle::~FCheckBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 110 · prototype

```
FCheckBoxStyle::~FCheckBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567483)

<a id="sym-1571144"></a>

## FCheckBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 112 · prototype

```
void FCheckBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567485)

<a id="sym-1571145"></a>

## FCheckBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 115 · function

```
const FName FCheckBoxStyle::GetTypeName() const
```

AST · строки 115–115

```
115 Возвращает TypeName
```

<a id="sym-1571146"></a>

## FCheckBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 117 · prototype

```
const FCheckBoxStyle & FCheckBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567484)

<a id="sym-1571147"></a>

## FCheckBoxStyle::SetCheckBoxType

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 122 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckBoxType(ESlateCheckBoxType::Type InCheckBoxType)
```

Границы Ctags · строки 122–122

```
122 Записывает в CheckBoxType значение InCheckBoxType
122 Возвращает *this
```

<a id="sym-1571148"></a>

## FCheckBoxStyle::SetUncheckedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 127 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUncheckedImage(const FSlateBrush & InUncheckedImage)
```

Границы Ctags · строки 127–127

```
127 Записывает в UncheckedImage значение InUncheckedImage
127 Возвращает *this
```

<a id="sym-1571149"></a>

## FCheckBoxStyle::SetUncheckedHoveredImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 132 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUncheckedHoveredImage(const FSlateBrush & InUncheckedHoveredImage)
```

Границы Ctags · строки 132–132

```
132 Записывает в UncheckedHoveredImage значение InUncheckedHoveredImage
132 Возвращает *this
```

<a id="sym-1571150"></a>

## FCheckBoxStyle::SetUncheckedPressedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 137 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUncheckedPressedImage(const FSlateBrush & InUncheckedPressedImage)
```

Границы Ctags · строки 137–137

```
137 Записывает в UncheckedPressedImage значение InUncheckedPressedImage
137 Возвращает *this
```

<a id="sym-1571151"></a>

## FCheckBoxStyle::SetCheckedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 142 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedImage(const FSlateBrush & InCheckedImage)
```

Границы Ctags · строки 142–142

```
142 Записывает в CheckedImage значение InCheckedImage
142 Возвращает *this
```

<a id="sym-1571152"></a>

## FCheckBoxStyle::SetCheckedHoveredImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 147 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedHoveredImage(const FSlateBrush & InCheckedHoveredImage)
```

Границы Ctags · строки 147–147

```
147 Записывает в CheckedHoveredImage значение InCheckedHoveredImage
147 Возвращает *this
```

<a id="sym-1571153"></a>

## FCheckBoxStyle::SetCheckedPressedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 152 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedPressedImage(const FSlateBrush & InCheckedPressedImage)
```

Границы Ctags · строки 152–152

```
152 Записывает в CheckedPressedImage значение InCheckedPressedImage
152 Возвращает *this
```

<a id="sym-1571154"></a>

## FCheckBoxStyle::SetUndeterminedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 157 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUndeterminedImage(const FSlateBrush & InUndeterminedImage)
```

Границы Ctags · строки 157–157

```
157 Записывает в UndeterminedImage значение InUndeterminedImage
157 Возвращает *this
```

<a id="sym-1571155"></a>

## FCheckBoxStyle::SetUndeterminedHoveredImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 162 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUndeterminedHoveredImage(const FSlateBrush & InUndeterminedHoveredImage)
```

Границы Ctags · строки 162–162

```
162 Записывает в UndeterminedHoveredImage значение InUndeterminedHoveredImage
162 Возвращает *this
```

<a id="sym-1571156"></a>

## FCheckBoxStyle::SetUndeterminedPressedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 167 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUndeterminedPressedImage(const FSlateBrush & InUndeterminedPressedImage)
```

Границы Ctags · строки 167–167

```
167 Записывает в UndeterminedPressedImage значение InUndeterminedPressedImage
167 Возвращает *this
```

<a id="sym-1571157"></a>

## FCheckBoxStyle::SetPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 172 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetPadding(const FMargin & InPadding)
```

Границы Ctags · строки 172–172

```
172 Записывает в Padding значение InPadding
172 Возвращает *this
```

<a id="sym-1571158"></a>

## FCheckBoxStyle::SetBackgroundImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 177 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetBackgroundImage(const FSlateBrush & InBackgroundImage)
```

Границы Ctags · строки 177–177

```
177 Записывает в BackgroundImage значение InBackgroundImage
177 Возвращает *this
```

<a id="sym-1571159"></a>

## FCheckBoxStyle::SetBackgroundHoveredImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 182 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetBackgroundHoveredImage(const FSlateBrush & InBackgroundHoveredImage)
```

Границы Ctags · строки 182–182

```
182 Записывает в BackgroundHoveredImage значение InBackgroundHoveredImage
182 Возвращает *this
```

<a id="sym-1571160"></a>

## FCheckBoxStyle::SetBackgroundPressedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 187 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetBackgroundPressedImage(const FSlateBrush & InBackgroundPressedImage)
```

Границы Ctags · строки 187–187

```
187 Записывает в BackgroundPressedImage значение InBackgroundPressedImage
187 Возвращает *this
```

<a id="sym-1571161"></a>

## FCheckBoxStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 192 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetForegroundColor(const FSlateColor & InForegroundColor)
```

Границы Ctags · строки 192–192

```
192 Записывает в ForegroundColor значение InForegroundColor
192 Возвращает *this
```

<a id="sym-1571162"></a>

## FCheckBoxStyle::SetHoveredForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 197 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetHoveredForegroundColor(const FSlateColor & InHoveredForeground)
```

Границы Ctags · строки 197–197

```
197 Записывает в HoveredForeground значение InHoveredForeground
197 Возвращает *this
```

<a id="sym-1571163"></a>

## FCheckBoxStyle::SetPressedForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 202 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetPressedForegroundColor(const FSlateColor & InPressedForeground)
```

Границы Ctags · строки 202–202

```
202 Записывает в PressedForeground значение InPressedForeground
202 Возвращает *this
```

<a id="sym-1571164"></a>

## FCheckBoxStyle::SetCheckedForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 207 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedForegroundColor(const FSlateColor & InCheckedForeground)
```

Границы Ctags · строки 207–207

```
207 Записывает в CheckedForeground значение InCheckedForeground
207 Возвращает *this
```

<a id="sym-1571165"></a>

## FCheckBoxStyle::SetCheckedHoveredForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 212 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedHoveredForegroundColor(const FSlateColor & InCheckedHoveredForeground)
```

Границы Ctags · строки 212–212

```
212 Записывает в CheckedHoveredForeground значение InCheckedHoveredForeground
212 Возвращает *this
```

<a id="sym-1571166"></a>

## FCheckBoxStyle::SetCheckedPressedForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 217 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedPressedForegroundColor(const FSlateColor & InCheckedPressedForeground)
```

Границы Ctags · строки 217–217

```
217 Записывает в CheckedPressedForeground значение InCheckedPressedForeground
217 Возвращает *this
```

<a id="sym-1571167"></a>

## FCheckBoxStyle::SetUndeterminedForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 222 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUndeterminedForegroundColor(const FSlateColor & InUndeterminedForeground)
```

Границы Ctags · строки 222–222

```
222 Записывает в UndeterminedForeground значение InUndeterminedForeground
222 Возвращает *this
```

<a id="sym-1571168"></a>

## FCheckBoxStyle::SetBorderBackgroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 227 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetBorderBackgroundColor(const FSlateColor & InBorderBackgroundColor)
```

Границы Ctags · строки 227–227

```
227 Записывает в BorderBackgroundColor значение InBorderBackgroundColor
227 Возвращает *this
```

<a id="sym-1571169"></a>

## FCheckBoxStyle::SetCheckedSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 234 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetCheckedSound(const FSlateSound & InCheckedSound)
```

Границы Ctags · строки 234–234

```
234 Записывает в CheckedSlateSound значение InCheckedSound
234 Возвращает *this
```

<a id="sym-1571170"></a>

## FCheckBoxStyle::SetUncheckedSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 241 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetUncheckedSound(const FSlateSound & InUncheckedSound)
```

Границы Ctags · строки 241–241

```
241 Записывает в UncheckedSlateSound значение InUncheckedSound
241 Возвращает *this
```

<a id="sym-1571171"></a>

## FCheckBoxStyle::SetHoveredSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 248 · function

```
FCheckBoxStyle & FCheckBoxStyle::SetHoveredSound(const FSlateSound & InHoveredSound)
```

Границы Ctags · строки 248–248

```
248 Записывает в HoveredSlateSound значение InHoveredSound
248 Возвращает *this
```

<a id="sym-1571172"></a>

## FCheckBoxStyle::PostSerialize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 261 · prototype

```
void FCheckBoxStyle::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567486)

Комментарий исходника

```
Used to upgrade the deprecated FName sound properties into the new-style FSlateSound properties
```

<a id="sym-1571173"></a>

## FCheckBoxStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 268 · function

```
void FCheckBoxStyle::UnlinkColors()
```

AST · строки 268–291

```
270 Вызывает UncheckedImage.UnlinkColors()
271 Вызывает UncheckedHoveredImage.UnlinkColors()
272 Вызывает UncheckedPressedImage.UnlinkColors()
273 Вызывает CheckedImage.UnlinkColors()
274 Вызывает CheckedHoveredImage.UnlinkColors()
275 Вызывает CheckedPressedImage.UnlinkColors()
276 Вызывает UndeterminedImage.UnlinkColors()
277 Вызывает UndeterminedHoveredImage.UnlinkColors()
278 Вызывает UndeterminedPressedImage.UnlinkColors()
279 Вызывает BackgroundImage.UnlinkColors()
280 Вызывает BackgroundHoveredImage.UnlinkColors()
281 Вызывает BackgroundPressedImage.UnlinkColors()
283 Вызывает ForegroundColor.Unlink()
284 Вызывает HoveredForeground.Unlink()
285 Вызывает PressedForeground.Unlink()
286 Вызывает CheckedForeground.Unlink()
287 Вызывает CheckedHoveredForeground.Unlink()
288 Вызывает CheckedPressedForeground.Unlink()
289 Вызывает UndeterminedForeground.Unlink()
290 Вызывает BorderBackgroundColor.Unlink()
```

<a id="sym-1571174"></a>

## FTextBlockStyle::FTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 329 · prototype

```
GENERATED_USTRUCT_BODY () FTextBlockStyle::FTextBlockStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571175"></a>

## FTextBlockStyle::FTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 330 · prototype

```
FTextBlockStyle::FTextBlockStyle(const FTextBlockStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567488)

<a id="sym-1571176"></a>

## FTextBlockStyle::~FTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 331 · prototype

```
FTextBlockStyle::~FTextBlockStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567489)

<a id="sym-1571177"></a>

## FTextBlockStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 333 · prototype

```
void FTextBlockStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567490)

<a id="sym-1571178"></a>

## FTextBlockStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 336 · function

```
const FName FTextBlockStyle::GetTypeName() const
```

AST · строки 336–336

```
336 Возвращает TypeName
```

<a id="sym-1571179"></a>

## FTextBlockStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 338 · prototype

```
const FTextBlockStyle & FTextBlockStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567491)

<a id="sym-1571180"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 343 · function

```
FTextBlockStyle & FTextBlockStyle::SetFont(const FSlateFontInfo & InFont)
```

Границы Ctags · строки 343–343

```
343 Записывает в Font значение InFont
343 Возвращает *this
```

<a id="sym-1571181"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 344 · function

```
FTextBlockStyle & FTextBlockStyle::SetFont(TSharedPtr<const FCompositeFont> InCompositeFont,const float InSize,const FName & InTypefaceFontName=NAME_None)
```

Границы Ctags · строки 344–344

```
344 Записывает в Font значение FSlateFontInfo(InCompositeFont, InSize, InTypefaceFontName)
344 Возвращает *this
```

<a id="sym-1571182"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 345 · function

```
FTextBlockStyle & FTextBlockStyle::SetFont(const UObject * InFontObject,const float InSize,const FName & InTypefaceFontName=NAME_None)
```

Границы Ctags · строки 345–345

```
345 Записывает в Font значение FSlateFontInfo(InFontObject, InSize, InTypefaceFontName)
345 Возвращает *this
```

<a id="sym-1571183"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 348 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFont(const FName & InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567492)

<a id="sym-1571184"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 350 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFont(const FString & InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567493)

<a id="sym-1571185"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 352 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFont(const WIDECHAR * InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567494)

<a id="sym-1571186"></a>

## FTextBlockStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 354 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFont(const ANSICHAR * InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567495)

<a id="sym-1571187"></a>

## FTextBlockStyle::SetFontName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 356 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFontName(const FName & InFontName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567496)

<a id="sym-1571188"></a>

## FTextBlockStyle::SetFontName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 358 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFontName(const FString & InFontName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567497)

<a id="sym-1571189"></a>

## FTextBlockStyle::SetFontName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 360 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFontName(const WIDECHAR * InFontName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567498)

<a id="sym-1571190"></a>

## FTextBlockStyle::SetFontName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 362 · prototype

```
FTextBlockStyle & FTextBlockStyle::SetFontName(const ANSICHAR * InFontName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567499)

<a id="sym-1571191"></a>

## FTextBlockStyle::SetFontSize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 364 · function

```
FTextBlockStyle & FTextBlockStyle::SetFontSize(float InSize)
```

Границы Ctags · строки 364–364

```
364 Записывает в Font.Size значение InSize
364 Возвращает *this
```

<a id="sym-1571192"></a>

## FTextBlockStyle::SetTypefaceFontName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 365 · function

```
FTextBlockStyle & FTextBlockStyle::SetTypefaceFontName(const FName & InTypefaceFontName)
```

Границы Ctags · строки 365–365

```
365 Записывает в Font.TypefaceFontName значение InTypefaceFontName
365 Возвращает *this
```

<a id="sym-1571193"></a>

## FTextBlockStyle::SetFontMaterial

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 366 · function

```
FTextBlockStyle & FTextBlockStyle::SetFontMaterial(UObject * InMaterial)
```

Границы Ctags · строки 366–366

```
366 Записывает в Font.FontMaterial значение InMaterial
366 Возвращает *this
```

<a id="sym-1571194"></a>

## FTextBlockStyle::SetFontOutlineMaterial

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 367 · function

```
FTextBlockStyle & FTextBlockStyle::SetFontOutlineMaterial(UObject * InMaterial)
```

Границы Ctags · строки 367–367

```
367 Записывает в Font.OutlineSettings.OutlineMaterial значение InMaterial
367 Возвращает *this
```

<a id="sym-1571195"></a>

## FTextBlockStyle::SetColorAndOpacity

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 372 · function

```
FTextBlockStyle & FTextBlockStyle::SetColorAndOpacity(const FSlateColor & InColorAndOpacity)
```

Границы Ctags · строки 372–372

```
372 Записывает в ColorAndOpacity значение InColorAndOpacity
372 Возвращает *this
```

<a id="sym-1571196"></a>

## FTextBlockStyle::SetShadowOffset

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 377 · function

```
FTextBlockStyle & FTextBlockStyle::SetShadowOffset(const UE::Slate::FDeprecateVector2DParameter & InShadowOffset)
```

Границы Ctags · строки 377–377

```
377 Записывает в ShadowOffset значение InShadowOffset
377 Возвращает *this
```

<a id="sym-1571197"></a>

## FTextBlockStyle::SetShadowColorAndOpacity

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 382 · function

```
FTextBlockStyle & FTextBlockStyle::SetShadowColorAndOpacity(const FLinearColor & InShadowColorAndOpacity)
```

Границы Ctags · строки 382–382

```
382 Записывает в ShadowColorAndOpacity значение InShadowColorAndOpacity
382 Возвращает *this
```

<a id="sym-1571198"></a>

## FTextBlockStyle::SetSelectedBackgroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 387 · function

```
FTextBlockStyle & FTextBlockStyle::SetSelectedBackgroundColor(const FSlateColor & InSelectedBackgroundColor)
```

Границы Ctags · строки 387–387

```
387 Записывает в SelectedBackgroundColor значение InSelectedBackgroundColor
387 Возвращает *this
```

<a id="sym-1571199"></a>

## FTextBlockStyle::SetHighlightColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 392 · function

```
FTextBlockStyle & FTextBlockStyle::SetHighlightColor(const FSlateColor & InHighlightColor)
```

Границы Ctags · строки 392–392

```
392 Записывает в HighlightColor значение InHighlightColor
392 Возвращает *this
```

<a id="sym-1571200"></a>

## FTextBlockStyle::SetHighlightShape

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 397 · function

```
FTextBlockStyle & FTextBlockStyle::SetHighlightShape(const FSlateBrush & InHighlightShape)
```

Границы Ctags · строки 397–397

```
397 Записывает в HighlightShape значение InHighlightShape
397 Возвращает *this
```

<a id="sym-1571201"></a>

## FTextBlockStyle::SetStrikeBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 402 · function

```
FTextBlockStyle & FTextBlockStyle::SetStrikeBrush(const FSlateBrush & InStrikeBrush)
```

Границы Ctags · строки 402–402

```
402 Записывает в StrikeBrush значение InStrikeBrush
402 Возвращает *this
```

<a id="sym-1571202"></a>

## FTextBlockStyle::SetUnderlineBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 407 · function

```
FTextBlockStyle & FTextBlockStyle::SetUnderlineBrush(const FSlateBrush & InUnderlineBrush)
```

Границы Ctags · строки 407–407

```
407 Записывает в UnderlineBrush значение InUnderlineBrush
407 Возвращает *this
```

<a id="sym-1571203"></a>

## FTextBlockStyle::SetTransformPolicy

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 412 · function

```
FTextBlockStyle & FTextBlockStyle::SetTransformPolicy(const ETextTransformPolicy & InTransformPolicy)
```

Границы Ctags · строки 412–412

```
412 Записывает в TransformPolicy значение InTransformPolicy
412 Возвращает *this
```

<a id="sym-1571204"></a>

## FTextBlockStyle::SetOverflowPolicy

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 417 · function

```
FTextBlockStyle & FTextBlockStyle::SetOverflowPolicy(const ETextOverflowPolicy & InOverflowPolicy)
```

Границы Ctags · строки 417–417

```
417 Записывает в OverflowPolicy значение InOverflowPolicy
417 Возвращает *this
```

<a id="sym-1571205"></a>

## FTextBlockStyle::IsIdenticalTo

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 422 · function

```
bool FTextBlockStyle::IsIdenticalTo(const FTextBlockStyle & InOther) const
```

AST · строки 422–435

```
424 Возвращает Font.IsIdenticalTo(InOther.Font) && ColorAndOpacity == InOther.ColorAndOpacity && ShadowOffset == InOther.ShadowOffset && ShadowColorAndOpacity == InOther.ShadowColorAndOpacity && SelectedBackgroundColor == InOther.SelectedBackgroundColor && HighlightColor == InOther.HighlightColor && HighlightShape == InOther.HighlightShape && StrikeBrush == InOther.StrikeBrush && UnderlineBrush == InOther.UnderlineBrush && TransformPolicy == InOther.TransformPolicy && OverflowPolicy == InOther.OverflowPolicy
```

<a id="sym-1571206"></a>

## FTextBlockStyle::CompareParams::CompareParams

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 441 · function

```
FTextBlockStyle::CompareParams::CompareParams(const FTextBlockStyle & InStyleBase,const FSlateFontInfo & InFont,const FSlateColor & InColorAndOpacity,const FVector2f InShadowOffset,const FLinearColor & InShadowColorAndOpacity,const FSlateColor InHighlightColor,const FSlateBrush * InHighlightShape,const FSlateBrush * InStrikeBrush)
```

AST · строки 441–457

```
449 Инициализирует — : StyleBase(InStyleBase) , Font(InFont) , ColorAndOpacity(InColorAndOpacity) , ShadowOffset(InShadowOffset) , ShadowColorAndOpacity(InShadowColorAndOpacity) , HighlightColor(InHighlightColor) , HighlightShape(InHighlightShape) , StrikeBrush(InStrikeBrush)
457 Пустое тело функции.
```

<a id="sym-1571207"></a>

## FTextBlockStyle::IsIdenticalTo

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 472 · function

```
bool FTextBlockStyle::IsIdenticalTo(const FTextBlockStyle::CompareParams & InNewStyleParams) const
```

AST · строки 472–488

```
474 Объявляет — const FSlateBrush& NewStrikeBrush = InNewStyleParams.StrikeBrush ? *InNewStyleParams.StrikeBrush : InNewStyleParams.StyleBase.StrikeBrush;
475 Объявляет — const FSlateBrush& NewHighlightShape = InNewStyleParams.HighlightShape ? *InNewStyleParams.HighlightShape : InNewStyleParams.StyleBase.HighlightShape;
477 Возвращает Font.IsIdenticalTo(InNewStyleParams.Font) && ColorAndOpacity == InNewStyleParams.ColorAndOpacity && ShadowOffset == InNewStyleParams.ShadowOffset && ShadowColorAndOpacity == InNewStyleParams.ShadowColorAndOpacity && SelectedBackgroundColor == InNewStyleParams.StyleBase.SelectedBackgroundColor && HighlightColor == InNewStyleParams.HighlightColor && HighlightShape == NewHighlightShape && StrikeBrush == NewStrikeBrush && UnderlineBrush == InNewStyleParams.StyleBase.UnderlineBrush && TransformPolicy == InNewStyleParams.StyleBase.TransformPolicy && OverflowPolicy == InNewStyleParams.StyleBase.OverflowPolicy
```

<a id="sym-1571208"></a>

## FTextBlockStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 494 · function

```
void FTextBlockStyle::UnlinkColors()
```

AST · строки 494–501

```
496 Вызывает ColorAndOpacity.Unlink()
497 Вызывает SelectedBackgroundColor.Unlink()
498 Вызывает HighlightShape.UnlinkColors()
499 Вызывает StrikeBrush.UnlinkColors()
500 Вызывает UnderlineBrush.UnlinkColors()
```

<a id="sym-1571209"></a>

## FButtonStyle::FButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 512 · prototype

```
GENERATED_USTRUCT_BODY () FButtonStyle::FButtonStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571210"></a>

## FButtonStyle::FButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 513 · prototype

```
FButtonStyle::FButtonStyle(const FButtonStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567501)

<a id="sym-1571211"></a>

## FButtonStyle::~FButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 515 · prototype

```
FButtonStyle::~FButtonStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567502)

<a id="sym-1571212"></a>

## FButtonStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 517 · prototype

```
void FButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567503)

<a id="sym-1571213"></a>

## FButtonStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 520 · function

```
const FName FButtonStyle::GetTypeName() const
```

AST · строки 520–520

```
520 Возвращает TypeName
```

<a id="sym-1571214"></a>

## FButtonStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 522 · prototype

```
const FButtonStyle & FButtonStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567504)

<a id="sym-1571215"></a>

## FButtonStyle::SetNormal

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 527 · function

```
FButtonStyle & FButtonStyle::SetNormal(const FSlateBrush & InNormal)
```

Границы Ctags · строки 527–527

```
527 Записывает в Normal значение InNormal
527 Возвращает *this
```

<a id="sym-1571216"></a>

## FButtonStyle::SetHovered

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 532 · function

```
FButtonStyle & FButtonStyle::SetHovered(const FSlateBrush & InHovered)
```

Границы Ctags · строки 532–532

```
532 Записывает в Hovered значение InHovered
532 Возвращает *this
```

<a id="sym-1571217"></a>

## FButtonStyle::SetPressed

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 537 · function

```
FButtonStyle & FButtonStyle::SetPressed(const FSlateBrush & InPressed)
```

Границы Ctags · строки 537–537

```
537 Записывает в Pressed значение InPressed
537 Возвращает *this
```

<a id="sym-1571218"></a>

## FButtonStyle::SetDisabled

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 542 · function

```
FButtonStyle & FButtonStyle::SetDisabled(const FSlateBrush & InDisabled)
```

Границы Ctags · строки 542–542

```
542 Записывает в Disabled значение InDisabled
542 Возвращает *this
```

<a id="sym-1571219"></a>

## FButtonStyle::SetNormalForeground

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 547 · function

```
FButtonStyle & FButtonStyle::SetNormalForeground(const FSlateColor & InNormalForeground)
```

Границы Ctags · строки 547–547

```
547 Записывает в NormalForeground значение InNormalForeground
547 Возвращает *this
```

<a id="sym-1571220"></a>

## FButtonStyle::SetHoveredForeground

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 552 · function

```
FButtonStyle & FButtonStyle::SetHoveredForeground(const FSlateColor & InHoveredForeground)
```

Границы Ctags · строки 552–552

```
552 Записывает в HoveredForeground значение InHoveredForeground
552 Возвращает *this
```

<a id="sym-1571221"></a>

## FButtonStyle::SetPressedForeground

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 557 · function

```
FButtonStyle & FButtonStyle::SetPressedForeground(const FSlateColor & InPressedForeground)
```

Границы Ctags · строки 557–557

```
557 Записывает в PressedForeground значение InPressedForeground
557 Возвращает *this
```

<a id="sym-1571222"></a>

## FButtonStyle::SetDisabledForeground

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 562 · function

```
FButtonStyle & FButtonStyle::SetDisabledForeground(const FSlateColor & InDisabledForeground)
```

Границы Ctags · строки 562–562

```
562 Записывает в DisabledForeground значение InDisabledForeground
562 Возвращает *this
```

<a id="sym-1571223"></a>

## FButtonStyle::SetNormalPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 572 · function

```
FButtonStyle & FButtonStyle::SetNormalPadding(const FMargin & InNormalPadding)
```

Границы Ctags · строки 572–572

```
572 Записывает в NormalPadding значение InNormalPadding
572 Возвращает *this
```

<a id="sym-1571224"></a>

## FButtonStyle::SetPressedPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 580 · function

```
FButtonStyle & FButtonStyle::SetPressedPadding(const FMargin & InPressedPadding)
```

Границы Ctags · строки 580–580

```
580 Записывает в PressedPadding значение InPressedPadding
580 Возвращает *this
```

<a id="sym-1571225"></a>

## FButtonStyle::SetPressedSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 587 · function

```
FButtonStyle & FButtonStyle::SetPressedSound(const FSlateSound & InPressedSound)
```

Границы Ctags · строки 587–587

```
587 Записывает в PressedSlateSound значение InPressedSound
587 Возвращает *this
```

<a id="sym-1571226"></a>

## FButtonStyle::SetClickedSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 594 · function

```
FButtonStyle & FButtonStyle::SetClickedSound(const FSlateSound & InClickedSound)
```

Границы Ctags · строки 594–594

```
594 Записывает в ClickedSlateSound значение InClickedSound
594 Возвращает *this
```

<a id="sym-1571227"></a>

## FButtonStyle::SetHoveredSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 601 · function

```
FButtonStyle & FButtonStyle::SetHoveredSound(const FSlateSound & InHoveredSound)
```

Границы Ctags · строки 601–601

```
601 Записывает в HoveredSlateSound значение InHoveredSound
601 Возвращает *this
```

<a id="sym-1571228"></a>

## FButtonStyle::PostSerialize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 612 · prototype

```
void FButtonStyle::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567505)

Комментарий исходника

```
Used to upgrade the deprecated FName sound properties into the new-style FSlateSound properties
```

<a id="sym-1571229"></a>

## FButtonStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 619 · function

```
void FButtonStyle::UnlinkColors()
```

AST · строки 619–625

```
621 Вызывает Normal.UnlinkColors()
622 Вызывает Hovered.UnlinkColors()
623 Вызывает Pressed.UnlinkColors()
624 Вызывает Disabled.UnlinkColors()
```

<a id="sym-1571230"></a>

## FComboButtonStyle::FComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 648 · prototype

```
GENERATED_USTRUCT_BODY () FComboButtonStyle::FComboButtonStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571231"></a>

## FComboButtonStyle::FComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 649 · prototype

```
FComboButtonStyle::FComboButtonStyle(const FComboButtonStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567507)

<a id="sym-1571232"></a>

## FComboButtonStyle::~FComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 650 · prototype

```
FComboButtonStyle::~FComboButtonStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567508)

<a id="sym-1571233"></a>

## FComboButtonStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 652 · prototype

```
void FComboButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567509)

<a id="sym-1571234"></a>

## FComboButtonStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 655 · function

```
const FName FComboButtonStyle::GetTypeName() const
```

AST · строки 655–655

```
655 Возвращает TypeName
```

<a id="sym-1571235"></a>

## FComboButtonStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 657 · prototype

```
const FComboButtonStyle & FComboButtonStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567510)

<a id="sym-1571236"></a>

## FComboButtonStyle::SetButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 664 · function

```
FComboButtonStyle & FComboButtonStyle::SetButtonStyle(const FButtonStyle & InButtonStyle)
```

Границы Ctags · строки 664–664

```
664 Записывает в ButtonStyle значение InButtonStyle
664 Возвращает *this
```

<a id="sym-1571237"></a>

## FComboButtonStyle::SetDownArrowImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 671 · function

```
FComboButtonStyle & FComboButtonStyle::SetDownArrowImage(const FSlateBrush & InDownArrowImage)
```

Границы Ctags · строки 671–671

```
671 Записывает в DownArrowImage значение InDownArrowImage
671 Возвращает *this
```

<a id="sym-1571238"></a>

## FComboButtonStyle::SetShadowOffset

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 679 · function

```
FComboButtonStyle & FComboButtonStyle::SetShadowOffset(const UE::Slate::FDeprecateVector2DParameter & InShadowOffset)
```

Границы Ctags · строки 679–679

```
679 Записывает в ShadowOffset значение InShadowOffset
679 Возвращает *this
```

<a id="sym-1571239"></a>

## FComboButtonStyle::SetShadowColorAndOpacity

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 687 · function

```
FComboButtonStyle & FComboButtonStyle::SetShadowColorAndOpacity(const FLinearColor & InShadowColorAndOpacity)
```

Границы Ctags · строки 687–687

```
687 Записывает в ShadowColorAndOpacity значение InShadowColorAndOpacity
687 Возвращает *this
```

<a id="sym-1571240"></a>

## FComboButtonStyle::SetMenuBorderBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 694 · function

```
FComboButtonStyle & FComboButtonStyle::SetMenuBorderBrush(const FSlateBrush & InMenuBorderBrush)
```

Границы Ctags · строки 694–694

```
694 Записывает в MenuBorderBrush значение InMenuBorderBrush
694 Возвращает *this
```

<a id="sym-1571241"></a>

## FComboButtonStyle::SetMenuBorderPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 701 · function

```
FComboButtonStyle & FComboButtonStyle::SetMenuBorderPadding(const FMargin & InMenuBorderPadding)
```

Границы Ctags · строки 701–701

```
701 Записывает в MenuBorderPadding значение InMenuBorderPadding
701 Возвращает *this
```

<a id="sym-1571242"></a>

## FComboButtonStyle::SetContentPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 708 · function

```
FComboButtonStyle & FComboButtonStyle::SetContentPadding(const FMargin & InContentPadding)
```

Границы Ctags · строки 708–708

```
708 Записывает в ContentPadding значение InContentPadding
708 Возвращает *this
```

<a id="sym-1571243"></a>

## FComboButtonStyle::SetDownArrowPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 715 · function

```
FComboButtonStyle & FComboButtonStyle::SetDownArrowPadding(const FMargin & InDownArrowPadding)
```

Границы Ctags · строки 715–715

```
715 Записывает в DownArrowPadding значение InDownArrowPadding
715 Возвращает *this
```

<a id="sym-1571244"></a>

## FComboButtonStyle::SetDownArrowAlignment

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 722 · function

```
FComboButtonStyle & FComboButtonStyle::SetDownArrowAlignment(const EVerticalAlignment & InVAlign)
```

Границы Ctags · строки 722–722

```
722 Записывает в DownArrowAlign значение InVAlign
722 Возвращает *this
```

<a id="sym-1571245"></a>

## FComboButtonStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 728 · function

```
void FComboButtonStyle::UnlinkColors()
```

AST · строки 728–733

```
730 Вызывает ButtonStyle.UnlinkColors()
731 Вызывает DownArrowImage.UnlinkColors()
732 Вызывает MenuBorderBrush.UnlinkColors()
```

<a id="sym-1571246"></a>

## FComboBoxStyle::FComboBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 745 · prototype

```
GENERATED_USTRUCT_BODY () FComboBoxStyle::FComboBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571247"></a>

## FComboBoxStyle::FComboBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 746 · prototype

```
FComboBoxStyle::FComboBoxStyle(const FComboBoxStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567512)

<a id="sym-1571248"></a>

## FComboBoxStyle::~FComboBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 747 · prototype

```
FComboBoxStyle::~FComboBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567513)

<a id="sym-1571249"></a>

## FComboBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 749 · prototype

```
void FComboBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567514)

<a id="sym-1571250"></a>

## FComboBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 752 · function

```
const FName FComboBoxStyle::GetTypeName() const
```

AST · строки 752–752

```
752 Возвращает TypeName
```

<a id="sym-1571251"></a>

## FComboBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 754 · prototype

```
const FComboBoxStyle & FComboBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567515)

<a id="sym-1571252"></a>

## FComboBoxStyle::SetComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 761 · function

```
FComboBoxStyle & FComboBoxStyle::SetComboButtonStyle(const FComboButtonStyle & InComboButtonStyle)
```

Границы Ctags · строки 761–761

```
761 Записывает в ComboButtonStyle значение InComboButtonStyle
761 Возвращает *this
```

<a id="sym-1571253"></a>

## FComboBoxStyle::SetPressedSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 768 · function

```
FComboBoxStyle & FComboBoxStyle::SetPressedSound(const FSlateSound & InPressedSound)
```

Границы Ctags · строки 768–768

```
768 Записывает в PressedSlateSound значение InPressedSound
768 Возвращает *this
```

<a id="sym-1571254"></a>

## FComboBoxStyle::SetSelectionChangeSound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 775 · function

```
FComboBoxStyle & FComboBoxStyle::SetSelectionChangeSound(const FSlateSound & InSelectionChangeSound)
```

Границы Ctags · строки 775–775

```
775 Записывает в SelectionChangeSlateSound значение InSelectionChangeSound
775 Возвращает *this
```

<a id="sym-1571255"></a>

## FComboBoxStyle::SetContentPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 782 · function

```
FComboBoxStyle & FComboBoxStyle::SetContentPadding(const FMargin & InContentPadding)
```

Границы Ctags · строки 782–782

```
782 Записывает в ContentPadding значение InContentPadding
782 Возвращает *this
```

<a id="sym-1571256"></a>

## FComboBoxStyle::SetMenuRowPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 789 · function

```
FComboBoxStyle & FComboBoxStyle::SetMenuRowPadding(const FMargin & InMenuRowPadding)
```

Границы Ctags · строки 789–789

```
789 Записывает в MenuRowPadding значение InMenuRowPadding
789 Возвращает *this
```

<a id="sym-1571257"></a>

## FComboBoxStyle::PostSerialize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 802 · prototype

```
void FComboBoxStyle::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567516)

Комментарий исходника

```
Used to upgrade the deprecated FName sound properties into the new-style FSlateSound properties
```

<a id="sym-1571258"></a>

## FComboBoxStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 809 · function

```
void FComboBoxStyle::UnlinkColors()
```

Передаёт управление ComboButtonStyle.UnlinkColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 809–812

```
811 Вызывает ComboButtonStyle.UnlinkColors()
```

<a id="sym-1571259"></a>

## FHyperlinkStyle::FHyperlinkStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 835 · prototype

```
GENERATED_USTRUCT_BODY () FHyperlinkStyle::FHyperlinkStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571260"></a>

## FHyperlinkStyle::FHyperlinkStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 836 · prototype

```
FHyperlinkStyle::FHyperlinkStyle(const FHyperlinkStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567518)

<a id="sym-1571261"></a>

## FHyperlinkStyle::~FHyperlinkStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 838 · prototype

```
FHyperlinkStyle::~FHyperlinkStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567519)

<a id="sym-1571262"></a>

## FHyperlinkStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 840 · prototype

```
void FHyperlinkStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567520)

<a id="sym-1571263"></a>

## FHyperlinkStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 843 · function

```
const FName FHyperlinkStyle::GetTypeName() const
```

AST · строки 843–843

```
843 Возвращает TypeName
```

<a id="sym-1571264"></a>

## FHyperlinkStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 845 · prototype

```
const FHyperlinkStyle & FHyperlinkStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567521)

<a id="sym-1571265"></a>

## FHyperlinkStyle::SetUnderlineStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 850 · function

```
FHyperlinkStyle & FHyperlinkStyle::SetUnderlineStyle(const FButtonStyle & InUnderlineStyle)
```

Границы Ctags · строки 850–850

```
850 Записывает в UnderlineStyle значение InUnderlineStyle
850 Возвращает *this
```

<a id="sym-1571266"></a>

## FHyperlinkStyle::SetTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 855 · function

```
FHyperlinkStyle & FHyperlinkStyle::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

Границы Ctags · строки 855–855

```
855 Записывает в TextStyle значение InTextStyle
855 Возвращает *this
```

<a id="sym-1571267"></a>

## FHyperlinkStyle::SetPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 860 · function

```
FHyperlinkStyle & FHyperlinkStyle::SetPadding(const FMargin & InPadding)
```

Границы Ctags · строки 860–860

```
860 Записывает в Padding значение InPadding
860 Возвращает *this
```

<a id="sym-1571268"></a>

## FEditableTextStyle::FEditableTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 871 · prototype

```
GENERATED_USTRUCT_BODY () FEditableTextStyle::FEditableTextStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571269"></a>

## FEditableTextStyle::FEditableTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 872 · prototype

```
FEditableTextStyle::FEditableTextStyle(const FEditableTextStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567523)

<a id="sym-1571270"></a>

## FEditableTextStyle::~FEditableTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 873 · prototype

```
FEditableTextStyle::~FEditableTextStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567524)

<a id="sym-1571271"></a>

## FEditableTextStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 875 · prototype

```
void FEditableTextStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567525)

<a id="sym-1571272"></a>

## FEditableTextStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 878 · function

```
const FName FEditableTextStyle::GetTypeName() const
```

AST · строки 878–878

```
878 Возвращает TypeName
```

<a id="sym-1571273"></a>

## FEditableTextStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 880 · prototype

```
const FEditableTextStyle & FEditableTextStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567526)

<a id="sym-1571274"></a>

## FEditableTextStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 885 · function

```
FEditableTextStyle & FEditableTextStyle::SetFont(const FSlateFontInfo & InFont)
```

Границы Ctags · строки 885–885

```
885 Записывает в Font значение InFont
885 Возвращает *this
```

<a id="sym-1571275"></a>

## FEditableTextStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 888 · prototype

```
FEditableTextStyle & FEditableTextStyle::SetFont(const FName & InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567527)

<a id="sym-1571276"></a>

## FEditableTextStyle::SetFontMaterial

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 890 · function

```
FEditableTextStyle & FEditableTextStyle::SetFontMaterial(UObject * InMaterial)
```

Границы Ctags · строки 890–890

```
890 Записывает в Font.FontMaterial значение InMaterial
890 Возвращает *this
```

<a id="sym-1571277"></a>

## FEditableTextStyle::SetFontOutlineMaterial

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 891 · function

```
FEditableTextStyle & FEditableTextStyle::SetFontOutlineMaterial(UObject * InMaterial)
```

Границы Ctags · строки 891–891

```
891 Записывает в Font.OutlineSettings.OutlineMaterial значение InMaterial
891 Возвращает *this
```

<a id="sym-1571278"></a>

## FEditableTextStyle::SetColorAndOpacity

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 896 · function

```
FEditableTextStyle & FEditableTextStyle::SetColorAndOpacity(const FSlateColor & InColorAndOpacity)
```

Границы Ctags · строки 896–896

```
896 Записывает в ColorAndOpacity значение InColorAndOpacity
896 Возвращает *this
```

<a id="sym-1571279"></a>

## FEditableTextStyle::SetBackgroundImageSelected

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 901 · function

```
FEditableTextStyle & FEditableTextStyle::SetBackgroundImageSelected(const FSlateBrush & InBackgroundImageSelected)
```

Границы Ctags · строки 901–901

```
901 Записывает в BackgroundImageSelected значение InBackgroundImageSelected
901 Возвращает *this
```

<a id="sym-1571280"></a>

## FEditableTextStyle::SetBackgroundImageComposing

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 906 · function

```
FEditableTextStyle & FEditableTextStyle::SetBackgroundImageComposing(const FSlateBrush & InBackgroundImageComposing)
```

Границы Ctags · строки 906–906

```
906 Записывает в BackgroundImageComposing значение InBackgroundImageComposing
906 Возвращает *this
```

<a id="sym-1571281"></a>

## FEditableTextStyle::SetCaretImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 911 · function

```
FEditableTextStyle & FEditableTextStyle::SetCaretImage(const FSlateBrush & InCaretImage)
```

Границы Ctags · строки 911–911

```
911 Записывает в CaretImage значение InCaretImage
911 Возвращает *this
```

<a id="sym-1571282"></a>

## FEditableTextStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 917 · function

```
void FEditableTextStyle::UnlinkColors()
```

AST · строки 917–923

```
919 Вызывает ColorAndOpacity.Unlink()
920 Вызывает BackgroundImageSelected.UnlinkColors()
921 Вызывает BackgroundImageComposing.UnlinkColors()
922 Вызывает CaretImage.UnlinkColors()
```

<a id="sym-1571283"></a>

## FScrollBarStyle::FScrollBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 935 · prototype

```
GENERATED_USTRUCT_BODY () FScrollBarStyle::FScrollBarStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571284"></a>

## FScrollBarStyle::FScrollBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 936 · prototype

```
FScrollBarStyle::FScrollBarStyle(const FScrollBarStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567544)

<a id="sym-1571285"></a>

## FScrollBarStyle::~FScrollBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 937 · prototype

```
FScrollBarStyle::~FScrollBarStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567545)

<a id="sym-1571286"></a>

## FScrollBarStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 939 · prototype

```
void FScrollBarStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567546)

<a id="sym-1571287"></a>

## FScrollBarStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 942 · function

```
const FName FScrollBarStyle::GetTypeName() const
```

AST · строки 942–942

```
942 Возвращает TypeName
```

<a id="sym-1571288"></a>

## FScrollBarStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 944 · prototype

```
const FScrollBarStyle & FScrollBarStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567547)

<a id="sym-1571289"></a>

## FScrollBarStyle::SetHorizontalBackgroundImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 949 · function

```
FScrollBarStyle & FScrollBarStyle::SetHorizontalBackgroundImage(const FSlateBrush & InHorizontalBackgroundImage)
```

Границы Ctags · строки 949–949

```
949 Записывает в HorizontalBackgroundImage значение InHorizontalBackgroundImage
949 Возвращает *this
```

<a id="sym-1571290"></a>

## FScrollBarStyle::SetVerticalBackgroundImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 954 · function

```
FScrollBarStyle & FScrollBarStyle::SetVerticalBackgroundImage(const FSlateBrush & InVerticalBackgroundImage)
```

Границы Ctags · строки 954–954

```
954 Записывает в VerticalBackgroundImage значение InVerticalBackgroundImage
954 Возвращает *this
```

<a id="sym-1571291"></a>

## FScrollBarStyle::SetVerticalTopSlotImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 959 · function

```
FScrollBarStyle & FScrollBarStyle::SetVerticalTopSlotImage(const FSlateBrush & Value)
```

Границы Ctags · строки 959–959

```
959 Записывает в VerticalTopSlotImage значение Value
959 Возвращает *this
```

<a id="sym-1571292"></a>

## FScrollBarStyle::SetHorizontalTopSlotImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 964 · function

```
FScrollBarStyle & FScrollBarStyle::SetHorizontalTopSlotImage(const FSlateBrush & Value)
```

Границы Ctags · строки 964–964

```
964 Записывает в HorizontalTopSlotImage значение Value
964 Возвращает *this
```

<a id="sym-1571293"></a>

## FScrollBarStyle::SetVerticalBottomSlotImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 969 · function

```
FScrollBarStyle & FScrollBarStyle::SetVerticalBottomSlotImage(const FSlateBrush & Value)
```

Границы Ctags · строки 969–969

```
969 Записывает в VerticalBottomSlotImage значение Value
969 Возвращает *this
```

<a id="sym-1571294"></a>

## FScrollBarStyle::SetHorizontalBottomSlotImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 974 · function

```
FScrollBarStyle & FScrollBarStyle::SetHorizontalBottomSlotImage(const FSlateBrush & Value)
```

Границы Ctags · строки 974–974

```
974 Записывает в HorizontalBottomSlotImage значение Value
974 Возвращает *this
```

<a id="sym-1571295"></a>

## FScrollBarStyle::SetNormalThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 979 · function

```
FScrollBarStyle & FScrollBarStyle::SetNormalThumbImage(const FSlateBrush & InNormalThumbImage)
```

Границы Ctags · строки 979–979

```
979 Записывает в NormalThumbImage значение InNormalThumbImage
979 Возвращает *this
```

<a id="sym-1571296"></a>

## FScrollBarStyle::SetHoveredThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 984 · function

```
FScrollBarStyle & FScrollBarStyle::SetHoveredThumbImage(const FSlateBrush & InHoveredThumbImage)
```

Границы Ctags · строки 984–984

```
984 Записывает в HoveredThumbImage значение InHoveredThumbImage
984 Возвращает *this
```

<a id="sym-1571297"></a>

## FScrollBarStyle::SetDraggedThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 989 · function

```
FScrollBarStyle & FScrollBarStyle::SetDraggedThumbImage(const FSlateBrush & InDraggedThumbImage)
```

Границы Ctags · строки 989–989

```
989 Записывает в DraggedThumbImage значение InDraggedThumbImage
989 Возвращает *this
```

<a id="sym-1571298"></a>

## FScrollBarStyle::SetThickness

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 993 · function

```
FScrollBarStyle & FScrollBarStyle::SetThickness(float InThickness)
```

Границы Ctags · строки 993–993

```
993 Записывает в Thickness значение InThickness
993 Возвращает *this
```

<a id="sym-1571299"></a>

## FScrollBarStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 999 · function

```
void FScrollBarStyle::UnlinkColors()
```

AST · строки 999–1010

```
1001 Вызывает HorizontalBackgroundImage.UnlinkColors()
1002 Вызывает VerticalBackgroundImage.UnlinkColors()
1003 Вызывает VerticalTopSlotImage.UnlinkColors()
1004 Вызывает HorizontalTopSlotImage.UnlinkColors()
1005 Вызывает VerticalBottomSlotImage.UnlinkColors()
1006 Вызывает HorizontalBottomSlotImage.UnlinkColors()
1007 Вызывает NormalThumbImage.UnlinkColors()
1008 Вызывает HoveredThumbImage.UnlinkColors()
1009 Вызывает DraggedThumbImage.UnlinkColors()
```

<a id="sym-1571300"></a>

## FEditableTextBoxStyle::FEditableTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1022 · prototype

```
GENERATED_USTRUCT_BODY () FEditableTextBoxStyle::FEditableTextBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571301"></a>

## FEditableTextBoxStyle::FEditableTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1023 · prototype

```
FEditableTextBoxStyle::FEditableTextBoxStyle(const FEditableTextBoxStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567529)

<a id="sym-1571302"></a>

## FEditableTextBoxStyle::operator =

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1024 · prototype

```
FEditableTextBoxStyle & FEditableTextBoxStyle::operator =(const FEditableTextBoxStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567530)

<a id="sym-1571303"></a>

## FEditableTextBoxStyle::~FEditableTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1025 · prototype

```
FEditableTextBoxStyle::~FEditableTextBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567531)

<a id="sym-1571304"></a>

## FEditableTextBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1027 · prototype

```
void FEditableTextBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567532)

<a id="sym-1571305"></a>

## FEditableTextBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1030 · function

```
const FName FEditableTextBoxStyle::GetTypeName() const
```

AST · строки 1030–1030

```
1030 Возвращает TypeName
```

<a id="sym-1571306"></a>

## FEditableTextBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1032 · prototype

```
const FEditableTextBoxStyle & FEditableTextBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567533)

<a id="sym-1571307"></a>

## FEditableTextBoxStyle::SetBackgroundImageNormal

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1037 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetBackgroundImageNormal(const FSlateBrush & InBackgroundImageNormal)
```

Границы Ctags · строки 1037–1037

```
1037 Записывает в BackgroundImageNormal значение InBackgroundImageNormal
1037 Возвращает *this
```

<a id="sym-1571308"></a>

## FEditableTextBoxStyle::SetBackgroundImageHovered

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1042 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetBackgroundImageHovered(const FSlateBrush & InBackgroundImageHovered)
```

Границы Ctags · строки 1042–1042

```
1042 Записывает в BackgroundImageHovered значение InBackgroundImageHovered
1042 Возвращает *this
```

<a id="sym-1571309"></a>

## FEditableTextBoxStyle::SetBackgroundImageFocused

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1047 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetBackgroundImageFocused(const FSlateBrush & InBackgroundImageFocused)
```

Границы Ctags · строки 1047–1047

```
1047 Записывает в BackgroundImageFocused значение InBackgroundImageFocused
1047 Возвращает *this
```

<a id="sym-1571310"></a>

## FEditableTextBoxStyle::SetBackgroundImageReadOnly

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1052 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetBackgroundImageReadOnly(const FSlateBrush & InBackgroundImageReadOnly)
```

Границы Ctags · строки 1052–1052

```
1052 Записывает в BackgroundImageReadOnly значение InBackgroundImageReadOnly
1052 Возвращает *this
```

<a id="sym-1571311"></a>

## FEditableTextBoxStyle::SetPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1057 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetPadding(const FMargin & InPadding)
```

Границы Ctags · строки 1057–1057

```
1057 Записывает в Padding значение InPadding
1057 Возвращает *this
```

<a id="sym-1571312"></a>

## FEditableTextBoxStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1065 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetFont(const FSlateFontInfo & InFont)
```

Границы Ctags · строки 1065–1065

```
1065 Записывает в TextStyle.Font значение InFont
1065 Возвращает *this
```

<a id="sym-1571313"></a>

## FEditableTextBoxStyle::SetFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1068 · prototype

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetFont(const FName & InFontName,float InSize)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567534)

<a id="sym-1571314"></a>

## FEditableTextBoxStyle::SetTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1073 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

Границы Ctags · строки 1073–1073

```
1073 Записывает в TextStyle значение InTextStyle
1073 Возвращает *this
```

<a id="sym-1571315"></a>

## FEditableTextBoxStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1078 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetForegroundColor(const FSlateColor & InForegroundColor)
```

Границы Ctags · строки 1078–1078

```
1078 Записывает в ForegroundColor значение InForegroundColor
1078 Возвращает *this
```

<a id="sym-1571316"></a>

## FEditableTextBoxStyle::SetBackgroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1083 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetBackgroundColor(const FSlateColor & InBackgroundColor)
```

Границы Ctags · строки 1083–1083

```
1083 Записывает в BackgroundColor значение InBackgroundColor
1083 Возвращает *this
```

<a id="sym-1571317"></a>

## FEditableTextBoxStyle::SetReadOnlyForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1088 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetReadOnlyForegroundColor(const FSlateColor & InReadOnlyForegroundColor)
```

Границы Ctags · строки 1088–1088

```
1088 Записывает в ReadOnlyForegroundColor значение InReadOnlyForegroundColor
1088 Возвращает *this
```

<a id="sym-1571318"></a>

## FEditableTextBoxStyle::SetFocusedForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1093 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetFocusedForegroundColor(const FSlateColor & InFocusedForegroundColor)
```

Границы Ctags · строки 1093–1093

```
1093 Записывает в FocusedForegroundColor значение InFocusedForegroundColor
1093 Возвращает *this
```

<a id="sym-1571319"></a>

## FEditableTextBoxStyle::SetHScrollBarPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1098 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetHScrollBarPadding(const FMargin & InPadding)
```

Границы Ctags · строки 1098–1098

```
1098 Записывает в HScrollBarPadding значение InPadding
1098 Возвращает *this
```

<a id="sym-1571320"></a>

## FEditableTextBoxStyle::SetVScrollBarPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1103 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetVScrollBarPadding(const FMargin & InPadding)
```

Границы Ctags · строки 1103–1103

```
1103 Записывает в VScrollBarPadding значение InPadding
1103 Возвращает *this
```

<a id="sym-1571321"></a>

## FEditableTextBoxStyle::SetScrollBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1108 · function

```
FEditableTextBoxStyle & FEditableTextBoxStyle::SetScrollBarStyle(const FScrollBarStyle & InScrollBarStyle)
```

Границы Ctags · строки 1108–1108

```
1108 Записывает в ScrollBarStyle значение InScrollBarStyle
1108 Возвращает *this
```

<a id="sym-1571322"></a>

## FEditableTextBoxStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1114 · function

```
void FEditableTextBoxStyle::UnlinkColors()
```

AST · строки 1114–1125

```
1116 Вызывает BackgroundImageNormal.UnlinkColors()
1117 Вызывает BackgroundImageHovered.UnlinkColors()
1118 Вызывает BackgroundImageFocused.UnlinkColors()
1119 Вызывает BackgroundImageReadOnly.UnlinkColors()
1120 Вызывает ForegroundColor.Unlink()
1121 Вызывает BackgroundColor.Unlink()
1122 Вызывает ReadOnlyForegroundColor.Unlink()
1123 Вызывает FocusedForegroundColor.Unlink()
1124 Вызывает ScrollBarStyle.UnlinkColors()
```

<a id="sym-1571323"></a>

## FInlineEditableTextBlockStyle::FInlineEditableTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1137 · prototype

```
GENERATED_USTRUCT_BODY () FInlineEditableTextBlockStyle::FInlineEditableTextBlockStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571324"></a>

## FInlineEditableTextBlockStyle::~FInlineEditableTextBlockStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1139 · prototype

```
FInlineEditableTextBlockStyle::~FInlineEditableTextBlockStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567536)

<a id="sym-1571325"></a>

## FInlineEditableTextBlockStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1141 · prototype

```
void FInlineEditableTextBlockStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567537)

<a id="sym-1571326"></a>

## FInlineEditableTextBlockStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1144 · function

```
const FName FInlineEditableTextBlockStyle::GetTypeName() const
```

AST · строки 1144–1144

```
1144 Возвращает TypeName
```

<a id="sym-1571327"></a>

## FInlineEditableTextBlockStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1146 · prototype

```
const FInlineEditableTextBlockStyle & FInlineEditableTextBlockStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567538)

<a id="sym-1571328"></a>

## FInlineEditableTextBlockStyle::SetEditableTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1151 · function

```
FInlineEditableTextBlockStyle & FInlineEditableTextBlockStyle::SetEditableTextBoxStyle(const FEditableTextBoxStyle & InEditableTextBoxStyle)
```

Границы Ctags · строки 1151–1151

```
1151 Записывает в EditableTextBoxStyle значение InEditableTextBoxStyle
1151 Возвращает *this
```

<a id="sym-1571329"></a>

## FInlineEditableTextBlockStyle::SetTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1156 · function

```
FInlineEditableTextBlockStyle & FInlineEditableTextBlockStyle::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

Границы Ctags · строки 1156–1156

```
1156 Записывает в TextStyle значение InTextStyle
1156 Возвращает *this
```

<a id="sym-1571330"></a>

## FProgressBarStyle::FProgressBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1168 · prototype

```
GENERATED_USTRUCT_BODY () FProgressBarStyle::FProgressBarStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571331"></a>

## FProgressBarStyle::~FProgressBarStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1170 · prototype

```
FProgressBarStyle::~FProgressBarStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567540)

<a id="sym-1571332"></a>

## FProgressBarStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1172 · prototype

```
void FProgressBarStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567541)

<a id="sym-1571333"></a>

## FProgressBarStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1175 · function

```
const FName FProgressBarStyle::GetTypeName() const
```

AST · строки 1175–1175

```
1175 Возвращает TypeName
```

<a id="sym-1571334"></a>

## FProgressBarStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1177 · prototype

```
const FProgressBarStyle & FProgressBarStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567542)

<a id="sym-1571335"></a>

## FProgressBarStyle::SetBackgroundImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1182 · function

```
FProgressBarStyle & FProgressBarStyle::SetBackgroundImage(const FSlateBrush & InBackgroundImage)
```

Границы Ctags · строки 1182–1182

```
1182 Записывает в BackgroundImage значение InBackgroundImage
1182 Возвращает *this
```

<a id="sym-1571336"></a>

## FProgressBarStyle::SetFillImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1187 · function

```
FProgressBarStyle & FProgressBarStyle::SetFillImage(const FSlateBrush & InFillImage)
```

Границы Ctags · строки 1187–1187

```
1187 Записывает в FillImage значение InFillImage
1187 Возвращает *this
```

<a id="sym-1571337"></a>

## FProgressBarStyle::SetMarqueeImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1192 · function

```
FProgressBarStyle & FProgressBarStyle::SetMarqueeImage(const FSlateBrush & InMarqueeImage)
```

Границы Ctags · строки 1192–1192

```
1192 Записывает в MarqueeImage значение InMarqueeImage
1192 Возвращает *this
```

<a id="sym-1571338"></a>

## FProgressBarStyle::SetEnableFillAnimation

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1198 · function

```
FProgressBarStyle & FProgressBarStyle::SetEnableFillAnimation(bool InEnableFillAnimation)
```

Границы Ctags · строки 1198–1198

```
1198 Записывает в EnableFillAnimation значение InEnableFillAnimation
1198 Возвращает *this
```

<a id="sym-1571339"></a>

## FProgressBarStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1204 · function

```
void FProgressBarStyle::UnlinkColors()
```

AST · строки 1204–1209

```
1206 Вызывает BackgroundImage.UnlinkColors()
1207 Вызывает FillImage.UnlinkColors()
1208 Вызывает MarqueeImage.UnlinkColors()
```

<a id="sym-1571340"></a>

## FExpandableAreaStyle::FExpandableAreaStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1221 · prototype

```
GENERATED_USTRUCT_BODY () FExpandableAreaStyle::FExpandableAreaStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571341"></a>

## FExpandableAreaStyle::~FExpandableAreaStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1223 · prototype

```
FExpandableAreaStyle::~FExpandableAreaStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567549)

<a id="sym-1571342"></a>

## FExpandableAreaStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1225 · prototype

```
void FExpandableAreaStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567550)

<a id="sym-1571343"></a>

## FExpandableAreaStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1228 · function

```
const FName FExpandableAreaStyle::GetTypeName() const
```

AST · строки 1228–1228

```
1228 Возвращает TypeName
```

<a id="sym-1571344"></a>

## FExpandableAreaStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1230 · prototype

```
const FExpandableAreaStyle & FExpandableAreaStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567551)

<a id="sym-1571345"></a>

## FExpandableAreaStyle::SetCollapsedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1235 · function

```
FExpandableAreaStyle & FExpandableAreaStyle::SetCollapsedImage(const FSlateBrush & InCollapsedImage)
```

Границы Ctags · строки 1235–1235

```
1235 Записывает в CollapsedImage значение InCollapsedImage
1235 Возвращает *this
```

<a id="sym-1571346"></a>

## FExpandableAreaStyle::SetExpandedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1240 · function

```
FExpandableAreaStyle & FExpandableAreaStyle::SetExpandedImage(const FSlateBrush & InExpandedImage)
```

Границы Ctags · строки 1240–1240

```
1240 Записывает в ExpandedImage значение InExpandedImage
1240 Возвращает *this
```

<a id="sym-1571347"></a>

## FExpandableAreaStyle::SetRolloutAnimationSeconds

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1245 · function

```
FExpandableAreaStyle & FExpandableAreaStyle::SetRolloutAnimationSeconds(float InLengthSeconds)
```

Границы Ctags · строки 1245–1245

```
1245 Записывает в RolloutAnimationSeconds значение InLengthSeconds
1245 Возвращает *this
```

<a id="sym-1571348"></a>

## FExpandableAreaStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1251 · function

```
void FExpandableAreaStyle::UnlinkColors()
```

AST · строки 1251–1255

```
1253 Вызывает CollapsedImage.UnlinkColors()
1254 Вызывает ExpandedImage.UnlinkColors()
```

<a id="sym-1571349"></a>

## FSearchBoxStyle::FSearchBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1267 · prototype

```
GENERATED_USTRUCT_BODY () FSearchBoxStyle::FSearchBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571350"></a>

## FSearchBoxStyle::~FSearchBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1269 · prototype

```
FSearchBoxStyle::~FSearchBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567553)

<a id="sym-1571351"></a>

## FSearchBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1271 · prototype

```
void FSearchBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567555)

<a id="sym-1571352"></a>

## FSearchBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1274 · function

```
const FName FSearchBoxStyle::GetTypeName() const
```

AST · строки 1274–1274

```
1274 Возвращает TypeName
```

<a id="sym-1571353"></a>

## FSearchBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1276 · prototype

```
const FSearchBoxStyle & FSearchBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567556)

<a id="sym-1571354"></a>

## FSearchBoxStyle::SetTextBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1281 · prototype

```
FSearchBoxStyle & FSearchBoxStyle::SetTextBoxStyle(const FEditableTextBoxStyle & InTextBoxStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567554)

<a id="sym-1571355"></a>

## FSearchBoxStyle::SetActiveFont

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1286 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetActiveFont(const FSlateFontInfo & InFontInfo)
```

Границы Ctags · строки 1286–1286

```
1286 Записывает в ActiveFontInfo значение InFontInfo
1286 Возвращает *this
```

<a id="sym-1571356"></a>

## FSearchBoxStyle::SetUpArrowImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1291 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetUpArrowImage(const FSlateBrush & InUpArrowImage)
```

Границы Ctags · строки 1291–1291

```
1291 Записывает в UpArrowImage значение InUpArrowImage
1291 Возвращает *this
```

<a id="sym-1571357"></a>

## FSearchBoxStyle::SetDownArrowImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1296 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetDownArrowImage(const FSlateBrush & InDownArrowImage)
```

Границы Ctags · строки 1296–1296

```
1296 Записывает в DownArrowImage значение InDownArrowImage
1296 Возвращает *this
```

<a id="sym-1571358"></a>

## FSearchBoxStyle::SetGlassImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1301 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetGlassImage(const FSlateBrush & InGlassImage)
```

Границы Ctags · строки 1301–1301

```
1301 Записывает в GlassImage значение InGlassImage
1301 Возвращает *this
```

<a id="sym-1571359"></a>

## FSearchBoxStyle::SetClearImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1306 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetClearImage(const FSlateBrush & InClearImage)
```

Границы Ctags · строки 1306–1306

```
1306 Записывает в ClearImage значение InClearImage
1306 Возвращает *this
```

<a id="sym-1571360"></a>

## FSearchBoxStyle::SetImagePadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1311 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetImagePadding(const FMargin & InImagePadding)
```

Границы Ctags · строки 1311–1311

```
1311 Записывает в ImagePadding значение InImagePadding
1311 Возвращает *this
```

<a id="sym-1571361"></a>

## FSearchBoxStyle::SetImageSizeOverride

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1316 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetImageSizeOverride(const TOptional<FVector2D> & InImageSizeOverride)
```

Границы Ctags · строки 1316–1316

```
1316 Записывает в ImageSizeOverride значение InImageSizeOverride
1316 Возвращает *this
```

<a id="sym-1571362"></a>

## FSearchBoxStyle::SetLeftAlignButtons

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1321 · prototype

```
FSearchBoxStyle & FSearchBoxStyle::SetLeftAlignButtons(bool bInLeftAlignButtons)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567557)

<a id="sym-1571363"></a>

## FSearchBoxStyle::SetLeftAlignSearchResultButtons

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1326 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetLeftAlignSearchResultButtons(bool bInLeftAlignSearchResultButtons)
```

Границы Ctags · строки 1326–1326

```
1326 Записывает в bLeftAlignSearchResultButtons значение bInLeftAlignSearchResultButtons
1326 Возвращает *this
```

<a id="sym-1571364"></a>

## FSearchBoxStyle::SetLeftAlignGlassImageAndClearButton

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1331 · function

```
FSearchBoxStyle & FSearchBoxStyle::SetLeftAlignGlassImageAndClearButton(bool bInLeftAlignGlassImageAndClearButton)
```

Границы Ctags · строки 1331–1331

```
1331 Записывает в bLeftAlignGlassImageAndClearButton значение bInLeftAlignGlassImageAndClearButton
1331 Возвращает *this
```

<a id="sym-1571365"></a>

## FSliderStyle::FSliderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1343 · prototype

```
GENERATED_USTRUCT_BODY () FSliderStyle::FSliderStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571366"></a>

## FSliderStyle::FSliderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1344 · prototype

```
FSliderStyle::FSliderStyle(const FSliderStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567559)

<a id="sym-1571367"></a>

## FSliderStyle::~FSliderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1345 · prototype

```
FSliderStyle::~FSliderStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567560)

<a id="sym-1571368"></a>

## FSliderStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1347 · prototype

```
void FSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567561)

<a id="sym-1571369"></a>

## FSliderStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1350 · function

```
const FName FSliderStyle::GetTypeName() const
```

AST · строки 1350–1350

```
1350 Возвращает TypeName
```

<a id="sym-1571370"></a>

## FSliderStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1352 · prototype

```
const FSliderStyle & FSliderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567562)

<a id="sym-1571371"></a>

## FSliderStyle::SetNormalBarImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1357 · function

```
FSliderStyle & FSliderStyle::SetNormalBarImage(const FSlateBrush & InNormalBarImage)
```

Границы Ctags · строки 1357–1357

```
1357 Записывает в NormalBarImage значение InNormalBarImage
1357 Возвращает *this
```

<a id="sym-1571372"></a>

## FSliderStyle::SetHoveredBarImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1362 · function

```
FSliderStyle & FSliderStyle::SetHoveredBarImage(const FSlateBrush & InHoveredBarImage)
```

Границы Ctags · строки 1362–1362

```
1362 Записывает в HoveredBarImage значение InHoveredBarImage
1362 Возвращает *this
```

<a id="sym-1571373"></a>

## FSliderStyle::SetDisabledBarImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1367 · function

```
FSliderStyle & FSliderStyle::SetDisabledBarImage(const FSlateBrush & InDisabledBarImage)
```

Границы Ctags · строки 1367–1367

```
1367 Записывает в DisabledBarImage значение InDisabledBarImage
1367 Возвращает *this
```

<a id="sym-1571374"></a>

## FSliderStyle::SetNormalThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1372 · function

```
FSliderStyle & FSliderStyle::SetNormalThumbImage(const FSlateBrush & InNormalThumbImage)
```

Границы Ctags · строки 1372–1372

```
1372 Записывает в NormalThumbImage значение InNormalThumbImage
1372 Возвращает *this
```

<a id="sym-1571375"></a>

## FSliderStyle::SetHoveredThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1377 · function

```
FSliderStyle & FSliderStyle::SetHoveredThumbImage(const FSlateBrush & InHoveredThumbImage)
```

Границы Ctags · строки 1377–1377

```
1377 Записывает в HoveredThumbImage значение InHoveredThumbImage
1377 Возвращает *this
```

<a id="sym-1571376"></a>

## FSliderStyle::SetDisabledThumbImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1382 · function

```
FSliderStyle & FSliderStyle::SetDisabledThumbImage(const FSlateBrush & InDisabledThumbImage)
```

Границы Ctags · строки 1382–1382

```
1382 Записывает в DisabledThumbImage значение InDisabledThumbImage
1382 Возвращает *this
```

<a id="sym-1571377"></a>

## FSliderStyle::SetBarThickness

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1386 · function

```
FSliderStyle & FSliderStyle::SetBarThickness(float InBarThickness)
```

Границы Ctags · строки 1386–1386

```
1386 Записывает в BarThickness значение InBarThickness
1386 Возвращает *this
```

<a id="sym-1571378"></a>

## FSliderStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1392 · function

```
void FSliderStyle::UnlinkColors()
```

AST · строки 1392–1400

```
1394 Вызывает NormalBarImage.UnlinkColors()
1395 Вызывает HoveredBarImage.UnlinkColors()
1396 Вызывает DisabledBarImage.UnlinkColors()
1397 Вызывает NormalThumbImage.UnlinkColors()
1398 Вызывает HoveredThumbImage.UnlinkColors()
1399 Вызывает DisabledThumbImage.UnlinkColors()
```

<a id="sym-1571379"></a>

## FVolumeControlStyle::FVolumeControlStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1412 · prototype

```
GENERATED_USTRUCT_BODY () FVolumeControlStyle::FVolumeControlStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571380"></a>

## FVolumeControlStyle::~FVolumeControlStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1414 · prototype

```
FVolumeControlStyle::~FVolumeControlStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567564)

<a id="sym-1571381"></a>

## FVolumeControlStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1416 · prototype

```
void FVolumeControlStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567565)

<a id="sym-1571382"></a>

## FVolumeControlStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1419 · function

```
const FName FVolumeControlStyle::GetTypeName() const
```

AST · строки 1419–1419

```
1419 Возвращает TypeName
```

<a id="sym-1571383"></a>

## FVolumeControlStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1421 · prototype

```
const FVolumeControlStyle & FVolumeControlStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567566)

<a id="sym-1571384"></a>

## FVolumeControlStyle::SetSliderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1426 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetSliderStyle(const FSliderStyle & InSliderStyle)
```

Границы Ctags · строки 1426–1426

```
1426 Записывает в SliderStyle значение InSliderStyle
1426 Возвращает *this
```

<a id="sym-1571385"></a>

## FVolumeControlStyle::SetHighVolumeImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1431 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetHighVolumeImage(const FSlateBrush & InHighVolumeImage)
```

Границы Ctags · строки 1431–1431

```
1431 Записывает в HighVolumeImage значение InHighVolumeImage
1431 Возвращает *this
```

<a id="sym-1571386"></a>

## FVolumeControlStyle::SetMidVolumeImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1436 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetMidVolumeImage(const FSlateBrush & InMidVolumeImage)
```

Границы Ctags · строки 1436–1436

```
1436 Записывает в MidVolumeImage значение InMidVolumeImage
1436 Возвращает *this
```

<a id="sym-1571387"></a>

## FVolumeControlStyle::SetLowVolumeImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1441 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetLowVolumeImage(const FSlateBrush & InLowVolumeImage)
```

Границы Ctags · строки 1441–1441

```
1441 Записывает в LowVolumeImage значение InLowVolumeImage
1441 Возвращает *this
```

<a id="sym-1571388"></a>

## FVolumeControlStyle::SetNoVolumeImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1446 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetNoVolumeImage(const FSlateBrush & InNoVolumeImage)
```

Границы Ctags · строки 1446–1446

```
1446 Записывает в NoVolumeImage значение InNoVolumeImage
1446 Возвращает *this
```

<a id="sym-1571389"></a>

## FVolumeControlStyle::SetMutedImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1451 · function

```
FVolumeControlStyle & FVolumeControlStyle::SetMutedImage(const FSlateBrush & InMutedImage)
```

Границы Ctags · строки 1451–1451

```
1451 Записывает в MutedImage значение InMutedImage
1451 Возвращает *this
```

<a id="sym-1571390"></a>

## FInlineTextImageStyle::FInlineTextImageStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1462 · prototype

```
GENERATED_USTRUCT_BODY () FInlineTextImageStyle::FInlineTextImageStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571391"></a>

## FInlineTextImageStyle::FInlineTextImageStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1463 · prototype

```
FInlineTextImageStyle::FInlineTextImageStyle(const FInlineTextImageStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567568)

<a id="sym-1571392"></a>

## FInlineTextImageStyle::~FInlineTextImageStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1464 · prototype

```
FInlineTextImageStyle::~FInlineTextImageStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567569)

<a id="sym-1571393"></a>

## FInlineTextImageStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1466 · prototype

```
void FInlineTextImageStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567570)

<a id="sym-1571394"></a>

## FInlineTextImageStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1469 · function

```
const FName FInlineTextImageStyle::GetTypeName() const
```

AST · строки 1469–1469

```
1469 Возвращает TypeName
```

<a id="sym-1571395"></a>

## FInlineTextImageStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1471 · prototype

```
const FInlineTextImageStyle & FInlineTextImageStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567571)

<a id="sym-1571396"></a>

## FInlineTextImageStyle::SetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1476 · function

```
FInlineTextImageStyle & FInlineTextImageStyle::SetImage(const FSlateBrush & InImage)
```

Границы Ctags · строки 1476–1476

```
1476 Записывает в Image значение InImage
1476 Возвращает *this
```

<a id="sym-1571397"></a>

## FInlineTextImageStyle::SetBaseline

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1481 · function

```
FInlineTextImageStyle & FInlineTextImageStyle::SetBaseline(int16 InBaseline)
```

Границы Ctags · строки 1481–1481

```
1481 Записывает в Baseline значение InBaseline
1481 Возвращает *this
```

<a id="sym-1571398"></a>

## FSpinBoxStyle::FSpinBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1492 · prototype

```
GENERATED_USTRUCT_BODY () FSpinBoxStyle::FSpinBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571399"></a>

## FSpinBoxStyle::FSpinBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1493 · prototype

```
FSpinBoxStyle::FSpinBoxStyle(const FSpinBoxStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567573)

<a id="sym-1571400"></a>

## FSpinBoxStyle::~FSpinBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1494 · prototype

```
FSpinBoxStyle::~FSpinBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567574)

<a id="sym-1571401"></a>

## FSpinBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1496 · prototype

```
void FSpinBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567575)

<a id="sym-1571402"></a>

## FSpinBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1499 · function

```
const FName FSpinBoxStyle::GetTypeName() const
```

AST · строки 1499–1499

```
1499 Возвращает TypeName
```

<a id="sym-1571403"></a>

## FSpinBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1501 · prototype

```
const FSpinBoxStyle & FSpinBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567576)

<a id="sym-1571404"></a>

## FSpinBoxStyle::SetBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1506 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetBackgroundBrush(const FSlateBrush & InBackgroundBrush)
```

Границы Ctags · строки 1506–1506

```
1506 Записывает в BackgroundBrush значение InBackgroundBrush
1506 Возвращает *this
```

<a id="sym-1571405"></a>

## FSpinBoxStyle::SetActiveBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1510 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetActiveBackgroundBrush(const FSlateBrush & InBackgroundBrush)
```

Границы Ctags · строки 1510–1510

```
1510 Записывает в ActiveBackgroundBrush значение InBackgroundBrush
1510 Возвращает *this
```

<a id="sym-1571406"></a>

## FSpinBoxStyle::SetHoveredBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1515 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetHoveredBackgroundBrush(const FSlateBrush & InHoveredBackgroundBrush)
```

Границы Ctags · строки 1515–1515

```
1515 Записывает в HoveredBackgroundBrush значение InHoveredBackgroundBrush
1515 Возвращает *this
```

<a id="sym-1571407"></a>

## FSpinBoxStyle::SetActiveFillBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1520 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetActiveFillBrush(const FSlateBrush & InActiveFillBrush)
```

Границы Ctags · строки 1520–1520

```
1520 Записывает в ActiveFillBrush значение InActiveFillBrush
1520 Возвращает *this
```

<a id="sym-1571408"></a>

## FSpinBoxStyle::SetHoveredFillBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1525 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetHoveredFillBrush(const FSlateBrush & InHoveredBrush)
```

Границы Ctags · строки 1525–1525

```
1525 Записывает в HoveredFillBrush значение InHoveredBrush
1525 Возвращает *this
```

<a id="sym-1571409"></a>

## FSpinBoxStyle::SetInactiveFillBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1530 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetInactiveFillBrush(const FSlateBrush & InInactiveFillBrush)
```

Границы Ctags · строки 1530–1530

```
1530 Записывает в InactiveFillBrush значение InInactiveFillBrush
1530 Возвращает *this
```

<a id="sym-1571410"></a>

## FSpinBoxStyle::SetArrowsImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1535 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetArrowsImage(const FSlateBrush & InArrowsImage)
```

Границы Ctags · строки 1535–1535

```
1535 Записывает в ArrowsImage значение InArrowsImage
1535 Возвращает *this
```

<a id="sym-1571411"></a>

## FSpinBoxStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1540 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetForegroundColor(const FSlateColor & InForegroundColor)
```

Границы Ctags · строки 1540–1540

```
1540 Записывает в ForegroundColor значение InForegroundColor
1540 Возвращает *this
```

<a id="sym-1571412"></a>

## FSpinBoxStyle::SetTextPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1545 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetTextPadding(const FMargin & InTextPadding)
```

Границы Ctags · строки 1545–1545

```
1545 Записывает в TextPadding значение InTextPadding
1545 Возвращает *this
```

<a id="sym-1571413"></a>

## FSpinBoxStyle::SetInsetPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1550 · function

```
FSpinBoxStyle & FSpinBoxStyle::SetInsetPadding(const FMargin & InInsetPadding)
```

Границы Ctags · строки 1550–1550

```
1550 Записывает в InsetPadding значение InInsetPadding
1550 Возвращает *this
```

<a id="sym-1571414"></a>

## FSpinBoxStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1556 · function

```
void FSpinBoxStyle::UnlinkColors()
```

AST · строки 1556–1566

```
1558 Вызывает BackgroundBrush.UnlinkColors()
1559 Вызывает HoveredBackgroundBrush.UnlinkColors()
1560 Вызывает ActiveBackgroundBrush.UnlinkColors()
1561 Вызывает ActiveFillBrush.UnlinkColors()
1562 Вызывает HoveredFillBrush.UnlinkColors()
1563 Вызывает InactiveFillBrush.UnlinkColors()
1564 Вызывает ArrowsImage.UnlinkColors()
1565 Вызывает ForegroundColor.Unlink()
```

<a id="sym-1571415"></a>

## FSplitterStyle::FSplitterStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1578 · prototype

```
GENERATED_USTRUCT_BODY () FSplitterStyle::FSplitterStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571416"></a>

## FSplitterStyle::~FSplitterStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1580 · prototype

```
FSplitterStyle::~FSplitterStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567578)

<a id="sym-1571417"></a>

## FSplitterStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1582 · prototype

```
void FSplitterStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567579)

<a id="sym-1571418"></a>

## FSplitterStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1585 · function

```
const FName FSplitterStyle::GetTypeName() const
```

AST · строки 1585–1585

```
1585 Возвращает TypeName
```

<a id="sym-1571419"></a>

## FSplitterStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1587 · prototype

```
const FSplitterStyle & FSplitterStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567580)

<a id="sym-1571420"></a>

## FSplitterStyle::SetHandleNormalBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1592 · function

```
FSplitterStyle & FSplitterStyle::SetHandleNormalBrush(const FSlateBrush & InHandleNormalBrush)
```

Границы Ctags · строки 1592–1592

```
1592 Записывает в HandleNormalBrush значение InHandleNormalBrush
1592 Возвращает *this
```

<a id="sym-1571421"></a>

## FSplitterStyle::SetHandleHighlightBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1597 · function

```
FSplitterStyle & FSplitterStyle::SetHandleHighlightBrush(const FSlateBrush & InHandleHighlightBrush)
```

Границы Ctags · строки 1597–1597

```
1597 Записывает в HandleHighlightBrush значение InHandleHighlightBrush
1597 Возвращает *this
```

<a id="sym-1571422"></a>

## FTableViewStyle::FTableViewStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1609 · prototype

```
GENERATED_USTRUCT_BODY () FTableViewStyle::FTableViewStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571423"></a>

## FTableViewStyle::~FTableViewStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1611 · prototype

```
FTableViewStyle::~FTableViewStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567582)

<a id="sym-1571424"></a>

## FTableViewStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1613 · prototype

```
void FTableViewStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567583)

<a id="sym-1571425"></a>

## FTableViewStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1616 · function

```
const FName FTableViewStyle::GetTypeName() const
```

AST · строки 1616–1616

```
1616 Возвращает TypeName
```

<a id="sym-1571426"></a>

## FTableViewStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1618 · prototype

```
const FTableViewStyle & FTableViewStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567584)

<a id="sym-1571427"></a>

## FTableViewStyle::SetBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1623 · function

```
FTableViewStyle & FTableViewStyle::SetBackgroundBrush(const FSlateBrush & InBackgroundBrush)
```

Границы Ctags · строки 1623–1623

```
1623 Записывает в BackgroundBrush значение InBackgroundBrush
1623 Возвращает *this
```

<a id="sym-1571428"></a>

## FTableViewStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1629 · function

```
void FTableViewStyle::UnlinkColors()
```

Передаёт управление BackgroundBrush.UnlinkColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1629–1632

```
1631 Вызывает BackgroundBrush.UnlinkColors()
```

<a id="sym-1571429"></a>

## FTableRowStyle::FTableRowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1644 · prototype

```
GENERATED_USTRUCT_BODY () FTableRowStyle::FTableRowStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571430"></a>

## FTableRowStyle::~FTableRowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1646 · prototype

```
FTableRowStyle::~FTableRowStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567586)

<a id="sym-1571431"></a>

## FTableRowStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1648 · prototype

```
void FTableRowStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567587)

<a id="sym-1571432"></a>

## FTableRowStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1651 · function

```
const FName FTableRowStyle::GetTypeName() const
```

AST · строки 1651–1651

```
1651 Возвращает TypeName
```

<a id="sym-1571433"></a>

## FTableRowStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1653 · prototype

```
const FTableRowStyle & FTableRowStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567588)

<a id="sym-1571434"></a>

## FTableRowStyle::SetSelectorFocusedBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1658 · function

```
FTableRowStyle & FTableRowStyle::SetSelectorFocusedBrush(const FSlateBrush & InSelectorFocusedBrush)
```

Границы Ctags · строки 1658–1658

```
1658 Записывает в SelectorFocusedBrush значение InSelectorFocusedBrush
1658 Возвращает *this
```

<a id="sym-1571435"></a>

## FTableRowStyle::SetActiveHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1663 · function

```
FTableRowStyle & FTableRowStyle::SetActiveHoveredBrush(const FSlateBrush & InActiveHoveredBrush)
```

Границы Ctags · строки 1663–1663

```
1663 Записывает в ActiveHoveredBrush значение InActiveHoveredBrush
1663 Возвращает *this
```

<a id="sym-1571436"></a>

## FTableRowStyle::SetActiveBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1668 · function

```
FTableRowStyle & FTableRowStyle::SetActiveBrush(const FSlateBrush & InActiveBrush)
```

Границы Ctags · строки 1668–1668

```
1668 Записывает в ActiveBrush значение InActiveBrush
1668 Возвращает *this
```

<a id="sym-1571437"></a>

## FTableRowStyle::SetInactiveHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1673 · function

```
FTableRowStyle & FTableRowStyle::SetInactiveHoveredBrush(const FSlateBrush & InInactiveHoveredBrush)
```

Границы Ctags · строки 1673–1673

```
1673 Записывает в InactiveHoveredBrush значение InInactiveHoveredBrush
1673 Возвращает *this
```

<a id="sym-1571438"></a>

## FTableRowStyle::SetInactiveBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1678 · function

```
FTableRowStyle & FTableRowStyle::SetInactiveBrush(const FSlateBrush & InInactiveBrush)
```

Границы Ctags · строки 1678–1678

```
1678 Записывает в InactiveBrush значение InInactiveBrush
1678 Возвращает *this
```

<a id="sym-1571439"></a>

## FTableRowStyle::SetUseParentRowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1683 · function

```
FTableRowStyle & FTableRowStyle::SetUseParentRowBrush(bool InUseParentRowBrush)
```

Границы Ctags · строки 1683–1683

```
1683 Записывает в bUseParentRowBrush значение InUseParentRowBrush
1683 Возвращает *this
```

<a id="sym-1571440"></a>

## FTableRowStyle::SetParentRowBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1688 · function

```
FTableRowStyle & FTableRowStyle::SetParentRowBackgroundBrush(const FSlateBrush & InParentRowBackgroundBrush)
```

Границы Ctags · строки 1688–1688

```
1688 Записывает в ParentRowBackgroundBrush значение InParentRowBackgroundBrush
1688 Возвращает *this
```

<a id="sym-1571441"></a>

## FTableRowStyle::SetParentRowBackgroundHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1693 · function

```
FTableRowStyle & FTableRowStyle::SetParentRowBackgroundHoveredBrush(const FSlateBrush & InParentRowBackgroundHoveredBrush)
```

Границы Ctags · строки 1693–1693

```
1693 Записывает в ParentRowBackgroundHoveredBrush значение InParentRowBackgroundHoveredBrush
1693 Возвращает *this
```

<a id="sym-1571442"></a>

## FTableRowStyle::SetEvenRowBackgroundHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1698 · function

```
FTableRowStyle & FTableRowStyle::SetEvenRowBackgroundHoveredBrush(const FSlateBrush & InEvenRowBackgroundHoveredBrush)
```

Границы Ctags · строки 1698–1698

```
1698 Записывает в EvenRowBackgroundHoveredBrush значение InEvenRowBackgroundHoveredBrush
1698 Возвращает *this
```

<a id="sym-1571443"></a>

## FTableRowStyle::SetEvenRowBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1703 · function

```
FTableRowStyle & FTableRowStyle::SetEvenRowBackgroundBrush(const FSlateBrush & InEvenRowBackgroundBrush)
```

Границы Ctags · строки 1703–1703

```
1703 Записывает в EvenRowBackgroundBrush значение InEvenRowBackgroundBrush
1703 Возвращает *this
```

<a id="sym-1571444"></a>

## FTableRowStyle::SetOddRowBackgroundHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1708 · function

```
FTableRowStyle & FTableRowStyle::SetOddRowBackgroundHoveredBrush(const FSlateBrush & InOddRowBackgroundHoveredBrush)
```

Границы Ctags · строки 1708–1708

```
1708 Записывает в OddRowBackgroundHoveredBrush значение InOddRowBackgroundHoveredBrush
1708 Возвращает *this
```

<a id="sym-1571445"></a>

## FTableRowStyle::SetOddRowBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1713 · function

```
FTableRowStyle & FTableRowStyle::SetOddRowBackgroundBrush(const FSlateBrush & InOddRowBackgroundBrush)
```

Границы Ctags · строки 1713–1713

```
1713 Записывает в OddRowBackgroundBrush значение InOddRowBackgroundBrush
1713 Возвращает *this
```

<a id="sym-1571446"></a>

## FTableRowStyle::SetTextColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1718 · function

```
FTableRowStyle & FTableRowStyle::SetTextColor(const FSlateColor & InTextColor)
```

Границы Ctags · строки 1718–1718

```
1718 Записывает в TextColor значение InTextColor
1718 Возвращает *this
```

<a id="sym-1571447"></a>

## FTableRowStyle::SetSelectedTextColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1723 · function

```
FTableRowStyle & FTableRowStyle::SetSelectedTextColor(const FSlateColor & InSelectedTextColor)
```

Границы Ctags · строки 1723–1723

```
1723 Записывает в SelectedTextColor значение InSelectedTextColor
1723 Возвращает *this
```

<a id="sym-1571448"></a>

## FTableRowStyle::SetDropIndicator_Above

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1728 · function

```
FTableRowStyle & FTableRowStyle::SetDropIndicator_Above(const FSlateBrush & InValue)
```

Границы Ctags · строки 1728–1728

```
1728 Записывает в DropIndicator_Above значение InValue
1728 Возвращает *this
```

<a id="sym-1571449"></a>

## FTableRowStyle::SetDropIndicator_Onto

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1733 · function

```
FTableRowStyle & FTableRowStyle::SetDropIndicator_Onto(const FSlateBrush & InValue)
```

Границы Ctags · строки 1733–1733

```
1733 Записывает в DropIndicator_Onto значение InValue
1733 Возвращает *this
```

<a id="sym-1571450"></a>

## FTableRowStyle::SetDropIndicator_Below

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1738 · function

```
FTableRowStyle & FTableRowStyle::SetDropIndicator_Below(const FSlateBrush & InValue)
```

Границы Ctags · строки 1738–1738

```
1738 Записывает в DropIndicator_Below значение InValue
1738 Возвращает *this
```

<a id="sym-1571451"></a>

## FTableRowStyle::SetActiveHighlightedBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1743 · function

```
FTableRowStyle & FTableRowStyle::SetActiveHighlightedBrush(const FSlateBrush & InActiveHighlightedBrush)
```

Границы Ctags · строки 1743–1743

```
1743 Записывает в ActiveHighlightedBrush значение InActiveHighlightedBrush
1743 Возвращает *this
```

<a id="sym-1571452"></a>

## FTableRowStyle::SetInactiveHighlightedBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1748 · function

```
FTableRowStyle & FTableRowStyle::SetInactiveHighlightedBrush(const FSlateBrush & InInactiveHighlightedBrush)
```

Границы Ctags · строки 1748–1748

```
1748 Записывает в InactiveHighlightedBrush значение InInactiveHighlightedBrush
1748 Возвращает *this
```

<a id="sym-1571453"></a>

## FTableRowStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1754 · function

```
void FTableRowStyle::UnlinkColors()
```

AST · строки 1754–1774

```
1756 Вызывает SelectorFocusedBrush.UnlinkColors()
1757 Вызывает ActiveHoveredBrush.UnlinkColors()
1758 Вызывает ActiveBrush.UnlinkColors()
1759 Вызывает InactiveHoveredBrush.UnlinkColors()
1760 Вызывает InactiveBrush.UnlinkColors()
1761 Вызывает ParentRowBackgroundBrush.UnlinkColors()
1762 Вызывает ParentRowBackgroundHoveredBrush.UnlinkColors()
1763 Вызывает EvenRowBackgroundHoveredBrush.UnlinkColors()
1764 Вызывает EvenRowBackgroundBrush.UnlinkColors()
1765 Вызывает OddRowBackgroundHoveredBrush.UnlinkColors()
1766 Вызывает OddRowBackgroundBrush.UnlinkColors()
1767 Вызывает TextColor.Unlink()
1768 Вызывает SelectedTextColor.Unlink()
1769 Вызывает DropIndicator_Above.UnlinkColors()
1770 Вызывает DropIndicator_Onto.UnlinkColors()
1771 Вызывает DropIndicator_Below.UnlinkColors()
1772 Вызывает ActiveHighlightedBrush.UnlinkColors()
1773 Вызывает InactiveHighlightedBrush.UnlinkColors()
```

<a id="sym-1571454"></a>

## FTableColumnHeaderStyle::FTableColumnHeaderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1786 · prototype

```
GENERATED_USTRUCT_BODY () FTableColumnHeaderStyle::FTableColumnHeaderStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571455"></a>

## FTableColumnHeaderStyle::~FTableColumnHeaderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1788 · prototype

```
FTableColumnHeaderStyle::~FTableColumnHeaderStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567590)

<a id="sym-1571456"></a>

## FTableColumnHeaderStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1790 · prototype

```
void FTableColumnHeaderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567591)

<a id="sym-1571457"></a>

## FTableColumnHeaderStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1793 · function

```
const FName FTableColumnHeaderStyle::GetTypeName() const
```

AST · строки 1793–1793

```
1793 Возвращает TypeName
```

<a id="sym-1571458"></a>

## FTableColumnHeaderStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1795 · prototype

```
const FTableColumnHeaderStyle & FTableColumnHeaderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567592)

<a id="sym-1571459"></a>

## FTableColumnHeaderStyle::SetSortPrimaryAscendingImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1800 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetSortPrimaryAscendingImage(const FSlateBrush & InSortPrimaryAscendingImage)
```

Границы Ctags · строки 1800–1800

```
1800 Записывает в SortPrimaryAscendingImage значение InSortPrimaryAscendingImage
1800 Возвращает *this
```

<a id="sym-1571460"></a>

## FTableColumnHeaderStyle::SetSortPrimaryDescendingImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1805 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetSortPrimaryDescendingImage(const FSlateBrush & InSortPrimaryDescendingImage)
```

Границы Ctags · строки 1805–1805

```
1805 Записывает в SortPrimaryDescendingImage значение InSortPrimaryDescendingImage
1805 Возвращает *this
```

<a id="sym-1571461"></a>

## FTableColumnHeaderStyle::SetSortSecondaryAscendingImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1810 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetSortSecondaryAscendingImage(const FSlateBrush & InSortSecondaryAscendingImage)
```

Границы Ctags · строки 1810–1810

```
1810 Записывает в SortSecondaryAscendingImage значение InSortSecondaryAscendingImage
1810 Возвращает *this
```

<a id="sym-1571462"></a>

## FTableColumnHeaderStyle::SetSortSecondaryDescendingImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1815 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetSortSecondaryDescendingImage(const FSlateBrush & InSortSecondaryDescendingImage)
```

Границы Ctags · строки 1815–1815

```
1815 Записывает в SortSecondaryDescendingImage значение InSortSecondaryDescendingImage
1815 Возвращает *this
```

<a id="sym-1571463"></a>

## FTableColumnHeaderStyle::SetNormalBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1820 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetNormalBrush(const FSlateBrush & InNormalBrush)
```

Границы Ctags · строки 1820–1820

```
1820 Записывает в NormalBrush значение InNormalBrush
1820 Возвращает *this
```

<a id="sym-1571464"></a>

## FTableColumnHeaderStyle::SetHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1825 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetHoveredBrush(const FSlateBrush & InHoveredBrush)
```

Границы Ctags · строки 1825–1825

```
1825 Записывает в HoveredBrush значение InHoveredBrush
1825 Возвращает *this
```

<a id="sym-1571465"></a>

## FTableColumnHeaderStyle::SetMenuDropdownImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1830 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetMenuDropdownImage(const FSlateBrush & InMenuDropdownImage)
```

Границы Ctags · строки 1830–1830

```
1830 Записывает в MenuDropdownImage значение InMenuDropdownImage
1830 Возвращает *this
```

<a id="sym-1571466"></a>

## FTableColumnHeaderStyle::SetMenuDropdownNormalBorderBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1835 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetMenuDropdownNormalBorderBrush(const FSlateBrush & InMenuDropdownNormalBorderBrush)
```

Границы Ctags · строки 1835–1835

```
1835 Записывает в MenuDropdownNormalBorderBrush значение InMenuDropdownNormalBorderBrush
1835 Возвращает *this
```

<a id="sym-1571467"></a>

## FTableColumnHeaderStyle::SetMenuDropdownHoveredBorderBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1840 · function

```
FTableColumnHeaderStyle & FTableColumnHeaderStyle::SetMenuDropdownHoveredBorderBrush(const FSlateBrush & InMenuDropdownHoveredBorderBrush)
```

Границы Ctags · строки 1840–1840

```
1840 Записывает в MenuDropdownHoveredBorderBrush значение InMenuDropdownHoveredBorderBrush
1840 Возвращает *this
```

<a id="sym-1571468"></a>

## FHeaderRowStyle::FHeaderRowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1852 · prototype

```
GENERATED_USTRUCT_BODY () FHeaderRowStyle::FHeaderRowStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571469"></a>

## FHeaderRowStyle::~FHeaderRowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1854 · prototype

```
FHeaderRowStyle::~FHeaderRowStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567594)

<a id="sym-1571470"></a>

## FHeaderRowStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1856 · prototype

```
void FHeaderRowStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567595)

<a id="sym-1571471"></a>

## FHeaderRowStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1859 · function

```
const FName FHeaderRowStyle::GetTypeName() const
```

AST · строки 1859–1859

```
1859 Возвращает TypeName
```

<a id="sym-1571472"></a>

## FHeaderRowStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1861 · prototype

```
const FHeaderRowStyle & FHeaderRowStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567596)

<a id="sym-1571473"></a>

## FHeaderRowStyle::SetColumnStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1866 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetColumnStyle(const FTableColumnHeaderStyle & InColumnStyle)
```

Границы Ctags · строки 1866–1866

```
1866 Записывает в ColumnStyle значение InColumnStyle
1866 Возвращает *this
```

<a id="sym-1571474"></a>

## FHeaderRowStyle::SetLastColumnStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1871 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetLastColumnStyle(const FTableColumnHeaderStyle & InLastColumnStyle)
```

Границы Ctags · строки 1871–1871

```
1871 Записывает в LastColumnStyle значение InLastColumnStyle
1871 Возвращает *this
```

<a id="sym-1571475"></a>

## FHeaderRowStyle::SetColumnSplitterStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1876 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetColumnSplitterStyle(const FSplitterStyle & InColumnSplitterStyle)
```

Границы Ctags · строки 1876–1876

```
1876 Записывает в ColumnSplitterStyle значение InColumnSplitterStyle
1876 Возвращает *this
```

<a id="sym-1571476"></a>

## FHeaderRowStyle::SetSplitterHandleSize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1881 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetSplitterHandleSize(const float InSplitterHandleSize)
```

Границы Ctags · строки 1881–1881

```
1881 Записывает в SplitterHandleSize значение InSplitterHandleSize
1881 Возвращает *this
```

<a id="sym-1571477"></a>

## FHeaderRowStyle::SetBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1886 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetBackgroundBrush(const FSlateBrush & InBackgroundBrush)
```

Границы Ctags · строки 1886–1886

```
1886 Записывает в BackgroundBrush значение InBackgroundBrush
1886 Возвращает *this
```

<a id="sym-1571478"></a>

## FHeaderRowStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1891 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetForegroundColor(const FSlateColor & InForegroundColor)
```

Границы Ctags · строки 1891–1891

```
1891 Записывает в ForegroundColor значение InForegroundColor
1891 Возвращает *this
```

<a id="sym-1571479"></a>

## FHeaderRowStyle::SetHorizontalSeparatorBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1896 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetHorizontalSeparatorBrush(const FSlateBrush & InHorizontalSeparatorBrush)
```

Границы Ctags · строки 1896–1896

```
1896 Записывает в HorizontalSeparatorBrush значение InHorizontalSeparatorBrush
1896 Возвращает *this
```

<a id="sym-1571480"></a>

## FHeaderRowStyle::SetHorizontalSeparatorThickness

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1900 · function

```
FHeaderRowStyle & FHeaderRowStyle::SetHorizontalSeparatorThickness(const float InHorizontalSeparatorThickness)
```

Границы Ctags · строки 1900–1900

```
1900 Записывает в HorizontalSeparatorThickness значение InHorizontalSeparatorThickness
1900 Возвращает *this
```

<a id="sym-1571481"></a>

## FDockTabStyle::FDockTabStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1914 · prototype

```
GENERATED_USTRUCT_BODY () FDockTabStyle::FDockTabStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571482"></a>

## FDockTabStyle::~FDockTabStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1916 · prototype

```
FDockTabStyle::~FDockTabStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567598)

<a id="sym-1571483"></a>

## FDockTabStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1918 · prototype

```
void FDockTabStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567599)

<a id="sym-1571484"></a>

## FDockTabStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1921 · function

```
const FName FDockTabStyle::GetTypeName() const
```

AST · строки 1921–1921

```
1921 Возвращает TypeName
```

<a id="sym-1571485"></a>

## FDockTabStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1923 · prototype

```
const FDockTabStyle & FDockTabStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567600)

<a id="sym-1571486"></a>

## FDockTabStyle::SetCloseButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1928 · function

```
FDockTabStyle & FDockTabStyle::SetCloseButtonStyle(const FButtonStyle & InCloseButtonStyle)
```

Границы Ctags · строки 1928–1928

```
1928 Записывает в CloseButtonStyle значение InCloseButtonStyle
1928 Возвращает *this
```

<a id="sym-1571487"></a>

## FDockTabStyle::SetNormalBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1933 · function

```
FDockTabStyle & FDockTabStyle::SetNormalBrush(const FSlateBrush & InNormalBrush)
```

Границы Ctags · строки 1933–1933

```
1933 Записывает в NormalBrush значение InNormalBrush
1933 Возвращает *this
```

<a id="sym-1571488"></a>

## FDockTabStyle::SetColorOverlayTabBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1938 · function

```
FDockTabStyle & FDockTabStyle::SetColorOverlayTabBrush(const FSlateBrush & InColorOverlayBrush)
```

Границы Ctags · строки 1938–1938

```
1938 Записывает в ColorOverlayTabBrush значение InColorOverlayBrush
1938 Возвращает *this
```

<a id="sym-1571489"></a>

## FDockTabStyle::SetColorOverlayIconBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1943 · function

```
FDockTabStyle & FDockTabStyle::SetColorOverlayIconBrush(const FSlateBrush & InColorOverlayBrush)
```

Границы Ctags · строки 1943–1943

```
1943 Записывает в ColorOverlayIconBrush значение InColorOverlayBrush
1943 Возвращает *this
```

<a id="sym-1571490"></a>

## FDockTabStyle::SetForegroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1948 · function

```
FDockTabStyle & FDockTabStyle::SetForegroundBrush(const FSlateBrush & InForegroundBrush)
```

Границы Ctags · строки 1948–1948

```
1948 Записывает в ForegroundBrush значение InForegroundBrush
1948 Возвращает *this
```

<a id="sym-1571491"></a>

## FDockTabStyle::SetHoveredBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1953 · function

```
FDockTabStyle & FDockTabStyle::SetHoveredBrush(const FSlateBrush & InHoveredBrush)
```

Границы Ctags · строки 1953–1953

```
1953 Записывает в HoveredBrush значение InHoveredBrush
1953 Возвращает *this
```

<a id="sym-1571492"></a>

## FDockTabStyle::SetContentAreaBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1958 · function

```
FDockTabStyle & FDockTabStyle::SetContentAreaBrush(const FSlateBrush & InContentAreaBrush)
```

Границы Ctags · строки 1958–1958

```
1958 Записывает в ContentAreaBrush значение InContentAreaBrush
1958 Возвращает *this
```

<a id="sym-1571493"></a>

## FDockTabStyle::SetTabWellBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1963 · function

```
FDockTabStyle & FDockTabStyle::SetTabWellBrush(const FSlateBrush & InTabWellBrush)
```

Границы Ctags · строки 1963–1963

```
1963 Записывает в TabWellBrush значение InTabWellBrush
1963 Возвращает *this
```

<a id="sym-1571494"></a>

## FDockTabStyle::SetTabTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1968 · function

```
FDockTabStyle & FDockTabStyle::SetTabTextStyle(const FTextBlockStyle & InTabTextStyle)
```

Границы Ctags · строки 1968–1968

```
1968 Записывает в TabTextStyle значение InTabTextStyle
1968 Возвращает *this
```

<a id="sym-1571495"></a>

## FDockTabStyle::SetTabPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1973 · function

```
FDockTabStyle & FDockTabStyle::SetTabPadding(const FMargin & InTabPadding)
```

Границы Ctags · строки 1973–1973

```
1973 Записывает в TabPadding значение InTabPadding
1973 Возвращает *this
```

<a id="sym-1571496"></a>

## FDockTabStyle::SetIconSize

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1978 · function

```
FDockTabStyle & FDockTabStyle::SetIconSize(const UE::Slate::FDeprecateVector2DParameter & InIconSize)
```

Границы Ctags · строки 1978–1978

```
1978 Записывает в IconSize значение InIconSize
1978 Возвращает *this
```

<a id="sym-1571497"></a>

## FDockTabStyle::SetOverlapWidth

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1983 · function

```
FDockTabStyle & FDockTabStyle::SetOverlapWidth(const float InOverlapWidth)
```

Границы Ctags · строки 1983–1983

```
1983 Записывает в OverlapWidth значение InOverlapWidth
1983 Возвращает *this
```

<a id="sym-1571498"></a>

## FDockTabStyle::SetFlashColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1988 · function

```
FDockTabStyle & FDockTabStyle::SetFlashColor(const FSlateColor & InFlashColor)
```

Границы Ctags · строки 1988–1988

```
1988 Записывает в FlashColor значение InFlashColor
1988 Возвращает *this
```

<a id="sym-1571499"></a>

## FDockTabStyle::SetNormalForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1993 · function

```
FDockTabStyle & FDockTabStyle::SetNormalForegroundColor(const FSlateColor & InNormalForegroundColor)
```

Границы Ctags · строки 1993–1993

```
1993 Записывает в NormalForegroundColor значение InNormalForegroundColor
1993 Возвращает *this
```

<a id="sym-1571500"></a>

## FDockTabStyle::SetHoveredForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 1998 · function

```
FDockTabStyle & FDockTabStyle::SetHoveredForegroundColor(const FSlateColor & InHoveredForegroundColor)
```

Границы Ctags · строки 1998–1998

```
1998 Записывает в HoveredForegroundColor значение InHoveredForegroundColor
1998 Возвращает *this
```

<a id="sym-1571501"></a>

## FDockTabStyle::SetActiveForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2003 · function

```
FDockTabStyle & FDockTabStyle::SetActiveForegroundColor(const FSlateColor & InActiveForegroundColor)
```

Границы Ctags · строки 2003–2003

```
2003 Записывает в ActiveForegroundColor значение InActiveForegroundColor
2003 Возвращает *this
```

<a id="sym-1571502"></a>

## FDockTabStyle::SetForegroundForegroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2008 · function

```
FDockTabStyle & FDockTabStyle::SetForegroundForegroundColor(const FSlateColor & InForegroundForegroundColor)
```

Границы Ctags · строки 2008–2008

```
2008 Записывает в ForegroundForegroundColor значение InForegroundForegroundColor
2008 Возвращает *this
```

<a id="sym-1571503"></a>

## FDockTabStyle::SetIconBorderPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2013 · function

```
FDockTabStyle & FDockTabStyle::SetIconBorderPadding(const float InIconBorderPadding)
```

Границы Ctags · строки 2013–2013

```
2013 Записывает в IconBorderPadding значение InIconBorderPadding
2013 Возвращает *this
```

<a id="sym-1571504"></a>

## FScrollBoxStyle::FScrollBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2026 · prototype

```
GENERATED_USTRUCT_BODY () FScrollBoxStyle::FScrollBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571505"></a>

## FScrollBoxStyle::~FScrollBoxStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2028 · prototype

```
FScrollBoxStyle::~FScrollBoxStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567602)

<a id="sym-1571506"></a>

## FScrollBoxStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2030 · prototype

```
void FScrollBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567603)

<a id="sym-1571507"></a>

## FScrollBoxStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2033 · function

```
const FName FScrollBoxStyle::GetTypeName() const
```

AST · строки 2033–2033

```
2033 Возвращает TypeName
```

<a id="sym-1571508"></a>

## FScrollBoxStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2035 · prototype

```
const FScrollBoxStyle & FScrollBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567604)

<a id="sym-1571509"></a>

## FScrollBoxStyle::SetBarThickness

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2039 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetBarThickness(float InBarThickness)
```

Границы Ctags · строки 2039–2039

```
2039 Записывает в BarThickness значение InBarThickness
2039 Возвращает *this
```

<a id="sym-1571510"></a>

## FScrollBoxStyle::SetTopShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2044 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetTopShadowBrush(const FSlateBrush & InTopShadowBrush)
```

Границы Ctags · строки 2044–2044

```
2044 Записывает в TopShadowBrush значение InTopShadowBrush
2044 Возвращает *this
```

<a id="sym-1571511"></a>

## FScrollBoxStyle::SetBottomShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2049 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetBottomShadowBrush(const FSlateBrush & InBottomShadowBrush)
```

Границы Ctags · строки 2049–2049

```
2049 Записывает в BottomShadowBrush значение InBottomShadowBrush
2049 Возвращает *this
```

<a id="sym-1571512"></a>

## FScrollBoxStyle::SetLeftShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2054 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetLeftShadowBrush(const FSlateBrush & InLeftShadowBrush)
```

Границы Ctags · строки 2054–2058

```
2056 Записывает в LeftShadowBrush значение InLeftShadowBrush
2057 Возвращает *this
```

<a id="sym-1571513"></a>

## FScrollBoxStyle::SetRightShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2063 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetRightShadowBrush(const FSlateBrush & InRightShadowBrush)
```

Границы Ctags · строки 2063–2067

```
2065 Записывает в RightShadowBrush значение InRightShadowBrush
2066 Возвращает *this
```

<a id="sym-1571514"></a>

## FScrollBoxStyle::SetHorizontalScrolledContentPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2072 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetHorizontalScrolledContentPadding(const FMargin & InPadding)
```

Границы Ctags · строки 2072–2076

```
2074 Записывает в HorizontalScrolledContentPadding значение InPadding
2075 Возвращает *this
```

<a id="sym-1571515"></a>

## FScrollBoxStyle::SetVerticalScrolledContentPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2081 · function

```
FScrollBoxStyle & FScrollBoxStyle::SetVerticalScrolledContentPadding(const FMargin & InPadding)
```

Границы Ctags · строки 2081–2085

```
2083 Записывает в VerticalScrolledContentPadding значение InPadding
2084 Возвращает *this
```

<a id="sym-1571516"></a>

## FScrollBoxStyle::UnlinkColors

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2091 · function

```
void FScrollBoxStyle::UnlinkColors()
```

AST · строки 2091–2097

```
2093 Вызывает TopShadowBrush.UnlinkColors()
2094 Вызывает BottomShadowBrush.UnlinkColors()
2095 Вызывает LeftShadowBrush.UnlinkColors()
2096 Вызывает RightShadowBrush.UnlinkColors()
```

<a id="sym-1571517"></a>

## FScrollBorderStyle::FScrollBorderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2109 · prototype

```
GENERATED_USTRUCT_BODY () FScrollBorderStyle::FScrollBorderStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571518"></a>

## FScrollBorderStyle::~FScrollBorderStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2111 · prototype

```
FScrollBorderStyle::~FScrollBorderStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567606)

<a id="sym-1571519"></a>

## FScrollBorderStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2113 · prototype

```
void FScrollBorderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567607)

<a id="sym-1571520"></a>

## FScrollBorderStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2116 · function

```
const FName FScrollBorderStyle::GetTypeName() const
```

AST · строки 2116–2116

```
2116 Возвращает TypeName
```

<a id="sym-1571521"></a>

## FScrollBorderStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2118 · prototype

```
const FScrollBorderStyle & FScrollBorderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567608)

<a id="sym-1571522"></a>

## FScrollBorderStyle::SetTopShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2123 · function

```
FScrollBorderStyle & FScrollBorderStyle::SetTopShadowBrush(const FSlateBrush & InTopShadowBrush)
```

Границы Ctags · строки 2123–2123

```
2123 Записывает в TopShadowBrush значение InTopShadowBrush
2123 Возвращает *this
```

<a id="sym-1571523"></a>

## FScrollBorderStyle::SetBottomShadowBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2128 · function

```
FScrollBorderStyle & FScrollBorderStyle::SetBottomShadowBrush(const FSlateBrush & InBottomShadowBrush)
```

Границы Ctags · строки 2128–2128

```
2128 Записывает в BottomShadowBrush значение InBottomShadowBrush
2128 Возвращает *this
```

<a id="sym-1571524"></a>

## FWindowStyle::FWindowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2140 · prototype

```
GENERATED_USTRUCT_BODY () FWindowStyle::FWindowStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571525"></a>

## FWindowStyle::FWindowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2141 · prototype

```
FWindowStyle::FWindowStyle(const FWindowStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567610)

<a id="sym-1571526"></a>

## FWindowStyle::~FWindowStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2142 · prototype

```
FWindowStyle::~FWindowStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567611)

<a id="sym-1571527"></a>

## FWindowStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2144 · prototype

```
void FWindowStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567612)

<a id="sym-1571528"></a>

## FWindowStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2147 · function

```
const FName FWindowStyle::GetTypeName() const
```

AST · строки 2147–2147

```
2147 Возвращает TypeName
```

<a id="sym-1571529"></a>

## FWindowStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2149 · prototype

```
const FWindowStyle & FWindowStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567613)

<a id="sym-1571530"></a>

## FWindowStyle::GetBorderless

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2151 · prototype

```
const FWindowStyle & FWindowStyle::GetBorderless()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567614)

<a id="sym-1571531"></a>

## FWindowStyle::SetMinimizeButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2156 · function

```
FWindowStyle & FWindowStyle::SetMinimizeButtonStyle(const FButtonStyle & InMinimizeButtonStyle)
```

Границы Ctags · строки 2156–2156

```
2156 Записывает в MinimizeButtonStyle значение InMinimizeButtonStyle
2156 Возвращает *this
```

<a id="sym-1571532"></a>

## FWindowStyle::SetMaximizeButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2161 · function

```
FWindowStyle & FWindowStyle::SetMaximizeButtonStyle(const FButtonStyle & InMaximizeButtonStyle)
```

Границы Ctags · строки 2161–2161

```
2161 Записывает в MaximizeButtonStyle значение InMaximizeButtonStyle
2161 Возвращает *this
```

<a id="sym-1571533"></a>

## FWindowStyle::SetRestoreButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2166 · function

```
FWindowStyle & FWindowStyle::SetRestoreButtonStyle(const FButtonStyle & InRestoreButtonStyle)
```

Границы Ctags · строки 2166–2166

```
2166 Записывает в RestoreButtonStyle значение InRestoreButtonStyle
2166 Возвращает *this
```

<a id="sym-1571534"></a>

## FWindowStyle::SetEnterFullscreenButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2171 · function

```
FWindowStyle & FWindowStyle::SetEnterFullscreenButtonStyle(const FButtonStyle & InEnterFullscreenButtonStyle)
```

Границы Ctags · строки 2171–2171

```
2171 Записывает в EnterFullscreenButtonStyle значение InEnterFullscreenButtonStyle
2171 Возвращает *this
```

<a id="sym-1571535"></a>

## FWindowStyle::SetExitFullscreenButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2176 · function

```
FWindowStyle & FWindowStyle::SetExitFullscreenButtonStyle(const FButtonStyle & InExitFullscreenButtonStyle)
```

Границы Ctags · строки 2176–2176

```
2176 Записывает в ExitFullscreenButtonStyle значение InExitFullscreenButtonStyle
2176 Возвращает *this
```

<a id="sym-1571536"></a>

## FWindowStyle::SetCloseButtonStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2181 · function

```
FWindowStyle & FWindowStyle::SetCloseButtonStyle(const FButtonStyle & InCloseButtonStyle)
```

Границы Ctags · строки 2181–2181

```
2181 Записывает в CloseButtonStyle значение InCloseButtonStyle
2181 Возвращает *this
```

<a id="sym-1571537"></a>

## FWindowStyle::SetTitleTextStyle

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2186 · function

```
FWindowStyle & FWindowStyle::SetTitleTextStyle(const FTextBlockStyle & InTitleTextStyle)
```

Границы Ctags · строки 2186–2186

```
2186 Записывает в TitleTextStyle значение InTitleTextStyle
2186 Возвращает *this
```

<a id="sym-1571538"></a>

## FWindowStyle::SetActiveTitleBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2191 · function

```
FWindowStyle & FWindowStyle::SetActiveTitleBrush(const FSlateBrush & InActiveTitleBrush)
```

Границы Ctags · строки 2191–2191

```
2191 Записывает в ActiveTitleBrush значение InActiveTitleBrush
2191 Возвращает *this
```

<a id="sym-1571539"></a>

## FWindowStyle::SetInactiveTitleBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2196 · function

```
FWindowStyle & FWindowStyle::SetInactiveTitleBrush(const FSlateBrush & InInactiveTitleBrush)
```

Границы Ctags · строки 2196–2196

```
2196 Записывает в InactiveTitleBrush значение InInactiveTitleBrush
2196 Возвращает *this
```

<a id="sym-1571540"></a>

## FWindowStyle::SetFlashTitleBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2201 · function

```
FWindowStyle & FWindowStyle::SetFlashTitleBrush(const FSlateBrush & InFlashTitleBrush)
```

Границы Ctags · строки 2201–2201

```
2201 Записывает в FlashTitleBrush значение InFlashTitleBrush
2201 Возвращает *this
```

<a id="sym-1571541"></a>

## FWindowStyle::SetBackgroundColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2206 · function

```
FWindowStyle & FWindowStyle::SetBackgroundColor(const FSlateColor & InBackgroundColor)
```

Границы Ctags · строки 2206–2206

```
2206 Записывает в BackgroundColor значение InBackgroundColor
2206 Возвращает *this
```

<a id="sym-1571542"></a>

## FWindowStyle::SetOutlineBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2211 · function

```
FWindowStyle & FWindowStyle::SetOutlineBrush(const FSlateBrush & InOutlineBrush)
```

Границы Ctags · строки 2211–2211

```
2211 Записывает в OutlineBrush значение InOutlineBrush
2211 Возвращает *this
```

<a id="sym-1571543"></a>

## FWindowStyle::SetOutlineColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2216 · function

```
FWindowStyle & FWindowStyle::SetOutlineColor(const FSlateColor & InOutlineColor)
```

Границы Ctags · строки 2216–2216

```
2216 Записывает в OutlineColor значение InOutlineColor
2216 Возвращает *this
```

<a id="sym-1571544"></a>

## FWindowStyle::SetBorderBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2221 · function

```
FWindowStyle & FWindowStyle::SetBorderBrush(const FSlateBrush & InBorderBrush)
```

Границы Ctags · строки 2221–2221

```
2221 Записывает в BorderBrush значение InBorderBrush
2221 Возвращает *this
```

<a id="sym-1571545"></a>

## FWindowStyle::SetBorderColor

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2226 · function

```
FWindowStyle & FWindowStyle::SetBorderColor(const FSlateColor & InBorderColor)
```

Границы Ctags · строки 2226–2226

```
2226 Записывает в BorderColor значение InBorderColor
2226 Возвращает *this
```

<a id="sym-1571546"></a>

## FWindowStyle::SetBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2231 · function

```
FWindowStyle & FWindowStyle::SetBackgroundBrush(const FSlateBrush & InBackgroundBrush)
```

Границы Ctags · строки 2231–2231

```
2231 Записывает в BackgroundBrush значение InBackgroundBrush
2231 Возвращает *this
```

<a id="sym-1571547"></a>

## FWindowStyle::SetChildBackgroundBrush

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2236 · function

```
FWindowStyle & FWindowStyle::SetChildBackgroundBrush(const FSlateBrush & InChildBackgroundBrush)
```

Границы Ctags · строки 2236–2236

```
2236 Записывает в ChildBackgroundBrush значение InChildBackgroundBrush
2236 Возвращает *this
```

<a id="sym-1571548"></a>

## FWindowStyle::SetCornerRadius

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2241 · function

```
FWindowStyle & FWindowStyle::SetCornerRadius(int32 InCornerRadius)
```

Границы Ctags · строки 2241–2241

```
2241 Записывает в WindowCornerRadius значение InCornerRadius
2241 Возвращает *this
```

<a id="sym-1571549"></a>

## FWindowStyle::SetBorderPadding

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2246 · function

```
FWindowStyle & FWindowStyle::SetBorderPadding(FMargin InBorderPadding)
```

Границы Ctags · строки 2246–2246

```
2246 Записывает в BorderPadding значение InBorderPadding
2246 Возвращает *this
```

<a id="sym-1571550"></a>

## FInvalidatableBrushAttribute::FInvalidatableBrushAttribute

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2254 · function

```
FInvalidatableBrushAttribute::FInvalidatableBrushAttribute()
```

AST · строки 2254–2254

```
2254 Пустое тело функции.
```

<a id="sym-1571551"></a>

## FInvalidatableBrushAttribute::FInvalidatableBrushAttribute

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2255 · function

```
FInvalidatableBrushAttribute::FInvalidatableBrushAttribute(const TAttribute<const FSlateBrush * > & InImage)
```

AST · строки 2255–2262

```
2256 Инициализирует — : Image(InImage)
2257 Пустое тело функции.
```

<a id="sym-1571552"></a>

## FInvalidatableBrushAttribute::IsBound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2264 · function

```
bool FInvalidatableBrushAttribute::IsBound() const
```

Возвращает результат Image.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2264–2264

```
2264 Возвращает Image.IsBound()
```

<a id="sym-1571553"></a>

## FInvalidatableBrushAttribute::Get

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2266 · function

```
const FSlateBrush * FInvalidatableBrushAttribute::Get() const
```

Возвращает результат Image.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2266–2266

```
2266 Возвращает Image.Get()
```

<a id="sym-1571554"></a>

## FInvalidatableBrushAttribute::GetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2267 · function

```
TAttribute<const FSlateBrush * > FInvalidatableBrushAttribute::GetImage() const
```

AST · строки 2267–2267

```
2267 Возвращает Image
```

<a id="sym-1571555"></a>

## FInvalidatableBrushAttribute::SetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2268 · prototype

```
void FInvalidatableBrushAttribute::SetImage(SWidget & ThisWidget,const TAttribute<const FSlateBrush * > & InImage)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567616)

<a id="sym-1571556"></a>

## FDeprecatedInvalidatableBrushAttribute::FDeprecatedInvalidatableBrushAttribute

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2282 · function

```
FDeprecatedInvalidatableBrushAttribute::FDeprecatedInvalidatableBrushAttribute()
```

AST · строки 2282–2282

```
2282 Пустое тело функции.
```

<a id="sym-1571557"></a>

## FDeprecatedInvalidatableBrushAttribute::FDeprecatedInvalidatableBrushAttribute

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2283 · function

```
FDeprecatedInvalidatableBrushAttribute::FDeprecatedInvalidatableBrushAttribute(const TAttribute<const FSlateBrush * > & InImage)
```

AST · строки 2283–2283

```
2283 Пустое тело функции.
```

<a id="sym-1571558"></a>

## FDeprecatedInvalidatableBrushAttribute::IsBound

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2285 · function

```
bool FDeprecatedInvalidatableBrushAttribute::IsBound() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2285–2285

```
2285 Возвращает false
```

<a id="sym-1571559"></a>

## FDeprecatedInvalidatableBrushAttribute::Get

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2286 · function

```
const FSlateBrush * FDeprecatedInvalidatableBrushAttribute::Get() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2286–2286

```
2286 Возвращает nullptr
```

<a id="sym-1571560"></a>

## FDeprecatedInvalidatableBrushAttribute::GetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2287 · function

```
TAttribute<const FSlateBrush * > FDeprecatedInvalidatableBrushAttribute::GetImage() const
```

AST · строки 2287–2287

```
2287 Возвращает {}
```

<a id="sym-1571561"></a>

## FDeprecatedInvalidatableBrushAttribute::SetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2288 · function

```
void FDeprecatedInvalidatableBrushAttribute::SetImage(SWidget & ThisWidget,const TAttribute<const FSlateBrush * > & InImage)
```

AST · строки 2288–2288

```
2288 Пустое тело функции.
```

<a id="sym-1571562"></a>

## FSlateBrushCached::FSlateBrushCached

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2298 · function

```
FSlateBrushCached::FSlateBrushCached()
```

AST · строки 2298–2298

```
2298 Инициализирует — : Image(nullptr), ImageCache(FSlateBrush())
2298 Пустое тело функции.
```

<a id="sym-1571563"></a>

## FSlateBrushCached::FSlateBrushCached

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2299 · function

```
FSlateBrushCached::FSlateBrushCached(const FSlateBrush * InImage)
```

AST · строки 2299–2302

```
2300 Инициализирует — : Image(InImage), ImageCache(InImage ? *InImage : FSlateBrush())
2301 Пустое тело функции.
```

<a id="sym-1571564"></a>

## FSlateBrushCached::GetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2304 · function

```
const FSlateBrush * FSlateBrushCached::GetImage() const
```

AST · строки 2304–2307

```
2306 Возвращает Image
```

<a id="sym-1571565"></a>

## FSlateBrushCached::SetImage

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2308 · function

```
void FSlateBrushCached::SetImage(const FSlateBrush * InImage)
```

AST · строки 2308–2312

```
2310 Записывает в Image значение InImage
2311 Записывает в ImageCache значение InImage ? *InImage : FSlateBrush()
```

<a id="sym-1571566"></a>

## FSlateBrushCached::operator ==

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2314 · function

```
bool FSlateBrushCached::operator ==(const FSlateBrushCached & Rhs) const
```

Результат определяет оператор == для левого операнда Image и правого операнда Rhs.Image.

AST · строки 2314–2317

```
2316 Возвращает Image == Rhs.Image
```

<a id="sym-1571567"></a>

## FSlateBrushCached::operator ==

Source/Runtime/SlateCore/Public/Styling/SlateTypes.h, строка 2318 · function

```
bool FSlateBrushCached::operator ==(const FSlateBrush * Rhs) const
```

AST · строки 2318–2326

```
2320 Если (Image == Rhs)
2322   Объявляет — const FSlateBrush NewImageToCache = Image ? *Image : FSlateBrush();
2323   Возвращает ImageCache == NewImageToCache
2325 Возвращает false
```

<a id="sym-1571568"></a>

## FSlateWidgetStyle::GENERATED_USTRUCT_BODY

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyle.h, строка 17 · prototype

```
FSlateWidgetStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1571569"></a>

## FSlateWidgetStyle::~FSlateWidgetStyle

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyle.h, строка 25 · prototype

```
FSlateWidgetStyle::~FSlateWidgetStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567351)

Комментарий исходника

```
Virtual Destructor.
```

<a id="sym-1571570"></a>

## FSlateWidgetStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyle.h, строка 36 · function

```
void FSlateWidgetStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1571571"></a>

## FSlateWidgetStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyle.h, строка 45 · function

```
const FName FSlateWidgetStyle::GetTypeName() const
```

Возвращает результат FName с аргументами  NAME_None . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FName( NAME_None )
```

<a id="sym-1571572"></a>

## USlateWidgetStyleAsset::GetStyle

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleAsset.h, строка 27 · function

```
const WidgetStyleType * USlateWidgetStyleAsset::GetStyle() const
```

AST · строки 27–30

```
29 Возвращает static_cast< const WidgetStyleType* >( GetStyle( WidgetStyleType::TypeName ) )
```

<a id="sym-1571573"></a>

## USlateWidgetStyleAsset::GetStyleChecked

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleAsset.h, строка 33 · function

```
const WidgetStyleType * USlateWidgetStyleAsset::GetStyleChecked() const
```

AST · строки 33–36

```
35 Возвращает static_cast< const WidgetStyleType* >( GetStyleChecked( WidgetStyleType::TypeName ) )
```

<a id="sym-1571574"></a>

## USlateWidgetStyleAsset::GetStyle

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleAsset.h, строка 38 · function

```
const FSlateWidgetStyle * USlateWidgetStyleAsset::GetStyle(const FName DesiredTypeName) const
```

AST · строки 38–53

```
40 Если ( CustomStyle == nullptr )
42   Возвращает nullptr
45 Объявляет — const FSlateWidgetStyle* Style = CustomStyle->GetStyle();
47 Если ( (Style == nullptr) || (Style->GetTypeName() != DesiredTypeName) )
49   Возвращает nullptr
52 Возвращает Style
```

<a id="sym-1571575"></a>

## USlateWidgetStyleAsset::GetStyleChecked

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleAsset.h, строка 55 · function

```
const FSlateWidgetStyle * USlateWidgetStyleAsset::GetStyleChecked(const FName DesiredTypeName) const
```

AST · строки 55–78

```
57 Если ( CustomStyle == nullptr )
59   Вызывает UE_LOGF( LogSlateStyle, Error, "USlateWidgetStyleAsset::GetStyle : No custom style set for '%ls'.", *GetPathName() )
60   Возвращает nullptr
63 Объявляет — const FSlateWidgetStyle* Style = CustomStyle->GetStyle();
65 Если ( Style == nullptr )
67   Вызывает UE_LOGF( LogSlateStyle, Error, "USlateWidgetStyleAsset::GetStyle : No style found in custom style set for '%ls'.", *GetPathName() )
68   Возвращает nullptr
71 Если ( Style->GetTypeName() != DesiredTypeName )
73   Вызывает UE_LOGF( LogSlateStyle, Error, "USlateWidgetStyleAsset::GetStyle : The custom style is not of the desired type. Desired: '%ls', Actual: '%ls'", *DesiredTypeName.ToString(), *Style->GetTypeName().ToString() )
74   Возвращает nullptr
77 Возвращает Style
```

<a id="sym-1571576"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleContainerBase.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateStyle,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1571577"></a>

## USlateWidgetStyleContainerBase::GetStyle

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleContainerBase.h, строка 26 · prototype

```
const struct FSlateWidgetStyle * const USlateWidgetStyleContainerBase::GetStyle() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567618)

<a id="sym-1571578"></a>

## ISlateWidgetStyleContainerInterface::GetStyle

Source/Runtime/SlateCore/Public/Styling/SlateWidgetStyleContainerInterface.h, строка 26 · prototype

```
const struct FSlateWidgetStyle * const ISlateWidgetStyleContainerInterface::GetStyle() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571579"></a>

## FStarshipCoreStyle::Create

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 18 · prototype

```
TSharedRef<class ISlateStyle> FStarshipCoreStyle::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571580"></a>

## FStarshipCoreStyle::Get

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 33 · function

```
const ISlateStyle & FStarshipCoreStyle::Get()
```

Возвращает результат FAppStyle::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–36

```
35 Возвращает FAppStyle::Get()
```

<a id="sym-1571581"></a>

## FStarshipCoreStyle::GetCoreStyle

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 39 · function

```
const ISlateStyle & FStarshipCoreStyle::GetCoreStyle()
```

Границы Ctags · строки 39–42

```
41 Возвращает *(Instance.Get())
```

<a id="sym-1571582"></a>

## FStarshipCoreStyle::GetDefaultFont

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 45 · prototype

```
TSharedRef<const FCompositeFont> FStarshipCoreStyle::GetDefaultFont()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567623)

Комментарий исходника

```
Get the default font for Slate
```

<a id="sym-1571583"></a>

## FStarshipCoreStyle::GetDefaultFontStyle

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 48 · prototype

```
FSlateFontInfo FStarshipCoreStyle::GetDefaultFontStyle(const FName InTypefaceFontName,const float InSize,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567624)

Комментарий исходника

```
Get a font style using the default for for Slate
```

<a id="sym-1571584"></a>

## FStarshipCoreStyle::ResetToDefault

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 50 · prototype

```
void FStarshipCoreStyle::ResetToDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567625)

<a id="sym-1571585"></a>

## FStarshipCoreStyle::SetSelectorColor

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 53 · prototype

```
void FStarshipCoreStyle::SetSelectorColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567626)

Комментарий исходника

```
Used to override the default selection colors
```

<a id="sym-1571586"></a>

## FStarshipCoreStyle::SetSelectionColor

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 54 · prototype

```
void FStarshipCoreStyle::SetSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567627)

<a id="sym-1571587"></a>

## FStarshipCoreStyle::SetInactiveSelectionColor

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 55 · prototype

```
void FStarshipCoreStyle::SetInactiveSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567628)

<a id="sym-1571588"></a>

## FStarshipCoreStyle::SetPressedSelectionColor

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 56 · prototype

```
void FStarshipCoreStyle::SetPressedSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567629)

<a id="sym-1571589"></a>

## FStarshipCoreStyle::SetFocusBrush

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 57 · prototype

```
void FStarshipCoreStyle::SetFocusBrush(FSlateBrush * NewBrush)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567630)

<a id="sym-1571590"></a>

## FStarshipCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 60 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FStarshipCoreStyle::GetDynamicImageBrush(FName BrushTemplate,FName TextureName,const ANSICHAR * Specifier=nullptr)
```

Комментарий исходника

```
todo: jdale - These are only here because of UTouchInterface::Activate and the fact that GetDynamicImageBrush is non-const
```

<a id="sym-1571591"></a>

## FStarshipCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 61 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FStarshipCoreStyle::GetDynamicImageBrush(FName BrushTemplate,const ANSICHAR * Specifier,class UTexture2D * TextureResource,FName TextureName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567633)

<a id="sym-1571592"></a>

## FStarshipCoreStyle::GetDynamicImageBrush

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 62 · prototype

```
const TSharedPtr<FSlateDynamicImageBrush> FStarshipCoreStyle::GetDynamicImageBrush(FName BrushTemplate,class UTexture2D * TextureResource,FName TextureName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567634)

<a id="sym-1571593"></a>

## FStarshipCoreStyle::IsInitialized

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 67 · function

```
bool FStarshipCoreStyle::IsInitialized()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Instance.IsValid()
```

<a id="sym-1571594"></a>

## FStarshipCoreStyle::SetStyle

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 71 · prototype

```
void FStarshipCoreStyle::SetStyle(const TSharedRef<class ISlateStyle> & NewStyle)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567635)

<a id="sym-1571595"></a>

## FStarshipCoreStyle::SetupColors

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 73 · prototype

```
void FStarshipCoreStyle::SetupColors(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567636)

<a id="sym-1571596"></a>

## FStarshipCoreStyle::SetupTextStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 74 · prototype

```
void FStarshipCoreStyle::SetupTextStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567637)

<a id="sym-1571597"></a>

## FStarshipCoreStyle::SetupButtonStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 75 · prototype

```
void FStarshipCoreStyle::SetupButtonStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567638)

<a id="sym-1571598"></a>

## FStarshipCoreStyle::SetupComboButtonStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 76 · prototype

```
void FStarshipCoreStyle::SetupComboButtonStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567639)

<a id="sym-1571599"></a>

## FStarshipCoreStyle::SetupCheckboxStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 77 · prototype

```
void FStarshipCoreStyle::SetupCheckboxStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567640)

<a id="sym-1571600"></a>

## FStarshipCoreStyle::SetupDockingStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 78 · prototype

```
void FStarshipCoreStyle::SetupDockingStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567641)

<a id="sym-1571601"></a>

## FStarshipCoreStyle::SetupColorPickerStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 79 · prototype

```
void FStarshipCoreStyle::SetupColorPickerStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567642)

<a id="sym-1571602"></a>

## FStarshipCoreStyle::SetupTableViewStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 80 · prototype

```
void FStarshipCoreStyle::SetupTableViewStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567643)

<a id="sym-1571603"></a>

## FStarshipCoreStyle::SetupMultiboxStyles

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 81 · prototype

```
void FStarshipCoreStyle::SetupMultiboxStyles(TSharedRef<FStyle> & Style)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567644)

<a id="sym-1571604"></a>

## FStyleFonts::Get

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 94 · function

```
const FStyleFonts & FStyleFonts::Get()
```

Границы Ctags · строки 94–101

```
96 Если (Instance == nullptr)
98   Записывает в Instance значение MakeUnique<FStyleFonts>(FStyleFonts())
100 Возвращает *(Instance.Get())
```

<a id="sym-1571605"></a>

## FStyleFonts::FStyleFonts

Source/Runtime/SlateCore/Public/Styling/StarshipCoreStyle.h, строка 117 · prototype

```
FStyleFonts::FStyleFonts()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567620)

<a id="sym-1571606"></a>

## FStyleTheme::operator ==

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 133 · function

```
bool FStyleTheme::operator ==(const FStyleTheme & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 133–136

```
135 Возвращает Id == Other.Id
```

<a id="sym-1571607"></a>

## FStyleTheme::operator ==

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 138 · function

```
bool FStyleTheme::operator ==(const FGuid & OtherId) const
```

Результат определяет оператор == для левого операнда Id и правого операнда OtherId.

AST · строки 138–141

```
140 Возвращает Id == OtherId
```

<a id="sym-1571608"></a>

## USlateThemeManager::Get

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 149 · function

```
USlateThemeManager & USlateThemeManager::Get()
```

Границы Ctags · строки 149–152

```
151 Возвращает *GetMutableDefault<USlateThemeManager>()
```

<a id="sym-1571609"></a>

## USlateThemeManager::GetColor

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 154 · function

```
const FLinearColor & USlateThemeManager::GetColor(EStyleColor Color) const
```

Границы Ctags · строки 154–157

```
156 Возвращает ActiveColors.StyleColors[static_cast<int32>(Color)]
```

<a id="sym-1571610"></a>

## USlateThemeManager::GetCurrentThemeID

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 159 · function

```
const FGuid & USlateThemeManager::GetCurrentThemeID() const
```

Границы Ctags · строки 159–162

```
161 Возвращает CurrentThemeId
```

<a id="sym-1571611"></a>

## USlateThemeManager::USlateThemeManager

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 164 · prototype

```
USlateThemeManager::USlateThemeManager()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567645)

<a id="sym-1571612"></a>

## USlateThemeManager::InitalizeDefaults

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 170 · function

```
void USlateThemeManager::InitalizeDefaults()
```

Передаёт управление InitializeDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает InitializeDefaults()
```

<a id="sym-1571613"></a>

## USlateThemeManager::InitializeDefaults

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 178 · prototype

```
void USlateThemeManager::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567646)

Комментарий исходника

```
Initializes default colors
```

<a id="sym-1571614"></a>

## USlateThemeManager::SetDefaultColor

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 183 · function

```
void USlateThemeManager::SetDefaultColor(EStyleColor InColorId,FLinearColor InColor)
```

AST · строки 183–190

```
185 Ветка препроцессора — #if ALLOW_THEMES
186   Записывает в DefaultColors[static_cast<int32>(InColorId)] значение InColor
187   Ветка препроцессора — #else
188     Записывает в ActiveColors.StyleColors[static_cast<int32>(InColorId)] значение InColor
```

<a id="sym-1571615"></a>

## USlateThemeManager::SetColorDisplayName

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 195 · function

```
void USlateThemeManager::SetColorDisplayName(EStyleColor InColorId,FText DisplayName)
```

AST · строки 195–198

```
197 Записывает в ActiveColors.DisplayNames[static_cast<int32>(InColorId)] значение DisplayName
```

<a id="sym-1571616"></a>

## USlateThemeManager::GetColorDisplayName

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 201 · function

```
FText USlateThemeManager::GetColorDisplayName(EStyleColor InColorId) const
```

AST · строки 201–204

```
203 Возвращает ActiveColors.DisplayNames[static_cast<int32>(InColorId)]
```

<a id="sym-1571617"></a>

## USlateThemeManager::LoadThemes

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 209 · prototype

```
void USlateThemeManager::LoadThemes()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567647)

Комментарий исходника

```
Load all known themes from engine, project, and user directories
```

<a id="sym-1571618"></a>

## USlateThemeManager::SaveCurrentThemeAs

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 216 · prototype

```
void USlateThemeManager::SaveCurrentThemeAs(const FString & Filename)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567648)

Комментарий исходника

```
Saves the current theme

@param The filename to save the current theme as
```

<a id="sym-1571619"></a>

## USlateThemeManager::ExportCurrentThemeTo

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 226 · prototype

```
bool USlateThemeManager::ExportCurrentThemeTo(const FString & Filename)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567649)

Комментарий исходника

```
Exports the current theme to the given filename.

The given filename will be replaced if it already exists.

@param The Filename to export the theme to
@return true if the theme was successfully exported
```

<a id="sym-1571620"></a>

## USlateThemeManager::ApplyTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 231 · prototype

```
void USlateThemeManager::ApplyTheme(FGuid ThemeId)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567650)

Комментарий исходника

```
Applies a theme as the active theme
```

<a id="sym-1571621"></a>

## USlateThemeManager::ApplyDefaultTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 236 · prototype

```
void USlateThemeManager::ApplyDefaultTheme()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567651)

Комментарий исходника

```
Applies the default dark theme as the active theme
```

<a id="sym-1571622"></a>

## USlateThemeManager::IsEngineTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 241 · prototype

```
bool USlateThemeManager::IsEngineTheme() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567652)

Комментарий исходника

```
Returns true if the active theme is an engine-specific theme
```

<a id="sym-1571623"></a>

## USlateThemeManager::IsProjectTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 246 · prototype

```
bool USlateThemeManager::IsProjectTheme() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567653)

Комментарий исходника

```
Returns true if the active theme is a project-specific theme
```

<a id="sym-1571624"></a>

## USlateThemeManager::RemoveTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 252 · prototype

```
void USlateThemeManager::RemoveTheme(FGuid ThemeId)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567654)

Комментарий исходника

```
Removes a theme. 
Note: The active theme cannot be removed and there must always be an active theme.  Apply a new theme first before removing the current theme.
```

<a id="sym-1571625"></a>

## USlateThemeManager::DuplicateActiveTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 259 · prototype

```
FGuid USlateThemeManager::DuplicateActiveTheme()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567656)

Комментарий исходника

```
Duplicates the active theme

@return the id of the new theme
```

<a id="sym-1571626"></a>

## USlateThemeManager::SetCurrentThemeDisplayName

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 264 · prototype

```
void USlateThemeManager::SetCurrentThemeDisplayName(FText NewDisplayName)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567657)

Комментарий исходника

```
Sets the display name for the current theme
```

<a id="sym-1571627"></a>

## USlateThemeManager::GetCurrentTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 269 · function

```
const FStyleTheme & USlateThemeManager::GetCurrentTheme() const
```

Границы Ctags · строки 269–269

```
269 Возвращает *Themes.FindByKey(CurrentThemeId)
```

<a id="sym-1571628"></a>

## USlateThemeManager::GetThemes

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 274 · function

```
const TArray<FStyleTheme> & USlateThemeManager::GetThemes() const
```

Границы Ctags · строки 274–274

```
274 Возвращает Themes
```

<a id="sym-1571629"></a>

## USlateThemeManager::ResetActiveColorToDefault

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 279 · prototype

```
void USlateThemeManager::ResetActiveColorToDefault(EStyleColor Color)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567658)

Комментарий исходника

```
Resets an active color to the default color for the current theme
```

<a id="sym-1571630"></a>

## USlateThemeManager::ResetColorsToDefault

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 284 · prototype

```
void USlateThemeManager::ResetColorsToDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567659)

Комментарий исходника

```
Resets the colors to the default color for the current theme
```

<a id="sym-1571631"></a>

## USlateThemeManager::ValidateActiveTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 289 · prototype

```
void USlateThemeManager::ValidateActiveTheme()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567660)

Комментарий исходника

```
Validate that there is an active loaded theme
```

<a id="sym-1571632"></a>

## USlateThemeManager::GetEngineThemeDir

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 294 · prototype

```
FString USlateThemeManager::GetEngineThemeDir() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567661)

Комментарий исходника

```
@return the engine theme dir.  Engine themes are project agnostic
```

<a id="sym-1571633"></a>

## USlateThemeManager::GetProjectThemeDir

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 299 · prototype

```
FString USlateThemeManager::GetProjectThemeDir() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567662)

Комментарий исходника

```
@return the project theme dir. Project themes can override engine themes
```

<a id="sym-1571634"></a>

## USlateThemeManager::GetUserThemeDir

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 304 · prototype

```
FString USlateThemeManager::GetUserThemeDir() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567663)

Комментарий исходника

```
@return the user theme dir. Themes in this dir are per-user and override engine and project themes
```

<a id="sym-1571635"></a>

## USlateThemeManager::DoesThemeExist

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 309 · prototype

```
bool USlateThemeManager::DoesThemeExist(const FGuid & ThemeID) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567669)

Комментарий исходника

```
@return true if the ThemeID already exists in the theme dropdown.
```

<a id="sym-1571636"></a>

## USlateThemeManager::DECLARE_EVENT_OneParam

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 311 · prototype

```
USlateThemeManager::DECLARE_EVENT_OneParam(USlateThemeManager,FThemeChangedEvent,FGuid)
```

Явное объявление · строки 311–311

```
Объявляет событие. Аргументы объявления — (USlateThemeManager,FThemeChangedEvent,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1571637"></a>

## USlateThemeManager::OnThemeChanged

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 317 · function

```
FThemeChangedEvent & USlateThemeManager::OnThemeChanged()
```

Границы Ctags · строки 317–317

```
317 Возвращает ThemeChangedEvent
```

<a id="sym-1571638"></a>

## USlateThemeManager::GetMutableCurrentTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 321 · function

```
FStyleTheme & USlateThemeManager::GetMutableCurrentTheme()
```

Границы Ctags · строки 321–321

```
321 Возвращает *Themes.FindByKey(CurrentThemeId)
```

<a id="sym-1571639"></a>

## USlateThemeManager::LoadThemesFromDirectory

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 322 · prototype

```
void USlateThemeManager::LoadThemesFromDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567664)

<a id="sym-1571640"></a>

## USlateThemeManager::ReadTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 323 · prototype

```
bool USlateThemeManager::ReadTheme(const FString & ThemeData,FStyleTheme & OutTheme)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567665)

<a id="sym-1571641"></a>

## USlateThemeManager::WriteCurrentTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 324 · prototype

```
bool USlateThemeManager::WriteCurrentTheme(FString & OutString)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567666)

<a id="sym-1571642"></a>

## USlateThemeManager::EnsureValidCurrentTheme

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 325 · prototype

```
void USlateThemeManager::EnsureValidCurrentTheme()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567667)

<a id="sym-1571643"></a>

## USlateThemeManager::LoadThemeColors

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 326 · prototype

```
void USlateThemeManager::LoadThemeColors(FStyleTheme & Theme)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567668)

<a id="sym-1571644"></a>

## USlateThemeManager::GetDefaultColor

Source/Runtime/SlateCore/Public/Styling/StyleColors.h, строка 338 · function

```
FLinearColor USlateThemeManager::GetDefaultColor(EStyleColor InColorId)
```

AST · строки 338–345

```
340 Ветка препроцессора — #if ALLOW_THEMES
341   Возвращает DefaultColors[static_cast<int32>(InColorId)]
342   Ветка препроцессора — #else
343     Возвращает ActiveColors.StyleColors[static_cast<int32>(InColorId)]
```

<a id="sym-1571645"></a>

## FStyleDefaults::GetFloat

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 19 · function

```
float FStyleDefaults::GetFloat()
```

AST · строки 19–22

```
21 Возвращает DefaultFloat
```

<a id="sym-1571646"></a>

## FStyleDefaults::GetVector2D

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 28 · function

```
const UE::Slate::FDeprecateVector2DResult FStyleDefaults::GetVector2D()
```

AST · строки 28–31

```
30 Возвращает DefaultFVector2D
```

<a id="sym-1571647"></a>

## FStyleDefaults::GetColor

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 37 · function

```
const FLinearColor & FStyleDefaults::GetColor()
```

Границы Ctags · строки 37–40

```
39 Возвращает DefaultColor
```

<a id="sym-1571648"></a>

## FStyleDefaults::GetSlateColor

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 46 · function

```
const FSlateColor & FStyleDefaults::GetSlateColor()
```

Границы Ctags · строки 46–49

```
48 Возвращает DefaultSlateColor
```

<a id="sym-1571649"></a>

## FStyleDefaults::GetMargin

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 55 · function

```
const FMargin & FStyleDefaults::GetMargin()
```

Границы Ctags · строки 55–58

```
57 Возвращает DefaultMargin
```

<a id="sym-1571650"></a>

## FStyleDefaults::GetNoBrush

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 63 · prototype

```
const FSlateBrush * FStyleDefaults::GetNoBrush()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567670)

Комментарий исходника

```
@return - Returns no brush.
```

<a id="sym-1571651"></a>

## FStyleDefaults::GetFontInfo

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 69 · prototype

```
const FSlateFontInfo FStyleDefaults::GetFontInfo(uint16 Size=10)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567671)

Комментарий исходника

```
Get default font.
@return - The default font.
```

<a id="sym-1571652"></a>

## FStyleDefaults::GetSound

Source/Runtime/SlateCore/Public/Styling/StyleDefaults.h, строка 75 · function

```
const FSlateSound & FStyleDefaults::GetSound()
```

Границы Ctags · строки 75–78

```
77 Возвращает DefaultSound
```

<a id="sym-1571653"></a>

## FWrapButtonStyle::FWrapButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 16 · prototype

```
FWrapButtonStyle::FWrapButtonStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567672)

<a id="sym-1571654"></a>

## FWrapButtonStyle::FWrapButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 17 · prototype

```
FWrapButtonStyle::FWrapButtonStyle(const FWrapButtonStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567673)

<a id="sym-1571655"></a>

## FWrapButtonStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 19 · prototype

```
void FWrapButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567674)

<a id="sym-1571656"></a>

## FWrapButtonStyle::SetWrapButtonPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 24 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetWrapButtonPadding(const FMargin & InWrapButtonPadding)
```

Границы Ctags · строки 24–24

```
24 Записывает в Padding значение InWrapButtonPadding
24 Возвращает *this
```

<a id="sym-1571657"></a>

## FWrapButtonStyle::SetWrapButtonIndex

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 29 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetWrapButtonIndex(int32 InWrapButtonIndex)
```

Границы Ctags · строки 29–29

```
29 Записывает в WrapButtonIndex значение InWrapButtonIndex
29 Возвращает *this
```

<a id="sym-1571658"></a>

## FWrapButtonStyle::SetExpandBrush

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 34 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetExpandBrush(const FSlateBrush & InExpandBrush)
```

Границы Ctags · строки 34–34

```
34 Записывает в ExpandBrush значение InExpandBrush
34 Возвращает *this
```

<a id="sym-1571659"></a>

## FWrapButtonStyle::SetHasDownArrow

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 39 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetHasDownArrow(bool bInHasDownArrow)
```

Границы Ctags · строки 39–39

```
39 Записывает в bHasDownArrow значение bInHasDownArrow
39 Возвращает *this
```

<a id="sym-1571660"></a>

## FWrapButtonStyle::SetComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 44 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetComboButtonStyle(const FComboButtonStyle & InComboButtonStyle)
```

Границы Ctags · строки 44–44

```
44 Записывает в ComboButtonStyle значение InComboButtonStyle
44 Возвращает *this
```

<a id="sym-1571661"></a>

## FWrapButtonStyle::SetIncludeSeparator

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 49 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetIncludeSeparator(bool bInIncludeSeparator)
```

Границы Ctags · строки 49–49

```
49 Записывает в bIncludeSeparator значение bInIncludeSeparator
49 Возвращает *this
```

<a id="sym-1571662"></a>

## FWrapButtonStyle::SetSeparatorBrush

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 54 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetSeparatorBrush(const FSlateBrush & InSeparatorBrush)
```

Границы Ctags · строки 54–54

```
54 Записывает в SeparatorBrush значение InSeparatorBrush
54 Возвращает *this
```

<a id="sym-1571663"></a>

## FWrapButtonStyle::SetSeparatorThickness

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 59 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetSeparatorThickness(float InSeparatorThickness)
```

Границы Ctags · строки 59–59

```
59 Записывает в SeparatorThickness значение InSeparatorThickness
59 Возвращает *this
```

<a id="sym-1571664"></a>

## FWrapButtonStyle::SetSeparatorPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 64 · function

```
FWrapButtonStyle & FWrapButtonStyle::SetSeparatorPadding(const FMargin & InSeparatorPadding)
```

Границы Ctags · строки 64–64

```
64 Записывает в SeparatorPadding значение InSeparatorPadding
64 Возвращает *this
```

<a id="sym-1571665"></a>

## FToolBarStyle::FToolBarStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 75 · prototype

```
FToolBarStyle::FToolBarStyle()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567675)

<a id="sym-1571666"></a>

## FToolBarStyle::FToolBarStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 76 · prototype

```
FToolBarStyle::FToolBarStyle(const FToolBarStyle &)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567676)

<a id="sym-1571667"></a>

## FToolBarStyle::GetResources

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 79 · prototype

```
void FToolBarStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567679)

<a id="sym-1571668"></a>

## FToolBarStyle::GetTypeName

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 82 · function

```
const FName FToolBarStyle::GetTypeName() const
```

AST · строки 82–82

```
82 Возвращает TypeName
```

<a id="sym-1571669"></a>

## FToolBarStyle::GetDefault

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 84 · prototype

```
const FToolBarStyle & FToolBarStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567678)

<a id="sym-1571670"></a>

## FToolBarStyle::SetBackground

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 89 · function

```
FToolBarStyle & FToolBarStyle::SetBackground(const FSlateBrush & InBackground)
```

Границы Ctags · строки 89–89

```
89 Записывает в BackgroundBrush значение InBackground
89 Возвращает *this
```

<a id="sym-1571671"></a>

## FToolBarStyle::SetExpandBrush

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 95 · function

```
FToolBarStyle & FToolBarStyle::SetExpandBrush(const FSlateBrush & InExpandBrush)
```

Границы Ctags · строки 95–98

```
97 Записывает в ExpandBrush_DEPRECATED значение InExpandBrush
97 Возвращает *this
```

<a id="sym-1571672"></a>

## FToolBarStyle::SetSeparatorBrush

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 102 · function

```
FToolBarStyle & FToolBarStyle::SetSeparatorBrush(const FSlateBrush & InSeparatorBrush)
```

Границы Ctags · строки 102–102

```
102 Записывает в SeparatorBrush значение InSeparatorBrush
102 Возвращает *this
```

<a id="sym-1571673"></a>

## FToolBarStyle::SetLabelStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 106 · function

```
FToolBarStyle & FToolBarStyle::SetLabelStyle(const FTextBlockStyle & InLabelStyle)
```

Границы Ctags · строки 106–106

```
106 Записывает в LabelStyle значение InLabelStyle
106 Возвращает *this
```

<a id="sym-1571674"></a>

## FToolBarStyle::SetEditableTextStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 110 · function

```
FToolBarStyle & FToolBarStyle::SetEditableTextStyle(const FEditableTextBoxStyle & InEditableTextStyle)
```

Границы Ctags · строки 110–110

```
110 Записывает в EditableTextStyle значение InEditableTextStyle
110 Возвращает *this
```

<a id="sym-1571675"></a>

## FToolBarStyle::SetToggleButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 114 · function

```
FToolBarStyle & FToolBarStyle::SetToggleButtonStyle(const FCheckBoxStyle & InToggleButton)
```

Границы Ctags · строки 114–114

```
114 Записывает в ToggleButton значение InToggleButton
114 Возвращает *this
```

<a id="sym-1571676"></a>

## FToolBarStyle::SetComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 118 · function

```
FToolBarStyle & FToolBarStyle::SetComboButtonStyle(const FComboButtonStyle & InComboButtonStyle)
```

Границы Ctags · строки 118–118

```
118 Записывает в ComboButtonStyle значение InComboButtonStyle
118 Возвращает *this
```

<a id="sym-1571677"></a>

## FToolBarStyle::SetSettingsButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 122 · function

```
FToolBarStyle & FToolBarStyle::SetSettingsButtonStyle(const FButtonStyle & InSettingsButton)
```

Границы Ctags · строки 122–122

```
122 Записывает в SettingsButtonStyle значение InSettingsButton
122 Возвращает *this
```

<a id="sym-1571678"></a>

## FToolBarStyle::SetSettingsComboButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 126 · function

```
FToolBarStyle & FToolBarStyle::SetSettingsComboButtonStyle(const FComboButtonStyle & InSettingsComboButton)
```

Границы Ctags · строки 126–126

```
126 Записывает в SettingsComboButton значение InSettingsComboButton
126 Возвращает *this
```

<a id="sym-1571679"></a>

## FToolBarStyle::SetSettingsToggleButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 130 · function

```
FToolBarStyle & FToolBarStyle::SetSettingsToggleButtonStyle(const FCheckBoxStyle & InSettingsToggleButton)
```

Границы Ctags · строки 130–130

```
130 Записывает в SettingsToggleButton значение InSettingsToggleButton
130 Возвращает *this
```

<a id="sym-1571680"></a>

## FToolBarStyle::SetButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 134 · function

```
FToolBarStyle & FToolBarStyle::SetButtonStyle(const FButtonStyle & InButtonStyle)
```

Границы Ctags · строки 134–134

```
134 Записывает в ButtonStyle значение InButtonStyle
134 Возвращает *this
```

<a id="sym-1571681"></a>

## FToolBarStyle::SetLabelPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 138 · function

```
FToolBarStyle & FToolBarStyle::SetLabelPadding(const FMargin & InLabelPadding)
```

Границы Ctags · строки 138–138

```
138 Записывает в LabelPadding значение InLabelPadding
138 Возвращает *this
```

<a id="sym-1571682"></a>

## FToolBarStyle::SetUniformBlockWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 142 · function

```
FToolBarStyle & FToolBarStyle::SetUniformBlockWidth(const float InUniformBlockWidth)
```

Границы Ctags · строки 142–142

```
142 Записывает в UniformBlockWidth значение InUniformBlockWidth
142 Возвращает *this
```

<a id="sym-1571683"></a>

## FToolBarStyle::SetUniformBlockHeight

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 146 · function

```
FToolBarStyle & FToolBarStyle::SetUniformBlockHeight(const float InUniformBlockHeight)
```

Границы Ctags · строки 146–146

```
146 Записывает в UniformBlockHeight значение InUniformBlockHeight
146 Возвращает *this
```

<a id="sym-1571684"></a>

## FToolBarStyle::SetNumColumns

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 150 · function

```
FToolBarStyle & FToolBarStyle::SetNumColumns(const int32 InNumColumns)
```

Границы Ctags · строки 150–150

```
150 Записывает в NumColumns значение InNumColumns
150 Возвращает *this
```

<a id="sym-1571685"></a>

## FToolBarStyle::SetIconPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 154 · function

```
FToolBarStyle & FToolBarStyle::SetIconPadding(const FMargin & InIconPadding)
```

Границы Ctags · строки 154–154

```
154 Записывает в IconPadding значение InIconPadding
154 Возвращает *this
```

<a id="sym-1571686"></a>

## FToolBarStyle::SetSeparatorPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 158 · function

```
FToolBarStyle & FToolBarStyle::SetSeparatorPadding(const FMargin & InSeparatorPadding)
```

Границы Ctags · строки 158–158

```
158 Записывает в SeparatorPadding значение InSeparatorPadding
158 Возвращает *this
```

<a id="sym-1571687"></a>

## FToolBarStyle::SetSeparatorThickness

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 162 · function

```
FToolBarStyle & FToolBarStyle::SetSeparatorThickness(float InSeparatorThickness)
```

Границы Ctags · строки 162–162

```
162 Записывает в SeparatorThickness значение InSeparatorThickness
162 Возвращает *this
```

<a id="sym-1571688"></a>

## FToolBarStyle::SetComboButtonPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 166 · function

```
FToolBarStyle & FToolBarStyle::SetComboButtonPadding(const FMargin & InComboButtonPadding)
```

Границы Ctags · строки 166–166

```
166 Записывает в ComboButtonPadding значение InComboButtonPadding
166 Возвращает *this
```

<a id="sym-1571689"></a>

## FToolBarStyle::SetButtonPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 170 · function

```
FToolBarStyle & FToolBarStyle::SetButtonPadding(const FMargin & InButtonPadding)
```

Границы Ctags · строки 170–170

```
170 Записывает в ButtonPadding значение InButtonPadding
170 Возвращает *this
```

<a id="sym-1571690"></a>

## FToolBarStyle::SetCheckBoxPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 174 · function

```
FToolBarStyle & FToolBarStyle::SetCheckBoxPadding(const FMargin & InCheckBoxPadding)
```

Границы Ctags · строки 174–174

```
174 Записывает в CheckBoxPadding значение InCheckBoxPadding
174 Возвращает *this
```

<a id="sym-1571691"></a>

## FToolBarStyle::SetBlockPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 178 · function

```
FToolBarStyle & FToolBarStyle::SetBlockPadding(const FMargin & InBlockPadding)
```

Границы Ctags · строки 178–178

```
178 Записывает в BlockPadding значение InBlockPadding
178 Возвращает *this
```

<a id="sym-1571692"></a>

## FToolBarStyle::SetIndentedBlockPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 182 · function

```
FToolBarStyle & FToolBarStyle::SetIndentedBlockPadding(const FMargin & InIndentedBlockPadding)
```

Границы Ctags · строки 182–182

```
182 Записывает в IndentedBlockPadding значение InIndentedBlockPadding
182 Возвращает *this
```

<a id="sym-1571693"></a>

## FToolBarStyle::SetBlockHovered

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 187 · function

```
FToolBarStyle & FToolBarStyle::SetBlockHovered(const FSlateBrush & InBlockHovered)
```

Границы Ctags · строки 187–187

```
187 Записывает в BlockHovered значение InBlockHovered
187 Возвращает *this
```

<a id="sym-1571694"></a>

## FToolBarStyle::SetBackgroundPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 191 · function

```
FToolBarStyle & FToolBarStyle::SetBackgroundPadding(const FMargin & InMargin)
```

Границы Ctags · строки 191–191

```
191 Записывает в BackgroundPadding значение InMargin
191 Возвращает *this
```

<a id="sym-1571695"></a>

## FToolBarStyle::SetWrapButtonStyle

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 195 · function

```
FToolBarStyle & FToolBarStyle::SetWrapButtonStyle(const FWrapButtonStyle & InButtonStyle)
```

Границы Ctags · строки 195–195

```
195 Записывает в WrapButtonStyle значение InButtonStyle
195 Возвращает *this
```

<a id="sym-1571696"></a>

## FToolBarStyle::SetWrapButtonPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 200 · function

```
FToolBarStyle & FToolBarStyle::SetWrapButtonPadding(const FMargin & InWrapButtonPadding)
```

Границы Ctags · строки 200–205

```
202 Записывает в WrapButtonPadding_DEPRECATED значение InWrapButtonPadding
203 Вызывает WrapButtonStyle.SetWrapButtonPadding(InWrapButtonPadding)
204 Возвращает *this
```

<a id="sym-1571697"></a>

## FToolBarStyle::SetWrapButtonIndex

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 210 · function

```
FToolBarStyle & FToolBarStyle::SetWrapButtonIndex(int32 InWrapButtonIndex)
```

Границы Ctags · строки 210–215

```
212 Записывает в WrapButtonIndex_DEPRECATED значение InWrapButtonIndex
213 Вызывает WrapButtonStyle.SetWrapButtonIndex(InWrapButtonIndex)
214 Возвращает *this
```

<a id="sym-1571698"></a>

## FToolBarStyle::SetAllowWrapButton

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 220 · function

```
FToolBarStyle & FToolBarStyle::SetAllowWrapButton(bool bInAllowWrapButton)
```

Границы Ctags · строки 220–220

```
220 Записывает в bAllowWrapButton значение bInAllowWrapButton
220 Возвращает *this
```

<a id="sym-1571699"></a>

## FToolBarStyle::SetAllowWrappingDefault

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 225 · function

```
FToolBarStyle & FToolBarStyle::SetAllowWrappingDefault(bool bInAllowWrapping)
```

Границы Ctags · строки 225–225

```
225 Записывает в bAllowWrappingDefault значение bInAllowWrapping
225 Возвращает *this
```

<a id="sym-1571700"></a>

## FToolBarStyle::SetIconSize

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 229 · function

```
FToolBarStyle & FToolBarStyle::SetIconSize(const UE::Slate::FDeprecateVector2DParameter & InIconSize)
```

Границы Ctags · строки 229–229

```
229 Записывает в IconSize значение InIconSize
229 Возвращает *this
```

<a id="sym-1571701"></a>

## FToolBarStyle::SetShowLabels

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 233 · function

```
FToolBarStyle & FToolBarStyle::SetShowLabels(bool bInShowLabels)
```

Границы Ctags · строки 233–233

```
233 Записывает в bShowLabels значение bInShowLabels
233 Возвращает *this
```

<a id="sym-1571702"></a>

## FToolBarStyle::SetButtonContentMaxWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 237 · function

```
FToolBarStyle & FToolBarStyle::SetButtonContentMaxWidth(float InButtonContentMaxWidth)
```

Границы Ctags · строки 237–237

```
237 Записывает в ButtonContentMaxWidth значение InButtonContentMaxWidth
237 Возвращает *this
```

<a id="sym-1571703"></a>

## FToolBarStyle::SetButtonTextMinWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 241 · function

```
FToolBarStyle & FToolBarStyle::SetButtonTextMinWidth(float InButtonTextMinWidth)
```

Границы Ctags · строки 241–241

```
241 Записывает в ButtonTextMinWidth значение InButtonTextMinWidth
241 Возвращает *this
```

<a id="sym-1571704"></a>

## FToolBarStyle::SetButtonTextMaxWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 245 · function

```
FToolBarStyle & FToolBarStyle::SetButtonTextMaxWidth(float InButtonTextMaxWidth)
```

Границы Ctags · строки 245–245

```
245 Записывает в ButtonTextMaxWidth значение InButtonTextMaxWidth
245 Возвращает *this
```

<a id="sym-1571705"></a>

## FToolBarStyle::SetButtonContentFillWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 249 · function

```
FToolBarStyle & FToolBarStyle::SetButtonContentFillWidth(float InButtonContentFillWidth)
```

Границы Ctags · строки 249–249

```
249 Записывает в ButtonContentFillWidth значение InButtonContentFillWidth
249 Возвращает *this
```

<a id="sym-1571706"></a>

## FToolBarStyle::SetComboLabelMinWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 254 · function

```
FToolBarStyle & FToolBarStyle::SetComboLabelMinWidth(float InComboContentMinWidth)
```

Границы Ctags · строки 254–254

```
254 Записывает в ComboContentMinWidth значение InComboContentMinWidth
254 Возвращает *this
```

<a id="sym-1571707"></a>

## FToolBarStyle::SetComboLabelMaxWidth

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 259 · function

```
FToolBarStyle & FToolBarStyle::SetComboLabelMaxWidth(float InComboContentMaxWidth)
```

Границы Ctags · строки 259–259

```
259 Записывает в ComboContentMaxWidth значение InComboContentMaxWidth
259 Возвращает *this
```

<a id="sym-1571708"></a>

## FToolBarStyle::SetComboContentHorizontalAlignment

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 263 · function

```
FToolBarStyle & FToolBarStyle::SetComboContentHorizontalAlignment(EHorizontalAlignment InAlignment)
```

Границы Ctags · строки 263–263

```
263 Записывает в ComboContentHorizontalAlignment значение InAlignment
263 Возвращает *this
```

<a id="sym-1571709"></a>

## FToolBarStyle::SetIconPaddingWithVisibleLabel

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 267 · function

```
FToolBarStyle & FToolBarStyle::SetIconPaddingWithVisibleLabel(const FMargin & InIconPaddingWithVisibleLabel)
```

Границы Ctags · строки 267–267

```
267 Записывает в IconPaddingWithVisibleLabel значение InIconPaddingWithVisibleLabel
267 Возвращает *this
```

<a id="sym-1571710"></a>

## FToolBarStyle::SetIconPaddingWithCollapsedLabel

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 271 · function

```
FToolBarStyle & FToolBarStyle::SetIconPaddingWithCollapsedLabel(const FMargin & InIconPaddingWithCollapsedLabel)
```

Границы Ctags · строки 271–271

```
271 Записывает в IconPaddingWithCollapsedLabel значение InIconPaddingWithCollapsedLabel
271 Возвращает *this
```

<a id="sym-1571711"></a>

## FToolBarStyle::SetVerticalAlignment

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 275 · function

```
FToolBarStyle & FToolBarStyle::SetVerticalAlignment(const EVerticalAlignment & InVerticalAlignment)
```

Границы Ctags · строки 275–275

```
275 Записывает в VerticalAlignmentOverride значение InVerticalAlignment
275 Возвращает *this
```

<a id="sym-1571712"></a>

## FToolBarStyle::SetRaisedChildrenRightPadding

Source/Runtime/SlateCore/Public/Styling/ToolBarStyle.h, строка 279 · function

```
FToolBarStyle & FToolBarStyle::SetRaisedChildrenRightPadding(float InRaisedChildrenRightPadding)
```

Границы Ctags · строки 279–279

```
279 Записывает в RaisedChildrenRightPadding значение InRaisedChildrenRightPadding
279 Возвращает *this
```

<a id="sym-1571713"></a>

## FUMGCoreStyle::Create

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 16 · prototype

```
TSharedRef<class ISlateStyle> FUMGCoreStyle::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1571714"></a>

## FUMGCoreStyle::Get

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 18 · function

```
const ISlateStyle & FUMGCoreStyle::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает *(Instance.Get())
```

<a id="sym-1571715"></a>

## FUMGCoreStyle::GetDefaultFont

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 24 · prototype

```
TSharedRef<const FCompositeFont> FUMGCoreStyle::GetDefaultFont()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567682)

Комментарий исходника

```
Get the default font for Slate
```

<a id="sym-1571716"></a>

## FUMGCoreStyle::GetDefaultFontStyle

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 27 · prototype

```
FSlateFontInfo FUMGCoreStyle::GetDefaultFontStyle(const FName InTypefaceFontName,const float InSize,const FFontOutlineSettings & InOutlineSettings=FFontOutlineSettings ())
```

[Разбор связанной реализации](symbols-1568.md#sym-1567683)

Комментарий исходника

```
Get a font style using the default for for Slate
```

<a id="sym-1571717"></a>

## FUMGCoreStyle::ResetToDefault

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 29 · prototype

```
void FUMGCoreStyle::ResetToDefault()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567684)

<a id="sym-1571718"></a>

## FUMGCoreStyle::SetSelectorColor

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 32 · prototype

```
void FUMGCoreStyle::SetSelectorColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567685)

Комментарий исходника

```
Used to override the default selection colors
```

<a id="sym-1571719"></a>

## FUMGCoreStyle::SetSelectionColor

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 33 · prototype

```
void FUMGCoreStyle::SetSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567686)

<a id="sym-1571720"></a>

## FUMGCoreStyle::SetInactiveSelectionColor

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 34 · prototype

```
void FUMGCoreStyle::SetInactiveSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567687)

<a id="sym-1571721"></a>

## FUMGCoreStyle::SetPressedSelectionColor

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 35 · prototype

```
void FUMGCoreStyle::SetPressedSelectionColor(const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567688)

<a id="sym-1571722"></a>

## FUMGCoreStyle::SetFocusBrush

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 36 · prototype

```
void FUMGCoreStyle::SetFocusBrush(FSlateBrush * NewBrush)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567689)

<a id="sym-1571723"></a>

## FUMGCoreStyle::IsInitialized

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 41 · function

```
bool FUMGCoreStyle::IsInitialized()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Instance.IsValid()
```

<a id="sym-1571724"></a>

## FUMGCoreStyle::SetStyle

Source/Runtime/SlateCore/Public/Styling/UMGCoreStyle.h, строка 44 · prototype

```
void FUMGCoreStyle::SetStyle(const TSharedRef<class ISlateStyle> & NewStyle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 149](symbols-1568.md#sym-1567684)

<a id="sym-1571725"></a>

## FWidgetStyle::FWidgetStyle

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 19 · function

```
FWidgetStyle::FWidgetStyle()
```

AST · строки 19–23

```
20 Инициализирует — : ColorAndOpacityTint(FLinearColor::White) , ForegroundColor(FLinearColor::White) , SubduedForeground(FLinearColor::White*SubdueAmount)
23 Пустое тело функции.
```

<a id="sym-1571726"></a>

## FWidgetStyle::BlendColorAndOpacityTint

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 33 · function

```
FWidgetStyle & FWidgetStyle::BlendColorAndOpacityTint(const FLinearColor & InTint)
```

Границы Ctags · строки 33–37

```
35 Обновляет ColorAndOpacityTint операцией *= с InTint
36 Возвращает *this
```

<a id="sym-1571727"></a>

## FWidgetStyle::BlendOpacity

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 45 · function

```
FWidgetStyle & FWidgetStyle::BlendOpacity(float InOpacity)
```

Границы Ctags · строки 45–49

```
47 Обновляет ColorAndOpacityTint.A операцией *= с InOpacity
48 Возвращает *this
```

<a id="sym-1571728"></a>

## FWidgetStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 58 · function

```
FWidgetStyle & FWidgetStyle::SetForegroundColor(const FLinearColor & InForeground)
```

Границы Ctags · строки 58–66

```
60 Записывает в ForegroundColor значение InForeground
62 Записывает в SubduedForeground значение InForeground
63 Обновляет SubduedForeground.A операцией *= с SubdueAmount
65 Возвращает *this
```

<a id="sym-1571729"></a>

## FWidgetStyle::SetForegroundColor

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 77 · prototype

```
FWidgetStyle & FWidgetStyle::SetForegroundColor(const TAttribute<FSlateColor> & InForeground)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568092)

Комментарий исходника

```
Sets the current foreground color from the given Slate color attribute.

If the attribute passed in is not set, the foreground will remain unchanged.

@param InForeground The foreground color to set.
@return This instance (for method chaining).
@see GetForegroundColor
```

<a id="sym-1571730"></a>

## FWidgetStyle::GetColorAndOpacityTint

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 87 · function

```
const FLinearColor & FWidgetStyle::GetColorAndOpacityTint() const
```

Границы Ctags · строки 87–90

```
89 Возвращает ColorAndOpacityTint
```

<a id="sym-1571731"></a>

## FWidgetStyle::GetForegroundColor

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 98 · function

```
const FLinearColor & FWidgetStyle::GetForegroundColor() const
```

Границы Ctags · строки 98–101

```
100 Возвращает ForegroundColor
```

<a id="sym-1571732"></a>

## FWidgetStyle::GetSubduedForegroundColor

Source/Runtime/SlateCore/Public/Styling/WidgetStyle.h, строка 109 · function

```
const FLinearColor & FWidgetStyle::GetSubduedForegroundColor() const
```

Границы Ctags · строки 109–112

```
111 Возвращает SubduedForeground
```

<a id="sym-1571733"></a>

## FSlateIcon::FSlateIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 17 · prototype

```
FSlateIcon::FSlateIcon()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567878)

Комментарий исходника

```
Default constructor (empty icon).
```

<a id="sym-1571734"></a>

## FSlateIcon::FSlateIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 27 · prototype

```
FSlateIcon::FSlateIcon(const FName InStyleSetName,const FName InStyleName,const FName InSmallStyleName=NAME_None,const FName InStatusOverlayStyleName=NAME_None)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567879)

Комментарий исходника

```
Creates and initializes a new icon from a style set and style name

@param InStyleSetName The name of the style set the icon can be found in.
@param StyleName The name of the style for the icon
@param InSmallStyleName The name of the style for the small icon
@param InStatusOverlayStyleName The name of the style for a status icon to overlay on the base image
```

<a id="sym-1571735"></a>

## operator ==

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 34 · function

```
bool operator ==(const FSlateIcon & A,const FSlateIcon & B)
```

AST · строки 34–41

```
36 Возвращает A.IsSet() == B.IsSet() && A.StyleSetName == B.StyleSetName && A.StyleName == B.StyleName && A.SmallStyleName == B.SmallStyleName && A.StatusOverlayStyleName == B.StatusOverlayStyleName
```

<a id="sym-1571736"></a>

## operator !=

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 46 · function

```
bool operator !=(const FSlateIcon & A,const FSlateIcon & B)
```

AST · строки 46–49

```
48 Возвращает !(A == B)
```

<a id="sym-1571737"></a>

## FSlateIcon::GetIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 59 · prototype

```
const FSlateBrush * FSlateIcon::GetIcon() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567882)

Комментарий исходника

```
Gets the resolved icon.

@return Icon brush, or FStyleDefaults::GetNoBrush() if the icon wasn't found.
@see GetSmallIcon
```

<a id="sym-1571738"></a>

## FSlateIcon::GetOptionalIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 66 · prototype

```
const FSlateBrush * FSlateIcon::GetOptionalIcon() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567883)

Комментарий исходника

```
Optionally gets the resolved icon, returning nullptr if it's not defined

@return Icon brush, or nullptr if the icon wasn't found.
```

<a id="sym-1571739"></a>

## FSlateIcon::GetSmallIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 74 · prototype

```
const FSlateBrush * FSlateIcon::GetSmallIcon() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567880)

Комментарий исходника

```
Gets the resolved small icon.

@return Icon brush, or FStyleDefaults::GetNoBrush() if the icon wasn't found.
@see GetIcon
```

<a id="sym-1571740"></a>

## FSlateIcon::GetOptionalSmallIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 81 · prototype

```
const FSlateBrush * FSlateIcon::GetOptionalSmallIcon() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567884)

Комментарий исходника

```
Optionally gets the resolved small icon, returning nullptr if it's not defined

@return Icon brush, or nullptr if the icon wasn't found.
```

<a id="sym-1571741"></a>

## FSlateIcon::GetOverlayIcon

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 83 · prototype

```
const FSlateBrush * FSlateIcon::GetOverlayIcon() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567885)

<a id="sym-1571742"></a>

## FSlateIcon::GetSmallStyleName

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 91 · function

```
const FName & FSlateIcon::GetSmallStyleName() const
```

Границы Ctags · строки 91–94

```
93 Возвращает SmallStyleName
```

<a id="sym-1571743"></a>

## FSlateIcon::GetStyleName

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 102 · function

```
const FName & FSlateIcon::GetStyleName() const
```

Границы Ctags · строки 102–105

```
104 Возвращает StyleName
```

<a id="sym-1571744"></a>

## FSlateIcon::GetStyleSet

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 113 · prototype

```
const class ISlateStyle * FSlateIcon::GetStyleSet() const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567881)

Комментарий исходника

```
Gets the resolved style set.

@return Style set, or nullptr if the style set wasn't found.
@see GetSmallStyleName, GetStyleName, GetStyleSetName
```

<a id="sym-1571745"></a>

## FSlateIcon::GetStyleSetName

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 121 · function

```
const FName & FSlateIcon::GetStyleSetName() const
```

Границы Ctags · строки 121–124

```
123 Возвращает StyleSetName
```

<a id="sym-1571746"></a>

## FSlateIcon::GetOverlayStyleName

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 131 · function

```
FName FSlateIcon::GetOverlayStyleName() const
```

AST · строки 131–134

```
133 Возвращает StatusOverlayStyleName
```

<a id="sym-1571747"></a>

## FSlateIcon::IsSet

Source/Runtime/SlateCore/Public/Textures/SlateIcon.h, строка 141 · function

```
const bool FSlateIcon::IsSet() const
```

AST · строки 141–144

```
143 Возвращает StyleSetName != NAME_None && StyleName != NAME_None
```

<a id="sym-1571748"></a>

## FSlateShaderResource::GetWidth

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 52 · prototype

```
uint32 FSlateShaderResource::GetWidth() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571749"></a>

## FSlateShaderResource::GetHeight

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 59 · prototype

```
uint32 FSlateShaderResource::GetHeight() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571750"></a>

## FSlateShaderResource::GetType

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 66 · prototype

```
ESlateShaderResource::Type FSlateShaderResource::GetType() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571751"></a>

## FSlateShaderResource::IsResourceValid

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 71 · function

```
bool FSlateShaderResource::IsResourceValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1571752"></a>

## FSlateShaderResource::GetUsedSlatePostBuffers

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 76 · function

```
ESlatePostRT FSlateShaderResource::GetUsedSlatePostBuffers() const
```

AST · строки 76–76

```
76 Возвращает ESlatePostRT::None
```

<a id="sym-1571753"></a>

## FSlateShaderResource::RequiresVirtualTextureFeedback

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 81 · function

```
bool FSlateShaderResource::RequiresVirtualTextureFeedback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1571754"></a>

## FSlateShaderResource::CheckForStaleResources

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 84 · function

```
void FSlateShaderResource::CheckForStaleResources() const
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1571755"></a>

## FSlateShaderResource::Debug_IsDestroyed

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 85 · function

```
bool FSlateShaderResource::Debug_IsDestroyed() const
```

AST · строки 85–85

```
85 Возвращает DestroyState != 0x21
```

<a id="sym-1571756"></a>

## FSlateShaderResource::~FSlateShaderResource

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 88 · function

```
FSlateShaderResource::~FSlateShaderResource()
```

AST · строки 88–88

```
88 Записывает в DestroyState значение 0x84
```

<a id="sym-1571757"></a>

## FSlateShaderResource::CheckForStaleResources

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 90 · function

```
void FSlateShaderResource::CheckForStaleResources() const
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1571758"></a>

## FSlateShaderResource::Debug_IsDestroyed

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 91 · function

```
bool FSlateShaderResource::Debug_IsDestroyed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1571759"></a>

## FSlateShaderResource::~FSlateShaderResource

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 94 · prototype

```
FSlateShaderResource::~FSlateShaderResource()
```

[Разбор связанной реализации](symbols-1572.md#sym-1571756)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1571760"></a>

## FSlateSharedHandleData::FSlateSharedHandleData

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 113 · function

```
FSlateSharedHandleData::FSlateSharedHandleData(FSlateShaderResourceProxy * InProxy=nullptr)
```

AST · строки 113–115

```
114 Инициализирует — : Proxy( InProxy )
115 Пустое тело функции.
```

<a id="sym-1571761"></a>

## FSlateShaderResourceProxy::FSlateShaderResourceProxy

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 148 · function

```
FSlateShaderResourceProxy::FSlateShaderResourceProxy()
```

AST · строки 148–153

```
149 Инициализирует — : StartUV(0.0f, 0.0f) , SizeUV(1.0f, 1.0f) , Resource(nullptr) , ActualSize(0, 0)
153 Пустое тело функции.
```

<a id="sym-1571762"></a>

## FSlateShaderResourceProxy::~FSlateShaderResourceProxy

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 155 · function

```
FSlateShaderResourceProxy::~FSlateShaderResourceProxy()
```

AST · строки 155–163

```
157 Если ( HandleData.IsValid() )
161   Записывает в HandleData->Proxy значение nullptr
```

<a id="sym-1571763"></a>

## TSlateTexture::TSlateTexture

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 177 · function

```
TSlateTexture::TSlateTexture()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1571764"></a>

## TSlateTexture::TSlateTexture

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 184 · function

```
TSlateTexture::TSlateTexture(ResourceType & InShaderResource)
```

AST · строки 184–186

```
185 Инициализирует — : ShaderResource( InShaderResource )
186 Пустое тело функции.
```

<a id="sym-1571765"></a>

## TSlateTexture::~TSlateTexture

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 188 · prototype

```
TSlateTexture::~TSlateTexture()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571766"></a>

## TSlateTexture::GetTypedResource

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 197 · function

```
ResourceType & TSlateTexture::GetTypedResource()
```

Границы Ctags · строки 197–200

```
199 Возвращает ShaderResource
```

<a id="sym-1571767"></a>

## TSlateTexture::GetType

Source/Runtime/SlateCore/Public/Textures/SlateShaderResource.h, строка 205 · function

```
ESlateShaderResource::Type TSlateTexture::GetType() const
```

AST · строки 205–208

```
207 Возвращает ESlateShaderResource::NativeTexture
```

<a id="sym-1571768"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 22 · function

```
FSlateTextureData::FSlateTextureData(uint32 InWidth=0,uint32 InHeight=0,uint32 InBytesPerPixel=0,const TArray<uint8> & InBytes=TArray<uint8> ())
```

AST · строки 22–29

```
23 Инициализирует — : Bytes(InBytes) , Width(InWidth) , Height(InHeight) , BytesPerPixel(InBytesPerPixel)
28 Вызывает INC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
```

<a id="sym-1571769"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 32 · function

```
FSlateTextureData::FSlateTextureData(uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel,TArray<uint8> && InBytes)
```

AST · строки 32–39

```
33 Инициализирует — : Bytes(InBytes) , Width(InWidth) , Height(InHeight) , BytesPerPixel(InBytesPerPixel)
38 Вызывает INC_MEMORY_STAT_BY(STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize())
```

<a id="sym-1571770"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 48 · function

```
FSlateTextureData::FSlateTextureData(const uint8 * InBuffer,uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel)
```

AST · строки 48–60

```
49 Инициализирует — : Width(InWidth) , Height(InHeight) , BytesPerPixel(InBytesPerPixel)
53 Объявляет — const uint32 BufferSize = Width*Height*BytesPerPixel;
54 Вызывает Bytes.SetNumUninitialized(BufferSize)
55 Если (InBuffer != nullptr)
57   Вызывает FMemory::Memcpy(Bytes.GetData(), InBuffer, BufferSize)
59 Вызывает INC_MEMORY_STAT_BY(STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize())
```

<a id="sym-1571771"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 62 · function

```
FSlateTextureData::FSlateTextureData(const FSlateTextureData & Other)
```

AST · строки 62–69

```
63 Инициализирует — : Bytes( Other.Bytes ) , Width( Other.Width ) , Height( Other.Height ) , BytesPerPixel( Other.BytesPerPixel )
68 Вызывает INC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
```

<a id="sym-1571772"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 71 · function

```
FSlateTextureData::FSlateTextureData(const FImageView & Other)
```

AST · строки 71–78

```
72 Инициализирует — : Bytes() , Width(0) , Height(0) , BytesPerPixel(0)
77 Вызывает SetImage(Other)
```

<a id="sym-1571773"></a>

## FSlateTextureData::FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 80 · function

```
FSlateTextureData::FSlateTextureData(FImage && Other)
```

AST · строки 80–87

```
81 Инициализирует — : Bytes() , Width(0) , Height(0) , BytesPerPixel(0)
86 Вызывает SetImage(MoveTemp(Other))
```

<a id="sym-1571774"></a>

## FSlateTextureData::operator =

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 89 · function

```
FSlateTextureData & FSlateTextureData::operator =(const FSlateTextureData & Other)
```

Границы Ctags · строки 89–96

```
91 Если ( this != &Other )
93   Вызывает SetRawData( Other.Width, Other.Height, Other.BytesPerPixel, Other.Bytes )
95 Возвращает *this
```

<a id="sym-1571775"></a>

## FSlateTextureData::~FSlateTextureData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 98 · function

```
FSlateTextureData::~FSlateTextureData()
```

AST · строки 98–101

```
100 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
```

<a id="sym-1571776"></a>

## FSlateTextureData::SetRawData

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 103 · function

```
void FSlateTextureData::SetRawData(uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel,const TArray<uint8> & InBytes)
```

AST · строки 103–113

```
105 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
107 Записывает в Width значение InWidth
108 Записывает в Height значение InHeight
109 Записывает в BytesPerPixel значение InBytesPerPixel
110 Записывает в Bytes значение InBytes
112 Вызывает INC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
```

<a id="sym-1571777"></a>

## FSlateTextureData::SetImage

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 117 · prototype

```
void FSlateTextureData::SetImage(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567886)

Комментарий исходника

```
copy FImageView into the FSlateTextureData
convert to BGRA8-SRGB if not already in that format
```

<a id="sym-1571778"></a>

## FSlateTextureData::SetImage

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 121 · prototype

```
void FSlateTextureData::SetImage(FImage && MoveFrom)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567887)

Комментарий исходника

```
move FImage into the FSlateTextureData
convert to BGRA8-SRGB if not already in that format
```

<a id="sym-1571779"></a>

## FSlateTextureData::Empty

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 123 · function

```
void FSlateTextureData::Empty()
```

AST · строки 123–127

```
125 Вызывает DEC_MEMORY_STAT_BY( STAT_SlateTextureDataMemory, Bytes.GetAllocatedSize() )
126 Вызывает Bytes.Empty()
```

<a id="sym-1571780"></a>

## FSlateTextureData::GetWidth

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 129 · function

```
uint32 FSlateTextureData::GetWidth() const
```

AST · строки 129–132

```
131 Возвращает Width
```

<a id="sym-1571781"></a>

## FSlateTextureData::GetHeight

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 134 · function

```
uint32 FSlateTextureData::GetHeight() const
```

AST · строки 134–137

```
136 Возвращает Height
```

<a id="sym-1571782"></a>

## FSlateTextureData::GetBytesPerPixel

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 139 · function

```
uint32 FSlateTextureData::GetBytesPerPixel() const
```

AST · строки 139–142

```
141 Возвращает BytesPerPixel
```

<a id="sym-1571783"></a>

## FSlateTextureData::GetRawBytes

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 144 · function

```
const TArray<uint8> & FSlateTextureData::GetRawBytes() const
```

Границы Ctags · строки 144–147

```
146 Возвращает Bytes
```

<a id="sym-1571784"></a>

## FSlateTextureData::GetRawBytesPtr

Source/Runtime/SlateCore/Public/Textures/SlateTextureData.h, строка 150 · function

```
uint8 * FSlateTextureData::GetRawBytesPtr()
```

Возвращает результат Bytes.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Bytes.GetData()
```

<a id="sym-1571785"></a>

## FSlateUpdatableTexture::~FSlateUpdatableTexture

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 18 · prototype

```
FSlateUpdatableTexture::~FSlateUpdatableTexture()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571786"></a>

## FSlateUpdatableTexture::GetSlateResource

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 25 · prototype

```
FSlateShaderResource * FSlateUpdatableTexture::GetSlateResource()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571787"></a>

## FSlateUpdatableTexture::GetRenderResource

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 32 · function

```
FRenderResource * FSlateUpdatableTexture::GetRenderResource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-1571788"></a>

## FSlateUpdatableTexture::Cleanup

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 37 · prototype

```
void FSlateUpdatableTexture::Cleanup()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571789"></a>

## FSlateUpdatableTexture::ResizeTexture

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 45 · prototype

```
void FSlateUpdatableTexture::ResizeTexture(uint32 Width,uint32 Height)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571790"></a>

## FSlateUpdatableTexture::UpdateTexture

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 53 · prototype

```
void FSlateUpdatableTexture::UpdateTexture(const TArray<uint8> & Bytes)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571791"></a>

## FSlateUpdatableTexture::UpdateTextureThreadSafe

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 60 · prototype

```
void FSlateUpdatableTexture::UpdateTextureThreadSafe(const TArray<uint8> & Bytes)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571792"></a>

## FSlateUpdatableTexture::UpdateTextureThreadSafeRaw

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 76 · prototype

```
void FSlateUpdatableTexture::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty=FIntRect ())
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571793"></a>

## FSlateUpdatableTexture::UpdateTextureThreadSafeWithTextureData

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 84 · prototype

```
void FSlateUpdatableTexture::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * TextureData)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571794"></a>

## FSlateUpdatableTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Runtime/SlateCore/Public/Textures/SlateUpdatableTexture.h, строка 94 · prototype

```
void FSlateUpdatableTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty=FIntRect ())
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571795"></a>

## LexToString

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 54 · prototype

```
const TCHAR * LexToString(ESlateTextureAtlasThreadId ThreadId)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567890)

<a id="sym-1571796"></a>

## GetCurrentSlateTextureAtlasThreadId

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 59 · prototype

```
ESlateTextureAtlasThreadId GetCurrentSlateTextureAtlasThreadId()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567891)

Комментарий исходника

```
Get the correct atlas thread ID based on the thread we're currently in
```

<a id="sym-1571797"></a>

## GetCurrentSlateTextureAtlasThreadIdAsString

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 64 · prototype

```
const TCHAR * GetCurrentSlateTextureAtlasThreadIdAsString()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567892)

Комментарий исходника

```
Convenience function to get the correct atlas thread ID based on the thread we're currently in as a string.
```

<a id="sym-1571798"></a>

## GetSlateFontAtlasContentBytesPerPixel

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 69 · prototype

```
uint32 GetSlateFontAtlasContentBytesPerPixel(ESlateFontAtlasContentType InContentType)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567893)

Комментарий исходника

```
Returns the byte size of a single pixel of a font atlas with the specified content type
```

<a id="sym-1571799"></a>

## FAtlasedTextureSlot::FAtlasedTextureSlot

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 92 · function

```
FAtlasedTextureSlot::FAtlasedTextureSlot(uint32 InX,uint32 InY,uint32 InWidth,uint32 InHeight,uint8 InPadding)
```

AST · строки 92–100

```
93 Инициализирует — : TIntrusiveLinkedList<FAtlasedTextureSlot>() , X(InX) , Y(InY) , Width(InWidth) , Height(InHeight) , Padding(InPadding)
99 Пустое тело функции.
```

<a id="sym-1571800"></a>

## FSlateTextureAtlas::FSlateTextureAtlas

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 109 · prototype

```
FSlateTextureAtlas::FSlateTextureAtlas(uint32 InWidth,uint32 InHeight,uint32 InBytesPerPixel,ESlateTextureAtlasPaddingStyle InPaddingStyle,bool bInUpdatesAfterInitialization)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567894)

<a id="sym-1571801"></a>

## FSlateTextureAtlas::~FSlateTextureAtlas

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 111 · prototype

```
FSlateTextureAtlas::~FSlateTextureAtlas()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567895)

<a id="sym-1571802"></a>

## FSlateTextureAtlas::EmptyAtlasData

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 116 · prototype

```
void FSlateTextureAtlas::EmptyAtlasData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567896)

Комментарий исходника

```
Clears atlas cpu data.  It does not clear rendering data
```

<a id="sym-1571803"></a>

## FSlateTextureAtlas::AddTexture

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 125 · prototype

```
const FAtlasedTextureSlot * FSlateTextureAtlas::AddTexture(uint32 TextureWidth,uint32 TextureHeight,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567897)

Комментарий исходника

```
Adds a texture to the atlas

@param TextureWidth	Width of the texture
@param TextureHeight	Height of the texture
@param Data			Raw texture data
```

<a id="sym-1571804"></a>

## FSlateTextureAtlas::GetWidth

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 128 · function

```
uint32 FSlateTextureAtlas::GetWidth() const
```

AST · строки 128–128

```
128 Возвращает AtlasWidth
```

<a id="sym-1571805"></a>

## FSlateTextureAtlas::GetHeight

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 130 · function

```
uint32 FSlateTextureAtlas::GetHeight() const
```

AST · строки 130–130

```
130 Возвращает AtlasHeight
```

<a id="sym-1571806"></a>

## FSlateTextureAtlas::MarkTextureDirty

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 133 · prototype

```
void FSlateTextureAtlas::MarkTextureDirty()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567898)

Комментарий исходника

```
Marks the texture as dirty and needing its rendering resources updated
```

<a id="sym-1571807"></a>

## FSlateTextureAtlas::ConditionalUpdateTexture

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 138 · prototype

```
void FSlateTextureAtlas::ConditionalUpdateTexture()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571808"></a>

## FSlateTextureAtlas::ReleaseResources

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 143 · prototype

```
void FSlateTextureAtlas::ReleaseResources()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571809"></a>

## FSlateTextureAtlas::GetAtlasTexture

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 145 · prototype

```
FSlateShaderResource * FSlateTextureAtlas::GetAtlasTexture() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571810"></a>

## FSlateTextureAtlas::GetSlotAtPosition

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 148 · prototype

```
const FAtlasedTextureSlot * FSlateTextureAtlas::GetSlotAtPosition(FIntPoint InPosition) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567903)

<a id="sym-1571811"></a>

## FSlateTextureAtlas::FindSlotForTexture

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 157 · prototype

```
const FAtlasedTextureSlot * FSlateTextureAtlas::FindSlotForTexture(uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567904)

Комментарий исходника

```
Finds the optimal slot for a texture in the atlas

@param Width The width of the texture we are adding
@param Height The height of the texture we are adding
```

<a id="sym-1571812"></a>

## FSlateTextureAtlas::GetFreeSlotSearchIndex

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 162 · prototype

```
int32 FSlateTextureAtlas::GetFreeSlotSearchIndex(uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567905)

Комментарий исходника

```
Get the index to start looking for a free slot.
```

<a id="sym-1571813"></a>

## FSlateTextureAtlas::AddFreeSlot

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 167 · prototype

```
void FSlateTextureAtlas::AddFreeSlot(uint32 InX,uint32 InY,uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567906)

Комментарий исходника

```
Adds a new slot to the free slot list.
```

<a id="sym-1571814"></a>

## FSlateTextureAtlas::InitAtlasData

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 172 · prototype

```
void FSlateTextureAtlas::InitAtlasData()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567899)

Комментарий исходника

```
Creates enough space for a single texture the width and height of the atlas
```

<a id="sym-1571815"></a>

## FSlateTextureAtlas::CopyRow

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 198 · prototype

```
void FSlateTextureAtlas::CopyRow(const FCopyRowData & CopyRowData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567900)

Комментарий исходника

```
Copies a single row from a source texture to a dest texture,
respecting the padding.

@param CopyRowData	Information for how to copy a row
```

<a id="sym-1571816"></a>

## FSlateTextureAtlas::ZeroRow

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 206 · prototype

```
void FSlateTextureAtlas::ZeroRow(const FCopyRowData & CopyRowData)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567901)

Комментарий исходника

```
Zeros out a row in the dest texture (used with PaddingStyle == PadWithZero).
respecting the padding.

@param CopyRowData	Information for how to copy a row
```

<a id="sym-1571817"></a>

## FSlateTextureAtlas::CopyDataIntoSlot

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 214 · prototype

```
void FSlateTextureAtlas::CopyDataIntoSlot(const FAtlasedTextureSlot * SlotToCopyTo,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567902)

Комментарий исходника

```
Copies texture data into the atlas at a given slot

@param SlotToCopyTo	The occupied slot in the atlas where texture data should be copied to
@param Data			The data to copy into the atlas
```

<a id="sym-1571818"></a>

## FSlateTextureAtlas::GetPaddingAmount

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 218 · function

```
uint8 FSlateTextureAtlas::GetPaddingAmount() const
```

AST · строки 218–221

```
220 Возвращает (PaddingStyle == ESlateTextureAtlasPaddingStyle::NoPadding) ? 0 : 1
```

<a id="sym-1571819"></a>

## FAtlasSlotInfo::FAtlasSlotInfo

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 253 · function

```
FAtlasSlotInfo::FAtlasSlotInfo()
```

AST · строки 253–256

```
254 Инициализирует — : AtlasSlotRect() , TextureName(NAME_None)
256 Пустое тело функции.
```

<a id="sym-1571820"></a>

## FAtlasSlotInfo::operator !=

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 258 · function

```
bool FAtlasSlotInfo::operator !=(const FAtlasSlotInfo & Other) const
```

AST · строки 258–261

```
260 Возвращает AtlasSlotRect != Other.AtlasSlotRect & TextureName != Other.TextureName
```

<a id="sym-1571821"></a>

## ISlateTextureAtlasFactory::~ISlateTextureAtlasFactory

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 272 · prototype

```
ISlateTextureAtlasFactory::~ISlateTextureAtlasFactory()
```

Явное объявление · строки 272–272

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571822"></a>

## ISlateTextureAtlasFactory::CreateTextureAtlas

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 273 · prototype

```
TUniquePtr<FSlateTextureAtlas> ISlateTextureAtlasFactory::CreateTextureAtlas(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571823"></a>

## ISlateTextureAtlasFactory::CreateNonAtlasedTexture

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 275 · prototype

```
TUniquePtr<FSlateShaderResource> ISlateTextureAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,const TArray<uint8> & InRawData) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571824"></a>

## ISlateTextureAtlasFactory::ReleaseTextureAtlases

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 277 · prototype

```
void ISlateTextureAtlasFactory::ReleaseTextureAtlases(const TArray<TUniquePtr<FSlateTextureAtlas>> & InTextureAtlases,const TArray<TUniquePtr<FSlateShaderResource>> & InNonAtlasedTextures,const bool bWaitForRelease) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571825"></a>

## FSlateFlushableAtlasCache::FSlateFlushableAtlasCache

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 293 · prototype

```
FSlateFlushableAtlasCache::FSlateFlushableAtlasCache(const FAtlasFlushParams * InFlushParams)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567907)

<a id="sym-1571826"></a>

## FSlateFlushableAtlasCache::~FSlateFlushableAtlasCache

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 295 · prototype

```
FSlateFlushableAtlasCache::~FSlateFlushableAtlasCache()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571827"></a>

## FSlateFlushableAtlasCache::RequestFlushCache

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 302 · prototype

```
void FSlateFlushableAtlasCache::RequestFlushCache(const FString & Reason)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571828"></a>

## FSlateFlushableAtlasCache::ResetFlushCounters

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 305 · prototype

```
void FSlateFlushableAtlasCache::ResetFlushCounters()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567908)

Комментарий исходника

```
Resets all counters to their initial state to start over flushing logic
```

<a id="sym-1571829"></a>

## FSlateFlushableAtlasCache::UpdateFlushCounters

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 308 · prototype

```
void FSlateFlushableAtlasCache::UpdateFlushCounters(int32 NumGrayscale,int32 NumColor,int32 NumMsdf,int32 NumNonAtlased)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567909)

Комментарий исходника

```
Increments counters that determine if a flush is needed.  If a flush is needed RequestFlushCache will be called from here
```

<a id="sym-1571830"></a>

## FSlateFlushableAtlasCache::UpdateInternal

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 311 · prototype

```
bool FSlateFlushableAtlasCache::UpdateInternal(int32 CurrentNum,int32 & MaxNum,int32 InitialMax,int32 FrameWindowNum)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567910)

<a id="sym-1571831"></a>

## ISlateAtlasProvider::~ISlateAtlasProvider

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 339 · prototype

```
ISlateAtlasProvider::~ISlateAtlasProvider()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571832"></a>

## ISlateAtlasProvider::GetNumAtlasPages

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 342 · prototype

```
int32 ISlateAtlasProvider::GetNumAtlasPages() const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571833"></a>

## ISlateAtlasProvider::GetAtlasPageResource

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 345 · prototype

```
class:FSlateShaderResource * ISlateAtlasProvider::GetAtlasPageResource(const int32 InIndex) const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571834"></a>

## ISlateAtlasProvider::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 348 · prototype

```
bool ISlateAtlasProvider::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571835"></a>

## ISlateAtlasProvider::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateCore/Public/Textures/TextureAtlas.h, строка 352 · prototype

```
FAtlasSlotInfo ISlateAtlasProvider::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571836"></a>

## FSlateTrace::FScopedWidgetPaintTrace::FScopedWidgetPaintTrace

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 44 · prototype

```
FSlateTrace::FScopedWidgetPaintTrace::FScopedWidgetPaintTrace(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567924)

<a id="sym-1571837"></a>

## FSlateTrace::FScopedWidgetPaintTrace::~FScopedWidgetPaintTrace

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 45 · prototype

```
FSlateTrace::FScopedWidgetPaintTrace::~FScopedWidgetPaintTrace()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567925)

<a id="sym-1571838"></a>

## FSlateTrace::FScopedWidgetUpdateTrace::FScopedWidgetUpdateTrace

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 53 · prototype

```
FSlateTrace::FScopedWidgetUpdateTrace::FScopedWidgetUpdateTrace(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567926)

<a id="sym-1571839"></a>

## FSlateTrace::FScopedWidgetUpdateTrace::~FScopedWidgetUpdateTrace

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 54 · prototype

```
FSlateTrace::FScopedWidgetUpdateTrace::~FScopedWidgetUpdateTrace()
```

[Разбор связанной реализации](symbols-1568.md#sym-1567927)

<a id="sym-1571840"></a>

## FSlateTrace::ApplicationTickAndDrawWidgets

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 61 · prototype

```
void FSlateTrace::ApplicationTickAndDrawWidgets(float DeltaTime)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567928)

<a id="sym-1571841"></a>

## FSlateTrace::ApplicationRegisterTraceEvents

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 62 · prototype

```
void FSlateTrace::ApplicationRegisterTraceEvents(FSlateApplicationBase & SlateApplication)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567929)

<a id="sym-1571842"></a>

## FSlateTrace::WidgetInvalidated

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 63 · prototype

```
void FSlateTrace::WidgetInvalidated(const SWidget * Widget,const SWidget * Investigator,EInvalidateWidgetReason Reason)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567931)

<a id="sym-1571843"></a>

## FSlateTrace::RootInvalidated

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 64 · prototype

```
void FSlateTrace::RootInvalidated(const SWidget * Widget,const SWidget * Investigator)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567933)

<a id="sym-1571844"></a>

## FSlateTrace::RootChildOrderInvalidated

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 65 · prototype

```
void FSlateTrace::RootChildOrderInvalidated(const SWidget * Widget,const SWidget * Investigator)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567934)

<a id="sym-1571845"></a>

## FSlateTrace::AddWidget

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 68 · prototype

```
void FSlateTrace::AddWidget(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567935)

Комментарий исходника

```
Called in widget ctor
```

<a id="sym-1571846"></a>

## FSlateTrace::UpdateWidgetInfo

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 71 · prototype

```
void FSlateTrace::UpdateWidgetInfo(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567936)

Комментарий исходника

```
Called as part of TSlateDecl widget creation (SNew, SAssignNew, SArgumentNew)
```

<a id="sym-1571847"></a>

## FSlateTrace::RemoveWidget

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 74 · prototype

```
void FSlateTrace::RemoveWidget(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567937)

Комментарий исходника

```
Called in widget dtor
```

<a id="sym-1571848"></a>

## FSlateTrace::ConditionallyUpdateWidgetInfo

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 79 · prototype

```
void FSlateTrace::ConditionallyUpdateWidgetInfo(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567938)

Комментарий исходника

```
Called on all widget updates except for Add & Remove to ensure that trace WidgetInfo is populated
```

<a id="sym-1571849"></a>

## FSlateTrace::HandleOnTraceStarted

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 82 · prototype

```
void FSlateTrace::HandleOnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567939)

Комментарий исходника

```
Called on all widget updates except for Add & Remove to ensure that trace WidgetInfo is populated
```

<a id="sym-1571850"></a>

## FSlateTrace::OutputWidgetUpdate

Source/Runtime/SlateCore/Public/Trace/SlateTrace.h, строка 85 · prototype

```
void FSlateTrace::OutputWidgetUpdate(const SWidget * Widget,uint64 StartCycle,uint64 EndCycle,EWidgetUpdateFlags UpdateFlags,uint32 AffectedCount)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567930)

Комментарий исходника

```
Used to log a particular widget update, tick timer, repaint, volatile prepass, etc. See: 'EWidgetUpdateFlags' for more info
```

<a id="sym-1571851"></a>

## SlateAttributePrivate::TSlateAttributeBase::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 35 · function

```
EInvalidateWidgetReason SlateAttributePrivate::TSlateAttributeBase::GetInvalidationReason(const SWidget & Widget)
```

Возвращает результат FInvalidationReasonPredicate::GetInvalidationReason с аргументами Widget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FInvalidationReasonPredicate::GetInvalidationReason(Widget)
```

<a id="sym-1571852"></a>

## SlateAttributePrivate::TSlateAttributeBase::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 36 · function

```
EInvalidateWidgetReason SlateAttributePrivate::TSlateAttributeBase::GetInvalidationReason(const ISlateAttributeContainer & Container)
```

AST · строки 36–36

```
36 Возвращает FInvalidationReasonPredicate::GetInvalidationReason(Container.GetContainerWidget())
```

<a id="sym-1571853"></a>

## SlateAttributePrivate::TSlateAttributeBase::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 37 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::IdenticalTo(const SWidget & Widget,const ObjectType & Lhs,const ObjectType & Rhs)
```

Возвращает результат FComparePredicate::IdenticalTo с аргументами Widget, Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FComparePredicate::IdenticalTo(Widget, Lhs, Rhs)
```

<a id="sym-1571854"></a>

## SlateAttributePrivate::TSlateAttributeBase::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 38 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::IdenticalTo(const ISlateAttributeContainer & Container,const ObjectType & Lhs,const ObjectType & Rhs)
```

AST · строки 38–38

```
38 Возвращает FComparePredicate::IdenticalTo(Container.GetContainerWidget(), Lhs, Rhs)
```

<a id="sym-1571855"></a>

## SlateAttributePrivate::TSlateAttributeBase::VerifyOwningWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 41 · function

```
void SlateAttributePrivate::TSlateAttributeBase::VerifyOwningWidget(const SWidget & Widget) const
```

AST · строки 41–47

```
43 Ветка препроцессора — #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING
44   Вызывает checkf(&Widget == Debug_OwningWidget || Debug_OwningWidget == nullptr, TEXT("The Owning Widget is not the same as used at construction. This will cause bad memory access."))
```

<a id="sym-1571856"></a>

## SlateAttributePrivate::TSlateAttributeBase::VerifyOwningWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 49 · function

```
void SlateAttributePrivate::TSlateAttributeBase::VerifyOwningWidget(const ISlateAttributeContainer & Widget) const
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1571857"></a>

## SlateAttributePrivate::TSlateAttributeBase::VerifyNan

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 53 · function

```
void SlateAttributePrivate::TSlateAttributeBase::VerifyNan() const
```

AST · строки 53–97

```
55 Ветка препроцессора — #if UE_SLATE_WITH_ATTRIBUTE_NAN_DIAGNOSTIC
56   Если (std::is_same<float, InObjectType>::value)
58     Вызывает ensureMsgf(FMath::IsFinite(Value), TEXT("Value contains a NaN. Initialize your float properly"))
60   Иначе
60     Если (std::is_same<double, InObjectType>::value)
62       Вызывает ensureMsgf(FMath::IsFinite(Value), TEXT("Value contains a NaN. Initialize your double properly"))
64     Иначе
64       Если (std::is_same<FVector2f, InObjectType>::value)
66         Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector2f properly (see FVector2f::EForceInit)"))
68       Иначе
68         Если (std::is_same<FVector2d, InObjectType>::value)
70           Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector2d properly (see FVector2d::EForceInit)"))
72         Иначе
72           Если (std::is_same<FVector3f, InObjectType>::value)
74             Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector3f properly (see FVector3f::EForceInit)"))
76           Иначе
76             Если (std::is_same<FVector3d, InObjectType>::value)
78               Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector3d properly (see FVector3d::EForceInit)"))
80             Иначе
80               Если (std::is_same<FVector4f, InObjectType>::value)
82                 Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector4f properly"))
84               Иначе
84                 Если (std::is_same<FVector4d, InObjectType>::value)
86                   Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FVector4d properly"))
88                 Иначе
88                   Если (std::is_same<FLinearColor, InObjectType>::value)
90                     Вызывает ensureMsgf(!FVector4(Value).ContainsNaN(), TEXT("Value contains a NaN. Initialize your FLinearColor properly (see FLinearColor::EForceInit)"))
92                   Иначе
92                     Если (std::is_same<FRotator, InObjectType>::value)
94                       Вызывает ensureMsgf(!Value.ContainsNaN(), TEXT("Value contains a NaN. Initialize your FRotator properly (see FRotator::EForceInit)"))
```

<a id="sym-1571858"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 101 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase()
```

AST · строки 101–106

```
102 Инициализирует — : Value() , Debug_OwningWidget(nullptr)
105 Вызывает VerifyNan()
```

<a id="sym-1571859"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 115 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(const ObjectType & InValue)
```

AST · строки 115–122

```
116 Инициализирует — : Value(InValue) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(nullptr)
121 Вызывает VerifyNan()
```

<a id="sym-1571860"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 124 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(ObjectType && InValue)
```

AST · строки 124–131

```
125 Инициализирует — : Value(MoveTemp(InValue)) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(nullptr)
130 Вызывает VerifyNan()
```

<a id="sym-1571861"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 133 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget)
```

Передаёт управление VerifyNan без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 133–140

```
139 Вызывает VerifyNan()
```

<a id="sym-1571862"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 142 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,const ObjectType & InValue)
```

AST · строки 142–149

```
143 Инициализирует — : Value(InValue) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
148 Вызывает VerifyNan()
```

<a id="sym-1571863"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 151 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,ObjectType && InValue)
```

AST · строки 151–158

```
152 Инициализирует — : Value(MoveTemp(InValue)) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
157 Вызывает VerifyNan()
```

<a id="sym-1571864"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 160 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,const FGetter & Getter,const ObjectType & InitialValue)
```

AST · строки 160–171

```
161 Инициализирует — : Value(InitialValue) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
166 Вызывает VerifyNan()
167 Если (Getter.IsBound())
169   Вызывает ConstructWrapper(Widget, Getter)
```

<a id="sym-1571865"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 173 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,const FGetter & Getter,ObjectType && InitialValue)
```

AST · строки 173–184

```
174 Инициализирует — : Value(MoveTemp(InitialValue)) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
179 Вызывает VerifyNan()
180 Если (Getter.IsBound())
182   Вызывает ConstructWrapper(Widget, Getter)
```

<a id="sym-1571866"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 186 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,FGetter && Getter,const ObjectType & InitialValue)
```

AST · строки 186–197

```
187 Инициализирует — : Value(InitialValue) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
192 Вызывает VerifyNan()
193 Если (Getter.IsBound())
195   Вызывает ConstructWrapper(Widget, MoveTemp(Getter))
```

<a id="sym-1571867"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 199 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,FGetter && Getter,ObjectType && InitialValue)
```

AST · строки 199–210

```
200 Инициализирует — : Value(MoveTemp(InitialValue)) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
205 Вызывает VerifyNan()
206 Если (Getter.IsBound())
208   Вызывает ConstructWrapper(Widget, MoveTemp(Getter))
```

<a id="sym-1571868"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 212 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,const TAttribute<ObjectType> & Attribute,const ObjectType & InitialValue)
```

AST · строки 212–223

```
213 Инициализирует — : Value((Attribute.IsSet() && !Attribute.IsBound()) ? Attribute.Get() : InitialValue) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
218 Вызывает VerifyNan()
219 Если (Attribute.IsBound())
221   Вызывает ConstructWrapper(Widget, Attribute.GetBinding())
```

<a id="sym-1571869"></a>

## SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 225 · function

```
SlateAttributePrivate::TSlateAttributeBase::TSlateAttributeBase(SWidget & Widget,TAttribute<ObjectType> && Attribute,ObjectType && InitialValue)
```

AST · строки 225–236

```
226 Инициализирует — : Value((Attribute.IsSet() && !Attribute.IsBound()) ? MoveTemp(Attribute.Steal().template Get<ObjectType>()) : MoveTemp(InitialValue)) #if UE_SLATE_WITH_MEMBER_ATTRIBUTE_DEBUGGING , Debug_OwningWidget(&Widget)
231 Вызывает VerifyNan()
232 Если (Attribute.IsBound())
234   Вызывает ConstructWrapper(Widget, MoveTemp(Attribute.Steal().template Get<FGetter>()))
```

<a id="sym-1571870"></a>

## SlateAttributePrivate::TSlateAttributeBase::Get

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 240 · function

```
const ObjectType & SlateAttributePrivate::TSlateAttributeBase::Get() const
```

Границы Ctags · строки 240–243

```
242 Возвращает Value
```

<a id="sym-1571871"></a>

## SlateAttributePrivate::TSlateAttributeBase::UpdateNow

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 246 · function

```
void SlateAttributePrivate::TSlateAttributeBase::UpdateNow(ContainerType & Widget)
```

AST · строки 246–250

```
248 Вызывает VerifyOwningWidget(Widget)
249 Вызывает ProtectedUpdateNow(Widget, InAttributeType)
```

<a id="sym-1571872"></a>

## SlateAttributePrivate::TSlateAttributeBase::Set

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 257 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Set(ContainerType & Widget,const ObjectType & NewValue)
```

AST · строки 257–269

```
259 Вызывает VerifyOwningWidget(Widget)
260 Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
262 Объявляет — const bool bIsIdentical = IdenticalTo(Widget, Value, NewValue);
263 Если (!bIsIdentical)
265   Записывает в Value значение NewValue
266   Вызывает ProtectedInvalidateWidget(Widget, InAttributeType, GetInvalidationReason(Widget))
268 Возвращает !bIsIdentical
```

<a id="sym-1571873"></a>

## SlateAttributePrivate::TSlateAttributeBase::Set

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 275 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Set(ContainerType & Widget,ObjectType && NewValue)
```

AST · строки 275–287

```
277 Вызывает VerifyOwningWidget(Widget)
278 Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
280 Объявляет — const bool bIsIdentical = IdenticalTo(Widget, Value, NewValue);
281 Если (!bIsIdentical)
283   Записывает в Value значение MoveTemp(NewValue)
284   Вызывает ProtectedInvalidateWidget(Widget, InAttributeType, GetInvalidationReason(Widget))
286 Возвращает !bIsIdentical
```

<a id="sym-1571874"></a>

## SlateAttributePrivate::TSlateAttributeBase::Bind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 295 · function

```
void SlateAttributePrivate::TSlateAttributeBase::Bind(ContainerType & Widget,const FGetter & Getter)
```

AST · строки 295–306

```
297 Вызывает VerifyOwningWidget(Widget)
298 Если (Getter.IsBound())
300   Вызывает AssignBinding(Widget, Getter)
302 Иначе
304   Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
```

<a id="sym-1571875"></a>

## SlateAttributePrivate::TSlateAttributeBase::Bind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 313 · function

```
void SlateAttributePrivate::TSlateAttributeBase::Bind(ContainerType & Widget,FGetter && Getter)
```

AST · строки 313–324

```
315 Вызывает VerifyOwningWidget(Widget)
316 Если (Getter.IsBound())
318   Вызывает AssignBinding(Widget, MoveTemp(Getter))
320 Иначе
322   Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
```

<a id="sym-1571876"></a>

## SlateAttributePrivate::TSlateAttributeBase::Bind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 332 · function

```
void SlateAttributePrivate::TSlateAttributeBase::Bind(WidgetType & Widget,typename FGetter::template TConstMethodPtr<WidgetType> MethodPtr)
```

AST · строки 332–335

```
334 Вызывает Bind(Widget, FGetter::CreateSP(&Widget, MethodPtr))
```

<a id="sym-1571877"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 350 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,const TAttribute<ObjectType> & OtherAttribute,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 350–366

```
352 Вызывает VerifyOwningWidget(Widget)
353 Если (OtherAttribute.IsBound())
355   Возвращает AssignBinding(Widget, OtherAttribute.GetBinding(), Actions)
357 Иначе
357   Если (OtherAttribute.IsSet())
359     Возвращает Set(Widget, OtherAttribute.Get())
361   Иначе
363     Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
364     Возвращает false
```

<a id="sym-1571878"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 368 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,TAttribute<ObjectType> && OtherAttribute,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 368–384

```
370 Вызывает VerifyOwningWidget(Widget)
371 Если (OtherAttribute.IsBound())
373   Возвращает AssignBinding(Widget, MoveTemp(OtherAttribute.Steal().template Get<FGetter>()), Actions)
375 Иначе
375   Если (OtherAttribute.IsSet())
377     Возвращает Set(Widget, MoveTemp(OtherAttribute.Steal().template Get<ObjectType>()))
379   Иначе
381     Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
382     Возвращает false
```

<a id="sym-1571879"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 386 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,const TAttribute<ObjectType> & OtherAttribute,const ObjectType & DefaultValue,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 386–401

```
388 Вызывает VerifyOwningWidget(Widget)
389 Если (OtherAttribute.IsBound())
391   Возвращает AssignBinding(Widget, OtherAttribute.GetBinding(), Actions)
393 Иначе
393   Если (OtherAttribute.IsSet())
395     Возвращает Set(Widget, OtherAttribute.Get())
397   Иначе
399     Возвращает Set(Widget, DefaultValue)
```

<a id="sym-1571880"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 403 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,TAttribute<ObjectType> && OtherAttribute,const ObjectType & DefaultValue,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 403–418

```
405 Вызывает VerifyOwningWidget(Widget)
406 Если (OtherAttribute.IsBound())
408   Возвращает AssignBinding(Widget, MoveTemp(OtherAttribute.Steal().template Get<FGetter>()), Actions)
410 Иначе
410   Если (OtherAttribute.IsSet())
412     Возвращает Set(Widget, MoveTemp(OtherAttribute.Steal().template Get<ObjectType>()))
414   Иначе
416     Возвращает Set(Widget, DefaultValue)
```

<a id="sym-1571881"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 420 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,const TAttribute<ObjectType> & OtherAttribute,ObjectType && DefaultValue,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 420–435

```
422 Вызывает VerifyOwningWidget(Widget)
423 Если (OtherAttribute.IsBound())
425   Возвращает AssignBinding(Widget, OtherAttribute.GetBinding(), Actions)
427 Иначе
427   Если (OtherAttribute.IsSet())
429     Возвращает Set(Widget, OtherAttribute.Get())
431   Иначе
433     Возвращает Set(Widget, MoveTemp(DefaultValue))
```

<a id="sym-1571882"></a>

## SlateAttributePrivate::TSlateAttributeBase::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 437 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::Assign(ContainerType & Widget,TAttribute<ObjectType> && OtherAttribute,ObjectType && DefaultValue,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 437–452

```
439 Вызывает VerifyOwningWidget(Widget)
440 Если (OtherAttribute.IsBound())
442   Возвращает AssignBinding(Widget, MoveTemp(OtherAttribute.Steal().template Get<FGetter>()), Actions)
444 Иначе
444   Если (OtherAttribute.IsSet())
446     Возвращает Set(Widget, MoveTemp(OtherAttribute.Steal().template Get<ObjectType>()))
448   Иначе
450     Возвращает Set(Widget, MoveTemp(DefaultValue))
```

<a id="sym-1571883"></a>

## SlateAttributePrivate::TSlateAttributeBase::Unbind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 458 · function

```
void SlateAttributePrivate::TSlateAttributeBase::Unbind(ContainerType & Widget)
```

AST · строки 458–462

```
460 Вызывает VerifyOwningWidget(Widget)
461 Вызывает ProtectedUnregisterAttribute(Widget, InAttributeType)
```

<a id="sym-1571884"></a>

## SlateAttributePrivate::TSlateAttributeBase::ToAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 466 · function

```
TAttribute<ObjectType> SlateAttributePrivate::TSlateAttributeBase::ToAttribute(const ContainerType & Widget) const
```

AST · строки 466–473

```
468 Если (ISlateAttributeGetter* Delegate = ProtectedFindGetter(Widget, InAttributeType))
470   Возвращает TAttribute<ObjectType>::Create(static_cast<FSlateAttributeGetterWrapper<TSlateAttributeBase>*>(Delegate)->GetDelegate())
472 Возвращает TAttribute<ObjectType>(Get())
```

<a id="sym-1571885"></a>

## SlateAttributePrivate::TSlateAttributeBase::IsBound

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 476 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::IsBound(const ContainerType & Widget) const
```

AST · строки 476–480

```
478 Вызывает VerifyOwningWidget(Widget)
479 Возвращает ProtectedIsBound(Widget, InAttributeType)
```

<a id="sym-1571886"></a>

## SlateAttributePrivate::TSlateAttributeBase::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 483 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::IdenticalTo(const ContainerType & Widget,const TSlateAttributeBase & Other) const
```

AST · строки 483–497

```
485 Вызывает VerifyOwningWidget(Widget)
486 Объявляет — FDelegateHandle ThisDelegateHandle = ProtectedFindGetterHandle(Widget, InAttributeType);
487 Объявляет — FDelegateHandle OthersDelegateHandle = ProtectedFindGetterHandle(Widget, InAttributeType);
488 Если (ThisDelegateHandle == OthersDelegateHandle)
490   Если (ThisDelegateHandle.IsValid())
492     Возвращает true
494   Возвращает IdenticalTo(Widget, Get(), Other.Get())
496 Возвращает false
```

<a id="sym-1571887"></a>

## SlateAttributePrivate::TSlateAttributeBase::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 500 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::IdenticalTo(const ContainerType & Widget,const TAttribute<ObjectType> & Other) const
```

AST · строки 500–509

```
502 Вызывает VerifyOwningWidget(Widget)
503 Объявляет — FDelegateHandle ThisDelegateHandle = ProtectedFindGetterHandle(Widget, InAttributeType);
504 Если (Other.IsBound())
506   Возвращает Other.GetBinding().GetHandle() == ThisDelegateHandle
508 Возвращает !ThisDelegateHandle.IsValid() && Other.IsSet() && IdenticalTo(Widget, Get(), Other.Get())
```

<a id="sym-1571888"></a>

## SlateAttributePrivate::TSlateAttributeBase::ConstructWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 512 · function

```
void SlateAttributePrivate::TSlateAttributeBase::ConstructWrapper(ContainerType & Widget,const FGetter & Getter,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 512–520

```
514 Объявляет — TUniquePtr<ISlateAttributeGetter> Wrapper = MakeUniqueGetter(*this, Getter);
515 Вызывает ProtectedRegisterAttribute(Widget, InAttributeType, MoveTemp(Wrapper))
516 Если (EnumHasAllFlags(Actions, ESlateAttributeBindAction::Initialize))
518   Вызывает ProtectedUpdateNow(Widget, InAttributeType)
```

<a id="sym-1571889"></a>

## SlateAttributePrivate::TSlateAttributeBase::ConstructWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 522 · function

```
void SlateAttributePrivate::TSlateAttributeBase::ConstructWrapper(ContainerType & Widget,FGetter && Getter,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 522–530

```
524 Объявляет — TUniquePtr<ISlateAttributeGetter> Wrapper = MakeUniqueGetter(*this, MoveTemp(Getter));
525 Вызывает ProtectedRegisterAttribute(Widget, InAttributeType, MoveTemp(Wrapper))
526 Если (EnumHasAllFlags(Actions, ESlateAttributeBindAction::Initialize))
528   Вызывает ProtectedUpdateNow(Widget, InAttributeType)
```

<a id="sym-1571890"></a>

## SlateAttributePrivate::TSlateAttributeBase::AssignBinding

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 532 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::AssignBinding(ContainerType & Widget,const FGetter & Getter,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 532–541

```
534 Объявляет — const FDelegateHandle PreviousGetterHandle = ProtectedFindGetterHandle(Widget, InAttributeType);
535 Если (PreviousGetterHandle != Getter.GetHandle())
537   Вызывает ConstructWrapper(Widget, Getter, Actions)
538   Возвращает true
540 Возвращает false
```

<a id="sym-1571891"></a>

## SlateAttributePrivate::TSlateAttributeBase::AssignBinding

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 543 · function

```
bool SlateAttributePrivate::TSlateAttributeBase::AssignBinding(ContainerType & Widget,FGetter && Getter,ESlateAttributeBindAction Actions=UE_SLATE_WITH_ATTRIBUTE_DEFAULT_INITIALIZATION_ACTION)
```

AST · строки 543–552

```
545 Объявляет — const FDelegateHandle PreviousGetterHandle = ProtectedFindGetterHandle(Widget, InAttributeType);
546 Если (PreviousGetterHandle != Getter.GetHandle())
548   Вызывает ConstructWrapper(Widget, MoveTemp(Getter), Actions)
549   Возвращает true
551 Возвращает false
```

<a id="sym-1571892"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 563 · prototype

```
SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper()
```

Явное объявление · строки 563–563

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571893"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 564 · prototype

```
SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper(const FSlateAttributeGetterWrapper &)
```

Явное объявление · строки 564–564

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571894"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 565 · prototype

```
FSlateAttributeGetterWrapper & SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::operator =(const FSlateAttributeGetterWrapper &)
```

Явное объявление · строки 565–565

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571895"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::~FSlateAttributeGetterWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 566 · prototype

```
SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::~FSlateAttributeGetterWrapper()
```

Явное объявление · строки 566–566

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571896"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 569 · function

```
SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper(SlateAttributeType & InOwningAttribute,const FGetter & InGetterDelegate)
```

AST · строки 569–573

```
570 Инициализирует — : Getter(InGetterDelegate) , Attribute(&InOwningAttribute)
572 Пустое тело функции.
```

<a id="sym-1571897"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 574 · function

```
SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::FSlateAttributeGetterWrapper(SlateAttributeType & InOwningAttribute,FGetter && InGetterDelegate)
```

AST · строки 574–578

```
575 Инициализирует — : Getter(MoveTemp(InGetterDelegate)) , Attribute(&InOwningAttribute)
577 Пустое тело функции.
```

<a id="sym-1571898"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::UpdateAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 580 · function

```
FUpdateAttributeResult SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::UpdateAttribute(const SWidget & Widget)
```

AST · строки 580–595

```
582 Если (Getter.IsBound())
584   Объявляет — ObjectType NewValue = Getter.Execute();
586   Объявляет — const bool bIsIdentical = Attribute->IdenticalTo(Widget, Attribute->Value, NewValue);
587   Если (!bIsIdentical)
590     Записывает в Attribute->Value значение MoveTemp(NewValue)
591     Возвращает Attribute->GetInvalidationReason(Widget)
594 Возвращает FUpdateAttributeResult()
```

<a id="sym-1571899"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 597 · function

```
const FSlateAttributeBase & SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetAttribute() const
```

Границы Ctags · строки 597–600

```
599 Возвращает *Attribute
```

<a id="sym-1571900"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::SetAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 602 · function

```
void SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::SetAttribute(FSlateAttributeBase & InBase)
```

AST · строки 602–605

```
604 Записывает в Attribute значение &static_cast<SlateAttributeType&>(InBase)
```

<a id="sym-1571901"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetDelegateHandle

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 607 · function

```
FDelegateHandle SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetDelegateHandle() const
```

Возвращает результат Getter.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает Getter.GetHandle()
```

<a id="sym-1571902"></a>

## SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetDelegate

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 612 · function

```
const FGetter & SlateAttributePrivate::TSlateAttributeBase::FSlateAttributeGetterWrapper::GetDelegate() const
```

Границы Ctags · строки 612–615

```
614 Возвращает Getter
```

<a id="sym-1571903"></a>

## SlateAttributePrivate::TSlateAttributeBase::MakeUniqueGetter

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 625 · function

```
TUniquePtr<ISlateAttributeGetter> SlateAttributePrivate::TSlateAttributeBase::MakeUniqueGetter(TSlateAttributeBase & Attribute,const FGetter & Getter)
```

AST · строки 625–628

```
627 Возвращает MakeUnique<FSlateAttributeGetterWrapper<TSlateAttributeBase>>(Attribute, Getter)
```

<a id="sym-1571904"></a>

## SlateAttributePrivate::TSlateAttributeBase::MakeUniqueGetter

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 630 · function

```
TUniquePtr<ISlateAttributeGetter> SlateAttributePrivate::TSlateAttributeBase::MakeUniqueGetter(TSlateAttributeBase & Attribute,FGetter && Getter)
```

AST · строки 630–633

```
632 Возвращает MakeUnique<FSlateAttributeGetterWrapper<TSlateAttributeBase>>(Attribute, MoveTemp(Getter))
```

<a id="sym-1571905"></a>

## SlateAttributePrivate::TSlateAttributeBase::Debug_SetOwningWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeBase.inl, строка 640 · function

```
void SlateAttributePrivate::TSlateAttributeBase::Debug_SetOwningWidget(SWidget * InWidget)
```

Выполняет присваивание Debug_OwningWidget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 640–643

```
642 Записывает в Debug_OwningWidget значение InWidget
```

<a id="sym-1571906"></a>

## SlateAttributePrivate::TSlateContainedAttribute::VerifyAttributeAddress

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 24 · function

```
void SlateAttributePrivate::TSlateContainedAttribute::VerifyAttributeAddress(const ContainerType & Container,const TSlateContainedAttribute & Self)
```

AST · строки 24–29

```
26 Вызывает checkf((UPTRINT)&Self >= (UPTRINT)&Container && (UPTRINT)&Self < (UPTRINT)&Container + sizeof(ContainerType), TEXT("Use TAttribute or TSlateManagedAttribute instead. See SlateAttribute.h for more info."))
28 Операция — static_assert(!Super::HasDefinedInvalidationReason, "Define the Invalidation Reason in SlateAttributeDescriptor.");
```

<a id="sym-1571907"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 39 · prototype

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute()
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571908"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 40 · prototype

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute(const TSlateContainedAttribute &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571909"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 41 · prototype

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute(TSlateContainedAttribute &&)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571910"></a>

## SlateAttributePrivate::TSlateContainedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 42 · prototype

```
TSlateContainedAttribute & SlateAttributePrivate::TSlateContainedAttribute::operator =(const TSlateContainedAttribute &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571911"></a>

## SlateAttributePrivate::TSlateContainedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 43 · prototype

```
TSlateContainedAttribute & SlateAttributePrivate::TSlateContainedAttribute::operator =(TSlateContainedAttribute &&)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571912"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 46 · function

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute(ContainerType & Container)
```

Передаёт управление VerifyAttributeAddress с аргументами Container, *this. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает VerifyAttributeAddress(Container, *this)
```

<a id="sym-1571913"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 52 · function

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute(ContainerType & Container,const ObjectType & InValue)
```

AST · строки 52–56

```
53 Инициализирует — : Super(InValue)
55 Вызывает VerifyAttributeAddress(Container, *this)
```

<a id="sym-1571914"></a>

## SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeContained.inl, строка 59 · function

```
SlateAttributePrivate::TSlateContainedAttribute::TSlateContainedAttribute(ContainerType & Container,ObjectType && InValue)
```

AST · строки 59–63

```
60 Инициализирует — : Super(MoveTemp(InValue))
62 Вызывает VerifyAttributeAddress(Container, *this)
```

<a id="sym-1571915"></a>

## SlateAttributePrivate::FSlateAttributeNoInvalidationReason::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 21 · function

```
EInvalidateWidgetReason SlateAttributePrivate::FSlateAttributeNoInvalidationReason::GetInvalidationReason(const SWidget &)
```

AST · строки 21–21

```
21 Возвращает EInvalidateWidgetReason::None
```

<a id="sym-1571916"></a>

## SlateAttributePrivate::ISlateAttributeContainer::GetContainerWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 45 · prototype

```
SWidget & SlateAttributePrivate::ISlateAttributeContainer::GetContainerWidget() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571917"></a>

## SlateAttributePrivate::ISlateAttributeContainer::GetContainerName

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 46 · prototype

```
FName SlateAttributePrivate::ISlateAttributeContainer::GetContainerName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571918"></a>

## SlateAttributePrivate::ISlateAttributeContainer::GetContainerSortOrder

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 47 · prototype

```
uint32 SlateAttributePrivate::ISlateAttributeContainer::GetContainerSortOrder() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571919"></a>

## SlateAttributePrivate::ISlateAttributeContainer::RemoveContainerWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 50 · prototype

```
void SlateAttributePrivate::ISlateAttributeContainer::RemoveContainerWidget(SWidget & Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567952)

<a id="sym-1571920"></a>

## SlateAttributePrivate::ISlateAttributeContainer::UpdateContainerSortOrder

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 51 · prototype

```
void SlateAttributePrivate::ISlateAttributeContainer::UpdateContainerSortOrder(SWidget & Widget)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567953)

<a id="sym-1571921"></a>

## SlateAttributePrivate::ISlateAttributeGetter::FUpdateAttributeResult::FUpdateAttributeResult

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 61 · function

```
SlateAttributePrivate::ISlateAttributeGetter::FUpdateAttributeResult::FUpdateAttributeResult(EInvalidateWidgetReason InInvalidationReason)
```

AST · строки 61–64

```
62 Инициализирует — : InvalidationReason(InInvalidationReason) , bInvalidationRequested(true)
64 Пустое тело функции.
```

<a id="sym-1571922"></a>

## SlateAttributePrivate::ISlateAttributeGetter::FUpdateAttributeResult::FUpdateAttributeResult

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 65 · function

```
SlateAttributePrivate::ISlateAttributeGetter::FUpdateAttributeResult::FUpdateAttributeResult()
```

AST · строки 65–68

```
66 Инициализирует — : InvalidationReason(EInvalidateWidgetReason::None) , bInvalidationRequested(false)
68 Пустое тело функции.
```

<a id="sym-1571923"></a>

## SlateAttributePrivate::ISlateAttributeGetter::UpdateAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 74 · prototype

```
FUpdateAttributeResult SlateAttributePrivate::ISlateAttributeGetter::UpdateAttribute(const SWidget & Widget)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571924"></a>

## SlateAttributePrivate::ISlateAttributeGetter::GetAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 75 · prototype

```
const FSlateAttributeBase & SlateAttributePrivate::ISlateAttributeGetter::GetAttribute() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571925"></a>

## SlateAttributePrivate::ISlateAttributeGetter::SetAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 76 · prototype

```
void SlateAttributePrivate::ISlateAttributeGetter::SetAttribute(FSlateAttributeBase &)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571926"></a>

## SlateAttributePrivate::ISlateAttributeGetter::GetDelegateHandle

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 77 · prototype

```
FDelegateHandle SlateAttributePrivate::ISlateAttributeGetter::GetDelegateHandle() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1571927"></a>

## SlateAttributePrivate::ISlateAttributeGetter::~ISlateAttributeGetter

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 78 · prototype

```
SlateAttributePrivate::ISlateAttributeGetter::~ISlateAttributeGetter()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1571928"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedUnregisterAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 86 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedUnregisterAttribute(SWidget & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567956)

<a id="sym-1571929"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedRegisterAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 87 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedRegisterAttribute(SWidget & Widget,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567957)

<a id="sym-1571930"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedInvalidateWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 88 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedInvalidateWidget(SWidget & Widget,ESlateAttributeType AttributeType,EInvalidateWidgetReason InvalidationReason) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567958)

<a id="sym-1571931"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsBound

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 89 · prototype

```
bool SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsBound(const SWidget & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567960)

<a id="sym-1571932"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetter

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 90 · prototype

```
ISlateAttributeGetter * SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetter(const SWidget & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567962)

<a id="sym-1571933"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetterHandle

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 91 · prototype

```
FDelegateHandle SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetterHandle(const SWidget & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567964)

<a id="sym-1571934"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedUpdateNow

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 92 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedUpdateNow(SWidget & Widget,ESlateAttributeType AttributeType)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567966)

<a id="sym-1571935"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsWidgetInDestructionPath

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 95 · prototype

```
bool SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsWidgetInDestructionPath(SWidget * Widget) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567954)

Комментарий исходника

```
~ For Member
```

<a id="sym-1571936"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsImplemented

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 96 · prototype

```
bool SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsImplemented(const SWidget & Widget) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567955)

<a id="sym-1571937"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedMoveAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 99 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedMoveAttribute(SWidget & Widget,ESlateAttributeType AttributeType,const FSlateAttributeBase * Other)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567968)

Комментарий исходника

```
~ For Manage
```

<a id="sym-1571938"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedUnregisterAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 102 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedUnregisterAttribute(ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567969)

Комментарий исходника

```
~ For Contain
```

<a id="sym-1571939"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedRegisterAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 103 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedRegisterAttribute(ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType,TUniquePtr<ISlateAttributeGetter> && Wrapper)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567970)

<a id="sym-1571940"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedInvalidateWidget

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 104 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedInvalidateWidget(ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType,EInvalidateWidgetReason InvalidationReason) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567959)

<a id="sym-1571941"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsBound

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 105 · prototype

```
bool SlateAttributePrivate::FSlateAttributeImpl::ProtectedIsBound(const ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567961)

<a id="sym-1571942"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetter

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 106 · prototype

```
ISlateAttributeGetter * SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetter(const ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567963)

<a id="sym-1571943"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetterHandle

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 107 · prototype

```
FDelegateHandle SlateAttributePrivate::FSlateAttributeImpl::ProtectedFindGetterHandle(const ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType) const
```

[Разбор связанной реализации](symbols-1568.md#sym-1567965)

<a id="sym-1571944"></a>

## SlateAttributePrivate::FSlateAttributeImpl::ProtectedUpdateNow

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeDefinition.inl, строка 108 · prototype

```
void SlateAttributePrivate::FSlateAttributeImpl::ProtectedUpdateNow(ISlateAttributeContainer & Widget,ESlateAttributeType AttributeType)
```

[Разбор связанной реализации](symbols-1568.md#sym-1567967)

<a id="sym-1571945"></a>

## SlateAttributePrivate::TSlateManagedAttribute::GetInvalidationReason

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 21 · function

```
EInvalidateWidgetReason SlateAttributePrivate::TSlateManagedAttribute::GetInvalidationReason(const SWidget & Widget)
```

Возвращает результат Super::GetInvalidationReason с аргументами Widget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает Super::GetInvalidationReason(Widget)
```

<a id="sym-1571946"></a>

## SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 22 · function

```
bool SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo(const SWidget & Widget,const ObjectType & Lhs,const ObjectType & Rhs)
```

Возвращает результат Super::IdenticalTo с аргументами Widget, Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Super::IdenticalTo(Widget, Lhs, Rhs)
```

<a id="sym-1571947"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 25 · prototype

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571948"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 26 · prototype

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(const TSlateManagedAttribute &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571949"></a>

## SlateAttributePrivate::TSlateManagedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 27 · prototype

```
TSlateManagedAttribute & SlateAttributePrivate::TSlateManagedAttribute::operator =(const TSlateManagedAttribute &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571950"></a>

## SlateAttributePrivate::TSlateManagedAttribute::~TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 29 · function

```
SlateAttributePrivate::TSlateManagedAttribute::~TSlateManagedAttribute()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Unbind()
```

<a id="sym-1571951"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 34 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSlateManagedAttribute && Other)
```

AST · строки 34–42

```
35 Инициализирует — : Super(MoveTemp(Other)) , ManagedWidget(MoveTemp(Other.ManagedWidget))
38 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
40   Вызывает FSlateAttributeImpl::ProtectedMoveAttribute(*Pin.Get(), ESlateAttributeType::Managed, &Other)
```

<a id="sym-1571952"></a>

## SlateAttributePrivate::TSlateManagedAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 44 · function

```
TSlateManagedAttribute & SlateAttributePrivate::TSlateManagedAttribute::operator =(TSlateManagedAttribute && Other)
```

Границы Ctags · строки 44–54

```
46 Вызывает Super::operator=(MoveTemp(Other))
47 Записывает в ManagedWidget значение MoveTemp(Other.ManagedWidget)
49 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
51   Вызывает FSlateAttributeImpl::ProtectedMoveAttribute(*Pin.Get(), ESlateAttributeType::Managed, &Other)
53 Возвращает *this
```

<a id="sym-1571953"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 56 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget)
```

AST · строки 56–59

```
57 Инициализирует — : Super(Widget.Get()) , ManagedWidget(Widget)
59 Пустое тело функции.
```

<a id="sym-1571954"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 61 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,const ObjectType & InValue)
```

AST · строки 61–65

```
62 Инициализирует — : Super(Widget.Get(), InValue) , ManagedWidget(Widget)
64 Пустое тело функции.
```

<a id="sym-1571955"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 67 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,ObjectType && InValue)
```

AST · строки 67–71

```
68 Инициализирует — : Super(Widget.Get(), MoveTemp(InValue)) , ManagedWidget(Widget)
70 Пустое тело функции.
```

<a id="sym-1571956"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 73 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,const FGetter & Getter,const ObjectType & InitialValue)
```

AST · строки 73–77

```
74 Инициализирует — : Super(Widget.Get(), Getter, InitialValue) , ManagedWidget(Widget)
76 Пустое тело функции.
```

<a id="sym-1571957"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 79 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,const FGetter & Getter,ObjectType && InitialValue)
```

AST · строки 79–83

```
80 Инициализирует — : Super(Widget.Get(), Getter, MoveTemp(InitialValue)) , ManagedWidget(Widget)
82 Пустое тело функции.
```

<a id="sym-1571958"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 85 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,FGetter && Getter,const ObjectType & InitialValue)
```

AST · строки 85–89

```
86 Инициализирует — : Super(Widget.Get(), MoveTemp(Getter), InitialValue) , ManagedWidget(Widget)
88 Пустое тело функции.
```

<a id="sym-1571959"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 91 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,FGetter && Getter,ObjectType && InitialValue)
```

AST · строки 91–95

```
92 Инициализирует — : Super(Widget.Get(), MoveTemp(Getter), MoveTemp(InitialValue)) , ManagedWidget(Widget)
94 Пустое тело функции.
```

<a id="sym-1571960"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 97 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,const TAttribute<ObjectType> & Attribute,const ObjectType & InitialValue)
```

AST · строки 97–101

```
98 Инициализирует — : Super(Widget.Get(), Attribute, InitialValue) , ManagedWidget(Widget)
100 Пустое тело функции.
```

<a id="sym-1571961"></a>

## SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 103 · function

```
SlateAttributePrivate::TSlateManagedAttribute::TSlateManagedAttribute(TSharedRef<SWidget> Widget,TAttribute<ObjectType> && Attribute,ObjectType && InitialValue)
```

AST · строки 103–107

```
104 Инициализирует — : Super(Widget.Get(), MoveTemp(Attribute), MoveTemp(InitialValue)) , ManagedWidget(Widget)
106 Пустое тело функции.
```

<a id="sym-1571962"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Get

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 110 · function

```
const ObjectType & SlateAttributePrivate::TSlateManagedAttribute::Get() const
```

Возвращает результат Super::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–113

```
112 Возвращает Super::Get()
```

<a id="sym-1571963"></a>

## SlateAttributePrivate::TSlateManagedAttribute::UpdateNow

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 115 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::UpdateNow()
```

AST · строки 115–121

```
117 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
119   Вызывает Super::UpdateNow(*Pin.Get())
```

<a id="sym-1571964"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Set

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 124 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Set(const ObjectType & NewValue)
```

AST · строки 124–130

```
126 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
128   Вызывает Super::Set(*Pin.Get(), NewValue)
```

<a id="sym-1571965"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Set

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 132 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Set(ObjectType && NewValue)
```

AST · строки 132–138

```
134 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
136   Вызывает Super::Set(*Pin.Get(), MoveTemp(NewValue))
```

<a id="sym-1571966"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Bind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 140 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Bind(const FGetter & Getter)
```

AST · строки 140–146

```
142 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
144   Вызывает Super::Bind(*Pin.Get(), Getter)
```

<a id="sym-1571967"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Bind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 148 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Bind(FGetter && Getter)
```

AST · строки 148–154

```
150 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
152   Вызывает Super::Bind(*Pin.Get(), MoveTemp(Getter))
```

<a id="sym-1571968"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 156 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(const TAttribute<ObjectType> & OtherAttribute)
```

AST · строки 156–162

```
158 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
160   Вызывает Super::Assign(*Pin.Get(), OtherAttribute)
```

<a id="sym-1571969"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 164 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(TAttribute<ObjectType> && OtherAttribute)
```

AST · строки 164–170

```
166 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
168   Вызывает Super::Assign(*Pin.Get(), MoveTemp(OtherAttribute))
```

<a id="sym-1571970"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 172 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(const TAttribute<ObjectType> & OtherAttribute,const ObjectType & DefaultValue)
```

AST · строки 172–178

```
174 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
176   Вызывает Super::Assign(*Pin.Get(), OtherAttribute, DefaultValue)
```

<a id="sym-1571971"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 180 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(const TAttribute<ObjectType> & OtherAttribute,ObjectType && DefaultValue)
```

AST · строки 180–186

```
182 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
184   Вызывает Super::Assign(*Pin.Get(), OtherAttribute, MoveTemp(DefaultValue))
```

<a id="sym-1571972"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 188 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(TAttribute<ObjectType> && OtherAttribute,const ObjectType & DefaultValue)
```

AST · строки 188–194

```
190 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
192   Вызывает Super::Assign(*Pin.Get(), MoveTemp(OtherAttribute), DefaultValue)
```

<a id="sym-1571973"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Assign

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 196 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Assign(TAttribute<ObjectType> && OtherAttribute,ObjectType && DefaultValue)
```

AST · строки 196–202

```
198 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
200   Вызывает Super::Assign(*Pin.Get(), MoveTemp(OtherAttribute), MoveTemp(DefaultValue))
```

<a id="sym-1571974"></a>

## SlateAttributePrivate::TSlateManagedAttribute::Unbind

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 204 · function

```
void SlateAttributePrivate::TSlateManagedAttribute::Unbind()
```

AST · строки 204–210

```
206 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
208   Вызывает Super::Unbind(*Pin.Get())
```

<a id="sym-1571975"></a>

## SlateAttributePrivate::TSlateManagedAttribute::IsBound

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 213 · function

```
bool SlateAttributePrivate::TSlateManagedAttribute::IsBound() const
```

AST · строки 213–220

```
215 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
217   Возвращает Super::IsBound(*Pin.Get())
219 Возвращает false
```

<a id="sym-1571976"></a>

## SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 222 · function

```
bool SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo(const TSlateManagedAttribute & Other) const
```

AST · строки 222–229

```
224 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
226   Возвращает Super::IdenticalTo(*Pin.Get(), Other)
228 Возвращает false
```

<a id="sym-1571977"></a>

## SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeManaged.inl, строка 231 · function

```
bool SlateAttributePrivate::TSlateManagedAttribute::IdenticalTo(const TAttribute<ObjectType> & Other) const
```

AST · строки 231–238

```
233 Если (TSharedPtr<SWidget> Pin = ManagedWidget.Pin())
235   Возвращает Super::IdenticalTo(*Pin.Get(), Other)
237 Возвращает false
```

<a id="sym-1571978"></a>

## SlateAttributePrivate::TSlateMemberAttribute::VerifyAttributeAddress

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 18 · function

```
void SlateAttributePrivate::TSlateMemberAttribute::VerifyAttributeAddress(const WidgetType & Widget,const TSlateMemberAttribute & Self)
```

AST с фрагментами · строки 18–26

```
20 Вызывает checkf((UPTRINT)&Self >= (UPTRINT)&Widget && (UPTRINT)&Self < (UPTRINT)&Widget + sizeof(WidgetType), TEXT("Use TAttribute or TSlateManagedAttribute instead. See SlateAttribute.h for more info."))
22 Вызывает ensureAlwaysMsgf((Super::HasDefinedInvalidationReason || Self.ProtectedIsImplemented(Widget)), TEXT("The TSlateAttribute could not be found in the SlateAttributeDescriptor.\n") TEXT("Use the SLATE_DECLARE_WIDGET and add the attribute in PrivateRegisterAttributes,\n") TEXT("Or use TSlateAttribute with a valid Invalidation Reason instead."))
```

<a id="sym-1571979"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 36 · prototype

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571980"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 37 · prototype

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute(const TSlateMemberAttribute &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571981"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 38 · prototype

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute(TSlateMemberAttribute &&)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571982"></a>

## SlateAttributePrivate::TSlateMemberAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 39 · prototype

```
TSlateMemberAttribute & SlateAttributePrivate::TSlateMemberAttribute::operator =(const TSlateMemberAttribute &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571983"></a>

## SlateAttributePrivate::TSlateMemberAttribute::operator =

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 40 · prototype

```
TSlateMemberAttribute & SlateAttributePrivate::TSlateMemberAttribute::operator =(TSlateMemberAttribute &&)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1571984"></a>

## SlateAttributePrivate::TSlateMemberAttribute::operator new

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 41 · prototype

```
void * SlateAttributePrivate::TSlateMemberAttribute::operator new(size_t)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571985"></a>

## SlateAttributePrivate::TSlateMemberAttribute::operator new[]

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 42 · prototype

```
void * SlateAttributePrivate::TSlateMemberAttribute::operator new[](size_t)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1571986"></a>

## SlateAttributePrivate::TSlateMemberAttribute::~TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 45 · function

```
SlateAttributePrivate::TSlateMemberAttribute::~TSlateMemberAttribute()
```

AST · строки 45–54

```
53 Вызывает checkf(Super::ProtectedIsWidgetInDestructionPath(Super::Debug_OwningWidget), TEXT("The Owning widget should be invalid."))
```

<a id="sym-1571987"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 58 · function

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute(WidgetType & Widget)
```

AST · строки 58–62

```
59 Инициализирует — : Super(Widget)
61 Вызывает VerifyAttributeAddress(Widget, *this)
```

<a id="sym-1571988"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 65 · function

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute(WidgetType & Widget,const ObjectType & InValue)
```

AST · строки 65–69

```
66 Инициализирует — : Super(Widget, InValue)
68 Вызывает VerifyAttributeAddress(Widget, *this)
```

<a id="sym-1571989"></a>

## SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 72 · function

```
SlateAttributePrivate::TSlateMemberAttribute::TSlateMemberAttribute(WidgetType & Widget,ObjectType && InValue)
```

AST · строки 72–76

```
73 Инициализирует — : Super(Widget, MoveTemp(InValue))
75 Вызывает VerifyAttributeAddress(Widget, *this)
```

<a id="sym-1571990"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::VerifyAttributeAddress

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 96 · function

```
void SlateAttributePrivate::TSlateMemberAttributeRef::VerifyAttributeAddress(const WidgetType & InWidget,const AttributeMemberType & InAttribute)
```

AST · строки 96–101

```
98 Вызывает checkf((UPTRINT)&InAttribute >= (UPTRINT)&InWidget && (UPTRINT)&InAttribute < (UPTRINT)&InWidget + sizeof(WidgetType), TEXT("The attribute is not a member of the widget."))
100 Вызывает InAttribute.VerifyOwningWidget(InWidget)
```

<a id="sym-1571991"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::TSlateMemberAttributeRef

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 106 · function

```
SlateAttributePrivate::TSlateMemberAttributeRef::TSlateMemberAttributeRef(const TSharedRef<WidgetType> & InOwner,const AttributeMemberType & InAttribute)
```

AST · строки 106–111

```
107 Инициализирует — : Owner(InOwner) , Attribute(InAttribute)
110 Вызывает VerifyAttributeAddress(InOwner.Get(), InAttribute)
```

<a id="sym-1571992"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::TSlateMemberAttributeRef

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 114 · function

```
SlateAttributePrivate::TSlateMemberAttributeRef::TSlateMemberAttributeRef(ESlateMemberAttributeRefNoCheckParam,const TSharedRef<SWidget> & InOwner,const AttributeMemberType & InAttribute)
```

AST · строки 114–118

```
115 Инициализирует — : Owner(InOwner) , Attribute(InAttribute)
117 Пустое тело функции.
```

<a id="sym-1571993"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::IsValid

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 122 · function

```
bool SlateAttributePrivate::TSlateMemberAttributeRef::IsValid() const
```

Возвращает результат Owner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Owner.IsValid()
```

<a id="sym-1571994"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::Get

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 128 · function

```
const ObjectType & SlateAttributePrivate::TSlateMemberAttributeRef::Get() const
```

Границы Ctags · строки 128–137

```
130 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
132   Возвращает Attribute.Get()
134 Вызывает checkf(false, TEXT("It is an error to call GetValue() on an unset TSlateMemberAttributeRef. Please either check IsValid() or use Get(DefaultValue) instead."))
135 Объявляет — static ObjectType Tmp;
136 Возвращает Tmp
```

<a id="sym-1571995"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::Get

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 140 · function

```
const ObjectType & SlateAttributePrivate::TSlateMemberAttributeRef::Get(const ObjectType & DefaultValue) const
```

Границы Ctags · строки 140–147

```
142 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
144   Возвращает Attribute.Get()
146 Возвращает DefaultValue
```

<a id="sym-1571996"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::UpdateValue

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 150 · function

```
void SlateAttributePrivate::TSlateMemberAttributeRef::UpdateValue()
```

AST · строки 150–156

```
152 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
154   Вызывает const_cast<AttributeMemberType&>(Attribute).UpdateNow(const_cast<SWidget&>(*Pin.Get()))
```

<a id="sym-1571997"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::UpdateAndGet

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 162 · function

```
const ObjectType & SlateAttributePrivate::TSlateMemberAttributeRef::UpdateAndGet()
```

Границы Ctags · строки 162–170

```
164 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
166   Вызывает const_cast<AttributeMemberType&>(Attribute)->UpdateNow(const_cast<SWidget&>(*Pin.Get()))
167   Возвращает Attribute.Get()
169 Вызывает checkf(false, TEXT("It is an error to call GetValue() on an unset TSlateMemberAttributeRef. Please either check IsValid() or use Get(DefaultValue) instead."))
```

<a id="sym-1571998"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::UpdateAndGet

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 176 · function

```
const ObjectType & SlateAttributePrivate::TSlateMemberAttributeRef::UpdateAndGet(const ObjectType & DefaultValue)
```

Границы Ctags · строки 176–184

```
178 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
180   Вызывает const_cast<AttributeMemberType&>(Attribute)->UpdateNow(const_cast<SWidget&>(*Pin.Get()))
181   Возвращает Attribute.Get()
183 Возвращает DefaultValue
```

<a id="sym-1571999"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::ToAttribute

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 187 · function

```
TAttribute<ObjectType> SlateAttributePrivate::TSlateMemberAttributeRef::ToAttribute() const
```

AST · строки 187–194

```
189 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
191   Возвращает Attribute.ToAttribute(*Pin.Get())
193 Возвращает TAttribute<ObjectType>()
```

<a id="sym-1572000"></a>

## SlateAttributePrivate::TSlateMemberAttributeRef::IsBound

Source/Runtime/SlateCore/Public/Types/Attributes/SlateAttributeMember.inl, строка 197 · function

```
bool SlateAttributePrivate::TSlateMemberAttributeRef::IsBound() const
```

AST · строки 197–204

```
199 Если (TSharedPtr<const SWidget> Pin = Owner.Pin())
201   Возвращает Attribute.IsBound(*Pin.Get())
203 Возвращает false
```

