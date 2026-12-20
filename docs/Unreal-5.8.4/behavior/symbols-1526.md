# Записи 1525001–1526000

[По модулям](README.md) · [Предыдущий том](symbols-1525.md) · [Следующий том](symbols-1527.md)

<a id="sym-1525001"></a>

## FRenderBounds::operator +=

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 320 · function

```
FRenderBounds & FRenderBounds::operator +=(const FVector3f & Other)
```

Границы Ctags · строки 320–326

```
322 Объявляет — const VectorRegister VecOther = VectorLoadFloat3(&Other.X);
323 Вызывает VectorStoreFloat3(VectorMin(VectorLoadFloat3(&Min.X), VecOther), &Min)
324 Вызывает VectorStoreFloat3(VectorMax(VectorLoadFloat3(&Max.X), VecOther), &Max)
325 Возвращает *this
```

<a id="sym-1525002"></a>

## FRenderBounds::operator +=

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 328 · function

```
FRenderBounds & FRenderBounds::operator +=(const FRenderBounds & Other)
```

Границы Ctags · строки 328–333

```
330 Вызывает VectorStoreFloat3(VectorMin(VectorLoadFloat3(&Min), VectorLoadFloat3(&Other.Min)), &Min)
331 Вызывает VectorStoreFloat3(VectorMax(VectorLoadFloat3(&Max), VectorLoadFloat3(&Other.Max)), &Max)
332 Возвращает *this
```

<a id="sym-1525003"></a>

## FRenderBounds::operator +

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 335 · function

```
FRenderBounds FRenderBounds::operator +(const FRenderBounds & Other) const
```

AST · строки 335–338

```
337 Возвращает FRenderBounds(*this) += Other
```

<a id="sym-1525004"></a>

## FRenderBounds::Equals

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 340 · function

```
bool FRenderBounds::Equals(const FRenderBounds & Other,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 340–343

```
342 Возвращает Min.Equals(Other.Min, Tolerance) && Max.Equals(Other.Max, Tolerance)
```

<a id="sym-1525005"></a>

## FRenderBounds::GetMin

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 345 · function

```
const FVector3f & FRenderBounds::GetMin() const
```

Границы Ctags · строки 345–348

```
347 Возвращает Min
```

<a id="sym-1525006"></a>

## FRenderBounds::GetMax

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 350 · function

```
const FVector3f & FRenderBounds::GetMax() const
```

Границы Ctags · строки 350–353

```
352 Возвращает Max
```

<a id="sym-1525007"></a>

## FRenderBounds::GetCenter

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 355 · function

```
FVector3f FRenderBounds::GetCenter() const
```

AST · строки 355–358

```
357 Возвращает (Max + Min) * 0.5f
```

<a id="sym-1525008"></a>

## FRenderBounds::GetExtent

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 360 · function

```
FVector3f FRenderBounds::GetExtent() const
```

AST · строки 360–363

```
362 Возвращает (Max - Min) * 0.5f
```

<a id="sym-1525009"></a>

## FRenderBounds::GetSurfaceArea

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 365 · function

```
float FRenderBounds::GetSurfaceArea() const
```

AST · строки 365–369

```
367 Объявляет — FVector3f Size = Max - Min;
368 Возвращает 0.5f * (Size.X * Size.Y + Size.X * Size.Z + Size.Y * Size.Z)
```

<a id="sym-1525010"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 377 · prototype

```
FRenderBounds FRenderBounds::TransformBy(const FMatrix44f & M) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521007)

Комментарий исходника

```
Gets a bounding volume transformed by a matrix.

@param M The matrix.
@return The transformed volume.
```

<a id="sym-1525011"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 378 · prototype

```
FRenderBounds FRenderBounds::TransformBy(const FMatrix44d & M) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521008)

<a id="sym-1525012"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 386 · prototype

```
FRenderBounds FRenderBounds::TransformBy(const FRenderTransform & T) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521009)

Комментарий исходника

```
Gets a bounding volume transformed by a render transform.

@param T The render transform.
@return The transformed volume.
```

<a id="sym-1525013"></a>

## FRenderBounds::ComputeSquaredDistanceToPoint

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 394 · function

```
float FRenderBounds::ComputeSquaredDistanceToPoint(const FVector3f & Point) const
```

AST · строки 394–399

```
396 Объявляет — FVector3f AxisDistances = (Point - GetCenter()).GetAbs() - GetExtent();
397 Записывает в AxisDistances значение FVector3f::Max(AxisDistances, FVector3f(0.0f, 0.0f, 0.0f))
398 Возвращает AxisDistances | AxisDistances
```

<a id="sym-1525014"></a>

## operator <<

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 408 · function

```
FArchive & operator <<(FArchive & Ar,FRenderBounds & B)
```

Границы Ctags · строки 408–413

```
410 Операция — Ar << B.Min
411 Операция — Ar << B.Max
412 Возвращает Ar
```

<a id="sym-1525015"></a>

## GetHemiOrthoBasis

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 418 · function

```
void GetHemiOrthoBasis(FVector3f & BasisX,FVector3f & BasisY,const FVector3f & BasisZ)
```

AST · строки 418–424

```
420 Объявляет — float A = 1.0f / ( 1.0f + BasisZ.Z );
421 Объявляет — float B = -BasisZ.X * BasisZ.Y * A;
422 Записывает в BasisX значение FVector3f( 1.0f - BasisZ.X * BasisZ.X * A, B, -BasisZ.X )
423 Записывает в BasisY значение FVector3f( B, 1.0f - BasisZ.Y * BasisZ.Y * A, -BasisZ.Y )
```

<a id="sym-1525016"></a>

## UnitVectorToHemiOctahedron

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 426 · function

```
FVector2f UnitVectorToHemiOctahedron(const FVector3f & N)
```

AST · строки 426–430

```
428 Объявляет — float Sum = FMath::Abs( N.X ) + FMath::Abs( N.Y ) + FMath::Abs( N.Z );
429 Возвращает FVector2f( N.X + N.Y, N.X - N.Y ) / Sum
```

<a id="sym-1525017"></a>

## HemiOctahedronToUnitVector

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 432 · function

```
FVector3f HemiOctahedronToUnitVector(const FVector2f & Oct)
```

AST · строки 432–439

```
434 Объявляет — FVector3f N;
435 Записывает в N.X значение Oct.X + Oct.Y
436 Записывает в N.Y значение Oct.X - Oct.Y
437 Записывает в N.Z значение 2.0f - FMath::Abs( N.X ) - FMath::Abs( N.Y )
438 Возвращает N.GetUnsafeNormal()
```

<a id="sym-1525018"></a>

## FCompressedTransform::FCompressedTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 453 · function

```
FCompressedTransform::FCompressedTransform()
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-1525019"></a>

## FCompressedTransform::FCompressedTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 454 · function

```
FCompressedTransform::FCompressedTransform(const FRenderTransform & In)
```

AST · строки 454–550

```
456 Записывает в Translation значение In.Origin
458 Объявляет — FVector3f Scale;
459 Объявляет — FVector3f Axis[3];
460 Цикл — for( int i = 0; i < 3; i++ )
462   Записывает в Axis[i] значение In.TransformRows[i]
463   Записывает в Scale[i] значение Axis[i].Size()
464   Обновляет Axis[i] операцией /= с (Scale[i] != 0.f) ? Scale[i] : 1.f
469 Если ( Axis[2].Z < 0.0f )
471   Обновляет Axis[2] операцией *= с -1.0f
472   Обновляет Scale[2] операцией *= с -1.0f
475 Объявляет — FVector2f OctZ = UnitVectorToHemiOctahedron( Axis[2] );
477 Объявляет — FVector3f BasisX, BasisY;
478 Вызывает GetHemiOrthoBasis( BasisX, BasisY, Axis[2] )
480 Объявляет — float X = Axis[0] | BasisX;
481 Объявляет — float Y = Axis[0] | BasisY;
483 Объявляет — float aX = FMath::Abs( X );
484 Объявляет — float aY = FMath::Abs( Y );
486 Объявляет — bool bSpinIsX = aX < aY;
487 Объявляет — float Spin0 = bSpinIsX ? X : Y;
488 Объявляет — float Spin1 = bSpinIsX ? Y : X;
489 Объявляет — float Sign1 = Spin1 < 0.0f ? -1.0f : 1.0f;
492 Обновляет Scale[0] операцией *= с Sign1
493 Обновляет Spin0 операцией *= с Sign1
495 Объявляет — FVector3f GeneratedY = Axis[2] ^ Axis[0];
496 Обновляет Scale[1] операцией *= с ( Axis[1] | GeneratedY ) < 0.0f ? -Sign1 : Sign1
498 Ветка препроцессора — #if 1
500   Записывает в Rotation[0] значение static_cast<uint16>(FMath::RoundToInt( OctZ.X * 32767.0f ) + 32768)
501   Записывает в Rotation[1] значение static_cast<uint16>(FMath::RoundToInt( OctZ.Y * 32767.0f ) + 32768)
502   Записывает в Rotation[2] значение static_cast<uint16>(FMath::RoundToInt( Spin0 * 16383.0f * 1.41421356f ))
504   Записывает в Rotation[2] значение ( Rotation[2] + 16384 ) & 0x7fff
505   Обновляет Rotation[2] операцией |= с bSpinIsX ? (1 << 15) : 0
506   Ветка препроцессора — #else
507     Записывает в Rotation[0] значение ( FMath::RoundToInt( OctZ.X * 32767.0f ) + 32768 ) << 0
508     Обновляет Rotation[0] операцией |= с ( FMath::RoundToInt( OctZ.Y * 32767.0f ) + 32768 ) << 16
509     Записывает в Rotation[1] значение FMath::RoundToInt( Spin0 * 16383.0f * 1.41421356f )
511     Записывает в Rotation[1] значение ( Rotation[1] + 16384 ) & 0x7fff
512     Обновляет Rotation[1] операцией |= с bSpinIsX ? (1 << 15) : 0
518 Объявляет — FFloat32 MaxComponent = Scale.GetAbsMax();
523 Объявляет — uint16 SharedExp = (uint16)MaxComponent.Components.Exponent + 1;
525 Объявляет — FFloat32 ExpScale( 1.0f );
526 Записывает в ExpScale.Components.Exponent значение 127 + ExpBias + MantissaBits - SharedExp
528 Если ( FMath::RoundToInt( MaxComponent.FloatValue * ExpScale.FloatValue ) == (1 << MantissaBits) )
531   Операция — SharedExp++
532   Обновляет ExpScale.FloatValue операцией *= с 0.5f
535 Ветка препроцессора — #if 0
536   Записывает в Scale_SharedExp значение (uint64)SharedExp << ( SignMantissaBits * 3 )
537   Цикл — for( int i = 0; i < 3; i++ )
539     Объявляет — uint32 Mantissa = FMath::RoundToInt( Scale[i] * ExpScale.FloatValue ) + (1 << MantissaBits);
540     Обновляет Scale_SharedExp операцией |= с (uint64)Mantissa << ( SignMantissaBits * i )
542   Ветка препроцессора — #else
543     Записывает в Scale_SharedExp[3] значение SharedExp
544     Цикл — for( int i = 0; i < 3; i++ )
546       Записывает в Scale_SharedExp[i] значение static_cast<uint16>(FMath::RoundToInt( Scale[i] * ExpScale.FloatValue ) + (1 << MantissaBits))
```

<a id="sym-1525020"></a>

## FCompressedTransform::ToRenderTransform

Source/Runtime/RenderCore/Public/RenderTransform.h, строка 552 · function

```
FRenderTransform FCompressedTransform::ToRenderTransform() const
```

AST · строки 552–607

```
554 Объявляет — FRenderTransform Out;
556 Записывает в Out.Origin значение Translation
560 Объявляет — FVector2f OctZ;
561 Объявляет — float Spin0;
562 Записывает в OctZ.X значение float( (int32)Rotation[0] - 32768 ) * (1.0f / 32767.0f)
563 Записывает в OctZ.Y значение float( (int32)Rotation[1] - 32768 ) * (1.0f / 32767.0f)
564 Записывает в Spin0 значение float( (int32)( Rotation[2] & 0x7fff ) - 16384 ) * (0.70710678f / 16383.0f)
565 Объявляет — bool bSpinIsX = Rotation[2] > 0x7fff;
567 Записывает в Out.TransformRows[2] значение HemiOctahedronToUnitVector( OctZ )
569 Объявляет — FVector3f BasisX, BasisY;
570 Вызывает GetHemiOrthoBasis( BasisX, BasisY, Out.TransformRows[2] )
572 Объявляет — float Spin1 = FMath::Sqrt( 1.0f - Spin0 * Spin0 );
573 Объявляет — float X = bSpinIsX ? Spin0 : Spin1;
574 Объявляет — float Y = bSpinIsX ? Spin1 : Spin0;
576 Записывает в Out.TransformRows[0] значение BasisX * X + BasisY * Y
577 Записывает в Out.TransformRows[1] значение Out.TransformRows[2] ^ Out.TransformRows[0]
583 Объявляет — uint32 SharedExp = Scale_SharedExp[3];
585 Объявляет — FFloat32 ExpScale( 1.0f );
586 Записывает в ExpScale.Components.Exponent значение 127 - ExpBias - MantissaBits + SharedExp
588 Ветка препроцессора — #if 0
589   Цикл — for( int i = 0; i < 3; i++ )
591     Объявляет — int32 Mantissa = ( Scale_SharedExp >> ( SignMantissaBits * i ) ) & SignMantissaMask;
592     Объявляет — float Scale = Mantissa - (1 << MantissaBits);
593     Обновляет Scale операцией *= с ExpScale.FloatValue
594     Обновляет Out.TransformRows[i] операцией *= с Scale
596   Ветка препроцессора — #else
597     Цикл — for( int i = 0; i < 3; i++ )
599       Объявляет — float Scale = static_cast<float>(int32(Scale_SharedExp[i]) - (1 << MantissaBits));
600       Обновляет Scale операцией *= с ExpScale.FloatValue
601       Обновляет Out.TransformRows[i] операцией *= с Scale
606 Возвращает Out
```

<a id="sym-1525021"></a>

## RenderUtilsInit

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 16 · prototype

```
void RenderUtilsInit()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521062)

<a id="sym-1525022"></a>

## GetCubeVertexIndex

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 63 · function

```
uint16 GetCubeVertexIndex(uint32 X,uint32 Y,uint32 Z)
```

AST · строки 63–63

```
63 Возвращает (uint16)(X * 4 + Y * 2 + Z)
```

<a id="sym-1525023"></a>

## FPackedPosition::FPackedPosition

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 89 · function

```
FPackedPosition::FPackedPosition()
```

AST · строки 89–89

```
89 Инициализирует — : Packed(0)
89 Пустое тело функции.
```

<a id="sym-1525024"></a>

## FPackedPosition::FPackedPosition

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 90 · function

```
FPackedPosition::FPackedPosition(const FVector3f & Other)
```

AST · строки 90–93

```
90 Инициализирует — : Packed(0)
92 Вызывает Set(Other)
```

<a id="sym-1525025"></a>

## FPackedPosition::FPackedPosition

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 94 · function

```
FPackedPosition::FPackedPosition(const FVector3d & Other)
```

AST · строки 94–97

```
94 Инициализирует — : Packed(0)
96 Вызывает Set(Other)
```

<a id="sym-1525026"></a>

## FPackedPosition::operator =

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 100 · function

```
FPackedPosition & FPackedPosition::operator =(FVector3f Other)
```

Границы Ctags · строки 100–104

```
102 Вызывает Set( Other )
103 Возвращает *this
```

<a id="sym-1525027"></a>

## FPackedPosition::operator =

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 105 · function

```
FPackedPosition & FPackedPosition::operator =(FVector3d Other)
```

Границы Ctags · строки 105–109

```
107 Вызывает Set( Other )
108 Возвращает *this
```

<a id="sym-1525028"></a>

## FPackedPosition::operator FVector3f

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 111 · prototype

```
FPackedPosition::operator FVector3f() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521013)

<a id="sym-1525029"></a>

## FPackedPosition::GetVectorRegister

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 112 · prototype

```
VectorRegister FPackedPosition::GetVectorRegister() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521014)

<a id="sym-1525030"></a>

## FPackedPosition::Set

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 115 · prototype

```
void FPackedPosition::Set(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521015)

Комментарий исходника

```
Set functions.
```

<a id="sym-1525031"></a>

## FPackedPosition::Set

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 116 · prototype

```
void FPackedPosition::Set(const FVector3d & InVector)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521016)

<a id="sym-1525032"></a>

## CalcTextureMipMapSize3D

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 158 · prototype

```
SIZE_T CalcTextureMipMapSize3D(uint32 TextureSizeX,uint32 TextureSizeY,uint32 TextureSizeZ,EPixelFormat Format,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521019)

Комментарий исходника

```
Calculates the amount of memory used for a single mip-map of a texture 3D.

Use GPixelFormats[Format].Get3DTextureMipSizeInBytes() instead.

@param TextureSizeX		Number of horizontal texels (for the base mip-level)
@param TextureSizeY		Number of vertical texels (for the base mip-level)
@param TextureSizeZ		Number of slices (for the base mip-level)
@param Format	Texture format
@param MipIndex	The index of the mip-map to compute the size of.
```

<a id="sym-1525033"></a>

## CalcMipMapExtent3D

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 174 · prototype

```
void CalcMipMapExtent3D(uint32 TextureSizeX,uint32 TextureSizeY,uint32 TextureSizeZ,EPixelFormat Format,uint32 MipIndex,uint32 & OutXExtent,uint32 & OutYExtent,uint32 & OutZExtent)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521018)

Комментарий исходника

```
Calculates the extent of a mip.

Incorrectly forces min mip size to be block dimensions: UE-159189

@param TextureSizeX		Number of horizontal texels (for the base mip-level)
@param TextureSizeY		Number of vertical texels (for the base mip-level)
@param TextureSizeZ		Number of depth texels (for the base mip-level)
@param Format			Texture format
@param MipIndex			The index of the mip-map to compute the size of.
@param OutXExtent		The extent X of the mip
@param OutYExtent		The extent Y of the mip
@param OutZExtent		The extent Z of the mip
```

<a id="sym-1525034"></a>

## CalcMipMapExtent

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 186 · prototype

```
FIntPoint CalcMipMapExtent(uint32 TextureSizeX,uint32 TextureSizeY,EPixelFormat Format,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521021)

Комментарий исходника

```
Calculates the extent of a mip.

Incorrectly forces min mip size to be block dimensions: UE-159189

@param TextureSizeX		Number of horizontal texels (for the base mip-level)
@param TextureSizeY		Number of vertical texels (for the base mip-level)
@param Format	Texture format
@param MipIndex	The index of the mip-map to compute the size of.
```

<a id="sym-1525035"></a>

## CalcTextureMipMapSize

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 198 · prototype

```
SIZE_T CalcTextureMipMapSize(uint32 TextureSizeX,uint32 TextureSizeY,EPixelFormat Format,uint32 MipIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521022)

Комментарий исходника

```
Calculates the amount of memory used for a single mip-map of a texture.

Use GPixelFormats[Format].Get2DTextureMipSizeInBytes() instead.

@param TextureSizeX		Number of horizontal texels (for the base mip-level)
@param TextureSizeY		Number of vertical texels (for the base mip-level)
@param Format	Texture format
@param MipIndex	The index of the mip-map to compute the size of.
```

<a id="sym-1525036"></a>

## CalcTextureSize

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 210 · prototype

```
SIZE_T CalcTextureSize(uint32 SizeX,uint32 SizeY,EPixelFormat Format,uint32 MipCount)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521023)

Комментарий исходника

```
Calculates the amount of memory used for a texture.

Use GPixelFormats[Format].Get2DTextureSizeInBytes() instead.

@param SizeX		Number of horizontal texels (for the base mip-level)
@param SizeY		Number of vertical texels (for the base mip-level)
@param Format	Texture format
@param MipCount	Number of mip-levels (including the base mip-level)
```

<a id="sym-1525037"></a>

## CalcTextureSize3D

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 223 · prototype

```
SIZE_T CalcTextureSize3D(uint32 SizeX,uint32 SizeY,uint32 SizeZ,EPixelFormat Format,uint32 MipCount)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521020)

Комментарий исходника

```
Calculates the amount of memory used for a texture.

Use GPixelFormats[Format].Get3DTextureSizeInBytes() instead.

@param SizeX		Number of horizontal texels (for the base mip-level)
@param SizeY		Number of vertical texels (for the base mip-level)
@param SizeY		Number of depth texels (for the base mip-level)
@param Format	Texture format
@param MipCount	Number of mip-levels (including the base mip-level)
```

<a id="sym-1525038"></a>

## CopyTextureData2D

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 234 · prototype

```
void CopyTextureData2D(const void * Source,void * Dest,uint32 SizeY,EPixelFormat Format,uint32 SourceStride,uint32 DestStride)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521024)

Комментарий исходника

```
Copies the data for a 2D texture between two buffers with potentially different strides.
@param Source       - The source buffer
@param Dest         - The destination buffer.
@param SizeY        - The height of the texture data to copy in pixels.
@param Format       - The format of the texture being copied.
@param SourceStride - The stride of the source buffer.
@param DestStride   - The stride of the destination buffer.
```

<a id="sym-1525039"></a>

## GetPixelFormatValidChannels

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 241 · prototype

```
EPixelFormatChannelFlags GetPixelFormatValidChannels(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521025)

Комментарий исходника

```
Returns the valid channels for this pixel format

@return e.g. EPixelFormatChannelFlags::R for PF_R8
```

<a id="sym-1525040"></a>

## GetCubeFaceName

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 249 · prototype

```
const TCHAR * GetCubeFaceName(ECubeFace Face)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521026)

Комментарий исходника

```
Convert from ECubeFace to text string
@param Face - ECubeFace type to convert
@return text string for cube face enum value
```

<a id="sym-1525041"></a>

## GetCubeFaceFromName

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 256 · prototype

```
ECubeFace GetCubeFaceFromName(const FString & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521027)

Комментарий исходника

```
Convert from text string to ECubeFace 
@param Name e.g. RandomNamePosX
@return CubeFace_MAX if not recognized
```

<a id="sym-1525042"></a>

## GetVertexDeclarationFVector4

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 258 · prototype

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector4()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521030)

<a id="sym-1525043"></a>

## GetVertexDeclarationFVector3

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 260 · prototype

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector3()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521033)

<a id="sym-1525044"></a>

## GetVertexDeclarationFVector2

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 262 · prototype

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector2()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521036)

<a id="sym-1525045"></a>

## IsMobileHDR

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 265 · function

```
bool IsMobileHDR()
```

Возвращает результат FReadOnlyCVARCache::MobileHDR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает FReadOnlyCVARCache::MobileHDR()
```

<a id="sym-1525046"></a>

## MobileSupportsGPUScene

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 270 · function

```
bool MobileSupportsGPUScene()
```

Возвращает результат FReadOnlyCVARCache::MobileSupportsGPUScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FReadOnlyCVARCache::MobileSupportsGPUScene()
```

<a id="sym-1525047"></a>

## IsMobileDeferredShadingEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 275 · function

```
bool IsMobileDeferredShadingEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 275–278

```
277 Возвращает FReadOnlyCVARCache::MobileDeferredShading(Platform) && IsMobileHDR()
```

<a id="sym-1525048"></a>

## MobileForwardEnableLocalLights

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 280 · function

```
bool MobileForwardEnableLocalLights(const FStaticShaderPlatform Platform)
```

AST · строки 280–283

```
282 Возвращает FReadOnlyCVARCache::MobileForwardLocalLights(Platform) > 0
```

<a id="sym-1525049"></a>

## MobileForwardEnableParticleLights

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 285 · function

```
bool MobileForwardEnableParticleLights(const FStaticShaderPlatform Platform)
```

AST · строки 285–288

```
287 Возвращает MobileForwardEnableLocalLights(Platform) && FReadOnlyCVARCache::MobileForwardParticleLights(Platform)
```

<a id="sym-1525050"></a>

## PlatformGPUSceneUsesUniformBufferView

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 290 · prototype

```
bool PlatformGPUSceneUsesUniformBufferView(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521037)

<a id="sym-1525051"></a>

## MobileRequiresSceneDepthAux

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 292 · prototype

```
bool MobileRequiresSceneDepthAux(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521039)

<a id="sym-1525052"></a>

## MobileAllowFramebufferFetch

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 294 · prototype

```
bool MobileAllowFramebufferFetch(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521038)

<a id="sym-1525053"></a>

## SupportsTextureCubeArray

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 296 · prototype

```
bool SupportsTextureCubeArray(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521040)

<a id="sym-1525054"></a>

## MaskedInEarlyPass

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 298 · prototype

```
bool MaskedInEarlyPass(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521041)

<a id="sym-1525055"></a>

## AllowPixelDepthOffset

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 300 · prototype

```
bool AllowPixelDepthOffset(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521042)

<a id="sym-1525056"></a>

## AllowPerPixelShadingModels

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 302 · prototype

```
bool AllowPerPixelShadingModels(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521043)

<a id="sym-1525057"></a>

## GetPlatformShadingModelsMask

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 304 · prototype

```
uint32 GetPlatformShadingModelsMask(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521044)

<a id="sym-1525058"></a>

## IsMobileAmbientOcclusionEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 307 · prototype

```
bool IsMobileAmbientOcclusionEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521045)

Комментарий исходника

```
Returns whether AO is enabled. Only valid for a mobile forward shading.
```

<a id="sym-1525059"></a>

## AreMobileScreenSpaceReflectionsEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 309 · prototype

```
bool AreMobileScreenSpaceReflectionsEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521046)

<a id="sym-1525060"></a>

## IsMobileDistanceFieldEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 311 · prototype

```
bool IsMobileDistanceFieldEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521047)

<a id="sym-1525061"></a>

## IsMobileMovableSpotlightShadowsEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 313 · prototype

```
bool IsMobileMovableSpotlightShadowsEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521048)

<a id="sym-1525062"></a>

## IsMobileCapsuleShadowsEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 315 · prototype

```
bool IsMobileCapsuleShadowsEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521049)

<a id="sym-1525063"></a>

## IsMobileCapsuleDirectShadowsEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 317 · prototype

```
bool IsMobileCapsuleDirectShadowsEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521050)

<a id="sym-1525064"></a>

## MobileForwardEnableClusteredReflections

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 319 · prototype

```
bool MobileForwardEnableClusteredReflections(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521051)

<a id="sym-1525065"></a>

## MobileUsesShadowMaskTexture

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 321 · prototype

```
bool MobileUsesShadowMaskTexture(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521052)

<a id="sym-1525066"></a>

## MobileUsesExtendedGBuffer

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 323 · prototype

```
bool MobileUsesExtendedGBuffer(const FStaticShaderPlatform Platform)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 649](symbols-1522.md#sym-1521054)

<a id="sym-1525067"></a>

## MobileUsesGBufferCustomData

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 325 · prototype

```
bool MobileUsesGBufferCustomData(const FStaticShaderPlatform Platform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1525068"></a>

## MobileBasePassAlwaysUsesCSM

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 327 · prototype

```
bool MobileBasePassAlwaysUsesCSM(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521055)

<a id="sym-1525069"></a>

## MobileUsesFullDepthPrepass

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 329 · prototype

```
bool MobileUsesFullDepthPrepass(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521056)

<a id="sym-1525070"></a>

## ShouldForceFullDepthPass

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 331 · prototype

```
bool ShouldForceFullDepthPass(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521057)

<a id="sym-1525071"></a>

## SupportsGen4TAA

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 333 · prototype

```
bool SupportsGen4TAA(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521058)

<a id="sym-1525072"></a>

## SupportsTSR

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 335 · prototype

```
bool SupportsTSR(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521059)

<a id="sym-1525073"></a>

## PlatformSupportsVelocityRendering

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 337 · prototype

```
bool PlatformSupportsVelocityRendering(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521079)

<a id="sym-1525074"></a>

## IsUsingDBuffers

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 339 · prototype

```
bool IsUsingDBuffers(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521114)

<a id="sym-1525075"></a>

## IsForwardShadingEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 342 · prototype

```
bool IsForwardShadingEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521123)

Комментарий исходника

```
Returns if ForwardShading is enabled. Only valid for the current platform (otherwise call ITargetPlatform::UsesForwardShading()).
```

<a id="sym-1525076"></a>

## ForwardShadingForcesSkyLightCubemapBlending

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 345 · prototype

```
bool ForwardShadingForcesSkyLightCubemapBlending(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521206)

Комментарий исходника

```
Return true if all forward shaded material should blend the interpolated sky boxes for higher quality.
```

<a id="sym-1525077"></a>

## SupportsSkyLightCaptureAffectsHeightFogInScattering

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 348 · prototype

```
bool SupportsSkyLightCaptureAffectsHeightFogInScattering(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521207)

Комментарий исходника

```
Return true the sky light capture can affect the height fog.
```

<a id="sym-1525078"></a>

## IsUsingGBuffers

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 351 · prototype

```
bool IsUsingGBuffers(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521124)

Комментарий исходника

```
Returns if the GBuffer is used. Only valid for the current platform.
```

<a id="sym-1525079"></a>

## IsUsingBasePassVelocity

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 354 · prototype

```
bool IsUsingBasePassVelocity(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521125)

Комментарий исходника

```
Returns whether the base pass should output to the velocity buffer is enabled for a given shader platform
```

<a id="sym-1525080"></a>

## IsUsingSelectiveBasePassOutputs

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 357 · prototype

```
bool IsUsingSelectiveBasePassOutputs(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521126)

Комментарий исходника

```
Returns whether the base pass should use selective outputs for a given shader platform
```

<a id="sym-1525081"></a>

## IsUsingDistanceFields

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 360 · prototype

```
bool IsUsingDistanceFields(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521127)

Комментарий исходника

```
Returns whether distance fields are enabled for a given shader platform
```

<a id="sym-1525082"></a>

## IsWaterDistanceFieldShadowEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 363 · prototype

```
bool IsWaterDistanceFieldShadowEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521128)

Комментарий исходника

```
Returns if water should render distance field shadow a second time for the water surface. This is for a platofrm so can be used at cook time.
```

<a id="sym-1525083"></a>

## IsWaterSeparateMainDirLightEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 366 · prototype

```
bool IsWaterSeparateMainDirLightEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521129)

Комментарий исходника

```
Returns if water needs a separate main directional light texture. This is for a platofrm so can be used at cook time or at runtime.
```

<a id="sym-1525084"></a>

## IsMobileDistanceFieldAOEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 369 · prototype

```
bool IsMobileDistanceFieldAOEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521130)

Комментарий исходника

```
Returns if Mobile Distance Field AO Enabled.
```

<a id="sym-1525085"></a>

## IsStencilForLODDitherEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 372 · prototype

```
bool IsStencilForLODDitherEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521131)

Комментарий исходника

```
Returns if Stencil For LOD Dither is Enabled for this ShaderPlatform.
```

<a id="sym-1525086"></a>

## GetMaterialShadingPathNodeOverride

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 375 · prototype

```
int32 GetMaterialShadingPathNodeOverride(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521132)

Комментарий исходника

```
Returns shading path node material override. Returns -1 if no override.
```

<a id="sym-1525087"></a>

## GetMaterialSimulateMobileForLowQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 378 · prototype

```
bool GetMaterialSimulateMobileForLowQuality(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521133)

Комментарий исходника

```
Returns whether to simulate mobile for low material quality.
```

<a id="sym-1525088"></a>

## UseGPUScene

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 381 · prototype

```
bool UseGPUScene(const FStaticShaderPlatform Platform,const FStaticFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521134)

<a id="sym-1525089"></a>

## UseGPUScene

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 383 · prototype

```
bool UseGPUScene(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521135)

<a id="sym-1525090"></a>

## ForceSimpleSkyDiffuse

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 385 · prototype

```
bool ForceSimpleSkyDiffuse(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521136)

<a id="sym-1525091"></a>

## VelocityEncodeDepth

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 387 · prototype

```
bool VelocityEncodeDepth(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521137)

<a id="sym-1525092"></a>

## VelocityEncodeHasPixelAnimation

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 389 · prototype

```
bool VelocityEncodeHasPixelAnimation(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521138)

<a id="sym-1525093"></a>

## VelocitySupportsTemporalResponsiveness

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 391 · prototype

```
bool VelocitySupportsTemporalResponsiveness(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521139)

<a id="sym-1525094"></a>

## VelocitySupportsPixelShaderMotionVectorWorldOffset

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 393 · prototype

```
bool VelocitySupportsPixelShaderMotionVectorWorldOffset(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521140)

<a id="sym-1525095"></a>

## PlatformSupportsOpenXRMotionVectors

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 395 · prototype

```
bool PlatformSupportsOpenXRMotionVectors(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521141)

<a id="sym-1525096"></a>

## VelocityIncludeStationaryPrimitives

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 397 · prototype

```
bool VelocityIncludeStationaryPrimitives(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521142)

<a id="sym-1525097"></a>

## PlatformSupportsSeparatedSubsurfaceDiffuse

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 399 · prototype

```
bool PlatformSupportsSeparatedSubsurfaceDiffuse(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521200)

<a id="sym-1525098"></a>

## GetUnitCubeVertexBuffer

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 402 · prototype

```
FBufferRHIRef & GetUnitCubeVertexBuffer()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521067)

Комментарий исходника

```
Unit cube vertex buffer (VertexDeclarationFVector4)
```

<a id="sym-1525099"></a>

## GetUnitCubeIndexBuffer

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 405 · prototype

```
FBufferRHIRef & GetUnitCubeIndexBuffer()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521068)

Комментарий исходника

```
Unit cube index buffer
```

<a id="sym-1525100"></a>

## GetUnitCubeAABBVertexBuffer

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 408 · prototype

```
FBufferRHIRef & GetUnitCubeAABBVertexBuffer()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521069)

Комментарий исходника

```
Unit cube AABB vertex buffer (useful to create procedural raytracing geometry)
```

<a id="sym-1525101"></a>

## QuantizeSceneBufferSize

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 415 · prototype

```
void QuantizeSceneBufferSize(const FIntPoint & InBufferSize,FIntPoint & OutBufferSize,const uint32 SuggestedDivisor=0)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521070)

Комментарий исходника

```
Takes the requested buffer size and quantizes it to an appropriate size for the rest of the
rendering pipeline. Currently ensures that sizes are multiples of 4 so that they can safely
be halved in size several times.
```

<a id="sym-1525102"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 420 · prototype

```
bool UseVirtualTexturing(const FStaticShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521071)

Комментарий исходника

```
Checks if virtual texturing enabled and supported
```

<a id="sym-1525103"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 421 · prototype

```
bool UseVirtualTexturing(const ITargetPlatformSettings * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521072)

<a id="sym-1525104"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 422 · prototype

```
bool UseVirtualTexturing(const FStaticShaderPlatform InShaderPlatform,const ITargetPlatformSettings * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521073)

<a id="sym-1525105"></a>

## NaniteAtomicsSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 424 · prototype

```
bool NaniteAtomicsSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521081)

<a id="sym-1525106"></a>

## NaniteWorkGraphMaterialsSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 425 · prototype

```
bool NaniteWorkGraphMaterialsSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521082)

<a id="sym-1525107"></a>

## NaniteMeshShadersSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 426 · prototype

```
bool NaniteMeshShadersSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521084)

<a id="sym-1525108"></a>

## NaniteSplineMeshesSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 427 · prototype

```
bool NaniteSplineMeshesSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521085)

<a id="sym-1525109"></a>

## NaniteSkinnedMeshesSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 428 · prototype

```
bool NaniteSkinnedMeshesSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521086)

<a id="sym-1525110"></a>

## NaniteTranslucencySupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 429 · prototype

```
bool NaniteTranslucencySupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521087)

<a id="sym-1525111"></a>

## NaniteAssembliesSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 430 · prototype

```
bool NaniteAssembliesSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521088)

<a id="sym-1525112"></a>

## NaniteVoxelsSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 431 · prototype

```
bool NaniteVoxelsSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521089)

<a id="sym-1525113"></a>

## NaniteCurvesSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 432 · prototype

```
bool NaniteCurvesSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521090)

<a id="sym-1525114"></a>

## UseNaniteBindlessShading

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 434 · prototype

```
bool UseNaniteBindlessShading(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521092)

<a id="sym-1525115"></a>

## UseNaniteBindlessRasterization

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 435 · prototype

```
bool UseNaniteBindlessRasterization(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521093)

<a id="sym-1525116"></a>

## UseNaniteFastTileClear

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 437 · prototype

```
bool UseNaniteFastTileClear()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521083)

<a id="sym-1525117"></a>

## UseNaniteTessellation

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 438 · prototype

```
bool UseNaniteTessellation()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521094)

<a id="sym-1525118"></a>

## DoesPlatformSupportNanite

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 440 · prototype

```
bool DoesPlatformSupportNanite(EShaderPlatform Platform,bool bCheckForProjectSetting=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521080)

