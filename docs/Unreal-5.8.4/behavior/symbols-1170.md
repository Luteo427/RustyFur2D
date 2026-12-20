# Записи 1169001–1170000

[По модулям](README.md) · [Предыдущий том](symbols-1169.md) · [Следующий том](symbols-1171.md)

<a id="sym-1169001"></a>

## FMetalRayTracingScene::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 94 · function

```
const FRayTracingSceneInitializer & FMetalRayTracingScene::GetInitializer() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Initializer
```

<a id="sym-1169002"></a>

## FMetalRayTracingScene::GetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalRayTracing.h, строка 101 · function

```
FMetalAccelerationStructure * FMetalRayTracingScene::GetAccelerationStructure()
```

AST · строки 101–105

```
103 Вызывает check(AccelerationStructureBuffer && AccelerationStructureBuffer->AccelerationStructure)
104 Возвращает AccelerationStructureBuffer->AccelerationStructure
```

<a id="sym-1169003"></a>

## GetDefaultRect

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 19 · function

```
FResolveRect GetDefaultRect(const FResolveRect & Rect,uint32 DefaultWidth,uint32 DefaultHeight)
```

AST · строки 19–29

```
21 Если (Rect.X1 >= 0 && Rect.X2 >= 0 && Rect.Y1 >= 0 && Rect.Y2 >= 0)
23   Возвращает Rect
25 Иначе
27   Возвращает FResolveRect(0, 0, DefaultWidth, DefaultHeight)
```

<a id="sym-1169004"></a>

## ReadSurfaceDataInternal

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 67 · function

```
void ReadSurfaceDataInternal(FMetalDevice * Device,FRHITexture * TextureRHI,FIntRect Rect,TArray<ColorType> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 67–243

```
69 Операция — MTL_SCOPED_AUTORELEASE_POOL
72 Объявляет — const uint32 SizeX = Rect.Width();
73 Объявляет — const uint32 SizeY = Rect.Height();
74 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
76 Если (!ensure(TextureRHI))
78   Вызывает FMemory::Memzero(OutData.GetData(), sizeof(FColor) * OutData.Num())
79   Завершает вызов без значения
82 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
84 Объявляет — ColorType* OutDataPtr = OutData.GetData();
85 Объявляет — MTL::Region Region(Rect.Min.X, Rect.Min.Y, SizeX, SizeY);
87 Объявляет — MTLTexturePtr Texture = Surface->Texture;
88 Если (!Texture && EnumHasAnyFlags(Surface->GetDesc().Flags, TexCreate_Presentable))
90   Записывает в Texture значение Surface->GetCurrentTexture()
93 Если (!Texture)
95   Вызывает UE_LOGF(LogRHI, Error, "Trying to read from an uninitialised texture.")
96   Завершает вызов без значения
99 Если (GMetalUseTexGetBytes && Surface->GetDesc().Format != PF_DepthStencil && Surface->GetDesc().Format != PF_ShadowDepth)
101   Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime)
103   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
104   Объявляет — MTLTexturePtr TempTexture;
106   Вызывает RHICmdList.EnqueueLambda([Device, &Texture, &TempTexture, SizeX, SizeY, &Region, Surface, InFlags](FRHICommandListImmediate& RHICmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); if (Texture->storageMode() == MTL::StorageModePrivate) { #if PLATFORM_MAC MTL::StorageMode StorageMode = MTL::StorageModeManaged; #else #if WITH_IOS_SIMULATOR MTL::StorageMode StorageMode = MTL::StorageModePrivate; #else MTL::StorageMode StorageMode = MTL::StorageModeShared; #endif #endif MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[Surface->GetDesc().Format].PlatformFormat; MTL::TextureDescriptor* Desc = MTL::TextureDescriptor::alloc()->init(); check(Desc); Desc->setTextureType(Texture->textureType()); Desc->setPixelFormat(Texture->pixelFormat()); Desc->setWidth(SizeX); Desc->setHeight(SizeY); Desc->setDepth(1); Desc->setMipmapLevelCount(1); // Only consider a single subresource and not the whole texture (like in the other RHIs) Desc->setSampleCount(Texture->sampleCount()); Desc->setArrayLength(Texture->arrayLength()); MTL::ResourceOptions GeneralResourceOption = (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(MTL::ResourceOptions(((NS::UInteger)Texture->cpuCacheMode() << MTL::ResourceCpuCacheModeShift) | ((NS::UInteger)StorageMode << MTL::ResourceStorageModeShift) | MTL::ResourceHazardTrackingModeUntracked)); Desc->setResourceOptions(GeneralResourceOption); Desc->setCpuCacheMode(Texture->cpuCacheMode()); Desc->setStorageMode(StorageMode); Desc->setUsage(Texture->usage()); TempTexture = NS::TransferPtr(Device->GetDevice()->newTexture(Desc)); Desc->release(); Context.CopyFromTextureToTexture(Texture.get(), 0, InFlags.GetMip(), MTL::Origin(Region.origin), MTL::Size(Region.size), TempTexture.get(), 0, 0, MTL::Origin(0, 0, 0)); Texture = TempTexture; Region = MTL::Region(0, 0, SizeX, SizeY); } #if PLATFORM_MAC if(Texture->storageMode() == MTL::StorageModeManaged) { // Synchronise the texture with the CPU Context.SynchronizeTexture(Texture.get(), 0, InFlags.GetMip()); } #endif })
159   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
161   Объявляет — const uint32 Stride = GPixelFormats[Surface->GetDesc().Format].BlockBytes * SizeX;
162   Объявляет — const uint32 BytesPerImage = Stride * SizeY;
164   Объявляет — TArray<uint8> Data;
165   Вызывает Data.AddUninitialized(BytesPerImage)
167   Вызывает Texture->getBytes(Data.GetData(), Stride, BytesPerImage, Region, 0, 0)
169   Если (std::is_same_v<ColorType, FColor>)
171     Вызывает ConvertRAWSurfaceDataToFColor(TextureRHI->GetFormat(), SizeX, SizeY, (uint8*)Data.GetData(), Stride, OutDataPtr, InFlags)
173   Иначе
173     Если (std::is_same_v<ColorType, FLinearColor>)
175       Вызывает ConvertRAWSurfaceDataToFLinearColor(TextureRHI->GetFormat(), SizeX, SizeY, (uint8*)Data.GetData(), Stride, OutDataPtr, InFlags)
177     Иначе
180       Операция — static_assert(AlwaysFalse<ColorType>);
183   Если (TempTexture)
185     Вызывает FMetalDynamicRHI::Get().DeferredDelete(TempTexture)
188 Иначе
190   Объявляет — uint32 BytesPerPixel = (Surface->GetDesc().Format != PF_DepthStencil || !InFlags.GetOutputStencil()) ? GPixelFormats[Surface->GetDesc().Format].BlockBytes : 1;
191   Объявляет — const uint32 Stride = BytesPerPixel * SizeX;
192   Объявляет — const uint32 Alignment = PLATFORM_MAC ? 1u : 64u;
193   Объявляет — const uint32 AlignedStride = ((Stride - 1) & ~(Alignment - 1)) + Alignment;
194   Объявляет — const uint32 BytesPerImage = AlignedStride * SizeY;
196   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
198   Объявляет — FMetalBufferPtr Buffer = Device->CreatePooledBuffer(FMetalPooledBufferArgs(Device, BytesPerImage, BUF_Dynamic, MTL::StorageModeShared));
200   Вызывает RHICmdList.EnqueueLambda([Device, &Buffer, &Texture, &Region, Surface, AlignedStride, BytesPerImage, InFlags](FRHICommandListImmediate& RHICmdList) { // Synchronise the texture with the CPU SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime); FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); if (Surface->GetDesc().Format != PF_DepthStencil) { Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone); } else { if (!InFlags.GetOutputStencil()) { Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionDepthFromDepthStencil); } else { Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionStencilFromDepthStencil); } } })
225   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
227   Если (std::is_same_v<ColorType, FColor>)
229     Вызывает ConvertRAWSurfaceDataToFColor(TextureRHI->GetFormat(), SizeX, SizeY, (uint8*)Buffer->Contents(), AlignedStride, OutDataPtr, InFlags)
231   Иначе
231     Если (std::is_same_v<ColorType, FLinearColor>)
233       Вызывает ConvertRAWSurfaceDataToFLinearColor(TextureRHI->GetFormat(), SizeX, SizeY, (uint8*)Buffer->Contents(), AlignedStride, OutDataPtr, InFlags)
235     Иначе
238       Операция — static_assert(AlwaysFalse<ColorType>);
241   Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1169005"></a>

## ReadSurfaceDataInternal::__anon363288530102

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 107 · function

```
ReadSurfaceDataInternal::__anon363288530102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 107–156

```
106 Захват лямбды — [Device, &Texture, &TempTexture, SizeX, SizeY, &Region, Surface, InFlags]
108 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
110 Если (Texture->storageMode() == MTL::StorageModePrivate)
112   Ветка препроцессора — #if PLATFORM_MAC
113     Объявляет — MTL::StorageMode StorageMode = MTL::StorageModeManaged;
114     Ветка препроцессора — #else
115       Ветка препроцессора — #if WITH_IOS_SIMULATOR
116         Объявляет — MTL::StorageMode StorageMode = MTL::StorageModePrivate;
117         Ветка препроцессора — #else
118           Объявляет — MTL::StorageMode StorageMode = MTL::StorageModeShared;
121   Объявляет — MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[Surface->GetDesc().Format].PlatformFormat;
122   Объявляет — MTL::TextureDescriptor* Desc = MTL::TextureDescriptor::alloc()->init();
123   Вызывает check(Desc)
125   Вызывает Desc->setTextureType(Texture->textureType())
126   Вызывает Desc->setPixelFormat(Texture->pixelFormat())
127   Вызывает Desc->setWidth(SizeX)
128   Вызывает Desc->setHeight(SizeY)
129   Вызывает Desc->setDepth(1)
130   Вызывает Desc->setMipmapLevelCount(1)
131   Вызывает Desc->setSampleCount(Texture->sampleCount())
132   Вызывает Desc->setArrayLength(Texture->arrayLength())
134   Объявляет — MTL::ResourceOptions GeneralResourceOption = (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(MTL::ResourceOptions(((NS::UInteger)Texture->cpuCacheMode() << MTL::ResourceCpuCacheModeShift) | ((NS::UInteger)StorageMode << MTL::ResourceStorageModeShift) | MTL::ResourceHazardTrackingModeUntracked));
135   Вызывает Desc->setResourceOptions(GeneralResourceOption)
137   Вызывает Desc->setCpuCacheMode(Texture->cpuCacheMode())
138   Вызывает Desc->setStorageMode(StorageMode)
139   Вызывает Desc->setUsage(Texture->usage())
141   Записывает в TempTexture значение NS::TransferPtr(Device->GetDevice()->newTexture(Desc))
142   Вызывает Desc->release()
144   Вызывает Context.CopyFromTextureToTexture(Texture.get(), 0, InFlags.GetMip(), MTL::Origin(Region.origin), MTL::Size(Region.size), TempTexture.get(), 0, 0, MTL::Origin(0, 0, 0))
146   Записывает в Texture значение TempTexture
147   Записывает в Region значение MTL::Region(0, 0, SizeX, SizeY)
149 Ветка препроцессора — #if PLATFORM_MAC
150   Если (Texture->storageMode() == MTL::StorageModeManaged)
153     Вызывает Context.SynchronizeTexture(Texture.get(), 0, InFlags.GetMip())
```

<a id="sym-1169006"></a>

## ReadSurfaceDataInternal::__anon363288530202

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 201 · function

```
ReadSurfaceDataInternal::__anon363288530202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 201–222

```
200 Захват лямбды — [Device, &Buffer, &Texture, &Region, Surface, AlignedStride, BytesPerImage, InFlags]
203 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime)
205 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
207 Если (Surface->GetDesc().Format != PF_DepthStencil)
209   Вызывает Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone)
211 Иначе
213   Если (!InFlags.GetOutputStencil())
215     Вызывает Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionDepthFromDepthStencil)
217   Иначе
219     Вызывает Context.CopyFromTextureToBuffer(Texture.get(), 0, InFlags.GetMip(), Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionStencilFromDepthStencil)
```

<a id="sym-1169007"></a>

## FMetalDynamicRHI::RHIReadSurfaceData

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 245 · function

```
void FMetalDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление ReadSurfaceDataInternal с аргументами Device, TextureRHI, InRect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает ReadSurfaceDataInternal(Device, TextureRHI, InRect, OutData, InFlags)
```

<a id="sym-1169008"></a>

## FMetalDynamicRHI::RHIReadSurfaceData

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 250 · function

```
void FMetalDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление ReadSurfaceDataInternal с аргументами Device, TextureRHI, Rect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает ReadSurfaceDataInternal(Device, TextureRHI, Rect, OutData, InFlags)
```

<a id="sym-1169009"></a>

## FMetalDynamicRHI::RHIReadViewportDataDirect

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 256 · function

```
bool FMetalDynamicRHI::RHIReadViewportDataDirect(uint32 & OutWidth,uint32 & OutHeight,TArray<FColor> & OutData)
```

AST · строки 256–312

```
258 Вызывает check(IsInGameThread())
260 Объявляет — FMetalViewport* Viewport = nullptr;
262 Объявляет — FScopeLock Lock(&FMetalViewport::ViewportsMutex);
263 Перебор — for (FMetalViewport* ViewportPtr : FMetalViewport::Viewports)
265   Если (ViewportPtr)
267     Записывает в Viewport значение ViewportPtr
268     Выходит из ближайшего цикла или switch — break;
273 Если (!Viewport)
276   Возвращает false
279 Объявляет — FMetalSurface* BackBuffer = Viewport->GetBackBuffer(EMetalViewportAccessGame, {});
280 Если (!BackBuffer)
283   Возвращает false
287 Записывает в OutWidth значение BackBuffer->GetDesc().Extent.X
288 Записывает в OutHeight значение BackBuffer->GetDesc().Extent.Y
289 Вызывает OutData.SetNumUninitialized(OutWidth * OutHeight)
291 Объявляет — MTLTexturePtr Texture = BackBuffer->Texture;
292 Если (!Texture && EnumHasAnyFlags(BackBuffer->GetDesc().Flags, TexCreate_Presentable))
294   Записывает в Texture значение BackBuffer->GetCurrentTexture()
297 Если (!Texture)
299   Вызывает OutData.Empty()
301   Вызывает UE_LOGF(LogRHI, Error, "Trying to read from an uninitialised texture.")
302   Возвращает false
305 Объявляет — const uint32 Stride = GPixelFormats[BackBuffer->GetDesc().Format].BlockBytes * OutWidth;
306 Объявляет — const uint32 BytesPerImage = Stride * OutHeight;
308 Объявляет — MTL::Region Region(0, 0, OutWidth, OutHeight);
309 Вызывает Texture->getBytes(OutData.GetData(), Stride, BytesPerImage, Region, 0, 0)
311 Возвращает true
```

<a id="sym-1169010"></a>

## FMetalDynamicRHI::RHIMapStagingSurface

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 315 · function

```
void FMetalDynamicRHI::RHIMapStagingSurface(FRHITexture * TextureRHI,FRHIGPUFence * FenceRHI,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

AST · строки 315–334

```
317 Операция — MTL_SCOPED_AUTORELEASE_POOL
319 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
320 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
322 Если (FenceRHI && !FenceRHI->Poll())
324   Вызывает ResourceCast(FenceRHI)->Wait(RHICmdList, FRHIGPUMask::FromIndex(GPUIndex))
327 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
329 Объявляет — FRHILockTextureResult Result = Surface->Lock(FRHILockTextureArgs::Lock2D(Surface, 0, RLM_ReadOnly, false), false);
331 Записывает в OutWidth значение Surface->GetSizeX()
332 Записывает в OutHeight значение Surface->GetSizeY()
333 Записывает в OutData значение Result.Data
```

<a id="sym-1169011"></a>

## FMetalDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 336 · function

```
void FMetalDynamicRHI::RHIUnmapStagingSurface(FRHITexture * TextureRHI,uint32 GPUIndex)
```

AST · строки 336–342

```
338 Операция — MTL_SCOPED_AUTORELEASE_POOL
340 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
341 Вызывает Surface->Unlock(FRHILockTextureArgs::Lock2D(Surface, 0, RLM_ReadOnly, false))
```

<a id="sym-1169012"></a>

## FMetalDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 344 · function

```
void FMetalDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 344–426

```
346 Операция — MTL_SCOPED_AUTORELEASE_POOL
348 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
350 Объявляет — MTLTexturePtr Texture = Surface->Texture;
351 Если (!Texture && EnumHasAnyFlags(Surface->GetDesc().Flags, TexCreate_Presentable))
353   Записывает в Texture значение Surface->GetCurrentTexture()
355 Если (!Texture)
357   Вызывает UE_LOGF(LogRHI, Error, "Trying to read from an uninitialised texture.")
358   Завершает вызов без значения
362 Если (Surface->GetDesc().Format != PF_FloatRGBA)
364   Вызывает UE_LOGF(LogRHI, Log, "Trying to read non-FloatRGBA surface.")
367 Если (TextureRHI->GetTextureCube())
370   Обновляет ArrayIndex операцией *= с CubeFace_MAX
371   Обновляет ArrayIndex операцией += с GetMetalCubeFace(CubeFace)
375 Объявляет — const uint32 SizeX = Rect.Width();
376 Объявляет — const uint32 SizeY = Rect.Height();
377 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
379 Объявляет — MTL::Region Region = MTL::Region(Rect.Min.X, Rect.Min.Y, SizeX, SizeY);
382 Объявляет — const uint32 Stride = GPixelFormats[Surface->GetDesc().Format].BlockBytes * SizeX;
383 Объявляет — const uint32 Alignment = PLATFORM_MAC ? 1u : 64u;
384 Объявляет — const uint32 AlignedStride = ((Stride - 1) & ~(Alignment - 1)) + Alignment;
385 Объявляет — const uint32 BytesPerImage = AlignedStride * SizeY;
386 Объявляет — int32 FloatBGRADataSize = BytesPerImage;
387 Объявляет — FMetalBufferPtr Buffer = Device->CreatePooledBuffer(FMetalPooledBufferArgs(Device, FloatBGRADataSize, BUF_Dynamic, MTL::StorageModeShared));
390 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime)
393 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
396 Вызывает RHICmdList.EnqueueLambda([&Texture, ArrayIndex, MipIndex, Region, &Buffer, AlignedStride, BytesPerImage](FRHICommandListImmediate& RHICmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.CopyFromTextureToBuffer(Texture.get(), ArrayIndex, MipIndex, Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone); })
403 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
407 Объявляет — uint8* DataPtr = (uint8*)Buffer->Contents();
408 Объявляет — FFloat16Color* OutDataPtr = OutData.GetData();
409 Если (Alignment > 1u)
411   Цикл — for (uint32 Row = 0; Row < SizeY; Row++)
413     Объявляет — FFloat16Color* FloatBGRAData = (FFloat16Color*)DataPtr;
414     Вызывает FMemory::Memcpy(OutDataPtr, FloatBGRAData, Stride)
415     Обновляет DataPtr операцией += с AlignedStride
416     Обновляет OutDataPtr операцией += с SizeX
419 Иначе
421   Объявляет — FFloat16Color* FloatBGRAData = (FFloat16Color*)DataPtr;
422   Вызывает FMemory::Memcpy(OutDataPtr, FloatBGRAData, FloatBGRADataSize)
425 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1169013"></a>

## FMetalDynamicRHI::RHIReadSurfaceFloatData::__anon363288530302

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 397 · function

```
FMetalDynamicRHI::RHIReadSurfaceFloatData::__anon363288530302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 397–401

```
396 Захват лямбды — [&Texture, ArrayIndex, MipIndex, Region, &Buffer, AlignedStride, BytesPerImage]
398 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
400 Вызывает Context.CopyFromTextureToBuffer(Texture.get(), ArrayIndex, MipIndex, Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone)
```

<a id="sym-1169014"></a>

## FMetalDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 428 · function

```
void FMetalDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 428–501

```
430 Операция — MTL_SCOPED_AUTORELEASE_POOL
432 Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
434 Объявляет — MTL::Texture* Texture = Surface->Texture.get();
435 Если (!Texture)
437   Вызывает UE_LOGF(LogRHI, Error, "Trying to read from an uninitialised texture.")
438   Завершает вызов без значения
442 Если (Surface->GetDesc().Format != PF_FloatRGBA)
444   Вызывает UE_LOGF(LogRHI, Log, "Trying to read non-FloatRGBA surface.")
448 Объявляет — const uint32 SizeX = InRect.Width();
449 Объявляет — const uint32 SizeY = InRect.Height();
450 Объявляет — const uint32 SizeZ = ZMinMax.Y - ZMinMax.X;
451 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * SizeZ)
453 Объявляет — MTL::Region Region = MTL::Region(InRect.Min.X, InRect.Min.Y, ZMinMax.X, SizeX, SizeY, SizeZ);
456 Объявляет — const uint32 Stride = GPixelFormats[Surface->GetDesc().Format].BlockBytes * SizeX;
457 Объявляет — const uint32 Alignment = PLATFORM_MAC ? 1u : 64u;
458 Объявляет — const uint32 AlignedStride = ((Stride - 1) & ~(Alignment - 1)) + Alignment;
459 Объявляет — const uint32 BytesPerImage = AlignedStride * SizeY;
460 Объявляет — int32 FloatBGRADataSize = BytesPerImage * SizeZ;
461 Объявляет — FMetalBufferPtr Buffer = Device->CreatePooledBuffer(FMetalPooledBufferArgs(Device, FloatBGRADataSize, BUF_Dynamic, MTL::StorageModeShared));
465 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime)
467 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
469 Вызывает RHICmdList.EnqueueLambda([this, &Buffer, &Texture, &Region, Surface, AlignedStride, BytesPerImage](FRHICommandListImmediate& RHICmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.CopyFromTextureToBuffer(Texture, 0, 0, Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone); })
476 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
479 Объявляет — uint8* DataPtr = (uint8*)Buffer->Contents();
480 Объявляет — FFloat16Color* OutDataPtr = OutData.GetData();
481 Если (Alignment > 1u)
483   Цикл — for (uint32 Image = 0; Image < SizeZ; Image++)
485     Цикл — for (uint32 Row = 0; Row < SizeY; Row++)
487       Объявляет — FFloat16Color* FloatBGRAData = (FFloat16Color*)DataPtr;
488       Вызывает FMemory::Memcpy(OutDataPtr, FloatBGRAData, Stride)
489       Обновляет DataPtr операцией += с AlignedStride
490       Обновляет OutDataPtr операцией += с SizeX
494 Иначе
496   Объявляет — FFloat16Color* FloatBGRAData = (FFloat16Color*)DataPtr;
497   Вызывает FMemory::Memcpy(OutDataPtr, FloatBGRAData, FloatBGRADataSize)
500 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1169015"></a>

## FMetalDynamicRHI::RHIRead3DSurfaceFloatData::__anon363288530402

Source/Runtime/Apple/MetalRHI/Private/MetalRenderTarget.cpp, строка 470 · function

```
FMetalDynamicRHI::RHIRead3DSurfaceFloatData::__anon363288530402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 470–473

```
469 Захват лямбды — [this, &Buffer, &Texture, &Region, Surface, AlignedStride, BytesPerImage]
471 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
472 Вызывает Context.CopyFromTextureToBuffer(Texture, 0, 0, Region.origin, Region.size, Buffer, 0, AlignedStride, BytesPerImage, MTL::BlitOptionNone)
```

<a id="sym-1169016"></a>

## ValidateVersion

Source/Runtime/Apple/MetalRHI/Private/MetalShaders.cpp, строка 31 · function

```
MTL::LanguageVersion ValidateVersion(uint32 Version)
```

AST · строки 31–86

```
33 Объявляет — MTL::LanguageVersion Result = MTL::LanguageVersion2_4;
34 Ветка препроцессора — #if PLATFORM_MAC
35   Записывает в Result значение MTL::LanguageVersion2_4
36   Выбор ветви — switch(Version)
38     Ветка 8
39       Записывает в Result значение MTL::LanguageVersion3_0
40       Выходит из ближайшего цикла или switch — break;
41     Ветка 7
42       Записывает в Result значение MTL::LanguageVersion2_4
43       Выходит из ближайшего цикла или switch — break;
44     Ветка 6
45       Записывает в Result значение MTL::LanguageVersion2_3
46       Выходит из ближайшего цикла или switch — break;
47     Ветка 5
49     Ветка 0
50       Записывает в Version значение 7
51       Записывает в Result значение MTL::LanguageVersion2_2
52       Выходит из ближайшего цикла или switch — break;
53     Ветка default
55       Вызывает UE_LOGF(LogTemp, Warning, "The Metal version currently set is not supported anymore. Set it in the Project Settings. Defaulting to the minimum version.")
56       Записывает в Version значение 5
57       Записывает в Result значение MTL::LanguageVersion2_2
58       Выходит из ближайшего цикла или switch — break;
60   Ветка препроцессора — #else
61     Записывает в Result значение MTL::LanguageVersion2_4
62     Выбор ветви — switch(Version)
64       Ветка 7
65         Записывает в Result значение MTL::LanguageVersion2_4
66         Выходит из ближайшего цикла или switch — break;
67       Ветка 8
68         Записывает в Result значение MTL::LanguageVersion3_0
69         Выходит из ближайшего цикла или switch — break;
70       Ветка 9
71         Записывает в Result значение MTL::LanguageVersion3_1
72         Выходит из ближайшего цикла или switch — break;
73       Ветка 0
74         Записывает в Version значение 8
75         Записывает в Result значение MTL::LanguageVersion2_4
76         Выходит из ближайшего цикла или switch — break;
77       Ветка default
79         Вызывает UE_LOGF(LogTemp, Warning, "The Metal version currently set is not supported anymore. Set it in the Project Settings. Defaulting to the minimum version.")
80         Записывает в Version значение 7
81         Записывает в Result значение MTL::LanguageVersion2_4
82         Выходит из ближайшего цикла или switch — break;
85 Возвращает Result
```

<a id="sym-1169017"></a>

## GetMetalMaxAnisotropy

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 16 · function

```
uint32 GetMetalMaxAnisotropy(ESamplerFilter Filter,uint32 MaxAniso)
```

AST · строки 16–24

```
18 Выбор ветви — switch (Filter)
20   Ветка SF_AnisotropicPoint
21   Ветка SF_AnisotropicLinear
21     Возвращает ComputeAnisotropyRT(MaxAniso)
22   Ветка default
22     Возвращает 1
```

<a id="sym-1169018"></a>

## TranslateZFilterMode

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 26 · function

```
MTL::SamplerMinMagFilter TranslateZFilterMode(ESamplerFilter Filter)
```

AST · строки 26–34

```
27 Выбор ветви — switch (Filter)
29   Ветка SF_Point
29     Возвращает MTL::SamplerMinMagFilterNearest
30   Ветка SF_AnisotropicPoint
30     Возвращает MTL::SamplerMinMagFilterNearest
31   Ветка SF_AnisotropicLinear
31     Возвращает MTL::SamplerMinMagFilterLinear
32   Ветка default
32     Возвращает MTL::SamplerMinMagFilterLinear
```

<a id="sym-1169019"></a>

## TranslateWrapMode

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 36 · function

```
MTL::SamplerAddressMode TranslateWrapMode(ESamplerAddressMode AddressMode)
```

AST · строки 36–49

```
38 Выбор ветви — switch (AddressMode)
40   Ветка AM_Clamp
40     Возвращает MTL::SamplerAddressModeClampToEdge
41   Ветка AM_Mirror
41     Возвращает MTL::SamplerAddressModeMirrorRepeat
42   Ветка препроцессора — #if PLATFORM_MAC
43     Ветка AM_Border
43       Возвращает MTL::SamplerAddressModeClampToBorderColor
44     Ветка препроцессора — #else
45       Ветка AM_Border
45         Возвращает MTL::SamplerAddressModeClampToEdge
47   Ветка default
47     Возвращает MTL::SamplerAddressModeRepeat
```

<a id="sym-1169020"></a>

## TranslateCompareFunction

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 51 · function

```
MTL::CompareFunction TranslateCompareFunction(ECompareFunction CompareFunction)
```

AST · строки 51–64

```
53 Выбор ветви — switch(CompareFunction)
55   Ветка CF_Less
55     Возвращает MTL::CompareFunctionLess
56   Ветка CF_LessEqual
56     Возвращает MTL::CompareFunctionLessEqual
57   Ветка CF_Greater
57     Возвращает MTL::CompareFunctionGreater
58   Ветка CF_GreaterEqual
58     Возвращает MTL::CompareFunctionGreaterEqual
59   Ветка CF_Equal
59     Возвращает MTL::CompareFunctionEqual
60   Ветка CF_NotEqual
60     Возвращает MTL::CompareFunctionNotEqual
61   Ветка CF_Never
61     Возвращает MTL::CompareFunctionNever
62   Ветка default
62     Возвращает MTL::CompareFunctionAlways
63 Операция — ;
```

<a id="sym-1169021"></a>

## TranslateSamplerCompareFunction

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 66 · function

```
MTL::CompareFunction TranslateSamplerCompareFunction(ESamplerCompareFunction SamplerComparisonFunction)
```

AST · строки 66–74

```
68 Выбор ветви — switch(SamplerComparisonFunction)
70   Ветка SCF_Less
70     Возвращает MTL::CompareFunctionLess
71   Ветка SCF_Never
71     Возвращает MTL::CompareFunctionNever
72   Ветка default
72     Возвращает MTL::CompareFunctionNever
73 Операция — ;
```

<a id="sym-1169022"></a>

## TranslateStencilOp

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 76 · function

```
MTL::StencilOperation TranslateStencilOp(EStencilOp StencilOp)
```

AST · строки 76–89

```
78 Выбор ветви — switch(StencilOp)
80   Ветка SO_Zero
80     Возвращает MTL::StencilOperationZero
81   Ветка SO_Replace
81     Возвращает MTL::StencilOperationReplace
82   Ветка SO_SaturatedIncrement
82     Возвращает MTL::StencilOperationIncrementClamp
83   Ветка SO_SaturatedDecrement
83     Возвращает MTL::StencilOperationDecrementClamp
84   Ветка SO_Invert
84     Возвращает MTL::StencilOperationInvert
85   Ветка SO_Increment
85     Возвращает MTL::StencilOperationIncrementWrap
86   Ветка SO_Decrement
86     Возвращает MTL::StencilOperationDecrementWrap
87   Ветка default
87     Возвращает MTL::StencilOperationKeep
88 Операция — ;
```

<a id="sym-1169023"></a>

## TranslateBlendOp

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 91 · function

```
MTL::BlendOperation TranslateBlendOp(EBlendOperation BlendOp)
```

AST · строки 91–101

```
93 Выбор ветви — switch(BlendOp)
95   Ветка BO_Subtract
95     Возвращает MTL::BlendOperationSubtract
96   Ветка BO_Min
96     Возвращает MTL::BlendOperationMin
97   Ветка BO_Max
97     Возвращает MTL::BlendOperationMax
98   Ветка BO_ReverseSubtract
98     Возвращает MTL::BlendOperationReverseSubtract
99   Ветка default
99     Возвращает MTL::BlendOperationAdd
100 Операция — ;
```

<a id="sym-1169024"></a>

## TranslateBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 104 · function

```
MTL::BlendFactor TranslateBlendFactor(EBlendFactor BlendFactor)
```

AST · строки 104–123

```
106 Выбор ветви — switch(BlendFactor)
108   Ветка BF_One
108     Возвращает MTL::BlendFactorOne
109   Ветка BF_SourceColor
109     Возвращает MTL::BlendFactorSourceColor
110   Ветка BF_InverseSourceColor
110     Возвращает MTL::BlendFactorOneMinusSourceColor
111   Ветка BF_SourceAlpha
111     Возвращает MTL::BlendFactorSourceAlpha
112   Ветка BF_InverseSourceAlpha
112     Возвращает MTL::BlendFactorOneMinusSourceAlpha
113   Ветка BF_DestAlpha
113     Возвращает MTL::BlendFactorDestinationAlpha
114   Ветка BF_InverseDestAlpha
114     Возвращает MTL::BlendFactorOneMinusDestinationAlpha
115   Ветка BF_DestColor
115     Возвращает MTL::BlendFactorDestinationColor
116   Ветка BF_InverseDestColor
116     Возвращает MTL::BlendFactorOneMinusDestinationColor
117   Ветка BF_Source1Color
117     Возвращает MTL::BlendFactorSource1Color
118   Ветка BF_InverseSource1Color
118     Возвращает MTL::BlendFactorOneMinusSource1Color
119   Ветка BF_Source1Alpha
119     Возвращает MTL::BlendFactorSource1Alpha
120   Ветка BF_InverseSource1Alpha
120     Возвращает MTL::BlendFactorOneMinusSource1Alpha
121   Ветка default
121     Возвращает MTL::BlendFactorZero
122 Операция — ;
```

<a id="sym-1169025"></a>

## TranslateWriteMask

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 125 · function

```
MTL::ColorWriteMask TranslateWriteMask(EColorWriteMask WriteMask)
```

AST · строки 125–134

```
127 Объявляет — uint32 Result = 0;
128 Обновляет Result операцией |= с (WriteMask & CW_RED) ? (MTL::ColorWriteMaskRed) : 0
129 Обновляет Result операцией |= с (WriteMask & CW_GREEN) ? (MTL::ColorWriteMaskGreen) : 0
130 Обновляет Result операцией |= с (WriteMask & CW_BLUE) ? (MTL::ColorWriteMaskBlue) : 0
131 Обновляет Result операцией |= с (WriteMask & CW_ALPHA) ? (MTL::ColorWriteMaskAlpha) : 0
133 Возвращает (MTL::ColorWriteMask)Result
```

<a id="sym-1169026"></a>

## TranslateBlendOp

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 136 · function

```
EBlendOperation TranslateBlendOp(MTL::BlendOperation BlendOp)
```

AST · строки 136–146

```
138 Выбор ветви — switch(BlendOp)
140   Ветка MTL::BlendOperationSubtract
140     Возвращает BO_Subtract
141   Ветка MTL::BlendOperationMin
141     Возвращает BO_Min
142   Ветка MTL::BlendOperationMax
142     Возвращает BO_Max
143   Ветка MTL::BlendOperationReverseSubtract
143     Возвращает BO_ReverseSubtract
144   Ветка MTL::BlendOperationAdd
144   Ветка default
144     Возвращает BO_Add
145 Операция — ;
```

<a id="sym-1169027"></a>

## TranslateBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 149 · function

```
EBlendFactor TranslateBlendFactor(MTL::BlendFactor BlendFactor)
```

AST · строки 149–168

```
151 Выбор ветви — switch(BlendFactor)
153   Ветка MTL::BlendFactorOne
153     Возвращает BF_One
154   Ветка MTL::BlendFactorSourceColor
154     Возвращает BF_SourceColor
155   Ветка MTL::BlendFactorOneMinusSourceColor
155     Возвращает BF_InverseSourceColor
156   Ветка MTL::BlendFactorSourceAlpha
156     Возвращает BF_SourceAlpha
157   Ветка MTL::BlendFactorOneMinusSourceAlpha
157     Возвращает BF_InverseSourceAlpha
158   Ветка MTL::BlendFactorDestinationAlpha
158     Возвращает BF_DestAlpha
159   Ветка MTL::BlendFactorOneMinusDestinationAlpha
159     Возвращает BF_InverseDestAlpha
160   Ветка MTL::BlendFactorDestinationColor
160     Возвращает BF_DestColor
161   Ветка MTL::BlendFactorOneMinusDestinationColor
161     Возвращает BF_InverseDestColor
162   Ветка MTL::BlendFactorSource1Color
162     Возвращает BF_Source1Color
163   Ветка MTL::BlendFactorOneMinusSource1Color
163     Возвращает BF_InverseSource1Color
164   Ветка MTL::BlendFactorSource1Alpha
164     Возвращает BF_Source1Alpha
165   Ветка MTL::BlendFactorOneMinusSource1Alpha
165     Возвращает BF_InverseSource1Alpha
166   Ветка MTL::BlendFactorZero
166   Ветка default
166     Возвращает BF_Zero
167 Операция — ;
```

<a id="sym-1169028"></a>

## TranslateWriteMask

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 170 · function

```
EColorWriteMask TranslateWriteMask(MTL::ColorWriteMask WriteMask)
```

AST · строки 170–179

```
172 Объявляет — uint32 Result = 0;
173 Обновляет Result операцией |= с (WriteMask & MTL::ColorWriteMaskRed) ? (CW_RED) : 0
174 Обновляет Result операцией |= с (WriteMask & MTL::ColorWriteMaskGreen) ? (CW_GREEN) : 0
175 Обновляет Result операцией |= с (WriteMask & MTL::ColorWriteMaskBlue) ? (CW_BLUE) : 0
176 Обновляет Result операцией |= с (WriteMask & MTL::ColorWriteMaskAlpha) ? (CW_ALPHA) : 0
178 Возвращает (EColorWriteMask)Result
```

<a id="sym-1169029"></a>

## FMetalStateObjectCache::FMetalStateObjectCache

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 185 · function

```
FMetalStateObjectCache::FMetalStateObjectCache()
```

AST · строки 185–188

```
186 Пустое тело функции.
```

<a id="sym-1169030"></a>

## FMetalStateObjectCache::~FMetalStateObjectCache

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 190 · function

```
FMetalStateObjectCache::~FMetalStateObjectCache()
```

AST · строки 190–193

```
191 Пустое тело функции.
```

<a id="sym-1169031"></a>

## FMetalStateObjectCache::Find

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 195 · function

```
StateType FMetalStateObjectCache::Find(InitializerType Init)
```

AST · строки 195–210

```
197 Если (IsRunningRHIInSeparateThread())
199   Вызывает Mutex.ReadLock()
202 Объявляет — StateType* State = Cache.Find(Init);
204 Если (IsRunningRHIInSeparateThread())
206   Вызывает Mutex.ReadUnlock()
209 Возвращает State ? *State : StateType(nullptr)
```

<a id="sym-1169032"></a>

## FMetalStateObjectCache::Add

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 212 · function

```
void FMetalStateObjectCache::Add(InitializerType Init,StateType const & State)
```

AST · строки 212–225

```
214 Если (IsRunningRHIInSeparateThread())
216   Вызывает Mutex.WriteLock()
219 Вызывает Cache.Add(Init, State)
221 Если (IsRunningRHIInSeparateThread())
223   Вызывает Mutex.WriteUnlock()
```

<a id="sym-1169033"></a>

## FindOrCreateSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 235 · function

```
MTL::SamplerState * FindOrCreateSamplerState(FMetalDevice & Device,const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 235–289

```
237 Объявляет — FScopeLock Lock(&SamplersCS);
238 Объявляет — MTL::SamplerState* State = Samplers.Find(Initializer);
239 Если (!State)
241   Объявляет — MTL::SamplerDescriptor* Desc = MTL::SamplerDescriptor::alloc()->init();
242   Вызывает check(Desc)
244   Выбор ветви — switch(Initializer.Filter)
246     Ветка SF_AnisotropicLinear
247     Ветка SF_AnisotropicPoint
248       Вызывает Desc->setMinFilter(MTL::SamplerMinMagFilterLinear)
249       Вызывает Desc->setMagFilter(MTL::SamplerMinMagFilterLinear)
250       Вызывает Desc->setMipFilter(MTL::SamplerMipFilterLinear)
251       Выходит из ближайшего цикла или switch — break;
252     Ветка SF_Trilinear
253       Вызывает Desc->setMinFilter(MTL::SamplerMinMagFilterLinear)
254       Вызывает Desc->setMagFilter(MTL::SamplerMinMagFilterLinear)
255       Вызывает Desc->setMipFilter(MTL::SamplerMipFilterLinear)
256       Выходит из ближайшего цикла или switch — break;
257     Ветка SF_Bilinear
258       Вызывает Desc->setMinFilter(MTL::SamplerMinMagFilterLinear)
259       Вызывает Desc->setMagFilter(MTL::SamplerMinMagFilterLinear)
260       Вызывает Desc->setMipFilter(MTL::SamplerMipFilterNearest)
261       Выходит из ближайшего цикла или switch — break;
262     Ветка SF_Point
263       Вызывает Desc->setMinFilter(MTL::SamplerMinMagFilterNearest)
264       Вызывает Desc->setMagFilter(MTL::SamplerMinMagFilterNearest)
265       Вызывает Desc->setMipFilter(MTL::SamplerMipFilterNearest)
266       Выходит из ближайшего цикла или switch — break;
268   Вызывает Desc->setMaxAnisotropy(GetMetalMaxAnisotropy(Initializer.Filter, Initializer.MaxAnisotropy))
269   Вызывает Desc->setSAddressMode(TranslateWrapMode(Initializer.AddressU))
270   Вызывает Desc->setTAddressMode(TranslateWrapMode(Initializer.AddressV))
271   Вызывает Desc->setRAddressMode(TranslateWrapMode(Initializer.AddressW))
272   Вызывает Desc->setLodMinClamp(Initializer.MinMipLevel)
273   Вызывает Desc->setLodMaxClamp(Initializer.MaxMipLevel)
274   Вызывает Desc->setCompareFunction(TranslateSamplerCompareFunction(Initializer.SamplerComparisonFunction))
275   Ветка препроцессора — #if PLATFORM_MAC
276     Вызывает Desc->setBorderColor(Initializer.BorderColor == 0 ? MTL::SamplerBorderColorTransparentBlack : MTL::SamplerBorderColorOpaqueWhite)
279   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
280     Вызывает Desc->setSupportArgumentBuffers(true)
283   Записывает в State значение Device.GetDevice()->newSamplerState(Desc)
284   Вызывает Desc->release()
286   Вызывает Samplers.Add(Initializer, State)
288 Возвращает State
```

<a id="sym-1169034"></a>

## FMetalSamplerState::FMetalSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 291 · function

```
FMetalSamplerState::FMetalSamplerState(FMetalDevice & MetalDevice,const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 291–312

```
292 Инициализирует — : Device(MetalDevice)
294 Записывает в State значение FindOrCreateSamplerState(Device, Initializer)
295 Ветка препроцессора — #if !PLATFORM_MAC
296   Если (GetMetalMaxAnisotropy(Initializer.Filter, Initializer.MaxAnisotropy))
298     Объявляет — FSamplerStateInitializerRHI Init = Initializer;
299     Записывает в Init.MaxAnisotropy значение 1
300     Записывает в NoAnisoState значение FindOrCreateSamplerState(Device, Init)
303 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
304   Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
305   Вызывает check(BindlessDescriptorManager)
307   Если (IsMetalBindlessEnabled())
309     Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(State)
```

<a id="sym-1169035"></a>

## FMetalSamplerState::~FMetalSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 314 · function

```
FMetalSamplerState::~FMetalSamplerState()
```

AST · строки 314–322

```
316 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
317   Если (IsMetalBindlessEnabled())
319     Вызывает FMetalDynamicRHI::Get().DeferredDelete(BindlessHandle)
```

<a id="sym-1169036"></a>

## FMetalRasterizerState::FMetalRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 324 · function

```
FMetalRasterizerState::FMetalRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

Выполняет присваивание State из Initializer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в State значение Initializer
```

<a id="sym-1169037"></a>

## FMetalRasterizerState::~FMetalRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 329 · function

```
FMetalRasterizerState::~FMetalRasterizerState()
```

AST · строки 329–332

```
330 Пустое тело функции.
```

<a id="sym-1169038"></a>

## FMetalRasterizerState::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 334 · function

```
bool FMetalRasterizerState::GetInitializer(FRasterizerStateInitializerRHI & Init)
```

AST · строки 334–338

```
336 Записывает в Init значение State
337 Возвращает true
```

<a id="sym-1169039"></a>

## FMetalDepthStencilState::FMetalDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 342 · function

```
FMetalDepthStencilState::FMetalDepthStencilState(MTL::Device * Device,const FDepthStencilStateInitializerRHI & InInitializer)
```

AST · строки 342–415

```
344 Записывает в Initializer значение InInitializer
346 Записывает в State значение DepthStencilStates.Find(Initializer)
347 Если (!State)
349   Объявляет — MTL::DepthStencilDescriptor* Desc = MTL::DepthStencilDescriptor::alloc()->init();
350   Вызывает check(Desc)
352   Вызывает Desc->setDepthCompareFunction(TranslateCompareFunction(Initializer.DepthTest))
353   Вызывает Desc->setDepthWriteEnabled(Initializer.bEnableDepthWrite)
355   Если (Initializer.bEnableFrontFaceStencil)
358     Объявляет — MTL::StencilDescriptor* Stencil = MTL::StencilDescriptor::alloc()->init();
359     Вызывает check(Stencil)
361     Вызывает Stencil->setStencilCompareFunction(TranslateCompareFunction(Initializer.FrontFaceStencilTest))
362     Вызывает Stencil->setStencilFailureOperation(TranslateStencilOp(Initializer.FrontFaceStencilFailStencilOp))
363     Вызывает Stencil->setDepthFailureOperation(TranslateStencilOp(Initializer.FrontFaceDepthFailStencilOp))
364     Вызывает Stencil->setDepthStencilPassOperation(TranslateStencilOp(Initializer.FrontFacePassStencilOp))
365     Вызывает Stencil->setReadMask(Initializer.StencilReadMask)
366     Вызывает Stencil->setWriteMask(Initializer.StencilWriteMask)
367     Вызывает Desc->setFrontFaceStencil(Stencil)
369     Вызывает Stencil->release()
372   Если (Initializer.bEnableBackFaceStencil)
375     Объявляет — MTL::StencilDescriptor* Stencil = MTL::StencilDescriptor::alloc()->init();
376     Вызывает check(Stencil)
378     Вызывает Stencil->setStencilCompareFunction(TranslateCompareFunction(Initializer.BackFaceStencilTest))
379     Вызывает Stencil->setStencilFailureOperation(TranslateStencilOp(Initializer.BackFaceStencilFailStencilOp))
380     Вызывает Stencil->setDepthFailureOperation(TranslateStencilOp(Initializer.BackFaceDepthFailStencilOp))
381     Вызывает Stencil->setDepthStencilPassOperation(TranslateStencilOp(Initializer.BackFacePassStencilOp))
382     Вызывает Stencil->setReadMask(Initializer.StencilReadMask)
383     Вызывает Stencil->setWriteMask(Initializer.StencilWriteMask)
384     Вызывает Desc->setBackFaceStencil(Stencil)
386     Вызывает Stencil->release()
388   Иначе
388     Если (Initializer.bEnableFrontFaceStencil)
391       Объявляет — MTL::StencilDescriptor* Stencil = MTL::StencilDescriptor::alloc()->init();
392       Вызывает check(Stencil)
394       Вызывает Stencil->setStencilCompareFunction(TranslateCompareFunction(Initializer.FrontFaceStencilTest))
395       Вызывает Stencil->setStencilFailureOperation(TranslateStencilOp(Initializer.FrontFaceStencilFailStencilOp))
396       Вызывает Stencil->setDepthFailureOperation(TranslateStencilOp(Initializer.FrontFaceDepthFailStencilOp))
397       Вызывает Stencil->setDepthStencilPassOperation(TranslateStencilOp(Initializer.FrontFacePassStencilOp))
398       Вызывает Stencil->setReadMask(Initializer.StencilReadMask)
399       Вызывает Stencil->setWriteMask(Initializer.StencilWriteMask)
400       Вызывает Desc->setBackFaceStencil(Stencil)
402       Вызывает Stencil->release()
406   Записывает в State значение Device->newDepthStencilState(Desc)
407   Вызывает Desc->release()
409   Вызывает DepthStencilStates.Add(Initializer, State)
413 Записывает в bIsDepthWriteEnabled значение Initializer.bEnableDepthWrite
414 Записывает в bIsStencilWriteEnabled значение Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil
```

<a id="sym-1169040"></a>

## FMetalDepthStencilState::~FMetalDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 417 · function

```
FMetalDepthStencilState::~FMetalDepthStencilState()
```

AST · строки 417–419

```
418 Пустое тело функции.
```

<a id="sym-1169041"></a>

## FMetalDepthStencilState::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 421 · function

```
bool FMetalDepthStencilState::GetInitializer(FDepthStencilStateInitializerRHI & Init)
```

AST · строки 421–425

```
423 Записывает в Init значение Initializer
424 Возвращает true
```

<a id="sym-1169042"></a>

## FMetalBlendState::FMetalBlendState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 435 · function

```
FMetalBlendState::FMetalBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 435–498

```
437 Записывает в bUseIndependentRenderTargetBlendStates значение Initializer.bUseIndependentRenderTargetBlendStates
438 Записывает в bUseAlphaToCoverage значение Initializer.bUseAlphaToCoverage
439 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
442   Объявляет — const FBlendStateInitializerRHI::FRenderTarget& Init = Initializer.bUseIndependentRenderTargetBlendStates ? Initializer.RenderTargets[RenderTargetIndex] : Initializer.RenderTargets[0];
448   Объявляет — MTL::RenderPipelineColorAttachmentDescriptor* BlendState = BlendStates.Find(Init);
450   Если (!BlendState)
452     Записывает в BlendState значение MTL::RenderPipelineColorAttachmentDescriptor::alloc()->init()
453     Вызывает check(BlendState)
456     Вызывает BlendState->setBlendingEnabled( Init.ColorBlendOp != BO_Add || Init.ColorDestBlend != BF_Zero || Init.ColorSrcBlend != BF_One || Init.AlphaBlendOp != BO_Add || Init.AlphaDestBlend != BF_Zero || Init.AlphaSrcBlend != BF_One)
459     Вызывает BlendState->setSourceRGBBlendFactor(TranslateBlendFactor(Init.ColorSrcBlend))
460     Вызывает BlendState->setDestinationRGBBlendFactor(TranslateBlendFactor(Init.ColorDestBlend))
461     Вызывает BlendState->setRgbBlendOperation(TranslateBlendOp(Init.ColorBlendOp))
462     Вызывает BlendState->setSourceAlphaBlendFactor(TranslateBlendFactor(Init.AlphaSrcBlend))
463     Вызывает BlendState->setDestinationAlphaBlendFactor(TranslateBlendFactor(Init.AlphaDestBlend))
464     Вызывает BlendState->setAlphaBlendOperation(TranslateBlendOp(Init.AlphaBlendOp))
465     Вызывает BlendState->setWriteMask(TranslateWriteMask(Init.ColorWriteMask))
467     Вызывает BlendStates.Add(Init, BlendState)
470   Записывает в RenderTargetStates[RenderTargetIndex].BlendState значение BlendState
473   Объявляет — uint32 BlendBitMask = ((uint32)BlendState->sourceRGBBlendFactor() << 0) | ((uint32)BlendState->destinationRGBBlendFactor() << 4) | ((uint32)BlendState->rgbBlendOperation() << 8) | ((uint32)BlendState->sourceAlphaBlendFactor() << 11) | ((uint32)BlendState->destinationAlphaBlendFactor() << 15) | ((uint32)BlendState->alphaBlendOperation() << 19) | ((uint32)BlendState->writeMask() << 22);
479   Если (IsRunningRHIInSeparateThread())
481     Вызывает Mutex.Lock()
483   Объявляет — uint8* Key = BlendSettingsToUniqueKeyMap.Find(BlendBitMask);
484   Если (Key == NULL)
486     Записывает в Key значение &BlendSettingsToUniqueKeyMap.Add(BlendBitMask, NextKey++)
489     Вызывает checkf(NextKey < (1 << NumBits_BlendState), TEXT("Too many unique blend states to fit into the PipelineStateHash [%d allowed]"), 1 << NumBits_BlendState)
492   Записывает в RenderTargetStates[RenderTargetIndex].BlendStateKey значение *Key
493   Если (IsRunningRHIInSeparateThread())
495     Вызывает Mutex.Unlock()
```

<a id="sym-1169043"></a>

## FMetalBlendState::~FMetalBlendState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 500 · function

```
FMetalBlendState::~FMetalBlendState()
```

AST · строки 500–502

```
501 Пустое тело функции.
```

<a id="sym-1169044"></a>

## FMetalBlendState::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 504 · function

```
bool FMetalBlendState::GetInitializer(FBlendStateInitializerRHI & Initializer)
```

AST · строки 504–532

```
506 Записывает в Initializer.bUseIndependentRenderTargetBlendStates значение bUseIndependentRenderTargetBlendStates
507 Записывает в Initializer.bUseAlphaToCoverage значение bUseAlphaToCoverage
508 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
511   Объявляет — FBlendStateInitializerRHI::FRenderTarget& Init = Initializer.RenderTargets[RenderTargetIndex];
512   Объявляет — MTL::RenderPipelineColorAttachmentDescriptor* CurrentState = RenderTargetStates[RenderTargetIndex].BlendState;
514   Если (CurrentState)
516     Записывает в Init.ColorSrcBlend значение TranslateBlendFactor(CurrentState->sourceRGBBlendFactor())
517     Записывает в Init.ColorDestBlend значение TranslateBlendFactor(CurrentState->destinationRGBBlendFactor())
518     Записывает в Init.ColorBlendOp значение TranslateBlendOp(CurrentState->rgbBlendOperation())
519     Записывает в Init.AlphaSrcBlend значение TranslateBlendFactor(CurrentState->sourceAlphaBlendFactor())
520     Записывает в Init.AlphaDestBlend значение TranslateBlendFactor(CurrentState->destinationAlphaBlendFactor())
521     Записывает в Init.AlphaBlendOp значение TranslateBlendOp(CurrentState->alphaBlendOperation())
522     Записывает в Init.ColorWriteMask значение TranslateWriteMask(CurrentState->writeMask())
525   Если (!bUseIndependentRenderTargetBlendStates)
527     Выходит из ближайшего цикла или switch — break;
531 Возвращает true
```

<a id="sym-1169045"></a>

## FMetalDynamicRHI::RHICreateSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 534 · function

```
FSamplerStateRHIRef FMetalDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 534–538

```
536 Операция — MTL_SCOPED_AUTORELEASE_POOL
537 Возвращает new FMetalSamplerState(*Device, Initializer)
```

<a id="sym-1169046"></a>

## FMetalDynamicRHI::RHICreateRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 540 · function

```
FRasterizerStateRHIRef FMetalDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 540–544

```
542 Операция — MTL_SCOPED_AUTORELEASE_POOL
543 Возвращает new FMetalRasterizerState(Initializer)
```

<a id="sym-1169047"></a>

## FMetalDynamicRHI::RHICreateDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 546 · function

```
FDepthStencilStateRHIRef FMetalDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 546–550

```
548 Операция — MTL_SCOPED_AUTORELEASE_POOL
549 Возвращает new FMetalDepthStencilState(Device->GetDevice(), Initializer)
```

<a id="sym-1169048"></a>

## FMetalDynamicRHI::RHICreateBlendState

Source/Runtime/Apple/MetalRHI/Private/MetalState.cpp, строка 553 · function

```
FBlendStateRHIRef FMetalDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 553–557

```
555 Операция — MTL_SCOPED_AUTORELEASE_POOL
556 Возвращает new FMetalBlendState(Initializer)
```

<a id="sym-1169049"></a>

## TranslateFillMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 29 · function

```
MTL::TriangleFillMode TranslateFillMode(ERasterizerFillMode FillMode)
```

AST · строки 29–37

```
31 Выбор ветви — switch (FillMode)
33   Ветка FM_Wireframe
33     Возвращает MTL::TriangleFillModeLines
34   Ветка FM_Point
34     Возвращает MTL::TriangleFillModeFill
35   Ветка default
35     Возвращает MTL::TriangleFillModeFill
36 Операция — ;
```

<a id="sym-1169050"></a>

## TranslateCullMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 39 · function

```
MTL::CullMode TranslateCullMode(ERasterizerCullMode CullMode)
```

AST · строки 39–47

```
41 Выбор ветви — switch (CullMode)
43   Ветка CM_CCW
43     Возвращает MTL::CullModeFront
44   Ветка CM_CW
44     Возвращает MTL::CullModeBack
45   Ветка default
45     Возвращает MTL::CullModeNone
```

<a id="sym-1169051"></a>

## TranslateDepthClipMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 49 · function

```
MTL::DepthClipMode TranslateDepthClipMode(ERasterizerDepthClipMode DepthClipMode)
```

AST · строки 49–57

```
51 Выбор ветви — switch (DepthClipMode)
53   Ветка ERasterizerDepthClipMode::DepthClip
53     Возвращает MTL::DepthClipModeClip
54   Ветка ERasterizerDepthClipMode::DepthClamp
54     Возвращает MTL::DepthClipModeClamp
55   Ветка default
55     Возвращает MTL::DepthClipModeClip
```

<a id="sym-1169052"></a>

## ConditionalOverrideStoreAction

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 59 · function

```
MTL::StoreAction ConditionalOverrideStoreAction(MTL::StoreAction StoreAction,bool bIsDepth,bool bIsMSAA)
```

AST · строки 59–74

```
61 Если (!bIsMSAA)
63   Возвращает StoreAction
66 Объявляет — static int Mode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.XRMSAAMode"))->GetValueOnAnyThread();
67 Если (Mode != 0)
70   Возвращает MTL::StoreActionStoreAndMultisampleResolve
73 Возвращает StoreAction
```

<a id="sym-1169053"></a>

## GetMetalRTStoreAction

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 76 · function

```
MTL::StoreAction GetMetalRTStoreAction(FMetalDevice & Device,ERenderTargetStoreAction StoreAction)
```

Границы Ctags · строки 76–103

```
78 Выбор ветви — switch(StoreAction)
80   Ветка ERenderTargetStoreAction::ENoAction
80     Возвращает MTL::StoreActionDontCare
81   Ветка ERenderTargetStoreAction::EStore
81     Возвращает MTL::StoreActionStore
84   Ветка ERenderTargetStoreAction::EMultisampleResolve
86     Объявляет — static bool bNoMSAA = !AllowMSAA();
87     Объявляет — static bool bSupportsMSAAStoreResolve = Device.SupportsFeature(EMetalFeaturesMSAAStoreAndResolve) && (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5);
88     Если (bNoMSAA)
90       Возвращает MTL::StoreActionStore
92     Иначе
92       Если (bSupportsMSAAStoreResolve)
94         Возвращает MTL::StoreActionStoreAndMultisampleResolve
96       Иначе
98         Возвращает MTL::StoreActionMultisampleResolve
101   Ветка default
101     Возвращает MTL::StoreActionDontCare
```

<a id="sym-1169054"></a>

## GetConditionalMetalRTStoreAction

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 105 · function

```
MTL::StoreAction GetConditionalMetalRTStoreAction(FMetalDevice & Device,bool bMSAATarget)
```

Границы Ctags · строки 105–118

```
107 Если (bMSAATarget)
111   Вызывает check(Device.SupportsFeature(EMetalFeaturesMSAAStoreAndResolve))
112   Возвращает MTL::StoreActionStoreAndMultisampleResolve
114 Иначе
116   Возвращает MTL::StoreActionStore
```

<a id="sym-1169055"></a>

## FMetalStateCache::FMetalStateCache

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 120 · function

```
FMetalStateCache::FMetalStateCache(FMetalDevice & MetalDevice)
```

AST · строки 120–173

```
121 Инициализирует — : Device(MetalDevice) , DepthStore(MTL::StoreActionUnknown) , StencilStore(MTL::StoreActionUnknown) , VisibilityResults(nullptr) , VisibilityMode(MTL::VisibilityResultModeDisabled) , VisibilityOffset(0) , VisibilityWritten(0) , DepthStencilState(nullptr) , RasterizerState(nullptr) , StencilRef(0) , BlendFactor(FLinearColor::Transparent) , FrameBufferSize(CGSizeMake(0.0, 0.0)) , RenderTargetArraySize(1) , RenderPassDesc(nullptr) , RasterBits(0) , PipelineBits(0) , bIsRenderTargetActive(false) , bHasValidRenderTarget(false) , bHasValidColorTarget(false)
141 Вызывает FMemory::Memzero(Viewport)
142 Вызывает FMemory::Memzero(Scissor)
144 Записывает в ActiveViewports значение 0
145 Записывает в ActiveScissors значение 0
147 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
149   Записывает в ColorStore[i] значение MTL::StoreActionUnknown
152 Вызывает FMemory::Memzero(RenderPassInfo)
153 Вызывает FMemory::Memzero(DirtyUniformBuffers)
155 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
157   Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(VertexBufferVAs); i++)
159     Записывает в VertexBufferVAs[i].addr значение 0
160     Записывает в VertexBufferVAs[i].stride значение 0
161     Записывает в VertexBufferVAs[i].length значение 0
165   Цикл — for (uint32 Frequency = 0; Frequency < EMetalShaderStages::Num; Frequency++)
167     Цикл — for (uint32 i = 0; i < TopLevelABNumEntry; i++)
169       Записывает в CBVTable[Frequency][i] значение 0ull
```

<a id="sym-1169056"></a>

## FMetalStateCache::~FMetalStateCache

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 175 · function

```
FMetalStateCache::~FMetalStateCache()
```

AST · строки 175–182

```
177 Записывает в RenderPassDesc значение nullptr
179 Вызывает InternalResetStageBindings()
181 Записывает в VisibilityResults значение nullptr
```

<a id="sym-1169057"></a>

## FMetalStateCache::InternalResetStageBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 184 · function

```
void FMetalStateCache::InternalResetStageBindings()
```

AST · строки 184–233

```
186 Цикл — for (uint32 i = 0; i < MaxVertexElementCount; i++)
188   Записывает в VertexBuffers[i].Buffer значение nullptr
189   Записывает в VertexBuffers[i].Bytes значение nullptr
190   Ветка препроцессора — #if METAL_RHI_RAYTRACING
191     Записывает в VertexBuffers[i].AccelerationStructure значение nullptr
193   Записывает в VertexBuffers[i].Length значение 0
194   Записывает в VertexBuffers[i].Offset значение 0
197 Цикл — for (uint32 Frequency = 0; Frequency < EMetalShaderStages::Num; Frequency++)
199   Объявляет — FMetalBufferBindings& StageBufferBindings = ShaderBuffers[Frequency];
200   Объявляет — FMetalSamplerBindings& StageSamplerBindings = ShaderSamplers[Frequency];
201   Объявляет — FMetalTextureBindings& StageTextureBindings = ShaderTextures[Frequency];
203   Записывает в StageBufferBindings.Bound значение 0
205   Цикл — for (uint32 i = 0; i < ML_MaxSamplers; i++)
207     Записывает в StageSamplerBindings.Samplers[i] значение nullptr
209   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
211     Объявляет — FMetalBufferBinding& CurrentBufferBinding = StageBufferBindings.Buffers[i];
213     Записывает в CurrentBufferBinding.Buffer значение nullptr
214     Ветка препроцессора — #if METAL_RHI_RAYTRACING
215       Записывает в CurrentBufferBinding.AccelerationStructure значение nullptr
217     Записывает в CurrentBufferBinding.Bytes значение nullptr
218     Записывает в CurrentBufferBinding.Length значение 0
219     Записывает в CurrentBufferBinding.ElementRowPitch значение 0
220     Записывает в CurrentBufferBinding.Offset значение 0
221     Записывает в CurrentBufferBinding.Usage значение MTL::ResourceUsage(0)
222     Записывает в StageBufferBindings.Formats[i] значение PF_Unknown
224   Записывает в ShaderBuffers[Frequency].Bound значение 0
226   Цикл — for (uint32 i = 0; i < ML_MaxTextures; i++)
228     Записывает в StageTextureBindings.Textures[i] значение nullptr
229     Записывает в StageTextureBindings.Usage[i] значение MTL::ResourceUsage(0)
231   Записывает в StageTextureBindings.Bound значение 0
```

<a id="sym-1169058"></a>

## FMetalStateCache::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 235 · function

```
void FMetalStateCache::Reset()
```

AST · строки 235–319

```
237 Записывает в SampleCount значение 0
239 Вызывает FMemory::Memzero(Viewport)
240 Вызывает FMemory::Memzero(Scissor)
242 Записывает в ActiveViewports значение 0
243 Записывает в ActiveScissors значение 0
245 Вызывает FMemory::Memzero(RenderPassInfo)
246 Записывает в bIsRenderTargetActive значение false
247 Записывает в bHasValidRenderTarget значение false
248 Записывает в bHasValidColorTarget значение false
250 Записывает в VisibilityResults значение nullptr
251 Записывает в VisibilityMode значение MTL::VisibilityResultModeDisabled
252 Записывает в VisibilityOffset значение 0
253 Записывает в VisibilityWritten значение 0
255 Вызывает DepthStencilState.SafeRelease()
256 Вызывает RasterizerState.SafeRelease()
257 Вызывает GraphicsPSO.SafeRelease()
258 Вызывает ComputeShader.SafeRelease()
259 Вызывает PreviousComputeShader.SafeRelease()
260 Вызывает DepthStencilSurface.SafeRelease()
261 Записывает в StencilRef значение 0
263 Если (RenderPassDesc)
265   Вызывает FMetalRenderPassDescriptorPool::Get().ReleaseDescriptor(RenderPassDesc)
268 Записывает в RenderPassDesc значение nullptr
270 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
272   Записывает в ColorStore[i] значение MTL::StoreActionUnknown
274 Записывает в DepthStore значение MTL::StoreActionUnknown
275 Записывает в StencilStore значение MTL::StoreActionUnknown
277 Записывает в BlendFactor значение FLinearColor::Transparent
278 Записывает в FrameBufferSize значение CGSizeMake(0.0, 0.0)
279 Записывает в RenderTargetArraySize значение 0
281 Записывает в RasterBits значение EMetalRenderFlagMask
282 Записывает в PipelineBits значение EMetalPipelineFlagMask
284 Вызывает FMemory::Memzero(DirtyUniformBuffers)
285 Вызывает FMemory::Memzero(BoundUniformBuffers)
286 Вызывает ActiveUniformBuffers.Empty()
288 Вызывает InternalResetStageBindings()
290 Вызывает SetRenderTargetsActive(false)
292 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
293   Если (GIsMetalInitialized)
295     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
297     Если (BindlessDescriptorManager->IsSupported())
299       Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(VertexBufferVAs); i++)
301         Записывает в VertexBufferVAs[i].addr значение 0
302         Записывает в VertexBufferVAs[i].stride значение 0
303         Записывает в VertexBufferVAs[i].length значение 0
307       Цикл — for (uint32 Frequency = 0; Frequency < EMetalShaderStages::Num; Frequency++)
309         Цикл — for (uint32 i = 0; i < TopLevelABNumEntry; i++)
311           Записывает в CBVTable[Frequency][i] значение 0ull
318 Вызывает ResetBindings()
```

<a id="sym-1169059"></a>

## FMetalStateCache::ResetBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 321 · function

```
void FMetalStateCache::ResetBindings()
```

AST · строки 321–343

```
323 Если (GIsMetalInitialized)
325   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
326     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
328     Если (BindlessDescriptorManager->IsSupported())
330       Записывает в DirtyUniformBuffers[EMetalShaderStages::Vertex] значение 0xffffffff
331       Записывает в DirtyUniformBuffers[EMetalShaderStages::Pixel] значение 0xffffffff
332       Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
333         Записывает в DirtyUniformBuffers[EMetalShaderStages::Geometry] значение 0xffffffff
335       Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
336         Записывает в DirtyUniformBuffers[EMetalShaderStages::Mesh] значение 0xffffffff
337         Записывает в DirtyUniformBuffers[EMetalShaderStages::Amplification] значение 0xffffffff
342 Вызывает SetRenderTargetsActive(false)
```

<a id="sym-1169060"></a>

## MTLScissorRectEqual

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 345 · function

```
bool MTLScissorRectEqual(MTL::ScissorRect const & Left,MTL::ScissorRect const & Right)
```

AST · строки 345–348

```
347 Возвращает Left.x == Right.x && Left.y == Right.y && Left.width == Right.width && Left.height == Right.height
```

<a id="sym-1169061"></a>

## FMetalStateCache::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 350 · function

```
void FMetalStateCache::SetScissorRect(bool const bEnable,MTL::ScissorRect const & Rect)
```

AST · строки 350–374

```
352 Если (bEnable)
354   Записывает в Scissor[0] значение Rect
356 Иначе
358   Записывает в Scissor[0].x значение Viewport[0].originX
359   Записывает в Scissor[0].y значение Viewport[0].originY
360   Записывает в Scissor[0].width значение Viewport[0].width
361   Записывает в Scissor[0].height значение Viewport[0].height
365 Если (FrameBufferSize.width != 0 && FrameBufferSize.height != 0)
367   Записывает в Scissor[0].width значение FMath::Max((Scissor[0].x + Scissor[0].width <= FMath::RoundToInt32(FrameBufferSize.width)) ? Scissor[0].width : FMath::RoundToInt32(FrameBufferSize.width) - Scissor[0].x, (NS::UInteger)0u)
368   Записывает в Scissor[0].height значение FMath::Max((Scissor[0].y + Scissor[0].height <= FMath::RoundToInt32(FrameBufferSize.height)) ? Scissor[0].height : FMath::RoundToInt32(FrameBufferSize.height) - Scissor[0].y, (NS::UInteger)0u)
371 Обновляет RasterBits операцией |= с EMetalRenderFlagScissorRect
373 Записывает в ActiveScissors значение 1
```

<a id="sym-1169062"></a>

## FMetalStateCache::SetBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 376 · function

```
void FMetalStateCache::SetBlendFactor(FLinearColor const & InBlendFactor)
```

AST · строки 376–383

```
378 Если (BlendFactor != InBlendFactor)
380   Записывает в BlendFactor значение InBlendFactor
381   Обновляет RasterBits операцией |= с EMetalRenderFlagBlendColor
```

<a id="sym-1169063"></a>

## FMetalStateCache::SetStencilRef

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 385 · function

```
void FMetalStateCache::SetStencilRef(uint32 const InStencilRef)
```

AST · строки 385–392

```
387 Если (StencilRef != InStencilRef)
389   Записывает в StencilRef значение InStencilRef
390   Обновляет RasterBits операцией |= с EMetalRenderFlagStencilReferenceValue
```

<a id="sym-1169064"></a>

## FMetalStateCache::SetDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 394 · function

```
void FMetalStateCache::SetDepthStencilState(FMetalDepthStencilState * InDepthStencilState)
```

AST · строки 394–401

```
396 Если (DepthStencilState != InDepthStencilState)
398   Записывает в DepthStencilState значение InDepthStencilState
399   Обновляет RasterBits операцией |= с EMetalRenderFlagDepthStencilState
```

<a id="sym-1169065"></a>

## FMetalStateCache::SetRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 403 · function

```
void FMetalStateCache::SetRasterizerState(FMetalRasterizerState * InRasterizerState)
```

AST · строки 403–414

```
405 Если (RasterizerState != InRasterizerState)
407   Записывает в RasterizerState значение InRasterizerState
408   Ветка препроцессора — #if PLATFORM_VISIONOS
409     Обновляет RasterBits операцией |= с EMetalRenderFlagFrontFacingWinding|EMetalRenderFlagCullMode|EMetalRenderFlagDepthBias|EMetalRenderFlagTriangleFillMode
410     Ветка препроцессора — #else
411       Обновляет RasterBits операцией |= с EMetalRenderFlagFrontFacingWinding|EMetalRenderFlagCullMode|EMetalRenderFlagDepthBias|EMetalRenderFlagTriangleFillMode|EMetalRenderFlagDepthClipMode
```

<a id="sym-1169066"></a>

## FMetalStateCache::SetComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 416 · function

```
void FMetalStateCache::SetComputeShader(FMetalComputeShader * InComputeShader)
```

AST · строки 416–438

```
418 Если (ComputeShader != InComputeShader)
420   Записывает в ComputeShader значение InComputeShader
422   Обновляет PipelineBits операцией |= с EMetalPipelineFlagComputeShader
424   Записывает в DirtyUniformBuffers[EMetalShaderStages::Compute] значение 0xffffffff
426   Цикл — for (uint32 Index = 0; Index < ML_MaxTextures; ++Index)
428     Записывает в ShaderTextures[EMetalShaderStages::Compute].Textures[Index] значение nullptr
429     Записывает в ShaderTextures[EMetalShaderStages::Compute].Usage[Index] значение MTL::ResourceUsage(0)
431   Записывает в ShaderTextures[EMetalShaderStages::Compute].Bound значение 0
433   Перебор — for (const auto& PackedGlobalArray : InComputeShader->Bindings.PackedGlobalArrays)
435     Вызывает ShaderParameters[EMetalShaderStages::Compute].PrepareGlobalUniforms(CrossCompiler::PackedTypeNameToTypeIndex(PackedGlobalArray.TypeName), PackedGlobalArray.Size)
```

<a id="sym-1169067"></a>

## FMetalStateCache::SetRenderPassInfo

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 440 · function

```
bool FMetalStateCache::SetRenderPassInfo(FRHIRenderPassInfo const & InRenderTargets,FMetalQueryBufferRef QueryBuffer)
```

AST с фрагментами · строки 440–979

```
442 Объявляет — bool bNeedsSet = false;
445 Если (NeedsToSetRenderTarget(InRenderTargets))
447   Объявляет — bool bNeedsClear = false;
450   Объявляет — MTL::StoreAction NewColorStore[MaxSimultaneousRenderTargets];
451   Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; ++i)
453     Записывает в NewColorStore[i] значение MTL::StoreActionUnknown
456   Объявляет — MTL::StoreAction NewDepthStore = MTL::StoreActionUnknown;
457   Объявляет — MTL::StoreAction NewStencilStore = MTL::StoreActionUnknown;
460   Записывает в RenderPassInfo значение InRenderTargets
462   Если (RenderPassDesc)
464     Вызывает FMetalRenderPassDescriptorPool::Get().ReleaseDescriptor(RenderPassDesc)
468   Объявляет — MTL::RenderPassDescriptor* RenderPass = FMetalRenderPassDescriptorPool::Get().CreateDescriptor();
472   Записывает в VisibilityResults значение QueryBuffer
473   Вызывает RenderPass->setVisibilityResultBuffer(QueryBuffer ? QueryBuffer->Buffer->GetMTLBuffer() : nullptr)
476   Если (QueryBuffer != VisibilityResults)
478     Записывает в VisibilityOffset значение 0
479     Записывает в VisibilityWritten значение 0
483   Объявляет — int32 OldCount = SampleCount;
484   Записывает в SampleCount значение 0
486   Записывает в bIsRenderTargetActive значение false
487   Записывает в bHasValidRenderTarget значение false
488   Записывает в bHasValidColorTarget значение false
490   Объявляет — uint8 ArrayTargets = 0;
491   Объявляет — uint8 BoundTargets = 0;
492   Объявляет — uint32 ArrayRenderLayers = UINT_MAX;
494   Объявляет — bool bFramebufferSizeSet = false;
495   Записывает в FrameBufferSize значение CGSizeMake(0.f, 0.f)
497   Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* Attachments = RenderPass->colorAttachments();
499   Объявляет — uint32 NumColorRenderTargets = RenderPassInfo.GetNumColorRenderTargets();
502   Если (!NumColorRenderTargets && RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget == nullptr)
504     Объявляет — uint32_t RTWidth = FMath::Max(RenderPassInfo.ResolveRect.X2, GetViewport(0).width);
505     Объявляет — uint32_t RTHeight = FMath::Max(RenderPassInfo.ResolveRect.Y2, GetViewport(0).height);
507     Вызывает RenderPass->setRenderTargetWidth(RTWidth)
508     Вызывает RenderPass->setRenderTargetHeight(RTHeight)
509     Вызывает RenderPass->setDefaultRasterSampleCount(1)
513     Если (Device.SupportsFeature(EMetalFeaturesLayeredRendering))
515       Вызывает RenderPass->setRenderTargetArrayLength(1)
518   Иначе
520     Вызывает RenderPass->setRenderTargetWidth(0)
521     Вызывает RenderPass->setRenderTargetHeight(0)
524   Цикл — for (uint32 RenderTargetIndex = 0; RenderTargetIndex < MaxSimultaneousRenderTargets; RenderTargetIndex++)
527     Объявляет — uint8 FormatKey = 0;
529     Если (RenderTargetIndex < NumColorRenderTargets && RenderPassInfo.ColorRenderTargets[RenderTargetIndex].RenderTarget != nullptr)
531       Объявляет — const FRHIRenderPassInfo::FColorEntry& RenderTargetView = RenderPassInfo.ColorRenderTargets[RenderTargetIndex];
532       Записывает в ColorTargets[RenderTargetIndex] значение RenderTargetView.RenderTarget
533       Записывает в ResolveTargets[RenderTargetIndex] значение RenderTargetView.ResolveTarget
535       Объявляет — FMetalSurface& Surface = *GetMetalSurfaceFromRHITexture(RenderTargetView.RenderTarget);
536       Записывает в FormatKey значение Surface.FormatKey
538       Объявляет — uint32 Width = FMath::Max((uint32)(Surface.GetDesc().Extent.X >> RenderTargetView.MipIndex), (uint32)1);
539       Объявляет — uint32 Height = FMath::Max((uint32)(Surface.GetDesc().Extent.Y >> RenderTargetView.MipIndex), (uint32)1);
540       Если (!bFramebufferSizeSet)
542         Записывает в bFramebufferSizeSet значение true
543         Записывает в FrameBufferSize.width значение Width
544         Записывает в FrameBufferSize.height значение Height
546       Иначе
548         Записывает в FrameBufferSize.width значение FMath::Min(FrameBufferSize.width, (CGFloat)Width)
549         Записывает в FrameBufferSize.height значение FMath::Min(FrameBufferSize.height, (CGFloat)Height)
553       Вызывает ConditionalUpdateBackBuffer(Surface)
554       Объявляет — FMetalSurface* ResolveSurface = GetMetalSurfaceFromRHITexture(RenderTargetView.ResolveTarget);
555       Если (ResolveSurface)
557         Вызывает ConditionalUpdateBackBuffer(*ResolveSurface)
560       Обновляет BoundTargets операцией |= с 1 << RenderTargetIndex
562       Если (Surface.Texture.get() == nullptr)
564         Ветка препроцессора — #if PLATFORM_MAC
565           Вызывает UE_LOG(LogMetal, Warning, TEXT("Failed to acquire backbuffer drawable texture for color render target %u; skipping render-pass setup for this frame."), RenderTargetIndex)
567         Записывает в SampleCount значение OldCount
568         Возвращает true
572       Объявляет — uint32 ArraySliceIndex = RenderTargetView.ArraySlice == 0xFFFFFFFF ? 0 : RenderTargetView.ArraySlice;
574       Выбор ветви — switch(Surface.GetDesc().Dimension)
576         Ветка ETextureDimension::Texture2DArray
577         Ветка ETextureDimension::Texture3D
578         Ветка ETextureDimension::TextureCube
579         Ветка ETextureDimension::TextureCubeArray
580           Если (RenderTargetView.ArraySlice == 0xFFFFFFFF)
582             Обновляет ArrayTargets операцией |= с (1 << RenderTargetIndex)
583             Записывает в ArrayRenderLayers значение FMath::Min(ArrayRenderLayers, Surface.GetNumFaces())
585           Иначе
587             Записывает в ArrayRenderLayers значение 1
589           Выходит из ближайшего цикла или switch — break;
590         Ветка default
591           Записывает в ArrayRenderLayers значение 1
592           Выходит из ближайшего цикла или switch — break;
595       Объявляет — MTL::RenderPassColorAttachmentDescriptor* ColorAttachment = Attachments->object(RenderTargetIndex);
597       Объявляет — ERenderTargetStoreAction HighLevelStoreAction = GetStoreAction(RenderTargetView.Action);
598       Объявляет — ERenderTargetLoadAction HighLevelLoadAction = GetLoadAction(RenderTargetView.Action);
602       Объявляет — bool bUseResolvedTexture = false;
603       Ветка препроцессора — #if PLATFORM_IOS
604         Записывает в bUseResolvedTexture значение ( Surface.MSAATexture && Surface.MSAATexture->storageMode() == MTL::StorageModeMemoryless && HighLevelLoadAction == ERenderTargetLoadAction::ELoad)
610       Объявляет — bool bMemoryless = false;
611       Если (Surface.MSAATexture && !bUseResolvedTexture)
613         Ветка препроцессора — #if PLATFORM_IOS
614           Если (Surface.MSAATexture->storageMode() == MTL::StorageModeMemoryless)
616             Записывает в bMemoryless значение true
617             Записывает в HighLevelLoadAction значение ERenderTargetLoadAction::EClear
621         Вызывает ColorAttachment->setTexture(Surface.MSAATexture.get())
623         Записывает в NewColorStore[RenderTargetIndex] значение GetMetalRTStoreAction(Device, ERenderTargetStoreAction::EMultisampleResolve)
624         Объявляет — MTL::StoreAction FinalStoreAction = !bMemoryless && GRHIDeviceId > 2 ? MTL::StoreActionUnknown : NewColorStore[RenderTargetIndex];
625         Записывает в FinalStoreAction значение ConditionalOverrideStoreAction(FinalStoreAction, false, !!Surface.MSAATexture)
627         Объявляет — MTL::Texture* resolveTexture = Surface.MSAAResolveTexture ? Surface.MSAAResolveTexture.get() : Surface.Texture.get();
628         Ветка препроцессора — #if PLATFORM_IOS
629           Если (Surface.MSAATexture->pixelFormat() == MTL::PixelFormatR32Float)
631             Записывает в FinalStoreAction значение MTL::StoreActionDontCare
632             Записывает в resolveTexture значение nullptr
635         Вызывает ColorAttachment->setStoreAction(FinalStoreAction)
637         Вызывает ColorAttachment->setResolveTexture(resolveTexture)
638         Записывает в SampleCount значение Surface.MSAATexture->sampleCount()
640       Иначе
642         Ветка препроцессора — #if PLATFORM_IOS
643           Если (Surface.Texture->storageMode() == MTL::StorageModeMemoryless)
645             Записывает в bMemoryless значение true
646             Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::ENoAction
647             Записывает в HighLevelLoadAction значение ERenderTargetLoadAction::EClear
651         Вызывает ColorAttachment->setTexture(Surface.Texture.get())
652         Записывает в NewColorStore[RenderTargetIndex] значение GetMetalRTStoreAction(Device, HighLevelStoreAction)
653         Вызывает ColorAttachment->setStoreAction(!bMemoryless ? MTL::StoreActionUnknown : NewColorStore[RenderTargetIndex])
654         Записывает в SampleCount значение 1
657       Вызывает ColorAttachment->setLevel(RenderTargetView.MipIndex)
658       Если (Surface.GetDesc().IsTexture3D())
660         Вызывает ColorAttachment->setSlice(0)
661         Вызывает ColorAttachment->setDepthPlane(ArraySliceIndex)
663       Иначе
665         Вызывает ColorAttachment->setSlice(ArraySliceIndex)
668       Вызывает ColorAttachment->setLoadAction(GetMetalRTLoadAction(HighLevelLoadAction))
670       Обновляет bNeedsClear операцией |= с (ColorAttachment->loadAction() == MTL::LoadActionClear)
672       Объявляет — const FClearValueBinding& ClearValue = RenderPassInfo.ColorRenderTargets[RenderTargetIndex].RenderTarget->GetClearBinding();
673       Если (ClearValue.ColorBinding == EClearBinding::EColorBound)
675         Объявляет — const FLinearColor& ClearColor = ClearValue.GetClearColor();
676         Вызывает ColorAttachment->setClearColor(MTL::ClearColor(ClearColor.R, ClearColor.G, ClearColor.B, ClearColor.A))
679       Записывает в bHasValidRenderTarget значение true
680       Записывает в bHasValidColorTarget значение true
682     Иначе
684       Вызывает ColorTargets[RenderTargetIndex].SafeRelease()
685       Вызывает ResolveTargets[RenderTargetIndex].SafeRelease()
689   Записывает в RenderTargetArraySize значение 1
691   Если (ArrayTargets)
693     Если (!Device.SupportsFeature(EMetalFeaturesLayeredRendering))
695       Вызывает METAL_FATAL_ASSERT(ArrayRenderLayers != 1, TEXT("Layered rendering is unsupported on this device (%d)."), ArrayRenderLayers)
697     Ветка препроцессора — #if PLATFORM_MAC
698       Операция — else { METAL_FATAL_ASSERT(ArrayTargets == BoundTargets, TEXT("All color render targets must be layered when performing multi-layered rendering under Metal (%d != %d)."), ArrayTargets, BoundTargets)
701       Записывает в RenderTargetArraySize значение ArrayRenderLayers
702       Вызывает RenderPass->setRenderTargetArrayLength(ArrayRenderLayers)
703       Фрагмент с неоднозначным синтаксисом — }
708   Объявляет — uint8 DepthFormatKey = 0;
709   Объявляет — uint8 StencilFormatKey = 0;
712   Если (RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget != nullptr)
714     Объявляет — FMetalSurface& Surface = *GetMetalSurfaceFromRHITexture(RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget);
716     Выбор ветви — switch(Surface.GetDesc().Dimension)
718       Ветка ETextureDimension::Texture2DArray
719       Ветка ETextureDimension::Texture3D
720       Ветка ETextureDimension::TextureCube
721       Ветка ETextureDimension::TextureCubeArray
722         Записывает в ArrayRenderLayers значение Surface.GetNumFaces()
723         Выходит из ближайшего цикла или switch — break;
724       Ветка default
725         Записывает в ArrayRenderLayers значение 1
726         Выходит из ближайшего цикла или switch — break;
728     Если (!ArrayTargets && ArrayRenderLayers > 1)
730       Вызывает METAL_FATAL_ASSERT(Device.SupportsFeature(EMetalFeaturesLayeredRendering), TEXT("Layered rendering is unsupported on this device (%d)."), ArrayRenderLayers)
731       Ветка препроцессора — #if PLATFORM_MAC
732         Записывает в RenderTargetArraySize значение ArrayRenderLayers
733         Вызывает RenderPass->setRenderTargetArrayLength(ArrayRenderLayers)
737     Если (!bFramebufferSizeSet)
739       Записывает в bFramebufferSizeSet значение true
740       Записывает в FrameBufferSize.width значение Surface.GetDesc().Extent.X
741       Записывает в FrameBufferSize.height значение Surface.GetDesc().Extent.Y
743     Иначе
745       Записывает в FrameBufferSize.width значение FMath::Min(FrameBufferSize.width, (CGFloat)Surface.GetDesc().Extent.X)
746       Записывает в FrameBufferSize.height значение FMath::Min(FrameBufferSize.height, (CGFloat)Surface.GetDesc().Extent.Y)
749     Объявляет — EPixelFormat DepthStencilPixelFormat = RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget->GetFormat();
751     Объявляет — MTL::Texture* DepthTexture = nullptr;
752     Объявляет — MTL::Texture* StencilTexture = nullptr;
754     Объявляет — const bool bSupportSeparateMSAAResolve = FMetalCommandQueue::SupportsSeparateMSAAAndResolveTarget();
755     Объявляет — uint32 DepthSampleCount = (Surface.MSAATexture ? Surface.MSAATexture->sampleCount() : Surface.Texture->sampleCount());
756     Объявляет — bool bDepthStencilSampleCountMismatchFixup = false;
757     Записывает в DepthTexture значение Surface.MSAATexture ? Surface.MSAATexture.get() : Surface.Texture.get()
758     Если (SampleCount == 0)
760       Записывает в SampleCount значение DepthSampleCount
762     Иначе
762       Если (SampleCount != DepthSampleCount)
764         Объявляет — static bool bLogged = false;
765         Если (!bSupportSeparateMSAAResolve)
768           Записывает в DepthTexture значение Surface.Texture.get()
769           Записывает в bDepthStencilSampleCountMismatchFixup значение true
770           Записывает в DepthSampleCount значение 1
772         Иначе
772           Если (!bLogged)
774             Вызывает UE_LOGF(LogMetal, Error, "If we support separate targets the high level should always give us matching counts")
775             Записывает в bLogged значение true
779     Если (DepthStencilPixelFormat == PF_X24_G8 || DepthStencilPixelFormat == PF_DepthStencil)
781       Записывает в StencilTexture значение DepthTexture
784     Объявляет — float DepthClearValue = 0.0f;
785     Объявляет — uint32 StencilClearValue = 0;
786     Объявляет — const FClearValueBinding& ClearValue = RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget->GetClearBinding();
787     Если (ClearValue.ColorBinding == EClearBinding::EDepthStencilBound)
789       Вызывает ClearValue.GetDepthStencil(DepthClearValue, StencilClearValue)
791     Иначе
791       Если (!ArrayTargets && ArrayRenderLayers > 1)
793         Записывает в DepthClearValue значение 1.0f
796     Объявляет — bool const bCombinedDepthStencilUsingStencil = (DepthTexture && (MTL::PixelFormat)DepthTexture->pixelFormat() != MTL::PixelFormatDepth32Float && RenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingStencil());
797     Объявляет — bool const bUsingDepth = (RenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingDepth() || (bCombinedDepthStencilUsingStencil));
798     Если (DepthTexture && bUsingDepth)
800       Объявляет — MTL::RenderPassDepthAttachmentDescriptor* DepthAttachment = MTL::RenderPassDepthAttachmentDescriptor::alloc()->init();
801       Вызывает check(DepthAttachment)
803       Записывает в DepthFormatKey значение Surface.FormatKey
805       Объявляет — ERenderTargetActions DepthActions = GetDepthActions(RenderPassInfo.DepthStencilRenderTarget.Action);
806       Объявляет — ERenderTargetLoadAction DepthLoadAction = GetLoadAction(DepthActions);
807       Объявляет — ERenderTargetStoreAction DepthStoreAction = GetStoreAction(DepthActions);
810       Вызывает DepthAttachment->setTexture(DepthTexture)
811       Вызывает DepthAttachment->setLoadAction(GetMetalRTLoadAction(DepthLoadAction))
813       Обновляет bNeedsClear операцией |= с (DepthAttachment->loadAction() == MTL::LoadActionClear)
815       Объявляет — ERenderTargetStoreAction HighLevelStoreAction = (Surface.MSAATexture && !bDepthStencilSampleCountMismatchFixup) ? ERenderTargetStoreAction::EMultisampleResolve : DepthStoreAction;
816       Если (bUsingDepth && (HighLevelStoreAction == ERenderTargetStoreAction::ENoAction || bDepthStencilSampleCountMismatchFixup))
818         Если (DepthSampleCount > 1)
820           Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::EMultisampleResolve
822         Иначе
824           Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::EStore
828       Объявляет — const bool bSupportsMSAADepthResolve = Device.SupportsFeature(EMetalFeaturesMSAADepthResolve);
829       Объявляет — bool bDepthTextureMemoryless = false;
830       Ветка препроцессора — #if PLATFORM_IOS
831         Записывает в bDepthTextureMemoryless значение DepthTexture->storageMode() == MTL::StorageModeMemoryless
832         Если (bDepthTextureMemoryless)
834           Вызывает DepthAttachment->setLoadAction(MTL::LoadActionClear)
836           Если (bSupportsMSAADepthResolve && Surface.MSAATexture && DepthStoreAction == ERenderTargetStoreAction::EMultisampleResolve)
838             Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::EMultisampleResolve
840           Иначе
842             Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::ENoAction
845         Иначе
847           Записывает в HighLevelStoreAction значение DepthStoreAction
852       Записывает в NewDepthStore значение !Surface.MSAATexture || bSupportsMSAADepthResolve ? GetMetalRTStoreAction(Device, HighLevelStoreAction) : MTL::StoreActionDontCare
853       Объявляет — MTL::StoreAction FinalStoreAction = !bDepthTextureMemoryless && Surface.MSAATexture && GRHIDeviceId > 2 ? MTL::StoreActionUnknown : NewDepthStore;
854       Записывает в FinalStoreAction значение ConditionalOverrideStoreAction(FinalStoreAction, true, !!Surface.MSAATexture)
855       Вызывает DepthAttachment->setStoreAction(FinalStoreAction)
856       Вызывает DepthAttachment->setClearDepth(DepthClearValue)
857       Вызывает check(SampleCount > 0)
859       Если (Surface.MSAATexture && bSupportsMSAADepthResolve && DepthAttachment->storeAction() != MTL::StoreActionDontCare)
861         Если (!bDepthStencilSampleCountMismatchFixup)
863           Вызывает DepthAttachment->setResolveTexture(Surface.MSAAResolveTexture ? Surface.MSAAResolveTexture.get() : Surface.Texture.get())
865         Ветка препроцессора — #if PLATFORM_MAC
868           Ветка препроцессора — #else
869             Вызывает DepthAttachment->setDepthResolveFilter(MTL::MultisampleDepthResolveFilterMax)
873       Записывает в bHasValidRenderTarget значение true
876       Вызывает RenderPass->setDepthAttachment(DepthAttachment)
877       Вызывает DepthAttachment->release()
882     Объявляет — bool const bCombinedDepthStencilUsingDepth = RenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingDepth();
883     Объявляет — bool const bUsingStencil = RenderPassInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingStencil() || (bCombinedDepthStencilUsingDepth);
885     Если (StencilTexture && bUsingStencil)
887       Объявляет — MTL::RenderPassStencilAttachmentDescriptor* StencilAttachment = MTL::RenderPassStencilAttachmentDescriptor::alloc()->init();
889       Записывает в StencilFormatKey значение Surface.FormatKey
891       Объявляет — ERenderTargetActions StencilActions = GetStencilActions(RenderPassInfo.DepthStencilRenderTarget.Action);
892       Объявляет — ERenderTargetLoadAction StencilLoadAction = GetLoadAction(StencilActions);
893       Объявляет — ERenderTargetStoreAction StencilStoreAction = GetStoreAction(StencilActions);
896       Вызывает StencilAttachment->setTexture(StencilTexture)
897       Вызывает StencilAttachment->setLoadAction(GetMetalRTLoadAction(StencilLoadAction))
899       Обновляет bNeedsClear операцией |= с (StencilAttachment->loadAction() == MTL::LoadActionClear)
901       Объявляет — ERenderTargetStoreAction HighLevelStoreAction = StencilStoreAction;
902       Если (bUsingStencil && (HighLevelStoreAction == ERenderTargetStoreAction::ENoAction || bDepthStencilSampleCountMismatchFixup))
904         Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::EStore
907       Объявляет — bool bStencilMemoryless = false;
908       Ветка препроцессора — #if PLATFORM_IOS
909         Если (StencilTexture->storageMode() == MTL::StorageModeMemoryless)
911           Записывает в bStencilMemoryless значение true
912           Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::ENoAction
913           Вызывает StencilAttachment->setLoadAction(MTL::LoadActionClear)
915         Иначе
917           Записывает в HighLevelStoreAction значение StencilStoreAction
923       Записывает в NewStencilStore значение (StencilTexture->sampleCount() == 1 || GetMetalRTStoreAction(Device, ERenderTargetStoreAction::EMultisampleResolve) == MTL::StoreActionStoreAndMultisampleResolve) ? GetMetalRTStoreAction(Device, HighLevelStoreAction) : MTL::StoreActionDontCare
925       Объявляет — bool bStoreAction = !bStencilMemoryless && StencilTexture->sampleCount() > 1 && GRHIDeviceId > 2;
926       Вызывает StencilAttachment->setStoreAction(bStoreAction ? MTL::StoreActionUnknown : NewStencilStore)
927       Вызывает StencilAttachment->setClearStencil(StencilClearValue)
929       Если (SampleCount == 0)
931         Записывает в SampleCount значение StencilAttachment->texture()->sampleCount()
934       Записывает в bHasValidRenderTarget значение true
937       Вызывает RenderPass->setStencilAttachment(StencilAttachment)
939       Вызывает StencilAttachment->release()
945   Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; ++i)
947     Записывает в ColorStore[i] значение NewColorStore[i]
949   Записывает в DepthStore значение NewDepthStore
950   Записывает в StencilStore значение NewStencilStore
953   Если (SampleCount == 0)
955     Записывает в SampleCount значение 1
958   Записывает в bIsRenderTargetActive значение bHasValidRenderTarget
961   Если (bHasValidRenderTarget)
964     Записывает в DepthStencilSurface значение RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget
965     Записывает в DepthStencilResolve значение RenderPassInfo.DepthStencilRenderTarget.ResolveTarget
967   Иначе
969     Вызывает DepthStencilSurface.SafeRelease()
970     Вызывает DepthStencilResolve.SafeRelease()
973   Записывает в RenderPassDesc значение RenderPass
975   Записывает в bNeedsSet значение true
978 Возвращает bNeedsSet
```

<a id="sym-1169068"></a>

## FMetalStateCache::InvalidateRenderTargets

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 981 · function

```
void FMetalStateCache::InvalidateRenderTargets(void)
```

AST · строки 981–986

```
983 Записывает в bHasValidRenderTarget значение false
984 Записывает в bHasValidColorTarget значение false
985 Записывает в bIsRenderTargetActive значение false
```

<a id="sym-1169069"></a>

## FMetalStateCache::SetRenderTargetsActive

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 988 · function

```
void FMetalStateCache::SetRenderTargetsActive(bool const bActive)
```

Выполняет присваивание bIsRenderTargetActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 988–991

```
990 Записывает в bIsRenderTargetActive значение bActive
```

<a id="sym-1169070"></a>

## MTLViewportEqual

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 993 · function

```
bool MTLViewportEqual(MTL::Viewport const & Left,MTL::Viewport const & Right)
```

AST · строки 993–1001

```
995 Возвращает FMath::IsNearlyEqual(Left.originX, Right.originX) && FMath::IsNearlyEqual(Left.originY, Right.originY) && FMath::IsNearlyEqual(Left.width, Right.width) && FMath::IsNearlyEqual(Left.height, Right.height) && FMath::IsNearlyEqual(Left.znear, Right.znear) && FMath::IsNearlyEqual(Left.zfar, Right.zfar)
```

<a id="sym-1169071"></a>

## FMetalStateCache::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1003 · function

```
void FMetalStateCache::SetViewport(const MTL::Viewport & InViewport)
```

AST · строки 1003–1022

```
1005 Если (!MTLViewportEqual(Viewport[0], InViewport))
1007   Записывает в Viewport[0] значение InViewport
1009   Обновляет RasterBits операцией |= с EMetalRenderFlagViewport
1012 Записывает в ActiveViewports значение 1
1014 Объявляет — MTL::ScissorRect Rect;
1016 Записывает в Rect.x значение InViewport.originX
1017 Записывает в Rect.y значение InViewport.originY
1018 Записывает в Rect.width значение InViewport.width
1019 Записывает в Rect.height значение InViewport.height
1021 Вызывает SetScissorRect(false, Rect)
```

<a id="sym-1169072"></a>

## FMetalStateCache::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1024 · function

```
void FMetalStateCache::SetViewport(uint32 Index,const MTL::Viewport & InViewport)
```

AST · строки 1024–1048

```
1026 Вызывает check(Index < ML_MaxViewports)
1028 Если (!MTLViewportEqual(Viewport[Index], InViewport))
1030   Записывает в Viewport[Index] значение InViewport
1032   Обновляет RasterBits операцией |= с EMetalRenderFlagViewport
1036 Записывает в ActiveViewports значение Index + 1
1041 Объявляет — MTL::ScissorRect Rect;
1042 Записывает в Rect.x значение InViewport.originX
1043 Записывает в Rect.y значение InViewport.originY
1044 Записывает в Rect.width значение InViewport.width
1045 Записывает в Rect.height значение InViewport.height
1046 Вызывает SetScissorRect(Index, false, Rect)
```

<a id="sym-1169073"></a>

## FMetalStateCache::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1050 · function

```
void FMetalStateCache::SetScissorRect(uint32 Index,bool const bEnable,MTL::ScissorRect const & Rect)
```

AST · строки 1050–1061

```
1052 Вызывает check(Index < ML_MaxViewports)
1053 Если (!MTLScissorRectEqual(Scissor[Index], Rect))
1056   Записывает в Scissor[Index] значение Rect
1057   Обновляет RasterBits операцией |= с EMetalRenderFlagScissorRect
1060 Записывает в ActiveScissors значение Index + 1
```

<a id="sym-1169074"></a>

## FMetalStateCache::SetViewports

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1063 · function

```
void FMetalStateCache::SetViewports(const MTL::Viewport InViewport[],uint32 Count)
```

AST · строки 1063–1080

```
1065 Вызывает check(Count >= 1 && Count < ML_MaxViewports)
1068 Если (ActiveViewports != Count)
1070   Обновляет RasterBits операцией |= с EMetalRenderFlagViewport
1071   Обновляет RasterBits операцией |= с EMetalRenderFlagScissorRect
1074 Цикл — for (uint32 i = 0; i < Count; i++)
1076   Вызывает SetViewport(i, InViewport[i])
1079 Записывает в ActiveViewports значение Count
```

<a id="sym-1169075"></a>

## FMetalStateCache::SetVertexStream

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1082 · function

```
void FMetalStateCache::SetVertexStream(uint32 const Index,FMetalBufferPtr Buffer,FMetalBufferData * Bytes,uint32 const Offset,uint32 const Length)
```

AST с фрагментами · строки 1082–1139

```
1084 Вызывает check(Index < MaxVertexElementCount)
1085 Вызывает check(UNREAL_TO_METAL_BUFFER_INDEX(Index) < MaxMetalStreams)
1087 Если (Buffer)
1089   Записывает в VertexBuffers[Index].Buffer значение Buffer
1091 Иначе
1093   Записывает в VertexBuffers[Index].Buffer значение nullptr
1095 Записывает в VertexBuffers[Index].Offset значение 0
1096 Записывает в VertexBuffers[Index].Bytes значение Bytes
1097 Записывает в VertexBuffers[Index].Length значение Length
1098 Ветка препроцессора — #if METAL_RHI_RAYTRACING
1099   Записывает в VertexBuffers[Index].AccelerationStructure значение nullptr
1102 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1103   Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1105   Если (IsMetalBindlessEnabled())
1108     Если (Buffer || Bytes)
1110       Если (Bytes != nil)
1112         Объявляет — uint8 const* BytesWithOffset = (((uint8 const*)VertexBuffers[Index].Bytes->Data) + Offset);
1113         Объявляет — uint32 Len = VertexBuffers[Index].Bytes->Len - Offset;
1115         Объявляет — FMetalBufferPtr SideBuffer = IRSideUploadToBuffer(BytesWithOffset, Len);
1116         Вызывает CacheOrSkipResourceResidencyUpdate(SideBuffer->GetMTLBuffer(), EMetalShaderStages::Vertex, true)
1118         Записывает в VertexBufferVAs[Index].addr значение SideBuffer->GetGPUAddress()
1119         Записывает в VertexBufferVAs[Index].length значение Length
1121       Иначе
1123         Записывает в VertexBufferVAs[Index].addr значение VertexBuffers[Index].Buffer->GetGPUAddress() + Offset
1124         Записывает в VertexBufferVAs[Index].length значение Length
1125         Вызывает CacheOrSkipResourceResidencyUpdate(VertexBuffers[Index].Buffer->GetMTLBuffer(), EMetalShaderStages::Vertex, true)
1128     Иначе
1130       Записывает в VertexBufferVAs[Index].addr значение 0
1131       Записывает в VertexBufferVAs[Index].length значение 0
1134   Фрагмент с неоднозначным синтаксисом — else
1137 Вызывает SetShaderBuffer(EMetalShaderStages::Vertex, VertexBuffers[Index].Buffer, Bytes, Offset, Length, UNREAL_TO_METAL_BUFFER_INDEX(Index), MTL::ResourceUsageRead)
```

<a id="sym-1169076"></a>

## FMetalStateCache::GetVertexBufferSize

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1141 · function

```
uint32 FMetalStateCache::GetVertexBufferSize(uint32 const Index)
```

AST · строки 1141–1146

```
1143 Вызывает check(Index < MaxVertexElementCount)
1144 Вызывает check(UNREAL_TO_METAL_BUFFER_INDEX(Index) < MaxMetalStreams)
1145 Возвращает VertexBuffers[Index].Length
```

<a id="sym-1169077"></a>

## FMetalStateCache::SetGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1148 · function

```
void FMetalStateCache::SetGraphicsPipelineState(FMetalGraphicsPipelineState * State)
```

AST с фрагментами · строки 1148–1212

```
1150 Если (GraphicsPSO != State)
1152   Записывает в GraphicsPSO значение State
1154   Записывает в DirtyUniformBuffers[EMetalShaderStages::Vertex] значение 0xffffffff
1155   Записывает в DirtyUniformBuffers[EMetalShaderStages::Pixel] значение 0xffffffff
1156   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1157     Записывает в DirtyUniformBuffers[EMetalShaderStages::Geometry] значение 0xffffffff
1159   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1160     Записывает в DirtyUniformBuffers[EMetalShaderStages::Mesh] значение 0xffffffff
1161     Записывает в DirtyUniformBuffers[EMetalShaderStages::Amplification] значение 0xffffffff
1164   Обновляет PipelineBits операцией |= с EMetalPipelineFlagPipelineState
1166   Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelResetOnBind)
1168     Цикл — for (uint32 i = 0; i < EMetalShaderStages::Num; i++)
1170       Записывает в ShaderBuffers[i].Bound значение UINT32_MAX
1171       Записывает в ShaderTextures[i].Bound значение FMETALTEXTUREMASK_MAX
1172       Записывает в ShaderSamplers[i].Bound значение UINT16_MAX
1176   Вызывает SetDepthStencilState(State->DepthStencilState)
1177   Вызывает SetRasterizerState(State->RasterizerState)
1179   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1180     Если (State->MeshShader)
1182       Перебор — for (const auto& PackedGlobalArray : State->MeshShader->Bindings.PackedGlobalArrays)
1184         Вызывает ShaderParameters[EMetalShaderStages::Mesh].PrepareGlobalUniforms(CrossCompiler::PackedTypeNameToTypeIndex(PackedGlobalArray.TypeName), PackedGlobalArray.Size)
1187       Если (State->AmplificationShader)
1189         Перебор — for (const auto& PackedGlobalArray : State->AmplificationShader->Bindings.PackedGlobalArrays)
1191           Вызывает ShaderParameters[EMetalShaderStages::Amplification].PrepareGlobalUniforms(CrossCompiler::PackedTypeNameToTypeIndex(PackedGlobalArray.TypeName), PackedGlobalArray.Size)
1195     Иначе
1195       Если (State->VertexShader)
1195         Операция — 
1198   Перебор — for (const auto& PackedGlobalArray : State->VertexShader->Bindings.PackedGlobalArrays)
1200     Вызывает ShaderParameters[EMetalShaderStages::Vertex].PrepareGlobalUniforms(CrossCompiler::PackedTypeNameToTypeIndex(PackedGlobalArray.TypeName), PackedGlobalArray.Size)
1204   Если (State->PixelShader)
1206     Перебор — for (const auto& PackedGlobalArray : State->PixelShader->Bindings.PackedGlobalArrays)
1208       Вызывает ShaderParameters[EMetalShaderStages::Pixel].PrepareGlobalUniforms(CrossCompiler::PackedTypeNameToTypeIndex(PackedGlobalArray.TypeName), PackedGlobalArray.Size)
```

<a id="sym-1169078"></a>

## FMetalStateCache::GetPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1214 · function

```
FMetalShaderPipeline * FMetalStateCache::GetPipelineState() const
```

AST · строки 1214–1217

```
1216 Возвращает GraphicsPSO->GetPipeline().Get()
```

<a id="sym-1169079"></a>

## FMetalStateCache::GetPrimitiveType

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1219 · function

```
EPrimitiveType FMetalStateCache::GetPrimitiveType()
```

AST · строки 1219–1223

```
1221 Вызывает check(IsValidRef(GraphicsPSO))
1222 Возвращает GraphicsPSO->GetPrimitiveType()
```

<a id="sym-1169080"></a>

## FMetalStateCache::BindUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1225 · function

```
void FMetalStateCache::BindUniformBuffer(EMetalShaderStages const Freq,uint32 const BufferIndex,FRHIUniformBuffer * BufferRHI)
```

AST · строки 1225–1234

```
1227 Вызывает check(BufferIndex < ML_MaxBuffers)
1228 Если (BoundUniformBuffers[Freq][BufferIndex] != BufferRHI)
1230   Вызывает ActiveUniformBuffers.Add(BufferRHI)
1231   Записывает в BoundUniformBuffers[Freq][BufferIndex] значение BufferRHI
1232   Обновляет DirtyUniformBuffers[Freq] операцией |= с 1 << BufferIndex
```

<a id="sym-1169081"></a>

## FMetalStateCache::SetVisibilityResultMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1236 · function

```
void FMetalStateCache::SetVisibilityResultMode(MTL::VisibilityResultMode const Mode,NS::UInteger const Offset)
```

AST · строки 1236–1245

```
1238 Если (VisibilityMode != Mode || VisibilityOffset != Offset)
1240   Записывает в VisibilityMode значение Mode
1241   Записывает в VisibilityOffset значение Offset
1243   Обновляет RasterBits операцией |= с EMetalRenderFlagVisibilityResultMode
```

<a id="sym-1169082"></a>

## FMetalStateCache::ConditionalUpdateBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1247 · function

```
void FMetalStateCache::ConditionalUpdateBackBuffer(FMetalSurface & Surface)
```

AST · строки 1247–1259

```
1250 Если (EnumHasAnyFlags(Surface.GetDesc().Flags, TexCreate_Presentable))
1253   Если (Surface.Texture.get() == nullptr)
1256     Вызывает Surface.GetDrawableTexture()
```

<a id="sym-1169083"></a>

## FMetalStateCache::NeedsToSetRenderTarget

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1261 · function

```
bool FMetalStateCache::NeedsToSetRenderTarget(const FRHIRenderPassInfo & InRenderPassInfo)
```

AST · строки 1261–1384

```
1264 Объявляет — uint32 CurrentNumColorRenderTargets = RenderPassInfo.GetNumColorRenderTargets();
1265 Объявляет — uint32 NewNumColorRenderTargets = InRenderPassInfo.GetNumColorRenderTargets();
1268 Объявляет — bool bAllChecksPassed = GetHasValidRenderTarget() && bIsRenderTargetActive && CurrentNumColorRenderTargets == NewNumColorRenderTargets && (InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget == RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget);
1272 Если (bAllChecksPassed)
1274   Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < NewNumColorRenderTargets; RenderTargetIndex++)
1276     Объявляет — const FRHIRenderPassInfo::FColorEntry& RenderTargetView = InRenderPassInfo.ColorRenderTargets[RenderTargetIndex];
1277     Объявляет — const FRHIRenderPassInfo::FColorEntry& PreviousRenderTargetView = RenderPassInfo.ColorRenderTargets[RenderTargetIndex];
1280     Если (RenderTargetView.RenderTarget != PreviousRenderTargetView.RenderTarget || RenderTargetView.ResolveTarget != PreviousRenderTargetView.ResolveTarget || RenderTargetView.MipIndex != PreviousRenderTargetView.MipIndex || RenderTargetView.ArraySlice != PreviousRenderTargetView.ArraySlice)
1285       Записывает в bAllChecksPassed значение false
1286       Выходит из ближайшего цикла или switch — break;
1295     Если (GetLoadAction(RenderTargetView.Action) == ERenderTargetLoadAction::EClear)
1297       Записывает в bAllChecksPassed значение false
1298       Выходит из ближайшего цикла или switch — break;
1312   Если (InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget && (GetLoadAction(GetDepthActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) == ERenderTargetLoadAction::EClear || GetLoadAction(GetStencilActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) == ERenderTargetLoadAction::EClear))
1314     Записывает в bAllChecksPassed значение false
1317   Если (InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget && (GetStoreAction(GetDepthActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) > GetStoreAction(GetDepthActions(RenderPassInfo.DepthStencilRenderTarget.Action)) || GetStoreAction(GetStencilActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) > GetStoreAction(GetStencilActions(RenderPassInfo.DepthStencilRenderTarget.Action))))
1320     Объявляет — MTL::StoreAction NewDepthStore = DepthStore;
1321     Объявляет — MTL::StoreAction NewStencilStore = StencilStore;
1322     Если (GetStoreAction(GetDepthActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) > GetStoreAction(GetDepthActions(RenderPassInfo.DepthStencilRenderTarget.Action)))
1324       Если (RenderPassDesc->depthAttachment()->texture())
1326         Объявляет — FMetalSurface& Surface = *GetMetalSurfaceFromRHITexture(RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget);
1328         Объявляет — const uint32 DepthSampleCount = (Surface.MSAATexture ? Surface.MSAATexture->sampleCount() : Surface.Texture->sampleCount());
1329         Объявляет — bool const bDepthStencilSampleCountMismatchFixup = (SampleCount != DepthSampleCount);
1331         Объявляет — ERenderTargetStoreAction HighLevelStoreAction = (Surface.MSAATexture && !bDepthStencilSampleCountMismatchFixup) ? ERenderTargetStoreAction::EMultisampleResolve : GetStoreAction(GetDepthActions(RenderPassInfo.DepthStencilRenderTarget.Action));
1333         Ветка препроцессора — #if PLATFORM_IOS
1334           Объявляет — MTLTexturePtr Tex = Surface.MSAATexture ? Surface.MSAATexture : Surface.Texture;
1335           Если (Tex->storageMode() == MTL::StorageModeMemoryless)
1337             Записывает в HighLevelStoreAction значение ERenderTargetStoreAction::ENoAction
1341         Записывает в NewDepthStore значение GetMetalRTStoreAction(Device, HighLevelStoreAction)
1343       Иначе
1345         Записывает в bAllChecksPassed значение false
1349     Если (GetStoreAction(GetStencilActions(InRenderPassInfo.DepthStencilRenderTarget.Action)) > GetStoreAction(GetStencilActions(RenderPassInfo.DepthStencilRenderTarget.Action)))
1351       Если (RenderPassDesc->stencilAttachment()->texture())
1353         Записывает в NewStencilStore значение GetMetalRTStoreAction(Device, GetStoreAction(GetStencilActions(RenderPassInfo.DepthStencilRenderTarget.Action)))
1354         Ветка препроцессора — #if PLATFORM_IOS
1355           Если (RenderPassDesc->stencilAttachment()->texture()->storageMode() == MTL::StorageModeMemoryless)
1357             Записывает в NewStencilStore значение GetMetalRTStoreAction(Device, ERenderTargetStoreAction::ENoAction)
1361       Иначе
1363         Записывает в bAllChecksPassed значение false
1367     Если (bAllChecksPassed)
1369       Записывает в DepthStore значение NewDepthStore
1370       Записывает в StencilStore значение NewStencilStore
1377 Если (NewNumColorRenderTargets == 1 && InRenderPassInfo.ColorRenderTargets[0].RenderTarget == nullptr && InRenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget == nullptr)
1380   Записывает в bAllChecksPassed значение true
1383 Возвращает bAllChecksPassed == false
```

<a id="sym-1169084"></a>

## FMetalStateCache::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1386 · function

```
void FMetalStateCache::SetShaderBuffer(EMetalShaderStages const Frequency,FMetalBufferPtr Buffer,FMetalBufferData * const Bytes,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger const Index,MTL::ResourceUsage const Usage,EPixelFormat const Format,NS::UInteger const ElementRowPitch,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> ReferencedResources)
```

AST · строки 1386–1435

```
1399 Вызывает check(Frequency < EMetalShaderStages::Num)
1400 Вызывает check(Index < ML_MaxBuffers)
1402 Объявляет — FMetalBufferBindings& StageBufferBindings = ShaderBuffers[Frequency];
1403 Объявляет — FMetalBufferBinding& CurrentBufferBinding = StageBufferBindings.Buffers[Index];
1405 Если (CurrentBufferBinding.Buffer != Buffer || CurrentBufferBinding.Bytes != Bytes || CurrentBufferBinding.Offset != Offset || CurrentBufferBinding.Length != Length || CurrentBufferBinding.ElementRowPitch != ElementRowPitch || CurrentBufferBinding.Usage != Usage || StageBufferBindings.Formats[Index] != Format)
1413   Записывает в CurrentBufferBinding.Buffer значение Buffer
1414   Записывает в CurrentBufferBinding.Bytes значение Bytes
1415   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1416     Записывает в CurrentBufferBinding.AccelerationStructure значение nullptr
1418   Записывает в CurrentBufferBinding.ReferencedResources значение ReferencedResources
1419   Записывает в CurrentBufferBinding.Offset значение Offset
1420   Записывает в CurrentBufferBinding.Length значение Length
1421   Записывает в CurrentBufferBinding.ElementRowPitch значение ElementRowPitch
1422   Записывает в CurrentBufferBinding.Usage значение Usage
1424   Записывает в StageBufferBindings.Formats[Index] значение Format
1426   Если (Buffer || Bytes)
1428     Обновляет StageBufferBindings.Bound операцией |= с (1 << Index)
1430   Иначе
1432     Обновляет StageBufferBindings.Bound операцией &= с ~(1 << Index)
```

<a id="sym-1169085"></a>

## FMetalStateCache::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1438 · function

```
void FMetalStateCache::SetShaderBuffer(EMetalShaderStages const Frequency,FMetalAccelerationStructure * AccelerationStructure,NS::UInteger const Index,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> ReferencedResources)
```

AST · строки 1438–1467

```
1440 Вызывает check(Frequency < EMetalShaderStages::Num)
1441 Вызывает check(Index < ML_MaxBuffers)
1443 Объявляет — FMetalBufferBindings& StageBufferBindings = ShaderBuffers[Frequency];
1444 Объявляет — FMetalBufferBinding& CurrentBufferBinding = StageBufferBindings.Buffers[Index];
1446 Если (CurrentBufferBinding.AccelerationStructure != AccelerationStructure)
1448   Записывает в CurrentBufferBinding.AccelerationStructure значение AccelerationStructure
1449   Записывает в CurrentBufferBinding.Buffer значение nullptr
1450   Записывает в CurrentBufferBinding.Bytes значение nullptr
1451   Записывает в CurrentBufferBinding.ReferencedResources значение ReferencedResources
1452   Записывает в CurrentBufferBinding.Offset значение 0
1453   Записывает в CurrentBufferBinding.Length значение 0
1454   Записывает в CurrentBufferBinding.Usage значение MTL::ResourceUsage(0)
1456   Записывает в StageBufferBindings.Formats[Index] значение PF_Unknown
1458   Если (AccelerationStructure)
1460     Обновляет StageBufferBindings.Bound операцией |= с (1 << Index)
1462   Иначе
1464     Обновляет StageBufferBindings.Bound операцией &= с ~(1 << Index)
```

<a id="sym-1169086"></a>

## FMetalStateCache::CacheHeapResidency

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1472 · function

```
void FMetalStateCache::CacheHeapResidency(MTL::Heap * InHeap,EMetalShaderStages const Frequency)
```

AST · строки 1472–1475

```
1474 Вызывает HeapsUsedByStage[Frequency].Add(InHeap)
```

<a id="sym-1169087"></a>

## FMetalStateCache::CacheOrSkipResourceResidencyUpdate

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1477 · function

```
void FMetalStateCache::CacheOrSkipResourceResidencyUpdate(MTL::Resource * InResource,EMetalShaderStages const Frequency,bool bReadOnly,bool bForceUseResource)
```

AST · строки 1477–1493

```
1479 Объявляет — bool bAlreadyInSet = false;
1480 Если (!bForceUseResource && bReadOnly && InResource->heap())
1482   Вызывает HeapsUsedByStage[Frequency].Add(InResource->heap(), &bAlreadyInSet)
1484 Иначе
1486   Объявляет — TSet<MTL::Resource*>& StageResources = bReadOnly ? ROResourcesByStage[Frequency] : RWResourcesByStage[Frequency];
1488   Если (!StageResources.Contains(InResource))
1490     Вызывает StageResources.Add(InResource)
```

<a id="sym-1169088"></a>

## FMetalStateCache::IRMakeSRVResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1495 · function

```
void FMetalStateCache::IRMakeSRVResident(EMetalShaderStages const Frequency,FMetalShaderResourceView * SRV)
```

AST · строки 1495–1538

```
1497 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1499 Если (!IsMetalBindlessEnabled())
1501   Завершает вызов без значения
1504 Выбор ветви — switch (SRV->GetMetalType())
1506   Ветка FMetalResourceViewBase::EMetalType::Null
1508     Вызывает checkf(false, TEXT("Attempt to bind a null SRV."))
1509     Выходит из ближайшего цикла или switch — break;
1512   Ветка FMetalResourceViewBase::EMetalType::TextureView
1514     Объявляет — auto const& View = SRV->GetTextureView();
1515     Вызывает IRMakeTextureResident(Frequency, View.get())
1517     Выходит из ближайшего цикла или switch — break;
1519   Ветка FMetalResourceViewBase::EMetalType::BufferView
1521     Объявляет — auto const& View = SRV->GetBufferView();
1522     Вызывает CacheOrSkipResourceResidencyUpdate(View.Buffer->GetMTLBuffer(), Frequency, true)
1524     Выходит из ближайшего цикла или switch — break;
1526   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1527     Ветка FMetalResourceViewBase::EMetalType::AccelerationStructure
1529       Объявляет — FMetalAccelerationStructure* AccelerationStructure = SRV->GetAccelerationStructure();
1530       Вызывает CacheOrSkipResourceResidencyUpdate(AccelerationStructure->GetIndirectArgumentBuffer()->GetMTLBuffer(), Frequency, true)
1531       Вызывает CacheOrSkipResourceResidencyUpdate(AccelerationStructure->GetHitContributionsBuffer()->GetMTLBuffer(), Frequency, true)
1532       Вызывает CacheOrSkipResourceResidencyUpdate(AccelerationStructure->GetAccelerationStructure().get(), Frequency, true)
1534       Выходит из ближайшего цикла или switch — break;
1537 Операция — ;
```

<a id="sym-1169089"></a>

## FMetalStateCache::IRMakeUAVResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1540 · function

```
void FMetalStateCache::IRMakeUAVResident(EMetalShaderStages const Frequency,FMetalUnorderedAccessView * UAV)
```

AST · строки 1540–1598

```
1542 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1543 Если (!IsMetalBindlessEnabled())
1545   Завершает вызов без значения
1548 Выбор ветви — switch (UAV->GetMetalType())
1550   Ветка FMetalResourceViewBase::EMetalType::Null
1551     Вызывает checkf(false, TEXT("Attempt to bind a null UAV. %s"), *UAV->GetOwnerName().ToString())
1552     Выходит из ближайшего цикла или switch — break;
1554   Ветка FMetalResourceViewBase::EMetalType::TextureView
1556     Объявляет — auto const& View = UAV->GetTextureView();
1558     Если (View->buffer())
1560       Вызывает CacheOrSkipResourceResidencyUpdate(View->buffer(), Frequency, false)
1562     Иначе
1562       Если (View->parentTexture())
1564         Вызывает CacheOrSkipResourceResidencyUpdate(View->parentTexture(), Frequency, false)
1567     Вызывает CacheOrSkipResourceResidencyUpdate(View.get(), Frequency, false)
1568     Выходит из ближайшего цикла или switch — break;
1571   Ветка FMetalResourceViewBase::EMetalType::BufferView
1573     Объявляет — auto const& View = UAV->GetBufferView();
1574     Вызывает CacheOrSkipResourceResidencyUpdate(View.Buffer->GetMTLBuffer(), Frequency, false)
1576     Выходит из ближайшего цикла или switch — break;
1579   Ветка FMetalResourceViewBase::EMetalType::TextureBufferBacked
1581     Объявляет — auto const& View = UAV->GetTextureBufferBacked();
1583     Вызывает CacheOrSkipResourceResidencyUpdate(View.Buffer->GetMTLBuffer(), Frequency, false)
1584     Вызывает CacheOrSkipResourceResidencyUpdate(View.Texture.get(),Frequency, false)
1586     Выходит из ближайшего цикла или switch — break;
1589   Ветка препроцессора — #if METAL_RHI_RAYTRACING
1590     Ветка FMetalResourceViewBase::EMetalType::AccelerationStructure
1591       Вызывает checkNoEntry()
1592       Выходит из ближайшего цикла или switch — break;
1594   Ветка default
1595     Вызывает checkNoEntry()
1596     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169090"></a>

## FMetalStateCache::IRMakeTextureResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1600 · function

```
void FMetalStateCache::IRMakeTextureResident(EMetalShaderStages const Frequency,MTL::Texture * Texture)
```

AST · строки 1600–1614

```
1602 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1604 Если (Texture->buffer())
1606   Вызывает CacheOrSkipResourceResidencyUpdate(Texture->buffer(), Frequency, true)
1608 Иначе
1608   Если (Texture->parentTexture())
1610     Вызывает CacheOrSkipResourceResidencyUpdate(Texture->parentTexture(), Frequency, true, true)
1613 Вызывает CacheOrSkipResourceResidencyUpdate(Texture, Frequency, true, true)
```

<a id="sym-1169091"></a>

## FMetalStateCache::IRBindPackedUniforms

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1616 · function

```
void FMetalStateCache::IRBindPackedUniforms(EMetalShaderStages const Frequency,int32 Index,uint8 const * Bytes,const uint32 Size,FMetalBufferPtr & Buffer)
```

AST · строки 1616–1627

```
1618 Объявляет — uint64 PackedUniformsVA;
1619 Если (!Buffer)
1621   Записывает в Buffer значение IRSideUploadToBuffer(Bytes, Size)
1624 Вызывает CacheOrSkipResourceResidencyUpdate(Buffer->GetMTLBuffer(), Frequency, true)
1625 Вызывает check((uint32)Index < TopLevelABNumEntry)
1626 Записывает в CBVTable[Frequency][Index] значение Buffer->GetGPUAddress()
```

<a id="sym-1169092"></a>

## FMetalStateCache::IRBindUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1629 · function

```
void FMetalStateCache::IRBindUniformBuffer(EMetalShaderStages const Frequency,int32 Index,FMetalUniformBuffer * UB)
```

AST · строки 1629–1636

```
1631 Объявляет — FMetalBufferPtr Buffer = UB->BackingBuffer;
1632 Вызывает CacheOrSkipResourceResidencyUpdate(Buffer->GetMTLBuffer(), Frequency, true)
1634 Вызывает check((uint32)Index < TopLevelABNumEntry)
1635 Записывает в CBVTable[Frequency][Index] значение Buffer->GetGPUAddress()
```

<a id="sym-1169093"></a>

## FMetalStateCache::SetShaderTexture

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1639 · function

```
void FMetalStateCache::SetShaderTexture(EMetalShaderStages const Frequency,MTL::Texture * Texture,NS::UInteger const Index,MTL::ResourceUsage const Usage)
```

AST · строки 1639–1663

```
1641 Вызывает check(Frequency < EMetalShaderStages::Num)
1642 Вызывает check(Index < ML_MaxTextures)
1644 Ветка препроцессора — #if (PLATFORM_IOS || PLATFORM_TVOS)
1645   Вызывает UE_CLOGF(Texture->storageMode() == MTL::StorageModeMemoryless, LogMetal, Fatal, "FATAL: Attempting to bind a memoryless texture. Stage %u Index %llu Texture %ls", Frequency, Index, *NSStringToFString(Texture->description()))
1648 Если (ShaderTextures[Frequency].Textures[Index] != Texture || ShaderTextures[Frequency].Usage[Index] != Usage)
1651   Записывает в ShaderTextures[Frequency].Textures[Index] значение Texture
1652   Записывает в ShaderTextures[Frequency].Usage[Index] значение Usage
1654   Если (Texture)
1656     Обновляет ShaderTextures[Frequency].Bound операцией |= с (FMetalTextureMask(1) << FMetalTextureMask(Index))
1658   Иначе
1660     Обновляет ShaderTextures[Frequency].Bound операцией &= с ~(FMetalTextureMask(1) << FMetalTextureMask(Index))
```

<a id="sym-1169094"></a>

## FMetalStateCache::SetShaderSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1665 · function

```
void FMetalStateCache::SetShaderSamplerState(EMetalShaderStages const Frequency,FMetalSamplerState * const Sampler,NS::UInteger const Index)
```

AST · строки 1665–1687

```
1667 Вызывает check(Frequency < EMetalShaderStages::Num)
1668 Вызывает check(Index < ML_MaxSamplers)
1670 Если (ShaderSamplers[Frequency].Samplers[Index] != (Sampler ? Sampler->State : nullptr))
1672   Если (Sampler)
1674     Ветка препроцессора — #if !PLATFORM_MAC
1675       Записывает в ShaderSamplers[Frequency].Samplers[Index] значение ((Frequency == EMetalShaderStages::Vertex || Frequency == EMetalShaderStages::Compute) && Sampler->NoAnisoState) ? Sampler->NoAnisoState : Sampler->State
1676       Ветка препроцессора — #else
1677         Записывает в ShaderSamplers[Frequency].Samplers[Index] значение Sampler->State
1679     Обновляет ShaderSamplers[Frequency].Bound операцией |= с (1 << Index)
1681   Иначе
1683     Записывает в ShaderSamplers[Frequency].Samplers[Index] значение nullptr
1684     Обновляет ShaderSamplers[Frequency].Bound операцией &= с ~(1 << Index)
```

<a id="sym-1169095"></a>

## TranslateShaderStage

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1689 · function

```
EMetalShaderStages TranslateShaderStage(CrossCompiler::EShaderStage ShaderStage)
```

AST · строки 1689–1705

```
1691 Выбор ветви — switch (ShaderStage)
1693   Ветка default
1693     Вызывает checkNoEntry()
1693     Операция — [[fallthrough]];
1694   Ветка CrossCompiler::SHADER_STAGE_PIXEL
1694     Возвращает EMetalShaderStages::Pixel
1695   Ветка CrossCompiler::SHADER_STAGE_VERTEX
1695     Возвращает EMetalShaderStages::Vertex
1696   Ветка CrossCompiler::SHADER_STAGE_COMPUTE
1696     Возвращает EMetalShaderStages::Compute
1697   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1698     Ветка CrossCompiler::SHADER_STAGE_GEOMETRY
1698       Возвращает EMetalShaderStages::Geometry
1700   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1701     Ветка CrossCompiler::SHADER_STAGE_MESH
1701       Возвращает EMetalShaderStages::Mesh
1702     Ветка CrossCompiler::SHADER_STAGE_AMPLIFICATION
1702       Возвращает EMetalShaderStages::Amplification
```

<a id="sym-1169096"></a>

## FMetalStateCache::SetShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1707 · function

```
void FMetalStateCache::SetShaderResourceView(EMetalShaderStages ShaderStage,uint32 BindIndex,FMetalShaderResourceView * SRV)
```

AST · строки 1707–1739

```
1709 Если (SRV)
1711   Выбор ветви — switch (SRV->GetMetalType())
1713     Ветка FMetalResourceViewBase::EMetalType::Null
1715       Вызывает checkf(false, TEXT("Attempt to bind a null SRV."))
1716       Выходит из ближайшего цикла или switch — break;
1718     Ветка FMetalResourceViewBase::EMetalType::TextureView
1720       Вызывает SetShaderTexture(ShaderStage, SRV->GetTextureView().get(), BindIndex, MTL::ResourceUsage(MTL::ResourceUsageRead | MTL::ResourceUsageSample))
1721       Выходит из ближайшего цикла или switch — break;
1723     Ветка FMetalResourceViewBase::EMetalType::BufferView
1725       Объявляет — auto const& View = SRV->GetBufferView();
1726       Вызывает SetShaderBuffer(ShaderStage, View.Buffer, nullptr, View.Offset, View.Size, BindIndex, MTL::ResourceUsageRead)
1727       Выходит из ближайшего цикла или switch — break;
1730     Ветка препроцессора — #if METAL_RHI_RAYTRACING
1731       Ветка FMetalResourceViewBase::EMetalType::AccelerationStructure
1733         Вызывает SetShaderBuffer(ShaderStage, SRV->GetAccelerationStructure(), BindIndex, SRV->ReferencedResources)
1734         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169097"></a>

## FMetalStateCache::SetShaderUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1741 · function

```
void FMetalStateCache::SetShaderUnorderedAccessView(EMetalShaderStages ShaderStage,uint32 BindIndex,FMetalUnorderedAccessView * UAV)
```

AST · строки 1741–1786

```
1743 Если (UAV)
1745   Объявляет — MTL::ResourceUsage const Usage = MTL::ResourceUsage(MTL::ResourceUsageRead | MTL::ResourceUsageWrite);
1748   Выбор ветви — switch (UAV->GetMetalType())
1750     Ветка FMetalResourceViewBase::EMetalType::Null
1751       Вызывает checkf(false, TEXT("Attempt to bind a null UAV."))
1752       Выходит из ближайшего цикла или switch — break;
1754     Ветка FMetalResourceViewBase::EMetalType::TextureView
1756       Вызывает SetShaderTexture(ShaderStage, UAV->GetTextureView().get(), BindIndex, Usage)
1757       Выходит из ближайшего цикла или switch — break;
1759     Ветка FMetalResourceViewBase::EMetalType::BufferView
1761       Объявляет — auto const& View = UAV->GetBufferView();
1762       Вызывает SetShaderBuffer(ShaderStage, View.Buffer, nullptr, View.Offset, View.Size, BindIndex, Usage)
1763       Выходит из ближайшего цикла или switch — break;
1765     Ветка FMetalResourceViewBase::EMetalType::TextureBufferBacked
1767       Объявляет — auto const& View = UAV->GetTextureBufferBacked();
1768       Объявляет — uint32 BytesPerRow = View.Texture->bufferBytesPerRow();
1769       Объявляет — uint32 ElementsPerRow = BytesPerRow / GPixelFormats[View.Format].BlockBytes;
1771       Вызывает SetShaderBuffer(ShaderStage, View.Buffer, nullptr, View.Offset, View.Size, BindIndex, Usage, static_cast<EPixelFormat>(View.Format), ElementsPerRow)
1773       Вызывает SetShaderTexture(ShaderStage, View.Texture.get(), BindIndex, Usage)
1774       Выходит из ближайшего цикла или switch — break;
1777     Ветка препроцессора — #if METAL_RHI_RAYTRACING
1778       Ветка FMetalResourceViewBase::EMetalType::AccelerationStructure
1780         Вызывает checkNoEntry()
1781         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169098"></a>

## FMetalStateCache::SetResourcesFromTables

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1789 · function

```
void FMetalStateCache::SetResourcesFromTables(ShaderType Shader,CrossCompiler::EShaderStage ShaderStage)
```

AST с фрагментами · строки 1789–1872

```
1791 Вызывает checkSlow(Shader)
1793 Объявляет — EMetalShaderStages Frequency = TranslateShaderStage(ShaderStage);
1795 Операция — struct FUniformResourceBinder { FMetalStateCache& StateCache; EMetalShaderStages Frequency; void SetUAV(FRHIUnorderedAccessView* UAV, uint8 Index) { #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if(IsMetalBindlessEnabled()) { StateCache.IRMakeUAVResident(Frequency, static_cast<FMetalUnorderedAccessView*>(UAV)); } else #endif { StateCache.SetShaderUnorderedAccessView(Frequency, Index, static_cast<FMetalUnorderedAccessView*>(UAV)); } } void SetSRV(FRHIShaderResourceView* SRV, uint8 Index) { #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if(IsMetalBindlessEnabled()) { StateCache.IRMakeSRVResident(Frequency, static_cast<FMetalShaderResourceView*>(SRV)); } else #endif { StateCache.SetShaderResourceView(Frequency, Index, static_cast<FMetalShaderResourceView*>(SRV)); } } void SetTexture(FRHITexture* Texture, uint8 Index) { #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if(IsMetalBindlessEnabled()) { StateCache.IRMakeTextureResident(Frequency, GetMetalSurfaceFromRHITexture(Texture)->Texture.get()); } else #endif { StateCache.SetShaderTexture(Frequency, GetMetalSurfaceFromRHITexture(Texture)->Texture.get(), Index, MTL::ResourceUsage(MTL::ResourceUsageRead | MTL::ResourceUsageSample)); } } void SetSampler(FRHISamplerState* Sampler, uint8 Index) { if(!IsMetalBindlessEnabled()) { StateCache.SetShaderSamplerState(Frequency, static_cast<FMetalSamplerState*>(Sampler), Index); } } #if PLATFORM_SUPPORTS_BINDLESS_RENDERING void SetResourceCollection(FRHIResourceCollection* ResourceCollection, uint32 Index) { FMetalResourceCollection* MetalResourceCollection = ResourceCast(ResourceCollection); SetSRV(MetalResourceCollection->GetShaderResourceView(), Index); } #endif }
1863 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( FUniformResourceBinder { *this, Frequency } , *Shader , DirtyUniformBuffers[Frequency] , BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , nullptr /*Tracker*/ // @todo: the current structure of the Metal RHI prevents easily passing the RHI validation layer tracker here #endif )
```

<a id="sym-1169099"></a>

## FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetUAV

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1800 · function

```
void FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetUAV(FRHIUnorderedAccessView * UAV,uint8 Index)
```

AST с фрагментами · строки 1800–1812

```
1802 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1803   Если (IsMetalBindlessEnabled())
1805     Вызывает StateCache.IRMakeUAVResident(Frequency, static_cast<FMetalUnorderedAccessView*>(UAV))
1807   Фрагмент с неоднозначным синтаксисом — else
1810 Вызывает StateCache.SetShaderUnorderedAccessView(Frequency, Index, static_cast<FMetalUnorderedAccessView*>(UAV))
```

<a id="sym-1169100"></a>

## FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetSRV

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1814 · function

```
void FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetSRV(FRHIShaderResourceView * SRV,uint8 Index)
```

AST с фрагментами · строки 1814–1826

```
1816 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1817   Если (IsMetalBindlessEnabled())
1819     Вызывает StateCache.IRMakeSRVResident(Frequency, static_cast<FMetalShaderResourceView*>(SRV))
1821   Фрагмент с неоднозначным синтаксисом — else
1824 Вызывает StateCache.SetShaderResourceView(Frequency, Index, static_cast<FMetalShaderResourceView*>(SRV))
```

<a id="sym-1169101"></a>

## FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetTexture

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1828 · function

```
void FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetTexture(FRHITexture * Texture,uint8 Index)
```

AST с фрагментами · строки 1828–1844

```
1830 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1831   Если (IsMetalBindlessEnabled())
1833     Вызывает StateCache.IRMakeTextureResident(Frequency, GetMetalSurfaceFromRHITexture(Texture)->Texture.get())
1835   Фрагмент с неоднозначным синтаксисом — else
1839 Вызывает StateCache.SetShaderTexture(Frequency, GetMetalSurfaceFromRHITexture(Texture)->Texture.get(), Index, MTL::ResourceUsage(MTL::ResourceUsageRead | MTL::ResourceUsageSample))
```

<a id="sym-1169102"></a>

## FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetSampler

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1846 · function

```
void FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetSampler(FRHISamplerState * Sampler,uint8 Index)
```

AST · строки 1846–1852

```
1848 Если (!IsMetalBindlessEnabled())
1850   Вызывает StateCache.SetShaderSamplerState(Frequency, static_cast<FMetalSamplerState*>(Sampler), Index)
```

<a id="sym-1169103"></a>

## FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetResourceCollection

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1855 · function

```
void FMetalStateCache::SetResourcesFromTables::FUniformResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

AST · строки 1855–1859

```
1857 Объявляет — FMetalResourceCollection* MetalResourceCollection = ResourceCast(ResourceCollection);
1858 Вызывает SetSRV(MetalResourceCollection->GetShaderResourceView(), Index)
```

<a id="sym-1169104"></a>

## FMetalStateCache::IRSideUploadToBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1875 · function

```
FMetalBufferPtr FMetalStateCache::IRSideUploadToBuffer(void const * Content,uint64 Size)
```

AST · строки 1875–1883

```
1877 Объявляет — FMetalTempAllocator* Allocator = Device.GetUniformAllocator();
1879 Объявляет — FMetalBufferPtr Buffer = Allocator->Allocate(Size);
1880 Вызывает memcpy((uint8_t*)Buffer->Contents(), Content, Size)
1882 Возвращает Buffer
```

<a id="sym-1169105"></a>

## FMetalStateCache::FlushUsedResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1886 · function

```
void FMetalStateCache::FlushUsedResources(FMetalCommandEncoder * Encoder)
```

AST · строки 1886–1926

```
1888 Объявляет — MTL::RenderStages RenderStage = (MTL::RenderStages)0;
1889 Выбор ветви — switch (FunctionType)
1891   Ветка MTL::FunctionTypeVertex
1892     Обновляет RenderStage операцией |= с MTLRenderStageVertex
1893     Выходит из ближайшего цикла или switch — break;
1894   Ветка MTL::FunctionTypeFragment
1895     Обновляет RenderStage операцией |= с MTLRenderStageFragment
1896     Выходит из ближайшего цикла или switch — break;
1897   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1898     Ветка MTL::FunctionTypeMesh
1899       Обновляет RenderStage операцией |= с MTLRenderStageMesh
1900       Выходит из ближайшего цикла или switch — break;
1901     Ветка MTL::FunctionTypeObject
1902       Обновляет RenderStage операцией |= с MTLRenderStageObject
1903       Выходит из ближайшего цикла или switch — break;
1905   Ветка default
1906     Выходит из ближайшего цикла или switch — break;
1907 Операция — ;
1909 Если (!HeapsUsedByStage[Frequency].IsEmpty())
1911   Вызывает Encoder->UseHeaps(HeapsUsedByStage[Frequency].Array(), FunctionType)
1914 Если (!ROResourcesByStage[Frequency].IsEmpty())
1916   Вызывает Encoder->UseResources(ROResourcesByStage[Frequency].Array(), MTL::ResourceUsageRead, RenderStage)
1919 Если (!RWResourcesByStage[Frequency].IsEmpty())
1921   Вызывает Encoder->UseResources(RWResourcesByStage[Frequency].Array(), MTL::ResourceUsage(MTL::ResourceUsageRead | MTL::ResourceUsageWrite), RenderStage)
1923 Вызывает HeapsUsedByStage[Frequency].Reset()
1924 Вызывает ROResourcesByStage[Frequency].Reset()
1925 Вызывает RWResourcesByStage[Frequency].Reset()
```

<a id="sym-1169106"></a>

## FMetalStateCache::IRBindResourcesToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1929 · function

```
void FMetalStateCache::IRBindResourcesToEncoder(ShaderType Shader,FMetalCommandEncoder * Encoder)
```

AST · строки 1929–1953

```
1931 Вызывает FlushUsedResources<Frequency, FunctionType>(Encoder)
1934 Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1936 Если (!OverriddenDescriptorHeap)
1938   Вызывает BindlessDescriptorManager->BindDescriptorHeapsToEncoder(Encoder, FunctionType, Frequency)
1940 Иначе
1942   Вызывает OverriddenDescriptorHeap->BindToEncoder(Encoder, FunctionType, kIRStandardHeapBindPoint)
1945 Объявляет — FMetalStaticSamplers* StaticSamplersTable = Device.GetStaticSamplers();
1946 Объявляет — const uint64 StaticSamplersTableVA = StaticSamplersTable->GetGPUAddress();
1948 Вызывает check(Shader->Bindings.RSNumCBVs < TopLevelABNumEntry)
1949 Записывает в CBVTable[Frequency][Shader->Bindings.RSNumCBVs] значение StaticSamplersTableVA
1952 Вызывает Encoder->SetShaderBytes(FunctionType, (const uint8*)CBVTable[Frequency], sizeof(uint64) * (Shader->Bindings.RSNumCBVs+1), kIRArgumentBufferBindPoint)
```

<a id="sym-1169107"></a>

## FMetalStateCache::IRMapVertexBuffers

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1955 · function

```
void FMetalStateCache::IRMapVertexBuffers(MTL::RenderCommandEncoder * Encoder,bool bBindForMeshShaders)
```

AST с фрагментами · строки 1955–1968

```
1957 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1958   Если (bBindForMeshShaders)
1960     Вызывает Encoder->setMeshBytes(VertexBufferVAs, sizeof(VertexBufferVAs), kIRVertexBufferBindPoint)
1961     Вызывает Encoder->setObjectBytes(VertexBufferVAs, sizeof(VertexBufferVAs), kIRVertexBufferBindPoint)
1963   Фрагмент с неоднозначным синтаксисом — else
1966 Вызывает Encoder->setVertexBytes(VertexBufferVAs, sizeof(VertexBufferVAs), kIRVertexBufferBindPoint)
```

<a id="sym-1169108"></a>

## FMetalStateCache::CommitRenderResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 1971 · function

```
void FMetalStateCache::CommitRenderResources(FMetalCommandEncoder * Raster)
```

AST с фрагментами · строки 1971–2040

```
1973 Вызывает check(IsValidRef(GraphicsPSO))
1975 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1976   Объявляет — bool bIsUsingGeometryEmulation = IsValidRef(GraphicsPSO->GeometryShader);
1979 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1980   Если (IsValidRef(GraphicsPSO->MeshShader))
1982     Вызывает SetResourcesFromTables(GraphicsPSO->MeshShader, CrossCompiler::SHADER_STAGE_MESH)
1983     Вызывает GetShaderParameters(EMetalShaderStages::Mesh).CommitPackedGlobals(this, Raster, EMetalShaderStages::Mesh, GraphicsPSO->MeshShader->Bindings)
1984     Вызывает IRBindResourcesToEncoder<FMetalMeshShader*, EMetalShaderStages::Mesh, MTL::FunctionTypeMesh>(GraphicsPSO->MeshShader, Raster)
1986     Если (IsValidRef(GraphicsPSO->AmplificationShader))
1988       Вызывает SetResourcesFromTables(GraphicsPSO->AmplificationShader, CrossCompiler::SHADER_STAGE_AMPLIFICATION)
1989       Вызывает GetShaderParameters(EMetalShaderStages::Amplification).CommitPackedGlobals(this, Raster, EMetalShaderStages::Amplification, GraphicsPSO->AmplificationShader->Bindings)
1990       Вызывает IRBindResourcesToEncoder<FMetalAmplificationShader*, EMetalShaderStages::Amplification, MTL::FunctionTypeObject>(GraphicsPSO->AmplificationShader, Raster)
1993   Фрагмент с неоднозначным синтаксисом — else
1996 Вызывает SetResourcesFromTables(GraphicsPSO->VertexShader, CrossCompiler::SHADER_STAGE_VERTEX)
1997 Вызывает GetShaderParameters(EMetalShaderStages::Vertex).CommitPackedGlobals(this, Raster, EMetalShaderStages::Vertex, GraphicsPSO->VertexShader->Bindings)
1998 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
1999   Если (IsMetalBindlessEnabled())
2001     Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
2002       Если (bIsUsingGeometryEmulation)
2004         Вызывает IRBindResourcesToEncoder<FMetalVertexShader*, EMetalShaderStages::Vertex, MTL::FunctionTypeObject>(GraphicsPSO->VertexShader, Raster)
2006       Фрагмент с неоднозначным синтаксисом — else
2009     Вызывает IRBindResourcesToEncoder<FMetalVertexShader*, EMetalShaderStages::Vertex, MTL::FunctionTypeVertex>(GraphicsPSO->VertexShader, Raster)
2015 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
2016   Если (IsValidRef(GraphicsPSO->GeometryShader))
2018     Вызывает SetResourcesFromTables(GraphicsPSO->GeometryShader, CrossCompiler::SHADER_STAGE_GEOMETRY)
2019     Вызывает GetShaderParameters(EMetalShaderStages::Geometry).CommitPackedGlobals(this, Raster, EMetalShaderStages::Geometry, GraphicsPSO->GeometryShader->Bindings)
2020     Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
2021       Если (IsMetalBindlessEnabled())
2023         Вызывает IRBindResourcesToEncoder<FMetalGeometryShader*, EMetalShaderStages::Geometry, MTL::FunctionTypeMesh>(GraphicsPSO->GeometryShader, Raster)
2027 Операция — #endif
2029 Если (IsValidRef(GraphicsPSO->PixelShader))
2031   Вызывает SetResourcesFromTables(GraphicsPSO->PixelShader, CrossCompiler::SHADER_STAGE_PIXEL)
2032   Вызывает GetShaderParameters(EMetalShaderStages::Pixel).CommitPackedGlobals(this, Raster, EMetalShaderStages::Pixel, GraphicsPSO->PixelShader->Bindings)
2033   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
2034     Если (IsMetalBindlessEnabled())
2036       Вызывает IRBindResourcesToEncoder<FMetalPixelShader*, EMetalShaderStages::Pixel, MTL::FunctionTypeFragment>(GraphicsPSO->PixelShader, Raster)
```

<a id="sym-1169109"></a>

## FMetalStateCache::CommitComputeResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2042 · function

```
void FMetalStateCache::CommitComputeResources(FMetalCommandEncoder * Compute)
```

AST · строки 2042–2058

```
2044 Вызывает check(IsValidRef(ComputeShader))
2045 Вызывает SetResourcesFromTables(ComputeShader, CrossCompiler::SHADER_STAGE_COMPUTE)
2047 Если (!OverriddenDescriptorHeap)
2049   Вызывает GetShaderParameters(EMetalShaderStages::Compute).CommitPackedGlobals(this, Compute, EMetalShaderStages::Compute, ComputeShader->Bindings)
2052 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
2053   Если (IsMetalBindlessEnabled())
2055     Вызывает IRBindResourcesToEncoder<FMetalComputeShader*, EMetalShaderStages::Compute, MTL::FunctionTypeKernel>(ComputeShader, Compute)
```

<a id="sym-1169110"></a>

## FMetalStateCache::StartRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2060 · function

```
void FMetalStateCache::StartRenderPass(const FRHIRenderPassInfo & InInfo,FMetalQueryBufferRef QueryBuffer,MTL::RenderPassDescriptor * InDesc,bool bInIsParallelContext)
```

AST · строки 2060–2126

```
2062 Записывает в bIsParallelContext значение bInIsParallelContext
2064 Объявляет — FRHIRenderPassInfo Info = InInfo;
2066 Объявляет — ERenderTargetActions DepthActions = GetDepthActions(Info.DepthStencilRenderTarget.Action);
2067 Объявляет — ERenderTargetActions StencilActions = GetStencilActions(Info.DepthStencilRenderTarget.Action);
2068 Объявляет — ERenderTargetLoadAction DepthLoadAction = GetLoadAction(DepthActions);
2069 Объявляет — ERenderTargetStoreAction DepthStoreAction = GetStoreAction(DepthActions);
2070 Объявляет — ERenderTargetLoadAction StencilLoadAction = GetLoadAction(StencilActions);
2071 Объявляет — ERenderTargetStoreAction StencilStoreAction = GetStoreAction(StencilActions);
2073 Если (Info.DepthStencilRenderTarget.DepthStencilTarget)
2075   Если (DepthLoadAction != ERenderTargetLoadAction::EClear)
2077     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
2079   Если (Info.DepthStencilRenderTarget.ExclusiveDepthStencil.IsDepthWrite())
2081     Записывает в DepthStoreAction значение ERenderTargetStoreAction::EStore
2084   Если (StencilLoadAction != ERenderTargetLoadAction::EClear)
2086     Записывает в StencilLoadAction значение ERenderTargetLoadAction::ELoad
2088   Если (Info.DepthStencilRenderTarget.ExclusiveDepthStencil.IsStencilWrite())
2090     Записывает в StencilStoreAction значение ERenderTargetStoreAction::EStore
2093   Записывает в DepthActions значение MakeRenderTargetActions(DepthLoadAction, DepthStoreAction)
2094   Записывает в StencilActions значение MakeRenderTargetActions(StencilLoadAction, StencilStoreAction)
2095   Записывает в Info.DepthStencilRenderTarget.Action значение MakeDepthStencilTargetActions(DepthActions, StencilActions)
2098 Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < Info.GetNumColorRenderTargets(); RenderTargetIndex++)
2100   Объявляет — FRHIRenderPassInfo::FColorEntry& RenderTargetView = Info.ColorRenderTargets[RenderTargetIndex];
2101   Объявляет — ERenderTargetLoadAction LoadAction = GetLoadAction(RenderTargetView.Action);
2102   Объявляет — ERenderTargetStoreAction StoreAction = GetStoreAction(RenderTargetView.Action);
2104   Если (LoadAction == ERenderTargetLoadAction::EClear)
2106     Записывает в StoreAction значение ERenderTargetStoreAction::EStore
2108   Иначе
2110     Записывает в LoadAction значение ERenderTargetLoadAction::ELoad
2112   Записывает в RenderTargetView.Action значение MakeRenderTargetActions(LoadAction, StoreAction)
2115 Вызывает check(!bIsParallelContext || InDesc)
2117 Вызывает InvalidateRenderTargets()
2118 Если (InDesc)
2120   Записывает в RenderPassDesc значение InDesc
2122 Иначе
2124   Вызывает SetRenderPassInfo(Info, QueryBuffer)
```

<a id="sym-1169111"></a>

## FMetalStateCache::EndRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2128 · function

```
void FMetalStateCache::EndRenderPass()
```

AST · строки 2128–2136

```
2131 Если (bIsParallelContext)
2133   Записывает в RenderPassDesc значение nullptr
2134   Записывает в bIsParallelContext значение false
```

<a id="sym-1169112"></a>

## FMetalStateCache::SetStateDirty

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2138 · function

```
void FMetalStateCache::SetStateDirty(void)
```

AST · строки 2138–2148

```
2140 Записывает в RasterBits значение UINT32_MAX
2141 Записывает в PipelineBits значение EMetalPipelineFlagMask
2142 Цикл — for (uint32 i = 0; i < EMetalShaderStages::Num; i++)
2144   Записывает в ShaderBuffers[i].Bound значение UINT32_MAX
2145   Записывает в ShaderTextures[i].Bound значение FMETALTEXTUREMASK_MAX
2146   Записывает в ShaderSamplers[i].Bound значение UINT16_MAX
```

<a id="sym-1169113"></a>

## FMetalStateCache::SetShaderBufferDirty

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2150 · function

```
void FMetalStateCache::SetShaderBufferDirty(EMetalShaderStages const Frequency,NS::UInteger const Index)
```

AST · строки 2150–2153

```
2152 Обновляет ShaderBuffers[Frequency].Bound операцией |= с (1 << Index)
```

<a id="sym-1169114"></a>

## FMetalStateCache::SetRenderStoreActions

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2155 · function

```
void FMetalStateCache::SetRenderStoreActions(FMetalCommandEncoder & CommandEncoder,bool const bConditionalSwitch)
```

AST с фрагментами · строки 2155–2181

```
2157 Вызывает check(CommandEncoder.IsRenderCommandEncoderActive() || CommandEncoder.IsParallelRenderCommandEncoderActive())
2159 Если (bConditionalSwitch)
2161   Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* ColorAttachments = RenderPassDesc->colorAttachments();
2162   Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < RenderPassInfo.GetNumColorRenderTargets(); RenderTargetIndex++)
2164     Объявляет — FRHIRenderPassInfo::FColorEntry& RenderTargetView = RenderPassInfo.ColorRenderTargets[RenderTargetIndex];
2165     Если (RenderTargetView.RenderTarget != nullptr)
2167       Объявляет — const bool bMultiSampled = (ColorAttachments->object(RenderTargetIndex)->texture()->sampleCount() > 1);
2168       Записывает в ColorStore[RenderTargetIndex] значение GetConditionalMetalRTStoreAction(Device, bMultiSampled)
2172   Если (RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget)
2174     Объявляет — const bool bMultiSampled = RenderPassDesc->depthAttachment()->texture() && (RenderPassDesc->depthAttachment()->texture()->sampleCount() > 1);
2175     Записывает в DepthStore значение GetConditionalMetalRTStoreAction(Device, bMultiSampled)
2176     Записывает в StencilStore значение GetConditionalMetalRTStoreAction(Device, false)
2179 Вызывает CommandEncoder.SetRenderPassStoreActions(ColorStore, DepthStore, StencilStore)
```

<a id="sym-1169115"></a>

## FMetalStateCache::FlushVisibilityResults

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2183 · function

```
void FMetalStateCache::FlushVisibilityResults(FMetalCommandEncoder & CommandEncoder)
```

AST · строки 2183–2194

```
2185 Ветка препроцессора — #if PLATFORM_MAC
2186   Если (VisibilityResults && VisibilityResults->Buffer && VisibilityResults->Buffer->GetMTLBuffer()->storageMode() == MTL::StorageModeManaged && VisibilityWritten && CommandEncoder.IsRenderCommandEncoderActive())
2188     Объявляет — MTL::BlitCommandEncoder* Encoder = CommandEncoder.GetBlitCommandEncoder();
2190     Вызывает Encoder->synchronizeResource(VisibilityResults->Buffer->GetMTLBuffer())
2191     Записывает в VisibilityWritten значение 0
```

<a id="sym-1169116"></a>

## FMetalStateCache::SetRenderState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2196 · function

```
void FMetalStateCache::SetRenderState(FMetalCommandEncoder & CommandEncoder)
```

AST · строки 2196–2264

```
2198 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalSetRenderStateTime)
2200 Если (RasterBits)
2202   Если (RasterBits & EMetalRenderFlagViewport)
2204     Вызывает CommandEncoder.SetViewport(Viewport, ActiveViewports)
2206   Если (RasterBits & EMetalRenderFlagFrontFacingWinding)
2208     Вызывает CommandEncoder.SetFrontFacingWinding(MTL::WindingCounterClockwise)
2210   Если (RasterBits & EMetalRenderFlagCullMode)
2212     Вызывает check(IsValidRef(RasterizerState))
2213     Вызывает CommandEncoder.SetCullMode(TranslateCullMode(RasterizerState->State.CullMode))
2215   Если (RasterBits & EMetalRenderFlagDepthBias)
2217     Вызывает check(IsValidRef(RasterizerState))
2218     Вызывает CommandEncoder.SetDepthBias(RasterizerState->State.DepthBias, RasterizerState->State.SlopeScaleDepthBias, FLT_MAX)
2220   Если ((RasterBits & EMetalRenderFlagScissorRect))
2222     Вызывает CommandEncoder.SetScissorRect(Scissor, ActiveScissors)
2224   Если (RasterBits & EMetalRenderFlagTriangleFillMode)
2226     Вызывает check(IsValidRef(RasterizerState))
2227     Вызывает CommandEncoder.SetTriangleFillMode(TranslateFillMode(RasterizerState->State.FillMode))
2229   Если (RasterBits & EMetalRenderFlagBlendColor)
2231     Вызывает CommandEncoder.SetBlendColor(BlendFactor.R, BlendFactor.G, BlendFactor.B, BlendFactor.A)
2233   Если (RasterBits & EMetalRenderFlagDepthStencilState)
2235     Вызывает check(IsValidRef(DepthStencilState))
2237     Если (DepthStencilState && RenderPassDesc && Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelFastValidation)
2239       Вызывает METAL_FATAL_ASSERT(DepthStencilState->bIsDepthWriteEnabled == false || (RenderPassDesc->depthAttachment() && RenderPassDesc->depthAttachment()->texture()) , TEXT("Attempting to set a depth-stencil state that writes depth but no depth texture is configured!\nState: %s\nRender Pass: %s"), *NSStringToFString(DepthStencilState->State->description()), *NSStringToFString(RenderPassDesc->description()))
2240       Вызывает METAL_FATAL_ASSERT(DepthStencilState->bIsStencilWriteEnabled == false || (RenderPassDesc->stencilAttachment() && RenderPassDesc->stencilAttachment()->texture()), TEXT("Attempting to set a depth-stencil state that writes stencil but no stencil texture is configured!\nState: %s\nRender Pass: %s"), *NSStringToFString(DepthStencilState->State->description()), *NSStringToFString(RenderPassDesc->description()))
2243     Вызывает CommandEncoder.SetDepthStencilState(DepthStencilState ? DepthStencilState->State : nullptr)
2245   Если (RasterBits & EMetalRenderFlagStencilReferenceValue)
2247     Вызывает CommandEncoder.SetStencilReferenceValue(StencilRef)
2249   Если (RasterBits & EMetalRenderFlagVisibilityResultMode)
2251     Вызывает CommandEncoder.SetVisibilityResultMode(VisibilityMode, VisibilityOffset)
2252     Если (VisibilityMode != MTL::VisibilityResultModeDisabled)
2254       Записывает в VisibilityWritten значение VisibilityOffset + FMetalQueryBufferPool::EQueryResultMaxSize
2257   Если (RasterBits & EMetalRenderFlagDepthClipMode)
2259     Вызывает check(IsValidRef(RasterizerState))
2260     Вызывает CommandEncoder.SetDepthClipMode(TranslateDepthClipMode(RasterizerState->State.DepthClipMode))
2262   Записывает в RasterBits значение 0
```

<a id="sym-1169117"></a>

## FMetalStateCache::EnsureTextureAndType

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2266 · function

```
void FMetalStateCache::EnsureTextureAndType(EMetalShaderStages Stage,uint32 Index,const TMap<uint8,uint8> & TexTypes) const
```

AST · строки 2266–2281

```
2268 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
2269   Если (ShaderTextures[Stage].Textures[Index])
2271     Если (ShaderTextures[Stage].Textures[Index]->textureType() != TexTypes.FindRef(Index))
2273       Вызывает ensureMsgf(0, TEXT("Mismatched texture type: EMetalShaderStages %d, Index %d, ShaderTextureType %d != TexTypes %d"), (uint32)Stage, Index, (uint32)ShaderTextures[Stage].Textures[Index]->textureType(), (uint32)TexTypes.FindRef(Index))
2276   Иначе
2278     Вызывает ensureMsgf(0, TEXT("NULL texture: EMetalShaderStages %d, Index %d"), (uint32)Stage, Index)
```

<a id="sym-1169118"></a>

## FMetalStateCache::ValidateFunctionBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2284 · function

```
bool FMetalStateCache::ValidateFunctionBindings(FMetalShaderPipeline * Pipeline,EMetalShaderFrequency Frequency,uint8 SideTableIndex)
```

AST с фрагментами · строки 2284–2456

```
2286 Объявляет — bool bOK = true;
2288 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
2290   Если (!Pipeline->RenderPipelineReflection)
2292     Возвращает true
2295   Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelConditionalSubmit)
2297     Вызывает check(Pipeline)
2299     Объявляет — MTLRenderPipelineReflectionPtr Reflection = Pipeline->RenderPipelineReflection;
2300     Вызывает check(Reflection)
2301     Если (@available(macOS 13.0, iOS 16.0, *))
2303       Объявляет — NS::Array* Bindings = nullptr;
2304       Выбор ветви — switch(Frequency)
2306         Ветка EMetalShaderVertex
2308           Записывает в Bindings значение Reflection->vertexBindings()
2309           Выходит из ближайшего цикла или switch — break;
2311         Ветка EMetalShaderFragment
2313           Записывает в Bindings значение Reflection->fragmentBindings()
2314           Выходит из ближайшего цикла или switch — break;
2316         Ветка default
2317           Вызывает check(false)
2318           Выходит из ближайшего цикла или switch — break;
2321       Цикл — for (uint32 i = 0; i < Bindings->count(); i++)
2323         Объявляет — MTL::Binding* Binding = (MTL::Binding*)Bindings->object(i);
2324         Вызывает check(Binding)
2325         Выбор ветви — switch(Binding->type())
2327           Ветка MTL::BindingTypeBuffer
2329             Вызывает checkf(Binding->index() < ML_MaxBuffers, TEXT("Metal buffer index exceeded!"))
2331             Если (Pipeline->ResourceMask[Frequency].BufferMask & (1 << Binding->index()))
2333               Если (ShaderBuffers[Frequency].Buffers[Binding->index()].Buffer == nullptr && ShaderBuffers[Frequency].Buffers[Binding->index()].Bytes == nullptr)
2335                 Записывает в bOK значение false
2336                 Вызывает UE_LOGF(LogMetal, Warning, "Unbound buffer at Metal index %u which will crash the driver: %ls", (uint32)Binding->index(), *NSStringToFString(Binding->description()))
2339             Выходит из ближайшего цикла или switch — break;
2341           Ветка MTL::BindingTypeThreadgroupMemory
2343             Выходит из ближайшего цикла или switch — break;
2345           Ветка MTL::BindingTypeTexture
2347             Объявляет — MTL::TextureBinding* TextureBinding = (MTL::TextureBinding*)Bindings->object(i);
2349             Вызывает checkf(Binding->index() < ML_MaxTextures, TEXT("Metal texture index exceeded!"))
2350             Если (ShaderTextures[Frequency].Textures[Binding->index()] == nullptr)
2352               Записывает в bOK значение false
2353               Вызывает UE_LOGF(LogMetal, Warning, "Unbound texture at Metal index %u which will crash the driver: %ls", (uint32)Binding->index(), *NSStringToFString(Binding->description()))
2355             Иначе
2355               Если (ShaderTextures[Frequency].Textures[Binding->index()]->textureType() != TextureBinding->textureType())
2357                 Записывает в bOK значение false
2358                 Вызывает UE_LOGF(LogMetal, Warning, "Incorrect texture type bound at Metal index %u which will crash the driver: %ls\n%ls", (uint32)Binding->index(), *NSStringToFString(Binding->description()), *NSStringToFString(ShaderTextures[Frequency].Textures[Binding->index()]->description()))
2361             Выходит из ближайшего цикла или switch — break;
2363           Ветка MTL::BindingTypeSampler
2365             Вызывает checkf(Binding->index() < ML_MaxSamplers, TEXT("Metal sampler index exceeded!"))
2366             Если (ShaderSamplers[Frequency].Samplers[Binding->index()] == nullptr)
2368               Записывает в bOK значение false
2369               Вызывает UE_LOGF(LogMetal, Warning, "Unbound sampler at Metal index %u which will crash the driver: %ls", (uint32)Binding->index(), *NSStringToFString(Binding->description()))
2371             Выходит из ближайшего цикла или switch — break;
2373           Ветка default
2374             Вызывает check(false)
2375             Выходит из ближайшего цикла или switch — break;
2379     Иначе
2381       Объявляет — NS::Array* Arguments = nullptr;
2382       Выбор ветви — switch(Frequency)
2384         Ветка EMetalShaderVertex
2386           Записывает в Arguments значение Reflection->vertexArguments()
2387           Выходит из ближайшего цикла или switch — break;
2389         Ветка EMetalShaderFragment
2391           Записывает в Arguments значение Reflection->fragmentArguments()
2392           Выходит из ближайшего цикла или switch — break;
2394         Ветка default
2395           Вызывает check(false)
2396           Выходит из ближайшего цикла или switch — break;
2399       Цикл — for (uint32 i = 0; i < Arguments->count(); i++)
2401         Объявляет — MTL::Argument* Arg = (MTL::Argument*)Arguments->object(i);
2402         Вызывает check(Arg)
2403         Выбор ветви — switch(Arg->type())
2405           Ветка MTL::ArgumentTypeBuffer
2407             Вызывает checkf(Arg->index() < ML_MaxBuffers, TEXT("Metal buffer index exceeded!"))
2408             Если (NSStringToFString(Arg->name()) != TEXT("BufferSizes") && Arg->index() != SideTableIndex)
2410               Если (ShaderBuffers[Frequency].Buffers[Arg->index()].Buffer == nullptr && ShaderBuffers[Frequency].Buffers[Arg->index()].Bytes == nullptr)
2412                 Записывает в bOK значение false
2413                 Вызывает UE_LOGF(LogMetal, Warning, "Unbound buffer at Metal index %u which will crash the driver: %ls", (uint32)Arg->index(), *NSStringToFString(Arg->description()))
2416             Выходит из ближайшего цикла или switch — break;
2418           Ветка MTL::ArgumentTypeThreadgroupMemory
2420             Выходит из ближайшего цикла или switch — break;
2422           Ветка MTL::ArgumentTypeTexture
2424             Вызывает checkf(Arg->index() < ML_MaxTextures, TEXT("Metal texture index exceeded!"))
2425             Если (ShaderTextures[Frequency].Textures[Arg->index()] == nullptr)
2427               Записывает в bOK значение false
2428               Вызывает UE_LOGF(LogMetal, Warning, "Unbound texture at Metal index %u which will crash the driver: %ls", (uint32)Arg->index(), *NSStringToFString(Arg->description()))
2430             Иначе
2430               Если (ShaderTextures[Frequency].Textures[Arg->index()]->textureType() != Arg->textureType())
2432                 Записывает в bOK значение false
2433                 Вызывает UE_LOGF(LogMetal, Warning, "Incorrect texture type bound at Metal index %u which will crash the driver: %ls\n%ls", (uint32)Arg->index(), *NSStringToFString(Arg->description()), *NSStringToFString(ShaderTextures[Frequency].Textures[Arg->index()]->description()))
2435             Выходит из ближайшего цикла или switch — break;
2437           Ветка MTL::ArgumentTypeSampler
2439             Вызывает checkf(Arg->index() < ML_MaxSamplers, TEXT("Metal sampler index exceeded!"))
2440             Если (ShaderSamplers[Frequency].Samplers[Arg->index()] == nullptr)
2442               Записывает в bOK значение false
2443               Вызывает UE_LOGF(LogMetal, Warning, "Unbound sampler at Metal index %u which will crash the driver: %ls", (uint32)Arg->index(), *NSStringToFString(Arg->description()))
2445             Выходит из ближайшего цикла или switch — break;
2447           Ветка default
2448             Вызывает check(false)
2449             Выходит из ближайшего цикла или switch — break;
2455 Возвращает bOK
```

<a id="sym-1169119"></a>

## FMetalStateCache::Validate

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2458 · function

```
void FMetalStateCache::Validate()
```

AST · строки 2458–2475

```
2460 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
2461   Объявляет — FMetalShaderPipeline* Pipeline = GetPipelineState();
2463   Объявляет — bool bOK = ValidateFunctionBindings(Pipeline, EMetalShaderVertex, GraphicsPSO->VertexShader->SideTableBinding);
2464   Если (!bOK)
2466     Вызывает UE_LOGF(LogMetal, Error, "Metal Validation failures for vertex shader:\n%ls", Pipeline->VertexSource ? *NSStringToFString(Pipeline->VertexSource) : TEXT("nullptr"))
2469   Записывает в bOK значение ValidateFunctionBindings(GetPipelineState(), EMetalShaderFragment, GraphicsPSO->PixelShader ? GraphicsPSO->PixelShader->SideTableBinding : -1)
2470   Если (!bOK)
2472     Вызывает UE_LOGF(LogMetal, Error, "Metal Validation failures for fragment shader:\n%ls", Pipeline->FragmentSource ? *NSStringToFString(Pipeline->FragmentSource) : TEXT("nullptr"))
```

<a id="sym-1169120"></a>

## FMetalStateCache::SetRenderPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2477 · function

```
void FMetalStateCache::SetRenderPipelineState(FMetalCommandEncoder & CommandEncoder)
```

AST с фрагментами · строки 2477–2623

```
2479 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalSetRenderPipelineStateTime)
2481 Если ((PipelineBits & EMetalPipelineFlagRasterMask) != 0)
2483   Объявляет — FMetalShaderPipeline* Pipeline = GetPipelineState();
2485   Вызывает check(Pipeline)
2486   Вызывает CommandEncoder.SetRenderPipelineState(Pipeline)
2488   Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
2489     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
2491     Если (IsMetalBindlessEnabled())
2493       Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2494         Если (GraphicsPSO->VertexDeclaration != nullptr)
2494           Операция — 
2498       Объявляет — uint32* InputSlotStrides = GraphicsPSO->VertexDeclaration->InputDescriptorBufferStrides.GetData();
2499       Цикл — for (uint32 i = 0; i < MaxVertexElementCount; i++)
2501         Записывает в VertexBufferVAs[i].stride значение InputSlotStrides[i]
2507   Обновляет PipelineBits операцией &= с EMetalPipelineFlagComputeMask
2511 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
2512   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
2513     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
2514     Если (!IsMetalBindlessEnabled())
2517       Вызывает Validate()
2519       Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelFastValidation)
2521         Объявляет — FMetalShaderPipeline* Pipeline = GetPipelineState();
2522         Объявляет — EMetalShaderStages VertexStage = EMetalShaderStages::Vertex;
2524         Объявляет — FMetalShaderResourceMask VertexMask = Pipeline->ResourceMask[EMetalShaderVertex];
2525         Объявляет — TArray<uint32>& MinVertexBufferSizes = Pipeline->BufferDataSizes[EMetalShaderVertex];
2526         Объявляет — const TMap<uint8, uint8>& VertexTexTypes = Pipeline->TextureTypes[EMetalShaderVertex];
2527         Цикл с условием — while(VertexMask.BufferMask)
2529           Объявляет — uint32 Index = __builtin_ctz(VertexMask.BufferMask);
2530           Обновляет VertexMask.BufferMask операцией &= с ~(1 << Index)
2532           Если (VertexStage == EMetalShaderStages::Vertex)
2534             Объявляет — FMetalBufferBinding const& Binding = ShaderBuffers[VertexStage].Buffers[Index];
2535             Вызывает ensure(Binding.Buffer || Binding.Bytes)
2536             Вызывает ensure(MinVertexBufferSizes.Num() > Index)
2537             Вызывает ensure(Binding.Length >= MinVertexBufferSizes[Index])
2540         Ветка препроцессора — #if PLATFORM_MAC
2542           Объявляет — uint64 LoTextures = (uint64)VertexMask.TextureMask;
2543           Цикл с условием — while(LoTextures)
2545             Объявляет — uint32 Index = __builtin_ctzll(LoTextures);
2546             Обновляет LoTextures операцией &= с ~(uint64(1) << uint64(Index))
2547             Вызывает EnsureTextureAndType(VertexStage, Index, VertexTexTypes)
2550           Объявляет — uint64 HiTextures = (uint64)(VertexMask.TextureMask >> FMetalTextureMask(64));
2551           Цикл с условием — while(HiTextures)
2553             Объявляет — uint32 Index = __builtin_ctzll(HiTextures);
2554             Обновляет HiTextures операцией &= с ~(uint64(1) << uint64(Index))
2555             Вызывает EnsureTextureAndType(VertexStage, Index + 64, VertexTexTypes)
2558           Ветка препроцессора — #else
2559             Цикл с условием — while(VertexMask.TextureMask)
2561               Объявляет — uint32 Index = __builtin_ctz(VertexMask.TextureMask);
2562               Обновляет VertexMask.TextureMask операцией &= с ~(1 << Index)
2564               Вызывает EnsureTextureAndType(VertexStage, Index, VertexTexTypes)
2567         Цикл с условием — while(VertexMask.SamplerMask)
2569           Объявляет — uint32 Index = __builtin_ctz(VertexMask.SamplerMask);
2570           Обновляет VertexMask.SamplerMask операцией &= с ~(1 << Index)
2571           Вызывает ensure(ShaderSamplers[VertexStage].Samplers[Index])
2574         Объявляет — FMetalShaderResourceMask FragmentMask = Pipeline->ResourceMask[EMetalShaderFragment];
2575         Объявляет — TArray<uint32>& MinFragmentBufferSizes = Pipeline->BufferDataSizes[EMetalShaderFragment];
2576         Объявляет — const TMap<uint8, uint8>& FragmentTexTypes = Pipeline->TextureTypes[EMetalShaderFragment];
2577         Цикл с условием — while(FragmentMask.BufferMask)
2579           Объявляет — uint32 Index = __builtin_ctz(FragmentMask.BufferMask);
2580           Обновляет FragmentMask.BufferMask операцией &= с ~(1 << Index)
2582           Объявляет — FMetalBufferBinding const& Binding = ShaderBuffers[EMetalShaderStages::Pixel].Buffers[Index];
2583           Вызывает ensure(Binding.Buffer || Binding.Bytes)
2584           Вызывает ensure(MinFragmentBufferSizes.Num() > Index)
2585           Вызывает ensure(Binding.Length >= MinFragmentBufferSizes[Index])
2587         Ветка препроцессора — #if PLATFORM_MAC
2589           Объявляет — uint64 LoTextures = (uint64)FragmentMask.TextureMask;
2590           Цикл с условием — while(LoTextures)
2592             Объявляет — uint32 Index = __builtin_ctzll(LoTextures);
2593             Обновляет LoTextures операцией &= с ~(uint64(1) << uint64(Index))
2594             Вызывает EnsureTextureAndType(EMetalShaderStages::Pixel, Index, FragmentTexTypes)
2597           Объявляет — uint64 HiTextures = (uint64)(FragmentMask.TextureMask >> FMetalTextureMask(64));
2598           Цикл с условием — while(HiTextures)
2600             Объявляет — uint32 Index = __builtin_ctzll(HiTextures);
2601             Обновляет HiTextures операцией &= с ~(uint64(1) << uint64(Index))
2602             Вызывает EnsureTextureAndType(EMetalShaderStages::Pixel, Index + 64, FragmentTexTypes)
2605           Ветка препроцессора — #else
2606             Цикл с условием — while(FragmentMask.TextureMask)
2608               Объявляет — uint32 Index = __builtin_ctz(FragmentMask.TextureMask);
2609               Обновляет FragmentMask.TextureMask операцией &= с ~(1 << Index)
2611               Вызывает EnsureTextureAndType(EMetalShaderStages::Pixel, Index, FragmentTexTypes)
2614         Цикл с условием — while(FragmentMask.SamplerMask)
2616           Объявляет — uint32 Index = __builtin_ctz(FragmentMask.SamplerMask);
2617           Обновляет FragmentMask.SamplerMask операцией &= с ~(1 << Index)
2618           Вызывает ensure(ShaderSamplers[EMetalShaderStages::Pixel].Samplers[Index])
```

<a id="sym-1169121"></a>

## FMetalStateCache::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2625 · function

```
void FMetalStateCache::SetComputePipelineState(FMetalCommandEncoder & CommandEncoder)
```

AST · строки 2625–2692

```
2627 Если ((PipelineBits & EMetalPipelineFlagComputeMask) != 0)
2629   Если (PreviousComputeShader != ComputeShader)
2631     Объявляет — FMetalShaderPipelinePtr Pipeline = ComputeShader->GetPipeline();
2632     Вызывает check(Pipeline)
2633     Вызывает CommandEncoder.SetComputePipelineState(Pipeline)
2635     Обновляет PipelineBits операцией &= с EMetalPipelineFlagRasterMask
2636     Записывает в PreviousComputeShader значение ComputeShader
2640 Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelFastValidation)
2642   Объявляет — FMetalShaderPipelinePtr Pipeline = ComputeShader->GetPipeline();
2643   Вызывает check(Pipeline)
2645   Объявляет — FMetalShaderResourceMask ComputeMask = Pipeline->ResourceMask[EMetalShaderCompute];
2646   Объявляет — TArray<uint32>& MinComputeBufferSizes = Pipeline->BufferDataSizes[EMetalShaderCompute];
2647   Объявляет — const TMap<uint8, uint8>& ComputeTexTypes = Pipeline->TextureTypes[EMetalShaderCompute];
2648   Цикл с условием — while(ComputeMask.BufferMask)
2650     Объявляет — uint32 Index = __builtin_ctz(ComputeMask.BufferMask);
2651     Обновляет ComputeMask.BufferMask операцией &= с ~(1 << Index)
2653     Объявляет — FMetalBufferBinding const& Binding = ShaderBuffers[EMetalShaderStages::Compute].Buffers[Index];
2654     Вызывает ensure(Binding.Buffer || Binding.Bytes)
2655     Вызывает ensure(MinComputeBufferSizes.Num() > Index)
2656     Вызывает ensure(Binding.Length >= MinComputeBufferSizes[Index])
2658   Ветка препроцессора — #if PLATFORM_MAC
2660     Объявляет — uint64 LoTextures = (uint64)ComputeMask.TextureMask;
2661     Цикл с условием — while(LoTextures)
2663       Объявляет — uint32 Index = __builtin_ctzll(LoTextures);
2664       Обновляет LoTextures операцией &= с ~(uint64(1) << uint64(Index))
2665       Вызывает EnsureTextureAndType(EMetalShaderStages::Compute, Index, ComputeTexTypes)
2668     Объявляет — uint64 HiTextures = (uint64)(ComputeMask.TextureMask >> FMetalTextureMask(64));
2669     Цикл с условием — while(HiTextures)
2671       Объявляет — uint32 Index = __builtin_ctzll(HiTextures);
2672       Обновляет HiTextures операцией &= с ~(uint64(1) << uint64(Index))
2673       Вызывает EnsureTextureAndType(EMetalShaderStages::Compute, Index + 64, ComputeTexTypes)
2676     Ветка препроцессора — #else
2677       Цикл с условием — while(ComputeMask.TextureMask)
2679         Объявляет — uint32 Index = __builtin_ctz(ComputeMask.TextureMask);
2680         Обновляет ComputeMask.TextureMask операцией &= с ~(1 << Index)
2682         Вызывает EnsureTextureAndType(EMetalShaderStages::Compute, Index, ComputeTexTypes)
2685   Цикл с условием — while(ComputeMask.SamplerMask)
2687     Объявляет — uint32 Index = __builtin_ctz(ComputeMask.SamplerMask);
2688     Обновляет ComputeMask.SamplerMask операцией &= с ~(1 << Index)
2689     Вызывает ensure(ShaderSamplers[EMetalShaderStages::Compute].Samplers[Index])
```

<a id="sym-1169122"></a>

## FMetalStateCache::CommitResourceTable

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2694 · function

```
void FMetalStateCache::CommitResourceTable(EMetalShaderStages const Frequency,MTL::FunctionType const Type,FMetalCommandEncoder & CommandEncoder)
```

AST с фрагментами · строки 2694–2775

```
2696 Объявляет — FMetalBufferBindings& BufferBindings = ShaderBuffers[Frequency];
2697 Цикл с условием — while(BufferBindings.Bound)
2699   Объявляет — uint32 Index = __builtin_ctz(BufferBindings.Bound);
2700   Обновляет BufferBindings.Bound операцией &= с ~(1 << Index)
2702   Если (Index < ML_MaxBuffers)
2704     Объявляет — FMetalBufferBinding& Binding = BufferBindings.Buffers[Index];
2705     Если (Binding.Buffer)
2707       Вызывает CommandEncoder.SetShaderBuffer(Type, Binding.Buffer, Binding.Offset, Binding.Length, Index, Binding.Usage, BufferBindings.Formats[Index], Binding.ElementRowPitch, Binding.ReferencedResources)
2709     Иначе
2709       Если (Binding.Bytes)
2711         Вызывает CommandEncoder.SetShaderData(Type, Binding.Bytes, Binding.Offset, Index, BufferBindings.Formats[Index], Binding.ElementRowPitch)
2713     Ветка препроцессора — #if METAL_RHI_RAYTRACING
2714       Объявляет — else if (Binding.AccelerationStructure)
2716       Вызывает CommandEncoder.SetShaderAccelerationStructure(Type, Binding.AccelerationStructure->GetAccelerationStructure(), Index)
2722 Объявляет — FMetalTextureBindings& TextureBindings = ShaderTextures[Frequency];
2723 Ветка препроцессора — #if PLATFORM_MAC
2724   Объявляет — uint64 LoTextures = (uint64)TextureBindings.Bound;
2725   Цикл с условием — while(LoTextures)
2727     Объявляет — uint32 Index = __builtin_ctzll(LoTextures);
2728     Обновляет LoTextures операцией &= с ~(uint64(1) << uint64(Index))
2730     Если (Index < ML_MaxTextures && TextureBindings.Textures[Index])
2732       Вызывает CommandEncoder.SetShaderTexture(Type, TextureBindings.Textures[Index], Index, TextureBindings.Usage[Index])
2736   Объявляет — uint64 HiTextures = (uint64)(TextureBindings.Bound >> FMetalTextureMask(64));
2737   Цикл с условием — while(HiTextures)
2739     Объявляет — uint32 Index = __builtin_ctzll(HiTextures);
2740     Обновляет HiTextures операцией &= с ~(uint64(1) << uint64(Index))
2741     Обновляет Index операцией += с 64
2743     Если (Index < ML_MaxTextures && TextureBindings.Textures[Index])
2745       Вызывает CommandEncoder.SetShaderTexture(Type, TextureBindings.Textures[Index], Index, TextureBindings.Usage[Index])
2749   Записывает в TextureBindings.Bound значение FMetalTextureMask(LoTextures) | (FMetalTextureMask(HiTextures) << FMetalTextureMask(64))
2750   Вызывает check(TextureBindings.Bound == 0)
2751   Ветка препроцессора — #else
2752     Цикл с условием — while(TextureBindings.Bound)
2754       Объявляет — uint32 Index = __builtin_ctz(TextureBindings.Bound);
2755       Обновляет TextureBindings.Bound операцией &= с ~(FMetalTextureMask(FMetalTextureMask(1) << FMetalTextureMask(Index)))
2757       Если (Index < ML_MaxTextures && TextureBindings.Textures[Index])
2759         Вызывает CommandEncoder.SetShaderTexture(Type, TextureBindings.Textures[Index], Index, TextureBindings.Usage[Index])
2764 Объявляет — FMetalSamplerBindings& SamplerBindings = ShaderSamplers[Frequency];
2765 Цикл с условием — while(SamplerBindings.Bound)
2767   Объявляет — uint32 Index = __builtin_ctz(SamplerBindings.Bound);
2768   Обновляет SamplerBindings.Bound операцией &= с ~(1 << Index)
2770   Если (Index < ML_MaxSamplers && SamplerBindings.Samplers[Index])
2772     Вызывает CommandEncoder.SetShaderSamplerState(Type, SamplerBindings.Samplers[Index], Index)
```

<a id="sym-1169123"></a>

## FMetalStateCache::ReleaseDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2777 · function

```
void FMetalStateCache::ReleaseDescriptor(MTL::RenderPassDescriptor * Desc)
```

AST · строки 2777–2780

```
2779 Вызывает FMetalRenderPassDescriptorPool::Get().ReleaseDescriptor(Desc)
```

<a id="sym-1169124"></a>

## FMetalStateCache::ClearPreviousComputeState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.cpp, строка 2782 · function

```
void FMetalStateCache::ClearPreviousComputeState()
```

Передаёт управление PreviousComputeShader.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2782–2785

```
2784 Вызывает PreviousComputeShader.SafeRelease()
```

<a id="sym-1169125"></a>

## FMetalStateCache::FMetalStateCache

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 47 · prototype

```
FMetalStateCache::FMetalStateCache(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169055)

<a id="sym-1169126"></a>

## FMetalStateCache::~FMetalStateCache

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 48 · prototype

```
FMetalStateCache::~FMetalStateCache()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169056)

<a id="sym-1169127"></a>

## FMetalStateCache::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 51 · prototype

```
void FMetalStateCache::Reset()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169058)

Комментарий исходника

```
Reset cached state for reuse
```

<a id="sym-1169128"></a>

## FMetalStateCache::ResetBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 54 · prototype

```
void FMetalStateCache::ResetBindings()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169059)

Комментарий исходника

```
Reset bindings between encoders
```

<a id="sym-1169129"></a>

## FMetalStateCache::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 56 · prototype

```
void FMetalStateCache::SetScissorRect(bool const bEnable,MTL::ScissorRect const & Rect)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169061)

<a id="sym-1169130"></a>

## FMetalStateCache::SetBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 57 · prototype

```
void FMetalStateCache::SetBlendFactor(FLinearColor const & InBlendFactor)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169062)

<a id="sym-1169131"></a>

## FMetalStateCache::SetStencilRef

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 58 · prototype

```
void FMetalStateCache::SetStencilRef(uint32 const InStencilRef)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169063)

<a id="sym-1169132"></a>

## FMetalStateCache::SetComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 59 · prototype

```
void FMetalStateCache::SetComputeShader(FMetalComputeShader * InComputeShader)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169066)

<a id="sym-1169133"></a>

## FMetalStateCache::SetRenderPassInfo

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 60 · prototype

```
bool FMetalStateCache::SetRenderPassInfo(FRHIRenderPassInfo const & InRenderTargets,FMetalQueryBufferRef QueryBuffer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169067)

<a id="sym-1169134"></a>

## FMetalStateCache::InvalidateRenderTargets

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 61 · prototype

```
void FMetalStateCache::InvalidateRenderTargets(void)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169068)

<a id="sym-1169135"></a>

## FMetalStateCache::SetRenderTargetsActive

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 62 · prototype

```
void FMetalStateCache::SetRenderTargetsActive(bool const bActive)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169069)

<a id="sym-1169136"></a>

## FMetalStateCache::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 63 · prototype

```
void FMetalStateCache::SetViewport(const MTL::Viewport & InViewport)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169071)

<a id="sym-1169137"></a>

## FMetalStateCache::SetViewports

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 64 · prototype

```
void FMetalStateCache::SetViewports(const MTL::Viewport InViewport[],uint32 Count)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169074)

<a id="sym-1169138"></a>

## FMetalStateCache::SetVertexStream

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 65 · prototype

```
void FMetalStateCache::SetVertexStream(uint32 const Index,FMetalBufferPtr Buffer,FMetalBufferData * Bytes,uint32 const Offset,uint32 const Length)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169075)

<a id="sym-1169139"></a>

## FMetalStateCache::SetGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 66 · prototype

```
void FMetalStateCache::SetGraphicsPipelineState(FMetalGraphicsPipelineState * State)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169077)

<a id="sym-1169140"></a>

## FMetalStateCache::BindUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 67 · prototype

```
void FMetalStateCache::BindUniformBuffer(EMetalShaderStages const Freq,uint32 const BufferIndex,FRHIUniformBuffer * BufferRHI)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169080)

<a id="sym-1169141"></a>

## FMetalStateCache::SetVisibilityResultMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 74 · prototype

```
void FMetalStateCache::SetVisibilityResultMode(MTL::VisibilityResultMode const Mode,NS::UInteger const Offset)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169081)

Комментарий исходника

```
Monitor if samples pass the depth and stencil tests.
@param Mode Controls if the counter is disabled or moniters passing samples.
@param Offset The offset relative to the occlusion query buffer provided when the command encoder was created.  offset must be a multiple of 8.
```

<a id="sym-1169142"></a>

## FMetalStateCache::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 89 · prototype

```
void FMetalStateCache::SetShaderBuffer(EMetalShaderStages const Frequency,FMetalBufferPtr Buffer,FMetalBufferData * const Bytes,NS::UInteger const Offset,NS::UInteger const Length,NS::UInteger const Index,MTL::ResourceUsage const Usage,EPixelFormat const Format=PF_Unknown,NS::UInteger const ElementRowPitch=0,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> ReferencedResources={} )
```

[Разбор связанной реализации](symbols-1170.md#sym-1169084)

Комментарий исходника

```
Set a global buffer for the specified shader frequency at the given bind point index.
@param Frequency The shader frequency to modify.
@param Buffer The buffer to bind or nullptr to clear.
@param Bytes The FMetalBufferData to bind or nullptr to clear.
@param Offset The offset in the buffer or 0 when Buffer is nullptr.
@param Offset The length of data (caller accounts for Offset) in the buffer or 0 when Buffer is nullptr.
@param Index The index to modify.
@param Usage The resource usage flags.
@param Format The UAV pixel format.
@param ReferencedResources The resources indirectly used by the bound buffer.
```

<a id="sym-1169143"></a>

## FMetalStateCache::SetShaderBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 110 · prototype

```
void FMetalStateCache::SetShaderBuffer(EMetalShaderStages const Frequency,FMetalAccelerationStructure * AccelerationStructure,NS::UInteger const Index,TArray<TTuple<MTL::Resource *,MTL::ResourceUsage>> BLAS)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169085)

Комментарий исходника

```
Set a global acceleration structure for the specified shader frequency at the given bind point index.
@param Frequency The shader frequency to modify.
@param AccelerationStructure The acceleration structure to bind or nullptr to clear.
@param Index The index to modify.
@param BLAS The resources indirectly used by the bound buffer.
```

<a id="sym-1169144"></a>

## FMetalStateCache::CacheHeapResidency

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 114 · prototype

```
void FMetalStateCache::CacheHeapResidency(MTL::Heap * InHeap,EMetalShaderStages const Frequency)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169086)

<a id="sym-1169145"></a>

## FMetalStateCache::CacheOrSkipResourceResidencyUpdate

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 115 · prototype

```
void FMetalStateCache::CacheOrSkipResourceResidencyUpdate(MTL::Resource * InResource,EMetalShaderStages const Frequency,bool bReadOnly,bool bForceUseResource=false)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169087)

<a id="sym-1169146"></a>

## FMetalStateCache::IRMakeSRVResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 117 · prototype

```
void FMetalStateCache::IRMakeSRVResident(EMetalShaderStages const Frequency,FMetalShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169088)

<a id="sym-1169147"></a>

## FMetalStateCache::IRMakeUAVResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 118 · prototype

```
void FMetalStateCache::IRMakeUAVResident(EMetalShaderStages const Frequency,FMetalUnorderedAccessView * UAV)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169089)

<a id="sym-1169148"></a>

## FMetalStateCache::IRMakeTextureResident

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 119 · prototype

```
void FMetalStateCache::IRMakeTextureResident(EMetalShaderStages const Frequency,MTL::Texture * Texture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169090)

<a id="sym-1169149"></a>

## FMetalStateCache::IRBindUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 121 · prototype

```
void FMetalStateCache::IRBindUniformBuffer(EMetalShaderStages const Frequency,int32 Index,FMetalUniformBuffer * UB)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169092)

<a id="sym-1169150"></a>

## FMetalStateCache::IRBindPackedUniforms

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 122 · prototype

```
void FMetalStateCache::IRBindPackedUniforms(EMetalShaderStages const Frequency,int32 Index,uint8 const * Bytes,const uint32 Size,FMetalBufferPtr & Buffer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169091)

<a id="sym-1169151"></a>

## FMetalStateCache::IRSideUploadToBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 129 · prototype

```
FMetalBufferPtr FMetalStateCache::IRSideUploadToBuffer(void const * Content,uint64 Size)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169104)

Комментарий исходника

```
Write GPU data to ring buffer on CPU, returns GPU address of data written
@param Content Data to upload
@param Size Size in bytes
```

<a id="sym-1169152"></a>

## FMetalStateCache::FlushUsedResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 132 · prototype

```
void FMetalStateCache::FlushUsedResources(FMetalCommandEncoder * Encoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169105)

<a id="sym-1169153"></a>

## FMetalStateCache::IRBindResourcesToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 135 · prototype

```
void FMetalStateCache::IRBindResourcesToEncoder(ShaderType Shader,FMetalCommandEncoder * Encoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169106)

<a id="sym-1169154"></a>

## FMetalStateCache::IRMapVertexBuffers

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 137 · prototype

```
void FMetalStateCache::IRMapVertexBuffers(MTL::RenderCommandEncoder * Encoder,bool bBindForMeshShaders=false)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169107)

<a id="sym-1169155"></a>

## FMetalStateCache::SetShaderTexture

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 147 · prototype

```
void FMetalStateCache::SetShaderTexture(EMetalShaderStages const Frequency,MTL::Texture * Texture,NS::UInteger const Index,MTL::ResourceUsage const Usage)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169093)

Комментарий исходника

```
Set a global texture for the specified shader frequency at the given bind point index.
@param Frequency The shader frequency to modify.
@param Texture The texture to bind or nullptr to clear.
@param Index The index to modify.
@param Usage The resource usage flags.
```

<a id="sym-1169156"></a>

## FMetalStateCache::SetShaderSamplerState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 155 · prototype

```
void FMetalStateCache::SetShaderSamplerState(EMetalShaderStages const Frequency,FMetalSamplerState * const Sampler,NS::UInteger const Index)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169094)

Комментарий исходника

```
Set a global sampler for the specified shader frequency at the given bind point index.
@param Frequency The shader frequency to modify.
@param Sampler The sampler state to bind or nullptr to clear.
@param Index The index to modify.
```

<a id="sym-1169157"></a>

## FMetalStateCache::SetShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 157 · prototype

```
void FMetalStateCache::SetShaderResourceView(EMetalShaderStages ShaderStage,uint32 BindIndex,FMetalShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169096)

<a id="sym-1169158"></a>

## FMetalStateCache::SetShaderUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 158 · prototype

```
void FMetalStateCache::SetShaderUnorderedAccessView(EMetalShaderStages ShaderStage,uint32 BindIndex,FMetalUnorderedAccessView * UAV)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169097)

<a id="sym-1169159"></a>

## FMetalStateCache::SetStateDirty

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 159 · prototype

```
void FMetalStateCache::SetStateDirty(void)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169112)

<a id="sym-1169160"></a>

## FMetalStateCache::SetShaderBufferDirty

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 160 · prototype

```
void FMetalStateCache::SetShaderBufferDirty(EMetalShaderStages const Frequency,NS::UInteger const Index)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169113)

<a id="sym-1169161"></a>

## FMetalStateCache::SetRenderStoreActions

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 161 · prototype

```
void FMetalStateCache::SetRenderStoreActions(FMetalCommandEncoder & CommandEncoder,bool const bConditionalSwitch=false)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169114)

<a id="sym-1169162"></a>

## FMetalStateCache::SetRenderState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 162 · prototype

```
void FMetalStateCache::SetRenderState(FMetalCommandEncoder & CommandEncoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169116)

<a id="sym-1169163"></a>

## FMetalStateCache::CommitRenderResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 164 · prototype

```
void FMetalStateCache::CommitRenderResources(FMetalCommandEncoder * Raster)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169108)

<a id="sym-1169164"></a>

## FMetalStateCache::CommitComputeResources

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 165 · prototype

```
void FMetalStateCache::CommitComputeResources(FMetalCommandEncoder * Compute)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169109)

<a id="sym-1169165"></a>

## FMetalStateCache::CommitResourceTable

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 167 · prototype

```
void FMetalStateCache::CommitResourceTable(EMetalShaderStages const Frequency,MTL::FunctionType const Type,FMetalCommandEncoder & CommandEncoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169122)

<a id="sym-1169166"></a>

## FMetalStateCache::StartRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 168 · prototype

```
void FMetalStateCache::StartRenderPass(const FRHIRenderPassInfo & Info,FMetalQueryBufferRef QueryBuffer,MTL::RenderPassDescriptor * InDesc,bool bInIsParallelContext)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169110)

<a id="sym-1169167"></a>

## FMetalStateCache::EndRenderPass

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 169 · prototype

```
void FMetalStateCache::EndRenderPass()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169111)

<a id="sym-1169168"></a>

## FMetalStateCache::GetShaderParameters

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 171 · function

```
FMetalShaderParameterCache & FMetalStateCache::GetShaderParameters(EMetalShaderStages const Stage)
```

Возвращает результат индексирования ShaderParameters значением Stage. Проверка допустимости индекса внутри оператора [] зависит от типа ShaderParameters.

Границы Ctags · строки 171–171

```
171 Возвращает ShaderParameters[Stage]
```

<a id="sym-1169169"></a>

## FMetalStateCache::GetBlendFactor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 172 · function

```
FLinearColor const & FMetalStateCache::GetBlendFactor() const
```

Границы Ctags · строки 172–172

```
172 Возвращает BlendFactor
```

<a id="sym-1169170"></a>

## FMetalStateCache::GetStencilRef

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 173 · function

```
uint32 FMetalStateCache::GetStencilRef() const
```

AST · строки 173–173

```
173 Возвращает StencilRef
```

<a id="sym-1169171"></a>

## FMetalStateCache::GetDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 174 · function

```
FMetalDepthStencilState * FMetalStateCache::GetDepthStencilState() const
```

AST · строки 174–174

```
174 Возвращает DepthStencilState
```

<a id="sym-1169172"></a>

## FMetalStateCache::GetRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 175 · function

```
FMetalRasterizerState * FMetalStateCache::GetRasterizerState() const
```

AST · строки 175–175

```
175 Возвращает RasterizerState
```

<a id="sym-1169173"></a>

## FMetalStateCache::GetGraphicsPSO

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 176 · function

```
FMetalGraphicsPipelineState * FMetalStateCache::GetGraphicsPSO() const
```

AST · строки 176–176

```
176 Возвращает GraphicsPSO
```

<a id="sym-1169174"></a>

## FMetalStateCache::GetComputeShader

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 177 · function

```
FMetalComputeShader * FMetalStateCache::GetComputeShader() const
```

AST · строки 177–177

```
177 Возвращает ComputeShader
```

<a id="sym-1169175"></a>

## FMetalStateCache::GetFrameBufferSize

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 178 · function

```
CGSize FMetalStateCache::GetFrameBufferSize() const
```

AST · строки 178–178

```
178 Возвращает FrameBufferSize
```

<a id="sym-1169176"></a>

## FMetalStateCache::GetRenderPassInfo

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 179 · function

```
FRHIRenderPassInfo const & FMetalStateCache::GetRenderPassInfo() const
```

Границы Ctags · строки 179–179

```
179 Возвращает RenderPassInfo
```

<a id="sym-1169177"></a>

## FMetalStateCache::GetNumRenderTargets

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 180 · function

```
int32 FMetalStateCache::GetNumRenderTargets()
```

AST · строки 180–180

```
180 Возвращает bHasValidColorTarget ? RenderPassInfo.GetNumColorRenderTargets() : -1
```

<a id="sym-1169178"></a>

## FMetalStateCache::GetHasValidRenderTarget

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 181 · function

```
bool FMetalStateCache::GetHasValidRenderTarget() const
```

AST · строки 181–181

```
181 Возвращает bHasValidRenderTarget
```

<a id="sym-1169179"></a>

## FMetalStateCache::GetHasValidColorTarget

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 182 · function

```
bool FMetalStateCache::GetHasValidColorTarget() const
```

AST · строки 182–182

```
182 Возвращает bHasValidColorTarget
```

<a id="sym-1169180"></a>

## FMetalStateCache::GetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 183 · function

```
const MTL::Viewport & FMetalStateCache::GetViewport(uint32 const Index) const
```

Границы Ctags · строки 183–183

```
183 Вызывает check(Index < ML_MaxViewports)
183 Возвращает Viewport[Index]
```

<a id="sym-1169181"></a>

## FMetalStateCache::GetVertexBufferSize

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 184 · prototype

```
uint32 FMetalStateCache::GetVertexBufferSize(uint32 const Index)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169076)

<a id="sym-1169182"></a>

## FMetalStateCache::GetRenderTargetArraySize

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 185 · function

```
uint32 FMetalStateCache::GetRenderTargetArraySize() const
```

AST · строки 185–185

```
185 Возвращает RenderTargetArraySize
```

<a id="sym-1169183"></a>

## FMetalStateCache::GetVisibilityResultsBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 186 · function

```
FMetalQueryBufferRef FMetalStateCache::GetVisibilityResultsBuffer() const
```

AST · строки 186–186

```
186 Возвращает VisibilityResults
```

<a id="sym-1169184"></a>

## FMetalStateCache::NeedsToSetRenderTarget

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 187 · prototype

```
bool FMetalStateCache::NeedsToSetRenderTarget(const FRHIRenderPassInfo & RenderPassInfo)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169083)

<a id="sym-1169185"></a>

## FMetalStateCache::HasValidDepthStencilSurface

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 188 · function

```
bool FMetalStateCache::HasValidDepthStencilSurface() const
```

Возвращает результат IsValidRef с аргументами DepthStencilSurface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает IsValidRef(DepthStencilSurface)
```

<a id="sym-1169186"></a>

## FMetalStateCache::GetRenderPassDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 190 · function

```
MTL::RenderPassDescriptor * FMetalStateCache::GetRenderPassDescriptor(void) const
```

AST · строки 190–190

```
190 Возвращает RenderPassDesc
```

<a id="sym-1169187"></a>

## FMetalStateCache::GetSampleCount

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 192 · function

```
uint32 FMetalStateCache::GetSampleCount(void) const
```

AST · строки 192–192

```
192 Возвращает SampleCount
```

<a id="sym-1169188"></a>

## FMetalStateCache::GetPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 193 · prototype

```
FMetalShaderPipeline * FMetalStateCache::GetPipelineState() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169078)

<a id="sym-1169189"></a>

## FMetalStateCache::GetPrimitiveType

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 194 · prototype

```
EPrimitiveType FMetalStateCache::GetPrimitiveType()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169079)

<a id="sym-1169190"></a>

## FMetalStateCache::GetVisibilityResultMode

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 195 · function

```
MTL::VisibilityResultMode FMetalStateCache::GetVisibilityResultMode()
```

AST · строки 195–195

```
195 Возвращает VisibilityMode
```

<a id="sym-1169191"></a>

## FMetalStateCache::GetVisibilityResultOffset

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 196 · function

```
uint32 FMetalStateCache::GetVisibilityResultOffset()
```

AST · строки 196–196

```
196 Возвращает VisibilityOffset
```

<a id="sym-1169192"></a>

## FMetalStateCache::SetRenderPipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 198 · prototype

```
void FMetalStateCache::SetRenderPipelineState(FMetalCommandEncoder & CommandEncoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169120)

<a id="sym-1169193"></a>

## FMetalStateCache::SetComputePipelineState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 199 · prototype

```
void FMetalStateCache::SetComputePipelineState(FMetalCommandEncoder & CommandEncoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169121)

<a id="sym-1169194"></a>

## FMetalStateCache::FlushVisibilityResults

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 200 · prototype

```
void FMetalStateCache::FlushVisibilityResults(FMetalCommandEncoder & CommandEncoder)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169115)

<a id="sym-1169195"></a>

## FMetalStateCache::ReleaseDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 202 · prototype

```
void FMetalStateCache::ReleaseDescriptor(MTL::RenderPassDescriptor * Desc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169123)

<a id="sym-1169196"></a>

## FMetalStateCache::ClearPreviousComputeState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 203 · prototype

```
void FMetalStateCache::ClearPreviousComputeState()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169124)

<a id="sym-1169197"></a>

## FMetalStateCache::SetOverriddenDescriptorHeap

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 206 · function

```
void FMetalStateCache::SetOverriddenDescriptorHeap(FMetalDescriptorHeap * InHeap)
```

Выполняет присваивание OverriddenDescriptorHeap из InHeap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в OverriddenDescriptorHeap значение InHeap
```

<a id="sym-1169198"></a>

## FMetalStateCache::ConditionalUpdateBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 211 · prototype

```
void FMetalStateCache::ConditionalUpdateBackBuffer(FMetalSurface & Surface)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169082)

<a id="sym-1169199"></a>

## FMetalStateCache::SetDepthStencilState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 213 · prototype

```
void FMetalStateCache::SetDepthStencilState(FMetalDepthStencilState * InDepthStencilState)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169064)

<a id="sym-1169200"></a>

## FMetalStateCache::SetRasterizerState

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 214 · prototype

```
void FMetalStateCache::SetRasterizerState(FMetalRasterizerState * InRasterizerState)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169065)

<a id="sym-1169201"></a>

## FMetalStateCache::SetResourcesFromTables

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 217 · prototype

```
void FMetalStateCache::SetResourcesFromTables(ShaderType Shader,CrossCompiler::EShaderStage ShaderStage)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169098)

<a id="sym-1169202"></a>

## FMetalStateCache::SetViewport

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 219 · prototype

```
void FMetalStateCache::SetViewport(uint32 Index,const MTL::Viewport & InViewport)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169072)

<a id="sym-1169203"></a>

## FMetalStateCache::SetScissorRect

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 220 · prototype

```
void FMetalStateCache::SetScissorRect(uint32 Index,bool const bEnable,MTL::ScissorRect const & Rect)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169073)

<a id="sym-1169204"></a>

## FMetalStateCache::Validate

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 222 · prototype

```
void FMetalStateCache::Validate()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169119)

<a id="sym-1169205"></a>

## FMetalStateCache::ValidateFunctionBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 223 · prototype

```
bool FMetalStateCache::ValidateFunctionBindings(FMetalShaderPipeline * Pipeline,EMetalShaderFrequency Frequency,uint8 SideTableIndex)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169118)

<a id="sym-1169206"></a>

## FMetalStateCache::EnsureTextureAndType

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 227 · prototype

```
void FMetalStateCache::EnsureTextureAndType(EMetalShaderStages Stage,uint32 Index,const TMap<uint8,uint8> & TexTypes) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169117)

<a id="sym-1169207"></a>

## FMetalStateCache::FMetalBufferBinding::FMetalBufferBinding

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 233 · function

```
FMetalStateCache::FMetalBufferBinding::FMetalBufferBinding()
```

AST · строки 233–233

```
233 Инициализирует — : Bytes(nullptr), Offset(0), Length(0), Usage((MTL::ResourceUsage)0), ReferencedResources{}
233 Пустое тело функции.
```

<a id="sym-1169208"></a>

## FMetalStateCache::FMetalBufferBindings::FMetalBufferBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 257 · function

```
FMetalStateCache::FMetalBufferBindings::FMetalBufferBindings()
```

AST · строки 257–257

```
257 Инициализирует — : Bound(0)
257 Пустое тело функции.
```

<a id="sym-1169209"></a>

## FMetalStateCache::FMetalTextureBindings::FMetalTextureBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 269 · function

```
FMetalStateCache::FMetalTextureBindings::FMetalTextureBindings()
```

AST · строки 269–269

```
269 Инициализирует — : Bound(0)
269 Вызывает FMemory::Memzero(Usage)
```

<a id="sym-1169210"></a>

## FMetalStateCache::FMetalSamplerBindings::FMetalSamplerBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 281 · function

```
FMetalStateCache::FMetalSamplerBindings::FMetalSamplerBindings()
```

AST · строки 281–281

```
281 Инициализирует — : Bound(0)
281 Пустое тело функции.
```

<a id="sym-1169211"></a>

## FMetalStateCache::InternalResetStageBindings

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 289 · prototype

```
void FMetalStateCache::InternalResetStageBindings()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169057)

<a id="sym-1169212"></a>

## FMetalRenderPassDescriptorPool::FMetalRenderPassDescriptorPool

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 368 · function

```
FMetalRenderPassDescriptorPool::FMetalRenderPassDescriptorPool()
```

AST · строки 368–369

```
369 Пустое тело функции.
```

<a id="sym-1169213"></a>

## FMetalRenderPassDescriptorPool::~FMetalRenderPassDescriptorPool

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 371 · function

```
FMetalRenderPassDescriptorPool::~FMetalRenderPassDescriptorPool()
```

AST · строки 371–372

```
372 Пустое тело функции.
```

<a id="sym-1169214"></a>

## FMetalRenderPassDescriptorPool::CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 374 · function

```
MTL::RenderPassDescriptor * FMetalRenderPassDescriptorPool::CreateDescriptor()
```

AST · строки 374–383

```
376 Объявляет — MTL::RenderPassDescriptor* Desc = Cache.Pop();
377 Если (!Desc)
379   Записывает в Desc значение MTL::RenderPassDescriptor::alloc()->init()
380   Вызывает check(Desc)
382 Возвращает Desc
```

<a id="sym-1169215"></a>

## FMetalRenderPassDescriptorPool::ReleaseDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 385 · function

```
void FMetalRenderPassDescriptorPool::ReleaseDescriptor(MTL::RenderPassDescriptor * Desc)
```

AST · строки 385–413

```
387 Объявляет — MTL::RenderPassColorAttachmentDescriptorArray* Attachments = Desc->colorAttachments();
388 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
390   Объявляет — MTL::RenderPassColorAttachmentDescriptor* Color = Attachments->object(i);
391   Вызывает Color->setTexture(nullptr)
392   Вызывает Color->setResolveTexture(nullptr)
393   Вызывает Color->setStoreAction(MTL::StoreActionStore)
396 Объявляет — MTL::RenderPassDepthAttachmentDescriptor* Depth = Desc->depthAttachment();
397 Вызывает Depth->setTexture(nullptr)
398 Вызывает Depth->setResolveTexture(nullptr)
399 Вызывает Depth->setStoreAction(MTL::StoreActionStore)
401 Объявляет — MTL::RenderPassStencilAttachmentDescriptor* Stencil = Desc->stencilAttachment();
402 Вызывает Stencil->setTexture(nullptr)
403 Вызывает Stencil->setResolveTexture(nullptr)
404 Вызывает Stencil->setStoreAction(MTL::StoreActionStore)
406 Вызывает Desc->setVisibilityResultBuffer(nullptr)
408 Ветка препроцессора — #if PLATFORM_MAC
409   Вызывает Desc->setRenderTargetArrayLength(1)
412 Вызывает Cache.Push(Desc)
```

<a id="sym-1169216"></a>

## FMetalRenderPassDescriptorPool::Get

Source/Runtime/Apple/MetalRHI/Private/MetalStateCache.h, строка 415 · function

```
FMetalRenderPassDescriptorPool & FMetalRenderPassDescriptorPool::Get()
```

Границы Ctags · строки 415–419

```
417 Объявляет — static FMetalRenderPassDescriptorPool sSelf;
418 Возвращает sSelf
```

<a id="sym-1169217"></a>

## MakeStaticSampler

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.cpp, строка 13 · function

```
MTL::SamplerDescriptor * MakeStaticSampler(MTL::SamplerMinMagFilter MinFilter,MTL::SamplerMinMagFilter MaxFilter,MTL::SamplerMipFilter MipFilter,MTL::SamplerAddressMode WrapMode)
```

AST · строки 13–30

```
15 Объявляет — MTL::SamplerDescriptor* Desc = MTL::SamplerDescriptor::alloc()->init();
16 Вызывает Desc->setMinFilter(MinFilter)
17 Вызывает Desc->setMagFilter(MaxFilter)
18 Вызывает Desc->setMipFilter(MipFilter)
19 Вызывает Desc->setSAddressMode(WrapMode)
20 Вызывает Desc->setTAddressMode(WrapMode)
21 Вызывает Desc->setRAddressMode(WrapMode)
22 Вызывает Desc->setMaxAnisotropy(1)
23 Вызывает Desc->setCompareFunction(MTL::CompareFunctionNever)
24 Вызывает Desc->setBorderColor(MTL::SamplerBorderColorTransparentBlack)
25 Вызывает Desc->setLodMinClamp(0.0f)
26 Вызывает Desc->setLodMaxClamp(FLT_MAX)
27 Вызывает Desc->setSupportArgumentBuffers(true)
29 Возвращает Desc
```

<a id="sym-1169218"></a>

## FMetalStaticSamplers::FMetalStaticSamplers

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.cpp, строка 32 · function

```
FMetalStaticSamplers::FMetalStaticSamplers(FMetalDevice & Device)
```

AST · строки 32–59

```
33 Инициализирует — : StaticSamplersTable(nullptr)
35 Записывает в MetalStaticSamplerDescs[0] значение MakeStaticSampler(MTL::SamplerMinMagFilterNearest, MTL::SamplerMinMagFilterNearest, MTL::SamplerMipFilterNearest, MTL::SamplerAddressModeRepeat)
36 Записывает в MetalStaticSamplerDescs[1] значение MakeStaticSampler(MTL::SamplerMinMagFilterNearest, MTL::SamplerMinMagFilterNearest, MTL::SamplerMipFilterNearest, MTL::SamplerAddressModeClampToEdge)
38 Записывает в MetalStaticSamplerDescs[2] значение MakeStaticSampler(MTL::SamplerMinMagFilterLinear, MTL::SamplerMinMagFilterLinear, MTL::SamplerMipFilterNearest, MTL::SamplerAddressModeRepeat)
39 Записывает в MetalStaticSamplerDescs[3] значение MakeStaticSampler(MTL::SamplerMinMagFilterLinear, MTL::SamplerMinMagFilterLinear, MTL::SamplerMipFilterNearest, MTL::SamplerAddressModeClampToEdge)
41 Записывает в MetalStaticSamplerDescs[4] значение MakeStaticSampler(MTL::SamplerMinMagFilterLinear, MTL::SamplerMinMagFilterLinear, MTL::SamplerMipFilterLinear, MTL::SamplerAddressModeRepeat)
42 Записывает в MetalStaticSamplerDescs[5] значение MakeStaticSampler(MTL::SamplerMinMagFilterLinear, MTL::SamplerMinMagFilterLinear, MTL::SamplerMipFilterLinear, MTL::SamplerAddressModeClampToEdge)
44 Объявляет — IRDescriptorTableEntry SamplerTableContent[MAX_STATIC_SAMPLERS];
45 Цикл — for (uint32 Idx = 0; Idx < MAX_STATIC_SAMPLERS; Idx++)
47   Объявляет — MTL::SamplerState* SamplerState = Device.GetDevice()->newSamplerState(MetalStaticSamplerDescs[Idx]);
48   Вызывает check(SamplerState)
49   Вызывает StaticSamplers.Add(SamplerState)
51   Вызывает IRDescriptorTableSetSampler(&SamplerTableContent[Idx], SamplerState, 0.0f)
54 Объявляет — constexpr uint64 TableSize = MAX_STATIC_SAMPLERS * sizeof(IRDescriptorTableEntry);
56 Записывает в StaticSamplersTable значение Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, TableSize, BUF_Static, MTL::StorageModeShared))
58 Вызывает memcpy(StaticSamplersTable->Contents(), SamplerTableContent, TableSize)
```

<a id="sym-1169219"></a>

## FMetalStaticSamplers::~FMetalStaticSamplers

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.cpp, строка 61 · function

```
FMetalStaticSamplers::~FMetalStaticSamplers()
```

AST · строки 61–70

```
63 Цикл — for (uint32 Idx = 0; Idx < MAX_STATIC_SAMPLERS; Idx++)
65   Вызывает FMetalDynamicRHI::Get().DeferredDelete(MetalStaticSamplerDescs[Idx])
66   Вызывает FMetalDynamicRHI::Get().DeferredDelete(StaticSamplers[Idx])
69 Вызывает FMetalDynamicRHI::Get().DeferredDelete(StaticSamplersTable)
```

<a id="sym-1169220"></a>

## FMetalStaticSamplers::GetGPUAddress

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.cpp, строка 72 · function

```
uint64 FMetalStaticSamplers::GetGPUAddress() const
```

Возвращает результат StaticSamplersTable->GetGPUAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает StaticSamplersTable->GetGPUAddress()
```

<a id="sym-1169221"></a>

## FMetalStaticSamplers::FMetalStaticSamplers

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.h, строка 22 · prototype

```
FMetalStaticSamplers::FMetalStaticSamplers(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169218)

<a id="sym-1169222"></a>

## FMetalStaticSamplers::~FMetalStaticSamplers

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.h, строка 23 · prototype

```
FMetalStaticSamplers::~FMetalStaticSamplers()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169219)

<a id="sym-1169223"></a>

## FMetalStaticSamplers::GetGPUAddress

Source/Runtime/Apple/MetalRHI/Private/MetalStaticSamplers.h, строка 25 · prototype

```
uint64 FMetalStaticSamplers::GetGPUAddress() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169220)

<a id="sym-1169224"></a>

## FMetalThread::FMetalThread

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 37 · function

```
FMetalThread::FMetalThread(TCHAR const * Name,EThreadPriority Priority,FMetalDynamicRHI * RHI,FQueueFunc QueueFunc)
```

AST · строки 37–42

```
38 Инициализирует — : RHI(RHI) , QueueFunc(QueueFunc) , Event(FPlatformProcess::GetSynchEventFromPool(true)) , Thread(FRunnableThread::Create(this, Name, 0, Priority))
42 Пустое тело функции.
```

<a id="sym-1169225"></a>

## FMetalThread::~FMetalThread

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 44 · function

```
FMetalThread::~FMetalThread()
```

AST · строки 44–52

```
46 Записывает в bExit значение true
48 Вызывает Event->Trigger()
50 Вызывает Thread->WaitForCompletion()
51 Операция — delete Thread
```

<a id="sym-1169226"></a>

## FMetalThread::Kick

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 54 · function

```
void FMetalThread::Kick() const
```

AST · строки 54–58

```
56 Вызывает check(Event)
57 Вызывает Event->Trigger()
```

<a id="sym-1169227"></a>

## FMetalThread::Join

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 60 · function

```
void FMetalThread::Join() const
```

Передаёт управление Thread->WaitForCompletion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1169228"></a>

## FMetalThread::Run

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 66 · function

```
uint32 FMetalThread::Run()
```

AST с фрагментами · строки 66–83

```
68 Цикл с условием — while (!bExit)
71   Объявляет — FMetalDynamicRHI::FProcessResult Result;
72   Тело цикла — do
72     Записывает в Result значение (RHI->*QueueFunc)()
72   Условие продолжения — (EnumHasAllFlags(Result.Status, FMetalDynamicRHI::EQueueStatus::Processed))
75   Вызывает Event->Wait(1)
76   Вызывает Event->Reset()
80 Цикл с условием — while (EnumHasAllFlags((RHI->*QueueFunc)().Status, FMetalDynamicRHI::EQueueStatus::Pending))
82 Возвращает 0
```

<a id="sym-1169229"></a>

## FMetalDynamicRHI::InitializeSubmissionPipe

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 94 · function

```
void FMetalDynamicRHI::InitializeSubmissionPipe()
```

AST · строки 94–137

```
96 Если (FPlatformProcess::SupportsMultithreading())
98   Ветка препроцессора — #if METAL_USE_INTERRUPT_THREAD
99     Объявляет — bool bUseInterruptThread = CVarMetalRHIUseInterruptThread.GetValueOnAnyThread() == 1;
100     Если (bUseInterruptThread)
102       Записывает в InterruptThread значение new FMetalThread(TEXT("RHIInterruptThread"), TPri_Highest, this, &FMetalDynamicRHI::ProcessInterruptQueue)
106   Ветка препроцессора — #if METAL_USE_SUBMISSION_THREAD
107     Объявляет — bool bUseSubmissionThread = false;
108     Выбор ветви — switch (CVarMetalRHIUseSubmissionThread.GetValueOnAnyThread())
110       Ветка 1
110         Записывает в bUseSubmissionThread значение true
110         Выходит из ближайшего цикла или switch — break;
113     Если (bUseSubmissionThread)
115       Записывает в SubmissionThread значение new FMetalThread(TEXT("RHISubmissionThread"), TPri_Highest, this, &FMetalDynamicRHI::ProcessSubmissionQueue)
122 Объявляет — TArray<FMetalPayload*> Payloads;
123 Объявляет — TArray<UE::RHI::GPUProfiler::FQueue> ProfilerQueues;
125 Вызывает ForEachQueue([&](FMetalCommandQueue& Queue) { FMetalPayload* Payload = Payloads.Emplace_GetRef(new FMetalPayload(Queue)); Payload->Timing = CurrentTimingPerQueue.CreateNew(Queue); ProfilerQueues.Add(Queue.GetProfilerQueue()); })
133 Вызывает UE::RHI::GPUProfiler::InitializeQueues(ProfilerQueues)
135 Вызывает SubmitPayloads(MoveTemp(Payloads))
```

<a id="sym-1169230"></a>

## FMetalDynamicRHI::InitializeSubmissionPipe::__anonfc2c7cf80102

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 126 · function

```
FMetalDynamicRHI::InitializeSubmissionPipe::__anonfc2c7cf80102(FMetalCommandQueue& Queue)
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [&]
127 Объявляет — FMetalPayload* Payload = Payloads.Emplace_GetRef(new FMetalPayload(Queue));
128 Записывает в Payload->Timing значение CurrentTimingPerQueue.CreateNew(Queue)
130 Вызывает ProfilerQueues.Add(Queue.GetProfilerQueue())
```

<a id="sym-1169231"></a>

## FMetalDynamicRHI::ShutdownSubmissionPipe

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 139 · function

```
void FMetalDynamicRHI::ShutdownSubmissionPipe()
```

AST · строки 139–152

```
141 Операция — delete SubmissionThread
142 Записывает в SubmissionThread значение nullptr
144 Операция — delete InterruptThread
145 Записывает в InterruptThread значение nullptr
147 Если (EopTask)
149   Вызывает ProcessInterruptQueueUntil(EopTask)
150   Записывает в EopTask значение nullptr
```

<a id="sym-1169232"></a>

## FMetalDynamicRHI::RHIGetUploadContext

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 156 · function

```
IRHIUploadContext * FMetalDynamicRHI::RHIGetUploadContext()
```

AST · строки 156–165

```
158 Объявляет — FMetalRHIUploadContext* Context = MetalUploadContextPool.Pop();
159 Если (!Context)
161   Записывает в Context значение new FMetalRHIUploadContext(*Device)
164 Возвращает static_cast<IRHIUploadContext*>(Context)
```

<a id="sym-1169233"></a>

## FMetalDynamicRHI::RHIFinalizeContexts

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 167 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FMetalDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 167–200

```
169 Операция — MTL_SCOPED_AUTORELEASE_POOL
171 Объявляет — FRHIFinalizeContextsResult Result;
173 Если (FMetalRHIUploadContext* UploadContext = static_cast<FMetalRHIUploadContext*>(Args.UploadContext))
175   Объявляет — FMetalFinalizedCommands Commands;
176   Вызывает UploadContext->Finalize(Commands)
177   Вызывает MetalUploadContextPool.Push(UploadContext)
179   Если (Commands.Num())
181     Записывает в Result.UploadCommandList значение new FMetalFinalizedCommands(MoveTemp(Commands))
185 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
187   Если (FMetalRHICommandContext* Context = static_cast<FMetalRHICommandContext*>(Args.Contexts[Pipeline]))
189     Объявляет — FMetalFinalizedCommands Commands;
190     Вызывает Context->Finalize(Commands)
191     Вызывает Context->ResetContext()
193     Вызывает MetalCommandContextPool.Push(Context)
195     Записывает в Result.CommandLists[Pipeline] значение new FMetalFinalizedCommands(MoveTemp(Commands))
199 Возвращает Result
```

<a id="sym-1169234"></a>

## FMetalDynamicRHI::RHISubmitCommandLists

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 202 · function

```
void FMetalDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 202–205

```
204 Вызывает SubmitCommands(MakeArrayView(reinterpret_cast<FMetalFinalizedCommands**>(Args.CommandLists.GetData()), Args.CommandLists.Num()))
```

<a id="sym-1169235"></a>

## FMetalDynamicRHI::SubmitCommands

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 207 · function

```
void FMetalDynamicRHI::SubmitCommands(TConstArrayView<FMetalFinalizedCommands * > Commands)
```

AST · строки 207–237

```
209 Вызывает SCOPED_NAMED_EVENT_TEXT("CommandList_Submit", FColor::Magenta)
211 Объявляет — TArray<FMetalPayload*> AllPayloads;
212 Перебор — for (FMetalFinalizedCommands* Payloads : Commands)
214   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
215     Объявляет — TSharedPtr<FRHIBreadcrumbAllocatorArray> BreadcrumbAllocators {};
216     Если (Payloads->BreadcrumbAllocators.Num())
218       Записывает в BreadcrumbAllocators значение MakeShared<FRHIBreadcrumbAllocatorArray>(MoveTemp(Payloads->BreadcrumbAllocators))
221     Перебор — for (FMetalPayload* Payload : *Payloads)
223       Записывает в Payload->BreadcrumbRange значение Payloads->BreadcrumbRange
224       Если (BreadcrumbAllocators.IsValid())
226         Вызывает check(!Payload->BreadcrumbAllocators.IsValid())
227         Записывает в Payload->BreadcrumbAllocators значение BreadcrumbAllocators
232   Вызывает AllPayloads.Append(MoveTemp(*Payloads))
233   Операция — delete Payloads
236 Вызывает SubmitPayloads(MoveTemp(AllPayloads))
```

<a id="sym-1169236"></a>

## FMetalDynamicRHI::SubmitPayloads

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 239 · function

```
void FMetalDynamicRHI::SubmitPayloads(TArray<FMetalPayload * > && Payloads)
```

AST · строки 239–264

```
241 Если (Payloads.Num())
243   Вызывает PendingPayloadsForSubmission.Enqueue(new TArray<FMetalPayload*>(MoveTemp(Payloads)))
246 Если (SubmissionThread)
248   Вызывает SubmissionThread->Kick()
250 Иначе
255   Объявляет — FScopeLock Lock(&SubmissionCS);
258   Цикл с условием — while (EnumHasAnyFlags(ProcessSubmissionQueue().Status, EQueueStatus::Processed))
263 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1169237"></a>

## GetMaxExecuteBatchSize

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 266 · function

```
int32 GetMaxExecuteBatchSize()
```

AST с фрагментами · строки 266–273

```
268 Фрагмент с неоднозначным синтаксисом — return
269 Ветка препроцессора — #if UE_BUILD_DEBUG
270   Операция — GRHIGlobals.IsDebugLayerEnabled ? 1 : #endif TNumericLimits<int32>::Max()
```

<a id="sym-1169238"></a>

## FMetalDynamicRHI::ProcessSubmissionQueue

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 275 · function

```
FMetalDynamicRHI::FProcessResult FMetalDynamicRHI::ProcessSubmissionQueue()
```

AST с фрагментами · строки 275–425

```
277 Вызывает SCOPED_NAMED_EVENT_TEXT("SubmissionQueue_Process", FColor::Turquoise)
278 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ProcessSubmissionQueue"))
280 Объявляет — FMetalCommandQueue::FPayloadArray PayloadsToHandDown;
281 Объявляет — FProcessResult Result;
283 Объявляет — auto FlushPayloads = [&PayloadsToHandDown, &Result, DynamicRHI = this]() { if (PayloadsToHandDown.Num() > 0) { Result.Status |= EQueueStatus::Processed; DynamicRHI->FlushBatchedPayloads(PayloadsToHandDown); } };
292 Объявляет — bool bProgress;
293 Объявляет — bool bKickInterruptThread = false;
295 Тело цикла — do
297   Записывает в bProgress значение false
298   Вызывает EnumRemoveFlags(Result.Status, EQueueStatus::Pending)
302   Объявляет — TArray<FMetalPayload*>* Array;
303   Цикл с условием — while (PendingPayloadsForSubmission.Dequeue(Array))
305     Перебор — for (FMetalPayload* Payload : *Array)
307       Вызывает Payload->Queue.PendingSubmission.Enqueue(Payload)
309     Операция — delete Array
325   Вызывает ForEachQueue([&](FMetalCommandQueue& CurrentQueue) { while (true) { TArray<FMetalCommandQueue*, TInlineAllocator<GMetalMaxNumQueues>> QueuesWithPayloads; { FMetalPayload* Payload = CurrentQueue.PendingSubmission.Peek(); if (!Payload) return; // Accumulate the list of fences to await, and their maximum values while (Payload->SyncPointsToWait.Index < Payload->SyncPointsToWait.Num()) { FMetalSyncPointRef& SyncPoint = Payload->SyncPointsToWait[Payload->SyncPointsToWait.Index]; if (!SyncPoint->ResolvedFence.IsSet()) { // Need to wait on a sync point, but the fence value has not been resolved yet // (no other payloads have signaled the sync point yet). // Skip processing this queue, and move on to the next. We will retry later when // further work is submitted, which may contain the sync point we need. Result.Status |= EQueueStatus::Pending; return; } Payload->AddQueueFenceWait( SyncPoint->ResolvedFence->Fence, SyncPoint->ResolvedFence->Value ); Payload->SyncPointsToWait.Index++; bProgress = true; } // All necessary sync points have been resolved. Payload->SyncPointsToWait = {}; CurrentQueue.PendingSubmission.Pop(); bProgress = true; check(!CurrentQueue.PayloadToSubmit); CurrentQueue.PayloadToSubmit = Payload; QueuesWithPayloads.Add(&CurrentQueue); Result.Status |= EQueueStatus::Processed; bKickInterruptThread = true; for (int32 Index = 0; Index < Payload->CommandBuffersToExecute.Num(); Index++) { FMetalCommandBuffer* CurrentCommandBuffer = Payload->CommandBuffersToExecute[Index]; #if !UE_BUILD_SHIPPING MTL::CommandBuffer* MTLCmdBuffer = CurrentCommandBuffer->GetMTLCmdBuffer(); id<MTLLogContainer> logs = (__bridge id<MTLLogContainer>)MTLCmdBuffer->logs(); for (id<MTLFunctionLog> log : logs) { MTL::FunctionLog* FunctionLog = (__bridge MTL::FunctionLog*)log; if(FunctionLog) { MTL::FunctionLogDebugLocation* DebugLocation = FunctionLog->debugLocation(); if(DebugLocation) { UE_LOGF(LogMetal, Warning, "Shader Validation Log:\n functionName: %ls\nencoder: %ls\nline: %lld\ncolumn: %lld", *NSStringToFString(DebugLocation->functionName()), *NSStringToFString(FunctionLog->encoderLabel()), DebugLocation->line(), DebugLocation->column()); } } } #endif CurrentQueue.OcclusionQueries.Append(MoveTemp(CurrentCommandBuffer->OcclusionQueries)); CurrentQueue.TimestampQueries.Append(MoveTemp(CurrentCommandBuffer->TimestampQueries)); } } // Queues with work to submit other than the current one (CurrentQueue) are performing barrier operations. // Submit this work first, followed by a fence signal + enqueued wait. for (FMetalCommandQueue* OtherQueue : QueuesWithPayloads) { if (OtherQueue != &CurrentQueue) { uint64 ValueSignaled = OtherQueue->FinalizePayload(true, PayloadsToHandDown); CurrentQueue.PayloadToSubmit->AddQueueFenceWait(OtherQueue->GetSignalEvent(), ValueSignaled); } FlushPayloads(); } // Now submit the original payload CurrentQueue.FinalizePayload(false, PayloadsToHandDown); FlushPayloads(); } })
295 Условие продолжения — (bProgress)
417 Вызывает FlushPayloads()
419 Если (InterruptThread && bKickInterruptThread)
421   Вызывает InterruptThread->Kick()
424 Возвращает Result
```

<a id="sym-1169239"></a>

## FMetalDynamicRHI::ProcessSubmissionQueue::__anonfc2c7cf80202

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 284 · function

```
FMetalDynamicRHI::ProcessSubmissionQueue::__anonfc2c7cf80202()
```

Лямбда AST · строки 284–290

```
283 Захват лямбды — [&PayloadsToHandDown, &Result, DynamicRHI = this]
285 Если (PayloadsToHandDown.Num() > 0)
287   Обновляет Result.Status операцией |= с EQueueStatus::Processed
288   Вызывает DynamicRHI->FlushBatchedPayloads(PayloadsToHandDown)
```

<a id="sym-1169240"></a>

## FMetalDynamicRHI::ProcessSubmissionQueue::__anonfc2c7cf80302

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 326 · function

```
FMetalDynamicRHI::ProcessSubmissionQueue::__anonfc2c7cf80302(FMetalCommandQueue& CurrentQueue)
```

Лямбда AST с фрагментами · строки 326–414

```
325 Захват лямбды — [&]
327 Цикл с условием — while (true)
329   Объявляет — TArray<FMetalCommandQueue*, TInlineAllocator<GMetalMaxNumQueues>> QueuesWithPayloads;
331   Объявляет — FMetalPayload* Payload = CurrentQueue.PendingSubmission.Peek();
332   Если (!Payload)
333     Завершает вызов без значения
336   Цикл с условием — while (Payload->SyncPointsToWait.Index < Payload->SyncPointsToWait.Num())
338     Объявляет — FMetalSyncPointRef& SyncPoint = Payload->SyncPointsToWait[Payload->SyncPointsToWait.Index];
339     Если (!SyncPoint->ResolvedFence.IsSet())
346       Обновляет Result.Status операцией |= с EQueueStatus::Pending
347       Завершает вызов без значения
350     Вызывает Payload->AddQueueFenceWait( SyncPoint->ResolvedFence->Fence, SyncPoint->ResolvedFence->Value )
355     Операция — Payload->SyncPointsToWait.Index++
356     Записывает в bProgress значение true
360   Записывает в Payload->SyncPointsToWait значение {}
361   Вызывает CurrentQueue.PendingSubmission.Pop()
362   Записывает в bProgress значение true
364   Вызывает check(!CurrentQueue.PayloadToSubmit)
365   Записывает в CurrentQueue.PayloadToSubmit значение Payload
366   Вызывает QueuesWithPayloads.Add(&CurrentQueue)
367   Обновляет Result.Status операцией |= с EQueueStatus::Processed
368   Записывает в bKickInterruptThread значение true
370   Цикл — for (int32 Index = 0; Index < Payload->CommandBuffersToExecute.Num(); Index++)
372     Объявляет — FMetalCommandBuffer* CurrentCommandBuffer = Payload->CommandBuffersToExecute[Index];
374     Ветка препроцессора — #if !UE_BUILD_SHIPPING
375       Объявляет — MTL::CommandBuffer* MTLCmdBuffer = CurrentCommandBuffer->GetMTLCmdBuffer();
377       Объявляет — id<MTLLogContainer> logs = (__bridge id<MTLLogContainer>)MTLCmdBuffer->logs();
378       Перебор — for (id<MTLFunctionLog> log : logs)
380         Объявляет — MTL::FunctionLog* FunctionLog = (__bridge MTL::FunctionLog*)log;
381         Если (FunctionLog)
383           Объявляет — MTL::FunctionLogDebugLocation* DebugLocation = FunctionLog->debugLocation();
385           Если (DebugLocation)
387             Вызывает UE_LOGF(LogMetal, Warning, "Shader Validation Log:\n functionName: %ls\nencoder: %ls\nline: %lld\ncolumn: %lld", *NSStringToFString(DebugLocation->functionName()), *NSStringToFString(FunctionLog->encoderLabel()), DebugLocation->line(), DebugLocation->column())
393     Вызывает CurrentQueue.OcclusionQueries.Append(MoveTemp(CurrentCommandBuffer->OcclusionQueries))
394     Вызывает CurrentQueue.TimestampQueries.Append(MoveTemp(CurrentCommandBuffer->TimestampQueries))
400   Перебор — for (FMetalCommandQueue* OtherQueue : QueuesWithPayloads)
402     Если (OtherQueue != &CurrentQueue)
404       Объявляет — uint64 ValueSignaled = OtherQueue->FinalizePayload(true, PayloadsToHandDown);
405       Вызывает CurrentQueue.PayloadToSubmit->AddQueueFenceWait(OtherQueue->GetSignalEvent(), ValueSignaled)
407     Вызывает FlushPayloads()
411   Вызывает CurrentQueue.FinalizePayload(false, PayloadsToHandDown)
412   Вызывает FlushPayloads()
```

<a id="sym-1169241"></a>

## FMetalCommandQueue::FinalizePayload

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 427 · function

```
uint64 FMetalCommandQueue::FinalizePayload(bool bRequiresSignal,FPayloadArray & PayloadsToHandDown)
```

AST · строки 427–455

```
429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExecuteCommandList)
430 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ExecuteCommandLists"))
432 Вызывает check(PayloadToSubmit && this == &PayloadToSubmit->Queue)
433 Вызывает check(PayloadToSubmit->SyncPointsToWait.Num() == 0)
434 Вызывает check(!PayloadToSubmit->SignalCommandBuffer)
438 Записывает в PayloadToSubmit->CompletionFenceValue значение ++SignalEvent.NextCompletionValue
439 Обновляет PayloadToSubmit->bAlwaysSignal операцией |= с bRequiresSignal
442 Перебор — for (FMetalSyncPointRef& SyncPoint : PayloadToSubmit->SyncPointsToSignal)
444   Вызывает check(!SyncPoint->ResolvedFence.IsSet())
445   Вызывает SyncPoint->ResolvedFence.Emplace(SignalEvent, PayloadToSubmit->CompletionFenceValue)
448 Записывает в PayloadToSubmit->BatchedObjects.OcclusionQueries значение MoveTemp(OcclusionQueries)
449 Записывает в PayloadToSubmit->BatchedObjects.TimestampQueries значение MoveTemp(TimestampQueries)
451 Вызывает PayloadsToHandDown.Add(PayloadToSubmit)
452 Записывает в PayloadToSubmit значение nullptr
454 Возвращает SignalEvent.NextCompletionValue
```

<a id="sym-1169242"></a>

## FMetalDynamicRHI::FlushBatchedPayloads

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 457 · function

```
void FMetalDynamicRHI::FlushBatchedPayloads(FMetalCommandQueue::FPayloadArray & PayloadsToSubmit)
```

AST · строки 457–587

```
459 Объявляет — uint32 FirstPayload = 0, LastPayload = 0;
461 Объявляет — auto Wait = [this](FMetalPayload* Payload) { FMetalCommandQueue& Queue = Payload->Queue; // Wait for queue fences for (auto& [LocalFence, Value] : Payload->QueueFencesToWait) { FMetalCommandBuffer* CurrentCommandBuffer = Queue.CreateCommandBuffer(); CurrentCommandBuffer->GetMTLCmdBuffer()->encodeWait(LocalFence.MetalEvent, Value); Queue.CommitCommandBuffer(CurrentCommandBuffer); DeferredDelete([CurrentCommandBuffer]() { delete CurrentCommandBuffer; }); } };
478 Объявляет — auto Flush = [&]() { if (FirstPayload == LastPayload) return; FMetalCommandQueue& Queue = PayloadsToSubmit[FirstPayload]->Queue; uint64 Time = FPlatformTime::Cycles64(); TArray<FMetalCommandBuffer*> CommandBuffers; // Accumulate the command lists from the payload for (uint32 Index = FirstPayload; Index < LastPayload; ++Index) { FMetalPayload* Payload = PayloadsToSubmit[Index]; check(&Payload->Queue == &Queue); for (FMetalCommandBuffer* CommandBuffer : Payload->CommandBuffersToExecute) { CommandBuffer->FlushProfilerEvents(Payload->EventStream, Time); Payload->Queue.CommitCommandBuffer(CommandBuffer); } } FirstPayload = LastPayload; };
505 Объявляет — auto Signal = [this](FMetalPayload* Payload) { FMetalCommandQueue& Queue = Payload->Queue; // Signal the queue fence if (Payload->RequiresQueueFenceSignal()) { check(Queue.GetSignalEvent().LastSignaledValue < Payload->CompletionFenceValue); FMetalCommandBuffer* CommandBuffer = Queue.CreateCommandBuffer(); MTL::HandlerFunction CompletionHandler = [this](MTL::CommandBuffer* CompletedBuffer) { if(InterruptThread) { InterruptThread->Kick(); } }; CommandBuffer->GetMTLCmdBuffer()->addCompletedHandler(CompletionHandler); CommandBuffer->GetMTLCmdBuffer()->encodeSignalEvent(Queue.GetSignalEvent().MetalEvent, Payload->CompletionFenceValue); Payload->SignalCommandBuffer = CommandBuffer; Queue.CommitCommandBuffer(CommandBuffer); Queue.GetSignalEvent().LastSignaledValue.store(Payload->CompletionFenceValue, std::memory_order_release); } if (Payload->EndFrameEvent.IsSet()) { Payload->EndFrameEvent->CPUTimestamp = FPlatformTime::Cycles64(); Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*Payload->EndFrameEvent); } // Submission of this payload is completed. Signal the submission event if one was provided. if (Payload->SubmissionEvent) { Payload->SubmissionEvent->DispatchSubsequents(); } };
545 Объявляет — FMetalCommandQueue* PrevQueue = nullptr;
546 Перебор — for (FMetalPayload* Payload : PayloadsToSubmit)
548   Если (PrevQueue != &Payload->Queue)
550     Вызывает Flush()
551     Записывает в PrevQueue значение &Payload->Queue
554   Вызывает Payload->Queue.PendingInterrupt.Enqueue(Payload)
556   Если (Payload->HasWaitWork())
558     Вызывает Flush()
559     Вызывает Wait(Payload)
562   Если (Payload->HasPreExecuteWork())
564     Вызывает Flush()
565     Вызывает Payload->PreExecute()
568   Операция — LastPayload++
570   Если (Payload->HasSignalWork())
572     Вызывает Flush()
573     Вызывает Signal(Payload)
577 Вызывает Flush()
579 Перебор — for (FMetalPayload* Payload : PayloadsToSubmit)
583   Записывает в Payload->bSubmitted значение true
586 Вызывает PayloadsToSubmit.Reset()
```

<a id="sym-1169243"></a>

## FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80402

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 462 · function

```
FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80402(FMetalPayload* Payload)
```

Лямбда AST · строки 462–476

```
461 Захват лямбды — [this]
463 Объявляет — FMetalCommandQueue& Queue = Payload->Queue;
466 Перебор — for (auto& [LocalFence, Value] : Payload->QueueFencesToWait)
468   Объявляет — FMetalCommandBuffer* CurrentCommandBuffer = Queue.CreateCommandBuffer();
469   Вызывает CurrentCommandBuffer->GetMTLCmdBuffer()->encodeWait(LocalFence.MetalEvent, Value)
470   Вызывает Queue.CommitCommandBuffer(CurrentCommandBuffer)
472   Вызывает DeferredDelete([CurrentCommandBuffer]() { delete CurrentCommandBuffer; })
```

<a id="sym-1169244"></a>

## FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80402::__anonfc2c7cf80502

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 472 · function

```
FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80402::__anonfc2c7cf80502()
```

Лямбда AST · строки 472–474

```
472 Захват лямбды — [CurrentCommandBuffer]
473 Операция — delete CurrentCommandBuffer
```

<a id="sym-1169245"></a>

## FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80602

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 479 · function

```
FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80602()
```

Лямбда AST · строки 479–503

```
478 Захват лямбды — [&]
480 Если (FirstPayload == LastPayload)
481   Завершает вызов без значения
483 Объявляет — FMetalCommandQueue& Queue = PayloadsToSubmit[FirstPayload]->Queue;
485 Объявляет — uint64 Time = FPlatformTime::Cycles64();
487 Объявляет — TArray<FMetalCommandBuffer*> CommandBuffers;
490 Цикл — for (uint32 Index = FirstPayload; Index < LastPayload; ++Index)
492   Объявляет — FMetalPayload* Payload = PayloadsToSubmit[Index];
493   Вызывает check(&Payload->Queue == &Queue)
495   Перебор — for (FMetalCommandBuffer* CommandBuffer : Payload->CommandBuffersToExecute)
497     Вызывает CommandBuffer->FlushProfilerEvents(Payload->EventStream, Time)
498     Вызывает Payload->Queue.CommitCommandBuffer(CommandBuffer)
502 Записывает в FirstPayload значение LastPayload
```

<a id="sym-1169246"></a>

## FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80702

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 506 · function

```
FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80702(FMetalPayload* Payload)
```

Лямбда AST · строки 506–543

```
505 Захват лямбды — [this]
507 Объявляет — FMetalCommandQueue& Queue = Payload->Queue;
510 Если (Payload->RequiresQueueFenceSignal())
512   Вызывает check(Queue.GetSignalEvent().LastSignaledValue < Payload->CompletionFenceValue)
514   Объявляет — FMetalCommandBuffer* CommandBuffer = Queue.CreateCommandBuffer();
516   Объявляет — MTL::HandlerFunction CompletionHandler = [this](MTL::CommandBuffer* CompletedBuffer) { if(InterruptThread) { InterruptThread->Kick(); } };
524   Вызывает CommandBuffer->GetMTLCmdBuffer()->addCompletedHandler(CompletionHandler)
525   Вызывает CommandBuffer->GetMTLCmdBuffer()->encodeSignalEvent(Queue.GetSignalEvent().MetalEvent, Payload->CompletionFenceValue)
526   Записывает в Payload->SignalCommandBuffer значение CommandBuffer
528   Вызывает Queue.CommitCommandBuffer(CommandBuffer)
529   Вызывает Queue.GetSignalEvent().LastSignaledValue.store(Payload->CompletionFenceValue, std::memory_order_release)
532 Если (Payload->EndFrameEvent.IsSet())
534   Записывает в Payload->EndFrameEvent->CPUTimestamp значение FPlatformTime::Cycles64()
535   Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*Payload->EndFrameEvent)
539 Если (Payload->SubmissionEvent)
541   Вызывает Payload->SubmissionEvent->DispatchSubsequents()
```

<a id="sym-1169247"></a>

## FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80702::__anonfc2c7cf80802

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 517 · function

```
FMetalDynamicRHI::FlushBatchedPayloads::__anonfc2c7cf80702::__anonfc2c7cf80802(MTL::CommandBuffer* CompletedBuffer)
```

Лямбда AST · строки 517–522

```
516 Захват лямбды — [this]
518 Если (InterruptThread)
520   Вызывает InterruptThread->Kick()
```

<a id="sym-1169248"></a>

## FMetalPayload::AddQueueFenceWait

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 589 · function

```
void FMetalPayload::AddQueueFenceWait(FMetalSignalEvent & InFence,uint64 InValue)
```

AST · строки 589–601

```
591 Перебор — for (auto& [Fence, Value] : QueueFencesToWait)
593   Если (&Fence == &InFence)
595     Записывает в Value значение FMath::Max(Value, InValue)
596     Завершает вызов без значения
600 Вызывает QueueFencesToWait.Add({ InFence, InValue })
```

<a id="sym-1169249"></a>

## FMetalSyncPoint::Wait

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 603 · function

```
void FMetalSyncPoint::Wait() const
```

AST · строки 603–615

```
605 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot wait for completion on the CPU."))
607 Если (!GraphEvent->IsComplete())
610   Вызывает SCOPED_NAMED_EVENT_TEXT("SyncPoint_Wait", FColor::Turquoise)
611   Вызывает FMetalDynamicRHI::Get().ProcessInterruptQueueUntil(GraphEvent)
614 Вызывает check(GraphEvent->IsComplete())
```

<a id="sym-1169250"></a>

## FMetalDynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 617 · function

```
void FMetalDynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

AST · строки 617–658

```
619 Если (InterruptThread)
621   Если (GraphEvent && !GraphEvent->IsComplete())
623     Вызывает InterruptThread->Kick()
624     Вызывает GraphEvent->Wait()
627 Иначе
631   Если (!GraphEvent || !GraphEvent->IsComplete())
634     Объявляет — UE::Stats::FThreadIdleStats::FScopeIdle IdleScope(GraphEvent == nullptr);
636     Операция — Retry: if (InterruptCS.TryLock()) { FProcessResult Result; do { Result = ProcessInterruptQueue(); } // If we have a sync point, keep processing until the sync point is signaled. // Otherwise, process until no more progress is being made. while (GraphEvent ? !GraphEvent->IsComplete() : EnumHasAllFlags(Result.Status, EQueueStatus::Processed) ); InterruptCS.Unlock(); } else if (GraphEvent && !GraphEvent->IsComplete()) { // Failed to get the lock. Another thread is processing the interrupt queue. Try again... FPlatformProcess::SleepNoStats(0); goto Retry; }
```

<a id="sym-1169251"></a>

## FMetalDynamicRHI::ProcessPendingCommandBuffers

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 660 · function

```
void FMetalDynamicRHI::ProcessPendingCommandBuffers(TArrayView<FMetalCommandBuffer * > CommandBuffers)
```

AST · строки 660–694

```
662 Объявляет — double SecondsPerCycle = FPlatformTime::GetSecondsPerCycle64();
664 Перебор — for (FMetalCommandBuffer* CommandBuffer : CommandBuffers)
666   Объявляет — MTL::CommandBuffer* CompletedBuffer = CommandBuffer->GetMTLCmdBuffer();
668   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
669     Вызывает FMetalBreadcrumbProfiler::GetInstance()->ResolveBreadcrumbTrackerStream(CommandBuffer)
672   Объявляет — uint64_t* Start = CommandBuffer->BeginWorkTimestamp;
673   Объявляет — uint64_t* End = CommandBuffer->EndWorkTimestamp;
675   Если (CommandBuffer->CounterSamples.Num())
677     Перебор — for(FMetalCounterSamplePtr Sample : CommandBuffer->CounterSamples)
679       Объявляет — uint64_t StartTime, EndTime;
680       Вызывает Sample->ResolveStageCounters(StartTime, EndTime)
682       Записывает в *Start значение *Start > 0 ? FMath::Min(StartTime, *Start) : StartTime
683       Записывает в *End значение *End > 0 ? FMath::Max(EndTime, *End) : EndTime
686   Иначе
688     Записывает в *Start значение CompletedBuffer->GPUStartTime() / SecondsPerCycle
689     Записывает в *End значение CompletedBuffer->GPUEndTime() / SecondsPerCycle
692   Операция — delete CommandBuffer
```

<a id="sym-1169252"></a>

## FMetalDynamicRHI::ProcessInterruptQueue

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 696 · function

```
FMetalDynamicRHI::FProcessResult FMetalDynamicRHI::ProcessInterruptQueue()
```

AST · строки 696–844

```
698 Вызывает SCOPED_NAMED_EVENT_TEXT("InterruptQueue_Process", FColor::Yellow)
699 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ProcessInterruptQueue"))
703 Объявляет — struct FTimer { uint64 Elapsed; uint64 Last; FTimer() : Elapsed(0) , Last(FPlatformTime::Cycles64()) {} void Tick() { static const uint64 MaxDeltaCycles = uint64(1.0 / FPlatformTime::GetSecondsPerCycle64()); // 1 second uint64 Current = FPlatformTime::Cycles64(); Elapsed += FMath::Min(MaxDeltaCycles, Current - Last); Last = Current; } } static Timer;
722 Вызывает Timer.Tick()
724 Объявляет — FProcessResult Result;
725 Вызывает ForEachQueue([&](FMetalCommandQueue& CurrentQueue) { while (FMetalPayload* Payload = CurrentQueue.PendingInterrupt.Peek()) { if (!Payload->bSubmitted) break; // Check for GPU completion FMetalSignalEvent& CurrentEvent = CurrentQueue.GetSignalEvent(); uint64 LastSignaledFenceValue = CurrentEvent.LastSignaledValue.load(std::memory_order_acquire); // Handle command buffer errors and check that every work command buffer has finished on the GPU. bool bWorkCommandBuffersFinished = true; for(FMetalCommandBuffer* CommandBuffer : Payload->CommandBuffersToExecute) { MTL::CommandBuffer* CompletedBuffer = CommandBuffer->GetMTLCmdBuffer(); MTL::CommandBufferStatus CBStatus = CompletedBuffer->status(); if (CBStatus == MTL::CommandBufferStatusError) { FMetalCommandQueue::HandleMetalCommandBufferFailure(CompletedBuffer); } else if (CBStatus != MTL::CommandBufferStatusCompleted) { bWorkCommandBuffersFinished = false; } } MTL::CommandBufferStatus Status = MTL::CommandBufferStatusCompleted; if(Payload->SignalCommandBuffer) { MTL::CommandBuffer* SignalBuffer = Payload->SignalCommandBuffer->GetMTLCmdBuffer(); Status = SignalBuffer->status(); if(Status == MTL::CommandBufferStatusError) { FMetalCommandQueue::HandleMetalCommandBufferFailure(SignalBuffer); } } // Remove Completed status check when we remove completion handlers bool bCommandBufferFinished = bWorkCommandBuffersFinished && (Status == MTL::CommandBufferStatusCompleted || Status == MTL::CommandBufferStatusError); if (!bCommandBufferFinished) { // Skip processing this queue and move on to the next. Retried on the next interrupt // tick (the thread self-wakes on a 1ms timeout) once the work has completed. Result.Status |= EQueueStatus::Pending; break; } if(Payload->SignalCommandBuffer) { delete Payload->SignalCommandBuffer; } // Resolve query results { for (FMetalRHIRenderQuery* OcclusionQuery : Payload->BatchedObjects.OcclusionQueries) { OcclusionQuery->SampleOcclusionResult(); } for (FMetalRHIRenderQuery* TimestampQuery : Payload->BatchedObjects.TimestampQueries) { MTL::CommandBuffer* CmdBuffer = TimestampQuery->CommandBuffer->GetMTLCmdBuffer(); // If there are no commands in the command buffer then this can be zero // In this case GPU start time is also not correct - we need to fall back standard behaviour // Only seen empty command buffers at the very end of a frame // Convert seconds to microseconds TimestampQuery->Result = uint64(CmdBuffer->GPUEndTime()) * 1000000; if(TimestampQuery->Result == 0) { TimestampQuery->Result = (FPlatformTime::ToMilliseconds64(mach_absolute_time()) * 1000.0); } TimestampQuery->Release(); } } // Resolve breadcrumb/work timestamps into the payload's EventStream chunks before they are
			// appended to Queue.Timing, so no write targets a chunk ProcessEvents has already freed.
			ProcessPendingCommandBuffers(Payload->CommandBuffersToExecute);

			if (!Payload->EventStream.IsEmpty())
			{
				check(CurrentQueue.Timing);
				CurrentQueue.Timing->EventStream.Append(MoveTemp(Payload->EventStream));
			}

			if (Payload->Timing.IsSet())
			{
				// Switch the new timing struct into the queue. This redirects timestamp results to separate each frame's work. CurrentQueue.Timing = Payload->Timing.GetValue(); } // Signal the CPU events of all sync points associated with this batch. for (FMetalSyncPointRef& SyncPoint : Payload->SyncPointsToSignal) { if (SyncPoint->GraphEvent) { SyncPoint->GraphEvent->DispatchSubsequents(); } } // At this point, the current command list has completed on the GPU. CurrentQueue.PendingInterrupt.Pop(); Result.Status |= EQueueStatus::Processed; // GPU resources the payload is holding a reference to will be cleaned up here. // E.g. command list allocators, which get recycled on the parent device. delete Payload; } })
843 Возвращает Result
```

<a id="sym-1169253"></a>

## FMetalDynamicRHI::ProcessInterruptQueue::FTimer::FTimer

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 708 · function

```
FMetalDynamicRHI::ProcessInterruptQueue::FTimer::FTimer()
```

AST · строки 708–711

```
709 Инициализирует — : Elapsed(0) , Last(FPlatformTime::Cycles64())
711 Пустое тело функции.
```

<a id="sym-1169254"></a>

## FMetalDynamicRHI::ProcessInterruptQueue::FTimer::Tick

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 713 · function

```
void FMetalDynamicRHI::ProcessInterruptQueue::FTimer::Tick()
```

AST · строки 713–719

```
715 Объявляет — static const uint64 MaxDeltaCycles = uint64(1.0 / FPlatformTime::GetSecondsPerCycle64());
716 Объявляет — uint64 Current = FPlatformTime::Cycles64();
717 Обновляет Elapsed операцией += с FMath::Min(MaxDeltaCycles, Current - Last)
718 Записывает в Last значение Current
```

<a id="sym-1169255"></a>

## FMetalDynamicRHI::ProcessInterruptQueue::__anonfc2c7cf80902

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 726 · function

```
FMetalDynamicRHI::ProcessInterruptQueue::__anonfc2c7cf80902(FMetalCommandQueue& CurrentQueue)
```

Лямбда AST · строки 726–841

```
725 Захват лямбды — [&]
727 Цикл с условием — while (FMetalPayload* Payload = CurrentQueue.PendingInterrupt.Peek())
729   Если (!Payload->bSubmitted)
730     Выходит из ближайшего цикла или switch — break;
733   Объявляет — FMetalSignalEvent& CurrentEvent = CurrentQueue.GetSignalEvent();
735   Объявляет — uint64 LastSignaledFenceValue = CurrentEvent.LastSignaledValue.load(std::memory_order_acquire);
738   Объявляет — bool bWorkCommandBuffersFinished = true;
739   Перебор — for(FMetalCommandBuffer* CommandBuffer : Payload->CommandBuffersToExecute)
741     Объявляет — MTL::CommandBuffer* CompletedBuffer = CommandBuffer->GetMTLCmdBuffer();
742     Объявляет — MTL::CommandBufferStatus CBStatus = CompletedBuffer->status();
743     Если (CBStatus == MTL::CommandBufferStatusError)
745       Вызывает FMetalCommandQueue::HandleMetalCommandBufferFailure(CompletedBuffer)
747     Иначе
747       Если (CBStatus != MTL::CommandBufferStatusCompleted)
749         Записывает в bWorkCommandBuffersFinished значение false
753   Объявляет — MTL::CommandBufferStatus Status = MTL::CommandBufferStatusCompleted;
755   Если (Payload->SignalCommandBuffer)
757     Объявляет — MTL::CommandBuffer* SignalBuffer = Payload->SignalCommandBuffer->GetMTLCmdBuffer();
758     Записывает в Status значение SignalBuffer->status()
759     Если (Status == MTL::CommandBufferStatusError)
761       Вызывает FMetalCommandQueue::HandleMetalCommandBufferFailure(SignalBuffer)
766   Объявляет — bool bCommandBufferFinished = bWorkCommandBuffersFinished && (Status == MTL::CommandBufferStatusCompleted || Status == MTL::CommandBufferStatusError);
768   Если (!bCommandBufferFinished)
772     Обновляет Result.Status операцией |= с EQueueStatus::Pending
773     Выходит из ближайшего цикла или switch — break;
776   Если (Payload->SignalCommandBuffer)
778     Операция — delete Payload->SignalCommandBuffer
783   Перебор — for (FMetalRHIRenderQuery* OcclusionQuery : Payload->BatchedObjects.OcclusionQueries)
785     Вызывает OcclusionQuery->SampleOcclusionResult()
788   Перебор — for (FMetalRHIRenderQuery* TimestampQuery : Payload->BatchedObjects.TimestampQueries)
790     Объявляет — MTL::CommandBuffer* CmdBuffer = TimestampQuery->CommandBuffer->GetMTLCmdBuffer();
797     Записывает в TimestampQuery->Result значение uint64(CmdBuffer->GPUEndTime()) * 1000000
799     Если (TimestampQuery->Result == 0)
801       Записывает в TimestampQuery->Result значение (FPlatformTime::ToMilliseconds64(mach_absolute_time()) * 1000.0)
804     Вызывает TimestampQuery->Release()
810   Вызывает ProcessPendingCommandBuffers(Payload->CommandBuffersToExecute)
812   Если (!Payload->EventStream.IsEmpty())
814     Вызывает check(CurrentQueue.Timing)
815     Вызывает CurrentQueue.Timing->EventStream.Append(MoveTemp(Payload->EventStream))
818   Если (Payload->Timing.IsSet())
821     Записывает в CurrentQueue.Timing значение Payload->Timing.GetValue()
825   Перебор — for (FMetalSyncPointRef& SyncPoint : Payload->SyncPointsToSignal)
827     Если (SyncPoint->GraphEvent)
829       Вызывает SyncPoint->GraphEvent->DispatchSubsequents()
834   Вызывает CurrentQueue.PendingInterrupt.Pop()
835   Обновляет Result.Status операцией |= с EQueueStatus::Processed
839   Операция — delete Payload
```

<a id="sym-1169256"></a>

## FMetalPayload::FMetalPayload

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 846 · function

```
FMetalPayload::FMetalPayload(FMetalCommandQueue & Queue)
```

AST · строки 846–849

```
847 Инициализирует — : Queue(Queue) , EventStream(Queue.GetProfilerQueue())
849 Пустое тело функции.
```

<a id="sym-1169257"></a>

## FMetalPayload::~FMetalPayload

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 851 · function

```
FMetalPayload::~FMetalPayload()
```

AST · строки 851–853

```
852 Пустое тело функции.
```

<a id="sym-1169258"></a>

## FMetalPayload::PreExecute

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.cpp, строка 855 · function

```
void FMetalPayload::PreExecute()
```

AST · строки 855–861

```
857 Если (PreExecuteCallback)
859   Вызывает PreExecuteCallback(Queue.GetQueue())
```

<a id="sym-1169259"></a>

## FMetalResolvedFence::FMetalResolvedFence

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 48 · function

```
FMetalResolvedFence::FMetalResolvedFence(FMetalSignalEvent & Fence,uint64 Value)
```

AST · строки 48–51

```
49 Инициализирует — : Fence(Fence) , Value(Value)
51 Пустое тело функции.
```

<a id="sym-1169260"></a>

## FMetalSyncPoint::FMetalSyncPoint

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 70 · prototype

```
FMetalSyncPoint::FMetalSyncPoint(FMetalSyncPoint const &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169261"></a>

## FMetalSyncPoint::FMetalSyncPoint

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 71 · prototype

```
FMetalSyncPoint::FMetalSyncPoint(FMetalSyncPoint &&)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169262"></a>

## FMetalSyncPoint::FMetalSyncPoint

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 76 · function

```
FMetalSyncPoint::FMetalSyncPoint(EMetalSyncPointType Type)
```

AST · строки 76–82

```
78 Если (Type == EMetalSyncPointType::GPUAndCPU)
80   Записывает в GraphEvent значение FGraphEvent::CreateGraphEvent()
```

<a id="sym-1169263"></a>

## FMetalSyncPoint::Create

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 85 · function

```
FMetalSyncPointRef FMetalSyncPoint::Create(EMetalSyncPointType Type)
```

AST · строки 85–89

```
87 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateSyncPoint"))
88 Возвращает new FMetalSyncPoint(Type)
```

<a id="sym-1169264"></a>

## FMetalSyncPoint::IsComplete

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 91 · function

```
bool FMetalSyncPoint::IsComplete() const
```

AST · строки 91–95

```
93 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event. Cannot check completion on the CPU."))
94 Возвращает GraphEvent->IsComplete()
```

<a id="sym-1169265"></a>

## FMetalSyncPoint::Wait

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 97 · prototype

```
void FMetalSyncPoint::Wait() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169249)

<a id="sym-1169266"></a>

## FMetalSyncPoint::OnCompletionCallback

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 99 · function

```
void FMetalSyncPoint::OnCompletionCallback(TUniqueFunction<void ()> && Func)
```

AST · строки 99–107

```
101 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event."))
103 Объявляет — FGraphEventRef CompletionFence = FFunctionGraphTask::CreateAndDispatchWhenReady([Callback=MoveTemp(Func)]() { Callback(); }, TStatId(), GraphEvent, ENamedThreads::AnyThread);
```

<a id="sym-1169267"></a>

## FMetalSyncPoint::OnCompletionCallback::__anon718a081d0102

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 104 · function

```
FMetalSyncPoint::OnCompletionCallback::__anon718a081d0102()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [Callback=MoveTemp(Func)]
105 Вызывает Callback()
```

<a id="sym-1169268"></a>

## FMetalSyncPoint::GetGraphEvent

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 109 · function

```
FGraphEvent * FMetalSyncPoint::GetGraphEvent() const
```

AST · строки 109–113

```
111 Вызывает checkf(GraphEvent, TEXT("This sync point was not created with a CPU event."))
112 Возвращает GraphEvent
```

<a id="sym-1169269"></a>

## FMetalSyncPoint::GetType

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 115 · function

```
EMetalSyncPointType FMetalSyncPoint::GetType() const
```

AST · строки 115–120

```
117 Возвращает GraphEvent != nullptr ? EMetalSyncPointType::GPUAndCPU : EMetalSyncPointType::GPUOnly
```

<a id="sym-1169270"></a>

## FMetalBatchedPayloadObjects::IsEmpty

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 130 · function

```
bool FMetalBatchedPayloadObjects::IsEmpty() const
```

AST · строки 130–133

```
132 Возвращает TimestampQueries.Num() == 0 && OcclusionQueries.Num() == 0
```

<a id="sym-1169271"></a>

## FMetalPayloadBaseFixLayout::~FMetalPayloadBaseFixLayout

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 139 · prototype

```
FMetalPayloadBaseFixLayout::~FMetalPayloadBaseFixLayout()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1169272"></a>

## FMetalPayload::AddQueueFenceWait

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 170 · prototype

```
void FMetalPayload::AddQueueFenceWait(FMetalSignalEvent & Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169248)

<a id="sym-1169273"></a>

## FMetalPayload::~FMetalPayload

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 201 · prototype

```
FMetalPayload::~FMetalPayload()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169257)

<a id="sym-1169274"></a>

## FMetalPayload::PreExecute

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 203 · prototype

```
void FMetalPayload::PreExecute()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169258)

<a id="sym-1169275"></a>

## FMetalPayload::HasPreExecuteWork

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 205 · function

```
bool FMetalPayload::HasPreExecuteWork() const
```

Результат определяет оператор != для левого операнда PreExecuteCallback и правого операнда nullptr.

AST · строки 205–208

```
207 Возвращает PreExecuteCallback != nullptr
```

<a id="sym-1169276"></a>

## FMetalPayload::RequiresQueueFenceSignal

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 210 · function

```
bool FMetalPayload::RequiresQueueFenceSignal() const
```

AST · строки 210–213

```
212 Возвращает bAlwaysSignal || SyncPointsToSignal.Num() > 0 || HasPreExecuteWork()
```

<a id="sym-1169277"></a>

## FMetalPayload::HasWaitWork

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 215 · function

```
bool FMetalPayload::HasWaitWork() const
```

AST · строки 215–218

```
217 Возвращает QueueFencesToWait.Num() > 0
```

<a id="sym-1169278"></a>

## FMetalPayload::HasSignalWork

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 220 · function

```
bool FMetalPayload::HasSignalWork() const
```

AST · строки 220–223

```
222 Возвращает RequiresQueueFenceSignal() || SubmissionEvent != nullptr
```

<a id="sym-1169279"></a>

## FMetalPayload::FMetalPayload

Source/Runtime/Apple/MetalRHI/Private/MetalSubmission.h, строка 226 · prototype

```
FMetalPayload::FMetalPayload(FMetalCommandQueue &)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169256)

<a id="sym-1169280"></a>

## FMetalTempAllocator::FMetalTempAllocator

Source/Runtime/Apple/MetalRHI/Private/MetalTempAllocator.cpp, строка 9 · function

```
FMetalTempAllocator::FMetalTempAllocator(FMetalDevice & InDevice,uint32_t InMinAllocationSize,uint32_t InTargetAllocationLimit,uint32_t InAlignment)
```

AST · строки 9–16

```
10 Инициализирует — : Device(InDevice), MinAllocationSize(InMinAllocationSize), TargetAllocationLimit(InTargetAllocationLimit), Alignment(InAlignment)
15 Записывает в TotalAllocationStat значение GET_STATID(STAT_MetalTempAllocatorAllocatedMemory)
```

<a id="sym-1169281"></a>

## FMetalTempAllocator::Allocate

Source/Runtime/Apple/MetalRHI/Private/MetalTempAllocator.cpp, строка 18 · function

```
FMetalBufferPtr FMetalTempAllocator::Allocate(const uint32_t Size)
```

AST · строки 18–63

```
20 Объявляет — FScopeLock lock(&AllocatorLock);
22 Объявляет — uint32 AlignedSize = Align(Size, Alignment);
24 Объявляет — FTempBufferInfo* TempBuffer = nullptr;
25 Перебор — for(FTempBufferInfo& Buffer : Buffers)
27   Если (Buffer.Size - Buffer.Offset >= AlignedSize)
29     Записывает в TempBuffer значение &Buffer
30     Выходит из ближайшего цикла или switch — break;
34 Если (TempBuffer == nullptr)
36   Объявляет — uint32_t BufferSize = FMath::Max((uint32_t)MinAllocationSize, AlignedSize);
37   Записывает в TempBuffer значение &Buffers.AddDefaulted_GetRef()
39   Обновляет TotalAllocated операцией += с BufferSize
40   Вызывает INC_MEMORY_STAT_BY_FName(TotalAllocationStat.GetName(), BufferSize)
42   Записывает в TempBuffer->Offset значение 0
43   Записывает в TempBuffer->Size значение BufferSize
44   Записывает в TempBuffer->Buffer значение Device.GetDevice()->newBuffer(BufferSize, MTL::ResourceCPUCacheModeWriteCombined | MTL::ResourceStorageModeShared)
48   Если (!TempBuffer->Buffer)
50     Вызывает UE_LOGF(LogMetal, Fatal, "Failed to allocate MTL::Buffer in MetalTempAllocator::Allocate")
54 Объявляет — FMetalBufferPtr Buffer = FMetalBufferPtr(new FMetalBuffer(TempBuffer->Buffer, NS::Range(TempBuffer->Offset, AlignedSize), this));
55 Обновляет TempBuffer->Offset операцией += с AlignedSize
57 Если (!Buffer)
59   Вызывает UE_LOGF(LogMetal, Fatal, "Failed to allocate FMetalBuffer in MetalTempAllocator::Allocate")
62 Возвращает Buffer
```

<a id="sym-1169282"></a>

## FMetalTempAllocator::Cleanup

Source/Runtime/Apple/MetalRHI/Private/MetalTempAllocator.cpp, строка 65 · function

```
void FMetalTempAllocator::Cleanup()
```

AST · строки 65–102

```
67 Объявляет — FScopeLock lock(&AllocatorLock);
69 Объявляет — TArray<FTempBufferInfo> OldBuffers;
72 Перебор — for(FTempBufferInfo TempBuffer : Buffers)
74   Если (TempBuffer.Offset != 0)
76     Записывает в TempBuffer.Offset значение 0
77     Вызывает OldBuffers.Add(TempBuffer)
81 Вызывает Buffers.RemoveAll([](const FTempBufferInfo& TempBuffer) { return TempBuffer.Offset != 0; })
84 Вызывает FMetalDynamicRHI::Get().DeferredDelete([this, OldBuffers]() { FScopeLock lock(&AllocatorLock); for(const FTempBufferInfo& Buffer : OldBuffers) { if((TotalAllocated + Buffer.Size) <= TargetAllocationLimit) { Buffers.Add(Buffer); } else { Buffer.Buffer->setPurgeableState(MTL::PurgeableStateEmpty); Buffer.Buffer->release(); TotalAllocated -= Buffer.Size; DEC_MEMORY_STAT_BY_FName(TotalAllocationStat.GetName(), Buffer.Size); } } })
```

<a id="sym-1169283"></a>

## FMetalTempAllocator::Cleanup::__anoncf0167230102

Source/Runtime/Apple/MetalRHI/Private/MetalTempAllocator.cpp, строка 81 · function

```
FMetalTempAllocator::Cleanup::__anoncf0167230102(const FTempBufferInfo& TempBuffer)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает TempBuffer.Offset != 0
```

<a id="sym-1169284"></a>

## FMetalTempAllocator::Cleanup::__anoncf0167230202

Source/Runtime/Apple/MetalRHI/Private/MetalTempAllocator.cpp, строка 85 · function

```
FMetalTempAllocator::Cleanup::__anoncf0167230202()
```

Лямбда AST · строки 85–101

```
84 Захват лямбды — [this, OldBuffers]
86 Объявляет — FScopeLock lock(&AllocatorLock);
87 Перебор — for(const FTempBufferInfo& Buffer : OldBuffers)
89   Если ((TotalAllocated + Buffer.Size) <= TargetAllocationLimit)
91     Вызывает Buffers.Add(Buffer)
93   Иначе
95     Вызывает Buffer.Buffer->setPurgeableState(MTL::PurgeableStateEmpty)
96     Вызывает Buffer.Buffer->release()
97     Обновляет TotalAllocated операцией -= с Buffer.Size
98     Вызывает DEC_MEMORY_STAT_BY_FName(TotalAllocationStat.GetName(), Buffer.Size)
```

<a id="sym-1169285"></a>

## ShouldUseMemoryless

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 47 · function

```
bool ShouldUseMemoryless(ETextureCreateFlags Flags)
```

AST · строки 47–58

```
49 Объявляет — constexpr bool bIsMobile = PLATFORM_IOS;
50 Объявляет — const bool bWantsMemoryless = EnumHasAnyFlags(Flags, TexCreate_Memoryless);
52 Объявляет — constexpr bool bIsVisionOS = PLATFORM_VISIONOS;
53 Объявляет — const bool bIsDepth = EnumHasAnyFlags(Flags, TexCreate_DepthStencilTargetable | TexCreate_DepthStencilResolveTarget);
54 Объявляет — static int MSAAMode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.XRMSAAMode"))->GetValueOnAnyThread();
57 Возвращает bIsMobile && bWantsMemoryless && !GMetalDisableIOSMemoryless && !(bIsVisionOS && bIsDepth && MSAAMode == 1)
```

<a id="sym-1169286"></a>

## AllowMSAA

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 60 · function

```
bool AllowMSAA()
```

AST · строки 60–64

```
62 Объявляет — static const bool bAllowMSAA = !FParse::Param(FCommandLine::Get(), TEXT("nomsaa"));
63 Возвращает bAllowMSAA
```

<a id="sym-1169287"></a>

## GetMetalSurfaceFromRHITexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 67 · function

```
FMetalSurface * GetMetalSurfaceFromRHITexture(FRHITexture * Texture)
```

AST · строки 67–72

```
69 Возвращает Texture ? static_cast<FMetalSurface*>(Texture->GetTextureBaseRHI()) : nullptr
```

<a id="sym-1169288"></a>

## IsRenderTarget

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 74 · function

```
bool IsRenderTarget(ETextureCreateFlags Flags)
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable | TexCreate_DepthStencilResolveTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает EnumHasAnyFlags(Flags, TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable | TexCreate_DepthStencilResolveTarget)
```

<a id="sym-1169289"></a>

## ConvertDescToUsage

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 79 · function

```
MTL::TextureUsage ConvertDescToUsage(const FRHITextureCreateDesc & InDesc)
```

AST · строки 79–131

```
81 Объявляет — ETextureCreateFlags Flags = InDesc.Flags;
83 Объявляет — NS::UInteger Usage = MTL::TextureUsageUnknown;
84 Если (EnumHasAnyFlags(Flags, TexCreate_ShaderResource | TexCreate_ResolveTargetable | TexCreate_DepthStencilTargetable))
86   Обновляет Usage операцией |= с MTL::TextureUsageShaderRead
89 Если (EnumHasAnyFlags(Flags, TexCreate_UAV))
91   Обновляет Usage операцией |= с MTL::TextureUsageShaderRead
92   Обновляет Usage операцией |= с MTL::TextureUsageShaderWrite
95 Если (InDesc.AliasableFormats.Num() > 0)
97   Обновляет Usage операцией |= с MTL::TextureUsagePixelFormatView
101 Если (EnumHasAnyFlags(Flags, TexCreate_OfflineProcessed))
103   Обновляет Usage операцией |= с MTL::TextureUsageShaderRead
106 Если (IsMetalBindlessEnabled())
108   Если (EnumHasAllFlags(Flags, TexCreate_AtomicCompatible) || EnumHasAllFlags(Flags, ETextureCreateFlags::Atomic64Compatible))
110     Обновляет Usage операцией |= с MTL::TextureUsageShaderAtomic
116 Объявляет — const bool bSeparateResolveTargets = FMetalCommandQueue::SupportsSeparateMSAAAndResolveTarget();
117 Объявляет — const bool bResolveTarget = EnumHasAnyFlags(Flags, TexCreate_ResolveTargetable);
118 Если (EnumHasAnyFlags(Flags, TexCreate_RenderTargetable|TexCreate_DepthStencilTargetable|TexCreate_DepthStencilResolveTarget) || (bResolveTarget && bSeparateResolveTargets))
120   Обновляет Usage операцией |= с MTL::TextureUsageRenderTarget
121   Обновляет Usage операцией |= с MTL::TextureUsageShaderRead
125 Если (Usage == MTL::TextureUsageUnknown)
127   Обновляет Usage операцией |= с MTL::TextureUsageShaderRead
130 Возвращает (MTL::TextureUsage)Usage
```

<a id="sym-1169290"></a>

## IsPixelFormatCompressed

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 133 · function

```
bool IsPixelFormatCompressed(EPixelFormat Format)
```

AST · строки 133–157

```
135 Выбор ветви — switch (Format)
137   Ветка PF_DXT1
138   Ветка PF_DXT3
139   Ветка PF_DXT5
140   Ветка PF_PVRTC2
141   Ветка PF_PVRTC4
142   Ветка PF_BC4
143   Ветка PF_BC5
144   Ветка PF_ETC2_RGB
145   Ветка PF_ETC2_RGBA
146   Ветка PF_ASTC_4x4
147   Ветка PF_ASTC_6x6
148   Ветка PF_ASTC_8x8
149   Ветка PF_ASTC_10x10
150   Ветка PF_ASTC_12x12
151   Ветка PF_BC6H
152   Ветка PF_BC7
153     Возвращает true
154   Ветка default
155     Возвращает false
```

<a id="sym-1169291"></a>

## IsPixelFormatASTCCompressed

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 159 · function

```
bool IsPixelFormatASTCCompressed(EPixelFormat Format)
```

AST · строки 159–172

```
161 Выбор ветви — switch (Format)
163   Ветка PF_ASTC_4x4
164   Ветка PF_ASTC_6x6
165   Ветка PF_ASTC_8x8
166   Ветка PF_ASTC_10x10
167   Ветка PF_ASTC_12x12
168     Возвращает true
169   Ветка default
170     Возвращает false
```

<a id="sym-1169292"></a>

## IsPixelFormatPVRTCCompressed

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 174 · function

```
bool IsPixelFormatPVRTCCompressed(EPixelFormat Format)
```

AST · строки 174–186

```
176 Выбор ветви — switch (Format)
178   Ветка PF_PVRTC2
179   Ветка PF_PVRTC4
180   Ветка PF_ETC2_RGB
181   Ветка PF_ETC2_RGBA
182     Возвращает true
183   Ветка default
184     Возвращает false
```

<a id="sym-1169293"></a>

## UEToMetalFormat

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 188 · function

```
MTL::PixelFormat UEToMetalFormat(FMetalDevice & Device,EPixelFormat UEFormat,bool bSRGB)
```

AST · строки 188–236

```
190 Объявляет — bool bAppleGPU = Device.GetDevice()->supportsFamily(MTL::GPUFamilyApple1);
191 Объявляет — MTL::PixelFormat MTLFormat = (MTL::PixelFormat)GPixelFormats[UEFormat].PlatformFormat;
193 Если (bSRGB)
195   Если (!bAppleGPU && UEFormat == PF_G8)
197     Записывает в MTLFormat значение MTL::PixelFormatRGBA8Unorm
200   Выбор ветви — switch (MTLFormat)
202     Ветка default
202       Выходит из ближайшего цикла или switch — break;
203     Ветка MTL::PixelFormatRGBA8Unorm
203       Записывает в MTLFormat значение MTL::PixelFormatRGBA8Unorm_sRGB
203       Выходит из ближайшего цикла или switch — break;
204     Ветка MTL::PixelFormatBGRA8Unorm
204       Записывает в MTLFormat значение MTL::PixelFormatBGRA8Unorm_sRGB
204       Выходит из ближайшего цикла или switch — break;
205     Ветка препроцессора — #if PLATFORM_MAC
207       Ветка MTL::PixelFormatBC1_RGBA
207         Записывает в MTLFormat значение MTL::PixelFormatBC1_RGBA_sRGB
207         Выходит из ближайшего цикла или switch — break;
208       Ветка MTL::PixelFormatBC2_RGBA
208         Записывает в MTLFormat значение MTL::PixelFormatBC2_RGBA_sRGB
208         Выходит из ближайшего цикла или switch — break;
209       Ветка MTL::PixelFormatBC3_RGBA
209         Записывает в MTLFormat значение MTL::PixelFormatBC3_RGBA_sRGB
209         Выходит из ближайшего цикла или switch — break;
210       Ветка MTL::PixelFormatBC7_RGBAUnorm
210         Записывает в MTLFormat значение MTL::PixelFormatBC7_RGBAUnorm_sRGB
210         Выходит из ближайшего цикла или switch — break;
214   Если (bAppleGPU)
216     Выбор ветви — switch (MTLFormat)
218       Ветка default
218         Выходит из ближайшего цикла или switch — break;
219       Ветка препроцессора — #if WITH_IOS_SIMULATOR
220         Ветка MTL::PixelFormatR8Unorm
220           Записывает в MTLFormat значение MTL::PixelFormatR8Unorm
220           Выходит из ближайшего цикла или switch — break;
221         Ветка препроцессора — #else
222           Ветка MTL::PixelFormatR8Unorm
222             Записывает в MTLFormat значение MTL::PixelFormatR8Unorm_sRGB
222             Выходит из ближайшего цикла или switch — break;
224       Ветка MTL::PixelFormatPVRTC_RGBA_2BPP
224         Записывает в MTLFormat значение MTL::PixelFormatPVRTC_RGBA_2BPP_sRGB
224         Выходит из ближайшего цикла или switch — break;
225       Ветка MTL::PixelFormatPVRTC_RGBA_4BPP
225         Записывает в MTLFormat значение MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB
225         Выходит из ближайшего цикла или switch — break;
226       Ветка MTL::PixelFormatASTC_4x4_LDR
226         Записывает в MTLFormat значение MTL::PixelFormatASTC_4x4_sRGB
226         Выходит из ближайшего цикла или switch — break;
227       Ветка MTL::PixelFormatASTC_6x6_LDR
227         Записывает в MTLFormat значение MTL::PixelFormatASTC_6x6_sRGB
227         Выходит из ближайшего цикла или switch — break;
228       Ветка MTL::PixelFormatASTC_8x8_LDR
228         Записывает в MTLFormat значение MTL::PixelFormatASTC_8x8_sRGB
228         Выходит из ближайшего цикла или switch — break;
229       Ветка MTL::PixelFormatASTC_10x10_LDR
229         Записывает в MTLFormat значение MTL::PixelFormatASTC_10x10_sRGB
229         Выходит из ближайшего цикла или switch — break;
230       Ветка MTL::PixelFormatASTC_12x12_LDR
230         Записывает в MTLFormat значение MTL::PixelFormatASTC_12x12_sRGB
230         Выходит из ближайшего цикла или switch — break;
235 Возвращает MTLFormat
```

<a id="sym-1169294"></a>

## FMetalSurface::Reallocate

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 238 · function

```
MTLTexturePtr FMetalSurface::Reallocate(MTLTexturePtr InTexture,MTL::TextureUsage UsageModifier)
```

AST · строки 238–271

```
240 Объявляет — MTL::TextureDescriptor* Desc = MTL::TextureDescriptor::alloc()->init();
241 Вызывает check(Desc)
243 Вызывает Desc->setTextureType(InTexture->textureType())
244 Вызывает Desc->setPixelFormat(InTexture->pixelFormat())
245 Вызывает Desc->setWidth(InTexture->width())
246 Вызывает Desc->setHeight(InTexture->height())
247 Вызывает Desc->setDepth(InTexture->depth())
248 Вызывает Desc->setMipmapLevelCount(InTexture->mipmapLevelCount())
249 Вызывает Desc->setSampleCount(InTexture->sampleCount())
250 Вызывает Desc->setArrayLength(InTexture->arrayLength())
252 Объявляет — MTL::ResourceOptions HazardTrackingMode = MTL::ResourceHazardTrackingModeUntracked;
253 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
254 Если (bSupportsHeaps)
256   Записывает в HazardTrackingMode значение MTL::ResourceHazardTrackingModeTracked
259 Объявляет — static MTL::ResourceOptions GeneralResourceOption = (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(HazardTrackingMode);
261 Вызывает Desc->setResourceOptions(MTL::ResourceOptions(((NS::UInteger)InTexture->cpuCacheMode() << MTL::ResourceCpuCacheModeShift) | ((NS::UInteger)Texture->storageMode() << MTL::ResourceStorageModeShift) | GeneralResourceOption))
262 Вызывает Desc->setCpuCacheMode(InTexture->cpuCacheMode())
263 Вызывает Desc->setStorageMode(InTexture->storageMode())
264 Вызывает Desc->setUsage(MTL::TextureUsage(InTexture->usage() | UsageModifier))
266 Объявляет — MTLTexturePtr NewTex = Device.CreateTexture(this, Desc);
268 Вызывает Desc->release()
269 Вызывает check(NewTex)
270 Возвращает NewTex
```

<a id="sym-1169295"></a>

## FMetalSurface::MakeAliasable

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 273 · function

```
void FMetalSurface::MakeAliasable(void)
```

AST · строки 273–293

```
275 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
276 Если (bSupportsHeaps && Texture->storageMode() == MTL::StorageModePrivate && Texture->heap())
278   Если (MSAATexture && (MSAATexture != Texture) && !MSAATexture->isAliasable())
280     Вызывает MSAATexture->makeAliasable()
281     Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
282       Вызывает MetalLLM::LogAliasTexture(MSAATexture.get())
285   Если (!Texture->isAliasable())
287     Вызывает Texture->makeAliasable()
288     Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
289       Вызывает MetalLLM::LogAliasTexture(Texture.get())
```

<a id="sym-1169296"></a>

## GetMetalPixelFormatKey

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 295 · function

```
uint8 GetMetalPixelFormatKey(MTL::PixelFormat Format)
```

AST · строки 295–334

```
297 Объявляет — struct FMetalPixelFormatKeyMap { FRWLock Mutex; uint8 NextKey = 1; // 0 is reserved for MTL::PixelFormatInvalid TMap<uint64, uint8> Map; uint8 Get(MTL::PixelFormat Format) { FRWScopeLock Lock(Mutex, SLT_ReadOnly); uint8* Key = Map.Find((uint64)Format); if (Key == nullptr) { Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION(); Key = Map.Find((uint64)Format); if (Key == nullptr) { Key = &Map.Add((uint64)Format, NextKey++); // only giving 6 bits to the key checkf(NextKey < 64, TEXT("Too many unique pixel formats to fit into the PipelineStateHash")); } } return *Key; } FMetalPixelFormatKeyMap() { // Add depth stencil formats first, so we don't have to use 6 bits for them in the pipeline hash Get(MTL::PixelFormatDepth32Float); Get(MTL::PixelFormatDepth32Float_Stencil8); #if PLATFORM_MAC Get(MTL::PixelFormatDepth24Unorm_Stencil8); Get(MTL::PixelFormatDepth16Unorm); #endif } } static PixelFormatKeyMap;
333 Возвращает PixelFormatKeyMap.Get(Format)
```

<a id="sym-1169297"></a>

## GetMetalPixelFormatKey::FMetalPixelFormatKeyMap::Get

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 303 · function

```
uint8 GetMetalPixelFormatKey::FMetalPixelFormatKeyMap::Get(MTL::PixelFormat Format)
```

AST · строки 303–319

```
305 Объявляет — FRWScopeLock Lock(Mutex, SLT_ReadOnly);
306 Объявляет — uint8* Key = Map.Find((uint64)Format);
307 Если (Key == nullptr)
309   Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
310   Записывает в Key значение Map.Find((uint64)Format)
311   Если (Key == nullptr)
313     Записывает в Key значение &Map.Add((uint64)Format, NextKey++)
315     Вызывает checkf(NextKey < 64, TEXT("Too many unique pixel formats to fit into the PipelineStateHash"))
318 Возвращает *Key
```

<a id="sym-1169298"></a>

## GetMetalPixelFormatKey::FMetalPixelFormatKeyMap::FMetalPixelFormatKeyMap

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 321 · function

```
GetMetalPixelFormatKey::FMetalPixelFormatKeyMap::FMetalPixelFormatKeyMap()
```

AST · строки 321–330

```
324 Вызывает Get(MTL::PixelFormatDepth32Float)
325 Вызывает Get(MTL::PixelFormatDepth32Float_Stencil8)
326 Ветка препроцессора — #if PLATFORM_MAC
327   Вызывает Get(MTL::PixelFormatDepth24Unorm_Stencil8)
328   Вызывает Get(MTL::PixelFormatDepth16Unorm)
```

<a id="sym-1169299"></a>

## FMetalTextureCreateDesc::FMetalTextureCreateDesc

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 336 · function

```
FMetalTextureCreateDesc::FMetalTextureCreateDesc(FMetalDevice & Device,FRHITextureCreateDesc const & InDesc)
```

AST с фрагментами · строки 336–505

```
337 Инициализирует — : FRHITextureCreateDesc(InDesc) , bIsRenderTarget(IsRenderTarget(InDesc.Flags))
340 Записывает в MTLFormat значение UEToMetalFormat(Device, InDesc.Format, EnumHasAnyFlags(InDesc.Flags, TexCreate_SRGB))
343 Записывает в FormatKey значение GetMetalPixelFormatKey(MTLFormat)
345 Если (InDesc.IsTextureCube())
347   Записывает в Desc значение NS::RetainPtr(MTL::TextureDescriptor::textureCubeDescriptor(MTLFormat, InDesc.Extent.X, (InDesc.NumMips > 1)))
349 Иначе
349   Если (InDesc.IsTexture3D())
351     Записывает в Desc значение NS::TransferPtr(MTL::TextureDescriptor::alloc()->init())
352     Вызывает check(Desc)
354     Вызывает Desc->setTextureType(MTL::TextureType3D)
355     Вызывает Desc->setWidth(InDesc.Extent.X)
356     Вызывает Desc->setHeight(InDesc.Extent.Y)
357     Вызывает Desc->setDepth(InDesc.Depth)
358     Вызывает Desc->setPixelFormat(MTLFormat)
359     Вызывает Desc->setArrayLength(1)
360     Вызывает Desc->setMipmapLevelCount(1)
361     Вызывает Desc->setSampleCount(1)
363   Иначе
365     Записывает в Desc значение NS::RetainPtr(MTL::TextureDescriptor::texture2DDescriptor(MTLFormat, InDesc.Extent.X, InDesc.Extent.Y, (InDesc.NumMips > 1)))
366     Вызывает Desc->setArrayLength(InDesc.ArraySize)
370 Если (InDesc.IsTextureArray())
372   Вызывает Desc->setArrayLength(InDesc.ArraySize)
373   Если (InDesc.IsTextureCube())
375     Если (Device.SupportsFeature(EMetalFeaturesCubemapArrays))
377       Вызывает Desc->setTextureType(MTL::TextureTypeCubeArray)
379     Иначе
381       Вызывает Desc->setTextureType(MTL::TextureType2DArray)
382       Вызывает Desc->setArrayLength(InDesc.ArraySize * 6)
385   Иначе
387     Вызывает Desc->setTextureType(MTL::TextureType2DArray)
390 Вызывает Desc->setMipmapLevelCount(InDesc.NumMips)
393 Вызывает Desc->setUsage(ConvertDescToUsage(InDesc))
395 Ветка препроцессора — #if WITH_IOS_SIMULATOR
396   Объявляет — const bool bAppleGPU = false;
397   Ветка препроцессора — #else
398     Объявляет — const bool bAppleGPU = Device.GetDevice()->supportsFamily(MTL::GPUFamilyApple1);
401 Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_CPUReadback) && !EnumHasAnyFlags(InDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_FastVRAM))
403   Вызывает Desc->setCpuCacheMode(MTL::CPUCacheModeDefaultCache)
405   Если (bAppleGPU)
407     Вызывает Desc->setStorageMode(MTL::StorageModeShared)
408     Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
410   Ветка препроцессора — #if PLATFORM_MAC
411     Операция — else { Desc->setStorageMode(MTL::StorageModeManaged)
414     Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeManaged))
415     Фрагмент с неоднозначным синтаксисом — }
418 Иначе
418   Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_NoTiling) && !EnumHasAnyFlags(InDesc.Flags, TexCreate_FastVRAM | TexCreate_DepthStencilTargetable | TexCreate_RenderTargetable | TexCreate_UAV))
420     Вызывает Desc->setCpuCacheMode(MTL::CPUCacheModeDefaultCache)
422     Если (bAppleGPU)
424       Вызывает Desc->setStorageMode(MTL::StorageModeShared)
425       Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
427     Ветка препроцессора — #if PLATFORM_MAC
428       Операция — else { Desc->setStorageMode(MTL::StorageModeManaged)
431       Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeManaged))
432       Фрагмент с неоднозначным синтаксисом — }
435   Иначе
435     Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable | TexCreate_ResolveTargetable | TexCreate_DepthStencilResolveTarget))
437       Вызывает check(!(InDesc.Flags & TexCreate_CPUReadback))
438       Вызывает Desc->setCpuCacheMode(MTL::CPUCacheModeDefaultCache)
439       Ветка препроцессора — #if PLATFORM_MAC
440         Вызывает Desc->setStorageMode(MTL::StorageModePrivate)
441         Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModePrivate))
442         Ветка препроцессора — #else
443           Если (GMetalForceIOSTexturesShared)
445             Вызывает Desc->setStorageMode(MTL::StorageModeShared)
446             Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
448           Иначе
450             Вызывает Desc->setStorageMode(MTL::StorageModePrivate)
451             Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModePrivate))
455     Иначе
457       Вызывает check(!(InDesc.Flags & TexCreate_CPUReadback))
458       Вызывает Desc->setCpuCacheMode(MTL::CPUCacheModeDefaultCache)
459       Ветка препроцессора — #if PLATFORM_MAC
460         Вызывает Desc->setStorageMode(MTL::StorageModePrivate)
461         Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModePrivate))
462         Ветка препроцессора — #else
463           Если (GMetalForceIOSTexturesShared)
465             Вызывает Desc->setStorageMode(MTL::StorageModeShared)
466             Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
470           Иначе
472             Если (IsPixelFormatPVRTCCompressed(InDesc.Format))
474               Вызывает Desc->setStorageMode(MTL::StorageModeShared)
475               Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
477             Иначе
479               Вызывает Desc->setStorageMode(MTL::StorageModePrivate)
480               Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModePrivate))
486 Если (ShouldUseMemoryless(InDesc.Flags))
488   Вызывает ensure(EnumHasAnyFlags(InDesc.Flags, (TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable)))
489   Вызывает ensure(!EnumHasAnyFlags(InDesc.Flags, (TexCreate_CPUReadback | TexCreate_CPUWritable)))
490   Вызывает ensure(!EnumHasAnyFlags(InDesc.Flags, TexCreate_UAV))
491   Вызывает Desc->setStorageMode(MTL::StorageModeMemoryless)
492   Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeMemoryless))
495 Объявляет — MTL::ResourceOptions HazardTrackingMode = MTL::ResourceHazardTrackingModeUntracked;
496 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
497 Если (bSupportsHeaps)
499   Записывает в HazardTrackingMode значение MTL::ResourceHazardTrackingModeTracked
502 Объявляет — static MTL::ResourceOptions GeneralResourceOption = FMetalCommandQueue::GetCompatibleResourceOptions(HazardTrackingMode);
503 Вызывает Desc->setResourceOptions((MTL::ResourceOptions)(Desc->resourceOptions() | GeneralResourceOption))
```

<a id="sym-1169300"></a>

## FMetalTextureCreateDesc::FMetalTextureCreateDesc

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 507 · function

```
FMetalTextureCreateDesc::FMetalTextureCreateDesc(FMetalTextureCreateDesc const & Other)
```

AST · строки 507–510

```
509 Записывает в *this значение Other
```

<a id="sym-1169301"></a>

## FMetalTextureCreateDesc::operator =

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 512 · function

```
FMetalTextureCreateDesc & FMetalTextureCreateDesc::operator =(FMetalTextureCreateDesc const & Other)
```

Границы Ctags · строки 512–524

```
514 Вызывает FRHITextureCreateDesc::operator=(Other)
516 Записывает в Desc значение NS::TransferPtr(Other.Desc->copy())
518 Вызывает check(Desc->width() == Other.Desc->width())
519 Записывает в MTLFormat значение Other.MTLFormat
520 Записывает в bIsRenderTarget значение Other.bIsRenderTarget
521 Записывает в FormatKey значение Other.FormatKey
523 Возвращает *this
```

<a id="sym-1169302"></a>

## FMetalSurface::FMetalSurface

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 526 · function

```
FMetalSurface::FMetalSurface(FMetalDevice & MetalDevice,FMetalTextureCreateDesc const & CreateDesc)
```

AST · строки 526–741

```
527 Инициализирует — : FRHITexture (CreateDesc) , Device (MetalDevice) , FormatKey (CreateDesc.FormatKey) , Viewport (nullptr) , TotalTextureSize (0)
533 Вызывает check(CreateDesc.Extent.X > 0 && CreateDesc.Extent.Y > 0 && CreateDesc.NumMips > 0)
536 Если (EnumHasAnyFlags(CreateDesc.Flags, TexCreate_Presentable))
538   Завершает вызов без значения
541 Объявляет — bool bIsMSAARequired = CreateDesc.NumSamples > 1 && AllowMSAA();
542 Объявляет — bool bIsBindless = IsMetalBindlessEnabled();
544 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
545   Объявляет — NS::String* DebugName = FStringToNSString(CreateDesc.DebugName);
548 Если (!Texture)
552   Объявляет — const bool bBufferCompatibleOption = (CreateDesc.Desc->textureType() == MTL::TextureType2D || CreateDesc.Desc->textureType() == MTL::TextureTypeTextureBuffer) && CreateDesc.NumMips == 1 && CreateDesc.ArraySize == 1 && CreateDesc.NumSamples == 1 && CreateDesc.Desc->depth() == 1;
555   Объявляет — FMetalTextureCreateDesc NewCreateDesc = CreateDesc;
558   Если (ShouldUseMemoryless(CreateDesc.Flags) && bIsMSAARequired && CreateDesc.Format != PF_DepthStencil && CreateDesc.Format != PF_R32_FLOAT)
560     Обновляет NewCreateDesc.Flags операцией &= с ~TexCreate_Memoryless
562     Если (GMetalForceIOSTexturesShared)
564       Вызывает NewCreateDesc.Desc->setStorageMode(MTL::StorageModeShared)
565       Вызывает NewCreateDesc.Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModeShared))
567     Иначе
569       Вызывает NewCreateDesc.Desc->setStorageMode(MTL::StorageModePrivate)
570       Вызывает NewCreateDesc.Desc->setResourceOptions((MTL::ResourceOptions)(MTL::ResourceCPUCacheModeDefaultCache | MTL::ResourceStorageModePrivate))
574   Объявляет — const bool bAtomicCompatible = EnumHasAllFlags(CreateDesc.Flags, TexCreate_AtomicCompatible) || EnumHasAllFlags(CreateDesc.Flags, ETextureCreateFlags::Atomic64Compatible);
576   Объявляет — bool bBufferBacked = EnumHasAllFlags(CreateDesc.Flags, TexCreate_UAV | TexCreate_NoTiling);
577   Если (bIsBindless)
579     Записывает в bBufferBacked значение bBufferBacked && !bAtomicCompatible
581   Иначе
583     Записывает в bBufferBacked значение bBufferBacked || bAtomicCompatible
585   Записывает в bBufferBacked значение bBufferCompatibleOption && bBufferBacked
587   Объявляет — const bool bTextureArrayWithAtomics = !bIsBindless && NewCreateDesc.Desc->textureType() == MTL::TextureType2DArray && bAtomicCompatible;
589   Если (bBufferBacked)
591     Объявляет — MTL::Device* MTLDevice = Device.GetDevice();
593     Объявляет — const uint32 MinimumByteAlignment = MTLDevice->minimumLinearTextureAlignmentForPixelFormat(CreateDesc.MTLFormat);
594     Объявляет — const NS::UInteger BytesPerRow = Align(NewCreateDesc.Desc->width() * GPixelFormats[NewCreateDesc.Format].BlockBytes, MinimumByteAlignment);
597     Объявляет — FMetalPooledBufferArgs Args(&Device, BytesPerRow * NewCreateDesc.Desc->height(), BUF_Dynamic, NewCreateDesc.Desc->storageMode(), NewCreateDesc.Desc->cpuCacheMode());
598     Записывает в BackingBuffer значение Device.CreatePooledBuffer(Args)
599     Записывает в Texture значение NS::TransferPtr(BackingBuffer->GetMTLBuffer()->newTexture(NewCreateDesc.Desc.get(), BackingBuffer->GetOffset(), BytesPerRow))
601   Иначе
601     Если (bTextureArrayWithAtomics)
603       Вызывает checkf(GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5, TEXT("Requested texture array with atomics that is unsupported on this platform"))
605       Объявляет — MTL::Device* MTLDevice = Device.GetDevice();
607       Объявляет — const uint32 MinimumByteAlignment = MTLDevice->minimumLinearTextureAlignmentForPixelFormat(CreateDesc.MTLFormat);
608       Объявляет — const NS::UInteger BytesPerRow = Align(NewCreateDesc.Desc->width() * NewCreateDesc.Desc->arrayLength() * GPixelFormats[NewCreateDesc.Format].BlockBytes, MinimumByteAlignment);
611       Объявляет — FMetalPooledBufferArgs Args(&Device, BytesPerRow * NewCreateDesc.Desc->height(), BUF_Dynamic, NewCreateDesc.Desc->storageMode(), NewCreateDesc.Desc->cpuCacheMode());
612       Записывает в BackingBuffer значение Device.CreatePooledBuffer(Args)
614       Вызывает NewCreateDesc.Desc->setWidth(NewCreateDesc.Desc->width() * NewCreateDesc.Desc->arrayLength())
615       Вызывает NewCreateDesc.Desc->setArrayLength(1)
616       Вызывает NewCreateDesc.Desc->setTextureType(MTL::TextureType2D)
617       Записывает в Texture значение NS::TransferPtr(BackingBuffer->GetMTLBuffer()->newTexture(NewCreateDesc.Desc.get(), BackingBuffer->GetOffset(), BytesPerRow))
619     Иначе
621       Если (!bIsBindless)
625         Вызывает checkf(!EnumHasAllFlags(CreateDesc.Flags, TexCreate_AtomicCompatible), TEXT("Requested buffer backed texture that breaks Metal linear texture limitations: %s"), *NSStringToFString(NewCreateDesc.Desc->description()))
628       Вызывает NewCreateDesc.Desc->setUsage(ConvertDescToUsage(CreateDesc))
629       Записывает в Texture значение Device.CreateTexture(this, NewCreateDesc.Desc.get())
632   Вызывает METAL_FATAL_ASSERT(Texture, TEXT("Failed to create texture, desc %s"), *NSStringToFString(CreateDesc.Desc->description()))
634   Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
635     Вызывает Texture->setLabel(DebugName)
640 Записывает в TotalTextureSize значение GetMemorySize()
642 Если (bIsMSAARequired)
644   Объявляет — MTLTextureDescriptorPtr Desc = CreateDesc.Desc;
645   Вызывает check(CreateDesc.bIsRenderTarget)
647   Вызывает Desc->setTextureType(MTL::TextureType2DMultisample)
650   Объявляет — uint32 NewNumSamples;
651   Если (FParse::Value(FCommandLine::Get(), TEXT("msaa="), NewNumSamples))
653     Вызывает Desc->setSampleCount(NewNumSamples)
655   Иначе
657     Вызывает Desc->setSampleCount(CreateDesc.NumSamples)
660   Объявляет — bool bMemoryless = false;
662   Если (ShouldUseMemoryless(CreateDesc.Flags))
664     Записывает в bMemoryless значение true
665     Вызывает Desc->setStorageMode(MTL::StorageModeMemoryless)
666     Вызывает Desc->setResourceOptions(MTL::ResourceStorageModeMemoryless)
669   Записывает в MSAATexture значение Device.CreateTexture(this, Desc.get())
673   Объявляет — const bool bSupportsMSAADepthResolve = Device.SupportsFeature(EMetalFeaturesMSAADepthResolve);
674   Объявляет — const bool bDepthButNoResolveSupported = CreateDesc.Format == PF_DepthStencil && !bSupportsMSAADepthResolve;
675   Если (bDepthButNoResolveSupported)
677     Записывает в Texture значение MSAATexture
680     Записывает в TotalTextureSize значение TotalTextureSize * CreateDesc.NumSamples
682   Иначе
682     Если (!bMemoryless)
685       Обновляет TotalTextureSize операцией += с TotalTextureSize * CreateDesc.NumSamples
688   Если (MSAATexture != Texture)
690     Вызывает check(!MSAAResolveTexture)
693     Объявляет — const bool bSupportsSeparateMSAAAndResolve = FMetalCommandQueue::SupportsSeparateMSAAAndResolveTarget();
694     Если (bSupportsSeparateMSAAAndResolve)
696       Записывает в MSAAResolveTexture значение Texture
698       Записывает в Texture значение MSAATexture
700     Иначе
702       Записывает в MSAAResolveTexture значение Texture
707   Вызывает check(!MSAATexture || MSAAResolveTexture || bDepthButNoResolveSupported)
709   Вызывает UE_LOGF(LogMetal, Verbose, "Creating MSAA %d x %d %ls surface", CreateDesc.Extent.X, CreateDesc.Extent.Y, EnumHasAnyFlags(CreateDesc.Flags, TexCreate_RenderTargetable) ? TEXT("Color") : TEXT("Depth"))
711   Если (MSAATexture.get() == nullptr)
713     Вызывает UE_LOGF(LogMetal, Fatal, "Failed to create MSAA texture")
716   Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
717     Вызывает MSAATexture->setLabel(DebugName)
722 Если (CreateDesc.Format == PF_DepthStencil)
725   Обновляет TotalTextureSize операцией += с CreateDesc.Extent.X * CreateDesc.Extent.Y
729 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
730 Вызывает UE::RHICore::UpdateGlobalTextureStats(GetDesc(), TotalTextureSize, bOnlyStreamableTexturesInTexturePool, true)
732 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
733   Если (IsMetalBindlessEnabled())
735     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
736     Вызывает check(BindlessDescriptorManager)
738     Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::TextureSRV)
```

<a id="sym-1169303"></a>

## FMetalExternalSurface::FMetalExternalSurface

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 743 · function

```
FMetalExternalSurface::FMetalExternalSurface(FMetalDevice & MetalDevice,MTLTexturePtr InTexture,FRHITextureCreateDesc const & CreateDesc,TUniqueFunction<void ()> && InOnDeleteFunction)
```

AST · строки 743–766

```
744 Инициализирует — : FMetalSurface (MetalDevice, InTexture, CreateDesc), OnDeleteFunction(MoveTemp(InOnDeleteFunction))
747 Вызывает check(CreateDesc.Extent.X > 0 && CreateDesc.Extent.Y > 0 && CreateDesc.NumMips > 0)
749 Записывает в FormatKey значение GetMetalPixelFormatKey(Texture->pixelFormat())
752 Записывает в TotalTextureSize значение GetMemorySize()
754 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
755 Вызывает UE::RHICore::UpdateGlobalTextureStats(GetDesc(), TotalTextureSize, bOnlyStreamableTexturesInTexturePool, true)
757 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
758   Если (IsMetalBindlessEnabled())
760     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
761     Вызывает check(BindlessDescriptorManager)
763     Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::TextureSRV, InTexture.get())
```

<a id="sym-1169304"></a>

## FMetalExternalSurface::~FMetalExternalSurface

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 768 · function

```
FMetalExternalSurface::~FMetalExternalSurface()
```

AST · строки 768–776

```
770 Вызывает FMetalDynamicRHI::Get().DeferredDelete([DeleteFunction=MoveTemp(OnDeleteFunction), InTexture=Texture]{ DeleteFunction(); })
775 Вызывает Texture.reset()
```

<a id="sym-1169305"></a>

## FMetalExternalSurface::~FMetalExternalSurface::__anon0b575cfd0102

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 770 · function

```
FMetalExternalSurface::~FMetalExternalSurface::__anon0b575cfd0102
```

Лямбда AST · строки 770–772

```
770 Захват лямбды — [DeleteFunction=MoveTemp(OnDeleteFunction), InTexture=Texture]
771 Вызывает DeleteFunction()
```

<a id="sym-1169306"></a>

## FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 778 · function

```
FTextureRHIRef FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,CVMetalTextureRef Resource)
```

AST с фрагментами · строки 778–795

```
780 Вызывает CFRetain(Resource)
782 Объявляет — MTLTexturePtr MetalTexture = NS::RetainPtr((__bridge MTL::Texture*)CVMetalTextureGetTexture((CVPixelBufferRef)Resource));
784 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("MetalTexture2DFromResource"), MetalTexture->width(), MetalTexture->height(), Format) .SetClearValue(ClearValueBinding) .SetFlags(TexCreateFlags) .SetNumMips(MetalTexture->mipmapLevelCount()) .SetNumSamples(MetalTexture->sampleCount()) .DetermineInititialState();
792 Возвращает new FMetalExternalSurface(*Device, MetalTexture, Desc, [Resource]() { CFRelease(Resource); })
```

<a id="sym-1169307"></a>

## FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture::__anon0b575cfd0202

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 792 · function

```
FMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture::__anon0b575cfd0202()
```

Лямбда AST · строки 792–794

```
792 Захват лямбды — [Resource]
793 Вызывает CFRelease(Resource)
```

<a id="sym-1169308"></a>

## FMetalSurface::Initialize

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 797 · function

```
void FMetalSurface::Initialize(FRHICommandListBase & RHICmdList)
```

AST · строки 797–808

```
799 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
800   Если (BindlessHandle.IsValid())
802     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
803     Вызывает check(BindlessDescriptorManager)
805     Вызывает BindlessDescriptorManager->UpdateDescriptor(RHICmdList, BindlessHandle, Texture.get(), EMetalDescriptorUpdateType::Immediate)
```

<a id="sym-1169309"></a>

## FMetalDeferredStats::FMetalDeferredStats

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 813 · function

```
FMetalDeferredStats::FMetalDeferredStats()
```

AST · строки 813–813

```
813 Пустое тело функции.
```

<a id="sym-1169310"></a>

## FMetalDeferredStats::~FMetalDeferredStats

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 814 · function

```
FMetalDeferredStats::~FMetalDeferredStats()
```

AST · строки 814–818

```
816 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
817 Вызывает UE::RHICore::UpdateGlobalTextureStats(Flags, Dimension, TextureSize, bOnlyStreamableTexturesInTexturePool, false)
```

<a id="sym-1169311"></a>

## FMetalSurface::~FMetalSurface

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 825 · function

```
FMetalSurface::~FMetalSurface()
```

AST · строки 825–877

```
827 Если (BackingBuffer)
829   Вызывает FMetalDynamicRHI::Get().DeferredDelete(BackingBuffer)
832 Если (MSAATexture)
834   Если (Texture != MSAATexture)
836     Вызывает SafeRelease(MSAATexture)
841 Если (MSAAResolveTexture)
843   Если (Texture != MSAAResolveTexture)
845     Вызывает SafeRelease(MSAAResolveTexture)
849 Если (!(GetDesc().Flags & TexCreate_Presentable) && Texture)
851   Вызывает SafeRelease(Texture)
854 Вызывает MSAATexture.reset()
855 Вызывает MSAAResolveTexture.reset()
856 Вызывает Texture.reset()
859 Объявляет — FMetalDeferredStats* DeferredStats = new FMetalDeferredStats;
860 Записывает в DeferredStats->Dimension значение GetDesc().Dimension
861 Записывает в DeferredStats->Flags значение GetDesc().Flags
862 Записывает в DeferredStats->TextureSize значение TotalTextureSize
864 Вызывает FMetalDynamicRHI::Get().DeferredDelete([DeferredStats]() { delete DeferredStats; })
868 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
869   Если (IsMetalBindlessEnabled())
871     Если (BindlessHandle.IsValid())
873       Вызывает FMetalDynamicRHI::Get().DeferredDelete(BindlessHandle)
```

<a id="sym-1169312"></a>

## FMetalSurface::~FMetalSurface::__anon0b575cfd0302

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 864 · function

```
FMetalSurface::~FMetalSurface::__anon0b575cfd0302()
```

Лямбда AST · строки 864–866

```
864 Захват лямбды — [DeferredStats]
865 Операция — delete DeferredStats
```

<a id="sym-1169313"></a>

## FMetalSurface::SafeRelease

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 879 · function

```
void FMetalSurface::SafeRelease(MTLTexturePtr InTexture)
```

AST · строки 879–885

```
881 Если (GIsMetalInitialized && GDynamicRHI)
883   Вызывает FMetalDynamicRHI::Get().DeferredDelete(InTexture)
```

<a id="sym-1169314"></a>

## FMetalSurface::AllocSurface

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 887 · function

```
MTL::Buffer * FMetalSurface::AllocSurface(const FRHILockTextureArgs & Arguments,uint32 MipBytes,uint32 DestStride)
```

AST · строки 887–915

```
889 Вызывает check(IsInRenderingThread())
893 Объявляет — MTL::Device* MTLDevice = Device.GetDevice();
894 Объявляет — MTL::Buffer* Buffer = MTLDevice->newBuffer(MipBytes, MTL::ResourceStorageModeShared);
895 Вызывает Buffer->setLabel(NS::String::string("Temporary Surface Backing", NS::UTF8StringEncoding))
898 Вызывает GRHILockTracker.Lock(Arguments, Buffer, false)
900 Ветка препроцессора — #if PLATFORM_MAC
902   Если (GetDesc().Format == PF_G8 && EnumHasAnyFlags(GetDesc().Flags, TexCreate_SRGB) && Arguments.LockMode == RLM_WriteOnly && Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
907     Вызывает check(GetDesc().Dimension == ETextureDimension::Texture2D || GetDesc().Dimension == ETextureDimension::Texture3D)
908     Записывает в DestStride значение FMath::Max<uint32>(GetDesc().Extent.X >> Arguments.MipIndex, 1)
912 Вызывает check(Buffer)
914 Возвращает Buffer
```

<a id="sym-1169315"></a>

## FMetalSurface::UpdateSurfaceAndDestroySourceBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 917 · function

```
void FMetalSurface::UpdateSurfaceAndDestroySourceBuffer(FMetalRHICommandContext * Context,MTL::Buffer * SourceBuffer,uint32 MipIndex,uint32 ArrayIndex)
```

AST · строки 917–1017

```
919 Ветка препроцессора — #if STATS
920   Объявляет — uint64 Start = FPlatformTime::Cycles64();
922 Вызывает check(SourceBuffer)
924 Объявляет — uint32 Stride;
925 Объявляет — uint32 BytesPerImage = GetMipSize(MipIndex, &Stride, true);
927 Объявляет — MTL::Region Region;
928 Если (GetDesc().IsTexture3D())
931   Записывает в Region значение MTL::Region( 0, 0, 0, FMath::Max<uint32>(GetDesc().Extent.X >> MipIndex, 1), FMath::Max<uint32>(GetDesc().Extent.Y >> MipIndex, 1), FMath::Max<uint32>(GetDesc().Depth >> MipIndex, 1) )
938 Иначе
941   Записывает в Region значение MTL::Region( 0, 0, FMath::Max<uint32>(GetDesc().Extent.X >> MipIndex, 1), FMath::Max<uint32>(GetDesc().Extent.Y >> MipIndex, 1) )
948 Ветка препроцессора — #if PLATFORM_MAC
950   Если (GetDesc().Format == PF_G8 && EnumHasAnyFlags(GetDesc().Flags, TexCreate_SRGB) && Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
954     Вызывает check(GetDesc().Dimension == ETextureDimension::Texture2D || GetDesc().Dimension == ETextureDimension::Texture3D)
956     Объявляет — TArray<uint8> Data;
957     Объявляет — uint8* ExpandedMem = (uint8*) SourceBuffer->contents();
958     Вызывает check(ExpandedMem)
959     Вызывает Data.Append(ExpandedMem, BytesPerImage)
960     Объявляет — uint32 SrcStride = FMath::Max<uint32>(GetDesc().Extent.X >> MipIndex, 1);
962     Цикл — for(uint z = 0; z < FMath::Max<uint32>(GetDesc().Depth >> MipIndex, 1); z++)
964       Объявляет — uint32_t DepthOffset = z * (GetDesc().Extent.X * GetDesc().Extent.Y);
965       Цикл — for(uint y = 0; y < FMath::Max<uint32>(GetDesc().Extent.Y >> MipIndex, 1); y++)
967         Объявляет — uint8* RowDest = ExpandedMem;
968         Цикл — for(uint x = 0; x < FMath::Max<uint32>(GetDesc().Extent.X >> MipIndex, 1); x++)
970           Записывает в *(RowDest++) значение Data[(y * SrcStride) + DepthOffset + x]
971           Записывает в *(RowDest++) значение Data[(y * SrcStride) + DepthOffset + x]
972           Записывает в *(RowDest++) значение Data[(y * SrcStride) + DepthOffset + x]
973           Записывает в *(RowDest++) значение Data[(y * SrcStride) + DepthOffset + x]
975         Записывает в ExpandedMem значение (ExpandedMem + Stride)
981 Объявляет — FMetalBufferPtr Source = FMetalBufferPtr(new FMetalBuffer(SourceBuffer, FMetalBuffer::FreePolicy::Owner));
983 Если (Texture->storageMode() == MTL::StorageModePrivate)
985   Операция — MTL_SCOPED_AUTORELEASE_POOL
987   Объявляет — int64 Size = BytesPerImage * Region.size.depth * FMath::Max(1u, ArrayIndex);
989   Объявляет — MTL::BlitOption Options = MTL::BlitOptionNone;
990   Ветка препроцессора — #if !PLATFORM_MAC
991     Если (Texture->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && Texture->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
993       Записывает в Options значение MTL::BlitOptionRowLinearPVRTC
996   Вызывает Context->CopyFromBufferToTexture(Source, 0, Stride, BytesPerImage, Region.size, Texture.get(), ArrayIndex, MipIndex, Region.origin, Options)
998   Вызывает INC_DWORD_STAT_BY(STAT_MetalTextureMemUpdate, Size)
1000 Иначе
1002   Ветка препроцессора — #if !PLATFORM_MAC
1003     Если (Texture->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && Texture->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
1005       Записывает в Stride значение 0
1006       Записывает в BytesPerImage значение 0
1010   Вызывает Texture->replaceRegion(Region, MipIndex, ArrayIndex, SourceBuffer->contents(), Stride, BytesPerImage)
1011   Записывает в SourceBuffer значение nullptr
1013   Вызывает INC_DWORD_STAT_BY(STAT_MetalTextureMemUpdate, BytesPerImage)
1016 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Source)
```

<a id="sym-1169316"></a>

## FMetalSurface::Lock

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1019 · function

```
FRHILockTextureResult FMetalSurface::Lock(const FRHILockTextureArgs & Arguments,bool bSingleLayer)
```

AST · строки 1019–1152

```
1021 Объявляет — const uint32 ResourceIndex = UE::RHICore::GetLockArrayIndex(GetDesc(), Arguments);
1023 Объявляет — FRHILockTextureResult Result;
1026 Объявляет — uint32 MipBytes = GetMipSize(Arguments.MipIndex, &Result.Stride, bSingleLayer);
1027 Записывает в Result.ByteCount значение MipBytes
1030 Объявляет — MTL::Buffer* SourceData = AllocSurface(Arguments, MipBytes, Result.Stride);
1032 Выбор ветви — switch(Arguments.LockMode)
1034   Ветка RLM_ReadOnly
1036     Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalTexturePageOffTime)
1038     Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1040     Объявляет — MTL::Region Region;
1041     Если (GetDesc().IsTexture3D())
1044       Записывает в Region значение MTL::Region( 0, 0, 0, FMath::Max<uint32>(GetDesc().Extent.X >> Arguments.MipIndex, 1), FMath::Max<uint32>(GetDesc().Extent.Y >> Arguments.MipIndex, 1), FMath::Max<uint32>(GetDesc().Depth >> Arguments.MipIndex, 1))
1050     Иначе
1053       Записывает в Region значение MTL::Region( 0, 0, FMath::Max<uint32>(GetDesc().Extent.X >> Arguments.MipIndex, 1), FMath::Max<uint32>(GetDesc().Extent.Y >> Arguments.MipIndex, 1) )
1060     Если (Texture->storageMode() == MTL::StorageModePrivate)
1063       Вызывает RHICmdList.EnqueueLambda( [this, ResourceIndex, MipIndex = Arguments.MipIndex, Region, SourceData, Stride = Result.Stride, MipBytes](FRHICommandListImmediate& RHICmdList) { FMetalBufferPtr Source = FMetalBufferPtr(new FMetalBuffer(SourceData, FMetalBuffer::FreePolicy::Temporary)); FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.CopyFromTextureToBuffer(this->Texture.get(), ResourceIndex, MipIndex, Region.origin, Region.size, Source, 0, Stride, MipBytes, MTL::BlitOptionNone); })
1071       Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1073     Иначе
1075       Ветка препроцессора — #if PLATFORM_MAC
1076         Если (this->Texture->storageMode() == MTL::StorageModeManaged)
1079           Вызывает RHICmdList.EnqueueLambda( [this, ResourceIndex, MipIndex = Arguments.MipIndex](FRHICommandListImmediate& RHICmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.SynchronizeTexture(this->Texture.get(), ResourceIndex, MipIndex); })
1085           Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1090       Ветка препроцессора — #if 0
1091         Если (GetDesc().Format == PF_PVRTC2 || GetDesc().Format == PF_PVRTC4)
1094           Записывает в Result.Stride значение 0
1095           Записывает в MipBytes значение 0
1098       Объявляет — uint32 BytesPerRow = Result.Stride;
1099       Если (GetDesc().Format == PF_PVRTC2 || GetDesc().Format == PF_PVRTC4)
1102         Записывает в BytesPerRow значение 0
1103         Записывает в MipBytes значение 0
1106       Объявляет — uint32_t BytesPerImage = MipBytes;
1107       Записывает в BytesPerImage значение MipBytes / Region.size.depth
1109       Объявляет — void * Contents = SourceData->contents();
1111       Вызывает Texture->getBytes(Contents, BytesPerRow, BytesPerImage, Region, Arguments.MipIndex, ResourceIndex)
1114     Ветка препроцессора — #if PLATFORM_MAC
1116       Если ( GetDesc().Format == PF_G8 && GetDesc().Dimension == ETextureDimension::Texture2D && EnumHasAnyFlags(GetDesc().Flags, TexCreate_SRGB) && Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
1121         Объявляет — TArray<uint8> Data;
1122         Объявляет — uint8* ExpandedMem = (uint8*)SourceData->contents();
1123         Вызывает Data.Append(ExpandedMem, MipBytes)
1124         Объявляет — uint32 SrcStride = Result.Stride;
1125         Записывает в Result.Stride значение FMath::Max<uint32>(GetDesc().Extent.X >> Arguments.MipIndex, 1)
1126         Цикл — for(uint y = 0; y < FMath::Max<uint32>(GetDesc().Extent.Y >> Arguments.MipIndex, 1); y++)
1128           Объявляет — uint8* RowDest = ExpandedMem;
1129           Цикл — for(uint x = 0; x < FMath::Max<uint32>(GetDesc().Extent.X >> Arguments.MipIndex, 1); x++)
1131             Записывает в *(RowDest++) значение Data[(y * SrcStride) + (x * 4)]
1133           Записывает в ExpandedMem значение (ExpandedMem + Result.Stride)
1138     Выходит из ближайшего цикла или switch — break;
1140   Ветка RLM_WriteOnly
1142     Выходит из ближайшего цикла или switch — break;
1144   Ветка default
1145     Вызывает check(false)
1146     Выходит из ближайшего цикла или switch — break;
1149 Записывает в Result.Data значение SourceData->contents()
1151 Возвращает Result
```

<a id="sym-1169317"></a>

## FMetalSurface::Lock::__anon0b575cfd0402

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1065 · function

```
FMetalSurface::Lock::__anon0b575cfd0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1065–1070

```
1064 Захват лямбды — [this, ResourceIndex, MipIndex = Arguments.MipIndex, Region, SourceData, Stride = Result.Stride, MipBytes]
1066 Объявляет — FMetalBufferPtr Source = FMetalBufferPtr(new FMetalBuffer(SourceData, FMetalBuffer::FreePolicy::Temporary));
1068 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
1069 Вызывает Context.CopyFromTextureToBuffer(this->Texture.get(), ResourceIndex, MipIndex, Region.origin, Region.size, Source, 0, Stride, MipBytes, MTL::BlitOptionNone)
```

<a id="sym-1169318"></a>

## FMetalSurface::Lock::__anon0b575cfd0502

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1081 · function

```
FMetalSurface::Lock::__anon0b575cfd0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1081–1084

```
1080 Захват лямбды — [this, ResourceIndex, MipIndex = Arguments.MipIndex]
1082 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
1083 Вызывает Context.SynchronizeTexture(this->Texture.get(), ResourceIndex, MipIndex)
```

<a id="sym-1169319"></a>

## FMetalSurface::Unlock

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1154 · function

```
void FMetalSurface::Unlock(const FRHILockTextureArgs & Arguments)
```

AST · строки 1154–1170

```
1156 Вызывает check(IsInRenderingThread())
1158 Объявляет — FRHILockTracker::FTextureLockParams Params = GRHILockTracker.Unlock(Arguments);
1159 Объявляет — MTL::Buffer* SourceData = reinterpret_cast<MTL::Buffer*>(Params.Data);
1161 Объявляет — const uint32 ResourceIndex = UE::RHICore::GetLockArrayIndex(GetDesc(), Arguments);
1163 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1164 Вызывает RHICmdList.EnqueueLambda( [Surface = this, SourceData, MipIndex = Arguments.MipIndex, ResourceIndex](FRHICommandListBase& ExecutingCmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); Surface->UpdateSurfaceAndDestroySourceBuffer(&Context, SourceData, MipIndex, ResourceIndex); })
```

<a id="sym-1169320"></a>

## FMetalSurface::Unlock::__anon0b575cfd0602

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1166 · function

```
FMetalSurface::Unlock::__anon0b575cfd0602(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1166–1169

```
1165 Захват лямбды — [Surface = this, SourceData, MipIndex = Arguments.MipIndex, ResourceIndex]
1167 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
1168 Вызывает Surface->UpdateSurfaceAndDestroySourceBuffer(&Context, SourceData, MipIndex, ResourceIndex)
```

<a id="sym-1169321"></a>

## FMetalSurface::AsyncLock

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1172 · function

```
FRHILockTextureResult FMetalSurface::AsyncLock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1172–1189

```
1174 Объявляет — bool bDirectLock = (Arguments.LockMode == RLM_ReadOnly || !GIsRHIInitialized);
1177 Если (bDirectLock && Arguments.bNeedsDefaultRHIFlush)
1180   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_LockTexture_Flush)
1181   Вызывает RHICmdList.GetAsImmediate().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
1184 Объявляет — const FRHILockTextureResult Result = Lock(Arguments, false);
1186 Вызывает check(Result.Data)
1188 Возвращает Result
```

<a id="sym-1169322"></a>

## FMetalSurface::GetMipSize

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1191 · function

```
uint32 FMetalSurface::GetMipSize(uint32 MipIndex,uint32 * Stride,bool bSingleLayer)
```

AST с фрагментами · строки 1191–1236

```
1193 Объявляет — EPixelFormat PixelFormat = GetDesc().Format;
1196 Объявляет — bool const bPixelFormatASTC = IsPixelFormatASTCCompressed(PixelFormat);
1199 Объявляет — const uint32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
1200 Объявляет — const uint32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
1201 Объявляет — const uint32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
1202 Объявляет — const uint32 Alignment = 1u;
1203 Объявляет — const uint32 UnalignedMipSizeX = FMath::Max<uint32>(GetDesc().Extent.X >> MipIndex, BlockSizeX);
1204 Объявляет — const uint32 UnalignedMipSizeY = FMath::Max<uint32>(GetDesc().Extent.Y >> MipIndex, BlockSizeY);
1205 Объявляет — const uint32 MipSizeX = (bPixelFormatASTC) ? AlignArbitrary(UnalignedMipSizeX, BlockSizeX) : UnalignedMipSizeX;
1206 Объявляет — const uint32 MipSizeY = (bPixelFormatASTC) ? AlignArbitrary(UnalignedMipSizeY, BlockSizeY) : UnalignedMipSizeY;
1208 Объявляет — const uint32 MipSizeZ = bSingleLayer ? 1 : FMath::Max<uint32>(GetDesc().Depth >> MipIndex, 1u);
1209 Объявляет — uint32 NumBlocksX = (MipSizeX + BlockSizeX - 1) / BlockSizeX;
1210 Объявляет — uint32 NumBlocksY = (MipSizeY + BlockSizeY - 1) / BlockSizeY;
1211 Если (PixelFormat == PF_PVRTC2 || PixelFormat == PF_PVRTC4)
1214   Записывает в NumBlocksX значение FMath::Max<uint32>(NumBlocksX, 2)
1215   Записывает в NumBlocksY значение FMath::Max<uint32>(NumBlocksY, 2)
1217 Ветка препроцессора — #if PLATFORM_MAC
1218   Объявляет — else if (PixelFormat == PF_G8 && EnumHasAnyFlags(GetDesc().Flags, TexCreate_SRGB) && Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
1221   Обновляет NumBlocksX операцией *= с 4
1225 Объявляет — const uint32 MipStride = NumBlocksX * BlockBytes;
1226 Объявляет — const uint32 AlignedStride = ((MipStride - 1) & ~(Alignment - 1)) + Alignment;
1228 Объявляет — const uint32 MipBytes = AlignedStride * NumBlocksY * MipSizeZ;
1230 Если (Stride)
1232   Записывает в *Stride значение AlignedStride
1235 Возвращает MipBytes
```

<a id="sym-1169323"></a>

## FMetalSurface::GetMemorySize

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1238 · function

```
uint32 FMetalSurface::GetMemorySize()
```

AST · строки 1238–1259

```
1241 Если (TotalTextureSize != 0)
1243   Возвращает TotalTextureSize
1246 Если (!Texture)
1248   Возвращает 0
1251 Объявляет — uint32 TotalSize = 0;
1252 Цикл — for (uint32 MipIndex = 0; MipIndex < Texture->mipmapLevelCount(); MipIndex++)
1254   Объявляет — uint32 NumFaces = (GetDesc().IsTextureCube() ? 6 : 1);
1255   Обновляет TotalSize операцией += с GetMipSize(MipIndex, NULL, false) * GetDesc().ArraySize * NumFaces
1258 Возвращает TotalSize
```

<a id="sym-1169324"></a>

## FMetalSurface::GetNumFaces

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1261 · function

```
uint32 FMetalSurface::GetNumFaces()
```

AST · строки 1261–1266

```
1265 Возвращает GetDesc().Depth * GetDesc().ArraySize * (GetDesc().IsTextureCube() ? 6 : 1)
```

<a id="sym-1169325"></a>

## FMetalSurface::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1268 · function

```
MTLTexturePtr FMetalSurface::GetDrawableTexture()
```

AST · строки 1268–1302

```
1270 Объявляет — FScopeLock Lock(&DrawableMutex);
1271 Если (!Texture && EnumHasAnyFlags(GetDesc().Flags, TexCreate_Presentable))
1273   Вызывает check(Viewport)
1274   Записывает в Texture значение NS::RetainPtr(Viewport->GetDrawableTexture(EMetalViewportAccessRHI, this))
1276   Если (!Texture)
1280     Объявляет — FRHITextureCreateDesc FallbackCreateDesc = FRHITextureCreateDesc::Create2D(TEXT("BackBufferFallback"), GetDesc().Extent.X, GetDesc().Extent.Y, GetDesc().Format) .SetClearValue(GetDesc().ClearValue) .SetFlags(GetDesc().Flags & ~ETextureCreateFlags::Presentable);
1285     Объявляет — FMetalTextureCreateDesc MetalFallbackDesc(Device, FallbackCreateDesc);
1286     Записывает в Texture значение NS::TransferPtr(Device.GetDevice()->newTexture(MetalFallbackDesc.Desc.get()))
1288     Вызывает UE_LOG(LogMetal, Warning, TEXT("Failed to acquire a drawable texture for the viewport back buffer; rendering this frame into a transient substitute texture."))
1291   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1292     Если (IsMetalBindlessEnabled())
1294       Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
1295       Вызывает check(BindlessDescriptorManager)
1297       Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::TextureSRV, Texture.get())
1301 Возвращает Texture
```

<a id="sym-1169326"></a>

## FMetalSurface::ReleaseDrawableTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1304 · function

```
void FMetalSurface::ReleaseDrawableTexture()
```

AST · строки 1304–1315

```
1306 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1307   Если (BindlessHandle.IsValid())
1309     Вызывает FMetalDynamicRHI::Get().DeferredDelete(BindlessHandle)
1310     Записывает в BindlessHandle значение {}
1314 Вызывает Texture.reset()
```

<a id="sym-1169327"></a>

## FMetalSurface::GetCurrentTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1317 · function

```
MTLTexturePtr FMetalSurface::GetCurrentTexture()
```

AST · строки 1317–1326

```
1319 Объявляет — MTLTexturePtr Tex;
1320 Если (Viewport && EnumHasAnyFlags(GetDesc().Flags, TexCreate_Presentable))
1322   Вызывает check(Viewport)
1323   Записывает в Tex значение NS::RetainPtr(Viewport->GetCurrentTexture(EMetalViewportAccessRHI))
1325 Возвращает Tex
```

<a id="sym-1169328"></a>

## FMetalDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1333 · function

```
void FMetalDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 1333–1346

```
1335 Вызывает UE::RHICore::FillBaselineTextureMemoryStats(OutStats)
1337 Если (MemoryStats.TotalGraphicsMemory > 0)
1339   Записывает в OutStats.DedicatedVideoMemory значение MemoryStats.DedicatedVideoMemory
1340   Записывает в OutStats.DedicatedSystemMemory значение MemoryStats.DedicatedSystemMemory
1341   Записывает в OutStats.SharedSystemMemory значение MemoryStats.SharedSystemMemory
1342   Записывает в OutStats.TotalGraphicsMemory значение MemoryStats.TotalGraphicsMemory
1345 Записывает в OutStats.LargestContiguousAllocation значение OutStats.StreamingMemorySize
```

<a id="sym-1169329"></a>

## FMetalDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1348 · function

```
bool FMetalDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor *,int32,int32,int32,int32)
```

AST · строки 1348–1352

```
1350 Вызывает NOT_SUPPORTED("RHIGetTextureMemoryVisualizeData")
1351 Возвращает false
```

<a id="sym-1169330"></a>

## FMetalDynamicRHI::RHIComputeMemorySize

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1354 · function

```
uint32 FMetalDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 1354–1363

```
1356 Операция — MTL_SCOPED_AUTORELEASE_POOL
1357 Если (!TextureRHI)
1359   Возвращает 0
1362 Возвращает GetMetalSurfaceFromRHITexture(TextureRHI)->GetMemorySize()
```

<a id="sym-1169331"></a>

## FMetalInitializerMemory::FMetalInitializerMemory

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1371 · function

```
FMetalInitializerMemory::FMetalInitializerMemory(MTL::Buffer * InMemory)
```

AST · строки 1371–1374

```
1372 Инициализирует — : Memory(InMemory)
1373 Пустое тело функции.
```

<a id="sym-1169332"></a>

## FMetalInitializerMemory::FMetalInitializerMemory

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1375 · function

```
FMetalInitializerMemory::FMetalInitializerMemory(FMetalInitializerMemory && Other)
```

AST · строки 1375–1379

```
1376 Инициализирует — : Memory(Other.Memory)
1378 Записывает в Other.Memory значение nullptr
```

<a id="sym-1169333"></a>

## FMetalInitializerMemory::~FMetalInitializerMemory

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1381 · function

```
FMetalInitializerMemory::~FMetalInitializerMemory()
```

AST · строки 1381–1387

```
1383 Если (Memory)
1385   Вызывает Memory->release()
```

<a id="sym-1169334"></a>

## FMetalInitializerMemory::Relinquish

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1389 · function

```
MTL::Buffer * FMetalInitializerMemory::Relinquish()
```

AST · строки 1389–1399

```
1391 Если (Memory)
1393   Объявляет — MTL::Buffer* Result = Memory;
1394   Записывает в Memory значение nullptr
1395   Возвращает Result
1398 Возвращает nullptr
```

<a id="sym-1169335"></a>

## IsMetalTextureInitializingPVRTC

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1404 · function

```
bool IsMetalTextureInitializingPVRTC(MTL::Texture * Texture)
```

AST · строки 1404–1411

```
1406 Ветка препроцессора — #if !PLATFORM_MAC
1407   Возвращает (Texture->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && Texture->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
1408   Ветка препроцессора — #else
1409     Возвращает false
```

<a id="sym-1169336"></a>

## CreateWritableTextureInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1413 · function

```
UE::RHICore::FDefaultLayoutTextureInitializer CreateWritableTextureInitializer(FRHICommandListBase & RHICmdList,FMetalSurface * Texture,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1413–1506

```
1415 Объявляет — const uint64 WritableMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
1417 Объявляет — MTL::Buffer* WritableBuffer = Texture->Device.GetDevice()->newBuffer(WritableMemorySize, MTL::ResourceStorageModeShared);
1418 Вызывает WritableBuffer->setLabel(NS::String::string("Texture Initializer Scratch", NS::UTF8StringEncoding))
1420 Возвращает UE::RHICore::FDefaultLayoutTextureInitializer(RHICmdList, Texture, WritableBuffer->contents(), WritableMemorySize, [Texture = TRefCountPtr<FMetalSurface>(Texture), WritableBuffer = FMetalInitializerMemory(WritableBuffer), WritableMemorySize](FRHICommandListBase& RHICmdList) mutable { Texture->Initialize(RHICmdList); RHICmdList.EnqueueLambda( [Texture, WritableBuffer = MoveTemp(WritableBuffer), WritableMemorySize](FRHICommandListBase& RHICmdList) mutable { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); MTL::Texture* const MetalTexture = Texture->Texture.get(); const bool bPrivateStorage = MetalTexture->storageMode() == MTL::StorageModePrivate; const bool bPVRTC = IsMetalTextureInitializingPVRTC(MetalTexture); const MTL::BlitOption CopyOptions = bPVRTC ? MTL::BlitOptionRowLinearPVRTC : MTL::BlitOptionNone; FMetalBufferPtr SourceBuffer = FMetalBufferPtr(new FMetalBuffer(WritableBuffer.Relinquish(), FMetalBuffer::FreePolicy::Owner)); const FRHITextureDesc& TextureDesc = Texture->GetDesc(); const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1; for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++) { for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++) { for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++) { uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize); // The number of bytes between each 2D image of a 3D texture. This should be 0 for 2D textures. uint64 SourceBytesPerImage = 0; if (TextureDesc.IsTexture3D()) { SourceBytesPerImage = Texture->GetMipSize(MipIndex, nullptr, true); } check((Offset + SubresourceSize) <= WritableMemorySize); const uint32 FullArrayIndex = FaceIndex + ArrayIndex * FaceCount; const FUintVector3 Extents = UE::RHITextureUtils::CalculateMipExtents(TextureDesc, MipIndex); const MTL::Region Region = MTL::Region(0, 0, 0, Extents.X, Extents.Y, Extents.Z); if (bPrivateStorage) { Context.CopyFromBufferToTexture( SourceBuffer, Offset, SubresourceStride, SourceBytesPerImage, Region.size, MetalTexture, FullArrayIndex, MipIndex, Region.origin, CopyOptions ); } else { // @todo Calculate correct strides and byte-counts const uint64 UsedStride = bPVRTC ? 0 : SubresourceStride; const uint64 UsedSize = bPVRTC ? 0 : SourceBytesPerImage; MetalTexture->replaceRegion( Region, MipIndex, FullArrayIndex, SourceBuffer->Contents(), UsedStride, UsedSize ); } } } } FMetalDynamicRHI::Get().DeferredDelete(SourceBuffer); } ); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); } )
```

<a id="sym-1169337"></a>

## CreateWritableTextureInitializer::__anon0b575cfd0702

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1422 · function

```
CreateWritableTextureInitializer::__anon0b575cfd0702(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1422–1504

```
1421 Захват лямбды — [Texture = TRefCountPtr<FMetalSurface>(Texture), WritableBuffer = FMetalInitializerMemory(WritableBuffer), WritableMemorySize]
1423 Вызывает Texture->Initialize(RHICmdList)
1425 Вызывает RHICmdList.EnqueueLambda( [Texture, WritableBuffer = MoveTemp(WritableBuffer), WritableMemorySize](FRHICommandListBase& RHICmdList) mutable { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); MTL::Texture* const MetalTexture = Texture->Texture.get(); const bool bPrivateStorage = MetalTexture->storageMode() == MTL::StorageModePrivate; const bool bPVRTC = IsMetalTextureInitializingPVRTC(MetalTexture); const MTL::BlitOption CopyOptions = bPVRTC ? MTL::BlitOptionRowLinearPVRTC : MTL::BlitOptionNone; FMetalBufferPtr SourceBuffer = FMetalBufferPtr(new FMetalBuffer(WritableBuffer.Relinquish(), FMetalBuffer::FreePolicy::Owner)); const FRHITextureDesc& TextureDesc = Texture->GetDesc(); const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1; for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++) { for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++) { for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++) { uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize); // The number of bytes between each 2D image of a 3D texture. This should be 0 for 2D textures. uint64 SourceBytesPerImage = 0; if (TextureDesc.IsTexture3D()) { SourceBytesPerImage = Texture->GetMipSize(MipIndex, nullptr, true); } check((Offset + SubresourceSize) <= WritableMemorySize); const uint32 FullArrayIndex = FaceIndex + ArrayIndex * FaceCount; const FUintVector3 Extents = UE::RHITextureUtils::CalculateMipExtents(TextureDesc, MipIndex); const MTL::Region Region = MTL::Region(0, 0, 0, Extents.X, Extents.Y, Extents.Z); if (bPrivateStorage) { Context.CopyFromBufferToTexture( SourceBuffer, Offset, SubresourceStride, SourceBytesPerImage, Region.size, MetalTexture, FullArrayIndex, MipIndex, Region.origin, CopyOptions ); } else { // @todo Calculate correct strides and byte-counts const uint64 UsedStride = bPVRTC ? 0 : SubresourceStride; const uint64 UsedSize = bPVRTC ? 0 : SourceBytesPerImage; MetalTexture->replaceRegion( Region, MipIndex, FullArrayIndex, SourceBuffer->Contents(), UsedStride, UsedSize ); } } } } FMetalDynamicRHI::Get().DeferredDelete(SourceBuffer); } )
1503 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1169338"></a>

## CreateWritableTextureInitializer::__anon0b575cfd0702::__anon0b575cfd0802

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1427 · function

```
CreateWritableTextureInitializer::__anon0b575cfd0702::__anon0b575cfd0802(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1427–1500

```
1426 Захват лямбды — [Texture, WritableBuffer = MoveTemp(WritableBuffer), WritableMemorySize]
1428 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
1430 Объявляет — MTL::Texture* const MetalTexture = Texture->Texture.get();
1432 Объявляет — const bool bPrivateStorage = MetalTexture->storageMode() == MTL::StorageModePrivate;
1433 Объявляет — const bool bPVRTC = IsMetalTextureInitializingPVRTC(MetalTexture);
1434 Объявляет — const MTL::BlitOption CopyOptions = bPVRTC ? MTL::BlitOptionRowLinearPVRTC : MTL::BlitOptionNone;
1436 Объявляет — FMetalBufferPtr SourceBuffer = FMetalBufferPtr(new FMetalBuffer(WritableBuffer.Relinquish(), FMetalBuffer::FreePolicy::Owner));
1438 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
1439 Объявляет — const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1;
1441 Цикл — for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++)
1443   Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++)
1445     Цикл — for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++)
1447       Объявляет — uint64 SubresourceStride = 0;
1448       Объявляет — uint64 SubresourceSize = 0;
1449       Объявляет — const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize);
1452       Объявляет — uint64 SourceBytesPerImage = 0;
1453       Если (TextureDesc.IsTexture3D())
1455         Записывает в SourceBytesPerImage значение Texture->GetMipSize(MipIndex, nullptr, true)
1458       Вызывает check((Offset + SubresourceSize) <= WritableMemorySize)
1460       Объявляет — const uint32 FullArrayIndex = FaceIndex + ArrayIndex * FaceCount;
1462       Объявляет — const FUintVector3 Extents = UE::RHITextureUtils::CalculateMipExtents(TextureDesc, MipIndex);
1463       Объявляет — const MTL::Region Region = MTL::Region(0, 0, 0, Extents.X, Extents.Y, Extents.Z);
1465       Если (bPrivateStorage)
1467         Вызывает Context.CopyFromBufferToTexture( SourceBuffer, Offset, SubresourceStride, SourceBytesPerImage, Region.size, MetalTexture, FullArrayIndex, MipIndex, Region.origin, CopyOptions )
1480       Иначе
1483         Объявляет — const uint64 UsedStride = bPVRTC ? 0 : SubresourceStride;
1484         Объявляет — const uint64 UsedSize = bPVRTC ? 0 : SourceBytesPerImage;
1486         Вызывает MetalTexture->replaceRegion( Region, MipIndex, FullArrayIndex, SourceBuffer->Contents(), UsedStride, UsedSize )
1499 Вызывает FMetalDynamicRHI::Get().DeferredDelete(SourceBuffer)
```

<a id="sym-1169339"></a>

## FMetalDynamicRHI::RHICreateTextureInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1508 · function

```
FRHITextureInitializer FMetalDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1508–1548

```
1510 Операция — MTL_SCOPED_AUTORELEASE_POOL
1511 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
1512 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
1513 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
1515 Объявляет — FMetalSurface* Texture = new FMetalSurface(*Device, FMetalTextureCreateDesc(*Device, CreateDesc));
1517 Если (CreateDesc.InitAction == ERHITextureInitAction::Default)
1519   Возвращает UE::RHICore::FBaseTextureInitializerImplementation(RHICmdList, Texture, [Texture = TRefCountPtr<FMetalSurface>(Texture)](FRHICommandListBase& RHICmdList) mutable { Texture->Initialize(RHICmdList); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); } )
1528 Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
1530   Вызывает check(CreateDesc.BulkData)
1532   Объявляет — UE::RHICore::FDefaultLayoutTextureInitializer Initializer = CreateWritableTextureInitializer(RHICmdList, Texture, CreateDesc);
1533   Вызывает check(CreateDesc.BulkData->GetResourceBulkDataSize() <= Initializer.GetWritableSize())
1535   Вызывает FMemory::Memcpy(Initializer.GetWritableData(), CreateDesc.BulkData->GetResourceBulkData(), CreateDesc.BulkData->GetResourceBulkDataSize())
1537   Вызывает CreateDesc.BulkData->Discard()
1539   Возвращает MoveTemp(Initializer)
1542 Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
1544   Возвращает CreateWritableTextureInitializer(RHICmdList, Texture, CreateDesc)
1547 Возвращает UE::RHICore::HandleUnknownTextureInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1169340"></a>

## FMetalDynamicRHI::RHICreateTextureInitializer::__anon0b575cfd0902

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1521 · function

```
FMetalDynamicRHI::RHICreateTextureInitializer::__anon0b575cfd0902(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1521–1524

```
1520 Захват лямбды — [Texture = TRefCountPtr<FMetalSurface>(Texture)]
1522 Вызывает Texture->Initialize(RHICmdList)
1523 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1169341"></a>

## FMetalDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1550 · function

```
FTextureRHIRef FMetalDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 1550–1554

```
1552 Вызывает UE_LOGF(LogMetal, Fatal, "RHIAsyncCreateTexture2D is not supported")
1553 Возвращает FTextureRHIRef()
```

<a id="sym-1169342"></a>

## FMetalDynamicRHI::RHILockTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1556 · function

```
FRHILockTextureResult FMetalDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1556–1569

```
1558 Операция — MTL_SCOPED_AUTORELEASE_POOL
1560 Объявляет — FMetalSurface* Texture = ResourceCast(Arguments.Texture);
1561 Объявляет — const uint32 ResourceIndex = UE::RHICore::GetLockArrayIndex(Texture->GetDesc(), Arguments);
1563 Если (Texture->GetDesc().Dimension == ETextureDimension::Texture2D)
1565   Возвращает Texture->AsyncLock(RHICmdList, Arguments)
1568 Возвращает Texture->Lock(Arguments, false)
```

<a id="sym-1169343"></a>

## FMetalDynamicRHI::RHIUnlockTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1571 · function

```
void FMetalDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1571–1578

```
1573 Операция — MTL_SCOPED_AUTORELEASE_POOL
1575 Объявляет — FMetalSurface* Texture = ResourceCast(Arguments.Texture);
1577 Вызывает Texture->Unlock(Arguments)
```

<a id="sym-1169344"></a>

## InternalExpandR8ToStandardRGBA

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1581 · function

```
void InternalExpandR8ToStandardRGBA(uint32 * pDest,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 & InOutSourcePitch,const uint8 * pSrc)
```

AST · строки 1581–1596

```
1584 Объявляет — const uint32 ExpandedPitch = UpdateRegion.Width * sizeof(uint32);
1586 Цикл — for(uint y = 0; y < UpdateRegion.Height; y++)
1588   Цикл — for(uint x = 0; x < UpdateRegion.Width; x++)
1590     Объявляет — uint8 Value = pSrc[(y * InOutSourcePitch) + x];
1591     Записывает в *(pDest++) значение (Value | (Value << 8) | (Value << 16) | (Value << 24))
1595 Записывает в InOutSourcePitch значение ExpandedPitch
```

<a id="sym-1169345"></a>

## InternalExpandR8ToStandardRGBA3D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1598 · function

```
void InternalExpandR8ToStandardRGBA3D(uint32 * pDest,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 & InOutSourcePitch,uint32 & InOutSourceDepthPitch,const uint8 * pSrc)
```

AST · строки 1598–1619

```
1601 Объявляет — const uint32 ExpandedPitch = UpdateRegion.Width * sizeof(uint32);
1603 Цикл — for(uint z = 0; z < UpdateRegion.Depth; z++)
1605   Объявляет — uint32_t DepthOffset = z * InOutSourceDepthPitch;
1607   Цикл — for(uint y = 0; y < UpdateRegion.Height; y++)
1609     Цикл — for(uint x = 0; x < UpdateRegion.Width; x++)
1611       Объявляет — uint8 Value = pSrc[(y * InOutSourcePitch) + DepthOffset + x];
1612       Записывает в *(pDest++) значение (Value | (Value << 8) | (Value << 16) | (Value << 24))
1617 Записывает в InOutSourceDepthPitch значение UpdateRegion.Width * UpdateRegion.Height * sizeof(uint32)
1618 Записывает в InOutSourcePitch значение ExpandedPitch
```

<a id="sym-1169346"></a>

## Internal_CreateBufferAndCopyTexture2DUpdateRegionData

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1622 · function

```
FMetalBufferPtr Internal_CreateBufferAndCopyTexture2DUpdateRegionData(FMetalDevice & Device,FRHITexture * TextureRHI,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 & InOutSourcePitch,const uint8 * SourceData)
```

AST с фрагментами · строки 1622–1682

```
1624 Объявляет — const EPixelFormat PixelFormat = TextureRHI->GetFormat();
1625 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat];
1627 Вызывает check(UpdateRegion.Width % FormatInfo.BlockSizeX == 0)
1628 Вызывает check(UpdateRegion.Height % FormatInfo.BlockSizeY == 0)
1629 Вызывает check(UpdateRegion.DestX % FormatInfo.BlockSizeX == 0)
1630 Вызывает check(UpdateRegion.DestY % FormatInfo.BlockSizeY == 0)
1631 Вызывает check(UpdateRegion.SrcX % FormatInfo.BlockSizeX == 0)
1632 Вызывает check(UpdateRegion.SrcY % FormatInfo.BlockSizeY == 0)
1634 Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
1635 Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
1636 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
1637 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
1639 Объявляет — const uint8* OffsetSourceData = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + InOutSourcePitch * SrcYInBlocks;
1640 Объявляет — uint32 UpdatePitch = InOutSourcePitch;
1642 Объявляет — FMetalBufferPtr OutBuffer;
1644 Объявляет — FMetalSurface* Texture = ResourceCast(TextureRHI);
1646 Ветка препроцессора — #if PLATFORM_MAC
1648   Если ( PixelFormat == PF_G8 && EnumHasAnyFlags(Texture->GetFlags(), TexCreate_SRGB) && Texture->Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
1652     Объявляет — const uint32 ExpandedBufferSize = UpdateRegion.Height * UpdateRegion.Width * sizeof(uint32);
1653     Записывает в OutBuffer значение Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, ExpandedBufferSize, BUF_Static, MTL::StorageModeShared))
1654     Вызывает InternalExpandR8ToStandardRGBA((uint32*)OutBuffer->Contents(), UpdateRegion, InOutSourcePitch, OffsetSourceData)
1656   Фрагмент с неоднозначным синтаксисом — else
1659 Объявляет — const uint32 SourcePitch = InOutSourcePitch;
1660 Объявляет — const uint32 StagingPitch = static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes;
1662 Объявляет — const uint32 BufferSize = HeightInBlocks * StagingPitch;
1664 Вызывает check(BufferSize >= StagingPitch*HeightInBlocks)
1665 Записывает в OutBuffer значение Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, BufferSize, BUF_Static, MTL::StorageModeShared))
1667 Объявляет — uint8* pDestRow = (uint8*)OutBuffer->Contents();
1668 Объявляет — const uint8* pSourceRow = OffsetSourceData;
1671 Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
1673   Вызывает FMemory::Memcpy(pDestRow, pSourceRow, StagingPitch)
1674   Обновляет pSourceRow операцией += с SourcePitch
1675   Обновляет pDestRow операцией += с StagingPitch
1678 Записывает в InOutSourcePitch значение StagingPitch
1681 Возвращает OutBuffer
```

<a id="sym-1169347"></a>

## InternalUpdateTexture2D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1684 · function

```
void InternalUpdateTexture2D(FMetalRHICommandContext & Context,FRHITexture * TextureRHI,uint32 MipIndex,FUpdateTextureRegion2D const & UpdateRegion,uint32 SourcePitch,FMetalBufferPtr Buffer)
```

AST · строки 1684–1712

```
1686 Объявляет — FMetalSurface* Texture = ResourceCast(TextureRHI);
1687 Объявляет — MTLTexturePtr Tex = Texture->Texture;
1689 Объявляет — MTL::Region Region = MTL::Region(UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.Width, UpdateRegion.Height);
1691 Если (Tex->storageMode() == MTL::StorageModePrivate)
1693   Операция — MTL_SCOPED_AUTORELEASE_POOL
1695   Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[TextureRHI->GetFormat()];
1696   Объявляет — const uint32 NumRows = FMath::DivideAndRoundUp(UpdateRegion.Height, (uint32)FormatInfo.BlockSizeY);
1697   Объявляет — uint32 BytesPerImage = SourcePitch * NumRows;
1699   Объявляет — MTL::BlitOption Options = MTL::BlitOptionNone;
1700   Ветка препроцессора — #if !PLATFORM_MAC
1701     Если (Tex->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && Tex->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
1703       Записывает в Options значение MTL::BlitOptionRowLinearPVRTC
1706   Вызывает Context.CopyFromBufferToTexture(Buffer, 0, SourcePitch, BytesPerImage, Region.size, Tex.get(), 0, MipIndex, Region.origin, Options)
1708 Иначе
1710   Вызывает Tex->replaceRegion(Region, MipIndex, 0, Buffer->Contents(), SourcePitch, 0)
```

<a id="sym-1169348"></a>

## FMetalDynamicRHI::RHIUpdateTexture2D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1714 · function

```
void FMetalDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 1714–1727

```
1716 Операция — MTL_SCOPED_AUTORELEASE_POOL
1718 Объявляет — FMetalBufferPtr Buffer = Internal_CreateBufferAndCopyTexture2DUpdateRegionData(*Device, TextureRHI, UpdateRegion, SourcePitch, SourceData);
1720 Вызывает RHICmdList.EnqueueLambda([TextureRHI, MipIndex, UpdateRegion, SourcePitch, Buffer, InDevice=Device](FRHICommandListBase& InRHICmdList) mutable { InternalUpdateTexture2D(FMetalRHICommandContext::Get(InRHICmdList), TextureRHI, MipIndex, UpdateRegion, SourcePitch, Buffer); FMetalDynamicRHI::Get().DeferredDelete(Buffer); })
1726 Вызывает INC_DWORD_STAT_BY(STAT_MetalTextureMemUpdate, UpdateRegion.Height*SourcePitch)
```

<a id="sym-1169349"></a>

## FMetalDynamicRHI::RHIUpdateTexture2D::__anon0b575cfd0a02

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1721 · function

```
FMetalDynamicRHI::RHIUpdateTexture2D::__anon0b575cfd0a02(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 1721–1724

```
1720 Захват лямбды — [TextureRHI, MipIndex, UpdateRegion, SourcePitch, Buffer, InDevice=Device]
1722 Вызывает InternalUpdateTexture2D(FMetalRHICommandContext::Get(InRHICmdList), TextureRHI, MipIndex, UpdateRegion, SourcePitch, Buffer)
1723 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1169350"></a>

## Internal_CreateBufferAndCopyTexture3DUpdateRegionData

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1729 · function

```
FMetalBufferPtr Internal_CreateBufferAndCopyTexture3DUpdateRegionData(FMetalDevice & Device,FRHITexture * TextureRHI,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 & SourceRowPitch,uint32 & SourceDepthPitch,const uint8 * SourceData)
```

AST с фрагментами · строки 1729–1787

```
1731 Объявляет — FMetalSurface* Texture = ResourceCast(TextureRHI);
1733 Объявляет — const EPixelFormat PixelFormat = TextureRHI->GetFormat();
1734 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat];
1736 Объявляет — FMetalBufferPtr OutBuffer;
1738 Ветка препроцессора — #if PLATFORM_MAC
1740   Если (PixelFormat == PF_G8 && EnumHasAnyFlags(Texture->GetFlags(), TexCreate_SRGB) && Texture->Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
1744     Объявляет — const uint32 ExpandedBufferSize = UpdateRegion.Height * UpdateRegion.Width * UpdateRegion.Depth * sizeof(uint32);
1746     Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
1747     Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
1748     Объявляет — const uint32 SrcZInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcZ, FormatInfo.BlockSizeZ);
1750     Объявляет — const uint8* OffsetSourceData = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + SourceRowPitch * SrcYInBlocks + SourceDepthPitch * SrcZInBlocks;
1754     Записывает в OutBuffer значение Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, ExpandedBufferSize, BUF_Static, MTL::StorageModeShared))
1755     Вызывает InternalExpandR8ToStandardRGBA3D((uint32*)OutBuffer->Contents(), UpdateRegion, SourceRowPitch, SourceDepthPitch, OffsetSourceData)
1757   Фрагмент с неоднозначным синтаксисом — else
1760 Объявляет — const uint32 BufferSize = SourceDepthPitch * UpdateRegion.Depth;
1761 Записывает в OutBuffer значение Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, BufferSize, BUF_Static, MTL::StorageModeShared))
1763 Объявляет — uint32 CopyPitch = FMath::DivideAndRoundUp(UpdateRegion.Width, (uint32)FormatInfo.BlockSizeX) * FormatInfo.BlockBytes;
1765 Вызывает check(FormatInfo.BlockSizeZ == 1)
1766 Вызывает check(CopyPitch <= SourceRowPitch)
1768 Объявляет — uint8_t* DestData = (uint8_t*)OutBuffer->Contents();
1769 Объявляет — const uint32 NumRows = FMath::DivideAndRoundUp(UpdateRegion.Height, (uint32)FormatInfo.BlockSizeY);
1772 Цикл — for (uint32 i = 0;i < UpdateRegion.Depth;++i)
1774   Объявляет — const uint8* pSourceRowData = SourceData + (SourceDepthPitch * i);
1775   Объявляет — uint8* pDestRowData = DestData + (SourceDepthPitch * i);
1777   Цикл — for (uint32 j = 0;j < NumRows;++j)
1779     Вызывает FMemory::Memcpy(pDestRowData, pSourceRowData, CopyPitch)
1780     Обновляет pSourceRowData операцией += с SourceRowPitch
1781     Обновляет pDestRowData операцией += с SourceRowPitch
1786 Возвращает OutBuffer
```

<a id="sym-1169351"></a>

## InternalUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1790 · function

```
void InternalUpdateTexture3D(FMetalRHICommandContext & Context,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,FMetalBufferPtr Buffer)
```

AST · строки 1790–1816

```
1792 Объявляет — FMetalSurface* Texture = ResourceCast(TextureRHI);
1793 Объявляет — MTLTexturePtr Tex = Texture->Texture;
1795 Объявляет — MTL::Region Region = MTL::Region(UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.Width, UpdateRegion.Height, UpdateRegion.Depth);
1797 Если (Tex->storageMode() == MTL::StorageModePrivate)
1799   Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[TextureRHI->GetFormat()];
1800   Объявляет — const uint32 NumRows = FMath::DivideAndRoundUp(UpdateRegion.Height, (uint32)FormatInfo.BlockSizeY);
1801   Объявляет — const uint32 BytesPerImage = SourceRowPitch * NumRows;
1803   Объявляет — MTL::BlitOption Options = MTL::BlitOptionNone;
1804   Ветка препроцессора — #if !PLATFORM_MAC
1805     Если (Tex->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && Tex->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
1807       Записывает в Options значение MTL::BlitOptionRowLinearPVRTC
1810   Вызывает Context.CopyFromBufferToTexture(Buffer, 0, SourceRowPitch, BytesPerImage, Region.size, Tex.get(), 0, MipIndex, Region.origin, Options)
1812 Иначе
1814   Вызывает Tex->replaceRegion(Region, MipIndex, 0, (uint8*)Buffer->Contents(), SourceRowPitch, SourceDepthPitch)
```

<a id="sym-1169352"></a>

## FMetalDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1818 · function

```
FUpdateTexture3DData FMetalDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 1818–1828

```
1820 Объявляет — const int32 FormatSize = PixelFormatBlockBytes[Texture->GetFormat()];
1821 Объявляет — const int32 RowPitch = UpdateRegion.Width * FormatSize;
1822 Объявляет — const int32 DepthPitch = UpdateRegion.Width * UpdateRegion.Height * FormatSize;
1824 Объявляет — SIZE_T MemorySize = DepthPitch * UpdateRegion.Depth;
1825 Объявляет — uint8* Data = (uint8*)FMemory::Malloc(MemorySize);
1827 Возвращает FUpdateTexture3DData(Texture, MipIndex, UpdateRegion, RowPitch, DepthPitch, Data, MemorySize, GFrameNumberRenderThread)
```

<a id="sym-1169353"></a>

## FMetalDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1830 · function

```
void FMetalDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

AST · строки 1830–1837

```
1832 Вызывает check(IsInParallelRenderingThread())
1833 Вызывает check(GFrameNumberRenderThread == UpdateData.FrameNumber)
1834 Вызывает GDynamicRHI->RHIUpdateTexture3D(RHICmdList, UpdateData.Texture, UpdateData.MipIndex, UpdateData.UpdateRegion, UpdateData.RowPitch, UpdateData.DepthPitch, UpdateData.Data)
1835 Вызывает FMemory::Free(UpdateData.Data)
1836 Записывает в UpdateData.Data значение nullptr
```

<a id="sym-1169354"></a>

## FMetalDynamicRHI::RHIUpdateTexture3D

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1839 · function

```
void FMetalDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 1839–1852

```
1841 Операция — MTL_SCOPED_AUTORELEASE_POOL
1843 Объявляет — FMetalBufferPtr Buffer = Internal_CreateBufferAndCopyTexture3DUpdateRegionData(*Device, TextureRHI, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData);
1845 Вызывает RHICmdList.EnqueueLambda([TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, Buffer, InDevice=Device](FRHICommandListBase& InRHICmdList) mutable { InternalUpdateTexture3D(FMetalRHICommandContext::Get(InRHICmdList), TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, Buffer); FMetalDynamicRHI::Get().DeferredDelete(Buffer); })
1851 Вызывает INC_DWORD_STAT_BY(STAT_MetalTextureMemUpdate, UpdateRegion.Height * UpdateRegion.Width * SourceDepthPitch)
```

<a id="sym-1169355"></a>

## FMetalDynamicRHI::RHIUpdateTexture3D::__anon0b575cfd0b02

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1846 · function

```
FMetalDynamicRHI::RHIUpdateTexture3D::__anon0b575cfd0b02(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 1846–1849

```
1845 Захват лямбды — [TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, Buffer, InDevice=Device]
1847 Вызывает InternalUpdateTexture3D(FMetalRHICommandContext::Get(InRHICmdList), TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, Buffer)
1848 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1169356"></a>

## FMetalDynamicRHI::RHIBindDebugLabelName

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1858 · function

```
void FMetalDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,const TCHAR * Name)
```

AST · строки 1858–1877

```
1860 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
1861   Операция — MTL_SCOPED_AUTORELEASE_POOL
1863   Вызывает TextureRHI->SetName(Name)
1865   Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(TextureRHI);
1867   Объявляет — NS::String* LabelString = FStringToNSString(Name);
1868   Если (Surface->Texture)
1870     Вызывает Surface->Texture->setLabel(LabelString)
1872   Если (Surface->MSAATexture)
1874     Вызывает Surface->MSAATexture->setLabel(LabelString)
```

<a id="sym-1169357"></a>

## MetalRHICopyTexutre_IsTextureFormatCompatible

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1879 · function

```
bool MetalRHICopyTexutre_IsTextureFormatCompatible(EPixelFormat SrcFmt,EPixelFormat DstFmt)
```

AST · строки 1879–1890

```
1889 Возвращает ((SrcFmt == DstFmt) || (GPixelFormats[SrcFmt].BlockBytes == GPixelFormats[DstFmt].BlockBytes))
```

<a id="sym-1169358"></a>

## FMetalRHICommandContext::RHICopyTexture

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 1892 · function

```
void FMetalRHICommandContext::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 1892–2005

```
1894 Операция — MTL_SCOPED_AUTORELEASE_POOL
1895 Вызывает check(SourceTextureRHI)
1896 Вызывает check(DestTextureRHI)
1898 Объявляет — FMetalSurface* MetalSrcTexture = GetMetalSurfaceFromRHITexture(SourceTextureRHI);
1899 Объявляет — FMetalSurface* MetalDestTexture = GetMetalSurfaceFromRHITexture(DestTextureRHI);
1902 Вызывает StateCache.ConditionalUpdateBackBuffer(*MetalSrcTexture)
1903 Вызывает StateCache.ConditionalUpdateBackBuffer(*MetalDestTexture)
1905 Объявляет — const bool TextureFormatExactMatch = (SourceTextureRHI->GetFormat() == DestTextureRHI->GetFormat());
1906 Объявляет — const bool TextureFormatCompatible = MetalRHICopyTexutre_IsTextureFormatCompatible(SourceTextureRHI->GetFormat(), DestTextureRHI->GetFormat());
1908 Если (TextureFormatExactMatch || TextureFormatCompatible)
1910   Объявляет — const FIntVector Size = CopyInfo.Size == FIntVector::ZeroValue ? MetalSrcTexture->GetDesc().GetSize() >> CopyInfo.SourceMipIndex : CopyInfo.Size;
1912   Объявляет — MTLTexturePtr SrcTexture;
1914   Если (TextureFormatExactMatch)
1916     Объявляет — MTL::TextureUsage Usage = MetalSrcTexture->Texture->usage();
1917     Если (Usage & MTL::TextureUsagePixelFormatView)
1919       Объявляет — NS::Range Slices(0, MetalSrcTexture->Texture->arrayLength() * (MetalSrcTexture->GetDesc().IsTextureCube() ? 6 : 1));
1920       Если (MetalSrcTexture->Texture->pixelFormat() != MetalDestTexture->Texture->pixelFormat())
1922         Записывает в SrcTexture значение NS::TransferPtr(MetalSrcTexture->Texture->newTextureView(MetalDestTexture->Texture->pixelFormat(), MetalSrcTexture->Texture->textureType(), NS::Range(0, MetalSrcTexture->Texture->mipmapLevelCount()), Slices))
1925     Если (!SrcTexture)
1927       Записывает в SrcTexture значение MetalSrcTexture->Texture
1931   Цикл — for (uint32 SliceIndex = 0; SliceIndex < CopyInfo.NumSlices; ++SliceIndex)
1933     Объявляет — uint32 SourceSliceIndex = CopyInfo.SourceSliceIndex + SliceIndex;
1934     Объявляет — uint32 DestSliceIndex = CopyInfo.DestSliceIndex + SliceIndex;
1936     Цикл — for (uint32 MipIndex = 0; MipIndex < CopyInfo.NumMips; ++MipIndex)
1938       Объявляет — uint32 SourceMipIndex = CopyInfo.SourceMipIndex + MipIndex;
1939       Объявляет — uint32 DestMipIndex = CopyInfo.DestMipIndex + MipIndex;
1940       Объявляет — MTL::Size SourceSize(FMath::Max(Size.X >> MipIndex, 1), FMath::Max(Size.Y >> MipIndex, 1), FMath::Max(Size.Z >> MipIndex, 1));
1941       Объявляет — MTL::Size DestSize = SourceSize;
1943       Объявляет — MTL::Origin SourceOrigin(CopyInfo.SourcePosition.X >> MipIndex, CopyInfo.SourcePosition.Y >> MipIndex, CopyInfo.SourcePosition.Z >> MipIndex);
1944       Объявляет — MTL::Origin DestinationOrigin(CopyInfo.DestPosition.X >> MipIndex, CopyInfo.DestPosition.Y >> MipIndex, CopyInfo.DestPosition.Z >> MipIndex);
1946       Если (TextureFormatCompatible)
1948         Обновляет DestSize.width операцией *= с GPixelFormats[MetalDestTexture->GetDesc().Format].BlockSizeX
1949         Обновляет DestSize.height операцией *= с GPixelFormats[MetalDestTexture->GetDesc().Format].BlockSizeY
1953       Если (TextureFormatExactMatch && (SrcTexture->pixelFormat() == MetalDestTexture->Texture->pixelFormat()))
1955         Вызывает CopyFromTextureToTexture(SrcTexture.get(), SourceSliceIndex, SourceMipIndex, SourceOrigin,SourceSize, MetalDestTexture->Texture.get(), DestSliceIndex, DestMipIndex, DestinationOrigin)
1957       Иначе
1964         Объявляет — const bool BlockSizeMatch = (GPixelFormats[MetalSrcTexture->GetDesc().Format].BlockSizeX == GPixelFormats[MetalDestTexture->GetDesc().Format].BlockSizeX);
1965         Объявляет — const uint32 BytesPerPixel = (MetalSrcTexture->GetDesc().Format != PF_DepthStencil) ? GPixelFormats[MetalSrcTexture->GetDesc().Format].BlockBytes : 1;
1966         Объявляет — const uint32 Stride = BytesPerPixel * SourceSize.width;
1967         Ветка препроцессора — #if PLATFORM_MAC
1968           Объявляет — const uint32 Alignment = 1u;
1969           Ветка препроцессора — #else
1971             Объявляет — const uint32 Alignment = BlockSizeMatch ? 64u : 1u;
1973         Объявляет — const uint32 AlignedStride = ((Stride - 1) & ~(Alignment - 1)) + Alignment;
1974         Объявляет — const uint32 BytesPerImage = AlignedStride * SourceSize.height;
1975         Объявляет — const uint32 DataSize = BytesPerImage * SourceSize.depth;
1977         Объявляет — FMetalBufferPtr Buffer = Device.CreatePooledBuffer(FMetalPooledBufferArgs(&Device, DataSize, BUF_Dynamic, MTL::StorageModeShared));
1979         Вызывает check(Buffer)
1981         Объявляет — MTL::BlitOption Options = MTL::BlitOptionNone;
1982         Ветка препроцессора — #if !PLATFORM_MAC
1983           Если (MetalSrcTexture->Texture->pixelFormat() >= MTL::PixelFormatPVRTC_RGB_2BPP && MetalSrcTexture->Texture->pixelFormat() <= MTL::PixelFormatPVRTC_RGBA_4BPP_sRGB)
1985             Записывает в Options значение MTL::BlitOptionRowLinearPVRTC
1988         Вызывает CopyFromTextureToBuffer(MetalSrcTexture->Texture.get(), SourceSliceIndex, SourceMipIndex, SourceOrigin, SourceSize, Buffer, 0, AlignedStride, BytesPerImage, Options)
1989         Вызывает CopyFromBufferToTexture(Buffer, 0, Stride, BytesPerImage, DestSize, MetalDestTexture->Texture.get(), DestSliceIndex, DestMipIndex, DestinationOrigin, Options)
1991         Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
1996   Если (SrcTexture && (SrcTexture != MetalSrcTexture->Texture))
1998     Вызывает FMetalDynamicRHI::Get().DeferredDelete(SrcTexture)
2001 Иначе
2003   Вызывает UE_LOGF(LogMetal, Error, "RHICopyTexture Source (UnrealEngine %d: MTL %d) <-> Destination (UnrealEngine %d: MTL %d) texture format mismatch", (uint32)SourceTextureRHI->GetFormat(), (uint32)MetalSrcTexture->Texture->pixelFormat(), (uint32)DestTextureRHI->GetFormat(), (uint32)MetalDestTexture->Texture->pixelFormat())
```

<a id="sym-1169359"></a>

## FMetalRHICommandContext::RHICopyBufferRegion

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2007 · function

```
void FMetalRHICommandContext::RHICopyBufferRegion(FRHIBuffer * DstBufferRHI,uint64 DstOffset,FRHIBuffer * SrcBufferRHI,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 2007–2023

```
2009 Если (!DstBufferRHI || !SrcBufferRHI || DstBufferRHI == SrcBufferRHI || !NumBytes)
2011   Завершает вызов без значения
2014 Операция — MTL_SCOPED_AUTORELEASE_POOL
2016 Объявляет — FMetalRHIBuffer* DstBuffer = ResourceCast(DstBufferRHI);
2017 Объявляет — FMetalRHIBuffer* SrcBuffer = ResourceCast(SrcBufferRHI);
2019 Вызывает check(DstBuffer && SrcBuffer)
2020 Вызывает check(DstOffset + NumBytes <= DstBufferRHI->GetSize() && SrcOffset + NumBytes <= SrcBufferRHI->GetSize())
2022 Вызывает CopyFromBufferToBuffer(SrcBuffer->GetCurrentBuffer(), SrcOffset, DstBuffer->GetCurrentBuffer(), DstOffset, NumBytes)
```

<a id="sym-1169360"></a>

## FMetalTextureReference::FMetalTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2028 · function

```
FMetalTextureReference::FMetalTextureReference(FRHITexture * InReferencedTexture)
```

AST · строки 2028–2031

```
2029 Инициализирует — : FRHITextureReference(InReferencedTexture)
2030 Пустое тело функции.
```

<a id="sym-1169361"></a>

## FMetalTextureReference::FMetalTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2034 · function

```
FMetalTextureReference::FMetalTextureReference(FRHITexture * InReferencedTexture,FMetalShaderResourceView * InBindlessView)
```

AST · строки 2034–2038

```
2035 Инициализирует — : FRHITextureReference(InReferencedTexture, InBindlessView->GetBindlessHandle()) , BindlessView(InBindlessView)
2037 Пустое тело функции.
```

<a id="sym-1169362"></a>

## FMetalDynamicRHI::RHICreateTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2050 · function

```
FTextureReferenceRHIRef FMetalDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

AST · строки 2050–2074

```
2052 Объявляет — FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture();
2054 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
2055   Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device->GetBindlessDescriptorManager();
2056   Вызывает check(BindlessDescriptorManager)
2058   Если (IsMetalBindlessEnabled())
2061     Если (ReferencedTexture && ReferencedTexture->GetDefaultBindlessHandle().IsValid())
2063       Объявляет — FShaderResourceViewRHIRef BindlessView = RHICmdList.CreateShaderResourceView( ReferencedTexture, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(ReferencedTexture) .SetMipRange(0, 1));
2068       Возвращает new FMetalTextureReference(ReferencedTexture, ResourceCast(BindlessView.GetReference()))
2073 Возвращает new FMetalTextureReference(ReferencedTexture)
```

<a id="sym-1169363"></a>

## FMetalDynamicRHI::RHIUpdateTextureReference

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2076 · function

```
void FMetalDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * InNewTexture)
```

AST · строки 2076–2102

```
2078 Объявляет — FRHITexture* NewTexture = InNewTexture ? InNewTexture : FRHITextureReference::GetDefaultTexture();
2080 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
2081   Если (TextureRef && TextureRef->IsBindless())
2083     Вызывает RHICmdList.EnqueueLambda(TEXT("FMetalDynamicRHI::RHIUpdateTextureReference"), [NewTexture, TextureRef, InNewTexture, InDevice=Device](FRHICommandListBase& ExecutingCmdList) { FMetalTextureReference* MetalTextureReference = ResourceCast(TextureRef); FMetalShaderResourceView* MetalTextureRefSRV = MetalTextureReference->BindlessView; FRHIDescriptorHandle DestHandle = MetalTextureRefSRV->GetBindlessHandle(); if(DestHandle.IsValid()) { FMetalSurface* NewSurface = GetMetalSurfaceFromRHITexture(NewTexture); MetalTextureRefSRV->SurfaceOverride = NewSurface; FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); MetalTextureRefSRV->UpdateView(&Context, false); } })
2101 Вызывает FDynamicRHI::RHIUpdateTextureReference(RHICmdList, TextureRef, NewTexture)
```

<a id="sym-1169364"></a>

## FMetalDynamicRHI::RHIUpdateTextureReference::__anon0b575cfd0c02

Source/Runtime/Apple/MetalRHI/Private/MetalTexture.cpp, строка 2084 · function

```
FMetalDynamicRHI::RHIUpdateTextureReference::__anon0b575cfd0c02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 2084–2097

```
2083 Захват лямбды — [NewTexture, TextureRef, InNewTexture, InDevice=Device]
2085 Объявляет — FMetalTextureReference* MetalTextureReference = ResourceCast(TextureRef);
2086 Объявляет — FMetalShaderResourceView* MetalTextureRefSRV = MetalTextureReference->BindlessView;
2088 Объявляет — FRHIDescriptorHandle DestHandle = MetalTextureRefSRV->GetBindlessHandle();
2089 Если (DestHandle.IsValid())
2091   Объявляет — FMetalSurface* NewSurface = GetMetalSurfaceFromRHITexture(NewTexture);
2093   Записывает в MetalTextureRefSRV->SurfaceOverride значение NewSurface
2094   Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
2095   Вызывает MetalTextureRefSRV->UpdateView(&Context, false)
```

<a id="sym-1169365"></a>

## FMetalTransitionData::FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 20 · function

```
FMetalTransitionData::FMetalTransitionData(ERHIPipeline InSrcPipelines,ERHIPipeline InDstPipelines,ERHITransitionCreateFlags InCreateFlags,TArrayView<const FRHITransitionInfo> InInfos)
```

AST · строки 20–32

```
25 Записывает в SrcPipelines значение InSrcPipelines
26 Записывает в DstPipelines значение InDstPipelines
27 Записывает в CreateFlags значение InCreateFlags
29 Записывает в bCrossPipeline значение (SrcPipelines != DstPipelines)
31 Вызывает Infos.Append(InInfos.GetData(), InInfos.Num())
```

<a id="sym-1169366"></a>

## FMetalTransitionData::BeginResourceTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 34 · function

```
void FMetalTransitionData::BeginResourceTransitions() const
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1169367"></a>

## FMetalTransitionData::EndResourceTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 38 · function

```
void FMetalTransitionData::EndResourceTransitions(FMetalCommandEncoder & CurrentEncoder,bool & UAVBarrier) const
```

AST · строки 38–120

```
40 Вызывает check(SrcPipelines == DstPipelines)
42 Перебор — for (const auto& Info : Infos)
44   Если (nullptr == Info.Resource)
46     Переходит к следующей итерации — continue;
49   Если (Info.AccessAfter == ERHIAccess::Discard)
52     Переходит к следующей итерации — continue;
55   Вызывает checkf(Info.AccessAfter != ERHIAccess::Unknown, TEXT("Transitioning a resource to an unknown state is not allowed."))
57   Записывает в UAVBarrier значение UAVBarrier || EnumHasAnyFlags(Info.AccessBefore, ERHIAccess::UAVMask) || EnumHasAnyFlags(Info.AccessAfter, ERHIAccess::UAVMask)
59   Выбор ветви — switch (Info.Type)
61     Ветка FRHITransitionInfo::EType::UAV
63       Объявляет — FMetalUnorderedAccessView* UAV = ResourceCast(Info.UAV);
65       Если (UAV->IsTexture())
67         Объявляет — FMetalSurface* Surface = ResourceCast(UAV->GetTexture());
68         Если (Surface->Texture)
70           Вызывает CurrentEncoder.TransitionResources(Surface->Texture.get())
71           Если (Surface->MSAATexture)
73             Вызывает CurrentEncoder.TransitionResources(Surface->MSAATexture.get())
77       Иначе
79         Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(UAV->GetBuffer());
80         Вызывает CurrentEncoder.TransitionResources(Buffer->GetCurrentBuffer()->GetMTLBuffer())
82       Выходит из ближайшего цикла или switch — break;
84     Ветка FRHITransitionInfo::EType::Buffer
86       Объявляет — auto Resource = ResourceCast(Info.Buffer);
87       Если (Resource->GetCurrentBufferOrNull())
89         Вызывает CurrentEncoder.TransitionResources(Resource->GetCurrentBuffer()->GetMTLBuffer())
92       Выходит из ближайшего цикла или switch — break;
94     Ветка FRHITransitionInfo::EType::Texture
96       Объявляет — FMetalSurface* Surface = GetMetalSurfaceFromRHITexture(Info.Texture);
98       Если ((Surface != nullptr) && Surface->Texture)
100         Вызывает CurrentEncoder.TransitionResources(Surface->Texture.get())
101         Если (Surface->MSAATexture)
103           Вызывает CurrentEncoder.TransitionResources(Surface->MSAATexture.get())
106       Выходит из ближайшего цикла или switch — break;
108     Ветка FRHITransitionInfo::EType::BVH
111       Выходит из ближайшего цикла или switch — break;
113     Ветка default
115       Вызывает checkNoEntry()
116       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169368"></a>

## FMetalRHICommandContext::RHIBeginTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 122 · function

```
void FMetalRHICommandContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 122–128

```
124 Перебор — for (auto Transition : Transitions)
126   Вызывает Transition->GetPrivateData<FMetalTransitionData>()->BeginResourceTransitions()
```

<a id="sym-1169369"></a>

## FMetalRHICommandContext::RHIEndTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 130 · function

```
void FMetalRHICommandContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 130–143

```
132 Объявляет — bool UAVBarrier = false;
134 Перебор — for (auto Transition : Transitions)
136   Вызывает Transition->GetPrivateData<FMetalTransitionData>()->EndResourceTransitions(CurrentEncoder, UAVBarrier)
139 Если (UAVBarrier)
141   Вызывает InsertComputeMemoryBarrier()
```

<a id="sym-1169370"></a>

## FMetalRHICommandContext::InsertComputeMemoryBarrier

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.cpp, строка 145 · function

```
void FMetalRHICommandContext::InsertComputeMemoryBarrier()
```

AST · строки 145–151

```
147 Если (CurrentEncoder.IsComputeCommandEncoderActive())
149   Вызывает CurrentEncoder.GetComputeCommandEncoder()->memoryBarrier(MTL::BarrierScopeBuffers | MTL::BarrierScopeTextures)
```

<a id="sym-1169371"></a>

## FMetalTransitionData::FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 28 · prototype

```
FMetalTransitionData::FMetalTransitionData(ERHIPipeline InSrcPipelines,ERHIPipeline InDstPipelines,ERHITransitionCreateFlags InCreateFlags,TArrayView<const FRHITransitionInfo> InInfos)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169365)

<a id="sym-1169372"></a>

## FMetalTransitionData::~FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 34 · prototype

```
FMetalTransitionData::~FMetalTransitionData()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1169373"></a>

## FMetalTransitionData::FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 37 · prototype

```
FMetalTransitionData::FMetalTransitionData()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169374"></a>

## FMetalTransitionData::FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 38 · prototype

```
FMetalTransitionData::FMetalTransitionData(const FMetalTransitionData &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169375"></a>

## FMetalTransitionData::FMetalTransitionData

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 39 · prototype

```
FMetalTransitionData::FMetalTransitionData(const FMetalTransitionData &&)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169376"></a>

## FMetalTransitionData::BeginResourceTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 42 · prototype

```
void FMetalTransitionData::BeginResourceTransitions() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169366)

Комментарий исходника

```
Begin resource transitions.
```

<a id="sym-1169377"></a>

## FMetalTransitionData::EndResourceTransitions

Source/Runtime/Apple/MetalRHI/Private/MetalTransitionData.h, строка 45 · prototype

```
void FMetalTransitionData::EndResourceTransitions(FMetalCommandEncoder & CurrentEncoder,bool & UAVBarrier) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169367)

Комментарий исходника

```
End resource transitions.
```

<a id="sym-1169378"></a>

## FMetalViewableResource::UpdateLinkedViews

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 22 · function

```
void FMetalViewableResource::UpdateLinkedViews(FMetalRHICommandContext * Context)
```

AST · строки 22–28

```
24 Цикл — for (FMetalResourceViewBase* View = LinkedViews; View; View = View->Next())
26   Вызывает View->UpdateView(Context, false)
```

<a id="sym-1169379"></a>

## FMetalResourceViewBase::~FMetalResourceViewBase

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 31 · function

```
FMetalResourceViewBase::~FMetalResourceViewBase()
```

AST · строки 31–35

```
33 Вызывает Invalidate()
34 Вызывает Unlink()
```

<a id="sym-1169380"></a>

## FMetalResourceViewBase::Invalidate

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 37 · function

```
void FMetalResourceViewBase::Invalidate()
```

AST · строки 37–70

```
39 Если (bOwnsResource)
42   Выбор ветви — switch (GetMetalType())
44     Ветка EMetalType::TextureView
45       Вызывает FMetalDynamicRHI::Get().DeferredDelete(Storage.Get<MTLTexturePtr>())
46       Выходит из ближайшего цикла или switch — break;
48     Ветка EMetalType::BufferView
49       Вызывает FMetalDynamicRHI::Get().DeferredDelete(Storage.Get<FBufferView>().Buffer)
50       Выходит из ближайшего цикла или switch — break;
52     Ветка EMetalType::TextureBufferBacked
53       Объявляет — FTextureBufferBacked & View = Storage.Get<FTextureBufferBacked>();
55       Если (View.bIsBuffer)
57         Вызывает FMetalDynamicRHI::Get().DeferredDelete(View.Texture)
59       Иначе
61         Вызывает FMetalDynamicRHI::Get().DeferredDelete(View.Buffer)
62         Вызывает FMetalDynamicRHI::Get().DeferredDelete(View.Texture)
64       Выходит из ближайшего цикла или switch — break;
68 Вызывает Storage.Emplace<FEmptyVariantState>()
69 Записывает в bOwnsResource значение true
```

<a id="sym-1169381"></a>

## FMetalResourceViewBase::InitAsTextureView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 72 · function

```
void FMetalResourceViewBase::InitAsTextureView(MTLTexturePtr Texture)
```

AST · строки 72–76

```
74 Вызывает check(GetMetalType() == EMetalType::Null)
75 Вызывает Storage.Emplace<MTLTexturePtr>(Texture)
```

<a id="sym-1169382"></a>

## FMetalResourceViewBase::InitAsBufferView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 78 · function

```
void FMetalResourceViewBase::InitAsBufferView(FMetalBufferPtr Buffer,uint32 Offset,uint32 Size)
```

AST · строки 78–83

```
80 Вызывает check(GetMetalType() == EMetalType::Null)
81 Вызывает Storage.Emplace<FBufferView>(Buffer, Offset, Size)
82 Записывает в bOwnsResource значение false
```

<a id="sym-1169383"></a>

## FMetalResourceViewBase::InitAsTextureBufferBacked

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 85 · function

```
void FMetalResourceViewBase::InitAsTextureBufferBacked(MTLTexturePtr Texture,FMetalBufferPtr Buffer,uint32 Offset,uint32 Size,EPixelFormat Format,bool bIsBuffer)
```

AST · строки 85–89

```
87 Вызывает check(GetMetalType() == EMetalType::Null)
88 Вызывает Storage.Emplace<FTextureBufferBacked>(Texture, Buffer, Offset, Size, Format, bIsBuffer)
```

<a id="sym-1169384"></a>

## FMetalResourceViewBase::InitAsAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 92 · function

```
void FMetalResourceViewBase::InitAsAccelerationStructure(FMetalAccelerationStructure * AccelerationStructure)
```

AST · строки 92–96

```
94 Вызывает check(GetMetalType() == EMetalType::Null)
95 Вызывает Storage.Emplace<FMetalAccelerationStructure*>(AccelerationStructure)
```

<a id="sym-1169385"></a>

## FMetalShaderResourceView::FMetalShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 99 · function

```
FMetalShaderResourceView::FMetalShaderResourceView(FMetalDevice & InDevice,FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 99–123

```
100 Инициализирует — : FRHIShaderResourceView(InResource, InViewDesc), FMetalResourceViewBase(InDevice)
103 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
104   Если (IsMetalBindlessEnabled())
106     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
107     Вызывает check(BindlessDescriptorManager)
109     Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::TextureSRV)
112   Записывает в SurfaceOverride значение nullptr
115 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase& InCmdList) { LinkHead(GetBaseResource()->LinkedViews); FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(InCmdList); UpdateView(&Context, true); })
122 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1169386"></a>

## FMetalShaderResourceView::FMetalShaderResourceView::__anon3bad1f380102

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 116 · function

```
FMetalShaderResourceView::FMetalShaderResourceView::__anon3bad1f380102(FRHICommandListBase& InCmdList)
```

Лямбда AST · строки 116–120

```
115 Захват лямбды — [this]
117 Вызывает LinkHead(GetBaseResource()->LinkedViews)
118 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(InCmdList);
119 Вызывает UpdateView(&Context, true)
```

<a id="sym-1169387"></a>

## FMetalShaderResourceView::~FMetalShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 125 · function

```
FMetalShaderResourceView::~FMetalShaderResourceView()
```

AST · строки 125–136

```
127 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
128   Если (IsMetalBindlessEnabled())
130     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
131     Вызывает check(BindlessDescriptorManager)
133     Вызывает BindlessDescriptorManager->FreeDescriptor(BindlessHandle)
```

<a id="sym-1169388"></a>

## FMetalShaderResourceView::GetBaseResource

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 138 · function

```
FMetalViewableResource * FMetalShaderResourceView::GetBaseResource() const
```

AST · строки 138–143

```
140 Возвращает IsBuffer() ? static_cast<FMetalViewableResource*>(ResourceCast(GetBuffer())) : static_cast<FMetalViewableResource*>(ResourceCast(GetTexture()))
```

<a id="sym-1169389"></a>

## UAVDimensionToMetalTextureType

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 145 · function

```
MTL::TextureType UAVDimensionToMetalTextureType(FRHIViewDesc::EDimension Dimension)
```

AST · строки 145–162

```
147 Выбор ветви — switch (Dimension)
149   Ветка FRHIViewDesc::EDimension::Texture2D
150     Возвращает MTL::TextureType2D
151   Ветка FRHIViewDesc::EDimension::Texture2DArray
152   Ветка FRHIViewDesc::EDimension::TextureCube
153   Ветка FRHIViewDesc::EDimension::TextureCubeArray
154     Возвращает MTL::TextureType2DArray
155   Ветка FRHIViewDesc::EDimension::Texture3D
156     Возвращает MTL::TextureType3D
157   Ветка default
158     Вызывает checkNoEntry()
161 Возвращает MTL::TextureType2D
```

<a id="sym-1169390"></a>

## SRVDimensionToMetalTextureType

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 164 · function

```
MTL::TextureType SRVDimensionToMetalTextureType(FMetalDevice & Device,FRHIViewDesc::EDimension Dimension)
```

AST · строки 164–190

```
166 Выбор ветви — switch (Dimension)
168   Ветка FRHIViewDesc::EDimension::Texture2D
169     Возвращает MTL::TextureType2D
170   Ветка FRHIViewDesc::EDimension::Texture2DArray
171     Возвращает MTL::TextureType2DArray
172   Ветка FRHIViewDesc::EDimension::TextureCube
173     Возвращает MTL::TextureTypeCube
174   Ветка FRHIViewDesc::EDimension::TextureCubeArray
175     Если (Device.SupportsFeature(EMetalFeaturesCubemapArrays))
177       Возвращает MTL::TextureTypeCubeArray
179     Иначе
181       Возвращает MTL::TextureType2DArray
183   Ветка FRHIViewDesc::EDimension::Texture3D
184     Возвращает MTL::TextureType3D
185   Ветка default
186     Вызывает checkNoEntry()
189 Возвращает MTL::TextureType2D
```

<a id="sym-1169391"></a>

## FMetalShaderResourceView::UpdateView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 192 · function

```
void FMetalShaderResourceView::UpdateView(FMetalRHICommandContext * Context,const bool bConstructing)
```

AST с фрагментами · строки 192–355

```
194 Операция — MTL_SCOPED_AUTORELEASE_POOL
196 Вызывает Invalidate()
198 Если (IsBuffer())
200   Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(GetBuffer());
201   Объявляет — auto const Info = ViewDesc.Buffer.SRV.GetViewInfo(Buffer);
203   Если (Info.bNullView)
205     Завершает вызов без значения
208   Выбор ветви — switch (Info.BufferType)
210     Ветка FRHIViewDesc::EBufferType::Typed
212       Объявляет — MTL::PixelFormat Format = (MTL::PixelFormat)GMetalBufferFormats[Info.Format].LinearTextureFormat;
213       Объявляет — NS::UInteger Options = ((NS::UInteger)Buffer->Mode) << MTL::ResourceStorageModeShift;
215       Объявляет — const uint32 MinimumByteAlignment = Device.GetDevice()->minimumLinearTextureAlignmentForPixelFormat(Format);
216       Объявляет — const uint32 MinimumElementAlignment = MinimumByteAlignment / Info.StrideInBytes;
217       Объявляет — uint32 NumElements = Align(Info.NumElements, MinimumElementAlignment);
218       Объявляет — uint32 SizeInBytes = NumElements * Info.StrideInBytes;
220       Объявляет — MTL::TextureDescriptor* Desc = MTL::TextureDescriptor::textureBufferDescriptor( Format , NumElements , MTL::ResourceOptions(Options) , MTL::TextureUsageShaderRead );
227       Вызывает Desc->setAllowGPUOptimizedContents(false)
229       Объявляет — FMetalBufferPtr TransferBuffer = Buffer->GetCurrentBuffer();
230       Объявляет — MTLTexturePtr View = NS::TransferPtr(TransferBuffer->GetMTLBuffer()->newTexture(Desc, Info.OffsetInBytes+TransferBuffer->GetOffset(), SizeInBytes));
232       Вызывает InitAsTextureView(View)
233       Выходит из ближайшего цикла или switch — break;
235     Ветка FRHIViewDesc::EBufferType::Raw
236     Ветка FRHIViewDesc::EBufferType::Structured
238       Вызывает InitAsBufferView(Buffer->GetCurrentBuffer(), Info.OffsetInBytes, Info.SizeInBytes)
239       Выходит из ближайшего цикла или switch — break;
241     Ветка препроцессора — #if METAL_RHI_RAYTRACING
242       Ветка FRHIViewDesc::EBufferType::AccelerationStructure
244         Вызывает check(Info.OffsetInBytes == 0)
245         Вызывает InitAsAccelerationStructure(Buffer->AccelerationStructure)
246         Выходит из ближайшего цикла или switch — break;
250     Ветка default
251       Вызывает checkNoEntry()
252       Выходит из ближайшего цикла или switch — break;
255 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
256   Объявляет — else if (SurfaceOverride != nullptr)
258   Объявляет — MTLTexturePtr View = SurfaceOverride->Texture;
259   Вызывает InitAsTextureView(View)
260   Записывает в bOwnsResource значение false
263 Операция — else { FMetalSurface* Texture = ResourceCast(GetTexture())
266 Объявляет — auto const Info = ViewDesc.Texture.SRV.GetViewInfo(Texture);
268 Ветка препроцессора — #if PLATFORM_IOS
270   Вызывает check(Texture->Texture->storageMode() != MTL::StorageModeMemoryless)
273 Объявляет — MTL::PixelFormat MetalFormat = UEToMetalFormat(Device, Info.Format, Info.bSRGB);
274 Объявляет — MTL::TextureType TextureType = Texture->Texture->textureType();
276 Если (EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_SRGB) && !Info.bSRGB)
278   Ветка препроцессора — #if PLATFORM_MAC
280     Если (Info.Format == PF_G8 && Texture->Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
282       Записывает в MetalFormat значение MTL::PixelFormatRGBA8Unorm
287 Объявляет — bool bUseSourceTexture = Info.bAllMips && Info.bAllSlices && MetalFormat == Texture->Texture->pixelFormat() && SRVDimensionToMetalTextureType(Device, Info.Dimension) == TextureType;
290 Вызывает check(TextureType != MTL::TextureType1D)
292 Объявляет — bool bIsBindless = IsMetalBindlessEnabled();
295 Если (bUseSourceTexture)
298   Объявляет — MTLTexturePtr View = Texture->Texture;
299   Вызывает InitAsTextureView(View)
300   Записывает в bOwnsResource значение false
302 Иначе
304   Объявляет — uint32_t ArrayStart = Info.ArrayRange.First;
305   Объявляет — uint32_t ArraySize = Info.ArrayRange.Num;
307   Если (Info.Dimension == FRHIViewDesc::EDimension::TextureCube || Info.Dimension == FRHIViewDesc::EDimension::TextureCubeArray)
309     Записывает в ArrayStart значение Info.ArrayRange.First * 6
310     Записывает в ArraySize значение Info.ArrayRange.Num * 6
313   Если (TextureType != MTL::TextureType2DMultisample && TextureType != MTL::TextureType2DMultisampleArray)
315     Записывает в TextureType значение SRVDimensionToMetalTextureType(Device, Info.Dimension)
318   Если (!bIsBindless)
322     Объявляет — bool bIsAtomicCompatible = EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_AtomicCompatible) || EnumHasAllFlags(Texture->GetDesc().Flags, ETextureCreateFlags::Atomic64Compatible);
325     Если (TextureType == MTL::TextureType2D && bIsAtomicCompatible)
327       Записывает в ArrayStart значение 0
328       Записывает в ArraySize значение 1
332   Объявляет — MTLTexturePtr View = NS::TransferPtr(Texture->Texture->newTextureView( MetalFormat, TextureType, NS::Range(Info.MipRange.First, Info.MipRange.Num), NS::Range(ArrayStart, ArraySize) ));
338   Вызывает InitAsTextureView(View)
340   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
341     Вызывает View->setLabel(Texture->Texture->label())
```

<a id="sym-1169392"></a>

## FMetalUnorderedAccessView::FMetalUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 357 · function

```
FMetalUnorderedAccessView::FMetalUnorderedAccessView(FMetalDevice & InDevice,FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 357–384

```
359 Инициализирует — : FRHIUnorderedAccessView(InResource, InViewDesc) , FMetalResourceViewBase(InDevice)
362 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
363   Если (IsMetalBindlessEnabled())
365     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
366     Вызывает check(BindlessDescriptorManager)
368     Записывает в BindlessHandle значение BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::TextureUAV)
372 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase& InRHICmdList) { LinkHead(GetBaseResource()->LinkedViews); FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(InRHICmdList); UpdateView(&Context, true); })
380 Если (RHICmdList.IsTopOfPipe())
382   Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1169393"></a>

## FMetalUnorderedAccessView::FMetalUnorderedAccessView::__anon3bad1f380202

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 373 · function

```
FMetalUnorderedAccessView::FMetalUnorderedAccessView::__anon3bad1f380202(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 373–378

```
372 Захват лямбды — [this]
374 Вызывает LinkHead(GetBaseResource()->LinkedViews)
376 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(InRHICmdList);
377 Вызывает UpdateView(&Context, true)
```

<a id="sym-1169394"></a>

## FMetalUnorderedAccessView::~FMetalUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 386 · function

```
FMetalUnorderedAccessView::~FMetalUnorderedAccessView()
```

AST · строки 386–397

```
388 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
389   Если (IsMetalBindlessEnabled())
391     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
392     Вызывает check(BindlessDescriptorManager)
394     Вызывает BindlessDescriptorManager->FreeDescriptor(BindlessHandle)
```

<a id="sym-1169395"></a>

## FMetalUnorderedAccessView::GetBaseResource

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 399 · function

```
FMetalViewableResource * FMetalUnorderedAccessView::GetBaseResource() const
```

AST · строки 399–404

```
401 Возвращает IsBuffer() ? static_cast<FMetalViewableResource*>(ResourceCast(GetBuffer())) : static_cast<FMetalViewableResource*>(ResourceCast(GetTexture()))
```

<a id="sym-1169396"></a>

## FMetalUnorderedAccessView::UpdateView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 406 · function

```
void FMetalUnorderedAccessView::UpdateView(FMetalRHICommandContext * Context,const bool bConstructing)
```

AST · строки 406–581

```
408 Операция — MTL_SCOPED_AUTORELEASE_POOL
410 Вызывает Invalidate()
412 Если (IsBuffer())
414   Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(GetBuffer());
415   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
417   Вызывает checkf(!Info.bAtomicCounter && !Info.bAppendBuffer, TEXT("UAV counters not implemented."))
419   Если (!Info.bNullView)
421     Выбор ветви — switch (Info.BufferType)
423       Ветка FRHIViewDesc::EBufferType::Typed
425         Объявляет — MTL::PixelFormat Format = (MTL::PixelFormat)GMetalBufferFormats[Info.Format].LinearTextureFormat;
426         Объявляет — NS::UInteger Options = ((NS::UInteger)Buffer->Mode) << MTL::ResourceStorageModeShift;
428         Объявляет — const uint32 MinimumByteAlignment = Device.GetDevice()->minimumLinearTextureAlignmentForPixelFormat(Format);
429         Объявляет — const uint32 MinimumElementAlignment = MinimumByteAlignment / Info.StrideInBytes;
430         Объявляет — uint32 NumElements = Align(Info.NumElements, MinimumElementAlignment);
431         Объявляет — uint32 SizeInBytes = NumElements * Info.StrideInBytes;
433         Объявляет — MTL::TextureDescriptor* Desc = MTL::TextureDescriptor::textureBufferDescriptor( Format , NumElements , MTL::ResourceOptions(Options) , MTL::TextureUsage(MTL::TextureUsageShaderRead | MTL::TextureUsageShaderWrite) );
440         Вызывает Desc->setAllowGPUOptimizedContents(false)
442         Объявляет — MTLTexturePtr MetalTexture = NS::TransferPtr(Buffer->GetCurrentBuffer()->GetMTLBuffer()->newTexture(Desc, Info.OffsetInBytes + Buffer->GetCurrentBuffer()->GetOffset(), SizeInBytes));
444         Вызывает InitAsTextureBufferBacked(MetalTexture, Buffer->GetCurrentBuffer(), Info.OffsetInBytes, SizeInBytes, Info.Format, true)
446         Выходит из ближайшего цикла или switch — break;
448       Ветка FRHIViewDesc::EBufferType::Raw
449       Ветка FRHIViewDesc::EBufferType::Structured
451         Вызывает InitAsBufferView(Buffer->GetCurrentBuffer(), Info.OffsetInBytes, Info.SizeInBytes)
453         Выходит из ближайшего цикла или switch — break;
455       Ветка default
456         Вызывает checkNoEntry()
457         Выходит из ближайшего цикла или switch — break;
461 Иначе
463   Объявляет — FMetalSurface* Texture = ResourceCast(GetTexture());
464   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
466   Ветка препроцессора — #if PLATFORM_IOS
468     Вызывает check(Texture->Texture->storageMode() != MTL::StorageModeMemoryless)
471   Объявляет — MTL::PixelFormat MetalFormat = UEToMetalFormat(Device, Info.Format, false);
472   Объявляет — MTL::TextureType TextureType = Texture->Texture->textureType();
474   Если (EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_SRGB))
476     Ветка препроцессора — #if PLATFORM_MAC
478       Если (Info.Format == PF_G8 && Texture->Texture->pixelFormat() == MTL::PixelFormatRGBA8Unorm_sRGB)
480         Записывает в MetalFormat значение MTL::PixelFormatRGBA8Unorm
485   Объявляет — bool bUseSourceTexture = Info.bAllMips && Info.bAllSlices && UAVDimensionToMetalTextureType(Info.Dimension) == TextureType && MetalFormat == Texture->Texture->pixelFormat();
488   Вызывает check(TextureType != MTL::TextureType1D)
490   Объявляет — bool bIsAtomicCompatible = EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_AtomicCompatible) || EnumHasAllFlags(Texture->GetDesc().Flags, ETextureCreateFlags::Atomic64Compatible);
493   Объявляет — bool bIsBindless = IsMetalBindlessEnabled();
495   Объявляет — bool bBufferBacked = EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_UAV | TexCreate_NoTiling);
496   Если (bIsBindless)
498     Записывает в bBufferBacked значение bBufferBacked && !bIsAtomicCompatible
500   Иначе
502     Записывает в bBufferBacked значение bBufferBacked || bIsAtomicCompatible
506   Если (bUseSourceTexture)
509     Если (bBufferBacked && Texture->Texture->buffer())
511       Объявляет — FMetalBufferPtr MetalBuffer = FMetalBufferPtr(new FMetalBuffer(Texture->Texture->buffer(), FMetalBuffer::FreePolicy::Temporary));
512       Вызывает InitAsTextureBufferBacked(Texture->Texture, MetalBuffer, Texture->Texture->bufferOffset(), Texture->Texture->buffer()->length(), Info.Format, false)
516     Иначе
518       Объявляет — MTLTexturePtr View = Texture->Texture;
519       Вызывает InitAsTextureView(View)
521     Записывает в bOwnsResource значение false
523   Иначе
525     Объявляет — uint32_t ArrayStart = Info.ArrayRange.First;
526     Объявляет — uint32_t ArraySize = Info.ArrayRange.Num;
529     Если (Info.Dimension == FRHIViewDesc::EDimension::TextureCube || Info.Dimension == FRHIViewDesc::EDimension::TextureCubeArray)
531       Записывает в ArrayStart значение Info.ArrayRange.First * 6
532       Записывает в ArraySize значение Info.ArrayRange.Num * 6
535     Записывает в TextureType значение UAVDimensionToMetalTextureType(Info.Dimension)
537     Если (!bIsBindless)
540       Если (bIsAtomicCompatible && Info.Dimension == FRHIViewDesc::EDimension::Texture2DArray)
542         Записывает в TextureType значение MTL::TextureType2D
543         Записывает в ArraySize значение 1
547     Объявляет — MTLTexturePtr MetalTexture = NS::TransferPtr(Texture->Texture->newTextureView( MetalFormat, TextureType, NS::Range(Info.MipLevel, 1), NS::Range(ArrayStart, ArraySize)) );
555     Если ((EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_UAV | TexCreate_NoTiling) || (!bIsBindless && bIsAtomicCompatible)) && Texture->Texture->buffer())
557       Объявляет — FMetalBufferPtr MetalBuffer = FMetalBufferPtr(new FMetalBuffer(Texture->Texture->buffer(), FMetalBuffer::FreePolicy::Temporary));
558       Вызывает InitAsTextureBufferBacked(MetalTexture, MetalBuffer, Texture->Texture->bufferOffset(), Texture->Texture->buffer()->length(), Info.Format, false)
562     Иначе
564       Вызывает InitAsTextureView(MetalTexture)
567     Ветка препроцессора — #if METAL_DEBUG_OPTIONS
568       Вызывает MetalTexture->setLabel(Texture->Texture->label())
572 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
573   Если (IsMetalBindlessEnabled())
575     Объявляет — FMetalBindlessDescriptorManager* BindlessDescriptorManager = Device.GetBindlessDescriptorManager();
576     Вызывает check(BindlessDescriptorManager)
578     Вызывает BindlessDescriptorManager->UpdateDescriptor(Context, BindlessHandle, this, bConstructing ? EMetalDescriptorUpdateType::Immediate : EMetalDescriptorUpdateType::GPU)
```

<a id="sym-1169397"></a>

## FMetalDynamicRHI::RHICreateShaderResourceView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 583 · function

```
FShaderResourceViewRHIRef FMetalDynamicRHI::RHICreateShaderResourceView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 583–586

```
585 Возвращает new FMetalShaderResourceView(*Device, RHICmdList, Resource, ViewDesc)
```

<a id="sym-1169398"></a>

## FMetalDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 588 · function

```
FUnorderedAccessViewRHIRef FMetalDynamicRHI::RHICreateUnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 588–591

```
590 Возвращает new FMetalUnorderedAccessView(*Device, RHICmdList, Resource, ViewDesc)
```

<a id="sym-1169399"></a>

## FMetalUnorderedAccessView::ClearUAVWithBlitEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 594 · function

```
void FMetalUnorderedAccessView::ClearUAVWithBlitEncoder(TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> & RHICmdList,uint32 Pattern)
```

AST · строки 594–619

```
597 Вызывает RHICmdList.RunOnContext([this, Pattern](FMetalRHICommandContext& Context) { MTL_SCOPED_AUTORELEASE_POOL; FMetalRHIBuffer* SourceBuffer = ResourceCast(GetBuffer()); auto const &Info = ViewDesc.Buffer.UAV.GetViewInfo(SourceBuffer); FMetalBufferPtr Buffer = SourceBuffer->GetCurrentBuffer(); uint32 Size = Info.SizeInBytes; uint32 AlignedSize = Align(Size, BufferOffsetAlignment); FMetalPooledBufferArgs Args(&Device, AlignedSize, BUF_Dynamic, MTL::StorageModeShared); FMetalBufferPtr Temp = Device.CreatePooledBuffer(Args); uint32* ContentBytes = (uint32*)Temp->Contents(); for (uint32 Element = 0; Element < (AlignedSize >> 2); ++Element) { ContentBytes[Element] = Pattern; } Context.CopyFromBufferToBuffer(Temp, 0, Buffer, Info.OffsetInBytes, Size); FMetalDynamicRHI::Get().DeferredDelete(Temp); })
```

<a id="sym-1169400"></a>

## FMetalUnorderedAccessView::ClearUAVWithBlitEncoder::__anon3bad1f380302

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 598 · function

```
FMetalUnorderedAccessView::ClearUAVWithBlitEncoder::__anon3bad1f380302(FMetalRHICommandContext& Context)
```

Лямбда AST · строки 598–618

```
597 Захват лямбды — [this, Pattern]
599 Операция — MTL_SCOPED_AUTORELEASE_POOL
601 Объявляет — FMetalRHIBuffer* SourceBuffer = ResourceCast(GetBuffer());
602 Объявляет — auto const &Info = ViewDesc.Buffer.UAV.GetViewInfo(SourceBuffer);
603 Объявляет — FMetalBufferPtr Buffer = SourceBuffer->GetCurrentBuffer();
604 Объявляет — uint32 Size = Info.SizeInBytes;
605 Объявляет — uint32 AlignedSize = Align(Size, BufferOffsetAlignment);
606 Объявляет — FMetalPooledBufferArgs Args(&Device, AlignedSize, BUF_Dynamic, MTL::StorageModeShared);
608 Объявляет — FMetalBufferPtr Temp = Device.CreatePooledBuffer(Args);
610 Объявляет — uint32* ContentBytes = (uint32*)Temp->Contents();
611 Цикл — for (uint32 Element = 0; Element < (AlignedSize >> 2); ++Element)
613   Записывает в ContentBytes[Element] значение Pattern
616 Вызывает Context.CopyFromBufferToBuffer(Temp, 0, Buffer, Info.OffsetInBytes, Size)
617 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Temp)
```

<a id="sym-1169401"></a>

## FMetalRHICommandContext::RHIClearUAVFloat

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 622 · function

```
void FMetalRHICommandContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 622–626

```
624 Объявляет — TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> RHICmdList(this);
625 Вызывает ResourceCast(UnorderedAccessViewRHI)->ClearUAV(RHICmdList, &Values, true)
```

<a id="sym-1169402"></a>

## FMetalRHICommandContext::RHIClearUAVUint

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 628 · function

```
void FMetalRHICommandContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 628–632

```
630 Объявляет — TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> RHICmdList(this);
631 Вызывает ResourceCast(UnorderedAccessViewRHI)->ClearUAV(RHICmdList, &Values, false)
```

<a id="sym-1169403"></a>

## FMetalUnorderedAccessView::ClearUAV

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 634 · function

```
void FMetalUnorderedAccessView::ClearUAV(TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> & RHICmdList,const void * ClearValue,bool bFloat)
```

AST · строки 634–711

```
636 Операция — MTL_SCOPED_AUTORELEASE_POOL
637 Объявляет — auto GetValueType = [&](EPixelFormat InFormat) { if (bFloat) { return EClearReplacementValueType::Float; } // The Metal validation layer will complain about resources with a // signed format bound against an unsigned data format type as the // shader parameter. switch (InFormat) { case PF_R32_SINT: case PF_R16_SINT: case PF_R16G16B16A16_SINT: return EClearReplacementValueType::Int32; } return EClearReplacementValueType::Uint32; };
658 Если (IsBuffer())
660   Объявляет — FMetalRHIBuffer* Buffer = ResourceCast(GetBuffer());
661   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
663   Выбор ветви — switch (Info.BufferType)
665     Ветка препроцессора — #if UE_METAL_RHI_SUPPORT_CLEAR_UAV_WITH_BLIT_ENCODER
666       Ветка FRHIViewDesc::EBufferType::Raw
667         Вызывает ClearUAVWithBlitEncoder(RHICmdList, *(const uint32*)ClearValue)
668         Выходит из ближайшего цикла или switch — break;
670       Ветка FRHIViewDesc::EBufferType::Structured
671         Вызывает ClearUAVWithBlitEncoder(RHICmdList, *(const uint32*)ClearValue)
672         Выходит из ближайшего цикла или switch — break;
675     Ветка default
676       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, 4, false>(RHICmdList, this, Info.NumElements, 1, 1, ClearValue, GetValueType(Info.Format))
677       Выходит из ближайшего цикла или switch — break;
680 Иначе
682   Объявляет — FMetalSurface* Texture = ResourceCast(GetTexture());
683   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
685   Объявляет — FIntVector SizeXYZ = Texture->GetMipDimensions(Info.MipLevel);
687   Выбор ветви — switch (Texture->GetDesc().Dimension)
689     Ветка ETextureDimension::Texture2D
690       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, SizeXYZ.Z, ClearValue, GetValueType(Info.Format))
691       Выходит из ближайшего цикла или switch — break;
693     Ветка ETextureDimension::Texture2DArray
694       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, Info.ArrayRange.Num, ClearValue, GetValueType(Info.Format))
695       Выходит из ближайшего цикла или switch — break;
697     Ветка ETextureDimension::TextureCube
698     Ветка ETextureDimension::TextureCubeArray
699       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2DArray, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, Info.ArrayRange.Num * 6, ClearValue, GetValueType(Info.Format))
700       Выходит из ближайшего цикла или switch — break;
702     Ветка ETextureDimension::Texture3D
703       Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, 4, false>(RHICmdList, this, SizeXYZ.X, SizeXYZ.Y, SizeXYZ.Z, ClearValue, GetValueType(Info.Format))
704       Выходит из ближайшего цикла или switch — break;
706     Ветка default
707       Вызывает checkNoEntry()
708       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169404"></a>

## FMetalUnorderedAccessView::ClearUAV::__anon3bad1f380402

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 638 · function

```
FMetalUnorderedAccessView::ClearUAV::__anon3bad1f380402(EPixelFormat InFormat)
```

Лямбда AST · строки 638–656

```
637 Захват лямбды — [&]
639 Если (bFloat)
641   Возвращает EClearReplacementValueType::Float
647 Выбор ветви — switch (InFormat)
649   Ветка PF_R32_SINT
650   Ветка PF_R16_SINT
651   Ветка PF_R16G16B16A16_SINT
652     Возвращает EClearReplacementValueType::Int32
655 Возвращает EClearReplacementValueType::Uint32
```

<a id="sym-1169405"></a>

## FMetalRHICommandContext::RHICopyToStagingBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 713 · function

```
void FMetalRHICommandContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 Offset,uint32 NumBytes)
```

AST · строки 713–738

```
715 Операция — MTL_SCOPED_AUTORELEASE_POOL
717 Вызывает check(DestinationStagingBufferRHI)
719 Объявляет — FMetalRHIStagingBuffer* MetalStagingBuffer = ResourceCast(DestinationStagingBufferRHI);
720 Вызывает ensureMsgf(!MetalStagingBuffer->bIsLocked, TEXT("Attempting to Copy to a locked staging buffer. This may have undefined behavior"))
721 Объявляет — FMetalRHIBuffer* SourceBuffer = ResourceCast(SourceBufferRHI);
722 Объявляет — FMetalBufferPtr& ReadbackBuffer = MetalStagingBuffer->ShadowBuffer;
726 Если (!ReadbackBuffer || ReadbackBuffer->GetLength() < NumBytes)
728   Если (ReadbackBuffer)
730     Вызывает FMetalDynamicRHI::Get().DeferredDelete(ReadbackBuffer)
732   Объявляет — FMetalPooledBufferArgs ArgsCPU(&Device, NumBytes, BUF_Dynamic, MTL::StorageModeShared);
733   Записывает в ReadbackBuffer значение Device.CreatePooledBuffer(ArgsCPU)
737 Вызывает CopyFromBufferToBuffer(SourceBuffer->GetCurrentBuffer(), Offset, ReadbackBuffer, 0, NumBytes)
```

<a id="sym-1169406"></a>

## FMetalGPUFence::FMetalGPUFence

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 740 · function

```
FMetalGPUFence::FMetalGPUFence(FMetalDevice & InDevice,FName InName)
```

AST · строки 740–748

```
741 Инициализирует — : FRHIGPUFence(InName), Device(&InDevice)
744 Если (GMetalUseEventForGPUFence)
746   Записывает в SharedEvent значение Device->CreateSharedEvent()
```

<a id="sym-1169407"></a>

## FMetalGPUFence::~FMetalGPUFence

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 750 · function

```
FMetalGPUFence::~FMetalGPUFence()
```

AST · строки 750–756

```
752 Если (GMetalUseEventForGPUFence)
754   Вызывает FMetalDynamicRHI::Get().DeferredDelete([Event=SharedEvent]{})
```

<a id="sym-1169408"></a>

## FMetalGPUFence::~FMetalGPUFence::__anon3bad1f380502

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 754 · function

```
FMetalGPUFence::~FMetalGPUFence::__anon3bad1f380502
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — [Event=SharedEvent]
754 Пустое тело функции.
```

<a id="sym-1169409"></a>

## FMetalGPUFence::Clear

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 758 · function

```
void FMetalGPUFence::Clear()
```

AST · строки 758–767

```
760 Записывает в SyncPoint значение nullptr
762 Если (GMetalUseEventForGPUFence)
764   Вызывает FMetalDynamicRHI::Get().DeferredDelete([Event=SharedEvent]{})
765   Записывает в SharedEvent значение Device->CreateSharedEvent()
```

<a id="sym-1169410"></a>

## FMetalGPUFence::Clear::__anon3bad1f380602

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 764 · function

```
FMetalGPUFence::Clear::__anon3bad1f380602
```

Лямбда AST · строки 764–764

```
764 Захват лямбды — [Event=SharedEvent]
764 Пустое тело функции.
```

<a id="sym-1169411"></a>

## FMetalGPUFence::Poll

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 769 · function

```
bool FMetalGPUFence::Poll() const
```

AST · строки 769–784

```
771 Объявляет — bool bHasAnySyncPoint = false;
773 Если (SyncPoint && SyncPoint->IsComplete())
775   Возвращает true
778 Если (SharedEvent && SharedEvent->signaledValue() > 0)
780   Возвращает true
783 Возвращает false
```

<a id="sym-1169412"></a>

## FMetalGPUFence::Wait

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 786 · function

```
void FMetalGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 786–801

```
788 Если (!Poll())
790   Объявляет — bool bSuccess = false;
791   Если (SharedEvent)
793     Объявляет — static const uint64_t FENCE_EVENT_WAIT_TIMEOUT = 1000000;
794     Записывает в bSuccess значение SharedEvent->waitUntilSignaledValue(1, FENCE_EVENT_WAIT_TIMEOUT)
796   Если (!bSuccess && SyncPoint)
798     Вызывает SyncPoint->Wait()
```

<a id="sym-1169413"></a>

## FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 803 · function

```
void FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

AST · строки 803–831

```
805 Объявляет — FMetalGPUFence* Fence = ResourceCast(FenceRHI);
806 Вызывает check(Fence)
808 Вызывает checkf(Fence->SyncPoint == nullptr, TEXT("The fence for the current GPU node has already been issued."))
810 Если (!Fence->SharedEvent)
812   Записывает в Fence->SyncPoint значение FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU)
815 Вызывает Fence->NumPendingWriteCommands.Increment()
816 Вызывает RHICmdList.EnqueueLambda([Fence, SyncPoint = Fence->SyncPoint](FRHICommandListBase& CmdList) { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(CmdList); if(Fence->SharedEvent) { Context.SignalSharedEvent(Fence->SharedEvent, 1); } else { Context.SignalSyncPoint(SyncPoint); } Fence->NumPendingWriteCommands.Decrement(); })
```

<a id="sym-1169414"></a>

## FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon3bad1f380702

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 817 · function

```
FMetalDynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon3bad1f380702(FRHICommandListBase& CmdList)
```

Лямбда AST · строки 817–830

```
816 Захват лямбды — [Fence, SyncPoint = Fence->SyncPoint]
818 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(CmdList);
820 Если (Fence->SharedEvent)
822   Вызывает Context.SignalSharedEvent(Fence->SharedEvent, 1)
824 Иначе
826   Вызывает Context.SignalSyncPoint(SyncPoint)
829 Вызывает Fence->NumPendingWriteCommands.Decrement()
```

<a id="sym-1169415"></a>

## FMetalRHICommandContext::RHIWriteGPUFence

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 833 · function

```
void FMetalRHICommandContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает checkNoEntry()
```

<a id="sym-1169416"></a>

## FMetalDynamicRHI::RHICreateGPUFence

Source/Runtime/Apple/MetalRHI/Private/MetalUAV.cpp, строка 838 · function

```
FGPUFenceRHIRef FMetalDynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 838–842

```
840 Операция — MTL_SCOPED_AUTORELEASE_POOL
841 Возвращает new FMetalGPUFence(*Device, Name)
```

<a id="sym-1169417"></a>

## DoesUniformBufferNeedBindlessHandle

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 19 · function

```
bool DoesUniformBufferNeedBindlessHandle(FMetalDevice & InDevice,const FRHIUniformBufferLayout * Layout)
```

AST · строки 19–27

```
21 Если (EnumHasAnyFlags(Layout->Flags, ERHIUniformBufferFlags::BindlessAccessible))
23   Возвращает IsMetalBindlessEnabled()
26 Возвращает false
```

<a id="sym-1169418"></a>

## FMetalSuballocatedUniformBuffer::FMetalSuballocatedUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 30 · function

```
FMetalSuballocatedUniformBuffer::FMetalSuballocatedUniformBuffer(FMetalDevice & InDevice,const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation InValidation)
```

AST · строки 30–60

```
32 Инициализирует — : FRHIUniformBuffer(Layout) , LastFrameUpdated(0) , Shadow(FMemory::Malloc(GetSize())) , Device(InDevice) #if METAL_UNIFORM_BUFFER_VALIDATION , Validation(InValidation)
40 Если (Contents)
42   Вызывает UE::RHICore::UpdateUniformBufferConstants(Shadow, Contents, GetLayout())
43   Вызывает CopyResourceTable(Contents, ResourceTable)
44   Вызывает PushToGPUBacking(Shadow)
47 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
48   Если (DoesUniformBufferNeedBindlessHandle(InDevice, Layout))
50     Если (BackingBuffer)
52       Записывает в BindlessHandle значение Device.GetBindlessDescriptorManager()->AllocateDescriptor(ERHIDescriptorType::CBV, BackingBuffer.Get(), 0)
54     Иначе
56       Записывает в BindlessHandle значение Device.GetBindlessDescriptorManager()->AllocateDescriptor(ERHIDescriptorType::CBV)
```

<a id="sym-1169419"></a>

## FMetalSuballocatedUniformBuffer::~FMetalSuballocatedUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 62 · function

```
FMetalSuballocatedUniformBuffer::~FMetalSuballocatedUniformBuffer()
```

AST · строки 62–78

```
64 Если (BackingBuffer)
66   Вызывает FMetalDynamicRHI::Get().DeferredDelete(BackingBuffer)
67   Вызывает BackingBuffer.Reset()
70 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
71   Если (BindlessHandle.IsValid())
73     Вызывает FMetalDynamicRHI::Get().DeferredDelete(BindlessHandle)
77 Вызывает FMemory::Free(Shadow)
```

<a id="sym-1169420"></a>

## FMetalSuballocatedUniformBuffer::GetBindlessHandle

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 81 · function

```
FRHIDescriptorHandle FMetalSuballocatedUniformBuffer::GetBindlessHandle() const
```

AST · строки 81–84

```
83 Возвращает BindlessHandle
```

<a id="sym-1169421"></a>

## FMetalSuballocatedUniformBuffer::Update

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 87 · function

```
void FMetalSuballocatedUniformBuffer::Update(FRHICommandListBase & RHICmdList,const void * Contents)
```

AST · строки 87–99

```
89 Вызывает UE::RHICore::UpdateUniformBufferConstants(Shadow, Contents, GetLayout())
90 Вызывает CopyResourceTable(Contents, ResourceTable)
91 Вызывает PushToGPUBacking(Shadow)
93 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
94   Если (BackingBuffer && BindlessHandle.IsValid())
96     Вызывает Device.GetBindlessDescriptorManager()->UpdateDescriptor(RHICmdList, BindlessHandle, BackingBuffer.Get(), EMetalDescriptorUpdateType::GPU)
```

<a id="sym-1169422"></a>

## FMetalSuballocatedUniformBuffer::PushToGPUBacking

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 104 · function

```
void FMetalSuballocatedUniformBuffer::PushToGPUBacking(const void * Contents)
```

AST · строки 104–125

```
106 Объявляет — FMetalTempAllocator* Allocator = Device.GetUniformAllocator();
108 Если (BackingBuffer)
110   Вызывает FMetalDynamicRHI::Get().DeferredDelete(BackingBuffer)
111   Вызывает BackingBuffer.Reset()
114 Объявляет — FMetalPooledBufferArgs ArgsCPU(&Device, GetSize(), BUF_Static, MTL::StorageModeShared);
115 Записывает в BackingBuffer значение Device.CreatePooledBuffer(ArgsCPU)
117 Если (!BackingBuffer)
119   Вызывает UE_LOGF(LogMetal, Fatal, "BackingBuffer returned from MetalTempAllocator::Allocate is nullptr")
122 Объявляет — uint8* ConstantSpace = reinterpret_cast<uint8*>(BackingBuffer->Contents());
123 Вызывает FMemory::Memcpy(ConstantSpace, Contents, GetSize())
124 Записывает в LastFrameUpdated значение Device.GetFrameNumberRHIThread()
```

<a id="sym-1169423"></a>

## FMetalSuballocatedUniformBuffer::CopyResourceTable

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBuffer.cpp, строка 127 · function

```
void FMetalSuballocatedUniformBuffer::CopyResourceTable(const void * Contents,TArray<TRefCountPtr<FRHIResource>> & OutResourceTable) const
```

AST · строки 127–148

```
129 Ветка препроцессора — #if METAL_UNIFORM_BUFFER_VALIDATION
130   Если (Validation == EUniformBufferValidation::ValidateResources)
132     Вызывает ValidateShaderParameterResourcesRHI(Contents, GetLayout())
136 Объявляет — const FRHIUniformBufferLayout& Layout = GetLayout();
137 Объявляет — const uint32 NumResources = Layout.Resources.Num();
138 Если (NumResources > 0)
140   Вызывает OutResourceTable.Empty(NumResources)
141   Вызывает OutResourceTable.AddZeroed(NumResources)
143   Цикл — for (uint32 Index = 0; Index < NumResources; ++Index)
145     Записывает в OutResourceTable[Index] значение GetShaderParameterResourceRHI(Contents, Layout.Resources[Index].MemberOffset, Layout.Resources[Index].MemberType)
```

<a id="sym-1169424"></a>

## FMetalDynamicRHI::RHICreateUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBufferCommands.cpp, строка 8 · function

```
FUniformBufferRHIRef FMetalDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 8–11

```
10 Возвращает new FMetalUniformBuffer(*Device, Contents, Layout, Usage, Validation)
```

<a id="sym-1169425"></a>

## FMetalDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBufferCommands.cpp, строка 13 · function

```
void FMetalDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 13–36

```
15 Объявляет — FMetalUniformBuffer* UniformBuffer = ResourceCast(UniformBufferRHI);
17 Объявляет — const void* SrcContents = Contents;
19 Если (RHICmdList.IsTopOfPipe())
21   Объявляет — const FRHIUniformBufferLayout& Layout = UniformBuffer->GetLayout();
24   Объявляет — void* DstContents = RHICmdList.Alloc(Layout.ConstantBufferSize, alignof(FRHIResource*));
25   Вызывает FMemory::ParallelMemcpy(DstContents, Contents, Layout.ConstantBufferSize, EMemcpyCachePolicy::StoreUncached)
27   Записывает в SrcContents значение DstContents
30 Вызывает RHICmdList.EnqueueLambda([UniformBuffer, SrcContents](FRHICommandListBase& RHICmdList) { UniformBuffer->Update(RHICmdList, SrcContents); })
35 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1169426"></a>

## FMetalDynamicRHI::RHIUpdateUniformBuffer::__anon7c118a580102

Source/Runtime/Apple/MetalRHI/Private/MetalUniformBufferCommands.cpp, строка 31 · function

```
FMetalDynamicRHI::RHIUpdateUniformBuffer::__anon7c118a580102(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [UniformBuffer, SrcContents]
32 Вызывает UniformBuffer->Update(RHICmdList, SrcContents)
```

<a id="sym-1169427"></a>

## TranslateElementTypeToIRType

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 22 · function

```
IRFormat TranslateElementTypeToIRType(EVertexElementType Type)
```

AST · строки 22–48

```
24 Выбор ветви — switch (Type)
26   Ветка VET_Float1
26     Возвращает IRFormatR32Float
27   Ветка VET_Float2
27     Возвращает IRFormatR32G32Float
28   Ветка VET_Float3
28     Возвращает IRFormatR32G32B32Float
29   Ветка VET_Float4
29     Возвращает IRFormatR32G32B32A32Float
30   Ветка VET_PackedNormal
30     Возвращает IRFormatR8G8B8A8Snorm
31   Ветка VET_UByte4
31     Возвращает IRFormatR8G8B8A8Uint
32   Ветка VET_UByte4N
32     Возвращает IRFormatR8G8B8A8Unorm
33   Ветка VET_Color
33     Возвращает IRFormatB8G8R8A8Unorm
34   Ветка VET_Short2
34     Возвращает IRFormatR16G16Sint
35   Ветка VET_Short4
35     Возвращает IRFormatR16G16B16A16Sint
36   Ветка VET_Short2N
36     Возвращает IRFormatR16G16Snorm
37   Ветка VET_Half2
37     Возвращает IRFormatR16G16Float
38   Ветка VET_Half4
38     Возвращает IRFormatR16G16B16A16Float
39   Ветка VET_Short4N
39     Возвращает IRFormatR16G16B16A16Snorm
40   Ветка VET_UShort2
40     Возвращает IRFormatR16G16Uint
41   Ветка VET_UShort4
41     Возвращает IRFormatR16G16B16A16Uint
42   Ветка VET_UShort2N
42     Возвращает IRFormatR16G16Unorm
43   Ветка VET_UShort4N
43     Возвращает IRFormatR16G16B16A16Unorm
44   Ветка VET_URGB10A2N
44     Возвращает IRFormatR10G10B10A2Unorm
45   Ветка VET_UInt
45     Возвращает IRFormatR32Uint
46   Ветка default
46     Вызывает METAL_FATAL_ERROR(TEXT("Unknown vertex element type %d!"), (uint32)Type)
46     Возвращает IRFormatR32Float
47 Операция — ;
```

<a id="sym-1169428"></a>

## TranslateElementTypeToMTLType

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 51 · function

```
MTL::VertexFormat TranslateElementTypeToMTLType(EVertexElementType Type)
```

AST · строки 51–77

```
53 Выбор ветви — switch (Type)
55   Ветка VET_Float1
55     Возвращает MTL::VertexFormatFloat
56   Ветка VET_Float2
56     Возвращает MTL::VertexFormatFloat2
57   Ветка VET_Float3
57     Возвращает MTL::VertexFormatFloat3
58   Ветка VET_Float4
58     Возвращает MTL::VertexFormatFloat4
59   Ветка VET_PackedNormal
59     Возвращает MTL::VertexFormatChar4Normalized
60   Ветка VET_UByte4
60     Возвращает MTL::VertexFormatUChar4
61   Ветка VET_UByte4N
61     Возвращает MTL::VertexFormatUChar4Normalized
62   Ветка VET_Color
62     Возвращает MTL::VertexFormatUChar4Normalized_BGRA
63   Ветка VET_Short2
63     Возвращает MTL::VertexFormatShort2
64   Ветка VET_Short4
64     Возвращает MTL::VertexFormatShort4
65   Ветка VET_Short2N
65     Возвращает MTL::VertexFormatShort2Normalized
66   Ветка VET_Half2
66     Возвращает MTL::VertexFormatHalf2
67   Ветка VET_Half4
67     Возвращает MTL::VertexFormatHalf4
68   Ветка VET_Short4N
68     Возвращает MTL::VertexFormatShort4Normalized
69   Ветка VET_UShort2
69     Возвращает MTL::VertexFormatUShort2
70   Ветка VET_UShort4
70     Возвращает MTL::VertexFormatUShort4
71   Ветка VET_UShort2N
71     Возвращает MTL::VertexFormatUShort2Normalized
72   Ветка VET_UShort4N
72     Возвращает MTL::VertexFormatUShort4Normalized
73   Ветка VET_URGB10A2N
73     Возвращает MTL::VertexFormatUInt1010102Normalized
74   Ветка VET_UInt
74     Возвращает MTL::VertexFormatUInt
75   Ветка default
75     Вызывает METAL_FATAL_ERROR(TEXT("Unknown vertex element type %d!"), (uint32)Type)
75     Возвращает MTL::VertexFormatFloat
76 Операция — ;
```

<a id="sym-1169429"></a>

## TranslateElementTypeToSize

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 79 · function

```
uint32 TranslateElementTypeToSize(EVertexElementType Type)
```

AST · строки 79–105

```
81 Выбор ветви — switch (Type)
83   Ветка VET_Float1
83     Возвращает 4
84   Ветка VET_Float2
84     Возвращает 8
85   Ветка VET_Float3
85     Возвращает 12
86   Ветка VET_Float4
86     Возвращает 16
87   Ветка VET_PackedNormal
87     Возвращает 4
88   Ветка VET_UByte4
88     Возвращает 4
89   Ветка VET_UByte4N
89     Возвращает 4
90   Ветка VET_Color
90     Возвращает 4
91   Ветка VET_Short2
91     Возвращает 4
92   Ветка VET_Short4
92     Возвращает 8
93   Ветка VET_UShort2
93     Возвращает 4
94   Ветка VET_UShort4
94     Возвращает 8
95   Ветка VET_Short2N
95     Возвращает 4
96   Ветка VET_UShort2N
96     Возвращает 4
97   Ветка VET_Half2
97     Возвращает 4
98   Ветка VET_Half4
98     Возвращает 8
99   Ветка VET_Short4N
99     Возвращает 8
100   Ветка VET_UShort4N
100     Возвращает 8
101   Ветка VET_URGB10A2N
101     Возвращает 4
102   Ветка VET_UInt
102     Возвращает 4
103   Ветка default
103     Вызывает METAL_FATAL_ERROR(TEXT("Unknown vertex element type %d!"), (uint32)Type)
103     Возвращает 0
104 Операция — ;
```

<a id="sym-1169430"></a>

## FMetalVertexDeclaration::FMetalVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 113 · function

```
FMetalVertexDeclaration::FMetalVertexDeclaration(const FVertexDeclarationElementList & InElements)
```

AST · строки 113–118

```
114 Инициализирует — : Elements(InElements) , BaseHash(0)
117 Вызывает GenerateLayout(InElements)
```

<a id="sym-1169431"></a>

## FMetalVertexDeclaration::~FMetalVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 120 · function

```
FMetalVertexDeclaration::~FMetalVertexDeclaration()
```

AST · строки 120–123

```
121 Пустое тело функции.
```

<a id="sym-1169432"></a>

## FMetalVertexDeclaration::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 125 · function

```
bool FMetalVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

AST · строки 125–129

```
127 Записывает в Init значение Elements
128 Возвращает true
```

<a id="sym-1169433"></a>

## FMetalVertexDeclaration::GenerateLayout

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 131 · function

```
void FMetalVertexDeclaration::GenerateLayout(const FVertexDeclarationElementList & InElements)
```

AST с фрагментами · строки 131–271

```
133 Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
134   Операция — typedef TArray<IRInputElementDescriptor1, TFixedAllocator<MaxVertexElementCount> > FMetalVertexElements;
136   Если (IsMetalBindlessEnabled())
138     Записывает в BaseHash значение 0
139     Объявляет — uint32 StrideHash = BaseHash;
141     Объявляет — FMetalVertexElements VertexElements;
142     Цикл — for (uint32 ElementIndex = 0; ElementIndex < InElements.Num(); ElementIndex++)
144       Объявляет — const FVertexElement& Element = InElements[ElementIndex];
146       Объявляет — IRInputElementDescriptor1 Descriptor = {0};
147       Записывает в Descriptor.inputSlot значение Element.StreamIndex
148       Записывает в Descriptor.alignedByteOffset значение Element.Offset
149       Записывает в Descriptor.format значение TranslateElementTypeToIRType(Element.Type)
150       Записывает в Descriptor.semanticIndex значение Element.AttributeIndex
151       Записывает в Descriptor.inputSlotClass значение Element.bUseInstanceIndex ? IRInputClassificationPerInstanceData : IRInputClassificationPerVertexData
152       Записывает в Descriptor.instanceDataStepRate значение Element.bUseInstanceIndex ? 1 : 0
154       Вызывает VertexElements.Add(Descriptor)
155       Записывает в BaseHash значение FCrc::MemCrc32(&Element.StreamIndex, sizeof(Element.StreamIndex), BaseHash)
156       Записывает в BaseHash значение FCrc::MemCrc32(&Element.Offset, sizeof(Element.Offset), BaseHash)
157       Записывает в BaseHash значение FCrc::MemCrc32(&Element.Type, sizeof(Element.Type), BaseHash)
158       Записывает в BaseHash значение FCrc::MemCrc32(&Element.AttributeIndex, sizeof(Element.AttributeIndex), BaseHash)
160       Объявляет — uint32 Stride = Element.Stride;
161       Записывает в StrideHash значение FCrc::MemCrc32(&Stride, sizeof(Stride), StrideHash)
162       Вызывает checkSlow(InputDescriptorBufferStrides[Element.StreamIndex] != 0)
163       Записывает в InputDescriptorBufferStrides[Element.StreamIndex] значение Element.Stride
167     Операция — struct FCompareDesc { FORCEINLINE bool operator()(const IRInputElementDescriptor1& A, const IRInputElementDescriptor1 &B) const { if (A.inputSlot != B.inputSlot) { return A.inputSlot < B.inputSlot; } if (A.alignedByteOffset != B.alignedByteOffset) { return A.alignedByteOffset < B.alignedByteOffset; } return A.semanticIndex < B.semanticIndex; } }
183     Вызывает Algo::Sort(VertexElements, FCompareDesc())
184     Записывает в InputDescriptor.version значение IRInputLayoutDescriptorVersion_1
185     Записывает в InputDescriptor.desc_1_0.numElements значение VertexElements.Num()
188     Цикл — for (int32 ElementIndex = 0; ElementIndex < VertexElements.Num(); ElementIndex++)
190       Записывает в InputDescriptor.desc_1_0.inputElementDescs[ElementIndex] значение VertexElements[ElementIndex]
191       Записывает в InputDescriptor.desc_1_0.semanticNames[ElementIndex] значение "ATTRIBUTE"
194     Записывает в Layout значение FMetalHashedVertexDescriptor(InputDescriptor, HashCombine(BaseHash, StrideHash))
196   Фрагмент с неоднозначным синтаксисом — else
199 Объявляет — MTLVertexDescriptorPtr NewLayout = NS::RetainPtr(MTL::VertexDescriptor::vertexDescriptor());
201 Объявляет — MTL::VertexBufferLayoutDescriptorArray* Layouts = NewLayout->layouts();
202 Объявляет — MTL::VertexAttributeDescriptorArray* Attributes = NewLayout->attributes();
204 Записывает в BaseHash значение 0
205 Объявляет — uint32 StrideHash = BaseHash;
207 Объявляет — TMap<uint32, uint32> BufferStrides;
208 Цикл — for (uint32 ElementIndex = 0; ElementIndex < InElements.Num(); ElementIndex++)
210   Объявляет — const FVertexElement& Element = InElements[ElementIndex];
215   Записывает в BaseHash значение FCrc::MemCrc32(&Element.StreamIndex, sizeof(Element.StreamIndex), BaseHash)
216   Записывает в BaseHash значение FCrc::MemCrc32(&Element.Offset, sizeof(Element.Offset), BaseHash)
217   Записывает в BaseHash значение FCrc::MemCrc32(&Element.Type, sizeof(Element.Type), BaseHash)
218   Записывает в BaseHash значение FCrc::MemCrc32(&Element.AttributeIndex, sizeof(Element.AttributeIndex), BaseHash)
220   Объявляет — uint32 Stride = Element.Stride;
221   Записывает в StrideHash значение FCrc::MemCrc32(&Stride, sizeof(Stride), StrideHash)
224   Объявляет — uint32 ShaderBufferIndex = UNREAL_TO_METAL_BUFFER_INDEX(Element.StreamIndex);
227   Объявляет — uint32* ExistingStride = BufferStrides.Find(ShaderBufferIndex);
228   Если (ExistingStride == NULL)
231     Объявляет — MTL::VertexStepFunction Function = (Element.Stride == 0 ? MTL::VertexStepFunctionConstant : (Element.bUseInstanceIndex ? MTL::VertexStepFunctionPerInstance : MTL::VertexStepFunctionPerVertex));
232     Объявляет — uint32 StepRate = (Element.Stride == 0 ? 0 : 1);
235     Если (Element.Stride == 0)
237       Записывает в Stride значение TranslateElementTypeToSize(Element.Type)
241     Если (Element.Stride == 0xFFFF)
243       Вызывает UE_LOGF(LogMetal, Display, "Setting illegal stride - break here if you want to find out why, but this won't break until we try to render with it")
244       Записывает в Stride значение 200
248     Объявляет — MTL::VertexBufferLayoutDescriptor* VBLayout = Layouts->object(ShaderBufferIndex);
249     Вызывает VBLayout->setStride(Stride)
250     Вызывает VBLayout->setStepFunction(Function)
251     Вызывает VBLayout->setStepRate(StepRate)
254     Вызывает BufferStrides.Add(ShaderBufferIndex, Element.Stride)
256   Иначе
259     Вызывает check(Element.Stride == *ExistingStride)
263   Объявляет — MTL::VertexAttributeDescriptor* Attrib = Attributes->object(Element.AttributeIndex);
264   Вызывает Attrib->setFormat(TranslateElementTypeToMTLType(Element.Type))
265   Вызывает Attrib->setOffset(Element.Offset)
266   Вызывает Attrib->setBufferIndex(ShaderBufferIndex)
269 Записывает в Layout значение FMetalHashedVertexDescriptor(NewLayout, HashCombine(BaseHash, StrideHash))
```

<a id="sym-1169434"></a>

## FMetalVertexDeclaration::GenerateLayout::FCompareDesc::operator ()

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.cpp, строка 169 · function

```
bool FMetalVertexDeclaration::GenerateLayout::FCompareDesc::operator ()(const IRInputElementDescriptor1 & A,const IRInputElementDescriptor1 & B) const
```

AST · строки 169–180

```
171 Если (A.inputSlot != B.inputSlot)
173   Возвращает A.inputSlot < B.inputSlot
175 Если (A.alignedByteOffset != B.alignedByteOffset)
177   Возвращает A.alignedByteOffset < B.alignedByteOffset
179 Возвращает A.semanticIndex < B.semanticIndex
```

<a id="sym-1169435"></a>

## FMetalVertexDeclaration::FMetalVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.h, строка 27 · prototype

```
FMetalVertexDeclaration::FMetalVertexDeclaration(const FVertexDeclarationElementList & InElements)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169430)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1169436"></a>

## FMetalVertexDeclaration::~FMetalVertexDeclaration

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.h, строка 28 · prototype

```
FMetalVertexDeclaration::~FMetalVertexDeclaration()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169431)

<a id="sym-1169437"></a>

## FMetalVertexDeclaration::GetInitializer

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.h, строка 43 · prototype

```
bool FMetalVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169432)

<a id="sym-1169438"></a>

## FMetalVertexDeclaration::GetPrecachePSOHash

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.h, строка 44 · function

```
uint32 FMetalVertexDeclaration::GetPrecachePSOHash() const
```

AST · строки 44–44

```
44 Возвращает BaseHash
```

<a id="sym-1169439"></a>

## FMetalVertexDeclaration::GenerateLayout

Source/Runtime/Apple/MetalRHI/Private/MetalVertexDeclaration.h, строка 47 · prototype

```
void FMetalVertexDeclaration::GenerateLayout(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169433)

<a id="sym-1169440"></a>

## FMetalViewport::FMetalViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 152 · function

```
FMetalViewport::FMetalViewport(FMetalDevice & InDevice,void * WindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InFormat)
```

Границы Ctags с фрагментами · строки 152–214

```
180 Ветка препроцессора — #if PLATFORM_VISIONOS
182   Обновляет SwiftLayer операцией = [IOSAppDelegate GetDelegate]. с SwiftLayer
185 Ветка препроцессора — #if !WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
190   Ветка препроцессора — #if PLATFORM_MAC
191     Операция — MainThreadCall(^{ View = CreateNewMetalView(true, NSWindowAbove, nil, TInterval<int32>(std::numeric_limits<int32>::min(), std::numeric_limits<int32>::max()))
193     Фрагмент с неоднозначным синтаксисом — })
193     Операция — ;
196   Вызывает Resize(InSizeX, InSizeY, bInIsFullscreen, InFormat)
199 Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
201   Записывает в OrientationChangedHandle значение FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.AddLambda([this](int32 ScreenOrientation) { if ([IOSAppDelegate GetMaskFromEDeviceScreenOrientation:((EDeviceScreenOrientation)ScreenOrientation)] != OrientationMask) { Resize(SizeX, SizeY, bIsFullScreen, Format); } })
211 Объявляет — FScopeLock Lock(&ViewportsMutex);
212 Вызывает Viewports.Add(this)
```

<a id="sym-1169441"></a>

## FMetalViewport::FMetalViewport::__anon9d39b7cc0102

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 202 · function

```
FMetalViewport::FMetalViewport::__anon9d39b7cc0102(int32 ScreenOrientation)
```

Лямбда AST с фрагментами · строки 202–207

```
201 Захват лямбды — [this]
203 Если ([IOSAppDelegate GetMaskFromEDeviceScreenOrientation:((EDeviceScreenOrientation)ScreenOrientation)] != OrientationMask)
205   Вызывает Resize(SizeX, SizeY, bIsFullScreen, Format)
```

<a id="sym-1169442"></a>

## FMetalViewport::~FMetalViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 216 · function

```
FMetalViewport::~FMetalViewport()
```

AST · строки 216–239

```
218 Объявляет — FScopeLock Lock(&ViewportsMutex);
219 Вызывает Viewports.Remove(this)
221 Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
222   Вызывает FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.Remove(OrientationChangedHandle)
225 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
226   Перебор — for(TPair<int32, DrawLayer>& DrawLayer : DrawLayers)
228     Вызывает DrawLayer.Value.BackBuffer[0].SafeRelease()
229     Вызывает DrawLayer.Value.BackBuffer[1].SafeRelease()
230     Вызывает check(!IsValidRef(DrawLayer.Value.BackBuffer[0]))
231     Вызывает check(!IsValidRef(DrawLayer.Value.BackBuffer[1]))
233   Ветка препроцессора — #else
234     Вызывает BackBuffer[0].SafeRelease()
235     Вызывает BackBuffer[1].SafeRelease()
236     Вызывает check(!IsValidRef(BackBuffer[0]))
237     Вызывает check(!IsValidRef(BackBuffer[1]))
```

<a id="sym-1169443"></a>

## FMetalViewport::CreateNewMetalView

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 242 · function

```
FMetalView * FMetalViewport::CreateNewMetalView(bool bIsContentView,NSWindowOrderingMode ViewOrder,NSView * ViewRelativeTo,TInterval<int32> LayerRange)
```

AST файла с фрагментами · строки 242–315

```
245 Объявляет — const NSRect ContentRect = NSMakeRect(0, 0, WindowHandle.openGLFrame.size.width, WindowHandle.openGLFrame.size.height);
247 Фрагмент с неоднозначным синтаксисом — FMetalView* MetalView = [[FMetalView alloc] initWithFrame:ContentRect LayerRange:LayerRange MetalViewport:this]; [MetalView setAutoresizingMask:NSViewWidthSizable | NSViewHeightSizable]; [MetalView setWantsLayer:YES]; [MetalView setAllowMouseActions: bIsContentView]; CAMetalLayer* Layer = [CAMetalLayer new]; CGFloat bgColor[] = { 0.0, 0.0, 0.0, 0.0 }; Layer.edgeAntialiasingMask = 0; Layer.masksToBounds = YES; Layer.backgroundColor = CGColorCreate(CGColorSpaceCreateDeviceRGB(), bgColor); Layer.presentsWithTransaction = NO; Layer.anchorPoint = CGPointMake(0.5, 0.5); Layer.frame = ContentRect; Layer.magnificationFilter = kCAFilterNearest; Layer.minificationFilter = kCAFilterNearest; Layer.opaque = bIsContentView; [Layer setDevice:(__bridge id<MTLDevice>)Device.GetDevice()]; [Layer setFramebufferOnly:NO]; [Layer removeAllAnimations]; [MetalView setLayer:Layer]; if(bIsContentView) { [WindowHandle setContentView: MetalView]; [[WindowHandle standardWindowButton:NSWindowCloseButton] setAction:@selector(performClose:)]; } else { // we are adding a new metal view to expose slate drawing layers to a native widget // (e.g. ApplePlatformWebBrowser) so that slate drawing layers above the native widget // draw over the native widget // For now, relativeTo is nil but we will need it to not be nil with multiple native layers NSView* ContentView = [WindowHandle contentView]; [ContentView addSubview: MetalView positioned: ViewOrder relativeTo: ViewRelativeTo]; MetalView.frame = ContentView.frame; } return MetalView; } #endif #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT void FMetalViewport::DeleteNativeLayer(int32 OldNativeLayer) { UE_LOGF(LogMetal, Display,
297 Операция — "Deleting NativeLayer %d from Metal Viewport %p", OldNativeLayer, this
299 Вызывает ENQUEUE_RENDER_COMMAND(FlushPendingRHICommands)( [Viewport = this, OldNativeLayer](FRHICommandListImmediate& RHICmdList) { GRHICommandList.GetImmediateCommandList().SubmitAndBlockUntilGPUIdle(); dispatch_sync(dispatch_get_main_queue(), ^ { FScopeLock Lock(&Viewport->Mutex); [Viewport->DrawLayers[OldNativeLayer].View removeFromSuperview]; Viewport->DrawLayers[OldNativeLayer].BackBuffer[0].SafeRelease(); Viewport->DrawLayers[OldNativeLayer].BackBuffer[1].SafeRelease(); Viewport->DrawLayers.Remove(OldNativeLayer); }); })
```

<a id="sym-1169444"></a>

## FMetalViewport::DeleteNativeLayer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 295 · function

```
void FMetalViewport::DeleteNativeLayer(int32 OldNativeLayer)
```

AST с фрагментами · строки 295–315

```
297 Вызывает UE_LOGF(LogMetal, Display, "Deleting NativeLayer %d from Metal Viewport %p", OldNativeLayer, this)
299 Вызывает ENQUEUE_RENDER_COMMAND(FlushPendingRHICommands)( [Viewport = this, OldNativeLayer](FRHICommandListImmediate& RHICmdList) { GRHICommandList.GetImmediateCommandList().SubmitAndBlockUntilGPUIdle(); dispatch_sync(dispatch_get_main_queue(), ^ { FScopeLock Lock(&Viewport->Mutex); [Viewport->DrawLayers[OldNativeLayer].View removeFromSuperview]; Viewport->DrawLayers[OldNativeLayer].BackBuffer[0].SafeRelease(); Viewport->DrawLayers[OldNativeLayer].BackBuffer[1].SafeRelease(); Viewport->DrawLayers.Remove(OldNativeLayer); }); })
```

<a id="sym-1169445"></a>

## FMetalViewport::DeleteNativeLayer::__anon9d39b7cc0202

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 301 · function

```
FMetalViewport::DeleteNativeLayer::__anon9d39b7cc0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 301–314

```
300 Захват лямбды — [Viewport = this, OldNativeLayer]
302 Вызывает GRHICommandList.GetImmediateCommandList().SubmitAndBlockUntilGPUIdle()
303 Вызывает dispatch_sync(dispatch_get_main_queue(), ^ { FScopeLock Lock(&Viewport->Mutex); [Viewport->DrawLayers[OldNativeLayer].View removeFromSuperview]; Viewport->DrawLayers[OldNativeLayer].BackBuffer[0].SafeRelease(); Viewport->DrawLayers[OldNativeLayer].BackBuffer[1].SafeRelease(); Viewport->DrawLayers.Remove(OldNativeLayer); })
```

<a id="sym-1169446"></a>

## FMetalViewport::CreateNativeLayer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 317 · function

```
void FMetalViewport::CreateNativeLayer(int32 NewNativeLayer,void * NativeViewHandle,const TArray<TInterval<int32>> & LayerRanges)
```

AST с фрагментами · строки 317–425

```
319 Если (DrawLayers.Contains(NewNativeLayer))
322   Завершает вызов без значения
325 Если (WindowHandle)
327   Объявляет — TSharedPtr<FMacWindow> MacWindow = MacApplication->FindWindowByNSWindow(WindowHandle);
328   Если (MacWindow.IsValid())
330     Объявляет — const float ContentScaleFactor = FSlateApplication::Get().GetApplicationScale() * MacWindow->GetDPIScaleFactor();
331     Объявляет — const NSRect ContentRect = WindowHandle.openGLFrame;
332     Объявляет — const uint32 NewSizeX = ContentScaleFactor * ContentRect.size.width;
333     Объявляет — const uint32 NewSizeY = ContentScaleFactor * ContentRect.size.height;
337     Если (NewSizeX > 0 && NewSizeY > 0)
339       Записывает в SizeX значение NewSizeX
340       Записывает в SizeY значение NewSizeY
345 Объявляет — bool bWaitForRenderingThread = true;
346 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
347   Записывает в bWaitForRenderingThread значение false
349   Вызывает MainThreadCall(^{ UE_LOGF(LogMetal, Display, "Creating NativeLayer %d in Metal Viewport %p", NewNativeLayer, this); TOptional<int32> LayerRightBeforeNewLayer; TInterval<int32> LayerRange(NewNativeLayer, std::numeric_limits<int32>::max()); FScopeLock Lock(&Mutex); if(NewNativeLayer != std::numeric_limits<int32>::min()) { for(const TPair<int32, DrawLayer>& DrawLayer : DrawLayers) { // this is reverse sorted, so once we find a DrawLayer lower // than the NewNativeLayer, we know that it should be directly // above that layer if(DrawLayer.Key < NewNativeLayer) { LayerRightBeforeNewLayer = DrawLayer.Key; break; } LayerRange.Max = DrawLayer.Key; } } FMetalView* View; if(NativeViewHandle != nil) { // we can't have a view we want to insert relative to if we are the // base layer, because the base layer is the only native layer // which exists when created. check(NewNativeLayer != std::numeric_limits<int32>::min()); NSView* ContentView = [WindowHandle contentView]; NSView* NativeView = (NSView*)NativeViewHandle; if(LayerRightBeforeNewLayer.IsSet()) { UE_LOGF(LogMetal, Display, "Adding NativeLayer %d right below %d", NewNativeLayer, LayerRightBeforeNewLayer.GetValue()); } bool bPlaceBelowNativeView = LayerRightBeforeNewLayer.IsSet() && LayerRightBeforeNewLayer.GetValue() == std::numeric_limits<int32>::min(); bool bPlaceRelToSpecificView = LayerRightBeforeNewLayer.IsSet() && LayerRightBeforeNewLayer.GetValue() != std::numeric_limits<int32>::min(); [ContentView addSubview: NativeView positioned: bPlaceBelowNativeView ? NSWindowBelow : NSWindowAbove relativeTo: bPlaceRelToSpecificView ? DrawLayers[LayerRightBeforeNewLayer.GetValue()].View : nil]; View = CreateNewMetalView(false, NSWindowAbove, NativeView, LayerRange); } else { View = CreateNewMetalView(NewNativeLayer == std::numeric_limits<int32>::min(), NSWindowAbove, LayerRightBeforeNewLayer.IsSet() ? DrawLayers[LayerRightBeforeNewLayer.GetValue()].View : nil, LayerRange); } DrawLayers.Add(NewNativeLayer, DrawLayer { .BackBuffer = {nullptr, nullptr}, .Drawable = nullptr, .View = View }); DrawLayers.KeySort([](int32 A, int32 B) { return A > B; }); for(size_t i = 0; LayerRanges.Num() > i; ++i) { if(DrawLayers.Contains(LayerRanges[i].Min)) { DrawLayers[LayerRanges[i].Min].View.LayerRange = LayerRanges[i]; } } })
424 Вызывает Resize(SizeX, SizeY, bIsFullScreen, Format, bWaitForRenderingThread)
```

<a id="sym-1169447"></a>

## FMetalViewport::CreateNativeLayer::__anon9d39b7cc0302

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 410 · function

```
FMetalViewport::CreateNativeLayer::__anon9d39b7cc0302(int32 A, int32 B)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — []
411 Возвращает A > B
```

<a id="sym-1169448"></a>

## FMetalViewport::SetDefaultNativeLayer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 429 · function

```
void FMetalViewport::SetDefaultNativeLayer(int32 NativeLayer)
```

Выполняет присваивание DefaultNativeLayer из NativeLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–432

```
431 Записывает в DefaultNativeLayer значение NativeLayer
```

<a id="sym-1169449"></a>

## FMetalViewport::GetViewportIndex

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 435 · function

```
uint32 FMetalViewport::GetViewportIndex(EMetalViewportAccessFlag Accessor) const
```

AST · строки 435–454

```
437 Выбор ветви — switch(Accessor)
439   Ветка EMetalViewportAccessRHI
440     Вызывает check(IsInParallelRenderingThread())
442   Ветка EMetalViewportAccessDisplayLink
443     Возвращает (GRHISupportsRHIThread && IsRunningRHIInSeparateThread()) ? EMetalViewportAccessRHI : EMetalViewportAccessRenderer
444   Ветка EMetalViewportAccessRenderer
445     Вызывает check(IsInRenderingThread())
446     Возвращает Accessor
447   Ветка EMetalViewportAccessGame
448     Вызывает check(IsInGameThread())
449     Возвращает EMetalViewportAccessRenderer
450   Ветка default
451     Вызывает check(false)
452     Возвращает EMetalViewportAccessRenderer
```

<a id="sym-1169450"></a>

## FMetalViewport::GetBackingSlateWindow

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 457 · function

```
TSharedPtr<SWindow> FMetalViewport::GetBackingSlateWindow()
```

AST · строки 457–479

```
459 Объявляет — TSharedPtr<SWindow> BackingSlateWindowStrong = BackingSlateWindow.Pin();
461 Если (!BackingSlateWindowStrong.IsValid() && MacApplication)
463   Объявляет — TSharedPtr<FMacWindow> Window = MacApplication->FindWindowByNSWindow(WindowHandle);
465   Если (Window.IsValid())
467     Перебор — for(TSharedRef<SWindow>& SlateWindow : FSlateApplication::Get().GetInteractiveTopLevelWindows())
469       Если (Window == SlateWindow->GetNativeWindow())
471         Записывает в BackingSlateWindow значение SlateWindow
472         Возвращает SlateWindow
478 Возвращает BackingSlateWindowStrong
```

<a id="sym-1169451"></a>

## FMetalViewport::ResizeBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 482 · function

```
void FMetalViewport::ResizeBackBuffer(int32 DrawLayerKey,uint32 Index,uint32 InSizeX,uint32 InSizeY,EPixelFormat InFormat)
```

AST · строки 482–511

```
485 Объявляет — TRefCountPtr<FMetalSurface> NewBackBuffer;
487 Объявляет — FString BackBufferName = FString::Printf(TEXT("BackBuffer-%d"), DrawLayerKey);
489 Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(*BackBufferName, InSizeX, InSizeY, InFormat) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable);
494 Если (!GMetalSupportsIntermediateBackBuffer)
496   Вызывает CreateDesc.AddFlags(ETextureCreateFlags::Presentable)
499 Вызывает CreateDesc.SetInitialState(RHIGetDefaultResourceState(CreateDesc.Flags, false))
501 Записывает в NewBackBuffer значение new FMetalSurface(Device, FMetalTextureCreateDesc(Device, CreateDesc))
502 Записывает в NewBackBuffer->Viewport значение this
504 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
505   Записывает в DrawLayers[DrawLayerKey].BackBuffer[Index] значение NewBackBuffer
506   Записывает в DrawLayers[DrawLayerKey].BackBuffer[EMetalViewportAccessRHI] значение DrawLayers[DrawLayerKey].BackBuffer[Index]
507   Ветка препроцессора — #else
508     Записывает в BackBuffer[Index] значение NewBackBuffer
509     Записывает в BackBuffer[EMetalViewportAccessRHI] значение BackBuffer[Index]
```

<a id="sym-1169452"></a>

## ResizeMetalLayer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 514 · function

```
void ResizeMetalLayer(CAMetalLayer * MetalLayer,MTL::PixelFormat MetalFormat,bool bUseHDR,uint32 InSizeX,uint32 InSizeY)
```

AST · строки 514–528

```
517 Записывает в MetalLayer.drawableSize значение CGSizeMake(InSizeX, InSizeY)
519 Если (MetalFormat != (MTL::PixelFormat)MetalLayer.pixelFormat)
521   Записывает в MetalLayer.pixelFormat значение (MTLPixelFormat)MetalFormat
524 Если (bUseHDR != MetalLayer.wantsExtendedDynamicRangeContent)
526   Записывает в MetalLayer.wantsExtendedDynamicRangeContent значение bUseHDR
```

<a id="sym-1169453"></a>

## FMetalViewport::Resize

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 531 · function

```
void FMetalViewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InFormat,bool bWaitForRenderingThread)
```

AST с фрагментами · строки 531–660

```
533 Записывает в bIsFullScreen значение bInIsFullscreen
534 Объявляет — uint32 Index = GetViewportIndex(EMetalViewportAccessGame);
536 Объявляет — bool bUseHDR = GRHISupportsHDROutput && InFormat == GRHIHDRDisplayOutputFormat;
538 Объявляет — MTL::PixelFormat MetalFormat = (MTL::PixelFormat)GPixelFormats[InFormat].PlatformFormat;
540 Вызывает ENQUEUE_RENDER_COMMAND(FlushPendingRHICommands)( [Viewport = this](FRHICommandListImmediate& RHICmdList) { GRHICommandList.GetImmediateCommandList().SubmitAndBlockUntilGPUIdle(); })
546 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
547   Объявляет — bool bNeedToReleaseBackBuffer = true;
548   Ветка препроцессора — #else
549     Объявляет — bool bNeedToReleaseBackBuffer = IsValidRef(BackBuffer[Index]) && InFormat != BackBuffer[Index]->GetFormat();
552 Если (bNeedToReleaseBackBuffer)
555   Вызывает AddRef()
556   Вызывает ENQUEUE_RENDER_COMMAND(FlushPendingRHICommands)( [Viewport = this](FRHICommandListImmediate& RHICmdList) { #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT for(auto& DrawLayer : Viewport->DrawLayers) { Viewport->ReleaseDrawable(DrawLayer.Key); } #else Viewport->ReleaseDrawable(std::numeric_limits<int32>::min()); #endif Viewport->Release(); })
572 Если (bWaitForRenderingThread)
575   Объявляет — FRenderCommandFence Fence;
576   Вызывает Fence.BeginFence()
577   Вызывает Fence.Wait()
580 Ветка препроцессора — #if PLATFORM_MAC
581   Объявляет — float WindowScaleDPIFactor = 1.0f;
582   Если (WindowHandle)
584     Записывает в WindowScaleDPIFactor значение MacApplication->FindWindowByNSWindow(WindowHandle)->GetDPIScaleFactor()
587   Объявляет — float ContentScaleFactor = FSlateApplication::Get().GetApplicationScale() * WindowScaleDPIFactor;
589   Записывает в SizeX значение ContentScaleFactor * InSizeX
590   Записывает в SizeY значение ContentScaleFactor * InSizeY
592   Вызывает MainThreadCall(^ { #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT for(TPair<int32, DrawLayer>& DrawLayer : DrawLayers) { ResizeMetalLayer((CAMetalLayer*)DrawLayer.Value.View.layer, MetalFormat, bUseHDR, InSizeX, InSizeY); } #else ResizeMetalLayer((CAMetalLayer*)[View layer], MetalFormat, bUseHDR, InSizeX, InSizeY); #endif })
604   Ветка препроцессора — #else
611     Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
612       Объявляет — __block UIInterfaceOrientationMask CachedOrientationMask;
615     Вызывает dispatch_sync(dispatch_get_main_queue(), ^{ IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; FIOSView* IOSView = AppDelegate.IOSView; CAMetalLayer* MetalLayer = (CAMetalLayer*) IOSView.layer; if (MetalFormat != (MTL::PixelFormat) MetalLayer.pixelFormat) { MetalLayer.pixelFormat = (MTLPixelFormat) MetalFormat; } [IOSView UpdateRenderWidth:InSizeX andHeight:InSizeY]; #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS CachedOrientationMask = [IOSAppDelegate GetMaskFromUIInterfaceOrientation:(FIOSApplication::CachedOrientation)]; #endif })
634     Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
635       Записывает в SizeX значение InSizeX
636       Записывает в SizeY значение InSizeY
637       Ветка препроцессора — #if PLATFORM_IOS
638         Записывает в Format значение InFormat
639         Записывает в OrientationMask значение CachedOrientationMask
640         Ветка препроцессора — #if IOS_ROTATION_DEBUG_LOGGING
641           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] FMetalViewport::Resize: OrientationMask %d"), OrientationMask)
649 Объявляет — FScopeLock Lock(&Mutex);
651 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
652   Перебор — for(TPair<int32, DrawLayer>& DrawLayer : DrawLayers)
654     Вызывает ResizeBackBuffer(DrawLayer.Key, Index, InSizeX, InSizeY, InFormat)
656   Ветка препроцессора — #else
657     Вызывает ResizeBackBuffer(std::numeric_limits<int32>::min(), Index, InSizeX, InSizeY, InFormat)
```

<a id="sym-1169454"></a>

## FMetalViewport::Resize::__anon9d39b7cc0402

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 542 · function

```
FMetalViewport::Resize::__anon9d39b7cc0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [Viewport = this]
543 Вызывает GRHICommandList.GetImmediateCommandList().SubmitAndBlockUntilGPUIdle()
```

<a id="sym-1169455"></a>

## FMetalViewport::Resize::__anon9d39b7cc0502

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 558 · function

```
FMetalViewport::Resize::__anon9d39b7cc0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 558–569

```
557 Захват лямбды — [Viewport = this]
559 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
560   Перебор — for(auto& DrawLayer : Viewport->DrawLayers)
562     Вызывает Viewport->ReleaseDrawable(DrawLayer.Key)
564   Ветка препроцессора — #else
565     Вызывает Viewport->ReleaseDrawable(std::numeric_limits<int32>::min())
568 Вызывает Viewport->Release()
```

<a id="sym-1169456"></a>

## FMetalViewport::GetBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 662 · function

```
TRefCountPtr<FMetalSurface> FMetalViewport::GetBackBuffer(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex) const
```

AST · строки 662–678

```
665 Объявляет — FScopeLock Lock(&Mutex);
666 Объявляет — uint32 Index = GetViewportIndex(Accessor);
668 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
669   Объявляет — int32 DrawLayerIndexValue = DrawLayerIndex.IsSet() ? DrawLayerIndex.GetValue() : DefaultNativeLayer;
671   Вызывает check(DrawLayers.Contains(DrawLayerIndexValue))
672   Вызывает check(IsValidRef(DrawLayers[DrawLayerIndexValue].BackBuffer[Index]))
673   Возвращает DrawLayers[DrawLayerIndexValue].BackBuffer[Index]
674   Ветка препроцессора — #else
675     Вызывает check(IsValidRef(BackBuffer[Index]))
676     Возвращает BackBuffer[Index]
```

<a id="sym-1169457"></a>

## FMetalViewport::GetDrawableInternal

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 686 · function

```
@end CA::MetalDrawable * FMetalViewport::GetDrawableInternal(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex,bool bLockAlreadyAcquired)
```

AST с фрагментами · строки 686–805

```
689 Объявляет — int32 DrawLayerIndexValue = DrawLayerIndex.IsSet() ? DrawLayerIndex.GetValue() : DefaultNativeLayer;
691 Объявляет — TUniquePtr<FScopeLock> Lock;
693 Если (!bLockAlreadyAcquired)
695   Записывает в Lock значение MakeUnique<FScopeLock>(&Mutex)
698 Ветка препроцессора — #if PLATFORM_VISIONOS
700   Если (SwiftLayer != nullptr)
702     Возвращает nullptr
706 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
707   Если (!DrawLayers.Contains(DrawLayerIndexValue))
709     Вызывает UE_LOGF(LogMetal, Warning, "Couldn't find DrawLayer with index %d in Metal Viewport %p", DrawLayerIndexValue, this)
710     Возвращает nullptr
713   Объявляет — TRefCountPtr<FMetalSurface> BackBufferPtr = DrawLayers[DrawLayerIndexValue].BackBuffer[GetViewportIndex(Accessor)];
714   Объявляет — CA::MetalDrawable* Drawable = DrawLayers[DrawLayerIndexValue].Drawable;
715   Ветка препроцессора — #else
716     Объявляет — TRefCountPtr<FMetalSurface> BackBufferPtr = BackBuffer[GetViewportIndex(Accessor)];
719 Если (BackBufferPtr == nullptr)
721   Вызывает UE_LOGF(LogMetal, Warning, "BackBufferPtr is null with layer %d in Metal Viewport %p", DrawLayerIndexValue, this)
722   Возвращает nullptr
726 Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalMakeDrawableTime)
727 Если (!Drawable || (Drawable->texture()->width() != BackBufferPtr->GetSizeX() || Drawable->texture()->height() != BackBufferPtr->GetSizeY()))
731   Если (Drawable != nullptr)
733     Вызывает Drawable->release()
734     Записывает в Drawable значение nullptr
737   Операция — MTL_SCOPED_AUTORELEASE_POOL
739   Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
741   Ветка препроцессора — #if PLATFORM_MAC
742     Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
743       Объявляет — CA::MetalLayer* CurrentLayer = (__bridge CA::MetalLayer*)[DrawLayers[DrawLayerIndexValue].View layer]; #else CA::MetalLayer* CurrentLayer = (__bridge CA::MetalLayer*)[View layer];
748     Фрагмент с неоднозначным синтаксисом — if (GMetalNonBlockingPresent == 0 || [((id<CAMetalLayerSPI>)CurrentLayer) isDrawableAvailable]) { Drawable = CurrentLayer ? CurrentLayer->nextDrawable() : nullptr; }
753     Ветка препроцессора — #if METAL_DEBUG_OPTIONS
754       Если (Drawable)
756         Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
757           Объявляет — TRefCountPtr<FMetalSurface> CurrentBackBuffer = DrawLayers[DrawLayerIndexValue].BackBuffer[GetViewportIndex(Accessor)];
758           Ветка препроцессора — #else
759             Объявляет — TRefCountPtr<FMetalSurface> CurrentBackBuffer = BackBuffer[GetViewportIndex(Accessor)];
762         Объявляет — CGSize Size = Drawable->layer()->drawableSize();
763         Если ((Size.width != CurrentBackBuffer->GetSizeX() || Size.height != CurrentBackBuffer->GetSizeY()))
765           Вызывает UE_LOGF(LogMetal, Display, "Viewport Size Mismatch: Drawable W:%f H:%f, Viewport W:%u H:%u", Size.width, Size.height, CurrentBackBuffer->GetSizeX(), CurrentBackBuffer->GetSizeY())
771     Ветка препроцессора — #else // PLATFORM_MAC
772       Объявляет — CGSize Size;
773       Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
774       Тело цикла — do
776         Записывает в Drawable значение (__bridge CA::MetalDrawable*)[AppDelegate.IOSView MakeDrawable]; if (Drawable != nullptr) { Size.width = Drawable->texture()->width(); Size.height = Drawable->texture()->height(); }
782         Операция — else { FPlatformProcess::SleepNoStats(0.001f); }
774       Условие продолжения — (Drawable == nullptr || Size.width != BackBuffer[GetViewportIndex(Accessor)]->GetSizeX() || Size.height != BackBuffer[GetViewportIndex(Accessor)]->GetSizeY())
794   Если (Drawable != nullptr)
796     Вызывает Drawable->retain()
800 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
801   Записывает в DrawLayers[DrawLayerIndexValue].Drawable значение Drawable
804 Возвращает Drawable
```

<a id="sym-1169458"></a>

## FMetalViewport::GetDrawable

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 807 · function

```
CA::MetalDrawable * FMetalViewport::GetDrawable(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex)
```

Возвращает результат GetDrawableInternal с аргументами Accessor, DrawLayerIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–811

```
810 Возвращает GetDrawableInternal(Accessor, DrawLayerIndex, false)
```

<a id="sym-1169459"></a>

## FMetalViewport::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 813 · function

```
MTL::Texture * FMetalViewport::GetDrawableTexture(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex)
```

AST с фрагментами · строки 813–873

```
815 Объявляет — FScopeLock Lock(&Mutex);
816 Объявляет — int32 DrawLayerIndexValue = DrawLayerIndex.IsSet() ? DrawLayerIndex.GetValue() : DefaultNativeLayer;
817 Объявляет — CA::MetalDrawable* CurrentDrawable = GetDrawableInternal(Accessor, DrawLayerIndexValue, true);
819 Если (CurrentDrawable == nullptr)
821   Вызывает UE_LOGF(LogMetal, Warning, "CurrentDrawable is null with layer %d in Metal Viewport %p", DrawLayerIndexValue, this)
822   Возвращает nullptr
825 Объявляет — uint32 Index = GetViewportIndex(Accessor);
827 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
828   Операция — MTL_SCOPED_AUTORELEASE_POOL
830   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
831     Объявляет — CAMetalLayer* CurrentLayer = (CAMetalLayer*)[DrawLayers[DrawLayerIndexValue].View layer]; TRefCountPtr<FMetalSurface> BackBufferPtr = DrawLayers[DrawLayerIndexValue].BackBuffer[Index];
833     Ветка препроцессора — #else
834       Ветка препроцессора — #if PLATFORM_MAC
835         Объявляет — CAMetalLayer* CurrentLayer = (CAMetalLayer*)[View layer]; #else CAMetalLayer* CurrentLayer = (CAMetalLayer*)[[IOSAppDelegate GetDelegate].IOSView layer]; #endif TRefCountPtr<FMetalSurface> BackBufferPtr = BackBuffer[Index];
842       Если (BackBufferPtr == nullptr)
844         Вызывает UE_LOGF(LogMetal, Warning, "BackBufferPtr is null with layer %d in Metal Viewport %p", DrawLayerIndexValue, this)
845         Возвращает nullptr
848       Объявляет — CGSize Size = CurrentLayer.drawableSize;
849       Объявляет — CGSize ViewportSize = CGSizeMake(BackBufferPtr->GetSizeX(), BackBufferPtr->GetSizeY());
850       Если (CurrentDrawable->texture()->width() != ViewportSize.width || CurrentDrawable->texture()->height() != ViewportSize.height)
853         Вызывает UE_LOGF(LogMetal, Display, "Viewport Size Mismatch: Drawable W:%f H:%f, Texture W:%llu H:%llu, Viewport W:%f H:%f, layer frame W:%f, H:%f", Size.width, Size.height, CurrentDrawable->texture()->height(), CurrentDrawable->texture()->height(), ViewportSize.width, ViewportSize.height, CurrentLayer.frame.size.width, CurrentLayer.frame.size.height)
858         Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
859           Записывает в DrawLayers[DrawLayerIndexValue].View.frame.size значение ViewportSize
864   Объявляет — MTL::Texture* ReturnValue = CurrentDrawable->texture();
865   Если (ReturnValue == nullptr)
867     Вызывает UE_LOGF(LogMetal, Warning, "Drawable has no backing texture in Metal Viewport %p", this)
870   Записывает в DrawableTextures[Index] значение ReturnValue
872   Возвращает ReturnValue
```

<a id="sym-1169460"></a>

## FMetalViewport::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 875 · function

```
MTL::Texture * FMetalViewport::GetDrawableTexture(EMetalViewportAccessFlag Accessor,FMetalSurface * SurfaceWithDrawLayer)
```

AST · строки 875–893

```
877 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
878   Перебор — for(TPair<int32, DrawLayer> &DrawLayer : DrawLayers)
880     Цикл — for(int i = 0; 2 > i; ++i)
882       Если (SurfaceWithDrawLayer == DrawLayer.Value.BackBuffer[i])
884         Возвращает GetDrawableTexture(Accessor, DrawLayer.Key)
889   Возвращает nullptr
890   Ветка препроцессора — #else
891     Возвращает GetDrawableTexture(Accessor, TOptional<int32>(std::numeric_limits<int32>::min()))
```

<a id="sym-1169461"></a>

## FMetalViewport::GetCurrentTexture

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 895 · function

```
MTL::Texture * FMetalViewport::GetCurrentTexture(EMetalViewportAccessFlag Accessor)
```

AST · строки 895–899

```
897 Объявляет — uint32 Index = GetViewportIndex(Accessor);
898 Возвращает DrawableTextures[Index]
```

<a id="sym-1169462"></a>

## FMetalViewport::ReleaseDrawable

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 901 · function

```
void FMetalViewport::ReleaseDrawable(int32 DrawLayerKey)
```

AST · строки 901–928

```
903 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
904   Объявляет — TRefCountPtr<FMetalSurface> BackBufferTexture = DrawLayers[DrawLayerKey].BackBuffer[GetViewportIndex(EMetalViewportAccessRHI)];
905   Объявляет — CA::MetalDrawable* Drawable = DrawLayers[DrawLayerKey].Drawable;
906   Ветка препроцессора — #else
907     Объявляет — TRefCountPtr<FMetalSurface> BackBufferTexture = BackBuffer[GetViewportIndex(EMetalViewportAccessRHI)];
911 Если (Drawable != nullptr)
913   Вызывает Drawable->release()
914   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
915     Записывает в DrawLayers[DrawLayerKey].Drawable значение nullptr
916     Ветка препроцессора — #else
917       Записывает в Drawable значение nullptr
921 Если (!GMetalSupportsIntermediateBackBuffer)
923   Если (IsValidRef(BackBufferTexture))
925     Вызывает BackBufferTexture->ReleaseDrawableTexture()
```

<a id="sym-1169463"></a>

## FMetalViewport::ReleaseDrawable

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 930 · function

```
void FMetalViewport::ReleaseDrawable()
```

AST · строки 930–940

```
932 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
933   Перебор — for(TPair<int32, DrawLayer>& DrawLayer : DrawLayers)
935     Вызывает ReleaseDrawable(DrawLayer.Key)
937   Ветка препроцессора — #else
938     Вызывает ReleaseDrawable(std::numeric_limits<int32>::min())
```

<a id="sym-1169464"></a>

## FMetalViewport::GetWindow

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 943 · function

```
NSWindow * FMetalViewport::GetWindow() const
```

AST с фрагментами · строки 943–950

```
945 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
946   Возвращает [DrawLayers[std::numeric_limits<int32>::min()].View window]
947   Ветка препроцессора — #else
948     Возвращает [View window]
```

<a id="sym-1169465"></a>

## FMetalViewport::GetCommittedDrawableToPresent

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 954 · function

```
FMetalViewport::CommittedDrawable FMetalViewport::GetCommittedDrawableToPresent(int32 DrawLayer,FMetalCommandBuffer * CommandBuffer,bool & bLayersToDraw,FMetalView ** TheView)
```

AST · строки 954–1007

```
961 Объявляет — CA::MetalDrawable* LocalDrawable = GetDrawable(EMetalViewportAccessDisplayLink, DrawLayer);
962 Вызывает LocalDrawable->retain()
963 Объявляет — MTL::Texture* DrawableTexture = GetDrawableTexture(EMetalViewportAccessDisplayLink, DrawLayer);
965 Если (DrawableTexture)
967   Вызывает check(CommandBuffer)
969   Если (GMetalSupportsIntermediateBackBuffer)
971     Объявляет — TRefCountPtr<FMetalSurface> Texture = GetBackBuffer(EMetalViewportAccessRHI, DrawLayer);
972     Вызывает check(IsValidRef(Texture))
974     Объявляет — MTLTexturePtr Src = Texture->Texture;
975     Объявляет — MTLTexturePtr Dst = NS::RetainPtr(DrawableTexture);
977     Объявляет — NS::UInteger Width = FMath::Min(Src->width(), Dst->width());
978     Объявляет — NS::UInteger Height = FMath::Min(Src->height(), Dst->height());
980     Объявляет — MTLBlitCommandEncoderPtr Encoder = NS::RetainPtr(CommandBuffer->GetMTLCmdBuffer()->blitCommandEncoder());
981     Вызывает check(Encoder)
983     Вызывает Encoder->copyFromTexture(Src.get(), 0, 0, MTL::Origin(0, 0, 0), MTL::Size(Width, Height, 1), Dst.get(), 0, 0, MTL::Origin(0, 0, 0))
984     Вызывает Encoder->endEncoding()
986     Вызывает LocalDrawable->release()
987     Записывает в LocalDrawable значение nullptr
990   Если (!bLayersToDraw)
992     Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
993       Вызывает check(*TheView == nullptr)
994       Записывает в *TheView значение DrawLayers[DrawLayer].View
998   Записывает в bLayersToDraw значение true
1001 Возвращает CommittedDrawable { .Drawable = LocalDrawable, .Texture = DrawableTexture, .Key = DrawLayer }
```

<a id="sym-1169466"></a>

## FMetalViewport::PresentDrawLayers

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1009 · function

```
void FMetalViewport::PresentDrawLayers(FMetalCommandBuffer * CommandBuffer)
```

AST с фрагментами · строки 1009–1107

```
1011 Вызывает FPlatformAtomics::InterlockedDecrement(&FrameAvailable)
1012 Объявляет — bool bLayersToDraw = false;
1014 Объявляет — TArray<CommittedDrawable> CommittedDrawables;
1016 Ветка препроцессора — #if PLATFORM_MAC
1017   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
1018     Объявляет — FMetalView* TheView = nullptr;
1019     Ветка препроцессора — #else
1020       Объявляет — FMetalView* TheView = View;
1024 Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
1025   Перебор — for(TPair<int32, DrawLayer> &DrawLayer : DrawLayers)
1027     Вызывает CommittedDrawables.Add(GetCommittedDrawableToPresent(DrawLayer.Key, CommandBuffer, bLayersToDraw, &TheView))
1030   Ветка препроцессора — #else
1031     Объявляет — CA::MetalDrawable* LocalDrawable = GetDrawable(EMetalViewportAccessDisplayLink);
1032     Вызывает LocalDrawable->retain()
1034     Вызывает CommittedDrawables.Add(GetCommittedDrawableToPresent(std::numeric_limits<int32>::min(), CommandBuffer, bLayersToDraw))
1037 Если (!bLayersToDraw)
1039   Завершает вызов без значения
1042 Объявляет — dispatch_semaphore_t& FrameSemaphore = Device.GetFrameSemaphore();
1043 Вызывает dispatch_retain(FrameSemaphore)
1045 Ветка препроцессора — #if PLATFORM_MAC
1046   Фрагмент с неоднозначным синтаксисом — MTL::HandlerFunction CommandBufferHandler = [TheView, CommittedDrawables, FrameSemaphore](MTL::CommandBuffer* cmd_buf)
1047   Ветка препроцессора — #else
1048     Объявляет — MTL::HandlerFunction CommandBufferHandler = [CommittedDrawables, FrameSemaphore](MTL::CommandBuffer* cmd_buf) #endif { dispatch_semaphore_signal(FrameSemaphore); dispatch_release(FrameSemaphore); for(CommittedDrawable CommittedDrawableInstance : CommittedDrawables) { if(CommittedDrawableInstance.Texture && CommittedDrawableInstance.Drawable) { CommittedDrawableInstance.Drawable->release(); } } #if PLATFORM_MAC MainThreadCall(^{ FCocoaWindow* Window = (FCocoaWindow*)[TheView window]; [Window startRendering]; }, false); #endif };
1069     Ветка препроцессора — #if PLATFORM_MAC // Mac needs the older way to present otherwise we end up with bad behaviour of the completion handlers that causes GPU timeouts.
1070       Объявляет — MTL::HandlerFunction ScheduledHandler = [CommittedDrawables](MTL::CommandBuffer*) { int DrawablesPresented = 0; for(CommittedDrawable CommittedDrawableInstance : CommittedDrawables) { if(CommittedDrawableInstance.Texture && CommittedDrawableInstance.Drawable) { CommittedDrawableInstance.Drawable->present(); ++DrawablesPresented; } } };
1083       Вызывает CommandBuffer->GetMTLCmdBuffer()->addCompletedHandler(CommandBufferHandler)
1084       Вызывает CommandBuffer->GetMTLCmdBuffer()->addScheduledHandler(ScheduledHandler)
1086       Ветка препроцессора — #else // PLATFORM_MAC
1087         Вызывает CommandBuffer->GetMTLCmdBuffer()->addCompletedHandler(CommandBufferHandler)
1090         Объявляет — uint32 FramePace = FPlatformRHIFramePacer::GetFramePace();
1091         Объявляет — float MinPresentDuration = FramePace ? (1.0f / (float)FramePace) : 0.0f;
1094         Если (MinPresentDuration && GEnablePresentPacing)
1096           Вызывает CommandBuffer->GetMTLCmdBuffer()->presentDrawableAfterMinimumDuration(LocalDrawable, 1.0f/(float)FramePace)
1098         Иначе
1100           Вызывает CommandBuffer->GetMTLCmdBuffer()->presentDrawable(LocalDrawable)
1106     Вызывает dispatch_semaphore_wait(Device.GetFrameSemaphore(), DISPATCH_TIME_FOREVER)
```

<a id="sym-1169467"></a>

## FMetalViewport::PresentDrawLayers::__anon9d39b7cc0602

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1050 · function

```
FMetalViewport::PresentDrawLayers::__anon9d39b7cc0602(MTL::CommandBuffer* cmd_buf)
```

Лямбда AST с фрагментами · строки 1050–1067

```
1048 Захват лямбды — [CommittedDrawables, FrameSemaphore]
1051 Вызывает dispatch_semaphore_signal(FrameSemaphore)
1052 Вызывает dispatch_release(FrameSemaphore)
1054 Перебор — for(CommittedDrawable CommittedDrawableInstance : CommittedDrawables)
1056   Если (CommittedDrawableInstance.Texture && CommittedDrawableInstance.Drawable)
1058     Вызывает CommittedDrawableInstance.Drawable->release()
1061 Ветка препроцессора — #if PLATFORM_MAC
1062   Вызывает MainThreadCall(^{ FCocoaWindow* Window = (FCocoaWindow*)[TheView window]; [Window startRendering]; }, false)
```

<a id="sym-1169468"></a>

## FMetalViewport::PresentDrawLayers::__anon9d39b7cc0702

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1071 · function

```
FMetalViewport::PresentDrawLayers::__anon9d39b7cc0702(MTL::CommandBuffer*)
```

Лямбда AST · строки 1071–1081

```
1070 Захват лямбды — [CommittedDrawables]
1072 Объявляет — int DrawablesPresented = 0;
1073 Перебор — for(CommittedDrawable CommittedDrawableInstance : CommittedDrawables)
1075   Если (CommittedDrawableInstance.Texture && CommittedDrawableInstance.Drawable)
1077     Вызывает CommittedDrawableInstance.Drawable->present()
1078     Операция — ++DrawablesPresented
```

<a id="sym-1169469"></a>

## FMetalViewport::Present

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1109 · function

```
void FMetalViewport::Present(FMetalCommandBuffer * CommandBuffer,bool bLockToVsync)
```

AST с фрагментами · строки 1109–1168

```
1111 Объявляет — FScopeLock Lock(&Mutex);
1113 Ветка препроцессора — #if PLATFORM_MAC
1114   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
1115     Объявляет — NSNumber* ScreenId = [DrawLayers[std::numeric_limits<int32>::min()].View.window.screen.deviceDescription
1115     Операция — objectForKey:@"NSScreenNumber"];
1116     Ветка препроцессора — #else
1117       Операция — NSNumber* ScreenId = [View.window.screen.deviceDescription
1117       Операция — objectForKey:@"NSScreenNumber"];
1119   Записывает в DisplayID значение ScreenId.unsignedIntValue
1121   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
1122     Перебор — for(TPair<int32, DrawLayer>& DrawLayer : DrawLayers)
1124       Объявляет — FCAMetalLayer* CurrentLayer = (FCAMetalLayer*)[DrawLayer.Value.View layer]; CurrentLayer.displaySyncEnabled = bLockToVsync || (!(IsRunningGame() && bIsFullScreen));
1127     Ветка препроцессора — #else
1128       Объявляет — FCAMetalLayer* CurrentLayer = (FCAMetalLayer*)[View layer]; CurrentLayer.displaySyncEnabled = bLockToVsync || (!(IsRunningGame() && bIsFullScreen));
1134 Ветка препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
1135   Объявляет — extern bool GIOSDelayRotationUntilPresent;
1136   Если (GIOSDelayRotationUntilPresent)
1139     Если (OrientationMask != OldOrientationMask)
1141       Записывает в OldOrientationMask значение OrientationMask
1143       Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
1144       Объявляет — uint32 ViewportSizeX = SizeX;
1145       Объявляет — uint32 ViewportSizeY = SizeY;
1146       Объявляет — UIInterfaceOrientationMask ViewportOrientationMask = OrientationMask;
1149       Вызывает dispatch_sync(dispatch_get_main_queue(), ^{ [AppDelegate.IOSController notifyPresentAfterRotateOrientationMask:ViewportOrientationMask withSizeX:ViewportSizeX withSizeY:ViewportSizeY]; })
1156 Вызывает FPlatformAtomics::InterlockedExchange(&FrameAvailable, 1)
1158 Ветка препроцессора — #if !PLATFORM_MAC
1159   Объявляет — uint32 FramePace = FPlatformRHIFramePacer::GetFramePace();
1160   Объявляет — float MinPresentDuration = FramePace ? (1.0f / (float)FramePace) : 0.0f;
1162 Объявляет — bool bIsInLiveResize = false;
1164 Если (FrameAvailable > 0)
1166   Вызывает PresentDrawLayers(CommandBuffer)
```

<a id="sym-1169470"></a>

## FMetalViewport::GetDrawableImmersiveTextures

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1171 · function

```
void FMetalViewport::GetDrawableImmersiveTextures(EMetalViewportAccessFlag Accessor,cp_drawable_t SwiftDrawable,MTL::Texture * & OutColorTexture,MTL::Texture * & OutDepthTexture)
```

AST с фрагментами · строки 1171–1182

```
1173 Вызывает check(SwiftDrawable != nullptr)
1176 Объявляет — uint32 Index = GetViewportIndex(Accessor);
1177 Объявляет — uint32 TextureCount = cp_drawable_get_texture_count(SwiftDrawable);
1178 Вызывает check(TextureCount = 1)
1179 Записывает в OutColorTexture значение (__bridge MTL::Texture*)cp_drawable_get_color_texture(SwiftDrawable, 0)
1180 Записывает в OutDepthTexture значение (__bridge MTL::Texture*)cp_drawable_get_depth_texture(SwiftDrawable, 0)
1181 Записывает в DrawableTextures[Index] значение OutColorTexture
```

<a id="sym-1169471"></a>

## FMetalViewport::PresentImmersive

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1185 · function

```
void FMetalViewport::PresentImmersive(const MetalRHIVisionOS::PresentImmersiveParams & VisionOSParams)
```

AST с фрагментами · строки 1185–1281

```
1189 Если (VisionOSParams.PresentChoice == MetalRHIVisionOS::EPresentChoice::DoNotPresent)
1191   Объявляет — FScopeLock Lock(&Mutex);
1193   Объявляет — dispatch_semaphore_t& FrameSemaphore = Device.GetFrameSemaphore();
1194   Вызывает dispatch_semaphore_signal(FrameSemaphore)
1195   Завершает вызов без значения
1198 Вызывает check(SwiftLayer)
1199 Вызывает check(VisionOSParams.SwiftFrame)
1201 Вызывает check(VisionOSParams.RHICommandContext)
1202 Объявляет — FMetalRHICommandContext& Context = *static_cast<FMetalRHICommandContext*>(VisionOSParams.RHICommandContext);
1204 Объявляет — FScopeLock Lock(&Mutex);
1206 Объявляет — TRefCountPtr<FMetalSurface> MyLastCompleteFrame = GetMetalSurfaceFromRHITexture(VisionOSParams.Texture);
1207 Объявляет — TRefCountPtr<FMetalSurface> MyLastCompleteDepth = GetMetalSurfaceFromRHITexture(VisionOSParams.Depth);
1209 Если (VisionOSParams.SwiftDrawable)
1211   Объявляет — MTL::Texture* DrawableTextureParam = nullptr;
1212   Объявляет — MTL::Texture* DrawableDepthTextureParam = nullptr;
1213   Вызывает GetDrawableImmersiveTextures(EMetalViewportAccessDisplayLink, VisionOSParams.SwiftDrawable, DrawableTextureParam, DrawableDepthTextureParam)
1214   Объявляет — MTLTexturePtr DrawableTexture = NS::RetainPtr(DrawableTextureParam);
1215   Объявляет — MTLTexturePtr DrawableDepthTexture = NS::RetainPtr(DrawableDepthTextureParam);
1216   Если (DrawableTexture)
1220     Вызывает check(GMetalSupportsIntermediateBackBuffer)
1221     Если (GMetalSupportsIntermediateBackBuffer)
1224       Объявляет — TRefCountPtr<FMetalSurface> Texture = MyLastCompleteFrame;
1225       Вызывает check(IsValidRef(Texture))
1226       Объявляет — MTLTexturePtr Src = Texture->Texture;
1227       Объявляет — MTLTexturePtr& Dst = DrawableTexture;
1229       Объявляет — NSUInteger Width = FMath::Min(Src->width(), Dst->width());
1230       Объявляет — NSUInteger Height = FMath::Min(Src->height(), Dst->height());
1232       Вызывает Context.CopyFromTextureToTexture(Src.get(), 0, 0, MTL::Origin(0, 0, 0), MTL::Size(Width, Height, 1), Dst.get(), 0, 0, MTL::Origin(0, 0, 0))
1236       Объявляет — TRefCountPtr<FMetalSurface> Texture = MyLastCompleteDepth;
1237       Вызывает check(IsValidRef(Texture))
1238       Объявляет — MTLTexturePtr Src = Texture->Texture;
1239       Объявляет — MTLTexturePtr& Dst = DrawableDepthTexture;
1241       Объявляет — NS::UInteger Width = FMath::Min(Src->width(), Dst->width());
1242       Объявляет — NS::UInteger Height = FMath::Min(Src->height(), Dst->height());
1244       Вызывает Context.CopyFromTextureToTexture(Src.get(), 0, 0, MTL::Origin(0, 0, 0), MTL::Size(Width, Height, 1), Dst.get(), 0, 0, MTL::Origin(0, 0, 0))
1251   Вызывает Context.EndCommandBuffer()
1252   Вызывает Context.StartCommandBuffer()
1256   Объявляет — FMetalCommandBuffer* FinalCommandBuffer = Context.GetCurrentCommandBuffer();
1257   Вызывает cp_drawable_encode_present(VisionOSParams.SwiftDrawable, (__bridge id<MTLCommandBuffer>)FinalCommandBuffer->GetMTLCmdBuffer())
1260 Объявляет — FMetalCommandBuffer* FinalCommandBuffer = Context.GetCurrentCommandBuffer();
1260 Операция — ;
1263 Объявляет — dispatch_semaphore_t& FrameSemaphore = Device.GetFrameSemaphore();
1264 Вызывает dispatch_retain(FrameSemaphore)
1265 Объявляет — MTL::HandlerFunction CommandBufferHandler = [FrameSemaphore](MTL::CommandBuffer* cmd_buf) { dispatch_semaphore_signal(FrameSemaphore); dispatch_release(FrameSemaphore); };
1270 Вызывает FinalCommandBuffer->GetMTLCmdBuffer()->addCompletedHandler(CommandBufferHandler)
1273 Если (VisionOSParams.SwiftDrawable)
1275   Вызывает cp_frame_end_submission(VisionOSParams.SwiftFrame)
1279 Вызывает dispatch_semaphore_wait(Device.GetFrameSemaphore(), DISPATCH_TIME_FOREVER)
```

<a id="sym-1169472"></a>

## FMetalViewport::PresentImmersive::__anon9d39b7cc0802

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1266 · function

```
FMetalViewport::PresentImmersive::__anon9d39b7cc0802(MTL::CommandBuffer* cmd_buf)
```

Лямбда AST · строки 1266–1269

```
1265 Захват лямбды — [FrameSemaphore]
1267 Вызывает dispatch_semaphore_signal(FrameSemaphore)
1268 Вызывает dispatch_release(FrameSemaphore)
```

<a id="sym-1169473"></a>

## FMetalDynamicRHI::RHICreateViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1288 · function

```
FViewportRHIRef FMetalDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 1288–1293

```
1290 Операция — MTL_SCOPED_AUTORELEASE_POOL
1291 Вызывает check(IsInGameThread())
1292 Возвращает new FMetalViewport(*Device, WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1169474"></a>

## FMetalDynamicRHI::RHIResizeViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1295 · function

```
void FMetalDynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 1295–1300

```
1297 Операция — MTL_SCOPED_AUTORELEASE_POOL
1298 Вызывает check(IsInGameThread())
1299 Вызывает ResourceCast(ViewportRHI)->Resize(SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1169475"></a>

## FMetalDynamicRHI::RHITick

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1302 · function

```
void FMetalDynamicRHI::RHITick(float DeltaTime)
```

AST · строки 1302–1305

```
1304 Вызывает check( IsInGameThread() )
```

<a id="sym-1169476"></a>

## FMetalRHICommandContext::EndDrawingViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1311 · function

```
void FMetalRHICommandContext::EndDrawingViewport(FMetalViewport * Viewport,const FRHIPresentArgs & InPresentArgs)
```

AST · строки 1311–1363

```
1313 Операция — MTL_SCOPED_AUTORELEASE_POOL
1316 Объявляет — static bool const bOffscreenOnly = FParse::Param(FCommandLine::Get(), TEXT("MetalOffscreenOnly"));
1317 Если (InPresentArgs.bPresent && !bOffscreenOnly)
1319   Объявляет — bool bNeedNativePresent = true;
1320   Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_VISIONOS
1322     Объявляет — FRHICustomPresent* const CustomPresent = Viewport->GetCustomPresent();
1323     Если (CustomPresent != nullptr)
1325       Объявляет — int32 SyncInterval = 0;
1327       Вызывает SCOPE_CYCLE_COUNTER(STAT_MetalCustomPresentTime)
1328       Вызывает SetCustomPresentViewport(Viewport)
1329       Записывает в bNeedNativePresent значение CustomPresent->Present(Viewport, *this, SyncInterval)
1330       Вызывает SetCustomPresentViewport(nullptr)
1333       Если (!CurrentEncoder.GetCommandBuffer())
1335         Вызывает StartCommandBuffer()
1337       Объявляет — FMetalCommandBuffer* CurrentCommandBuffer = CurrentEncoder.GetCommandBuffer();
1338       Вызывает check(CurrentCommandBuffer && CurrentCommandBuffer->GetMTLCmdBuffer())
1340       Объявляет — MTL::HandlerFunction Handler = [CustomPresent](MTL::CommandBuffer*) { CustomPresent->PostPresent(); };
1344       Вызывает CurrentCommandBuffer->GetMTLCmdBuffer()->addScheduledHandler(Handler)
1348   Если (bNeedNativePresent)
1350     Объявляет — FMetalCommandBuffer* CommandBuffer = CurrentEncoder.GetCommandBuffer();
1351     Если (!CommandBuffer)
1353       Вызывает StartCommandBuffer()
1354       Записывает в CommandBuffer значение CurrentEncoder.GetCommandBuffer()
1356     Вызывает Viewport->Present(CommandBuffer, InPresentArgs.bLockToVsync)
1360 Вызывает Device.EndDrawingViewport(InPresentArgs)
1362 Вызывает Viewport->ReleaseDrawable()
```

<a id="sym-1169477"></a>

## FMetalRHICommandContext::EndDrawingViewport::__anon9d39b7cc0902

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1340 · function

```
FMetalRHICommandContext::EndDrawingViewport::__anon9d39b7cc0902(MTL::CommandBuffer*)
```

Лямбда AST · строки 1340–1342

```
1340 Захват лямбды — [CustomPresent]
1341 Вызывает CustomPresent->PostPresent()
```

<a id="sym-1169478"></a>

## FMetalDynamicRHI::RHIEndDrawingViewport

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1365 · function

```
void FMetalDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * ViewportRHI,const FRHIPresentArgs & PresentArgs)
```

AST · строки 1365–1390

```
1377 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1380 Объявляет — FRHICommandListScopedPipeline PipelineScope(RHICmdList, ERHIPipeline::Graphics);
1381 Вызывает RHICmdList.EnqueueLambda(TEXT("RHIEndDrawingViewport"), [ViewportRHI, PresentArgs](FRHICommandListImmediate& ExecutingCmdList) { // Not all platforms have control on the Present Counter, correlate the information FrameCounter -> PresentCounter before Presenting the frame RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter); FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList); Context.EndDrawingViewport(ResourceCast(ViewportRHI), PresentArgs); })
```

<a id="sym-1169479"></a>

## FMetalDynamicRHI::RHIEndDrawingViewport::__anon9d39b7cc0a02

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1382 · function

```
FMetalDynamicRHI::RHIEndDrawingViewport::__anon9d39b7cc0a02(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 1382–1388

```
1381 Захват лямбды — [ViewportRHI, PresentArgs]
1384 Вызывает RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter)
1386 Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(ExecutingCmdList);
1387 Вызывает Context.EndDrawingViewport(ResourceCast(ViewportRHI), PresentArgs)
```

<a id="sym-1169480"></a>

## FMetalDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1392 · function

```
FTextureRHIRef FMetalDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * ViewportRHI)
```

AST · строки 1392–1398

```
1394 Операция — MTL_SCOPED_AUTORELEASE_POOL
1396 Объявляет — FMetalViewport* Viewport = ResourceCast(ViewportRHI);
1397 Возвращает FTextureRHIRef(Viewport->GetBackBuffer(EMetalViewportAccessRenderer, TOptional<int32>()).GetReference())
```

<a id="sym-1169481"></a>

## FMetalDynamicRHI::RHIGetViewportBackBufferAtLayerIndex

Source/Runtime/Apple/MetalRHI/Private/MetalViewport.cpp, строка 1400 · function

```
FTextureRHIRef FMetalDynamicRHI::RHIGetViewportBackBufferAtLayerIndex(FRHIViewport * ViewportRHI,uint32 DrawLayerIndex)
```

AST · строки 1400–1406

```
1402 Операция — MTL_SCOPED_AUTORELEASE_POOL
1404 Объявляет — FMetalViewport* Viewport = ResourceCast(ViewportRHI);
1405 Возвращает FTextureRHIRef(Viewport->GetBackBuffer(EMetalViewportAccessRenderer, DrawLayerIndex).GetReference())
```

<a id="sym-1169482"></a>

## FMetalShaderDebugCache::GetDebugFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugCache.cpp, строка 19 · function

```
FMetalShaderDebugZipFile * FMetalShaderDebugCache::GetDebugFile(FString Path)
```

AST · строки 19–29

```
21 Объявляет — FScopeLock Lock(&Mutex);
22 Объявляет — FMetalShaderDebugZipFile* Ref = DebugFiles.FindRef(Path);
23 Если (!Ref)
25   Записывает в Ref значение new FMetalShaderDebugZipFile(Path)
26   Вызывает DebugFiles.Add(Path, Ref)
28 Возвращает Ref
```

<a id="sym-1169483"></a>

## FMetalShaderDebugCache::GetShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugCache.cpp, строка 31 · function

```
NS::String * FMetalShaderDebugCache::GetShaderCode(uint32 ShaderSrcLen,uint32 ShaderSrcCRC)
```

AST · строки 31–45

```
33 Объявляет — NS::String* Code = nullptr;
34 Объявляет — FScopeLock Lock(&Mutex);
35 Перебор — for (auto const& Ref : DebugFiles)
37   Записывает в Code значение Ref.Value->GetShaderCode(ShaderSrcLen, ShaderSrcCRC)
38   Если (Code)
40     Выходит из ближайшего цикла или switch — break;
44 Возвращает Code
```

<a id="sym-1169484"></a>

## FMetalShaderDebugCache::Get

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugCache.h, строка 17 · function

```
FMetalShaderDebugCache & FMetalShaderDebugCache::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FMetalShaderDebugCache sSelf;
20 Возвращает sSelf
```

<a id="sym-1169485"></a>

## FMetalShaderDebugCache::GetDebugFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugCache.h, строка 23 · prototype

```
class:FMetalShaderDebugZipFile * FMetalShaderDebugCache::GetDebugFile(FString Path)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169482)

<a id="sym-1169486"></a>

## FMetalShaderDebugCache::GetShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugCache.h, строка 24 · prototype

```
NS::String * FMetalShaderDebugCache::GetShaderCode(uint32 ShaderSrcLen,uint32 ShaderSrcCRC)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169483)

<a id="sym-1169487"></a>

## FMetalShaderDebugZipFile::FMetalShaderDebugZipFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.cpp, строка 17 · function

```
FMetalShaderDebugZipFile::FMetalShaderDebugZipFile(FString LibPath)
```

AST · строки 17–209

```
18 Инициализирует — : File(nullptr)
20 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
21 Записывает в File значение PlatformFile.OpenRead(*LibPath)
22 Если (File)
24   Объявляет — int64 SeekEndOffset = -1;
27   Объявляет — const static uint8 EndRecord[] = { 0x50, 0x4b, 0x05, 0x06, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00 };
34   Обновляет SeekEndOffset операцией += с sizeof(EndRecord)
35   Объявляет — bool bOK = File->SeekFromEnd(-SeekEndOffset);
36   Если (bOK)
38     Объявляет — TArray<uint8> Data;
39     Вызывает Data.AddZeroed(sizeof(EndRecord))
40     Записывает в bOK значение File->Read(Data.GetData(), sizeof(EndRecord))
41     Если (bOK)
43       Записывает в bOK значение (FMemory::Memcmp(Data.GetData(), EndRecord, sizeof(EndRecord)) == 0)
48   Объявляет — const static uint8 Locator[] = { 0x50, 0x4b, 0x06, 0x07, 0x00, 0x00, 0x00, 0x00, };
52   Объявляет — uint64 DirEndOffset = 0;
53   Если (bOK)
55     Обновляет SeekEndOffset операцией += с sizeof(Locator) + sizeof(uint64) + sizeof(uint32)
56     Записывает в bOK значение File->SeekFromEnd(-SeekEndOffset)
57     Если (bOK)
59       Объявляет — TArray<uint8> Data;
60       Вызывает Data.AddZeroed(sizeof(Locator))
61       Записывает в bOK значение File->Read(Data.GetData(), sizeof(Locator))
62       Если (bOK)
64         Записывает в bOK значение (FMemory::Memcmp(Data.GetData(), Locator, sizeof(Locator)) == 0)
66       Если (bOK)
68         Записывает в bOK значение File->Read((uint8*)&DirEndOffset, sizeof(uint64))
74   Объявляет — const static uint8 Record[] = { 0x50, 0x4b, 0x06, 0x06, 0x2c, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x2d, 0x00, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, };
80   Объявляет — struct FMetalZipRecordData { uint64 FilesNum; uint64 FilesNum2; uint64 DirectorySizeInBytes; uint64 DirStartOffset; } RecordData;
87   Если (bOK)
89     Обновляет SeekEndOffset операцией += с sizeof(Record) + (sizeof(uint64) * 4)
90     Записывает в bOK значение File->SeekFromEnd(-SeekEndOffset)
91     Если (bOK)
93       Объявляет — TArray<uint8> Data;
94       Вызывает Data.AddZeroed(sizeof(Record))
95       Записывает в bOK значение File->Read(Data.GetData(), sizeof(Record))
96       Если (bOK)
98         Записывает в bOK значение (FMemory::Memcmp(Data.GetData(), Record, sizeof(Record)) == 0)
100       Если (bOK)
102         Записывает в bOK значение File->Read((uint8*)&RecordData, sizeof(RecordData))
107   Если (bOK)
109     Записывает в bOK значение File->Seek(RecordData.DirStartOffset)
110     Если (bOK)
112       Объявляет — const static uint8 Footer[] = { 0x50, 0x4b, 0x01, 0x02, 0x3f, 0x00, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x00 };
117       Объявляет — const static uint8 Fields[] = { 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff };
123       Объявляет — TArray<uint8> FooterData;
124       Вызывает FooterData.AddZeroed(sizeof(Footer))
125       Объявляет — TArray<uint8> FieldsData;
126       Вызывает FieldsData.AddZeroed(sizeof(Fields))
128       Объявляет — struct FMetalZipFileHeader { uint32 Time; uint32 CRC; uint64 SizeMarker; uint16 FilenameLen; } __attribute__((packed)) Header;
135       Объявляет — struct FMetalZipFileTrailer { uint16 Flags; uint16 Attribs; uint64 CompressedLen; uint64 UncompressedLen; uint64 Offset; uint32 DiskNum; } __attribute__((packed)) Trailer;
144       Объявляет — static const uint8 FileHeader[] = { 0x50, 0x4b, 0x03, 0x04, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x00 };
150       Объявляет — uint32 FileHeaderFixedSize = sizeof(FileHeader) + sizeof(FMetalZipFileHeader) + sizeof(uint16) + sizeof(FMetalZipFileTrailer);
152       Объявляет — FString Filename;
154       Цикл с условием — while (bOK && Files.Num() < RecordData.FilesNum && File->Tell() < RecordData.DirStartOffset + RecordData.DirectorySizeInBytes)
156         Записывает в bOK значение File->Read(FooterData.GetData(), sizeof(Footer))
157         Если (bOK)
159           Записывает в bOK значение (FMemory::Memcmp(FooterData.GetData(), Footer, sizeof(Footer)) == 0)
162         Если (bOK)
164           Записывает в bOK значение File->Read((uint8*)&Header, sizeof(Header))
165           Если (bOK)
167             Записывает в bOK значение (Header.SizeMarker == (uint64)0xffffffffffffffff)
171         Если (bOK)
173           Записывает в bOK значение File->Read(FieldsData.GetData(), sizeof(Fields))
174           Если (bOK)
176             Записывает в bOK значение (FMemory::Memcmp(FieldsData.GetData(), Fields, sizeof(Fields)) == 0)
180         Если (bOK)
182           Объявляет — TArray<uint8> FilenameData;
183           Вызывает FilenameData.AddZeroed(Header.FilenameLen+1)
184           Записывает в bOK значение File->Read(FilenameData.GetData(), Header.FilenameLen)
185           Если (bOK)
187             Записывает в Filename значение UTF8_TO_TCHAR((char const*)FilenameData.GetData())
191         Если (bOK)
193           Записывает в bOK значение File->Read((uint8*)&Trailer, sizeof(Trailer))
194           Если (bOK)
196             Записывает в bOK значение (Trailer.Flags == (uint16)0x01 && Trailer.Attribs == (uint16)0x1c && Trailer.DiskNum == 0)
200         Если (bOK)
202           Объявляет — FFileEntry NewEntry(Filename, Header.CRC, Trailer.UncompressedLen, Trailer.Offset + FileHeaderFixedSize + Header.FilenameLen, Header.Time);
203           Вызывает Files.Add(NewEntry)
```

<a id="sym-1169488"></a>

## FMetalShaderDebugZipFile::~FMetalShaderDebugZipFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.cpp, строка 211 · function

```
FMetalShaderDebugZipFile::~FMetalShaderDebugZipFile()
```

AST · строки 211–217

```
213 Если (File)
215   Операция — delete File
```

<a id="sym-1169489"></a>

## FMetalShaderDebugZipFile::GetShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.cpp, строка 219 · function

```
NS::String * FMetalShaderDebugZipFile::GetShaderCode(uint32 ShaderSrcLen,uint32 ShaderSrcCRC)
```

AST · строки 219–243

```
221 Объявляет — NS::String* OutString = nullptr;
222 Объявляет — FScopeLock Lock(&Mutex);
223 Объявляет — FString Name = FString::Printf(TEXT("%u_%u.metal"), ShaderSrcLen, ShaderSrcCRC);
224 Перебор — for (auto const& Entry : Files)
226   Если (FPaths::GetCleanFilename(Entry.Filename) == Name)
228     Если (File->Seek(Entry.Offset))
230       Объявляет — TArray<uint8> Data;
231       Вызывает Data.AddZeroed(Entry.Length+1)
232       Если (File->Read(Data.GetData(), Entry.Length))
234         Записывает в OutString значение NS::String::string((char const*)Data.GetData(), NS::UTF8StringEncoding)
238     Выходит из ближайшего цикла или switch — break;
242 Возвращает OutString
```

<a id="sym-1169490"></a>

## FMetalShaderDebugZipFile::FFileEntry::FFileEntry

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.h, строка 26 · function

```
FMetalShaderDebugZipFile::FFileEntry::FFileEntry(const FString & InFilename,uint32 InCrc32,uint64 InLength,uint64 InOffset,uint32 InTime)
```

AST · строки 26–34

```
27 Инициализирует — : Filename(InFilename) , Crc32(InCrc32) , Length(InLength) , Offset(InOffset) , Time(InTime)
32 Пустое тело функции.
```

<a id="sym-1169491"></a>

## FMetalShaderDebugZipFile::FMetalShaderDebugZipFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.h, строка 38 · prototype

```
FMetalShaderDebugZipFile::FMetalShaderDebugZipFile(FString LibPath)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169487)

<a id="sym-1169492"></a>

## FMetalShaderDebugZipFile::~FMetalShaderDebugZipFile

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.h, строка 39 · prototype

```
FMetalShaderDebugZipFile::~FMetalShaderDebugZipFile()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169488)

<a id="sym-1169493"></a>

## FMetalShaderDebugZipFile::GetShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Debugging/MetalShaderDebugZipFile.h, строка 41 · prototype

```
NS::String * FMetalShaderDebugZipFile::GetShaderCode(uint32 ShaderSrcLen,uint32 ShaderSrcCRC)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169489)

<a id="sym-1169494"></a>

## GetMetalCompiledShaderCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.cpp, строка 11 · function

```
FMetalCompiledShaderCache & GetMetalCompiledShaderCache()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FMetalCompiledShaderCache CompiledShaderCache;
14 Возвращает CompiledShaderCache
```

<a id="sym-1169495"></a>

## FMetalCompiledShaderCache::Find

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.h, строка 22 · function

```
FCachedCompiledShader FMetalCompiledShaderCache::Find(FMetalCompiledShaderKey const & Key)
```

Возвращает результат Cache.FindRef с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Cache.FindRef(Key)
```

<a id="sym-1169496"></a>

## FMetalCompiledShaderCache::Add

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.h, строка 27 · function

```
void FMetalCompiledShaderCache::Add(FMetalCompiledShaderKey Key,MTLLibraryPtr Lib,MTLFunctionPtr Function)
```

AST · строки 27–30

```
29 Вызывает Cache.FindOrProduce(Key, [&]() { return FCachedCompiledShader{ Function, Lib }; })
```

<a id="sym-1169497"></a>

## FMetalCompiledShaderCache::Add::__anon127561620102

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.h, строка 29 · function

```
FMetalCompiledShaderCache::Add::__anon127561620102()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [&]
29 Возвращает FCachedCompiledShader{ Function, Lib }
```

<a id="sym-1169498"></a>

## FMetalCompiledShaderCache::Remove

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.h, строка 32 · function

```
void FMetalCompiledShaderCache::Remove(FMetalCompiledShaderKey const & Key)
```

Передаёт управление Cache.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Cache.Remove(Key)
```

<a id="sym-1169499"></a>

## GetMetalCompiledShaderCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderCache.h, строка 41 · prototype

```
FMetalCompiledShaderCache & GetMetalCompiledShaderCache()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169494)

<a id="sym-1169500"></a>

## FMetalCompiledShaderKey::FMetalCompiledShaderKey

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderKey.h, строка 14 · function

```
FMetalCompiledShaderKey::FMetalCompiledShaderKey(uint32 CodeSize,uint32 CodeCRC,bool bIsExtendedBytecode=false,uint64 InLibrarySeed=0)
```

AST · строки 14–18

```
17 Записывает в Hash значение HashCombine(HashCombine(HashCombine(GetTypeHash(CodeSize), GetTypeHash(CodeCRC)), bIsExtendedBytecode), GetTypeHash(InLibrarySeed))
```

<a id="sym-1169501"></a>

## operator ==

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderKey.h, строка 20 · function

```
bool operator ==(const FMetalCompiledShaderKey & A,const FMetalCompiledShaderKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 20–23

```
22 Возвращает A.Hash == B.Hash
```

<a id="sym-1169502"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalCompiledShaderKey.h, строка 25 · function

```
uint32 GetTypeHash(const FMetalCompiledShaderKey & Key)
```

AST · строки 25–28

```
27 Возвращает Key.Hash
```

<a id="sym-1169503"></a>

## FMetalIoStoreShaderCodeArchive::FMetalIoStoreShaderCodeArchive

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 10 · function

```
FMetalIoStoreShaderCodeArchive::FMetalIoStoreShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

AST · строки 10–13

```
11 Инициализирует — : FIoStoreShaderCodeArchive(InPlatform, InLibraryName, InIoDispatcher)
12 Пустое тело функции.
```

<a id="sym-1169504"></a>

## FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsForShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 15 · function

```
void FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsForShader(FRHIShader * Shader)
```

AST · строки 15–37

```
17 Выбор ветви — switch (Shader->GetFrequency())
19   Ветка SF_Vertex
19     Вызывает static_cast<FMetalVertexShader*>(Shader)->ReleaseMetalObjects()
19     Выходит из ближайшего цикла или switch — break;
20   Ветка SF_Pixel
20     Вызывает static_cast<FMetalPixelShader*>(Shader)->ReleaseMetalObjects()
20     Выходит из ближайшего цикла или switch — break;
21   Ветка SF_Compute
21     Вызывает static_cast<FMetalComputeShader*>(Shader)->ReleaseMetalObjects()
21     Выходит из ближайшего цикла или switch — break;
22   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
23     Ветка SF_Geometry
23       Вызывает static_cast<FMetalGeometryShader*>(Shader)->ReleaseMetalObjects()
23       Выходит из ближайшего цикла или switch — break;
25   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
26     Ветка SF_Mesh
26       Вызывает static_cast<FMetalMeshShader*>(Shader)->ReleaseMetalObjects()
26       Выходит из ближайшего цикла или switch — break;
27     Ветка SF_Amplification
27       Вызывает static_cast<FMetalAmplificationShader*>(Shader)->ReleaseMetalObjects()
27       Выходит из ближайшего цикла или switch — break;
29   Ветка препроцессора — #if METAL_RHI_RAYTRACING
30     Ветка SF_RayGen
31     Ветка SF_RayMiss
32     Ветка SF_RayHitGroup
33     Ветка SF_RayCallable
33       Вызывает static_cast<FMetalRayShader*>(Shader)->ReleaseMetalObjects()
33       Выходит из ближайшего цикла или switch — break;
35   Ветка default
35     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1169505"></a>

## FMetalIoStoreShaderCodeArchive::CreateShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 39 · function

```
TRefCountPtr<FRHIShader> FMetalIoStoreShaderCodeArchive::CreateShader(int32 Index,bool bRequired)
```

AST · строки 39–47

```
41 Объявляет — TRefCountPtr<FRHIShader> Shader = FIoStoreShaderCodeArchive::CreateShader(Index, bRequired);
42 Если (Shader)
44   Вызывает CreatedShaders.Enqueue(Shader)
46 Возвращает Shader
```

<a id="sym-1169506"></a>

## FMetalIoStoreShaderCodeArchive::WaitForPendingDispatchDataDestructors

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 49 · function

```
void FMetalIoStoreShaderCodeArchive::WaitForPendingDispatchDataDestructors()
```

AST · строки 49–75

```
51 Если (PendingDispatchDataDestructorCount.load(std::memory_order_acquire) > 0)
53   Объявляет — constexpr double TimeoutSeconds = 5.0;
54   Объявляет — const double StartTime = FPlatformTime::Seconds();
55   Объявляет — const UE::FMonotonicTimePoint Deadline = UE::FMonotonicTimePoint::Now() + UE::FMonotonicTimeSpan::FromSeconds(TimeoutSeconds);
57   Цикл с условием — while (PendingDispatchDataDestructorCount.load(std::memory_order_acquire) > 0)
59     Объявляет — UE::FEventCountToken Token = DispatchDataDestructorEvent.PrepareWait();
60     Если (PendingDispatchDataDestructorCount.load(std::memory_order_acquire) > 0)
62       Объявляет — const bool bNotified = DispatchDataDestructorEvent.WaitUntil(Token, Deadline);
63       Если (!bNotified)
65         Вызывает UE_LOGF(LogMetal, Warning, "Shader library '%ls' teardown: timed out after %.2f ms waiting for %d Metal shader buffer(s) still held by GCD to be released. Note: Xcode GPU Frame Capture & Metal Validation may hold an additional references to the MTLLibrary, preventing it from being released.", *GetName(), (FPlatformTime::Seconds() - StartTime) * 1000.0, PendingDispatchDataDestructorCount.load())
67         Выходит из ближайшего цикла или switch — break;
72   Вызывает UE_LOGF(LogMetal, Display, "Shader library '%ls' teardown: waited %.2f ms for Metal shader buffers held by GCD to be released.", *GetName(), (FPlatformTime::Seconds() - StartTime) * 1000.0)
```

<a id="sym-1169507"></a>

## FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 77 · function

```
void FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated()
```

Передаёт управление PendingDispatchDataDestructorCount.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает PendingDispatchDataDestructorCount.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1169508"></a>

## FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 82 · function

```
void FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased()
```

AST · строки 82–86

```
84 Вызывает PendingDispatchDataDestructorCount.fetch_sub(1, std::memory_order_acq_rel)
85 Вызывает DispatchDataDestructorEvent.Notify()
```

<a id="sym-1169509"></a>

## FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsAndWait

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 88 · function

```
void FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsAndWait()
```

AST · строки 88–98

```
91 Объявляет — TRefCountPtr<FRHIShader> Shader;
92 Цикл с условием — while (CreatedShaders.Dequeue(Shader))
94   Вызывает ReleaseMetalObjectsForShader(Shader.GetReference())
97 Вызывает WaitForPendingDispatchDataDestructors()
```

<a id="sym-1169510"></a>

## FMetalIoStoreShaderCodeArchive::OnCloseShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 100 · function

```
void FMetalIoStoreShaderCodeArchive::OnCloseShaderCode()
```

AST · строки 100–104

```
102 Вызывает FIoStoreShaderCodeArchive::OnCloseShaderCode()
103 Вызывает ReleaseMetalObjectsAndWait()
```

<a id="sym-1169511"></a>

## FMetalIoStoreShaderCodeArchive::Teardown

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.cpp, строка 106 · function

```
void FMetalIoStoreShaderCodeArchive::Teardown()
```

AST · строки 106–110

```
108 Вызывает ReleaseMetalObjectsAndWait()
109 Вызывает FIoStoreShaderCodeArchive::Teardown()
```

<a id="sym-1169512"></a>

## FMetalIoStoreShaderCodeArchive::FMetalIoStoreShaderCodeArchive

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 17 · prototype

```
FMetalIoStoreShaderCodeArchive::FMetalIoStoreShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169503)

<a id="sym-1169513"></a>

## FMetalIoStoreShaderCodeArchive::Teardown

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 19 · prototype

```
void FMetalIoStoreShaderCodeArchive::Teardown()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169511)

<a id="sym-1169514"></a>

## FMetalIoStoreShaderCodeArchive::OnCloseShaderCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 20 · prototype

```
void FMetalIoStoreShaderCodeArchive::OnCloseShaderCode()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169510)

<a id="sym-1169515"></a>

## FMetalIoStoreShaderCodeArchive::CreateShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 21 · prototype

```
TRefCountPtr<FRHIShader> FMetalIoStoreShaderCodeArchive::CreateShader(int32 Index,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169505)

<a id="sym-1169516"></a>

## FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 24 · prototype

```
void FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169507)

<a id="sym-1169517"></a>

## FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 25 · prototype

```
void FMetalIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169508)

<a id="sym-1169518"></a>

## FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsForShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 29 · prototype

```
void FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsForShader(FRHIShader * Shader)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169504)

Комментарий исходника

```
Helper function to call ReleaseMetalObjects for all shader types.
```

<a id="sym-1169519"></a>

## FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsAndWait

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 32 · prototype

```
void FMetalIoStoreShaderCodeArchive::ReleaseMetalObjectsAndWait()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169509)

Комментарий исходника

```
Releases all Metal objects and waits for pending dispatch_data_t destructors.
```

<a id="sym-1169520"></a>

## FMetalIoStoreShaderCodeArchive::WaitForPendingDispatchDataDestructors

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalIoStoreShaderCodeArchive.h, строка 35 · prototype

```
void FMetalIoStoreShaderCodeArchive::WaitForPendingDispatchDataDestructors()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169506)

Комментарий исходника

```
Waits for all outstanding dispatch_data_t destructors for this archive to complete.
```

<a id="sym-1169521"></a>

## ReleaseLibraryMemory

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 27 · function

```
void ReleaseLibraryMemory(FMetalShaderLibrary::FShaderLibDataOwner * LibraryMemOwner)
```

AST · строки 27–33

```
29 Если (!GPersistentMappingMetallib)
31   Операция — delete LibraryMemOwner
```

<a id="sym-1169522"></a>

## FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 35 · function

```
FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib(FString FilePath,TUniquePtr<FShaderLibDataOwner> Data)
```

Границы Ctags · строки 35–39

```
38 Пустое тело функции.
```

<a id="sym-1169523"></a>

## FMetalShaderLibrary::FLazyMetalLib::~FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 41 · function

```
FMetalShaderLibrary::FLazyMetalLib::~FLazyMetalLib()
```

Границы Ctags · строки 41–49

```
43 Объявляет — UE::TUniqueLock Lock(LibraryMutex);
44 Объявляет — MTL::Library* Ptr = Library.load(std::memory_order_relaxed);
45 Если (Ptr)
47   Вызывает Ptr->release()
```

<a id="sym-1169524"></a>

## FMetalShaderLibrary::FLazyMetalLib::EnsureLoaded

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 51 · function

```
MTLLibraryPtr FMetalShaderLibrary::FLazyMetalLib::EnsureLoaded(FMetalDevice & MetalDevice)
```

Границы Ctags с фрагментами · строки 51–123

```
53 Объявляет — MTL::Library* Ptr = Library.load(std::memory_order_acquire);
54 Если (UNLIKELY(Ptr == nullptr))
59   Объявляет — LowLevelTasks::FOversubscriptionScope _;
61   Если (!LibraryMutex.TryLock())
63     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMetalShaderLibrary_LockContention)
64     Вызывает LibraryMutex.Lock()
66   Операция — ON_SCOPE_EXIT { LibraryMutex.Unlock(); }
71   Записывает в Ptr значение Library.load(std::memory_order_relaxed)
72   Если (UNLIKELY(Ptr == nullptr))
74     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMetalShaderLibrary_Creation)
76     Вызывает LLM_SCOPE(ELLMTag::Shaders)
77     Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
78     Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
79     Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
81     Объявляет — void const* RawData = nullptr;
82     Объявляет — int64 RawSize = 0;
84     Объявляет — FShaderLibDataOwner* MyData = Data.Release();
85     Если (MyData->MappedRegion.IsValid())
87       Вызывает UE_LOGF(LogMetal, Display, "mmapping %ls, %lld bytes", *FilePath, MyData->MappedCacheFile->GetFileSize())
88       Записывает в RawData значение MyData->MappedRegion->GetMappedPtr()
89       Записывает в RawSize значение MyData->MappedRegion->GetMappedSize()
91     Иначе
93       Объявляет — TArray<uint8>& FileData = MyData->Mem;
94       Если (FFileHelper::LoadFileToArray(FileData, *FilePath))
96         Вызывает UE_LOGF(LogMetal, Display, "emulating mmapping %ls, %d bytes!", *FilePath, FileData.Num())
97         Записывает в RawData значение FileData.GetData()
98         Записывает в RawSize значение FileData.Num()
102     Вызывает check(RawData)
103     Вызывает check(RawSize)
104     Объявляет — dispatch_data_t data = dispatch_data_create(RawData, RawSize, nil, ^ { ReleaseLibraryMemory(MyData); });
108     Объявляет — NS::Error* Error;
109     Записывает в Ptr значение MetalDevice.GetDevice()->newLibrary(data, &Error)
110     Вызывает dispatch_release(data)
112     Если (!Ptr)
114       Вызывает UE_LOGF(LogMetal, Error, "Metal library creationg error: %ls", *NSStringToFString(Error->description()))
115       Вызывает UE_LOGF(LogMetal, Fatal, "Failed to create library: %ls", *FilePath)
118     Вызывает Library.store(Ptr, std::memory_order_release)
121 Вызывает check(Ptr)
122 Возвращает NS::RetainPtr(Ptr)
```

<a id="sym-1169525"></a>

## CreateMetalShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 131 · function

```
TRefCountPtr<FRHIShader> CreateMetalShader(FMetalDevice & Device,TConstArrayView<uint8> InView,MTLLibraryPtr InLibrary)
```

AST · строки 131–141

```
133 Объявляет — ShaderType* Shader = new ShaderType(Device, FRHICreateShaderDesc(InView), InLibrary);
134 Если (!Shader->GetFunction())
136   Операция — delete Shader
137   Записывает в Shader значение nullptr
140 Возвращает TRefCountPtr<FRHIShader>(Shader)
```

<a id="sym-1169526"></a>

## FMetalShaderLibrary::FMetalShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 158 · function

```
FMetalShaderLibrary::FMetalShaderLibrary(FMetalDevice & MetalDevice,EShaderPlatform Platform,FString const & Name,const FString & InShaderLibraryFilename,const FMetalShaderLibraryHeader & InHeader,FSerializedShaderArchive && InSerializedShaders,FShaderCodeArrayType && InShaderCode,TArray<TUniquePtr<FLazyMetalLib>> && InLazyLibraries)
```

AST · строки 158–187

```
166 Инициализирует — : FRHIShaderLibrary(Platform, Name) , Device(MetalDevice) , ShaderLibraryFilename(InShaderLibraryFilename) , Header(InHeader) , SerializedShaders(MoveTemp(InSerializedShaders)) , ShaderCode(MoveTemp(InShaderCode)) , LazyLibraries(MoveTemp(InLazyLibraries))
174 Ветка препроцессора — #if !UE_BUILD_SHIPPING
175   Записывает в DebugFile значение nullptr
177   Объявляет — FName PlatformName = LegacyShaderPlatformToShaderFormat(Platform);
178   Объявляет — FString LibName = FString::Printf(TEXT("%s_%s"), *Name, *PlatformName.GetPlainNameString());
179   Вызывает LibName.ToLowerInline()
180   Объявляет — FString Path = FPaths::ProjectContentDir() / LibName + TEXT(".zip");
182   Если (IFileManager::Get().FileExists(*Path))
184     Записывает в DebugFile значение FMetalShaderDebugCache::Get().GetDebugFile(Path)
```

<a id="sym-1169527"></a>

## FMetalShaderLibrary::~FMetalShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 189 · function

```
FMetalShaderLibrary::~FMetalShaderLibrary()
```

AST · строки 189–193

```
191 Объявляет — FScopeLock Lock(&LoadedShaderLibraryMutex);
192 Вызывает LoadedShaderLibraryMap.Remove(ShaderLibraryFilename)
```

<a id="sym-1169528"></a>

## FMetalShaderLibrary::IsNativeLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 195 · function

```
bool FMetalShaderLibrary::IsNativeLibrary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 195–198

```
197 Возвращает true
```

<a id="sym-1169529"></a>

## FMetalShaderLibrary::GetNumShaders

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 200 · function

```
int32 FMetalShaderLibrary::GetNumShaders() const
```

AST · строки 200–203

```
202 Возвращает SerializedShaders.GetShaderEntries().Num()
```

<a id="sym-1169530"></a>

## FMetalShaderLibrary::GetNumShaderMaps

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 205 · function

```
int32 FMetalShaderLibrary::GetNumShaderMaps() const
```

AST · строки 205–208

```
207 Возвращает SerializedShaders.GetShaderMapEntries().Num()
```

<a id="sym-1169531"></a>

## FMetalShaderLibrary::GetSizeBytes

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 210 · function

```
uint32 FMetalShaderLibrary::GetSizeBytes() const
```

AST · строки 210–217

```
212 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
213   Возвращает SerializedShaders.GetAllocatedSize() + ShaderCode.Num() * ShaderCode.GetTypeSize()
214   Ветка препроцессора — #else
215     Возвращает SerializedShaders.GetAllocatedSize() + ShaderCode.GetAllocatedSize()
```

<a id="sym-1169532"></a>

## FMetalShaderLibrary::GetNumShadersForShaderMap

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 219 · function

```
int32 FMetalShaderLibrary::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

AST · строки 219–222

```
221 Возвращает SerializedShaders.GetShaderMapEntries()[ShaderMapIndex].NumShaders
```

<a id="sym-1169533"></a>

## FMetalShaderLibrary::GetShaderIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 224 · function

```
int32 FMetalShaderLibrary::GetShaderIndex(int32 ShaderMapIndex,int32 i) const
```

AST · строки 224–228

```
226 Объявляет — const FShaderMapEntry& ShaderMapEntry = SerializedShaders.GetShaderMapEntries()[ShaderMapIndex];
227 Возвращает SerializedShaders.GetShaderIndices()[ShaderMapEntry.ShaderIndicesOffset + i]
```

<a id="sym-1169534"></a>

## FMetalShaderLibrary::FindShaderMapIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 230 · function

```
int32 FMetalShaderLibrary::FindShaderMapIndex(const FShaderHash & Hash)
```

Возвращает результат SerializedShaders.FindShaderMap с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает SerializedShaders.FindShaderMap(Hash)
```

<a id="sym-1169535"></a>

## FMetalShaderLibrary::FindShaderIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 235 · function

```
int32 FMetalShaderLibrary::FindShaderIndex(const FShaderHash & Hash)
```

Возвращает результат SerializedShaders.FindShader с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SerializedShaders.FindShader(Hash)
```

<a id="sym-1169536"></a>

## FMetalShaderLibrary::CreateShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.cpp, строка 240 · function

```
TRefCountPtr<FRHIShader> FMetalShaderLibrary::CreateShader(int32 Index,bool bRequired)
```

AST · строки 240–319

```
242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMetalShaderLibrary::CreateShader)
244 Объявляет — const FShaderCodeEntry& ShaderEntry = SerializedShaders.GetShaderEntries()[Index];
247 Вызывает check(!ShaderEntry.IsCompressed())
249 Объявляет — const TArrayView<const uint8> Code = MakeArrayView(ShaderCode.GetData() + ShaderEntry.Offset, ShaderEntry.Size);
250 Объявляет — const int32 LibraryIndex = ShaderEntry.GetLibraryIndex() / Header.NumShadersPerLibrary;
252 Объявляет — MTLLibraryPtr Library = LazyLibraries[LibraryIndex]->EnsureLoaded(Device);
253 Вызывает check(Library.get() != nullptr)
255 Объявляет — TRefCountPtr<FRHIShader> Shader;
256 Выбор ветви — switch (ShaderEntry.GetFrequency())
258   Ветка SF_Vertex
259     Записывает в Shader значение CreateMetalShader<FMetalVertexShader>(Device, Code, Library)
260     Выходит из ближайшего цикла или switch — break;
262   Ветка SF_Pixel
263     Записывает в Shader значение CreateMetalShader<FMetalPixelShader>(Device, Code, Library)
264     Выходит из ближайшего цикла или switch — break;
266   Ветка SF_Geometry
267   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
268     Записывает в Shader значение CreateMetalShader<FMetalGeometryShader>(Device, Code, Library)
269     Ветка препроцессора — #else
270       Вызывает checkf(false, TEXT("Geometry shaders not supported"))
272   Выходит из ближайшего цикла или switch — break;
275   Ветка SF_Mesh
276   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
277     Записывает в Shader значение CreateMetalShader<FMetalMeshShader>(Device, Code, Library)
278     Ветка препроцессора — #else
279       Вызывает checkf(false, TEXT("Mesh shaders not supported"))
281   Выходит из ближайшего цикла или switch — break;
283   Ветка SF_Amplification
284   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
285     Записывает в Shader значение CreateMetalShader<FMetalAmplificationShader>(Device, Code, Library)
286     Ветка препроцессора — #else
287       Вызывает checkf(false, TEXT("Amplification shaders not supported"))
289   Выходит из ближайшего цикла или switch — break;
291   Ветка SF_Compute
292     Записывает в Shader значение CreateMetalShader<FMetalComputeShader>(Device, Code, Library)
293     Выходит из ближайшего цикла или switch — break;
295   Ветка препроцессора — #if METAL_RHI_RAYTRACING
296     Ветка SF_RayGen
297     Ветка SF_RayMiss
298     Ветка SF_RayHitGroup
299     Ветка SF_RayCallable
301       Объявляет — FMetalRayShader* RayShader = new FMetalRayShader(Device, FRHICreateShaderDesc(Code), (EShaderFrequency)ShaderEntry.GetFrequency(), Library);
302       Записывает в Shader значение TRefCountPtr<FRHIShader>(RayShader)
303       Выходит из ближайшего цикла или switch — break;
307   Ветка default
308     Записывает в Shader значение nullptr
309     Вызывает checkNoEntry()
310     Выходит из ближайшего цикла или switch — break;
313 Если (Shader)
315   Вызывает Shader->SetHash(SerializedShaders.GetShaderHashes()[Index])
318 Возвращает Shader
```

<a id="sym-1169537"></a>

## FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 34 · prototype

```
FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib(FString FilePath,TUniquePtr<FShaderLibDataOwner> Data)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169522)

<a id="sym-1169538"></a>

## FMetalShaderLibrary::FLazyMetalLib::~FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 35 · prototype

```
FMetalShaderLibrary::FLazyMetalLib::~FLazyMetalLib()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169523)

<a id="sym-1169539"></a>

## FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 37 · prototype

```
FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib(FLazyMetalLib && Other)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169540"></a>

## FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 38 · prototype

```
FMetalShaderLibrary::FLazyMetalLib::FLazyMetalLib(FLazyMetalLib const &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1169541"></a>

## FMetalShaderLibrary::FLazyMetalLib::operator =

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 39 · prototype

```
FLazyMetalLib & FMetalShaderLibrary::FLazyMetalLib::operator =(FLazyMetalLib const &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1169542"></a>

## FMetalShaderLibrary::FLazyMetalLib::EnsureLoaded

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 41 · prototype

```
MTLLibraryPtr FMetalShaderLibrary::FLazyMetalLib::EnsureLoaded(FMetalDevice & MetalDevice)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169524)

<a id="sym-1169543"></a>

## FMetalShaderLibrary::FMetalShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 57 · function

```
FMetalShaderLibrary::FMetalShaderLibrary(FMetalDevice & Device,EShaderPlatform Platform,FString const & Name,const FString & InShaderLibraryFilename,const FMetalShaderLibraryHeader & InHeader,FSerializedShaderArchive && InSerializedShaders,FShaderCodeArrayType && InShaderCode,TArray<TUniquePtr<FLazyMetalLib>> && InLazyLibraries,TUniquePtr<FShaderLibDataOwner> && InMemOwner)
```

AST · строки 57–70

```
66 Инициализирует — : FMetalShaderLibrary(Device, Platform, Name, InShaderLibraryFilename, InHeader, MoveTemp(InSerializedShaders), MoveTemp(InShaderCode), MoveTemp(InLazyLibraries))
69 Записывает в MemOwner значение MoveTemp(InMemOwner)
```

<a id="sym-1169544"></a>

## FMetalShaderLibrary::FMetalShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 76 · prototype

```
FMetalShaderLibrary::FMetalShaderLibrary(FMetalDevice & Device,EShaderPlatform Platform,FString const & Name,const FString & InShaderLibraryFilename,const FMetalShaderLibraryHeader & InHeader,FSerializedShaderArchive && InSerializedShaders,FShaderCodeArrayType && InShaderCode,TArray<TUniquePtr<FLazyMetalLib>> && InLazyLibraries)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169526)

<a id="sym-1169545"></a>

## FMetalShaderLibrary::~FMetalShaderLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 85 · prototype

```
FMetalShaderLibrary::~FMetalShaderLibrary()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169527)

<a id="sym-1169546"></a>

## FMetalShaderLibrary::IsNativeLibrary

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 87 · prototype

```
bool FMetalShaderLibrary::IsNativeLibrary() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169528)

<a id="sym-1169547"></a>

## FMetalShaderLibrary::GetNumShaders

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 89 · prototype

```
int32 FMetalShaderLibrary::GetNumShaders() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169529)

<a id="sym-1169548"></a>

## FMetalShaderLibrary::GetNumShaderMaps

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 90 · prototype

```
int32 FMetalShaderLibrary::GetNumShaderMaps() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169530)

<a id="sym-1169549"></a>

## FMetalShaderLibrary::GetSizeBytes

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 91 · prototype

```
uint32 FMetalShaderLibrary::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169531)

<a id="sym-1169550"></a>

## FMetalShaderLibrary::GetNumShadersForShaderMap

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 92 · prototype

```
int32 FMetalShaderLibrary::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169532)

<a id="sym-1169551"></a>

## FMetalShaderLibrary::GetShaderIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 93 · prototype

```
int32 FMetalShaderLibrary::GetShaderIndex(int32 ShaderMapIndex,int32 i) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169533)

<a id="sym-1169552"></a>

## FMetalShaderLibrary::FindShaderMapIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 95 · prototype

```
int32 FMetalShaderLibrary::FindShaderMapIndex(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169534)

<a id="sym-1169553"></a>

## FMetalShaderLibrary::FindShaderIndex

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 96 · prototype

```
int32 FMetalShaderLibrary::FindShaderIndex(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169535)

<a id="sym-1169554"></a>

## FMetalShaderLibrary::GetShaderHash

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 97 · function

```
FShaderHash FMetalShaderLibrary::GetShaderHash(int32 ShaderMapIndex,int32 ShaderIndex)
```

AST · строки 97–100

```
99 Возвращает SerializedShaders.GetShaderHashes()[GetShaderIndex(ShaderMapIndex, ShaderIndex)]
```

<a id="sym-1169555"></a>

## FMetalShaderLibrary::GetShaderMapHash

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 102 · function

```
FShaderHash FMetalShaderLibrary::GetShaderMapHash(int32 ShaderMapIndex) const
```

AST · строки 102–105

```
104 Возвращает SerializedShaders.GetShaderMapHashes()[ShaderMapIndex]
```

<a id="sym-1169556"></a>

## FMetalShaderLibrary::PreloadShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 107 · function

```
bool FMetalShaderLibrary::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-1169557"></a>

## FMetalShaderLibrary::PreloadShaderMap

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 108 · function

```
bool FMetalShaderLibrary::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1169558"></a>

## FMetalShaderLibrary::CreateShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderLibrary.h, строка 110 · prototype

```
TRefCountPtr<FRHIShader> FMetalShaderLibrary::CreateShader(int32 Index,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169536)

<a id="sym-1169559"></a>

## FMetalShaderParameterCache::FMetalShaderParameterCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 20 · function

```
FMetalShaderParameterCache::FMetalShaderParameterCache()
```

AST · строки 20–29

```
22 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
24   Записывает в PackedGlobalUniforms[ArrayIndex] значение nullptr
25   Записывает в PackedGlobalUniformsSizes[ArrayIndex] значение 0
26   Записывает в PackedGlobalUniformDirty[ArrayIndex].LowVector значение 0
27   Записывает в PackedGlobalUniformDirty[ArrayIndex].HighVector значение 0
```

<a id="sym-1169560"></a>

## FMetalShaderParameterCache::ResizeGlobalUniforms

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 31 · function

```
void FMetalShaderParameterCache::ResizeGlobalUniforms(uint32 TypeIndex,uint32 UniformArraySize)
```

AST · строки 31–46

```
33 Если (!PackedGlobalUniforms[TypeIndex])
35   Записывает в PackedGlobalUniforms[TypeIndex] значение new FMetalBufferData
36   Вызывает PackedGlobalUniforms[TypeIndex]->InitWithSize(UniformArraySize)
38 Иначе
40   Записывает в PackedGlobalUniforms[TypeIndex]->Data значение (uint8*)FMemory::Realloc(PackedGlobalUniforms[TypeIndex]->Data, UniformArraySize)
41   Записывает в PackedGlobalUniforms[TypeIndex]->Len значение UniformArraySize
43 Записывает в PackedGlobalUniformsSizes[TypeIndex] значение UniformArraySize
44 Записывает в PackedGlobalUniformDirty[TypeIndex].LowVector значение 0
45 Записывает в PackedGlobalUniformDirty[TypeIndex].HighVector значение 0
```

<a id="sym-1169561"></a>

## FMetalShaderParameterCache::~FMetalShaderParameterCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 48 · function

```
FMetalShaderParameterCache::~FMetalShaderParameterCache()
```

AST · строки 48–57

```
50 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
52   Если (PackedGlobalUniforms[ArrayIndex])
54     Операция — delete PackedGlobalUniforms[ArrayIndex]
```

<a id="sym-1169562"></a>

## FMetalShaderParameterCache::Reset

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 59 · function

```
void FMetalShaderParameterCache::Reset()
```

AST · строки 59–66

```
61 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
63   Записывает в PackedGlobalUniformDirty[ArrayIndex].LowVector значение 0
64   Записывает в PackedGlobalUniformDirty[ArrayIndex].HighVector значение 0
```

<a id="sym-1169563"></a>

## FMetalShaderParameterCache::MarkAllDirty

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 68 · function

```
void FMetalShaderParameterCache::MarkAllDirty()
```

AST · строки 68–75

```
70 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
72   Записывает в PackedGlobalUniformDirty[ArrayIndex].LowVector значение 0
73   Записывает в PackedGlobalUniformDirty[ArrayIndex].HighVector значение PackedGlobalUniformsSizes[ArrayIndex] / SizeOfFloat
```

<a id="sym-1169564"></a>

## FMetalShaderParameterCache::Set

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 77 · function

```
void FMetalShaderParameterCache::Set(uint32 BufferIndexName,uint32 ByteOffset,uint32 NumBytes,const void * NewValues)
```

AST · строки 77–89

```
79 Если (NumBytes)
81   Объявляет — uint32 BufferIndex = CrossCompiler::PackedTypeNameToTypeIndex(BufferIndexName);
82   Вызывает check(BufferIndex < CrossCompiler::PACKED_TYPEINDEX_MAX)
83   Вызывает check(PackedGlobalUniforms[BufferIndex])
84   Вызывает check(ByteOffset + NumBytes <= PackedGlobalUniformsSizes[BufferIndex])
85   Записывает в PackedGlobalUniformDirty[BufferIndex].LowVector значение FMath::Min(PackedGlobalUniformDirty[BufferIndex].LowVector, ByteOffset / SizeOfFloat)
86   Записывает в PackedGlobalUniformDirty[BufferIndex].HighVector значение FMath::Max(PackedGlobalUniformDirty[BufferIndex].HighVector, (ByteOffset + NumBytes + SizeOfFloat - 1) / SizeOfFloat)
87   Вызывает FMemory::Memcpy(PackedGlobalUniforms[BufferIndex]->Data + ByteOffset, NewValues, NumBytes)
```

<a id="sym-1169565"></a>

## FMetalShaderParameterCache::CommitPackedGlobals

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.cpp, строка 91 · function

```
void FMetalShaderParameterCache::CommitPackedGlobals(FMetalStateCache * Cache,FMetalCommandEncoder * Encoder,uint32 Frequency,const FMetalShaderBindings & Bindings)
```

AST с фрагментами · строки 91–140

```
94 Цикл — for (int32 Index = 0; Index < Bindings.PackedGlobalArrays.Num(); ++Index)
96   Объявляет — int32 UniformBufferIndex = Bindings.PackedGlobalArrays[Index].TypeIndex;
99   Если (PackedGlobalUniformDirty[Index].HighVector > 0)
101     Объявляет — uint32 TotalSize = Bindings.PackedGlobalArrays[Index].Size;
102     Объявляет — uint32 SizeToUpload = PackedGlobalUniformDirty[Index].HighVector * SizeOfFloat;
105     Записывает в SizeToUpload значение TotalSize
108     Объявляет — uint32 Size = FMath::Min(TotalSize, SizeToUpload);
109     Ветка препроцессора — #if METAL_USE_METAL_SHADER_CONVERTER
110       Если (IsMetalBindlessEnabled())
112         Вызывает check(PackedGlobalUniforms[Index])
113         Объявляет — uint8 const* Bytes = PackedGlobalUniforms[Index]->Data;
115         Объявляет — FMetalBufferPtr Buffer;
116         Записывает в PackedGlobalUniforms[Index]->Len значение Size
117         Вызывает Cache->IRBindPackedUniforms((EMetalShaderStages)Frequency, UniformBufferIndex, Bytes, TotalSize, Buffer)
119       Фрагмент с неоднозначным синтаксисом — else
122     Если (Size > MetalBufferPageSize)
124       Объявляет — uint8 const* Bytes = PackedGlobalUniforms[Index]->Data;
125       Объявляет — FMetalBufferPtr Buffer = Encoder->GetRingBuffer().NewBuffer(Size, 0);
126       Вызывает FMemory::Memcpy((uint8*)Buffer->Contents(), Bytes, Size)
127       Вызывает Cache->SetShaderBuffer((EMetalShaderStages)Frequency, Buffer, nullptr, 0, Size, UniformBufferIndex, MTL::ResourceUsageRead)
129     Иначе
131       Записывает в PackedGlobalUniforms[Index]->Len значение Size
132       Вызывает Cache->SetShaderBuffer((EMetalShaderStages)Frequency, nullptr, nullptr, 0, 0, UniformBufferIndex, MTL::ResourceUsage(0))
133       Вызывает Cache->SetShaderBuffer((EMetalShaderStages)Frequency, nullptr, PackedGlobalUniforms[Index], 0, Size, UniformBufferIndex, MTL::ResourceUsageRead)
137     Записывает в PackedGlobalUniformDirty[Index].HighVector значение 0
```

<a id="sym-1169566"></a>

## FMetalShaderParameterCache::FMetalShaderParameterCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 19 · prototype

```
FMetalShaderParameterCache::FMetalShaderParameterCache()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169559)

Комментарий исходника

```
Constructor.
```

<a id="sym-1169567"></a>

## FMetalShaderParameterCache::~FMetalShaderParameterCache

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 22 · prototype

```
FMetalShaderParameterCache::~FMetalShaderParameterCache()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169561)

Комментарий исходника

```
Destructor.
```

<a id="sym-1169568"></a>

## FMetalShaderParameterCache::PrepareGlobalUniforms

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 24 · function

```
void FMetalShaderParameterCache::PrepareGlobalUniforms(uint32 TypeIndex,uint32 UniformArraySize)
```

AST · строки 24–30

```
26 Если (PackedGlobalUniformsSizes[TypeIndex] < UniformArraySize)
28   Вызывает ResizeGlobalUniforms(TypeIndex, UniformArraySize)
```

<a id="sym-1169569"></a>

## FMetalShaderParameterCache::Reset

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 35 · prototype

```
void FMetalShaderParameterCache::Reset()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169562)

Комментарий исходника

```
Invalidates all existing data.
```

<a id="sym-1169570"></a>

## FMetalShaderParameterCache::MarkAllDirty

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 40 · prototype

```
void FMetalShaderParameterCache::MarkAllDirty()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169563)

Комментарий исходника

```
Marks all uniform arrays as dirty.
```

<a id="sym-1169571"></a>

## FMetalShaderParameterCache::Set

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 45 · prototype

```
void FMetalShaderParameterCache::Set(uint32 BufferIndex,uint32 ByteOffset,uint32 NumBytes,const void * NewValues)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169564)

Комментарий исходника

```
Sets values directly into the packed uniform array
```

<a id="sym-1169572"></a>

## FMetalShaderParameterCache::CommitPackedGlobals

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 50 · prototype

```
void FMetalShaderParameterCache::CommitPackedGlobals(class FMetalStateCache * Cache,class FMetalCommandEncoder * Encoder,uint32 Frequency,const FMetalShaderBindings & Bindings)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169565)

Комментарий исходника

```
Commit shader parameters to the currently bound program.
```

<a id="sym-1169573"></a>

## FMetalShaderParameterCache::ResizeGlobalUniforms

Source/Runtime/Apple/MetalRHI/Private/Shaders/MetalShaderParameterCache.h, строка 69 · prototype

```
void FMetalShaderParameterCache::ResizeGlobalUniforms(uint32 TypeIndex,uint32 UniformArraySize)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169560)

<a id="sym-1169574"></a>

## FMetalAmplificationShader::FMetalAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.cpp, строка 15 · function

```
FMetalAmplificationShader::FMetalAmplificationShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 15–19

```
15 Инициализирует — : TMetalBaseShader<FRHIAmplificationShader, SF_Amplification>(MetalDevice)
17 Объявляет — FMetalCodeHeader Header;
18 Вызывает Init(CreateShaderDesc, Header, MTLLibraryPtr())
```

<a id="sym-1169575"></a>

## FMetalAmplificationShader::FMetalAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.cpp, строка 21 · function

```
FMetalAmplificationShader::FMetalAmplificationShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 21–25

```
21 Инициализирует — : TMetalBaseShader<FRHIAmplificationShader, SF_Amplification>(MetalDevice)
23 Объявляет — FMetalCodeHeader Header;
24 Вызывает Init(CreateShaderDesc, Header, InLibrary)
```

<a id="sym-1169576"></a>

## FMetalAmplificationShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.cpp, строка 27 · function

```
MTLFunctionPtr FMetalAmplificationShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetCompiledFunction()
```

<a id="sym-1169577"></a>

## FMetalAmplificationShader::FMetalAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.h, строка 21 · prototype

```
FMetalAmplificationShader::FMetalAmplificationShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169574)

<a id="sym-1169578"></a>

## FMetalAmplificationShader::FMetalAmplificationShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.h, строка 22 · prototype

```
FMetalAmplificationShader::FMetalAmplificationShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169575)

<a id="sym-1169579"></a>

## FMetalAmplificationShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalAmplificationShader.h, строка 24 · prototype

```
MTLFunctionPtr FMetalAmplificationShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169576)

<a id="sym-1169580"></a>

## FMetalComputeShader::FMetalComputeShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.cpp, строка 20 · function

```
FMetalComputeShader::FMetalComputeShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 20–37

```
21 Инициализирует — : TMetalBaseShader<FRHIComputeShader, SF_Compute>(Device) , NumThreadsX(0) , NumThreadsY(0) , NumThreadsZ(0)
26 Записывает в Pipeline значение nullptr
27 Объявляет — FMetalCodeHeader Header;
28 Вызывает Init(CreateShaderDesc, Header, InLibrary)
30 Ветка препроцессора — #if METAL_RHI_RAYTRACING
31   Записывает в RayTracingBindings значение Header.RayTracing
34 Записывает в NumThreadsX значение FMath::Max((int32)Header.NumThreadsX, 1)
35 Записывает в NumThreadsY значение FMath::Max((int32)Header.NumThreadsY, 1)
36 Записывает в NumThreadsZ значение FMath::Max((int32)Header.NumThreadsZ, 1)
```

<a id="sym-1169581"></a>

## FMetalComputeShader::~FMetalComputeShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.cpp, строка 39 · function

```
FMetalComputeShader::~FMetalComputeShader()
```

AST · строки 39–45

```
41 Если (Pipeline)
43   Записывает в Pipeline значение nullptr
```

<a id="sym-1169582"></a>

## FMetalComputeShader::ReleaseMetalObjects

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.cpp, строка 47 · function

```
void FMetalComputeShader::ReleaseMetalObjects()
```

AST · строки 47–51

```
49 Вызывает Pipeline.Reset()
50 Вызывает TMetalBaseShader::ReleaseMetalObjects()
```

<a id="sym-1169583"></a>

## FMetalComputeShader::GetPipeline

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.cpp, строка 53 · function

```
FMetalShaderPipelinePtr FMetalComputeShader::GetPipeline()
```

AST с фрагментами · строки 53–177

```
55 Объявляет — FScopeLock Lock(&PipelineCS);
57 Если (!Pipeline)
59   Операция — MTL_SCOPED_AUTORELEASE_POOL
61   Объявляет — MTLFunctionPtr Func = GetCompiledFunction();
62   Вызывает check(Func)
64   Объявляет — NS::Error* Error;
65   Объявляет — MTL::ComputePipelineDescriptor* Descriptor = MTL::ComputePipelineDescriptor::alloc()->init();
66   Вызывает check(Descriptor)
68   Ветка препроцессора — #if !UE_BUILD_SHIPPING
69     Если (Device.IsShaderValidationEnabled())
71       Объявляет — bool bEnableValidation = false;
74       Выбор ветви — switch((EMetalShaderValidationType)GMetalShaderValidationType)
76         Ветка EMetalShaderValidationType::All
77         Ветка EMetalShaderValidationType::ComputeOnly
78           Записывает в bEnableValidation значение true
79           Выходит из ближайшего цикла или switch — break;
80         Ветка EMetalShaderValidationType::ShaderName
82           Если (NSStringToFString(Func->name()).Contains(GMetalShaderValidationShaderName))
84             Записывает в bEnableValidation значение true
87         Ветка EMetalShaderValidationType::RenderPipelineOnly
88         Ветка default
89           Выходит из ближайшего цикла или switch — break;
92       Если (bEnableValidation)
94         Вызывает Descriptor->setShaderValidation(MTL::ShaderValidationEnabled)
99   Вызывает Descriptor->setLabel(Func->name())
100   Вызывает Descriptor->setComputeFunction(Func.get())
102   Вызывает Descriptor->setMaxTotalThreadsPerThreadgroup(NumThreadsX*NumThreadsY*NumThreadsZ)
104   Объявляет — MTL::PipelineBufferDescriptorArray* PipelineBuffers = Descriptor->buffers();
106   Объявляет — uint32 ImmutableBuffers = Bindings.ConstantBuffers | Bindings.ArgumentBuffers;
107   Цикл с условием — while(ImmutableBuffers)
109     Объявляет — uint32 Index = __builtin_ctz(ImmutableBuffers);
110     Обновляет ImmutableBuffers операцией &= с ~(1 << Index)
112     Если (Index < ML_MaxBuffers)
114       Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = PipelineBuffers->object(Index);
115       Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
118   Если (SideTableBinding > 0)
120     Объявляет — MTL::PipelineBufferDescriptor* PipelineBuffer = PipelineBuffers->object(SideTableBinding);
121     Вызывает PipelineBuffer->setMutability(MTL::MutabilityImmutable)
124   Объявляет — MTLComputePipelineStatePtr Kernel;
125   Объявляет — MTL::ComputePipelineReflection* Reflection = nullptr;
127   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
128     Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelFastValidation)
130       Объявляет — NS::Error* ComputeError = nullptr;
131       Объявляет — MTL::ComputePipelineReflection* ComputeReflection = nullptr;
133       Объявляет — NS::UInteger ComputeOption = MTL::PipelineOptionArgumentInfo | MTL::PipelineOptionBufferTypeInfo;
134       Записывает в Kernel значение NS::TransferPtr(Device.GetDevice()->newComputePipelineState(Descriptor, MTL::PipelineOption(ComputeOption), &ComputeReflection, &ComputeError))
135       Записывает в Error значение ComputeError
136       Записывает в Reflection значение ComputeReflection
138     Фрагмент с неоднозначным синтаксисом — else
141   Объявляет — NS::Error* ComputeError;
142   Записывает в Kernel значение NS::TransferPtr(Device.GetDevice()->newComputePipelineState(Descriptor, MTL::PipelineOption(0), nullptr, &ComputeError))
143   Записывает в Error значение ComputeError
146   Если (Kernel.get() == nullptr)
148     Вызывает UE_LOGF(LogRHI, Error, "*********** Error\n%ls", *NSStringToFString(GetSourceCode()))
149     Вызывает UE_LOGF(LogRHI, Fatal, "Failed to create compute kernel: %ls", *NSStringToFString(Error->description()))
152   Записывает в Pipeline значение FMetalShaderPipelinePtr(new FMetalShaderPipeline(Device))
153   Записывает в Pipeline->ComputePipelineState значение Kernel
154   Вызывает check(Pipeline->ComputePipelineState)
155   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
156     Если (Reflection)
158       Записывает в Pipeline->ComputePipelineReflection значение NS::RetainPtr(Reflection)
161     Записывает в Pipeline->ComputeSource значение GetSourceCode()
162     Вызывает Pipeline->ComputeSource->retain()
164     Если (Reflection)
166       Записывает в Pipeline->ComputeDesc значение NS::RetainPtr(Descriptor)
169   Вызывает Descriptor->release()
171   Вызывает METAL_DEBUG_OPTION(FMemory::Memzero(Pipeline->ResourceMask, sizeof(Pipeline->ResourceMask)))
173 Вызывает check(Pipeline)
174 Вызывает check(Pipeline->ComputePipelineState)
176 Возвращает FMetalShaderPipelinePtr(Pipeline)
```

<a id="sym-1169584"></a>

## FMetalComputeShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.cpp, строка 179 · function

```
MTLFunctionPtr FMetalComputeShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает GetCompiledFunction()
```

<a id="sym-1169585"></a>

## FMetalComputeShader::FMetalComputeShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.h, строка 21 · prototype

```
FMetalComputeShader::FMetalComputeShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169580)

<a id="sym-1169586"></a>

## FMetalComputeShader::~FMetalComputeShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.h, строка 22 · prototype

```
FMetalComputeShader::~FMetalComputeShader()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169581)

<a id="sym-1169587"></a>

## FMetalComputeShader::ReleaseMetalObjects

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.h, строка 25 · prototype

```
void FMetalComputeShader::ReleaseMetalObjects()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169582)

Комментарий исходника

```
Release the Metal Pipeline.
```

<a id="sym-1169588"></a>

## FMetalComputeShader::GetPipeline

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.h, строка 27 · prototype

```
FMetalShaderPipelinePtr FMetalComputeShader::GetPipeline()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169583)

<a id="sym-1169589"></a>

## FMetalComputeShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalComputeShader.h, строка 28 · prototype

```
MTLFunctionPtr FMetalComputeShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169584)

<a id="sym-1169590"></a>

## FMetalGeometryShader::FMetalGeometryShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.cpp, строка 14 · function

```
FMetalGeometryShader::FMetalGeometryShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 14–19

```
14 Инициализирует — : TMetalBaseShader<FRHIGeometryShader, SF_Geometry>(MetalDevice)
17 Объявляет — FMetalCodeHeader Header;
18 Вызывает Init(CreateShaderDesc, Header, MTLLibraryPtr())
```

<a id="sym-1169591"></a>

## FMetalGeometryShader::FMetalGeometryShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.cpp, строка 21 · function

```
FMetalGeometryShader::FMetalGeometryShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 21–26

```
21 Инициализирует — : TMetalBaseShader<FRHIGeometryShader, SF_Geometry>(MetalDevice)
24 Объявляет — FMetalCodeHeader Header;
25 Вызывает Init(CreateShaderDesc, Header, InLibrary)
```

<a id="sym-1169592"></a>

## FMetalGeometryShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.cpp, строка 28 · function

```
MTLFunctionPtr FMetalGeometryShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetCompiledFunction()
```

<a id="sym-1169593"></a>

## FMetalGeometryShader::FMetalGeometryShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.h, строка 22 · prototype

```
FMetalGeometryShader::FMetalGeometryShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169590)

<a id="sym-1169594"></a>

## FMetalGeometryShader::FMetalGeometryShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.h, строка 23 · prototype

```
FMetalGeometryShader::FMetalGeometryShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169591)

<a id="sym-1169595"></a>

## FMetalGeometryShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalGeometryShader.h, строка 25 · prototype

```
MTLFunctionPtr FMetalGeometryShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169592)

<a id="sym-1169596"></a>

## FMetalMeshShader::FMetalMeshShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.cpp, строка 14 · function

```
FMetalMeshShader::FMetalMeshShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 14–19

```
15 Инициализирует — : TMetalBaseShader<FRHIMeshShader, SF_Mesh>(MetalDevice)
17 Объявляет — FMetalCodeHeader Header;
18 Вызывает Init(CreateShaderDesc, Header, MTLLibraryPtr())
```

<a id="sym-1169597"></a>

## FMetalMeshShader::FMetalMeshShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.cpp, строка 21 · function

```
FMetalMeshShader::FMetalMeshShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 21–26

```
22 Инициализирует — : TMetalBaseShader<FRHIMeshShader, SF_Mesh>(MetalDevice)
24 Объявляет — FMetalCodeHeader Header;
25 Вызывает Init(CreateShaderDesc, Header, InLibrary)
```

<a id="sym-1169598"></a>

## FMetalMeshShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.cpp, строка 28 · function

```
MTLFunctionPtr FMetalMeshShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetCompiledFunction()
```

<a id="sym-1169599"></a>

## FMetalMeshShader::FMetalMeshShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.h, строка 22 · prototype

```
FMetalMeshShader::FMetalMeshShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169596)

<a id="sym-1169600"></a>

## FMetalMeshShader::FMetalMeshShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.h, строка 23 · prototype

```
FMetalMeshShader::FMetalMeshShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169597)

<a id="sym-1169601"></a>

## FMetalMeshShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalMeshShader.h, строка 25 · prototype

```
MTLFunctionPtr FMetalMeshShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169598)

<a id="sym-1169602"></a>

## FMetalPixelShader::FMetalPixelShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.cpp, строка 14 · function

```
FMetalPixelShader::FMetalPixelShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 14–19

```
15 Инициализирует — : TMetalBaseShader<FRHIPixelShader, SF_Pixel>(MetalDevice)
17 Объявляет — FMetalCodeHeader Header;
18 Вызывает Init(CreateShaderDesc, Header, MTLLibraryPtr())
```

<a id="sym-1169603"></a>

## FMetalPixelShader::FMetalPixelShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.cpp, строка 21 · function

```
FMetalPixelShader::FMetalPixelShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 21–26

```
22 Инициализирует — : TMetalBaseShader<FRHIPixelShader, SF_Pixel>(MetalDevice)
24 Объявляет — FMetalCodeHeader Header;
25 Вызывает Init(CreateShaderDesc, Header, InLibrary)
```

<a id="sym-1169604"></a>

## FMetalPixelShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.cpp, строка 28 · function

```
MTLFunctionPtr FMetalPixelShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetCompiledFunction()
```

<a id="sym-1169605"></a>

## FMetalPixelShader::FMetalPixelShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.h, строка 21 · prototype

```
FMetalPixelShader::FMetalPixelShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169602)

<a id="sym-1169606"></a>

## FMetalPixelShader::FMetalPixelShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.h, строка 22 · prototype

```
FMetalPixelShader::FMetalPixelShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169603)

<a id="sym-1169607"></a>

## FMetalPixelShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalPixelShader.h, строка 24 · prototype

```
MTLFunctionPtr FMetalPixelShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169604)

<a id="sym-1169608"></a>

## FMetalRayShader::FMetalRayShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.cpp, строка 13 · function

```
FMetalRayShader::FMetalRayShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency InFrequency,MTLLibraryPtr InLibrary)
```

AST · строки 13–147

```
14 Инициализирует — : FRHIRayTracingShader(InFrequency) , Frequency(InFrequency)
17 Вызывает check(IsRayTracingShaderFrequency(InFrequency))
18 Объявляет — FMetalCodeHeader Header;
19 Объявляет — FShaderResourceTable SRT;
21 Объявляет — FShaderCodeReader ShaderCodeReader(CreateShaderDesc.Code);
23 Объявляет — uint8 OfflineCompiledFlag = 0;
24 Объявляет — IRShaderStage DefaultBytecodeType, ExtendedBytecodeType;
26 Объявляет — FMemoryReaderView Ar(CreateShaderDesc.Code, true);
27 Вызывает Ar.SetLimitSize(ShaderCodeReader.GetActualShaderCodeSize())
28 Операция — Ar << OfflineCompiledFlag
29 Вызывает check(OfflineCompiledFlag)
31 Вызывает Header.Serialize(Ar, SRT)
33 Вызывает check(Header.Frequency == InFrequency)
35 Записывает в DefaultBytecodeType значение (IRShaderStage)Header.RayTracing.DefaultBytecodeStage
36 Записывает в ExtendedBytecodeType значение (IRShaderStage)Header.RayTracing.ExtendedBytecodeStage
37 Вызывает check(DefaultBytecodeType || ExtendedBytecodeType)
39 Записывает в EntryPoint значение Header.RayTracing.EntryPoint
40 Записывает в AnyHitEntryPoint значение Header.RayTracing.AnyHitEntryPoint
41 Записывает в IntersectionEntryPoint значение Header.RayTracing.IntersectionEntryPoint
43 Вызывает UE::RHICore::InitStaticUniformBufferSlots(this)
45 Записывает в GlobalRootParams значение Header.RayTracing.GlobalRootParams
46 Записывает в LocalRootParams значение Header.RayTracing.LocalRootParams
49 Объявляет — constexpr bool bCompileRayTracingShadersAsBinary = false;
51 Выбор ветви — switch (InFrequency)
53   Ветка SF_RayGen
55     Вызывает check(DefaultBytecodeType == IRShaderStageRayGeneration)
57     Записывает в RayGen значение new FMetalRayGenShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, EntryPoint, bCompileRayTracingShadersAsBinary)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка SF_RayMiss
62     Вызывает check(DefaultBytecodeType == IRShaderStageMiss)
64     Записывает в Miss значение new FMetalRayMissShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, EntryPoint, bCompileRayTracingShadersAsBinary)
65     Выходит из ближайшего цикла или switch — break;
67   Ветка SF_RayCallable
69     Вызывает check(DefaultBytecodeType == IRShaderStageCallable)
71     Записывает в Callable значение new FMetalRayCallableShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, EntryPoint, bCompileRayTracingShadersAsBinary)
72     Выходит из ближайшего цикла или switch — break;
74   Ветка SF_RayHitGroup
76     Выбор ветви — switch (DefaultBytecodeType)
78       Ветка IRShaderStageClosestHit
80         Записывает в ClosestHit значение new FMetalHitGroupShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, EntryPoint, bCompileRayTracingShadersAsBinary, false)
81         Выходит из ближайшего цикла или switch — break;
83       Ветка IRShaderStageAnyHit
85         Записывает в AnyHitAndIntersection значение new FMetalHitGroupShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, AnyHitEntryPoint, bCompileRayTracingShadersAsBinary, false)
86         Выходит из ближайшего цикла или switch — break;
88       Ветка IRShaderStageIntersection
90         Записывает в AnyHitAndIntersection значение new FMetalHitGroupShader(Device, CreateShaderDesc, InLibrary, DefaultBytecodeType, IntersectionEntryPoint, bCompileRayTracingShadersAsBinary, false)
91         Выходит из ближайшего цикла или switch — break;
93       Ветка default
94         Вызывает checkf(false, TEXT("Invalid default bytecode type %u"), (uint32)DefaultBytecodeType)
95         Выходит из ближайшего цикла или switch — break;
98     Выбор ветви — switch (ExtendedBytecodeType)
100       Ветка IRShaderStageAnyHit
102         Вызывает check(!AnyHitAndIntersection)
103         Записывает в AnyHitAndIntersection значение new FMetalHitGroupShader(Device, CreateShaderDesc, InLibrary, ExtendedBytecodeType, AnyHitEntryPoint, bCompileRayTracingShadersAsBinary, true)
104         Выходит из ближайшего цикла или switch — break;
106       Ветка IRShaderStageIntersection
108         Вызывает check(!AnyHitAndIntersection)
109         Записывает в AnyHitAndIntersection значение new FMetalHitGroupShader(Device, CreateShaderDesc, InLibrary, ExtendedBytecodeType, IntersectionEntryPoint, bCompileRayTracingShadersAsBinary, true)
110         Выходит из ближайшего цикла или switch — break;
112       Ветка IRShaderStageInvalid
114         Выходит из ближайшего цикла или switch — break;
116       Ветка default
117         Вызывает checkf(false, TEXT("Invalid extended bytecode type %u"), (uint32)ExtendedBytecodeType)
118         Выходит из ближайшего цикла или switch — break;
121     Выходит из ближайшего цикла или switch — break;
123   Ветка default
125     Вызывает checkf(false, TEXT("Bad raytracing shader frequency %u"), InFrequency)
126     Выходит из ближайшего цикла или switch — break;
130 Записывает в RayTracingPayloadType значение Header.RayTracing.PayloadType
131 Записывает в RayTracingPayloadSize значение Header.RayTracing.PayloadSize
133 Вызывает checkf(RayTracingPayloadType != 0, TEXT("Ray Tracing Shader must not have an empty payload type!"))
134 Вызывает checkf(RayTracingPayloadType != 0xFAFAFAFA, TEXT("Ray Tracing Shader did not set payload type"))
135 Вызывает checkf( (FMath::CountBits(RayTracingPayloadType) == 1 && (InFrequency == SF_RayHitGroup || InFrequency == SF_RayMiss || InFrequency == SF_RayCallable)) || (FMath::CountBits(RayTracingPayloadType) >= 1 && (InFrequency == SF_RayGen)), TEXT("Ray Tracing Shader has %d bits set, which is not the expected count for shader frequency %d"), FMath::CountBits(RayTracingPayloadType), int(InFrequency) )
141 Записывает в GlobalRootSignatureStartIdx значение FRHIShaderBindingLayout::MaxUniformBufferEntries
143 Записывает в GlobalRootSignature значение CreateRootSignature(GlobalRootParams, false)
144 Записывает в GlobalRootSignatureSize значение CalculateRootSignatureSize(GlobalRootSignature)
145 Записывает в LocalRootSignature значение CreateRootSignature(LocalRootParams, true)
146 Записывает в LocalBindingDataSize значение LocalRootSignatureSize = CalculateRootSignatureSize(LocalRootSignature)
```

<a id="sym-1169609"></a>

## FMetalRayShader::~FMetalRayShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.cpp, строка 149 · function

```
FMetalRayShader::~FMetalRayShader()
```

AST · строки 149–159

```
151 Если (GlobalRootSignature)
153   Вызывает IRRootSignatureDestroy(GlobalRootSignature)
155 Если (LocalRootSignature)
157   Вызывает IRRootSignatureDestroy(LocalRootSignature)
```

<a id="sym-1169610"></a>

## FMetalRayShader::ReleaseMetalObjects

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.cpp, строка 161 · function

```
void FMetalRayShader::ReleaseMetalObjects()
```

AST · строки 161–168

```
163 Если (RayGen)
163   Вызывает RayGen->ReleaseMetalObjects()
164 Если (Miss)
164   Вызывает Miss->ReleaseMetalObjects()
165 Если (Callable)
165   Вызывает Callable->ReleaseMetalObjects()
166 Если (ClosestHit)
166   Вызывает ClosestHit->ReleaseMetalObjects()
167 Если (AnyHitAndIntersection)
167   Вызывает AnyHitAndIntersection->ReleaseMetalObjects()
```

<a id="sym-1169611"></a>

## FMetalRayShader::CreateRootSignature

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.cpp, строка 170 · function

```
IRRootSignature * FMetalRayShader::CreateRootSignature(const TArray<IRRootParameter1> & InRootParams,bool bIsLocal)
```

AST · строки 170–205

```
172 Объявляет — TArray<IRRootParameter1> RootParams;
174 Если (!bIsLocal)
177   Цикл — for(uint32_t RegisterIdx = 0; RegisterIdx < FRHIShaderBindingLayout::MaxUniformBufferEntries; RegisterIdx++)
179     Объявляет — IRRootParameter1 RootParam;
180     Записывает в RootParam.ParameterType значение IRRootParameterTypeCBV
181     Записывает в RootParam.ShaderVisibility значение IRShaderVisibility::IRShaderVisibilityAll
182     Записывает в RootParam.Descriptor.ShaderRegister значение RegisterIdx
183     Записывает в RootParam.Descriptor.RegisterSpace значение UE_HLSL_SPACE_STATIC_SHADER_BINDINGS
184     Записывает в RootParam.Descriptor.Flags значение IRRootDescriptorFlagDataStaticWhileSetAtExecute
186     Вызывает RootParams.Add(RootParam)
189 Вызывает RootParams.Append(InRootParams)
191 Объявляет — IRVersionedRootSignatureDescriptor RootSignatureDescriptor;
193 Записывает в RootSignatureDescriptor.version значение IRRootSignatureVersion_1_1
194 Записывает в RootSignatureDescriptor.desc_1_1.Flags значение bIsLocal ? IRRootSignatureFlagLocalRootSignature : IRRootSignatureFlagNone
195 Записывает в RootSignatureDescriptor.desc_1_1.pStaticSamplers значение StaticSamplerDescs
196 Записывает в RootSignatureDescriptor.desc_1_1.NumStaticSamplers значение UE_ARRAY_COUNT(StaticSamplerDescs)
198 Записывает в RootSignatureDescriptor.desc_1_1.pParameters значение (IRRootParameter1 *)(RootParams.GetData())
199 Записывает в RootSignatureDescriptor.desc_1_1.NumParameters значение RootParams.Num()
201 Объявляет — IRError* RootSignatureCreationError = nullptr;
202 Объявляет — IRRootSignature* RootSignature = IRRootSignatureCreateFromDescriptor(&RootSignatureDescriptor, &RootSignatureCreationError);
203 Вызывает check(RootSignature && !RootSignatureCreationError)
204 Возвращает RootSignature
```

<a id="sym-1169612"></a>

## FMetalRayShader::CalculateRootSignatureSize

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.cpp, строка 207 · function

```
uint32 FMetalRayShader::CalculateRootSignatureSize(IRRootSignature * RootSignature)
```

AST · строки 207–227

```
209 Объявляет — size_t ResourceCount = IRRootSignatureGetResourceCount(RootSignature);
210 Если (ResourceCount == 0)
212   Возвращает 0
215 Объявляет — IRResourceLocation* ResourceLocations = new IRResourceLocation[ResourceCount];
216 Вызывает memset(ResourceLocations, 0xFF, ResourceCount * sizeof(IRResourceLocation))
217 Вызывает IRRootSignatureGetResourceLocations(RootSignature, ResourceLocations)
219 Объявляет — uint32 RootSignatureSize = 0;
220 Цикл — for (uint32 i = 0; i < ResourceCount; ++i)
222   Обновляет RootSignatureSize операцией += с ResourceLocations[i].sizeBytes
225 Операция — delete[] ResourceLocations
226 Возвращает RootSignatureSize
```

<a id="sym-1169613"></a>

## FMetalBaseRayShader::FMetalBaseRayShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 21 · function

```
FMetalBaseRayShader::FMetalBaseRayShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary,IRShaderStage InShaderStage,FString & InEntryPoint,bool bInCompileAsBinary,bool bUseExtendedCodeSection=false)
```

AST · строки 21–29

```
22 Инициализирует — : TMetalBaseShader<BaseResourceType, ShaderType>(MetalDevice), bCompileAsBinary(bInCompileAsBinary), ShaderStage(InShaderStage), EntryPoint(InEntryPoint)
27 Объявляет — FMetalCodeHeader Header;
28 Вызывает TMetalBaseShader<BaseResourceType, ShaderType>::Init(CreateShaderDesc, Header, InLibrary, bCompileAsBinary, bUseExtendedCodeSection)
```

<a id="sym-1169614"></a>

## FMetalBaseRayShader::GetShaderStage

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 31 · function

```
IRShaderStage FMetalBaseRayShader::GetShaderStage()
```

AST · строки 31–34

```
33 Возвращает ShaderStage
```

<a id="sym-1169615"></a>

## FMetalBaseRayShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 36 · function

```
MTLFunctionPtr FMetalBaseRayShader::GetFunction()
```

AST · строки 36–39

```
38 Возвращает TMetalBaseShader<BaseResourceType, ShaderType>::GetCompiledFunction(false, -1, bCompileAsBinary)
```

<a id="sym-1169616"></a>

## FMetalBaseRayShader::GetFunctionName

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 41 · function

```
FString FMetalBaseRayShader::GetFunctionName()
```

AST · строки 41–44

```
43 Возвращает EntryPoint
```

<a id="sym-1169617"></a>

## FMetalRayShader::FMetalRayShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 56 · prototype

```
FMetalRayShader FMetalRayShader::FMetalRayShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency InFrequency,MTLLibraryPtr InLibrary=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169618"></a>

## FMetalRayShader::~FMetalRayShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 57 · prototype

```
FMetalRayShader::~FMetalRayShader()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169609)

<a id="sym-1169619"></a>

## FMetalRayShader::ReleaseMetalObjects

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 60 · prototype

```
void FMetalRayShader::ReleaseMetalObjects()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169610)

Комментарий исходника

```
Releases MTLFunction and MTLLibrary references on all sub-shaders.
```

<a id="sym-1169620"></a>

## FMetalRayShader::GetGlobalRootSignature

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 62 · function

```
IRRootSignature * FMetalRayShader::GetGlobalRootSignature() const
```

AST · строки 62–62

```
62 Возвращает GlobalRootSignature
```

<a id="sym-1169621"></a>

## FMetalRayShader::GetLocalRootSignature

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 63 · function

```
IRRootSignature * FMetalRayShader::GetLocalRootSignature() const
```

AST · строки 63–63

```
63 Возвращает LocalRootSignature
```

<a id="sym-1169622"></a>

## FMetalRayShader::GetGlobalRootParams

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 65 · function

```
const TArray<IRRootParameter1> & FMetalRayShader::GetGlobalRootParams() const
```

Границы Ctags · строки 65–65

```
65 Возвращает GlobalRootParams
```

<a id="sym-1169623"></a>

## FMetalRayShader::GetLocalRootParams

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 66 · function

```
const TArray<IRRootParameter1> & FMetalRayShader::GetLocalRootParams() const
```

Границы Ctags · строки 66–66

```
66 Возвращает LocalRootParams
```

<a id="sym-1169624"></a>

## FMetalRayShader::GetGlobalRootSignatureSize

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 68 · function

```
uint32 FMetalRayShader::GetGlobalRootSignatureSize() const
```

AST · строки 68–68

```
68 Возвращает GlobalRootSignatureSize
```

<a id="sym-1169625"></a>

## FMetalRayShader::GetLocalRootSignatureSize

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 69 · function

```
uint32 FMetalRayShader::GetLocalRootSignatureSize() const
```

AST · строки 69–69

```
69 Возвращает LocalRootSignatureSize
```

<a id="sym-1169626"></a>

## FMetalRayShader::GetRayGenFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 81 · function

```
MTLFunctionPtr FMetalRayShader::GetRayGenFunction()
```

Возвращает результат RayGen->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает RayGen->GetFunction()
```

<a id="sym-1169627"></a>

## FMetalRayShader::GetMissFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 82 · function

```
MTLFunctionPtr FMetalRayShader::GetMissFunction()
```

Возвращает результат Miss->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Miss->GetFunction()
```

<a id="sym-1169628"></a>

## FMetalRayShader::GetCallableFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 83 · function

```
MTLFunctionPtr FMetalRayShader::GetCallableFunction()
```

Возвращает результат Callable->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Callable->GetFunction()
```

<a id="sym-1169629"></a>

## FMetalRayShader::GetClosestHitFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 84 · function

```
MTLFunctionPtr FMetalRayShader::GetClosestHitFunction()
```

Возвращает результат ClosestHit->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает ClosestHit->GetFunction()
```

<a id="sym-1169630"></a>

## FMetalRayShader::GetAnyHitAndIntersectionFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 85 · function

```
MTLFunctionPtr FMetalRayShader::GetAnyHitAndIntersectionFunction()
```

Возвращает результат AnyHitAndIntersection->GetFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает AnyHitAndIntersection->GetFunction()
```

<a id="sym-1169631"></a>

## FMetalRayShader::GetEntryPointFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 87 · function

```
MTLFunctionPtr FMetalRayShader::GetEntryPointFunction()
```

AST · строки 87–97

```
89 Выбор ветви — switch (Frequency)
91   Ветка SF_RayGen
91     Возвращает GetRayGenFunction()
92   Ветка SF_RayMiss
92     Возвращает GetMissFunction()
93   Ветка SF_RayCallable
93     Возвращает GetCallableFunction()
94   Ветка SF_RayHitGroup
94     Возвращает GetClosestHitFunction()
96 Возвращает nullptr
```

<a id="sym-1169632"></a>

## FMetalRayShader::GetShaderFrequency

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 99 · function

```
EShaderFrequency FMetalRayShader::GetShaderFrequency() const
```

AST · строки 99–99

```
99 Возвращает Frequency
```

<a id="sym-1169633"></a>

## FMetalRayShader::HasVisibleFunctionEntryPoint

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 101 · function

```
bool FMetalRayShader::HasVisibleFunctionEntryPoint() const
```

AST · строки 101–101

```
101 Возвращает RayGen || Miss || Callable || ClosestHit
```

<a id="sym-1169634"></a>

## FMetalRayShader::HasIntersectionFunctionEntryPoint

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 102 · function

```
bool FMetalRayShader::HasIntersectionFunctionEntryPoint() const
```

AST · строки 102–102

```
102 Возвращает AnyHitAndIntersection
```

<a id="sym-1169635"></a>

## FMetalRayShader::GetGlobalRootSignatureStartIdx

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 104 · function

```
uint32 FMetalRayShader::GetGlobalRootSignatureStartIdx() const
```

AST · строки 104–104

```
104 Возвращает GlobalRootSignatureStartIdx
```

<a id="sym-1169636"></a>

## FMetalRayShader::CreateRootSignature

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 107 · prototype

```
IRRootSignature * FMetalRayShader::CreateRootSignature(const TArray<IRRootParameter1> & RootParams,bool bIsLocal)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169611)

<a id="sym-1169637"></a>

## FMetalRayShader::CalculateRootSignatureSize

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalRayShader.h, строка 108 · prototype

```
uint32 FMetalRayShader::CalculateRootSignatureSize(IRRootSignature * RootSignature)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169612)

<a id="sym-1169638"></a>

## FMetalVertexShader::FMetalVertexShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.cpp, строка 14 · function

```
FMetalVertexShader::FMetalVertexShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 14–19

```
15 Инициализирует — : TMetalBaseShader<FRHIVertexShader, SF_Vertex>(MetalDevice)
17 Объявляет — FMetalCodeHeader Header;
18 Вызывает Init(CreateShaderDesc, Header, MTLLibraryPtr())
```

<a id="sym-1169639"></a>

## FMetalVertexShader::FMetalVertexShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.cpp, строка 21 · function

```
FMetalVertexShader::FMetalVertexShader(FMetalDevice & MetalDevice,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

AST · строки 21–26

```
22 Инициализирует — : TMetalBaseShader<FRHIVertexShader, SF_Vertex>(MetalDevice)
24 Объявляет — FMetalCodeHeader Header;
25 Вызывает Init(CreateShaderDesc, Header, InLibrary)
```

<a id="sym-1169640"></a>

## FMetalVertexShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.cpp, строка 28 · function

```
MTLFunctionPtr FMetalVertexShader::GetFunction()
```

Возвращает результат GetCompiledFunction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetCompiledFunction()
```

<a id="sym-1169641"></a>

## FMetalVertexShader::GetObjectFunctionForGeometryEmulation

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.cpp, строка 34 · function

```
MTLFunctionPtr FMetalVertexShader::GetObjectFunctionForGeometryEmulation()
```

Возвращает результат GetCompiledFunction с аргументами false, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GetCompiledFunction(false, 0)
```

<a id="sym-1169642"></a>

## FMetalVertexShader::FMetalVertexShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.h, строка 21 · prototype

```
FMetalVertexShader::FMetalVertexShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169638)

<a id="sym-1169643"></a>

## FMetalVertexShader::FMetalVertexShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.h, строка 22 · prototype

```
FMetalVertexShader::FMetalVertexShader(FMetalDevice & Device,const FRHICreateShaderDesc & CreateShaderDesc,MTLLibraryPtr InLibrary)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169639)

<a id="sym-1169644"></a>

## FMetalVertexShader::GetFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.h, строка 24 · prototype

```
MTLFunctionPtr FMetalVertexShader::GetFunction()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169640)

<a id="sym-1169645"></a>

## FMetalVertexShader::GetObjectFunctionForGeometryEmulation

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/MetalVertexShader.h, строка 26 · prototype

```
MTLFunctionPtr FMetalVertexShader::GetObjectFunctionForGeometryEmulation()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169641)

<a id="sym-1169646"></a>

## ValidateVersion

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 30 · prototype

```
MTL::LanguageVersion ValidateVersion(uint32 Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169647"></a>

## TMetalBaseShader::TMetalBaseShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 91 · function

```
TMetalBaseShader::TMetalBaseShader(FMetalDevice & MetalDevice)
```

AST · строки 91–94

```
91 Инициализирует — : Device(MetalDevice)
92 Пустое тело функции.
```

<a id="sym-1169648"></a>

## TMetalBaseShader::~TMetalBaseShader

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 96 · function

```
TMetalBaseShader::~TMetalBaseShader()
```

Передаёт управление this->Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает this->Destroy()
```

<a id="sym-1169649"></a>

## TMetalBaseShader::Init

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 101 · prototype

```
void TMetalBaseShader::Init(const FRHICreateShaderDesc & CreateShaderDesc,FMetalCodeHeader & Header,MTLLibraryPtr InLibrary,bool bBinaryCompiled=false,bool bUseExtendedCodeSection=false)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169655)

<a id="sym-1169650"></a>

## TMetalBaseShader::Destroy

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 102 · prototype

```
void TMetalBaseShader::Destroy()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169656)

<a id="sym-1169651"></a>

## TMetalBaseShader::ReleaseMetalObjects

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 106 · function

```
void TMetalBaseShader::ReleaseMetalObjects()
```

AST · строки 106–112

```
108 Объявляет — FMetalCompiledShaderKey Key(SourceLen, SourceCRC, bIsExtendedBytecode, LibrarySeed);
109 Вызывает GetMetalCompiledShaderCache().Remove(Key)
110 Вызывает Library.reset()
111 Вызывает Function.reset()
```

<a id="sym-1169652"></a>

## TMetalBaseShader::GetFunctionName

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 114 · function

```
FString TMetalBaseShader::GetFunctionName()
```

AST · строки 114–117

```
116 Возвращает FString::Printf(TEXT("Main_%0.8x_%0.8x"), SourceLen, SourceCRC)
```

<a id="sym-1169653"></a>

## TMetalBaseShader::GetSourceCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 122 · prototype

```
NS::String * TMetalBaseShader::GetSourceCode()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169657)

Комментарий исходника

```
Gets the Metal source code as an NSString if available or build a string with the hash & function name inside instead.
```

<a id="sym-1169654"></a>

## TMetalBaseShader::GetCompiledFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 128 · prototype

```
MTLFunctionPtr TMetalBaseShader::GetCompiledFunction(bool const bAsync=false,const int32 FunctionIndex=-1,bool bCompileToBinary=false)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169658)

<a id="sym-1169655"></a>

## TMetalBaseShader::Init

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 138 · function

```
void TMetalBaseShader::Init(const FRHICreateShaderDesc & CreateShaderDesc,FMetalCodeHeader & Header,MTLLibraryPtr InLibrary,bool bBinaryCompiled,bool bUseExtendedCodeSection)
```

AST с фрагментами · строки 138–431

```
140 Объявляет — FShaderCodeReader ShaderCode(CreateShaderDesc.Code);
142 Объявляет — FMemoryReaderView Ar(CreateShaderDesc.Code, true);
144 Вызывает Ar.SetLimitSize(ShaderCode.GetActualShaderCodeSize())
147 Объявляет — uint8 OfflineCompiledFlag;
148 Операция — Ar << OfflineCompiledFlag
149 Вызывает check(OfflineCompiledFlag == 0 || OfflineCompiledFlag == 1)
152 Вызывает Header.Serialize(Ar, BaseResourceType::ShaderResourceTable)
154 Вызывает ValidateVersion(Header.Version)
156 Записывает в SourceLen значение Header.SourceLen
157 Записывает в SourceCRC значение Header.SourceCRC
160 Вызывает UE_CLOGF(Header.SourceLen == 0 || Header.SourceCRC == 0, LogMetal, Fatal, "Invalid Shader Bytecode provided.")
163 Объявляет — int32 CodeOffset = Ar.Tell();
164 Объявляет — uint32 BufferSize = ShaderCode.GetActualShaderCodeSize() - CodeOffset;
165 Объявляет — const ANSICHAR* SourceCode = (ANSICHAR*)CreateShaderDesc.Code.GetData() + CodeOffset;
167 Если (bUseExtendedCodeSection)
169   Объявляет — int32 ExtendedCodeDataOffset = Header.RayTracing.ExtendedCodeDataOffset;
170   Объявляет — int32 ExtendedCodeDataSize = Header.RayTracing.ExtendedCodeDataSize;
172   Объявляет — ANSICHAR const* SourceCodeExtended = nullptr;
173   Если (ExtendedCodeDataOffset != -1 && ExtendedCodeDataSize != -1)
175     Объявляет — int32 ExtendedCodeStartOffset = CodeOffset + ExtendedCodeDataOffset;
176     Записывает в SourceCodeExtended значение (ANSICHAR*)CreateShaderDesc.Code.GetData() + ExtendedCodeStartOffset
178   Иначе
180     Записывает в SourceCodeExtended значение (ANSICHAR*)ShaderCode.FindOptionalDataAndSize(EShaderOptionalDataKey::VendorExtension, ExtendedCodeDataSize)
183   Вызывает check(SourceCodeExtended)
184   Вызывает check(ExtendedCodeDataSize != 0)
186   Записывает в BufferSize значение (uint32)ExtendedCodeDataSize
187   Записывает в SourceCode значение SourceCodeExtended
189   Записывает в bIsExtendedBytecode значение true
193 Вызывает UE_CLOG(InLibrary && !(Header.CompileFlags & (1 << CFLAG_Archive)), LogMetal, Warning, TEXT("Shader being loaded wasn't marked for archiving but a MTLLibrary was provided - this is unsupported."))
195 Если (!OfflineCompiledFlag)
197   Вызывает UE_LOGF(LogMetal, Display, "Loaded a text shader (will be slower to load)")
200 Объявляет — const bool bOfflineCompile = (OfflineCompiledFlag > 0);
201 Объявляет — const bool bUseMetalShaderConverter = EnumHasAnyFlags(Header.Bindings.Flags, EMetalBindingsFlags::UseMetalShaderConverter);
203 Объявляет — const ANSICHAR* ShaderSource = ShaderCode.FindOptionalData(EShaderOptionalDataKey::SourceCode);
204 Объявляет — bool bHasShaderSource = false;
205 Объявляет — static bool bForceTextShaders = false;
207 Если (!bUseMetalShaderConverter)
209   Записывает в bForceTextShaders значение FParse::Param(FCommandLine::Get(),TEXT("metalshaderdebug"))
210   Записывает в bHasShaderSource значение (ShaderSource && FCStringAnsi::Strlen(ShaderSource) > 0)
213 Если (!bHasShaderSource)
215   Ветка препроцессора — #if !UE_BUILD_SHIPPING
216     Если (bForceTextShaders)
218       Записывает в MetalCodeNSString значение FMetalShaderDebugCache::Get().GetShaderCode(SourceLen, SourceCRC)
219       Если (MetalCodeNSString)
221         Вызывает MetalCodeNSString->retain()
223       Иначе
225         Вызывает UE_LOGF(LogMetal, Warning, "-metalshaderdebug was used but shader source are unavailable, please use r.Shaders.ExtraData=1 or enable AllowsRuntimeShaderCompiling for the platform and add CFLAG_Debug to this shader before cooking.")
230 Иначе
230   Если (bOfflineCompile && bHasShaderSource)
232     Записывает в MetalCodeNSString значение NS::String::string(ShaderSource, NS::UTF8StringEncoding)
233     Вызывает check(MetalCodeNSString)
234     Вызывает MetalCodeNSString->retain()
237 Записывает в Library значение InLibrary
239 Записывает в LibrarySeed значение reinterpret_cast<uint64>(CreateShaderDesc.Library)
241 Объявляет — bool bNeedsCompiling = false;
243 Объявляет — FMetalCompiledShaderKey Key(Header.SourceLen, Header.SourceCRC, bIsExtendedBytecode, LibrarySeed);
245 Объявляет — FCachedCompiledShader CachedShader = GetMetalCompiledShaderCache().Find(Key);
246 Записывает в Function значение CachedShader.Function
247 Если (!Library && Function)
249   Записывает в Library значение CachedShader.Library
251 Иначе
253   Записывает в bNeedsCompiling значение true
256 Записывает в Bindings значение Header.Bindings
257 Если (bNeedsCompiling || !Library)
259   Фрагмент с неоднозначным синтаксисом — if (bOfflineCompile METAL_DEBUG_OPTION(&& !(bHasShaderSource && bForceTextShaders)))
261   Если (InLibrary)
263     Записывает в Library значение InLibrary
265   Иначе
268     Вызывает check(!(Header.CompileFlags & (1 << CFLAG_Archive)) || BufferSize > 0)
269     Объявляет — dispatch_data_t GCDBuffer;
270     Если (CreateShaderDesc.CodeOwner.IsValid())
273       Объявляет — __block auto OwnerCopy = CreateShaderDesc.CodeOwner;
274       Записывает в GCDBuffer значение dispatch_data_create(SourceCode, BufferSize, nil, ^{ OwnerCopy.Reset(); })
282       Если (LibrarySeed != 0)
284         Объявляет — uint64* SeedData = new uint64;
285         Записывает в *SeedData значение LibrarySeed
286         Объявляет — dispatch_data_t SeedBuffer = dispatch_data_create(SeedData, sizeof(uint64), nil, ^{ delete SeedData; });
287         Объявляет — dispatch_data_t CombinedBuffer = dispatch_data_create_concat(GCDBuffer, SeedBuffer);
288         Вызывает dispatch_release(GCDBuffer)
289         Вызывает dispatch_release(SeedBuffer)
290         Записывает в GCDBuffer значение CombinedBuffer
293     Иначе
296       Записывает в GCDBuffer значение dispatch_data_create(SourceCode, BufferSize, nil, DISPATCH_DATA_DESTRUCTOR_DEFAULT)
300     Объявляет — NS::Error* AError;
301     Записывает в Library значение NS::TransferPtr(Device.GetDevice()->newLibrary(GCDBuffer, &AError))
302     Вызывает dispatch_release(GCDBuffer)
304     Если (!Library)
306       Вызывает UE_LOGF(LogMetal, Display, "Failed to create library: %ls", *NSStringToFString(AError->description()))
310   Операция — else { MTL_SCOPED_AUTORELEASE_POOL
314   Объявляет — NS::String* ShaderString = ((OfflineCompiledFlag == 0) ? NS::String::string(SourceCode, NS::UTF8StringEncoding) : MetalCodeNSString);
316   Объявляет — FString FinalShaderString;
317   Объявляет — const FString ShaderName = ShaderCode.FindOptionalData(FShaderCodeName::Key);
318   Если (ShaderName.Len())
320     Записывает в FinalShaderString значение FString::Printf(TEXT("// %s\n"), *ShaderName)
323   Обновляет FinalShaderString операцией += с NSStringToFString(ShaderString)
324   Вызывает FinalShaderString.Replace(TEXT("#pragma once"), TEXT(""))
325   Объявляет — NS::String* NewShaderString = FStringToNSString(FinalShaderString);
327   Объявляет — MTL::CompileOptions* CompileOptions = MTL::CompileOptions::alloc()->init();
328   Вызывает check(CompileOptions)
330   Ветка препроцессора — #if DEBUG_METAL_SHADERS
331     Объявляет — static bool bForceFastMath = FParse::Param(FCommandLine::Get(), TEXT("metalfastmath"));
332     Объявляет — static bool bForceNoFastMath = FParse::Param(FCommandLine::Get(), TEXT("metalnofastmath"));
333     Если (bForceNoFastMath)
335       Вызывает CompileOptions->setFastMathEnabled(NO)
337     Иначе
337       Если (bForceFastMath)
339         Вызывает CompileOptions->setFastMathEnabled(YES)
341     Фрагмент с неоднозначным синтаксисом — else
344   Вызывает CompileOptions->setFastMathEnabled((BOOL)(!(Header.CompileFlags & (1 << CFLAG_NoFastMath))))
347   Ветка препроцессора — #if !PLATFORM_MAC || DEBUG_METAL_SHADERS
348     Объявляет — NS::Dictionary* PreprocessorMacros = nullptr;
348     Операция — ;
349     Ветка препроцессора — #if !PLATFORM_MAC // Pretty sure that as_type-casts work on macOS, but they don't for half2<->uint on older versions of the iOS runtime compiler.
350       Записывает в PreprocessorMacros значение NS::Dictionary::dictionary(NS::String::string("1", NS::UTF8StringEncoding), NS::String::string("METAL_RUNTIME_COMPILER", NS::UTF8StringEncoding))
353     Ветка препроцессора — #if DEBUG_METAL_SHADERS
354       Записывает в PreprocessorMacros значение NS::Dictionary::dictionary(NS::String::string("1", NS::UTF8StringEncoding), NS::String::string("MTLSL_ENABLE_DEBUG_INFO", NS::UTF8StringEncoding))
357     Если (PreprocessorMacros)
359       Вызывает CompileOptions->setPreprocessorMacros(PreprocessorMacros)
360       Вызывает PreprocessorMacros->release()
364   Объявляет — MTL::LanguageVersion MetalVersion;
365   Выбор ветви — switch (Header.Version)
367     Ветка 8
368       Записывает в MetalVersion значение MTL::LanguageVersion3_0
369       Выходит из ближайшего цикла или switch — break;
370     Ветка 7
371       Записывает в MetalVersion значение MTL::LanguageVersion2_4
372       Выходит из ближайшего цикла или switch — break;
373     Ветка препроцессора — #if PLATFORM_MAC
374       Ветка 6
375         Записывает в MetalVersion значение MTL::LanguageVersion2_3
376         Выходит из ближайшего цикла или switch — break;
377       Ветка 5
379       Ветка 0
381       Ветка default
382         Записывает в MetalVersion значение MTL::LanguageVersion2_2
383         Выходит из ближайшего цикла или switch — break;
384       Ветка препроцессора — #else
385         Ветка 0
386           Записывает в MetalVersion значение MTL::LanguageVersion2_4
387           Выходит из ближайшего цикла или switch — break;
388         Ветка 9
389           Записывает в MetalVersion значение MTL::LanguageVersion3_1
390           Выходит из ближайшего цикла или switch — break;
391         Ветка default
392           Вызывает UE_LOGF(LogRHI, Fatal, "Failed to create shader with unknown version %d: %ls", Header.Version, *NSStringToFString(NewShaderString))
393           Записывает в MetalVersion значение MTL::LanguageVersion2_4
394           Выходит из ближайшего цикла или switch — break;
397   Вызывает CompileOptions->setLanguageVersion(MetalVersion)
399   Если (ShaderType == SF_Vertex && MetalVersion > MTL::LanguageVersion2_2)
401     Вызывает CompileOptions->setPreserveInvariance(YES)
404   Объявляет — NS::Error* Error = nullptr;
405   Записывает в Library значение NS::TransferPtr(Device.GetDevice()->newLibrary(NewShaderString, CompileOptions, &Error))
406   Если (Library.get() == nullptr)
408     Вызывает UE_LOGF(LogRHI, Error, "*********** Error\n%ls", *NSStringToFString(NewShaderString))
409     Вызывает UE_LOGF(LogRHI, Fatal, "Failed to create shader: %ls", *NSStringToFString(Error->description()))
411   Иначе
411     Если (Error != nullptr)
414       Вызывает UE_LOGF(LogRHI, Warning, "*********** Warning\n%ls", *NSStringToFString(NewShaderString))
415       Вызывает UE_LOGF(LogRHI, Warning, "Created shader with warnings: %ls", *NSStringToFString(Error->description()))
418   Записывает в MetalCodeNSString значение NewShaderString
419   Вызывает MetalCodeNSString->retain()
422 Вызывает GetCompiledFunction(true, -1, bBinaryCompiled)
```

<a id="sym-1169656"></a>

## TMetalBaseShader::Destroy

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 434 · function

```
void TMetalBaseShader::Destroy()
```

AST · строки 434–441

```
436 Если (MetalCodeNSString)
438   Вызывает MetalCodeNSString->release()
439   Записывает в MetalCodeNSString значение nullptr
```

<a id="sym-1169657"></a>

## TMetalBaseShader::GetSourceCode

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 444 · function

```
NS::String * TMetalBaseShader::GetSourceCode()
```

AST · строки 444–455

```
446 Операция — MTL_SCOPED_AUTORELEASE_POOL
448 Если (!MetalCodeNSString)
450   Объявляет — FString ShaderString = FString::Printf(TEXT("Hash: %s, Name: %s"), *BaseResourceType::GetHash().ToString(), *GetFunctionName());
451   Записывает в MetalCodeNSString значение FStringToNSString(ShaderString)
452   Вызывает MetalCodeNSString->retain()
454 Возвращает MetalCodeNSString
```

<a id="sym-1169658"></a>

## TMetalBaseShader::GetCompiledFunction

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 458 · function

```
MTLFunctionPtr TMetalBaseShader::GetCompiledFunction(bool const bAsync,const int32 FunctionIndex,bool bCompileToBinary)
```

AST · строки 458–527

```
460 Операция — MTL_SCOPED_AUTORELEASE_POOL
462 Объявляет — MTLFunctionPtr Func = Function;
464 Объявляет — bool bNeedToRecreateFunction = (LibraryFunctionIndex != FunctionIndex);
465 Если (!Func || bNeedToRecreateFunction)
468   Объявляет — FMetalCompiledShaderKey Key(SourceLen, SourceCRC, bIsExtendedBytecode, LibrarySeed);
469   Записывает в Func значение Function = GetMetalCompiledShaderCache().Find(Key).Function
471   Если (bNeedToRecreateFunction)
473     Записывает в Function значение MTLFunctionPtr()
474     Записывает в Func значение MTLFunctionPtr()
475     Записывает в LibraryFunctionIndex значение FunctionIndex
478   Если (!Func)
480     Объявляет — NS::String* Name = (LibraryFunctionIndex != -1) ? (NS::String*)Library->functionNames()->object(LibraryFunctionIndex) : FStringToNSString(GetFunctionName());
482     Объявляет — MTL::FunctionDescriptor* Descriptor = MTL::FunctionDescriptor::alloc()->init();
483     Вызывает Descriptor->setName(Name)
484     Если (bCompileToBinary)
486       Вызывает Descriptor->setOptions(MTLFunctionOptionCompileToBinary)
489     Если (!bAsync)
491       Объявляет — NS::Error* Error;
492       Записывает в Function значение NS::TransferPtr(Library->newFunction(Descriptor, &Error))
493       Вызывает UE_CLOGF(Function.get() == nullptr, LogMetal, Error, "Failed to create function: %ls", *NSStringToFString(Error->description()))
494       Вызывает UE_CLOGF(Function.get() == nullptr, LogMetal, Fatal, "*********** Error\n%ls", *NSStringToFString(GetSourceCode()))
496       Вызывает check(Function)
497       Вызывает GetMetalCompiledShaderCache().Add(Key, Library, Function)
499       Записывает в Func значение Function
501       Вызывает Descriptor->release()
503     Иначе
505       Объявляет — const std::function<void(MTL::Function* pFunction, NS::Error* pError)> Handler = [Key, this](MTL::Function* NewFunction, NS::Error* Error) { UE_CLOGF(NewFunction == nullptr, LogMetal, Error, "Failed to create function: %ls", *NSStringToFString(Error->description())); UE_CLOGF(NewFunction == nullptr, LogMetal, Fatal, "*********** Error\n%ls", *NSStringToFString(GetSourceCode())); GetMetalCompiledShaderCache().Add(Key, Library, NS::RetainPtr(NewFunction)); };
513       Объявляет — NS::Array* FunctionNames = Library->functionNames();
514       Вызывает check(FunctionNames->count())
516       Вызывает Library->newFunction(Descriptor, Handler)
518       Вызывает Descriptor->release()
520       Возвращает MTLFunctionPtr()
525 Вызывает check(Func)
526 Возвращает Func
```

<a id="sym-1169659"></a>

## TMetalBaseShader::GetCompiledFunction::__anon1c84869e0202

Source/Runtime/Apple/MetalRHI/Private/Shaders/Types/Templates/MetalBaseShader.h, строка 506 · function

```
TMetalBaseShader::GetCompiledFunction::__anon1c84869e0202(MTL::Function* NewFunction, NS::Error* Error)
```

Лямбда AST · строки 506–511

```
505 Захват лямбды — [Key, this]
507 Вызывает UE_CLOGF(NewFunction == nullptr, LogMetal, Error, "Failed to create function: %ls", *NSStringToFString(Error->description()))
508 Вызывает UE_CLOGF(NewFunction == nullptr, LogMetal, Fatal, "*********** Error\n%ls", *NSStringToFString(GetSourceCode()))
510 Вызывает GetMetalCompiledShaderCache().Add(Key, Library, NS::RetainPtr(NewFunction))
```

<a id="sym-1169660"></a>

## IMetalDynamicRHI::GetInterfaceType

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 16 · function

```
ERHIInterfaceType IMetalDynamicRHI::GetInterfaceType() const
```

AST · строки 16–19

```
18 Возвращает ERHIInterfaceType::Metal
```

<a id="sym-1169661"></a>

## IMetalDynamicRHI::RHIGetDevice

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 21 · prototype

```
MTL::Device * IMetalDynamicRHI::RHIGetDevice()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1169662"></a>

## IMetalDynamicRHI::RHIRunOnQueue

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 23 · prototype

```
void IMetalDynamicRHI::RHIRunOnQueue(TFunction<void (MTL::CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1169663"></a>

## IMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 24 · prototype

```
FTextureRHIRef IMetalDynamicRHI::RHICreateTexture2DFromCVMetalTexture(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,CVMetalTextureRef Resource)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1169664"></a>

## IMetalDynamicRHI::RHIReadViewportDataDirect

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 28 · prototype

```
bool IMetalDynamicRHI::RHIReadViewportDataDirect(uint32 & OutWidth,uint32 & OutHeight,TArray<FColor> & OutData)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1169665"></a>

## IsRHIMetal

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 32 · function

```
bool IsRHIMetal()
```

AST · строки 32–35

```
34 Возвращает GDynamicRHI != nullptr && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Metal
```

<a id="sym-1169666"></a>

## GetIMetalDynamicRHI

Source/Runtime/Apple/MetalRHI/Public/IMetalDynamicRHI.h, строка 37 · function

```
IMetalDynamicRHI * GetIMetalDynamicRHI()
```

AST · строки 37–41

```
39 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Metal)
40 Возвращает GetDynamicRHI<IMetalDynamicRHI>()
```

<a id="sym-1169667"></a>

## FMetalRHICommandContext::FMetalRHICommandContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 47 · prototype

```
FMetalRHICommandContext::FMetalRHICommandContext(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168714)

<a id="sym-1169668"></a>

## FMetalRHICommandContext::~FMetalRHICommandContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 48 · prototype

```
FMetalRHICommandContext::~FMetalRHICommandContext()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168715)

<a id="sym-1169669"></a>

## FMetalRHICommandContext::Get

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 50 · function

```
FMetalRHICommandContext & FMetalRHICommandContext::Get(FRHICommandListBase & CmdList)
```

Границы Ctags · строки 50–54

```
52 Вызывает check(CmdList.IsBottomOfPipe())
53 Возвращает static_cast<FMetalRHICommandContext&>(CmdList.GetContext().GetLowestLevelContext())
```

<a id="sym-1169670"></a>

## FMetalRHICommandContext::ResetContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 56 · prototype

```
void FMetalRHICommandContext::ResetContext()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168716)

<a id="sym-1169671"></a>

## FMetalRHICommandContext::BeginComputeEncoder

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 57 · prototype

```
void FMetalRHICommandContext::BeginComputeEncoder()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168718)

<a id="sym-1169672"></a>

## FMetalRHICommandContext::EndComputeEncoder

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 58 · prototype

```
void FMetalRHICommandContext::EndComputeEncoder()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168719)

<a id="sym-1169673"></a>

## FMetalRHICommandContext::BeginBlitEncoder

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 59 · prototype

```
void FMetalRHICommandContext::BeginBlitEncoder()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168720)

<a id="sym-1169674"></a>

## FMetalRHICommandContext::EndBlitEncoder

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 60 · prototype

```
void FMetalRHICommandContext::EndBlitEncoder()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168721)

<a id="sym-1169675"></a>

## FMetalRHICommandContext::RHISetComputePipelineState

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 62 · prototype

```
void FMetalRHICommandContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168193)

<a id="sym-1169676"></a>

## FMetalRHICommandContext::RHIDispatchComputeShader

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 64 · prototype

```
void FMetalRHICommandContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168196)

<a id="sym-1169677"></a>

## FMetalRHICommandContext::RHIDispatchIndirectComputeShader

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 66 · prototype

```
void FMetalRHICommandContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168197)

<a id="sym-1169678"></a>

## FMetalRHICommandContext::RHISetMultipleViewports

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 71 · prototype

```
void FMetalRHICommandContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168200)

Комментарий исходника

```
Useful when used with geometry shader (emit polygons to different viewports), otherwise SetViewPort() is simpler
@param Count >0
@param Data must not be 0
```

<a id="sym-1169679"></a>

## FMetalRHICommandContext::RHIClearUAVFloat

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 74 · prototype

```
void FMetalRHICommandContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169401)

Комментарий исходника

```
Clears a UAV to the multi-component value provided.
```

<a id="sym-1169680"></a>

## FMetalRHICommandContext::RHIClearUAVUint

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 75 · prototype

```
void FMetalRHICommandContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169402)

<a id="sym-1169681"></a>

## FMetalRHICommandContext::RHICopyTexture

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 77 · prototype

```
void FMetalRHICommandContext::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169358)

<a id="sym-1169682"></a>

## FMetalRHICommandContext::RHICopyBufferRegion

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 78 · prototype

```
void FMetalRHICommandContext::RHICopyBufferRegion(FRHIBuffer * DstBufferRHI,uint64 DstOffset,FRHIBuffer * SrcBufferRHI,uint64 SrcOffset,uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169359)

<a id="sym-1169683"></a>

## FMetalRHICommandContext::RHIBeginRenderQuery

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 80 · prototype

```
void FMetalRHICommandContext::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168795)

<a id="sym-1169684"></a>

## FMetalRHICommandContext::RHIEndRenderQuery

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 81 · prototype

```
void FMetalRHICommandContext::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168796)

<a id="sym-1169685"></a>

## FMetalRHICommandContext::EndDrawingViewport

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 83 · prototype

```
void FMetalRHICommandContext::EndDrawingViewport(FMetalViewport * Viewport,const FRHIPresentArgs & InPresentArgs)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169476)

<a id="sym-1169686"></a>

## FMetalRHICommandContext::RHISetStreamSource

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 85 · prototype

```
void FMetalRHICommandContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168186)

<a id="sym-1169687"></a>

## FMetalRHICommandContext::RHISetViewport

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 91 · prototype

```
void FMetalRHICommandContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168198)

Комментарий исходника

```
@param MinX including like Win32 RECT
@param MinY including like Win32 RECT
@param MaxX excluding like Win32 RECT
@param MaxY excluding like Win32 RECT
```

<a id="sym-1169688"></a>

## FMetalRHICommandContext::RHISetStereoViewport

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 93 · prototype

```
void FMetalRHICommandContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168199)

<a id="sym-1169689"></a>

## FMetalRHICommandContext::RHISetScissorRect

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 99 · prototype

```
void FMetalRHICommandContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168201)

Комментарий исходника

```
@param MinX including like Win32 RECT
@param MinY including like Win32 RECT
@param MaxX excluding like Win32 RECT
@param MaxY excluding like Win32 RECT
```

<a id="sym-1169690"></a>

## FMetalRHICommandContext::RHISetGraphicsPipelineState

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 101 · prototype

```
void FMetalRHICommandContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168202)

<a id="sym-1169691"></a>

## FMetalRHICommandContext::RHISetStaticUniformBuffers

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 103 · prototype

```
void FMetalRHICommandContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168203)

<a id="sym-1169692"></a>

## FMetalRHICommandContext::RHISetStaticUniformBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 104 · prototype

```
void FMetalRHICommandContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168204)

<a id="sym-1169693"></a>

## FMetalRHICommandContext::RHISetShaderParameters

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 106 · prototype

```
void FMetalRHICommandContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168215)

<a id="sym-1169694"></a>

## FMetalRHICommandContext::RHISetShaderParameters

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 107 · prototype

```
void FMetalRHICommandContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168216)

<a id="sym-1169695"></a>

## FMetalRHICommandContext::RHISetStencilRef

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 109 · prototype

```
void FMetalRHICommandContext::RHISetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168217)

<a id="sym-1169696"></a>

## FMetalRHICommandContext::RHISetBlendFactor

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 111 · prototype

```
void FMetalRHICommandContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168218)

<a id="sym-1169697"></a>

## FMetalRHICommandContext::SetRenderTargets

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 113 · prototype

```
void FMetalRHICommandContext::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargets,const FRHIDepthRenderTargetView * NewDepthStencilTarget)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168219)

<a id="sym-1169698"></a>

## FMetalRHICommandContext::SetRenderTargetsAndClear

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 115 · prototype

```
void FMetalRHICommandContext::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168220)

<a id="sym-1169699"></a>

## FMetalRHICommandContext::RHIDrawPrimitive

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 117 · prototype

```
void FMetalRHICommandContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168225)

<a id="sym-1169700"></a>

## FMetalRHICommandContext::RHIDrawPrimitiveIndirect

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 119 · prototype

```
void FMetalRHICommandContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168226)

<a id="sym-1169701"></a>

## FMetalRHICommandContext::RHIDrawIndexedPrimitive

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 122 · prototype

```
void FMetalRHICommandContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168229)

Комментарий исходника

```
@param NumPrimitives need to be >0
```

<a id="sym-1169702"></a>

## FMetalRHICommandContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 124 · prototype

```
void FMetalRHICommandContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168230)

<a id="sym-1169703"></a>

## FMetalRHICommandContext::RHIDispatchMeshShader

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 127 · prototype

```
void FMetalRHICommandContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168227)

<a id="sym-1169704"></a>

## FMetalRHICommandContext::RHIDispatchIndirectMeshShader

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 128 · prototype

```
void FMetalRHICommandContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168228)

<a id="sym-1169705"></a>

## FMetalRHICommandContext::RHISetDepthBounds

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 137 · prototype

```
void FMetalRHICommandContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168232)

Комментарий исходника

```
Sets Depth Bounds Testing with the given min/max depth.
@param MinDepth	The minimum depth for depth bounds test
@param MaxDepth	The maximum depth for depth bounds test.
				The valid values for fMinDepth and fMaxDepth are such that 0 <= fMinDepth <= fMaxDepth <= 1
```

<a id="sym-1169706"></a>

## FMetalRHICommandContext::RHIBeginBreadcrumbGPU

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 140 · prototype

```
void FMetalRHICommandContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168653)

<a id="sym-1169707"></a>

## FMetalRHICommandContext::RHIEndBreadcrumbGPU

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 141 · prototype

```
void FMetalRHICommandContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168654)

<a id="sym-1169708"></a>

## FMetalRHICommandContext::RHICopyToStagingBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 144 · prototype

```
void FMetalRHICommandContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169405)

<a id="sym-1169709"></a>

## FMetalRHICommandContext::RHIWriteGPUFence

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 145 · prototype

```
void FMetalRHICommandContext::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169415)

<a id="sym-1169710"></a>

## FMetalRHICommandContext::RHIBeginTransitions

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 147 · prototype

```
void FMetalRHICommandContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169368)

<a id="sym-1169711"></a>

## FMetalRHICommandContext::RHIEndTransitions

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 148 · prototype

```
void FMetalRHICommandContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169369)

<a id="sym-1169712"></a>

## FMetalRHICommandContext::RHIBeginParallelRenderPass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 150 · prototype

```
void FMetalRHICommandContext::RHIBeginParallelRenderPass(TSharedPtr<FRHIParallelRenderPassInfo> InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168723)

<a id="sym-1169713"></a>

## FMetalRHICommandContext::RHIEndParallelRenderPass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 151 · prototype

```
void FMetalRHICommandContext::RHIEndParallelRenderPass()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168724)

<a id="sym-1169714"></a>

## FMetalRHICommandContext::RHIBeginRenderPass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 153 · prototype

```
void FMetalRHICommandContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168726)

<a id="sym-1169715"></a>

## FMetalRHICommandContext::RHIEndRenderPass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 154 · prototype

```
void FMetalRHICommandContext::RHIEndRenderPass()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168727)

<a id="sym-1169716"></a>

## FMetalRHICommandContext::RHINextSubpass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 156 · prototype

```
void FMetalRHICommandContext::RHINextSubpass()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168730)

<a id="sym-1169717"></a>

## FMetalRHICommandContext::RHIBindAccelerationStructureMemory

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 159 · prototype

```
void FMetalRHICommandContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168973)

<a id="sym-1169718"></a>

## FMetalRHICommandContext::RHIBuildAccelerationStructures

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 160 · prototype

```
void FMetalRHICommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168972)

<a id="sym-1169719"></a>

## FMetalRHICommandContext::RHIBuildAccelerationStructures

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 161 · prototype

```
void FMetalRHICommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168971)

<a id="sym-1169720"></a>

## FMetalRHICommandContext::RHIRayTraceDispatch

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 162 · prototype

```
void FMetalRHICommandContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168975)

<a id="sym-1169721"></a>

## FMetalRHICommandContext::RHIRayTraceDispatchIndirect

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 166 · prototype

```
void FMetalRHICommandContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * InRayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168976)

<a id="sym-1169722"></a>

## FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 169 · prototype

```
void FMetalRHICommandContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168956)

<a id="sym-1169723"></a>

## FMetalRHICommandContext::RHICommitShaderBindingTable

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 174 · prototype

```
void FMetalRHICommandContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIBuffer * InlineBindingDataBuffer)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168955)

<a id="sym-1169724"></a>

## FMetalRHICommandContext::WriteCompactedAccelerationStructureSize

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 176 · prototype

```
void FMetalRHICommandContext::WriteCompactedAccelerationStructureSize(MTLAccelerationStructurePtr AccelerationStructure,FMetalBufferPtr CompactedStructureSizeBuffer,uint32_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169725"></a>

## FMetalRHICommandContext::CopyAndCompactAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 177 · prototype

```
void FMetalRHICommandContext::CopyAndCompactAccelerationStructure(MTLAccelerationStructurePtr AccelerationStructureSrc,MTLAccelerationStructurePtr AccelerationStructureDest)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168938)

<a id="sym-1169726"></a>

## FMetalRHICommandContext::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 179 · prototype

```
void FMetalRHICommandContext::BuildAccelerationStructure(FMetalBufferPtr CurInstanceBuffer,uint32_t InstanceBufferOffset,FMetalBufferPtr ScratchBuffer,uint32_t ScratchBufferOffset,FMetalBufferPtr HitGroupContributionsBuffer,uint32_t HitGroupContributionsBufferOffset,uint32_t MaxNumInstances,FMetalAccelerationStructure * AS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2666](symbols-1169.md#sym-1168972)

<a id="sym-1169727"></a>

## FMetalRHICommandContext::BuildAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 181 · prototype

```
void FMetalRHICommandContext::BuildAccelerationStructure(MTLAccelerationStructurePtr AS,MTL::AccelerationStructureDescriptor * Descriptor,FMetalBufferPtr ScratchBuffer,uint32_t ScratchBufferOffset)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2666](symbols-1169.md#sym-1168972)

<a id="sym-1169728"></a>

## FMetalRHICommandContext::RefitAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 184 · prototype

```
void FMetalRHICommandContext::RefitAccelerationStructure(MTLAccelerationStructurePtr SrcBLAS,MTLAccelerationStructurePtr DstBLAS,MTL::PrimitiveAccelerationStructureDescriptor * Descriptor,MTL::Buffer * ScratchBufferRes,uint32_t ScratchOffset)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2680](symbols-1169.md#sym-1168972)

<a id="sym-1169729"></a>

## FMetalRHICommandContext::FillBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 187 · prototype

```
void FMetalRHICommandContext::FillBuffer(MTL::Buffer * Buffer,NS::Range Range,uint8 Value)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168731)

<a id="sym-1169730"></a>

## FMetalRHICommandContext::CopyFromTextureToBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 188 · prototype

```
void FMetalRHICommandContext::CopyFromTextureToBuffer(MTL::Texture * Texture,uint32 sourceSlice,uint32 sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,FMetalBufferPtr toBuffer,uint32 destinationOffset,uint32 destinationBytesPerRow,uint32 destinationBytesPerImage,MTL::BlitOption options)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168732)

<a id="sym-1169731"></a>

## FMetalRHICommandContext::CopyFromBufferToTexture

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 189 · prototype

```
void FMetalRHICommandContext::CopyFromBufferToTexture(FMetalBufferPtr Buffer,uint32 sourceOffset,uint32 sourceBytesPerRow,uint32 sourceBytesPerImage,MTL::Size sourceSize,MTL::Texture * toTexture,uint32 destinationSlice,uint32 destinationLevel,MTL::Origin destinationOrigin,MTL::BlitOption options)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168733)

<a id="sym-1169732"></a>

## FMetalRHICommandContext::CopyFromTextureToTexture

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 190 · prototype

```
void FMetalRHICommandContext::CopyFromTextureToTexture(MTL::Texture * Texture,uint32 sourceSlice,uint32 sourceLevel,MTL::Origin sourceOrigin,MTL::Size sourceSize,MTL::Texture * toTexture,uint32 destinationSlice,uint32 destinationLevel,MTL::Origin destinationOrigin)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168734)

<a id="sym-1169733"></a>

## FMetalRHICommandContext::CopyFromBufferToBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 191 · prototype

```
void FMetalRHICommandContext::CopyFromBufferToBuffer(FMetalBufferPtr SourceBuffer,NS::UInteger SourceOffset,FMetalBufferPtr DestinationBuffer,NS::UInteger DestinationOffset,NS::UInteger Size)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168735)

<a id="sym-1169734"></a>

## FMetalRHICommandContext::CommitRenderResourceTables

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 193 · prototype

```
void FMetalRHICommandContext::CommitRenderResourceTables(void)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168221)

<a id="sym-1169735"></a>

## FMetalRHICommandContext::PrepareToRender

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 194 · prototype

```
void FMetalRHICommandContext::PrepareToRender(uint32 PrimitiveType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168223)

<a id="sym-1169736"></a>

## FMetalRHICommandContext::PrepareToDraw

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 195 · prototype

```
bool FMetalRHICommandContext::PrepareToDraw(uint32 PrimitiveType)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168222)

<a id="sym-1169737"></a>

## FMetalRHICommandContext::PrepareToDispatch

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 196 · prototype

```
void FMetalRHICommandContext::PrepareToDispatch()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168224)

<a id="sym-1169738"></a>

## FMetalRHICommandContext::SetupParallelContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 197 · prototype

```
void FMetalRHICommandContext::SetupParallelContext(const FRHIParallelRenderPassInfo * ParallelRenderPassInfo)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168717)

<a id="sym-1169739"></a>

## FMetalRHICommandContext::Finalize

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 199 · prototype

```
void FMetalRHICommandContext::Finalize(TArray<FMetalPayload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168736)

<a id="sym-1169740"></a>

## FMetalRHICommandContext::EnqueueDescriptorUpdate

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 202 · function

```
void FMetalRHICommandContext::EnqueueDescriptorUpdate(FRHIDescriptorHandle InHandle,const IRDescriptorTableEntry & InDescriptor)
```

Передаёт управление PendingDescriptorUpdates.Add с аргументами InHandle, InDescriptor. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает PendingDescriptorUpdates.Add(InHandle, InDescriptor)
```

<a id="sym-1169741"></a>

## FMetalRHICommandContext::PushDescriptorUpdates

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 208 · prototype

```
void FMetalRHICommandContext::PushDescriptorUpdates()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168722)

<a id="sym-1169742"></a>

## FMetalRHICommandContext::InsertComputeMemoryBarrier

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 209 · prototype

```
void FMetalRHICommandContext::InsertComputeMemoryBarrier()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169370)

<a id="sym-1169743"></a>

## FMetalRHICommandContext::GetPayload

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 218 · function

```
FMetalPayload * FMetalRHICommandContext::GetPayload(EPhase Phase)
```

AST · строки 218–227

```
220 Если (Payloads.Num() == 0 || Phase < CurrentPhase)
222   Вызывает NewPayload()
225 Записывает в CurrentPhase значение Phase
226 Возвращает Payloads.Last()
```

<a id="sym-1169744"></a>

## FMetalRHICommandContext::NewPayload

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 229 · function

```
void FMetalRHICommandContext::NewPayload()
```

AST · строки 229–232

```
231 Вызывает Payloads.Add(new FMetalPayload(Device.GetCommandQueue(EMetalQueueType::Direct)))
```

<a id="sym-1169745"></a>

## FMetalRHICommandContext::GetContextSyncPoint

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 234 · function

```
FMetalSyncPoint * FMetalRHICommandContext::GetContextSyncPoint()
```

AST · строки 234–243

```
236 Если (!ContextSyncPoint)
238   Записывает в ContextSyncPoint значение FMetalSyncPoint::Create(EMetalSyncPointType::GPUAndCPU)
239   Вызывает BatchedSyncPoints.ToSignal.Add(ContextSyncPoint)
242 Возвращает ContextSyncPoint
```

<a id="sym-1169746"></a>

## FMetalRHICommandContext::SignalSyncPoint

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 254 · prototype

```
void FMetalRHICommandContext::SignalSyncPoint(FMetalSyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168737)

Комментарий исходника

```
Inserts a command to signal the specified sync point
```

<a id="sym-1169747"></a>

## FMetalRHICommandContext::WaitSyncPoint

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 257 · prototype

```
void FMetalRHICommandContext::WaitSyncPoint(FMetalSyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168738)

Комментарий исходника

```
Inserts a command that blocks the GPU queue until the specified sync point is signaled.
```

<a id="sym-1169748"></a>

## FMetalRHICommandContext::SynchronizeResource

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 259 · prototype

```
void FMetalRHICommandContext::SynchronizeResource(MTL::Resource * Resource)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168745)

<a id="sym-1169749"></a>

## FMetalRHICommandContext::SynchronizeTexture

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 260 · prototype

```
void FMetalRHICommandContext::SynchronizeTexture(MTL::Texture * Texture,uint32 Slice,uint32 Level)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168746)

<a id="sym-1169750"></a>

## FMetalRHICommandContext::SignalEvent

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 263 · prototype

```
void FMetalRHICommandContext::SignalEvent(MTLEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168739)

Комментарий исходника

```
Update the event to capture all GPU work so far enqueued by this encoder.
```

<a id="sym-1169751"></a>

## FMetalRHICommandContext::WaitForEvent

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 266 · prototype

```
void FMetalRHICommandContext::WaitForEvent(MTLEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168740)

Комментарий исходника

```
Prevent further GPU work until the event is reached.
```

<a id="sym-1169752"></a>

## FMetalRHICommandContext::SignalSharedEvent

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 269 · prototype

```
void FMetalRHICommandContext::SignalSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168741)

Комментарий исходника

```
Update the event to capture all GPU work so far enqueued by this encoder.
```

<a id="sym-1169753"></a>

## FMetalRHICommandContext::WaitForSharedEvent

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 272 · prototype

```
void FMetalRHICommandContext::WaitForSharedEvent(MTLSharedEventPtr Event,uint32_t SignalCount)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168742)

Комментарий исходника

```
Prevent further GPU work until the event is reached.
```

<a id="sym-1169754"></a>

## FMetalRHICommandContext::BeginRenderingImmersive

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 275 · prototype

```
void FMetalRHICommandContext::BeginRenderingImmersive(const MetalRHIVisionOS::BeginRenderingImmersiveParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169755"></a>

## FMetalRHICommandContext::SetCustomPresentViewport

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 278 · function

```
void FMetalRHICommandContext::SetCustomPresentViewport(FRHIViewport * Viewport)
```

Выполняет присваивание CustomPresentViewport из Viewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в CustomPresentViewport значение Viewport
```

<a id="sym-1169756"></a>

## FMetalRHICommandContext::GetCurrentCommandBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 281 · prototype

```
FMetalCommandBuffer * FMetalRHICommandContext::GetCurrentCommandBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168747)

<a id="sym-1169757"></a>

## FMetalRHICommandContext::BeginRecursiveCommand

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 283 · function

```
void FMetalRHICommandContext::BeginRecursiveCommand()
```

AST · строки 283–286

```
284 Пустое тело функции.
```

<a id="sym-1169758"></a>

## FMetalRHICommandContext::GetStaticUniformBuffers

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 288 · function

```
const TArray<FRHIUniformBuffer * > & FMetalRHICommandContext::GetStaticUniformBuffers() const
```

Границы Ctags · строки 288–291

```
290 Возвращает StaticUniformBuffers
```

<a id="sym-1169759"></a>

## FMetalRHICommandContext::GetQueryBufferPool

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 293 · function

```
TSharedRef<FMetalQueryBufferPool,ESPMode::ThreadSafe> FMetalRHICommandContext::GetQueryBufferPool()
```

Возвращает результат QueryBuffer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает QueryBuffer.ToSharedRef()
```

<a id="sym-1169760"></a>

## FMetalRHICommandContext::GetStateCache

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 298 · function

```
FMetalStateCache & FMetalRHICommandContext::GetStateCache()
```

Границы Ctags · строки 298–301

```
300 Возвращает StateCache
```

<a id="sym-1169761"></a>

## FMetalRHICommandContext::GetCommandQueue

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 303 · function

```
FMetalCommandQueue & FMetalRHICommandContext::GetCommandQueue()
```

Границы Ctags · строки 303–306

```
305 Возвращает CommandQueue
```

<a id="sym-1169762"></a>

## FMetalRHICommandContext::GetDevice

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 308 · function

```
FMetalDevice & FMetalRHICommandContext::GetDevice()
```

Границы Ctags · строки 308–311

```
310 Возвращает Device
```

<a id="sym-1169763"></a>

## FMetalRHICommandContext::IsInsideRenderPass

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 313 · function

```
bool FMetalRHICommandContext::IsInsideRenderPass() const
```

AST · строки 313–316

```
315 Возвращает bWithinRenderPass
```

<a id="sym-1169764"></a>

## FMetalRHICommandContext::GetShaderBindingLayout

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 318 · function

```
const FRHIShaderBindingLayout & FMetalRHICommandContext::GetShaderBindingLayout() const
```

Границы Ctags · строки 318–322

```
320 Объявляет — static const FRHIShaderBindingLayout Default;
321 Возвращает ShaderBindingLayout ? *ShaderBindingLayout : Default
```

<a id="sym-1169765"></a>

## FMetalRHICommandContext::StartCommandBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 324 · prototype

```
void FMetalRHICommandContext::StartCommandBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168743)

<a id="sym-1169766"></a>

## FMetalRHICommandContext::EndCommandBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 325 · prototype

```
void FMetalRHICommandContext::EndCommandBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168744)

<a id="sym-1169767"></a>

## FMetalRHICommandContext::FlushProfilerStats

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 327 · prototype

```
void FMetalRHICommandContext::FlushProfilerStats()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168748)

<a id="sym-1169768"></a>

## FMetalRHICommandContext::FlushCommands

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 329 · prototype

```
void FMetalRHICommandContext::FlushCommands(EMetalFlushFlags Flags)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168749)

<a id="sym-1169769"></a>

## FMetalRHICommandContext::ResolveTexture

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 352 · prototype

```
void FMetalRHICommandContext::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168729)

<a id="sym-1169770"></a>

## FMetalRHICommandContext::RHIClearMRT

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 372 · prototype

```
void FMetalRHICommandContext::RHIClearMRT(bool bClearColor,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168231)

<a id="sym-1169771"></a>

## FMetalRHIUploadContext::FMetalRHIUploadContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 378 · prototype

```
FMetalRHIUploadContext::FMetalRHIUploadContext(FMetalDevice & Device)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168750)

<a id="sym-1169772"></a>

## FMetalRHIUploadContext::~FMetalRHIUploadContext

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 379 · prototype

```
FMetalRHIUploadContext::~FMetalRHIUploadContext()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168751)

<a id="sym-1169773"></a>

## FMetalRHIUploadContext::Finalize

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 383 · prototype

```
void FMetalRHIUploadContext::Finalize(TArray<FMetalPayload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168752)

<a id="sym-1169774"></a>

## FMetalRHIUploadContext::EnqueueFunction

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 385 · function

```
void FMetalRHIUploadContext::EnqueueFunction(UploadContextFunction Function)
```

Передаёт управление UploadFunctions.Add с аргументами Function. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает UploadFunctions.Add(Function)
```

<a id="sym-1169775"></a>

## FMetalContextArray::FMetalContextArray

Source/Runtime/Apple/MetalRHI/Public/MetalRHIContext.h, строка 397 · prototype

```
FMetalContextArray::FMetalContextArray(FRHIContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168753)

<a id="sym-1169776"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Apple/MetalRHI/Public/MetalRHIVisionOSBridge.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetalVisionOS,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1169777"></a>

## MetalRHIVisionOS::PresentImmersive

Source/Runtime/Apple/MetalRHI/Public/MetalRHIVisionOSBridge.h, строка 31 · prototype

```
void MetalRHIVisionOS::PresentImmersive(const PresentImmersiveParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169778"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 26 · function

```
uint32 GetTypeHash(FMetalRenderPipelineHash const & Hash)
```

AST · строки 26–29

```
28 Возвращает HashCombine(GetTypeHash(Hash.RasterBits), GetTypeHash(Hash.TargetBits))
```

<a id="sym-1169779"></a>

## operator ==

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 31 · function

```
bool operator ==(FMetalRenderPipelineHash const & Left,FMetalRenderPipelineHash const & Right)
```

AST · строки 31–34

```
33 Возвращает Left.RasterBits == Right.RasterBits && Left.TargetBits == Right.TargetBits
```

<a id="sym-1169780"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 45 · function

```
uint32 GetTypeHash(const MTL::Buffer * BufferPtr)
```

AST · строки 45–48

```
47 Возвращает GetTypeHash((void*)BufferPtr)
```

<a id="sym-1169781"></a>

## FMetalBuffer::FMetalBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 61 · prototype

```
FMetalBuffer::FMetalBuffer(MTL::Buffer * Handle,FreePolicy Allocation)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167780)

<a id="sym-1169782"></a>

## FMetalBuffer::FMetalBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 62 · prototype

```
FMetalBuffer::FMetalBuffer(MTL::Buffer * Handle,NS::Range Range,IMetalBufferAllocator * InAllocator)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167781)

<a id="sym-1169783"></a>

## FMetalBuffer::~FMetalBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 64 · prototype

```
FMetalBuffer::~FMetalBuffer()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167779)

<a id="sym-1169784"></a>

## FMetalBuffer::GetOffset

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 66 · function

```
uint32 FMetalBuffer::GetOffset()
```

AST · строки 66–69

```
68 Возвращает SubRange.location
```

<a id="sym-1169785"></a>

## FMetalBuffer::GetLength

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 71 · function

```
uint32 FMetalBuffer::GetLength()
```

AST · строки 71–74

```
73 Возвращает SubRange.length
```

<a id="sym-1169786"></a>

## FMetalBuffer::GetRange

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 76 · function

```
const NS::Range & FMetalBuffer::GetRange()
```

Границы Ctags · строки 76–79

```
78 Возвращает SubRange
```

<a id="sym-1169787"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 81 · function

```
uint32 GetTypeHash(FMetalBuffer const & Hash)
```

AST · строки 81–84

```
83 Возвращает HashCombine(GetTypeHash(Hash.Buffer), GetTypeHash((uint64)Hash.SubRange.location))
```

<a id="sym-1169788"></a>

## FMetalBuffer::Contents

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 86 · function

```
void * FMetalBuffer::Contents()
```

AST · строки 86–90

```
88 Вызывает check(Buffer->length() >= GetOffset() + GetLength())
89 Возвращает ((uint8_t*)Buffer->contents()) + GetOffset()
```

<a id="sym-1169789"></a>

## FMetalBuffer::GetGPUAddress

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 92 · function

```
uint64_t FMetalBuffer::GetGPUAddress()
```

AST · строки 92–95

```
94 Возвращает Buffer->gpuAddress() + GetOffset()
```

<a id="sym-1169790"></a>

## FMetalBuffer::GetMTLBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 97 · function

```
MTL::Buffer * FMetalBuffer::GetMTLBuffer()
```

AST · строки 97–97

```
97 Возвращает Buffer
```

<a id="sym-1169791"></a>

## FMetalBuffer::MarkDeleted

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 99 · function

```
void FMetalBuffer::MarkDeleted()
```

Выполняет присваивание bMarkedDeleted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в bMarkedDeleted значение true
```

<a id="sym-1169792"></a>

## FMetalBuffer::Release

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 105 · prototype

```
void FMetalBuffer::Release()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167782)

<a id="sym-1169793"></a>

## FMetalAccelerationStructure::FMetalAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 121 · function

```
FMetalAccelerationStructure::FMetalAccelerationStructure(MTLAccelerationStructurePtr InAccelerationStructure,uint32_t InSize)
```

AST · строки 121–125

```
121 Инициализирует — : AccelerationStructure(InAccelerationStructure), Size(InSize)
124 Пустое тело функции.
```

<a id="sym-1169794"></a>

## FMetalAccelerationStructure::~FMetalAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 127 · prototype

```
FMetalAccelerationStructure::~FMetalAccelerationStructure()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168924)

<a id="sym-1169795"></a>

## FMetalAccelerationStructure::GetSize

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 129 · function

```
uint32_t FMetalAccelerationStructure::GetSize() const
```

AST · строки 129–132

```
131 Возвращает Size
```

<a id="sym-1169796"></a>

## FMetalAccelerationStructure::SetLabel

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 134 · function

```
void FMetalAccelerationStructure::SetLabel(const FString & Label)
```

AST · строки 134–138

```
136 Вызывает IndirectArgumentBuffer->GetMTLBuffer()->setLabel(FStringToNSString(Label))
137 Вызывает AccelerationStructure->setLabel(FStringToNSString(Label))
```

<a id="sym-1169797"></a>

## FMetalAccelerationStructure::SetIndirectArgumentBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 140 · prototype

```
void FMetalAccelerationStructure::SetIndirectArgumentBuffer(FMetalBufferPtr IndirectArgs)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168925)

<a id="sym-1169798"></a>

## FMetalAccelerationStructure::SetHitContributionsBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 141 · function

```
void FMetalAccelerationStructure::SetHitContributionsBuffer(FMetalBufferPtr InHitContributionsBuffer)
```

Выполняет присваивание HitContributionsBuffer из InHitContributionsBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в HitContributionsBuffer значение InHitContributionsBuffer
```

<a id="sym-1169799"></a>

## FMetalAccelerationStructure::GetIndirectArgumentBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 146 · function

```
FMetalBufferPtr FMetalAccelerationStructure::GetIndirectArgumentBuffer()
```

AST · строки 146–149

```
148 Возвращает IndirectArgumentBuffer
```

<a id="sym-1169800"></a>

## FMetalAccelerationStructure::GetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 151 · function

```
MTLAccelerationStructurePtr FMetalAccelerationStructure::GetAccelerationStructure()
```

AST · строки 151–154

```
153 Возвращает AccelerationStructure
```

<a id="sym-1169801"></a>

## FMetalAccelerationStructure::GetHitContributionsBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 156 · function

```
FMetalBufferPtr FMetalAccelerationStructure::GetHitContributionsBuffer()
```

AST · строки 156–159

```
158 Возвращает HitContributionsBuffer
```

<a id="sym-1169802"></a>

## FMetalTextureCreateDesc::FMetalTextureCreateDesc

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 172 · prototype

```
FMetalTextureCreateDesc::FMetalTextureCreateDesc(FMetalDevice & Device,FRHITextureCreateDesc const & CreateDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169299)

<a id="sym-1169803"></a>

## FMetalTextureCreateDesc::FMetalTextureCreateDesc

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 173 · prototype

```
FMetalTextureCreateDesc::FMetalTextureCreateDesc(FMetalTextureCreateDesc const & Other)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169300)

<a id="sym-1169804"></a>

## FMetalTextureCreateDesc::operator =

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 174 · prototype

```
FMetalTextureCreateDesc & FMetalTextureCreateDesc::operator =(const FMetalTextureCreateDesc & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169805"></a>

## FMetalViewableResource::~FMetalViewableResource

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 189 · function

```
FMetalViewableResource::~FMetalViewableResource()
```

AST · строки 189–192

```
191 Вызывает checkf(!HasLinkedViews(), TEXT("All linked views must have been removed before the underlying resource can be deleted."))
```

<a id="sym-1169806"></a>

## FMetalViewableResource::HasLinkedViews

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 194 · function

```
bool FMetalViewableResource::HasLinkedViews() const
```

Результат определяет оператор != для левого операнда LinkedViews и правого операнда nullptr.

AST · строки 194–197

```
196 Возвращает LinkedViews != nullptr
```

<a id="sym-1169807"></a>

## FMetalViewableResource::UpdateLinkedViews

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 199 · prototype

```
void FMetalViewableResource::UpdateLinkedViews(FMetalRHICommandContext * Context)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169378)

<a id="sym-1169808"></a>

## GetTypeHash

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 207 · function

```
uint32 GetTypeHash(const MTLTexturePtr & TexturePtr)
```

AST · строки 207–210

```
209 Возвращает GetTypeHash(TexturePtr.get())
```

<a id="sym-1169809"></a>

## FMetalSurface::FMetalSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 219 · prototype

```
FMetalSurface::FMetalSurface(FMetalDevice & Device,FMetalTextureCreateDesc const & CreateDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169302)

Комментарий исходника

```
Constructor that will create Texture and Color/DepthBuffers as needed
```

<a id="sym-1169810"></a>

## FMetalSurface::~FMetalSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 224 · prototype

```
FMetalSurface::~FMetalSurface()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169311)

Комментарий исходника

```
Destructor
```

<a id="sym-1169811"></a>

## FMetalSurface::FMetalSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 230 · function

```
FMetalSurface::FMetalSurface(FMetalDevice & MetalDevice,MTLTexturePtr InTexture,FRHITextureCreateDesc const & CreateDesc)
```

AST · строки 230–237

```
231 Инициализирует — : FRHITexture (CreateDesc) , Device (MetalDevice) , FormatKey (0) , Texture (InTexture) , Viewport (nullptr) , TotalTextureSize (0)
237 Пустое тело функции.
```

<a id="sym-1169812"></a>

## FMetalSurface::Initialize

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 241 · prototype

```
void FMetalSurface::Initialize(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169308)

<a id="sym-1169813"></a>

## FMetalSurface::AllocSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 244 · prototype

```
MTL::Buffer * FMetalSurface::AllocSurface(const FRHILockTextureArgs & Arguments,uint32 MipBytes,uint32 DestStride)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169314)

Комментарий исходника

```
@returns A newly allocated buffer object large enough for the surface within the texture specified.
```

<a id="sym-1169814"></a>

## FMetalSurface::UpdateSurfaceAndDestroySourceBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 249 · prototype

```
void FMetalSurface::UpdateSurfaceAndDestroySourceBuffer(FMetalRHICommandContext * Context,MTL::Buffer * SourceBuffer,uint32 MipIndex,uint32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169315)

Комментарий исходника

```
Apply the data in Buffer to the surface specified.
Will also handle destroying SourceBuffer appropriately.
```

<a id="sym-1169815"></a>

## FMetalSurface::Lock

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 256 · prototype

```
FRHILockTextureResult FMetalSurface::Lock(const FRHILockTextureArgs & Arguments,bool bSingleLayer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169316)

Комментарий исходника

```
Locks one of the texture's mip-maps.
@param ArrayIndex Index of the texture array/face in the form Index*6+Face
@return A pointer to the specified texture data.
```

<a id="sym-1169816"></a>

## FMetalSurface::Unlock

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 261 · prototype

```
void FMetalSurface::Unlock(const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169319)

Комментарий исходника

```
Unlocks a previously locked mip-map.
@param ArrayIndex Index of the texture array/face in the form Index*6+Face
```

<a id="sym-1169817"></a>

## FMetalSurface::AsyncLock

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 268 · prototype

```
FRHILockTextureResult FMetalSurface::AsyncLock(FRHICommandListBase & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169321)

Комментарий исходника

```
Locks one of the texture's mip-maps.
@param ArrayIndex Index of the texture array/face in the form Index*6+Face
@return A pointer to the specified texture data.
```

<a id="sym-1169818"></a>

## FMetalSurface::GetMipSize

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 273 · prototype

```
uint32 FMetalSurface::GetMipSize(uint32 MipIndex,uint32 * Stride,bool bSingleLayer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169322)

Комментарий исходника

```
Returns how much memory a single mip uses, and optionally returns the stride
```

<a id="sym-1169819"></a>

## FMetalSurface::GetMemorySize

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 278 · prototype

```
uint32 FMetalSurface::GetMemorySize()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169323)

Комментарий исходника

```
Returns how much memory is used by the surface
```

<a id="sym-1169820"></a>

## FMetalSurface::GetNumFaces

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 281 · prototype

```
uint32 FMetalSurface::GetNumFaces()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169324)

Комментарий исходника

```
Returns the number of faces for the texture
```

<a id="sym-1169821"></a>

## FMetalSurface::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 284 · prototype

```
MTLTexturePtr FMetalSurface::GetDrawableTexture()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169325)

Комментарий исходника

```
Gets the drawable texture if this is a back-buffer surface.
```

<a id="sym-1169822"></a>

## FMetalSurface::ReleaseDrawableTexture

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 285 · prototype

```
void FMetalSurface::ReleaseDrawableTexture()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169326)

<a id="sym-1169823"></a>

## FMetalSurface::GetCurrentTexture

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 287 · prototype

```
MTLTexturePtr FMetalSurface::GetCurrentTexture()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169327)

<a id="sym-1169824"></a>

## FMetalSurface::Reallocate

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 289 · prototype

```
MTLTexturePtr FMetalSurface::Reallocate(MTLTexturePtr Texture,MTL::TextureUsage UsageModifier)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169294)

<a id="sym-1169825"></a>

## FMetalSurface::MakeAliasable

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 290 · prototype

```
void FMetalSurface::MakeAliasable(void)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169295)

<a id="sym-1169826"></a>

## FMetalSurface::GetTextureBaseRHI

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 292 · function

```
void * FMetalSurface::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 292–295

```
294 Возвращает this
```

<a id="sym-1169827"></a>

## FMetalSurface::GetNativeResource

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 297 · function

```
void * FMetalSurface::GetNativeResource() const
```

Возвращает результат Texture.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает Texture.get()
```

<a id="sym-1169828"></a>

## FMetalSurface::GetDefaultBindlessHandle

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 303 · function

```
FRHIDescriptorHandle FMetalSurface::GetDefaultBindlessHandle() const
```

AST · строки 303–306

```
305 Возвращает BindlessHandle
```

<a id="sym-1169829"></a>

## FMetalSurface::SafeRelease

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 335 · prototype

```
void FMetalSurface::SafeRelease(MTLTexturePtr Texture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169313)

Комментарий исходника

```
Safely releases the texture when not in use
@param MTLTexturePtr Texture from surface to be released
```

<a id="sym-1169830"></a>

## FMetalExternalSurface::FMetalExternalSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 355 · prototype

```
FMetalExternalSurface::FMetalExternalSurface(FMetalDevice & MetalDevice,MTLTexturePtr InTexture,FRHITextureCreateDesc const & CreateDesc,TUniqueFunction<void ()> && InOnDeleteFunction)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169303)

<a id="sym-1169831"></a>

## FMetalExternalSurface::~FMetalExternalSurface

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 356 · prototype

```
FMetalExternalSurface::~FMetalExternalSurface()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169304)

<a id="sym-1169832"></a>

## FMetalBufferData::~FMetalBufferData

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 365 · prototype

```
FMetalBufferData::~FMetalBufferData()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168678)

<a id="sym-1169833"></a>

## FMetalBufferData::InitWithSize

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 366 · prototype

```
void FMetalBufferData::InitWithSize(uint32 Size)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168679)

<a id="sym-1169834"></a>

## FMetalRHIBuffer::FMetalRHIBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 375 · prototype

```
FMetalRHIBuffer::FMetalRHIBuffer(FRHICommandListBase & RHICmdList,FMetalDevice & MetalDevice,const FRHIBufferCreateDesc & CreateDesc,FResourceArrayUploadInterface * InResourceArray)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168683)

<a id="sym-1169835"></a>

## FMetalRHIBuffer::~FMetalRHIBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 376 · prototype

```
FMetalRHIBuffer::~FMetalRHIBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168685)

<a id="sym-1169836"></a>

## FMetalRHIBuffer::RequiresTransferBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 378 · prototype

```
bool FMetalRHIBuffer::RequiresTransferBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168690)

<a id="sym-1169837"></a>

## FMetalRHIBuffer::AllocateBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 380 · prototype

```
void FMetalRHIBuffer::AllocateBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168687)

<a id="sym-1169838"></a>

## FMetalRHIBuffer::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 381 · prototype

```
void FMetalRHIBuffer::ReleaseBuffer()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168688)

<a id="sym-1169839"></a>

## FMetalRHIBuffer::SwitchBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 382 · prototype

```
void FMetalRHIBuffer::SwitchBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168686)

<a id="sym-1169840"></a>

## FMetalRHIBuffer::Lock

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 387 · prototype

```
void * FMetalRHIBuffer::Lock(FRHICommandListBase & RHICmdList,EResourceLockMode LockMode,uint32 Offset,uint32 Size)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168692)

Комментарий исходника

```
Prepare a CPU accessible buffer for uploading to GPU memory
```

<a id="sym-1169841"></a>

## FMetalRHIBuffer::Unlock

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 392 · prototype

```
void FMetalRHIBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168695)

Комментарий исходника

```
Prepare a CPU accessible buffer for uploading to GPU memory
```

<a id="sym-1169842"></a>

## FMetalRHIBuffer::UploadTransferBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 394 · prototype

```
void FMetalRHIBuffer::UploadTransferBuffer(FRHICommandListBase & RHICmdList,FMetalBufferPtr && InTransferBuffer,uint32 UploadSize)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168697)

<a id="sym-1169843"></a>

## FMetalRHIBuffer::GetCurrentBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 397 · function

```
const FMetalBufferPtr & FMetalRHIBuffer::GetCurrentBuffer()
```

Границы Ctags · строки 397–404

```
399 Если (!CurrentBuffer)
401   Вызывает AllocateBuffer()
403 Возвращает CurrentBuffer
```

<a id="sym-1169844"></a>

## FMetalRHIBuffer::GetCurrentBufferOrNull

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 406 · function

```
const FMetalBufferPtr & FMetalRHIBuffer::GetCurrentBufferOrNull() const
```

Границы Ctags · строки 406–409

```
408 Возвращает CurrentBuffer
```

<a id="sym-1169845"></a>

## FMetalRHIBuffer::GetIndexType

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 412 · function

```
MTL::IndexType FMetalRHIBuffer::GetIndexType() const
```

AST · строки 412–415

```
414 Возвращает GetStride() == 2 ? MTL::IndexTypeUInt16 : MTL::IndexTypeUInt32
```

<a id="sym-1169846"></a>

## FMetalRHIBuffer::IsAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 418 · function

```
bool FMetalRHIBuffer::IsAccelerationStructure() const
```

Результат определяет оператор != для левого операнда AccelerationStructure и правого операнда nullptr.

AST · строки 418–421

```
420 Возвращает AccelerationStructure != nullptr
```

<a id="sym-1169847"></a>

## FMetalRHIBuffer::UsePrivateMemory

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 428 · prototype

```
bool FMetalRHIBuffer::UsePrivateMemory() const
```

[Разбор связанной реализации](symbols-1169.md#sym-1168682)

Комментарий исходника

```
Whether to allocate the resource from private memory.
```

<a id="sym-1169848"></a>

## FMetalRHIBuffer::TakeOwnership

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 430 · prototype

```
void FMetalRHIBuffer::TakeOwnership(FMetalRHIBuffer & Other)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168700)

<a id="sym-1169849"></a>

## FMetalRHIBuffer::ReleaseOwnership

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 431 · prototype

```
void FMetalRHIBuffer::ReleaseOwnership()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168701)

<a id="sym-1169850"></a>

## FMetalRHIBuffer::UpdateAllocationTags

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 457 · prototype

```
void FMetalRHIBuffer::UpdateAllocationTags()
```

[Разбор связанной реализации](symbols-1169.md#sym-1168710)

<a id="sym-1169851"></a>

## FMetalRHIBuffer::AllocTransferBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 462 · prototype

```
void FMetalRHIBuffer::AllocTransferBuffer(bool bOnRHIThread,uint32 InSize,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1169.md#sym-1168689)

Комментарий исходника

```
Allocate the CPU accessible buffer for data transfer.
```

<a id="sym-1169852"></a>

## FMetalResourceViewBase::FBufferView::FBufferView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 474 · function

```
FMetalResourceViewBase::FBufferView::FBufferView(FMetalBufferPtr Buffer,uint32 Offset,uint32 Size)
```

AST · строки 474–478

```
475 Инициализирует — : Buffer(Buffer) , Offset(Offset) , Size(Size)
478 Пустое тело функции.
```

<a id="sym-1169853"></a>

## FMetalResourceViewBase::FTextureBufferBacked::FTextureBufferBacked

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 490 · function

```
FMetalResourceViewBase::FTextureBufferBacked::FTextureBufferBacked(MTLTexturePtr Texture,FMetalBufferPtr Buffer,uint32 Offset,uint32 Size,EPixelFormat Format,bool bIsBuffer)
```

AST · строки 490–497

```
491 Инициализирует — : Texture(Texture) , Buffer(Buffer) , Offset(Offset) , Size(Size) , Format(Format) , bIsBuffer(bIsBuffer)
497 Пустое тело функции.
```

<a id="sym-1169854"></a>

## FMetalResourceViewBase::FMetalResourceViewBase

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 521 · function

```
FMetalResourceViewBase::FMetalResourceViewBase(FMetalDevice & InDevice)
```

AST · строки 521–522

```
521 Инициализирует — : Device(InDevice)
522 Пустое тело функции.
```

<a id="sym-1169855"></a>

## FMetalResourceViewBase::~FMetalResourceViewBase

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 525 · prototype

```
FMetalResourceViewBase::~FMetalResourceViewBase()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169379)

<a id="sym-1169856"></a>

## FMetalResourceViewBase::GetMetalType

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 527 · function

```
EMetalType FMetalResourceViewBase::GetMetalType() const
```

AST · строки 527–530

```
529 Возвращает static_cast<EMetalType>(Storage.GetIndex())
```

<a id="sym-1169857"></a>

## FMetalResourceViewBase::GetTextureView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 532 · function

```
const MTLTexturePtr & FMetalResourceViewBase::GetTextureView() const
```

Границы Ctags · строки 532–536

```
534 Вызывает check(GetMetalType() == EMetalType::TextureView)
535 Возвращает Storage.Get<MTLTexturePtr>()
```

<a id="sym-1169858"></a>

## FMetalResourceViewBase::GetBufferView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 538 · function

```
const FBufferView & FMetalResourceViewBase::GetBufferView() const
```

Границы Ctags · строки 538–542

```
540 Вызывает check(GetMetalType() == EMetalType::BufferView)
541 Возвращает Storage.Get<FBufferView>()
```

<a id="sym-1169859"></a>

## FMetalResourceViewBase::GetTextureBufferBacked

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 544 · function

```
const FTextureBufferBacked & FMetalResourceViewBase::GetTextureBufferBacked() const
```

Границы Ctags · строки 544–548

```
546 Вызывает check(GetMetalType() == EMetalType::TextureBufferBacked)
547 Возвращает Storage.Get<FTextureBufferBacked>()
```

<a id="sym-1169860"></a>

## FMetalResourceViewBase::GetAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 551 · function

```
FMetalAccelerationStructure * const & FMetalResourceViewBase::GetAccelerationStructure() const
```

Границы Ctags · строки 551–555

```
553 Вызывает check(GetMetalType() == EMetalType::AccelerationStructure)
554 Возвращает Storage.Get<FMetalAccelerationStructure*>()
```

<a id="sym-1169861"></a>

## FMetalResourceViewBase::UpdateView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 561 · prototype

```
void FMetalResourceViewBase::UpdateView(FMetalRHICommandContext * Context,const bool bConstructing)
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1169862"></a>

## FMetalResourceViewBase::InitAsTextureView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 564 · prototype

```
void FMetalResourceViewBase::InitAsTextureView(MTLTexturePtr)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169381)

<a id="sym-1169863"></a>

## FMetalResourceViewBase::InitAsBufferView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 565 · prototype

```
void FMetalResourceViewBase::InitAsBufferView(FMetalBufferPtr Buffer,uint32 Offset,uint32 Size)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169382)

<a id="sym-1169864"></a>

## FMetalResourceViewBase::InitAsTextureBufferBacked

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 566 · prototype

```
void FMetalResourceViewBase::InitAsTextureBufferBacked(MTLTexturePtr Texture,FMetalBufferPtr Buffer,uint32 Offset,uint32 Size,EPixelFormat Format,bool bIsBuffer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169383)

<a id="sym-1169865"></a>

## FMetalResourceViewBase::InitAsAccelerationStructure

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 569 · prototype

```
void FMetalResourceViewBase::InitAsAccelerationStructure(FMetalAccelerationStructure * AccelerationStructure)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169384)

<a id="sym-1169866"></a>

## FMetalResourceViewBase::Invalidate

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 572 · prototype

```
void FMetalResourceViewBase::Invalidate()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169380)

<a id="sym-1169867"></a>

## FMetalShaderResourceView::FMetalShaderResourceView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 584 · prototype

```
FMetalShaderResourceView::FMetalShaderResourceView(FMetalDevice & Device,FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169385)

<a id="sym-1169868"></a>

## FMetalShaderResourceView::~FMetalShaderResourceView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 586 · prototype

```
FMetalShaderResourceView::~FMetalShaderResourceView()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169387)

<a id="sym-1169869"></a>

## FMetalShaderResourceView::GetBaseResource

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 587 · prototype

```
FMetalViewableResource * FMetalShaderResourceView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169388)

<a id="sym-1169870"></a>

## FMetalShaderResourceView::UpdateView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 589 · prototype

```
void FMetalShaderResourceView::UpdateView(FMetalRHICommandContext * Context,const bool bConstructing)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169391)

<a id="sym-1169871"></a>

## FMetalShaderResourceView::GetBindlessHandle

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 595 · function

```
FRHIDescriptorHandle FMetalShaderResourceView::GetBindlessHandle() const
```

AST · строки 595–598

```
597 Возвращает BindlessHandle
```

<a id="sym-1169872"></a>

## FMetalUnorderedAccessView::FMetalUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 607 · prototype

```
FMetalUnorderedAccessView::FMetalUnorderedAccessView(FMetalDevice & Device,FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169392)

<a id="sym-1169873"></a>

## FMetalUnorderedAccessView::~FMetalUnorderedAccessView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 609 · prototype

```
FMetalUnorderedAccessView::~FMetalUnorderedAccessView()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169394)

<a id="sym-1169874"></a>

## FMetalUnorderedAccessView::GetBaseResource

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 610 · prototype

```
FMetalViewableResource * FMetalUnorderedAccessView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169395)

<a id="sym-1169875"></a>

## FMetalUnorderedAccessView::UpdateView

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 612 · prototype

```
void FMetalUnorderedAccessView::UpdateView(FMetalRHICommandContext * Context,const bool bConstructing)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169396)

<a id="sym-1169876"></a>

## FMetalUnorderedAccessView::ClearUAV

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 614 · prototype

```
void FMetalUnorderedAccessView::ClearUAV(TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> & RHICmdList,const void * ClearValue,bool bFloat)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169403)

<a id="sym-1169877"></a>

## FMetalUnorderedAccessView::ClearUAVWithBlitEncoder

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 616 · prototype

```
void FMetalUnorderedAccessView::ClearUAVWithBlitEncoder(TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> & RHICmdList,uint32 Pattern)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169399)

<a id="sym-1169878"></a>

## FMetalUnorderedAccessView::GetBindlessHandle

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 624 · function

```
FRHIDescriptorHandle FMetalUnorderedAccessView::GetBindlessHandle() const
```

AST · строки 624–627

```
626 Возвращает BindlessHandle
```

<a id="sym-1169879"></a>

## FMetalGPUFence::FMetalGPUFence

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 634 · prototype

```
FMetalGPUFence::FMetalGPUFence(FMetalDevice & Device,FName InName)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169406)

<a id="sym-1169880"></a>

## FMetalGPUFence::~FMetalGPUFence

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 635 · prototype

```
FMetalGPUFence::~FMetalGPUFence()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169407)

<a id="sym-1169881"></a>

## FMetalGPUFence::Clear

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 637 · prototype

```
void FMetalGPUFence::Clear()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169409)

<a id="sym-1169882"></a>

## FMetalGPUFence::Poll

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 638 · prototype

```
bool FMetalGPUFence::Poll() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169411)

<a id="sym-1169883"></a>

## FMetalGPUFence::Wait

Source/Runtime/Apple/MetalRHI/Public/MetalResources.h, строка 639 · prototype

```
void FMetalGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169412)

<a id="sym-1169884"></a>

## MakeStaticSampler

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 102 · function

```
IRStaticSamplerDescriptor MakeStaticSampler(const IRFilter Filter,const IRTextureAddressMode WrapMode,const uint32 Register,const uint32 Space)
```

AST · строки 102–121

```
104 Объявляет — IRStaticSamplerDescriptor Result = {};
106 Записывает в Result.Filter значение Filter
107 Записывает в Result.AddressU значение WrapMode
108 Записывает в Result.AddressV значение WrapMode
109 Записывает в Result.AddressW значение WrapMode
110 Записывает в Result.MipLODBias значение 0.0f
111 Записывает в Result.MaxAnisotropy значение 1
112 Записывает в Result.ComparisonFunc значение IRComparisonFunctionNever
113 Записывает в Result.BorderColor значение IRStaticBorderColorTransparentBlack
114 Записывает в Result.MinLOD значение 0.0f
115 Записывает в Result.MaxLOD значение FLT_MAX
116 Записывает в Result.ShaderRegister значение Register
117 Записывает в Result.RegisterSpace значение Space
118 Записывает в Result.ShaderVisibility значение IRShaderVisibilityAll
120 Возвращает Result
```

<a id="sym-1169885"></a>

## FMetalShaderBindings::Serialize

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 151 · prototype

```
FArchive & FMetalShaderBindings::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169886)

<a id="sym-1169886"></a>

## FMetalShaderBindings::Serialize

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 154 · function

```
FArchive & FMetalShaderBindings::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

Границы Ctags · строки 154–177

```
156 Операция — Ar << PackedGlobalArrays
157 Операция — Ar << SRT
158 Операция — Ar << ConstantBuffers
159 Операция — Ar << InOutMask
160 Операция — Ar << ArgumentBuffers
161 Если (ArgumentBuffers)
163   Операция — Ar << ArgumentBufferMasks
165 Операция — Ar << NumSamplers
166 Операция — Ar << NumUniformBuffers
167 Операция — Ar << NumUAVs
168 Операция — Ar << Flags
169 Если (EnumHasAnyFlags(Flags, EMetalBindingsFlags::UseMetalShaderConverter))
171   Операция — Ar << IRConverterReflectionJSON
172   Операция — Ar << RSNumCBVs
173   Операция — Ar << OutputSizeVS
174   Операция — Ar << MaxInputPrimitivesPerMeshThreadgroupGS
176 Возвращает Ar
```

<a id="sym-1169887"></a>

## FMetalRayTracingHeader::IsValid

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 218 · function

```
bool FMetalRayTracingHeader::IsValid() const
```

AST · строки 218–224

```
220 Возвращает (PayloadType != UINT32_MAX && PayloadSize != UINT32_MAX && DefaultBytecodeStage != IRShaderStageInvalid && !EntryPoint.IsEmpty())
```

<a id="sym-1169888"></a>

## FMetalRayTracingHeader::FMetalRayTracingHeader

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 226 · function

```
FMetalRayTracingHeader::FMetalRayTracingHeader()
```

AST · строки 226–235

```
227 Инициализирует — : PayloadType(UINT32_MAX) , PayloadSize(UINT32_MAX) , DefaultBytecodeStage(IRShaderStageInvalid) , ExtendedBytecodeStage(IRShaderStageInvalid) , ExtendedCodeDataOffset(-1) , ExtendedCodeDataSize(-1)
233 Пустое тело функции.
```

<a id="sym-1169889"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 237 · function

```
FArchive & operator <<(FArchive & Ar,FMetalRayTracingHeader & Header)
```

Границы Ctags · строки 237–252

```
239 Операция — Ar << Header.PayloadType
240 Операция — Ar << Header.PayloadSize
241 Операция — Ar << Header.DefaultBytecodeStage
242 Операция — Ar << Header.ExtendedBytecodeStage
243 Операция — Ar << Header.EntryPoint
244 Операция — Ar << Header.AnyHitEntryPoint
245 Операция — Ar << Header.IntersectionEntryPoint
246 Операция — Ar << Header.GlobalRootParams
247 Операция — Ar << Header.LocalRootParams
248 Операция — Ar << Header.ExtendedCodeDataOffset
249 Операция — Ar << Header.ExtendedCodeDataSize
251 Возвращает Ar
```

<a id="sym-1169890"></a>

## FMetalAttribute::FMetalAttribute

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 263 · function

```
FMetalAttribute::FMetalAttribute()
```

AST · строки 263–271

```
264 Инициализирует — : Index(0) , Components(0) , Offset(0) , Type(EMetalComponentType::Uint) , Semantic(0)
269 Пустое тело функции.
```

<a id="sym-1169891"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 273 · function

```
FArchive & operator <<(FArchive & Ar,FMetalAttribute & Attr)
```

Границы Ctags · строки 273–281

```
275 Операция — Ar << Attr.Index
276 Операция — Ar << Attr.Type
277 Операция — Ar << Attr.Components
278 Операция — Ar << Attr.Offset
279 Операция — Ar << Attr.Semantic
280 Возвращает Ar
```

<a id="sym-1169892"></a>

## FMetalCodeHeader::FMetalCodeHeader

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 300 · function

```
FMetalCodeHeader::FMetalCodeHeader()
```

AST · строки 300–311

```
301 Инициализирует — : SourceLen(0) , SourceCRC(0) , Version(0) , NumThreadsX(0) , NumThreadsY(0) , NumThreadsZ(0) , CompileFlags(0) , Frequency(0) , SideTable(-1)
310 Пустое тело функции.
```

<a id="sym-1169893"></a>

## FMetalCodeHeader::Serialize

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 313 · prototype

```
FArchive & FMetalCodeHeader::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169894)

<a id="sym-1169894"></a>

## FMetalCodeHeader::Serialize

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 317 · function

```
FArchive & FMetalCodeHeader::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

Границы Ctags · строки 317–336

```
319 Вызывает Bindings.Serialize(Ar, SRT)
321 Операция — Ar << SourceLen
322 Операция — Ar << SourceCRC
323 Операция — Ar << Version
324 Операция — Ar << Frequency
325 Если (Frequency == SF_Compute || IsRayTracingShaderFrequency((EShaderFrequency)Frequency))
327   Операция — Ar << NumThreadsX
328   Операция — Ar << NumThreadsY
329   Операция — Ar << NumThreadsZ
330   Операция — Ar << RayTracing
332 Операция — Ar << CompileFlags
333 Операция — Ar << SideTable
335 Возвращает Ar
```

<a id="sym-1169895"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 344 · function

```
FArchive & operator <<(FArchive & Ar,FMetalShaderLibraryHeader & Header)
```

Границы Ctags · строки 344–347

```
346 Возвращает Ar << Header.Format << Header.NumLibraries << Header.NumShadersPerLibrary
```

<a id="sym-1169896"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 350 · function

```
FArchive & operator <<(FArchive & Ar,IRRootDescriptor1 & RootDescriptor)
```

Границы Ctags · строки 350–357

```
352 Операция — Ar << RootDescriptor.ShaderRegister
353 Операция — Ar << RootDescriptor.RegisterSpace
354 Операция — Ar << reinterpret_cast<uint32&>(RootDescriptor.Flags)
356 Возвращает Ar
```

<a id="sym-1169897"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 359 · function

```
FArchive & operator <<(FArchive & Ar,IRRootParameter1 & RootParameter)
```

Границы Ctags · строки 359–366

```
361 Операция — Ar << reinterpret_cast<uint32&>(RootParameter.ParameterType)
362 Операция — Ar << RootParameter.Descriptor
363 Операция — Ar << reinterpret_cast<uint32&>(RootParameter.ShaderVisibility)
365 Возвращает Ar
```

<a id="sym-1169898"></a>

## operator <<

Source/Runtime/Apple/MetalRHI/Public/MetalShaderResources.h, строка 374 · function

```
FArchive & operator <<(FArchive & Ar,FMetalShaderBytecode & Info)
```

Границы Ctags · строки 374–378

```
376 Операция — Ar << Info.NativePath << Info.OutputFile << Info.ObjectFile
377 Возвращает Ar
```

<a id="sym-1169899"></a>

## FMetalSamplerState::FMetalSamplerState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 20 · prototype

```
FMetalSamplerState::FMetalSamplerState(class FMetalDevice & Device,const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169034)

Комментарий исходника

```
Constructor/destructor
```

<a id="sym-1169900"></a>

## FMetalSamplerState::~FMetalSamplerState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 21 · prototype

```
FMetalSamplerState::~FMetalSamplerState()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169035)

<a id="sym-1169901"></a>

## FMetalSamplerState::GetBindlessHandle

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 31 · function

```
FRHIDescriptorHandle FMetalSamplerState::GetBindlessHandle() const
```

AST · строки 31–31

```
31 Возвращает BindlessHandle
```

<a id="sym-1169902"></a>

## FMetalRasterizerState::FMetalRasterizerState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 44 · prototype

```
FMetalRasterizerState::FMetalRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169036)

Комментарий исходника

```
Constructor/destructor
```

<a id="sym-1169903"></a>

## FMetalRasterizerState::~FMetalRasterizerState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 45 · prototype

```
FMetalRasterizerState::~FMetalRasterizerState()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169037)

<a id="sym-1169904"></a>

## FMetalRasterizerState::GetInitializer

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 47 · prototype

```
bool FMetalRasterizerState::GetInitializer(FRasterizerStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169038)

<a id="sym-1169905"></a>

## FMetalDepthStencilState::FMetalDepthStencilState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 59 · prototype

```
FMetalDepthStencilState::FMetalDepthStencilState(MTL::Device * Device,const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169039)

Комментарий исходника

```
Constructor/destructor
```

<a id="sym-1169906"></a>

## FMetalDepthStencilState::~FMetalDepthStencilState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 60 · prototype

```
FMetalDepthStencilState::~FMetalDepthStencilState()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169040)

<a id="sym-1169907"></a>

## FMetalDepthStencilState::GetInitializer

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 62 · prototype

```
bool FMetalDepthStencilState::GetInitializer(FDepthStencilStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169041)

<a id="sym-1169908"></a>

## FMetalBlendState::FMetalBlendState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 77 · prototype

```
FMetalBlendState::FMetalBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169042)

Комментарий исходника

```
Constructor/destructor
```

<a id="sym-1169909"></a>

## FMetalBlendState::~FMetalBlendState

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 78 · prototype

```
FMetalBlendState::~FMetalBlendState()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169043)

<a id="sym-1169910"></a>

## FMetalBlendState::GetInitializer

Source/Runtime/Apple/MetalRHI/Public/MetalState.h, строка 80 · prototype

```
bool FMetalBlendState::GetInitializer(FBlendStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169044)

<a id="sym-1169911"></a>

## FMetalTempAllocator::FMetalTempAllocator

Source/Runtime/Apple/MetalRHI/Public/MetalTempAllocator.h, строка 18 · prototype

```
FMetalTempAllocator::FMetalTempAllocator(FMetalDevice & InDevice,uint32_t InMinAllocationSize,uint32_t InTargetAllocationLimit,uint32_t InAlignment)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169280)

<a id="sym-1169912"></a>

## FMetalTempAllocator::Allocate

Source/Runtime/Apple/MetalRHI/Public/MetalTempAllocator.h, строка 20 · prototype

```
FMetalBufferPtr FMetalTempAllocator::Allocate(const uint32_t Size)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169281)

<a id="sym-1169913"></a>

## FMetalTempAllocator::Cleanup

Source/Runtime/Apple/MetalRHI/Public/MetalTempAllocator.h, строка 21 · prototype

```
void FMetalTempAllocator::Cleanup()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169282)

<a id="sym-1169914"></a>

## FMetalTempAllocator::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalTempAllocator.h, строка 23 · function

```
void FMetalTempAllocator::ReleaseBuffer(FMetalBuffer *)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1169915"></a>

## FMetalSuballocatedUniformBuffer::FMetalSuballocatedUniformBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 44 · prototype

```
FMetalSuballocatedUniformBuffer::FMetalSuballocatedUniformBuffer(FMetalDevice & Device,const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169418)

Комментарий исходника

```
Creates a uniform buffer.
If Usage is SingleDraw or MultiFrame we will keep a copy of the data
```

<a id="sym-1169916"></a>

## FMetalSuballocatedUniformBuffer::~FMetalSuballocatedUniformBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 46 · prototype

```
FMetalSuballocatedUniformBuffer::~FMetalSuballocatedUniformBuffer()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169419)

<a id="sym-1169917"></a>

## FMetalSuballocatedUniformBuffer::GetBindlessHandle

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 49 · prototype

```
FRHIDescriptorHandle FMetalSuballocatedUniformBuffer::GetBindlessHandle() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169420)

<a id="sym-1169918"></a>

## FMetalSuballocatedUniformBuffer::Update

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 52 · prototype

```
void FMetalSuballocatedUniformBuffer::Update(FRHICommandListBase & RHICmdList,const void * Contents)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169421)

<a id="sym-1169919"></a>

## FMetalSuballocatedUniformBuffer::CopyResourceTable

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 56 · prototype

```
void FMetalSuballocatedUniformBuffer::CopyResourceTable(const void * Contents,TArray<TRefCountPtr<FRHIResource>> & OutResourceTable) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169423)

Комментарий исходника

```
Copies the RDG resources to a resource table for a deferred update on the RHI thread.
```

<a id="sym-1169920"></a>

## FMetalSuballocatedUniformBuffer::PushToGPUBacking

Source/Runtime/Apple/MetalRHI/Public/MetalUniformBuffer.h, строка 64 · prototype

```
void FMetalSuballocatedUniformBuffer::PushToGPUBacking(const void * Contents)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169422)

Комментарий исходника

```
Pushes the data in Contents to the gpu.
Updates the frame counter to FrameNumber.
(this is to support the case where we create buffer and reuse it many frames later).
This acquires a region in the current frame's transient uniform buffer
and copies Contents into that backing.
The amount of data is determined by the Layout
```

<a id="sym-1169921"></a>

## FMetalViewport::FMetalViewport

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 72 · prototype

```
FMetalViewport::FMetalViewport(FMetalDevice & InDevice,void * WindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169440)

<a id="sym-1169922"></a>

## FMetalViewport::~FMetalViewport

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 73 · prototype

```
FMetalViewport::~FMetalViewport()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169442)

<a id="sym-1169923"></a>

## FMetalViewport::Resize

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 75 · prototype

```
void FMetalViewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat Format,bool bWaitForRenderingThread=true)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169453)

<a id="sym-1169924"></a>

## FMetalViewport::GetBackBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 77 · prototype

```
TRefCountPtr<FMetalSurface> FMetalViewport::GetBackBuffer(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex=TOptional<int32> ()) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169456)

<a id="sym-1169925"></a>

## FMetalViewport::GetDrawable

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 80 · prototype

```
CA::MetalDrawable * FMetalViewport::GetDrawable(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-1170.md#sym-1169458)

<a id="sym-1169926"></a>

## FMetalViewport::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 81 · prototype

```
MTL::Texture * FMetalViewport::GetDrawableTexture(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-1170.md#sym-1169459)

<a id="sym-1169927"></a>

## FMetalViewport::GetDrawableTexture

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 82 · prototype

```
MTL::Texture * FMetalViewport::GetDrawableTexture(EMetalViewportAccessFlag Accessor,FMetalSurface * SurfaceWithDrawLayer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169460)

<a id="sym-1169928"></a>

## FMetalViewport::GetCurrentTexture

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 83 · prototype

```
MTL::Texture * FMetalViewport::GetCurrentTexture(EMetalViewportAccessFlag Accessor)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169461)

<a id="sym-1169929"></a>

## FMetalViewport::ReleaseDrawable

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 85 · prototype

```
void FMetalViewport::ReleaseDrawable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169930"></a>

## FMetalViewport::ReleaseDrawable

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 86 · prototype

```
void FMetalViewport::ReleaseDrawable(int32 DrawLayerKey)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169462)

<a id="sym-1169931"></a>

## FMetalViewport::CreateNativeLayer

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 89 · prototype

```
void FMetalViewport::CreateNativeLayer(int32 NewNativeLayer,void * NativeViewHandle,const TArray<TInterval<int32>> & LayerRanges)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169446)

<a id="sym-1169932"></a>

## FMetalViewport::DeleteNativeLayer

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 90 · prototype

```
void FMetalViewport::DeleteNativeLayer(int32 OldNativeLayer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169444)

<a id="sym-1169933"></a>

## FMetalViewport::SetDefaultNativeLayer

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 91 · prototype

```
void FMetalViewport::SetDefaultNativeLayer(int32 NativeLayer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169448)

<a id="sym-1169934"></a>

## FMetalViewport::GetNativeBackBufferTexture

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 95 · function

```
void * FMetalViewport::GetNativeBackBufferTexture() const
```

AST · строки 95–95

```
95 Возвращает GetBackBuffer(EMetalViewportAccessRenderer, TOptional<int32>()).GetReference()
```

<a id="sym-1169935"></a>

## FMetalViewport::GetNativeBackBufferRT

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 96 · function

```
void * FMetalViewport::GetNativeBackBufferRT() const
```

AST · строки 96–96

```
96 Возвращает (const_cast<FMetalViewport *>(this))->GetDrawableTexture(EMetalViewportAccessRenderer)
```

<a id="sym-1169936"></a>

## FMetalViewport::GetWindow

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 99 · prototype

```
NSWindow * FMetalViewport::GetWindow() const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169464)

<a id="sym-1169937"></a>

## FMetalViewport::SetCustomPresent

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 103 · function

```
void FMetalViewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

Выполняет присваивание CustomPresent из InCustomPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1169938"></a>

## FMetalViewport::GetCustomPresent

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 108 · function

```
FRHICustomPresent * FMetalViewport::GetCustomPresent() const
```

AST · строки 108–108

```
108 Возвращает CustomPresent
```

<a id="sym-1169939"></a>

## FMetalViewport::Present

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 111 · prototype

```
void FMetalViewport::Present(FMetalCommandBuffer * CommandBuffer,bool bLockToVsync)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169469)

<a id="sym-1169940"></a>

## FMetalViewport::GetDrawableImmersiveTextures

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 114 · prototype

```
void FMetalViewport::GetDrawableImmersiveTextures(EMetalViewportAccessFlag Accessor,cp_drawable_t SwiftDrawable,MTL::Texture * & OutColorTexture,MTL::Texture * & OutDepthTexture)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169470)

<a id="sym-1169941"></a>

## FMetalViewport::PresentImmersive

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 115 · prototype

```
void FMetalViewport::PresentImmersive(const MetalRHIVisionOS::PresentImmersiveParams & Params)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169471)

<a id="sym-1169942"></a>

## FMetalViewport::GetBackingSlateWindow

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 119 · prototype

```
TSharedPtr<SWindow> FMetalViewport::GetBackingSlateWindow()
```

[Разбор связанной реализации](symbols-1170.md#sym-1169450)

<a id="sym-1169943"></a>

## FMetalViewport::CreateNewMetalView

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 124 · prototype

```
FMetalView * FMetalViewport::CreateNewMetalView(bool bIsContentView,NSWindowOrderingMode ViewOrder,NSView * ViewRelativeTo,TInterval<int32> LayerRange)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169443)

<a id="sym-1169944"></a>

## FMetalViewport::GetViewportIndex

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 127 · prototype

```
uint32 FMetalViewport::GetViewportIndex(EMetalViewportAccessFlag Accessor) const
```

[Разбор связанной реализации](symbols-1170.md#sym-1169449)

<a id="sym-1169945"></a>

## FMetalViewport::PresentDrawLayers

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 128 · prototype

```
void FMetalViewport::PresentDrawLayers(FMetalCommandBuffer * CommandBuffer)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169466)

<a id="sym-1169946"></a>

## FMetalViewport::GetDrawableInternal

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 130 · prototype

```
CA::MetalDrawable * FMetalViewport::GetDrawableInternal(EMetalViewportAccessFlag Accessor,TOptional<int32> DrawLayerIndex,bool bLockAlreadyAquired)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 810](symbols-1170.md#sym-1169458)

<a id="sym-1169947"></a>

## FMetalViewport::GetCommittedDrawableToPresent

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 155 · prototype

```
CommittedDrawable FMetalViewport::GetCommittedDrawableToPresent(int32 DrawLayer,FMetalCommandBuffer * CommandBuffer,bool & bLayersToDraw,FMetalView ** TheView)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169465)

<a id="sym-1169948"></a>

## FMetalViewport::GetCommittedDrawableToPresent

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 158 · prototype

```
CommittedDrawable FMetalViewport::GetCommittedDrawableToPresent(int32 DrawLayer,FMetalCommandBuffer * CommandBuffer,bool & bLayersToDraw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1169949"></a>

## FMetalViewport::ResizeBackBuffer

Source/Runtime/Apple/MetalRHI/Public/MetalViewport.h, строка 162 · prototype

```
void FMetalViewport::ResizeBackBuffer(int32 DrawLayerKey,uint32 Index,uint32 InSizeX,uint32 InSizeY,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1170.md#sym-1169451)

<a id="sym-1169950"></a>

## UE::Cursor::CalculateDeltaWithAcceleration

Source/Runtime/ApplicationCore/Internal/GenericPlatform/CursorUtils.h, строка 10 · prototype

```
float UE::Cursor::CalculateDeltaWithAcceleration(int32 Delta,float Sensitivity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170340)

<a id="sym-1169951"></a>

## VersionInfo::VersionInfo

Source/Runtime/ApplicationCore/Internal/Windows/WindowsRedistributableValidation.h, строка 10 · prototype

```
VersionInfo::VersionInfo()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1169952"></a>

## VersionInfo::VersionInfo

Source/Runtime/ApplicationCore/Internal/Windows/WindowsRedistributableValidation.h, строка 12 · function

```
VersionInfo::VersionInfo(unsigned long InMajor,unsigned long InMinor,unsigned long InBld,unsigned long InRbld)
```

AST · строки 12–17

```
13 Инициализирует — : Major(InMajor) , Minor(InMinor) , Bld(InBld) , Rbld(InRbld)
17 Пустое тело функции.
```

<a id="sym-1169953"></a>

## VersionInfo::VersionInfo

Source/Runtime/ApplicationCore/Internal/Windows/WindowsRedistributableValidation.h, строка 19 · function

```
VersionInfo::VersionInfo(unsigned long long InVersion)
```

AST · строки 19–24

```
20 Инициализирует — : Major((InVersion >> 48) & 0xffff) , Minor((InVersion >> 32) & 0xffff) , Bld((InVersion >> 16) & 0xffff) , Rbld((InVersion >> 0) & 0xffff)
24 Пустое тело функции.
```

<a id="sym-1169954"></a>

## VersionInfo::IsSet

Source/Runtime/ApplicationCore/Internal/Windows/WindowsRedistributableValidation.h, строка 27 · function

```
bool VersionInfo::IsSet() const
```

AST · строки 27–30

```
29 Возвращает Major || Minor || Bld || Rbld
```

<a id="sym-1169955"></a>

## IsVersionValid

Source/Runtime/ApplicationCore/Internal/Windows/WindowsRedistributableValidation.h, строка 45 · function

```
bool IsVersionValid(const VersionInfo & Version,const VersionInfo & MinVersion)
```

AST · строки 45–52

```
47 Если (Version.Major > MinVersion.Major)
47   Возвращает true
48 Если (Version.Major == MinVersion.Major && Version.Minor > MinVersion.Minor)
48   Возвращает true
49 Если (Version.Major == MinVersion.Major && Version.Minor == MinVersion.Minor && Version.Bld > MinVersion.Bld)
49   Возвращает true
50 Если (Version.Major == MinVersion.Major && Version.Minor == MinVersion.Minor && Version.Bld == MinVersion.Bld && Version.Rbld >= MinVersion.Rbld)
50   Возвращает true
51 Возвращает false
```

<a id="sym-1169956"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidApplication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1169957"></a>

## FAndroidApplication::CreateAndroidApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 36 · function

```
FAndroidApplication * FAndroidApplication::CreateAndroidApplication()
```

AST · строки 36–39

```
38 Возвращает new FAndroidApplication()
```

<a id="sym-1169958"></a>

## FAndroidApplication::FAndroidApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 41 · function

```
FAndroidApplication::FAndroidApplication()
```

AST · строки 41–47

```
42 Инициализирует — : GenericApplication(MakeShareable(new FAndroidCursor())) , InputInterface( FAndroidInputInterface::Create( MessageHandler, Cursor ) ) , bHasLoadedInputPlugins(false)
46 Записывает в _application значение this
```

<a id="sym-1169959"></a>

## FAndroidApplication::FAndroidApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 49 · function

```
FAndroidApplication::FAndroidApplication(TSharedPtr<class FAndroidInputInterface> InInputInterface)
```

AST · строки 49–55

```
50 Инициализирует — : GenericApplication((InInputInterface.IsValid() && InInputInterface->GetCursor()) ? InInputInterface->GetCursor() : MakeShareable(new FAndroidCursor())) , InputInterface(InInputInterface) , bHasLoadedInputPlugins(false)
54 Записывает в _application значение this
```

<a id="sym-1169960"></a>

## FAndroidApplication::~FAndroidApplication

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 57 · function

```
FAndroidApplication::~FAndroidApplication()
```

AST · строки 57–60

```
59 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-1169961"></a>

## FAndroidApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 62 · function

```
void FAndroidApplication::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 62–66

```
64 Вызывает GenericApplication::SetMessageHandler(InMessageHandler)
65 Вызывает InputInterface->SetMessageHandler( MessageHandler )
```

<a id="sym-1169962"></a>

## FAndroidApplication::AddExternalInputDevice

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 68 · function

```
void FAndroidApplication::AddExternalInputDevice(TSharedPtr<IInputDevice> InputDevice)
```

AST · строки 68–74

```
70 Если (InputDevice.IsValid())
72   Вызывает InputInterface->AddExternalInputDevice(MoveTemp(InputDevice))
```

<a id="sym-1169963"></a>

## FAndroidApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 76 · function

```
void FAndroidApplication::PollGameDeviceState(const float TimeDelta)
```

AST · строки 76–117

```
78 Если (!bHasLoadedInputPlugins)
81   Объявляет — TArray<IInputDeviceModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<IInputDeviceModule>(IInputDeviceModule::GetModularFeatureName());
82   Цикл — for (auto InputPluginIt = PluginImplementations.CreateIterator(); InputPluginIt; ++InputPluginIt)
84     Объявляет — TSharedPtr<IInputDevice> Device = (*InputPluginIt)->CreateInputDevice(MessageHandler);
85     Вызывает AddExternalInputDevice(MoveTemp(Device))
89   Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FAndroidApplication::OnInputDeviceModuleRegistered)
91   Записывает в bHasLoadedInputPlugins значение true
95 Вызывает InputInterface->Tick( TimeDelta )
96 Вызывает InputInterface->SendControllerEvents()
99 Если (bWindowSizeChanged && Windows.Num() > 0)
102   Объявляет — int32 WindowX,WindowY, WindowWidth,WindowHeight;
103   Вызывает Windows[0]->GetFullScreenInfo(WindowX, WindowY, WindowWidth, WindowHeight)
105   Вызывает GenericApplication::GetMessageHandler()->OnSizeChanged(Windows[0],WindowWidth,WindowHeight, false)
106   Вызывает GenericApplication::GetMessageHandler()->OnResizingWindow(Windows[0])
108   Объявляет — FDisplayMetrics DisplayMetrics;
109   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
110   Вызывает BroadcastDisplayMetricsChanged(DisplayMetrics)
111   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
113   Записывает в bWindowSizeChanged значение false
116 Вызывает HandleDeviceOrientation()
```

<a id="sym-1169964"></a>

## FAndroidApplication::HandleDeviceOrientation

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 119 · function

```
void FAndroidApplication::HandleDeviceOrientation()
```

AST · строки 119–129

```
121 Вызывает FAndroidMisc::UpdateDeviceOrientation()
122 Объявляет — const auto PreviousDeviceOrientation = DeviceOrientation;
123 Записывает в DeviceOrientation значение FAndroidMisc::GetDeviceOrientation()
125 Если (PreviousDeviceOrientation != DeviceOrientation)
127   Вызывает FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.Broadcast((int32)DeviceOrientation)
```

<a id="sym-1169965"></a>

## FAndroidApplication::GetWorkArea

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 131 · function

```
FPlatformRect FAndroidApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

Возвращает результат FAndroidWindow::GetScreenRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FAndroidWindow::GetScreenRect()
```

<a id="sym-1169966"></a>

## FAndroidApplication::GetInputInterface

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 136 · function

```
IInputInterface * FAndroidApplication::GetInputInterface()
```

Возвращает результат InputInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–140

```
139 Возвращает InputInterface.Get()
```

<a id="sym-1169967"></a>

## FAndroidApplication::Tick

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 142 · function

```
void FAndroidApplication::Tick(const float TimeDelta)
```

Передаёт управление MessageHandler->OnCursorSet без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–146

```
145 Вызывает MessageHandler->OnCursorSet()
```

<a id="sym-1169968"></a>

## FAndroidApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 148 · function

```
bool FAndroidApplication::IsGamepadAttached() const
```

AST · строки 148–158

```
150 Объявляет — FAndroidInputInterface* AndroidInputInterface = (FAndroidInputInterface*)InputInterface.Get();
152 Если (AndroidInputInterface)
154   Возвращает AndroidInputInterface->IsGamepadAttached()
157 Возвращает false
```

<a id="sym-1169969"></a>

## FAndroidApplication::GetNativeWindowResolution

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 160 · function

```
bool FAndroidApplication::GetNativeWindowResolution(int32_t & OutWidth,int32_t & OutHeight) const
```

AST · строки 160–169

```
162 Если (Windows.IsEmpty())
162   Возвращает false
164 Объявляет — const TSharedPtr<FAndroidWindow>& Window = Windows[0];
166 Если (!Window.IsValid())
166   Возвращает false
168 Возвращает Window->GetNativeWindowResolution(OutWidth, OutHeight)
```

<a id="sym-1169970"></a>

## FAndroidApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 171 · function

```
TSharedPtr<FGenericWindow> FAndroidApplication::GetWindowUnderCursor()
```

AST · строки 171–174

```
173 Возвращает CurrentlyTouchedWindow
```

<a id="sym-1169971"></a>

## FAndroidApplication::SetCurrentlyTouchedWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 176 · function

```
void FAndroidApplication::SetCurrentlyTouchedWindow(TSharedPtr<FGenericWindow> InWindow)
```

AST · строки 176–179

```
178 Записывает в CurrentlyTouchedWindow значение MoveTemp(InWindow)
```

<a id="sym-1169972"></a>

## FAndroidApplication::GetPrimaryWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 181 · function

```
TSharedPtr<FAndroidWindow> FAndroidApplication::GetPrimaryWindow() const
```

AST · строки 181–184

```
183 Возвращает Windows.Num() > 0 ? TSharedPtr<FAndroidWindow>(Windows[0]) : TSharedPtr<FAndroidWindow>()
```

<a id="sym-1169973"></a>

## FDisplayMetrics::RebuildDisplayMetrics

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 186 · function

```
void FDisplayMetrics::RebuildDisplayMetrics(FDisplayMetrics & OutDisplayMetrics)
```

AST · строки 186–227

```
189 Записывает в OutDisplayMetrics.PrimaryDisplayWorkAreaRect значение FAndroidWindow::GetScreenRect()
190 Записывает в OutDisplayMetrics.VirtualDisplayRect значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect
193 Записывает в OutDisplayMetrics.PrimaryDisplayWidth значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Right - OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Left
194 Записывает в OutDisplayMetrics.PrimaryDisplayHeight значение OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - OutDisplayMetrics.PrimaryDisplayWorkAreaRect.Top
197 Вызывает OutDisplayMetrics.ApplyDefaultSafeZones()
199 Объявляет — bool bIsPortrait = FAndroidWindow::IsPortraitOrientation();
200 Объявляет — FVector4 SafeZoneRect = FAndroidWindow::GetSafezone(bIsPortrait);
203 Если (const FString* SafeZoneVar = FPlatformMisc::GetConfigRulesVariable(bIsPortrait ? TEXT("SafeZone_Portrait") : TEXT("SafeZone_Landscape")))
205   Объявляет — TArray<FString> ZoneVector;
206   Вызывает ZoneVector.Reserve(4)
208   Объявляет — int ZoneParseCount = SafeZoneVar->ParseIntoArray(ZoneVector, TEXT(","), true);
209   Вызывает ensureMsgf(ZoneParseCount == 4, TEXT("SafeZone variable not properly formatted."))
211   Если (ZoneParseCount == 4)
213     Записывает в SafeZoneRect значение FVector4(FCString::Atof(*ZoneVector[0]), FCString::Atof(*ZoneVector[1]), FCString::Atof(*ZoneVector[2]), FCString::Atof(*ZoneVector[3]))
217 Объявляет — const double Inset_Left = SafeZoneRect.X > 0 ? SafeZoneRect.X * OutDisplayMetrics.PrimaryDisplayWidth : -1.0f;
218 Объявляет — const double Inset_Top = SafeZoneRect.Y > 0 ? SafeZoneRect.Y * OutDisplayMetrics.PrimaryDisplayHeight : -1.0f;
219 Объявляет — const double Inset_Right = SafeZoneRect.Z > 0 ? SafeZoneRect.Z * OutDisplayMetrics.PrimaryDisplayWidth : -1.0f;
220 Объявляет — const double Inset_Bottom = SafeZoneRect.W > 0 ? SafeZoneRect.W * OutDisplayMetrics.PrimaryDisplayHeight : -1.0f;
222 Записывает в OutDisplayMetrics.TitleSafePaddingSize.X значение (Inset_Left >= 0.0f) ? Inset_Left : OutDisplayMetrics.TitleSafePaddingSize.X
223 Записывает в OutDisplayMetrics.TitleSafePaddingSize.Y значение (Inset_Top >= 0.0f) ? Inset_Top : OutDisplayMetrics.TitleSafePaddingSize.Y
224 Записывает в OutDisplayMetrics.TitleSafePaddingSize.Z значение (Inset_Right >= 0.0f) ? Inset_Right : OutDisplayMetrics.TitleSafePaddingSize.Z
225 Записывает в OutDisplayMetrics.TitleSafePaddingSize.W значение (Inset_Bottom >= 0.0f) ? Inset_Bottom : OutDisplayMetrics.TitleSafePaddingSize.W
226 Записывает в OutDisplayMetrics.ActionSafePaddingSize значение OutDisplayMetrics.TitleSafePaddingSize
```

<a id="sym-1169974"></a>

## FAndroidApplication::MakeWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 229 · function

```
TSharedRef<FGenericWindow> FAndroidApplication::MakeWindow()
```

Возвращает результат FAndroidWindow::Make без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FAndroidWindow::Make()
```

<a id="sym-1169975"></a>

## FAndroidApplication::InitializeWindow

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 234 · function

```
void FAndroidApplication::InitializeWindow(const TSharedRef<FGenericWindow> & InWindow,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

AST · строки 234–241

```
236 Объявляет — const TSharedRef< FAndroidWindow > Window = StaticCastSharedRef< FAndroidWindow >( InWindow );
237 Объявляет — const TSharedPtr< FAndroidWindow > ParentWindow = StaticCastSharedPtr< FAndroidWindow >( InParent );
239 Вызывает Windows.Add( Window )
240 Вызывает Window->Initialize( this, InDefinition, ParentWindow, bShowImmediately )
```

<a id="sym-1169976"></a>

## FAndroidApplication::OnWindowSizeChanged

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 243 · function

```
void FAndroidApplication::OnWindowSizeChanged()
```

Выполняет присваивание bWindowSizeChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в bWindowSizeChanged значение true
```

<a id="sym-1169977"></a>

## FAndroidApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Private/Android/AndroidApplication.cpp, строка 248 · function

```
void FAndroidApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 248–257

```
250 Если (Type == IInputDeviceModule::GetModularFeatureName())
252   Объявляет — IInputDeviceModule* Module = static_cast<IInputDeviceModule*>(ModularFeature);
254   Объявляет — TSharedPtr<IInputDevice> Device = Module->CreateInputDevice(MessageHandler);
255   Вызывает AddExternalInputDevice(MoveTemp(Device))
```

<a id="sym-1169978"></a>

## FAndroidCursor::FAndroidCursor

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 6 · function

```
FAndroidCursor::FAndroidCursor()
```

AST · строки 6–12

```
7 Инициализирует — : CurrentType(EMouseCursor::None) , CurrentPosition(FVector2D::ZeroVector) , CursorClipRect() , bShow(false)
11 Пустое тело функции.
```

<a id="sym-1169979"></a>

## FAndroidCursor::SetPosition

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 14 · function

```
void FAndroidCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 14–20

```
16 Объявляет — FVector2D NewPosition(X, Y);
18 Вызывает UpdateCursorClipping(NewPosition)
19 Записывает в CurrentPosition значение NewPosition
```

<a id="sym-1169980"></a>

## FAndroidCursor::SetType

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 22 · function

```
void FAndroidCursor::SetType(const EMouseCursor::Type InNewCursor)
```

Выполняет присваивание CurrentType из InNewCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в CurrentType значение InNewCursor
```

<a id="sym-1169981"></a>

## FAndroidCursor::GetSize

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 27 · function

```
void FAndroidCursor::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 27–31

```
29 Записывает в Width значение 32
30 Записывает в Height значение 32
```

<a id="sym-1169982"></a>

## FAndroidCursor::Show

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 33 · function

```
void FAndroidCursor::Show(bool bInShow)
```

Выполняет присваивание bShow из bInShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в bShow значение bInShow
```

<a id="sym-1169983"></a>

## FAndroidCursor::Lock

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 38 · function

```
void FAndroidCursor::Lock(const RECT * const Bounds)
```

AST · строки 38–63

```
40 Если (Bounds == NULL)
42   Объявляет — FDisplayMetrics DisplayMetrics;
43   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
46   Записывает в CursorClipRect.Min значение FIntPoint::ZeroValue
47   Записывает в CursorClipRect.Max.X значение DisplayMetrics.PrimaryDisplayWidth - 1
48   Записывает в CursorClipRect.Max.Y значение DisplayMetrics.PrimaryDisplayHeight - 1
50 Иначе
52   Записывает в CursorClipRect.Min.X значение (int32)Bounds->left
53   Записывает в CursorClipRect.Min.Y значение (int32)Bounds->top
54   Записывает в CursorClipRect.Max.X значение (int32)Bounds->right - 1
55   Записывает в CursorClipRect.Max.Y значение (int32)Bounds->bottom - 1
58 Объявляет — FVector2D Position = GetPosition();
59 Если (UpdateCursorClipping(Position))
```

<a id="sym-1169984"></a>

## FAndroidCursor::UpdateCursorClipping

Source/Runtime/ApplicationCore/Private/Android/AndroidCursor.cpp, строка 65 · function

```
bool FAndroidCursor::UpdateCursorClipping(FVector2D & CursorPosition)
```

AST · строки 65–95

```
67 Объявляет — bool bAdjusted = false;
69 Если (CursorClipRect.Area() > 0)
71   Если (CursorPosition.X < CursorClipRect.Min.X)
73     Записывает в CursorPosition.X значение CursorClipRect.Min.X
74     Записывает в bAdjusted значение true
76   Иначе
76     Если (CursorPosition.X > CursorClipRect.Max.X)
78       Записывает в CursorPosition.X значение CursorClipRect.Max.X
79       Записывает в bAdjusted значение true
82   Если (CursorPosition.Y < CursorClipRect.Min.Y)
84     Записывает в CursorPosition.Y значение CursorClipRect.Min.Y
85     Записывает в bAdjusted значение true
87   Иначе
87     Если (CursorPosition.Y > CursorClipRect.Max.Y)
89       Записывает в CursorPosition.Y значение CursorClipRect.Max.Y
90       Записывает в bAdjusted значение true
94 Возвращает bAdjusted
```

<a id="sym-1169985"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetInstance

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 15 · function

```
TWeakPtr<FAndroidGameControllerMapper> GameControllerMapping::FAndroidGameControllerMapper::GetInstance()
```

AST · строки 15–29

```
17 Если (Instance == nullptr)
19   Записывает в Instance значение MakeShareable(new FAndroidGameControllerMapper())
20   Объявляет — bool bBlockAndroidKeysOnControllers = false;
21   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bBlockAndroidKeysOnControllers"), bBlockAndroidKeysOnControllers, GEngineIni)
22   Если (!Instance->InitByDataFile())
24     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidGameControllerMapper - fallback to hardcoded mapping data."))
25     Вызывает Instance->Init()
28 Возвращает Instance.ToWeakPtr()
```

<a id="sym-1169986"></a>

## GameControllerMapping::FAndroidGameControllerMapper::Init

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 31 · function

```
bool GameControllerMapping::FAndroidGameControllerMapper::Init()
```

AST · строки 31–429

```
33 Вызывает ButtonMappings.Reset()
34 Вызывает DeviceConfigurationMap.Reset()
35 Вызывает DeviceNames.Reset()
40 Объявляет — KeyCodeToKeyNameMap_SRef CodeToNameMap = MakeShared<KeyCodeToKeyNameMap>();
41 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 0)
42 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_CENTER, 0)
43 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 1)
44 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 2)
45 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 3)
46 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 4)
47 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 5)
48 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 6)
49 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 6)
50 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 17)
51 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 17)
52 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 7)
53 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BACK, 7)
54 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 16)
55 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BACK, 16)
56 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBL, 8)
57 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBR, 9)
58 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 10)
59 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 11)
60 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_UP, 12)
61 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_DOWN, 13)
62 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_LEFT, 14)
63 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_RIGHT, 15)
64 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
67 Записывает в CodeToNameMap значение MakeShared<KeyCodeToKeyNameMap>()
68 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 0)
69 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_CENTER, 0)
70 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 1)
71 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 2)
72 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 3)
73 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 4)
74 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 10)
75 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 5)
76 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 11)
77 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 6)
78 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 6)
79 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 17)
80 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 17)
81 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 7)
82 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BACK, 7)
83 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 16)
84 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BACK, 16)
85 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBL, 8)
86 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBR, 9)
87 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 10)
88 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 11)
89 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_UP, 12)
90 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_DOWN, 13)
91 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_LEFT, 14)
92 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_DPAD_RIGHT, 15)
93 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
96 Записывает в CodeToNameMap значение MakeShared<KeyCodeToKeyNameMap>()
97 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 0)
98 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 1)
99 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_C, 2)
100 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 3)
101 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 4)
102 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Z, 5)
103 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 6)
104 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 17)
105 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 7)
106 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 16)
107 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 8)
108 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 9)
109 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
112 Записывает в CodeToNameMap значение MakeShared<KeyCodeToKeyNameMap>()
113 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 0)
114 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_C, 1)
115 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 2)
116 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 3)
117 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 4)
118 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Z, 5)
119 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 6)
120 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 17)
121 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 7)
122 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_MENU, 16)
123 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 8)
124 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 9)
125 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 10)
126 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 11)
127 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
130 Записывает в CodeToNameMap значение MakeShared<KeyCodeToKeyNameMap>()
131 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 0)
132 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_C, 1)
133 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 2)
134 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 3)
135 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 4)
136 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Z, 5)
137 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 6)
138 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 17)
139 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, 3002, 7)
140 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBL, 7)
141 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBL, 16)
142 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_SELECT, 8)
143 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 9)
144 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 10)
145 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 11)
146 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
149 Записывает в CodeToNameMap значение MakeShared<KeyCodeToKeyNameMap>()
150 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_A, 0)
151 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_B, 1)
152 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_X, 2)
153 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_Y, 3)
154 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L1, 4)
155 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R1, 5)
156 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBL, 8)
157 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_THUMBR, 9)
158 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_L2, 10)
159 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_R2, 11)
160 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, 3002, 7)
161 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, 3002, 16)
162 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 6)
163 Вызывает AppendKeyCodeKeyNameMapping(CodeToNameMap, AKEYCODE_BUTTON_START, 17)
164 Вызывает ButtonMappings.Add(MoveTemp(CodeToNameMap))
169 Объявляет — DeviceConfig_SRef DeviceCfg = MakeShared<DeviceConfig>();
170 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
171 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Default"))
172 Вызывает RegisterDeviceConfig(-1, -1, DeviceCfg)
175 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
176 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
177 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Amazon Fire Game Controller"))
178 Вызывает RegisterDeviceConfig(0x1949, 0x0402, DeviceCfg)
179 Вызывает RegisterDeviceConfig(0x1949, 0x0406, DeviceCfg)
182 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
183 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
184 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Amazon Luna Game Controller"))
185 Вызывает RegisterDeviceConfig(0x1949, 0x0419, DeviceCfg)
188 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
189 Записывает в DeviceCfg->SupportsHat значение false
190 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
191 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Amazon"))
192 Вызывает RegisterDeviceConfig(0x1949, -1, DeviceCfg)
195 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
196 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
197 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("NVIDIA Corporation NVIDIA Controller"))
198 Вызывает RegisterDeviceConfig(0x0955, 0x7214, DeviceCfg)
199 Вызывает RegisterDeviceConfig(0x0955, 0x7210, DeviceCfg)
200 Вызывает RegisterDeviceConfig(0x0955, 0x7203, DeviceCfg)
203 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
204 Записывает в DeviceCfg->SupportsHat значение true
205 Записывает в DeviceCfg->MapL1R1ToTriggers значение true
206 Записывает в DeviceCfg->RightStickZRZ значение false
207 Записывает в DeviceCfg->RightStickRXRY значение true
208 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[1]
209 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Samsung Game Pad EI-GP20"))
210 Вызывает RegisterDeviceConfig(0x04e8, 0xa000, DeviceCfg)
213 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
214 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
215 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Mad Catz C.T.R.L.R"))
216 Вызывает RegisterDeviceConfig(0x0738, 0x5263, DeviceCfg)
217 Вызывает RegisterDeviceConfig(0x0738, 0x5266, DeviceCfg)
220 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
221 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired
222 Записывает в DeviceCfg->SupportsHat значение true
223 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
224 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
225 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Generic X-Box pad"))
227 Вызывает RegisterDeviceConfig(0x045e, 0x0b12, DeviceCfg)
230 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
231 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired_AndroidAPIBefore31
232 Записывает в DeviceCfg->SupportsHat значение true
233 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
234 Записывает в DeviceCfg->RightStickZRZ значение false
235 Записывает в DeviceCfg->RightStickRXRY значение true
236 Записывает в DeviceCfg->MapZRZToTriggers значение true
237 Записывает в DeviceCfg->LTAnalogRangeMinimum значение -1.0f
238 Записывает в DeviceCfg->RTAnalogRangeMinimum значение -1.0f
239 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
240 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Generic X-Box pad"))
241 Вызывает RegisterDeviceConfig(0x045e, 0x0b12, DeviceCfg)
244 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
245 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired
246 Записывает в DeviceCfg->SupportsHat значение true
247 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
248 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
249 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Xbox Wired Controller"))
250 Вызывает RegisterDeviceConfig(0x045e, 0x0202, DeviceCfg)
251 Вызывает RegisterDeviceConfig(0x045e, 0x0285, DeviceCfg)
252 Вызывает RegisterDeviceConfig(0x045e, 0x0287, DeviceCfg)
253 Вызывает RegisterDeviceConfig(0x045e, 0x0288, DeviceCfg)
254 Вызывает RegisterDeviceConfig(0x045e, 0x0289, DeviceCfg)
255 Вызывает RegisterDeviceConfig(0x045e, 0x028e, DeviceCfg)
256 Вызывает RegisterDeviceConfig(0x045e, 0x02d1, DeviceCfg)
257 Вызывает RegisterDeviceConfig(0x045e, 0x02ea, DeviceCfg)
260 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
261 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWireless
262 Записывает в DeviceCfg->SupportsHat значение true
263 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
264 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
265 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Xbox Wireless Controller"))
266 Вызывает RegisterDeviceConfig(0x045e, 0x02e0, DeviceCfg)
267 Вызывает RegisterDeviceConfig(0x045e, 0x02fd, DeviceCfg)
268 Вызывает RegisterDeviceConfig(0x045e, 0x0b13, DeviceCfg)
271 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
272 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWireless_OlderFirmware
273 Записывает в DeviceCfg->SupportsHat значение true
274 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
275 Записывает в DeviceCfg->MapZRZToTriggers значение true
276 Записывает в DeviceCfg->RightStickZRZ значение false
277 Записывает в DeviceCfg->RightStickRXRY значение true
278 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[2]
279 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Xbox Wireless Controller"))
280 Вызывает RegisterDeviceConfig(0x045e, 0x02e0, DeviceCfg)
281 Вызывает RegisterDeviceConfig(0x045e, 0x02fd, DeviceCfg)
282 Вызывает RegisterDeviceConfig(0x045e, 0x0b13, DeviceCfg)
285 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
286 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWireless
287 Записывает в DeviceCfg->SupportsHat значение true
288 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
289 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
290 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Xbox Elite Wireless Controller"))
291 Вызывает RegisterDeviceConfig(0x045e, 0x0b00, DeviceCfg)
292 Вызывает RegisterDeviceConfig(0x045e, 0x0b05, DeviceCfg)
295 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
296 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWireless_OlderFirmware
297 Записывает в DeviceCfg->SupportsHat значение true
298 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
299 Записывает в DeviceCfg->MapZRZToTriggers значение true
300 Записывает в DeviceCfg->RightStickZRZ значение false
301 Записывает в DeviceCfg->RightStickRXRY значение true
302 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[2]
303 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Xbox Elite Wireless Controller"))
304 Вызывает RegisterDeviceConfig(0x045e, 0x0b00, DeviceCfg)
305 Вызывает RegisterDeviceConfig(0x045e, 0x0b05, DeviceCfg)
308 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
309 Записывает в DeviceCfg->SupportsHat значение true
310 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
311 Записывает в DeviceCfg->LTAnalogRangeMinimum значение 0.5f
312 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
313 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("SteelSeries Stratus XL"))
314 Вызывает RegisterDeviceConfig(0x0111, 0x1417, DeviceCfg)
315 Вызывает RegisterDeviceConfig(0x0111, 0x1419, DeviceCfg)
318 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
319 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::PlaystationWireless
320 Записывает в DeviceCfg->SupportsHat значение true
321 Записывает в DeviceCfg->RightStickZRZ значение true
322 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
323 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("PS4 Wireless Controller (v2)"))
324 Вызывает RegisterDeviceConfig(0x054c, 0x09cc, DeviceCfg)
327 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
328 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::PS4Wireless_AndroidAPIBefore10_CPUNotSony
329 Записывает в DeviceCfg->SupportsHat значение true
330 Записывает в DeviceCfg->RightStickZRZ значение true
331 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[3]
332 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("PS4 Wireless Controller (v2)"))
333 Вызывает RegisterDeviceConfig(0x054c, 0x09cc, DeviceCfg)
336 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
337 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::PlaystationWireless
338 Записывает в DeviceCfg->SupportsHat значение true
339 Записывает в DeviceCfg->RightStickZRZ значение true
340 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
341 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("PS4 Wireless Controller"))
342 Вызывает RegisterDeviceConfig(0x054c, 0x05c4, DeviceCfg)
345 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
346 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::PlaystationWireless
347 Записывает в DeviceCfg->SupportsHat значение true
348 Записывает в DeviceCfg->RightStickZRZ значение true
349 Записывает в DeviceCfg->MapRXRYToTriggers значение false
350 Записывает в DeviceCfg->LTAnalogRangeMinimum значение -1.0f
351 Записывает в DeviceCfg->RTAnalogRangeMinimum значение -1.0f
352 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[5]
353 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("PS5 Wireless Controller"))
354 Вызывает RegisterDeviceConfig(0x054c, 0x0ce6, DeviceCfg)
357 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
358 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::PS5Wireless_AndroidAPIBefore31
359 Записывает в DeviceCfg->SupportsHat значение true
360 Записывает в DeviceCfg->RightStickZRZ значение true
361 Записывает в DeviceCfg->MapRXRYToTriggers значение true
362 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[4]
363 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("PS5 Wireless Controller"))
364 Вызывает RegisterDeviceConfig(0x054c, 0x0ce6, DeviceCfg)
367 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
368 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
369 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("glap QXPGP001"))
370 Вызывает RegisterDeviceConfig(0x05ac, 0x056a, DeviceCfg)
373 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
374 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
375 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("STMicroelectronics Lenovo GamePad"))
376 Вызывает RegisterDeviceConfig(0x0483, 0x5750, DeviceCfg)
379 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
380 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired
381 Записывает в DeviceCfg->SupportsHat значение true
382 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
383 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
384 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Razer Kishi V2 Pro XBox360"))
385 Вызывает RegisterDeviceConfig(0x1532, 0x0037, DeviceCfg)
386 Вызывает RegisterDeviceConfig(0x1532, 0x0718, DeviceCfg)
389 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
390 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired_AndroidAPIBefore31
391 Записывает в DeviceCfg->SupportsHat значение true
392 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
393 Записывает в DeviceCfg->RightStickZRZ значение false
394 Записывает в DeviceCfg->RightStickRXRY значение true
395 Записывает в DeviceCfg->MapZRZToTriggers значение true
396 Записывает в DeviceCfg->LTAnalogRangeMinimum значение -1.0f
397 Записывает в DeviceCfg->RTAnalogRangeMinimum значение -1.0f
398 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
399 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Razer Kishi V2 Pro XBox360"))
400 Вызывает RegisterDeviceConfig(0x1532, 0x0037, DeviceCfg)
401 Вызывает RegisterDeviceConfig(0x1532, 0x0718, DeviceCfg)
404 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
405 Записывает в DeviceCfg->ControllerClass значение ControllerClassType::XBoxWired
406 Записывает в DeviceCfg->SupportsHat значение true
407 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
408 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
409 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Razer Kishi V2"))
410 Вызывает RegisterDeviceConfig(0x1532, 0x0712, DeviceCfg)
413 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
414 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
415 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Razer"))
416 Вызывает RegisterDeviceConfig(0x1532, -1, DeviceCfg)
419 Записывает в DeviceCfg значение MakeShared<DeviceConfig>()
420 Записывает в DeviceCfg->TriggersUseThresholdForClick значение true
421 Записывает в DeviceCfg->ButtonMapping значение ButtonMappings[0]
422 Записывает в DeviceCfg->DeviceNameIndex значение DeviceNames.Add(TEXT("Luna"))
423 Вызывает RegisterDeviceConfig(0x0171, 0x0419, DeviceCfg)
425 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidGameControllerMapper::Init - Layouts: %d, DeviceConfig: %d, SpecialConfig: %d, DeviceNames: %d"), ButtonMappings.Num(), DeviceConfigurationMap.Num(), DeviceConfigurationMap_Special.Num(), DeviceNames.Num())
428 Возвращает true
```

<a id="sym-1169987"></a>

## GameControllerMapping::FAndroidGameControllerMapper::InitByDataFile

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 431 · function

```
bool GameControllerMapping::FAndroidGameControllerMapper::InitByDataFile()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–434

```
433 Возвращает false
```

<a id="sym-1169988"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 436 · function

```
const DeviceConfig_WPtr GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig(int32 VendorId,int32 ProductId,const FName DeviceName)
```

AST с фрагментами · строки 436–480

```
438 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidGameControllerMapper::GetDeviceConfig - Vendor: 0x%08x, Product: 0x%08x, Name: %s"), VendorId, ProductId, *(DeviceName.ToString()))
440 Ветка препроцессора — #if USE_ANDROID_JNI
441   Если (VendorId == 0x054c && ProductId == 0x09cc && FAndroidMisc::GetCPUVendor() != TEXT("Sony") && FAndroidMisc::GetAndroidBuildVersion() < 10)
443     Объявляет — const DeviceConfig_SRef* Config = DeviceConfigurationMap_Special.Find(PackDeviceKey(VendorId, ProductId));
444     Если (Config != nullptr)
446       Вызывает check((*Config)->ControllerClass == ControllerClassType::PS4Wireless_AndroidAPIBefore10_CPUNotSony)
447       Возвращает Config->ToWeakPtr()
450   Иначе
450     Если (VendorId == 0x054c && ProductId == 0x0ce6 && FAndroidMisc::GetAndroidBuildVersion() < 31)
452       Объявляет — const DeviceConfig_SRef* Config = DeviceConfigurationMap_Special.Find(PackDeviceKey(VendorId, ProductId));
453       Если (Config != nullptr)
455         Вызывает check((*Config)->ControllerClass == ControllerClassType::PS5Wireless_AndroidAPIBefore31)
456         Возвращает Config->ToWeakPtr()
459   Фрагмент с неоднозначным синтаксисом — else
462 Объявляет — const DeviceConfig_SRef* Config = DeviceConfigurationMap.Find(PackDeviceKey(VendorId, ProductId));
463 Если (Config != nullptr)
465   Возвращает Config->ToWeakPtr()
470 Объявляет — DeviceConfig_SPtr ConfigFoundByName = GetDeviceConfig(DeviceName);
471 Если (ConfigFoundByName != nullptr)
473   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Warning: FAndroidGameControllerMapper::GetDeviceConfig - Returns the mapping found by name."))
474   Возвращает ConfigFoundByName.ToWeakPtr()
477 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Warning: FAndroidGameControllerMapper::GetDeviceConfig - Returns default mapping."))
479 Возвращает DeviceConfigurationMap[PackDeviceKey(-1, -1)].ToWeakPtr()
```

<a id="sym-1169989"></a>

## GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 482 · function

```
const DeviceConfig_SPtr GameControllerMapping::FAndroidGameControllerMapper::GetDeviceConfig(const FName InDeviceName)
```

AST с фрагментами · строки 482–526

```
484 Объявляет — FString DeviceName = InDeviceName.ToString();
486 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidGameControllerMapper::GetDeviceConfig - Fall back to query by name, Name: %s"), *DeviceName)
488 Объявляет — int32 NameIndexFound = -1;
489 Цикл — for (int i = 0; i < DeviceNames.Num(); ++i)
491   Объявляет — FString NameInStock = DeviceNames[i].ToString();
492   Если (DeviceName.StartsWith(*NameInStock))
494     Записывает в NameIndexFound значение i
495     Выходит из ближайшего цикла или switch — break;
499 Если (NameIndexFound < 0)
501   Возвращает nullptr
504 Объявляет — TMap<uint64, DeviceConfig_SRef>& ConfigMap_Ref = DeviceConfigurationMap;
505 Фрагмент с неоднозначным синтаксисом — if (GAndroidOldXBoxWirelessFirmware
506 Ветка препроцессора — #if USE_ANDROID_JNI
507   Фрагмент с неоднозначным синтаксисом — || (FAndroidMisc::GetCPUVendor() != TEXT("Sony") && FAndroidMisc::GetAndroidBuildVersion() < 10) || (FAndroidMisc::GetAndroidBuildVersion() < 31) #endif )
512   Записывает в ConfigMap_Ref значение DeviceConfigurationMap_Special
515   Объявляет — uint64 ConfigKey = 0;
516   Перебор — for (const TPair<uint64, DeviceConfig_SRef>& Config_KV : ConfigMap_Ref)
518     Если (Config_KV.Value.Get().DeviceNameIndex == NameIndexFound)
520       Записывает в ConfigKey значение Config_KV.Key
521       Выходит из ближайшего цикла или switch — break;
525   Возвращает ConfigKey == 0 ? nullptr : ConfigMap_Ref[ConfigKey].ToSharedPtr()
```

<a id="sym-1169990"></a>

## GameControllerMapping::FAndroidGameControllerMapper::RegisterDeviceConfig

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 528 · function

```
void GameControllerMapping::FAndroidGameControllerMapper::RegisterDeviceConfig(int32 VendorId,int32 ProductId,DeviceConfig_SRef & DeviceCfg)
```

AST · строки 528–541

```
530 Объявляет — int64 DeviceKey = PackDeviceKey(VendorId, ProductId);
532 Объявляет — TMap<uint64, DeviceConfig_SRef>& ConfigMap_Ref = DeviceCfg->ControllerClass < ControllerClassType::XBoxWired_AndroidAPIBefore31 ? DeviceConfigurationMap : DeviceConfigurationMap_Special;
535 Если (ConfigMap_Ref.Contains(DeviceKey))
537   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Warning: FAndroidGameControllerMapper::RegisterDeviceConfig - Existed device config will be replaced. Vendor: 0x%08x, Product: 0x%08x"), VendorId, ProductId)
540 Вызывает ConfigMap_Ref.Add(DeviceKey, DeviceCfg)
```

<a id="sym-1169991"></a>

## GameControllerMapping::FAndroidGameControllerMapper::AppendKeyCodeKeyNameMapping

Source/Runtime/ApplicationCore/Private/Android/AndroidGameControllerMapper.cpp, строка 543 · function

```
void GameControllerMapping::FAndroidGameControllerMapper::AppendKeyCodeKeyNameMapping(KeyCodeToKeyNameMap_SRef & TargetContainer,int32 KeyCode,int32 KeyNameIndex)
```

AST · строки 543–554

```
545 Объявляет — TArray<int32>* TargetIndexArray = TargetContainer->Find(KeyCode);
546 Если (TargetIndexArray == nullptr)
548   Вызывает (*TargetContainer).Add(KeyCode, { KeyNameIndex })
550 Иначе
552   Вызывает TargetIndexArray->Add(KeyNameIndex)
```

<a id="sym-1169992"></a>

## AndroidThunkCpp_InitGameControllerManager

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 102 · function

```
bool AndroidThunkCpp_InitGameControllerManager()
```

AST · строки 102–118

```
104 Объявляет — using namespace UE::Jni;
106 Объявляет — bool bGCMCreated = FGameActivity::createGameControllerManager(FGameActivity::Get());
107 Если (bGCMCreated)
109   Объявляет — FScopedJavaObject<FGameControllerManager*> GameControllerManagerObj = FGameActivity::gameControllerManager.Get(FGameActivity::Get());
110   Если (GameControllerManagerObj)
112     Вызывает FGameControllerManager::scanDevices(*GameControllerManagerObj)
113     Возвращает true
117 Возвращает false
```

<a id="sym-1169993"></a>

## UE::Jni::FGameControllerManager::nativeOnInputDeviceStateEvent

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 120 · function

```
void JNICALL UE::Jni::FGameControllerManager::nativeOnInputDeviceStateEvent(JNIEnv * env,jobject thiz,jint device_id,jint state,jint type)
```

Границы Ctags · строки 120–125

```
122 Объявляет — InputDeviceStateEvent StateEvent = static_cast<InputDeviceStateEvent>(state);
123 Объявляет — InputDeviceType DeviceType = static_cast<InputDeviceType>(type);
124 Вызывает FAndroidInputInterface::HandleInputDeviceStateEvent(device_id, StateEvent, DeviceType)
```

<a id="sym-1169994"></a>

## FAndroidGamepadDeviceMapping::Init

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 127 · function

```
void FAndroidGamepadDeviceMapping::Init(const int32 InVendorId,const int32 InProductId,const FName DeviceName)
```

AST · строки 127–135

```
129 Объявляет — TSharedPtr<FAndroidGameControllerMapper> ControllerMapper = FAndroidGameControllerMapper::GetInstance().Pin();
130 Вызывает check(ControllerMapper.IsValid())
132 Записывает в DeviceConfig значение ControllerMapper->GetDeviceConfig(InVendorId, InProductId, DeviceName)
134 Вызывает ResetRuntimeData()
```

<a id="sym-1169995"></a>

## FAndroidInputInterface::Create

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 137 · function

```
TSharedRef<FAndroidInputInterface> FAndroidInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,const TSharedPtr<ICursor> & InCursor)
```

AST · строки 137–140

```
139 Возвращает MakeShareable(new FAndroidInputInterface(InMessageHandler, InCursor))
```

<a id="sym-1169996"></a>

## FAndroidInputInterface::~FAndroidInputInterface

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 142 · function

```
FAndroidInputInterface::~FAndroidInputInterface()
```

AST · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-1169997"></a>

## FAndroidInputInterface::FAndroidInputInterface

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 152 · function

```
FAndroidInputInterface::FAndroidInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,const TSharedPtr<ICursor> & InCursor)
```

AST · строки 152–215

```
153 Инициализирует — : MessageHandler( InMessageHandler ) , Cursor(InCursor)
156 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bAllowControllers"), bAllowControllers, GEngineIni)
157 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bBlockAndroidKeysOnControllers"), bBlockAndroidKeysOnControllers, GEngineIni)
158 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bControllersBlockDeviceFeedback"), bControllersBlockDeviceFeedback, GEngineIni)
160 Записывает в ButtonMapping[0] значение FGamepadKeyNames::FaceButtonBottom
161 Записывает в ButtonMapping[1] значение FGamepadKeyNames::FaceButtonRight
162 Записывает в ButtonMapping[2] значение FGamepadKeyNames::FaceButtonLeft
163 Записывает в ButtonMapping[3] значение FGamepadKeyNames::FaceButtonTop
164 Записывает в ButtonMapping[4] значение FGamepadKeyNames::LeftShoulder
165 Записывает в ButtonMapping[5] значение FGamepadKeyNames::RightShoulder
166 Записывает в ButtonMapping[6] значение FGamepadKeyNames::SpecialRight
167 Записывает в ButtonMapping[7] значение FGamepadKeyNames::SpecialLeft
168 Записывает в ButtonMapping[8] значение FGamepadKeyNames::LeftThumb
169 Записывает в ButtonMapping[9] значение FGamepadKeyNames::RightThumb
170 Записывает в ButtonMapping[10] значение FGamepadKeyNames::LeftTriggerThreshold
171 Записывает в ButtonMapping[11] значение FGamepadKeyNames::RightTriggerThreshold
172 Записывает в ButtonMapping[12] значение FGamepadKeyNames::DPadUp
173 Записывает в ButtonMapping[13] значение FGamepadKeyNames::DPadDown
174 Записывает в ButtonMapping[14] значение FGamepadKeyNames::DPadLeft
175 Записывает в ButtonMapping[15] значение FGamepadKeyNames::DPadRight
176 Записывает в ButtonMapping[16] значение AndroidKeyNames::Android_Back
177 Записывает в ButtonMapping[17] значение AndroidKeyNames::Android_Menu
180 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 0] значение FGamepadKeyNames::LeftStickLeft
181 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 1] значение FGamepadKeyNames::LeftStickRight
182 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 2] значение FGamepadKeyNames::LeftStickUp
183 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 3] значение FGamepadKeyNames::LeftStickDown
184 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 4] значение FGamepadKeyNames::RightStickLeft
185 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 5] значение FGamepadKeyNames::RightStickRight
186 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 6] значение FGamepadKeyNames::RightStickUp
187 Записывает в ButtonMapping[MAX_NUM_PHYSICAL_CONTROLLER_BUTTONS + 7] значение FGamepadKeyNames::RightStickDown
189 Записывает в InitialButtonRepeatDelay значение 0.2f
190 Записывает в ButtonRepeatDelay значение 0.1f
192 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("InitialButtonRepeatDelay"), InitialButtonRepeatDelay, GInputIni)
193 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("ButtonRepeatDelay"), ButtonRepeatDelay, GInputIni)
195 Записывает в CurrentVibeIntensity значение 0
196 Вызывает FMemory::Memset(VibeValues, 0)
198 Вызывает InputDeviceInfoMap.Empty()
199 Вызывает GameControllerDataMap.Empty()
200 Вызывает GameControllerIdMapping.Empty()
202 Записывает в InputClassName_DefaultMobileTouch значение TEXT("DefaultMobileTouch")
203 Записывает в InputClassName_DefaultGamepad значение TEXT("DefaultGamepad")
204 Записывает в HardwareDeviceIdentifier_DefaultMobileTouch значение TEXT("MobileTouch")
205 Записывает в HardwareDeviceIdentifier_DefaultGamepad значение TEXT("Gamepad")
207 Если (AndroidEnableInputDeviceListener)
209   Объявляет — extern bool AndroidThunkCpp_InitGameControllerManager();
210   Если (!AndroidThunkCpp_InitGameControllerManager())
212     Вызывает UE_LOGF(LogAndroid, Error, "GameControllerManager initialization failed!")
```

<a id="sym-1169998"></a>

## FAndroidInputInterface::ResetGamepadAssignments

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 218 · function

```
void FAndroidInputInterface::ResetGamepadAssignments()
```

AST · строки 218–238

```
220 Объявляет — TArray<int32> GameControllerToRemove;
221 Перебор — for (const TPair<int32, FAndroidInputDeviceInfo>& KVPair : InputDeviceInfoMap)
223   Объявляет — const FAndroidInputDeviceInfo& DeviceInfo = KVPair.Value;
224   Если (DeviceInfo.DeviceType == InputDeviceType::GameController)
226     Если ((DeviceInfo.DeviceState == MappingState::Valid))
228       Вызывает MapControllerToPlayer(DeviceInfo.Descriptor, EInputDeviceConnectionState::Disconnected)
230     Вызывает GameControllerToRemove.Push(KVPair.Key)
234 Перебор — for (int32 DeviceId : GameControllerToRemove)
236   Вызывает InputDeviceInfoMap.Remove(DeviceId)
```

<a id="sym-1169999"></a>

## FAndroidInputInterface::ResetGamepadAssignmentToController

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 240 · function

```
void FAndroidInputInterface::ResetGamepadAssignmentToController(int32 ControllerId)
```

AST · строки 240–252

```
242 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
243 Если (GetInputDeviceByControllerId(ControllerId, &DeviceInfo))
245   Если (DeviceInfo->DeviceState == MappingState::Valid)
247     Вызывает MapControllerToPlayer(DeviceInfo->Descriptor, EInputDeviceConnectionState::Disconnected)
250   Вызывает InputDeviceInfoMap.Remove(DeviceInfo->DeviceId)
```

<a id="sym-1170000"></a>

## FAndroidInputInterface::IsControllerAssignedToGamepad

Source/Runtime/ApplicationCore/Private/Android/AndroidInputInterface.cpp, строка 254 · function

```
bool FAndroidInputInterface::IsControllerAssignedToGamepad(int32 ControllerId)
```

AST · строки 254–263

```
256 Объявляет — FAndroidInputDeviceInfo* DeviceInfo = nullptr;
257 Если (GetInputDeviceByControllerId(ControllerId, &DeviceInfo))
259   Объявляет — MappingState PotentState = AndroidEnableInputDeviceListener ? MappingState::ToValidate : MappingState::Valid;
260   Возвращает (DeviceInfo->DeviceState >= PotentState)
262 Возвращает false
```

