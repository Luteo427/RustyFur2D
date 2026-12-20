# Записи 1521001–1522000

[По модулям](README.md) · [Предыдущий том](symbols-1521.md) · [Следующий том](symbols-1523.md)

<a id="sym-1521001"></a>

## FRenderTargetPool::GetElementById

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 658 · function

```
FPooledRenderTarget * FRenderTargetPool::GetElementById(uint32 Id) const
```

AST · строки 658–668

```
662 Если (Id >= (uint32)PooledRenderTargets.Num())
664   Возвращает 0
667 Возвращает PooledRenderTargets[Id]
```

<a id="sym-1521002"></a>

## FRenderTargetPool::CompactPool

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 670 · function

```
void FRenderTargetPool::CompactPool()
```

AST · строки 670–687

```
672 Цикл — for (uint32 i = 0, Num = (uint32)PooledRenderTargets.Num(); i < Num; )
674   Объявляет — FPooledRenderTarget* Element = PooledRenderTargets[i];
676   Если (!Element)
678     Вызывает PooledRenderTargets.RemoveAtSwap(i)
679     Вызывает PooledRenderTargetHashes.RemoveAtSwap(i)
680     Операция — --Num
682   Иначе
684     Операция — ++i
```

<a id="sym-1521003"></a>

## FPooledRenderTarget::OnFrameStart

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 689 · function

```
bool FPooledRenderTarget::OnFrameStart()
```

AST · строки 689–708

```
692 Если (!IsFree())
694   Вызывает check(!UnusedForNFrames)
695   Возвращает false
698 Операция — ++UnusedForNFrames
701 Если (UnusedForNFrames > 10)
704   Возвращает true
707 Возвращает false
```

<a id="sym-1521004"></a>

## FPooledRenderTarget::SetDebugLabelName

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 710 · function

```
void FPooledRenderTarget::SetDebugLabelName(FRHICommandListBase & RHICmdList,const TCHAR * Name)
```

AST · строки 710–722

```
712 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
714   Если (FCString::Strcmp(Desc.DebugName, Name))
716     Записывает в Desc.DebugName значение Name
717     Вызывает RHICmdList.BindDebugLabelName(GetRHI(), Name)
719   Ветка препроцессора — #else
720     Записывает в Desc.DebugName значение Name
```

<a id="sym-1521005"></a>

## FPooledRenderTarget::ComputeMemorySize

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 724 · function

```
uint32 FPooledRenderTarget::ComputeMemorySize() const
```

AST · строки 724–752

```
726 Объявляет — uint32 Size = 0;
727 Если (Desc.Is2DTexture())
729   Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.TargetableTexture)
730   Если (RenderTargetItem.ShaderResourceTexture != RenderTargetItem.TargetableTexture)
732     Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.ShaderResourceTexture)
735 Иначе
735   Если (Desc.Is3DTexture())
737     Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.TargetableTexture)
738     Если (RenderTargetItem.ShaderResourceTexture != RenderTargetItem.TargetableTexture)
740       Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.ShaderResourceTexture)
743   Иначе
745     Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.TargetableTexture)
746     Если (RenderTargetItem.ShaderResourceTexture != RenderTargetItem.TargetableTexture)
748       Обновляет Size операцией += с RHIComputeMemorySize(RenderTargetItem.ShaderResourceTexture)
751 Возвращает Size
```

<a id="sym-1521006"></a>

## FPooledRenderTarget::IsFree

Source/Runtime/RenderCore/Private/RenderTargetPool.cpp, строка 754 · function

```
bool FPooledRenderTarget::IsFree() const
```

AST · строки 754–761

```
756 Объявляет — uint32 RefCount = GetRefCount();
757 Вызывает check(RefCount >= 1)
760 Возвращает RefCount == 1
```

<a id="sym-1521007"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Private/RenderTransform.cpp, строка 7 · function

```
FRenderBounds FRenderBounds::TransformBy(const FMatrix44f & M) const
```

AST · строки 7–36

```
9 Объявляет — FVector3f Origin = GetCenter();
10 Объявляет — FVector3f Extent = GetExtent();
12 Объявляет — const VectorRegister VecOrigin = VectorLoadFloat3(&Origin);
13 Объявляет — const VectorRegister VecExtent = VectorLoadFloat3(&Extent);
15 Объявляет — const VectorRegister m0 = VectorLoadAligned(M.M[0]);
16 Объявляет — const VectorRegister m1 = VectorLoadAligned(M.M[1]);
17 Объявляет — const VectorRegister m2 = VectorLoadAligned(M.M[2]);
18 Объявляет — const VectorRegister m3 = VectorLoadAligned(M.M[3]);
20 Объявляет — VectorRegister NewOrigin = VectorMultiply(VectorReplicate(VecOrigin, 0), m0);
21 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 1), m1, NewOrigin)
22 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 2), m2, NewOrigin)
23 Записывает в NewOrigin значение VectorAdd(NewOrigin, m3)
25 Объявляет — VectorRegister NewExtent = VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 0), m0));
26 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 1), m1)))
27 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 2), m2)))
29 Вызывает VectorStoreFloat3(NewExtent, &(Extent.X))
30 Вызывает VectorStoreFloat3(NewOrigin, &(Origin.X))
32 Объявляет — FRenderBounds Result;
33 Записывает в Result.Min значение Origin - Extent
34 Записывает в Result.Max значение Origin + Extent
35 Возвращает Result
```

<a id="sym-1521008"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Private/RenderTransform.cpp, строка 38 · function

```
FRenderBounds FRenderBounds::TransformBy(const FMatrix44d & M) const
```

AST · строки 38–67

```
40 Объявляет — FVector3f Origin = GetCenter();
41 Объявляет — FVector3f Extent = GetExtent();
43 Объявляет — const VectorRegister VecOrigin = VectorLoadFloat3(&Origin);
44 Объявляет — const VectorRegister VecExtent = VectorLoadFloat3(&Extent);
46 Объявляет — const VectorRegister4Double m0 = VectorLoadAligned(M.M[0]);
47 Объявляет — const VectorRegister4Double m1 = VectorLoadAligned(M.M[1]);
48 Объявляет — const VectorRegister4Double m2 = VectorLoadAligned(M.M[2]);
49 Объявляет — const VectorRegister4Double m3 = VectorLoadAligned(M.M[3]);
51 Объявляет — VectorRegister4Double NewOrigin = VectorMultiply(VectorReplicate(VecOrigin, 0), m0);
52 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 1), m1, NewOrigin)
53 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 2), m2, NewOrigin)
54 Записывает в NewOrigin значение VectorAdd(NewOrigin, m3)
56 Объявляет — VectorRegister4Double NewExtent = VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 0), m0));
57 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 1), m1)))
58 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 2), m2)))
60 Вызывает VectorStoreFloat3(NewExtent, &(Extent.X))
61 Вызывает VectorStoreFloat3(NewOrigin, &(Origin.X))
63 Объявляет — FRenderBounds Result;
64 Записывает в Result.Min значение Origin - Extent
65 Записывает в Result.Max значение Origin + Extent
66 Возвращает Result
```

<a id="sym-1521009"></a>

## FRenderBounds::TransformBy

Source/Runtime/RenderCore/Private/RenderTransform.cpp, строка 69 · function

```
FRenderBounds FRenderBounds::TransformBy(const FRenderTransform & T) const
```

AST · строки 69–72

```
71 Возвращает TransformBy(T.ToMatrix44f())
```

<a id="sym-1521010"></a>

## operator <<

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 117 · function

```
FArchive & operator <<(FArchive & Ar,FDeprecatedSerializedPackedNormal & N)
```

Границы Ctags · строки 117–121

```
119 Операция — Ar << N.Vector.Packed
120 Возвращает Ar
```

<a id="sym-1521011"></a>

## operator <<

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,FPackedNormal & N)
```

Границы Ctags · строки 123–127

```
125 Операция — Ar << N.Vector.Packed
126 Возвращает Ar
```

<a id="sym-1521012"></a>

## operator <<

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 129 · function

```
FArchive & operator <<(FArchive & Ar,FPackedRGBA16N & N)
```

Границы Ctags · строки 129–136

```
131 Операция — Ar << N.X
132 Операция — Ar << N.Y
133 Операция — Ar << N.Z
134 Операция — Ar << N.W
135 Возвращает Ar
```

<a id="sym-1521013"></a>

## FPackedPosition::operator FVector3f

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 145 · function

```
FPackedPosition::operator FVector3f() const
```

Возвращает результат FVector3f с аргументами Vector.X/1023.f, Vector.Y/1023.f, Vector.Z/511.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–149

```
148 Возвращает FVector3f(Vector.X/1023.f, Vector.Y/1023.f, Vector.Z/511.f)
```

<a id="sym-1521014"></a>

## FPackedPosition::GetVectorRegister

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 154 · function

```
VectorRegister FPackedPosition::GetVectorRegister() const
```

AST · строки 154–161

```
156 Объявляет — FVector3f UnpackedVect = *this;
158 Объявляет — VectorRegister VectorToUnpack = VectorLoadFloat3_W0(&UnpackedVect);
160 Возвращает VectorToUnpack
```

<a id="sym-1521015"></a>

## FPackedPosition::Set

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 166 · function

```
void FPackedPosition::Set(const FVector3f & InVector)
```

AST · строки 166–180

```
168 Вызывает check (FMath::Abs<float>(InVector.X) <= 1.f && FMath::Abs<float>(InVector.Y) <= 1.f && FMath::Abs<float>(InVector.Z) <= 1.f)
170 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
172   Вызывает check (false)
173   Ветка препроцессора — #else
176     Записывает в Vector.X значение FMath::Clamp<int32>(FMath::TruncToInt(InVector.X * 1023.0f),-1023,1023)
177     Записывает в Vector.Y значение FMath::Clamp<int32>(FMath::TruncToInt(InVector.Y * 1023.0f),-1023,1023)
178     Записывает в Vector.Z значение FMath::Clamp<int32>(FMath::TruncToInt(InVector.Z * 511.0f),-511,511)
```

<a id="sym-1521016"></a>

## FPackedPosition::Set

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 183 · function

```
void FPackedPosition::Set(const FVector3d & InVector)
```

AST · строки 183–186

```
185 Вызывает Set(FVector3f(InVector))
```

<a id="sym-1521017"></a>

## operator <<

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 191 · function

```
FArchive & operator <<(FArchive & Ar,FPackedPosition & N)
```

Границы Ctags · строки 191–195

```
194 Возвращает Ar << N.Packed
```

<a id="sym-1521018"></a>

## CalcMipMapExtent3D

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 197 · function

```
void CalcMipMapExtent3D(uint32 TextureSizeX,uint32 TextureSizeY,uint32 TextureSizeZ,EPixelFormat Format,uint32 MipIndex,uint32 & OutXExtent,uint32 & OutYExtent,uint32 & OutZExtent)
```

AST · строки 197–203

```
200 Записывает в OutXExtent значение FMath::Max<uint32>(TextureSizeX >> MipIndex, GPixelFormats[Format].BlockSizeX)
201 Записывает в OutYExtent значение FMath::Max<uint32>(TextureSizeY >> MipIndex, GPixelFormats[Format].BlockSizeY)
202 Записывает в OutZExtent значение FMath::Max<uint32>(TextureSizeZ >> MipIndex, GPixelFormats[Format].BlockSizeZ)
```

<a id="sym-1521019"></a>

## CalcTextureMipMapSize3D

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 205 · function

```
SIZE_T CalcTextureMipMapSize3D(uint32 TextureSizeX,uint32 TextureSizeY,uint32 TextureSizeZ,EPixelFormat Format,uint32 MipIndex)
```

AST · строки 205–208

```
207 Возвращает GPixelFormats[Format].Get3DTextureMipSizeInBytes(TextureSizeX, TextureSizeY, TextureSizeZ, MipIndex)
```

<a id="sym-1521020"></a>

## CalcTextureSize3D

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 210 · function

```
SIZE_T CalcTextureSize3D(uint32 SizeX,uint32 SizeY,uint32 SizeZ,EPixelFormat Format,uint32 MipCount)
```

AST · строки 210–213

```
212 Возвращает GPixelFormats[Format].Get3DTextureSizeInBytes(SizeX, SizeY, SizeZ, MipCount)
```

<a id="sym-1521021"></a>

## CalcMipMapExtent

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 215 · function

```
FIntPoint CalcMipMapExtent(uint32 TextureSizeX,uint32 TextureSizeY,EPixelFormat Format,uint32 MipIndex)
```

AST · строки 215–219

```
218 Возвращает FIntPoint(FMath::Max<uint32>(TextureSizeX >> MipIndex, GPixelFormats[Format].BlockSizeX), FMath::Max<uint32>(TextureSizeY >> MipIndex, GPixelFormats[Format].BlockSizeY))
```

<a id="sym-1521022"></a>

## CalcTextureMipMapSize

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 221 · function

```
SIZE_T CalcTextureMipMapSize(uint32 TextureSizeX,uint32 TextureSizeY,EPixelFormat Format,uint32 MipIndex)
```

AST · строки 221–224

```
223 Возвращает GPixelFormats[Format].Get2DTextureMipSizeInBytes(TextureSizeX, TextureSizeY, MipIndex)
```

<a id="sym-1521023"></a>

## CalcTextureSize

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 226 · function

```
SIZE_T CalcTextureSize(uint32 SizeX,uint32 SizeY,EPixelFormat Format,uint32 MipCount)
```

AST · строки 226–229

```
228 Возвращает GPixelFormats[Format].Get2DTextureSizeInBytes(SizeX, SizeY, MipCount)
```

<a id="sym-1521024"></a>

## CopyTextureData2D

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 231 · function

```
void CopyTextureData2D(const void * Source,void * Dest,uint32 SizeY,EPixelFormat Format,uint32 SourceStride,uint32 DestStride)
```

AST · строки 231–270

```
233 Объявляет — const uint32 BlockSizeY = GPixelFormats[Format].BlockSizeY;
234 Объявляет — const uint32 NumBlocksY = (SizeY + BlockSizeY - 1) / BlockSizeY;
237 Если (SourceStride == DestStride || DestStride == 0)
240   Если (ensure(Source))
242     Вызывает FMemory::ParallelMemcpy(Dest,Source,NumBlocksY * SourceStride, EMemcpyCachePolicy::StoreUncached)
244   Иначе
246     Вызывает FMemory::Memzero(Dest,NumBlocksY * SourceStride)
249 Иначе
252   Объявляет — const uint32 NumBytesPerRow = FMath::Min<uint32>(SourceStride, DestStride);
253   Цикл — for(uint32 BlockY = 0;BlockY < NumBlocksY;++BlockY)
255     Если (ensure(Source))
257       Вызывает FMemory::ParallelMemcpy( (uint8*)Dest + DestStride * BlockY, (uint8*)Source + SourceStride * BlockY, NumBytesPerRow, EMemcpyCachePolicy::StoreUncached )
264     Иначе
266       Вызывает FMemory::Memzero((uint8*)Dest + DestStride * BlockY, NumBytesPerRow)
```

<a id="sym-1521025"></a>

## GetPixelFormatValidChannels

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 272 · function

```
EPixelFormatChannelFlags GetPixelFormatValidChannels(EPixelFormat InPixelFormat)
```

AST · строки 272–373

```
274 Объявляет — static constexpr EPixelFormatChannelFlags PixelFormatToChannelFlags[] = { EPixelFormatChannelFlags::None, // PF_Unknown, EPixelFormatChannelFlags::RGBA, // PF_A32B32G32R32F EPixelFormatChannelFlags::RGBA, // PF_B8G8R8A8 EPixelFormatChannelFlags::R, // PF_G8 EPixelFormatChannelFlags::R, // PF_G16 EPixelFormatChannelFlags::RGB, // PF_DXT1 EPixelFormatChannelFlags::RGBA, // PF_DXT3 EPixelFormatChannelFlags::RGBA, // PF_DXT5 EPixelFormatChannelFlags::RG, // PF_UYVY EPixelFormatChannelFlags::RGB, // PF_FloatRGB EPixelFormatChannelFlags::RGBA, // PF_FloatRGBA EPixelFormatChannelFlags::None, // PF_DepthStencil EPixelFormatChannelFlags::None, // PF_ShadowDepth EPixelFormatChannelFlags::R, // PF_R32_FLOAT EPixelFormatChannelFlags::RG, // PF_G16R16 EPixelFormatChannelFlags::RG, // PF_G16R16F EPixelFormatChannelFlags::RG, // PF_G16R16F_FILTER EPixelFormatChannelFlags::RG, // PF_G32R32F EPixelFormatChannelFlags::RGBA, // PF_A2B10G10R10 EPixelFormatChannelFlags::RGBA, // PF_A16B16G16R16 EPixelFormatChannelFlags::None, // PF_D24 EPixelFormatChannelFlags::R, // PF_R16F EPixelFormatChannelFlags::R, // PF_R16F_FILTER EPixelFormatChannelFlags::RG, // PF_BC5 EPixelFormatChannelFlags::RG, // PF_V8U8 EPixelFormatChannelFlags::A, // PF_A1 EPixelFormatChannelFlags::RGB, // PF_FloatR11G11B10 EPixelFormatChannelFlags::A, // PF_A8 EPixelFormatChannelFlags::R, // PF_R32_UINT EPixelFormatChannelFlags::RGBA, // PF_R32_SINT EPixelFormatChannelFlags::RGBA, // PF_PVRTC2 EPixelFormatChannelFlags::RGBA, // PF_PVRTC4 EPixelFormatChannelFlags::R, // PF_R16_UINT EPixelFormatChannelFlags::R, // PF_R16_SINT EPixelFormatChannelFlags::RGBA, // PF_R16G16B16A16_UINT EPixelFormatChannelFlags::RGBA, // PF_R16G16B16A16_SINT EPixelFormatChannelFlags::RGB, // PF_R5G6B5_UNORM EPixelFormatChannelFlags::RGBA, // PF_R8G8B8A8 EPixelFormatChannelFlags::RGBA, // PF_A8R8G8B8 EPixelFormatChannelFlags::R, // PF_BC4 EPixelFormatChannelFlags::RG, // PF_R8G8 EPixelFormatChannelFlags::RGB, // PF_ATC_RGB EPixelFormatChannelFlags::RGBA, // PF_ATC_RGBA_E EPixelFormatChannelFlags::RGBA, // PF_ATC_RGBA_I EPixelFormatChannelFlags::G, // PF_X24_G8 EPixelFormatChannelFlags::RGB, // PF_ETC1 EPixelFormatChannelFlags::RGB, // PF_ETC2_RGB EPixelFormatChannelFlags::RGBA, // PF_ETC2_RGBA EPixelFormatChannelFlags::RGBA, // PF_R32G32B32A32_UINT EPixelFormatChannelFlags::RG, // PF_R16G16_UINT EPixelFormatChannelFlags::RGB, // PF_ASTC_4x4 EPixelFormatChannelFlags::RGB, // PF_ASTC_6x6 EPixelFormatChannelFlags::RGB, // PF_ASTC_8x8 EPixelFormatChannelFlags::RGB, // PF_ASTC_10x10 EPixelFormatChannelFlags::RGB, // PF_ASTC_12x12 EPixelFormatChannelFlags::RGB, // PF_BC6H EPixelFormatChannelFlags::RGBA, // PF_BC7 EPixelFormatChannelFlags::R, // PF_R8_UINT EPixelFormatChannelFlags::None, // PF_L8 EPixelFormatChannelFlags::RGBA, // PF_XGXR8 EPixelFormatChannelFlags::RGBA, // PF_R8G8B8A8_UINT EPixelFormatChannelFlags::RGBA, // PF_R8G8B8A8_SNORM EPixelFormatChannelFlags::RGBA, // PF_R16G16B16A16_UNORM EPixelFormatChannelFlags::RGBA, // PF_R16G16B16A16_SNORM EPixelFormatChannelFlags::RGBA, // PF_PLATFORM_HDR_0 EPixelFormatChannelFlags::RGBA, // PF_PLATFORM_HDR_1 EPixelFormatChannelFlags::RGBA, // PF_PLATFORM_HDR_2 EPixelFormatChannelFlags::None, // PF_NV12 EPixelFormatChannelFlags::RG, // PF_R32G32_UINT EPixelFormatChannelFlags::R, // PF_ETC2_R11_EAC EPixelFormatChannelFlags::RG, // PF_ETC2_RG11_EAC EPixelFormatChannelFlags::R, // PF_R8 EPixelFormatChannelFlags::RGBA, // PF_B5G5R5A1_UNORM EPixelFormatChannelFlags::RGB, // PF_ASTC_4x4_HDR EPixelFormatChannelFlags::RGB, // PF_ASTC_6x6_HDR EPixelFormatChannelFlags::RGB, // PF_ASTC_8x8_HDR EPixelFormatChannelFlags::RGB, // PF_ASTC_10x10_HDR EPixelFormatChannelFlags::RGB, // PF_ASTC_12x12_HDR EPixelFormatChannelFlags::RG, // PF_G16R16_SNORM EPixelFormatChannelFlags::RG, // PF_R8G8_UINT EPixelFormatChannelFlags::RGB, // PF_R32G32B32_UINT EPixelFormatChannelFlags::RGB, // PF_R32G32B32_SINT EPixelFormatChannelFlags::RGB, // PF_R32G32B32F EPixelFormatChannelFlags::R, // PF_R8_SINT EPixelFormatChannelFlags::R, // PF_R64_UINT EPixelFormatChannelFlags::RGB, // PF_R9G9B9EXP5 EPixelFormatChannelFlags::None, // PF_P010 EPixelFormatChannelFlags::RG, // PF_ASTC_4x4_NORM_RG EPixelFormatChannelFlags::RG, // PF_ASTC_6x6_NORM_RG EPixelFormatChannelFlags::RG, // PF_ASTC_8x8_NORM_RG EPixelFormatChannelFlags::RG, // PF_ASTC_10x10_NORM_RG EPixelFormatChannelFlags::RG, // PF_ASTC_12x12_NORM_RG EPixelFormatChannelFlags::RG, // PF_R16G16_SINT EPixelFormatChannelFlags::RGB, // PF_R8G8B8 };
371 Операция — static_assert(UE_ARRAY_COUNT(PixelFormatToChannelFlags) == (uint8)PF_MAX, "Missing pixel format");
372 Возвращает (InPixelFormat < PF_MAX) ? PixelFormatToChannelFlags[(uint8)InPixelFormat] : EPixelFormatChannelFlags::None
```

<a id="sym-1521026"></a>

## GetCubeFaceName

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 375 · function

```
const TCHAR * GetCubeFaceName(ECubeFace Face)
```

AST · строки 375–394

```
377 Выбор ветви — switch(Face)
379   Ветка CubeFace_PosX
380     Возвращает TEXT("PosX")
381   Ветка CubeFace_NegX
382     Возвращает TEXT("NegX")
383   Ветка CubeFace_PosY
384     Возвращает TEXT("PosY")
385   Ветка CubeFace_NegY
386     Возвращает TEXT("NegY")
387   Ветка CubeFace_PosZ
388     Возвращает TEXT("PosZ")
389   Ветка CubeFace_NegZ
390     Возвращает TEXT("NegZ")
391   Ветка default
392     Возвращает TEXT("")
```

<a id="sym-1521027"></a>

## GetCubeFaceFromName

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 396 · function

```
ECubeFace GetCubeFaceFromName(const FString & Name)
```

AST · строки 396–425

```
399 Если (Name.EndsWith(TEXT("PosX")))
401   Возвращает CubeFace_PosX
403 Иначе
403   Если (Name.EndsWith(TEXT("NegX")))
405     Возвращает CubeFace_NegX
407   Иначе
407     Если (Name.EndsWith(TEXT("PosY")))
409       Возвращает CubeFace_PosY
411     Иначе
411       Если (Name.EndsWith(TEXT("NegY")))
413         Возвращает CubeFace_NegY
415       Иначе
415         Если (Name.EndsWith(TEXT("PosZ")))
417           Возвращает CubeFace_PosZ
419         Иначе
419           Если (Name.EndsWith(TEXT("NegZ")))
421             Возвращает CubeFace_NegZ
424 Возвращает CubeFace_MAX
```

<a id="sym-1521028"></a>

## FVector4VertexDeclaration::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 431 · function

```
void FVector4VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 431–436

```
433 Объявляет — FVertexDeclarationElementList Elements;
434 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float4, 0, sizeof(FVector4f)))
435 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1521029"></a>

## FVector4VertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 437 · function

```
void FVector4VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1521030"></a>

## GetVertexDeclarationFVector4

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 445 · function

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector4()
```

Границы Ctags · строки 445–448

```
447 Возвращает FVector4VertexDeclaration.VertexDeclarationRHI
```

<a id="sym-1521031"></a>

## FVector3VertexDeclaration::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 454 · function

```
void FVector3VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 454–459

```
456 Объявляет — FVertexDeclarationElementList Elements;
457 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(FVector3f)))
458 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1521032"></a>

## FVector3VertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 460 · function

```
void FVector3VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1521033"></a>

## GetVertexDeclarationFVector3

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 468 · function

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector3()
```

Границы Ctags · строки 468–471

```
470 Возвращает GVector3VertexDeclaration.VertexDeclarationRHI
```

<a id="sym-1521034"></a>

## FVector2VertexDeclaration::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 477 · function

```
void FVector2VertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 477–482

```
479 Объявляет — FVertexDeclarationElementList Elements;
480 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, sizeof(FVector2f)))
481 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1521035"></a>

## FVector2VertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 483 · function

```
void FVector2VertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1521036"></a>

## GetVertexDeclarationFVector2

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 491 · function

```
FVertexDeclarationRHIRef & GetVertexDeclarationFVector2()
```

Границы Ctags · строки 491–494

```
493 Возвращает GVector2VertexDeclaration.VertexDeclarationRHI
```

<a id="sym-1521037"></a>

## PlatformGPUSceneUsesUniformBufferView

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 496 · function

```
bool PlatformGPUSceneUsesUniformBufferView(const FStaticShaderPlatform Platform)
```

AST · строки 496–499

```
498 Возвращает IsMobilePlatform(Platform) && FDataDrivenShaderPlatformInfo::GetSupportsUniformBufferObjects(Platform)
```

<a id="sym-1521038"></a>

## MobileAllowFramebufferFetch

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 501 · function

```
bool MobileAllowFramebufferFetch(const FStaticShaderPlatform Platform)
```

Возвращает результат FReadOnlyCVARCache::MobileAllowFramebufferFetch с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает FReadOnlyCVARCache::MobileAllowFramebufferFetch(Platform)
```

<a id="sym-1521039"></a>

## MobileRequiresSceneDepthAux

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 506 · function

```
bool MobileRequiresSceneDepthAux(const FStaticShaderPlatform Platform)
```

AST · строки 506–524

```
508 Объявляет — const bool bMobileHDR = IsMobileHDR();
510 Если (MobileAllowFramebufferFetch(Platform) && !MobileUsesFullDepthPrepass(Platform))
513   Если (IsMetalMobilePlatform(Platform))
515     Возвращает true
517   Иначе
517     Если (bMobileHDR && !IsMobileDeferredShadingEnabled(Platform))
519       Возвращает (IsAndroidOpenGLESPlatform(Platform) || IsVulkanMobilePlatform(Platform))
523 Возвращает false
```

<a id="sym-1521040"></a>

## SupportsTextureCubeArray

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 526 · function

```
bool SupportsTextureCubeArray(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 526–532

```
528 Возвращает FeatureLevel >= ERHIFeatureLevel::SM5 // requries ES3.2 feature set || IsMobileDeferredShadingEnabled(GetFeatureLevelShaderPlatform(FeatureLevel)) || MobileForwardEnableClusteredReflections(GetFeatureLevelShaderPlatform(FeatureLevel))
```

<a id="sym-1521041"></a>

## MaskedInEarlyPass

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 534 · function

```
bool MaskedInEarlyPass(const FStaticShaderPlatform Platform)
```

AST · строки 534–545

```
536 Объявляет — static IConsoleVariable* CVarEarlyZPassOnlyMaterialMasking = IConsoleManager::Get().FindConsoleVariable(TEXT("r.EarlyZPassOnlyMaterialMasking"));
537 Если (IsMobilePlatform(Platform))
539   Возвращает FReadOnlyCVARCache::MobileEarlyZPass(Platform) == 2 || MobileUsesFullDepthPrepass(Platform)
541 Иначе
543   Возвращает (CVarEarlyZPassOnlyMaterialMasking && CVarEarlyZPassOnlyMaterialMasking->GetInt() != 0)
```

<a id="sym-1521042"></a>

## AllowPixelDepthOffset

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 547 · function

```
bool AllowPixelDepthOffset(const FStaticShaderPlatform Platform)
```

AST · строки 547–555

```
549 Если (IsMobilePlatform(Platform))
551   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.AllowPixelDepthOffset"));
552   Возвращает CVar->GetValueOnAnyThread() != 0
554 Возвращает true
```

<a id="sym-1521043"></a>

## AllowPerPixelShadingModels

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 557 · function

```
bool AllowPerPixelShadingModels(const FStaticShaderPlatform Platform)
```

AST · строки 557–565

```
559 Если (IsMobilePlatform(Platform))
561   Объявляет — static FShaderPlatformCachedIniValue<int32> CVarAllowPerPixelShadingModels(TEXT("r.Mobile.AllowPerPixelShadingModels"));
562   Возвращает CVarAllowPerPixelShadingModels.Get(Platform) != 0
564 Возвращает true
```

<a id="sym-1521044"></a>

## GetPlatformShadingModelsMask

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 567 · function

```
uint32 GetPlatformShadingModelsMask(const FStaticShaderPlatform Platform)
```

AST · строки 567–575

```
569 Если (IsMobilePlatform(Platform))
571   Объявляет — static FShaderPlatformCachedIniValue<int32> CVarMobileShadingModelsMask(TEXT("r.Mobile.ShadingModelsMask"));
572   Возвращает static_cast<uint32>(CVarMobileShadingModelsMask.Get(Platform))
574 Возвращает 0xFFFFFFFF
```

<a id="sym-1521045"></a>

## IsMobileAmbientOcclusionEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 580 · function

```
bool IsMobileAmbientOcclusionEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 580–584

```
582 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileAmbientOcclusionIniValue(TEXT("r.Mobile.AmbientOcclusion"));
583 Возвращает IsMobilePlatform(Platform) && MobileAmbientOcclusionIniValue.Get(Platform)
```

<a id="sym-1521046"></a>

## AreMobileScreenSpaceReflectionsEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 587 · function

```
bool AreMobileScreenSpaceReflectionsEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 587–591

```
589 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileScreenSpaceReflectionsIniValue(TEXT("r.Mobile.ScreenSpaceReflections"));
590 Возвращает IsMobilePlatform(Platform) && MobileScreenSpaceReflectionsIniValue.Get(Platform)
```

<a id="sym-1521047"></a>

## IsMobileDistanceFieldEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 593 · function

```
bool IsMobileDistanceFieldEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 593–596

```
595 Возвращает IsMobilePlatform(Platform) && FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields(Platform) && IsUsingDistanceFields(Platform)
```

<a id="sym-1521048"></a>

## IsMobileMovableSpotlightShadowsEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 598 · function

```
bool IsMobileMovableSpotlightShadowsEnabled(const FStaticShaderPlatform Platform)
```

Возвращает результат FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadow с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает FReadOnlyCVARCache::MobileEnableMovableSpotlightsShadow(Platform)
```

<a id="sym-1521049"></a>

## IsMobileCapsuleShadowsEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 603 · function

```
bool IsMobileCapsuleShadowsEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 603–607

```
605 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileCapsuleShadowsIniValue(TEXT("r.Mobile.EnableCapsuleShadows"));
606 Возвращает IsMobilePlatform(Platform) && MobileCapsuleShadowsIniValue.Get(Platform)
```

<a id="sym-1521050"></a>

## IsMobileCapsuleDirectShadowsEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 609 · function

```
bool IsMobileCapsuleDirectShadowsEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 609–613

```
611 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileCapsuleDirectShadowsIniValue(TEXT("r.Mobile.EnableCapsuleDirectShadows"));
612 Возвращает IsMobilePlatform(Platform) && IsMobileCapsuleShadowsEnabled(Platform) && MobileCapsuleDirectShadowsIniValue.Get(Platform)
```

<a id="sym-1521051"></a>

## MobileForwardEnableClusteredReflections

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 615 · function

```
bool MobileForwardEnableClusteredReflections(const FStaticShaderPlatform Platform)
```

AST · строки 615–619

```
617 Объявляет — static FShaderPlatformCachedIniValue<bool> MobileForwardEnableClusteredReflectionsIniValue(TEXT("r.Mobile.Forward.EnableClusteredReflections"));
618 Возвращает MobileForwardEnableClusteredReflectionsIniValue.Get(Platform)
```

<a id="sym-1521052"></a>

## MobileUsesShadowMaskTexture

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 621 · function

```
bool MobileUsesShadowMaskTexture(const FStaticShaderPlatform Platform)
```

AST · строки 621–630

```
623 Объявляет — const bool bMoveablePointOrSpotLightShadowsEnabledForward = !IsMobileDeferredShadingEnabled(Platform) && (IsMobileMovableSpotlightShadowsEnabled(Platform) || FReadOnlyCVARCache::EnablePointLightShadows(Platform)) && MobileForwardEnableLocalLights(Platform);
625 Объявляет — const bool bMobileCapsuleShadowsEnabled = IsMobileCapsuleDirectShadowsEnabled(Platform);
626 Объявляет — const bool bMobileDistanceFieldEnabled = IsMobileDistanceFieldEnabled(Platform);
627 Объявляет — const bool bForcedDepthPrepass = FReadOnlyCVARCache::MobileEarlyZPass(Platform) == 1;
629 Возвращает (bForcedDepthPrepass || bMobileDistanceFieldEnabled || bMobileCapsuleShadowsEnabled || bMoveablePointOrSpotLightShadowsEnabledForward)
```

<a id="sym-1521053"></a>

## MobileUsesExtendedGBuffer

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 633 · function

```
bool MobileUsesExtendedGBuffer(FStaticShaderPlatform ShaderPlatform)
```

AST · строки 633–643

```
641 Объявляет — static FShaderPlatformCachedIniValue<int32> MobileExtendedGBufferIniValue(TEXT("r.Mobile.ExtendedGBuffer"));
642 Возвращает MobileExtendedGBufferIniValue.Get(ShaderPlatform) != 0
```

<a id="sym-1521054"></a>

## MobileUsesGBufferCustomData

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 646 · function

```
bool MobileUsesGBufferCustomData(FStaticShaderPlatform ShaderPlatform)
```

AST · строки 646–650

```
649 Возвращает MobileUsesExtendedGBuffer(ShaderPlatform) || !IsStaticLightingAllowed()
```

<a id="sym-1521055"></a>

## MobileBasePassAlwaysUsesCSM

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 652 · function

```
bool MobileBasePassAlwaysUsesCSM(const FStaticShaderPlatform Platform)
```

AST · строки 652–664

```
654 Объявляет — static TConsoleVariableData<int32>* CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.Shadow.CSMShaderCullingMethod"));
655 Если (IsMobileDeferredShadingEnabled(Platform))
658   Возвращает true
660 Иначе
662   Возвращает CVar && (CVar->GetValueOnAnyThread() & 0xF) == 5 && IsMobileDistanceFieldEnabled(Platform)
```

<a id="sym-1521056"></a>

## MobileUsesFullDepthPrepass

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 666 · function

```
bool MobileUsesFullDepthPrepass(const FStaticShaderPlatform Platform)
```

AST · строки 666–679

```
668 Объявляет — const bool bForcedDepthPrepass = (FReadOnlyCVARCache::MobileEarlyZPass(Platform) == 1 || IsUsingDBuffers(Platform) || IsStencilForLODDitherEnabled(Platform));
669 Если (!bForcedDepthPrepass)
672   Если (!IsMobileDeferredShadingEnabled(Platform) || MobileAllowFramebufferFetch(Platform))
675     Возвращает MobileUsesShadowMaskTexture(Platform) || IsMobileAmbientOcclusionEnabled(Platform)
678 Возвращает bForcedDepthPrepass
```

<a id="sym-1521057"></a>

## ShouldForceFullDepthPass

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 681 · function

```
bool ShouldForceFullDepthPass(const FStaticShaderPlatform Platform)
```

AST · строки 681–702

```
683 Если (IsMobilePlatform(Platform))
685   Возвращает MobileUsesFullDepthPrepass(Platform)
687 Иначе
689   Объявляет — const bool bNaniteEnabled = UseNanite(Platform);
690   Объявляет — const bool bDBufferAllowed = IsUsingDBuffers(Platform);
691   Объявляет — const bool bVirtualTextureEnabled = UseVirtualTexturing(Platform);
692   Объявляет — const bool bStencilLODDither = IsStencilForLODDitherEnabled(Platform);
694   Объявляет — static const auto AOComputeCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AmbientOcclusion.Compute"));
695   Объявляет — const bool bAOCompute = AOComputeCVar->GetValueOnAnyThread() > 0;
697   Объявляет — const bool bEarlyZMaterialMasking = MaskedInEarlyPass(Platform);
700   Возвращает bNaniteEnabled || bAOCompute || bDBufferAllowed || bVirtualTextureEnabled || bStencilLODDither || bEarlyZMaterialMasking || IsForwardShadingEnabled(Platform) || IsUsingSelectiveBasePassOutputs(Platform)
```

<a id="sym-1521058"></a>

## SupportsGen4TAA

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 704 · function

```
bool SupportsGen4TAA(const FStaticShaderPlatform Platform)
```

AST · строки 704–713

```
706 Если (IsMobilePlatform(Platform))
708   Объявляет — static FShaderPlatformCachedIniValue<bool> MobileSupportsGen4TAAIniValue(TEXT("r.Mobile.SupportsGen4TAA"));
709   Возвращает (MobileSupportsGen4TAAIniValue.Get(Platform) != 0)
712 Возвращает true
```

<a id="sym-1521059"></a>

## SupportsTSR

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 715 · function

```
bool SupportsTSR(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsGen5TemporalAA с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsGen5TemporalAA(Platform)
```

<a id="sym-1521060"></a>

## GetEditorShaderPlatform

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 720 · function

```
EShaderPlatform GetEditorShaderPlatform(EShaderPlatform ShaderPlatform)
```

AST · строки 720–735

```
722 Объявляет — EShaderPlatform ActualShaderPlatform = ShaderPlatform;
724 Ветка препроцессора — #if WITH_EDITOR
725   Если (GIsEditor)
727     Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ActualShaderPlatform))
729       Записывает в ActualShaderPlatform значение FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(ActualShaderPlatform)
734 Возвращает ActualShaderPlatform
```

<a id="sym-1521061"></a>

## GetAllPossiblePreviewPlatformsForMainShaderFormat

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 787 · function

```
void GetAllPossiblePreviewPlatformsForMainShaderFormat(TArray<EShaderPlatform> & OutPreviewPlatforms,FName MainShaderFormat)
```

AST · строки 787–809

```
789 Цикл — for (int i = 0; i < EShaderPlatform::SP_NumPlatforms; ++i)
791   Объявляет — EShaderPlatform ShaderPlatform = EShaderPlatform(i);
792   Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
794     Объявляет — bool bIsPreviewPlatform = FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ShaderPlatform);
795     Если (bIsPreviewPlatform)
797       Объявляет — EShaderPlatform ParentShaderPlatform = FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(ShaderPlatform);
798       Если (FDataDrivenShaderPlatformInfo::IsValid(ParentShaderPlatform))
800         Объявляет — bool bIsSameShaderFormat = FDataDrivenShaderPlatformInfo::GetShaderFormat(ParentShaderPlatform) == MainShaderFormat;
801         Если (bIsSameShaderFormat)
803           Вызывает OutPreviewPlatforms.Add(ShaderPlatform)
```

<a id="sym-1521062"></a>

## RenderUtilsInit

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 812 · function

```
void RenderUtilsInit()
```

AST · строки 812–1083

```
814 Вызывает checkf(GIsRHIInitialized, TEXT("RenderUtilsInit() may only be called once RHI is initialized."))
816 Вызывает FReadOnlyCVARCache::Initialize()
817 Вызывает FShaderPlatformConfig::Initialize()
819 Вызывает GForwardShadingPlatformMask.Fill(GUseForwardShading == 1)
821 Объявляет — static IConsoleVariable* DBufferVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DBuffer"));
822 Вызывает GDBufferPlatformMask.Fill(DBufferVar && DBufferVar->GetInt())
824 Объявляет — static IConsoleVariable* SelectiveBasePassOutputsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SelectiveBasePassOutputs"));
825 Вызывает GSelectiveBasePassOutputsPlatformMask.Fill(SelectiveBasePassOutputsCVar && SelectiveBasePassOutputsCVar->GetInt())
827 Объявляет — static IConsoleVariable* DistanceFieldsCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DistanceFields"));
828 Вызывает GDistanceFieldsPlatformMask.Fill(DistanceFieldsCVar && DistanceFieldsCVar->GetInt())
830 Объявляет — static IConsoleVariable* RayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
832 Вызывает GSimpleSkyDiffusePlatformMask.Fill(false)
833 Вызывает GVelocityEncodeDepthPlatformMask.Fill(false)
834 Вызывает GNaniteFallbackMeshesPlatformMask.Fill(true)
835 Вызывает GRayTracingPlatformMask.Fill(false)
836 Вызывает GRayTracingShadersPlatformMask.Fill(false)
838 Ветка препроцессора — #if WITH_EDITOR
839   Объявляет — ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager();
840   Если (TargetPlatformManager)
842     Перебор — for (ITargetPlatformSettings* TargetPlatformSettings : TargetPlatformManager->GetTargetPlatformSettings())
844       Объявляет — TArray<FName> PlatformPossibleShaderFormats;
845       Вызывает TargetPlatformSettings->GetAllPossibleShaderFormats(PlatformPossibleShaderFormats)
847       Перебор — for (FName Format : PlatformPossibleShaderFormats)
849         Объявляет — EShaderPlatform ShaderPlatform = ShaderFormatNameToShaderPlatform(Format);
850         Объявляет — TArray<EShaderPlatform> PossiblePreviewPlatformsAndMainPlatform;
851         Вызывает GetAllPossiblePreviewPlatformsForMainShaderFormat(PossiblePreviewPlatformsAndMainPlatform, Format)
852         Вызывает PossiblePreviewPlatformsAndMainPlatform.Add(ShaderPlatform)
854         Перебор — for (EShaderPlatform ShaderPlatformToEdit : PossiblePreviewPlatformsAndMainPlatform)
856           Объявляет — uint32 ShaderPlatformIndex = static_cast<uint32>(ShaderPlatformToEdit);
858           Объявляет — uint64 Mask = 1ull << ShaderPlatformToEdit;
860           Если (!FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatformToEdit))
862             Переходит к следующей итерации — continue;
865           Записывает в GForwardShadingPlatformMask[ShaderPlatformIndex] значение TargetPlatformSettings->UsesForwardShading()
867           Записывает в GDBufferPlatformMask[ShaderPlatformIndex] значение IsMobilePlatform(ShaderPlatformToEdit) ? TargetPlatformSettings->UsesMobileDBuffer() : TargetPlatformSettings->UsesDBuffer()
869           Записывает в GSelectiveBasePassOutputsPlatformMask[ShaderPlatformIndex] значение TargetPlatformSettings->UsesSelectiveBasePassOutputs()
871           Записывает в GNaniteFallbackMeshesPlatformMask[ShaderPlatformIndex] значение !TargetPlatformSettings->ShouldStripNaniteFallbackMeshes()
873           Записывает в GDistanceFieldsPlatformMask[ShaderPlatformIndex] значение TargetPlatformSettings->UsesDistanceFields()
875           Записывает в GSimpleSkyDiffusePlatformMask[ShaderPlatformIndex] значение TargetPlatformSettings->ForcesSimpleSkyDiffuse()
877           Записывает в GVelocityEncodeDepthPlatformMask[ShaderPlatformIndex] значение TargetPlatformSettings->VelocityEncodeDepth()
881       Если (TargetPlatformSettings->UsesRayTracing())
883         Объявляет — TArray<FName> PlatformRayTracingShaderFormats;
884         Вызывает TargetPlatformSettings->GetRayTracingShaderFormats(PlatformRayTracingShaderFormats)
886         Объявляет — const bool bRayTracingShadersEnabled = TargetPlatformSettings->GetRayTracingMode() == ERayTracingRuntimeMode::Full;
888         Перебор — for (FName FormatName : PlatformRayTracingShaderFormats)
890           Объявляет — EShaderPlatform MainShaderPlatform = ShaderFormatNameToShaderPlatform(FormatName);
891           Объявляет — TArray<EShaderPlatform> PossiblePreviewPlatformsAndMainPlatform;
892           Вызывает GetAllPossiblePreviewPlatformsForMainShaderFormat(PossiblePreviewPlatformsAndMainPlatform, FormatName)
894           Вызывает PossiblePreviewPlatformsAndMainPlatform.Add(MainShaderPlatform)
896           Перебор — for (EShaderPlatform ShaderPlatform : PossiblePreviewPlatformsAndMainPlatform)
898             Объявляет — uint32 ShaderPlatformIndex = static_cast<uint32>(ShaderPlatform);
899             Записывает в GRayTracingPlatformMask[ShaderPlatformIndex] значение true
900             Записывает в GRayTracingShadersPlatformMask[ShaderPlatformIndex] значение bRayTracingShadersEnabled
907   Ветка препроцессора — #else // WITH_EDITOR
908     Если (IsMobilePlatform(GMaxRHIShaderPlatform))
910       Объявляет — static IConsoleVariable* MobileDBufferCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DBuffer"));
911       Вызывает GDBufferPlatformMask.Fill(MobileDBufferCVar && MobileDBufferCVar->GetInt())
914     Если (RayTracingCVar && RayTracingCVar->GetInt() && GRHISupportsRayTracing)
916       Вызывает GRayTracingPlatformMask.Fill(true)
918       Если (GRHISupportsRayTracingShaders)
920         Вызывает GRayTracingShadersPlatformMask.Fill(true)
926     Объявляет — const FString PlatformName(FPlatformProperties::IniPlatformName());
927     Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
929     Объявляет — const FString CategoryName = PlatformInfo.TargetSettingsIniSectionName;
930     Если (!CategoryName.IsEmpty())
932       Объявляет — FConfigFile PlatformIniFile;
933       Если (FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Engine"), /*bIsBaseIniName*/ true, *PlatformName))
935         Объявляет — bool bNaniteFallbackMeshes = false;
936         Если (PlatformIniFile.GetBool(*CategoryName, TEXT("bGenerateNaniteFallbackMeshes"), bNaniteFallbackMeshes))
938           Вызывает GNaniteFallbackMeshesPlatformMask.Fill(bNaniteFallbackMeshes)
941         Объявляет — bool bDistanceFields = false;
942         Если (PlatformIniFile.GetBool(*CategoryName, TEXT("bEnableDistanceFields"), bDistanceFields) && !bDistanceFields)
944           Вызывает GDistanceFieldsPlatformMask.Fill(false)
948         Объявляет — FString RayTracingModeString;
949         Вызывает GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("RayTracingMode"), RayTracingModeString, GEngineIni)
951         Если (RayTracingModeString.Equals(TEXT("Inline"), ESearchCase::IgnoreCase))
953           Вызывает GRayTracingShadersPlatformMask.Fill(false)
955         Иначе
955           Если (RayTracingModeString.Equals(TEXT("Full"), ESearchCase::IgnoreCase))
959           Иначе
959             Если (RayTracingModeString.Equals(TEXT("Disabled"), ESearchCase::IgnoreCase))
961               Вызывает GRayTracingShadersPlatformMask.Fill(false)
962               Вызывает GRayTracingPlatformMask.Fill(false)
964             Иначе
966               Объявляет — bool bRayTracing = false;
967               Если (PlatformIniFile.GetBool(*CategoryName, TEXT("bEnableRayTracing"), bRayTracing) && !bRayTracing)
969                 Вызывает GRayTracingPlatformMask.Fill(false)
992 Объявляет — auto GetRayTracingModeName = [](ERayTracingMode Mode) { switch (Mode) { case ERayTracingMode::Enabled: return TEXT("enabled"); case ERayTracingMode::Dynamic: return TEXT("enabled (dynamic)"); } return TEXT("disabled"); };
1004 Если (RayTracingCVar && RayTracingCVar->GetInt())
1006   Объявляет — const int32 RayTracingInt = RayTracingCVar->GetInt();
1008   Объявляет — ERayTracingMode DesiredRayTracingMode = ERayTracingMode::Disabled;
1009   Если (RayTracingInt != 0)
1011     Если (GRayTracingEnableOnDemand == 1)
1013       Записывает в DesiredRayTracingMode значение ERayTracingMode::Dynamic
1015     Иначе
1018       Объявляет — static const auto RayTracingEnableCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Raytracing.Enable"));
1020       Если (RayTracingEnableCVar && RayTracingEnableCVar->GetValueOnAnyThread() != 0)
1022         Записывает в DesiredRayTracingMode значение ERayTracingMode::Enabled
1027   Объявляет — const bool bRayTracingAllowedOnCurrentPlatform = (GRayTracingPlatformMask[(int)GMaxRHIShaderPlatform]);
1028   Если (GRHISupportsRayTracing && bRayTracingAllowedOnCurrentPlatform)
1030     Записывает в GRayTracingMode значение DesiredRayTracingMode
1032     Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing is %ls. Reason: r.RayTracing=%d and r.RayTracing.EnableOnDemand=%d.", GetRayTracingModeName(GRayTracingMode), RayTracingInt, GRayTracingEnableOnDemand)
1039     Объявляет — IConsoleVariable* SkinCacheCompileShadersCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SkinCache.CompileShaders"));
1040     Объявляет — const bool bUseRayTracing = (int32)GRayTracingMode >= (int32)ERayTracingMode::Enabled;
1041     Если (bUseRayTracing && SkinCacheCompileShadersCVar->GetInt() <= 0)
1043       Записывает в GRayTracingMode значение ERayTracingMode::Disabled
1045       Вызывает UE_LOGF(LogRendererCore, Fatal, "Ray tracing requires skin cache to be enabled. Set r.SkinCache.CompileShaders>=1.")
1048     Объявляет — const bool bRayTracingShadersAllowedOnCurrentPlatform = GRayTracingShadersPlatformMask[(int)GMaxRHIShaderPlatform];
1049     Если (GRHISupportsRayTracingShaders && bRayTracingShadersAllowedOnCurrentPlatform)
1051       Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing shaders are enabled.")
1053     Иначе
1055       Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing shaders are disabled.")
1058   Иначе
1060     Если (!GRHISupportsRayTracing)
1062       Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing is disabled. Reason: not supported by current RHI.")
1064     Иначе
1066       Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing is disabled. Reason: disabled on current platform.")
1070 Иначе
1072   Вызывает UE_LOGF(LogRendererCore, Log, "Ray tracing is disabled. Reason: disabled through project setting (r.RayTracing=0).")
1075 Если (!FReadOnlyCVARCache::MobileAllowFramebufferFetch(GMaxRHIShaderPlatform))
1077   Записывает в GSupportsShaderFramebufferFetch значение false
1078   Записывает в GSupportsShaderMRTFramebufferFetch значение false
1079   Записывает в GSupportsShaderDepthStencilFetch значение false
1080   Записывает в GSupportsPixelLocalStorage значение false
1081   Записывает в GSupportsShaderFramebufferFetchProgrammableBlending значение false
```

<a id="sym-1521063"></a>

## RenderUtilsInit::__anon0fd3cc7c0102

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 993 · function

```
RenderUtilsInit::__anon0fd3cc7c0102(ERayTracingMode Mode)
```

Лямбда AST · строки 993–1002

```
992 Захват лямбды — []
994 Выбор ветви — switch (Mode)
996   Ветка ERayTracingMode::Enabled
997     Возвращает TEXT("enabled")
998   Ветка ERayTracingMode::Dynamic
999     Возвращает TEXT("enabled (dynamic)")
1001 Возвращает TEXT("disabled")
```

<a id="sym-1521064"></a>

## FUnitCubeVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1091 · function

```
void FUnitCubeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1091–1117

```
1093 Объявляет — const int32 NumVerts = 8;
1094 Объявляет — TArray<FVector4f> Verts;
1095 Вызывает Verts.SetNumUninitialized(NumVerts)
1097 Цикл — for (uint32 Z = 0; Z < 2; Z++)
1099   Цикл — for (uint32 Y = 0; Y < 2; Y++)
1101     Цикл — for (uint32 X = 0; X < 2; X++)
1103       Объявляет — const FVector4f Vertex = FVector4f( (X ? -1.f : 1.f), (Y ? -1.f : 1.f), (Z ? -1.f : 1.f), 1.f );
1110       Записывает в Verts[GetCubeVertexIndex(X, Y, Z)] значение Vertex
1116 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FUnitCubeVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Verts))
```

<a id="sym-1521065"></a>

## FUnitCubeIndexBuffer::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1126 · function

```
void FUnitCubeIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1126–1130

```
1129 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FUnitCubeIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GCubeIndices))
```

<a id="sym-1521066"></a>

## FUnitCubeAABBVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1141 · function

```
void FUnitCubeAABBVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1141–1151

```
1143 Объявляет — const FVector3f Vertices[] = { FVector3f(-0.5f, -0.5f, -0.5f), FVector3f( 0.5f, 0.5f, 0.5f), };
1150 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FUnitCubeAABBVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices))
```

<a id="sym-1521067"></a>

## GetUnitCubeVertexBuffer

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1161 · function

```
FBufferRHIRef & GetUnitCubeVertexBuffer()
```

Границы Ctags · строки 1161–1164

```
1163 Возвращает GUnitCubeVertexBuffer.VertexBufferRHI
```

<a id="sym-1521068"></a>

## GetUnitCubeIndexBuffer

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1166 · function

```
FBufferRHIRef & GetUnitCubeIndexBuffer()
```

Границы Ctags · строки 1166–1169

```
1168 Возвращает GUnitCubeIndexBuffer.IndexBufferRHI
```

<a id="sym-1521069"></a>

## GetUnitCubeAABBVertexBuffer

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1172 · function

```
FBufferRHIRef & GetUnitCubeAABBVertexBuffer()
```

Границы Ctags · строки 1172–1175

```
1174 Возвращает GUnitCubeAABBVertexBuffer.VertexBufferRHI
```

<a id="sym-1521070"></a>

## QuantizeSceneBufferSize

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1178 · function

```
void QuantizeSceneBufferSize(const FIntPoint & InBufferSize,FIntPoint & OutBufferSize,const uint32 SuggestedDivisor)
```

AST · строки 1178–1192

```
1181 Объявляет — const uint32 RenderingDividableBy = 8;
1183 Операция — static_assert(RenderingDividableBy % SUBSTRATE_TILE_SIZE == 0, "Ensure sizes are dividable by SUBSTRATE_TILE_SIZE");
1185 Объявляет — const uint32 DividableBy = FMath::Max(RenderingDividableBy, SuggestedDivisor);
1187 Вызывает checkf(DividableBy % RenderingDividableBy == 0, TEXT("A lot of rendering features assume that buffer size is dividable by %u"), RenderingDividableBy)
1189 Объявляет — const uint32 Mask = ~(DividableBy - 1);
1190 Записывает в OutBufferSize.X значение (InBufferSize.X + DividableBy - 1) & Mask
1191 Записывает в OutBufferSize.Y значение (InBufferSize.Y + DividableBy - 1) & Mask
```

<a id="sym-1521071"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1194 · function

```
bool UseVirtualTexturing(const FStaticShaderPlatform InShaderPlatform)
```

AST · строки 1194–1199

```
1197 Объявляет — static FTargetPlatformCachedIniValue<int32> PerTargetCVar(TEXT("r.VirtualTextures"));
1198 Возвращает PerTargetCVar.Get(InShaderPlatform) != 0
```

<a id="sym-1521072"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1201 · function

```
bool UseVirtualTexturing(const ITargetPlatformSettings * InTargetPlatform)
```

AST · строки 1201–1209

```
1203 Если (InTargetPlatform != nullptr)
1205   Объявляет — static FTargetPlatformCachedIniValue<int32> PerTargetCVar(TEXT("r.VirtualTextures"));
1206   Возвращает PerTargetCVar.Get(FName(InTargetPlatform->IniPlatformName())) != 0
1208 Возвращает UseVirtualTexturing(GMaxRHIShaderPlatform)
```

<a id="sym-1521073"></a>

## UseVirtualTexturing

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1211 · function

```
bool UseVirtualTexturing(const FStaticShaderPlatform InShaderPlatform,const ITargetPlatformSettings * InTargetPlatform)
```

AST · строки 1211–1214

```
1213 Возвращает InTargetPlatform != nullptr ? UseVirtualTexturing(InTargetPlatform) : UseVirtualTexturing(InShaderPlatform)
```

<a id="sym-1521074"></a>

## UseVirtualTextureLightmap

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1216 · function

```
bool UseVirtualTextureLightmap(const FStaticShaderPlatform InShaderPlatform,const ITargetPlatformSettings * InTargetPlatform)
```

AST · строки 1216–1226

```
1218 Объявляет — static FTargetPlatformCachedIniValue<int32> PerTargetCVar(TEXT("r.VirtualTexturedLightmaps"));
1220 Если (InTargetPlatform != nullptr)
1222   Возвращает UseVirtualTexturing(InTargetPlatform) && PerTargetCVar.Get(FName(InTargetPlatform->IniPlatformName())) != 0
1225 Возвращает UseVirtualTexturing(InShaderPlatform) && PerTargetCVar.Get(InShaderPlatform) != 0
```

<a id="sym-1521075"></a>

## UseNaniteLandscapeMesh

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1228 · function

```
bool UseNaniteLandscapeMesh(EShaderPlatform ShaderPlatform)
```

Возвращает результат DoesPlatformSupportNanite с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает DoesPlatformSupportNanite(ShaderPlatform)
```

<a id="sym-1521076"></a>

## UseShaderPipelines

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1233 · function

```
bool UseShaderPipelines(EShaderPlatform ShaderPlatform)
```

AST · строки 1233–1238

```
1235 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.ShaderPipelines"));
1236 Объявляет — bool bUseShaderPipelines = PerPlatformCVar.Get(ShaderPlatform) != 0;
1237 Возвращает bUseShaderPipelines
```

<a id="sym-1521077"></a>

## UseRemoveUnsedInterpolators

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1240 · function

```
bool UseRemoveUnsedInterpolators(EShaderPlatform ShaderPlatform)
```

AST · строки 1240–1245

```
1242 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.Shaders.RemoveUnusedInterpolators"));
1243 Объявляет — bool bRemoveUnusedInterpolators = PerPlatformCVar.Get(ShaderPlatform) != 0;
1244 Возвращает bRemoveUnusedInterpolators
```

<a id="sym-1521078"></a>

## ExcludeNonPipelinedShaderTypes

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1247 · function

```
bool ExcludeNonPipelinedShaderTypes(EShaderPlatform ShaderPlatform)
```

AST · строки 1247–1261

```
1249 Если (RHISupportsShaderPipelines(ShaderPlatform))
1251   Объявляет — bool bShaderPipelinesAreEnabled = UseShaderPipelines(ShaderPlatform);
1252   Если (bShaderPipelinesAreEnabled)
1254     Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.Material.ExcludeNonPipelinedShaders"));
1255     Объявляет — bool bExcludeNonPipelinedShaders = PerPlatformCVar.Get(ShaderPlatform) != 0;
1256     Возвращает bExcludeNonPipelinedShaders
1260 Возвращает false
```

<a id="sym-1521079"></a>

## PlatformSupportsVelocityRendering

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1263 · function

```
bool PlatformSupportsVelocityRendering(const FStaticShaderPlatform Platform)
```

AST · строки 1263–1272

```
1265 Если (IsMobilePlatform(Platform))
1268   Возвращает SupportsGen4TAA(Platform) || PlatformSupportsOpenXRMotionVectors(Platform)
1271 Возвращает true
```

<a id="sym-1521080"></a>

## DoesPlatformSupportNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1274 · function

```
bool DoesPlatformSupportNanite(EShaderPlatform Platform,bool bCheckForProjectSetting)
```

AST · строки 1274–1296

```
1277 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarPlatformNaniteProjectEnabled(TEXT("r.Nanite.ProjectEnabled"));
1278 Объявляет — bool bIsNaniteProjectEnable = CVarPlatformNaniteProjectEnabled.Get(Platform) != 0;
1280 Если (UNLIKELY(!bIsNaniteProjectEnable))
1282   Возвращает false
1286 Объявляет — const bool bValidPlatform = FDataDrivenShaderPlatformInfo::IsValid(Platform);
1289 Объявляет — const bool bSupportGPUScene = FDataDrivenShaderPlatformInfo::GetSupportsGPUScene(Platform);
1292 Объявляет — const bool bSupportNanite = FDataDrivenShaderPlatformInfo::GetSupportsNanite(Platform);
1294 Объявляет — const bool bFullCheck = bValidPlatform && bSupportGPUScene && bSupportNanite;
1295 Возвращает bFullCheck
```

<a id="sym-1521081"></a>

## NaniteAtomicsSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1298 · function

```
bool NaniteAtomicsSupported()
```

AST · строки 1298–1328

```
1301 Объявляет — bool bAtomicsSupported = GRHISupportsAtomicUInt64;
1303 Ветка препроцессора — #if PLATFORM_WINDOWS
1304   Объявляет — const ERHIInterfaceType RHIInterface = RHIGetInterfaceType();
1305   Объявляет — const bool bIsDx11 = RHIInterface == ERHIInterfaceType::D3D11;
1306   Объявляет — const bool bIsDx12 = RHIInterface == ERHIInterfaceType::D3D12;
1308   Объявляет — static const auto NaniteRequireDX12CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.RequireDX12"));
1309   Объявляет — static const uint32 NaniteRequireDX12 = (NaniteRequireDX12CVar != nullptr) ? NaniteRequireDX12CVar->GetInt() : 1;
1311   Если (bAtomicsSupported && NaniteRequireDX12 != 0)
1314     Записывает в bAtomicsSupported значение !bIsDx11
1317     Если (NaniteRequireDX12 == 1 && bIsDx12 && !GRHISupportsDX12AtomicUInt64)
1322       Записывает в bAtomicsSupported значение false
1327 Возвращает bAtomicsSupported
```

<a id="sym-1521082"></a>

## NaniteWorkGraphMaterialsSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1330 · function

```
bool NaniteWorkGraphMaterialsSupported()
```

AST · строки 1330–1335

```
1332 Объявляет — static const auto AllowWorkGraphMaterials = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowWorkGraphMaterials"));
1333 Объявляет — static const bool bAllowWorkGraphMaterials = (AllowWorkGraphMaterials && AllowWorkGraphMaterials->GetValueOnAnyThread() != 0);
1334 Возвращает bAllowWorkGraphMaterials
```

<a id="sym-1521083"></a>

## UseNaniteFastTileClear

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1337 · function

```
bool UseNaniteFastTileClear()
```

AST · строки 1337–1341

```
1339 Объявляет — static const IConsoleVariable* CVarNaniteFastTileClear = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.FastTileClear"));
1340 Возвращает (CVarNaniteFastTileClear && CVarNaniteFastTileClear->GetInt() != 0)
```

<a id="sym-1521084"></a>

## NaniteMeshShadersSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1343 · function

```
bool NaniteMeshShadersSupported(EShaderPlatform Platform)
```

AST · строки 1343–1347

```
1345 Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformCVar(TEXT("r.Nanite.AllowMeshShaders"));
1346 Возвращает PerPlatformCVar.Get(Platform) != 0
```

<a id="sym-1521085"></a>

## NaniteSplineMeshesSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1349 · function

```
bool NaniteSplineMeshesSupported()
```

AST · строки 1349–1354

```
1351 Объявляет — static const auto AllowSplineMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSplineMeshes"));
1352 Объявляет — static const bool bAllowSplineMeshes = (AllowSplineMeshes && AllowSplineMeshes->GetValueOnAnyThread() != 0);
1353 Возвращает bAllowSplineMeshes
```

<a id="sym-1521086"></a>

## NaniteSkinnedMeshesSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1356 · function

```
bool NaniteSkinnedMeshesSupported()
```

AST · строки 1356–1361

```
1358 Объявляет — static const auto AllowSkinnedMeshes = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowSkinnedMeshes"));
1359 Объявляет — static const bool bAllowSkinnedMeshes = (AllowSkinnedMeshes && AllowSkinnedMeshes->GetValueOnAnyThread() != 0);
1360 Возвращает bAllowSkinnedMeshes
```

<a id="sym-1521087"></a>

## NaniteTranslucencySupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1363 · function

```
bool NaniteTranslucencySupported()
```

AST · строки 1363–1368

```
1365 Объявляет — static const auto AllowTranslucency = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowTranslucency"));
1366 Объявляет — static const bool bAllowTranslucency = (AllowTranslucency && AllowTranslucency->GetValueOnAnyThread() != 0);
1367 Возвращает bAllowTranslucency
```

<a id="sym-1521088"></a>

## NaniteAssembliesSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1370 · function

```
bool NaniteAssembliesSupported()
```

AST · строки 1370–1377

```
1372 Объявляет — static const auto NaniteFoliage = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.Foliage"));
1373 Объявляет — static const bool bAllowNaniteFoliage = (NaniteFoliage && NaniteFoliage->GetValueOnAnyThread() != 0);
1374 Объявляет — static const auto AllowAssemblies = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowAssemblies"));
1375 Объявляет — static const bool bAllowAssemblies = (AllowAssemblies && AllowAssemblies->GetValueOnAnyThread() != 0);
1376 Возвращает bAllowNaniteFoliage || bAllowAssemblies
```

<a id="sym-1521089"></a>

## NaniteVoxelsSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1379 · function

```
bool NaniteVoxelsSupported()
```

AST · строки 1379–1386

```
1381 Объявляет — static const auto NaniteFoliage = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.Foliage"));
1382 Объявляет — static const bool bAllowNaniteFoliage = (NaniteFoliage && NaniteFoliage->GetValueOnAnyThread() != 0);
1383 Объявляет — static const auto AllowVoxels = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowVoxels"));
1384 Объявляет — static const bool bAllowVoxels = (AllowVoxels && AllowVoxels->GetValueOnAnyThread() != 0);
1385 Возвращает bAllowNaniteFoliage || bAllowVoxels
```

<a id="sym-1521090"></a>

## NaniteCurvesSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1388 · function

```
bool NaniteCurvesSupported()
```

AST · строки 1388–1393

```
1390 Объявляет — static const auto AllowCurves = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.AllowCurves"));
1391 Объявляет — static const bool bAllowCurves = (AllowCurves && AllowCurves->GetValueOnAnyThread() != 0);
1392 Возвращает bAllowCurves
```

<a id="sym-1521091"></a>

## BindlessConfigSupportsNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1395 · function

```
bool BindlessConfigSupportsNanite(EShaderPlatform Platform)
```

AST · строки 1395–1399

```
1397 Объявляет — const ERHIBindlessConfiguration BindlessConfiguration = FShaderPlatformConfig::GetBindlessConfiguration(Platform);
1398 Возвращает IsBindlessEnabledForAnyGraphics(BindlessConfiguration)
```

<a id="sym-1521092"></a>

## UseNaniteBindlessShading

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1401 · function

```
bool UseNaniteBindlessShading(EShaderPlatform Platform)
```

AST · строки 1401–1404

```
1403 Возвращает BindlessConfigSupportsNanite(Platform) && FShaderPlatformConfig::GetEnableNaniteBindlessShading(Platform)
```

<a id="sym-1521093"></a>

## UseNaniteBindlessRasterization

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1406 · function

```
bool UseNaniteBindlessRasterization(EShaderPlatform Platform)
```

AST · строки 1406–1409

```
1408 Возвращает BindlessConfigSupportsNanite(Platform) && FShaderPlatformConfig::GetEnableNaniteBindlessRasterization(Platform)
```

<a id="sym-1521094"></a>

## UseNaniteTessellation

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1411 · function

```
bool UseNaniteTessellation()
```

AST · строки 1411–1423

```
1413 Объявляет — static const auto TessellationVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.Tessellation"));
1414 Объявляет — static const auto ProgrammableVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.ProgrammableRaster"));
1415 Объявляет — static const auto ComputeRasterVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.ComputeRasterization"));
1417 Объявляет — const bool bTessellation = (TessellationVar && TessellationVar->GetValueOnAnyThread() != 0);
1418 Объявляет — const bool bProgrammable = (ProgrammableVar && ProgrammableVar->GetValueOnAnyThread() != 0);
1419 Объявляет — const bool bComputeRaster = (ComputeRasterVar && ComputeRasterVar->GetValueOnAnyThread() != 0);
1422 Возвращает bTessellation && bProgrammable && bComputeRaster
```

<a id="sym-1521095"></a>

## DoesRuntimeSupportNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1425 · function

```
bool DoesRuntimeSupportNanite(EShaderPlatform ShaderPlatform,bool bCheckForAtomicSupport,bool bCheckForProjectSetting)
```

AST · строки 1425–1434

```
1428 Объявляет — const bool bSupportedPlatform = DoesPlatformSupportNanite(ShaderPlatform, bCheckForProjectSetting);
1431 Объявляет — const bool bForwardShadingEnabled = IsForwardShadingEnabled(ShaderPlatform);
1433 Возвращает bSupportedPlatform && (!bCheckForAtomicSupport || NaniteAtomicsSupported()) && !bForwardShadingEnabled
```

<a id="sym-1521096"></a>

## DoesTargetPlatformSupportNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1436 · function

```
bool DoesTargetPlatformSupportNanite(const ITargetPlatform * TargetPlatform)
```

AST · строки 1436–1453

```
1438 Если (TargetPlatform != nullptr)
1440   Объявляет — TArray<FName> DesiredShaderFormats;
1441   Вызывает TargetPlatform->GetAllTargetedShaderFormats(DesiredShaderFormats)
1442   Цикл — for (int32 FormatIndex = 0; FormatIndex < DesiredShaderFormats.Num(); FormatIndex++)
1444     Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(DesiredShaderFormats[FormatIndex]);
1445     Если (DoesPlatformSupportNanite(ShaderPlatform))
1447       Возвращает true
1452 Возвращает false
```

<a id="sym-1521097"></a>

## DoesMaterialQualitySupportNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1455 · function

```
bool DoesMaterialQualitySupportNanite(EShaderPlatform ShaderPlatform,int32 MaterialQualityLevel)
```

AST · строки 1455–1469

```
1458 Если (MaterialQualityLevel == 1)
1460   Записывает в MaterialQualityLevel значение 2
1462 Иначе
1462   Если (MaterialQualityLevel == 2)
1464     Записывает в MaterialQualityLevel значение 1
1466 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarPlatform(TEXT("r.Nanite.MinMaterialQuality"));
1467 Объявляет — const int32 MinNaniteMaterialQuality = CVarPlatform.Get(ShaderPlatform);
1468 Возвращает MaterialQualityLevel >= MinNaniteMaterialQuality
```

<a id="sym-1521098"></a>

## DoesMaterialQualitySupportNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1471 · function

```
bool DoesMaterialQualitySupportNanite(EShaderPlatform ShaderPlatform)
```

AST · строки 1471–1476

```
1473 Объявляет — static const auto MaterialQualityLevelCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MaterialQualityLevel"));
1474 Объявляет — const int32 MaterialQualityLevel = MaterialQualityLevelCVar ? MaterialQualityLevelCVar->GetInt() : 4/**EMaterialQualityLevel::Num*/;
1475 Возвращает DoesMaterialQualitySupportNanite(ShaderPlatform, MaterialQualityLevel)
```

<a id="sym-1521099"></a>

## UseNanite

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1478 · function

```
bool UseNanite(EShaderPlatform ShaderPlatform,bool bCheckForAtomicSupport,bool bCheckForProjectSetting)
```

AST · строки 1478–1483

```
1480 Объявляет — static const auto EnableNaniteCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite"));
1481 Объявляет — const bool bNaniteEnabled = (EnableNaniteCVar != nullptr) ? (EnableNaniteCVar->GetInt() != 0) : true;
1482 Возвращает bNaniteEnabled && DoesMaterialQualitySupportNanite(ShaderPlatform) && DoesRuntimeSupportNanite(ShaderPlatform, bCheckForAtomicSupport, bCheckForProjectSetting)
```

<a id="sym-1521100"></a>

## AreNaniteFallbackMeshesEnabledForPlatform

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1485 · function

```
bool AreNaniteFallbackMeshesEnabledForPlatform(const FStaticShaderPlatform Platform)
```

AST · строки 1485–1488

```
1487 Возвращает (GNaniteFallbackMeshesPlatformMask[(int)Platform])
```

<a id="sym-1521101"></a>

## DoesPlatformSupportClassicShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1490 · function

```
bool DoesPlatformSupportClassicShadowMaps(EShaderPlatform Platform)
```

AST · строки 1490–1496

```
1493 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarPlatformClassicShadowMapsProjectEnabled(TEXT("r.Shadow.Classic.ProjectEnabled"));
1494 Объявляет — bool bIsProjectEnable = CVarPlatformClassicShadowMapsProjectEnabled.Get(Platform) != 0;
1495 Возвращает bIsProjectEnable
```

<a id="sym-1521102"></a>

## DoesPlatformSupportVirtualShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1498 · function

```
bool DoesPlatformSupportVirtualShadowMaps(EShaderPlatform Platform)
```

AST · строки 1498–1505

```
1501 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarPlatformVSMProjectEnabled(TEXT("r.Shadow.Virtual.ProjectEnabled"));
1502 Объявляет — bool bIsProjectEnable = CVarPlatformVSMProjectEnabled.Get(Platform) != 0;
1504 Возвращает bIsProjectEnable && DoesPlatformSupportNanite(Platform)
```

<a id="sym-1521103"></a>

## DoesPlatformSupportNonNaniteVirtualShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1507 · function

```
bool DoesPlatformSupportNonNaniteVirtualShadowMaps(EShaderPlatform ShaderPlatform)
```

AST · строки 1507–1513

```
1509 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarPlatformNonNaniteVSMProjectEnabled(TEXT("r.Shadow.Virtual.NonNanite.ProjectEnabled"));
1510 Объявляет — bool bIsProjectEnable = CVarPlatformNonNaniteVSMProjectEnabled.Get(ShaderPlatform) != 0;
1512 Возвращает bIsProjectEnable && DoesPlatformSupportVirtualShadowMaps(ShaderPlatform)
```

<a id="sym-1521104"></a>

## UseNonNaniteVirtualShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1515 · function

```
bool UseNonNaniteVirtualShadowMaps(EShaderPlatform ShaderPlatform,const FStaticFeatureLevel FeatureLevel)
```

AST · строки 1515–1518

```
1517 Возвращает DoesPlatformSupportNonNaniteVirtualShadowMaps(ShaderPlatform) && UseVirtualShadowMaps(ShaderPlatform, FeatureLevel)
```

<a id="sym-1521105"></a>

## UseVirtualShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1520 · function

```
bool UseVirtualShadowMaps(EShaderPlatform ShaderPlatform)
```

AST · строки 1520–1527

```
1522 Объявляет — static const auto EnableVirtualSMCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.Virtual.Enable"));
1523 Объявляет — const bool bVirtualShadowMapsEnabled = EnableVirtualSMCVar ? (EnableVirtualSMCVar->GetInt() != 0) : false;
1524 Возвращает bVirtualShadowMapsEnabled && DoesPlatformSupportVirtualShadowMaps(ShaderPlatform) && DoesRuntimeSupportNanite(ShaderPlatform, true /* check for atomics */, true /* check project setting */)
```

<a id="sym-1521106"></a>

## UseVirtualShadowMaps

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1529 · function

```
bool UseVirtualShadowMaps(EShaderPlatform ShaderPlatform,const FStaticFeatureLevel FeatureLevel)
```

Возвращает результат UseVirtualShadowMaps с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1532

```
1531 Возвращает UseVirtualShadowMaps(ShaderPlatform)
```

<a id="sym-1521107"></a>

## IsWaterVirtualShadowMapFilteringEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1534 · function

```
bool IsWaterVirtualShadowMapFilteringEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1534–1542

```
1536 Объявляет — static const auto CVarWaterSingleLayerShaderSupportVSMFiltering = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.ShadersSupportVSMFiltering"));
1537 Объявляет — const bool bWaterVSMFilteringSupported = CVarWaterSingleLayerShaderSupportVSMFiltering && (CVarWaterSingleLayerShaderSupportVSMFiltering->GetInt() > 0);
1539 Объявляет — const bool bVirtualShadowMapsSupported = DoesPlatformSupportVirtualShadowMaps(Platform);
1541 Возвращает !IsForwardShadingEnabled(Platform) && bWaterVSMFilteringSupported && bVirtualShadowMapsSupported
```

<a id="sym-1521108"></a>

## DoesRuntimeSupportHeterogeneousVolumes

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1544 · function

```
bool DoesRuntimeSupportHeterogeneousVolumes(EShaderPlatform Platform)
```

AST · строки 1544–1549

```
1546 Объявляет — static const auto CVarHeterogeneousVolumes = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HeterogeneousVolumes"));
1547 Объявляет — bool bHeterogeneousVolumesEnabled = CVarHeterogeneousVolumes && CVarHeterogeneousVolumes->GetInt() > 0;
1548 Возвращает DoesPlatformSupportHeterogeneousVolumes(Platform) && bHeterogeneousVolumesEnabled
```

<a id="sym-1521109"></a>

## DoesPlatformSupportHeterogeneousVolumes

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1551 · function

```
bool DoesPlatformSupportHeterogeneousVolumes(EShaderPlatform Platform)
```

AST · строки 1551–1557

```
1553 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5) // TODO: // && FDataDrivenShaderPlatformInfo::GetSupportsHeterogeneousVolumes(Platform) && !IsForwardShadingEnabled(Platform)
```

<a id="sym-1521110"></a>

## DoesPlatformSupportSparseVolumeTextures

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1559 · function

```
bool DoesPlatformSupportSparseVolumeTextures(EShaderPlatform Platform)
```

Возвращает результат IsFeatureLevelSupported с аргументами Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1559–1563

```
1562 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1521111"></a>

## UseSparseVolumeTextures

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1565 · function

```
bool UseSparseVolumeTextures(EShaderPlatform Platform)
```

AST · строки 1565–1571

```
1567 Объявляет — static const auto CVarSparseVolumeTexture = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SparseVolumeTexture"));
1568 Объявляет — const bool bIsSVTEnabled = CVarSparseVolumeTexture && CVarSparseVolumeTexture->GetInt() != 0;
1569 Объявляет — const bool bIsSVTSupportedOnPlatform = DoesPlatformSupportSparseVolumeTextures(Platform);
1570 Возвращает bIsSVTEnabled && bIsSVTSupportedOnPlatform
```

<a id="sym-1521112"></a>

## IsSingleLayerWaterDepthPrepassEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1573 · function

```
bool IsSingleLayerWaterDepthPrepassEnabled(const FStaticShaderPlatform Platform,const FStaticFeatureLevel FeatureLevel)
```

AST · строки 1573–1584

```
1575 Объявляет — static const auto CVarWaterSingleLayerDepthPrepass = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.DepthPrepass"));
1576 Объявляет — const bool bPrepassEnabled = CVarWaterSingleLayerDepthPrepass && CVarWaterSingleLayerDepthPrepass->GetInt() > 0;
1580 Объявляет — const bool bVSMSupported = DoesPlatformSupportVirtualShadowMaps(Platform);
1582 Возвращает bPrepassEnabled && bVSMSupported
```

<a id="sym-1521113"></a>

## IsUsingSingleLayerWaterFallback

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1586 · function

```
bool IsUsingSingleLayerWaterFallback(FStaticShaderPlatform Platform)
```

AST · строки 1586–1605

```
1588 Объявляет — static const auto CVarWaterSingleLayerMobileFallback = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.MobileFallback"));
1590 Если (!IsMobilePlatform(Platform))
1592   Возвращает false
1597 Если (IsMobileDeferredShadingEnabled(Platform) && !FReadOnlyCVARCache::MobileAllowFramebufferFetch(Platform) && !IsOpenGLPlatform(Platform))
1601   Возвращает (!CVarWaterSingleLayerMobileFallback || CVarWaterSingleLayerMobileFallback->GetInt() != 0)
1604 Возвращает true
```

<a id="sym-1521114"></a>

## IsUsingDBuffers

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1608 · function

```
bool IsUsingDBuffers(const FStaticShaderPlatform Platform)
```

AST · строки 1608–1614

```
1613 Возвращает GDBufferPlatformMask[(int)Platform] || (Substrate::IsSubstrateEnabled() && !Substrate::IsSubstrateBlendableGBufferEnabled(Platform))
```

<a id="sym-1521115"></a>

## AreInlineSkinningShadersEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1616 · function

```
bool AreInlineSkinningShadersEnabled(EShaderPlatform Platform)
```

AST · строки 1616–1629

```
1621 Если (IsMobilePlatform(Platform))
1623   Возвращает true
1626 Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformAllowCVar(TEXT("r.SkinCache.Allow"));
1627 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCompileCVar(TEXT("r.SkinCache.CompileShaders"));
1628 Возвращает PerPlatformAllowCVar.Get(Platform) == 0 || PerPlatformCompileCVar.Get(Platform) != 2
```

<a id="sym-1521116"></a>

## AreSkinCacheShadersEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1631 · function

```
bool AreSkinCacheShadersEnabled(EShaderPlatform Platform)
```

AST · строки 1631–1635

```
1633 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.SkinCache.CompileShaders"));
1634 Возвращает (PerPlatformCVar.Get(Platform) != 0)
```

<a id="sym-1521117"></a>

## IsGPUSkinCacheAllowed

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1637 · function

```
bool IsGPUSkinCacheAllowed(EShaderPlatform Platform)
```

AST · строки 1637–1642

```
1639 Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformCVar(TEXT("r.SkinCache.Allow"));
1640 Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformMobileCVar(TEXT("r.Mobile.SkinCache.Allow"));
1641 Возвращает IsMobilePlatform(Platform) ? PerPlatformMobileCVar.Get(Platform) : PerPlatformCVar.Get(Platform)
```

<a id="sym-1521118"></a>

## IsGPUSkinCacheAvailable

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1644 · function

```
bool IsGPUSkinCacheAvailable(EShaderPlatform Platform)
```

AST · строки 1644–1647

```
1646 Возвращает AreSkinCacheShadersEnabled(Platform) != 0 && IsGPUSkinCacheAllowed(Platform)
```

<a id="sym-1521119"></a>

## AreMeshDeformersAvailable

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1649 · function

```
bool AreMeshDeformersAvailable(EShaderPlatform Platform)
```

AST · строки 1649–1655

```
1653 Объявляет — static IMeshDeformerProvider* MeshDeformerProvider = IMeshDeformerProvider::Get();
1654 Возвращает MeshDeformerProvider && MeshDeformerProvider->IsSupported(Platform)
```

<a id="sym-1521120"></a>

## IsGPUSkinPassThroughSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1657 · function

```
bool IsGPUSkinPassThroughSupported(EShaderPlatform Platform)
```

AST · строки 1657–1661

```
1660 Возвращает IsGPUSkinCacheAvailable(Platform) || AreMeshDeformersAvailable(Platform)
```

<a id="sym-1521121"></a>

## AreBufferSRVsAlwaysCreatedByDefault

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1663 · function

```
bool AreBufferSRVsAlwaysCreatedByDefault(EShaderPlatform ShaderPlatform)
```

AST · строки 1663–1670

```
1669 Возвращает RHISupportsManualVertexFetch(ShaderPlatform) || IsGPUSkinCacheAvailable(ShaderPlatform)
```

<a id="sym-1521122"></a>

## DoesRuntimeSupportOnePassPointLightShadows

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1672 · function

```
bool DoesRuntimeSupportOnePassPointLightShadows(EShaderPlatform Platform)
```

AST · строки 1672–1678

```
1674 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Shadow.DetectVertexShaderLayerAtRuntime"));
1676 Возвращает (RHISupportsVertexShaderLayer(Platform) || (CVar->GetValueOnAnyThread() != 0 && GRHISupportsArrayIndexFromAnyShader != 0))
```

<a id="sym-1521123"></a>

## IsForwardShadingEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1680 · function

```
bool IsForwardShadingEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1680–1685

```
1682 Возвращает (GForwardShadingPlatformMask[(int)Platform]) // Culling uses compute shader && GetMaxSupportedFeatureLevel(Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1521124"></a>

## IsUsingGBuffers

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1687 · function

```
bool IsUsingGBuffers(const FStaticShaderPlatform Platform)
```

AST · строки 1687–1697

```
1689 Если (IsMobilePlatform(Platform))
1691   Возвращает IsMobileDeferredShadingEnabled(Platform)
1693 Иначе
1695   Возвращает !IsForwardShadingEnabled(Platform)
```

<a id="sym-1521125"></a>

## IsUsingBasePassVelocity

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1699 · function

```
bool IsUsingBasePassVelocity(const FStaticShaderPlatform Platform)
```

AST · строки 1699–1712

```
1701 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.VelocityOutputPass"));
1704 Если (IsMobilePlatform(Platform) || IsForwardShadingEnabled(Platform))
1706   Возвращает false
1708 Иначе
1710   Возвращает (PerPlatformCVar.Get(Platform) == 1)
```

<a id="sym-1521126"></a>

## IsUsingSelectiveBasePassOutputs

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1714 · function

```
bool IsUsingSelectiveBasePassOutputs(const FStaticShaderPlatform Platform)
```

AST · строки 1714–1717

```
1716 Возвращает (GSelectiveBasePassOutputsPlatformMask[(int)Platform])
```

<a id="sym-1521127"></a>

## IsUsingDistanceFields

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1719 · function

```
bool IsUsingDistanceFields(const FStaticShaderPlatform Platform)
```

AST · строки 1719–1722

```
1721 Возвращает (GDistanceFieldsPlatformMask[(int)Platform])
```

<a id="sym-1521128"></a>

## IsWaterDistanceFieldShadowEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1724 · function

```
bool IsWaterDistanceFieldShadowEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1724–1730

```
1727 Объявляет — static const auto CVarWaterSingleLayerShaderSupportDistanceFieldShadow = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.ShadersSupportDistanceFieldShadow"));
1728 Объявляет — const bool bWaterSingleLayerShaderSupportDistanceFieldShadow = CVarWaterSingleLayerShaderSupportDistanceFieldShadow && (CVarWaterSingleLayerShaderSupportDistanceFieldShadow->GetInt() > 0);
1729 Возвращает !IsForwardShadingEnabled(Platform) && IsUsingDistanceFields(Platform) && bWaterSingleLayerShaderSupportDistanceFieldShadow
```

<a id="sym-1521129"></a>

## IsWaterSeparateMainDirLightEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1732 · function

```
bool IsWaterSeparateMainDirLightEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1732–1735

```
1734 Возвращает IsWaterDistanceFieldShadowEnabled(Platform) || IsWaterVirtualShadowMapFilteringEnabled(Platform)
```

<a id="sym-1521130"></a>

## IsMobileDistanceFieldAOEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1737 · function

```
bool IsMobileDistanceFieldAOEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1737–1741

```
1739 Объявляет — static FShaderPlatformCachedIniValue<int32> MobileDistanceFieldAO(TEXT("r.Mobile.DistanceFieldAO"));
1740 Возвращает MobileDistanceFieldAO.Get(Platform) > 0
```

<a id="sym-1521131"></a>

## IsStencilForLODDitherEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1743 · function

```
bool IsStencilForLODDitherEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 1743–1751

```
1745 Если (IsMobilePlatform(Platform) && !FReadOnlyCVARCache::MobileAllowDitheredLODTransition(Platform))
1747   Возвращает false
1749 Объявляет — static FShaderPlatformCachedIniValue<bool> StencilForLODDitherIniValue(TEXT("r.StencilForLODDither"));
1750 Возвращает StencilForLODDitherIniValue.Get(Platform)
```

<a id="sym-1521132"></a>

## GetMaterialShadingPathNodeOverride

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1753 · function

```
int32 GetMaterialShadingPathNodeOverride(const FStaticShaderPlatform Platform)
```

AST · строки 1753–1757

```
1755 Объявляет — static FShaderPlatformCachedIniValue<int32> MaterialShadingPathNodeOverride(TEXT("r.Material.ShadingPathNodeOverride"));
1756 Возвращает MaterialShadingPathNodeOverride.Get(Platform)
```

<a id="sym-1521133"></a>

## GetMaterialSimulateMobileForLowQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1759 · function

```
bool GetMaterialSimulateMobileForLowQuality(const FStaticShaderPlatform Platform)
```

AST · строки 1759–1763

```
1761 Объявляет — static FShaderPlatformCachedIniValue<bool> MaterialSimulateMobileForLowQuality(TEXT("r.Material.SimulateMobileForLowQuality"));
1762 Возвращает MaterialSimulateMobileForLowQuality.Get(Platform)
```

<a id="sym-1521134"></a>

## UseGPUScene

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1766 · function

```
bool UseGPUScene(const FStaticShaderPlatform Platform,const FStaticFeatureLevel FeatureLevel)
```

AST · строки 1766–1773

```
1768 Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
1770   Возвращает MobileSupportsGPUScene()
1772 Возвращает UseGPUScene(Platform)
```

<a id="sym-1521135"></a>

## UseGPUScene

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1775 · function

```
bool UseGPUScene(const FStaticShaderPlatform Platform)
```

AST · строки 1775–1783

```
1777 Если (IsMobilePlatform(Platform))
1779   Возвращает MobileSupportsGPUScene()
1782 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsGPUScene(Platform)
```

<a id="sym-1521136"></a>

## ForceSimpleSkyDiffuse

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1785 · function

```
bool ForceSimpleSkyDiffuse(const FStaticShaderPlatform Platform)
```

AST · строки 1785–1788

```
1787 Возвращает (GSimpleSkyDiffusePlatformMask[(int)Platform])
```

<a id="sym-1521137"></a>

## VelocityEncodeDepth

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1790 · function

```
bool VelocityEncodeDepth(const FStaticShaderPlatform Platform)
```

AST · строки 1790–1793

```
1792 Возвращает !IsMobilePlatform(Platform) && (GVelocityEncodeDepthPlatformMask[(int)Platform])
```

<a id="sym-1521138"></a>

## VelocityEncodeHasPixelAnimation

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1795 · function

```
bool VelocityEncodeHasPixelAnimation(const FStaticShaderPlatform Platform)
```

AST · строки 1795–1802

```
1801 Возвращает !IsMobilePlatform(Platform)
```

<a id="sym-1521139"></a>

## VelocitySupportsTemporalResponsiveness

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1804 · function

```
bool VelocitySupportsTemporalResponsiveness(const FStaticShaderPlatform Platform)
```

AST · строки 1804–1808

```
1806 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.Velocity.TemporalResponsiveness.Supported"));
1807 Возвращает (PerPlatformCVar.Get(Platform) != 0)
```

<a id="sym-1521140"></a>

## VelocitySupportsPixelShaderMotionVectorWorldOffset

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1810 · function

```
bool VelocitySupportsPixelShaderMotionVectorWorldOffset(const FStaticShaderPlatform Platform)
```

AST · строки 1810–1814

```
1812 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.Velocity.PixelShaderMotionVectorWorldOffset.Supported"));
1813 Возвращает (PerPlatformCVar.Get(Platform) != 0)
```

<a id="sym-1521141"></a>

## PlatformSupportsOpenXRMotionVectors

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1816 · function

```
bool PlatformSupportsOpenXRMotionVectors(const FStaticShaderPlatform Platform)
```

AST · строки 1816–1825

```
1818 Если (IsVulkanMobilePlatform(Platform) && !IsMobileDeferredShadingEnabled(Platform))
1820   Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformCVar(TEXT("r.Velocity.DirectlyRenderOpenXRMotionVectors"));
1821   Возвращает PerPlatformCVar.Get(Platform)
1824 Возвращает false
```

<a id="sym-1521142"></a>

## VelocityIncludeStationaryPrimitives

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1827 · function

```
bool VelocityIncludeStationaryPrimitives(const FStaticShaderPlatform Platform)
```

Возвращает результат PlatformSupportsOpenXRMotionVectors с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1827–1831

```
1830 Возвращает PlatformSupportsOpenXRMotionVectors(Platform)
```

<a id="sym-1521143"></a>

## AllowTranslucencyPerObjectShadows

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1833 · function

```
bool AllowTranslucencyPerObjectShadows(const FStaticShaderPlatform Platform)
```

AST · строки 1833–1836

```
1835 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5) && GAllowTranslucencyShadowsInProject != 0
```

<a id="sym-1521144"></a>

## Allow128BitBasePassPSCompilation

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1838 · function

```
bool Allow128BitBasePassPSCompilation(const FStaticShaderPlatform Platform)
```

AST · строки 1838–1842

```
1840 Объявляет — static FShaderPlatformCachedIniValue<bool> PerPlatformCVar(TEXT("r.128BitBPPSCompilation.Allow"));
1841 Возвращает PerPlatformCVar.Get(Platform)
```

<a id="sym-1521145"></a>

## ShouldGenerateRayTracingProxiesByDefault

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1844 · function

```
bool ShouldGenerateRayTracingProxiesByDefault()
```

AST · строки 1844–1847

```
1846 Возвращает GRayTracingProxiesProjectEnabled
```

<a id="sym-1521146"></a>

## PlatformRequires128bitRT

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1849 · function

```
bool PlatformRequires128bitRT(EPixelFormat PixelFormat)
```

AST · строки 1849–1860

```
1851 Выбор ветви — switch (PixelFormat)
1853   Ветка PF_R32_FLOAT
1854   Ветка PF_G32R32F
1855   Ветка PF_A32B32G32R32F
1856     Возвращает FDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(GMaxRHIShaderPlatform)
1857   Ветка default
1858     Возвращает false
```

<a id="sym-1521147"></a>

## IsRayTracingEnabledForProject

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1862 · function

```
bool IsRayTracingEnabledForProject(EShaderPlatform ShaderPlatform)
```

AST · строки 1862–1872

```
1864 Если (RHISupportsRayTracing(ShaderPlatform))
1866   Возвращает (GRayTracingPlatformMask[(int)ShaderPlatform])
1868 Иначе
1870   Возвращает false
```

<a id="sym-1521148"></a>

## AreRayTracingShadersEnabledForProject

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1874 · function

```
bool AreRayTracingShadersEnabledForProject(EShaderPlatform ShaderPlatform)
```

AST · строки 1874–1884

```
1876 Если (RHISupportsRayTracing(ShaderPlatform) && RHISupportsRayTracingShaders(ShaderPlatform))
1878   Возвращает GRayTracingShadersPlatformMask[(int)ShaderPlatform]
1880 Иначе
1882   Возвращает false
```

<a id="sym-1521149"></a>

## ShouldCompileRayTracingShadersForProject

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1886 · function

```
bool ShouldCompileRayTracingShadersForProject(EShaderPlatform ShaderPlatform)
```

AST · строки 1886–1896

```
1888 Если (RHISupportsRayTracingShaders(ShaderPlatform))
1890   Возвращает IsRayTracingEnabledForProject(ShaderPlatform) && AreRayTracingShadersEnabledForProject(ShaderPlatform) && IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM6)
1892 Иначе
1894   Возвращает false
```

<a id="sym-1521150"></a>

## ShouldCompileRayTracingCallableShadersForProject

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1898 · function

```
bool ShouldCompileRayTracingCallableShadersForProject(EShaderPlatform ShaderPlatform)
```

AST · строки 1898–1901

```
1900 Возвращает RHISupportsRayTracingCallableShaders(ShaderPlatform) && ShouldCompileRayTracingShadersForProject(ShaderPlatform)
```

<a id="sym-1521151"></a>

## IsRayTracingEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1903 · function

```
bool IsRayTracingEnabled()
```

AST · строки 1903–1913

```
1905 Объявляет — bool bRayTracingEnabled = true;
1906 Объявляет — static const auto RayTracingEnableCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Raytracing.Enable"));
1907 Если (GRayTracingMode == ERayTracingMode::Dynamic && RayTracingEnableCVar)
1909   Записывает в bRayTracingEnabled значение RayTracingEnableCVar->GetValueOnAnyThread() != 0
1912 Возвращает IsRayTracingAllowed() && bRayTracingEnabled
```

<a id="sym-1521152"></a>

## IsRayTracingAllowed

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1915 · function

```
bool IsRayTracingAllowed()
```

AST · строки 1915–1930

```
1917 Вызывает checkf(GIsRHIInitialized, TEXT("IsRayTracingAllowed() may only be called once RHI is initialized."))
1919 Ветка препроцессора — #if DO_CHECK && WITH_EDITOR
1922   Если (IsRunningCookCommandlet())
1924     Возвращает false
1929 Возвращает (int32)GRayTracingMode >= (int32)ERayTracingMode::Enabled
```

<a id="sym-1521153"></a>

## IsRayTracingEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1932 · function

```
bool IsRayTracingEnabled(EShaderPlatform ShaderPlatform)
```

AST · строки 1932–1935

```
1934 Возвращает IsRayTracingEnabled() && RHISupportsRayTracing(ShaderPlatform) && (IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM6) || IsVulkanMobileSM5Platform(ShaderPlatform))
```

<a id="sym-1521154"></a>

## GetRayTracingMode

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1937 · function

```
ERayTracingMode GetRayTracingMode()
```

AST · строки 1937–1940

```
1939 Возвращает IsRayTracingAllowed() ? GRayTracingMode : ERayTracingMode::Disabled
```

<a id="sym-1521155"></a>

## IsRayTracingUsingReferenceBasedResidency

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1942 · function

```
bool IsRayTracingUsingReferenceBasedResidency()
```

AST · строки 1942–1947

```
1944 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.RayTracing.UseReferenceBasedResidency"));
1946 Возвращает CVar && CVar->GetValueOnAnyThread()
```

<a id="sym-1521156"></a>

## IsRayTracingEnableOnDemandSupported

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1949 · function

```
bool IsRayTracingEnableOnDemandSupported()
```

Результат определяет оператор != для левого операнда GRayTracingEnableOnDemand и правого операнда 0.

AST · строки 1949–1952

```
1951 Возвращает GRayTracingEnableOnDemand != 0
```

<a id="sym-1521157"></a>

## UseSplineMeshSceneResources

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1954 · function

```
bool UseSplineMeshSceneResources(const FStaticShaderPlatform Platform)
```

AST · строки 1954–1965

```
1958 Если (UseGPUScene(Platform) && !IsMobilePlatform(Platform))
1960   Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.SplineMesh.SceneTextures"));
1961   Возвращает CVar.Get(Platform) > 0
1964 Возвращает false
```

<a id="sym-1521158"></a>

## RenderRectLightsAsSpotLights

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 1967 · function

```
bool RenderRectLightsAsSpotLights(const FStaticFeatureLevel FeatureLevel)
```

AST · строки 1967–1975

```
1969 Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
1971   Объявляет — static const auto CVarRenderRectLightAsSpotLight = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.Forward.RenderRectLightsAsSpotLights"));
1972   Возвращает (CVarRenderRectLightAsSpotLight && CVarRenderRectLightAsSpotLight->GetValueOnAnyThread() != 0)
1974 Возвращает false
```

<a id="sym-1521159"></a>

## GetLightFunctionAtlasFormat

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2025 · function

```
int32 GetLightFunctionAtlasFormat()
```

Возвращает результат CVarLightFunctionAtlasFormat.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2025–2028

```
2027 Возвращает CVarLightFunctionAtlasFormat.GetValueOnAnyThread()
```

<a id="sym-1521160"></a>

## GetSingleLayerWaterUsesLightFunctionAtlas

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2030 · function

```
bool GetSingleLayerWaterUsesLightFunctionAtlas()
```

AST · строки 2030–2033

```
2032 Возвращает CVarSingleLayerWaterUsesLightFunctionAtlas.GetValueOnAnyThread() > 0
```

<a id="sym-1521161"></a>

## GetTranslucentUsesLightFunctionAtlas

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2035 · function

```
bool GetTranslucentUsesLightFunctionAtlas()
```

AST · строки 2035–2038

```
2037 Возвращает CVarTranslucentUsesLightFunctionAtlas.GetValueOnAnyThread() > 0
```

<a id="sym-1521162"></a>

## GetTranslucentUsesLightRectLights

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2040 · function

```
bool GetTranslucentUsesLightRectLights()
```

AST · строки 2040–2043

```
2042 Возвращает CVarRectLighTranslucent.GetValueOnAnyThread() > 0
```

<a id="sym-1521163"></a>

## GetTranslucentUsesShadowedLocalLights

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2045 · function

```
bool GetTranslucentUsesShadowedLocalLights()
```

AST · строки 2045–2048

```
2047 Возвращает CVarShadowedLocalLightsTranslucent.GetValueOnAnyThread() > 0
```

<a id="sym-1521164"></a>

## GetTranslucentUsesLightIESProfiles

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2050 · function

```
bool GetTranslucentUsesLightIESProfiles()
```

AST · строки 2050–2053

```
2052 Возвращает CVarIESProfileTranslucent.GetValueOnAnyThread() > 0
```

<a id="sym-1521165"></a>

## GetHairStrandsUsesTriangleStrips

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2055 · function

```
bool GetHairStrandsUsesTriangleStrips()
```

AST · строки 2055–2058

```
2057 Возвращает CVarHairStrandsUsesTriangleStrips.GetValueOnAnyThread() > 0
```

<a id="sym-1521166"></a>

## GetHairStrandsLODMode

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2060 · function

```
uint32 GetHairStrandsLODMode()
```

AST · строки 2060–2063

```
2062 Возвращает FMath::Clamp(CVarHairStrandsLODMode.GetValueOnAnyThread(), 0, 1)
```

<a id="sym-1521167"></a>

## Substrate::IsSubstrateEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2221 · function

```
bool Substrate::IsSubstrateEnabled()
```

AST · строки 2221–2224

```
2223 Возвращает CVarSubstrate.GetValueOnAnyThread() > 0
```

<a id="sym-1521168"></a>

## Substrate::IsSubstrateBlendableGBufferEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2226 · function

```
bool Substrate::IsSubstrateBlendableGBufferEnabled(EShaderPlatform InPlatform)
```

AST · строки 2226–2233

```
2228 Объявляет — const bool bPlatformSupportsAdaptiveGBuffer = FDataDrivenShaderPlatformInfo::GetSupportsAdaptiveGBuffer(InPlatform);
2229 Объявляет — const bool bProjectRequestsAdaptiveGBuffer = CVarSubstrateProjectGBufferFormat.GetValueOnAnyThread() > 0;
2232 Возвращает (IsMobilePlatform(InPlatform) && IsMobileDeferredShadingEnabled(InPlatform)) || !(bPlatformSupportsAdaptiveGBuffer && bProjectRequestsAdaptiveGBuffer)
```

<a id="sym-1521169"></a>

## Substrate::IsStochasticLightingEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2235 · function

```
bool Substrate::IsStochasticLightingEnabled(EShaderPlatform InPlatform)
```

AST · строки 2235–2238

```
2237 Возвращает IsSubstrateEnabled() && CVarSubstrateStochasticLighting.GetValueOnAnyThread() > 0 && !IsSubstrateBlendableGBufferEnabled(InPlatform)
```

<a id="sym-1521170"></a>

## Substrate::GetBytePerPixel

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2240 · function

```
uint32 Substrate::GetBytePerPixel(EShaderPlatform InPlatform)
```

AST · строки 2240–2262

```
2243 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarByteBudget(TEXT("r.Substrate.BytesPerPixel"));
2244 Объявляет — uint32 CvarBytePerPixel = CVarByteBudget.Get(InPlatform);
2246 Объявляет — auto RoundUpValueToUInt = [](uint32 Value) { const uint32 Divisor = sizeof(uint32); return FMath::DivideAndRoundUp<uint32>(Value, Divisor) * Divisor; };
2252 Объявляет — const bool bBlendableGBufferFormat = IsSubstrateBlendableGBufferEnabled(InPlatform);
2255 Объявляет — const uint32 MinSubstrateBytePerPixel = 20u;
2256 Объявляет — const uint32 MaxSubstrateBytePerPixel = bBlendableGBufferFormat ? 20u : 256u;
2258 Вызывает check(MinSubstrateBytePerPixel == RoundUpValueToUInt(MinSubstrateBytePerPixel))
2259 Вызывает check(MaxSubstrateBytePerPixel == RoundUpValueToUInt(MaxSubstrateBytePerPixel))
2260 Записывает в CvarBytePerPixel значение RoundUpValueToUInt(CvarBytePerPixel)
2261 Возвращает FMath::Clamp(CvarBytePerPixel, MinSubstrateBytePerPixel, MaxSubstrateBytePerPixel)
```

<a id="sym-1521171"></a>

## Substrate::GetBytePerPixel::__anon0fd3cc7c0202

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2247 · function

```
Substrate::GetBytePerPixel::__anon0fd3cc7c0202(uint32 Value)
```

Лямбда AST · строки 2247–2250

```
2246 Захват лямбды — []
2248 Объявляет — const uint32 Divisor = sizeof(uint32);
2249 Возвращает FMath::DivideAndRoundUp<uint32>(Value, Divisor) * Divisor
```

<a id="sym-1521172"></a>

## Substrate::GetClosurePerPixel

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2264 · function

```
uint32 Substrate::GetClosurePerPixel(EShaderPlatform InPlatform)
```

Возвращает результат GetClosurePerPixel с аргументами InPlatform, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2264–2267

```
2266 Возвращает GetClosurePerPixel(InPlatform, 0)
```

<a id="sym-1521173"></a>

## Substrate::GetPerMaterialLevelQualityClosureCount

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2278 · function

```
const FSubstratePerMaterialLevelQualityClosureCount & Substrate::GetPerMaterialLevelQualityClosureCount(EShaderPlatform InPlatform)
```

Границы Ctags с фрагментами · строки 2278–2326

```
2281 Объявляет — static TMap<EShaderPlatform, FSubstratePerMaterialLevelQualityClosureCount> CachedPlatformResults;
2283 Объявляет — static FCriticalSection CS;
2284 Объявляет — FScopeLock Lock(&CS);
2286 Объявляет — FSubstratePerMaterialLevelQualityClosureCount* FoundResult = CachedPlatformResults.Find(InPlatform);
2287 Если (!FoundResult)
2289   Объявляет — FSubstratePerMaterialLevelQualityClosureCount& Result = CachedPlatformResults.Add(InPlatform);
2291   Объявляет — static FShaderPlatformCachedIniValue<FString> CVarMaterialQualityLevelsClosuresPerPixel(TEXT("r.Substrate.MaterialQualityLevelsClosuresPerPixel"));
2292   Объявляет — FString CVARString = CVarMaterialQualityLevelsClosuresPerPixel.Get(InPlatform);
2293   Если (!CVARString.IsEmpty())
2296     Фрагмент с неоднозначным синтаксисом — int32 ValidRead =
2297     Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MICROSOFT
2298       Вызывает sscanf_s( #else sscanf( #endif TCHAR_TO_ANSI(*CVARString), "L%u-M%u-H%u-E%u", &Result.LowMaterialQualityMaxClosureCount, &Result.MediumMaterialQualityMaxClosureCount, &Result.HighMaterialQualityMaxClosureCount, &Result.EpicMaterialQualityMaxClosureCount)
2307       Записывает в Result.bIsValid значение true
2309       Если (ValidRead != 4)
2311         Записывает в Result.bIsValid значение false
2312         Записывает в Result.LowMaterialQualityMaxClosureCount значение 1
2313         Записывает в Result.MediumMaterialQualityMaxClosureCount значение 1
2314         Записывает в Result.HighMaterialQualityMaxClosureCount значение 1
2315         Записывает в Result.EpicMaterialQualityMaxClosureCount значение 1
2318       Записывает в Result.LowMaterialQualityMaxClosureCount значение FMath::Max(1u, Result.LowMaterialQualityMaxClosureCount)
2319       Записывает в Result.MediumMaterialQualityMaxClosureCount значение FMath::Max(1u, Result.MediumMaterialQualityMaxClosureCount)
2320       Записывает в Result.HighMaterialQualityMaxClosureCount значение FMath::Max(1u, Result.HighMaterialQualityMaxClosureCount)
2321       Записывает в Result.EpicMaterialQualityMaxClosureCount значение FMath::Max(1u, Result.EpicMaterialQualityMaxClosureCount)
2323   Возвращает Result
2325 Возвращает *FoundResult
```

<a id="sym-1521174"></a>

## Substrate::GetClosurePerPixel

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2328 · function

```
uint32 Substrate::GetClosurePerPixel(EShaderPlatform InPlatform,uint8 InMaterialQualityLevel)
```

AST · строки 2328–2373

```
2330 Если (Substrate::IsSubstrateBlendableGBufferEnabled(InPlatform))
2332   Возвращает 1u
2335 Объявляет — uint32 OutClosurePerPixel = FShaderPlatformConfig::GetSubstrateMaxClosuresPerPixel(InPlatform);
2338 Объявляет — const int32 ProjectClosurePerPixel = FMath::Clamp(CVarSubstrateProjectClosuresPerPixel.GetValueOnAnyThread(), 1, SUBSTRATE_MAX_CLOSURE_COUNT);
2340 Объявляет — const FSubstratePerMaterialLevelQualityClosureCount& PerMaterialLevelQualityClosureCount = GetPerMaterialLevelQualityClosureCount(InPlatform);
2341 Если (PerMaterialLevelQualityClosureCount.bIsValid && InMaterialQualityLevel != IgnoreMaterialQualityLevelsForClosurePerPixel)
2343   Вызывает check(0 <= InMaterialQualityLevel && InMaterialQualityLevel <= 3)
2344   Объявляет — uint32 SelectedMaterialQualityMaxClosureCount = PerMaterialLevelQualityClosureCount.LowMaterialQualityMaxClosureCount;
2345   Выбор ветви — switch (InMaterialQualityLevel)
2348     Ветка 2
2349       Записывает в SelectedMaterialQualityMaxClosureCount значение PerMaterialLevelQualityClosureCount.MediumMaterialQualityMaxClosureCount
2350       Выходит из ближайшего цикла или switch — break;
2351     Ветка 1
2352       Записывает в SelectedMaterialQualityMaxClosureCount значение PerMaterialLevelQualityClosureCount.HighMaterialQualityMaxClosureCount
2353       Выходит из ближайшего цикла или switch — break;
2354     Ветка 3
2355       Записывает в SelectedMaterialQualityMaxClosureCount значение PerMaterialLevelQualityClosureCount.EpicMaterialQualityMaxClosureCount
2356       Выходит из ближайшего цикла или switch — break;
2359   Записывает в OutClosurePerPixel значение FMath::Min(SelectedMaterialQualityMaxClosureCount, OutClosurePerPixel)
2361 Записывает в OutClosurePerPixel значение FMath::Min<uint32>(ProjectClosurePerPixel, OutClosurePerPixel)
2366 Объявляет — const uint32 bForceProjectClosureCount = CVarSubstrateProjectClosuresPerPixelOverride.GetValueOnAnyThread() > 0;
2367 Если (bForceProjectClosureCount)
2369   Записывает в OutClosurePerPixel значение ProjectClosurePerPixel
2372 Возвращает FMath::Max<uint32>(1, OutClosurePerPixel)
```

<a id="sym-1521175"></a>

## Substrate::GetNormalQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2375 · function

```
uint32 Substrate::GetNormalQuality()
```

AST · строки 2375–2379

```
2377 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GBufferFormat"));
2378 Возвращает CVar && CVar->GetValueOnAnyThread() > 1 ? 1 : 0
```

<a id="sym-1521176"></a>

## Substrate::GetRayTracingMaterialPayloadSizeInBytes

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2381 · function

```
uint32 Substrate::GetRayTracingMaterialPayloadSizeInBytes(bool bFullySimplifiedMaterial)
```

AST · строки 2381–2415

```
2387 Объявляет — uint32 PayloadSizeBytes = 0;
2390 Объявляет — const uint32 SubstrateNormalQuality = Substrate::GetNormalQuality();
2391 Вызывает check(SubstrateNormalQuality >= 0 && SubstrateNormalQuality <= 1)
2392 Выбор ветви — switch (SubstrateNormalQuality)
2394   Ветка 0
2395     Обновляет PayloadSizeBytes операцией += с 1 * sizeof(uint32)
2396     Выходит из ближайшего цикла или switch — break;
2397   Ветка 1
2398     Обновляет PayloadSizeBytes операцией += с 2 * sizeof(uint32)
2399     Выходит из ближайшего цикла или switch — break;
2403 Если (bFullySimplifiedMaterial)
2405   Обновляет PayloadSizeBytes операцией += с SUBSTRATE_FULLY_SIMPLIFIED_NUM_UINTS * sizeof(uint32)
2407 Иначе
2411   Вызывает check(false)
2414 Возвращает PayloadSizeBytes
```

<a id="sym-1521177"></a>

## Substrate::IsRoughDiffuseEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2417 · function

```
bool Substrate::IsRoughDiffuseEnabled()
```

AST · строки 2417–2420

```
2419 Возвращает CVarSubstrateRoughDiffuse.GetValueOnAnyThread() > 0
```

<a id="sym-1521178"></a>

## Substrate::IsRoughDiffuseEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2422 · function

```
bool Substrate::IsRoughDiffuseEnabled(EShaderPlatform InPlatform)
```

AST · строки 2422–2427

```
2425 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Substrate.RoughDiffuse"));
2426 Возвращает CVar.Get(InPlatform) > 0
```

<a id="sym-1521179"></a>

## Substrate::IsGlintEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2429 · function

```
bool Substrate::IsGlintEnabled()
```

Возвращает результат IsGlintEnabled с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2429–2432

```
2431 Возвращает IsGlintEnabled(GMaxRHIShaderPlatform)
```

<a id="sym-1521180"></a>

## Substrate::IsGlintEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2434 · function

```
bool Substrate::IsGlintEnabled(EShaderPlatform InPlatform)
```

AST · строки 2434–2443

```
2436 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Substrate.Glints"));
2441 Объявляет — const bool bSupported = FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(InPlatform) >= ERHIFeatureLevel::SM5 && !Substrate::IsSubstrateBlendableGBufferEnabled(InPlatform);
2442 Возвращает IsSubstrateEnabled() && CVar.Get(InPlatform) && bSupported
```

<a id="sym-1521181"></a>

## Substrate::GlintLUTIndex

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2445 · function

```
uint32 Substrate::GlintLUTIndex()
```

AST · строки 2445–2448

```
2447 Возвращает CVarSubstrateGlintsLUT.GetValueOnAnyThread()<= 0 ? 0u : 1u
```

<a id="sym-1521182"></a>

## Substrate::GlintLevelBias

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2450 · function

```
float Substrate::GlintLevelBias()
```

Возвращает результат CVarSubstrateGlintsLevelBias.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2450–2453

```
2452 Возвращает CVarSubstrateGlintsLevelBias.GetValueOnAnyThread()
```

<a id="sym-1521183"></a>

## Substrate::GlintLevelMin

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2455 · function

```
float Substrate::GlintLevelMin()
```

AST · строки 2455–2459

```
2457 Объявляет — const float MinLevel = CVarSubstrateGlintsLevelMin.GetValueOnAnyThread();
2458 Возвращает MinLevel < 0.0f ? 0.0f : MinLevel
```

<a id="sym-1521184"></a>

## Substrate::IsSpecularProfileEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2461 · function

```
bool Substrate::IsSpecularProfileEnabled()
```

AST · строки 2461–2464

```
2463 Возвращает IsSubstrateEnabled() && CVarSubstrateSpecularProfile.GetValueOnAnyThread() > 0
```

<a id="sym-1521185"></a>

## Substrate::IsSpecularProfileEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2466 · function

```
bool Substrate::IsSpecularProfileEnabled(EShaderPlatform InPlatform)
```

AST · строки 2466–2470

```
2468 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Substrate.SpecularProfile"));
2469 Возвращает IsSubstrateEnabled() && CVar.Get(InPlatform) > 0
```

<a id="sym-1521186"></a>

## Substrate::IsToonProfileEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2472 · function

```
bool Substrate::IsToonProfileEnabled()
```

Возвращает результат IsSubstrateEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2472–2475

```
2474 Возвращает IsSubstrateEnabled()
```

<a id="sym-1521187"></a>

## Substrate::GetSheenQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2477 · function

```
uint32 Substrate::GetSheenQuality()
```

AST · строки 2477–2480

```
2479 Возвращает 1u
```

<a id="sym-1521188"></a>

## Substrate::GetSheenQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2482 · function

```
uint32 Substrate::GetSheenQuality(EShaderPlatform InPlatform)
```

AST · строки 2482–2485

```
2484 Возвращает 1u
```

<a id="sym-1521189"></a>

## Substrate::GetShadingQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2487 · function

```
uint32 Substrate::GetShadingQuality()
```

Возвращает результат CVarSubstrateShadingQuality.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2487–2490

```
2489 Возвращает CVarSubstrateShadingQuality.GetValueOnAnyThread()
```

<a id="sym-1521190"></a>

## Substrate::GetShadingQuality

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2492 · function

```
uint32 Substrate::GetShadingQuality(EShaderPlatform InPlatform)
```

AST · строки 2492–2496

```
2494 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarSubstrateShadingQualityPlatform(TEXT("r.Substrate.ShadingQuality"));
2495 Возвращает CVarSubstrateShadingQualityPlatform.Get(InPlatform)
```

<a id="sym-1521191"></a>

## Substrate::IsDBufferPassEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2498 · function

```
bool Substrate::IsDBufferPassEnabled(EShaderPlatform InPlatform)
```

AST · строки 2498–2509

```
2504 Объявляет — const uint32 NormalQuality = GetNormalQuality();
2505 Объявляет — const bool bDBufferPassSupported = NormalQuality == 0 || (NormalQuality > 0 && IsConsolePlatform(InPlatform));
2507 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarSubstrateDBufferPassPlatform(TEXT("r.Substrate.DBufferPass"));
2508 Возвращает IsSubstrateEnabled() && IsUsingDBuffers(InPlatform) && bDBufferPassSupported && CVarSubstrateDBufferPassPlatform.Get(InPlatform) > 0
```

<a id="sym-1521192"></a>

## Substrate::IsExperimentalToonUnifiedDiffuseEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2512 · function

```
bool Substrate::IsExperimentalToonUnifiedDiffuseEnabled()
```

AST · строки 2512–2516

```
2514 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Substrate.Experimental.ToonUnifiedDiffuse"));
2515 Возвращает CVar && CVar->GetInt() > 0
```

<a id="sym-1521193"></a>

## Substrate::IsOpaqueRoughRefractionEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2518 · function

```
bool Substrate::IsOpaqueRoughRefractionEnabled(EShaderPlatform InPlatform)
```

AST · строки 2518–2547

```
2520 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.Substrate.OpaqueMaterialRoughRefraction"));
2522 Объявляет — const bool bIsSubstrateBlendableGBufferEnabled = IsSubstrateBlendableGBufferEnabled(InPlatform);
2526 Объявляет — bool bManyClosures = GetClosurePerPixel(InPlatform, Substrate::IgnoreMaterialQualityLevelsForClosurePerPixel) > 1;
2529 Объявляет — const FSubstratePerMaterialLevelQualityClosureCount& PerMaterialLevelQualityClosureCount = GetPerMaterialLevelQualityClosureCount(InPlatform);
2530 Если (bManyClosures && !bIsSubstrateBlendableGBufferEnabled && PerMaterialLevelQualityClosureCount.bIsValid)
2532   Если (PerMaterialLevelQualityClosureCount.LowMaterialQualityMaxClosureCount > 1 || PerMaterialLevelQualityClosureCount.MediumMaterialQualityMaxClosureCount > 1 || PerMaterialLevelQualityClosureCount.HighMaterialQualityMaxClosureCount > 1 || PerMaterialLevelQualityClosureCount.EpicMaterialQualityMaxClosureCount > 1)
2537     Записывает в bManyClosures значение true
2539   Иначе
2542     Записывает в bManyClosures значение false
2546 Возвращает IsSubstrateEnabled() && CVar.Get(InPlatform) > 0 && !bIsSubstrateBlendableGBufferEnabled && bManyClosures && !IsExperimentalToonUnifiedDiffuseEnabled()
```

<a id="sym-1521194"></a>

## Substrate::IsAdvancedVisualizationEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2549 · function

```
bool Substrate::IsAdvancedVisualizationEnabled()
```

Возвращает результат IsAdvancedVisualizationEnabled с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2549–2552

```
2551 Возвращает IsAdvancedVisualizationEnabled(GMaxRHIShaderPlatform)
```

<a id="sym-1521195"></a>

## Substrate::IsAdvancedVisualizationEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2554 · function

```
bool Substrate::IsAdvancedVisualizationEnabled(EShaderPlatform InPlatform)
```

AST · строки 2554–2557

```
2556 Возвращает CVarSubstrateDebugAdvancedVisualizationShaders.GetValueOnAnyThread() > 0 && !IsSubstrateBlendableGBufferEnabled(InPlatform)
```

<a id="sym-1521196"></a>

## Substrate::IsMaterialLayeringSupportEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2559 · function

```
bool Substrate::IsMaterialLayeringSupportEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2559–2562

```
2561 Возвращает false
```

<a id="sym-1521197"></a>

## Substrate::IsHiddenMaterialAssetConversionEnabled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2564 · function

```
bool Substrate::IsHiddenMaterialAssetConversionEnabled()
```

AST · строки 2564–2570

```
2567 Объявляет — const bool bSubstrateHiddenMaterialAssetConversion = true;
2569 Возвращает IsSubstrateEnabled() && bSubstrateHiddenMaterialAssetConversion
```

<a id="sym-1521198"></a>

## Substrate::AreLightingPassesTiled

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2572 · function

```
bool Substrate::AreLightingPassesTiled()
```

AST · строки 2572–2575

```
2574 Возвращает CVarSubstrateSimpleTiledLightingPasses.GetValueOnAnyThread() <= 0
```

<a id="sym-1521199"></a>

## Substrate::UseTileSize16

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2577 · function

```
bool Substrate::UseTileSize16()
```

AST · строки 2577–2580

```
2579 Возвращает CVarSubstrateSimpleTiledLightingPasses.GetValueOnAnyThread() > 0
```

<a id="sym-1521200"></a>

## PlatformSupportsSeparatedSubsurfaceDiffuse

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2583 · function

```
bool PlatformSupportsSeparatedSubsurfaceDiffuse(const FStaticShaderPlatform Platform)
```

AST · строки 2583–2587

```
2585 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.SSS.SeparatedDiffuse.Supported"));
2586 Возвращает (PerPlatformCVar.Get(Platform) != 0) && !Substrate::IsOpaqueRoughRefractionEnabled(Platform)
```

<a id="sym-1521201"></a>

## HasFirstPersonGBufferBit

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2589 · function

```
bool HasFirstPersonGBufferBit(EShaderPlatform ShaderPlatform)
```

AST · строки 2589–2593

```
2592 Возвращает !IsMobilePlatform(ShaderPlatform) && !IsForwardShadingEnabled(ShaderPlatform) && !IsStaticLightingAllowed()
```

<a id="sym-1521202"></a>

## DoesProjectSupportLumenGI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2596 · function

```
bool DoesProjectSupportLumenGI(EShaderPlatform Platform)
```

AST · строки 2596–2600

```
2598 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarLumenSupported(TEXT("r.Lumen.Supported"));
2599 Возвращает CVarLumenSupported.Get(Platform) != 0
```

<a id="sym-1521203"></a>

## DoesPlatformSupportLumenGI

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2602 · function

```
bool DoesPlatformSupportLumenGI(EShaderPlatform Platform,bool bSkipProjectCheck)
```

AST · строки 2602–2623

```
2604 Объявляет — bool bLumenSupported = DoesProjectSupportLumenGI(Platform);
2606 Объявляет — EShaderPlatform ParentPreviewPlatform = SP_NumPlatforms;
2607 Ветка препроцессора — #if WITH_EDITOR
2608   Если (GIsEditor)
2610     Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform))
2612       Записывает в ParentPreviewPlatform значение FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(Platform)
2617 Объявляет — const bool bMetalSM5 = Platform == SP_METAL_SM5 || ParentPreviewPlatform == SP_METAL_SM5;
2618 Объявляет — const bool bVulkanSM5 = Platform == SP_VULKAN_SM5 || Platform == SP_VULKAN_SM5_ANDROID || ParentPreviewPlatform == SP_VULKAN_SM5 || ParentPreviewPlatform == SP_VULKAN_SM5_ANDROID;
2619 Возвращает (bSkipProjectCheck || bLumenSupported) && FDataDrivenShaderPlatformInfo::GetSupportsLumenGI(Platform) && (IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM6) || bVulkanSM5 || bMetalSM5) // Android and Mac can't rely on SM6 yet, but want to run Lumen && !IsForwardShadingEnabled(Platform)
```

<a id="sym-1521204"></a>

## DoesProjectSupportLumenRayTracedTranslucentRefraction

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2632 · function

```
bool DoesProjectSupportLumenRayTracedTranslucentRefraction()
```

AST · строки 2632–2636

```
2634 Объявляет — int32 LumenTranslucentRefractionEnabled = CVarLumenReflectionsHardwareRayTracingTranslucentRefractionEnableForProject.GetValueOnAnyThread();
2635 Возвращает LumenTranslucentRefractionEnabled > 0
```

<a id="sym-1521205"></a>

## ShouldCompileMegaLightsShaders

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2638 · function

```
bool ShouldCompileMegaLightsShaders(EShaderPlatform ShaderPlatform)
```

AST · строки 2638–2657

```
2640 Если (IsMobilePlatform(ShaderPlatform))
2642   Возвращает false
2645 Объявляет — static const TConsoleVariableData<bool>* CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.MegaLights.Supported"));
2646 Объявляет — const bool bMegaLightsSupported = CVar && CVar->GetValueOnAnyThread();
2648 Если (!bMegaLightsSupported)
2650   Возвращает false
2654 Возвращает IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM6) && RHISupportsWaveOperations(ShaderPlatform) && RHISupportsRayTracing(ShaderPlatform)
```

<a id="sym-1521206"></a>

## ForwardShadingForcesSkyLightCubemapBlending

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2665 · function

```
bool ForwardShadingForcesSkyLightCubemapBlending(const FStaticShaderPlatform Platform)
```

AST · строки 2665–2669

```
2667 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.ForwardShading.ForceSkyLightCubemapBlending"));
2668 Возвращает CVar.Get(Platform) > 0
```

<a id="sym-1521207"></a>

## SupportsSkyLightCaptureAffectsHeightFogInScattering

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2671 · function

```
bool SupportsSkyLightCaptureAffectsHeightFogInScattering(const FStaticShaderPlatform Platform)
```

AST · строки 2671–2675

```
2673 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.SupportsSkyLightCaptureAffectsHeightFogInScattering"));
2674 Возвращает CVar.Get(Platform) > 0
```

<a id="sym-1521208"></a>

## HardwareVariableRateShadingSupportedByPlatform

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2677 · function

```
bool HardwareVariableRateShadingSupportedByPlatform(EShaderPlatform ShaderPlatform)
```

AST · строки 2677–2686

```
2679 Объявляет — const static auto SupportVRSCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VRS.Support"));
2680 Если (SupportVRSCVar && SupportVRSCVar->GetValueOnAnyThread() != 0)
2682   Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading(ShaderPlatform)
2685 Возвращает false
```

<a id="sym-1521209"></a>

## DoesProjectSupportExpFogMatchesVolumetricFog

Source/Runtime/RenderCore/Private/RenderUtils.cpp, строка 2694 · function

```
bool DoesProjectSupportExpFogMatchesVolumetricFog()
```

AST · строки 2694–2697

```
2696 Возвращает CVarSupportExpFogMatchesVolumetricFog.GetValueOnAnyThread() > 0
```

<a id="sym-1521210"></a>

## UE::RenderViewportFeedback::FReceiver::FReceiver

Source/Runtime/RenderCore/Private/RenderViewportFeedback.cpp, строка 11 · function

```
UE::RenderViewportFeedback::FReceiver::FReceiver()
```

AST · строки 11–14

```
12 Инициализирует — : InternalData() , Mutex()
14 Пустое тело функции.
```

<a id="sym-1521211"></a>

## UE::RenderViewportFeedback::FReceiver::Data

Source/Runtime/RenderCore/Private/RenderViewportFeedback.cpp, строка 16 · function

```
FRenderViewportFeedback UE::RenderViewportFeedback::FReceiver::Data() const
```

AST · строки 16–20

```
18 Объявляет — UE::TScopeLock Lock(Mutex);
19 Возвращает InternalData
```

<a id="sym-1521212"></a>

## UE::RenderViewportFeedback::FReceiver::MakeCollector

Source/Runtime/RenderCore/Private/RenderViewportFeedback.cpp, строка 22 · function

```
TSharedPtr<FCollector> UE::RenderViewportFeedback::FReceiver::MakeCollector()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FCollector>(*this)
```

<a id="sym-1521213"></a>

## UE::RenderViewportFeedback::FCollector::FCollector

Source/Runtime/RenderCore/Private/RenderViewportFeedback.cpp, строка 27 · function

```
UE::RenderViewportFeedback::FCollector::FCollector(FReceiver & InReceiver)
```

AST · строки 27–30

```
28 Инициализирует — : Receiver(InReceiver.AsWeak()) , InternalData()
30 Пустое тело функции.
```

<a id="sym-1521214"></a>

## UE::RenderViewportFeedback::FCollector::EndFrameRenderThread

Source/Runtime/RenderCore/Private/RenderViewportFeedback.cpp, строка 32 · function

```
void UE::RenderViewportFeedback::FCollector::EndFrameRenderThread()
```

AST · строки 32–40

```
34 Объявляет — TSharedPtr<FReceiver> Feedback = Receiver.Pin();
35 Если (Feedback)
37   Объявляет — UE::TScopeLock Lock(Feedback->Mutex);
38   Записывает в Feedback->InternalData значение MoveTemp(InternalData)
```

<a id="sym-1521215"></a>

## GMainThreadBlockedOnRenderThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 54 · prototype

```
TAtomic<bool> GMainThreadBlockedOnRenderThread(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1521216"></a>

## OnRenderThreadPollPeriodMsChanged

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 81 · function

```
void OnRenderThreadPollPeriodMsChanged(IConsoleVariable * Var)
```

AST · строки 81–90

```
83 Объявляет — const int32 DesiredRTPollPeriod = Var->GetInt();
85 Записывает в GRenderThreadPollingOn значение (DesiredRTPollPeriod >= 0)
86 Вызывает ENQUEUE_RENDER_COMMAND(WakeupCommand)([DesiredRTPollPeriod](FRHICommandListImmediate&) { GRenderThreadPollPeriodMs = DesiredRTPollPeriod; })
```

<a id="sym-1521217"></a>

## OnRenderThreadPollPeriodMsChanged::__anon0dfbc2e10102

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 87 · function

```
OnRenderThreadPollPeriodMsChanged::__anon0dfbc2e10102(FRHICommandListImmediate&)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [DesiredRTPollPeriod]
88 Записывает в GRenderThreadPollPeriodMs значение DesiredRTPollPeriod
```

<a id="sym-1521218"></a>

## GetValidatedRenderCommandPipeMode

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 108 · function

```
ERenderCommandPipeMode GetValidatedRenderCommandPipeMode(int32 CVarValue)
```

AST · строки 108–135

```
110 Объявляет — ERenderCommandPipeMode Mode = ERenderCommandPipeMode::None;
112 Выбор ветви — switch (CVarValue)
114   Ветка 1
115     Записывает в Mode значение ERenderCommandPipeMode::RenderThread
116     Выходит из ближайшего цикла или switch — break;
117   Ветка 2
118     Записывает в Mode значение ERenderCommandPipeMode::All
119     Выходит из ближайшего цикла или switch — break;
122 Объявляет — const bool bAllowThreading = !GRHICommandList.Bypass() && FApp::ShouldUseThreadingForPerformance() && GIsThreadedRendering;
124 Если (Mode == ERenderCommandPipeMode::All && !bAllowThreading)
126   Записывает в Mode значение ERenderCommandPipeMode::RenderThread
129 Если (!FApp::CanEverRender() || IsMobilePlatform(GMaxRHIShaderPlatform))
131   Записывает в Mode значение ERenderCommandPipeMode::None
134 Возвращает Mode
```

<a id="sym-1521219"></a>

## __anon0dfbc2e10202

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 146 · function

```
__anon0dfbc2e10202(IConsoleVariable* Variable)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — []
147 Вызывает UE::RenderCommandPipe::StopRecording()
148 Записывает в GRenderCommandPipeMode значение GetValidatedRenderCommandPipeMode(Variable->GetInt())
```

<a id="sym-1521220"></a>

## FRHIThread::FRHIThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 168 · function

```
FRHIThread::FRHIThread()
```

AST · строки 168–185

```
170 Вызывает check(IsInGameThread())
172 Вызывает UE::Trace::ThreadGroupBegin(TEXT("Render"))
174 Записывает в Thread значение FRunnableThread::Create( this, TEXT("RHIThread"), 512 * 1024, FPlatformAffinity::GetRHIThreadPriority(), FPlatformAffinity::GetRHIThreadMask(), FPlatformAffinity::GetRHIThreadFlags() )
182 Вызывает check(Thread)
184 Вызывает UE::Trace::ThreadGroupEnd()
```

<a id="sym-1521221"></a>

## FRHIThread::~FRHIThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 187 · function

```
FRHIThread::~FRHIThread()
```

AST · строки 187–196

```
189 Вызывает check(IsInGameThread())
192 Вызывает TGraphTask<FReturnGraphTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(ENamedThreads::RHIThread)
193 Вызывает Thread->WaitForCompletion()
195 Операция — delete Thread
```

<a id="sym-1521222"></a>

## FRHIThread::Run

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 198 · function

```
uint32 FRHIThread::Run()
```

AST · строки 198–223

```
200 Вызывает LLM_SCOPE(ELLMTag::RHIMisc)
202 Ветка препроцессора — #if CSV_PROFILER_STATS
203   Вызывает FCsvProfiler::Get()->SetRHIThreadId(FPlatformTLS::GetCurrentThreadId())
206 Объявляет — FTaskTagScope Scope(ETaskTag::ERhiThread);
208 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
210 Объявляет — FScopedRHIThreadOwnership ThreadOwnershipScope(true);
212 Вызывает FTaskGraphInterface::Get().AttachToThread(ENamedThreads::RHIThread)
213 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilRequestReturn(ENamedThreads::RHIThread)
215 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
218 Ветка препроцессора — #if CSV_PROFILER_STATS
219   Вызывает FCsvProfiler::Get()->SetRHIThreadId(0)
222 Возвращает 0
```

<a id="sym-1521223"></a>

## RenderingThreadMain

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 227 · function

```
void RenderingThreadMain(FEvent * TaskGraphBoundSyncEvent)
```

AST · строки 227–277

```
229 Вызывает LLM_SCOPE(ELLMTag::RenderingThreadMemory)
231 Объявляет — ENamedThreads::Type RenderThread = ENamedThreads::Type(ENamedThreads::ActualRenderingThread);
233 Вызывает ENamedThreads::SetRenderThread(RenderThread)
234 Вызывает ENamedThreads::SetRenderThread_Local(ENamedThreads::Type(ENamedThreads::ActualRenderingThread_Local))
236 Вызывает FTaskGraphInterface::Get().AttachToThread(RenderThread)
237 Вызывает FPlatformMisc::MemoryBarrier()
240 Если ( TaskGraphBoundSyncEvent != NULL )
242   Вызывает TaskGraphBoundSyncEvent->Trigger()
245 Ветка препроцессора — #if STATS
246   Если (FThreadStats::WillEverCollectData())
248     Объявляет — FTaskTagScope Scope(ETaskTag::ERenderingThread);
249     Вызывает FThreadStats::ExplicitFlush()
253 Вызывает FCoreDelegates::PostRenderingThreadCreated.Broadcast()
254 Вызывает check(GIsThreadedRendering)
256 Объявляет — FTaskTagScope TaskTagScope(ETaskTag::ERenderingThread);
259 Объявляет — FScopedRHIThreadOwnership ThreadOwnershipScope(!IsRunningRHIInSeparateThread());
261 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilRequestReturn(RenderThread)
263 Вызывает FPlatformMisc::MemoryBarrier()
264 Вызывает check(!GIsThreadedRendering)
265 Вызывает FCoreDelegates::PreRenderingThreadDestroyed.Broadcast()
267 Ветка препроцессора — #if STATS
268   Если (FThreadStats::WillEverCollectData())
270     Вызывает FThreadStats::ExplicitFlush()
274 Вызывает ENamedThreads::SetRenderThread(ENamedThreads::GameThread)
275 Вызывает ENamedThreads::SetRenderThread_Local(ENamedThreads::GameThread_Local)
276 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1521224"></a>

## AdvanceRenderingThreadStats

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 282 · function

```
void AdvanceRenderingThreadStats(int64 StatsFrame,int32 DisableChangeTagStartFrame)
```

AST · строки 282–300

```
284 Ветка препроцессора — #if STATS
285   Объявляет — int64 Frame = StatsFrame;
286   Если (!FThreadStats::IsCollectingData() || DisableChangeTagStartFrame != FThreadStats::PrimaryDisableChangeTag())
288     Записывает в Frame значение -StatsFrame
290   Вызывает FThreadStats::AddMessage(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventRenderThread, Frame)
293   Записывает в UE::Stats::FStats::StatsFrameRT значение Frame
295   Если (IsInActualRenderingThread())
297     Вызывает FThreadStats::ExplicitFlush()
```

<a id="sym-1521225"></a>

## AdvanceRenderingThreadStatsGT

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 305 · function

```
void AdvanceRenderingThreadStatsGT(bool bDiscardCallstack,int64 StatsFrame,int32 DisableChangeTagStartFrame)
```

AST · строки 305–318

```
307 Вызывает ENQUEUE_RENDER_COMMAND(RenderingThreadTickCommand)( [StatsFrame, DisableChangeTagStartFrame](FRHICommandList& RHICmdList) { AdvanceRenderingThreadStats(StatsFrame, DisableChangeTagStartFrame); } )
313 Если ( bDiscardCallstack )
316   Вызывает FlushRenderingCommands()
```

<a id="sym-1521226"></a>

## AdvanceRenderingThreadStatsGT::__anon0dfbc2e10302

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 309 · function

```
AdvanceRenderingThreadStatsGT::__anon0dfbc2e10302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [StatsFrame, DisableChangeTagStartFrame]
310 Вызывает AdvanceRenderingThreadStats(StatsFrame, DisableChangeTagStartFrame)
```

<a id="sym-1521227"></a>

## FRenderingThread::FRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 329 · function

```
FRenderingThread::FRenderingThread()
```

AST · строки 329–332

```
331 Записывает в TaskGraphBoundSyncEvent значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-1521228"></a>

## FRenderingThread::~FRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 334 · function

```
FRenderingThread::~FRenderingThread()
```

AST · строки 334–338

```
336 Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskGraphBoundSyncEvent)
337 Записывает в TaskGraphBoundSyncEvent значение nullptr
```

<a id="sym-1521229"></a>

## FRenderingThread::Init

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 341 · function

```
bool FRenderingThread::Init(void)
```

AST · строки 341–348

```
343 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GRenderThreadId = FPlatformTLS::GetCurrentThreadId();
345 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FTaskTagScope::SetTagNone();
347 Возвращает true
```

<a id="sym-1521230"></a>

## FRenderingThread::Exit

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 350 · function

```
void FRenderingThread::Exit(void)
```

AST с фрагментами · строки 350–355

```
352 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GRenderThreadId = 0;
354 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1521231"></a>

## FRenderingThread::FlushRHILogsAndReportCrash

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 358 · function

```
int32 FRenderingThread::FlushRHILogsAndReportCrash(Windows::LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 358–366

```
360 Если (GDynamicRHI)
362   Вызывает GDynamicRHI->FlushPendingLogs()
365 Возвращает ReportCrash(ExceptionInfo)
```

<a id="sym-1521232"></a>

## FRenderingThread::SetupRenderThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 369 · function

```
void FRenderingThread::SetupRenderThread()
```

AST · строки 369–373

```
371 Объявляет — FTaskTagScope Scope(ETaskTag::ERenderingThread);
372 Вызывает FPlatformProcess::SetupRenderThread()
```

<a id="sym-1521233"></a>

## FRenderingThread::Run

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 376 · function

```
uint32 FRenderingThread::Run(void)
```

AST с фрагментами · строки 376–419

```
378 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
379 Вызывает SetupRenderThread()
381 Ветка препроцессора — #if PLATFORM_WINDOWS
382   Объявляет — bool bNoExceptionHandler = FParse::Param(FCommandLine::Get(), TEXT("noexceptionhandler"));
383   Если ( !bNoExceptionHandler && (!FPlatformMisc::IsDebuggerPresent() || GAlwaysReportCrash))
385     Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
386       Фрагмент с неоднозначным синтаксисом — __try
389     Вызывает RenderingThreadMain( TaskGraphBoundSyncEvent )
391     Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
392       Вызывает __except (FPlatformMisc::GetCrashHandlingType() == ECrashHandlingType::Default ? FlushRHILogsAndReportCrash(GetExceptionInformation()) : EXCEPTION_CONTINUE_SEARCH)
396       Ветка препроцессора — #if !NO_LOGGING
398         Вызывает FDebug::LogFormattedMessageWithCallstack(LogWindows.GetCategoryName(), __FILE__, __LINE__, TEXT("=== Critical error: ==="), GErrorHist, ELogVerbosity::Error)
400       Вызывает GLog->Panic()
402       Записывает в GRenderingThreadError значение GErrorHist
406       Вызывает FPlatformMisc::MemoryBarrier()
408       Записывает в GIsRenderingThreadHealthy значение false
412   Фрагмент с неоднозначным синтаксисом — else
415 Вызывает RenderingThreadMain( TaskGraphBoundSyncEvent )
417 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
418 Возвращает 0
```

<a id="sym-1521234"></a>

## FSuspendRenderingTickables::FSuspendRenderingTickables

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 433 · function

```
FSuspendRenderingTickables::FSuspendRenderingTickables()
```

AST · строки 433–436

```
435 Операция — ++GSuspendRenderingTickables
```

<a id="sym-1521235"></a>

## FSuspendRenderingTickables::~FSuspendRenderingTickables

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 437 · function

```
FSuspendRenderingTickables::~FSuspendRenderingTickables()
```

AST · строки 437–440

```
439 Операция — --GSuspendRenderingTickables
```

<a id="sym-1521236"></a>

## FRenderingThreadTickHeartbeat::Init

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 449 · function

```
bool FRenderingThreadTickHeartbeat::Init(void)
```

AST · строки 449–454

```
451 Записывает в GSuspendRenderingTickables значение 0
452 Вызывает OutstandingHeartbeats.Reset()
453 Возвращает true
```

<a id="sym-1521237"></a>

## FRenderingThreadTickHeartbeat::Exit

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 456 · function

```
void FRenderingThreadTickHeartbeat::Exit(void)
```

AST · строки 456–458

```
457 Пустое тело функции.
```

<a id="sym-1521238"></a>

## FRenderingThreadTickHeartbeat::Stop

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 460 · function

```
void FRenderingThreadTickHeartbeat::Stop(void)
```

AST · строки 460–462

```
461 Пустое тело функции.
```

<a id="sym-1521239"></a>

## FRenderingThreadTickHeartbeat::Run

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 464 · function

```
uint32 FRenderingThreadTickHeartbeat::Run(void)
```

AST · строки 464–486

```
466 Цикл с условием — while(GRunRenderingThreadHeartbeat.Load(EMemoryOrder::Relaxed))
468   Вызывает FPlatformProcess::Sleep(1.f/(4.0f * GRenderingThreadMaxIdleTickFrequency))
469   Если (OutstandingHeartbeats.GetValue() < 4)
471     Вызывает OutstandingHeartbeats.Increment()
472     Вызывает ENQUEUE_RENDER_COMMAND(HeartbeatTickTickables)( [](FRHICommandListImmediate& RHICmdList) { OutstandingHeartbeats.Decrement(); // make sure that rendering thread tickables get a chance to tick, even if the render thread is starving // but if GSuspendRenderingTickables is != 0 a flush is happening so don't tick during it if (!GSuspendRenderingTickables.Load(EMemoryOrder::Relaxed)) { TickRenderingTickables(RHICmdList); } })
485 Возвращает 0
```

<a id="sym-1521240"></a>

## FRenderingThreadTickHeartbeat::Run::__anon0dfbc2e10402

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 474 · function

```
FRenderingThreadTickHeartbeat::Run::__anon0dfbc2e10402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 474–482

```
473 Захват лямбды — []
475 Вызывает OutstandingHeartbeats.Decrement()
478 Если (!GSuspendRenderingTickables.Load(EMemoryOrder::Relaxed))
480   Вызывает TickRenderingTickables(RHICmdList)
```

<a id="sym-1521241"></a>

## FConsoleRenderThreadPropagation::OnCVarChange

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 495 · function

```
void FConsoleRenderThreadPropagation::OnCVarChange(int32 & Dest,int32 NewValue)
```

AST · строки 495–503

```
497 Объявляет — int32* DestPtr = &Dest;
498 Вызывает ENQUEUE_RENDER_COMMAND(OnCVarChange1)( [DestPtr, NewValue](FRHICommandListImmediate& RHICmdList) { *DestPtr = NewValue; })
```

<a id="sym-1521242"></a>

## FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10502

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 500 · function

```
FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [DestPtr, NewValue]
501 Записывает в *DestPtr значение NewValue
```

<a id="sym-1521243"></a>

## FConsoleRenderThreadPropagation::OnCVarChange

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 505 · function

```
void FConsoleRenderThreadPropagation::OnCVarChange(float & Dest,float NewValue)
```

AST · строки 505–513

```
507 Объявляет — float* DestPtr = &Dest;
508 Вызывает ENQUEUE_RENDER_COMMAND(OnCVarChange2)( [DestPtr, NewValue](FRHICommandListImmediate& RHICmdList) { *DestPtr = NewValue; })
```

<a id="sym-1521244"></a>

## FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10602

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 510 · function

```
FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [DestPtr, NewValue]
511 Записывает в *DestPtr значение NewValue
```

<a id="sym-1521245"></a>

## FConsoleRenderThreadPropagation::OnCVarChange

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 515 · function

```
void FConsoleRenderThreadPropagation::OnCVarChange(bool & Dest,bool NewValue)
```

AST · строки 515–523

```
517 Объявляет — bool* DestPtr = &Dest;
518 Вызывает ENQUEUE_RENDER_COMMAND(OnCVarChange2)( [DestPtr, NewValue](FRHICommandListImmediate& RHICmdList) { *DestPtr = NewValue; })
```

<a id="sym-1521246"></a>

## FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10702

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 520 · function

```
FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [DestPtr, NewValue]
521 Записывает в *DestPtr значение NewValue
```

<a id="sym-1521247"></a>

## FConsoleRenderThreadPropagation::OnCVarChange

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 525 · function

```
void FConsoleRenderThreadPropagation::OnCVarChange(FString & Dest,const FString & NewValue)
```

AST · строки 525–533

```
527 Объявляет — FString* DestPtr = &Dest;
528 Вызывает ENQUEUE_RENDER_COMMAND(OnCVarChange3)( [DestPtr, NewValue](FRHICommandListImmediate& RHICmdList) { *DestPtr = NewValue; })
```

<a id="sym-1521248"></a>

## FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10802

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 530 · function

```
FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — [DestPtr, NewValue]
531 Записывает в *DestPtr значение NewValue
```

<a id="sym-1521249"></a>

## FConsoleRenderThreadPropagation::OnCVarChange

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 535 · function

```
void FConsoleRenderThreadPropagation::OnCVarChange(FName & Dest,const FName & NewValue)
```

AST · строки 535–543

```
537 Объявляет — FName* DestPtr = &Dest;
538 Вызывает ENQUEUE_RENDER_COMMAND(OnCVarChange3)( [DestPtr, NewValue](FRHICommandListImmediate& RHICmdList) { *DestPtr = NewValue; })
```

<a id="sym-1521250"></a>

## FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10902

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 540 · function

```
FConsoleRenderThreadPropagation::OnCVarChange::__anon0dfbc2e10902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [DestPtr, NewValue]
541 Записывает в *DestPtr значение NewValue
```

<a id="sym-1521251"></a>

## FConsoleRenderThreadPropagation::GetSingleton

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 545 · function

```
FConsoleRenderThreadPropagation & FConsoleRenderThreadPropagation::GetSingleton()
```

Границы Ctags · строки 545–550

```
547 Объявляет — static FConsoleRenderThreadPropagation This;
549 Возвращает This
```

<a id="sym-1521252"></a>

## BuildRenderingThreadName

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 554 · function

```
FString BuildRenderingThreadName(uint32 ThreadIndex)
```

AST · строки 554–557

```
556 Возвращает FString::Printf( TEXT( "%s %u" ), *FName( NAME_RenderThread ).GetPlainNameString(), ThreadIndex )
```

<a id="sym-1521253"></a>

## StartRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 561 · function

```
void StartRenderingThread()
```

AST с фрагментами · строки 561–654

```
563 Вызывает check(IsInGameThread())
566 Если (GIsThreadedRendering || !GUseThreadedRendering)
568   Вызывает check(GIsThreadedRendering == GUseThreadedRendering)
569   Завершает вызов без значения
572 Вызывает check(!IsRHIThreadRunning() && !GIsRunningRHIInSeparateThread_InternalUseOnly && !GIsRunningRHIInDedicatedThread_InternalUseOnly && !GIsRunningRHIInTaskThread_InternalUseOnly)
575 Вызывает SuspendTextureStreamingRenderTasks()
580 Вызывает FlushRenderingCommands()
582 Вызывает GDynamicRHI->RHIReleaseThreadOwnership()
584 Выбор ветви — switch (GRHISupportsRHIThread ? FRHIThread::TargetMode : ERHIThreadMode::None)
586   Ветка ERHIThreadMode::DedicatedThread
587     Записывает в GIsRunningRHIInSeparateThread_InternalUseOnly значение true
588     Записывает в GIsRunningRHIInDedicatedThread_InternalUseOnly значение true
589     Записывает в GIsRunningRHIInTaskThread_InternalUseOnly значение false
592     Записывает в GRHIThread значение new FRHIThread()
593     Выходит из ближайшего цикла или switch — break;
595   Ветка ERHIThreadMode::Tasks
596     Записывает в GIsRunningRHIInSeparateThread_InternalUseOnly значение true
597     Записывает в GIsRunningRHIInDedicatedThread_InternalUseOnly значение false
598     Записывает в GIsRunningRHIInTaskThread_InternalUseOnly значение true
599     Выходит из ближайшего цикла или switch — break;
601   Ветка default
601     Вызывает checkNoEntry()
601     Операция — [[fallthrough]];
602   Ветка ERHIThreadMode::None
603     Записывает в GIsRunningRHIInSeparateThread_InternalUseOnly значение false
604     Записывает в GIsRunningRHIInDedicatedThread_InternalUseOnly значение false
605     Записывает в GIsRunningRHIInTaskThread_InternalUseOnly значение false
606     Выходит из ближайшего цикла или switch — break;
610 Записывает в GIsThreadedRendering значение true
613 Записывает в GRenderingThreadRunnable значение new FRenderingThread()
615 Объявляет — static uint32 ThreadCount = 0;
617 Вызывает UE::Trace::ThreadGroupBegin(TEXT("Render"))
618 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GRenderingThread = PRAGMA_ENABLE_DEPRECATION_WARNINGS FRunnableThread::Create(GRenderingThreadRunnable, *BuildRenderingThreadName(ThreadCount), 0, FPlatformAffinity::GetRenderingThreadPriority(), FPlatformAffinity::GetRenderingThreadMask(), FPlatformAffinity::GetRenderingThreadFlags());
622 Вызывает UE::Trace::ThreadGroupEnd()
625 Вызывает ((FRenderingThread*)GRenderingThreadRunnable)->TaskGraphBoundSyncEvent->Wait()
628 Вызывает IConsoleManager::Get().RegisterThreadPropagation(0, &FConsoleRenderThreadPropagation::GetSingleton())
630 Вызывает ENQUEUE_RENDER_COMMAND(LatchBypass)([](FRHICommandListImmediate&) { GRHICommandList.LatchBypass(); })
636 Объявляет — FRenderCommandFence Fence;
637 Вызывает Fence.BeginFence()
638 Вызывает Fence.Wait()
640 Записывает в GRenderCommandPipeMode значение GetValidatedRenderCommandPipeMode(CVarRenderCommandPipeMode->GetInt())
642 Записывает в GRunRenderingThreadHeartbeat значение true
644 Записывает в GRenderingThreadRunnableHeartbeat значение new FRenderingThreadTickHeartbeat()
646 Вызывает UE::Trace::ThreadGroupBegin(TEXT("Render"))
647 Записывает в GRenderingThreadHeartbeat значение FRunnableThread::Create(GRenderingThreadRunnableHeartbeat, *FString::Printf(TEXT("RTHeartBeat %d"), ThreadCount), 80 * 1024, TPri_AboveNormal, FPlatformAffinity::GetRTHeartBeatMask())
648 Вызывает UE::Trace::ThreadGroupEnd()
650 Операция — ThreadCount++
653 Вызывает ResumeTextureStreamingRenderTasks()
```

<a id="sym-1521254"></a>

## StartRenderingThread::__anon0dfbc2e10a02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 631 · function

```
StartRenderingThread::__anon0dfbc2e10a02(FRHICommandListImmediate&)
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — []
632 Вызывает GRHICommandList.LatchBypass()
```

<a id="sym-1521255"></a>

## RegisterStopRenderingThreadDelegate

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 658 · function

```
FDelegateHandle RegisterStopRenderingThreadDelegate(const FStopRenderingThread::FDelegate & InDelegate)
```

Возвращает результат GStopRenderingThreadDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает GStopRenderingThreadDelegate.Add(InDelegate)
```

<a id="sym-1521256"></a>

## UnregisterStopRenderingThreadDelegate

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 663 · function

```
void UnregisterStopRenderingThreadDelegate(FDelegateHandle InDelegateHandle)
```

Передаёт управление GStopRenderingThreadDelegate.Remove с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает GStopRenderingThreadDelegate.Remove(InDelegateHandle)
```

<a id="sym-1521257"></a>

## StopRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 668 · function

```
void StopRenderingThread()
```

AST с фрагментами · строки 668–760

```
671 Вызывает check(IsInGameThread())
673 Если (!GIsThreadedRendering)
675   Завершает вызов без значения
679 Вызывает IConsoleManager::Get().RegisterThreadPropagation()
682 Если (GRunRenderingThreadHeartbeat)
684   Записывает в GRunRenderingThreadHeartbeat значение false
687   Вызывает GRenderingThreadHeartbeat->WaitForCompletion()
689   Операция — delete GRenderingThreadHeartbeat
690   Записывает в GRenderingThreadHeartbeat значение nullptr
692   Операция — delete GRenderingThreadRunnableHeartbeat
693   Записывает в GRenderingThreadRunnableHeartbeat значение nullptr
696 Вызывает GStopRenderingThreadDelegate.Broadcast()
699 Объявляет — FPendingCleanupObjects* PendingCleanupObjects = GetPendingCleanupObjects();
702 Вызывает SuspendTextureStreamingRenderTasks()
705 Вызывает FlushRenderingCommands()
708 Операция — delete GRHIThread
709 Записывает в GRHIThread значение nullptr
711 Записывает в GIsRunningRHIInSeparateThread_InternalUseOnly значение false
712 Записывает в GIsRunningRHIInDedicatedThread_InternalUseOnly значение false
713 Записывает в GIsRunningRHIInTaskThread_InternalUseOnly значение false
716 Записывает в GIsThreadedRendering значение false
719 Объявляет — FGraphEventRef QuitTask = TGraphTask<FReturnGraphTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(ENamedThreads::GetRenderThread());
723 Если (GIntraFrameDebuggingGameThread || FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread))
725   Цикл с условием — while ((QuitTask.GetReference() != nullptr) && !QuitTask->IsComplete())
727     Вызывает FPlatformProcess::Sleep(0.0f)
730 Иначе
732   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StopRenderingThread)
733   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(QuitTask, ENamedThreads::GameThread_Local)
738 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GRenderingThread->WaitForCompletion();
742 Операция — delete GRenderingThread
743 Записывает в GRenderingThread значение nullptr
744 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GDynamicRHI->RHIAcquireThreadOwnership();
748 Вызывает GRHICommandList.LatchBypass()
750 Операция — delete GRenderingThreadRunnable
751 Записывает в GRenderingThreadRunnable значение nullptr
754 Операция — delete PendingCleanupObjects
757 Вызывает ResumeTextureStreamingRenderTasks()
759 Вызывает check(!IsRHIThreadRunning())
```

<a id="sym-1521258"></a>

## LatchRenderThreadConfiguration

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 762 · function

```
void LatchRenderThreadConfiguration()
```

AST · строки 762–792

```
764 Вызывает check(IsInGameThread())
767 Если ((GPendingUseThreadedRendering.IsSet() && GPendingUseThreadedRendering != GUseThreadedRendering) || (GPendingRHIThreadMode.IsSet() && *GPendingRHIThreadMode != FRHIThread::TargetMode))
771   Вызывает StopRenderingThread()
773   Если (GPendingUseThreadedRendering.IsSet())
775     Записывает в GUseThreadedRendering значение *GPendingUseThreadedRendering
776     Вызывает GPendingUseThreadedRendering.Reset()
779   Если (GPendingRHIThreadMode.IsSet())
781     Записывает в FRHIThread::TargetMode значение *GPendingRHIThreadMode
782     Вызывает GPendingRHIThreadMode.Reset()
785   Вызывает StartRenderingThread()
788 Вызывает ENQUEUE_RENDER_COMMAND(LatchBypass)([](FRHICommandListImmediate&) { GRHICommandList.LatchBypass(); })
```

<a id="sym-1521259"></a>

## LatchRenderThreadConfiguration::__anon0dfbc2e10b02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 789 · function

```
LatchRenderThreadConfiguration::__anon0dfbc2e10b02(FRHICommandListImmediate&)
```

Лямбда AST · строки 789–791

```
788 Захват лямбды — []
790 Вызывает GRHICommandList.LatchBypass()
```

<a id="sym-1521260"></a>

## InitRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 794 · function

```
void InitRenderingThread()
```

AST · строки 794–806

```
796 Вызывает UE_CALL_ONCE([]() { if (FParse::Param(FCommandLine::Get(), TEXT("norhithread"))) { FRHIThread::TargetMode = ERHIThreadMode::None; } SCOPED_BOOT_TIMING("StartRenderingThread"); StartRenderingThread(); })
```

<a id="sym-1521261"></a>

## InitRenderingThread::__anon0dfbc2e10c02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 797 · function

```
InitRenderingThread::__anon0dfbc2e10c02()
```

Лямбда AST · строки 797–805

```
796 Захват лямбды — []
798 Если (FParse::Param(FCommandLine::Get(), TEXT("norhithread")))
800   Записывает в FRHIThread::TargetMode значение ERHIThreadMode::None
803 Вызывает SCOPED_BOOT_TIMING("StartRenderingThread")
804 Вызывает StartRenderingThread()
```

<a id="sym-1521262"></a>

## ShutdownRenderingThread

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 808 · function

```
void ShutdownRenderingThread()
```

AST · строки 808–814

```
810 Вызывает UE_CALL_ONCE([]() { StopRenderingThread(); })
```

<a id="sym-1521263"></a>

## ShutdownRenderingThread::__anon0dfbc2e10d02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 811 · function

```
ShutdownRenderingThread::__anon0dfbc2e10d02()
```

Лямбда AST · строки 811–813

```
810 Захват лямбды — []
812 Вызывает StopRenderingThread()
```

<a id="sym-1521264"></a>

## CheckRenderingThreadHealth

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 816 · function

```
void CheckRenderingThreadHealth()
```

AST · строки 816–837

```
818 Если (!GIsRenderingThreadHealthy)
820   Записывает в GErrorHist[0] значение 0
821   Записывает в GIsCriticalError значение false
822   Вызывает UE_LOGF(LogRendererCore, Fatal,"Rendering thread exception:\r\n%ls",*GRenderingThreadError)
825 Если (IsInGameThread())
827   Если (!GIsCriticalError)
829     Вызывает GLog->FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions::Async)
831   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
832     Объявляет — TGuardValue<TAtomic<bool>, bool> GuardMainThreadBlockedOnRenderThread(GMainThreadBlockedOnRenderThread,true);
835   Вызывает FPlatformApplicationMisc::PumpMessages(false)
```

<a id="sym-1521265"></a>

## IsRenderingThreadHealthy

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 839 · function

```
bool IsRenderingThreadHealthy()
```

AST · строки 839–842

```
841 Возвращает GIsRenderingThreadHealthy
```

<a id="sym-1521266"></a>

## StartRenderCommandFenceBundler

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 873 · function

```
void StartRenderCommandFenceBundler()
```

AST · строки 873–898

```
875 Если (!GIsThreadedRendering || !GRenderCommandFenceBundling)
877   Завершает вызов без значения
880 Вызывает check(IsInGameThread())
881 Вызывает check(!GRenderCommandFenceBundlerState.Event.IsSet() == !GRenderCommandFenceBundlerState.RecursionDepth)
883 Операция — ++GRenderCommandFenceBundlerState.RecursionDepth
885 Если (GRenderCommandFenceBundlerState.RecursionDepth > 1)
887   Завершает вызов без значения
890 Вызывает GRenderCommandFenceBundlerState.Event.Emplace(TEXT("RenderCommandFenceBundlerEvent"))
893 Записывает в GRenderCommandFenceBundlerState.RenderCommandPipeBits значение UE::RenderCommandPipe::StopRecording()
895 Вызывает StartBatchedRelease()
897 Вызывает UE_RENDER_COMMAND_BEGIN_REGION(UE_RENDER_COMMAND_FENCE_BUNDLER_REGION)
```

<a id="sym-1521267"></a>

## FlushRenderCommandFenceBundler

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 900 · function

```
void FlushRenderCommandFenceBundler()
```

AST · строки 900–916

```
902 Если (GRenderCommandFenceBundlerState.Event)
904   Вызывает EndBatchedRelease()
906   Вызывает ENQUEUE_RENDER_COMMAND(InsertFence)( [CompletionEvent = MoveTemp(*GRenderCommandFenceBundlerState.Event)](FRHICommandListBase&) mutable { CompletionEvent.Trigger(); })
912   Вызывает GRenderCommandFenceBundlerState.Event.Emplace(TEXT("RenderCommandFenceBundlerEvent"))
914   Вызывает StartBatchedRelease()
```

<a id="sym-1521268"></a>

## FlushRenderCommandFenceBundler::__anon0dfbc2e10e02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 908 · function

```
FlushRenderCommandFenceBundler::__anon0dfbc2e10e02(FRHICommandListBase&)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [CompletionEvent = MoveTemp(*GRenderCommandFenceBundlerState.Event)]
909 Вызывает CompletionEvent.Trigger()
```

<a id="sym-1521269"></a>

## StopRenderCommandFenceBundler

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 918 · function

```
void StopRenderCommandFenceBundler()
```

AST · строки 918–953

```
920 Если (!GIsThreadedRendering || !GRenderCommandFenceBundlerState.Event)
922   Завершает вызов без значения
925 Объявляет — TOptional<UE::Tasks::FTaskEvent>& CompletionEvent = GRenderCommandFenceBundlerState.Event;
927 Вызывает check(CompletionEvent)
928 Вызывает check(!CompletionEvent->IsCompleted())
929 Вызывает check(GRenderCommandFenceBundlerState.RecursionDepth > 0)
931 Операция — --GRenderCommandFenceBundlerState.RecursionDepth
933 Если (GRenderCommandFenceBundlerState.RecursionDepth > 0)
935   Завершает вызов без значения
938 Вызывает UE_RENDER_COMMAND_END_REGION(UE_RENDER_COMMAND_FENCE_BUNDLER_REGION)
940 Вызывает EndBatchedRelease()
942 Вызывает ENQUEUE_RENDER_COMMAND(InsertFence)( [CompletionEvent = MoveTemp(*CompletionEvent)](FRHICommandListBase&) mutable { CompletionEvent.Trigger(); })
948 Вызывает CompletionEvent.Reset()
951 Вызывает UE::RenderCommandPipe::StartRecording(GRenderCommandFenceBundlerState.RenderCommandPipeBits)
952 Вызывает GRenderCommandFenceBundlerState.RenderCommandPipeBits.Empty()
```

<a id="sym-1521270"></a>

## StopRenderCommandFenceBundler::__anon0dfbc2e10f02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 944 · function

```
StopRenderCommandFenceBundler::__anon0dfbc2e10f02(FRHICommandListBase&)
```

Лямбда AST · строки 944–946

```
943 Захват лямбды — [CompletionEvent = MoveTemp(*CompletionEvent)]
945 Вызывает CompletionEvent.Trigger()
```

<a id="sym-1521271"></a>

## SuspendRenderThreadTimeout

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 957 · function

```
void SuspendRenderThreadTimeout()
```

AST · строки 957–960

```
959 Операция — ++GTimeoutSuspendCount
```

<a id="sym-1521272"></a>

## ResumeRenderThreadTimeout

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 962 · function

```
void ResumeRenderThreadTimeout()
```

AST · строки 962–967

```
964 Операция — --GTimeoutSuspendCount
966 Вызывает check(GTimeoutSuspendCount >= 0)
```

<a id="sym-1521273"></a>

## IsRenderThreadTimeoutSuspended

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 969 · function

```
bool IsRenderThreadTimeoutSuspended()
```

Результат определяет оператор > для левого операнда GTimeoutSuspendCount и правого операнда 0.

AST · строки 969–972

```
971 Возвращает GTimeoutSuspendCount > 0
```

<a id="sym-1521274"></a>

## FRenderCommandFence::FRenderCommandFence

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 974 · prototype

```
FRenderCommandFence::FRenderCommandFence()
```

Явное объявление · строки 974–974

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521275"></a>

## FRenderCommandFence::~FRenderCommandFence

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 975 · prototype

```
FRenderCommandFence::~FRenderCommandFence()
```

Явное объявление · строки 975–975

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521276"></a>

## FRenderCommandFence::BeginFence

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 977 · function

```
void FRenderCommandFence::BeginFence(ESyncDepth SyncDepth)
```

AST · строки 977–1051

```
979 Если (!GIsThreadedRendering)
981   Завершает вызов без значения
984 Вызывает check(IsInGameThread())
986 Если (GRenderCommandFenceBundlerState.Event && SyncDepth == ESyncDepth::RenderThread)
992   Записывает в CompletionTask значение *GRenderCommandFenceBundlerState.Event
993   Завершает вызов без значения
996 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderCommandFence::BeginFence)
997 Объявляет — UE::Tasks::FTaskEvent Event{ UE_SOURCE_LOCATION };
999 Если (GRenderCommandFenceBundlerState.Event)
1003   Вызывает Event.AddPrerequisites(*GRenderCommandFenceBundlerState.Event)
1004   Вызывает FlushRenderCommandFenceBundler()
1007 Если (GRenderCommandPipeMode == ERenderCommandPipeMode::All)
1009   Перебор — for (FRenderCommandPipe* Pipe : UE::RenderCommandPipe::GetPipes())
1012     Если (Pipe->IsRecording() && !Pipe->IsEmpty())
1014       Объявляет — UE::Tasks::FTaskEvent PipeEvent { UE_SOURCE_LOCATION };
1015       Вызывает Event.AddPrerequisites(PipeEvent)
1017       Вызывает ENQUEUE_RENDER_COMMAND(BeginFence)(Pipe, [PipeEvent = MoveTemp(PipeEvent)](FRHICommandList&) mutable { PipeEvent.Trigger(); })
1025 Вызывает ENQUEUE_RENDER_COMMAND(BeginFence)([Event, SyncDepth](FRHICommandListImmediate& RHICmdList) mutable { if (SyncDepth == ESyncDepth::Swapchain) { UE::Tasks::FTaskEvent SwapchainEvent{ UE_SOURCE_LOCATION }; Event.AddPrerequisites(SwapchainEvent); RHICmdList.EnqueueLambda([SyncDepth, SwapchainEvent](FRHICommandListImmediate&) mutable { // This command runs *after* a present has happened, so the counter has already been incremented. // Subtracting 1 gives us the index of the frame that has *just* been presented. RHITriggerTaskEventOnFlip(GRHIPresentCounter - 1, SwapchainEvent); }); RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread); } else if (SyncDepth == ESyncDepth::RHIThread) { Event.AddPrerequisites(GRHICommandList.Submit({}, ERHISubmitFlags::SubmitToGPU)); } TRACE_CPUPROFILER_EVENT_SCOPE(SyncTrigger_RenderThread); Event.Trigger(); })
1050 Записывает в CompletionTask значение MoveTemp(Event)
```

<a id="sym-1521277"></a>

## FRenderCommandFence::BeginFence::__anon0dfbc2e11002

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1018 · function

```
FRenderCommandFence::BeginFence::__anon0dfbc2e11002(FRHICommandList&)
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [PipeEvent = MoveTemp(PipeEvent)]
1019 Вызывает PipeEvent.Trigger()
```

<a id="sym-1521278"></a>

## FRenderCommandFence::BeginFence::__anon0dfbc2e11102

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1026 · function

```
FRenderCommandFence::BeginFence::__anon0dfbc2e11102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1026–1048

```
1025 Захват лямбды — [Event, SyncDepth]
1027 Если (SyncDepth == ESyncDepth::Swapchain)
1029   Объявляет — UE::Tasks::FTaskEvent SwapchainEvent{ UE_SOURCE_LOCATION };
1030   Вызывает Event.AddPrerequisites(SwapchainEvent)
1032   Вызывает RHICmdList.EnqueueLambda([SyncDepth, SwapchainEvent](FRHICommandListImmediate&) mutable { // This command runs *after* a present has happened, so the counter has already been incremented. // Subtracting 1 gives us the index of the frame that has *just* been presented. RHITriggerTaskEventOnFlip(GRHIPresentCounter - 1, SwapchainEvent); })
1039   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1041 Иначе
1041   Если (SyncDepth == ESyncDepth::RHIThread)
1043     Вызывает Event.AddPrerequisites(GRHICommandList.Submit({}, ERHISubmitFlags::SubmitToGPU))
1046 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SyncTrigger_RenderThread)
1047 Вызывает Event.Trigger()
```

<a id="sym-1521279"></a>

## FRenderCommandFence::BeginFence::__anon0dfbc2e11102::__anon0dfbc2e11202

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1033 · function

```
FRenderCommandFence::BeginFence::__anon0dfbc2e11102::__anon0dfbc2e11202(FRHICommandListImmediate&)
```

Лямбда AST · строки 1033–1037

```
1032 Захват лямбды — [SyncDepth, SwapchainEvent]
1036 Вызывает RHITriggerTaskEventOnFlip(GRHIPresentCounter - 1, SwapchainEvent)
```

<a id="sym-1521280"></a>

## FRenderCommandFence::IsFenceComplete

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1053 · function

```
bool FRenderCommandFence::IsFenceComplete() const
```

AST · строки 1053–1067

```
1055 Если (!GIsThreadedRendering)
1057   Возвращает true
1059 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
1060 Вызывает CheckRenderingThreadHealth()
1061 Если (CompletionTask.IsCompleted())
1063   Записывает в CompletionTask значение {}
1064   Возвращает true
1066 Возвращает false
```

<a id="sym-1521281"></a>

## HandleRenderTaskHang

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1096 · function

```
void HandleRenderTaskHang(uint32 ThreadThatHung,double HangDuration)
```

AST · строки 1096–1153

```
1099 Объявляет — FString ThreadName = FThreadManager::GetThreadName(ThreadThatHung);
1100 Если (ThreadName.IsEmpty())
1102   Записывает в ThreadName значение FString::Printf(TEXT("unknown thread (%u)"), ThreadThatHung)
1105 Ветка препроцессора — #if !PLATFORM_WINDOWS || (PLATFORM_USE_MINIMAL_HANG_DETECTION && 1)
1106   Вызывает UE_LOGF(LogRendererCore, Fatal, "GameThread timed out waiting for %ls after %.02f secs", *ThreadName, HangDuration)
1107   Ветка препроцессора — #else
1109     Объявляет — static const int32 MaxStackFrames = 100;
1110     Объявляет — uint64 StackFrames[MaxStackFrames];
1111     Объявляет — int32 NumStackFrames = FPlatformStackWalk::CaptureThreadStackBackTrace(ThreadThatHung, StackFrames, MaxStackFrames);
1114     Объявляет — TArray<FString> StackLines;
1115     Цикл — for (int32 Idx = 0; Idx < NumStackFrames; Idx++)
1117       Объявляет — ANSICHAR Buffer[1024];
1118       Записывает в Buffer[0] значение '\0'
1119       Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Idx, StackFrames[Idx], Buffer, sizeof(Buffer))
1120       Вызывает StackLines.Add(Buffer)
1124     Объявляет — FString StackTrimmed;
1125     Вызывает UE_LOGF(LogRendererCore, Error, "GameThread timed out waiting for %ls after %.02f seconds:", *ThreadName, HangDuration)
1126     Цикл — for (int32 Idx = 0; Idx < StackLines.Num(); Idx++)
1128       Вызывает UE_LOGF(LogRendererCore, Error, "  %ls", *StackLines[Idx])
1129       Если (StackTrimmed.Len() < 512)
1131         Обновляет StackTrimmed операцией += с TEXT("  ")
1132         Обновляет StackTrimmed операцией += с StackLines[Idx]
1133         Обновляет StackTrimmed операцией += с LINE_TERMINATOR
1137     Объявляет — const FString ErrorMessage = FString::Printf(TEXT("GameThread timed out waiting for %s after %.02f seconds:%s%s%sCheck log for full callstack."), *ThreadName, HangDuration, LINE_TERMINATOR, *StackTrimmed, LINE_TERMINATOR);
1140     Вызывает GLog->Panic()
1141     Вызывает FCoreDelegates::OnHandleSystemHang.Broadcast()
1142     Вызывает ReportHang(*ErrorMessage, StackFrames, NumStackFrames, ThreadThatHung)
1143     Если (FApp::CanEverRender())
1145       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("MessageDialog", "ReportHangError_Body", "The application has hung and will now close. We apologize for the inconvenience.").ToString(), *NSLOCTEXT("MessageDialog", "ReportHangError_Title", "Application Hang Detected").ToString())
1150     Записывает в GIsCriticalError значение true
1151     Вызывает FPlatformMisc::RequestExit(true, TEXT("GameThreadWaitForTask"))
```

<a id="sym-1521282"></a>

## GameThreadWaitForTask

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1158 · function

```
void GameThreadWaitForTask(const UE::Tasks::FTask & Task,bool bEmptyGameThreadTasks=false)
```

AST с фрагментами · строки 1158–1255

```
1160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GameThreadWaitForTask)
1161 Вызывает SCOPE_TIME_GUARD(TEXT("GameThreadWaitForTask"))
1163 Вызывает check(IsInGameThread())
1164 Вызывает check(Task.IsValid())
1166 Если (!Task.IsCompleted())
1168   Вызывает SCOPE_CYCLE_COUNTER(STAT_GameIdleTime)
1170   Объявляет — static int32 NumRecursiveCalls = 0;
1174   Операция — NumRecursiveCalls++
1175   Если (NumRecursiveCalls > 1)
1177     Вызывает UE_LOGF(LogRendererCore,Warning,"FlushRenderingCommands called recursively! %d calls on the stack.", NumRecursiveCalls)
1179   Если (NumRecursiveCalls > 1 || FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread))
1181     Записывает в bEmptyGameThreadTasks значение false
1188   Объявляет — bool bDone;
1189   Объявляет — uint32 WaitTime = FMath::Clamp<uint32>(GTimeToBlockOnRenderFence, 0, 33);
1192   Объявляет — FThreadHeartBeatClock RenderThreadTimeoutClock((4 * WaitTime) / 1000.0);
1193   Объявляет — const double StartTime = RenderThreadTimeoutClock.Seconds();
1194   Объявляет — const double EndTime = StartTime + (GTimeoutForBlockOnRenderFence / 1000.0);
1196   Объявляет — bool bRenderThreadEnsured = FDebug::IsEnsuring();
1198   Объявляет — static bool bDisabled = FParse::Param(FCommandLine::Get(), TEXT("nothreadtimeout"));
1204   Объявляет — FSharedEventRef CompletionEvent;
1206   Вызывает UE::Tasks::Launch( TEXT("Waiting Task (FrameSync)"), [CompletionEvent] { CompletionEvent->Trigger(); }, Task, LowLevelTasks::ETaskPriority::Default, UE::Tasks::EExtendedTaskPriority::Inline, UE::Tasks::ETaskFlags::None )
1215   Тело цикла — do
1217     Вызывает CheckRenderingThreadHealth()
1218     Если (bEmptyGameThreadTasks)
1221       Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
1223     Записывает в bDone значение CompletionEvent->Wait(FTimespan::FromMilliseconds(WaitTime))
1225     Вызывает RenderThreadTimeoutClock.Tick()
1227     Объявляет — const bool bOverdue = RenderThreadTimeoutClock.Seconds() >= EndTime && FThreadHeartBeat::Get().IsBeating();
1230     Обновляет bRenderThreadEnsured операцией |= с FDebug::IsEnsuring()
1232     Ветка препроцессора — #if !WITH_EDITOR
1233       Ветка препроцессора — #if !PLATFORM_IOS && !PLATFORM_MAC // @todo Metal: Timeout isn't long enough...
1235         Если (!bDone && !bRenderThreadEnsured)
1237           Если (bOverdue && !bDisabled && !IsRenderThreadTimeoutSuspended() && !FPlatformMisc::IsDebuggerPresent())
1239             Объявляет — double HangDuration = RenderThreadTimeoutClock.Seconds() - StartTime;
1241             Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS uint32 ThreadThatHung = GRenderThreadId;
1243             Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS HandleRenderTaskHang(ThreadThatHung, HangDuration);
1215   Условие продолжения — (!bDone)
1252   Операция — NumRecursiveCalls--
```

<a id="sym-1521283"></a>

## GameThreadWaitForTask::__anon0dfbc2e11302

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1208 · function

```
GameThreadWaitForTask::__anon0dfbc2e11302
```

Лямбда AST · строки 1208–1208

```
1208 Захват лямбды — [CompletionEvent]
1208 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1521284"></a>

## FRenderCommandFence::Wait

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1260 · function

```
void FRenderCommandFence::Wait(bool bProcessGameThreadTasks) const
```

AST · строки 1260–1269

```
1262 Если (!IsFenceComplete())
1264   Объявляет — FRenderCommandList::FFlushScope FlushScope;
1265   Вызывает FlushRenderCommandFenceBundler()
1266   Вызывает GameThreadWaitForTask(CompletionTask, bProcessGameThreadTasks)
1267   Записывает в CompletionTask значение {}
```

<a id="sym-1521285"></a>

## FlushRenderingCommands

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1274 · function

```
void FlushRenderingCommands()
```

AST · строки 1274–1316

```
1276 Если (!GIsRHIInitialized)
1278   Завершает вызов без значения
1281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushRenderingCommands)
1282 Объявляет — FRenderCommandList::FFlushScope FlushScope;
1283 Вызывает FCoreRenderDelegates::OnFlushRenderingCommandsStart.Broadcast()
1284 Объявляет — FSuspendRenderingTickables SuspendRenderingTickables;
1288 Если (!GIsThreadedRendering && !FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread) && !FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread_Local))
1292   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
1293   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread_Local)
1296 Вызывает UE::RenderCommandPipe::StopRecording()
1298 Вызывает ENQUEUE_RENDER_COMMAND(FlushPendingDeleteRHIResourcesCmd)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); //double flush to flush out the deferred deletions queued into the ImmediateCmdList RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
1306 Объявляет — FPendingCleanupObjects* PendingCleanupObjects = GetPendingCleanupObjects();
1310 Вызывает FFrameEndSync::Sync(FFrameEndSync::EFlushMode::Threads)
1313 Операция — delete PendingCleanupObjects
1315 Вызывает FCoreRenderDelegates::OnFlushRenderingCommandsEnd.Broadcast()
```

<a id="sym-1521286"></a>

## FlushRenderingCommands::__anon0dfbc2e11402

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1299 · function

```
FlushRenderingCommands::__anon0dfbc2e11402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1299–1303

```
1298 Захват лямбды — []
1300 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
1302 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1521287"></a>

## GetImmediateCommandList_ForRenderCommand

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1318 · function

```
FRHICommandListImmediate & GetImmediateCommandList_ForRenderCommand()
```

Возвращает результат FRHICommandListExecutor::GetImmediateCommandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1318–1321

```
1320 Возвращает FRHICommandListExecutor::GetImmediateCommandList()
```

<a id="sym-1521288"></a>

## FPendingCleanupObjects::FPendingCleanupObjects

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1338 · function

```
FPendingCleanupObjects::FPendingCleanupObjects()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR || IS_PROGRAM
```

AST · строки 1338–1345

```
1340 Вызывает check(IsInGameThread())
1342 Объявляет — FScopeLock Lock(&PendingCleanupObjectsListLock);
1343 Вызывает Exchange(CleanupArray, PendingCleanupObjectsList)
```

<a id="sym-1521289"></a>

## FPendingCleanupObjects::~FPendingCleanupObjects

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1347 · function

```
FPendingCleanupObjects::~FPendingCleanupObjects()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR || IS_PROGRAM
```

AST · строки 1347–1367

```
1349 Если (CleanupArray.Num())
1351   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPendingCleanupObjects_Destruct)
1353   Объявляет — const bool bBatchingEnabled = bEnablePendingCleanupObjectsCommandBatching;
1354   Если (bBatchingEnabled)
1356     Вызывает StartRenderCommandFenceBundler()
1358   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < CleanupArray.Num(); ObjectIndex++)
1360     Операция — delete CleanupArray[ObjectIndex]
1362   Если (bBatchingEnabled)
1364     Вызывает StopRenderCommandFenceBundler()
```

<a id="sym-1521290"></a>

## BeginCleanup

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1369 · function

```
void BeginCleanup(FDeferredCleanupInterface * CleanupObject)
```

AST · строки 1369–1375

```
1372 Объявляет — FScopeLock Lock(&PendingCleanupObjectsListLock);
1373 Вызывает PendingCleanupObjectsList.Add(CleanupObject)
```

<a id="sym-1521291"></a>

## FPendingCleanupObjects::FPendingCleanupObjects

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1382 · function

```
FPendingCleanupObjects::FPendingCleanupObjects()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR || IS_PROGRAM → #else
```

AST · строки 1382–1386

```
1384 Вызывает check(IsInGameThread())
1385 Вызывает PendingCleanupObjectsList.PopAll(CleanupArray)
```

<a id="sym-1521292"></a>

## FPendingCleanupObjects::~FPendingCleanupObjects

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1388 · function

```
FPendingCleanupObjects::~FPendingCleanupObjects()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR || IS_PROGRAM → #else
```

AST · строки 1388–1408

```
1390 Если (CleanupArray.Num())
1392   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPendingCleanupObjects_Destruct)
1394   Объявляет — const bool bBatchingEnabled = bEnablePendingCleanupObjectsCommandBatching;
1395   Если (bBatchingEnabled)
1397     Вызывает StartRenderCommandFenceBundler()
1399   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < CleanupArray.Num(); ObjectIndex++)
1401     Операция — delete CleanupArray[ObjectIndex]
1403   Если (bBatchingEnabled)
1405     Вызывает StopRenderCommandFenceBundler()
```

<a id="sym-1521293"></a>

## BeginCleanup

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1410 · function

```
void BeginCleanup(FDeferredCleanupInterface * CleanupObject)
```

Передаёт управление PendingCleanupObjectsList.Push с аргументами CleanupObject. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1413

```
1412 Вызывает PendingCleanupObjectsList.Push(CleanupObject)
```

<a id="sym-1521294"></a>

## GetPendingCleanupObjects

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1417 · function

```
FPendingCleanupObjects * GetPendingCleanupObjects()
```

AST · строки 1417–1420

```
1419 Возвращает new FPendingCleanupObjects
```

<a id="sym-1521295"></a>

## HandleRHIThreadEnableChanged

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1422 · function

```
void HandleRHIThreadEnableChanged(const TArray<FString> & Args)
```

AST с фрагментами · строки 1422–1446

```
1424 Вызывает check(IsInGameThread())
1425 Выбор ветви — switch (Args.Num() == 1 ? FCString::Atoi(*Args[0]) : -1)
1427   Ветка 0
1428     Записывает в GPendingRHIThreadMode значение ERHIThreadMode::None
1429     Вызывает UE_LOGF(LogConsoleResponse, Display, "RHI thread will be disabled.")
1432   Ветка 1
1433     Записывает в GPendingRHIThreadMode значение ERHIThreadMode::DedicatedThread
1434     Вызывает UE_LOGF(LogConsoleResponse, Display, "RHI thread will be enabled (dedicated thread).")
1437   Ветка 2
1438     Записывает в GPendingRHIThreadMode значение ERHIThreadMode::Tasks
1439     Вызывает UE_LOGF(LogConsoleResponse, Display, "RHI thread will be enabled (task threads).")
1442   Ветка default
1443     Вызывает UE_LOGF(LogConsoleResponse, Display, "Usage: r.RHIThread.Enable 0=off,  1=dedicated thread,  2=task threads; Currently %d", IsRunningRHIInSeparateThread() ? (IsRunningRHIInDedicatedThread() ? 1 : 2) : 0)
1444     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1521296"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1459 · function

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FRenderCommandFunctionVariant && Function,const FRenderCommandTag & Tag)
```

AST · строки 1459–1462

```
1461 Возвращает Enqueue(AllocNoDestruct<FExecuteFunctionCommand>(MoveTemp(Function), Tag))
```

<a id="sym-1521297"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1464 · function

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FCommandList * CommandList)
```

AST · строки 1464–1467

```
1466 Возвращает Enqueue(AllocNoDestruct<FExecuteCommandListCommand>(CommandList))
```

<a id="sym-1521298"></a>

## UE::RenderCommandPipe::FCommandList::Enqueue

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1469 · function

```
bool UE::RenderCommandPipe::FCommandList::Enqueue(FCommand * Command)
```

AST · строки 1469–1487

```
1471 Ветка препроцессора — #if DO_CHECK
1472   Вызывает check(!bClosed)
1475 Объявляет — bool bWasEmpty = IsEmpty();
1476 Если (bWasEmpty)
1478   Записывает в Commands.Head значение Commands.Tail = Command
1480 Иначе
1482   Записывает в Commands.Tail->Next значение Command
1483   Записывает в Commands.Tail значение Command
1485 Операция — Commands.Num++
1486 Возвращает bWasEmpty
```

<a id="sym-1521299"></a>

## UE::RenderCommandPipe::FCommandList::Release

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1489 · function

```
void UE::RenderCommandPipe::FCommandList::Release()
```

AST · строки 1489–1501

```
1491 Если (!IsEmpty())
1493   Вызывает ensureMsgf(false, TEXT("UE::RenderCommandPipe::FCommandList was released without consuming commands. You must call ConsumeCommands first."))
1495   Цикл — for (FCommand* Command = Commands.Head; Command; Command = Command->Next)
1497     Вызывает Command->~FCommand()
1500 Записывает в Commands значение {}
```

<a id="sym-1521300"></a>

## ExecuteCommand_NoMarker

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1507 · function

```
void ExecuteCommand_NoMarker(FRHICommandList * RHICmdList,const FRenderCommandFunctionVariant & Function)
```

AST · строки 1507–1525

```
1509 Выбор ветви — switch (Function.GetIndex())
1511   Ветка FRenderCommandFunctionVariant::IndexOfType<TUniqueFunction<void(FRHICommandListImmediate&)>>()
1512     Вызывает Function.Get<TUniqueFunction<void(FRHICommandListImmediate&)>>()(RHICmdList->GetAsImmediate())
1513     Выходит из ближайшего цикла или switch — break;
1515   Ветка FRenderCommandFunctionVariant::IndexOfType<TUniqueFunction<void(FRHICommandList&)>>()
1516     Вызывает Function.Get<TUniqueFunction<void(FRHICommandList&)>>()(*RHICmdList)
1517     Выходит из ближайшего цикла или switch — break;
1519   Ветка FRenderCommandFunctionVariant::IndexOfType<TUniqueFunction<void()>>()
1520     Вызывает Function.Get<TUniqueFunction<void()>>()()
1521     Выходит из ближайшего цикла или switch — break;
1523   Ветка default
1523     Вызывает checkNoEntry()
```

<a id="sym-1521301"></a>

## ExecuteCommand

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1527 · function

```
void ExecuteCommand(FRHICommandList * RHICmdList,const FRenderCommandFunctionVariant & Function,const FRenderCommandTag & Tag)
```

AST · строки 1527–1539

```
1529 Если (Tag.GetStatId().IsValidStat())
1531   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_USE_ON_CHANNEL(Tag.GetSpecId(), Tag.GetName(), EventScope, RenderCommandsChannel, !GCycleStatsShouldEmitNamedEvents)
1532   Объявляет — FScopeCycleCounter Scope(Tag.GetStatId(), true);
1533   Вызывает ExecuteCommand_NoMarker(RHICmdList, Function)
1535 Иначе
1537   Вызывает ExecuteCommand_NoMarker(RHICmdList, Function)
```

<a id="sym-1521302"></a>

## FRenderCommandList::GetInstanceTLS

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1545 · function

```
FRenderCommandList * FRenderCommandList::GetInstanceTLS()
```

AST · строки 1545–1548

```
1547 Возвращает InstanceTLS
```

<a id="sym-1521303"></a>

## FRenderCommandList::SetInstanceTLS

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1550 · function

```
FRenderCommandList * FRenderCommandList::SetInstanceTLS(FRenderCommandList * CommandList)
```

AST · строки 1550–1555

```
1552 Объявляет — FRenderCommandList* PreviousCommandList = InstanceTLS;
1553 Записывает в InstanceTLS значение CommandList
1554 Возвращает PreviousCommandList
```

<a id="sym-1521304"></a>

## FRenderCommandList::FRecordScope::FRecordScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1559 · function

```
FRenderCommandList::FRecordScope::FRecordScope(FRenderCommandList * InCommandList,EStopRecordingAction InStopAction)
```

Границы Ctags · строки 1559–1573

```
1563 Ветка препроцессора — #if DO_CHECK
1564   Если (CommandList)
1566     Операция — CommandList->NumRecordScopeRefs++
1567     Вызывает checkf(CommandList->NumRecordScopeRefs != 0, TEXT("FRecordScope is either being nested recursively on the same command list or is recording from multiple threads."))
1568     Вызывает check(CommandList->bRecording)
1572 Записывает в PreviousCommandList значение SetInstanceTLS(InCommandList)
```

<a id="sym-1521305"></a>

## FRenderCommandList::FRecordScope::~FRecordScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1575 · function

```
FRenderCommandList::FRecordScope::~FRecordScope()
```

Границы Ctags · строки 1575–1595

```
1577 Вызывает SetInstanceTLS(PreviousCommandList)
1579 Если (CommandList)
1581   Ветка препроцессора — #if DO_CHECK
1582     Операция — CommandList->NumRecordScopeRefs--
1585   Если (StopAction == EStopRecordingAction::Close)
1587     Вызывает CommandList->Close()
1589   Иначе
1589     Если (StopAction == EStopRecordingAction::Submit)
1591       Вызывает CommandList->Close()
1592       Вызывает FRenderCommandDispatcher::Submit(CommandList)
```

<a id="sym-1521306"></a>

## FRenderCommandList::FFlushScope::FFlushScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1597 · function

```
FRenderCommandList::FFlushScope::FFlushScope()
```

Границы Ctags · строки 1597–1605

```
1599 Записывает в CommandList значение SetInstanceTLS(nullptr)
1601 Если (CommandList)
1603   Вызывает CommandList->Flush()
```

<a id="sym-1521307"></a>

## FRenderCommandList::FFlushScope::~FFlushScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1607 · function

```
FRenderCommandList::FFlushScope::~FFlushScope()
```

Границы Ctags · строки 1607–1613

```
1609 Если (CommandList)
1611   Вызывает SetInstanceTLS(CommandList)
```

<a id="sym-1521308"></a>

## FRenderCommandList::FParallelForContext::FParallelForContext

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1617 · function

```
FRenderCommandList::FParallelForContext::FParallelForContext(FRenderCommandList * InRootCommandList,int32 NumTasks,int32 BatchSize,EParallelForFlags Flags)
```

Границы Ctags · строки 1617–1619

```
1619 Пустое тело функции.
```

<a id="sym-1521309"></a>

## FRenderCommandList::FParallelForContext::FParallelForContext

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1621 · function

```
FRenderCommandList::FParallelForContext::FParallelForContext(FRenderCommandList * InRootCommandList,int32 NumContexts)
```

Границы Ctags · строки 1621–1640

```
1624 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderCommandList::FParallelForContext::Init)
1626 Если (!RootCommandList)
1628   Записывает в RootCommandList значение FRenderCommandList::Create(ERenderCommandListFlags::CloseOnSubmit)
1629   Записывает в bSubmitRootCommandList значение true
1632 Вызывает TaskCommandLists.Reserve(NumContexts)
1634 Цикл — for (int32 Index = 0; Index < NumContexts - 1; ++Index)
1636   Вызывает TaskCommandLists.Emplace(FRenderCommandList::Create(ERenderCommandListFlags::CloseOnSubmit))
1639 Вызывает TaskCommandLists.Emplace(RootCommandList)
```

<a id="sym-1521310"></a>

## FRenderCommandList::FParallelForContext::Submit

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1642 · function

```
void FRenderCommandList::FParallelForContext::Submit()
```

Границы Ctags · строки 1642–1661

```
1644 Если (RootCommandList)
1646   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderCommandList::FParallelForContext::Submit)
1648   Цикл — for (int32 Index = 0; Index < TaskCommandLists.Num() - 1; ++Index)
1650     Вызывает FRenderCommandDispatcher::Submit(TaskCommandLists[Index], RootCommandList)
1653   Если (bSubmitRootCommandList)
1655     Вызывает FRenderCommandDispatcher::Submit(RootCommandList)
1658   Записывает в RootCommandList значение nullptr
1659   Вызывает TaskCommandLists.Empty()
```

<a id="sym-1521311"></a>

## FRenderCommandList::FRenderCommandList

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1665 · function

```
FRenderCommandList::FRenderCommandList(ERenderCommandListFlags InFlags,EPageSize PageSize)
```

AST · строки 1665–1674

```
1666 Инициализирует — : Allocator(PageSize) , Flags(InFlags)
1669 Если (!EnumHasAnyFlags(Flags, ERenderCommandListFlags::CloseOnSubmit))
1671   Вызывает DispatchTaskEvent.Emplace(UE_SOURCE_LOCATION)
1672   Вызывает Init()
```

<a id="sym-1521312"></a>

## FRenderCommandList::~FRenderCommandList

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1676 · function

```
FRenderCommandList::~FRenderCommandList()
```

AST · строки 1676–1691

```
1678 Объявляет — FRenderCommandList* Child = Children.Head;
1679 Цикл с условием — while (Child)
1681   Объявляет — FRenderCommandList* NextChild = Child->NextSibling;
1682   Операция — delete Child
1683   Записывает в Child значение NextChild
1685 Записывает в Children значение {}
1687 Если (DispatchTaskEvent)
1689   Вызывает DispatchTaskEvent->Trigger()
```

<a id="sym-1521313"></a>

## FRenderCommandList::Flush

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1693 · function

```
void FRenderCommandList::Flush()
```

AST · строки 1693–1711

```
1695 Если (bSubmitted || !bInitialized || !EnumHasAnyFlags(Flags, ERenderCommandListFlags::CloseOnSubmit))
1697   Завершает вызов без значения
1700 Объявляет — FRenderCommandList* FlushCommandList = FRenderCommandList::Create(ERenderCommandListFlags::CloseOnSubmit);
1701 Записывает в FlushCommandList->Allocator значение MoveTemp(Allocator)
1702 Записывает в FlushCommandList->CommandLists значение MoveTemp(CommandLists)
1703 Записывает в FlushCommandList->DispatchTaskEvent значение MoveTemp(DispatchTaskEvent)
1704 Записывает в FlushCommandList->bInitialized значение true
1705 Записывает в FlushCommandList->Children значение Children
1707 Вызывает FRenderCommandDispatcher::Submit(FlushCommandList)
1709 Записывает в bInitialized значение false
1710 Записывает в Children значение {}
```

<a id="sym-1521314"></a>

## FRenderCommandList::Init

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1713 · function

```
void FRenderCommandList::Init()
```

AST · строки 1713–1723

```
1715 Вызывает check(!bInitialized)
1716 Записывает в bInitialized значение true
1717 Объявляет — const int32 NumCommandLists = UE::RenderCommandPipe::GetPipes().Num() + 1;
1718 Вызывает CommandLists.Reserve(NumCommandLists)
1719 Цикл — for (int32 Index = 0; Index < NumCommandLists; ++Index)
1721   Вызывает CommandLists.Emplace(Allocator)
```

<a id="sym-1521315"></a>

## FRenderCommandList::Close

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1725 · function

```
void FRenderCommandList::Close()
```

AST · строки 1725–1743

```
1727 Ветка препроцессора — #if DO_CHECK
1728   Вызывает checkf(NumRecordScopeRefs == 0, TEXT("Close called on command list while FRecordScope is active!"))
1729   Вызывает checkf(bRecording, TEXT("Close has already been called on this command list."))
1732 Записывает в bRecording значение false
1734 Перебор — for (UE::RenderCommandPipe::FCommandList& CommandList : CommandLists)
1736   Вызывает CommandList.Close()
1739 Если (DispatchTaskEvent)
1741   Вызывает DispatchTaskEvent->Trigger()
```

<a id="sym-1521316"></a>

## FRenderCommandList::Submit

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1745 · function

```
void FRenderCommandList::Submit(FRenderCommandList * InParent)
```

AST · строки 1745–1879

```
1747 Объявляет — const bool bCloseOnSubmit = EnumHasAnyFlags(Flags, ERenderCommandListFlags::CloseOnSubmit);
1749 Если (bCloseOnSubmit)
1751   Если (bRecording)
1753     Вызывает Close()
1756   Если (!bInitialized)
1758     Операция — delete this
1759     Завершает вызов без значения
1763 Вызывает checkf(!bSubmitted, TEXT("FRenderCommandList::Submit cannot be called multiple times."))
1764 Записывает в bSubmitted значение true
1766 Записывает в Parent значение InParent
1768 Если (!Parent)
1770   Записывает в Parent значение GetInstanceTLS()
1773 Объявляет — TConstArrayView<FRenderCommandPipe*> Pipes = UE::RenderCommandPipe::GetPipes();
1776 Если (Parent)
1778   Объявляет — bool bSkippedAllLists = true;
1780   Цикл — for (int32 Index = 0; Index < Pipes.Num(); ++Index)
1782     Объявляет — FRenderCommandPipe* Pipe = Pipes[Index];
1783     Объявляет — UE::RenderCommandPipe::FCommandList& CommandList = CommandLists[Index];
1784     Объявляет — const bool bSkipEmptyList = bCloseOnSubmit && CommandList.IsEmpty();
1786     Если (!bSkipEmptyList)
1788       Вызывает Parent->Get(Pipe).Enqueue(&CommandList)
1789       Записывает в bSkippedAllLists значение false
1793   Объявляет — UE::RenderCommandPipe::FCommandList& CommandList = CommandLists.Last();
1794   Объявляет — const bool bSkipEmptyList = bCloseOnSubmit && CommandList.IsEmpty();
1796   Если (!bSkipEmptyList)
1798     Вызывает Parent->GetRenderThread().Enqueue(&CommandList)
1799     Записывает в bSkippedAllLists значение false
1802   Если (bSkippedAllLists)
1804     Операция — delete this
1805     Завершает вызов без значения
1808   Вызывает check(Parent->bInitialized)
1811   Если (Parent->Children.Tail)
1813     Записывает в Parent->Children.Tail->NextSibling значение this
1814     Записывает в Parent->Children.Tail значение this
1816   Иначе
1818     Записывает в Parent->Children.Head значение Parent->Children.Tail = this
1822   Если (DispatchTaskEvent)
1824     Если (!Parent->DispatchTaskEvent)
1826       Вызывает check(!Parent->bSubmitted && Parent->bRecording)
1827       Вызывает Parent->DispatchTaskEvent.Emplace(UE_SOURCE_LOCATION)
1830     Вызывает Parent->DispatchTaskEvent->AddPrerequisites(*DispatchTaskEvent)
1834 Иначе
1837   Объявляет — const int32 MaxNumRefs = CommandLists.Num();
1838   Вызывает NumPipeRefs.fetch_add(MaxNumRefs, std::memory_order_relaxed)
1840   Объявляет — int32 NumEnqueues = 0;
1841   Объявляет — int32 NumPipeEnqueueFailed = 0;
1843   Цикл — for (int32 Index = 0; Index < Pipes.Num(); ++Index)
1845     Объявляет — FRenderCommandPipe* Pipe = Pipes[Index];
1846     Объявляет — UE::RenderCommandPipe::FCommandList& CommandList = CommandLists[Index];
1847     Объявляет — const bool bSkipEmptyList = bCloseOnSubmit && CommandList.IsEmpty();
1849     Если (!bSkipEmptyList)
1851       Если (Pipes[Index]->Enqueue(this))
1853         Операция — NumEnqueues++
1855       Иначе
1857         Если (PipeEnqueueFailedBits.IsEmpty())
1859           Вызывает PipeEnqueueFailedBits.Init(false, Pipes.Num())
1861         Записывает в PipeEnqueueFailedBits[Index] значение true
1862         Операция — NumPipeEnqueueFailed++
1867   Объявляет — UE::RenderCommandPipe::FCommandList& CommandList = CommandLists.Last();
1868   Объявляет — const bool bSkipEmptyList = bCloseOnSubmit && CommandList.IsEmpty();
1870   Если (NumPipeEnqueueFailed > 0 || !bSkipEmptyList)
1872     Вызывает FRenderThreadCommandPipe::Enqueue(this)
1873     Операция — NumEnqueues++
1876   Объявляет — const int32 NumRefsSkipped = MaxNumRefs - NumEnqueues;
1877   Вызывает ReleasePipeRefs(NumRefsSkipped)
```

<a id="sym-1521317"></a>

## DECLARE_RENDER_COMMAND_TAG

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1885 · prototype

```
DECLARE_RENDER_COMMAND_TAG(FRenderCommandTag_ExecuteCommandLists,ExecuteCommandLists)
```

[Одноимённые определения макроса](macros.md#macro-357)

<a id="sym-1521318"></a>

## UE::RenderCommandPipe::GetExecuteCommandListTag

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1889 · function

```
const FRenderCommandTag & UE::RenderCommandPipe::GetExecuteCommandListTag()
```

Границы Ctags · строки 1889–1893

```
1891 Вызывает DECLARE_RENDER_COMMAND_TAG(FTag, ExecuteCommandList)
1892 Возвращает FTag::Get()
```

<a id="sym-1521319"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1896 · function

```
void FRenderThreadCommandPipe::EnqueueAndLaunch(FRenderCommandList * CommandList)
```

AST · строки 1896–1903

```
1898 Вызывает EnqueueAndLaunch([this, CommandList](FRHICommandListImmediate&) { ExecuteCommands(CommandList); }, UE::RenderCommandPipe::GetExecuteCommandListTag())
```

<a id="sym-1521320"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11502

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1899 · function

```
FRenderThreadCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11502(FRHICommandListImmediate&)
```

Лямбда AST · строки 1899–1902

```
1898 Захват лямбды — [this, CommandList]
1900 Вызывает ExecuteCommands(CommandList)
```

<a id="sym-1521321"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1905 · function

```
void FRenderThreadCommandPipe::EnqueueAndLaunch(TUniqueFunction<void (FRHICommandListImmediate &)> && Function,const FRenderCommandTag & Tag)
```

AST · строки 1905–1935

```
1907 Ветка препроцессора — #if WITH_STATE_STREAM
1908   Если (RenderCommandStateStream_AddCommand(Function, Tag))
1909     Завершает вызов без значения
1912 Вызывает Mutex.Lock()
1913 Объявляет — const bool bWasEmpty = Context->CommandList.Enqueue(FRenderCommandFunctionVariant(TInPlaceType<TUniqueFunction<void(FRHICommandListImmediate&)>>(), MoveTemp(Function)), Tag);
1914 Вызывает Mutex.Unlock()
1916 Если (bWasEmpty)
1918   Вызывает TGraphTask<TFunctionGraphTaskImpl<void(), ESubsequentsMode::FireAndForget>>::CreateTask().ConstructAndDispatchWhenReady([this, ContextToConsume = Context] () mutable { Mutex.Lock(); const bool bDeleteAfterExecute = ContextToConsume->bDeleteAfterExecute; FContext ContextToExecute(MoveTemp(*ContextToConsume)); Mutex.Unlock(); ContextToExecute.CommandList.Close(); ExecuteCommands(ContextToExecute.CommandList); if (bDeleteAfterExecute) { delete ContextToConsume; } }, TStatId(), ENamedThreads::GetRenderThread())
```

<a id="sym-1521322"></a>

## FRenderThreadCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11602

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1919 · function

```
FRenderThreadCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11602()
```

Лямбда AST · строки 1919–1933

```
1918 Захват лямбды — [this, ContextToConsume = Context]
1920 Вызывает Mutex.Lock()
1921 Объявляет — const bool bDeleteAfterExecute = ContextToConsume->bDeleteAfterExecute;
1922 Объявляет — FContext ContextToExecute(MoveTemp(*ContextToConsume));
1923 Вызывает Mutex.Unlock()
1925 Вызывает ContextToExecute.CommandList.Close()
1926 Вызывает ExecuteCommands(ContextToExecute.CommandList)
1928 Если (bDeleteAfterExecute)
1930   Операция — delete ContextToConsume
```

<a id="sym-1521323"></a>

## FRenderThreadCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1937 · function

```
void FRenderThreadCommandPipe::ExecuteCommands(UE::RenderCommandPipe::FCommandList & CommandList)
```

AST · строки 1937–1943

```
1939 Вызывает CommandList.ConsumeCommands([&RHICmdList = GetImmediateCommandList_ForRenderCommand()] (FRenderCommandFunctionVariant&& Function, const FRenderCommandTag& Tag) { ExecuteCommand(&RHICmdList, Function, Tag); })
```

<a id="sym-1521324"></a>

## FRenderThreadCommandPipe::ExecuteCommands::__anon0dfbc2e11702

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1940 · function

```
FRenderThreadCommandPipe::ExecuteCommands::__anon0dfbc2e11702(FRenderCommandFunctionVariant&& Function, const FRenderCommandTag& Tag)
```

Лямбда AST · строки 1940–1942

```
1939 Захват лямбды — [&RHICmdList = GetImmediateCommandList_ForRenderCommand()]
1941 Вызывает ExecuteCommand(&RHICmdList, Function, Tag)
```

<a id="sym-1521325"></a>

## FRenderThreadCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1945 · function

```
void FRenderThreadCommandPipe::ExecuteCommands(FRenderCommandList * CommandList)
```

AST · строки 1945–1964

```
1948 Если (const UE::Tasks::FTask* DispatchTask = CommandList->TryGetDispatchTask())
1950   Вызывает DispatchTask->Wait()
1954 Если (!CommandList->PipeEnqueueFailedBits.IsEmpty())
1956   Цикл — for (TConstSetBitIterator<FRenderCommandPipeBitArrayAllocator> BitIt(CommandList->PipeEnqueueFailedBits); BitIt; ++BitIt)
1958     Вызывает ExecuteCommands(CommandList->Get(BitIt.GetIndex()))
1962 Вызывает ExecuteCommands(CommandList->GetRenderThread())
1963 Вызывает CommandList->ReleasePipeRef()
```

<a id="sym-1521326"></a>

## FRenderCommandPipeRegistry::GetGlobalList

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1971 · function

```
TLinkedList<FRenderCommandPipe * > * & FRenderCommandPipeRegistry::GetGlobalList()
```

Границы Ctags · строки 1971–1975

```
1973 Объявляет — static TLinkedList<FRenderCommandPipe*>* GlobalList = nullptr;
1974 Возвращает GlobalList
```

<a id="sym-1521327"></a>

## FRenderCommandPipeRegistry::Initialize

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1977 · function

```
void FRenderCommandPipeRegistry::Initialize()
```

AST · строки 1977–1989

```
1979 Вызывает AllPipes.Reset()
1981 Цикл — for (TLinkedList<FRenderCommandPipe*>::TIterator PipeIt(GetGlobalList()); PipeIt; PipeIt.Next())
1983   Объявляет — FRenderCommandPipe* Pipe = *PipeIt;
1984   Вызывает Pipe->SetEnabled(Pipe->ConsoleVariable->GetBool())
1985   Записывает в Pipe->Index значение AllPipes.Num()
1987   Вызывает AllPipes.Emplace(*PipeIt)
```

<a id="sym-1521328"></a>

## FRenderCommandPipeRegistry::StartRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 1991 · function

```
void FRenderCommandPipeRegistry::StartRecording()
```

AST · строки 1991–2001

```
1993 Если (GRenderCommandPipeMode != ERenderCommandPipeMode::All || !GIsThreadedRendering)
1995   Завершает вызов без значения
1998 Объявляет — FRenderCommandPipeBitArray PipeBits;
1999 Вызывает PipeBits.Init(true, AllPipes.Num())
2000 Вызывает StartRecording(PipeBits)
```

<a id="sym-1521329"></a>

## FRenderCommandPipeRegistry::StartRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2003 · function

```
void FRenderCommandPipeRegistry::StartRecording(const FRenderCommandPipeBitArray & PipeBits)
```

AST · строки 2003–2070

```
2005 Если (GRenderCommandPipeMode != ERenderCommandPipeMode::All || !GIsThreadedRendering || PipeBits.IsEmpty())
2007   Завершает вызов без значения
2010 Вызывает SCOPED_NAMED_EVENT(FRenderCommandPipe_StartRecording, FColor::Magenta)
2012 Вызывает check(PipeBits.Num() == AllPipes.Num())
2014 Объявляет — UE::TScopeLock Lock(Mutex);
2016 Объявляет — bool bAnyPipesToStartRecording = false;
2018 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt)
2020   Объявляет — FRenderCommandPipe* Pipe = AllPipes[BitIt.GetIndex()];
2022   Если (Pipe->bEnabled && !Pipe->bRecording)
2024     Записывает в bAnyPipesToStartRecording значение true
2025     Выходит из ближайшего цикла или switch — break;
2029 Если (!bAnyPipesToStartRecording)
2031   Завершает вызов без значения
2034 Вызывает UE_RENDER_COMMAND_BEGIN_REGION(UE_RENDER_COMMAND_PIPE_RECORD_REGION)
2036 Объявляет — UE::Tasks::FTaskEvent TaskEvent{ UE_SOURCE_LOCATION };
2037 Объявляет — int32 NumPipesToStartRecording = 0;
2039 Объявляет — FRenderCommandPipeBitArray PipesToStartRecordingBits;
2040 Вызывает PipesToStartRecordingBits.Init(false, PipeBits.Num())
2042 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt)
2044   Объявляет — FRenderCommandPipe* Pipe = AllPipes[BitIt.GetIndex()];
2046   Если (Pipe->bEnabled && !Pipe->bRecording)
2048     Записывает в Pipe->bRecording значение true
2049     Операция — NumPipesToStartRecording++
2050     Записывает в PipesToStartRecordingBits[BitIt.GetIndex()] значение true
2052     Объявляет — UE::TScopeLock PipeLock(Pipe->Mutex);
2053     Записывает в Pipe->RecordTask значение TaskEvent
2057 Обновляет NumPipesRecording операцией += с NumPipesToStartRecording
2059 Вызывает ENQUEUE_RENDER_COMMAND(RenderCommandPipe_Start)([this, TaskEvent = MoveTemp(TaskEvent), PipesToStartRecordingBits, NumPipesToStartRecording](FRHICommandListImmediate&) mutable { RHIResourceLifetimeAddRef(NumPipesToStartRecording); NumPipesReplaying += NumPipesToStartRecording; TaskEvent.Trigger(); for (FRenderCommandPipeSetBitIterator BitIt(PipesToStartRecordingBits); BitIt; ++BitIt) { AllPipes[BitIt.GetIndex()]->bReplaying = true; } })
```

<a id="sym-1521330"></a>

## FRenderCommandPipeRegistry::StartRecording::__anon0dfbc2e11802

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2060 · function

```
FRenderCommandPipeRegistry::StartRecording::__anon0dfbc2e11802(FRHICommandListImmediate&)
```

Лямбда AST · строки 2060–2069

```
2059 Захват лямбды — [this, TaskEvent = MoveTemp(TaskEvent), PipesToStartRecordingBits, NumPipesToStartRecording]
2061 Вызывает RHIResourceLifetimeAddRef(NumPipesToStartRecording)
2062 Обновляет NumPipesReplaying операцией += с NumPipesToStartRecording
2063 Вызывает TaskEvent.Trigger()
2065 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipesToStartRecordingBits); BitIt; ++BitIt)
2067   Записывает в AllPipes[BitIt.GetIndex()]->bReplaying значение true
```

<a id="sym-1521331"></a>

## FRenderCommandPipeRegistry::StopRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2072 · function

```
FRenderCommandPipeBitArray FRenderCommandPipeRegistry::StopRecording()
```

AST · строки 2072–2093

```
2074 Объявляет — UE::TScopeLock Lock(Mutex);
2075 Если (!NumPipesRecording)
2077   Возвращает {}
2080 Объявляет — FRenderCommandPipeBitArray PipeBits;
2081 Вызывает PipeBits.Init(false, AllPipes.Num())
2083 Цикл — for (int32 PipeIndex = 0; PipeIndex < AllPipes.Num(); ++PipeIndex)
2085   Если (FRenderCommandPipe* Pipe = AllPipes[PipeIndex]; Pipe->bRecording)
2087     Записывает в PipeBits[PipeIndex] значение true
2091 Вызывает StopRecording(PipeBits)
2092 Возвращает PipeBits
```

<a id="sym-1521332"></a>

## FRenderCommandPipeRegistry::StopRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2095 · function

```
FRenderCommandPipeBitArray FRenderCommandPipeRegistry::StopRecording(TConstArrayView<FRenderCommandPipe * > Pipes)
```

AST · строки 2095–2128

```
2097 Если (Pipes.IsEmpty())
2099   Возвращает {}
2102 Объявляет — UE::TScopeLock Lock(Mutex);
2103 Если (!NumPipesRecording)
2105   Возвращает {}
2108 Объявляет — bool bAnyPipesToStopRecording = false;
2109 Объявляет — FRenderCommandPipeBitArray PipeBits;
2110 Вызывает PipeBits.Init(false, AllPipes.Num())
2112 Перебор — for (FRenderCommandPipe* Pipe : Pipes)
2114   Если (Pipe->bRecording)
2116     Записывает в PipeBits[Pipe->Index] значение true
2117     Записывает в bAnyPipesToStopRecording значение true
2121 Если (!bAnyPipesToStopRecording)
2123   Возвращает {}
2126 Вызывает StopRecording(PipeBits)
2127 Возвращает PipeBits
```

<a id="sym-1521333"></a>

## FRenderCommandPipeRegistry::GetPipes

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2130 · function

```
TConstArrayView<FRenderCommandPipe * > FRenderCommandPipeRegistry::GetPipes() const
```

AST · строки 2130–2133

```
2132 Возвращает AllPipes
```

<a id="sym-1521334"></a>

## FRenderCommandPipeRegistry::IsRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2135 · function

```
bool FRenderCommandPipeRegistry::IsRecording() const
```

AST · строки 2135–2141

```
2137 Вызывает ensureMsgf(!FTaskTagScope::IsCurrentTag(ETaskTag::EParallelRenderingThread) && !FTaskTagScope::IsCurrentTag(ETaskTag::ERenderingThread), TEXT("IsRecording() is not valid from the render thread timeline."))
2140 Возвращает NumPipesRecording > 0
```

<a id="sym-1521335"></a>

## FRenderCommandPipeRegistry::IsReplaying

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2143 · function

```
bool FRenderCommandPipeRegistry::IsReplaying() const
```

AST · строки 2143–2147

```
2145 Вызывает ensure(IsInParallelRenderingThread())
2146 Возвращает NumPipesReplaying > 0
```

<a id="sym-1521336"></a>

## FRenderCommandPipeRegistry::StopRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2150 · function

```
void FRenderCommandPipeRegistry::StopRecording(const FRenderCommandPipeBitArray & PipeBits)
```

AST · строки 2150–2209

```
2152 Вызывает SCOPED_NAMED_EVENT(FRenderCommandPipe_StopRecording, FColor::Magenta)
2154 Объявляет — UE::Tasks::FTaskEvent TaskEvent{ UE_SOURCE_LOCATION };
2155 Объявляет — uint32 NumPipesToStopRecording = 0;
2157 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt)
2159   Объявляет — FRenderCommandPipe* Pipe = AllPipes[BitIt.GetIndex()];
2160   Вызывает check(Pipe->bRecording)
2161   Записывает в Pipe->bRecording значение false
2162   Операция — NumPipesToStopRecording++
2164   Вызывает Pipe->Mutex.Lock()
2166   Вызывает Pipe->ResetContext()
2167   Вызывает TaskEvent.AddPrerequisites(Pipe->RecordTask)
2168   Записывает в Pipe->RecordTask значение {}
2171 Обновляет NumPipesRecording операцией -= с NumPipesToStopRecording
2172 Вызывает TaskEvent.Trigger()
2174 Вызывает ENQUEUE_RENDER_COMMAND(RenderCommandPipe_Stop)([this, PipeBits, TaskEvent = MoveTemp(TaskEvent), NumPipesToStopRecording](FRHICommandListImmediate& RHICmdList) { TArray<FRHICommandListImmediate::FQueuedCommandList, FConcurrentLinearArrayAllocator> QueuedCommandLists; QueuedCommandLists.Reserve(NumPipesToStopRecording); TaskEvent.Wait(); for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt) { FRenderCommandPipe* Pipe = AllPipes[BitIt.GetIndex()]; if (Pipe->RHICmdList) { Pipe->RHICmdList->FinishRecording(); QueuedCommandLists.Emplace(Pipe->RHICmdList); Pipe->RHICmdList = nullptr; } Pipe->bReplaying = false; } NumPipesReplaying -= NumPipesToStopRecording; RHICmdList.QueueAsyncCommandListSubmit(QueuedCommandLists); RHIResourceLifetimeReleaseRef(RHICmdList, NumPipesToStopRecording); })
2203 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt)
2205   Вызывает AllPipes[BitIt.GetIndex()]->Mutex.Unlock()
2208 Вызывает UE_RENDER_COMMAND_END_REGION(UE_RENDER_COMMAND_PIPE_RECORD_REGION)
```

<a id="sym-1521337"></a>

## FRenderCommandPipeRegistry::StopRecording::__anon0dfbc2e11902

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2175 · function

```
FRenderCommandPipeRegistry::StopRecording::__anon0dfbc2e11902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2175–2198

```
2174 Захват лямбды — [this, PipeBits, TaskEvent = MoveTemp(TaskEvent), NumPipesToStopRecording]
2176 Объявляет — TArray<FRHICommandListImmediate::FQueuedCommandList, FConcurrentLinearArrayAllocator> QueuedCommandLists;
2177 Вызывает QueuedCommandLists.Reserve(NumPipesToStopRecording)
2178 Вызывает TaskEvent.Wait()
2180 Цикл — for (FRenderCommandPipeSetBitIterator BitIt(PipeBits); BitIt; ++BitIt)
2182   Объявляет — FRenderCommandPipe* Pipe = AllPipes[BitIt.GetIndex()];
2184   Если (Pipe->RHICmdList)
2186     Вызывает Pipe->RHICmdList->FinishRecording()
2187     Вызывает QueuedCommandLists.Emplace(Pipe->RHICmdList)
2188     Записывает в Pipe->RHICmdList значение nullptr
2191   Записывает в Pipe->bReplaying значение false
2194 Обновляет NumPipesReplaying операцией -= с NumPipesToStopRecording
2196 Вызывает RHICmdList.QueueAsyncCommandListSubmit(QueuedCommandLists)
2197 Вызывает RHIResourceLifetimeReleaseRef(RHICmdList, NumPipesToStopRecording)
```

<a id="sym-1521338"></a>

## HasBitsSet

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2219 · function

```
bool HasBitsSet(const FRenderCommandPipeBitArray & Bits)
```

AST · строки 2219–2229

```
2221 Цикл — for (FRenderCommandPipeBitArray::FConstWordIterator It(Bits); It; ++It)
2223   Если (It.GetWord() != 0)
2225     Возвращает true
2228 Возвращает false
```

<a id="sym-1521339"></a>

## UE::RenderCommandPipe::Initialize

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2236 · function

```
void UE::RenderCommandPipe::Initialize()
```

Передаёт управление GRenderCommandPipeRegistry.Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2236–2239

```
2238 Вызывает GRenderCommandPipeRegistry.Initialize()
```

<a id="sym-1521340"></a>

## UE::RenderCommandPipe::IsRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2241 · function

```
bool UE::RenderCommandPipe::IsRecording()
```

Возвращает результат GRenderCommandPipeRegistry.IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2241–2244

```
2243 Возвращает GRenderCommandPipeRegistry.IsRecording()
```

<a id="sym-1521341"></a>

## UE::RenderCommandPipe::IsReplaying

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2246 · function

```
bool UE::RenderCommandPipe::IsReplaying()
```

Возвращает результат GRenderCommandPipeRegistry.IsReplaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2246–2249

```
2248 Возвращает GRenderCommandPipeRegistry.IsReplaying()
```

<a id="sym-1521342"></a>

## UE::RenderCommandPipe::IsReplaying

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2251 · function

```
bool UE::RenderCommandPipe::IsReplaying(const FRenderCommandPipe & Pipe)
```

AST · строки 2251–2254

```
2253 Возвращает ReplayingPipe == &Pipe
```

<a id="sym-1521343"></a>

## UE::RenderCommandPipe::StartRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2256 · function

```
void UE::RenderCommandPipe::StartRecording()
```

Передаёт управление GRenderCommandPipeRegistry.StartRecording без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2256–2259

```
2258 Вызывает GRenderCommandPipeRegistry.StartRecording()
```

<a id="sym-1521344"></a>

## UE::RenderCommandPipe::StartRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2261 · function

```
void UE::RenderCommandPipe::StartRecording(const FRenderCommandPipeBitArray & PipeBits)
```

Передаёт управление GRenderCommandPipeRegistry.StartRecording с аргументами PipeBits. Сам вызов записан как отдельная инструкция.

AST · строки 2261–2264

```
2263 Вызывает GRenderCommandPipeRegistry.StartRecording(PipeBits)
```

<a id="sym-1521345"></a>

## UE::RenderCommandPipe::StopRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2266 · function

```
FRenderCommandPipeBitArray UE::RenderCommandPipe::StopRecording()
```

AST · строки 2266–2271

```
2268 Объявляет — FRenderCommandPipeBitArray PipeBits = GRenderCommandPipeRegistry.StopRecording();
2269 Вызывает GetStopRecordingDelegate().Broadcast(PipeBits)
2270 Возвращает PipeBits
```

<a id="sym-1521346"></a>

## UE::RenderCommandPipe::StopRecording

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2273 · function

```
FRenderCommandPipeBitArray UE::RenderCommandPipe::StopRecording(TConstArrayView<FRenderCommandPipe * > Pipes)
```

AST · строки 2273–2278

```
2275 Объявляет — FRenderCommandPipeBitArray PipeBits = GRenderCommandPipeRegistry.StopRecording(Pipes);
2276 Вызывает GetStopRecordingDelegate().Broadcast(PipeBits)
2277 Возвращает PipeBits
```

<a id="sym-1521347"></a>

## UE::RenderCommandPipe::GetPipes

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2280 · function

```
TConstArrayView<FRenderCommandPipe * > UE::RenderCommandPipe::GetPipes()
```

Возвращает результат GRenderCommandPipeRegistry.GetPipes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2283

```
2282 Возвращает GRenderCommandPipeRegistry.GetPipes()
```

<a id="sym-1521348"></a>

## UE::RenderCommandPipe::GetStopRecordingDelegate

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2285 · function

```
FStopRecordingDelegate & UE::RenderCommandPipe::GetStopRecordingDelegate()
```

Границы Ctags · строки 2285–2288

```
2287 Возвращает StopRecordingDelegate
```

<a id="sym-1521349"></a>

## UE::RenderCommandPipe::FSyncScope::FSyncScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2290 · function

```
UE::RenderCommandPipe::FSyncScope::FSyncScope()
```

AST · строки 2290–2300

```
2292 Записывает в PipeBits значение StopRecording()
2294 Ветка препроцессора — #if UE_TRACE_ENABLED
2295   Если (HasBitsSet(PipeBits))
2297     Вызывает UE_RENDER_COMMAND_BEGIN_REGION(UE_RENDER_COMMAND_PIPE_SYNC_REGION)
```

<a id="sym-1521350"></a>

## UE::RenderCommandPipe::FSyncScope::FSyncScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2302 · function

```
UE::RenderCommandPipe::FSyncScope::FSyncScope(TConstArrayView<FRenderCommandPipe * > Pipes)
```

AST · строки 2302–2312

```
2304 Записывает в PipeBits значение StopRecording(Pipes)
2306 Ветка препроцессора — #if UE_TRACE_ENABLED
2307   Если (HasBitsSet(PipeBits))
2309     Вызывает UE_RENDER_COMMAND_BEGIN_REGION(UE_RENDER_COMMAND_PIPE_SYNC_REGION)
```

<a id="sym-1521351"></a>

## UE::RenderCommandPipe::FSyncScope::~FSyncScope

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2314 · function

```
UE::RenderCommandPipe::FSyncScope::~FSyncScope()
```

AST · строки 2314–2324

```
2316 Ветка препроцессора — #if UE_TRACE_ENABLED
2317   Если (HasBitsSet(PipeBits))
2319     Вызывает UE_RENDER_COMMAND_END_REGION(UE_RENDER_COMMAND_PIPE_SYNC_REGION)
2323 Вызывает StartRecording(PipeBits)
```

<a id="sym-1521352"></a>

## __anon0dfbc2e11a02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2333 · function

```
__anon0dfbc2e11a02(IConsoleVariable* Variable)
```

Лямбда AST · строки 2333–2335

```
2332 Захват лямбды — [this]
2334 Вызывает SetEnabled(Variable->GetBool())
```

<a id="sym-1521353"></a>

## FRenderCommandPipe::FRenderCommandPipe

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2329 · function

```
FRenderCommandPipe::FRenderCommandPipe(const TCHAR * InName,ERenderCommandPipeFlags Flags,const TCHAR * CVarName,const TCHAR * CVarDescription)
```

AST · строки 2329–2340

```
2330 Инициализирует — : Name(InName) , GlobalListLink(this) , ConsoleVariable(CVarName, !EnumHasAnyFlags(Flags, ERenderCommandPipeFlags::Disabled), CVarDescription, FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Variable) { SetEnabled(Variable->GetBool()); }))
2337 Ветка препроцессора — #if !UE_SERVER
2338   Вызывает GlobalListLink.LinkHead(FRenderCommandPipeRegistry::GetGlobalList())
```

<a id="sym-1521354"></a>

## FRenderCommandPipe::ExecuteCommand

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2342 · function

```
void FRenderCommandPipe::ExecuteCommand(FRenderCommandFunctionVariant && FunctionVariant,const FRenderCommandTag & Tag)
```

AST · строки 2342–2351

```
2344 Если (!RHICmdList && FunctionVariant.IsType<TUniqueFunction<void(FRHICommandList&)>>())
2346   Записывает в RHICmdList значение new FRHICommandList()
2347   Вызывает RHICmdList->SwitchPipeline(ERHIPipeline::Graphics)
2350 Вызывает ::ExecuteCommand(RHICmdList, FunctionVariant, Tag)
```

<a id="sym-1521355"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2353 · function

```
void FRenderCommandPipe::EnqueueAndLaunch(FRenderCommandList * CommandList)
```

AST · строки 2353–2378

```
2355 Вызывает NumInFlightCommandLists.fetch_add(1, std::memory_order_relaxed)
2357 Объявляет — auto ExecuteLambda = [this, CommandList] { TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("RenderCommandPipe ReplayCommands", RenderCommandsChannel); SCOPED_NAMED_EVENT_TCHAR(Name, FColor::Magenta); FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); ExecuteCommands(CommandList->Get(this)); NumInFlightCommandLists.fetch_sub(1, std::memory_order_relaxed); CommandList->ReleasePipeRef(); };
2368 Если (const UE::Tasks::FTask* DispatchTask = CommandList->TryGetDispatchTask())
2370   Вызывает ResetContext()
2372   Записывает в RecordTask значение UE::Tasks::Launch(Name, MoveTemp(ExecuteLambda), MakeArrayView<UE::Tasks::FTask>({ RecordTask, *DispatchTask }))
2374 Иначе
2376   Вызывает EnqueueAndLaunch(MoveTemp(ExecuteLambda), UE::RenderCommandPipe::GetExecuteCommandListTag())
```

<a id="sym-1521356"></a>

## FRenderCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11b02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2358 · function

```
FRenderCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11b02
```

Лямбда AST · строки 2358–2366

```
2357 Захват лямбды — [this, CommandList]
2359 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("RenderCommandPipe ReplayCommands", RenderCommandsChannel)
2360 Вызывает SCOPED_NAMED_EVENT_TCHAR(Name, FColor::Magenta)
2361 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
2363 Вызывает ExecuteCommands(CommandList->Get(this))
2364 Вызывает NumInFlightCommandLists.fetch_sub(1, std::memory_order_relaxed)
2365 Вызывает CommandList->ReleasePipeRef()
```

<a id="sym-1521357"></a>

## FRenderCommandPipe::EnqueueAndLaunch

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2380 · function

```
void FRenderCommandPipe::EnqueueAndLaunch(FRenderCommandFunctionVariant && FunctionVariant,const FRenderCommandTag & Tag)
```

AST с фрагментами · строки 2380–2416

```
2382 Вызывает ensureMsgf(!UE::RenderCommandPipe::ReplayingPipe, TEXT("Attempting to launch render command to render command pipe %s from another pipe %s"), Name, UE::RenderCommandPipe::ReplayingPipe->Name)
2384 Объявляет — bool bWasEmpty = Context->CommandList.Enqueue(MoveTemp(FunctionVariant), Tag);
2385 Вызывает NumInFlightCommands.fetch_add(1, std::memory_order_relaxed)
2387 Если (bWasEmpty)
2389   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("RenderCommandPipe LaunchTask", RenderCommandsChannel)
2391   Записывает в RecordTask значение UE::Tasks::Launch(Name, [this, ContextToConsume = Context] { TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("RenderCommandPipe ReplayCommands", RenderCommandsChannel) SCOPED_NAMED_EVENT_TCHAR(Name, FColor::Magenta); FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); Mutex.Lock(); const bool bDeleteAfterExecute = ContextToConsume->bDeleteAfterExecute; FContext ContextToExecute(MoveTemp(*ContextToConsume)); Mutex.Unlock(); ContextToExecute.CommandList.Close(); ExecuteCommands(ContextToExecute.CommandList); const int32 NumCommands = ContextToExecute.CommandList.NumCommands(); const int32 LocalNumInFlightCommands = NumInFlightCommands.fetch_sub(NumCommands, std::memory_order_release) - NumCommands; check(LocalNumInFlightCommands >= 0); if (bDeleteAfterExecute) { delete ContextToConsume; } }, RecordTask)
```

<a id="sym-1521358"></a>

## FRenderCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11c02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2392 · function

```
FRenderCommandPipe::EnqueueAndLaunch::__anon0dfbc2e11c02
```

Лямбда AST с фрагментами · строки 2392–2414

```
2391 Захват лямбды — [this, ContextToConsume = Context]
2393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL_STR("RenderCommandPipe ReplayCommands", RenderCommandsChannel)
2394 Вызывает SCOPED_NAMED_EVENT_TCHAR(Name, FColor::Magenta)
2395 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
2397 Вызывает Mutex.Lock()
2398 Объявляет — const bool bDeleteAfterExecute = ContextToConsume->bDeleteAfterExecute;
2399 Объявляет — FContext ContextToExecute(MoveTemp(*ContextToConsume));
2400 Вызывает Mutex.Unlock()
2402 Вызывает ContextToExecute.CommandList.Close()
2403 Вызывает ExecuteCommands(ContextToExecute.CommandList)
2405 Объявляет — const int32 NumCommands = ContextToExecute.CommandList.NumCommands();
2406 Объявляет — const int32 LocalNumInFlightCommands = NumInFlightCommands.fetch_sub(NumCommands, std::memory_order_release) - NumCommands;
2407 Вызывает check(LocalNumInFlightCommands >= 0)
2409 Если (bDeleteAfterExecute)
2411   Операция — delete ContextToConsume
```

<a id="sym-1521359"></a>

## FRenderCommandPipe::ExecuteCommands

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2418 · function

```
void FRenderCommandPipe::ExecuteCommands(UE::RenderCommandPipe::FCommandList & CommandList)
```

AST · строки 2418–2431

```
2420 Объявляет — FRenderCommandPipe* const PreviousReplayingPipe = UE::RenderCommandPipe::ReplayingPipe;
2421 Записывает в UE::RenderCommandPipe::ReplayingPipe значение this
2423 Объявляет — int32 NumCommands = CommandList.NumCommands();
2425 Вызывает CommandList.ConsumeCommands([this](FRenderCommandFunctionVariant&& FunctionVariant, const FRenderCommandTag& Tag) { ExecuteCommand(MoveTemp(FunctionVariant), Tag); })
2430 Записывает в UE::RenderCommandPipe::ReplayingPipe значение PreviousReplayingPipe
```

<a id="sym-1521360"></a>

## FRenderCommandPipe::ExecuteCommands::__anon0dfbc2e11d02

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2426 · function

```
FRenderCommandPipe::ExecuteCommands::__anon0dfbc2e11d02(FRenderCommandFunctionVariant&& FunctionVariant, const FRenderCommandTag& Tag)
```

Лямбда AST · строки 2426–2428

```
2425 Захват лямбды — [this]
2427 Вызывает ExecuteCommand(MoveTemp(FunctionVariant), Tag)
```

<a id="sym-1521361"></a>

## FFrameEndSync::FRenderThreadFence::FRenderThreadFence

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2464 · function

```
FFrameEndSync::FRenderThreadFence::FRenderThreadFence()
```

Передаёт управление Fence.BeginFence с аргументами ESyncDepth::RenderThread. Сам вызов записан как отдельная инструкция.

AST · строки 2464–2467

```
2466 Вызывает Fence.BeginFence(ESyncDepth::RenderThread)
```

<a id="sym-1521362"></a>

## FFrameEndSync::FRenderThreadFence::~FRenderThreadFence

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2469 · function

```
FFrameEndSync::FRenderThreadFence::~FRenderThreadFence()
```

Передаёт управление Fence.Wait с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 2469–2472

```
2471 Вызывает Fence.Wait(true)
```

<a id="sym-1521363"></a>

## FFrameEndSync::Sync

Source/Runtime/RenderCore/Private/RenderingThread.cpp, строка 2480 · function

```
void FFrameEndSync::Sync(EFlushMode FlushMode)
```

AST · строки 2480–2573

```
2482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Sync_RenderingThread)
2483 Объявляет — static bool bRecursive = false;
2484 Объявляет — TGuardValue<bool> RecursionGuard(bRecursive, true);
2486 Если (RecursionGuard.GetOriginalValue())
2489   Объявляет — FRenderCommandFence Fence;
2490   Вызывает Fence.BeginFence()
2491   Вызывает Fence.Wait()
2492   Завершает вызов без значения
2495 Объявляет — bool bFullSync = FlushMode == EFlushMode::Threads;
2499 Обновляет bFullSync операцией |= с CVarAllowOneFrameThreadLag.GetValueOnAnyThread() <= 0
2501 Вызывает SCOPE_CYCLE_COUNTER(STAT_FrameSyncTime)
2503 Вызывает check(IsInGameThread())
2506 Вызывает RenderThreadFences.Emplace()
2507 Цикл с условием — while (RenderThreadFences.Num() > (bFullSync ? 0 : 1))
2509   Вызывает RenderThreadFences.RemoveAt(0)
2513 Объявляет — ESyncDepth SyncDepth;
2514 Объявляет — int32 NumFramesOverlap;
2516 Объявляет — int32 const GTSyncType = CVarGTSyncType.GetValueOnAnyThread();
2518 Если (bFullSync)
2520   Записывает в SyncDepth значение (GTSyncType >= 2 && FlushMode != EFlushMode::Threads) ? ESyncDepth::Swapchain : ESyncDepth::RHIThread
2524   Записывает в NumFramesOverlap значение 0
2526 Иначе
2526   Если (GTSyncType >= 2)
2528     Записывает в SyncDepth значение ESyncDepth::Swapchain
2529     Записывает в NumFramesOverlap значение 1
2531   Иначе
2531     Если (GTSyncType == 1)
2533       Записывает в SyncDepth значение ESyncDepth::RHIThread
2534       Записывает в NumFramesOverlap значение 1
2536     Иначе
2538       Вызывает check(GTSyncType <= 0)
2541       Записывает в SyncDepth значение ESyncDepth::RHIThread
2542       Записывает в NumFramesOverlap значение 2 + (-GTSyncType)
2545 Если (SyncDepth == ESyncDepth::Swapchain)
2548   Объявляет — static auto CVarVsync = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
2549   Вызывает check(CVarVsync != nullptr)
2551   Если (CVarVsync->GetInt() == 0)
2553     Записывает в SyncDepth значение ESyncDepth::RHIThread
2557 Вызывает PipelineFences.Emplace_GetRef().BeginFence(SyncDepth)
2562 Если (FlushMode == EFlushMode::EndFrame && !FTaskGraphInterface::Get().IsThreadProcessingTasks(ENamedThreads::GameThread))
2565   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
2568 Цикл с условием — while (PipelineFences.Num() > NumFramesOverlap)
2570   Вызывает PipelineFences[0].Wait(true)
2571   Вызывает PipelineFences.RemoveAt(0)
```

<a id="sym-1521364"></a>

## FResolveDepthPS::FResolveDepthPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 22 · prototype

```
FResolveDepthPS::FResolveDepthPS()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521365"></a>

## FResolveDepthPS::FResolveDepthPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 23 · function

```
FResolveDepthPS::FResolveDepthPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 23–27

```
24 Инициализирует — : FGlobalShader(Initializer)
26 Вызывает UnresolvedSurface.Bind(Initializer.ParameterMap, TEXT("UnresolvedSurface"), SPF_Mandatory)
```

<a id="sym-1521366"></a>

## FResolveDepthPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 29 · function

```
void FResolveDepthPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 29–37

```
31 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
33 Если (FDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(Parameters.Platform))
35   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceBindful)
```

<a id="sym-1521367"></a>

## FResolveDepthPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 39 · function

```
bool FResolveDepthPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 39–42

```
41 Возвращает !IsOpenGLPlatform(Parameters.Platform)
```

<a id="sym-1521368"></a>

## FResolveDepthPS::SetParameters

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 44 · function

```
void FResolveDepthPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FParameter)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1521369"></a>

## FResolveDepth2XPS::FResolveDepth2XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 50 · prototype

```
FResolveDepth2XPS::FResolveDepth2XPS()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521370"></a>

## FResolveDepth2XPS::FResolveDepth2XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 51 · function

```
FResolveDepth2XPS::FResolveDepth2XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 51–54

```
52 Инициализирует — : FResolveDepthPS(Initializer)
53 Пустое тело функции.
```

<a id="sym-1521371"></a>

## FResolveDepth2XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 56 · function

```
void FResolveDepth2XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 56–60

```
58 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
59 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 2)
```

<a id="sym-1521372"></a>

## FResolveDepth4XPS::FResolveDepth4XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 64 · prototype

```
FResolveDepth4XPS::FResolveDepth4XPS()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521373"></a>

## FResolveDepth4XPS::FResolveDepth4XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 65 · function

```
FResolveDepth4XPS::FResolveDepth4XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 65–68

```
66 Инициализирует — : FResolveDepthPS(Initializer)
67 Пустое тело функции.
```

<a id="sym-1521374"></a>

## FResolveDepth4XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 70 · function

```
void FResolveDepth4XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 70–74

```
72 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
73 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 4)
```

<a id="sym-1521375"></a>

## FResolveDepth8XPS::FResolveDepth8XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 78 · prototype

```
FResolveDepth8XPS::FResolveDepth8XPS()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521376"></a>

## FResolveDepth8XPS::FResolveDepth8XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 79 · function

```
FResolveDepth8XPS::FResolveDepth8XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 79–82

```
80 Инициализирует — : FResolveDepthPS(Initializer)
81 Пустое тело функции.
```

<a id="sym-1521377"></a>

## FResolveDepth8XPS::ShouldCache

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 84 · function

```
bool FResolveDepth8XPS::ShouldCache(EShaderPlatform Platform)
```

AST · строки 84–87

```
86 Возвращает GetMaxSupportedFeatureLevel(Platform) >= ERHIFeatureLevel::SM5
```

<a id="sym-1521378"></a>

## FResolveDepth8XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 89 · function

```
void FResolveDepth8XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 89–93

```
91 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
92 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 8)
```

<a id="sym-1521379"></a>

## IsMobileMultiViewEnabled

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 96 · function

```
bool IsMobileMultiViewEnabled(EShaderPlatform ShaderPlatform)
```

AST · строки 96–100

```
98 Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(ShaderPlatform);
99 Возвращает Aspects.IsMobileMultiViewEnabled()
```

<a id="sym-1521380"></a>

## FResolveDepthArray2XPS::FResolveDepthArray2XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 104 · prototype

```
FResolveDepthArray2XPS::FResolveDepthArray2XPS()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521381"></a>

## FResolveDepthArray2XPS::FResolveDepthArray2XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 105 · function

```
FResolveDepthArray2XPS::FResolveDepthArray2XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 105–108

```
106 Инициализирует — : FResolveDepthPS(Initializer)
107 Пустое тело функции.
```

<a id="sym-1521382"></a>

## FResolveDepthArray2XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 110 · function

```
bool FResolveDepthArray2XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsMobileMultiViewEnabled с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает IsMobileMultiViewEnabled(Parameters.Platform)
```

<a id="sym-1521383"></a>

## FResolveDepthArray2XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 115 · function

```
void FResolveDepthArray2XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 115–120

```
117 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
118 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_TEXTUREARRAY"), 1)
119 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 2)
```

<a id="sym-1521384"></a>

## FResolveDepthArray4XPS::FResolveDepthArray4XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 124 · prototype

```
FResolveDepthArray4XPS::FResolveDepthArray4XPS()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521385"></a>

## FResolveDepthArray4XPS::FResolveDepthArray4XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 125 · function

```
FResolveDepthArray4XPS::FResolveDepthArray4XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 125–128

```
126 Инициализирует — : FResolveDepthPS(Initializer)
127 Пустое тело функции.
```

<a id="sym-1521386"></a>

## FResolveDepthArray4XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 130 · function

```
bool FResolveDepthArray4XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsMobileMultiViewEnabled с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает IsMobileMultiViewEnabled(Parameters.Platform)
```

<a id="sym-1521387"></a>

## FResolveDepthArray4XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 135 · function

```
void FResolveDepthArray4XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 135–140

```
137 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
138 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_TEXTUREARRAY"), 1)
139 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 4)
```

<a id="sym-1521388"></a>

## FResolveDepthArray8XPS::FResolveDepthArray8XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 144 · prototype

```
FResolveDepthArray8XPS::FResolveDepthArray8XPS()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521389"></a>

## FResolveDepthArray8XPS::FResolveDepthArray8XPS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 145 · function

```
FResolveDepthArray8XPS::FResolveDepthArray8XPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 145–148

```
146 Инициализирует — : FResolveDepthPS(Initializer)
147 Пустое тело функции.
```

<a id="sym-1521390"></a>

## FResolveDepthArray8XPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 150 · function

```
bool FResolveDepthArray8XPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsMobileMultiViewEnabled с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает IsMobileMultiViewEnabled(Parameters.Platform)
```

<a id="sym-1521391"></a>

## FResolveDepthArray8XPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 155 · function

```
void FResolveDepthArray8XPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 155–160

```
157 Вызывает FResolveDepthPS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
158 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_TEXTUREARRAY"), 1)
159 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_NUM_SAMPLES"), 8)
```

<a id="sym-1521392"></a>

## FResolveSingleSamplePS::FResolveSingleSamplePS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 164 · prototype

```
FResolveSingleSamplePS::FResolveSingleSamplePS()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521393"></a>

## FResolveSingleSamplePS::FResolveSingleSamplePS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 165 · function

```
FResolveSingleSamplePS::FResolveSingleSamplePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 165–170

```
166 Инициализирует — : FGlobalShader(Initializer)
168 Вызывает UnresolvedSurface.Bind(Initializer.ParameterMap, TEXT("UnresolvedSurface"), SPF_Mandatory)
169 Вызывает SingleSampleIndex.Bind(Initializer.ParameterMap, TEXT("SingleSampleIndex"), SPF_Mandatory)
```

<a id="sym-1521394"></a>

## FResolveSingleSamplePS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 172 · function

```
bool FResolveSingleSamplePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsLanguageD3D с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageD3D(Parameters.Platform)
```

<a id="sym-1521395"></a>

## FResolveSingleSamplePS::SetParameters

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 177 · function

```
void FResolveSingleSamplePS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,uint32 SingleSampleIndexValue)
```

Передаёт управление SetShaderValue с аргументами BatchedParameters, SingleSampleIndex, SingleSampleIndexValue. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает SetShaderValue(BatchedParameters, SingleSampleIndex, SingleSampleIndexValue)
```

<a id="sym-1521396"></a>

## FResolveVS::FResolveVS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 184 · prototype

```
FResolveVS::FResolveVS()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521397"></a>

## FResolveVS::FResolveVS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 185 · function

```
FResolveVS::FResolveVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 185–190

```
186 Инициализирует — : FGlobalShader(Initializer)
188 Вызывает PositionMinMax.Bind(Initializer.ParameterMap, TEXT("PositionMinMax"), SPF_Mandatory)
189 Вызывает UVMinMax.Bind(Initializer.ParameterMap, TEXT("UVMinMax"), SPF_Mandatory)
```

<a id="sym-1521398"></a>

## FResolveVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 192 · function

```
bool FResolveVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–195

```
194 Возвращает true
```

<a id="sym-1521399"></a>

## FResolveVS::SetParameters

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 197 · function

```
void FResolveVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FResolveRect & SrcBounds,const FResolveRect & DstBounds,uint32 DstSurfaceWidth,uint32 DstSurfaceHeight)
```

AST · строки 197–211

```
200 Объявляет — const float MinU = (float)SrcBounds.X1;
201 Объявляет — const float MinV = (float)SrcBounds.Y1;
202 Объявляет — const float MaxU = (float)SrcBounds.X2;
203 Объявляет — const float MaxV = (float)SrcBounds.Y2;
204 Объявляет — const float MinX = -1.f + DstBounds.X1 / ((float)DstSurfaceWidth * 0.5f);
205 Объявляет — const float MinY = +1.f - DstBounds.Y1 / ((float)DstSurfaceHeight * 0.5f);
206 Объявляет — const float MaxX = -1.f + DstBounds.X2 / ((float)DstSurfaceWidth * 0.5f);
207 Объявляет — const float MaxY = +1.f - DstBounds.Y2 / ((float)DstSurfaceHeight * 0.5f);
209 Вызывает SetShaderValue(BatchedParameters, PositionMinMax, FVector4f(MinX, MinY, MaxX, MaxY))
210 Вызывает SetShaderValue(BatchedParameters, UVMinMax, FVector4f(MinU, MinV, MaxU, MaxV))
```

<a id="sym-1521400"></a>

## FResolveArrayVS::FResolveArrayVS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 215 · prototype

```
FResolveArrayVS::FResolveArrayVS()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521401"></a>

## FResolveArrayVS::FResolveArrayVS

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 216 · function

```
FResolveArrayVS::FResolveArrayVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 216–219

```
217 Инициализирует — : FResolveVS(Initializer)
218 Пустое тело функции.
```

<a id="sym-1521402"></a>

## FResolveArrayVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 221 · function

```
bool FResolveArrayVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 221–229

```
223 Если (FResolveVS::ShouldCompilePermutation(Parameters))
225   Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
226   Возвращает Aspects.IsMobileMultiViewEnabled()
228 Возвращает false
```

<a id="sym-1521403"></a>

## FResolveArrayVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 231 · function

```
void FResolveArrayVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 231–235

```
233 Вызывает FResolveVS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
234 Вызывает OutEnvironment.SetDefine(TEXT("DEPTH_RESOLVE_TEXTUREARRAY"), 1)
```

<a id="sym-1521404"></a>

## CreateResolveShaders

Source/Runtime/RenderCore/Private/ResolveShader.cpp, строка 237 · function

```
void CreateResolveShaders()
```

AST · строки 237–250

```
239 Вызывает ForceInitGlobalShaderType<FResolveDepthPS>()
240 Вызывает ForceInitGlobalShaderType<FResolveDepth2XPS>()
241 Вызывает ForceInitGlobalShaderType<FResolveDepth4XPS>()
242 Вызывает ForceInitGlobalShaderType<FResolveDepth8XPS>()
243 Вызывает ForceInitGlobalShaderType<FResolveDepthArray2XPS>()
244 Вызывает ForceInitGlobalShaderType<FResolveDepthArray4XPS>()
245 Вызывает ForceInitGlobalShaderType<FResolveDepthArray8XPS>()
246 Вызывает ForceInitGlobalShaderType<FResolveSingleSamplePS>()
248 Вызывает ForceInitGlobalShaderType<FResolveVS>()
249 Вызывает ForceInitGlobalShaderType<FResolveArrayVS>()
```

<a id="sym-1521405"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RenderCore/Private/Shader.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY(LogShaders)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1521406"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 49 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShader)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521407"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 50 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderParameterBindings)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521408"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 51 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521409"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 52 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderTypeDependency)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521410"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 53 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderPipeline)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521411"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 54 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderUniformBufferParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521412"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 55 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderResourceParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521413"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 56 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderLooseParameterInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521414"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 57 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderLooseParameterBufferInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521415"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 58 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderParameterMapInfo)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1521416"></a>

## Freeze::IntrinsicToString

Source/Runtime/RenderCore/Private/Shader.cpp, строка 60 · function

```
void Freeze::IntrinsicToString(const TIndexedPtr<FShaderType> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 60–71

```
62 Объявляет — const FShaderType* Type = Object.Get(OutContext.TryGetPrevPointerTable());
63 Если (Type)
65   Вызывает OutContext.String->Appendf(TEXT("%s\n"), Type->GetName())
67 Иначе
69   Вызывает OutContext.AppendNullptr()
```

<a id="sym-1521417"></a>

## Freeze::IntrinsicToString

Source/Runtime/RenderCore/Private/Shader.cpp, строка 73 · function

```
void Freeze::IntrinsicToString(const TIndexedPtr<FVertexFactoryType> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 73–84

```
75 Объявляет — const FVertexFactoryType* Type = Object.Get(OutContext.TryGetPrevPointerTable());
76 Если (Type)
78   Вызывает OutContext.String->Appendf(TEXT("%s\n"), Type->GetName())
80 Иначе
82   Вызывает OutContext.AppendNullptr()
```

<a id="sym-1521418"></a>

## IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 86 · prototype

```
IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT(TIndexedPtr<FShaderType>)
```

[Одноимённые определения макроса](macros.md#macro-639)

<a id="sym-1521419"></a>

## IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/Shader.cpp, строка 87 · prototype

```
IMPLEMENT_EXPORTED_INTRINSIC_TYPE_LAYOUT(TIndexedPtr<FVertexFactoryType>)
```

[Одноимённые определения макроса](macros.md#macro-639)

<a id="sym-1521420"></a>

## FindShaderPipelineType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 136 · function

```
const FShaderPipelineType * FindShaderPipelineType(FName TypeName)
```

AST · строки 136–146

```
138 Цикл — for (TLinkedList<FShaderPipelineType*>::TIterator ShaderPipelineTypeIt(FShaderPipelineType::GetTypeList()); ShaderPipelineTypeIt; ShaderPipelineTypeIt.Next())
140   Если (ShaderPipelineTypeIt->GetFName() == TypeName)
142     Возвращает *ShaderPipelineTypeIt
145 Возвращает nullptr
```

<a id="sym-1521421"></a>

## operator <<

Source/Runtime/RenderCore/Private/Shader.cpp, строка 152 · function

```
FArchive & operator <<(FArchive & Ar,const FShaderPipelineType * & TypeRef)
```

Границы Ctags · строки 152–166

```
154 Если (Ar.IsSaving())
156   Объявляет — FName TypeName = TypeRef ? FName(TypeRef->Name) : NAME_None;
157   Операция — Ar << TypeName
159 Иначе
159   Если (Ar.IsLoading())
161     Объявляет — FName TypeName = NAME_None;
162     Операция — Ar << TypeName
163     Записывает в TypeRef значение FindShaderPipelineType(TypeName)
165 Возвращает Ar
```

<a id="sym-1521422"></a>

## FShaderParameterMap::VerifyBindingsAreComplete

Source/Runtime/RenderCore/Private/Shader.cpp, строка 169 · function

```
void FShaderParameterMap::VerifyBindingsAreComplete(const TCHAR * ShaderTypeName,FShaderTarget Target,const FVertexFactoryType * InVertexFactoryType) const
```

AST · строки 169–201

```
171 Ветка препроцессора — #if WITH_EDITORONLY_DATA
173   Если (UE_LOG_ACTIVE(LogShaders, Warning))
175     Объявляет — const TCHAR* VertexFactoryName = InVertexFactoryType ? InVertexFactoryType->GetName() : TEXT("?");
177     Объявляет — bool bBindingsComplete = true;
178     Объявляет — FString UnBoundParameters;
179     Цикл — for (TMap<FString,FParameterAllocation>::TConstIterator ParameterIt(ParameterMap);ParameterIt;++ParameterIt)
181       Объявляет — const FString& ParamName = ParameterIt.Key();
182       Объявляет — const FParameterAllocation& ParamValue = ParameterIt.Value();
183       Если (!ParamValue.bBound)
186         Вызывает checkSlow(ParamValue.Size > 0)
187         Записывает в bBindingsComplete значение bBindingsComplete && ParamValue.bBound
188         Обновляет UnBoundParameters операцией += с FString(TEXT("		Parameter ")) + ParamName + TEXT(" not bound!\n")
192     Если (!bBindingsComplete)
194       Объявляет — FString ErrorMessage = FString("Found unbound parameters being used in shadertype ") + ShaderTypeName + TEXT(" (VertexFactory: ") + VertexFactoryName + TEXT(")\n") + UnBoundParameters;
197       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorMessage, TEXT("Error"))
```

<a id="sym-1521423"></a>

## GetSortedShaderTypes

Source/Runtime/RenderCore/Private/Shader.cpp, строка 203 · function

```
TArray<FShaderType * > & GetSortedShaderTypes(FShaderType::EShaderTypeForDynamicCast Type)
```

Границы Ctags · строки 203–207

```
205 Объявляет — static TArray<FShaderType*>* SortedTypesArray = new TArray<FShaderType*>[(uint32)FShaderType::EShaderTypeForDynamicCast::NumShaderTypes];
206 Возвращает SortedTypesArray[(uint32)Type]
```

<a id="sym-1521424"></a>

## __anon4e6db8a20111::IsRayTracingPayloadRegistered

Source/Runtime/RenderCore/Private/Shader.cpp, строка 215 · function

```
bool __anon4e6db8a20111::IsRayTracingPayloadRegistered(ERayTracingPayloadType PayloadType)
```

AST · строки 215–219

```
218 Возвращает (static_cast<uint32>(PayloadType) & RegisteredRayTracingPayloads) == static_cast<uint32>(PayloadType)
```

<a id="sym-1521425"></a>

## FShaderType::FShaderType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 224 · function

```
FShaderType::FShaderType(EShaderTypeForDynamicCast InShaderTypeForDynamicCast,FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 InTotalPermutationCount,int32 InTotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata,GetPermutationIdStringType InGetPermutationIdStringRef)
```

AST · строки 224–296

```
252 Инициализирует — : ShaderTypeForDynamicCast(InShaderTypeForDynamicCast) , TypeLayout(&InTypeLayout) , Name(InName) , TypeName(InName) , HashedName(TypeName) , HashedSourceFilename(InSourceFilename) , SourceFilename(InSourceFilename) , FunctionName(InFunctionName) , Frequency(InFrequency) , TypeSize(InTypeSize) , TotalPermutationCount(InTotalPermutationCount) , TotalSpecializationCount(InTotalSpecializationCount) , ConstructSerializedRef(InConstructSerializedRef) , ConstructCompiledRef(InConstructCompiledRef) , ShouldCompilePermutationRef(InShouldCompilePermutationRef) , ShouldPrecachePermutationRef(InShouldPrecachePermutationRef) , GetUnspecializedIdRef(InGetUnspecializedIdRef) , GetSpecializationValuesRef(InGetSpecializationValuesRef) , GetRayTracingPayloadTypeRef(InGetRayTracingPayloadTypeRef) , GetShaderBindingLayoutTypeRef(InGetShaderBindingLayoutTypeRef) #if WITH_EDITOR , ModifyCompilationEnvironmentRef(InModifyCompilationEnvironmentRef) , ValidateCompiledResultRef(InValidateCompiledResultRef) , GetOverrideJobPriorityRef(InGetOverrideJobPriorityRef) , GetPermutationIdStringRef(InGetPermutationIdStringRef) #endif // WITH_EDITOR , RootParametersMetadata(InRootParametersMetadata) , GlobalListLink(this)
281 Вызывает FTypeLayoutDesc::Register(InTypeLayout)
284 Вызывает check(FCString::Strlen(InName) < NAME_SIZE)
287 Вызывает check(CheckVirtualShaderFilePath(InSourceFilename))
290 Вызывает GlobalListLink.LinkHead(GetTypeList())
291 Вызывает GetNameToTypeMap().Add(HashedName, this)
293 Объявляет — TArray<FShaderType*>& SortedTypes = GetSortedShaderTypes(InShaderTypeForDynamicCast);
294 Объявляет — const int32 SortedIndex = Algo::LowerBoundBy(SortedTypes, HashedName, [](const FShaderType* InType) { return InType->GetHashedName(); });
295 Вызывает SortedTypes.Insert(this, SortedIndex)
```

<a id="sym-1521426"></a>

## FShaderType::FShaderType::__anon4e6db8a20202

Source/Runtime/RenderCore/Private/Shader.cpp, строка 294 · function

```
FShaderType::FShaderType::__anon4e6db8a20202(const FShaderType* InType)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает InType->GetHashedName()
```

<a id="sym-1521427"></a>

## FShaderType::~FShaderType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 298 · function

```
FShaderType::~FShaderType()
```

AST · строки 298–307

```
300 Вызывает GlobalListLink.Unlink()
301 Вызывает GetNameToTypeMap().Remove(HashedName)
303 Объявляет — TArray<FShaderType*>& SortedTypes = GetSortedShaderTypes(ShaderTypeForDynamicCast);
304 Объявляет — const int32 SortedIndex = Algo::BinarySearchBy(SortedTypes, HashedName, [](const FShaderType* InType) { return InType->GetHashedName(); });
305 Вызывает check(SortedIndex != INDEX_NONE)
306 Вызывает SortedTypes.RemoveAt(SortedIndex)
```

<a id="sym-1521428"></a>

## FShaderType::~FShaderType::__anon4e6db8a20302

Source/Runtime/RenderCore/Private/Shader.cpp, строка 304 · function

```
FShaderType::~FShaderType::__anon4e6db8a20302(const FShaderType* InType)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает InType->GetHashedName()
```

<a id="sym-1521429"></a>

## FShaderTypeRegistration::FShaderTypeRegistration

Source/Runtime/RenderCore/Private/Shader.cpp, строка 312 · function

```
FShaderTypeRegistration::FShaderTypeRegistration(TFunctionRef<FShaderType & ()> LazyShaderTypeAccessor)
```

AST · строки 312–317

```
313 Инициализирует — : LazyShaderTypeAccessor(LazyShaderTypeAccessor)
315 Вызывает checkf(!AreShaderTypesInitialized(), TEXT("Shader type was loaded too late, use ELoadingPhase::PostConfigInit on your module to cause it to load earlier. This shader will not be compiled or function.  The module and shader will appear in the callstack of this assert."))
316 Вызывает GetInstances().Add(this)
```

<a id="sym-1521430"></a>

## FShaderTypeRegistration::GetInstances

Source/Runtime/RenderCore/Private/Shader.cpp, строка 319 · function

```
TArray<const FShaderTypeRegistration * > & FShaderTypeRegistration::GetInstances()
```

Границы Ctags · строки 319–326

```
321 Если (GShaderTypeRegistrationInstances == nullptr)
323   Записывает в GShaderTypeRegistrationInstances значение new TArray<const FShaderTypeRegistration*>()
325 Возвращает *GShaderTypeRegistrationInstances
```

<a id="sym-1521431"></a>

## FShaderTypeRegistration::CommitAll

Source/Runtime/RenderCore/Private/Shader.cpp, строка 328 · function

```
void FShaderTypeRegistration::CommitAll()
```

AST · строки 328–336

```
330 Перебор — for (const auto& Instance : GetInstances())
332   Объявляет — FShaderType& ShaderType = Instance->LazyShaderTypeAccessor();
334 Вызывает GetInstances().Empty()
335 Записывает в bShaderTypesInitialized значение true
```

<a id="sym-1521432"></a>

## FShaderTypeRegistration::AreShaderTypesInitialized

Source/Runtime/RenderCore/Private/Shader.cpp, строка 338 · function

```
bool FShaderTypeRegistration::AreShaderTypesInitialized()
```

AST · строки 338–341

```
340 Возвращает bShaderTypesInitialized
```

<a id="sym-1521433"></a>

## FShaderType::GetTypeList

Source/Runtime/RenderCore/Private/Shader.cpp, строка 343 · function

```
TLinkedList<FShaderType * > * & FShaderType::GetTypeList()
```

Границы Ctags · строки 343–346

```
345 Возвращает GShaderTypeList
```

<a id="sym-1521434"></a>

## FShaderType::GetShaderTypeByName

Source/Runtime/RenderCore/Private/Shader.cpp, строка 348 · function

```
FShaderType * FShaderType::GetShaderTypeByName(const TCHAR * Name)
```

AST · строки 348–361

```
350 Цикл — for(TLinkedList<FShaderType*>::TIterator It(GetTypeList()); It; It.Next())
352   Объявляет — FShaderType* Type = *It;
354   Если (FPlatformString::Strcmp(Name, Type->GetName()) == 0)
356     Возвращает Type
360 Возвращает nullptr
```

<a id="sym-1521435"></a>

## FShaderType::GetShaderTypesByFilename

Source/Runtime/RenderCore/Private/Shader.cpp, строка 363 · function

```
TArray<const FShaderType * > FShaderType::GetShaderTypesByFilename(const TCHAR * InFilename,bool bSearchAsRegexFilter)
```

AST · строки 363–384

```
365 Если (bSearchAsRegexFilter)
367   Объявляет — const FRegexPattern RegexSearch(FString(InFilename).Replace(TEXT("*"), TEXT("(.)*")), ERegexPatternFlags::CaseInsensitive);
368   Возвращает FShaderType::GetShaderTypesByFilenameFilter( [&RegexSearch](const TCHAR* ShaderTypeFilename) -> bool { return FRegexMatcher(RegexSearch, ShaderTypeFilename).FindNext(); } )
375 Иначе
377   Возвращает FShaderType::GetShaderTypesByFilenameFilter( [InFilename](const TCHAR* ShaderTypeFilename) -> bool { return FPlatformString::Strcmp(InFilename, ShaderTypeFilename) == 0; } )
```

<a id="sym-1521436"></a>

## FShaderType::GetShaderTypesByFilename::__anon4e6db8a20402

Source/Runtime/RenderCore/Private/Shader.cpp, строка 370 · function

```
bool FShaderType::GetShaderTypesByFilename::__anon4e6db8a20402(const TCHAR* ShaderTypeFilename)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [&RegexSearch]
371 Возвращает FRegexMatcher(RegexSearch, ShaderTypeFilename).FindNext()
```

<a id="sym-1521437"></a>

## FShaderType::GetShaderTypesByFilename::__anon4e6db8a20502

Source/Runtime/RenderCore/Private/Shader.cpp, строка 379 · function

```
bool FShaderType::GetShaderTypesByFilename::__anon4e6db8a20502(const TCHAR* ShaderTypeFilename)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [InFilename]
380 Возвращает FPlatformString::Strcmp(InFilename, ShaderTypeFilename) == 0
```

<a id="sym-1521438"></a>

## FShaderType::GetShaderTypesByFilenameFilter

Source/Runtime/RenderCore/Private/Shader.cpp, строка 386 · function

```
TArray<const FShaderType * > FShaderType::GetShaderTypesByFilenameFilter(const TFunction<bool (const TCHAR *)> & InFilenameFilter)
```

AST · строки 386–398

```
388 Объявляет — TArray<const FShaderType*> OutShaders;
389 Цикл — for (TLinkedList<FShaderType*>::TIterator It(GetTypeList()); It; It.Next())
391   Объявляет — const FShaderType* Type = *It;
392   Если (InFilenameFilter(Type->GetShaderFilename()))
394     Вызывает OutShaders.Add(Type)
397 Возвращает OutShaders
```

<a id="sym-1521439"></a>

## FShaderType::GetNameToTypeMap

Source/Runtime/RenderCore/Private/Shader.cpp, строка 400 · function

```
TMap<FHashedName,FShaderType * > & FShaderType::GetNameToTypeMap()
```

Границы Ctags · строки 400–404

```
402 Объявляет — static TMap<FHashedName, FShaderType*> ShaderNameToTypeMap;
403 Возвращает ShaderNameToTypeMap
```

<a id="sym-1521440"></a>

## FShaderType::GetSortedTypes

Source/Runtime/RenderCore/Private/Shader.cpp, строка 406 · function

```
const TArray<FShaderType * > & FShaderType::GetSortedTypes(EShaderTypeForDynamicCast Type)
```

Возвращает результат GetSortedShaderTypes с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–409

```
408 Возвращает GetSortedShaderTypes(Type)
```

<a id="sym-1521441"></a>

## operator <<

Source/Runtime/RenderCore/Private/Shader.cpp, строка 411 · function

```
FArchive & operator <<(FArchive & Ar,FShaderType * & Ref)
```

Границы Ctags · строки 411–441

```
413 Если (Ar.IsSaving())
415   Объявляет — FName ShaderTypeName = Ref ? FName(Ref->Name) : NAME_None;
416   Операция — Ar << ShaderTypeName
418 Иначе
418   Если (Ar.IsLoading())
420     Объявляет — FName ShaderTypeName = NAME_None;
421     Операция — Ar << ShaderTypeName
423     Записывает в Ref значение NULL
425     Если (ShaderTypeName != NAME_None)
428       Объявляет — FShaderType** ShaderType = FShaderType::GetNameToTypeMap().Find(ShaderTypeName);
429       Если (ShaderType)
432         Записывает в Ref значение *ShaderType
434       Иначе
436         Вызывает UE_LOGF(LogShaders, Verbose, "ShaderType '%ls' dependency was not found.", *ShaderTypeName.ToString())
440 Возвращает Ar
```

<a id="sym-1521442"></a>

## FShaderType::ConstructForDeserialization

Source/Runtime/RenderCore/Private/Shader.cpp, строка 443 · function

```
FShader * FShaderType::ConstructForDeserialization() const
```

AST · строки 443–446

```
445 Возвращает (*ConstructSerializedRef)()
```

<a id="sym-1521443"></a>

## FShaderType::ConstructCompiled

Source/Runtime/RenderCore/Private/Shader.cpp, строка 448 · function

```
FShader * FShaderType::ConstructCompiled(const FShader::CompiledShaderInitializerType & Initializer) const
```

AST · строки 448–451

```
450 Возвращает (*ConstructCompiledRef)(Initializer)
```

<a id="sym-1521444"></a>

## ShouldCompileShaderFrequency

Source/Runtime/RenderCore/Private/Shader.cpp, строка 453 · function

```
bool ShouldCompileShaderFrequency(EShaderFrequency Frequency,EShaderPlatform ShaderPlatform)
```

AST · строки 453–461

```
455 Если (IsMobilePlatform(ShaderPlatform))
457   Возвращает Frequency == SF_Vertex || Frequency == SF_Pixel || Frequency == SF_Compute
460 Возвращает true
```

<a id="sym-1521445"></a>

## FShaderType::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/Shader.cpp, строка 463 · function

```
bool FShaderType::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters) const
```

AST · строки 463–466

```
465 Возвращает ShouldCompileShaderFrequency((EShaderFrequency)Frequency, Parameters.Platform) && (*ShouldCompilePermutationRef)(Parameters)
```

<a id="sym-1521446"></a>

## FShaderType::ShouldPrecachePermutation

Source/Runtime/RenderCore/Private/Shader.cpp, строка 468 · function

```
EShaderPermutationPrecacheRequest FShaderType::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters) const
```

AST · строки 468–471

```
470 Возвращает ShouldCompileShaderFrequency((EShaderFrequency)Frequency, Parameters.Platform) ? (*ShouldPrecachePermutationRef)(Parameters) : EShaderPermutationPrecacheRequest::NotUsed
```

<a id="sym-1521447"></a>

## FShaderType::IsSpecialization

Source/Runtime/RenderCore/Private/Shader.cpp, строка 473 · function

```
bool FShaderType::IsSpecialization(const int32 PermutationId) const
```

AST · строки 473–476

```
475 Возвращает PermutationId != (*GetUnspecializedIdRef)(PermutationId)
```

<a id="sym-1521448"></a>

## FShaderType::GetUnspecializedId

Source/Runtime/RenderCore/Private/Shader.cpp, строка 478 · function

```
int32 FShaderType::GetUnspecializedId(const int32 PermutationId) const
```

AST · строки 478–481

```
480 Возвращает (TotalSpecializationCount > 0) ? (*GetUnspecializedIdRef)(PermutationId) : PermutationId
```

<a id="sym-1521449"></a>

## FShaderType::GetSpecializationValues

Source/Runtime/RenderCore/Private/Shader.cpp, строка 483 · function

```
FSpecializationContainerType FShaderType::GetSpecializationValues(const int32 PermutationId) const
```

AST · строки 483–486

```
485 Возвращает (*GetSpecializationValuesRef)(PermutationId)
```

<a id="sym-1521450"></a>

## FShaderType::GetShaderBindingLayout

Source/Runtime/RenderCore/Private/Shader.cpp, строка 488 · function

```
const FShaderBindingLayout * FShaderType::GetShaderBindingLayout(const FShaderPermutationParameters & Parameters) const
```

AST · строки 488–491

```
490 Возвращает (*GetShaderBindingLayoutTypeRef)(Parameters)
```

<a id="sym-1521451"></a>

## FShaderType::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/Shader.cpp, строка 496 · function

```
void FShaderType::ModifyCompilationEnvironment(const FShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 496–562

```
498 Вызывает (*ModifyCompilationEnvironmentRef)(Parameters, OutEnvironment)
500 Записывает в OutEnvironment.ShaderBindingLayout значение GetShaderBindingLayout(Parameters)
501 Если (OutEnvironment.ShaderBindingLayout)
504   Записывает в OutEnvironment.RHIShaderBindingLayout значение OutEnvironment.ShaderBindingLayout->RHILayout
507 Если (Frequency == SF_RayHitGroup)
512 Иначе
515   Вызывает OutEnvironment.SetDefine(FunctionName, FunctionName)
518 Ветка препроцессора — #if RHI_RAYTRACING
519   Объявляет — ERayTracingPayloadType RayTracingPayloadType = GetRayTracingPayloadType(Parameters.PermutationId);
520   Выбор ветви — switch (Frequency)
522     Ветка SF_RayGen
525       Вызывает checkf(RayTracingPayloadType != ERayTracingPayloadType::None, TEXT("Raygen shader %s did not declare which payload type(s) it uses. Make sure you override GetRayTracingPayloadType()"), Name)
526       Выходит из ближайшего цикла или switch — break;
528     Ветка SF_RayHitGroup
529     Ветка SF_RayMiss
530     Ветка SF_RayCallable
533       Вызывает checkf(RayTracingPayloadType != ERayTracingPayloadType::None, TEXT("Raytracing shader %s did not declare which payload type(s) it uses. Make sure you override GetRayTracingPayloadType()"), Name)
534       Вызывает checkf(FMath::CountBits(static_cast<uint32>(RayTracingPayloadType)) == 1, TEXT("Raytracing shader %s did not declare a unique payload type. Only one payload type is supported for this shader frequency."), Name)
535       Выходит из ближайшего цикла или switch — break;
537     Ветка default
540       Вызывает checkf(RayTracingPayloadType == ERayTracingPayloadType::None, TEXT("Non-Raytracing shader %s declared a payload type!"), Name)
541       Выходит из ближайшего цикла или switch — break;
544   Если (RayTracingPayloadType != ERayTracingPayloadType::None)
546     Вызывает checkf(IsRayTracingPayloadRegistered(RayTracingPayloadType), TEXT("Raytracing shader %s is using a payload type (%u) which was never registered"), Name, EnumToUnderlyingType(RayTracingPayloadType))
548     Вызывает OutEnvironment.SetDefineAndCompileArgument(TEXT("RT_PAYLOAD_TYPE"), static_cast<uint32>(RayTracingPayloadType))
549     Вызывает OutEnvironment.SetDefineAndCompileArgument(TEXT("RT_PAYLOAD_MAX_SIZE"), GetRayTracingPayloadTypeMaxSize(RayTracingPayloadType))
551     Если ( (uint32(RayTracingPayloadType) & uint32(ERayTracingPayloadType::RayTracingMaterial)) || (uint32(RayTracingPayloadType) & uint32(ERayTracingPayloadType::GPULightmass)) )
558       Вызывает OutEnvironment.SetDefine(TEXT("SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL"), 1)
```

<a id="sym-1521452"></a>

## FShaderType::ValidateCompiledResult

Source/Runtime/RenderCore/Private/Shader.cpp, строка 564 · function

```
bool FShaderType::ValidateCompiledResult(EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutError) const
```

AST · строки 564–567

```
566 Возвращает (*ValidateCompiledResultRef)(Platform, ParameterMap, OutError)
```

<a id="sym-1521453"></a>

## FShaderType::GetOverrideJobPriority

Source/Runtime/RenderCore/Private/Shader.cpp, строка 569 · function

```
EShaderCompileJobPriority FShaderType::GetOverrideJobPriority() const
```

AST · строки 569–572

```
571 Возвращает (*GetOverrideJobPriorityRef)()
```

<a id="sym-1521454"></a>

## FShaderType::UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Private/Shader.cpp, строка 574 · function

```
void FShaderType::UpdateReferencedUniformBufferNames(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

AST · строки 574–578

```
576 Вызывает ReferencedUniformBuffers.Empty()
577 Вызывает GenerateReferencedUniformBuffers(SourceFilename, Name, ShaderFileToUniformBufferVariables, ReferencedUniformBuffers)
```

<a id="sym-1521455"></a>

## FShaderType::GetPermutationIdString

Source/Runtime/RenderCore/Private/Shader.cpp, строка 580 · function

```
FString FShaderType::GetPermutationIdString(int32 PermutationId,bool bFullNames) const
```

AST · строки 580–590

```
583 Если (GetPermutationIdStringRef)
585   Объявляет — FString PermutationIdentifier;
586   Вызывает (*GetPermutationIdStringRef)(PermutationId, PermutationIdentifier, bFullNames)
587   Возвращает PermutationIdentifier
589 Возвращает FString()
```

<a id="sym-1521456"></a>

## FShaderType::GetRayTracingPayloadType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 593 · function

```
ERayTracingPayloadType FShaderType::GetRayTracingPayloadType(const int32 PermutationId) const
```

AST · строки 593–600

```
595 Ветка препроцессора — #if RHI_RAYTRACING
596   Возвращает (*GetRayTracingPayloadTypeRef)(PermutationId)
597   Ветка препроцессора — #else
598     Возвращает static_cast<ERayTracingPayloadType>(0)
```

<a id="sym-1521457"></a>

## FShaderType::GetSourceHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 602 · function

```
const FSHAHash & FShaderType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

Границы Ctags · строки 602–605

```
604 Возвращает GetShaderFileHash(GetShaderFilename(), ShaderPlatform)
```

<a id="sym-1521458"></a>

## FShaderType::Initialize

Source/Runtime/RenderCore/Private/Shader.cpp, строка 607 · function

```
void FShaderType::Initialize(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

AST · строки 607–649

```
609 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderType::Initialize)
611 Ветка препроцессора — #if WITH_EDITOR
613   Если (!FPlatformProperties::RequiresCookedData())
615     Ветка препроцессора — #if UE_BUILD_DEBUG
616       Объявляет — TArray<FShaderType*> UniqueShaderTypes;
618     Объявляет — TArray<UE::Tasks::TTask<void>> Tasks;
619     Вызывает Tasks.Reserve(FShaderType::GetNameToTypeMap().Num())
621     Цикл — for(TLinkedList<FShaderType*>::TIterator It(FShaderType::GetTypeList()); It; It.Next())
623       Объявляет — FShaderType* Type = *It;
624       Ветка препроцессора — #if UE_BUILD_DEBUG
625         Вызывает UniqueShaderTypes.Add(Type)
627       Вызывает Tasks.Emplace( UE::Tasks::Launch( TEXT("UpdateReferencedUniformBufferNames"), [Type, &ShaderFileToUniformBufferVariables]() mutable { Type->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables); } ) )
637     Вызывает UE::Tasks::Wait(Tasks)
639     Ветка препроцессора — #if UE_BUILD_DEBUG
641       Вызывает UniqueShaderTypes.Sort([](const FShaderType& A, const FShaderType& B) { return (SIZE_T)&A < (SIZE_T)&B; })
642       Цикл — for (int32 Index = 1; Index < UniqueShaderTypes.Num(); ++Index)
644         Вызывает checkf(UniqueShaderTypes[Index - 1] != UniqueShaderTypes[Index], TEXT("Duplicated FShader type name %s found, please rename one of them!"), UniqueShaderTypes[Index]->GetName())
```

<a id="sym-1521459"></a>

## FShaderType::Initialize::__anon4e6db8a20602

Source/Runtime/RenderCore/Private/Shader.cpp, строка 631 · function

```
FShaderType::Initialize::__anon4e6db8a20602()
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [Type, &ShaderFileToUniformBufferVariables]
632 Вызывает Type->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables)
```

<a id="sym-1521460"></a>

## FShaderType::Initialize::__anon4e6db8a20702

Source/Runtime/RenderCore/Private/Shader.cpp, строка 641 · function

```
FShaderType::Initialize::__anon4e6db8a20702(const FShaderType& A, const FShaderType& B)
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — []
641 Возвращает (SIZE_T)&A < (SIZE_T)&B
```

<a id="sym-1521461"></a>

## FShaderMapPointerTable::AddIndexedPointer

Source/Runtime/RenderCore/Private/Shader.cpp, строка 651 · function

```
int32 FShaderMapPointerTable::AddIndexedPointer(const FTypeLayoutDesc & TypeDesc,void * Ptr)
```

AST · строки 651–657

```
653 Объявляет — int32 Index = INDEX_NONE;
654 Если (ShaderTypes.TryAddIndexedPtr(TypeDesc, Ptr, Index))
654   Возвращает Index
655 Если (VFTypes.TryAddIndexedPtr(TypeDesc, Ptr, Index))
655   Возвращает Index
656 Возвращает Index
```

<a id="sym-1521462"></a>

## FShaderMapPointerTable::GetIndexedPointer

Source/Runtime/RenderCore/Private/Shader.cpp, строка 659 · function

```
void * FShaderMapPointerTable::GetIndexedPointer(const FTypeLayoutDesc & TypeDesc,uint32 i) const
```

AST · строки 659–665

```
661 Объявляет — void* Ptr = nullptr;
662 Если (ShaderTypes.TryGetIndexedPtr(TypeDesc, i, Ptr))
662   Возвращает Ptr
663 Если (VFTypes.TryGetIndexedPtr(TypeDesc, i, Ptr))
663   Возвращает Ptr
664 Возвращает Ptr
```

<a id="sym-1521463"></a>

## FShaderMapPointerTable::SaveToArchive

Source/Runtime/RenderCore/Private/Shader.cpp, строка 667 · function

```
void FShaderMapPointerTable::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

AST · строки 667–690

```
669 Вызывает FPointerTableBase::SaveToArchive(Ar, LayoutParams, FrozenObject)
671 Объявляет — int32 NumTypes = ShaderTypes.Num();
672 Объявляет — int32 NumVFTypes = VFTypes.Num();
674 Операция — Ar << NumTypes
675 Операция — Ar << NumVFTypes
677 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
679   Объявляет — const FShaderType* Type = ShaderTypes.GetIndexedPointer(TypeIndex);
680   Объявляет — FHashedName TypeName = Type->GetHashedName();
681   Операция — Ar << TypeName
684 Цикл — for (int32 VFTypeIndex = 0; VFTypeIndex < NumVFTypes; ++VFTypeIndex)
686   Объявляет — const FVertexFactoryType* VFType = VFTypes.GetIndexedPointer(VFTypeIndex);
687   Объявляет — FHashedName TypeName = VFType->GetHashedName();
688   Операция — Ar << TypeName
```

<a id="sym-1521464"></a>

## FShaderMapPointerTable::LoadFromArchive

Source/Runtime/RenderCore/Private/Shader.cpp, строка 692 · function

```
bool FShaderMapPointerTable::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

AST · строки 692–723

```
694 Вызывает SCOPED_LOADTIMER(FShaderMapPointerTable_LoadFromArchive)
696 Объявляет — const bool bResult = FPointerTableBase::LoadFromArchive(Ar, LayoutParams, FrozenObject);
698 Объявляет — int32 NumTypes = 0;
699 Объявляет — int32 NumVFTypes = 0;
701 Операция — Ar << NumTypes
702 Операция — Ar << NumVFTypes
704 Вызывает ShaderTypes.Empty(NumTypes)
705 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumTypes; ++TypeIndex)
707   Объявляет — FHashedName TypeName;
708   Операция — Ar << TypeName
709   Объявляет — FShaderType* Type = FindShaderTypeByName(TypeName);
710   Вызывает ShaderTypes.LoadIndexedPointer(Type)
713 Вызывает VFTypes.Empty(NumVFTypes)
714 Цикл — for (int32 VFTypeIndex = 0; VFTypeIndex < NumVFTypes; ++VFTypeIndex)
716   Объявляет — FHashedName TypeName;
717   Операция — Ar << TypeName
718   Объявляет — FVertexFactoryType* VFType = FVertexFactoryType::GetVFByName(TypeName);
719   Вызывает VFTypes.LoadIndexedPointer(VFType)
722 Возвращает bResult
```

<a id="sym-1521465"></a>

## FShaderCompiledShaderInitializerType::FShaderCompiledShaderInitializerType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 725 · function

```
FShaderCompiledShaderInitializerType::FShaderCompiledShaderInitializerType(const FShaderType * InType,const FShaderType::FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InMaterialShaderMapHash,const FShaderPipelineType * InShaderPipeline,const FVertexFactoryType * InVertexFactoryType)
```

AST · строки 725–749

```
734 Инициализирует — : Type(InType) , Parameters(InParameters) , Target(CompilerOutput.Target) , Code(CompilerOutput.ShaderCode.GetReadView()) , ParameterMap(CompilerOutput.ParameterMap) , OutputHash(CompilerOutput.OutputHash) , MaterialShaderMapHash(InMaterialShaderMapHash) , ShaderPipeline(InShaderPipeline) , VertexFactoryType(InVertexFactoryType) , NumInstructions(CompilerOutput.NumInstructions) , NumTextureSamplers(CompilerOutput.NumTextureSamplers) , CodeSize(CompilerOutput.ShaderCode.GetShaderCodeSize()) , PermutationId(InPermutationId) , ShaderStatistics(CompilerOutput.ShaderStatistics)
748 Пустое тело функции.
```

<a id="sym-1521466"></a>

## FShader::FShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 755 · function

```
FShader::FShader()
```

AST · строки 755–765

```
757 Инициализирует — : Target((EShaderFrequency)0, GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]) , ResourceIndex(INDEX_NONE) #if WITH_EDITORONLY_DATA , NumInstructions(0u) , NumTextureSamplers(0u) , CodeSize(0u)
764 Пустое тело функции.
```

<a id="sym-1521467"></a>

## FShader::FShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 770 · function

```
FShader::FShader(const CompiledShaderInitializerType & Initializer)
```

AST · строки 770–816

```
771 Инициализирует — : Type(const_cast<FShaderType*>(Initializer.Type)) // TODO - remove const_cast, make TIndexedPtr work with 'const' , VFType(const_cast<FVertexFactoryType*>(Initializer.VertexFactoryType)) , Target(Initializer.Target) , ResourceIndex(INDEX_NONE) #if WITH_EDITORONLY_DATA , NumInstructions(Initializer.NumInstructions) , NumTextureSamplers(Initializer.NumTextureSamplers) , CodeSize(Initializer.CodeSize)
781 Вызывает checkSlow(Initializer.OutputHash != FShaderHash())
784 Операция — static_assert(sizeof(SortKey) <= sizeof(Initializer.OutputHash.Hash));
785 Вызывает FMemory::Memcpy(&SortKey, &Initializer.OutputHash.Hash, sizeof(SortKey))
787 Ветка препроцессора — #if WITH_EDITORONLY_DATA
788   Записывает в OutputHash значение Initializer.OutputHash
792   Записывает в SourceHash значение Initializer.Type->GetSourceHash(Initializer.Target.GetPlatform())
794   Если (Initializer.VertexFactoryType)
797     Записывает в VFSourceHash значение Initializer.VertexFactoryType->GetSourceHash(Initializer.Target.GetPlatform())
801 Вызывает BuildParameterMapInfo(Initializer.ParameterMap.GetParameterMap())
804 Цикл — for (TLinkedList<FShaderParametersMetadata*>::TIterator StructIt(FShaderParametersMetadata::GetStructList()); StructIt; StructIt.Next())
806   Если (Initializer.ParameterMap.ContainsParameterAllocation(StructIt->GetShaderVariableName()))
808     Вызывает UniformBufferParameterStructs.Add(StructIt->GetShaderVariableHashedName())
809     Объявляет — FShaderUniformBufferParameter& Parameter = UniformBufferParameters.AddDefaulted_GetRef();
810     Вызывает Parameter.Bind(Initializer.ParameterMap, StructIt->GetShaderVariableName(), SPF_Mandatory)
```

<a id="sym-1521468"></a>

## FShader::~FShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 818 · function

```
FShader::~FShader()
```

AST · строки 818–820

```
819 Пустое тело функции.
```

<a id="sym-1521469"></a>

## FShader::Finalize

Source/Runtime/RenderCore/Private/Shader.cpp, строка 822 · function

```
void FShader::Finalize(const FShaderMapResourceCode * Code)
```

AST · строки 822–828

```
824 Объявляет — const FShaderHash& Hash = GetOutputHash();
825 Объявляет — const int32 NewResourceIndex = Code->FindShaderIndex(Hash);
826 Вызывает checkf(NewResourceIndex != INDEX_NONE, TEXT("Missing shader code %s"), *Hash.ToString())
827 Записывает в ResourceIndex значение NewResourceIndex
```

<a id="sym-1521470"></a>

## CityHashArray

Source/Runtime/RenderCore/Private/Shader.cpp, строка 831 · function

```
void CityHashArray(uint64 & Hash,const TMemoryImageArray<TType> & Array)
```

AST · строки 831–836

```
833 Объявляет — const int32 ArrayNum = Array.Num();
834 Вызывает CityHash64WithSeed((const char*)&ArrayNum, sizeof(ArrayNum), Hash)
835 Вызывает CityHash64WithSeed((const char*)Array.GetData(), Array.Num() * sizeof(TType), Hash)
```

<a id="sym-1521471"></a>

## FShader::BuildParameterMapInfo

Source/Runtime/RenderCore/Private/Shader.cpp, строка 838 · function

```
void FShader::BuildParameterMapInfo(const TMap<FString,FParameterAllocation> & ParameterMap)
```

AST · строки 838–953

```
840 Объявляет — uint32 UniformCount = 0;
841 Объявляет — uint32 SamplerCount = 0;
842 Объявляет — uint32 SRVCount = 0;
844 Цикл — for (TMap<FString, FParameterAllocation>::TConstIterator ParameterIt(ParameterMap); ParameterIt; ++ParameterIt)
846   Объявляет — const FParameterAllocation& ParamValue = ParameterIt.Value();
848   Выбор ветви — switch (ParamValue.Type)
850     Ветка EShaderParameterType::UniformBuffer
851       Операция — UniformCount++
852       Выходит из ближайшего цикла или switch — break;
853     Ветка EShaderParameterType::BindlessSampler
854     Ветка EShaderParameterType::Sampler
855       Операция — SamplerCount++
856       Выходит из ближайшего цикла или switch — break;
857     Ветка EShaderParameterType::BindlessSRV
858     Ветка EShaderParameterType::SRV
859       Операция — SRVCount++
860       Выходит из ближайшего цикла или switch — break;
864 Вызывает ParameterMapInfo.UniformBuffers.Empty(UniformCount)
865 Вызывает ParameterMapInfo.TextureSamplers.Empty(SamplerCount)
866 Вызывает ParameterMapInfo.SRVs.Empty(SRVCount)
868 Объявляет — auto GetResourceParameterMap = [this](EShaderParameterType ParameterType) -> TMemoryImageArray<FShaderResourceParameterInfo>* { switch (ParameterType) { case EShaderParameterType::Sampler: return &ParameterMapInfo.TextureSamplers; case EShaderParameterType::SRV: return &ParameterMapInfo.SRVs; case EShaderParameterType::BindlessSRV: return &ParameterMapInfo.SRVs; case EShaderParameterType::BindlessSampler: return &ParameterMapInfo.TextureSamplers; default: return nullptr; } };
885 Цикл — for (TMap<FString, FParameterAllocation>::TConstIterator ParameterIt(ParameterMap); ParameterIt; ++ParameterIt)
887   Объявляет — const FParameterAllocation& ParamValue = ParameterIt.Value();
889   Если (ParamValue.Type == EShaderParameterType::LooseData)
891     Объявляет — bool bAddedToExistingBuffer = false;
893     Цикл — for (int32 LooseParameterBufferIndex = 0; LooseParameterBufferIndex < ParameterMapInfo.LooseParameterBuffers.Num(); LooseParameterBufferIndex++)
895       Объявляет — FShaderLooseParameterBufferInfo& LooseParameterBufferInfo = ParameterMapInfo.LooseParameterBuffers[LooseParameterBufferIndex];
897       Если (LooseParameterBufferInfo.BaseIndex == ParamValue.BufferIndex)
899         Вызывает LooseParameterBufferInfo.Parameters.Emplace(ParamValue.BaseIndex, ParamValue.Size)
900         Обновляет LooseParameterBufferInfo.Size операцией += с ParamValue.Size
901         Записывает в bAddedToExistingBuffer значение true
905     Если (!bAddedToExistingBuffer)
907       Объявляет — FShaderLooseParameterBufferInfo NewParameterBufferInfo(ParamValue.BufferIndex, ParamValue.Size);
909       Вызывает NewParameterBufferInfo.Parameters.Emplace(ParamValue.BaseIndex, ParamValue.Size)
911       Вызывает ParameterMapInfo.LooseParameterBuffers.Add(NewParameterBufferInfo)
914   Иначе
914     Если (ParamValue.Type == EShaderParameterType::UniformBuffer)
916       Вызывает ParameterMapInfo.UniformBuffers.Emplace(ParamValue.BufferIndex)
918     Иначе
918       Если (TMemoryImageArray<FShaderResourceParameterInfo>* ParameterInfoArray = GetResourceParameterMap(ParamValue.Type))
920         Вызывает ParameterInfoArray->Emplace(ParamValue.BaseIndex, ParamValue.BufferIndex, ParamValue.Type)
924 Перебор — for (FShaderLooseParameterBufferInfo& Info : ParameterMapInfo.LooseParameterBuffers)
926   Вызывает Info.Parameters.Sort()
928 Вызывает ParameterMapInfo.LooseParameterBuffers.Sort()
929 Вызывает ParameterMapInfo.UniformBuffers.Sort()
930 Вызывает ParameterMapInfo.TextureSamplers.Sort()
931 Вызывает ParameterMapInfo.SRVs.Sort()
933 Объявляет — uint64 Hash = 0;
936 Объявляет — const auto CityHashValue = [&](auto Value) { CityHash64WithSeed((const char*)&Value, sizeof(Value), Hash); };
941 Перебор — for (FShaderLooseParameterBufferInfo& Info : ParameterMapInfo.LooseParameterBuffers)
943   Вызывает CityHashValue(Info.BaseIndex)
944   Вызывает CityHashValue(Info.Size)
945   Вызывает CityHashArray(Hash, Info.Parameters)
947 Вызывает CityHashArray(Hash, ParameterMapInfo.UniformBuffers)
948 Вызывает CityHashArray(Hash, ParameterMapInfo.TextureSamplers)
949 Вызывает CityHashArray(Hash, ParameterMapInfo.SRVs)
952 Записывает в ParameterMapInfo.Hash значение Hash
```

<a id="sym-1521472"></a>

## FShader::BuildParameterMapInfo::__anon4e6db8a20802

Source/Runtime/RenderCore/Private/Shader.cpp, строка 869 · function

```
TMemoryImageArray<FShaderResourceParameterInfo> * FShader::BuildParameterMapInfo::__anon4e6db8a20802(EShaderParameterType ParameterType)
```

Лямбда AST · строки 869–883

```
868 Захват лямбды — [this]
870 Выбор ветви — switch (ParameterType)
872   Ветка EShaderParameterType::Sampler
873     Возвращает &ParameterMapInfo.TextureSamplers
874   Ветка EShaderParameterType::SRV
875     Возвращает &ParameterMapInfo.SRVs
876   Ветка EShaderParameterType::BindlessSRV
877     Возвращает &ParameterMapInfo.SRVs
878   Ветка EShaderParameterType::BindlessSampler
879     Возвращает &ParameterMapInfo.TextureSamplers
880   Ветка default
881     Возвращает nullptr
```

<a id="sym-1521473"></a>

## FShader::BuildParameterMapInfo::__anon4e6db8a20902

Source/Runtime/RenderCore/Private/Shader.cpp, строка 937 · function

```
FShader::BuildParameterMapInfo::__anon4e6db8a20902(auto Value)
```

Лямбда AST · строки 937–939

```
936 Захват лямбды — [&]
938 Вызывает CityHash64WithSeed((const char*)&Value, sizeof(Value), Hash)
```

<a id="sym-1521474"></a>

## FShader::GetOutputHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 955 · function

```
const FShaderHash & FShader::GetOutputHash() const
```

Границы Ctags · строки 955–963

```
957 Ветка препроцессора — #if WITH_EDITORONLY_DATA
958   Возвращает OutputHash
959   Ветка препроцессора — #else
960     Объявляет — static const FShaderHash DefaultOutputHash;
961     Возвращает DefaultOutputHash
```

<a id="sym-1521475"></a>

## FShader::GetHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 965 · function

```
const FSHAHash & FShader::GetHash() const
```

Границы Ctags · строки 965–972

```
967 Ветка препроцессора — #if WITH_EDITORONLY_DATA
968   Возвращает SourceHash
969   Ветка препроцессора — #else
970     Возвращает ShaderSourceDefaultHash
```

<a id="sym-1521476"></a>

## FShader::GetVertexFactoryHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 974 · function

```
const FSHAHash & FShader::GetVertexFactoryHash() const
```

Границы Ctags · строки 974–981

```
976 Ветка препроцессора — #if WITH_EDITORONLY_DATA
977   Возвращает VFSourceHash
978   Ветка препроцессора — #else
979     Возвращает ShaderSourceDefaultHash
```

<a id="sym-1521477"></a>

## GetTypeLayoutDesc

Source/Runtime/RenderCore/Private/Shader.cpp, строка 983 · function

```
const FTypeLayoutDesc & GetTypeLayoutDesc(const FPointerTableBase * PtrTable,const FShader & Shader)
```

Границы Ctags · строки 983–988

```
985 Объявляет — const FShaderType* Type = Shader.GetType(PtrTable);
986 Вызывает checkf(Type, TEXT("FShaderType is missing"))
987 Возвращает Type->GetLayout()
```

<a id="sym-1521478"></a>

## FShader::FindAutomaticallyBoundUniformBufferStruct

Source/Runtime/RenderCore/Private/Shader.cpp, строка 990 · function

```
const FShaderParametersMetadata * FShader::FindAutomaticallyBoundUniformBufferStruct(int32 BaseIndex) const
```

AST · строки 990–1002

```
992 Цикл — for (int32 i = 0; i < UniformBufferParameters.Num(); i++)
994   Если (UniformBufferParameters[i].GetBaseIndex() == BaseIndex)
996     Объявляет — FShaderParametersMetadata** Parameters = FShaderParametersMetadata::GetNameStructMap().Find(UniformBufferParameterStructs[i]);
997     Возвращает Parameters ? *Parameters : nullptr
1001 Возвращает nullptr
```

<a id="sym-1521479"></a>

## FShader::DumpDebugInfo

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1004 · function

```
void FShader::DumpDebugInfo(const FShaderMapPointerTable & InPtrTable)
```

AST · строки 1004–1015

```
1006 Объявляет — FVertexFactoryType* VertexFactoryType = GetVertexFactoryType(InPtrTable);
1008 Вызывает UE_LOGF(LogConsoleResponse, Display, "      FShader  :Frequency %ls", GetShaderFrequencyString(GetFrequency()))
1009 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :Target %ls", *LegacyShaderPlatformToShaderFormat(GetShaderPlatform()).ToString())
1010 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :VFType %ls", VertexFactoryType ? VertexFactoryType->GetName() : TEXT("null"))
1011 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :Type %ls", GetType(InPtrTable)->GetName())
1012 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :SourceHash %ls", *GetHash().ToString())
1013 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :VFSourceHash %ls", *GetVertexFactoryHash().ToString())
1014 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :OutputHash %ls", *GetOutputHash().ToString())
```

<a id="sym-1521480"></a>

## FShader::SaveShaderStableKeys

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1018 · function

```
void FShader::SaveShaderStableKeys(const FShaderMapPointerTable & InPtrTable,EShaderPlatform TargetShaderPlatform,int32 PermutationId,const FStableShaderKeyAndValue & InSaveKeyVal)
```

AST · строки 1018–1038

```
1020 Если ((TargetShaderPlatform == EShaderPlatform::SP_NumPlatforms || GetShaderPlatform() == TargetShaderPlatform) && FShaderLibraryCooker::NeedsShaderStableKeys(TargetShaderPlatform))
1023   Объявляет — FShaderType* ShaderType = GetType(InPtrTable);
1024   Объявляет — FVertexFactoryType* VertexFactoryType = GetVertexFactoryType(InPtrTable);
1026   Объявляет — FStableShaderKeyAndValue SaveKeyVal(InSaveKeyVal);
1027   Записывает в SaveKeyVal.TargetFrequency значение FName(GetShaderFrequencyString(GetFrequency()))
1028   Записывает в SaveKeyVal.TargetPlatform значение LegacyShaderPlatformToShaderFormat(GetShaderPlatform())
1029   Записывает в SaveKeyVal.VFType значение FName(VertexFactoryType ? VertexFactoryType->GetName() : TEXT("null"))
1030   Записывает в SaveKeyVal.PermutationId значение FName(*FString::Printf(TEXT("Perm_%d"), PermutationId))
1031   Записывает в SaveKeyVal.OutputHash значение GetOutputHash()
1032   Если (ShaderType)
1034     Вызывает ShaderType->GetShaderStableKeyParts(SaveKeyVal)
1036   Вызывает FShaderLibraryCooker::AddShaderStableKeyValue(GetShaderPlatform(), SaveKeyVal)
```

<a id="sym-1521481"></a>

## GetSortedShaderPipelineTypes

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1043 · function

```
TArray<FShaderPipelineType * > & GetSortedShaderPipelineTypes(FShaderType::EShaderTypeForDynamicCast Type)
```

Границы Ctags · строки 1043–1047

```
1045 Объявляет — static TArray<FShaderPipelineType*> SortedTypes[(uint32)FShaderType::EShaderTypeForDynamicCast::NumShaderTypes];
1046 Возвращает SortedTypes[(uint32)Type]
```

<a id="sym-1521482"></a>

## FShaderPipelineType::FShaderPipelineType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1049 · function

```
FShaderPipelineType::FShaderPipelineType(const TCHAR * InName,const FShaderType * InVertexOrMeshShader,const FShaderType * InGeometryOrAmplificationShader,const FShaderType * InPixelShader,bool bInIsMeshPipeline,bool bInShouldOptimizeUnusedOutputs)
```

AST с фрагментами · строки 1049–1110

```
1055 Инициализирует — : Name(InName), TypeName(Name), HashedName(TypeName), HashedPrimaryShaderFilename(InVertexOrMeshShader->GetShaderFilename()), GlobalListLink(this), bShouldOptimizeUnusedOutputs(bInShouldOptimizeUnusedOutputs)
1063 Вызывает checkf(Name && *Name, TEXT("Shader Pipeline Type requires a valid Name!"))
1065 Вызывает checkf(InVertexOrMeshShader, TEXT("A Shader Pipeline always requires a Vertex or Mesh Shader"))
1068 Вызывает check(FCString::Strlen(InName) < NAME_SIZE)
1070 Вызывает FMemory::Memzero(AllStages)
1072 Если (InPixelShader)
1074   Вызывает check(InPixelShader->GetTypeForDynamicCast() == InVertexOrMeshShader->GetTypeForDynamicCast())
1075   Вызывает Stages.Add(InPixelShader)
1076   Записывает в AllStages[SF_Pixel] значение InPixelShader
1079 Если (InGeometryOrAmplificationShader)
1081   Вызывает check(InGeometryOrAmplificationShader->GetTypeForDynamicCast() == InVertexOrMeshShader->GetTypeForDynamicCast())
1082   Вызывает Stages.Add(InGeometryOrAmplificationShader)
1083   Записывает в AllStages[bInIsMeshPipeline ? SF_Amplification : SF_Geometry] значение InGeometryOrAmplificationShader
1085 Вызывает Stages.Add(InVertexOrMeshShader)
1086 Записывает в AllStages[bInIsMeshPipeline ? SF_Mesh : SF_Vertex] значение InVertexOrMeshShader
1088 Цикл — for (uint32 FrequencyIndex = 0; FrequencyIndex < SF_NumStandardFrequencies; ++FrequencyIndex)
1090   Если (const FShaderType* ShaderType = AllStages[FrequencyIndex])
1092     Вызывает checkf(ShaderType->GetPermutationCount() == 1, TEXT("Shader '%s' has multiple shader permutations. Shader pipelines only support a single permutation."), ShaderType->GetName())
1096 Объявляет — static uint32 TypeHashCounter = 0;
1097 Операция — ++TypeHashCounter
1098 Записывает в HashIndex значение TypeHashCounter
1100 Вызывает GlobalListLink.LinkHead(GetTypeList())
1101 Вызывает GetNameToTypeMap().Add(HashedName, this)
1103 Объявляет — TArray<FShaderPipelineType*>& SortedTypes = GetSortedShaderPipelineTypes(InVertexOrMeshShader->GetTypeForDynamicCast());
1104 Объявляет — const int32 SortedIndex = Algo::LowerBoundBy(SortedTypes, HashedName, [](const FShaderPipelineType* InType) { return InType->GetHashedName(); });
1105 Вызывает SortedTypes.Insert(this, SortedIndex)
1109 Вызывает checkf(!bInitialized, TEXT("Shader Pipeline was loaded after Engine init, use ELoadingPhase::PostConfigInit on your module to cause it to load earlier."))
```

<a id="sym-1521483"></a>

## FShaderPipelineType::FShaderPipelineType::__anon4e6db8a20a02

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1104 · function

```
FShaderPipelineType::FShaderPipelineType::__anon4e6db8a20a02(const FShaderPipelineType* InType)
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — []
1104 Возвращает InType->GetHashedName()
```

<a id="sym-1521484"></a>

## FShaderPipelineType::~FShaderPipelineType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1112 · function

```
FShaderPipelineType::~FShaderPipelineType()
```

AST · строки 1112–1121

```
1114 Вызывает GetNameToTypeMap().Remove(HashedName)
1115 Вызывает GlobalListLink.Unlink()
1117 Объявляет — TArray<FShaderPipelineType*>& SortedTypes = GetSortedShaderPipelineTypes(AllStages[HasMeshShader() ? SF_Mesh : SF_Vertex]->GetTypeForDynamicCast());
1118 Объявляет — const int32 SortedIndex = Algo::BinarySearchBy(SortedTypes, HashedName, [](const FShaderPipelineType* InType) { return InType->GetHashedName(); });
1119 Вызывает check(SortedIndex != INDEX_NONE)
1120 Вызывает SortedTypes.RemoveAt(SortedIndex)
```

<a id="sym-1521485"></a>

## FShaderPipelineType::~FShaderPipelineType::__anon4e6db8a20b02

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1118 · function

```
FShaderPipelineType::~FShaderPipelineType::__anon4e6db8a20b02(const FShaderPipelineType* InType)
```

Лямбда AST · строки 1118–1118

```
1118 Захват лямбды — []
1118 Возвращает InType->GetHashedName()
```

<a id="sym-1521486"></a>

## FShaderPipelineType::GetNameToTypeMap

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1123 · function

```
TMap<FHashedName,FShaderPipelineType * > & FShaderPipelineType::GetNameToTypeMap()
```

Границы Ctags · строки 1123–1127

```
1125 Объявляет — static TMap<FHashedName, FShaderPipelineType*> GShaderPipelineNameToTypeMap;
1126 Возвращает GShaderPipelineNameToTypeMap
```

<a id="sym-1521487"></a>

## FShaderPipelineType::GetTypeList

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1129 · function

```
TLinkedList<FShaderPipelineType * > * & FShaderPipelineType::GetTypeList()
```

Границы Ctags · строки 1129–1132

```
1131 Возвращает GShaderPipelineList
```

<a id="sym-1521488"></a>

## FShaderPipelineType::GetSortedTypes

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1134 · function

```
const TArray<FShaderPipelineType * > & FShaderPipelineType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast Type)
```

Возвращает результат GetSortedShaderPipelineTypes с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1134–1137

```
1136 Возвращает GetSortedShaderPipelineTypes(Type)
```

<a id="sym-1521489"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilename

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1139 · function

```
TArray<const FShaderPipelineType * > FShaderPipelineType::GetShaderPipelineTypesByFilename(const TCHAR * InFilename,bool bSearchAsRegexFilter)
```

AST · строки 1139–1160

```
1141 Если (bSearchAsRegexFilter)
1143   Объявляет — const FRegexPattern RegexSearch(FString(InFilename).Replace(TEXT("*"), TEXT("(.)*")), ERegexPatternFlags::CaseInsensitive);
1144   Возвращает FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter( [&RegexSearch](const TCHAR* ShaderTypeFilename) -> bool { return FRegexMatcher(RegexSearch, ShaderTypeFilename).FindNext(); } )
1151 Иначе
1153   Возвращает FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter( [InFilename](const TCHAR* ShaderTypeFilename) -> bool { return FPlatformString::Strcmp(InFilename, ShaderTypeFilename) == 0; } )
```

<a id="sym-1521490"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilename::__anon4e6db8a20c02

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1146 · function

```
bool FShaderPipelineType::GetShaderPipelineTypesByFilename::__anon4e6db8a20c02(const TCHAR* ShaderTypeFilename)
```

Лямбда AST · строки 1146–1148

```
1145 Захват лямбды — [&RegexSearch]
1147 Возвращает FRegexMatcher(RegexSearch, ShaderTypeFilename).FindNext()
```

<a id="sym-1521491"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilename::__anon4e6db8a20d02

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1155 · function

```
bool FShaderPipelineType::GetShaderPipelineTypesByFilename::__anon4e6db8a20d02(const TCHAR* ShaderTypeFilename)
```

Лямбда AST · строки 1155–1157

```
1154 Захват лямбды — [InFilename]
1156 Возвращает FPlatformString::Strcmp(InFilename, ShaderTypeFilename) == 0
```

<a id="sym-1521492"></a>

## FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1162 · function

```
TArray<const FShaderPipelineType * > FShaderPipelineType::GetShaderPipelineTypesByFilenameFilter(const TFunction<bool (const TCHAR *)> & InFilenameFilter)
```

AST · строки 1162–1178

```
1164 Объявляет — TArray<const FShaderPipelineType*> PipelineTypes;
1165 Цикл — for (TLinkedList<FShaderPipelineType*>::TIterator It(FShaderPipelineType::GetTypeList()); It; It.Next())
1167   Объявляет — auto* PipelineType = *It;
1168   Перебор — for (auto* ShaderType : PipelineType->Stages)
1170     Если (InFilenameFilter(ShaderType->GetShaderFilename()))
1172       Вызывает PipelineTypes.AddUnique(PipelineType)
1173       Выходит из ближайшего цикла или switch — break;
1177 Возвращает PipelineTypes
```

<a id="sym-1521493"></a>

## FShaderPipelineType::Initialize

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1180 · function

```
void FShaderPipelineType::Initialize()
```

AST · строки 1180–1241

```
1182 Вызывает check(!bInitialized)
1184 Объявляет — TSet<FName> UsedNames;
1186 Ветка препроцессора — #if UE_BUILD_DEBUG
1187   Объявляет — TArray<const FShaderPipelineType*> UniqueShaderPipelineTypes;
1189 Цикл — for (TLinkedList<FShaderPipelineType*>::TIterator It(FShaderPipelineType::GetTypeList()); It; It.Next())
1191   Объявляет — const auto* PipelineType = *It;
1193   Ветка препроцессора — #if UE_BUILD_DEBUG
1194     Вызывает UniqueShaderPipelineTypes.Add(PipelineType)
1198   Цикл — for (int32 Index = 0; Index < SF_NumFrequencies; ++Index)
1200     Вызывает check(!PipelineType->AllStages[Index] || PipelineType->AllStages[Index]->GetFrequency() == (EShaderFrequency)Index)
1203   Объявляет — auto& Stages = PipelineType->GetStages();
1207   Объявляет — const FGlobalShaderType* GlobalType = Stages[0]->GetGlobalShaderType();
1208   Объявляет — const FMeshMaterialShaderType* MeshType = Stages[0]->GetMeshMaterialShaderType();
1209   Объявляет — const FMaterialShaderType* MateriallType = Stages[0]->GetMaterialShaderType();
1210   Цикл — for (int32 Index = 1; Index < Stages.Num(); ++Index)
1212     Если (GlobalType)
1214       Вызывает checkf(Stages[Index]->GetGlobalShaderType(), TEXT("Invalid combination of Shader types on Pipeline %s"), PipelineType->Name)
1216     Иначе
1216       Если (MeshType)
1218         Вызывает checkf(Stages[Index]->GetMeshMaterialShaderType(), TEXT("Invalid combination of Shader types on Pipeline %s"), PipelineType->Name)
1220       Иначе
1220         Если (MateriallType)
1222           Вызывает checkf(Stages[Index]->GetMaterialShaderType(), TEXT("Invalid combination of Shader types on Pipeline %s"), PipelineType->Name)
1226   Объявляет — FName PipelineName = PipelineType->GetFName();
1227   Вызывает checkf(!UsedNames.Contains(PipelineName), TEXT("Two Pipelines with the same name %s found!"), PipelineType->Name)
1228   Вызывает UsedNames.Add(PipelineName)
1231 Ветка препроцессора — #if UE_BUILD_DEBUG
1233   Вызывает UniqueShaderPipelineTypes.Sort([](const FShaderPipelineType& A, const FShaderPipelineType& B) { return (SIZE_T)&A < (SIZE_T)&B; })
1234   Цикл — for (int32 Index = 1; Index < UniqueShaderPipelineTypes.Num(); ++Index)
1236     Вызывает checkf(UniqueShaderPipelineTypes[Index - 1] != UniqueShaderPipelineTypes[Index], TEXT("Duplicated FShaderPipeline type name %s found, please rename one of them!"), UniqueShaderPipelineTypes[Index]->GetName())
1240 Записывает в bInitialized значение true
```

<a id="sym-1521494"></a>

## FShaderPipelineType::Initialize::__anon4e6db8a20e02

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1233 · function

```
FShaderPipelineType::Initialize::__anon4e6db8a20e02(const FShaderPipelineType& A, const FShaderPipelineType& B)
```

Лямбда AST · строки 1233–1233

```
1233 Захват лямбды — []
1233 Возвращает (SIZE_T)&A < (SIZE_T)&B
```

<a id="sym-1521495"></a>

## FShaderPipelineType::GetShaderPipelineTypeByName

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1243 · function

```
const FShaderPipelineType * FShaderPipelineType::GetShaderPipelineTypeByName(const FHashedName & Name)
```

AST · строки 1243–1247

```
1245 Объявляет — FShaderPipelineType** FoundType = GetNameToTypeMap().Find(Name);
1246 Возвращает FoundType ? *FoundType : nullptr
```

<a id="sym-1521496"></a>

## FShaderPipelineType::ShouldOptimizeUnusedOutputs

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1249 · function

```
bool FShaderPipelineType::ShouldOptimizeUnusedOutputs(EShaderPlatform Platform) const
```

AST · строки 1249–1252

```
1251 Возвращает bShouldOptimizeUnusedOutputs && RHISupportsShaderPipelines(Platform)
```

<a id="sym-1521497"></a>

## FShaderPipelineType::GetSourceHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1254 · function

```
const FSHAHash & FShaderPipelineType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

Границы Ctags · строки 1254–1262

```
1256 Объявляет — TArray<FString> Filenames;
1257 Перебор — for (const FShaderType* ShaderType : Stages)
1259   Вызывает Filenames.Add(ShaderType->GetShaderFilename())
1261 Возвращает GetShaderFilesHash(Filenames, ShaderPlatform)
```

<a id="sym-1521498"></a>

## FShaderPipelineType::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1264 · function

```
bool FShaderPipelineType::ShouldCompilePermutation(const FShaderPermutationParameters & Parameters) const
```

AST · строки 1264–1274

```
1266 Перебор — for (const FShaderType* ShaderType : Stages)
1268   Если (!ShaderType->ShouldCompilePermutation(Parameters))
1270     Возвращает false
1273 Возвращает true
```

<a id="sym-1521499"></a>

## FShaderPipelineType::ShouldPrecachePermutation

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1276 · function

```
EShaderPermutationPrecacheRequest FShaderPipelineType::ShouldPrecachePermutation(const FShaderPermutationParameters & Parameters) const
```

AST · строки 1276–1292

```
1278 Объявляет — EShaderPermutationPrecacheRequest Result = EShaderPermutationPrecacheRequest::NotUsed;
1279 Перебор — for (const FShaderType* ShaderType : Stages)
1281   Объявляет — EShaderPermutationPrecacheRequest ShaderTypeRequest = ShaderType->ShouldPrecachePermutation(Parameters);
1282   Если (ShaderTypeRequest == EShaderPermutationPrecacheRequest::Precached)
1284     Возвращает ShaderTypeRequest
1286   Иначе
1286     Если (ShaderTypeRequest == EShaderPermutationPrecacheRequest::NotPrecached)
1288       Записывает в Result значение ShaderTypeRequest
1291 Возвращает Result
```

<a id="sym-1521500"></a>

## FShaderTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1294 · function

```
void FShaderTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

AST · строки 1294–1304

```
1296 Объявляет — const FShaderType*const* ShaderTypePtr = FShaderType::GetNameToTypeMap().Find(ShaderTypeName);
1297 Объявляет — const FShaderType* ShaderType = ShaderTypePtr ? *ShaderTypePtr : nullptr;
1298 Если (!ShaderType)
1300   Записывает в SourceHash значение FSHAHash()
1301   Завершает вызов без значения
1303 Записывает в SourceHash значение ShaderType->GetSourceHash(ShaderPlatform)
```

<a id="sym-1521501"></a>

## FShaderPipelineTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1306 · function

```
void FShaderPipelineTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

AST · строки 1306–1316

```
1308 Объявляет — const FShaderPipelineType* ShaderPipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(ShaderPipelineTypeName);
1310 Если (!ShaderPipelineType)
1312   Записывает в StagesSourceHash значение FSHAHash()
1313   Завершает вызов без значения
1315 Записывает в StagesSourceHash значение ShaderPipelineType->GetSourceHash(ShaderPlatform)
```

<a id="sym-1521502"></a>

## FShaderTypeDependency::Save

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1320 · function

```
void FShaderTypeDependency::Save(FCbWriter & Writer) const
```

AST · строки 1320–1327

```
1322 Вызывает Writer.BeginArray()
1323 Операция — Writer << ShaderTypeName
1324 Операция — Writer << SourceHash
1325 Операция — Writer << PermutationId
1326 Вызывает Writer.EndArray()
```

<a id="sym-1521503"></a>

## FShaderTypeDependency::TryLoad

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1329 · function

```
bool FShaderTypeDependency::TryLoad(FCbFieldView Field)
```

AST · строки 1329–1347

```
1331 Записывает в *this значение FShaderTypeDependency()
1332 Объявляет — FCbFieldViewIterator ElementField(Field.CreateViewIterator());
1333 Если (!LoadFromCompactBinary(ElementField++, ShaderTypeName))
1335   Возвращает false
1337 Если (!LoadFromCompactBinary(ElementField++, SourceHash))
1339   Возвращает false
1341 Записывает в PermutationId значение ElementField.AsInt32()
1342 Если ((ElementField++).HasError())
1344   Возвращает false
1346 Возвращает true
```

<a id="sym-1521504"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1349 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FShaderTypeDependency & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1349–1352

```
1351 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1521505"></a>

## FShaderPipelineTypeDependency::Save

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1354 · function

```
void FShaderPipelineTypeDependency::Save(FCbWriter & Writer) const
```

AST · строки 1354–1360

```
1356 Вызывает Writer.BeginArray()
1357 Операция — Writer << ShaderPipelineTypeName
1358 Операция — Writer << StagesSourceHash
1359 Вызывает Writer.EndArray()
```

<a id="sym-1521506"></a>

## FShaderPipelineTypeDependency::TryLoad

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1362 · function

```
bool FShaderPipelineTypeDependency::TryLoad(FCbFieldView Field)
```

AST · строки 1362–1375

```
1364 Записывает в *this значение FShaderPipelineTypeDependency()
1365 Объявляет — FCbFieldViewIterator ElementField(Field.CreateViewIterator());
1366 Если (!LoadFromCompactBinary(ElementField++, ShaderPipelineTypeName))
1368   Возвращает false
1370 Если (!LoadFromCompactBinary(ElementField++, StagesSourceHash))
1372   Возвращает false
1374 Возвращает true
```

<a id="sym-1521507"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1377 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FShaderPipelineTypeDependency & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1377–1380

```
1379 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1521508"></a>

## FShaderPipeline::AddShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1383 · function

```
void FShaderPipeline::AddShader(FShader * Shader,int32 PermutationId)
```

AST · строки 1383–1389

```
1385 Объявляет — const EShaderFrequency Frequency = Shader->GetFrequency();
1386 Вызывает check(Shaders[Frequency].IsNull())
1387 Записывает в Shaders[Frequency] значение Shader
1388 Записывает в PermutationIds[Frequency] значение PermutationId
```

<a id="sym-1521509"></a>

## FShaderPipeline::FindOrAddShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1391 · function

```
FShader * FShaderPipeline::FindOrAddShader(FShader * Shader,int32 PermutationId)
```

AST · строки 1391–1405

```
1393 Объявляет — const EShaderFrequency Frequency = Shader->GetFrequency();
1394 Объявляет — FShader* PrevShader = Shaders[Frequency];
1395 Если (PrevShader && PermutationIds[Frequency] == PermutationId)
1397   Вызывает DeleteObjectFromLayout(Shader)
1398   Возвращает PrevShader
1401 Вызывает Shaders[Frequency].SafeDelete()
1402 Записывает в Shaders[Frequency] значение Shader
1403 Записывает в PermutationIds[Frequency] значение PermutationId
1404 Возвращает Shader
```

<a id="sym-1521510"></a>

## FShaderPipeline::~FShaderPipeline

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1407 · function

```
FShaderPipeline::~FShaderPipeline()
```

AST · строки 1407–1414

```
1410 Цикл — for (uint32 i = 0u; i < SF_NumGraphicsFrequencies; ++i)
1412   Записывает в Shaders[i] значение nullptr
```

<a id="sym-1521511"></a>

## FShaderPipeline::Validate

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1416 · function

```
void FShaderPipeline::Validate(const FShaderPipelineType * InPipelineType) const
```

AST · строки 1416–1425

```
1418 Вызывает check(InPipelineType->GetHashedName() == TypeName)
1419 Перебор — for (const FShaderType* Stage : InPipelineType->GetStages())
1421   Объявляет — const FShader* Shader = GetShader(Stage->GetFrequency());
1422   Вызывает check(Shader)
1423   Вызывает check(Shader->GetTypeUnfrozen() == Stage)
```

<a id="sym-1521512"></a>

## FShaderPipeline::Finalize

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1427 · function

```
void FShaderPipeline::Finalize(const FShaderMapResourceCode * Code)
```

AST · строки 1427–1436

```
1429 Цикл — for (uint32 i = 0u; i < SF_NumGraphicsFrequencies; ++i)
1431   Если (Shaders[i])
1433     Вызывает Shaders[i]->Finalize(Code)
```

<a id="sym-1521513"></a>

## FShaderPipeline::SaveShaderStableKeys

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1440 · function

```
void FShaderPipeline::SaveShaderStableKeys(const FShaderMapPointerTable & InPtrTable,EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & InSaveKeyVal) const
```

AST · строки 1440–1465

```
1443 Объявляет — const EShaderPlatform ShaderPlatformThatSupportsRemovingInterpolators = SP_PCD3D_SM5;
1444 Вызывает checkf(RHISupportsShaderPipelines(ShaderPlatformThatSupportsRemovingInterpolators), TEXT("We assumed that shader platform %d supports shaderpipelines while it doesn't"), static_cast<int32>(ShaderPlatformThatSupportsRemovingInterpolators))
1446 Объявляет — FShaderPipelineType** FoundPipelineType = FShaderPipelineType::GetNameToTypeMap().Find(TypeName);
1447 Вызывает check(FoundPipelineType)
1448 Объявляет — FShaderPipelineType* PipelineType = *FoundPipelineType;
1450 Объявляет — bool bCanHaveUniqueShaders = (TargetShaderPlatform != SP_NumPlatforms) ? PipelineType->ShouldOptimizeUnusedOutputs(TargetShaderPlatform) : PipelineType->ShouldOptimizeUnusedOutputs(ShaderPlatformThatSupportsRemovingInterpolators);
1451 Если (bCanHaveUniqueShaders)
1453   Объявляет — FStableShaderKeyAndValue SaveKeyVal(InSaveKeyVal);
1454   Вызывает SaveKeyVal.SetPipelineHash(this)
1456   Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
1458     Объявляет — FShader* Shader = Shaders[Frequency];
1459     Если (Shader)
1461       Вызывает Shader->SaveShaderStableKeys(InPtrTable, TargetShaderPlatform, PermutationIds[Frequency], SaveKeyVal)
```

<a id="sym-1521514"></a>

## DumpShaderStats

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1468 · function

```
void DumpShaderStats(EShaderPlatform Platform,EShaderFrequency Frequency)
```

AST · строки 1468–1597

```
1470 Ветка препроцессора — #if ALLOW_DEBUG_FILES
1471   Объявляет — FDiagnosticTableViewer ShaderTypeViewer(*FDiagnosticTableViewer::GetUniqueTemporaryFilePath(TEXT("ShaderStats")));
1474   Объявляет — int32 TotalShaderCount = 0;
1475   Объявляет — int32 TotalTypeCount = 0;
1476   Объявляет — int32 TotalInstructionCount = 0;
1477   Объявляет — int32 TotalSize = 0;
1478   Объявляет — int32 TotalPipelineCount = 0;
1479   Объявляет — float TotalSizePerType = 0;
1482   Вызывает ShaderTypeViewer.AddColumn(TEXT("Type"))
1483   Вызывает ShaderTypeViewer.AddColumn(TEXT("Instances"))
1484   Вызывает ShaderTypeViewer.AddColumn(TEXT("Average instructions"))
1485   Вызывает ShaderTypeViewer.AddColumn(TEXT("Size"))
1486   Вызывает ShaderTypeViewer.AddColumn(TEXT("AvgSizePerInstance"))
1487   Вызывает ShaderTypeViewer.AddColumn(TEXT("Pipelines"))
1488   Вызывает ShaderTypeViewer.AddColumn(TEXT("Shared Pipelines"))
1489   Вызывает ShaderTypeViewer.CycleRow()
1491   Цикл — for( TLinkedList<FShaderType*>::TIterator It(FShaderType::GetTypeList()); It; It.Next() )
1493     Объявляет — const FShaderType* Type = *It;
1494     Если (Type->GetNumShaders())
1497       Объявляет — float AverageNumInstructions = 0.0f;
1498       Объявляет — int32 NumInitializedInstructions = 0;
1499       Объявляет — int32 Size = 0;
1500       Объявляет — int32 NumShaders = 0;
1501       Объявляет — int32 NumPipelines = 0;
1502       Объявляет — int32 NumSharedPipelines = 0;
1503       Ветка препроцессора — #if 0
1504         Цикл — for (TMap<FShaderId,FShader*>::TConstIterator ShaderIt(Type->ShaderIdMap);ShaderIt;++ShaderIt)
1506           Объявляет — const FShader* Shader = ShaderIt.Value();
1508           Если ( Shader->GetTarget().Frequency != Frequency && Frequency != SF_NumFrequencies )
1510             Переходит к следующей итерации — continue;
1513           Если ( Shader->GetTarget().Platform != Platform && Platform != SP_NumPlatforms )
1515             Переходит к следующей итерации — continue;
1518           Обновляет NumInitializedInstructions операцией += с Shader->GetNumInstructions()
1519           Обновляет Size операцией += с Shader->GetCode().Num()
1520           Операция — NumShaders++
1522         Записывает в AverageNumInstructions значение (float)NumInitializedInstructions / (float)Type->GetNumShaders()
1525       Цикл — for (TLinkedList<FShaderPipelineType*>::TConstIterator PipelineIt(FShaderPipelineType::GetTypeList()); PipelineIt; PipelineIt.Next())
1527         Объявляет — const FShaderPipelineType* PipelineType = *PipelineIt;
1528         Объявляет — bool bFound = false;
1529         Если (Frequency == SF_NumFrequencies)
1531           Если (PipelineType->GetShader(Type->GetFrequency()) == Type)
1533             Операция — ++NumPipelines
1534             Записывает в bFound значение true
1537         Иначе
1539           Если (PipelineType->GetShader(Frequency) == Type)
1541             Операция — ++NumPipelines
1542             Записывает в bFound значение true
1546         Если (!PipelineType->ShouldOptimizeUnusedOutputs(Platform) && bFound)
1548           Операция — ++NumSharedPipelines
1553       Если ( NumShaders )
1556         Вызывает ShaderTypeViewer.AddColumn(Type->GetName())
1557         Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"),NumShaders)
1558         Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),AverageNumInstructions)
1559         Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"),Size)
1560         Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),Size / (float)NumShaders)
1561         Вызывает ShaderTypeViewer.AddColumn(TEXT("%d"), NumPipelines)
1562         Вызывает ShaderTypeViewer.AddColumn(TEXT("%d"), NumSharedPipelines)
1563         Вызывает ShaderTypeViewer.CycleRow()
1565         Обновляет TotalShaderCount операцией += с NumShaders
1566         Обновляет TotalPipelineCount операцией += с NumPipelines
1567         Обновляет TotalInstructionCount операцией += с NumInitializedInstructions
1568         Операция — TotalTypeCount++
1569         Обновляет TotalSize операцией += с Size
1570         Обновляет TotalSizePerType операцией += с Size / (float)NumShaders
1578   Вызывает ShaderTypeViewer.AddColumn(TEXT("Total"))
1579   Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"),TotalShaderCount)
1580   Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"),TotalInstructionCount)
1581   Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"),TotalSize)
1582   Вызывает ShaderTypeViewer.AddColumn(TEXT("0"))
1583   Вызывает ShaderTypeViewer.AddColumn(TEXT("%u"), TotalPipelineCount)
1584   Вызывает ShaderTypeViewer.AddColumn(TEXT("-"))
1585   Вызывает ShaderTypeViewer.CycleRow()
1588   Вызывает ShaderTypeViewer.AddColumn(TEXT("Average"))
1589   Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),TotalTypeCount ? (TotalShaderCount / (float)TotalTypeCount) : 0.0f)
1590   Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),TotalShaderCount ? ((float)TotalInstructionCount / TotalShaderCount) : 0.0f)
1591   Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),TotalShaderCount ? (TotalSize / (float)TotalShaderCount) : 0.0f)
1592   Вызывает ShaderTypeViewer.AddColumn(TEXT("%.1f"),TotalTypeCount ? (TotalSizePerType / TotalTypeCount) : 0.0f)
1593   Вызывает ShaderTypeViewer.AddColumn(TEXT("-"))
1594   Вызывает ShaderTypeViewer.AddColumn(TEXT("-"))
1595   Вызывает ShaderTypeViewer.CycleRow()
```

<a id="sym-1521515"></a>

## DumpShaderPipelineStats

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1599 · function

```
void DumpShaderPipelineStats(EShaderPlatform Platform)
```

AST · строки 1599–1637

```
1601 Ветка препроцессора — #if ALLOW_DEBUG_FILES
1602   Объявляет — FDiagnosticTableViewer ShaderTypeViewer(*FDiagnosticTableViewer::GetUniqueTemporaryFilePath(TEXT("ShaderPipelineStats")));
1604   Объявляет — int32 TotalNumPipelines = 0;
1605   Объявляет — int32 TotalSize = 0;
1606   Объявляет — float TotalSizePerType = 0;
1609   Вызывает ShaderTypeViewer.AddColumn(TEXT("Type"))
1610   Вызывает ShaderTypeViewer.AddColumn(TEXT("Shared/Unique"))
1613   Цикл — for (int32 Index = 0; Index < SF_NumFrequencies - 1; ++Index)
1615     Вызывает ShaderTypeViewer.AddColumn(GetShaderFrequencyString((EShaderFrequency)Index))
1617   Вызывает ShaderTypeViewer.CycleRow()
1619   Объявляет — int32 TotalTypeCount = 0;
1620   Цикл — for (TLinkedList<FShaderPipelineType*>::TIterator It(FShaderPipelineType::GetTypeList()); It; It.Next())
1622     Объявляет — const FShaderPipelineType* Type = *It;
1625     Вызывает ShaderTypeViewer.AddColumn(Type->GetName())
1626     Вызывает ShaderTypeViewer.AddColumn(Type->ShouldOptimizeUnusedOutputs(Platform) ? TEXT("U") : TEXT("S"))
1628     Цикл — for (int32 Index = 0; Index < SF_NumFrequencies - 1; ++Index)
1630       Объявляет — const FShaderType* ShaderType = Type->GetShader((EShaderFrequency)Index);
1631       Вызывает ShaderTypeViewer.AddColumn(ShaderType ? ShaderType->GetName() : TEXT(""))
1634     Вызывает ShaderTypeViewer.CycleRow()
```

<a id="sym-1521516"></a>

## FindShaderTypeByName

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1639 · function

```
FShaderType * FindShaderTypeByName(const FHashedName & ShaderTypeName)
```

AST · строки 1639–1648

```
1641 Объявляет — FShaderType** FoundShader = FShaderType::GetNameToTypeMap().Find(ShaderTypeName);
1642 Если (FoundShader)
1644   Возвращает *FoundShader
1647 Возвращает nullptr
```

<a id="sym-1521517"></a>

## DispatchComputeShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1650 · function

```
void DispatchComputeShader(FRHIComputeCommandList & RHICmdList,FShader * Shader,uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

Передаёт управление RHICmdList.DispatchComputeShader с аргументами ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ. Сам вызов записан как отдельная инструкция.

AST · строки 1650–1658

```
1657 Вызывает RHICmdList.DispatchComputeShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1521518"></a>

## DispatchIndirectComputeShader

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1660 · function

```
void DispatchIndirectComputeShader(FRHIComputeCommandList & RHICmdList,FShader * Shader,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

Передаёт управление RHICmdList.DispatchIndirectComputeShader с аргументами ArgumentBuffer, ArgumentOffset. Сам вызов записан как отдельная инструкция.

AST · строки 1660–1667

```
1666 Вызывает RHICmdList.DispatchIndirectComputeShader(ArgumentBuffer, ArgumentOffset)
```

<a id="sym-1521519"></a>

## IsDxcEnabledForPlatform

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1669 · function

```
bool IsDxcEnabledForPlatform(EShaderPlatform Platform,bool bHlslVersion2021)
```

AST · строки 1669–1693

```
1672 Если (FDataDrivenShaderPlatformInfo::GetSupportsDxc(Platform))
1674   Объявляет — static FShaderPlatformCachedIniValue<bool> ShaderForceDXC(TEXT("r.Shaders.ForceDXC"));
1675   Если (bHlslVersion2021 || (ShaderForceDXC.Get(Platform) != 0))
1677     Возвращает true
1681 Если (IsD3DPlatform(Platform) && IsPCPlatform(Platform))
1684   Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.D3D.ForceDXC"));
1685   Возвращает ((CVar && CVar->GetInt() != 0))
1688 Если (IsMetalPlatform(Platform) || IsVulkanPlatform(Platform) || IsOpenGLPlatform(Platform))
1690   Возвращает true
1692 Возвращает false
```

<a id="sym-1521520"></a>

## IsUsingEmulatedUniformBuffers

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1695 · function

```
bool IsUsingEmulatedUniformBuffers(EShaderPlatform Platform)
```

AST · строки 1695–1703

```
1697 Если (IsOpenGLPlatform(Platform))
1700   Возвращает true
1702 Возвращает false
```

<a id="sym-1521521"></a>

## ShaderMapAppendKeyString

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1705 · function

```
void ShaderMapAppendKeyString(EShaderPlatform Platform,FString & KeyString)
```

AST · строки 1705–1709

```
1707 Объявляет — FShaderKeyGenerator KeyGen(KeyString);
1708 Вызывает ShaderMapAppendKey(Platform, KeyGen)
```

<a id="sym-1521522"></a>

## ShaderMapAppendKey

Source/Runtime/RenderCore/Private/Shader.cpp, строка 1711 · function

```
void ShaderMapAppendKey(EShaderPlatform Platform,FShaderKeyGenerator & KeyGen)
```

AST · строки 1711–2974

```
1713 Объявляет — const FName ShaderFormatName = LegacyShaderPlatformToShaderFormat(Platform);
1715 Перебор — for (const FAutoConsoleObject* ConsoleObject : FAutoConsoleObject::AccessGeneralShaderChangeCvars())
1717   Объявляет — FString ConsoleObjectName = IConsoleManager::Get().FindConsoleObjectName(ConsoleObject->AsVariable());
1718   Вызывает KeyGen.AppendSeparator()
1719   Вызывает KeyGen.Append(ConsoleObjectName)
1720   Вызывает KeyGen.AppendSeparator()
1721   Вызывает KeyGen.Append(ConsoleObject->AsVariable()->GetString())
1723 Если (IsMobilePlatform(Platform))
1725   Перебор — for (const FAutoConsoleObject* ConsoleObject : FAutoConsoleObject::AccessMobileShaderChangeCvars())
1727     Объявляет — FString ConsoleObjectName = IConsoleManager::Get().FindConsoleObjectName(ConsoleObject->AsVariable());
1728     Вызывает KeyGen.AppendSeparator()
1729     Вызывает KeyGen.Append(ConsoleObjectName)
1730     Вызывает KeyGen.AppendSeparator()
1731     Вызывает KeyGen.Append(ConsoleObject->AsVariable()->GetString())
1734 Иначе
1734   Если (IsConsolePlatform(Platform))
1736     Перебор — for (const FAutoConsoleObject* ConsoleObject : FAutoConsoleObject::AccessDesktopShaderChangeCvars())
1738       Объявляет — FString ConsoleObjectName = IConsoleManager::Get().FindConsoleObjectName(ConsoleObject->AsVariable());
1739       Вызывает KeyGen.AppendSeparator()
1740       Вызывает KeyGen.Append(ConsoleObjectName)
1741       Вызывает KeyGen.AppendSeparator()
1742       Вызывает KeyGen.Append(ConsoleObject->AsVariable()->GetString())
1750 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("Compat.UseDXT5NormalMaps"));
1751 Вызывает KeyGen.AppendSeparator()
1752 Вызывает KeyGen.Append((CVar && CVar->GetValueOnAnyThread() != 0) ? TEXT("DXTN") : TEXT("BC5N"))
1756 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ClearCoatNormal"));
1757 Вызывает KeyGen.AppendSeparator()
1758 Вызывает KeyGen.Append((CVar && CVar->GetValueOnAnyThread() != 0 && (!IsMobilePlatform(Platform) || !IsMobileDeferredShadingEnabled(Platform) || MobileUsesExtendedGBuffer(Platform))) ? TEXT("CCBN") : TEXT("NoCCBN"))
1762 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.IrisNormal"));
1763 Вызывает KeyGen.AppendSeparator()
1764 Вызывает KeyGen.Append((CVar && CVar->GetValueOnAnyThread() != 0) ? TEXT("Iris") : TEXT("NoIris"))
1768 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.CompileShadersForDevelopment"));
1769 Вызывает KeyGen.AppendSeparator()
1770 Вызывает KeyGen.Append((CVar && CVar->GetValueOnAnyThread() != 0) ? TEXT("DEV") : TEXT("NoDEV"))
1774 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Material.UseShaderCompilationParameters"));
1775 Вызывает KeyGen.AppendSeparator()
1776 Вызывает KeyGen.Append((CVar && CVar->GetValueOnAnyThread() != 0) ? TEXT("CSP") : TEXT("NoCSP"))
1780 Объявляет — const bool bValue = IsStaticLightingAllowed();
1781 Вызывает KeyGen.AppendSeparator()
1782 Вызывает KeyGen.Append(bValue ? TEXT("SL") : TEXT("NoSL"))
1787 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MaterialEditor.LWCTruncateMode"));
1788 Объявляет — const int32 LWCTruncateValue = CVar ? CVar->GetValueOnAnyThread() : 0;
1789 Если (LWCTruncateValue == 1)
1791   Вызывает KeyGen.AppendSeparator()
1792   Вызывает KeyGen.Append(TEXT("LWC1"))
1794 Иначе
1794   Если (LWCTruncateValue == 2)
1796     Вызывает KeyGen.AppendSeparator()
1797     Вызывает KeyGen.Append(TEXT("LWC2"))
1802 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VelocityOutputPass"));
1803 Объявляет — const int32 VelocityOutputPassValue = CVar ? CVar->GetValueOnAnyThread() : 0;
1804 Если (VelocityOutputPassValue == 1)
1806   Вызывает KeyGen.AppendSeparator()
1807   Вызывает KeyGen.Append(TEXT("GV"))
1809 Иначе
1811   Вызывает KeyGen.AppendSeparator()
1812   Вызывает KeyGen.Append(TEXT("VOP"))
1813   Вызывает KeyGen.AppendSeparator()
1814   Вызывает KeyGen.Append(VelocityOutputPassValue)
1819 Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(Platform);
1821 Если (Aspects.IsInstancedStereoEnabled())
1823   Вызывает KeyGen.AppendSeparator()
1824   Вызывает KeyGen.Append(TEXT("VRIS"))
1827 Если (Aspects.IsMobileMultiViewEnabled())
1829   Вызывает KeyGen.AppendSeparator()
1830   Вызывает KeyGen.Append(TEXT("MMVIEW"))
1835 Если (IsUsingSelectiveBasePassOutputs(Platform))
1837   Вызывает KeyGen.AppendSeparator()
1838   Вызывает KeyGen.Append(TEXT("SO"))
1844 Вызывает KeyGen.AppendSeparator()
1845 Вызывает KeyGen.Append(TEXT("PreExp"))
1849 Вызывает KeyGen.AppendSeparator()
1850 Вызывает KeyGen.Append(IsUsingDBuffers(Platform) ? TEXT("DBuf") : TEXT("NoDBuf"))
1854 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AllowGlobalClipPlane"));
1855 Если (CVar && CVar->GetInt() != 0)
1857   Вызывает KeyGen.AppendSeparator()
1858   Вызывает KeyGen.Append(TEXT("ClipP"))
1864 Если (ShouldEnableExtraShaderData(ShaderFormatName))
1866   Вызывает KeyGen.AppendSeparator()
1867   Вызывает KeyGen.Append(TEXT("ExtraData"))
1870 Если (ShouldGenerateShaderSymbols(ShaderFormatName))
1872   Вызывает KeyGen.AppendSeparator()
1873   Вызывает KeyGen.Append(TEXT("Symbols"))
1875 Если (ShouldGenerateShaderSymbolsInfo(ShaderFormatName))
1877   Вызывает KeyGen.AppendSeparator()
1878   Вызывает KeyGen.Append(TEXT("SymbolsInfo"))
1881 Если (ShouldAllowUniqueShaderSymbols(ShaderFormatName))
1883   Вызывает KeyGen.AppendSeparator()
1884   Вызывает KeyGen.Append(TEXT("FullDbg"))
1888 Если (!ShouldOptimizeShaders(ShaderFormatName))
1890   Вызывает KeyGen.AppendSeparator()
1891   Вызывает KeyGen.Append(TEXT("NoOpt"))
1896 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.FastMath"));
1897 Если ((CVar && CVar->GetInt() == 0))
1899   Вызывает KeyGen.AppendSeparator()
1900   Вызывает KeyGen.Append(TEXT("NoFastMath"))
1905 Объявляет — static FShaderPlatformCachedIniValue<int32> CVarWarningsAsErrorsPerPlatform(TEXT("r.Shaders.WarningsAsErrors"));
1906 Если (const int32 Level = CVarWarningsAsErrorsPerPlatform.Get(Platform); Level != 0)
1908   Вызывает KeyGen.AppendSeparator()
1909   Вызывает KeyGen.Append(TEXT("WX"))
1910   Вызывает KeyGen.Append(Level)
1915 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.CheckLevel"));
1917 Если (CVar && (CVar->GetInt() == 0 || CVar->GetInt() == 2))
1919   Вызывает KeyGen.AppendSeparator()
1920   Вызывает KeyGen.Append(TEXT("C"))
1921   Вызывает KeyGen.Append(CVar->GetInt())
1926 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.FlowControlMode"));
1927 Если (CVar)
1929   Выбор ветви — switch(CVar->GetInt())
1931     Ветка 2
1932       Вызывает KeyGen.AppendSeparator()
1933       Вызывает KeyGen.Append(TEXT("AvoidFlow"))
1934       Выходит из ближайшего цикла или switch — break;
1935     Ветка 1
1936       Вызывает KeyGen.AppendSeparator()
1937       Вызывает KeyGen.Append(TEXT("PreferFlow"))
1938       Выходит из ближайшего цикла или switch — break;
1939     Ветка 0
1940     Ветка default
1941       Выходит из ближайшего цикла или switch — break;
1946 Если (!AllowPixelDepthOffset(Platform))
1948   Вызывает KeyGen.AppendSeparator()
1949   Вызывает KeyGen.Append(TEXT("NoPDO"))
1952 Если (!AllowPerPixelShadingModels(Platform))
1954   Вызывает KeyGen.AppendSeparator()
1955   Вызывает KeyGen.Append(TEXT("NoPPSM"))
1958 Если (UseRemoveUnsedInterpolators(Platform) && !IsOpenGLPlatform(Platform))
1960   Вызывает KeyGen.AppendSeparator()
1961   Вызывает KeyGen.Append(TEXT("UnInt"))
1964 Если (ForwardShadingForcesSkyLightCubemapBlending(Platform))
1966   Вызывает KeyGen.AppendSeparator()
1967   Вызывает KeyGen.Append(TEXT("FwdSkyBlnd"))
1970 Если (SupportsSkyLightCaptureAffectsHeightFogInScattering(Platform))
1972   Вызывает KeyGen.AppendSeparator()
1973   Вызывает KeyGen.Append(TEXT("SkyCapFog"))
1976 Если (IsMobilePlatform(Platform))
1979   Вызывает KeyGen.AppendSeparator()
1980   Вызывает KeyGen.Append(IsMobileHDR() ? TEXT("HDR") : TEXT("LDR"))
1984   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DisableVertexFog"));
1985   Если (CVar && CVar->GetInt() != 0)
1987     Вызывает KeyGen.AppendSeparator()
1988     Вызывает KeyGen.Append(TEXT("NoVFog"))
1993   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.EnableClusteredDeferredShadingPermutations"));
1994   Если (CVar)
1996     Вызывает KeyGen.AppendSeparator()
1997     Вызывает KeyGen.Append(TEXT("Clust"))
1998     Вызывает KeyGen.Append(CVar->GetInt())
2003   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.FloatPrecisionMode"));
2004   Если (CVar && CVar->GetInt() > 0)
2006     Вызывает KeyGen.AppendSeparator()
2007     Вызывает KeyGen.Append(TEXT("highp"))
2008     Вызывает KeyGen.Append(CVar->GetInt())
2013   Если (FReadOnlyCVARCache::MobileAllowDitheredLODTransition(Platform))
2015     Вызывает KeyGen.AppendSeparator()
2016     Вызывает KeyGen.Append(TEXT("DLODT"))
2020   Если (IsUsingEmulatedUniformBuffers(Platform))
2022     Вызывает KeyGen.AppendSeparator()
2023     Вызывает KeyGen.Append(TEXT("NoUB"))
2027   Объявляет — const bool bMobileMovableSpotlightShadowsEnabled = IsMobileMovableSpotlightShadowsEnabled(Platform);
2028   Если (bMobileMovableSpotlightShadowsEnabled)
2030     Вызывает KeyGen.Append(TEXT("S"))
2035   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.UseHWsRGBEncoding"));
2036   Если (CVar && CVar->GetInt() != 0)
2038     Вызывает KeyGen.AppendSeparator()
2039     Вызывает KeyGen.Append(TEXT("HWsRGB"))
2045   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.SupportGPUScene"));
2046   Если (CVar && CVar->GetInt() != 0)
2048     Вызывает KeyGen.AppendSeparator()
2049     Вызывает KeyGen.Append(TEXT("MobGPUSc"))
2054   Объявляет — bool bIsMobileDeferredShading = IsMobileDeferredShadingEnabled(Platform);
2056   Если (bIsMobileDeferredShading)
2058     Вызывает KeyGen.AppendSeparator()
2059     Вызывает KeyGen.Append(MobileUsesExtendedGBuffer(Platform) ? TEXT("MobDShEx") : TEXT("MobDSh"))
2061   Иначе
2063     Объявляет — static IConsoleVariable* MobileForwardEnableClusteredReflectionsCVAR = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.Forward.EnableClusteredReflections"));
2064     Если (MobileForwardEnableClusteredReflectionsCVAR && MobileForwardEnableClusteredReflectionsCVAR->GetInt() != 0)
2066       Вызывает KeyGen.AppendSeparator()
2067       Вызывает KeyGen.Append(TEXT("MobFCR"))
2070     Если (AreMobileScreenSpaceReflectionsEnabled(Platform))
2072       Вызывает KeyGen.AppendSeparator()
2073       Вызывает KeyGen.Append(TEXT("MobSSR"))
2079   Объявляет — static IConsoleVariable* MobileGTAOPreIntegratedTextureTypeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.GTAOPreIntegratedTextureType"));
2080   Объявляет — int32 GTAOPreIntegratedTextureType = MobileGTAOPreIntegratedTextureTypeCVar ? MobileGTAOPreIntegratedTextureTypeCVar->GetInt() : 0;
2081   Если (IsMobileHDR())
2083     Вызывает KeyGen.AppendSeparator()
2084     Вызывает KeyGen.Append(GTAOPreIntegratedTextureType)
2088   Если (IsMobileDistanceFieldEnabled(Platform))
2090     Вызывает KeyGen.AppendSeparator()
2091     Вызывает KeyGen.Append(TEXT("MobSDF"))
2095   Объявляет — static FShaderPlatformCachedIniValue<bool> EnableCullBeforeFetchIniValue(TEXT("r.CullBeforeFetch"));
2096   Если (EnableCullBeforeFetchIniValue.Get(Platform) == 1)
2098     Вызывает KeyGen.AppendSeparator()
2099     Вызывает KeyGen.Append(TEXT("CBF"))
2101   Объявляет — static FShaderPlatformCachedIniValue<bool> EnableWarpCullingIniValue(TEXT("r.WarpCulling"));
2102   Если (EnableWarpCullingIniValue.Get(Platform) == 1)
2104     Вызывает KeyGen.AppendSeparator()
2105     Вызывает KeyGen.Append(TEXT("WC"))
2109   Если (MobileUsesFullDepthPrepass(Platform))
2111     Вызывает KeyGen.AppendSeparator()
2112     Вызывает KeyGen.Append(TEXT("MobFDP"))
2115   Если (MobileAllowFramebufferFetch(Platform) == false)
2117     Вызывает KeyGen.AppendSeparator()
2118     Вызывает KeyGen.Append(TEXT("NoFBF"))
2121   Если (MobileRequiresSceneDepthAux(Platform))
2123     Вызывает KeyGen.AppendSeparator()
2124     Вызывает KeyGen.Append(TEXT("DAux"))
2127 Иначе
2129   Если (IsUsingEmulatedUniformBuffers(Platform))
2131     Вызывает KeyGen.AppendSeparator()
2132     Вызывает KeyGen.Append(TEXT("NoUB"))
2136 Если (RenderRectLightsAsSpotLights(GetMaxSupportedFeatureLevel(Platform)))
2138   Вызывает KeyGen.AppendSeparator()
2139   Вызывает KeyGen.Append(TEXT("R2S"))
2142 Объявляет — uint32 PlatformShadingModelsMask = GetPlatformShadingModelsMask(Platform);
2143 Если (PlatformShadingModelsMask != 0xFFFFFFFF)
2145   Вызывает KeyGen.Append(TEXT("SMM"))
2146   Вызывает KeyGen.AppendSeparator()
2147   Вызывает KeyGen.AppendHex(PlatformShadingModelsMask)
2150 Объявляет — const IShaderFormat* ShaderFormat = GetTargetPlatformManagerRef().FindShaderFormat(ShaderFormatName);
2151 Если (ShaderFormat)
2153   Объявляет — FString ShaderFormatExtraData;
2154   Вызывает ShaderFormat->AppendToKeyString(ShaderFormatExtraData)
2155   Вызывает KeyGen.Append(ShaderFormatExtraData)
2158 Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManagerRef().FindTargetPlatformWithSupport(TEXT("ShaderFormat"), ShaderFormatName);
2160 Объявляет — uint32 SupportedHardwareMask = TargetPlatform ? TargetPlatform->GetSupportedHardwareMask() : 0;
2162 Если (SupportedHardwareMask != 0)
2164   Вызывает KeyGen.AppendSeparator()
2165   Вызывает KeyGen.Append(TEXT("SHM"))
2166   Вызывает KeyGen.AppendSeparator()
2167   Вызывает KeyGen.AppendHex(SupportedHardwareMask)
2171 Если (IsMetalPlatform(Platform))
2174   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.ZeroInitialise"));
2175   Если (CVar && CVar->GetInt() != 0)
2177     Вызывает KeyGen.AppendSeparator()
2178     Вызывает KeyGen.Append(TEXT("ZeroInit"))
2182   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.BoundsChecking"));
2183   Если (CVar && CVar->GetInt() != 0)
2185     Вызывает KeyGen.AppendSeparator()
2186     Вызывает KeyGen.Append(TEXT("BoundsChecking"))
2190   Если (RHISupportsManualVertexFetch(Platform))
2192     Вызывает KeyGen.AppendSeparator()
2193     Вызывает KeyGen.Append(TEXT("MVF"))
2194     Вызывает KeyGen.AppendSeparator()
2198   Объявляет — uint32 ShaderVersion = RHIGetMetalShaderLanguageVersion(Platform);
2199   Вызывает KeyGen.AppendSeparator()
2200   Вызывает KeyGen.Append(TEXT("MTLSTD"))
2201   Вызывает KeyGen.Append(ShaderVersion)
2202   Вызывает KeyGen.AppendSeparator()
2204   Объявляет — bool bAllowFastIntrinsics = false;
2205   Объявляет — bool bEnableMathOptimisations = true;
2206   Объявляет — bool bForceFloats = false;
2207   Объявляет — bool bMetalOptimizeBySize = false;
2208   Объявляет — bool bAllowsRuntimeShaderCompiling = false;
2209   Объявляет — bool bStripIndividualMetalLibs = false;
2211   Объявляет — const bool bIsMac = IsPCPlatform(Platform);
2212   Объявляет — const TCHAR* RuntimeSettingsClassName = bIsMac ? FMacPlatformProperties<false, false, false>::GetRuntimeSettingsClassName() : FIOSPlatformProperties::GetRuntimeSettingsClassName();
2214   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("UseFastIntrinsics"), bAllowFastIntrinsics, GEngineIni)
2215   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("EnableMathOptimisations"), bEnableMathOptimisations, GEngineIni)
2216   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("ForceFloats"), bForceFloats, GEngineIni)
2217   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("MetalOptimizeBySize"), bMetalOptimizeBySize, GEngineIni)
2218   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("AllowsRuntimeShaderCompiling"), bAllowsRuntimeShaderCompiling, GEngineIni)
2219   Вызывает GConfig->GetBool(RuntimeSettingsClassName, TEXT("StripIndividualMetalLibs"), bStripIndividualMetalLibs, GEngineIni)
2221   Если (bIsMac)
2224     Записывает в bForceFloats значение true
2227   Если (bAllowFastIntrinsics)
2229     Вызывает KeyGen.AppendSeparator()
2230     Вызывает KeyGen.Append(TEXT("MTLSL_FastIntrin"))
2234   Если (!bEnableMathOptimisations)
2236     Вызывает KeyGen.AppendSeparator()
2237     Вызывает KeyGen.Append(TEXT("NoFastMath"))
2240   Если (bForceFloats)
2242     Вызывает KeyGen.AppendSeparator()
2243     Вызывает KeyGen.Append(TEXT("FP32"))
2246   Если (bMetalOptimizeBySize)
2248     Вызывает KeyGen.AppendSeparator()
2249     Вызывает KeyGen.Append(TEXT("Os"))
2252   Если (bAllowsRuntimeShaderCompiling)
2254     Вызывает KeyGen.AppendSeparator()
2255     Вызывает KeyGen.Append(TEXT("AllowsRuntimeShaderCompiling"))
2258   Если (bStripIndividualMetalLibs)
2260     Вызывает KeyGen.AppendSeparator()
2261     Вызывает KeyGen.Append(TEXT("StripIndividualMetalLibs"))
2264   Вызывает KeyGen.AppendSeparator()
2265   Вызывает KeyGen.Append(TEXT("IAB"))
2268   Объявляет — bool bArchive = false;
2269   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bSharedMaterialNativeLibraries"), bArchive, GGameIni)
2270   Если (bArchive)
2272     Вызывает KeyGen.AppendSeparator()
2273     Вызывает KeyGen.Append(TEXT("ARCHIVE"))
2277 Если (Platform == SP_VULKAN_ES3_1_ANDROID || Platform == SP_VULKAN_SM5_ANDROID)
2279   Объявляет — bool bStripReflect = true;
2280   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bStripShaderReflection"), bStripReflect, GEngineIni)
2281   Если (!bStripReflect)
2283     Вызывает KeyGen.AppendSeparator()
2284     Вызывает KeyGen.Append(TEXT("NoStripReflect"))
2289 Вызывает KeyGen.AppendSeparator()
2290 Вызывает KeyGen.Append(IsDxcEnabledForPlatform(Platform) ? TEXT("DXC1") : TEXT("DXC0"))
2292 Если (IsStencilForLODDitherEnabled(Platform))
2294   Вызывает KeyGen.AppendSeparator()
2295   Вызывает KeyGen.Append(TEXT("SD"))
2299 Объявляет — bool bForwardShading = false;
2300 Если (TargetPlatform)
2303   Записывает в bForwardShading значение TargetPlatform->UsesForwardShading()
2305 Иначе
2308   Объявляет — static IConsoleVariable* CVarForwardShadingLocal = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
2309   Записывает в bForwardShading значение CVarForwardShadingLocal ? (CVarForwardShadingLocal->GetInt() != 0) : false
2312 Если (bForwardShading)
2314   Вызывает KeyGen.AppendSeparator()
2315   Вызывает KeyGen.Append(TEXT("FS"))
2320 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Deferred.SupportPrimitiveAlphaHoldout"));
2321 Объявляет — const bool bDeferredSupportPrimitiveAlphaHoldout = CVar ? CVar->GetBool() : false;
2323 Если (bDeferredSupportPrimitiveAlphaHoldout)
2325   Вызывает KeyGen.AppendSeparator()
2326   Вызывает KeyGen.Append(TEXT("PAH"))
2330 Если (TargetPlatform && TargetPlatform->SupportsFeature(ETargetPlatformFeatures::NormalmapLAEncodingMode))
2333   Вызывает KeyGen.AppendSeparator()
2334   Вызывает KeyGen.Append(TEXT("NLA"))
2338 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VertexFoggingForOpaque"));
2339 Объявляет — bool bVertexFoggingForOpaque = CVar && CVar->GetValueOnAnyThread() > 0;
2340 Если (TargetPlatform)
2342   Объявляет — const int32 PlatformHeightFogMode = TargetPlatform->GetHeightFogModeForOpaque();
2343   Если (PlatformHeightFogMode == 1)
2345     Записывает в bVertexFoggingForOpaque значение false
2347   Иначе
2347     Если (PlatformHeightFogMode == 2)
2349       Записывает в bVertexFoggingForOpaque значение true
2352 Если (bVertexFoggingForOpaque)
2354   Вызывает KeyGen.AppendSeparator()
2355   Вызывает KeyGen.Append(TEXT("VFO"))
2359 Объявляет — bool bSupportLocalFogVolumes = false;
2361 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SupportLocalFogVolumes"));
2362 Записывает в bSupportLocalFogVolumes значение CVar && CVar->GetInt() > 0
2363 Если (bSupportLocalFogVolumes)
2365   Вызывает KeyGen.AppendSeparator()
2366   Вызывает KeyGen.Append(TEXT("LFV"))
2371 Если (DoesProjectSupportLumenRayTracedTranslucentRefraction())
2373   Вызывает KeyGen.AppendSeparator()
2374   Вызывает KeyGen.Append(TEXT("LTRRT"))
2379 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LocalFogVolume.ApplyOnTranslucent"));
2380 Объявляет — const bool bLocalFogVolumesApplyOnTranclucent = CVar && CVar->GetInt() > 0;
2381 Если (bSupportLocalFogVolumes && bLocalFogVolumesApplyOnTranclucent)
2383   Вызывает KeyGen.AppendSeparator()
2384   Вызывает KeyGen.Append(TEXT("LFVTRA"))
2389 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportSkyAtmosphere"));
2390 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2392   Вызывает KeyGen.AppendSeparator()
2393   Вызывает KeyGen.Append(TEXT("SKYATM"))
2395   Объявляет — static const auto CVarHeightFog = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportsSkyAtmosphereAffectsHeightFog"));
2396   Если (CVarHeightFog && CVarHeightFog->GetValueOnAnyThread() > 0)
2398     Вызывает KeyGen.AppendSeparator()
2399     Вызывает KeyGen.Append(TEXT("SKYHF"))
2405 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VolumetricCloud.Support"));
2406 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2408   Вызывает KeyGen.AppendSeparator()
2409   Вызывает KeyGen.Append(TEXT("VCLOUD"))
2414 Если (DoesProjectSupportExpFogMatchesVolumetricFog())
2416   Вызывает KeyGen.AppendSeparator()
2417   Вызывает KeyGen.Append(TEXT("EXPVFOG"))
2422 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ClusteredDeferredShading.EnableForProject"));
2423 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2425   Вызывает KeyGen.AppendSeparator()
2426   Вызывает KeyGen.Append(TEXT("CLUDEFF"))
2430 Объявляет — const bool bNeedsSeparateMainDirLightTexture = IsWaterSeparateMainDirLightEnabled(Platform);
2431 Если (bNeedsSeparateMainDirLightTexture)
2433   Вызывает KeyGen.AppendSeparator()
2434   Вызывает KeyGen.Append(TEXT("SLWSMDLT"))
2438 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportCloudShadowOnForwardLitTranslucent"));
2439 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2441   Вызывает KeyGen.AppendSeparator()
2442   Вызывает KeyGen.Append(TEXT("CLDTRANS"))
2447 Объявляет — const bool bTranslucentUsesLightRectLights = GetTranslucentUsesLightRectLights();
2448 Если (bTranslucentUsesLightRectLights)
2450   Вызывает KeyGen.AppendSeparator()
2451   Вызывает KeyGen.Append(TEXT("RECTTRANS"))
2456 Объявляет — const bool bTranslucentUsesShadowedLocalLights = GetTranslucentUsesShadowedLocalLights();
2457 Если (bTranslucentUsesShadowedLocalLights)
2459   Вызывает KeyGen.AppendSeparator()
2460   Вызывает KeyGen.Append(TEXT("SHALOLIT"))
2465 Объявляет — const bool bTranslucentUsesLightIESProfiles = GetTranslucentUsesLightIESProfiles();
2466 Если (bTranslucentUsesLightIESProfiles)
2468   Вызывает KeyGen.AppendSeparator()
2469   Вызывает KeyGen.Append(TEXT("IESTRANS"))
2474 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Shadow.Virtual.TranslucentQuality"));
2475 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2477   Вызывает KeyGen.AppendSeparator()
2478   Вызывает KeyGen.Append(TEXT("VSMTRANSQUALITY"))
2482 Если (GetHairStrandsUsesTriangleStrips())
2484   Вызывает KeyGen.AppendSeparator()
2485   Вызывает KeyGen.Append(TEXT("STRDSTRIP"))
2488 Если (Substrate::IsSubstrateEnabled())
2491   Вызывает KeyGen.AppendSeparator()
2492   Вызывает KeyGen.Append(TEXT("SUBSTRATE"))
2496   Вызывает KeyGen.AppendSeparator()
2497   Вызывает KeyGen.Append(TEXT("SUBGBFMT"))
2498   Вызывает KeyGen.Append(Substrate::IsSubstrateBlendableGBufferEnabled(Platform))
2502   Вызывает KeyGen.AppendSeparator()
2503   Вызывает KeyGen.Append(TEXT("BUDGET"))
2504   Вызывает KeyGen.Append(Substrate::GetBytePerPixel(Platform))
2508   Вызывает KeyGen.AppendSeparator()
2509   Вызывает KeyGen.Append(TEXT("CLOSURE"))
2511   Вызывает KeyGen.Append(Substrate::GetClosurePerPixel(Platform, 0))
2512   Вызывает KeyGen.Append(Substrate::GetClosurePerPixel(Platform, 1))
2513   Вызывает KeyGen.Append(Substrate::GetClosurePerPixel(Platform, 2))
2514   Вызывает KeyGen.Append(Substrate::GetClosurePerPixel(Platform, 3))
2517   Если (Substrate::IsDBufferPassEnabled(Platform))
2519     Вызывает KeyGen.AppendSeparator()
2520     Вызывает KeyGen.Append(TEXT("DBUFFERPASS"))
2523   Если (Substrate::IsHiddenMaterialAssetConversionEnabled())
2525     Вызывает KeyGen.AppendSeparator()
2526     Вызывает KeyGen.Append(TEXT("HIDDENCONV"))
2529   Если (Substrate::IsOpaqueRoughRefractionEnabled(Platform))
2531     Вызывает KeyGen.AppendSeparator()
2532     Вызывает KeyGen.Append(TEXT("ROUGHDIFF"))
2535   Если (Substrate::GetNormalQuality() > 0)
2537     Вызывает KeyGen.AppendSeparator()
2538     Вызывает KeyGen.Append(TEXT("STRTNRMQ"))
2541   Если (Substrate::IsAdvancedVisualizationEnabled(Platform))
2543     Вызывает KeyGen.AppendSeparator()
2544     Вызывает KeyGen.Append(TEXT("ADVDEBUG"))
2548   Вызывает KeyGen.AppendSeparator()
2549   Вызывает KeyGen.Append(TEXT("STSHQL"))
2550   Вызывает KeyGen.Append(Substrate::GetShadingQuality(Platform))
2553   Если (Substrate::IsGlintEnabled(Platform))
2555     Вызывает KeyGen.AppendSeparator()
2556     Вызывает KeyGen.Append(TEXT("STRTGLT"))
2559   Если (Substrate::IsSpecularProfileEnabled(Platform))
2561     Вызывает KeyGen.AppendSeparator()
2562     Вызывает KeyGen.Append(TEXT("STRTSP"))
2566   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Substrate.Experimental.ToonReflectionQuantizationEnabled"));
2567   Если (CVar && CVar->GetInt() > 0)
2569     Вызывает KeyGen.AppendSeparator()
2570     Вызывает KeyGen.Append(TEXT("EXPTOONRQ"))
2575   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Substrate.Experimental.ToonUnifiedDiffuse"));
2576   Если (CVar && CVar->GetInt() > 0)
2578     Вызывает KeyGen.AppendSeparator()
2579     Вызывает KeyGen.Append(TEXT("EXPTOONUD"))
2585 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Material.RoughDiffuse"));
2586 Объявляет — const bool bSubstrateRough = Substrate::IsSubstrateEnabled() && Substrate::IsRoughDiffuseEnabled(Platform);
2587 Объявляет — const bool bMaterialtRough = CVar && CVar->GetValueOnAnyThread() > 0;
2588 Если (bSubstrateRough || bMaterialtRough)
2590   Вызывает KeyGen.AppendSeparator()
2591   Вызывает KeyGen.Append(TEXT("MATRDIFF"))
2596 Объявляет — int32 LightFunctionAtlasFormat = GetLightFunctionAtlasFormat();
2597 Если (LightFunctionAtlasFormat > 0)
2599   Вызывает KeyGen.AppendSeparator()
2600   Вызывает KeyGen.Append(TEXT("LFAC"))
2601   Вызывает KeyGen.Append(static_cast<uint32>(LightFunctionAtlasFormat))
2604 Объявляет — bool bSingleLayerWaterUsesLightFunctionAtlas = GetSingleLayerWaterUsesLightFunctionAtlas();
2605 Если (bSingleLayerWaterUsesLightFunctionAtlas)
2607   Вызывает KeyGen.AppendSeparator()
2608   Вызывает KeyGen.Append(TEXT("SLWLFA"))
2611 Объявляет — bool bTranslucentUsesLightFunctionAtlas = GetTranslucentUsesLightFunctionAtlas();
2612 Если (bTranslucentUsesLightFunctionAtlas)
2614   Вызывает KeyGen.AppendSeparator()
2615   Вызывает KeyGen.Append(TEXT("FWDLFA"))
2621 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Material.EnergyConservation"));
2622 Если (CVar && CVar->GetValueOnAnyThread() > 0)
2624   Вызывает KeyGen.AppendSeparator()
2625   Вызывает KeyGen.Append(TEXT("MATENERGY"))
2630 Объявляет — int32 MaterialShadingPathOverride = GetMaterialShadingPathNodeOverride(Platform);
2631 Если (MaterialShadingPathOverride != -1)
2633   Вызывает KeyGen.AppendSeparator()
2634   Выбор ветви — switch (ERHIShadingPath::Type(MaterialShadingPathOverride))
2636     Ветка ERHIShadingPath::Deferred
2637       Вызывает KeyGen.Append(TEXT("MATSPD"))
2638       Выходит из ближайшего цикла или switch — break;
2639     Ветка ERHIShadingPath::Forward
2640       Вызывает KeyGen.Append(TEXT("MATSPF"))
2641       Выходит из ближайшего цикла или switch — break;
2642     Ветка ERHIShadingPath::Mobile
2643       Вызывает KeyGen.Append(TEXT("MATSPM"))
2644       Выходит из ближайшего цикла или switch — break;
2648 Если (GetMaterialSimulateMobileForLowQuality(Platform))
2650   Вызывает KeyGen.AppendSeparator()
2651   Вызывает KeyGen.Append(TEXT("MATSIMMOB"))
2656 Если (MaskedInEarlyPass(Platform))
2658   Вызывает KeyGen.AppendSeparator()
2659   Вызывает KeyGen.Append(TEXT("EZPMM"))
2664 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GPUSkin.Limit2BoneInfluences"));
2665 Если (CVar && CVar->GetValueOnAnyThread() != 0)
2667   Вызывает KeyGen.AppendSeparator()
2668   Вызывает KeyGen.Append(TEXT("2bi"))
2672 Если (UseGPUScene(Platform))
2674   Вызывает KeyGen.AppendSeparator()
2675   Вызывает KeyGen.Append(TEXT("gs1"))
2677 Иначе
2679   Вызывает KeyGen.AppendSeparator()
2680   Вызывает KeyGen.Append(TEXT("gs0"))
2684 Если (FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(Platform))
2686   Вызывает KeyGen.AppendSeparator()
2687   Вызывает KeyGen.Append(TEXT("sdct"))
2691 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GBufferDiffuseSampleOcclusion"));
2692 Если (CVar && CVar->GetValueOnAnyThread() != 0)
2694   Вызывает KeyGen.AppendSeparator()
2695   Вызывает KeyGen.Append(TEXT("GDSO"))
2700 Объявляет — const bool VTLightmaps = UseVirtualTextureLightmap(Platform, TargetPlatform);
2701 Объявляет — const bool VTTextures = UseVirtualTexturing(TargetPlatform);
2703 Объявляет — static const auto CVarVTAnisotropic = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.AnisotropicFiltering"));
2704 Объявляет — int32 VTFiltering = CVarVTAnisotropic && CVarVTAnisotropic->GetValueOnAnyThread() != 0 ? 1 : 0;
2706 Если (IsMobilePlatform(Platform) && VTTextures)
2708   Объявляет — static FShaderPlatformCachedIniValue<bool> CVarVTMobileManualTrilinearFiltering(TEXT("r.VT.Mobile.ManualTrilinearFiltering"));
2709   Обновляет VTFiltering операцией += с (CVarVTMobileManualTrilinearFiltering.Get(Platform) ? 2 : 0)
2712 Вызывает KeyGen.AppendSeparator()
2713 Вызывает KeyGen.Append(TEXT("VT"))
2714 Вызывает KeyGen.AppendDebugText(TEXT("-"))
2715 Вызывает KeyGen.Append(VTLightmaps)
2716 Вызывает KeyGen.AppendDebugText(TEXT("-"))
2717 Вызывает KeyGen.Append(VTTextures)
2718 Вызывает KeyGen.AppendDebugText(TEXT("-"))
2719 Вызывает KeyGen.Append(VTTextures)
2720 Вызывает KeyGen.AppendDebugText(TEXT("-"))
2721 Вызывает KeyGen.Append(VTFiltering)
2725 Объявляет — const UE::Color::FColorSpace& WCS = UE::Color::FColorSpace::GetWorking();
2726 Если (!WCS.IsSRGB())
2729   Объявляет — uint32 WCSHash = 0;
2730   Обновляет WCSHash операцией ^= с GetTypeHash(WCS.GetRedChromaticity())
2731   Обновляет WCSHash операцией ^= с GetTypeHash(WCS.GetGreenChromaticity())
2732   Обновляет WCSHash операцией ^= с GetTypeHash(WCS.GetBlueChromaticity())
2733   Обновляет WCSHash операцией ^= с GetTypeHash(WCS.GetWhiteChromaticity())
2734   Вызывает KeyGen.AppendSeparator()
2735   Вызывает KeyGen.Append(TEXT("WCS"))
2736   Вызывает KeyGen.AppendDebugText(TEXT("-"))
2737   Вызывает KeyGen.Append(WCSHash)
2740 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LegacyLuminanceFactors"));
2741 Если (CVar && CVar->GetInt() != 0)
2743   Вызывает KeyGen.AppendSeparator()
2744   Вызывает KeyGen.Append(TEXT("LLF"))
2749 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Shaders.RemoveDeadCode"));
2750 Если (CVar && CVar->GetValueOnAnyThread() != 0)
2752   Вызывает KeyGen.AppendSeparator()
2753   Вызывает KeyGen.Append(TEXT("MIN"))
2758 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.ShaderCompiler.PreprocessedJobCache"));
2759 Если (CVar && CVar->GetValueOnAnyThread())
2761   Вызывает KeyGen.AppendSeparator()
2762   Вызывает KeyGen.Append(TEXT("PJC"))
2766 Если (RHISupportsShaderRootConstants(Platform))
2768   Вызывает KeyGen.AppendSeparator()
2769   Вызывает KeyGen.Append(TEXT("SHRC"))
2772 Если (RHISupportsShaderBundleDispatch(Platform))
2774   Вызывает KeyGen.AppendSeparator()
2775   Вызывает KeyGen.Append(TEXT("SHBD"))
2778 Если (RHISupportsRenderTargetWriteMask(Platform))
2780   Вызывает KeyGen.AppendSeparator()
2781   Вызывает KeyGen.Append(TEXT("RTWM"))
2784 Если (FDataDrivenShaderPlatformInfo::GetSupportsPerPixelDBufferMask(Platform))
2786   Вызывает KeyGen.AppendSeparator()
2787   Вызывает KeyGen.Append(TEXT("PPDBM"))
2790 Если (FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields(Platform))
2792   Вызывает KeyGen.AppendSeparator()
2793   Вызывает KeyGen.Append(TEXT("DF"))
2796 Если (RHISupportsMeshShadersTier0(Platform))
2798   Вызывает KeyGen.AppendSeparator()
2799   Вызывает KeyGen.Append(TEXT("MS_T0"))
2802 Если (RHISupportsMeshShadersTier1(Platform))
2804   Вызывает KeyGen.AppendSeparator()
2805   Вызывает KeyGen.Append(TEXT("MS_T1"))
2808 Если (FDataDrivenShaderPlatformInfo::GetSupportsBindless(Platform))
2810   Объявляет — const ERHIBindlessConfiguration BindlessConfig = FShaderPlatformConfig::GetBindlessConfiguration(Platform);
2811   Если (BindlessConfig != ERHIBindlessConfiguration::Disabled)
2813     Вызывает KeyGen.AppendSeparator()
2814     Вызывает KeyGen.Append("BNDLS")
2816     Выбор ветви — switch (BindlessConfig)
2818       Ветка ERHIBindlessConfiguration::RayTracing
2819         Вызывает KeyGen.Append("RT")
2820         Выходит из ближайшего цикла или switch — break;
2821       Ветка ERHIBindlessConfiguration::Minimal
2822         Вызывает KeyGen.Append("MIN")
2823         Выходит из ближайшего цикла или switch — break;
2824       Ветка ERHIBindlessConfiguration::All
2825         Вызывает KeyGen.Append("ALL")
2826         Выходит из ближайшего цикла или switch — break;
2831 Объявляет — const ERHIStaticShaderBindingLayoutSupport StaticShaderBindingLayoutSupport = FDataDrivenShaderPlatformInfo::GetStaticShaderBindingLayoutSupport(Platform);
2832 Если (StaticShaderBindingLayoutSupport != ERHIStaticShaderBindingLayoutSupport::Unsupported)
2834   Вызывает KeyGen.AppendSeparator()
2835   Вызывает KeyGen.Append(StaticShaderBindingLayoutSupport == ERHIStaticShaderBindingLayoutSupport::RayTracingOnly ? TEXT("SSBL-RT") : TEXT("SSBL"))
2839 Если (ShouldCompileRayTracingShadersForProject(Platform))
2841   Объявляет — static FShaderPlatformCachedIniValue<int32> CVarCompileRayTracingMaterialCHS(TEXT("r.RayTracing.CompileMaterialCHS"));
2842   Объявляет — static FShaderPlatformCachedIniValue<int32> CVarCompileRayTracingMaterialAHS(TEXT("r.RayTracing.CompileMaterialAHS"));
2844   Объявляет — static const auto CVarTextureLod = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.UseTextureLod"));
2846   Вызывает KeyGen.AppendSeparator()
2847   Вызывает KeyGen.Append(TEXT("RAY"))
2848   Вызывает KeyGen.AppendDebugText(TEXT("-CHS"))
2849   Вызывает KeyGen.AppendBoolInt(CVarCompileRayTracingMaterialCHS.Get(Platform) != 0)
2850   Вызывает KeyGen.AppendDebugText(TEXT("AHS"))
2851   Вызывает KeyGen.AppendBoolInt(CVarCompileRayTracingMaterialAHS.Get(Platform) != 0)
2852   Вызывает KeyGen.AppendDebugText(TEXT("LOD"))
2853   Вызывает KeyGen.AppendBoolInt(CVarTextureLod && CVarTextureLod->GetBool())
2856 Если (DoesPlatformSupportHeterogeneousVolumes(Platform))
2858   Объявляет — static const auto ShadowCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HeterogeneousVolumes.Shadows"));
2859   Если (ShadowCVar && ShadowCVar->GetValueOnAnyThread() != 0)
2861     Вызывает KeyGen.AppendSeparator()
2862     Вызывает KeyGen.Append(TEXT("HVSHADOW"))
2865   Объявляет — static const auto CompTranslucencyCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Translucency.HeterogeneousVolumes"));
2866   Если (CompTranslucencyCVar && CompTranslucencyCVar->GetValueOnAnyThread() != 0)
2868     Вызывает KeyGen.AppendSeparator()
2869     Вызывает KeyGen.Append(TEXT("HVCOMPTRANSL"))
2873 Если (ForceSimpleSkyDiffuse(Platform))
2875   Вызывает KeyGen.AppendSeparator()
2876   Вызывает KeyGen.Append(TEXT("SSD"))
2879 Если (VelocityEncodeDepth(Platform))
2881   Вызывает KeyGen.AppendSeparator()
2882   Вызывает KeyGen.Append(TEXT("VED"))
2885 Если (VelocitySupportsTemporalResponsiveness(Platform))
2887   Вызывает KeyGen.AppendSeparator()
2888   Вызывает KeyGen.Append(TEXT("VTR"))
2891 Если (VelocitySupportsPixelShaderMotionVectorWorldOffset(Platform))
2893   Вызывает KeyGen.AppendSeparator()
2894   Вызывает KeyGen.Append(TEXT("VPSMVWO"))
2898 Объявляет — const bool bSupportsAnisotropicMaterials = FDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(Platform);
2899 Вызывает KeyGen.AppendSeparator()
2900 Вызывает KeyGen.Append(TEXT("Aniso"))
2901 Вызывает KeyGen.AppendDebugText(TEXT("-"))
2902 Вызывает KeyGen.AppendBoolInt(bSupportsAnisotropicMaterials)
2907 Вызывает KeyGen.AppendSeparator()
2908 Вызывает KeyGen.Append(TEXT("Compr"))
2909 Объявляет — FName CompressionFormat = GetShaderCompressionFormat();
2910 Вызывает KeyGen.Append(CompressionFormat)
2911 Если (CompressionFormat == NAME_Oodle)
2913   Объявляет — FOodleDataCompression::ECompressor OodleCompressor;
2914   Объявляет — FOodleDataCompression::ECompressionLevel OodleLevel;
2915   Вызывает GetShaderCompressionOodleSettings(OodleCompressor, OodleLevel)
2916   Вызывает KeyGen.AppendSeparator()
2917   Вызывает KeyGen.Append(TEXT("Compr"))
2918   Вызывает KeyGen.Append(static_cast<int32>(OodleCompressor))
2919   Вызывает KeyGen.AppendSeparator()
2920   Вызывает KeyGen.AppendDebugText(TEXT("Lev"))
2921   Вызывает KeyGen.Append(static_cast<int32>(OodleLevel))
2927 Вызывает KeyGen.AppendSeparator()
2928 Вызывает KeyGen.Append(TEXT("ExclNonPipSh-"))
2929 Вызывает KeyGen.AppendBoolInt(ExcludeNonPipelinedShaderTypes(Platform))
2932 Вызывает KeyGen.AppendSeparator()
2933 Вызывает KeyGen.Append(TEXT("LWC-"))
2934 Вызывает KeyGen.Append(FMath::FloorToInt(FLargeWorldRenderScalar::GetTileSize()))
2936 Объявляет — uint64 ShaderPlatformPropertiesHash = FDataDrivenShaderPlatformInfo::GetShaderPlatformPropertiesHash(Platform);
2937 Вызывает KeyGen.AppendSeparator()
2938 Вызывает KeyGen.Append(ShaderPlatformPropertiesHash)
2940 Если (IsSingleLayerWaterDepthPrepassEnabled(Platform, GetMaxSupportedFeatureLevel(Platform)))
2942   Вызывает KeyGen.AppendSeparator()
2943   Вызывает KeyGen.Append(TEXT("SLWDP"))
2946 Если (IsGPUSkinPassThroughSupported(Platform))
2948   Вызывает KeyGen.AppendSeparator()
2949   Вызывает KeyGen.Append(TEXT("SKPassThrough1"))
2951 Иначе
2953   Вызывает KeyGen.AppendSeparator()
2954   Вызывает KeyGen.Append(TEXT("SKPassThrough0"))
2957 Если (DoesRuntimeSupportNanite(Platform, false, true))
2959   Вызывает KeyGen.AppendSeparator()
2960   Вызывает KeyGen.Append(TEXT("Nanite-"))
2961   Вызывает KeyGen.AppendDebugText(TEXT("Spline"))
2962   Вызывает KeyGen.Append(NaniteSplineMeshesSupported() ? 1 : 0)
2963   Вызывает KeyGen.AppendDebugText(TEXT("Skinned"))
2964   Вызывает KeyGen.Append(NaniteSkinnedMeshesSupported() ? 1 : 0)
2965   Вызывает KeyGen.AppendDebugText(TEXT("Assemblies"))
2966   Вызывает KeyGen.Append(NaniteAssembliesSupported() ? 1 : 0)
2967   Вызывает KeyGen.AppendDebugText(TEXT("Voxels"))
2968   Вызывает KeyGen.Append(NaniteVoxelsSupported() ? 1 : 0)
2969   Вызывает KeyGen.AppendDebugText(TEXT("Curves"))
2970   Вызывает KeyGen.Append(NaniteCurvesSupported() ? 1 : 0)
2971   Вызывает KeyGen.AppendDebugText(TEXT("Translucency"))
2972   Вызывает KeyGen.Append(NaniteTranslucencySupported() ? 1 : 0)
```

<a id="sym-1521523"></a>

## SetAdditionalShaderPermutationFlags

Source/Runtime/RenderCore/Private/Shader.cpp, строка 2978 · function

```
void SetAdditionalShaderPermutationFlags(EShaderPermutationFlags AdditionalFlags)
```

AST · строки 2978–2982

```
2980 Вызывает check(GAdditionalShaderPermutationFlags == EShaderPermutationFlags::None)
2981 Записывает в GAdditionalShaderPermutationFlags значение AdditionalFlags
```

<a id="sym-1521524"></a>

## GetShaderPermutationFlags

Source/Runtime/RenderCore/Private/Shader.cpp, строка 2984 · function

```
EShaderPermutationFlags GetShaderPermutationFlags(const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 2984–2992

```
2986 Объявляет — EShaderPermutationFlags Result = GAdditionalShaderPermutationFlags;
2987 Если (LayoutParams.WithEditorOnly())
2989   Обновляет Result операцией |= с EShaderPermutationFlags::HasEditorOnlyData
2991 Возвращает Result
```

<a id="sym-1521525"></a>

## RegisterRayTracingPayloadType

Source/Runtime/RenderCore/Private/Shader.cpp, строка 2994 · function

```
void RegisterRayTracingPayloadType(ERayTracingPayloadType PayloadType,uint32 PayloadSize,TRaytracingPayloadSizeFunction PayloadSizeFunction)
```

AST · строки 2994–3004

```
2997 Объявляет — uint32 PayloadTypeInt = static_cast<uint32>(PayloadType);
2998 Вызывает checkf(FMath::CountBits(PayloadTypeInt) == 1, TEXT("PayloadType should have only 1 bit set -- got %u"), PayloadTypeInt)
2999 Вызывает checkf(!IsRayTracingPayloadRegistered(PayloadType), TEXT("Payload type %u has already been registered"), PayloadTypeInt)
3000 Объявляет — int32 PayloadIndex = FPlatformMath::CountTrailingZeros(PayloadTypeInt);
3001 Записывает в RayTracingPayloadSizeFunctions[PayloadIndex] значение PayloadSizeFunction
3002 Записывает в RayTracingPayloadSizes[PayloadIndex] значение PayloadSizeFunction ? 0u : PayloadSize
3003 Обновляет RegisteredRayTracingPayloads операцией |= с PayloadTypeInt
```

<a id="sym-1521526"></a>

## GetRayTracingPayloadTypeMaxSize

Source/Runtime/RenderCore/Private/Shader.cpp, строка 3006 · function

```
uint32 GetRayTracingPayloadTypeMaxSize(ERayTracingPayloadType PayloadType)
```

AST · строки 3006–3027

```
3009 Объявляет — uint32 Result = 0;
3010 Вызывает checkf(IsRayTracingPayloadRegistered(PayloadType), TEXT("Payload type %u has not been registered"), uint32{EnumToUnderlyingType(PayloadType)})
3011 Цикл — for (uint32 PayloadTypeInt = static_cast<uint32>(PayloadType); PayloadTypeInt;)
3013   Объявляет — const int32 PayloadIndex = FPlatformMath::CountTrailingZeros(PayloadTypeInt);
3014   Если (RayTracingPayloadSizeFunctions[PayloadIndex] != nullptr)
3016     Записывает в Result значение FMath::Max(Result, RayTracingPayloadSizeFunctions[PayloadIndex]())
3018   Иначе
3020     Записывает в Result значение FMath::Max(Result, RayTracingPayloadSizes[PayloadIndex])
3024   Обновляет PayloadTypeInt операцией &= с ~(1u << PayloadIndex)
3026 Возвращает Result
```

<a id="sym-1521527"></a>

## FDispatchShaderBundleCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 17 · function

```
bool FDispatchShaderBundleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат RHISupportsShaderBundleDispatch с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает RHISupportsShaderBundleDispatch(Parameters.Platform)
```

<a id="sym-1521528"></a>

## FDispatchShaderBundleCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 22 · function

```
void FDispatchShaderBundleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 22–37

```
24 Если (FDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(Parameters.Platform))
26   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceBindful)
28 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
29 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
31 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), ThreadGroupSizeX)
32 Вызывает OutEnvironment.SetDefine(TEXT("USE_SHADER_ROOT_CONSTANTS"), RHISupportsShaderRootConstants(Parameters.Platform) ? 1 : 0)
33 Вызывает OutEnvironment.SetDefine(TEXT("BUNDLE_MODE_CS"), int32(ERHIShaderBundleMode::CS))
34 Вызывает OutEnvironment.SetDefine(TEXT("BUNDLE_MODE_MSPS"), int32(ERHIShaderBundleMode::MSPS))
35 Вызывает OutEnvironment.SetDefine(TEXT("BUNDLE_MODE_VSPS"), int32(ERHIShaderBundleMode::VSPS))
36 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1521529"></a>

## FDispatchShaderBundleWorkGraph::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 42 · function

```
bool FDispatchShaderBundleWorkGraph::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат RHISupportsWorkGraphs с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает RHISupportsWorkGraphs(Parameters.Platform)
```

<a id="sym-1521530"></a>

## FDispatchShaderBundleWorkGraph::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 47 · function

```
void FDispatchShaderBundleWorkGraph::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 47–52

```
49 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), ThreadGroupSizeX)
50 Вызывает OutEnvironment.SetDefine(TEXT("MAX_DISPATCHGRID_SIZEX"), (CVarShaderBundleMaxSize.GetValueOnAnyThread() + ThreadGroupSizeX - 1) / ThreadGroupSizeX)
51 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1521531"></a>

## FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 54 · function

```
int32 FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize()
```

AST · строки 54–58

```
56 Объявляет — static int32 ShaderBundleMaxSize = CVarShaderBundleMaxSize.GetValueOnAnyThread();
57 Возвращает ShaderBundleMaxSize
```

<a id="sym-1521532"></a>

## FDispatchShaderBundleWorkGraph::MakeInputRecord

Source/Runtime/RenderCore/Private/ShaderBundles.cpp, строка 60 · function

```
FDispatchShaderBundleWorkGraph::FEntryNodeRecord FDispatchShaderBundleWorkGraph::MakeInputRecord(uint32 RecordCount,uint32 ArgOffset,uint32 ArgStride,uint32 ArgsBindlessHandle)
```

AST · строки 60–63

```
62 Возвращает FEntryNodeRecord{ (RecordCount + ThreadGroupSizeX - 1) / ThreadGroupSizeX, RecordCount, FUintVector(ArgOffset, ArgStride, ArgsBindlessHandle) }
```

<a id="sym-1521533"></a>

## ModalErrorOrLog

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 30 · function

```
void ModalErrorOrLog(const FString & Title,const FString & Text,int64 CurrentFilePos=0,int64 ExpectedFileSize=0,bool bIsErrorFatal=true)
```

AST · строки 30–72

```
32 Объявляет — static FThreadSafeBool bModalReported;
34 Объявляет — FString BadFile;
35 Если (CurrentFilePos > ExpectedFileSize)
38   Записывает в BadFile значение FString::Printf(TEXT(" (Truncated or corrupt output file! Current file pos %lld, file size %lld)"), CurrentFilePos, ExpectedFileSize)
41 Если (bIsErrorFatal)
44   Вызывает GLog->Panic()
46   Если (FPlatformProperties::SupportsWindowedMode() && !FApp::IsUnattended())
48     Если (!bModalReported.AtomicSet(true))
50       Вызывает UE_LOGF(LogShaders, Error, "%ls\n%ls", *Text, *BadFile)
53       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Text), FText::FromString(Title))
54       Объявляет — constexpr bool bForceExit = true;
55       Вызывает FPlatformMisc::RequestExit(bForceExit, TEXT("ShaderCompiler.ModalErrorOrLog"))
57     Иначе
60       Вызывает FPlatformProcess::SleepInfinite()
63   Иначе
65     Вызывает UE_LOGF(LogShaders, Fatal, "%ls\n%ls\n%ls", *Title, *Text, *BadFile)
68 Иначе
70   Вызывает UE_LOGF(LogShaders, Error, "%ls\n%ls\n%ls", *Title, *Text, *BadFile)
```

<a id="sym-1521534"></a>

## GetFormatVersionMap

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 74 · function

```
TMap<FName,uint32> GetFormatVersionMap()
```

AST · строки 74–93

```
76 Объявляет — TMap<FName, uint32> FormatVersionMap;
78 Объявляет — const TArray<const class IShaderFormat*>& ShaderFormats = GetTargetPlatformManagerRef().GetShaderFormats();
79 Вызывает check(ShaderFormats.Num())
80 Цикл — for (int32 Index = 0; Index < ShaderFormats.Num(); Index++)
82   Объявляет — TArray<FName> OutFormats;
83   Вызывает ShaderFormats[Index]->GetSupportedFormats(OutFormats)
84   Вызывает check(OutFormats.Num())
85   Цикл — for (int32 InnerIndex = 0; InnerIndex < OutFormats.Num(); InnerIndex++)
87     Объявляет — uint32 Version = ShaderFormats[Index]->GetVersion(OutFormats[InnerIndex]);
88     Вызывает FormatVersionMap.Add(OutFormats[InnerIndex], Version)
92 Возвращает FormatVersionMap
```

<a id="sym-1521535"></a>

## GetCompileJobSuccessText

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 95 · function

```
const TCHAR * GetCompileJobSuccessText(FShaderCompileJob * SingleJob)
```

AST · строки 95–102

```
97 Если (SingleJob)
99   Возвращает SingleJob->Output.bSucceeded ? TEXT("Succeeded") : TEXT("Failed")
101 Возвращает TEXT("")
```

<a id="sym-1521536"></a>

## FShaderCompileWorkerUtil::LogQueuedCompileJobs

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 104 · function

```
void FShaderCompileWorkerUtil::LogQueuedCompileJobs(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,int32 NumProcessedJobs)
```

AST · строки 104–135

```
106 Если (NumProcessedJobs == -1)
108   Вызывает UE_LOGF(LogShaders, Error, "SCW %d Queued Jobs, Unknown number of processed jobs!", QueuedJobs.Num())
110 Иначе
112   Вызывает UE_LOGF(LogShaders, Error, "SCW %d Queued Jobs, Finished %d single jobs", QueuedJobs.Num(), NumProcessedJobs)
115 Цикл — for (int32 Index = 0; Index < QueuedJobs.Num(); ++Index)
117   Если (FShaderCompileJob* SingleJob = QueuedJobs[Index]->GetSingleShaderJob())
119     Вызывает UE_LOGF(LogShaders, Error, "Job %d [Single] %ls: %ls", Index, GetCompileJobSuccessText(SingleJob), *GetSingleJobCompilationDump(SingleJob))
121   Иначе
123     Объявляет — FShaderPipelineCompileJob* PipelineJob = QueuedJobs[Index]->GetShaderPipelineJob();
124     Вызывает UE_LOGF(LogShaders, Error, "Job %d: Pipeline %ls ", Index, PipelineJob->Key.ShaderPipeline->GetName())
125     Цикл — for (int32 JobIndex = 0; JobIndex < PipelineJob->StageJobs.Num(); ++JobIndex)
127       Объявляет — FShaderCompileJob* StageJob = PipelineJob->StageJobs[JobIndex]->GetSingleShaderJob();
128       Вызывает UE_LOGF(LogShaders, Error, "PipelineJob %d %ls: %ls", JobIndex, GetCompileJobSuccessText(StageJob), *GetSingleJobCompilationDump(StageJob))
134 Вызывает GLog->Flush()
```

<a id="sym-1521537"></a>

## ShaderCompileWorkerError::HandleGeneralCrash

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 140 · function

```
void ShaderCompileWorkerError::HandleGeneralCrash(const TCHAR * ExceptionInfo,const TCHAR * Callstack)
```

AST · строки 140–143

```
142 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker crashed"), *FString::Printf(TEXT("Exception:\n%s\n\nCallstack:\n%s"), ExceptionInfo, Callstack))
```

<a id="sym-1521538"></a>

## ShaderCompileWorkerError::HandleBadShaderFormatVersion

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 145 · function

```
void ShaderCompileWorkerError::HandleBadShaderFormatVersion(const TCHAR * Data)
```

AST · строки 145–148

```
147 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521539"></a>

## ShaderCompileWorkerError::HandleBadInputVersion

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 150 · function

```
void ShaderCompileWorkerError::HandleBadInputVersion(const TCHAR * Data)
```

AST · строки 150–153

```
152 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521540"></a>

## ShaderCompileWorkerError::HandleBadSingleJobHeader

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 155 · function

```
void ShaderCompileWorkerError::HandleBadSingleJobHeader(const TCHAR * Data)
```

AST · строки 155–158

```
157 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521541"></a>

## ShaderCompileWorkerError::HandleBadPipelineJobHeader

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 160 · function

```
void ShaderCompileWorkerError::HandleBadPipelineJobHeader(const TCHAR * Data)
```

AST · строки 160–163

```
162 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521542"></a>

## ShaderCompileWorkerError::HandleCantDeleteInputFile

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 165 · function

```
void ShaderCompileWorkerError::HandleCantDeleteInputFile(const TCHAR * Data)
```

AST · строки 165–168

```
167 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521543"></a>

## ShaderCompileWorkerError::HandleCantSaveOutputFile

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 170 · function

```
void ShaderCompileWorkerError::HandleCantSaveOutputFile(const TCHAR * Data)
```

AST · строки 170–173

```
172 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521544"></a>

## ShaderCompileWorkerError::HandleNoTargetShaderFormatsFound

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 175 · function

```
void ShaderCompileWorkerError::HandleNoTargetShaderFormatsFound(const TCHAR * Data)
```

AST · строки 175–178

```
177 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521545"></a>

## ShaderCompileWorkerError::HandleCantCompileForSpecificFormat

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 180 · function

```
void ShaderCompileWorkerError::HandleCantCompileForSpecificFormat(const TCHAR * Data)
```

AST · строки 180–183

```
182 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), Data)
```

<a id="sym-1521546"></a>

## ShaderCompileWorkerError::HandleOutputFileEmpty

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 185 · function

```
void ShaderCompileWorkerError::HandleOutputFileEmpty(const TCHAR * Filename)
```

AST · строки 185–188

```
187 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), FString::Printf(TEXT("Output file %s size is 0. Are you out of disk space?"), Filename))
```

<a id="sym-1521547"></a>

## ShaderCompileWorkerError::HandleOutputFileCorrupted

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 190 · function

```
void ShaderCompileWorkerError::HandleOutputFileCorrupted(const TCHAR * Filename,int64 ExpectedSize,int64 ActualSize)
```

AST · строки 190–193

```
192 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), FString::Printf(TEXT("Output file corrupted (expected %I64d bytes, but only got %I64d): %s"), ExpectedSize, ActualSize, Filename))
```

<a id="sym-1521548"></a>

## ShaderCompileWorkerError::HandleCrashInsidePlatformCompiler

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 195 · function

```
void ShaderCompileWorkerError::HandleCrashInsidePlatformCompiler(const TCHAR * Data)
```

AST · строки 195–201

```
199 Объявляет — constexpr bool bIsErrorFatal = false;
200 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), FString::Printf(TEXT("Crash inside the platform compiler:\n%s"), Data), 0, 0, bIsErrorFatal)
```

<a id="sym-1521549"></a>

## ShaderCompileWorkerError::HandleBadInputFile

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 203 · function

```
void ShaderCompileWorkerError::HandleBadInputFile(const TCHAR * Data)
```

AST · строки 203–206

```
205 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), FString::Printf(TEXT("Bad-input-file exception:\n%s"), Data))
```

<a id="sym-1521550"></a>

## ShaderCompileWorkerError::HandleMissingVirtualInputFile

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 208 · function

```
void ShaderCompileWorkerError::HandleMissingVirtualInputFile(const TCHAR * Data)
```

AST · строки 208–211

```
210 Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), FString::Printf(TEXT("Missing-virtual-input-file exception:\n%s"), Data))
```

<a id="sym-1521551"></a>

## ShaderCompileWorkerError::HandleOutOfMemory

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 213 · function

```
bool ShaderCompileWorkerError::HandleOutOfMemory(const TCHAR * ExceptionInfo,const TCHAR * Hostname,const FPlatformMemoryStats & MemoryStats,const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,bool bWillRetry)
```

AST с фрагментами · строки 213–248

```
215 Объявляет — constexpr int64 Gibibyte = 1024 * 1024 * 1024;
216 Объявляет — const FString ErrorReport = FString::Printf( TEXT("ShaderCompileWorker failed with out-of-memory (OOM) exception on machine \"%s\" (%s); MemoryStats:") TEXT("\n\tAvailablePhysical %llu (%.2f GiB)") TEXT("\n\t AvailableVirtual %llu (%.2f GiB)") TEXT("\n\t     UsedPhysical %llu (%.2f GiB)") TEXT("\n\t PeakUsedPhysical %llu (%.2f GiB)") TEXT("\n\t      UsedVirtual %llu (%.2f GiB)") TEXT("\n\t  PeakUsedVirtual %llu (%.2f GiB)"), Hostname, (ExceptionInfo[0] == TEXT('\0') ? TEXT("No exception information") : ExceptionInfo), MemoryStats.AvailablePhysical, double(MemoryStats.AvailablePhysical) / Gibibyte, MemoryStats.AvailableVirtual, double(MemoryStats.AvailableVirtual) / Gibibyte, MemoryStats.UsedPhysical, double(MemoryStats.UsedPhysical) / Gibibyte, MemoryStats.PeakUsedPhysical, double(MemoryStats.PeakUsedPhysical) / Gibibyte, MemoryStats.UsedVirtual, double(MemoryStats.UsedVirtual) / Gibibyte, MemoryStats.PeakUsedVirtual, double(MemoryStats.PeakUsedVirtual) / Gibibyte );
234 Если (bWillRetry)
237   Возвращает true
239 Иначе
241   Если (CVarShadersPropagateLocalWorkerOOMs.GetValueOnAnyThread())
243     Вызывает FPlatformMemory::OnOutOfMemory(0, 64)
245   Вызывает ModalErrorOrLog(TEXT("ShaderCompileWorker failed"), ErrorReport)
246   Возвращает false
```

<a id="sym-1521552"></a>

## FShaderCompileWorkerUtil::HandleWorkerCrash

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 254 · function

```
UE_DISABLE_OPTIMIZATION_SHIP bool FShaderCompileWorkerUtil::HandleWorkerCrash(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & OutputFile,int32 OutputVersion,int64 FileSize,FSCWErrorCode::ECode ErrorCode,int32 NumProcessedJobs,int32 CallstackLength,int32 ExceptionInfoLength,int32 HostnameLength,bool bWillRetry)
```

AST · строки 254–390

```
266 Объявляет — TArray<TCHAR> Callstack;
267 Вызывает Callstack.AddUninitialized(CallstackLength + 1)
268 Вызывает OutputFile.Serialize(Callstack.GetData(), CallstackLength * sizeof(TCHAR))
269 Записывает в Callstack[CallstackLength] значение TEXT('\0')
271 Объявляет — TArray<TCHAR> ExceptionInfo;
272 Вызывает ExceptionInfo.AddUninitialized(ExceptionInfoLength + 1)
273 Вызывает OutputFile.Serialize(ExceptionInfo.GetData(), ExceptionInfoLength * sizeof(TCHAR))
274 Записывает в ExceptionInfo[ExceptionInfoLength] значение TEXT('\0')
276 Объявляет — TArray<TCHAR> Hostname;
277 Вызывает Hostname.AddUninitialized(HostnameLength + 1)
278 Вызывает OutputFile.Serialize(Hostname.GetData(), HostnameLength * sizeof(TCHAR))
279 Записывает в Hostname[HostnameLength] значение TEXT('\0')
282 Объявляет — FPlatformMemoryStats MemoryStats;
283 Если (ErrorCode == FSCWErrorCode::OutOfMemory)
285   Операция — OutputFile << MemoryStats.AvailablePhysical << MemoryStats.AvailableVirtual << MemoryStats.UsedPhysical << MemoryStats.PeakUsedPhysical << MemoryStats.UsedVirtual << MemoryStats.PeakUsedVirtual
296 Объявляет — static const int32 MaxNumCharsForSourcePaths = 8192;
297 Объявляет — int32 JobInputSourcePathsLength = 0;
298 Объявляет — ANSICHAR JobInputSourcePaths[MaxNumCharsForSourcePaths];
299 Записывает в JobInputSourcePaths[0] значение 0
301 Объявляет — auto WriteInputSourcePathOntoStack = [&JobInputSourcePathsLength, &JobInputSourcePaths](const ANSICHAR* InputSourcePath) { if (InputSourcePath != nullptr && JobInputSourcePathsLength + 3 < MaxNumCharsForSourcePaths) { // Copy input source path into stack buffer int32 InputSourcePathLength = FMath::Min(FCStringAnsi::Strlen(InputSourcePath), (MaxNumCharsForSourcePaths - JobInputSourcePathsLength - 2)); FMemory::Memcpy(JobInputSourcePaths + JobInputSourcePathsLength, InputSourcePath, InputSourcePathLength); // Write newline character and put NUL character at the end JobInputSourcePathsLength += InputSourcePathLength; JobInputSourcePaths[JobInputSourcePathsLength] = TEXT('\n'); ++JobInputSourcePathsLength; JobInputSourcePaths[JobInputSourcePathsLength] = 0; } };
317 Объявляет — auto StoreInputDebugInfo = [&WriteInputSourcePathOntoStack, &JobInputSourcePathsLength, &JobInputSourcePaths](const FShaderCompilerInput& Input) { FString DebugInfo = FString::Printf(TEXT("%s:%s"), *Input.VirtualSourceFilePath, *Input.EntryPointName); WriteInputSourcePathOntoStack(TCHAR_TO_UTF8(*DebugInfo)); };
323 Перебор — for (auto CommonJob : QueuedJobs)
325   Если (FShaderCompileJob* SingleJob = CommonJob->GetSingleShaderJob())
327     Вызывает StoreInputDebugInfo(SingleJob->Input)
329   Иначе
329     Если (FShaderPipelineCompileJob* PipelineJob = CommonJob->GetShaderPipelineJob())
331       Цикл — for (int32 Job = 0; Job < PipelineJob->StageJobs.Num(); ++Job)
333         Если (FShaderCompileJob* SingleStageJob = PipelineJob->StageJobs[Job])
335           Вызывает StoreInputDebugInfo(SingleStageJob->Input)
342 Выбор ветви — switch (ErrorCode)
344   Ветка default
345   Ветка FSCWErrorCode::GeneralCrash
346     Вызывает LogQueuedCompileJobs(QueuedJobs, NumProcessedJobs)
347     Вызывает ShaderCompileWorkerError::HandleGeneralCrash(ExceptionInfo.GetData(), Callstack.GetData())
348     Выходит из ближайшего цикла или switch — break;
349   Ветка FSCWErrorCode::BadShaderFormatVersion
350     Вызывает ShaderCompileWorkerError::HandleBadShaderFormatVersion(ExceptionInfo.GetData())
351     Выходит из ближайшего цикла или switch — break;
352   Ветка FSCWErrorCode::BadInputVersion
353     Вызывает ShaderCompileWorkerError::HandleBadInputVersion(ExceptionInfo.GetData())
354     Выходит из ближайшего цикла или switch — break;
355   Ветка FSCWErrorCode::BadSingleJobHeader
356     Вызывает ShaderCompileWorkerError::HandleBadSingleJobHeader(ExceptionInfo.GetData())
357     Выходит из ближайшего цикла или switch — break;
358   Ветка FSCWErrorCode::BadPipelineJobHeader
359     Вызывает ShaderCompileWorkerError::HandleBadPipelineJobHeader(ExceptionInfo.GetData())
360     Выходит из ближайшего цикла или switch — break;
361   Ветка FSCWErrorCode::CantDeleteInputFile
362     Вызывает ShaderCompileWorkerError::HandleCantDeleteInputFile(ExceptionInfo.GetData())
363     Выходит из ближайшего цикла или switch — break;
364   Ветка FSCWErrorCode::CantSaveOutputFile
365     Вызывает ShaderCompileWorkerError::HandleCantSaveOutputFile(ExceptionInfo.GetData())
366     Выходит из ближайшего цикла или switch — break;
367   Ветка FSCWErrorCode::NoTargetShaderFormatsFound
368     Вызывает ShaderCompileWorkerError::HandleNoTargetShaderFormatsFound(ExceptionInfo.GetData())
369     Выходит из ближайшего цикла или switch — break;
370   Ветка FSCWErrorCode::CantCompileForSpecificFormat
371     Вызывает ShaderCompileWorkerError::HandleCantCompileForSpecificFormat(ExceptionInfo.GetData())
372     Выходит из ближайшего цикла или switch — break;
373   Ветка FSCWErrorCode::CrashInsidePlatformCompiler
374     Вызывает LogQueuedCompileJobs(QueuedJobs, NumProcessedJobs)
375     Вызывает ShaderCompileWorkerError::HandleCrashInsidePlatformCompiler(ExceptionInfo.GetData())
376     Выходит из ближайшего цикла или switch — break;
377   Ветка FSCWErrorCode::BadInputFile
378     Вызывает ShaderCompileWorkerError::HandleBadInputFile(ExceptionInfo.GetData())
379     Выходит из ближайшего цикла или switch — break;
380   Ветка FSCWErrorCode::MissingVirtualInputFile
381     Вызывает ShaderCompileWorkerError::HandleMissingVirtualInputFile(ExceptionInfo.GetData())
382     Выходит из ближайшего цикла или switch — break;
383   Ветка FSCWErrorCode::OutOfMemory
384     Возвращает ShaderCompileWorkerError::HandleOutOfMemory(ExceptionInfo.GetData(), Hostname.GetData(), MemoryStats, QueuedJobs, bWillRetry)
385   Ветка FSCWErrorCode::Success
387     Возвращает true
389 Возвращает false
```

<a id="sym-1521553"></a>

## FShaderCompileWorkerUtil::HandleWorkerCrash::__anonf98d96430102

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 302 · function

```
FShaderCompileWorkerUtil::HandleWorkerCrash::__anonf98d96430102(const ANSICHAR* InputSourcePath)
```

Лямбда AST · строки 302–315

```
301 Захват лямбды — [&JobInputSourcePathsLength, &JobInputSourcePaths]
303 Если (InputSourcePath != nullptr && JobInputSourcePathsLength + 3 < MaxNumCharsForSourcePaths)
306   Объявляет — int32 InputSourcePathLength = FMath::Min(FCStringAnsi::Strlen(InputSourcePath), (MaxNumCharsForSourcePaths - JobInputSourcePathsLength - 2));
307   Вызывает FMemory::Memcpy(JobInputSourcePaths + JobInputSourcePathsLength, InputSourcePath, InputSourcePathLength)
310   Обновляет JobInputSourcePathsLength операцией += с InputSourcePathLength
311   Записывает в JobInputSourcePaths[JobInputSourcePathsLength] значение TEXT('\n')
312   Операция — ++JobInputSourcePathsLength
313   Записывает в JobInputSourcePaths[JobInputSourcePathsLength] значение 0
```

<a id="sym-1521554"></a>

## FShaderCompileWorkerUtil::HandleWorkerCrash::__anonf98d96430202

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 318 · function

```
FShaderCompileWorkerUtil::HandleWorkerCrash::__anonf98d96430202(const FShaderCompilerInput& Input)
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — [&WriteInputSourcePathOntoStack, &JobInputSourcePathsLength, &JobInputSourcePaths]
319 Объявляет — FString DebugInfo = FString::Printf(TEXT("%s:%s"), *Input.VirtualSourceFilePath, *Input.EntryPointName);
320 Вызывает WriteInputSourcePathOntoStack(TCHAR_TO_UTF8(*DebugInfo))
```

<a id="sym-1521555"></a>

## SplitJobsByType

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 394 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void SplitJobsByType(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,TArray<FShaderCompileJob * > & OutQueuedSingleJobs,TArray<FShaderPipelineCompileJob * > & OutQueuedPipelineJobs)
```

AST · строки 394–413

```
396 Цикл — for (int32 Index = 0; Index < QueuedJobs.Num(); ++Index)
398   Объявляет — FShaderCommonCompileJobPtr CommonJob = QueuedJobs[Index];
399   Если (FShaderCompileJob* SingleJob = CommonJob->GetSingleShaderJob())
401     Вызывает OutQueuedSingleJobs.Add(SingleJob)
404   Иначе
404     Если (FShaderPipelineCompileJob* PipelineJob = CommonJob->GetShaderPipelineJob())
406       Вызывает OutQueuedPipelineJobs.Add(PipelineJob)
408     Иначе
410       Вызывает checkf(0, TEXT("FShaderCommonCompileJob::Type=%d is not a valid type for a shader compile job"), (int32)CommonJob->Type)
```

<a id="sym-1521556"></a>

## FShaderCompileWorkerUtil::WriteTasks

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 416 · function

```
bool FShaderCompileWorkerUtil::WriteTasks(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & InTransferFile,EWriteTasksFlags Flags,TArray<FMemoryView> * OutCompressedSource)
```

AST · строки 416–644

```
418 Объявляет — int32 InputVersion = ShaderCompileWorkerInputVersion;
419 Операция — InTransferFile << InputVersion
421 Объявляет — TArray<uint8> UncompressedArray;
422 Объявляет — FMemoryWriter TransferMemory(UncompressedArray);
423 Объявляет — bool bCompressTaskFile = EnumHasAnyFlags(Flags, FShaderCompileWorkerUtil::EWriteTasksFlags::CompressTaskFile);
424 Объявляет — FArchive& TransferFile = bCompressTaskFile ? TransferMemory : InTransferFile;
425 Если (!bCompressTaskFile)
428   Объявляет — FString FormatNone = FName(NAME_None).ToString();
429   Операция — TransferFile << FormatNone
432 Объявляет — static TMap<FName, uint32> FormatVersionMap = GetFormatVersionMap();
434 Операция — TransferFile << FormatVersionMap
436 Объявляет — TArray<FShaderCompileJob*> QueuedSingleJobs;
437 Объявляет — TArray<FShaderPipelineCompileJob*> QueuedPipelineJobs;
438 Вызывает SplitJobsByType(QueuedJobs, QueuedSingleJobs, QueuedPipelineJobs)
440 Объявляет — TArray<TRefCountPtr<FSharedShaderCompilerEnvironment>> SharedEnvironments;
441 Объявляет — TArray<const FShaderParametersMetadata*> RequestShaderParameterStructures;
446 Цикл — for (int32 JobIndex = 0; JobIndex < QueuedSingleJobs.Num(); JobIndex++)
448   Объявляет — FShaderCompileJob* Job = QueuedSingleJobs[JobIndex];
449   Вызывает Job->Input.GatherSharedInputs(SharedEnvironments, RequestShaderParameterStructures)
450   Если (OutCompressedSource)
452     Вызывает OutCompressedSource->Add(Job->PreprocessOutput.GetCompressedSource())
453     Если (Job->SecondaryPreprocessOutput.IsValid())
455       Вызывает OutCompressedSource->Add(Job->SecondaryPreprocessOutput->GetCompressedSource())
460 Цикл — for (int32 JobIndex = 0; JobIndex < QueuedPipelineJobs.Num(); JobIndex++)
462   Объявляет — auto* PipelineJob = QueuedPipelineJobs[JobIndex];
463   Объявляет — int32 NumStageJobs = PipelineJob->StageJobs.Num();
465   Цикл — for (int32 Index = 0; Index < NumStageJobs; Index++)
467     Объявляет — FShaderCompileJob* Job = PipelineJob->StageJobs[Index];
468     Вызывает Job->Input.GatherSharedInputs(SharedEnvironments, RequestShaderParameterStructures)
469     Если (OutCompressedSource)
471       Вызывает OutCompressedSource->Add(Job->PreprocessOutput.GetCompressedSource())
472       Если (Job->SecondaryPreprocessOutput.IsValid())
474         Вызывает OutCompressedSource->Add(Job->SecondaryPreprocessOutput->GetCompressedSource())
480 Объявляет — int32 NumSharedEnvironments = SharedEnvironments.Num();
481 Операция — TransferFile << NumSharedEnvironments
483 Цикл — for (int32 EnvironmentIndex = 0; EnvironmentIndex < SharedEnvironments.Num(); EnvironmentIndex++)
485   Вызывает SharedEnvironments[EnvironmentIndex]->SerializeCompilationDependencies(TransferFile)
490 Объявляет — TArray<const FShaderParametersMetadata*> AllShaderParameterStructures;
493 Цикл — for (int32 StructId = 0; StructId < RequestShaderParameterStructures.Num(); StructId++)
495   Вызывает RequestShaderParameterStructures[StructId]->IterateStructureMetadataDependencies( [&](const FShaderParametersMetadata* Struct) { AllShaderParameterStructures.AddUnique(Struct); })
503 Объявляет — int32 NumParameterStructures = AllShaderParameterStructures.Num();
504 Операция — TransferFile << NumParameterStructures
505 Перебор — for (const FShaderParametersMetadata* Struct : AllShaderParameterStructures)
507   Объявляет — FString LayoutName = Struct->GetLayout().GetDebugName();
508   Объявляет — FString StructTypeName = Struct->GetStructTypeName();
509   Объявляет — FString ShaderVariableName = Struct->GetShaderVariableName();
510   Объявляет — uint8 UseCase = uint8(Struct->GetUseCase());
511   Объявляет — FString StructFileName = FString(ANSI_TO_TCHAR(Struct->GetFileName()));
512   Объявляет — int32 StructFileLine = Struct->GetFileLine();
513   Объявляет — uint32 Size = Struct->GetSize();
514   Объявляет — int32 MemberCount = Struct->GetMembers().Num();
516   Операция — static_assert(sizeof(UseCase) == sizeof(FShaderParametersMetadata::EUseCase), "Cast failure.");
518   Операция — TransferFile << LayoutName
519   Операция — TransferFile << StructTypeName
520   Операция — TransferFile << ShaderVariableName
521   Операция — TransferFile << UseCase
522   Операция — TransferFile << StructFileName
523   Операция — TransferFile << StructFileLine
524   Операция — TransferFile << Size
525   Операция — TransferFile << MemberCount
527   Перебор — for (const FShaderParametersMetadata::FMember& Member : Struct->GetMembers())
529     Объявляет — FString Name = Member.GetName();
530     Объявляет — FString ShaderType = Member.GetShaderType();
531     Объявляет — int32 FileLine = Member.GetFileLine();
532     Объявляет — uint32 Offset = Member.GetOffset();
533     Объявляет — uint8 BaseType = uint8(Member.GetBaseType());
534     Объявляет — uint8 PrecisionModifier = uint8(Member.GetPrecision());
535     Объявляет — uint32 NumRows = Member.GetNumRows();
536     Объявляет — uint32 NumColumns = Member.GetNumColumns();
537     Объявляет — uint32 NumElements = Member.GetNumElements();
538     Объявляет — int32 StructMetadataIndex = INDEX_NONE;
539     Если (Member.GetStructMetadata())
541       Записывает в StructMetadataIndex значение AllShaderParameterStructures.Find(Member.GetStructMetadata())
542       Вызывает check(StructMetadataIndex != INDEX_NONE)
545     Операция — static_assert(sizeof(BaseType) == sizeof(EUniformBufferBaseType), "Cast failure.");
546     Операция — static_assert(sizeof(PrecisionModifier) == sizeof(EShaderPrecisionModifier::Type), "Cast failure.");
548     Операция — TransferFile << Name
549     Операция — TransferFile << ShaderType
550     Операция — TransferFile << FileLine
551     Операция — TransferFile << Offset
552     Операция — TransferFile << BaseType
553     Операция — TransferFile << PrecisionModifier
554     Операция — TransferFile << NumRows
555     Операция — TransferFile << NumColumns
556     Операция — TransferFile << NumElements
557     Операция — TransferFile << StructMetadataIndex
562 Объявляет — bool bSkipSource = EnumHasAnyFlags(Flags, FShaderCompileWorkerUtil::EWriteTasksFlags::SkipSource);
566 Объявляет — int32 SingleJobHeader = ShaderCompileWorkerSingleJobHeader;
567 Операция — TransferFile << SingleJobHeader
569 Объявляет — int32 NumBatches = QueuedSingleJobs.Num();
570 Операция — TransferFile << NumBatches
573 Цикл — for (int32 JobIndex = 0; JobIndex < QueuedSingleJobs.Num(); JobIndex++)
575   Если (bSkipSource)
577     Вызывает QueuedSingleJobs[JobIndex]->SerializeWorkerInputNoSource(TransferFile)
579   Иначе
581     Вызывает QueuedSingleJobs[JobIndex]->SerializeWorkerInput(TransferFile)
583   Вызывает QueuedSingleJobs[JobIndex]->Input.SerializeSharedInputs(TransferFile, SharedEnvironments, AllShaderParameterStructures)
589 Объявляет — int32 PipelineJobHeader = ShaderCompileWorkerPipelineJobHeader;
590 Операция — TransferFile << PipelineJobHeader
592 Объявляет — int32 NumBatches = QueuedPipelineJobs.Num();
593 Операция — TransferFile << NumBatches
594 Цикл — for (int32 JobIndex = 0; JobIndex < QueuedPipelineJobs.Num(); JobIndex++)
596   Объявляет — auto* PipelineJob = QueuedPipelineJobs[JobIndex];
597   Объявляет — FString PipelineName = PipelineJob->Key.ShaderPipeline->GetName();
598   Операция — TransferFile << PipelineName
599   Объявляет — int32 NumStageJobs = PipelineJob->StageJobs.Num();
600   Операция — TransferFile << NumStageJobs
601   Цикл — for (int32 Index = 0; Index < NumStageJobs; Index++)
603     Если (bSkipSource)
605       Вызывает PipelineJob->StageJobs[Index]->SerializeWorkerInputNoSource(TransferFile)
607     Иначе
609       Вызывает PipelineJob->StageJobs[Index]->SerializeWorkerInput(TransferFile)
611     Вызывает PipelineJob->StageJobs[Index]->Input.SerializeSharedInputs(TransferFile, SharedEnvironments, AllShaderParameterStructures)
616 Если (bCompressTaskFile)
618   Вызывает TransferFile.Close()
620   Объявляет — FName CompressionFormatToUse = NAME_Oodle;
622   Объявляет — FString FormatName = CompressionFormatToUse.ToString();
623   Операция — InTransferFile << FormatName
626   Объявляет — int32 UncompressedDataSize = UncompressedArray.Num();
627   Вызывает checkf(UncompressedDataSize != 0, TEXT("Did not write any data to the task file for the compression."))
628   Операция — InTransferFile << UncompressedDataSize
631   Объявляет — int32 CompressedSizeBound = FCompression::CompressMemoryBound(CompressionFormatToUse, static_cast<int32>(UncompressedDataSize));
632   Объявляет — TArray<uint8> CompressedBuffer;
633   Вызывает CompressedBuffer.SetNumUninitialized(CompressedSizeBound)
635   Объявляет — int32 ActualCompressedSize = CompressedSizeBound;
636   Объявляет — bool bSucceeded = FCompression::CompressMemory(CompressionFormatToUse, CompressedBuffer.GetData(), ActualCompressedSize, UncompressedArray.GetData(), UncompressedDataSize, COMPRESS_BiasSpeed);
637   Вызывает checkf(ActualCompressedSize <= CompressedSizeBound, TEXT("Compressed size was larger than the bound - we stomped the memory."))
638   Вызывает CompressedBuffer.SetNum(ActualCompressedSize, EAllowShrinking::No)
640   Операция — InTransferFile << CompressedBuffer
643 Возвращает InTransferFile.Close()
```

<a id="sym-1521557"></a>

## FShaderCompileWorkerUtil::WriteTasks::__anonf98d96430302

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 497 · function

```
FShaderCompileWorkerUtil::WriteTasks::__anonf98d96430302(const FShaderParametersMetadata* Struct)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [&]
498 Вызывает AllShaderParameterStructures.AddUnique(Struct)
```

<a id="sym-1521558"></a>

## WriteShaderCompileWorkerDebugCommandLine

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 650 · function

```
void WriteShaderCompileWorkerDebugCommandLine(FShaderCommonCompileJob & Job,const FString & JobDebugInfoPath,const FString & InputFilePath,FShaderDebugDataContext & Ctx)
```

AST · строки 650–685

```
653 Объявляет — TStringBuilder<512> JobArgsPath;
654 Вызывает FPathViews::Append(JobArgsPath, JobDebugInfoPath, TEXT("DebugCompileArgs.txt"))
656 Объявляет — TStringBuilder<512> CmdLine;
657 Операция — CmdLine << TEXT("\"") << JobDebugInfoPath << TEXT("\"")
658 Операция — CmdLine << TEXT(" 0 \"DebugCompile\" ")
666 Объявляет — FString InputFilePathRelative = InputFilePath;
667 Вызывает FPaths::MakePathRelativeTo(InputFilePathRelative, JobArgsPath.ToString())
668 Операция — CmdLine << InputFilePathRelative << TEXT(" ") << DebugWorkerOutputFileName
670 Операция — CmdLine << " -DebugSourceFiles="
671 Объявляет — TArray<FString> RelativeSourcePaths;
672 Вызывает RelativeSourcePaths.Reserve(Ctx.DebugSourceFiles.Num())
673 Перебор — for (const TPair<EShaderFrequency, FString>& SourceFilePair : Ctx.DebugSourceFiles)
675   Объявляет — FString SourceFile = SourceFilePair.Value;
678   Вызывает FPaths::MakePathRelativeTo(SourceFile, JobArgsPath.ToString())
679   Вызывает RelativeSourcePaths.Add(SourceFile)
681 Вызывает CmdLine.JoinQuoted(RelativeSourcePaths, TEXT(","), TEXT("\""))
682 Операция — CmdLine << " -TimeToLive=0.0f -KeepInput"
684 Вызывает FFileHelper::SaveStringToFile(CmdLine.ToString(), JobArgsPath.ToString())
```

<a id="sym-1521559"></a>

## FShaderCompileWorkerUtil::DumpDebugCompileInput

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 687 · function

```
void FShaderCompileWorkerUtil::DumpDebugCompileInput(FShaderCommonCompileJob & Job,FShaderDebugDataContext & Ctx)
```

AST · строки 687–718

```
689 Объявляет — FString CreatedInput;
690 Вызывает Job.ForEachSingleShaderJob([&CreatedInput, &Job, &Ctx](FShaderCompileJob& SingleJob) { const FString& JobDebugPath = SingleJob.Input.DumpDebugInfoPath; FString JobInput = JobDebugPath / DebugWorkerInputFileName; if (CreatedInput.IsEmpty()) { TArray<FShaderCommonCompileJobPtr> SingleJobArray; // export the .in file for just the "root" job; this is either a single job in which case this lambda will only be called once // (and Job == SingleJob), or it's a pipeline job and we want to export a single input file for all jobs and reference it for each stage directory SingleJobArray.Add(&Job); CreatedInput = JobInput; FArchive* DebugWorkerInputFileWriter = IFileManager::Get().CreateFileWriter(*CreatedInput, FILEWRITE_NoFail); WriteTasks( SingleJobArray, *DebugWorkerInputFileWriter, // Always compress the debug input files; they are rather large so this saves some disk space EWriteTasksFlags::CompressTaskFile | // Do not include source code in the debug files; this will be read from the debug usf to maintain readability and save disk space EWriteTasksFlags::SkipSource); DebugWorkerInputFileWriter->Close(); delete DebugWorkerInputFileWriter; } // Always write out the DebugCompileArgs.txt for every stage; this will always run the full pipeline compile for pipeline jobs, // but is just a workflow improvement (so you can navigate to the debug folder for any particular problematic stage and run the full job // without having to know which stage folder contains the input file). WriteShaderCompileWorkerDebugCommandLine(SingleJob, JobDebugPath, CreatedInput, Ctx); })
```

<a id="sym-1521560"></a>

## FShaderCompileWorkerUtil::DumpDebugCompileInput::__anonf98d96430402

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 691 · function

```
FShaderCompileWorkerUtil::DumpDebugCompileInput::__anonf98d96430402(FShaderCompileJob& SingleJob)
```

Лямбда AST · строки 691–717

```
690 Захват лямбды — [&CreatedInput, &Job, &Ctx]
692 Объявляет — const FString& JobDebugPath = SingleJob.Input.DumpDebugInfoPath;
693 Объявляет — FString JobInput = JobDebugPath / DebugWorkerInputFileName;
694 Если (CreatedInput.IsEmpty())
696   Объявляет — TArray<FShaderCommonCompileJobPtr> SingleJobArray;
699   Вызывает SingleJobArray.Add(&Job)
700   Записывает в CreatedInput значение JobInput
701   Объявляет — FArchive* DebugWorkerInputFileWriter = IFileManager::Get().CreateFileWriter(*CreatedInput, FILEWRITE_NoFail);
702   Вызывает WriteTasks( SingleJobArray, *DebugWorkerInputFileWriter, // Always compress the debug input files; they are rather large so this saves some disk space EWriteTasksFlags::CompressTaskFile | // Do not include source code in the debug files; this will be read from the debug usf to maintain readability and save disk space EWriteTasksFlags::SkipSource)
709   Вызывает DebugWorkerInputFileWriter->Close()
710   Операция — delete DebugWorkerInputFileWriter
716 Вызывает WriteShaderCompileWorkerDebugCommandLine(SingleJob, JobDebugPath, CreatedInput, Ctx)
```

<a id="sym-1521561"></a>

## ReadSingleJob

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 720 · function

```
void ReadSingleJob(FShaderCompileJob * CurrentJob,FArchive & WorkerOutputFileReader)
```

AST с фрагментами · строки 720–729

```
722 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadSingleJob)
725 Вызывает CurrentJob->SerializeWorkerOutput(WorkerOutputFileReader)
728 Вызывает checkf(CurrentJob->Output.OutputHash != FShaderHash() || !CurrentJob->bSucceeded, TEXT("OutputHash for a successful job was not set in the shader compile worker!"))
```

<a id="sym-1521562"></a>

## FSCWOutputFileContext::FSCWOutputFileContext

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 737 · function

```
FSCWOutputFileContext::FSCWOutputFileContext(FArchive & OutputFile)
```

AST · строки 737–740

```
737 Инициализирует — : OutputFile(OutputFile)
739 Пустое тело функции.
```

<a id="sym-1521563"></a>

## FSCWOutputFileContext::ModalErrorOrLog

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 743 · function

```
void FSCWOutputFileContext::ModalErrorOrLog(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Format,Types...Args)
```

AST · строки 743–756

```
745 Объявляет — FString Text = FString::Printf(Format, Args...);
746 Записывает в Text значение FString::Printf(TEXT("File path: \"%s\"\n%s\nForgot to build ShaderCompileWorker or delete invalidated DerivedDataCache?"), *OutputFile.GetArchiveName(), *Text)
747 Объявляет — const TCHAR* Title = TEXT("Corrupted ShaderCompileWorker output file");
748 Если (FileSize > 0)
750   Вызывает ::ModalErrorOrLog(Title, Text, OutputFile.Tell(), FileSize)
752 Иначе
754   Вызывает ::ModalErrorOrLog(Title, Text, 0, 0)
```

<a id="sym-1521564"></a>

## FShaderCompileWorkerUtil::ReadTasks

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 761 · function

```
FSCWErrorCode::ECode FShaderCompileWorkerUtil::ReadTasks(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & OutputFile,FShaderCompileWorkerDiagnostics * OutWorkerDiagnostics,EReadTasksFlags Flags)
```

AST · строки 761–898

```
763 Объявляет — FSCWOutputFileContext OutputFileContext(OutputFile);
765 Если (OutputFile.TotalSize() == 0)
767   Вызывает ShaderCompileWorkerError::HandleOutputFileEmpty(*OutputFile.GetArchiveName())
770 Объявляет — int32 OutputVersion = ShaderCompileWorkerOutputVersion;
771 Операция — OutputFile << OutputVersion
773 Если (ShaderCompileWorkerOutputVersion != OutputVersion)
775   Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting output version %d, got %d instead!"), ShaderCompileWorkerOutputVersion, OutputVersion)
778 Операция — OutputFile << OutputFileContext.FileSize
781 Если (OutputFileContext.FileSize > OutputFile.TotalSize())
783   Вызывает ShaderCompileWorkerError::HandleOutputFileCorrupted(*OutputFile.GetArchiveName(), OutputFileContext.FileSize, OutputFile.TotalSize())
786 Объявляет — FShaderCompileWorkerDiagnostics WorkerDiagnostics;
787 Операция — OutputFile << WorkerDiagnostics
789 Если (OutWorkerDiagnostics)
791   Записывает в *OutWorkerDiagnostics значение WorkerDiagnostics
794 Объявляет — int32 NumProcessedJobs = 0;
795 Операция — OutputFile << NumProcessedJobs
797 Объявляет — int32 CallstackLength = 0;
798 Операция — OutputFile << CallstackLength
800 Объявляет — int32 ExceptionInfoLength = 0;
801 Операция — OutputFile << ExceptionInfoLength
803 Объявляет — int32 HostnameLength = 0;
804 Операция — OutputFile << HostnameLength
806 Объявляет — bool bWillRetry = EnumHasAnyFlags(Flags, EReadTasksFlags::WillRetry);
808 Если (WorkerDiagnostics.ErrorCode != FSCWErrorCode::Success)
811   Если (HandleWorkerCrash(QueuedJobs, OutputFile, OutputVersion, OutputFileContext.FileSize, (FSCWErrorCode::ECode)WorkerDiagnostics.ErrorCode, NumProcessedJobs, CallstackLength, ExceptionInfoLength, HostnameLength, bWillRetry))
813     Вызывает FSCWErrorCode::Reset()
814     Возвращает (FSCWErrorCode::ECode)WorkerDiagnostics.ErrorCode
818 Объявляет — TArray<FShaderCompileJob*> QueuedSingleJobs;
819 Объявляет — TArray<FShaderPipelineCompileJob*> QueuedPipelineJobs;
820 Вызывает SplitJobsByType(QueuedJobs, QueuedSingleJobs, QueuedPipelineJobs)
824 Объявляет — int32 SingleJobHeader = -1;
825 Операция — OutputFile << SingleJobHeader
826 Если (SingleJobHeader != ShaderCompileWorkerSingleJobHeader)
828   Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting single job header ID 0x%08X, got 0x%08X instead!"), ShaderCompileWorkerSingleJobHeader, SingleJobHeader)
831 Объявляет — int32 NumJobs;
832 Операция — OutputFile << NumJobs
833 Если (NumJobs != QueuedSingleJobs.Num())
835   Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting %d single %s, got %d instead!"), QueuedSingleJobs.Num(), (QueuedSingleJobs.Num() == 1 ? TEXT("job") : TEXT("jobs")), NumJobs)
837 Иначе
839   Цикл — for (int32 JobIndex = 0; JobIndex < NumJobs; JobIndex++)
841     Объявляет — auto* CurrentJob = QueuedSingleJobs[JobIndex];
842     Вызывает ReadSingleJob(CurrentJob, OutputFile)
849 Объявляет — int32 PipelineJobHeader = -1;
850 Операция — OutputFile << PipelineJobHeader
851 Если (PipelineJobHeader != ShaderCompileWorkerPipelineJobHeader)
853   Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting pipeline jobs header ID 0x%08X, got 0x%08X instead!"), ShaderCompileWorkerPipelineJobHeader, PipelineJobHeader)
856 Объявляет — int32 NumJobs;
857 Операция — OutputFile << NumJobs
858 Если (NumJobs != QueuedPipelineJobs.Num())
860   Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting %d pipeline %s, got %d instead!"), QueuedPipelineJobs.Num(), (QueuedPipelineJobs.Num() == 1 ? TEXT("job") : TEXT("jobs")), NumJobs)
862 Иначе
864   Цикл — for (int32 JobIndex = 0; JobIndex < NumJobs; JobIndex++)
866     Объявляет — FShaderPipelineCompileJob* CurrentJob = QueuedPipelineJobs[JobIndex];
868     Объявляет — FString PipelineName;
869     Операция — OutputFile << PipelineName
870     Объявляет — bool bSucceeded = false;
871     Операция — OutputFile << bSucceeded
872     Записывает в CurrentJob->bSucceeded значение bSucceeded
873     Если (PipelineName != CurrentJob->Key.ShaderPipeline->GetName())
875       Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting pipeline job \"%s\", got \"%s\" instead!"), CurrentJob->Key.ShaderPipeline->GetName(), *PipelineName)
878     Объявляет — int32 NumStageJobs = -1;
879     Операция — OutputFile << NumStageJobs
881     Если (NumStageJobs != CurrentJob->StageJobs.Num())
883       Вызывает OutputFileContext.ModalErrorOrLog(TEXT("Expecting %d stage pipeline %s, got %d instead!"), CurrentJob->StageJobs.Num(), (CurrentJob->StageJobs.Num() == 1 ? TEXT("job") : TEXT("jobs")), NumStageJobs)
885     Иначе
887       Цикл — for (int32 Index = 0; Index < NumStageJobs; Index++)
889         Объявляет — FShaderCompileJob* SingleJob = CurrentJob->StageJobs[Index];
890         Вызывает ReadSingleJob(SingleJob, OutputFile)
897 Возвращает FSCWErrorCode::Success
```

<a id="sym-1521565"></a>

## FShaderCompileWorkerUtil::GetShaderFormats

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 900 · function

```
const TArray<const IShaderFormat * > & FShaderCompileWorkerUtil::GetShaderFormats()
```

Границы Ctags · строки 900–917

```
902 Объявляет — static const TArray<const IShaderFormat*> Formats = [] { TArray<const IShaderFormat*> Output; TArray<FName> Modules; FModuleManager::Get().FindModules(SHADERFORMAT_MODULE_WILDCARD, Modules); for (FName Module : Modules) { if (IShaderFormat* Format = FModuleManager::LoadModuleChecked<IShaderFormatModule>(Module).GetShaderFormat()) { Output.Add(Format); } } return Output; }();
916 Возвращает Formats
```

<a id="sym-1521566"></a>

## FShaderCompileWorkerUtil::GetShaderFormats::__anonf98d96430502

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 903 · function

```
FShaderCompileWorkerUtil::GetShaderFormats::__anonf98d96430502
```

Лямбда AST · строки 903–915

```
902 Захват лямбды — []
904 Объявляет — TArray<const IShaderFormat*> Output;
905 Объявляет — TArray<FName> Modules;
906 Вызывает FModuleManager::Get().FindModules(SHADERFORMAT_MODULE_WILDCARD, Modules)
907 Перебор — for (FName Module : Modules)
909   Если (IShaderFormat* Format = FModuleManager::LoadModuleChecked<IShaderFormatModule>(Module).GetShaderFormat())
911     Вызывает Output.Add(Format)
914 Возвращает Output
```

<a id="sym-1521567"></a>

## GetShaderFormatVersionMap

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 920 · function

```
const TMap<FName,uint32> & GetShaderFormatVersionMap()
```

Границы Ctags · строки 920–940

```
922 Объявляет — static const TMap<FName, uint32> Versions = [] { TMap<FName, uint32> Output; for (const IShaderFormat* ShaderFormat : FShaderCompileWorkerUtil::GetShaderFormats()) { TRACE_CPUPROFILER_EVENT_SCOPE(ShaderFormat); TArray<FName> Formats; ShaderFormat->GetSupportedFormats(Formats); for (FName Format : Formats) { UE_LOGFMT(LogShaders, Display, "Available Shader Format {Format}", Format); uint32 Version = ShaderFormat->GetVersion(Format); Output.Add(Format, Version); } } return Output; }();
939 Возвращает Versions
```

<a id="sym-1521568"></a>

## GetShaderFormatVersionMap::__anonf98d96430602

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 923 · function

```
GetShaderFormatVersionMap::__anonf98d96430602
```

Лямбда AST · строки 923–938

```
922 Захват лямбды — []
924 Объявляет — TMap<FName, uint32> Output;
925 Перебор — for (const IShaderFormat* ShaderFormat : FShaderCompileWorkerUtil::GetShaderFormats())
927   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderFormat)
928   Объявляет — TArray<FName> Formats;
929   Вызывает ShaderFormat->GetSupportedFormats(Formats)
930   Перебор — for (FName Format : Formats)
932     Вызывает UE_LOGFMT(LogShaders, Display, "Available Shader Format {Format}", Format)
933     Объявляет — uint32 Version = ShaderFormat->GetVersion(Format);
934     Вызывает Output.Add(Format, Version)
937 Возвращает Output
```

<a id="sym-1521569"></a>

## VerifyFormatVersions

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 942 · function

```
bool VerifyFormatVersions(const TMap<FName,uint32> & FormatVersionMap,TMap<FName,uint32> & ReceivedFormatVersionMap)
```

AST · строки 942–956

```
944 Перебор — for (const TTuple<FName, uint32>& Pair : ReceivedFormatVersionMap)
946   Если (const uint32* Expected = FormatVersionMap.Find(Pair.Key))
948     Если (Pair.Value != *Expected)
950       Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadShaderFormatVersion, FString::Printf(TEXT("Mismatched shader version for format %s: Found version %u but expected %u; did you forget to build ShaderCompilerWorker?"), *Pair.Key.ToString(), Pair.Value, *Expected))
951       Возвращает false
955 Возвращает true
```

<a id="sym-1521570"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 958 · function

```
void FShaderCompileWorkerUtil::ProcessInputFromArchive(FArchive * InputFilePtr,const FString & DumpDebugInfoPathOverride,TConstArrayView<FString> DebugSourceFiles,TFunctionRef<TArray<uint8> (int32)> LoadVirtualSourceFile,int32 & OutNumProcessedJobs,TArray<FShaderCompileJob> & OutSingleJobs,TArray<FShaderPipelineCompileJob> & OutPipelineJobs,TArray<FString> & OutPipelineNames)
```

AST с фрагментами · строки 958–1356

```
968 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessInputFromArchive)
970 Объявляет — int32 InputVersion;
971 Операция — *InputFilePtr << InputVersion
972 Если (ShaderCompileWorkerInputVersion != InputVersion)
974   Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadInputVersion, FString::Printf(TEXT("Exiting due to ShaderCompilerWorker expecting input version %d, got %d instead! Did you forget to build ShaderCompilerWorker?"), ShaderCompileWorkerInputVersion, InputVersion))
975   Завершает вызов без значения
978 Объявляет — FString CompressionFormatString;
979 Операция — *InputFilePtr << CompressionFormatString
980 Объявляет — FName CompressionFormat(*CompressionFormatString);
982 Объявляет — const bool bWasCompressed = !CompressionFormat.IsNone();
984 Объявляет — TArray<uint8> UncompressedData;
985 Если (bWasCompressed)
987   Объявляет — int32 UncompressedDataSize = 0;
988   Операция — *InputFilePtr << UncompressedDataSize
990   Если (UncompressedDataSize == 0)
992     Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadInputFile, TEXT("Exiting due to bad input file to ShaderCompilerWorker (uncompressed size is 0)! Did you forget to build ShaderCompilerWorker?"))
993     Завершает вызов без значения
996   Вызывает UncompressedData.SetNumUninitialized(UncompressedDataSize)
997   Объявляет — TArray<uint8> CompressedData;
998   Операция — *InputFilePtr << CompressedData
999   Если (!FCompression::UncompressMemory(CompressionFormat, UncompressedData.GetData(), UncompressedDataSize, CompressedData.GetData(), CompressedData.Num()))
1001     Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadInputFile, FString::Printf(TEXT("Exiting due to bad input file to ShaderCompilerWorker (cannot uncompress with the format %s)! Did you forget to build ShaderCompilerWorker?"), *CompressionFormatString))
1002     Завершает вызов без значения
1005 Объявляет — FMemoryReader InputMemory(UncompressedData);
1006 Объявляет — FArchive& InputFile = bWasCompressed ? InputMemory : *InputFilePtr;
1008 Объявляет — TMap<FName, uint32> ReceivedFormatVersionMap;
1009 Операция — InputFile << ReceivedFormatVersionMap
1011 Объявляет — const TMap<FName, uint32>& FormatVersionMap = GetShaderFormatVersionMap();
1013 Объявляет — const bool bIsDebugCompile = !DebugSourceFiles.IsEmpty();
1017 Если (!bIsDebugCompile && !VerifyFormatVersions(FormatVersionMap, ReceivedFormatVersionMap))
1019   Завершает вызов без значения
1023 Вызывает InitializeShaderHashCache()
1026 Объявляет — TArray<TUniquePtr<FString>> AllocatedStrings;
1027 Объявляет — auto DeserializeConstTCHAR = [&AllocatedStrings](FArchive& Archive) { FString Name; Archive << Name; const TCHAR* CharName = nullptr; if (Name.Len() != 0) { if (AllocatedStrings.GetSlack() == 0) { AllocatedStrings.Reserve(AllocatedStrings.Num() + 1024); } CharName = **AllocatedStrings.Add_GetRef(MakeUnique<FString>(MoveTemp(Name))); } return CharName; };
1045 Объявляет — TArray<TUniquePtr<FAnsiString>> AllocatedAnsiStrings;
1046 Объявляет — auto DeserializeConstANSICHAR = [&AllocatedAnsiStrings](FArchive& Archive) { FString Name; Archive << Name; const ANSICHAR* CharName = nullptr; if (Name.Len() != 0) { if (AllocatedAnsiStrings.GetSlack() == 0) { AllocatedAnsiStrings.Reserve(AllocatedAnsiStrings.Num() + 1024); } CharName = **AllocatedAnsiStrings.Add_GetRef(MakeUnique<FAnsiString>(MoveTemp(Name))); } return CharName; };
1064 Объявляет — TArray<FShaderCompilerEnvironment> SharedEnvironments;
1066 Объявляет — int32 NumSharedEnvironments = 0;
1067 Операция — InputFile << NumSharedEnvironments
1068 Вызывает SharedEnvironments.Empty(NumSharedEnvironments)
1069 Вызывает SharedEnvironments.AddDefaulted(NumSharedEnvironments)
1071 Цикл — for (int32 EnvironmentIndex = 0; EnvironmentIndex < NumSharedEnvironments; EnvironmentIndex++)
1073   Вызывает SharedEnvironments[EnvironmentIndex].SerializeCompilationDependencies(InputFile)
1079 Объявляет — TArray<TUniquePtr<FShaderParametersMetadata>> ParameterStructures;
1081 Объявляет — int32 NumParameterStructures = 0;
1082 Операция — InputFile << NumParameterStructures
1083 Вызывает ParameterStructures.Reserve(NumParameterStructures)
1085 Цикл — for (int32 StructIndex = 0; StructIndex < NumParameterStructures; StructIndex++)
1087   Объявляет — const TCHAR* LayoutName;
1088   Объявляет — const TCHAR* StructTypeName;
1089   Объявляет — const TCHAR* ShaderVariableName;
1090   Объявляет — FShaderParametersMetadata::EUseCase UseCase;
1091   Объявляет — const ANSICHAR* StructFileName;
1092   Объявляет — int32 StructFileLine;
1093   Объявляет — uint32 Size;
1094   Объявляет — int32 MemberCount;
1096   Записывает в LayoutName значение DeserializeConstTCHAR(InputFile)
1097   Записывает в StructTypeName значение DeserializeConstTCHAR(InputFile)
1098   Записывает в ShaderVariableName значение DeserializeConstTCHAR(InputFile)
1099   Операция — InputFile << UseCase
1100   Записывает в StructFileName значение DeserializeConstANSICHAR(InputFile)
1101   Операция — InputFile << StructFileLine
1102   Операция — InputFile << Size
1103   Операция — InputFile << MemberCount
1105   Объявляет — TArray<FShaderParametersMetadata::FMember> Members;
1106   Вызывает Members.Reserve(MemberCount)
1108   Цикл — for (int32 MemberIndex = 0; MemberIndex < MemberCount; MemberIndex++)
1110     Объявляет — const TCHAR* Name;
1111     Объявляет — const TCHAR* ShaderType;
1112     Объявляет — int32 FileLine;
1113     Объявляет — uint32 Offset;
1114     Объявляет — uint8 BaseType;
1115     Объявляет — uint8 PrecisionModifier;
1116     Объявляет — uint32 NumRows;
1117     Объявляет — uint32 NumColumns;
1118     Объявляет — uint32 NumElements;
1119     Объявляет — int32 StructMetadataIndex;
1121     Операция — static_assert(sizeof(BaseType) == sizeof(EUniformBufferBaseType), "Cast failure.");
1122     Операция — static_assert(sizeof(PrecisionModifier) == sizeof(EShaderPrecisionModifier::Type), "Cast failure.");
1124     Записывает в Name значение DeserializeConstTCHAR(InputFile)
1125     Записывает в ShaderType значение DeserializeConstTCHAR(InputFile)
1126     Операция — InputFile << FileLine
1127     Операция — InputFile << Offset
1128     Операция — InputFile << BaseType
1129     Операция — InputFile << PrecisionModifier
1130     Операция — InputFile << NumRows
1131     Операция — InputFile << NumColumns
1132     Операция — InputFile << NumElements
1133     Операция — InputFile << StructMetadataIndex
1135     Если (ShaderType == nullptr)
1137       Записывает в ShaderType значение TEXT("")
1140     Объявляет — const FShaderParametersMetadata* StructMetadata = nullptr;
1141     Если (StructMetadataIndex != INDEX_NONE)
1143       Записывает в StructMetadata значение ParameterStructures[StructMetadataIndex].Get()
1146     Объявляет — FShaderParametersMetadata::FMember Member( Name, ShaderType, FileLine, Offset, EUniformBufferBaseType(BaseType), EShaderPrecisionModifier::Type(PrecisionModifier), NumRows, NumColumns, NumElements, StructMetadata);
1157     Вызывает Members.Add(Member)
1160   Вызывает ParameterStructures.Add(MakeUnique<FShaderParametersMetadata>( UseCase, EUniformBufferBindingFlags::Shader, /* InLayoutName = */ LayoutName, /* InStructTypeName = */ StructTypeName, /* InShaderVariableName = */ ShaderVariableName, /* InStaticSlotName = */ nullptr, StructFileName, StructFileLine, Size, Members, /* bForceCompleteInitialization = */ true))
1175 Записывает в OutNumProcessedJobs значение 0
1177 Объявляет — auto SetupDebugCompile = [&FormatVersionMap, &ReceivedFormatVersionMap, &DumpDebugInfoPathOverride](FShaderCompileJob& Job, const TCHAR* SourcePath, const TCHAR* SecondarySourcePath = nullptr) { Job.Input.DebugInfoFlags |= EShaderDebugInfoFlags::CompileFromDebugUSF; checkf(FormatVersionMap.FindRef(Job.Input.ShaderFormat, 0) == ReceivedFormatVersionMap.FindRef(Job.Input.ShaderFormat, 0), TEXT("Format mismatch for shader format %s; ensure SDK/tools for this platform match the build where this debug compile input was generated.\n") TEXT("This check is skippable, with the caveat that this debug compilation may fail for unexpected reasons and/or results may be different."), *Job.Input.ShaderFormat.ToString()); if (!DumpDebugInfoPathOverride.IsEmpty()) { Job.Input.DumpDebugInfoPath = DumpDebugInfoPathOverride; } auto LoadDebugSource = [](const TCHAR* Path, FShaderPreprocessOutput& Output) { if (FString DebugSource; FFileHelper::LoadFileToString(DebugSource, Path)) { // Strip comments from source when loading from a debug source file. Some backends don't handle the comments that the debug dump inserts properly.
				FAnsiString Stripped;
				// Since we are directly assigning the stripped result to an FShaderSource object which automatically appends SIMD patting as part of the Set function,
				// we don't need to also add padding during the convert-and-strip operation. ShaderConvertAndStripComments(DebugSource, Stripped.GetCharArray(), EConvertAndStripFlags::NoSimdPadding); Output.EditSource() = MoveTemp(Stripped); } }; LoadDebugSource(SourcePath, Job.PreprocessOutput); if (SecondarySourcePath && Job.SecondaryPreprocessOutput) { LoadDebugSource(SecondarySourcePath, *Job.SecondaryPreprocessOutput); } };
1212 Объявляет — auto TryLoadVirtualSourceFile = [LoadVirtualSourceFile, VirtualSourceIndex = 0](FShaderPreprocessOutput* PreprocessOutput) mutable { if (PreprocessOutput) { // The virtual file mechanism is used by some build controllers to avoid duplicating source data between the // input file and job object. Use of the virtual file mechanism is indicated by the absence of compressed source data. if (FShaderSource& Source = PreprocessOutput->EditSource(); Source.GetCompressed().IsEmpty()) { TArray<uint8> Compressed = LoadVirtualSourceFile(VirtualSourceIndex); if (Compressed.IsEmpty()) { FSCWErrorCode::Report(FSCWErrorCode::MissingVirtualInputFile, FString::Printf(TEXT("Failed to load virtual source file at index %d."), VirtualSourceIndex)); return false; } Source.EditCompressed() = MoveTemp(Compressed); ++VirtualSourceIndex; } } return true; };
1235 Объявляет — int32 SingleJobHeader = ShaderCompileWorkerSingleJobHeader;
1236 Операция — InputFile << SingleJobHeader
1237 Если (ShaderCompileWorkerSingleJobHeader != SingleJobHeader)
1239   Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadSingleJobHeader, FString::Printf(TEXT("Exiting due to ShaderCompilerWorker expecting job header %d, got %d instead! Did you forget to build ShaderCompilerWorker?"), ShaderCompileWorkerSingleJobHeader, SingleJobHeader))
1240   Завершает вызов без значения
1243 Объявляет — int32 NumSingleJobs = 0;
1244 Операция — InputFile << NumSingleJobs
1246 Вызывает FlushShaderFileCache()
1248 Вызывает OutSingleJobs.Reserve(NumSingleJobs)
1250 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumSingleJobs; BatchIndex++)
1252   Объявляет — FShaderCompileJob& Job = OutSingleJobs.AddDefaulted_GetRef();
1254   Вызывает Job.SerializeWorkerInput(InputFile)
1255   Если (bIsDebugCompile)
1257     Объявляет — bool bHasSecondary = Job.SecondaryPreprocessOutput.IsValid();
1259     Если (bHasSecondary)
1262       Вызывает check(DebugSourceFiles.Num() == 2 && NumSingleJobs == 1)
1263       Вызывает SetupDebugCompile(Job, *DebugSourceFiles[0], *DebugSourceFiles[1])
1265     Иначе
1268       Вызывает check(DebugSourceFiles.Num() == 1 && NumSingleJobs == 1)
1269       Вызывает SetupDebugCompile(Job, *DebugSourceFiles[0])
1272   Иначе
1274     Если (!TryLoadVirtualSourceFile(&Job.PreprocessOutput) || !TryLoadVirtualSourceFile(Job.SecondaryPreprocessOutput.Get()))
1277       Завершает вызов без значения
1281   Вызывает Job.Input.DeserializeSharedInputs(InputFile, SharedEnvironments, ParameterStructures)
1284   Вызывает CompileShader(GetShaderFormats(), Job, &OutNumProcessedJobs)
1285   Если (bIsDebugCompile)
1289     Завершает вызов без значения
1296 Объявляет — int32 PipelineJobHeader = ShaderCompileWorkerPipelineJobHeader;
1297 Операция — InputFile << PipelineJobHeader
1298 Если (ShaderCompileWorkerPipelineJobHeader != PipelineJobHeader)
1300   Вызывает FSCWErrorCode::Report(FSCWErrorCode::BadPipelineJobHeader, FString::Printf(TEXT("Exiting due to ShaderCompilerWorker expecting pipeline job header %d, got %d instead! Did you forget to build ShaderCompilerWorker?"), ShaderCompileWorkerSingleJobHeader, PipelineJobHeader))
1301   Завершает вызов без значения
1304 Объявляет — int32 NumPipelines = 0;
1305 Операция — InputFile << NumPipelines
1307 Вызывает OutPipelineNames.Reserve(NumPipelines)
1308 Вызывает OutPipelineJobs.Reserve(NumPipelines)
1311 Вызывает check(!bIsDebugCompile || NumPipelines == 1)
1313 Цикл — for (int32 Index = 0; Index < NumPipelines; ++Index)
1315   Объявляет — FString& PipelineName = OutPipelineNames.AddDefaulted_GetRef();
1316   Операция — InputFile << PipelineName
1318   Объявляет — int32 NumStages = 0;
1319   Операция — InputFile << NumStages
1320   Объявляет — FShaderPipelineCompileJob& PipelineJob = OutPipelineJobs.Emplace_GetRef(NumStages);
1322   Объявляет — int32 DebugSourceFileIndex = 0, DebugSourceFileCount = DebugSourceFiles.Num();
1323   Цикл — for (int32 StageIndex = 0; StageIndex < NumStages; ++StageIndex)
1326     Объявляет — FShaderCompileJob* Job = PipelineJob.StageJobs[StageIndex]->GetSingleShaderJob();
1327     Вызывает Job->SerializeWorkerInput(InputFile)
1328     Если (bIsDebugCompile)
1330       Объявляет — const TCHAR* DebugSourceFile = DebugSourceFileIndex < DebugSourceFileCount ? *DebugSourceFiles[DebugSourceFileIndex++] : nullptr;
1331       Объявляет — const TCHAR* DebugSecondarySourceFile = (Job->SecondaryPreprocessOutput.IsValid() && (DebugSourceFileIndex < DebugSourceFileCount)) ? *DebugSourceFiles[DebugSourceFileIndex++] : nullptr;
1332       Вызывает SetupDebugCompile(*Job, DebugSourceFile, DebugSecondarySourceFile)
1334     Иначе
1336       Если (!TryLoadVirtualSourceFile(&Job->PreprocessOutput) || !TryLoadVirtualSourceFile(Job->SecondaryPreprocessOutput.Get()))
1339         Завершает вызов без значения
1342     Вызывает Job->Input.DeserializeSharedInputs(InputFile, SharedEnvironments, ParameterStructures)
1346     Если (IsCustomPlatform((EShaderPlatform)Job->Input.Target.Platform))
1348       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatNameToShaderPlatform(Job->Input.ShaderFormat);
1349       Вызывает UpdateIncludeDirectoryForPreviewPlatform((EShaderPlatform)Job->Input.Target.Platform, ShaderPlatform)
1353   Вызывает CompileShaderPipeline(GetShaderFormats(), &PipelineJob, &OutNumProcessedJobs)
```

<a id="sym-1521571"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430702

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1028 · function

```
FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430702(FArchive& Archive)
```

Лямбда AST · строки 1028–1042

```
1027 Захват лямбды — [&AllocatedStrings]
1029 Объявляет — FString Name;
1030 Операция — Archive << Name
1032 Объявляет — const TCHAR* CharName = nullptr;
1033 Если (Name.Len() != 0)
1035   Если (AllocatedStrings.GetSlack() == 0)
1037     Вызывает AllocatedStrings.Reserve(AllocatedStrings.Num() + 1024)
1039   Записывает в CharName значение **AllocatedStrings.Add_GetRef(MakeUnique<FString>(MoveTemp(Name)))
1041 Возвращает CharName
```

<a id="sym-1521572"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430802

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1047 · function

```
FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430802(FArchive& Archive)
```

Лямбда AST · строки 1047–1061

```
1046 Захват лямбды — [&AllocatedAnsiStrings]
1048 Объявляет — FString Name;
1049 Операция — Archive << Name
1051 Объявляет — const ANSICHAR* CharName = nullptr;
1052 Если (Name.Len() != 0)
1054   Если (AllocatedAnsiStrings.GetSlack() == 0)
1056     Вызывает AllocatedAnsiStrings.Reserve(AllocatedAnsiStrings.Num() + 1024)
1058   Записывает в CharName значение **AllocatedAnsiStrings.Add_GetRef(MakeUnique<FAnsiString>(MoveTemp(Name)))
1060 Возвращает CharName
```

<a id="sym-1521573"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430902

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1178 · function

```
FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430902(FShaderCompileJob& Job, const TCHAR* SourcePath, const TCHAR* SecondarySourcePath = nullptr)
```

Лямбда AST с фрагментами · строки 1178–1210

```
1177 Захват лямбды — [&FormatVersionMap, &ReceivedFormatVersionMap, &DumpDebugInfoPathOverride]
1179 Обновляет Job.Input.DebugInfoFlags операцией |= с EShaderDebugInfoFlags::CompileFromDebugUSF
1181 Вызывает checkf(FormatVersionMap.FindRef(Job.Input.ShaderFormat, 0) == ReceivedFormatVersionMap.FindRef(Job.Input.ShaderFormat, 0), TEXT("Format mismatch for shader format %s; ensure SDK/tools for this platform match the build where this debug compile input was generated.\n") TEXT("This check is skippable, with the caveat that this debug compilation may fail for unexpected reasons and/or results may be different."), *Job.Input.ShaderFormat.ToString())
1186 Если (!DumpDebugInfoPathOverride.IsEmpty())
1188   Записывает в Job.Input.DumpDebugInfoPath значение DumpDebugInfoPathOverride
1191 Объявляет — auto LoadDebugSource = [](const TCHAR* Path, FShaderPreprocessOutput& Output) { if (FString DebugSource; FFileHelper::LoadFileToString(DebugSource, Path)) { // Strip comments from source when loading from a debug source file. Some backends don't handle the comments that the debug dump inserts properly.
				FAnsiString Stripped;
				// Since we are directly assigning the stripped result to an FShaderSource object which automatically appends SIMD patting as part of the Set function,
				// we don't need to also add padding during the convert-and-strip operation. ShaderConvertAndStripComments(DebugSource, Stripped.GetCharArray(), EConvertAndStripFlags::NoSimdPadding); Output.EditSource() = MoveTemp(Stripped); } };
1204 Вызывает LoadDebugSource(SourcePath, Job.PreprocessOutput)
1206 Если (SecondarySourcePath && Job.SecondaryPreprocessOutput)
1208   Вызывает LoadDebugSource(SecondarySourcePath, *Job.SecondaryPreprocessOutput)
```

<a id="sym-1521574"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430902::__anonf98d96430a02

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1192 · function

```
FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430902::__anonf98d96430a02(const TCHAR* Path, FShaderPreprocessOutput& Output)
```

Лямбда AST · строки 1192–1202

```
1191 Захват лямбды — []
1193 Если (FString DebugSource; FFileHelper::LoadFileToString(DebugSource, Path))
1196   Объявляет — FAnsiString Stripped;
1199   Вызывает ShaderConvertAndStripComments(DebugSource, Stripped.GetCharArray(), EConvertAndStripFlags::NoSimdPadding)
1200   Записывает в Output.EditSource() значение MoveTemp(Stripped)
```

<a id="sym-1521575"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430b02

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1213 · function

```
FShaderCompileWorkerUtil::ProcessInputFromArchive::__anonf98d96430b02(FShaderPreprocessOutput* PreprocessOutput)
```

Лямбда AST · строки 1213–1231

```
1212 Захват лямбды — [LoadVirtualSourceFile, VirtualSourceIndex = 0]
1214 Если (PreprocessOutput)
1218   Если (FShaderSource& Source = PreprocessOutput->EditSource(); Source.GetCompressed().IsEmpty())
1220     Объявляет — TArray<uint8> Compressed = LoadVirtualSourceFile(VirtualSourceIndex);
1221     Если (Compressed.IsEmpty())
1223       Вызывает FSCWErrorCode::Report(FSCWErrorCode::MissingVirtualInputFile, FString::Printf(TEXT("Failed to load virtual source file at index %d."), VirtualSourceIndex))
1224       Возвращает false
1226     Записывает в Source.EditCompressed() значение MoveTemp(Compressed)
1227     Операция — ++VirtualSourceIndex
1230 Возвращает true
```

<a id="sym-1521576"></a>

## FShaderCompileWorkerUtil::UpdateFileSize

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1358 · function

```
void FShaderCompileWorkerUtil::UpdateFileSize(FArchive & OutputFile,int64 FileSizePosition)
```

AST · строки 1358–1364

```
1360 Объявляет — int64 Current = OutputFile.Tell();
1361 Вызывает OutputFile.Seek(FileSizePosition)
1362 Операция — OutputFile << Current
1363 Вызывает OutputFile.Seek(Current)
```

<a id="sym-1521577"></a>

## FShaderCompileWorkerUtil::WriteOutputFileHeader

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1366 · function

```
int64 FShaderCompileWorkerUtil::WriteOutputFileHeader(FArchive & OutputFile,const FString & HostName,FShaderCompileWorkerDiagnostics & WorkerDiagnostics,int32 NumProcessedJobs,int32 CallstackLength,const TCHAR * Callstack,int32 ExceptionInfoLength,const TCHAR * ExceptionInfo)
```

AST · строки 1366–1434

```
1376 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WriteOutputFileHeader)
1378 Объявляет — int64 FileSizePosition = 0;
1379 Объявляет — int32 OutputVersion = ShaderCompileWorkerOutputVersion;
1380 Операция — OutputFile << OutputVersion
1382 Объявляет — int64 FileSize = 0;
1384 Записывает в FileSizePosition значение OutputFile.Tell()
1385 Операция — OutputFile << FileSize
1387 Операция — OutputFile << WorkerDiagnostics
1389 Операция — OutputFile << NumProcessedJobs
1392 Операция — OutputFile << CallstackLength
1394 Операция — OutputFile << ExceptionInfoLength
1396 Объявляет — int32 HostNameLength = HostName.Len();
1397 Операция — OutputFile << HostNameLength
1399 Если (WorkerDiagnostics.ErrorCode != FSCWErrorCode::Success)
1401   Если (CallstackLength > 0)
1403     Вызывает OutputFile.Serialize((void*)Callstack, CallstackLength * sizeof(TCHAR))
1406   Если (ExceptionInfoLength > 0)
1408     Вызывает OutputFile.Serialize((void*)ExceptionInfo, ExceptionInfoLength * sizeof(TCHAR))
1411   Если (HostNameLength > 0)
1413     Вызывает OutputFile.Serialize((void*)*HostName, HostNameLength * sizeof(TCHAR))
1417   Если (WorkerDiagnostics.ErrorCode == FSCWErrorCode::OutOfMemory)
1419     Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
1421     Операция — OutputFile << MemoryStats.AvailablePhysical << MemoryStats.AvailableVirtual << MemoryStats.UsedPhysical << MemoryStats.PeakUsedPhysical << MemoryStats.UsedVirtual << MemoryStats.PeakUsedVirtual
1432 Вызывает FShaderCompileWorkerUtil::UpdateFileSize(OutputFile, FileSizePosition)
1433 Возвращает FileSizePosition
```

<a id="sym-1521578"></a>

## FShaderCompileWorkerUtil::WriteToOutputArchive

Source/Runtime/RenderCore/Private/ShaderCompileWorkerUtil.cpp, строка 1436 · function

```
void FShaderCompileWorkerUtil::WriteToOutputArchive(FArchive & OutputFile,const FString & HostName,FShaderCompileWorkerDiagnostics & WorkerDiagnostics,int32 NumProcessedJobs,TArray<FShaderCompileJob> & SingleJobs,TArray<FShaderPipelineCompileJob> & PipelineJobs,TArray<FString> & PipelineNames)
```

AST · строки 1436–1485

```
1445 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WriteToOutputArchive)
1447 Объявляет — const int64 FileSizePosition = FShaderCompileWorkerUtil::WriteOutputFileHeader(OutputFile, HostName, WorkerDiagnostics, NumProcessedJobs, 0, nullptr, FSCWErrorCode::GetInfo().Len(), *FSCWErrorCode::GetInfo());
1450 Объявляет — int32 SingleJobHeader = ShaderCompileWorkerSingleJobHeader;
1451 Операция — OutputFile << SingleJobHeader
1453 Объявляет — int32 NumBatches = SingleJobs.Num();
1454 Операция — OutputFile << NumBatches
1456 Цикл — for (int32 JobIndex = 0; JobIndex < SingleJobs.Num(); JobIndex++)
1458   Вызывает SingleJobs[JobIndex].SerializeWorkerOutput(OutputFile)
1459   Вызывает FShaderCompileWorkerUtil::UpdateFileSize(OutputFile, FileSizePosition)
1464 Объявляет — int32 PipelineJobHeader = ShaderCompileWorkerPipelineJobHeader;
1465 Операция — OutputFile << PipelineJobHeader
1466 Объявляет — int32 NumBatches = PipelineJobs.Num();
1467 Операция — OutputFile << NumBatches
1469 Цикл — for (int32 JobIndex = 0; JobIndex < PipelineJobs.Num(); JobIndex++)
1471   Объявляет — auto& PipelineJob = PipelineJobs[JobIndex];
1472   Операция — OutputFile << PipelineNames[JobIndex]
1473   Объявляет — bool bSucceeded = (bool)PipelineJob.bSucceeded;
1474   Операция — OutputFile << bSucceeded
1475   Объявляет — int32 NumStageJobs = PipelineJob.StageJobs.Num();
1476   Операция — OutputFile << NumStageJobs
1478   Цикл — for (int32 Index = 0; Index < NumStageJobs; ++Index)
1480     Вызывает PipelineJob.StageJobs[Index]->SerializeWorkerOutput(OutputFile)
1481     Вызывает FShaderCompileWorkerUtil::UpdateFileSize(OutputFile, FileSizePosition)
```

<a id="sym-1521579"></a>

## operator ==

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 64 · function

```
bool operator ==(const FShaderStatVariant & LHS,const FShaderStatVariant & RHS)
```

AST · строки 64–88

```
66 Если (LHS.IsType<bool>() && RHS.IsType<bool>())
68   Возвращает LHS.Get<bool>() == RHS.Get<bool>()
70 Иначе
70   Если (LHS.IsType<float>() && RHS.IsType<float>())
72     Возвращает LHS.Get<float>() == RHS.Get<float>()
74   Иначе
74     Если (LHS.IsType<int32>() && RHS.IsType<int32>())
76       Возвращает LHS.Get<int32>() == RHS.Get<int32>()
78     Иначе
78       Если (LHS.IsType<uint32>() && RHS.IsType<uint32>())
80         Возвращает LHS.Get<uint32>() == RHS.Get<uint32>()
82       Иначе
82         Если (LHS.IsType<FString>() && RHS.IsType<FString>())
84           Возвращает LHS.Get<FString>() == RHS.Get<FString>()
87 Возвращает false
```

<a id="sym-1521580"></a>

## operator <

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 90 · function

```
bool operator <(const FShaderStatVariant & LHS,const FShaderStatVariant & RHS)
```

AST · строки 90–114

```
92 Если (LHS.IsType<bool>() && RHS.IsType<bool>())
94   Возвращает LHS.Get<bool>() < RHS.Get<bool>()
96 Иначе
96   Если (LHS.IsType<float>() && RHS.IsType<float>())
98     Возвращает LHS.Get<float>() < RHS.Get<float>()
100   Иначе
100     Если (LHS.IsType<int32>() && RHS.IsType<int32>())
102       Возвращает LHS.Get<int32>() < RHS.Get<int32>()
104     Иначе
104       Если (LHS.IsType<uint32>() && RHS.IsType<uint32>())
106         Возвращает LHS.Get<uint32>() < RHS.Get<uint32>()
108       Иначе
108         Если (LHS.IsType<FString>() && RHS.IsType<FString>())
110           Возвращает LHS.Get<FString>() < RHS.Get<FString>()
113 Возвращает false
```

<a id="sym-1521581"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 116 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FShaderStatVariant & Variant)
```

Границы Ctags · строки 116–139

```
118 Если (Variant.IsType<bool>())
120   Операция — Builder << Variant.Get<bool>()
122 Иначе
122   Если (Variant.IsType<float>())
124     Операция — Builder << Variant.Get<float>()
126   Иначе
126     Если (Variant.IsType<int32>())
128       Операция — Builder << Variant.Get<int32>()
130     Иначе
130       Если (Variant.IsType<uint32>())
132         Операция — Builder << Variant.Get<uint32>()
134       Иначе
134         Если (Variant.IsType<FString>())
136           Операция — Builder << Variant.Get<FString>()
138 Возвращает Builder
```

<a id="sym-1521582"></a>

## FGenericShaderStat::StreamArchive

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 141 · function

```
void FGenericShaderStat::StreamArchive(FArchive & Ar)
```

AST · строки 141–170

```
143 Объявляет — FGenericShaderStat& Stat = *this;
144 Если (Ar.IsSaving())
146   Объявляет — FString StatNameString = Stat.StatName.ToString();
147   Операция — Ar << StatNameString
149   Объявляет — FString TagNameString = Stat.TagName.ToString();
150   Операция — Ar << TagNameString
152 Иначе
152   Если (Ar.IsLoading())
154     Объявляет — FString StatNameString;
155     Операция — Ar << StatNameString
156     Записывает в Stat.StatName значение FName(*StatNameString)
158     Объявляет — FString TagNameString;
159     Операция — Ar << TagNameString
160     Записывает в Stat.TagName значение FName(*TagNameString)
162   Иначе
164     Операция — Ar << Stat.StatName
165     Операция — Ar << Stat.TagName
168 Операция — Ar << Stat.Value
169 Операция — Ar << Stat.Flags
```

<a id="sym-1521583"></a>

## FGenericShaderStat::operator ==

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 172 · function

```
bool FGenericShaderStat::operator ==(const FGenericShaderStat & RHS) const
```

AST · строки 172–175

```
174 Возвращает (StatName == RHS.StatName) && (Value == RHS.Value) && (Flags == RHS.Flags) && (TagName == RHS.TagName)
```

<a id="sym-1521584"></a>

## FGenericShaderStat::operator <

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 177 · function

```
bool FGenericShaderStat::operator <(const FGenericShaderStat & RHS) const
```

AST · строки 177–196

```
179 Объявляет — int32 NameComp = StatName.Compare(RHS.StatName);
180 Если (NameComp != 0)
182   Возвращает NameComp < 0
185 Если (!(Value == RHS.Value))
187   Возвращает Value < RHS.Value
190 Если (Flags != RHS.Flags)
192   Возвращает Flags < RHS.Flags
195 Возвращает TagName.Compare(RHS.TagName) < 0
```

<a id="sym-1521585"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 198 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FGenericShaderStat & Stat)
```

Границы Ctags · строки 198–210

```
200 Операция — Builder << Stat.StatName << TEXT("=") << Stat.Value
201 Если (!Stat.TagName.IsNone())
203   Вызывает Builder.Appendf(TEXT(" (Tag=%s)"), *Stat.TagName.ToString())
205 Если (Stat.Flags == FGenericShaderStat::EFlags::Hidden)
207   Операция — Builder << TEXT(" (hidden)")
209 Возвращает Builder
```

<a id="sym-1521586"></a>

## UpdateShaderDevelopmentMode

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 238 · function

```
void UpdateShaderDevelopmentMode()
```

AST · строки 238–253

```
243 Объявляет — bool bLogShadersUnsuppressed = UE_LOG_ACTIVE(LogShaders, Log);
244 Объявляет — bool bDesiredLogShadersUnsuppressed = IsShaderDevelopmentModeEnabled();
246 Если (bLogShadersUnsuppressed != bDesiredLogShadersUnsuppressed)
248   Если (bDesiredLogShadersUnsuppressed)
250     Вызывает UE_SET_LOG_VERBOSITY(LogShaders, Log)
```

<a id="sym-1521587"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 259 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NiagaraShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521588"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 260 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumTotalNiagaraShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521589"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 262 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_OpenColorIOShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521590"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 263 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumTotalOpenColorIOShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521591"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 265 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_MaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521592"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 266 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_GlobalShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521593"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 267 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_RHI)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521594"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 268 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_HashingShaderFiles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521595"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 269 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_LoadingShaderFiles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521596"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 270 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_HLSLTranslation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521597"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 271 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_DDCLoading)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521598"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 272 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_MaterialLoading)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521599"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 273 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_MaterialCompiling)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521600"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 275 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumTotalMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521601"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 276 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumSpecialMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521602"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 277 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumParticleMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521603"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 278 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumSkinnedMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521604"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 279 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumLitMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521605"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 280 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumUnlitMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521606"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 281 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumTransparentMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521607"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 282 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumOpaqueMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521608"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 283 · prototype

```
DEFINE_STAT(STAT_ShaderCompiling_NumMaskedMaterialShaders)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521609"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 286 · prototype

```
DEFINE_STAT(STAT_Shaders_NumShadersLoaded)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521610"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 287 · prototype

```
DEFINE_STAT(STAT_Shaders_NumShadersCreated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521611"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 288 · prototype

```
DEFINE_STAT(STAT_Shaders_NumShaderMaps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521612"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 289 · prototype

```
DEFINE_STAT(STAT_Shaders_NumShaderMapsUsedForRendering)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521613"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 290 · prototype

```
DEFINE_STAT(STAT_Shaders_RTShaderLoadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521614"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 291 · prototype

```
DEFINE_STAT(STAT_Shaders_ShaderMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521615"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 292 · prototype

```
DEFINE_STAT(STAT_Shaders_ShaderResourceMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521616"></a>

## DEFINE_STAT

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 293 · prototype

```
DEFINE_STAT(STAT_Shaders_ShaderPreloadMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1521617"></a>

## FShaderCompilerDefinitions::FShaderCompilerDefinitions

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 305 · function

```
FShaderCompilerDefinitions::FShaderCompilerDefinitions(bool bIncludeInitialDefines)
```

AST · строки 305–317

```
306 Инициализирует — : InitialDefineCount(0), ValueCount(0)
308 Если (bIncludeInitialDefines && GInitialDefines)
310   Записывает в *this значение *GInitialDefines
312 Иначе
314   Вызывает Pairs.Reserve(16)
315   Вызывает ValueTypes.Reserve(16)
```

<a id="sym-1521618"></a>

## FShaderCompilerDefinitions::FShaderCompilerDefinitions

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 319 · prototype

```
FShaderCompilerDefinitions::FShaderCompilerDefinitions(const FShaderCompilerDefinitions &)
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1521619"></a>

## FShaderCompilerDefinitions::InitializeInitialDefines

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 321 · function

```
void FShaderCompilerDefinitions::InitializeInitialDefines(const FShaderCompilerDefinitions & InDefines)
```

AST · строки 321–327

```
323 Вызывает check(GInitialDefines == nullptr)
324 Записывает в GInitialDefines значение new FShaderCompilerDefinitions
325 Записывает в *GInitialDefines значение InDefines
326 Записывает в GInitialDefines->InitialDefineCount значение InDefines.Pairs.Num()
```

<a id="sym-1521620"></a>

## FShaderFileCacheEntry::IsEmpty

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 335 · function

```
bool FShaderFileCacheEntry::IsEmpty() const
```

AST · строки 335–338

```
337 Возвращает !Source.IsValid() && !StrippedSource.IsValid() && !Dependencies.IsValid()
```

<a id="sym-1521621"></a>

## FMissingShaderFileCacheGuard::FMissingShaderFileCacheGuard

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 349 · function

```
FMissingShaderFileCacheGuard::FMissingShaderFileCacheGuard()
```

AST · строки 349–352

```
351 Операция — ++EnabledCount
```

<a id="sym-1521622"></a>

## FMissingShaderFileCacheGuard::~FMissingShaderFileCacheGuard

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 354 · function

```
FMissingShaderFileCacheGuard::~FMissingShaderFileCacheGuard()
```

AST · строки 354–365

```
356 Если (--EnabledCount == 0)
360   Вызывает GShaderFileCache.RemoveIf([](const TPair<FString, FShaderFileCacheEntry>& Entry) { return Entry.Value.IsEmpty(); })
```

<a id="sym-1521623"></a>

## FMissingShaderFileCacheGuard::~FMissingShaderFileCacheGuard::__anoncb1cba4b0102

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 361 · function

```
FMissingShaderFileCacheGuard::~FMissingShaderFileCacheGuard::__anoncb1cba4b0102(const TPair<FString, FShaderFileCacheEntry>& Entry)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — []
362 Возвращает Entry.Value.IsEmpty()
```

<a id="sym-1521624"></a>

## FMissingShaderFileCacheGuard::IsEnabled

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 367 · function

```
bool FMissingShaderFileCacheGuard::IsEnabled()
```

Результат определяет оператор > для левого операнда EnabledCount и правого операнда 0.

AST · строки 367–370

```
369 Возвращает EnabledCount > 0
```

<a id="sym-1521625"></a>

## FShaderHashCache::FShaderHashCache

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 381 · function

```
FShaderHashCache::FShaderHashCache()
```

AST · строки 381–384

```
382 Инициализирует — : bInitialized(false)
383 Пустое тело функции.
```

<a id="sym-1521626"></a>

## FShaderHashCache::Initialize

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 386 · function

```
void FShaderHashCache::Initialize()
```

AST · строки 386–447

```
388 Объявляет — const FString EmptyDirectory;
389 Перебор — for (auto& Platform : Platforms)
391   Записывает в Platform.IncludeDirectory значение EmptyDirectory
392   Вызывает Platform.ShaderHashCache.Reset()
396 Объявляет — TArray<FName> Modules;
397 Вызывает FModuleManager::Get().FindModules(SHADERFORMAT_MODULE_WILDCARD, Modules)
399 Если (!Modules.Num())
401   Вызывает UE_LOGF(LogShaders, Error, "No target shader formats found!")
404 Объявляет — TArray<FName> SupportedFormats;
406 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
408   Объявляет — IShaderFormat* ShaderFormat = FModuleManager::LoadModuleChecked<IShaderFormatModule>(Modules[ModuleIndex]).GetShaderFormat();
409   Если (ShaderFormat)
411     Объявляет — FString IncludeDirectory = ShaderFormat->GetPlatformIncludeDirectory();
412     Если (!IncludeDirectory.IsEmpty())
414       Записывает в IncludeDirectory значение "/" + IncludeDirectory + "/"
417     Вызывает SupportedFormats.Reset()
418     Вызывает ShaderFormat->GetSupportedFormats(SupportedFormats)
420     Цикл — for (int32 FormatIndex = 0; FormatIndex < SupportedFormats.Num(); ++FormatIndex)
422       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatNameToShaderPlatform(SupportedFormats[FormatIndex]);
423       Если (ShaderPlatform != SP_NumPlatforms)
425         Записывает в Platforms[ShaderPlatform].IncludeDirectory значение IncludeDirectory
431 Ветка препроцессора — #if WITH_EDITOR
432   Цикл — for (int i = 0; i < EShaderPlatform::SP_NumPlatforms; ++i)
434     Объявляет — EShaderPlatform ShaderPlatform = EShaderPlatform(i);
435     Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) && FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ShaderPlatform))
437       Объявляет — const EShaderPlatform CompilingPlatform = ShaderFormatNameToShaderPlatform(FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderPlatform));
438       Если (CompilingPlatform != SP_NumPlatforms)
440         Вызывает UpdateIncludeDirectoryForPreviewPlatform(ShaderPlatform, CompilingPlatform)
446 Записывает в bInitialized значение true
```

<a id="sym-1521627"></a>

## FShaderHashCache::UpdateIncludeDirectoryForPreviewPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 449 · function

```
void FShaderHashCache::UpdateIncludeDirectoryForPreviewPlatform(EShaderPlatform PreviewShaderPlatform,EShaderPlatform ParentShaderPlatform)
```

AST · строки 449–452

```
451 Записывает в Platforms[PreviewShaderPlatform].IncludeDirectory значение Platforms[ParentShaderPlatform].IncludeDirectory
```

<a id="sym-1521628"></a>

## FShaderHashCache::FindHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 454 · function

```
const FSHAHash * FShaderHashCache::FindHash(EShaderPlatform ShaderPlatform,const FString & VirtualFilePath) const
```

AST · строки 454–460

```
456 Вызывает check(ShaderPlatform < UE_ARRAY_COUNT(Platforms))
457 Вызывает checkf(bInitialized, TEXT("GShaderHashCache::Initialize needs to be called before GShaderHashCache::FindHash."))
459 Возвращает Platforms[ShaderPlatform].ShaderHashCache.Find(VirtualFilePath)
```

<a id="sym-1521629"></a>

## FShaderHashCache::AddHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 462 · function

```
FSHAHash & FShaderHashCache::AddHash(EShaderPlatform ShaderPlatform,const FString & VirtualFilePath)
```

Границы Ctags · строки 462–468

```
464 Вызывает check(ShaderPlatform < UE_ARRAY_COUNT(Platforms))
465 Вызывает checkf(bInitialized, TEXT("GShaderHashCache::Initialize needs to be called before GShaderHashCache::AddHash."))
467 Возвращает Platforms[ShaderPlatform].ShaderHashCache.Add(VirtualFilePath, FSHAHash())
```

<a id="sym-1521630"></a>

## FShaderHashCache::RemoveHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 470 · function

```
void FShaderHashCache::RemoveHash(EShaderPlatform ShaderPlatform,const FString & VirtualFilePath)
```

AST · строки 470–473

```
472 Вызывает Platforms[ShaderPlatform].ShaderHashCache.Remove(VirtualFilePath)
```

<a id="sym-1521631"></a>

## FShaderHashCache::IsPlatformInclude

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 475 · function

```
bool FShaderHashCache::IsPlatformInclude(const FString & VirtualFilePath)
```

AST · строки 475–480

```
477 Возвращает (VirtualFilePath.StartsWith(TEXT("/Engine/Private/Platform/")) || VirtualFilePath.StartsWith(TEXT("/Engine/Public/Platform/")) || VirtualFilePath.StartsWith(TEXT("/Platform/")))
```

<a id="sym-1521632"></a>

## FShaderHashCache::ShouldIgnoreInclude

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 482 · function

```
bool FShaderHashCache::ShouldIgnoreInclude(const FString & VirtualFilePath,EShaderPlatform ShaderPlatform) const
```

AST · строки 482–495

```
485 Если (IsPlatformInclude(VirtualFilePath))
487   Объявляет — const FString& PlatformIncludeDirectory = GetPlatformIncludeDirectory(ShaderPlatform);
488   Если (PlatformIncludeDirectory.IsEmpty() || !(VirtualFilePath.Contains(PlatformIncludeDirectory)))
490     Возвращает true
494 Возвращает false
```

<a id="sym-1521633"></a>

## FShaderHashCache::Empty

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 497 · function

```
void FShaderHashCache::Empty()
```

AST · строки 497–503

```
499 Перебор — for (auto& Platform : Platforms)
501   Вызывает Platform.ShaderHashCache.Reset()
```

<a id="sym-1521634"></a>

## FShaderHashCache::GetPlatformIncludeDirectory

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 505 · function

```
const FString & FShaderHashCache::GetPlatformIncludeDirectory(EShaderPlatform ShaderPlatform) const
```

Границы Ctags · строки 505–511

```
507 Вызывает check(ShaderPlatform < EShaderPlatform::SP_NumPlatforms)
508 Вызывает checkf(bInitialized, TEXT("GShaderHashCache::Initialize needs to be called before GShaderHashCache::GetPlatformIncludeDirectory."))
510 Возвращает Platforms[ShaderPlatform].IncludeDirectory
```

<a id="sym-1521635"></a>

## FSCWErrorCode::Report

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 534 · function

```
void FSCWErrorCode::Report(ECode Code,const FStringView & Info)
```

AST · строки 534–538

```
536 Записывает в GSCWErrorCode значение Code
537 Записывает в GSCWErrorCodeInfo значение Info
```

<a id="sym-1521636"></a>

## FSCWErrorCode::Reset

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 540 · function

```
void FSCWErrorCode::Reset()
```

AST · строки 540–544

```
542 Записывает в GSCWErrorCode значение FSCWErrorCode::NotSet
543 Вызывает GSCWErrorCodeInfo.Empty()
```

<a id="sym-1521637"></a>

## FSCWErrorCode::Get

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 546 · function

```
FSCWErrorCode::ECode FSCWErrorCode::Get()
```

AST · строки 546–549

```
548 Возвращает GSCWErrorCode
```

<a id="sym-1521638"></a>

## FSCWErrorCode::GetInfo

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 551 · function

```
const FString & FSCWErrorCode::GetInfo()
```

Границы Ctags · строки 551–554

```
553 Возвращает GSCWErrorCodeInfo
```

<a id="sym-1521639"></a>

## FSCWErrorCode::IsSet

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 556 · function

```
bool FSCWErrorCode::IsSet()
```

Результат определяет оператор != для левого операнда GSCWErrorCode и правого операнда FSCWErrorCode::NotSet.

AST · строки 556–559

```
558 Возвращает GSCWErrorCode != FSCWErrorCode::NotSet
```

<a id="sym-1521640"></a>

## AllowDebugViewmodes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 579 · function

```
bool AllowDebugViewmodes()
```

AST · строки 579–613

```
581 Объявляет — int32 ForceDebugViewValue = CVarForceDebugViewModes.GetValueOnAnyThread();
587 Объявляет — const bool bForceEnable = ForceDebugViewValue == 1;
588 Если (bForceEnable)
590   Возвращает true
594 Объявляет — const bool bForceDisable = ForceDebugViewValue == 2;
595 Если (bForceDisable)
597   Возвращает false
601 Если (IsRunningCommandlet() && !IsAllowCommandletRendering())
603   Возвращает false
607 Если (FPlatformProperties::RequiresCookedData())
609   Возвращает false
612 Возвращает true
```

<a id="sym-1521641"></a>

## AllowDebugViewmodes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 616 · function

```
bool AllowDebugViewmodes(EShaderPlatform Platform)
```

AST · строки 616–638

```
618 Ветка препроцессора — #if WITH_EDITOR
619   Объявляет — const int32 ForceDebugViewValue = CVarForceDebugViewModes.GetValueOnAnyThread();
620   Объявляет — bool bForceEnable = ForceDebugViewValue == 1;
621   Объявляет — bool bForceDisable = ForceDebugViewValue == 2;
623   Ветка препроцессора — #if 0
626     Объявляет — TStringBuilder<64> PlatformName;
627     Вызывает ShaderPlatformToPlatformName(Platform).ToString(PlatformName)
628     Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName);
629     Возвращает (!bForceDisable) && (bForceEnable || !TargetPlatform || !TargetPlatform->RequiresCookedData())
630     Ветка препроцессора — #else
632       Возвращает (!bForceDisable) && (bForceEnable || IsPCPlatform(Platform))
635   Ветка препроцессора — #else
636     Возвращает AllowDebugViewmodes()
```

<a id="sym-1521642"></a>

## FShaderSettingHelper::FShaderSettingHelper

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 649 · prototype

```
FShaderSettingHelper::FShaderSettingHelper()
```

Явное объявление · строки 649–649

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1521643"></a>

## FShaderSettingHelper::FShaderSettingHelper

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 650 · function

```
FShaderSettingHelper::FShaderSettingHelper(const TCHAR * InSettingSection,const TCHAR * InSettingSectionBuildMachine,const TCHAR * InSettingName,const IConsoleVariable * InSettingCVar)
```

AST · строки 650–662

```
655 Инициализирует — : SettingCVar(InSettingCVar) #if WITH_EDITOR , SettingSection(InSettingSection) , SettingSectionBuildMachine(InSettingSectionBuildMachine) , SettingName(InSettingName)
661 Пустое тело функции.
```

<a id="sym-1521644"></a>

## FShaderSettingHelper::GetPlatformConfigForFormat

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 665 · function

```
FConfigCacheIni * FShaderSettingHelper::GetPlatformConfigForFormat(const FName ShaderFormat)
```

AST · строки 665–669

```
667 Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatformWithSupport(TEXT("ShaderFormat"), ShaderFormat);
668 Возвращает TargetPlatform ? TargetPlatform->GetConfigSystem() : nullptr
```

<a id="sym-1521645"></a>

## FShaderSettingHelper::GetBoolForPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 672 · function

```
bool FShaderSettingHelper::GetBoolForPlatform(FName ShaderFormat) const
```

AST · строки 672–705

```
674 Объявляет — bool bEnabled = false;
677 Если (SettingCVar && SettingCVar->GetInt())
679   Записывает в bEnabled значение true
681 Ветка препроцессора — #if WITH_EDITOR
683   Вложенное определение — else if (FConfigCacheIni* PlatformConfig = GetPlatformConfigForFormat(ShaderFormat))
704 Возвращает bEnabled
```

<a id="sym-1521646"></a>

## FShaderSettingHelper::GetIntForPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 707 · function

```
int32 FShaderSettingHelper::GetIntForPlatform(FName ShaderFormat) const
```

AST · строки 707–734

```
709 Объявляет — int32 Value = false;
712 Если (SettingCVar && SettingCVar->GetInt())
714   Записывает в Value значение SettingCVar->GetInt()
716 Ветка препроцессора — #if WITH_EDITOR
718   Вложенное определение — else if (FConfigCacheIni* PlatformConfig = GetPlatformConfigForFormat(ShaderFormat))
733 Возвращает Value
```

<a id="sym-1521647"></a>

## FShaderSettingHelper::GetStringForPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 736 · function

```
bool FShaderSettingHelper::GetStringForPlatform(FString & OutputString,FName ShaderFormat) const
```

AST · строки 736–763

```
739 Если (SettingCVar)
741   Записывает в OutputString значение SettingCVar->GetString()
744 Ветка препроцессора — #if WITH_EDITOR
745   Если (OutputString.IsEmpty())
747     Если (FConfigCacheIni* PlatformConfig = GetPlatformConfigForFormat(ShaderFormat))
750       Если (GIsBuildMachine && SettingSectionBuildMachine)
752         Записывает в OutputString значение PlatformConfig->GetStr(SettingSectionBuildMachine, SettingName, GEngineIni)
754       Если (OutputString.IsEmpty())
756         Записывает в OutputString значение PlatformConfig->GetStr(SettingSection, SettingName, GEngineIni)
762 Возвращает !OutputString.IsEmpty()
```

<a id="sym-1521648"></a>

## FShaderSymbolSettingHelper::FShaderSymbolSettingHelper

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 769 · function

```
FShaderSymbolSettingHelper::FShaderSymbolSettingHelper(const TCHAR * InSettingName,bool bPlatformOnly=false)
```

AST · строки 769–773

```
770 Инициализирует — : FShaderSettingHelper(TEXT("ShaderCompiler"), TEXT("ShaderCompiler_BuildMachine"), InSettingName, !bPlatformOnly ? IConsoleManager::Get().FindConsoleVariable(InSettingName) : nullptr)
772 Вызывает check(SettingCVar || bPlatformOnly)
```

<a id="sym-1521649"></a>

## FShaderSymbolSettingHelper::IsEnabled

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 775 · function

```
bool FShaderSymbolSettingHelper::IsEnabled(FName ShaderFormat) const
```

Возвращает результат GetBoolForPlatform с аргументами ShaderFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает GetBoolForPlatform(ShaderFormat)
```

<a id="sym-1521650"></a>

## FShaderSymbolSettingHelper::GetString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 780 · function

```
bool FShaderSymbolSettingHelper::GetString(FString & OutString,FName ShaderFormat) const
```

Возвращает результат GetStringForPlatform с аргументами OutString, ShaderFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает GetStringForPlatform(OutString, ShaderFormat)
```

<a id="sym-1521651"></a>

## UE::ShaderCompiler::GetBindlessConfiguration

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 786 · function

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessConfiguration(EShaderPlatform ShaderPlatform)
```

Возвращает результат FShaderPlatformConfig::GetBindlessConfiguration с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 786–789

```
788 Возвращает FShaderPlatformConfig::GetBindlessConfiguration(ShaderPlatform)
```

<a id="sym-1521652"></a>

## UE::ShaderCompiler::GetBindlessResourcesConfiguration

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 792 · function

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessResourcesConfiguration(FName ShaderFormat)
```

Границы Ctags · строки 792–795

```
794 Возвращает FShaderPlatformConfig::GetBindlessConfiguration(ShaderFormatToLegacyShaderPlatform(ShaderFormat))
```

<a id="sym-1521653"></a>

## UE::ShaderCompiler::GetBindlessSamplersConfiguration

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 798 · function

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessSamplersConfiguration(FName ShaderFormat)
```

Границы Ctags · строки 798–801

```
800 Возвращает FShaderPlatformConfig::GetBindlessConfiguration(ShaderFormatToLegacyShaderPlatform(ShaderFormat))
```

<a id="sym-1521654"></a>

## CheckCombinedCompilerFlags

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 803 · function

```
bool CheckCombinedCompilerFlags(const FShaderCompilerInput & Input,ECompilerFlags InFlags)
```

AST · строки 803–806

```
805 Возвращает Input.Environment.CompilerFlags.Contains(InFlags) || (Input.SharedEnvironment.IsValid() && Input.SharedEnvironment->CompilerFlags.Contains(InFlags))
```

<a id="sym-1521655"></a>

## UE::ShaderCompiler::ShouldCompileWithBindlessEnabled

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 808 · function

```
bool UE::ShaderCompiler::ShouldCompileWithBindlessEnabled(EShaderPlatform ShaderPlatform,const FShaderCompilerInput & Input)
```

Границы Ctags · строки 808–847

```
810 Если (!FDataDrivenShaderPlatformInfo::GetSupportsBindless(Input.Target.GetPlatform()) || Input.Environment.CompilerFlags.Contains(CFLAG_ForceBindful))
812   Возвращает false
816 Если (Input.Environment.CompilerFlags.Contains(CFLAG_InlineRayTracing) && FDataDrivenShaderPlatformInfo::GetRequiresBindlessForInlineRayTracing(Input.Target.GetPlatform()))
818   Вызывает check(FShaderPlatformConfig::GetBindlessConfiguration(ShaderPlatform) != ERHIBindlessConfiguration::Disabled)
819   Возвращает true
822 Объявляет — const ERHIBindlessConfiguration BindlessConfig = FShaderPlatformConfig::GetBindlessConfiguration(ShaderPlatform);
824 Выбор ветви — switch (BindlessConfig)
826   Ветка ERHIBindlessConfiguration::All
827     Возвращает true
829   Ветка ERHIBindlessConfiguration::Minimal
830     Если (CheckCombinedCompilerFlags(Input, CFLAG_SupportsMinimalBindless))
832       Возвращает true
834     Операция — [[fallthrough]];
836   Ветка ERHIBindlessConfiguration::RayTracing
837     Если (IsRayTracingShaderFrequency(Input.Target.GetFrequency()))
839       Возвращает true
841     Операция — [[fallthrough]];
843   Ветка default
844   Ветка ERHIBindlessConfiguration::Disabled
845     Возвращает false
```

<a id="sym-1521656"></a>

## ShouldGenerateShaderSymbols

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 850 · function

```
bool ShouldGenerateShaderSymbols(FName ShaderFormat)
```

AST · строки 850–855

```
852 Объявляет — static const FShaderSymbolSettingHelper Symbols(TEXT("r.Shaders.Symbols"));
853 Объявляет — static const FShaderSymbolSettingHelper GenerateSymbols(TEXT("r.Shaders.GenerateSymbols"), true);
854 Возвращает Symbols.IsEnabled(ShaderFormat) || GenerateSymbols.IsEnabled(ShaderFormat)
```

<a id="sym-1521657"></a>

## ShouldGenerateShaderSymbolsInfo

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 857 · function

```
bool ShouldGenerateShaderSymbolsInfo(FName ShaderFormat)
```

AST · строки 857–861

```
859 Объявляет — static const FShaderSymbolSettingHelper SymbolsInfo(TEXT("r.Shaders.SymbolsInfo"));
860 Возвращает SymbolsInfo.IsEnabled(ShaderFormat)
```

<a id="sym-1521658"></a>

## ShouldWriteShaderSymbols

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 863 · function

```
bool ShouldWriteShaderSymbols(FName ShaderFormat)
```

AST · строки 863–868

```
865 Объявляет — static const FShaderSymbolSettingHelper Symbols(TEXT("r.Shaders.Symbols"));
866 Объявляет — static const FShaderSymbolSettingHelper WriteSymbols(TEXT("r.Shaders.WriteSymbols"), true);
867 Возвращает Symbols.IsEnabled(ShaderFormat) || WriteSymbols.IsEnabled(ShaderFormat)
```

<a id="sym-1521659"></a>

## ShouldAllowUniqueShaderSymbols

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 870 · function

```
bool ShouldAllowUniqueShaderSymbols(FName ShaderFormat)
```

AST · строки 870–874

```
872 Объявляет — static const FShaderSymbolSettingHelper AllowUniqueSymbols(TEXT("r.Shaders.AllowUniqueSymbols"));
873 Возвращает AllowUniqueSymbols.IsEnabled(ShaderFormat)
```

<a id="sym-1521660"></a>

## GetBuildMachineArtifactBasePath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 876 · function

```
const FString & GetBuildMachineArtifactBasePath()
```

Границы Ctags · строки 876–885

```
879 Объявляет — static FString ArtifactBasePath;
880 Если (ArtifactBasePath.IsEmpty())
882   Записывает в ArtifactBasePath значение FPaths::Combine(*FPaths::EngineDir(), TEXT("Programs"), TEXT("AutomationTool"), TEXT("Saved"), TEXT("Logs"))
884 Возвращает ArtifactBasePath
```

<a id="sym-1521661"></a>

## GetShaderDebugInfoPath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 888 · function

```
const FString & GetShaderDebugInfoPath()
```

Границы Ctags · строки 888–917

```
890 Объявляет — static FString DebugInfoPath;
892 Если (DebugInfoPath.IsEmpty())
895   Объявляет — const FString BaseDebugInfoPath = GIsBuildMachine ? GetBuildMachineArtifactBasePath() : FPaths::ProjectSavedDir();
897   Объявляет — FString AbsoluteDebugInfoDirectory = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(BaseDebugInfoPath / TEXT("ShaderDebugInfo")));
898   Объявляет — const FString OverrideShaderDebugDir = CVarShaderOverrideDebugDir.GetValueOnAnyThread();
899   Если (!OverrideShaderDebugDir.IsEmpty())
901     Записывает в AbsoluteDebugInfoDirectory значение OverrideShaderDebugDir
904   Если (CVarDisambiguateShaderDebugDir.GetValueOnAnyThread())
906     Объявляет — FString AppendFolder = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
907     Вызывает FPaths::NormalizeDirectoryName(AppendFolder)
908     Вызывает AppendFolder.ReplaceInline(TEXT(":/"), TEXT("_"))
909     Вызывает AppendFolder.ReplaceCharInline('/', '_')
910     Обновляет AbsoluteDebugInfoDirectory операцией /= с AppendFolder
913   Вызывает FPaths::NormalizeDirectoryName(AbsoluteDebugInfoDirectory)
914   Записывает в DebugInfoPath значение AbsoluteDebugInfoDirectory
916 Возвращает DebugInfoPath
```

<a id="sym-1521662"></a>

## GetShaderSymbolPathOverride

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 919 · function

```
bool GetShaderSymbolPathOverride(FString & OutPathOverride,FName ShaderFormat)
```

AST · строки 919–938

```
921 Объявляет — static const FShaderSymbolSettingHelper SymbolPathOverride(TEXT("r.Shaders.SymbolPathOverride"));
922 Если (SymbolPathOverride.GetString(OutPathOverride, ShaderFormat))
924   Если (!OutPathOverride.IsEmpty())
927     Записывает в OutPathOverride значение OutPathOverride.Replace(TEXT("{Platform}"), *ShaderFormat.ToString(), ESearchCase::IgnoreCase)
929     Записывает в OutPathOverride значение OutPathOverride.Replace(TEXT("{ProjectDir}"), *FPaths::ProjectDir(), ESearchCase::IgnoreCase)
931     Записывает в OutPathOverride значение OutPathOverride.Replace(TEXT("{ProjectSavedDir}"), *FPaths::ProjectSavedDir(), ESearchCase::IgnoreCase)
933     Записывает в OutPathOverride значение OutPathOverride.Replace(TEXT("{ShaderDebugInfoDir}"), *GetShaderDebugInfoPath(), ESearchCase::IgnoreCase)
935   Возвращает !OutPathOverride.IsEmpty()
937 Возвращает false
```

<a id="sym-1521663"></a>

## GetShaderFileNameOverride

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 940 · function

```
bool GetShaderFileNameOverride(FString & OutFileNameOverride,const TCHAR * Cvar,FName ShaderFormat,FName PlatformName)
```

AST · строки 940–970

```
942 Объявляет — FString OutFileName;
943 Объявляет — const FShaderSymbolSettingHelper SymbolFileNameOverride(Cvar);
944 Если (SymbolFileNameOverride.GetString(OutFileName, ShaderFormat))
946   Если (!OutFileName.IsEmpty())
949     Записывает в OutFileName значение OutFileName.Replace(TEXT("{Platform}"), *PlatformName.ToString(), ESearchCase::IgnoreCase)
952     Объявляет — FString DLCName;
953     Вызывает FParse::Value(FCommandLine::Get(), TEXT("-dlcname="), DLCName)
954     Записывает в OutFileName значение OutFileName.Replace(TEXT("{?DLC-}"), DLCName.IsEmpty() ? TEXT("") : TEXT("-"), ESearchCase::IgnoreCase)
955     Записывает в OutFileName значение OutFileName.Replace(TEXT("{DLC}"), *DLCName, ESearchCase::IgnoreCase)
958     Вызывает OutFileName.TrimStartAndEndInline()
959     Записывает в OutFileName значение FPaths::MakeValidFileName(OutFileName, TEXT('_'))
963 Если (OutFileName.IsEmpty())
965   Возвращает false
968 Записывает в OutFileNameOverride значение OutFileName
969 Возвращает true
```

<a id="sym-1521664"></a>

## GetWriteShaderSymbolsOptions

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 972 · function

```
EWriteShaderSymbols GetWriteShaderSymbolsOptions(FName ShaderFormat)
```

AST · строки 972–976

```
974 Объявляет — static const FShaderSymbolSettingHelper WriteSymbolsZip(TEXT("r.Shaders.WriteSymbols.Zip"));
975 Возвращает static_cast<EWriteShaderSymbols>(WriteSymbolsZip.GetIntForPlatform(ShaderFormat))
```

<a id="sym-1521665"></a>

## ShouldEnableExtraShaderData

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 978 · function

```
bool ShouldEnableExtraShaderData(FName ShaderFormat)
```

AST · строки 978–982

```
980 Объявляет — static const FShaderSymbolSettingHelper ExtraData(TEXT("r.Shaders.ExtraData"));
981 Возвращает ExtraData.IsEnabled(ShaderFormat)
```

<a id="sym-1521666"></a>

## ShouldOptimizeShaders

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 984 · function

```
bool ShouldOptimizeShaders(FName ShaderFormat)
```

AST · строки 984–988

```
986 Объявляет — static const FShaderSymbolSettingHelper Optimize(TEXT("r.Shaders.Optimize"));
987 Возвращает Optimize.IsEnabled(ShaderFormat)
```

<a id="sym-1521667"></a>

## AllowShaderCompiling

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1000 · function

```
bool AllowShaderCompiling()
```

AST · строки 1000–1015

```
1002 Ветка препроцессора — #if UE_ALLOW_SHADER_COMPILING_BASED_ON_SHADER_DIRECTORY_EXISTENCE
1003   Объявляет — static bool bShaderDirectoryExists = FPaths::DirectoryExists(FPaths::Combine(FPaths::EngineDir(), TEXT("Shaders"), TEXT("Public")));
1005   Если (!bShaderDirectoryExists)
1007     Возвращает false
1011 Объявляет — static const bool bNoShaderCompile = FParse::Param(FCommandLine::Get(), TEXT("NoShaderCompile")) || FParse::Param(FCommandLine::Get(), TEXT("PrecompiledShadersOnly"));
1014 Возвращает UE_ALLOW_SHADER_COMPILING && !bNoShaderCompile
```

<a id="sym-1521668"></a>

## AllowGlobalShaderLoad

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1018 · function

```
bool AllowGlobalShaderLoad()
```

AST · строки 1018–1025

```
1020 Объявляет — static const bool bNoShaderCompile = FParse::Param(FCommandLine::Get(), TEXT("NoShaderCompile"));
1023 Возвращает !bNoShaderCompile && !IsRunningDedicatedServer() && (!IsRunningCommandlet() || IsAllowCommandletRendering())
```

<a id="sym-1521669"></a>

## FShaderParameterMap::FindParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1027 · function

```
TOptional<FParameterAllocation> FShaderParameterMap::FindParameterAllocation(FStringView ParameterName) const
```

AST · строки 1027–1043

```
1029 Если (const FParameterAllocation* Allocation = ParameterMap.FindByHash(GetTypeHash(ParameterName), ParameterName))
1031   Если (Allocation->bBound)
1037   Записывает в Allocation->bBound значение true
1039   Возвращает TOptional<FParameterAllocation>(*Allocation)
1042 Возвращает TOptional<FParameterAllocation>()
```

<a id="sym-1521670"></a>

## FShaderParameterMap::FindAndRemoveParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1045 · function

```
TOptional<FParameterAllocation> FShaderParameterMap::FindAndRemoveParameterAllocation(FStringView ParameterName)
```

AST · строки 1045–1054

```
1047 Объявляет — FParameterAllocation Result;
1048 Если (ParameterMap.RemoveAndCopyValueByHash(GetTypeHash(ParameterName), ParameterName, Result))
1050   Возвращает TOptional<FParameterAllocation>(Result)
1053 Возвращает TOptional<FParameterAllocation>()
```

<a id="sym-1521671"></a>

## FShaderParameterMap::FindParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1056 · function

```
bool FShaderParameterMap::FindParameterAllocation(FStringView ParameterName,uint16 & OutBufferIndex,uint16 & OutBaseIndex,uint16 & OutSize) const
```

AST · строки 1056–1068

```
1058 Если (TOptional<FParameterAllocation> Allocation = FindParameterAllocation(ParameterName))
1060   Записывает в OutBufferIndex значение Allocation->BufferIndex
1061   Записывает в OutBaseIndex значение Allocation->BaseIndex
1062   Записывает в OutSize значение Allocation->Size
1064   Возвращает true
1067 Возвращает false
```

<a id="sym-1521672"></a>

## FShaderParameterMap::ContainsParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1070 · function

```
bool FShaderParameterMap::ContainsParameterAllocation(FStringView ParameterName) const
```

AST · строки 1070–1073

```
1072 Возвращает ParameterMap.FindByHash(GetTypeHash(ParameterName), ParameterName) != nullptr
```

<a id="sym-1521673"></a>

## FShaderParameterMap::AddParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1075 · function

```
void FShaderParameterMap::AddParameterAllocation(FStringView ParameterName,uint16 BufferIndex,uint16 BaseIndex,uint16 Size,EShaderParameterType ParameterType)
```

AST · строки 1075–1079

```
1077 Вызывает check(ParameterType < EShaderParameterType::Num)
1078 Вызывает ParameterMap.Emplace(ParameterName, FParameterAllocation(BufferIndex, BaseIndex, Size, ParameterType))
```

<a id="sym-1521674"></a>

## FShaderParameterMap::RemoveParameterAllocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1081 · function

```
void FShaderParameterMap::RemoveParameterAllocation(FStringView ParameterName)
```

AST · строки 1081–1084

```
1083 Вызывает ParameterMap.RemoveByHash(GetTypeHash(ParameterName), ParameterName)
```

<a id="sym-1521675"></a>

## FShaderParameterMap::GetAllParameterNamesOfType

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1086 · function

```
TArray<FStringView> FShaderParameterMap::GetAllParameterNamesOfType(EShaderParameterType InType) const
```

AST · строки 1086–1097

```
1088 Объявляет — TArray<FStringView> Result;
1089 Перебор — for (const TMap<FString, FParameterAllocation>::ElementType& Parameter : ParameterMap)
1091   Если (Parameter.Value.Type == InType)
1093     Вызывает Result.Emplace(Parameter.Key)
1096 Возвращает Result
```

<a id="sym-1521676"></a>

## FShaderParameterMap::CountParametersOfType

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1099 · function

```
uint32 FShaderParameterMap::CountParametersOfType(EShaderParameterType InType) const
```

AST · строки 1099–1110

```
1101 Объявляет — uint32 Result = 0;
1102 Перебор — for (const TMap<FString, FParameterAllocation>::ElementType& Parameter : ParameterMap)
1104   Если (Parameter.Value.Type == InType)
1106     Операция — Result++
1109 Возвращает Result
```

<a id="sym-1521677"></a>

## FShaderBindingLayout::SetUniformBufferDeclarationAnsiPtr

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1114 · function

```
void FShaderBindingLayout::SetUniformBufferDeclarationAnsiPtr(const FShaderParametersMetadata * ShaderParametersMetadata,FThreadSafeSharedAnsiStringPtr UniformBufferDeclarationAnsi)
```

AST · строки 1114–1119

```
1116 Объявляет — FString UniformBufferName(ShaderParametersMetadata->GetShaderVariableName());
1117 Вызывает check(!UniformBufferMap.Contains(UniformBufferName))
1118 Вызывает UniformBufferMap.Add(UniformBufferName, UniformBufferDeclarationAnsi)
```

<a id="sym-1521678"></a>

## FShaderBindingLayout::AddRequiredSymbols

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1121 · function

```
void FShaderBindingLayout::AddRequiredSymbols(TArray<FString> & RequiredSymbols) const
```

AST · строки 1121–1131

```
1124 Вызывает check(EnumHasAllFlags(RHILayout.GetFlags(), EShaderBindingLayoutFlags::BindlessResources | EShaderBindingLayoutFlags::BindlessSamplers))
1127 Цикл — for (auto Iter = UniformBufferMap.CreateConstIterator(); Iter; ++Iter)
1129   Вызывает RequiredSymbols.Add(Iter.Key())
```

<a id="sym-1521679"></a>

## FShaderResourceTableMap::Append

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1135 · function

```
void FShaderResourceTableMap::Append(const FShaderResourceTableMap & Other)
```

AST · строки 1135–1168

```
1138 Объявляет — TSet<FString> UniformBufferNames;
1139 Объявляет — FStringView PreviousUniformBufferName;
1141 Перебор — for (const FUniformResourceEntry& Resource : Resources)
1145   Если (!PreviousUniformBufferName.Equals(Resource.GetUniformBufferName(), ESearchCase::CaseSensitive))
1147     Записывает в PreviousUniformBufferName значение Resource.GetUniformBufferName()
1148     Вызывает UniformBufferNames.Add(FString(PreviousUniformBufferName))
1153 Записывает в PreviousUniformBufferName значение FStringView()
1154 Объявляет — bool PreviousUniformBufferFound = false;
1155 Перебор — for (const FUniformResourceEntry& OtherResource : Other.Resources)
1157   Если (!PreviousUniformBufferName.Equals(OtherResource.GetUniformBufferName(), ESearchCase::CaseSensitive))
1159     Записывает в PreviousUniformBufferName значение OtherResource.GetUniformBufferName()
1160     Записывает в PreviousUniformBufferFound значение UniformBufferNames.Find(FString(PreviousUniformBufferName)) != nullptr
1163   Если (!PreviousUniformBufferFound)
1165     Вызывает Resources.Add(OtherResource)
```

<a id="sym-1521680"></a>

## FShaderResourceTableMap::FixupOnLoad

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1170 · function

```
void FShaderResourceTableMap::FixupOnLoad(const TMap<FString,FUniformBufferEntry> & UniformBufferMap)
```

AST · строки 1170–1188

```
1173 Объявляет — uint16 ResourceIndex = 0;
1174 Перебор — for (const auto& Pair : UniformBufferMap)
1176   Объявляет — const TArray<TCHAR>* MemberNameBuffer = Pair.Value.MemberNameBuffer.Get();
1177   Если (MemberNameBuffer && MemberNameBuffer->Num())
1179     Объявляет — const TCHAR* MemberNameCurrent = MemberNameBuffer->GetData();
1180     Объявляет — const TCHAR* MemberNameEnd = MemberNameCurrent + MemberNameBuffer->Num();
1182     Цикл — for (; MemberNameCurrent < MemberNameEnd; MemberNameCurrent += FCString::Strlen(MemberNameCurrent) + 1)
1184       Записывает в Resources[ResourceIndex++].UniformBufferMemberName значение MemberNameCurrent
```

<a id="sym-1521681"></a>

## FShaderCompilerEnvironment::FShaderCompilerEnvironment

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1190 · function

```
FShaderCompilerEnvironment::FShaderCompilerEnvironment()
```

AST · строки 1190–1199

```
1193 Объявляет — const bool bIncludeInitialDefines = true;
1195 Записывает в Definitions значение MakePimpl<FShaderCompilerDefinitions, EPimplPtrMode::DeepCopy>(bIncludeInitialDefines)
1198 Вызывает IncludeVirtualPathToContentsMap.Empty(15)
```

<a id="sym-1521682"></a>

## FShaderCompilerEnvironment::FShaderCompilerEnvironment

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1201 · function

```
FShaderCompilerEnvironment::FShaderCompilerEnvironment(FMemoryHasherBlake3 & Hasher)
```

AST · строки 1201–1203

```
1201 Инициализирует — : Hasher(&Hasher)
1202 Пустое тело функции.
```

<a id="sym-1521683"></a>

## FShaderCompilerEnvironment::Merge

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1205 · function

```
void FShaderCompilerEnvironment::Merge(const FShaderCompilerEnvironment & Other)
```

AST · строки 1205–1244

```
1209 Цикл — for (TMap<FString, FString>::TConstIterator It(Other.IncludeVirtualPathToContentsMap); It; ++It)
1211   Объявляет — FString* ExistingContents = IncludeVirtualPathToContentsMap.Find(It.Key());
1213   Если (ExistingContents)
1215     Вызывает ExistingContents->Append(It.Value())
1217   Иначе
1219     Вызывает IncludeVirtualPathToContentsMap.Add(It.Key(), It.Value())
1223 Вызывает check(Other.IncludeVirtualPathToSharedContentsMap.Num() == 0)
1225 Вызывает CompilerFlags.Append(Other.CompilerFlags)
1226 Вызывает ResourceTableMap.Append(Other.ResourceTableMap)
1229 Вызывает UniformBufferMap.Reserve(UniformBufferMap.Num() + Other.UniformBufferMap.Num())
1230 Перебор — for (auto& Pair : Other.UniformBufferMap)
1232   Объявляет — uint32 KeyHash = GetTypeHash(Pair.Key);
1233   Если (!UniformBufferMap.ContainsByHash(KeyHash, Pair.Key))
1235     Вызывает UniformBufferMap.AddByHash(KeyHash, Pair.Key, Pair.Value)
1239 Вызывает checkf(Definitions.IsValid(), TEXT("Merge is not supported on FShaderCompilerEnvironment in hashing mode"))
1240 Вызывает Definitions->Merge(*Other.Definitions)
1241 Вызывает CompileArgs.Append(Other.CompileArgs)
1242 Вызывает RenderTargetOutputFormatsMap.Append(Other.RenderTargetOutputFormatsMap)
1243 Обновляет FullPrecisionInPS операцией |= с Other.FullPrecisionInPS
```

<a id="sym-1521684"></a>

## FShaderCompilerEnvironment::GetDefinitionsAsCommentedCode

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1246 · function

```
FString FShaderCompilerEnvironment::GetDefinitionsAsCommentedCode() const
```

AST · строки 1246–1264

```
1248 Вызывает checkf(Definitions.IsValid(), TEXT("GetDefinitionsAsCommentedCode is not supported on FShaderCompilerEnvironment in hashing mode"))
1249 Объявляет — TArray<FString> DefinesLines;
1250 Вызывает DefinesLines.Reserve(Definitions->Num())
1251 Цикл — for (FShaderCompilerDefinitions::FConstIterator DefineIt(*Definitions); DefineIt; ++DefineIt)
1253   Вызывает DefinesLines.Add(FString::Printf(TEXT("// #define %s %s\n"), DefineIt.Key(), DefineIt.Value()))
1255 Вызывает DefinesLines.Sort()
1257 Объявляет — FString Defines;
1258 Перебор — for (const FString& DefineLine : DefinesLines)
1260   Обновляет Defines операцией += с DefineLine
1263 Возвращает MakeInjectedShaderCodeBlock(TEXT("DumpShaderDefinesAsCommentedCode"), Defines)
```

<a id="sym-1521685"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1267 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,const TCHAR * Value)
```

AST · строки 1267–1278

```
1269 Если (Definitions.IsValid())
1271   Вызывает Definitions->SetDefine(Name, Value)
1273 Иначе
1275   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1276   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Value), FCString::Strlen(Value))
```

<a id="sym-1521686"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1280 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,const FString & Value)
```

AST · строки 1280–1291

```
1282 Если (Definitions.IsValid())
1284   Вызывает Definitions->SetDefine(Name, Value)
1286 Иначе
1288   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1289   Операция — *Hasher << const_cast<FString&>(Value)
```

<a id="sym-1521687"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1293 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,uint32 Value)
```

AST · строки 1293–1304

```
1295 Если (Definitions.IsValid())
1297   Вызывает Definitions->SetDefine(Name, Value)
1299 Иначе
1301   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1302   Операция — *Hasher << Value
```

<a id="sym-1521688"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1305 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,int32 Value)
```

AST · строки 1305–1316

```
1307 Если (Definitions.IsValid())
1309   Вызывает Definitions->SetDefine(Name, Value)
1311 Иначе
1313   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1314   Операция — *Hasher << Value
```

<a id="sym-1521689"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1317 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,bool Value)
```

AST · строки 1317–1328

```
1319 Если (Definitions.IsValid())
1321   Вызывает Definitions->SetDefine(Name, Value)
1323 Иначе
1325   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1326   Операция — *Hasher << Value
```

<a id="sym-1521690"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1329 · function

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,float Value)
```

AST · строки 1329–1340

```
1331 Если (Definitions.IsValid())
1333   Вызывает Definitions->SetDefine(Name, Value)
1335 Иначе
1337   Вызывает Hasher->Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
1338   Операция — *Hasher << Value
```

<a id="sym-1521691"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1342 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,const TCHAR * Value)
```

AST · строки 1342–1352

```
1344 Если (Definitions.IsValid())
1346   Вызывает Definitions->SetDefine(Name, Value)
1348 Иначе
1350   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521692"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1354 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,const FString & Value)
```

AST · строки 1354–1364

```
1356 Если (Definitions.IsValid())
1358   Вызывает Definitions->SetDefine(Name, Value)
1360 Иначе
1362   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521693"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1366 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,uint32 Value)
```

AST · строки 1366–1376

```
1368 Если (Definitions.IsValid())
1370   Вызывает Definitions->SetDefine(Name, Value)
1372 Иначе
1374   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521694"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1378 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,int32 Value)
```

AST · строки 1378–1388

```
1380 Если (Definitions.IsValid())
1382   Вызывает Definitions->SetDefine(Name, Value)
1384 Иначе
1386   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521695"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1390 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,bool Value)
```

AST · строки 1390–1400

```
1392 Если (Definitions.IsValid())
1394   Вызывает Definitions->SetDefine(Name, Value)
1396 Иначе
1398   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521696"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1402 · function

```
void FShaderCompilerEnvironment::SetDefine(FName Name,float Value)
```

AST · строки 1402–1412

```
1404 Если (Definitions.IsValid())
1406   Вызывает Definitions->SetDefine(Name, Value)
1408 Иначе
1410   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521697"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1414 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,const TCHAR * Value)
```

AST · строки 1414–1424

```
1416 Если (Definitions.IsValid())
1418   Вызывает Definitions->SetDefine(Name, Value)
1420 Иначе
1422   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521698"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1425 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,const FString & Value)
```

AST · строки 1425–1435

```
1427 Если (Definitions.IsValid())
1429   Вызывает Definitions->SetDefine(Name, Value)
1431 Иначе
1433   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521699"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1436 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,uint32 Value)
```

AST · строки 1436–1446

```
1438 Если (Definitions.IsValid())
1440   Вызывает Definitions->SetDefine(Name, Value)
1442 Иначе
1444   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521700"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1447 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,int32 Value)
```

AST · строки 1447–1457

```
1449 Если (Definitions.IsValid())
1451   Вызывает Definitions->SetDefine(Name, Value)
1453 Иначе
1455   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521701"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1458 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,bool Value)
```

AST · строки 1458–1468

```
1460 Если (Definitions.IsValid())
1462   Вызывает Definitions->SetDefine(Name, Value)
1464 Иначе
1466   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521702"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1469 · function

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,float Value)
```

AST · строки 1469–1479

```
1471 Если (Definitions.IsValid())
1473   Вызывает Definitions->SetDefine(Name, Value)
1475 Иначе
1477   Вызывает SetDefine(*Name.ToString(), Value)
```

<a id="sym-1521703"></a>

## FShaderCompilerEnvironment::ContainsDefinition

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1481 · function

```
bool FShaderCompilerEnvironment::ContainsDefinition(FName Name) const
```

AST · строки 1481–1495

```
1483 Если (Definitions.IsValid())
1485   Возвращает Definitions->Contains(Name)
1494 Возвращает false
```

<a id="sym-1521704"></a>

## FShaderCompilerEnvironment::SerializeEverythingButFiles

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1498 · function

```
void FShaderCompilerEnvironment::SerializeEverythingButFiles(FArchive & Ar)
```

AST · строки 1498–1517

```
1501 Если (Definitions.IsValid())
1503   Операция — Ar << *Definitions
1505 Операция — Ar << CompileArgs
1506 Операция — Ar << CompilerFlags
1507 Операция — Ar << RenderTargetOutputFormatsMap
1508 Операция — Ar << ResourceTableMap.Resources
1509 Операция — Ar << UniformBufferMap
1510 Операция — Ar << RHIShaderBindingLayout
1511 Операция — Ar << SpecializationConstantValues
1512 Операция — Ar << FullPrecisionInPS
1513 Если (Ar.IsLoading())
1515   Вызывает ResourceTableMap.FixupOnLoad(UniformBufferMap)
```

<a id="sym-1521705"></a>

## FShaderCompilerEnvironment::SerializeCompilationDependencies

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1520 · function

```
void FShaderCompilerEnvironment::SerializeCompilationDependencies(FArchive & Ar)
```

AST · строки 1520–1534

```
1522 Операция — Ar << CompileArgs
1523 Операция — Ar << CompilerFlags
1524 Операция — Ar << RenderTargetOutputFormatsMap
1525 Операция — Ar << ResourceTableMap.Resources
1526 Операция — Ar << UniformBufferMap
1527 Операция — Ar << RHIShaderBindingLayout
1528 Операция — Ar << SpecializationConstantValues
1529 Операция — Ar << FullPrecisionInPS
1530 Если (Ar.IsLoading())
1532   Вызывает ResourceTableMap.FixupOnLoad(UniformBufferMap)
```

<a id="sym-1521706"></a>

## FShaderCompilerOutput::GenerateOutputHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1536 · function

```
void FShaderCompilerOutput::GenerateOutputHash()
```

AST · строки 1536–1551

```
1538 Объявляет — FShaderHashBuilder HashState;
1540 Объявляет — TArrayView<const uint8> Code = ShaderCode.GetReadView();
1543 Объявляет — uint32 ShaderCodeSize = ShaderCode.GetShaderCodeSize();
1546 Вызывает checkf(!ShaderCode.IsCompressed(), TEXT("Attempting to generate the output hash of a compressed code"))
1548 Вызывает HashState.Update(Code.GetData(), ShaderCodeSize * Code.GetTypeSize())
1549 Вызывает ParameterMap.UpdateHash(HashState)
1550 Записывает в OutputHash значение HashState.Finalize()
```

<a id="sym-1521707"></a>

## FShaderCompilerOutput::CompressOutput

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1553 · function

```
void FShaderCompilerOutput::CompressOutput(FName ShaderCompressionFormat,FOodleDataCompression::ECompressor OodleCompressor,FOodleDataCompression::ECompressionLevel OodleLevel)
```

AST · строки 1553–1559

```
1556 Вызывает checkf(OutputHash != FShaderHash(), TEXT("Output hash must be generated before compressing the shader code."))
1557 Вызывает checkf(ShaderCompressionFormat != NAME_None, TEXT("Compression format should be valid"))
1558 Вызывает ShaderCode.Compress(ShaderCompressionFormat, OodleCompressor, OodleLevel)
```

<a id="sym-1521708"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1561 · function

```
void FShaderCompilerOutput::SerializeShaderCodeValidation()
```

AST · строки 1561–1586

```
1563 Если (ParametersStrideToValidate.Num() > 0 || ParametersSRVTypeToValidate.Num() > 0 || ParametersUAVTypeToValidate.Num() > 0 || ParametersUBSizeToValidate.Num() > 0)
1566   Объявляет — FShaderCodeValidationExtension ShaderCodeValidationExtension;
1568   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationStride.Append(ParametersStrideToValidate)
1569   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationStride.Sort([](const FShaderCodeValidationStride& lhs, const FShaderCodeValidationStride& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; })
1571   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationSRVType.Append(ParametersSRVTypeToValidate)
1572   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationSRVType.Sort([](const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; })
1574   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationUAVType.Append(ParametersUAVTypeToValidate)
1575   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationUAVType.Sort([](const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; })
1577   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationUBSize.Append(ParametersUBSizeToValidate)
1578   Вызывает ShaderCodeValidationExtension.ShaderCodeValidationUBSize.Sort([](const FShaderCodeValidationUBSize& lhs, const FShaderCodeValidationUBSize& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; })
1580   Объявляет — TArray<uint8> WriterBytes;
1581   Объявляет — FMemoryWriter Writer(WriterBytes);
1582   Операция — Writer << ShaderCodeValidationExtension
1584   Вызывает ShaderCode.AddOptionalData(FShaderCodeValidationExtension::Key, WriterBytes.GetData(), WriterBytes.Num())
```

<a id="sym-1521709"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0202

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1569 · function

```
bool FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0202(const FShaderCodeValidationStride& lhs, const FShaderCodeValidationStride& rhs)
```

Лямбда AST · строки 1569–1569

```
1569 Захват лямбды — []
1569 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1521710"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0302

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1572 · function

```
bool FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0302(const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs)
```

Лямбда AST · строки 1572–1572

```
1572 Захват лямбды — []
1572 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1521711"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0402

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1575 · function

```
bool FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0402(const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs)
```

Лямбда AST · строки 1575–1575

```
1575 Захват лямбды — []
1575 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1521712"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0502

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1578 · function

```
bool FShaderCompilerOutput::SerializeShaderCodeValidation::__anoncb1cba4b0502(const FShaderCodeValidationUBSize& lhs, const FShaderCodeValidationUBSize& rhs)
```

Лямбда AST · строки 1578–1578

```
1578 Захват лямбды — []
1578 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1521713"></a>

## FShaderCompilerOutput::SerializeShaderDiagnosticData

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1588 · function

```
void FShaderCompilerOutput::SerializeShaderDiagnosticData()
```

AST · строки 1588–1600

```
1590 Если (ShaderDiagnosticDatas.Num() > 0)
1592   Объявляет — FShaderDiagnosticExtension ShaderDiagnosticExtension;
1593   Записывает в ShaderDiagnosticExtension.ShaderDiagnosticDatas значение ShaderDiagnosticDatas
1595   Объявляет — TArray<uint8> WriterBytes;
1596   Объявляет — FMemoryWriter Writer(WriterBytes);
1597   Операция — Writer << ShaderDiagnosticExtension
1598   Вызывает ShaderCode.AddOptionalData(FShaderDiagnosticExtension::Key, WriterBytes.GetData(), WriterBytes.Num())
```

<a id="sym-1521714"></a>

## ReportVirtualShaderFilePathError

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1602 · function

```
void ReportVirtualShaderFilePathError(TArray<FShaderCompilerError> * CompileErrors,FString ErrorString)
```

AST · строки 1602–1612

```
1604 Если (CompileErrors)
1606   Вызывает CompileErrors->Add(FShaderCompilerError(MoveTemp(ErrorString)))
1608 Иначе
1610   Вызывает UE_LOGF(LogShaders, Error, "%ls", *ErrorString)
```

<a id="sym-1521715"></a>

## Contains

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1615 · function

```
bool Contains(FStringView View,FStringView Search)
```

AST · строки 1615–1618

```
1617 Возвращает UE::String::FindFirst(View, Search) != INDEX_NONE
```

<a id="sym-1521716"></a>

## CheckVirtualShaderFilePath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1620 · function

```
bool CheckVirtualShaderFilePath(FStringView VirtualFilePath,TArray<FShaderCompilerError> * CompileErrors)
```

AST · строки 1620–1671

```
1622 Объявляет — bool bSuccess = true;
1624 Если (!VirtualFilePath.StartsWith('/'))
1626   Объявляет — FString Error = FString::Printf(TEXT("Virtual shader source file name \"%s\" should be absolute from the virtual root directory \"/\"."), *FString(VirtualFilePath));
1627   Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
1628   Записывает в bSuccess значение false
1631 Если (Contains(VirtualFilePath, TEXTVIEW("..")))
1633   Объявляет — FString Error = FString::Printf(TEXT("Virtual shader source file name \"%s\" should have relative directories (\"../\") collapsed."), *FString(VirtualFilePath));
1634   Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
1635   Записывает в bSuccess значение false
1638 Если (Contains(VirtualFilePath, TEXTVIEW("\\")))
1640   Объявляет — FString Error = FString::Printf(TEXT("Backslashes are not permitted in virtual shader source file name \"%s\""), *FString(VirtualFilePath));
1641   Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
1642   Записывает в bSuccess значение false
1645 Объявляет — const FStringView Extension = FPathViews::GetExtension(VirtualFilePath);
1646 Объявляет — const bool bIsSharedDirectory = GShaderSourceSharedVirtualDirectories.ContainsByPredicate([&VirtualFilePath](const FString& SharedDirectory) { return VirtualFilePath.StartsWith(SharedDirectory); });
1647 Если (bIsSharedDirectory)
1649   Если ((Extension != TEXTVIEW("h")))
1651     Объявляет — FString Error = FString::Printf(TEXT("Extension on virtual shader source file name \"%s\" is wrong. Only .h is allowed for shared headers that are shared between C++ and shader code."), *FString(VirtualFilePath));
1652     Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
1653     Записывает в bSuccess значение false
1656 Иначе
1656   Если (VirtualFilePath.StartsWith(TEXT("/ThirdParty/")))
1660   Иначе
1662     Если ((Extension != TEXT("usf") && Extension != TEXT("ush")) || VirtualFilePath.EndsWith(TEXT(".usf.usf")))
1664       Объявляет — FString Error = FString::Printf(TEXT("Extension on virtual shader source file name \"%s\" is wrong. Only .usf or .ush allowed."), *FString(VirtualFilePath));
1665       Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
1666       Записывает в bSuccess значение false
1670 Возвращает bSuccess
```

<a id="sym-1521717"></a>

## CheckVirtualShaderFilePath::__anoncb1cba4b0602

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1646 · function

```
CheckVirtualShaderFilePath::__anoncb1cba4b0602(const FString& SharedDirectory)
```

Лямбда AST · строки 1646–1646

```
1646 Захват лямбды — [&VirtualFilePath]
1646 Возвращает VirtualFilePath.StartsWith(SharedDirectory)
```

<a id="sym-1521718"></a>

## FindShaderFormat

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1673 · function

```
const IShaderFormat * FindShaderFormat(FName Format,const TArray<const IShaderFormat * > & ShaderFormats)
```

AST · строки 1673–1691

```
1675 Цикл — for (int32 Index = 0; Index < ShaderFormats.Num(); Index++)
1677   Объявляет — TArray<FName> Formats;
1679   Вызывает ShaderFormats[Index]->GetSupportedFormats(Formats)
1681   Цикл — for (int32 FormatIndex = 0; FormatIndex < Formats.Num(); FormatIndex++)
1683     Если (Formats[FormatIndex] == Format)
1685       Возвращает ShaderFormats[Index]
1690 Возвращает nullptr
```

<a id="sym-1521719"></a>

## ExceptionCodeToString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1694 · function

```
bool ExceptionCodeToString(DWORD ExceptionCode,FString & OutStr)
```

AST · строки 1694–1727

```
1696 Операция — #define EXCEPTION_CODE_CASE_STR(CODE) case CODE: OutStr = TEXT(#CODE); return true;
1697 Объявляет — const DWORD CPlusPlusExceptionCode = 0xE06D7363;
1698 Выбор ветви — switch (ExceptionCode)
1700   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_ACCESS_VIOLATION)
1701   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_ARRAY_BOUNDS_EXCEEDED)
1702   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_BREAKPOINT)
1703   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_DATATYPE_MISALIGNMENT)
1704   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_DENORMAL_OPERAND)
1705   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_DIVIDE_BY_ZERO)
1706   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_INEXACT_RESULT)
1707   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_INVALID_OPERATION)
1708   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_OVERFLOW)
1709   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_STACK_CHECK)
1710   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_FLT_UNDERFLOW)
1711   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_GUARD_PAGE)
1712   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_ILLEGAL_INSTRUCTION)
1713   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_IN_PAGE_ERROR)
1714   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_INT_DIVIDE_BY_ZERO)
1715   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_INT_OVERFLOW)
1716   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_INVALID_DISPOSITION)
1717   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_INVALID_HANDLE)
1718   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_NONCONTINUABLE_EXCEPTION)
1719   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_PRIV_INSTRUCTION)
1720   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_SINGLE_STEP)
1721   Вызывает EXCEPTION_CODE_CASE_STR(EXCEPTION_STACK_OVERFLOW)
1722   Вызывает EXCEPTION_CODE_CASE_STR(STATUS_UNWIND_CONSOLIDATE)
1723   Ветка CPlusPlusExceptionCode
1723     Записывает в OutStr значение TEXT("CPP_EXCEPTION")
1723     Возвращает true
1724   Ветка default
1724     Возвращает false
1726 Операция — #undef EXCEPTION_CODE_CASE_STR
```

<a id="sym-1521720"></a>

## HandleShaderCompileException

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1729 · function

```
int HandleShaderCompileException(Windows::LPEXCEPTION_POINTERS Info,FString & OutExMsg,FString & OutCallStack)
```

AST с фрагментами · строки 1729–1777

```
1731 Объявляет — const DWORD AssertExceptionCode = 0x00004000;
1732 Объявляет — FString ExCodeStr;
1733 Записывает в OutCallStack значение ""
1734 Если (Info->ExceptionRecord->ExceptionCode == AssertExceptionCode)
1739   Объявляет — const TCHAR* CallstackStart = FCString::Strfind(GErrorHist, TEXT("0x"));
1740   Если (CallstackStart && CallstackStart > GErrorHist)
1742     Записывает в OutExMsg значение FString::ConstructFromPtrSize(GErrorHist, CallstackStart - GErrorHist)
1743     Записывает в OutCallStack значение CallstackStart
1745   Иначе
1747     Записывает в OutExMsg значение GErrorHist
1750 Иначе
1752   Если (ExceptionCodeToString(Info->ExceptionRecord->ExceptionCode, ExCodeStr))
1754     Записывает в OutExMsg значение FString::Printf( TEXT("Exception: %s, address=0x%016" UINT64_x_FMT "\n"), *ExCodeStr, (uint64)Info->ExceptionRecord->ExceptionAddress)
1759   Иначе
1761     Записывает в OutExMsg значение FString::Printf( TEXT("Exception code: 0x%08x, address=0x%016" UINT64_x_FMT "\n"), (uint32)Info->ExceptionRecord->ExceptionCode, (uint64)Info->ExceptionRecord->ExceptionAddress)
1768 Если (OutCallStack.Len() == 0)
1770   Объявляет — ANSICHAR CallStack[32768];
1771   Вызывает FMemory::Memzero(CallStack)
1772   Вызывает FPlatformStackWalk::StackWalkAndDump(CallStack, ARRAYSIZE(CallStack), Info->ExceptionRecord->ExceptionAddress)
1773   Записывает в OutCallStack значение ANSI_TO_TCHAR(CallStack)
1776 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1521721"></a>

## FInternalShaderCompilerFunctions::PreprocessShaderInternal

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1785 · function

```
void FInternalShaderCompilerFunctions::PreprocessShaderInternal(const IShaderFormat * Backend,FShaderCompileJob & Job,const FShaderCompilerEnvironment & Environment)
```

AST · строки 1785–1814

```
1790 Если (!GBreakOnPreprocessJob.IsEmpty())
1792   Если (Job.Input.DebugGroupName.Contains(GBreakOnPreprocessJob, ESearchCase::IgnoreCase))
1794     Вызывает UE_DEBUG_BREAK()
1797 Объявляет — double PreprocessStartTime = FPlatformTime::Seconds();
1798 Записывает в Job.PreprocessOutput.bSucceeded значение Backend->PreprocessShader(Job.Input, Environment, Job.PreprocessOutput)
1799 Записывает в Job.PreprocessOutput.PreprocessTime значение FPlatformTime::Seconds() - PreprocessStartTime
1801 Если (Job.PreprocessOutput.bSucceeded && Backend->RequiresSecondaryCompile(Job.Input, Environment, Job.PreprocessOutput))
1803   Записывает в PreprocessStartTime значение FPlatformTime::Seconds()
1804   Записывает в Job.SecondaryPreprocessOutput значение MakeUnique<FShaderPreprocessOutput>()
1805   Записывает в Job.SecondaryPreprocessOutput->bIsSecondary значение true
1806   Записывает в Job.SecondaryPreprocessOutput->bSucceeded значение Backend->PreprocessShader(Job.Input, Environment, *Job.SecondaryPreprocessOutput)
1807   Записывает в Job.SecondaryPreprocessOutput->PreprocessTime значение FPlatformTime::Seconds() - PreprocessStartTime
1812   Обновляет Job.PreprocessOutput.bSucceeded операцией &= с Job.SecondaryPreprocessOutput->bSucceeded
```

<a id="sym-1521722"></a>

## FInternalShaderCompilerFunctions::PreprocessShaderInternal

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1816 · function

```
bool FInternalShaderCompilerFunctions::PreprocessShaderInternal(const IShaderFormat * Backend,FShaderCompileJob & Job)
```

AST · строки 1816–1883

```
1818 Если (IsValidRef(Job.Input.SharedEnvironment))
1823   Объявляет — FShaderCompilerEnvironment MergedEnvironment = Job.Input.Environment;
1824   Вызывает MergedEnvironment.Merge(*Job.Input.SharedEnvironment)
1825   Вызывает PreprocessShaderInternal(Backend, Job, MergedEnvironment)
1827 Иначе
1829   Вызывает PreprocessShaderInternal(Backend, Job, Job.Input.Environment)
1832 Объявляет — bool bSucceeded = true;
1834 Объявляет — auto PostPreprocessFunc = [&Job, &bSucceeded](FShaderPreprocessOutput& PreprocessOutput, FStringView DiagPrefix = FStringView()) { if (PreprocessOutput.bSucceeded) { if (!Job.Input.Environment.CompilerFlags.Contains(CFLAG_DisableSourceStripping)) { // if the preprocessed job cache is enabled we strip the preprocessed code if not explicitly disabled; this removes comments, // line directives and blank lines to improve deduplication (and populates data required to remap diagnostic messages to correct // filenames and line numbers) PreprocessOutput.StripCode(Job.Input.NeedsOriginalShaderSource()); FShaderCompilerInputHash Hash = Job.GetInputHash(); // Replace the placeholder debug hash value appended in StripCode with the real job input hash FShaderSource::FViewType DebugHashStr = GetShaderSourceDebugHashPrefix(); FShaderSource::FViewType SourceView = PreprocessOutput.GetSourceView(); int32 DebugHashLoc = SourceView.Find(DebugHashStr) + DebugHashStr.Len(); int32 NewlineLoc = SourceView.Find(ANSITEXTVIEW("\n"), DebugHashLoc); FShaderSource::TStringBuilder<2 * sizeof(FShaderCompilerInputHash::ByteArray) + 1> HashStr; HashStr << Hash; // handle case where we didn't add the debug hash association (this can be disabled by a cvar for debugging purposes) if (NewlineLoc - DebugHashLoc == HashStr.Len()) { FMemory::Memcpy(PreprocessOutput.EditSource().GetData() + DebugHashLoc, HashStr.GetData(), sizeof(FShaderSource::CharType) * HashStr.Len()); } } // always compress the code after stripping to minimize memory footprint PreprocessOutput.CompressCode(); } // append a prefix to secondary job error messages to distinguish them from the primary compilation if (!DiagPrefix.IsEmpty()) { for (FShaderCompilerError& Error : PreprocessOutput.Errors) { Error.StrippedErrorMessage = DiagPrefix + Error.StrippedErrorMessage; } } Job.Output.Errors.Append(PreprocessOutput.Errors); bSucceeded &= PreprocessOutput.bSucceeded; };
1874 Вызывает PostPreprocessFunc(Job.PreprocessOutput)
1875 Если (Job.SecondaryPreprocessOutput.IsValid())
1877   Объявляет — TStringBuilder<128> DiagPrefix;
1878   Операция — DiagPrefix << "(" << Backend->GetSecondaryCompileName() << ") "
1879   Вызывает PostPreprocessFunc(*Job.SecondaryPreprocessOutput, DiagPrefix)
1882 Возвращает bSucceeded
```

<a id="sym-1521723"></a>

## FInternalShaderCompilerFunctions::PreprocessShaderInternal::__anoncb1cba4b0702

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1835 · function

```
FInternalShaderCompilerFunctions::PreprocessShaderInternal::__anoncb1cba4b0702(FShaderPreprocessOutput& PreprocessOutput, FStringView DiagPrefix = FStringView())
```

Лямбда AST · строки 1835–1872

```
1834 Захват лямбды — [&Job, &bSucceeded]
1836 Если (PreprocessOutput.bSucceeded)
1838   Если (!Job.Input.Environment.CompilerFlags.Contains(CFLAG_DisableSourceStripping))
1843     Вызывает PreprocessOutput.StripCode(Job.Input.NeedsOriginalShaderSource())
1844     Объявляет — FShaderCompilerInputHash Hash = Job.GetInputHash();
1846     Объявляет — FShaderSource::FViewType DebugHashStr = GetShaderSourceDebugHashPrefix();
1847     Объявляет — FShaderSource::FViewType SourceView = PreprocessOutput.GetSourceView();
1848     Объявляет — int32 DebugHashLoc = SourceView.Find(DebugHashStr) + DebugHashStr.Len();
1849     Объявляет — int32 NewlineLoc = SourceView.Find(ANSITEXTVIEW("\n"), DebugHashLoc);
1850     Объявляет — FShaderSource::TStringBuilder<2 * sizeof(FShaderCompilerInputHash::ByteArray) + 1> HashStr;
1851     Операция — HashStr << Hash
1853     Если (NewlineLoc - DebugHashLoc == HashStr.Len())
1855       Вызывает FMemory::Memcpy(PreprocessOutput.EditSource().GetData() + DebugHashLoc, HashStr.GetData(), sizeof(FShaderSource::CharType) * HashStr.Len())
1859   Вызывает PreprocessOutput.CompressCode()
1863 Если (!DiagPrefix.IsEmpty())
1865   Перебор — for (FShaderCompilerError& Error : PreprocessOutput.Errors)
1867     Записывает в Error.StrippedErrorMessage значение DiagPrefix + Error.StrippedErrorMessage
1870 Вызывает Job.Output.Errors.Append(PreprocessOutput.Errors)
1871 Обновляет bSucceeded операцией &= с PreprocessOutput.bSucceeded
```

<a id="sym-1521724"></a>

## FInternalShaderCompilerFunctions::CombineCodeOutputs

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1885 · function

```
bool FInternalShaderCompilerFunctions::CombineCodeOutputs(const IShaderFormat * Compiler,FShaderCompileJob & Job)
```

AST · строки 1885–1929

```
1887 Вызывает check(Job.SecondaryOutput.IsValid())
1891 Объявляет — TArray<uint8> CombinedSource;
1893 Объявляет — int32 PackedShaderKey = Compiler->GetPackedShaderKey();
1894 Вызывает CombinedSource.Append(reinterpret_cast<const uint8*>(&PackedShaderKey), sizeof(PackedShaderKey))
1896 Объявляет — TArrayView<const uint8> PrimaryCode = Job.Output.ShaderCode.GetReadView();
1897 Объявляет — const uint32 PrimaryLength = PrimaryCode.NumBytes();
1898 Объявляет — TArrayView<const uint8> SecondaryCode = Job.SecondaryOutput->ShaderCode.GetReadView();
1899 Объявляет — const uint32 SecondaryLength = SecondaryCode.NumBytes();
1901 Вызывает CombinedSource.Reserve(PrimaryLength + sizeof(PrimaryLength) + SecondaryLength + sizeof(SecondaryLength))
1902 Вызывает CombinedSource.Append(reinterpret_cast<const uint8*>(&PrimaryLength), sizeof(PrimaryLength))
1903 Вызывает CombinedSource.Append(reinterpret_cast<const uint8*>(&SecondaryLength), sizeof(SecondaryLength))
1904 Вызывает CombinedSource.Append(PrimaryCode)
1905 Вызывает CombinedSource.Append(SecondaryCode)
1909 Объявляет — FCompressedBuffer SymbolsBuffer = Job.Output.GetFinalizedCodeResource().GetSymbolsBuffer();
1911 Записывает в Job.Output.ShaderCode значение {}
1912 Записывает в Job.Output.ShaderCode.GetWriteAccess() значение MoveTemp(CombinedSource)
1913 Вызывает Job.Output.ShaderCode.FinalizeShaderCode(SymbolsBuffer)
1923 Если (Job.Output.UsedAttributes != Job.SecondaryOutput->UsedAttributes)
1925   Вызывает Job.Output.AddErrorf(TEXT("Mismatch in UsedAttributes between primary and secondary compilation; these must match since later stages may not have a secondary compile and so require both versions of the earlier stage to output the same set of attributes."))
1926   Возвращает false
1928 Возвращает true
```

<a id="sym-1521725"></a>

## FInternalShaderCompilerFunctions::InvokeCompile

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1931 · function

```
void FInternalShaderCompilerFunctions::InvokeCompile(const IShaderFormat * Compiler,const FShaderCompilerInput & CompileInput,FShaderCompileJob & Job,FString & OutExceptionMsg,FString & OutExceptionCallstack)
```

AST с фрагментами · строки 1931–1957

```
1933 Ветка препроцессора — #if PLATFORM_WINDOWS
1934   Фрагмент с неоднозначным синтаксисом — __try
1938 Вызывает Job.PreprocessOutput.DecompressCode()
1940 Если (Job.SecondaryOutput.IsValid())
1942   Вызывает check(Job.SecondaryPreprocessOutput.IsValid())
1943   Вызывает Job.SecondaryPreprocessOutput->DecompressCode()
1944   Вызывает Compiler->CompilePreprocessedShader(CompileInput, Job.PreprocessOutput, *Job.SecondaryPreprocessOutput, Job.Output, *Job.SecondaryOutput)
1946 Иначе
1948   Вызывает Compiler->CompilePreprocessedShader(CompileInput, Job.PreprocessOutput, Job.Output)
1951 Ветка препроцессора — #if PLATFORM_WINDOWS
1952   Вложенное определение — __except(HandleShaderCompileException(GetExceptionInformation(), OutExceptionMsg, OutExceptionCallstack))
```

<a id="sym-1521726"></a>

## FInternalShaderCompilerFunctions::FinalizeShaderCompileJob

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1959 · function

```
void FInternalShaderCompilerFunctions::FinalizeShaderCompileJob(FShaderCompilerOutput & Output,const FShaderCompilerInput & Input)
```

AST · строки 1959–1965

```
1961 Записывает в Output.Target значение Input.Target
1963 Записывает в Output.ValidateInputHash значение Input.Hash
1964 Вызывает Output.ShaderCode.FinalizeShaderCode()
```

<a id="sym-1521727"></a>

## FInternalShaderCompilerFunctions::CompileShaderInternal

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 1967 · function

```
void FInternalShaderCompilerFunctions::CompileShaderInternal(const IShaderFormat * Compiler,FShaderCompileJob & Job,FString & OutExceptionMsg,FString & OutExceptionCallstack,int32 * CompileCount)
```

AST · строки 1967–2033

```
1969 Объявляет — double TimeStart = FPlatformTime::Seconds();
1976 Вызывает check(Job.PreprocessOutput.GetSucceeded())
1978 Вызывает Job.Output.Errors.Append(Job.PreprocessOutput.Errors)
1980 Если (Job.SecondaryPreprocessOutput.IsValid())
1982   Записывает в Job.SecondaryOutput значение MakeUnique<FShaderCompilerOutput>()
1987 Объявляет — const FShaderCompilerInput* CompileInput = &Job.Input;
1988 Объявляет — FShaderCompilerInput MergedInput;
1989 Если (IsValidRef(Job.Input.SharedEnvironment))
1991   Записывает в MergedInput значение Job.Input
1992   Вызывает MergedInput.Environment.Merge(*Job.Input.SharedEnvironment)
1993   Записывает в CompileInput значение &MergedInput
1996 Вызывает InvokeCompile(Compiler, *CompileInput, Job, OutExceptionMsg, OutExceptionCallstack)
1997 Если (Job.SecondaryOutput.IsValid())
1999   Записывает в Job.Output.bSucceeded значение Job.Output.bSucceeded && Job.SecondaryOutput->bSucceeded
2001   Вызывает FinalizeShaderCompileJob(*Job.SecondaryOutput, Job.Input)
2002   Если (Job.SecondaryOutput->bSucceeded)
2004     Вызывает Job.SecondaryOutput->GenerateOutputHash()
2006   Обновляет Job.Output.bSucceeded операцией &= с CombineCodeOutputs(Compiler, Job)
2009 Вызывает FinalizeShaderCompileJob(Job.Output, Job.Input)
2012 Если (!Job.Input.NeedsOriginalShaderSource())
2014   Вызывает Job.Output.ModifiedShaderSource.Empty()
2015   Вызывает Job.Output.ModifiedEntryPointName.Empty()
2018 Если (Job.Output.bSucceeded)
2020   Вызывает Job.Output.GenerateOutputHash()
2022   Если (Job.Input.CompressionFormat != NAME_None)
2024     Вызывает Job.Output.CompressOutput(Job.Input.CompressionFormat, Job.Input.OodleCompressor, Job.Input.OodleLevel)
2027 Записывает в Job.Output.CompileTime значение FPlatformTime::Seconds() - TimeStart
2029 Если (CompileCount)
2031   Операция — ++(*CompileCount)
```

<a id="sym-1521728"></a>

## ConditionalPreprocessShader

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2036 · function

```
bool ConditionalPreprocessShader(FShaderCommonCompileJob * Job)
```

Возвращает результат PreprocessShader с аргументами Job. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2036–2039

```
2038 Возвращает PreprocessShader(Job)
```

<a id="sym-1521729"></a>

## PreprocessShader

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2041 · function

```
bool PreprocessShader(FShaderCommonCompileJob * Job)
```

AST · строки 2041–2074

```
2043 Объявляет — static ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
2044 Если (FShaderCompileJob* SingleJob = Job->GetSingleShaderJob())
2046   Объявляет — const IShaderFormat* ShaderFormat = TargetPlatformManager.FindShaderFormat(SingleJob->Input.ShaderFormat);
2047   Возвращает FInternalShaderCompilerFunctions::PreprocessShaderInternal(ShaderFormat, *SingleJob)
2049 Иначе
2049   Если (FShaderPipelineCompileJob* PipelineJob = Job->GetShaderPipelineJob())
2051     Объявляет — bool bAnyFailed = false;
2052     Перебор — for (FShaderCompileJob* StageJob : PipelineJob->StageJobs)
2054       Объявляет — const IShaderFormat* ShaderFormat = TargetPlatformManager.FindShaderFormat(StageJob->Input.ShaderFormat);
2056       Если (!bAnyFailed)
2058         Обновляет bAnyFailed операцией |= с !FInternalShaderCompilerFunctions::PreprocessShaderInternal(ShaderFormat, *StageJob)
2060       Иначе
2063         Вызывает StageJob->Output.AddErrorf( TEXT("Preprocessing %s stage skipped due to earlier stage preprocessing failure."), GetShaderFrequencyString(StageJob->Input.Target.GetFrequency()) )
2069     Возвращает !bAnyFailed
2072 Вызывает checkf(0, TEXT("Unknown shader compile job type or bad job pointer"))
2073 Возвращает false
```

<a id="sym-1521730"></a>

## CompileShader

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2076 · function

```
void CompileShader(const TArray<const IShaderFormat * > & ShaderFormats,FShaderCompilerInput & Input,FShaderCompilerOutput & Output,int32 * CompileCount)
```

AST · строки 2076–2083

```
2078 Объявляет — FShaderCompileJob TempJob;
2079 Записывает в TempJob.Input значение Input
2081 Вызывает CompileShader(ShaderFormats, TempJob, CompileCount)
2082 Записывает в Output значение TempJob.Output
```

<a id="sym-1521731"></a>

## CompileShader

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2085 · function

```
void CompileShader(const TArray<const IShaderFormat * > & ShaderFormats,FShaderCompileJob & Job,int32 * CompileCount)
```

AST · строки 2085–2108

```
2087 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileShader)
2089 Объявляет — const IShaderFormat* Compiler = FindShaderFormat(Job.Input.ShaderFormat, ShaderFormats);
2090 Если (!Compiler)
2092   Вызывает UE_LOGF(LogShaders, Fatal, "Can't compile shaders for format %ls, couldn't load compiler dll", *Job.Input.ShaderFormat.ToString())
2095 Объявляет — FString ExceptionMsg;
2096 Объявляет — FString ExceptionCallstack;
2097 Вызывает FInternalShaderCompilerFunctions::CompileShaderInternal(Compiler, Job, ExceptionMsg, ExceptionCallstack, CompileCount)
2098 Если (!Job.Output.bSucceeded && (!ExceptionMsg.IsEmpty() || !ExceptionCallstack.IsEmpty()))
2100   Вызывает Job.Output.AddErrorf( TEXT("Exception encountered in platform compiler: %s\nException Callstack:\n%s"), *ExceptionMsg, *ExceptionCallstack )
2107 Записывает в Job.bSucceeded значение Job.Output.bSucceeded
```

<a id="sym-1521732"></a>

## CompileShaderPipelineStages

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2111 · function

```
bool CompileShaderPipelineStages(const TArray<const IShaderFormat * > & ShaderFormats,FShaderPipelineCompileJob * PipelineJob,int32 * CompileCount,bool * bOutInterpolatorRemovalFailed=nullptr)
```

AST · строки 2111–2160

```
2113 Объявляет — FShaderCompileJob* CurrentJob = nullptr;
2114 Цикл — for (int32 Index = 0; Index < PipelineJob->StageJobs.Num(); ++Index)
2116   Объявляет — auto* PreviousJob = CurrentJob;
2117   Записывает в CurrentJob значение PipelineJob->StageJobs[Index]->GetSingleShaderJob()
2119   Объявляет — bool bFirstJob = PreviousJob == nullptr;
2120   Если (bFirstJob)
2122     Записывает в CurrentJob->Input.bIncludeUsedOutputs значение false
2124     Вызывает check(CurrentJob->Input.bCompilingForShaderPipeline == true)
2127   Если (bOutInterpolatorRemovalFailed && !bFirstJob && PreviousJob->Output.bSupportsQueryingUsedAttributes)
2129     Записывает в CurrentJob->Input.bIncludeUsedOutputs значение true
2130     Записывает в CurrentJob->Input.bCompilingForShaderPipeline значение true
2131     Записывает в CurrentJob->Input.UsedOutputs значение PreviousJob->Output.UsedAttributes
2135   Вызывает CompileShader(ShaderFormats, *CurrentJob, CompileCount)
2137   Записывает в CurrentJob->bSucceeded значение CurrentJob->Output.bSucceeded
2138   Если (!CurrentJob->Output.bSucceeded)
2142     Цикл — for (int32 SkipIndex = Index + 1; SkipIndex < PipelineJob->StageJobs.Num(); SkipIndex++)
2144       Объявляет — FShaderCompileJob& Job = *PipelineJob->StageJobs[SkipIndex];
2145       Вызывает FInternalShaderCompilerFunctions::FinalizeShaderCompileJob(Job.Output, Job.Input)
2146       Если (Job.SecondaryOutput.IsValid())
2148         Вызывает FInternalShaderCompilerFunctions::FinalizeShaderCompileJob(*Job.SecondaryOutput, Job.Input)
2151     Возвращает false
2153   Иначе
2153     Если (CurrentJob->Output.bInterpolatorRemovalFailed && bOutInterpolatorRemovalFailed)
2155       Записывает в *bOutInterpolatorRemovalFailed значение true
2159 Возвращает true
```

<a id="sym-1521733"></a>

## HasOnlyVertexOrPixelShaderStages

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2163 · function

```
bool HasOnlyVertexOrPixelShaderStages(const FShaderPipelineCompileJob & PipelineJob)
```

AST · строки 2163–2174

```
2165 Перебор — for (const TRefCountPtr<FShaderCompileJob>& StageJob : PipelineJob.StageJobs)
2167   Объявляет — const EShaderFrequency Stage = StageJob->Input.Target.GetFrequency();
2168   Если (Stage != SF_Vertex && Stage != SF_Pixel)
2170     Возвращает false
2173 Возвращает true
```

<a id="sym-1521734"></a>

## ResetShaderCompilerOutputWithRetainedErrors

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2177 · function

```
void ResetShaderCompilerOutputWithRetainedErrors(FShaderCompilerOutput & Output)
```

AST · строки 2177–2186

```
2179 Объявляет — TArray<FShaderCompilerError> RetainedErrors = MoveTemp(Output.Errors);
2180 Объявляет — bool bInterpolatorRemovalFailed = Output.bInterpolatorRemovalFailed;
2182 Записывает в Output значение FShaderCompilerOutput()
2184 Записывает в Output.Errors значение MoveTemp(RetainedErrors)
2185 Записывает в Output.bInterpolatorRemovalFailed значение bInterpolatorRemovalFailed
```

<a id="sym-1521735"></a>

## CompileShaderPipeline

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2188 · function

```
void CompileShaderPipeline(const TArray<const IShaderFormat * > & ShaderFormats,FShaderPipelineCompileJob * PipelineJob,int32 * CompileCount)
```

AST · строки 2188–2238

```
2190 Вызывает checkf(PipelineJob->StageJobs.Num() > 0, TEXT("Pipeline %s has zero jobs!"), PipelineJob->Key.ShaderPipeline->GetName())
2193 Объявляет — const bool bEnableRemovingUnused = HasOnlyVertexOrPixelShaderStages(*PipelineJob);
2194 Если (bEnableRemovingUnused)
2196   Объявляет — bool bInterpolatorRemovalFailed = false;
2197   Если (!CompileShaderPipelineStages(ShaderFormats, PipelineJob, CompileCount, &bInterpolatorRemovalFailed))
2199     Завершает вызов без значения
2205   Если (bInterpolatorRemovalFailed && PipelineJob->StageJobs.Num() > 1)
2208     Вызывает PipelineJob->ForEachSingleShaderJob( [](FShaderCompileJob& StageJob) { // Reset information about used outputs StageJob.Input.bIncludeUsedOutputs = false; StageJob.Input.UsedOutputs.Empty(); // Strip interpolator removal option from input, so our next compilation attempt avoids this optimization for the entire pipeline StageJob.Input.Environment.CompilerFlags.Remove(CFLAG_ForceRemoveUnusedInterpolators); // Reset job output before compiling again but retain errors so they can be reported as warnings ResetShaderCompilerOutputWithRetainedErrors(StageJob.Output); } )
2223     Если (!CompileShaderPipelineStages(ShaderFormats, PipelineJob, CompileCount))
2225       Завершает вызов без значения
2229 Иначе
2231   Если (!CompileShaderPipelineStages(ShaderFormats, PipelineJob, CompileCount))
2233     Завершает вызов без значения
2237 Записывает в PipelineJob->bSucceeded значение true
```

<a id="sym-1521736"></a>

## CompileShaderPipeline::__anoncb1cba4b0802

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2210 · function

```
CompileShaderPipeline::__anoncb1cba4b0802(FShaderCompileJob& StageJob)
```

Лямбда AST · строки 2210–2220

```
2209 Захват лямбды — []
2212 Записывает в StageJob.Input.bIncludeUsedOutputs значение false
2213 Вызывает StageJob.Input.UsedOutputs.Empty()
2216 Вызывает StageJob.Input.Environment.CompilerFlags.Remove(CFLAG_ForceRemoveUnusedInterpolators)
2219 Вызывает ResetShaderCompilerOutputWithRetainedErrors(StageJob.Output)
```

<a id="sym-1521737"></a>

## InternalGetShaderIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2240 · prototype

```
void InternalGetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit,bool AddToIncludeFile,const FName * ShaderPlatformName,bool bPreprocessDependencies)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521768)

<a id="sym-1521738"></a>

## AddShaderSourceFileEntry

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2249 · function

```
void AddShaderSourceFileEntry(TArray<FString> & OutVirtualFilePaths,FString VirtualFilePath,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName)
```

AST · строки 2249–2262

```
2251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddShaderSourceFileEntry)
2253 Вызывает check(CheckVirtualShaderFilePath(VirtualFilePath))
2254 Если (!OutVirtualFilePaths.Contains(VirtualFilePath))
2256   Вызывает OutVirtualFilePaths.Add(VirtualFilePath)
2258   Объявляет — const uint32 DepthLimit = 100;
2259   Объявляет — const bool bPreprocessDependencies = true;
2260   Вызывает InternalGetShaderIncludes(*VirtualFilePath, *VirtualFilePath, OutVirtualFilePaths, ShaderPlatform, DepthLimit, false, ShaderPlatformName, bPreprocessDependencies)
```

<a id="sym-1521739"></a>

## GetAllVirtualShaderSourcePaths

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2269 · function

```
void GetAllVirtualShaderSourcePaths(TArray<FString> & OutVirtualFilePaths,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName)
```

AST · строки 2269–2302

```
2272 Цикл — for( TLinkedList<FVertexFactoryType*>::TIterator FactoryIt(FVertexFactoryType::GetTypeList()); FactoryIt; FactoryIt.Next() )
2274   Объявляет — FVertexFactoryType* VertexFactoryType = *FactoryIt;
2275   Если ( VertexFactoryType )
2277     Объявляет — FString ShaderFilename(VertexFactoryType->GetShaderFilename());
2278     Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, ShaderFilename, ShaderPlatform, ShaderPlatformName)
2279     Если (VertexFactoryType->IncludesFwdShaderFile())
2281       Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, VertexFactoryType->GetShaderFwdFilename(), ShaderPlatform, ShaderPlatformName)
2285 Цикл — for( TLinkedList<FShaderType*>::TIterator ShaderIt(FShaderType::GetTypeList()); ShaderIt; ShaderIt.Next() )
2287   Объявляет — FShaderType* ShaderType = *ShaderIt;
2288   Если (ShaderType)
2290     Объявляет — FString ShaderFilename(ShaderType->GetShaderFilename());
2291     Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, ShaderFilename, ShaderPlatform, ShaderPlatformName)
2298 Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, FString("/Engine/Public/ShaderVersion.ush"), ShaderPlatform, ShaderPlatformName)
2299 Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, FString("/Engine/Private/MaterialTemplate.ush"), ShaderPlatform, ShaderPlatformName)
2300 Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, FString("/Engine/Private/Common.ush"), ShaderPlatform, ShaderPlatformName)
2301 Вызывает AddShaderSourceFileEntry(OutVirtualFilePaths, FString("/Engine/Private/Definitions.usf"), ShaderPlatform, ShaderPlatformName)
```

<a id="sym-1521740"></a>

## VerifyShaderSourceFiles

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2307 · function

```
void VerifyShaderSourceFiles(EShaderPlatform ShaderPlatform)
```

AST · строки 2307–2326

```
2309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerifyShaderSourceFiles)
2311 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2312   Если (!FPlatformProperties::RequiresCookedData() && AllowShaderCompiling())
2315     Объявляет — TArray<FString> VirtualShaderSourcePaths;
2316     Вызывает GetAllVirtualShaderSourcePaths(VirtualShaderSourcePaths, ShaderPlatform)
2317     Объявляет — FScopedSlowTask SlowTask((float)VirtualShaderSourcePaths.Num());
2318     Цикл — for( int32 ShaderFileIdx=0; ShaderFileIdx < VirtualShaderSourcePaths.Num(); ShaderFileIdx++ )
2320       Вызывает SlowTask.EnterProgressFrame(1)
2322       Вызывает LoadShaderSourceFile(*VirtualShaderSourcePaths[ShaderFileIdx], ShaderPlatform, nullptr, nullptr)
```

<a id="sym-1521741"></a>

## LogShaderSourceDirectoryMappings

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2328 · function

```
void LogShaderSourceDirectoryMappings()
```

AST · строки 2328–2334

```
2330 Перебор — for (const auto& Iter : GShaderSourceDirectoryMappings)
2332   Вызывает UE_LOGF(LogShaders, Log, "Shader directory mapping %ls -> %ls", *Iter.Key, *Iter.Value)
```

<a id="sym-1521742"></a>

## GetShaderSourceFilePath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2336 · function

```
FString GetShaderSourceFilePath(const FString & VirtualFilePath,TArray<FShaderCompilerError> * CompileErrors)
```

AST · строки 2336–2381

```
2339 Если (!CheckVirtualShaderFilePath(VirtualFilePath, CompileErrors))
2341   Возвращает FString()
2347 Объявляет — FString RealFilePath;
2350 Объявляет — const TMap<FString, FString>& ShaderSourceDirectoryMappings = GShaderSourceDirectoryMappings;
2351 Объявляет — FString ParentVirtualDirectoryPath = FPaths::GetPath(VirtualFilePath);
2352 Объявляет — FString RelativeVirtualDirectoryPath = FPaths::GetCleanFilename(VirtualFilePath);
2353 Цикл с условием — while (!ParentVirtualDirectoryPath.IsEmpty())
2355   Если (ShaderSourceDirectoryMappings.Contains(ParentVirtualDirectoryPath))
2357     Записывает в RealFilePath значение FPaths::Combine( *ShaderSourceDirectoryMappings.Find(ParentVirtualDirectoryPath), RelativeVirtualDirectoryPath)
2360     Выходит из ближайшего цикла или switch — break;
2363   Записывает в RelativeVirtualDirectoryPath значение FPaths::GetCleanFilename(ParentVirtualDirectoryPath) / RelativeVirtualDirectoryPath
2364   Записывает в ParentVirtualDirectoryPath значение FPaths::GetPath(ParentVirtualDirectoryPath)
2368 Если (RealFilePath.IsEmpty())
2370   Объявляет — FString Error = FString::Printf(TEXT("Can't map virtual shader source path \"%s\"."), *VirtualFilePath);
2371   Обновляет Error операцией += с TEXT("\nDirectory mappings are:")
2372   Перебор — for (const auto& Iter : ShaderSourceDirectoryMappings)
2374     Обновляет Error операцией += с FString::Printf(TEXT("\n  %s -> %s"), *Iter.Key, *Iter.Value)
2377   Вызывает ReportVirtualShaderFilePathError(CompileErrors, Error)
2380 Возвращает RealFilePath
```

<a id="sym-1521743"></a>

## ParseVirtualShaderFilename

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2383 · function

```
FString ParseVirtualShaderFilename(const FString & InFilename)
```

AST · строки 2383–2436

```
2385 Объявляет — FString ShaderDir = FString(FPlatformProcess::ShaderDir());
2386 Вызывает ShaderDir.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
2387 Объявляет — int32 CharIndex = ShaderDir.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, ShaderDir.Len() - 1);
2388 Если (CharIndex != INDEX_NONE)
2390   Вызывает ShaderDir.RightInline(ShaderDir.Len() - CharIndex, EAllowShrinking::No)
2393 Объявляет — FString RelativeFilename = InFilename.Replace(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive);
2395 Если (RelativeFilename.Len() > 0 && RelativeFilename[0] == TEXT('/'))
2397   Вызывает RelativeFilename.RightInline(RelativeFilename.Len() - 1, EAllowShrinking::No)
2399 Записывает в RelativeFilename значение IFileManager::Get().ConvertToRelativePath(*RelativeFilename)
2400 Записывает в CharIndex значение RelativeFilename.Find(ShaderDir)
2401 Если (CharIndex != INDEX_NONE)
2403   Обновляет CharIndex операцией += с ShaderDir.Len()
2404   Если (RelativeFilename.GetCharArray()[CharIndex] == TEXT('/'))
2406     Операция — CharIndex++
2408   Если (RelativeFilename.Contains(TEXT("WorkingDirectory")))
2410     Объявляет — const int32 NumDirsToSkip = 3;
2411     Объявляет — int32 NumDirsSkipped = 0;
2412     Объявляет — int32 NewCharIndex = CharIndex;
2414     Тело цикла — do
2416       Записывает в NewCharIndex значение RelativeFilename.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, CharIndex)
2417       Записывает в CharIndex значение (NewCharIndex == INDEX_NONE) ? CharIndex : NewCharIndex + 1
2414     Условие продолжения — (NewCharIndex != INDEX_NONE && ++NumDirsSkipped < NumDirsToSkip)
2421   Вызывает RelativeFilename.MidInline(CharIndex, RelativeFilename.Len() - CharIndex, EAllowShrinking::No)
2425 Объявляет — FString OutputFilename;
2426 Если (RelativeFilename.Len() > 0 && RelativeFilename[0] != TEXT('/'))
2428   Записывает в OutputFilename значение TEXT("/") + RelativeFilename
2430 Иначе
2432   Записывает в OutputFilename значение RelativeFilename
2434 Вызывает check(CheckVirtualShaderFilePath(OutputFilename))
2435 Возвращает OutputFilename
```

<a id="sym-1521744"></a>

## ReplaceVirtualFilePathForShaderPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2438 · function

```
bool ReplaceVirtualFilePathForShaderPlatform(FString & InOutVirtualFilePath,EShaderPlatform ShaderPlatform)
```

AST · строки 2438–2486

```
2441 Объявляет — const FString PlatformIncludeDirectory( [ShaderPlatform]() { FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_ReadOnly); return GShaderHashCache.GetPlatformIncludeDirectory(ShaderPlatform); }() );
2448 Если (PlatformIncludeDirectory.IsEmpty())
2450   Возвращает false
2453 Операция — struct FEntry { const TCHAR* Prefix; const TCHAR* Visibility; }
2458 Объявляет — const FEntry VirtualPlatformPrefixes[] = { {TEXT("/Platform/Private/"), TEXT("Private")}, {TEXT("/Platform/Public/"), TEXT("Public")} };
2464 Перебор — for (const FEntry& Entry : VirtualPlatformPrefixes)
2466   Если (InOutVirtualFilePath.StartsWith(Entry.Prefix))
2469     Объявляет — FString CandidatePath = FString::Printf(TEXT("/Platform%s"), *PlatformIncludeDirectory);
2470     Вызывает CandidatePath.RemoveFromEnd(TEXT("/"))
2473     Если (GShaderSourceDirectoryMappings.Contains(CandidatePath))
2475       Записывает в InOutVirtualFilePath значение FString::Printf(TEXT("/Platform%s%s/%s"), *PlatformIncludeDirectory, // This already contains leading and trailing slash Entry.Visibility, *InOutVirtualFilePath.RightChop(FCString::Strlen(Entry.Prefix)))
2480       Возвращает true
2485 Возвращает false
```

<a id="sym-1521745"></a>

## ReplaceVirtualFilePathForShaderPlatform::__anoncb1cba4b0902

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2442 · function

```
ReplaceVirtualFilePathForShaderPlatform::__anoncb1cba4b0902()
```

Лямбда AST · строки 2442–2445

```
2441 Захват лямбды — [ShaderPlatform]
2443 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_ReadOnly);
2444 Возвращает GShaderHashCache.GetPlatformIncludeDirectory(ShaderPlatform)
```

<a id="sym-1521746"></a>

## ReplaceVirtualFilePathForShaderAutogen

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2488 · function

```
bool ReplaceVirtualFilePathForShaderAutogen(FString & InOutVirtualFilePath,EShaderPlatform ShaderPlatform,const FName * InShaderPlatformName)
```

AST · строки 2488–2519

```
2490 Объявляет — const FStringView ShaderAutogenStem = TEXTVIEW("/Engine/Generated/ShaderAutogen/");
2494 Если (!FCString::Strnicmp(*InOutVirtualFilePath, ShaderAutogenStem.GetData(), ShaderAutogenStem.Len()))
2496   Вызывает check(FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) || InShaderPlatformName != nullptr)
2497   Объявляет — FName ShaderPlatformName = FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform) ? FDataDrivenShaderPlatformInfo::GetName(ShaderPlatform) : *InShaderPlatformName;
2498   Объявляет — TStringBuilder<1024> OutputShaderName;
2501   Вызывает OutputShaderName.Append(TEXTVIEW("/ShaderAutogen/"))
2505   Объявляет — FString PlatformNameString = ShaderPlatformName.ToString();
2506   Вызывает OutputShaderName.Append(*PlatformNameString, PlatformNameString.Len())
2508   Вызывает OutputShaderName.AppendChar(TEXT('/'))
2511   Объявляет — const TCHAR* RelativeShaderName = *InOutVirtualFilePath + ShaderAutogenStem.Len();
2512   Вызывает OutputShaderName.Append(RelativeShaderName, InOutVirtualFilePath.Len() - ShaderAutogenStem.Len())
2514   Записывает в InOutVirtualFilePath значение OutputShaderName
2515   Возвращает true
2518 Возвращает false
```

<a id="sym-1521747"></a>

## FixupShaderFilePath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2521 · function

```
void FixupShaderFilePath(FString & VirtualFilePath,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName)
```

AST · строки 2521–2528

```
2524 Вызывает ReplaceVirtualFilePathForShaderPlatform(VirtualFilePath, ShaderPlatform)
2527 Вызывает ReplaceVirtualFilePathForShaderAutogen(VirtualFilePath, ShaderPlatform, ShaderPlatformName)
```

<a id="sym-1521748"></a>

## IsEndOfLine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2530 · function

```
bool IsEndOfLine(TCHAR C)
```

AST · строки 2530–2533

```
2532 Возвращает C == TEXT('\r') || C == TEXT('\n')
```

<a id="sym-1521749"></a>

## CommentStripNeedsHandling

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2535 · function

```
bool CommentStripNeedsHandling(TCHAR C)
```

AST · строки 2535–2538

```
2537 Возвращает IsEndOfLine(C) || C == TEXT('/') || C == 0
```

<a id="sym-1521750"></a>

## NewlineCharCount

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2540 · function

```
int NewlineCharCount(TCHAR First,TCHAR Second)
```

AST · строки 2540–2543

```
2542 Возвращает ((First + Second) == TEXT('\r') + TEXT('\n')) ? 2 : 1
```

<a id="sym-1521751"></a>

## ShaderConvertAndStripComments

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2548 · function

```
void ShaderConvertAndStripComments(const FString & ShaderSource,TArray<ANSICHAR> & OutStripped,EConvertAndStripFlags Flags)
```

AST с фрагментами · строки 2548–2794

```
2550 Объявляет — bool bSkipSimdPadding = EnumHasAnyFlags(Flags, EConvertAndStripFlags::NoSimdPadding);
2552 Объявляет — const uint8 NullCharCount = bSkipSimdPadding ? 1 : 16;
2557 Объявляет — int32 BufferSize = ShaderSource.Len() + NullCharCount;
2558 Вызывает OutStripped.SetNumUninitialized(BufferSize)
2560 Объявляет — ANSICHAR* CurrentOut = OutStripped.GetData();
2562 Объявляет — const TCHAR* const Start = ShaderSource.GetCharArray().GetData();
2563 Объявляет — const TCHAR* const End = Start + ShaderSource.Len();
2566 Вызывает check(*End == TEXT('\0'))
2568 Объявляет — const TCHAR* Current = Start;
2570 Ветка препроцессора — #if PLATFORM_ALWAYS_HAS_SSE4_2
2571   Объявляет — __m128i CharCR = _mm_set1_epi8('\r');
2572   Объявляет — __m128i CharLF = _mm_set1_epi8('\n');
2573   Объявляет — __m128i CharSlash = _mm_set1_epi8('/');
2574   Объявляет — __m128i CharStar = _mm_set1_epi8('*');
2577   Объявляет — const TCHAR* EndSse = End - 16;
2578   Цикл — for (; Current < EndSse; )
2580     Объявляет — __m128i First8 = _mm_loadu_si128((const __m128i*)Current);
2581     Объявляет — __m128i Second8 = _mm_loadu_si128((const __m128i*)(Current + 8));
2582     Объявляет — __m128i CurrentWord = _mm_packus_epi16(First8, Second8);
2584     Объявляет — int32 CRMask = _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharCR));
2585     Объявляет — int32 SlashMask = _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharSlash));
2586     Объявляет — int32 StarMask = _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharStar));
2589     Если (CRMask)
2593       Если ((CRMask & 1) && (Current > Start) && *(Current - 1) == '\n')
2595         Операция — Current--
2596         Операция — CurrentOut--
2598       Выходит из ближайшего цикла или switch — break;
2602     Вызывает _mm_storeu_si128((__m128i*)CurrentOut, CurrentWord)
2606     Объявляет — int32 CommentStartMask = SlashMask & ((SlashMask | StarMask) >> 1);
2607     Если (!CommentStartMask)
2610       Обновляет CurrentOut операцией += с 15
2611       Обновляет Current операцией += с 15
2612       Переходит к следующей итерации — continue;
2616     Объявляет — int32 CommentOffset = _tzcnt_u32(CommentStartMask);
2617     Обновляет Current операцией += с CommentOffset + 2
2618     Обновляет CurrentOut операцией += с CommentOffset
2620     Если (*(Current - 1) == '/')
2623       Объявляет — bool bFoundNewline = false;
2625       Цикл — for (; Current < EndSse;)
2627         Записывает в First8 значение _mm_loadu_si128((const __m128i*)Current)
2628         Записывает в Second8 значение _mm_loadu_si128((const __m128i*)(Current + 8))
2629         Записывает в CurrentWord значение _mm_packus_epi16(First8, Second8)
2631         Записывает в CRMask значение _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharCR))
2632         Объявляет — int32 LFMask = _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharLF));
2633         Объявляет — int32 EitherMask = CRMask | LFMask;
2634         Если (EitherMask)
2636           Объявляет — int32 NewlineOffset = _tzcnt_u32(EitherMask);
2637           Обновляет Current операцией += с NewlineOffset
2638           Записывает в bFoundNewline значение true
2639           Выходит из ближайшего цикла или switch — break;
2641         Иначе
2643           Обновляет Current операцией += с 16
2647       Если (!bFoundNewline)
2650         Переходит к метке — goto SingleLineCommentParse;
2652       Если (CRMask)
2656         Выходит из ближайшего цикла или switch — break;
2659     Иначе
2662       Объявляет — bool bFoundEnd = false;
2664       Цикл — for (; Current < EndSse;)
2666         Записывает в First8 значение _mm_loadu_si128((const __m128i*)Current)
2667         Записывает в Second8 значение _mm_loadu_si128((const __m128i*)(Current + 8))
2668         Записывает в CurrentWord значение _mm_packus_epi16(First8, Second8)
2671         Записывает в CRMask значение _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharCR))
2672         Если (CRMask)
2675           Если ((CRMask & 1) && (Current > Start) && *(Current - 1) == '\n')
2677             Операция — Current--
2678             Операция — CurrentOut--
2680           Переходит к метке — goto MultiLineCommentParse;
2683         Записывает в StarMask значение _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharStar))
2684         Записывает в SlashMask значение _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharSlash))
2685         Объявляет — int32 LFMask = _mm_movemask_epi8(_mm_cmpeq_epi8(CurrentWord, CharLF));
2687         Объявляет — int32 CommentEndMask = StarMask & (SlashMask >> 1);
2688         Если (CommentEndMask)
2691           Объявляет — int32 CommentEndOffset = _tzcnt_u32(CommentEndMask);
2692           Обновляет LFMask операцией &= с (0xffff >> (16 - CommentEndOffset))
2693           Если (LFMask)
2695             Вызывает _mm_storeu_si128((__m128i*)CurrentOut, CharLF)
2696             Обновляет CurrentOut операцией += с _mm_popcnt_u32(LFMask)
2698           Обновляет Current операцией += с CommentEndOffset + 2
2699           Записывает в bFoundEnd значение true
2700           Выходит из ближайшего цикла или switch — break;
2702         Иначе
2705           Обновляет LFMask операцией &= с 0x7fff
2706           Если (LFMask)
2708             Вызывает _mm_storeu_si128((__m128i*)CurrentOut, CharLF)
2709             Обновляет CurrentOut операцией += с _mm_popcnt_u32(LFMask)
2711           Обновляет Current операцией += с 15
2715       Если (!bFoundEnd)
2718         Переходит к метке — goto MultiLineCommentParse;
2724 Цикл — for (; Current < End;)
2727   Вызывает check(CurrentOut < (OutStripped.GetData() + BufferSize))
2729   Цикл с условием — while (!CommentStripNeedsHandling(*Current))
2734     Записывает в *CurrentOut++ значение (ANSICHAR)(*Current++)
2737   Если (IsEndOfLine(*Current))
2739     Записывает в *CurrentOut++ значение '\n'
2740     Обновляет Current операцией += с NewlineCharCount(Current[0], Current[1])
2742   Иначе
2742     Если (Current[0] == '/')
2744       Если (Current[1] == '/')
2746         Ветка препроцессора — #if PLATFORM_ALWAYS_HAS_SSE4_2
2747           Операция — SingleLineCommentParse:
2749         Цикл с условием — while (!IsEndOfLine(*Current) && Current < End)
2751           Операция — ++Current
2754       Иначе
2754         Если (Current[1] == '*')
2756           Обновляет Current операцией += с 2
2757           Цикл с условием — while (Current < End)
2759             Ветка препроцессора — #if PLATFORM_ALWAYS_HAS_SSE4_2
2760               Операция — MultiLineCommentParse:
2762             Если (Current[0] == '*' && Current[1] == '/')
2764               Обновляет Current операцией += с 2
2765               Выходит из ближайшего цикла или switch — break;
2767             Иначе
2767               Если (IsEndOfLine(*Current))
2769                 Записывает в *CurrentOut++ значение '\n'
2770                 Обновляет Current операцией += с NewlineCharCount(Current[0], Current[1])
2772               Иначе
2774                 Операция — ++Current
2778         Иначе
2780           Записывает в *CurrentOut++ значение (ANSICHAR)(*Current++)
2786 Вызывает check(CurrentOut + NullCharCount <= (OutStripped.GetData() + BufferSize))
2787 Цикл — for (int32 TerminateAndPadIndex = 0; TerminateAndPadIndex < NullCharCount; TerminateAndPadIndex++)
2789   Записывает в *CurrentOut++ значение 0
2793 Вызывает OutStripped.SetNum(CurrentOut - OutStripped.GetData(), EAllowShrinking::No)
```

<a id="sym-1521752"></a>

## LoadCachedShaderSourceFile

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2796 · function

```
bool LoadCachedShaderSourceFile(const TCHAR * InVirtualFilePath,EShaderPlatform ShaderPlatform,FShaderSharedStringPtr * OutFileContents,TArray<FShaderCompilerError> * OutCompileErrors,const FName * ShaderPlatformName,FShaderSharedAnsiStringPtr * OutStrippedContents)
```

AST с фрагментами · строки 2796–2864

```
2798 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2800   Если (FPlatformProperties::RequiresCookedData())
2802     Возвращает false
2805   Объявляет — bool bResult = false;
2807   Вложенное определение — STAT(double ShaderFileLoadingTime = 0);
2858   Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_LoadingShaderFiles,(float)ShaderFileLoadingTime)
2860   Возвращает bResult
2861   Ветка препроцессора — #else
2862     Возвращает false
```

<a id="sym-1521753"></a>

## LoadCachedShaderSourceFile::__anoncb1cba4b0a02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2817 · function

```
LoadCachedShaderSourceFile::__anoncb1cba4b0a02(FShaderFileCacheEntry& CachedFile)
```

Лямбда AST · строки 2817–2839

```
2816 Захват лямбды — [&VirtualFilePath, OutCompileErrors]
2818 Объявляет — FString ShaderFilePath = GetShaderSourceFilePath(VirtualFilePath, OutCompileErrors);
2820 Если (!ShaderFilePath.IsEmpty())
2822   Объявляет — FShaderSharedStringPtr SourceFile = MakeShared<FString>();
2825   Если (FFileHelper::LoadFileToString(*SourceFile, *ShaderFilePath, FFileHelper::EHashOptions::EnableVerify | FFileHelper::EHashOptions::ErrorMissingHash))
2827     Записывает в CachedFile.Source значение MoveTemp(SourceFile)
2829     Объявляет — TArray<ANSICHAR>* StrippedSource = new TArray<ANSICHAR>;
2830     Вызывает ShaderConvertAndStripComments(*CachedFile.Source, *StrippedSource)
2831     Записывает в CachedFile.StrippedSource значение MakeShareable(StrippedSource)
2833     Возвращает true
2838 Возвращает FMissingShaderFileCacheGuard::IsEnabled()
```

<a id="sym-1521754"></a>

## LoadCachedShaderSourceFile::__anoncb1cba4b0b02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2841 · function

```
LoadCachedShaderSourceFile::__anoncb1cba4b0b02(const FShaderFileCacheEntry& CachedFile)
```

Лямбда AST · строки 2841–2854

```
2840 Захват лямбды — [&bResult, OutFileContents, OutStrippedContents]
2842 Если (CachedFile.Source.IsValid())
2844   Если (OutFileContents)
2846     Записывает в *OutFileContents значение CachedFile.Source
2848   Если (OutStrippedContents)
2850     Записывает в *OutStrippedContents значение CachedFile.StrippedSource
2852   Записывает в bResult значение true
```

<a id="sym-1521755"></a>

## LoadShaderSourceFile

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2866 · function

```
bool LoadShaderSourceFile(const TCHAR * InVirtualFilePath,EShaderPlatform ShaderPlatform,FString * OutFileContents,TArray<FShaderCompilerError> * OutCompileErrors,const FName * ShaderPlatformName,FShaderSharedAnsiStringPtr * OutStrippedContents)
```

AST · строки 2866–2883

```
2868 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2869   Объявляет — FShaderSharedStringPtr LocalFileContents;
2870   Объявляет — FShaderSharedStringPtr* pFileContents = OutFileContents ? &LocalFileContents : nullptr;
2872   Объявляет — const bool bResult = LoadCachedShaderSourceFile(InVirtualFilePath, ShaderPlatform, pFileContents, OutCompileErrors, ShaderPlatformName, OutStrippedContents);
2874   Если (OutFileContents && LocalFileContents.IsValid())
2876     Записывает в *OutFileContents значение *LocalFileContents
2879   Возвращает bResult
2880   Ветка препроцессора — #else
2881     Возвращает false
```

<a id="sym-1521756"></a>

## FormatErrorCantFindSourceFile

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2885 · function

```
FString FormatErrorCantFindSourceFile(const TCHAR * VirtualFilePath)
```

AST · строки 2885–2888

```
2887 Возвращает FString::Printf(TEXT("Couldn't find source file of virtual shader path \'%s\'"), VirtualFilePath)
```

<a id="sym-1521757"></a>

## LoadShaderSourceFileChecked

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2890 · function

```
void LoadShaderSourceFileChecked(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString & OutFileContents,const FName * ShaderPlatformName)
```

AST · строки 2890–2896

```
2892 Если (!LoadShaderSourceFile(VirtualFilePath, ShaderPlatform, &OutFileContents, nullptr, ShaderPlatformName))
2894   Вызывает UE_LOGF(LogShaders, Fatal, "%ls", *FormatErrorCantFindSourceFile(VirtualFilePath))
```

<a id="sym-1521758"></a>

## SkipToCharOnCurrentLine

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2901 · function

```
const TCHAR * SkipToCharOnCurrentLine(const TCHAR * InStr,TCHAR TargetChar)
```

AST · строки 2901–2916

```
2903 Объявляет — const TCHAR* Str = InStr;
2904 Если (Str)
2906   Цикл с условием — while (*Str && *Str != TargetChar && *Str != TEXT('\n'))
2908     Операция — ++Str
2910   Если (*Str != TargetChar)
2912     Записывает в Str значение NULL
2915 Возвращает Str
```

<a id="sym-1521759"></a>

## FindFirstInclude

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2922 · function

```
const TCHAR * FindFirstInclude(const TCHAR * Text)
```

AST · строки 2922–2949

```
2924 Объявляет — const TCHAR *IncludeToken = TEXT("include");
2925 Объявляет — const uint32 IncludeTokenLength = FCString::Strlen(IncludeToken);
2926 Объявляет — const TCHAR* PreprocessorDirectiveStart = FCString::Strstr(Text, TEXT("#"));
2927 Цикл с условием — while (PreprocessorDirectiveStart)
2930   Объявляет — const TCHAR* ParseHead = PreprocessorDirectiveStart + 1;
2931   Цикл с условием — while (*ParseHead == TEXT(' ') || *ParseHead == TEXT('\t'))
2933     Операция — ++ParseHead
2936   Если (FCString::Strnicmp(ParseHead, IncludeToken, IncludeTokenLength) == 0)
2938     Обновляет ParseHead операцией += с IncludeTokenLength
2941   Если (*ParseHead == TEXT(' ') || *ParseHead == TEXT('\t'))
2943     Возвращает PreprocessorDirectiveStart
2946   Записывает в PreprocessorDirectiveStart значение *PreprocessorDirectiveStart ? FCString::Strstr(PreprocessorDirectiveStart + 1, TEXT("#")) : nullptr
2948 Возвращает nullptr
```

<a id="sym-1521760"></a>

## StringCopyToAnsiCharArray

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2951 · function

```
void StringCopyToAnsiCharArray(const TCHAR * Text,int32 TextLen,TArray<ANSICHAR> & Out)
```

AST · строки 2951–2960

```
2953 Вызывает Out.SetNumUninitialized(TextLen + 1)
2954 Объявляет — ANSICHAR* OutData = Out.GetData();
2955 Цикл — for (int32 CharIndex = 0; CharIndex < TextLen; CharIndex++, OutData++, Text++)
2957   Записывает в *OutData значение (ANSICHAR)*Text
2959 Записывает в *OutData значение 0
```

<a id="sym-1521761"></a>

## ShaderPreprocessDependenciesBegin

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2963 · function

```
TUniquePtr<FShaderPreprocessDependencies> ShaderPreprocessDependenciesBegin(const TCHAR * VirtualFilePath)
```

AST · строки 2963–2972

```
2965 Объявляет — TUniquePtr<FShaderPreprocessDependencies> PreprocessDependencies = MakeUnique<FShaderPreprocessDependencies>();
2967 Вызывает PreprocessDependencies->Dependencies.AddDefaulted()
2968 Вызывает StringCopyToAnsiCharArray(VirtualFilePath, FCString::Strlen(VirtualFilePath), PreprocessDependencies->Dependencies[0].ResultPath)
2969 Записывает в PreprocessDependencies->Dependencies[0].ResultPathHash значение FCrc::Strihash_DEPRECATED(VirtualFilePath)
2971 Возвращает PreprocessDependencies
```

<a id="sym-1521762"></a>

## ShaderPreprocessDependenciesEnd

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2975 · function

```
void ShaderPreprocessDependenciesEnd(const TCHAR * VirtualFilePath,TUniquePtr<FShaderPreprocessDependencies> PreprocessDependencies,EShaderPlatform Platform)
```

AST · строки 2975–2988

```
2977 Вызывает GShaderFileCache.FindAndApply( VirtualFilePath, [&PreprocessDependencies](FShaderFileCacheEntry& CachedFile) { // Another thread could have finished the job... If not, set the dependencies. if (!CachedFile.Dependencies.IsValid()) { CachedFile.Dependencies = MakeShareable(PreprocessDependencies.Release()); } } )
```

<a id="sym-1521763"></a>

## ShaderPreprocessDependenciesEnd::__anoncb1cba4b0c02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2980 · function

```
ShaderPreprocessDependenciesEnd::__anoncb1cba4b0c02(FShaderFileCacheEntry& CachedFile)
```

Лямбда AST · строки 2980–2986

```
2979 Захват лямбды — [&PreprocessDependencies]
2982 Если (!CachedFile.Dependencies.IsValid())
2984   Записывает в CachedFile.Dependencies значение MakeShareable(PreprocessDependencies.Release())
```

<a id="sym-1521764"></a>

## AddPreprocessDependency

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 2990 · function

```
void AddPreprocessDependency(FShaderPreprocessDependencies & Dependencies,const FShaderPreprocessDependency & Dependency)
```

AST · строки 2990–3034

```
2992 Вызывает check(Dependency.StrippedSource.IsValid())
2995 Цикл — for (uint32 HashIndex = Dependencies.BySource.First(GetTypeHash(Dependency.PathInSourceHash)); Dependencies.BySource.IsValid(HashIndex); HashIndex = Dependencies.BySource.Next(HashIndex))
2997   Объявляет — FShaderPreprocessDependency& TestDependency = Dependencies.Dependencies[HashIndex];
3000   Если (TestDependency.EqualsPathInSource(Dependency.PathInSource.GetData(), Dependency.PathInSource.Num() - 1, Dependency.PathInSourceHash, Dependency.ParentPath.GetData()))
3003     Вызывает check(!FCStringAnsi::Stricmp(TestDependency.ResultPath.GetData(), Dependency.ResultPath.GetData()))
3004     Завершает вызов без значения
3009 Объявляет — int32 AddedIndex = Dependencies.Dependencies.Add(Dependency);
3010 Вызывает Dependencies.BySource.Add(GetTypeHash(Dependency.PathInSourceHash), (uint32)AddedIndex)
3013 Объявляет — uint32 ExistingResultIndex;
3014 Цикл — for (ExistingResultIndex = Dependencies.ByResult.First(Dependency.ResultPathHash); Dependencies.ByResult.IsValid(ExistingResultIndex); ExistingResultIndex = Dependencies.ByResult.Next(ExistingResultIndex))
3016   Объявляет — FShaderPreprocessDependency& TestDependency = Dependencies.Dependencies[ExistingResultIndex];
3017   Если (TestDependency.EqualsResultPath(Dependency.ResultPath.GetData(), Dependency.ResultPathHash))
3019     Выходит из ближайшего цикла или switch — break;
3023 Если (Dependencies.ByResult.IsValid(ExistingResultIndex))
3026   Записывает в Dependencies.Dependencies[AddedIndex].ResultPathUniqueIndex значение ExistingResultIndex
3028 Иначе
3031   Записывает в Dependencies.Dependencies[AddedIndex].ResultPathUniqueIndex значение (uint32)AddedIndex
3032   Вызывает Dependencies.ByResult.Add(Dependency.ResultPathHash, (uint32)AddedIndex)
```

<a id="sym-1521765"></a>

## InternalGetShaderIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3039 · function

```
void InternalGetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,FStringView FileContents,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit,bool AddToIncludeFile,const FName * ShaderPlatformName,FShaderPreprocessDependencies * OutDependencies)
```

AST · строки 3039–3215

```
3042 Если (FileContents.Len() > 0)
3044   Если (AddToIncludeFile)
3046     Вызывает IncludeVirtualFilePaths.Add(VirtualFilePath)
3050   Объявляет — const TCHAR* IncludeBegin = FindFirstInclude(GetData(FileContents));
3052   Объявляет — uint32 SearchCount = 0;
3053   Объявляет — const uint32 MaxSearchCount = 200;
3055   Цикл с условием — while (IncludeBegin != NULL && SearchCount < MaxSearchCount && DepthLimit > 0)
3058     Объявляет — const TCHAR* IncludeFilenameBegin = SkipToCharOnCurrentLine(IncludeBegin, TEXT('\"'));
3060     Если (IncludeFilenameBegin)
3063       Объявляет — const TCHAR* IncludeFilenameEnd = SkipToCharOnCurrentLine(IncludeFilenameBegin + 1, TEXT('\"'));
3065       Если (IncludeFilenameEnd)
3068         Объявляет — FString ExtractedIncludeFilename = FString::ConstructFromPtrSize(IncludeFilenameBegin + 1, (int32)(IncludeFilenameEnd - IncludeFilenameBegin - 1));
3071         Если (!ExtractedIncludeFilename.StartsWith(TEXT("/")))
3073           Записывает в ExtractedIncludeFilename значение FPaths::GetPath(VirtualFilePath) / ExtractedIncludeFilename
3076           Вызывает FPaths::CollapseRelativeDirectories(ExtractedIncludeFilename)
3080         Объявляет — const TCHAR* MaterialTemplateName = TEXT("/Engine/Private/MaterialTemplate.ush");
3081         Объявляет — const TCHAR* MaterialGeneratedName = TEXT("/Engine/Generated/Material.ush");
3083         Объявляет — bool bIsMaterialTemplate = false;
3084         Если (ExtractedIncludeFilename == MaterialGeneratedName)
3086           Записывает в ExtractedIncludeFilename значение MaterialTemplateName
3087           Записывает в bIsMaterialTemplate значение true
3090         Объявляет — bool bIsPlatformFile = ReplaceVirtualFilePathForShaderPlatform(ExtractedIncludeFilename, ShaderPlatform);
3093         Обновляет bIsPlatformFile операцией |= с ReplaceVirtualFilePathForShaderAutogen(ExtractedIncludeFilename, ShaderPlatform, ShaderPlatformName)
3096         Объявляет — bool bIgnoreInclude = ExtractedIncludeFilename.StartsWith(TEXT("/Engine/Generated/"));
3099         Обновляет bIgnoreInclude операцией |= с !CheckVirtualShaderFilePath(ExtractedIncludeFilename)
3103         Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_ReadOnly);
3104         Записывает в bIgnoreInclude значение bIgnoreInclude || GShaderHashCache.ShouldIgnoreInclude(ExtractedIncludeFilename, ShaderPlatform)
3107         Обновляет bIsPlatformFile операцией |= с FShaderHashCache::IsPlatformInclude(ExtractedIncludeFilename)
3110         Если (!bIgnoreInclude)
3112           Объявляет — int32 SeenFilenameIndex = IncludeVirtualFilePaths.Find(ExtractedIncludeFilename);
3113           Если (SeenFilenameIndex == INDEX_NONE)
3116             Объявляет — TUniquePtr<FShaderPreprocessDependencies> ExtractedIncludeDependencies;
3117             Если (OutDependencies && !bIsPlatformFile)
3119               Записывает в ExtractedIncludeDependencies значение ShaderPreprocessDependenciesBegin(*ExtractedIncludeFilename)
3123             Объявляет — FShaderSharedStringPtr IncludedFileContents;
3124             Вызывает LoadCachedShaderSourceFile(*ExtractedIncludeFilename, ShaderPlatform, &IncludedFileContents, nullptr, ShaderPlatformName, ExtractedIncludeDependencies ? &ExtractedIncludeDependencies->Dependencies[0].StrippedSource : nullptr)
3127             Если (IncludedFileContents.IsValid())
3129               Вызывает InternalGetShaderIncludes(EntryPointVirtualFilePath, *ExtractedIncludeFilename, *IncludedFileContents, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit - 1, true, ShaderPlatformName, ExtractedIncludeDependencies.Get())
3132             Если (ExtractedIncludeDependencies)
3135               Если (ExtractedIncludeDependencies->Dependencies[0].StrippedSource.IsValid())
3137                 Вызывает ShaderPreprocessDependenciesEnd(*ExtractedIncludeFilename, MoveTemp(ExtractedIncludeDependencies), ShaderPlatform)
3142           Если (OutDependencies)
3145             Если (!bIsPlatformFile)
3148               Объявляет — FShaderSharedAnsiStringPtr StrippedContents;
3149               Если (!bIsMaterialTemplate && LoadShaderSourceFile(*ExtractedIncludeFilename, ShaderPlatform, nullptr, nullptr, nullptr, &StrippedContents))
3152                 Объявляет — FShaderPreprocessDependency Dependency;
3153                 Записывает в Dependency.StrippedSource значение StrippedContents
3157                 Объявляет — const TCHAR* ParentNonTemplate = VirtualFilePath == MaterialTemplateName ? MaterialGeneratedName : VirtualFilePath;
3162                 Объявляет — const FString& ResultPath = SeenFilenameIndex == INDEX_NONE ? ExtractedIncludeFilename : IncludeVirtualFilePaths[SeenFilenameIndex];
3164                 Вызывает StringCopyToAnsiCharArray(IncludeFilenameBegin + 1, (int32)(IncludeFilenameEnd - IncludeFilenameBegin - 1), Dependency.PathInSource)
3165                 Вызывает StringCopyToAnsiCharArray(ParentNonTemplate, FCString::Strlen(ParentNonTemplate), Dependency.ParentPath)
3166                 Вызывает StringCopyToAnsiCharArray(*ResultPath, ResultPath.Len(), Dependency.ResultPath)
3167                 Записывает в Dependency.ResultPathHash значение GetTypeHash(ResultPath)
3171                 Записывает в Dependency.PathInSourceHash значение FXxHash64::HashBuffer(Dependency.PathInSource.GetData(), Dependency.PathInSource.Num() - 1)
3173                 Вызывает AddPreprocessDependency(*OutDependencies, Dependency)
3177               Объявляет — FShaderPreprocessDependenciesShared ChildDependenciesShared;
3178               Если (GetShaderPreprocessDependencies(*ExtractedIncludeFilename, ShaderPlatform, ChildDependenciesShared))
3180                 Объявляет — const FShaderPreprocessDependencies& ChildDependencies = *ChildDependenciesShared;
3183                 Цикл — for (int32 DependencyIndex = 1; DependencyIndex < ChildDependencies.Dependencies.Num(); DependencyIndex++)
3185                   Вызывает AddPreprocessDependency(*OutDependencies, ChildDependencies.Dependencies[DependencyIndex])
3196     Записывает в IncludeBegin значение SkipToCharOnCurrentLine(IncludeBegin, TEXT('\n'))
3199     Если (IncludeBegin && *IncludeBegin != 0)
3201       Записывает в IncludeBegin значение FindFirstInclude(IncludeBegin + 1)
3203     Операция — SearchCount++
3206   Если (SearchCount == MaxSearchCount || DepthLimit == 0)
3208     Вызывает UE_LOGF(LogShaders, Warning, "GetShaderIncludes parsing terminated early to avoid infinite looping!\n Entrypoint \'%ls\' CurrentInclude \'%ls\' SearchCount %u Depth %u", EntryPointVirtualFilePath, VirtualFilePath, SearchCount, DepthLimit)
```

<a id="sym-1521766"></a>

## GetShaderPreprocessDependencies

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3217 · function

```
bool GetShaderPreprocessDependencies(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FShaderPreprocessDependenciesShared & OutDependencies)
```

AST · строки 3217–3231

```
3219 Объявляет — bool bResult = false;
3220 Вызывает GShaderFileCache.FindAndApply(VirtualFilePath, [&bResult, &OutDependencies](const FShaderFileCacheEntry& CachedFile) { if (CachedFile.Dependencies.IsValid()) { OutDependencies = CachedFile.Dependencies; bResult = true; } } )
3230 Возвращает bResult
```

<a id="sym-1521767"></a>

## GetShaderPreprocessDependencies::__anoncb1cba4b0d02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3222 · function

```
GetShaderPreprocessDependencies::__anoncb1cba4b0d02(const FShaderFileCacheEntry& CachedFile)
```

Лямбда AST · строки 3222–3228

```
3221 Захват лямбды — [&bResult, &OutDependencies]
3223 Если (CachedFile.Dependencies.IsValid())
3225   Записывает в OutDependencies значение CachedFile.Dependencies
3226   Записывает в bResult значение true
```

<a id="sym-1521768"></a>

## InternalGetShaderIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3236 · function

```
void InternalGetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit,bool AddToIncludeFile,const FName * ShaderPlatformName,bool bPreprocessDependencies)
```

AST · строки 3236–3265

```
3238 Объявляет — TUniquePtr<FShaderPreprocessDependencies> PreprocessDependencies;
3239 Если (bPreprocessDependencies)
3243   Объявляет — FShaderPreprocessDependenciesShared OutDependenciesIgnored;
3244   Если (!GetShaderPreprocessDependencies(VirtualFilePath, ShaderPlatform, OutDependenciesIgnored))
3247     Записывает в PreprocessDependencies значение ShaderPreprocessDependenciesBegin(VirtualFilePath)
3252 Объявляет — FShaderSharedStringPtr FileContents;
3253 Вызывает LoadCachedShaderSourceFile(VirtualFilePath, ShaderPlatform, &FileContents, nullptr, ShaderPlatformName, PreprocessDependencies ? &PreprocessDependencies->Dependencies[0].StrippedSource : nullptr)
3255 Если (FileContents.IsValid())
3257   Вызывает InternalGetShaderIncludes(EntryPointVirtualFilePath, VirtualFilePath, *FileContents, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit, AddToIncludeFile, ShaderPlatformName, PreprocessDependencies.Get())
3260 Если (PreprocessDependencies)
3263   Вызывает ShaderPreprocessDependenciesEnd(VirtualFilePath, MoveTemp(PreprocessDependencies), ShaderPlatform)
```

<a id="sym-1521769"></a>

## GetShaderIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3267 · function

```
void GetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit,const FName * ShaderPlatformName)
```

Передаёт управление InternalGetShaderIncludes с аргументами EntryPointVirtualFilePath, VirtualFilePath, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit, false, ShaderPlatformName, false. Сам вызов записан как отдельная инструкция.

AST · строки 3267–3270

```
3269 Вызывает InternalGetShaderIncludes(EntryPointVirtualFilePath, VirtualFilePath, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit, false, ShaderPlatformName, false)
```

<a id="sym-1521770"></a>

## GetShaderIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3272 · function

```
void GetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,const FString & FileContents,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit,const FName * ShaderPlatformName)
```

Передаёт управление InternalGetShaderIncludes с аргументами EntryPointVirtualFilePath, VirtualFilePath, FileContents, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit, false, ShaderPlatformName, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 3272–3275

```
3274 Вызывает InternalGetShaderIncludes(EntryPointVirtualFilePath, VirtualFilePath, FileContents, IncludeVirtualFilePaths, ShaderPlatform, DepthLimit, false, ShaderPlatformName, nullptr)
```

<a id="sym-1521771"></a>

## HashShaderFileWithIncludes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3277 · function

```
void HashShaderFileWithIncludes(FArchive & HashingArchive,const TCHAR * VirtualFilePath,const FString & FileContents,EShaderPlatform ShaderPlatform,bool bOnlyHashIncludedFiles)
```

AST · строки 3277–3280

```
3278 Пустое тело функции.
```

<a id="sym-1521772"></a>

## TryUpdateSingleShaderFilehash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3282 · function

```
bool TryUpdateSingleShaderFilehash(FSHA1 & InOutHashState,const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString * OutErrorMessage)
```

AST · строки 3282–3335

```
3286 Объявляет — TArray<FString> IncludeVirtualFilePaths;
3287 Вызывает GetShaderIncludes(VirtualFilePath, VirtualFilePath, IncludeVirtualFilePaths, ShaderPlatform)
3288 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3289   Если ( UE_LOG_ACTIVE(LogShaders, Verbose) )
3291     Вызывает UE_LOGF(LogShaders, Verbose, "Generating hash of file %ls, ", VirtualFilePath)
3294 Цикл — for (int32 IncludeIndex = 0; IncludeIndex < IncludeVirtualFilePaths.Num(); IncludeIndex++)
3297   Объявляет — FShaderSharedStringPtr IncludeFileContents;
3298   Если (!LoadCachedShaderSourceFile(*IncludeVirtualFilePaths[IncludeIndex], ShaderPlatform, &IncludeFileContents, nullptr))
3300     Если (OutErrorMessage)
3302       Записывает в *OutErrorMessage значение FormatErrorCantFindSourceFile(*IncludeVirtualFilePaths[IncludeIndex])
3304     Возвращает false
3306   Вызывает InOutHashState.UpdateWithString(GetData(*IncludeFileContents), GetNum(*IncludeFileContents))
3307   Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3308     Если (UE_LOG_ACTIVE(LogShaders, Verbose))
3310       Объявляет — FSHA1 HashStateCopy = InOutHashState;
3311       Объявляет — FSHAHash IncrementalHash = HashStateCopy.Finalize();
3313       Вызывает UE_LOGF(LogShaders, Verbose, "Processing include file for %ls, %ls, %ls", VirtualFilePath, *IncludeVirtualFilePaths[IncludeIndex], *BytesToHex(IncrementalHash.Hash, 20))
3319 Объявляет — FShaderSharedStringPtr FileContents;
3320 Если (!LoadCachedShaderSourceFile(VirtualFilePath, ShaderPlatform, &FileContents, nullptr))
3322   Если (OutErrorMessage)
3324     Записывает в *OutErrorMessage значение FormatErrorCantFindSourceFile(VirtualFilePath)
3326   Возвращает false
3328 Вызывает checkf(FileContents.IsValid(), TEXT("LoadCachedShaderSourceFile(\"%s\") returned true but did not provide a valid shared pointer for the shader content"), VirtualFilePath)
3329 Вызывает InOutHashState.UpdateWithString(GetData(*FileContents), GetNum(*FileContents))
3330 Если (OutErrorMessage)
3332   Вызывает OutErrorMessage->Reset()
3334 Возвращает true
```

<a id="sym-1521773"></a>

## GetShaderFileHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3343 · function

```
const FSHAHash & GetShaderFileHash(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 3343–3354

```
3345 Объявляет — FString ErrorMessage;
3346 Объявляет — const FSHAHash* Hash = TryGetShaderFileHash(VirtualFilePath, ShaderPlatform, &ErrorMessage);
3347 Если (!Hash)
3349   Вызывает UE_LOGF(LogShaders, Fatal, "%ls", *ErrorMessage)
3350   Объявляет — static FSHAHash EmptyHash;
3351   Возвращает EmptyHash
3353 Возвращает *Hash
```

<a id="sym-1521774"></a>

## TryGetShaderFileHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3356 · function

```
const FSHAHash * TryGetShaderFileHash(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString * OutErrorMessage)
```

AST с фрагментами · строки 3356–3409

```
3361 Вложенное определение — STAT(double HashTime = 0);
```

<a id="sym-1521775"></a>

## GetShaderFilesHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3416 · function

```
const FSHAHash & GetShaderFilesHash(const TArray<FString> & VirtualFilePaths,EShaderPlatform ShaderPlatform)
```

Границы Ctags с фрагментами · строки 3416–3474

```
3420 Вложенное определение — STAT(double HashTime = 0);
```

<a id="sym-1521776"></a>

## PrimeShaderFileHashCache

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3476 · function

```
void PrimeShaderFileHashCache(TArrayView<const FString> VirtualFilePaths,EShaderPlatform ShaderPlatform)
```

AST с фрагментами · строки 3476–3558

```
3478 Вложенное определение — STAT(double HashTime = 0);
```

<a id="sym-1521777"></a>

## PrimeShaderFileHashCache::__anoncb1cba4b0e02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3519 · function

```
PrimeShaderFileHashCache::__anoncb1cba4b0e02(int32 Index)
```

Лямбда AST · строки 3519–3540

```
3518 Захват лямбды — [&]
3520 Объявляет — const FString* VirtualFilePath = UncachedPaths[Index];
3523 Если (GShaderHashCache.FindHash(ShaderPlatform, *VirtualFilePath))
3525   Завершает вызов без значения
3528 Объявляет — FSHA1 HashState;
3529 Объявляет — FString ErrorMessage;
3530 Если (TryUpdateSingleShaderFilehash(HashState, **VirtualFilePath, ShaderPlatform, &ErrorMessage))
3532   Вызывает HashState.Final()
3533   Записывает в ComputedHashes[Index].FilePath значение VirtualFilePath
3534   Вызывает HashState.GetHash(&ComputedHashes[Index].Hash.Hash[0])
3536 Иначе
3538   Вызывает UE_LOGF(LogShaders, Warning, "PrimeShaderFileHashCache: failed to hash '%ls': %ls", **VirtualFilePath, *ErrorMessage)
```

<a id="sym-1521778"></a>

## BuildShaderFileToUniformBufferMap

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3561 · function

```
void BuildShaderFileToUniformBufferMap(TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

AST · строки 3561–3644

```
3563 Если (!FPlatformProperties::RequiresCookedData())
3565   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildShaderFileToUniformBufferMap)
3567   Объявляет — TArray<FString> ShaderSourceFiles;
3568   Вызывает GetAllVirtualShaderSourcePaths(ShaderSourceFiles, GMaxRHIShaderPlatform)
3570   Объявляет — FScopedSlowTask SlowTask((float)ShaderSourceFiles.Num());
3573   Операция — struct FShaderVariable { FShaderVariable(const TCHAR* ShaderVariable) : OriginalShaderVariable(ShaderVariable), SearchKey(FString(ShaderVariable).ToUpper() + TEXT(".")), // The shader preprocessor inserts a space after a #define replacement, make sure we detect the uniform buffer reference SearchKeyWithSpace(FString(ShaderVariable).ToUpper() + TEXT(" .")) {} bool operator<(const FShaderVariable& Other) const { return FCString::Strcmp(OriginalShaderVariable, Other.OriginalShaderVariable) < 0; } const TCHAR* OriginalShaderVariable; FString SearchKey; FString SearchKeyWithSpace; }
3592   Объявляет — TArray<FShaderVariable> SearchKeys;
3593   Цикл — for (TLinkedList<FShaderParametersMetadata*>::TIterator StructIt(FShaderParametersMetadata::GetStructList()); StructIt; StructIt.Next())
3595     Вызывает SearchKeys.Add(FShaderVariable(StructIt->GetShaderVariableName()))
3600   Вызывает SearchKeys.Sort()
3602   Объявляет — TArray<UE::Tasks::TTask<void>> Tasks;
3603   Вызывает Tasks.Reserve(ShaderSourceFiles.Num())
3606   Цикл — for (int32 FileIndex = 0; FileIndex < ShaderSourceFiles.Num(); FileIndex++)
3608     Вызывает ShaderFileToUniformBufferVariables.FindOrAdd(ShaderSourceFiles[FileIndex])
3612   Цикл — for (int32 FileIndex = 0; FileIndex < ShaderSourceFiles.Num(); FileIndex++)
3614     Вызывает SlowTask.EnterProgressFrame(1)
3616     Объявляет — FString ShaderFileContents;
3617     Вызывает LoadShaderSourceFileChecked(*ShaderSourceFiles[FileIndex], GMaxRHIShaderPlatform, ShaderFileContents)
3619     Вызывает Tasks.Emplace( UE::Tasks::Launch( TEXT("SearchKeysInShaderContent"), [&SearchKeys, &ShaderSourceFiles, FileIndex, &ShaderFileToUniformBufferVariables, ShaderFileContents = MoveTemp(ShaderFileContents)]() mutable { // To allow case sensitive search which is way faster on some platforms (no need to look up locale, etc) ShaderFileContents.ToUpperInline(); TArray<const TCHAR*>* ReferencedUniformBuffers = ShaderFileToUniformBufferVariables.Find(ShaderSourceFiles[FileIndex]); for (int32 SearchKeyIndex = 0; SearchKeyIndex < SearchKeys.Num(); ++SearchKeyIndex) { // Searching for the uniform buffer shader variable being accessed with '.' if (ShaderFileContents.Contains(SearchKeys[SearchKeyIndex].SearchKey, ESearchCase::CaseSensitive) || ShaderFileContents.Contains(SearchKeys[SearchKeyIndex].SearchKeyWithSpace, ESearchCase::CaseSensitive)) { ReferencedUniformBuffers->AddUnique(SearchKeys[SearchKeyIndex].OriginalShaderVariable); } } } ) )
3642   Вызывает UE::Tasks::Wait(Tasks)
```

<a id="sym-1521779"></a>

## BuildShaderFileToUniformBufferMap::FShaderVariable::FShaderVariable

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3575 · function

```
BuildShaderFileToUniformBufferMap::FShaderVariable::FShaderVariable(const TCHAR * ShaderVariable)
```

AST · строки 3575–3580

```
3575 Инициализирует — : OriginalShaderVariable(ShaderVariable), SearchKey(FString(ShaderVariable).ToUpper() + TEXT(".")), // The shader preprocessor inserts a space after a #define replacement, make sure we detect the uniform buffer reference SearchKeyWithSpace(FString(ShaderVariable).ToUpper() + TEXT(" ."))
3580 Пустое тело функции.
```

<a id="sym-1521780"></a>

## BuildShaderFileToUniformBufferMap::FShaderVariable::operator <

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3582 · function

```
bool BuildShaderFileToUniformBufferMap::FShaderVariable::operator <(const FShaderVariable & Other) const
```

AST · строки 3582–3585

```
3584 Возвращает FCString::Strcmp(OriginalShaderVariable, Other.OriginalShaderVariable) < 0
```

<a id="sym-1521781"></a>

## BuildShaderFileToUniformBufferMap::__anoncb1cba4b0f02

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3623 · function

```
BuildShaderFileToUniformBufferMap::__anoncb1cba4b0f02()
```

Лямбда AST · строки 3623–3638

```
3622 Захват лямбды — [&SearchKeys, &ShaderSourceFiles, FileIndex, &ShaderFileToUniformBufferVariables, ShaderFileContents = MoveTemp(ShaderFileContents)]
3625 Вызывает ShaderFileContents.ToUpperInline()
3627 Объявляет — TArray<const TCHAR*>* ReferencedUniformBuffers = ShaderFileToUniformBufferVariables.Find(ShaderSourceFiles[FileIndex]);
3629 Цикл — for (int32 SearchKeyIndex = 0; SearchKeyIndex < SearchKeys.Num(); ++SearchKeyIndex)
3632   Если (ShaderFileContents.Contains(SearchKeys[SearchKeyIndex].SearchKey, ESearchCase::CaseSensitive) || ShaderFileContents.Contains(SearchKeys[SearchKeyIndex].SearchKeyWithSpace, ESearchCase::CaseSensitive))
3635     Вызывает ReferencedUniformBuffers->AddUnique(SearchKeys[SearchKeyIndex].OriginalShaderVariable)
```

<a id="sym-1521782"></a>

## InitializeShaderHashCache

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3647 · function

```
void InitializeShaderHashCache()
```

AST · строки 3647–3652

```
3649 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeShaderHashCache)
3650 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_Write);
3651 Вызывает GShaderHashCache.Initialize()
```

<a id="sym-1521783"></a>

## UpdateIncludeDirectoryForPreviewPlatform

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3654 · function

```
void UpdateIncludeDirectoryForPreviewPlatform(EShaderPlatform PreviewPlatform,EShaderPlatform ActualPlatform)
```

AST · строки 3654–3658

```
3656 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_Write);
3657 Вызывает GShaderHashCache.UpdateIncludeDirectoryForPreviewPlatform(PreviewPlatform, ActualPlatform)
```

<a id="sym-1521784"></a>

## CheckShaderHashCacheInclude

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3660 · function

```
void CheckShaderHashCacheInclude(const FString & VirtualFilePath,EShaderPlatform ShaderPlatform,const FString & ShaderFormatName)
```

AST · строки 3660–3669

```
3662 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_ReadOnly);
3663 Объявляет — bool bIgnoreInclude = GShaderHashCache.ShouldIgnoreInclude(VirtualFilePath, ShaderPlatform);
3665 Вызывает checkf(!bIgnoreInclude, TEXT("Shader compiler is trying to include %s, which is not located in IShaderFormat::GetPlatformIncludeDirectory for %s."), *VirtualFilePath, *ShaderFormatName)
```

<a id="sym-1521785"></a>

## InitializeShaderTypes

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3671 · function

```
void InitializeShaderTypes()
```

AST · строки 3671–3690

```
3673 Вызывает UE_LOGF(LogShaders, Log, "InitializeShaderTypes() begin")
3675 Объявляет — FMissingShaderFileCacheGuard Guard;
3677 Вызывает LogShaderSourceDirectoryMappings()
3679 Объявляет — TMap<FString, TArray<const TCHAR*> > ShaderFileToUniformBufferVariables;
3680 Ветка препроцессора — #if WITH_EDITOR
3681   Вызывает BuildShaderFileToUniformBufferMap(ShaderFileToUniformBufferVariables)
3684 Вызывает FShaderType::Initialize(ShaderFileToUniformBufferVariables)
3685 Вызывает FVertexFactoryType::Initialize(ShaderFileToUniformBufferVariables)
3687 Вызывает FShaderPipelineType::Initialize()
3689 Вызывает UE_LOGF(LogShaders, Log, "InitializeShaderTypes() end")
```

<a id="sym-1521786"></a>

## FlushShaderFileCache

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3696 · function

```
void FlushShaderFileCache()
```

AST · строки 3696–3708

```
3698 Вызывает UE_LOGF(LogShaders, Log, "FlushShaderFileCache() begin")
3701 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_Write);
3702 Вызывает GShaderHashCache.Empty()
3705 Вызывает GShaderFileCache.Empty()
3707 Вызывает UE_LOGF(LogShaders, Log, "FlushShaderFileCache() end")
```

<a id="sym-1521787"></a>

## InvalidateShaderFileCacheEntry

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3710 · function

```
void InvalidateShaderFileCacheEntry(const TCHAR * InVirtualFilePath,EShaderPlatform InShaderPlatform,const FName * InShaderPlatformName)
```

AST · строки 3710–3721

```
3712 Объявляет — FString VirtualFilePath(InVirtualFilePath);
3713 Вызывает FixupShaderFilePath(VirtualFilePath, InShaderPlatform, InShaderPlatformName)
3715 Вызывает GShaderFileCache.Remove(VirtualFilePath)
3718 Объявляет — FRWScopeLock ShaderHashAccessLock(GShaderHashAccessRWLock, SLT_Write);
3719 Вызывает GShaderHashCache.RemoveHash(InShaderPlatform, VirtualFilePath)
```

<a id="sym-1521788"></a>

## UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3725 · function

```
void UpdateReferencedUniformBufferNames(TArrayView<const FShaderType * > OutdatedShaderTypes,TArrayView<const FVertexFactoryType * > OutdatedFactoryTypes,TArrayView<const FShaderPipelineType * > OutdatedShaderPipelineTypes)
```

AST · строки 3725–3757

```
3730 Если (!FPlatformProperties::RequiresCookedData())
3732   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateReferencedUniformBufferNames)
3734   Вызывает LogShaderSourceDirectoryMappings()
3736   Объявляет — TMap<FString, TArray<const TCHAR*> > ShaderFileToUniformBufferVariables;
3737   Вызывает BuildShaderFileToUniformBufferMap(ShaderFileToUniformBufferVariables)
3739   Перебор — for (const FShaderPipelineType* PipelineType : OutdatedShaderPipelineTypes)
3741     Перебор — for (const FShaderType* ShaderType : PipelineType->GetStages())
3743       Вызывает const_cast<FShaderType*>(ShaderType)->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables)
3747   Перебор — for (const FShaderType* ShaderType : OutdatedShaderTypes)
3749     Вызывает const_cast<FShaderType*>(ShaderType)->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables)
3752   Перебор — for (const FVertexFactoryType* VertexFactoryType : OutdatedFactoryTypes)
3754     Вызывает const_cast<FVertexFactoryType*>(VertexFactoryType)->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables)
```

<a id="sym-1521789"></a>

## GenerateReferencedUniformBuffers

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3759 · function

```
void GenerateReferencedUniformBuffers(const TCHAR * SourceFilename,const TCHAR * ShaderTypeName,const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables,TSet<const FShaderParametersMetadata * > & UniformBuffers)
```

AST · строки 3759–3781

```
3765 Объявляет — TArray<FString> FilesToSearch;
3766 Вызывает GetShaderIncludes(SourceFilename, SourceFilename, FilesToSearch, GMaxRHIShaderPlatform)
3767 Вызывает FilesToSearch.Emplace(SourceFilename)
3769 Перебор — for (const FString& FileToSearch : FilesToSearch)
3771   Объявляет — const TArray<const TCHAR*>& FoundUniformBufferVariables = ShaderFileToUniformBufferVariables.FindChecked(FileToSearch);
3772   Перебор — for (const TCHAR* UniformBufferName : FoundUniformBufferVariables)
3774     Объявляет — const FShaderParametersMetadata* UniformBufferStruct = FindUniformBufferStructByName(UniformBufferName);
3775     Если (UniformBufferStruct)
3777       Вызывает UniformBuffers.Emplace(UniformBufferStruct)
```

<a id="sym-1521790"></a>

## __anoncb1cba4b1011::FFrozenMaterialLayoutHashCache::Get

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3789 · function

```
FSHAHash __anoncb1cba4b1011::FFrozenMaterialLayoutHashCache::Get(const FTypeLayoutDesc & TypeDesc,FPlatformTypeLayoutParameters LayoutParams)
```

AST · строки 3789–3820

```
3792 Объявляет — FReadScopeLock ReadScope(Lock);
3794 Если (const FPlatformCache* Platform = Algo::FindBy(Platforms, LayoutParams, &FPlatformCache::Parameters))
3796   Если (const FSHAHash* Hash = Platform->Cache.Find(&TypeDesc))
3798     Возвращает *Hash
3803 Объявляет — FSHAHash Hash = Freeze::HashLayout(TypeDesc, LayoutParams);
3806 Объявляет — FWriteScopeLock WriteScope(Lock);
3808 Объявляет — FPlatformCache* Platform = Algo::FindBy(Platforms, LayoutParams, &FPlatformCache::Parameters);
3809 Если (!Platform)
3811   Записывает в Platform значение &Platforms.AddDefaulted_GetRef()
3812   Записывает в Platform->Parameters значение LayoutParams
3816 Вызывает Platform->Cache.FindOrAdd(&TypeDesc, Hash)
3819 Возвращает Hash
```

<a id="sym-1521791"></a>

## GetShaderTypeLayoutHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3836 · function

```
FSHAHash GetShaderTypeLayoutHash(const FTypeLayoutDesc & TypeDesc,FPlatformTypeLayoutParameters LayoutParameters)
```

AST · строки 3836–3840

```
3838 Объявляет — static FFrozenMaterialLayoutHashCache GFrozenMaterialLayoutHashes;
3839 Возвращает GFrozenMaterialLayoutHashes.Get(TypeDesc, LayoutParameters)
```

<a id="sym-1521792"></a>

## AppendKeyStringShaderDependencies

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3842 · function

```
void AppendKeyStringShaderDependencies(TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,FString & OutKeyString,bool bIncludeSourceHashes)
```

AST · строки 3842–3856

```
3849 Вызывает AppendKeyStringShaderDependencies( ShaderTypeDependencies, TConstArrayView<FShaderPipelineTypeDependency>(), TConstArrayView<FVertexFactoryTypeDependency>(), LayoutParams, OutKeyString, bIncludeSourceHashes)
```

<a id="sym-1521793"></a>

## AppendKeyStringShaderDependencies

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3858 · function

```
void AppendKeyStringShaderDependencies(TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,TConstArrayView<FShaderPipelineTypeDependency> ShaderPipelineTypeDependencies,TConstArrayView<FVertexFactoryTypeDependency> VertexFactoryTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,FString & OutKeyString,bool bIncludeSourceHashes)
```

AST · строки 3858–3869

```
3866 Объявляет — FShaderKeyGenerator KeyGen(OutKeyString);
3867 Вызывает AppendShaderDependencies(KeyGen, ShaderTypeDependencies, ShaderPipelineTypeDependencies, VertexFactoryTypeDependencies, LayoutParams, bIncludeSourceHashes)
```

<a id="sym-1521794"></a>

## AppendShaderDependencies

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 3871 · function

```
void AppendShaderDependencies(FShaderKeyGenerator & KeyGen,TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,TConstArrayView<FShaderPipelineTypeDependency> ShaderPipelineTypeDependencies,TConstArrayView<FVertexFactoryTypeDependency> VertexFactoryTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,bool bIncludeSourceHashes)
```

AST · строки 3871–4013

```
3879 Объявляет — FMemMark MemMark(FMemStack::Get());
3880 Операция — using FMemStackSetAllocator = TSetAllocator<TSparseArrayAllocator<TMemStackAllocator<>, TMemStackAllocator<>>, TMemStackAllocator<>>;
3881 Объявляет — TSet<const FShaderParametersMetadata*, DefaultKeyFuncs<const FShaderParametersMetadata*>, FMemStackSetAllocator> ReferencedUniformBuffers;
3882 Вызывает ReferencedUniformBuffers.Reserve(128)
3884 Объявляет — const FShaderType* LastShaderType = nullptr;
3885 Перебор — for (const FShaderTypeDependency& ShaderTypeDependency : ShaderTypeDependencies)
3887   Объявляет — const FShaderType* ShaderType = FindShaderTypeByName(ShaderTypeDependency.ShaderTypeName);
3888   Если (ShaderType == nullptr)
3892     Вызывает UE_LOGF( LogShaders, Display, "Failed to find FShaderType for dependency %s (total in the NameToTypeMap: %d)", ShaderTypeDependency.ShaderTypeName.GetDebugString().String.Get(), FShaderType::GetNameToTypeMap().Num() )
3896     Переходит к следующей итерации — continue;
3899   Вызывает KeyGen.AppendSeparator()
3900   Вызывает KeyGen.Append(ShaderType->GetName())
3901   Вызывает KeyGen.Append(ShaderTypeDependency.PermutationId)
3902   Вызывает KeyGen.AppendSeparator()
3903   Объявляет — ERayTracingPayloadType RayTracingPayloadType = ShaderType->GetRayTracingPayloadType(ShaderTypeDependency.PermutationId);
3904   Вызывает KeyGen.Append(static_cast<uint32>(RayTracingPayloadType))
3905   Вызывает KeyGen.AppendSeparator()
3906   Вызывает KeyGen.Append(GetRayTracingPayloadTypeMaxSize(RayTracingPayloadType))
3908   Если (bIncludeSourceHashes)
3911     Вызывает KeyGen.Append(ShaderTypeDependency.SourceHash)
3914   Если (const FShaderParametersMetadata* ParameterStructMetadata = ShaderType->GetRootParametersMetadata())
3916     Вызывает ParameterStructMetadata->Append(KeyGen)
3919   Вызывает KeyGen.Append(GetShaderTypeLayoutHash(ShaderType->GetLayout(), LayoutParams))
3921   Если (ShaderType != LastShaderType)
3923     Перебор — for (const FShaderParametersMetadata* UniformBuffer : ShaderType->GetReferencedUniformBuffers())
3925       Вызывает ReferencedUniformBuffers.Add(UniformBuffer)
3928     Записывает в LastShaderType значение ShaderType
3933 Перебор — for (const FShaderPipelineTypeDependency& Dependency : ShaderPipelineTypeDependencies)
3935   Объявляет — const FShaderPipelineType* ShaderPipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(Dependency.ShaderPipelineTypeName);
3936   Если (ShaderPipelineType == nullptr)
3940     Вызывает UE_LOGF( LogShaders, Display, "Failed to find FShaderPipelineType for dependency %s (total in the NameToTypeMap: %d)", Dependency.ShaderPipelineTypeName.GetDebugString().String.Get(), FShaderType::GetNameToTypeMap().Num() )
3944     Переходит к следующей итерации — continue;
3947   Вызывает KeyGen.AppendSeparator()
3948   Вызывает KeyGen.Append(ShaderPipelineType->GetName())
3950   Если (bIncludeSourceHashes)
3952     Вызывает KeyGen.Append(Dependency.StagesSourceHash)
3955   Перебор — for (const FShaderType* ShaderType : ShaderPipelineType->GetStages())
3957     Если (const FShaderParametersMetadata* ParameterStructMetadata = ShaderType->GetRootParametersMetadata())
3959       Вызывает ParameterStructMetadata->Append(KeyGen)
3962     Перебор — for (const FShaderParametersMetadata* UniformBuffer : ShaderType->GetReferencedUniformBuffers())
3964       Вызывает ReferencedUniformBuffers.Add(UniformBuffer)
3969 Перебор — for (const FVertexFactoryTypeDependency& VFDependency : VertexFactoryTypeDependencies)
3971   Вызывает KeyGen.AppendSeparator()
3973   Объявляет — const FVertexFactoryType* VertexFactoryType = FVertexFactoryType::GetVFByName(VFDependency.VertexFactoryTypeName);
3975   Вызывает KeyGen.Append(VertexFactoryType->GetName())
3977   Если (bIncludeSourceHashes)
3979     Вызывает KeyGen.Append(VFDependency.VFSourceHash)
3982   Цикл — for (int32 Frequency = 0; Frequency < SF_NumFrequencies; Frequency++)
3984     Объявляет — const FTypeLayoutDesc* ParameterLayout = VertexFactoryType->GetShaderParameterLayout((EShaderFrequency)Frequency);
3985     Если (ParameterLayout)
3987       Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(*ParameterLayout, LayoutParams);
3988       Вызывает KeyGen.Append(LayoutHash)
3992   Перебор — for (const FShaderParametersMetadata* UniformBuffer : VertexFactoryType->GetReferencedUniformBuffers())
3994     Вызывает ReferencedUniformBuffers.Add(UniformBuffer)
3998 Операция — struct FUbSortByLayoutSignature { bool operator()(const FShaderParametersMetadata& A, const FShaderParametersMetadata& B) const { return A.GetLayoutSignature() < B.GetLayoutSignature(); } }
4006 Вызывает ReferencedUniformBuffers.StableSort(FUbSortByLayoutSignature())
4009 Перебор — for (const FShaderParametersMetadata* UniformBufferMetadata : ReferencedUniformBuffers)
4011   Вызывает UniformBufferMetadata->Append(KeyGen)
```

<a id="sym-1521795"></a>

## AppendShaderDependencies::FUbSortByLayoutSignature::operator ()

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4000 · function

```
bool AppendShaderDependencies::FUbSortByLayoutSignature::operator ()(const FShaderParametersMetadata & A,const FShaderParametersMetadata & B) const
```

AST · строки 4000–4003

```
4002 Возвращает A.GetLayoutSignature() < B.GetLayoutSignature()
```

<a id="sym-1521796"></a>

## MakeInjectedShaderCodeBlock

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4017 · function

```
FString MakeInjectedShaderCodeBlock(const TCHAR * BlockName,const FString & CodeToInject)
```

AST · строки 4017–4020

```
4019 Возвращает FString::Printf(TEXT("#line 1 \"%s\"\n%s"), BlockName, *CodeToInject)
```

<a id="sym-1521797"></a>

## FShaderCompilerInput::GetOrCreateShaderDebugInfoPath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4022 · function

```
FString FShaderCompilerInput::GetOrCreateShaderDebugInfoPath() const
```

AST · строки 4022–4049

```
4024 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderCompilerInput::GetOrCreateShaderDebugInfoPath)
4026 Объявляет — FString OutDumpDebugInfoPath = FPaths::Combine(DumpDebugInfoRootPath, DebugGroupName + DebugExtension);
4030 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("<"), TEXT("("))
4031 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT(">"), TEXT(")"))
4032 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("::"), TEXT("=="))
4033 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("|"), TEXT("_"))
4034 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("*"), TEXT("-"))
4035 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("?"), TEXT("!"))
4036 Вызывает OutDumpDebugInfoPath.ReplaceInline(TEXT("\""), TEXT("\'"))
4038 Если (!IFileManager::Get().DirectoryExists(*OutDumpDebugInfoPath))
4040   Если (!IFileManager::Get().MakeDirectory(*OutDumpDebugInfoPath, true))
4042     Объявляет — const uint32 ErrorCode = FPlatformMisc::GetLastError();
4043     Вызывает UE_LOGF(LogShaders, Warning, "Last Error %u: Failed to create directory for shader debug info '%ls'. Try enabling large file paths or r.DumpShaderDebugShortNames.", ErrorCode, *OutDumpDebugInfoPath)
4044     Возвращает FString()
4048 Возвращает OutDumpDebugInfoPath
```

<a id="sym-1521798"></a>

## FShaderCompilerError::GetErrorStringWithSourceLocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4051 · function

```
FString FShaderCompilerError::GetErrorStringWithSourceLocation() const
```

AST · строки 4051–4061

```
4053 Если (!ErrorVirtualFilePath.IsEmpty() && !ErrorLineString.IsEmpty())
4055   Возвращает ErrorVirtualFilePath + TEXT("(") + ErrorLineString + TEXT("): ") + StrippedErrorMessage
4057 Иначе
4059   Возвращает StrippedErrorMessage
```

<a id="sym-1521799"></a>

## FShaderCompilerError::GetErrorStringWithLineMarker

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4063 · function

```
FString FShaderCompilerError::GetErrorStringWithLineMarker() const
```

AST · строки 4063–4075

```
4065 Если (HasLineMarker())
4069   Возвращает (GetErrorStringWithSourceLocation() + LINE_TERMINATOR + TEXT("\t") + HighlightedLine + LINE_TERMINATOR + TEXT("\t") + HighlightedLineMarker)
4071 Иначе
4073   Возвращает GetErrorStringWithSourceLocation()
```

<a id="sym-1521800"></a>

## FShaderCompilerError::GetErrorString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4077 · function

```
FString FShaderCompilerError::GetErrorString(bool bOmitLineMarker) const
```

AST · строки 4077–4080

```
4079 Возвращает bOmitLineMarker ? GetErrorStringWithSourceLocation() : GetErrorStringWithLineMarker()
```

<a id="sym-1521801"></a>

## ExtractSourceLocationFromCompilerMessage

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4082 · function

```
bool ExtractSourceLocationFromCompilerMessage(FString & CompilerMessage,FString & OutFilePath,int32 & OutRow,int32 & OutColumn,const TCHAR * LeftBracket,const TCHAR * MiddleBracket,const TCHAR * RightBracket)
```

AST · строки 4082–4117

```
4085 Объявляет — const int32 StartPosition = (CompilerMessage.Len() >= 3 && FChar::IsAlpha(CompilerMessage[0]) && CompilerMessage[1] == TEXT(':') && (CompilerMessage[2] == TEXT('/') || CompilerMessage[2] == TEXT('\\')) ? 3 : 0);
4087 Объявляет — const int32 LeftBracketLen = FCString::Strlen(LeftBracket);
4088 Объявляет — const int32 LeftPosition = CompilerMessage.Find(LeftBracket, ESearchCase::IgnoreCase, ESearchDir::FromStart, StartPosition);
4089 Если (LeftPosition == INDEX_NONE || LeftPosition == StartPosition || LeftPosition + LeftBracketLen >= CompilerMessage.Len() || !FChar::IsDigit(CompilerMessage[LeftPosition + LeftBracketLen]))
4091   Возвращает false
4094 Объявляет — const int32 MiddleBracketLen = FCString::Strlen(MiddleBracket);
4095 Объявляет — const int32 MiddlePosition = CompilerMessage.Find(MiddleBracket, ESearchCase::IgnoreCase, ESearchDir::FromStart, LeftPosition + LeftBracketLen);
4096 Если (MiddlePosition == INDEX_NONE || MiddlePosition + MiddleBracketLen >= CompilerMessage.Len() || !FChar::IsDigit(CompilerMessage[MiddlePosition + MiddleBracketLen]))
4098   Возвращает false
4101 Объявляет — const int32 RightBracketLen = FCString::Strlen(RightBracket);
4102 Объявляет — const int32 RightPosition = CompilerMessage.Find(RightBracket, ESearchCase::IgnoreCase, ESearchDir::FromStart, MiddlePosition + MiddleBracketLen);
4103 Если (RightPosition == INDEX_NONE || RightPosition >= CompilerMessage.Len())
4105   Возвращает false
4109 Записывает в OutFilePath значение CompilerMessage.Left(LeftPosition)
4110 Вызывает LexFromString(OutRow, *CompilerMessage.Mid(LeftPosition + LeftBracketLen, MiddlePosition - LeftPosition - LeftBracketLen))
4111 Вызывает LexFromString(OutColumn, *CompilerMessage.Mid(MiddlePosition + MiddleBracketLen, RightPosition - MiddlePosition - MiddleBracketLen))
4114 Записывает в CompilerMessage значение CompilerMessage.Right(CompilerMessage.Len() - RightPosition - RightBracketLen)
4116 Возвращает true
```

<a id="sym-1521802"></a>

## FShaderCompilerError::ExtractSourceLocation

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4119 · function

```
bool FShaderCompilerError::ExtractSourceLocation()
```

AST · строки 4119–4149

```
4122 Если (!StrippedErrorMessage.IsEmpty() && ErrorVirtualFilePath.IsEmpty() && ErrorLineString.IsEmpty())
4124   Объявляет — auto ExtractSourceLineFromStrippedErrorMessage = [this](const TCHAR* LeftBracket, const TCHAR* MiddleBracket, const TCHAR* RightBracket) -> bool { int32 Row = 0, Column = 0; if (ExtractSourceLocationFromCompilerMessage(StrippedErrorMessage, ErrorVirtualFilePath, Row, Column, LeftBracket, MiddleBracket, RightBracket)) { // Format error line string to MSVC format to be able to jump to the source location with a double click in VisualStudio ErrorLineString = FString::Printf(TEXT("%d,%d"), Row, Column); return true; } return false; };
4137   Если (ExtractSourceLineFromStrippedErrorMessage(TEXT(":"), TEXT(":"), TEXT(": ")))
4139     Возвращает true
4143   Если (ExtractSourceLineFromStrippedErrorMessage(TEXT("("), TEXT(","), TEXT(") : ")))
4145     Возвращает true
4148 Возвращает false
```

<a id="sym-1521803"></a>

## FShaderCompilerError::ExtractSourceLocation::__anoncb1cba4b1102

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4125 · function

```
bool FShaderCompilerError::ExtractSourceLocation::__anoncb1cba4b1102(const TCHAR* LeftBracket, const TCHAR* MiddleBracket, const TCHAR* RightBracket)
```

Лямбда AST · строки 4125–4134

```
4124 Захват лямбды — [this]
4126 Объявляет — int32 Row = 0, Column = 0;
4127 Если (ExtractSourceLocationFromCompilerMessage(StrippedErrorMessage, ErrorVirtualFilePath, Row, Column, LeftBracket, MiddleBracket, RightBracket))
4130   Записывает в ErrorLineString значение FString::Printf(TEXT("%d,%d"), Row, Column)
4131   Возвращает true
4133 Возвращает false
```

<a id="sym-1521804"></a>

## FShaderCompilerError::ExtractSourceLocations

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4151 · function

```
void FShaderCompilerError::ExtractSourceLocations(TArray<FShaderCompilerError> & InOutErrors)
```

AST · строки 4151–4192

```
4153 Объявляет — FString CurrentLine, CurrentColumn;
4154 Объявляет — FString PreviousLine, PreviousColumn;
4156 Цикл — for (int ErrorIndex = 0; ErrorIndex < InOutErrors.Num(); ++ErrorIndex)
4158   Объявляет — FShaderCompilerError& CurrentError = InOutErrors[ErrorIndex];
4160   Вызывает CurrentError.ExtractSourceLocation()
4162   Если (!CurrentError.ErrorLineString.Split(TEXT(","), &CurrentLine, &CurrentColumn))
4164     Вызывает PreviousLine.Reset()
4165     Вызывает PreviousColumn.Reset()
4166     Переходит к следующей итерации — continue;
4169   Если (!CurrentLine.IsNumeric() || !CurrentColumn.IsNumeric())
4171     Вызывает PreviousLine.Reset()
4172     Вызывает PreviousColumn.Reset()
4173     Переходит к следующей итерации — continue;
4178   Если (!CurrentError.HasLineMarker() && ErrorIndex > 0 && PreviousLine == CurrentLine && PreviousColumn == CurrentColumn)
4180     Объявляет — FShaderCompilerError& PreviousError = InOutErrors[ErrorIndex - 1];
4181     Если (PreviousError.HasLineMarker())
4184       Записывает в CurrentError.HighlightedLine значение PreviousError.HighlightedLine
4185       Записывает в CurrentError.HighlightedLineMarker значение PreviousError.HighlightedLineMarker
4189   Записывает в PreviousLine значение MoveTemp(CurrentLine)
4190   Записывает в PreviousColumn значение MoveTemp(CurrentColumn)
```

<a id="sym-1521805"></a>

## FShaderCompilerError::GetShaderSourceFilePath

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4194 · function

```
FString FShaderCompilerError::GetShaderSourceFilePath(TArray<FShaderCompilerError> * InOutErrors) const
```

AST · строки 4194–4206

```
4198 Если (ErrorVirtualFilePath.IsEmpty() || ErrorVirtualFilePath[0] != TEXT('/'))
4200   Возвращает ErrorVirtualFilePath
4202 Иначе
4204   Возвращает ::GetShaderSourceFilePath(ErrorVirtualFilePath, InOutErrors)
```

<a id="sym-1521806"></a>

## AllShaderSourceDirectoryMappings

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4208 · function

```
const TMap<FString,FString> & AllShaderSourceDirectoryMappings()
```

Границы Ctags · строки 4208–4211

```
4210 Возвращает GShaderSourceDirectoryMappings
```

<a id="sym-1521807"></a>

## ResetAllShaderSourceDirectoryMappings

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4213 · function

```
void ResetAllShaderSourceDirectoryMappings()
```

Передаёт управление GShaderSourceDirectoryMappings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4213–4216

```
4215 Вызывает GShaderSourceDirectoryMappings.Reset()
```

<a id="sym-1521808"></a>

## AddShaderSourceDirectoryMapping

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4218 · function

```
void AddShaderSourceDirectoryMapping(const FString & VirtualShaderDirectory,const FString & RealShaderDirectory)
```

AST · строки 4218–4255

```
4220 Вызывает check(IsInGameThread())
4222 Если (FPlatformProperties::RequiresCookedData() || !AllowShaderCompiling())
4224   Завершает вызов без значения
4228 Вызывает checkf( VirtualShaderDirectory.StartsWith(TEXT("/")) && !VirtualShaderDirectory.EndsWith(TEXT("/")) && !VirtualShaderDirectory.Contains(FString(".")), TEXT("VirtualShaderDirectory = \"%s\""), *VirtualShaderDirectory )
4237 Вызывает check(!GShaderSourceDirectoryMappings.Contains(VirtualShaderDirectory))
4240 Объявляет — bool bDirectoryExists = FPaths::DirectoryExists(RealShaderDirectory);
4241 Если (!bDirectoryExists)
4243   Вызывает UE_LOGF(LogShaders, Log, "Directory %ls", *RealShaderDirectory)
4245 Вызывает checkf(bDirectoryExists, TEXT("FPaths::DirectoryExists(%s %s) %s"), *RealShaderDirectory, *FPaths::ConvertRelativePathToFull(RealShaderDirectory), FPlatformProcess::ComputerName())
4249 Вызывает checkf(!FPaths::DirectoryExists(RealShaderDirectory / TEXT("Generated")), TEXT("\"%s/Generated\" is not permitted to exist since C++ generated shader file would be mapped to this directory."), *RealShaderDirectory)
4252 Вызывает UE_LOGF(LogShaders, Log, "Mapping virtual shader directory %ls to %ls", *VirtualShaderDirectory, *RealShaderDirectory)
4254 Вызывает GShaderSourceDirectoryMappings.Add(VirtualShaderDirectory, RealShaderDirectory)
```

<a id="sym-1521809"></a>

## AddShaderSourceSharedVirtualDirectory

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4257 · function

```
void AddShaderSourceSharedVirtualDirectory(const FString & VirtualShaderDirectory)
```

AST · строки 4257–4279

```
4259 Вызывает check(IsInGameThread())
4260 Если (FPlatformProperties::RequiresCookedData() || !AllowShaderCompiling())
4262   Завершает вызов без значения
4266 Вызывает checkf( VirtualShaderDirectory.StartsWith(TEXT("/")) && VirtualShaderDirectory.EndsWith(TEXT("/")) && !VirtualShaderDirectory.Contains(FString(".")), TEXT("Shared VirtualShaderDirectory = \"%s\" must start and end with '/' and contain no '.' characters."), *VirtualShaderDirectory )
4275 Вызывает check(!GShaderSourceSharedVirtualDirectories.Contains(VirtualShaderDirectory))
4278 Вызывает GShaderSourceSharedVirtualDirectories.Add(VirtualShaderDirectory)
```

<a id="sym-1521810"></a>

## FShaderCode::Compress

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4281 · function

```
void FShaderCode::Compress(FName ShaderCompressionFormat,FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleLevel)
```

AST · строки 4281–4323

```
4283 Вызывает checkf(OptionalDataSize == -1, TEXT("FShaderCode::Compress() was called before calling FShaderCode::FinalizeShaderCode()"))
4285 Вызывает check(ShaderCompressionFormat == NAME_Oodle)
4287 Объявляет — TArray<uint8> Compressed;
4289 Объявляет — TConstArrayView<uint8> Code = ShaderCodeResource.GetCodeView();
4290 Объявляет — int32 CompressedSize = (ShaderCompressionFormat != NAME_Oodle) ? Code.NumBytes() : FOodleDataCompression::CompressedBufferSizeNeeded(Code.NumBytes());
4291 Вызывает Compressed.AddUninitialized(CompressedSize)
4294 Объявляет — bool bCompressed = false;
4295 Если (ShaderCompressionFormat != NAME_Oodle)
4297   Записывает в bCompressed значение FCompression::CompressMemory(ShaderCompressionFormat, Compressed.GetData(), CompressedSize, Code.GetData(), Code.Num(), COMPRESS_BiasSize)
4299 Иначе
4301   Записывает в CompressedSize значение FOodleDataCompression::Compress(Compressed.GetData(), CompressedSize, Code.GetData(), Code.Num(), InOodleCompressor, InOodleLevel)
4303   Записывает в bCompressed значение CompressedSize != 0
4307 Если (bCompressed && CompressedSize < Code.Num())
4310   Объявляет — FShaderCodeReader Wrapper(Code);
4311   Записывает в ShaderCodeSize значение Wrapper.GetShaderCodeSize()
4312   Вызывает checkf(ShaderCodeSize >= 0, TEXT("Unable to determine ShaderCodeSize from uncompressed code"))
4315   Записывает в CompressionFormat значение ShaderCompressionFormat
4316   Записывает в OodleCompressor значение InOodleCompressor
4317   Записывает в OodleLevel значение InOodleLevel
4318   Записывает в UncompressedSize значение Code.Num()
4320   Вызывает Compressed.SetNum(CompressedSize)
4321   Записывает в ShaderCodeResource.Code значение MakeSharedBufferFromArray(MoveTemp(Compressed))
```

<a id="sym-1521811"></a>

## FShaderCode::GetFinalizedResource

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4325 · function

```
const FShaderCodeResource & FShaderCode::GetFinalizedResource(EShaderFrequency Frequency,FShaderHash OutputHash) const
```

Границы Ctags · строки 4325–4409

```
4331 Вызывает checkf(OptionalDataSize == -1, TEXT("FShaderCode not finalized when GetFinalizedResource was called. OptionalDataSize=%d (0x%08x), Frequency=%s, OutputHash=%s, HeaderPopulated=%d, CodeSize=%llu, UncompressedSize=%d"), OptionalDataSize, (uint32)OptionalDataSize, GetShaderFrequencyString(Frequency), *OutputHash.ToString(), ShaderCodeResource.Header ? 1 : 0, ShaderCodeResource.Code.GetSize(), UncompressedSize)
4340 Если (ShaderCodeResource.Header)
4343   Объявляет — const EShaderFrequency HeaderFrequency = ShaderCodeResource.GetFrequency();
4344   Вызывает checkf(HeaderFrequency == Frequency, TEXT("FShaderCodeResource frequency mismatch. Header.Frequency=%s (%d), expected Frequency=%s (%d), OutputHash=%s, Header.UncompressedSize=%d, Header.ShaderCodeSize=%d, CodeSize=%llu, OptionalDataSize=%d"), GetShaderFrequencyString(HeaderFrequency), (int32)HeaderFrequency, GetShaderFrequencyString(Frequency), (int32)Frequency, *OutputHash.ToString(), ShaderCodeResource.GetUncompressedSize(), ShaderCodeResource.GetShaderCodeSize(), ShaderCodeResource.Code.GetSize(), OptionalDataSize)
4353   Возвращает ShaderCodeResource
4357 Объявляет — FName ShaderCompressionFormat = GetShaderCompressionFormat();
4358 Если (ShaderCompressionFormat != NAME_None)
4363   Если (ShaderCompressionFormat != GetCompressionFormat())
4365     Если (GetCompressionFormat() != NAME_None)
4367       Вызывает UE_LOGF(LogShaders, Fatal, "Shader %ls is expected to be compressed with %ls, but it is compressed with %ls instead.", *OutputHash.ToString(), *ShaderCompressionFormat.ToString(), *GetCompressionFormat().ToString() )
4373       Возвращает ShaderCodeResource
4377     Вызывает UE_LOGF(LogShaders, Verbose, "Shader %ls is expected to be compressed with %ls, but it arrived uncompressed (size=%d). Assuming compressing made it longer and storing uncompressed.", *OutputHash.ToString(), *ShaderCompressionFormat.ToString(), ShaderCodeWithOptionalData.Num() )
4383   Иначе
4383     Если (ShaderCompressionFormat == NAME_Oodle)
4386       Объявляет — FOodleDataCompression::ECompressor OodleCompressorSetting;
4387       Объявляет — FOodleDataCompression::ECompressionLevel OodleLevelSetting;
4388       Вызывает GetShaderCompressionOodleSettings(OodleCompressorSetting, OodleLevelSetting)
4390       Если (GetOodleCompressor() != OodleCompressorSetting || GetOodleLevel() != OodleLevelSetting)
4392         Вызывает UE_LOGF(LogShaders, Fatal, "Shader %ls is expected to be compressed with Oodle compressor %d level %d, but it is compressed with compressor %d level %d instead.", *OutputHash.ToString(), static_cast<int32>(OodleCompressorSetting), static_cast<int32>(OodleLevelSetting), static_cast<int32>(GetOodleCompressor()), static_cast<int32>(GetOodleLevel()) )
4400         Возвращает ShaderCodeResource
4407 Вызывает ShaderCodeResource.PopulateHeader(UncompressedSize == 0 ? static_cast<int32>(ShaderCodeResource.Code.GetSize()) : UncompressedSize, GetShaderCodeSize(), Frequency)
4408 Возвращает ShaderCodeResource
```

<a id="sym-1521812"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4412 · function

```
FArchive & operator <<(FArchive & Ar,FSharedBuffer & Buffer)
```

Границы Ctags · строки 4412–4437

```
4414 Объявляет — uint64 Len = Buffer.GetSize();
4415 Операция — Ar << Len
4417 Если (Ar.IsLoading())
4419   Вызывает Buffer.Reset()
4421   Если (Len > 0)
4423     Объявляет — FUniqueBuffer BufTmp = FUniqueBuffer::Alloc(Len);
4424     Вызывает Ar.Serialize(BufTmp.GetData(), Len)
4425     Записывает в Buffer значение BufTmp.MoveToShared()
4428 Иначе
4428   Если (Ar.IsSaving())
4430     Если (Len > 0)
4432       Вызывает Ar.Serialize(const_cast<void*>(Buffer.GetData()), Len)
4436 Возвращает Ar
```

<a id="sym-1521813"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4439 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeResource & Resource)
```

Границы Ctags · строки 4439–4445

```
4441 Операция — Ar << Resource.Header
4442 Операция — Ar << Resource.Code
4443 Операция — Ar << Resource.Symbols
4444 Возвращает Ar
```

<a id="sym-1521814"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4447 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCode & Output)
```

Границы Ctags · строки 4447–4476

```
4449 Если (Ar.IsLoading())
4451   Записывает в Output.OptionalDataSize значение -1
4453 Иначе
4455   Вызывает Output.FinalizeShaderCode()
4459 Объявляет — FSharedBuffer& CodeBuffer = Output.ShaderCodeResource.Code;
4460 Операция — Ar << CodeBuffer
4462 Объявляет — FCompressedBuffer& SymbolsBuffer = Output.ShaderCodeResource.Symbols;
4463 Операция — Ar << SymbolsBuffer
4465 Операция — Ar << Output.UncompressedSize
4467 Объявляет — FString CompressionFormatString(Output.CompressionFormat.ToString());
4468 Операция — Ar << CompressionFormatString
4469 Записывает в Output.CompressionFormat значение FName(*CompressionFormatString)
4471 Операция — Ar << reinterpret_cast<uint8&>(Output.OodleCompressor)
4472 Операция — Ar << reinterpret_cast<uint8&>(Output.OodleLevel)
4473 Операция — Ar << Output.ShaderCodeSize
4474 Вызывает checkf(Output.UncompressedSize == 0 || Output.ShaderCodeSize > 0, TEXT("FShaderCode::operator<<(): invalid shader code size for a compressed shader: ShaderCodeSize=%d, UncompressedSize=%d"), Output.ShaderCodeSize, Output.UncompressedSize)
4475 Возвращает Ar
```

<a id="sym-1521815"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4478 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerInput & Input)
```

Границы Ctags · строки 4478–4519

```
4480 Объявляет — auto SerializeName = [&Ar](FName& Name) { FString NameString(Name.ToString()); Ar << NameString; Name = FName(*NameString); };
4488 Операция — Ar << Input.Target
4489 Вызывает SerializeName(Input.ShaderFormat)
4490 Вызывает SerializeName(Input.CompressionFormat)
4491 Вызывает SerializeName(Input.ShaderPlatformName)
4492 Вызывает SerializeName(Input.PreferredShaderCodeFormat)
4493 Операция — Ar << Input.VirtualSourceFilePath
4494 Операция — Ar << Input.EntryPointName
4495 Операция — Ar << Input.ShaderName
4496 Операция — Ar << Input.SupportedHardwareMask
4497 Операция — Ar << Input.UsedOutputs
4500 Операция — Ar << Input.VSDisallowedUniformBufferNames
4501 Операция — Ar << Input.NonVSDisallowedUniformBufferNames
4502 Операция — Ar << Input.DumpDebugInfoRootPath
4503 Операция — Ar << Input.DumpDebugInfoPath
4504 Операция — Ar << Input.DebugInfoFlags
4505 Операция — Ar << Input.DebugExtension
4506 Операция — Ar << Input.DebugGroupName
4507 Операция — Ar << Input.Hash
4508 Вызывает Input.Environment.SerializeCompilationDependencies(Ar)
4509 Операция — Ar << Input.ExtraSettings
4510 Операция — Ar << reinterpret_cast<uint8&>(Input.OodleCompressor)
4511 Операция — Ar << reinterpret_cast<uint8&>(Input.OodleLevel)
4512 Операция — Ar << Input.bCompilingForShaderPipeline
4513 Операция — Ar << Input.bIncludeUsedOutputs
4514 Операция — Ar << Input.bBindlessEnabled
4518 Возвращает Ar
```

<a id="sym-1521816"></a>

## operator <<::__anoncb1cba4b1202

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4481 · function

```
operator <<::__anoncb1cba4b1202(FName& Name)
```

Лямбда AST · строки 4481–4485

```
4480 Захват лямбды — [&Ar]
4482 Объявляет — FString NameString(Name.ToString());
4483 Операция — Ar << NameString
4484 Записывает в Name значение FName(*NameString)
```

<a id="sym-1521817"></a>

## LexToString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4521 · function

```
const TCHAR * LexToString(EShaderCompileJobStatus Status)
```

AST · строки 4521–4536

```
4523 Выбор ветви — switch (Status)
4525   Ветка EShaderCompileJobStatus::Unset
4525     Возвращает TEXT("Unset")
4526   Ветка EShaderCompileJobStatus::Ready
4526     Возвращает TEXT("Ready")
4527   Ветка EShaderCompileJobStatus::Skipped
4527     Возвращает TEXT("Skipped")
4528   Ветка EShaderCompileJobStatus::Cancelled
4528     Возвращает TEXT("Cancelled")
4529   Ветка EShaderCompileJobStatus::PendingDDC
4529     Возвращает TEXT("PendingDDC")
4530   Ветка EShaderCompileJobStatus::Queued
4530     Возвращает TEXT("Queued")
4531   Ветка EShaderCompileJobStatus::Pending
4531     Возвращает TEXT("Pending")
4532   Ветка EShaderCompileJobStatus::Completed
4532     Возвращает TEXT("Completed")
4533   Ветка EShaderCompileJobStatus::Released
4533     Возвращает TEXT("Released")
4534   Ветка default
4534     Возвращает TEXT("(unknown)")
```

<a id="sym-1521818"></a>

## LexToString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4538 · function

```
const TCHAR * LexToString(EShaderCompileJobCompletionMethod Method)
```

AST · строки 4538–4550

```
4540 Выбор ветви — switch (Method)
4542   Ветка EShaderCompileJobCompletionMethod::Unset
4542     Возвращает TEXT("Unset")
4543   Ветка EShaderCompileJobCompletionMethod::CacheHit
4543     Возвращает TEXT("CacheHit")
4544   Ветка EShaderCompileJobCompletionMethod::DdcHit
4544     Возвращает TEXT("DdcHit")
4545   Ветка EShaderCompileJobCompletionMethod::Duplicate
4545     Возвращает TEXT("Duplicate")
4546   Ветка EShaderCompileJobCompletionMethod::LocalExecution
4546     Возвращает TEXT("LocalExecution")
4547   Ветка EShaderCompileJobCompletionMethod::DistributedExecution
4547     Возвращает TEXT("DistributedExecution")
4548   Ветка default
4548     Возвращает TEXT("(unknown)")
```

<a id="sym-1521819"></a>

## FShaderPipelineCompileJob::GetInputHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4552 · function

```
FShaderCompilerInputHash FShaderPipelineCompileJob::GetInputHash()
```

AST · строки 4552–4574

```
4554 Если (bInputHashSet)
4556   Возвращает InputHash
4558 Операция — static_assert(sizeof(FShaderCompilerInputHash) == 32);
4559 Объявляет — int256 CombinedHash = 0u;
4560 Цикл — for (int32 Index = 0; Index < StageJobs.Num(); ++Index)
4562   Если (StageJobs[Index])
4564     Объявляет — const FShaderCompilerInputHash StageHash = StageJobs[Index]->GetInputHash();
4565     Объявляет — const FShaderCompilerInputHash::ByteArray& StageHashBytes = StageHash.GetBytes();
4566     Операция — static_assert(sizeof(StageHashBytes) == sizeof(int256));
4567     Обновляет CombinedHash операцией += с int256(StageHashBytes, sizeof(StageHashBytes))
4571 Записывает в InputHash значение FShaderCompilerInputHash(reinterpret_cast<FShaderCompilerInputHash::ByteArray&>(*CombinedHash.GetBits()))
4572 Записывает в bInputHashSet значение true
4573 Возвращает InputHash
```

<a id="sym-1521820"></a>

## FShaderCommonCompileJob::GetNextJobId

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4579 · function

```
uint32 FShaderCommonCompileJob::GetNextJobId()
```

AST · строки 4579–4587

```
4581 Объявляет — uint32 Id = JobIdCounter.Increment();
4582 Если (Id == UINT_MAX)
4584   Вызывает JobIdCounter.Set(2)
4586 Возвращает Id
```

<a id="sym-1521821"></a>

## FShaderCompileJobKey::ToString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4589 · function

```
FString FShaderCompileJobKey::ToString() const
```

AST · строки 4589–4596

```
4591 Возвращает FString::Printf( TEXT("ShaderType:%s VertexFactoryType:%s PermutationId:%d"), ShaderType ? ShaderType->GetName() : TEXT("None"), VFType ? VFType->GetName() : TEXT("None"), PermutationId)
```

<a id="sym-1521822"></a>

## FShaderVirtualFileContents::FShaderVirtualFileContents

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4603 · function

```
FShaderVirtualFileContents::FShaderVirtualFileContents(const FString * InWide)
```

AST · строки 4603–4605

```
4604 Инициализирует — : Wide(InWide), Ansi(nullptr)
4605 Пустое тело функции.
```

<a id="sym-1521823"></a>

## FShaderVirtualFileContents::FShaderVirtualFileContents

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4607 · function

```
FShaderVirtualFileContents::FShaderVirtualFileContents(const TArray<ANSICHAR> * InAnsi)
```

AST · строки 4607–4609

```
4608 Инициализирует — : Wide(nullptr), Ansi(InAnsi)
4609 Пустое тело функции.
```

<a id="sym-1521824"></a>

## FShaderCompileJob::GetInputHash

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4612 · function

```
FShaderCompilerInputHash FShaderCompileJob::GetInputHash()
```

AST · строки 4612–4671

```
4614 Если (bInputHashSet)
4616   Возвращает InputHash
4619 Объявляет — FMemoryHasherBlake3 Hasher;
4621 Объявляет — FGuid ShaderCacheVersionLocal = UE_SHADER_CACHE_VERSION;
4622 Операция — Hasher << ShaderCacheVersionLocal
4624 Объявляет — uint32 FormatVersion = GetTargetPlatformManagerRef().ShaderFormatVersion(Input.ShaderFormat);
4625 Операция — Hasher << FormatVersion
4627 Операция — Hasher << Input.PreferredShaderCodeFormat
4629 Объявляет — FShaderTarget Target = Input.Target;
4630 Операция — Hasher << Target
4631 Операция — Hasher << Input.EntryPointName
4634 Операция — Hasher << Input.bCompilingForShaderPipeline
4636 Операция — Hasher << Input.bBindlessEnabled
4638 Объявляет — FShaderCompilerEnvironment MergedEnvironment = Input.Environment;
4639 Если (Input.SharedEnvironment)
4641   Вызывает MergedEnvironment.Merge(*Input.SharedEnvironment)
4643 Вызывает MergedEnvironment.SerializeCompilationDependencies(Hasher)
4645 Объявляет — auto HashDirectives = [&Hasher](const FString* Directive) { check(Directive && !Directive->IsEmpty()); // const_cast due to serialization API requiring non-const. better than not having const correctness in the API. Hasher << const_cast<FString&>(*Directive); };
4652 Вызывает PreprocessOutput.VisitDirectives(HashDirectives)
4654 Операция — Hasher << PreprocessOutput.EditSource()
4655 Если (SecondaryPreprocessOutput.IsValid())
4657   Операция — Hasher << SecondaryPreprocessOutput->EditSource()
4660 Если (Input.RootParametersStructure)
4662   Объявляет — FBlake3Hash LayoutSignature = Input.RootParametersStructure->GetLayoutSignature();
4663   Операция — Hasher << LayoutSignature
4666 Записывает в InputHash значение Hasher.Finalize()
4668 Записывает в bInputHashSet значение true
4669 Записывает в Input.Hash значение InputHash
4670 Возвращает InputHash
```

<a id="sym-1521825"></a>

## FShaderCompileJob::GetInputHash::__anoncb1cba4b1302

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4646 · function

```
FShaderCompileJob::GetInputHash::__anoncb1cba4b1302(const FString* Directive)
```

Лямбда AST · строки 4646–4650

```
4645 Захват лямбды — [&Hasher]
4647 Вызывает check(Directive && !Directive->IsEmpty())
4649 Операция — Hasher << const_cast<FString&>(*Directive)
```

<a id="sym-1521826"></a>

## FShaderCompileJob::SerializeOutput

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4673 · function

```
void FShaderCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx,int32 CodeIndex)
```

AST · строки 4673–4722

```
4675 Записывает в Output.bSerializingForCache значение true
4676 Объявляет — FArchive& Ar = Ctx.GetMainArchive();
4677 Объявляет — bool bIsSaving = Ar.IsSaving();
4678 Объявляет — bool bIsLoading = Ar.IsLoading();
4685 Объявляет — const EShaderFrequency PreSaveFrequency = bIsSaving ? Output.Target.GetFrequency() : SF_NumFrequencies;
4687 Операция — Ar << Output
4689 Объявляет — FShaderCodeResource CodeResource;
4690 Если (bIsSaving)
4692   Записывает в CodeResource значение Output.GetFinalizedCodeResource()
4695 Вызывает check(Ctx.EnableCustomCodeSerialize())
4696 Вызывает Ctx.SerializeCode(CodeResource, CodeIndex)
4698 Если (bIsSaving)
4700   Объявляет — const EShaderFrequency HeaderFrequency = CodeResource.GetFrequency();
4701   Объявляет — const EShaderFrequency CurrentFrequency = Output.Target.GetFrequency();
4702   Объявляет — const EShaderFrequency InputFrequency = Input.Target.GetFrequency();
4703   Вызывает checkf(PreSaveFrequency == HeaderFrequency && PreSaveFrequency == CurrentFrequency && PreSaveFrequency == InputFrequency, TEXT("Inconsistent shader code cache record being written. PreSave=%s Header=%s Current=%s Input=%s, InputHash=%s, OutputHash=%s"), GetShaderFrequencyString(PreSaveFrequency), GetShaderFrequencyString(HeaderFrequency), GetShaderFrequencyString(CurrentFrequency), GetShaderFrequencyString(InputFrequency), *LexToString(InputHash), *Output.OutputHash.ToString())
4712 Вызывает Output.SetCodeFromResource(MoveTemp(CodeResource))
4715 Вызывает checkf(!Output.bSucceeded || Output.OutputHash != FShaderHash(), TEXT("Successful compile job does not have an OutputHash generated."))
4716 Вызывает checkf(Output.Target == Input.Target, TEXT("Output FShaderTarget does not match the input struct; incorrect results associated with job?"))
4718 Если (bIsLoading)
4720   Записывает в bSucceeded значение Output.bSucceeded
```

<a id="sym-1521827"></a>

## FShaderCompileJob::OnComplete

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4724 · function

```
void FShaderCompileJob::OnComplete(FShaderDebugDataContext & Ctx)
```

AST · строки 4724–4835

```
4726 Объявляет — const IShaderFormat* ShaderFormat = nullptr;
4727 Объявляет — FCompressedBuffer SymbolsBuffer = Output.bSucceeded ? Output.GetFinalizedCodeResource().GetSymbolsBuffer() : FCompressedBuffer();
4728 Объявляет — bool bHasSecondary = SecondaryOutput.IsValid();
4730 Объявляет — const bool bHasSymbols = SymbolsBuffer.GetRawSize() > 0;
4731 Если (bHasSymbols || Input.DumpDebugInfoEnabled() || bHasSecondary)
4735   Записывает в ShaderFormat значение GetTargetPlatformManagerRef().FindShaderFormat(Input.ShaderFormat)
4740 Если (!Input.Environment.CompilerFlags.Contains(CFLAG_DisableSourceStripping))
4742   Вызывает PreprocessOutput.RemapErrors(Output)
4743   Если (bHasSecondary)
4745     Вызывает check(SecondaryPreprocessOutput.IsValid())
4746     Вызывает SecondaryPreprocessOutput->RemapErrors(*SecondaryOutput)
4750 Если (bHasSecondary)
4752   Вызывает check(ShaderFormat)
4755   Объявляет — FStringView SecondaryName = ShaderFormat->GetSecondaryCompileName();
4756   Если (!SecondaryName.IsEmpty())
4758     Объявляет — TStringBuilder<128> Prefix;
4759     Операция — Prefix << "(" << SecondaryName << ") "
4760     Перебор — for (FShaderCompilerError& Error : SecondaryOutput->Errors)
4762       Вызывает Error.StrippedErrorMessage.InsertAt(0, Prefix.ToString())
4765   Вызывает Output.Errors.Append(SecondaryOutput->Errors)
4768 Если (Input.NeedsOriginalShaderSource())
4771   Вызывает PreprocessOutput.DecompressCode()
4772   Если (SecondaryPreprocessOutput.IsValid())
4774     Вызывает SecondaryPreprocessOutput->DecompressCode()
4778 Объявляет — auto AppendPreprocessInfo = [this](const FShaderPreprocessOutput& InPreprocessOutput) { // intentionally adding to main output's diagnostic data array and preprocess time here; at this point // outputs are already merged and we want to store the merged results of both of these in the cache. Output.PreprocessTime += InPreprocessOutput.PreprocessTime; Output.ShaderDiagnosticDatas.Append(InPreprocessOutput.GetDiagnosticDatas()); };
4786 Вызывает AppendPreprocessInfo(PreprocessOutput)
4787 Если (SecondaryPreprocessOutput.IsValid())
4789   Вызывает AppendPreprocessInfo(*SecondaryPreprocessOutput)
4797 Если (Input.DumpDebugInfoEnabled())
4799   Объявляет — bool bShouldDump = CVarDumpDebugInfoForCacheHits.GetValueOnAnyThread() || !JobStatusPtr->WasCompilationSkipped();
4801   Вызывает check(ShaderFormat)
4802   Если (!PreprocessOutput.bSucceeded)
4805     Вызывает ShaderFormat->OutputDebugDataMinimal(Input, Ctx)
4807   Иначе
4807     Если (bShouldDump)
4811       Если (SecondaryPreprocessOutput.IsValid() && SecondaryOutput.IsValid())
4813         Вызывает ShaderFormat->OutputDebugData(Input, PreprocessOutput, *SecondaryPreprocessOutput, Output, *SecondaryOutput, Ctx)
4815       Иначе
4817         Вызывает ShaderFormat->OutputDebugData(Input, PreprocessOutput, Output, Ctx)
4821   Если (bShouldDump && !Ctx.bIsPipeline)
4826     Вызывает FShaderCompileWorkerUtil::DumpDebugCompileInput(*this, Ctx)
4830 Если (bHasSymbols)
4832   Вызывает check(ShaderFormat)
4833   Вызывает ShaderFormat->NotifyShaderCompiled(SymbolsBuffer, Input.ShaderFormat, Input.GenerateDebugInfo())
```

<a id="sym-1521828"></a>

## FShaderCompileJob::OnComplete::__anoncb1cba4b1402

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4779 · function

```
FShaderCompileJob::OnComplete::__anoncb1cba4b1402(const FShaderPreprocessOutput& InPreprocessOutput)
```

Лямбда AST · строки 4779–4784

```
4778 Захват лямбды — [this]
4782 Обновляет Output.PreprocessTime операцией += с InPreprocessOutput.PreprocessTime
4783 Вызывает Output.ShaderDiagnosticDatas.Append(InPreprocessOutput.GetDiagnosticDatas())
```

<a id="sym-1521829"></a>

## FShaderCompileJob::AppendDebugName

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4837 · function

```
void FShaderCompileJob::AppendDebugName(FStringBuilderBase & OutName) const
```

AST · строки 4837–4840

```
4839 Операция — OutName << (Input.DumpDebugInfoPath.IsEmpty() ? Input.DebugGroupName : Input.DumpDebugInfoPath)
```

<a id="sym-1521830"></a>

## DumpShaderCompileJobArtifact

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4842 · function

```
void DumpShaderCompileJobArtifact(FShaderCompileJob & Job,const TCHAR * InFilename)
```

AST · строки 4842–4851

```
4845 Объявляет — const FString DebugInfoPath = Job.Input.GetOrCreateShaderDebugInfoPath();
4846 Объявляет — const FString JobDumpFilename = FPaths::Combine(DebugInfoPath, InFilename);
4847 Если (TUniquePtr<FArchive> JobDumpFile = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*JobDumpFilename)))
4849   Вызывает Job.SerializeArtifact(*JobDumpFile)
```

<a id="sym-1521831"></a>

## FShaderCompileJob::SerializeWorkerOutput

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4853 · function

```
void FShaderCompileJob::SerializeWorkerOutput(FArchive & Ar)
```

Передаёт управление SerializeWorkerOutputInner с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 4853–4856

```
4855 Вызывает SerializeWorkerOutputInner(Ar)
```

<a id="sym-1521832"></a>

## FShaderCompileJob::SerializeWorkerOutputInner

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4858 · function

```
void FShaderCompileJob::SerializeWorkerOutputInner(FArchive & Ar,bool bSerializeForArtifact)
```

AST · строки 4858–4915

```
4860 Операция — Ar << Output
4862 Объявляет — bool bSecondaryOutput = SecondaryOutput.IsValid();
4863 Операция — Ar << bSecondaryOutput
4865 Если (!bSerializeForArtifact)
4867   Если (!ensureMsgf(Output.ValidateInputHash == Input.Hash, TEXT("Output.ValidateInputHash does not match Input.Hash; incorrect results associated with job?")))
4869     Вызывает DumpShaderCompileJobArtifact(*this, TEXT("ShaderCompileJob-InputHashMismatch"))
4870     Вызывает UE_LOGF(LogShaders, Fatal, "Cannot continue serializing shader compile jobs after input hash mismatch in primary output")
4874 Записывает в Output.ValidateInputHash значение FShaderCompilerInputHash()
4876 Если (bSecondaryOutput)
4878   Если (Ar.IsLoading())
4880     Записывает в SecondaryOutput значение MakeUnique<FShaderCompilerOutput>()
4882   Операция — Ar << *SecondaryOutput
4883   Если (!bSerializeForArtifact)
4885     Если (!ensureMsgf(SecondaryOutput->ValidateInputHash == Input.Hash, TEXT("SecondaryOutput.ValidateInputHash does not match Input.Hash; incorrect results associated with job?")))
4887       Вызывает DumpShaderCompileJobArtifact(*this, TEXT("ShaderCompileJob-SecondaryOutput-InputHashMismatch"))
4888       Вызывает UE_LOGF(LogShaders, Fatal, "Cannot continue serializing shader compile jobs after input hash mismatch in secondary output")
4892   Записывает в SecondaryOutput->ValidateInputHash значение FShaderCompilerInputHash()
4895 Объявляет — bool bSucceededTemp = (bool)bSucceeded;
4896 Операция — Ar << bSucceededTemp
4897 Записывает в bSucceeded значение bSucceededTemp
4899 Если (!bSerializeForArtifact)
4901   Если (!ensureMsgf(Output.Target == Input.Target, TEXT("Output FShaderTarget does not match the input struct; incorrect results associated with job?")))
4903     Вызывает DumpShaderCompileJobArtifact(*this, TEXT("ShaderCompileJob-ShaderTargetMismatch"))
4904     Вызывает UE_LOGF(LogShaders, Fatal, "Cannot continue serializing shader compile jobs after target mismatch in primary output")
4906   Если (bSecondaryOutput)
4908     Если (!ensureMsgf(SecondaryOutput->Target == Input.Target, TEXT("SecondaryOutput FShaderTarget does not match the input struct; incorrect results associated with job?")))
4910       Вызывает DumpShaderCompileJobArtifact(*this, TEXT("ShaderCompileJob-SecondaryOutput-ShaderTargetMismatch"))
4911       Вызывает UE_LOGF(LogShaders, Fatal, "Cannot continue serializing shader compile jobs after target mismatch in secondary output")
```

<a id="sym-1521833"></a>

## FShaderCompileJob::SerializeWorkerInput

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4917 · function

```
void FShaderCompileJob::SerializeWorkerInput(FArchive & Ar)
```

AST · строки 4917–4934

```
4919 Операция — Ar << Input
4921 Операция — Ar << PreprocessOutput
4923 Объявляет — bool bSecondaryPreprocessOutput = SecondaryPreprocessOutput.IsValid();
4924 Операция — Ar << bSecondaryPreprocessOutput
4926 Если (bSecondaryPreprocessOutput)
4928   Если (Ar.IsLoading())
4930     Записывает в SecondaryPreprocessOutput значение MakeUnique<FShaderPreprocessOutput>()
4932   Операция — Ar << *SecondaryPreprocessOutput
```

<a id="sym-1521834"></a>

## FShaderCompileJob::SerializeWorkerInputNoSource

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4936 · function

```
void FShaderCompileJob::SerializeWorkerInputNoSource(FArchive & Ar)
```

AST · строки 4936–4957

```
4938 Объявляет — FShaderSource SourceTemp = MoveTemp(PreprocessOutput.PreprocessedSource);
4939 Объявляет — bool bHasSecondary = SecondaryPreprocessOutput.IsValid();
4940 Объявляет — FShaderSource SecondarySourceTemp = bHasSecondary ? MoveTemp(SecondaryPreprocessOutput->PreprocessedSource) : FShaderSource();
4944 Записывает в PreprocessOutput.PreprocessedSource.DecompressedCharCount значение SourceTemp.DecompressedCharCount
4945 Если (bHasSecondary)
4947   Записывает в SecondaryPreprocessOutput->PreprocessedSource.DecompressedCharCount значение SecondarySourceTemp.DecompressedCharCount
4950 Вызывает SerializeWorkerInput(Ar)
4952 Записывает в PreprocessOutput.PreprocessedSource значение MoveTemp(SourceTemp)
4953 Если (bHasSecondary)
4955   Записывает в SecondaryPreprocessOutput->PreprocessedSource значение MoveTemp(SecondarySourceTemp)
```

<a id="sym-1521835"></a>

## FShaderCompileJob::SerializeArtifact

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4959 · function

```
void FShaderCompileJob::SerializeArtifact(FArchive & Ar)
```

AST · строки 4959–4965

```
4961 Вызывает SerializeWorkerInput(Ar)
4963 Объявляет — constexpr bool bSerializeForArtifact = true;
4964 Вызывает SerializeWorkerOutputInner(Ar, bSerializeForArtifact)
```

<a id="sym-1521836"></a>

## FShaderCompileJob::GetFinalSourceView

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4967 · function

```
FStringView FShaderCompileJob::GetFinalSourceView() const
```

AST · строки 4967–4982

```
4972 Если (Input.ExtraSettings.bExtractShaderSource)
4976   Возвращает Output.ModifiedShaderSource.IsEmpty() ? PreprocessOutput.GetUnstrippedSourceView() : FStringView(Output.ModifiedShaderSource)
4978 Иначе
4980   Возвращает FStringView()
```

<a id="sym-1521837"></a>

## FShaderCompileJob::AppendDiagnostics

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4984 · function

```
void FShaderCompileJob::AppendDiagnostics(FString & OutDiagnostics,int32 InJobIndex,int32 InNumJobs,const TCHAR * Indentation) const
```

AST · строки 4984–4994

```
4986 Если (!OutDiagnostics.IsEmpty())
4988   Вызывает OutDiagnostics.AppendChar(TEXT('\n'))
4990 Вызывает OutDiagnostics.Appendf( TEXT("%sJob [%d/%d]: %s (PermutationId=%d)"), Indentation == nullptr ? TEXT("") : Indentation, InJobIndex + 1, InNumJobs, *Input.GenerateShaderName(), Key.PermutationId )
```

<a id="sym-1521838"></a>

## FShaderPipelineCompileJob::FShaderPipelineCompileJob

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 4996 · function

```
FShaderPipelineCompileJob::FShaderPipelineCompileJob(int32 NumStages)
```

AST · строки 4996–5010

```
4997 Инициализирует — : FShaderCommonCompileJob(Type, 0u, 0u, EShaderCompileJobPriority::Num)
4999 Вызывает StageJobs.Empty(NumStages)
5000 Цикл — for (int32 StageIndex = 0; StageIndex < NumStages; ++StageIndex)
5002   Вызывает StageJobs.Add(new FShaderCompileJob())
5005 Если (StageJobs.Num())
5008   Записывает в StageJobs[0]->Input.bCompilingForShaderPipeline значение true
```

<a id="sym-1521839"></a>

## FShaderPipelineCompileJob::FShaderPipelineCompileJob

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5012 · function

```
FShaderPipelineCompileJob::FShaderPipelineCompileJob(uint32 InHash,uint32 InId,EShaderCompileJobPriority InPriroity,const FShaderPipelineCompileJobKey & InKey)
```

AST · строки 5012–5029

```
5012 Инициализирует — : FShaderCommonCompileJob(Type, InHash, InId, InPriroity), Key(InKey)
5016 Объявляет — const auto& Stages = InKey.ShaderPipeline->GetStages();
5017 Вызывает StageJobs.Empty(Stages.Num())
5018 Перебор — for (const FShaderType* ShaderType : Stages)
5020   Объявляет — const FShaderCompileJobKey StageKey(ShaderType, InKey.Platform, InKey.VFType, InKey.PermutationId);
5021   Вызывает StageJobs.Add(new FShaderCompileJob(StageKey.MakeHash(InId), InId, InPriroity, StageKey))
5024 Если (StageJobs.Num())
5027   Записывает в StageJobs[0]->Input.bCompilingForShaderPipeline значение true
```

<a id="sym-1521840"></a>

## FShaderPipelineCompileJob::SerializeOutput

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5031 · function

```
void FShaderPipelineCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx)
```

AST · строки 5031–5047

```
5033 Объявляет — bool bAllStagesSucceeded = true;
5035 Вызывает Ctx.ReserveCode(StageJobs.Num())
5037 Цикл — for (int32 Index = 0, Num = StageJobs.Num(); Index < Num; ++Index)
5039   Вызывает StageJobs[Index]->SerializeOutput(Ctx, Index)
5040   Записывает в bAllStagesSucceeded значение bAllStagesSucceeded && StageJobs[Index]->bSucceeded
5043 Если (Ctx.GetMainArchive().IsLoading())
5045   Записывает в bSucceeded значение bAllStagesSucceeded
```

<a id="sym-1521841"></a>

## FShaderPipelineCompileJob::OnComplete

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5049 · function

```
void FShaderPipelineCompileJob::OnComplete(FShaderDebugDataContext & Ctx)
```

AST · строки 5049–5093

```
5051 Записывает в Ctx.bIsPipeline значение true
5052 Цикл — for (int32 Index = 0, Num = StageJobs.Num(); Index < Num; ++Index)
5054   Вызывает StageJobs[Index]->OnComplete(Ctx)
5057 Объявляет — bool bShouldDump = !Ctx.DebugSourceFiles.IsEmpty() && (CVarDumpDebugInfoForCacheHits.GetValueOnAnyThread() || !JobStatusPtr->WasCompilationSkipped());
5058 Если (bShouldDump)
5061   Объявляет — int32 DebugSourceIndex = 0, DebugSourceCount = Ctx.DebugSourceFiles.Num();
5062   Объявляет — TArray<const FShaderCompileJob*> MissingStages;
5063   Цикл — for (int32 Index = 0, Num = StageJobs.Num(); Index < Num; ++Index)
5065     Объявляет — FShaderCompileJob* StageJob = StageJobs[Index];
5066     Если (DebugSourceIndex >= DebugSourceCount || (Ctx.DebugSourceFiles[DebugSourceIndex++].Key != StageJob->Input.Target.GetFrequency()))
5068       Вызывает MissingStages.Add(StageJob)
5069       Переходит к следующей итерации — continue;
5072     Если (StageJob->SecondaryPreprocessOutput.IsValid() && (DebugSourceIndex >= DebugSourceCount || (Ctx.DebugSourceFiles[DebugSourceIndex++].Key != StageJob->Input.Target.GetFrequency())))
5074       Вызывает MissingStages.Add(StageJob)
5078   Если (MissingStages.IsEmpty())
5080     Вызывает FShaderCompileWorkerUtil::DumpDebugCompileInput(*this, Ctx)
5082   Иначе
5084     Объявляет — FString MissingStagesStr = FString::JoinBy(MissingStages, TEXT("\n"), [](const FShaderCompileJob* StageJob) { bool bDebugInfoEnabled = StageJob->Input.DumpDebugInfoEnabled(); return FString::Printf(TEXT("%s (debug info %s)"), *StageJob->Input.DebugGroupName, (bDebugInfoEnabled ? TEXT("enabled") : TEXT("disabled"))); } );
5090     Вызывает UE_LOGF(LogShaders, Warning, "Cannot dump debug compile input for pipeline job; the following stage job(s) failed to dump source files: \n%ls", *MissingStagesStr)
```

<a id="sym-1521842"></a>

## FShaderPipelineCompileJob::OnComplete::__anoncb1cba4b1502

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5085 · function

```
FShaderPipelineCompileJob::OnComplete::__anoncb1cba4b1502(const FShaderCompileJob* StageJob)
```

Лямбда AST · строки 5085–5088

```
5084 Захват лямбды — []
5086 Объявляет — bool bDebugInfoEnabled = StageJob->Input.DumpDebugInfoEnabled();
5087 Возвращает FString::Printf(TEXT("%s (debug info %s)"), *StageJob->Input.DebugGroupName, (bDebugInfoEnabled ? TEXT("enabled") : TEXT("disabled")))
```

<a id="sym-1521843"></a>

## FShaderPipelineCompileJob::AppendDebugName

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5095 · function

```
void FShaderPipelineCompileJob::AppendDebugName(FStringBuilderBase & OutName) const
```

AST · строки 5095–5104

```
5097 Операция — OutName << "Pipeline Job\n"
5098 Цикл — for (int32 Index = 0, Num = StageJobs.Num(); Index < Num; ++Index)
5100   Операция — OutName << "    Stage " << Index << ": "
5101   Вызывает StageJobs[Index]->AppendDebugName(OutName)
5102   Операция — OutName << TEXT("\n")
```

<a id="sym-1521844"></a>

## FShaderPipelineCompileJob::AppendDiagnostics

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5106 · function

```
void FShaderPipelineCompileJob::AppendDiagnostics(FString & OutDiagnostics,int32 InJobIndex,int32 InNumJobs,const TCHAR * Indentation) const
```

AST · строки 5106–5122

```
5108 Объявляет — FString NewIndentation = Indentation == nullptr ? TEXT("") : Indentation;
5109 Если (!OutDiagnostics.IsEmpty())
5111   Вызывает OutDiagnostics.AppendChar(TEXT('\n'))
5113 Вызывает OutDiagnostics.Appendf( TEXT("%sPipeline Job [%d/%d] (PermutationId=%d):"), *NewIndentation, InJobIndex + 1, InNumJobs, Key.PermutationId )
5117 Обновляет NewIndentation операцией += с TEXT("  ")
5118 Цикл — for (int32 StageJobIndex = 0; StageJobIndex < StageJobs.Num(); ++StageJobIndex)
5120   Вызывает StageJobs[StageJobIndex]->AppendDiagnostics(OutDiagnostics, StageJobIndex, StageJobs.Num(), *NewIndentation)
```

<a id="sym-1521845"></a>

## GetCompilerFlagsDictionary

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5124 · function

```
const TMap<FString,ECompilerFlags> & GetCompilerFlagsDictionary()
```

Границы Ctags с фрагментами · строки 5124–5132

```
5126 Объявляет — static const TMap<FString, ECompilerFlags> CompilerFlagsDictionary = { #define SHADER_COMPILER_FLAGS_ENTRY(Name) { TEXT(#Name), CFLAG_##Name }, #include "ShaderCompilerFlags.inl" }; return CompilerFlagsDictionary;
```

<a id="sym-1521846"></a>

## LexFromString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5134 · function

```
void LexFromString(ECompilerFlags & OutValue,const TCHAR * InString)
```

AST · строки 5134–5144

```
5136 Если (const ECompilerFlags* Flag = GetCompilerFlagsDictionary().Find(InString))
5138   Записывает в OutValue значение *Flag
5140 Иначе
5142   Записывает в OutValue значение CFLAG_Max
```

<a id="sym-1521847"></a>

## LexToString

Source/Runtime/RenderCore/Private/ShaderCore.cpp, строка 5146 · function

```
const TCHAR * LexToString(ECompilerFlags InValue)
```

AST · строки 5146–5156

```
5148 Если (const FString* String = GetCompilerFlagsDictionary().FindKey(InValue))
5150   Возвращает **String
5152 Иначе
5154   Возвращает nullptr
```

<a id="sym-1521848"></a>

## ConvertToNativePlatformAbsolutePath

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 27 · function

```
FString ConvertToNativePlatformAbsolutePath(const TCHAR * InPath)
```

AST · строки 27–32

```
29 Объявляет — FString Path = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(InPath);
30 Вызывает FPaths::MakePlatformFilename(Path)
31 Возвращает Path
```

<a id="sym-1521849"></a>

## FShaderDiagnosticInfo::AddAndProcessErrorsForFailedJobFiltered

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 34 · function

```
int32 FShaderDiagnosticInfo::AddAndProcessErrorsForFailedJobFiltered(FShaderCompileJob & CurrentJob,const TCHAR * FilterMessage)
```

AST · строки 34–137

```
36 Объявляет — int32 NumAddedErrors = 0;
38 Объявляет — bool bReportedDebugInfo = false;
40 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CurrentJob.Output.Errors.Num(); ErrorIndex++)
42   Объявляет — FShaderCompilerError& CurrentError = CurrentJob.Output.Errors[ErrorIndex];
43   Объявляет — FString CurrentErrorString = CurrentError.GetErrorString();
46   Если (UE_LOG_ACTIVE(LogShaders, Log) || FilterMessage == nullptr || CurrentError.StrippedErrorMessage.Contains(FilterMessage))
49     Вызывает CurrentError.ExtractSourceLocation()
52     Если (CurrentError.ErrorVirtualFilePath == TEXT("/Engine/Generated/Material.ush"))
57       Записывает в CurrentError.ErrorVirtualFilePath значение TEXT("/Engine/Private/MaterialTemplate.ush")
59     Иначе
59       Если (CurrentError.ErrorVirtualFilePath.Contains(TEXT("memory")))
61         Вызывает check(CurrentJob.Key.ShaderType)
65         Записывает в CurrentError.ErrorVirtualFilePath значение FString(CurrentJob.Key.ShaderType->GetShaderFilename())
67       Иначе
67         Если (CurrentError.ErrorVirtualFilePath == TEXT("/Engine/Generated/VertexFactory.ush"))
70           Вызывает check(CurrentJob.Key.VFType)
71           Записывает в CurrentError.ErrorVirtualFilePath значение FString(CurrentJob.Key.VFType->GetShaderFilename())
73         Иначе
73           Если (CurrentError.ErrorVirtualFilePath == TEXT("/Engine/Generated/VertexFactoryFwd.ush"))
76             Вызывает check(CurrentJob.Key.VFType)
77             Вызывает check(CurrentJob.Key.VFType->IncludesFwdShaderFile())
78             Записывает в CurrentError.ErrorVirtualFilePath значение FString(CurrentJob.Key.VFType->GetShaderFwdFilename())
80           Иначе
80             Если (CurrentError.ErrorVirtualFilePath == TEXT("") && CurrentJob.Key.ShaderType)
83               Записывает в CurrentError.ErrorVirtualFilePath значение FString(CurrentJob.Key.ShaderType->GetShaderFilename())
86     Объявляет — uint32 ErrorHash = GetTypeHash(CurrentErrorString);
87     Если (!UniqueErrorHashes.Contains(ErrorHash))
90       Объявляет — FString UniqueErrorPrefix;
93       Если (!GIsBuildMachine && !bReportedDebugInfo && CurrentJob.Input.DumpDebugInfoPath.Len() > 0)
95         Объявляет — const FString DebugInfoPath = ConvertToNativePlatformAbsolutePath(*CurrentJob.Input.DumpDebugInfoPath);
96         Обновляет UniqueErrorPrefix операцией += с FString::Printf(TEXT("Shader debug info dumped to: \"%s\"\n\n"), *DebugInfoPath)
97         Записывает в bReportedDebugInfo значение true
100       Объявляет — TArray<FShaderCompilerError> SecondaryErrorsFromFilePath;
101       Объявляет — const FString ShaderFilePath = ConvertToNativePlatformAbsolutePath(*CurrentError.GetShaderSourceFilePath(&SecondaryErrorsFromFilePath));
102       Объявляет — const FString ShaderErrorLineString = CurrentError.ErrorLineString.IsEmpty() ? TEXT("0") : *CurrentError.ErrorLineString;
103       Если (CurrentJob.Key.ShaderType)
106         Обновляет UniqueErrorPrefix операцией += с FString::Printf(TEXT("%s(%s): Shader %s, Permutation %d, VF %s:\n\t"), *ShaderFilePath, *ShaderErrorLineString, CurrentJob.Key.ShaderType->GetName(), CurrentJob.Key.PermutationId, CurrentJob.Key.VFType ? CurrentJob.Key.VFType->GetName() : TEXT("None"))
113       Иначе
115         Обновляет UniqueErrorPrefix операцией += с FString::Printf(TEXT("%s(%s): "), *ShaderFilePath, *ShaderErrorLineString)
121       Перебор — for (const FShaderCompilerError& SecondaryError : SecondaryErrorsFromFilePath)
123         Объявляет — FString SecondaryErrorString = SecondaryError.GetErrorString();
124         Вызывает CurrentErrorString.AppendChar(TEXT('\n'))
125         Вызывает CurrentErrorString.Append(SecondaryErrorString)
128       Вызывает UniqueErrorHashes.Add(ErrorHash)
129       Вызывает UniqueErrors.Add(UniqueErrorPrefix + CurrentErrorString)
130       Вызывает ErrorJobs.AddUnique(&CurrentJob)
132     Операция — ++NumAddedErrors
136 Возвращает NumAddedErrors
```

<a id="sym-1521850"></a>

## GetSingleJobCompilationDump

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 139 · function

```
FString GetSingleJobCompilationDump(const FShaderCompileJob * SingleJob)
```

AST · строки 139–153

```
141 Если (!SingleJob)
143   Возвращает TEXT("Internal error, not a Job!")
145 Объявляет — FString String = SingleJob->Input.GenerateShaderName();
146 Если (SingleJob->Key.VFType)
148   Обновляет String операцией += с FString::Printf(TEXT(" VF '%s'"), SingleJob->Key.VFType->GetName())
150 Обновляет String операцией += с FString::Printf(TEXT(" Type '%s'"), SingleJob->Key.ShaderType->GetName())
151 Обновляет String операцией += с FString::Printf(TEXT(" '%s' Entry '%s' Permutation %i "), *SingleJob->Input.VirtualSourceFilePath, *SingleJob->Input.EntryPointName, SingleJob->Key.PermutationId)
152 Возвращает String
```

<a id="sym-1521851"></a>

## IsShaderDevelopmentModeEnabled

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 155 · function

```
bool IsShaderDevelopmentModeEnabled()
```

AST · строки 155–158

```
157 Возвращает (CVarShaderDevelopmentMode.GetValueOnAnyThread() != 0)
```

<a id="sym-1521852"></a>

## ShouldShowShaderWarnings

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 160 · function

```
bool ShouldShowShaderWarnings()
```

AST · строки 160–166

```
165 Возвращает (CVarShowShaderWarnings.GetValueOnAnyThread() != 0) || IsShaderDevelopmentModeEnabled()
```

<a id="sym-1521853"></a>

## AreDiagnosticMessagesForced

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 169 · function

```
bool AreDiagnosticMessagesForced(const FShaderCommonCompileJob & InJob)
```

AST · строки 169–179

```
171 Объявляет — bool bOutAreDiagnosticMessagesForced = false;
172 Вызывает InJob.ForEachSingleShaderJob([&bOutAreDiagnosticMessagesForced](const FShaderCompileJob& SingleJob) { if (SingleJob.Output.bForceLogDiagnosticMessages) { bOutAreDiagnosticMessagesForced = true; } })
178 Возвращает bOutAreDiagnosticMessagesForced
```

<a id="sym-1521854"></a>

## AreDiagnosticMessagesForced::__anon33e45a3a0102

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 172 · function

```
AreDiagnosticMessagesForced::__anon33e45a3a0102(const FShaderCompileJob& SingleJob)
```

Лямбда AST · строки 172–177

```
172 Захват лямбды — [&bOutAreDiagnosticMessagesForced]
173 Если (SingleJob.Output.bForceLogDiagnosticMessages)
175   Записывает в bOutAreDiagnosticMessagesForced значение true
```

<a id="sym-1521855"></a>

## FShaderDiagnosticInfo::FShaderDiagnosticInfo

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 181 · function

```
FShaderDiagnosticInfo::FShaderDiagnosticInfo(const TArray<FShaderCommonCompileJobPtr> & Jobs)
```

AST · строки 181–207

```
184 Перебор — for (const FShaderCommonCompileJobPtr& Job : Jobs)
186   Если (!Job->bSucceeded)
188     Вызывает AddAndProcessErrorsForJob(*Job)
190   Иначе
190     Если (ShouldShowShaderWarnings() || AreDiagnosticMessagesForced(*Job))
192       Вызывает AddWarningsForJob(*Job)
196 Перебор — for (EShaderPlatform ErrorPlatform : ErrorPlatforms)
198   Если (TargetShaderPlatformString.IsEmpty())
200     Записывает в TargetShaderPlatformString значение FDataDrivenShaderPlatformInfo::GetName(ErrorPlatform).ToString()
202   Иначе
204     Обновляет TargetShaderPlatformString операцией += с FString(", ") + FDataDrivenShaderPlatformInfo::GetName(ErrorPlatform).ToString()
```

<a id="sym-1521856"></a>

## FShaderDiagnosticInfo::AddAndProcessErrorsForJob

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 209 · function

```
void FShaderDiagnosticInfo::AddAndProcessErrorsForJob(FShaderCommonCompileJob & Job)
```

AST · строки 209–231

```
211 Вызывает Job.ForEachSingleShaderJob([this](FShaderCompileJob& Job) { ErrorPlatforms.AddUnique((EShaderPlatform)Job.Input.Target.Platform); if (Job.Output.Errors.Num() == 0) { // Job hard crashed FString InternalErrorStr = FString::Printf(TEXT("Internal Error!\n\t%s"), *GetSingleJobCompilationDump(&Job)); UniqueErrors.Add(InternalErrorStr); UniqueErrorHashes.Add(GetTypeHash(InternalErrorStr)); } // If we filter all error messages because they are interpreted as warnings, we have to assume all error messages are in fact errors and not warnings. // In that case, add jobs again without a filter; e.g. when the stripped message starts with "Internal exception". if (AddAndProcessErrorsForFailedJobFiltered(Job, TEXT("error")) == 0) { AddAndProcessErrorsForFailedJobFiltered(Job, nullptr); } })
```

<a id="sym-1521857"></a>

## FShaderDiagnosticInfo::AddAndProcessErrorsForJob::__anon33e45a3a0202

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 212 · function

```
FShaderDiagnosticInfo::AddAndProcessErrorsForJob::__anon33e45a3a0202(FShaderCompileJob& Job)
```

Лямбда AST · строки 212–230

```
211 Захват лямбды — [this]
213 Вызывает ErrorPlatforms.AddUnique((EShaderPlatform)Job.Input.Target.Platform)
215 Если (Job.Output.Errors.Num() == 0)
218   Объявляет — FString InternalErrorStr = FString::Printf(TEXT("Internal Error!\n\t%s"), *GetSingleJobCompilationDump(&Job));
219   Вызывает UniqueErrors.Add(InternalErrorStr)
220   Вызывает UniqueErrorHashes.Add(GetTypeHash(InternalErrorStr))
225 Если (AddAndProcessErrorsForFailedJobFiltered(Job, TEXT("error")) == 0)
227   Вызывает AddAndProcessErrorsForFailedJobFiltered(Job, nullptr)
```

<a id="sym-1521858"></a>

## FShaderDiagnosticInfo::AddWarningsForJob

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 233 · function

```
void FShaderDiagnosticInfo::AddWarningsForJob(const FShaderCommonCompileJob & Job)
```

AST · строки 233–251

```
235 Вызывает Job.ForEachSingleShaderJob([this](const FShaderCompileJob& Job) { bool bIsGlobalShader = Job.Key.ShaderType->GetTypeForDynamicCast() == FShaderType::EShaderTypeForDynamicCast::Global; int32 FilterValue = CVarShaderWarningsFilter.GetValueOnAnyThread(); bool bFilter = (FilterValue == 0) || ((FilterValue == 1) && !bIsGlobalShader); // Append the "errors" to the UniqueWarnings array if the job succeeded; there's nothing distinguishing errors // from warnings in the compile job so any errors that exist on a successful job are in fact warnings. // Note that if the failed any warnings will already be interspersed with the errors in the UniqueErrors array. if (Job.bSucceeded && !bFilter) { for (const FShaderCompilerError& Warning : Job.Output.Errors) { UniqueWarnings.AddUnique(Warning.GetErrorString()); } } })
```

<a id="sym-1521859"></a>

## FShaderDiagnosticInfo::AddWarningsForJob::__anon33e45a3a0302

Source/Runtime/RenderCore/Private/ShaderDiagnostics.cpp, строка 236 · function

```
FShaderDiagnosticInfo::AddWarningsForJob::__anon33e45a3a0302(const FShaderCompileJob& Job)
```

Лямбда AST · строки 236–250

```
235 Захват лямбды — [this]
237 Объявляет — bool bIsGlobalShader = Job.Key.ShaderType->GetTypeForDynamicCast() == FShaderType::EShaderTypeForDynamicCast::Global;
238 Объявляет — int32 FilterValue = CVarShaderWarningsFilter.GetValueOnAnyThread();
239 Объявляет — bool bFilter = (FilterValue == 0) || ((FilterValue == 1) && !bIsGlobalShader);
243 Если (Job.bSucceeded && !bFilter)
245   Перебор — for (const FShaderCompilerError& Warning : Job.Output.Errors)
247     Вызывает UniqueWarnings.AddUnique(Warning.GetErrorString())
```

<a id="sym-1521860"></a>

## ShaderCodeBytesAreEqual

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 36 · function

```
bool ShaderCodeBytesAreEqual(FMemoryView BufferA,uint32 UncompressedSizeA,FMemoryView BufferB,uint32 UncompressedSizeB)
```

AST · строки 36–72

```
40 Объявляет — FName CompressionFormat = GetShaderCompressionFormat();
42 Объявляет — auto DecompressIfNeeded = [CompressionFormat](FMemoryView CompressedView, uint32 UncompressedSize, TArray<uint8>& OutDecompressed) -> TConstArrayView<uint8> { bool bIsCompressed = (CompressionFormat != NAME_None) && (CompressedView.GetSize() != UncompressedSize); if (bIsCompressed) { OutDecompressed.SetNumUninitialized(UncompressedSize); bool bDecompressSuccess = FCompression::UncompressMemory(CompressionFormat, OutDecompressed.GetData(), UncompressedSize, CompressedView.GetData(), CompressedView.GetSize()); if (!bDecompressSuccess) { UE_LOGF(LogShaderLibrary, Fatal, "Failed to decompress shader code buffer for collision check, aborting"); } return TConstArrayView<uint8>(OutDecompressed.GetData(), UncompressedSize); } return TConstArrayView<uint8>(static_cast<const uint8*>(CompressedView.GetData()), static_cast<int32>(CompressedView.GetSize())); };
60 Объявляет — TArray<uint8> DecompressedA, DecompressedB;
61 Объявляет — TConstArrayView<uint8> ViewA = DecompressIfNeeded(BufferA, UncompressedSizeA, DecompressedA);
62 Объявляет — TConstArrayView<uint8> ViewB = DecompressIfNeeded(BufferB, UncompressedSizeB, DecompressedB);
64 Объявляет — FShaderCodeReader ReaderA(ViewA);
65 Объявляет — int32 ShaderCodeSizeA = ReaderA.GetShaderCodeSize();
66 Объявляет — FShaderCodeReader ReaderB(ViewB);
67 Объявляет — int32 ShaderCodeSizeB = ReaderB.GetShaderCodeSize();
69 Объявляет — FMemoryView CodeA(ViewA.GetData(), FMath::Min(ShaderCodeSizeA, ViewA.Num()));
70 Объявляет — FMemoryView CodeB(ViewB.GetData(), FMath::Min(ShaderCodeSizeB, ViewB.Num()));
71 Возвращает CodeA.EqualBytes(CodeB)
```

<a id="sym-1521861"></a>

## ShaderCodeBytesAreEqual::__anon24a18f410102

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 43 · function

```
TConstArrayView<uint8> ShaderCodeBytesAreEqual::__anon24a18f410102(FMemoryView CompressedView, uint32 UncompressedSize, TArray<uint8>& OutDecompressed)
```

Лямбда AST · строки 43–58

```
42 Захват лямбды — [CompressionFormat]
44 Объявляет — bool bIsCompressed = (CompressionFormat != NAME_None) && (CompressedView.GetSize() != UncompressedSize);
45 Если (bIsCompressed)
47   Вызывает OutDecompressed.SetNumUninitialized(UncompressedSize)
48   Объявляет — bool bDecompressSuccess = FCompression::UncompressMemory(CompressionFormat, OutDecompressed.GetData(), UncompressedSize, CompressedView.GetData(), CompressedView.GetSize());
51   Если (!bDecompressSuccess)
53     Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Failed to decompress shader code buffer for collision check, aborting")
55   Возвращает TConstArrayView<uint8>(OutDecompressed.GetData(), UncompressedSize)
57 Возвращает TConstArrayView<uint8>(static_cast<const uint8*>(CompressedView.GetData()), static_cast<int32>(CompressedView.GetSize()))
```

<a id="sym-1521862"></a>

## GetShaderFormatFromName

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 76 · function

```
const IShaderFormat * GetShaderFormatFromName(FName InFormatAndPlatformName)
```

AST · строки 76–88

```
79 Объявляет — TArray<FString> Components;
80 Объявляет — const FString Name = InFormatAndPlatformName.ToString();
81 Вызывает Name.ParseIntoArray(Components, TEXT("-"))
82 Если (!ensureMsgf(Components.Num() == 2, TEXT("Failed to parse shader format and platform from name '%s'"), *InFormatAndPlatformName.ToString()))
84   Возвращает nullptr
86 Объявляет — const FName ShaderFormatName(Components[0]);
87 Возвращает GetTargetPlatformManagerRef().FindShaderFormat(ShaderFormatName)
```

<a id="sym-1521863"></a>

## FEditorShaderCodeArchive::FEditorShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 90 · function

```
FEditorShaderCodeArchive::FEditorShaderCodeArchive(FName InFormatAndPlatformName)
```

AST · строки 90–96

```
91 Инициализирует — : FormatAndPlatformName(InFormatAndPlatformName) , Format(GetShaderFormatFromName(InFormatAndPlatformName))
94 Вызывает SerializedShaders.ShaderHashTable.Clear(0x10000)
95 Вызывает SerializedShaders.ShaderMapHashTable.Clear(0x10000)
```

<a id="sym-1521864"></a>

## FEditorShaderCodeArchive::~FEditorShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 98 · function

```
FEditorShaderCodeArchive::~FEditorShaderCodeArchive()
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-1521865"></a>

## FEditorShaderCodeArchive::SupportsShaderArchives

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 103 · function

```
bool FEditorShaderCodeArchive::SupportsShaderArchives() const
```

AST · строки 103–106

```
105 Возвращает Format && Format->SupportsShaderArchives()
```

<a id="sym-1521866"></a>

## FEditorShaderCodeArchive::OpenLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 108 · function

```
void FEditorShaderCodeArchive::OpenLibrary(FString const & Name)
```

AST · строки 108–115

```
110 Вызывает check(LibraryName.Len() == 0)
111 Вызывает check(Name.Len() > 0)
112 Записывает в LibraryName значение Name
113 Вызывает SerializedShaders.Empty()
114 Вызывает ShaderCode.Empty()
```

<a id="sym-1521867"></a>

## FEditorShaderCodeArchive::CloseLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 117 · function

```
void FEditorShaderCodeArchive::CloseLibrary(FString const & Name)
```

AST · строки 117–121

```
119 Вызывает check(LibraryName == Name)
120 Записывает в LibraryName значение TEXT("")
```

<a id="sym-1521868"></a>

## FEditorShaderCodeArchive::AddShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 123 · function

```
int32 FEditorShaderCodeArchive::AddShaderCode(const FShaderMapResourceCode * Code,const FShaderMapAssetPaths & AssociatedAssets,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 123–234

```
126 Объявляет — int32 ShaderMapIndex = INDEX_NONE;
128 Если (AssociatedAssets.Num() == 0 && LibraryName != TEXT("Global"))
130   Вызывает UE_LOGF(LogShaderLibrary, Warning, "Shadermap %ls does not have assets associated with it, library layout may be inconsistent between builds", *Code->ResourceHash.ToString())
133 Объявляет — const int32 NumShaders = Code->ShaderCodeResources.Num();
134 Если (SerializedShaders.FindOrAddShaderMapEditor(Code->ResourceHash, ShaderMapIndex, &AssociatedAssets, CookSource))
136   Если (OutCodeStats)
138     Операция — OutCodeStats->NumShaderMaps++
140   Объявляет — FShaderMapEntry& ShaderMapEntry = SerializedShaders.ShaderMapEntries[ShaderMapIndex];
141   Записывает в ShaderMapEntry.NumShaders значение NumShaders
142   Записывает в ShaderMapEntry.ShaderIndicesOffset значение SerializedShaders.ShaderIndices.AddZeroed(NumShaders)
144   Цикл — for (int32 i = 0; i < NumShaders; ++i)
146     Объявляет — int32 ShaderIndex = INDEX_NONE;
147     Если (SerializedShaders.FindOrAddShader(Code->ShaderHashes[i], ShaderIndex))
149       Объявляет — const FShaderCodeResource& SourceShaderResource = Code->ShaderCodeResources[i];
150       Объявляет — FShaderCodeEntry& SerializedShaderEntry = SerializedShaders.ShaderEntries[ShaderIndex];
151       Вызывает SerializedShaderEntry.SetFrequency(SourceShaderResource.GetFrequency())
152       Объявляет — FSharedBuffer CodeBuffer = SourceShaderResource.GetCodeBuffer();
153       Записывает в SerializedShaderEntry.Size значение CodeBuffer.GetSize()
154       Вызывает SerializedShaderEntry.SetUncompressedSize(SourceShaderResource.GetUncompressedSize())
155       Вызывает check(SerializedShaderEntry.Size > 0)
156       Вызывает ShaderCode.Add(CodeBuffer)
157       Вызывает check(ShaderCode.Num() == SerializedShaders.ShaderEntries.Num())
159     Иначе
166       Объявляет — FMemoryView ExistingView = ShaderCode[ShaderIndex].GetView();
167       Если (ExistingView.GetSize() > 0 && !ExistingView.EqualBytes(Code->ShaderCodeResources[i].GetCodeBuffer().GetView()))
169         Объявляет — const FShaderCodeEntry& ExistingEntry = SerializedShaders.ShaderEntries[ShaderIndex];
170         Объявляет — FSharedBuffer IncomingCodeBuffer = Code->ShaderCodeResources[i].GetCodeBuffer();
171         Если (!ShaderCodeBytesAreEqual( ExistingView, ExistingEntry.GetUncompressedSize(), IncomingCodeBuffer.GetView(), Code->ShaderCodeResources[i].GetUncompressedSize()))
175           Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader hash collision: two different shaders produced hash %ls", *Code->ShaderHashes[i].ToString())
181     Записывает в SerializedShaders.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i] значение ShaderIndex
184 Иначе
191   Объявляет — const FShaderMapEntry& ExistingEntry = SerializedShaders.ShaderMapEntries[ShaderMapIndex];
192   Если (ExistingEntry.NumShaders != static_cast<uint32>(NumShaders))
194     Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader map hash collision: ResourceHash %ls maps to existing shader map with %u shaders, but incoming has %d shaders", *Code->ResourceHash.ToString(), ExistingEntry.NumShaders, NumShaders)
198   Иначе
200     Цикл — for (uint32 ShaderIndex = 0; ShaderIndex < ExistingEntry.NumShaders; ++ShaderIndex)
202       Если (SerializedShaders.ShaderHashes[SerializedShaders.ShaderIndices[ExistingEntry.ShaderIndicesOffset + ShaderIndex]] != Code->ShaderHashes[ShaderIndex])
204         Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader map hash collision: ResourceHash %ls maps to existing shader map with matching shader count (%u), but shader hashes differ at index %u", *Code->ResourceHash.ToString(), ExistingEntry.NumShaders, ShaderIndex)
212 Цикл — for (int32 i = 0; i < NumShaders; ++i)
214   Перебор — for (uint64 ShaderTypeHash : Code->ShaderEditorOnlyDataEntries[i].ShaderTypeHashes)
216     Объявляет — int32 ShaderIndex = SerializedShaders.FindShader(Code->ShaderHashes[i]);
218     Объявляет — TArray<uint64>& SerializedShaderTypes = SerializedShaders.ShaderTypes[ShaderIndex].Data;
219     Объявляет — const int32 HashIndex = Algo::LowerBound(SerializedShaderTypes, ShaderTypeHash);
220     Если (HashIndex >= SerializedShaderTypes.Num() || SerializedShaderTypes[HashIndex] != ShaderTypeHash)
222       Вызывает SerializedShaderTypes.Insert(ShaderTypeHash, HashIndex)
223       Если (OutCodeStats)
225         Вызывает OutCodeStats->AddEntry(ShaderTypeHash, SerializedShaders.ShaderEntries[ShaderIndex].Size)
232 Вызывает MarkShaderMapDirty(ShaderMapIndex)
233 Возвращает ShaderMapIndex
```

<a id="sym-1521869"></a>

## FEditorShaderCodeArchive::MarkShaderMapDirty

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 236 · function

```
void FEditorShaderCodeArchive::MarkShaderMapDirty(int32 ShaderMapIndex)
```

AST · строки 236–242

```
238 Если (bHasCopiedAndCleared)
240   Вызывает ShaderMapsToCopy.Add(ShaderMapIndex)
```

<a id="sym-1521870"></a>

## FEditorShaderCodeArchive::MarkAllShaderMapsDirty

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 244 · function

```
void FEditorShaderCodeArchive::MarkAllShaderMapsDirty()
```

AST · строки 244–253

```
246 Если (bHasCopiedAndCleared)
248   Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < SerializedShaders.ShaderMapHashes.Num(); ++ShaderMapIndex)
250     Вызывает ShaderMapsToCopy.Add(ShaderMapIndex)
```

<a id="sym-1521871"></a>

## FEditorShaderCodeArchive::HasDataToCopy

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 255 · function

```
bool FEditorShaderCodeArchive::HasDataToCopy() const
```

AST · строки 255–259

```
258 Возвращает bHasCopiedAndCleared ? !ShaderMapsToCopy.IsEmpty() : !SerializedShaders.ShaderMapHashes.IsEmpty()
```

<a id="sym-1521872"></a>

## FEditorShaderCodeArchive::CopyToCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 261 · function

```
void FEditorShaderCodeArchive::CopyToCompactBinary(FCbWriter & Writer,FSerializedShaderArchive & TransferArchive,TArray<uint8> & TransferCode)
```

AST · строки 261–268

```
263 Вызывает Writer.BeginObject()
264 Операция — Writer << "SerializedShaders" << TransferArchive
265 Операция — Writer << "ShaderCode"
266 Вызывает Writer.AddBinary(FMemoryView(TransferCode.GetData(), TransferCode.Num()))
267 Вызывает Writer.EndObject()
```

<a id="sym-1521873"></a>

## FEditorShaderCodeArchive::AppendFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 270 · function

```
bool FEditorShaderCodeArchive::AppendFromCompactBinary(FCbFieldView Field,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 270–281

```
272 Объявляет — FSerializedShaderArchive TransferArchive;
273 Если (!LoadFromCompactBinary(Field["SerializedShaders"], TransferArchive))
275   Возвращает false
278 Объявляет — FMemoryView FlatShaderCodeView = Field["ShaderCode"].AsBinaryView();
279 Объявляет — TConstArrayView64<uint8> TransferCode(reinterpret_cast<const uint8*>(FlatShaderCodeView.GetData()), FlatShaderCodeView.GetSize());
280 Возвращает AppendFromArchive(TransferArchive, TransferCode, CookSource, OutCodeStats)
```

<a id="sym-1521874"></a>

## FEditorShaderCodeArchive::CopyToArchiveAndClear

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 283 · function

```
void FEditorShaderCodeArchive::CopyToArchiveAndClear(FSerializedShaderArchive & TargetArchive,TArray<uint8> & TargetFlatShaderCode,bool & bOutRanOutOfRoom,int64 MaxShaderSize,int64 MaxShaderCount,ECookShaderLibrarySource CookSource)
```

AST · строки 283–392

```
286 Записывает в bOutRanOutOfRoom значение false
287 Если (!bHasCopiedAndCleared)
291   Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < SerializedShaders.ShaderMapHashes.Num(); ++ShaderMapIndex)
293     Вызывает ShaderMapsToCopy.Add(ShaderMapIndex)
297 Объявляет — TArray<int32> LocalShaderMapsToCopy = ShaderMapsToCopy.Array();
298 Вызывает LocalShaderMapsToCopy.Sort()
299 Объявляет — int32 NumShadersSentWithCode = 0;
301 Объявляет — const FSerializedShaderArchive& SourceArchive = this->SerializedShaders;
302 Объявляет — TArray<FSharedBuffer>& SourceShaderCodes = this->ShaderCode;
303 Перебор — for (int32 SourceShaderMapIndex : LocalShaderMapsToCopy)
305   Объявляет — const FShaderHash& SourceShaderMapHash = SourceArchive.ShaderMapHashes[SourceShaderMapIndex];
306   Объявляет — const FShaderMapEntry& SourceEntry = SourceArchive.ShaderMapEntries[SourceShaderMapIndex];
307   Объявляет — const FShaderMapAssetPaths* const SourceAssetPaths = SourceArchive.GetShaderMapAssetAssociations().FindShaderMap(SourceShaderMapHash);
310   Объявляет — int32 TargetShaderMapIndex;
311   Объявляет — const bool bIsNewShaderMap = TargetArchive.FindOrAddShaderMapEditor(SourceShaderMapHash, TargetShaderMapIndex, SourceAssetPaths, CookSource);
313   Если (!bIsNewShaderMap)
315     Переходит к следующей итерации — continue;
317   Объявляет — FShaderMapEntry& TargetEntry = TargetArchive.ShaderMapEntries[TargetShaderMapIndex];
318   Объявляет — const int32 NumShaders = SourceEntry.NumShaders;
320   Записывает в TargetEntry.NumShaders значение NumShaders
321   Записывает в TargetEntry.ShaderIndicesOffset значение TargetArchive.ShaderIndices.Num()
322   Вызывает TargetArchive.ShaderIndices.AddUninitialized(NumShaders)
324   Цикл — for (int32 ShaderIndexIndex = 0; ShaderIndexIndex < NumShaders; ++ShaderIndexIndex)
326     Объявляет — const uint32 SourceShaderIndex = SourceArchive.ShaderIndices[SourceEntry.ShaderIndicesOffset + ShaderIndexIndex];
327     Объявляет — const FShaderHash& SourceShaderHash = SourceArchive.ShaderHashes[SourceShaderIndex];
328     Объявляет — int32 TargetShaderIndex;
329     Объявляет — const bool bIsNewShader = TargetArchive.FindOrAddShader(SourceShaderHash, TargetShaderIndex);
330     Записывает в TargetArchive.ShaderIndices[TargetEntry.ShaderIndicesOffset + ShaderIndexIndex] значение TargetShaderIndex
331     Если (bIsNewShader)
335       Вызывает check(TargetShaderIndex == TargetArchive.ShaderEntries.Num() - 1)
337       Объявляет — const FShaderCodeEntry& SourceShaderEntry = SourceArchive.ShaderEntries[SourceShaderIndex];
338       Объявляет — FSharedBuffer& SourceShaderCode = SourceShaderCodes[SourceShaderIndex];
339       Объявляет — FShaderCodeEntry& TargetShaderEntry = TargetArchive.ShaderEntries[TargetShaderIndex];
341       Записывает в TargetShaderEntry значение SourceShaderEntry
342       Если (SourceShaderCode.GetSize() > 0)
344         Записывает в TargetShaderEntry.Offset значение TargetFlatShaderCode.Num()
345         Вызывает check(SourceShaderEntry.Size == SourceShaderCode.GetSize())
346         Если ((MaxShaderSize > 0 && (int64)TargetFlatShaderCode.Num() + (int64)SourceShaderCode.GetSize() > MaxShaderSize) || (MaxShaderCount > 0 && NumShadersSentWithCode + 1 > MaxShaderCount))
352           Вызывает TargetArchive.EmptyShaderMaps()
355           Вызывает check(TargetShaderIndex == TargetArchive.ShaderHashes.Num() - 1)
356           Вызывает TargetArchive.RemoveLastAddedShader()
357           Записывает в bOutRanOutOfRoom значение true
359           Завершает вызов без значения
363         Вызывает TargetFlatShaderCode.Append(MakeArrayView(reinterpret_cast<const uint8*>(SourceShaderCode.GetData()), SourceShaderCode.GetSize()))
364         Операция — ++NumShadersSentWithCode
368         Вызывает SourceShaderCode.Reset()
370       Иначе
374         Записывает в TargetShaderEntry.Offset значение INDEX_NONE
378     Перебор — for (uint64 ShaderTypeHash : SourceArchive.ShaderTypes[SourceShaderIndex].Data)
380       Объявляет — TArray<uint64>& TargetShaderTypes = TargetArchive.ShaderTypes[TargetShaderIndex].Data;
381       Объявляет — const int32 HashIndex = Algo::LowerBound(TargetShaderTypes, ShaderTypeHash);
382       Если (HashIndex >= TargetShaderTypes.Num() || TargetShaderTypes[HashIndex] != ShaderTypeHash)
384         Вызывает TargetShaderTypes.Insert(ShaderTypeHash, HashIndex)
390 Вызывает ShaderMapsToCopy.Empty()
391 Записывает в bHasCopiedAndCleared значение true
```

<a id="sym-1521875"></a>

## FEditorShaderCodeArchive::AppendFromArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 394 · function

```
bool FEditorShaderCodeArchive::AppendFromArchive(const FSerializedShaderArchive & SourceArchive,TConstArrayView64<uint8> SourceFlatShaderCode,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 394–541

```
397 Объявляет — bool bOk = true;
398 Объявляет — FSerializedShaderArchive& TargetArchive = this->SerializedShaders;
399 Объявляет — TArray<FSharedBuffer>& TargetShaderCodes = this->ShaderCode;
402 Цикл — for (int32 SourceShaderIndex = 0; SourceShaderIndex < SourceArchive.ShaderHashes.Num(); ++SourceShaderIndex)
404   Объявляет — const FShaderHash& SourceShaderHash = SourceArchive.ShaderHashes[SourceShaderIndex];
405   Объявляет — int32 TargetShaderIndex = INDEX_NONE;
406   Объявляет — const bool bShaderIsNew = TargetArchive.FindOrAddShader(SourceShaderHash, TargetShaderIndex);
407   Объявляет — const TArray<uint64>& ShaderTypeHashes = SourceArchive.ShaderTypes[SourceShaderIndex].Data;
408   Объявляет — const FShaderCodeEntry& SourceShaderEntry = SourceArchive.ShaderEntries[SourceShaderIndex];
410   Объявляет — TArray<uint64>& ExistingShaderTypeHashes = TargetArchive.ShaderTypes[TargetShaderIndex].Data;
411   Перебор — for (uint64 ShaderTypeHash : ShaderTypeHashes)
413     Объявляет — const int32 HashIndex = Algo::LowerBound(ExistingShaderTypeHashes, ShaderTypeHash);
414     Если (HashIndex >= ExistingShaderTypeHashes.Num() || ExistingShaderTypeHashes[HashIndex] != ShaderTypeHash)
416       Вызывает ExistingShaderTypeHashes.Insert(ShaderTypeHash, HashIndex)
417       Если (OutCodeStats)
419         Вызывает OutCodeStats->AddEntry(ShaderTypeHash, SourceShaderEntry.Size)
424   Если (!bShaderIsNew)
428     Объявляет — FMemoryView ExistingView = TargetShaderCodes[TargetShaderIndex].GetView();
429     Если (ExistingView.GetSize() > 0 && SourceShaderEntry.Offset != INDEX_NONE && SourceShaderEntry.Offset + SourceShaderEntry.Size <= static_cast<uint64>(SourceFlatShaderCode.Num()))
432       Объявляет — FMemoryView IncomingView(SourceFlatShaderCode.GetData() + SourceShaderEntry.Offset, SourceShaderEntry.Size);
433       Если (!ExistingView.EqualBytes(IncomingView))
435         Объявляет — const FShaderCodeEntry& TargetEntry = TargetArchive.ShaderEntries[TargetShaderIndex];
436         Если (!ShaderCodeBytesAreEqual( ExistingView, TargetEntry.GetUncompressedSize(), IncomingView, SourceShaderEntry.GetUncompressedSize()))
440           Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader hash collision: two different shaders produced hash %ls", *SourceShaderHash.ToString())
446     Переходит к следующей итерации — continue;
448   Вызывает check(TargetShaderIndex == TargetArchive.ShaderEntries.Num() - 1 && TargetShaderCodes.Num() == TargetArchive.ShaderEntries.Num() - 1)
450   Объявляет — FShaderCodeEntry& TargetShaderEntry = TargetArchive.ShaderEntries[TargetShaderIndex];
451   Записывает в TargetShaderEntry значение SourceShaderEntry
452   Записывает в TargetShaderEntry.Offset значение 0
454   Если (SourceShaderEntry.Offset == INDEX_NONE)
456     Вызывает UE_LOGF(LogShaderLibrary, Error, "ShaderMapLibrary transfer received from a remote machine has incomplete record for Shader %ls. " "The remote machine thought this machine already had the shader and did not send the ShaderCode for the Shader, but the shader is not found. " "The ShaderMaps using the shader will be corrupt.", *SourceShaderHash.ToString())
460     Записывает в bOk значение false
461     Записывает в TargetShaderEntry.Size значение 0
463   Иначе
463     Если (SourceShaderEntry.Offset + SourceShaderEntry.Size > static_cast<uint64>(SourceFlatShaderCode.Num()))
465       Вызывает UE_LOGF(LogShaderLibrary, Error, "ShaderMapLibrary transfer received from a remote machine has corrupt record for Shader %ls. " "The (Offset, Size) specified by the ShaderEntry does not fit in the TransferCode (an array of bytes that should contain the shader code for all transferred shaders. " "The ShaderMaps using the shader will be corrupt.", *SourceShaderHash.ToString())
469       Записывает в bOk значение false
470       Записывает в TargetShaderEntry.Size значение 0
472     Иначе
475       Вызывает TargetShaderCodes.Add(FSharedBuffer::Clone(SourceFlatShaderCode.GetData() + SourceShaderEntry.Offset, SourceShaderEntry.Size))
480 Цикл — for (int32 SourceShaderMapIndex = 0; SourceShaderMapIndex < SourceArchive.ShaderMapHashes.Num(); ++SourceShaderMapIndex)
482   Объявляет — const FShaderHash& SourceShaderMapHash = SourceArchive.ShaderMapHashes[SourceShaderMapIndex];
483   Объявляет — const FShaderMapAssetPaths* const SourceAssetPaths = SourceArchive.GetShaderMapAssetAssociations().FindShaderMap(SourceShaderMapHash);
485   Объявляет — int32 TargetShaderMapIndex;
486   Объявляет — const bool bIsNewShaderMap = TargetArchive.FindOrAddShaderMapEditor(SourceShaderMapHash, TargetShaderMapIndex, SourceAssetPaths, CookSource);
489   Вызывает MarkShaderMapDirty(TargetShaderMapIndex)
490   Если (!bIsNewShaderMap)
493     Объявляет — const FShaderMapEntry& TargetEntry = TargetArchive.ShaderMapEntries[TargetShaderMapIndex];
494     Объявляет — const FShaderMapEntry& SourceEntry = SourceArchive.ShaderMapEntries[SourceShaderMapIndex];
495     Если (TargetEntry.NumShaders != SourceEntry.NumShaders)
497       Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader map hash collision: ResourceHash %ls maps to existing shader map with %u shaders, but incoming has %u shaders", *SourceShaderMapHash.ToString(), TargetEntry.NumShaders, SourceEntry.NumShaders)
501     Иначе
503       Цикл — for (uint32 ShaderIndex = 0; ShaderIndex < TargetEntry.NumShaders; ++ShaderIndex)
505         Если (TargetArchive.ShaderHashes[TargetArchive.ShaderIndices[TargetEntry.ShaderIndicesOffset + ShaderIndex]] != SourceArchive.ShaderHashes[SourceArchive.ShaderIndices[SourceEntry.ShaderIndicesOffset + ShaderIndex]])
508           Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader map hash collision: ResourceHash %ls maps to existing shader map with matching shader count (%u), but shader hashes differ at index %u", *SourceShaderMapHash.ToString(), TargetEntry.NumShaders, ShaderIndex)
514     Переходит к следующей итерации — continue;
517   Объявляет — const FShaderMapEntry& SourceEntry = SourceArchive.ShaderMapEntries[SourceShaderMapIndex];
518   Объявляет — FShaderMapEntry& TargetEntry = TargetArchive.ShaderMapEntries[TargetShaderMapIndex];
519   Объявляет — const int32 NumShaders = SourceEntry.NumShaders;
521   Записывает в TargetEntry.NumShaders значение NumShaders
522   Записывает в TargetEntry.ShaderIndicesOffset значение TargetArchive.ShaderIndices.Num()
523   Вызывает TargetArchive.ShaderIndices.AddUninitialized(NumShaders)
525   Цикл — for (int32 ShaderIndexIndex = 0; ShaderIndexIndex < NumShaders; ++ShaderIndexIndex)
527     Объявляет — const uint32 SourceShaderIndex = SourceArchive.ShaderIndices[SourceEntry.ShaderIndicesOffset + ShaderIndexIndex];
528     Объявляет — const FShaderHash& SourceShaderHash = SourceArchive.ShaderHashes[SourceShaderIndex];
529     Объявляет — int32 TargetShaderIndex;
530     Объявляет — const bool bShaderIsNew = TargetArchive.FindOrAddShader(SourceShaderHash, TargetShaderIndex);
531     Записывает в TargetArchive.ShaderIndices[TargetEntry.ShaderIndicesOffset + ShaderIndexIndex] значение TargetShaderIndex
533     Вызывает check(!bShaderIsNew)
535   Если (OutCodeStats)
537     Операция — OutCodeStats->NumShaderMaps++
540 Возвращает bOk
```

<a id="sym-1521876"></a>

## FEditorShaderCodeArchive::CreateArchiveFromFilteredAssets

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 543 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromFilteredAssets(const FString & NewLibraryName,FShaderMapAssetAssociations::FAssetFilterFunctionRef ShouldKeepAsset,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap)
```

AST · строки 543–571

```
547 Вызывает checkf(!bHasCopiedAndCleared, TEXT("It is not valid to call CreateArchiveFromFilteredAssets on an FEditorShaderCodeArchive that has sent its shaders to another process by calling CopyAndClear."))
549 Объявляет — TUniquePtr<FEditorShaderCodeArchive> NewArchive(new FEditorShaderCodeArchive(FormatAndPlatformName));
550 Вызывает NewArchive->OpenLibrary(NewLibraryName)
552 Объявляет — TArray<int32> ShaderCodeEntriesNeeded;
553 Вызывает NewArchive->SerializedShaders.CreateFromFilteredAssets(SerializedShaders, ShaderCodeEntriesNeeded, ShouldKeepAsset, ShouldExcludeShaderMap)
556 Вызывает checkf(ShaderCodeEntriesNeeded.Num() == NewArchive->SerializedShaders.ShaderHashes.Num(), TEXT("FSerializedShaderArchive for the new chunk did not create a valid shader code mapping"))
558 Вызывает checkf(ShaderCodeEntriesNeeded.Num() == NewArchive->SerializedShaders.ShaderEntries.Num(), TEXT("FSerializedShaderArchive for the new chunk did not create a valid shader code mapping"))
562 Вызывает NewArchive->ShaderCode.Empty()
563 Цикл — for (int32 NewArchiveIdx = 0, NumIndices = ShaderCodeEntriesNeeded.Num(); NewArchiveIdx < NumIndices; ++NewArchiveIdx)
565   Объявляет — FSharedBuffer& SourceShaderCodeEntry = ShaderCode[ShaderCodeEntriesNeeded[NewArchiveIdx]];
566   Вызывает check(SourceShaderCodeEntry.GetSize() > 0)
567   Вызывает NewArchive->ShaderCode.Add(SourceShaderCodeEntry)
570 Возвращает NewArchive
```

<a id="sym-1521877"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 575 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging()
```

AST · строки 575–583

```
577 Возвращает CreateArchiveFromFilteredAssets( LibraryName, [](FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) -> bool { return AssetData.bReferencedByStaging; })
```

<a id="sym-1521878"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging::__anon24a18f410202

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 580 · function

```
bool FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging::__anon24a18f410202(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — []
581 Возвращает AssetData.bReferencedByStaging
```

<a id="sym-1521879"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 585 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog()
```

AST · строки 585–593

```
587 Возвращает CreateArchiveFromFilteredAssets( LibraryName, [](FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) -> bool { return AssetData.bReferencedByOplog; })
```

<a id="sym-1521880"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog::__anon24a18f410302

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 590 · function

```
bool FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog::__anon24a18f410302(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 590–592

```
589 Захват лямбды — []
591 Возвращает AssetData.bReferencedByOplog
```

<a id="sym-1521881"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 595 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog()
```

AST · строки 595–603

```
597 Возвращает CreateArchiveFromFilteredAssets( LibraryName, [](FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) -> bool { return AssetData.bReferencedByOplog && !AssetData.bReferencedByStaging; })
```

<a id="sym-1521882"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog::__anon24a18f410402

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 600 · function

```
bool FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog::__anon24a18f410402(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — []
601 Возвращает AssetData.bReferencedByOplog && !AssetData.bReferencedByStaging
```

<a id="sym-1521883"></a>

## FEditorShaderCodeArchive::CreateChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 607 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateChunk(int32 ChunkId,const TSet<FName> & PackagesInChunk)
```

AST · строки 607–610

```
609 Возвращает CreateNamedChunk(UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk(LibraryName, ChunkId), PackagesInChunk)
```

<a id="sym-1521884"></a>

## FEditorShaderCodeArchive::CreateNamedChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 612 · function

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateNamedChunk(const FString & ChunkName,const TSet<FName> & PackagesInChunk,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap)
```

AST · строки 612–621

```
614 Возвращает CreateArchiveFromFilteredAssets( ChunkName, [&PackagesInChunk](FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) -> bool { return PackagesInChunk.Contains(AssetName); }, ShouldExcludeShaderMap)
```

<a id="sym-1521885"></a>

## FEditorShaderCodeArchive::CreateNamedChunk::__anon24a18f410502

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 617 · function

```
bool FEditorShaderCodeArchive::CreateNamedChunk::__anon24a18f410502(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 617–619

```
616 Захват лямбды — [&PackagesInChunk]
618 Возвращает PackagesInChunk.Contains(AssetName)
```

<a id="sym-1521886"></a>

## FEditorShaderCodeArchive::AddShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 623 · function

```
int32 FEditorShaderCodeArchive::AddShaderCode(int32 OtherShaderMapIndex,const FEditorShaderCodeArchive & OtherArchive,ECookShaderLibrarySource CookSource)
```

AST · строки 623–680

```
626 Вызывает checkf(!OtherArchive.bHasCopiedAndCleared, TEXT("It is not valid to call AddShaderCode from an FEditorShaderCodeArchive that has sent its shaders to another process by calling CopyAndClear."))
629 Объявляет — const FSerializedShaderArchive& OtherShaders = OtherArchive.SerializedShaders;
630 Объявляет — const FShaderHash& OtherShaderMapHash = OtherShaders.ShaderMapHashes[OtherShaderMapIndex];
631 Объявляет — const FShaderMapAssetPaths* OtherAssets = OtherShaders.GetShaderMapAssetAssociations().FindShaderMap(OtherShaderMapHash);
632 Объявляет — int32 ShaderMapIndex = 0;
633 Если (SerializedShaders.FindOrAddShaderMapEditor(OtherShaderMapHash, ShaderMapIndex, OtherAssets, CookSource))
635   Объявляет — const FShaderMapEntry& PrevShaderMapEntry = OtherShaders.ShaderMapEntries[OtherShaderMapIndex];
636   Объявляет — FShaderMapEntry& ShaderMapEntry = SerializedShaders.ShaderMapEntries[ShaderMapIndex];
637   Записывает в ShaderMapEntry.NumShaders значение PrevShaderMapEntry.NumShaders
638   Записывает в ShaderMapEntry.ShaderIndicesOffset значение SerializedShaders.ShaderIndices.AddZeroed(ShaderMapEntry.NumShaders)
640   Цикл — for (uint32 i = 0; i < ShaderMapEntry.NumShaders; ++i)
642     Объявляет — const int32 OtherShaderIndex = OtherShaders.ShaderIndices[PrevShaderMapEntry.ShaderIndicesOffset + i];
643     Объявляет — int32 ShaderIndex = 0;
644     Если (SerializedShaders.FindOrAddShader(OtherShaders.ShaderHashes[OtherShaderIndex], ShaderIndex))
646       Объявляет — const FShaderCodeEntry& OtherShaderEntry = OtherShaders.ShaderEntries[OtherShaderIndex];
647       Записывает в SerializedShaders.ShaderEntries[ShaderIndex] значение OtherShaderEntry
648       Записывает в SerializedShaders.ShaderTypes[ShaderIndex] значение OtherShaders.ShaderTypes[OtherShaderIndex]
650       Объявляет — const FSharedBuffer& OtherShaderCodeEntry = OtherArchive.ShaderCode[OtherShaderIndex];
651       Вызывает check(OtherShaderCodeEntry.GetSize() > 0)
652       Вызывает ShaderCode.Add(OtherShaderCodeEntry)
653       Вызывает check(ShaderCode.Num() == SerializedShaders.ShaderEntries.Num())
655     Иначе
659       Объявляет — FMemoryView ExistingView = ShaderCode[ShaderIndex].GetView();
660       Если (ExistingView.GetSize() > 0 && !ExistingView.EqualBytes(OtherArchive.ShaderCode[OtherShaderIndex].GetView()))
662         Объявляет — const FShaderCodeEntry& ExistingEntry = SerializedShaders.ShaderEntries[ShaderIndex];
663         Объявляет — const FShaderCodeEntry& OtherEntry = OtherShaders.ShaderEntries[OtherShaderIndex];
664         Если (!ShaderCodeBytesAreEqual( ExistingView, ExistingEntry.GetUncompressedSize(), OtherArchive.ShaderCode[OtherShaderIndex].GetView(), OtherEntry.GetUncompressedSize()))
668           Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Shader hash collision: two different shaders produced hash %ls", *OtherShaders.ShaderHashes[OtherShaderIndex].ToString())
674     Записывает в SerializedShaders.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i] значение ShaderIndex
678 Вызывает MarkShaderMapDirty(ShaderMapIndex)
679 Возвращает ShaderMapIndex
```

<a id="sym-1521887"></a>

## FEditorShaderCodeArchive::PrepareAddShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 682 · function

```
int32 FEditorShaderCodeArchive::PrepareAddShaderCode(int32 OtherShaderMapIndex,const FSerializedShaderArchive & OtherShaders,TArray<FShaderCodeReadInfo> & ReadInfo,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 682–744

```
689 Объявляет — int32 ShaderMapIndex = 0;
690 Объявляет — const FShaderHash& OtherShaderMapHash = OtherShaders.ShaderMapHashes[OtherShaderMapIndex];
691 Объявляет — const FShaderMapAssetPaths* OtherAssets = OtherShaders.GetShaderMapAssetAssociations().FindShaderMap(OtherShaderMapHash);
692 Объявляет — bool bIsNew = SerializedShaders.FindOrAddShaderMapEditor(OtherShaderMapHash, ShaderMapIndex, OtherAssets, CookSource);
693 Если (bIsNew)
695   Если (OutCodeStats)
697     Операция — OutCodeStats->NumShaderMaps++
700   Объявляет — const FShaderMapEntry& OtherEntry = OtherShaders.ShaderMapEntries[OtherShaderMapIndex];
701   Объявляет — FShaderMapEntry& ShaderMapEntry = SerializedShaders.ShaderMapEntries[ShaderMapIndex];
702   Записывает в ShaderMapEntry.NumShaders значение OtherEntry.NumShaders
703   Записывает в ShaderMapEntry.ShaderIndicesOffset значение SerializedShaders.ShaderIndices.AddZeroed(ShaderMapEntry.NumShaders)
705   Цикл — for (uint32 i = 0; i < ShaderMapEntry.NumShaders; ++i)
707     Объявляет — const int32 OtherShaderIndex = OtherShaders.ShaderIndices[OtherEntry.ShaderIndicesOffset + i];
708     Объявляет — int32 ShaderIndex = 0;
709     Если (SerializedShaders.FindOrAddShader(OtherShaders.ShaderHashes[OtherShaderIndex], ShaderIndex))
711       Объявляет — const FShaderCodeEntry& OtherShaderEntry = OtherShaders.ShaderEntries[OtherShaderIndex];
712       Записывает в SerializedShaders.ShaderEntries[ShaderIndex] значение OtherShaderEntry
714       Вызывает check(ShaderCode.Num() == SerializedShaders.GetNumShaders() - 1)
717       Вызывает check(OtherShaderEntry.Size > 0)
718       Объявляет — FShaderCodeReadInfo Info{ ShaderCode.Num(), OtherShaderEntry.Offset, OtherShaderEntry.Size };
719       Вызывает ReadInfo.Add(Info)
722       Вызывает ShaderCode.AddZeroed(1)
725     Объявляет — TArray<uint64>& SerializedShaderTypes = SerializedShaders.ShaderTypes[ShaderIndex].Data;
726     Перебор — for (uint64 OtherShaderTypeHash : OtherShaders.ShaderTypes[OtherShaderIndex].Data)
728       Объявляет — const int32 HashIndex = Algo::LowerBound(SerializedShaderTypes, OtherShaderTypeHash);
729       Если (HashIndex >= SerializedShaderTypes.Num() || SerializedShaderTypes[HashIndex] != OtherShaderTypeHash)
731         Вызывает SerializedShaderTypes.Insert(OtherShaderTypeHash, HashIndex)
732         Если (OutCodeStats)
734           Вызывает OutCodeStats->AddEntry(OtherShaderTypeHash, SerializedShaders.ShaderEntries[ShaderIndex].Size)
738     Записывает в SerializedShaders.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i] значение ShaderIndex
742 Вызывает MarkShaderMapDirty(ShaderMapIndex)
743 Возвращает ShaderMapIndex
```

<a id="sym-1521888"></a>

## FEditorShaderCodeArchive::ReadShaderCodeBlock

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 746 · function

```
FEditorShaderCodeArchive::EShaderCodeReadStatus FEditorShaderCodeArchive::ReadShaderCodeBlock(FArchive & Ar,int64 StartOffset,const TArrayView<FShaderCodeReadInfo> & BlockReadInfo)
```

AST · строки 746–774

```
748 Если (BlockReadInfo.Num() > 0)
750   Объявляет — const FShaderCodeReadInfo& First = BlockReadInfo[0];
751   Объявляет — const FShaderCodeReadInfo& Last = BlockReadInfo[BlockReadInfo.Num() - 1];
752   Объявляет — int64 ReadSize = Last.Offset - First.Offset + Last.Size;
754   Объявляет — FUniqueBuffer BlockOfShaderCode = FUniqueBuffer::Alloc(ReadSize);
755   Объявляет — int64 FileLocation = First.Offset + StartOffset;
756   Если (FileLocation != Ar.Tell())
758     Вызывает Ar.Seek(FileLocation)
760   Вызывает Ar.Serialize(BlockOfShaderCode.GetData(), ReadSize)
762   Перебор — for (auto& Block : BlockReadInfo)
764     Объявляет — FUniqueBuffer Code = FUniqueBuffer::Clone(static_cast<const uint8*>(BlockOfShaderCode.GetData()) + Block.Offset - First.Offset, Block.Size);
765     Записывает в ShaderCode[Block.ShaderCodeIndex] значение Code.MoveToShared()
768   Если (Ar.GetError())
770     Возвращает EShaderCodeReadStatus::MalformedArchive
773 Возвращает EShaderCodeReadStatus::OK
```

<a id="sym-1521889"></a>

## FEditorShaderCodeArchive::ReadShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 776 · function

```
FEditorShaderCodeArchive::EShaderCodeReadStatus FEditorShaderCodeArchive::ReadShaderCode(FArchive & Ar,TArray<FShaderCodeReadInfo> & ReadInfo)
```

AST · строки 776–818

```
778 Объявляет — EShaderCodeReadStatus Status = EShaderCodeReadStatus::OK;
779 Если (ReadInfo.Num() > 0)
782   Вызывает ReadInfo.Sort([](FShaderCodeReadInfo const& A, FShaderCodeReadInfo const& B) { return A.Offset < B.Offset; })
785   Объявляет — const int64 DesiredBlockSize = 10 * 1024 * 1024;
786   Объявляет — int64 PrevCookedShadersCodeStart = Ar.Tell();
789   Объявляет — int32 BlockStartIndex = 0;
790   Объявляет — int32 IndexCount = 1;
792   Цикл — for (int64 i = 1; i < ReadInfo.Num(); ++i)
794     Объявляет — const FShaderCodeReadInfo& Next = ReadInfo[i];
797     Объявляет — int64 PotentialSize = Next.Offset - ReadInfo[BlockStartIndex].Offset + Next.Size;
798     Если (PotentialSize > DesiredBlockSize)
800       Записывает в Status значение ReadShaderCodeBlock(Ar, PrevCookedShadersCodeStart, MakeArrayView(&ReadInfo[BlockStartIndex], IndexCount))
801       Записывает в BlockStartIndex значение i
802       Записывает в IndexCount значение 1
803       Если (Status != EShaderCodeReadStatus::OK)
805         Возвращает Status
808     Иначе
810       Обновляет IndexCount операцией += с 1
815   Записывает в Status значение ReadShaderCodeBlock(Ar, PrevCookedShadersCodeStart, MakeArrayView(&ReadInfo[BlockStartIndex], IndexCount))
817 Возвращает Status
```

<a id="sym-1521890"></a>

## FEditorShaderCodeArchive::ReadShaderCode::__anon24a18f410602

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 782 · function

```
FEditorShaderCodeArchive::ReadShaderCode::__anon24a18f410602(FShaderCodeReadInfo const& A, FShaderCodeReadInfo const& B)
```

Лямбда AST · строки 782–782

```
782 Захват лямбды — []
782 Возвращает A.Offset < B.Offset
```

<a id="sym-1521891"></a>

## FEditorShaderCodeArchive::AddShaderCodeLibraryByName

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 820 · function

```
FEditorShaderCodeArchive::EShaderCodeReadStatus FEditorShaderCodeArchive::AddShaderCodeLibraryByName(const FString & BaseDir,const FString & InLibraryName,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 820–907

```
823 Объявляет — using namespace UE::ShaderLibrary;
825 Объявляет — bool bFoundAny = false;
826 Перебор — for (ESaveToDiskTarget Target : { ESaveToDiskTarget::Staging, ESaveToDiskTarget::CookCache })
828   Объявляет — const FString CodeArchiveFileName = GetCodeArchiveFilename(BaseDir, InLibraryName, FormatAndPlatformName, Target);
829   Объявляет — TUniquePtr<FArchive> PrevCookedAr(CreateShaderFileReader(*CodeArchiveFileName));
830   Если (!PrevCookedAr)
832     Переходит к следующей итерации — continue;
834   Записывает в bFoundAny значение true
836   Если (!FSerializedShaderArchive::SerializeHeaderVersion(*PrevCookedAr))
838     Возвращает EShaderCodeReadStatus::VersionMismatch
841   Объявляет — FSerializedShaderArchive PrevCookedShaders;
843   Операция — *PrevCookedAr << PrevCookedShaders
846   Объявляет — const FString AssetInfoFileName = GetShaderAssetInfoFilename(BaseDir, InLibraryName, FormatAndPlatformName, Target);
847   Объявляет — TUniquePtr<FArchive> ShaderAssetInfoReader(CreateShaderFileReader(*AssetInfoFileName));
848   Если (PrevCookedShaders.LoadAssetInfo(ShaderAssetInfoReader.Get(), CookSource))
850     Вызывает UE_LOGF(LogShaderLibrary, Display, "Loaded asset info %ls for the shader library %ls: %d entries", *AssetInfoFileName, *CodeArchiveFileName, PrevCookedShaders.GetShaderMapAssetAssociations().ViewShaderMaps().Num() )
856   Иначе
858     Объявляет — FString ErrorMessage = FString::Printf( TEXT("Could not find or load asset info %s for the shader library %s"), *AssetInfoFileName, *CodeArchiveFileName);
861     Если (CookSource == ECookShaderLibrarySource::PreviousIncremental)
865       Вызывает UE_LOGF(LogShaderLibrary, Error, "%ls", *ErrorMessage)
867     Иначе
869       Вызывает UE_LOGF(LogShaderLibrary, Warning, "%ls", *ErrorMessage)
874   Объявляет — FString TypeInfoFileName = GetShaderTypeInfoFilename(BaseDir, InLibraryName, FormatAndPlatformName, Target);
875   Объявляет — TUniquePtr<FArchive> ShaderTypeInfoReader(CreateShaderFileReader(*TypeInfoFileName));
876   Если (ShaderTypeInfoReader)
878     Операция — *ShaderTypeInfoReader << PrevCookedShaders.ShaderTypes
879     Вызывает check(PrevCookedShaders.ShaderTypes.Num() == PrevCookedShaders.ShaderEntries.Num())
880     Вызывает UE_LOGF(LogShaderLibrary, Display, "Loaded shader type info %ls for the shader library %ls: %d entries", *TypeInfoFileName, *CodeArchiveFileName, PrevCookedShaders.ShaderTypes.Num() )
886   Иначе
888     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Could not load shader type info %ls for the shader library %ls", *TypeInfoFileName, *CodeArchiveFileName )
895   Объявляет — TArray<FShaderCodeReadInfo> ReadInfo;
896   Цикл — for (int32 PrevShaderMapIndex = 0; PrevShaderMapIndex < PrevCookedShaders.ShaderMapEntries.Num(); ++PrevShaderMapIndex)
898     Вызывает PrepareAddShaderCode(PrevShaderMapIndex, PrevCookedShaders, ReadInfo, CookSource, OutCodeStats)
900   Объявляет — EShaderCodeReadStatus Status = ReadShaderCode(*PrevCookedAr, ReadInfo);
901   Если (Status != EShaderCodeReadStatus::OK)
903     Возвращает Status
906 Возвращает bFoundAny ? EShaderCodeReadStatus::OK : EShaderCodeReadStatus::FileNotFound
```

<a id="sym-1521892"></a>

## FEditorShaderCodeArchive::LoadExistingShaderCodeLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 909 · function

```
bool FEditorShaderCodeArchive::LoadExistingShaderCodeLibrary(FString const & MetaDataDir,ECookShaderLibrarySource CookSource)
```

AST · строки 909–939

```
911 Объявляет — using namespace UE::ShaderLibrary;
913 Объявляет — const FString BaseDir = MetaDataDir / TEXT("ShaderLibrarySource");
914 Объявляет — const EShaderCodeReadStatus Status = AddShaderCodeLibraryByName(BaseDir, LibraryName, CookSource);
915 Выбор ветви — switch (Status)
917   Ветка EShaderCodeReadStatus::FileNotFound
919     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to load shader code library from %ls; file not found", *GetCodeArchiveFilename(BaseDir, LibraryName, FormatAndPlatformName, ESaveToDiskTarget::Staging))
921     Возвращает false
923   Ветка EShaderCodeReadStatus::MalformedArchive
925     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to deserialized code from library %ls", *GetCodeArchiveFilename(BaseDir, LibraryName, FormatAndPlatformName, ESaveToDiskTarget::Staging))
927     Возвращает false
929   Ветка EShaderCodeReadStatus::VersionMismatch
931     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to deserialize shader code from %ls because the archive format is incompatible with the current version %u", *GetCodeArchiveFilename(BaseDir, LibraryName, FormatAndPlatformName, ESaveToDiskTarget::Staging), GShaderCodeArchiveVersion)
933     Возвращает false
935   Ветка EShaderCodeReadStatus::OK
936   Ветка default
937     Возвращает true
```

<a id="sym-1521893"></a>

## FEditorShaderCodeArchive::AddExistingShaderCodeLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 941 · function

```
void FEditorShaderCodeArchive::AddExistingShaderCodeLibrary(FString const & OutputDir,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats)
```

AST · строки 941–981

```
943 Вызывает check(LibraryName.Len() > 0)
944 Объявляет — static const FRegexPattern ShaderCodePattern(ShaderCodePatternStr);
945 Объявляет — static const FRegexPattern ShaderArchivePattern(ShaderArchivePatternStr);
947 Объявляет — const FString FormatNameStr = FormatAndPlatformName.ToString();
948 Объявляет — const FString ShaderIntermediateLocation = GetShaderCodeIntermediatePath() / FormatNameStr;
950 Объявляет — TArray<FString> ShaderFiles;
951 Вызывает ShaderFindFiles(ShaderFiles, *ShaderIntermediateLocation, *ShaderExtension)
952 Вызывает ShaderFindFiles(ShaderFiles, *OutputDir, *ShaderExtension)
953 Вызывает ShaderFindFiles(ShaderFiles, *OutputDir, *CookCacheShaderExtension)
955 Перебор — for (const FString& ShaderFileName : ShaderFiles)
957   Объявляет — FRegexMatcher FindShaderFormat(ShaderCodePattern, ShaderFileName);
958   Если (FindShaderFormat.FindNext())
960     Объявляет — const FString& FoundLibraryName = FindShaderFormat.GetCaptureGroup(1);
961     Объявляет — const FString& FoundFormatName = FindShaderFormat.GetCaptureGroup(2);
963     Если (FoundLibraryName.StartsWith(LibraryName) && FoundFormatName.Equals(FormatNameStr, ESearchCase::IgnoreCase))
965       Вызывает AddShaderCodeLibraryByName(OutputDir, FoundLibraryName, CookSource, OutCodeStats)
969   Объявляет — FRegexMatcher FindArchiveFormat(ShaderArchivePattern, ShaderFileName);
970   Если (FindArchiveFormat.FindNext())
972     Объявляет — const FString& FoundArchiveName = FindArchiveFormat.GetCaptureGroup(1);
973     Объявляет — const FString& FoundFormatName = FindArchiveFormat.GetCaptureGroup(2);
975     Если (FoundArchiveName.StartsWith(LibraryName) && FoundFormatName.Equals(FormatNameStr, ESearchCase::IgnoreCase))
977       Вызывает AddShaderCodeLibraryByName(OutputDir, FoundArchiveName, CookSource, OutCodeStats)
```

<a id="sym-1521894"></a>

## FEditorShaderCodeArchive::InitializeReferenceTracking

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 984 · function

```
void FEditorShaderCodeArchive::InitializeReferenceTracking()
```

AST · строки 984–992

```
986 Перебор — for (TPair<FName, FShaderMapAssetAssociations::FAssociatedAssetData>& Pair : SerializedShaders.GetShaderMapAssetAssociations().ViewAssets())
989   Записывает в Pair.Value.bReferencedByOplog значение false
990   Записывает в Pair.Value.bReferencedByStaging значение false
```

<a id="sym-1521895"></a>

## FEditorShaderCodeArchive::UpdateOplogPackages

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 994 · function

```
void FEditorShaderCodeArchive::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

AST · строки 994–1024

```
996 Операция — using FShaderMapAssetAssociations = FShaderMapAssetAssociations;
997 Операция — using FOplogPackageData = UE::Cook::Artifact::FOplogPackageData;
999 Объявляет — const TMap<FName, FOplogPackageData>& OplogPackages = Context.GetOplogPackages();
1000 Объявляет — FShaderMapAssetAssociations& AssetMap = SerializedShaders.GetShaderMapAssetAssociations();
1002 Перебор — for (TPair<FName, FShaderMapAssetAssociations::FAssociatedAssetData>& Pair : AssetMap.ViewAssets())
1004   Объявляет — FName PackageName = Pair.Key;
1005   Если (PackageName.IsNone())
1010     Записывает в Pair.Value.bReferencedByOplog значение true
1011     Записывает в Pair.Value.bReferencedByStaging значение true
1013   Иначе
1015     Объявляет — const FOplogPackageData* OplogData = OplogPackages.Find(PackageName);
1016     Если (OplogData)
1018       Записывает в Pair.Value.bReferencedByOplog значение true
1019       Обновляет Pair.Value.bReferencedByStaging операцией |= с OplogData->GetReferenceType() == UE::Cook::EPackageReferenceType::Stage
```

<a id="sym-1521896"></a>

## FEditorShaderCodeArchive::Prune

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1026 · function

```
void FEditorShaderCodeArchive::Prune()
```

AST · строки 1026–1035

```
1028 Если (!UE::ShaderLibrary::Private::bIncrementalCookPruningEnabled)
1030   Завершает вызов без значения
1033 Объявляет — TUniquePtr<FEditorShaderCodeArchive> PrunedArchive = this->CreateArchiveFromAssetsReferencedByOplog();
1034 Вызывает AssignFrom(*PrunedArchive)
```

<a id="sym-1521897"></a>

## FEditorShaderCodeArchive::AssignFrom

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1038 · function

```
void FEditorShaderCodeArchive::AssignFrom(FEditorShaderCodeArchive & InArchive)
```

AST · строки 1038–1050

```
1040 Вызывает checkf(this->FormatAndPlatformName == InArchive.FormatAndPlatformName, TEXT("Cannot assign shader code archive due to `FormatAndPlatformName` mismatch: Expected '%s', but got '%s'"), *this->FormatAndPlatformName.ToString(), *InArchive.FormatAndPlatformName.ToString())
1042 Вызывает checkf(this->Format == InArchive.Format, TEXT("Cannot assign shader code archive due to `Format` mismatch: Expected %p, but got %p"), this->Format, InArchive.Format)
1045 Записывает в this->LibraryName значение MoveTemp(InArchive.LibraryName)
1046 Записывает в this->SerializedShaders значение MoveTemp(InArchive.SerializedShaders)
1047 Записывает в this->ShaderCode значение MoveTemp(InArchive.ShaderCode)
1048 Записывает в this->ShaderMapsToCopy значение MoveTemp(InArchive.ShaderMapsToCopy)
1049 Записывает в this->bHasCopiedAndCleared значение MoveTemp(InArchive.bHasCopiedAndCleared)
```

<a id="sym-1521898"></a>

## FEditorShaderCodeArchive::SaveToDisk

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1052 · function

```
bool FEditorShaderCodeArchive::SaveToDisk(const FString & OutputDir,const FString & MetaOutputDir,ESaveToDiskTarget Target,ESaveToDiskSortOrder SortOrder,TArray<FString> * OutputFilenames)
```

AST · строки 1052–1168

```
1055 Вызывает check(LibraryName.Len() > 0)
1056 Вызывает checkf(!bHasCopiedAndCleared, TEXT("It is not valid to call SaveToDisk on an FEditorShaderCodeArchive that has sent its shaders to another process by calling CopyAndClear."))
1058 Объявляет — bool bSuccess = IFileManager::Get().MakeDirectory(*OutputDir, true);
1060 Объявляет — auto CopyFile = [this](const FString& DestinationPath, const FString& SourcePath, TArray<FString>* OutputFilenames) -> bool { uint32 Result = IFileManager::Get().Copy(*DestinationPath, *SourcePath, true, true); if (Result != COPY_OK) { UE_LOGF(LogShaderLibrary, Error, "FEditorShaderCodeArchive copying %ls to %ls failed. Failed to finalize Shared Shader Library %ls with format %ls", *SourcePath, *DestinationPath, *LibraryName, *FormatAndPlatformName.ToString()); return false; } if (OutputFilenames) { OutputFilenames->Add(DestinationPath); } return true; };
1077 Объявляет — auto CopyFilesToOutputDir = [this, &bSuccess, &CopyFile, &OutputDir, &MetaOutputDir, Target]( TFunction<FString(const FString&, const FString&, FName, ESaveToDiskTarget)> DestinationPathFunction, const FString& SourcePath, TArray<FString>* OutputFilenames) -> void { // Copy to output location - support for iterative native library cooking if (!CopyFile(DestinationPathFunction(OutputDir, LibraryName, FormatAndPlatformName, Target), SourcePath, OutputFilenames)) { bSuccess = false; } else if (MetaOutputDir.Len()) { if (!CopyFile(DestinationPathFunction(MetaOutputDir / TEXT("../ShaderLibrarySource"), LibraryName, FormatAndPlatformName, Target), SourcePath, nullptr)) { bSuccess = false; } } };
1096 Если (bSuccess && SerializedShaders.GetNumShaderMaps() > 0)
1099   Объявляет — const FString IntermediatePathBase = GetShaderCodeIntermediatePath() / FormatAndPlatformName.ToString();
1102   Объявляет — constexpr bool bSaveOnlyAssetInfo = false;
1103   Если (!bSaveOnlyAssetInfo)
1105     Выбор ветви — switch (SortOrder)
1107       Ветка ESaveToDiskSortOrder::PackageLoad
1111         Выходит из ближайшего цикла или switch — break;
1112       Ветка ESaveToDiskSortOrder::ShaderHash
1115         Вызывает SerializedShaders.SortByHashes(ShaderCode)
1116         Выходит из ближайшего цикла или switch — break;
1117       Ветка default
1118         Вызывает checkNoEntry()
1119         Выходит из ближайшего цикла или switch — break;
1121     Вызывает SerializedShaders.Finalize()
1123     Объявляет — const FString IntermediateFormatPath = GetShaderCodeFilename(IntermediatePathBase, LibraryName, FormatAndPlatformName, Target);
1124     Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*IntermediateFormatPath, FILEWRITE_NoFail)))
1126       Вызывает FSerializedShaderArchive::SerializeHeaderVersion(*FileWriter)
1129       Операция — *FileWriter << SerializedShaders
1130       Перебор — for (FSharedBuffer& Code : ShaderCode)
1132         Вызывает check(Code.GetSize() > 0)
1133         Вызывает FileWriter->Serialize(const_cast<void*>(Code.GetData()), Code.GetSize())
1136       Вызывает FileWriter->Close()
1139       Вызывает CopyFilesToOutputDir(GetCodeArchiveFilename, IntermediateFormatPath, OutputFilenames)
1142     Объявляет — const FString TypeInfoIntermediatePath = GetShaderTypeInfoFilename(IntermediatePathBase, LibraryName, FormatAndPlatformName, Target);
1143     Если (TUniquePtr<FArchive> ShaderTypeFileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*TypeInfoIntermediatePath, FILEWRITE_NoFail)))
1145       Операция — *ShaderTypeFileWriter << SerializedShaders.ShaderTypes
1146       Вызывает ShaderTypeFileWriter->Close()
1149       Вызывает CopyFilesToOutputDir(GetShaderTypeInfoFilename, TypeInfoIntermediatePath, OutputFilenames)
1155   Объявляет — const FString AssetInfoIntermediatePath = GetShaderAssetInfoFilename(IntermediatePathBase, LibraryName, FormatAndPlatformName, Target);
1156   Если (TUniquePtr<FArchive> AssetInfoWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*AssetInfoIntermediatePath, FILEWRITE_NoFail)))
1158     Вызывает SerializedShaders.SaveAssetInfo(*AssetInfoWriter)
1159     Вызывает AssetInfoWriter->Close()
1162     Вызывает CopyFilesToOutputDir(GetShaderAssetInfoFilename, AssetInfoIntermediatePath, nullptr)
1167 Возвращает bSuccess
```

<a id="sym-1521899"></a>

## FEditorShaderCodeArchive::SaveToDisk::__anon24a18f410702

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1061 · function

```
bool FEditorShaderCodeArchive::SaveToDisk::__anon24a18f410702(const FString& DestinationPath, const FString& SourcePath, TArray<FString>* OutputFilenames)
```

Лямбда AST · строки 1061–1075

```
1060 Захват лямбды — [this]
1062 Объявляет — uint32 Result = IFileManager::Get().Copy(*DestinationPath, *SourcePath, true, true);
1063 Если (Result != COPY_OK)
1065   Вызывает UE_LOGF(LogShaderLibrary, Error, "FEditorShaderCodeArchive copying %ls to %ls failed. Failed to finalize Shared Shader Library %ls with format %ls", *SourcePath, *DestinationPath, *LibraryName, *FormatAndPlatformName.ToString())
1067   Возвращает false
1070 Если (OutputFilenames)
1072   Вызывает OutputFilenames->Add(DestinationPath)
1074 Возвращает true
```

<a id="sym-1521900"></a>

## FEditorShaderCodeArchive::SaveToDisk::__anon24a18f410802

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1080 · function

```
void FEditorShaderCodeArchive::SaveToDisk::__anon24a18f410802( TFunction<FString(const FString&, const FString&, FName, ESaveToDiskTarget)> DestinationPathFunction, const FString& SourcePath, TArray<FString>* OutputFilenames)
```

Лямбда AST · строки 1080–1093

```
1077 Захват лямбды — [this, &bSuccess, &CopyFile, &OutputDir, &MetaOutputDir, Target]
1082 Если (!CopyFile(DestinationPathFunction(OutputDir, LibraryName, FormatAndPlatformName, Target), SourcePath, OutputFilenames))
1084   Записывает в bSuccess значение false
1086 Иначе
1086   Если (MetaOutputDir.Len())
1088     Если (!CopyFile(DestinationPathFunction(MetaOutputDir / TEXT("../ShaderLibrarySource"), LibraryName, FormatAndPlatformName, Target), SourcePath, nullptr))
1090       Записывает в bSuccess значение false
```

<a id="sym-1521901"></a>

## FEditorShaderCodeArchive::PackageNativeShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1170 · function

```
bool FEditorShaderCodeArchive::PackageNativeShaderLibrary(const FString & ShaderCodeDir,TArray<FString> * OutputFilenames)
```

AST · строки 1170–1209

```
1172 Если (SerializedShaders.GetNumShaders() == 0)
1174   Возвращает true
1176 Вызывает checkf(!bHasCopiedAndCleared, TEXT("It is not valid to call PackageNativeShaderLibrary on an FEditorShaderCodeArchive that has sent its shaders to another process by calling CopyAndClear."))
1180 Если (!Format)
1182   Возвращает false
1185 Объявляет — const FString IntermediateFormatPath = GetShaderDebugFolder(GetShaderCodeIntermediatePath() / FormatAndPlatformName.ToString(), LibraryName, FormatAndPlatformName);
1186 Объявляет — const FString TempPath = IntermediateFormatPath / TEXT("NativeLibrary");
1188 Вызывает IFileManager::Get().MakeDirectory(*TempPath, true)
1189 Вызывает IFileManager::Get().MakeDirectory(*ShaderCodeDir, true)
1191 Объявляет — EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(FormatAndPlatformName);
1192 Объявляет — const bool bOK = Format->CreateShaderArchive(LibraryName, FormatAndPlatformName, TempPath, ShaderCodeDir, IntermediateFormatPath, SerializedShaders, ShaderCode, OutputFilenames);
1194 Если (bOK)
1199   Объявляет — FString OutputFilePath = GetCodeArchiveFilename(ShaderCodeDir, LibraryName, FormatAndPlatformName, ESaveToDiskTarget::Staging);
1200   Вызывает IFileManager::Get().Delete(*OutputFilePath)
1205 Вызывает IFileManager::Get().DeleteDirectory(*IntermediateFormatPath, false, true)
1206 Вызывает IFileManager::Get().DeleteDirectory(*TempPath, false, true)
1208 Возвращает bOK
```

<a id="sym-1521902"></a>

## FEditorShaderCodeArchive::MakePatchLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1211 · function

```
void FEditorShaderCodeArchive::MakePatchLibrary(TArray<FEditorShaderCodeArchive * > const & OldLibraries,FEditorShaderCodeArchive const & NewLibrary)
```

AST · строки 1211–1233

```
1213 Цикл — for (int32 NewShaderMapIndex = 0; NewShaderMapIndex < NewLibrary.SerializedShaders.ShaderMapHashes.Num(); ++NewShaderMapIndex)
1215   Объявляет — const FShaderHash& Hash = NewLibrary.SerializedShaders.ShaderMapHashes[NewShaderMapIndex];
1216   Если (!HasShaderMap(Hash))
1218     Объявляет — bool bInPreviousPatch = false;
1219     Перебор — for (FEditorShaderCodeArchive const* OldLibrary : OldLibraries)
1221       Обновляет bInPreviousPatch операцией |= с OldLibrary->HasShaderMap(Hash)
1222       Если (bInPreviousPatch)
1224         Выходит из ближайшего цикла или switch — break;
1227     Если (!bInPreviousPatch)
1229       Вызывает AddShaderCode(NewShaderMapIndex, NewLibrary, ECookShaderLibrarySource::PatchBase)
```

<a id="sym-1521903"></a>

## FEditorShaderCodeArchive::CreatePatchLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1235 · function

```
bool FEditorShaderCodeArchive::CreatePatchLibrary(FName InFormatAndPlatformName,FString const & LibraryName,TArray<FString> const & OldMetaDataDirs,FString const & NewMetaDataDir,FString const & OutDir,bool bNativeFormat)
```

AST · строки 1235–1285

```
1237 Объявляет — TArray<FEditorShaderCodeArchive*> OldLibraries;
1238 Перебор — for (FString const& OldMetaDataDir : OldMetaDataDirs)
1240   Объявляет — FEditorShaderCodeArchive* OldLibrary = new FEditorShaderCodeArchive(InFormatAndPlatformName);
1241   Вызывает OldLibrary->OpenLibrary(LibraryName)
1242   Если (OldLibrary->LoadExistingShaderCodeLibrary(OldMetaDataDir, ECookShaderLibrarySource::PatchBase))
1244     Вызывает OldLibraries.Add(OldLibrary)
1248 Объявляет — FEditorShaderCodeArchive NewLibrary(InFormatAndPlatformName);
1249 Вызывает NewLibrary.OpenLibrary(LibraryName)
1250 Объявляет — bool bOK = NewLibrary.LoadExistingShaderCodeLibrary(NewMetaDataDir, ECookShaderLibrarySource::PatchBase);
1251 Если (bOK)
1253   Объявляет — FEditorShaderCodeArchive OutLibrary(InFormatAndPlatformName);
1254   Вызывает OutLibrary.OpenLibrary(LibraryName)
1255   Вызывает OutLibrary.MakePatchLibrary(OldLibraries, NewLibrary)
1256   Записывает в bOK значение OutLibrary.SerializedShaders.GetNumShaderMaps() > 0
1257   Если (bOK)
1259     Объявляет — FString Empty;
1260     Вызывает OutLibrary.FinishPopulate(OutDir, ECookShaderLibrarySource::PatchBase)
1261     Записывает в bOK значение OutLibrary.SaveToDisk(OutDir, Empty, ESaveToDiskTarget::Staging, ESaveToDiskSortOrder::PackageLoad)
1262     Вызывает UE_CLOGF(!bOK, LogShaderLibrary, Error, "Failed to save %ls shader patch library %ls, %ls, %ls", bNativeFormat ? TEXT("native") : TEXT(""), *InFormatAndPlatformName.ToString(), *LibraryName, *OutDir)
1264     Если (bOK && bNativeFormat && OutLibrary.SupportsShaderArchives())
1266       Записывает в bOK значение OutLibrary.PackageNativeShaderLibrary(OutDir)
1267       Вызывает UE_CLOGF(!bOK, LogShaderLibrary, Error, "Failed to package native shader patch library %ls, %ls, %ls", *InFormatAndPlatformName.ToString(), *LibraryName, *OutDir)
1270   Иначе
1272     Вызывает UE_LOGF(LogShaderLibrary, Verbose, "No shaders to patch for library %ls, %ls, %ls", *InFormatAndPlatformName.ToString(), *LibraryName, *OutDir)
1275 Иначе
1277   Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to open the shader library to patch against %ls, %ls, %ls", *InFormatAndPlatformName.ToString(), *LibraryName, *NewMetaDataDir)
1280 Перебор — for (FEditorShaderCodeArchive* Lib : OldLibraries)
1282   Операция — delete Lib
1284 Возвращает bOK
```

<a id="sym-1521904"></a>

## FEditorShaderCodeArchive::DumpStatsAndDebugInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1287 · function

```
void FEditorShaderCodeArchive::DumpStatsAndDebugInfo()
```

AST · строки 1287–1391

```
1289 Объявляет — bool bUseExtendedDebugInfo = UE::ShaderLibrary::Private::GProduceExtendedStats != 0;
1291 Вызывает UE_LOGF(LogShaderLibrary, Display, "")
1292 Вызывает UE_LOGF(LogShaderLibrary, Display, "Shader Library '%ls' (%ls) Stats:", *LibraryName, *FormatAndPlatformName.ToString())
1293 Вызывает UE_LOGF(LogShaderLibrary, Display, "=================")
1295 Объявляет — FSerializedShaderArchive::FDebugStats Stats;
1296 Объявляет — FSerializedShaderArchive::FExtendedDebugStats ExtendedStats;
1297 Вызывает SerializedShaders.CollectStatsAndDebugInfo(Stats, bUseExtendedDebugInfo ? &ExtendedStats : nullptr)
1299 Вызывает UE_LOGF(LogShaderLibrary, Display, "Assets: %d, Unique Shadermaps: %d (%.2f%%)", Stats.NumAssets, Stats.NumShaderMaps, (Stats.NumAssets > 0) ? 100.0 * static_cast<double>(Stats.NumShaderMaps) / static_cast<double>(Stats.NumAssets) : 0.0)
1301 Вызывает UE_LOGF(LogShaderLibrary, Display, "Total Shaders: %d, Unique Shaders: %d (%.2f%%)", Stats.NumShaders, Stats.NumUniqueShaders, (Stats.NumShaders > 0) ? 100.0 * static_cast<double>(Stats.NumUniqueShaders) / static_cast<double>(Stats.NumShaders) : 0.0)
1303 Вызывает UE_LOGF(LogShaderLibrary, Display, "Total Shader Size: %.2fmb, Unique Shaders Size: %.2fmb (%.2f%%)", FUnitConversion::Convert(static_cast<double>(Stats.ShadersSize), EUnit::Bytes, EUnit::Megabytes), FUnitConversion::Convert(static_cast<double>(Stats.ShadersUniqueSize), EUnit::Bytes, EUnit::Megabytes), (Stats.ShadersSize > 0) ? 100.0 * static_cast<double>(Stats.ShadersUniqueSize) / static_cast<double>(Stats.ShadersSize) : 0.0 )
1309 Если (bUseExtendedDebugInfo)
1311   Вызывает UE_LOGF(LogShaderLibrary, Display, "=== Extended info:")
1312   Вызывает UE_LOGF(LogShaderLibrary, Display, "Minimum number of shaders in shadermap: %d", ExtendedStats.MinNumberOfShadersPerSM)
1313   Вызывает UE_LOGF(LogShaderLibrary, Display, "Median number of shaders in shadermap: %d", ExtendedStats.MedianNumberOfShadersPerSM)
1314   Вызывает UE_LOGF(LogShaderLibrary, Display, "Maximum number of shaders in shadermap: %d", ExtendedStats.MaxNumberofShadersPerSM)
1315   Если (ExtendedStats.TopShaderUsages.Num() > 0)
1317     Объявляет — FString UsageString;
1318     Вызывает UE_LOGF(LogShaderLibrary, Display, "Number of shadermaps referencing top %d most shared shaders:", ExtendedStats.TopShaderUsages.Num())
1319     Цикл — for (int IdxUsage = 0; IdxUsage < ExtendedStats.TopShaderUsages.Num() - 1; ++IdxUsage)
1321       Обновляет UsageString операцией += с FString::Printf(TEXT("%d, "), ExtendedStats.TopShaderUsages[IdxUsage])
1323     Вызывает UE_LOGF(LogShaderLibrary, Display, "    %ls%d", *UsageString, ExtendedStats.TopShaderUsages[ExtendedStats.TopShaderUsages.Num() - 1])
1326     Вызывает UE_LOGF(LogShaderLibrary, Display, "Unique shaders itemization (sorted by compressed size):")
1328     Объявляет — TArray<int32> SortedIndices;
1329     Цикл — for (int32 IdxFreq = 0; IdxFreq < SF_NumFrequencies; ++IdxFreq)
1331       Вызывает SortedIndices.Add(IdxFreq)
1333     Вызывает SortedIndices.StableSort([&ExtendedStats](int32 IndexA, int32 IndexB) { return ExtendedStats.CompressedSizePerFrequency[IndexA] >= ExtendedStats.CompressedSizePerFrequency[IndexB]; })
1334     Перебор — for (int32 Freq : SortedIndices)
1336       Если (ExtendedStats.NumShadersPerFrequency[Freq] > 0)
1338         Вызывает UE_LOGF(LogShaderLibrary, Display, "%ls: %d shaders (%.2f%%), compressed size: %.2f MB (%.2f KB avg per shader), uncompressed size: %.2f MB (%.2f KB avg per shader)", GetShaderFrequencyString(static_cast<EShaderFrequency>(Freq)), ExtendedStats.NumShadersPerFrequency[Freq], 100.0 * ExtendedStats.NumShadersPerFrequency[Freq] / double(Stats.NumUniqueShaders), double(ExtendedStats.CompressedSizePerFrequency[Freq]) / (1024.0 * 1024.0), double(ExtendedStats.CompressedSizePerFrequency[Freq]) / (double(ExtendedStats.NumShadersPerFrequency[Freq]) * 1024.0), double(ExtendedStats.UncompressedSizePerFrequency[Freq]) / (1024.0 * 1024.0), double(ExtendedStats.UncompressedSizePerFrequency[Freq]) / (double(ExtendedStats.NumShadersPerFrequency[Freq]) * 1024.0) )
1349   Иначе
1351     Вызывает UE_LOGF(LogShaderLibrary, Display, "No shader usage info is provided")
1354   Объявляет — const FString DebugLibFolder = FSerializedShaderArchive::MakeDebugDirectory(LibraryName, FormatAndPlatformName, *UE::ShaderLibrary::Private::GetShaderCodeIntermediatePath());
1356   Объявляет — const FString DumpFilename = DebugLibFolder / TEXT("Dump.txt");
1357   Если (TUniquePtr<FArchive> DumpAr = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*DumpFilename)))
1359     Объявляет — FTCHARToUTF8 Converter(*ExtendedStats.TextualRepresentation);
1360     Вызывает DumpAr->Serialize(const_cast<UTF8CHAR*>(reinterpret_cast<const UTF8CHAR*>(Converter.Get())), Converter.Length())
1361     Вызывает UE_LOGF(LogShaderLibrary, Display, "Textual dump saved to '%ls'", *DumpFilename)
1364   Ветка препроцессора — #if 0 // creating a graphviz graph - maybe one day we'll return to this
1365     Объявляет — FString DebugGraphFolder = GetShaderDebugFolder(DebugInfoPath / FormatAndPlatformName.ToString(), LibraryName, FormatAndPlatformName);
1366     Объявляет — FString DebugGraphFile = DebugGraphFolder / TEXT("RelationshipGraph.gv");
1368     Вызывает IFileManager::Get().MakeDirectory(*DebugGraphFolder, true)
1369     Объявляет — TUniquePtr<FArchive> GraphVizAr(IFileManager::Get().CreateFileWriter(*DebugGraphFile));
1371     Объявляет — TAnsiStringBuilder<512> LineBuffer;
1372     Операция — LineBuffer << "digraph ShaderLibrary {\n"
1373     Вызывает GraphVizAr->Serialize(const_cast<ANSICHAR*>(LineBuffer.ToString()), LineBuffer.Len() * sizeof(ANSICHAR))
1374     Перебор — for (TTuple<FString, FString>& Edge : RelationshipGraph)
1376       Вызывает LineBuffer.Reset()
1377       Операция — LineBuffer << "\t \""
1378       Операция — LineBuffer << TCHAR_TO_UTF8(*Edge.Key)
1379       Операция — LineBuffer << "\" -> \""
1380       Операция — LineBuffer << TCHAR_TO_UTF8(*Edge.Value)
1381       Операция — LineBuffer << "\";\n"
1382       Вызывает GraphVizAr->Serialize(const_cast<ANSICHAR*>(LineBuffer.ToString()), LineBuffer.Len() * sizeof(ANSICHAR))
1384     Вызывает LineBuffer.Reset()
1385     Операция — LineBuffer << "}\n"
1386     Вызывает GraphVizAr->Serialize(const_cast<ANSICHAR*>(LineBuffer.ToString()), LineBuffer.Len() * sizeof(ANSICHAR))
1390 Вызывает UE_LOGF(LogShaderLibrary, Display, "=================")
```

<a id="sym-1521905"></a>

## FEditorShaderCodeArchive::DumpStatsAndDebugInfo::__anon24a18f410902

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1333 · function

```
FEditorShaderCodeArchive::DumpStatsAndDebugInfo::__anon24a18f410902(int32 IndexA, int32 IndexB)
```

Лямбда AST · строки 1333–1333

```
1333 Захват лямбды — [&ExtendedStats]
1333 Возвращает ExtendedStats.CompressedSizePerFrequency[IndexA] >= ExtendedStats.CompressedSizePerFrequency[IndexB]
```

<a id="sym-1521906"></a>

## FEditorShaderCodeArchive::ForEachAssetReferencingShaderType

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderCodeArchive.cpp, строка 1393 · function

```
void FEditorShaderCodeArchive::ForEachAssetReferencingShaderType(uint64 InShaderTypeHash,FShaderMapAssetAssociations::FAssetFilterFunctionRef AssetReferenceCallback) const
```

AST · строки 1393–1449

```
1395 Вызывает check(SerializedShaders.ShaderTypes.Num() == SerializedShaders.ShaderHashes.Num())
1396 Объявляет — const int32 NumShaders = SerializedShaders.ShaderTypes.Num();
1399 Объявляет — TArray<TArray<FShaderHash>> ShaderIndexToShaderMapHashes;
1400 Вызывает ShaderIndexToShaderMapHashes.SetNum(NumShaders)
1402 Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < SerializedShaders.ShaderMapHashes.Num(); ++ShaderMapIndex)
1405   Объявляет — const FShaderHash& ShaderMapHash = SerializedShaders.ShaderMapHashes[ShaderMapIndex];
1406   Объявляет — const FShaderMapEntry& ShaderMapEntry = SerializedShaders.ShaderMapEntries[ShaderMapIndex];
1407   Цикл — for (uint32 ShaderIter = 0; ShaderIter < ShaderMapEntry.NumShaders; ++ShaderIter)
1409     Объявляет — const int32 ShaderIndex = SerializedShaders.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + ShaderIter];
1410     Вызывает ShaderIndexToShaderMapHashes[ShaderIndex].Add(ShaderMapHash)
1415 Объявляет — const FShaderMapAssetAssociations& ShaderMapAssetAssoc = SerializedShaders.GetShaderMapAssetAssociations();
1416 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < NumShaders; ++ShaderIndex)
1418   Если (!SerializedShaders.ShaderTypes[ShaderIndex].Data.Contains(InShaderTypeHash))
1420     Переходит к следующей итерации — continue;
1423   Перебор — for (const FShaderHash& ShaderMapHash : ShaderIndexToShaderMapHashes[ShaderIndex])
1425     Объявляет — const FShaderMapAssetPaths* ShaderMapAssetNames = ShaderMapAssetAssoc.FindShaderMap(ShaderMapHash);
1426     Если (!ShaderMapAssetNames)
1428       Переходит к следующей итерации — continue;
1432     Перебор — for (const FName& AssetName : *ShaderMapAssetNames)
1434       Объявляет — const FShaderMapAssetAssociations::FAssociatedAssetData* AssetData = ShaderMapAssetAssoc.FindAsset(AssetName);
1435       Если (!AssetData)
1437         Переходит к следующей итерации — continue;
1441       Если (!AssetReferenceCallback(AssetName, *AssetData))
1444         Завершает вызов без значения
```

<a id="sym-1521907"></a>

## FEditorShaderStableInfo::FEditorShaderStableInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 42 · function

```
FEditorShaderStableInfo::FEditorShaderStableInfo(FName InFormat)
```

AST · строки 42–45

```
43 Инициализирует — : FormatName(InFormat)
44 Пустое тело функции.
```

<a id="sym-1521908"></a>

## FEditorShaderStableInfo::OpenLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 47 · function

```
void FEditorShaderStableInfo::OpenLibrary(FString const & Name)
```

AST · строки 47–55

```
49 Вызывает check(LibraryName.Len() == 0)
50 Вызывает check(Name.Len() > 0)
51 Записывает в LibraryName значение Name
52 Вызывает StableMap.Empty()
53 Вызывает StableMapsToCopy.Empty()
54 Записывает в bHasCopied значение false
```

<a id="sym-1521909"></a>

## FEditorShaderStableInfo::CloseLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 57 · function

```
void FEditorShaderStableInfo::CloseLibrary(FString const & Name)
```

AST · строки 57–61

```
59 Вызывает check(LibraryName == Name)
60 Записывает в LibraryName значение TEXT("")
```

<a id="sym-1521910"></a>

## FEditorShaderStableInfo::AddShader

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 63 · function

```
void FEditorShaderStableInfo::AddShader(FStableShaderKeyAndValue & StableKeyValue,EMergeRule MergeRule)
```

AST · строки 63–93

```
65 Объявляет — const TUniquePtr<FStableShaderKeyAndValue>* Existing = StableMap.Find(StableKeyValue);
66 Если (Existing)
68   Выбор ветви — switch (MergeRule)
70     Ветка EMergeRule::KeepExisting
71       Завершает вызов без значения
72     Ветка EMergeRule::OverwriteUnmodifiedWarnModified
73       Если ((**Existing).OutputHash != StableKeyValue.OutputHash)
75         Вызывает UE_LOGF(LogShaderLibrary, Warning, "Duplicate key in stable shader library, but different output, skipping new item:")
76         Вызывает UE_LOGF(LogShaderLibrary, Warning, "    Existing: %ls", *(**Existing).ToString())
77         Вызывает UE_LOGF(LogShaderLibrary, Warning, "    New     : %ls", *StableKeyValue.ToString())
78         Завершает вызов без значения
80       Записывает в *Existing->Get() значение StableKeyValue
81       Завершает вызов без значения
82     Ветка default
83       Вызывает checkNoEntry()
84       Выходит из ближайшего цикла или switch — break;
88 Вызывает StableMap.Add(MakeUnique<FStableShaderKeyAndValue>(StableKeyValue))
89 Если (bHasCopied)
91   Вызывает StableMapsToCopy.Add(MakeUnique<FStableShaderKeyAndValue>(StableKeyValue))
```

<a id="sym-1521911"></a>

## FEditorShaderStableInfo::AddShaderCodeLibraryFromDirectory

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 95 · function

```
void FEditorShaderStableInfo::AddShaderCodeLibraryFromDirectory(const FString & BaseDir,EMergeRule MergeRule)
```

AST · строки 95–107

```
97 Объявляет — using namespace UE::ShaderLibrary::Private;
99 Объявляет — TArray<FStableShaderKeyAndValue> StableKeys;
100 Если (UE::PipelineCacheUtilities::LoadStableKeysFile(GetStableInfoArchiveFilename(BaseDir, LibraryName, FormatName), StableKeys))
102   Перебор — for (FStableShaderKeyAndValue& Item : StableKeys)
104     Вызывает AddShader(Item, MergeRule)
```

<a id="sym-1521912"></a>

## FEditorShaderStableInfo::AddExistingShaderCodeLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 109 · function

```
void FEditorShaderStableInfo::AddExistingShaderCodeLibrary(FString const & OutputDir)
```

AST · строки 109–135

```
111 Объявляет — using namespace UE::ShaderLibrary::Private;
113 Вызывает check(LibraryName.Len() > 0)
115 Объявляет — bool bLibraryExistsInSavedShadersDir = false;
117 Объявляет — const FString ShaderIntermediateLocation = GetShaderCodeIntermediatePath() / FormatName.ToString();
118 Объявляет — TArray<FString> ShaderFiles;
119 Вызывает ShaderFindFiles(ShaderFiles, *ShaderIntermediateLocation, *StableExtension)
120 Объявляет — FString ExpectedFileNameText = LibraryName + TEXT("-") + FormatName.ToString() + TEXT(".");
122 Перебор — for (const FString& ShaderFileName : ShaderFiles)
124   Если (ShaderFileName.Contains(ExpectedFileNameText))
126     Записывает в bLibraryExistsInSavedShadersDir значение true
127     Выходит из ближайшего цикла или switch — break;
131 Если (bLibraryExistsInSavedShadersDir)
133   Вызывает AddShaderCodeLibraryFromDirectory(OutputDir, EMergeRule::KeepExisting)
```

<a id="sym-1521913"></a>

## FEditorShaderStableInfo::SaveToDisk

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 137 · function

```
bool FEditorShaderStableInfo::SaveToDisk(FString const & OutputDir,FString & OutSCLCSVPath)
```

AST · строки 137–236

```
139 Объявляет — using namespace UE::ShaderLibrary::Private;
141 Вызывает check(LibraryName.Len() > 0)
142 Записывает в OutSCLCSVPath значение FString()
144 Если (StableMap.IsEmpty())
148   Возвращает true
151 Объявляет — bool bSuccess = IFileManager::Get().MakeDirectory(*OutputDir, true);
153 Объявляет — EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(FormatName);
156 Если (bSuccess)
159   Объявляет — FString IntermediateFormatPath = GetStableInfoArchiveFilename(GetShaderCodeIntermediatePath() / FormatName.ToString(), LibraryName, FormatName);
163   Если (!UE::PipelineCacheUtilities::SaveStableKeysFile(IntermediateFormatPath, StableMap))
165     Вызывает UE_LOGF(LogShaderLibrary, Error, "Could not save stable map to file '%ls'", *IntermediateFormatPath)
169   Если (UE_BUILD_DEBUG)
171     Объявляет — TArray<FStableShaderKeyAndValue> LoadedBack;
172     Если (!UE::PipelineCacheUtilities::LoadStableKeysFile(IntermediateFormatPath, LoadedBack))
174       Вызывает UE_LOGF(LogShaderLibrary, Error, "Saved stable map could not be loaded back (from file '%ls')", *IntermediateFormatPath)
176     Иначе
178       Если (LoadedBack.Num() != StableMap.Num())
180         Вызывает UE_LOGF(LogShaderLibrary, Error, "Loaded stable map has a different number of entries (%d) than a saved one (%d)", LoadedBack.Num(), StableMap.Num())
182       Иначе
184         Перебор — for (FStableShaderKeyAndValue& Value : LoadedBack)
186           Вызывает Value.ComputeKeyHash()
187           Если (!StableMap.Contains(Value))
189             Вызывает UE_LOGF(LogShaderLibrary, Error, "Loaded stable map has an entry that is not present in the saved one")
190             Вызывает UE_LOGF(LogShaderLibrary, Error, "  %ls", *Value.ToString())
199   Объявляет — FString OutputFilePath = GetStableInfoArchiveFilename(OutputDir, LibraryName, FormatName);
201   Если (FParse::Param(FCommandLine::Get(), TEXT("mirrorshkfiles")))
203     Объявляет — FString MirrorLocation;
204     Вызывает GConfig->GetString(TEXT("/Script/Engine.ShaderCompilerStats"), TEXT("SHKFilesLocation"), MirrorLocation, GGameIni)
205     Если (!MirrorLocation.IsEmpty())
207       Объявляет — FString TargetType = "Default";
208       Вызывает FParse::Value(FCommandLine::Get(), TEXT("target="), TargetType)
209       Если (TargetType == TEXT("Default"))
211         Вызывает FParse::Value(FCommandLine::Get(), TEXT("targetplatform="), TargetType)
213       Объявляет — const FString CopyLocation = FPaths::Combine(*MirrorLocation, FString::Printf(TEXT("%s-%s-%d-%s-%s-%s.shk"), *FApp::GetBranchName(), FApp::GetProjectName(), FEngineVersion::Current().GetChangelist(), *TargetType, *LibraryName, *FormatName.ToString()));
214       Объявляет — const uint32 CopyResult = IFileManager::Get().Copy(*CopyLocation, *IntermediateFormatPath, true, true);
215       Если (CopyResult == COPY_Fail)
217         Вызывает UE_LOGF(LogShaderLibrary, Warning, "Copy from Src: %ls to Dest: %ls failed.", *IntermediateFormatPath, *CopyLocation)
223   Объявляет — uint32 Result = IFileManager::Get().Copy(*OutputFilePath, *IntermediateFormatPath, true, true);
224   Если (Result == COPY_OK)
226     Записывает в OutSCLCSVPath значение OutputFilePath
228   Иначе
230     Вызывает UE_LOGF(LogShaderLibrary, Error, "FEditorShaderStableInfo copy failed to %ls. Failed to finalize Shared Shader Library %ls with format %ls", *OutputFilePath, *LibraryName, *FormatName.ToString())
231     Записывает в bSuccess значение false
235 Возвращает bSuccess
```

<a id="sym-1521914"></a>

## FEditorShaderStableInfo::HasDataToCopy

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 238 · function

```
bool FEditorShaderStableInfo::HasDataToCopy() const
```

AST · строки 238–242

```
241 Возвращает bHasCopied ? !StableMapsToCopy.IsEmpty() : !StableMap.IsEmpty()
```

<a id="sym-1521915"></a>

## FEditorShaderStableInfo::CopyToCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 244 · function

```
void FEditorShaderStableInfo::CopyToCompactBinary(FCbWriter & Writer)
```

AST · строки 244–280

```
247 Объявляет — const FStableShaderSet& StableMapBeingCopied = bHasCopied ? StableMapsToCopy : StableMap;
250 Объявляет — TArray<FShaderHash> Hashes;
251 Объявляет — TMap<FShaderHash, int32> HashToIndex;
252 Объявляет — auto IndexHash = [&Hashes, &HashToIndex](const FShaderHash& Hash) { if (HashToIndex.Find(Hash) == nullptr) { Hashes.Add(Hash); HashToIndex.Add(Hash, Hashes.Num() - 1); } };
260 Перебор — for (const TUniquePtr<FStableShaderKeyAndValue>& StableInfo : StableMapBeingCopied)
262   Вызывает IndexHash(StableInfo->PipelineHash)
263   Вызывает IndexHash(StableInfo->OutputHash)
266 Вызывает Writer.BeginObject()
268 Операция — Writer << "Hashes" << Hashes
269 Вызывает Writer.BeginArray("StableShaderKeyAndValues")
270 Перебор — for (const TUniquePtr<FStableShaderKeyAndValue>& StableInfo : StableMapBeingCopied)
272   Вызывает WriteToCompactBinary(Writer, *StableInfo, HashToIndex)
274 Вызывает Writer.EndArray()
276 Вызывает Writer.EndObject()
278 Вызывает StableMapsToCopy.Empty()
279 Записывает в bHasCopied значение true
```

<a id="sym-1521916"></a>

## FEditorShaderStableInfo::CopyToCompactBinary::__anon8348106b0102

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 253 · function

```
FEditorShaderStableInfo::CopyToCompactBinary::__anon8348106b0102(const FShaderHash& Hash)
```

Лямбда AST · строки 253–259

```
252 Захват лямбды — [&Hashes, &HashToIndex]
254 Если (HashToIndex.Find(Hash) == nullptr)
256   Вызывает Hashes.Add(Hash)
257   Вызывает HashToIndex.Add(Hash, Hashes.Num() - 1)
```

<a id="sym-1521917"></a>

## FEditorShaderStableInfo::AppendFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.cpp, строка 282 · function

```
bool FEditorShaderStableInfo::AppendFromCompactBinary(FCbFieldView Field)
```

AST · строки 282–306

```
284 Объявляет — TArray<FShaderHash> Hashes;
285 Если (!LoadFromCompactBinary(Field["Hashes"], Hashes))
288   Возвращает false
290 Объявляет — FCbFieldView StableShaderKeyAndValuesField = Field["StableShaderKeyAndValues"];
291 Объявляет — int32 NumInfos = StableShaderKeyAndValuesField.AsArrayView().Num();
292 Объявляет — bool bOk = !StableShaderKeyAndValuesField.HasError();
293 Перебор — for (FCbFieldView InfoView : StableShaderKeyAndValuesField)
295   Объявляет — FStableShaderKeyAndValue StableInfo;
296   Если (LoadFromCompactBinary(InfoView, StableInfo, Hashes))
298     Вызывает AddShader(StableInfo, EMergeRule::OverwriteUnmodifiedWarnModified)
300   Иначе
302     Записывает в bOk значение false
305 Возвращает bOk
```

<a id="sym-1521918"></a>

## FEditorShaderStableInfo::FEditorShaderStableInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 19 · prototype

```
FEditorShaderStableInfo::FEditorShaderStableInfo(FName InFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521907)

<a id="sym-1521919"></a>

## FEditorShaderStableInfo::OpenLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 21 · prototype

```
void FEditorShaderStableInfo::OpenLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521908)

<a id="sym-1521920"></a>

## FEditorShaderStableInfo::CloseLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 23 · prototype

```
void FEditorShaderStableInfo::CloseLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521909)

<a id="sym-1521921"></a>

## FEditorShaderStableInfo::AddShader

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 37 · prototype

```
void FEditorShaderStableInfo::AddShader(FStableShaderKeyAndValue & StableKeyValue,EMergeRule MergeRule)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521910)

<a id="sym-1521922"></a>

## FEditorShaderStableInfo::AddShaderCodeLibraryFromDirectory

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 39 · prototype

```
void FEditorShaderStableInfo::AddShaderCodeLibraryFromDirectory(const FString & BaseDir,EMergeRule MergeRule)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521911)

<a id="sym-1521923"></a>

## FEditorShaderStableInfo::FinishPopulate

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 41 · function

```
void FEditorShaderStableInfo::FinishPopulate(FString const & OutputDir)
```

Передаёт управление AddExistingShaderCodeLibrary с аргументами OutputDir. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает AddExistingShaderCodeLibrary(OutputDir)
```

<a id="sym-1521924"></a>

## FEditorShaderStableInfo::SaveToDisk

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 46 · prototype

```
bool FEditorShaderStableInfo::SaveToDisk(FString const & OutputDir,FString & OutSCLCSVPath)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521913)

<a id="sym-1521925"></a>

## FEditorShaderStableInfo::HasDataToCopy

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 48 · prototype

```
bool FEditorShaderStableInfo::HasDataToCopy() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521914)

<a id="sym-1521926"></a>

## FEditorShaderStableInfo::CopyToCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 50 · prototype

```
void FEditorShaderStableInfo::CopyToCompactBinary(FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521915)

<a id="sym-1521927"></a>

## FEditorShaderStableInfo::AppendFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 52 · prototype

```
bool FEditorShaderStableInfo::AppendFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521917)

<a id="sym-1521928"></a>

## FEditorShaderStableInfo::AddExistingShaderCodeLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/EditorShaderStableInfo.h, строка 55 · prototype

```
void FEditorShaderStableInfo::AddExistingShaderCodeLibrary(FString const & OutputDir)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521912)

<a id="sym-1521929"></a>

## GetShaderCodeArchivePriority

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 109 · function

```
int32 GetShaderCodeArchivePriority()
```

AST · строки 109–124

```
111 Выбор ветви — switch (GPreloadShaderPriority)
113   Ветка 4
114     Возвращает IoDispatcherPriority_Max
115   Ветка 3
116     Возвращает IoDispatcherPriority_High
117   Ветка 1
118     Возвращает IoDispatcherPriority_Low
119   Ветка 0
120     Возвращает IoDispatcherPriority_Min
121   Ветка default
122     Возвращает IoDispatcherPriority_Medium
```

<a id="sym-1521930"></a>

## __anon49926b5a0111::IsCreateShadersOnLoadEnabled

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 129 · function

```
bool __anon49926b5a0111::IsCreateShadersOnLoadEnabled()
```

AST · строки 129–133

```
131 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.CreateShadersOnLoad"));
132 Возвращает CVar && CVar->GetInt() != 0
```

<a id="sym-1521931"></a>

## FSerializedShaderArchive::FindShaderMapWithKey

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 137 · function

```
int32 FSerializedShaderArchive::FindShaderMapWithKey(const FShaderHash & Hash,uint32 Key) const
```

AST · строки 137–147

```
139 Цикл — for (uint32 Index = ShaderMapHashTable.First(Key); ShaderMapHashTable.IsValid(Index); Index = ShaderMapHashTable.Next(Index))
141   Если (ShaderMapHashes[Index] == Hash)
143     Возвращает Index
146 Возвращает INDEX_NONE
```

<a id="sym-1521932"></a>

## FSerializedShaderArchive::FindShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 149 · function

```
int32 FSerializedShaderArchive::FindShaderMap(const FShaderHash & Hash) const
```

AST · строки 149–153

```
151 Объявляет — const uint32 Key = GetTypeHash(Hash);
152 Возвращает FindShaderMapWithKey(Hash, Key)
```

<a id="sym-1521933"></a>

## FSerializedShaderArchive::FindOrAddShaderMapNonEditorInternal

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 156 · function

```
bool FSerializedShaderArchive::FindOrAddShaderMapNonEditorInternal(const FShaderHash & Hash,int32 & OutIndex)
```

AST · строки 156–170

```
158 Объявляет — const uint32 Key = GetTypeHash(Hash);
159 Объявляет — int32 Index = FindShaderMapWithKey(Hash, Key);
160 Объявляет — bool bAdded = Index == INDEX_NONE;
161 Если (bAdded)
163   Записывает в Index значение ShaderMapHashes.Add(Hash)
164   Вызывает ShaderMapEntries.AddDefaulted()
165   Вызывает check(ShaderMapEntries.Num() == ShaderMapHashes.Num())
166   Вызывает ShaderMapHashTable.Add(Key, Index)
168 Записывает в OutIndex значение Index
169 Возвращает bAdded
```

<a id="sym-1521934"></a>

## FSerializedShaderArchive::FindOrAddShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 172 · function

```
bool FSerializedShaderArchive::FindOrAddShaderMap(const FShaderHash & Hash,int32 & OutIndex,const FShaderMapAssetPaths * AssociatedAssets)
```

AST · строки 172–185

```
175 Ветка препроцессора — #if WITH_EDITORONLY_DATA
176   Объявляет — FShaderMapAssetPaths Buffer;
177   Если (!AssociatedAssets)
179     Записывает в AssociatedAssets значение &Buffer
181   Возвращает FindOrAddShaderMapEditor(Hash, OutIndex, AssociatedAssets, ECookShaderLibrarySource::CurrentCook)
182   Ветка препроцессора — #else
183     Возвращает FindOrAddShaderMapNonEditor(Hash, OutIndex)
```

<a id="sym-1521935"></a>

## FSerializedShaderArchive::FindOrAddShaderMapEditor

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 188 · function

```
bool FSerializedShaderArchive::FindOrAddShaderMapEditor(const FShaderHash & Hash,int32 & OutIndex,const FShaderMapAssetPaths * AssociatedAssets,ECookShaderLibrarySource CookSource)
```

AST · строки 188–261

```
191 Объявляет — const bool bResult = FindOrAddShaderMapNonEditorInternal(Hash, OutIndex);
193 Объявляет — FShaderMapAssetPaths AssociatedAssetsProxy;
194 Если (!AssociatedAssets || AssociatedAssets->IsEmpty())
196   Вызывает UE_LOGF(LogShaderLibrary, Error, "FindOrAddShaderMapEditor must be called with non-empty AssociatedAssets using the ShaderMap. " "ShaderMaps without assets will be pruned. Pass NAME_None for ShaderMaps that are re-added on every cook. " "Hash %ls is being assigned to NAME_None and will be pruned next cook.", *Hash.ToString())
199   Вызывает AssociatedAssetsProxy.Add(NAME_None)
200   Записывает в AssociatedAssets значение &AssociatedAssetsProxy
203 Перебор — for (FName Asset : *AssociatedAssets)
205   Объявляет — FShaderMapAssetAssociations::FAssociatedAssetData* AssetData = ShaderMapAssetAssociations.FindAsset(Asset);
206   Если (AssetData)
208     Если (UE::ShaderLibrary::Private::bIncrementalCookPruningEnabled)
212       Если (CookSource >= ECookShaderLibrarySource::PreviousIncremental && AssetData->LatestSource < ECookShaderLibrarySource::PreviousIncremental)
215         Переходит к следующей итерации — continue;
219       Если (CookSource == ECookShaderLibrarySource::CurrentCook && AssetData->LatestSource >= ECookShaderLibrarySource::PreviousIncremental)
222         Вызывает ShaderMapAssetAssociations.RemoveAsset(Asset)
224         Записывает в AssetData значение &ShaderMapAssetAssociations.FindOrAddAsset(Asset, Hash)
226       Иначе
230         Вызывает ShaderMapAssetAssociations.FindOrAddAsset(Asset, Hash)
233     Иначе
237       Вызывает ShaderMapAssetAssociations.FindOrAddAsset(Asset, Hash)
242     Вызывает AssetData->MergeSource(CookSource)
244   Иначе
244     Если (Asset.IsNone() && UE::ShaderLibrary::Private::bIncrementalCookPruningEnabled && CookSource >= ECookShaderLibrarySource::PreviousIncremental)
251       Переходит к следующей итерации — continue;
253     Иначе
256       Записывает в ShaderMapAssetAssociations.FindOrAddAsset(Asset, Hash).LatestSource значение CookSource
260 Возвращает bResult
```

<a id="sym-1521936"></a>

## FSerializedShaderArchive::FindOrAddShaderMapNonEditor

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 263 · function

```
bool FSerializedShaderArchive::FindOrAddShaderMapNonEditor(const FShaderHash & Hash,int32 & OutIndex)
```

Возвращает результат FindOrAddShaderMapNonEditorInternal с аргументами Hash, OutIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FindOrAddShaderMapNonEditorInternal(Hash, OutIndex)
```

<a id="sym-1521937"></a>

## FSerializedShaderArchive::FindShaderWithKey

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 271 · function

```
int32 FSerializedShaderArchive::FindShaderWithKey(const FShaderHash & Hash,uint32 Key) const
```

AST · строки 271–281

```
273 Цикл — for (uint32 Index = ShaderHashTable.First(Key); ShaderHashTable.IsValid(Index); Index = ShaderHashTable.Next(Index))
275   Если (ShaderHashes[Index] == Hash)
277     Возвращает Index
280 Возвращает INDEX_NONE
```

<a id="sym-1521938"></a>

## FSerializedShaderArchive::FindShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 283 · function

```
int32 FSerializedShaderArchive::FindShader(const FShaderHash & Hash) const
```

AST · строки 283–287

```
285 Объявляет — const uint32 Key = GetTypeHash(Hash);
286 Возвращает FindShaderWithKey(Hash, Key)
```

<a id="sym-1521939"></a>

## FSerializedShaderArchive::FindOrAddShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 290 · function

```
bool FSerializedShaderArchive::FindOrAddShader(const FShaderHash & Hash,int32 & OutIndex)
```

AST · строки 290–308

```
292 Объявляет — const uint32 Key = GetTypeHash(Hash);
293 Записывает в OutIndex значение FindShaderWithKey(Hash, Key)
294 Если (OutIndex == INDEX_NONE)
296   Записывает в OutIndex значение ShaderHashes.Add(Hash)
297   Вызывает ShaderEntries.AddDefaulted()
298   Вызывает check(ShaderEntries.Num() == ShaderHashes.Num())
299   Вызывает ShaderHashTable.Add(Key, OutIndex)
300   Ветка препроцессора — #if WITH_EDITORONLY_DATA
301     Вызывает ShaderTypes.AddDefaulted()
302     Вызывает checkf(ShaderTypes.Num() == ShaderEntries.Num(), TEXT("Mismatch in number of shader (%d) and shader type (%d) entries when adding shader to archive"), ShaderEntries.Num(), ShaderTypes.Num())
304   Возвращает true
307 Возвращает false
```

<a id="sym-1521940"></a>

## FSerializedShaderArchive::RemoveLastAddedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 310 · function

```
void FSerializedShaderArchive::RemoveLastAddedShader()
```

AST · строки 310–322

```
312 Вызывает check(!ShaderEntries.IsEmpty() && ShaderEntries.Num() == ShaderHashes.Num())
313 Объявляет — int32 ShaderIndex = ShaderEntries.Num() - 1;
314 Объявляет — const uint32 Key = GetTypeHash(ShaderHashes[ShaderIndex]);
315 Вызывает ShaderHashTable.Remove(Key, ShaderIndex)
316 Вызывает ShaderHashes.RemoveAt(ShaderIndex)
317 Вызывает ShaderEntries.RemoveAt(ShaderIndex)
318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
319   Вызывает ShaderTypes.RemoveAt(ShaderIndex)
320   Вызывает checkf(ShaderTypes.Num() == ShaderEntries.Num(), TEXT("Mismatch in number of shader (%d) and shader type (%d) entries when removing last added shader from archive"), ShaderEntries.Num(), ShaderTypes.Num())
```

<a id="sym-1521941"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 325 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FSerializedShaderArchive & Archive)
```

Границы Ctags · строки 325–367

```
327 Объявляет — TArray64<uint8> SerializedBytes;
329 Объявляет — FMemoryWriter64 SerializeArchive(SerializedBytes);
330 Вызывает const_cast<FSerializedShaderArchive&>(Archive).Serialize(SerializeArchive)
333 Вызывает checkf(Archive.ShaderTypes.Num() == Archive.ShaderEntries.Num(), TEXT("Mismatch in number of shader (%d) and shader type (%d) entries when serializing shader archive"), Archive.ShaderEntries.Num(), Archive.ShaderTypes.Num())
335 Вызывает Writer.BeginObject()
337 Операция — Writer << "SerializedBytes"
338 Вызывает Writer.AddBinary(FMemoryView(SerializedBytes.GetData(), SerializedBytes.Num()))
339 Вызывает SerializedBytes.Empty()
342 Вызывает Writer.BeginArray("ShaderMapAssetAssociations")
343 Перебор — for (const TPair<FName, FShaderMapAssetAssociations::FAssociatedAssetData>& Pair : Archive.ShaderMapAssetAssociations.ViewAssets())
345   Вызывает Writer.BeginArray()
346   Операция — Writer << Pair.Key
347   Операция — Writer << (uint8)Pair.Value.LatestSource
348   Операция — Writer << Pair.Value.ShaderMaps
349   Вызывает Writer.EndArray()
351 Вызывает Writer.EndArray()
353 Вызывает Writer.BeginArray("ShaderTypes")
354 Перебор — for (const FSerializedShaderArchive::FShaderTypeHashes& SingleShaderTypes : Archive.ShaderTypes)
356   Вызывает Writer.BeginArray()
357   Перебор — for (uint64 ShaderTypeHash : SingleShaderTypes.Data)
359     Операция — Writer << ShaderTypeHash
361   Вызывает Writer.EndArray()
363 Вызывает Writer.EndArray()
365 Вызывает Writer.EndObject()
366 Возвращает Writer
```

<a id="sym-1521942"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 369 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FSerializedShaderArchive & OutArchive)
```

AST · строки 369–463

```
371 Объявляет — FMemoryView SerializedBytes = Field["SerializedBytes"].AsBinaryView();
373 Объявляет — FMemoryReaderView SerializeArchive(SerializedBytes);
374 Вызывает OutArchive.Serialize(SerializeArchive)
375 Если (SerializeArchive.IsError())
377   Записывает в OutArchive значение FSerializedShaderArchive()
378   Возвращает false
382 Объявляет — bool bOk = true;
384 Объявляет — FCbFieldView ShaderCodeToAssetsField = Field["ShaderCodeToAssets"];
385 Если (ShaderCodeToAssetsField.AsArrayView().Num() > 0)
388   Записывает в OutArchive значение FSerializedShaderArchive()
389   Возвращает false
395 Объявляет — FCbFieldView ShaderMapAssetAssociationsField = Field["ShaderMapAssetAssociations"];
396 Объявляет — int32 NumAssets = ShaderMapAssetAssociationsField.AsArrayView().Num() / 2;
397 Записывает в bOk значение !ShaderMapAssetAssociationsField.HasError() && bOk
398 Вызывает OutArchive.ShaderMapAssetAssociations.ReserveAssets(NumAssets)
400 Перебор — for (FCbFieldView AssetFieldIter : ShaderMapAssetAssociationsField)
402   Объявляет — FCbArrayView AssetField = AssetFieldIter.AsArrayView();
403   Если (AssetField.Num() < 3)
405     Записывает в bOk значение false
406     Переходит к следующей итерации — continue;
408   Объявляет — FCbFieldViewIterator ArrayIter = AssetField.CreateViewIterator();
409   Объявляет — FName AssetName;
410   Объявляет — TArray<FShaderHash> ShaderMaps;
411   Объявляет — ShaderCodeArchive::ECookShaderLibrarySource LatestSource = ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook;
412   Записывает в bOk значение LoadFromCompactBinary(*ArrayIter++, AssetName) && bOk
413   Объявляет — uint8 LatestSourceInt = 0xFF;
414   Если (LoadFromCompactBinary(*ArrayIter++, LatestSourceInt) && LatestSourceInt >= (uint8)ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook && LatestSourceInt <= (uint8)ShaderCodeArchive::ECookShaderLibrarySource::PreviousIncremental)
418     Записывает в LatestSource значение (ShaderCodeArchive::ECookShaderLibrarySource)LatestSourceInt
420   Иначе
422     Записывает в bOk значение false
424   Записывает в bOk значение LoadFromCompactBinary(*ArrayIter++, ShaderMaps) && bOk
425   Если (bOk && ShaderMaps.Num() > 0)
427     Объявляет — FShaderMapAssetAssociations::FAssociatedAssetData* AssetData;
428     Записывает в AssetData значение &OutArchive.ShaderMapAssetAssociations.FindOrAddAsset(AssetName, ShaderMaps[0])
429     Записывает в AssetData->LatestSource значение LatestSource
430     Цикл — for (int32 Index = 1; Index < ShaderMaps.Num(); ++Index)
432       Вызывает OutArchive.ShaderMapAssetAssociations.FindOrAddAsset(AssetName, ShaderMaps[Index])
439 Объявляет — FCbFieldView ShaderTypesField = Field["ShaderTypes"];
440 Записывает в bOk значение !ShaderTypesField.HasError() && bOk
441 Вызывает OutArchive.ShaderTypes.Empty(ShaderTypesField.AsArrayView().Num())
442 Объявляет — FCbFieldViewIterator It = ShaderTypesField.CreateViewIterator();
443 Цикл с условием — while (It)
445   Записывает в bOk значение !It->HasError() && bOk
446   Объявляет — FSerializedShaderArchive::FShaderTypeHashes& ShaderTypeHashes = OutArchive.ShaderTypes.AddDefaulted_GetRef();
447   Объявляет — FCbArrayView ArrayView = It.AsArrayView();
448   Вызывает ShaderTypeHashes.Data.Reserve(ArrayView.Num())
449   Цикл — for (FCbFieldViewIterator ArrayIt = It.AsArrayView().CreateViewIterator(); ArrayIt; ++ArrayIt)
451     Вызывает ShaderTypeHashes.Data.Add(ArrayIt.AsUInt64())
453   Операция — It++
456 Вызывает checkf(OutArchive.ShaderTypes.Num() == OutArchive.ShaderEntries.Num(), TEXT("Mismatch in number of shader (%d) and shader type (%d) entries when loading shader archive from compact binary"), OutArchive.ShaderEntries.Num(), OutArchive.ShaderTypes.Num())
462 Возвращает bOk
```

<a id="sym-1521943"></a>

## FShaderUsageVisualizer::Initialize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 469 · function

```
void FShaderUsageVisualizer::Initialize(const int32 InNumShaders)
```

AST · строки 469–473

```
471 Объявляет — FScopeLock Lock(&VisualizeLock);
472 Записывает в NumShaders значение InNumShaders
```

<a id="sym-1521944"></a>

## FShaderUsageVisualizer::SaveShaderUsageBitmap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 475 · function

```
void FShaderUsageVisualizer::SaveShaderUsageBitmap(const FString & Name,EShaderPlatform ShaderPlatform)
```

AST · строки 475–574

```
477 Если (GShaderCodeLibraryVisualizeShaderUsage)
479   Если (NumShaders)
481     Если (IImageWrapperModule* ImageWrapperModule = FModuleManager::Get().GetModulePtr<IImageWrapperModule>(TEXT("ImageWrapper")))
483       Если (TSharedPtr<IImageWrapper> PNGImageWrapper = ImageWrapperModule->CreateImageWrapper(EImageFormat::PNG))
485         Вызывает UE_LOGF(LogShaderLibrary, Log, "Creating shader usage bitmap for archive %ls (NumShaders: %d, preloaded %d, created %d)", *Name, NumShaders, PreloadedShaders.Num(), CreatedShaders.Num())
488         Объявляет — int32 ImageDimension = static_cast<int32>(FMath::Sqrt(static_cast<float>(NumShaders))) + 1;
489         Объявляет — TArray<FColor> ShaderUsageBitmap;
490         Вызывает ShaderUsageBitmap.Reserve(ImageDimension * ImageDimension)
493         Объявляет — FColor UnusedShaderColor(128, 128, 128);
494         Объявляет — FColor PreloadedShaderColor(192, 192, 192);
495         Объявляет — FColor ExplicitlyPreloadedShaderColor(0, 255, 0);
496         Объявляет — FColor PreloadedAndDecompressedShaderColor(0, 0, 255);
497         Объявляет — FColor NotPreloadedButDecompressedShaderColor(255, 0, 0);
498         Объявляет — FColor CreatedShaderColor(255, 255, 255);
500         Цикл — for (int32 Idx = 0; Idx < NumShaders; ++Idx)
502           Вызывает ShaderUsageBitmap.Add(UnusedShaderColor)
505         Вызывает ShaderUsageBitmap.AddZeroed(ImageDimension * ImageDimension - NumShaders)
506         Вызывает check(ShaderUsageBitmap.Num() == ImageDimension * ImageDimension)
510         Объявляет — FScopeLock Lock(&VisualizeLock);
513         Перебор — for (int32 ShaderIdx : PreloadedShaders)
515           Записывает в ShaderUsageBitmap[ShaderIdx] значение PreloadedShaderColor
519         Перебор — for (int32 ShaderIdx : ExplicitlyPreloadedShaders)
521           Записывает в ShaderUsageBitmap[ShaderIdx] значение ExplicitlyPreloadedShaderColor
525         Перебор — for (int32 ShaderIdx : DecompressedShaders)
527           Объявляет — bool bShaderWasRequestedToBePreloaded = ExplicitlyPreloadedShaders.Contains(ShaderIdx);
528           Записывает в ShaderUsageBitmap[ShaderIdx] значение bShaderWasRequestedToBePreloaded ? PreloadedAndDecompressedShaderColor : NotPreloadedButDecompressedShaderColor
531         Перебор — for (int32 ShaderIdx : CreatedShaders)
533           Записывает в ShaderUsageBitmap[ShaderIdx] значение CreatedShaderColor
537         Объявляет — bool bSet = PNGImageWrapper->SetRaw(ShaderUsageBitmap.GetData(), ShaderUsageBitmap.Num() * sizeof(FColor), ImageDimension, ImageDimension, ERGBFormat::BGRA, 8);
540         Если (bSet)
542           Объявляет — TArray64<uint8> CompressedData = PNGImageWrapper->GetCompressed(100);
544           Объявляет — const FString Filename = FString::Printf(TEXT("%s_%s_RuntimeShaderUsage_%s.png"), *Name, *LexToString(ShaderPlatform), *FDateTime::Now().ToString());
545           Объявляет — const FString SaveDir = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("Profiling"));
546           Объявляет — const FString FilePath = FPaths::Combine(SaveDir, Filename);
548           Если (!FFileHelper::SaveArrayToFile(CompressedData, *FilePath))
550             Вызывает UE_LOGF(LogShaderLibrary, Warning, "Couldn't write shader usage bitmap %ls", *FilePath)
552           Иначе
554             Вызывает UE_LOGF(LogShaderLibrary, Log, "Saved shader usage bitmap %ls. Legend: shaders not loaded from disk - dark grey, loaded to RAM explicitly - green, loaded as part of their compressed group - bright grey, decompressed: blue if they were loaded explicitly, red if just because they were a part of the group. Actually created shaders - white", *FilePath)
558         Иначе
560           Вызывает UE_LOGF(LogShaderLibrary, Warning, "Error creating shader usage bitmap for archive %ls (NumShaders: %d, preloaded %d, created %d) - cannot create a PNG image", *Name, NumShaders, PreloadedShaders.Num(), CreatedShaders.Num())
563       Иначе
565         Вызывает UE_LOGF(LogShaderLibrary, Warning, "Couldn't create shader usage bitmap for archive %ls (NumShaders: %d, preloaded %d, created %d) - cannot create ImageWrapper for PNG format", *Name, NumShaders, PreloadedShaders.Num(), CreatedShaders.Num())
568     Иначе
570       Вызывает UE_LOGF(LogShaderLibrary, Warning, "Couldn't create shader usage bitmap for archive %ls (NumShaders: %d, preloaded %d, created %d) - no ImageWrapper module", *Name, NumShaders, PreloadedShaders.Num(), CreatedShaders.Num())
```

<a id="sym-1521945"></a>

## GetDecompressionFailureExtraMessage

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 578 · function

```
FString GetDecompressionFailureExtraMessage()
```

AST · строки 578–599

```
580 Объявляет — FString Brand = FPlatformMisc::GetCPUBrand();
586 Ветка препроцессора — #if 0
587   Объявляет — bool Is900K = ( Brand.Find(TEXT("900K")) != INDEX_NONE ) || ( Brand.Find(TEXT("900-K")) != INDEX_NONE ) || ( Brand.Find(TEXT("900 K")) != INDEX_NONE );
592   Если ( ! Is900K )
594     Возвращает FString()
598 Возвращает FString::Printf(TEXT("The CPU (%s) may be unstable; for details see http://www.radgametools.com/oodleintel.htm"),*Brand)
```

<a id="sym-1521946"></a>

## ShaderCodeArchive::DecompressShaderWithOodle

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 601 · function

```
void ShaderCodeArchive::DecompressShaderWithOodle(uint8 * OutDecompressedShader,int64 UncompressedSize,const uint8 * CompressedShaderCode,int64 CompressedSize)
```

AST · строки 601–610

```
604 Объявляет — bool bSucceed = FCompression::UncompressMemory(NAME_Oodle, OutDecompressedShader, UncompressedSize, CompressedShaderCode, CompressedSize);
605 Если (!bSucceed)
607   Вызывает UE_LOGF(LogShaderLibrary, Fatal, "ShaderCodeArchive::DecompressShader(): Could not decompress shader with Oodle. %ls", *GetDecompressionFailureExtraMessage())
```

<a id="sym-1521947"></a>

## __anon49926b5a0211::DecompressShadergroupWithOodleAndExtraLogging

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 614 · function

```
void __anon49926b5a0211::DecompressShadergroupWithOodleAndExtraLogging(const int32 GroupIndex,const FIoChunkId & GroupHash,FIoStoreShaderGroupEntry & Entry,const int32 ShaderIndex,const uint64 ShaderInGroupIndex,const FShaderHash & ShaderHash,uint8 * OutDecompressedShader,int64 UncompressedSize,const uint8 * CompressedShaderCode,int64 CompressedSize)
```

AST с фрагментами · строки 614–631

```
618 Объявляет — bool bSucceed = FCompression::UncompressMemory(NAME_Oodle, OutDecompressedShader, UncompressedSize, CompressedShaderCode, CompressedSize);
619 Если (!bSucceed)
621   Вызывает UE_LOG(LogShaderLibrary, Fatal, TEXT("DecompressShaderWithOodleAndExtraLogging(): Could not decompress shader group with Oodle. Group Index: %d Group IoStoreHash:%s Group NumShaders: %d Shader Index: %d Shader In-group Index: %" UINT64_FMT " Shader Hash: %s. %s"), GroupIndex, *LexToString(GroupHash), Entry.NumShaders, ShaderIndex, ShaderInGroupIndex, *LexToString(ShaderHash), *GetDecompressionFailureExtraMessage() )
```

<a id="sym-1521948"></a>

## ShaderCodeArchive::CompressShaderWithOodle

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 634 · function

```
bool ShaderCodeArchive::CompressShaderWithOodle(uint8 * OutCompressedShader,int64 & OutCompressedSize,const uint8 * InUncompressedShaderCode,int64 InUncompressedSize,FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleLevel)
```

AST · строки 634–648

```
636 Если (OutCompressedShader)
638   Записывает в OutCompressedSize значение FOodleDataCompression::Compress(OutCompressedShader, OutCompressedSize, InUncompressedShaderCode, InUncompressedSize, InOodleCompressor, InOodleLevel)
639   Вызывает check(OutCompressedSize != 0)
640   Возвращает OutCompressedSize != 0
642 Иначе
645   Записывает в OutCompressedSize значение FOodleDataCompression::CompressedBufferSizeNeeded(InUncompressedSize)
646   Возвращает false
```

<a id="sym-1521949"></a>

## FSerializedShaderArchive::DecompressShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 650 · function

```
void FSerializedShaderArchive::DecompressShader(int32 Index,const TArray<FSharedBuffer> & ShaderCode,TArray<uint8> & OutDecompressedShader) const
```

AST · строки 650–663

```
652 Объявляет — const FShaderCodeEntry& Entry = ShaderEntries[Index];
653 Если (!Entry.IsCompressed())
655   Вызывает OutDecompressedShader.SetNum(Entry.Size, EAllowShrinking::No)
656   Вызывает FMemory::Memcpy(OutDecompressedShader.GetData(), ShaderCode[Index].GetData(), Entry.Size)
658 Иначе
660   Вызывает OutDecompressedShader.SetNum(0, EAllowShrinking::No)
661   Операция — (void)FSerializedShaderArchive::DecompressShaderEntryAndAppend(Entry, static_cast<const uint8*>(ShaderCode[Index].GetData()), OutDecompressedShader)
```

<a id="sym-1521950"></a>

## FSerializedShaderArchive::DecompressShaderEntryAndAppend

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 665 · function

```
void FSerializedShaderArchive::DecompressShaderEntryAndAppend(const FShaderCodeEntry & InEntry,const uint8 * InCompressedShaderCode,TArray<uint8> & OutDecompressedShader)
```

AST · строки 665–677

```
667 Объявляет — const int32 StartOffset = OutDecompressedShader.Num();
668 Вызывает OutDecompressedShader.SetNum(StartOffset + InEntry.GetUncompressedSize(), EAllowShrinking::No)
669 Если (!InEntry.IsCompressed())
671   Вызывает FMemory::Memcpy(OutDecompressedShader.GetData() + StartOffset, InCompressedShaderCode, InEntry.GetUncompressedSize())
673 Иначе
675   Вызывает ShaderCodeArchive::DecompressShaderWithOodle(OutDecompressedShader.GetData() + StartOffset, InEntry.GetUncompressedSize(), InCompressedShaderCode, InEntry.Size)
```

<a id="sym-1521951"></a>

## FSerializedShaderArchive::SortByHashes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 681 · function

```
void FSerializedShaderArchive::SortByHashes(TArray<FSharedBuffer> & InOutShaderCodeForShaderIndex)
```

AST · строки 681–804

```
683 Объявляет — const uint32 NumShaders = ShaderEntries.Num();
684 Объявляет — const uint32 NumShaderMaps = ShaderMapEntries.Num();
685 Вызывает check(ShaderHashes.Num() == NumShaders)
686 Вызывает check(ShaderTypes.Num() == NumShaders)
687 Вызывает check(InOutShaderCodeForShaderIndex.Num() == NumShaders)
688 Вызывает check(ShaderMapHashes.Num() == NumShaderMaps)
691 Объявляет — TArray<uint32> ShaderSortOrder;
692 Вызывает ShaderSortOrder.SetNum(NumShaders)
693 Цикл — for (uint32 Index = 0; Index < NumShaders; ++Index)
695   Записывает в ShaderSortOrder[Index] значение Index
697 Вызывает Algo::Sort(ShaderSortOrder, [this](uint32 AIndex, uint32 BIndex) { return ShaderHashes[AIndex] < ShaderHashes[BIndex]; })
701 Объявляет — TMap<uint32, uint32> ShaderIndexRemap;
702 Вызывает ShaderIndexRemap.Reserve(NumShaders)
703 Цикл — for (uint32 NewIndex = 0; NewIndex < NumShaders; ++NewIndex)
705   Вызывает ShaderIndexRemap.Add(ShaderSortOrder[NewIndex], NewIndex)
709 Перебор — for (uint32& ShaderIndex : ShaderIndices)
711   Записывает в ShaderIndex значение ShaderIndexRemap.FindChecked(ShaderIndex)
715 Объявляет — TArrayType<FShaderCodeEntry> NewShaderEntries;
716 Объявляет — TArrayType<FShaderHash> NewShaderHashes;
717 Объявляет — TArray<FShaderTypeHashes> NewShaderTypes;
718 Объявляет — TArrayType<FSharedBuffer> NewShaderCodeForShaderIndex;
719 Вызывает NewShaderEntries.SetNum(NumShaders)
720 Вызывает NewShaderHashes.SetNum(NumShaders)
721 Вызывает NewShaderTypes.SetNum(NumShaders)
722 Вызывает NewShaderCodeForShaderIndex.SetNum(NumShaders)
723 Цикл — for (uint32 NewIndex = 0; NewIndex < NumShaders; ++NewIndex)
725   Объявляет — const uint32 OldIndex = ShaderSortOrder[NewIndex];
726   Записывает в NewShaderEntries[NewIndex] значение MoveTemp(ShaderEntries[OldIndex])
727   Записывает в NewShaderHashes[NewIndex] значение MoveTemp(ShaderHashes[OldIndex])
728   Записывает в NewShaderTypes[NewIndex] значение MoveTemp(ShaderTypes[OldIndex])
729   Записывает в NewShaderCodeForShaderIndex[NewIndex] значение MoveTemp(InOutShaderCodeForShaderIndex[OldIndex])
731 Записывает в ShaderHashes значение MoveTemp(NewShaderHashes)
732 Записывает в ShaderEntries значение MoveTemp(NewShaderEntries)
733 Записывает в ShaderTypes значение MoveTemp(NewShaderTypes)
734 Записывает в InOutShaderCodeForShaderIndex значение MoveTemp(NewShaderCodeForShaderIndex)
737 Вызывает ShaderHashTable.Clear()
738 Цикл — for (uint32 NewIndex = 0; NewIndex < NumShaders; ++NewIndex)
740   Объявляет — const uint32 Key = GetTypeHash(ShaderHashes[NewIndex]);
741   Вызывает ShaderHashTable.Add(Key, NewIndex)
747 Объявляет — TArrayView<uint32> ShaderIndicesView = TArrayView<uint32>(ShaderIndices);
748 Перебор — for (FShaderMapEntry& Entry : ShaderMapEntries)
750   Если (Entry.NumShaders > 0)
752     Объявляет — TArrayView<uint32> Indices = ShaderIndicesView.Mid(Entry.ShaderIndicesOffset, Entry.NumShaders);
753     Вызывает Algo::Sort(Indices)
759 Объявляет — TArray<uint32> ShaderMapSortOrder;
760 Вызывает ShaderMapSortOrder.SetNum(NumShaderMaps)
761 Цикл — for (uint32 Index = 0; Index < NumShaderMaps; ++Index)
763   Записывает в ShaderMapSortOrder[Index] значение Index
765 Вызывает Algo::Sort(ShaderMapSortOrder, [this](uint32 AIndex, uint32 BIndex) { return ShaderMapHashes[AIndex] < ShaderMapHashes[BIndex]; })
771 Объявляет — TArrayType<FShaderMapEntry> NewShaderMapEntries;
772 Объявляет — TArrayType<FShaderHash> NewShaderMapHashes;
773 Объявляет — TArrayType<uint32> NewShaderIndices;
774 Вызывает NewShaderMapEntries.SetNum(NumShaderMaps)
775 Вызывает NewShaderMapHashes.SetNum(NumShaderMaps)
776 Вызывает NewShaderIndices.Reserve(ShaderIndices.Num())
777 Цикл — for (uint32 NewIndex = 0; NewIndex < NumShaderMaps; ++NewIndex)
779   Объявляет — const uint32 OldIndex = ShaderMapSortOrder[NewIndex];
780   Объявляет — FShaderMapEntry& Entry = NewShaderMapEntries[NewIndex];
781   Записывает в Entry значение MoveTemp(ShaderMapEntries[OldIndex])
782   Записывает в NewShaderMapHashes[NewIndex] значение MoveTemp(ShaderMapHashes[OldIndex])
784   Если (Entry.NumShaders > 0)
786     Объявляет — uint32 OldShaderIndicesOffset = Entry.ShaderIndicesOffset;
787     Объявляет — uint32 NewShaderIndicesOffset = NewShaderIndices.Num();
788     Объявляет — TArrayView<uint32> Indices = ShaderIndicesView.Mid(OldShaderIndicesOffset, Entry.NumShaders);
789     Вызывает NewShaderIndices.Append(Indices)
790     Записывает в Entry.ShaderIndicesOffset значение NewShaderIndicesOffset
793 Записывает в ShaderMapEntries значение MoveTemp(NewShaderMapEntries)
794 Записывает в ShaderMapHashes значение MoveTemp(NewShaderMapHashes)
795 Записывает в ShaderIndices значение MoveTemp(NewShaderIndices)
798 Вызывает ShaderMapHashTable.Clear()
799 Цикл — for (uint32 NewIndex = 0; NewIndex < NumShaderMaps; ++NewIndex)
801   Объявляет — const uint32 Key = GetTypeHash(ShaderMapHashes[NewIndex]);
802   Вызывает ShaderMapHashTable.Add(Key, NewIndex)
```

<a id="sym-1521952"></a>

## FSerializedShaderArchive::SortByHashes::__anon49926b5a0302

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 698 · function

```
FSerializedShaderArchive::SortByHashes::__anon49926b5a0302(uint32 AIndex, uint32 BIndex)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [this]
699 Возвращает ShaderHashes[AIndex] < ShaderHashes[BIndex]
```

<a id="sym-1521953"></a>

## FSerializedShaderArchive::SortByHashes::__anon49926b5a0402

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 766 · function

```
FSerializedShaderArchive::SortByHashes::__anon49926b5a0402(uint32 AIndex, uint32 BIndex)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [this]
767 Возвращает ShaderMapHashes[AIndex] < ShaderMapHashes[BIndex]
```

<a id="sym-1521954"></a>

## FSerializedShaderArchive::Finalize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 807 · function

```
void FSerializedShaderArchive::Finalize()
```

AST · строки 807–857

```
811 Объявляет — uint64 Offset = 0u;
812 Перебор — for (FShaderCodeEntry& Entry : ShaderEntries)
814   Записывает в Entry.Offset значение Offset
815   Обновляет Offset операцией += с Entry.Size
819 Объявляет — constexpr int32 MaxByteGapAllowedInAPreload = 1024;
820 Вызывает PreloadEntries.Empty()
821 Перебор — for (FShaderMapEntry& ShaderMapEntry : ShaderMapEntries)
823   Вызывает check(ShaderMapEntry.NumShaders > 0u)
824   Объявляет — TArray<FFileCachePreloadEntry> SortedPreloadEntries;
825   Вызывает SortedPreloadEntries.Empty(ShaderMapEntry.NumShaders + 1)
826   Цикл — for (uint32 i = 0; i < ShaderMapEntry.NumShaders; ++i)
828     Объявляет — const int32 ShaderIndex = ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i];
829     Объявляет — const FShaderCodeEntry& ShaderEntry = ShaderEntries[ShaderIndex];
830     Вызывает SortedPreloadEntries.Add(FFileCachePreloadEntry(ShaderEntry.Offset, ShaderEntry.Size))
832   Вызывает SortedPreloadEntries.Sort([](const FFileCachePreloadEntry& Lhs, const FFileCachePreloadEntry& Rhs) { return Lhs.Offset < Rhs.Offset; })
833   Вызывает SortedPreloadEntries.Add(FFileCachePreloadEntry(INT64_MAX, 0))
835   Записывает в ShaderMapEntry.FirstPreloadIndex значение PreloadEntries.Num()
836   Объявляет — FFileCachePreloadEntry CurrentPreloadEntry = SortedPreloadEntries[0];
837   Цикл — for (uint32 PreloadIndex = 1; PreloadIndex <= ShaderMapEntry.NumShaders; ++PreloadIndex)
839     Объявляет — const FFileCachePreloadEntry& PreloadEntry = SortedPreloadEntries[PreloadIndex];
840     Объявляет — const int64 Gap = PreloadEntry.Offset - CurrentPreloadEntry.Offset - CurrentPreloadEntry.Size;
841     Вызывает checkf(Gap >= 0, TEXT("Overlapping preload entries, [%lld-%lld), [%lld-%lld)"), CurrentPreloadEntry.Offset, CurrentPreloadEntry.Offset + CurrentPreloadEntry.Size, PreloadEntry.Offset, PreloadEntry.Offset + PreloadEntry.Size)
843     Если (Gap > MaxByteGapAllowedInAPreload)
845       Операция — ++ShaderMapEntry.NumPreloadEntries
846       Вызывает PreloadEntries.Add(CurrentPreloadEntry)
847       Записывает в CurrentPreloadEntry значение PreloadEntry
849     Иначе
851       Записывает в CurrentPreloadEntry.Size значение PreloadEntry.Offset + PreloadEntry.Size - CurrentPreloadEntry.Offset
854   Вызывает check(ShaderMapEntry.NumPreloadEntries > 0u)
855   Вызывает check(CurrentPreloadEntry.Size == 0)
```

<a id="sym-1521955"></a>

## FSerializedShaderArchive::Finalize::__anon49926b5a0502

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 832 · function

```
FSerializedShaderArchive::Finalize::__anon49926b5a0502(const FFileCachePreloadEntry& Lhs, const FFileCachePreloadEntry& Rhs)
```

Лямбда AST · строки 832–832

```
832 Захват лямбды — []
832 Возвращает Lhs.Offset < Rhs.Offset
```

<a id="sym-1521956"></a>

## MakeDebugDirectoryTreeGuarded

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 860 · function

```
void MakeDebugDirectoryTreeGuarded(const TCHAR * InPath)
```

AST · строки 860–866

```
862 Если (!IFileManager::Get().MakeDirectory(InPath, true))
864   Вызывает UE_LOGF(LogShaderLibrary, Warning, "Failed to create directory tree for debug output: %ls", InPath)
```

<a id="sym-1521957"></a>

## FSerializedShaderArchive::MakeDebugDirectory

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 868 · function

```
FString FSerializedShaderArchive::MakeDebugDirectory(const FString LibraryName,const FName & FormatAndPlatformName,const TCHAR * BasePath)
```

AST · строки 868–878

```
870 Объявляет — using namespace UE::ShaderLibrary::Private;
871 Объявляет — FString DebugLibFolder = BasePath != nullptr ? BasePath : GetShaderDebugInfoPath();
872 Если (!LibraryName.IsEmpty() && FormatAndPlatformName != NAME_None)
874   Записывает в DebugLibFolder значение GetShaderDebugFolder(DebugLibFolder / FormatAndPlatformName.ToString(), LibraryName, FormatAndPlatformName)
876 Вызывает MakeDebugDirectoryTreeGuarded(*DebugLibFolder)
877 Возвращает DebugLibFolder
```

<a id="sym-1521958"></a>

## FSerializedShaderArchive::SerializeHeaderVersion

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 880 · function

```
bool FSerializedShaderArchive::SerializeHeaderVersion(FArchive & Ar)
```

AST · строки 880–886

```
882 Объявляет — using UE::ShaderLibrary::Private::GShaderCodeArchiveVersion;
883 Объявляет — uint32 Version = Ar.IsLoading() ? 0u : GShaderCodeArchiveVersion;
884 Операция — Ar << Version
885 Возвращает Version == GShaderCodeArchiveVersion
```

<a id="sym-1521959"></a>

## FSerializedShaderArchive::Serialize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 888 · function

```
void FSerializedShaderArchive::Serialize(FArchive & Ar)
```

AST · строки 888–952

```
890 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
891   Объявляет — auto SerializeMappedToArrayView = [](auto& ArrayView, FStaticMemoryReader& Ar) { using ArrayType = std::remove_cvref_t <decltype(ArrayView)>; typename ArrayType::SizeType SerializeNum; Ar << SerializeNum; uint64 ArrayBytes = SerializeNum * sizeof(typename ArrayType::ElementType); uint64 Offset = Ar.Tell(); ArrayView = TArrayView<typename ArrayType::ElementType >((typename ArrayType::ElementType*)(Ar.GetData() + Offset), SerializeNum); Ar.Seek(Offset + ArrayBytes); };
905   Объявляет — FStaticMemoryReader& MemReaderAr = static_cast<FStaticMemoryReader&>(Ar);
906   Если (Ar.GetArchiveName() != TEXT("FStaticMemoryReader"))
908     Вызывает UE_LOGF(LogShaderLibrary, Fatal, "mmapped shader archive must be serialized via FStaticMemoryReader")
910   Иначе
912     Вызывает SerializeMappedToArrayView(ShaderMapHashes, MemReaderAr)
913     Вызывает SerializeMappedToArrayView(ShaderHashes, MemReaderAr)
914     Вызывает SerializeMappedToArrayView(ShaderMapEntries, MemReaderAr)
915     Вызывает SerializeMappedToArrayView(ShaderEntries, MemReaderAr)
916     Вызывает SerializeMappedToArrayView(PreloadEntries, MemReaderAr)
917     Вызывает SerializeMappedToArrayView(ShaderIndices, MemReaderAr)
919   Ветка препроцессора — #else
920     Операция — Ar << ShaderMapHashes
921     Операция — Ar << ShaderHashes
922     Операция — Ar << ShaderMapEntries
923     Операция — Ar << ShaderEntries
924     Операция — Ar << PreloadEntries
925     Операция — Ar << ShaderIndices
928 Вызывает check(ShaderHashes.Num() == ShaderEntries.Num())
929 Вызывает check(ShaderMapHashes.Num() == ShaderMapEntries.Num())
931 Если (Ar.IsLoading())
934   Объявляет — const uint32 HashSize = FMath::Min<uint32>(0x10000, 1u << FMath::CeilLogTwo(ShaderMapHashes.Num()));
935   Вызывает ShaderMapHashTable.Clear(HashSize, ShaderMapHashes.Num())
936   Цикл — for (int32 Index = 0; Index < ShaderMapHashes.Num(); ++Index)
938     Объявляет — const uint32 Key = GetTypeHash(ShaderMapHashes[Index]);
939     Вызывает ShaderMapHashTable.Add(Key, Index)
943   Объявляет — const uint32 HashSize = FMath::Min<uint32>(0x10000, 1u << FMath::CeilLogTwo(ShaderHashes.Num()));
944   Вызывает ShaderHashTable.Clear(HashSize, ShaderHashes.Num())
945   Цикл — for (int32 Index = 0; Index < ShaderHashes.Num(); ++Index)
947     Объявляет — const uint32 Key = GetTypeHash(ShaderHashes[Index]);
948     Вызывает ShaderHashTable.Add(Key, Index)
```

<a id="sym-1521960"></a>

## FSerializedShaderArchive::Serialize::__anon49926b5a0602

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 892 · function

```
FSerializedShaderArchive::Serialize::__anon49926b5a0602(auto& ArrayView, FStaticMemoryReader& Ar)
```

Лямбда AST · строки 892–903

```
891 Захват лямбды — []
893 Операция — using ArrayType = std::remove_cvref_t <decltype(ArrayView)>;
894 Объявляет — typename ArrayType::SizeType SerializeNum;
896 Операция — Ar << SerializeNum
898 Объявляет — uint64 ArrayBytes = SerializeNum * sizeof(typename ArrayType::ElementType);
899 Объявляет — uint64 Offset = Ar.Tell();
901 Записывает в ArrayView значение TArrayView<typename ArrayType::ElementType >((typename ArrayType::ElementType*)(Ar.GetData() + Offset), SerializeNum)
902 Вызывает Ar.Seek(Offset + ArrayBytes)
```

<a id="sym-1521961"></a>

## FSerializedShaderArchive::SaveAssetInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 955 · function

```
void FSerializedShaderArchive::SaveAssetInfo(FArchive & Ar)
```

AST · строки 955–999

```
957 Если (Ar.IsSaving())
959   Объявляет — FString JsonTcharText;
961   Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonTcharText);
962   Вызывает Writer->WriteObjectStart()
964   Вызывает Writer->WriteValue(TEXT("AssetInfoVersion"), static_cast<int32>(EAssetInfoVersion::CurrentVersion))
966   Объявляет — TArray<const TPair<FShaderHash, FShaderMapAssetPaths>*> SortedData;
967   Вызывает ShaderMapAssetAssociations.SortForSaving()
968   Вызывает SortedData.Reserve(ShaderMapAssetAssociations.ViewShaderMaps().Num())
969   Перебор — for (const TPair<FShaderHash, FShaderMapAssetPaths>& Pair : ShaderMapAssetAssociations.ViewShaderMaps())
971     Вызывает SortedData.Add(&Pair)
974   Вызывает Writer->WriteArrayStart(TEXT("ShaderCodeToAssets"))
975   Перебор — for (const TPair<FShaderHash, FShaderMapAssetPaths>* Pair : SortedData)
977     Вызывает Writer->WriteObjectStart()
978     Объявляет — const FShaderHash& Hash = Pair->Key;
979     Вызывает Writer->WriteValue(TEXT("ShaderMapHash"), Hash.ToString())
980     Объявляет — const FShaderMapAssetPaths& Assets = Pair->Value;
982     Вызывает Writer->WriteArrayStart(TEXT("Assets"))
983     Цикл — for (FShaderMapAssetPaths::TConstIterator AssetIter(Assets); AssetIter; ++AssetIter)
985       Вызывает Writer->WriteValue((*AssetIter).ToString())
987     Вызывает Writer->WriteArrayEnd()
988     Вызывает Writer->WriteObjectEnd()
990   Вызывает Writer->WriteArrayEnd()
992   Вызывает Writer->WriteObjectEnd()
993   Вызывает Writer->Close()
996   Объявляет — FTCHARToUTF8 JsonUtf8(*JsonTcharText);
997   Вызывает Ar.Serialize(const_cast<void *>(reinterpret_cast<const void*>(JsonUtf8.Get())), JsonUtf8.Length() * sizeof(UTF8CHAR))
```

<a id="sym-1521962"></a>

## FSerializedShaderArchive::LoadAssetInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1001 · function

```
bool FSerializedShaderArchive::LoadAssetInfo(const FString & Filename,ECookShaderLibrarySource CookSource)
```

AST · строки 1001–1005

```
1003 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*Filename));
1004 Возвращает LoadAssetInfo(Reader.Get(), CookSource)
```

<a id="sym-1521963"></a>

## FSerializedShaderArchive::LoadAssetInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1007 · function

```
bool FSerializedShaderArchive::LoadAssetInfo(FArchive * Ar,ECookShaderLibrarySource CookSource)
```

AST · строки 1007–1099

```
1009 Если (!Ar)
1011   Возвращает false
1014 Объявляет — FString JsonText;
1015 Вызывает FFileHelper::LoadFileToString(JsonText, *Ar)
1017 Объявляет — TSharedPtr<FJsonObject> JsonObject;
1018 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonText);
1021 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
1023   Возвращает false
1026 Объявляет — TSharedPtr<FJsonValue> AssetInfoVersion = JsonObject->Values.FindRef(TEXT("AssetInfoVersion"));
1027 Если (!AssetInfoVersion.IsValid())
1029   Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: missing AssetInfoVersion (damaged file?)", *Ar->GetArchiveName())
1031   Возвращает false
1034 Объявляет — const EAssetInfoVersion FileVersion = static_cast<EAssetInfoVersion>(static_cast<int64>(AssetInfoVersion->AsNumber()));
1035 Если (FileVersion != EAssetInfoVersion::CurrentVersion)
1037   Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: expected version %d, got unsupported version %d.", *Ar->GetArchiveName(), static_cast<int32>(EAssetInfoVersion::CurrentVersion), static_cast<int32>(FileVersion))
1039   Возвращает false
1042 Объявляет — TSharedPtr<FJsonValue> AssetInfoArrayValue = JsonObject->Values.FindRef(TEXT("ShaderCodeToAssets"));
1043 Если (!AssetInfoArrayValue.IsValid())
1045   Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: missing ShaderCodeToAssets array (damaged file?)", *Ar->GetArchiveName())
1047   Возвращает false
1050 Объявляет — TArray<TSharedPtr<FJsonValue>> AssetInfoArray = AssetInfoArrayValue->AsArray();
1051 Вызывает UE_LOGF(LogShaderLibrary, Display, "Reading asset info file %ls: found %d existing mappings", *Ar->GetArchiveName(), AssetInfoArray.Num())
1054 Цикл — for (int32 IdxPair = 0, NumPairs = AssetInfoArray.Num(); IdxPair < NumPairs; ++IdxPair)
1056   Объявляет — TSharedPtr<FJsonObject> Pair = AssetInfoArray[IdxPair]->AsObject();
1057   Если (UNLIKELY(!Pair.IsValid()))
1059     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: ShaderCodeToAssets array contains unreadable mapping #%d (damaged file?)", *Ar->GetArchiveName(), IdxPair )
1063     Возвращает false
1066   Объявляет — TSharedPtr<FJsonValue> ShaderMapHashJson = Pair->Values.FindRef(TEXT("ShaderMapHash"));
1067   Если (UNLIKELY(!ShaderMapHashJson.IsValid()))
1069     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: ShaderCodeToAssets array contains unreadable ShaderMapHash for mapping %d (damaged file?)", *Ar->GetArchiveName(), IdxPair )
1073     Возвращает false
1076   Объявляет — FShaderHash ShaderMapHash;
1077   Вызывает ShaderMapHash.FromString(ShaderMapHashJson->AsString())
1079   Объявляет — TSharedPtr<FJsonValue> AssetPathsArrayValue = Pair->Values.FindRef(TEXT("Assets"));
1080   Если (UNLIKELY(!AssetPathsArrayValue.IsValid()))
1082     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Rejecting asset info file %ls: ShaderCodeToAssets array contains unreadable Assets array for mapping %d (damaged file?)", *Ar->GetArchiveName(), IdxPair )
1086     Возвращает false
1089   Объявляет — TArray<TSharedPtr<FJsonValue>> AssetPathsArray = AssetPathsArrayValue->AsArray();
1090   Перебор — for (TSharedPtr<FJsonValue>& AssetPath : AssetPathsArray)
1092     Объявляет — FShaderMapAssetAssociations::FAssociatedAssetData& AssetData = ShaderMapAssetAssociations.FindOrAddAsset(FName(*AssetPath->AsString()), ShaderMapHash);
1094     Вызывает AssetData.MergeSource(CookSource)
1098 Возвращает true
```

<a id="sym-1521964"></a>

## FSerializedShaderArchive::CreateAsChunkFrom

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1101 · function

```
void FSerializedShaderArchive::CreateAsChunkFrom(const FSerializedShaderArchive & Parent,const TSet<FName> & PackagesInChunk,TArray<int32> & OutShaderCodeEntriesNeeded)
```

AST · строки 1101–1108

```
1103 Вызывает CreateFromFilteredAssets(Parent, OutShaderCodeEntriesNeeded, [&PackagesInChunk](FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) { return PackagesInChunk.Contains(AssetName); })
```

<a id="sym-1521965"></a>

## FSerializedShaderArchive::CreateAsChunkFrom::__anon49926b5a0702

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1105 · function

```
FSerializedShaderArchive::CreateAsChunkFrom::__anon49926b5a0702(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 1105–1107

```
1104 Захват лямбды — [&PackagesInChunk]
1106 Возвращает PackagesInChunk.Contains(AssetName)
```

<a id="sym-1521966"></a>

## FSerializedShaderArchive::CreateFromFilteredAssets

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1110 · function

```
void FSerializedShaderArchive::CreateFromFilteredAssets(const FSerializedShaderArchive & Parent,TArray<int32> & OutShaderCodeEntriesNeeded,FShaderMapAssetAssociations::FAssetFilterFunctionRef ShouldKeepAsset,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap)
```

AST · строки 1110–1194

```
1115 Вызывает checkf(ShaderMapHashes.Num() == 0 && ShaderHashes.Num() == 0 && ShaderMapEntries.Num() == 0 && ShaderEntries.Num() == 0 && PreloadEntries.Num() == 0 && ShaderIndices.Num() == 0, TEXT("Expecting a new, uninitialized FSerializedShaderArchive instance for CreateFromFilteredAssets."))
1119 Цикл — for (int32 IdxSM = 0, NumSMs = Parent.ShaderMapHashes.Num(); IdxSM < NumSMs; ++IdxSM)
1121   Объявляет — const FShaderHash& ShaderMapHash = Parent.ShaderMapHashes[IdxSM];
1122   Объявляет — const FShaderMapAssetPaths* Assets = Parent.ShaderMapAssetAssociations.FindShaderMap(ShaderMapHash);
1123   Объявляет — bool bIncludeSM = false;
1124   Если (UNLIKELY(Assets == nullptr))
1126     Если (UE::ShaderLibrary::Private::bIncrementalCookPruningEnabled)
1132       Записывает в bIncludeSM значение false
1134     Иначе
1138       Вызывает UE_LOGF(LogShaderLibrary, Warning, "Shadermap %ls is not associated with any asset. Including it in CreateFromFilteredAssets", *ShaderMapHash.ToString())
1139       Записывает в bIncludeSM значение true
1142   Иначе
1142     Если (!ShouldExcludeShaderMap || !ShouldExcludeShaderMap(ShaderMapHash))
1145       Перебор — for (const FName& AssetName : *Assets)
1147         Объявляет — const FShaderMapAssetAssociations::FAssociatedAssetData* AssetData = Parent.ShaderMapAssetAssociations.FindAsset(AssetName);
1148         Вызывает check(AssetData)
1149         Если (ShouldKeepAsset(AssetName, *AssetData))
1151           Записывает в bIncludeSM значение true
1152           Выходит из ближайшего цикла или switch — break;
1157   Если (bIncludeSM)
1160     Объявляет — int32 ShaderMapIndex = INDEX_NONE;
1161     Если (FindOrAddShaderMapEditor(ShaderMapHash, ShaderMapIndex, Assets, ECookShaderLibrarySource::CurrentCook))
1164       Объявляет — int32 ParentShaderMapIndex = IdxSM;
1165       Объявляет — const FShaderMapEntry& ParentShaderMapDescriptor = Parent.ShaderMapEntries[ParentShaderMapIndex];
1167       Объявляет — const int32 NumShaders = ParentShaderMapDescriptor.NumShaders;
1169       Объявляет — FShaderMapEntry& ShaderMapDescriptor = ShaderMapEntries[ShaderMapIndex];
1170       Записывает в ShaderMapDescriptor.NumShaders значение NumShaders
1171       Записывает в ShaderMapDescriptor.ShaderIndicesOffset значение ShaderIndices.AddZeroed(NumShaders)
1174       Цикл — for (int32 ShaderIdx = 0; ShaderIdx < NumShaders; ++ShaderIdx)
1176         Объявляет — int32 ParentShaderIndex = Parent.ShaderIndices[ParentShaderMapDescriptor.ShaderIndicesOffset + ShaderIdx];
1178         Объявляет — int32 ShaderIndex = INDEX_NONE;
1179         Если (FindOrAddShader(Parent.ShaderHashes[ParentShaderIndex], ShaderIndex))
1182           Вызывает checkf(OutShaderCodeEntriesNeeded.Num() == ShaderIndex, TEXT("Mapping between the shader indices in a chunk and the whole archive is inconsistent"))
1183           Вызывает OutShaderCodeEntriesNeeded.Add(ParentShaderIndex)
1186           Записывает в ShaderEntries[ShaderIndex] значение Parent.ShaderEntries[ParentShaderIndex]
1187           Записывает в ShaderTypes[ShaderIndex] значение Parent.ShaderTypes[ParentShaderIndex]
1189         Записывает в ShaderIndices[ShaderMapDescriptor.ShaderIndicesOffset + ShaderIdx] значение ShaderIndex
```

<a id="sym-1521967"></a>

## FSerializedShaderArchive::CollectStatsAndDebugInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1196 · function

```
void FSerializedShaderArchive::CollectStatsAndDebugInfo(FDebugStats & OutDebugStats,FExtendedDebugStats * OutExtendedDebugStats)
```

AST · строки 1196–1319

```
1199 Вызывает FMemory::Memzero(OutDebugStats)
1200 Записывает в OutDebugStats.NumUniqueShaders значение ShaderHashes.Num()
1201 Записывает в OutDebugStats.NumShaderMaps значение ShaderMapHashes.Num()
1202 Объявляет — int32 TotalShaders = 0;
1203 Объявляет — int64 TotalShaderSize = 0;
1204 Объявляет — uint32 MinSMSizeInShaders = UINT_MAX;
1205 Объявляет — uint32 MaxSMSizeInShaders = 0;
1206 Перебор — for (const FShaderMapEntry& SMEntry : ShaderMapEntries)
1208   Записывает в MinSMSizeInShaders значение FMath::Min(MinSMSizeInShaders, SMEntry.NumShaders)
1209   Записывает в MaxSMSizeInShaders значение FMath::Max(MaxSMSizeInShaders, SMEntry.NumShaders)
1210   Обновляет TotalShaders операцией += с SMEntry.NumShaders
1212   Объявляет — const int32 ThisSMShaders = SMEntry.NumShaders;
1213   Цикл — for (int32 ShaderIdx = 0; ShaderIdx < ThisSMShaders; ++ShaderIdx)
1215     Обновляет TotalShaderSize операцией += с ShaderEntries[ShaderIndices[SMEntry.ShaderIndicesOffset + ShaderIdx]].Size
1218 Записывает в OutDebugStats.NumShaders значение TotalShaders
1219 Записывает в OutDebugStats.ShadersSize значение TotalShaderSize
1220 Записывает в OutDebugStats.NumAssets значение ShaderMapAssetAssociations.ViewAssets().Num()
1222 Объявляет — int64 ActuallySavedShaderSize = 0;
1223 Перебор — for (const FShaderCodeEntry& ShaderEntry : ShaderEntries)
1225   Обновляет ActuallySavedShaderSize операцией += с ShaderEntry.Size
1227 Записывает в OutDebugStats.ShadersUniqueSize значение ActuallySavedShaderSize
1230 Если (OutExtendedDebugStats)
1233   Вызывает DumpContentsInPlaintext(OutExtendedDebugStats->TextualRepresentation)
1235   Записывает в OutExtendedDebugStats->MinNumberOfShadersPerSM значение MinSMSizeInShaders
1236   Записывает в OutExtendedDebugStats->MaxNumberofShadersPerSM значение MaxSMSizeInShaders
1239   Объявляет — TArray<int32> ShadersInSM;
1242   Объявляет — TMap<int32, int32> ShaderToUsageMap;
1244   Перебор — for (const FShaderMapEntry& SMEntry : ShaderMapEntries)
1246     Объявляет — const int32 ThisSMShaders = SMEntry.NumShaders;
1247     Вызывает ShadersInSM.Add(ThisSMShaders)
1249     Цикл — for (int32 ShaderIdx = 0; ShaderIdx < ThisSMShaders; ++ShaderIdx)
1251       Объявляет — int ShaderIndex = ShaderIndices[SMEntry.ShaderIndicesOffset + ShaderIdx];
1252       Объявляет — int32& Usage = ShaderToUsageMap.FindOrAdd(ShaderIndex, 0);
1253       Операция — ++Usage
1257   Вызывает ShadersInSM.Sort()
1258   Записывает в OutExtendedDebugStats->MedianNumberOfShadersPerSM значение ShadersInSM.Num() ? ShadersInSM[ShadersInSM.Num() / 2] : 0
1260   Вызывает ShaderToUsageMap.ValueSort(TGreater<int32>())
1262   Перебор — for (const TTuple<int32, int32>& UsagePair : ShaderToUsageMap)
1264     Вызывает OutExtendedDebugStats->TopShaderUsages.Add(UsagePair.Value)
1265     Если (OutExtendedDebugStats->TopShaderUsages.Num() >= 10)
1267       Выходит из ближайшего цикла или switch — break;
1272   Вызывает FMemory::Memzero(OutExtendedDebugStats->NumShadersPerFrequency)
1273   Вызывает FMemory::Memzero(OutExtendedDebugStats->UncompressedSizePerFrequency)
1274   Вызывает FMemory::Memzero(OutExtendedDebugStats->CompressedSizePerFrequency)
1275   Перебор — for (const FShaderCodeEntry& ShaderEntry : ShaderEntries)
1277     Объявляет — EShaderFrequency Frequency = ShaderEntry.GetFrequency();
1278     Вызывает check(Frequency < UE_ARRAY_COUNT(OutExtendedDebugStats->NumShadersPerFrequency))
1279     Операция — ++OutExtendedDebugStats->NumShadersPerFrequency[Frequency]
1280     Вызывает check(Frequency < UE_ARRAY_COUNT(OutExtendedDebugStats->UncompressedSizePerFrequency))
1281     Обновляет OutExtendedDebugStats->UncompressedSizePerFrequency[Frequency] операцией += с ShaderEntry.GetUncompressedSize()
1282     Вызывает check(Frequency < UE_ARRAY_COUNT(OutExtendedDebugStats->UncompressedSizePerFrequency))
1283     Обновляет OutExtendedDebugStats->CompressedSizePerFrequency[Frequency] операцией += с ShaderEntry.Size
1287 Ветка препроцессора — #if 0 // graph visualization - maybe one day we'll return to this
1289   Объявляет — int32 IdxShaderNum = 0;
1290   Перебор — for (const FShaderHash& ShaderHash : ShaderHashes)
1292     Объявляет — FString Numeral = FString::Printf(TEXT("Shd_%d"), IdxShaderNum);
1293     Вызывает OutRelationshipGraph->Add(TTuple<FString, FString>(Numeral, FString("Hash_") + ShaderHash.ToString()))
1294     Операция — ++IdxShaderNum
1298   Цикл — for (TMap<FName, FShaderHash>::TConstIterator Iter(AssetToShaderCode); Iter; ++Iter)
1300     Объявляет — int32 SMIndex = FindShaderMap(Iter.Value());
1301     Вызывает OutRelationshipGraph->Add(TTuple<FString, FString>(Iter.Key().ToString(), FString::Printf(TEXT("SM_%d"), SMIndex)))
1305   Объявляет — int NumSMs = ShaderMapHashes.Num();
1306   Цикл — for (int32 IdxSM = 0; IdxSM < NumSMs; ++IdxSM)
1308     Объявляет — FString SMId = FString::Printf(TEXT("SM_%d"), IdxSM);
1309     Объявляет — const FShaderMapEntry& SMEntry = ShaderMapEntries[IdxSM];
1311     Объявляет — const int32 ThisSMShaders = SMEntry.NumShaders;
1312     Цикл — for (int32 ShaderIdx = 0; ShaderIdx < ThisSMShaders; ++ShaderIdx)
1314       Объявляет — FString ReferencedShader = FString::Printf(TEXT("Shd_%d"), ShaderIndices[SMEntry.ShaderIndicesOffset + ShaderIdx]);
1315       Вызывает OutRelationshipGraph->Add(TTuple<FString, FString>(SMId, ReferencedShader))
```

<a id="sym-1521968"></a>

## FSerializedShaderArchive::DumpContentsInPlaintext

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1321 · function

```
void FSerializedShaderArchive::DumpContentsInPlaintext(FString & OutText) const
```

AST · строки 1321–1461

```
1323 Объявляет — TStringBuilder<256> Out;
1324 Операция — Out << TEXT("FSerializedShaderArchive\n{\n")
1326 Операция — Out << TEXT("\tShaderMapHashes\n\t{\n")
1327 Цикл — for (int32 IdxMapHash = 0, NumMapHashes = ShaderMapHashes.Num(); IdxMapHash < NumMapHashes; ++IdxMapHash)
1329   Операция — Out << TEXT("\t\t")
1330   Операция — Out << ShaderMapHashes[IdxMapHash].ToString()
1331   Операция — Out << TEXT("\n")
1333 Операция — Out << TEXT("\t}\n")
1337 Операция — Out << TEXT("\tShaderHashes\n\t{\n")
1338 Цикл — for (int32 IdxHash = 0, NumHashes = ShaderHashes.Num(); IdxHash < NumHashes; ++IdxHash)
1340   Операция — Out << TEXT("\t\t")
1341   Операция — Out << ShaderHashes[IdxHash].ToString()
1342   Операция — Out << TEXT("\n")
1344 Операция — Out << TEXT("\t}\n")
1348 Операция — Out << TEXT("\tShaderMapEntries\n\t{\n")
1349 Цикл — for (int32 IdxEntry = 0, NumEntries = ShaderMapEntries.Num(); IdxEntry < NumEntries; ++IdxEntry)
1351   Операция — Out << TEXT("\t\tFShaderMapEntry\n\t\t{\n")
1353   Операция — Out << TEXT("\t\t\tShaderIndicesOffset : ")
1354   Операция — Out << ShaderMapEntries[IdxEntry].ShaderIndicesOffset
1355   Операция — Out << TEXT("\n")
1357   Операция — Out << TEXT("\t\t\tNumShaders : ")
1358   Операция — Out << ShaderMapEntries[IdxEntry].NumShaders
1359   Операция — Out << TEXT("\n")
1361   Операция — Out << TEXT("\t\t\tFirstPreloadIndex : ")
1362   Операция — Out << ShaderMapEntries[IdxEntry].FirstPreloadIndex
1363   Операция — Out << TEXT("\n")
1365   Операция — Out << TEXT("\t\t\tNumPreloadEntries : ")
1366   Операция — Out << ShaderMapEntries[IdxEntry].NumPreloadEntries
1367   Операция — Out << TEXT("\n")
1369   Операция — Out << TEXT("\t\t}\n")
1371 Операция — Out << TEXT("\t}\n")
1375 Операция — Out << TEXT("\tShaderEntries\n\t{\n")
1376 Цикл — for (int32 IdxEntry = 0, NumEntries = ShaderEntries.Num(); IdxEntry < NumEntries; ++IdxEntry)
1378   Операция — Out << TEXT("\t\tFShaderCodeEntry\n\t\t{\n")
1380   Операция — Out << TEXT("\t\t\tOffset : ")
1381   Операция — Out << ShaderEntries[IdxEntry].Offset
1382   Операция — Out << TEXT("\n")
1384   Операция — Out << TEXT("\t\t\tSize : ")
1385   Операция — Out << ShaderEntries[IdxEntry].Size
1386   Операция — Out << TEXT("\n")
1388   Операция — Out << TEXT("\t\t\tUncompressedSize : ")
1389   Операция — Out << ShaderEntries[IdxEntry].GetUncompressedSize()
1390   Операция — Out << TEXT("\n")
1392   Операция — Out << TEXT("\t\t\tFrequency : ")
1393   Операция — Out << (uint8)ShaderEntries[IdxEntry].GetFrequency()
1394   Операция — Out << TEXT("\n")
1396   Операция — Out << TEXT("\t\t}\n")
1398 Операция — Out << TEXT("\t}\n")
1402 Операция — Out << TEXT("\tPreloadEntries\n\t{\n")
1403 Цикл — for (int32 IdxEntry = 0, NumEntries = PreloadEntries.Num(); IdxEntry < NumEntries; ++IdxEntry)
1405   Операция — Out << TEXT("\t\tFFileCachePreloadEntry\n\t\t{\n")
1407   Операция — Out << TEXT("\t\t\tOffset : ")
1408   Операция — Out << PreloadEntries[IdxEntry].Offset
1409   Операция — Out << TEXT("\n")
1411   Операция — Out << TEXT("\t\t\tSize : ")
1412   Операция — Out << PreloadEntries[IdxEntry].Size
1413   Операция — Out << TEXT("\n")
1415   Операция — Out << TEXT("\t\t}\n")
1417 Операция — Out << TEXT("\t}\n")
1421 Операция — Out << TEXT("\tShaderIndices\n\t{\n")
1423 Объявляет — int32 IdxSMEntry = 0;
1424 Объявляет — int32 NumShadersLeftInSM = ShaderMapEntries.Num() ? ShaderMapEntries[0].NumShaders : 0;
1425 Объявляет — bool bNewSM = true;
1426 Цикл — for (int32 IdxEntry = 0, NumEntries = ShaderIndices.Num(); IdxEntry < NumEntries; ++IdxEntry)
1428   Если (UNLIKELY(bNewSM))
1430     Операция — Out << TEXT("\t\t")
1431     Записывает в bNewSM значение false
1433   Иначе
1435     Операция — Out << TEXT(", ")
1437   Операция — Out << ShaderIndices[IdxEntry]
1439   Операция — --NumShadersLeftInSM
1440   Цикл с условием — while (NumShadersLeftInSM == 0)
1442     Записывает в bNewSM значение true
1443     Операция — ++IdxSMEntry
1444     Если (IdxSMEntry >= ShaderMapEntries.Num())
1446       Выходит из ближайшего цикла или switch — break;
1448     Записывает в NumShadersLeftInSM значение ShaderMapEntries[IdxSMEntry].NumShaders
1451   Если (bNewSM)
1453     Операция — Out << TEXT("\n")
1456 Операция — Out << TEXT("\t}\n")
1459 Операция — Out << TEXT("}\n")
1460 Записывает в OutText значение FStringView(Out)
```

<a id="sym-1521969"></a>

## FShaderCodeArchive::Create

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1465 · function

```
FShaderCodeArchive * FShaderCodeArchive::Create(EShaderPlatform InPlatform,FArchive & Ar,const FString & InDestFilePath,const FString & InLibraryDir,const FString & InLibraryName)
```

AST · строки 1465–1482

```
1467 Объявляет — FShaderCodeArchive* Library = new FShaderCodeArchive(InPlatform, InLibraryDir, InLibraryName);
1468 Операция — Ar << Library->SerializedShaders
1469 Вызывает Library->ShaderPreloads.SetNum(Library->SerializedShaders.GetNumShaders())
1470 Записывает в Library->LibraryCodeOffset значение Ar.Tell()
1473 Записывает в Library->FileCacheHandle значение IFileCacheHandle::CreateFileCacheHandle(*InDestFilePath)
1475 Вызывает Library->DebugVisualizer.Initialize(Library->SerializedShaders.GetShaderEntries().Num())
1477 Вызывает UE_LOGF(LogShaderLibrary, Display, "Using %ls for material shader code. Total %d unique shaders.", *InDestFilePath, Library->SerializedShaders.GetShaderEntries().Num())
1479 Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Library->GetSizeBytes())
1481 Возвращает Library
```

<a id="sym-1521970"></a>

## FShaderCodeArchive::FShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1484 · function

```
FShaderCodeArchive::FShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryDir,const FString & InLibraryName)
```

AST · строки 1484–1490

```
1485 Инициализирует — : FRHIShaderLibrary(InPlatform, InLibraryName) , LibraryDir(InLibraryDir) , LibraryCodeOffset(0) , FileCacheHandle(nullptr)
1489 Пустое тело функции.
```

<a id="sym-1521971"></a>

## FShaderCodeArchive::~FShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1492 · function

```
FShaderCodeArchive::~FShaderCodeArchive()
```

AST · строки 1492–1496

```
1494 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, GetSizeBytes())
1495 Вызывает Teardown()
```

<a id="sym-1521972"></a>

## FShaderCodeArchive::Teardown

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1498 · function

```
void FShaderCodeArchive::Teardown()
```

AST · строки 1498–1523

```
1500 Если (FileCacheHandle)
1502   Операция — delete FileCacheHandle
1503   Записывает в FileCacheHandle значение nullptr
1506 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < SerializedShaders.GetNumShaders(); ++ShaderIndex)
1508   Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[ShaderIndex];
1509   Если (ShaderPreloadEntry.Code)
1511     Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[ShaderIndex];
1512     Вызывает FMemory::Free(ShaderPreloadEntry.Code)
1513     Записывает в ShaderPreloadEntry.Code значение nullptr
1514     Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderEntry.Size)
1515     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
1516       Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
1517       Вызывает CsvStatPreloadedShaderMB->Sub((float)ShaderEntry.Size / (1024.0f * 1024.0f))
1522 Вызывает DebugVisualizer.SaveShaderUsageBitmap(GetName(), GetPlatform())
```

<a id="sym-1521973"></a>

## FShaderCodeArchive::OnShaderPreloadFinished

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1525 · function

```
void FShaderCodeArchive::OnShaderPreloadFinished(int32 ShaderIndex,const IMemoryReadStreamRef & PreloadData)
```

AST · строки 1525–1535

```
1527 Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[ShaderIndex];
1528 Вызывает PreloadData->EnsureReadNonBlocking()
1530 Объявляет — FWriteScopeLock Lock(ShaderPreloadLock);
1531 Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[ShaderIndex];
1532 Вызывает PreloadData->CopyTo(ShaderPreloadEntry.Code, 0, ShaderEntry.Size)
1533 Вызывает ShaderPreloadEntry.PreloadEvent.SafeRelease()
```

<a id="sym-1521974"></a>

## FPreloadShaderTask::FPreloadShaderTask

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1539 · function

```
FPreloadShaderTask::FPreloadShaderTask(FShaderCodeArchive * InArchive,int32 InShaderIndex,const IMemoryReadStreamRef & InData)
```

AST · строки 1539–1541

```
1540 Инициализирует — : Archive(InArchive), Data(InData), ShaderIndex(InShaderIndex)
1541 Пустое тело функции.
```

<a id="sym-1521975"></a>

## FPreloadShaderTask::DoTask

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1547 · function

```
void FPreloadShaderTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1547–1551

```
1549 Вызывает Archive->OnShaderPreloadFinished(ShaderIndex, Data)
1550 Вызывает Data.SafeRelease()
```

<a id="sym-1521976"></a>

## FPreloadShaderTask::GetSubsequentsMode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1553 · function

```
ESubsequentsMode::Type FPreloadShaderTask::GetSubsequentsMode()
```

Границы Ctags · строки 1553–1553

```
1553 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1521977"></a>

## FPreloadShaderTask::GetDesiredThread

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1554 · function

```
ENamedThreads::Type FPreloadShaderTask::GetDesiredThread()
```

Границы Ctags · строки 1554–1554

```
1554 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1521978"></a>

## FPreloadShaderTask::GetStatId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1555 · function

```
TStatId FPreloadShaderTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1555

```
1555 Возвращает TStatId()
```

<a id="sym-1521979"></a>

## FShaderCodeArchive::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1558 · function

```
bool FShaderCodeArchive::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

AST · строки 1558–1599

```
1560 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1562 Объявляет — FWriteScopeLock Lock(ShaderPreloadLock);
1564 Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[ShaderIndex];
1565 Вызывает checkf(!ShaderPreloadEntry.bNeverToBePreloaded, TEXT("We are preloading a shader that shouldn't be preloaded in this run (e.g. raytracing shader on D3D11)."))
1566 Объявляет — const uint32 ShaderNumRefs = ShaderPreloadEntry.NumRefs++;
1567 Если (ShaderNumRefs == 0u)
1569   Вызывает check(!ShaderPreloadEntry.PreloadEvent)
1571   Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[ShaderIndex];
1572   Записывает в ShaderPreloadEntry.Code значение FMemory::Malloc(ShaderEntry.Size)
1573   Записывает в ShaderPreloadEntry.FramePreloadStarted значение GFrameNumber
1574   Вызывает DebugVisualizer.MarkExplicitlyPreloadedForVisualization(ShaderIndex)
1576   Объявляет — const EAsyncIOPriorityAndFlags IOPriority = (EAsyncIOPriorityAndFlags)GShaderCodeLibraryAsyncLoadingPriority;
1578   Объявляет — FGraphEventArray ReadCompletionEvents;
1580   Объявляет — EAsyncIOPriorityAndFlags DontCache = GShaderCodeLibraryAsyncLoadingAllowDontCache ? AIOP_FLAG_DONTCACHE : AIOP_MIN;
1581   Объявляет — IMemoryReadStreamRef PreloadData = FileCacheHandle->ReadData(ReadCompletionEvents, LibraryCodeOffset + ShaderEntry.Offset, ShaderEntry.Size, IOPriority | DontCache);
1582   Объявляет — auto Task = TGraphTask<FPreloadShaderTask>::CreateTask(&ReadCompletionEvents).ConstructAndHold(this, ShaderIndex, MoveTemp(PreloadData));
1583   Записывает в ShaderPreloadEntry.PreloadEvent значение Task->GetCompletionEvent()
1584   Вызывает Task->Unlock()
1586   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderEntry.Size)
1588   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
1589     Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
1590     Вызывает CsvStatPreloadedShaderMB->Add((float)ShaderEntry.Size / (1024.0f * 1024.0f))
1594 Если (ShaderPreloadEntry.PreloadEvent)
1596   Вызывает OutCompletionEvents.Add(ShaderPreloadEntry.PreloadEvent)
1598 Возвращает true
```

<a id="sym-1521980"></a>

## FShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1601 · function

```
bool FShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

AST · строки 1601–1657

```
1603 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1605 Объявляет — const FShaderMapEntry& ShaderMapEntry = SerializedShaders.GetShaderMapEntries()[ShaderMapIndex];
1606 Объявляет — const EAsyncIOPriorityAndFlags IOPriority = (EAsyncIOPriorityAndFlags)GShaderCodeLibraryAsyncLoadingPriority;
1607 Объявляет — const uint32 FrameNumber = GFrameNumber;
1608 Объявляет — uint32 PreloadMemory = 0u;
1610 Объявляет — FWriteScopeLock Lock(ShaderPreloadLock);
1612 Объявляет — TArrayView ShaderIndices = SerializedShaders.GetShaderIndices();
1613 Цикл — for (uint32 i = 0u; i < ShaderMapEntry.NumShaders; ++i)
1615   Объявляет — const int32 ShaderIndex = ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i];
1616   Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[ShaderIndex];
1617   Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[ShaderIndex];
1619   Ветка препроцессора — #if RHI_RAYTRACING
1620     Если (!IsRayTracingAllowed() && !IsCreateShadersOnLoadEnabled() && IsRayTracingShaderFrequency(static_cast<EShaderFrequency>(ShaderEntry.GetFrequency())))
1622       Записывает в ShaderPreloadEntry.bNeverToBePreloaded значение 1
1623       Переходит к следующей итерации — continue;
1627   Объявляет — const uint32 ShaderNumRefs = ShaderPreloadEntry.NumRefs++;
1628   Если (ShaderNumRefs == 0u)
1630     Вызывает check(!ShaderPreloadEntry.PreloadEvent)
1631     Записывает в ShaderPreloadEntry.Code значение FMemory::Malloc(ShaderEntry.Size)
1632     Записывает в ShaderPreloadEntry.FramePreloadStarted значение FrameNumber
1633     Вызывает DebugVisualizer.MarkExplicitlyPreloadedForVisualization(ShaderIndex)
1634     Обновляет PreloadMemory операцией += с ShaderEntry.Size
1636     Объявляет — FGraphEventArray ReadCompletionEvents;
1637     Объявляет — EAsyncIOPriorityAndFlags DontCache = GShaderCodeLibraryAsyncLoadingAllowDontCache ? AIOP_FLAG_DONTCACHE : AIOP_MIN;
1638     Объявляет — IMemoryReadStreamRef PreloadData = FileCacheHandle->ReadData(ReadCompletionEvents, LibraryCodeOffset + ShaderEntry.Offset, ShaderEntry.Size, IOPriority | DontCache);
1639     Объявляет — auto Task = TGraphTask<FPreloadShaderTask>::CreateTask(&ReadCompletionEvents).ConstructAndHold(this, ShaderIndex, MoveTemp(PreloadData));
1640     Записывает в ShaderPreloadEntry.PreloadEvent значение Task->GetCompletionEvent()
1641     Вызывает Task->Unlock()
1642     Вызывает OutCompletionEvents.Add(ShaderPreloadEntry.PreloadEvent)
1644   Иначе
1644     Если (ShaderPreloadEntry.PreloadEvent)
1646       Вызывает OutCompletionEvents.Add(ShaderPreloadEntry.PreloadEvent)
1650 Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, PreloadMemory)
1652 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
1653   Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
1654   Вызывает CsvStatPreloadedShaderMB->Add((float)PreloadMemory / (1024.0f * 1024.0f))
1656 Возвращает true
```

<a id="sym-1521981"></a>

## FShaderCodeArchive::WaitForPreload

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1659 · function

```
bool FShaderCodeArchive::WaitForPreload(FShaderPreloadEntry & ShaderPreloadEntry)
```

AST · строки 1659–1680

```
1661 Объявляет — FGraphEventRef Event;
1663 Объявляет — FReadScopeLock Lock(ShaderPreloadLock);
1664 Если (ShaderPreloadEntry.NumRefs > 0u)
1666   Записывает в Event значение ShaderPreloadEntry.PreloadEvent
1668 Иначе
1670   Вызывает check(!ShaderPreloadEntry.PreloadEvent)
1674 Объявляет — const bool bNeedToWait = Event && !Event->IsComplete();
1675 Если (bNeedToWait)
1677   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Event)
1679 Возвращает bNeedToWait
```

<a id="sym-1521982"></a>

## FShaderCodeArchive::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1682 · function

```
void FShaderCodeArchive::ReleasePreloadedShader(int32 ShaderIndex)
```

AST · строки 1682–1709

```
1684 Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[ShaderIndex];
1685 Если (!ShaderPreloadEntry.bNeverToBePreloaded)
1687   Вызывает WaitForPreload(ShaderPreloadEntry)
1689   Объявляет — FWriteScopeLock Lock(ShaderPreloadLock);
1691   Вызывает ShaderPreloadEntry.PreloadEvent.SafeRelease()
1693   Объявляет — const uint32 ShaderNumRefs = ShaderPreloadEntry.NumRefs--;
1694   Вызывает check(ShaderPreloadEntry.Code)
1695   Вызывает check(ShaderNumRefs > 0u)
1696   Если (ShaderNumRefs == 1u)
1698     Вызывает FMemory::Free(ShaderPreloadEntry.Code)
1699     Записывает в ShaderPreloadEntry.Code значение nullptr
1700     Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[ShaderIndex];
1701     Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderEntry.Size)
1703     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
1704       Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
1705       Вызывает CsvStatPreloadedShaderMB->Sub((float)ShaderEntry.Size / (1024.0f * 1024.0f))
```

<a id="sym-1521983"></a>

## FShaderCodeArchive::CreateShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1711 · function

```
TRefCountPtr<FRHIShader> FShaderCodeArchive::CreateShader(int32 Index,bool bRequired)
```

AST · строки 1711–1796

```
1713 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1715 Объявляет — TRefCountPtr<FRHIShader> Shader;
1717 Объявляет — FMemStackBase& MemStack = FMemStack::Get();
1718 Объявляет — FMemMark Mark(MemStack);
1720 Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[Index];
1721 Объявляет — FShaderPreloadEntry& ShaderPreloadEntry = ShaderPreloads[Index];
1722 Вызывает checkf(!ShaderPreloadEntry.bNeverToBePreloaded, TEXT("We are creating a shader that shouldn't be preloaded in this run (e.g. raytracing shader on D3D11)."))
1725 Объявляет — FGraphEventArray Dummy;
1726 Вызывает PreloadShader(Index, Dummy)
1730 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlockingShaderLoad)
1731 Объявляет — double TimeStarted = FPlatformTime::Seconds();
1732 Объявляет — const bool bNeededToWait = WaitForPreload(ShaderPreloadEntry);
1733 Если (bNeededToWait)
1735   Объявляет — const double WaitDuration = FPlatformTime::Seconds() - TimeStarted;
1737   Если (WaitDuration > GShaderCodeLibraryMaxShaderPreloadWaitTime)
1739     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Spent %.2f ms in a blocking wait for shader preload, NumRefs: %d, FramePreloadStarted: %d, CurrentFrame: %d", WaitDuration * 1000.0, ShaderPreloadEntry.NumRefs, ShaderPreloadEntry.FramePreloadStarted, GFrameNumber)
1744 Объявляет — const uint8* ShaderCode = (uint8*)ShaderPreloadEntry.Code;
1745 Если (ShaderEntry.IsCompressed())
1747   Объявляет — uint32 UncompressedSize = ShaderEntry.GetUncompressedSize();
1748   Объявляет — uint8* UncompressedCode = reinterpret_cast<uint8*>(MemStack.Alloc(UncompressedSize, 16));
1749   Вызывает ShaderCodeArchive::DecompressShaderWithOodle(UncompressedCode, UncompressedSize, ShaderCode, ShaderEntry.Size)
1750   Записывает в ShaderCode значение (uint8*)UncompressedCode
1754 Вызывает ensureAlwaysMsgf(IsInRenderingThread() || GRHISupportsMultithreadedShaderCreation, TEXT("More than one thread is creating shaders, but GRHISupportsMultithreadedShaderCreation is false."))
1756 Объявляет — FRHICreateShaderDesc CreateShaderDesc = FRHICreateShaderDesc(MakeArrayView(ShaderCode, ShaderEntry.GetUncompressedSize()), this);
1758 Выбор ветви — switch (ShaderEntry.GetFrequency())
1760   Ветка SF_Vertex
1760     Записывает в Shader значение RHICreateVertexShader(CreateShaderDesc)
1760     Вызывает CheckShaderCreation(Shader, Index)
1760     Выходит из ближайшего цикла или switch — break;
1761   Ветка SF_Mesh
1761     Записывает в Shader значение RHICreateMeshShader(CreateShaderDesc)
1761     Вызывает CheckShaderCreation(Shader, Index)
1761     Выходит из ближайшего цикла или switch — break;
1762   Ветка SF_Amplification
1762     Записывает в Shader значение RHICreateAmplificationShader(CreateShaderDesc)
1762     Вызывает CheckShaderCreation(Shader, Index)
1762     Выходит из ближайшего цикла или switch — break;
1763   Ветка SF_Pixel
1763     Записывает в Shader значение RHICreatePixelShader(CreateShaderDesc)
1763     Вызывает CheckShaderCreation(Shader, Index)
1763     Выходит из ближайшего цикла или switch — break;
1764   Ветка SF_Geometry
1764     Записывает в Shader значение RHICreateGeometryShader(CreateShaderDesc)
1764     Вызывает CheckShaderCreation(Shader, Index)
1764     Выходит из ближайшего цикла или switch — break;
1765   Ветка SF_Compute
1765     Записывает в Shader значение RHICreateComputeShader(CreateShaderDesc)
1765     Вызывает CheckShaderCreation(Shader, Index)
1765     Выходит из ближайшего цикла или switch — break;
1766   Ветка SF_WorkGraphRoot
1766     Записывает в Shader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphRoot)
1766     Вызывает CheckShaderCreation(Shader, Index)
1766     Выходит из ближайшего цикла или switch — break;
1767   Ветка SF_WorkGraphComputeNode
1767     Записывает в Shader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphComputeNode)
1767     Вызывает CheckShaderCreation(Shader, Index)
1767     Выходит из ближайшего цикла или switch — break;
1768   Ветка SF_RayGen
1768   Ветка SF_RayMiss
1768   Ветка SF_RayHitGroup
1768   Ветка SF_RayCallable
1769   Ветка препроцессора — #if RHI_RAYTRACING
1770     Если (GRHISupportsRayTracing && GRHISupportsRayTracingShaders)
1772       Записывает в Shader значение RHICreateRayTracingShader(CreateShaderDesc, ShaderEntry.GetFrequency())
1773       Вызывает CheckShaderCreation(Shader, Index)
1776   Выходит из ближайшего цикла или switch — break;
1777   Ветка default
1777     Вызывает checkNoEntry()
1777     Выходит из ближайшего цикла или switch — break;
1779 Вызывает DebugVisualizer.MarkCreatedForVisualization(Index)
1782 Вызывает ReleasePreloadedShader(Index)
1784 Если (Shader)
1786   Вызывает INC_DWORD_STAT(STAT_Shaders_NumShadersCreated)
1788   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
1789     Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShadersCreated = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersCreated"), CSV_CATEGORY_INDEX(Shaders));
1790     Вызывает CsvStatNumShadersCreated->Add(1)
1792   Вызывает Shader->SetHash(SerializedShaders.GetShaderHashes()[Index])
1795 Возвращает Shader
```

<a id="sym-1521984"></a>

## FShaderLibraryNameInfo::ParseFromFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1798 · function

```
bool FShaderLibraryNameInfo::ParseFromFilename(const TCHAR * Filename)
```

AST · строки 1798–1831

```
1805 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(Filename);
1807 Объявляет — const FStringView ShaderArchivePrefix = TEXTVIEW("ShaderArchive-");
1808 Если (!BaseFilename.StartsWith(ShaderArchivePrefix))
1810   Возвращает false
1813 Объявляет — const int32 LastDash = BaseFilename.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1814 Если (LastDash == INDEX_NONE)
1816   Возвращает false
1819 Объявляет — const int32 SecondLastDash = BaseFilename.Find(TEXT("-"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, LastDash);
1820 Если (SecondLastDash == INDEX_NONE)
1822   Возвращает false
1826 Записывает в ChunkName значение BaseFilename.Mid(ShaderArchivePrefix.Len(), SecondLastDash - ShaderArchivePrefix.Len())
1827 Записывает в ShaderFormatName значение FName(BaseFilename.Mid(SecondLastDash + 1, LastDash - SecondLastDash - 1))
1828 Записывает в ShaderPlatformName значение FName(BaseFilename.Mid(LastDash + 1))
1830 Возвращает true
```

<a id="sym-1521985"></a>

## FShaderLibraryNameInfo::GetAssetInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1833 · function

```
FString FShaderLibraryNameInfo::GetAssetInfoFilename() const
```

AST · строки 1833–1837

```
1836 Возвращает FString::Printf(TEXT("ShaderAssetInfo-%s-%s.assetinfo.json"), *ChunkName, *GetFormatAndPlatformName())
```

<a id="sym-1521986"></a>

## FShaderLibraryNameInfo::GetTypeInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1839 · function

```
FString FShaderLibraryNameInfo::GetTypeInfoFilename() const
```

AST · строки 1839–1843

```
1842 Возвращает FString::Printf(TEXT("ShaderTypeInfo-%s-%s.stinfo"), *ChunkName, *GetFormatAndPlatformName())
```

<a id="sym-1521987"></a>

## FShaderLibraryNameInfo::ParsePakChunkId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1846 · function

```
bool FShaderLibraryNameInfo::ParsePakChunkId(const FStringView & PakChunkName,int32 & OutChunkId,FString & OutChunkIdSuffix)
```

AST · строки 1846–1884

```
1848 Объявляет — const FStringView PakchunkPrefix = TEXTVIEW("pakchunk");
1849 Если (!PakChunkName.StartsWith(PakchunkPrefix))
1851   Возвращает false
1855 Объявляет — const int32 ChunkIdStart = PakchunkPrefix.Len();
1856 Объявляет — int32 ChunkIdEnd = ChunkIdStart;
1857 Цикл с условием — while (ChunkIdEnd < PakChunkName.Len() && FChar::IsDigit(PakChunkName[ChunkIdEnd]))
1859   Операция — ++ChunkIdEnd
1861 Если (ChunkIdEnd == ChunkIdStart)
1863   Возвращает false
1865 Записывает в OutChunkId значение FCString::Atoi(*FString(PakChunkName.Mid(ChunkIdStart, ChunkIdEnd - ChunkIdStart)))
1868 Объявляет — int32 ChunkIdSuffixEnd = ChunkIdEnd;
1869 Цикл с условием — while (ChunkIdSuffixEnd < PakChunkName.Len() && PakChunkName[ChunkIdSuffixEnd] != TEXT('-'))
1871   Операция — ++ChunkIdSuffixEnd
1874 Если (ChunkIdSuffixEnd == ChunkIdEnd)
1876   Вызывает OutChunkIdSuffix.Empty()
1878 Иначе
1880   Записывает в OutChunkIdSuffix значение PakChunkName.Mid(ChunkIdEnd, ChunkIdSuffixEnd - ChunkIdEnd)
1883 Возвращает true
```

<a id="sym-1521988"></a>

## FIoStoreShaderCodeArchive::GetShaderCodeArchiveChunkId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1887 · function

```
FIoChunkId FIoStoreShaderCodeArchive::GetShaderCodeArchiveChunkId(const FString & LibraryName,FName FormatName)
```

Возвращает результат ShaderCodeArchive::GetShaderCodeArchiveChunkId с аргументами LibraryName, FormatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1887–1890

```
1889 Возвращает ShaderCodeArchive::GetShaderCodeArchiveChunkId(LibraryName, FormatName)
```

<a id="sym-1521989"></a>

## FIoStoreShaderCodeArchive::GetShaderCodeChunkId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1893 · function

```
FIoChunkId FIoStoreShaderCodeArchive::GetShaderCodeChunkId(const FSHAHash & ShaderHash)
```

Возвращает результат ShaderCodeArchive::GetShaderCodeChunkId с аргументами ShaderHash.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1893–1896

```
1895 Возвращает ShaderCodeArchive::GetShaderCodeChunkId(ShaderHash.Hash)
```

<a id="sym-1521990"></a>

## FShaderIndexToShaderMapIndicesPair::Sort

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1903 · function

```
bool FShaderIndexToShaderMapIndicesPair::Sort(const FShaderIndexToShaderMapIndicesPair & EntryA,const FShaderIndexToShaderMapIndicesPair & EntryB)
```

AST · строки 1903–1922

```
1905 Объявляет — const TArray<int32>& A = EntryA.ShaderMapIndices;
1906 Объявляет — const TArray<int32>& B = EntryB.ShaderMapIndices;
1908 Если (A.Num() == B.Num())
1910   Цикл — for (int32 Idx = 0, Num = A.Num(); Idx < Num; ++Idx)
1912     Если (A[Idx] != B[Idx])
1914       Возвращает A[Idx] < B[Idx]
1918   Возвращает EntryA.ShaderIndex < EntryB.ShaderIndex
1921 Возвращает A.Num() < B.Num()
```

<a id="sym-1521991"></a>

## FShaderCodeArchiveProcessor::FShaderCodeArchiveProcessor

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1950 · prototype

```
FShaderCodeArchiveProcessor::FShaderCodeArchiveProcessor(const FName & Format,FIoStoreShaderCodeArchiveHeader & OutHeader)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521997)

<a id="sym-1521992"></a>

## FShaderCodeArchiveProcessor::ProcessSerializedShaders

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1952 · prototype

```
void FShaderCodeArchiveProcessor::ProcessSerializedShaders(const FSerializedShaderArchive & SerializedShaders)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521999)

<a id="sym-1521993"></a>

## FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1956 · prototype

```
void FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522001)

Комментарий исходника

```
Populates the ShaderToShadermapsArray member via information from the archive header.
```

<a id="sym-1521994"></a>

## FShaderCodeArchiveProcessor::SplitShaderGroupForRaytracing

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1960 · prototype

```
void FShaderCodeArchiveProcessor::SplitShaderGroupForRaytracing(TArray<uint32> & CurrentShaderGroup)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522004)

Комментарий исходника

```
First stage of processing a streak of shaders all referenced by the same set of shadermaps.
We begin with separating raytracing and non-raytracing shaders, so we can avoid preloading RTX in non-RT runs.
```

<a id="sym-1521995"></a>

## FShaderCodeArchiveProcessor::SplitShaderGroupBySize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1964 · prototype

```
void FShaderCodeArchiveProcessor::SplitShaderGroupBySize(TArray<uint32> & CurrentShaderGroup)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522005)

Комментарий исходника

```
Second stage of processing shader group. Here we potentially split the group into smaller ones (as equally as possible),
striving to meet limit imposed by r.ShaderCodeLibrary.MaxShaderGroupSize.
```

<a id="sym-1521996"></a>

## FShaderCodeArchiveProcessor::AddNewShaderGroup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1967 · prototype

```
void FShaderCodeArchiveProcessor::AddNewShaderGroup(TArray<uint32> & ShaderIndicesInGroup)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522007)

Комментарий исходника

```
Third and last stage of processing the shader group. We actually add it here, and do the book-keeping.
```

<a id="sym-1521997"></a>

## FShaderCodeArchiveProcessor::FShaderCodeArchiveProcessor

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1971 · function

```
FShaderCodeArchiveProcessor::FShaderCodeArchiveProcessor(const FName & Format,FIoStoreShaderCodeArchiveHeader & OutHeader)
```

AST · строки 1971–1978

```
1972 Инициализирует — : bSeparateRaytracingShaders(Format == FName("PCD3D_SM5")) // get the effective maximum uncompressed group size (cannot be lower than 1) , MaxUncompressedShaderGroupSize(FMath::Max(static_cast<uint32>(GShaderCodeLibraryMaxShaderGroupSize), 1U)) , Utf8FormatName(Format.ToString()) , OutHeader(OutHeader)
1977 Пустое тело функции.
```

<a id="sym-1521998"></a>

## FindStartOfSequenceInArray

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 1981 · function

```
int32 FindStartOfSequenceInArray(const TArrayView<const uint32> SuperSet,const TArrayView<const uint32> SequenceToFind)
```

AST · строки 1981–2013

```
1983 Вызывает check(SequenceToFind.Num() > 0)
1985 Объявляет — const uint32 FirstSequenceEntry = SequenceToFind[0];
1986 Объявляет — const int32 SequenceLength = SequenceToFind.Num();
1987 Цикл — for (int32 SuperSetIndex = 0, SuperSetLength = SuperSet.Num(); SuperSetIndex < SuperSetLength - SequenceLength + 1; ++SuperSetIndex)
1989   Если (LIKELY(SuperSet[SuperSetIndex] != FirstSequenceEntry))
1991     Переходит к следующей итерации — continue;
1995   Объявляет — bool bFoundSequence = true;
1996   Цикл — for (int32 SequenceIndex = 1; SequenceIndex < SequenceLength; ++SequenceIndex)
1998     Вызывает checkSlow(SuperSetIndex + SequenceIndex < SuperSetLength)
1999     Если (LIKELY(SuperSet[SuperSetIndex + SequenceIndex] != SequenceToFind[SequenceIndex]))
2001       Записывает в bFoundSequence значение false
2002       Выходит из ближайшего цикла или switch — break;
2006   Если (UNLIKELY(bFoundSequence))
2008     Возвращает SuperSetIndex
2012 Возвращает INDEX_NONE
```

<a id="sym-1521999"></a>

## FShaderCodeArchiveProcessor::ProcessSerializedShaders

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2015 · function

```
void FShaderCodeArchiveProcessor::ProcessSerializedShaders(const FSerializedShaderArchive & InSerializedShaders)
```

AST · строки 2015–2130

```
2018 Записывает в SerializedShaders значение &InSerializedShaders
2020 Записывает в OutHeader.ShaderMapHashes значение SerializedShaders->GetShaderMapHashes()
2021 Записывает в OutHeader.ShaderHashes значение SerializedShaders->GetShaderHashes()
2024 Вызывает OutHeader.ShaderMapEntries.Empty(SerializedShaders->GetShaderMapEntries().Num())
2025 Перебор — for (const FShaderMapEntry& ShaderMapEntry : SerializedShaders->GetShaderMapEntries())
2027   Объявляет — FIoStoreShaderMapEntry& IoStoreShaderMapEntry = OutHeader.ShaderMapEntries.AddDefaulted_GetRef();
2028   Записывает в IoStoreShaderMapEntry.ShaderIndicesOffset значение ShaderMapEntry.ShaderIndicesOffset
2029   Записывает в IoStoreShaderMapEntry.NumShaders значение ShaderMapEntry.NumShaders
2033 Записывает в OutHeader.ShaderIndices значение SerializedShaders->GetShaderIndices()
2036 Вызывает OutHeader.ShaderEntries.Empty(SerializedShaders->GetShaderEntries().Num())
2037 Перебор — for (const FShaderCodeEntry& ShaderEntry : SerializedShaders->GetShaderEntries())
2039   Объявляет — FIoStoreShaderCodeEntry& IoStoreShaderEntry = OutHeader.ShaderEntries.AddDefaulted_GetRef();
2040   Записывает в IoStoreShaderEntry.Frequency значение ShaderEntry.GetFrequency()
2043 Вызывает BuildShaderToShadermapsArray()
2046 Объявляет — TArray<uint32> CurrentShaderGroup;
2047 Объявляет — TArray<int32> LastShadermapSetSeen;
2048 Перебор — for (const FShaderIndexToShaderMapIndicesPair& ShaderIndexInfo : ShaderToShadermapsArray)
2051   Если (UNLIKELY(CurrentShaderGroup.IsEmpty()))
2053     Вызывает CurrentShaderGroup.Add(ShaderIndexInfo.ShaderIndex)
2054     Записывает в LastShadermapSetSeen значение ShaderIndexInfo.ShaderMapIndices
2056   Иначе
2056     Если (UNLIKELY(LastShadermapSetSeen != ShaderIndexInfo.ShaderMapIndices))
2058       Вызывает SplitShaderGroupForRaytracing(CurrentShaderGroup)
2061       Вызывает CurrentShaderGroup.SetNum(1)
2062       Записывает в CurrentShaderGroup[0] значение ShaderIndexInfo.ShaderIndex
2063       Записывает в LastShadermapSetSeen значение ShaderIndexInfo.ShaderMapIndices
2065     Иначе
2068       Вызывает CurrentShaderGroup.Add(ShaderIndexInfo.ShaderIndex)
2072 Если (!CurrentShaderGroup.IsEmpty())
2074   Вызывает SplitShaderGroupForRaytracing(CurrentShaderGroup)
2078 Вызывает checkf(StoredGroupShaderIndices.Num() == OutHeader.ShaderGroupEntries.Num(), TEXT("We should have stored shader indices for all groups."))
2079 Вызывает ParallelFor(StoredGroupShaderIndices.Num(), [this](int32 ShaderGroupIndex) { const TArray<uint32>& ShaderIndicesInGroup = StoredGroupShaderIndices[ShaderGroupIndex]; FIoStoreShaderGroupEntry& GroupEntry = OutHeader.ShaderGroupEntries[ShaderGroupIndex]; // See if we can find indices in that order somewhere in the ShaderIndices array already, to avoid adding new indices. // We are looking in the read-only original array, because there's no sense to look in OutHeader.ShaderIndices - groups don't overlap, // so we know that newly added (by some previous group) indices aren't useful for us. const int32 ExistingOffset = FindStartOfSequenceInArray(SerializedShaders->GetShaderIndices(), ShaderIndicesInGroup); if (ExistingOffset != INDEX_NONE) { GroupEntry.ShaderIndicesOffset = static_cast<uint32>(ExistingOffset); } else { GroupEntry.ShaderIndicesOffset = MAX_uint32; } } )
2100 Цикл — for (int32 ShaderGroupIndex = 0, NumGroups = OutHeader.ShaderGroupEntries.Num(); ShaderGroupIndex < NumGroups; ++ShaderGroupIndex)
2102   Объявляет — FIoStoreShaderGroupEntry& GroupEntry = OutHeader.ShaderGroupEntries[ShaderGroupIndex];
2104   Если (GroupEntry.ShaderIndicesOffset == MAX_uint32)
2106     Объявляет — const TArray<uint32>& ShaderIndicesInGroup = StoredGroupShaderIndices[ShaderGroupIndex];
2107     Записывает в GroupEntry.ShaderIndicesOffset значение OutHeader.ShaderIndices.Num()
2108     Вызывает OutHeader.ShaderIndices.Append(ShaderIndicesInGroup)
2109     Операция — Stats.GroupsThatAppendedToShaderIndices++
2114 Вызывает checkf(OutHeader.ShaderEntries.Num() == SerializedShaders->GetShaderEntries().Num(), TEXT("Error creating IoStoreShaderArchive header - shader entries differ (%d in IoStore, %d original). Bug in grouping logic?"), OutHeader.ShaderEntries.Num(), SerializedShaders->GetShaderEntries().Num())
2117 Вызывает checkf(OutHeader.ShaderGroupIoHashes.Num() == OutHeader.ShaderGroupEntries.Num(), TEXT("Error creating IoStoreShaderArchive header - mismatch between shader group hashes and descriptors (%d descriptors, %d hashes). Bug in grouping logic?"), OutHeader.ShaderGroupEntries.Num(), OutHeader.ShaderGroupIoHashes.Num())
2121 Объявляет — const int32 NumShaderGroupEntries = OutHeader.ShaderGroupEntries.Num();
2122 Вызывает UE_LOGF(LogShaderLibrary, Display, "Created IoStoreShaderArchive header: shaders grouped in %d groups (%d of them didn't need new indices), average uncompressed size %llu bytes, min %u bytes, max %u bytes (r.ShaderCodeLibrary.MaxShaderGroupSize=%u)", NumShaderGroupEntries, NumShaderGroupEntries - Stats.GroupsThatAppendedToShaderIndices, NumShaderGroupEntries > 0 ? Stats.TotalUncompressedMemory / static_cast<uint64>(NumShaderGroupEntries) : 0llu, Stats.MinGroupSize, Stats.MaxGroupSize, MaxUncompressedShaderGroupSize)
```

<a id="sym-1522000"></a>

## FShaderCodeArchiveProcessor::ProcessSerializedShaders::__anon49926b5a0802

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2081 · function

```
FShaderCodeArchiveProcessor::ProcessSerializedShaders::__anon49926b5a0802(int32 ShaderGroupIndex)
```

Лямбда AST · строки 2081–2096

```
2080 Захват лямбды — [this]
2082 Объявляет — const TArray<uint32>& ShaderIndicesInGroup = StoredGroupShaderIndices[ShaderGroupIndex];
2083 Объявляет — FIoStoreShaderGroupEntry& GroupEntry = OutHeader.ShaderGroupEntries[ShaderGroupIndex];
2087 Объявляет — const int32 ExistingOffset = FindStartOfSequenceInArray(SerializedShaders->GetShaderIndices(), ShaderIndicesInGroup);
2088 Если (ExistingOffset != INDEX_NONE)
2090   Записывает в GroupEntry.ShaderIndicesOffset значение static_cast<uint32>(ExistingOffset)
2092 Иначе
2094   Записывает в GroupEntry.ShaderIndicesOffset значение MAX_uint32
```