<a id="sym-1525119"></a>

## DoesRuntimeSupportNanite

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 441 · prototype

```
bool DoesRuntimeSupportNanite(EShaderPlatform ShaderPlatform,bool bCheckForAtomicSupport,bool bCheckForProjectSetting)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521095)

<a id="sym-1525120"></a>

## DoesTargetPlatformSupportNanite

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 442 · prototype

```
bool DoesTargetPlatformSupportNanite(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521096)

<a id="sym-1525121"></a>

## DoesMaterialQualitySupportNanite

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 443 · prototype

```
bool DoesMaterialQualitySupportNanite(EShaderPlatform ShaderPlatform,int32 MaterialQualityLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521097)

<a id="sym-1525122"></a>

## UseNanite

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 448 · prototype

```
bool UseNanite(EShaderPlatform ShaderPlatform,bool bCheckForAtomicSupport=true,bool bCheckForProjectSetting=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521099)

Комментарий исходника

```
Returns true if Nanite rendering should be used for the given shader platform.
```

<a id="sym-1525123"></a>

## AreNaniteFallbackMeshesEnabledForPlatform

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 453 · prototype

```
bool AreNaniteFallbackMeshesEnabledForPlatform(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521100)

Комментарий исходника

```
Returns true if Nanite Fallback Meshes are enabled for the given shader platform.
```

<a id="sym-1525124"></a>

## DoesPlatformSupportClassicShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 458 · prototype

```
bool DoesPlatformSupportClassicShadowMaps(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521101)

Комментарий исходника

```
Returns true if classic (non-virtual) shadow map techniques are supported on the given shader platform.
```

<a id="sym-1525125"></a>

## UseVirtualShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 464 · prototype

```
bool UseVirtualShadowMaps(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521105)

Комментарий исходника

```
Returns true if Virtual Shadow Maps should be used for the given shader platform.
Note: Virtual Shadow Maps require Nanite support.
```

<a id="sym-1525126"></a>

## UseVirtualShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 470 · prototype

```
bool UseVirtualShadowMaps(EShaderPlatform ShaderPlatform,const FStaticFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521106)

Комментарий исходника

```
Returns true if Virtual Shadow Maps should be used for the given shader platform.
Note: Virtual Shadow Maps require Nanite support.
```

<a id="sym-1525127"></a>

## DoesPlatformSupportVirtualShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 476 · prototype

```
bool DoesPlatformSupportVirtualShadowMaps(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521102)

Комментарий исходника

```
Returns true if Virtual Shadow Mapsare supported for the given shader platform.
Note: Virtual Shadow Maps require Nanite platform support.
```

<a id="sym-1525128"></a>

## DoesPlatformSupportNonNaniteVirtualShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 482 · prototype

```
bool DoesPlatformSupportNonNaniteVirtualShadowMaps(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521103)

Комментарий исходника

```
Returns true if non-Nanite virtual shadow maps are enabled by CVar r.Shadow.Virtual.NonNanite.ProjectEnabled
and the runtime supports Nanite/virtual shadow maps.
```

<a id="sym-1525129"></a>

## UseNonNaniteVirtualShadowMaps

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 487 · prototype

```
bool UseNonNaniteVirtualShadowMaps(EShaderPlatform ShaderPlatform,FStaticFeatureLevel FeatureLevel)
```

Комментарий исходника

```
Similar to DoesPlatformSupportNonNaniteVirtualShadowMaps, but checks if nanite and virtual shadow maps are enabled (at runtime).
```

<a id="sym-1525130"></a>

## IsWaterVirtualShadowMapFilteringEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 490 · prototype

```
bool IsWaterVirtualShadowMapFilteringEnabled(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521107)

Комментарий исходника

```
Returns if water should evaluate virtual shadow maps a second time for the water surface. This is for a platform so can be used at cook time.
```

<a id="sym-1525131"></a>

## DoesRuntimeSupportHeterogeneousVolumes

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 495 · prototype

```
bool DoesRuntimeSupportHeterogeneousVolumes(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521108)

Комментарий исходника

```
Detect (at runtime) if the runtime supports heterogeneous volumes.
```

<a id="sym-1525132"></a>

## DoesPlatformSupportHeterogeneousVolumes

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 500 · prototype

```
bool DoesPlatformSupportHeterogeneousVolumes(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521109)

Комментарий исходника

```
Returns true if Heterogeneous Volumes should be used for the given shader platform.
```

<a id="sym-1525133"></a>

## DoesPlatformSupportSparseVolumeTextures

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 505 · prototype

```
bool DoesPlatformSupportSparseVolumeTextures(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521110)

Комментарий исходника

```
Returns true if SparseVolumeTextures are supported on the given shader platform.
```

<a id="sym-1525134"></a>

## UseSparseVolumeTextures

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 510 · prototype

```
bool UseSparseVolumeTextures(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521111)

Комментарий исходника

```
Returns true if SparseVolumeTextures are supported on the given shader platform and are enabled.
```

<a id="sym-1525135"></a>

## IsSingleLayerWaterDepthPrepassEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 515 · prototype

```
bool IsSingleLayerWaterDepthPrepassEnabled(const FStaticShaderPlatform Platform,FStaticFeatureLevel FeatureLevel)
```

Комментарий исходника

```
(Non-runtime) Checks if the depth prepass for single layer water is enabled. This also depends on virtual shadow maps to be supported on the platform.
```

<a id="sym-1525136"></a>

## IsUsingSingleLayerWaterFallback

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 520 · prototype

```
bool IsUsingSingleLayerWaterFallback(FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521113)

Комментарий исходника

```
(Runtime) Whether platform uses translucent fallback for SLW rendering.
```

<a id="sym-1525137"></a>

## UseVirtualTextureLightmap

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 525 · prototype

```
bool UseVirtualTextureLightmap(const FStaticShaderPlatform Platform,const ITargetPlatformSettings * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521074)

Комментарий исходника

```
Checks if virtual texturing lightmap enabled and supported
```

<a id="sym-1525138"></a>

## UseNaniteLandscapeMesh

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 530 · prototype

```
bool UseNaniteLandscapeMesh(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521075)

Комментарий исходника

```
Checks if platform uses a Nanite landscape mesh
```

<a id="sym-1525139"></a>

## ExcludeNonPipelinedShaderTypes

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 535 · prototype

```
bool ExcludeNonPipelinedShaderTypes(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521078)

Комментарий исходника

```
Checks if the non-pipeline shaders will not be compild and ones from FShaderPipeline used instead.
```

<a id="sym-1525140"></a>

## UseShaderPipelines

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 540 · prototype

```
bool UseShaderPipelines(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521076)

Комментарий исходника

```
Checks if shader pipelines is enable for a specific platform.
```

<a id="sym-1525141"></a>

## UseRemoveUnsedInterpolators

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 545 · prototype

```
bool UseRemoveUnsedInterpolators(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521077)

Комментарий исходника

```
Checks if we can strip unused interpolators for a specific platform.
```

<a id="sym-1525142"></a>

## AreInlineSkinningShadersEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 550 · prototype

```
bool AreInlineSkinningShadersEnabled(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521115)

Комментарий исходника

```
Checks if inline skinning shaders are enabled for the platform (via r.SkinCache.CompileShaders)
```

<a id="sym-1525143"></a>

## AreSkinCacheShadersEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 555 · prototype

```
bool AreSkinCacheShadersEnabled(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521116)

Комментарий исходника

```
Checks if skin cache shaders are enabled for the platform (via r.SkinCache.CompileShaders)
```

<a id="sym-1525144"></a>

## IsGPUSkinCacheAllowed

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 560 · prototype

```
bool IsGPUSkinCacheAllowed(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521117)

Комментарий исходника

```
Checks if skin cache shaders are allowed for the platform (via r.SkinCache.Allow)
```

<a id="sym-1525145"></a>

## IsGPUSkinCacheAvailable

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 565 · prototype

```
bool IsGPUSkinCacheAvailable(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521118)

Комментарий исходника

```
Can the skin cache be used (ie shaders added, etc)
```

<a id="sym-1525146"></a>

## AreMeshDeformersAvailable

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 570 · prototype

```
bool AreMeshDeformersAvailable(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521119)

Комментарий исходника

```
Checks if mesh deformers can be used for a specific platform.
```

<a id="sym-1525147"></a>

## IsGPUSkinPassThroughSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 576 · prototype

```
bool IsGPUSkinPassThroughSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521120)

Комментарий исходника

```
Does the platform support GPUSkinPassthrough permutations.
This knowledge can be used to indicate if we need to create SRV for index/vertex buffers.
```

<a id="sym-1525148"></a>

## AreBufferSRVsAlwaysCreatedByDefault

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 582 · prototype

```
bool AreBufferSRVsAlwaysCreatedByDefault(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521121)

Комментарий исходника

```
Returns true if we need to create SRVs for all index/vertex buffers.
This has a memory overhead for the RHI objects so we only return true if the platform or project settings require this.
```

<a id="sym-1525149"></a>

## DoesRuntimeSupportOnePassPointLightShadows

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 587 · prototype

```
bool DoesRuntimeSupportOnePassPointLightShadows(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521122)

Комментарий исходника

```
Detect (at runtime) if the runtime supports rendering one-pass point light shadows (i.e., cube maps)
```

<a id="sym-1525150"></a>

## AllowTranslucencyPerObjectShadows

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 592 · prototype

```
bool AllowTranslucencyPerObjectShadows(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521143)

Комментарий исходника

```
Read-only switch to check if translucency per object shadows are enabled.
```

<a id="sym-1525151"></a>

## Allow128BitBasePassPSCompilation

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 599 · prototype

```
bool Allow128BitBasePassPSCompilation(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521144)

Комментарий исходника

```
Read-only switch to check if compiling explicit 128BitRT BasePass Pixel Shaders is allowed
They are infrequently necessary, and can save 50k shaders / 15 MiB / platform on large projects
Check bRequiresExplicit128bitRT in a platform's DataDrivenPlatformInfo.ini to see if that platform requires explicit 128Bit shaders
```

<a id="sym-1525152"></a>

## PlatformRequires128bitRT

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 604 · prototype

```
bool PlatformRequires128bitRT(EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521146)

<a id="sym-1525153"></a>

## IsRayTracingEnabledForProject

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 606 · prototype

```
bool IsRayTracingEnabledForProject(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521147)

<a id="sym-1525154"></a>

## ShouldCompileRayTracingShadersForProject

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 607 · prototype

```
bool ShouldCompileRayTracingShadersForProject(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521149)

<a id="sym-1525155"></a>

## ShouldCompileRayTracingCallableShadersForProject

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 608 · prototype

```
bool ShouldCompileRayTracingCallableShadersForProject(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521150)

<a id="sym-1525156"></a>

## IsRayTracingEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 612 · prototype

```
bool IsRayTracingEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521151)

Комментарий исходника

```
Returns `true` when running on RT-capable machine, RT support is enabled for the project and by game graphics options and RT is enabled with r.Raytracing.Enable
This function may only be called at runtime, never during cooking.
```

<a id="sym-1525157"></a>

## IsRayTracingEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 616 · prototype

```
bool IsRayTracingEnabled(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521153)

Комментарий исходника

```
Returns 'true' when running on RT-capable machine, RT support is enabled for the project and by game graphics options and ShaderPlatform supports RT and RT is enabled with r.Raytracing.Enable
This function may only be called at runtime, never during cooking.
```

<a id="sym-1525158"></a>

## IsRayTracingAllowed

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 620 · prototype

```
bool IsRayTracingAllowed()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521152)

Комментарий исходника

```
Returns 'true' when running on RT-capable machine, RT support is enabled for the project and by game graphics options
This function may only be called at runtime, never during cooking.
```

<a id="sym-1525159"></a>

## GetRayTracingMode

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 624 · prototype

```
ERayTracingMode GetRayTracingMode()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521154)

Комментарий исходника

```
Returns the ray tracing mode if ray tracing is allowed.
This function may only be called at runtime, never during cooking.
```

<a id="sym-1525160"></a>

## IsRayTracingUsingReferenceBasedResidency

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 628 · prototype

```
bool IsRayTracingUsingReferenceBasedResidency()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521155)

Комментарий исходника

```
Returns 'true' when using TLAS references to determine ray tracing geometry residency
In which case the runtime should track which ray tracing geometries are referenced in the TLAS
```

<a id="sym-1525161"></a>

## IsRayTracingEnableOnDemandSupported

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 631 · prototype

```
bool IsRayTracingEnableOnDemandSupported()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521156)

Комментарий исходника

```
Returns 'true' when ray tracing can be toggled on/off at runtime.
```

<a id="sym-1525162"></a>

## ShouldGenerateRayTracingProxiesByDefault

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 633 · prototype

```
bool ShouldGenerateRayTracingProxiesByDefault()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521145)

<a id="sym-1525163"></a>

## IsStaticLightingAllowed

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 636 · function

```
bool IsStaticLightingAllowed()
```

Возвращает результат FReadOnlyCVARCache::AllowStaticLighting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает FReadOnlyCVARCache::AllowStaticLighting()
```

<a id="sym-1525164"></a>

## HasFirstPersonGBufferBit

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 642 · prototype

```
bool HasFirstPersonGBufferBit(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521201)

Комментарий исходника

```
Returns 'true' when first person primitives are tagged in the GBuffer.
```

<a id="sym-1525165"></a>

## DoesProjectSupportLumenGI

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 644 · prototype

```
bool DoesProjectSupportLumenGI(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521202)

<a id="sym-1525166"></a>

## DoesPlatformSupportLumenGI

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 646 · prototype

```
bool DoesPlatformSupportLumenGI(EShaderPlatform Platform,bool bSkipProjectCheck=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521203)

<a id="sym-1525167"></a>

## DoesProjectSupportLumenRayTracedTranslucentRefraction

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 647 · prototype

```
bool DoesProjectSupportLumenRayTracedTranslucentRefraction()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521204)

<a id="sym-1525168"></a>

## ShouldCompileMegaLightsShaders

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 649 · prototype

```
bool ShouldCompileMegaLightsShaders(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521205)

<a id="sym-1525169"></a>

## DoesProjectSupportExpFogMatchesVolumetricFog

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 651 · prototype

```
bool DoesProjectSupportExpFogMatchesVolumetricFog()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521209)

<a id="sym-1525170"></a>

## UseSplineMeshSceneResources

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 654 · prototype

```
bool UseSplineMeshSceneResources(const FStaticShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521157)

Комментарий исходника

```
Whether or not the platform supports the scene spline texture for spline meshes
```

<a id="sym-1525171"></a>

## RenderRectLightsAsSpotLights

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 656 · prototype

```
bool RenderRectLightsAsSpotLights(const FStaticFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521158)

<a id="sym-1525172"></a>

## Substrate::IsSubstrateEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 660 · prototype

```
bool Substrate::IsSubstrateEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521167)

<a id="sym-1525173"></a>

## Substrate::IsSubstrateBlendableGBufferEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 661 · prototype

```
bool Substrate::IsSubstrateBlendableGBufferEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521168)

<a id="sym-1525174"></a>

## Substrate::IsStochasticLightingEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 662 · prototype

```
bool Substrate::IsStochasticLightingEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521169)

<a id="sym-1525175"></a>

## Substrate::IsRoughDiffuseEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 663 · prototype

```
bool Substrate::IsRoughDiffuseEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521177)

<a id="sym-1525176"></a>

## Substrate::IsRoughDiffuseEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 664 · prototype

```
bool Substrate::IsRoughDiffuseEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521178)

<a id="sym-1525177"></a>

## Substrate::IsGlintEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 666 · prototype

```
bool Substrate::IsGlintEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521179)

<a id="sym-1525178"></a>

## Substrate::IsGlintEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 667 · prototype

```
bool Substrate::IsGlintEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521180)

<a id="sym-1525179"></a>

## Substrate::GlintLUTIndex

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 668 · prototype

```
uint32 Substrate::GlintLUTIndex()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521181)

<a id="sym-1525180"></a>

## Substrate::GlintLevelBias

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 669 · prototype

```
float Substrate::GlintLevelBias()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521182)

<a id="sym-1525181"></a>

## Substrate::GlintLevelMin

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 670 · prototype

```
float Substrate::GlintLevelMin()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521183)

<a id="sym-1525182"></a>

## Substrate::IsToonProfileEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 671 · prototype

```
bool Substrate::IsToonProfileEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521186)

<a id="sym-1525183"></a>

## Substrate::IsSpecularProfileEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 672 · prototype

```
bool Substrate::IsSpecularProfileEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521184)

<a id="sym-1525184"></a>

## Substrate::IsSpecularProfileEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 673 · prototype

```
bool Substrate::IsSpecularProfileEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521185)

<a id="sym-1525185"></a>

## Substrate::IsDBufferPassEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 674 · prototype

```
bool Substrate::IsDBufferPassEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521191)

<a id="sym-1525186"></a>

## Substrate::IsOpaqueRoughRefractionEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 675 · prototype

```
bool Substrate::IsOpaqueRoughRefractionEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521193)

<a id="sym-1525187"></a>

## Substrate::IsAdvancedVisualizationEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 677 · prototype

```
bool Substrate::IsAdvancedVisualizationEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521194)

<a id="sym-1525188"></a>

## Substrate::IsAdvancedVisualizationEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 678 · prototype

```
bool Substrate::IsAdvancedVisualizationEnabled(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521195)

<a id="sym-1525189"></a>

## Substrate::IsMaterialLayeringSupportEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 679 · prototype

```
bool Substrate::IsMaterialLayeringSupportEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521196)

<a id="sym-1525190"></a>

## Substrate::IsHiddenMaterialAssetConversionEnabled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 681 · prototype

```
bool Substrate::IsHiddenMaterialAssetConversionEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521197)

<a id="sym-1525191"></a>

## Substrate::AreLightingPassesTiled

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 683 · prototype

```
bool Substrate::AreLightingPassesTiled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521198)

<a id="sym-1525192"></a>

## Substrate::UseTileSize16

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 684 · prototype

```
bool Substrate::UseTileSize16()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521199)

<a id="sym-1525193"></a>

## Substrate::GetRayTracingMaterialPayloadSizeInBytes

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 686 · prototype

```
uint32 Substrate::GetRayTracingMaterialPayloadSizeInBytes(bool bFullySimplifiedMaterial)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521176)

<a id="sym-1525194"></a>

## Substrate::GetBytePerPixel

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 688 · prototype

```
uint32 Substrate::GetBytePerPixel(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521170)

<a id="sym-1525195"></a>

## Substrate::GetClosurePerPixel

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 691 · prototype

```
uint32 Substrate::GetClosurePerPixel(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521172)

<a id="sym-1525196"></a>

## Substrate::GetClosurePerPixel

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 694 · prototype

```
uint32 Substrate::GetClosurePerPixel(EShaderPlatform InPlatform,uint8 InMaterialQualityLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521174)

<a id="sym-1525197"></a>

## Substrate::GetNormalQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 696 · prototype

```
uint32 Substrate::GetNormalQuality()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521175)

<a id="sym-1525198"></a>

## Substrate::GetSheenQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 699 · prototype

```
uint32 Substrate::GetSheenQuality()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521187)

<a id="sym-1525199"></a>

## Substrate::GetSheenQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 701 · prototype

```
uint32 Substrate::GetSheenQuality(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521188)

<a id="sym-1525200"></a>

## Substrate::GetShadingQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 703 · prototype

```
uint32 Substrate::GetShadingQuality()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521189)

<a id="sym-1525201"></a>

## Substrate::GetShadingQuality

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 704 · prototype

```
uint32 Substrate::GetShadingQuality(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521190)

<a id="sym-1525202"></a>

## GetLightFunctionAtlasFormat

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 708 · prototype

```
int32 GetLightFunctionAtlasFormat()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521159)

Комментарий исходника

```
Light function atlas settings
```

<a id="sym-1525203"></a>

## GetSingleLayerWaterUsesLightFunctionAtlas

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 710 · prototype

```
bool GetSingleLayerWaterUsesLightFunctionAtlas()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521160)

Комментарий исходника

```
Light function atlas project settings triggering shader compilation
```

<a id="sym-1525204"></a>

## GetTranslucentUsesLightFunctionAtlas

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 711 · prototype

```
bool GetTranslucentUsesLightFunctionAtlas()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521161)

<a id="sym-1525205"></a>

## GetTranslucentUsesLightRectLights

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 712 · prototype

```
bool GetTranslucentUsesLightRectLights()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521162)

<a id="sym-1525206"></a>

## GetTranslucentUsesLightIESProfiles

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 713 · prototype

```
bool GetTranslucentUsesLightIESProfiles()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521164)

<a id="sym-1525207"></a>

## GetTranslucentUsesShadowedLocalLights

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 714 · prototype

```
bool GetTranslucentUsesShadowedLocalLights()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521163)

<a id="sym-1525208"></a>

## GetHairStrandsUsesTriangleStrips

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 716 · prototype

```
bool GetHairStrandsUsesTriangleStrips()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521165)

<a id="sym-1525209"></a>

## GetHairStrandsLODMode

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 717 · prototype

```
uint32 GetHairStrandsLODMode()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521166)

<a id="sym-1525210"></a>

## CalculateGridZParams

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 721 · function

```
FVector CalculateGridZParams(float NearPlane,float FarPlane,float DepthDistributionScale,int32 GridSizeZ)
```

AST · строки 721–740

```
729 Объявляет — double NearOffset = .095 * 100;
731 Объявляет — double S = DepthDistributionScale;
733 Объявляет — double N = NearPlane + NearOffset;
734 Объявляет — double F = FarPlane;
736 Объявляет — double O = (F - N * FMath::Exp2(GridSizeZ / S)) / (F - N);
737 Объявляет — double B = (1 - O) / N;
739 Возвращает FVector(B, O, S)
```

<a id="sym-1525211"></a>

## EV100ToLuminance

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 744 · function

```
float EV100ToLuminance(float LuminanceMax,float EV100)
```

AST · строки 744–747

```
746 Возвращает LuminanceMax * FMath::Pow(2.0f, EV100)
```

<a id="sym-1525212"></a>

## EV100ToLuminance

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 749 · function

```
float EV100ToLuminance(float EV100)
```

Возвращает результат EV100ToLuminance с аргументами 1.0f, EV100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–753

```
752 Возвращает EV100ToLuminance(1.0f, EV100)
```

<a id="sym-1525213"></a>

## EV100ToLog2

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 755 · function

```
float EV100ToLog2(float LuminanceMax,float EV100)
```

AST · строки 755–758

```
757 Возвращает EV100 + FMath::Log2(LuminanceMax)
```

<a id="sym-1525214"></a>

## LuminanceToEV100

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 760 · function

```
float LuminanceToEV100(float LuminanceMax,float Luminance)
```

Возвращает результат FMath::Log2 с аргументами Luminance / LuminanceMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает FMath::Log2(Luminance / LuminanceMax)
```

<a id="sym-1525215"></a>

## LuminanceToEV100

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 765 · function

```
float LuminanceToEV100(float Luminance)
```

Возвращает результат FMath::Log2 с аргументами Luminance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–769

```
768 Возвращает FMath::Log2(Luminance)
```

<a id="sym-1525216"></a>

## Log2ToEV100

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 771 · function

```
float Log2ToEV100(float LuminanceMax,float Log2)
```

AST · строки 771–774

```
773 Возвращает Log2 - FMath::Log2(LuminanceMax)
```

<a id="sym-1525217"></a>

## HardwareVariableRateShadingSupportedByPlatform

Source/Runtime/RenderCore/Public/RenderUtils.h, строка 777 · prototype

```
bool HardwareVariableRateShadingSupportedByPlatform(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521208)

Комментарий исходника

```
Whether or not VRS is supported via r.VRS.Support and the current platform's DDPI
```

<a id="sym-1525218"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 104 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostOpaqueRender,class FPostOpaqueRenderParameters &)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostOpaqueRender,class FPostOpaqueRenderParameters &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1525219"></a>

## ICustomVisibilityQuery::Prepare

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 111 · prototype

```
bool ICustomVisibilityQuery::Prepare()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525220"></a>

## ICustomVisibilityQuery::IsVisible

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 114 · prototype

```
bool ICustomVisibilityQuery::IsVisible(int32 VisibilityId,const FBoxSphereBounds & Bounds)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525221"></a>

## ICustomVisibilityQuery::IsThreadsafe

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 117 · function

```
bool ICustomVisibilityQuery::IsThreadsafe()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-1525222"></a>

## ICustomCulling::CreateQuery

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 126 · prototype

```
ICustomVisibilityQuery * ICustomCulling::CreateQuery(const FSceneView & View)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525223"></a>

## FPixelInspectorRequest::FPixelInspectorRequest

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 135 · function

```
FPixelInspectorRequest::FPixelInspectorRequest()
```

AST · строки 135–147

```
137 Записывает в SourceViewportUV значение FVector2f(-1, -1)
138 Записывает в BufferIndex значение -1
139 Записывает в RenderingCommandSend значение false
140 Записывает в RequestComplete значение true
141 Записывает в ViewId значение -1
142 Записывает в GBufferPrecision значение 1
143 Записывает в AllowStaticLighting значение true
144 Записывает в FrameCountAfterRenderingCommandSend значение 0
145 Записывает в RequestTickSinceCreation значение 0
146 Записывает в PreExposure значение 1
```

<a id="sym-1525224"></a>

## FPixelInspectorRequest::SetRequestData

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 149 · function

```
void FPixelInspectorRequest::SetRequestData(FVector2f SrcViewportUV,int32 TargetBufferIndex,int32 ViewUniqueId,int32 GBufferFormat,bool StaticLightingEnable,float InPreExposure)
```

AST · строки 149–161

```
151 Записывает в SourceViewportUV значение SrcViewportUV
152 Записывает в BufferIndex значение TargetBufferIndex
153 Записывает в RenderingCommandSend значение false
154 Записывает в RequestComplete значение false
155 Записывает в ViewId значение ViewUniqueId
156 Записывает в GBufferPrecision значение GBufferFormat
157 Записывает в AllowStaticLighting значение StaticLightingEnable
158 Записывает в PreExposure значение InPreExposure
159 Записывает в FrameCountAfterRenderingCommandSend значение 0
160 Записывает в RequestTickSinceCreation значение 0
```

<a id="sym-1525225"></a>

## FPixelInspectorRequest::MarkSendToRendering

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 163 · function

```
void FPixelInspectorRequest::MarkSendToRendering()
```

Выполняет присваивание RenderingCommandSend из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в RenderingCommandSend значение true
```

<a id="sym-1525226"></a>

## FPixelInspectorRequest::~FPixelInspectorRequest

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 165 · prototype

```
FPixelInspectorRequest::~FPixelInspectorRequest()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525227"></a>

## IPersistentViewUniformBufferExtension::BeginFrame

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 184 · function

```
void IPersistentViewUniformBufferExtension::BeginFrame()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1525228"></a>

## IPersistentViewUniformBufferExtension::PrepareView

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 185 · function

```
void IPersistentViewUniformBufferExtension::PrepareView(const FSceneView * View)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1525229"></a>

## IPersistentViewUniformBufferExtension::BeginRenderView

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 186 · function

```
void IPersistentViewUniformBufferExtension::BeginRenderView(const FSceneView * View,bool bShouldWaitForJobs=true)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1525230"></a>

## IPersistentViewUniformBufferExtension::EndFrame

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 187 · function

```
void IPersistentViewUniformBufferExtension::EndFrame()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1525231"></a>

## IScenePrimitiveRenderingContext::~IScenePrimitiveRenderingContext

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 195 · prototype

```
IScenePrimitiveRenderingContext::~IScenePrimitiveRenderingContext()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525232"></a>

## IScenePrimitiveRenderingContext::GetSceneRenderer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 196 · prototype

```
ISceneRenderer * IScenePrimitiveRenderingContext::GetSceneRenderer()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525233"></a>

## FScenePrimitiveRenderingContextScopeHelper::FScenePrimitiveRenderingContextScopeHelper

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 201 · function

```
FScenePrimitiveRenderingContextScopeHelper::FScenePrimitiveRenderingContextScopeHelper(IScenePrimitiveRenderingContext * InScenePrimitiveRenderingContext)
```

AST · строки 201–204

```
202 Инициализирует — : ScenePrimitiveRenderingContext(InScenePrimitiveRenderingContext)
203 Пустое тело функции.
```

<a id="sym-1525234"></a>

## FScenePrimitiveRenderingContextScopeHelper::~FScenePrimitiveRenderingContextScopeHelper

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 206 · function

```
FScenePrimitiveRenderingContextScopeHelper::~FScenePrimitiveRenderingContextScopeHelper()
```

AST · строки 206–210

```
209 Операция — delete ScenePrimitiveRenderingContext
```

<a id="sym-1525235"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 215 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSceneRemovedEvent,FSceneInterface *)
```

Явное объявление · строки 215–215

```
Объявляет многоадресный делегат. Аргументы объявления — (FSceneRemovedEvent,FSceneInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1525236"></a>

## IRendererModule::BeginRenderingViewFamily

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 225 · prototype

```
void IRendererModule::BeginRenderingViewFamily(FCanvas * Canvas,FSceneViewFamily * ViewFamily)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525237"></a>

## IRendererModule::CreateAndInitSingleView

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 228 · prototype

```
void IRendererModule::CreateAndInitSingleView(FRHICommandListImmediate & RHICmdList,class FSceneViewFamily * ViewFamily,const struct FSceneViewInitOptions * ViewInitOptions)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525238"></a>

## IRendererModule::AllocateScene

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 235 · prototype

```
FSceneInterface * IRendererModule::AllocateScene(UWorld * World,bool bInRequiresHitProxies,bool bCreateFXSystem,ERHIFeatureLevel::Type InFeatureLevel)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525239"></a>

## IRendererModule::RemoveScene

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 237 · prototype

```
void IRendererModule::RemoveScene(FSceneInterface * Scene)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525240"></a>

## IRendererModule::GetSceneRemovedEvent

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 243 · prototype

```
FSceneRemovedEvent::RegistrationType & IRendererModule::GetSceneRemovedEvent()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525241"></a>

## IRendererModule::GetStateStreamManager

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 246 · prototype

```
IStateStreamManager * IRendererModule::GetStateStreamManager()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525242"></a>

## IRendererModule::DebugLogRenderProxies

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 247 · prototype

```
void IRendererModule::DebugLogRenderProxies(FName Type,uint32 Num)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525243"></a>

## IRendererModule::UpdateStaticDrawLists

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 251 · prototype

```
void IRendererModule::UpdateStaticDrawLists()
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525244"></a>

## IRendererModule::UpdateStaticDrawListsForMaterials

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 256 · prototype

```
void IRendererModule::UpdateStaticDrawListsForMaterials(const TArray<const FMaterial * > & Materials)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525245"></a>

## IRendererModule::AllocateViewState

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 259 · prototype

```
class:FSceneViewStateInterface * IRendererModule::AllocateViewState(ERHIFeatureLevel::Type FeatureLevel)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525246"></a>

## IRendererModule::AllocateViewState

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 260 · prototype

```
class:FSceneViewStateInterface * IRendererModule::AllocateViewState(ERHIFeatureLevel::Type FeatureLevel,FSceneViewStateInterface * ShareOriginTarget)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525247"></a>

## IRendererModule::GetNumDynamicLightsAffectingPrimitive

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 264 · prototype

```
uint32 IRendererModule::GetNumDynamicLightsAffectingPrimitive(const class FPrimitiveSceneInfo * PrimitiveSceneInfo,const class FLightCacheInterface * LCI)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525248"></a>

## IRendererModule::OnWorldCleanup

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 266 · prototype

```
void IRendererModule::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources,bool bWorldChanged)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525249"></a>

## IRendererModule::InitializeSystemTextures

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 268 · prototype

```
void IRendererModule::InitializeSystemTextures(FRHICommandListImmediate & RHICmdList)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525250"></a>

## IRendererModule::CreateSinglePrimitiveSceneUniformBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 272 · prototype

```
IRendererModule::CreateSinglePrimitiveSceneUniformBuffer(FRDGBuilder & GraphBuilder,const FPrimitiveSceneProxy * PrimitiveSceneProxy,ERHIFeatureLevel::Type FeatureLevel,FMeshBatch & Mesh)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525251"></a>

## IRendererModule::CreateSinglePrimitiveSceneUniformBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 273 · prototype

```
FSceneUniformBuffer * IRendererModule::CreateSinglePrimitiveSceneUniformBuffer(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FMeshBatch & Mesh)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525252"></a>

## IRendererModule::CreateSinglePrimitiveSceneUniformBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 274 · prototype

```
FSceneUniformBuffer * IRendererModule::CreateSinglePrimitiveSceneUniformBuffer(FRDGBuilder & GraphBuilder,const FViewInfo & SceneView,FMeshBatch & Mesh)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525253"></a>

## IRendererModule::CreateSinglePrimitiveUniformView

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 276 · prototype

```
TRDGUniformBufferRef<FBatchedPrimitiveParameters> IRendererModule::CreateSinglePrimitiveUniformView(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform,FMeshBatch & Mesh)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525254"></a>

## IRendererModule::CreateSinglePrimitiveUniformView

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 277 · prototype

```
TRDGUniformBufferRef<FBatchedPrimitiveParameters> IRendererModule::CreateSinglePrimitiveUniformView(FRDGBuilder & GraphBuilder,const FViewInfo & SceneView,FMeshBatch & Mesh)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525255"></a>

## IRendererModule::DrawTileMesh

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 280 · prototype

```
void IRendererModule::DrawTileMesh(FCanvasRenderContext & RenderContext,struct FMeshPassProcessorRenderState & DrawRenderState,const FSceneView & View,FMeshBatch & Mesh,bool bIsHitTesting,const class FHitProxyId & HitProxyId,bool bUse128bitRT=false)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525256"></a>

## IRendererModule::GetAllocatedScenes

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 282 · prototype

```
const TSet<FSceneInterface * > & IRendererModule::GetAllocatedScenes()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525257"></a>

## IRendererModule::DebugLogOnCrash

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 285 · prototype

```
void IRendererModule::DebugLogOnCrash()
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525258"></a>

## IRendererModule::GPUBenchmark

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 288 · prototype

```
void IRendererModule::GPUBenchmark(FSynthBenchmarkResults & InOut,float WorkScale=10.0f)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525259"></a>

## IRendererModule::ExecVisualizeTextureCmd

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 290 · prototype

```
void IRendererModule::ExecVisualizeTextureCmd(const FString & Cmd)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525260"></a>

## IRendererModule::UpdateMapNeedsLightingFullyRebuiltState

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 292 · prototype

```
void IRendererModule::UpdateMapNeedsLightingFullyRebuiltState(UWorld * World)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525261"></a>

## IRendererModule::DrawRectangle

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 309 · prototype

```
void IRendererModule::DrawRectangle(FRHICommandList & RHICmdList,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,const TShaderRefBase<FShader,FShaderMapPointerTable> & VertexShader,EDrawRectangleFlags Flags=EDRF_Default)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525262"></a>

## IRendererModule::RegisterCustomCullingImpl

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 326 · prototype

```
void IRendererModule::RegisterCustomCullingImpl(ICustomCulling * impl)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525263"></a>

## IRendererModule::UnregisterCustomCullingImpl

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 327 · prototype

```
void IRendererModule::UnregisterCustomCullingImpl(ICustomCulling * impl)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525264"></a>

## IRendererModule::RegisterPostOpaqueRenderDelegate

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 329 · prototype

```
FDelegateHandle IRendererModule::RegisterPostOpaqueRenderDelegate(const FPostOpaqueRenderDelegate & PostOpaqueRenderDelegate)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525265"></a>

## IRendererModule::RemovePostOpaqueRenderDelegate

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 330 · prototype

```
void IRendererModule::RemovePostOpaqueRenderDelegate(FDelegateHandle PostOpaqueRenderDelegate)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525266"></a>

## IRendererModule::RegisterOverlayRenderDelegate

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 331 · prototype

```
FDelegateHandle IRendererModule::RegisterOverlayRenderDelegate(const FPostOpaqueRenderDelegate & OverlayRenderDelegate)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525267"></a>

## IRendererModule::RemoveOverlayRenderDelegate

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 332 · prototype

```
void IRendererModule::RemoveOverlayRenderDelegate(FDelegateHandle OverlayRenderDelegate)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525268"></a>

## IRendererModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 335 · prototype

```
IRendererModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnResolvedSceneColor,FRDGBuilder &,const FSceneTextures &)
```

Явное объявление · строки 335–335

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnResolvedSceneColor,FRDGBuilder &,const FSceneTextures &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1525269"></a>

## IRendererModule::GetResolvedSceneColorCallbacks

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 338 · prototype

```
FOnResolvedSceneColor & IRendererModule::GetResolvedSceneColorCallbacks()
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525270"></a>

## IRendererModule::PostRenderAllViewports

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 340 · prototype

