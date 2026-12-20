# Записи 1368001–1369000

[По модулям](README.md) · [Предыдущий том](symbols-1368.md) · [Следующий том](symbols-1370.md)

<a id="sym-1368001"></a>

## FCanvasTextItem::FCanvasTextItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 514 · prototype

```
FCanvasTextItem::FCanvasTextItem(const FVector2D & InPosition,const FText & InText,const FSlateFontInfo & InFontInfo,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359503)

Комментарий исходника

```
Constructor

@param	InPosition		Draw position.
@param	InText			String to draw.
@param	InFontInfo		Font info to draw with.
@param	InColor			Color to draw the text with.
```

<a id="sym-1368002"></a>

## FCanvasTextItem::~FCanvasTextItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 516 · prototype

```
FCanvasTextItem::~FCanvasTextItem()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359504)

<a id="sym-1368003"></a>

## FCanvasTextItem::HasValidText

Source/Runtime/Engine/Public/CanvasItem.h, строка 524 · prototype

```
bool FCanvasTextItem::HasValidText() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359505)

Комментарий исходника

```
~ Begin FCanvasTextItemBase interface
```

<a id="sym-1368004"></a>

## FCanvasTextItem::GetTextSize

Source/Runtime/Engine/Public/CanvasItem.h, строка 525 · prototype

```
FVector2D FCanvasTextItem::GetTextSize(float DPIScale) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359506)

<a id="sym-1368005"></a>

## FCanvasTextItem::DrawStringInternal

Source/Runtime/Engine/Public/CanvasItem.h, строка 526 · prototype

```
void FCanvasTextItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359507)

<a id="sym-1368006"></a>

## FCanvasTextItem::DrawStringInternal_OfflineCache

Source/Runtime/Engine/Public/CanvasItem.h, строка 534 · prototype

```
void FCanvasTextItem::DrawStringInternal_OfflineCache(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359508)

Комментарий исходника

```
Internal string draw.

In a method to make it simpler to do effects like shadow, outline
```

<a id="sym-1368007"></a>

## FCanvasTextItem::DrawStringInternal_RuntimeCache

Source/Runtime/Engine/Public/CanvasItem.h, строка 535 · prototype

```
void FCanvasTextItem::DrawStringInternal_RuntimeCache(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359509)

<a id="sym-1368008"></a>

## FCanvasTextStringViewItem::FCanvasTextStringViewItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 556 · function

```
FCanvasTextStringViewItem::FCanvasTextStringViewItem(const FVector2D & InPosition,FStringView InText,const UFont * InFont,const FLinearColor & InColor)
```

AST · строки 556–560

```
557 Инициализирует — : FCanvasSimpleTextItem(InPosition, InFont, InColor) , Text(InText)
559 Пустое тело функции.
```

<a id="sym-1368009"></a>

## FCanvasTextStringViewItem::FCanvasTextStringViewItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 570 · function

```
FCanvasTextStringViewItem::FCanvasTextStringViewItem(const FVector2D & InPosition,FStringView InText,const FSlateFontInfo & InFontInfo,const FLinearColor & InColor)
```

AST · строки 570–574

```
571 Инициализирует — : FCanvasSimpleTextItem(InPosition, InFontInfo, InColor) , Text(InText)
573 Пустое тело функции.
```

<a id="sym-1368010"></a>

## FCanvasTextStringViewItem::~FCanvasTextStringViewItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 576 · prototype

```
FCanvasTextStringViewItem::~FCanvasTextStringViewItem()
```

Явное объявление · строки 576–576

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368011"></a>

## FCanvasTextStringViewItem::HasValidText

Source/Runtime/Engine/Public/CanvasItem.h, строка 584 · prototype

```
bool FCanvasTextStringViewItem::HasValidText() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359510)

Комментарий исходника

```
~ Begin FCanvasTextItemBase interface
```

<a id="sym-1368012"></a>

## FCanvasTextStringViewItem::GetTextSize

Source/Runtime/Engine/Public/CanvasItem.h, строка 585 · prototype

```
FVector2D FCanvasTextStringViewItem::GetTextSize(float DPIScale) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359511)

<a id="sym-1368013"></a>

## FCanvasTextStringViewItem::DrawStringInternal

Source/Runtime/Engine/Public/CanvasItem.h, строка 586 · prototype

```
void FCanvasTextStringViewItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359512)

<a id="sym-1368014"></a>

## FCanvasShapedTextItem::FCanvasShapedTextItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 602 · function

```
FCanvasShapedTextItem::FCanvasShapedTextItem(const FVector2D & InPosition,FShapedGlyphSequenceRef InShapedGlyphSequence,const FLinearColor & InColor)
```

AST · строки 602–607

```
603 Инициализирует — : FCanvasTextItemBase( InPosition, InColor ) , ShapedGlyphSequence( InShapedGlyphSequence )
606 Записывает в BlendMode значение SE_BLEND_TranslucentAlphaOnly
```

<a id="sym-1368015"></a>

## FCanvasShapedTextItem::HasValidText

Source/Runtime/Engine/Public/CanvasItem.h, строка 615 · prototype

```
bool FCanvasShapedTextItem::HasValidText() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359513)

Комментарий исходника

```
~ Begin FCanvasTextItemBase interface
```

<a id="sym-1368016"></a>

## FCanvasShapedTextItem::GetTextBlendMode

Source/Runtime/Engine/Public/CanvasItem.h, строка 616 · prototype

```
ESimpleElementBlendMode FCanvasShapedTextItem::GetTextBlendMode(const bool bHasShadow) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359514)

<a id="sym-1368017"></a>

## FCanvasShapedTextItem::GetTextSize

Source/Runtime/Engine/Public/CanvasItem.h, строка 617 · prototype

```
FVector2D FCanvasShapedTextItem::GetTextSize(float DPIScale) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359515)

<a id="sym-1368018"></a>

## FCanvasShapedTextItem::DrawStringInternal

Source/Runtime/Engine/Public/CanvasItem.h, строка 618 · prototype

```
void FCanvasShapedTextItem::DrawStringInternal(FCanvas * InCanvas,const FVector2D & DrawPos,const FLinearColor & DrawColor,TArrayView<FTextEffect> TextEffects)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359516)

<a id="sym-1368019"></a>

## FCanvasLineItem::FCanvasLineItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 627 · function

```
FCanvasLineItem::FCanvasLineItem()
```

AST · строки 627–637

```
628 Инициализирует — : FCanvasItem( FVector2D::ZeroVector ) , LineThickness( 0.0f )
631 Записывает в Origin.X значение 0.0f
632 Записывает в Origin.Y значение 0.0f
633 Записывает в Origin.Z значение 0.0f
634 Записывает в EndPos.X значение 0.0f
635 Записывает в EndPos.Y значение 0.0f
636 Записывает в EndPos.Z значение 0.0f
```

<a id="sym-1368020"></a>

## FCanvasLineItem::FCanvasLineItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 644 · function

```
FCanvasLineItem::FCanvasLineItem(const FVector2D & InPosition,const FVector2D & InEndPos)
```

AST · строки 644–654

```
645 Инициализирует — : FCanvasItem( InPosition ) , LineThickness( 0.0f )
648 Записывает в Origin.X значение InPosition.X
649 Записывает в Origin.Y значение InPosition.Y
650 Записывает в Origin.Z значение 0.0f
651 Записывает в EndPos.X значение InEndPos.X
652 Записывает в EndPos.Y значение InEndPos.Y
653 Записывает в EndPos.Z значение 0.0f
```

<a id="sym-1368021"></a>

## FCanvasLineItem::FCanvasLineItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 662 · function

```
FCanvasLineItem::FCanvasLineItem(const FVector & InPosition,const FVector & InEndPos)
```

AST · строки 662–668

```
663 Инициализирует — : FCanvasItem( FVector2D( UE_REAL_TO_FLOAT(InPosition.X), UE_REAL_TO_FLOAT(InPosition.Y) ) ) , LineThickness( 0.0f )
666 Записывает в Origin значение InPosition
667 Записывает в EndPos значение InEndPos
```

<a id="sym-1368022"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 675 · prototype

```
void FCanvasLineItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359518)

Комментарий исходника

```
Draw line at the given coordinates.

@param	InCanvas		Canvas on which to draw
```

<a id="sym-1368023"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 683 · function

```
void FCanvasLineItem::Draw(FCanvas * InCanvas,const FVector2D & InPosition)
```

AST · строки 683–688

```
685 Записывает в Origin.X значение InPosition.X
686 Записывает в Origin.Y значение InPosition.Y
687 Вызывает Draw( InCanvas )
```

<a id="sym-1368024"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 696 · function

```
void FCanvasLineItem::Draw(FCanvas * InCanvas,const FVector2D & InStartPos,const FVector2D & InEndPos)
```

AST · строки 696–703

```
698 Записывает в Origin.X значение InStartPos.X
699 Записывает в Origin.Y значение InStartPos.Y
700 Записывает в EndPos.X значение InEndPos.X
701 Записывает в EndPos.Y значение InEndPos.Y
702 Вызывает Draw( InCanvas )
```

<a id="sym-1368025"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 711 · function

```
void FCanvasLineItem::Draw(FCanvas * InCanvas,float InX,float InY)
```

AST · строки 711–716

```
713 Записывает в Origin.X значение InX
714 Записывает в Origin.Y значение InY
715 Вызывает Draw( InCanvas )
```

<a id="sym-1368026"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 724 · function

```
void FCanvasLineItem::Draw(FCanvas * InCanvas,const FVector & InPosition)
```

AST · строки 724–728

```
726 Записывает в Origin значение InPosition
727 Вызывает Draw( InCanvas )
```

<a id="sym-1368027"></a>

## FCanvasLineItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 738 · function

```
void FCanvasLineItem::Draw(FCanvas * InCanvas,float X,float Y,float Z)
```

AST · строки 738–744

```
740 Записывает в Origin.X значение X
741 Записывает в Origin.Y значение Y
742 Записывает в Origin.Z значение Z
743 Вызывает Draw( InCanvas )
```

<a id="sym-1368028"></a>

## FCanvasLineItem::SetEndPos

Source/Runtime/Engine/Public/CanvasItem.h, строка 751 · function

```
void FCanvasLineItem::SetEndPos(const FVector2D & InEndPos)
```

AST · строки 751–755

```
753 Записывает в EndPos.X значение InEndPos.X
754 Записывает в EndPos.Y значение InEndPos.Y
```

<a id="sym-1368029"></a>

## FCanvasBoxItem::FCanvasBoxItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 770 · function

```
FCanvasBoxItem::FCanvasBoxItem(const FVector2D & InPosition,const FVector2D & InSize)
```

AST · строки 770–773

```
771 Инициализирует — : FCanvasItem( InPosition ) , Size( InSize ) , LineThickness( 0.0f )
773 Пустое тело функции.
```

<a id="sym-1368030"></a>

## FCanvasBoxItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 775 · prototype

```
void FCanvasBoxItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359519)

<a id="sym-1368031"></a>

## FCanvasBoxItem::SetupBox

Source/Runtime/Engine/Public/CanvasItem.h, строка 786 · prototype

```
void FCanvasBoxItem::SetupBox()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359520)

<a id="sym-1368032"></a>

## FCanvasDashedBoxItem::FCanvasDashedBoxItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 796 · function

```
FCanvasDashedBoxItem::FCanvasDashedBoxItem(const FVector2D & InPosition,const FVector2D & InSize)
```

AST · строки 796–802

```
797 Инициализирует — : FCanvasItem( InPosition ) , Size( InSize ) , DashThickness( 0.0f ) , DashLength( 1.0f ) , DashGap( 1.0f )
802 Пустое тело функции.
```

<a id="sym-1368033"></a>

## FCanvasDashedBoxItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 804 · prototype

```
void FCanvasDashedBoxItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359521)

<a id="sym-1368034"></a>

## FCanvasTriangleItem::FCanvasTriangleItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 833 · function

```
FCanvasTriangleItem::FCanvasTriangleItem(const FVector2D & InPointA,const FVector2D & InPointB,const FVector2D & InPointC,const FTexture * InTexture)
```

AST · строки 833–853

```
834 Инициализирует — : FCanvasItem( InPointA ) , Texture( InTexture ) , MaterialRenderProxy( nullptr ) , BatchedElementParameters( nullptr )
839 Объявляет — FCanvasUVTri SingleTri;
840 Записывает в SingleTri.V0_Pos значение InPointA
841 Записывает в SingleTri.V1_Pos значение InPointB
842 Записывает в SingleTri.V2_Pos значение InPointC
844 Записывает в SingleTri.V0_UV значение FVector2D::ZeroVector
845 Записывает в SingleTri.V1_UV значение FVector2D::ZeroVector
846 Записывает в SingleTri.V2_UV значение FVector2D::ZeroVector
848 Записывает в SingleTri.V0_Color значение FLinearColor::White
849 Записывает в SingleTri.V1_Color значение FLinearColor::White
850 Записывает в SingleTri.V2_Color значение FLinearColor::White
852 Вызывает TriangleList.Add( SingleTri )
```

<a id="sym-1368035"></a>

## FCanvasTriangleItem::FCanvasTriangleItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 866 · function

```
FCanvasTriangleItem::FCanvasTriangleItem(const FVector2D & InPointA,const FVector2D & InPointB,const FVector2D & InPointC,const FVector2D & InTexCoordPointA,const FVector2D & InTexCoordPointB,const FVector2D & InTexCoordPointC,const FTexture * InTexture)
```

AST · строки 866–885

```
867 Инициализирует — :FCanvasItem( InPointA ) , Texture( InTexture ) , MaterialRenderProxy( nullptr ) , BatchedElementParameters( nullptr )
872 Объявляет — FCanvasUVTri SingleTri;
873 Записывает в SingleTri.V0_Pos значение InPointA
874 Записывает в SingleTri.V1_Pos значение InPointB
875 Записывает в SingleTri.V2_Pos значение InPointC
877 Записывает в SingleTri.V0_UV значение InTexCoordPointA
878 Записывает в SingleTri.V1_UV значение InTexCoordPointB
879 Записывает в SingleTri.V2_UV значение InTexCoordPointC
881 Записывает в SingleTri.V0_Color значение FLinearColor::White
882 Записывает в SingleTri.V1_Color значение FLinearColor::White
883 Записывает в SingleTri.V2_Color значение FLinearColor::White
884 Вызывает TriangleList.Add( SingleTri )
```

<a id="sym-1368036"></a>

## FCanvasTriangleItem::FCanvasTriangleItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 893 · function

```
FCanvasTriangleItem::FCanvasTriangleItem(FCanvasUVTri InSingleTri,const FTexture * InTexture)
```

AST · строки 893–900

```
894 Инициализирует — :FCanvasItem( InSingleTri.V0_Pos ) , Texture( InTexture ) , MaterialRenderProxy( nullptr ) , BatchedElementParameters( nullptr )
899 Вызывает TriangleList.Add( InSingleTri )
```

<a id="sym-1368037"></a>

## FCanvasTriangleItem::FCanvasTriangleItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 908 · function

```
FCanvasTriangleItem::FCanvasTriangleItem(const TArray<FCanvasUVTri> & InTriangleList,const FTexture * InTexture)
```

AST · строки 908–918

```
909 Инициализирует — :FCanvasItem( FVector2D::ZeroVector ) , Texture( InTexture ) , MaterialRenderProxy( nullptr ) , BatchedElementParameters( nullptr )
914 Вызывает check( InTriangleList.Num() >= 1 )
916 Записывает в TriangleList значение InTriangleList
917 Записывает в Position значение TriangleList[ 0 ].V0_Pos
```

<a id="sym-1368038"></a>

## FCanvasTriangleItem::~FCanvasTriangleItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 920 · prototype

```
FCanvasTriangleItem::~FCanvasTriangleItem()
```

Явное объявление · строки 920–920

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368039"></a>

## FCanvasTriangleItem::SetPoints

Source/Runtime/Engine/Public/CanvasItem.h, строка 923 · function

```
void FCanvasTriangleItem::SetPoints(const FVector2D & InPointA,const FVector2D & InPointB,const FVector2D & InPointC)
```

AST · строки 923–929

```
925 Вызывает check( TriangleList.Num() != 0 )
926 Записывает в TriangleList[0].V0_Pos значение InPointA
927 Записывает в TriangleList[0].V1_Pos значение InPointB
928 Записывает в TriangleList[0].V2_Pos значение InPointC
```

<a id="sym-1368040"></a>

## FCanvasTriangleItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 931 · prototype

```
void FCanvasTriangleItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359522)

<a id="sym-1368041"></a>

## FCanvasTriangleItem::SetColor

Source/Runtime/Engine/Public/CanvasItem.h, строка 937 · prototype

```
void FCanvasTriangleItem::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359523)

Комментарий исходника

```
Set the Color of the item.
```

<a id="sym-1368042"></a>

## FCanvasNGonItem::FCanvasNGonItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 964 · function

```
FCanvasNGonItem::FCanvasNGonItem(const FVector2D & InPosition,const FVector2D & InRadius,int32 InNumSides,const FTexture * InTexture,const FLinearColor & InColor)
```

AST · строки 964–973

```
965 Инициализирует — : FCanvasItem( InPosition ) , TriListItem( nullptr ) , Texture( InTexture )
969 Записывает в Color значение InColor
970 Вызывает check( InNumSides >= 3 )
971 Вызывает TriangleList.SetNum( InNumSides )
972 Вызывает SetupPosition( InPosition, InRadius )
```

<a id="sym-1368043"></a>

## FCanvasNGonItem::FCanvasNGonItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 983 · prototype

```
FCanvasNGonItem::FCanvasNGonItem(const FVector2D & InPosition,const FVector2D & InRadius,int32 InNumSides,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359526)

Комментарий исходника

```
NGon item Several tris with a common central point with a fixed radius. 

@param	InPosition	List of triangles
@param	InNumSides	How many tris/sides the object has	
@param	InTexture	Texture to render
@param	InColor		Color to tint the texture with
```

<a id="sym-1368044"></a>

## FCanvasNGonItem::~FCanvasNGonItem

Source/Runtime/Engine/Public/CanvasItem.h, строка 985 · function

```
FCanvasNGonItem::~FCanvasNGonItem()
```

AST · строки 985–988

```
987 Операция — delete TriListItem
```

<a id="sym-1368045"></a>

## FCanvasNGonItem::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 989 · prototype

```
void FCanvasNGonItem::Draw(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359524)

<a id="sym-1368046"></a>

## FCanvasNGonItem::SetupPosition

Source/Runtime/Engine/Public/CanvasItem.h, строка 997 · function

```
void FCanvasNGonItem::SetupPosition(const FVector2D & InPosition,const FVector2D & InRadius)
```

AST · строки 997–1019

```
999 Если ( TriListItem )
1001   Операция — delete TriListItem
1004 Объявляет — float Angle = 0.0f;
1005 Объявляет — int32 NumSides = TriangleList.Num();
1006 Объявляет — FVector2D LastPoint = InPosition + FVector2D( InRadius.X*FMath::Cos(Angle), InRadius.Y*FMath::Sin(Angle) );
1007 Цикл — for(int32 i=1; i< NumSides+1; i++)
1009   Записывает в Angle значение (2 * (float)UE_PI) * (float)i/(float)NumSides
1010   Записывает в TriangleList[ i - 1 ].V0_Pos значение InPosition
1011   Записывает в TriangleList[ i - 1 ].V0_Color значение Color
1012   Записывает в TriangleList[ i - 1 ].V1_Pos значение LastPoint
1013   Записывает в TriangleList[ i - 1 ].V1_Color значение Color
1014   Записывает в LastPoint значение InPosition + FVector2D( InRadius.X*FMath::Cos(Angle), InRadius.Y*FMath::Sin(Angle) )
1015   Записывает в TriangleList[ i - 1 ].V2_Pos значение LastPoint
1016   Записывает в TriangleList[ i - 1 ].V2_Color значение Color
1018 Записывает в TriListItem значение new FCanvasTriangleItem( TriangleList, Texture )
```

<a id="sym-1368047"></a>

## FCanvasNGonItem::SetColor

Source/Runtime/Engine/Public/CanvasItem.h, строка 1022 · prototype

```
void FCanvasNGonItem::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359525)

Комментарий исходника

```
Set the Color of the item.
```

<a id="sym-1368048"></a>

## FCanvasItemTestbed::FCanvasItemTestbed

Source/Runtime/Engine/Public/CanvasItem.h, строка 1036 · prototype

```
FCanvasItemTestbed::FCanvasItemTestbed()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359477)

<a id="sym-1368049"></a>

## FCanvasItemTestbed::Draw

Source/Runtime/Engine/Public/CanvasItem.h, строка 1037 · prototype

```
void FCanvasItemTestbed::Draw(class FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359478)

<a id="sym-1368050"></a>

## FCanvasItemTestbed::LineVars::LineVars

Source/Runtime/Engine/Public/CanvasItem.h, строка 1040 · function

```
FCanvasItemTestbed::LineVars::LineVars()
```

AST · строки 1040–1048

```
1042 Записывает в LineStart значение FVector2D::ZeroVector
1043 Записывает в LineEnd значение FVector2D::ZeroVector
1044 Записывает в LineMove значение FVector2D::ZeroVector
1045 Записывает в LineMove2 значение FVector2D::ZeroVector
1046 Записывает в bTestSet значение false
1047 Записывает в Testangle значение 0.0f
```

<a id="sym-1368051"></a>

## FCanvasRenderContext::FCanvasRenderContext

Source/Runtime/Engine/Public/CanvasRender.h, строка 11 · prototype

```
FCanvasRenderContext::FCanvasRenderContext(FRDGBuilder & InGraphBuilder,const FRenderTarget * InRenderTarget,FIntRect InViewportRect,FIntRect InScissorRect,bool bScaledToRenderTarget,int16 InSliceIndex=-1)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359368)

<a id="sym-1368052"></a>

## FCanvasRenderContext::AddPass

Source/Runtime/Engine/Public/CanvasRender.h, строка 14 · function

```
void FCanvasRenderContext::AddPass(FRDGEventName && PassName,const ParameterStructType * PassParameters,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 14–28

```
16 Вызывает GraphBuilder.AddPass(Forward<FRDGEventName>(PassName), PassParameters, ERDGPassFlags::Raster, [LocalScissorRect = ScissorRect, LocalViewportRect = ViewportRect, LocalExecuteLambda = Forward<ExecuteLambdaType&&>(ExecuteLambda)](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(static_cast<float>(LocalViewportRect.Min.X), static_cast<float>(LocalViewportRect.Min.Y), 0.0f, static_cast<float>(LocalViewportRect.Max.X), static_cast<float>(LocalViewportRect.Max.Y), 1.0f); if (LocalScissorRect.Area() > 0) { RHICmdList.SetScissorRect(true, static_cast<uint32>(LocalScissorRect.Min.X), static_cast<uint32>(LocalScissorRect.Min.Y), static_cast<uint32>(LocalScissorRect.Max.X), static_cast<uint32>(LocalScissorRect.Max.Y)); } LocalExecuteLambda(RHICmdList); })
```

<a id="sym-1368053"></a>

## FCanvasRenderContext::AddPass::__anon5dd96c3d0102

Source/Runtime/Engine/Public/CanvasRender.h, строка 18 · function

```
FCanvasRenderContext::AddPass::__anon5dd96c3d0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 18–27

```
17 Захват лямбды — [LocalScissorRect = ScissorRect, LocalViewportRect = ViewportRect, LocalExecuteLambda = Forward<ExecuteLambdaType&&>(ExecuteLambda)]
19 Вызывает RHICmdList.SetViewport(static_cast<float>(LocalViewportRect.Min.X), static_cast<float>(LocalViewportRect.Min.Y), 0.0f, static_cast<float>(LocalViewportRect.Max.X), static_cast<float>(LocalViewportRect.Max.Y), 1.0f)
21 Если (LocalScissorRect.Area() > 0)
23   Вызывает RHICmdList.SetScissorRect(true, static_cast<uint32>(LocalScissorRect.Min.X), static_cast<uint32>(LocalScissorRect.Min.Y), static_cast<uint32>(LocalScissorRect.Max.X), static_cast<uint32>(LocalScissorRect.Max.Y))
26 Вызывает LocalExecuteLambda(RHICmdList)
```

<a id="sym-1368054"></a>

## FCanvasRenderContext::AddPass

Source/Runtime/Engine/Public/CanvasRender.h, строка 31 · function

```
void FCanvasRenderContext::AddPass(FRDGEventName && PassName,ExecuteLambdaType && ExecuteLambda)
```

AST · строки 31–36

```
33 Объявляет — FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
34 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(RenderTarget, ERenderTargetLoadAction::ELoad, /*MipIndex*/0, SliceIndex)
35 Вызывает AddPass(Forward<FRDGEventName&&>(PassName), PassParameters, Forward<ExecuteLambdaType&&>(ExecuteLambda))
```

<a id="sym-1368055"></a>

## FCanvasRenderContext::Alloc

Source/Runtime/Engine/Public/CanvasRender.h, строка 39 · function

```
T * FCanvasRenderContext::Alloc(TArgs &&...Args)
```

AST · строки 39–42

```
41 Возвращает GraphBuilder.AllocObject<T>(Forward<TArgs&&>(Args)...)
```

<a id="sym-1368056"></a>

## FCanvasRenderContext::DeferredRelease

Source/Runtime/Engine/Public/CanvasRender.h, строка 45 · function

```
void FCanvasRenderContext::DeferredRelease(TSharedPtr<T> && Ptr)
```

AST · строки 45–49

```
48 Вызывает Alloc<TSharedPtr<T>>(Forward<TSharedPtr<T>&&>(Ptr))
```

<a id="sym-1368057"></a>

## FCanvasRenderContext::DeferredDelete

Source/Runtime/Engine/Public/CanvasRender.h, строка 52 · function

```
void FCanvasRenderContext::DeferredDelete(const T * Ptr)
```

AST · строки 52–69

```
54 Операция — struct FDeleter { FDeleter(const T* InPtr) : Ptr(InPtr) {} ~FDeleter() { delete Ptr; } const T* Ptr; }
68 Вызывает Alloc<FDeleter>(Ptr)
```

<a id="sym-1368058"></a>

## FCanvasRenderContext::DeferredDelete::FDeleter::FDeleter

Source/Runtime/Engine/Public/CanvasRender.h, строка 56 · function

```
FCanvasRenderContext::DeferredDelete::FDeleter::FDeleter(const T * InPtr)
```

AST · строки 56–58

```
57 Инициализирует — : Ptr(InPtr)
58 Пустое тело функции.
```

<a id="sym-1368059"></a>

## FCanvasRenderContext::DeferredDelete::FDeleter::~FDeleter

Source/Runtime/Engine/Public/CanvasRender.h, строка 60 · function

```
FCanvasRenderContext::DeferredDelete::FDeleter::~FDeleter()
```

AST · строки 60–63

```
62 Операция — delete Ptr
```

<a id="sym-1368060"></a>

## FCanvasRenderContext::GetRenderTarget

Source/Runtime/Engine/Public/CanvasRender.h, строка 71 · function

```
FRDGTextureRef FCanvasRenderContext::GetRenderTarget() const
```

AST · строки 71–74

```
73 Возвращает RenderTarget
```

<a id="sym-1368061"></a>

## FCanvasRenderContext::GetViewportRect

Source/Runtime/Engine/Public/CanvasRender.h, строка 76 · function

```
FIntRect FCanvasRenderContext::GetViewportRect() const
```

AST · строки 76–79

```
78 Возвращает ViewportRect
```

<a id="sym-1368062"></a>

## FCanvasRenderContext::GetScissorRect

Source/Runtime/Engine/Public/CanvasRender.h, строка 81 · function

```
FIntRect FCanvasRenderContext::GetScissorRect() const
```

AST · строки 81–84

```
83 Возвращает ScissorRect
```

<a id="sym-1368063"></a>

## FCanvasRenderContext::GetSliceIndex

Source/Runtime/Engine/Public/CanvasRender.h, строка 86 · function

```
int16 FCanvasRenderContext::GetSliceIndex() const
```

AST · строки 86–89

```
88 Возвращает SliceIndex
```

<a id="sym-1368064"></a>

## FCanvasRenderThreadScope::FCanvasRenderThreadScope

Source/Runtime/Engine/Public/CanvasRender.h, строка 105 · prototype

```
FCanvasRenderThreadScope::FCanvasRenderThreadScope(const FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359369)

<a id="sym-1368065"></a>

## FCanvasRenderThreadScope::~FCanvasRenderThreadScope

Source/Runtime/Engine/Public/CanvasRender.h, строка 106 · prototype

```
FCanvasRenderThreadScope::~FCanvasRenderThreadScope()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359370)

<a id="sym-1368066"></a>

## FCanvasRenderThreadScope::EnqueueRenderCommand

Source/Runtime/Engine/Public/CanvasRender.h, строка 108 · function

```
void FCanvasRenderThreadScope::EnqueueRenderCommand(RenderCommandFunction && Lambda)
```

AST · строки 108–111

```
110 Вызывает RenderCommands->Add(MoveTemp(Lambda))
```

<a id="sym-1368067"></a>

## FCanvasRenderThreadScope::AddPass

Source/Runtime/Engine/Public/CanvasRender.h, строка 114 · function

```
void FCanvasRenderThreadScope::AddPass(const TCHAR * PassName,ExecuteLambdaType && Lambda)
```

AST · строки 114–122

```
116 Вызывает EnqueueRenderCommand( [PassName, InLambda = Forward<ExecuteLambdaType&&>(Lambda)] (FCanvasRenderContext& RenderContext) mutable { RenderContext.AddPass(RDG_EVENT_NAME("%s", PassName), Forward<ExecuteLambdaType&&>(InLambda)); })
```

<a id="sym-1368068"></a>

## FCanvasRenderThreadScope::AddPass::__anon5dd96c3d0202

Source/Runtime/Engine/Public/CanvasRender.h, строка 119 · function

```
FCanvasRenderThreadScope::AddPass::__anon5dd96c3d0202(FCanvasRenderContext& RenderContext)
```

Лямбда AST · строки 119–121

```
117 Захват лямбды — [PassName, InLambda = Forward<ExecuteLambdaType&&>(Lambda)]
120 Вызывает RenderContext.AddPass(RDG_EVENT_NAME("%s", PassName), Forward<ExecuteLambdaType&&>(InLambda))
```

<a id="sym-1368069"></a>

## FCanvasRenderThreadScope::DeferredDelete

Source/Runtime/Engine/Public/CanvasRender.h, строка 125 · function

```
void FCanvasRenderThreadScope::DeferredDelete(const T * Ptr)
```

AST · строки 125–131

```
127 Вызывает EnqueueRenderCommand([Ptr](FCanvasRenderContext& RenderContext) { RenderContext.DeferredDelete(Ptr); })
```

<a id="sym-1368070"></a>

## FCanvasRenderThreadScope::DeferredDelete::__anon5dd96c3d0302

Source/Runtime/Engine/Public/CanvasRender.h, строка 128 · function

```
FCanvasRenderThreadScope::DeferredDelete::__anon5dd96c3d0302(FCanvasRenderContext& RenderContext)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [Ptr]
129 Вызывает RenderContext.DeferredDelete(Ptr)
```

<a id="sym-1368071"></a>

## FCanvasTileRendererItem::FCanvasTileRendererItem

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 18 · function

```
FCanvasTileRendererItem::FCanvasTileRendererItem(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * InMaterialRenderProxy=NULL,const FCanvas::FTransformEntry & InTransform=FCanvas::FTransformEntry (FMatrix::Identity),bool bInFreezeTime=false)
```

AST · строки 18–25

```
23 Инициализирует — : Data(MakeShared<FRenderData>(InFeatureLevel, InMaterialRenderProxy, InTransform)) , bFreezeTime(bInFreezeTime)
25 Пустое тело функции.
```

<a id="sym-1368072"></a>

## FCanvasTileRendererItem::GetCanvasTileRendererItem

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 32 · function

```
class:FCanvasTileRendererItem * FCanvasTileRendererItem::GetCanvasTileRendererItem()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 32–35

```
34 Возвращает this
```

<a id="sym-1368073"></a>

## FCanvasTileRendererItem::Render_RenderThread

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 45 · prototype

```
bool FCanvasTileRendererItem::Render_RenderThread(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358078)

Комментарий исходника

```
Renders the canvas item.
Iterates over each tile to be rendered and draws it with its own transforms

@param Canvas - canvas currently being rendered
@param RHICmdList - command list to use
@return true if anything rendered
```

<a id="sym-1368074"></a>

## FCanvasTileRendererItem::Render_GameThread

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 54 · prototype

```
bool FCanvasTileRendererItem::Render_GameThread(const FCanvas * Canvas,FCanvasRenderThreadScope & RenderScope)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358079)

Комментарий исходника

```
Renders the canvas item.
Iterates over each tile to be rendered and draws it with its own transforms

@param Canvas - canvas currently being rendered
@return true if anything rendered
```

<a id="sym-1368075"></a>

## FCanvasTileRendererItem::IsMatch

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 63 · function

```
bool FCanvasTileRendererItem::IsMatch(const FMaterialRenderProxy * InMaterialRenderProxy,const FCanvas::FTransformEntry & InTransform)
```

AST · строки 63–67

```
65 Возвращает (Data->MaterialRenderProxy == InMaterialRenderProxy && Data->Transform.GetMatrixCRC() == InTransform.GetMatrixCRC())
```

<a id="sym-1368076"></a>

## FCanvasTileRendererItem::AddTile

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 82 · function

```
int32 FCanvasTileRendererItem::AddTile(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FHitProxyId HitProxyId,FColor InColor)
```

Возвращает результат Data->AddTile с аргументами X, Y, SizeX, SizeY, U, V, SizeU, SizeV, HitProxyId, InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Data->AddTile(X, Y, SizeX, SizeY, U, V, SizeU, SizeV, HitProxyId, InColor)
```

<a id="sym-1368077"></a>

## FCanvasTileRendererItem::FTileVertexFactory::FTileVertexFactory

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 91 · prototype

```
FCanvasTileRendererItem::FTileVertexFactory::FTileVertexFactory(const FStaticMeshVertexBuffers * VertexBuffers,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358068)

<a id="sym-1368078"></a>

## FCanvasTileRendererItem::FTileVertexFactory::InitResource

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 92 · prototype

```
void FCanvasTileRendererItem::FTileVertexFactory::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358069)

<a id="sym-1368079"></a>

## FCanvasTileRendererItem::FRenderData::FRenderData

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 101 · prototype

```
FCanvasTileRendererItem::FRenderData::FRenderData(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * InMaterialRenderProxy,const FCanvas::FTransformEntry & InTransform)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358071)

<a id="sym-1368080"></a>

## FCanvasTileRendererItem::FRenderData::~FRenderData

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 106 · prototype

```
FCanvasTileRendererItem::FRenderData::~FRenderData()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358072)

<a id="sym-1368081"></a>

## FCanvasTileRendererItem::FRenderData::RenderTiles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 108 · prototype

```
void FCanvasTileRendererItem::FRenderData::RenderTiles(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FSceneView & View,bool bIsHitTesting,bool bUse128bitRT=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358077)

<a id="sym-1368082"></a>

## FCanvasTileRendererItem::FRenderData::AddTile

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 118 · function

```
int32 FCanvasTileRendererItem::FRenderData::AddTile(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FHitProxyId HitProxyId,FColor InColor)
```

AST · строки 118–122

```
120 Объявляет — FTileInst NewTile = { X,Y,SizeX,SizeY,U,V,SizeU,SizeV,HitProxyId,InColor };
121 Возвращает Tiles.Add(NewTile)
```

<a id="sym-1368083"></a>

## FCanvasTileRendererItem::FRenderData::GetNumVertices

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 124 · prototype

```
uint32 FCanvasTileRendererItem::FRenderData::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358073)

<a id="sym-1368084"></a>

## FCanvasTileRendererItem::FRenderData::GetNumIndices

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 125 · prototype

```
uint32 FCanvasTileRendererItem::FRenderData::GetNumIndices() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358074)

<a id="sym-1368085"></a>

## FCanvasTileRendererItem::FRenderData::AllocTileMeshBatch

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 128 · prototype

```
FMeshBatch * FCanvasTileRendererItem::FRenderData::AllocTileMeshBatch(FCanvasRenderContext & InRenderContext,FHitProxyId InHitProxyId)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358070)

<a id="sym-1368086"></a>

## FCanvasTileRendererItem::FRenderData::InitTileMesh

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 129 · prototype

```
void FCanvasTileRendererItem::FRenderData::InitTileMesh(FRHICommandListBase & RHICmdList,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358075)

<a id="sym-1368087"></a>

## FCanvasTileRendererItem::FRenderData::ReleaseTileMesh

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 130 · prototype

```
void FCanvasTileRendererItem::FRenderData::ReleaseTileMesh()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358076)

<a id="sym-1368088"></a>

## FCanvasTriangleRendererItem::FCanvasTriangleRendererItem

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 166 · function

```
FCanvasTriangleRendererItem::FCanvasTriangleRendererItem(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * InMaterialRenderProxy=NULL,const FCanvas::FTransformEntry & InTransform=FCanvas::FTransformEntry (FMatrix::Identity),bool bInFreezeTime=false)
```

AST · строки 166–173

```
171 Инициализирует — : Data(MakeShared<FRenderData>(InFeatureLevel, InMaterialRenderProxy, InTransform)) , bFreezeTime(bInFreezeTime)
173 Пустое тело функции.
```

<a id="sym-1368089"></a>

## FCanvasTriangleRendererItem::GetCanvasTriangleRendererItem

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 180 · function

```
class:FCanvasTriangleRendererItem * FCanvasTriangleRendererItem::GetCanvasTriangleRendererItem()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 180–183

```
182 Возвращает this
```

<a id="sym-1368090"></a>

## FCanvasTriangleRendererItem::Render_RenderThread

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 193 · prototype

```
bool FCanvasTriangleRendererItem::Render_RenderThread(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358341)

Комментарий исходника

```
Renders the canvas item.
Iterates over each triangle to be rendered and draws it with its own transforms

@param Canvas - canvas currently being rendered
@param RHICmdList - command list to use
@return true if anything rendered
```

<a id="sym-1368091"></a>

## FCanvasTriangleRendererItem::Render_GameThread

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 202 · prototype

```
bool FCanvasTriangleRendererItem::Render_GameThread(const FCanvas * Canvas,FCanvasRenderThreadScope & RenderScope)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358342)

Комментарий исходника

```
Renders the canvas item.
Iterates over each triangle to be rendered and draws it with its own transforms

@param Canvas - canvas currently being rendered
@return true if anything rendered
```

<a id="sym-1368092"></a>

## FCanvasTriangleRendererItem::IsMatch

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 211 · function

```
bool FCanvasTriangleRendererItem::IsMatch(const FMaterialRenderProxy * InMaterialRenderProxy,const FCanvas::FTransformEntry & InTransform)
```

AST · строки 211–215

```
213 Возвращает (Data->MaterialRenderProxy == InMaterialRenderProxy && Data->Transform.GetMatrixCRC() == InTransform.GetMatrixCRC())
```

<a id="sym-1368093"></a>

## FCanvasTriangleRendererItem::AddTriangle

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 222 · function

```
int32 FCanvasTriangleRendererItem::AddTriangle(const FCanvasUVTri & Tri,FHitProxyId HitProxyId)
```

Возвращает результат Data->AddTriangle с аргументами Tri, HitProxyId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает Data->AddTriangle(Tri, HitProxyId)
```

<a id="sym-1368094"></a>

## FCanvasTriangleRendererItem::AddReserveTriangles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 232 · function

```
void FCanvasTriangleRendererItem::AddReserveTriangles(int32 NumTriangles)
```

Передаёт управление Data->AddReserveTriangles с аргументами NumTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Data->AddReserveTriangles(NumTriangles)
```

<a id="sym-1368095"></a>

## FCanvasTriangleRendererItem::ReserveTriangles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 242 · function

```
void FCanvasTriangleRendererItem::ReserveTriangles(int32 NumTriangles)
```

Передаёт управление Data->ReserveTriangles с аргументами NumTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Data->ReserveTriangles(NumTriangles)
```

<a id="sym-1368096"></a>

## FCanvasTriangleRendererItem::FTriangleVertexFactory::FTriangleVertexFactory

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 251 · prototype

```
FCanvasTriangleRendererItem::FTriangleVertexFactory::FTriangleVertexFactory(const FStaticMeshVertexBuffers * VertexBuffers,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358332)

<a id="sym-1368097"></a>

## FCanvasTriangleRendererItem::FTriangleVertexFactory::InitResource

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 252 · prototype

```
void FCanvasTriangleRendererItem::FTriangleVertexFactory::InitResource(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358333)

<a id="sym-1368098"></a>

## FCanvasTriangleRendererItem::FRenderData::FRenderData

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 261 · function

```
FCanvasTriangleRendererItem::FRenderData::FRenderData(ERHIFeatureLevel::Type InFeatureLevel,const FMaterialRenderProxy * InMaterialRenderProxy,const FCanvas::FTransformEntry & InTransform)
```

AST · строки 261–267

```
264 Инициализирует — : MaterialRenderProxy(InMaterialRenderProxy) , Transform(InTransform) , VertexFactory(&StaticMeshVertexBuffers, InFeatureLevel)
267 Пустое тело функции.
```

<a id="sym-1368099"></a>

## FCanvasTriangleRendererItem::FRenderData::~FRenderData

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 269 · prototype

```
FCanvasTriangleRendererItem::FRenderData::~FRenderData()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358334)

<a id="sym-1368100"></a>

## FCanvasTriangleRendererItem::FRenderData::AddTriangle

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 271 · function

```
int32 FCanvasTriangleRendererItem::FRenderData::AddTriangle(const FCanvasUVTri & Tri,FHitProxyId HitProxyId)
```

AST · строки 271–275

```
273 Объявляет — FTriangleInst NewTri = { Tri, HitProxyId };
274 Возвращает Triangles.Add(NewTri)
```

<a id="sym-1368101"></a>

## FCanvasTriangleRendererItem::FRenderData::AddReserveTriangles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 277 · function

```
void FCanvasTriangleRendererItem::FRenderData::AddReserveTriangles(int32 NumTriangles)
```

AST · строки 277–280

```
279 Вызывает Triangles.Reserve(Triangles.Num() + NumTriangles)
```

<a id="sym-1368102"></a>

## FCanvasTriangleRendererItem::FRenderData::ReserveTriangles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 282 · function

```
void FCanvasTriangleRendererItem::FRenderData::ReserveTriangles(int32 NumTriangles)
```

Передаёт управление Triangles.Reserve с аргументами NumTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Triangles.Reserve(NumTriangles)
```

<a id="sym-1368103"></a>

## FCanvasTriangleRendererItem::FRenderData::RenderTriangles

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 287 · prototype

```
void FCanvasTriangleRendererItem::FRenderData::RenderTriangles(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FSceneView & View,bool bIsHitTesting)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358340)

<a id="sym-1368104"></a>

## FCanvasTriangleRendererItem::FRenderData::GetNumVertices

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 296 · prototype

```
uint32 FCanvasTriangleRendererItem::FRenderData::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358336)

<a id="sym-1368105"></a>

## FCanvasTriangleRendererItem::FRenderData::GetNumIndices

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 297 · prototype

```
uint32 FCanvasTriangleRendererItem::FRenderData::GetNumIndices() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358337)

<a id="sym-1368106"></a>

## FCanvasTriangleRendererItem::FRenderData::AllocTriangleMeshBatch

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 300 · prototype

```
FMeshBatch * FCanvasTriangleRendererItem::FRenderData::AllocTriangleMeshBatch(FCanvasRenderContext & InRenderContext,FHitProxyId InHitProxyId)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358335)

<a id="sym-1368107"></a>

## FCanvasTriangleRendererItem::FRenderData::InitTriangleMesh

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 301 · prototype

```
void FCanvasTriangleRendererItem::FRenderData::InitTriangleMesh(FRHICommandListBase & RHICmdList,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358338)

<a id="sym-1368108"></a>

## FCanvasTriangleRendererItem::FRenderData::ReleaseTriangleMesh

Source/Runtime/Engine/Public/CanvasRendererItem.h, строка 302 · prototype

```
void FCanvasTriangleRendererItem::FRenderData::ReleaseTriangleMesh()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358339)

<a id="sym-1368109"></a>

## FTextSizingParameters::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/CanvasTypes.h, строка 43 · prototype

```
FTextSizingParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1368110"></a>

## FTextSizingParameters::FTextSizingParameters

Source/Runtime/Engine/Public/CanvasTypes.h, строка 73 · function

```
FTextSizingParameters::FTextSizingParameters()
```

AST · строки 73–82

```
74 Инициализирует — : DrawX(0) , DrawY(0) , DrawXL(0) , DrawYL(0) , Scaling(ForceInit) , DrawFont(NULL) , SpacingAdjust(ForceInit)
81 Пустое тело функции.
```

<a id="sym-1368111"></a>

## FTextSizingParameters::FTextSizingParameters

Source/Runtime/Engine/Public/CanvasTypes.h, строка 85 · function

```
FTextSizingParameters::FTextSizingParameters(float inDrawX,float inDrawY,float inDrawXL,float inDrawYL,const UFont * inFont=NULL)
```

AST · строки 85–90

```
86 Инициализирует — : DrawX(inDrawX), DrawY(inDrawY), DrawXL(inDrawXL), DrawYL(inDrawYL) , Scaling(1.f,1.f), DrawFont(inFont) , SpacingAdjust( 0.0f, 0.0f )
89 Пустое тело функции.
```

<a id="sym-1368112"></a>

## FTextSizingParameters::FTextSizingParameters

Source/Runtime/Engine/Public/CanvasTypes.h, строка 91 · function

```
FTextSizingParameters::FTextSizingParameters(const UFont * inFont,float ScaleX,float ScaleY)
```

AST · строки 91–96

```
92 Инициализирует — : DrawX(0.f), DrawY(0.f), DrawXL(0.f), DrawYL(0.f) , Scaling(ScaleX,ScaleY), DrawFont(inFont) , SpacingAdjust( 0.0f, 0.0f )
95 Пустое тело функции.
```

<a id="sym-1368113"></a>

## FWrappedStringElement::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/CanvasTypes.h, строка 106 · prototype

```
FWrappedStringElement::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1368114"></a>

## FWrappedStringElement::FWrappedStringElement

Source/Runtime/Engine/Public/CanvasTypes.h, строка 116 · function

```
FWrappedStringElement::FWrappedStringElement()
```

AST · строки 116–119

```
117 Инициализирует — : LineExtent(ForceInit)
118 Пустое тело функции.
```

<a id="sym-1368115"></a>

## FWrappedStringElement::FWrappedStringElement

Source/Runtime/Engine/Public/CanvasTypes.h, строка 121 · function

```
FWrappedStringElement::FWrappedStringElement(FString && InValue,float Width,float Height)
```

AST · строки 121–123

```
122 Инициализирует — : Value(MoveTemp(InValue)), LineExtent(Width,Height)
123 Пустое тело функции.
```

<a id="sym-1368116"></a>

## FWrappedStringElement::FWrappedStringElement

Source/Runtime/Engine/Public/CanvasTypes.h, строка 125 · function

```
FWrappedStringElement::FWrappedStringElement(const FString & InValue,float Width,float Height)
```

AST · строки 125–127

```
126 Инициализирует — : Value(CopyTemp(InValue)), LineExtent(Width, Height)
127 Пустое тело функции.
```

<a id="sym-1368117"></a>

## FCanvasWordWrapper::FWrappingState::FWrappingState

Source/Runtime/Engine/Public/CanvasTypes.h, строка 140 · function

```
FCanvasWordWrapper::FWrappingState::FWrappingState(FStringView InString,const FTextSizingParameters & InParameters,TArray<FWrappedStringElement> & InResults,FWrappedLineData * const InWrappedLineData)
```

AST · строки 140–149

```
144 Инициализирует — : String(InString) , Parameters(InParameters) , StartIndex(0) , Results(InResults) , WrappedLineData(InWrappedLineData)
149 Пустое тело функции.
```

<a id="sym-1368118"></a>

## FCanvasWordWrapper::FCanvasWordWrapper

Source/Runtime/Engine/Public/CanvasTypes.h, строка 159 · prototype

```
FCanvasWordWrapper::FCanvasWordWrapper()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359345)

<a id="sym-1368119"></a>

## FCanvasWordWrapper::Execute

Source/Runtime/Engine/Public/CanvasTypes.h, строка 169 · prototype

```
void FCanvasWordWrapper::Execute(FStringView InString,const FTextSizingParameters & InParameters,TArray<FWrappedStringElement> & OutStrings,FWrappedLineData * const OutWrappedLineData)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359347)

Комментарий исходника

```
Used to generate multi-line/wrapped text.

@param InString The unwrapped text.
@param InFontInfo The font used to render the text.
@param InWrapWidth The width available.
@param OutWrappedLineData An optional array to fill with the indices from the source string marking the begin and end points of the wrapped lines
```

<a id="sym-1368120"></a>

## FCanvasWordWrapper::ProcessLine

Source/Runtime/Engine/Public/CanvasTypes.h, строка 177 · prototype

```
bool FCanvasWordWrapper::ProcessLine(FWrappingState & WrappingState)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359348)

Комментарий исходника

```
Processes the string using a word wrapping algorithm, resulting in up to a single line.

@return	True if a new line could be processed, false otherwise such as having reached the end of the string.
```

<a id="sym-1368121"></a>

## FCanvasWordWrapper::DoesSubstringFit

Source/Runtime/Engine/Public/CanvasTypes.h, строка 184 · prototype

```
bool FCanvasWordWrapper::DoesSubstringFit(FWrappingState & WrappingState,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359349)

Комментарий исходника

```
Stub method that should measure the substring of the range [StartIndex, EndIndex).

@return	True if the substring fits the desired width.
```

<a id="sym-1368122"></a>

## FCanvasWordWrapper::FindIndexAtOrAfterWrapWidth

Source/Runtime/Engine/Public/CanvasTypes.h, строка 191 · prototype

```
int32 FCanvasWordWrapper::FindIndexAtOrAfterWrapWidth(FWrappingState & WrappingState)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359350)

Комментарий исходника

```
Stub method that should measure the substring starting from StartIndex until the wrap width is found or no more indices remain.

@return	The index of the character that is at or after the desired width.
```

<a id="sym-1368123"></a>

## FCanvasWordWrapper::AddLine

Source/Runtime/Engine/Public/CanvasTypes.h, строка 196 · prototype

```
void FCanvasWordWrapper::AddLine(FWrappingState & WrappingState,const int32 EndIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359351)

Комментарий исходника

```
Stub method for processing a single produced substring of the range [StartIndex, EndIndex) as a new line.
```

<a id="sym-1368124"></a>

## FCanvasWordWrapper::FindFirstMandatoryBreakBetween

Source/Runtime/Engine/Public/CanvasTypes.h, строка 198 · prototype

```
int32 FCanvasWordWrapper::FindFirstMandatoryBreakBetween(FWrappingState & WrappingState,const int32 WrapIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359352)

<a id="sym-1368125"></a>

## FCanvasWordWrapper::FindLastBreakCandidateBetween

Source/Runtime/Engine/Public/CanvasTypes.h, строка 199 · prototype

```
int32 FCanvasWordWrapper::FindLastBreakCandidateBetween(const int32 StartIndex,const int32 WrapIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359353)

<a id="sym-1368126"></a>

## FCanvasWordWrapper::FindEndOfLastWholeGraphemeCluster

Source/Runtime/Engine/Public/CanvasTypes.h, строка 200 · prototype

```
int32 FCanvasWordWrapper::FindEndOfLastWholeGraphemeCluster(const int32 StartIndex,const int32 WrapIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359354)

<a id="sym-1368127"></a>

## FCanvas::Create

Source/Runtime/Engine/Public/CanvasTypes.h, строка 241 · prototype

```
FCanvas * FCanvas::Create(FRDGBuilder & GraphBuilder,FRDGTextureRef InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,const FGameTime & Time,ERHIFeatureLevel::Type InFeatureLevel,float InDPIScale=1.0f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359355)

<a id="sym-1368128"></a>

## FCanvas::FCanvas

Source/Runtime/Engine/Public/CanvasTypes.h, строка 246 · prototype

```
FCanvas::FCanvas(FRenderTarget * InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,UWorld * InWorld,ERHIFeatureLevel::Type InFeatureLevel,ECanvasDrawMode DrawMode=CDM_DeferDrawing,float InDPIScale=1.0f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359356)

Комментарий исходника

```
Constructor.
```

<a id="sym-1368129"></a>

## FCanvas::FCanvas

Source/Runtime/Engine/Public/CanvasTypes.h, строка 251 · prototype

```
FCanvas::FCanvas(FRenderTarget * InRenderTarget,FHitProxyConsumer * InHitProxyConsumer,const FGameTime & Time,ERHIFeatureLevel::Type InFeatureLevel,float InDPIScale=1.0f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359357)

Комментарий исходника

```
Constructor. For situations where a world is not available, but time information is
```

<a id="sym-1368130"></a>

## FCanvas::~FCanvas

Source/Runtime/Engine/Public/CanvasTypes.h, строка 256 · prototype

```
FCanvas::~FCanvas()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359377)

Комментарий исходника

```
Destructor.
```

<a id="sym-1368131"></a>

## FCanvas::BlendToSimpleElementBlend

Source/Runtime/Engine/Public/CanvasTypes.h, строка 259 · prototype

```
ESimpleElementBlendMode FCanvas::BlendToSimpleElementBlend(EBlendMode BlendMode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359419)

<a id="sym-1368132"></a>

## FCanvas::GetBatchedElements

Source/Runtime/Engine/Public/CanvasTypes.h, строка 271 · prototype

```
FBatchedElements * FCanvas::GetBatchedElements(EElementType InElementType,FBatchedElementParameters * InBatchedElementParameters=NULL,const FTexture * Texture=NULL,ESimpleElementBlendMode BlendMode=SE_BLEND_MAX,const FDepthFieldGlowInfo & GlowInfo=FDepthFieldGlowInfo (),bool bApplyDPIScale=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359374)

Комментарий исходника

```
Returns a FBatchedElements pointer to be used for adding vertices and primitives for rendering.
Adds a new render item to the sort element entry based on the current sort key.

@param InElementType - Type of element we are going to draw.
@param InBatchedElementParameters - Parameters for this element
@param InTexture - New texture that will be set.
@param InBlendMode - New blendmode that will be set.
@param GlowInfo - info for optional glow effect when using depth field rendering
@return Returns a pointer to a FBatchedElements object.
```

<a id="sym-1368133"></a>

## FCanvas::AddTileRenderItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 276 · prototype

```
void FCanvas::AddTileRenderItem(float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,const FMaterialRenderProxy * MaterialRenderProxy,FHitProxyId HitProxyId,bool bFreezeTime,FColor InColor)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359375)

Комментарий исходника

```
Generates a new FCanvasTileRendererItem for the current sortkey and adds it to the sortelement list of items to render
```

<a id="sym-1368134"></a>

## FCanvas::AddTriangleRenderItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 281 · prototype

```
void FCanvas::AddTriangleRenderItem(const FCanvasUVTri & Tri,const FMaterialRenderProxy * MaterialRenderProxy,FHitProxyId HitProxyId,bool bFreezeTime)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359376)

Комментарий исходника

```
Generates a new FCanvasTriangleRendererItem for the current sortkey and adds it to the sortelement list of items to render
```

<a id="sym-1368135"></a>

## FCanvas::Flush_RenderThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 290 · prototype

```
void FCanvas::Flush_RenderThread(FRHICommandListImmediate & RHICmdList,bool bForce=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359378)

Комментарий исходника

```
Sends a message to the rendering thread to draw the batched elements.
@param RHICmdList - command list to use
@param bForce - force the flush even if Allow_Flush is not enabled
@param bInsideRenderPass - Set to true if flushing inside a render pass (e.g. Render Graph pass).
This will skip creating a render pass internally, and assert if the command list is not in a render pass.
```

<a id="sym-1368136"></a>

## FCanvas::Flush_RenderThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 291 · prototype

```
void FCanvas::Flush_RenderThread(FRDGBuilder & GraphBuilder,bool bForce=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359379)

<a id="sym-1368137"></a>

## FCanvas::Flush_GameThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 297 · prototype

```
void FCanvas::Flush_GameThread(bool bForce=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359381)

Комментарий исходника

```
Sends a message to the rendering thread to draw the batched elements.
@param bForce - force the flush even if Allow_Flush is not enabled
```

<a id="sym-1368138"></a>

## FCanvas::PushRelativeTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 303 · prototype

```
void FCanvas::PushRelativeTransform(const FMatrix & Transform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359383)

Комментарий исходника

```
Pushes a transform onto the canvas's transform stack, multiplying it with the current top of the stack.
@param Transform - The transform to push onto the stack.
```

<a id="sym-1368139"></a>

## FCanvas::PushAbsoluteTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 309 · prototype

```
void FCanvas::PushAbsoluteTransform(const FMatrix & Transform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359384)

Комментарий исходника

```
Pushes a transform onto the canvas's transform stack.
@param Transform - The transform to push onto the stack.
```

<a id="sym-1368140"></a>

## FCanvas::PopTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 314 · prototype

```
void FCanvas::PopTransform()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359385)

Комментарий исходника

```
Removes the top transform from the canvas's transform stack.
```

<a id="sym-1368141"></a>

## FCanvas::SetBaseTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 321 · prototype

```
void FCanvas::SetBaseTransform(const FMatrix & Transform)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359359)

Комментарий исходника

```
Replace the base (ie. TransformStack(0)) transform for the canvas with the given matrix

@param Transform - The transform to use for the base
```

<a id="sym-1368142"></a>

## FCanvas::CalcBaseTransform2D

Source/Runtime/Engine/Public/CanvasTypes.h, строка 330 · prototype

```
FMatrix FCanvas::CalcBaseTransform2D(uint32 ViewSizeX,uint32 ViewSizeY)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359360)

Комментарий исходника

```
Generate a 2D projection for the canvas. Use this if you only want to transform in 2D on the XY plane

@param ViewSizeX - Viewport width
@param ViewSizeY - Viewport height
@return Matrix for canvas projection
```

<a id="sym-1368143"></a>

## FCanvas::CalcBaseTransform3D

Source/Runtime/Engine/Public/CanvasTypes.h, строка 341 · prototype

```
FMatrix FCanvas::CalcBaseTransform3D(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV,float NearPlane)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359361)

Комментарий исходника

```
Generate a 3D projection for the canvas. Use this if you want to transform in 3D

@param ViewSizeX - Viewport width
@param ViewSizeY - Viewport height
@param fFOV - Field of view for the projection
@param NearPlane - Distance to the near clip plane
@return Matrix for canvas projection
```

<a id="sym-1368144"></a>

## FCanvas::CalcViewMatrix

Source/Runtime/Engine/Public/CanvasTypes.h, строка 351 · prototype

```
FMatrix FCanvas::CalcViewMatrix(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359362)

Комментарий исходника

```
Generate a view matrix for the canvas. Used for CalcBaseTransform3D

@param ViewSizeX - Viewport width
@param ViewSizeY - Viewport height
@param fFOV - Field of view for the projection
@return Matrix for canvas view orientation
```

<a id="sym-1368145"></a>

## FCanvas::CalcProjectionMatrix

Source/Runtime/Engine/Public/CanvasTypes.h, строка 362 · prototype

```
FMatrix FCanvas::CalcProjectionMatrix(uint32 ViewSizeX,uint32 ViewSizeY,float fFOV,float NearPlane)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359363)

Комментарий исходника

```
Generate a projection matrix for the canvas. Used for CalcBaseTransform3D

@param ViewSizeX - Viewport width
@param ViewSizeY - Viewport height
@param fFOV - Field of view for the projection
@param NearPlane - Distance to the near clip plane
@return Matrix for canvas projection
```

<a id="sym-1368146"></a>

## FCanvas::GetTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 368 · function

```
FMatrix FCanvas::GetTransform() const
```

AST · строки 368–371

```
370 Возвращает TransformStack.Top().GetMatrix() * TransformStack[0].GetMatrix().InverseFast()
```

<a id="sym-1368147"></a>

## FCanvas::GetBottomTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 377 · function

```
const FMatrix & FCanvas::GetBottomTransform() const
```

Границы Ctags · строки 377–380

```
379 Возвращает TransformStack[0].GetMatrix()
```

<a id="sym-1368148"></a>

## FCanvas::GetFullTransform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 386 · function

```
const FMatrix & FCanvas::GetFullTransform() const
```

Границы Ctags · строки 386–389

```
388 Возвращает TransformStack.Top().GetMatrix()
```

<a id="sym-1368149"></a>

## FCanvas::CopyTransformStack

Source/Runtime/Engine/Public/CanvasTypes.h, строка 396 · prototype

```
void FCanvas::CopyTransformStack(const FCanvas & Copy)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359389)

Комментарий исходника

```
Copy the conents of the TransformStack from an existing canvas

@param Copy	canvas to copy from
```

<a id="sym-1368150"></a>

## FCanvas::SetRenderTarget_GameThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 401 · prototype

```
void FCanvas::SetRenderTarget_GameThread(FRenderTarget * NewRenderTarget)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359390)

Комментарий исходника

```
Sets the render target which will be used for subsequent canvas primitives.
```

<a id="sym-1368151"></a>

## FCanvas::GetRenderTarget

Source/Runtime/Engine/Public/CanvasTypes.h, строка 406 · function

```
FRenderTarget * FCanvas::GetRenderTarget() const
```

AST · строки 406–409

```
408 Возвращает RenderTarget
```

<a id="sym-1368152"></a>

## FCanvas::SetRenderTargetRect

Source/Runtime/Engine/Public/CanvasTypes.h, строка 417 · prototype

```
void FCanvas::SetRenderTargetRect(const FIntRect & ViewRect)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359391)

Комментарий исходника

```
Sets a rect that should be used to offset rendering into the viewport render target
If not set the canvas will render to the full target

@param ViewRect The rect to use
```

<a id="sym-1368153"></a>

## FCanvas::SetRenderTargetScissorRect

Source/Runtime/Engine/Public/CanvasTypes.h, строка 423 · prototype

```
void FCanvas::SetRenderTargetScissorRect(const FIntRect & ScissorRect)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359392)

Комментарий исходника

```
The clipping rectangle used when rendering this canvas
@param ScissorRect The rect to use
```

<a id="sym-1368154"></a>

## FCanvas::SetRenderTargetDirty

Source/Runtime/Engine/Public/CanvasTypes.h, строка 428 · function

```
void FCanvas::SetRenderTargetDirty(bool bDirty)
```

Выполняет присваивание bRenderTargetDirty из bDirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–431

```
430 Записывает в bRenderTargetDirty значение bDirty
```

<a id="sym-1368155"></a>

## FCanvas::SetHitProxy

Source/Runtime/Engine/Public/CanvasTypes.h, строка 436 · prototype

```
void FCanvas::SetHitProxy(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359386)

Комментарий исходника

```
Sets the hit proxy which will be used for subsequent canvas primitives.
```

<a id="sym-1368156"></a>

## FCanvas::GetHitProxyId

Source/Runtime/Engine/Public/CanvasTypes.h, строка 440 · function

```
FHitProxyId FCanvas::GetHitProxyId() const
```

AST · строки 440–440

```
440 Возвращает CurrentHitProxy ? CurrentHitProxy->Id : FHitProxyId()
```

<a id="sym-1368157"></a>

## FCanvas::GetHitProxyConsumer

Source/Runtime/Engine/Public/CanvasTypes.h, строка 441 · function

```
FHitProxyConsumer * FCanvas::GetHitProxyConsumer() const
```

AST · строки 441–441

```
441 Возвращает HitProxyConsumer
```

<a id="sym-1368158"></a>

## FCanvas::IsHitTesting

Source/Runtime/Engine/Public/CanvasTypes.h, строка 442 · function

```
bool FCanvas::IsHitTesting() const
```

Результат определяет оператор != для левого операнда HitProxyConsumer и правого операнда NULL.

AST · строки 442–442

```
442 Возвращает HitProxyConsumer != NULL
```

<a id="sym-1368159"></a>

## FCanvas::GetScene

Source/Runtime/Engine/Public/CanvasTypes.h, строка 444 · function

```
FSceneInterface * FCanvas::GetScene() const
```

AST · строки 444–444

```
444 Возвращает Scene
```

<a id="sym-1368160"></a>

## FCanvas::PushDepthSortKey

Source/Runtime/Engine/Public/CanvasTypes.h, строка 451 · function

```
void FCanvas::PushDepthSortKey(int32 InSortKey)
```

Передаёт управление DepthSortKeyStack.Push с аргументами InSortKey. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает DepthSortKeyStack.Push(InSortKey)
```

<a id="sym-1368161"></a>

## FCanvas::PopDepthSortKey

Source/Runtime/Engine/Public/CanvasTypes.h, строка 461 · function

```
int32 FCanvas::PopDepthSortKey()
```

AST · строки 461–474

```
463 Объявляет — int32 Result = 0;
464 Если (DepthSortKeyStack.Num() > 0)
466   Записывает в Result значение DepthSortKeyStack.Pop()
468 Иначе
471   Вызывает PushDepthSortKey(0)
473 Возвращает Result
```

<a id="sym-1368162"></a>

## FCanvas::TopDepthSortKey

Source/Runtime/Engine/Public/CanvasTypes.h, строка 481 · function

```
int32 FCanvas::TopDepthSortKey()
```

AST · строки 481–485

```
483 Вызывает checkSlow(DepthSortKeyStack.Num() > 0)
484 Возвращает DepthSortKeyStack.Top()
```

<a id="sym-1368163"></a>

## FCanvas::SetAllowedModes

Source/Runtime/Engine/Public/CanvasTypes.h, строка 492 · function

```
void FCanvas::SetAllowedModes(uint32 InAllowedModes)
```

Выполняет присваивание AllowedModes из InAllowedModes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 492–495

```
494 Записывает в AllowedModes значение InAllowedModes
```

<a id="sym-1368164"></a>

## FCanvas::GetAllowedModes

Source/Runtime/Engine/Public/CanvasTypes.h, строка 501 · function

```
uint32 FCanvas::GetAllowedModes() const
```

AST · строки 501–504

```
503 Возвращает AllowedModes
```

<a id="sym-1368165"></a>

## FCanvas::HasBatchesToRender

Source/Runtime/Engine/Public/CanvasTypes.h, строка 511 · prototype

```
bool FCanvas::HasBatchesToRender() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359387)

Комментарий исходника

```
Determine if the canvas has dirty batches that need to be rendered

@return true if the canvas has any element to render
```

<a id="sym-1368166"></a>

## FCanvas::ClearBatchesToRender

Source/Runtime/Engine/Public/CanvasTypes.h, строка 516 · prototype

```
void FCanvas::ClearBatchesToRender()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359388)

Комментарий исходника

```
Clear the list of dirty batches that need to be rendered by the canvas
```

<a id="sym-1368167"></a>

## FCanvas::GetFeatureLevel

Source/Runtime/Engine/Public/CanvasTypes.h, строка 523 · function

```
ERHIFeatureLevel::Type FCanvas::GetFeatureLevel() const
```

AST · строки 523–523

```
523 Возвращает FeatureLevel
```

<a id="sym-1368168"></a>

## FCanvas::GetShaderPlatform

Source/Runtime/Engine/Public/CanvasTypes.h, строка 530 · prototype

```
EShaderPlatform FCanvas::GetShaderPlatform() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359456)

Комментарий исходника

```
Access current shader platform

@return shader platform that this canvas is rendering at
```

<a id="sym-1368169"></a>

## FCanvas::FTransformEntry::FTransformEntry

Source/Runtime/Engine/Public/CanvasTypes.h, строка 539 · function

```
FCanvas::FTransformEntry::FTransformEntry(const FMatrix & InMatrix)
```

AST · строки 539–543

```
540 Инициализирует — : Matrix(InMatrix)
542 Записывает в MatrixCRC значение FCrc::MemCrc_DEPRECATED(&Matrix, sizeof(FMatrix))
```

<a id="sym-1368170"></a>

## FCanvas::FTransformEntry::SetMatrix

Source/Runtime/Engine/Public/CanvasTypes.h, строка 544 · function

```
void FCanvas::FTransformEntry::SetMatrix(const FMatrix & InMatrix)
```

AST · строки 544–548

```
546 Записывает в Matrix значение InMatrix
547 Записывает в MatrixCRC значение FCrc::MemCrc_DEPRECATED(&Matrix, sizeof(FMatrix))
```

<a id="sym-1368171"></a>

## FCanvas::FTransformEntry::GetMatrix

Source/Runtime/Engine/Public/CanvasTypes.h, строка 549 · function

```
const FMatrix & FCanvas::FTransformEntry::GetMatrix() const
```

Границы Ctags · строки 549–552

```
551 Возвращает Matrix
```

<a id="sym-1368172"></a>

## FCanvas::FTransformEntry::GetMatrixCRC

Source/Runtime/Engine/Public/CanvasTypes.h, строка 553 · function

```
uint32 FCanvas::FTransformEntry::GetMatrixCRC() const
```

AST · строки 553–556

```
555 Возвращает MatrixCRC
```

<a id="sym-1368173"></a>

## FCanvas::GetTransformStack

Source/Runtime/Engine/Public/CanvasTypes.h, строка 563 · function

```
const TArray<FTransformEntry> & FCanvas::GetTransformStack() const
```

Границы Ctags · строки 563–566

```
565 Возвращает TransformStack
```

<a id="sym-1368174"></a>

## FCanvas::GetViewRect

Source/Runtime/Engine/Public/CanvasTypes.h, строка 567 · function

```
const FIntRect & FCanvas::GetViewRect() const
```

Границы Ctags · строки 567–570

```
569 Возвращает ViewRect
```

<a id="sym-1368175"></a>

## FCanvas::SetScaledToRenderTarget

Source/Runtime/Engine/Public/CanvasTypes.h, строка 572 · function

```
void FCanvas::SetScaledToRenderTarget(bool bScale=true)
```

Выполняет присваивание bScaledToRenderTarget из bScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–575

```
574 Записывает в bScaledToRenderTarget значение bScale
```

<a id="sym-1368176"></a>

## FCanvas::IsScaledToRenderTarget

Source/Runtime/Engine/Public/CanvasTypes.h, строка 576 · function

```
bool FCanvas::IsScaledToRenderTarget() const
```

AST · строки 576–576

```
576 Возвращает bScaledToRenderTarget
```

<a id="sym-1368177"></a>

## FCanvas::SetStereoRendering

Source/Runtime/Engine/Public/CanvasTypes.h, строка 578 · function

```
void FCanvas::SetStereoRendering(bool bStereo=true)
```

Выполняет присваивание bStereoRendering из bStereo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bStereoRendering значение bStereo
```

<a id="sym-1368178"></a>

## FCanvas::IsStereoRendering

Source/Runtime/Engine/Public/CanvasTypes.h, строка 582 · function

```
bool FCanvas::IsStereoRendering() const
```

AST · строки 582–582

```
582 Возвращает bStereoRendering
```

<a id="sym-1368179"></a>

## FCanvas::SetUseInternalTexture

Source/Runtime/Engine/Public/CanvasTypes.h, строка 584 · function

```
void FCanvas::SetUseInternalTexture(const bool bInUseInternalTexture)
```

Выполняет присваивание bUseInternalTexture из bInUseInternalTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–587

```
586 Записывает в bUseInternalTexture значение bInUseInternalTexture
```

<a id="sym-1368180"></a>

## FCanvas::IsUsingInternalTexture

Source/Runtime/Engine/Public/CanvasTypes.h, строка 589 · function

```
bool FCanvas::IsUsingInternalTexture() const
```

AST · строки 589–589

```
589 Возвращает bUseInternalTexture
```

<a id="sym-1368181"></a>

## FCanvas::SetWriteDestinationAlpha

Source/Runtime/Engine/Public/CanvasTypes.h, строка 591 · function

```
void FCanvas::SetWriteDestinationAlpha(const bool bInForceWriteAlpha)
```

Выполняет присваивание bWriteDestinationAlpha из bInForceWriteAlpha. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 591–594

```
593 Записывает в bWriteDestinationAlpha значение bInForceWriteAlpha
```

<a id="sym-1368182"></a>

## FCanvas::IsWriteDestinationAlphaSet

Source/Runtime/Engine/Public/CanvasTypes.h, строка 596 · function

```
bool FCanvas::IsWriteDestinationAlphaSet() const
```

AST · строки 596–596

```
596 Возвращает bWriteDestinationAlpha
```

<a id="sym-1368183"></a>

## FCanvas::SetParentCanvasSize

Source/Runtime/Engine/Public/CanvasTypes.h, строка 598 · function

```
void FCanvas::SetParentCanvasSize(FIntPoint InParentSize)
```

Выполняет присваивание ParentSize из InParentSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 598–601

```
600 Записывает в ParentSize значение InParentSize
```

<a id="sym-1368184"></a>

## FCanvas::GetParentCanvasSize

Source/Runtime/Engine/Public/CanvasTypes.h, строка 603 · function

```
FIntPoint FCanvas::GetParentCanvasSize() const
```

AST · строки 603–603

```
603 Возвращает ParentSize
```

<a id="sym-1368185"></a>

## FCanvas::GetDPIScale

Source/Runtime/Engine/Public/CanvasTypes.h, строка 605 · function

```
float FCanvas::GetDPIScale() const
```

Выбирает возвращаемое выражение по условию bStereoRendering. При истинном условии вычисляется 1.0f, при ложном — DPIScale.

AST · строки 605–605

```
605 Возвращает bStereoRendering ? 1.0f : DPIScale
```

<a id="sym-1368186"></a>

## FCanvas::GetSliceIndex

Source/Runtime/Engine/Public/CanvasTypes.h, строка 607 · function

```
int16 FCanvas::GetSliceIndex() const
```

AST · строки 607–610

```
609 Возвращает SliceIndex
```

<a id="sym-1368187"></a>

## FCanvas::SetSliceIndex

Source/Runtime/Engine/Public/CanvasTypes.h, строка 612 · prototype

```
void FCanvas::SetSliceIndex(int16 InSliceIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359457)

<a id="sym-1368188"></a>

## FCanvas::Construct

Source/Runtime/Engine/Public/CanvasTypes.h, строка 667 · prototype

```
void FCanvas::Construct()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359358)

Комментарий исходника

```
Shared construction function
```

<a id="sym-1368189"></a>

## FCanvas::GetTime

Source/Runtime/Engine/Public/CanvasTypes.h, строка 674 · function

```
const FGameTime & FCanvas::GetTime() const
```

Границы Ctags · строки 674–677

```
676 Возвращает Time
```

<a id="sym-1368190"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 684 · prototype

```
void FCanvas::DrawItem(FCanvasItem & Item)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359453)

Комментарий исходника

```
Draw a CanvasItem

@param Item			Item to draw
```

<a id="sym-1368191"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 692 · prototype

```
void FCanvas::DrawItem(FCanvasItem & Item,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359454)

Комментарий исходника

```
Draw a CanvasItem at the given coordinates

@param Item			Item to draw
@param InPosition	Position to draw item
```

<a id="sym-1368192"></a>

## FCanvas::DrawItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 701 · prototype

```
void FCanvas::DrawItem(FCanvasItem & Item,float X,float Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359455)

Комментарий исходника

```
Draw a CanvasItem at the given coordinates

@param Item			Item to draw
@param X				X Position to draw item
@param Y				Y Position to draw item
```

<a id="sym-1368193"></a>

## FCanvas::Clear

Source/Runtime/Engine/Public/CanvasTypes.h, строка 708 · prototype

```
void FCanvas::Clear(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359393)

Комментарий исходника

```
Clear the canvas

@param	Color		Color to clear with.
```

<a id="sym-1368194"></a>

## FCanvas::DrawTile

Source/Runtime/Engine/Public/CanvasTypes.h, строка 727 · prototype

```
void FCanvas::DrawTile(double X,double Y,double SizeX,double SizeY,float U,float V,float SizeU,float SizeV,const FLinearColor & Color,const FTexture * Texture=NULL,bool AlphaBlend=true)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359395)

Комментарий исходника

```
Draw arbitrary aligned rectangle.

@param X - X position to draw tile at
@param Y - Y position to draw tile at
@param SizeX - Width of tile
@param SizeY - Height of tile
@param U - Horizontal position of the upper left corner of the portion of the texture to be shown(texels)
@param V - Vertical position of the upper left corner of the portion of the texture to be shown(texels)
@param SizeU - The width of the portion of the texture to be drawn. This value is in texels. 
@param SizeV - The height of the portion of the texture to be drawn. This value is in texels. 
@param Color - tint applied to tile
@param Texture - Texture to draw
@param AlphaBlend - true to alphablend
```

<a id="sym-1368195"></a>

## FCanvas::DrawTile

Source/Runtime/Engine/Public/CanvasTypes.h, строка 728 · prototype

```
void FCanvas::DrawTile(double X,double Y,double SizeX,double SizeY,float U,float V,float SizeU,float SizeV,const FLinearColor & Color,const FTexture * Texture,ESimpleElementBlendMode BlendMode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359396)

<a id="sym-1368196"></a>

## FCanvas::DrawShadowedString

Source/Runtime/Engine/Public/CanvasTypes.h, строка 742 · prototype

```
int32 FCanvas::DrawShadowedString(double StartX,double StartY,FStringView Text,const UFont * Font,const FLinearColor & Color,const FLinearColor & ShadowColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359397)

Комментарий исходника

```
Draw an string centered on given location. 
This function is being deprecated. a FCanvasTextItem should be used instead.

@param StartX - X point
@param StartY - Y point
@param Text - Text to draw
@param Font - Font to use
@param Color - Color of the text
@param ShadowColor - Shadow color to draw underneath the text (ignored for distance field fonts)
@return total size in pixels of text drawn
```

<a id="sym-1368197"></a>

## FCanvas::DrawShadowedText

Source/Runtime/Engine/Public/CanvasTypes.h, строка 744 · prototype

```
int32 FCanvas::DrawShadowedText(double StartX,double StartY,const FText & Text,const UFont * Font,const FLinearColor & Color,const FLinearColor & ShadowColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359399)

<a id="sym-1368198"></a>

## FCanvas::WrapString

Source/Runtime/Engine/Public/CanvasTypes.h, строка 746 · prototype

```
void FCanvas::WrapString(FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359400)

<a id="sym-1368199"></a>

## FCanvas::DrawNGon

Source/Runtime/Engine/Public/CanvasTypes.h, строка 748 · prototype

```
void FCanvas::DrawNGon(const FVector2D & Center,const FColor & Color,int32 NumSides,float Radius)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359398)

<a id="sym-1368200"></a>

## FCanvas::FCanvasSortElement::FCanvasSortElement

Source/Runtime/Engine/Public/CanvasTypes.h, строка 759 · function

```
FCanvas::FCanvasSortElement::FCanvasSortElement(int32 InDepthSortKey=0)
```

AST · строки 759–761

```
760 Инициализирует — : DepthSortKey(InDepthSortKey)
761 Пустое тело функции.
```

<a id="sym-1368201"></a>

## FCanvas::FCanvasSortElement::operator ==

Source/Runtime/Engine/Public/CanvasTypes.h, строка 769 · function

```
bool FCanvas::FCanvasSortElement::operator ==(const FCanvasSortElement & Other) const
```

Результат определяет оператор == для левого операнда DepthSortKey и правого операнда Other.DepthSortKey.

AST · строки 769–772

```
771 Возвращает DepthSortKey == Other.DepthSortKey
```

<a id="sym-1368202"></a>

## FCanvas::GetSortElement

Source/Runtime/Engine/Public/CanvasTypes.h, строка 794 · prototype

```
FCanvasSortElement & FCanvas::GetSortElement(int32 DepthSortKey)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359373)

Комментарий исходника

```
Get the sort element for the given sort key. Allocates a new entry if one does not exist

@param DepthSortKey - the key used to find the sort element entry
@return sort element entry
```

<a id="sym-1368203"></a>

## FCanvasBaseRenderItem::~FCanvasBaseRenderItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 806 · prototype

```
FCanvasBaseRenderItem::~FCanvasBaseRenderItem()
```

Явное объявление · строки 806–806

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368204"></a>

## FCanvasBaseRenderItem::Render_RenderThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 815 · prototype

```
bool FCanvasBaseRenderItem::Render_RenderThread(FCanvasRenderContext & RenderContext,FMeshPassProcessorRenderState & DrawRenderState,const FCanvas * Canvas)
```

Явное объявление · строки 815–815

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368205"></a>

## FCanvasBaseRenderItem::Render_GameThread

Source/Runtime/Engine/Public/CanvasTypes.h, строка 823 · prototype

```
bool FCanvasBaseRenderItem::Render_GameThread(const FCanvas * Canvas,FCanvasRenderThreadScope & RenderScope)
```

Явное объявление · строки 823–823

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368206"></a>

## FCanvasBaseRenderItem::GetCanvasBatchedElementRenderItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 830 · function

```
class:FCanvasBatchedElementRenderItem * FCanvasBaseRenderItem::GetCanvasBatchedElementRenderItem()
```

AST · строки 830–830

```
830 Возвращает NULL
```

<a id="sym-1368207"></a>

## FCanvasBaseRenderItem::GetCanvasTileRendererItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 837 · function

```
class:FCanvasTileRendererItem * FCanvasBaseRenderItem::GetCanvasTileRendererItem()
```

AST · строки 837–837

```
837 Возвращает NULL
```

<a id="sym-1368208"></a>

## FCanvasBaseRenderItem::GetCanvasTriangleRendererItem

Source/Runtime/Engine/Public/CanvasTypes.h, строка 844 · function

```
class:FCanvasTriangleRendererItem * FCanvasBaseRenderItem::GetCanvasTriangleRendererItem()
```

AST · строки 844–844

```
844 Возвращает NULL
```

<a id="sym-1368209"></a>

## StringSize

Source/Runtime/Engine/Public/CanvasTypes.h, строка 857 · prototype

```
void StringSize(const UFont * Font,int32 & XL,int32 & YL,FStringView Text)
```

Комментарий исходника

```
Render string using both a font and a material. The material should have a font exposed as a 
parameter so that the correct font page can be set based on the character being drawn.

@param Font - font containing texture pages of character glyphs
@param XL - out width
@param YL - out height
@param Text - string of text to be measured
```

<a id="sym-1368210"></a>

## FScreenMessageWriter::FScreenMessageWriter

Source/Runtime/Engine/Public/CanvasTypes.h, строка 864 · function

```
FScreenMessageWriter::FScreenMessageWriter(FCanvas & InCanvas,int32 InY)
```

AST · строки 864–867

```
865 Инициализирует — : Canvas(InCanvas) , Y(InY)
867 Пустое тело функции.
```

<a id="sym-1368211"></a>

## FScreenMessageWriter::EmptyLine

Source/Runtime/Engine/Public/CanvasTypes.h, строка 869 · function

```
void FScreenMessageWriter::EmptyLine()
```

AST · строки 869–872

```
871 Обновляет Y операцией += с 14
```

<a id="sym-1368212"></a>

## FScreenMessageWriter::DrawLine

Source/Runtime/Engine/Public/CanvasTypes.h, строка 874 · prototype

```
void FScreenMessageWriter::DrawLine(const FText & Message,int32 X=10,const FLinearColor & Color=FLinearColor (1.0f,0.05f,0.05f,1.0f))
```

[Разбор связанной реализации](symbols-1360.md#sym-1359458)

<a id="sym-1368213"></a>

## FFindFloorResult::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 30 · prototype

```
FFindFloorResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1368214"></a>

## FFindFloorResult::FFindFloorResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 61 · function

```
FFindFloorResult::FFindFloorResult()
```

AST · строки 61–69

```
62 Инициализирует — : bBlockingHit(false) , bWalkableFloor(false) , bLineTrace(false) , FloorDist(0.f) , LineDist(0.f) , HitResult(1.f)
68 Пустое тело функции.
```

<a id="sym-1368215"></a>

## FFindFloorResult::IsWalkableFloor

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 72 · function

```
bool FFindFloorResult::IsWalkableFloor() const
```

AST · строки 72–75

```
74 Возвращает bBlockingHit && bWalkableFloor
```

<a id="sym-1368216"></a>

## FFindFloorResult::Clear

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 77 · function

```
void FFindFloorResult::Clear()
```

AST · строки 77–85

```
79 Записывает в bBlockingHit значение false
80 Записывает в bWalkableFloor значение false
81 Записывает в bLineTrace значение false
82 Записывает в FloorDist значение 0.f
83 Записывает в LineDist значение 0.f
84 Вызывает HitResult.Reset(1.f, false)
```

<a id="sym-1368217"></a>

## FFindFloorResult::GetDistanceToFloor

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 88 · function

```
float FFindFloorResult::GetDistanceToFloor() const
```

Выбирает возвращаемое выражение по условию bLineTrace. При истинном условии вычисляется LineDist, при ложном — FloorDist.

AST · строки 88–93

```
92 Возвращает bLineTrace ? LineDist : FloorDist
```

<a id="sym-1368218"></a>

## FFindFloorResult::SetFromSweep

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 95 · prototype

```
void FFindFloorResult::SetFromSweep(const FHitResult & InHit,const float InSweepFloorDist,const bool bIsWalkableFloor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320258)

<a id="sym-1368219"></a>

## FFindFloorResult::SetFromLineTrace

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 96 · prototype

```
void FFindFloorResult::SetFromLineTrace(const FHitResult & InHit,const float InSweepFloorDist,const float InLineDist,const bool bIsWalkableFloor)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320259)

<a id="sym-1368220"></a>

## FStepDownResult::FStepDownResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 106 · function

```
FStepDownResult::FStepDownResult()
```

AST · строки 106–109

```
107 Инициализирует — : bComputedFloor(false)
108 Пустое тело функции.
```

<a id="sym-1368221"></a>

## FCharacterAsyncOutput::~FCharacterAsyncOutput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 114 · prototype

```
FCharacterAsyncOutput::~FCharacterAsyncOutput()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368222"></a>

## FUpdatedComponentAsyncOutput::IndexOfOverlap

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 137 · function

```
int32 FUpdatedComponentAsyncOutput::IndexOfOverlap(const FOverlapInfo & SearchItem)
```

AST · строки 137–140

```
139 Возвращает SpeculativeOverlaps.IndexOfByPredicate(FFastOverlapInfoCompare(SearchItem))
```

<a id="sym-1368223"></a>

## FUpdatedComponentAsyncOutput::AddUniqueSpeculativeOverlap

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 144 · function

```
void FUpdatedComponentAsyncOutput::AddUniqueSpeculativeOverlap(const FOverlapInfo & NewOverlap)
```

AST · строки 144–150

```
146 Если (IndexOfOverlap(NewOverlap) == INDEX_NONE)
148   Вызывает SpeculativeOverlaps.Add(NewOverlap)
```

<a id="sym-1368224"></a>

## FCharacterMovementComponentAsyncOutput::FCharacterMovementComponentAsyncOutput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 158 · function

```
FCharacterMovementComponentAsyncOutput::FCharacterMovementComponentAsyncOutput()
```

AST · строки 158–163

```
159 Инициализирует — : FSimCallbackOutput() , bIsValid(false)
162 Записывает в CharacterOutput значение MakeUnique<FCharacterOutput>()
```

<a id="sym-1368225"></a>

## FCharacterMovementComponentAsyncOutput::FCharacterMovementComponentAsyncOutput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 165 · function

```
FCharacterMovementComponentAsyncOutput::FCharacterMovementComponentAsyncOutput(TUniquePtr<FCharacterOutput> && InCharacterOutput)
```

AST · строки 165–170

```
166 Инициализирует — : FSimCallbackOutput() , CharacterOutput(MoveTemp(InCharacterOutput)) , bIsValid(false)
169 Пустое тело функции.
```

<a id="sym-1368226"></a>

## FCharacterMovementComponentAsyncOutput::~FCharacterMovementComponentAsyncOutput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 172 · prototype

```
FCharacterMovementComponentAsyncOutput::~FCharacterMovementComponentAsyncOutput()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368227"></a>

## FCharacterMovementComponentAsyncOutput::Reset

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 175 · function

```
void FCharacterMovementComponentAsyncOutput::Reset()
```

Выполняет присваивание bIsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в bIsValid значение false
```

<a id="sym-1368228"></a>

## FCharacterMovementComponentAsyncOutput::Copy

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 177 · prototype

```
void FCharacterMovementComponentAsyncOutput::Copy(const FCharacterMovementComponentAsyncOutput & Value)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319091)

<a id="sym-1368229"></a>

## FCharacterMovementComponentAsyncOutput::IsValid

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 179 · function

```
bool FCharacterMovementComponentAsyncOutput::IsValid() const
```

AST · строки 179–179

```
179 Возвращает bIsValid
```

<a id="sym-1368230"></a>

## FCharacterMovementComponentAsyncOutput::GetDeltaRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 181 · prototype

```
FRotator FCharacterMovementComponentAsyncOutput::GetDeltaRotation(const FRotator & InRotationRate,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319092)

<a id="sym-1368231"></a>

## FCharacterMovementComponentAsyncOutput::GetAxisDeltaRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 182 · prototype

```
float FCharacterMovementComponentAsyncOutput::GetAxisDeltaRotation(float InAxisRotationRate,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319093)

<a id="sym-1368232"></a>

## FCachedMovementBaseAsyncData::Validate

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 264 · function

```
void FCachedMovementBaseAsyncData::Validate(const FCharacterMovementComponentAsyncOutput & Output) const
```

Передаёт управление ensure с аргументами Output.NewMovementBase == CachedMovementBase. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает ensure(Output.NewMovementBase == CachedMovementBase)
```

<a id="sym-1368233"></a>

## FRootMotionAsyncData::Clear

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 283 · function

```
void FRootMotionAsyncData::Clear()
```

AST · строки 283–295

```
285 Записывает в TimeAccumulated значение 0.f
286 Записывает в bHasAnimRootMotion значение false
287 Записывает в bHasOverrideRootMotion значение false
288 Записывает в bHasOverrideWithIgnoreZAccumulate значение false
289 Записывает в bHasAdditiveRootMotion значение false
290 Записывает в bUseSensitiveLiftoff значение false
291 Записывает в AdditiveVelocity значение FVector::ZeroVector
292 Записывает в OverrideVelocity значение FVector::ZeroVector
293 Записывает в OverrideRotation значение FQuat::Identity
294 Записывает в AnimTransform значение FTransform::Identity
```

<a id="sym-1368234"></a>

## FRootMotionAsyncData::FRootMotionAsyncData

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 297 · function

```
FRootMotionAsyncData::FRootMotionAsyncData()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает Clear()
```

<a id="sym-1368235"></a>

## FCharacterAsyncInput::~FCharacterAsyncInput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 306 · prototype

```
FCharacterAsyncInput::~FCharacterAsyncInput()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368236"></a>

## FCharacterAsyncInput::FaceRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 320 · prototype

```
void FCharacterAsyncInput::FaceRotation(FRotator NewControlRotation,float DeltaTime,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319083)

<a id="sym-1368237"></a>

## FCharacterAsyncInput::CheckJumpInput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 321 · prototype

```
void FCharacterAsyncInput::CheckJumpInput(float DeltaSeconds,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319084)

<a id="sym-1368238"></a>

## FCharacterAsyncInput::ClearJumpInput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 322 · prototype

```
void FCharacterAsyncInput::ClearJumpInput(float DeltaSeconds,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319085)

<a id="sym-1368239"></a>

## FCharacterAsyncInput::CanJump

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 323 · prototype

```
bool FCharacterAsyncInput::CanJump(const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319086)

<a id="sym-1368240"></a>

## FCharacterAsyncInput::ResetJumpState

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 324 · prototype

```
void FCharacterAsyncInput::ResetJumpState(const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319087)

<a id="sym-1368241"></a>

## FCharacterAsyncInput::OnMovementModeChanged

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 325 · prototype

```
void FCharacterAsyncInput::OnMovementModeChanged(EMovementMode PrevMovementMode,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output,uint8 PreviousCustomMode=0)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319088)

<a id="sym-1368242"></a>

## FUpdatedComponentAsyncInput::~FUpdatedComponentAsyncInput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 331 · prototype

```
FUpdatedComponentAsyncInput::~FUpdatedComponentAsyncInput()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368243"></a>

## FUpdatedComponentAsyncInput::MoveComponent

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 334 · prototype

```
bool FUpdatedComponentAsyncInput::MoveComponent(const FVector & Delta,const FQuat & NewRotationQuat,bool bSweep,FHitResult * OutHit,EMoveComponentFlags MoveFlags,ETeleportType Teleport,const FCharacterMovementComponentAsyncInput & Input,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319022)

Комментарий исходника

```
base Implementation from PrimitiveComponent, this will be wrong if UpdatedComponent is SceneComponent.
```

<a id="sym-1368244"></a>

## FUpdatedComponentAsyncInput::AreSymmetricRotations

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 335 · prototype

```
bool FUpdatedComponentAsyncInput::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319023)

<a id="sym-1368245"></a>

## FUpdatedComponentAsyncInput::PullBackHit

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 338 · prototype

```
void FUpdatedComponentAsyncInput::PullBackHit(FHitResult & Hit,const FVector & Start,const FVector & End,const float Dist)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319024)

Комментарий исходника

```
TODO Dedupe with PrimitiveComponent where possible
```

<a id="sym-1368246"></a>

## FUpdatedComponentAsyncInput::ShouldCheckOverlapFlagToQueueOverlaps

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 339 · prototype

```
bool FUpdatedComponentAsyncInput::ShouldCheckOverlapFlagToQueueOverlaps(const UPrimitiveComponent & ThisComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319025)

<a id="sym-1368247"></a>

## FUpdatedComponentAsyncInput::ShouldIgnoreHitResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 340 · prototype

```
bool FUpdatedComponentAsyncInput::ShouldIgnoreHitResult(const UWorld * InWorld,FHitResult const & TestHit,FVector const & MovementDirDenormalized,const AActor * MovingActor,EMoveComponentFlags MoveFlags)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319026)

<a id="sym-1368248"></a>

## FUpdatedComponentAsyncInput::ShouldIgnoreOverlapResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 341 · prototype

```
bool FUpdatedComponentAsyncInput::ShouldIgnoreOverlapResult(const UWorld * World,const AActor * ThisActor,const UPrimitiveComponent & ThisComponent,const AActor * OtherActor,const UPrimitiveComponent & OtherComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319027)

<a id="sym-1368249"></a>

## FUpdatedComponentAsyncInput::GetForwardVector

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 343 · function

```
FVector FUpdatedComponentAsyncInput::GetForwardVector() const
```

AST · строки 343–343

```
343 Возвращает GetRotation().GetAxisX()
```

<a id="sym-1368250"></a>

## FUpdatedComponentAsyncInput::GetRightVector

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 344 · function

```
FVector FUpdatedComponentAsyncInput::GetRightVector() const
```

AST · строки 344–344

```
344 Возвращает GetRotation().GetAxisY()
```

<a id="sym-1368251"></a>

## FUpdatedComponentAsyncInput::GetUpVector

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 345 · function

```
FVector FUpdatedComponentAsyncInput::GetUpVector() const
```

AST · строки 345–345

```
345 Возвращает GetRotation().GetAxisZ()
```

<a id="sym-1368252"></a>

## FUpdatedComponentAsyncInput::SetPosition

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 348 · prototype

```
void FUpdatedComponentAsyncInput::SetPosition(const FVector & Position) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319028)

Комментарий исходника

```
Async API, physics thread only.
```

<a id="sym-1368253"></a>

## FUpdatedComponentAsyncInput::GetPosition

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 349 · prototype

```
FVector FUpdatedComponentAsyncInput::GetPosition() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319029)

<a id="sym-1368254"></a>

## FUpdatedComponentAsyncInput::SetRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 350 · prototype

```
void FUpdatedComponentAsyncInput::SetRotation(const FQuat & Rotation) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319030)

<a id="sym-1368255"></a>

## FUpdatedComponentAsyncInput::GetRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 351 · prototype

```
FQuat FUpdatedComponentAsyncInput::GetRotation() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319031)

<a id="sym-1368256"></a>

## FCharacterMovementGTInputs::UpdateOutput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 381 · function

```
void FCharacterMovementGTInputs::UpdateOutput(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 381–389

```
383 Записывает в Output.bWantsToCrouch значение bWantsToCrouch
384 Если (bValidMovementMode)
386   Записывает в Output.MovementMode значение MovementMode
388 Записывает в Output.CharacterOutput->bPressedJump значение bPressedJump
```

<a id="sym-1368257"></a>

## FCharacterMovementComponentAsyncInput::~FCharacterMovementComponentAsyncInput

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 492 · prototype

```
FCharacterMovementComponentAsyncInput::~FCharacterMovementComponentAsyncInput()
```

Явное объявление · строки 492–492

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368258"></a>

## FCharacterMovementComponentAsyncInput::Initialize

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 495 · function

```
void FCharacterMovementComponentAsyncInput::Initialize()
```

AST · строки 495–499

```
497 Записывает в CharacterInput значение MakeUnique<FCharacterInput>()
498 Записывает в UpdatedComponentInput значение MakeUnique<FUpdatedComponentInput>()
```

<a id="sym-1368259"></a>

## FCharacterMovementComponentAsyncInput::Reset

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 501 · function

```
void FCharacterMovementComponentAsyncInput::Reset()
```

AST · строки 501–508

```
504 Записывает в bInitialized значение false
505 Вызывает CharacterInput.Reset()
506 Вызывает UpdatedComponentInput.Reset()
507 Вызывает AsyncSimState.Reset()
```

<a id="sym-1368260"></a>

## FCharacterMovementComponentAsyncInput::UpdateAsyncStateFromGTInputs_Internal

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 510 · function

```
void FCharacterMovementComponentAsyncInput::UpdateAsyncStateFromGTInputs_Internal() const
```

Передаёт управление GTInputs.UpdateOutput с аргументами *AsyncSimState. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает GTInputs.UpdateOutput(*AsyncSimState)
```

<a id="sym-1368261"></a>

## FCharacterMovementComponentAsyncInput::Simulate

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 516 · prototype

```
void FCharacterMovementComponentAsyncInput::Simulate(const float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318979)

Комментарий исходника

```
Entry point of async tick
```

<a id="sym-1368262"></a>

## FCharacterMovementComponentAsyncInput::ControlledCharacterMove

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 519 · prototype

```
void FCharacterMovementComponentAsyncInput::ControlledCharacterMove(const float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318980)

Комментарий исходника

```
TODO organize these
```

<a id="sym-1368263"></a>

## FCharacterMovementComponentAsyncInput::PerformMovement

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 520 · prototype

```
void FCharacterMovementComponentAsyncInput::PerformMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318981)

<a id="sym-1368264"></a>

## FCharacterMovementComponentAsyncInput::MaybeUpdateBasedMovement

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 521 · prototype

```
void FCharacterMovementComponentAsyncInput::MaybeUpdateBasedMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318982)

<a id="sym-1368265"></a>

## FCharacterMovementComponentAsyncInput::UpdateBasedMovement

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 522 · prototype

```
void FCharacterMovementComponentAsyncInput::UpdateBasedMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318983)

<a id="sym-1368266"></a>

## FCharacterMovementComponentAsyncInput::StartNewPhysics

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 523 · prototype

```
void FCharacterMovementComponentAsyncInput::StartNewPhysics(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318984)

<a id="sym-1368267"></a>

## FCharacterMovementComponentAsyncInput::PhysWalking

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 524 · prototype

```
void FCharacterMovementComponentAsyncInput::PhysWalking(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318985)

<a id="sym-1368268"></a>

## FCharacterMovementComponentAsyncInput::PhysFalling

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 525 · prototype

```
void FCharacterMovementComponentAsyncInput::PhysFalling(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318986)

<a id="sym-1368269"></a>

## FCharacterMovementComponentAsyncInput::PhysicsRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 526 · prototype

```
void FCharacterMovementComponentAsyncInput::PhysicsRotation(float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318987)

<a id="sym-1368270"></a>

## FCharacterMovementComponentAsyncInput::MoveAlongFloor

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 527 · prototype

```
void FCharacterMovementComponentAsyncInput::MoveAlongFloor(const FVector & InVelocity,float DeltaSeconds,FStepDownResult * OutStepDownResult,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318988)

<a id="sym-1368271"></a>

## FCharacterMovementComponentAsyncInput::ComputeGroundMovementDelta

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 528 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ComputeGroundMovementDelta(const FVector & Delta,const FHitResult & RampHit,const bool bHitFromLineTrace,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318989)

<a id="sym-1368272"></a>

## FCharacterMovementComponentAsyncInput::CanCrouchInCurrentState

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 529 · prototype

```
bool FCharacterMovementComponentAsyncInput::CanCrouchInCurrentState(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318990)

<a id="sym-1368273"></a>

## FCharacterMovementComponentAsyncInput::ConstrainInputAcceleration

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 530 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ConstrainInputAcceleration(FVector InputAcceleration,const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318991)

<a id="sym-1368274"></a>

## FCharacterMovementComponentAsyncInput::ScaleInputAcceleration

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 531 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ScaleInputAcceleration(FVector InputAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318992)

<a id="sym-1368275"></a>

## FCharacterMovementComponentAsyncInput::ComputeAnalogInputModifier

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 532 · prototype

```
float FCharacterMovementComponentAsyncInput::ComputeAnalogInputModifier(FVector Acceleration) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318993)

<a id="sym-1368276"></a>

## FCharacterMovementComponentAsyncInput::ConstrainLocationToPlane

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 533 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ConstrainLocationToPlane(FVector Location) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318996)

<a id="sym-1368277"></a>

## FCharacterMovementComponentAsyncInput::ConstrainDirectionToPlane

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 534 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ConstrainDirectionToPlane(FVector Direction) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318994)

<a id="sym-1368278"></a>

## FCharacterMovementComponentAsyncInput::ConstrainNormalToPlane

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 535 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ConstrainNormalToPlane(FVector Normal) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318995)

<a id="sym-1368279"></a>

## FCharacterMovementComponentAsyncInput::MaintainHorizontalGroundVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 536 · prototype

```
void FCharacterMovementComponentAsyncInput::MaintainHorizontalGroundVelocity(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318997)

<a id="sym-1368280"></a>

## FCharacterMovementComponentAsyncInput::MoveUpdatedComponent

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 537 · prototype

```
bool FCharacterMovementComponentAsyncInput::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FCharacterMovementComponentAsyncOutput & Output,FHitResult * OutHitResult=nullptr,ETeleportType TeleportType=ETeleportType::None) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318998)

<a id="sym-1368281"></a>

## FCharacterMovementComponentAsyncInput::SafeMoveUpdatedComponent

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 538 · prototype

```
bool FCharacterMovementComponentAsyncInput::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,FCharacterMovementComponentAsyncOutput & Output,ETeleportType Teleport=ETeleportType::None) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318999)

<a id="sym-1368282"></a>

## FCharacterMovementComponentAsyncInput::ApplyAccumulatedForces

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 539 · prototype

```
void FCharacterMovementComponentAsyncInput::ApplyAccumulatedForces(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1319000)

<a id="sym-1368283"></a>

## FCharacterMovementComponentAsyncInput::ClearAccumulatedForces

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 540 · prototype

```
void FCharacterMovementComponentAsyncInput::ClearAccumulatedForces(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319001)

<a id="sym-1368284"></a>

## FCharacterMovementComponentAsyncInput::SetMovementMode

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 541 · prototype

```
void FCharacterMovementComponentAsyncInput::SetMovementMode(EMovementMode NewMovementMode,FCharacterMovementComponentAsyncOutput & Output,uint8 NewCustomMode=0) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319002)

<a id="sym-1368285"></a>

## FCharacterMovementComponentAsyncInput::OnMovementModeChanged

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 542 · prototype

```
void FCharacterMovementComponentAsyncInput::OnMovementModeChanged(EMovementMode PreviousMovementMode,uint8 PreviousCustomMode,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319003)

<a id="sym-1368286"></a>

## FCharacterMovementComponentAsyncInput::FindFloor

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 543 · prototype

```
void FCharacterMovementComponentAsyncInput::FindFloor(const FVector & CapsuleLocation,FFindFloorResult & OutFloorResult,bool bCanUseCachedLocation,FCharacterMovementComponentAsyncOutput & Output,const FHitResult * DownwardSweepResult=nullptr) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319004)

<a id="sym-1368287"></a>

## FCharacterMovementComponentAsyncInput::ComputeFloorDist

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 544 · prototype

```
void FCharacterMovementComponentAsyncInput::ComputeFloorDist(const FVector & CapsuleLocation,float LineDistance,float SweepDistance,FFindFloorResult & OutFloorResult,float SweepRadius,FCharacterMovementComponentAsyncOutput & Output,const FHitResult * DownwardSweepResult=nullptr) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319005)

<a id="sym-1368288"></a>

## FCharacterMovementComponentAsyncInput::FloorSweepTest

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 545 · prototype

```
bool FCharacterMovementComponentAsyncInput::FloorSweepTest(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319006)

<a id="sym-1368289"></a>

## FCharacterMovementComponentAsyncInput::IsWithinEdgeTolerance

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 546 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsWithinEdgeTolerance(const FVector & CapsuleLocation,const FVector & TestImpactPoint,const float CapsuleRadius) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319007)

<a id="sym-1368290"></a>

## FCharacterMovementComponentAsyncInput::IsWalkable

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 547 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsWalkable(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319008)

<a id="sym-1368291"></a>

## FCharacterMovementComponentAsyncInput::UpdateCharacterStateAfterMovement

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 548 · prototype

```
void FCharacterMovementComponentAsyncInput::UpdateCharacterStateAfterMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319009)

<a id="sym-1368292"></a>

## FCharacterMovementComponentAsyncInput::GetSimulationTimeStep

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 549 · prototype

```
float FCharacterMovementComponentAsyncInput::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319010)

<a id="sym-1368293"></a>

## FCharacterMovementComponentAsyncInput::CalcVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 550 · prototype

```
void FCharacterMovementComponentAsyncInput::CalcVelocity(float DeltaTime,float Friction,bool bFluid,float BrakingDeceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319011)

<a id="sym-1368294"></a>

## FCharacterMovementComponentAsyncInput::ApplyRequestedMove

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 551 · prototype

```
bool FCharacterMovementComponentAsyncInput::ApplyRequestedMove(float DeltaTime,float MaxAccel,float MaxSpeed,float Friction,float BrakingDeceleration,FVector & OutAcceleration,float & OutRequestedSpeed,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319012)

<a id="sym-1368295"></a>

## FCharacterMovementComponentAsyncInput::ShouldComputeAccelerationToReachRequestedVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 552 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldComputeAccelerationToReachRequestedVelocity(const float RequestedSpeed,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319013)

<a id="sym-1368296"></a>

## FCharacterMovementComponentAsyncInput::GetMinAnalogSpeed

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 553 · prototype

```
float FCharacterMovementComponentAsyncInput::GetMinAnalogSpeed(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319014)

<a id="sym-1368297"></a>

## FCharacterMovementComponentAsyncInput::GetMaxBrakingDeceleration

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 554 · prototype

```
float FCharacterMovementComponentAsyncInput::GetMaxBrakingDeceleration(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319015)

<a id="sym-1368298"></a>

## FCharacterMovementComponentAsyncInput::ApplyVelocityBraking

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 555 · prototype

```
void FCharacterMovementComponentAsyncInput::ApplyVelocityBraking(float DeltaTime,float Friction,float BrakingDeceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319016)

<a id="sym-1368299"></a>

## FCharacterMovementComponentAsyncInput::GetPenetrationAdjustment

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 556 · prototype

```
FVector FCharacterMovementComponentAsyncInput::GetPenetrationAdjustment(FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319017)

<a id="sym-1368300"></a>

## FCharacterMovementComponentAsyncInput::ResolvePenetration

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 557 · prototype

```
bool FCharacterMovementComponentAsyncInput::ResolvePenetration(const FVector & Adjustment,const FHitResult & Hit,const FQuat & NewRotation,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319018)

<a id="sym-1368301"></a>

## FCharacterMovementComponentAsyncInput::HandleImpact

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 558 · prototype

```
void FCharacterMovementComponentAsyncInput::HandleImpact(const FHitResult & Impact,FCharacterMovementComponentAsyncOutput & Output,float TimeSlice=0.0f,const FVector & MoveDelta=FVector::ZeroVector) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319032)

<a id="sym-1368302"></a>

## FCharacterMovementComponentAsyncInput::SlideAlongSurface

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 559 · prototype

```
float FCharacterMovementComponentAsyncInput::SlideAlongSurface(const FVector & Delta,float Time,const FVector & InNormal,FHitResult & Hit,bool bHandleImpact,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319033)

<a id="sym-1368303"></a>

## FCharacterMovementComponentAsyncInput::ComputeSlideVector

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 560 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319034)

<a id="sym-1368304"></a>

## FCharacterMovementComponentAsyncInput::HandleSlopeBoosting

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 561 · prototype

```
FVector FCharacterMovementComponentAsyncInput::HandleSlopeBoosting(const FVector & SlideResult,const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319035)

<a id="sym-1368305"></a>

## FCharacterMovementComponentAsyncInput::OnCharacterStuckInGeometry

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 562 · prototype

```
void FCharacterMovementComponentAsyncInput::OnCharacterStuckInGeometry(const FHitResult * Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319036)

<a id="sym-1368306"></a>

## FCharacterMovementComponentAsyncInput::CanStepUp

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 563 · prototype

```
bool FCharacterMovementComponentAsyncInput::CanStepUp(const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319037)

<a id="sym-1368307"></a>

## FCharacterMovementComponentAsyncInput::StepUp

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 564 · prototype

```
bool FCharacterMovementComponentAsyncInput::StepUp(const FVector & GravDir,const FVector & Delta,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output,FStepDownResult * OutStepDownResult=nullptr) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319038)

<a id="sym-1368308"></a>

## FCharacterMovementComponentAsyncInput::CanWalkOffLedges

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 565 · prototype

```
bool FCharacterMovementComponentAsyncInput::CanWalkOffLedges(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319039)

<a id="sym-1368309"></a>

## FCharacterMovementComponentAsyncInput::GetLedgeMove

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 566 · prototype

```
FVector FCharacterMovementComponentAsyncInput::GetLedgeMove(const FVector & OldLocation,const FVector & Delta,const FVector & GravDir,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319040)

<a id="sym-1368310"></a>

## FCharacterMovementComponentAsyncInput::CheckLedgeDirection

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 567 · prototype

```
bool FCharacterMovementComponentAsyncInput::CheckLedgeDirection(const FVector & OldLocation,const FVector & SideStep,const FVector & GravDir,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319041)

<a id="sym-1368311"></a>

## FCharacterMovementComponentAsyncInput::GetPawnCapsuleExtent

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 568 · prototype

```
FVector FCharacterMovementComponentAsyncInput::GetPawnCapsuleExtent(const EShrinkCapsuleExtent ShrinkMode,const float CustomShrinkAmount,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319042)

<a id="sym-1368312"></a>

## FCharacterMovementComponentAsyncInput::GetPawnCapsuleCollisionShape

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 569 · prototype

```
FCollisionShape FCharacterMovementComponentAsyncInput::GetPawnCapsuleCollisionShape(const EShrinkCapsuleExtent ShrinkMode,FCharacterMovementComponentAsyncOutput & Output,const float CustomShrinkAmount=0.0f) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319043)

<a id="sym-1368313"></a>

## FCharacterMovementComponentAsyncInput::TwoWallAdjust

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 570 · prototype

```
void FCharacterMovementComponentAsyncInput::TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319044)

<a id="sym-1368314"></a>

## FCharacterMovementComponentAsyncInput::RevertMove

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 571 · prototype

```
void FCharacterMovementComponentAsyncInput::RevertMove(const FVector & OldLocation,UPrimitiveComponent * OldBase,const FVector & PreviousBaseLocation,const FFindFloorResult & OldFloor,bool bFailMove,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319045)

<a id="sym-1368315"></a>

## FCharacterMovementComponentAsyncInput::GetTeleportType

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 572 · prototype

```
ETeleportType FCharacterMovementComponentAsyncInput::GetTeleportType(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319046)

<a id="sym-1368316"></a>

## FCharacterMovementComponentAsyncInput::HandleWalkingOffLedge

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 573 · prototype

```
void FCharacterMovementComponentAsyncInput::HandleWalkingOffLedge(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319047)

<a id="sym-1368317"></a>

## FCharacterMovementComponentAsyncInput::ShouldCatchAir

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 574 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldCatchAir(const FFindFloorResult & OldFloor,const FFindFloorResult & NewFloor) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319048)

<a id="sym-1368318"></a>

## FCharacterMovementComponentAsyncInput::StartFalling

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 575 · prototype

```
void FCharacterMovementComponentAsyncInput::StartFalling(int32 Iterations,float remainingTime,float timeTick,const FVector & Delta,const FVector & subLoc,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319049)

<a id="sym-1368319"></a>

## FCharacterMovementComponentAsyncInput::AdjustFloorHeight

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 576 · prototype

```
void FCharacterMovementComponentAsyncInput::AdjustFloorHeight(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319051)

<a id="sym-1368320"></a>

## FCharacterMovementComponentAsyncInput::SetBaseFromFloor

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 577 · prototype

```
void FCharacterMovementComponentAsyncInput::SetBaseFromFloor(const FFindFloorResult & FloorResult,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319050)

<a id="sym-1368321"></a>

## FCharacterMovementComponentAsyncInput::ShouldComputePerchResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 578 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldComputePerchResult(const FHitResult & InHit,FCharacterMovementComponentAsyncOutput & Output,bool bCheckRadius=true) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319052)

<a id="sym-1368322"></a>

## FCharacterMovementComponentAsyncInput::ComputePerchResult

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 579 · prototype

```
bool FCharacterMovementComponentAsyncInput::ComputePerchResult(const float TestRadius,const FHitResult & InHit,const float InMaxFloorDist,FFindFloorResult & OutPerchFloorResult,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319053)

<a id="sym-1368323"></a>

## FCharacterMovementComponentAsyncInput::GetPerchRadiusThreshold

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 580 · prototype

```
float FCharacterMovementComponentAsyncInput::GetPerchRadiusThreshold() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319054)

<a id="sym-1368324"></a>

## FCharacterMovementComponentAsyncInput::GetValidPerchRadius

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 581 · prototype

```
float FCharacterMovementComponentAsyncInput::GetValidPerchRadius(const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319055)

<a id="sym-1368325"></a>

## FCharacterMovementComponentAsyncInput::CheckFall

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 582 · prototype

```
bool FCharacterMovementComponentAsyncInput::CheckFall(const FFindFloorResult & OldFloor,const FHitResult & Hit,const FVector & Delta,const FVector & OldLocation,float remainingTime,float timeTick,int32 Iterations,bool bMustJump,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319056)

<a id="sym-1368326"></a>

## FCharacterMovementComponentAsyncInput::GetFallingLateralAcceleration

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 583 · prototype

```
FVector FCharacterMovementComponentAsyncInput::GetFallingLateralAcceleration(float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319057)

<a id="sym-1368327"></a>

## FCharacterMovementComponentAsyncInput::GetAirControl

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 584 · prototype

```
FVector FCharacterMovementComponentAsyncInput::GetAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319082)

<a id="sym-1368328"></a>

## FCharacterMovementComponentAsyncInput::BoostAirControl

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 585 · prototype

```
float FCharacterMovementComponentAsyncInput::BoostAirControl(float DeltaTime,float TickAirControl,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319058)

<a id="sym-1368329"></a>

## FCharacterMovementComponentAsyncInput::ShouldLimitAirControl

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 586 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldLimitAirControl(float DeltaTime,const FVector & FallAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319059)

<a id="sym-1368330"></a>

## FCharacterMovementComponentAsyncInput::LimitAirControl

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 587 · prototype

```
FVector FCharacterMovementComponentAsyncInput::LimitAirControl(float DeltaTime,const FVector & FallAcceleration,const FHitResult & HitResult,bool bCheckForValidLandingSpot,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319060)

<a id="sym-1368331"></a>

## FCharacterMovementComponentAsyncInput::RestorePreAdditiveRootMotionVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 588 · prototype

```
void FCharacterMovementComponentAsyncInput::RestorePreAdditiveRootMotionVelocity(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319078)

<a id="sym-1368332"></a>

## FCharacterMovementComponentAsyncInput::ApplyRootMotionToVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 589 · prototype

```
void FCharacterMovementComponentAsyncInput::ApplyRootMotionToVelocity(float deltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319079)

<a id="sym-1368333"></a>

## FCharacterMovementComponentAsyncInput::NewFallVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 590 · prototype

```
FVector FCharacterMovementComponentAsyncInput::NewFallVelocity(const FVector & InitialVelocity,const FVector & Gravity,float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319061)

<a id="sym-1368334"></a>

## FCharacterMovementComponentAsyncInput::IsValidLandingSpot

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 591 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsValidLandingSpot(const FVector & CapsuleLocation,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319062)

<a id="sym-1368335"></a>

## FCharacterMovementComponentAsyncInput::ProcessLanded

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 592 · prototype

```
void FCharacterMovementComponentAsyncInput::ProcessLanded(const FHitResult & Hit,float remainingTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319063)

<a id="sym-1368336"></a>

## FCharacterMovementComponentAsyncInput::SetPostLandedPhysics

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 593 · prototype

```
void FCharacterMovementComponentAsyncInput::SetPostLandedPhysics(const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319064)

<a id="sym-1368337"></a>

## FCharacterMovementComponentAsyncInput::SetDefaultMovementMode

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 594 · prototype

```
void FCharacterMovementComponentAsyncInput::SetDefaultMovementMode(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319065)

<a id="sym-1368338"></a>

## FCharacterMovementComponentAsyncInput::ShouldCheckForValidLandingSpot

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 595 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldCheckForValidLandingSpot(float DeltaTime,const FVector & Delta,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319066)

<a id="sym-1368339"></a>

## FCharacterMovementComponentAsyncInput::ComputeOrientToMovementRotation

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 596 · prototype

```
FRotator FCharacterMovementComponentAsyncInput::ComputeOrientToMovementRotation(const FRotator & CurrentRotation,float DeltaTime,FRotator & DeltaRotation,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319077)

<a id="sym-1368340"></a>

## FCharacterMovementComponentAsyncInput::ShouldRemainVertical

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 597 · prototype

```
bool FCharacterMovementComponentAsyncInput::ShouldRemainVertical(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319067)

<a id="sym-1368341"></a>

## FCharacterMovementComponentAsyncInput::CanAttemptJump

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 598 · prototype

```
bool FCharacterMovementComponentAsyncInput::CanAttemptJump(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319068)

<a id="sym-1368342"></a>

## FCharacterMovementComponentAsyncInput::DoJump

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 599 · prototype

```
bool FCharacterMovementComponentAsyncInput::DoJump(bool bReplayingMoves,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319069)

<a id="sym-1368343"></a>

## FCharacterMovementComponentAsyncInput::IsJumpAllowed

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 602 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsJumpAllowed() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319070)

Комментарий исходника

```
UNavMovementComponent (super class) impl
```

<a id="sym-1368344"></a>

## FCharacterMovementComponentAsyncInput::GetMaxSpeed

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 604 · prototype

```
float FCharacterMovementComponentAsyncInput::GetMaxSpeed(FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319071)

<a id="sym-1368345"></a>

## FCharacterMovementComponentAsyncInput::IsCrouching

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 605 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsCrouching(const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319072)

<a id="sym-1368346"></a>

## FCharacterMovementComponentAsyncInput::IsFalling

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 606 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsFalling(const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319073)

<a id="sym-1368347"></a>

## FCharacterMovementComponentAsyncInput::IsFlying

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 607 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsFlying(const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319074)

<a id="sym-1368348"></a>

## FCharacterMovementComponentAsyncInput::IsMovingOnGround

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 608 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsMovingOnGround(const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319075)

<a id="sym-1368349"></a>

## FCharacterMovementComponentAsyncInput::IsExceedingMaxSpeed

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 609 · prototype

```
bool FCharacterMovementComponentAsyncInput::IsExceedingMaxSpeed(float MaxSpeed,const FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319076)

<a id="sym-1368350"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_GetPenetrationAdjustment

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 613 · prototype

```
FVector FCharacterMovementComponentAsyncInput::MoveComponent_GetPenetrationAdjustment(FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319019)

Комментарий исходника

```
More from UMovementComponent, this is not impl ported from CharacterMovementComponent, but super class, so we can call Super:: in CMC impl.
TODO rename or re-organize this.
```

<a id="sym-1368351"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_SlideAlongSurface

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 614 · prototype

```
float FCharacterMovementComponentAsyncInput::MoveComponent_SlideAlongSurface(const FVector & Delta,float Time,const FVector & Normal,FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output,bool bHandleImpact=false) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319020)

<a id="sym-1368352"></a>

## FCharacterMovementComponentAsyncInput::MoveComponent_ComputeSlideVector

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 615 · prototype

```
FVector FCharacterMovementComponentAsyncInput::MoveComponent_ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319021)

<a id="sym-1368353"></a>

## FCharacterMovementComponentAsyncInput::ConstrainAnimRootMotionVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 618 · prototype

```
FVector FCharacterMovementComponentAsyncInput::ConstrainAnimRootMotionVelocity(const FVector & RootMotionVelocity,const FVector & CurrentVelocity,FCharacterMovementComponentAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319080)

Комментарий исходника

```
Root Motion Stuff
```

<a id="sym-1368354"></a>

## FCharacterMovementComponentAsyncInput::CalcAnimRootMotionVelocity

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 619 · prototype

```
FVector FCharacterMovementComponentAsyncInput::CalcAnimRootMotionVelocity(const FVector & RootMotionDeltaMove,float DeltaSeconds,const FVector & CurrentVelocity) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319081)

<a id="sym-1368355"></a>

## FCharacterMovementComponentAsyncInput::GetRotationRate

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 621 · function

```
const FRotator & FCharacterMovementComponentAsyncInput::GetRotationRate(const FCharacterMovementComponentAsyncOutput & Output) const
```

Выбирает возвращаемое выражение по условию Output.bUsingModifiedRotationRate. При истинном условии вычисляется Output.ModifiedRotationRate, при ложном — RotationRate.

Границы Ctags · строки 621–621

```
621 Возвращает Output.bUsingModifiedRotationRate ? Output.ModifiedRotationRate : RotationRate
```

<a id="sym-1368356"></a>

## FCharacterMovementComponentAsyncCallback::GetFNameForStatId

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 627 · prototype

```
FName FCharacterMovementComponentAsyncCallback::GetFNameForStatId() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319089)

<a id="sym-1368357"></a>

## FCharacterMovementComponentAsyncCallback::OnPreSimulate_Internal

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 629 · prototype

```
void FCharacterMovementComponentAsyncCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319090)

<a id="sym-1368358"></a>

## PreSimulateImpl

Source/Runtime/Engine/Public/CharacterMovementComponentAsync.h, строка 634 · function

```
void PreSimulateImpl(FAsyncCallback & Callback)
```

AST · строки 634–663

```
636 Объявляет — const FAsyncCallbackInput* Input = Callback.GetConsumerInput_Internal();
637 Если (Input && Input->bInitialized)
640   Вызывает Input->UpdateAsyncStateFromGTInputs_Internal()
643   Если (Input->AsyncSimState->CharacterOutput->bClearJumpInput)
645     Если (Input->GTInputs.bPressedJump == false)
648       Записывает в Input->AsyncSimState->CharacterOutput->bClearJumpInput значение false
650     Иначе
653       Записывает в Input->AsyncSimState->CharacterOutput->bPressedJump значение false
657   Вызывает Input->Simulate(Callback.GetDeltaTime_Internal(), static_cast<FAsyncCallbackOutput&>(*Input->AsyncSimState))
660   Объявляет — FAsyncCallbackOutput& Output = Callback.GetProducerOutputData_Internal();
661   Вызывает Output.Copy(static_cast<FAsyncCallbackOutput&>(*Input->AsyncSimState))
```

<a id="sym-1368359"></a>

## IPerformanceDataConsumer::FFrameData::FFrameData

Source/Runtime/Engine/Public/ChartCreation.h, строка 103 · function

```
IPerformanceDataConsumer::FFrameData::FFrameData()
```

AST · строки 103–126

```
104 Инициализирует — : DeltaSeconds(0.0) , TrueDeltaSeconds(0.0) , IdleSeconds(0.0) , IdleOvershootSeconds(0.0) , GameThreadTimeSeconds(0.0) , RenderThreadTimeSeconds(0.0) , RHIThreadTimeSeconds(0.0) , GPUTimeSeconds(0.0) , GameDriverTickFlushTimeSeconds(0.0) , DemoDriverTickFlushTimeSeconds(0.0) , DynamicResolutionScreenPercentage(0.0) , FlushAsyncLoadingTime(0.0) , FlushAsyncLoadingCount(0) , SyncLoadCount(0) , NumAsyncPackages(0) , bBinThisFrame(false) , bGameThreadBound(false) , bRenderThreadBound(false) , bRHIThreadBound(false) , bGPUBound(false) , HitchStatus(EFrameHitchType::NoHitch)
125 Пустое тело функции.
```

<a id="sym-1368360"></a>

## IPerformanceDataConsumer::StartCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 129 · prototype

```
void IPerformanceDataConsumer::StartCharting()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368361"></a>

## IPerformanceDataConsumer::ProcessFrame

Source/Runtime/Engine/Public/ChartCreation.h, строка 130 · prototype

```
void IPerformanceDataConsumer::ProcessFrame(const FFrameData & FrameData)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368362"></a>

## IPerformanceDataConsumer::StopCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 131 · prototype

```
void IPerformanceDataConsumer::StopCharting()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368363"></a>

## IPerformanceDataConsumer::~IPerformanceDataConsumer

Source/Runtime/Engine/Public/ChartCreation.h, строка 132 · prototype

```
IPerformanceDataConsumer::~IPerformanceDataConsumer()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368364"></a>

## FPerformanceTrackingChart::FPerformanceTrackingChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 146 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPerformanceTrackingChart::FPerformanceTrackingChart(const FPerformanceTrackingChart &)
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368365"></a>

## FPerformanceTrackingChart::operator =

Source/Runtime/Engine/Public/ChartCreation.h, строка 147 · prototype

```
FPerformanceTrackingChart & FPerformanceTrackingChart::operator =(const FPerformanceTrackingChart &)
```

Явное объявление · строки 147–147

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1368366"></a>

## FPerformanceTrackingChart::FPerformanceTrackingChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 261 · prototype

```
FPerformanceTrackingChart::FPerformanceTrackingChart()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319121)

<a id="sym-1368367"></a>

## FPerformanceTrackingChart::FPerformanceTrackingChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 262 · prototype

```
FPerformanceTrackingChart::FPerformanceTrackingChart(const FDateTime & InStartTime,const FString & InChartLabel)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319120)

<a id="sym-1368368"></a>

## FPerformanceTrackingChart::~FPerformanceTrackingChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 263 · prototype

```
FPerformanceTrackingChart::~FPerformanceTrackingChart()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319122)

<a id="sym-1368369"></a>

## FPerformanceTrackingChart::Reset

Source/Runtime/Engine/Public/ChartCreation.h, строка 266 · prototype

```
void FPerformanceTrackingChart::Reset(const FDateTime & InStartTime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319123)

Комментарий исходника

```
Discard all accumulated data
```

<a id="sym-1368370"></a>

## FPerformanceTrackingChart::AccumulateWith

Source/Runtime/Engine/Public/ChartCreation.h, строка 268 · prototype

```
void FPerformanceTrackingChart::AccumulateWith(const FPerformanceTrackingChart & Chart)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319124)

<a id="sym-1368371"></a>

## FPerformanceTrackingChart::GetTotalTime

Source/Runtime/Engine/Public/ChartCreation.h, строка 270 · function

```
double FPerformanceTrackingChart::GetTotalTime() const
```

Возвращает результат FrametimeHistogram.GetSumOfAllMeasures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FrametimeHistogram.GetSumOfAllMeasures()
```

<a id="sym-1368372"></a>

## FPerformanceTrackingChart::GetNumFrames

Source/Runtime/Engine/Public/ChartCreation.h, строка 275 · function

```
int64 FPerformanceTrackingChart::GetNumFrames() const
```

Возвращает результат FrametimeHistogram.GetNumMeasurements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FrametimeHistogram.GetNumMeasurements()
```

<a id="sym-1368373"></a>

## FPerformanceTrackingChart::GetAverageFramerate

Source/Runtime/Engine/Public/ChartCreation.h, строка 280 · function

```
double FPerformanceTrackingChart::GetAverageFramerate() const
```

AST · строки 280–283

```
282 Возвращает GetNumFrames() / GetTotalTime()
```

<a id="sym-1368374"></a>

## FPerformanceTrackingChart::GetNumHitches

Source/Runtime/Engine/Public/ChartCreation.h, строка 285 · function

```
int64 FPerformanceTrackingChart::GetNumHitches() const
```

Возвращает результат HitchTimeHistogram.GetNumMeasurements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает HitchTimeHistogram.GetNumMeasurements()
```

<a id="sym-1368375"></a>

## FPerformanceTrackingChart::GetTotalHitchFrameTime

Source/Runtime/Engine/Public/ChartCreation.h, строка 294 · prototype

```
double FPerformanceTrackingChart::GetTotalHitchFrameTime(bool bSubtractHitchThreshold=true) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319125)

Комментарий исходника

```
Sum of all recorded hitch lengths (in seconds)
@param bSubtractHitchThreshold Bias towards larger hitches by removing "acceptable" frame time
```

<a id="sym-1368376"></a>

## FPerformanceTrackingChart::GetPercentHitchTime

Source/Runtime/Engine/Public/ChartCreation.h, строка 296 · function

```
double FPerformanceTrackingChart::GetPercentHitchTime(bool bSubtractHitchThreshold=true) const
```

AST · строки 296–301

```
298 Объявляет — const double TotalTime = GetTotalTime();
299 Объявляет — const double TotalHitchTime = GetTotalHitchFrameTime(bSubtractHitchThreshold);
300 Возвращает (TotalTime > 0.0) ? ((TotalHitchTime * 100.0) / TotalTime) : 0.0
```

<a id="sym-1368377"></a>

## FPerformanceTrackingChart::GetPercentMissedVSync

Source/Runtime/Engine/Public/ChartCreation.h, строка 303 · function

```
double FPerformanceTrackingChart::GetPercentMissedVSync(int32 TargetFPS) const
```

AST · строки 303–308

```
305 Объявляет — const int64 TotalTargetFrames = static_cast<int64>(TargetFPS * GetTotalTime());
306 Объявляет — const int64 MissedFrames = FMath::Max<int64>(TotalTargetFrames - GetNumFrames(), 0);
307 Возвращает ((MissedFrames * 100.0) / (double)TotalTargetFrames)
```

<a id="sym-1368378"></a>

## FPerformanceTrackingChart::GetAvgHitchesPerMinute

Source/Runtime/Engine/Public/ChartCreation.h, строка 310 · function

```
double FPerformanceTrackingChart::GetAvgHitchesPerMinute() const
```

AST · строки 310–316

```
312 Объявляет — const double TotalTime = GetTotalTime();
313 Объявляет — const int32 TotalHitchCount = (int32)GetNumHitches();
315 Возвращает (TotalTime > 0.0) ? (TotalHitchCount / (TotalTime / 60.0f)) : 0.0
```

<a id="sym-1368379"></a>

## FPerformanceTrackingChart::GetAvgHitchFrameLength

Source/Runtime/Engine/Public/ChartCreation.h, строка 318 · function

```
double FPerformanceTrackingChart::GetAvgHitchFrameLength() const
```

Возвращает результат HitchTimeHistogram.GetAverageOfAllMeasures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает HitchTimeHistogram.GetAverageOfAllMeasures()
```

<a id="sym-1368380"></a>

## FPerformanceTrackingChart::GetPercentFramesIOBusy

Source/Runtime/Engine/Public/ChartCreation.h, строка 323 · prototype

```
double FPerformanceTrackingChart::GetPercentFramesIOBusy(int32 StartingBin=0) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319131)

<a id="sym-1368381"></a>

## FPerformanceTrackingChart::ChangeLabel

Source/Runtime/Engine/Public/ChartCreation.h, строка 325 · function

```
void FPerformanceTrackingChart::ChangeLabel(const FString & NewLabel)
```

Выполняет присваивание ChartLabel из NewLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в ChartLabel значение NewLabel
```

<a id="sym-1368382"></a>

## FPerformanceTrackingChart::DumpFPSChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 330 · prototype

```
void FPerformanceTrackingChart::DumpFPSChart(const FString & InMapName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319132)

<a id="sym-1368383"></a>

## FPerformanceTrackingChart::DumpChartToAnalyticsParams

Source/Runtime/Engine/Public/ChartCreation.h, строка 333 · prototype

```
void FPerformanceTrackingChart::DumpChartToAnalyticsParams(const FString & InMapName,TArray<struct FAnalyticsEventAttribute> & InParamArray,bool bIncludeClientHWInfo,bool bIncludeHistograms=true) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319135)

Комментарий исходника

```
Dumps the FPS chart information to an analytic event param array.
```

<a id="sym-1368384"></a>

## FPerformanceTrackingChart::DumpChartsToOutputLog

Source/Runtime/Engine/Public/ChartCreation.h, строка 337 · prototype

```
void FPerformanceTrackingChart::DumpChartsToOutputLog(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319133)

Комментарий исходника

```
Dumps the FPS chart information to the log.
```

<a id="sym-1368385"></a>

## FPerformanceTrackingChart::DumpChartsToHTML

Source/Runtime/Engine/Public/ChartCreation.h, строка 341 · prototype

```
void FPerformanceTrackingChart::DumpChartsToHTML(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName,const FString & HTMLFilename)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319155)

Комментарий исходника

```
Dumps the FPS chart information to HTML.
```

<a id="sym-1368386"></a>

## FPerformanceTrackingChart::DumpChartsToLogFile

Source/Runtime/Engine/Public/ChartCreation.h, строка 344 · prototype

```
void FPerformanceTrackingChart::DumpChartsToLogFile(double WallClockElapsed,const TArray<const FPerformanceTrackingChart * > & Charts,const FString & InMapName,const FString & LogFileName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319134)

Комментарий исходника

```
Dumps the FPS chart information to the special stats log file.
```

<a id="sym-1368387"></a>

## FPerformanceTrackingChart::StartCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 348 · prototype

```
void FPerformanceTrackingChart::StartCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319126)

Комментарий исходника

```
IPerformanceDataConsumer interface
```

<a id="sym-1368388"></a>

## FPerformanceTrackingChart::ProcessFrame

Source/Runtime/Engine/Public/ChartCreation.h, строка 349 · prototype

```
void FPerformanceTrackingChart::ProcessFrame(const FFrameData & FrameData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319130)

<a id="sym-1368389"></a>

## FPerformanceTrackingChart::StopCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 350 · prototype

```
void FPerformanceTrackingChart::StopCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319127)

<a id="sym-1368390"></a>

## FPerformanceTrackingChart::PauseCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 353 · prototype

```
void FPerformanceTrackingChart::PauseCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319128)

<a id="sym-1368391"></a>

## FPerformanceTrackingChart::ResumeCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 354 · prototype

```
void FPerformanceTrackingChart::ResumeCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319129)

<a id="sym-1368392"></a>

## FFineGrainedPerformanceTracker::FFineGrainedPerformanceTracker

Source/Runtime/Engine/Public/ChartCreation.h, строка 366 · prototype

```
FFineGrainedPerformanceTracker::FFineGrainedPerformanceTracker(const FDateTime & InStartTime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319136)

<a id="sym-1368393"></a>

## FFineGrainedPerformanceTracker::Presize

Source/Runtime/Engine/Public/ChartCreation.h, строка 369 · prototype

```
void FFineGrainedPerformanceTracker::Presize(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319137)

Комментарий исходника

```
Resets the fine-grained tracker, allocating enough memory to hold NumFrames frames (it can track more, but this avoids extra allocations when the length is short enough)
```

<a id="sym-1368394"></a>

## FFineGrainedPerformanceTracker::DumpFrameTimesToStatsLog

Source/Runtime/Engine/Public/ChartCreation.h, строка 374 · prototype

```
void FFineGrainedPerformanceTracker::DumpFrameTimesToStatsLog(const FString & FrameTimeFilename)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319142)

Комментарий исходника

```
Dumps the timings for each frame to a .csv
```

<a id="sym-1368395"></a>

## FFineGrainedPerformanceTracker::GetPercentileValue

Source/Runtime/Engine/Public/ChartCreation.h, строка 383 · prototype

```
float FFineGrainedPerformanceTracker::GetPercentileValue(TArray<float> & Samples,int32 Percentile)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319138)

Комментарий исходника

```
Finds a percentile value in an array.

@param Array array of values to look for (needs to be writable, will be modified)
@param Percentile number between 0-99
@return percentile value or -1 if no samples
```

<a id="sym-1368396"></a>

## FFineGrainedPerformanceTracker::StartCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 386 · prototype

```
void FFineGrainedPerformanceTracker::StartCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319139)

Комментарий исходника

```
IPerformanceDataConsumer interface
```

<a id="sym-1368397"></a>

## FFineGrainedPerformanceTracker::ProcessFrame

Source/Runtime/Engine/Public/ChartCreation.h, строка 387 · prototype

```
void FFineGrainedPerformanceTracker::ProcessFrame(const FFrameData & FrameData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319141)

<a id="sym-1368398"></a>

## FFineGrainedPerformanceTracker::StopCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 388 · prototype

```
void FFineGrainedPerformanceTracker::StopCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319140)

<a id="sym-1368399"></a>

## FPerformanceTrackingSystem::FPerformanceTrackingSystem

Source/Runtime/Engine/Public/ChartCreation.h, строка 416 · prototype

```
FPerformanceTrackingSystem::FPerformanceTrackingSystem()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319143)

<a id="sym-1368400"></a>

## FPerformanceTrackingSystem::AnalyzeFrame

Source/Runtime/Engine/Public/ChartCreation.h, строка 418 · prototype

```
IPerformanceDataConsumer::FFrameData FPerformanceTrackingSystem::AnalyzeFrame(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319147)

<a id="sym-1368401"></a>

## FPerformanceTrackingSystem::StartCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 419 · prototype

```
void FPerformanceTrackingSystem::StartCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319148)

<a id="sym-1368402"></a>

## FPerformanceTrackingSystem::StopCharting

Source/Runtime/Engine/Public/ChartCreation.h, строка 420 · prototype

```
void FPerformanceTrackingSystem::StopCharting()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319149)

<a id="sym-1368403"></a>

## FPerformanceTrackingSystem::CreateFileNameForChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 429 · prototype

```
FString FPerformanceTrackingSystem::CreateFileNameForChart(const FString & ChartType,const FString & InMapName,const FString & FileExtension)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319144)

Комментарий исходника

```
This will create the file name for the file we are saving out.

@param ChartType	the type of chart we are making 
@param InMapName	the name of the map
@param FileExtension	the filename extension to append
```

<a id="sym-1368404"></a>

## FPerformanceTrackingSystem::CreateOutputDirectory

Source/Runtime/Engine/Public/ChartCreation.h, строка 432 · prototype

```
FString FPerformanceTrackingSystem::CreateOutputDirectory(const FDateTime & CaptureStartTime)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319145)

Комментарий исходника

```
This will create the folder name for the output directory for FPS charts (and actually create the directory).
```

<a id="sym-1368405"></a>

## FPerformanceTrackingSystem::ShouldExcludeIdleTimeFromCharts

Source/Runtime/Engine/Public/ChartCreation.h, строка 436 · prototype

```
bool FPerformanceTrackingSystem::ShouldExcludeIdleTimeFromCharts()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319146)

Комментарий исходника

```
Should we subtract off idle time spent waiting (due to running above target framerate) before thresholding into bins?
(controlled by t.FPSChart.ExcludeIdleTime)
```

<a id="sym-1368406"></a>

## FDumpFPSChartToEndpoint::DumpChart

Source/Runtime/Engine/Public/ChartCreation.h, строка 467 · prototype

```
void FDumpFPSChartToEndpoint::DumpChart(double InWallClockTimeFromStartOfCharting,FString InMapName,FString InDeviceProfileName=FString ("Unknown"))
```

[Разбор связанной реализации](symbols-1320.md#sym-1319101)

Комментарий исходника

```
Dumps a chart, allowing subclasses to format the data in their own way via various protected virtuals to be overridden
```

<a id="sym-1368407"></a>

## FDumpFPSChartToEndpoint::FDumpFPSChartToEndpoint

Source/Runtime/Engine/Public/ChartCreation.h, строка 469 · function

```
FDumpFPSChartToEndpoint::FDumpFPSChartToEndpoint(const FPerformanceTrackingChart & InChart)
```

AST · строки 469–472

```
470 Инициализирует — : Chart(InChart)
471 Пустое тело функции.
```

<a id="sym-1368408"></a>

## FDumpFPSChartToEndpoint::~FDumpFPSChartToEndpoint

Source/Runtime/Engine/Public/ChartCreation.h, строка 474 · prototype

```
FDumpFPSChartToEndpoint::~FDumpFPSChartToEndpoint()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368409"></a>

## FDumpFPSChartToEndpoint::PrintToEndpoint

Source/Runtime/Engine/Public/ChartCreation.h, строка 513 · prototype

```
void FDumpFPSChartToEndpoint::PrintToEndpoint(const FString & Text)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368410"></a>

## FDumpFPSChartToEndpoint::FillOutMemberStats

Source/Runtime/Engine/Public/ChartCreation.h, строка 515 · prototype

```
void FDumpFPSChartToEndpoint::FillOutMemberStats()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319095)

<a id="sym-1368411"></a>

## FDumpFPSChartToEndpoint::HandleHitchBucket

Source/Runtime/Engine/Public/ChartCreation.h, строка 516 · prototype

```
void FDumpFPSChartToEndpoint::HandleHitchBucket(const FHistogram & HitchHistogram,int32 BucketIndex)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319096)

<a id="sym-1368412"></a>

## FDumpFPSChartToEndpoint::HandleHitchSummary

Source/Runtime/Engine/Public/ChartCreation.h, строка 517 · prototype

```
void FDumpFPSChartToEndpoint::HandleHitchSummary(int32 TotalHitchCount,double TotalTimeSpentInHitchBuckets)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319097)

<a id="sym-1368413"></a>

## FDumpFPSChartToEndpoint::HandleFPSThreshold

Source/Runtime/Engine/Public/ChartCreation.h, строка 518 · prototype

```
void FDumpFPSChartToEndpoint::HandleFPSThreshold(int32 TargetFPS,float PctMissedFrames)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319098)

<a id="sym-1368414"></a>

## FDumpFPSChartToEndpoint::HandleDynamicResThreshold

Source/Runtime/Engine/Public/ChartCreation.h, строка 519 · prototype

```
void FDumpFPSChartToEndpoint::HandleDynamicResThreshold(int32 TargetScreenPercentage,float PctTimeAbove)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319099)

<a id="sym-1368415"></a>

## FDumpFPSChartToEndpoint::HandleBasicStats

Source/Runtime/Engine/Public/ChartCreation.h, строка 520 · prototype

```
void FDumpFPSChartToEndpoint::HandleBasicStats()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319100)

<a id="sym-1368416"></a>

## FClothCollisionSource::FClothCollisionSource

Source/Runtime/Engine/Public/ClothCollisionSource.h, строка 11 · prototype

```
FClothCollisionSource::FClothCollisionSource(USkeletalMeshComponent * InSourceComponent,UPhysicsAsset * InSourcePhysicsAsset,const FOnBoneTransformsFinalizedMultiCast::FDelegate & InOnBoneTransformsFinalizedDelegate)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350918)

<a id="sym-1368417"></a>

## FClothCollisionSource::~FClothCollisionSource

Source/Runtime/Engine/Public/ClothCollisionSource.h, строка 12 · prototype

```
FClothCollisionSource::~FClothCollisionSource()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350919)

<a id="sym-1368418"></a>

## FClothCollisionSource::ExtractCollisions

Source/Runtime/Engine/Public/ClothCollisionSource.h, строка 15 · prototype

```
void FClothCollisionSource::ExtractCollisions(const USkeletalMeshComponent * DestClothComponent,FClothCollisionData & OutCollisions)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350920)

Комментарий исходника

```
Extract collisions for cloth from the source component given a target component we want to apply the data to.
```

<a id="sym-1368419"></a>

## FSeparatingAxisPointCheck::FSeparatingAxisPointCheck

Source/Runtime/Engine/Public/Collision.h, строка 67 · function

```
FSeparatingAxisPointCheck::FSeparatingAxisPointCheck(const TArray<FVector> & InPolyVertices,const FVector & InBoxCenter,const FVector & InBoxExtent,bool bInCalcLeastPenetration=true)
```

AST · строки 67–82

```
73 Инициализирует — : HitNormal(FVector::ZeroVector), BestDist(TNumericLimits<float>::Max()), PolyVertices(InPolyVertices), BoxCenter(InBoxCenter), BoxExtent(InBoxExtent), bCalcLeastPenetration(bInCalcLeastPenetration)
81 Записывает в bHit значение (PolyVertices.Num() == 3) ? FindSeparatingAxisTriangle() : FindSeparatingAxisGeneric()
```

<a id="sym-1368420"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisCommon

Source/Runtime/Engine/Public/Collision.h, строка 95 · prototype

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisCommon(const FVector & Axis,float ProjectedPolyMin,float ProjectedPolyMax)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319275)

Комментарий исходника

```
Given a separating axis, and a minimum and maximum point projected onto it, determines whether the bounding box
encroaches on the polygon along that axis, according to the separating axis theorem.
Optionally sets the HitNormal and BestDist members according to the least penetration of the bounding box into the polygon.

@param	Axis				The separating axis.
@param	ProjectedPolyMin	The minimum polygon point, projected onto the separating axis.
@param	ProjectedPolyMax	The maximum polygon point, projected onto the separating axis.
```

<a id="sym-1368421"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisTriangle

Source/Runtime/Engine/Public/Collision.h, строка 104 · prototype

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisTriangle(const FVector & Axis)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319276)

Комментарий исходника

```
Determines whether the bounding box encroaches on the triangle along the given axis.

@param	Axis				The separating axis.

@return	True if the bounding box encroaches on the triangle along the given axis.
```

<a id="sym-1368422"></a>

## FSeparatingAxisPointCheck::TestSeparatingAxisGeneric

Source/Runtime/Engine/Public/Collision.h, строка 113 · prototype

```
bool FSeparatingAxisPointCheck::TestSeparatingAxisGeneric(const FVector & Axis)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319277)

Комментарий исходника

```
Determines whether the bounding box encroaches on the convex polygon along the given axis.

@param	Axis				The separating axis.

@return	True if the bounding box encroaches on the triangle along the given axis.
```

<a id="sym-1368423"></a>

## FSeparatingAxisPointCheck::FindSeparatingAxisTriangle

Source/Runtime/Engine/Public/Collision.h, строка 120 · prototype

```
bool FSeparatingAxisPointCheck::FindSeparatingAxisTriangle()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319278)

Комментарий исходника

```
Determines whether the bounding box encroaches on the triangle, checking all relevant axes.

@return	True if the bounding box encroaches on the triangle.
```

<a id="sym-1368424"></a>

## FSeparatingAxisPointCheck::FindSeparatingAxisGeneric

Source/Runtime/Engine/Public/Collision.h, строка 127 · prototype

```
bool FSeparatingAxisPointCheck::FindSeparatingAxisGeneric()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319279)

Комментарий исходника

```
Determines whether the bounding box encroaches on the convex polygon, checking all relevant axes.

@return	True if the bounding box encroaches on the convex polygon.
```

<a id="sym-1368425"></a>

## LineCheckWithTriangle

Source/Runtime/Engine/Public/Collision.h, строка 147 · prototype

```
bool LineCheckWithTriangle(FHitResult & Result,const FVector & V1,const FVector & V2,const FVector & V3,const FVector & Start,const FVector & End,const FVector & Direction)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319280)

Комментарий исходника

```
Line Check With Triangle
Algorithm based on "Fast, Minimum Storage Ray/Triangle Intersection"
Returns true if the line segment does hit the triangle
```

<a id="sym-1368426"></a>

## DrawLineTraces

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 11 · prototype

```
void DrawLineTraces(const UWorld * InWorld,const FVector & Start,const FVector & End,const TArray<FHitResult> & Hits,float Lifetime)
```

Комментарий исходника

```
Draw line trace results
```

<a id="sym-1368427"></a>

## DrawSphereSweeps

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 13 · prototype

```
void DrawSphereSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const float Radius,const TArray<FHitResult> & Hits,float Lifetime)
```

Комментарий исходника

```
Draw sphere sweep results
```

<a id="sym-1368428"></a>

## DrawBoxSweeps

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 15 · prototype

```
void DrawBoxSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,const FVector & Extent,const FQuat & Rot,const TArray<FHitResult> & Hits,float Lifetime)
```

Комментарий исходника

```
Draw box sweep results
```

<a id="sym-1368429"></a>

## DrawCapsuleSweeps

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 17 · prototype

```
void DrawCapsuleSweeps(const UWorld * InWorld,const FVector & Start,const FVector & End,float HalfHeight,float Radius,const FQuat & Rotation,const TArray<FHitResult> & Hits,float Lifetime)
```

Комментарий исходника

```
Draw capsule sweep results
```

<a id="sym-1368430"></a>

## DrawBoxOverlap

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 20 · prototype

```
void DrawBoxOverlap(const UWorld * InWorld,const FVector & Pos,const FVector & Extent,const FQuat & Rot,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

Комментарий исходника

```
Draw box overlap results
```

<a id="sym-1368431"></a>

## DrawSphereOverlap

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 22 · prototype

```
void DrawSphereOverlap(const UWorld * InWorld,const FVector & Pos,const float Radius,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

Комментарий исходника

```
Draw sphere overlap results
```

<a id="sym-1368432"></a>

## DrawCapsuleOverlap

Source/Runtime/Engine/Public/CollisionDebugDrawingPublic.h, строка 24 · prototype

```
void DrawCapsuleOverlap(const UWorld * InWorld,const FVector & Pos,const float HalfHeight,const float Radius,const FQuat & Rot,TArray<struct FOverlapResult> & Overlaps,float Lifetime)
```

Комментарий исходника

```
Draw capsule overlap results
```

<a id="sym-1368433"></a>

## FCollisionQueryParams::GetUnknownStatId

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 99 · function

```
TStatId FCollisionQueryParams::GetUnknownStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UnknownSceneQuery, STATGROUP_Collision. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UnknownSceneQuery, STATGROUP_Collision)
```

<a id="sym-1368434"></a>

## FCollisionQueryParams::Internal_AddIgnoredSourceObject

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 129 · prototype

```
void FCollisionQueryParams::Internal_AddIgnoredSourceObject(const FWeakObjectPtr & WeakPtr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319252)

<a id="sym-1368435"></a>

## FCollisionQueryParams::Internal_AddIgnoredComponent

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 131 · prototype

```
void FCollisionQueryParams::Internal_AddIgnoredComponent(const UPrimitiveComponent * InIgnoreComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319265)

<a id="sym-1368436"></a>

## FCollisionQueryParams::GetIgnoredComponents

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 136 · prototype

```
const IgnoreComponentsArrayType & FCollisionQueryParams::GetIgnoredComponents() const
```

Комментарий исходника

```
Returns set of unique components to ignore during the trace. Elements are guaranteed to be unique (they are made so internally if they are not already).
```

<a id="sym-1368437"></a>

## FCollisionQueryParams::GetIgnoredComponentReferences

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 139 · function

```
const IgnoreComponentReferencesArrayType & FCollisionQueryParams::GetIgnoredComponentReferences() const
```

Границы Ctags · строки 139–142

```
141 Возвращает IgnoreComponentReferences
```

<a id="sym-1368438"></a>

## FCollisionQueryParams::GetIgnoredActors

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 147 · function

```
const IgnoreActorsArrayType & FCollisionQueryParams::GetIgnoredActors() const
```

Границы Ctags · строки 147–150

```
149 Возвращает IgnoreSourceObjects
```

<a id="sym-1368439"></a>

## FCollisionQueryParams::GetIgnoredSourceObjects

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 157 · function

```
const IgnoreActorsArrayType & FCollisionQueryParams::GetIgnoredSourceObjects() const
```

Границы Ctags · строки 157–160

```
159 Возвращает IgnoreSourceObjects
```

<a id="sym-1368440"></a>

## FCollisionQueryParams::GetIgnoredSourceObjectReferences

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 163 · function

```
const IgnoreSourceObjectReferencesArrayType & FCollisionQueryParams::GetIgnoredSourceObjectReferences() const
```

Границы Ctags · строки 163–166

```
165 Возвращает IgnoreSourceObjectReferences
```

<a id="sym-1368441"></a>

## FCollisionQueryParams::ClearIgnoredComponents

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 170 · function

```
void FCollisionQueryParams::ClearIgnoredComponents()
```

AST · строки 170–178

```
172 Вызывает IgnoreComponents.Reset()
173 Записывает в bComponentListUnique значение true
175 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
176   Вызывает IgnoreComponentReferences.Reset()
```

<a id="sym-1368442"></a>

## FCollisionQueryParams::ClearIgnoredActors

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 182 · function

```
void FCollisionQueryParams::ClearIgnoredActors()
```

AST · строки 182–189

```
184 Вызывает IgnoreSourceObjects.Reset()
186 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
187   Вызывает IgnoreSourceObjectReferences.Reset()
```

<a id="sym-1368443"></a>

## FCollisionQueryParams::ClearIgnoredSourceObjects

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 192 · function

```
void FCollisionQueryParams::ClearIgnoredSourceObjects()
```

AST · строки 192–199

```
194 Вызывает IgnoreSourceObjects.Reset()
196 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
197   Вызывает IgnoreSourceObjectReferences.Reset()
```

<a id="sym-1368444"></a>

## FCollisionQueryParams::SetNumIgnoredComponents

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 205 · prototype

```
void FCollisionQueryParams::SetNumIgnoredComponents(int32 NewNum)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319274)

Комментарий исходника

```
Set the number of ignored components in the list. Uniqueness is not changed, it operates on the current state (unique or not).
Useful for temporarily adding some, then restoring to a previous size. NewNum must be <= number of current components for there to be any effect.
```

<a id="sym-1368445"></a>

## FCollisionQueryParams::FCollisionQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 210 · function

```
FCollisionQueryParams::FCollisionQueryParams()
```

AST · строки 210–229

```
212 Записывает в bTraceComplex значение false
213 Записывает в MobilityType значение EQueryMobilityType::Any
214 Записывает в TraceTag значение NAME_None
215 Записывает в bFindInitialOverlaps значение true
216 Записывает в bReturnFaceIndex значение false
217 Записывает в bReturnPhysicalMaterial значение false
218 Записывает в bComponentListUnique значение true
219 Записывает в IgnoreMask значение 0
220 Записывает в bIgnoreBlocks значение false
221 Записывает в bIgnoreTouches значение false
222 Записывает в bSkipNarrowPhase значение false
223 Записывает в StatId значение GetUnknownStatId()
224 Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
225   Записывает в bDebugQuery значение false
227 Записывает в bTraceIntoSubComponents значение true
228 Записывает в bReplaceHitWithSubComponents значение true
```

<a id="sym-1368446"></a>

## FCollisionQueryParams::FCollisionQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 231 · function

```
FCollisionQueryParams::FCollisionQueryParams(FName InTraceTag,bool bInTraceComplex=false,const AActor * InIgnoreActor=NULL)
```

AST · строки 231–235

```
232 Инициализирует — : FCollisionQueryParams(InTraceTag, GetUnknownStatId(), bInTraceComplex, InIgnoreActor)
233 Пустое тело функции.
```

<a id="sym-1368447"></a>

## FCollisionQueryParams::FCollisionQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 238 · prototype

```
FCollisionQueryParams::FCollisionQueryParams(FName InTraceTag,const TStatId & InStatId,bool bInTraceComplex=false,const AActor * InIgnoreActor=NULL)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319248)

<a id="sym-1368448"></a>

## FCollisionQueryParams::AddIgnoredActor

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 243 · prototype

```
void FCollisionQueryParams::AddIgnoredActor(const AActor * InIgnoreActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319253)

Комментарий исходника

```
Add an actor for this trace to ignore. Equivalent to calling AddIgnoredSourceObject.
```

<a id="sym-1368449"></a>

## FCollisionQueryParams::AddIgnoredActor

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 246 · prototype

```
void FCollisionQueryParams::AddIgnoredActor(const uint32 InIgnoreActorID)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319254)

Комментарий исходника

```
Add an actor by ID for this trace to ignore. Equivalent to calling AddIgnoredSourceObject.
```

<a id="sym-1368450"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 249 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObject(const UObject * InIgnoreActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319259)

Комментарий исходника

```
Add a source object for this trace to ignore
```

<a id="sym-1368451"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 250 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObject(const TWeakObjectPtr<const UObject> & InIgnoreObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319260)

<a id="sym-1368452"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 251 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObject(const FRemoteObjectReference & ObjectRef)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319261)

<a id="sym-1368453"></a>

## FCollisionQueryParams::AddIgnoredSourceObject

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 254 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObject(const uint32 InIgnoreActorID)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319258)

Комментарий исходника

```
Add a source object for this trace to ignore
```

<a id="sym-1368454"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 257 · prototype

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<AActor * > & InIgnoreActors)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319255)

Комментарий исходника

```
Add a collection of actors for this trace to ignore. Equivalent to calling AddIgnoredSourceObjects
```

<a id="sym-1368455"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 258 · prototype

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<const AActor * > & InIgnoreActors)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319256)

<a id="sym-1368456"></a>

## FCollisionQueryParams::AddIgnoredActors

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 259 · prototype

```
void FCollisionQueryParams::AddIgnoredActors(const TArray<TWeakObjectPtr<const AActor>> & InIgnoreActors)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319257)

<a id="sym-1368457"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 262 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<UObject * > & InIgnoreObjects)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319262)

Комментарий исходника

```
Add a collection of source objects for this trace to ignore
```

<a id="sym-1368458"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 263 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<const UObject * > & InIgnoreObjects)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319263)

<a id="sym-1368459"></a>

## FCollisionQueryParams::AddIgnoredSourceObjects

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 264 · prototype

```
void FCollisionQueryParams::AddIgnoredSourceObjects(const TArray<TWeakObjectPtr<const UObject>> & InIgnoreObjects)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319264)

<a id="sym-1368460"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 267 · prototype

```
void FCollisionQueryParams::AddIgnoredComponent(const UPrimitiveComponent * InIgnoreComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319266)

Комментарий исходника

```
Add a component for this trace to ignore
```

<a id="sym-1368461"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 268 · prototype

```
void FCollisionQueryParams::AddIgnoredComponent(const TWeakObjectPtr<UPrimitiveComponent> & InIgnoreComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319267)

<a id="sym-1368462"></a>

## FCollisionQueryParams::AddIgnoredComponent

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 269 · prototype

```
void FCollisionQueryParams::AddIgnoredComponent(const FRemoteObjectReference & InComponentRef)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319268)

<a id="sym-1368463"></a>

## FCollisionQueryParams::AddIgnoredComponents

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 272 · prototype

```
void FCollisionQueryParams::AddIgnoredComponents(const TArray<UPrimitiveComponent * > & InIgnoreComponents)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319269)

Комментарий исходника

```
Add a collection of components for this trace to ignore
```

<a id="sym-1368464"></a>

## FCollisionQueryParams::AddIgnoredComponents

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 275 · prototype

```
void FCollisionQueryParams::AddIgnoredComponents(const TArray<TWeakObjectPtr<UPrimitiveComponent>> & InIgnoreComponents)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319270)

Комментарий исходника

```
Variant that uses an array of TWeakObjectPtrs
```

<a id="sym-1368465"></a>

## FCollisionQueryParams::AddIgnoredComponent_LikelyDuplicatedRoot

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 281 · prototype

```
void FCollisionQueryParams::AddIgnoredComponent_LikelyDuplicatedRoot(const UPrimitiveComponent * InIgnoreComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319271)

Комментарий исходника

```
Special variant that hints that we are likely adding a duplicate of the root component or first ignored component.
Helps avoid invalidating the potential uniquess of the IgnoreComponents array.
```

<a id="sym-1368466"></a>

## FCollisionQueryParams::Internal_AddIgnoredComponent

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 284 · prototype

```
UE_INTERNAL void FCollisionQueryParams::Internal_AddIgnoredComponent(const uint32 ComponentID)
```

Комментарий исходника

```
Add a component (by id) for this trace to ignore. Internal method meant for copying data in/out
```

<a id="sym-1368467"></a>

## FCollisionQueryParams::ToString

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 286 · function

```
FString FCollisionQueryParams::ToString() const
```

AST · строки 286–289

```
288 Возвращает FString::Printf(TEXT("[%s:%s] TraceComplex(%d)"), *OwnerTag.ToString(), *TraceTag.ToString(), bTraceComplex )
```

<a id="sym-1368468"></a>

## FComponentQueryParams::FComponentQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 299 · function

```
FComponentQueryParams::FComponentQueryParams()
```

AST · строки 299–302

```
300 Инициализирует — : FCollisionQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(),false)
301 Пустое тело функции.
```

<a id="sym-1368469"></a>

## FComponentQueryParams::FComponentQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 304 · function

```
FComponentQueryParams::FComponentQueryParams(FName InTraceTag,const AActor * InIgnoreActor=NULL,const FCollisionEnabledMask InShapeCollisionMask=0)
```

AST · строки 304–307

```
305 Инициализирует — : FComponentQueryParams(InTraceTag, GetUnknownStatId(), InIgnoreActor, InShapeCollisionMask)
306 Пустое тело функции.
```

<a id="sym-1368470"></a>

## FComponentQueryParams::FComponentQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 310 · function

```
FComponentQueryParams::FComponentQueryParams(FName InTraceTag,const TStatId & InStatId,const AActor * InIgnoreActor=NULL,const FCollisionEnabledMask InShapeCollisionMask=0)
```

AST · строки 310–313

```
311 Инициализирует — : FCollisionQueryParams(InTraceTag, InStatId, false, InIgnoreActor), ShapeCollisionMask(InShapeCollisionMask)
312 Пустое тело функции.
```

<a id="sym-1368471"></a>

## FCollisionResponseParams::FCollisionResponseParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 331 · function

```
FCollisionResponseParams::FCollisionResponseParams(ECollisionResponse DefaultResponse=ECR_Block)
```

Передаёт управление CollisionResponse.SetAllChannels с аргументами DefaultResponse. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает CollisionResponse.SetAllChannels(DefaultResponse)
```

<a id="sym-1368472"></a>

## FCollisionResponseParams::FCollisionResponseParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 336 · function

```
FCollisionResponseParams::FCollisionResponseParams(const FCollisionResponseContainer & ResponseContainer)
```

Выполняет присваивание CollisionResponse из ResponseContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в CollisionResponse значение ResponseContainer
```

<a id="sym-1368473"></a>

## FCollisionQueryFlag::ToBitMask

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 354 · function

```
int64 FCollisionQueryFlag::ToBitMask(ECollisionChannel QueryChannel)
```

Возвращает результат ECC_TO_BITFIELD с аргументами QueryChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает ECC_TO_BITFIELD(QueryChannel)
```

<a id="sym-1368474"></a>

## FCollisionQueryFlag::FCollisionQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 359 · function

```
FCollisionQueryFlag::FCollisionQueryFlag()
```

AST · строки 359–363

```
361 Записывает в AllObjectQueryFlag значение std::numeric_limits<uint64>::max()
362 Записывает в AllStaticObjectQueryFlag значение ToBitMask(ECC_WorldStatic)
```

<a id="sym-1368475"></a>

## FCollisionQueryFlag::Get

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 366 · prototype

```
FCollisionQueryFlag & FCollisionQueryFlag::Get()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319247)

<a id="sym-1368476"></a>

## FCollisionQueryFlag::GetAllObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 369 · function

```
int32 FCollisionQueryFlag::GetAllObjectsQueryFlag()
```

AST · строки 369–372

```
371 Возвращает (int32)GetAllObjectsQueryFlag64()
```

<a id="sym-1368477"></a>

## FCollisionQueryFlag::GetAllObjectsQueryFlag64

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 374 · function

```
int64 FCollisionQueryFlag::GetAllObjectsQueryFlag64() const
```

AST · строки 374–378

```
377 Возвращает AllObjectQueryFlag
```

<a id="sym-1368478"></a>

## FCollisionQueryFlag::GetAllStaticObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 381 · function

```
int32 FCollisionQueryFlag::GetAllStaticObjectsQueryFlag()
```

AST · строки 381–384

```
383 Возвращает (int32)GetAllStaticObjectsQueryFlag64()
```

<a id="sym-1368479"></a>

## FCollisionQueryFlag::GetAllStaticObjectsQueryFlag64

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 386 · function

```
int64 FCollisionQueryFlag::GetAllStaticObjectsQueryFlag64() const
```

AST · строки 386–389

```
388 Возвращает AllStaticObjectQueryFlag
```

<a id="sym-1368480"></a>

## FCollisionQueryFlag::GetAllDynamicObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 392 · function

```
int32 FCollisionQueryFlag::GetAllDynamicObjectsQueryFlag()
```

AST · строки 392–395

```
394 Возвращает (int32)GetAllDynamicObjectsQueryFlag64()
```

<a id="sym-1368481"></a>

## FCollisionQueryFlag::GetAllDynamicObjectsQueryFlag64

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 397 · function

```
int64 FCollisionQueryFlag::GetAllDynamicObjectsQueryFlag64() const
```

AST · строки 397–400

```
399 Возвращает (AllObjectQueryFlag & ~AllStaticObjectQueryFlag)
```

<a id="sym-1368482"></a>

## FCollisionQueryFlag::AddToAllObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 402 · function

```
void FCollisionQueryFlag::AddToAllObjectsQueryFlag(ECollisionChannel NewChannel)
```

AST · строки 402–408

```
404 Если (ensure ((int32)NewChannel < MaxCollisionChannelCount))
406   Вызывает SetAllObjectsQueryFlag (AllObjectQueryFlag |= ToBitMask(NewChannel))
```

<a id="sym-1368483"></a>

## FCollisionQueryFlag::AddToAllStaticObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 410 · function

```
void FCollisionQueryFlag::AddToAllStaticObjectsQueryFlag(ECollisionChannel NewChannel)
```

AST · строки 410–416

```
412 Если (ensure ((int32)NewChannel < MaxCollisionChannelCount))
414   Вызывает SetAllStaticObjectsQueryFlag (AllStaticObjectQueryFlag |= ToBitMask(NewChannel))
```

<a id="sym-1368484"></a>

## FCollisionQueryFlag::RemoveFromAllObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 418 · function

```
void FCollisionQueryFlag::RemoveFromAllObjectsQueryFlag(ECollisionChannel NewChannel)
```

AST · строки 418–424

```
420 Если (ensure ((int32)NewChannel < MaxCollisionChannelCount))
422   Вызывает SetAllObjectsQueryFlag (AllObjectQueryFlag &= ~ToBitMask(NewChannel))
```

<a id="sym-1368485"></a>

## FCollisionQueryFlag::RemoveFromAllStaticObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 426 · function

```
void FCollisionQueryFlag::RemoveFromAllStaticObjectsQueryFlag(ECollisionChannel NewChannel)
```

AST · строки 426–432

```
428 Если (ensure ((int32)NewChannel < MaxCollisionChannelCount))
430   Вызывает SetAllStaticObjectsQueryFlag (AllStaticObjectQueryFlag &= ~ToBitMask(NewChannel))
```

<a id="sym-1368486"></a>

## FCollisionQueryFlag::SetAllObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 434 · function

```
void FCollisionQueryFlag::SetAllObjectsQueryFlag(int64 NewQueryFlag)
```

AST · строки 434–439

```
437 Записывает в AllObjectQueryFlag значение NewQueryFlag
438 Записывает в AllStaticObjectQueryFlag значение AllObjectQueryFlag & AllStaticObjectQueryFlag
```

<a id="sym-1368487"></a>

## FCollisionQueryFlag::SetAllStaticObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 441 · function

```
void FCollisionQueryFlag::SetAllStaticObjectsQueryFlag(int64 NewQueryFlag)
```

Выполняет присваивание AllStaticObjectQueryFlag из NewQueryFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–444

```
443 Записывает в AllStaticObjectQueryFlag значение NewQueryFlag
```

<a id="sym-1368488"></a>

## FCollisionQueryFlag::SetAllDynamicObjectsQueryFlag

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 446 · function

```
void FCollisionQueryFlag::SetAllDynamicObjectsQueryFlag(int64 NewQueryFlag)
```

AST · строки 446–449

```
448 Записывает в AllStaticObjectQueryFlag значение AllObjectQueryFlag & ~NewQueryFlag
```

<a id="sym-1368489"></a>

## FCollisionObjectQueryParams::UpdateDeprecatedObjectTypesToQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 458 · function

```
void FCollisionObjectQueryParams::UpdateDeprecatedObjectTypesToQuery()
```

AST с фрагментами · строки 458–463

```
460 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ObjectTypesToQuery = (int32)ObjectTypesToQuery64;
462 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1368490"></a>

## FCollisionObjectQueryParams::ToBitMask

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 465 · function

```
int64 FCollisionObjectQueryParams::ToBitMask(ECollisionChannel QueryChannel)
```

Возвращает результат ECC_TO_BITFIELD с аргументами QueryChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает ECC_TO_BITFIELD(QueryChannel)
```

<a id="sym-1368491"></a>

## FCollisionObjectQueryParams::GetObjectTypesToQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 478 · function

```
int64 FCollisionObjectQueryParams::GetObjectTypesToQuery() const
```

AST · строки 478–481

```
480 Возвращает ObjectTypesToQuery64
```

<a id="sym-1368492"></a>

## FCollisionObjectQueryParams::SetObjectTypesToQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 483 · function

```
void FCollisionObjectQueryParams::SetObjectTypesToQuery(int64 InObjectTypesToQuery)
```

AST · строки 483–487

```
485 Записывает в ObjectTypesToQuery64 значение InObjectTypesToQuery
486 Вызывает UpdateDeprecatedObjectTypesToQuery()
```

<a id="sym-1368493"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 497 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCollisionObjectQueryParams::FCollisionObjectQueryParams(const FCollisionObjectQueryParams &)
```

Явное объявление · строки 497–497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368494"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 498 · prototype

```
FCollisionObjectQueryParams::FCollisionObjectQueryParams(FCollisionObjectQueryParams &&)
```

Явное объявление · строки 498–498

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368495"></a>

## FCollisionObjectQueryParams::operator =

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 499 · prototype

```
FCollisionObjectQueryParams & FCollisionObjectQueryParams::operator =(const FCollisionObjectQueryParams &)
```

Явное объявление · строки 499–499

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1368496"></a>

## FCollisionObjectQueryParams::operator =

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 500 · prototype

```
FCollisionObjectQueryParams & FCollisionObjectQueryParams::operator =(FCollisionObjectQueryParams &&)
```

Явное объявление · строки 500–500

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1368497"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 503 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FCollisionObjectQueryParams::FCollisionObjectQueryParams()
```

AST · строки 503–507

```
504 Инициализирует — : ObjectTypesToQuery64(0) , IgnoreMask(0)
506 Пустое тело функции.
```

<a id="sym-1368498"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 509 · function

```
FCollisionObjectQueryParams::FCollisionObjectQueryParams(ECollisionChannel QueryChannel)
```

AST · строки 509–514

```
511 Записывает в ObjectTypesToQuery64 значение ToBitMask(QueryChannel)
512 Записывает в IgnoreMask значение 0
513 Вызывает UpdateDeprecatedObjectTypesToQuery()
```

<a id="sym-1368499"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 516 · function

```
FCollisionObjectQueryParams::FCollisionObjectQueryParams(const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes)
```

AST · строки 516–526

```
518 Записывает в ObjectTypesToQuery64 значение 0
520 Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
522   Вызывает AddObjectTypesToQuery(UEngineTypes::ConvertToCollisionChannel((*Iter).GetValue()))
525 Записывает в IgnoreMask значение 0
```

<a id="sym-1368500"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 528 · function

```
FCollisionObjectQueryParams::FCollisionObjectQueryParams(enum FCollisionObjectQueryParams::InitType QueryType)
```

AST · строки 528–545

```
530 Выбор ветви — switch (QueryType)
532   Ветка AllObjects
533     Записывает в ObjectTypesToQuery64 значение FCollisionQueryFlag::Get().GetAllObjectsQueryFlag64()
534     Выходит из ближайшего цикла или switch — break;
535   Ветка AllStaticObjects
536     Записывает в ObjectTypesToQuery64 значение FCollisionQueryFlag::Get().GetAllStaticObjectsQueryFlag64()
537     Выходит из ближайшего цикла или switch — break;
538   Ветка AllDynamicObjects
539     Записывает в ObjectTypesToQuery64 значение FCollisionQueryFlag::Get().GetAllDynamicObjectsQueryFlag64()
540     Выходит из ближайшего цикла или switch — break;
543 Записывает в IgnoreMask значение 0
544 Вызывает UpdateDeprecatedObjectTypesToQuery()
```

<a id="sym-1368501"></a>

## FCollisionObjectQueryParams::FCollisionObjectQueryParams

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 549 · function

```
FCollisionObjectQueryParams::FCollisionObjectQueryParams(int64 InObjectTypesToQuery)
```

AST · строки 549–555

```
551 Записывает в ObjectTypesToQuery64 значение InObjectTypesToQuery
552 Вызывает UpdateDeprecatedObjectTypesToQuery()
553 Записывает в IgnoreMask значение 0
554 Вызывает DoVerify()
```

<a id="sym-1368502"></a>

## FCollisionObjectQueryParams::AddObjectTypesToQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 557 · function

```
void FCollisionObjectQueryParams::AddObjectTypesToQuery(ECollisionChannel QueryChannel)
```

AST · строки 557–562

```
559 Обновляет ObjectTypesToQuery64 операцией |= с ToBitMask(QueryChannel)
560 Вызывает UpdateDeprecatedObjectTypesToQuery()
561 Вызывает DoVerify()
```

<a id="sym-1368503"></a>

## FCollisionObjectQueryParams::RemoveObjectTypesToQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 564 · function

```
void FCollisionObjectQueryParams::RemoveObjectTypesToQuery(ECollisionChannel QueryChannel)
```

AST · строки 564–569

```
566 Обновляет ObjectTypesToQuery64 операцией &= с ~ToBitMask(QueryChannel)
567 Вызывает UpdateDeprecatedObjectTypesToQuery()
568 Вызывает DoVerify()
```

<a id="sym-1368504"></a>

## FCollisionObjectQueryParams::GetQueryBitfield

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 572 · function

```
int32 FCollisionObjectQueryParams::GetQueryBitfield() const
```

AST · строки 572–575

```
574 Возвращает (int32)GetQueryBitfield64()
```

<a id="sym-1368505"></a>

## FCollisionObjectQueryParams::GetQueryBitfield64

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 577 · function

```
int64 FCollisionObjectQueryParams::GetQueryBitfield64() const
```

AST · строки 577–582

```
579 Вызывает checkSlow(IsValid())
581 Возвращает ObjectTypesToQuery64
```

<a id="sym-1368506"></a>

## FCollisionObjectQueryParams::IsValid

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 584 · function

```
bool FCollisionObjectQueryParams::IsValid() const
```

AST · строки 584–587

```
586 Возвращает (ObjectTypesToQuery64 != 0)
```

<a id="sym-1368507"></a>

## FCollisionObjectQueryParams::IsValidObjectQuery

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 589 · function

```
bool FCollisionObjectQueryParams::IsValidObjectQuery(ECollisionChannel QueryChannel)
```

AST · строки 589–594

```
591 Объявляет — const uint64 QueryChannelBit = ToBitMask(QueryChannel);
593 Возвращает (QueryChannelBit & FCollisionQueryFlag::Get().GetAllObjectsQueryFlag64()) != 0
```

<a id="sym-1368508"></a>

## FCollisionObjectQueryParams::DoVerify

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 596 · function

```
void FCollisionObjectQueryParams::DoVerify() const
```

AST · строки 596–600

```
599 Вызывает checkSlow((ObjectTypesToQuery64 & FCollisionQueryFlag::Get().GetAllObjectsQueryFlag64()) == ObjectTypesToQuery64)
```

<a id="sym-1368509"></a>

## FCollisionObjectQueryParams::GetCollisionChannelFromOverlapFilter

Source/Runtime/Engine/Public/CollisionQueryParams.h, строка 603 · function

```
FCollisionObjectQueryParams::InitType FCollisionObjectQueryParams::GetCollisionChannelFromOverlapFilter(EOverlapFilterOption Filter)
```

AST · строки 603–607

```
605 Объявляет — static FCollisionObjectQueryParams::InitType ConvertMap[3] = { FCollisionObjectQueryParams::InitType::AllObjects, FCollisionObjectQueryParams::InitType::AllDynamicObjects, FCollisionObjectQueryParams::InitType::AllStaticObjects };
606 Возвращает ConvertMap[Filter]
```

<a id="sym-1368510"></a>

## CommandletHelpers::BuildCommandletProcessArguments

Source/Runtime/Engine/Public/Commandlets/CommandletHelpers.h, строка 9 · prototype

```
FString CommandletHelpers::BuildCommandletProcessArguments(const TCHAR * const CommandletName,const TCHAR * const ProjectPath,const TCHAR * const AdditionalArguments)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319714)

<a id="sym-1368511"></a>

## FDataCacheDuplicatedObjectData::FDataCacheDuplicatedObjectData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 45 · prototype

```
FDataCacheDuplicatedObjectData::FDataCacheDuplicatedObjectData(UObject * InObject=nullptr)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319747)

<a id="sym-1368512"></a>

## FDataCacheDuplicatedObjectData::Serialize

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 47 · prototype

```
bool FDataCacheDuplicatedObjectData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319748)

<a id="sym-1368513"></a>

## FInstanceCacheDataBase::~FInstanceCacheDataBase

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 72 · prototype

```
FInstanceCacheDataBase::~FInstanceCacheDataBase()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319764)

<a id="sym-1368514"></a>

## FInstanceCacheDataBase::AddReferencedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 74 · prototype

```
void FInstanceCacheDataBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319765)

<a id="sym-1368515"></a>

## FInstanceCacheDataBase::GetUniqueTransientObject

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 77 · prototype

```
UObject * FInstanceCacheDataBase::GetUniqueTransientObject(UClass * Class)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319763)

Комментарий исходника

```
Get (or create) the unique transient outer for the duplicated objects created for this object
```

<a id="sym-1368516"></a>

## FInstanceCacheDataBase::GetDuplicatedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 79 · function

```
const TArray<FDataCacheDuplicatedObjectData> & FInstanceCacheDataBase::GetDuplicatedObjects() const
```

Границы Ctags · строки 79–79

```
79 Возвращает DuplicatedObjects
```

<a id="sym-1368517"></a>

## FInstanceCacheDataBase::GetReferencedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 80 · function

```
const TArray<TObjectPtr<UObject>> & FInstanceCacheDataBase::GetReferencedObjects() const
```

Границы Ctags · строки 80–80

```
80 Возвращает ReferencedObjects
```

<a id="sym-1368518"></a>

## FInstanceCacheDataBase::GetSavedProperties

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 81 · function

```
const TArray<uint8> & FInstanceCacheDataBase::GetSavedProperties() const
```

Границы Ctags · строки 81–81

```
81 Возвращает SavedProperties
```

<a id="sym-1368519"></a>

## FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 117 · prototype

```
FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368520"></a>

## FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 118 · prototype

```
FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo(const UActorComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319753)

<a id="sym-1368521"></a>

## FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 119 · prototype

```
FActorComponentInstanceSourceInfo::FActorComponentInstanceSourceInfo(TObjectPtr<const UObject> InSourceComponentTemplate,EComponentCreationMethod InSourceComponentCreationMethod,int32 InSourceComponentTypeSerializedIndex)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319754)

<a id="sym-1368522"></a>

## FActorComponentInstanceSourceInfo::MatchesComponent

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 122 · prototype

```
bool FActorComponentInstanceSourceInfo::MatchesComponent(const UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319755)

Комментарий исходника

```
Determines whether this component instance data matches the component
```

<a id="sym-1368523"></a>

## FActorComponentInstanceSourceInfo::MatchesComponent

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 123 · prototype

```
bool FActorComponentInstanceSourceInfo::MatchesComponent(const UActorComponent * Component,const UObject * ComponentTemplate) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319756)

<a id="sym-1368524"></a>

## FActorComponentInstanceSourceInfo::AddReferencedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 125 · prototype

```
void FActorComponentInstanceSourceInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319757)

<a id="sym-1368525"></a>

## FActorComponentInstanceData::FActorComponentInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 148 · prototype

```
FActorComponentInstanceData::FActorComponentInstanceData()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319758)

<a id="sym-1368526"></a>

## FActorComponentInstanceData::FActorComponentInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 149 · prototype

```
FActorComponentInstanceData::FActorComponentInstanceData(const UActorComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319759)

<a id="sym-1368527"></a>

## FActorComponentInstanceData::MatchesComponent

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 152 · prototype

```
bool FActorComponentInstanceData::MatchesComponent(const UActorComponent * Component,const UObject * ComponentTemplate) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319761)

Комментарий исходника

```
Determines whether this component instance data matches the component
```

<a id="sym-1368528"></a>

## FActorComponentInstanceData::ContainsData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 155 · function

```
bool FActorComponentInstanceData::ContainsData() const
```

AST · строки 155–155

```
155 Возвращает SavedProperties.Num() > 0
```

<a id="sym-1368529"></a>

## FActorComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 158 · prototype

```
void FActorComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319762)

Комментарий исходника

```
Applies this component instance data to the supplied component
```

<a id="sym-1368530"></a>

## FActorComponentInstanceData::FindAndReplaceInstances

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 161 · function

```
void FActorComponentInstanceData::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1368531"></a>

## FActorComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 163 · prototype

```
void FActorComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319766)

<a id="sym-1368532"></a>

## FActorComponentInstanceData::GetComponentClass

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 165 · function

```
const UClass * FActorComponentInstanceData::GetComponentClass() const
```

AST · строки 165–165

```
165 Возвращает SourceComponentTemplate ? SourceComponentTemplate->GetClass() : nullptr
```

<a id="sym-1368533"></a>

## FActorComponentInstanceData::GetComponentTemplate

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 167 · function

```
const UObject * FActorComponentInstanceData::GetComponentTemplate() const
```

AST · строки 167–167

```
167 Возвращает SourceComponentTemplate
```

<a id="sym-1368534"></a>

## FActorInstanceData::FActorInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 191 · prototype

```
FActorInstanceData::FActorInstanceData()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368535"></a>

## FActorInstanceData::FActorInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 192 · prototype

```
FActorInstanceData::FActorInstanceData(const AActor * SourceActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319749)

<a id="sym-1368536"></a>

## FActorInstanceData::GetActorClass

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 194 · prototype

```
const UClass * FActorInstanceData::GetActorClass() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319751)

<a id="sym-1368537"></a>

## FActorInstanceData::HasInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 196 · function

```
bool FActorInstanceData::HasInstanceData() const
```

AST · строки 196–196

```
196 Возвращает GetSavedProperties().Num() > 0
```

<a id="sym-1368538"></a>

## FActorInstanceData::ApplyToActor

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 199 · prototype

```
void FActorInstanceData::ApplyToActor(AActor * Actor,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319752)

Комментарий исходника

```
Iterates over an Actor's components and applies the stored component instance data to each
```

<a id="sym-1368539"></a>

## FComponentInstanceDataCache::FComponentInstanceDataCache

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 216 · prototype

```
FComponentInstanceDataCache::FComponentInstanceDataCache()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368540"></a>

## FComponentInstanceDataCache::FComponentInstanceDataCache

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 219 · prototype

```
FComponentInstanceDataCache::FComponentInstanceDataCache(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319767)

Комментарий исходника

```
Constructor that also populates cache from Actor
```

<a id="sym-1368541"></a>

## FComponentInstanceDataCache::~FComponentInstanceDataCache

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 221 · prototype

```
FComponentInstanceDataCache::~FComponentInstanceDataCache()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368542"></a>

## FComponentInstanceDataCache::FComponentInstanceDataCache

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 224 · prototype

```
FComponentInstanceDataCache::FComponentInstanceDataCache(const FComponentInstanceDataCache &)
```

Явное объявление · строки 224–224

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1368543"></a>

## FComponentInstanceDataCache::operator =

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 225 · prototype

```
FComponentInstanceDataCache & FComponentInstanceDataCache::operator =(const FComponentInstanceDataCache &)
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1368544"></a>

## FComponentInstanceDataCache::FComponentInstanceDataCache

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 228 · prototype

```
FComponentInstanceDataCache::FComponentInstanceDataCache(FComponentInstanceDataCache &&)
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368545"></a>

## FComponentInstanceDataCache::operator =

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 229 · prototype

```
FComponentInstanceDataCache & FComponentInstanceDataCache::operator =(FComponentInstanceDataCache &&)
```

Явное объявление · строки 229–229

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1368546"></a>

## FComponentInstanceDataCache::Serialize

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 232 · prototype

```
void FComponentInstanceDataCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319768)

Комментарий исходника

```
Serialize Instance data for persistence or transmission.
```

<a id="sym-1368547"></a>

## FComponentInstanceDataCache::ApplyToActor

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 235 · prototype

```
void FComponentInstanceDataCache::ApplyToActor(AActor * Actor,const ECacheApplyPhase CacheApplyPhase) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319771)

Комментарий исходника

```
Iterates over an Actor's components and applies the stored component instance data to each
```

<a id="sym-1368548"></a>

## FComponentInstanceDataCache::FindAndReplaceInstances

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 238 · prototype

```
void FComponentInstanceDataCache::FindAndReplaceInstances(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319772)

Комментарий исходника

```
Iterates over components and replaces any object references with the reinstanced information
```

<a id="sym-1368549"></a>

## FComponentInstanceDataCache::HasInstanceData

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 240 · function

```
bool FComponentInstanceDataCache::HasInstanceData() const
```

AST · строки 240–240

```
240 Возвращает ComponentsInstanceData.Num() > 0
```

<a id="sym-1368550"></a>

## FComponentInstanceDataCache::AddReferencedObjects

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 242 · prototype

```
void FComponentInstanceDataCache::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319773)

<a id="sym-1368551"></a>

## FComponentInstanceDataCache::GetComponentHierarchy

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 244 · prototype

```
void FComponentInstanceDataCache::GetComponentHierarchy(const AActor * Actor,TArray<UActorComponent *,TInlineAllocator<NumInlinedActorComponents>> & OutComponentHierarchy)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319769)

<a id="sym-1368552"></a>

## FComponentInstanceDataCache::CopySerializableProperties

Source/Runtime/Engine/Public/ComponentInstanceDataCache.h, строка 248 · prototype

```
void FComponentInstanceDataCache::CopySerializableProperties(TArray<TStructOnScope<FActorComponentInstanceData>> InComponentsInstanceData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319774)

Комментарий исходника

```
called during de-serialization to copy serialized properties over existing component instance data and keep non UPROPERTY data intact
```

<a id="sym-1368553"></a>

## FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 22 · function

```
FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext(IPrimitiveComponent * InComponentInterface,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfos=nullptr)
```

AST · строки 22–35

```
23 Инициализирует — : ScenesToUpdateAllPrimitiveSceneInfos(InScenesToUpdateAllPrimitiveSceneInfos)
25 Вызывает check(InComponentInterface)
26 Вызывает checkf(!InComponentInterface->IsUnreachable(), TEXT("%s"), *InComponentInterface->GetFullName())
28 Если (InComponentInterface->IsRegistered() && InComponentInterface->IsRenderStateCreated())
30   Вызывает InComponentInterface->DestroyRenderState()
31   Записывает в ComponentInterface значение InComponentInterface
33   Вызывает UpdateAllPrimitiveSceneInfosForSingleComponentInterface(InComponentInterface, ScenesToUpdateAllPrimitiveSceneInfos)
```

<a id="sym-1368554"></a>

## FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 37 · function

```
FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext(UActorComponent * InComponent,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfos=nullptr)
```

AST · строки 37–50

```
38 Инициализирует — : ScenesToUpdateAllPrimitiveSceneInfos(InScenesToUpdateAllPrimitiveSceneInfos)
40 Вызывает check(InComponent)
41 Вызывает checkf(!InComponent->IsUnreachable(), TEXT("%s"), *InComponent->GetFullName())
43 Если (InComponent->IsRegistered() && InComponent->IsRenderStateCreated())
45   Вызывает InComponent->DestroyRenderState_Concurrent()
46   Записывает в Component значение InComponent
48   Вызывает UpdateAllPrimitiveSceneInfosForSingleComponent(InComponent, ScenesToUpdateAllPrimitiveSceneInfos)
```

<a id="sym-1368555"></a>

## FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 52 · prototype

```
FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext(const FComponentRecreateRenderStateContext &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1368556"></a>

## FComponentRecreateRenderStateContext::operator =

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 53 · prototype

```
FComponentRecreateRenderStateContext & FComponentRecreateRenderStateContext::operator =(const FComponentRecreateRenderStateContext &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1368557"></a>

## FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 55 · function

```
FComponentRecreateRenderStateContext::FComponentRecreateRenderStateContext(FComponentRecreateRenderStateContext && Other)
```

AST · строки 55–63

```
56 Инициализирует — : Component(Other.Component) , ComponentInterface(Other.ComponentInterface) , ScenesToUpdateAllPrimitiveSceneInfos(Other.ScenesToUpdateAllPrimitiveSceneInfos)
60 Записывает в Other.Component значение nullptr
61 Записывает в Other.ComponentInterface значение nullptr
62 Записывает в Other.ScenesToUpdateAllPrimitiveSceneInfos значение nullptr
```

<a id="sym-1368558"></a>

## FComponentRecreateRenderStateContext::operator =

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 65 · function

```
FComponentRecreateRenderStateContext & FComponentRecreateRenderStateContext::operator =(FComponentRecreateRenderStateContext && Other)
```

Границы Ctags · строки 65–74

```
67 Записывает в Component значение Other.Component
68 Записывает в ComponentInterface значение Other.ComponentInterface
69 Записывает в ScenesToUpdateAllPrimitiveSceneInfos значение Other.ScenesToUpdateAllPrimitiveSceneInfos
70 Записывает в Other.Component значение nullptr
71 Записывает в Other.ComponentInterface значение nullptr
72 Записывает в Other.ScenesToUpdateAllPrimitiveSceneInfos значение nullptr
73 Возвращает *this
```

<a id="sym-1368559"></a>

## FComponentRecreateRenderStateContext::~FComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 76 · prototype

```
FComponentRecreateRenderStateContext::~FComponentRecreateRenderStateContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319805)

<a id="sym-1368560"></a>

## FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 86 · prototype

```
FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319806)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1368561"></a>

## FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 91 · prototype

```
FGlobalComponentRecreateRenderStateContext::FGlobalComponentRecreateRenderStateContext(const TArray<UActorComponent * > & InComponents)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319807)

Комментарий исходника

```
Initialization constructor for a provided component list.
```

<a id="sym-1368562"></a>

## FGlobalComponentRecreateRenderStateContext::~FGlobalComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 95 · prototype

```
FGlobalComponentRecreateRenderStateContext::~FGlobalComponentRecreateRenderStateContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319808)

Комментарий исходника

```
Destructor
```

<a id="sym-1368563"></a>

## FGlobalComponentRecreateRenderStateContext::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Public/ComponentRecreateRenderStateContext.h, строка 106 · prototype

```
void FGlobalComponentRecreateRenderStateContext::UpdateAllPrimitiveSceneInfos()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319809)

<a id="sym-1368564"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogActorComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1368565"></a>

## FComponentReregisterContextBase::UnRegister

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 23 · prototype

```
UWorld * FComponentReregisterContextBase::UnRegister(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319777)

Комментарий исходника

```
Unregisters the Component and returns the world it was registered to.
```

<a id="sym-1368566"></a>

## FComponentReregisterContextBase::ReRegister

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 26 · prototype

```
void FComponentReregisterContextBase::ReRegister(UActorComponent * InComponent,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319778)

Комментарий исходника

```
Reregisters the given component on the given scene
```

<a id="sym-1368567"></a>

## FComponentReregisterContext::FComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 48 · function

```
FComponentReregisterContext::FComponentReregisterContext(UActorComponent * InComponent,TSet<FSceneInterface * > * InScenesToUpdateAllPrimitiveSceneInfos=nullptr)
```

AST · строки 48–57

```
49 Инициализирует — : World(nullptr)
51 Записывает в ScenesToUpdateAllPrimitiveSceneInfos значение InScenesToUpdateAllPrimitiveSceneInfos
53 Записывает в World значение UnRegister(InComponent)
56 Записывает в Component значение World.IsValid() ? InComponent : nullptr
```

<a id="sym-1368568"></a>

## FComponentReregisterContext::~FComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 59 · function

```
FComponentReregisterContext::~FComponentReregisterContext()
```

AST · строки 59–65

```
61 Если ( Component.IsValid() && World.IsValid() )
63   Вызывает ReRegister(Component.Get(), World.Get())
```

<a id="sym-1368569"></a>

## FMultiComponentReregisterPair::FMultiComponentReregisterPair

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 79 · function

```
FMultiComponentReregisterPair::FMultiComponentReregisterPair(UActorComponent * _Component,UWorld * _World)
```

AST · строки 79–79

```
79 Инициализирует — : Component(_Component), World(_World)
79 Пустое тело функции.
```

<a id="sym-1368570"></a>

## FMultiComponentReregisterContext::FMultiComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 101 · function

```
FMultiComponentReregisterContext::FMultiComponentReregisterContext(const TArray<UActorComponent * > & InComponents)
```

AST · строки 101–112

```
104 Перебор — for (UActorComponent* Component : InComponents)
106   Объявляет — UWorld* World = UnRegister(Component);
107   Если (World)
109     Вызывает ComponentsPair.Push( FMultiComponentReregisterPair(Component, World) )
```

<a id="sym-1368571"></a>

## FMultiComponentReregisterContext::~FMultiComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 114 · function

```
FMultiComponentReregisterContext::~FMultiComponentReregisterContext()
```

AST · строки 114–125

```
117 Цикл — for(auto Iter = ComponentsPair.CreateIterator(); Iter; ++Iter)
119   Объявляет — FMultiComponentReregisterPair& pair = (*Iter);
120   Если (pair.Component)
122     Вызывает ReRegister(pair.Component, pair.World)
```

<a id="sym-1368572"></a>

## FGlobalComponentReregisterContext::FGlobalComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 135 · prototype

```
FGlobalComponentReregisterContext::FGlobalComponentReregisterContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319801)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1368573"></a>

## FGlobalComponentReregisterContext::FGlobalComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 142 · prototype

```
FGlobalComponentReregisterContext::FGlobalComponentReregisterContext(const TArray<UClass * > & ExcludeComponents)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319802)

Комментарий исходника

```
Initialization constructor. 

@param ExcludeComponents - Component types to exclude when reregistering
```

<a id="sym-1368574"></a>

## FGlobalComponentReregisterContext::~FGlobalComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 145 · prototype

```
FGlobalComponentReregisterContext::~FGlobalComponentReregisterContext()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319803)

Комментарий исходника

```
Destructor
```

<a id="sym-1368575"></a>

## FGlobalComponentReregisterContext::DECLARE_EVENT

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 150 · prototype

```
FGlobalComponentReregisterContext::DECLARE_EVENT(FGlobalComponentReregisterContext,FOnGlobalComponentReregisterContextCreated)
```

Явное объявление · строки 150–150

```
Объявляет событие. Аргументы объявления — (FGlobalComponentReregisterContext,FOnGlobalComponentReregisterContextCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1368576"></a>

## FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextCreated

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 151 · function

```
FOnGlobalComponentReregisterContextCreated & FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextCreated()
```

Границы Ctags · строки 151–151

```
151 Возвращает GlobalComponentReregisterContextCreatedEvent
```

<a id="sym-1368577"></a>

## FGlobalComponentReregisterContext::DECLARE_EVENT

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 153 · prototype

```
FGlobalComponentReregisterContext::DECLARE_EVENT(FGlobalComponentReregisterContext,FOnGlobalComponentReregisterContextDestroyed)
```

Явное объявление · строки 153–153

```
Объявляет событие. Аргументы объявления — (FGlobalComponentReregisterContext,FOnGlobalComponentReregisterContextDestroyed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1368578"></a>

## FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 154 · function

```
FOnGlobalComponentReregisterContextDestroyed & FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed()
```

Границы Ctags · строки 154–154

```
154 Возвращает GlobalComponentReregisterContextDestroyedEvent
```

<a id="sym-1368579"></a>

## FGlobalComponentReregisterContext::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 168 · prototype

```
void FGlobalComponentReregisterContext::UpdateAllPrimitiveSceneInfos()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319804)

<a id="sym-1368580"></a>

## TComponentReregisterContext::TComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 177 · function

```
TComponentReregisterContext::TComponentReregisterContext()
```

AST · строки 177–189

```
180 Вызывает FlushRenderingCommands()
183 Цикл — for(TObjectIterator<ComponentType> ComponentIt;ComponentIt;++ComponentIt)
185   Вызывает ComponentContexts.Add(new FComponentReregisterContext(*ComponentIt, &ScenesToUpdateAllPrimitiveSceneInfos))
188 Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1368581"></a>

## TComponentReregisterContext::~TComponentReregisterContext

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 191 · function

```
TComponentReregisterContext::~TComponentReregisterContext()
```

Передаёт управление UpdateAllPrimitiveSceneInfos без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает UpdateAllPrimitiveSceneInfos()
```

<a id="sym-1368582"></a>

## TComponentReregisterContext::UpdateAllPrimitiveSceneInfos

Source/Runtime/Engine/Public/ComponentReregisterContext.h, строка 202 · function

```
void TComponentReregisterContext::UpdateAllPrimitiveSceneInfos()
```

AST · строки 202–207

```
204 Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(ScenesToUpdateAllPrimitiveSceneInfos))
206 Вызывает check(ScenesToUpdateAllPrimitiveSceneInfos.Num() == 0)
```

<a id="sym-1368583"></a>

## ComponentUtils::GetSimpleConstructionScript

Source/Runtime/Engine/Public/ComponentUtils.h, строка 22 · prototype

```
USimpleConstructionScript const * ComponentUtils::GetSimpleConstructionScript(USceneComponent const * Component)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319779)

Комментарий исходника

```
A helper for retrieving the simple-construction-script that this component belongs in.

@param  Component	The component you want the SCS for.
@return The component's blueprint SCS (NULL if one wasn't found).
```

<a id="sym-1368584"></a>

## ComponentUtils::FindCorrespondingSCSNode

Source/Runtime/Engine/Public/ComponentUtils.h, строка 31 · prototype

```
USCS_Node * ComponentUtils::FindCorrespondingSCSNode(USceneComponent const * ComponentObj)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319780)

Комментарий исходника

```
A static helper function for retrieving the simple-construction-script node that
corresponds to the specified scene component template.

@param  ComponentObj	The component you want to find a USCS_Node for
@return A USCS_Node pointer corresponding to the specified component (NULL if we didn't find one)
```

<a id="sym-1368585"></a>

## ComponentUtils::GetAttachedParent

Source/Runtime/Engine/Public/ComponentUtils.h, строка 39 · prototype

```
USceneComponent * ComponentUtils::GetAttachedParent(USceneComponent const * SceneComponentObject)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319781)

Комментарий исходника

```
A static helper function used to retrieve a component's scene parent

@param  SceneComponentObject	The component you want the attached parent for
@return A pointer to the component's scene parent (NULL if there was not one)
```

<a id="sym-1368586"></a>

## FMeshBuildVertexData::Empty

Source/Runtime/Engine/Public/Components.h, строка 108 · function

```
void FMeshBuildVertexData::Empty(int32 Slack=0,int32 NumTexCoords=0,int32 NumBoneInfluences=0)
```

AST · строки 108–130

```
110 Вызывает Position.Empty(Slack)
111 Вызывает TangentX.Empty(Slack)
112 Вызывает TangentY.Empty(Slack)
113 Вызывает TangentZ.Empty(Slack)
114 Вызывает CurveRadius.Empty(Slack)
115 Вызывает Color.Empty(Slack)
117 Вызывает BoneIndices.SetNum(NumBoneInfluences)
118 Вызывает BoneWeights.SetNum(NumBoneInfluences)
119 Цикл — for (int32 Influence = 0; Influence < NumBoneInfluences; ++Influence)
121   Вызывает BoneIndices[Influence].Empty(Slack)
122   Вызывает BoneWeights[Influence].Empty(Slack)
125 Вызывает UVs.SetNum(NumTexCoords)
126 Цикл — for (int32 TexCoord = 0; TexCoord < NumTexCoords; ++TexCoord)
128   Вызывает UVs[TexCoord].Empty(Slack)
```

<a id="sym-1368587"></a>

## RemoveInvalidVertexColor

Source/Runtime/Engine/Public/Components.h, строка 133 · function

```
void RemoveInvalidVertexColor(FMeshBuildVertexView & VertexView)
```

AST · строки 133–158

```
135 Если (VertexView.Color.Num() > 0)
138   Объявляет — uint32 Channel = 255;
140   Перебор — for (const FColor& Color : VertexView.Color)
142     Обновляет Channel операцией &= с Color.R
143     Обновляет Channel операцией &= с Color.G
144     Обновляет Channel операцией &= с Color.B
145     Обновляет Channel операцией &= с Color.A
147     Если (Channel != 255)
149       Выходит из ближайшего цикла или switch — break;
153   Если (Channel == 255)
155     Записывает в VertexView.Color значение {}
```

<a id="sym-1368588"></a>

## RemoveInvalidVertexColor

Source/Runtime/Engine/Public/Components.h, строка 160 · function

```
void RemoveInvalidVertexColor(FConstMeshBuildVertexView & VertexView)
```

AST · строки 160–185

```
162 Если (VertexView.Color.Num() > 0)
165   Объявляет — uint32 Channel = 255;
167   Перебор — for (const FColor& Color : VertexView.Color)
169     Обновляет Channel операцией &= с Color.R
170     Обновляет Channel операцией &= с Color.G
171     Обновляет Channel операцией &= с Color.B
172     Обновляет Channel операцией &= с Color.A
174     Если (Channel != 255)
176       Выходит из ближайшего цикла или switch — break;
180   Если (Channel == 255)
182     Записывает в VertexView.Color значение {}
```

<a id="sym-1368589"></a>

## MakeMeshBuildVertexView

Source/Runtime/Engine/Public/Components.h, строка 188 · function

```
FMeshBuildVertexView MakeMeshBuildVertexView(TArray<FStaticMeshBuildVertex> & InVertices)
```

AST · строки 188–207

```
190 Объявляет — FMeshBuildVertexView View{};
191 Если (InVertices.Num() > 0)
193   Записывает в View.Position значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::Position)
194   Записывает в View.TangentX значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::TangentX)
195   Записывает в View.TangentY значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::TangentY)
196   Записывает в View.TangentZ значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::TangentZ)
197   Записывает в View.CurveRadius значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::CurveRadius)
198   Цикл — for (int32 UVCoord = 0; UVCoord < MAX_STATIC_TEXCOORDS; ++UVCoord)
200     Вызывает View.UVs.Add(MakeStridedView(sizeof(FStaticMeshBuildVertex), &InVertices[0].UVs[UVCoord], InVertices.Num()))
202   Записывает в View.Color значение MakeStridedView(InVertices, &FStaticMeshBuildVertex::Color)
203   Вызывает RemoveInvalidVertexColor(View)
206 Возвращает View
```

<a id="sym-1368590"></a>

## MakeConstMeshBuildVertexView

Source/Runtime/Engine/Public/Components.h, строка 209 · function

```
FConstMeshBuildVertexView MakeConstMeshBuildVertexView(const TConstArrayView<FStaticMeshBuildVertex> & InVertices)
```

AST · строки 209–228

```
211 Объявляет — FConstMeshBuildVertexView View{};
212 Если (InVertices.Num() > 0)
214   Записывает в View.Position значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::Position)
215   Записывает в View.TangentX значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::TangentX)
216   Записывает в View.TangentY значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::TangentY)
217   Записывает в View.TangentZ значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::TangentZ)
218   Записывает в View.CurveRadius значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::CurveRadius)
219   Цикл — for (int32 UVCoord = 0; UVCoord < MAX_STATIC_TEXCOORDS; ++UVCoord)
221     Вызывает View.UVs.Add(MakeConstStridedView(sizeof(FStaticMeshBuildVertex), &InVertices[0].UVs[UVCoord], InVertices.Num()))
223   Записывает в View.Color значение MakeConstStridedView(InVertices, &FStaticMeshBuildVertex::Color)
224   Вызывает RemoveInvalidVertexColor(View)
227 Возвращает View
```

<a id="sym-1368591"></a>

## MakeMeshBuildVertexView

Source/Runtime/Engine/Public/Components.h, строка 231 · function

```
FMeshBuildVertexView MakeMeshBuildVertexView(FMeshBuildVertexData & InVertexData)
```

AST · строки 231–284

```
233 Объявляет — FMeshBuildVertexView View{};
235 Записывает в View.Position значение MakeStridedView(InVertexData.Position)
236 Записывает в View.TangentX значение MakeStridedView(InVertexData.TangentX)
237 Записывает в View.TangentY значение MakeStridedView(InVertexData.TangentY)
238 Записывает в View.TangentZ значение MakeStridedView(InVertexData.TangentZ)
239 Записывает в View.CurveRadius значение MakeStridedView(InVertexData.CurveRadius)
240 Записывает в View.Color значение MakeStridedView(InVertexData.Color)
242 Вызывает View.BoneIndices.Reserve(InVertexData.BoneIndices.Num())
243 Цикл — for (int32 Influence = 0; Influence < InVertexData.BoneIndices.Num(); ++Influence)
245   Если (InVertexData.BoneIndices[Influence].Num() > 0)
247     Вызывает View.BoneIndices.Add(MakeStridedView(sizeof(uint16), &InVertexData.BoneIndices[Influence][0], InVertexData.BoneIndices[Influence].Num()))
249   Иначе
251     Вызывает View.BoneIndices.Add({})
255 Вызывает View.BoneWeights.Reserve(InVertexData.BoneWeights.Num())
256 Цикл — for (int32 Influence = 0; Influence < InVertexData.BoneWeights.Num(); ++Influence)
258   Если (InVertexData.BoneWeights[Influence].Num() > 0)
260     Вызывает View.BoneWeights.Add(MakeStridedView(sizeof(uint16), &InVertexData.BoneWeights[Influence][0], InVertexData.BoneWeights[Influence].Num()))
262   Иначе
264     Вызывает View.BoneWeights.Add({})
268 Вызывает View.UVs.Reserve(InVertexData.UVs.Num())
269 Цикл — for (int32 UVCoord = 0; UVCoord < InVertexData.UVs.Num(); ++UVCoord)
271   Если (InVertexData.UVs[UVCoord].Num() > 0)
273     Вызывает View.UVs.Add(MakeStridedView(sizeof(FVector2f), &InVertexData.UVs[UVCoord][0], InVertexData.UVs[UVCoord].Num()))
275   Иначе
277     Вызывает View.UVs.Add({})
281 Вызывает RemoveInvalidVertexColor(View)
283 Возвращает View
```

<a id="sym-1368592"></a>

## MakeConstMeshBuildVertexView

Source/Runtime/Engine/Public/Components.h, строка 286 · function

```
FConstMeshBuildVertexView MakeConstMeshBuildVertexView(const FMeshBuildVertexData & InVertexData)
```

AST · строки 286–339

```
288 Объявляет — FConstMeshBuildVertexView View{};
290 Записывает в View.Position значение MakeStridedView(InVertexData.Position)
291 Записывает в View.TangentX значение MakeStridedView(InVertexData.TangentX)
292 Записывает в View.TangentY значение MakeStridedView(InVertexData.TangentY)
293 Записывает в View.TangentZ значение MakeStridedView(InVertexData.TangentZ)
294 Записывает в View.CurveRadius значение MakeStridedView(InVertexData.CurveRadius)
295 Записывает в View.Color значение MakeStridedView(InVertexData.Color)
297 Вызывает View.BoneIndices.Reserve(InVertexData.BoneIndices.Num())
298 Цикл — for (int32 Influence = 0; Influence < InVertexData.BoneIndices.Num(); ++Influence)
300   Если (InVertexData.BoneIndices[Influence].Num() > 0)
302     Вызывает View.BoneIndices.Add(MakeStridedView(sizeof(uint16), &InVertexData.BoneIndices[Influence][0], InVertexData.BoneIndices[Influence].Num()))
304   Иначе
306     Вызывает View.BoneIndices.Add({})
310 Вызывает View.BoneWeights.Reserve(InVertexData.BoneWeights.Num())
311 Цикл — for (int32 Influence = 0; Influence < InVertexData.BoneWeights.Num(); ++Influence)
313   Если (InVertexData.BoneWeights[Influence].Num() > 0)
315     Вызывает View.BoneWeights.Add(MakeStridedView(sizeof(uint16), &InVertexData.BoneWeights[Influence][0], InVertexData.BoneWeights[Influence].Num()))
317   Иначе
319     Вызывает View.BoneWeights.Add({})
323 Вызывает View.UVs.Reserve(InVertexData.UVs.Num())
324 Цикл — for (int32 UVCoord = 0; UVCoord < InVertexData.UVs.Num(); ++UVCoord)
326   Если (InVertexData.UVs[UVCoord].Num() > 0)
328     Вызывает View.UVs.Add(MakeStridedView(sizeof(FVector2f), &InVertexData.UVs[UVCoord][0], InVertexData.UVs[UVCoord].Num()))
330   Иначе
332     Вызывает View.UVs.Add({})
336 Вызывает RemoveInvalidVertexColor(View)
338 Возвращает View
```

<a id="sym-1368593"></a>

## MakeStaticMeshVertex

Source/Runtime/Engine/Public/Components.h, строка 342 · function

```
FStaticMeshBuildVertex MakeStaticMeshVertex(const FMeshBuildVertexView & View,int32 Index)
```

AST · строки 342–372

```
344 Объявляет — FStaticMeshBuildVertex Vertex;
346 Записывает в Vertex.Position значение View.Position[Index]
347 Записывает в Vertex.TangentX значение View.TangentX[Index]
348 Записывает в Vertex.TangentY значение View.TangentZ[Index]
349 Записывает в Vertex.TangentZ значение View.TangentY[Index]
350 Записывает в Vertex.CurveRadius значение View.CurveRadius.Num() > 0 ? View.CurveRadius[Index] : 0.f
352 Цикл — for (int32 UVCoord = 0; UVCoord < View.UVs.Num(); ++UVCoord)
354   Записывает в Vertex.UVs[UVCoord] значение View.UVs[UVCoord][Index]
357 Цикл — for (int32 UVCoord = View.UVs.Num(); UVCoord < MAX_STATIC_TEXCOORDS; ++UVCoord)
359   Записывает в Vertex.UVs[UVCoord] значение FVector2f::ZeroVector
362 Если (View.Color.Num() > 0)
364   Записывает в Vertex.Color значение View.Color[Index]
366 Иначе
368   Записывает в Vertex.Color значение FColor::White
371 Возвращает Vertex
```

<a id="sym-1368594"></a>

## MakeStaticMeshVertex

Source/Runtime/Engine/Public/Components.h, строка 374 · function

```
FStaticMeshBuildVertex MakeStaticMeshVertex(const FMeshBuildVertexData & InVertexData,int32 Index)
```

AST · строки 374–395

```
376 Объявляет — FStaticMeshBuildVertex Output;
377 Записывает в Output.Position значение InVertexData.Position[Index]
378 Записывает в Output.TangentX значение InVertexData.TangentX[Index]
379 Записывает в Output.TangentY значение InVertexData.TangentY[Index]
380 Записывает в Output.TangentZ значение InVertexData.TangentZ[Index]
381 Записывает в Output.CurveRadius значение InVertexData.CurveRadius.Num() ? InVertexData.CurveRadius[Index] : 0.f
382 Записывает в Output.Color значение InVertexData.Color.Num() ? InVertexData.Color[Index] : FColor::White
384 Цикл — for (int32 UVCoord = 0; UVCoord < InVertexData.UVs.Num(); ++UVCoord)
386   Записывает в Output.UVs[UVCoord] значение InVertexData.UVs[UVCoord][Index]
389 Цикл — for (int32 UVCoord = InVertexData.UVs.Num(); UVCoord < MAX_STATIC_TEXCOORDS; ++UVCoord)
391   Записывает в Output.UVs[UVCoord] значение FVector2f::ZeroVector
394 Возвращает Output
```

<a id="sym-1368595"></a>

## IComputeTaskWorker::~IComputeTaskWorker

Source/Runtime/Engine/Public/ComputeWorkerInterface.h, строка 30 · prototype

```
IComputeTaskWorker::~IComputeTaskWorker()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368596"></a>

## IComputeTaskWorker::HasWork

Source/Runtime/Engine/Public/ComputeWorkerInterface.h, строка 33 · prototype

```
bool IComputeTaskWorker::HasWork(FName InExecutionGroupName) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368597"></a>

## IComputeTaskWorker::SubmitWork

Source/Runtime/Engine/Public/ComputeWorkerInterface.h, строка 36 · prototype

```
void IComputeTaskWorker::SubmitWork(FComputeContext & Context)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368598"></a>

## IComputeTaskWorker::SubmitWork

Source/Runtime/Engine/Public/ComputeWorkerInterface.h, строка 39 · prototype

```
void IComputeTaskWorker::SubmitWork(FRDGBuilder & GraphBuilder,FName InExecutionGroupName,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323706)

<a id="sym-1368599"></a>

## FlushResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 59 · prototype

```
void FlushResourceStreaming()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323707)

Комментарий исходника

```
Helper function to flush resource streaming.
```

<a id="sym-1368600"></a>

## FStreamingViewInfo::FStreamingViewInfo

Source/Runtime/Engine/Public/ContentStreaming.h, строка 78 · function

```
FStreamingViewInfo::FStreamingViewInfo(const FVector & InViewOrigin,float InScreenSize,float InFOVScreenSize,float InBoostFactor,bool bInOverrideLocation,float InDuration,TWeakObjectPtr<AActor> InActorToBoost,TWeakObjectPtr<UWorld> InWorld)
```

AST · строки 78–88

```
79 Инициализирует — : ViewOrigin( InViewOrigin ) , ScreenSize( InScreenSize ) , FOVScreenSize( InFOVScreenSize ) , BoostFactor( InBoostFactor ) , Duration( InDuration ) , bOverrideLocation( bInOverrideLocation ) , ActorToBoost( InActorToBoost ) , World( InWorld )
87 Пустое тело функции.
```

<a id="sym-1368601"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 114 · prototype

```
FAudioChunkHandle::FAudioChunkHandle()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323774)

<a id="sym-1368602"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 115 · prototype

```
FAudioChunkHandle::FAudioChunkHandle(const FAudioChunkHandle & Other)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323776)

<a id="sym-1368603"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 116 · prototype

```
FAudioChunkHandle::FAudioChunkHandle(FAudioChunkHandle && Other)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323777)

<a id="sym-1368604"></a>

## FAudioChunkHandle::operator =

Source/Runtime/Engine/Public/ContentStreaming.h, строка 118 · prototype

```
FAudioChunkHandle & FAudioChunkHandle::operator =(const FAudioChunkHandle & Other)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323779)

<a id="sym-1368605"></a>

## FAudioChunkHandle::operator =

Source/Runtime/Engine/Public/ContentStreaming.h, строка 119 · prototype

```
FAudioChunkHandle & FAudioChunkHandle::operator =(FAudioChunkHandle && Other)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323778)

<a id="sym-1368606"></a>

## FAudioChunkHandle::~FAudioChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 121 · prototype

```
FAudioChunkHandle::~FAudioChunkHandle()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323780)

<a id="sym-1368607"></a>

## FAudioChunkHandle::GetData

Source/Runtime/Engine/Public/ContentStreaming.h, строка 124 · prototype

```
const uint8 * FAudioChunkHandle::GetData() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323781)

Комментарий исходника

```
gets a pointer to the compressed chunk.
```

<a id="sym-1368608"></a>

## FAudioChunkHandle::Num

Source/Runtime/Engine/Public/ContentStreaming.h, строка 127 · prototype

```
uint32 FAudioChunkHandle::Num() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323782)

Комментарий исходника

```
Returns the num bytes pointed to by GetData().
```

<a id="sym-1368609"></a>

## FAudioChunkHandle::IsValid

Source/Runtime/Engine/Public/ContentStreaming.h, строка 130 · prototype

```
bool FAudioChunkHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323783)

Комментарий исходника

```
Checks whether this points to a valid compressed chunk.
```

<a id="sym-1368610"></a>

## FAudioChunkHandle::IsStale

Source/Runtime/Engine/Public/ContentStreaming.h, строка 134 · prototype

```
bool FAudioChunkHandle::IsStale() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323784)

Комментарий исходника

```
If the soundwave has been recompressed, the compressed audio retained by this handle will not be up to date, and this will return true.
```

<a id="sym-1368611"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 139 · prototype

```
FAudioChunkHandle::FAudioChunkHandle(const uint8 * InData,uint32 NumBytes,const TSharedRef<const FSoundWaveData> & InSoundWave,const FName & SoundWaveName,uint32 InChunkIndex,uint64 InCacheLookupID)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323775)

Комментарий исходника

```
This constructor should only be called by an implementation of IAudioStreamingManager.
```

<a id="sym-1368612"></a>

## IStreamingManager::IStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 164 · function

```
IStreamingManager::IStreamingManager()
```

AST · строки 164–168

```
165 Инициализирует — : NumWantingResources(0) , NumWantingResourcesCounter(0)
167 Пустое тело функции.
```

<a id="sym-1368613"></a>

## IStreamingManager::~IStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 171 · prototype

```
IStreamingManager::~IStreamingManager()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368614"></a>

## IStreamingManager::Get

Source/Runtime/Engine/Public/ContentStreaming.h, строка 173 · prototype

```
struct:FStreamingManagerCollection & IStreamingManager::Get()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323719)

<a id="sym-1368615"></a>

## IStreamingManager::Get_Concurrent

Source/Runtime/Engine/Public/ContentStreaming.h, строка 176 · prototype

```
struct:FStreamingManagerCollection * IStreamingManager::Get_Concurrent()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323720)

Комментарий исходника

```
Same as get but could fail if state not allocated or shutdown.
```

<a id="sym-1368616"></a>

## IStreamingManager::Shutdown

Source/Runtime/Engine/Public/ContentStreaming.h, строка 178 · prototype

```
void IStreamingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323721)

<a id="sym-1368617"></a>

## IStreamingManager::HasShutdown

Source/Runtime/Engine/Public/ContentStreaming.h, строка 181 · prototype

```
bool IStreamingManager::HasShutdown()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323722)

Комментарий исходника

```
Checks if the streaming manager has already been shut down. *
```

<a id="sym-1368618"></a>

## IStreamingManager::Tick

Source/Runtime/Engine/Public/ContentStreaming.h, строка 189 · prototype

```
void IStreamingManager::Tick(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323729)

Комментарий исходника

```
Calls UpdateResourceStreaming(), and does per-frame cleaning. Call once per frame.

@param DeltaTime				Time since last call in seconds
@param bProcessEverything	[opt] If true, process all resources with no throttling limits
```

<a id="sym-1368619"></a>

## IStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 197 · prototype

```
void IStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368620"></a>

## IStreamingManager::StreamAllResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 205 · prototype

```
int32 IStreamingManager::StreamAllResources(float TimeLimit=0.0f)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323730)

Комментарий исходника

```
Streams in/out all resources that wants to and blocks until it's done.

@param TimeLimit					Maximum number of seconds to wait for streaming I/O. If zero, uses .ini setting
@return							Number of streaming requests still in flight, if the time limit was reached before they were finished.
```

<a id="sym-1368621"></a>

## IStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/ContentStreaming.h, строка 214 · prototype

```
int32 IStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368622"></a>

## IStreamingManager::CancelForcedResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 219 · prototype

```
void IStreamingManager::CancelForcedResources()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368623"></a>

## IStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Public/ContentStreaming.h, строка 224 · prototype

```
void IStreamingManager::NotifyLevelChange()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368624"></a>

## IStreamingManager::RemoveStreamingViews

Source/Runtime/Engine/Public/ContentStreaming.h, строка 231 · prototype

```
void IStreamingManager::RemoveStreamingViews(ERemoveStreamingViews RemovalType)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323728)

Комментарий исходника

```
Removes streaming views from the streaming manager. This is also called by Tick().

@param RemovalType	What types of views to remove (all or just the normal views)
```

<a id="sym-1368625"></a>

## IStreamingManager::AddViewInformation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 244 · prototype

```
void IStreamingManager::AddViewInformation(const FVector & ViewOrigin,float ScreenSize,float FOVScreenSize,float BoostFactor=1.0f,bool bOverrideLocation=false,float Duration=0.0f,TWeakObjectPtr<AActor> InActorToBoost=NULL,TWeakObjectPtr<UWorld> InWorld=NULL)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323726)

Комментарий исходника

```
Adds the passed in view information to the static array.

@param ScreenSize			Screen size
@param FOVScreenSize			Screen size taking FOV into account
@param BoostFactor			A factor that affects all streaming distances for this location. 1.0f is default. Higher means higher-resolution textures and vice versa.
@param bOverrideLocation		Whether this is an override location, which forces the streaming system to ignore all other regular locations
@param Duration				How long the streaming system should keep checking this location, in seconds. 0 means just for the next Tick.
@param InActorToBoost		Optional pointer to an actor who's textures should have their streaming priority boosted
@param InWorld				The world this view is located in
```

<a id="sym-1368626"></a>

## IStreamingManager::AddViewLocation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 255 · prototype

```
void IStreamingManager::AddViewLocation(const FVector & Location,float BoostFactor=1.0f,bool bOverrideLocation=false,float Duration=0.0f)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323727)

Комментарий исходника

```
Queue up view locations to the streaming system. These locations will be added properly at the next call to AddViewInformation,
re-using the screensize and FOV settings.

@param Location				World-space view origin
@param BoostFactor			A factor that affects all streaming distances for this location. 1.0f is default. Higher means higher-resolution textures and vice versa.
@param bOverrideLocation		Whether this is an override location, which forces the streaming system to ignore all other locations
@param Duration				How long the streaming system should keep checking this location, in seconds. 0 means just for the next Tick.
```

<a id="sym-1368627"></a>

## IStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Public/ContentStreaming.h, строка 258 · prototype

```
void IStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368628"></a>

## IStreamingManager::Exec

Source/Runtime/Engine/Public/ContentStreaming.h, строка 268 · function

```
bool IStreamingManager::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–271

```
270 Возвращает false
```

<a id="sym-1368629"></a>

## IStreamingManager::AddLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 274 · prototype

```
void IStreamingManager::AddLevel(class ULevel * Level)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368630"></a>

## IStreamingManager::RemoveLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 277 · prototype

```
void IStreamingManager::RemoveLevel(class ULevel * Level)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368631"></a>

## IStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 282 · prototype

```
void IStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368632"></a>

## IStreamingManager::NotifyActorDestroyed

Source/Runtime/Engine/Public/ContentStreaming.h, строка 285 · function

```
void IStreamingManager::NotifyActorDestroyed(AActor * Actor)
```

AST · строки 285–287

```
286 Пустое тело функции.
```

<a id="sym-1368633"></a>

## IStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Public/ContentStreaming.h, строка 290 · function

```
void IStreamingManager::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

AST · строки 290–292

```
291 Пустое тело функции.
```

<a id="sym-1368634"></a>

## IStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Public/ContentStreaming.h, строка 295 · function

```
void IStreamingManager::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

AST · строки 295–297

```
296 Пустое тело функции.
```

<a id="sym-1368635"></a>

## IStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Public/ContentStreaming.h, строка 300 · function

```
void IStreamingManager::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

AST · строки 300–302

```
301 Пустое тело функции.
```

<a id="sym-1368636"></a>

## IStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Public/ContentStreaming.h, строка 304 · prototype

```
void IStreamingManager::NotifyPrimitiveDetached(const UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323791)

<a id="sym-1368637"></a>

## IStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Public/ContentStreaming.h, строка 305 · prototype

```
void IStreamingManager::NotifyPrimitiveUpdated(const UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323792)

<a id="sym-1368638"></a>

## IStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Public/ContentStreaming.h, строка 306 · prototype

```
void IStreamingManager::NotifyPrimitiveUpdated_Concurrent(const UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323793)

<a id="sym-1368639"></a>

## IStreamingManager::GetNumViews

Source/Runtime/Engine/Public/ContentStreaming.h, строка 309 · function

```
int32 IStreamingManager::GetNumViews() const
```

Возвращает результат CurrentViewInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает CurrentViewInfos.Num()
```

<a id="sym-1368640"></a>

## IStreamingManager::GetViewInformation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 315 · function

```
const FStreamingViewInfo & IStreamingManager::GetViewInformation(int32 ViewIndex) const
```

Возвращает результат индексирования CurrentViewInfos значением ViewIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CurrentViewInfos.

Границы Ctags · строки 315–318

```
317 Возвращает CurrentViewInfos[ViewIndex]
```

<a id="sym-1368641"></a>

## IStreamingManager::GetNumWantingResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 321 · function

```
int32 IStreamingManager::GetNumWantingResources() const
```

AST · строки 321–324

```
323 Возвращает NumWantingResources
```

<a id="sym-1368642"></a>

## IStreamingManager::GetNumWantingResourcesID

Source/Runtime/Engine/Public/ContentStreaming.h, строка 332 · function

```
int32 IStreamingManager::GetNumWantingResourcesID() const
```

AST · строки 332–335

```
334 Возвращает NumWantingResourcesCounter
```

<a id="sym-1368643"></a>

## IStreamingManager::PropagateLightingScenarioChange

Source/Runtime/Engine/Public/ContentStreaming.h, строка 338 · function

```
void IStreamingManager::PropagateLightingScenarioChange()
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-1368644"></a>

## IStreamingManager::OnAudioStreamingParamsChanged

Source/Runtime/Engine/Public/ContentStreaming.h, строка 343 · function

```
void IStreamingManager::OnAudioStreamingParamsChanged()
```

Границы Ctags · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-1368645"></a>

## IStreamingManager::SetupViewInfos

Source/Runtime/Engine/Public/ContentStreaming.h, строка 354 · prototype

```
void IStreamingManager::SetupViewInfos(float DeltaTime)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323725)

Комментарий исходника

```
Sets up the CurrentViewInfos array based on PendingViewInfos, LastingViewInfos and SecondaryLocations.
Removes out-dated LastingViewInfos.

@param DeltaTime		Time since last call in seconds
```

<a id="sym-1368646"></a>

## IStreamingManager::AddViewInfoToArray

Source/Runtime/Engine/Public/ContentStreaming.h, строка 369 · prototype

```
void IStreamingManager::AddViewInfoToArray(TArray<FStreamingViewInfo> & ViewInfos,const FVector & ViewOrigin,float ScreenSize,float FOVScreenSize,float BoostFactor,bool bOverrideLocation,float Duration,TWeakObjectPtr<AActor> InActorToBoost,TWeakObjectPtr<UWorld> InWorld)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323723)

Комментарий исходника

```
Adds the passed in view information to the static array.

@param ViewInfos				Array to add the view to
@param ViewOrigin			View origin
@param ScreenSize			Screen size
@param FOVScreenSize			Screen size taking FOV into account
@param BoostFactor			A factor that affects all streaming distances for this location. 1.0f is default. Higher means higher-resolution textures and vice versa.
@param bOverrideLocation		Whether this is an override location, which forces the streaming system to ignore all other regular locations
@param Duration				How long the streaming system should keep checking this location (in seconds). 0 means just for the next Tick.
@param InActorToBoost		Optional pointer to an actor who's textures should have their streaming priority boosted
@param InWorld				The world this view is located in
```

<a id="sym-1368647"></a>

## IStreamingManager::RemoveViewInfoFromArray

Source/Runtime/Engine/Public/ContentStreaming.h, строка 377 · prototype

```
void IStreamingManager::RemoveViewInfoFromArray(TArray<FStreamingViewInfo> & ViewInfos,const FVector & ViewOrigin)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323724)

Комментарий исходника

```
Remove view infos with the same location from the given array.

@param ViewInfos				[in/out] Array to remove the view from
@param ViewOrigin			View origin
```

<a id="sym-1368648"></a>

## IStreamingManager::FSecondaryLocation::FSecondaryLocation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 381 · function

```
IStreamingManager::FSecondaryLocation::FSecondaryLocation(const FVector & InLocation,float InBoostFactor,bool bInOverrideLocation,float InDuration)
```

AST · строки 381–387

```
382 Инициализирует — : Location( InLocation ) , BoostFactor( InBoostFactor ) , Duration( InDuration ) , bOverrideLocation( bInOverrideLocation )
386 Пустое тело функции.
```

<a id="sym-1368649"></a>

## IRenderAssetStreamingManager::UpdateIndividualRenderAsset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 435 · prototype

```
void IRenderAssetStreamingManager::UpdateIndividualRenderAsset(UStreamableRenderAsset * RenderAsset)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368650"></a>

## IRenderAssetStreamingManager::FastForceFullyResident

Source/Runtime/Engine/Public/ContentStreaming.h, строка 438 · prototype

```
bool IRenderAssetStreamingManager::FastForceFullyResident(UStreamableRenderAsset * RenderAsset)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368651"></a>

## IRenderAssetStreamingManager::BoostTextures

Source/Runtime/Engine/Public/ContentStreaming.h, строка 444 · prototype

```
void IRenderAssetStreamingManager::BoostTextures(AActor * Actor,float BoostFactor)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368652"></a>

## IRenderAssetStreamingManager::StreamOutRenderAssetData

Source/Runtime/Engine/Public/ContentStreaming.h, строка 451 · prototype

```
bool IRenderAssetStreamingManager::StreamOutRenderAssetData(int64 RequiredMemorySize)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368653"></a>

## IRenderAssetStreamingManager::AddStreamingRenderAsset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 454 · prototype

```
void IRenderAssetStreamingManager::AddStreamingRenderAsset(UStreamableRenderAsset * RenderAsset)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368654"></a>

## IRenderAssetStreamingManager::RemoveStreamingRenderAsset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 457 · prototype

```
void IRenderAssetStreamingManager::RemoveStreamingRenderAsset(UStreamableRenderAsset * RenderAsset)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368655"></a>

## IRenderAssetStreamingManager::IsFullyStreamedIn

Source/Runtime/Engine/Public/ContentStreaming.h, строка 460 · prototype

```
bool IRenderAssetStreamingManager::IsFullyStreamedIn(UStreamableRenderAsset * RenderAsset)
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368656"></a>

## IRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 470 · prototype

```
bool IRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368657"></a>

## IRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 471 · prototype

```
void IRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368658"></a>

## IRenderAssetStreamingManager::GetMemoryOverBudget

Source/Runtime/Engine/Public/ContentStreaming.h, строка 473 · prototype

```
int64 IRenderAssetStreamingManager::GetMemoryOverBudget() const
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368659"></a>

## IRenderAssetStreamingManager::GetPoolSize

Source/Runtime/Engine/Public/ContentStreaming.h, строка 476 · prototype

```
int64 IRenderAssetStreamingManager::GetPoolSize() const
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368660"></a>

## IRenderAssetStreamingManager::GetRequiredPoolSize

Source/Runtime/Engine/Public/ContentStreaming.h, строка 479 · prototype

```
int64 IRenderAssetStreamingManager::GetRequiredPoolSize() const
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368661"></a>

## IRenderAssetStreamingManager::GetMaxEverRequired

Source/Runtime/Engine/Public/ContentStreaming.h, строка 482 · prototype

```
int64 IRenderAssetStreamingManager::GetMaxEverRequired() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368662"></a>

## IRenderAssetStreamingManager::GetCachedMips

Source/Runtime/Engine/Public/ContentStreaming.h, строка 485 · prototype

```
float IRenderAssetStreamingManager::GetCachedMips() const
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368663"></a>

## IRenderAssetStreamingManager::ResetMaxEverRequired

Source/Runtime/Engine/Public/ContentStreaming.h, строка 488 · prototype

```
void IRenderAssetStreamingManager::ResetMaxEverRequired()
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368664"></a>

## IRenderAssetStreamingManager::PauseRenderAssetStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 491 · prototype

```
void IRenderAssetStreamingManager::PauseRenderAssetStreaming(bool bInShouldPause)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368665"></a>

## IRenderAssetStreamingManager::GetObjectReferenceBounds

Source/Runtime/Engine/Public/ContentStreaming.h, строка 494 · prototype

```
void IRenderAssetStreamingManager::GetObjectReferenceBounds(const UObject * RefObject,TArray<FBox> & AssetBoxes)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368666"></a>

## IRenderAssetStreamingManager::__anon7802d4e60102

Source/Runtime/Engine/Public/ContentStreaming.h, строка 496 · function

```
IRenderAssetStreamingManager::__anon7802d4e60102(const IPrimitiveComponent*)
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — []
496 Возвращает true
```

<a id="sym-1368667"></a>

## IRenderAssetStreamingManager::GetAssetComponents

Source/Runtime/Engine/Public/ContentStreaming.h, строка 499 · prototype

```
void IRenderAssetStreamingManager::GetAssetComponents(const UStreamableRenderAsset * RenderAsset,TArray<const IPrimitiveComponent * > & OutComps,TFunction<bool (const IPrimitiveComponent *)> ShouldChoose=+ShouldChooseDefault)
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368668"></a>

## IRenderAssetStreamingManager::UpdateIndividualTexture

Source/Runtime/Engine/Public/ContentStreaming.h, строка 505 · prototype

```
void IRenderAssetStreamingManager::UpdateIndividualTexture(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323731)

Комментарий исходника

```
BEGIN: APIs for backward compatibility
```

<a id="sym-1368669"></a>

## IRenderAssetStreamingManager::StreamOutTextureData

Source/Runtime/Engine/Public/ContentStreaming.h, строка 506 · prototype

```
bool IRenderAssetStreamingManager::StreamOutTextureData(int64 RequiredMemorySize)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323732)

<a id="sym-1368670"></a>

## IRenderAssetStreamingManager::AddStreamingTexture

Source/Runtime/Engine/Public/ContentStreaming.h, строка 507 · prototype

```
void IRenderAssetStreamingManager::AddStreamingTexture(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323733)

<a id="sym-1368671"></a>

## IRenderAssetStreamingManager::RemoveStreamingTexture

Source/Runtime/Engine/Public/ContentStreaming.h, строка 508 · prototype

```
void IRenderAssetStreamingManager::RemoveStreamingTexture(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323734)

<a id="sym-1368672"></a>

## IRenderAssetStreamingManager::PauseTextureStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 509 · prototype

```
void IRenderAssetStreamingManager::PauseTextureStreaming(bool bInShouldPause)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323735)

<a id="sym-1368673"></a>

## IRenderAssetStreamingManager::MarkMountedStateDirty

Source/Runtime/Engine/Public/ContentStreaming.h, строка 513 · prototype

```
void IRenderAssetStreamingManager::MarkMountedStateDirty(FIoFilenameHash FilenameHash)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368674"></a>

## IRenderAssetStreamingManager::AddRenderedTextureStats

Source/Runtime/Engine/Public/ContentStreaming.h, строка 515 · prototype

```
void IRenderAssetStreamingManager::AddRenderedTextureStats(TMap<FString,FRenderedTextureStats> & InOutRenderedTextureAssets)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368675"></a>

## IRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned

Source/Runtime/Engine/Public/ContentStreaming.h, строка 517 · prototype

```
void IRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned(UStreamableRenderAsset * OwningRenderAsset,TRefCountPtr<FRenderAssetUpdate> & RenderAssetUpdate)
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368676"></a>

## IRenderAssetStreamingManager::InvalidateFileCache

Source/Runtime/Engine/Public/ContentStreaming.h, строка 520 · prototype

```
void IRenderAssetStreamingManager::InvalidateFileCache()
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368677"></a>

## IAudioStreamingManager::AddForceInlineSoundWave

Source/Runtime/Engine/Public/ContentStreaming.h, строка 538 · function

```
void IAudioStreamingManager::AddForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & SoundWaveData)
```

Границы Ctags · строки 538–538

```
538 Пустое тело функции.
```

<a id="sym-1368678"></a>

## IAudioStreamingManager::RemoveForceInlineSoundWave

Source/Runtime/Engine/Public/ContentStreaming.h, строка 541 · function

```
void IAudioStreamingManager::RemoveForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & SoundWaveData)
```

Границы Ctags · строки 541–541

```
541 Пустое тело функции.
```

<a id="sym-1368679"></a>

## IAudioStreamingManager::AddForceInlineSoundWave

Source/Runtime/Engine/Public/ContentStreaming.h, строка 544 · function

```
void IAudioStreamingManager::AddForceInlineSoundWave(const TSharedPtr<FSoundWaveProxy> & SoundWave)
```

Границы Ctags · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-1368680"></a>

## IAudioStreamingManager::RemoveForceInlineSoundWave

Source/Runtime/Engine/Public/ContentStreaming.h, строка 547 · function

```
void IAudioStreamingManager::RemoveForceInlineSoundWave(const TSharedPtr<FSoundWaveProxy> & SoundWave)
```

Границы Ctags · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1368681"></a>

## IAudioStreamingManager::__anon7802d4e60202

Source/Runtime/Engine/Public/ContentStreaming.h, строка 557 · function

```
IAudioStreamingManager::__anon7802d4e60202(EAudioChunkLoadResult)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — []
557 Пустое тело функции.
```

<a id="sym-1368682"></a>

## IAudioStreamingManager::RequestChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 558 · prototype

```
bool IAudioStreamingManager::RequestChunk(const TSharedRef<const FSoundWaveData> & SoundWave,uint32 ChunkIndex,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted=LoadCompletedDefault,ENamedThreads::Type ThreadToCallOnLoadCompletedOn=ENamedThreads::AnyThread,bool bForImmediatePlayback=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323785)

<a id="sym-1368683"></a>

## IAudioStreamingManager::RequestChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 561 · function

```
bool IAudioStreamingManager::RequestChunk(const TSharedPtr<const FSoundWaveProxy> & SoundWave,uint32 ChunkIndex,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted=LoadCompletedDefault,ENamedThreads::Type ThreadToCallOnLoadCompletedOn=ENamedThreads::AnyThread,bool bForImmediatePlayback=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 561–561

```
561 Возвращает false
```

<a id="sym-1368684"></a>

## IAudioStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 573 · prototype

```
FAudioChunkHandle IAudioStreamingManager::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & SoundWave,uint32 ChunkIndex,bool bBlockForLoad=false,bool bForImmediatePlayback=false) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323786)

Комментарий исходника

```
Gets a pointer to a chunk of audio data

@param SoundWave		SoundWave we want a chunk from
@param ChunkIndex	Index of the chunk we want
@param bBlockForLoad if true, will block this thread until we finish loading this chunk.
@param bForImmediatePlayback if true, will optionally reprioritize this chunk's load request. See au.streamcaching.PlaybackRequestPriority.
@return a handle to the loaded chunk. Can return a default constructed FAudioChunkHandle if the chunk is not loaded yet.
```

<a id="sym-1368685"></a>

## IAudioStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 576 · function

```
FAudioChunkHandle IAudioStreamingManager::GetLoadedChunk(const TSharedPtr<const FSoundWaveProxy> & SoundWave,uint32 ChunkIndex,bool bBlockForLoad=false,bool bForImmediatePlayback=false) const
```

AST · строки 576–576

```
576 Возвращает {}
```

<a id="sym-1368686"></a>

## IAudioStreamingManager::TrimMemory

Source/Runtime/Engine/Public/ContentStreaming.h, строка 584 · prototype

```
uint64 IAudioStreamingManager::TrimMemory(uint64 NumBytesToFree)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368687"></a>

## IAudioStreamingManager::RenderStatAudioStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 589 · prototype

```
int32 IAudioStreamingManager::RenderStatAudioStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368688"></a>

## IAudioStreamingManager::GenerateMemoryReport

Source/Runtime/Engine/Public/ContentStreaming.h, строка 594 · prototype

```
FString IAudioStreamingManager::GenerateMemoryReport()
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368689"></a>

## IAudioStreamingManager::SetProfilingMode

Source/Runtime/Engine/Public/ContentStreaming.h, строка 599 · prototype

```
void IAudioStreamingManager::SetProfilingMode(bool bEnabled)
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368690"></a>

## IAudioStreamingManager::HandleStarvation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 605 · function

```
void IAudioStreamingManager::HandleStarvation(const TSharedRef<const FSoundWaveData> & SoundWaveData,const uint32 ChunkIndex,const uint32 InBytesProduced,const uint32 InBytesExpected)
```

AST · строки 605–605

```
605 Пустое тело функции.
```

<a id="sym-1368691"></a>

## IAudioStreamingManager::HandleStarvation

Source/Runtime/Engine/Public/ContentStreaming.h, строка 608 · prototype

```
void IAudioStreamingManager::HandleStarvation(const TSharedPtr<FSoundWaveProxy> & SoundWave,const uint32 ChunkIndex,const uint32 InBytesProduced,const uint32 InBytesExpected)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323787)

<a id="sym-1368692"></a>

## IAudioStreamingManager::BuildChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 615 · prototype

```
FAudioChunkHandle IAudioStreamingManager::BuildChunkHandle(const uint8 * InData,uint32 NumBytes,const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FName & SoundWaveName,uint32 InChunkIndex,uint64 CacheLookupID)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323788)

Комментарий исходника

```
This can be called by implementers of IAudioStreamingManager to construct an FAudioChunkHandle using an otherwise inaccessible constructor.
```

<a id="sym-1368693"></a>

## IAudioStreamingManager::BuildChunkHandle

Source/Runtime/Engine/Public/ContentStreaming.h, строка 618 · prototype

```
FAudioChunkHandle IAudioStreamingManager::BuildChunkHandle(const uint8 * InData,uint32 NumBytes,const TSharedPtr<FSoundWaveProxy> & InSoundWave,const FName & SoundWaveName,uint32 InChunkIndex,uint64 CacheLookupID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1368694"></a>

## IAudioStreamingManager::AddReferenceToChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 623 · prototype

```
void IAudioStreamingManager::AddReferenceToChunk(const FAudioChunkHandle & InHandle)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368695"></a>

## IAudioStreamingManager::RemoveReferenceToChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 628 · prototype

```
void IAudioStreamingManager::RemoveReferenceToChunk(const FAudioChunkHandle & InHandle)
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368696"></a>

## IAudioStreamingManager::AddMemoryCountedFeature

Source/Runtime/Engine/Public/ContentStreaming.h, строка 634 · function

```
void IAudioStreamingManager::AddMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

Границы Ctags · строки 634–634

```
634 Пустое тело функции.
```

<a id="sym-1368697"></a>

## IAudioStreamingManager::RemoveMemoryCountedFeature

Source/Runtime/Engine/Public/ContentStreaming.h, строка 639 · function

```
void IAudioStreamingManager::RemoveMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

Границы Ctags · строки 639–639

```
639 Пустое тело функции.
```

<a id="sym-1368698"></a>

## IAudioStreamingManager::LogWarning

Source/Runtime/Engine/Public/ContentStreaming.h, строка 643 · prototype

```
void IAudioStreamingManager::LogWarning()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323790)

<a id="sym-1368699"></a>

## FDummyAudioStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 651 · function

```
void FDummyAudioStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

AST · строки 651–651

```
651 Пустое тело функции.
```

<a id="sym-1368700"></a>

## FDummyAudioStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/ContentStreaming.h, строка 652 · function

```
int32 FDummyAudioStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

AST · строки 652–652

```
652 Возвращает 0
```

<a id="sym-1368701"></a>

## FDummyAudioStreamingManager::CancelForcedResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 653 · function

```
void FDummyAudioStreamingManager::CancelForcedResources()
```

AST · строки 653–653

```
653 Пустое тело функции.
```

<a id="sym-1368702"></a>

## FDummyAudioStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Public/ContentStreaming.h, строка 654 · function

```
void FDummyAudioStreamingManager::NotifyLevelChange()
```

AST · строки 654–654

```
654 Пустое тело функции.
```

<a id="sym-1368703"></a>

## FDummyAudioStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Public/ContentStreaming.h, строка 655 · function

```
void FDummyAudioStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 655–655

```
655 Пустое тело функции.
```

<a id="sym-1368704"></a>

## FDummyAudioStreamingManager::AddLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 656 · function

```
void FDummyAudioStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1368705"></a>

## FDummyAudioStreamingManager::RemoveLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 657 · function

```
void FDummyAudioStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 657–657

```
657 Пустое тело функции.
```

<a id="sym-1368706"></a>

## FDummyAudioStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 658 · function

```
void FDummyAudioStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 658–658

```
658 Пустое тело функции.
```

<a id="sym-1368707"></a>

## FDummyAudioStreamingManager::AddMemoryCountedFeature

Source/Runtime/Engine/Public/ContentStreaming.h, строка 660 · function

```
void FDummyAudioStreamingManager::AddMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 660–660

```
660 Пустое тело функции.
```

<a id="sym-1368708"></a>

## FDummyAudioStreamingManager::RemoveMemoryCountedFeature

Source/Runtime/Engine/Public/ContentStreaming.h, строка 661 · function

```
void FDummyAudioStreamingManager::RemoveMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 661–661

```
661 Пустое тело функции.
```

<a id="sym-1368709"></a>

## FDummyAudioStreamingManager::RequestChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 662 · function

```
bool FDummyAudioStreamingManager::RequestChunk(const TSharedRef<const FSoundWaveData> & SoundWaveData,uint32 ChunkIndex,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted=LoadCompletedDefault,ENamedThreads::Type ThreadToCallOnLoadCompletedOn=ENamedThreads::AnyThread,bool bForImmediatePlayback=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–662

```
662 Возвращает false
```

<a id="sym-1368710"></a>

## FDummyAudioStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 663 · function

```
FAudioChunkHandle FDummyAudioStreamingManager::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & SoundWave,uint32 ChunkIndex,bool bBlockForLoad=false,bool bForImmediatePlayback=false) const
```

Возвращает результат FAudioChunkHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–663

```
663 Возвращает FAudioChunkHandle()
```

<a id="sym-1368711"></a>

## FDummyAudioStreamingManager::TrimMemory

Source/Runtime/Engine/Public/ContentStreaming.h, строка 664 · function

```
uint64 FDummyAudioStreamingManager::TrimMemory(uint64 NumBytesToFree)
```

AST · строки 664–664

```
664 Возвращает 0
```

<a id="sym-1368712"></a>

## FDummyAudioStreamingManager::RenderStatAudioStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 665 · function

```
int32 FDummyAudioStreamingManager::RenderStatAudioStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 665–665

```
665 Возвращает 0
```

<a id="sym-1368713"></a>

## FDummyAudioStreamingManager::GenerateMemoryReport

Source/Runtime/Engine/Public/ContentStreaming.h, строка 666 · function

```
FString FDummyAudioStreamingManager::GenerateMemoryReport()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–666

```
666 Возвращает TEXT("")
```

<a id="sym-1368714"></a>

## FDummyAudioStreamingManager::SetProfilingMode

Source/Runtime/Engine/Public/ContentStreaming.h, строка 667 · function

```
void FDummyAudioStreamingManager::SetProfilingMode(bool bEnabled)
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-1368715"></a>

## FDummyAudioStreamingManager::AddReferenceToChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 670 · function

```
void FDummyAudioStreamingManager::AddReferenceToChunk(const FAudioChunkHandle & InHandle)
```

AST · строки 670–670

```
670 Пустое тело функции.
```

<a id="sym-1368716"></a>

## FDummyAudioStreamingManager::RemoveReferenceToChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 671 · function

```
void FDummyAudioStreamingManager::RemoveReferenceToChunk(const FAudioChunkHandle & InHandle)
```

AST · строки 671–671

```
671 Пустое тело функции.
```

<a id="sym-1368717"></a>

## IAnimationStreamingManager::AddStreamingAnim

Source/Runtime/Engine/Public/ContentStreaming.h, строка 680 · prototype

```
void IAnimationStreamingManager::AddStreamingAnim(UAnimStreamable * Anim)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368718"></a>

## IAnimationStreamingManager::RemoveStreamingAnim

Source/Runtime/Engine/Public/ContentStreaming.h, строка 683 · prototype

```
bool IAnimationStreamingManager::RemoveStreamingAnim(UAnimStreamable * Anim)
```

Явное объявление · строки 683–683

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368719"></a>

## IAnimationStreamingManager::GetMemorySizeForAnim

Source/Runtime/Engine/Public/ContentStreaming.h, строка 686 · prototype

```
SIZE_T IAnimationStreamingManager::GetMemorySizeForAnim(const UAnimStreamable * Anim)
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368720"></a>

## IAnimationStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Public/ContentStreaming.h, строка 695 · prototype

```
const FCompressedAnimSequence * IAnimationStreamingManager::GetLoadedChunk(const UAnimStreamable * Anim,uint32 ChunkIndex,bool bRequestNextChunk) const
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368721"></a>

## FStreamingManagerCollection::FStreamingManagerCollection

Source/Runtime/Engine/Public/ContentStreaming.h, строка 705 · prototype

```
FStreamingManagerCollection::FStreamingManagerCollection()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323736)

Комментарий исходника

```
Default constructor, initializing all member variables.
```

<a id="sym-1368722"></a>

## FStreamingManagerCollection::~FStreamingManagerCollection

Source/Runtime/Engine/Public/ContentStreaming.h, строка 706 · prototype

```
FStreamingManagerCollection::~FStreamingManagerCollection()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323737)

<a id="sym-1368723"></a>

## FStreamingManagerCollection::Tick

Source/Runtime/Engine/Public/ContentStreaming.h, строка 714 · prototype

```
void FStreamingManagerCollection::Tick(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323739)

Комментарий исходника

```
Calls UpdateResourceStreaming(), and does per-frame cleaning. Call once per frame.

@param DeltaTime				Time since last call in seconds
@param bProcessEverything	[opt] If true, process all resources with no throttling limits
```

<a id="sym-1368724"></a>

## FStreamingManagerCollection::UpdateResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 722 · prototype

```
void FStreamingManagerCollection::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323740)

Комментарий исходника

```
Updates streaming, taking into account all current view infos. Can be called multiple times per frame.

@param DeltaTime				Time since last call in seconds
@param bProcessEverything	[opt] If true, process all resources with no throttling limits
```

<a id="sym-1368725"></a>

## FStreamingManagerCollection::StreamAllResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 730 · prototype

```
int32 FStreamingManagerCollection::StreamAllResources(float TimeLimit=0.0f)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323741)

Комментарий исходника

```
Streams in/out all resources that wants to and blocks until it's done.

@param TimeLimit					Maximum number of seconds to wait for streaming I/O. If zero, uses .ini setting
@return							Number of streaming requests still in flight, if the time limit was reached before they were finished.
```

<a id="sym-1368726"></a>

## FStreamingManagerCollection::BlockTillAllRequestsFinished

Source/Runtime/Engine/Public/ContentStreaming.h, строка 739 · prototype

```
int32 FStreamingManagerCollection::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323742)

Комментарий исходника

```
Blocks till all pending requests are fulfilled.

@param TimeLimit		Optional time limit for processing, in seconds. Specifying 0 means infinite time limit.
@param bLogResults	Whether to dump the results to the log.
@return				Number of streaming requests still in flight, if the time limit was reached before they were finished.
```

<a id="sym-1368727"></a>

## FStreamingManagerCollection::GetNumWantingResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 742 · prototype

```
int32 FStreamingManagerCollection::GetNumWantingResources() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323743)

Комментарий исходника

```
Returns the number of resources that currently wants to be streamed in.
```

<a id="sym-1368728"></a>

## FStreamingManagerCollection::GetNumWantingResourcesID

Source/Runtime/Engine/Public/ContentStreaming.h, строка 750 · prototype

```
int32 FStreamingManagerCollection::GetNumWantingResourcesID() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323744)

Комментарий исходника

```
Returns the current ID for GetNumWantingResources().
The ID is bumped every time NumWantingResources is updated by the streaming system (every few frames).
Can be used to verify that any changes have been fully examined, by comparing current ID with
what it was when the changes were made.
```

<a id="sym-1368729"></a>

## FStreamingManagerCollection::CancelForcedResources

Source/Runtime/Engine/Public/ContentStreaming.h, строка 755 · prototype

```
void FStreamingManagerCollection::CancelForcedResources()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323745)

Комментарий исходника

```
Cancels the timed Forced resources (i.e used the Kismet action "Stream In Textures").
```

<a id="sym-1368730"></a>

## FStreamingManagerCollection::NotifyLevelChange

Source/Runtime/Engine/Public/ContentStreaming.h, строка 760 · prototype

```
void FStreamingManagerCollection::NotifyLevelChange()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323746)

Комментарий исходника

```
Notifies manager of "level" change.
```

<a id="sym-1368731"></a>

## FStreamingManagerCollection::IsStreamingEnabled

Source/Runtime/Engine/Public/ContentStreaming.h, строка 765 · prototype

```
bool FStreamingManagerCollection::IsStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323747)

Комментарий исходника

```
Checks whether any kind of streaming is active
```

<a id="sym-1368732"></a>

## FStreamingManagerCollection::IsTextureStreamingEnabled

Source/Runtime/Engine/Public/ContentStreaming.h, строка 770 · prototype

```
bool FStreamingManagerCollection::IsTextureStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323748)

Комментарий исходника

```
Checks whether texture streaming is enabled.
```

<a id="sym-1368733"></a>

## FStreamingManagerCollection::IsRenderAssetStreamingEnabled

Source/Runtime/Engine/Public/ContentStreaming.h, строка 775 · prototype

```
bool FStreamingManagerCollection::IsRenderAssetStreamingEnabled(EStreamableRenderAssetType FilteredAssetType) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323749)

Комментарий исходника

```
Checks whether texture/mesh streaming is enabled
```

<a id="sym-1368734"></a>

## FStreamingManagerCollection::GetTextureStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 780 · prototype

```
IRenderAssetStreamingManager & FStreamingManagerCollection::GetTextureStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323750)

Комментарий исходника

```
Gets a reference to the Texture Streaming Manager interface
```

<a id="sym-1368735"></a>

## FStreamingManagerCollection::GetRenderAssetStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 785 · prototype

```
IRenderAssetStreamingManager & FStreamingManagerCollection::GetRenderAssetStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323751)

Комментарий исходника

```
Get the streaming manager for textures and meshes
```

<a id="sym-1368736"></a>

## FStreamingManagerCollection::GetAudioStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 790 · prototype

```
IAudioStreamingManager & FStreamingManagerCollection::GetAudioStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323752)

Комментарий исходника

```
Gets a reference to the Audio Streaming Manager interface
```

<a id="sym-1368737"></a>

## FStreamingManagerCollection::GetAnimationStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 795 · prototype

```
IAnimationStreamingManager & FStreamingManagerCollection::GetAnimationStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323753)

Комментарий исходника

```
Gets a reference to the Animation Streaming Manager interface
```

<a id="sym-1368738"></a>

## FStreamingManagerCollection::GetVirtualTextureStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 800 · prototype

```
struct:FVirtualTextureChunkStreamingManager & FStreamingManagerCollection::GetVirtualTextureStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323754)

Комментарий исходника

```
Gets a reference to the Virtual Texture Streaming Manager
```

<a id="sym-1368739"></a>

## FStreamingManagerCollection::GetNaniteCoarseMeshStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 806 · prototype

```
Nanite::FCoarseMeshStreamingManager * FStreamingManagerCollection::GetNaniteCoarseMeshStreamingManager() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323755)

Комментарий исходника

```
Gets a reference to the Nanite Coarse Mesh Streaming Manager
```

<a id="sym-1368740"></a>

## FStreamingManagerCollection::AddStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 813 · prototype

```
void FStreamingManagerCollection::AddStreamingManager(IStreamingManager * StreamingManager)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323757)

Комментарий исходника

```
Adds a streaming manager to the array of managers to route function calls to.

@param StreamingManager	Streaming manager to add
```

<a id="sym-1368741"></a>

## FStreamingManagerCollection::RemoveStreamingManager

Source/Runtime/Engine/Public/ContentStreaming.h, строка 820 · prototype

```
void FStreamingManagerCollection::RemoveStreamingManager(IStreamingManager * StreamingManager)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323758)

Комментарий исходника

```
Removes a streaming manager from the array of managers to route function calls to.

@param StreamingManager	Streaming manager to remove
```

<a id="sym-1368742"></a>

## FStreamingManagerCollection::SetNumIterationsForNextFrame

Source/Runtime/Engine/Public/ContentStreaming.h, строка 828 · prototype

```
void FStreamingManagerCollection::SetNumIterationsForNextFrame(int32 NumIterations)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323738)

Комментарий исходника

```
Sets the number of iterations to use for the next time UpdateResourceStreaming is being called. This 
is being reset to 1 afterwards.

@param NumIterations	Number of iterations to perform the next time UpdateResourceStreaming is being called.
```

<a id="sym-1368743"></a>

## FStreamingManagerCollection::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Public/ContentStreaming.h, строка 831 · prototype

```
void FStreamingManagerCollection::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323756)

Комментарий исходника

```
Don't stream world resources for the next NumFrames.
```

<a id="sym-1368744"></a>

## FStreamingManagerCollection::DisableResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 836 · prototype

```
void FStreamingManagerCollection::DisableResourceStreaming()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323759)

Комментарий исходника

```
Disables resource streaming. Enable with EnableResourceStreaming. Disable/enable can be called multiple times nested
```

<a id="sym-1368745"></a>

## FStreamingManagerCollection::EnableResourceStreaming

Source/Runtime/Engine/Public/ContentStreaming.h, строка 842 · prototype

```
void FStreamingManagerCollection::EnableResourceStreaming()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323760)

Комментарий исходника

```
Enables resource streaming, previously disabled with enableResourceStreaming. Disable/enable can be called multiple times nested
(this will only actually enable when all disables are matched with enables)
```

<a id="sym-1368746"></a>

## FStreamingManagerCollection::Exec

Source/Runtime/Engine/Public/ContentStreaming.h, строка 852 · prototype

```
bool FStreamingManagerCollection::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323761)

Комментарий исходника

```
Allows the streaming manager to process exec commands.

@param InWorld World context
@param Cmd	Exec command
@param Ar	Output device for feedback
@return		true if the command was handled
```

<a id="sym-1368747"></a>

## FStreamingManagerCollection::AddLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 855 · prototype

```
void FStreamingManagerCollection::AddLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323762)

Комментарий исходника

```
Adds a ULevel to the streaming manager.
```

<a id="sym-1368748"></a>

## FStreamingManagerCollection::RemoveLevel

Source/Runtime/Engine/Public/ContentStreaming.h, строка 858 · prototype

```
void FStreamingManagerCollection::RemoveLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323763)

Комментарий исходника

```
Removes a ULevel from the streaming manager.
```

<a id="sym-1368749"></a>

## FStreamingManagerCollection::NotifyLevelOffset

Source/Runtime/Engine/Public/ContentStreaming.h, строка 861 · prototype

```
void FStreamingManagerCollection::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323764)

Комментарий исходника

```
Notifies manager that level primitives were shifted.
```

<a id="sym-1368750"></a>

## FStreamingManagerCollection::NotifyActorDestroyed

Source/Runtime/Engine/Public/ContentStreaming.h, строка 864 · prototype

```
void FStreamingManagerCollection::NotifyActorDestroyed(AActor * Actor)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323765)

Комментарий исходника

```
Called when a spawned actor is destroyed.
```

<a id="sym-1368751"></a>

## FStreamingManagerCollection::NotifyPrimitiveDetached

Source/Runtime/Engine/Public/ContentStreaming.h, строка 867 · prototype

```
void FStreamingManagerCollection::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323766)

Комментарий исходника

```
Called when a primitive is detached from an actor or another component.
```

<a id="sym-1368752"></a>

## FStreamingManagerCollection::NotifyPrimitiveUpdated

Source/Runtime/Engine/Public/ContentStreaming.h, строка 870 · prototype

```
void FStreamingManagerCollection::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323767)

Комментарий исходника

```
Called when a primitive streaming data needs to be updated.
```

<a id="sym-1368753"></a>

## FStreamingManagerCollection::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Public/ContentStreaming.h, строка 873 · prototype

```
void FStreamingManagerCollection::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323768)

Комментарий исходника

```
Called when a primitive streaming data needs to be updated in the last stage of the frame.
```

<a id="sym-1368754"></a>

## FStreamingManagerCollection::PropagateLightingScenarioChange

Source/Runtime/Engine/Public/ContentStreaming.h, строка 880 · prototype

```
void FStreamingManagerCollection::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323769)

Комментарий исходника

```
Propagates a change to the active lighting scenario.
```

<a id="sym-1368755"></a>

## FStreamingManagerCollection::OnAudioStreamingParamsChanged

Source/Runtime/Engine/Public/ContentStreaming.h, строка 883 · prototype

```
void FStreamingManagerCollection::OnAudioStreamingParamsChanged()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323770)

<a id="sym-1368756"></a>

## FStreamingManagerCollection::AddOrRemoveTextureStreamingManagerIfNeeded

Source/Runtime/Engine/Public/ContentStreaming.h, строка 888 · prototype

```
void FStreamingManagerCollection::AddOrRemoveTextureStreamingManagerIfNeeded(bool bIsInit=false)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323771)

<a id="sym-1368757"></a>

## FOutcode::FOutcode

Source/Runtime/Engine/Public/ConvexVolume.h, строка 24 · function

```
FOutcode::FOutcode()
```

AST · строки 24–26

```
24 Инициализирует — : bInside(false), bOutside(false)
26 Пустое тело функции.
```

<a id="sym-1368758"></a>

## FOutcode::FOutcode

Source/Runtime/Engine/Public/ConvexVolume.h, строка 27 · function

```
FOutcode::FOutcode(bool bInInside,bool bInOutside)
```

AST · строки 27–29

```
27 Инициализирует — : bInside(bInInside), bOutside(bInOutside)
29 Пустое тело функции.
```

<a id="sym-1368759"></a>

## FOutcode::SetInside

Source/Runtime/Engine/Public/ConvexVolume.h, строка 33 · function

```
void FOutcode::SetInside(bool bNewInside)
```

Выполняет присваивание bInside из bNewInside. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bInside значение bNewInside
```

<a id="sym-1368760"></a>

## FOutcode::SetOutside

Source/Runtime/Engine/Public/ConvexVolume.h, строка 34 · function

```
void FOutcode::SetOutside(bool bNewOutside)
```

Выполняет присваивание bOutside из bNewOutside. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bOutside значение bNewOutside
```

<a id="sym-1368761"></a>

## FOutcode::GetInside

Source/Runtime/Engine/Public/ConvexVolume.h, строка 35 · function

```
bool FOutcode::GetInside() const
```

AST · строки 35–35

```
35 Возвращает bInside
```

<a id="sym-1368762"></a>

## FOutcode::GetOutside

Source/Runtime/Engine/Public/ConvexVolume.h, строка 36 · function

```
bool FOutcode::GetOutside() const
```

AST · строки 36–36

```
36 Возвращает bOutside
```

<a id="sym-1368763"></a>

## FConvexVolume::FConvexVolume

Source/Runtime/Engine/Public/ConvexVolume.h, строка 54 · function

```
FConvexVolume::FConvexVolume()
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1368764"></a>

## FConvexVolume::FConvexVolume

Source/Runtime/Engine/Public/ConvexVolume.h, строка 64 · function

```
FConvexVolume::FConvexVolume(const TArray<FPlane,TInlineAllocator<6>> & InPlanes)
```

AST · строки 64–68

```
64 Инициализирует — : Planes( InPlanes )
67 Вызывает Init()
```

<a id="sym-1368765"></a>

## FConvexVolume::Init

Source/Runtime/Engine/Public/ConvexVolume.h, строка 73 · prototype

```
void FConvexVolume::Init(void)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323861)

Комментарий исходника

```
Builds the permuted planes for SSE/Altivec fast clipping
```

<a id="sym-1368766"></a>

## FConvexVolume::ClipPolygon

Source/Runtime/Engine/Public/ConvexVolume.h, строка 83 · prototype

```
bool FConvexVolume::ClipPolygon(class FPoly & Polygon) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323862)

Комментарий исходника

```
Clips a polygon to the volume.

@param	Polygon - The polygon to be clipped.  If the true is returned, contains the
		clipped polygon.

@return	Returns false if the polygon is entirely outside the volume and true otherwise.
```

<a id="sym-1368767"></a>

## FConvexVolume::GetBoxIntersectionOutcode

Source/Runtime/Engine/Public/ConvexVolume.h, строка 87 · prototype

```
FOutcode FConvexVolume::GetBoxIntersectionOutcode(const FVector & Origin,const FVector & Extent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323863)

<a id="sym-1368768"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Public/ConvexVolume.h, строка 96 · prototype

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Extent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323865)

Комментарий исходника

```
Intersection test with a translated axis-aligned box.
@param Origin of the box.
@param Translation -to apply to the box.
@param Extent of the box along each axis.
@returns true if this convex volume intersects the given translated box.
```

<a id="sym-1368769"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Public/ConvexVolume.h, строка 106 · prototype

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Extent,bool & bOutFullyContained) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323867)

Комментарий исходника

```
Intersection test with a translated axis-aligned box.
@param Origin of the box.
@param Translation -to apply to the box.
@param Extent of the box along each axis.
param bOutFullyContained to know if the box was fully contained 
@returns true if this convex volume intersects the given translated box.
```

<a id="sym-1368770"></a>

## FConvexVolume::IntersectSphere

Source/Runtime/Engine/Public/ConvexVolume.h, строка 114 · prototype

```
bool FConvexVolume::IntersectSphere(const FVector & Origin,const float & Radius) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323868)

Комментарий исходника

```
Intersection test with a sphere
@param Origin of the sphere.
@param Radius of the sphere.
@returns true if this convex volume intersects the given sphere (the result is conservative at the corners)
```

<a id="sym-1368771"></a>

## FConvexVolume::IntersectSphere

Source/Runtime/Engine/Public/ConvexVolume.h, строка 123 · prototype

```
bool FConvexVolume::IntersectSphere(const FVector & Origin,const float & Radius,bool & bOutFullyContained) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323869)

Комментарий исходника

```
Intersection test with a sphere
@param Origin of the sphere.
@param Radius of the sphere.
param bOutFullyContained to know if the sphere was fully contained 
@returns true if this convex volume intersects the given sphere (the result is conservative at the corners)
```

<a id="sym-1368772"></a>

## FConvexVolume::IntersectTriangle

Source/Runtime/Engine/Public/ConvexVolume.h, строка 130 · prototype

```
bool FConvexVolume::IntersectTriangle(const FVector & PointA,const FVector & PointB,const FVector & PointC,bool & bOutFullyContained) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323870)

Комментарий исходника

```
Intersection test with a triangle
param bOutFullyContained to know if the triangle was fully contained 
@returns true if this convex volume intersects the given triangle.
```

<a id="sym-1368773"></a>

## FConvexVolume::IntersectLineSegment

Source/Runtime/Engine/Public/ConvexVolume.h, строка 139 · prototype

```
bool FConvexVolume::IntersectLineSegment(const FVector & Start,const FVector & End) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323871)

Комментарий исходника

```
Intersection test with line segment
@param Start of the segment.
@param End of the segment.
param bOutFullyContained to know if the sphere was fully contained 
@returns true if this convex volume intersects the given line segment
```

<a id="sym-1368774"></a>

## FConvexVolume::DistanceTo

Source/Runtime/Engine/Public/ConvexVolume.h, строка 147 · prototype

```
float FConvexVolume::DistanceTo(const FVector & Point) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323872)

Комментарий исходника

```
Calculates the maximum perpendicular distance of a point to the plains of the convex volume.
The distance can be used to see if the sphere is touching the volume
@param 	Point to calculate the distance to.
@return 	Returns the maximum perpendicular distance to then plains (the distance is conservative at the corners)
```

<a id="sym-1368775"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Public/ConvexVolume.h, строка 156 · prototype

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Translation,const FVector & Extent) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323866)

Комментарий исходника

```
Intersection test with a translated axis-aligned box.
@param Origin - Origin of the box.
@param Translation - Translation to apply to the box.
@param Extent - Extent of the box along each axis.
@returns true if this convex volume intersects the given translated box.
```

<a id="sym-1368776"></a>

## FConvexVolume::IntersectPoint

Source/Runtime/Engine/Public/ConvexVolume.h, строка 163 · function

```
bool FConvexVolume::IntersectPoint(const FVector & Point) const
```

Возвращает результат IntersectSphere с аргументами Point, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает IntersectSphere(Point, 0.0f)
```

<a id="sym-1368777"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Public/ConvexVolume.h, строка 186 · prototype

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,bool bUseNearPlane)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323874)

Комментарий исходника

```
Creates a convex volume bounding the view frustum for a view-projection matrix.

@param [out]	The FConvexVolume which contains the view frustum bounds.
@param		ViewProjectionMatrix - The view-projection matrix which defines the view frustum.
@param		bUseNearPlane - True if the convex volume should be bounded by the view frustum's near clipping plane.
```

<a id="sym-1368778"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Public/ConvexVolume.h, строка 196 · prototype

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,bool bUseNearPlane,bool bUseFarPlane)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323875)

Комментарий исходника

```
Creates a convex volume bounding the view frustum for a view-projection matrix.

@param [out]	The FConvexVolume which contains the view frustum bounds.
@param		ViewProjectionMatrix - The view-projection matrix which defines the view frustum.
@param		bUseNearPlane - True if the convex volume should be bounded by the view frustum's near clipping plane.
@param		bUseNearPlane - True if the convex volume should be bounded by the view frustum's far clipping plane.
```

<a id="sym-1368779"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Public/ConvexVolume.h, строка 207 · prototype

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,const FPlane & InFarPlane,bool bOverrideFarPlane,bool bUseNearPlane)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323876)

Комментарий исходника

```
Creates a convex volume bounding the view frustum for a view-projection matrix, with an optional far plane override.

@param [out]	The FConvexVolume which contains the view frustum bounds.
@param		ViewProjectionMatrix - The view-projection matrix which defines the view frustum.
@param		InFarPlane - Plane to use if bOverrideFarPlane is true.
@param		bOverrideFarPlane - Whether to override the far plane.
@param		bUseNearPlane - True if the convex volume should be bounded by the view frustum's near clipping plane.
```

<a id="sym-1368780"></a>

## CubemapHelpers::GenerateLongLatUnwrap

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 29 · prototype

```
bool CubemapHelpers::GenerateLongLatUnwrap(const UTextureCube * CubeTexture,TArray64<uint8> & BitsOUT,FIntPoint & SizeOUT,EPixelFormat & FormatOUT)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323886)

Комментарий исходника

```
Creates an unwrapped 2D image of the cube map ( longitude/latitude )
@param	CubeTexture	Source UTextureCube object.
@param	BitsOUT	Raw bits of the 2D image bitmap.
@param	SizeXOUT	Filled with the X dimension of the output bitmap.
@param	SizeYOUT	Filled with the Y dimension of the output bitmap.
@param	FormatOUT	Filled with the pixel format of the output bitmap.
@return	true on success.
```

<a id="sym-1368781"></a>

## CubemapHelpers::GenerateLongLatUnwrap

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 40 · prototype

```
bool CubemapHelpers::GenerateLongLatUnwrap(const UTextureRenderTargetCube * CubeTarget,TArray64<uint8> & BitsOUT,FIntPoint & SizeOUT,EPixelFormat & FormatOUT)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323887)

Комментарий исходника

```
Creates an unwrapped 2D image of the cube map ( longitude/latitude )
@param	CubeTarget	Source UTextureRenderTargetCube object.
@param	BitsOUT	Raw bits of the 2D image bitmap.
@param	SizeXOUT	Filled with the X dimension of the output bitmap.
@param	SizeYOUT	Filled with the Y dimension of the output bitmap.
@param	FormatOUT	Filled with the pixel format of the output bitmap.
@return	true on success.
```

<a id="sym-1368782"></a>

## FCubemapTexturePropertiesVS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 48 · prototype

```
FCubemapTexturePropertiesVS::DECLARE_SHADER_TYPE(FCubemapTexturePropertiesVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1368783"></a>

## FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 50 · prototype

```
FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323888)

<a id="sym-1368784"></a>

## FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 51 · prototype

```
FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323889)

<a id="sym-1368785"></a>

## FCubemapTexturePropertiesVS::ShouldCompilePermutation

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 53 · prototype

```
bool FCubemapTexturePropertiesVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323890)

<a id="sym-1368786"></a>

## FCubemapTexturePropertiesVS::SetParameters

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 55 · prototype

```
void FCubemapTexturePropertiesVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FMatrix & TransformValue)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323891)

<a id="sym-1368787"></a>

## FCubemapTexturePropertiesVS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 58 · prototype

```
FCubemapTexturePropertiesVS::LAYOUT_FIELD(FShaderParameter,Transform)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368788"></a>

## FCubemapTexturePropertiesPS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 66 · prototype

```
FCubemapTexturePropertiesPS::DECLARE_SHADER_TYPE(FCubemapTexturePropertiesPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1368789"></a>

## FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 73 · prototype

```
FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323892)

<a id="sym-1368790"></a>

## FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 74 · prototype

```
FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323893)

<a id="sym-1368791"></a>

## FCubemapTexturePropertiesPS::ShouldCompilePermutation

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 76 · prototype

```
bool FCubemapTexturePropertiesPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323894)

<a id="sym-1368792"></a>

## FCubemapTexturePropertiesPS::SetParameters

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 78 · prototype

```
void FCubemapTexturePropertiesPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * InTexture,const FMatrix & InColorWeightsValue,float InMipLevel,float InSliceIndex,bool bInIsTextureCubeArray,const FMatrix44f & InViewMatrix,bool bInShowLongLatUnwrap,float InGammaValue,bool bInUsePointSampling)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323895)

<a id="sym-1368793"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 81 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderResourceParameter,CubeTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368794"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 82 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderResourceParameter,CubeTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368795"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 83 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,PackedProperties0)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368796"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 84 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,ColorWeights)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368797"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 85 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,Gamma)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368798"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 86 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,NumSlices)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368799"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 87 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,SliceIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368800"></a>

## FCubemapTexturePropertiesPS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 88 · prototype

```
FCubemapTexturePropertiesPS::LAYOUT_FIELD(FShaderParameter,ViewMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368801"></a>

## FMipLevelBatchedElementParameters::FMipLevelBatchedElementParameters

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 95 · function

```
FMipLevelBatchedElementParameters::FMipLevelBatchedElementParameters(float InMipLevel,float InSliceIndex,bool bInIsTextureCubeArray,const FMatrix44f & InViewMatrix,bool bInShowLongLatUnwrap,bool bInHDROutput,bool bInUsePointSampling)
```

AST · строки 95–104

```
96 Инициализирует — : bHDROutput(bInHDROutput) , MipLevel(InMipLevel) , SliceIndex(InSliceIndex) , ViewMatrix(InViewMatrix) , bShowLongLatUnwrap(bInShowLongLatUnwrap) , bIsTextureCubeArray(bInIsTextureCubeArray) , bUsePointSampling(bInUsePointSampling)
103 Пустое тело функции.
```

<a id="sym-1368802"></a>

## FMipLevelBatchedElementParameters::BindShaders

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 107 · prototype

```
void FMipLevelBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323896)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-1368803"></a>

## FIESLightProfilePS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 131 · prototype

```
FIESLightProfilePS::DECLARE_SHADER_TYPE(FIESLightProfilePS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1368804"></a>

## FIESLightProfilePS::FIESLightProfilePS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 133 · prototype

```
FIESLightProfilePS::FIESLightProfilePS()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323897)

<a id="sym-1368805"></a>

## FIESLightProfilePS::FIESLightProfilePS

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 134 · prototype

```
FIESLightProfilePS::FIESLightProfilePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323898)

<a id="sym-1368806"></a>

## FIESLightProfilePS::ShouldCompilePermutation

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 136 · prototype

```
bool FIESLightProfilePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323899)

<a id="sym-1368807"></a>

## FIESLightProfilePS::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 138 · function

```
void FIESLightProfilePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 138–143

```
140 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
141 Вызывает OutEnvironment.SetDefine(TEXT("USE_IES_PROFILE"), 1)
142 Вызывает OutEnvironment.SetDefine(TEXT("USE_IES_STANDALONE_TEXTURE"), 1)
```

<a id="sym-1368808"></a>

## FIESLightProfilePS::SetParameters

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 145 · prototype

```
void FIESLightProfilePS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * Texture,float InBrightnessInLumens)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323900)

<a id="sym-1368809"></a>

## FIESLightProfilePS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 149 · prototype

```
FIESLightProfilePS::LAYOUT_FIELD(FShaderResourceParameter,IESTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The texture to sample.
```

<a id="sym-1368810"></a>

## FIESLightProfilePS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 150 · prototype

```
FIESLightProfilePS::LAYOUT_FIELD(FShaderResourceParameter,IESTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368811"></a>

## FIESLightProfilePS::LAYOUT_FIELD

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 151 · prototype

```
FIESLightProfilePS::LAYOUT_FIELD(FShaderParameter,BrightnessInLumens)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1368812"></a>

## FIESLightProfileBatchedElementParameters::FIESLightProfileBatchedElementParameters

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 157 · function

```
FIESLightProfileBatchedElementParameters::FIESLightProfileBatchedElementParameters(float InBrightnessInLumens)
```

AST · строки 157–159

```
157 Инициализирует — : BrightnessInLumens(InBrightnessInLumens)
158 Пустое тело функции.
```

<a id="sym-1368813"></a>

## FIESLightProfileBatchedElementParameters::BindShaders

Source/Runtime/Engine/Public/CubemapUnwrapUtils.h, строка 162 · prototype

```
void FIESLightProfileBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323901)

Комментарий исходника

```
Binds vertex and pixel shaders for this element
```

<a id="sym-1368814"></a>

## UE::Curves::SolveCubic

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 20 · prototype

```
int32 UE::Curves::SolveCubic(double Coeff[4],double Solution[3])
```

[Разбор связанной реализации](symbols-1324.md#sym-1323985)

Комментарий исходника

```
Solve Cubic Euqation using Cardano's forumla
Adopted from Graphic Gems 1
https://github.com/erich666/GraphicsGems/blob/master/gems/Roots3And4.c
 Solve cubic of form

@param Coeff Coefficient parameters of form  Coeff[0] + Coeff[1]*x + Coeff[2]*x^2 + Coeff[3]*x^3 + Coeff[4]*x^4 = 0
@param Solution Up to 3 real solutions. We don't include imaginary solutions, would need a complex number objecct
@return Returns the number of real solutions returned in the Solution array.
```

<a id="sym-1368815"></a>

## UE::Curves::BezierInterp

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 26 · function

```
CurveValueType UE::Curves::BezierInterp(CurveValueType P0,CurveValueType P1,CurveValueType P2,CurveValueType P3,float Alpha)
```

AST · строки 26–36

```
28 Объявляет — const CurveValueType P01 = FMath::Lerp(P0, P1, Alpha);
29 Объявляет — const CurveValueType P12 = FMath::Lerp(P1, P2, Alpha);
30 Объявляет — const CurveValueType P23 = FMath::Lerp(P2, P3, Alpha);
31 Объявляет — const CurveValueType P012 = FMath::Lerp(P01, P12, Alpha);
32 Объявляет — const CurveValueType P123 = FMath::Lerp(P12, P23, Alpha);
33 Объявляет — const CurveValueType P0123 = FMath::Lerp(P012, P123, Alpha);
35 Возвращает P0123
```

<a id="sym-1368816"></a>

## UE::Curves::BezierToPower

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 42 · prototype

```
void UE::Curves::BezierToPower(double A1,double B1,double C1,double D1,double * A2,double * B2,double * C2,double * D2)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323987)

Комментарий исходника

```
Convert the control values for a polynomial defined in the Bezier
	basis to a polynomial defined in the power basis (t^3 t^2 t 1).
```

<a id="sym-1368817"></a>

## UE::Curves::WeightedEvalForTwoKeys

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 44 · prototype

```
float UE::Curves::WeightedEvalForTwoKeys(float Key1Value,float Key1Time,float Key1LeaveTangent,float Key1LeaveTangentWeight,ERichCurveTangentWeightMode Key1TangentWeightMode,float Key2Value,float Key2Time,float Key2ArriveTangent,float Key2ArriveTangentWeight,ERichCurveTangentWeightMode Key2TangentWeightMode,float InTime)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323988)

<a id="sym-1368818"></a>

## UE::Curves::IsItNotWeighted

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 47 · prototype

```
bool UE::Curves::IsItNotWeighted(const FRichCurveKey & Key1,const FRichCurveKey & Key2)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323989)

Комментарий исходника

```
Returns whether the interpolation between Key1 and Key2 does NOT require using weighted tangent data
```

<a id="sym-1368819"></a>

## UE::Curves::IsWeighted

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 50 · prototype

```
bool UE::Curves::IsWeighted(const FRichCurveKey & Key1,const FRichCurveKey & Key2)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323990)

Комментарий исходника

```
Returns whether  the interpolation between Key1 and Key2 requires using weighted tangent data
```

<a id="sym-1368820"></a>

## UE::Curves::EvalForTwoKeys

Source/Runtime/Engine/Public/Curves/CurveEvaluation.h, строка 53 · prototype

```
float UE::Curves::EvalForTwoKeys(const FRichCurveKey & Key1,const FRichCurveKey & Key2,const float InTime)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323991)

Комментарий исходника

```
Evaluates and interpolates specific point, determined by InTime, between Key1 and Key2
```

<a id="sym-1368821"></a>

## IKeyFrameManipulator::AddKey

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 29 · function

```
FKeyHandle IKeyFrameManipulator::AddKey(TimeTypeRef InTime)
```

Возвращает результат AddKeyImpl с аргументами InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает AddKeyImpl(InTime)
```

<a id="sym-1368822"></a>

## IKeyFrameManipulator::SetKeyTime

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 40 · function

```
void IKeyFrameManipulator::SetKeyTime(FKeyHandle KeyHandle,TimeTypeRef NewTime)
```

Передаёт управление SetKeyTimeImpl с аргументами KeyHandle, NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetKeyTimeImpl(KeyHandle, NewTime)
```

<a id="sym-1368823"></a>

## IKeyFrameManipulator::RemoveKey

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 51 · function

```
void IKeyFrameManipulator::RemoveKey(FKeyHandle KeyHandle)
```

Передаёт управление RemoveKeyImpl с аргументами KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает RemoveKeyImpl(KeyHandle)
```

<a id="sym-1368824"></a>

## IKeyFrameManipulator::GetKeyTime

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 62 · function

```
TOptional<TimeType> IKeyFrameManipulator::GetKeyTime(FKeyHandle KeyHandle) const
```

Возвращает результат GetKeyTimeImpl с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetKeyTimeImpl(KeyHandle)
```

<a id="sym-1368825"></a>

## IKeyFrameManipulator::FindKey

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 73 · function

```
TOptional<FKeyHandle> IKeyFrameManipulator::FindKey(TimeTypeRef KeyTime,TimeTypeRef KeyTimeTolerance) const
```

AST · строки 73–77

```
75 Объявляет — auto Predicate = [=](TimeTypeRef InTime) { return FMath::IsNearlyEqual(KeyTime, KeyTimeTolerance); };
76 Возвращает FindKeyImpl(Predicate)
```

<a id="sym-1368826"></a>

## IKeyFrameManipulator::FindKey::__anon5b3d81b10102

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 75 · function

```
IKeyFrameManipulator::FindKey::__anon5b3d81b10102(TimeTypeRef InTime)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [=]
75 Возвращает FMath::IsNearlyEqual(KeyTime, KeyTimeTolerance)
```

<a id="sym-1368827"></a>

## IKeyFrameManipulator::AddKeyImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 87 · prototype

```
FKeyHandle IKeyFrameManipulator::AddKeyImpl(TimeTypeRef InTime)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368828"></a>

## IKeyFrameManipulator::SetKeyTimeImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 95 · prototype

```
void IKeyFrameManipulator::SetKeyTimeImpl(FKeyHandle KeyHandle,TimeTypeRef NewTime)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368829"></a>

## IKeyFrameManipulator::RemoveKeyImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 102 · prototype

```
void IKeyFrameManipulator::RemoveKeyImpl(FKeyHandle KeyHandle)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368830"></a>

## IKeyFrameManipulator::GetKeyTimeImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 110 · prototype

```
TOptional<TimeType> IKeyFrameManipulator::GetKeyTimeImpl(FKeyHandle KeyHandle) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368831"></a>

## IKeyFrameManipulator::FindKeyImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 118 · prototype

```
TOptional<FKeyHandle> IKeyFrameManipulator::FindKeyImpl(const TFunctionRef<bool (TimeTypeRef)> & InPredicate) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368832"></a>

## IKeyFrameManipulator::IterateKeysImpl

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 125 · prototype

```
TKeyTimeIterator<TimeType> IKeyFrameManipulator::IterateKeysImpl() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368833"></a>

## TKeyTimeIterator::TKeyTimeIterator

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 136 · function

```
TKeyTimeIterator::TKeyTimeIterator(const TKeyFrameManipulator<TimeType> & InManipulator)
```

AST · строки 136–139

```
137 Инициализирует — : Manipulator(InManipulator) , Index(0)
139 Пустое тело функции.
```

<a id="sym-1368834"></a>

## TKeyTimeIterator::operator ++

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 141 · function

```
TKeyTimeIterator & TKeyTimeIterator::operator ++()
```

Границы Ctags · строки 141–145

```
143 Операция — ++Index
144 Возвращает *this
```

<a id="sym-1368835"></a>

## TKeyTimeIterator::operator bool

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 148 · function

```
TKeyTimeIterator::operator bool() const
```

Границы Ctags · строки 148–151

```
150 Возвращает Index < Manipulator.KeyTimes->Num()
```

<a id="sym-1368836"></a>

## TKeyTimeIterator::operator !

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 153 · function

```
bool TKeyTimeIterator::operator !() const
```

AST · строки 153–156

```
155 Возвращает !(bool)*this
```

<a id="sym-1368837"></a>

## TKeyTimeIterator::operator ==

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 158 · function

```
bool TKeyTimeIterator::operator ==(const TKeyTimeIterator & RHS) const
```

AST · строки 158–161

```
160 Возвращает Manipulator.KeyTimes == RHS.Manipulator.KeyTimes && Index == RHS.Index
```

<a id="sym-1368838"></a>

## operator !=

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 163 · function

```
bool operator !=(const TKeyTimeIterator & LHS,const TKeyTimeIterator & RHS)
```

AST · строки 163–166

```
165 Возвращает !(LHS == RHS)
```

<a id="sym-1368839"></a>

## TKeyTimeIterator::operator *

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 168 · function

```
TimeType TKeyTimeIterator::operator *() const
```

AST · строки 168–171

```
170 Возвращает (*Manipulator.KeyTimes)[Index]
```

<a id="sym-1368840"></a>

## TKeyTimeIterator::GetKeyHandle

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 173 · function

```
FKeyHandle TKeyTimeIterator::GetKeyHandle()
```

Возвращает результат Manipulator.KeyHandleLUT->FindOrAddKeyHandle с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Manipulator.KeyHandleLUT->FindOrAddKeyHandle(Index)
```

<a id="sym-1368841"></a>

## TKeyTimeIterator::GetStartIndex

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 178 · function

```
int32 TKeyTimeIterator::GetStartIndex() const
```

AST · строки 178–181

```
180 Возвращает 0
```

<a id="sym-1368842"></a>

## TKeyTimeIterator::GetEndIndex

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 183 · function

```
int32 TKeyTimeIterator::GetEndIndex() const
```

Возвращает результат Manipulator.KeyTimes->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает Manipulator.KeyTimes->Num()
```

<a id="sym-1368843"></a>

## begin

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 188 · function

```
TKeyTimeIterator<TimeType> begin(const TKeyTimeIterator<TimeType> & Iter)
```

AST · строки 188–193

```
190 Объявляет — TKeyTimeIterator<TimeType> NewIter = Iter;
191 Записывает в NewIter.Index значение Iter.GetStartIndex()
192 Возвращает NewIter
```

<a id="sym-1368844"></a>

## end

Source/Runtime/Engine/Public/Curves/IKeyFrameManipulator.h, строка 194 · function

```
TKeyTimeIterator<TimeType> end(const TKeyTimeIterator<TimeType> & Iter)
```

Границы Ctags · строки 194–199

```
196 Объявляет — TKeyTimeIterator<TimeType> NewIter = Iter;
197 Записывает в NewIter.Index значение NewIter.GetEndIndex()
198 Возвращает NewIter
```

<a id="sym-1368845"></a>

## TKeyFrameManipulator::TKeyFrameManipulator

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 25 · function

```
TKeyFrameManipulator::TKeyFrameManipulator(TArray<TimeType> * KeyTimesParam,FKeyHandleLookupTable * ExternalKeyHandleLUT=nullptr)
```

AST · строки 25–39

```
26 Инициализирует — : KeyTimes(KeyTimesParam) , KeyHandleLUT(ExternalKeyHandleLUT)
29 Вызывает check(KeyTimes)
31 Если (!KeyHandleLUT)
33   Записывает в KeyHandleLUT значение &TemporaryKeyHandleLUT
34   Цикл — for (int32 TimeIndex = 0; TimeIndex < KeyTimes->Num(); ++TimeIndex)
36     Объявляет — FKeyHandle Handle = KeyHandleLUT->AllocateHandle(TimeIndex);
```

<a id="sym-1368846"></a>

## TKeyFrameManipulator::TKeyFrameManipulator

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 41 · function

```
TKeyFrameManipulator::TKeyFrameManipulator(const TKeyFrameManipulator & Rhs)
```

AST · строки 41–45

```
42 Инициализирует — : KeyTimes(Rhs.KeyTimes) , KeyHandleLUT(Rhs.KeyHandleLUT == &Rhs.TemporaryKeyHandleLUT ? &TemporaryKeyHandleLUT : Rhs.KeyHandleLUT) , TemporaryKeyHandleLUT(Rhs.TemporaryKeyHandleLUT)
45 Пустое тело функции.
```

<a id="sym-1368847"></a>

## TKeyFrameManipulator::operator =

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 47 · function

```
TKeyFrameManipulator & TKeyFrameManipulator::operator =(const TKeyFrameManipulator & Rhs)
```

Границы Ctags · строки 47–56

```
49 Если (&Rhs != this)
51   Записывает в KeyTimes значение Rhs.KeyTimes
52   Записывает в KeyHandleLUT значение Rhs.KeyHandleLUT == &Rhs.TemporaryKeyHandleLUT ? &TemporaryKeyHandleLUT : Rhs.KeyHandleLUT
53   Записывает в TemporaryKeyHandleLUT значение Rhs.TemporaryKeyHandleLUT
55 Возвращает *this
```

<a id="sym-1368848"></a>

## TKeyFrameManipulator::TKeyFrameManipulator

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 58 · function

```
TKeyFrameManipulator::TKeyFrameManipulator(TKeyFrameManipulator && Rhs)
```

AST · строки 58–62

```
59 Инициализирует — : KeyTimes(Rhs.KeyTimes) , KeyHandleLUT(Rhs.KeyHandleLUT == &Rhs.TemporaryKeyHandleLUT ? &TemporaryKeyHandleLUT : Rhs.KeyHandleLUT) , TemporaryKeyHandleLUT(MoveTemp(Rhs.TemporaryKeyHandleLUT))
62 Пустое тело функции.
```

<a id="sym-1368849"></a>

## TKeyFrameManipulator::operator =

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 64 · function

```
TKeyFrameManipulator & TKeyFrameManipulator::operator =(TKeyFrameManipulator && Rhs)
```

Границы Ctags · строки 64–73

```
66 Если (&Rhs != this)
68   Записывает в KeyTimes значение Rhs.KeyTimes
69   Записывает в KeyHandleLUT значение Rhs.KeyHandleLUT == &Rhs.TemporaryKeyHandleLUT ? &TemporaryKeyHandleLUT : Rhs.KeyHandleLUT
70   Записывает в TemporaryKeyHandleLUT значение MoveTemp(Rhs.TemporaryKeyHandleLUT)
72 Возвращает *this
```

<a id="sym-1368850"></a>

## TKeyFrameManipulator::~TKeyFrameManipulator

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 75 · prototype

```
TKeyFrameManipulator::~TKeyFrameManipulator()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368851"></a>

## TKeyFrameManipulator::OnKeyAdded

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 80 · function

```
void TKeyFrameManipulator::OnKeyAdded(int32 Index)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1368852"></a>

## TKeyFrameManipulator::OnKeyRelocated

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 82 · function

```
void TKeyFrameManipulator::OnKeyRelocated(int32 OldIndex,int32 NewIndex)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1368853"></a>

## TKeyFrameManipulator::OnKeyRemoved

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 84 · function

```
void TKeyFrameManipulator::OnKeyRemoved(int32 Index)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1368854"></a>

## TKeyFrameManipulator::OnReset

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 86 · function

```
void TKeyFrameManipulator::OnReset()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1368855"></a>

## TKeyFrameManipulator::AddKeyImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 90 · function

```
FKeyHandle TKeyFrameManipulator::AddKeyImpl(TimeTypeRef InTime)
```

Возвращает результат AddKey с аргументами InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает AddKey(InTime)
```

<a id="sym-1368856"></a>

## TKeyFrameManipulator::SetKeyTimeImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 91 · function

```
void TKeyFrameManipulator::SetKeyTimeImpl(FKeyHandle KeyHandle,TimeTypeRef NewTime)
```

Передаёт управление SetKeyTime с аргументами KeyHandle, NewTime. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает SetKeyTime(KeyHandle, NewTime)
```

<a id="sym-1368857"></a>

## TKeyFrameManipulator::RemoveKeyImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 92 · function

```
void TKeyFrameManipulator::RemoveKeyImpl(FKeyHandle KeyHandle)
```

Передаёт управление RemoveKey с аргументами KeyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает RemoveKey(KeyHandle)
```

<a id="sym-1368858"></a>

## TKeyFrameManipulator::GetKeyTimeImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 93 · function

```
TOptional<TimeType> TKeyFrameManipulator::GetKeyTimeImpl(FKeyHandle KeyHandle) const
```

Возвращает результат GetKeyTime с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает GetKeyTime(KeyHandle)
```

<a id="sym-1368859"></a>

## TKeyFrameManipulator::FindKeyImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 94 · function

```
TOptional<FKeyHandle> TKeyFrameManipulator::FindKeyImpl(const TFunctionRef<bool (TimeTypeRef)> & InPredicate) const
```

Возвращает результат FindKey с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FindKey(InPredicate)
```

<a id="sym-1368860"></a>

## TKeyFrameManipulator::IterateKeysImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 95 · function

```
TKeyTimeIterator<TimeType> TKeyFrameManipulator::IterateKeysImpl() const
```

Возвращает результат IterateKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает IterateKeys()
```

<a id="sym-1368861"></a>

## TKeyFrameManipulator::AddKey

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 105 · function

```
FKeyHandle TKeyFrameManipulator::AddKey(TimeTypeRef InTime)
```

AST · строки 105–113

```
107 Объявляет — int32 InsertIndex = ComputeInsertIndex(InTime);
109 Объявляет — FKeyHandle Handle = InsertKeyImpl(InTime, InsertIndex);
110 Вызывает OnKeyAdded(InsertIndex)
112 Возвращает Handle
```

<a id="sym-1368862"></a>

## TKeyFrameManipulator::SetKeyTime

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 121 · function

```
void TKeyFrameManipulator::SetKeyTime(FKeyHandle KeyHandle,TimeTypeRef NewTime)
```

AST · строки 121–138

```
123 Объявляет — const int32 ExistingIndex = KeyHandleLUT->GetIndex(KeyHandle);
124 Если (ExistingIndex == INDEX_NONE)
126   Завершает вызов без значения
129 Записывает в (*KeyTimes)[ExistingIndex] значение NewTime
131 Объявляет — int32 NewIndex = ComputeInsertIndex(NewTime, ExistingIndex);
132 Если (NewIndex != ExistingIndex)
135   Вызывает RelocateKeyImpl(ExistingIndex, NewIndex)
136   Вызывает OnKeyRelocated(ExistingIndex, NewIndex)
```

<a id="sym-1368863"></a>

## TKeyFrameManipulator::RemoveKey

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 146 · function

```
void TKeyFrameManipulator::RemoveKey(FKeyHandle KeyHandle)
```

AST · строки 146–156

```
148 Объявляет — int32 RemoveAtIndex = GetIndex(KeyHandle);
149 Если (RemoveAtIndex != INDEX_NONE)
151   Вызывает KeyTimes->RemoveAtSwap(RemoveAtIndex, EAllowShrinking::No)
152   Вызывает KeyHandleLUT->DeallocateHandle(RemoveAtIndex)
154   Вызывает OnKeyRemoved(RemoveAtIndex)
```

<a id="sym-1368864"></a>

## TKeyFrameManipulator::Reset

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 161 · function

```
void TKeyFrameManipulator::Reset()
```

AST · строки 161–166

```
163 Вызывает KeyTimes->Empty()
164 Вызывает KeyHandleLUT->Reset()
165 Вызывает OnReset()
```

<a id="sym-1368865"></a>

## TKeyFrameManipulator::GetKeyTime

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 176 · function

```
TOptional<TimeType> TKeyFrameManipulator::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 176–180

```
178 Объявляет — const int32 Index = KeyHandleLUT->GetIndex(KeyHandle);
179 Возвращает Index == INDEX_NONE ? TOptional<TimeType>() : (*KeyTimes)[Index]
```

<a id="sym-1368866"></a>

## TKeyFrameManipulator::FindKey

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 188 · function

```
TOptional<FKeyHandle> TKeyFrameManipulator::FindKey(const TFunctionRef<bool (TimeTypeRef)> & InPredicate) const
```

AST · строки 188–199

```
190 Цикл — for (int32 Index = 0; Index < KeyTimes->Num(); ++Index)
192   Если (InPredicate((*KeyTimes)[Index]))
194     Возвращает KeyHandleLUT->FindOrAddKeyHandle(Index)
198 Возвращает TOptional<FKeyHandle>()
```

<a id="sym-1368867"></a>

## TKeyFrameManipulator::IterateKeys

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 206 · function

```
TKeyTimeIterator<TimeType> TKeyFrameManipulator::IterateKeys() const
```

AST · строки 206–209

```
208 Возвращает TKeyTimeIterator<TimeType>(*this)
```

<a id="sym-1368868"></a>

## TKeyFrameManipulator::ComputeInsertIndex

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 216 · function

```
int32 TKeyFrameManipulator::ComputeInsertIndex(TimeTypeRef InTime,int32 StartAtIndex=0) const
```

AST · строки 216–220

```
218 Цикл — for(; StartAtIndex < KeyTimes->Num() && (*KeyTimes)[StartAtIndex] < InTime; ++StartAtIndex)
218   Операция — ;
219 Возвращает StartAtIndex
```

<a id="sym-1368869"></a>

## TKeyFrameManipulator::InsertKeyImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 225 · function

```
FKeyHandle TKeyFrameManipulator::InsertKeyImpl(TimeTypeRef Time,int32 InsertIndex) const
```

AST · строки 225–229

```
227 Вызывает KeyTimes->Insert(Time, InsertIndex)
228 Возвращает KeyHandleLUT->AllocateHandle(InsertIndex)
```

<a id="sym-1368870"></a>

## TKeyFrameManipulator::GetKeyTimeChecked

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 234 · function

```
TimeType TKeyFrameManipulator::GetKeyTimeChecked(int32 KeyIndex) const
```

AST · строки 234–237

```
236 Возвращает (*KeyTimes)[KeyIndex]
```

<a id="sym-1368871"></a>

## TKeyFrameManipulator::GetIndex

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 242 · function

```
int32 TKeyFrameManipulator::GetIndex(FKeyHandle KeyHandle) const
```

Возвращает результат KeyHandleLUT->GetIndex с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает KeyHandleLUT->GetIndex(KeyHandle)
```

<a id="sym-1368872"></a>

## TKeyFrameManipulator::GetKeyHandleFromIndex

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 250 · function

```
FKeyHandle TKeyFrameManipulator::GetKeyHandleFromIndex(int32 Index) const
```

AST · строки 250–253

```
252 Возвращает KeyTimes->IsValidIndex(Index) ? KeyHandleLUT->FindOrAddKeyHandle(Index) : FKeyHandle::Invalid()
```

<a id="sym-1368873"></a>

## TKeyFrameManipulator::RelocateKeyImpl

Source/Runtime/Engine/Public/Curves/KeyFrameManipulator.h, строка 258 · function

```
void TKeyFrameManipulator::RelocateKeyImpl(int32 OldIndex,int32 NewIndex)
```

AST · строки 258–273

```
260 Если (OldIndex == NewIndex || OldIndex < 0 || NewIndex < 0)
262   Завершает вызов без значения
265 Вызывает check(KeyTimes->IsValidIndex(OldIndex))
267 Объявляет — TimeType Time = (*KeyTimes)[OldIndex];
269 Вызывает KeyTimes->RemoveAtSwap(OldIndex, EAllowShrinking::No)
270 Вызывает KeyTimes->Insert(Time, NewIndex)
272 Вызывает KeyHandleLUT->MoveHandle(OldIndex, NewIndex)
```

<a id="sym-1368874"></a>

## UE::Anim::TTypedIndexRange::TTypedIndexRange

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 50 · prototype

```
UE::Anim::TTypedIndexRange::TTypedIndexRange()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368875"></a>

## UE::Anim::TTypedIndexRange::TTypedIndexRange

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 54 · function

```
UE::Anim::TTypedIndexRange::TTypedIndexRange(T && Other)
```

AST · строки 54–58

```
55 Инициализирует — : BaseType(Forward<T>(Other))
57 Операция — static_assert(Private::TIsCompatibleRangeIndexType<IndexType, T>::Value, "TTypedIndexRange can't construct from a different index type");
```

<a id="sym-1368876"></a>

## UE::Anim::TTypedIndexRange::TTypedIndexRange

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 60 · function

```
UE::Anim::TTypedIndexRange::TTypedIndexRange(std::initializer_list<ElementType> List)
```

AST · строки 60–63

```
61 Инициализирует — : BaseType(List)
62 Пустое тело функции.
```

<a id="sym-1368877"></a>

## UE::Anim::TTypedIndexRange::operator =

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 67 · function

```
TTypedIndexRange & UE::Anim::TTypedIndexRange::operator =(T && Other)
```

Границы Ctags · строки 67–72

```
69 Операция — static_assert(Private::TIsCompatibleRangeIndexType<IndexType, T>::Value, "TTypedIndexRange can't assign from a different index type");
70 Вызывает BaseType::operator=(Forward<T>(Other))
71 Возвращает *this
```

<a id="sym-1368878"></a>

## UE::Anim::TTypedIndexRange::operator =

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 74 · function

```
TTypedIndexRange & UE::Anim::TTypedIndexRange::operator =(std::initializer_list<ElementType> List)
```

Границы Ctags · строки 74–78

```
76 Вызывает BaseType::operator=(List)
77 Возвращает *this
```

<a id="sym-1368879"></a>

## UE::Anim::TTypedIndexRange::operator []

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 80 · function

```
ElementType & UE::Anim::TTypedIndexRange::operator [](SizeType Index)
```

Границы Ctags · строки 80–83

```
82 Возвращает BaseType::operator[](Index)
```

<a id="sym-1368880"></a>

## UE::Anim::TTypedIndexRange::operator []

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 84 · function

```
const ElementType & UE::Anim::TTypedIndexRange::operator [](SizeType Index) const
```

Границы Ctags · строки 84–87

```
86 Возвращает BaseType::operator[](Index)
```

<a id="sym-1368881"></a>

## UE::Anim::TTypedIndexRange::operator []

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 88 · function

```
ElementType & UE::Anim::TTypedIndexRange::operator [](const IndexType & Index)
```

Границы Ctags · строки 88–91

```
90 Возвращает BaseType::operator[]((SizeType)Index)
```

<a id="sym-1368882"></a>

## UE::Anim::TTypedIndexRange::operator []

Source/Runtime/Engine/Public/CustomBoneIndexArray.h, строка 92 · function

```
const ElementType & UE::Anim::TTypedIndexRange::operator [](const IndexType & Index) const
```

Границы Ctags · строки 92–95

```
94 Возвращает BaseType::operator[]((SizeType)Index)
```

<a id="sym-1368883"></a>

## FCustomPhysXSyncActors::~FCustomPhysXSyncActors

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 16 · prototype

```
FCustomPhysXSyncActors::~FCustomPhysXSyncActors()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368884"></a>

## FCustomPhysXSyncActors::BuildSyncData_AssumesLocked

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 26 · prototype

```
void FCustomPhysXSyncActors::BuildSyncData_AssumesLocked(const TArray<physx::PxRigidActor * > & RigidActors)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368885"></a>

## FCustomPhysXSyncActors::FinalizeSync

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 30 · prototype

```
void FCustomPhysXSyncActors::FinalizeSync()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368886"></a>

## FCustomPhysXPayload::FCustomPhysXPayload

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 42 · function

```
FCustomPhysXPayload::FCustomPhysXPayload(FCustomPhysXSyncActors * InCustomSyncActors)
```

AST · строки 42–44

```
42 Инициализирует — : CustomSyncActors(InCustomSyncActors)
43 Пустое тело функции.
```

<a id="sym-1368887"></a>

## FCustomPhysXPayload::~FCustomPhysXPayload

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 46 · prototype

```
FCustomPhysXPayload::~FCustomPhysXPayload()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368888"></a>

## FCustomPhysXPayload::GetOwningComponent

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 48 · prototype

```
TWeakObjectPtr<UPrimitiveComponent> FCustomPhysXPayload::GetOwningComponent() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368889"></a>

## FCustomPhysXPayload::GetItemIndex

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 49 · prototype

```
int32 FCustomPhysXPayload::GetItemIndex() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368890"></a>

## FCustomPhysXPayload::GetBoneName

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 50 · prototype

```
FName FCustomPhysXPayload::GetBoneName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368891"></a>

## FCustomPhysXPayload::GetBodyInstance

Source/Runtime/Engine/Public/CustomPhysXPayload.h, строка 51 · prototype

```
FBodyInstance * FCustomPhysXPayload::GetBodyInstance() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368892"></a>

## IDVRStreamingSystem::~IDVRStreamingSystem

Source/Runtime/Engine/Public/DVRStreaming.h, строка 29 · prototype

```
IDVRStreamingSystem::~IDVRStreamingSystem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368893"></a>

## IDVRStreamingSystem::GetStreamingStatus

Source/Runtime/Engine/Public/DVRStreaming.h, строка 32 · prototype

```
void IDVRStreamingSystem::GetStreamingStatus(FDVRStreamingStatus & StreamingStatus)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368894"></a>

## IDVRStreamingSystem::EnableStreaming

Source/Runtime/Engine/Public/DVRStreaming.h, строка 38 · prototype

```
void IDVRStreamingSystem::EnableStreaming(bool Enable)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1368895"></a>

## FGenericDVRStreamingSystem::FGenericDVRStreamingSystem

Source/Runtime/Engine/Public/DVRStreaming.h, строка 50 · function

```
FGenericDVRStreamingSystem::FGenericDVRStreamingSystem()
```

AST · строки 50–52

```
50 Инициализирует — : bIsStreamingEnabled(false)
51 Пустое тело функции.
```

<a id="sym-1368896"></a>

## FGenericDVRStreamingSystem::GetStreamingStatus

Source/Runtime/Engine/Public/DVRStreaming.h, строка 54 · function

```
void FGenericDVRStreamingSystem::GetStreamingStatus(FDVRStreamingStatus & StreamingStatus)
```

AST · строки 54–63

```
56 Записывает в StreamingStatus.bIsStreaming значение false
57 Записывает в StreamingStatus.bIsStreamingEnabled значение bIsStreamingEnabled
59 Записывает в StreamingStatus.ViewerCount значение 0
60 Записывает в StreamingStatus.ProgramName значение TEXT("")
61 Записывает в StreamingStatus.HLSUrl значение TEXT("")
62 Записывает в StreamingStatus.ProviderUrl значение TEXT("")
```

<a id="sym-1368897"></a>

## FGenericDVRStreamingSystem::EnableStreaming

Source/Runtime/Engine/Public/DVRStreaming.h, строка 65 · function

```
void FGenericDVRStreamingSystem::EnableStreaming(bool Enable)
```

Выполняет присваивание bIsStreamingEnabled из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в bIsStreamingEnabled значение Enable
```

<a id="sym-1368898"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/DataTableUtils.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataTable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1368899"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/DataTableUtils.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(EDataTableExportFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1368900"></a>

## DataTableUtils::AssignStringToPropertyDirect

Source/Runtime/Engine/Public/DataTableUtils.h, строка 33 · prototype

```
FString DataTableUtils::AssignStringToPropertyDirect(const FString & InString,const FProperty * InProp,uint8 * InData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324815)

Комментарий исходника

```
Util to assign a value (given as a string) to a struct property.
This always assigns the string to the given property without adjusting the address.
```

<a id="sym-1368901"></a>

## DataTableUtils::AssignStringToProperty

Source/Runtime/Engine/Public/DataTableUtils.h, строка 39 · prototype

```
FString DataTableUtils::AssignStringToProperty(const FString & InString,const FProperty * InProp,uint8 * InData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324816)

Комментарий исходника

```
Util to assign a value (given as a string) to a struct property.
When the property is a static sized array, this will split the string and assign the split parts to each element in the array.
```

<a id="sym-1368902"></a>

## DataTableUtils::GetPropertyValueAsStringDirect

Source/Runtime/Engine/Public/DataTableUtils.h, строка 45 · prototype

```
FString DataTableUtils::GetPropertyValueAsStringDirect(const FProperty * InProp,const uint8 * InData,const EDataTableExportFlags InDTExportFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324817)

Комментарий исходника

```
Util to get a property as a string.
This always gets a string for the given property without adjusting the address.
```

<a id="sym-1368903"></a>

## DataTableUtils::GetPropertyValueAsString

Source/Runtime/Engine/Public/DataTableUtils.h, строка 51 · prototype

```
FString DataTableUtils::GetPropertyValueAsString(const FProperty * InProp,const uint8 * InData,const EDataTableExportFlags InDTExportFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324818)

Комментарий исходника

```
Util to get a property as a string.
When the property is a static sized array, this will return a string containing each element in the array.
```

<a id="sym-1368904"></a>

## DataTableUtils::GetPropertyValueAsTextDirect

Source/Runtime/Engine/Public/DataTableUtils.h, строка 57 · prototype

```
FText DataTableUtils::GetPropertyValueAsTextDirect(const FProperty * InProp,const uint8 * InData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324819)

Комментарий исходника

```
Util to get a property as text (this will use the display name of the value where available - use GetPropertyValueAsString if you need an internal identifier).
This always gets a string for the given property without adjusting the address.
```

<a id="sym-1368905"></a>

## DataTableUtils::GetPropertyValueAsText

Source/Runtime/Engine/Public/DataTableUtils.h, строка 63 · prototype

```
FText DataTableUtils::GetPropertyValueAsText(const FProperty * InProp,const uint8 * InData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324820)

Комментарий исходника

```
Util to get a property as text (this will use the display name of the value where available - use GetPropertyValueAsString if you need an internal identifier).
When the property is a static sized array, this will return a string containing each element in the array.
```

<a id="sym-1368906"></a>

## DataTableUtils::GetStructPropertyNames

Source/Runtime/Engine/Public/DataTableUtils.h, строка 68 · prototype

```
TArray<FName> DataTableUtils::GetStructPropertyNames(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324821)

Комментарий исходника

```
Util to get all property names from a struct.
```

<a id="sym-1368907"></a>

## DataTableUtils::MakeValidName

Source/Runtime/Engine/Public/DataTableUtils.h, строка 73 · prototype

```
FName DataTableUtils::MakeValidName(const FString & InString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324822)

Комментарий исходника

```
Util that removes invalid chars and then make an FName.
```

<a id="sym-1368908"></a>

## DataTableUtils::IsSupportedTableProperty

Source/Runtime/Engine/Public/DataTableUtils.h, строка 78 · prototype

```
bool DataTableUtils::IsSupportedTableProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324823)

Комментарий исходника

```
Util to see if this property is supported in a row struct.
```

<a id="sym-1368909"></a>

## DataTableUtils::GetPropertyExportName

Source/Runtime/Engine/Public/DataTableUtils.h, строка 83 · prototype

```
FString DataTableUtils::GetPropertyExportName(const FProperty * Prop,const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324824)

Комментарий исходника

```
Util to get the friendly display unlocalized name of a given property for export to files.
```

<a id="sym-1368910"></a>

## DataTableUtils::GetPropertyImportNames

Source/Runtime/Engine/Public/DataTableUtils.h, строка 88 · prototype

```
TArray<FString> DataTableUtils::GetPropertyImportNames(const FProperty * Prop)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324825)

Комментарий исходника

```
Util to get the all variants for export names for backwards compatibility.
```

<a id="sym-1368911"></a>

## DataTableUtils::GetPropertyImportNames

Source/Runtime/Engine/Public/DataTableUtils.h, строка 89 · prototype

```
void DataTableUtils::GetPropertyImportNames(const FProperty * Prop,TArray<FString> & OutResult)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324826)

<a id="sym-1368912"></a>

## DataTableUtils::GetPropertyDisplayName

Source/Runtime/Engine/Public/DataTableUtils.h, строка 94 · prototype

```
FText DataTableUtils::GetPropertyDisplayName(const FProperty * Prop,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324827)

Комментарий исходника

```
Util to get the localized display name of a given property.
```

<a id="sym-1368913"></a>

## DataTableUtils::GetColumnDataAsString

Source/Runtime/Engine/Public/DataTableUtils.h, строка 99 · prototype

```
TArray<FString> DataTableUtils::GetColumnDataAsString(const UDataTable * InTable,const FName & PropertyName,const EDataTableExportFlags InDTExportFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324828)

Комментарий исходника

```
Output each row for a specific column/property in the table (doesn't include the title)
```

<a id="sym-1368914"></a>

## DataTableUtils::AddRowJSON

Source/Runtime/Engine/Public/DataTableUtils.h, строка 104 · prototype

```
bool DataTableUtils::AddRowJSON(UDataTable & InDataTable,const FString & InJSONData,TArray<FString> & OutProblems,bool bRemoveDuplicate=false,FName * OutRowName=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324829)

Комментарий исходника

```
Add a row from a json format to a datatable
```

<a id="sym-1368915"></a>

## FDebugCameraManager::FDebugCameraManager

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 13 · prototype

```
FDebugCameraManager::FDebugCameraManager()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324929)

<a id="sym-1368916"></a>

## FDebugCameraManager::~FDebugCameraManager

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 14 · prototype

```
FDebugCameraManager::~FDebugCameraManager()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324930)

<a id="sym-1368917"></a>

## FDebugCameraManager::Get

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 15 · prototype

```
FDebugCameraManager & FDebugCameraManager::Get()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324932)

<a id="sym-1368918"></a>

## FDebugCameraManager::EnableDebugCamera

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 20 · prototype

```
void FDebugCameraManager::EnableDebugCamera(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324934)

<a id="sym-1368919"></a>

## FDebugCameraManager::DisableDebugCamera

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 21 · prototype

```
void FDebugCameraManager::DisableDebugCamera(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324935)

<a id="sym-1368920"></a>

## FDebugCameraManager::IsDebugCameraActive

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 23 · prototype

```
bool FDebugCameraManager::IsDebugCameraActive(const class APlayerController * PlayerController) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324936)

<a id="sym-1368921"></a>

## FDebugCameraManager::GetCameraController

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 25 · prototype

```
class:ADebugCameraController * FDebugCameraManager::GetCameraController(const class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324937)

<a id="sym-1368922"></a>

## FDebugCameraManager::AddReferencedObjects

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 28 · prototype

```
void FDebugCameraManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324931)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1368923"></a>

## FDebugCameraManager::GetReferencerName

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 29 · function

```
FString FDebugCameraManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDebugCameraManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FDebugCameraManager")
```

<a id="sym-1368924"></a>

## FDebugCameraManager::GetDebugCameraControllerStatus

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 38 · prototype

```
FDebugCameraControllerStatus * FDebugCameraManager::GetDebugCameraControllerStatus(const class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324938)

<a id="sym-1368925"></a>

## FDebugCameraManager::GetDebugCameraControllerStatus

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 39 · prototype

```
const FDebugCameraControllerStatus * FDebugCameraManager::GetDebugCameraControllerStatus(const class APlayerController * PlayerController) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1368926"></a>

## FDebugCameraManager::HandleGameInstanceWorldChanged

Source/Runtime/Engine/Public/DebugCameraManager.h, строка 44 · prototype

```
void FDebugCameraManager::HandleGameInstanceWorldChanged(class UGameInstance * GameInstance,class UWorld * OldWorld,class UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324933)

<a id="sym-1368927"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 29 · prototype

```
DECLARE_DELEGATE_TwoParams(FDebugDrawDelegate,UCanvas *,APlayerController *)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FDebugDrawDelegate,UCanvas *,APlayerController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1368928"></a>

## UE::DebugDrawHelper::GetScaleAdjustedScreenLocation

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 34 · prototype

```
FVector3f UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(TNotNull<const UCanvas * > Canvas,FVector WorldLocation)
```

Комментарий исходника

```
Projects provided 3D world-space location into 2D screen coordinates considering DPI scale and aspect ratio requirement (black bars)
```

<a id="sym-1368929"></a>

## UE::DebugDrawHelper::GetScaleAdjustedScreenLocation

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 37 · prototype

```
FVector3f UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(TNotNull<const FSceneView * >,const FCanvas & Canvas,FVector WorldLocation)
```

Комментарий исходника

```
Projects provided 3D world-space location into 2D screen coordinates considering DPI scale and aspect ratio requirement (black bars)
```

<a id="sym-1368930"></a>

## FDebugRenderSceneProxy::~FDebugRenderSceneProxy

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 43 · prototype

```
FDebugRenderSceneProxy::~FDebugRenderSceneProxy()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324957)

<a id="sym-1368931"></a>

## FDebugRenderSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 45 · prototype

```
SIZE_T FDebugRenderSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324967)

<a id="sym-1368932"></a>

## FDebugRenderSceneProxy::FDebugRenderSceneProxy

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 54 · prototype

```
FDebugRenderSceneProxy::FDebugRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324955)

<a id="sym-1368933"></a>

## FDebugRenderSceneProxy::FDebugRenderSceneProxy

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 55 · prototype

```
FDebugRenderSceneProxy::FDebugRenderSceneProxy(FDebugRenderSceneProxy const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1368934"></a>

## FDebugRenderSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 62 · prototype

```
void FDebugRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324968)

Комментарий исходника

```
Draw the scene proxy as a dynamic element
```

<a id="sym-1368935"></a>

## FDebugRenderSceneProxy::DrawLineArrow

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 73 · prototype

```
void FDebugRenderSceneProxy::DrawLineArrow(FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const FColor & Color,float Mag) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324971)

Комментарий исходника

```
Draws a line with an arrow at the end.

@param PDI		Draw interface to render to
@param Start		Starting point of the line.
@param End		Ending point of the line.
@param Color		Color of the line.
@param Mag		Size of the arrow.
```

<a id="sym-1368936"></a>

## FDebugRenderSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 75 · function

```
uint32 FDebugRenderSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 75–75

```
75 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1368937"></a>

## FDebugRenderSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 76 · prototype

```
uint32 FDebugRenderSceneProxy::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324964)

<a id="sym-1368938"></a>

## FDebugRenderSceneProxy::PointInView

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 78 · function

```
bool FDebugRenderSceneProxy::PointInView(const FVector & Location,const FSceneView * View)
```

AST · строки 78–81

```
80 Возвращает View ? PointInFrustum(Location, View->ViewFrustum) : false
```

<a id="sym-1368939"></a>

## FDebugRenderSceneProxy::SegmentInView

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 83 · function

```
bool FDebugRenderSceneProxy::SegmentInView(const FVector & StartPoint,const FVector & EndPoint,const FSceneView * View)
```

AST · строки 83–86

```
85 Возвращает View ? SegmentInFrustum(StartPoint, EndPoint, View->ViewFrustum) : false
```

<a id="sym-1368940"></a>

## FDebugRenderSceneProxy::BoxInView

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 88 · function

```
bool FDebugRenderSceneProxy::BoxInView(const FVector & Origin,const FVector & Extent,const FSceneView * View)
```

AST · строки 88–91

```
90 Возвращает View ? BoxInFrustum(Origin, Extent, View->ViewFrustum) : false
```

<a id="sym-1368941"></a>

## FDebugRenderSceneProxy::SphereInView

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 93 · function

```
bool FDebugRenderSceneProxy::SphereInView(const FVector & Center,double Radius,const FSceneView * View)
```

AST · строки 93–96

```
95 Возвращает View ? SphereInFrustum(Center, Radius, View->ViewFrustum) : false
```

<a id="sym-1368942"></a>

## FDebugRenderSceneProxy::PointInFrustum

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 98 · function

```
bool FDebugRenderSceneProxy::PointInFrustum(const FVector & Location,const FConvexVolume & ViewFrustum)
```

Возвращает результат ViewFrustum.IntersectPoint с аргументами Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ViewFrustum.IntersectPoint(Location)
```

<a id="sym-1368943"></a>

## FDebugRenderSceneProxy::SegmentInFrustum

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 103 · function

```
bool FDebugRenderSceneProxy::SegmentInFrustum(const FVector & StartPoint,const FVector & EndPoint,const FConvexVolume & ViewFrustum)
```

Возвращает результат ViewFrustum.IntersectLineSegment с аргументами StartPoint, EndPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ViewFrustum.IntersectLineSegment(StartPoint, EndPoint)
```

<a id="sym-1368944"></a>

## FDebugRenderSceneProxy::BoxInFrustum

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 108 · function

```
bool FDebugRenderSceneProxy::BoxInFrustum(const FBox & Box,const FConvexVolume & ViewFrustum)
```

AST · строки 108–113

```
110 Объявляет — FVector Center, Extents;
111 Вызывает Box.GetCenterAndExtents(Center, Extents)
112 Возвращает BoxInFrustum(Center, Extents, ViewFrustum)
```

<a id="sym-1368945"></a>

## FDebugRenderSceneProxy::BoxInFrustum

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 115 · function

```
bool FDebugRenderSceneProxy::BoxInFrustum(const FVector & Origin,const FVector & Extent,const FConvexVolume & ViewFrustum)
```

Возвращает результат ViewFrustum.IntersectBox с аргументами Origin, Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает ViewFrustum.IntersectBox(Origin, Extent)
```

<a id="sym-1368946"></a>

## FDebugRenderSceneProxy::SphereInFrustum

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 120 · function

```
bool FDebugRenderSceneProxy::SphereInFrustum(const FVector & Center,double Radius,const FConvexVolume & ViewFrustum)
```

AST · строки 120–123

```
122 Возвращает ViewFrustum.IntersectSphere(Center, static_cast<float>(Radius))
```

<a id="sym-1368947"></a>

## FDebugRenderSceneProxy::PointInRange

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 125 · function

```
bool FDebugRenderSceneProxy::PointInRange(const FVector & Start,const FSceneView * View,double Range)
```

AST · строки 125–128

```
127 Возвращает FVector::DistSquared(Start, View->ViewMatrices.GetViewOrigin()) <= FMath::Square(Range)
```

<a id="sym-1368948"></a>

## FDebugRenderSceneProxy::AdjustViewFrustumForFarClipping

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 131 · prototype

```
FConvexVolume FDebugRenderSceneProxy::AdjustViewFrustumForFarClipping(const FSceneView * InView,double InFarClippingDistance)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324970)

Комментарий исходника

```
Create a new frustum out of the view, taking into account the far clipping distance (if InFarClippingDistance > 0.0)
```

<a id="sym-1368949"></a>

## FDebugRenderSceneProxy::FMaterialCache::FMaterialCache

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 135 · prototype

```
FDebugRenderSceneProxy::FMaterialCache::FMaterialCache(FMeshElementCollector & InCollector,bool bUseLight=false,UMaterial * InMaterial=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324972)

<a id="sym-1368950"></a>

## FDebugRenderSceneProxy::FMaterialCache::operator []

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 136 · prototype

```
FMaterialRenderProxy * FDebugRenderSceneProxy::FMaterialCache::operator [](FLinearColor Color)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324973)

<a id="sym-1368951"></a>

## FDebugRenderSceneProxy::FDebugLine::FDebugLine

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 147 · function

```
FDebugRenderSceneProxy::FDebugLine::FDebugLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const float InThickness=0.f,ESceneDepthPriorityGroup InPriorityGroup=ESceneDepthPriorityGroup::SDPG_World)
```

AST · строки 147–153

```
148 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , Thickness(InThickness) , PriorityGroup(InPriorityGroup)
153 Пустое тело функции.
```

<a id="sym-1368952"></a>

## FDebugRenderSceneProxy::FDebugLine::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 161 · prototype

```
void FDebugRenderSceneProxy::FDebugLine::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324974)

<a id="sym-1368953"></a>

## FDebugRenderSceneProxy::FCircle::FCircle

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 167 · function

```
FDebugRenderSceneProxy::FCircle::FCircle(const FVector & InCenter,const FVector & InAxis,const float InRadius,const FColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 167–175

```
169 Инициализирует — : Center(InCenter) , Axis(InAxis) , Radius(InRadius) , Color(InColor) , Thickness(InThickness) , DrawTypeOverride(InDrawTypeOverride)
175 Пустое тело функции.
```

<a id="sym-1368954"></a>

## FDebugRenderSceneProxy::FCircle::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 177 · prototype

```
void FDebugRenderSceneProxy::FCircle::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324980)

<a id="sym-1368955"></a>

## FDebugRenderSceneProxy::FDebugBox::FDebugBox

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 190 · function

```
FDebugRenderSceneProxy::FDebugBox::FDebugBox(const FBox & InBox,const FColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 190–195

```
191 Инициализирует — : Box(InBox) , Color(InColor) , Thickness(InThickness) , DrawTypeOverride(InDrawTypeOverride)
195 Пустое тело функции.
```

<a id="sym-1368956"></a>

## FDebugRenderSceneProxy::FDebugBox::FDebugBox

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 197 · function

```
FDebugRenderSceneProxy::FDebugBox::FDebugBox(const FBox & InBox,const FColor & InColor,const FTransform & InTransform,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 197–204

```
199 Инициализирует — : Box(InBox) , Color(InColor) , Thickness(InThickness) , Transform(InTransform) , DrawTypeOverride(InDrawTypeOverride)
204 Пустое тело функции.
```

<a id="sym-1368957"></a>

## FDebugRenderSceneProxy::FDebugBox::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 206 · prototype

```
void FDebugRenderSceneProxy::FDebugBox::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324979)

<a id="sym-1368958"></a>

## FDebugRenderSceneProxy::FWireCylinder::FWireCylinder

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 218 · function

```
FDebugRenderSceneProxy::FWireCylinder::FWireCylinder(const FVector & InBase,const FVector & InDirection,const float InRadius,const float InHalfHeight,const FColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 218–227

```
220 Инициализирует — : Base(InBase) , Direction(InDirection) , Radius(InRadius) , HalfHeight(InHalfHeight) , Color(InColor) , Thickness(InThickness) , DrawTypeOverride(InDrawTypeOverride)
227 Пустое тело функции.
```

<a id="sym-1368959"></a>

## FDebugRenderSceneProxy::FWireCylinder::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 229 · prototype

```
void FDebugRenderSceneProxy::FWireCylinder::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324981)

<a id="sym-1368960"></a>

## FDebugRenderSceneProxy::FWireStar::FWireStar

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 243 · function

```
FDebugRenderSceneProxy::FWireStar::FWireStar(const FVector & InPosition,const FColor & InColor,const float InSize)
```

AST · строки 243–247

```
244 Инициализирует — : Position(InPosition) , Color(InColor) , Size(InSize)
247 Пустое тело функции.
```

<a id="sym-1368961"></a>

## FDebugRenderSceneProxy::FWireStar::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 249 · prototype

```
void FDebugRenderSceneProxy::FWireStar::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324975)

<a id="sym-1368962"></a>

## FDebugRenderSceneProxy::FArrowLine::FArrowLine

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 259 · function

```
FDebugRenderSceneProxy::FArrowLine::FArrowLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const float InMag=0.0f)
```

AST · строки 259–264

```
260 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , Mag(InMag > 0.0f ? InMag : 8.0f)
264 Пустое тело функции.
```

<a id="sym-1368963"></a>

## FDebugRenderSceneProxy::FArrowLine::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 266 · prototype

```
void FDebugRenderSceneProxy::FArrowLine::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324976)

<a id="sym-1368964"></a>

## FDebugRenderSceneProxy::FArrowLine::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 269 · prototype

```
void FDebugRenderSceneProxy::FArrowLine::Draw(FPrimitiveDrawInterface * PDI,const float InMag) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324977)

<a id="sym-1368965"></a>

## FDebugRenderSceneProxy::FDashedLine::FDashedLine

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 280 · function

```
FDebugRenderSceneProxy::FDashedLine::FDashedLine(const FVector & InStart,const FVector & InEnd,const FColor & InColor,const float InDashSize)
```

AST · строки 280–285

```
281 Инициализирует — : Start(InStart) , End(InEnd) , Color(InColor) , DashSize(InDashSize)
285 Пустое тело функции.
```

<a id="sym-1368966"></a>

## FDebugRenderSceneProxy::FDashedLine::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 287 · prototype

```
void FDebugRenderSceneProxy::FDashedLine::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324978)

<a id="sym-1368967"></a>

## FDebugRenderSceneProxy::FSphere::FSphere

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 298 · function

```
FDebugRenderSceneProxy::FSphere::FSphere()
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1368968"></a>

## FDebugRenderSceneProxy::FSphere::FSphere

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 299 · function

```
FDebugRenderSceneProxy::FSphere::FSphere(const float & InRadius,const FVector & InLocation,const FLinearColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid)
```

AST · строки 299–304

```
300 Инициализирует — : Radius(InRadius) , Location(InLocation) , Color(InColor.ToFColor(true)) , DrawTypeOverride(InDrawTypeOverride)
304 Пустое тело функции.
```

<a id="sym-1368969"></a>

## FDebugRenderSceneProxy::FSphere::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 306 · prototype

```
void FDebugRenderSceneProxy::FSphere::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324983)

<a id="sym-1368970"></a>

## FDebugRenderSceneProxy::FText3d::FText3d

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 317 · function

```
FDebugRenderSceneProxy::FText3d::FText3d()
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-1368971"></a>

## FDebugRenderSceneProxy::FText3d::FText3d

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 318 · function

```
FDebugRenderSceneProxy::FText3d::FText3d(const FString & InString,const FVector & InLocation,const FLinearColor & InColor)
```

AST · строки 318–322

```
319 Инициализирует — : Text(InString) , Location(InLocation) , Color(InColor.ToFColor(true))
322 Пустое тело функции.
```

<a id="sym-1368972"></a>

## FDebugRenderSceneProxy::FCone::FCone

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 331 · function

```
FDebugRenderSceneProxy::FCone::FCone()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-1368973"></a>

## FDebugRenderSceneProxy::FCone::FCone

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 332 · function

```
FDebugRenderSceneProxy::FCone::FCone(const FMatrix & InConeToWorld,const float InAngle1,const float InAngle2,const FLinearColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 332–340

```
334 Инициализирует — : ConeToWorld(InConeToWorld) , Angle1(InAngle1) , Angle2(InAngle2) , Color(InColor.ToFColor(true)) , Thickness(InThickness) , DrawTypeOverride(InDrawTypeOverride)
340 Пустое тело функции.
```

<a id="sym-1368974"></a>

## FDebugRenderSceneProxy::FCone::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 342 · prototype

```
void FDebugRenderSceneProxy::FCone::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector,TArray<FVector> * VertsCache=nullptr) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324982)

<a id="sym-1368975"></a>

## FDebugRenderSceneProxy::FMesh::FMesh

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 354 · prototype

```
FDebugRenderSceneProxy::FMesh::FMesh()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324952)

<a id="sym-1368976"></a>

## FDebugRenderSceneProxy::FMesh::~FMesh

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 355 · prototype

```
FDebugRenderSceneProxy::FMesh::~FMesh()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324953)

<a id="sym-1368977"></a>

## FDebugRenderSceneProxy::FMesh::FMesh

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 356 · prototype

```
FDebugRenderSceneProxy::FMesh::FMesh(const FMesh & Other)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324954)

<a id="sym-1368978"></a>

## FDebugRenderSceneProxy::FCapsule::FCapsule

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 366 · function

```
FDebugRenderSceneProxy::FCapsule::FCapsule()
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-1368979"></a>

## FDebugRenderSceneProxy::FCapsule::FCapsule

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 367 · function

```
FDebugRenderSceneProxy::FCapsule::FCapsule(const FVector & InBase,const float & InRadius,const FVector & x,const FVector & y,const FVector & z,const float & InHalfHeight,const FLinearColor & InColor,EDrawType InDrawTypeOverride=EDrawType::Invalid,const float InThickness=0.f)
```

AST · строки 367–378

```
369 Инициализирует — : Radius(InRadius) , Base(InBase) , Color(InColor.ToFColor(true)) , Thickness(InThickness) , HalfHeight(InHalfHeight) , X(x) , Y(y) , Z(z) , DrawTypeOverride(InDrawTypeOverride)
378 Пустое тело функции.
```

<a id="sym-1368980"></a>

## FDebugRenderSceneProxy::FCapsule::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 380 · prototype

```
void FDebugRenderSceneProxy::FCapsule::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324984)

<a id="sym-1368981"></a>

## FDebugRenderSceneProxy::FCoordinateSystem::FCoordinateSystem

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 394 · prototype

```
FDebugRenderSceneProxy::FCoordinateSystem::FCoordinateSystem()
```

Явное объявление · строки 394–394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1368982"></a>

## FDebugRenderSceneProxy::FCoordinateSystem::FCoordinateSystem

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 395 · function

```
FDebugRenderSceneProxy::FCoordinateSystem::FCoordinateSystem(const FVector & InAxisLoc,const FRotator & InAxisRot,const float InScale,const FColor & InColor,const float InThickness)
```

AST · строки 395–401

```
396 Инициализирует — : AxisLoc(InAxisLoc) , AxisRot(InAxisRot) , Scale(InScale) , Color(InColor) , Thickness(InThickness)
401 Пустое тело функции.
```

<a id="sym-1368983"></a>

## FDebugRenderSceneProxy::FCoordinateSystem::Draw

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 403 · prototype

```
void FDebugRenderSceneProxy::FCoordinateSystem::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324985)

<a id="sym-1368984"></a>

## FDebugRenderSceneProxy::GetDynamicMeshElementsForView

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 438 · prototype

```
void FDebugRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,const int32 ViewIndex,const FSceneViewFamily & ViewFamily,const uint32 VisibilityMap,FMeshElementCollector & Collector,FMaterialCache & DefaultMaterialCache,FMaterialCache & SolidMeshMaterialCache) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324969)

<a id="sym-1368985"></a>

## FDebugDrawDelegateHelper::FDebugDrawDelegateHelper

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 444 · function

```
FDebugDrawDelegateHelper::FDebugDrawDelegateHelper()
```

AST · строки 444–449

```
445 Инициализирует — : State(UndefinedState) , ViewFlagName(TEXT("Game")) , TextWithoutShadowDistance(1500) , FarClippingDistance(0.0)
449 Пустое тело функции.
```

<a id="sym-1368986"></a>

## FDebugDrawDelegateHelper::~FDebugDrawDelegateHelper

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 451 · prototype

```
FDebugDrawDelegateHelper::~FDebugDrawDelegateHelper()
```

Явное объявление · строки 451–451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1368987"></a>

## FDebugDrawDelegateHelper::InitDelegateHelper

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 457 · prototype

```
void FDebugDrawDelegateHelper::InitDelegateHelper(const FDebugRenderSceneProxy * InSceneProxy)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324959)

<a id="sym-1368988"></a>

## FDebugDrawDelegateHelper::RequestRegisterDebugDrawDelegate

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 466 · prototype

```
void FDebugDrawDelegateHelper::RequestRegisterDebugDrawDelegate(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324960)

Комментарий исходника

```
Method that should be called at render state creation (i.e. CreateRenderState_Concurrent).
It will either call `RegisterDebugDrawDelegate` when deferring context is not provided
or mark for deferred registration that should be flushed by calling `ProcessDeferredRegister`
on scene proxy creation.
@param Context valid context is provided when primitives are batched for deferred 'add'
```

<a id="sym-1368989"></a>

## FDebugDrawDelegateHelper::ProcessDeferredRegister

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 472 · prototype

```
void FDebugDrawDelegateHelper::ProcessDeferredRegister()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324961)

Комментарий исходника

```
Method that should be called when creating scene proxy (i.e. CreateSceneProxy) to process any pending registration that might have
been requested from deferred primitive batching (i.e. CreateRenderState_Concurrent(FRegisterComponentContext != nullptr)).
```

<a id="sym-1368990"></a>

## FDebugDrawDelegateHelper::UnregisterDebugDrawDelegate

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 475 · prototype

```
void FDebugDrawDelegateHelper::UnregisterDebugDrawDelegate()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324962)

Комментарий исходника

```
called to clean up debug drawing delegate in UDebugDrawService
```

<a id="sym-1368991"></a>

## FDebugDrawDelegateHelper::ReregisterDebugDrawDelegate

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 477 · prototype

```
void FDebugDrawDelegateHelper::ReregisterDebugDrawDelegate()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324963)

<a id="sym-1368992"></a>

## FDebugDrawDelegateHelper::RegisterDebugDrawDelegateInternal

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 481 · prototype

```
void FDebugDrawDelegateHelper::RegisterDebugDrawDelegateInternal()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324958)

Комментарий исходника

```
called to set up debug drawing delegate in UDebugDrawService if you want to draw labels
```

<a id="sym-1368993"></a>

## FDebugDrawDelegateHelper::HandleDrawDebugLabels

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 483 · prototype

```
void FDebugDrawDelegateHelper::HandleDrawDebugLabels(UCanvas * Canvas,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324965)

<a id="sym-1368994"></a>

## FDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 484 · prototype

```
void FDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324966)

<a id="sym-1368995"></a>

## FDebugDrawDelegateHelper::ResetTexts

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 485 · function

```
void FDebugDrawDelegateHelper::ResetTexts()
```

Передаёт управление Texts.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 485–485

```
485 Вызывает Texts.Reset()
```

<a id="sym-1368996"></a>

## FDebugDrawDelegateHelper::GetTexts

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 486 · function

```
const TextArray & FDebugDrawDelegateHelper::GetTexts() const
```

Границы Ctags · строки 486–486

```
486 Возвращает Texts
```

<a id="sym-1368997"></a>

## FDebugDrawDelegateHelper::GetTextWithoutShadowDistance

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 487 · function

```
float FDebugDrawDelegateHelper::GetTextWithoutShadowDistance() const
```

AST · строки 487–487

```
487 Возвращает TextWithoutShadowDistance
```

<a id="sym-1368998"></a>

## FDebugDrawDelegateHelper::GetFarClippingDistance

Source/Runtime/Engine/Public/DebugRenderSceneProxy.h, строка 488 · function

```
double FDebugDrawDelegateHelper::GetFarClippingDistance() const
```

AST · строки 488–488

```
488 Возвращает FarClippingDistance
```

<a id="sym-1368999"></a>

## DebugViewShaderModeToString

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 42 · prototype

```
const TCHAR * DebugViewShaderModeToString(EDebugViewShaderMode InShaderMode)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324986)

<a id="sym-1369000"></a>

## IsDebugViewShaderModeODSCOnly

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 46 · prototype

```
bool IsDebugViewShaderModeODSCOnly()
```

[Разбор связанной реализации](symbols-1370.md#sym-1369006)

Комментарий исходника

```
Returns true if debug view shaders are only ODSC compiled (in editor or cooked builds). Returns false if they are can also be compiled for editor only shader maps as well as ODSC.
```