```
void IRendererModule::PostRenderAllViewports()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525271"></a>

## IRendererModule::PerFrameCleanupIfSkipRenderer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 343 · prototype

```
void IRendererModule::PerFrameCleanupIfSkipRenderer()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525272"></a>

## IRendererModule::GetMaterialCacheTagProvider

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 346 · prototype

```
class:IMaterialCacheTagProvider * IRendererModule::GetMaterialCacheTagProvider()
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525273"></a>

## IRendererModule::GetMaterialCacheVirtualTextureAllocator

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 349 · prototype

```
class:IMaterialCacheVirtualTextureAllocator * IRendererModule::GetMaterialCacheVirtualTextureAllocator()
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525274"></a>

## IRendererModule::AllocateVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 351 · prototype

```
IAllocatedVirtualTexture * IRendererModule::AllocateVirtualTexture(FRHICommandListBase & RHICmdList,const FAllocatedVTDescription & Desc)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525275"></a>

## IRendererModule::AllocateVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 352 · prototype

```
IAllocatedVirtualTexture * IRendererModule::AllocateVirtualTexture(const FAllocatedVTDescription & Desc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520328)

<a id="sym-1525276"></a>

## IRendererModule::DestroyVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 354 · prototype

```
void IRendererModule::DestroyVirtualTexture(IAllocatedVirtualTexture * AllocatedVT)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525277"></a>

## IRendererModule::AllocateAdaptiveVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 356 · prototype

```
IAdaptiveVirtualTexture * IRendererModule::AllocateAdaptiveVirtualTexture(FRHICommandListBase & RHICmdList,const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525278"></a>

## IRendererModule::AllocateAdaptiveVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 357 · prototype

```
IAdaptiveVirtualTexture * IRendererModule::AllocateAdaptiveVirtualTexture(const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520329)

<a id="sym-1525279"></a>

## IRendererModule::DestroyAdaptiveVirtualTexture

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 358 · prototype

```
void IRendererModule::DestroyAdaptiveVirtualTexture(IAdaptiveVirtualTexture * AdaptiveVT)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525280"></a>

## IRendererModule::RegisterVirtualTextureProducer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 360 · prototype

```
FVirtualTextureProducerHandle IRendererModule::RegisterVirtualTextureProducer(FRHICommandListBase & RHICmdList,const FVTProducerDescription & Desc,IVirtualTexture * Producer)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525281"></a>

## IRendererModule::RegisterVirtualTextureProducer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 361 · prototype

```
FVirtualTextureProducerHandle IRendererModule::RegisterVirtualTextureProducer(const FVTProducerDescription & Desc,IVirtualTexture * Producer)
```

[Разбор связанной реализации](symbols-1521.md#sym-1520327)

<a id="sym-1525282"></a>

## IRendererModule::ReleaseVirtualTextureProducer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 363 · prototype

```
void IRendererModule::ReleaseVirtualTextureProducer(const FVirtualTextureProducerHandle & Handle)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525283"></a>

## IRendererModule::AddVirtualTextureProducerDestroyedCallback

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 364 · prototype

```
void IRendererModule::AddVirtualTextureProducerDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525284"></a>

## IRendererModule::RemoveAllVirtualTextureProducerDestroyedCallbacks

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 365 · prototype

```
uint32 IRendererModule::RemoveAllVirtualTextureProducerDestroyedCallbacks(const void * Baton)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525285"></a>

## IRendererModule::ReleaseVirtualTexturePendingResources

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 366 · prototype

```
void IRendererModule::ReleaseVirtualTexturePendingResources()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525286"></a>

## IRendererModule::FindProducer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 368 · prototype

```
IVirtualTexture * IRendererModule::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525287"></a>

## IRendererModule::RequestVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 370 · prototype

```
void IRendererModule::RequestVirtualTextureTiles(const FVector2D & InScreenSpaceSize,int32 InMipLevel)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525288"></a>

## IRendererModule::RequestVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 371 · prototype

```
void IRendererModule::RequestVirtualTextureTiles(const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InScreenSpaceSize,ERHIFeatureLevel::Type InFeatureLevel)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525289"></a>

## IRendererModule::RequestVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 384 · prototype

```
void IRendererModule::RequestVirtualTextureTiles(IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525290"></a>

## IRendererModule::LoadPendingVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 387 · prototype

```
void IRendererModule::LoadPendingVirtualTextureTiles(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525291"></a>

## IRendererModule::LockVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 395 · prototype

```
void IRendererModule::LockVirtualTextureTiles(FVirtualTextureProducerHandle ProducerHandle,int32 InMipLevel)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525292"></a>

## IRendererModule::SetVirtualTextureRequestRecordBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 398 · prototype

```
void IRendererModule::SetVirtualTextureRequestRecordBuffer(uint64 Handle)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525293"></a>

## IRendererModule::GetVirtualTextureRequestRecordBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 400 · prototype

```
uint64 IRendererModule::GetVirtualTextureRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525294"></a>

## IRendererModule::PackVirtualTextureRequestsToStream

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 402 · prototype

```
void IRendererModule::PackVirtualTextureRequestsToStream(TMap<uint64,uint32> const & InPageRequests,TArray<uint32> & OutRequestStream)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525295"></a>

## IRendererModule::RequestVirtualTextureTiles

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 404 · prototype

```
void IRendererModule::RequestVirtualTextureTiles(TArray<uint32> && InRequestStream,FIntPoint const & InCaptureResolution=FIntPoint::ZeroValue)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525296"></a>

## IRendererModule::FlushVirtualTextureCache

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 407 · prototype

```
void IRendererModule::FlushVirtualTextureCache()
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525297"></a>

## IRendererModule::FlushVirtualTextureCache

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 409 · prototype

```
void IRendererModule::FlushVirtualTextureCache(IAllocatedVirtualTexture * AllocatedVT,const FVector2f & InUV0,const FVector2f & InUV1)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525298"></a>

## IRendererModule::SyncVirtualTextureUpdates

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 412 · prototype

```
void IRendererModule::SyncVirtualTextureUpdates(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525299"></a>

## IRendererModule::SetNaniteRequestRecordBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 415 · prototype

```
void IRendererModule::SetNaniteRequestRecordBuffer(uint64 Handle)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525300"></a>

## IRendererModule::GetNaniteRequestRecordBuffer

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 417 · prototype

```
uint64 IRendererModule::GetNaniteRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525301"></a>

## IRendererModule::PackNaniteRequestsToStream

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 419 · prototype

```
void IRendererModule::PackNaniteRequestsToStream(TMap<uint64,uint32> const & InPageRequests,TArray<uint32> & OutRequestStream)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525302"></a>

## IRendererModule::RequestNanitePages

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 421 · prototype

```
void IRendererModule::RequestNanitePages(TArray<uint32> && InRequestStream)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525303"></a>

## IRendererModule::PrefetchNaniteResource

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 424 · prototype

```
void IRendererModule::PrefetchNaniteResource(const Nanite::FResources * Resource,uint32 NumFramesUntilRender)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525304"></a>

## IRendererModule::RegisterPersistentViewUniformBufferExtension

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 426 · prototype

```
void IRendererModule::RegisterPersistentViewUniformBufferExtension(IPersistentViewUniformBufferExtension * Extension)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525305"></a>

## IRendererModule::BeginScenePrimitiveRendering

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 434 · prototype

```
IScenePrimitiveRenderingContext * IRendererModule::BeginScenePrimitiveRendering(FRDGBuilder & GraphBuilder,FSceneViewFamily * ViewFamily,EBeginScenePrimitiveRenderingFlags BeginScenePrimitiveRenderingFlags=EBeginScenePrimitiveRenderingFlags::All)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525306"></a>

## IRendererModule::BeginScenePrimitiveRendering

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 435 · prototype

```
IScenePrimitiveRenderingContext * IRendererModule::BeginScenePrimitiveRendering(FRDGBuilder & GraphBuilder,FSceneInterface & Scene,EBeginScenePrimitiveRenderingFlags BeginScenePrimitiveRenderingFlags=EBeginScenePrimitiveRenderingFlags::All)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525307"></a>

## IRendererModule::InvalidatePathTracedOutput

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 438 · prototype

```
void IRendererModule::InvalidatePathTracedOutput(PathTracing::EInvalidateReason InvalidateReason=PathTracing::EInvalidateReason::Uncategorized)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525308"></a>

## IRendererModule::BeginRenderingViewFamilies

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 441 · prototype

```
void IRendererModule::BeginRenderingViewFamilies(FCanvas * Canvas,TConstArrayView<FSceneViewFamily * > ViewFamilies)
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525309"></a>

## IRendererModule::ResetSceneTextureExtentHistory

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 446 · prototype

```
void IRendererModule::ResetSceneTextureExtentHistory()
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525310"></a>

## IRendererModule::GetPreviousViewMatrices

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 448 · prototype

```
const FViewMatrices & IRendererModule::GetPreviousViewMatrices(const FSceneView & View)
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525311"></a>

## IRendererModule::GetGlobalDistanceFieldParameterData

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 449 · prototype

```
const FGlobalDistanceFieldParameterData * IRendererModule::GetGlobalDistanceFieldParameterData(const FSceneView & View)
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525312"></a>

## IRendererModule::RequestStaticMeshUpdate

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 450 · prototype

```
void IRendererModule::RequestStaticMeshUpdate(FPrimitiveSceneInfo * Info)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525313"></a>

## IRendererModule::AddMeshBatchToGPUScene

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 451 · prototype

```
void IRendererModule::AddMeshBatchToGPUScene(FGPUScenePrimitiveCollector * Collector,FMeshBatch & MeshBatch)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525314"></a>

## IRendererModule::CreateSceneRenderBuilder

Source/Runtime/RenderCore/Public/RendererInterface.h, строка 453 · prototype

```
TUniquePtr<ISceneRenderBuilder> IRendererModule::CreateSceneRenderBuilder(FSceneInterface * Scene)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525315"></a>

## FFrameEndSync::Sync

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 56 · prototype

```
void FFrameEndSync::Sync(EFlushMode FlushMode)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521363)

Комментарий исходника

```
Syncs the game thread based on progress throughout the rendering pipeline.
```

<a id="sym-1525316"></a>

## CheckNotBlockedOnRenderThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 75 · function

```
void CheckNotBlockedOnRenderThread()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1525317"></a>

## CheckNotBlockedOnRenderThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 81 · function

```
void CheckNotBlockedOnRenderThread()
```

AST · строки 81–81

```
81 Вызывает ensure(!GMainThreadBlockedOnRenderThread.Load(EMemoryOrder::Relaxed) || !IsInGameThread())
```

<a id="sym-1525318"></a>

## InitRenderingThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 86 · prototype

```
void InitRenderingThread()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521260)

Комментарий исходника

```
Called during engine init to setup the rendering thread.
```

<a id="sym-1525319"></a>

## ShutdownRenderingThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 89 · prototype

```
void ShutdownRenderingThread()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521262)

Комментарий исходника

```
Called during engine shutdown to stop the rendering thread.
```

<a id="sym-1525320"></a>

## LatchRenderThreadConfiguration

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 92 · prototype

```
void LatchRenderThreadConfiguration()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521258)

Комментарий исходника

```
Called once per frame by the game thread to latch the latest render thread config.
```

<a id="sym-1525321"></a>

## CheckRenderingThreadHealth

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 98 · prototype

```
void CheckRenderingThreadHealth()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521264)

Комментарий исходника

```
Checks if the rendering thread is healthy and running.
If it has crashed, UE_LOG is called with the exception information.
```

<a id="sym-1525322"></a>

## IsRenderingThreadHealthy

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 101 · prototype

```
bool IsRenderingThreadHealthy()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521265)

Комментарий исходника

```
Checks if the rendering thread is healthy and running, without crashing
```

<a id="sym-1525323"></a>

## AdvanceRenderingThreadStatsGT

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 106 · prototype

```
void AdvanceRenderingThreadStatsGT(bool bDiscardCallstack,int64 StatsFrame,int32 DisableChangeTagStartFrame)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521225)

Комментарий исходника

```
Advances stats for the rendering thread. Called from the game thread.
```

<a id="sym-1525324"></a>

## FlushRenderingCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 111 · prototype

```
void FlushRenderingCommands()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521285)

Комментарий исходника

```
Waits for the rendering thread to finish executing all pending rendering commands.  Should only be used from the game thread.
```

<a id="sym-1525325"></a>

## StartRenderCommandFenceBundler

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 113 · prototype

```
void StartRenderCommandFenceBundler()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521266)

<a id="sym-1525326"></a>

## StopRenderCommandFenceBundler

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 114 · prototype

```
void StopRenderCommandFenceBundler()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521269)

<a id="sym-1525327"></a>

## FCoreRenderDelegates::DECLARE_MULTICAST_DELEGATE

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 119 · prototype

```
FCoreRenderDelegates::DECLARE_MULTICAST_DELEGATE(FOnFlushRenderingCommandsStart)
```

Явное объявление · строки 119–119

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFlushRenderingCommandsStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1525328"></a>

## FCoreRenderDelegates::DECLARE_MULTICAST_DELEGATE

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 122 · prototype

```
FCoreRenderDelegates::DECLARE_MULTICAST_DELEGATE(FOnFlushRenderingCommandsEnd)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFlushRenderingCommandsEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1525329"></a>

## GetImmediateCommandList_ForRenderCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 136 · prototype

```
class:FRHICommandListImmediate & GetImmediateCommandList_ForRenderCommand()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521287)

Комментарий исходника

```

Macros for using render commands.

ideally this would be inline, however that changes the module dependency situation
```

<a id="sym-1525330"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 173 · prototype

```
ENUM_CLASS_FLAGS(ERenderCommandPipeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1525331"></a>

## UE::RenderCommandPipe::Initialize

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 189 · prototype

```
void UE::RenderCommandPipe::Initialize()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521339)

Комментарий исходника

```
[Game Thread] Initializes all statically initialized render command pipes.
```

<a id="sym-1525332"></a>

## UE::RenderCommandPipe::IsRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 192 · prototype

```
bool UE::RenderCommandPipe::IsRecording()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521340)

Комментарий исходника

```
[Game Thread (Parallel)] Returns whether any render command pipes are currently recording on the game thread timeline.
```

<a id="sym-1525333"></a>

## UE::RenderCommandPipe::IsReplaying

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 195 · prototype

```
bool UE::RenderCommandPipe::IsReplaying()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521341)

Комментарий исходника

```
[Render Thread (Parallel)] Returns whether any render command pipes are currently replaying commands on the render thread timeline.
```

<a id="sym-1525334"></a>

## UE::RenderCommandPipe::IsReplaying

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 198 · prototype

```
bool UE::RenderCommandPipe::IsReplaying(const FRenderCommandPipe & Pipe)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521342)

Комментарий исходника

```
[Render Thread (Parallel)] Returns whether the specific render command pipe is replaying.
```

<a id="sym-1525335"></a>

## UE::RenderCommandPipe::StartRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 201 · prototype

```
void UE::RenderCommandPipe::StartRecording()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521343)

Комментарий исходника

```
[Game Thread] Starts recording render commands into pipes. Returns whether the operation succeeded.
```

<a id="sym-1525336"></a>

## UE::RenderCommandPipe::StartRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 202 · prototype

```
void UE::RenderCommandPipe::StartRecording(const FRenderCommandPipeBitArray & PipeBits)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521344)

<a id="sym-1525337"></a>

## UE::RenderCommandPipe::StopRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 205 · prototype

```
FRenderCommandPipeBitArray UE::RenderCommandPipe::StopRecording()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521345)

Комментарий исходника

```
[Game Thread] Stops recording commands into pipes and syncs all remaining pipe work to the render thread. Returns whether the operation succeeded.
```

<a id="sym-1525338"></a>

## UE::RenderCommandPipe::StopRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 206 · prototype

```
FRenderCommandPipeBitArray UE::RenderCommandPipe::StopRecording(TConstArrayView<FRenderCommandPipe * > Pipes)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521346)

<a id="sym-1525339"></a>

## UE::RenderCommandPipe::GetPipes

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 209 · prototype

```
TConstArrayView<FRenderCommandPipe * > UE::RenderCommandPipe::GetPipes()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521347)

Комментарий исходника

```
Returns the list of all registered pipes.
```

<a id="sym-1525340"></a>

## UE::RenderCommandPipe::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 212 · prototype

```
UE::RenderCommandPipe::DECLARE_MULTICAST_DELEGATE_OneParam(FStopRecordingDelegate,const FRenderCommandPipeBitArray &)
```

Явное объявление · строки 212–212

```
Объявляет многоадресный делегат. Аргументы объявления — (FStopRecordingDelegate,const FRenderCommandPipeBitArray &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1525341"></a>

## UE::RenderCommandPipe::GetStopRecordingDelegate

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 213 · prototype

```
FStopRecordingDelegate & UE::RenderCommandPipe::GetStopRecordingDelegate()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521348)

<a id="sym-1525342"></a>

## UE::RenderCommandPipe::FSyncScope::FSyncScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 219 · prototype

```
UE_API UE::RenderCommandPipe::FSyncScope::FSyncScope()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521349)

<a id="sym-1525343"></a>

## UE::RenderCommandPipe::FSyncScope::FSyncScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 220 · prototype

```
UE_API UE::RenderCommandPipe::FSyncScope::FSyncScope(TConstArrayView<FRenderCommandPipe * > Pipes)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521350)

<a id="sym-1525344"></a>

## UE::RenderCommandPipe::FSyncScope::~FSyncScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 221 · prototype

```
UE_API UE::RenderCommandPipe::FSyncScope::~FSyncScope()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521351)

<a id="sym-1525345"></a>

## UE::RenderCommandPipe::FCommandList::FCommand::~FCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 238 · prototype

```
UE::RenderCommandPipe::FCommandList::FCommand::~FCommand()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525346"></a>

## UE::RenderCommandPipe::FCommandList::FCommand::FCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 240 · function

```
UE::RenderCommandPipe::FCommandList::FCommand::FCommand(ECommandType InType)
```

AST · строки 240–242

```
241 Инициализирует — : Type(InType)
242 Пустое тело функции.
```

<a id="sym-1525347"></a>

## UE::RenderCommandPipe::FCommandList::FExecuteFunctionCommand::FExecuteFunctionCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 252 · function

```
UE::RenderCommandPipe::FCommandList::FExecuteFunctionCommand::FExecuteFunctionCommand(FRenderCommandFunctionVariant && InFunction,const FRenderCommandTag & InTag)
```

AST · строки 252–258

```
253 Инициализирует — : FCommand(ECommandType::ExecuteFunction) , Tag(InTag) , Function(MoveTemp(InFunction))
257 Вызывает CaptureInheritedContext()
```

<a id="sym-1525348"></a>

## UE::RenderCommandPipe::FCommandList::FExecuteCommandListCommand::FExecuteCommandListCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 266 · function

```
UE::RenderCommandPipe::FCommandList::FExecuteCommandListCommand::FExecuteCommandListCommand(FCommandList * InCommandList)
```

AST · строки 266–269

```
267 Инициализирует — : FCommand(ECommandType::ExecuteCommandList) , CommandList(InCommandList)
269 Пустое тело функции.
```

<a id="sym-1525349"></a>

## UE::RenderCommandPipe::FCommandList::FCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 275 · function

```
UE::RenderCommandPipe::FCommandList::FCommandList(FMemStackBase & InAllocator)
```

AST · строки 275–277

```
276 Инициализирует — : Allocator(InAllocator)
277 Пустое тело функции.
```

<a id="sym-1525350"></a>

## UE::RenderCommandPipe::FCommandList::FCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 280 · function

```
UE::RenderCommandPipe::FCommandList::FCommandList(FMemStackBase & InAllocator,FCommandList & CommandListToConsume)
```

AST · строки 280–291

```
281 Инициализирует — : Allocator(InAllocator)
283 Записывает в Allocator значение MoveTemp(CommandListToConsume.Allocator)
284 Записывает в Commands значение CommandListToConsume.Commands
285 Записывает в CommandListToConsume.Commands значение {}
287 Ветка препроцессора — #if DO_CHECK
288   Записывает в bClosed значение CommandListToConsume.bClosed
289   Записывает в CommandListToConsume.bClosed значение false
```

<a id="sym-1525351"></a>

## UE::RenderCommandPipe::FCommandList::~FCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 293 · function

```
UE::RenderCommandPipe::FCommandList::~FCommandList()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает Release()
```

<a id="sym-1525352"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 299 · function

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FunctionType && Function)
```

AST · строки 299–302

```
301 Возвращает Enqueue<RenderCommandTag>(FRenderCommandFunctionVariant(TInPlaceType<FunctionType>(), MoveTemp(Function)))
```

<a id="sym-1525353"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 305 · function

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FRenderCommandFunctionVariant && Function)
```

AST · строки 305–308

```
307 Возвращает Enqueue(MoveTemp(Function), RenderCommandTag::Get())
```

<a id="sym-1525354"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 310 · prototype

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FRenderCommandFunctionVariant && Function,const FRenderCommandTag & Tag)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521296)

<a id="sym-1525355"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 312 · prototype

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521297)

<a id="sym-1525356"></a>

## UE::RenderCommandPipe::FCommandList::Close

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 314 · function

```
void UE::RenderCommandPipe::FCommandList::Close()
```

AST · строки 314–319

```
316 Ветка препроцессора — #if DO_CHECK
317   Записывает в bClosed значение true
```

<a id="sym-1525357"></a>

## UE::RenderCommandPipe::FCommandList::ConsumeCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 322 · function

```
void UE::RenderCommandPipe::FCommandList::ConsumeCommands(const LambdaType & Lambda)
```

AST · строки 322–351

```
324 Ветка препроцессора — #if DO_CHECK
325   Вызывает check(bClosed)
328 Цикл — for (FCommand* Command = Commands.Head; Command; Command = Command->Next)
330   Если (Command->Type == ECommandType::ExecuteFunction)
332     Объявляет — FExecuteFunctionCommand* FunctionCommand = static_cast<FExecuteFunctionCommand*>(Command);
334     Объявляет — UE::FInheritedContextScope InheritedContextScope = FunctionCommand->RestoreInheritedContext();
335     Вызывает Lambda(MoveTemp(FunctionCommand->Function), FunctionCommand->Tag)
337     Вызывает FunctionCommand->~FExecuteFunctionCommand()
339   Иначе
341     Вызывает check(Command->Type == ECommandType::ExecuteCommandList)
342     Объявляет — FExecuteCommandListCommand* CommandListCommand = static_cast<FExecuteCommandListCommand*>(Command);
343     Вызывает CommandListCommand->CommandList->ConsumeCommands(Lambda)
344     Вызывает CommandListCommand->~FExecuteCommandListCommand()
347 Записывает в Commands значение {}
348 Ветка препроцессора — #if DO_CHECK
349   Записывает в bClosed значение false
```

<a id="sym-1525358"></a>

## UE::RenderCommandPipe::FCommandList::NumCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 353 · function

```
int32 UE::RenderCommandPipe::FCommandList::NumCommands() const
```

AST · строки 353–356

```
355 Возвращает Commands.Num
```

<a id="sym-1525359"></a>

## UE::RenderCommandPipe::FCommandList::IsEmpty

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 358 · function

```
bool UE::RenderCommandPipe::FCommandList::IsEmpty() const
```

Возвращает результат применения оператора ! к Commands.Head.

AST · строки 358–361

```
360 Возвращает !Commands.Head
```

<a id="sym-1525360"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 364 · prototype

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FCommand * Command)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521298)

<a id="sym-1525361"></a>

## UE::RenderCommandPipe::FCommandList::AllocNoDestruct

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 367 · function

```
T * UE::RenderCommandPipe::FCommandList::AllocNoDestruct(TArgs &&...Args)
```

AST · строки 367–370

```
369 Возвращает new (Allocator) T(Forward<TArgs&&>(Args)...)
```

<a id="sym-1525362"></a>

## UE::RenderCommandPipe::FCommandList::Release

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 372 · prototype

```
void UE::RenderCommandPipe::FCommandList::Release()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521299)

<a id="sym-1525363"></a>

## FRenderCommandPipeBase::~FRenderCommandPipeBase

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 397 · function

```
FRenderCommandPipeBase::~FRenderCommandPipeBase()
```

AST · строки 397–400

```
399 Операция — delete Context
```

<a id="sym-1525364"></a>

## FRenderCommandPipeBase::ResetContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 403 · function

```
void FRenderCommandPipeBase::ResetContext()
```

AST · строки 403–414

```
409 Если (!Context->CommandList.IsEmpty())
411   Записывает в Context->bDeleteAfterExecute значение true
412   Записывает в Context значение new FContext()
```

<a id="sym-1525365"></a>

## FRenderCommandPipeBase::FContext::FContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 418 · function

```
FRenderCommandPipeBase::FContext::FContext()
```

AST · строки 418–421

```
419 Инициализирует — : Allocator(FMemStackBase::EPageSize::Large) , CommandList(Allocator)
421 Пустое тело функции.
```

<a id="sym-1525366"></a>

## FRenderCommandPipeBase::FContext::FContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 423 · function

```
FRenderCommandPipeBase::FContext::FContext(FContext && Other)
```

AST · строки 423–426

```
424 Инициализирует — : CommandList(Allocator, Other.CommandList) , bDeleteAfterExecute(Other.bDeleteAfterExecute)
426 Пустое тело функции.
```

<a id="sym-1525367"></a>

## FRenderThreadCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 439 · prototype

```
void FRenderThreadCommandPipe::ExecuteCommands(FRenderCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521325)

<a id="sym-1525368"></a>

## FRenderThreadCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 440 · prototype

```
void FRenderThreadCommandPipe::ExecuteCommands(UE::RenderCommandPipe::FCommandList & CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521323)

<a id="sym-1525369"></a>

## FRenderThreadCommandPipe::FRenderCommandTaskBase::GetDesiredThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 445 · function

```
ENamedThreads::Type FRenderThreadCommandPipe::FRenderCommandTaskBase::GetDesiredThread()
```

AST · строки 445–449

```
447 Вызывает check(!GIsThreadedRendering || ENamedThreads::GetRenderThread() != ENamedThreads::GameThread)
448 Возвращает ENamedThreads::GetRenderThread()
```

<a id="sym-1525370"></a>

## FRenderThreadCommandPipe::FRenderCommandTaskBase::GetSubsequentsMode

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 451 · function

```
ESubsequentsMode::Type FRenderThreadCommandPipe::FRenderCommandTaskBase::GetSubsequentsMode()
```

AST · строки 451–454

```
453 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-1525371"></a>

## FRenderThreadCommandPipe::TRenderCommandTask::TRenderCommandTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 461 · function

```
FRenderThreadCommandPipe::TRenderCommandTask::TRenderCommandTask(LambdaType && InLambda,const FRenderCommandTag & InTag)
```

AST · строки 461–464

```
462 Инициализирует — : Tag(InTag) , Lambda(Forward<LambdaType>(InLambda))
464 Пустое тело функции.
```

<a id="sym-1525372"></a>

## FRenderThreadCommandPipe::TRenderCommandTask::DoTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 466 · function

```
void FRenderThreadCommandPipe::TRenderCommandTask::DoTask(ENamedThreads::Type,const FGraphEventRef &)
```

AST · строки 466–470

```
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR(Tag.GetName(), RenderCommandsChannel)
469 Вызывает Lambda(GetImmediateCommandList_ForRenderCommand())
```

<a id="sym-1525373"></a>

## FRenderThreadCommandPipe::TRenderCommandTask::GetStatId

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 472 · function

```
TStatId FRenderThreadCommandPipe::TRenderCommandTask::GetStatId() const
```

Возвращает результат Tag.GetStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает Tag.GetStatId()
```

<a id="sym-1525374"></a>

## FRenderThreadCommandPipe::FRenderCommandListTask::FRenderCommandListTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 485 · function

```
FRenderThreadCommandPipe::FRenderCommandListTask::FRenderCommandListTask(FRenderCommandList * InCommandList)
```

AST · строки 485–487

```
486 Инициализирует — : CommandList(InCommandList)
487 Пустое тело функции.
```

<a id="sym-1525375"></a>

## FRenderThreadCommandPipe::FRenderCommandListTask::DoTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 489 · function

```
void FRenderThreadCommandPipe::FRenderCommandListTask::DoTask(ENamedThreads::Type,const FGraphEventRef &)
```

Передаёт управление FRenderThreadCommandPipe::ExecuteCommands с аргументами CommandList. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает FRenderThreadCommandPipe::ExecuteCommands(CommandList)
```

<a id="sym-1525376"></a>

## FRenderThreadCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 500 · function

```
void FRenderThreadCommandPipe::Enqueue(LambdaType && Lambda)
```

AST · строки 500–527

```
502 Объявляет — const FRenderCommandTag& Tag = RenderCommandTag::Get();
504 Если (!IsInRenderingThread() && ShouldExecuteOnRenderThread())
506   Вызывает CheckNotBlockedOnRenderThread()
508   Если (GRenderCommandPipeMode != ERenderCommandPipeMode::None)
510     Вызывает Instance.EnqueueAndLaunch(MoveTemp(Lambda), Tag)
512   Иначе
514     Вызывает TGraphTask<TRenderCommandTask<LambdaType>>::CreateTask().ConstructAndDispatchWhenReady(MoveTemp(Lambda), Tag)
517 Иначе
517   Если (Tag.GetStatId().IsValidStat())
519     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_USE_ON_CHANNEL(Tag.GetSpecId(), Tag.GetName(), EventScope, RenderCommandsChannel, !GCycleStatsShouldEmitNamedEvents)
520     Объявляет — FScopeCycleCounter CycleScope(Tag.GetStatId());
521     Вызывает Lambda(GetImmediateCommandList_ForRenderCommand())
523   Иначе
525     Вызывает Lambda(GetImmediateCommandList_ForRenderCommand())
```

<a id="sym-1525377"></a>

## FRenderThreadCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 529 · function

```
void FRenderThreadCommandPipe::Enqueue(FRenderCommandList * CommandList)
```

AST · строки 529–551

```
531 Если (CommandList)
533   Если (!IsInRenderingThread() && ShouldExecuteOnRenderThread())
535     Вызывает CheckNotBlockedOnRenderThread()
537     Если (GRenderCommandPipeMode != ERenderCommandPipeMode::None)
539       Вызывает Instance.EnqueueAndLaunch(CommandList)
541     Иначе
543       Вызывает TGraphTask<FRenderCommandListTask>::CreateTask().ConstructAndDispatchWhenReady(CommandList)
546   Иначе
548     Вызывает ExecuteCommands(CommandList)
```

<a id="sym-1525378"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 556 · prototype

```
void FRenderThreadCommandPipe::EnqueueAndLaunch(FRenderCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521319)

<a id="sym-1525379"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 557 · prototype

```
void FRenderThreadCommandPipe::EnqueueAndLaunch(TUniqueFunction<void (FRHICommandListImmediate &)> && Function,const FRenderCommandTag & Tag)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521321)

<a id="sym-1525380"></a>

## FRenderThreadCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 558 · prototype

```
void FRenderThreadCommandPipe::Enqueue(TUniqueFunction<void (FRHICommandListImmediate &)> && Function,const FRenderCommandTag & Tag)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1872](symbols-1522.md#sym-1521316)

<a id="sym-1525381"></a>

## FRenderCommandPipe::FRenderCommandPipe

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 567 · prototype

```
FRenderCommandPipe::FRenderCommandPipe(const TCHAR * Name,ERenderCommandPipeFlags Flags,const TCHAR * CVarName,const TCHAR * CVarDescription)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521353)

<a id="sym-1525382"></a>

## FRenderCommandPipe::GetName

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 569 · function

```
const TCHAR * FRenderCommandPipe::GetName() const
```

AST · строки 569–572

```
571 Возвращает Name
```

<a id="sym-1525383"></a>

## FRenderCommandPipe::IsValid

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 574 · function

```
bool FRenderCommandPipe::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 574–577

```
576 Возвращает Index != INDEX_NONE
```

<a id="sym-1525384"></a>

## FRenderCommandPipe::GetIndex

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 579 · function

```
int32 FRenderCommandPipe::GetIndex() const
```

AST · строки 579–583

```
581 Вызывает check(IsValid())
582 Возвращает Index
```

<a id="sym-1525385"></a>

## FRenderCommandPipe::IsReplaying

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 585 · function

```
bool FRenderCommandPipe::IsReplaying() const
```

AST · строки 585–589

```
587 Вызывает ensure(IsInParallelRenderingThread())
588 Возвращает bReplaying
```

<a id="sym-1525386"></a>

## FRenderCommandPipe::IsRecording

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 591 · function

```
bool FRenderCommandPipe::IsRecording() const
```

AST · строки 591–594

```
593 Возвращает bRecording
```

<a id="sym-1525387"></a>

## FRenderCommandPipe::IsEmpty

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 596 · function

```
bool FRenderCommandPipe::IsEmpty() const
```

AST · строки 596–599

```
598 Возвращает NumInFlightCommands.load(std::memory_order_relaxed) == 0 && NumInFlightCommandLists.load(std::memory_order_relaxed) == 0
```

<a id="sym-1525388"></a>

## FRenderCommandPipe::SetEnabled

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 601 · function

```
void FRenderCommandPipe::SetEnabled(bool bInIsEnabled)
```

AST · строки 601–605

```
603 Вызывает check(IsInGameThread())
604 Записывает в bEnabled значение bInIsEnabled
```

<a id="sym-1525389"></a>

## FRenderCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 609 · function

```
bool FRenderCommandPipe::Enqueue(FRenderCommandList * RenderCommandList)
```

AST · строки 609–624

```
611 Если (RenderCommandList)
613   Объявляет — UE::TScopeLock Lock(Mutex);
615   Вызывает checkf(!UE::RenderCommandPipe::IsReplaying(*this), TEXT("Enqueuing command queues from the render command pipe replay task is not allowed."))
617   Если (RecordTask.IsValid())
619     Вызывает EnqueueAndLaunch(RenderCommandList)
620     Возвращает true
623 Возвращает false
```

<a id="sym-1525390"></a>

## FRenderCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 627 · function

```
bool FRenderCommandPipe::Enqueue(FCommandListFunction & Function)
```

AST · строки 627–645

```
630 Если (UE::RenderCommandPipe::IsReplaying(*this))
632   Вызывает ExecuteCommand(MoveTemp(Function), RenderCommandTag::Get())
633   Возвращает true
636 Объявляет — UE::TScopeLock Lock(Mutex);
638 Если (RecordTask.IsValid())
640   Вызывает EnqueueAndLaunch(MoveTemp(Function), RenderCommandTag::Get())
641   Возвращает true
644 Возвращает false
```

<a id="sym-1525391"></a>

## FRenderCommandPipe::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 648 · function

```
bool FRenderCommandPipe::Enqueue(FEmptyFunction & Function)
```

AST · строки 648–666

```
651 Если (UE::RenderCommandPipe::IsReplaying(*this))
653   Вызывает ExecuteCommand(MoveTemp(Function), RenderCommandTag::Get())
654   Возвращает true
657 Объявляет — UE::TScopeLock Lock(Mutex);
659 Если (RecordTask.IsValid())
661   Вызывает EnqueueAndLaunch(MoveTemp(Function), RenderCommandTag::Get())
662   Возвращает true
665 Возвращает false
```

<a id="sym-1525392"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 674 · prototype

```
void FRenderCommandPipe::EnqueueAndLaunch(FRenderCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521355)

<a id="sym-1525393"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 675 · prototype

```
void FRenderCommandPipe::EnqueueAndLaunch(FRenderCommandFunctionVariant && FunctionVariant,const FRenderCommandTag & Tag)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521357)

<a id="sym-1525394"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 677 · function

```
void FRenderCommandPipe::EnqueueAndLaunch(FCommandListFunction && Function,const FRenderCommandTag & Tag)
```

AST · строки 677–680

```
679 Вызывает EnqueueAndLaunch(FRenderCommandFunctionVariant(TInPlaceType<FCommandListFunction>(), MoveTemp(Function)), Tag)
```

<a id="sym-1525395"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 682 · function

```
void FRenderCommandPipe::EnqueueAndLaunch(FEmptyFunction && Function,const FRenderCommandTag & Tag)
```

AST · строки 682–685

```
684 Вызывает EnqueueAndLaunch(FRenderCommandFunctionVariant(TInPlaceType<FEmptyFunction>(), MoveTemp(Function)), Tag)
```

<a id="sym-1525396"></a>

## FRenderCommandPipe::ExecuteCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 687 · prototype

```
void FRenderCommandPipe::ExecuteCommand(FRenderCommandFunctionVariant && FunctionVariant,const FRenderCommandTag & Tag)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521354)

<a id="sym-1525397"></a>

## FRenderCommandPipe::ExecuteCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 689 · function

```
void FRenderCommandPipe::ExecuteCommand(FCommandListFunction && Function,const FRenderCommandTag & Tag)
```

AST · строки 689–692

```
691 Вызывает ExecuteCommand(FRenderCommandFunctionVariant(TInPlaceType<FCommandListFunction>(), MoveTemp(Function)), Tag)
```

<a id="sym-1525398"></a>

## FRenderCommandPipe::ExecuteCommand

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 694 · function

```
void FRenderCommandPipe::ExecuteCommand(FEmptyFunction && Function,const FRenderCommandTag & Tag)
```

AST · строки 694–697

```
696 Вызывает ExecuteCommand(FRenderCommandFunctionVariant(TInPlaceType<FEmptyFunction>(), MoveTemp(Function)), Tag)
```

<a id="sym-1525399"></a>

## FRenderCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 699 · prototype

```
void FRenderCommandPipe::ExecuteCommands(UE::RenderCommandPipe::FCommandList & CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521359)

<a id="sym-1525400"></a>

## FRenderCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 700 · prototype

```
void FRenderCommandPipe::ExecuteCommands(FRenderCommandList * CommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1525401"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 722 · prototype

```
ENUM_CLASS_FLAGS(ERenderCommandListFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1525402"></a>

## FRenderCommandList::GetInstanceTLS

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 747 · prototype

```
FRenderCommandList * FRenderCommandList::GetInstanceTLS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521302)

<a id="sym-1525403"></a>

## FRenderCommandList::SetInstanceTLS

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 748 · prototype

```
FRenderCommandList * FRenderCommandList::SetInstanceTLS(FRenderCommandList * CommandList)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521303)

<a id="sym-1525404"></a>

## FRenderCommandList::Create

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 753 · function

```
FRenderCommandList * FRenderCommandList::Create(ERenderCommandListFlags InFlags=ERenderCommandListFlags::None,EPageSize InPageSize=EPageSize::Small)
```

AST · строки 753–756

```
755 Возвращает new FRenderCommandList(InFlags, InPageSize)
```

<a id="sym-1525405"></a>

## FRenderCommandList::~FRenderCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 758 · prototype

```
FRenderCommandList::~FRenderCommandList()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521312)

<a id="sym-1525406"></a>

## FRenderCommandList::FRecordScope::~FRecordScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 775 · prototype

```
FRenderCommandList::FRecordScope::~FRecordScope()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521305)

<a id="sym-1525407"></a>

## FRenderCommandList::FRecordScope::FRecordScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 776 · prototype

```
FRenderCommandList::FRecordScope::FRecordScope(FRenderCommandList * InCommandList,EStopRecordingAction StopAction=EStopRecordingAction::None)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521304)

<a id="sym-1525408"></a>

## FRenderCommandList::FRecordScope::FRecordScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 778 · prototype

```
FRenderCommandList::FRecordScope::FRecordScope(const FRecordScope &)
```

Явное объявление · строки 778–778

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1525409"></a>

## FRenderCommandList::FFlushScope::FFlushScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 790 · prototype

```
FRenderCommandList::FFlushScope::FFlushScope()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521306)

<a id="sym-1525410"></a>

## FRenderCommandList::FFlushScope::~FFlushScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 791 · prototype

```
FRenderCommandList::FFlushScope::~FFlushScope()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521307)

<a id="sym-1525411"></a>

## FRenderCommandList::FFlushScope::FFlushScope

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 793 · prototype

```
FRenderCommandList::FFlushScope::FFlushScope(const FFlushScope &)
```

Явное объявление · строки 793–793

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1525412"></a>

## FRenderCommandList::Close

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 800 · prototype

```
void FRenderCommandList::Close()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521315)

Комментарий исходника

```
Call when the command list recording is finished.
```

<a id="sym-1525413"></a>

## FRenderCommandList::FParallelForContext::~FParallelForContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 836 · function

```
FRenderCommandList::FParallelForContext::~FParallelForContext()
```

Передаёт управление Submit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает Submit()
```

<a id="sym-1525414"></a>

## FRenderCommandList::FParallelForContext::FParallelForContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 841 · prototype

```
FRenderCommandList::FParallelForContext::FParallelForContext(FRenderCommandList * InRootCommandList,int32 NumContexts)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521309)

<a id="sym-1525415"></a>

## FRenderCommandList::FParallelForContext::FParallelForContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 842 · prototype

```
FRenderCommandList::FParallelForContext::FParallelForContext(FRenderCommandList * InRootCommandList,int32 NumTasks,int32 BatchSize,EParallelForFlags Flags)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521308)

<a id="sym-1525416"></a>

## FRenderCommandList::FParallelForContext::FParallelForContext

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 844 · prototype

```
FRenderCommandList::FParallelForContext::FParallelForContext(const FParallelForContext &)
```

Явное объявление · строки 844–844

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1525417"></a>

## FRenderCommandList::FParallelForContext::GetRootCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 846 · function

```
FRenderCommandList * FRenderCommandList::FParallelForContext::GetRootCommandList()
```

AST · строки 846–849

```
848 Возвращает RootCommandList
```

<a id="sym-1525418"></a>

## FRenderCommandList::FParallelForContext::GetCommandLists

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 851 · function

```
TArrayView<FRenderCommandList * > FRenderCommandList::FParallelForContext::GetCommandLists()
```

AST · строки 851–854

```
853 Возвращает TaskCommandLists
```

<a id="sym-1525419"></a>

## FRenderCommandList::FParallelForContext::Submit

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 856 · prototype

```
void FRenderCommandList::FParallelForContext::Submit()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521310)

<a id="sym-1525420"></a>

## FRenderCommandList::GetDispatchTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 864 · function

```
UE::Tasks::FTask FRenderCommandList::GetDispatchTask() const
```

AST · строки 864–871

```
866 Если (DispatchTaskEvent)
868   Возвращает *DispatchTaskEvent
870 Возвращает {}
```

<a id="sym-1525421"></a>

## FRenderCommandList::FRenderCommandList

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 874 · prototype

```
FRenderCommandList::FRenderCommandList(ERenderCommandListFlags InFlags,EPageSize InPageSize)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521311)

<a id="sym-1525422"></a>

## FRenderCommandList::Submit

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 877 · prototype

```
void FRenderCommandList::Submit(FRenderCommandList * InParentCommandList=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521316)

Комментарий исходника

```
Use FRenderCommandDispatcher::Submit to submit command lists.
```

<a id="sym-1525423"></a>

## FRenderCommandList::TryGetDispatchTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 879 · function

```
const UE::Tasks::FTask * FRenderCommandList::TryGetDispatchTask() const
```

Возвращает результат DispatchTaskEvent.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает DispatchTaskEvent.GetPtrOrNull()
```

<a id="sym-1525424"></a>

## FRenderCommandList::ReleasePipeRefs

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 884 · function

```
void FRenderCommandList::ReleasePipeRefs(int32 InNumRefs)
```

AST · строки 884–895

```
886 Если (InNumRefs > 0)
888   Объявляет — int32 NumRefs = NumPipeRefs.fetch_sub(InNumRefs, std::memory_order_acq_rel) - InNumRefs;
889   Вызывает check(NumRefs >= 0)
890   Если (!NumRefs)
892     Операция — delete this
```

<a id="sym-1525425"></a>

## FRenderCommandList::ReleasePipeRef

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 897 · function

```
void FRenderCommandList::ReleasePipeRef()
```

Передаёт управление ReleasePipeRefs с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает ReleasePipeRefs(1)
```

<a id="sym-1525426"></a>

## FRenderCommandList::HasDispatchTask

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 902 · function

```
bool FRenderCommandList::HasDispatchTask()
```

Возвращает результат DispatchTaskEvent.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает DispatchTaskEvent.IsSet()
```

<a id="sym-1525427"></a>

## FRenderCommandList::LazyInit

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 907 · function

```
void FRenderCommandList::LazyInit()
```

AST · строки 907–913

```
909 Если (!bInitialized)
911   Вызывает Init()
```

<a id="sym-1525428"></a>

## FRenderCommandList::Init

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 915 · prototype

```
void FRenderCommandList::Init()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521314)

<a id="sym-1525429"></a>

## FRenderCommandList::Flush

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 917 · prototype

```
void FRenderCommandList::Flush()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521313)

<a id="sym-1525430"></a>

## FRenderCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 920 · function

```
bool FRenderCommandList::Enqueue(FunctionType && Function)
```

AST · строки 920–923

```
922 Возвращает GetRenderThread().Enqueue<RenderCommandTag>(MoveTemp(Function))
```

<a id="sym-1525431"></a>

## FRenderCommandList::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 926 · function

```
bool FRenderCommandList::Enqueue(FRenderCommandPipe * Pipe,FunctionType && Function)
```

AST · строки 926–929

```
928 Возвращает Get(Pipe).Enqueue<RenderCommandTag>(MoveTemp(Function))
```

<a id="sym-1525432"></a>

## FRenderCommandList::GetRenderThread

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 931 · function

```
UE::RenderCommandPipe::FCommandList & FRenderCommandList::GetRenderThread()
```

Границы Ctags · строки 931–935

```
933 Вызывает LazyInit()
934 Возвращает CommandLists.Last()
```

<a id="sym-1525433"></a>

## FRenderCommandList::Get

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 937 · function

```
UE::RenderCommandPipe::FCommandList & FRenderCommandList::Get(int32 PipeIndex)
```

Границы Ctags · строки 937–941

```
939 Вызывает LazyInit()
940 Возвращает CommandLists[PipeIndex]
```

<a id="sym-1525434"></a>

## FRenderCommandList::Get

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 943 · function

```
UE::RenderCommandPipe::FCommandList & FRenderCommandList::Get(FRenderCommandPipe * Pipe)
```

Границы Ctags · строки 943–947

```
945 Вызывает LazyInit()
946 Возвращает Pipe && Pipe->IsValid() ? CommandLists[Pipe->GetIndex()] : GetRenderThread()
```

<a id="sym-1525435"></a>

## FRenderCommandDispatcher::Submit

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 987 · function

```
void FRenderCommandDispatcher::Submit(FRenderCommandList * RenderCommandList,FRenderCommandList * ParentCommandList=nullptr)
```

Передаёт управление RenderCommandList->Submit с аргументами ParentCommandList. Сам вызов записан как отдельная инструкция.

AST · строки 987–990

```
989 Вызывает RenderCommandList->Submit(ParentCommandList)
```

<a id="sym-1525436"></a>

## FRenderCommandDispatcher::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 993 · function

```
void FRenderCommandDispatcher::Enqueue(TUniqueFunction<void (FRHICommandListImmediate &)> && Function)
```

AST · строки 993–1016

```
995 Если (AutoRTFM::IsClosed())
1000   Вызывает AutoRTFM::OnCommit([SharedFunction = MakeShared<TUniqueFunction<void(FRHICommandListImmediate&)>>(MoveTemp(Function))] { TUniqueFunction<void(FRHICommandListImmediate&)> Function = MoveTemp(*SharedFunction); Enqueue<RenderCommandTag>(MoveTemp(Function)); })
1006   Завершает вызов без значения
1009 Если (FRenderCommandList* CommandList = FRenderCommandList::GetInstanceTLS())
1011   Вызывает CommandList->Enqueue<RenderCommandTag>(MoveTemp(Function))
1012   Завершает вызов без значения
1015 Вызывает FRenderThreadCommandPipe::Enqueue<RenderCommandTag>(MoveTemp(Function))
```

<a id="sym-1525437"></a>

## FRenderCommandDispatcher::Enqueue::__anoneaec60ea0302

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1001 · function

```
FRenderCommandDispatcher::Enqueue::__anoneaec60ea0302
```

Лямбда AST · строки 1001–1004

```
1000 Захват лямбды — [SharedFunction = MakeShared<TUniqueFunction<void(FRHICommandListImmediate&)>>(MoveTemp(Function))]
1002 Объявляет — TUniqueFunction<void(FRHICommandListImmediate&)> Function = MoveTemp(*SharedFunction);
1003 Вызывает Enqueue<RenderCommandTag>(MoveTemp(Function))
```

<a id="sym-1525438"></a>

## FRenderCommandDispatcher::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1019 · function

```
void FRenderCommandDispatcher::Enqueue(FRenderCommandPipe * Pipe,FRenderCommandPipe::FCommandListFunction && Function)
```

AST · строки 1019–1033

```
1021 Если (FRenderCommandList* CommandList = FRenderCommandList::GetInstanceTLS())
1023   Вызывает CommandList->Enqueue<RenderCommandTag>(Pipe, MoveTemp(Function))
1024   Завершает вызов без значения
1027 Если (GRenderCommandPipeMode == ERenderCommandPipeMode::All && Pipe && Pipe->Enqueue<RenderCommandTag>(Function))
1029   Завершает вызов без значения
1032 Вызывает FRenderThreadCommandPipe::Enqueue<RenderCommandTag>([Function = MoveTemp(Function)](FRHICommandListImmediate& RHICmdList) { Function(RHICmdList); })
```

<a id="sym-1525439"></a>

## FRenderCommandDispatcher::Enqueue::__anoneaec60ea0402

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1032 · function

```
FRenderCommandDispatcher::Enqueue::__anoneaec60ea0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1032–1032

```
1032 Захват лямбды — [Function = MoveTemp(Function)]
1032 Вызывает Function(RHICmdList)
```

<a id="sym-1525440"></a>

## FRenderCommandDispatcher::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1036 · function

```
void FRenderCommandDispatcher::Enqueue(FRenderCommandPipe & Pipe,FRenderCommandPipe::FCommandListFunction && Function)
```

AST · строки 1036–1039

```
1038 Вызывает Enqueue<RenderCommandTag>(&Pipe, MoveTemp(Function))
```

<a id="sym-1525441"></a>

## FRenderCommandDispatcher::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1042 · function

```
void FRenderCommandDispatcher::Enqueue(FRenderCommandPipe * Pipe,FRenderCommandPipe::FEmptyFunction && Function)
```

AST · строки 1042–1056

```
1044 Если (FRenderCommandList* CommandListSet = FRenderCommandList::GetInstanceTLS())
1046   Вызывает CommandListSet->Enqueue<RenderCommandTag>(Pipe, MoveTemp(Function))
1047   Завершает вызов без значения
1050 Если (GRenderCommandPipeMode == ERenderCommandPipeMode::All && Pipe && Pipe->Enqueue<RenderCommandTag>(Function))
1052   Завершает вызов без значения
1055 Вызывает FRenderThreadCommandPipe::Enqueue<RenderCommandTag>([Function = MoveTemp(Function)](FRHICommandListImmediate&) { Function(); })
```

<a id="sym-1525442"></a>

## FRenderCommandDispatcher::Enqueue::__anoneaec60ea0502

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1055 · function

```
FRenderCommandDispatcher::Enqueue::__anoneaec60ea0502(FRHICommandListImmediate&)
```

Лямбда AST · строки 1055–1055

```
1055 Захват лямбды — [Function = MoveTemp(Function)]
1055 Вызывает Function()
```

<a id="sym-1525443"></a>

## FRenderCommandDispatcher::Enqueue

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1059 · function

```
void FRenderCommandDispatcher::Enqueue(FRenderCommandPipe & Pipe,FRenderCommandPipe::FEmptyFunction && Function)
```

AST · строки 1059–1062

```
1061 Вызывает Enqueue<RenderCommandTag>(&Pipe, MoveTemp(Function))
```

<a id="sym-1525444"></a>

## FRenderThreadStructBase::FRenderThreadStructBase

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1101 · prototype

```
FRenderThreadStructBase::FRenderThreadStructBase()
```

Явное объявление · строки 1101–1101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525445"></a>

## FRenderThreadStructBase::FRenderThreadStructBase

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1104 · prototype

```
FRenderThreadStructBase::FRenderThreadStructBase(const FRenderThreadStructBase &)
```

Явное объявление · строки 1104–1104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1525446"></a>

## FRenderThreadStructBase::InitRHI

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1106 · function

```
void FRenderThreadStructBase::InitRHI(FRHICommandListImmediate &)
```

AST · строки 1106–1106

```
1106 Пустое тело функции.
```

<a id="sym-1525447"></a>

## FRenderThreadStructBase::ReleaseRHI

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1107 · function

```
void FRenderThreadStructBase::ReleaseRHI(FRHICommandListImmediate &)
```

AST · строки 1107–1107

```
1107 Пустое тело функции.
```

<a id="sym-1525448"></a>

## TRenderThreadStruct::TRenderThreadStruct

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1168 · function

```
TRenderThreadStruct::TRenderThreadStruct(TArgs &&...Args)
```

AST · строки 1168–1175

```
1169 Инициализирует — : Struct(new StructType(Forward<TArgs&&>(Args)...))
1171 Вызывает ENQUEUE_RENDER_COMMAND(InitStruct)([Struct = Struct](FRHICommandListImmediate& RHICmdList) { Struct->InitRHI(RHICmdList); })
```

<a id="sym-1525449"></a>

## TRenderThreadStruct::TRenderThreadStruct::__anoneaec60ea0602

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1172 · function

```
TRenderThreadStruct::TRenderThreadStruct::__anoneaec60ea0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1172–1174

```
1171 Захват лямбды — [Struct = Struct]
1173 Вызывает Struct->InitRHI(RHICmdList)
```

<a id="sym-1525450"></a>

## TRenderThreadStruct::~TRenderThreadStruct

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1177 · function

```
TRenderThreadStruct::~TRenderThreadStruct()
```

AST · строки 1177–1185

```
1179 Вызывает ENQUEUE_RENDER_COMMAND(DeleteStruct)([Struct = Struct](FRHICommandListImmediate& RHICmdList) { Struct->ReleaseRHI(RHICmdList); delete Struct; })
1184 Записывает в Struct значение nullptr
```

<a id="sym-1525451"></a>

## TRenderThreadStruct::~TRenderThreadStruct::__anoneaec60ea0702

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1180 · function

```
TRenderThreadStruct::~TRenderThreadStruct::__anoneaec60ea0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1180–1183

```
1179 Захват лямбды — [Struct = Struct]
1181 Вызывает Struct->ReleaseRHI(RHICmdList)
1182 Операция — delete Struct
```

<a id="sym-1525452"></a>

## TRenderThreadStruct::TRenderThreadStruct

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1187 · prototype

```
TRenderThreadStruct::TRenderThreadStruct(const TRenderThreadStruct &)
```

Явное объявление · строки 1187–1187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1525453"></a>

## TRenderThreadStruct::operator ->

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1189 · function

```
const StructType * TRenderThreadStruct::operator ->() const
```

AST · строки 1189–1192

```
1191 Возвращает Struct
```

<a id="sym-1525454"></a>

## TRenderThreadStruct::operator ->

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1194 · function

```
StructType * TRenderThreadStruct::operator ->()
```

AST · строки 1194–1197

```
1196 Возвращает Struct
```

<a id="sym-1525455"></a>

## TRenderThreadStruct::operator *

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1199 · function

```
const StructType & TRenderThreadStruct::operator *() const
```

Границы Ctags · строки 1199–1202

```
1201 Возвращает *Struct
```

<a id="sym-1525456"></a>

## TRenderThreadStruct::operator *

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1204 · function

```
StructType & TRenderThreadStruct::operator *()
```

Границы Ctags · строки 1204–1207

```
1206 Возвращает *Struct
```

<a id="sym-1525457"></a>

## TRenderThreadStruct::Get

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1209 · function

```
const StructType * TRenderThreadStruct::Get() const
```

AST · строки 1209–1212

```
1211 Возвращает Struct
```

<a id="sym-1525458"></a>

## TRenderThreadStruct::Get

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1214 · function

```
StructType * TRenderThreadStruct::Get()
```

AST · строки 1214–1217

```
1216 Возвращает Struct
```

<a id="sym-1525459"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1223 · prototype

```
DECLARE_MULTICAST_DELEGATE(FStopRenderingThread)
```

Явное объявление · строки 1223–1223

```
Объявляет многоадресный делегат. Аргументы объявления — (FStopRenderingThread). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1525460"></a>

## RegisterStopRenderingThreadDelegate

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1226 · prototype

```
FDelegateHandle RegisterStopRenderingThreadDelegate(const FStopRenderingThreadDelegate & InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1525461"></a>

## UnregisterStopRenderingThreadDelegate

Source/Runtime/RenderCore/Public/RenderingThread.h, строка 1228 · prototype

```
void UnregisterStopRenderingThreadDelegate(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521256)

<a id="sym-1525462"></a>

## FResolveDepthPS::FResolveDepthPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 26 · prototype

```
FResolveDepthPS::FResolveDepthPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521364)

<a id="sym-1525463"></a>

## FResolveDepthPS::FResolveDepthPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 27 · prototype

```
FResolveDepthPS::FResolveDepthPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521365)

<a id="sym-1525464"></a>

## FResolveDepthPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 29 · prototype

```
void FResolveDepthPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521366)

<a id="sym-1525465"></a>

## FResolveDepthPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 30 · prototype

```
bool FResolveDepthPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521367)

<a id="sym-1525466"></a>

## FResolveDepthPS::SetParameters

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 32 · prototype

```
void FResolveDepthPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FParameter)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521368)

<a id="sym-1525467"></a>

## FResolveDepthPS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 34 · prototype

```
FResolveDepthPS::LAYOUT_FIELD(FShaderResourceParameter,UnresolvedSurface)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525468"></a>

## FResolveDepth2XPS::FResolveDepth2XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 44 · prototype

```
FResolveDepth2XPS::FResolveDepth2XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521369)

<a id="sym-1525469"></a>

## FResolveDepth2XPS::FResolveDepth2XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 45 · prototype

```
FResolveDepth2XPS::FResolveDepth2XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521370)

<a id="sym-1525470"></a>

## FResolveDepth2XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 47 · prototype

```
void FResolveDepth2XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521371)

<a id="sym-1525471"></a>

## FResolveDepth2XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 48 · function

```
bool FResolveDepth2XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-1525472"></a>

## FResolveDepth4XPS::FResolveDepth4XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 60 · prototype

```
FResolveDepth4XPS::FResolveDepth4XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521372)

<a id="sym-1525473"></a>

## FResolveDepth4XPS::FResolveDepth4XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 61 · prototype

```
FResolveDepth4XPS::FResolveDepth4XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521373)

<a id="sym-1525474"></a>

## FResolveDepth4XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 63 · prototype

```
void FResolveDepth4XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521374)

<a id="sym-1525475"></a>

## FResolveDepth4XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 64 · function

```
bool FResolveDepth4XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1525476"></a>

## FResolveDepth8XPS::FResolveDepth8XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 76 · prototype

```
FResolveDepth8XPS::FResolveDepth8XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521375)

<a id="sym-1525477"></a>

## FResolveDepth8XPS::FResolveDepth8XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 77 · prototype

```
FResolveDepth8XPS::FResolveDepth8XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521376)

<a id="sym-1525478"></a>

## FResolveDepth8XPS::ShouldCache

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 79 · prototype

```
bool FResolveDepth8XPS::ShouldCache(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521377)

<a id="sym-1525479"></a>

## FResolveDepth8XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 80 · prototype

```
void FResolveDepth8XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521378)

<a id="sym-1525480"></a>

## FResolveDepth8XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 81 · function

```
bool FResolveDepth8XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-1525481"></a>

## FResolveDepthArray2XPS::FResolveDepthArray2XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 93 · prototype

```
FResolveDepthArray2XPS::FResolveDepthArray2XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521380)

<a id="sym-1525482"></a>

## FResolveDepthArray2XPS::FResolveDepthArray2XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 94 · prototype

```
FResolveDepthArray2XPS::FResolveDepthArray2XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521381)

<a id="sym-1525483"></a>

## FResolveDepthArray2XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 96 · prototype

```
bool FResolveDepthArray2XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521382)

<a id="sym-1525484"></a>

## FResolveDepthArray2XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 97 · prototype

```
void FResolveDepthArray2XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521383)

<a id="sym-1525485"></a>

## FResolveDepthArray4XPS::FResolveDepthArray4XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 106 · prototype

```
FResolveDepthArray4XPS::FResolveDepthArray4XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521384)

<a id="sym-1525486"></a>

## FResolveDepthArray4XPS::FResolveDepthArray4XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 107 · prototype

```
FResolveDepthArray4XPS::FResolveDepthArray4XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521385)

<a id="sym-1525487"></a>

## FResolveDepthArray4XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 109 · prototype

```
bool FResolveDepthArray4XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521386)

<a id="sym-1525488"></a>

## FResolveDepthArray4XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 110 · prototype

```
void FResolveDepthArray4XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521387)

<a id="sym-1525489"></a>

## FResolveDepthArray8XPS::FResolveDepthArray8XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 119 · prototype

```
FResolveDepthArray8XPS::FResolveDepthArray8XPS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521388)

<a id="sym-1525490"></a>

## FResolveDepthArray8XPS::FResolveDepthArray8XPS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 120 · prototype

```
FResolveDepthArray8XPS::FResolveDepthArray8XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521389)

<a id="sym-1525491"></a>

## FResolveDepthArray8XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 122 · prototype

```
bool FResolveDepthArray8XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521390)

<a id="sym-1525492"></a>

## FResolveDepthArray8XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 123 · prototype

```
void FResolveDepthArray8XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521391)

<a id="sym-1525493"></a>

## FResolveSingleSamplePS::FResolveSingleSamplePS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 132 · prototype

```
FResolveSingleSamplePS::FResolveSingleSamplePS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521392)

<a id="sym-1525494"></a>

## FResolveSingleSamplePS::FResolveSingleSamplePS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 133 · prototype

```
FResolveSingleSamplePS::FResolveSingleSamplePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521393)

<a id="sym-1525495"></a>

## FResolveSingleSamplePS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 135 · prototype

```
bool FResolveSingleSamplePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521394)

<a id="sym-1525496"></a>

## FResolveSingleSamplePS::SetParameters

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 137 · prototype

```
void FResolveSingleSamplePS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,uint32 SingleSampleIndexValue)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521395)

<a id="sym-1525497"></a>

## FResolveSingleSamplePS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 139 · prototype

```
FResolveSingleSamplePS::LAYOUT_FIELD(FShaderResourceParameter,UnresolvedSurface)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525498"></a>

## FResolveSingleSamplePS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 140 · prototype

```
FResolveSingleSamplePS::LAYOUT_FIELD(FShaderParameter,SingleSampleIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525499"></a>

## FResolveVS::FResolveVS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 150 · prototype

```
FResolveVS::FResolveVS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521396)

<a id="sym-1525500"></a>

## FResolveVS::FResolveVS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 151 · prototype

```
FResolveVS::FResolveVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521397)

<a id="sym-1525501"></a>

## FResolveVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 153 · prototype

```
bool FResolveVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521398)

<a id="sym-1525502"></a>

## FResolveVS::SetParameters

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 155 · prototype

```
void FResolveVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FResolveRect & SrcBounds,const FResolveRect & DstBounds,uint32 DstSurfaceWidth,uint32 DstSurfaceHeight)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521399)

<a id="sym-1525503"></a>

## FResolveVS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 157 · prototype

```
FResolveVS::LAYOUT_FIELD(FShaderParameter,PositionMinMax)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525504"></a>

## FResolveVS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 158 · prototype

```
FResolveVS::LAYOUT_FIELD(FShaderParameter,UVMinMax)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525505"></a>

## FResolveArrayVS::FResolveArrayVS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 165 · prototype

```
FResolveArrayVS::FResolveArrayVS()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521400)

<a id="sym-1525506"></a>

## FResolveArrayVS::FResolveArrayVS

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 166 · prototype

```
FResolveArrayVS::FResolveArrayVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521401)

<a id="sym-1525507"></a>

## FResolveArrayVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 168 · prototype

```
bool FResolveArrayVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521402)

<a id="sym-1525508"></a>

## FResolveArrayVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ResolveShader.h, строка 169 · prototype

```
void FResolveArrayVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521403)

<a id="sym-1525509"></a>

## TShaderTypePermutation::TShaderTypePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 97 · function

```
TShaderTypePermutation::TShaderTypePermutation(MetaShaderType * InType,int32 InPermutationId)
```

AST · строки 97–101

```
98 Инициализирует — : Type(InType) , PermutationId(InPermutationId)
100 Пустое тело функции.
```

<a id="sym-1525510"></a>

## TShaderTypePermutation::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 103 · function

```
bool TShaderTypePermutation::operator ==(const TShaderTypePermutation & Other) const
```

AST · строки 103–106

```
105 Возвращает Type == Other.Type && PermutationId == Other.PermutationId
```

<a id="sym-1525511"></a>

## TShaderTypePermutation::operator !=

Source/Runtime/RenderCore/Public/Shader.h, строка 108 · function

```
bool TShaderTypePermutation::operator !=(const TShaderTypePermutation & Other) const
```

AST · строки 108–111

```
110 Возвращает !(*this == Other)
```

<a id="sym-1525512"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 113 · function

```
uint32 GetTypeHash(const TShaderTypePermutation & Var)
```

AST · строки 113–116

```
115 Возвращает HashCombine(GetTypeHash(Var.Type), (uint32)Var.PermutationId)
```

<a id="sym-1525513"></a>

## TCompareShaderTypePermutation::operator ()

Source/Runtime/RenderCore/Public/Shader.h, строка 128 · function

```
bool TCompareShaderTypePermutation::operator ()(const TShaderTypePermutation<MetaShaderType> & A,const TShaderTypePermutation<MetaShaderType> & B) const
```

AST · строки 128–142

```
130 Объявляет — int32 AL = FCString::Strlen(A.Type->GetName());
131 Объявляет — int32 BL = FCString::Strlen(B.Type->GetName());
132 Если (AL == BL)
134   Объявляет — int32 StrCmp = FCString::Strncmp(A.Type->GetName(), B.Type->GetName(), AL);
135   Если (StrCmp != 0)
137     Возвращает StrCmp > 0
139   Возвращает A.PermutationId > B.PermutationId
141 Возвращает AL > BL
```

<a id="sym-1525514"></a>

## FShaderUniformBufferParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 149 · prototype

```
FShaderUniformBufferParameterInfo::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525515"></a>

## FShaderUniformBufferParameterInfo::FShaderUniformBufferParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 151 · prototype

```
FShaderUniformBufferParameterInfo::FShaderUniformBufferParameterInfo()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525516"></a>

## FShaderUniformBufferParameterInfo::FShaderUniformBufferParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 153 · function

```
FShaderUniformBufferParameterInfo::FShaderUniformBufferParameterInfo(uint16 InBaseIndex)
```

AST · строки 153–157

```
155 Записывает в BaseIndex значение InBaseIndex
156 Вызывает checkf(BaseIndex == InBaseIndex, TEXT("Tweak FShaderUniformBufferParameterInfo type sizes"))
```

<a id="sym-1525517"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 159 · function

```
FArchive & operator <<(FArchive & Ar,FShaderUniformBufferParameterInfo & Info)
```

Границы Ctags · строки 159–163

```
161 Операция — Ar << Info.BaseIndex
162 Возвращает Ar
```

<a id="sym-1525518"></a>

## FShaderUniformBufferParameterInfo::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 165 · function

```
bool FShaderUniformBufferParameterInfo::operator ==(const FShaderUniformBufferParameterInfo & Rhs) const
```

Результат определяет оператор == для левого операнда BaseIndex и правого операнда Rhs.BaseIndex.

AST · строки 165–168

```
167 Возвращает BaseIndex == Rhs.BaseIndex
```

<a id="sym-1525519"></a>

## FShaderUniformBufferParameterInfo::operator <

Source/Runtime/RenderCore/Public/Shader.h, строка 170 · function

```
bool FShaderUniformBufferParameterInfo::operator <(const FShaderUniformBufferParameterInfo & Rhs) const
```

Результат определяет оператор < для левого операнда BaseIndex и правого операнда Rhs.BaseIndex.

AST · строки 170–173

```
172 Возвращает BaseIndex < Rhs.BaseIndex
```

<a id="sym-1525520"></a>

## FShaderResourceParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 180 · prototype

```
FShaderResourceParameterInfo::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525521"></a>

## FShaderResourceParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 181 · prototype

```
FShaderResourceParameterInfo::LAYOUT_FIELD(uint8,BufferIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525522"></a>

## FShaderResourceParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 182 · prototype

```
FShaderResourceParameterInfo::LAYOUT_FIELD(EShaderParameterType,Type)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525523"></a>

## FShaderResourceParameterInfo::FShaderResourceParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 184 · prototype

```
FShaderResourceParameterInfo::FShaderResourceParameterInfo()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525524"></a>

## FShaderResourceParameterInfo::FShaderResourceParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 186 · function

```
FShaderResourceParameterInfo::FShaderResourceParameterInfo(uint16 InBaseIndex,uint8 InBufferIndex,EShaderParameterType InType)
```

AST · строки 186–192

```
188 Записывает в BaseIndex значение InBaseIndex
189 Записывает в BufferIndex значение InBufferIndex
190 Записывает в Type значение InType
191 Вызывает checkf(BaseIndex == InBaseIndex && BufferIndex == InBufferIndex && Type == InType, TEXT("Tweak FShaderResourceParameterInfo type sizes"))
```

<a id="sym-1525525"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 194 · function

```
FArchive & operator <<(FArchive & Ar,FShaderResourceParameterInfo & Info)
```

Границы Ctags · строки 194–200

```
196 Операция — Ar << Info.BaseIndex
197 Операция — Ar << Info.BufferIndex
198 Операция — Ar << Info.Type
199 Возвращает Ar
```

<a id="sym-1525526"></a>

## FShaderResourceParameterInfo::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 202 · function

```
bool FShaderResourceParameterInfo::operator ==(const FShaderResourceParameterInfo & Rhs) const
```

AST · строки 202–207

```
204 Возвращает BaseIndex == Rhs.BaseIndex && BufferIndex == Rhs.BufferIndex && Type == Rhs.Type
```

<a id="sym-1525527"></a>

## FShaderResourceParameterInfo::operator <

Source/Runtime/RenderCore/Public/Shader.h, строка 209 · function

```
bool FShaderResourceParameterInfo::operator <(const FShaderResourceParameterInfo & Rhs) const
```

Результат определяет оператор < для левого операнда BaseIndex и правого операнда Rhs.BaseIndex.

AST · строки 209–212

```
211 Возвращает BaseIndex < Rhs.BaseIndex
```

<a id="sym-1525528"></a>

## FShaderLooseParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 219 · prototype

```
FShaderLooseParameterInfo::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525529"></a>

## FShaderLooseParameterInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 220 · prototype

```
FShaderLooseParameterInfo::LAYOUT_FIELD(uint16,Size)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525530"></a>

## FShaderLooseParameterInfo::FShaderLooseParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 222 · prototype

```
FShaderLooseParameterInfo::FShaderLooseParameterInfo()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525531"></a>

## FShaderLooseParameterInfo::FShaderLooseParameterInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 224 · function

```
FShaderLooseParameterInfo::FShaderLooseParameterInfo(uint16 InBaseIndex,uint16 InSize)
```

AST · строки 224–229

```
226 Записывает в BaseIndex значение InBaseIndex
227 Записывает в Size значение InSize
228 Вызывает checkf(BaseIndex == InBaseIndex && Size == InSize, TEXT("Tweak FShaderLooseParameterInfo type sizes"))
```

<a id="sym-1525532"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 231 · function

```
FArchive & operator <<(FArchive & Ar,FShaderLooseParameterInfo & Info)
```

Границы Ctags · строки 231–236

```
233 Операция — Ar << Info.BaseIndex
234 Операция — Ar << Info.Size
235 Возвращает Ar
```

<a id="sym-1525533"></a>

## FShaderLooseParameterInfo::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 238 · function

```
bool FShaderLooseParameterInfo::operator ==(const FShaderLooseParameterInfo & Rhs) const
```

AST · строки 238–242

```
240 Возвращает BaseIndex == Rhs.BaseIndex && Size == Rhs.Size
```

<a id="sym-1525534"></a>

## FShaderLooseParameterInfo::operator <

Source/Runtime/RenderCore/Public/Shader.h, строка 244 · function

```
bool FShaderLooseParameterInfo::operator <(const FShaderLooseParameterInfo & Rhs) const
```

Результат определяет оператор < для левого операнда BaseIndex и правого операнда Rhs.BaseIndex.

AST · строки 244–247

```
246 Возвращает BaseIndex < Rhs.BaseIndex
```

<a id="sym-1525535"></a>

## FShaderLooseParameterBufferInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 254 · prototype

```
FShaderLooseParameterBufferInfo::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525536"></a>

## FShaderLooseParameterBufferInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 255 · prototype

```
FShaderLooseParameterBufferInfo::LAYOUT_FIELD(uint16,Size)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525537"></a>

## FShaderLooseParameterBufferInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 257 · prototype

```
FShaderLooseParameterBufferInfo::LAYOUT_FIELD(TMemoryImageArray<FShaderLooseParameterInfo>,Parameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525538"></a>

## FShaderLooseParameterBufferInfo::FShaderLooseParameterBufferInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 259 · function

```
FShaderLooseParameterBufferInfo::FShaderLooseParameterBufferInfo()
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1525539"></a>

## FShaderLooseParameterBufferInfo::FShaderLooseParameterBufferInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 261 · function

```
FShaderLooseParameterBufferInfo::FShaderLooseParameterBufferInfo(uint16 InBufferIndex,uint16 InBufferSize)
```

AST · строки 261–266

```
263 Записывает в BaseIndex значение InBufferIndex
264 Записывает в Size значение InBufferSize
265 Вызывает checkf(BaseIndex == InBufferIndex, TEXT("Tweak FShaderLooseParameterBufferInfo type sizes"))
```

<a id="sym-1525540"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 268 · function

```
FArchive & operator <<(FArchive & Ar,FShaderLooseParameterBufferInfo & Info)
```

Границы Ctags · строки 268–274

```
270 Операция — Ar << Info.BaseIndex
271 Операция — Ar << Info.Size
272 Операция — Ar << Info.Parameters
273 Возвращает Ar
```

<a id="sym-1525541"></a>

## FShaderLooseParameterBufferInfo::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 276 · function

```
bool FShaderLooseParameterBufferInfo::operator ==(const FShaderLooseParameterBufferInfo & Rhs) const
```

AST · строки 276–281

```
278 Возвращает BaseIndex == Rhs.BaseIndex && Size == Rhs.Size && Parameters == Rhs.Parameters
```

<a id="sym-1525542"></a>

## FShaderLooseParameterBufferInfo::operator <

Source/Runtime/RenderCore/Public/Shader.h, строка 283 · function

```
bool FShaderLooseParameterBufferInfo::operator <(const FShaderLooseParameterBufferInfo & Rhs) const
```

Результат определяет оператор < для левого операнда BaseIndex и правого операнда Rhs.BaseIndex.

AST · строки 283–286

```
285 Возвращает BaseIndex < Rhs.BaseIndex
```

<a id="sym-1525543"></a>

## FShaderParameterMapInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 293 · prototype

```
FShaderParameterMapInfo::LAYOUT_FIELD(TMemoryImageArray<FShaderUniformBufferParameterInfo>,UniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525544"></a>

## FShaderParameterMapInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 294 · prototype

```
FShaderParameterMapInfo::LAYOUT_FIELD(TMemoryImageArray<FShaderResourceParameterInfo>,TextureSamplers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525545"></a>

## FShaderParameterMapInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 295 · prototype

```
FShaderParameterMapInfo::LAYOUT_FIELD(TMemoryImageArray<FShaderResourceParameterInfo>,SRVs)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525546"></a>

## FShaderParameterMapInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 296 · prototype

```
FShaderParameterMapInfo::LAYOUT_FIELD(TMemoryImageArray<FShaderLooseParameterBufferInfo>,LooseParameterBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525547"></a>

## FShaderParameterMapInfo::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 297 · prototype

```
FShaderParameterMapInfo::LAYOUT_FIELD(uint64,Hash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525548"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 299 · function

```
FArchive & operator <<(FArchive & Ar,FShaderParameterMapInfo & Info)
```

Границы Ctags · строки 299–307

```
301 Операция — Ar << Info.UniformBuffers
302 Операция — Ar << Info.TextureSamplers
303 Операция — Ar << Info.SRVs
304 Операция — Ar << Info.LooseParameterBuffers
305 Операция — Ar << Info.Hash
306 Возвращает Ar
```

<a id="sym-1525549"></a>

## FShaderParameterMapInfo::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 309 · function

```
bool FShaderParameterMapInfo::operator ==(const FShaderParameterMapInfo & Rhs) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда Rhs.Hash.

AST · строки 309–312

```
311 Возвращает Hash == Rhs.Hash
```

<a id="sym-1525550"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/Shader.h, строка 317 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingPayloadType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1525551"></a>

## GetRayTracingPayloadTypeMaxSize

Source/Runtime/RenderCore/Public/Shader.h, строка 319 · prototype

```
uint32 GetRayTracingPayloadTypeMaxSize(ERayTracingPayloadType PayloadType)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521526)

<a id="sym-1525552"></a>

## RegisterRayTracingPayloadType

Source/Runtime/RenderCore/Public/Shader.h, строка 320 · prototype

```
void RegisterRayTracingPayloadType(ERayTracingPayloadType PayloadType,uint32 PayloadSize,TRaytracingPayloadSizeFunction PayloadSizeFunction)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521525)

<a id="sym-1525553"></a>

## FRegisterRayTracingPayloadTypeHelper::FRegisterRayTracingPayloadTypeHelper

Source/Runtime/RenderCore/Public/Shader.h, строка 324 · function

```
FRegisterRayTracingPayloadTypeHelper::FRegisterRayTracingPayloadTypeHelper(ERayTracingPayloadType PayloadType,uint32 PayloadSize,TRaytracingPayloadSizeFunction PayloadSizeFunction)
```

Передаёт управление RegisterRayTracingPayloadType с аргументами PayloadType, PayloadSize, PayloadSizeFunction. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает RegisterRayTracingPayloadType(PayloadType, PayloadSize, PayloadSizeFunction)
```

<a id="sym-1525554"></a>

## FShaderMapResource::ArePlatformsCompatible

Source/Runtime/RenderCore/Public/Shader.h, строка 338 · prototype

```
bool FShaderMapResource::ArePlatformsCompatible(EShaderPlatform CurrentPlatform,EShaderPlatform TargetPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522658)

<a id="sym-1525555"></a>

## FShaderMapResource::GetPlatform

Source/Runtime/RenderCore/Public/Shader.h, строка 340 · function

```
EShaderPlatform FShaderMapResource::GetPlatform() const
```

AST · строки 340–340

```
340 Возвращает Platform
```

<a id="sym-1525556"></a>

## FShaderMapResource::AddRef

Source/Runtime/RenderCore/Public/Shader.h, строка 342 · prototype

```
void FShaderMapResource::AddRef()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522683)

<a id="sym-1525557"></a>

## FShaderMapResource::Release

Source/Runtime/RenderCore/Public/Shader.h, строка 343 · prototype

```
void FShaderMapResource::Release()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522685)

<a id="sym-1525558"></a>

## FShaderMapResource::GetNumRefs

Source/Runtime/RenderCore/Public/Shader.h, строка 344 · function

```
int32 FShaderMapResource::GetNumRefs() const
```

Возвращает результат NumRefs.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает NumRefs.load(std::memory_order_relaxed)
```

<a id="sym-1525559"></a>

## FShaderMapResource::ReleaseRHI

Source/Runtime/RenderCore/Public/Shader.h, строка 347 · prototype

```
void FShaderMapResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522687)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1525560"></a>

## FShaderMapResource::GetNumShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 349 · function

```
int32 FShaderMapResource::GetNumShaders() const
```

AST · строки 349–352

```
351 Возвращает NumRHIShaders
```

<a id="sym-1525561"></a>

## FShaderMapResource::IsValidShaderIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 354 · function

```
bool FShaderMapResource::IsValidShaderIndex(int32 ShaderIndex) const
```

AST · строки 354–357

```
356 Возвращает static_cast<uint32>(ShaderIndex) < NumRHIShaders
```

<a id="sym-1525562"></a>

## FShaderMapResource::HasShader

Source/Runtime/RenderCore/Public/Shader.h, строка 359 · function

```
bool FShaderMapResource::HasShader(int32 ShaderIndex) const
```

AST · строки 359–362

```
361 Возвращает RHIShaders[ShaderIndex].load(std::memory_order_acquire) != nullptr
```

<a id="sym-1525563"></a>

## FShaderMapResource::GetShaderSizeBytes

Source/Runtime/RenderCore/Public/Shader.h, строка 364 · prototype

```
uint32 FShaderMapResource::GetShaderSizeBytes(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522684)

<a id="sym-1525564"></a>

## FShaderMapResource::PreloadShader

Source/Runtime/RenderCore/Public/Shader.h, строка 366 · function

```
void FShaderMapResource::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

Границы Ctags · строки 366–369

```
367 Пустое тело функции.
```

<a id="sym-1525565"></a>

## FShaderMapResource::PreloadShaderMap

Source/Runtime/RenderCore/Public/Shader.h, строка 371 · function

```
void FShaderMapResource::PreloadShaderMap(FGraphEventArray & OutCompletionEvents)
```

Границы Ctags · строки 371–374

```
372 Пустое тело функции.
```

<a id="sym-1525566"></a>

## FShaderMapResource::GetGroupIndexForShader

Source/Runtime/RenderCore/Public/Shader.h, строка 376 · function

```
int32 FShaderMapResource::GetGroupIndexForShader(int32 ShaderIndex) const
```

AST · строки 376–380

```
379 Возвращает INDEX_NONE
```

<a id="sym-1525567"></a>

## FShaderMapResource::GetLibraryId

Source/Runtime/RenderCore/Public/Shader.h, строка 382 · function

```
int32 FShaderMapResource::GetLibraryId() const
```

AST · строки 382–386

```
385 Возвращает INDEX_NONE
```

<a id="sym-1525568"></a>

## FShaderMapResource::GetLibraryShaderIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 388 · function

```
int32 FShaderMapResource::GetLibraryShaderIndex(int32 ShaderIndex) const
```

AST · строки 388–392

```
391 Возвращает INDEX_NONE
```

<a id="sym-1525569"></a>

## FShaderMapResource::IsResolved

Source/Runtime/RenderCore/Public/Shader.h, строка 395 · function

```
bool FShaderMapResource::IsResolved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 395–398

```
397 Возвращает true
```

<a id="sym-1525570"></a>

## FShaderMapResource::ContainsAtLeastOneRHIShaderCreated

Source/Runtime/RenderCore/Public/Shader.h, строка 400 · function

```
bool FShaderMapResource::ContainsAtLeastOneRHIShaderCreated() const
```

AST · строки 400–403

```
402 Возвращает bAtLeastOneRHIShaderCreated
```

<a id="sym-1525571"></a>

## FShaderMapResource::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 405 · function

```
FRHIShader * FShaderMapResource::GetShader(int32 ShaderIndex,bool bRequired=true)
```

AST · строки 405–417

```
411 Объявляет — FRHIShader* Shader = RHIShaders[ShaderIndex].load(std::memory_order_acquire);
412 Если (UNLIKELY(Shader == nullptr))
414   Записывает в Shader значение CreateShaderOrCrash(ShaderIndex, bRequired)
416 Возвращает Shader
```

<a id="sym-1525572"></a>

## FShaderMapResource::GetShaderHash

Source/Runtime/RenderCore/Public/Shader.h, строка 420 · prototype

```
FShaderHash FShaderMapResource::GetShaderHash(int32 ShaderIndex)
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525573"></a>

## FShaderMapResource::GetShaderMapHash

Source/Runtime/RenderCore/Public/Shader.h, строка 422 · function

```
FShaderHash FShaderMapResource::GetShaderMapHash() const
```

Возвращает результат FShaderHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–426

```
425 Возвращает FShaderHash()
```

<a id="sym-1525574"></a>

## FShaderMapResource::BeginCreateAllShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 428 · prototype

```
void FShaderMapResource::BeginCreateAllShaders()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522688)

<a id="sym-1525575"></a>

## FShaderMapResource::GetRayTracingHitGroupLibrary

Source/Runtime/RenderCore/Public/Shader.h, строка 431 · prototype

```
void FShaderMapResource::GetRayTracingHitGroupLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingHitGroupShaders,FRHIRayTracingShader * DefaultShader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522662)

<a id="sym-1525576"></a>

## FShaderMapResource::GetRayTracingCallableShaderLibrary

Source/Runtime/RenderCore/Public/Shader.h, строка 432 · prototype

```
void FShaderMapResource::GetRayTracingCallableShaderLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingCallableShaders,FRHIRayTracingShader * DefaultShader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522663)

<a id="sym-1525577"></a>

## FShaderMapResource::GetRayTracingMissShaderLibrary

Source/Runtime/RenderCore/Public/Shader.h, строка 433 · prototype

```
void FShaderMapResource::GetRayTracingMissShaderLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingMissShaders,FRHIRayTracingShader * DefaultShader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522664)

<a id="sym-1525578"></a>

## FShaderMapResource::GetRayTracingHitGroupLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 435 · function

```
uint32 FShaderMapResource::GetRayTracingHitGroupLibraryIndex(int32 ShaderIndex)
```

AST · строки 435–440

```
437 Объявляет — FRHIShader* Shader = GetShader(ShaderIndex);
438 Вызывает checkSlow(Shader->GetFrequency() == SF_RayHitGroup)
439 Возвращает RayTracingLibraryIndices[ShaderIndex]
```

<a id="sym-1525579"></a>

## FShaderMapResource::GetRayTracingCallableShaderLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 442 · function

```
uint32 FShaderMapResource::GetRayTracingCallableShaderLibraryIndex(int32 ShaderIndex)
```

AST · строки 442–447

```
444 Объявляет — FRHIShader* Shader = GetShader(ShaderIndex);
445 Вызывает checkSlow(Shader->GetFrequency() == SF_RayCallable)
446 Возвращает RayTracingLibraryIndices[ShaderIndex]
```

<a id="sym-1525580"></a>

## FShaderMapResource::GetRayTracingMissShaderLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 449 · function

```
uint32 FShaderMapResource::GetRayTracingMissShaderLibraryIndex(int32 ShaderIndex)
```

AST · строки 449–454

```
451 Объявляет — FRHIShader* Shader = GetShader(ShaderIndex);
452 Вызывает checkSlow(Shader->GetFrequency() == SF_RayMiss)
453 Возвращает RayTracingLibraryIndices[ShaderIndex]
```

<a id="sym-1525581"></a>

## FShaderMapResource::GetSizeBytes

Source/Runtime/RenderCore/Public/Shader.h, строка 457 · prototype

```
uint32 FShaderMapResource::GetSizeBytes() const
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525582"></a>

## FShaderMapResource::FShaderMapResource

Source/Runtime/RenderCore/Public/Shader.h, строка 460 · prototype

```
FShaderMapResource::FShaderMapResource(EShaderPlatform InPlatform,int32 NumShaders)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522681)

<a id="sym-1525583"></a>

## FShaderMapResource::~FShaderMapResource

Source/Runtime/RenderCore/Public/Shader.h, строка 461 · prototype

```
FShaderMapResource::~FShaderMapResource()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522682)

<a id="sym-1525584"></a>

## FShaderMapResource::GetAllocatedSize

Source/Runtime/RenderCore/Public/Shader.h, строка 463 · function

```
SIZE_T FShaderMapResource::GetAllocatedSize() const
```

AST · строки 463–470

```
465 Объявляет — SIZE_T Size = NumRHIShaders * sizeof(std::atomic<FRHIShader*>);
466 Ветка препроцессора — #if RHI_RAYTRACING
467   Обновляет Size операцией += с RayTracingLibraryIndices.GetAllocatedSize()
469 Возвращает Size
```

<a id="sym-1525585"></a>

## FShaderMapResource::CreateRHIShaderOrCrash

Source/Runtime/RenderCore/Public/Shader.h, строка 473 · prototype

```
FRHIShader * FShaderMapResource::CreateRHIShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525586"></a>

## FShaderMapResource::ReleasePreloadedShaderCode

Source/Runtime/RenderCore/Public/Shader.h, строка 476 · function

```
void FShaderMapResource::ReleasePreloadedShaderCode(int32 ShaderIndex)
```

Границы Ctags · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-1525587"></a>

## FShaderMapResource::TryRelease

Source/Runtime/RenderCore/Public/Shader.h, строка 478 · function

```
bool FShaderMapResource::TryRelease()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–478

```
478 Возвращает true
```

<a id="sym-1525588"></a>

## FShaderMapResource::ReleaseShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 481 · prototype

```
void FShaderMapResource::ReleaseShaders()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522686)

Комментарий исходника

```
Releases all RHI shaders. This retains the internal array so that new RHI shaders can be created again, for example when a shadermap resource is being transferred to a new shader library instance.
```

<a id="sym-1525589"></a>

## FShaderMapResource::ExchangeShader

Source/Runtime/RenderCore/Public/Shader.h, строка 484 · function

```
FRHIShader * FShaderMapResource::ExchangeShader(int32 ShaderIndex,FRHIShader * Shader)
```

AST · строки 484–487

```
486 Возвращает RHIShaders[ShaderIndex].exchange(Shader, std::memory_order_acquire)
```

<a id="sym-1525590"></a>

## FShaderMapResource::CreateShaderOrCrash

Source/Runtime/RenderCore/Public/Shader.h, строка 492 · prototype

```
FRHIShader * FShaderMapResource::CreateShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522690)

Комментарий исходника

```
Creates an entry in RHIShaders array and registers it among the raytracing libs if needed. Created shader is returned.
```

<a id="sym-1525591"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::ConditionalSetSymbolBuffer

Source/Runtime/RenderCore/Public/Shader.h, строка 524 · prototype

```
void FShaderMapResourceCode::FShaderEditorOnlyDataEntry::ConditionalSetSymbolBuffer(FCompressedBuffer InSymbols)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522672)

Комментарий исходника

```
Sets the symbols for this entry to the given buffer if either unset or the hash of the new buffer is "less" than the hash of the stored buffer.
This is done purely for determinism's sake (we always want to store the same copy of symbols in the editoronly data for any given shader bytecode).
```

<a id="sym-1525592"></a>

## FShaderMapResourceCode::operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 544 · function

```
FArchive & FShaderMapResourceCode::operator <<(FArchive & Ar,FShaderEditorOnlyDataEntry & Entry)
```

Границы Ctags · строки 544–547

```
546 Возвращает Ar << Entry.DebugInfo << Entry.ShaderTypeHashes << Entry.ShaderStatistics
```

<a id="sym-1525593"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry

Source/Runtime/RenderCore/Public/Shader.h, строка 552 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry()
```

Явное объявление · строки 552–552

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525594"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry

Source/Runtime/RenderCore/Public/Shader.h, строка 553 · prototype

```
FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry(FShaderEditorOnlyDataEntry &&)
```

Явное объявление · строки 553–553

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525595"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry

Source/Runtime/RenderCore/Public/Shader.h, строка 554 · prototype

```
FShaderMapResourceCode::FShaderEditorOnlyDataEntry::FShaderEditorOnlyDataEntry(const FShaderEditorOnlyDataEntry &)
```

Явное объявление · строки 554–554

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525596"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::operator =

Source/Runtime/RenderCore/Public/Shader.h, строка 555 · prototype

```
FShaderEditorOnlyDataEntry & FShaderMapResourceCode::FShaderEditorOnlyDataEntry::operator =(FShaderEditorOnlyDataEntry &&)
```

Явное объявление · строки 555–555

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1525597"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::operator =

Source/Runtime/RenderCore/Public/Shader.h, строка 556 · prototype

```
FShaderEditorOnlyDataEntry & FShaderMapResourceCode::FShaderEditorOnlyDataEntry::operator =(const FShaderEditorOnlyDataEntry &)
```

Явное объявление · строки 556–556

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1525598"></a>

## FShaderMapResourceCode::FShaderMapResourceCode

Source/Runtime/RenderCore/Public/Shader.h, строка 561 · function

```
FShaderMapResourceCode::FShaderMapResourceCode()
```

AST · строки 561–561

```
561 Пустое тело функции.
```

<a id="sym-1525599"></a>

## FShaderMapResourceCode::FShaderMapResourceCode

Source/Runtime/RenderCore/Public/Shader.h, строка 562 · prototype

```
FShaderMapResourceCode::FShaderMapResourceCode(const FShaderMapResourceCode & Other)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522667)

<a id="sym-1525600"></a>

## FShaderMapResourceCode::~FShaderMapResourceCode

Source/Runtime/RenderCore/Public/Shader.h, строка 563 · prototype

```
FShaderMapResourceCode::~FShaderMapResourceCode()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522668)

<a id="sym-1525601"></a>

## FShaderMapResourceCode::Finalize

Source/Runtime/RenderCore/Public/Shader.h, строка 565 · prototype

```
void FShaderMapResourceCode::Finalize()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522669)

<a id="sym-1525602"></a>

## FShaderMapResourceCode::Serialize

Source/Runtime/RenderCore/Public/Shader.h, строка 567 · prototype

```
void FShaderMapResourceCode::Serialize(FShaderSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522679)

<a id="sym-1525603"></a>

## FShaderMapResourceCode::NotifyShadersCompiled

Source/Runtime/RenderCore/Public/Shader.h, строка 569 · prototype

```
void FShaderMapResourceCode::NotifyShadersCompiled(FName FormatName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522680)

<a id="sym-1525604"></a>

## FShaderMapResourceCode::GetSizeBytes

Source/Runtime/RenderCore/Public/Shader.h, строка 572 · prototype

```
uint32 FShaderMapResourceCode::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522670)

<a id="sym-1525605"></a>

## FShaderMapResourceCode::AddShaderCompilerOutput

Source/Runtime/RenderCore/Public/Shader.h, строка 574 · prototype

```
void FShaderMapResourceCode::AddShaderCompilerOutput(const FShaderCompilerOutput & Output,const FShaderCompileJobKey & Key,FString DebugInfo=FString ())
```

[Разбор связанной реализации](symbols-1523.md#sym-1522673)

<a id="sym-1525606"></a>

## FShaderMapResourceCode::FindShaderIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 576 · prototype

```
int32 FShaderMapResourceCode::FindShaderIndex(const FShaderHash & InHash) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522671)

<a id="sym-1525607"></a>

## FShaderMapResourceCode::AddEditorOnlyData

Source/Runtime/RenderCore/Public/Shader.h, строка 579 · prototype

```
void FShaderMapResourceCode::AddEditorOnlyData(int32 Index,const FString & DebugName,uint64 ShaderTypeHash,FCompressedBuffer InSymbols,TArray<FGenericShaderStat> && ShaderStatistics,const FString & DebugInfo=FString ())
```

[Разбор связанной реализации](symbols-1523.md#sym-1522674)

<a id="sym-1525608"></a>

## FShaderMapResourceCode::UpdateEditorOnlyData

Source/Runtime/RenderCore/Public/Shader.h, строка 580 · prototype

```
void FShaderMapResourceCode::UpdateEditorOnlyData(int32 Index,const FString & DebugName,uint64 ShaderTypeHash,FCompressedBuffer InSymbols,const FString & DebugInfo)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522675)

<a id="sym-1525609"></a>

## FShaderMapResourceCode::LogShaderCompilerWarnings

Source/Runtime/RenderCore/Public/Shader.h, строка 583 · function

```
void FShaderMapResourceCode::LogShaderCompilerWarnings()
```

AST · строки 583–583

```
583 Пустое тело функции.
```

<a id="sym-1525610"></a>

## FShaderMapResourceCode::ToString

Source/Runtime/RenderCore/Public/Shader.h, строка 586 · prototype

```
void FShaderMapResourceCode::ToString(FStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522678)

<a id="sym-1525611"></a>

## FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData

Source/Runtime/RenderCore/Public/Shader.h, строка 601 · prototype

```
void FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData(int32 Index,const TArray<FGenericShaderStat> & ShaderStatistics)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522676)

Комментарий исходника

```
Given an existing shader entry and a new set of shader statistics determine if the shader stats match.
This is to prevent non-determinism issues.
```

<a id="sym-1525612"></a>

## FShaderMapResource_InlineCode::FShaderMapResource_InlineCode

Source/Runtime/RenderCore/Public/Shader.h, строка 608 · function

```
FShaderMapResource_InlineCode::FShaderMapResource_InlineCode(EShaderPlatform InPlatform,FShaderMapResourceCode * InCode)
```

AST · строки 608–611

```
609 Инициализирует — : FShaderMapResource(InPlatform, InCode->ShaderCodeResources.Num()) , Code(InCode)
611 Пустое тело функции.
```

<a id="sym-1525613"></a>

## FShaderMapResource_InlineCode::GetShaderHash

Source/Runtime/RenderCore/Public/Shader.h, строка 614 · prototype

```
FShaderHash FShaderMapResource_InlineCode::GetShaderHash(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522691)

Комментарий исходника

```
FShaderMapResource interface
```

<a id="sym-1525614"></a>

## FShaderMapResource_InlineCode::CreateRHIShaderOrCrash

Source/Runtime/RenderCore/Public/Shader.h, строка 615 · prototype

```
FRHIShader * FShaderMapResource_InlineCode::CreateRHIShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522692)

<a id="sym-1525615"></a>

## FShaderMapResource_InlineCode::GetFriendlyName

Source/Runtime/RenderCore/Public/Shader.h, строка 616 · function

```
FString FShaderMapResource_InlineCode::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "InlineCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает TEXT("InlineCode")
```

<a id="sym-1525616"></a>

## FShaderMapResource_InlineCode::GetSizeBytes

Source/Runtime/RenderCore/Public/Shader.h, строка 617 · prototype

```
uint32 FShaderMapResource_InlineCode::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522693)

<a id="sym-1525617"></a>

## FShaderMapResource_InlineCode::GetShaderSizeBytes

Source/Runtime/RenderCore/Public/Shader.h, строка 619 · prototype

```
uint32 FShaderMapResource_InlineCode::GetShaderSizeBytes(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522694)

<a id="sym-1525618"></a>

## FShaderMapPointerTable::AddIndexedPointer

Source/Runtime/RenderCore/Public/Shader.h, строка 627 · prototype

```
int32 FShaderMapPointerTable::AddIndexedPointer(const FTypeLayoutDesc & TypeDesc,void * Ptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521461)

<a id="sym-1525619"></a>

## FShaderMapPointerTable::GetIndexedPointer

Source/Runtime/RenderCore/Public/Shader.h, строка 628 · prototype

```
void * FShaderMapPointerTable::GetIndexedPointer(const FTypeLayoutDesc & TypeDesc,uint32 i) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521462)

<a id="sym-1525620"></a>

## FShaderMapPointerTable::Clone

Source/Runtime/RenderCore/Public/Shader.h, строка 630 · function

```
FShaderMapPointerTable * FShaderMapPointerTable::Clone() const
```

AST · строки 630–630

```
630 Возвращает new FShaderMapPointerTable(*this)
```

<a id="sym-1525621"></a>

## FShaderMapPointerTable::SaveToArchive

Source/Runtime/RenderCore/Public/Shader.h, строка 632 · prototype

```
void FShaderMapPointerTable::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521463)

<a id="sym-1525622"></a>

## FShaderMapPointerTable::LoadFromArchive

Source/Runtime/RenderCore/Public/Shader.h, строка 633 · prototype

```
bool FShaderMapPointerTable::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521464)

<a id="sym-1525623"></a>

## FShaderKey::FShaderKey

Source/Runtime/RenderCore/Public/Shader.h, строка 644 · function

```
FShaderKey::FShaderKey(const FShaderHash & InMaterialShaderMapHash,const FShaderPipelineType * InShaderPipeline,FVertexFactoryType * InVertexFactoryType,int32 PermutationId,EShaderPlatform InPlatform)
```

AST · строки 644–650

```
645 Инициализирует — : VertexFactoryType(InVertexFactoryType) , ShaderPipeline(InShaderPipeline) , MaterialShaderMapHash(InMaterialShaderMapHash) , PermutationId(PermutationId) , Platform(InPlatform)
650 Пустое тело функции.
```

<a id="sym-1525624"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 652 · function

```
uint32 GetTypeHash(const FShaderKey & Id)
```

AST · строки 652–658

```
654 Возвращает HashCombine( HashCombine(GetTypeHash(Id.MaterialShaderMapHash), GetTypeHash(Id.Platform)), HashCombine(GetTypeHash(Id.VertexFactoryType), uint32(Id.PermutationId)))
```

<a id="sym-1525625"></a>

## operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 660 · function

```
bool operator ==(const FShaderKey & X,const FShaderKey & Y)
```

AST · строки 660–667

```
662 Возвращает X.MaterialShaderMapHash == Y.MaterialShaderMapHash && X.ShaderPipeline == Y.ShaderPipeline && X.VertexFactoryType == Y.VertexFactoryType && X.PermutationId == Y.PermutationId && X.Platform == Y.Platform
```

<a id="sym-1525626"></a>

## FShaderId::FShaderId

Source/Runtime/RenderCore/Public/Shader.h, строка 685 · function

```
FShaderId::FShaderId()
```

AST · строки 685–685

```
685 Пустое тело функции.
```

<a id="sym-1525627"></a>

## FShaderId::FShaderId

Source/Runtime/RenderCore/Public/Shader.h, строка 686 · function

```
FShaderId::FShaderId(const FShaderType * InType,uint64 InMaterialShaderMapHash,const FHashedName & InShaderPipeline,const FVertexFactoryType * InVertexFactoryType,int32 InPermutationId,EShaderPlatform InPlatform)
```

AST · строки 686–693

```
687 Инициализирует — : Type(InType) , VFType(InVertexFactoryType) , ShaderPipelineName(InShaderPipeline) , MaterialShaderMapHash(InMaterialShaderMapHash) , PermutationId(InPermutationId) , Platform(InPlatform)
693 Пустое тело функции.
```

<a id="sym-1525628"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 702 · function

```
uint32 GetTypeHash(const FShaderId & Id)
```

AST · строки 702–710

```
704 Возвращает HashCombine( GetTypeHash(Id.Type), HashCombine(GetTypeHash(Id.VFType), HashCombine(GetTypeHash(Id.ShaderPipelineName), HashCombine(GetTypeHash(Id.MaterialShaderMapHash), HashCombine(GetTypeHash(Id.PermutationId), GetTypeHash(Id.Platform))))))
```

<a id="sym-1525629"></a>

## operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 712 · function

```
bool operator ==(const FShaderId & X,const FShaderId & Y)
```

AST · строки 712–720

```
714 Возвращает X.Type == Y.Type && X.MaterialShaderMapHash == Y.MaterialShaderMapHash && X.ShaderPipelineName == Y.ShaderPipelineName && X.VFType == Y.VFType && X.PermutationId == Y.PermutationId && X.Platform == Y.Platform
```

<a id="sym-1525630"></a>

## operator !=

Source/Runtime/RenderCore/Public/Shader.h, строка 722 · function

```
bool operator !=(const FShaderId & X,const FShaderId & Y)
```

AST · строки 722–725

```
724 Возвращает !(X == Y)
```

<a id="sym-1525631"></a>

## FShaderParameterBindings::FParameter::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/Shader.h, строка 738 · prototype

```
FShaderParameterBindings::FParameter::DECLARE_INLINE_TYPE_LAYOUT(FParameter,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1525632"></a>

## FShaderParameterBindings::FParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 740 · prototype

```
FShaderParameterBindings::FParameter::LAYOUT_FIELD(uint16,BufferIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525633"></a>

## FShaderParameterBindings::FParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 741 · prototype

```
FShaderParameterBindings::FParameter::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525634"></a>

## FShaderParameterBindings::FParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 742 · prototype

```
FShaderParameterBindings::FParameter::LAYOUT_FIELD(uint16,ByteOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525635"></a>

## FShaderParameterBindings::FParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 743 · prototype

```
FShaderParameterBindings::FParameter::LAYOUT_FIELD(uint16,ByteSize)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525636"></a>

## FShaderParameterBindings::FResourceParameter::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/Shader.h, строка 748 · prototype

```
FShaderParameterBindings::FResourceParameter::DECLARE_INLINE_TYPE_LAYOUT(FResourceParameter,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1525637"></a>

## FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 749 · prototype

```
FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD(uint16,ByteOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525638"></a>

## FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 750 · prototype

```
FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD(uint8,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525639"></a>

## FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 751 · prototype

```
FShaderParameterBindings::FResourceParameter::LAYOUT_FIELD(EUniformBufferBaseType,BaseType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525640"></a>

## FShaderParameterBindings::FBindlessResourceParameter::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/Shader.h, строка 756 · prototype

```
FShaderParameterBindings::FBindlessResourceParameter::DECLARE_INLINE_TYPE_LAYOUT(FBindlessResourceParameter,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1525641"></a>

## FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 757 · prototype

```
FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD(uint16,ByteOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525642"></a>

## FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 758 · prototype

```
FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD(uint16,GlobalConstantOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525643"></a>

## FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 759 · prototype

```
FShaderParameterBindings::FBindlessResourceParameter::LAYOUT_FIELD(EUniformBufferBaseType,BaseType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525644"></a>

## FShaderParameterBindings::FParameterStructReference::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/Shader.h, строка 764 · prototype

```
FShaderParameterBindings::FParameterStructReference::DECLARE_INLINE_TYPE_LAYOUT(FParameterStructReference,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1525645"></a>

## FShaderParameterBindings::FParameterStructReference::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 765 · prototype

```
FShaderParameterBindings::FParameterStructReference::LAYOUT_FIELD(uint16,BufferIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525646"></a>

## FShaderParameterBindings::FParameterStructReference::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 766 · prototype

```
FShaderParameterBindings::FParameterStructReference::LAYOUT_FIELD(uint16,ByteOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525647"></a>

## FShaderParameterBindings::BindForLegacyShaderParameters

Source/Runtime/RenderCore/Public/Shader.h, строка 773 · prototype

```
void FShaderParameterBindings::BindForLegacyShaderParameters(const FShader * Shader,int32 PermutationId,const FShaderParameterMap & ParameterMaps,const FShaderParametersMetadata & StructMetaData,bool bShouldBindEverything=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522480)

<a id="sym-1525648"></a>

## FShaderParameterBindings::BindForRootShaderParameters

Source/Runtime/RenderCore/Public/Shader.h, строка 774 · prototype

```
void FShaderParameterBindings::BindForRootShaderParameters(const FShader * Shader,int32 PermutationId,const FShaderParameterMap & ParameterMaps)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522481)

<a id="sym-1525649"></a>

## FShaderParameterBindings::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 776 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD(TMemoryImageArray<FParameter>,Parameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525650"></a>

## FShaderParameterBindings::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 777 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD(TMemoryImageArray<FResourceParameter>,ResourceParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525651"></a>

## FShaderParameterBindings::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 778 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD(TMemoryImageArray<FBindlessResourceParameter>,BindlessResourceParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525652"></a>

## FShaderParameterBindings::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 779 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD(TMemoryImageArray<FParameterStructReference>,GraphUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525653"></a>

## FShaderParameterBindings::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 780 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD(TMemoryImageArray<FParameterStructReference>,ParameterReferences)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525654"></a>

## FShaderParameterBindings::LAYOUT_FIELD_INITIALIZED

Source/Runtime/RenderCore/Public/Shader.h, строка 786 · prototype

```
FShaderParameterBindings::LAYOUT_FIELD_INITIALIZED(uint16,RootParameterBufferIndex,FShaderParameterBindings::kInvalidBufferIndex)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
Buffer index of FShaderParametersMetadata::kRootUniformBufferBindingName
```

<a id="sym-1525655"></a>

## GetParameterIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 790 · function

```
int16 GetParameterIndex(const FShaderParameterBindings::FResourceParameter & Parameter)
```

AST · строки 790–790

```
790 Возвращает Parameter.BaseIndex
```

<a id="sym-1525656"></a>

## GetParameterIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 791 · function

```
int16 GetParameterIndex(const FShaderParameterBindings::FBindlessResourceParameter & Parameter)
```

AST · строки 791–791

```
791 Возвращает Parameter.GlobalConstantOffset
```

<a id="sym-1525657"></a>

## GetParameterIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 792 · function

```
int16 GetParameterIndex(const FShaderParameterBindings::FParameterStructReference & Parameter)
```

AST · строки 792–792

```
792 Возвращает Parameter.BufferIndex
```

<a id="sym-1525658"></a>

## GetShaderPermutationFlags

Source/Runtime/RenderCore/Public/Shader.h, строка 802 · prototype

```
EShaderPermutationFlags GetShaderPermutationFlags(const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521524)

Комментарий исходника

```
Get the shader permutation flags associated with a platform layout.
```

<a id="sym-1525659"></a>

## SetAdditionalShaderPermutationFlags

Source/Runtime/RenderCore/Public/Shader.h, строка 804 · prototype

```
void SetAdditionalShaderPermutationFlags(EShaderPermutationFlags AdditionalFlags)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521523)

Комментарий исходника

```
Set global additional flags that are always added in GetShaderPermutationFlags(). Expected to be called once at startup.
```

<a id="sym-1525660"></a>

## Freeze::IntrinsicToString

Source/Runtime/RenderCore/Public/Shader.h, строка 808 · prototype

```
void Freeze::IntrinsicToString(const TIndexedPtr<FShaderType> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521416)

<a id="sym-1525661"></a>

## Freeze::IntrinsicToString

Source/Runtime/RenderCore/Public/Shader.h, строка 809 · prototype

```
void Freeze::IntrinsicToString(const TIndexedPtr<FVertexFactoryType> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521417)

<a id="sym-1525662"></a>

## FShader::FShader

Source/Runtime/RenderCore/Public/Shader.h, строка 832 · prototype

```
FShader::FShader()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521466)

Комментарий исходника

```
Used to construct a shader for deserialization.
This still needs to initialize members to safe values since FShaderType::GenerateSerializationHistory uses this constructor.
```

<a id="sym-1525663"></a>

## FShader::FShader

Source/Runtime/RenderCore/Public/Shader.h, строка 837 · prototype

```
FShader::FShader(const CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521467)

Комментарий исходника

```
Construct a shader from shader compiler output.
```

<a id="sym-1525664"></a>

## FShader::~FShader

Source/Runtime/RenderCore/Public/Shader.h, строка 839 · prototype

```
FShader::~FShader()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521468)

<a id="sym-1525665"></a>

## FShader::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/Shader.h, строка 842 · function

```
void FShader::ModifyCompilationEnvironment(const FShaderPermutationParameters &,FShaderCompilerEnvironment &)
```

AST · строки 842–842

```
842 Пустое тело функции.
```

<a id="sym-1525666"></a>

## FShader::GetShaderBindingLayout

Source/Runtime/RenderCore/Public/Shader.h, строка 845 · function

```
const FShaderBindingLayout * FShader::GetShaderBindingLayout(const FShaderPermutationParameters &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 845–845

```
845 Возвращает nullptr
```

<a id="sym-1525667"></a>

## FShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 848 · function

```
bool FShader::ShouldCompilePermutation(const FShaderPermutationParameters &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 848–848

```
848 Возвращает true
```

<a id="sym-1525668"></a>

## FShader::ShouldPrecachePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 851 · function

```
EShaderPermutationPrecacheRequest FShader::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters)
```

AST · строки 851–851

```
851 Возвращает EShaderPermutationPrecacheRequest::Precached
```

<a id="sym-1525669"></a>

## FShader::ValidateCompiledResult

Source/Runtime/RenderCore/Public/Shader.h, строка 854 · function

```
bool FShader::ValidateCompiledResult(EShaderPlatform InPlatform,const FShaderParameterMap & InParameterMap,TArray<FString> & OutError)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 854–854

```
854 Возвращает true
```

<a id="sym-1525670"></a>

## FShader::GetOverrideJobPriority

Source/Runtime/RenderCore/Public/Shader.h, строка 858 · function

```
EShaderCompileJobPriority FShader::GetOverrideJobPriority()
```

AST · строки 858–858

```
858 Возвращает EShaderCompileJobPriority::None
```

<a id="sym-1525671"></a>

## FShader::GetRayTracingPayloadType

Source/Runtime/RenderCore/Public/Shader.h, строка 861 · function

```
ERayTracingPayloadType FShader::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 861–861

```
861 Возвращает static_cast<ERayTracingPayloadType>(0)
```

<a id="sym-1525672"></a>

## FShader::GetHash

Source/Runtime/RenderCore/Public/Shader.h, строка 864 · prototype

```
const FSHAHash & FShader::GetHash() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521475)

Комментарий исходника

```
Returns the hash of the shader file that this shader was compiled with.
```

<a id="sym-1525673"></a>

## FShader::GetVertexFactoryHash

Source/Runtime/RenderCore/Public/Shader.h, строка 866 · prototype

```
const FSHAHash & FShader::GetVertexFactoryHash() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521476)

<a id="sym-1525674"></a>

## FShader::GetOutputHash

Source/Runtime/RenderCore/Public/Shader.h, строка 868 · prototype

```
const FShaderHash & FShader::GetOutputHash() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521474)

<a id="sym-1525675"></a>

## FShader::GetSortKey

Source/Runtime/RenderCore/Public/Shader.h, строка 871 · function

```
uint32 FShader::GetSortKey() const
```

AST · строки 871–871

```
871 Возвращает SortKey
```

<a id="sym-1525676"></a>

## FShader::Finalize

Source/Runtime/RenderCore/Public/Shader.h, строка 873 · prototype

```
void FShader::Finalize(const FShaderMapResourceCode * Code)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521469)

<a id="sym-1525677"></a>

## FShader::GetType

Source/Runtime/RenderCore/Public/Shader.h, строка 876 · function

```
FShaderType * FShader::GetType(const FShaderMapPointerTable & InPointerTable) const
```

Возвращает результат Type.Get с аргументами InPointerTable.ShaderTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает Type.Get(InPointerTable.ShaderTypes)
```

<a id="sym-1525678"></a>

## FShader::GetType

Source/Runtime/RenderCore/Public/Shader.h, строка 877 · function

```
FShaderType * FShader::GetType(const FPointerTableBase * InPointerTable) const
```

Возвращает результат Type.Get с аргументами InPointerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–877

```
877 Возвращает Type.Get(InPointerTable)
```

<a id="sym-1525679"></a>

## FShader::GetVertexFactoryType

Source/Runtime/RenderCore/Public/Shader.h, строка 878 · function

```
FVertexFactoryType * FShader::GetVertexFactoryType(const FShaderMapPointerTable & InPointerTable) const
```

Возвращает результат VFType.Get с аргументами InPointerTable.VFTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–878

```
878 Возвращает VFType.Get(InPointerTable.VFTypes)
```

<a id="sym-1525680"></a>

## FShader::GetVertexFactoryType

Source/Runtime/RenderCore/Public/Shader.h, строка 879 · function

```
FVertexFactoryType * FShader::GetVertexFactoryType(const FPointerTableBase * InPointerTable) const
```

Возвращает результат VFType.Get с аргументами InPointerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает VFType.Get(InPointerTable)
```

<a id="sym-1525681"></a>

## FShader::GetTypeUnfrozen

Source/Runtime/RenderCore/Public/Shader.h, строка 880 · function

```
FShaderType * FShader::GetTypeUnfrozen() const
```

Возвращает результат Type.GetUnfrozen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–880

```
880 Возвращает Type.GetUnfrozen()
```

<a id="sym-1525682"></a>

## FShader::GetResourceIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 881 · function

```
int32 FShader::GetResourceIndex() const
```

AST · строки 881–881

```
881 Вызывает checkSlow(ResourceIndex != INDEX_NONE)
881 Возвращает ResourceIndex
```

<a id="sym-1525683"></a>

## FShader::GetShaderPlatform

Source/Runtime/RenderCore/Public/Shader.h, строка 882 · function

```
EShaderPlatform FShader::GetShaderPlatform() const
```

Возвращает результат Target.GetPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает Target.GetPlatform()
```

<a id="sym-1525684"></a>

## FShader::GetFrequency

Source/Runtime/RenderCore/Public/Shader.h, строка 883 · function

```
EShaderFrequency FShader::GetFrequency() const
```

Возвращает результат Target.GetFrequency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает Target.GetFrequency()
```

<a id="sym-1525685"></a>

## FShader::GetTarget

Source/Runtime/RenderCore/Public/Shader.h, строка 884 · function

```
const FShaderTarget FShader::GetTarget() const
```

AST · строки 884–884

```
884 Возвращает Target
```

<a id="sym-1525686"></a>

## FShader::IsFrozen

Source/Runtime/RenderCore/Public/Shader.h, строка 885 · function

```
bool FShader::IsFrozen() const
```

Возвращает результат Type.IsFrozen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает Type.IsFrozen()
```

<a id="sym-1525687"></a>

## FShader::GetNumInstructions

Source/Runtime/RenderCore/Public/Shader.h, строка 888 · function

```
uint32 FShader::GetNumInstructions() const
```

AST · строки 888–888

```
888 Возвращает NumInstructions
```

<a id="sym-1525688"></a>

## FShader::GetNumTextureSamplers

Source/Runtime/RenderCore/Public/Shader.h, строка 889 · function

```
uint32 FShader::GetNumTextureSamplers() const
```

AST · строки 889–889

```
889 Возвращает NumTextureSamplers
```

<a id="sym-1525689"></a>

## FShader::GetCodeSize

Source/Runtime/RenderCore/Public/Shader.h, строка 890 · function

```
uint32 FShader::GetCodeSize() const
```

AST · строки 890–890

```
890 Возвращает CodeSize
```

<a id="sym-1525690"></a>

## FShader::SetNumInstructions

Source/Runtime/RenderCore/Public/Shader.h, строка 891 · function

```
void FShader::SetNumInstructions(uint32 Value)
```

Выполняет присваивание NumInstructions из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 891–891

```
891 Записывает в NumInstructions значение Value
```

<a id="sym-1525691"></a>

## FShader::GetNumInstructions

Source/Runtime/RenderCore/Public/Shader.h, строка 893 · function

```
uint32 FShader::GetNumInstructions() const
```

AST · строки 893–893

```
893 Возвращает 0u
```

<a id="sym-1525692"></a>

## FShader::GetNumTextureSamplers

Source/Runtime/RenderCore/Public/Shader.h, строка 894 · function

```
uint32 FShader::GetNumTextureSamplers() const
```

AST · строки 894–894

```
894 Возвращает 0u
```

<a id="sym-1525693"></a>

## FShader::GetCodeSize

Source/Runtime/RenderCore/Public/Shader.h, строка 895 · function

```
uint32 FShader::GetCodeSize() const
```

AST · строки 895–895

```
895 Возвращает 0u
```

<a id="sym-1525694"></a>

## FShader::SetNumInstructions

Source/Runtime/RenderCore/Public/Shader.h, строка 896 · function

```
void FShader::SetNumInstructions(uint32 Value)
```

AST · строки 896–896

```
896 Пустое тело функции.
```

<a id="sym-1525695"></a>

## FShader::GetUniformBufferParameter

Source/Runtime/RenderCore/Public/Shader.h, строка 901 · function

```
const TShaderUniformBufferParameter<UniformBufferStructType> & FShader::GetUniformBufferParameter() const
```

Границы Ctags · строки 901–905

```
903 Объявляет — const FShaderUniformBufferParameter& FoundParameter = GetUniformBufferParameter(UniformBufferStructType::FTypeInfo::GetStructMetadata());
904 Возвращает static_cast<const TShaderUniformBufferParameter<UniformBufferStructType>&>(FoundParameter)
```

<a id="sym-1525696"></a>

## FShader::GetUniformBufferParameter

Source/Runtime/RenderCore/Public/Shader.h, строка 908 · function

```
const FShaderUniformBufferParameter & FShader::GetUniformBufferParameter(const FShaderParametersMetadata * SearchStruct) const
```

Границы Ctags · строки 908–913

```
910 Объявляет — const FHashedName SearchName = SearchStruct->GetShaderVariableHashedName();
912 Возвращает GetUniformBufferParameter(SearchName)
```

<a id="sym-1525697"></a>

## FShader::GetUniformBufferParameter

Source/Runtime/RenderCore/Public/Shader.h, строка 916 · function

```
const FShaderUniformBufferParameter & FShader::GetUniformBufferParameter(const FHashedName SearchName) const
```

Границы Ctags · строки 916–942

```
918 Объявляет — int32 FoundIndex = INDEX_NONE;
919 Объявляет — TArrayView<const FHashedName> UniformBufferParameterStructsView(UniformBufferParameterStructs);
920 Цикл — for (int32 StructIndex = 0, Count = UniformBufferParameterStructsView.Num(); StructIndex < Count; StructIndex++)
922   Если (UniformBufferParameterStructsView[StructIndex] == SearchName)
924     Записывает в FoundIndex значение StructIndex
925     Выходит из ближайшего цикла или switch — break;
929 Если (FoundIndex != INDEX_NONE)
931   Объявляет — const FShaderUniformBufferParameter& FoundParameter = UniformBufferParameters[FoundIndex];
932   Возвращает FoundParameter
934 Иначе
939   Объявляет — static FShaderUniformBufferParameter UnboundParameter;
940   Возвращает UnboundParameter
```

<a id="sym-1525698"></a>

## FShader::FindAutomaticallyBoundUniformBufferStruct

Source/Runtime/RenderCore/Public/Shader.h, строка 944 · prototype

```
const FShaderParametersMetadata * FShader::FindAutomaticallyBoundUniformBufferStruct(int32 BaseIndex) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521478)

<a id="sym-1525699"></a>

## FShader::DumpDebugInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 946 · prototype

```
void FShader::DumpDebugInfo(const FShaderMapPointerTable & InPtrTable)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521479)

<a id="sym-1525700"></a>

## FShader::SaveShaderStableKeys

Source/Runtime/RenderCore/Public/Shader.h, строка 949 · prototype

```
void FShader::SaveShaderStableKeys(const FShaderMapPointerTable & InPtrTable,EShaderPlatform TargetShaderPlatform,int32 PermutationId,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521480)

<a id="sym-1525701"></a>

## FShader::GetRootParametersMetadata

Source/Runtime/RenderCore/Public/Shader.h, строка 953 · function

```
const FShaderParametersMetadata * FShader::GetRootParametersMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 953–956

```
955 Возвращает nullptr
```

<a id="sym-1525702"></a>

## FShader::BuildParameterMapInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 959 · prototype

```
void FShader::BuildParameterMapInfo(const TMap<FString,FParameterAllocation> & ParameterMap)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521471)

<a id="sym-1525703"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 962 · prototype

```
FShader::LAYOUT_FIELD(FShaderParameterBindings,Bindings)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525704"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 963 · prototype

```
FShader::LAYOUT_FIELD(FShaderParameterMapInfo,ParameterMapInfo)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525705"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 966 · prototype

```
FShader::LAYOUT_FIELD(TMemoryImageArray<FHashedName>,UniformBufferParameterStructs)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525706"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 967 · prototype

```
FShader::LAYOUT_FIELD(TMemoryImageArray<FShaderUniformBufferParameter>,UniformBufferParameters)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525707"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 973 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(FShaderHash,OutputHash)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Hash of the compiled output from this shader and the resulting parameter map.
This is used to find a matching resource.
```

<a id="sym-1525708"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 976 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(FSHAHash,VFSourceHash)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Vertex factory source hash, stored so that an FShaderId can be constructed from this shader.
```

<a id="sym-1525709"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 979 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(FSHAHash,SourceHash)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Hash of this shader's source files generated at compile time, and stored to allow creating an FShaderId.
```

<a id="sym-1525710"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 982 · prototype

```
FShader::LAYOUT_FIELD(TIndexedPtr<FShaderType>,Type)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525711"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 984 · prototype

```
FShader::LAYOUT_FIELD(TIndexedPtr<FVertexFactoryType>,VFType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525712"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 987 · prototype

```
FShader::LAYOUT_FIELD(FShaderTarget,Target)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Target platform and frequency.
```

<a id="sym-1525713"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 990 · prototype

```
FShader::LAYOUT_FIELD(int32,ResourceIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Index of this shader within the FShaderMapResource
```

<a id="sym-1525714"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 993 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(uint32,NumInstructions)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
The number of instructions the shader takes to execute.
```

<a id="sym-1525715"></a>

## FShader::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 996 · prototype

```
FShader::LAYOUT_FIELD(uint32,SortKey)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Truncated version of OutputHash, intended for sorting. Not suitable for unique shader identification.
```

<a id="sym-1525716"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 999 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(uint32,NumTextureSamplers)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Number of texture samplers the shader uses.
```

<a id="sym-1525717"></a>

## FShader::LAYOUT_FIELD_EDITORONLY

Source/Runtime/RenderCore/Public/Shader.h, строка 1002 · prototype

```
FShader::LAYOUT_FIELD_EDITORONLY(uint32,CodeSize)
```

[Одноимённые определения макроса](macros.md#macro-1509)

Комментарий исходника

```
Size of shader's compiled code
```

<a id="sym-1525718"></a>

## GetTypeLayoutDesc

Source/Runtime/RenderCore/Public/Shader.h, строка 1005 · prototype

```
const FTypeLayoutDesc & GetTypeLayoutDesc(const FPointerTableBase * PtrTable,const FShader & Shader)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521477)

<a id="sym-1525719"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1011 · function

```
TShaderRefBase::TShaderRefBase()
```

AST · строки 1011–1011

```
1011 Инициализирует — : ShaderContent(nullptr), ShaderMap(nullptr)
1011 Пустое тело функции.
```

<a id="sym-1525720"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1012 · function

```
TShaderRefBase::TShaderRefBase(ShaderType * InShader,const FShaderMapBase & InShaderMap)
```

AST · строки 1012–1012

```
1012 Инициализирует — : ShaderContent(InShader), ShaderMap(&InShaderMap)
1012 Вызывает checkSlow(InShader)
```

<a id="sym-1525721"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1013 · function

```
TShaderRefBase::TShaderRefBase(ShaderType * InShader,const FShaderMapBase & InShaderMap,const FSpecializationContainerType & InSpecConsts)
```

AST · строки 1013–1014

```
1014 Инициализирует — : ShaderContent(InShader), ShaderMap(&InShaderMap), SpecConsts(InSpecConsts)
1014 Вызывает checkSlow(InShader)
```

<a id="sym-1525722"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1015 · prototype

```
TShaderRefBase::TShaderRefBase(const TShaderRefBase &)
```

Явное объявление · строки 1015–1015

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525723"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1018 · function

```
TShaderRefBase::TShaderRefBase(const TShaderRefBase<OtherShaderType,OtherPointerTableType> & Rhs)
```

AST · строки 1018–1018

```
1018 Инициализирует — : ShaderContent(Rhs.GetShader()), ShaderMap(Rhs.GetShaderMap()), SpecConsts(Rhs.GetSpecializationConstants())
1018 Пустое тело функции.
```

<a id="sym-1525724"></a>

## TShaderRefBase::operator =

Source/Runtime/RenderCore/Public/Shader.h, строка 1020 · prototype

```
TShaderRefBase & TShaderRefBase::operator =(const TShaderRefBase &)
```

Явное объявление · строки 1020–1020

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1525725"></a>

## TShaderRefBase::operator =

Source/Runtime/RenderCore/Public/Shader.h, строка 1023 · function

```
TShaderRefBase & TShaderRefBase::operator =(const TShaderRefBase<OtherShaderType,OtherPointerTableType> & Rhs)
```

Границы Ctags · строки 1023–1029

```
1025 Записывает в ShaderContent значение Rhs.GetShader()
1026 Записывает в ShaderMap значение Rhs.GetShaderMap()
1027 Записывает в SpecConsts значение Rhs.GetSpecializationConstants()
1028 Возвращает *this
```

<a id="sym-1525726"></a>

## TShaderRefBase::Cast

Source/Runtime/RenderCore/Public/Shader.h, строка 1032 · function

```
TShaderRefBase<ShaderType,PointerTableType> TShaderRefBase::Cast(const TShaderRefBase<OtherShaderType,OtherPointerTableType> & Rhs)
```

AST · строки 1032–1035

```
1034 Возвращает TShaderRefBase<ShaderType, PointerTableType>(static_cast<ShaderType*>(Rhs.GetShader()), Rhs.GetShaderMap(), Rhs.GetSpecializationConstants())
```

<a id="sym-1525727"></a>

## TShaderRefBase::ReinterpretCast

Source/Runtime/RenderCore/Public/Shader.h, строка 1038 · function

```
TShaderRefBase<ShaderType,PointerTableType> TShaderRefBase::ReinterpretCast(const TShaderRefBase<OtherShaderType,OtherPointerTableType> & Rhs)
```

AST · строки 1038–1041

```
1040 Возвращает TShaderRefBase<ShaderType, PointerTableType>(reinterpret_cast<ShaderType*>(Rhs.GetShader()), Rhs.GetShaderMap(), Rhs.GetSpecializationConstants())
```

<a id="sym-1525728"></a>

## TShaderRefBase::IsValid

Source/Runtime/RenderCore/Public/Shader.h, строка 1043 · function

```
bool TShaderRefBase::IsValid() const
```

Результат определяет оператор != для левого операнда ShaderContent и правого операнда nullptr.

AST · строки 1043–1043

```
1043 Возвращает ShaderContent != nullptr
```

<a id="sym-1525729"></a>

## TShaderRefBase::IsNull

Source/Runtime/RenderCore/Public/Shader.h, строка 1044 · function

```
bool TShaderRefBase::IsNull() const
```

Результат определяет оператор == для левого операнда ShaderContent и правого операнда nullptr.

AST · строки 1044–1044

```
1044 Возвращает ShaderContent == nullptr
```

<a id="sym-1525730"></a>

## TShaderRefBase::Reset

Source/Runtime/RenderCore/Public/Shader.h, строка 1046 · function

```
void TShaderRefBase::Reset()
```

AST · строки 1046–1046

```
1046 Записывает в ShaderContent значение nullptr
1046 Записывает в ShaderMap значение nullptr
```

<a id="sym-1525731"></a>

## TShaderRefBase::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1048 · function

```
ShaderType * TShaderRefBase::GetShader() const
```

AST · строки 1048–1048

```
1048 Возвращает ShaderContent
```

<a id="sym-1525732"></a>

## TShaderRefBase::GetShaderMap

Source/Runtime/RenderCore/Public/Shader.h, строка 1049 · function

```
const FShaderMapBase * TShaderRefBase::GetShaderMap() const
```

AST · строки 1049–1049

```
1049 Возвращает ShaderMap
```

<a id="sym-1525733"></a>

## TShaderRefBase::GetShaderMapChecked

Source/Runtime/RenderCore/Public/Shader.h, строка 1050 · function

```
const FShaderMapBase & TShaderRefBase::GetShaderMapChecked() const
```

Границы Ctags · строки 1050–1050

```
1050 Вызывает check(ShaderMap)
1050 Возвращает *ShaderMap
```

<a id="sym-1525734"></a>

## TShaderRefBase::GetType

Source/Runtime/RenderCore/Public/Shader.h, строка 1051 · function

```
FShaderType * TShaderRefBase::GetType() const
```

AST · строки 1051–1051

```
1051 Возвращает ShaderContent->GetType(GetPointerTable())
```

<a id="sym-1525735"></a>

## TShaderRefBase::GetVertexFactoryType

Source/Runtime/RenderCore/Public/Shader.h, строка 1052 · function

```
FVertexFactoryType * TShaderRefBase::GetVertexFactoryType() const
```

AST · строки 1052–1052

```
1052 Возвращает ShaderContent->GetVertexFactoryType(GetPointerTable())
```

<a id="sym-1525736"></a>

## TShaderRefBase::GetResourceChecked

Source/Runtime/RenderCore/Public/Shader.h, строка 1053 · function

```
FShaderMapResource & TShaderRefBase::GetResourceChecked() const
```

Границы Ctags · строки 1053–1053

```
1053 Объявляет — FShaderMapResource* Resource = GetResource();
1053 Вызывает check(Resource)
1053 Возвращает *Resource
```

<a id="sym-1525737"></a>

## TShaderRefBase::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 1054 · prototype

```
const PointerTableType & TShaderRefBase::GetPointerTable() const
```

[Разбор связанной реализации](symbols-1526.md#sym-1525990)

<a id="sym-1525738"></a>

## TShaderRefBase::GetResource

Source/Runtime/RenderCore/Public/Shader.h, строка 1055 · prototype

```
FShaderMapResource * TShaderRefBase::GetResource() const
```

[Разбор связанной реализации](symbols-1526.md#sym-1525991)

<a id="sym-1525739"></a>

## TShaderRefBase::operator ->

Source/Runtime/RenderCore/Public/Shader.h, строка 1057 · function

```
ShaderType * TShaderRefBase::operator ->() const
```

AST · строки 1057–1057

```
1057 Возвращает ShaderContent
```

<a id="sym-1525740"></a>

## TShaderRefBase::GetRHIShaderBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1059 · function

```
FRHIShader * TShaderRefBase::GetRHIShaderBase(EShaderFrequency Frequency,bool bRequired=true) const
```

AST · строки 1059–1074

```
1061 Объявляет — FRHIShader* RHIShader = nullptr;
1062 Если (ShaderContent)
1064   Вызывает checkSlow(ShaderContent->GetFrequency() == Frequency)
1065   Записывает в RHIShader значение GetResourceChecked().GetShader(ShaderContent->GetResourceIndex(), bRequired)
1066   Если (RHIShader == nullptr)
1068     Вызывает UE_LOGF(LogShaders, Log, "Failed to create shader for type %ls with resource index %d.", GetType()->GetName(), ShaderContent->GetResourceIndex())
1069     Возвращает nullptr
1071   Вызывает checkSlow(RHIShader->GetFrequency() == Frequency)
1073 Возвращает RHIShader
```

<a id="sym-1525741"></a>

## TShaderRefBase::GetGraphicsShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1076 · function

```
FRHIGraphicsShader * TShaderRefBase::GetGraphicsShader(bool bRequired=true) const
```

AST · строки 1076–1091

```
1078 Объявляет — FRHIGraphicsShader* RHIShader = nullptr;
1079 Если (ShaderContent)
1081   Вызывает checkSlow(IsValidGraphicsFrequency(ShaderContent->GetFrequency()))
1082   Записывает в RHIShader значение static_cast<FRHIGraphicsShader*>(GetResourceChecked().GetShader(ShaderContent->GetResourceIndex(), bRequired))
1083   Если (RHIShader == nullptr)
1085     Вызывает UE_LOGF(LogShaders, Log, "Failed to create shader for type %ls with resource index %d.", GetType()->GetName(), ShaderContent->GetResourceIndex())
1086     Возвращает nullptr
1088   Вызывает checkSlow(IsValidGraphicsFrequency(RHIShader->GetFrequency()))
1090 Возвращает RHIShader
```

<a id="sym-1525742"></a>

## TShaderRefBase::GetVertexShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1094 · function

```
FRHIVertexShader * TShaderRefBase::GetVertexShader(bool bRequired=true) const
```

AST · строки 1094–1097

```
1096 Возвращает static_cast<FRHIVertexShader*>(GetRHIShaderBase(SF_Vertex, bRequired))
```

<a id="sym-1525743"></a>

## TShaderRefBase::GetMeshShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1099 · function

```
FRHIMeshShader * TShaderRefBase::GetMeshShader() const
```

AST · строки 1099–1102

```
1101 Возвращает static_cast<FRHIMeshShader*>(GetRHIShaderBase(SF_Mesh))
```

<a id="sym-1525744"></a>

## TShaderRefBase::GetAmplificationShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1104 · function

```
FRHIAmplificationShader * TShaderRefBase::GetAmplificationShader() const
```

AST · строки 1104–1107

```
1106 Возвращает static_cast<FRHIAmplificationShader*>(GetRHIShaderBase(SF_Amplification))
```

<a id="sym-1525745"></a>

## TShaderRefBase::GetPixelShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1109 · function

```
FRHIPixelShader * TShaderRefBase::GetPixelShader(bool bRequired=true) const
```

AST · строки 1109–1112

```
1111 Возвращает static_cast<FRHIPixelShader*>(GetRHIShaderBase(SF_Pixel, bRequired))
```

<a id="sym-1525746"></a>

## TShaderRefBase::GetGeometryShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1114 · function

```
FRHIGeometryShader * TShaderRefBase::GetGeometryShader() const
```

AST · строки 1114–1117

```
1116 Возвращает static_cast<FRHIGeometryShader*>(GetRHIShaderBase(SF_Geometry))
```

<a id="sym-1525747"></a>

## TShaderRefBase::GetComputeShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1119 · function

```
FRHIComputeShader * TShaderRefBase::GetComputeShader(bool bRequired=true) const
```

AST · строки 1119–1122

```
1121 Возвращает static_cast<FRHIComputeShader*>(GetRHIShaderBase(SF_Compute, bRequired))
```

<a id="sym-1525748"></a>

## TShaderRefBase::GetWorkGraphShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1124 · function

```
FRHIWorkGraphShader * TShaderRefBase::GetWorkGraphShader() const
```

AST · строки 1124–1134

```
1126 Объявляет — FRHIWorkGraphShader* RHIShader = nullptr;
1127 Если (ShaderContent)
1129   Объявляет — const EShaderFrequency Frequency = ShaderContent->GetFrequency();
1130   Вызывает checkSlow(IsWorkGraphShaderFrequency(Frequency))
1131   Записывает в RHIShader значение static_cast<FRHIWorkGraphShader*>(GetRHIShaderBase(Frequency))
1133 Возвращает RHIShader
```

<a id="sym-1525749"></a>

## TShaderRefBase::GetRayTracingShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1137 · function

```
FRHIRayTracingShader * TShaderRefBase::GetRayTracingShader() const
```

AST · строки 1137–1151

```
1139 Объявляет — FRHIRayTracingShader* RHIShader = nullptr;
1140 Если (ShaderContent)
1142   Объявляет — const EShaderFrequency Frequency = ShaderContent->GetFrequency();
1143   Вызывает checkSlow(Frequency == SF_RayGen || Frequency == SF_RayMiss || Frequency == SF_RayHitGroup || Frequency == SF_RayCallable)
1147   Записывает в RHIShader значение static_cast<FRHIRayTracingShader*>(GetResourceChecked().GetShader(ShaderContent->GetResourceIndex()))
1148   Вызывает checkSlow(RHIShader->GetFrequency() == Frequency)
1150 Возвращает RHIShader
```

<a id="sym-1525750"></a>

## TShaderRefBase::GetRayTracingHitGroupLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 1153 · function

```
uint32 TShaderRefBase::GetRayTracingHitGroupLibraryIndex() const
```

AST · строки 1153–1158

```
1155 Вызывает checkSlow(ShaderContent)
1156 Вызывает checkSlow(ShaderContent->GetFrequency() == SF_RayHitGroup)
1157 Возвращает GetResourceChecked().GetRayTracingHitGroupLibraryIndex(ShaderContent->GetResourceIndex())
```

<a id="sym-1525751"></a>

## TShaderRefBase::GetRayTracingCallableShaderLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 1160 · function

```
uint32 TShaderRefBase::GetRayTracingCallableShaderLibraryIndex() const
```

AST · строки 1160–1165

```
1162 Вызывает checkSlow(ShaderContent)
1163 Вызывает checkSlow(ShaderContent->GetFrequency() == SF_RayCallable)
1164 Возвращает GetResourceChecked().GetRayTracingCallableShaderLibraryIndex(ShaderContent->GetResourceIndex())
```

<a id="sym-1525752"></a>

## TShaderRefBase::GetRayTracingMissShaderLibraryIndex

Source/Runtime/RenderCore/Public/Shader.h, строка 1167 · function

```
uint32 TShaderRefBase::GetRayTracingMissShaderLibraryIndex() const
```

AST · строки 1167–1172

```
1169 Вызывает checkSlow(ShaderContent)
1170 Вызывает checkSlow(ShaderContent->GetFrequency() == SF_RayMiss)
1171 Возвращает GetResourceChecked().GetRayTracingMissShaderLibraryIndex(ShaderContent->GetResourceIndex())
```

<a id="sym-1525753"></a>

## TShaderRefBase::GetSpecializationConstants

Source/Runtime/RenderCore/Public/Shader.h, строка 1175 · function

```
const FSpecializationContainerType & TShaderRefBase::GetSpecializationConstants() const
```

Границы Ctags · строки 1175–1178

```
1177 Возвращает SpecConsts
```

<a id="sym-1525754"></a>

## TShaderRefBase::SetSpecializationConstants

Source/Runtime/RenderCore/Public/Shader.h, строка 1180 · function

```
void TShaderRefBase::SetSpecializationConstants(FSpecializationContainerType & InSpecConsts)
```

Выполняет присваивание SpecConsts из InSpecConsts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1180–1183

```
1182 Записывает в SpecConsts значение InSpecConsts
```

<a id="sym-1525755"></a>

## TShaderRefBase::TShaderRefBase

Source/Runtime/RenderCore/Public/Shader.h, строка 1186 · function

```
TShaderRefBase::TShaderRefBase(ShaderType * InShader,const FShaderMapBase * InShaderMap,const FSpecializationContainerType & InSpecConsts)
```

AST · строки 1186–1190

```
1187 Инициализирует — : ShaderContent(InShader), ShaderMap(InShaderMap), SpecConsts(InSpecConsts)
1189 Вызывает checkSlow((!InShader && !InShaderMap) || (InShader && InShaderMap))
```

<a id="sym-1525756"></a>

## operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 1196 · function

```
bool operator ==(const TShaderRefBase & Lhs,const TShaderRefBase<ShaderType1,PointerTableType> & Rhs)
```

AST · строки 1196–1204

```
1198 Если (Lhs.GetShader() == Rhs.GetShader())
1200   Вызывает check(Lhs.GetShaderMap() == Rhs.GetShaderMap())
1201   Возвращает true
1203 Возвращает false
```

<a id="sym-1525757"></a>

## operator !=

Source/Runtime/RenderCore/Public/Shader.h, строка 1207 · function

```
bool operator !=(const TShaderRefBase & Lhs,const TShaderRefBase<ShaderType1,PointerTableType> & Rhs)
```

AST · строки 1207–1210

```
1209 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1525758"></a>

## FShaderType::FParameters::~FParameters

Source/Runtime/RenderCore/Public/Shader.h, строка 1251 · prototype

```
FShaderType::FParameters::~FParameters()
```

Явное объявление · строки 1251–1251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1525759"></a>

## FShaderType::GetTypeList

Source/Runtime/RenderCore/Public/Shader.h, строка 1270 · prototype

```
TLinkedList<FShaderType * > * & FShaderType::GetTypeList()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521433)

Комментарий исходника

```
@return The global shader factory list.
```

<a id="sym-1525760"></a>

## FShaderType::GetShaderTypeByName

Source/Runtime/RenderCore/Public/Shader.h, строка 1272 · prototype

```
FShaderType * FShaderType::GetShaderTypeByName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521434)

<a id="sym-1525761"></a>

## FShaderType::GetShaderTypesByFilename

Source/Runtime/RenderCore/Public/Shader.h, строка 1273 · prototype

```
TArray<const FShaderType * > FShaderType::GetShaderTypesByFilename(const TCHAR * Filename,bool bSearchAsRegexFilter=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521435)

<a id="sym-1525762"></a>

## FShaderType::GetShaderTypesByFilenameFilter

Source/Runtime/RenderCore/Public/Shader.h, строка 1274 · prototype

```
TArray<const FShaderType * > FShaderType::GetShaderTypesByFilenameFilter(const TFunction<bool (const TCHAR *)> & InFilenameFilter)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521438)

<a id="sym-1525763"></a>

## FShaderType::GetNameToTypeMap

Source/Runtime/RenderCore/Public/Shader.h, строка 1277 · prototype

```
TMap<FHashedName,FShaderType * > & FShaderType::GetNameToTypeMap()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521439)

Комментарий исходника

```
@return The global shader name to type map
```

<a id="sym-1525764"></a>

## FShaderType::GetSortedTypes

Source/Runtime/RenderCore/Public/Shader.h, строка 1279 · prototype

```
const TArray<FShaderType * > & FShaderType::GetSortedTypes(EShaderTypeForDynamicCast Type)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521440)

<a id="sym-1525765"></a>

## FShaderType::Initialize

Source/Runtime/RenderCore/Public/Shader.h, строка 1282 · prototype

```
void FShaderType::Initialize(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521458)

Комментарий исходника

```
Initialize FShaderType static members, this must be called before any shader types are created.
```

<a id="sym-1525766"></a>

## FShaderType::Uninitialize

Source/Runtime/RenderCore/Public/Shader.h, строка 1285 · prototype

```
void FShaderType::Uninitialize()
```

Комментарий исходника

```
Uninitializes FShaderType cached data.
```

<a id="sym-1525767"></a>

## FShaderType::FShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1288 · prototype

```
FShaderType::FShaderType(EShaderTypeForDynamicCast InShaderTypeForDynamicCast,FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 TotalPermutationCount,int32 TotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata,GetPermutationIdStringType InGetPermutationIdStringRef=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521425)

Комментарий исходника

```
Minimal initialization constructor.
```

<a id="sym-1525768"></a>

## FShaderType::~FShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1317 · prototype

```
FShaderType::~FShaderType()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521427)

<a id="sym-1525769"></a>

## FShaderType::ConstructForDeserialization

Source/Runtime/RenderCore/Public/Shader.h, строка 1320 · prototype

```
FShader * FShaderType::ConstructForDeserialization() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521442)

Комментарий исходника

```
Constructs a new instance of the shader type for deserialization.
```

<a id="sym-1525770"></a>

## FShaderType::ConstructCompiled

Source/Runtime/RenderCore/Public/Shader.h, строка 1321 · prototype

```
FShader * FShaderType::ConstructCompiled(const FShader::CompiledShaderInitializerType & Initializer) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521443)

<a id="sym-1525771"></a>

## FShaderType::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 1323 · prototype

```
bool FShaderType::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521445)

<a id="sym-1525772"></a>

## FShaderType::ShouldPrecachePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 1324 · prototype

```
EShaderPermutationPrecacheRequest FShaderType::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521446)

<a id="sym-1525773"></a>

## FShaderType::IsSpecialization

Source/Runtime/RenderCore/Public/Shader.h, строка 1325 · prototype

```
bool FShaderType::IsSpecialization(const int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521447)

<a id="sym-1525774"></a>

## FShaderType::GetUnspecializedId

Source/Runtime/RenderCore/Public/Shader.h, строка 1326 · prototype

```
int32 FShaderType::GetUnspecializedId(const int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521448)

<a id="sym-1525775"></a>

## FShaderType::GetSpecializationValues

Source/Runtime/RenderCore/Public/Shader.h, строка 1327 · prototype

```
FSpecializationContainerType FShaderType::GetSpecializationValues(const int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521449)

<a id="sym-1525776"></a>

## FShaderType::GetShaderBindingLayout

Source/Runtime/RenderCore/Public/Shader.h, строка 1328 · prototype

```
const FShaderBindingLayout * FShaderType::GetShaderBindingLayout(const FShaderPermutationParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521450)

<a id="sym-1525777"></a>

## FShaderType::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/Shader.h, строка 1331 · prototype

```
void FShaderType::ModifyCompilationEnvironment(const FShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521451)

<a id="sym-1525778"></a>

## FShaderType::ValidateCompiledResult

Source/Runtime/RenderCore/Public/Shader.h, строка 1339 · prototype

```
bool FShaderType::ValidateCompiledResult(EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutError) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521452)

Комментарий исходника

```
Checks if the shader type should pass compilation for a particular set of parameters.
@param Platform - Platform to validate.
@param ParameterMap - Shader parameters to validate.
@param OutError - List for appending validation errors.
```

<a id="sym-1525779"></a>

## FShaderType::GetOverrideJobPriority

Source/Runtime/RenderCore/Public/Shader.h, строка 1342 · prototype

```
EShaderCompileJobPriority FShaderType::GetOverrideJobPriority() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521453)

Комментарий исходника

```
Returns a custom compile job priority or EShaderCompileJobPriority::None to ignore the customization.
```

<a id="sym-1525780"></a>

## FShaderType::GetPermutationIdString

Source/Runtime/RenderCore/Public/Shader.h, строка 1349 · prototype

```
FString FShaderType::GetPermutationIdString(int32 PermutationId,bool bFullNames) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521455)

Комментарий исходника

```
Returns a string representation for the specified permutation Id.
@param PermutationId Zero based index in the half-open range [0, GetPermutationCount()).
@param bFullNames Specifies whether the full shader defines are meant to be included. If false, a short form is returned as comma-separated integers.
```

<a id="sym-1525781"></a>

## FShaderType::GetRayTracingPayloadType

Source/Runtime/RenderCore/Public/Shader.h, строка 1352 · prototype

```
ERayTracingPayloadType FShaderType::GetRayTracingPayloadType(const int32 PermutationId) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521456)

<a id="sym-1525782"></a>

## FShaderType::GetSourceHash

Source/Runtime/RenderCore/Public/Shader.h, строка 1355 · prototype

```
const FSHAHash & FShaderType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521457)

Комментарий исходника

```
Calculates a Hash based on this shader type's source code and includes
```

<a id="sym-1525783"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 1361 · function

```
uint32 GetTypeHash(FShaderType * Ref)
```

AST · строки 1361–1364

```
1363 Возвращает Ref ? GetTypeHash(Ref->HashedName) : 0u
```

<a id="sym-1525784"></a>

## FShaderType::GetGlobalShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1367 · function

```
FGlobalShaderType * FShaderType::GetGlobalShaderType()
```

AST · строки 1367–1370

```
1369 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Global) ? reinterpret_cast<FGlobalShaderType*>(this) : nullptr
```

<a id="sym-1525785"></a>

## FShaderType::GetGlobalShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1371 · function

```
const FGlobalShaderType * FShaderType::GetGlobalShaderType() const
```

AST · строки 1371–1374

```
1373 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Global) ? reinterpret_cast<const FGlobalShaderType*>(this) : nullptr
```

<a id="sym-1525786"></a>

## FShaderType::GetMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1375 · function

```
FMaterialShaderType * FShaderType::GetMaterialShaderType()
```

AST · строки 1375–1378

```
1377 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Material) ? reinterpret_cast<FMaterialShaderType*>(this) : nullptr
```

<a id="sym-1525787"></a>

## FShaderType::GetMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1379 · function

```
const FMaterialShaderType * FShaderType::GetMaterialShaderType() const
```

AST · строки 1379–1382

```
1381 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Material) ? reinterpret_cast<const FMaterialShaderType*>(this) : nullptr
```

<a id="sym-1525788"></a>

## FShaderType::GetMeshMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1383 · function

```
FMeshMaterialShaderType * FShaderType::GetMeshMaterialShaderType()
```

AST · строки 1383–1386

```
1385 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::MeshMaterial) ? reinterpret_cast<FMeshMaterialShaderType*>(this) : nullptr
```

<a id="sym-1525789"></a>

## FShaderType::GetMeshMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1387 · function

```
const FMeshMaterialShaderType * FShaderType::GetMeshMaterialShaderType() const
```

AST · строки 1387–1390

```
1389 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::MeshMaterial) ? reinterpret_cast<const FMeshMaterialShaderType*>(this) : nullptr
```

<a id="sym-1525790"></a>

## FShaderType::GetNiagaraShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1391 · function

```
const FNiagaraShaderType * FShaderType::GetNiagaraShaderType() const
```

AST · строки 1391–1394

```
1393 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Niagara) ? reinterpret_cast<const FNiagaraShaderType*>(this) : nullptr
```

<a id="sym-1525791"></a>

## FShaderType::GetNiagaraShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1395 · function

```
FNiagaraShaderType * FShaderType::GetNiagaraShaderType()
```

AST · строки 1395–1398

```
1397 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Niagara) ? reinterpret_cast<FNiagaraShaderType*>(this) : nullptr
```

<a id="sym-1525792"></a>

## FShaderType::GetOpenColorIOShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1399 · function

```
const FOpenColorIOShaderType * FShaderType::GetOpenColorIOShaderType() const
```

AST · строки 1399–1402

```
1401 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::OCIO) ? reinterpret_cast<const FOpenColorIOShaderType*>(this) : nullptr
```

<a id="sym-1525793"></a>

## FShaderType::GetOpenColorIOShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1403 · function

```
FOpenColorIOShaderType * FShaderType::GetOpenColorIOShaderType()
```

AST · строки 1403–1406

```
1405 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::OCIO) ? reinterpret_cast<FOpenColorIOShaderType*>(this) : nullptr
```

<a id="sym-1525794"></a>

## FShaderType::GetComputeKernelShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1407 · function

```
const FComputeKernelShaderType * FShaderType::GetComputeKernelShaderType() const
```

AST · строки 1407–1410

```
1409 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::ComputeKernel) ? reinterpret_cast<const FComputeKernelShaderType*>(this) : nullptr
```

<a id="sym-1525795"></a>

## FShaderType::GetComputeKernelShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1411 · function

```
FComputeKernelShaderType * FShaderType::GetComputeKernelShaderType()
```

AST · строки 1411–1414

```
1413 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::ComputeKernel) ? reinterpret_cast<FComputeKernelShaderType*>(this) : nullptr
```

<a id="sym-1525796"></a>

## FShaderType::GetNNERuntimeIREEShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1415 · function

```
const FNNERuntimeIREEShaderType * FShaderType::GetNNERuntimeIREEShaderType() const
```

AST · строки 1415–1418

```
1417 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::NNERuntimeIREE) ? reinterpret_cast<const FNNERuntimeIREEShaderType*>(this) : nullptr
```

<a id="sym-1525797"></a>

## FShaderType::GetNNERuntimeIREEShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1419 · function

```
FNNERuntimeIREEShaderType * FShaderType::GetNNERuntimeIREEShaderType()
```

AST · строки 1419–1422

```
1421 Возвращает (ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::NNERuntimeIREE) ? reinterpret_cast<FNNERuntimeIREEShaderType*>(this) : nullptr
```

<a id="sym-1525798"></a>

## FShaderType::AsGlobalShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1424 · function

```
const FGlobalShaderType * FShaderType::AsGlobalShaderType() const
```

AST · строки 1424–1428

```
1426 Вызывает checkf(ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Global, TEXT("ShaderType %s is not Global"), GetName())
1427 Возвращает reinterpret_cast<const FGlobalShaderType*>(this)
```

<a id="sym-1525799"></a>

## FShaderType::AsMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1430 · function

```
const FMaterialShaderType * FShaderType::AsMaterialShaderType() const
```

AST · строки 1430–1434

```
1432 Вызывает checkf(ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Material, TEXT("ShaderType %s is not Material"), GetName())
1433 Возвращает reinterpret_cast<const FMaterialShaderType*>(this)
```

<a id="sym-1525800"></a>

## FShaderType::AsMeshMaterialShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1436 · function

```
const FMeshMaterialShaderType * FShaderType::AsMeshMaterialShaderType() const
```

AST · строки 1436–1440

```
1438 Вызывает checkf(ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::MeshMaterial, TEXT("ShaderType %s is not MeshMaterial"), GetName())
1439 Возвращает reinterpret_cast<const FMeshMaterialShaderType*>(this)
```

<a id="sym-1525801"></a>

## FShaderType::AsNiagaraShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1442 · function

```
const FNiagaraShaderType * FShaderType::AsNiagaraShaderType() const
```

AST · строки 1442–1446

```
1444 Вызывает checkf(ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::Niagara, TEXT("ShaderType %s is not Niagara"), GetName())
1445 Возвращает reinterpret_cast<const FNiagaraShaderType*>(this)
```

<a id="sym-1525802"></a>

## FShaderType::AsOpenColorIOShaderType

Source/Runtime/RenderCore/Public/Shader.h, строка 1448 · function

```
const FOpenColorIOShaderType * FShaderType::AsOpenColorIOShaderType() const
```

AST · строки 1448–1452

```
1450 Вызывает checkf(ShaderTypeForDynamicCast == EShaderTypeForDynamicCast::OCIO, TEXT("ShaderType %s is not OCIO"), GetName())
1451 Возвращает reinterpret_cast<const FOpenColorIOShaderType*>(this)
```

<a id="sym-1525803"></a>

## FShaderType::GetTypeForDynamicCast

Source/Runtime/RenderCore/Public/Shader.h, строка 1454 · function

```
EShaderTypeForDynamicCast FShaderType::GetTypeForDynamicCast() const
```

AST · строки 1454–1457

```
1456 Возвращает ShaderTypeForDynamicCast
```

<a id="sym-1525804"></a>

## FShaderType::GetLayout

Source/Runtime/RenderCore/Public/Shader.h, строка 1460 · function

```
const FTypeLayoutDesc & FShaderType::GetLayout() const
```

Границы Ctags · строки 1460–1463

```
1462 Возвращает *TypeLayout
```

<a id="sym-1525805"></a>

## FShaderType::GetFrequency

Source/Runtime/RenderCore/Public/Shader.h, строка 1464 · function

```
EShaderFrequency FShaderType::GetFrequency() const
```

AST · строки 1464–1467

```
1466 Возвращает (EShaderFrequency)Frequency
```

<a id="sym-1525806"></a>

## FShaderType::GetName

Source/Runtime/RenderCore/Public/Shader.h, строка 1468 · function

```
const TCHAR * FShaderType::GetName() const
```

AST · строки 1468–1471

```
1470 Возвращает Name
```

<a id="sym-1525807"></a>

## FShaderType::GetFName

Source/Runtime/RenderCore/Public/Shader.h, строка 1472 · function

```
const FName & FShaderType::GetFName() const
```

Границы Ctags · строки 1472–1475

```
1474 Возвращает TypeName
```

<a id="sym-1525808"></a>

## FShaderType::GetHashedName

Source/Runtime/RenderCore/Public/Shader.h, строка 1476 · function

```
const FHashedName & FShaderType::GetHashedName() const
```

Границы Ctags · строки 1476–1479

```
1478 Возвращает HashedName
```

<a id="sym-1525809"></a>

## FShaderType::GetShaderFilename

Source/Runtime/RenderCore/Public/Shader.h, строка 1480 · function

```
const TCHAR * FShaderType::GetShaderFilename() const
```

AST · строки 1480–1483

```
1482 Возвращает SourceFilename
```

<a id="sym-1525810"></a>

## FShaderType::GetHashedShaderFilename

Source/Runtime/RenderCore/Public/Shader.h, строка 1484 · function

```
const FHashedName & FShaderType::GetHashedShaderFilename() const
```

Границы Ctags · строки 1484–1487

```
1486 Возвращает HashedSourceFilename
```

<a id="sym-1525811"></a>

## FShaderType::GetFunctionName

Source/Runtime/RenderCore/Public/Shader.h, строка 1488 · function

```
const TCHAR * FShaderType::GetFunctionName() const
```

AST · строки 1488–1491

```
1490 Возвращает FunctionName
```

<a id="sym-1525812"></a>

## FShaderType::GetTypeSize

Source/Runtime/RenderCore/Public/Shader.h, строка 1492 · function

```
uint32 FShaderType::GetTypeSize() const
```

AST · строки 1492–1495

```
1494 Возвращает TypeSize
```

<a id="sym-1525813"></a>

## FShaderType::GetNumShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 1497 · function

```
int32 FShaderType::GetNumShaders() const
```

AST · строки 1497–1501

```
1500 Возвращает 0
```

<a id="sym-1525814"></a>

## FShaderType::GetPermutationCount

Source/Runtime/RenderCore/Public/Shader.h, строка 1503 · function

```
int32 FShaderType::GetPermutationCount() const
```

AST · строки 1503–1506

```
1505 Возвращает TotalPermutationCount
```

<a id="sym-1525815"></a>

## FShaderType::GetSpecializationCount

Source/Runtime/RenderCore/Public/Shader.h, строка 1508 · function

```
int32 FShaderType::GetSpecializationCount() const
```

AST · строки 1508–1511

```
1510 Возвращает TotalSpecializationCount
```

<a id="sym-1525816"></a>

## FShaderType::GetRootParametersMetadata

Source/Runtime/RenderCore/Public/Shader.h, строка 1514 · function

```
const FShaderParametersMetadata * FShaderType::GetRootParametersMetadata() const
```

AST · строки 1514–1517

```
1516 Возвращает RootParametersMetadata
```

<a id="sym-1525817"></a>

## FShaderType::GetReferencedUniformBuffers

Source/Runtime/RenderCore/Public/Shader.h, строка 1520 · function

```
const TSet<const FShaderParametersMetadata * > & FShaderType::GetReferencedUniformBuffers() const
```

Границы Ctags · строки 1520–1523

```
1522 Возвращает ReferencedUniformBuffers
```

<a id="sym-1525818"></a>

## FShaderType::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Public/Shader.h, строка 1526 · prototype

```
void FShaderType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522536)

Комментарий исходника

```
Adds include statements for uniform buffers that this shader type references.
```

<a id="sym-1525819"></a>

## FShaderType::UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Public/Shader.h, строка 1528 · prototype

```
void FShaderType::UpdateReferencedUniformBufferNames(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521454)

<a id="sym-1525820"></a>

## FShaderType::GetShaderStableKeyParts

Source/Runtime/RenderCore/Public/Shader.h, строка 1530 · prototype

```
void FShaderType::GetShaderStableKeyParts(struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522538)

<a id="sym-1525821"></a>

## FShaderType::DumpDebugInfo

Source/Runtime/RenderCore/Public/Shader.h, строка 1533 · prototype

```
void FShaderType::DumpDebugInfo()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522537)

<a id="sym-1525822"></a>

## LexToString

Source/Runtime/RenderCore/Public/Shader.h, строка 1580 · function

```
FString LexToString(FShaderType::EShaderTypeForDynamicCast ShaderType)
```

AST · строки 1580–1591

```
1582 Операция — #define SHADER_TYPE_ENTRY(Name) TEXT(#Name)
1583 Объявляет — static const TCHAR* TypeStrings[] = { SHADER_TYPE_LIST };
1587 Операция — #undef SHADER_TYPE_ENTRY
1588 Вызывает checkf(ShaderType < FShaderType::EShaderTypeForDynamicCast::NumShaderTypes, TEXT("Invalid shader type"))
1589 Операция — static_assert((sizeof(TypeStrings) / sizeof(TCHAR*)) == (int)FShaderType::EShaderTypeForDynamicCast::NumShaderTypes);
1590 Возвращает TypeStrings[static_cast<uint32>(ShaderType)]
```

<a id="sym-1525823"></a>

## FShaderTypeRegistration::FShaderTypeRegistration

Source/Runtime/RenderCore/Public/Shader.h, строка 1603 · prototype

```
FShaderTypeRegistration::FShaderTypeRegistration(TFunctionRef<FShaderType & ()> LazyShaderTypeAccessor)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521429)

<a id="sym-1525824"></a>

## FShaderTypeRegistration::GetInstances

Source/Runtime/RenderCore/Public/Shader.h, строка 1605 · prototype

```
TArray<const FShaderTypeRegistration * > & FShaderTypeRegistration::GetInstances()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521430)

<a id="sym-1525825"></a>

## FShaderTypeRegistration::CommitAll

Source/Runtime/RenderCore/Public/Shader.h, строка 1608 · prototype

```
void FShaderTypeRegistration::CommitAll()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521431)

Комментарий исходника

```
Actually register all the types and clear the array
```

<a id="sym-1525826"></a>

## FShaderTypeRegistration::AreShaderTypesInitialized

Source/Runtime/RenderCore/Public/Shader.h, строка 1609 · prototype

```
bool FShaderTypeRegistration::AreShaderTypesInitialized()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521432)

<a id="sym-1525827"></a>

## FShaderCompiledShaderInitializerType::FShaderCompiledShaderInitializerType

Source/Runtime/RenderCore/Public/Shader.h, строка 1633 · prototype

```
FShaderCompiledShaderInitializerType::FShaderCompiledShaderInitializerType(const FShaderType * InType,const FShaderType::FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InMaterialShaderMapHash,const FShaderPipelineType * InShaderPipeline,const FVertexFactoryType * InVertexFactoryType)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521465)

<a id="sym-1525828"></a>

## FShaderPipelineType::FShaderPipelineType

Source/Runtime/RenderCore/Public/Shader.h, строка 1972 · prototype

```
FShaderPipelineType::FShaderPipelineType(const TCHAR * InName,const FShaderType * InVertexOrMeshShader,const FShaderType * InGeometryOrAmplificationShader,const FShaderType * InPixelShader,bool bInIsMeshPipeline,bool bInShouldOptimizeUnusedOutputs)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521482)

Комментарий исходника

```
Set bShouldOptimizeUnusedOutputs to true if we want unique FShaders for each shader pipeline
Set bShouldOptimizeUnusedOutputs to false if the FShaders will point to the individual shaders in the map
```

<a id="sym-1525829"></a>

## FShaderPipelineType::~FShaderPipelineType

Source/Runtime/RenderCore/Public/Shader.h, строка 1979 · prototype

```
FShaderPipelineType::~FShaderPipelineType()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521484)

<a id="sym-1525830"></a>

## FShaderPipelineType::HasMeshShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1981 · function

```
bool FShaderPipelineType::HasMeshShader() const
```

AST · строки 1981–1981

```
1981 Возвращает AllStages[SF_Mesh] != nullptr
```

<a id="sym-1525831"></a>

## FShaderPipelineType::HasGeometry

Source/Runtime/RenderCore/Public/Shader.h, строка 1982 · function

```
bool FShaderPipelineType::HasGeometry() const
```

AST · строки 1982–1982

```
1982 Возвращает AllStages[SF_Geometry] != nullptr
```

<a id="sym-1525832"></a>

## FShaderPipelineType::HasPixelShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1983 · function

```
bool FShaderPipelineType::HasPixelShader() const
```

AST · строки 1983–1983

```
1983 Возвращает AllStages[SF_Pixel] != nullptr
```

<a id="sym-1525833"></a>

## FShaderPipelineType::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 1985 · function

```
const FShaderType * FShaderPipelineType::GetShader(EShaderFrequency Frequency) const
```

AST · строки 1985–1989

```
1987 Вызывает check(Frequency < SF_NumFrequencies)
1988 Возвращает AllStages[Frequency]
```

<a id="sym-1525834"></a>

## FShaderPipelineType::GetFName

Source/Runtime/RenderCore/Public/Shader.h, строка 1991 · function

```
FName FShaderPipelineType::GetFName() const
```

AST · строки 1991–1991

```
1991 Возвращает TypeName
```

<a id="sym-1525835"></a>

## FShaderPipelineType::GetName

Source/Runtime/RenderCore/Public/Shader.h, строка 1992 · function

```
TCHAR const * FShaderPipelineType::GetName() const
```

AST · строки 1992–1992

```
1992 Возвращает Name
```

<a id="sym-1525836"></a>

## FShaderPipelineType::GetHashedName

Source/Runtime/RenderCore/Public/Shader.h, строка 1993 · function

```
const FHashedName & FShaderPipelineType::GetHashedName() const
```

Границы Ctags · строки 1993–1993

```
1993 Возвращает HashedName
```

<a id="sym-1525837"></a>

## FShaderPipelineType::GetHashedPrimaryShaderFilename

Source/Runtime/RenderCore/Public/Shader.h, строка 1994 · function

```
const FHashedName & FShaderPipelineType::GetHashedPrimaryShaderFilename() const
```

Границы Ctags · строки 1994–1994

```
1994 Возвращает HashedPrimaryShaderFilename
```

<a id="sym-1525838"></a>

## FShaderPipelineType::GetStages

Source/Runtime/RenderCore/Public/Shader.h, строка 1997 · function

```
const TArray<const FShaderType * > & FShaderPipelineType::GetStages() const
```

Границы Ctags · строки 1997–1997

```
1997 Возвращает Stages
```

<a id="sym-1525839"></a>

## FShaderPipelineType::GetTypeList

Source/Runtime/RenderCore/Public/Shader.h, строка 1999 · prototype

```
TLinkedList<FShaderPipelineType * > * & FShaderPipelineType::GetTypeList()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521487)

<a id="sym-1525840"></a>

## FShaderPipelineType::GetSortedTypes

Source/Runtime/RenderCore/Public/Shader.h, строка 2001 · prototype

```
const TArray<FShaderPipelineType * > & FShaderPipelineType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast Type)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521488)

<a id="sym-1525841"></a>

## FShaderPipelineType::GetNameToTypeMap

Source/Runtime/RenderCore/Public/Shader.h, строка 2004 · prototype

```
TMap<FHashedName,FShaderPipelineType * > & FShaderPipelineType::GetNameToTypeMap()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521486)

Комментарий исходника

```
@return The global shader pipeline name to type map
```

<a id="sym-1525842"></a>

## FShaderPipelineType::GetShaderPipelineTypeByName

Source/Runtime/RenderCore/Public/Shader.h, строка 2005 · prototype

```
const FShaderPipelineType * FShaderPipelineType::GetShaderPipelineTypeByName(const FHashedName & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521495)

<a id="sym-1525843"></a>

## FShaderPipelineType::Initialize

Source/Runtime/RenderCore/Public/Shader.h, строка 2008 · prototype

```
void FShaderPipelineType::Initialize()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521493)

Комментарий исходника

```
Initialize static members, this must be called before any shader types are created.
```

<a id="sym-1525844"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilename

Source/Runtime/RenderCore/Public/Shader.h, строка 2010 · prototype

```
TArray<const FShaderPipelineType * > FShaderPipelineType::GetShaderPipelineTypesByFilename(const TCHAR * Filename,bool bSearchAsRegexFilter=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521489)

<a id="sym-1525845"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter

Source/Runtime/RenderCore/Public/Shader.h, строка 2011 · prototype

```
TArray<const FShaderPipelineType * > FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter(const TFunction<bool (const TCHAR *)> & InFilenameFilter)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521492)

<a id="sym-1525846"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2017 · function

```
uint32 GetTypeHash(FShaderPipelineType * Ref)
```

Выбирает возвращаемое выражение по условию Ref. При истинном условии вычисляется Ref->HashIndex, при ложном — 0.

AST · строки 2017–2017

```
2017 Возвращает Ref ? Ref->HashIndex : 0
```

<a id="sym-1525847"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2018 · function

```
uint32 GetTypeHash(const FShaderPipelineType * Ref)
```

Выбирает возвращаемое выражение по условию Ref. При истинном условии вычисляется Ref->HashIndex, при ложном — 0.

AST · строки 2018–2018

```
2018 Возвращает Ref ? Ref->HashIndex : 0
```

<a id="sym-1525848"></a>

## FShaderPipelineType::IsGlobalTypePipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2021 · function

```
bool FShaderPipelineType::IsGlobalTypePipeline() const
```

AST · строки 2021–2021

```
2021 Возвращает Stages[0]->GetGlobalShaderType() != nullptr
```

<a id="sym-1525849"></a>

## FShaderPipelineType::IsMaterialTypePipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2022 · function

```
bool FShaderPipelineType::IsMaterialTypePipeline() const
```

AST · строки 2022–2022

```
2022 Возвращает Stages[0]->GetMaterialShaderType() != nullptr
```

<a id="sym-1525850"></a>

## FShaderPipelineType::IsMeshMaterialTypePipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2023 · function

```
bool FShaderPipelineType::IsMeshMaterialTypePipeline() const
```

AST · строки 2023–2023

```
2023 Возвращает Stages[0]->GetMeshMaterialShaderType() != nullptr
```

<a id="sym-1525851"></a>

## FShaderPipelineType::ShouldOptimizeUnusedOutputs

Source/Runtime/RenderCore/Public/Shader.h, строка 2025 · prototype

```
bool FShaderPipelineType::ShouldOptimizeUnusedOutputs(EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521496)

<a id="sym-1525852"></a>

## FShaderPipelineType::GetSourceHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2028 · prototype

```
const FSHAHash & FShaderPipelineType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521497)

Комментарий исходника

```
Calculates a Hash based on this shader pipeline type stages' source code and includes
```

<a id="sym-1525853"></a>

## FShaderPipelineType::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 2030 · prototype

```
bool FShaderPipelineType::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521498)

<a id="sym-1525854"></a>

## FShaderPipelineType::ShouldPrecachePermutation

Source/Runtime/RenderCore/Public/Shader.h, строка 2032 · prototype

```
EShaderPermutationPrecacheRequest FShaderPipelineType::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521499)

<a id="sym-1525855"></a>

## FShaderTypeDependency::FShaderTypeDependency

Source/Runtime/RenderCore/Public/Shader.h, строка 2081 · function

```
FShaderTypeDependency::FShaderTypeDependency()
```

AST · строки 2081–2083

```
2082 Инициализирует — : PermutationId(0)
2083 Пустое тело функции.
```

<a id="sym-1525856"></a>

## FShaderTypeDependency::FShaderTypeDependency

Source/Runtime/RenderCore/Public/Shader.h, строка 2085 · function

```
FShaderTypeDependency::FShaderTypeDependency(FShaderType * InShaderType,EShaderPlatform ShaderPlatform)
```

AST · строки 2085–2093

```
2086 Инициализирует — : ShaderTypeName(InShaderType->GetHashedName()) , PermutationId(0)
2089 Если (InShaderType)
2091   Записывает в SourceHash значение InShaderType->GetSourceHash(ShaderPlatform)
```

<a id="sym-1525857"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 2095 · function

```
FArchive & operator <<(FArchive & Ar,class FShaderTypeDependency & Ref)
```

Границы Ctags · строки 2095–2108

```
2097 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
2099 Операция — Ar << Ref.ShaderTypeName
2100 Операция — Ar << Ref.SourceHash
2102 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::ShaderPermutationId)
2104   Операция — Ar << Ref.PermutationId
2107 Возвращает Ar
```

<a id="sym-1525858"></a>

## FShaderTypeDependency::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 2110 · function

```
bool FShaderTypeDependency::operator ==(const FShaderTypeDependency & Reference) const
```

AST · строки 2110–2113

```
2112 Возвращает ShaderTypeName == Reference.ShaderTypeName && PermutationId == Reference.PermutationId && SourceHash == Reference.SourceHash
```

<a id="sym-1525859"></a>

## FShaderTypeDependency::operator !=

Source/Runtime/RenderCore/Public/Shader.h, строка 2115 · function

```
bool FShaderTypeDependency::operator !=(const FShaderTypeDependency & Reference) const
```

AST · строки 2115–2118

```
2117 Возвращает !(*this == Reference)
```

<a id="sym-1525860"></a>

## FShaderTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2121 · prototype

```
void FShaderTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521500)

Комментарий исходника

```
Call GetShaderFileHash to get the cached value for the filename's hash in the current process.
```

<a id="sym-1525861"></a>

## FShaderTypeDependency::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2124 · prototype

```
FShaderTypeDependency::LAYOUT_FIELD(FHashedName,ShaderTypeName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader type
```

<a id="sym-1525862"></a>

## FShaderTypeDependency::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2127 · prototype

```
FShaderTypeDependency::LAYOUT_FIELD(int32,PermutationId)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Unique permutation identifier of the global shader type.
```

<a id="sym-1525863"></a>

## FShaderTypeDependency::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2130 · prototype

```
FShaderTypeDependency::LAYOUT_FIELD(FSHAHash,SourceHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Used to detect changes to the shader source files. This is always present, as this type is sometimes frozen.
```

<a id="sym-1525864"></a>

## FShaderTypeDependency::Save

Source/Runtime/RenderCore/Public/Shader.h, строка 2135 · prototype

```
void FShaderTypeDependency::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521502)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1525865"></a>

## FShaderTypeDependency::TryLoad

Source/Runtime/RenderCore/Public/Shader.h, строка 2136 · prototype

```
bool FShaderTypeDependency::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521503)

<a id="sym-1525866"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 2137 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FShaderTypeDependency & Value)
```

Границы Ctags · строки 2137–2141

```
2139 Вызывает Value.Save(Writer)
2140 Возвращает Writer
```

<a id="sym-1525867"></a>

## FShaderPipelineTypeDependency::FShaderPipelineTypeDependency

Source/Runtime/RenderCore/Public/Shader.h, строка 2150 · function

```
FShaderPipelineTypeDependency::FShaderPipelineTypeDependency()
```

AST · строки 2150–2150

```
2150 Пустое тело функции.
```

<a id="sym-1525868"></a>

## FShaderPipelineTypeDependency::FShaderPipelineTypeDependency

Source/Runtime/RenderCore/Public/Shader.h, строка 2151 · function

```
FShaderPipelineTypeDependency::FShaderPipelineTypeDependency(const FShaderPipelineType * InShaderPipelineType,EShaderPlatform ShaderPlatform)
```

AST · строки 2151–2158

```
2151 Инициализирует — : ShaderPipelineTypeName(InShaderPipelineType->GetHashedName())
2154 Если (InShaderPipelineType)
2156   Записывает в StagesSourceHash значение InShaderPipelineType->GetSourceHash(ShaderPlatform)
```

<a id="sym-1525869"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 2166 · function

```
FArchive & operator <<(FArchive & Ar,class FShaderPipelineTypeDependency & Ref)
```

Границы Ctags · строки 2166–2171

```
2168 Операция — Ar << Ref.ShaderPipelineTypeName
2169 Операция — Ar << Ref.StagesSourceHash
2170 Возвращает Ar
```

<a id="sym-1525870"></a>

## FShaderPipelineTypeDependency::operator ==

Source/Runtime/RenderCore/Public/Shader.h, строка 2173 · function

```
bool FShaderPipelineTypeDependency::operator ==(const FShaderPipelineTypeDependency & Reference) const
```

AST · строки 2173–2176

```
2175 Возвращает ShaderPipelineTypeName == Reference.ShaderPipelineTypeName && StagesSourceHash == Reference.StagesSourceHash
```

<a id="sym-1525871"></a>

## FShaderPipelineTypeDependency::operator !=

Source/Runtime/RenderCore/Public/Shader.h, строка 2178 · function

```
bool FShaderPipelineTypeDependency::operator !=(const FShaderPipelineTypeDependency & Reference) const
```

AST · строки 2178–2181

```
2180 Возвращает !(*this == Reference)
```

<a id="sym-1525872"></a>

## FShaderPipelineTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2184 · prototype

```
void FShaderPipelineTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521501)

Комментарий исходника

```
Call GetShaderFileHash to get the cached value for the filename's hash in the current process.
```

<a id="sym-1525873"></a>

## FShaderPipelineTypeDependency::Save

Source/Runtime/RenderCore/Public/Shader.h, строка 2189 · prototype

```
void FShaderPipelineTypeDependency::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521505)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1525874"></a>

## FShaderPipelineTypeDependency::TryLoad

Source/Runtime/RenderCore/Public/Shader.h, строка 2190 · prototype

```
bool FShaderPipelineTypeDependency::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521506)

<a id="sym-1525875"></a>

## operator <<

Source/Runtime/RenderCore/Public/Shader.h, строка 2191 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FShaderPipelineTypeDependency & Value)
```

Границы Ctags · строки 2191–2195

```
2193 Вызывает Value.Save(Writer)
2194 Возвращает Writer
```

<a id="sym-1525876"></a>

## FCompareShaderTypes::operator ()

Source/Runtime/RenderCore/Public/Shader.h, строка 2204 · function

```
bool FCompareShaderTypes::operator ()(const FShaderType & A,const FShaderType & B) const
```

AST · строки 2204–2213

```
2206 Объявляет — int32 AL = FCString::Strlen(A.GetName());
2207 Объявляет — int32 BL = FCString::Strlen(B.GetName());
2208 Если ( AL == BL )
2210   Возвращает FCString::Strncmp(A.GetName(), B.GetName(), AL) > 0
2212 Возвращает AL > BL
```

<a id="sym-1525877"></a>

## FShaderPipeline::FShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2222 · function

```
FShaderPipeline::FShaderPipeline(const FShaderPipelineType * InType)
```

AST · строки 2222–2222

```
2222 Инициализирует — : TypeName(InType->GetHashedName())
2222 Вызывает FMemory::Memzero(&PermutationIds, sizeof(PermutationIds))
```

<a id="sym-1525878"></a>

## FShaderPipeline::~FShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2223 · prototype

```
FShaderPipeline::~FShaderPipeline()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521510)

<a id="sym-1525879"></a>

## FShaderPipeline::AddShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2225 · prototype

```
void FShaderPipeline::AddShader(FShader * Shader,int32 PermutationId)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521508)

<a id="sym-1525880"></a>

## FShaderPipeline::FindOrAddShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2226 · prototype

```
FShader * FShaderPipeline::FindOrAddShader(FShader * Shader,int32 PermutationId)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521509)

<a id="sym-1525881"></a>

## FShaderPipeline::GetNumShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 2228 · function

```
uint32 FShaderPipeline::GetNumShaders() const
```

AST · строки 2228–2239

```
2230 Объявляет — uint32 NumShaders = 0u;
2231 Цикл — for (uint32 i = 0u; i < SF_NumGraphicsFrequencies; ++i)
2233   Если (Shaders[i].IsValid())
2235     Операция — ++NumShaders
2238 Возвращает NumShaders
```

<a id="sym-1525882"></a>

## FShaderPipeline::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2243 · function

```
ShaderType * FShaderPipeline::GetShader(const FShaderMapPointerTable & InPtrTable)
```

AST · строки 2243–2256

```
2245 Объявляет — const FShaderType& Type = ShaderType::GetStaticType();
2246 Объявляет — const EShaderFrequency Frequency = Type.GetFrequency();
2247 Если (Frequency < SF_NumGraphicsFrequencies && Shaders[Frequency].IsValid())
2249   Объявляет — FShader* Shader = Shaders[Frequency].GetChecked();
2250   Если (Shader->GetType(InPtrTable) == &Type)
2252     Возвращает static_cast<ShaderType*>(Shader)
2255 Возвращает nullptr
```

<a id="sym-1525883"></a>

## FShaderPipeline::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2258 · function

```
FShader * FShaderPipeline::GetShader(EShaderFrequency Frequency)
```

AST · строки 2258–2262

```
2260 Вызывает check(Frequency < SF_NumGraphicsFrequencies)
2261 Возвращает Shaders[Frequency]
```

<a id="sym-1525884"></a>

## FShaderPipeline::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2264 · function

```
const FShader * FShaderPipeline::GetShader(EShaderFrequency Frequency) const
```

AST · строки 2264–2268

```
2266 Вызывает check(Frequency < SF_NumGraphicsFrequencies)
2267 Возвращает Shaders[Frequency]
```

<a id="sym-1525885"></a>

## FShaderPipeline::GetShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 2270 · function

```
TArray<TShaderRef<FShader>> FShaderPipeline::GetShaders(const FShaderMapBase & InShaderMap) const
```

AST · строки 2270–2281

```
2272 Объявляет — TArray<TShaderRef<FShader>> Result;
2273 Цикл — for (uint32 i = 0u; i < SF_NumGraphicsFrequencies; ++i)
2275   Если (Shaders[i].IsValid())
2277     Вызывает Result.Add(TShaderRef<FShader>(Shaders[i].GetChecked(), InShaderMap))
2280 Возвращает Result
```

<a id="sym-1525886"></a>

## FShaderPipeline::Validate

Source/Runtime/RenderCore/Public/Shader.h, строка 2283 · prototype

```
void FShaderPipeline::Validate(const FShaderPipelineType * InPipelineType) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521511)

<a id="sym-1525887"></a>

## FShaderPipeline::Finalize

Source/Runtime/RenderCore/Public/Shader.h, строка 2285 · prototype

```
void FShaderPipeline::Finalize(const FShaderMapResourceCode * Code)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521512)

<a id="sym-1525888"></a>

## FShaderPipeline::SaveShaderStableKeys

Source/Runtime/RenderCore/Public/Shader.h, строка 2296 · prototype

```
void FShaderPipeline::SaveShaderStableKeys(const FShaderMapPointerTable & InPtrTable,EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & SaveKeyVal) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521513)

<a id="sym-1525889"></a>

## FShaderPipeline::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2299 · prototype

```
FShaderPipeline::LAYOUT_FIELD(FHashedName,TypeName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525890"></a>

## FShaderPipeline::LAYOUT_ARRAY

Source/Runtime/RenderCore/Public/Shader.h, строка 2300 · prototype

```
FShaderPipeline::LAYOUT_ARRAY(TMemoryImagePtr<FShader>,Shaders,SF_NumGraphicsFrequencies)
```

[Одноимённые определения макроса](macros.md#macro-1506)

<a id="sym-1525891"></a>

## FShaderPipeline::LAYOUT_ARRAY

Source/Runtime/RenderCore/Public/Shader.h, строка 2301 · prototype

```
FShaderPipeline::LAYOUT_ARRAY(int32,PermutationIds,SF_NumGraphicsFrequencies)
```

[Одноимённые определения макроса](macros.md#macro-1506)

<a id="sym-1525892"></a>

## operator <

Source/Runtime/RenderCore/Public/Shader.h, строка 2304 · function

```
bool operator <(const FShaderPipeline & Lhs,const FShaderPipeline & Rhs)
```

AST · строки 2304–2307

```
2306 Возвращает Lhs.TypeName.GetHash() < Rhs.TypeName.GetHash()
```

<a id="sym-1525893"></a>

## FShaderPipelineRef::FShaderPipelineRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2312 · function

```
FShaderPipelineRef::FShaderPipelineRef()
```

AST · строки 2312–2312

```
2312 Инициализирует — : ShaderPipeline(nullptr), ShaderMap(nullptr)
2312 Пустое тело функции.
```

<a id="sym-1525894"></a>

## FShaderPipelineRef::FShaderPipelineRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2313 · function

```
FShaderPipelineRef::FShaderPipelineRef(FShaderPipeline * InPipeline,const FShaderMapBase & InShaderMap)
```

AST · строки 2313–2313

```
2313 Инициализирует — : ShaderPipeline(InPipeline), ShaderMap(&InShaderMap)
2313 Вызывает checkSlow(InPipeline)
```

<a id="sym-1525895"></a>

## FShaderPipelineRef::IsValid

Source/Runtime/RenderCore/Public/Shader.h, строка 2315 · function

```
bool FShaderPipelineRef::IsValid() const
```

Результат определяет оператор != для левого операнда ShaderPipeline и правого операнда nullptr.

AST · строки 2315–2315

```
2315 Возвращает ShaderPipeline != nullptr
```

<a id="sym-1525896"></a>

## FShaderPipelineRef::IsNull

Source/Runtime/RenderCore/Public/Shader.h, строка 2316 · function

```
bool FShaderPipelineRef::IsNull() const
```

Результат определяет оператор == для левого операнда ShaderPipeline и правого операнда nullptr.

AST · строки 2316–2316

```
2316 Возвращает ShaderPipeline == nullptr
```

<a id="sym-1525897"></a>

## FShaderPipelineRef::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2319 · function

```
TShaderRef<ShaderType> FShaderPipelineRef::GetShader() const
```

AST · строки 2319–2322

```
2321 Возвращает TShaderRef<ShaderType>(ShaderPipeline->GetShader<ShaderType>(GetPointerTable()), *ShaderMap)
```

<a id="sym-1525898"></a>

## FShaderPipelineRef::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2324 · function

```
TShaderRef<FShader> FShaderPipelineRef::GetShader(EShaderFrequency Frequency) const
```

AST · строки 2324–2327

```
2326 Возвращает TShaderRef<FShader>(ShaderPipeline->GetShader(Frequency), *ShaderMap)
```

<a id="sym-1525899"></a>

## FShaderPipelineRef::GetShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 2329 · function

```
TArray<TShaderRef<FShader>> FShaderPipelineRef::GetShaders() const
```

Возвращает результат ShaderPipeline->GetShaders с аргументами *ShaderMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2329–2332

```
2331 Возвращает ShaderPipeline->GetShaders(*ShaderMap)
```

<a id="sym-1525900"></a>

## FShaderPipelineRef::GetPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2334 · function

```
FShaderPipeline * FShaderPipelineRef::GetPipeline() const
```

AST · строки 2334–2334

```
2334 Возвращает ShaderPipeline
```

<a id="sym-1525901"></a>

## FShaderPipelineRef::GetResource

Source/Runtime/RenderCore/Public/Shader.h, строка 2335 · prototype

```
FShaderMapResource * FShaderPipelineRef::GetResource() const
```

[Разбор связанной реализации](symbols-1526.md#sym-1525993)

<a id="sym-1525902"></a>

## FShaderPipelineRef::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2336 · prototype

```
const FShaderMapPointerTable & FShaderPipelineRef::GetPointerTable() const
```

[Разбор связанной реализации](symbols-1526.md#sym-1525992)

<a id="sym-1525903"></a>

## FShaderPipelineRef::operator ->

Source/Runtime/RenderCore/Public/Shader.h, строка 2338 · function

```
FShaderPipeline * FShaderPipelineRef::operator ->() const
```

AST · строки 2338–2338

```
2338 Вызывает check(ShaderPipeline)
2338 Возвращает ShaderPipeline
```

<a id="sym-1525904"></a>

## DECLARE_DELEGATE_EightParams

Source/Runtime/RenderCore/Public/Shader.h, строка 2345 · prototype

```
DECLARE_DELEGATE_EightParams(FShaderListReport,const TCHAR *,const TCHAR *,const TCHAR *,const TCHAR *,uint32,uint32,const TCHAR *,void *)
```

Явное объявление · строки 2345–2345

```
Объявляет одноадресный делегат. Аргументы объявления — (FShaderListReport,const TCHAR *,const TCHAR *,const TCHAR *,const TCHAR *,uint32,uint32,const TCHAR *,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:111  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type, Param8Type))
```

<a id="sym-1525905"></a>

## FShaderMapContent::FProjectShaderPipelineToKey::operator ()

Source/Runtime/RenderCore/Public/Shader.h, строка 2354 · function

```
FHashedName FShaderMapContent::FProjectShaderPipelineToKey::operator ()(const FShaderPipeline * InShaderPipeline)
```

AST · строки 2354–2354

```
2354 Возвращает InShaderPipeline->TypeName
```

<a id="sym-1525906"></a>

## FShaderMapContent::FShaderMapContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2358 · prototype

```
FShaderMapContent::FShaderMapContent(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522363)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1525907"></a>

## FShaderMapContent::~FShaderMapContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2361 · prototype

```
FShaderMapContent::~FShaderMapContent()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522364)

Комментарий исходника

```
Destructor ensures pipelines cleared up.
```

<a id="sym-1525908"></a>

## FShaderMapContent::GetShaderPlatform

Source/Runtime/RenderCore/Public/Shader.h, строка 2363 · prototype

```
EShaderPlatform FShaderMapContent::GetShaderPlatform() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522365)

<a id="sym-1525909"></a>

## FShaderMapContent::Validate

Source/Runtime/RenderCore/Public/Shader.h, строка 2365 · prototype

```
void FShaderMapContent::Validate(const FShaderMapBase & InShaderMap) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522378)

<a id="sym-1525910"></a>

## FShaderMapContent::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2369 · function

```
ShaderType * FShaderMapContent::GetShader(int32 PermutationId=0) const
```

AST · строки 2369–2374

```
2371 Объявляет — FShader* Shader = GetShader(&ShaderType::GetStaticType(), PermutationId);
2372 Вызывает checkf(Shader != nullptr, TEXT("Failed to find shader type %s in Platform %s"), ShaderType::GetStaticType().GetName(), *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString())
2373 Возвращает static_cast<ShaderType*>(Shader)
```

<a id="sym-1525911"></a>

## FShaderMapContent::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2378 · function

```
ShaderType * FShaderMapContent::GetShader(const typename ShaderType::FPermutationDomain & PermutationVector) const
```

AST · строки 2378–2381

```
2380 Возвращает GetShader<ShaderType>(UE::ShaderPermutationUtils::ConvertToUnspecializedId(GetShaderPlatform(), PermutationVector))
```

<a id="sym-1525912"></a>

## FShaderMapContent::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2384 · function

```
FShader * FShaderMapContent::GetShader(const FShaderType * ShaderType,int32 PermutationId=0) const
```

AST · строки 2384–2387

```
2386 Возвращает GetShader(ShaderType->GetHashedName(), PermutationId)
```

<a id="sym-1525913"></a>

## FShaderMapContent::GetShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2390 · prototype

```
FShader * FShaderMapContent::GetShader(const FHashedName & TypeName,int32 PermutationId=0) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522366)

Комментарий исходника

```
Finds the shader with the given type name.  May return NULL.
```

<a id="sym-1525914"></a>

## FShaderMapContent::HasShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2393 · function

```
bool FShaderMapContent::HasShader(const FHashedName & TypeName,int32 PermutationId) const
```

AST · строки 2393–2397

```
2395 Объявляет — const FShader* Shader = GetShader(TypeName, PermutationId);
2396 Возвращает Shader != nullptr
```

<a id="sym-1525915"></a>

## FShaderMapContent::HasShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2399 · function

```
bool FShaderMapContent::HasShader(const FShaderType * Type,int32 PermutationId) const
```

AST · строки 2399–2402

```
2401 Возвращает HasShader(Type->GetHashedName(), PermutationId)
```

<a id="sym-1525916"></a>

## FShaderMapContent::GetShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 2404 · function

```
TArrayView<const TMemoryImagePtr<FShader>> FShaderMapContent::GetShaders() const
```

AST · строки 2404–2407

```
2406 Возвращает Shaders
```

<a id="sym-1525917"></a>

## FShaderMapContent::GetShaderPipelines

Source/Runtime/RenderCore/Public/Shader.h, строка 2409 · function

```
TArrayView<const TMemoryImagePtr<FShaderPipeline>> FShaderMapContent::GetShaderPipelines() const
```

AST · строки 2409–2412

```
2411 Возвращает ShaderPipelines
```

<a id="sym-1525918"></a>

## FShaderMapContent::AddShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2414 · prototype

```
void FShaderMapContent::AddShader(const FHashedName & TypeName,int32 PermutationId,FShader * Shader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522367)

<a id="sym-1525919"></a>

## FShaderMapContent::FindOrAddShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2416 · prototype

```
FShader * FShaderMapContent::FindOrAddShader(const FHashedName & TypeName,int32 PermutationId,FShader * Shader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522368)

<a id="sym-1525920"></a>

## FShaderMapContent::AddShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2418 · prototype

```
void FShaderMapContent::AddShaderPipeline(FShaderPipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522369)

<a id="sym-1525921"></a>

## FShaderMapContent::FindOrAddShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2420 · prototype

```
FShaderPipeline * FShaderMapContent::FindOrAddShaderPipeline(FShaderPipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522370)

<a id="sym-1525922"></a>

## FShaderMapContent::RemoveShaderTypePermutaion

Source/Runtime/RenderCore/Public/Shader.h, строка 2426 · prototype

```
void FShaderMapContent::RemoveShaderTypePermutaion(const FHashedName & TypeName,int32 PermutationId)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522371)

Комментарий исходника

```
Removes the shader of the given type from the shader map
@param Type Shader type to remove the entry for
```

<a id="sym-1525923"></a>

## FShaderMapContent::RemoveShaderTypePermutaion

Source/Runtime/RenderCore/Public/Shader.h, строка 2428 · function

```
void FShaderMapContent::RemoveShaderTypePermutaion(const FShaderType * Type,int32 PermutationId)
```

AST · строки 2428–2431

```
2430 Вызывает RemoveShaderTypePermutaion(Type->GetHashedName(), PermutationId)
```

<a id="sym-1525924"></a>

## FShaderMapContent::RemoveShaderPipelineType

Source/Runtime/RenderCore/Public/Shader.h, строка 2433 · prototype

```
void FShaderMapContent::RemoveShaderPipelineType(const FShaderPipelineType * ShaderPipelineType)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522372)

<a id="sym-1525925"></a>

## FShaderMapContent::DumpShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2436 · prototype

```
void FShaderMapContent::DumpShaderList(const FShaderMapBase & InShaderMap,FShaderListReport & Out) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522374)

<a id="sym-1525926"></a>

## FShaderMapContent::GetShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2441 · function

```
void FShaderMapContent::GetShaderList(const FShaderMapBase & InShaderMap,const FSHAHash & InMaterialShaderMapHash,TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 2441–2446

```
2443 Объявляет — uint64 TruncatedShaHash;
2444 Вызывает memcpy(&TruncatedShaHash, InMaterialShaderMapHash.Hash, sizeof(uint64))
2445 Вызывает GetShaderList(InShaderMap, TruncatedShaHash, OutShaders)
```

<a id="sym-1525927"></a>

## FShaderMapContent::GetShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2449 · prototype

```
void FShaderMapContent::GetShaderList(const FShaderMapBase & InShaderMap,uint64 InMaterialShaderMapHash,TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522375)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-1525928"></a>

## FShaderMapContent::GetShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2451 · prototype

```
void FShaderMapContent::GetShaderList(const FShaderMapBase & InShaderMap,TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522376)

Комментарий исходника

```
Builds a list of the shaders in a shader map. Key is FShaderType::TypeName
```

<a id="sym-1525929"></a>

## FShaderMapContent::GetShaderPipelineList

Source/Runtime/RenderCore/Public/Shader.h, строка 2454 · prototype

```
void FShaderMapContent::GetShaderPipelineList(const FShaderMapBase & InShaderMap,TArray<FShaderPipelineRef> & OutShaderPipelines,FShaderPipeline::EFilter Filter) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522377)

Комментарий исходника

```
Builds a list of the shader pipelines in a shader map.
```

<a id="sym-1525930"></a>

## FShaderMapContent::GetMaxTextureSamplersShaderMap

Source/Runtime/RenderCore/Public/Shader.h, строка 2457 · prototype

```
uint32 FShaderMapContent::GetMaxTextureSamplersShaderMap(const FShaderMapBase & InShaderMap) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522382)

<a id="sym-1525931"></a>

## FShaderMapContent::GetOutdatedTypes

Source/Runtime/RenderCore/Public/Shader.h, строка 2459 · prototype

```
void FShaderMapContent::GetOutdatedTypes(const FShaderMapBase & InShaderMap,TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522380)

<a id="sym-1525932"></a>

## FShaderMapContent::SaveShaderStableKeys

Source/Runtime/RenderCore/Public/Shader.h, строка 2461 · prototype

```
void FShaderMapContent::SaveShaderStableKeys(const FShaderMapBase & InShaderMap,EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522381)

<a id="sym-1525933"></a>

## FShaderMapContent::GetShaderStatistics

Source/Runtime/RenderCore/Public/Shader.h, строка 2465 · prototype

```
TArray<FGenericShaderStat> FShaderMapContent::GetShaderStatistics(const FShaderMapBase & InShaderMap,FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522385)

<a id="sym-1525934"></a>

## FShaderMapContent::IsEmpty

Source/Runtime/RenderCore/Public/Shader.h, строка 2469 · function

```
bool FShaderMapContent::IsEmpty() const
```

AST · строки 2469–2472

```
2471 Возвращает Shaders.Num() == 0
```

<a id="sym-1525935"></a>

## FShaderMapContent::GetNumShaders

Source/Runtime/RenderCore/Public/Shader.h, строка 2475 · prototype

```
uint32 FShaderMapContent::GetNumShaders() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522383)

Комментарий исходника

```
@return The number of shaders in the map.
```

<a id="sym-1525936"></a>

## FShaderMapContent::GetNumShaderPipelines

Source/Runtime/RenderCore/Public/Shader.h, строка 2478 · function

```
uint32 FShaderMapContent::GetNumShaderPipelines() const
```

Возвращает результат ShaderPipelines.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2478–2481

```
2480 Возвращает ShaderPipelines.Num()
```

<a id="sym-1525937"></a>

## FShaderMapContent::Empty

Source/Runtime/RenderCore/Public/Shader.h, строка 2484 · prototype

```
void FShaderMapContent::Empty()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522388)

Комментарий исходника

```
clears out all shaders and deletes shader pipelines held in the map
```

<a id="sym-1525938"></a>

## FShaderMapContent::GetShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2486 · function

```
FShaderPipeline * FShaderMapContent::GetShaderPipeline(const FHashedName & PipelineTypeName) const
```

AST · строки 2486–2490

```
2488 Объявляет — const int32 Index = Algo::BinarySearchBy(ShaderPipelines, PipelineTypeName, FProjectShaderPipelineToKey());
2489 Возвращает (Index != INDEX_NONE) ? ShaderPipelines[Index].Get() : nullptr
```

<a id="sym-1525939"></a>

## FShaderMapContent::GetShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2492 · function

```
FShaderPipeline * FShaderMapContent::GetShaderPipeline(const FShaderPipelineType * PipelineType) const
```

AST · строки 2492–2495

```
2494 Возвращает GetShaderPipeline(PipelineType->GetHashedName())
```

<a id="sym-1525940"></a>

## FShaderMapContent::HasShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2497 · function

```
bool FShaderMapContent::HasShaderPipeline(const FHashedName & PipelineTypeName) const
```

AST · строки 2497–2497

```
2497 Возвращает GetShaderPipeline(PipelineTypeName) != nullptr
```

<a id="sym-1525941"></a>

## FShaderMapContent::HasShaderPipeline

Source/Runtime/RenderCore/Public/Shader.h, строка 2498 · function

```
bool FShaderMapContent::HasShaderPipeline(const FShaderPipelineType * PipelineType) const
```

AST · строки 2498–2498

```
2498 Возвращает (GetShaderPipeline(PipelineType) != nullptr)
```

<a id="sym-1525942"></a>

## FShaderMapContent::GetMaxNumInstructionsForShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2500 · prototype

```
uint32 FShaderMapContent::GetMaxNumInstructionsForShader(const FShaderMapBase & InShaderMap,FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522384)

<a id="sym-1525943"></a>

## FShaderMapContent::Finalize

Source/Runtime/RenderCore/Public/Shader.h, строка 2502 · prototype

```
void FShaderMapContent::Finalize(const FShaderMapResourceCode * Code)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522387)

<a id="sym-1525944"></a>

## FShaderMapContent::UpdateHash

Source/Runtime/RenderCore/Public/Shader.h, строка 2505 · function

```
void FShaderMapContent::UpdateHash(THashBuilder & Hasher) const
```

AST · строки 2505–2519

```
2507 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
2509   Объявляет — const uint64 TypeNameHash = ShaderTypes[ShaderIndex].GetHash();
2510   Объявляет — const int32 PermutationId = ShaderPermutations[ShaderIndex];
2511   Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
2512   Вызывает Hasher.Update((uint8*)&PermutationId, sizeof(PermutationId))
2514 Перебор — for (const FShaderPipeline* Pipeline : GetShaderPipelines())
2516   Объявляет — const uint64 TypeNameHash = Pipeline->TypeName.GetHash();
2517   Вызывает Hasher.Update((uint8*)&TypeNameHash, sizeof(TypeNameHash))
```

<a id="sym-1525945"></a>

## FShaderMapContent::EmptyShaderPipelines

Source/Runtime/RenderCore/Public/Shader.h, строка 2522 · prototype

```
void FShaderMapContent::EmptyShaderPipelines()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522389)

<a id="sym-1525946"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2526 · prototype

```
FShaderMapContent::LAYOUT_FIELD(FMemoryImageHashTable,ShaderHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525947"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2527 · prototype

```
FShaderMapContent::LAYOUT_FIELD(TMemoryImageArray<FHashedName>,ShaderTypes)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525948"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2528 · prototype

```
FShaderMapContent::LAYOUT_FIELD(TMemoryImageArray<int32>,ShaderPermutations)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525949"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2529 · prototype

```
FShaderMapContent::LAYOUT_FIELD(TMemoryImageArray<TMemoryImagePtr<FShader>>,Shaders)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525950"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2530 · prototype

```
FShaderMapContent::LAYOUT_FIELD(TMemoryImageArray<TMemoryImagePtr<FShaderPipeline>>,ShaderPipelines)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1525951"></a>

## FShaderMapContent::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/Shader.h, строка 2532 · prototype

```
FShaderMapContent::LAYOUT_FIELD(FMemoryImageName,ShaderPlatformName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The ShaderPlatform Name this shader map was compiled with
```

<a id="sym-1525952"></a>

## FShaderMapBase::~FShaderMapBase

Source/Runtime/RenderCore/Public/Shader.h, строка 2538 · prototype

```
FShaderMapBase::~FShaderMapBase()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522350)

<a id="sym-1525953"></a>

## FShaderMapBase::GetResourceCode

Source/Runtime/RenderCore/Public/Shader.h, строка 2540 · prototype

```
FShaderMapResourceCode * FShaderMapBase::GetResourceCode()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522351)

<a id="sym-1525954"></a>

## FShaderMapBase::GetResource

Source/Runtime/RenderCore/Public/Shader.h, строка 2542 · function

```
FShaderMapResource * FShaderMapBase::GetResource() const
```

AST · строки 2542–2542

```
2542 Возвращает Resource
```

<a id="sym-1525955"></a>

## FShaderMapBase::GetResourceChecked

Source/Runtime/RenderCore/Public/Shader.h, строка 2543 · function

```
FShaderMapResource * FShaderMapBase::GetResourceChecked() const
```

AST · строки 2543–2543

```
2543 Вызывает check(Resource)
2543 Возвращает Resource
```

<a id="sym-1525956"></a>

## FShaderMapBase::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2544 · function

```
const FShaderMapPointerTable & FShaderMapBase::GetPointerTable() const
```

Границы Ctags · строки 2544–2544

```
2544 Вызывает check(PointerTable)
2544 Возвращает *PointerTable
```

<a id="sym-1525957"></a>

## FShaderMapBase::GetContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2545 · function

```
const FShaderMapContent * FShaderMapBase::GetContent() const
```

AST · строки 2545–2545

```
2545 Возвращает Content.Object
```

<a id="sym-1525958"></a>

## FShaderMapBase::GetMutableContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2546 · function

```
FShaderMapContent * FShaderMapBase::GetMutableContent()
```

AST · строки 2546–2550

```
2548 Вызывает UnfreezeContent()
2549 Возвращает Content.Object
```

<a id="sym-1525959"></a>

## FShaderMapBase::GetShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2552 · prototype

```
void FShaderMapBase::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

Явное объявление · строки 2552–2552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525960"></a>

## FShaderMapBase::GetShaderPipelineList

Source/Runtime/RenderCore/Public/Shader.h, строка 2553 · prototype

```
void FShaderMapBase::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

Явное объявление · строки 2553–2553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525961"></a>

## FShaderMapBase::DumpShaderList

Source/Runtime/RenderCore/Public/Shader.h, строка 2556 · function

```
void FShaderMapBase::DumpShaderList(FShaderListReport & Out) const
```

AST · строки 2556–2559

```
2558 Вызывает GetContent()->DumpShaderList(*this, Out)
```

<a id="sym-1525962"></a>

## FShaderMapBase::GetShaderPlatform

Source/Runtime/RenderCore/Public/Shader.h, строка 2562 · function

```
EShaderPlatform FShaderMapBase::GetShaderPlatform() const
```

AST · строки 2562–2562

```
2562 Возвращает Content.Object ? Content.Object->GetShaderPlatform() : SP_NumPlatforms
```

<a id="sym-1525963"></a>

## FShaderMapBase::GetFrozenContentSize

Source/Runtime/RenderCore/Public/Shader.h, строка 2563 · function

```
uint32 FShaderMapBase::GetFrozenContentSize() const
```

AST · строки 2563–2563

```
2563 Возвращает Content.FrozenSize
```

<a id="sym-1525964"></a>

## FShaderMapBase::AssignContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2565 · prototype

```
void FShaderMapBase::AssignContent(TMemoryImageObject<FShaderMapContent> InContent)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522352)

<a id="sym-1525965"></a>

## FShaderMapBase::FinalizeContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2567 · prototype

```
void FShaderMapBase::FinalizeContent()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522355)

<a id="sym-1525966"></a>

## FShaderMapBase::UnfreezeContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2568 · prototype

```
void FShaderMapBase::UnfreezeContent()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522356)

<a id="sym-1525967"></a>

## FShaderMapBase::Serialize

Source/Runtime/RenderCore/Public/Shader.h, строка 2569 · prototype

```
bool FShaderMapBase::Serialize(FShaderSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522357)

<a id="sym-1525968"></a>

## FShaderMapBase::GetPermutationFlags

Source/Runtime/RenderCore/Public/Shader.h, строка 2571 · function

```
EShaderPermutationFlags FShaderMapBase::GetPermutationFlags() const
```

AST · строки 2571–2574

```
2573 Возвращает PermutationFlags
```

<a id="sym-1525969"></a>

## FShaderMapBase::ToString

Source/Runtime/RenderCore/Public/Shader.h, строка 2576 · prototype

```
FString FShaderMapBase::ToString() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522360)

<a id="sym-1525970"></a>

## FShaderMapBase::GetShaderStatistics

Source/Runtime/RenderCore/Public/Shader.h, строка 2579 · prototype

```
TArray<FGenericShaderStat> FShaderMapBase::GetShaderStatistics(FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522358)

<a id="sym-1525971"></a>

## FShaderMapBase::GetShaderStatistics

Source/Runtime/RenderCore/Public/Shader.h, строка 2580 · prototype

```
TArray<FGenericShaderStat> FShaderMapBase::GetShaderStatistics(FShader & Shader) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522359)

<a id="sym-1525972"></a>

## FShaderMapBase::GetOutdatedTypes

Source/Runtime/RenderCore/Public/Shader.h, строка 2584 · function

```
void FShaderMapBase::GetOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

Передаёт управление Content.Object->GetOutdatedTypes с аргументами *this, OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes. Сам вызов записан как отдельная инструкция.

AST · строки 2584–2587

```
2586 Вызывает Content.Object->GetOutdatedTypes(*this, OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes)
```

<a id="sym-1525973"></a>

## FShaderMapBase::SaveShaderStableKeys

Source/Runtime/RenderCore/Public/Shader.h, строка 2588 · function

```
void FShaderMapBase::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

Передаёт управление Content.Object->SaveShaderStableKeys с аргументами *this, TargetShaderPlatform, SaveKeyVal. Сам вызов записан как отдельная инструкция.

AST · строки 2588–2591

```
2590 Вызывает Content.Object->SaveShaderStableKeys(*this, TargetShaderPlatform, SaveKeyVal)
```

<a id="sym-1525974"></a>

## FShaderMapBase::AssociateWithAsset

Source/Runtime/RenderCore/Public/Shader.h, строка 2596 · function

```
void FShaderMapBase::AssociateWithAsset(const FName & AssetPath)
```

Передаёт управление AssociatedAssets.Add с аргументами AssetPath. Сам вызов записан как отдельная инструкция.

AST · строки 2596–2599

```
2598 Вызывает AssociatedAssets.Add(AssetPath)
```

<a id="sym-1525975"></a>

## FShaderMapBase::AssociateWithAssets

Source/Runtime/RenderCore/Public/Shader.h, строка 2601 · function

```
void FShaderMapBase::AssociateWithAssets(const FShaderMapAssetPaths & AssetPaths)
```

Передаёт управление AssociatedAssets.Append с аргументами AssetPaths. Сам вызов записан как отдельная инструкция.

AST · строки 2601–2604

```
2603 Вызывает AssociatedAssets.Append(AssetPaths)
```

<a id="sym-1525976"></a>

## FShaderMapBase::GetAssociatedAssets

Source/Runtime/RenderCore/Public/Shader.h, строка 2606 · function

```
const FShaderMapAssetPaths & FShaderMapBase::GetAssociatedAssets() const
```

Границы Ctags · строки 2606–2609

```
2608 Возвращает AssociatedAssets
```

<a id="sym-1525977"></a>

## FShaderMapBase::FShaderMapBase

Source/Runtime/RenderCore/Public/Shader.h, строка 2613 · prototype

```
FShaderMapBase::FShaderMapBase()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522349)

<a id="sym-1525978"></a>

## FShaderMapBase::AssignCopy

Source/Runtime/RenderCore/Public/Shader.h, строка 2615 · prototype

```
void FShaderMapBase::AssignCopy(const FShaderMapBase & Source)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522353)

<a id="sym-1525979"></a>

## FShaderMapBase::InitResource

Source/Runtime/RenderCore/Public/Shader.h, строка 2617 · prototype

```
void FShaderMapBase::InitResource()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522354)

<a id="sym-1525980"></a>

## FShaderMapBase::DestroyContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2618 · prototype

```
void FShaderMapBase::DestroyContent()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522361)

<a id="sym-1525981"></a>

## FShaderMapBase::GetContentTypeDesc

Source/Runtime/RenderCore/Public/Shader.h, строка 2621 · prototype

```
const FTypeLayoutDesc & FShaderMapBase::GetContentTypeDesc() const
```

Явное объявление · строки 2621–2621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525982"></a>

## FShaderMapBase::CreatePointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2622 · prototype

```
FShaderMapPointerTable * FShaderMapBase::CreatePointerTable() const
```

Явное объявление · строки 2622–2622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1525983"></a>

## FShaderMapBase::PostFinalizeContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2623 · function

```
void FShaderMapBase::PostFinalizeContent()
```

AST · строки 2623–2623

```
2623 Пустое тело функции.
```

<a id="sym-1525984"></a>

## TShaderMap::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2642 · function

```
const PointerTableType & TShaderMap::GetPointerTable() const
```

Границы Ctags · строки 2642–2642

```
2642 Возвращает static_cast<const PointerTableType&>(FShaderMapBase::GetPointerTable())
```

<a id="sym-1525985"></a>

## TShaderMap::GetContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2643 · function

```
const ContentType * TShaderMap::GetContent() const
```

AST · строки 2643–2643

```
2643 Возвращает static_cast<const ContentType*>(FShaderMapBase::GetContent())
```

<a id="sym-1525986"></a>

## TShaderMap::GetMutableContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2644 · function

```
ContentType * TShaderMap::GetMutableContent()
```

AST · строки 2644–2644

```
2644 Возвращает static_cast<ContentType*>(FShaderMapBase::GetMutableContent())
```

<a id="sym-1525987"></a>

## TShaderMap::FinalizeContent

Source/Runtime/RenderCore/Public/Shader.h, строка 2646 · function

```
void TShaderMap::FinalizeContent()
```

AST · строки 2646–2653

```
2648 Объявляет — ContentType* LocalContent = this->GetMutableContent();
2649 Вызывает check(LocalContent)
2650 Вызывает LocalContent->Finalize(this->GetResourceCode())
2651 Вызывает LocalContent->Validate(*this)
2652 Вызывает FShaderMapBase::FinalizeContent()
```

<a id="sym-1525988"></a>

## TShaderMap::GetContentTypeDesc

Source/Runtime/RenderCore/Public/Shader.h, строка 2656 · function

```
const FTypeLayoutDesc & TShaderMap::GetContentTypeDesc() const
```

Границы Ctags · строки 2656–2656

```
2656 Возвращает StaticGetTypeLayoutDesc<ContentType>()
```

<a id="sym-1525989"></a>

## TShaderMap::CreatePointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2657 · function

```
FShaderMapPointerTable * TShaderMap::CreatePointerTable() const
```

AST · строки 2657–2657

```
2657 Возвращает new PointerTableType()
```

<a id="sym-1525990"></a>

## TShaderRefBase::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2661 · function

```
const PointerTableType & TShaderRefBase::GetPointerTable() const
```

Границы Ctags · строки 2661–2665

```
2663 Вызывает checkSlow(ShaderMap)
2664 Возвращает static_cast<const PointerTableType&>(ShaderMap->GetPointerTable())
```

<a id="sym-1525991"></a>

## TShaderRefBase::GetResource

Source/Runtime/RenderCore/Public/Shader.h, строка 2668 · function

```
FShaderMapResource * TShaderRefBase::GetResource() const
```

AST · строки 2668–2672

```
2670 Вызывает checkSlow(ShaderMap)
2671 Возвращает ShaderMap->GetResource()
```

<a id="sym-1525992"></a>

## FShaderPipelineRef::GetPointerTable

Source/Runtime/RenderCore/Public/Shader.h, строка 2674 · function

```
const FShaderMapPointerTable & FShaderPipelineRef::GetPointerTable() const
```

Границы Ctags · строки 2674–2678

```
2676 Вызывает checkSlow(ShaderMap)
2677 Возвращает ShaderMap->GetPointerTable()
```

<a id="sym-1525993"></a>

## FShaderPipelineRef::GetResource

Source/Runtime/RenderCore/Public/Shader.h, строка 2680 · function

```
FShaderMapResource * FShaderPipelineRef::GetResource() const
```

AST · строки 2680–2684

```
2682 Вызывает checkSlow(ShaderMap)
2683 Возвращает ShaderMap->GetResource()
```

<a id="sym-1525994"></a>

## TShaderMapRef::TShaderMapRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2691 · function

```
TShaderMapRef::TShaderMapRef(const typename ShaderType::ShaderMapType * ShaderIndex)
```

AST · строки 2691–2697

```
2692 Инициализирует — : TShaderRef<ShaderType>(ShaderIndex->template GetShader<ShaderType>(/* PermutationId = */ 0))
2694 Операция — static_assert( std::is_same_v<typename ShaderType::FPermutationDomain, FShaderPermutationNone>, "Missing permutation vector argument for shader that have a permutation domain.");
```

<a id="sym-1525995"></a>

## TShaderMapRef::TShaderMapRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2699 · function

```
TShaderMapRef::TShaderMapRef(const typename ShaderType::ShaderMapType * ShaderIndex,const typename ShaderType::FPermutationDomain & PermutationVector)
```

AST · строки 2699–2705

```
2702 Инициализирует — : TShaderRef<ShaderType>(ShaderIndex->template GetShader<ShaderType>(PermutationVector.ToDimensionValueId()))
2704 Вызывает checkf(TShaderRef<ShaderType>::SpecConsts.Num() == ShaderType::FPermutationDomain::SpecializationCount, TEXT("Shader returned without specialization constant values."))
```

<a id="sym-1525996"></a>

## TOptionalShaderMapRef::TOptionalShaderMapRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2713 · function

```
TOptionalShaderMapRef::TOptionalShaderMapRef(const typename ShaderType::ShaderMapType * ShaderIndex)
```

AST · строки 2713–2715

```
2713 Инициализирует — : TShaderRef<ShaderType>(TShaderRef<ShaderType>::Cast(ShaderIndex->GetShader(&ShaderType::GetStaticType())))
2715 Пустое тело функции.
```

<a id="sym-1525997"></a>

## TOptionalShaderMapRef::TOptionalShaderMapRef

Source/Runtime/RenderCore/Public/Shader.h, строка 2717 · function

```
TOptionalShaderMapRef::TOptionalShaderMapRef(const typename ShaderType::ShaderMapType * ShaderIndex,const typename ShaderType::FPermutationDomain & PermutationVector)
```

AST · строки 2717–2722

```
2720 Инициализирует — : TShaderRef<ShaderType>(ShaderIndex->template GetShader<ShaderType>(PermutationVector.ToDimensionValueId()))
2721 Пустое тело функции.
```

<a id="sym-1525998"></a>

## DumpShaderStats

Source/Runtime/RenderCore/Public/Shader.h, строка 2730 · prototype

```
void DumpShaderStats(EShaderPlatform Platform,EShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521514)

Комментарий исходника

```
Dumps shader stats to the log. Will also print some shader pipeline information.
@param Platform  - Platform to dump shader info for, use SP_NumPlatforms for all
@param Frequency - Whether to dump PS or VS info, use SF_NumFrequencies to dump both
```

<a id="sym-1525999"></a>

## DumpShaderPipelineStats

Source/Runtime/RenderCore/Public/Shader.h, строка 2736 · prototype

```
void DumpShaderPipelineStats(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521515)

Комментарий исходника

```
Dumps shader pipeline stats to the log. Does not include material (eg shader pipeline instance) information.
@param Platform  - Platform to dump shader info for, use SP_NumPlatforms for all
```

<a id="sym-1526000"></a>

## FindShaderTypeByName

Source/Runtime/RenderCore/Public/Shader.h, строка 2743 · prototype

```
FShaderType * FindShaderTypeByName(const FHashedName & ShaderTypeName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521516)

Комментарий исходника

```
Finds the shader type with a given name.
@param ShaderTypeName - The name of the shader type to find.
@return The shader type, or NULL if none matched.
```

