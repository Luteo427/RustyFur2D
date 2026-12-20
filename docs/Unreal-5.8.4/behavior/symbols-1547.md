# Записи 1546001–1547000

[По модулям](README.md) · [Предыдущий том](symbols-1546.md) · [Следующий том](symbols-1548.md)

<a id="sym-1546001"></a>

## FAllocatedVirtualTexture::~FAllocatedVirtualTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 131 · function

```
FAllocatedVirtualTexture::~FAllocatedVirtualTexture()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1546002"></a>

## FAllocatedVirtualTexture::AssignVirtualAddress

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 135 · function

```
void FAllocatedVirtualTexture::AssignVirtualAddress(uint32 vAddress)
```

AST · строки 135–142

```
137 Вызывает checkf(VirtualAddress == ~0u, TEXT("Trying to assign vAddress to AllocatedVT, already assigned"))
138 Вызывает check(vAddress != ~0u)
139 Записывает в VirtualAddress значение vAddress
140 Записывает в VirtualPageX значение FMath::ReverseMortonCode2(vAddress)
141 Записывает в VirtualPageY значение FMath::ReverseMortonCode2(vAddress >> 1)
```

<a id="sym-1546003"></a>

## FAllocatedVirtualTexture::Destroy

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 144 · function

```
void FAllocatedVirtualTexture::Destroy(FVirtualTextureSystem * System)
```

AST · строки 144–216

```
146 Вызывает check(NumRefs == 0)
149 Вызывает LockOrUnlockTiles(System, false)
153 Объявляет — const uint32 WidthInTiles = GetWidthInTiles();
154 Объявляет — const uint32 HeightInTiles = GetHeightInTiles();
156 Объявляет — TArray<FVirtualTexturePhysicalSpace*> UniquePhysicalSpaces;
157 Цикл — for (int32 PageTableIndex = 0u; PageTableIndex < UniquePageTableLayers.Num(); ++PageTableIndex)
159   Если (UniquePageTableLayers[PageTableIndex].PhysicalSpace)
161     Вызывает UniquePhysicalSpaces.Add(UniquePageTableLayers[PageTableIndex].PhysicalSpace)
165 Перебор — for (FVirtualTexturePhysicalSpace* PhysicalSpace : UniquePhysicalSpaces)
167   Вызывает PhysicalSpace->GetPagePool().UnmapAllPagesForSpace(System, Space->GetID(), VirtualAddress, WidthInTiles, HeightInTiles, MaxLevel)
170 Цикл — for (int32 PageTableIndex = 0u; PageTableIndex < UniquePageTableLayers.Num(); ++PageTableIndex)
172   Если (UniquePageTableLayers[PageTableIndex].PhysicalSpace)
174     Если (UniquePageTableLayers[PageTableIndex].PhysicalSpace->ReleaseResourceRef() == 0)
178       Вызывает check(UniquePageTableLayers[PageTableIndex].PhysicalSpace->GetPagePool().GetNumMappedPages() == 0)
179       Вызывает UniquePageTableLayers[PageTableIndex].PhysicalSpace->GetPagePool().EvictAllPages(System)
180       Вызывает UniquePageTableLayers[PageTableIndex].PhysicalSpace->ReleaseResource()
182     Вызывает UniquePageTableLayers[PageTableIndex].PhysicalSpace.SafeRelease()
186 Ветка препроцессора — #if DO_CHECK
187   Цикл — for (uint32 LayerIndex = 0; LayerIndex < Space->GetNumPageTableLayers(); ++LayerIndex)
189     Объявляет — const FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(LayerIndex);
191     Объявляет — TArray<FMappedTexturePage> MappedPages;
192     Вызывает PageMap.GetMappedPagesInRange(VirtualAddress, WidthInTiles, HeightInTiles, MappedPages)
193     Если (MappedPages.Num() > 0)
195       Объявляет — TStringBuilder<2048> Message;
196       Вызывает Message.Appendf(TEXT("Mapped pages remain after releasing AllocatedVT - vAddress: %d, Size: %d x %d, PhysicalSpaces: ["), VirtualAddress, WidthInTiles, HeightInTiles)
197       Перебор — for (FVirtualTexturePhysicalSpace* PhysicalSpace : UniquePhysicalSpaces)
199         Вызывает Message.Appendf(TEXT("%d "), PhysicalSpace->GetID())
201       Вызывает Message.Appendf(TEXT("], MappedPages: ["))
203       Перебор — for (const FMappedTexturePage& MappedPage : MappedPages)
205         Вызывает Message.Appendf(TEXT("(vAddress: %d, PhysicalSpace: %d) "), MappedPage.Page.vAddress, MappedPage.PhysicalSpaceID)
207       Вызывает Message.Appendf(TEXT("]"))
208       Вызывает UE_LOGF(LogVirtualTexturing, Warning, "%ls", Message.ToString())
214 Вызывает Space->FreeVirtualTexture(this)
215 Вызывает System->ReleaseSpace(Space)
```

<a id="sym-1546004"></a>

## FAllocatedVirtualTexture::LockOrUnlockTiles

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 218 · function

```
void FAllocatedVirtualTexture::LockOrUnlockTiles(FVirtualTextureSystem * InSystem,bool bLock) const
```

AST · строки 218–273

```
223 Цикл — for (int32 ProducerIndex = 0u; ProducerIndex < UniqueProducers.Num(); ++ProducerIndex)
225   Объявляет — FVirtualTextureProducerHandle ProducerHandle = UniqueProducers[ProducerIndex].Handle;
226   Объявляет — FVirtualTextureProducer* Producer = InSystem->FindProducer(ProducerHandle);
227   Если (Producer && Producer->GetDescription().bPersistentHighestMip)
229     Объявляет — const uint32 MipBias = UniqueProducers[ProducerIndex].MipBias;
232     Объявляет — const uint32 AdjustedMaxLevel = MaxLevel + Description.AllocatedAdaptiveBias;
233     Вызывает check(MipBias <= AdjustedMaxLevel)
235     Объявляет — const uint32 Local_vLevel = AdjustedMaxLevel - MipBias;
236     Вызывает checkf(Local_vLevel <= Producer->GetMaxLevel(), TEXT("Invalid Local_vLevel %d for VT producer %s, Producer MaxLevel %d, MipBias %d, AllocatedVT AdjustedMaxLevel %d"), Local_vLevel, *Producer->GetName().ToString(), Producer->GetMaxLevel(), MipBias, AdjustedMaxLevel)
243     Объявляет — const uint32 MipScaleFactor = (1u << Local_vLevel);
244     Объявляет — const uint32 RootWidthInTiles = FMath::DivideAndRoundUp(Producer->GetWidthInTiles(), MipScaleFactor);
245     Объявляет — const uint32 RootHeightInTiles = FMath::DivideAndRoundUp(Producer->GetHeightInTiles(), MipScaleFactor);
247     Цикл — for (uint32 TileY = 0u; TileY < RootHeightInTiles; ++TileY)
249       Цикл — for (uint32 TileX = 0u; TileX < RootWidthInTiles; ++TileX)
251         Объявляет — const uint32 Local_vAddress = FMath::MortonCode2(TileX) | (FMath::MortonCode2(TileY) << 1);
252         Объявляет — FVirtualTextureLocalTile Tile(ProducerHandle, Local_vAddress, Local_vLevel);
254         Объявляет — const uint32 LocalMipBias = Producer->GetVirtualTexture()->GetLocalMipBias(Local_vLevel, Local_vAddress);
255         Если (LocalMipBias > 0u)
257           Обновляет Tile.Local_vAddress операцией >>= с (LocalMipBias * Description.Dimensions)
258           Обновляет Tile.Local_vLevel операцией += с LocalMipBias
261         Если (bLock)
263           Вызывает InSystem->LockTile(Tile)
265         Иначе
267           Вызывает InSystem->UnlockTile(Tile, Producer)
```

<a id="sym-1546005"></a>

## FAllocatedVirtualTexture::TryMapLockedTiles

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 275 · function

```
bool FAllocatedVirtualTexture::TryMapLockedTiles(FVirtualTextureSystem * InSystem) const
```

AST · строки 275–338

```
277 Объявляет — bool bHasMissingTiles = false;
278 Цикл — for (int32 PageTableLayerIndex = 0u; PageTableLayerIndex < UniquePageTableLayers.Num(); ++PageTableLayerIndex)
280   Объявляет — const FPageTableLayerDesc& PageTableLayer = UniquePageTableLayers[PageTableLayerIndex];
281   Объявляет — const FProducerDesc& UniqueProducer = UniqueProducers[PageTableLayer.UniqueProducerIndex];
282   Объявляет — const FVirtualTextureProducer* Producer = InSystem->FindProducer(UniqueProducer.Handle);
283   Если (!Producer)
285     Переходит к следующей итерации — continue;
289   Объявляет — const uint32 AdjustedMaxLevel = MaxLevel + Description.AllocatedAdaptiveBias;
290   Объявляет — const uint32 WidthInTiles = Producer->GetWidthInTiles();
291   Объявляет — const uint32 HeightInTiles = Producer->GetHeightInTiles();
292   Объявляет — const uint32 Local_vLevel = FMath::Min(Producer->GetMaxLevel(), AdjustedMaxLevel - UniqueProducer.MipBias);
293   Объявляет — const uint32 MipScaleFactor = (1u << Local_vLevel);
294   Объявляет — const uint32 RootWidthInTiles = FMath::DivideAndRoundUp(WidthInTiles, MipScaleFactor);
295   Объявляет — const uint32 RootHeightInTiles = FMath::DivideAndRoundUp(HeightInTiles, MipScaleFactor);
297   Объявляет — FTexturePagePool& PagePool = PageTableLayer.PhysicalSpace->GetPagePool();
298   Объявляет — FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(PageTableLayerIndex);
300   Объявляет — uint32 NumNonResidentPages = 0u;
301   Цикл — for (uint32 TileY = 0u; TileY < RootHeightInTiles; ++TileY)
303     Цикл — for (uint32 TileX = 0u; TileX < RootWidthInTiles; ++TileX)
305       Объявляет — const uint32 vAddress = FMath::MortonCode2(VirtualPageX + (TileX << MaxLevel)) | (FMath::MortonCode2(VirtualPageY + (TileY << MaxLevel)) << 1);
306       Объявляет — uint32 pAddress = PageMap.FindPageAddress(MaxLevel, vAddress);
307       Если (pAddress == ~0u)
309         Объявляет — uint32 Local_vAddress = FMath::MortonCode2(TileX) | (FMath::MortonCode2(TileY) << 1);
311         Объявляет — const uint32 LocalMipBias = Producer->GetVirtualTexture()->GetLocalMipBias(Local_vLevel, Local_vAddress);
312         Обновляет Local_vAddress операцией >>= с (LocalMipBias * Description.Dimensions)
314         Записывает в pAddress значение PagePool.FindPageAddress(UniqueProducer.Handle, PageTableLayer.ProducerPhysicalGroupIndex, Local_vAddress, Local_vLevel + LocalMipBias)
315         Если (pAddress != ~0u)
317           Вызывает PagePool.MapPage(Space, PageTableLayer.PhysicalSpace, PageTableLayerIndex, MaxLevel, MaxLevel, vAddress, AdjustedMaxLevel + LocalMipBias, pAddress)
319         Иначе
321           Записывает в bHasMissingTiles значение true
323           Вызывает PageMap.InvalidateUnmappedRootPage(Space, PageTableLayer.PhysicalSpace, PageTableLayerIndex, MaxLevel, MaxLevel, vAddress, AdjustedMaxLevel + LocalMipBias)
332 Если (bHasMissingTiles && InSystem->GetFrame() > FrameAllocated + 30u)
334   Вызывает UE_LOGF(LogVirtualTexturing, Verbose, "Failed to map lowest resolution mip for AllocatedVT %ls (%d frames)", *Description.Name.ToString(), InSystem->GetFrame() - FrameAllocated)
337 Возвращает !bHasMissingTiles
```

<a id="sym-1546006"></a>

## FAllocatedVirtualTexture::CalculatePersistentHash

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 340 · function

```
uint32 FAllocatedVirtualTexture::CalculatePersistentHash(FAllocatedVTDescription const & InDesc,FVirtualTextureProducer * const * InProducers) const
```

AST · строки 340–362

```
342 Объявляет — uint32 Hash = 0;
344 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < InDesc.NumTextureLayers; ++LayerIndex)
346   Объявляет — FVirtualTextureProducer const* Producer = InProducers[LayerIndex];
347   Если (Producer != nullptr)
349     Записывает в Hash значение HashCombine(Hash, LayerIndex)
350     Записывает в Hash значение HashCombine(Hash, Producer->GetDescription().FullNameHash)
354 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.TileSize))
355 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.TileBorderSize))
356 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.Dimensions))
357 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.NumTextureLayers))
358 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.AllocatedAdaptiveBias))
359 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InDesc.PackedFlags))
361 Возвращает Hash
```

<a id="sym-1546007"></a>

## FAllocatedVirtualTexture::AddUniqueProducer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 364 · function

```
uint32 FAllocatedVirtualTexture::AddUniqueProducer(FVirtualTextureProducerHandle const & InHandle,const FVirtualTextureProducer * InProducer)
```

AST · строки 364–404

```
366 Цикл — for (int32 Index = 0u; Index < UniqueProducers.Num(); ++Index)
368   Если (UniqueProducers[Index].Handle == InHandle)
370     Возвращает Index
373 Объявляет — const uint32 Index = UniqueProducers.AddDefaulted();
374 Вызывает check(Index < VIRTUALTEXTURE_SPACE_MAXLAYERS)
376 Объявляет — uint32 MipBias = 0u;
377 Если (InProducer)
379   Объявляет — const FVTProducerDescription& ProducerDesc = InProducer->GetDescription();
381   Вызывает check(ProducerDesc.Dimensions == Description.Dimensions)
382   Вызывает check(ProducerDesc.TileSize == Description.TileSize)
383   Вызывает check(ProducerDesc.TileBorderSize == Description.TileBorderSize)
385   Объявляет — const uint32 MipBiasX = FMath::CeilLogTwo(BlockWidthInTiles / ProducerDesc.BlockWidthInTiles);
386   Объявляет — const uint32 MipBiasY = FMath::CeilLogTwo(BlockHeightInTiles / ProducerDesc.BlockHeightInTiles);
387   Вызывает check(ProducerDesc.BlockWidthInTiles << MipBiasX == BlockWidthInTiles)
388   Вызывает check(ProducerDesc.BlockHeightInTiles << MipBiasY == BlockHeightInTiles)
395   Записывает в MipBias значение FMath::Min(MipBiasX, MipBiasY)
397   Записывает в MaxLevel значение FMath::Max<uint32>(MaxLevel, ProducerDesc.MaxLevel + MipBias)
400 Записывает в UniqueProducers[Index].Handle значение InHandle
401 Записывает в UniqueProducers[Index].MipBias значение MipBias
403 Возвращает Index
```

<a id="sym-1546008"></a>

## FAllocatedVirtualTexture::AddUniquePhysicalSpace

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 406 · function

```
uint32 FAllocatedVirtualTexture::AddUniquePhysicalSpace(FRHICommandListBase & InRHICmdList,FVirtualTexturePhysicalSpace * InPhysicalSpace,uint32 InUniqueProducerIndex,uint32 InProducerPhysicalSpaceIndex)
```

AST · строки 406–435

```
408 Если (Description.bShareDuplicateLayers)
410   Цикл — for (int32 Index = 0u; Index < UniquePageTableLayers.Num(); ++Index)
412     Если (UniquePageTableLayers[Index].PhysicalSpace == InPhysicalSpace && UniquePageTableLayers[Index].UniqueProducerIndex == InUniqueProducerIndex && UniquePageTableLayers[Index].ProducerPhysicalGroupIndex == InProducerPhysicalSpaceIndex)
416       Возвращает Index
420 Объявляет — const uint32 Index = UniquePageTableLayers.AddDefaulted();
421 Вызывает check(Index < VIRTUALTEXTURE_SPACE_MAXLAYERS)
423 Записывает в UniquePageTableLayers[Index].PhysicalSpace значение InPhysicalSpace
424 Записывает в UniquePageTableLayers[Index].UniqueProducerIndex значение InUniqueProducerIndex
425 Записывает в UniquePageTableLayers[Index].ProducerPhysicalGroupIndex значение InProducerPhysicalSpaceIndex
426 Записывает в UniquePageTableLayers[Index].ProducerTextureLayerMask значение 0
427 Записывает в UniquePageTableLayers[Index].TextureLayerCount значение 0
429 Если (InPhysicalSpace && InPhysicalSpace->AddResourceRef() == 1)
431   Вызывает InPhysicalSpace->InitResource(InRHICmdList)
434 Возвращает Index
```

<a id="sym-1546009"></a>

## FAllocatedVirtualTexture::GetNumPageTableTextures

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 437 · function

```
uint32 FAllocatedVirtualTexture::GetNumPageTableTextures() const
```

Возвращает результат Space->GetNumPageTableTextures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает Space->GetNumPageTableTextures()
```

<a id="sym-1546010"></a>

## FAllocatedVirtualTexture::GetPageTableTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 442 · function

```
FRHITexture * FAllocatedVirtualTexture::GetPageTableTexture(uint32 InPageTableIndex) const
```

Возвращает результат Space->GetPageTableTexture с аргументами InPageTableIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает Space->GetPageTableTexture(InPageTableIndex)
```

<a id="sym-1546011"></a>

## FAllocatedVirtualTexture::GetPageTableIndirectionTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 447 · function

```
FRHITexture * FAllocatedVirtualTexture::GetPageTableIndirectionTexture() const
```

Возвращает результат Space->GetPageTableIndirectionTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает Space->GetPageTableIndirectionTexture()
```

<a id="sym-1546012"></a>

## FAllocatedVirtualTexture::GetPhysicalTextureSize

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 452 · function

```
uint32 FAllocatedVirtualTexture::GetPhysicalTextureSize(uint32 InLayerIndex) const
```

AST · строки 452–460

```
454 Если (InLayerIndex < Description.NumTextureLayers)
456   Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = UniquePageTableLayers[TextureLayers[InLayerIndex].UniquePageTableLayerIndex].PhysicalSpace;
457   Возвращает PhysicalSpace ? PhysicalSpace->GetTextureSize() : 0u
459 Возвращает 0u
```

<a id="sym-1546013"></a>

## FAllocatedVirtualTexture::GetPhysicalTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 462 · function

```
FRHITexture * FAllocatedVirtualTexture::GetPhysicalTexture(uint32 InLayerIndex) const
```

AST · строки 462–476

```
464 Если (InLayerIndex < Description.NumTextureLayers)
466   Если (const FVirtualTexturePhysicalSpace* PhysicalSpace = UniquePageTableLayers[TextureLayers[InLayerIndex].UniquePageTableLayerIndex].PhysicalSpace)
468     Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = PhysicalSpace->GetPhysicalTexture(TextureLayers[InLayerIndex].PhysicalTextureIndex);
469     Если (PooledRenderTarget.IsValid())
471       Возвращает PooledRenderTarget->GetRHI()
475 Возвращает nullptr
```

<a id="sym-1546014"></a>

## FAllocatedVirtualTexture::GetPhysicalTextureSRV

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 478 · function

```
FRHIShaderResourceView * FAllocatedVirtualTexture::GetPhysicalTextureSRV(uint32 InLayerIndex,bool bSRGB) const
```

AST · строки 478–486

```
480 Если (InLayerIndex < Description.NumTextureLayers)
482   Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = UniquePageTableLayers[TextureLayers[InLayerIndex].UniquePageTableLayerIndex].PhysicalSpace;
483   Возвращает PhysicalSpace ? PhysicalSpace->GetPhysicalTextureSRV(TextureLayers[InLayerIndex].PhysicalTextureIndex, bSRGB) : nullptr
485 Возвращает nullptr
```

<a id="sym-1546015"></a>

## FAllocatedVirtualTexture::GetResidencyMipMapBiasGroup

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 488 · function

```
uint32 FAllocatedVirtualTexture::GetResidencyMipMapBiasGroup() const
```

AST · строки 488–495

```
493 Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = GetPhysicalSpaceForPageTableLayer(0);
494 Возвращает PhysicalSpace != nullptr ? PhysicalSpace->GetDescriptionExt().ResidencyMipMapBiasGroup : 0
```

<a id="sym-1546016"></a>

## BitcastFloatToUInt32

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 497 · function

```
uint32 BitcastFloatToUInt32(float v)
```

AST · строки 497–505

```
499 Объявляет — const union { float FloatValue; uint32 UIntValue; } u = { v };
504 Возвращает u.UIntValue
```

<a id="sym-1546017"></a>

## FAllocatedVirtualTexture::GetPackedPageTableUniform

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 507 · function

```
void FAllocatedVirtualTexture::GetPackedPageTableUniform(FUintVector4 * OutUniform) const
```

AST · строки 507–552

```
511 Если (UNLIKELY(SpaceID >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES))
513   Записывает в OutUniform[0] значение OutUniform[1] = FUintVector4(0, 0, 0, 0)
514   Завершает вызов без значения
517 Объявляет — const uint32 vPageX = VirtualPageX;
518 Объявляет — const uint32 vPageY = VirtualPageY;
519 Объявляет — const uint32 vPageSize = GetVirtualTileSize();
520 Объявляет — const uint32 PageBorderSize = GetTileBorderSize();
521 Объявляет — const uint32 WidthInPages = GetWidthInTiles();
522 Объявляет — const uint32 HeightInPages = GetHeightInTiles();
523 Объявляет — const uint32 vPageTableMipBias = FMath::FloorLog2(vPageSize);
524 Объявляет — const uint32 MipBiasGroup = GetResidencyMipMapBiasGroup();
525 Объявляет — const uint32 AdaptiveLevelBias = Description.AdaptiveLevelBias;
526 Объявляет — const uint32 PageTable32Bit = (GetPageTableFormat() == EVTPageTableFormat::UInt32) ? 1 : 0;
530 Объявляет — const uint32 MaxAnisotropy = VirtualTextureScalability::GetMaxAnisotropy();
531 Объявляет — const uint32 MaxAnisotropyLog2 = (MaxAnisotropy > 0u) ? FMath::FloorLog2(MaxAnisotropy) : 0u;
534 Вызывает checkSlow(vPageX < 4096u)
535 Вызывает checkSlow(vPageY < 4096u)
536 Вызывает checkSlow(vPageTableMipBias < 16u)
537 Вызывает checkSlow(MipBiasGroup < 4u)
538 Вызывает checkSlow(MaxLevel < 16u)
539 Вызывает checkSlow(AdaptiveLevelBias < 16u)
540 Вызывает checkSlow(Description.AllocatedAdaptiveBias < 16u)
542 Записывает в OutUniform[0].X значение BitcastFloatToUInt32(1.0f / (float)WidthInBlocks)
543 Записывает в OutUniform[0].Y значение BitcastFloatToUInt32(1.0f / (float)HeightInBlocks)
545 Записывает в OutUniform[0].Z значение BitcastFloatToUInt32((float)WidthInPages)
546 Записывает в OutUniform[0].W значение BitcastFloatToUInt32((float)HeightInPages)
548 Записывает в OutUniform[1].X значение BitcastFloatToUInt32((float)MaxAnisotropyLog2)
549 Записывает в OutUniform[1].Y значение vPageX | (vPageY << 12) | (vPageTableMipBias << 24) | (MipBiasGroup << 28)
550 Записывает в OutUniform[1].Z значение MaxLevel | (AdaptiveLevelBias << 4) | (PageTable32Bit << 8) | (Description.AllocatedAdaptiveBias << 9)
551 Записывает в OutUniform[1].W значение (SpaceID << 28)
```

<a id="sym-1546018"></a>

## FAllocatedVirtualTexture::GetPackedUniform

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.cpp, строка 554 · function

```
void FAllocatedVirtualTexture::GetPackedUniform(FUintVector4 * OutUniform,uint32 LayerIndex) const
```

AST · строки 554–576

```
556 Объявляет — const uint32 PhysicalTextureSize = GetPhysicalTextureSize(LayerIndex);
557 Если (PhysicalTextureSize > 0u)
559   Объявляет — const uint32 vPageSize = GetVirtualTileSize();
560   Объявляет — const uint32 PageBorderSize = GetTileBorderSize();
561   Объявляет — const float RcpPhysicalTextureSize = 1.0f / float(PhysicalTextureSize);
562   Объявляет — const uint32 pPageSize = vPageSize + PageBorderSize * 2u;
564   Записывает в OutUniform->X значение FallbackColorPerTextureLayer[LayerIndex]
565   Записывает в OutUniform->Y значение BitcastFloatToUInt32((float)vPageSize * RcpPhysicalTextureSize)
566   Записывает в OutUniform->Z значение BitcastFloatToUInt32((float)PageBorderSize * RcpPhysicalTextureSize)
567   Записывает в OutUniform->W значение BitcastFloatToUInt32((float)pPageSize * RcpPhysicalTextureSize)
569 Иначе
571   Записывает в OutUniform->X значение 0u
572   Записывает в OutUniform->Y значение 0u
573   Записывает в OutUniform->Z значение 0u
574   Записывает в OutUniform->W значение 0u
```

<a id="sym-1546019"></a>

## FAllocatedVirtualTexture::FAllocatedVirtualTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 20 · prototype

```
FAllocatedVirtualTexture::FAllocatedVirtualTexture(FRHICommandListBase & RHICmdList,FVirtualTextureSystem * InSystem,uint32 InFrame,const FAllocatedVTDescription & InDesc,FVirtualTextureProducer * const * InProducers,uint32 InBlockWidthInTiles,uint32 InBlockHeightInTiles,uint32 InWidthInBlocks,uint32 InHeightInBlocks,uint32 InDepthInTiles)
```

[Разбор связанной реализации](symbols-1546.md#sym-1546000)

<a id="sym-1546020"></a>

## FAllocatedVirtualTexture::~FAllocatedVirtualTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 32 · prototype

```
FAllocatedVirtualTexture::~FAllocatedVirtualTexture()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546001)

<a id="sym-1546021"></a>

## FAllocatedVirtualTexture::GetFrameAllocated

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 34 · function

```
uint32 FAllocatedVirtualTexture::GetFrameAllocated() const
```

AST · строки 34–34

```
34 Возвращает FrameAllocated
```

<a id="sym-1546022"></a>

## FAllocatedVirtualTexture::AssignVirtualAddress

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 36 · prototype

```
void FAllocatedVirtualTexture::AssignVirtualAddress(uint32 vAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546002)

<a id="sym-1546023"></a>

## FAllocatedVirtualTexture::LockOrUnlockTiles

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 38 · prototype

```
void FAllocatedVirtualTexture::LockOrUnlockTiles(FVirtualTextureSystem * InSystem,bool bLock) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546004)

<a id="sym-1546024"></a>

## FAllocatedVirtualTexture::GetPersistentHash

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 41 · function

```
uint32 FAllocatedVirtualTexture::GetPersistentHash() const
```

AST · строки 41–41

```
41 Возвращает PersistentHash
```

<a id="sym-1546025"></a>

## FAllocatedVirtualTexture::GetNumPageTableTextures

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 42 · prototype

```
uint32 FAllocatedVirtualTexture::GetNumPageTableTextures() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546009)

<a id="sym-1546026"></a>

## FAllocatedVirtualTexture::GetPageTableTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 43 · prototype

```
FRHITexture * FAllocatedVirtualTexture::GetPageTableTexture(uint32 InPageTableIndex) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546010)

<a id="sym-1546027"></a>

## FAllocatedVirtualTexture::GetPageTableIndirectionTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 44 · prototype

```
FRHITexture * FAllocatedVirtualTexture::GetPageTableIndirectionTexture() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546011)

<a id="sym-1546028"></a>

## FAllocatedVirtualTexture::GetPhysicalTextureSize

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 45 · prototype

```
uint32 FAllocatedVirtualTexture::GetPhysicalTextureSize(uint32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546012)

<a id="sym-1546029"></a>

## FAllocatedVirtualTexture::GetPhysicalTexture

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 46 · prototype

```
FRHITexture * FAllocatedVirtualTexture::GetPhysicalTexture(uint32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546013)

<a id="sym-1546030"></a>

## FAllocatedVirtualTexture::GetPhysicalTextureSRV

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 47 · prototype

```
FRHIShaderResourceView * FAllocatedVirtualTexture::GetPhysicalTextureSRV(uint32 InLayerIndex,bool bSRGB) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546014)

<a id="sym-1546031"></a>

## FAllocatedVirtualTexture::GetPackedPageTableUniform

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 48 · prototype

```
void FAllocatedVirtualTexture::GetPackedPageTableUniform(FUintVector4 * OutUniform) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546017)

<a id="sym-1546032"></a>

## FAllocatedVirtualTexture::GetPackedUniform

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 49 · prototype

```
void FAllocatedVirtualTexture::GetPackedUniform(FUintVector4 * OutUniform,uint32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546018)

<a id="sym-1546033"></a>

## FAllocatedVirtualTexture::Destroy

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 50 · prototype

```
void FAllocatedVirtualTexture::Destroy(FVirtualTextureSystem * InSystem)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546003)

<a id="sym-1546034"></a>

## FAllocatedVirtualTexture::TryMapLockedTiles

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 51 · prototype

```
bool FAllocatedVirtualTexture::TryMapLockedTiles(FVirtualTextureSystem * InSystem) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546005)

<a id="sym-1546035"></a>

## FAllocatedVirtualTexture::GetNumUniqueProducers

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 54 · function

```
uint32 FAllocatedVirtualTexture::GetNumUniqueProducers() const
```

Возвращает результат UniqueProducers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает UniqueProducers.Num()
```

<a id="sym-1546036"></a>

## FAllocatedVirtualTexture::GetUniqueProducerHandle

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 55 · function

```
const FVirtualTextureProducerHandle & FAllocatedVirtualTexture::GetUniqueProducerHandle(uint32 InProducerIndex) const
```

Границы Ctags · строки 55–55

```
55 Возвращает UniqueProducers[InProducerIndex].Handle
```

<a id="sym-1546037"></a>

## FAllocatedVirtualTexture::GetUniqueProducerMipBias

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 56 · function

```
uint8 FAllocatedVirtualTexture::GetUniqueProducerMipBias(uint32 InProducerIndex) const
```

AST · строки 56–56

```
56 Возвращает UniqueProducers[InProducerIndex].MipBias
```

<a id="sym-1546038"></a>

## FAllocatedVirtualTexture::GetNumPageTableLayers

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 58 · function

```
uint32 FAllocatedVirtualTexture::GetNumPageTableLayers() const
```

Возвращает результат UniquePageTableLayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает UniquePageTableLayers.Num()
```

<a id="sym-1546039"></a>

## FAllocatedVirtualTexture::GetPhysicalSpaceForPageTableLayer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 59 · function

```
FVirtualTexturePhysicalSpace * FAllocatedVirtualTexture::GetPhysicalSpaceForPageTableLayer(uint32 InLayerIndex) const
```

AST · строки 59–59

```
59 Возвращает UniquePageTableLayers[InLayerIndex].PhysicalSpace
```

<a id="sym-1546040"></a>

## FAllocatedVirtualTexture::GetProducerIndexForPageTableLayer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 60 · function

```
uint32 FAllocatedVirtualTexture::GetProducerIndexForPageTableLayer(uint32 InLayerIndex) const
```

AST · строки 60–60

```
60 Возвращает UniquePageTableLayers[InLayerIndex].UniqueProducerIndex
```

<a id="sym-1546041"></a>

## FAllocatedVirtualTexture::GetProducerTextureLayerMaskForPageTableLayer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 61 · function

```
uint32 FAllocatedVirtualTexture::GetProducerTextureLayerMaskForPageTableLayer(uint32 InLayerIndex) const
```

AST · строки 61–61

```
61 Возвращает UniquePageTableLayers[InLayerIndex].ProducerTextureLayerMask
```

<a id="sym-1546042"></a>

## FAllocatedVirtualTexture::GetProducerPhysicalGroupIndexForPageTableLayer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 62 · function

```
uint32 FAllocatedVirtualTexture::GetProducerPhysicalGroupIndexForPageTableLayer(uint32 InLayerIndex) const
```

AST · строки 62–62

```
62 Возвращает UniquePageTableLayers[InLayerIndex].ProducerPhysicalGroupIndex
```

<a id="sym-1546043"></a>

## FAllocatedVirtualTexture::CalculatePersistentHash

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 65 · prototype

```
uint32 FAllocatedVirtualTexture::CalculatePersistentHash(FAllocatedVTDescription const & InDesc,FVirtualTextureProducer * const * InProducers) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546006)

<a id="sym-1546044"></a>

## FAllocatedVirtualTexture::AddUniqueProducer

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 66 · prototype

```
uint32 FAllocatedVirtualTexture::AddUniqueProducer(FVirtualTextureProducerHandle const & InHandle,const FVirtualTextureProducer * InProducer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546007)

<a id="sym-1546045"></a>

## FAllocatedVirtualTexture::AddUniquePhysicalSpace

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 67 · prototype

```
uint32 FAllocatedVirtualTexture::AddUniquePhysicalSpace(FRHICommandListBase & RHICmdList,FVirtualTexturePhysicalSpace * InPhysicalSpace,uint32 InUniqueProducerIndex,uint32 InProducerPhysicalSpaceIndex)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546008)

<a id="sym-1546046"></a>

## FAllocatedVirtualTexture::GetResidencyMipMapBiasGroup

Source/Runtime/Renderer/Private/VT/AllocatedVirtualTexture.h, строка 68 · prototype

```
uint32 FAllocatedVirtualTexture::GetResidencyMipMapBiasGroup() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546015)

<a id="sym-1546047"></a>

## IMPLEMENT_SCENE_EXTENSION

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 11 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FMeshPaintVirtualTextureSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-1546048"></a>

## FMeshPaintVirtualTextureSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 13 · function

```
bool FMeshPaintVirtualTextureSceneExtension::ShouldCreateExtension(FScene & InScene)
```

AST · строки 13–16

```
15 Возвращает MeshPaintVirtualTexture::IsSupported(InScene.GetShaderPlatform())
```

<a id="sym-1546049"></a>

## FMeshPaintVirtualTextureSceneExtension::CreateRenderer

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 18 · function

```
ISceneExtensionRenderer * FMeshPaintVirtualTextureSceneExtension::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

AST · строки 18–21

```
20 Возвращает new FRenderer(InSceneRenderer)
```

<a id="sym-1546050"></a>

## SHADER_PARAMETER_TEXTURE

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 24 · function

```
FMeshPaintTextureParameters, SHADER_PARAMETER_TEXTURE(Texture2D<uint4>,PageTableTexture)
```

Границы Ctags · строки 24–36

```
33 Записывает в OutParameters.PageTableTexture значение InParameters.PageTableTexture ? InParameters.PageTableTexture : GBlackUintTexture->TextureRHI
34 Записывает в OutParameters.PhysicalTexture значение InParameters.PhysicalTexture ? InParameters.PhysicalTexture : GBlackTextureWithSRV->TextureRHI
35 Записывает в OutParameters.PackedUniform значение InParameters.PackedUniform
```

<a id="sym-1546051"></a>

## GetDefaultMeshPaintParameters

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 38 · function

```
void GetDefaultMeshPaintParameters(FMeshPaintTextureParameters & OutParameters,FRDGBuilder & GraphBuilder)
```

AST · строки 38–42

```
40 Объявляет — MeshPaintVirtualTexture::FUniformParams DefaultParameters;
41 Вызывает GetMeshPaintParameters(DefaultParameters, OutParameters)
```

<a id="sym-1546052"></a>

## IMPLEMENT_SCENE_UB_STRUCT

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 44 · prototype

```
IMPLEMENT_SCENE_UB_STRUCT(FMeshPaintTextureParameters,MeshPaint,GetDefaultMeshPaintParameters)
```

[Одноимённые определения макроса](macros.md#macro-666)

<a id="sym-1546053"></a>

## FMeshPaintVirtualTextureSceneExtension::FRenderer::UpdateSceneUniformBuffer

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.cpp, строка 46 · function

```
void FMeshPaintVirtualTextureSceneExtension::FRenderer::UpdateSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer)
```

Границы Ctags · строки 46–51

```
48 Объявляет — FMeshPaintTextureParameters Parameters;
49 Вызывает GetMeshPaintParameters(MeshPaintVirtualTexture::GetUniformParams(), Parameters)
50 Вызывает SceneUniformBuffer.Set(SceneUB::MeshPaint, Parameters)
```

<a id="sym-1546054"></a>

## FMeshPaintVirtualTextureSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.h, строка 14 · prototype

```
bool FMeshPaintVirtualTextureSceneExtension::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546048)

<a id="sym-1546055"></a>

## FMeshPaintVirtualTextureSceneExtension::CreateRenderer

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.h, строка 17 · prototype

```
ISceneExtensionRenderer * FMeshPaintVirtualTextureSceneExtension::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546049)

Комментарий исходника

```
~ Begin ISceneExtension Interface.
```

<a id="sym-1546056"></a>

## FMeshPaintVirtualTextureSceneExtension::FRenderer::DECLARE_SCENE_EXTENSION_RENDERER

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.h, строка 23 · prototype

```
FMeshPaintVirtualTextureSceneExtension::FRenderer::DECLARE_SCENE_EXTENSION_RENDERER(FRenderer,FMeshPaintVirtualTextureSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-361)

<a id="sym-1546057"></a>

## FMeshPaintVirtualTextureSceneExtension::FRenderer::UpdateSceneUniformBuffer

Source/Runtime/Renderer/Private/VT/MeshPaintVirtualTextureSceneExtension.h, строка 28 · prototype

```
void FMeshPaintVirtualTextureSceneExtension::FRenderer::UpdateSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniformBuffer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546053)

Комментарий исходника

```
~ Begin ISceneExtensionRenderer Interface.
```

<a id="sym-1546058"></a>

## FRuntimeVirtualTextureFinalizer::FRuntimeVirtualTextureFinalizer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 11 · function

```
FRuntimeVirtualTextureFinalizer::FRuntimeVirtualTextureFinalizer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds,FVector4f const & InCustomMaterialData)
```

AST · строки 11–29

```
20 Инициализирует — : Desc(InDesc) , RuntimeVirtualTextureId(InRuntimeVirtualTextureId) , MaterialType(InMaterialType) , bClearTextures(InClearTextures) , Scene(InScene) , UVToWorld(InUVToWorld) , WorldBounds(InWorldBounds) , CustomMaterialData(InCustomMaterialData)
28 Пустое тело функции.
```

<a id="sym-1546059"></a>

## FRuntimeVirtualTextureFinalizer::IsReady

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 31 · function

```
bool FRuntimeVirtualTextureFinalizer::IsReady()
```

Возвращает результат RuntimeVirtualTexture::IsSceneReadyToRender с аргументами Scene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает RuntimeVirtualTexture::IsSceneReadyToRender(Scene)
```

<a id="sym-1546060"></a>

## FRuntimeVirtualTextureFinalizer::AddTile

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 36 · function

```
void FRuntimeVirtualTextureFinalizer::AddTile(FTileEntry & Tile)
```

Передаёт управление Tiles.Add с аргументами Tile. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Tiles.Add(Tile)
```

<a id="sym-1546061"></a>

## RuntimeVirtualTexture::Private::GetProducerPriorityDisplayStrings

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 52 · function

```
TStaticArray<FString,static_cast<int32> (EVTProducerPriority::Count)> RuntimeVirtualTexture::Private::GetProducerPriorityDisplayStrings()
```

AST · строки 52–60

```
54 Объявляет — TStaticArray<FString, static_cast<int32>(EVTProducerPriority::Count)> EnumStrings;
55 Цикл — for (uint8 EnumValue = 0; EnumValue < static_cast<uint8>(EVTProducerPriority::Count); ++EnumValue)
57   Записывает в EnumStrings[EnumValue] значение UEnum::GetDisplayValueAsText(static_cast<EVTProducerPriority>(EnumValue)).ToString()
59 Возвращает EnumStrings
```

<a id="sym-1546062"></a>

## FRuntimeVirtualTextureFinalizer::RenderFinalize

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 64 · function

```
void FRuntimeVirtualTextureFinalizer::RenderFinalize(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderer)
```

AST · строки 64–196

```
66 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
68 Объявляет — RuntimeVirtualTexture::FRenderPageBatchDesc RenderPageBatchDesc;
69 Записывает в RenderPageBatchDesc.SceneRenderer значение SceneRenderer
70 Записывает в RenderPageBatchDesc.RuntimeVirtualTextureId значение RuntimeVirtualTextureId
71 Записывает в RenderPageBatchDesc.UVToWorld значение UVToWorld
72 Записывает в RenderPageBatchDesc.WorldBounds значение WorldBounds
73 Записывает в RenderPageBatchDesc.MaterialType значение MaterialType
74 Записывает в RenderPageBatchDesc.MaxLevel значение Desc.MaxLevel
75 Записывает в RenderPageBatchDesc.bClearTextures значение bClearTextures
76 Записывает в RenderPageBatchDesc.bIsThumbnails значение false
77 Записывает в RenderPageBatchDesc.FixedColor значение FLinearColor::Transparent
78 Записывает в RenderPageBatchDesc.CustomMaterialData значение CustomMaterialData
80 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
81   Объявляет — TArray<int32, TInlineAllocator<16>> NumTilesPerLevel;
82   Вызывает NumTilesPerLevel.AddDefaulted(16)
85 Цикл — for (int LayerIndex = 0; LayerIndex < RuntimeVirtualTexture::MaxTextureLayers; ++LayerIndex)
87   Записывает в RenderPageBatchDesc.Targets[LayerIndex].PooledRenderTarget значение Tiles[0].Targets[LayerIndex].PooledRenderTarget
90 Объявляет — int32 BatchSize = 0;
91 Перебор — for (auto Entry : Tiles)
93   Объявляет — bool bBreakBatchForTextures = false;
94   Цикл — for (int LayerIndex = 0; LayerIndex < RuntimeVirtualTexture::MaxTextureLayers; ++LayerIndex)
97     Обновляет bBreakBatchForTextures операцией |= с (RenderPageBatchDesc.Targets[LayerIndex].PooledRenderTarget != Entry.Targets[LayerIndex].PooledRenderTarget)
100   Если (BatchSize == RuntimeVirtualTexture::MaxRenderPageBatch || bBreakBatchForTextures)
102     Записывает в RenderPageBatchDesc.NumPageDescs значение BatchSize
103     Вызывает Batches.Add(RuntimeVirtualTexture::InitPageBatch(GraphBuilder, RenderPageBatchDesc))
104     Записывает в BatchSize значение 0
107   Если (bBreakBatchForTextures)
109     Цикл — for (int LayerIndex = 0; LayerIndex < RuntimeVirtualTexture::MaxTextureLayers; ++LayerIndex)
111       Записывает в RenderPageBatchDesc.Targets[LayerIndex].PooledRenderTarget значение Entry.Targets[LayerIndex].PooledRenderTarget
115   Объявляет — RuntimeVirtualTexture::FRenderPageDesc& RenderPageDesc = RenderPageBatchDesc.PageDescs[BatchSize++];
117   Объявляет — const float X = (float)FMath::ReverseMortonCode2_64(Entry.vAddress);
118   Объявляет — const float Y = (float)FMath::ReverseMortonCode2_64(Entry.vAddress >> 1);
119   Объявляет — const float DivisorX = (float)Desc.BlockWidthInTiles / (float)(1 << Entry.vLevel);
120   Объявляет — const float DivisorY = (float)Desc.BlockHeightInTiles / (float)(1 << Entry.vLevel);
122   Объявляет — const FVector2D UV(X / DivisorX, Y / DivisorY);
123   Объявляет — const FVector2D UVSize(1.f / DivisorX, 1.f / DivisorY);
124   Объявляет — const FVector2D UVBorder = UVSize * ((float)Desc.TileBorderSize / (float)Desc.TileSize);
125   Объявляет — const FBox2D UVRange(UV - UVBorder, UV + UVSize + UVBorder);
127   Записывает в RenderPageDesc.vLevel значение Entry.vLevel
128   Записывает в RenderPageDesc.UVRange значение UVRange
130   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
131     Если (Entry.vLevel >= NumTilesPerLevel.Num())
133       Вызывает NumTilesPerLevel.AddDefaulted(Entry.vLevel - NumTilesPerLevel.Num() + 1)
135     Операция — ++NumTilesPerLevel[Entry.vLevel]
138   Объявляет — const int32 TileSize = Desc.TileSize + 2 * Desc.TileBorderSize;
139   Цикл — for (int LayerIndex = 0; LayerIndex < RuntimeVirtualTexture::MaxTextureLayers; ++LayerIndex)
141     Объявляет — const FIntPoint DestinationRectStart0(Entry.Targets[LayerIndex].pPageLocation.X * TileSize, Entry.Targets[LayerIndex].pPageLocation.Y * TileSize);
142     Записывает в RenderPageDesc.DestRect[LayerIndex] значение FIntRect(DestinationRectStart0, DestinationRectStart0 + FIntPoint(TileSize, TileSize))
146 Если (BatchSize > 0)
148   Записывает в RenderPageBatchDesc.NumPageDescs значение BatchSize
149   Вызывает Batches.Add(RuntimeVirtualTexture::InitPageBatch(GraphBuilder, RenderPageBatchDesc))
152 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
153   Объявляет — auto GetNumTilesPerLevelToString = [&]() -> FString { int32 MinMipLevel = NumTilesPerLevel.IndexOfByPredicate([](int32 InNumTiles) { return (InNumTiles > 0); }); check(MinMipLevel != INDEX_NONE); int32 MaxMipLevel = NumTilesPerLevel.FindLastByPredicate([](int32 InNumTiles) { return (InNumTiles > 0); }); check(MaxMipLevel != INDEX_NONE); // Trim the last zeroes to reduce the size of the trace string if (MaxMipLevel + 1 < NumTilesPerLevel.Num()) { NumTilesPerLevel.RemoveAt(MaxMipLevel + 1, NumTilesPerLevel.Num() - MaxMipLevel - 1); } // Trim the first zeroes to reduce the size of the trace string even more if (MinMipLevel > 0) { NumTilesPerLevel.RemoveAt(0, MinMipLevel); } FString NumTilesPerLevelString = FString::Printf(TEXT("Mips[%i-%i] "), MinMipLevel, MaxMipLevel); for (int32 NumTiles : NumTilesPerLevel) { NumTilesPerLevelString += FString::Printf(TEXT("%i,"), NumTiles); } // Remove the trailing comma NumTilesPerLevelString.LeftChopInline(1); return NumTilesPerLevelString; };
182   Объявляет — static TStaticArray<FString, static_cast<int32>(EVTProducerPriority::Count)> EnumStrings = RuntimeVirtualTexture::Private::GetProducerPriorityDisplayStrings();
184   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, RuntimeVirtualTextureFinalizerRenderFinalize, CpuChannel) << RuntimeVirtualTextureFinalizerRenderFinalize.Name(*Desc.Name.ToString()) << RuntimeVirtualTextureFinalizerRenderFinalize.Priority(*EnumStrings[static_cast<int32>(Desc.Priority)]) << RuntimeVirtualTextureFinalizerRenderFinalize.NumTiles(Tiles.Num()) << RuntimeVirtualTextureFinalizerRenderFinalize.NumBatches(Batches.Num()) << RuntimeVirtualTextureFinalizerRenderFinalize.NumTilesPerLevel(*GetNumTilesPerLevelToString())
192 Перебор — for (RuntimeVirtualTexture::FBatchRenderContext const* Batch : Batches)
194   Вызывает RuntimeVirtualTexture::RenderPageBatch(GraphBuilder, *Batch)
```

<a id="sym-1546063"></a>

## FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 154 · function

```
FString FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102()
```

Лямбда AST · строки 154–179

```
153 Захват лямбды — [&]
155 Объявляет — int32 MinMipLevel = NumTilesPerLevel.IndexOfByPredicate([](int32 InNumTiles) { return (InNumTiles > 0); });
156 Вызывает check(MinMipLevel != INDEX_NONE)
157 Объявляет — int32 MaxMipLevel = NumTilesPerLevel.FindLastByPredicate([](int32 InNumTiles) { return (InNumTiles > 0); });
158 Вызывает check(MaxMipLevel != INDEX_NONE)
160 Если (MaxMipLevel + 1 < NumTilesPerLevel.Num())
162   Вызывает NumTilesPerLevel.RemoveAt(MaxMipLevel + 1, NumTilesPerLevel.Num() - MaxMipLevel - 1)
165 Если (MinMipLevel > 0)
167   Вызывает NumTilesPerLevel.RemoveAt(0, MinMipLevel)
170 Объявляет — FString NumTilesPerLevelString = FString::Printf(TEXT("Mips[%i-%i] "), MinMipLevel, MaxMipLevel);
172 Перебор — for (int32 NumTiles : NumTilesPerLevel)
174   Обновляет NumTilesPerLevelString операцией += с FString::Printf(TEXT("%i,"), NumTiles)
177 Вызывает NumTilesPerLevelString.LeftChopInline(1)
178 Возвращает NumTilesPerLevelString
```

<a id="sym-1546064"></a>

## FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102::__anon87fea2520202

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 155 · function

```
FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102::__anon87fea2520202(int32 InNumTiles)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Возвращает (InNumTiles > 0)
```

<a id="sym-1546065"></a>

## FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102::__anon87fea2520302

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 157 · function

```
FRuntimeVirtualTextureFinalizer::RenderFinalize::__anon87fea2520102::__anon87fea2520302(int32 InNumTiles)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает (InNumTiles > 0)
```

<a id="sym-1546066"></a>

## FRuntimeVirtualTextureFinalizer::Finalize

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 198 · function

```
void FRuntimeVirtualTextureFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

AST · строки 198–207

```
200 Перебор — for (RuntimeVirtualTexture::FBatchRenderContext const* Batch : Batches)
202   Вызывает RuntimeVirtualTexture::FinalizePageBatch(GraphBuilder, *Batch)
205 Вызывает Tiles.SetNumUnsafeInternal(0)
206 Вызывает Batches.SetNumUnsafeInternal(0)
```

<a id="sym-1546067"></a>

## FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 209 · function

```
FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds)
```

AST · строки 209–219

```
217 Инициализирует — : Finalizer(InDesc, InRuntimeVirtualTextureId, InMaterialType, InClearTextures, InScene, InUVToWorld, InWorldBounds, FVector4f::Zero())
218 Пустое тело функции.
```

<a id="sym-1546068"></a>

## FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 221 · function

```
FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds,FVector4f const & InCustomMaterialData)
```

AST · строки 221–232

```
230 Инициализирует — : Finalizer(InDesc, InRuntimeVirtualTextureId, InMaterialType, InClearTextures, InScene, InUVToWorld, InWorldBounds, InCustomMaterialData)
231 Пустое тело функции.
```

<a id="sym-1546069"></a>

## FRuntimeVirtualTextureProducer::RequestPageData

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 234 · function

```
FVTRequestPageResult FRuntimeVirtualTextureProducer::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 234–250

```
246 Объявляет — FVTRequestPageResult result;
247 Записывает в result.Handle значение 0
248 Записывает в result.Status значение Finalizer.IsReady() ? EVTRequestPageStatus::Available : EVTRequestPageStatus::Saturated
249 Возвращает result
```

<a id="sym-1546070"></a>

## FRuntimeVirtualTextureProducer::ProducePageData

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.cpp, строка 252 · function

```
IVirtualTextureFinalizer * FRuntimeVirtualTextureProducer::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 252–282

```
263 Объявляет — FRuntimeVirtualTextureFinalizer::FTileEntry Tile;
264 Записывает в Tile.vAddress значение vAddress
265 Записывает в Tile.vLevel значение vLevel
271 Цикл — for (int LayerIndex = 0; LayerIndex < RuntimeVirtualTexture::MaxTextureLayers; ++LayerIndex)
273   Если (TargetLayers[LayerIndex].PooledRenderTarget != nullptr)
275     Записывает в Tile.Targets[LayerIndex] значение TargetLayers[LayerIndex]
279 Вызывает Finalizer.AddTile(Tile)
281 Возвращает &Finalizer
```

<a id="sym-1546071"></a>

## FRuntimeVirtualTextureFinalizer::FRuntimeVirtualTextureFinalizer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 19 · prototype

```
FRuntimeVirtualTextureFinalizer::FRuntimeVirtualTextureFinalizer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds,FVector4f const & InCustomMaterialData)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546058)

<a id="sym-1546072"></a>

## FRuntimeVirtualTextureFinalizer::~FRuntimeVirtualTextureFinalizer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 29 · prototype

```
FRuntimeVirtualTextureFinalizer::~FRuntimeVirtualTextureFinalizer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546073"></a>

## FRuntimeVirtualTextureFinalizer::IsReady

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 40 · prototype

```
bool FRuntimeVirtualTextureFinalizer::IsReady()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546059)

Комментарий исходника

```
Returns false if we don't yet have everything we need to render a VT page.
```

<a id="sym-1546074"></a>

## FRuntimeVirtualTextureFinalizer::AddTile

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 43 · prototype

```
void FRuntimeVirtualTextureFinalizer::AddTile(FTileEntry & Tile)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546060)

Комментарий исходника

```
Add a tile to the finalize queue.
```

<a id="sym-1546075"></a>

## FRuntimeVirtualTextureFinalizer::RenderFinalize

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 46 · prototype

```
void FRuntimeVirtualTextureFinalizer::RenderFinalize(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546062)

Комментарий исходника

```
~ Begin IVirtualTextureFinalizer Interface.
```

<a id="sym-1546076"></a>

## FRuntimeVirtualTextureFinalizer::Finalize

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 47 · prototype

```
void FRuntimeVirtualTextureFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546066)

<a id="sym-1546077"></a>

## FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 78 · prototype

```
FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546067)

<a id="sym-1546078"></a>

## FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 87 · prototype

```
FRuntimeVirtualTextureProducer::FRuntimeVirtualTextureProducer(FVTProducerDescription const & InDesc,int32 InRuntimeVirtualTextureId,ERuntimeVirtualTextureMaterialType InMaterialType,bool InClearTextures,FSceneInterface * InScene,FTransform const & InUVToWorld,FBox const & InWorldBounds,FVector4f const & InCustomMaterialData)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546068)

<a id="sym-1546079"></a>

## FRuntimeVirtualTextureProducer::~FRuntimeVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 97 · prototype

```
FRuntimeVirtualTextureProducer::~FRuntimeVirtualTextureProducer()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546080"></a>

## FRuntimeVirtualTextureProducer::IsPageStreamed

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 100 · function

```
bool FRuntimeVirtualTextureProducer::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-1546081"></a>

## FRuntimeVirtualTextureProducer::RequestPageData

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 105 · prototype

```
FVTRequestPageResult FRuntimeVirtualTextureProducer::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546069)

<a id="sym-1546082"></a>

## FRuntimeVirtualTextureProducer::ProducePageData

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureProducer.h, строка 114 · prototype

```
IVirtualTextureFinalizer * FRuntimeVirtualTextureProducer::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546070)

<a id="sym-1546083"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 31 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(VirtualTexturing)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1546084"></a>

## RuntimeVirtualTexture::END_GLOBAL_SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 78 · prototype

```
RuntimeVirtualTexture::END_GLOBAL_SHADER_PARAMETER_STRUCT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1546085"></a>

## RuntimeVirtualTexture::FEtcParametersUniformBuffer::FEtcParametersUniformBuffer

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 88 · function

```
RuntimeVirtualTexture::FEtcParametersUniformBuffer::FEtcParametersUniformBuffer()
```

AST · строки 88–118

```
90 Объявляет — FEtcParameters Parameters;
91 Записывает в Parameters.ALPHA_DISTANCE_TABLES[0] значение FVector4f(2, 5, 8, 14)
92 Записывает в Parameters.ALPHA_DISTANCE_TABLES[1] значение FVector4f(2, 6, 9, 12)
93 Записывает в Parameters.ALPHA_DISTANCE_TABLES[2] значение FVector4f(1, 4, 7, 12)
94 Записывает в Parameters.ALPHA_DISTANCE_TABLES[3] значение FVector4f(1, 3, 5, 12)
95 Записывает в Parameters.ALPHA_DISTANCE_TABLES[4] значение FVector4f(2, 5, 7, 11)
96 Записывает в Parameters.ALPHA_DISTANCE_TABLES[5] значение FVector4f(2, 6, 8, 10)
97 Записывает в Parameters.ALPHA_DISTANCE_TABLES[6] значение FVector4f(3, 6, 7, 10)
98 Записывает в Parameters.ALPHA_DISTANCE_TABLES[7] значение FVector4f(2, 4, 7, 10)
99 Записывает в Parameters.ALPHA_DISTANCE_TABLES[8] значение FVector4f(1, 5, 7, 9)
100 Записывает в Parameters.ALPHA_DISTANCE_TABLES[9] значение FVector4f(1, 4, 7, 9)
101 Записывает в Parameters.ALPHA_DISTANCE_TABLES[10] значение FVector4f(1, 3, 7, 9)
102 Записывает в Parameters.ALPHA_DISTANCE_TABLES[11] значение FVector4f(1, 4, 6, 9)
103 Записывает в Parameters.ALPHA_DISTANCE_TABLES[12] значение FVector4f(2, 3, 6, 9)
104 Записывает в Parameters.ALPHA_DISTANCE_TABLES[13] значение FVector4f(0, 1, 2, 9)
105 Записывает в Parameters.ALPHA_DISTANCE_TABLES[14] значение FVector4f(3, 5, 7, 8)
106 Записывает в Parameters.ALPHA_DISTANCE_TABLES[15] значение FVector4f(2, 4, 6, 8)
108 Записывает в Parameters.RGB_DISTANCE_TABLES[0] значение FVector4f(-8, -2, 2, 8)
109 Записывает в Parameters.RGB_DISTANCE_TABLES[1] значение FVector4f(-17, -5, 5, 17)
110 Записывает в Parameters.RGB_DISTANCE_TABLES[2] значение FVector4f(-29, -9, 9, 29)
111 Записывает в Parameters.RGB_DISTANCE_TABLES[3] значение FVector4f(-42, -13, 13, 42)
112 Записывает в Parameters.RGB_DISTANCE_TABLES[4] значение FVector4f(-60, -18, 18, 60)
113 Записывает в Parameters.RGB_DISTANCE_TABLES[5] значение FVector4f(-80, -24, 24, 80)
114 Записывает в Parameters.RGB_DISTANCE_TABLES[6] значение FVector4f(-106, -33, 33, 106)
115 Записывает в Parameters.RGB_DISTANCE_TABLES[7] значение FVector4f(-183, -47, 47, 183)
117 Вызывает SetContentsNoUpdate(Parameters)
```

<a id="sym-1546086"></a>

## RuntimeVirtualTexture::GetEtcParametersUniformBufferRef

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 121 · function

```
const TUniformBufferRef<FEtcParameters> & RuntimeVirtualTexture::GetEtcParametersUniformBufferRef()
```

Границы Ctags · строки 121–125

```
123 Объявляет — static TGlobalResource<FEtcParametersUniformBuffer> EtcParametersUniformBuffer;
124 Возвращает EtcParametersUniformBuffer.GetUniformBufferRef()
```

<a id="sym-1546087"></a>

## RuntimeVirtualTexture::SHADER_PARAMETER_SRV

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 394 · prototype

```
FAstcParameters, RuntimeVirtualTexture::SHADER_PARAMETER_SRV(Buffer<uint>,TritsToInteger)
```

[Одноимённые определения макроса](macros.md#macro-1787)

<a id="sym-1546088"></a>

## RuntimeVirtualTexture::FAstcParametersUniformBuffer::InitRHI

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 408 · function

```
void RuntimeVirtualTexture::FAstcParametersUniformBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 408–481

```
410 Объявляет — FAstcParameters Parameters;
413 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("TritsToInteger"), 243) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
417 Записывает в Parameters.TritsToInteger значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, TritsToInteger), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
424 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("QuintsToInteger"), 125) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
428 Записывает в Parameters.QuintsToInteger значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, QuintsToInteger), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
435 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("ScrambleTable"), 12 * WEIGHT_QUANTIZE_NUM) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
439 Записывает в Parameters.ScrambleTable значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, ScrambleTable), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
446 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("ColorScrambleTable48"), 256) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
450 Записывает в Parameters.ColorScrambleTable48 значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, ColorScrambleTable48), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
457 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("ColorScrambleTable80"), 256) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
461 Записывает в Parameters.ColorScrambleTable80 значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, ColorScrambleTable80), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
468 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint8>(TEXT("ColorScrambleTable192"), 256) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
472 Записывает в Parameters.ColorScrambleTable192 значение RHICmdList.CreateShaderResourceView( UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, ColorScrambleTable192), FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8_UINT))
479 Вызывает SetContentsNoUpdate(Parameters)
480 Вызывает Super::InitRHI(RHICmdList)
```

<a id="sym-1546089"></a>

## RuntimeVirtualTexture::GetAstcParametersUniformBufferRef

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 484 · function

```
const TUniformBufferRef<FAstcParameters> & RuntimeVirtualTexture::GetAstcParametersUniformBufferRef()
```

Границы Ctags · строки 484–488

```
486 Объявляет — static TGlobalResource<FAstcParametersUniformBuffer> AstcParametersUniformBuffer;
487 Возвращает AstcParametersUniformBuffer.GetUniformBufferRef()
```

<a id="sym-1546090"></a>

## RuntimeVirtualTexture::UseEtcProfile

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 490 · function

```
bool RuntimeVirtualTexture::UseEtcProfile(EShaderPlatform ShaderPlatform)
```

AST · строки 490–508

```
492 Выбор ветви — switch (ShaderPlatform)
494   Ветка SP_METAL_ES3_1_IOS
495   Ветка SP_METAL_SM5_IOS
496   Ветка SP_METAL_SM6_IOS
497   Ветка SP_METAL_SIM
498   Ветка SP_METAL_ES3_1_TVOS
499   Ветка SP_METAL_SM5_TVOS
500   Ветка SP_VULKAN_ES3_1_ANDROID
501   Ветка SP_OPENGL_ES3_1_ANDROID
502   Ветка SP_VULKAN_SM5_ANDROID
503     Возвращает true
504   Ветка default
505     Выходит из ближайшего цикла или switch — break;
507 Возвращает false
```

<a id="sym-1546091"></a>

## RuntimeVirtualTexture::UseAstcProfile

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 510 · function

```
bool RuntimeVirtualTexture::UseAstcProfile(EShaderPlatform ShaderPlatform)
```

AST · строки 510–531

```
512 Если (!CVarRVTAstc.GetValueOnAnyThread())
513   Возвращает false
515 Выбор ветви — switch (ShaderPlatform)
517   Ветка SP_METAL_ES3_1_IOS
518   Ветка SP_METAL_SM5_IOS
519   Ветка SP_METAL_SM6_IOS
520   Ветка SP_METAL_SIM
521   Ветка SP_METAL_ES3_1_TVOS
522   Ветка SP_METAL_SM5_TVOS
523   Ветка SP_VULKAN_ES3_1_ANDROID
524   Ветка SP_OPENGL_ES3_1_ANDROID
525   Ветка SP_VULKAN_SM5_ANDROID
526     Возвращает true
527   Ветка default
528     Выходит из ближайшего цикла или switch — break;
530 Возвращает false
```

<a id="sym-1546092"></a>

## RuntimeVirtualTexture::UseAstcHighProfile

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 533 · function

```
bool RuntimeVirtualTexture::UseAstcHighProfile(EShaderPlatform ShaderPlatform)
```

AST · строки 533–537

```
535 Возвращает UseAstcProfile(ShaderPlatform) && CVarRVTAstcHigh.GetValueOnAnyThread()
```

<a id="sym-1546093"></a>

## RuntimeVirtualTexture::UseRGBA16

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 540 · function

```
bool RuntimeVirtualTexture::UseRGBA16(EShaderPlatform ShaderPlatform)
```

Возвращает результат IsOpenGLPlatform с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает IsOpenGLPlatform(ShaderPlatform)
```

<a id="sym-1546094"></a>

## RuntimeVirtualTexture::SHADER_PARAMETER

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 547 · prototype

```
FRuntimeVirtualTexturePassParameters, RuntimeVirtualTexture::SHADER_PARAMETER(FVector4f,MipLevel)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1546095"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::SHADER_PARAMETER_STRUCT_REF

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 562 · function

```
FParameters, RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags · строки 562–573

```
571 Возвращает UseVirtualTexturing(Parameters.Platform) && (Parameters.MaterialParameters.bHasRuntimeVirtualTextureOutput || Parameters.MaterialParameters.bIsDefaultMaterial)
```

<a id="sym-1546096"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 575 · function

```
void RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 575–583

```
577 Вызывает FMeshMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
578 Вызывает OutEnvironment.SetDefine(TEXT("IS_VIRTUAL_TEXTURE_MATERIAL"), 1)
580 Объявляет — static FShaderPlatformCachedIniValue<bool> HighQualityPerPixelHeightValue(TEXT("r.VT.RVT.HighQualityPerPixelHeight"));
581 Объявляет — const bool bHighQualityPerPixelHeight = (HighQualityPerPixelHeightValue.Get((EShaderPlatform)Parameters.Platform) != 0);
582 Вызывает OutEnvironment.SetDefine(TEXT("PER_PIXEL_HEIGHTMAP_HQ"), bHighQualityPerPixelHeight ? 1 : 0)
```

<a id="sym-1546097"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::FShader_VirtualTextureMaterialDraw

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 585 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::FShader_VirtualTextureMaterialDraw()
```

AST · строки 585–586

```
586 Пустое тело функции.
```

<a id="sym-1546098"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::FShader_VirtualTextureMaterialDraw

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 588 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw::FShader_VirtualTextureMaterialDraw(const FMeshMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 588–591

```
589 Инициализирует — : FMeshMaterialShader(Initializer)
590 Пустое тело функции.
```

<a id="sym-1546099"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColor::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 599 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_BaseColor::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::BaseColor, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::BaseColor, Parameters.Platform)
```

<a id="sym-1546100"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColor::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 604 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_BaseColor::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 604–607

```
606 Вызывает OutEnvironment.SetDefine(TEXT("OUT_BASECOLOR"), 1)
```

<a id="sym-1546101"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColor::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 609 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColor::GetBlendState(uint8 OutputAttributeMask)
```

AST · строки 609–612

```
611 Возвращает TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One >::GetRHI()
```

<a id="sym-1546102"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetColorMaskFromAttributeMask

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 620 · function

```
EColorWriteMask RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetColorMaskFromAttributeMask(uint8 AttributeMask,uint8 RenderTargetIndex)
```

AST · строки 620–641

```
623 Объявляет — const EColorWriteMask AttributeMasks[][3] = { { CW_RGBA, CW_NONE, CW_NONE }, // BaseColor { CW_NONE, EColorWriteMask(CW_RED | CW_GREEN | CW_ALPHA), EColorWriteMask(CW_BLUE | CW_ALPHA) }, // Normal { CW_NONE, CW_NONE, EColorWriteMask(CW_GREEN | CW_ALPHA) }, // Roughness { CW_NONE, CW_NONE, EColorWriteMask(CW_RED | CW_ALPHA) }, // Specular { CW_NONE, EColorWriteMask(CW_BLUE | CW_ALPHA), CW_NONE }, // Mask };
632 Объявляет — EColorWriteMask ColorWriteMask = CW_NONE;
633 Цикл — for (int32 i = 0; i < 5; ++i)
635   Если (AttributeMask & (1 << i))
637     Записывает в ColorWriteMask значение EColorWriteMask(ColorWriteMask | AttributeMasks[i][RenderTargetIndex])
640 Возвращает ColorWriteMask
```

<a id="sym-1546103"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::TGetBlendStateFromAttributeMask

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 645 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::TGetBlendStateFromAttributeMask()
```

AST · строки 645–651

```
647 Возвращает TStaticBlendState< GetColorMaskFromAttributeMask(AttributeMask, 0), BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One, GetColorMaskFromAttributeMask(AttributeMask, 1), BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One, GetColorMaskFromAttributeMask(AttributeMask, 2), BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One >::GetRHI()
```

<a id="sym-1546104"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetBlendStateImpl

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 654 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetBlendStateImpl(uint8 AttributeMask)
```

AST · строки 654–691

```
657 Выбор ветви — switch (AttributeMask & 0x1f)
659   Ветка 1
659     Возвращает TGetBlendStateFromAttributeMask<1>()
660   Ветка 2
660     Возвращает TGetBlendStateFromAttributeMask<2>()
661   Ветка 3
661     Возвращает TGetBlendStateFromAttributeMask<3>()
662   Ветка 4
662     Возвращает TGetBlendStateFromAttributeMask<4>()
663   Ветка 5
663     Возвращает TGetBlendStateFromAttributeMask<5>()
664   Ветка 6
664     Возвращает TGetBlendStateFromAttributeMask<6>()
665   Ветка 7
665     Возвращает TGetBlendStateFromAttributeMask<7>()
666   Ветка 8
666     Возвращает TGetBlendStateFromAttributeMask<8>()
667   Ветка 9
667     Возвращает TGetBlendStateFromAttributeMask<9>()
668   Ветка 10
668     Возвращает TGetBlendStateFromAttributeMask<10>()
669   Ветка 11
669     Возвращает TGetBlendStateFromAttributeMask<11>()
670   Ветка 12
670     Возвращает TGetBlendStateFromAttributeMask<12>()
671   Ветка 13
671     Возвращает TGetBlendStateFromAttributeMask<13>()
672   Ветка 14
672     Возвращает TGetBlendStateFromAttributeMask<14>()
673   Ветка 15
673     Возвращает TGetBlendStateFromAttributeMask<15>()
674   Ветка 16
674     Возвращает TGetBlendStateFromAttributeMask<16>()
675   Ветка 17
675     Возвращает TGetBlendStateFromAttributeMask<17>()
676   Ветка 18
676     Возвращает TGetBlendStateFromAttributeMask<18>()
677   Ветка 19
677     Возвращает TGetBlendStateFromAttributeMask<19>()
678   Ветка 20
678     Возвращает TGetBlendStateFromAttributeMask<20>()
679   Ветка 21
679     Возвращает TGetBlendStateFromAttributeMask<21>()
680   Ветка 22
680     Возвращает TGetBlendStateFromAttributeMask<22>()
681   Ветка 23
681     Возвращает TGetBlendStateFromAttributeMask<23>()
682   Ветка 24
682     Возвращает TGetBlendStateFromAttributeMask<24>()
683   Ветка 25
683     Возвращает TGetBlendStateFromAttributeMask<25>()
684   Ветка 26
684     Возвращает TGetBlendStateFromAttributeMask<26>()
685   Ветка 27
685     Возвращает TGetBlendStateFromAttributeMask<27>()
686   Ветка 28
686     Возвращает TGetBlendStateFromAttributeMask<28>()
687   Ветка 29
687     Возвращает TGetBlendStateFromAttributeMask<29>()
688   Ветка 30
688     Возвращает TGetBlendStateFromAttributeMask<30>()
689   Ветка default
689     Возвращает TGetBlendStateFromAttributeMask<31>()
```

<a id="sym-1546105"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 694 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular, Parameters.Platform)
```

<a id="sym-1546106"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 699 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 699–702

```
701 Вызывает OutEnvironment.SetDefine(TEXT("OUT_BASECOLOR_NORMAL_SPECULAR"), 1)
```

<a id="sym-1546107"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 704 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalSpecular::GetBlendState(uint8 OutputAttributeMask)
```

Возвращает результат GetBlendStateImpl с аргументами OutputAttributeMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает GetBlendStateImpl(OutputAttributeMask)
```

<a id="sym-1546108"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetColorMaskFromAttributeMask

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 715 · function

```
EColorWriteMask RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetColorMaskFromAttributeMask(uint8 AttributeMask,uint8 RenderTargetIndex)
```

AST · строки 715–736

```
718 Объявляет — const EColorWriteMask AttributeMasks[][2] = { { CW_RGBA, CW_NONE}, // BaseColor { CW_NONE, EColorWriteMask(CW_RED| CW_BLUE | CW_ALPHA)}, // Normal { CW_NONE, EColorWriteMask(CW_GREEN | CW_ALPHA)}, // Roughness { CW_NONE, CW_NONE}, // Specular { CW_NONE, CW_NONE}, // Mask };
727 Объявляет — EColorWriteMask ColorWriteMask = CW_NONE;
728 Цикл — for (int32 i = 0; i < 5; ++i)
730   Если (AttributeMask & (1 << i))
732     Записывает в ColorWriteMask значение EColorWriteMask(ColorWriteMask | AttributeMasks[i][RenderTargetIndex])
735 Возвращает ColorWriteMask
```

<a id="sym-1546109"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::TGetBlendStateFromAttributeMask

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 739 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::TGetBlendStateFromAttributeMask()
```

AST · строки 739–745

```
741 Возвращает TStaticBlendState< GetColorMaskFromAttributeMask(AttributeMask, 0), BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One, // normal XY is stored in R and B channels, and the Sign of Z is considered always positive GetColorMaskFromAttributeMask(AttributeMask, 1), BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
```

<a id="sym-1546110"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetBlendStateImpl

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 747 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetBlendStateImpl(uint8 AttributeMask)
```

AST · строки 747–784

```
750 Выбор ветви — switch (AttributeMask & 0x1f)
752   Ветка 1
752     Возвращает TGetBlendStateFromAttributeMask<1>()
753   Ветка 2
753     Возвращает TGetBlendStateFromAttributeMask<2>()
754   Ветка 3
754     Возвращает TGetBlendStateFromAttributeMask<3>()
755   Ветка 4
755     Возвращает TGetBlendStateFromAttributeMask<4>()
756   Ветка 5
756     Возвращает TGetBlendStateFromAttributeMask<5>()
757   Ветка 6
757     Возвращает TGetBlendStateFromAttributeMask<6>()
758   Ветка 7
758     Возвращает TGetBlendStateFromAttributeMask<7>()
759   Ветка 8
759     Возвращает TGetBlendStateFromAttributeMask<8>()
760   Ветка 9
760     Возвращает TGetBlendStateFromAttributeMask<9>()
761   Ветка 10
761     Возвращает TGetBlendStateFromAttributeMask<10>()
762   Ветка 11
762     Возвращает TGetBlendStateFromAttributeMask<11>()
763   Ветка 12
763     Возвращает TGetBlendStateFromAttributeMask<12>()
764   Ветка 13
764     Возвращает TGetBlendStateFromAttributeMask<13>()
765   Ветка 14
765     Возвращает TGetBlendStateFromAttributeMask<14>()
766   Ветка 15
766     Возвращает TGetBlendStateFromAttributeMask<15>()
767   Ветка 16
767     Возвращает TGetBlendStateFromAttributeMask<16>()
768   Ветка 17
768     Возвращает TGetBlendStateFromAttributeMask<17>()
769   Ветка 18
769     Возвращает TGetBlendStateFromAttributeMask<18>()
770   Ветка 19
770     Возвращает TGetBlendStateFromAttributeMask<19>()
771   Ветка 20
771     Возвращает TGetBlendStateFromAttributeMask<20>()
772   Ветка 21
772     Возвращает TGetBlendStateFromAttributeMask<21>()
773   Ветка 22
773     Возвращает TGetBlendStateFromAttributeMask<22>()
774   Ветка 23
774     Возвращает TGetBlendStateFromAttributeMask<23>()
775   Ветка 24
775     Возвращает TGetBlendStateFromAttributeMask<24>()
776   Ветка 25
776     Возвращает TGetBlendStateFromAttributeMask<25>()
777   Ветка 26
777     Возвращает TGetBlendStateFromAttributeMask<26>()
778   Ветка 27
778     Возвращает TGetBlendStateFromAttributeMask<27>()
779   Ветка 28
779     Возвращает TGetBlendStateFromAttributeMask<28>()
780   Ветка 29
780     Возвращает TGetBlendStateFromAttributeMask<29>()
781   Ветка 30
781     Возвращает TGetBlendStateFromAttributeMask<30>()
782   Ветка default
782     Возвращает TGetBlendStateFromAttributeMask<31>()
```

<a id="sym-1546111"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 787 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness, Parameters.Platform)
```

<a id="sym-1546112"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 792 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 792–795

```
794 Вызывает OutEnvironment.SetDefine(TEXT("OUT_BASECOLOR_NORMAL_ROUGHNESS"), 1)
```

<a id="sym-1546113"></a>

## RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 796 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_BaseColorNormalRoughness::GetBlendState(uint8 OutputAttributeMask)
```

Возвращает результат GetBlendStateImpl с аргументами OutputAttributeMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–799

```
798 Возвращает GetBlendStateImpl(OutputAttributeMask)
```

<a id="sym-1546114"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Mask4::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 806 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_Mask4::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::Mask4, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–809

```
808 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::Mask4, Parameters.Platform)
```

<a id="sym-1546115"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Mask4::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 811 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_Mask4::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 811–814

```
813 Вызывает OutEnvironment.SetDefine(TEXT("OUT_MASK4"), 1)
```

<a id="sym-1546116"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Mask4::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 816 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_Mask4::GetBlendState(uint8 OutputAttributeMask)
```

AST · строки 816–821

```
818 Возвращает TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One, CW_RED, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One >::GetRHI()
```

<a id="sym-1546117"></a>

## RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 828 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::WorldHeight, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::WorldHeight, Parameters.Platform)
```

<a id="sym-1546118"></a>

## RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 833 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 833–837

```
835 Вызывает OutEnvironment.SetDefine(TEXT("OUT_WORLDHEIGHT"), 1)
836 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_R32_FLOAT)
```

<a id="sym-1546119"></a>

## RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 839 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_WorldHeight::GetBlendState(uint8 OutputAttributeMask)
```

AST · строки 839–842

```
841 Возвращает TStaticBlendState< CW_RED, BO_Max, BF_One, BF_One, BO_Add, BF_One, BF_One >::GetRHI()
```

<a id="sym-1546120"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Displacement::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 849 · function

```
bool RuntimeVirtualTexture::FMaterialPolicy_Displacement::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат RuntimeVirtualTexture::IsMaterialTypeSupported с аргументами ERuntimeVirtualTextureMaterialType::Displacement, Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает RuntimeVirtualTexture::IsMaterialTypeSupported(ERuntimeVirtualTextureMaterialType::Displacement, Parameters.Platform)
```

<a id="sym-1546121"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Displacement::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 854 · function

```
void RuntimeVirtualTexture::FMaterialPolicy_Displacement::ModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 854–858

```
856 Вызывает OutEnvironment.SetDefine(TEXT("OUT_DISPLACEMENT"), 1)
857 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
```

<a id="sym-1546122"></a>

## RuntimeVirtualTexture::FMaterialPolicy_Displacement::GetBlendState

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 860 · function

```
FRHIBlendState * RuntimeVirtualTexture::FMaterialPolicy_Displacement::GetBlendState(uint8 OutputAttributeMask)
```

AST · строки 860–863

```
862 Возвращает TStaticBlendState< CW_RED, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One >::GetRHI()
```

<a id="sym-1546123"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 872 · prototype

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::DECLARE_SHADER_TYPE(FShader_VirtualTextureMaterialDraw_VS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1546124"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::FShader_VirtualTextureMaterialDraw_VS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 874 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::FShader_VirtualTextureMaterialDraw_VS()
```

AST · строки 874–875

```
875 Пустое тело функции.
```

<a id="sym-1546125"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::FShader_VirtualTextureMaterialDraw_VS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 877 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::FShader_VirtualTextureMaterialDraw_VS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 877–879

```
878 Инициализирует — : FShader_VirtualTextureMaterialDraw(Initializer)
879 Пустое тело функции.
```

<a id="sym-1546126"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 881 · function

```
bool RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 881–884

```
883 Возвращает FShader_VirtualTextureMaterialDraw::ShouldCompilePermutation(Parameters) && MaterialPolicy::ShouldCompilePermutation(Parameters)
```

<a id="sym-1546127"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 886 · function

```
void RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_VS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 886–890

```
888 Вызывает FShader_VirtualTextureMaterialDraw::ModifyCompilationEnvironment(Parameters, OutEnvironment)
889 Вызывает MaterialPolicy::ModifyCompilationEnvironment(OutEnvironment)
```

<a id="sym-1546128"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 898 · prototype

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::DECLARE_SHADER_TYPE(FShader_VirtualTextureMaterialDraw_PS<MaterialPolicy>,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1546129"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::FShader_VirtualTextureMaterialDraw_PS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 900 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::FShader_VirtualTextureMaterialDraw_PS()
```

AST · строки 900–901

```
901 Пустое тело функции.
```

<a id="sym-1546130"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::FShader_VirtualTextureMaterialDraw_PS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 903 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::FShader_VirtualTextureMaterialDraw_PS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 903–905

```
904 Инициализирует — : FShader_VirtualTextureMaterialDraw(Initializer)
905 Пустое тело функции.
```

<a id="sym-1546131"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 907 · function

```
void RuntimeVirtualTexture::FShader_VirtualTextureMaterialDraw_PS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 907–911

```
909 Вызывает FShader_VirtualTextureMaterialDraw::ModifyCompilationEnvironment(Parameters, OutEnvironment)
910 Вызывает MaterialPolicy::ModifyCompilationEnvironment(OutEnvironment)
```

<a id="sym-1546132"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 922 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_BaseColor,BaseColor)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546133"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 923 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_BaseColorNormalRoughness,BaseColorNormalRoughness)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546134"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 924 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_BaseColorNormalSpecular,BaseColorNormalSpecular)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546135"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 925 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_Mask4,Mask4)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546136"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 926 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_WorldHeight,WorldHeight)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546137"></a>

## RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 927 · prototype

```
RuntimeVirtualTexture::IMPLEMENT_VIRTUALTEXTURE_SHADER_TYPE(FMaterialPolicy_Displacement,Displacement)
```

[Одноимённые определения макроса](macros.md#macro-681)

<a id="sym-1546138"></a>

## RuntimeVirtualTexture::FRenderGraphSetup::SetupRenderTargetsInfo

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 932 · function

```
void RuntimeVirtualTexture::FRenderGraphSetup::SetupRenderTargetsInfo(ERuntimeVirtualTextureMaterialType MaterialType,ERHIFeatureLevel::Type FeatureLevel,bool bLQFormat,FGraphicsPipelineRenderTargetsInfo & RenderTargetsInfo)
```

AST · строки 932–970

```
934 Объявляет — const ETextureCreateFlags RTCreateFlags = TexCreate_RenderTargetable | TexCreate_ShaderResource;
935 Объявляет — const ETextureCreateFlags RTSrgbFlags = TexCreate_SRGB;
937 Выбор ветви — switch (MaterialType)
939   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
940     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags | RTSrgbFlags, RenderTargetsInfo)
941     Выходит из ближайшего цикла или switch — break;
942   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
943     Вызывает AddRenderTargetInfo(bLQFormat ? PF_R5G6B5_UNORM : PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
944     Вызывает AddRenderTargetInfo(bLQFormat ? PF_R5G6B5_UNORM : PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
945     Выходит из ближайшего цикла или switch — break;
946   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
947     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags | RTSrgbFlags, RenderTargetsInfo)
948     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
949     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
950     Выходит из ближайшего цикла или switch — break;
951   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
952     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags | RTSrgbFlags, RenderTargetsInfo)
953     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
954     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
955     Выходит из ближайшего цикла или switch — break;
956   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
957     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags | RTSrgbFlags, RenderTargetsInfo)
958     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
959     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
960     Выходит из ближайшего цикла или switch — break;
961   Ветка ERuntimeVirtualTextureMaterialType::Mask4
962     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
963     Вызывает AddRenderTargetInfo(PF_B8G8R8A8, RTCreateFlags, RenderTargetsInfo)
964     Выходит из ближайшего цикла или switch — break;
965   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
966   Ветка ERuntimeVirtualTextureMaterialType::Displacement
967     Вызывает AddRenderTargetInfo(PF_G16, RTCreateFlags, RenderTargetsInfo)
968     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1546139"></a>

## RuntimeVirtualTexture::FRenderGraphSetup::FInitDesc::FInitDesc

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 984 · function

```
RuntimeVirtualTexture::FRenderGraphSetup::FInitDesc::FInitDesc(FRenderPageBatchDesc const & InDesc)
```

AST · строки 984–996

```
986 Вызывает check(InDesc.SceneRenderer != nullptr && InDesc.SceneRenderer->GetScene() != nullptr)
987 Записывает в FeatureLevel значение InDesc.SceneRenderer->GetScene()->GetFeatureLevel()
988 Записывает в MaterialType значение InDesc.MaterialType
989 Записывает в PageCount значение InDesc.NumPageDescs
990 Записывает в TextureSize значение InDesc.PageDescs[0].DestRect[0].Size()
991 Вызывает OutputTargets.Add(InDesc.Targets[0].PooledRenderTarget)
992 Вызывает OutputTargets.Add(InDesc.Targets[1].PooledRenderTarget)
993 Вызывает OutputTargets.Add(InDesc.Targets[2].PooledRenderTarget)
994 Записывает в bClearTextures значение InDesc.bClearTextures
995 Записывает в bIsThumbnails значение InDesc.bIsThumbnails
```

<a id="sym-1546140"></a>

## RuntimeVirtualTexture::FRenderGraphSetup::CreateTextureDesc

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1000 · function

```
FRDGTextureDesc RuntimeVirtualTexture::FRenderGraphSetup::CreateTextureDesc(FIntPoint Size,EPixelFormat Format,FClearValueBinding ClearValue,ETextureCreateFlags Flags,uint16 ArraySize)
```

AST · строки 1000–1010

```
1002 Если (ArraySize > 1)
1004   Возвращает FRDGTextureDesc::Create2DArray(Size, Format, ClearValue, Flags | TexCreate_TargetArraySlicesIndependently, ArraySize)
1006 Иначе
1008   Возвращает FRDGTextureDesc::Create2D(Size, Format, ClearValue, Flags)
```

<a id="sym-1546141"></a>

## RuntimeVirtualTexture::FRenderGraphSetup::CreateTextureSRV

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1013 · function

```
FRDGTextureSRVRef RuntimeVirtualTexture::FRenderGraphSetup::CreateTextureSRV(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture,int32 ArraySlice)
```

AST · строки 1013–1024

```
1015 Если (Texture == nullptr)
1017   Возвращает nullptr
1019 Если (ArraySlice >= 0)
1021   Возвращает GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForSlice(Texture, ArraySlice))
1023 Возвращает GraphBuilder.CreateSRV(Texture)
```

<a id="sym-1546142"></a>

## RuntimeVirtualTexture::FRenderGraphSetup::Init

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1027 · function

```
void RuntimeVirtualTexture::FRenderGraphSetup::Init(FRDGBuilder & GraphBuilder,FInitDesc const & Desc)
```

AST · строки 1027–1306

```
1029 Объявляет — const EPixelFormat OutputFormat0 = Desc.OutputTargets[0].IsValid() ? Desc.OutputTargets[0]->GetRHI()->GetFormat() : PF_Unknown;
1031 Записывает в bRenderPass значение OutputFormat0 != PF_Unknown
1032 Записывает в bCopyThumbnailPass значение bRenderPass && Desc.bIsThumbnails
1033 Объявляет — const bool bCompressedFormat = GPixelFormats[OutputFormat0].BlockSizeX == 4 && GPixelFormats[OutputFormat0].BlockSizeY == 4;
1034 Объявляет — const bool bLQFormat = OutputFormat0 == PF_R5G6B5_UNORM;
1035 Записывает в bCompressPass значение bRenderPass && !bCopyThumbnailPass && bCompressedFormat
1036 Записывает в bCopyPass значение bRenderPass && !bCopyThumbnailPass && !bCompressPass && (Desc.MaterialType == ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular || Desc.MaterialType == ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg || Desc.MaterialType == ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg || Desc.MaterialType == ERuntimeVirtualTextureMaterialType::Mask4)
1040 Записывает в bDirectAliasing значение bCompressedFormat && GRHISupportsUAVFormatAliasing && CVarVTDirectCompress.GetValueOnRenderThread() != 0
1044 Объявляет — const ERDGTextureFlags ExternalTextureFlags = ERDGTextureFlags::ForceImmediateFirstBarrier;
1049 Объявляет — const ETextureCreateFlags RTNoClearHackFlags = TexCreate_NoFastClear | TexCreate_Shared;
1051 Объявляет — const ETextureCreateFlags RTClearFlags = Desc.bClearTextures ? TexCreate_None : RTNoClearHackFlags;
1052 Объявляет — const ETextureCreateFlags RTCreateFlags = TexCreate_RenderTargetable | TexCreate_ShaderResource | RTClearFlags;
1053 Объявляет — const ETextureCreateFlags RTSrgbFlags = TexCreate_SRGB;
1055 Объявляет — const EPixelFormat Compressed64BitFormat = UseRGBA16(GMaxRHIShaderPlatform) ? PF_R16G16B16A16_UINT : PF_R32G32_UINT;
1056 Объявляет — const EPixelFormat Compressed128BitFormat = PF_R32G32B32A32_UINT;
1058 Объявляет — const int32 PageCount = Desc.PageCount;
1060 Выбор ветви — switch (Desc.MaterialType)
1062   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
1063     Если (bRenderPass)
1065       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("RenderTexture0"))
1067     Если (bCompressPass)
1069       Если (bDirectAliasing)
1071         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1072         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed64BitFormat))
1073         Записывает в OutputAlias0 значение nullptr
1075       Иначе
1077         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed64BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1078         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1081     Если (bCopyThumbnailPass)
1083       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("CopyTexture0"))
1085     Выходит из ближайшего цикла или switch — break;
1086   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
1087     Если (bRenderPass)
1089       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, bLQFormat ? PF_R5G6B5_UNORM : PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture0"))
1090       Записывает в OutputAlias1 значение RenderTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, bLQFormat ? PF_R5G6B5_UNORM : PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture1"))
1092     Если (bCompressPass)
1094       Если (bDirectAliasing)
1096         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1097         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed64BitFormat))
1098         Записывает в CompressTexture1 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[1], ExternalTextureFlags)
1099         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1, 0, Compressed128BitFormat))
1100         Записывает в OutputAlias0 значение OutputAlias1 = nullptr
1102       Иначе
1104         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed64BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1105         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1106         Записывает в OutputAlias1 значение CompressTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture1"))
1107         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1))
1110     Если (bCopyThumbnailPass)
1112       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, bLQFormat ? PF_R5G6B5_UNORM : PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1113       Записывает в OutputAlias1 значение nullptr
1115     Выходит из ближайшего цикла или switch — break;
1116   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
1117     Если (bRenderPass)
1119       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("RenderTexture0"))
1120       Записывает в RenderTexture1 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture1"))
1121       Записывает в RenderTexture2 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture2"))
1123     Если (bCompressPass)
1125       Если (bDirectAliasing)
1127         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1128         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed128BitFormat))
1129         Записывает в CompressTexture1 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[1], ExternalTextureFlags)
1130         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1, 0, Compressed128BitFormat))
1131         Записывает в OutputAlias0 значение OutputAlias1 = nullptr
1133       Иначе
1135         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1136         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1137         Записывает в OutputAlias1 значение CompressTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture1"))
1138         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1))
1141     Если (bCopyPass)
1143       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("CopyTexture0"))
1144       Записывает в OutputAlias1 значение CopyTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture1"))
1146     Если (bCopyThumbnailPass)
1148       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("CopyTexture0"))
1150     Выходит из ближайшего цикла или switch — break;
1151   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
1152     Если (bRenderPass)
1154       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("RenderTexture0"))
1155       Записывает в RenderTexture1 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture1"))
1156       Записывает в RenderTexture2 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture2"))
1158     Если (bCompressPass)
1160       Если (bDirectAliasing)
1162         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1163         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed128BitFormat))
1164         Записывает в CompressTexture1 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[1], ExternalTextureFlags)
1165         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1, 0, Compressed128BitFormat))
1166         Записывает в CompressTexture2 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[2], ExternalTextureFlags)
1167         Записывает в CompressTextureUAV2_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture2, 0, Compressed64BitFormat))
1169         Записывает в OutputAlias0 значение OutputAlias1 = OutputAlias2 = nullptr
1171       Иначе
1173         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1174         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1175         Записывает в OutputAlias1 значение CompressTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture1"))
1176         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1))
1177         Записывает в OutputAlias2 значение CompressTexture2 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed64BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture2"))
1178         Записывает в CompressTextureUAV2_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture2))
1181     Если (bCopyPass)
1183       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1184       Записывает в OutputAlias1 значение CopyTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture1"))
1185       Записывает в OutputAlias2 значение CopyTexture2 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture2"))
1187     Если (bCopyThumbnailPass)
1189       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("CopyTexture0"))
1191     Выходит из ближайшего цикла или switch — break;
1192   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
1193     Если (bRenderPass)
1195       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("RenderTexture0"))
1196       Записывает в RenderTexture1 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture1"))
1197       Записывает в RenderTexture2 значение GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::DefaultNormal8Bit, RTCreateFlags, PageCount), TEXT("RenderTexture2"))
1199     Если (bCompressPass)
1201       Если (bDirectAliasing)
1203         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1204         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed128BitFormat))
1205         Записывает в CompressTexture1 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[1], ExternalTextureFlags)
1206         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1, 0, Compressed128BitFormat))
1207         Записывает в CompressTexture2 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[2], ExternalTextureFlags)
1208         Записывает в CompressTextureUAV2_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture2, 0, Compressed128BitFormat))
1210         Записывает в OutputAlias0 значение OutputAlias1 = OutputAlias2 = nullptr
1212       Иначе
1214         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1215         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1216         Записывает в OutputAlias1 значение CompressTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture1"))
1217         Записывает в CompressTextureUAV1_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture1))
1218         Записывает в OutputAlias2 значение CompressTexture2 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture2"))
1219         Записывает в CompressTextureUAV2_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture2))
1222     Если (bCopyPass)
1224       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1225       Записывает в OutputAlias1 значение CopyTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture1"))
1226       Записывает в OutputAlias2 значение CopyTexture2 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture2"))
1228     Если (bCopyThumbnailPass)
1230       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags | RTSrgbFlags, PageCount), TEXT("CopyTexture0"))
1232     Выходит из ближайшего цикла или switch — break;
1233   Ветка ERuntimeVirtualTextureMaterialType::Mask4
1234     Если (bRenderPass)
1236       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture0"))
1237       Записывает в OutputAlias1 значение RenderTexture1 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture1"))
1239     Если (bCompressPass)
1241       Если (bDirectAliasing)
1243         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1244         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed128BitFormat))
1245         Записывает в OutputAlias0 значение nullptr
1247       Иначе
1249         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed128BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1250         Записывает в CompressTextureUAV0_128bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1253     Если (bCopyPass || bCopyThumbnailPass)
1255       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1257     Выходит из ближайшего цикла или switch — break;
1258   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
1259     Если (bRenderPass)
1261       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_G16, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture0"))
1263     Если (bCopyThumbnailPass)
1265       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1267     Выходит из ближайшего цикла или switch — break;
1268   Ветка ERuntimeVirtualTextureMaterialType::Displacement
1269     Если (bRenderPass)
1271       Записывает в OutputAlias0 значение RenderTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_G16, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("RenderTexture0"))
1273     Если (bCompressPass)
1275       Если (bDirectAliasing)
1277         Записывает в CompressTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1278         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0, 0, Compressed64BitFormat))
1279         Записывает в OutputAlias0 значение nullptr
1281       Иначе
1283         Записывает в OutputAlias0 значение CompressTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize / 4, Compressed64BitFormat, FClearValueBinding::None, TexCreate_UAV, PageCount), TEXT("CompressTexture0"))
1284         Записывает в CompressTextureUAV0_64bit значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CompressTexture0))
1287     Если (bCopyThumbnailPass)
1289       Записывает в OutputAlias0 значение CopyTexture0 = GraphBuilder.CreateTexture(CreateTextureDesc(Desc.TextureSize, PF_B8G8R8A8, FClearValueBinding::Black, RTCreateFlags, PageCount), TEXT("CopyTexture0"))
1291     Выходит из ближайшего цикла или switch — break;
1294 Если (OutputAlias0 && Desc.OutputTargets[0])
1296   Записывает в TargetTexture0 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[0], ExternalTextureFlags)
1298 Если (OutputAlias1 && Desc.OutputTargets[1])
1300   Записывает в TargetTexture1 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[1], ExternalTextureFlags)
1302 Если (OutputAlias2 && Desc.OutputTargets[2])
1304   Записывает в TargetTexture2 значение GraphBuilder.RegisterExternalTexture(Desc.OutputTargets[2], ExternalTextureFlags)
```

<a id="sym-1546143"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::FRuntimeVirtualTextureMeshProcessor

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1360 · function

```
RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::FRuntimeVirtualTextureMeshProcessor(const FScene * InScene,ERHIFeatureLevel::Type InFeatureLevel,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1360–1364

```
1361 Инициализирует — : FMeshPassProcessor(EMeshPass::VirtualTexture, InScene, InFeatureLevel, InView, InDrawListContext)
1363 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
```

<a id="sym-1546144"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1367 · function

```
bool RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

AST · строки 1367–1401

```
1375 Объявляет — const uint8 OutputAttributeMask = Material->IsDefaultMaterial() ? 0xff : Material->GetRuntimeVirtualTextureOutputAttibuteMask_RenderThread();
1377 Если (OutputAttributeMask != 0)
1379   Выбор ветви — switch ((ERuntimeVirtualTextureMaterialType)MeshBatch.RuntimeVirtualTextureMaterialType)
1381     Ветка ERuntimeVirtualTextureMaterialType::BaseColor
1382       Возвращает Process<FMaterialPolicy_BaseColor>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1383     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
1384       Возвращает Process<FMaterialPolicy_BaseColorNormalRoughness>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1385     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
1386     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
1387     Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
1388       Возвращает Process<FMaterialPolicy_BaseColorNormalSpecular>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1389     Ветка ERuntimeVirtualTextureMaterialType::Mask4
1390       Возвращает Process<FMaterialPolicy_Mask4>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1391     Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
1392       Возвращает Process<FMaterialPolicy_WorldHeight>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1393     Ветка ERuntimeVirtualTextureMaterialType::Displacement
1394       Возвращает Process<FMaterialPolicy_Displacement>(MeshBatch, BatchElementMask, StaticMeshId, OutputAttributeMask, PrimitiveSceneProxy, *MaterialRenderProxy, *Material)
1395     Ветка default
1396       Выходит из ближайшего цикла или switch — break;
1400 Возвращает true
```

<a id="sym-1546145"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::Process

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1404 · function

```
bool RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,uint8 OutputAttributeMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource)
```

AST · строки 1404–1461

```
1413 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
1415 Объявляет — TMeshProcessorShaders< FShader_VirtualTextureMaterialDraw_VS< MaterialPolicy >, FShader_VirtualTextureMaterialDraw_PS< MaterialPolicy > > VirtualTexturePassShaders;
1419 Объявляет — FMaterialShaderTypes ShaderTypes;
1420 Вызывает ShaderTypes.AddShaderType<FShader_VirtualTextureMaterialDraw_VS< MaterialPolicy>>()
1421 Вызывает ShaderTypes.AddShaderType<FShader_VirtualTextureMaterialDraw_PS< MaterialPolicy>>()
1423 Объявляет — FMaterialShaders Shaders;
1424 Если (!MaterialResource.TryGetShaders(ShaderTypes, VertexFactory->GetType(), Shaders))
1426   Возвращает false
1429 Вызывает Shaders.TryGetVertexShader(VirtualTexturePassShaders.VertexShader)
1430 Вызывает Shaders.TryGetPixelShader(VirtualTexturePassShaders.PixelShader)
1432 Вызывает DrawRenderState.SetBlendState(MaterialPolicy::GetBlendState(OutputAttributeMask))
1434 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
1435 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(MaterialResource, OverrideSettings);
1436 Объявляет — ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(MaterialResource, OverrideSettings);
1438 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
1439 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
1441 Объявляет — FMeshDrawCommandSortKey SortKey;
1442 Записывает в SortKey.Translucent.MeshIdInPrimitive значение MeshBatch.MeshIdInPrimitive
1443 Записывает в SortKey.Translucent.Distance значение 0
1444 Записывает в SortKey.Translucent.Priority значение (uint16)((int32)PrimitiveSceneProxy->GetTranslucencySortPriority() - (int32)SHRT_MIN)
1446 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, DrawRenderState, VirtualTexturePassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
1460 Возвращает true
```

<a id="sym-1546146"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::CollectPSOInitializersInternal

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1464 · function

```
void RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::CollectPSOInitializersInternal(const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FMaterial & RESTRICT MaterialResource,const ERasterizerFillMode & MeshFillMode,const ERasterizerCullMode & MeshCullMode,uint8 OutputAttributeMask,ERuntimeVirtualTextureMaterialType MaterialType,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1464–1507

```
1473 Объявляет — FMaterialShaderTypes ShaderTypes;
1474 Вызывает ShaderTypes.AddShaderType<FShader_VirtualTextureMaterialDraw_VS< MaterialPolicy>>()
1475 Вызывает ShaderTypes.AddShaderType<FShader_VirtualTextureMaterialDraw_PS< MaterialPolicy>>()
1476 Объявляет — FMaterialShaders Shaders;
1477 Если (!MaterialResource.TryGetShaders(ShaderTypes, VertexFactoryData.VertexFactoryType, Shaders))
1479   Завершает вызов без значения
1482 Объявляет — TMeshProcessorShaders< FShader_VirtualTextureMaterialDraw_VS< MaterialPolicy >, FShader_VirtualTextureMaterialDraw_PS< MaterialPolicy > > VirtualTexturePassShaders;
1485 Вызывает Shaders.TryGetVertexShader(VirtualTexturePassShaders.VertexShader)
1486 Вызывает Shaders.TryGetPixelShader(VirtualTexturePassShaders.PixelShader)
1488 Объявляет — FMeshPassProcessorRenderState PSODrawRenderState(DrawRenderState);
1489 Вызывает PSODrawRenderState.SetBlendState(MaterialPolicy::GetBlendState(OutputAttributeMask))
1491 Объявляет — const bool bLQQuality = false;
1492 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
1493 Записывает в RenderTargetsInfo.NumSamples значение 1
1494 Вызывает FRenderGraphSetup::SetupRenderTargetsInfo(MaterialType, FeatureLevel, bLQQuality, RenderTargetsInfo)
1495 Вызывает AddGraphicsPipelineStateInitializer( VertexFactoryData, MaterialResource, PSODrawRenderState, RenderTargetsInfo, VirtualTexturePassShaders, MeshFillMode, MeshCullMode, PT_TriangleList, EMeshPassFeatures::Default, true /*bRequired*/, PSOInitializers)
```

<a id="sym-1546147"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1510 · function

```
void RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 1510–1529

```
1512 Если (MeshBatch.bRenderToVirtualTexture)
1514   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
1515   Цикл с условием — while (MaterialRenderProxy)
1517     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
1518     Если (Material && Material->GetRenderingThreadShaderMap())
1520       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, MaterialRenderProxy, Material))
1522         Выходит из ближайшего цикла или switch — break;
1526     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1546148"></a>

## RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::CollectPSOInitializers

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1531 · function

```
void RuntimeVirtualTexture::FRuntimeVirtualTextureMeshProcessor::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1531–1562

```
1538 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
1539 Если (!UseVirtualTexturing(ShaderPlatform))
1541   Завершает вызов без значения
1544 Объявляет — const uint8 OutputAttributeMask = Material.IsDefaultMaterial() ? 0xff : Material.GetRuntimeVirtualTextureOutputAttibuteMask_GameThread();
1546 Если (OutputAttributeMask != 0)
1548   Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(PreCacheParams);
1549   Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
1550   Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
1555   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_BaseColor>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::BaseColor, PSOInitializers)
1556   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_BaseColorNormalRoughness>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness, PSOInitializers)
1557   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_BaseColorNormalSpecular>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular, PSOInitializers)
1558   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_Mask4>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::BaseColor, PSOInitializers)
1559   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_WorldHeight>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::WorldHeight, PSOInitializers)
1560   Вызывает CollectPSOInitializersInternal<FMaterialPolicy_Displacement>(VertexFactoryData, Material, MeshFillMode, MeshCullMode, OutputAttributeMask, ERuntimeVirtualTextureMaterialType::Displacement, PSOInitializers)
```

<a id="sym-1546149"></a>

## RuntimeVirtualTexture::FDynamicMeshCollector::FDynamicMeshCollector

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1572 · function

```
RuntimeVirtualTexture::FDynamicMeshCollector::FDynamicMeshCollector(FRHICommandList & RHICmdList,FSceneRenderingBulkObjectAllocator & Allocator,FScene * Scene,FViewInfo * View)
```

AST · строки 1572–1593

```
1573 Инициализирует — : View(View) , Scene(Scene) , Collector(GMaxRHIFeatureLevel, Allocator)
1577 Вызывает DynamicVertexBuffer.Init(RHICmdList)
1578 Вызывает DynamicIndexBuffer.Init(RHICmdList)
1579 Вызывает Collector.Start(RHICmdList, DynamicVertexBuffer, DynamicIndexBuffer, RuntimeVirtualReadBuffer)
1582 Если (Scene->GPUScene.IsEnabled())
1584   Записывает в View->DynamicPrimitiveCollector значение FGPUScenePrimitiveCollector(Scene->GPUScene.GetCurrentDynamicContext())
1587 Вызывает Collector.AddViewMeshArrays( View, &MeshBatchAndRelevances, &SimpleElements, &View->DynamicPrimitiveCollector )
```

<a id="sym-1546150"></a>

## RuntimeVirtualTexture::FDynamicMeshCollector::Submit

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1596 · function

```
void RuntimeVirtualTexture::FDynamicMeshCollector::Submit(FRDGBuilder & GraphBuilder,FRuntimeVirtualTextureMeshProcessor & Processor,ERuntimeVirtualTextureMaterialType MaterialType)
```

AST · строки 1596–1623

```
1598 Вызывает Collector.Finish()
1599 Вызывает DynamicVertexBuffer.Commit()
1600 Вызывает DynamicIndexBuffer.Commit()
1602 Если (Scene->GPUScene.IsEnabled())
1604   Вызывает View->DynamicPrimitiveCollector.Commit()
1608 Если (MeshBatchAndRelevances.IsEmpty())
1610   Завершает вызов без значения
1613 Вызывает Scene->GPUScene.UploadDynamicPrimitiveShaderDataForView(GraphBuilder, *View)
1616 Перебор — for (FMeshBatchAndRelevance& MeshBatch : MeshBatchAndRelevances)
1618   Если (MeshBatch.Mesh->bRenderToVirtualTexture && MeshBatch.Mesh->RuntimeVirtualTextureMaterialType == static_cast<uint32>(MaterialType))
1620     Вызывает Processor.AddMeshBatch(*MeshBatch.Mesh, ~0ull, MeshBatch.PrimitiveSceneProxy)
```

<a id="sym-1546151"></a>

## RuntimeVirtualTexture::FDynamicMeshCollector::SetPrimitive

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1625 · function

```
void RuntimeVirtualTexture::FDynamicMeshCollector::SetPrimitive(FPrimitiveSceneProxy * Proxy,FHitProxyId HitProxyId)
```

Передаёт управление Collector.SetPrimitive с аргументами Proxy, HitProxyId. Сам вызов записан как отдельная инструкция.

AST · строки 1625–1628

```
1627 Вызывает Collector.SetPrimitive(Proxy, HitProxyId)
```

<a id="sym-1546152"></a>

## RuntimeVirtualTexture::FDynamicMeshCollector::GetCollector

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1630 · function

```
FMeshElementCollector & RuntimeVirtualTexture::FDynamicMeshCollector::GetCollector()
```

Границы Ctags · строки 1630–1633

```
1632 Возвращает Collector
```

<a id="sym-1546153"></a>

## RuntimeVirtualTexture::CreateRuntimeVirtualTexturePassProcessor

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1650 · function

```
FMeshPassProcessor * RuntimeVirtualTexture::CreateRuntimeVirtualTexturePassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1650–1653

```
1652 Возвращает new FRuntimeVirtualTextureMeshProcessor(Scene, FeatureLevel, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1546154"></a>

## RuntimeVirtualTexture::REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1655 · prototype

```
RuntimeVirtualTexture::REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(VirtualTexturePass,CreateRuntimeVirtualTexturePassProcessor,EShadingPath::Deferred,EMeshPass::VirtualTexture,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1546155"></a>

## RuntimeVirtualTexture::REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1656 · prototype

```
RuntimeVirtualTexture::REGISTER_MESHPASSPROCESSOR_AND_PSOCOLLECTOR(VirtualTexturePassMobile,CreateRuntimeVirtualTexturePassProcessor,EShadingPath::Mobile,EMeshPass::VirtualTexture,EMeshPassFlags::CachedMeshCommands)
```

[Одноимённые определения макроса](macros.md#macro-1721)

<a id="sym-1546156"></a>

## RuntimeVirtualTexture::GatherMeshesToDraw

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1660 · function

```
void RuntimeVirtualTexture::GatherMeshesToDraw(FDynamicPassMeshDrawListContext * DynamicMeshPassContext,FRDGBuilder & GraphBuilder,FScene * Scene,FViewInfo * View,ERuntimeVirtualTextureMaterialType MaterialType,int32 RuntimeVirtualTextureId,uint8 vLevel,uint8 MaxLevel,bool bAllowCachedMeshDrawCommands)
```

AST с фрагментами · строки 1660–1790

```
1663 Объявляет — const FCachedPassMeshDrawList& SceneDrawList = Scene->CachedDrawLists[EMeshPass::VirtualTexture];
1666 Объявляет — FRuntimeVirtualTextureMeshProcessor MeshProcessor(Scene, Scene->GetFeatureLevel(), View, DynamicMeshPassContext);
1669 Объявляет — const float RcpWorldSize = 1.f / (View->ViewMatrices.GetClipToView().M[0][0]);
1670 Объявляет — const float WorldToPixel = View->ViewRect.Width() * RcpWorldSize;
1672 Объявляет — TArray<int32> PrimitiveIndices;
1673 Если (FRuntimeVirtualTextureSceneExtension const* SceneExtension = Scene->GetExtensionPtr<FRuntimeVirtualTextureSceneExtension>())
1675   Вызывает SceneExtension->GetPrimitivesForRuntimeVirtualTexture(Scene, RuntimeVirtualTextureId, PrimitiveIndices)
1679 Объявляет — FDynamicMeshCollector* DynamicCollector = nullptr;
1682 Объявляет — TArray<const FSceneView*> Views{View};
1684 Перебор — for (const int32 PrimitiveIndex : PrimitiveIndices)
1687   Объявляет — const FSphere SphereBounds = Scene->PrimitiveBounds[PrimitiveIndex].BoxSphereBounds.GetSphere();
1688   Если (!View->ViewFrustum.IntersectSphere(SphereBounds.Center, SphereBounds.W))
1690     Переходит к следующей итерации — continue;
1693   Операция — FPrimitiveSceneInfo* RESTRICT PrimitiveSceneInfo = Scene->Primitives[PrimitiveIndex]
1696   Объявляет — const FPrimitiveRuntimeVirtualTextureLodInfo LodInfo = PrimitiveSceneInfo->GetRuntimeVirtualTextureLodInfo();
1697   Если (LodInfo.CullMethod == 0)
1699     Если (MaxLevel - vLevel < LodInfo.CullValue)
1701       Переходит к следующей итерации — continue;
1704   Иначе
1707     Объявляет — int32 PixelCoverage = FMath::FloorToInt(2.f * SphereBounds.W * WorldToPixel);
1708     Если (PixelCoverage < (1 << LodInfo.CullValue))
1710       Переходит к следующей итерации — continue;
1714   Объявляет — FMeshDrawCommandPrimitiveIdInfo IdInfo = PrimitiveSceneInfo->GetMDCIdInfo();
1717   Объявляет — const float AreaRatio = 2.f * SphereBounds.W * RcpWorldSize;
1718   Объявляет — const int32 CurFirstLODIdx = PrimitiveSceneInfo->Proxy->GetCurrentFirstLODIdx_RenderThread();
1719   Объявляет — const int32 MinLODIdx = FMath::Max((int32)LodInfo.MinLod, CurFirstLODIdx);
1720   Объявляет — const int32 MaxLODIdx = FMath::Max((int32)LodInfo.MaxLod, CurFirstLODIdx);
1721   Объявляет — const int32 LodBias = (int32)LodInfo.LodBias - FPrimitiveRuntimeVirtualTextureLodInfo::LodBiasOffset;
1722   Объявляет — const int32 LodIndex = FMath::Clamp<int32>(LodBias - FMath::FloorToInt(FMath::Log2(AreaRatio)), MinLODIdx, MaxLODIdx);
1725   Цикл — for (int32 MeshIndex = 0; MeshIndex < PrimitiveSceneInfo->StaticMeshes.Num(); ++MeshIndex)
1727     Объявляет — FStaticMeshBatchRelevance const& StaticMeshRelevance = PrimitiveSceneInfo->StaticMeshRelevances[MeshIndex];
1728     Если (StaticMeshRelevance.bRenderToVirtualTexture && StaticMeshRelevance.GetLODIndex() == LodIndex && StaticMeshRelevance.RuntimeVirtualTextureMaterialType == (uint32)MaterialType)
1730       Объявляет — bool bCachedDraw = false;
1731       Если (bAllowCachedMeshDrawCommands && StaticMeshRelevance.bSupportsCachingMeshDrawCommands)
1734         Объявляет — const int32 StaticMeshCommandInfoIndex = StaticMeshRelevance.GetStaticMeshCommandInfoIndex(EMeshPass::VirtualTexture);
1735         Если (StaticMeshCommandInfoIndex >= 0)
1737           Объявляет — FCachedMeshDrawCommandInfo& CachedMeshDrawCommand = PrimitiveSceneInfo->StaticMeshCommandInfos[StaticMeshCommandInfoIndex];
1739           Объявляет — const FMeshDrawCommand* MeshDrawCommand = CachedMeshDrawCommand.StateBucketId >= 0 ? &Scene->CachedMeshDrawCommandStateBuckets[EMeshPass::VirtualTexture].GetByElementId(CachedMeshDrawCommand.StateBucketId).Key : &SceneDrawList.MeshDrawCommands[CachedMeshDrawCommand.CommandIndex];
1743           Объявляет — FVisibleMeshDrawCommand NewVisibleMeshDrawCommand;
1744           Вызывает NewVisibleMeshDrawCommand.Setup( MeshDrawCommand, IdInfo, CachedMeshDrawCommand.StateBucketId, CachedMeshDrawCommand.MeshFillMode, CachedMeshDrawCommand.MeshCullMode, CachedMeshDrawCommand.Flags, CachedMeshDrawCommand.SortKey, CachedMeshDrawCommand.CullingPayload, EMeshDrawCommandCullingPayloadFlags::NoScreenSizeCull)
1755           Вызывает DynamicMeshPassContext->AddVisibleMeshDrawCommand(NewVisibleMeshDrawCommand)
1756           Записывает в bCachedDraw значение true
1760       Если (!bCachedDraw)
1763         Объявляет — uint64 BatchElementMask = ~0ull;
1764         Вызывает MeshProcessor.AddMeshBatch(PrimitiveSceneInfo->StaticMeshes[MeshIndex], BatchElementMask, Scene->PrimitiveSceneProxies[PrimitiveIndex])
1771   Если (PrimitiveSceneInfo->StaticMeshes.IsEmpty())
1774     Если (!DynamicCollector)
1776       Записывает в DynamicCollector значение View->Allocator.Create<FDynamicMeshCollector>(GraphBuilder.RHICmdList, View->Allocator, Scene, View)
1780     Вызывает DynamicCollector->SetPrimitive(PrimitiveSceneInfo->Proxy, PrimitiveSceneInfo->DefaultDynamicHitProxyId)
1781     Вызывает PrimitiveSceneInfo->Proxy->GetDynamicMeshElements(Views, *View->Family, 0x1, DynamicCollector->GetCollector())
1786 Если (DynamicCollector)
1788   Вызывает DynamicCollector->Submit(GraphBuilder, MeshProcessor, MaterialType)
```

<a id="sym-1546157"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1820 · function

```
void RuntimeVirtualTexture::FShader_VirtualTextureCompress::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1820–1834

```
1822 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1824 Вызывает OutEnvironment.SetDefine(TEXT("ETC_PROFILE"), UseEtcProfile(Parameters.Platform) ? 1 : 0)
1825 Вызывает OutEnvironment.SetDefine(TEXT("ASTC_PROFILE"), UseAstcProfile(Parameters.Platform) ? 1 : 0)
1826 Вызывает OutEnvironment.SetDefine(TEXT("PACK_RG32_RGBA16"), UseRGBA16(Parameters.Platform) ? 1 : 0)
1828 Вызывает OutEnvironment.SetDefine(TEXT("MAX_BATCH_SIZE"), MaxRenderPageBatch)
1829 Вызывает OutEnvironment.SetDefine(TEXT("MAX_DST_LAYERS"), MaxTextureLayers)
1831 Объявляет — const FPermutationDomain PermutationVector(Parameters.PermutationId);
1832 Объявляет — const bool bUseSrcTextureArray = PermutationVector.Get<FUseSrcTextureArray>();
1833 Вызывает OutEnvironment.SetDefine(TEXT("BLOCK_COMPRESS_SRC_TEXTURE_ARRAY"), bUseSrcTextureArray ? 1 : 0)
```

<a id="sym-1546158"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1836 · function

```
bool RuntimeVirtualTexture::FShader_VirtualTextureCompress::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1836–1849

```
1838 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
1839 Если (!PermutationVector.Get<FUseSrcTextureArray>() && PermutationVector.Get<FUseDstTextureArray>())
1842   Возвращает false
1844 Если (PermutationVector.Get<FAstcHighProfile>())
1846   Возвращает UseAstcHighProfile(Parameters.Platform)
1848 Возвращает true
```

<a id="sym-1546159"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress::FShader_VirtualTextureCompress

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1851 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCompress::FShader_VirtualTextureCompress()
```

AST · строки 1851–1852

```
1852 Пустое тело функции.
```

<a id="sym-1546160"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress::FShader_VirtualTextureCompress

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1854 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCompress::FShader_VirtualTextureCompress(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1854–1858

```
1855 Инициализирует — : FGlobalShader(Initializer)
1857 Вызывает Bindings.BindForLegacyShaderParameters(this, Initializer.PermutationId, Initializer.ParameterMap, *FParameters::FTypeInfo::GetStructMetadata())
```

<a id="sym-1546161"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1866 · prototype

```
RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::DECLARE_SHADER_TYPE(ClassName,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1546162"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::FShader_VirtualTextureCompress_CS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1868 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::FShader_VirtualTextureCompress_CS()
```

AST · строки 1868–1869

```
1869 Пустое тело функции.
```

<a id="sym-1546163"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::FShader_VirtualTextureCompress_CS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1871 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::FShader_VirtualTextureCompress_CS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1871–1873

```
1872 Инициализирует — : FShader_VirtualTextureCompress(Initializer)
1873 Пустое тело функции.
```

<a id="sym-1546164"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1875 · function

```
bool RuntimeVirtualTexture::FShader_VirtualTextureCompress_CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1875–1878

```
1877 Возвращает UseVirtualTexturing(Parameters.Platform) && RuntimeVirtualTexture::IsMaterialTypeSupported(MaterialType, Parameters.Platform)
```

<a id="sym-1546165"></a>

## RuntimeVirtualTexture::AddCompressPass

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1892 · function

```
void RuntimeVirtualTexture::AddCompressPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FShader_VirtualTextureCompress::FParameters * Parameters,FIntVector GroupCount,bool bDirectAliasing)
```

AST · строки 1892–1906

```
1894 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
1896 Объявляет — FShader_VirtualTextureCompress::FPermutationDomain PermutationVector;
1897 Вызывает PermutationVector.Set<FShader_VirtualTextureCompress::FUseSrcTextureArray>(GroupCount.Z > 1)
1898 Вызывает PermutationVector.Set<FShader_VirtualTextureCompress::FUseDstTextureArray>(GroupCount.Z > 1 && !bDirectAliasing)
1899 Вызывает PermutationVector.Set<FShader_VirtualTextureCompress::FAstcHighProfile>(UseAstcHighProfile(GShaderPlatformForFeatureLevel[FeatureLevel]))
1900 Объявляет — TShaderMapRef< FShader_VirtualTextureCompress_CS< MaterialType > > ComputeShader(GlobalShaderMap, PermutationVector);
1902 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VirtualTextureCompress"), ComputeShader, Parameters, GroupCount)
```

<a id="sym-1546166"></a>

## RuntimeVirtualTexture::AddCompressPass

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1909 · function

```
void RuntimeVirtualTexture::AddCompressPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FShader_VirtualTextureCompress::FParameters * Parameters,FIntPoint TextureSize,int32 NumSlices,ERuntimeVirtualTextureMaterialType MaterialType,bool bDirectAliasing)
```

AST · строки 1909–1945

```
1918 Объявляет — const FIntVector GroupCount(((TextureSize.X / 4) + 7) / 8, ((TextureSize.Y / 4) + 7) / 8, NumSlices);
1921 Выбор ветви — switch (MaterialType)
1923   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
1924     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::BaseColor>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1925     Выходит из ближайшего цикла или switch — break;
1926   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
1927     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1928     Выходит из ближайшего цикла или switch — break;
1929   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
1930     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1931     Выходит из ближайшего цикла или switch — break;
1932   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
1933     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1934     Выходит из ближайшего цикла или switch — break;
1935   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
1936     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1937     Выходит из ближайшего цикла или switch — break;
1938   Ветка ERuntimeVirtualTextureMaterialType::Mask4
1939     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::Mask4>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1940     Выходит из ближайшего цикла или switch — break;
1941   Ветка ERuntimeVirtualTextureMaterialType::Displacement
1942     Вызывает AddCompressPass<ERuntimeVirtualTextureMaterialType::Displacement>(GraphBuilder, FeatureLevel, Parameters, GroupCount, bDirectAliasing)
1943     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1546167"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy::RENDER_TARGET_BINDING_SLOTS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1953 · function

```
FParameters, RuntimeVirtualTexture::FShader_VirtualTextureCopy::RENDER_TARGET_BINDING_SLOTS()
```

Границы Ctags · строки 1953–1964

```
1964 Пустое тело функции.
```

<a id="sym-1546168"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy::FShader_VirtualTextureCopy

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1966 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy::FShader_VirtualTextureCopy(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1966–1970

```
1967 Инициализирует — : FGlobalShader(Initializer)
1969 Вызывает Bindings.BindForLegacyShaderParameters(this, Initializer.PermutationId, Initializer.ParameterMap, *FParameters::FTypeInfo::GetStructMetadata())
```

<a id="sym-1546169"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1972 · function

```
void RuntimeVirtualTexture::FShader_VirtualTextureCopy::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1972–1977

```
1974 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1975 Вызывает OutEnvironment.SetDefine(TEXT("MAX_BATCH_SIZE"), 1)
1976 Вызывает OutEnvironment.SetDefine(TEXT("MAX_DST_LAYERS"), 1)
```

<a id="sym-1546170"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1983 · prototype

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::DECLARE_SHADER_TYPE(FShader_VirtualTextureCopy_VS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1546171"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::FShader_VirtualTextureCopy_VS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1985 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::FShader_VirtualTextureCopy_VS()
```

AST · строки 1985–1986

```
1986 Пустое тело функции.
```

<a id="sym-1546172"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::FShader_VirtualTextureCopy_VS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 1988 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_VS::FShader_VirtualTextureCopy_VS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1988–1990

```
1989 Инициализирует — : FShader_VirtualTextureCopy(Initializer)
1990 Пустое тело функции.
```

<a id="sym-1546173"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2000 · prototype

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::DECLARE_SHADER_TYPE(ClassName,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1546174"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::FShader_VirtualTextureCopy_PS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2002 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::FShader_VirtualTextureCopy_PS()
```

AST · строки 2002–2003

```
2003 Пустое тело функции.
```

<a id="sym-1546175"></a>

## RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::FShader_VirtualTextureCopy_PS

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2005 · function

```
RuntimeVirtualTexture::FShader_VirtualTextureCopy_PS::FShader_VirtualTextureCopy_PS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 2005–2007

```
2006 Инициализирует — : FShader_VirtualTextureCopy(Initializer)
2007 Пустое тело функции.
```

<a id="sym-1546176"></a>

## RuntimeVirtualTexture::AddCopyPass

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2020 · function

```
void RuntimeVirtualTexture::AddCopyPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FShader_VirtualTextureCopy::FParameters * Parameters,FIntPoint TextureSize)
```

AST · строки 2020–2049

```
2022 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
2023 Объявляет — TShaderMapRef< FShader_VirtualTextureCopy_VS > VertexShader(GlobalShaderMap);
2024 Объявляет — TShaderMapRef< FShader_VirtualTextureCopy_PS< MaterialType > > PixelShader(GlobalShaderMap);
2026 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureCopy"), Parameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, Parameters, TextureSize](FRDGAsyncTask, FRHICommandList& RHICmdList) { FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *Parameters); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *Parameters); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, TextureSize[0], TextureSize[1], 1.0f); RHICmdList.DrawIndexedPrimitive(GTwoTrianglesIndexBuffer.IndexBufferRHI, 0, 0, 4, 0, 2, 1); })
```

<a id="sym-1546177"></a>

## RuntimeVirtualTexture::AddCopyPass::__anon991f24ae0102

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2031 · function

```
RuntimeVirtualTexture::AddCopyPass::__anon991f24ae0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2031–2048

```
2030 Захват лямбды — [VertexShader, PixelShader, Parameters, TextureSize]
2032 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
2033 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
2034 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
2035 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
2036 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
2037 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
2038 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
2039 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
2040 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
2041 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
2043 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), *Parameters)
2044 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *Parameters)
2046 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, TextureSize[0], TextureSize[1], 1.0f)
2047 Вызывает RHICmdList.DrawIndexedPrimitive(GTwoTrianglesIndexBuffer.IndexBufferRHI, 0, 0, 4, 0, 2, 1)
```

<a id="sym-1546178"></a>

## RuntimeVirtualTexture::AddCopyPass

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2052 · function

```
void RuntimeVirtualTexture::AddCopyPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FShader_VirtualTextureCopy::FParameters * Parameters,FIntPoint TextureSize,ERuntimeVirtualTextureMaterialType MaterialType)
```

AST · строки 2052–2069

```
2054 Выбор ветви — switch (MaterialType)
2056   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
2057     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2058     Выходит из ближайшего цикла или switch — break;
2059   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
2060     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2061     Выходит из ближайшего цикла или switch — break;
2062   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
2063     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2064     Выходит из ближайшего цикла или switch — break;
2065   Ветка ERuntimeVirtualTextureMaterialType::Mask4
2066     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::Mask4>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2067     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1546179"></a>

## RuntimeVirtualTexture::AddCopyThumbnailPass

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2072 · function

```
void RuntimeVirtualTexture::AddCopyThumbnailPass(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FShader_VirtualTextureCopy::FParameters * Parameters,FIntPoint TextureSize,ERuntimeVirtualTextureMaterialType MaterialType)
```

AST · строки 2072–2091

```
2074 Выбор ветви — switch (MaterialType)
2076   Ветка ERuntimeVirtualTextureMaterialType::BaseColor
2077   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Roughness
2078   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular
2079   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_YCoCg
2080   Ветка ERuntimeVirtualTextureMaterialType::BaseColor_Normal_Specular_Mask_YCoCg
2081     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::BaseColor>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2082     Выходит из ближайшего цикла или switch — break;
2083   Ветка ERuntimeVirtualTextureMaterialType::Mask4
2084     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::Mask4>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2085     Выходит из ближайшего цикла или switch — break;
2086   Ветка ERuntimeVirtualTextureMaterialType::WorldHeight
2087   Ветка ERuntimeVirtualTextureMaterialType::Displacement
2088     Вызывает AddCopyPass<ERuntimeVirtualTextureMaterialType::WorldHeight>(GraphBuilder, FeatureLevel, Parameters, TextureSize)
2089     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1546180"></a>

## RuntimeVirtualTexture::MeshPassPrologue

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2094 · function

```
void RuntimeVirtualTexture::MeshPassPrologue(FRHICommandList & RHICmdList,FIntRect const & InViewRect,EShaderPlatform InShaderPlatform)
```

AST · строки 2094–2124

```
2096 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_CPU_ARM_FAMILY
2097   Объявляет — static bool bIsNVidia = IsRHIDeviceNVIDIA();
2098   Если (bIsNVidia && CVarVTApplyPageCorruptionFix.GetValueOnRenderThread())
2103     Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
2104     Объявляет — TShaderMapRef<FShader_VirtualTextureCopy_VS> VertexShader(GlobalShaderMap);
2105     Объявляет — TShaderMapRef<FShader_VirtualTextureCopy_PS<ERuntimeVirtualTextureMaterialType::BaseColor>> PixelShader(GlobalShaderMap);
2107     Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
2108     Записывает в GraphicsPSOInit.RenderTargetsEnabled значение 1
2109     Записывает в GraphicsPSOInit.RenderTargetFormats[0] значение PF_B8G8R8A8
2110     Записывает в GraphicsPSOInit.RenderTargetFlags[0] значение TexCreate_None
2111     Записывает в GraphicsPSOInit.NumSamples значение 1
2112     Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
2113     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
2114     Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
2115     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
2116     Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
2117     Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
2118     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
2119     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0, EApplyRendertargetOption::DoNothing)
2123 Вызывает RHICmdList.SetViewport(static_cast<float>(InViewRect.Min.X), static_cast<float>(InViewRect.Min.Y), 0.0f, static_cast<float>(InViewRect.Max.X), static_cast<float>(InViewRect.Max.Y), 1.0f)
```

<a id="sym-1546181"></a>

## RuntimeVirtualTexture::GetDebugMipLevelColor

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2127 · function

```
FLinearColor RuntimeVirtualTexture::GetDebugMipLevelColor(bool bInAllowMipDebug,uint32 InLevel,uint32 InTileAndBorderSize)
```

AST · строки 2127–2161

```
2129 Если (!bInAllowMipDebug)
2131   Возвращает FLinearColor::Black
2134 Объявляет — static const auto CVarBorders = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.Borders"));
2135 Объявляет — const int32 DebugBorderSize = CVarBorders ? CVarBorders->GetValueOnRenderThread() : 0;
2136 Если (DebugBorderSize <= 0)
2138   Возвращает FLinearColor::Black
2141 Объявляет — static const auto CVarBordersMip = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.Borders.Mip"));
2142 Объявляет — const int32 DebugBorderMip = CVarBordersMip ? CVarBordersMip->GetValueOnRenderThread() : -1;
2143 Если (DebugBorderMip >= 0 && DebugBorderMip != InLevel)
2145   Возвращает FLinearColor::Black
2148 Объявляет — static const uint32 MipColors[] = { 0x00FFFFFF, 0x00FFFF00, 0x0000FFFF, 0x0000FF00, 0x00FF00FF, 0x00FF0000, 0x000000FF, 0x00808080, 0x00808000, 0x00008080, 0x00008000, 0x00800080, 0x00800000, 0x00000080 };
2152 Записывает в InLevel значение FMath::Min<uint32>(InLevel, sizeof(MipColors) / sizeof(MipColors[0]) - 1)
2153 Объявляет — FLinearColor Color = FLinearColor(FColor(MipColors[InLevel]));
2157 Объявляет — const uint32 TileBorderSize = (InTileAndBorderSize - (1 << FMath::FloorLog2(InTileAndBorderSize)));
2158 Записывает в Color.A значение 1.0f - float(TileBorderSize + DebugBorderSize * 2) / float(InTileAndBorderSize)
2160 Возвращает Color
```

<a id="sym-1546182"></a>

## RuntimeVirtualTexture::RenderPage

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2167 · function

```
void RuntimeVirtualTexture::RenderPage(FRDGBuilder & GraphBuilder,FBatchRenderContext const & BatchRenderContext,int32 PageIndex)
```

AST · строки 2167–2268

```
2169 Вызывает CSV_CUSTOM_STAT(VirtualTexturing, RenderedPages, 1, ECsvCustomStatOp::Accumulate)
2170 Вызывает INC_DWORD_STAT_BY(STAT_RenderedPages, 1)
2172 Объявляет — FRenderGraphSetup const& GraphSetup = BatchRenderContext.GraphSetup;
2173 Объявляет — FRenderPageBatchDesc const& BatchDesc = BatchRenderContext.BatchDesc;
2174 Объявляет — FRenderPageDesc const& PageDesc = BatchDesc.PageDescs[PageIndex];
2175 Объявляет — FScene* Scene = BatchDesc.SceneRenderer->GetScene();
2178 Объявляет — FSceneViewFamily::ConstructionValues ViewFamilyInit(nullptr, Scene, FEngineShowFlags(ESFIM_Game));
2179 Вызывает ViewFamilyInit.SetTime(FGameTime())
2180 Объявляет — FViewFamilyInfo& ViewFamily = *GraphBuilder.AllocObject<FViewFamilyInfo>(ViewFamilyInit);
2181 Вызывает ViewFamily.SetSceneRenderer(BatchDesc.SceneRenderer)
2183 Объявляет — FSceneViewInitOptions ViewInitOptions;
2184 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
2186 Объявляет — const FIntPoint TextureSize = PageDesc.DestRect[0].Size();
2187 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint(0, 0), TextureSize))
2189 Объявляет — FBox2D const& UVRange = PageDesc.UVRange;
2190 Объявляет — const FVector UVCenter = FVector(UVRange.GetCenter(), 0.f);
2191 Объявляет — FTransform const& UVToWorld = BatchDesc.UVToWorld;
2192 Объявляет — const FVector CameraLookAt = UVToWorld.TransformPosition(UVCenter);
2193 Объявляет — const float BoundBoxZ = UVToWorld.GetScale3D().Z;
2194 Объявляет — const FVector CameraPos = CameraLookAt + BoundBoxZ * UVToWorld.GetUnitAxis(EAxis::Z);
2195 Записывает в ViewInitOptions.ViewOrigin значение CameraPos
2197 Объявляет — const float OrthoWidth = UVToWorld.GetScaledAxis(EAxis::X).Size() * UVRange.GetExtent().X;
2198 Объявляет — const float OrthoHeight = UVToWorld.GetScaledAxis(EAxis::Y).Size() * UVRange.GetExtent().Y;
2200 Объявляет — const FTransform WorldToUVRotate(UVToWorld.GetRotation().Inverse());
2201 Записывает в ViewInitOptions.ViewRotationMatrix значение WorldToUVRotate.ToMatrixNoScale() * FMatrix( FPlane(1, 0, 0, 0), FPlane(0, -1, 0, 0), FPlane(0, 0, -1, 0), FPlane(0, 0, 0, 1))
2207 Объявляет — const float NearPlane = 0;
2208 Объявляет — const float FarPlane = BoundBoxZ;
2209 Объявляет — const float ZScale = 1.0f / (FarPlane - NearPlane);
2210 Объявляет — const float ZOffset = -NearPlane;
2211 Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix(OrthoWidth, OrthoHeight, ZScale, ZOffset)
2213 Объявляет — const uint8 vLevel = PageDesc.vLevel;
2214 Объявляет — const uint8 MaxLevel = BatchDesc.MaxLevel;
2215 Объявляет — const FVector4f MipLevelParameter = FVector4f((float)vLevel, (float)MaxLevel, OrthoWidth / (float)TextureSize.X, OrthoHeight / (float)TextureSize.Y);
2217 Объявляет — FBox const& WorldBounds = BatchDesc.WorldBounds;
2218 Объявляет — const float HeightRange = FMath::Max<float>(WorldBounds.Max.Z - WorldBounds.Min.Z, 1.f);
2219 Объявляет — const FVector2D WorldHeightPackParameter = FVector2D(1.f / HeightRange, -WorldBounds.Min.Z / HeightRange);
2221 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
2222 Записывает в ViewInitOptions.OverlayColor значение FLinearColor::White
2224 Объявляет — FViewInfo* View = GraphBuilder.AllocObject<FViewInfo>(ViewInitOptions);
2225 Вызывает ViewFamily.Views.Add(View)
2227 Записывает в View->bIsVirtualTexture значение true
2228 Записывает в View->ViewRect значение View->UnconstrainedViewRect
2229 Записывает в View->CachedViewUniformShaderParameters значение MakeUnique<FViewUniformShaderParameters>()
2230 Вызывает View->SetupUniformBufferParameters(nullptr, 0, *View->CachedViewUniformShaderParameters)
2231 Записывает в View->ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(*View->CachedViewUniformShaderParameters, UniformBuffer_SingleFrame)
2234 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture((RenderCaptureNextRVTPagesDraws != 0), GraphBuilder, TEXT("RenderRVTPage"));
2235 Записывает в RenderCaptureNextRVTPagesDraws значение FMath::Max(RenderCaptureNextRVTPagesDraws - 1, 0)
2237 Объявляет — ERenderTargetLoadAction LoadAction = BatchDesc.bClearTextures ? ERenderTargetLoadAction::EClear : ERenderTargetLoadAction::ENoAction;
2238 Объявляет — FShader_VirtualTextureMaterialDraw::FParameters* PassParameters = GraphBuilder.AllocParameters<FShader_VirtualTextureMaterialDraw::FParameters>();
2239 Записывает в PassParameters->View значение View->ViewUniformBuffer
2240 Записывает в PassParameters->Scene значение BatchDesc.SceneRenderer->GetSceneUniformBufferRef(GraphBuilder)
2242 Объявляет — FRuntimeVirtualTexturePassParameters* RuntimeVirtualTexturePassParameters = GraphBuilder.AllocParameters<FRuntimeVirtualTexturePassParameters>();
2243 Записывает в RuntimeVirtualTexturePassParameters->MipLevel значение MipLevelParameter
2244 Записывает в RuntimeVirtualTexturePassParameters->CustomMaterialData значение BatchDesc.CustomMaterialData
2245 Записывает в RuntimeVirtualTexturePassParameters->FixedColor значение BatchDesc.FixedColor
2246 Записывает в RuntimeVirtualTexturePassParameters->MipColorAndSize значение GetDebugMipLevelColor(BatchRenderContext.bAllowMipDebug, vLevel, TextureSize.X)
2247 Записывает в RuntimeVirtualTexturePassParameters->PackHeight значение FVector2f(WorldHeightPackParameter)
2248 Записывает в PassParameters->RuntimeVirtualTexturePassParameters значение GraphBuilder.CreateUniformBuffer(RuntimeVirtualTexturePassParameters)
2250 Записывает в PassParameters->RenderTargets[0] значение GraphSetup.RenderTexture0 ? FRenderTargetBinding(GraphSetup.RenderTexture0, LoadAction, 0, PageIndex) : FRenderTargetBinding()
2251 Записывает в PassParameters->RenderTargets[1] значение GraphSetup.RenderTexture1 ? FRenderTargetBinding(GraphSetup.RenderTexture1, LoadAction, 0, PageIndex) : FRenderTargetBinding()
2252 Записывает в PassParameters->RenderTargets[2] значение GraphSetup.RenderTexture2 ? FRenderTargetBinding(GraphSetup.RenderTexture2, LoadAction, 0, PageIndex) : FRenderTargetBinding()
2254 Объявляет — const int32 RuntimeVirtualTextureId = BatchDesc.RuntimeVirtualTextureId;
2255 Объявляет — const ERuntimeVirtualTextureMaterialType MaterialType = BatchDesc.MaterialType;
2256 Объявляет — const bool bAllowCachedMeshDrawCommands = BatchRenderContext.bAllowCachedMeshDrawCommands;
2258 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, Scene, *View, nullptr, RDG_EVENT_NAME("VirtualTextureDraw"), ERDGPassFlags::Raster | ERDGPassFlags::NeverMerge, [Scene, &GraphBuilder, View, MaterialType, RuntimeVirtualTextureId, vLevel, MaxLevel, bAllowCachedMeshDrawCommands](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { GatherMeshesToDraw(DynamicMeshPassContext, GraphBuilder, Scene, View, MaterialType, RuntimeVirtualTextureId, vLevel, MaxLevel, bAllowCachedMeshDrawCommands); }, [ViewRect = View->ViewRect, ShaderPlatform = Scene->GetShaderPlatform()](FRHICommandList& RHICmdList) { MeshPassPrologue(RHICmdList, ViewRect, ShaderPlatform); })
```

<a id="sym-1546183"></a>

## RuntimeVirtualTexture::RenderPage::__anon991f24ae0202

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2260 · function

```
RuntimeVirtualTexture::RenderPage::__anon991f24ae0202(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 2260–2262

```
2259 Захват лямбды — [Scene, &GraphBuilder, View, MaterialType, RuntimeVirtualTextureId, vLevel, MaxLevel, bAllowCachedMeshDrawCommands]
2261 Вызывает GatherMeshesToDraw(DynamicMeshPassContext, GraphBuilder, Scene, View, MaterialType, RuntimeVirtualTextureId, vLevel, MaxLevel, bAllowCachedMeshDrawCommands)
```

<a id="sym-1546184"></a>

## RuntimeVirtualTexture::RenderPage::__anon991f24ae0302

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2264 · function

```
RuntimeVirtualTexture::RenderPage::__anon991f24ae0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2264–2266

```
2263 Захват лямбды — [ViewRect = View->ViewRect, ShaderPlatform = Scene->GetShaderPlatform()]
2265 Вызывает MeshPassPrologue(RHICmdList, ViewRect, ShaderPlatform)
```

<a id="sym-1546185"></a>

## RuntimeVirtualTexture::CopyPage

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2275 · function

```
void RuntimeVirtualTexture::CopyPage(FRDGBuilder & GraphBuilder,FBatchRenderContext const & BatchRenderContext,int32 PageIndex)
```

AST · строки 2275–2304

```
2277 Объявляет — FRenderGraphSetup const& GraphSetup = BatchRenderContext.GraphSetup;
2278 Объявляет — FRenderPageBatchDesc const& BatchDesc = BatchRenderContext.BatchDesc;
2279 Объявляет — FRenderPageDesc const& PageDesc = BatchDesc.PageDescs[PageIndex];
2280 Объявляет — const int32 ArraySlice = BatchDesc.NumPageDescs > 1 ? PageIndex : -1;
2281 Объявляет — FScene* Scene = BatchDesc.SceneRenderer->GetScene();
2282 Объявляет — const FIntPoint TextureSize = PageDesc.DestRect[0].Size();
2284 Объявляет — FShader_VirtualTextureCopy::FParameters* PassParameters = GraphBuilder.AllocParameters<FShader_VirtualTextureCopy::FParameters>();
2285 Записывает в PassParameters->RenderTargets[0] значение GraphSetup.CopyTexture0 ? FRenderTargetBinding(GraphSetup.CopyTexture0, ERenderTargetLoadAction::ENoAction, 0, PageIndex) : FRenderTargetBinding()
2286 Записывает в PassParameters->RenderTargets[1] значение GraphSetup.CopyTexture1 ? FRenderTargetBinding(GraphSetup.CopyTexture1, ERenderTargetLoadAction::ENoAction, 0, PageIndex) : FRenderTargetBinding()
2287 Записывает в PassParameters->RenderTargets[2] значение GraphSetup.CopyTexture2 ? FRenderTargetBinding(GraphSetup.CopyTexture2, ERenderTargetLoadAction::ENoAction, 0, PageIndex) : FRenderTargetBinding()
2288 Записывает в PassParameters->DestRect значение FIntVector4(0, 0, TextureSize.X, TextureSize.Y)
2289 Записывает в PassParameters->RenderTexture0 значение FRenderGraphSetup::CreateTextureSRV(GraphBuilder, GraphSetup.RenderTexture0, ArraySlice)
2290 Записывает в PassParameters->TextureSampler0 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2291 Записывает в PassParameters->RenderTexture1 значение FRenderGraphSetup::CreateTextureSRV(GraphBuilder, GraphSetup.RenderTexture1, ArraySlice)
2292 Записывает в PassParameters->TextureSampler1 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2293 Записывает в PassParameters->RenderTexture2 значение FRenderGraphSetup::CreateTextureSRV(GraphBuilder, GraphSetup.RenderTexture2, ArraySlice)
2294 Записывает в PassParameters->TextureSampler2 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2296 Если (GraphSetup.bCopyPass)
2298   Вызывает AddCopyPass(GraphBuilder, Scene->GetFeatureLevel(), PassParameters, TextureSize, BatchDesc.MaterialType)
2300 Иначе
2302   Вызывает AddCopyThumbnailPass(GraphBuilder, Scene->GetFeatureLevel(), PassParameters, TextureSize, BatchDesc.MaterialType)
```

<a id="sym-1546186"></a>

## RuntimeVirtualTexture::CompressPages

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2307 · function

```
void RuntimeVirtualTexture::CompressPages(FRDGBuilder & GraphBuilder,FBatchRenderContext const & BatchRenderContext)
```

AST · строки 2307–2349

```
2309 Объявляет — FRenderGraphSetup const& GraphSetup = BatchRenderContext.GraphSetup;
2310 Объявляет — FRenderPageBatchDesc const& BatchDesc = BatchRenderContext.BatchDesc;
2312 Объявляет — FScene* Scene = BatchDesc.SceneRenderer->GetScene();
2313 Объявляет — const FIntPoint TextureSize = BatchDesc.PageDescs[0].DestRect[0].Size();
2315 Объявляет — FShader_VirtualTextureCompress::FParameters* PassParameters = GraphBuilder.AllocParameters<FShader_VirtualTextureCompress::FParameters>();
2316 Записывает в PassParameters->SourceRect значение FUintVector4(0, 0, TextureSize.X, TextureSize.Y)
2317 Записывает в PassParameters->EtcParameters значение GetEtcParametersUniformBufferRef()
2318 Записывает в PassParameters->AstcParameters значение GetAstcParametersUniformBufferRef()
2319 Записывает в PassParameters->RenderTexture0 значение GraphSetup.RenderTexture0
2320 Записывает в PassParameters->TextureSampler0 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2321 Записывает в PassParameters->RenderTexture1 значение GraphSetup.RenderTexture1
2322 Записывает в PassParameters->TextureSampler1 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2323 Записывает в PassParameters->RenderTexture2 значение GraphSetup.RenderTexture2
2324 Записывает в PassParameters->TextureSampler2 значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2325 Записывает в PassParameters->OutCompressTexture0_64bit значение GraphSetup.CompressTextureUAV0_64bit
2326 Записывает в PassParameters->OutCompressTexture1_64bit значение GraphSetup.CompressTextureUAV1_64bit
2327 Записывает в PassParameters->OutCompressTexture2_64bit значение GraphSetup.CompressTextureUAV2_64bit
2328 Записывает в PassParameters->OutCompressTexture0_128bit значение GraphSetup.CompressTextureUAV0_128bit
2329 Записывает в PassParameters->OutCompressTexture1_128bit значение GraphSetup.CompressTextureUAV1_128bit
2330 Записывает в PassParameters->OutCompressTexture2_128bit значение GraphSetup.CompressTextureUAV2_128bit
2332 Цикл — for (int32 PageIndex = 0; PageIndex < BatchDesc.NumPageDescs; ++PageIndex)
2334   Объявляет — FRenderPageDesc const& PageDesc = BatchDesc.PageDescs[PageIndex];
2335   Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxTextureLayers; ++LayerIndex)
2337     Объявляет — const int32 WriteIndex = (PageIndex * MaxTextureLayers + LayerIndex) * 2;
2340     Объявляет — const int32 DestPosX = GraphSetup.bDirectAliasing ? PageDesc.DestRect[LayerIndex].Min.X / 4 : 0;
2341     Объявляет — const int32 DestPosY = GraphSetup.bDirectAliasing ? PageDesc.DestRect[LayerIndex].Min.Y / 4 : 0;
2343     Записывает в GET_SCALAR_ARRAY_ELEMENT(PassParameters->DestPos, WriteIndex) значение DestPosX
2344     Записывает в GET_SCALAR_ARRAY_ELEMENT(PassParameters->DestPos, WriteIndex + 1) значение DestPosY
2348 Вызывает AddCompressPass(GraphBuilder, Scene->GetFeatureLevel(), PassParameters, TextureSize, BatchDesc.NumPageDescs, BatchDesc.MaterialType, GraphSetup.bDirectAliasing)
```

<a id="sym-1546187"></a>

## RuntimeVirtualTexture::CopyPagesToOutput

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2352 · function

```
void RuntimeVirtualTexture::CopyPagesToOutput(FRDGBuilder & GraphBuilder,FBatchRenderContext const & BatchRenderContext)
```

AST · строки 2352–2382

```
2354 Объявляет — FRenderGraphSetup const& GraphSetup = BatchRenderContext.GraphSetup;
2355 Если (GraphSetup.OutputAlias0 == nullptr && GraphSetup.OutputAlias1 == nullptr && GraphSetup.OutputAlias2 == nullptr)
2357   Завершает вызов без значения
2360 Объявляет — FRenderPageBatchDesc const& BatchDesc = BatchRenderContext.BatchDesc;
2361 Объявляет — const FRDGTextureRef SourceTexture[MaxTextureLayers] = { GraphSetup.OutputAlias0, GraphSetup.OutputAlias1, GraphSetup.OutputAlias2 };
2362 Объявляет — const FRDGTextureRef DestTexture[MaxTextureLayers] = { GraphSetup.TargetTexture0, GraphSetup.TargetTexture1, GraphSetup.TargetTexture2 };
2363 Объявляет — const FIntVector CopySize = SourceTexture[0] ? SourceTexture[0]->Desc.GetSize() : FIntVector(0, 0, 0);
2365 Цикл — for (int32 PageIndex = 0; PageIndex < BatchDesc.NumPageDescs; ++PageIndex)
2367   Объявляет — FRenderPageDesc const& PageDesc = BatchDesc.PageDescs[PageIndex];
2369   Цикл — for (int32 LayerIndex = 0; LayerIndex < MaxTextureLayers; ++LayerIndex)
2371     Если (SourceTexture[LayerIndex] != nullptr && DestTexture[LayerIndex] != nullptr)
2373       Объявляет — FRHICopyTextureInfo CopyInfo;
2374       Записывает в CopyInfo.Size значение CopySize
2375       Записывает в CopyInfo.SourceSliceIndex значение PageIndex
2376       Записывает в CopyInfo.DestPosition значение FIntVector(PageDesc.DestRect[LayerIndex].Min.X, PageDesc.DestRect[LayerIndex].Min.Y, 0)
2378       Вызывает AddCopyTexturePass(GraphBuilder, SourceTexture[LayerIndex], DestTexture[LayerIndex], CopyInfo)
```

<a id="sym-1546188"></a>

## RuntimeVirtualTexture::IsSceneReadyToRender

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2384 · function

```
bool RuntimeVirtualTexture::IsSceneReadyToRender(FSceneInterface * Scene)
```

AST · строки 2384–2387

```
2386 Возвращает Scene != nullptr && Scene->GetRenderScene() != nullptr && Scene->GetRenderScene()->GPUScene.IsRendering()
```

<a id="sym-1546189"></a>

## RuntimeVirtualTexture::InitPageBatch

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2389 · function

```
FBatchRenderContext const * RuntimeVirtualTexture::InitPageBatch(FRDGBuilder & GraphBuilder,FRenderPageBatchDesc const & InDesc)
```

AST · строки 2389–2395

```
2391 Объявляет — FBatchRenderContext* Context = GraphBuilder.AllocObject<FBatchRenderContext>();
2392 Вызывает Context->GraphSetup.Init(GraphBuilder, FRenderGraphSetup::FInitDesc(InDesc))
2393 Записывает в Context->BatchDesc значение InDesc
2394 Возвращает Context
```

<a id="sym-1546190"></a>

## RuntimeVirtualTexture::RenderPageBatch

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2397 · function

```
void RuntimeVirtualTexture::RenderPageBatch(FRDGBuilder & GraphBuilder,FBatchRenderContext const & InContext)
```

AST · строки 2397–2425

```
2399 Объявляет — FRenderGraphSetup const& GraphSetup = InContext.GraphSetup;
2400 Объявляет — FRenderPageBatchDesc const& Desc = InContext.BatchDesc;
2402 Если (GraphSetup.bRenderPass)
2404   Цикл — for (int32 PageIndex = 0; PageIndex < Desc.NumPageDescs; ++PageIndex)
2406     Вызывает RenderPage(GraphBuilder, InContext, PageIndex)
2410 Если (GraphSetup.bCopyPass || GraphSetup.bCopyThumbnailPass)
2412   Цикл — for (int32 PageIndex = 0; PageIndex < Desc.NumPageDescs; ++PageIndex)
2414     Вызывает CopyPage(GraphBuilder, InContext, PageIndex)
2421 Если (GraphSetup.bCompressPass && !InContext.GraphSetup.bDirectAliasing)
2423   Вызывает CompressPages(GraphBuilder, InContext)
```

<a id="sym-1546191"></a>

## RuntimeVirtualTexture::FinalizePageBatch

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2427 · function

```
void RuntimeVirtualTexture::FinalizePageBatch(FRDGBuilder & GraphBuilder,FBatchRenderContext const & InContext)
```

AST · строки 2427–2440

```
2429 Объявляет — FRenderGraphSetup const& GraphSetup = InContext.GraphSetup;
2431 Если (GraphSetup.bCompressPass && GraphSetup.bDirectAliasing)
2433   Вызывает CompressPages(GraphBuilder, InContext)
2436 Если (!GraphSetup.bDirectAliasing)
2438   Вызывает CopyPagesToOutput(GraphBuilder, InContext)
```

<a id="sym-1546192"></a>

## RuntimeVirtualTexture::RenderPages

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2442 · function

```
void RuntimeVirtualTexture::RenderPages(FRDGBuilder & GraphBuilder,FRenderPageBatchDesc const & InDesc)
```

AST · строки 2442–2456

```
2444 Объявляет — FBatchRenderContext Context;
2445 Вызывает Context.GraphSetup.Init(GraphBuilder, FRenderGraphSetup::FInitDesc(InDesc))
2446 Записывает в Context.BatchDesc значение InDesc
2450 Записывает в Context.bAllowCachedMeshDrawCommands значение false
2452 Записывает в Context.bAllowMipDebug значение false
2454 Вызывает RenderPageBatch(GraphBuilder, Context)
2455 Вызывает FinalizePageBatch(GraphBuilder, Context)
```

<a id="sym-1546193"></a>

## RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2459 · function

```
uint32 RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread(URuntimeVirtualTextureComponent * InComponent)
```

AST · строки 2459–2483

```
2461 Если (InComponent == nullptr || InComponent->GetScene() == nullptr || InComponent->GetVirtualTexture() == nullptr)
2463   Возвращает ~0u
2466 Объявляет — int32 SceneIndex = 0;
2467 Объявляет — FSceneInterface* SceneInterface = InComponent->GetScene();
2468 Объявляет — int32 RuntimeVirtualTextureId = InComponent->GetVirtualTexture()->GetUniqueID();
2470 Вызывает ENQUEUE_RENDER_COMMAND(GetSceneIndexCommand)( [&SceneIndex, SceneInterface, RuntimeVirtualTextureId](FRHICommandListImmediate& RHICmdList) { if (FScene* Scene = SceneInterface->GetRenderScene()) { SceneIndex = Scene->RuntimeVirtualTextures.IndexOfByPredicate([RuntimeVirtualTextureId] (FRuntimeVirtualTextureSceneProxy const* SceneProxy) { return SceneProxy->RuntimeVirtualTextureId == RuntimeVirtualTextureId; }); } })
2481 Вызывает FlushRenderingCommands()
2482 Возвращает SceneIndex
```

<a id="sym-1546194"></a>

## RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread::__anon991f24ae0402

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2472 · function

```
RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread::__anon991f24ae0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2472–2480

```
2471 Захват лямбды — [&SceneIndex, SceneInterface, RuntimeVirtualTextureId]
2473 Если (FScene* Scene = SceneInterface->GetRenderScene())
2475   Записывает в SceneIndex значение Scene->RuntimeVirtualTextures.IndexOfByPredicate([RuntimeVirtualTextureId] (FRuntimeVirtualTextureSceneProxy const* SceneProxy) { return SceneProxy->RuntimeVirtualTextureId == RuntimeVirtualTextureId; })
```

<a id="sym-1546195"></a>

## RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread::__anon991f24ae0402::__anon991f24ae0502

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureRender.cpp, строка 2476 · function

```
RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread::__anon991f24ae0402::__anon991f24ae0502(FRuntimeVirtualTextureSceneProxy const* SceneProxy)
```

Лямбда AST · строки 2476–2478

```
2475 Захват лямбды — [RuntimeVirtualTextureId]
2477 Возвращает SceneProxy->RuntimeVirtualTextureId == RuntimeVirtualTextureId
```

<a id="sym-1546196"></a>

## IMPLEMENT_SCENE_EXTENSION

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 8 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FRuntimeVirtualTextureSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-1546197"></a>

## FRuntimeVirtualTextureSceneExtension::FRuntimeVirtualTextureSceneExtension

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 24 · function

```
FRuntimeVirtualTextureSceneExtension::FRuntimeVirtualTextureSceneExtension(FScene & InScene)
```

AST · строки 24–28

```
25 Инициализирует — : ISceneExtension(InScene) , Data(new FRuntimeVirtualTextureSceneExtensionData)
27 Пустое тело функции.
```

<a id="sym-1546198"></a>

## FRuntimeVirtualTextureSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 30 · function

```
bool FRuntimeVirtualTextureSceneExtension::ShouldCreateExtension(FScene & InScene)
```

AST · строки 30–33

```
32 Возвращает UseVirtualTexturing(InScene.GetShaderPlatform())
```

<a id="sym-1546199"></a>

## FRuntimeVirtualTextureSceneExtension::GetPrimitivesForRuntimeVirtualTexture

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 35 · function

```
void FRuntimeVirtualTextureSceneExtension::GetPrimitivesForRuntimeVirtualTexture(FScene const * InScene,int32 InRuntimeVirtualTextureId,TArray<int32> & OutPrimitiveIndices) const
```

AST · строки 35–48

```
37 Если (FRuntimeVirtualTextureSceneExtensionData::FActivePrimitives* Found = Data->RuntimeVirtualTextureMap.Find(InRuntimeVirtualTextureId))
39   Вызывает OutPrimitiveIndices.Reserve(Found->SetBitCount)
41   Объявляет — int32 Index = Found->BitArray.Find(true);
42   Цикл с условием — while (Index != INDEX_NONE)
44     Вызывает OutPrimitiveIndices.Add(InScene->GetPrimitiveIndex(FPersistentPrimitiveIndex{Index}))
45     Записывает в Index значение Found->BitArray.FindFrom(true, Index + 1)
```

<a id="sym-1546200"></a>

## FRuntimeVirtualTextureSceneExtensionUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 52 · prototype

```
FRuntimeVirtualTextureSceneExtensionUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FRenderer,FRuntimeVirtualTextureSceneExtension)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-1546201"></a>

## FRuntimeVirtualTextureSceneExtensionUpdater::FRuntimeVirtualTextureSceneExtensionUpdater

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 55 · function

```
FRuntimeVirtualTextureSceneExtensionUpdater::FRuntimeVirtualTextureSceneExtensionUpdater(FRuntimeVirtualTextureSceneExtensionData & InData)
```

AST · строки 55–58

```
56 Инициализирует — : Data(InData)
57 Пустое тело функции.
```

<a id="sym-1546202"></a>

## FRuntimeVirtualTextureSceneExtensionUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 60 · function

```
void FRuntimeVirtualTextureSceneExtensionUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 60–80

```
62 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.RemovedPrimitiveSceneInfos)
64   Если (PrimitiveSceneInfo->bWritesRuntimeVirtualTexture)
66     Если (FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy)
68       Объявляет — const FPersistentPrimitiveIndex PersistentIndex = PrimitiveSceneInfo->GetPersistentIndex();
70       Перебор — for (int32 RuntimeVirtualTextureId : Proxy->GetRuntimeVirtualTextureIds())
72         Объявляет — FRuntimeVirtualTextureSceneExtensionData::FActivePrimitives& Entry = Data.RuntimeVirtualTextureMap.FindChecked(RuntimeVirtualTextureId);
73         Вызывает ensure(Entry.BitArray[PersistentIndex.Index] == true)
74         Записывает в Entry.BitArray[PersistentIndex.Index] значение false
75         Операция — Entry.SetBitCount--
```

<a id="sym-1546203"></a>

## FRuntimeVirtualTextureSceneExtensionUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 82 · function

```
void FRuntimeVirtualTextureSceneExtensionUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

AST · строки 82–103

```
84 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.AddedPrimitiveSceneInfos)
86   Если (PrimitiveSceneInfo->bWritesRuntimeVirtualTexture)
88     Если (FPrimitiveSceneProxy* Proxy = PrimitiveSceneInfo->Proxy)
90       Объявляет — const FPersistentPrimitiveIndex PersistentIndex = PrimitiveSceneInfo->GetPersistentIndex();
92       Перебор — for (int32 RuntimeVirtualTextureId : Proxy->GetRuntimeVirtualTextureIds())
94         Объявляет — FRuntimeVirtualTextureSceneExtensionData::FActivePrimitives& Entry = Data.RuntimeVirtualTextureMap.FindOrAdd(RuntimeVirtualTextureId);
95         Вызывает Entry.BitArray.PadToNum(PersistentIndex.Index + 1, false)
96         Вызывает ensure(Entry.BitArray[PersistentIndex.Index] == false)
97         Записывает в Entry.BitArray[PersistentIndex.Index] значение true
98         Операция — Entry.SetBitCount++
```

<a id="sym-1546204"></a>

## FRuntimeVirtualTextureSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.cpp, строка 110 · function

```
ISceneExtensionUpdater * FRuntimeVirtualTextureSceneExtension::CreateUpdater()
```

AST · строки 110–113

```
112 Возвращает new FRuntimeVirtualTextureSceneExtensionUpdater(*Data)
```

<a id="sym-1546205"></a>

## FRuntimeVirtualTextureSceneExtension::FRuntimeVirtualTextureSceneExtension

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.h, строка 15 · prototype

```
FRuntimeVirtualTextureSceneExtension::FRuntimeVirtualTextureSceneExtension(FScene & InScene)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546197)

<a id="sym-1546206"></a>

## FRuntimeVirtualTextureSceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.h, строка 18 · prototype

```
bool FRuntimeVirtualTextureSceneExtension::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546198)

Комментарий исходника

```
~ Begin ISceneExtension Interface.
```

<a id="sym-1546207"></a>

## FRuntimeVirtualTextureSceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.h, строка 19 · prototype

```
ISceneExtensionUpdater * FRuntimeVirtualTextureSceneExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546204)

<a id="sym-1546208"></a>

## FRuntimeVirtualTextureSceneExtension::GetPrimitivesForRuntimeVirtualTexture

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneExtension.h, строка 23 · prototype

```
void FRuntimeVirtualTextureSceneExtension::GetPrimitivesForRuntimeVirtualTexture(FScene const * InScene,int32 InRuntimeVirtualTextureId,TArray<int32> & OutPrimitiveIndices) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546199)

Комментарий исходника

```
Get a list of scene primitive indices for a given runtime virtual texture.
```

<a id="sym-1546209"></a>

## FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 20 · function

```
FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy(URuntimeVirtualTextureComponent * InComponent)
```

AST · строки 20–151

```
23 Вызывает InComponent->GetHidePrimitiveSettings(bHidePrimitivesInEditor, bHidePrimitivesInGame)
25 Если (InComponent->GetVirtualTexture() != nullptr)
27   Если (InComponent->IsEnabledInScene())
29     Объявляет — URuntimeVirtualTexture::FInitSettings InitSettings;
30     Записывает в InitSettings.TileCountBias значение InComponent->IsScalable() ? VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias(InComponent->GetScalabilityGroup()) : 0
32     Записывает в VirtualTexture значение InComponent->GetVirtualTexture()
33     Записывает в RuntimeVirtualTextureId значение VirtualTexture->GetUniqueID()
35     Записывает в Transform значение InComponent->GetComponentTransform()
36     Записывает в Bounds значение InComponent->Bounds.GetBox()
37     Объявляет — const FVector4f CustomMaterialData = InComponent->GetCustomMaterialData();
40     Объявляет — FVTProducerDescription ProducerDesc;
41     Вызывает VirtualTexture->GetProducerDescription(ProducerDesc, InitSettings, Transform)
43     Записывает в MaterialType значение VirtualTexture->GetMaterialType()
44     Объявляет — const bool bClearTextures = VirtualTexture->GetClearTextures();
47     Объявляет — UVirtualTexture2D* StreamingTexture = nullptr;
49     Объявляет — FSceneInterface* SceneInterface = InComponent->GetScene();
50     Объявляет — const EShadingPath ShadingPath = SceneInterface ? SceneInterface->GetShadingPath() : EShadingPath::Deferred;
51     Если (InComponent->IsStreamingLowMips(ShadingPath))
53       Если (InComponent->IsStreamingTextureInvalid(ShadingPath))
55         Ветка препроцессора — #if !UE_BUILD_SHIPPING
57           Объявляет — const FString Name = InComponent->GetPathName();
58           Записывает в OnScreenWarningDelegateHandle значение FRendererOnScreenNotification::Get().AddLambda([Name](FCoreDelegates::FSeverityMessageMap& OutMessages) { OutMessages.Add( FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::Format(LOCTEXT("SVTInvalid", "Runtime Virtual Texture '{0}' streaming mips needs to be rebuilt."), FText::FromString(Name))); })
66       Иначе
68         Записывает в StreamingTexture значение InComponent->GetStreamingTexture()->GetVirtualTexture(ShadingPath)
73     Объявляет — IVirtualTexture* Producer = nullptr;
77     Если (StreamingTexture == nullptr)
80       Записывает в Producer значение new FRuntimeVirtualTextureProducer(ProducerDesc, RuntimeVirtualTextureId, MaterialType, bClearTextures, SceneInterface, Transform, Bounds, CustomMaterialData)
83       Записывает в MaxDirtyLevel значение ProducerDesc.MaxLevel
85     Иначе
88       Объявляет — FVTProducerDescription StreamingProducerDesc;
89       Объявляет — IVirtualTexture* StreamingProducer = RuntimeVirtualTexture::CreateStreamingTextureProducer(StreamingTexture, ProducerDesc, StreamingProducerDesc);
92       Цикл — for (uint32 LayerIndex = 0u; LayerIndex < ProducerDesc.NumTextureLayers; ++LayerIndex)
94         Записывает в ProducerDesc.LayerFallbackColor[LayerIndex] значение StreamingProducerDesc.LayerFallbackColor[LayerIndex]
97       Если (InComponent->IsStreamingLowMipsOnly())
101         Записывает в ProducerDesc.BlockWidthInTiles значение StreamingProducerDesc.BlockWidthInTiles
102         Записывает в ProducerDesc.BlockHeightInTiles значение StreamingProducerDesc.BlockHeightInTiles
103         Записывает в ProducerDesc.MaxLevel значение StreamingProducerDesc.MaxLevel
107       Записывает в Producer значение new FRuntimeVirtualTextureProducer(ProducerDesc, RuntimeVirtualTextureId, MaterialType, bClearTextures, SceneInterface, Transform, Bounds, CustomMaterialData)
110       Объявляет — const int32 NumLevels = (int32)FMath::CeilLogTwo(FMath::Max(ProducerDesc.BlockWidthInTiles, ProducerDesc.BlockHeightInTiles));
111       Объявляет — const int32 NumStreamingLevels = (int32)FMath::CeilLogTwo(FMath::Max(StreamingProducerDesc.BlockWidthInTiles, StreamingProducerDesc.BlockHeightInTiles));
112       Вызывает ensure(NumLevels >= NumStreamingLevels)
113       Объявляет — const int32 TransitionLevel = NumLevels - NumStreamingLevels;
115       Записывает в Producer значение RuntimeVirtualTexture::BindStreamingTextureProducer(Producer, StreamingProducer, TransitionLevel)
118       Записывает в MaxDirtyLevel значение TransitionLevel - 1
122     Записывает в VirtualTextureSize значение FIntPoint(ProducerDesc.BlockWidthInTiles * ProducerDesc.TileSize, ProducerDesc.BlockHeightInTiles * ProducerDesc.TileSize)
125     Вызывает VirtualTexture->Initialize(Producer, ProducerDesc, Transform, Bounds, URuntimeVirtualTexture::FOnReInitDelegate::CreateRaw(this, &FRuntimeVirtualTextureSceneProxy::MarkUnused))
128     Записывает в bAdaptive значение VirtualTexture->GetAdaptivePageTable()
130     Цикл — for (int32 Index = 0; Index < ERuntimeVirtualTextureShaderUniform_Count; ++Index)
132       Записывает в ShaderUniforms[Index] значение VirtualTexture->GetUniformParameter(Index)
136     Вызывает ENQUEUE_RENDER_COMMAND(GetProducerHandle)( [this, VirtualTexturePtr = VirtualTexture](FRHICommandList& RHICmdList) { ProducerHandle = VirtualTexturePtr->GetProducerHandle(); AllocatedVirtualTexture = VirtualTexturePtr->GetAllocatedVirtualTexture(); SpaceID = AllocatedVirtualTexture->GetSpaceID(); })
144   Иначе
148     Вызывает InComponent->GetVirtualTexture()->Release()
```

<a id="sym-1546210"></a>

## FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy::__anonba08301e0102

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 59 · function

```
FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy::__anonba08301e0102(FCoreDelegates::FSeverityMessageMap& OutMessages)
```

Лямбда AST · строки 59–63

```
58 Захват лямбды — [Name]
60 Вызывает OutMessages.Add( FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::Format(LOCTEXT("SVTInvalid", "Runtime Virtual Texture '{0}' streaming mips needs to be rebuilt."), FText::FromString(Name)))
```

<a id="sym-1546211"></a>

## FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy::__anonba08301e0202

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 138 · function

```
FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy::__anonba08301e0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 138–142

```
137 Захват лямбды — [this, VirtualTexturePtr = VirtualTexture]
139 Записывает в ProducerHandle значение VirtualTexturePtr->GetProducerHandle()
140 Записывает в AllocatedVirtualTexture значение VirtualTexturePtr->GetAllocatedVirtualTexture()
141 Записывает в SpaceID значение AllocatedVirtualTexture->GetSpaceID()
```

<a id="sym-1546212"></a>

## FRuntimeVirtualTextureSceneProxy::~FRuntimeVirtualTextureSceneProxy

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 153 · function

```
FRuntimeVirtualTextureSceneProxy::~FRuntimeVirtualTextureSceneProxy()
```

AST · строки 153–158

```
155 Ветка препроцессора — #if !UE_BUILD_SHIPPING
156   Вызывает FRendererOnScreenNotification::Get().Remove(OnScreenWarningDelegateHandle)
```

<a id="sym-1546213"></a>

## FRuntimeVirtualTextureSceneProxy::Release

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 160 · function

```
void FRuntimeVirtualTextureSceneProxy::Release()
```

AST · строки 160–167

```
162 Если (VirtualTexture != nullptr)
164   Вызывает VirtualTexture->Release()
165   Записывает в VirtualTexture значение nullptr
```

<a id="sym-1546214"></a>

## FRuntimeVirtualTextureSceneProxy::MarkUnused

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 169 · function

```
void FRuntimeVirtualTextureSceneProxy::MarkUnused()
```

AST · строки 169–179

```
171 Вызывает ENQUEUE_RENDER_COMMAND(GetProducerHandle)( [this](FRHICommandList& RHICmdList) { VirtualTexture = nullptr; ProducerHandle = {}; AllocatedVirtualTexture = nullptr; SpaceID = -1; })
```

<a id="sym-1546215"></a>

## FRuntimeVirtualTextureSceneProxy::MarkUnused::__anonba08301e0302

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 173 · function

```
FRuntimeVirtualTextureSceneProxy::MarkUnused::__anonba08301e0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 173–178

```
172 Захват лямбды — [this]
174 Записывает в VirtualTexture значение nullptr
175 Записывает в ProducerHandle значение {}
176 Записывает в AllocatedVirtualTexture значение nullptr
177 Записывает в SpaceID значение -1
```

<a id="sym-1546216"></a>

## GetUVRectFromWorldBounds

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 182 · function

```
FBox2D GetUVRectFromWorldBounds(FTransform const & InTransform,FBoxSphereBounds const & InBounds)
```

AST · строки 182–194

```
184 Объявляет — const FVector O = InTransform.GetTranslation();
185 Объявляет — const FVector U = InTransform.GetUnitAxis(EAxis::X) * 1.f / InTransform.GetScale3D().X;
186 Объявляет — const FVector V = InTransform.GetUnitAxis(EAxis::Y) * 1.f / InTransform.GetScale3D().Y;
187 Объявляет — const FVector P = InBounds.GetSphere().Center - O;
188 Объявляет — const FVector2D UVCenter = FVector2D(FVector::DotProduct(P, U), FVector::DotProduct(P, V));
189 Объявляет — const float Scale = FMath::Max(1.f / InTransform.GetScale3D().X, 1.f / InTransform.GetScale3D().Y);
190 Объявляет — const float UVRadius = InBounds.GetSphere().W * Scale;
191 Объявляет — const FVector2D UVExtent(UVRadius, UVRadius);
193 Возвращает FBox2D(UVCenter - UVExtent, UVCenter + UVExtent)
```

<a id="sym-1546217"></a>

## FRuntimeVirtualTextureSceneProxy::Dirty

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 196 · function

```
void FRuntimeVirtualTextureSceneProxy::Dirty(FBoxSphereBounds const & InBounds,EVTInvalidatePriority InInvalidatePriority)
```

AST · строки 196–227

```
199 Если (ProducerHandle.PackedValue != 0)
201   Объявляет — const FBox2D UVRect = GetUVRectFromWorldBounds(Transform, InBounds);
204   Объявляет — const FIntRect TextureRect(0, 0, VirtualTextureSize.X, VirtualTextureSize.Y);
205   Объявляет — FIntRect TexelRect( FMath::FloorToInt(UVRect.Min.X * VirtualTextureSize.X), FMath::FloorToInt(UVRect.Min.Y * VirtualTextureSize.Y), FMath::CeilToInt(UVRect.Max.X * VirtualTextureSize.X), FMath::CeilToInt(UVRect.Max.Y * VirtualTextureSize.Y));
210   Вызывает TexelRect.Clip(TextureRect)
213   Если (TexelRect.Min != TexelRect.Max)
215     Объявляет — FDirtyRect DirtyRect{ .Rect = TexelRect, .InvalidatePriority = InInvalidatePriority };
216     Объявляет — const bool bFirst = DirtyRects.Add(DirtyRect) == 0;
217     Если (bFirst)
219       Записывает в CombinedDirtyRect значение DirtyRect
221     Иначе
223       Вызывает CombinedDirtyRect.Union(DirtyRect)
```

<a id="sym-1546218"></a>

## FRuntimeVirtualTextureSceneProxy::FlushDirtyPages

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 229 · function

```
void FRuntimeVirtualTextureSceneProxy::FlushDirtyPages()
```

AST · строки 229–261

```
232 Если (MaxDirtyLevel >= 0 && CombinedDirtyRect.Rect.Width() != 0 && CombinedDirtyRect.Rect.Height() != 0)
236   Объявляет — const uint32 MaxAgeToKeepMapped = VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold();
241   Объявляет — bool bCombinedFlush = (DirtyRects.Num() > 2 || CombinedDirtyRect.Rect == FIntRect(0, 0, VirtualTextureSize.X, VirtualTextureSize.Y));
244   Обновляет bCombinedFlush операцией &= с (CombinedDirtyRect.InvalidatePriority == EVTInvalidatePriority::Normal)
246   Если (bCombinedFlush)
248     Вызывает FVirtualTextureSystem::Get().FlushCache(ProducerHandle, SpaceID, CombinedDirtyRect.Rect, MaxDirtyLevel, MaxAgeToKeepMapped, EVTInvalidatePriority::Normal)
250   Иначе
252     Перебор — for (const FDirtyRect& DirtyRect : DirtyRects)
254       Вызывает FVirtualTextureSystem::Get().FlushCache(ProducerHandle, SpaceID, DirtyRect.Rect, MaxDirtyLevel, MaxAgeToKeepMapped, DirtyRect.InvalidatePriority)
259 Вызывает DirtyRects.Reset()
260 Записывает в CombinedDirtyRect значение FDirtyRect()
```

<a id="sym-1546219"></a>

## FRuntimeVirtualTextureSceneProxy::RequestPreload

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 263 · function

```
void FRuntimeVirtualTextureSceneProxy::RequestPreload(FBoxSphereBounds const & InBounds,int32 InLevel)
```

AST · строки 263–271

```
266 Если (ProducerHandle.PackedValue != 0)
268   Объявляет — const FBox2D UVRect = GetUVRectFromWorldBounds(Transform, InBounds);
269   Вызывает FVirtualTextureSystem::Get().RequestTiles(AllocatedVirtualTexture, FVector2D::One(), FVector2D::Zero(), FVector2D::One(), UVRect.Min, UVRect.Max, InLevel)
```

<a id="sym-1546220"></a>

## FRuntimeVirtualTextureSceneProxy::GetUniformParameter

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.cpp, строка 273 · function

```
FVector4 FRuntimeVirtualTextureSceneProxy::GetUniformParameter(ERuntimeVirtualTextureShaderUniform UniformName) const
```

AST · строки 273–284

```
275 Объявляет — const int32 UniformIndex = (int32)UniformName;
277 Если (UniformIndex < ERuntimeVirtualTextureShaderUniform_Count)
279   Возвращает ShaderUniforms[UniformIndex]
282 Вызывает checkNoEntry()
283 Возвращает FVector4::Zero()
```

<a id="sym-1546221"></a>

## FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 18 · prototype

```
FRuntimeVirtualTextureSceneProxy::FRuntimeVirtualTextureSceneProxy(URuntimeVirtualTextureComponent * InComponent)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546209)

Комментарий исходника

```
Constructor initializes resources for the URuntimeVirtualTexture associated with the provided component.
```

<a id="sym-1546222"></a>

## FRuntimeVirtualTextureSceneProxy::~FRuntimeVirtualTextureSceneProxy

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 19 · prototype

```
FRuntimeVirtualTextureSceneProxy::~FRuntimeVirtualTextureSceneProxy()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546212)

<a id="sym-1546223"></a>

## FRuntimeVirtualTextureSceneProxy::Release

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 25 · prototype

```
void FRuntimeVirtualTextureSceneProxy::Release()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546213)

Комментарий исходника

```
Release the object and it's associated runtime virtual texture resources. 
Call this on the main thread before deferring deletion to happen on the render thread.
```

<a id="sym-1546224"></a>

## FRuntimeVirtualTextureSceneProxy::MarkUnused

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 28 · prototype

```
void FRuntimeVirtualTextureSceneProxy::MarkUnused()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546214)

Комментарий исходника

```
Mark the object as no longer used. This can happen in the edge case where two components in a scene use the same runtime virtual texture asset.
```

<a id="sym-1546225"></a>

## FRuntimeVirtualTextureSceneProxy::Dirty

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 36 · prototype

```
void FRuntimeVirtualTextureSceneProxy::Dirty(FBoxSphereBounds const & Bounds,EVTInvalidatePriority InvalidatePriority)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546217)

Комментарий исходника

```
Mark an area of the associated runtime virtual texture as dirty. 
@param Bounds World-space bounds of the area of the runtime virtual texture to invalidate
@param Priority Allows the affected pages to get processed in priority. This allows increased responsiveness when 
 there are more pages being updated than can be handled in a given frame (when throttling)
```

<a id="sym-1546226"></a>

## FRuntimeVirtualTextureSceneProxy::FlushDirtyPages

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 39 · prototype

```
void FRuntimeVirtualTextureSceneProxy::FlushDirtyPages()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546218)

Комментарий исходника

```
Flush the cached physical pages of the virtual texture at the given world space bounds.
```

<a id="sym-1546227"></a>

## FRuntimeVirtualTextureSceneProxy::RequestPreload

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 42 · prototype

```
void FRuntimeVirtualTextureSceneProxy::RequestPreload(FBoxSphereBounds const & Bounds,int32 Level)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546219)

Комментарий исходника

```
Request preload of an area of the associated runtime virtual texture at a given mip level.
```

<a id="sym-1546228"></a>

## FRuntimeVirtualTextureSceneProxy::IsAdaptive

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 45 · function

```
bool FRuntimeVirtualTextureSceneProxy::IsAdaptive() const
```

AST · строки 45–45

```
45 Возвращает bAdaptive
```

<a id="sym-1546229"></a>

## FRuntimeVirtualTextureSceneProxy::GetMaterialType

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 46 · function

```
ERuntimeVirtualTextureMaterialType FRuntimeVirtualTextureSceneProxy::GetMaterialType() const
```

AST · строки 46–46

```
46 Возвращает MaterialType
```

<a id="sym-1546230"></a>

## FRuntimeVirtualTextureSceneProxy::GetBounds

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 47 · function

```
const FBox & FRuntimeVirtualTextureSceneProxy::GetBounds() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Bounds
```

<a id="sym-1546231"></a>

## FRuntimeVirtualTextureSceneProxy::GetUniformParameter

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 48 · prototype

```
FVector4 FRuntimeVirtualTextureSceneProxy::GetUniformParameter(ERuntimeVirtualTextureShaderUniform UniformName) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546220)

<a id="sym-1546232"></a>

## FRuntimeVirtualTextureSceneProxy::GetAllocatedVirtualTexture

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 49 · function

```
const IAllocatedVirtualTexture * FRuntimeVirtualTextureSceneProxy::GetAllocatedVirtualTexture() const
```

AST · строки 49–49

```
49 Возвращает AllocatedVirtualTexture
```

<a id="sym-1546233"></a>

## FRuntimeVirtualTextureSceneProxy::FDirtyRect::Union

Source/Runtime/Renderer/Private/VT/RuntimeVirtualTextureSceneProxy.h, строка 94 · function

```
void FRuntimeVirtualTextureSceneProxy::FDirtyRect::Union(const FDirtyRect & InOther)
```

AST · строки 94–98

```
96 Вызывает Rect.Union(InOther.Rect)
97 Записывает в InvalidatePriority значение static_cast<EVTInvalidatePriority>(FMath::Max(static_cast<uint8>(InvalidatePriority), static_cast<uint8>(InOther.InvalidatePriority)))
```

<a id="sym-1546234"></a>

## FTexturePageLocks::FTexturePageLocks

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 5 · function

```
FTexturePageLocks::FTexturePageLocks()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1546235"></a>

## FTexturePageLocks::AcquireIndex

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 9 · function

```
uint32 FTexturePageLocks::AcquireIndex()
```

AST · строки 9–19

```
11 Если (FreeIndices.Num() > 0)
13   Возвращает FreeIndices.Pop()
15 Вызывает LockedTiles.AddDefaulted()
16 Объявляет — const uint32 Index = LockCounts.AddZeroed();
17 Вызывает check(LockedTiles.Num() == LockCounts.Num())
18 Возвращает Index
```

<a id="sym-1546236"></a>

## FTexturePageLocks::Lock

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 21 · function

```
bool FTexturePageLocks::Lock(const FVirtualTextureLocalTile & Tile)
```

AST · строки 21–42

```
23 Объявляет — const uint16 Hash = Tile.GetMurmurHash();
24 Цикл — for (uint32 Index = TileHash.First(Hash); TileHash.IsValid(Index); Index = TileHash.Next(Index))
26   Если (LockedTiles[Index] == Tile)
28     Объявляет — const uint32 PrevLockCount = LockCounts[Index];
29     Вызывает check(PrevLockCount > 0u)
30     Вызывает check(PrevLockCount < 0xffff)
31     Записывает в LockCounts[Index] значение PrevLockCount + 1u
32     Возвращает false
36 Объявляет — const uint32 Index = AcquireIndex();
37 Записывает в LockedTiles[Index] значение Tile
38 Записывает в LockCounts[Index] значение 1u
39 Вызывает TileHash.Add(Hash, Index)
40 Вызывает ProducerToTileIndex.Add(MurmurFinalize32(Tile.PackedProducerHandle), Index)
41 Возвращает true
```

<a id="sym-1546237"></a>

## FTexturePageLocks::Unlock

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 44 · function

```
bool FTexturePageLocks::Unlock(const FVirtualTextureLocalTile & Tile)
```

AST · строки 44–72

```
46 Объявляет — const uint16 Hash = Tile.GetMurmurHash();
47 Цикл — for (uint32 Index = TileHash.First(Hash); TileHash.IsValid(Index); Index = TileHash.Next(Index))
49   Если (LockedTiles[Index] == Tile)
51     Объявляет — const uint32 PrevLockCount = LockCounts[Index];
52     Вызывает check(PrevLockCount > 0u)
53     Если (PrevLockCount == 1u)
56       Вызывает FreeIndices.Add(Index)
57       Вызывает TileHash.Remove(Hash, Index)
58       Вызывает ProducerToTileIndex.Remove(MurmurFinalize32(Tile.PackedProducerHandle), Index)
59       Записывает в LockCounts[Index] значение 0u
60       Записывает в LockedTiles[Index].PackedValue значение 0u
61       Возвращает true
65     Записывает в LockCounts[Index] значение PrevLockCount - 1u
66     Возвращает false
71 Возвращает false
```

<a id="sym-1546238"></a>

## FTexturePageLocks::ForceUnlockAll

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 74 · function

```
void FTexturePageLocks::ForceUnlockAll(const FVirtualTextureProducerHandle & ProducerHandle,TArray<FVirtualTextureLocalTile> & OutUnlockedTiles)
```

AST · строки 74–98

```
76 Объявляет — TArray<int32, TInlineAllocator<32>> TileIndicesToUnlock;
78 Объявляет — const uint32 Hash = MurmurFinalize32(ProducerHandle.PackedValue);
79 Цикл — for (uint32 Index = ProducerToTileIndex.First(Hash); ProducerToTileIndex.IsValid(Index); Index = ProducerToTileIndex.Next(Index))
81   Если (LockedTiles[Index].PackedProducerHandle == ProducerHandle.PackedValue && LockCounts[Index] > 0u)
83     Вызывает TileIndicesToUnlock.Add(Index)
87 Перебор — for (int32 Index : TileIndicesToUnlock)
89   Объявляет — const FVirtualTextureLocalTile& Tile = LockedTiles[Index];
90   Вызывает check(Tile.GetProducerHandle() == ProducerHandle)
91   Вызывает OutUnlockedTiles.Add(Tile)
92   Вызывает FreeIndices.Add(Index)
93   Вызывает TileHash.Remove(Tile.GetMurmurHash(), Index)
94   Вызывает ProducerToTileIndex.Remove(MurmurFinalize32(Tile.PackedProducerHandle), Index)
95   Записывает в LockCounts[Index] значение 0u
96   Записывает в LockedTiles[Index].PackedValue значение 0u
```

<a id="sym-1546239"></a>

## FTexturePageLocks::IsLocked

Source/Runtime/Renderer/Private/VT/TexturePageLocks.cpp, строка 100 · function

```
bool FTexturePageLocks::IsLocked(const FVirtualTextureLocalTile & Tile) const
```

AST · строки 100–114

```
102 Объявляет — const uint16 Hash = Tile.GetMurmurHash();
103 Цикл — for (uint32 Index = TileHash.First(Hash); TileHash.IsValid(Index); Index = TileHash.Next(Index))
105   Если (LockedTiles[Index] == Tile)
108     Вызывает check(LockCounts[Index] > 0u)
109     Возвращает true
113 Возвращает false
```

<a id="sym-1546240"></a>

## FTexturePageLocks::FTexturePageLocks

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 17 · prototype

```
FTexturePageLocks::FTexturePageLocks()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546234)

<a id="sym-1546241"></a>

## FTexturePageLocks::Lock

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 20 · prototype

```
bool FTexturePageLocks::Lock(const FVirtualTextureLocalTile & Tile)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546236)

Комментарий исходника

```
Lock/Unlock return true if the lock state was changed
```

<a id="sym-1546242"></a>

## FTexturePageLocks::Unlock

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 21 · prototype

```
bool FTexturePageLocks::Unlock(const FVirtualTextureLocalTile & Tile)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546237)

<a id="sym-1546243"></a>

## FTexturePageLocks::ForceUnlockAll

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 24 · prototype

```
void FTexturePageLocks::ForceUnlockAll(const FVirtualTextureProducerHandle & ProducerHandle,TArray<FVirtualTextureLocalTile> & OutUnlockedTiles)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546238)

Комментарий исходника

```
Force-unlock all tiles using the given producer, returns list of all tiles that were unlocked
```

<a id="sym-1546244"></a>

## FTexturePageLocks::IsLocked

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 26 · prototype

```
bool FTexturePageLocks::IsLocked(const FVirtualTextureLocalTile & Tile) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546239)

<a id="sym-1546245"></a>

## FTexturePageLocks::AcquireIndex

Source/Runtime/Renderer/Private/VT/TexturePageLocks.h, строка 29 · prototype

```
uint32 FTexturePageLocks::AcquireIndex()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546235)

<a id="sym-1546246"></a>

## EncodeSortKey

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 8 · function

```
uint32 EncodeSortKey(uint8 vLevel,uint32 vAddress)
```

AST · строки 8–14

```
10 Объявляет — uint32 Key;
11 Записывает в Key значение vAddress << 0
12 Обновляет Key операцией |= с (uint32)vLevel << 24
13 Возвращает Key
```

<a id="sym-1546247"></a>

## DecodeSortKey

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 16 · function

```
void DecodeSortKey(uint32 Key,uint8 & vLevel,uint32 & vAddress)
```

AST · строки 16–20

```
18 Записывает в vAddress значение (Key >> 0) & 0x00ffffffu
19 Записывает в vLevel значение (Key >> 24)
```

<a id="sym-1546248"></a>

## FTexturePageMap::FTexturePageMap

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 23 · function

```
FTexturePageMap::FTexturePageMap()
```

AST · строки 23–30

```
24 Инициализирует — : LayerIndex(0u) , vDimensions(0u) , HashTable(4096u) , MappedPageCount(0u) , SortedKeysDirty(false)
29 Пустое тело функции.
```

<a id="sym-1546249"></a>

## FTexturePageMap::~FTexturePageMap

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 32 · function

```
FTexturePageMap::~FTexturePageMap()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1546250"></a>

## FTexturePageMap::Initialize

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 36 · function

```
void FTexturePageMap::Initialize(uint32 InSize,uint32 InLayerIndex,uint32 InDimensions)
```

AST · строки 36–49

```
38 Вызывает Pages.Empty(InSize + PageListHead_Count)
39 Цикл — for (uint32 ListHeadIndex = 0u; ListHeadIndex < PageListHead_Count; ++ListHeadIndex)
41   Объявляет — FPageEntry& ListHead = Pages.AddDefaulted_GetRef();
42   Записывает в ListHead.NextIndex значение ListHead.PrevIndex = ListHeadIndex
45 Записывает в LayerIndex значение InLayerIndex
46 Записывает в vDimensions значение InDimensions
47 Вызывает HashTable.Resize(InSize)
48 Вызывает SortedKeys.Reserve(InSize)
```

<a id="sym-1546251"></a>

## FTexturePageMap::FindPageIndex

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 51 · function

```
uint32 FTexturePageMap::FindPageIndex(uint8 vLogSize,uint32 vAddress) const
```

AST · строки 51–65

```
53 Объявляет — const FTexturePage CheckPage(vLogSize, vAddress);
54 Объявляет — const uint16 Hash = MurmurFinalize32(CheckPage.Packed);
55 Цикл — for (uint32 PageIndex = HashTable.First(Hash); HashTable.IsValid(PageIndex); PageIndex = HashTable.Next(PageIndex))
57   Объявляет — const FPageEntry& Entry = Pages[PageIndex];
58   Если (Entry.Page == CheckPage)
60     Возвращает PageIndex
64 Возвращает ~0u
```

<a id="sym-1546252"></a>

## FTexturePageMap::FindPageAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 67 · function

```
uint32 FTexturePageMap::FindPageAddress(uint8 vLogSize,uint32 vAddress) const
```

AST · строки 67–71

```
69 Объявляет — const uint32 Index = FindPageIndex(vLogSize, vAddress);
70 Возвращает Index != ~0u ? Pages[Index].pAddress : ~0u
```

<a id="sym-1546253"></a>

## FTexturePageMap::FindPagePhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 73 · function

```
FPhysicalSpaceIDAndAddress FTexturePageMap::FindPagePhysicalSpaceIDAndAddress(uint8 vLogSize,uint32 vAddress) const
```

AST · строки 73–78

```
75 Объявляет — const FTexturePage CheckPage(vLogSize, vAddress);
76 Объявляет — const uint16 Hash = MurmurFinalize32(CheckPage.Packed);
77 Возвращает FindPagePhysicalSpaceIDAndAddress(CheckPage, Hash)
```

<a id="sym-1546254"></a>

## FTexturePageMap::FindNearestPageIndex

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 80 · function

```
uint32 FTexturePageMap::FindNearestPageIndex(uint8 vLogSize,uint32 vAddress,uint8 MaxLevel) const
```

AST · строки 80–95

```
82 Цикл с условием — while (vLogSize <= MaxLevel)
84   Объявляет — const uint32 Index = FindPageIndex(vLogSize, vAddress);
85   Если (Index != ~0u)
87     Возвращает Index
90   Операция — vLogSize++
91   Обновляет vAddress операцией &= с ~0u << (vDimensions * vLogSize)
94 Возвращает ~0u
```

<a id="sym-1546255"></a>

## FTexturePageMap::FindNearestPageAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 97 · function

```
uint32 FTexturePageMap::FindNearestPageAddress(uint8 vLogSize,uint32 vAddress) const
```

AST · строки 97–101

```
99 Объявляет — const uint32 Index = FindNearestPageIndex(vLogSize, vAddress, VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE - 1u);
100 Возвращает Index != ~0u ? Pages[Index].pAddress : ~0u
```

<a id="sym-1546256"></a>

## FTexturePageMap::FindNearestPageLevel

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 103 · function

```
uint32 FTexturePageMap::FindNearestPageLevel(uint8 vLogSize,uint32 vAddress) const
```

AST · строки 103–111

```
105 Объявляет — const uint32 Index = FindNearestPageIndex(vLogSize, vAddress, VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE - 1u);
106 Если (Index != ~0u)
108   Возвращает Pages[Index].Local_vLevel
110 Возвращает 0xff
```

<a id="sym-1546257"></a>

## FTexturePageMap::UnmapPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 113 · function

```
void FTexturePageMap::UnmapPage(FVirtualTextureSystem * System,FVirtualTextureSpace * Space,uint8 vLogSize,uint32 vAddress,bool bMapAncestorPage)
```

AST · строки 113–175

```
115 Объявляет — const uint32 PageIndex = FindPageIndex(vLogSize, vAddress);
116 Вызывает check(PageIndex != ~0u)
118 Объявляет — const FTexturePage Page(vLogSize, vAddress);
119 Объявляет — const FPageEntry& Entry = Pages[PageIndex];
120 Вызывает check(Entry.Page == Page)
123 Объявляет — const uint16 Hash = MurmurFinalize32(Page.Packed);
124 Вызывает HashTable.Remove(Hash, PageIndex)
126 Если (bMapAncestorPage)
128   Объявляет — const uint32 Parent_vLogSize = vLogSize + 1;
129   Объявляет — const uint32 Parent_vAddress = vAddress & (~0u << (vDimensions * Parent_vLogSize));
130   Объявляет — const uint32 AncestorIndex = FindNearestPageIndex(Parent_vLogSize, Parent_vAddress, Entry.MaxLevel);
131   Если (AncestorIndex != ~0u)
135     Объявляет — const FPageEntry& AncestorPage = Pages[AncestorIndex];
136     Вызывает check(AncestorPage.PackedProducerHandle == Entry.PackedProducerHandle)
137     Вызывает check(AncestorPage.PhysicalSpaceID == Entry.PhysicalSpaceID)
138     Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = System->GetPhysicalSpace(AncestorPage.PhysicalSpaceID);
139     Вызывает Space->QueueUpdate(LayerIndex, vLogSize, vAddress, AncestorPage.Local_vLevel, PhysicalSpace->GetPhysicalLocation(AncestorPage.pAddress))
145 Объявляет — bool bFoundInAddIndexes = false;
146 Цикл — for (int32 AddIndex = 0; AddIndex < SortedAddIndexes.Num(); ++AddIndex)
148   Если ((SortedAddIndexes[AddIndex] & 0xffffffff) == PageIndex)
150     Записывает в bFoundInAddIndexes значение true
151     Вызывает SortedAddIndexes.RemoveAtSwap(AddIndex, EAllowShrinking::No)
152     Выходит из ближайшего цикла или switch — break;
156 Если (!bFoundInAddIndexes)
158   Объявляет — const uint32 OldKey = EncodeSortKey(vLogSize, vAddress);
159   Объявляет — const uint32 OldIndex = LowerBound(0, SortedKeys.Num(), OldKey, ~0u);
160   Вызывает check(SortedKeys[OldIndex] == OldKey)
161   Вызывает checkSlow(UpperBound(0, SortedKeys.Num(), OldKey, ~0u) == OldIndex + 1u)
162   Вызывает checkSlow(!SortedSubIndexes.Contains(OldIndex))
164   Вызывает SortedSubIndexes.Add(OldIndex)
167 Вызывает RemovePageFromList(PageIndex)
168 Вызывает AddPageToList(PageListHead_Unmapped, PageIndex)
170 Вызывает check(MappedPageCount > 0u)
171 Операция — --MappedPageCount
173 Записывает в SortedKeysDirty значение true
```

<a id="sym-1546258"></a>

## FTexturePageMap::MapPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 177 · function

```
void FTexturePageMap::MapPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint32 PackedProducerHandle,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel,uint16 pAddress)
```

AST · строки 177–226

```
179 Ветка препроцессора — #if DO_GUARD_SLOW
180   Объявляет — const uint32 PrevPageIndex = FindPageIndex(vLogSize, vAddress);
181   Вызывает checkSlow(PrevPageIndex == ~0u)
184 Ветка препроцессора — #if DO_CHECK
186   Если (vLogSize < MaxLevel)
188     Объявляет — const uint32 Parent_vLogSize = vLogSize + 1;
189     Объявляет — const uint32 Parent_vAddress = vAddress & (~0u << (vDimensions * Parent_vLogSize));
190     Объявляет — const uint32 AncestorIndex = FindNearestPageIndex(Parent_vLogSize, Parent_vAddress, MaxLevel);
191     Если (AncestorIndex != ~0u)
193       Объявляет — const FPageEntry& AncestorPage = Pages[AncestorIndex];
194       Вызывает check(AncestorPage.PackedProducerHandle == PackedProducerHandle)
195       Вызывает check(AncestorPage.PhysicalSpaceID == PhysicalSpace->GetID())
200 Объявляет — const FTexturePage Page(vLogSize, vAddress);
201 Объявляет — const uint32 PageIndex = AcquirePage();
202 Вызывает check(PageIndex > 0u)
203 Объявляет — FPageEntry& Entry = Pages[PageIndex];
204 Записывает в Entry.Page значение Page
205 Записывает в Entry.PackedProducerHandle значение PackedProducerHandle
206 Записывает в Entry.pAddress значение pAddress
207 Записывает в Entry.MaxLevel значение MaxLevel
208 Записывает в Entry.Local_vLevel значение Local_vLevel
209 Записывает в Entry.PhysicalSpaceID значение PhysicalSpace->GetID()
211 Операция — ++MappedPageCount
212 Вызывает AddPageToList(PageListHead_Mapped, PageIndex)
215 Объявляет — const uint32 NewKey = EncodeSortKey(vLogSize, vAddress);
216 Объявляет — const uint32 NewIndex = UpperBound(0, SortedKeys.Num(), NewKey, ~0u);
217 Вызывает SortedAddIndexes.Add(((uint64)NewIndex << 32) | PageIndex)
220 Объявляет — const uint16 Hash = MurmurFinalize32(Page.Packed);
221 Вызывает HashTable.Add(Hash, PageIndex)
222 Вызывает Space->QueueUpdate(LayerIndex, vLogSize, vAddress, Local_vLevel, PhysicalSpace->GetPhysicalLocation(pAddress))
225 Записывает в SortedKeysDirty значение true
```

<a id="sym-1546259"></a>

## FTexturePageMap::InvalidateUnmappedRootPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 228 · function

```
void FTexturePageMap::InvalidateUnmappedRootPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint32 PackedProducerHandle,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel)
```

AST · строки 228–234

```
231 Вызывает check(FindPageIndex(vLogSize, vAddress) == ~0u)
233 Вызывает Space->QueueUpdate(LayerIndex, vLogSize, vAddress, Local_vLevel, FIntVector::ZeroValue)
```

<a id="sym-1546260"></a>

## FTexturePageMap::GetMappedPagesInRange

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 236 · function

```
void FTexturePageMap::GetMappedPagesInRange(uint32 vAddress,uint32 Width,uint32 Height,TArray<FMappedTexturePage> & OutMappedPages) const
```

AST · строки 236–270

```
238 Объявляет — const uint32 vTileX0 = FMath::ReverseMortonCode2(vAddress);
239 Объявляет — const uint32 vTileY0 = FMath::ReverseMortonCode2(vAddress >> 1);
240 Объявляет — const uint32 vTileX1 = vTileX0 + Width;
241 Объявляет — const uint32 vTileY1 = vTileY0 + Height;
242 Объявляет — const uint32 vAddressMax = FMath::MortonCode2(vTileX1) | (FMath::MortonCode2(vTileY1) << 1);
244 Объявляет — uint32 PageIndex = Pages[PageListHead_Mapped].NextIndex;
245 Объявляет — uint32 CheckPageCount = 0u;
246 Цикл с условием — while (PageIndex != PageListHead_Mapped)
248   Объявляет — const FPageEntry& Entry = Pages[PageIndex];
249   Если (Entry.Page.vAddress >= vAddress && Entry.Page.vAddress < vAddressMax)
251     Объявляет — const uint32 vTileX = FMath::ReverseMortonCode2(Entry.Page.vAddress);
252     Объявляет — const uint32 vTileY = FMath::ReverseMortonCode2(Entry.Page.vAddress >> 1);
253     Если (vTileX >= vTileX0 && vTileY >= vTileY0 && vTileX < vTileX1 && vTileY < vTileY1)
258       Объявляет — FMappedTexturePage& OutPage = OutMappedPages.AddDefaulted_GetRef();
259       Записывает в OutPage.Page значение Entry.Page
260       Записывает в OutPage.pAddress значение Entry.pAddress
261       Записывает в OutPage.PhysicalSpaceID значение Entry.PhysicalSpaceID
262       Записывает в OutPage.Local_vLevel значение Entry.Local_vLevel
266   Записывает в PageIndex значение Entry.NextIndex
267   Операция — ++CheckPageCount
269 Вызывает check(MappedPageCount == CheckPageCount)
```

<a id="sym-1546261"></a>

## FTexturePageMap::BuildSortedKeys

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 273 · function

```
void FTexturePageMap::BuildSortedKeys()
```

AST · строки 273–350

```
275 Вызывает checkSlow(SortedSubIndexes.Num() || SortedAddIndexes.Num())
277 Вызывает SortedSubIndexes.Sort()
278 Вызывает SortedAddIndexes.Sort( [this](const uint64& A, const uint64& B) { const FPageEntry& PageA = Pages[(uint32)A]; const FPageEntry& PageB = Pages[(uint32)B]; uint32 KeyA = EncodeSortKey(PageA.Page.vLogSize, PageA.Page.vAddress); uint32 KeyB = EncodeSortKey(PageB.Page.vLogSize, PageB.Page.vAddress); return KeyA < KeyB; })
291 Вызывает Exchange(SortedKeys, UnsortedKeys)
292 Вызывает Exchange(SortedAddresses, UnsortedAddresses)
294 Объявляет — uint32 NumUnsorted = UnsortedKeys.Num();
295 Вызывает SortedKeys.SetNum(NumUnsorted + SortedAddIndexes.Num() - SortedSubIndexes.Num(), EAllowShrinking::No)
296 Вызывает SortedAddresses.SetNum(NumUnsorted + SortedAddIndexes.Num() - SortedSubIndexes.Num(), EAllowShrinking::No)
298 Объявляет — int32 SubI = 0;
299 Объявляет — int32 AddI = 0;
300 Объявляет — int32 UnsortedI = 0;
301 Объявляет — int32 SortedI = 0;
303 Цикл с условием — while (SortedI < SortedKeys.Num())
305   Объявляет — const uint32 SubIndex = SubI < SortedSubIndexes.Num() ? SortedSubIndexes[SubI] : NumUnsorted;
306   Объявляет — const uint32 AddIndex = AddI < SortedAddIndexes.Num() ? (SortedAddIndexes[AddI] >> 32) : NumUnsorted;
307   Объявляет — const uint32 MinIndex = FMath::Min(SubIndex, AddIndex);
309   Вызывает check(MinIndex >= (uint32)UnsortedI)
310   Если (MinIndex > (uint32)UnsortedI)
312     Объявляет — const uint32 Interval = MinIndex - UnsortedI;
313     Вызывает FMemory::Memcpy(&SortedKeys[SortedI], &UnsortedKeys[UnsortedI], Interval * sizeof(uint32))
314     Вызывает FMemory::Memcpy(&SortedAddresses[SortedI], &UnsortedAddresses[UnsortedI], Interval * sizeof(FPhysicalSpaceIDAndAddress))
316     Обновляет UnsortedI операцией += с Interval
317     Обновляет SortedI операцией += с Interval
319     Если (SortedI >= SortedKeys.Num())
320       Выходит из ближайшего цикла или switch — break;
323   Если (SubIndex < AddIndex)
325     Вызывает checkSlow(SubI < SortedSubIndexes.Num())
328     Операция — UnsortedI++
329     Операция — SubI++
331   Иначе
333     Вызывает checkSlow(AddI < SortedAddIndexes.Num())
336     Объявляет — const uint32 PageIndex = (uint32)SortedAddIndexes[AddI];
337     Объявляет — const FPageEntry& Entry = Pages[PageIndex];
338     Записывает в SortedKeys[SortedI] значение EncodeSortKey(Entry.Page.vLogSize, Entry.Page.vAddress)
339     Записывает в SortedAddresses[SortedI] значение FPhysicalSpaceIDAndAddress(Entry.PhysicalSpaceID, Entry.pAddress)
341     Операция — SortedI++
342     Операция — AddI++
346 Вызывает SortedSubIndexes.Reset()
347 Вызывает SortedAddIndexes.Reset()
349 Записывает в SortedKeysDirty значение false
```

<a id="sym-1546262"></a>

## FTexturePageMap::BuildSortedKeys::__anona6046dfe0102

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 280 · function

```
FTexturePageMap::BuildSortedKeys::__anona6046dfe0102(const uint64& A, const uint64& B)
```

Лямбда AST · строки 280–288

```
279 Захват лямбды — [this]
281 Объявляет — const FPageEntry& PageA = Pages[(uint32)A];
282 Объявляет — const FPageEntry& PageB = Pages[(uint32)B];
284 Объявляет — uint32 KeyA = EncodeSortKey(PageA.Page.vLogSize, PageA.Page.vAddress);
285 Объявляет — uint32 KeyB = EncodeSortKey(PageB.Page.vLogSize, PageB.Page.vAddress);
287 Возвращает KeyA < KeyB
```

<a id="sym-1546263"></a>

## FTexturePageMap::ReleaseUnmappedPages

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 352 · function

```
void FTexturePageMap::ReleaseUnmappedPages()
```

AST · строки 352–368

```
354 Объявляет — uint32 PageIndex = Pages[PageListHead_Unmapped].NextIndex;
355 Объявляет — uint32 CheckUnmappedCount = 0u;
356 Цикл с условием — while (PageIndex != PageListHead_Unmapped)
358   Объявляет — FPageEntry& Entry = Pages[PageIndex];
359   Объявляет — const uint32 NextPageIndex = Entry.NextIndex;
360   Записывает в Entry.Page.Packed значение ~0u
361   Записывает в Entry.Packed значение ~0u
362   Вызывает RemovePageFromList(PageIndex)
363   Вызывает AddPageToList(PageListHead_Free, PageIndex)
364   Записывает в PageIndex значение NextPageIndex
365   Операция — ++CheckUnmappedCount
367 Вызывает check(Pages[PageListHead_Unmapped].NextIndex == PageListHead_Unmapped)
```

<a id="sym-1546264"></a>

## FTexturePageMap::LowerBound

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 373 · function

```
uint32 FTexturePageMap::LowerBound(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

AST · строки 373–387

```
375 Цикл с условием — while (Min != Max)
377   Объявляет — uint32 Mid = Min + (Max - Min) / 2;
378   Объявляет — uint32 Key = SortedKeys[Mid] & Mask;
380   Если (SearchKey <= Key)
381     Записывает в Max значение Mid
382   Иначе
383     Записывает в Min значение Mid + 1
386 Возвращает Min
```

<a id="sym-1546265"></a>

## FTexturePageMap::UpperBound

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 392 · function

```
uint32 FTexturePageMap::UpperBound(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

AST · строки 392–406

```
394 Цикл с условием — while (Min != Max)
396   Объявляет — uint32 Mid = Min + (Max - Min) / 2;
397   Объявляет — uint32 Key = SortedKeys[Mid] & Mask;
399   Если (SearchKey < Key)
400     Записывает в Max значение Mid
401   Иначе
402     Записывает в Min значение Mid + 1
405 Возвращает Min
```

<a id="sym-1546266"></a>

## FTexturePageMap::EqualRange

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 411 · function

```
uint64 FTexturePageMap::EqualRange(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

AST · строки 411–435

```
413 Цикл с условием — while (Min != Max)
415   Объявляет — uint32 Mid = Min + (Max - Min) / 2;
416   Объявляет — uint32 Key = SortedKeys[Mid] & Mask;
418   Если (SearchKey < Key)
420     Записывает в Max значение Mid
422   Иначе
422     Если (SearchKey > Key)
424       Записывает в Min значение Mid + 1
426     Иначе
428       Записывает в Min значение LowerBound(Min, Mid, SearchKey, Mask)
429       Записывает в Max значение UpperBound(Mid + 1, Max, SearchKey, Mask)
430       Возвращает Min | ((uint64)Max << 32)
434 Возвращает 0
```

<a id="sym-1546267"></a>

## FTexturePageMap::RefreshEntirePageTable

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 437 · function

```
void FTexturePageMap::RefreshEntirePageTable(FVirtualTextureSystem * System,TArray<FPageTableUpdate> * Output)
```

AST · строки 437–460

```
439 Если (SortedKeysDirty)
441   Вызывает BuildSortedKeys()
444 Цикл — for (int i = SortedKeys.Num() - 1; i >= 0; i--)
446   Объявляет — FPageTableUpdate Update;
447   Вызывает DecodeSortKey(SortedKeys[i], Update.vLevel, Update.vAddress)
448   Объявляет — const FPhysicalSpaceIDAndAddress& PhysicalAddress = SortedAddresses[i];
449   Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = System->GetPhysicalSpace(PhysicalAddress.PhysicalSpaceID);
450   Записывает в Update.pTileLocation значение PhysicalSpace->GetPhysicalLocation(PhysicalAddress.pAddress)
451   Записывает в Update.vLogSize значение Update.vLevel
453   Цикл — for (int Mip = Update.vLevel; Mip >= 0; Mip--)
455     Вызывает Output[Mip].Add(Update)
459 Вызывает ReleaseUnmappedPages()
```

<a id="sym-1546268"></a>

## FTexturePageMap::ExpandPageTableUpdatePainters

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 471 · function

```
void FTexturePageMap::ExpandPageTableUpdatePainters(FVirtualTextureSystem * System,FPageTableUpdate Update,TArray<FPageTableUpdate> * Output)
```

AST · строки 471–534

```
473 Если (SortedKeysDirty)
475   Вызывает BuildSortedKeys()
478 Объявляет — static TArray< FPageTableUpdate > LoopOutput;
480 Вызывает LoopOutput.Reset()
482 Объявляет — uint8 vLogSize = Update.vLogSize;
483 Объявляет — uint32 vAddress = Update.vAddress;
485 Вызывает Output[vLogSize].Add(Update)
488 Вызывает LoopOutput.Add(Update)
490 Объявляет — uint32 SearchRange = SortedKeys.Num();
492 Цикл — for (uint32 Mip = vLogSize; Mip > 0; )
494   Операция — Mip--
495   Объявляет — uint32 SearchKey = EncodeSortKey(Mip, vAddress);
496   Объявляет — uint32 Mask = ~0u << (vDimensions * vLogSize);
498   Объявляет — uint64 DescendantRange = EqualRange(0, SearchRange, SearchKey, Mask);
499   Если (DescendantRange != 0)
501     Объявляет — uint32 DescendantMin = (uint32)DescendantRange;
502     Объявляет — uint32 DescendantMax = DescendantRange >> 32;
505     Записывает в SearchRange значение DescendantMin
507     Цикл — for (uint32 DescendantIndex = DescendantMin; DescendantIndex < DescendantMax; DescendantIndex++)
509       Вызывает checkSlow(SearchKey == (SortedKeys[DescendantIndex] & Mask))
511       Объявляет — FPageTableUpdate Descendant;
512       Объявляет — uint8 Descendant_Level;
513       Вызывает DecodeSortKey(SortedKeys[DescendantIndex], Descendant_Level, Descendant.vAddress)
514       Объявляет — const FPhysicalSpaceIDAndAddress& PhysicalAddress = SortedAddresses[DescendantIndex];
515       Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = System->GetPhysicalSpace(PhysicalAddress.PhysicalSpaceID);
516       Записывает в Descendant.pTileLocation значение PhysicalSpace->GetPhysicalLocation(PhysicalAddress.pAddress)
518       Записывает в Descendant.vLevel значение Mip
519       Записывает в Descendant.vLogSize значение Mip
520       Вызывает checkSlow(Descendant_Level == Mip)
523       Объявляет — uint32 Ancestor_vAddress = Descendant.vAddress & (~0u << (vDimensions * vLogSize));
524       Вызывает checkSlow(Ancestor_vAddress == vAddress)
526       Вызывает LoopOutput.Add(Descendant)
530   Вызывает Output[Mip].Append(LoopOutput)
533 Вызывает ReleaseUnmappedPages()
```

<a id="sym-1546269"></a>

## FTexturePageMap::ExpandPageTableUpdateMasked

Source/Runtime/Renderer/Private/VT/TexturePageMap.cpp, строка 545 · function

```
void FTexturePageMap::ExpandPageTableUpdateMasked(FVirtualTextureSystem * System,FPageTableUpdate Update,TArray<FPageTableUpdate> * Output)
```

AST · строки 545–700

```
547 Если (SortedKeysDirty)
549   Вызывает BuildSortedKeys()
552 Объявляет — static TArray< FPageTableUpdate > LoopInput;
553 Объявляет — static TArray< FPageTableUpdate > LoopOutput;
554 Объявляет — static TArray< FPageTableUpdate > Stack;
556 Вызывает LoopInput.Reset()
557 Вызывает LoopOutput.Reset()
558 Вызывает checkSlow(Stack.Num() == 0)
560 Объявляет — uint8 vLogSize = Update.vLogSize;
561 Объявляет — uint32 vAddress = Update.vAddress;
563 Вызывает Output[vLogSize].Add(FPageTableUpdate(Update))
566 Вызывает LoopOutput.Add(Update)
568 Объявляет — uint32 SearchRange = SortedKeys.Num();
570 Цикл — for (uint32 Mip = vLogSize; Mip > 0; )
572   Операция — Mip--
573   Объявляет — uint32 SearchKey = EncodeSortKey(Mip, vAddress);
574   Объявляет — uint32 Mask = ~0u << (vDimensions * vLogSize);
576   Объявляет — uint64 DescendantRange = EqualRange(0, SearchRange, SearchKey, Mask);
577   Если (DescendantRange != 0)
579     Объявляет — uint32 DescendantMin = (uint32)DescendantRange;
580     Объявляет — uint32 DescendantMax = DescendantRange >> 32;
583     Записывает в SearchRange значение DescendantMin
586     Вызывает Exchange(LoopInput, LoopOutput)
587     Вызывает LoopOutput.Reset()
588     Объявляет — int32 InputIndex = 0;
590     Записывает в Update значение LoopInput[InputIndex++]
592     Цикл — for (uint32 DescendantIndex = DescendantMin; DescendantIndex < DescendantMax; )
594       Вызывает checkSlow(SearchKey == (SortedKeys[DescendantIndex] & Mask))
596       Объявляет — FPageTableUpdate Descendant;
597       Объявляет — uint8 Descendant_Level;
598       Вызывает DecodeSortKey(SortedKeys[DescendantIndex], Descendant_Level, Descendant.vAddress)
599       Объявляет — const FPhysicalSpaceIDAndAddress& PhysicalAddress = SortedAddresses[DescendantIndex];
600       Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = System->GetPhysicalSpace(PhysicalAddress.PhysicalSpaceID);
601       Записывает в Descendant.pTileLocation значение PhysicalSpace->GetPhysicalLocation(PhysicalAddress.pAddress)
603       Записывает в Descendant.vLevel значение Mip
604       Записывает в Descendant.vLogSize значение Mip
605       Вызывает checkSlow(Descendant_Level == Mip)
608       Объявляет — uint32 Ancestor_vAddress = Descendant.vAddress & (~0u << (vDimensions * vLogSize));
609       Вызывает checkSlow(Ancestor_vAddress == vAddress)
611       Объявляет — uint32 UpdateSize = 1 << (vDimensions * Update.vLogSize);
612       Объявляет — uint32 DescendantSize = 1 << (vDimensions * Descendant.vLogSize);
614       Вызывает checkSlow(Update.vLogSize >= Mip)
616       Вызывает Update.Check(vDimensions)
617       Вызывает Descendant.Check(vDimensions)
622       Если (Update.vAddress > Descendant.vAddress)
624         Вызывает checkSlow(Update.vAddress >= Descendant.vAddress + DescendantSize)
626         Операция — DescendantIndex++
627         Переходит к следующей итерации — continue;
630       Иначе
630         Если (Update.vAddress + UpdateSize <= Descendant.vAddress)
633           Вызывает LoopOutput.Add(Update)
636         Иначе
636           Если (Update.vAddress == Descendant.vAddress && Update.vLogSize == Descendant.vLogSize)
640             Операция — DescendantIndex++
643           Иначе
645             Вызывает checkSlow(Update.vLogSize > Mip)
649             Операция — Update.vLogSize--
650             Цикл — for (uint32 Sibling = (1 << vDimensions) - 1; Sibling > 0; Sibling--)
652               Вызывает Stack.Push(FPageTableUpdate(Update, Sibling, vDimensions))
654             Переходит к следующей итерации — continue;
658       Если (Stack.Num())
660         Записывает в Update значение Stack.Pop(EAllowShrinking::No)
662       Иначе
662         Если (InputIndex < LoopInput.Num())
664           Записывает в Update значение LoopInput[InputIndex++]
666         Иначе
669           Записывает в Update.vLogSize значение 0xff
670           Выходит из ближайшего цикла или switch — break;
675     Если (Update.vLogSize != 0xff)
677       Вызывает LoopOutput.Add(Update)
680     Цикл с условием — while (Stack.Num())
682       Вызывает LoopOutput.Add(Stack.Pop(EAllowShrinking::No))
685     Вызывает LoopOutput.Append(LoopInput.GetData() + InputIndex, LoopInput.Num() - InputIndex)
688   Если (LoopOutput.Num() == 0)
691     Выходит из ближайшего цикла или switch — break;
693   Иначе
695     Вызывает Output[Mip].Append(LoopOutput)
699 Вызывает ReleaseUnmappedPages()
```

<a id="sym-1546270"></a>

## FTexturePage::FTexturePage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 18 · function

```
FTexturePage::FTexturePage()
```

AST · строки 18–18

```
18 Инициализирует — : Packed(~0u)
18 Пустое тело функции.
```

<a id="sym-1546271"></a>

## FTexturePage::FTexturePage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 19 · function

```
FTexturePage::FTexturePage(uint8 InLogSize,uint32 InAddress)
```

AST · строки 19–19

```
19 Инициализирует — : vAddress(InAddress), vLogSize(InLogSize)
19 Пустое тело функции.
```

<a id="sym-1546272"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 30 · function

```
bool operator ==(const FTexturePage & Lhs,const FTexturePage & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Packed и правого операнда Rhs.Packed.

AST · строки 30–30

```
30 Возвращает Lhs.Packed == Rhs.Packed
```

<a id="sym-1546273"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 31 · function

```
bool operator !=(const FTexturePage & Lhs,const FTexturePage & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Packed и правого операнда Rhs.Packed.

AST · строки 31–31

```
31 Возвращает Lhs.Packed != Rhs.Packed
```

<a id="sym-1546274"></a>

## FPhysicalSpaceIDAndAddress::FPhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 35 · function

```
FPhysicalSpaceIDAndAddress::FPhysicalSpaceIDAndAddress()
```

AST · строки 35–35

```
35 Инициализирует — : Packed(~0u)
35 Пустое тело функции.
```

<a id="sym-1546275"></a>

## FPhysicalSpaceIDAndAddress::FPhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 36 · function

```
FPhysicalSpaceIDAndAddress::FPhysicalSpaceIDAndAddress(uint16 InPhysicalSpaceID,uint16 InAddress)
```

AST · строки 36–36

```
36 Инициализирует — : PhysicalSpaceID(InPhysicalSpaceID), pAddress(InAddress)
36 Пустое тело функции.
```

<a id="sym-1546276"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 44 · function

```
bool operator ==(const FPhysicalSpaceIDAndAddress & Lhs,const FPhysicalSpaceIDAndAddress & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Packed и правого операнда Rhs.Packed.

AST · строки 44–44

```
44 Возвращает Lhs.Packed == Rhs.Packed
```

<a id="sym-1546277"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 45 · function

```
bool operator !=(const FPhysicalSpaceIDAndAddress & Lhs,const FPhysicalSpaceIDAndAddress & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Packed и правого операнда Rhs.Packed.

AST · строки 45–45

```
45 Возвращает Lhs.Packed != Rhs.Packed
```

<a id="sym-1546278"></a>

## FTexturePageMap::FTexturePageMap

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 68 · prototype

```
FTexturePageMap::FTexturePageMap()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546248)

<a id="sym-1546279"></a>

## FTexturePageMap::~FTexturePageMap

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 69 · prototype

```
FTexturePageMap::~FTexturePageMap()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546249)

<a id="sym-1546280"></a>

## FTexturePageMap::Initialize

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 71 · prototype

```
void FTexturePageMap::Initialize(uint32 InSize,uint32 InLayerIndex,uint32 InDimensions)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546250)

<a id="sym-1546281"></a>

## FTexturePageMap::GetSize

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 73 · function

```
uint32 FTexturePageMap::GetSize() const
```

Возвращает результат Pages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Pages.Num()
```

<a id="sym-1546282"></a>

## FTexturePageMap::FindPageAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 79 · prototype

```
uint32 FTexturePageMap::FindPageAddress(uint8 vLogSize,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546252)

Комментарий исходника

```
Find the physical address for the given virtual address.
Returns ~0u if not found.
```

<a id="sym-1546283"></a>

## FTexturePageMap::FindPagePhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 81 · prototype

```
FPhysicalSpaceIDAndAddress FTexturePageMap::FindPagePhysicalSpaceIDAndAddress(const FTexturePage & CheckPage,uint16 Hash) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546304)

<a id="sym-1546284"></a>

## FTexturePageMap::FindPagePhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 83 · prototype

```
FPhysicalSpaceIDAndAddress FTexturePageMap::FindPagePhysicalSpaceIDAndAddress(uint8 vLogSize,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546253)

<a id="sym-1546285"></a>

## FTexturePageMap::FindNearestPageAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 89 · prototype

```
uint32 FTexturePageMap::FindNearestPageAddress(uint8 vLogSize,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546255)

Комментарий исходника

```
Find the best matching physical address along the mipmap fall back chain for the given virtual address.
Returns ~0u if none found at all.
```

<a id="sym-1546286"></a>

## FTexturePageMap::FindNearestPageLevel

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 91 · prototype

```
uint32 FTexturePageMap::FindNearestPageLevel(uint8 vLogSize,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546256)

<a id="sym-1546287"></a>

## FTexturePageMap::UnmapPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 96 · prototype

```
void FTexturePageMap::UnmapPage(FVirtualTextureSystem * System,FVirtualTextureSpace * Space,uint8 vLogSize,uint32 vAddress,bool bMapAncestorPage)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546257)

Комментарий исходника

```
Unmap the physical address from any virtual address it was mapped to before.
```

<a id="sym-1546288"></a>

## FTexturePageMap::MapPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 101 · prototype

```
void FTexturePageMap::MapPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint32 PackedProducerHandle,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel,uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546258)

Комментарий исходника

```
Map the physical address to a specific virtual address.
```

<a id="sym-1546289"></a>

## FTexturePageMap::GetMappedPagesInRange

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 103 · prototype

```
void FTexturePageMap::GetMappedPagesInRange(uint32 vAddress,uint32 Width,uint32 Height,TArray<FMappedTexturePage> & OutMappedPages) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546260)

<a id="sym-1546290"></a>

## FTexturePageMap::RefreshEntirePageTable

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 105 · prototype

```
void FTexturePageMap::RefreshEntirePageTable(FVirtualTextureSystem * System,TArray<FPageTableUpdate> * Output)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546267)

<a id="sym-1546291"></a>

## FTexturePageMap::ExpandPageTableUpdatePainters

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 106 · prototype

```
void FTexturePageMap::ExpandPageTableUpdatePainters(FVirtualTextureSystem * System,FPageTableUpdate Update,TArray<FPageTableUpdate> * Output)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546268)

<a id="sym-1546292"></a>

## FTexturePageMap::ExpandPageTableUpdateMasked

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 107 · prototype

```
void FTexturePageMap::ExpandPageTableUpdateMasked(FVirtualTextureSystem * System,FPageTableUpdate Update,TArray<FPageTableUpdate> * Output)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546269)

<a id="sym-1546293"></a>

## FTexturePageMap::InvalidateUnmappedRootPage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 109 · prototype

```
void FTexturePageMap::InvalidateUnmappedRootPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint32 PackedProducerHandle,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546259)

<a id="sym-1546294"></a>

## FTexturePageMap::BuildSortedKeys

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 112 · prototype

```
void FTexturePageMap::BuildSortedKeys()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546261)

<a id="sym-1546295"></a>

## FTexturePageMap::ReleaseUnmappedPages

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 113 · prototype

```
void FTexturePageMap::ReleaseUnmappedPages()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546263)

<a id="sym-1546296"></a>

## FTexturePageMap::LowerBound

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 115 · prototype

```
uint32 FTexturePageMap::LowerBound(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546264)

<a id="sym-1546297"></a>

## FTexturePageMap::UpperBound

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 116 · prototype

```
uint32 FTexturePageMap::UpperBound(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546265)

<a id="sym-1546298"></a>

## FTexturePageMap::EqualRange

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 117 · prototype

```
uint64 FTexturePageMap::EqualRange(uint32 Min,uint32 Max,uint32 SearchKey,uint32 Mask) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546266)

<a id="sym-1546299"></a>

## FTexturePageMap::FindPageIndex

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 119 · prototype

```
uint32 FTexturePageMap::FindPageIndex(uint8 vLogSize,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546251)

<a id="sym-1546300"></a>

## FTexturePageMap::FindNearestPageIndex

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 120 · prototype

```
uint32 FTexturePageMap::FindNearestPageIndex(uint8 vLogSize,uint32 vAddress,uint8 MaxLevel) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546254)

<a id="sym-1546301"></a>

## FTexturePageMap::RemovePageFromList

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 153 · function

```
void FTexturePageMap::RemovePageFromList(uint32 Index)
```

AST · строки 153–159

```
155 Объявляет — FPageEntry& Page = Pages[Index];
156 Записывает в Pages[Page.PrevIndex].NextIndex значение Page.NextIndex
157 Записывает в Pages[Page.NextIndex].PrevIndex значение Page.PrevIndex
158 Записывает в Page.NextIndex значение Page.PrevIndex = Index
```

<a id="sym-1546302"></a>

## FTexturePageMap::AddPageToList

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 161 · function

```
void FTexturePageMap::AddPageToList(uint32 HeadIndex,uint32 Index)
```

AST · строки 161–175

```
163 Объявляет — FPageEntry& Head = Pages[HeadIndex];
164 Объявляет — FPageEntry& Page = Pages[Index];
165 Вызывает check(Index >= PageListHead_Count)
168 Вызывает check(Page.NextIndex == Index)
169 Вызывает check(Page.PrevIndex == Index)
171 Записывает в Page.NextIndex значение HeadIndex
172 Записывает в Page.PrevIndex значение Head.PrevIndex
173 Записывает в Pages[Head.PrevIndex].NextIndex значение Index
174 Записывает в Head.PrevIndex значение Index
```

<a id="sym-1546303"></a>

## FTexturePageMap::AcquirePage

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 177 · function

```
uint32 FTexturePageMap::AcquirePage()
```

AST · строки 177–191

```
179 Объявляет — FPageEntry& FreeHead = Pages[PageListHead_Free];
180 Объявляет — uint32 Index = FreeHead.NextIndex;
181 Если (Index != 0u)
183   Вызывает RemovePageFromList(Index)
184   Возвращает Index
187 Записывает в Index значение Pages.AddDefaulted()
188 Объявляет — FPageEntry& Page = Pages[Index];
189 Записывает в Page.NextIndex значение Page.PrevIndex = Index
190 Возвращает Index
```

<a id="sym-1546304"></a>

## FTexturePageMap::FindPagePhysicalSpaceIDAndAddress

Source/Runtime/Renderer/Private/VT/TexturePageMap.h, строка 207 · function

```
FPhysicalSpaceIDAndAddress FTexturePageMap::FindPagePhysicalSpaceIDAndAddress(const FTexturePage & CheckPage,uint16 Hash) const
```

AST · строки 207–218

```
209 Цикл — for (uint32 PageIndex = HashTable.First(Hash); HashTable.IsValid(PageIndex); PageIndex = HashTable.Next(PageIndex))
211   Объявляет — const FPageEntry& Entry = Pages[PageIndex];
212   Если (Entry.Page == CheckPage)
214     Возвращает FPhysicalSpaceIDAndAddress(Entry.PhysicalSpaceID, Entry.pAddress)
217 Возвращает FPhysicalSpaceIDAndAddress()
```

<a id="sym-1546305"></a>

## FTexturePagePool::FTexturePagePool

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 12 · function

```
FTexturePagePool::FTexturePagePool()
```

AST · строки 12–18

```
13 Инициализирует — : PageHash(16u * 1024) , NumPages(0u) , NumPagesMapped(0u) , NumPagesAllocated(NumReservedPages)
17 Пустое тело функции.
```

<a id="sym-1546306"></a>

## FTexturePagePool::~FTexturePagePool

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 20 · function

```
FTexturePagePool::~FTexturePagePool()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1546307"></a>

## FTexturePagePool::Initialize

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 23 · function

```
void FTexturePagePool::Initialize(uint32 InNumPages)
```

AST · строки 23–44

```
25 Записывает в NumPages значение InNumPages
26 Вызывает Pages.AddZeroed(InNumPages)
27 Вызывает PageHash.Resize(InNumPages)
29 Вызывает FreeHeap.Resize(InNumPages, InNumPages)
31 Цикл — for (uint32 i = NumReservedPages; i < InNumPages; i++)
33   Вызывает FreeHeap.Add(0, i)
37 Вызывает PageMapping.AddUninitialized(InNumPages + 1u)
38 Цикл — for (uint32 i = 0; i <= InNumPages; i++)
40   Объявляет — FPageMapping& Mapping = PageMapping[i];
41   Вызывает FMemory::Memset(Mapping, 0xff)
42   Записывает в Mapping.NextIndex значение Mapping.PrevIndex = i
```

<a id="sym-1546308"></a>

## FTexturePagePool::EvictAllPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 46 · function

```
void FTexturePagePool::EvictAllPages(FVirtualTextureSystem * System)
```

AST · строки 46–61

```
48 Объявляет — TArray<uint16> PagesToEvict;
49 Цикл с условием — while (FreeHeap.Num() > 0u)
51   Объявляет — const uint16 pAddress = FreeHeap.Top();
52   Вызывает FreeHeap.Pop()
53   Вызывает PagesToEvict.Add(pAddress)
56 Цикл — for (int32 i = 0; i < PagesToEvict.Num(); i++)
58   Вызывает UnmapAllPages(System, PagesToEvict[i], true)
59   Вызывает FreeHeap.Add(0, PagesToEvict[i])
```

<a id="sym-1546309"></a>

## FTexturePagePool::UnmapAllPagesForSpace

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 63 · function

```
void FTexturePagePool::UnmapAllPagesForSpace(FVirtualTextureSystem * System,uint8 SpaceID,uint32 vAddress,uint32 Width,uint32 Height,uint32 MaxLevel)
```

AST · строки 63–102

```
65 Вызывает check(Width > 0u)
66 Вызывает check(Height > 0u)
67 Вызывает checkf((vAddress & (0xffffffff << (MaxLevel * 2u))) == vAddress, TEXT("vAddress %08X is not aligned to max level %d"), vAddress, MaxLevel)
69 Объявляет — const uint32 vTileX0 = FMath::ReverseMortonCode2(vAddress);
70 Объявляет — const uint32 vTileY0 = FMath::ReverseMortonCode2(vAddress >> 1);
71 Объявляет — const uint32 vTileX1 = vTileX0 + Width;
72 Объявляет — const uint32 vTileY1 = vTileY0 + Height;
73 Объявляет — const uint32 vAddressMax = FMath::MortonCode2(vTileX1) | (FMath::MortonCode2(vTileY1) << 1);
76 Цикл — for (int32 MappingIndex = NumPages + 1; MappingIndex < PageMapping.Num(); ++MappingIndex)
78   Объявляет — const FPageMapping& Mapping = PageMapping[MappingIndex];
79   Если (Mapping.PageTableLayerIndex != 0xff && Mapping.SpaceID == SpaceID && Mapping.vLogSize <= MaxLevel && Mapping.vAddress >= vAddress && Mapping.vAddress < vAddressMax)
85     Вызывает check((Mapping.vAddress & (0xffffffff << (Mapping.vLogSize * 2u))) == Mapping.vAddress)
87     Объявляет — const uint32 vTileX = FMath::ReverseMortonCode2(Mapping.vAddress);
88     Объявляет — const uint32 vTileY = FMath::ReverseMortonCode2(Mapping.vAddress >> 1);
90     Если (vTileX >= vTileX0 && vTileY >= vTileY0 && vTileX < vTileX1 && vTileY < vTileY1)
96       Вызывает check(Mapping.MaxLevel == MaxLevel)
98       Вызывает UnmapPageMapping(System, MappingIndex, false)
```

<a id="sym-1546310"></a>

## FTexturePagePool::EvictPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 104 · function

```
void FTexturePagePool::EvictPages(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & ProducerHandle)
```

AST · строки 104–123

```
106 Объявляет — TArray<uint32, TInlineAllocator<256>> ToEvict;
107 Объявляет — const uint32 Hash = MurmurFinalize32(ProducerHandle.PackedValue);
108 Цикл — for (uint32 pAddress = ProducerToPageIndex.First(Hash); ProducerToPageIndex.IsValid(pAddress); pAddress = ProducerToPageIndex.Next(pAddress))
110   Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
111   Если (PageEntry.PackedProducerHandle == ProducerHandle.PackedValue)
113     Вызывает ToEvict.Add(pAddress)
117 Перебор — for (uint32 pAddress : ToEvict)
119   Вызывает UnmapAllPages(System, pAddress, false)
120   Вызывает checkf(FreeHeap.IsPresent(pAddress), TEXT("If the address is present in the FreeHeap already, then there's an issue because we expect all locked pages to have been unlocked earlier by a call to ForceUnlockAllTiles"))
121   Вызывает FreeHeap.Update(0, pAddress)
```

<a id="sym-1546311"></a>

## FTexturePagePool::EvictPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 125 · function

```
void FTexturePagePool::EvictPages(FVirtualTextureSystem * System,FVirtualTextureProducerHandle const & ProducerHandle,FVTProducerDescription const & Desc,FIntRect const & TextureRegion,uint32 MaxLevelToEvict,uint32 MinFrameToKeepMapped,EVTInvalidatePriority InvalidatePriority,TSet<FVirtualTextureLocalTileRequest> & OutDirtyMapped)
```

AST · строки 125–183

```
135 Объявляет — TArray<uint32, TInlineAllocator<256>> ToEvict;
136 Объявляет — const uint32 Hash = MurmurFinalize32(ProducerHandle.PackedValue);
137 Цикл — for (uint32 pAddress = ProducerToPageIndex.First(Hash); ProducerToPageIndex.IsValid(pAddress); pAddress = ProducerToPageIndex.Next(pAddress))
139   Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
140   Если (PageEntry.PackedProducerHandle == ProducerHandle.PackedValue)
142     Объявляет — const uint32 vAddress = Pages[pAddress].Local_vAddress;
143     Объявляет — const uint32 vLevel = Pages[pAddress].Local_vLevel;
145     Если (vLevel <= MaxLevelToEvict)
147       Объявляет — const int32 TileSize = Desc.TileSize << vLevel;
148       Объявляет — const int32 X = FMath::ReverseMortonCode2(vAddress) * TileSize;
149       Объявляет — const int32 Y = FMath::ReverseMortonCode2(vAddress >> 1) * TileSize;
150       Объявляет — const int32 TileBorderSize = Desc.TileBorderSize << vLevel;
151       Объявляет — const FIntRect PageRect(X - TileBorderSize, Y - TileBorderSize, X + TileSize + TileBorderSize, Y + TileSize + TileBorderSize);
153       Если (!(PageRect.Min.X > TextureRegion.Max.X) && !(TextureRegion.Min.X > PageRect.Max.X) && !(PageRect.Min.Y > TextureRegion.Max.Y) && !(TextureRegion.Min.Y > PageRect.Max.Y))
155         Если (!FreeHeap.IsPresent(pAddress))
158           Вызывает AddOrMergeTileRequest(FVirtualTextureLocalTileRequest(FVirtualTextureLocalTile(ProducerHandle, vAddress, vLevel), Desc.Priority, InvalidatePriority), OutDirtyMapped)
160         Иначе
162           Объявляет — const uint32 PageFrame = FreeHeap.GetKey(pAddress) >> 4;
163           Если (PageFrame >= MinFrameToKeepMapped)
166             Вызывает AddOrMergeTileRequest(FVirtualTextureLocalTileRequest(FVirtualTextureLocalTile(ProducerHandle, vAddress, vLevel), Desc.Priority, InvalidatePriority), OutDirtyMapped)
168           Иначе
170             Вызывает ToEvict.Add(pAddress)
178 Перебор — for (uint32 pAddress : ToEvict)
180   Вызывает UnmapAllPages(System, pAddress, true)
181   Вызывает FreeHeap.Update(0, pAddress)
```

<a id="sym-1546312"></a>

## FTexturePagePool::GetAllLockedPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 185 · function

```
void FTexturePagePool::GetAllLockedPages(FVirtualTextureSystem * System,TSet<FVirtualTextureLocalTile> & OutPages)
```

AST · строки 185–196

```
187 Вызывает OutPages.Reserve(OutPages.Num() + GetNumLockedPages())
189 Цикл — for (uint32 i = NumReservedPages; i < NumPages; ++i)
191   Если (!FreeHeap.IsPresent(i))
193     Вызывает OutPages.Add(FVirtualTextureLocalTile(FVirtualTextureProducerHandle(Pages[i].PackedProducerHandle), Pages[i].Local_vAddress, Pages[i].Local_vLevel))
```

<a id="sym-1546313"></a>

## FTexturePagePool::GetLocalTileFromPhysicalAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 198 · function

```
FVirtualTextureLocalTile FTexturePagePool::GetLocalTileFromPhysicalAddress(uint16 pAddress)
```

AST · строки 198–201

```
200 Возвращает FVirtualTextureLocalTile(FVirtualTextureProducerHandle(Pages[pAddress].PackedProducerHandle), Pages[pAddress].Local_vAddress, Pages[pAddress].Local_vLevel)
```

<a id="sym-1546314"></a>

## FTexturePagePool::AnyFreeAvailable

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 203 · function

```
bool FTexturePagePool::AnyFreeAvailable(uint32 Frame,uint32 FreeThreshold) const
```

AST · строки 203–215

```
205 Если ( FreeHeap.Num() > 0 )
208   Объявляет — const uint16 pAddress = FreeHeap.Top();
209   Объявляет — const uint32 PageFrame = FreeHeap.GetKey(pAddress) >> 4;
211   Возвращает PageFrame + FreeThreshold < Frame
214 Возвращает false
```

<a id="sym-1546315"></a>

## FTexturePagePool::GetPageHash

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 217 · function

```
uint16 FTexturePagePool::GetPageHash(const FPageEntry & Entry)
```

AST · строки 217–220

```
219 Возвращает (uint16)MurmurFinalize64(Entry.PackedValue)
```

<a id="sym-1546316"></a>

## FTexturePagePool::FindPageAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 222 · function

```
uint32 FTexturePagePool::FindPageAddress(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel) const
```

AST · строки 222–241

```
224 Объявляет — FPageEntry CheckPage;
225 Записывает в CheckPage.PackedProducerHandle значение ProducerHandle.PackedValue
226 Записывает в CheckPage.Local_vAddress значение Local_vAddress
227 Записывает в CheckPage.Local_vLevel значение Local_vLevel
228 Записывает в CheckPage.GroupIndex значение GroupIndex
230 Объявляет — const uint16 Hash = GetPageHash(CheckPage);
231 Цикл — for (uint32 PageIndex = PageHash.First(Hash); PageHash.IsValid(PageIndex); PageIndex = PageHash.Next(PageIndex))
233   Объявляет — const FPageEntry& PageEntry = Pages[PageIndex];
234   Если (PageEntry.PackedValue == CheckPage.PackedValue)
236     Возвращает PageIndex
240 Возвращает ~0u
```

<a id="sym-1546317"></a>

## FTexturePagePool::FindNearestPageAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 243 · function

```
uint32 FTexturePagePool::FindNearestPageAddress(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel,uint8 MaxLevel) const
```

AST · строки 243–257

```
245 Цикл с условием — while (Local_vLevel <= MaxLevel)
247   Объявляет — const uint32 pAddress = FindPageAddress(ProducerHandle, GroupIndex, Local_vAddress, Local_vLevel);
248   Если (pAddress != ~0u)
250     Возвращает pAddress
253   Операция — ++Local_vLevel
254   Обновляет Local_vAddress операцией >>= с 2
256 Возвращает ~0u
```

<a id="sym-1546318"></a>

## FTexturePagePool::FindNearestPageLevel

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 259 · function

```
uint32 FTexturePagePool::FindNearestPageLevel(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel) const
```

AST · строки 259–273

```
261 Цикл с условием — while (Local_vLevel < 16u)
263   Объявляет — const uint32 pAddress = FindPageAddress(ProducerHandle, GroupIndex, Local_vAddress, Local_vLevel);
264   Если (pAddress != ~0u)
266     Возвращает Pages[pAddress].Local_vLevel
269   Операция — ++Local_vLevel
270   Обновляет Local_vAddress операцией >>= с 2
272 Возвращает ~0u
```

<a id="sym-1546319"></a>

## FTexturePagePool::Alloc

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 275 · function

```
uint32 FTexturePagePool::Alloc(FVirtualTextureSystem * System,uint32 Frame,const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel,bool bLock)
```

AST · строки 275–311

```
277 Вызывает check(ProducerHandle.PackedValue != 0u)
278 Вызывает checkSlow(FindPageAddress(ProducerHandle, GroupIndex, Local_vAddress, Local_vLevel) == ~0u)
281 Объявляет — const uint16 pAddress = FreeHeap.Top();
282 Объявляет — FPageEntry& PageEntry = Pages[pAddress];
285 Вызывает check(PageEntry.PackedProducerHandle == 0u || NumPagesAllocated == NumPages)
288 Вызывает UnmapAllPages(System, pAddress, true)
291 Записывает в PageEntry.PackedProducerHandle значение ProducerHandle.PackedValue
292 Записывает в PageEntry.Local_vAddress значение Local_vAddress
293 Записывает в PageEntry.Local_vLevel значение Local_vLevel
294 Записывает в PageEntry.GroupIndex значение GroupIndex
295 Вызывает PageHash.Add(GetPageHash(PageEntry), pAddress)
296 Вызывает ProducerToPageIndex.Add(MurmurFinalize32(ProducerHandle.PackedValue), pAddress)
298 Если (bLock)
300   Вызывает FreeHeap.Pop()
302 Иначе
304   Вызывает FreeHeap.Update((Frame << 4) + (Local_vLevel & 0xf), pAddress)
307 Операция — ++NumPagesAllocated
308 Вызывает check(NumPagesAllocated <= NumPages)
310 Возвращает pAddress
```

<a id="sym-1546320"></a>

## FTexturePagePool::Free

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 313 · function

```
void FTexturePagePool::Free(FVirtualTextureSystem * System,uint16 pAddress)
```

AST · строки 313–325

```
315 Вызывает UnmapAllPages(System, pAddress, true)
317 Если (FreeHeap.IsPresent(pAddress))
319   Вызывает FreeHeap.Update(0u, pAddress)
321 Иначе
323   Вызывает FreeHeap.Add(0u, pAddress)
```

<a id="sym-1546321"></a>

## FTexturePagePool::Unlock

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 327 · function

```
void FTexturePagePool::Unlock(uint32 Frame,uint16 pAddress)
```

AST · строки 327–331

```
329 Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
330 Вызывает FreeHeap.Add((Frame << 4) + PageEntry.Local_vLevel, pAddress)
```

<a id="sym-1546322"></a>

## FTexturePagePool::Lock

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 333 · function

```
void FTexturePagePool::Lock(uint16 pAddress)
```

Передаёт управление FreeHeap.Remove с аргументами pAddress. Сам вызов записан как отдельная инструкция.

AST · строки 333–337

```
336 Вызывает FreeHeap.Remove(pAddress)
```

<a id="sym-1546323"></a>

## FTexturePagePool::UpdateUsage

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 339 · function

```
void FTexturePagePool::UpdateUsage(uint32 Frame,uint16 pAddress)
```

AST · строки 339–346

```
341 Если (FreeHeap.IsPresent(pAddress))
343   Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
344   Вызывает FreeHeap.Update((Frame << 4) + PageEntry.Local_vLevel, pAddress)
```

<a id="sym-1546324"></a>

## FTexturePagePool::GetNumVisiblePages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 348 · function

```
uint32 FTexturePagePool::GetNumVisiblePages(uint32 Frame) const
```

AST · строки 348–369

```
350 Объявляет — uint32 Count = 0;
351 Цикл — for (uint32 i = NumReservedPages; i < NumPages; ++i)
353   Если (FreeHeap.IsPresent(i))
355     Объявляет — uint32 Key = FreeHeap.GetKey(i);
356     Если ((Key >> 4) > Frame)
358       Операция — Count ++
361   Иначе
364     Операция — Count++
368 Возвращает Count
```

<a id="sym-1546325"></a>

## FTexturePagePool::CollectProducerCounts

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 371 · function

```
void FTexturePagePool::CollectProducerCounts(TMap<uint32,FUintVector2> & OutProducerCountMap) const
```

AST · строки 371–382

```
373 Цикл — for (uint32 i = NumReservedPages; i < NumPages; ++i)
375   Объявляет — const uint32 PackedProducerHandle = Pages[i].PackedProducerHandle;
376   Если (PackedProducerHandle != 0u)
378     Объявляет — const uint32 IsLocked = FreeHeap.IsPresent(i) ? 0u : 1u;
379     Обновляет OutProducerCountMap.FindOrAdd(PackedProducerHandle) операцией += с FUintVector2(1u, IsLocked)
```

<a id="sym-1546326"></a>

## FTexturePagePool::MapPage

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 385 · function

```
void FTexturePagePool::MapPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint8 PageTableLayerIndex,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel,uint16 pAddress)
```

AST · строки 385–405

```
387 Вызывает check(pAddress >= NumReservedPages)
388 Вызывает check(pAddress < NumPages)
389 Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
390 Вызывает checkf(PageEntry.PackedProducerHandle != 0u, TEXT("Trying to map pAddress %04x that hasn't been allocated"), pAddress)
392 Объявляет — FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(PageTableLayerIndex);
393 Вызывает PageMap.MapPage(Space, PhysicalSpace, PageEntry.PackedProducerHandle, MaxLevel, vLogSize, vAddress, Local_vLevel, pAddress)
395 Операция — ++NumPagesMapped
397 Объявляет — const uint32 MappingIndex = AcquireMapping();
398 Вызывает AddMappingToList(pAddress, MappingIndex)
399 Объявляет — FPageMapping& Mapping = PageMapping[MappingIndex];
400 Записывает в Mapping.SpaceID значение Space->GetID()
401 Записывает в Mapping.vAddress значение vAddress
402 Записывает в Mapping.vLogSize значение vLogSize
403 Записывает в Mapping.MaxLevel значение MaxLevel
404 Записывает в Mapping.PageTableLayerIndex значение PageTableLayerIndex
```

<a id="sym-1546327"></a>

## FTexturePagePool::UnmapPageMapping

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 407 · function

```
void FTexturePagePool::UnmapPageMapping(FVirtualTextureSystem * System,uint32 MappingIndex,bool bMapAncestorPage)
```

AST · строки 407–425

```
409 Объявляет — FPageMapping& Mapping = PageMapping[MappingIndex];
410 Объявляет — FVirtualTextureSpace* Space = System->GetSpace(Mapping.SpaceID);
411 Объявляет — FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(Mapping.PageTableLayerIndex);
413 Вызывает PageMap.UnmapPage(System, Space, Mapping.vLogSize, Mapping.vAddress, bMapAncestorPage)
415 Вызывает check(NumPagesMapped > 0u)
416 Операция — --NumPagesMapped
418 Записывает в Mapping.vAddress значение 0x00ffffff
419 Записывает в Mapping.vLogSize значение 0x0f
420 Записывает в Mapping.SpaceID значение 0x0f
421 Записывает в Mapping.MaxLevel значение 0x0f
422 Записывает в Mapping.PageTableLayerIndex значение 0xff
424 Вызывает ReleaseMapping(MappingIndex)
```

<a id="sym-1546328"></a>

## FTexturePagePool::UnmapAllPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 427 · function

```
void FTexturePagePool::UnmapAllPages(FVirtualTextureSystem * System,uint16 pAddress,bool bMapAncestorPages)
```

AST · строки 427–451

```
429 Объявляет — FPageEntry& PageEntry = Pages[pAddress];
430 Если (PageEntry.PackedProducerHandle != 0u)
432   Вызывает check(NumPagesAllocated > NumReservedPages)
433   Операция — --NumPagesAllocated
434   Вызывает PageHash.Remove(GetPageHash(PageEntry), pAddress)
435   Вызывает ProducerToPageIndex.Remove(MurmurFinalize32(PageEntry.PackedProducerHandle), pAddress)
436   Записывает в PageEntry.PackedValue значение 0u
440 Объявляет — uint32 MappingIndex = PageMapping[pAddress].NextIndex;
441 Цикл с условием — while (MappingIndex != pAddress)
443   Объявляет — FPageMapping& Mapping = PageMapping[MappingIndex];
444   Объявляет — const uint32 NextIndex = Mapping.NextIndex;
445   Вызывает UnmapPageMapping(System, MappingIndex, bMapAncestorPages)
447   Записывает в MappingIndex значение NextIndex
450 Вызывает check(PageMapping[pAddress].NextIndex == pAddress)
```

<a id="sym-1546329"></a>

## FTexturePagePool::RemapPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.cpp, строка 453 · function

```
void FTexturePagePool::RemapPages(FVirtualTextureSystem * System,uint8 SpaceID,FVirtualTexturePhysicalSpace * PhysicalSpace,FVirtualTextureProducerHandle const & OldProducerHandle,uint32 OldVirtualAddress,FVirtualTextureProducerHandle const & NewProducerHandle,uint32 NewVirtualAddress,int32 OldAllocatedAdaptiveBias,int32 vLevelChange_vAddress,int32 vLevelChange_Producer,uint32 Frame)
```

AST · строки 453–534

```
460 Объявляет — const uint32 OldProducerHash = MurmurFinalize32(OldProducerHandle.PackedValue);
461 Объявляет — const uint32 NewProducerHash = MurmurFinalize32(NewProducerHandle.PackedValue);
463 Объявляет — const uint32 OldBaseX = FMath::ReverseMortonCode2(OldVirtualAddress);
464 Объявляет — const uint32 OldBaseY = FMath::ReverseMortonCode2(OldVirtualAddress >> 1);
465 Объявляет — const uint32 NewBaseX = FMath::ReverseMortonCode2(NewVirtualAddress);
466 Объявляет — const uint32 NewBaseY = FMath::ReverseMortonCode2(NewVirtualAddress >> 1);
468 Объявляет — TArray<uint32, TInlineAllocator<256>> ToRemap;
469 Объявляет — const uint32 Hash = MurmurFinalize32(OldProducerHandle.PackedValue);
470 Цикл — for (uint32 pAddress = ProducerToPageIndex.First(Hash); ProducerToPageIndex.IsValid(pAddress); pAddress = ProducerToPageIndex.Next(pAddress))
472   Объявляет — const FPageEntry& PageEntry = Pages[pAddress];
473   Если (PageEntry.PackedProducerHandle == OldProducerHandle.PackedValue)
475     Вызывает ToRemap.Add(pAddress)
479 Перебор — for (uint32 pAddress : ToRemap)
481   Объявляет — FPageEntry& PageEntry = Pages[pAddress];
482   Вызывает check(PageEntry.PackedProducerHandle == OldProducerHandle.PackedValue)
484   Если ((int32)PageEntry.Local_vLevel + vLevelChange_Producer < 0 || (int32)PageEntry.Local_vLevel + vLevelChange_vAddress < OldAllocatedAdaptiveBias)
487     Вызывает UnmapAllPages(System, pAddress, false)
489     Вызывает FreeHeap.Update(0, pAddress)
491   Иначе
494     Вызывает PageHash.Remove(GetPageHash(PageEntry), pAddress)
495     Записывает в PageEntry.PackedProducerHandle значение NewProducerHandle.PackedValue
496     Обновляет PageEntry.Local_vLevel операцией += с vLevelChange_Producer
497     Вызывает PageHash.Add(GetPageHash(PageEntry), pAddress)
499     Вызывает ProducerToPageIndex.Remove(OldProducerHash, pAddress)
500     Вызывает ProducerToPageIndex.Add(NewProducerHash, pAddress)
502     Если (FreeHeap.IsPresent(pAddress))
504       Вызывает FreeHeap.Update((Frame << 4) + PageEntry.Local_vLevel, pAddress)
508     Объявляет — uint32 MappingIndex = PageMapping[pAddress].NextIndex;
509     Цикл с условием — while (MappingIndex != pAddress)
511       Объявляет — FPageMapping& Mapping = PageMapping[MappingIndex];
513       Объявляет — FVirtualTextureSpace* Space = System->GetSpace(Mapping.SpaceID);
514       Объявляет — FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(Mapping.PageTableLayerIndex);
516       Вызывает PageMap.UnmapPage(System, Space, Mapping.vLogSize, Mapping.vAddress, false)
518       Объявляет — const uint32 XLocal = FMath::ReverseMortonCode2(Mapping.vAddress) - OldBaseX;
519       Объявляет — const uint32 YLocal = FMath::ReverseMortonCode2(Mapping.vAddress >> 1) - OldBaseY;
520       Объявляет — const uint32 X = NewBaseX + ((vLevelChange_vAddress >= 0) ? (XLocal << vLevelChange_vAddress) : (XLocal >> -vLevelChange_vAddress));
521       Объявляет — const uint32 Y = NewBaseY + ((vLevelChange_vAddress >= 0) ? (YLocal << vLevelChange_vAddress) : (YLocal >> -vLevelChange_vAddress));
523       Записывает в Mapping.vAddress значение FMath::MortonCode2(X) | (FMath::MortonCode2(Y) << 1)
524       Записывает в Mapping.vLogSize значение (int32)Mapping.vLogSize + vLevelChange_vAddress
525       Записывает в Mapping.MaxLevel значение (int32)Mapping.MaxLevel + vLevelChange_vAddress
527       Объявляет — const int32 vLevel = PageEntry.Local_vLevel;
528       Вызывает PageMap.MapPage(Space, PhysicalSpace, NewProducerHandle.PackedValue, Mapping.MaxLevel, Mapping.vLogSize, Mapping.vAddress, vLevel, pAddress)
530       Записывает в MappingIndex значение Mapping.NextIndex
```

<a id="sym-1546330"></a>

## FTexturePagePool::FTexturePagePool

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 26 · prototype

```
FTexturePagePool::FTexturePagePool()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546305)

<a id="sym-1546331"></a>

## FTexturePagePool::~FTexturePagePool

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 27 · prototype

```
FTexturePagePool::~FTexturePagePool()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546306)

<a id="sym-1546332"></a>

## FTexturePagePool::Initialize

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 29 · prototype

```
void FTexturePagePool::Initialize(uint32 InNumPages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546307)

<a id="sym-1546333"></a>

## FTexturePagePool::GetNumPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 31 · function

```
uint32 FTexturePagePool::GetNumPages() const
```

AST · строки 31–31

```
31 Возвращает FMath::Max(NumPages, NumReservedPages) - NumReservedPages
```

<a id="sym-1546334"></a>

## FTexturePagePool::GetNumLockedPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 32 · function

```
uint32 FTexturePagePool::GetNumLockedPages() const
```

AST · строки 32–32

```
32 Возвращает GetNumPages() - FreeHeap.Num()
```

<a id="sym-1546335"></a>

## FTexturePagePool::GetNumMappedPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 33 · function

```
uint32 FTexturePagePool::GetNumMappedPages() const
```

AST · строки 33–33

```
33 Возвращает NumPagesMapped
```

<a id="sym-1546336"></a>

## FTexturePagePool::GetNumAllocatedPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 34 · function

```
uint32 FTexturePagePool::GetNumAllocatedPages() const
```

AST · строки 34–34

```
34 Возвращает NumPagesAllocated
```

<a id="sym-1546337"></a>

## FTexturePagePool::EvictAllPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 39 · prototype

```
void FTexturePagePool::EvictAllPages(FVirtualTextureSystem * System)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546308)

Комментарий исходника

```
Reset the page pool. This can be used to flush any caches.
```

<a id="sym-1546338"></a>

## FTexturePagePool::EvictPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 44 · prototype

```
void FTexturePagePool::EvictPages(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & ProducerHandle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546310)

Комментарий исходника

```
Unmap/remove any pages that were allocated by the given producer
```

<a id="sym-1546339"></a>

## FTexturePagePool::EvictPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 50 · prototype

```
void FTexturePagePool::EvictPages(FVirtualTextureSystem * System,FVirtualTextureProducerHandle const & ProducerHandle,FVTProducerDescription const & Desc,FIntRect const & TextureRegion,uint32 MaxLevelToEvict,uint32 MinFrameToKeepMapped,EVTInvalidatePriority InvalidatePriority,TSet<union FVirtualTextureLocalTileRequest> & OutDirtyMapped)
```

Комментарий исходника

```
Unmap/remove any pages that were allocated by the given producer and are inside the TextureRegion.
Outputs the locked pages that can't be unmapped to the OutLocked array.
```

<a id="sym-1546340"></a>

## FTexturePagePool::UnmapAllPagesForSpace

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 56 · prototype

```
void FTexturePagePool::UnmapAllPagesForSpace(FVirtualTextureSystem * System,uint8 SpaceID,uint32 vAddress,uint32 Width,uint32 Height,uint32 MaxLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546309)

Комментарий исходника

```
Unmap all pages from the given address range in a space. Pages will remain resident in the pool, but no longer by mapped to any page table.
```

<a id="sym-1546341"></a>

## FTexturePagePool::RemapPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 65 · prototype

```
void FTexturePagePool::RemapPages(FVirtualTextureSystem * System,uint8 SpaceID,FVirtualTexturePhysicalSpace * PhysicalSpace,FVirtualTextureProducerHandle const & ProducerHandleOld,uint32 OldVirtualAddress,FVirtualTextureProducerHandle const & ProducerHandleNew,uint32 NewVirtualAddress,int32 OldAllocatedAdaptiveBias,int32 vLevelChange_vAddress,int32 vLevelChange_Producer,uint32 Frame)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546329)

Комментарий исходника

```
Remap physical pages from one producer to another.
@param OldAllocatedAdaptiveBias The allocated adaptive bias of the old virtual texture, used for level bounds checking
@param vLevelChange_vAddress Applied physical level change, used for base remapping
@param vLevelChange_Producer Applied producer (i.e., local) level change
@param Frame The current frame, used for LRU updates
```

<a id="sym-1546342"></a>

## FTexturePagePool::GetAllLockedPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 76 · prototype

```
void FTexturePagePool::GetAllLockedPages(FVirtualTextureSystem * System,TSet<union FVirtualTextureLocalTile> & OutPages)
```

Комментарий исходника

```
Get descriptions of the locked pages in this pool
```

<a id="sym-1546343"></a>

## FTexturePagePool::GetLocalTileFromPhysicalAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 78 · prototype

```
FVirtualTextureLocalTile FTexturePagePool::GetLocalTileFromPhysicalAddress(uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546313)

<a id="sym-1546344"></a>

## FTexturePagePool::GetLocalLevelForAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 81 · function

```
uint8 FTexturePagePool::GetLocalLevelForAddress(uint16 pAddress) const
```

AST · строки 81–81

```
81 Вызывает check(Pages[pAddress].PackedValue != 0u)
81 Возвращает Pages[pAddress].Local_vLevel
```

<a id="sym-1546345"></a>

## FTexturePagePool::GetPackedProducerHandleForAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 84 · function

```
uint32 FTexturePagePool::GetPackedProducerHandleForAddress(uint16 pAddress) const
```

AST · строки 84–84

```
84 Вызывает check(Pages[pAddress].PackedValue != 0u)
84 Возвращает Pages[pAddress].PackedProducerHandle
```

<a id="sym-1546346"></a>

## FTexturePagePool::AnyFreeAvailable

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 89 · prototype

```
bool FTexturePagePool::AnyFreeAvailable(uint32 Frame,uint32 FreeThreshold) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546314)

Комментарий исходника

```
Check if there are any free pages available at the moment.
```

<a id="sym-1546347"></a>

## FTexturePagePool::FindPageAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 94 · prototype

```
uint32 FTexturePagePool::FindPageAddress(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546316)

Комментарий исходника

```
Find physical address of the page allocated for the given VT address, or ~0 if not allocated
```

<a id="sym-1546348"></a>

## FTexturePagePool::FindNearestPageAddress

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 99 · prototype

```
uint32 FTexturePagePool::FindNearestPageAddress(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel,uint8 MaxLevel) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546317)

Комментарий исходника

```
Find the physical address of the allocated page that's closest to the given page, or ~0 if not found
```

<a id="sym-1546349"></a>

## FTexturePagePool::FindNearestPageLevel

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 104 · prototype

```
uint32 FTexturePagePool::FindNearestPageLevel(const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546318)

Комментарий исходника

```
Find the level of the allocated page that's closest to the given page, or ~0 if not found
```

<a id="sym-1546350"></a>

## FTexturePagePool::Alloc

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 117 · prototype

```
uint32 FTexturePagePool::Alloc(FVirtualTextureSystem * System,uint32 Frame,const FVirtualTextureProducerHandle & ProducerHandle,uint8 GroupIndex,uint32 Local_vAddress,uint8 Local_vLevel,bool bLock)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546319)

Комментарий исходника

```
Allocate a physical address
This allocation will be owned by the given VT producer, and if successful, may be mapped into virtual page tables
Assuming the pool is full, the returned physical address will first be unmapped from anything that was previously using it
@param Frame The current frame, used to manage LRU allocations
@param ProducerHandle Handle of the VT producer requesting this page
@param GroupIndex Physical group in the producer
@param Local_vAddress Virtual address relative to the given producer
@param Local_vLevel Mip level in the producer
@param bLock Should the allocation be locked; locked allocations will never be evicted
```

<a id="sym-1546351"></a>

## FTexturePagePool::Free

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 122 · prototype

```
void FTexturePagePool::Free(FVirtualTextureSystem * System,uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546320)

Комментарий исходника

```
Marks the given physical address as free, will be unlocked if needed, moved to top of LRU list, no longer associated with any producer
```

<a id="sym-1546352"></a>

## FTexturePagePool::Lock

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 127 · prototype

```
void FTexturePagePool::Lock(uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546322)

Комментарий исходника

```
Mark a physical address as locked, so it will not be evicted.
```

<a id="sym-1546353"></a>

## FTexturePagePool::Unlock

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 132 · prototype

```
void FTexturePagePool::Unlock(uint32 Frame,uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546321)

Комментарий исходника

```
Unlock the given physical address
```

<a id="sym-1546354"></a>

## FTexturePagePool::UpdateUsage

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 138 · prototype

```
void FTexturePagePool::UpdateUsage(uint32 Frame,uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546323)

Комментарий исходника

```
Marks the given physical address as used on this frame.
This means it's guaranteed not to be evicted later on this frame, and less likely to be evicted on future frames (LRU pages are evicted first)
```

<a id="sym-1546355"></a>

## FTexturePagePool::GetNumVisiblePages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 143 · prototype

```
uint32 FTexturePagePool::GetNumVisiblePages(uint32 Frame) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546324)

Комментарий исходника

```
Returns the number of pages marked as used since a given frame.
```

<a id="sym-1546356"></a>

## FTexturePagePool::CollectProducerCounts

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 148 · prototype

```
void FTexturePagePool::CollectProducerCounts(TMap<uint32,FUintVector2> & OutProducerCountMap) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546325)

Комментарий исходника

```
Returns a map between producer handle and a uint2 containing number of tiles and number of locked tils that the producer uses in the pool.
```

<a id="sym-1546357"></a>

## FTexturePagePool::MapPage

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 153 · prototype

```
void FTexturePagePool::MapPage(FVirtualTextureSpace * Space,FVirtualTexturePhysicalSpace * PhysicalSpace,uint8 PageTableLayerIndex,uint8 MaxLevel,uint8 vLogSize,uint32 vAddress,uint8 Local_vLevel,uint16 pAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546326)

Комментарий исходника

```
Map the physical address to a specific virtual address.
```

<a id="sym-1546358"></a>

## FTexturePagePool::GetPageHash

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 184 · prototype

```
uint16 FTexturePagePool::GetPageHash(const FPageEntry & Entry)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546315)

<a id="sym-1546359"></a>

## FTexturePagePool::UnmapPageMapping

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 186 · prototype

```
void FTexturePagePool::UnmapPageMapping(FVirtualTextureSystem * System,uint32 MappingIndex,bool bMapAncestorPage)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546327)

<a id="sym-1546360"></a>

## FTexturePagePool::UnmapAllPages

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 187 · prototype

```
void FTexturePagePool::UnmapAllPages(FVirtualTextureSystem * System,uint16 pAddress,bool bMapAncestorPages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546328)

<a id="sym-1546361"></a>

## FTexturePagePool::RemoveMappingFromList

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 189 · function

```
void FTexturePagePool::RemoveMappingFromList(uint32 Index)
```

AST · строки 189–195

```
191 Объявляет — FPageMapping& Mapping = PageMapping[Index];
192 Записывает в PageMapping[Mapping.PrevIndex].NextIndex значение Mapping.NextIndex
193 Записывает в PageMapping[Mapping.NextIndex].PrevIndex значение Mapping.PrevIndex
194 Записывает в Mapping.NextIndex значение Mapping.PrevIndex = Index
```

<a id="sym-1546362"></a>

## FTexturePagePool::AddMappingToList

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 197 · function

```
void FTexturePagePool::AddMappingToList(uint32 HeadIndex,uint32 Index)
```

AST · строки 197–212

```
199 Объявляет — FPageMapping& Head = PageMapping[HeadIndex];
200 Объявляет — FPageMapping& Mapping = PageMapping[Index];
201 Вызывает check(Index > NumPages)
202 Вызывает check(Index <= PAGE_MAPPING_CAPACITY)
205 Вызывает check(Mapping.NextIndex == Index)
206 Вызывает check(Mapping.PrevIndex == Index)
208 Записывает в Mapping.NextIndex значение HeadIndex
209 Записывает в Mapping.PrevIndex значение Head.PrevIndex
210 Записывает в PageMapping[Head.PrevIndex].NextIndex значение Index
211 Записывает в Head.PrevIndex значение Index
```

<a id="sym-1546363"></a>

## FTexturePagePool::AcquireMapping

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 214 · function

```
uint32 FTexturePagePool::AcquireMapping()
```

AST · строки 214–230

```
216 Объявляет — const uint32 FreeHeadIndex = NumPages;
217 Объявляет — FPageMapping& FreeHead = PageMapping[FreeHeadIndex];
218 Объявляет — uint32 Index = FreeHead.NextIndex;
219 Если (Index != FreeHeadIndex)
221   Вызывает RemoveMappingFromList(Index)
222   Возвращает Index
225 Записывает в Index значение PageMapping.AddDefaulted()
226 Вызывает check(Index <= PAGE_MAPPING_CAPACITY)
227 Объявляет — FPageMapping& Mapping = PageMapping[Index];
228 Записывает в Mapping.NextIndex значение Mapping.PrevIndex = Index
229 Возвращает Index
```

<a id="sym-1546364"></a>

## FTexturePagePool::ReleaseMapping

Source/Runtime/Renderer/Private/VT/TexturePagePool.h, строка 232 · function

```
void FTexturePagePool::ReleaseMapping(uint32 Index)
```

AST · строки 232–237

```
234 Объявляет — const uint32 FreeHeadIndex = NumPages;
235 Вызывает RemoveMappingFromList(Index)
236 Вызывает AddMappingToList(FreeHeadIndex, Index)
```

<a id="sym-1546365"></a>

## FUniquePageList::FUniquePageList

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 12 · prototype

```
FUniquePageList::FUniquePageList()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546373)

<a id="sym-1546366"></a>

## FUniquePageList::Initialize

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 14 · prototype

```
void FUniquePageList::Initialize()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546374)

<a id="sym-1546367"></a>

## FUniquePageList::Add

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 16 · prototype

```
void FUniquePageList::Add(uint32 Page,uint32 Count)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546375)

<a id="sym-1546368"></a>

## FUniquePageList::GetNum

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 18 · function

```
uint32 FUniquePageList::GetNum() const
```

AST · строки 18–18

```
18 Возвращает NumPages
```

<a id="sym-1546369"></a>

## FUniquePageList::GetPage

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 19 · function

```
uint32 FUniquePageList::GetPage(uint32 Index) const
```

AST · строки 19–19

```
19 Вызывает checkSlow(Index < NumPages)
19 Объявляет — const uint32 SortedIndex = bSorted ? SortOrder[Index] : Index;
19 Вызывает checkSlow(SortedIndex < NumPages)
19 Возвращает Pages[SortedIndex]
```

<a id="sym-1546370"></a>

## FUniquePageList::GetCount

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 20 · function

```
uint32 FUniquePageList::GetCount(uint32 Index) const
```

AST · строки 20–20

```
20 Вызывает checkSlow(Index < NumPages)
20 Объявляет — const uint32 SortedIndex = bSorted ? SortOrder[Index] : Index;
20 Вызывает checkSlow(SortedIndex < NumPages)
20 Возвращает Counts[SortedIndex]
```

<a id="sym-1546371"></a>

## FUniquePageList::MergePages

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 22 · prototype

```
void FUniquePageList::MergePages(const FUniquePageList * RESTRICT Other)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546376)

<a id="sym-1546372"></a>

## FUniquePageList::SortPages

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 24 · prototype

```
void FUniquePageList::SortPages()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546377)

<a id="sym-1546373"></a>

## FUniquePageList::FUniquePageList

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 43 · function

```
FUniquePageList::FUniquePageList()
```

AST · строки 43–48

```
44 Инициализирует — : bInitialized( false ) , bSorted( false ) , NumPages( 0 ) , MaxNumCollisions( 0 )
48 Пустое тело функции.
```

<a id="sym-1546374"></a>

## FUniquePageList::Initialize

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 50 · function

```
void FUniquePageList::Initialize()
```

AST · строки 50–57

```
52 Если (!bInitialized)
54   Вызывает FMemory::Memset(HashIndices, 0xff)
55   Записывает в bInitialized значение true
```

<a id="sym-1546375"></a>

## FUniquePageList::Add

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 59 · function

```
void FUniquePageList::Add(uint32 Page,uint32 Count)
```

AST · строки 59–90

```
61 Объявляет — uint32 HashIndex = MurmurFinalize32(Page) & (HashSize - 1u);
62 Объявляет — uint32 NumCollisions = 0u;
63 Цикл с условием — while (true)
65   Объявляет — uint32 PageIndex = HashIndices[HashIndex];
66   Если (PageIndex == 0xffff)
68     Если (NumPages < MaxUniquePages)
70       Записывает в PageIndex значение NumPages++
71       Записывает в HashIndices[HashIndex] значение PageIndex
72       Записывает в Pages[PageIndex] значение Page
73       Записывает в Counts[PageIndex] значение Count
75     Выходит из ближайшего цикла или switch — break;
77   Иначе
77     Если (Pages[PageIndex] == Page)
79       Объявляет — const uint32 PrevCount = Counts[PageIndex];
80       Записывает в Counts[PageIndex] значение FMath::Min<uint32>(PrevCount + Count, 0xffff)
81       Выходит из ближайшего цикла или switch — break;
83   Записывает в HashIndex значение (HashIndex + 1u) & (HashSize - 1u)
84   Операция — ++NumCollisions
86 Записывает в bSorted значение false
87 Ветка препроцессора — #if DO_GUARD_SLOW
88   Записывает в MaxNumCollisions значение FMath::Max(MaxNumCollisions, NumCollisions)
```

<a id="sym-1546376"></a>

## FUniquePageList::MergePages

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 92 · function

```
void FUniquePageList::MergePages(const FUniquePageList * RESTRICT Other)
```

AST · строки 92–98

```
94 Цикл — for (uint32 Index = 0u; Index < Other->NumPages; ++Index)
96   Вызывает Add(Other->Pages[Index], Other->Counts[Index])
```

<a id="sym-1546377"></a>

## FUniquePageList::SortPages

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 100 · function

```
void FUniquePageList::SortPages()
```

AST · строки 100–109

```
102 Цикл — for (uint32 Index = 0; Index < NumPages; ++Index)
104   Записывает в SortOrder[Index] значение Index
106 Вызывает Algo::Sort(MakeArrayView(SortOrder, NumPages), [this](uint32 A, uint32 B) { return Counts[A] == Counts[B] ? A < B : Counts[A] > Counts[B]; })
108 Записывает в bSorted значение true
```

<a id="sym-1546378"></a>

## FUniquePageList::SortPages::__anon285813670202

Source/Runtime/Renderer/Private/VT/UniquePageList.h, строка 106 · function

```
FUniquePageList::SortPages::__anon285813670202(uint32 A, uint32 B)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает Counts[A] == Counts[B] ? A < B : Counts[A] > Counts[B]
```

<a id="sym-1546379"></a>

## FMappingRequest::FMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 14 · function

```
FMappingRequest::FMappingRequest()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1546380"></a>

## FMappingRequest::FMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 15 · function

```
FMappingRequest::FMappingRequest(uint16 InLoadIndex,uint8 InPhysicalGroupIndex,uint8 InSpaceID,uint8 InPageTableLayerIndex,uint32 InMaxLevel,uint32 InAddress,uint8 InLevel,uint8 InLocalLevel)
```

AST · строки 15–17

```
16 Инициализирует — : vAddress(InAddress), vLevel(InLevel), SpaceID(InSpaceID), LoadRequestIndex(InLoadIndex), Local_vLevel(InLocalLevel), ProducerPhysicalGroupIndex(InPhysicalGroupIndex), PageTableLayerIndex(InPageTableLayerIndex), MaxLevel(InMaxLevel)
17 Пустое тело функции.
```

<a id="sym-1546381"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 33 · function

```
bool operator ==(const FMappingRequest & Lhs,const FMappingRequest & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 33–33

```
33 Возвращает Lhs.PackedValue == Rhs.PackedValue
```

<a id="sym-1546382"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 34 · function

```
bool operator !=(const FMappingRequest & Lhs,const FMappingRequest & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.PackedValue и правого операнда Rhs.PackedValue.

AST · строки 34–34

```
34 Возвращает Lhs.PackedValue != Rhs.PackedValue
```

<a id="sym-1546383"></a>

## FDirectMappingRequest::FDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 38 · function

```
FDirectMappingRequest::FDirectMappingRequest()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1546384"></a>

## FDirectMappingRequest::FDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 39 · function

```
FDirectMappingRequest::FDirectMappingRequest(uint8 InSpaceID,uint16 InPhysicalSpaceID,uint8 InPageTableLayerIndex,uint32 InMaxLevel,uint32 InAddress,uint8 InLevel,uint8 InLocalLevel,uint16 InPhysicalAddress)
```

AST · строки 39–41

```
40 Инициализирует — : vAddress(InAddress), vLevel(InLevel), SpaceID(InSpaceID), pAddress(InPhysicalAddress), PhysicalSpaceID(InPhysicalSpaceID), Local_vLevel(InLocalLevel), MaxLevel(InMaxLevel), PageTableLayerIndex(InPageTableLayerIndex), Pad(0u)
41 Пустое тело функции.
```

<a id="sym-1546385"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 60 · function

```
bool operator ==(const FDirectMappingRequest & Lhs,const FDirectMappingRequest & Rhs)
```

AST · строки 60–60

```
60 Возвращает Lhs.PackedValue[0] == Rhs.PackedValue[0] && Lhs.PackedValue[1] == Rhs.PackedValue[1] && Lhs.PackedValue[2] == Rhs.PackedValue[2]
```

<a id="sym-1546386"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 61 · function

```
bool operator !=(const FDirectMappingRequest & Lhs,const FDirectMappingRequest & Rhs)
```

AST · строки 61–61

```
61 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1546387"></a>

## FUniqueRequestList::FUniqueRequestList

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 66 · function

```
FUniqueRequestList::FUniqueRequestList(FConcurrentLinearBulkObjectAllocator & Allocator)
```

AST · строки 66–86

```
67 Инициализирует — : LoadRequestHash(NoInit) , MappingRequestHash(NoInit) , DirectMappingRequestHash(NoInit) , LoadRequests(Allocator.CreateArray<FVirtualTextureLocalTileRequest>(LoadRequestCapacity)) , MappingRequests(Allocator.CreateArray<FMappingRequest>(MappingRequestCapacity)) , DirectMappingRequests(Allocator.CreateArray<FDirectMappingRequest>(DirectMappingRequestCapacity)) , ContinuousUpdateRequests(Allocator.CreateArray<FVirtualTextureLocalTileRequest>(LoadRequestCapacity)) , AdaptiveAllocationsRequests(Allocator.MallocArray<uint32>(LoadRequestCapacity)) , LoadRequestCount(Allocator.MallocArray<uint16>(LoadRequestCapacity)) , LoadRequestGroupMask(Allocator.MallocArray<uint8>(LoadRequestCapacity)) , LoadRequestFlags(Allocator.MallocArray<FLoadRequestFlags>(LoadRequestCapacity)) , NumLoadRequests(0u) , NumLockRequests(0u) , NumNonStreamingLoadRequests(0u) , NumMappingRequests(0u) , NumDirectMappingRequests(0u) , NumContinuousUpdateRequests(0u) , NumAdaptiveAllocationRequests(0u)
85 Пустое тело функции.
```

<a id="sym-1546388"></a>

## FUniqueRequestList::Initialize

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 88 · function

```
void FUniqueRequestList::Initialize()
```

AST · строки 88–94

```
90 Вызывает LoadRequestHash.Clear()
91 Вызывает MappingRequestHash.Clear()
92 Вызывает DirectMappingRequestHash.Clear()
93 Вызывает ContinuousUpdateRequestHash.Clear()
```

<a id="sym-1546389"></a>

## FUniqueRequestList::Reset

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 96 · function

```
void FUniqueRequestList::Reset(bool bResetContinousUpdates)
```

AST · строки 96–113

```
98 Вызывает LoadRequestHash.Clear()
99 Вызывает MappingRequestHash.Clear()
100 Вызывает DirectMappingRequestHash.Clear()
101 Записывает в NumLoadRequests значение 0
102 Записывает в NumLockRequests значение 0
103 Записывает в NumNonStreamingLoadRequests значение 0
104 Записывает в NumMappingRequests значение 0
105 Записывает в NumDirectMappingRequests значение 0
106 Записывает в NumAdaptiveAllocationRequests значение 0
108 Если (bResetContinousUpdates)
110   Записывает в NumContinuousUpdateRequests значение 0
111   Вызывает ContinuousUpdateRequestHash.Clear()
```

<a id="sym-1546390"></a>

## FUniqueRequestList::GetNumLoadRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 115 · function

```
uint32 FUniqueRequestList::GetNumLoadRequests() const
```

AST · строки 115–115

```
115 Возвращает NumLoadRequests
```

<a id="sym-1546391"></a>

## FUniqueRequestList::GetNumNonStreamingLoadRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 116 · function

```
uint32 FUniqueRequestList::GetNumNonStreamingLoadRequests() const
```

AST · строки 116–116

```
116 Возвращает NumNonStreamingLoadRequests
```

<a id="sym-1546392"></a>

## FUniqueRequestList::GetNumMappingRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 117 · function

```
uint32 FUniqueRequestList::GetNumMappingRequests() const
```

AST · строки 117–117

```
117 Возвращает NumMappingRequests
```

<a id="sym-1546393"></a>

## FUniqueRequestList::GetNumDirectMappingRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 118 · function

```
uint32 FUniqueRequestList::GetNumDirectMappingRequests() const
```

AST · строки 118–118

```
118 Возвращает NumDirectMappingRequests
```

<a id="sym-1546394"></a>

## FUniqueRequestList::GetNumContinuousUpdateRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 119 · function

```
uint32 FUniqueRequestList::GetNumContinuousUpdateRequests() const
```

AST · строки 119–119

```
119 Возвращает NumContinuousUpdateRequests
```

<a id="sym-1546395"></a>

## FUniqueRequestList::GetNumAdaptiveAllocationRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 120 · function

```
uint32 FUniqueRequestList::GetNumAdaptiveAllocationRequests() const
```

AST · строки 120–120

```
120 Возвращает NumAdaptiveAllocationRequests
```

<a id="sym-1546396"></a>

## FUniqueRequestList::GetLoadRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 122 · function

```
const FVirtualTextureLocalTileRequest & FUniqueRequestList::GetLoadRequest(uint32 i) const
```

Границы Ctags · строки 122–122

```
122 Вызывает checkSlow(i < NumLoadRequests)
122 Возвращает LoadRequests[i]
```

<a id="sym-1546397"></a>

## FUniqueRequestList::GetMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 123 · function

```
const FMappingRequest & FUniqueRequestList::GetMappingRequest(uint32 i) const
```

Границы Ctags · строки 123–123

```
123 Вызывает checkSlow(i < NumMappingRequests)
123 Возвращает MappingRequests[i]
```

<a id="sym-1546398"></a>

## FUniqueRequestList::GetDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 124 · function

```
const FDirectMappingRequest & FUniqueRequestList::GetDirectMappingRequest(uint32 i) const
```

Границы Ctags · строки 124–124

```
124 Вызывает checkSlow(i < NumDirectMappingRequests)
124 Возвращает DirectMappingRequests[i]
```

<a id="sym-1546399"></a>

## FUniqueRequestList::GetContinuousUpdateRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 125 · function

```
const FVirtualTextureLocalTileRequest & FUniqueRequestList::GetContinuousUpdateRequest(uint32 i) const
```

Границы Ctags · строки 125–125

```
125 Вызывает checkSlow(i < NumContinuousUpdateRequests)
125 Возвращает ContinuousUpdateRequests[i]
```

<a id="sym-1546400"></a>

## FUniqueRequestList::GetAdaptiveAllocationRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 126 · function

```
const uint32 & FUniqueRequestList::GetAdaptiveAllocationRequest(uint32 i) const
```

Границы Ctags · строки 126–126

```
126 Вызывает checkSlow(i < NumAdaptiveAllocationRequests)
126 Возвращает AdaptiveAllocationsRequests[i]
```

<a id="sym-1546401"></a>

## FUniqueRequestList::GetGroupMask

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 128 · function

```
uint8 FUniqueRequestList::GetGroupMask(uint32 i) const
```

AST · строки 128–128

```
128 Вызывает checkSlow(i < NumLoadRequests)
128 Возвращает LoadRequestGroupMask[i]
```

<a id="sym-1546402"></a>

## FUniqueRequestList::IsLocked

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 129 · function

```
bool FUniqueRequestList::IsLocked(uint32 i) const
```

AST · строки 129–129

```
129 Вызывает checkSlow(i < NumLoadRequests)
129 Возвращает i < NumLockRequests
```

<a id="sym-1546403"></a>

## FUniqueRequestList::AddLoadRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 131 · prototype

```
uint16 FUniqueRequestList::AddLoadRequest(const FVirtualTextureLocalTileRequest & TileRequest,uint8 GroupMask,uint16 Count,bool bStreamingRequest)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546413)

<a id="sym-1546404"></a>

## FUniqueRequestList::LockLoadRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 132 · prototype

```
uint16 FUniqueRequestList::LockLoadRequest(const FVirtualTextureLocalTileRequest & TileRequest,uint8 GroupMask,bool bStreamingRequest)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546414)

<a id="sym-1546405"></a>

## FUniqueRequestList::AddMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 134 · prototype

```
void FUniqueRequestList::AddMappingRequest(uint16 LoadRequestIndex,uint8 ProducerPhysicalGroupIndex,uint8 SpaceID,uint8 PageTableLayerIndex,uint32 MaxLevel,uint32 vAddress,uint8 vLevel,uint8 Local_vLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546415)

<a id="sym-1546406"></a>

## FUniqueRequestList::AddDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 136 · prototype

```
void FUniqueRequestList::AddDirectMappingRequest(uint8 InSpaceID,uint16 InPhysicalSpaceID,uint8 InPageTableLayerIndex,uint32 MaxLevel,uint32 InAddress,uint8 InLevel,uint8 InLocalLevel,uint16 InPhysicalAddress)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546416)

<a id="sym-1546407"></a>

## FUniqueRequestList::AddDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 137 · prototype

```
void FUniqueRequestList::AddDirectMappingRequest(const FDirectMappingRequest & Request)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546417)

<a id="sym-1546408"></a>

## FUniqueRequestList::AddContinuousUpdateRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 139 · prototype

```
void FUniqueRequestList::AddContinuousUpdateRequest(const FVirtualTextureLocalTileRequest & Request)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546418)

<a id="sym-1546409"></a>

## FUniqueRequestList::AddAdaptiveAllocationRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 141 · prototype

```
void FUniqueRequestList::AddAdaptiveAllocationRequest(uint32 Request)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546419)

<a id="sym-1546410"></a>

## FUniqueRequestList::MergeRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 143 · prototype

```
void FUniqueRequestList::MergeRequests(const FUniqueRequestList * RESTRICT Other,FConcurrentLinearBulkObjectAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546420)

<a id="sym-1546411"></a>

## FUniqueRequestList::SortRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 145 · prototype

```
void FUniqueRequestList::SortRequests(FVirtualTextureProducerCollection & Producers,FConcurrentLinearBulkObjectAllocator & Allocator,uint32 MaxNonStreamingLoadRequests,uint32 MaxStreamingLoadRequests,bool bUseCombinedLimit,bool bSortByPriority)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546421)

<a id="sym-1546412"></a>

## FUniqueRequestList::FLoadRequestFlags::FLoadRequestFlags

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 174 · function

```
FUniqueRequestList::FLoadRequestFlags::FLoadRequestFlags(bool bInLocked,bool bInStreaming)
```

AST · строки 174–177

```
175 Инициализирует — : bLocked(bInLocked) , bStreaming(bInStreaming)
177 Пустое тело функции.
```

<a id="sym-1546413"></a>

## FUniqueRequestList::AddLoadRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 190 · function

```
uint16 FUniqueRequestList::AddLoadRequest(const FVirtualTextureLocalTileRequest & TileRequest,uint8 GroupMask,uint16 Count,bool bStreamingRequest)
```

AST · строки 190–219

```
192 Объявляет — const uint16 Hash = TileRequest.GetMurmurHash();
193 Вызывает check(GroupMask != 0u)
194 Цикл — for (uint16 Index = LoadRequestHash.First(Hash); LoadRequestHash.IsValid(Index); Index = LoadRequestHash.Next(Index))
196   Если (TileRequest == LoadRequests[Index])
198     Вызывает LoadRequests[Index].MergeWith(TileRequest)
200     Вызывает check(LoadRequestFlags[Index].bStreaming == bStreamingRequest)
202     Записывает в LoadRequestCount[Index] значение FMath::Min<uint32>((uint32)LoadRequestCount[Index] + Count, MAX_uint16)
203     Обновляет LoadRequestGroupMask[Index] операцией |= с GroupMask
204     Возвращает Index
208 Если (NumLoadRequests < LoadRequestCapacity)
210   Объявляет — const uint32 Index = NumLoadRequests++;
211   Вызывает LoadRequestHash.Add(Hash, Index)
212   Записывает в LoadRequests[Index] значение TileRequest
213   Записывает в LoadRequestCount[Index] значение Count
214   Записывает в LoadRequestGroupMask[Index] значение GroupMask
215   Записывает в LoadRequestFlags[Index] значение FLoadRequestFlags(/*bInLocked = */false, bStreamingRequest)
216   Возвращает Index
218 Возвращает 0xffff
```

<a id="sym-1546414"></a>

## FUniqueRequestList::LockLoadRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 221 · function

```
uint16 FUniqueRequestList::LockLoadRequest(const FVirtualTextureLocalTileRequest & TileRequest,uint8 GroupMask,bool bStreamingRequest)
```

AST · строки 221–259

```
223 Объявляет — const uint16 Hash = TileRequest.GetMurmurHash();
224 Вызывает check(GroupMask != 0u)
226 Цикл — for (uint16 Index = LoadRequestHash.First(Hash); LoadRequestHash.IsValid(Index); Index = LoadRequestHash.Next(Index))
228   Если (TileRequest == LoadRequests[Index])
230     Вызывает LoadRequests[Index].MergeWith(TileRequest)
232     Объявляет — FLoadRequestFlags& Flags = LoadRequestFlags[Index];
233     Вызывает check(bStreamingRequest == Flags.bStreaming)
235     Если (!Flags.bLocked)
237       Записывает в Flags.bLocked значение true
238       Записывает в LoadRequestCount[Index] значение MAX_uint16
239       Операция — ++NumLockRequests
241     Обновляет LoadRequestGroupMask[Index] операцией |= с GroupMask
242     Возвращает Index
246 Если (NumLoadRequests < LoadRequestCapacity)
248   Объявляет — const uint32 Index = NumLoadRequests++;
249   Вызывает LoadRequestHash.Add(Hash, Index)
250   Записывает в LoadRequests[Index] значение TileRequest
251   Записывает в LoadRequestCount[Index] значение MAX_uint16
252   Записывает в LoadRequestGroupMask[Index] значение GroupMask
253   Записывает в LoadRequestFlags[Index] значение FLoadRequestFlags(/*bInLocked = */true, bStreamingRequest)
254   Операция — ++NumLockRequests
255   Возвращает Index
258 Возвращает 0xffff
```

<a id="sym-1546415"></a>

## FUniqueRequestList::AddMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 261 · function

```
void FUniqueRequestList::AddMappingRequest(uint16 LoadRequestIndex,uint8 ProducerPhysicalGroupIndex,uint8 SpaceID,uint8 PageTableLayerIndex,uint32 MaxLevel,uint32 vAddress,uint8 vLevel,uint8 Local_vLevel)
```

AST · строки 261–281

```
263 Вызывает check(LoadRequestIndex < NumLoadRequests)
264 Объявляет — const FMappingRequest Request(LoadRequestIndex, ProducerPhysicalGroupIndex, SpaceID, PageTableLayerIndex, MaxLevel, vAddress, vLevel, Local_vLevel);
265 Объявляет — const uint16 Hash = static_cast<uint16>(MurmurFinalize64(Request.PackedValue));
267 Цикл — for (uint16 Index = MappingRequestHash.First(Hash); MappingRequestHash.IsValid(Index); Index = MappingRequestHash.Next(Index))
269   Если (Request == MappingRequests[Index])
271     Завершает вызов без значения
275 Если (NumMappingRequests < MappingRequestCapacity)
277   Объявляет — const uint32 Index = NumMappingRequests++;
278   Вызывает MappingRequestHash.Add(Hash, Index)
279   Записывает в MappingRequests[Index] значение Request
```

<a id="sym-1546416"></a>

## FUniqueRequestList::AddDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 283 · function

```
void FUniqueRequestList::AddDirectMappingRequest(uint8 InSpaceID,uint16 InPhysicalSpaceID,uint8 InPageTableLayerIndex,uint32 InMaxLevel,uint32 InAddress,uint8 InLevel,uint8 InLocalLevel,uint16 InPhysicalAddress)
```

AST · строки 283–287

```
285 Объявляет — const FDirectMappingRequest Request(InSpaceID, InPhysicalSpaceID, InPageTableLayerIndex, InMaxLevel, InAddress, InLevel, InLocalLevel, InPhysicalAddress);
286 Вызывает AddDirectMappingRequest(Request)
```

<a id="sym-1546417"></a>

## FUniqueRequestList::AddDirectMappingRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 289 · function

```
void FUniqueRequestList::AddDirectMappingRequest(const FDirectMappingRequest & Request)
```

AST · строки 289–306

```
291 Объявляет — const uint16 Hash = Murmur32({ Request.PackedValue[0], Request.PackedValue[1], Request.PackedValue[2] });
292 Цикл — for (uint16 Index = DirectMappingRequestHash.First(Hash); DirectMappingRequestHash.IsValid(Index); Index = DirectMappingRequestHash.Next(Index))
294   Если (Request == DirectMappingRequests[Index])
296     Завершает вызов без значения
300 Если (NumDirectMappingRequests < DirectMappingRequestCapacity)
302   Объявляет — const uint32 Index = NumDirectMappingRequests++;
303   Вызывает DirectMappingRequestHash.Add(Hash, Index)
304   Записывает в DirectMappingRequests[Index] значение Request
```

<a id="sym-1546418"></a>

## FUniqueRequestList::AddContinuousUpdateRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 308 · function

```
void FUniqueRequestList::AddContinuousUpdateRequest(const FVirtualTextureLocalTileRequest & Request)
```

AST · строки 308–326

```
310 Объявляет — const uint16 Hash = Request.GetMurmurHash();
311 Цикл — for (uint16 Index = ContinuousUpdateRequestHash.First(Hash); ContinuousUpdateRequestHash.IsValid(Index); Index = ContinuousUpdateRequestHash.Next(Index))
313   Если (Request == ContinuousUpdateRequests[Index])
315     Вызывает ContinuousUpdateRequests[Index].MergeWith(Request)
316     Завершает вызов без значения
320 Если (NumContinuousUpdateRequests < ContinuousUpdateRequestCapacity)
322   Объявляет — const uint32 Index = NumContinuousUpdateRequests++;
323   Вызывает ContinuousUpdateRequestHash.Add(Hash, Index)
324   Записывает в ContinuousUpdateRequests[Index] значение Request
```

<a id="sym-1546419"></a>

## FUniqueRequestList::AddAdaptiveAllocationRequest

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 328 · function

```
void FUniqueRequestList::AddAdaptiveAllocationRequest(uint32 Request)
```

AST · строки 328–334

```
330 Если (NumAdaptiveAllocationRequests < AdaptiveAllocationRequestCapacity)
332   Записывает в AdaptiveAllocationsRequests[NumAdaptiveAllocationRequests++] значение Request
```

<a id="sym-1546420"></a>

## FUniqueRequestList::MergeRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 336 · function

```
void FUniqueRequestList::MergeRequests(const FUniqueRequestList * RESTRICT Other,FConcurrentLinearBulkObjectAllocator & Allocator)
```

AST · строки 336–377

```
338 Объявляет — uint16* LoadRequestIndexRemap = Allocator.MallocArray<uint16>(Other->NumLoadRequests);
340 Цикл — for (uint32 Index = 0u; Index < Other->NumLoadRequests; ++Index)
342   Если (Other->IsLocked(Index))
344     Записывает в LoadRequestIndexRemap[Index] значение LockLoadRequest(Other->GetLoadRequest(Index), Other->LoadRequestGroupMask[Index], Other->LoadRequestFlags[Index].bStreaming)
346   Иначе
348     Записывает в LoadRequestIndexRemap[Index] значение AddLoadRequest(Other->GetLoadRequest(Index), Other->LoadRequestGroupMask[Index], Other->LoadRequestCount[Index], Other->LoadRequestFlags[Index].bStreaming)
352 Цикл — for (uint32 Index = 0u; Index < Other->NumMappingRequests; ++Index)
354   Объявляет — const FMappingRequest& Request = Other->GetMappingRequest(Index);
355   Вызывает check(Request.LoadRequestIndex < Other->NumLoadRequests)
356   Объявляет — const uint16 LoadRequestIndex = LoadRequestIndexRemap[Request.LoadRequestIndex];
357   Если (LoadRequestIndex != 0xffff)
359     Вызывает AddMappingRequest(LoadRequestIndex, Request.ProducerPhysicalGroupIndex, Request.SpaceID, Request.PageTableLayerIndex, Request.MaxLevel, Request.vAddress, Request.vLevel, Request.Local_vLevel)
363 Цикл — for (uint32 Index = 0u; Index < Other->NumDirectMappingRequests; ++Index)
365   Вызывает AddDirectMappingRequest(Other->GetDirectMappingRequest(Index))
368 Цикл — for (uint32 Index = 0u; Index < Other->NumContinuousUpdateRequests; ++Index)
370   Вызывает AddContinuousUpdateRequest(Other->GetContinuousUpdateRequest(Index))
373 Цикл — for (uint32 Index = 0u; Index < Other->NumAdaptiveAllocationRequests; ++Index)
375   Вызывает AddAdaptiveAllocationRequest(Other->GetAdaptiveAllocationRequest(Index))
```

<a id="sym-1546421"></a>

## FUniqueRequestList::SortRequests

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 379 · function

```
void FUniqueRequestList::SortRequests(FVirtualTextureProducerCollection & Producers,FConcurrentLinearBulkObjectAllocator & Allocator,uint32 MaxNonStreamingLoadRequests,uint32 MaxStreamingLoadRequests,bool bUseCombinedLimit,bool bSortByPriority)
```

AST · строки 379–501

```
381 Если (bUseCombinedLimit)
383   Обновляет MaxNonStreamingLoadRequests операцией += с MaxStreamingLoadRequests
384   Записывает в MaxStreamingLoadRequests значение 0
388 Объявляет — uint32 CheckNumLockRequests = 0u;
389 Объявляет — uint32 NumNonStreamingLockRequests = 0u;
390 Объявляет — uint32 NumStreamingNonLockRequests = 0u;
392 Объявляет — FVTRequestPriorityAndIndex* SortedKeys = Allocator.CreateArray<FVTRequestPriorityAndIndex>(NumLoadRequests);
393 Цикл — for (uint32 i = 0u; i < NumLoadRequests; ++i)
395   Объявляет — const uint32 Count = LoadRequestCount[i];
396   Объявляет — const FLoadRequestFlags Flags = LoadRequestFlags[i];
399   Объявляет — const FVirtualTextureLocalTileRequest& LoadRequest = GetLoadRequest(i);
400   Объявляет — const uint32 PagePriority = (Count * (1u + LoadRequest.GetTile().Local_vLevel));
402   Объявляет — const bool bStreaming = !bUseCombinedLimit && Flags.bStreaming;
403   Если (Flags.bLocked)
405     Обновляет NumNonStreamingLockRequests операцией += с bStreaming ? 0 : 1
406     Операция — ++CheckNumLockRequests
408   Иначе
408     Если (bStreaming)
410       Операция — ++NumStreamingNonLockRequests
412   Записывает в SortedKeys[i] значение FVTRequestPriorityAndIndex( i, /*bInLocked = */(Flags.bLocked != 0), /*bInStreaming = */bStreaming, bSortByPriority ? LoadRequest.GetProducerPriority() : static_cast<EVTProducerPriority>(0), bSortByPriority ? LoadRequest.GetInvalidatePriority() : static_cast<EVTInvalidatePriority>(0), PagePriority)
420 Вызывает checkSlow(CheckNumLockRequests == NumLockRequests)
424 Вызывает Algo::Sort(MakeArrayView(SortedKeys, NumLoadRequests))
427 Объявляет — const uint32 NumStreamingLockRequests = NumLockRequests - NumNonStreamingLockRequests;
428 Объявляет — const uint32 NumStreamingRequests = NumStreamingNonLockRequests + NumStreamingLockRequests;
429 Объявляет — const uint32 NumNonStreamingRequests = NumLoadRequests - NumStreamingRequests;
431 Объявляет — const uint32 NewNumNonStreamingRequests = FMath::Min(NumNonStreamingRequests, FMath::Max(NumNonStreamingLockRequests, MaxNonStreamingLoadRequests));
432 Объявляет — const uint32 NewNumStreamingRequests = FMath::Min(NumStreamingRequests, FMath::Max(NumStreamingLockRequests, MaxStreamingLoadRequests));
433 Объявляет — const uint32 NewNumLoadRequests = NewNumNonStreamingRequests + NewNumStreamingRequests;
436 Объявляет — FVirtualTextureLocalTileRequest* SortedLoadRequests = Allocator.CreateArray<FVirtualTextureLocalTileRequest>(NewNumLoadRequests);
437 Объявляет — uint8* SortedGroupMask = Allocator.MallocArray<uint8>(NewNumLoadRequests);
438 Объявляет — FLoadRequestFlags* SortedFlags = Allocator.MallocArray<FLoadRequestFlags>(NewNumLoadRequests);
439 Объявляет — uint16* LoadIndexToSortedLoadIndex = Allocator.MallocArray<uint16>(NumLoadRequests);
440 Вызывает FMemory::Memset(LoadIndexToSortedLoadIndex, 0xff, NumLoadRequests * sizeof(uint16))
442 Объявляет — uint32 WriteIndex = 0;
443 Объявляет — auto CopyRequestToSorted = [this, &WriteIndex, SortedKeys, SortedLoadRequests, SortedGroupMask, SortedFlags, LoadIndexToSortedLoadIndex](uint32 SortedIndex) { const uint32 OldIndex = SortedKeys[SortedIndex].Index; checkSlow(OldIndex < NumLoadRequests); SortedLoadRequests[WriteIndex] = LoadRequests[OldIndex]; SortedGroupMask[WriteIndex] = LoadRequestGroupMask[OldIndex]; SortedFlags[WriteIndex] = LoadRequestFlags[OldIndex]; LoadIndexToSortedLoadIndex[OldIndex] = WriteIndex; ++WriteIndex; };
456 Цикл — for (uint32 SortedIndex = 0u; SortedIndex < NumLockRequests; ++SortedIndex)
458   Вызывает CopyRequestToSorted(SortedIndex)
459   Вызывает checkfSlow((SortedKeys[SortedIndex].GetPriorityKey().Locked != 0) && SortedFlags[WriteIndex - 1].bLocked, TEXT("If this asserts, then the sorting is invalid : the code assumes locked requests are the ones at the beginning of the sorted list"))
462 Цикл — for (uint32 i = 0u; i < NewNumStreamingRequests - NumStreamingLockRequests; ++i)
464   Объявляет — const uint32 SortedIndex = NumLockRequests + i;
465   Вызывает CopyRequestToSorted(SortedIndex)
466   Вызывает checkfSlow((SortedKeys[SortedIndex].GetPriorityKey().Streaming != 0) && !SortedFlags[WriteIndex - 1].bLocked, TEXT("If this asserts, then the sorting is invalid : the code assumes locked requests are the ones at the beginning of the sorted list"))
469 Цикл — for (uint32 i = 0u; i < NewNumNonStreamingRequests - NumNonStreamingLockRequests; ++i)
471   Объявляет — const uint32 SortedIndex = NumLockRequests + NumStreamingNonLockRequests + i;
472   Вызывает CopyRequestToSorted(SortedIndex)
473   Вызывает checkfSlow((SortedKeys[SortedIndex].GetPriorityKey().Streaming == 0) && !SortedFlags[WriteIndex - 1].bLocked, TEXT("If this asserts, then the sorting is invalid : the code assumes locked requests are the ones at the beginning of the sorted list"))
476 Вызывает check(NewNumLoadRequests == WriteIndex)
477 Записывает в LoadRequests значение SortedLoadRequests
478 Записывает в LoadRequestGroupMask значение SortedGroupMask
479 Записывает в LoadRequestFlags значение SortedFlags
483 Объявляет — uint32 NewNumMappingRequests = 0u;
484 Цикл — for (uint32 i = 0u; i < NumMappingRequests; ++i)
486   Объявляет — FMappingRequest Request = GetMappingRequest(i);
487   Вызывает checkSlow(Request.LoadRequestIndex < NumLoadRequests)
488   Объявляет — const uint16 SortedLoadIndex = LoadIndexToSortedLoadIndex[Request.LoadRequestIndex];
489   Если (SortedLoadIndex != 0xffff)
491     Вызывает check(SortedLoadIndex < NewNumLoadRequests)
492     Записывает в Request.LoadRequestIndex значение SortedLoadIndex
493     Записывает в MappingRequests[NewNumMappingRequests++] значение Request
497 Записывает в NumLoadRequests значение NewNumLoadRequests
498 Записывает в NumNonStreamingLoadRequests значение NewNumNonStreamingRequests
499 Вызывает check(!bUseCombinedLimit || NumLoadRequests == NumNonStreamingLoadRequests)
500 Записывает в NumMappingRequests значение NewNumMappingRequests
```

<a id="sym-1546422"></a>

## FUniqueRequestList::SortRequests::__anondb683c530302

Source/Runtime/Renderer/Private/VT/UniqueRequestList.h, строка 444 · function

```
FUniqueRequestList::SortRequests::__anondb683c530302(uint32 SortedIndex)
```

Лямбда AST · строки 444–454

```
443 Захват лямбды — [this, &WriteIndex, SortedKeys, SortedLoadRequests, SortedGroupMask, SortedFlags, LoadIndexToSortedLoadIndex]
445 Объявляет — const uint32 OldIndex = SortedKeys[SortedIndex].Index;
446 Вызывает checkSlow(OldIndex < NumLoadRequests)
448 Записывает в SortedLoadRequests[WriteIndex] значение LoadRequests[OldIndex]
449 Записывает в SortedGroupMask[WriteIndex] значение LoadRequestGroupMask[OldIndex]
450 Записывает в SortedFlags[WriteIndex] значение LoadRequestFlags[OldIndex]
451 Записывает в LoadIndexToSortedLoadIndex[OldIndex] значение WriteIndex
453 Операция — ++WriteIndex
```

<a id="sym-1546423"></a>

## FVirtualTextureAllocator::FVirtualTextureAllocator

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 19 · function

```
FVirtualTextureAllocator::FVirtualTextureAllocator(uint32 Dimensions)
```

AST · строки 19–26

```
20 Инициализирует — : vDimensions(Dimensions) , AllocatedWidth(0u) , AllocatedHeight(0u) , NumAllocations(0u) , NumAllocatedPages(0u)
25 Пустое тело функции.
```

<a id="sym-1546424"></a>

## FVirtualTextureAllocator::Initialize

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 28 · function

```
void FVirtualTextureAllocator::Initialize(uint32 MaxSize)
```

AST · строки 28–63

```
30 Объявляет — const uint32 vLogSize = FMath::CeilLogTwo(MaxSize);
31 Вызывает check(vLogSize <= VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE)
32 Вызывает check(NumAllocations == 0)
34 Вызывает AddressBlocks.Reset(1)
35 Вызывает SortedAddresses.Reset(1)
36 Вызывает SortedIndices.Reset(1)
37 Вызывает FreeList.Reset(vLogSize + 1)
38 Вызывает PartiallyFreeList.Reset(vLogSize + 1)
41 Объявляет — FAddressBlock DefaultBlock(vLogSize);
42 Записывает в DefaultBlock.State значение EBlockState::FreeList
43 Вызывает AddressBlocks.Add(DefaultBlock)
45 Вызывает SortedAddresses.Add(0u)
46 Вызывает SortedIndices.Add(0u)
49 Вызывает FreeList.AddUninitialized(vLogSize + 1)
50 Вызывает PartiallyFreeList.AddUninitialized(vLogSize + 1)
51 Цикл — for (uint8 i = 0; i < vLogSize; i++)
53   Записывает в FreeList[i] значение 0xffff
54   Вызывает FMemory::Memset(&PartiallyFreeList[i], 0xff, sizeof(FPartiallyFreeMip))
56 Записывает в FreeList[vLogSize] значение 0
57 Вызывает FMemory::Memset(&PartiallyFreeList[vLogSize], 0xff, sizeof(FPartiallyFreeMip))
60 Записывает в GlobalFreeList значение 0xffff
62 Записывает в RootIndex значение 0
```

<a id="sym-1546425"></a>

## FVirtualTextureAllocator::LinkFreeList

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 65 · function

```
void FVirtualTextureAllocator::LinkFreeList(uint16 & InOutListHead,EBlockState State,uint16 Index)
```

AST · строки 65–82

```
67 Объявляет — FAddressBlock& AddressBlock = AddressBlocks[Index];
68 Вызывает check(AddressBlock.State == EBlockState::None)
69 Вызывает check(AddressBlock.NextFree == 0xffff)
70 Вызывает check(AddressBlock.PrevFree == 0xffff)
73 Вызывает check(State == EBlockState::PartiallyFreeList || AddressBlock.FirstChild == 0xffff)
75 Записывает в AddressBlock.State значение State
76 Записывает в AddressBlock.NextFree значение InOutListHead
77 Если (AddressBlock.NextFree != 0xffff)
79   Записывает в AddressBlocks[AddressBlock.NextFree].PrevFree значение Index
81 Записывает в InOutListHead значение Index
```

<a id="sym-1546426"></a>

## FVirtualTextureAllocator::UnlinkFreeList

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 84 · function

```
void FVirtualTextureAllocator::UnlinkFreeList(uint16 & InOutListHead,EBlockState State,uint16 Index)
```

AST · строки 84–105

```
86 Объявляет — FAddressBlock& AddressBlock = AddressBlocks[Index];
87 Вызывает check(AddressBlock.State == State)
88 Объявляет — const uint32 PrevFreeIndex = AddressBlock.PrevFree;
89 Объявляет — const uint32 NextFreeIndex = AddressBlock.NextFree;
90 Если (PrevFreeIndex != 0xffff)
92   Записывает в AddressBlocks[PrevFreeIndex].NextFree значение NextFreeIndex
93   Записывает в AddressBlock.PrevFree значение 0xffff
95 Если (NextFreeIndex != 0xffff)
97   Записывает в AddressBlocks[NextFreeIndex].PrevFree значение PrevFreeIndex
98   Записывает в AddressBlock.NextFree значение 0xffff
100 Если (InOutListHead == Index)
102   Записывает в InOutListHead значение NextFreeIndex
104 Записывает в AddressBlock.State значение EBlockState::None
```

<a id="sym-1546427"></a>

## FVirtualTextureAllocator::AcquireBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 107 · function

```
int32 FVirtualTextureAllocator::AcquireBlock()
```

AST · строки 107–125

```
109 Объявляет — int32 Index = GlobalFreeList;
110 Если (Index == 0xffff)
112   Записывает в Index значение AddressBlocks.AddUninitialized()
113   Вызывает check(Index <= 0xffff)
115 Иначе
117   Вызывает UnlinkFreeList(GlobalFreeList, EBlockState::GlobalFreeList, Index)
121 Объявляет — FAddressBlock& AddressBlock = AddressBlocks[Index];
122 Вызывает FMemory::Memset(AddressBlock, 0xCC)
124 Возвращает Index
```

<a id="sym-1546428"></a>

## FVirtualTextureAllocator::FindAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 127 · function

```
uint32 FVirtualTextureAllocator::FindAddressBlock(uint32 vAddress) const
```

AST · строки 127–145

```
129 Объявляет — uint32 Min = 0;
130 Объявляет — uint32 Max = SortedAddresses.Num();
133 Цикл с условием — while (Min != Max)
135   Объявляет — const uint32 Mid = Min + (Max - Min) / 2;
136   Объявляет — const uint32 Key = SortedAddresses[Mid];
138   Если (vAddress < Key)
139     Записывает в Min значение Mid + 1
140   Иначе
141     Записывает в Max значение Mid
144 Возвращает Min
```

<a id="sym-1546429"></a>

## FVirtualTextureAllocator::Find

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 147 · function

```
FAllocatedVirtualTexture * FVirtualTextureAllocator::Find(uint32 vAddress,uint32 & OutLocal_vAddress) const
```

AST · строки 147–169

```
149 Объявляет — const uint32 SortedIndex = FindAddressBlock(vAddress);
151 Объявляет — const uint16 Index = SortedIndices[SortedIndex];
152 Объявляет — const FAddressBlock& AddressBlock = AddressBlocks[Index];
153 Вызывает check(SortedAddresses[SortedIndex] == AddressBlock.vAddress)
155 Объявляет — FAllocatedVirtualTexture* AllocatedVT = nullptr;
156 Объявляет — const uint32 BlockSize = 1 << (vDimensions * AddressBlock.vLogSize);
157 Если (vAddress >= AddressBlock.vAddress && vAddress < AddressBlock.vAddress + BlockSize)
160   Записывает в AllocatedVT значение AddressBlock.VT
161   Если (AllocatedVT)
163     Записывает в OutLocal_vAddress значение vAddress - AllocatedVT->GetVirtualAddress()
168 Возвращает AllocatedVT
```

<a id="sym-1546430"></a>

## FVirtualTextureAllocator::TryAlloc

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 171 · function

```
bool FVirtualTextureAllocator::TryAlloc(uint32 InLogSize)
```

AST · строки 171–182

```
173 Цикл — for (int i = InLogSize; i < FreeList.Num(); i++)
175   Объявляет — uint16 FreeIndex = FreeList[i];
176   Если (FreeIndex != 0xffff)
178     Возвращает true
181 Возвращает false
```

<a id="sym-1546431"></a>

## FVirtualTextureAllocator::SubdivideBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 184 · function

```
void FVirtualTextureAllocator::SubdivideBlock(uint32 ParentIndex)
```

AST · строки 184–240

```
186 Объявляет — const uint32 NumChildren = (1 << vDimensions);
188 Объявляет — const uint32 vParentLogSize = AddressBlocks[ParentIndex].vLogSize;
189 Вызывает check(vParentLogSize > 0u)
190 Объявляет — const uint32 vChildLogSize = vParentLogSize - 1u;
193 Вызывает check(AddressBlocks[ParentIndex].FirstChild == 0xffff)
194 Вызывает UnlinkFreeList(FreeList[vParentLogSize], EBlockState::FreeList, ParentIndex)
195 Записывает в AddressBlocks[ParentIndex].FreeMip значение 0
196 Вызывает LinkFreeList(PartiallyFreeList[vParentLogSize].Mips[0], EBlockState::PartiallyFreeList, ParentIndex)
198 Объявляет — const uint32 vAddress = AddressBlocks[ParentIndex].vAddress;
199 Объявляет — const int32 SortedIndex = FindAddressBlock(vAddress);
200 Вызывает check(vAddress == SortedAddresses[SortedIndex])
203 Вызывает SortedAddresses.InsertUninitialized(SortedIndex, NumChildren - 1u)
204 Вызывает SortedIndices.InsertUninitialized(SortedIndex, NumChildren - 1u)
205 Вызывает check(SortedAddresses.Num() == SortedIndices.Num())
207 Объявляет — uint16 FirstSiblingIndex = 0xffff;
208 Объявляет — uint16 PrevChildIndex = 0xffff;
209 Цикл — for (uint32 Sibling = 0; Sibling < NumChildren; Sibling++)
211   Объявляет — const int32 ChildBlockIndex = AcquireBlock();
212   Объявляет — const uint32 vChildAddress = vAddress + (Sibling << (vDimensions * vChildLogSize));
214   Объявляет — const int32 SortedIndexOffset = NumChildren - 1 - Sibling;
215   Записывает в SortedAddresses[SortedIndex + SortedIndexOffset] значение vChildAddress
216   Записывает в SortedIndices[SortedIndex + SortedIndexOffset] значение ChildBlockIndex
218   Если (Sibling == 0u)
220     Записывает в FirstSiblingIndex значение ChildBlockIndex
221     Записывает в AddressBlocks[ParentIndex].FirstChild значение ChildBlockIndex
223   Иначе
225     Записывает в AddressBlocks[PrevChildIndex].NextSibling значение ChildBlockIndex
228   Объявляет — FAddressBlock ChildBlock(vChildLogSize);
229   Записывает в ChildBlock.vAddress значение vChildAddress
230   Записывает в ChildBlock.Parent значение ParentIndex
231   Записывает в ChildBlock.FirstSibling значение FirstSiblingIndex
232   Записывает в ChildBlock.NextSibling значение 0xffff
233   Записывает в AddressBlocks[ChildBlockIndex] значение ChildBlock
236   Вызывает LinkFreeList(FreeList[vChildLogSize], EBlockState::FreeList, ChildBlockIndex)
238   Записывает в PrevChildIndex значение ChildBlockIndex
```

<a id="sym-1546432"></a>

## FVirtualTextureAllocator::FreeMipUpdateParents

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 242 · function

```
void FVirtualTextureAllocator::FreeMipUpdateParents(uint16 ParentIndex)
```

AST · строки 242–264

```
244 Цикл — for (uint32 ParentDepth = 0; ParentDepth < PartiallyFreeMipDepth; ParentDepth++)
246   Если (ParentIndex == 0xffff)
248     Выходит из ближайшего цикла или switch — break;
251   Объявляет — FAddressBlock& ParentBlock = AddressBlocks[ParentIndex];
252   Объявляет — uint8 OldFreeMip = ParentBlock.FreeMip;
253   Объявляет — uint8 NewFreeMip = ComputeFreeMip(ParentIndex);
255   Если (NewFreeMip != OldFreeMip)
257     Вызывает UnlinkFreeList(PartiallyFreeList[ParentBlock.vLogSize].Mips[OldFreeMip], EBlockState::PartiallyFreeList, ParentIndex)
258     Записывает в ParentBlock.FreeMip значение NewFreeMip
259     Вызывает LinkFreeList(PartiallyFreeList[ParentBlock.vLogSize].Mips[NewFreeMip], EBlockState::PartiallyFreeList, ParentIndex)
262   Записывает в ParentIndex значение ParentBlock.Parent
```

<a id="sym-1546433"></a>

## FVirtualTextureAllocator::MarkBlockAllocated

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 266 · function

```
void FVirtualTextureAllocator::MarkBlockAllocated(uint32 Index,uint32 vAllocatedTileX0,uint32 vAllocatedTileY0,FAllocatedVirtualTexture * VT)
```

AST · строки 266–340

```
268 Объявляет — FAddressBlock* AllocBlock = &AddressBlocks[Index];
269 Вызывает check(AllocBlock->State != EBlockState::None)
270 Вызывает check(AllocBlock->State != EBlockState::GlobalFreeList)
272 Объявляет — const uint32 vLogSize = AllocBlock->vLogSize;
275 Объявляет — const uint32 vAllocatedTileX1 = vAllocatedTileX0 + VT->GetWidthInTiles();
276 Объявляет — const uint32 vAllocatedTileY1 = vAllocatedTileY0 + VT->GetHeightInTiles();
277 Объявляет — const uint32 BlockSize = (1u << vLogSize);
278 Объявляет — const uint32 vBlockAddress = AllocBlock->vAddress;
279 Объявляет — const uint32 vBlockTileX0 = FMath::ReverseMortonCode2(vBlockAddress);
280 Объявляет — const uint32 vBlockTileY0 = FMath::ReverseMortonCode2(vBlockAddress >> 1);
281 Объявляет — const uint32 vBlockTileX1 = vBlockTileX0 + BlockSize;
282 Объявляет — const uint32 vBlockTileY1 = vBlockTileY0 + BlockSize;
284 Если (vAllocatedTileX1 > vBlockTileX0 && vAllocatedTileX0 < vBlockTileX1 && vAllocatedTileY1 > vBlockTileY0 && vAllocatedTileY0 < vBlockTileY1)
290   Если (vBlockTileX0 >= vAllocatedTileX0 && vBlockTileX1 <= vAllocatedTileX1 && vBlockTileY0 >= vAllocatedTileY0 && vBlockTileY1 <= vAllocatedTileY1)
298     Вызывает check(AllocBlock->FirstChild == 0xffff)
299     Вызывает UnlinkFreeList(FreeList[vLogSize], EBlockState::FreeList, Index)
301     Операция — ++NumAllocations
302     Обновляет NumAllocatedPages операцией += с 1u << (vDimensions * vLogSize)
305     Объявляет — uint16 Key = reinterpret_cast<UPTRINT>(VT) / 16;
306     Вызывает HashTable.Add(Key, Index)
308     Записывает в AllocBlock->VT значение VT
309     Записывает в AllocBlock->State значение EBlockState::AllocatedTexture
311     Вызывает FreeMipUpdateParents(AllocBlock->Parent)
313   Иначе
316     Если (AllocBlock->State == EBlockState::FreeList)
319       Вызывает SubdivideBlock(Index)
322     Записывает в AllocBlock значение nullptr
323     Вызывает check(AddressBlocks[Index].State == EBlockState::PartiallyFreeList)
325     Объявляет — uint32 NumChildren = 0u;
326     Объявляет — uint16 ChildIndex = AddressBlocks[Index].FirstChild;
327     Вызывает check(ChildIndex == AddressBlocks[ChildIndex].FirstSibling)
328     Цикл с условием — while (ChildIndex != 0xffff)
330       Вызывает check(AddressBlocks[ChildIndex].Parent == Index)
332       Вызывает MarkBlockAllocated(ChildIndex, vAllocatedTileX0, vAllocatedTileY0, VT)
334       Записывает в ChildIndex значение AddressBlocks[ChildIndex].NextSibling
335       Операция — NumChildren++
337     Вызывает check(NumChildren == (1u << vDimensions))
```

<a id="sym-1546434"></a>

## FVirtualTextureAllocator::TestAllocation

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 342 · function

```
bool FVirtualTextureAllocator::TestAllocation(uint32 Index,uint32 vAllocatedTileX0,uint32 vAllocatedTileY0,uint32 vAllocatedTileX1,uint32 vAllocatedTileY1) const
```

AST · строки 342–393

```
344 Объявляет — const FAddressBlock& AllocBlock = AddressBlocks[Index];
345 Объявляет — const uint32 vLogSize = AllocBlock.vLogSize;
346 Объявляет — const uint32 BlockSize = (1u << vLogSize);
348 Объявляет — const uint32 vBlockAddress = AllocBlock.vAddress;
349 Объявляет — const uint32 vBlockTileX0 = FMath::ReverseMortonCode2(vBlockAddress);
350 Объявляет — const uint32 vBlockTileY0 = FMath::ReverseMortonCode2(vBlockAddress >> 1);
351 Объявляет — const uint32 vBlockTileX1 = vBlockTileX0 + BlockSize;
352 Объявляет — const uint32 vBlockTileY1 = vBlockTileY0 + BlockSize;
354 Если (vAllocatedTileX1 > vBlockTileX0 && vAllocatedTileX0 < vBlockTileX1 && vAllocatedTileY1 > vBlockTileY0 && vAllocatedTileY0 < vBlockTileY1)
360   Если (AllocBlock.State == EBlockState::AllocatedTexture)
362     Возвращает false
364   Иначе
366     Вызывает check(AllocBlock.State == EBlockState::PartiallyFreeList)
367     Если (vBlockTileX0 >= vAllocatedTileX0 && vBlockTileX1 <= vAllocatedTileX1 && vBlockTileY0 >= vAllocatedTileY0 && vBlockTileY1 <= vAllocatedTileY1)
373       Возвращает false
376     Объявляет — uint16 ChildIndex = AddressBlocks[Index].FirstChild;
377     Вызывает check(ChildIndex == AddressBlocks[ChildIndex].FirstSibling)
378     Цикл с условием — while (ChildIndex != 0xffff)
380       Объявляет — const FAddressBlock& ChildBlock = AddressBlocks[ChildIndex];
381       Вызывает check(ChildBlock.Parent == Index)
382       Если (ChildBlock.State != EBlockState::FreeList && !TestAllocation(ChildIndex, vAllocatedTileX0, vAllocatedTileY0, vAllocatedTileX1, vAllocatedTileY1))
385         Возвращает false
387       Записывает в ChildIndex значение ChildBlock.NextSibling
392 Возвращает true
```

<a id="sym-1546435"></a>

## FVirtualTextureAllocator::Alloc

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 395 · function

```
uint32 FVirtualTextureAllocator::Alloc(FAllocatedVirtualTexture * VT)
```

AST · строки 395–516

```
397 Объявляет — const uint32 WidthInTiles = VT->GetWidthInTiles();
398 Объявляет — const uint32 HeightInTiles = VT->GetHeightInTiles();
399 Объявляет — const uint32 MinSize = FMath::Min(WidthInTiles, HeightInTiles);
400 Объявляет — const uint32 MaxSize = FMath::Max(WidthInTiles, HeightInTiles);
401 Объявляет — const int32 vLogMinSize = FMath::CeilLogTwo(MinSize);
402 Объявляет — const int32 vLogMaxSize = FMath::CeilLogTwo(MaxSize);
405 Объявляет — const uint32 MaxLevel = VT->GetMaxLevel();
406 Объявляет — const uint32 vAddressAlignment = 1u << (vDimensions * MaxLevel);
408 Если (vLogMaxSize >= FreeList.Num())
411   Возвращает ~0u
414 Объявляет — uint16 AllocIndex = 0xffff;
415 Объявляет — uint32 vAddress = ~0u;
419 Цикл — for (int32 vLogSize = vLogMaxSize; vLogSize < FreeList.Num(); ++vLogSize)
422   Объявляет — uint16 FreeIndex = FreeList[vLogSize];
423   Цикл с условием — while (FreeIndex != 0xffff)
425     Объявляет — const FAddressBlock& AllocBlock = AddressBlocks[FreeIndex];
426     Вызывает check(AllocBlock.State == EBlockState::FreeList)
427     Если (AllocBlock.vAddress < vAddress)
429       Записывает в AllocIndex значение FreeIndex
430       Записывает в vAddress значение AllocBlock.vAddress
432     Записывает в FreeIndex значение AllocBlock.NextFree
439 Вызывает check((uint32)vLogMaxSize >= MaxLevel)
440 Объявляет — uint32 FreeMipCount = FMath::Min(3u, vLogMaxSize - MaxLevel);
442 Цикл — for (uint32 FreeMipIndex = 0; FreeMipIndex <= FreeMipCount; FreeMipIndex++)
444   Объявляет — uint16 FreeIndex = PartiallyFreeList[vLogMaxSize].Mips[FreeMipIndex];
445   Цикл с условием — while (FreeIndex != 0xffff)
447     Объявляет — FAddressBlock& AllocBlock = AddressBlocks[FreeIndex];
450     Вызывает check((AllocBlock.FreeMip == FreeMipIndex) && (AllocBlock.FreeMip == ComputeFreeMip(FreeIndex)))
452     Если (AllocBlock.vAddress < vAddress)
454       Вызывает check(AllocBlock.State == EBlockState::PartiallyFreeList)
455       Объявляет — const uint32 BlockSize = 1u << vLogMaxSize;
456       Объявляет — uint32 vCheckAddress = AllocBlock.vAddress;
457       Объявляет — const uint32 vBlockTileX0 = FMath::ReverseMortonCode2(vCheckAddress);
458       Объявляет — const uint32 vBlockTileY0 = FMath::ReverseMortonCode2(vCheckAddress >> 1);
459       Объявляет — const uint32 vBlockTileX1 = vBlockTileX0 + BlockSize;
460       Объявляет — const uint32 vBlockTileY1 = vBlockTileY0 + BlockSize;
465       Цикл с условием — while (true)
467         Объявляет — const uint32 vTileX0 = FMath::ReverseMortonCode2(vCheckAddress);
468         Объявляет — const uint32 vTileY0 = FMath::ReverseMortonCode2(vCheckAddress >> 1);
469         Объявляет — const uint32 vTileX1 = vTileX0 + WidthInTiles;
470         Объявляет — const uint32 vTileY1 = vTileY0 + HeightInTiles;
471         Если (vTileY1 > vBlockTileY1)
473           Выходит из ближайшего цикла или switch — break;
476         Если (vTileX1 <= vBlockTileX1)
478           Если (TestAllocation(FreeIndex, vTileX0, vTileY0, vTileX1, vTileY1))
482             Записывает в AllocIndex значение FreeIndex
483             Записывает в vAddress значение vCheckAddress
484             Выходит из ближайшего цикла или switch — break;
488         Обновляет vCheckAddress операцией += с vAddressAlignment
491     Записывает в FreeIndex значение AllocBlock.NextFree
495 Если (AllocIndex != 0xffff)
497   Вызывает check(vAddress != ~0u)
498   Объявляет — FAddressBlock& AllocBlock = AddressBlocks[AllocIndex];
499   Объявляет — const uint32 vTileX = FMath::ReverseMortonCode2(vAddress);
500   Объявляет — const uint32 vTileY = FMath::ReverseMortonCode2(vAddress >> 1);
502   Вызывает MarkBlockAllocated(AllocIndex, vTileX, vTileY, VT)
504   Вызывает check(AddressBlocks[AllocIndex].State != EBlockState::FreeList)
507   Объявляет — const uint32 SizeAlign = 1u << MaxLevel;
508   Объявляет — const uint32 AlignedWidthInTiles = Align(WidthInTiles, SizeAlign);
509   Объявляет — const uint32 AlignedHeightInTiles = Align(HeightInTiles, SizeAlign);
511   Записывает в AllocatedWidth значение FMath::Max(AllocatedWidth, vTileX + AlignedWidthInTiles)
512   Записывает в AllocatedHeight значение FMath::Max(AllocatedHeight, vTileY + AlignedHeightInTiles)
515 Возвращает vAddress
```

<a id="sym-1546436"></a>

## FVirtualTextureAllocator::Free

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 518 · function

```
void FVirtualTextureAllocator::Free(FAllocatedVirtualTexture * VT)
```

AST · строки 518–555

```
521 Объявляет — uint16 Key = reinterpret_cast<UPTRINT>(VT) / 16;
522 Объявляет — uint32 Index = HashTable.First(Key);
523 Цикл с условием — while (HashTable.IsValid(Index))
525   Объявляет — const uint32 NextIndex = HashTable.Next(Index);
526   Объявляет — FAddressBlock& AddressBlock = AddressBlocks[Index];
527   Если (AddressBlock.VT == VT)
529     Вызывает check(AddressBlock.State == EBlockState::AllocatedTexture)
530     Вызывает check(AddressBlock.FirstChild == 0xffff)
531     Записывает в AddressBlock.State значение EBlockState::None
532     Записывает в AddressBlock.VT значение nullptr
537     Вызывает FreeMipUpdateParents(AddressBlock.Parent)
539     Вызывает check(NumAllocations > 0u)
540     Операция — --NumAllocations
542     Объявляет — const uint32 NumPagesForBlock = 1u << (vDimensions * AddressBlock.vLogSize);
543     Вызывает check(NumAllocatedPages >= NumPagesForBlock)
544     Обновляет NumAllocatedPages операцией -= с NumPagesForBlock
548     Вызывает FreeAddressBlock(Index, true)
551     Вызывает HashTable.Remove(Key, Index)
553   Записывает в Index значение NextIndex
```

<a id="sym-1546437"></a>

## FVirtualTextureAllocator::FreeAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 557 · function

```
void FVirtualTextureAllocator::FreeAddressBlock(uint32 Index,bool bTopLevelBlock)
```

AST · строки 557–638

```
559 Объявляет — FAddressBlock& AddressBlock = AddressBlocks[Index];
560 Если (bTopLevelBlock)
563   Вызывает check(AddressBlock.State == EBlockState::None)
565 Иначе
568   Вызывает UnlinkFreeList(PartiallyFreeList[AddressBlock.vLogSize].Mips[AddressBlock.FreeMip], EBlockState::PartiallyFreeList, Index)
571 Вызывает check(AddressBlock.VT == nullptr)
572 Вызывает check(AddressBlock.NextFree == 0xffff)
573 Вызывает check(AddressBlock.PrevFree == 0xffff)
576 Записывает в AddressBlock.FirstChild значение 0xffff
579 Объявляет — uint32 SiblingIndex = AddressBlock.FirstSibling;
580 Объявляет — bool bConsolidateSiblings = SiblingIndex != 0xffff;
581 Цикл с условием — while (bConsolidateSiblings && SiblingIndex != 0xffff)
583   Объявляет — const FAddressBlock& SiblingBlock = AddressBlocks[SiblingIndex];
584   Если (SiblingIndex != Index)
586     Вызывает check(SiblingBlock.State != EBlockState::None)
587     Вызывает check(SiblingBlock.State != EBlockState::GlobalFreeList)
588     Обновляет bConsolidateSiblings операцией &= с (SiblingBlock.State == EBlockState::FreeList)
590   Записывает в SiblingIndex значение SiblingBlock.NextSibling
593 Если (!bConsolidateSiblings)
596   Вызывает LinkFreeList(FreeList[AddressBlock.vLogSize], EBlockState::FreeList, Index)
598 Иначе
601   Объявляет — uint32 FreeIndex = AddressBlock.FirstSibling;
602   Цикл с условием — while (FreeIndex != 0xffff)
604     Объявляет — FAddressBlock& FreeBlock = AddressBlocks[FreeIndex];
606     Если (FreeIndex != Index)
609       Вызывает UnlinkFreeList(FreeList[AddressBlock.vLogSize], EBlockState::FreeList, FreeIndex)
612     Вызывает LinkFreeList(GlobalFreeList, EBlockState::GlobalFreeList, FreeIndex)
614     Записывает в FreeIndex значение FreeBlock.NextSibling
617   Вызывает check(AddressBlock.State == EBlockState::GlobalFreeList)
622   Объявляет — const uint32 SortedIndexRangeEnd = FindAddressBlock(AddressBlocks[AddressBlock.FirstSibling].vAddress);
623   Вызывает check(SortedAddresses[SortedIndexRangeEnd] == AddressBlocks[AddressBlock.FirstSibling].vAddress)
624   Объявляет — const uint32 NumSiblings = 1 << vDimensions;
625   Вызывает check(SortedIndexRangeEnd + 1 >= NumSiblings)
626   Объявляет — const uint32 SortedIndexRangeStart = SortedIndexRangeEnd + 1 - NumSiblings;
629   Вызывает SortedAddresses.RemoveAt(SortedIndexRangeStart, NumSiblings - 1, EAllowShrinking::No)
630   Вызывает SortedIndices.RemoveAt(SortedIndexRangeStart, NumSiblings - 1, EAllowShrinking::No)
632   Записывает в SortedIndices[SortedIndexRangeStart] значение AddressBlock.Parent
633   Вызывает check(SortedAddresses[SortedIndexRangeStart] == AddressBlocks[AddressBlock.Parent].vAddress)
636   Вызывает FreeAddressBlock(AddressBlock.Parent, false)
```

<a id="sym-1546438"></a>

## FVirtualTextureAllocator::RecurseComputeFreeMip

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 640 · function

```
void FVirtualTextureAllocator::RecurseComputeFreeMip(uint16 BlockIndex,uint32 Depth,uint64 & IoBlockMap) const
```

AST · строки 640–716

```
642 Объявляет — const FAddressBlock& Block = AddressBlocks[BlockIndex];
645 Если (Depth < 3)
647   Объявляет — uint32 ChildIndex = Block.FirstChild;
648   Цикл с условием — while (ChildIndex != 0xffff)
650     Вызывает RecurseComputeFreeMip(ChildIndex, Depth + 1, IoBlockMap)
651     Записывает в ChildIndex значение AddressBlocks[ChildIndex].NextSibling
655 Если (Block.State == EBlockState::AllocatedTexture)
673   Объявляет — static const uint64 BlockMaskByDepth[4] = { 0xffffffffffffffffull, // 8x8 block 0x000000000f0f0f0full, // 4x4 block 0x0000000000000303ull, // 2x2 block 0x0000000000000001ull, // 1x1 block };
682   Объявляет — uint32 X = FMath::ReverseMortonCode2(Block.vAddress);
683   Объявляет — uint32 Y = FMath::ReverseMortonCode2(Block.vAddress >> 1);
691   Объявляет — uint32 RelativeX = X & ((1 << (Block.vLogSize + Depth)) - 1);
692   Объявляет — uint32 RelativeY = Y & ((1 << (Block.vLogSize + Depth)) - 1);
698   Объявляет — int32 MapShift = (Block.vLogSize + Depth - 3);
699   Объявляет — uint32 MapX;
700   Объявляет — uint32 MapY;
701   Если (MapShift >= 0)
703     Записывает в MapX значение RelativeX >> MapShift
704     Записывает в MapY значение RelativeY >> MapShift
706   Иначе
708     Записывает в MapX значение RelativeX << (-MapShift)
709     Записывает в MapY значение RelativeY << (-MapShift)
713   Объявляет — uint32 BitIndex = MapX + MapY * 8;
714   Обновляет IoBlockMap операцией |= с BlockMaskByDepth[Depth] << BitIndex
```

<a id="sym-1546439"></a>

## FVirtualTextureAllocator::ComputeFreeMip

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 718 · function

```
uint32 FVirtualTextureAllocator::ComputeFreeMip(uint16 BlockIndex) const
```

AST · строки 718–768

```
726 Объявляет — uint64 BlockMap = 0;
727 Вызывает RecurseComputeFreeMip(BlockIndex, 0, BlockMap)
748 Объявляет — static const uint64 BlockOverlapByDepth[4] = { 0x0000000000000001ull, // 8x8 block 0x0000001100000011ull, // 4x4 block 0x0033003300330033ull, // 2x2 block 0xffffffffffffffffull, // 1x1 block (unused by code, just here for reference) };
756 Объявляет — uint32 FreeMip;
757 Цикл — for (FreeMip = 0; FreeMip < 3; FreeMip++)
761   Если ((BlockOverlapByDepth[FreeMip] & BlockMap) != BlockOverlapByDepth[FreeMip])
763     Выходит из ближайшего цикла или switch — break;
767 Возвращает FreeMip
```

<a id="sym-1546440"></a>

## FVirtualTextureAllocator::DumpToConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 770 · function

```
void FVirtualTextureAllocator::DumpToConsole(bool verbose)
```

AST · строки 770–796

```
772 Цикл — for (int32 BlockID = SortedIndices.Num() - 1; BlockID >= 0; BlockID--)
774   Объявляет — FAddressBlock& Block = AddressBlocks[SortedIndices[BlockID]];
775   Объявляет — uint32 X = FMath::ReverseMortonCode2(Block.vAddress);
776   Объявляет — uint32 Y = FMath::ReverseMortonCode2(Block.vAddress >> 1);
777   Объявляет — uint32 Size = 1 << Block.vLogSize;
779   Вызывает UE_LOGF(LogVirtualTexturing, Display, "Block: vAddress %i,%i, size: %ix%i (tiles),  ", X, Y, Size, Size)
780   Если (Block.VT != nullptr)
782     Если (verbose)
784       Вызывает UE_LOGF(LogVirtualTexturing, Display, "%p", Block.VT)
786     Вызывает Block.VT->DumpToConsole(verbose)
788   Иначе
790     Если (verbose)
792       Вызывает UE_LOGF(LogVirtualTexturing, Display, "NULL VT")
```

<a id="sym-1546441"></a>

## FVirtualTextureAllocator::FillDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 799 · function

```
void FVirtualTextureAllocator::FillDebugImage(uint32 Index,uint32 * ImageData,TMap<FAllocatedVirtualTexture *,uint32> & ColorMap) const
```

AST · строки 799–875

```
801 Объявляет — const FAddressBlock& AddressBlock = AddressBlocks[Index];
802 Если (AddressBlock.State == EBlockState::AllocatedTexture || AddressBlock.State == EBlockState::FreeList)
804   Объявляет — const uint32 vTileX = FMath::ReverseMortonCode2(AddressBlock.vAddress);
805   Объявляет — const uint32 vTileY = FMath::ReverseMortonCode2(AddressBlock.vAddress >> 1);
806   Объявляет — const uint32 BlockSize = (1u << AddressBlock.vLogSize);
808   Если (vTileX + BlockSize <= AllocatedWidth && vTileY + BlockSize <= AllocatedHeight)
810     Объявляет — uint32 Color;
811     Объявляет — uint32 BorderColor;
812     Если (AddressBlock.State == EBlockState::FreeList)
815       Записывает в Color значение FColor::Black.ToPackedABGR()
816       Записывает в BorderColor значение FColor(100u, 100u, 100u).ToPackedABGR()
818     Иначе
821       Объявляет — uint32* FoundColor = ColorMap.Find(AddressBlock.VT);
822       Если (!FoundColor)
824         Записывает в FoundColor значение &ColorMap.Add(AddressBlock.VT, FColor::MakeRandomColor().ToPackedABGR())
826       Записывает в Color значение *FoundColor
827       Записывает в BorderColor значение FColor::White.ToPackedABGR()
831     Цикл — for (uint32 X = 0u; X < BlockSize; ++X)
833       Объявляет — const uint32 ImageY0 = vTileY;
834       Объявляет — const uint32 ImageY1 = vTileY + BlockSize - 1u;
835       Объявляет — const uint32 ImageX = vTileX + X;
836       Записывает в ImageData[ImageY0 * AllocatedWidth + ImageX] значение BorderColor
837       Записывает в ImageData[ImageY1 * AllocatedWidth + ImageX] значение BorderColor
840     Цикл — for (uint32 Y = 1u; Y < BlockSize - 1u; ++Y)
842       Объявляет — const uint32 ImageY = vTileY + Y;
845       Записывает в ImageData[ImageY * AllocatedWidth + vTileX] значение BorderColor
846       Записывает в ImageData[ImageY * AllocatedWidth + vTileX + BlockSize - 1u] значение BorderColor
848       Цикл — for (uint32 X = 1u; X < BlockSize - 1u; ++X)
850         Объявляет — const uint32 ImageX = vTileX + X;
851         Записывает в ImageData[ImageY * AllocatedWidth + ImageX] значение Color
855   Иначе
858     Вызывает check(AddressBlock.State == EBlockState::FreeList)
861 Иначе
861   Если (AddressBlock.State == EBlockState::PartiallyFreeList)
863     Объявляет — uint32 ChildIndex = AddressBlock.FirstChild;
864     Цикл с условием — while (ChildIndex != 0xffff)
866       Вызывает FillDebugImage(ChildIndex, ImageData, ColorMap)
867       Записывает в ChildIndex значение AddressBlocks[ChildIndex].NextSibling
870   Иначе
873     Вызывает checkf(false, TEXT("Invalid block state %d"), (int32)AddressBlock.State)
```

<a id="sym-1546442"></a>

## FVirtualTextureAllocator::SaveDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.cpp, строка 877 · function

```
void FVirtualTextureAllocator::SaveDebugImage(const TCHAR * ImageName) const
```

AST · строки 877–900

```
879 Объявляет — const uint32 EmptyColor = FColor(255, 0, 255).ToPackedABGR();
880 Объявляет — TArray<uint32> ImageData;
881 Вызывает ImageData.Init(EmptyColor, AllocatedWidth * AllocatedHeight)
882 Объявляет — TMap<FAllocatedVirtualTexture*, uint32> ColorMap;
883 Вызывает FillDebugImage(RootIndex, ImageData.GetData(), ColorMap)
885 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
886 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
887 Вызывает ImageWrapper->SetRaw(ImageData.GetData(), ImageData.Num() * 4, AllocatedWidth, AllocatedHeight, ERGBFormat::RGBA, 8)
890 Объявляет — IFileManager& FileManager = IFileManager::Get();
891 Объявляет — const FString BasePath = FPaths::ProjectUserDir();
892 Объявляет — const FString ImagePath = BasePath / ImageName;
893 Объявляет — FArchive* Ar = FileManager.CreateFileWriter(*ImagePath);
894 Если (Ar)
896   Объявляет — const TArray64<uint8>& CompressedData = ImageWrapper->GetCompressed();
897   Вызывает Ar->Serialize((void*)CompressedData.GetData(), CompressedData.Num())
898   Операция — delete Ar
```

<a id="sym-1546443"></a>

## FVirtualTextureAllocator::FVirtualTextureAllocator

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 15 · prototype

```
FVirtualTextureAllocator::FVirtualTextureAllocator(uint32 Dimensions)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546423)

<a id="sym-1546444"></a>

## FVirtualTextureAllocator::~FVirtualTextureAllocator

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 16 · prototype

```
FVirtualTextureAllocator::~FVirtualTextureAllocator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546445"></a>

## FVirtualTextureAllocator::Initialize

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 21 · prototype

```
void FVirtualTextureAllocator::Initialize(uint32 MaxSize)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546424)

Комментарий исходника

```
Initialise the allocator
```

<a id="sym-1546446"></a>

## FVirtualTextureAllocator::GetAllocatedWidth

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 23 · function

```
uint32 FVirtualTextureAllocator::GetAllocatedWidth() const
```

AST · строки 23–23

```
23 Возвращает AllocatedWidth
```

<a id="sym-1546447"></a>

## FVirtualTextureAllocator::GetAllocatedHeight

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 24 · function

```
uint32 FVirtualTextureAllocator::GetAllocatedHeight() const
```

AST · строки 24–24

```
24 Возвращает AllocatedHeight
```

<a id="sym-1546448"></a>

## FVirtualTextureAllocator::Find

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 30 · prototype

```
FAllocatedVirtualTexture * FVirtualTextureAllocator::Find(uint32 vAddress,uint32 & OutLocal_vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546429)

Комментарий исходника

```
Translate a virtual page address in the address space to a local page address within a virtual texture.
@return nullptr If there is no virtual texture allocated at this address.
```

<a id="sym-1546449"></a>

## FVirtualTextureAllocator::Find

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 31 · function

```
FAllocatedVirtualTexture * FVirtualTextureAllocator::Find(uint32 vAddress) const
```

AST · строки 31–31

```
31 Объявляет — uint32 UnusedLocal_vAddress = 0u;
31 Возвращает Find(vAddress, UnusedLocal_vAddress)
```

<a id="sym-1546450"></a>

## FVirtualTextureAllocator::Alloc

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 37 · prototype

```
uint32 FVirtualTextureAllocator::Alloc(FAllocatedVirtualTexture * VT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546435)

Комментарий исходника

```
Allocate address space for the virtual texture.
@return (~0) if no space left, the virtual page address if successfully allocated.
```

<a id="sym-1546451"></a>

## FVirtualTextureAllocator::TryAlloc

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 43 · prototype

```
bool FVirtualTextureAllocator::TryAlloc(uint32 InSize)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546430)

Комментарий исходника

```
Test if an allocation of the given size will succeed.
@return false if there isn't enough space left.
```

<a id="sym-1546452"></a>

## FVirtualTextureAllocator::Free

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 48 · prototype

```
void FVirtualTextureAllocator::Free(FAllocatedVirtualTexture * VT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546436)

Комментарий исходника

```
Free the virtual texture.
```

<a id="sym-1546453"></a>

## FVirtualTextureAllocator::GetNumAllocations

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 51 · function

```
uint32 FVirtualTextureAllocator::GetNumAllocations() const
```

AST · строки 51–51

```
51 Возвращает NumAllocations
```

<a id="sym-1546454"></a>

## FVirtualTextureAllocator::GetNumAllocatedPages

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 54 · function

```
uint32 FVirtualTextureAllocator::GetNumAllocatedPages() const
```

AST · строки 54–54

```
54 Возвращает NumAllocatedPages
```

<a id="sym-1546455"></a>

## FVirtualTextureAllocator::DumpToConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 57 · prototype

```
void FVirtualTextureAllocator::DumpToConsole(bool verbose)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546440)

Комментарий исходника

```
Output debugging information to the console.
```

<a id="sym-1546456"></a>

## FVirtualTextureAllocator::SaveDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 60 · prototype

```
void FVirtualTextureAllocator::SaveDebugImage(const TCHAR * ImageName) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546442)

<a id="sym-1546457"></a>

## FVirtualTextureAllocator::LinkFreeList

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 82 · prototype

```
void FVirtualTextureAllocator::LinkFreeList(uint16 & InOutListHead,EBlockState State,uint16 Index)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546425)

<a id="sym-1546458"></a>

## FVirtualTextureAllocator::UnlinkFreeList

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 83 · prototype

```
void FVirtualTextureAllocator::UnlinkFreeList(uint16 & InOutListHead,EBlockState State,uint16 Index)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546426)

<a id="sym-1546459"></a>

## FVirtualTextureAllocator::AcquireBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 85 · prototype

```
int32 FVirtualTextureAllocator::AcquireBlock()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546427)

<a id="sym-1546460"></a>

## FVirtualTextureAllocator::FreeAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 86 · prototype

```
void FVirtualTextureAllocator::FreeAddressBlock(uint32 Index,bool bTopLevelBlock)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546437)

<a id="sym-1546461"></a>

## FVirtualTextureAllocator::FindAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 87 · prototype

```
uint32 FVirtualTextureAllocator::FindAddressBlock(uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546428)

<a id="sym-1546462"></a>

## FVirtualTextureAllocator::SubdivideBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 89 · prototype

```
void FVirtualTextureAllocator::SubdivideBlock(uint32 ParentIndex)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546431)

<a id="sym-1546463"></a>

## FVirtualTextureAllocator::MarkBlockAllocated

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 91 · prototype

```
void FVirtualTextureAllocator::MarkBlockAllocated(uint32 Index,uint32 vAllocatedTileX,uint32 vAllocatedTileY,FAllocatedVirtualTexture * VT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546433)

<a id="sym-1546464"></a>

## FVirtualTextureAllocator::TestAllocation

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 93 · prototype

```
bool FVirtualTextureAllocator::TestAllocation(uint32 Index,uint32 vTileX0,uint32 vTileY0,uint32 vTileX1,uint32 vTileY1) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546434)

<a id="sym-1546465"></a>

## FVirtualTextureAllocator::RecurseComputeFreeMip

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 95 · prototype

```
void FVirtualTextureAllocator::RecurseComputeFreeMip(uint16 BlockIndex,uint32 Depth,uint64 & IoBlockMap) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546438)

<a id="sym-1546466"></a>

## FVirtualTextureAllocator::ComputeFreeMip

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 96 · prototype

```
uint32 FVirtualTextureAllocator::ComputeFreeMip(uint16 BlockIndex) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546439)

<a id="sym-1546467"></a>

## FVirtualTextureAllocator::FreeMipUpdateParents

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 98 · prototype

```
void FVirtualTextureAllocator::FreeMipUpdateParents(uint16 ParentIndex)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546432)

<a id="sym-1546468"></a>

## FVirtualTextureAllocator::FillDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 101 · prototype

```
void FVirtualTextureAllocator::FillDebugImage(uint32 Index,uint32 * ImageData,TMap<FAllocatedVirtualTexture *,uint32> & ColorMap) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546441)

<a id="sym-1546469"></a>

## FVirtualTextureAllocator::FAddressBlock::FAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 119 · function

```
FVirtualTextureAllocator::FAddressBlock::FAddressBlock()
```

AST · строки 119–120

```
120 Пустое тело функции.
```

<a id="sym-1546470"></a>

## FVirtualTextureAllocator::FAddressBlock::FAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 122 · function

```
FVirtualTextureAllocator::FAddressBlock::FAddressBlock(uint8 LogSize)
```

AST · строки 122–135

```
123 Инициализирует — : VT(nullptr) , vAddress(0) , vLogSize(LogSize) , MipBias(0) , Parent(0xffff) , FirstChild(0xffff) , FirstSibling(0xffff) , NextSibling(0xffff) , NextFree(0xffff) , PrevFree(0xffff) , State(EBlockState::None) , FreeMip(0)
135 Пустое тело функции.
```

<a id="sym-1546471"></a>

## FVirtualTextureAllocator::FAddressBlock::FAddressBlock

Source/Runtime/Renderer/Private/VT/VirtualTextureAllocator.h, строка 137 · function

```
FVirtualTextureAllocator::FAddressBlock::FAddressBlock(const FAddressBlock & Block,uint32 Offset,uint32 Dimensions)
```

AST · строки 137–150

```
138 Инициализирует — : VT(nullptr) , vAddress(Block.vAddress + (Offset << (Dimensions * Block.vLogSize))) , vLogSize(Block.vLogSize) , MipBias(0) , Parent(Block.Parent) , FirstChild(0xffff) , FirstSibling(Block.FirstSibling) , NextSibling(0xffff) , NextFree(0xffff) , PrevFree(0xffff) , State(EBlockState::None) , FreeMip(0)
150 Пустое тело функции.
```

<a id="sym-1546472"></a>

## FFeedbackGPUFencePool::FFeedbackGPUFencePool

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 28 · function

```
FFeedbackGPUFencePool::FFeedbackGPUFencePool(int32 NumFences)
```

Передаёт управление Fences.AddDefaulted с аргументами NumFences. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Fences.AddDefaulted(NumFences)
```

<a id="sym-1546473"></a>

## FFeedbackGPUFencePool::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 33 · function

```
void FFeedbackGPUFencePool::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1546474"></a>

## FFeedbackGPUFencePool::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 37 · function

```
void FFeedbackGPUFencePool::ReleaseRHI()
```

AST · строки 37–43

```
39 Цикл — for (int i = 0; i < Fences.Num(); ++i)
41   Вызывает Fences[i].SafeRelease()
```

<a id="sym-1546475"></a>

## FFeedbackGPUFencePool::Allocate

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 45 · function

```
void FFeedbackGPUFencePool::Allocate(FRHICommandList & RHICmdList,int32 Index)
```

AST · строки 45–52

```
47 Если (!Fences[Index])
49   Записывает в Fences[Index] значение RHICreateGPUFence(FName())
51 Вызывает Fences[Index]->Clear()
```

<a id="sym-1546476"></a>

## FFeedbackGPUFencePool::Write

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 54 · function

```
void FFeedbackGPUFencePool::Write(FRHICommandList & RHICmdList,int32 Index)
```

Передаёт управление RHICmdList.WriteGPUFence с аргументами Fences[Index]. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает RHICmdList.WriteGPUFence(Fences[Index])
```

<a id="sym-1546477"></a>

## FFeedbackGPUFencePool::Poll

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 59 · function

```
bool FFeedbackGPUFencePool::Poll(FRHICommandList & RHICmdList,int32 Index)
```

AST · строки 59–62

```
61 Возвращает Fences[Index]->Poll(RHICmdList.GetGPUMask())
```

<a id="sym-1546478"></a>

## FFeedbackGPUFencePool::GetMapFence

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 64 · function

```
FGPUFenceRHIRef FFeedbackGPUFencePool::GetMapFence(int32 Index)
```

Возвращает результат индексирования Fences значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Fences.

AST · строки 64–67

```
66 Возвращает Fences[Index]
```

<a id="sym-1546479"></a>

## FFeedbackGPUFencePool::Release

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 69 · function

```
void FFeedbackGPUFencePool::Release(int32 Index)
```

AST · строки 69–72

```
71 Вызывает Fences[Index].SafeRelease()
```

<a id="sym-1546480"></a>

## FVirtualTextureFeedback::FVirtualTextureFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 76 · function

```
FVirtualTextureFeedback::FVirtualTextureFeedback()
```

AST · строки 76–82

```
77 Инициализирует — : NumPending(0) , WriteIndex(0) , ReadIndex(0)
81 Записывает в Fences значение new FFeedbackGPUFencePool(MaxTransfers)
```

<a id="sym-1546481"></a>

## FVirtualTextureFeedback::~FVirtualTextureFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 84 · function

```
FVirtualTextureFeedback::~FVirtualTextureFeedback()
```

AST · строки 84–87

```
86 Операция — delete Fences
```

<a id="sym-1546482"></a>

## FVirtualTextureFeedback::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 89 · function

```
void FVirtualTextureFeedback::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 89–97

```
91 Цикл — for (int32 Index = 0; Index < MaxTransfers; ++Index)
93   Записывает в FeedbackItems[Index].StagingBuffer значение RHICreateStagingBuffer()
96 Вызывает Fences->InitRHI(RHICmdList)
```

<a id="sym-1546483"></a>

## FVirtualTextureFeedback::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 99 · function

```
void FVirtualTextureFeedback::ReleaseRHI()
```

AST · строки 99–107

```
101 Цикл — for (int32 Index = 0; Index < MaxTransfers; ++Index)
103   Вызывает FeedbackItems[Index].StagingBuffer.SafeRelease()
106 Вызывает Fences->ReleaseRHI()
```

<a id="sym-1546484"></a>

## FVirtualTextureFeedback::TransferGPUToCPU

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 109 · function

```
void FVirtualTextureFeedback::TransferGPUToCPU(FRHICommandList & RHICmdList,FBufferRHIRef const & Buffer,FVirtualTextureFeedbackBufferDesc const & Desc)
```

AST · строки 109–146

```
112 Если (!ensure(Desc.BufferSize > 0))
114   Завершает вызов без значения
117 Вызывает INC_DWORD_STAT(STAT_VirtualTexture_WriteFeedback)
119 Если (NumPending >= MaxTransfers)
123   Вызывает INC_DWORD_STAT(STAT_VirtualTexture_LostFeedback)
125   Вызывает Fences->Release(ReadIndex)
126   Операция — NumPending --
127   Записывает в ReadIndex значение (ReadIndex + 1) % MaxTransfers
130 Объявляет — FFeedbackItem& FeedbackItem = FeedbackItems[WriteIndex];
131 Записывает в FeedbackItem.Desc значение Desc
134 Записывает в FeedbackItem.GPUMask значение FRHIGPUMask::FromIndex(RHICmdList.GetGPUMask().GetFirstIndex())
135 Вызывает SCOPED_GPU_MASK(RHICmdList, FeedbackItem.GPUMask)
137 Объявляет — const uint32 FeedbackStride = Desc.bPageAndCount ? 2 : 1;
138 Вызывает RHICmdList.CopyToStagingBuffer(Buffer, FeedbackItem.StagingBuffer, 0, Desc.BufferSize * FeedbackStride * sizeof(uint32))
140 Вызывает Fences->Allocate(RHICmdList, WriteIndex)
141 Вызывает Fences->Write(RHICmdList, WriteIndex)
144 Записывает в WriteIndex значение (WriteIndex + 1) % MaxTransfers
145 Операция — ++NumPending
```

<a id="sym-1546485"></a>

## RDG_BUFFER_ACCESS

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 149 · function

```
FVirtualTextureFeedbackCopyParameters, RDG_BUFFER_ACCESS(Input,ERHIAccess::CopySrc)
```

Границы Ctags · строки 149–165

```
154 Объявляет — FVirtualTextureFeedbackCopyParameters* Parameters = GraphBuilder.AllocParameters<FVirtualTextureFeedbackCopyParameters>();
155 Записывает в Parameters->Input значение Buffer
157 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureFeedbackCopy"), Parameters, ERDGPassFlags::Readback, [this, Buffer, Desc](FRHICommandListImmediate& InRHICmdList) { TransferGPUToCPU(InRHICmdList, Buffer->GetRHI(), Desc); })
```

<a id="sym-1546486"></a>

## RDG_BUFFER_ACCESS::__anone88b0c2f0102

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 162 · function

```
RDG_BUFFER_ACCESS::__anone88b0c2f0102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this, Buffer, Desc]
163 Вызывает TransferGPUToCPU(InRHICmdList, Buffer->GetRHI(), Desc)
```

<a id="sym-1546487"></a>

## FVirtualTextureFeedback::CanMap

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 167 · function

```
bool FVirtualTextureFeedback::CanMap(FRHICommandListImmediate & RHICmdList)
```

AST · строки 167–178

```
169 Если (NumPending > 0u)
171   Вызывает SCOPED_GPU_MASK(RHICmdList, FeedbackItems[ReadIndex].GPUMask)
172   Возвращает Fences->Poll(RHICmdList, ReadIndex)
174 Иначе
176   Возвращает false
```

<a id="sym-1546488"></a>

## FeedbackCopyAndInterleave

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 180 · function

```
void FeedbackCopyAndInterleave(FUintPoint * RESTRICT InDest,uint32 const * RESTRICT InSource,int32 InElementCount,bool bIsPreInterleaved)
```

Границы Ctags · строки 180–194

```
182 Если (bIsPreInterleaved)
184   Вызывает FMemory::Memcpy(InDest, InSource, InElementCount * sizeof(FUintPoint))
186 Иначе
189   Цикл — for (int32 Index = 0; Index < InElementCount; ++Index)
191     Записывает в *(InDest++) значение FUintPoint(*(InSource++), 1)
```

<a id="sym-1546489"></a>

## FVirtualTextureFeedback::Map

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 196 · function

```
FVirtualTextureFeedback::FMapResult FVirtualTextureFeedback::Map(FRHICommandListImmediate & RHICmdList,int32 MaxTransfersToMap)
```

AST с фрагментами · строки 196–298

```
198 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VirtualTextureFeedback_Map)
200 Объявляет — FVirtualTextureFeedback::FMapResult MapResult;
203 Объявляет — int32 NumResults = 0;
204 Объявляет — uint32 TotalReadSize = 0;
205 Цикл — for (int32 ResultIndex = 0; ResultIndex < MaxTransfersToMap && ResultIndex < NumPending; ++ResultIndex)
207   Объявляет — const int32 FeedbackIndex = (ReadIndex + ResultIndex) % MaxTransfers;
208   Объявляет — FVirtualTextureFeedbackBufferDesc const& FeedbackItemDesc = FeedbackItems[FeedbackIndex].Desc;
210   Вызывает SCOPED_GPU_MASK(RHICmdList, FeedbackItems[FeedbackIndex].GPUMask)
211   Если (!Fences->Poll(RHICmdList, FeedbackIndex))
213     Выходит из ближайшего цикла или switch — break;
216   Операция — NumResults ++
217   Обновляет TotalReadSize операцией += с FeedbackItemDesc.BufferSize
221 Если (NumResults > 0)
224   Записывает в MapResult.MapHandle значение FreeMapResources.Num() ? FreeMapResources.Pop() : MapResources.AddDefaulted()
226   Если (NumResults == 1 && FeedbackItems[ReadIndex].Desc.bPageAndCount)
229     Объявляет — const int32 FeedbackIndex = ReadIndex;
230     Объявляет — FVirtualTextureFeedbackBufferDesc const& FeedbackItemDesc = FeedbackItems[FeedbackIndex].Desc;
231     Объявляет — FRHIGPUMask GPUMask = FeedbackItems[FeedbackIndex].GPUMask;
232     Объявляет — FStagingBufferRHIRef StagingBuffer = FeedbackItems[FeedbackIndex].StagingBuffer;
234     Вызывает SCOPED_GPU_MASK(RHICmdList, GPUMask)
235     Записывает в MapResult.Data значение (FUintPoint*)RHICmdList.LockStagingBuffer(StagingBuffer, Fences->GetMapFence(FeedbackIndex), 0, FeedbackItemDesc.BufferSize * sizeof(FUintPoint))
236     Записывает в MapResult.Size значение FeedbackItemDesc.BufferSize
238     Если (FeedbackItemDesc.bSizeInHeader)
240       Объявляет — const uint32 BufferWriteCount = MapResult.Data->X;
241       Обновляет MapResult.Data операцией += с 1
242       Записывает в MapResult.Size значение FMath::Min(BufferWriteCount, FeedbackItemDesc.BufferSize - 1)
244       Вызывает INC_DWORD_STAT_BY(STAT_VirtualTexture_ReadFeedbackLostPage, BufferWriteCount - MapResult.Size)
248     Записывает в MapResources[MapResult.MapHandle].FeedbackItemToUnlockIndex значение FeedbackIndex
250   Иначе
253     Вызывает MapResources[MapResult.MapHandle].ResultData.SetNumUninitialized(TotalReadSize, EAllowShrinking::No)
254     Записывает в MapResult.Data значение MapResources[MapResult.MapHandle].ResultData.GetData()
255     Записывает в MapResult.Size значение 0
257     Цикл — for (int32 ResultIndex = 0; ResultIndex < NumResults; ++ResultIndex)
259       Объявляет — const int32 FeedbackIndex = (ReadIndex + ResultIndex) % MaxTransfers;
260       Объявляет — FVirtualTextureFeedbackBufferDesc const& FeedbackItemDesc = FeedbackItems[FeedbackIndex].Desc;
261       Объявляет — const int32 FeedbackStride = FeedbackItemDesc.bPageAndCount ? 2 : 1;
262       Объявляет — FRHIGPUMask GPUMask = FeedbackItems[FeedbackIndex].GPUMask;
263       Объявляет — FStagingBufferRHIRef StagingBuffer = FeedbackItems[FeedbackIndex].StagingBuffer;
265       Вызывает SCOPED_GPU_MASK(RHICmdList, GPUMask)
266       Объявляет — uint32 const* Data = (uint32*)RHICmdList.LockStagingBuffer(StagingBuffer, Fences->GetMapFence(FeedbackIndex), 0, FeedbackItemDesc.BufferSize * sizeof(uint32) * FeedbackStride);
268       Если (!FeedbackItemDesc.bSizeInHeader)
270         Вызывает FeedbackCopyAndInterleave(MapResult.Data + MapResult.Size, Data, FeedbackItemDesc.BufferSize, FeedbackItemDesc.bPageAndCount)
271         Обновляет MapResult.Size операцией += с FeedbackItemDesc.BufferSize
273       Иначе
275         Объявляет — const uint32 BufferWriteCount = *Data;
276         Обновляет Data операцией += с FeedbackStride
277         Объявляет — const int32 BufferSize = FMath::Min(BufferWriteCount, FeedbackItemDesc.BufferSize - 1);
278         Вызывает FeedbackCopyAndInterleave(MapResult.Data + MapResult.Size, Data, BufferSize, FeedbackItemDesc.bPageAndCount)
279         Обновляет MapResult.Size операцией += с BufferSize
281         Вызывает INC_DWORD_STAT_BY(STAT_VirtualTexture_ReadFeedbackLostPage, BufferWriteCount - BufferSize)
284       Вызывает RHICmdList.UnlockStagingBuffer(StagingBuffer)
288   Вызывает INC_DWORD_STAT_BY(STAT_VirtualTexture_ReadFeedback, NumResults)
290   Обновляет check(MapResult.Size <= TotalReadSize) операцией // Increment the ring buffer read position. NumPending -= с NumResults
294   Записывает в ReadIndex значение (ReadIndex + NumResults) % MaxTransfers
297 Возвращает MapResult
```

<a id="sym-1546490"></a>

## FVirtualTextureFeedback::Map

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 300 · function

```
FVirtualTextureFeedback::FMapResult FVirtualTextureFeedback::Map(FRHICommandListImmediate & RHICmdList)
```

AST · строки 300–310

```
303 Вызывает SET_DWORD_STAT(STAT_VirtualTexture_PendingFeedback, NumPending)
307 Объявляет — const uint32 MaxTransfersToMap = NumPending < GVirtualTextureFeedbackLatency ? 1 : MaxTransfers;
309 Возвращает Map(RHICmdList, MaxTransfersToMap)
```

<a id="sym-1546491"></a>

## FVirtualTextureFeedback::Unmap

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.cpp, строка 312 · function

```
void FVirtualTextureFeedback::Unmap(FRHICommandListImmediate & RHICmdList,int32 MapHandle)
```

AST · строки 312–332

```
314 Если (MapHandle >= 0)
316   Объявляет — FMapResources& Resources = MapResources[MapHandle];
319   Если (Resources.FeedbackItemToUnlockIndex >= 0)
321     Вызывает SCOPED_GPU_MASK(RHICmdList, FeedbackItems[Resources.FeedbackItemToUnlockIndex].GPUMask)
322     Вызывает RHICmdList.UnlockStagingBuffer(FeedbackItems[Resources.FeedbackItemToUnlockIndex].StagingBuffer)
323     Записывает в Resources.FeedbackItemToUnlockIndex значение -1
327   Вызывает Resources.ResultData.Reset()
330   Вызывает FreeMapResources.Add(MapHandle)
```

<a id="sym-1546492"></a>

## FVirtualTextureFeedback::FVirtualTextureFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 18 · prototype

```
FVirtualTextureFeedback::FVirtualTextureFeedback()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546480)

<a id="sym-1546493"></a>

## FVirtualTextureFeedback::~FVirtualTextureFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 19 · prototype

```
FVirtualTextureFeedback::~FVirtualTextureFeedback()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546481)

<a id="sym-1546494"></a>

## FVirtualTextureFeedback::TransferGPUToCPU

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 22 · prototype

```
void FVirtualTextureFeedback::TransferGPUToCPU(FRHICommandList & RHICmdList,FBufferRHIRef const & Buffer,FVirtualTextureFeedbackBufferDesc const & Desc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546484)

Комментарий исходника

```
Commit a RHIBuffer to be transferred for later CPU analysis.
```

<a id="sym-1546495"></a>

## FVirtualTextureFeedback::TransferGPUToCPU

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 23 · prototype

```
void FVirtualTextureFeedback::TransferGPUToCPU(FRDGBuilder & GraphBuilder,class FRDGBuffer * Buffer,FVirtualTextureFeedbackBufferDesc const & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1546496"></a>

## FVirtualTextureFeedback::CanMap

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 26 · prototype

```
bool FVirtualTextureFeedback::CanMap(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546487)

Комментарий исходника

```
Returns true if there are any pending transfer results that are ready so that we can call Map().
```

<a id="sym-1546497"></a>

## FVirtualTextureFeedback::Map

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 38 · prototype

```
FMapResult FVirtualTextureFeedback::Map(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546490)

Комментарий исходника

```
Fetch all pending results into a flat output buffer for analysis.
```

<a id="sym-1546498"></a>

## FVirtualTextureFeedback::Map

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 40 · prototype

```
FMapResult FVirtualTextureFeedback::Map(FRHICommandListImmediate & RHICmdList,int32 MaxTransfersToMap)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546489)

Комментарий исходника

```
Fetch up to MaxTransfersToMap pending results into a flat output buffer for analysis.
```

<a id="sym-1546499"></a>

## FVirtualTextureFeedback::Unmap

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 43 · prototype

```
void FVirtualTextureFeedback::Unmap(FRHICommandListImmediate & RHICmdList,int32 MapHandle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546491)

Комментарий исходника

```
Always call Unmap() after finishing processing of the returned data. This releases any resources allocated for the Map().
```

<a id="sym-1546500"></a>

## FVirtualTextureFeedback::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 47 · prototype

```
void FVirtualTextureFeedback::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546482)

Комментарий исходника

```
~ Begin FRenderResource Interface
```

<a id="sym-1546501"></a>

## FVirtualTextureFeedback::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedback.h, строка 48 · prototype

```
void FVirtualTextureFeedback::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546483)

<a id="sym-1546502"></a>

## FVirtualTextureFeedbackBufferDesc::Init

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackBuffer.cpp, строка 7 · function

```
void FVirtualTextureFeedbackBufferDesc::Init(int32 InBufferSize)
```

AST · строки 7–12

```
9 Записывает в BufferSize значение InBufferSize
10 Записывает в bSizeInHeader значение false
11 Записывает в bPageAndCount значение false
```

<a id="sym-1546503"></a>

## FVirtualTextureFeedbackBufferDesc::Init2D

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackBuffer.cpp, строка 15 · function

```
void FVirtualTextureFeedbackBufferDesc::Init2D(FIntPoint InBufferSize)
```

AST · строки 15–20

```
17 Записывает в BufferSize значение InBufferSize.X * InBufferSize.Y
18 Записывает в bSizeInHeader значение false
19 Записывает в bPageAndCount значение false
```

<a id="sym-1546504"></a>

## FVirtualTextureFeedbackBufferDesc::Init2D

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackBuffer.cpp, строка 22 · function

```
void FVirtualTextureFeedbackBufferDesc::Init2D(FIntPoint InUnscaledBufferSize,TArrayView<FIntRect> const & InUnscaledViewRects,int32 InBufferScale)
```

AST · строки 22–29

```
24 Объявляет — const int32 BufferScale = FMath::Max(InBufferScale, 1);
25 Объявляет — const FIntPoint ScaledBufferSize = FIntPoint::DivideAndRoundUp(InUnscaledBufferSize, InBufferScale);
26 Записывает в BufferSize значение ScaledBufferSize.X * ScaledBufferSize.Y
27 Записывает в bSizeInHeader значение false
28 Записывает в bPageAndCount значение false
```

<a id="sym-1546505"></a>

## SubmitVirtualTextureFeedbackBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackBuffer.cpp, строка 31 · function

```
void SubmitVirtualTextureFeedbackBuffer(FRHICommandList & RHICmdList,FBufferRHIRef const & InBuffer,FVirtualTextureFeedbackBufferDesc const & InDesc)
```

Передаёт управление GVirtualTextureFeedback.TransferGPUToCPU с аргументами RHICmdList, InBuffer, InDesc. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает GVirtualTextureFeedback.TransferGPUToCPU(RHICmdList, InBuffer, InDesc)
```

<a id="sym-1546506"></a>

## SubmitVirtualTextureFeedbackBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackBuffer.cpp, строка 36 · function

```
void SubmitVirtualTextureFeedbackBuffer(class FRDGBuilder & GraphBuilder,FRDGBuffer * InBuffer,FVirtualTextureFeedbackBufferDesc const & InDesc)
```

Передаёт управление GVirtualTextureFeedback.TransferGPUToCPU с аргументами GraphBuilder, InBuffer, InDesc. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает GVirtualTextureFeedback.TransferGPUToCPU(GraphBuilder, InBuffer, InDesc)
```

<a id="sym-1546507"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 14 · prototype

```
DECLARE_GPU_STAT(VirtualTextureUpdate)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1546508"></a>

## FVirtualTextureFeedbackBufferResource::Begin

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 44 · prototype

```
void FVirtualTextureFeedbackBufferResource::Begin(FRDGBuilder & GraphBuilder,uint32 InFeedbackBufferSize,uint32 InExtendedDebugBufferSize,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546516)

Комментарий исходника

```
Allocates and prepares a new feedback buffer for write access.
```

<a id="sym-1546509"></a>

## FVirtualTextureFeedbackBufferResource::End

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 46 · prototype

```
void FVirtualTextureFeedbackBufferResource::End(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546518)

Комментарий исходника

```
Compacts the feedback buffer on the GPU and copies the compacted buffer for readback.
```

<a id="sym-1546510"></a>

## FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 49 · prototype

```
FRDGBuffer * FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546520)

Комментарий исходника

```
Resolve and return any extended debug information that is currently stored at the end of the feedback buffer.
```

<a id="sym-1546511"></a>

## FVirtualTextureFeedbackBufferResource::GetBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 52 · prototype

```
uint32 FVirtualTextureFeedbackBufferResource::GetBufferSize() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546523)

Комментарий исходника

```
Get the size of the feedback buffer from the last call to Begin().
```

<a id="sym-1546512"></a>

## FVirtualTextureFeedbackBufferResource::GetExtendedDebugBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 54 · prototype

```
uint32 FVirtualTextureFeedbackBufferResource::GetExtendedDebugBufferSize() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546524)

Комментарий исходника

```
Get the added size for the extended debug area of the feedback buffer from the last call to Begin().
```

<a id="sym-1546513"></a>

## FVirtualTextureFeedbackBufferResource::GetUAV

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 56 · prototype

```
FRHIUnorderedAccessView * FVirtualTextureFeedbackBufferResource::GetUAV() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546525)

Комментарий исходника

```
Get the UAV of the feedback buffer.
```

<a id="sym-1546514"></a>

## FVirtualTextureFeedbackBufferResource::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 59 · prototype

```
void FVirtualTextureFeedbackBufferResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546526)

Комментарий исходника

```
~ Begin FRenderResource Interface
```

<a id="sym-1546515"></a>

## GetVirtualTextureCompactedFeedbackBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 74 · prototype

```
uint32 GetVirtualTextureCompactedFeedbackBufferSize(uint32 InSourceBufferSize)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546528)

<a id="sym-1546516"></a>

## FVirtualTextureFeedbackBufferResource::Begin

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 76 · function

```
void FVirtualTextureFeedbackBufferResource::Begin(FRDGBuilder & GraphBuilder,uint32 InFeedbackBufferSize,uint32 InExtendedDebugBufferSize,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 76–110

```
82 Если (++BeginEndScopeCount != 1)
87   Завершает вызов без значения
90 Записывает в FeedbackBufferSize значение InFeedbackBufferSize
91 Записывает в ExtendedDebugBufferSize значение InExtendedDebugBufferSize
92 Записывает в FeatureLevel значение InFeatureLevel
94 Объявляет — FRDGBufferDesc BufferDesc(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), FeedbackBufferSize + InExtendedDebugBufferSize));
95 Обновляет BufferDesc.Usage операцией |= с BUF_SourceCopy
97 Вызывает AllocatePooledBuffer(BufferDesc, PooledBuffer, TEXT("VirtualTexture_FeedbackBuffer"))
99 Объявляет — FRDGBufferUAVDesc UAVDesc{};
100 Записывает в UAV значение PooledBuffer->GetOrCreateUAV(GraphBuilder.RHICmdList, UAVDesc)
102 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("VirtualTextureClear"), [UAV = UAV](FRDGAsyncTask, FRHICommandList& RHICmdList) { // Clear virtual texture feedback to default value RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute)); RHICmdList.ClearUAVUint(UAV, FUintVector4(0u, 0u, 0u, 0u)); RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVMask)); RHICmdList.BeginUAVOverlap(UAV); })
```

<a id="sym-1546517"></a>

## FVirtualTextureFeedbackBufferResource::Begin::__anon2ff841170102

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 103 · function

```
FVirtualTextureFeedbackBufferResource::Begin::__anon2ff841170102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 103–109

```
102 Захват лямбды — [UAV = UAV]
105 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
106 Вызывает RHICmdList.ClearUAVUint(UAV, FUintVector4(0u, 0u, 0u, 0u))
107 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::UAVMask))
108 Вызывает RHICmdList.BeginUAVOverlap(UAV)
```

<a id="sym-1546518"></a>

## FVirtualTextureFeedbackBufferResource::End

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 112 · function

```
void FVirtualTextureFeedbackBufferResource::End(FRDGBuilder & GraphBuilder)
```

AST · строки 112–262

```
114 Если (--BeginEndScopeCount != 0)
116   Если (!ensure(BeginEndScopeCount > 0))
119     Записывает в BeginEndScopeCount значение 0
121   Завершает вызов без значения
125 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTextureUpdate, "VirtualTextureUpdate")
127 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("VirtualTextureFeedbackTransition"), [UAV = UAV](FRHICommandListImmediate& RHICmdList) { RHICmdList.EndUAVOverlap(UAV); RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVMask, ERHIAccess::SRVCompute)); })
135 Если (!FVirtualTextureSystem::Get().HasAllocatedVirtualTextures())
137   Завершает вызов без значения
140 Объявляет — FRDGBufferRef FeedbackBuffer = GraphBuilder.RegisterExternalBuffer(PooledBuffer, ERDGBufferFlags::SkipTracking);
141 Объявляет — FRDGBufferSRVRef FeedbackBufferSRV = GraphBuilder.CreateSRV(FeedbackBuffer);
145 Объявляет — const uint32 CompactedFeedbackStride = 2;
146 Объявляет — const uint32 CompactedFeedbackBufferSize = GetVirtualTextureCompactedFeedbackBufferSize(FeedbackBufferSize);
147 Объявляет — const uint32 HashTableSize = 2 * CompactedFeedbackBufferSize;
148 Объявляет — const uint32 HashTableIndexWrapMask = HashTableSize - 1;
150 Объявляет — FRDGBufferDesc CompactedFeedbackBufferDesc(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32) * CompactedFeedbackStride, CompactedFeedbackBufferSize));
151 Обновляет CompactedFeedbackBufferDesc.Usage операцией |= с BUF_SourceCopy
152 Объявляет — FRDGBufferRef CompactedFeedbackBuffer = GraphBuilder.CreateBuffer(CompactedFeedbackBufferDesc, TEXT("VirtualTexture.CompactedFeedback"));
155 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(CompactedFeedbackBuffer, PF_R32_UINT), 0)
157 Объявляет — FRDGBufferDesc HashTableBufferDesc(FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), HashTableSize));
158 Объявляет — FRDGBufferRef HashTableKeyBuffer = GraphBuilder.CreateBuffer(HashTableBufferDesc, TEXT("VirtualTexture.HashTableKeys"));
159 Объявляет — FRDGBufferRef HashTableElementIndexBuffer = GraphBuilder.CreateBuffer(HashTableBufferDesc, TEXT("VirtualTexture.HashTableElementIndices"));
160 Объявляет — FRDGBufferRef HashTableElementCountBuffer = GraphBuilder.CreateBuffer(HashTableBufferDesc, TEXT("VirtualTexture.HashTableElementCounts"));
163 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(HashTableKeyBuffer, PF_R32_UINT), 0)
164 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(HashTableElementCountBuffer, PF_R32_UINT), 0)
166 Объявляет — FRDGBufferRef BuildHashTableIndirectArgBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(1), TEXT("VirtualTexture.BuildHashTableIndirectArgs"));
168 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
172 Объявляет — FBuildFeedbackHashTableIndirectArgsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FBuildFeedbackHashTableIndirectArgsCS::FParameters>();
174 Записывает в PassParameters->RWBuildHashTableIndirectArgs значение GraphBuilder.CreateUAV(BuildHashTableIndirectArgBuffer, PF_R32_UINT)
176 Записывает в PassParameters->FeedbackBufferAllocator значение FeedbackBufferSRV
177 Записывает в PassParameters->FeedbackBuffer значение FeedbackBufferSRV
178 Записывает в PassParameters->FeedbackBufferSize значение FeedbackBufferSize
180 Объявляет — FBuildFeedbackHashTableIndirectArgsCS::FPermutationDomain PermutationVector;
181 Вызывает PermutationVector.Set<FBuildFeedbackHashTableIndirectArgsCS::FFeedbackBufferStride>(1)
183 Объявляет — auto ComputeShader = GlobalShaderMap->GetShader<FBuildFeedbackHashTableIndirectArgsCS>(PermutationVector);
184 Объявляет — const FIntVector GroupSize = FIntVector(1, 1, 1);
186 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Hash table indirect arguments"), ComputeShader, PassParameters, GroupSize)
196 Объявляет — FBuildFeedbackHashTableCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FBuildFeedbackHashTableCS::FParameters>();
198 Записывает в PassParameters->BuildHashTableIndirectArgs значение BuildHashTableIndirectArgBuffer
200 Записывает в PassParameters->RWHashTableKeys значение GraphBuilder.CreateUAV(HashTableKeyBuffer)
201 Записывает в PassParameters->RWHashTableElementIndices значение GraphBuilder.CreateUAV(HashTableElementIndexBuffer)
202 Записывает в PassParameters->RWHashTableElementCounts значение GraphBuilder.CreateUAV(HashTableElementCountBuffer)
203 Записывает в PassParameters->HashTableSize значение HashTableSize
204 Записывает в PassParameters->HashTableIndexWrapMask значение HashTableIndexWrapMask
206 Записывает в PassParameters->FeedbackBufferAllocator значение FeedbackBufferSRV
207 Записывает в PassParameters->FeedbackBuffer значение FeedbackBufferSRV
208 Записывает в PassParameters->FeedbackBufferSize значение FeedbackBufferSize
210 Объявляет — FBuildFeedbackHashTableCS::FPermutationDomain PermutationVector;
211 Вызывает PermutationVector.Set<FBuildFeedbackHashTableCS::FFeedbackBufferStride>(1)
213 Объявляет — auto ComputeShader = GlobalShaderMap->GetShader<FBuildFeedbackHashTableCS>(PermutationVector);
215 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Build feedback hash table"), ComputeShader, PassParameters, BuildHashTableIndirectArgBuffer, 0)
226 Объявляет — FCompactFeedbackHashTableCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompactFeedbackHashTableCS::FParameters>();
228 Записывает в PassParameters->RWCompactedFeedbackBuffer значение GraphBuilder.CreateUAV(CompactedFeedbackBuffer)
229 Записывает в PassParameters->CompactedFeedbackBufferSize значение CompactedFeedbackBufferSize
230 Записывает в PassParameters->CompactedFeedbackCountShiftBits значение 0
232 Записывает в PassParameters->HashTableElementIndices значение GraphBuilder.CreateSRV(HashTableElementIndexBuffer, PF_R32_UINT)
233 Записывает в PassParameters->HashTableElementCounts значение GraphBuilder.CreateSRV(HashTableElementCountBuffer, PF_R32_UINT)
234 Записывает в PassParameters->HashTableSize значение HashTableSize
235 Записывает в PassParameters->HashTableIndexWrapMask значение HashTableIndexWrapMask
237 Записывает в PassParameters->FeedbackBufferAllocator значение FeedbackBufferSRV
238 Записывает в PassParameters->FeedbackBuffer значение FeedbackBufferSRV
239 Записывает в PassParameters->FeedbackBufferSize значение FeedbackBufferSize
241 Объявляет — FCompactFeedbackHashTableCS::FPermutationDomain PermutationVector;
242 Вызывает PermutationVector.Set<FCompactFeedbackHashTableCS::FFeedbackBufferStride>(1)
244 Объявляет — auto ComputeShader = GlobalShaderMap->GetShader<FCompactFeedbackHashTableCS>(PermutationVector);
245 Объявляет — const FIntVector GroupSize = FComputeShaderUtils::GetGroupCount(HashTableSize, FCompactFeedbackHashTableCS::GetGroupSize());
247 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Compact feedback hash table"), ComputeShader, PassParameters, GroupSize)
256 Объявляет — FVirtualTextureFeedbackBufferDesc CompactedDesc;
257 Записывает в CompactedDesc.BufferSize значение CompactedFeedbackBufferSize
258 Записывает в CompactedDesc.bSizeInHeader значение true
259 Записывает в CompactedDesc.bPageAndCount значение true
261 Вызывает SubmitVirtualTextureFeedbackBuffer(GraphBuilder, CompactedFeedbackBuffer, CompactedDesc)
```

<a id="sym-1546519"></a>

## FVirtualTextureFeedbackBufferResource::End::__anon2ff841170202

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 128 · function

```
FVirtualTextureFeedbackBufferResource::End::__anon2ff841170202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [UAV = UAV]
129 Вызывает RHICmdList.EndUAVOverlap(UAV)
130 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVMask, ERHIAccess::SRVCompute))
```

<a id="sym-1546520"></a>

## FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 264 · function

```
FRDGBuffer * FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 264–294

```
266 Если (BeginEndScopeCount <= 0 || ExtendedDebugBufferSize == 0)
268   Возвращает nullptr
272 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("VirtualTextureFeedbackTransitionBeforeExtract"), [UAV = UAV](FRHICommandList& RHICmdList) { RHICmdList.EndUAVOverlap(UAV); RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVMask, ERHIAccess::CopySrc)); })
279 Объявляет — FRDGBufferRef FeedbackBuffer = GraphBuilder.RegisterExternalBuffer(PooledBuffer, ERDGBufferFlags::SkipTracking);
281 Объявляет — FRDGBufferDesc DebugBufferCopyDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), ExtendedDebugBufferSize);
282 Объявляет — FRDGBufferRef DebugBufferCopy = GraphBuilder.CreateBuffer(DebugBufferCopyDesc, TEXT("VirtualTexture.DebugBufferCopy"));
284 Вызывает AddCopyBufferPass(GraphBuilder, DebugBufferCopy, 0, FeedbackBuffer, FeedbackBufferSize * sizeof(uint32), ExtendedDebugBufferSize * sizeof(uint32))
287 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("VirtualTextureFeedbackTransitionAfterExtract"), [UAV = UAV](FRHICommandList& RHICmdList) { RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::CopySrc, ERHIAccess::UAVMask)); RHICmdList.BeginUAVOverlap(UAV); })
293 Возвращает DebugBufferCopy
```

<a id="sym-1546521"></a>

## FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer::__anon2ff841170302

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 273 · function

```
FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer::__anon2ff841170302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — [UAV = UAV]
274 Вызывает RHICmdList.EndUAVOverlap(UAV)
275 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVMask, ERHIAccess::CopySrc))
```

<a id="sym-1546522"></a>

## FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer::__anon2ff841170402

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 288 · function

```
FVirtualTextureFeedbackBufferResource::ResolveExtendedDebugBuffer::__anon2ff841170402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 288–291

```
287 Захват лямбды — [UAV = UAV]
289 Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::CopySrc, ERHIAccess::UAVMask))
290 Вызывает RHICmdList.BeginUAVOverlap(UAV)
```

<a id="sym-1546523"></a>

## FVirtualTextureFeedbackBufferResource::GetBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 296 · function

```
uint32 FVirtualTextureFeedbackBufferResource::GetBufferSize() const
```

AST · строки 296–299

```
298 Возвращает BeginEndScopeCount > 0 ? FeedbackBufferSize : 0
```

<a id="sym-1546524"></a>

## FVirtualTextureFeedbackBufferResource::GetExtendedDebugBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 301 · function

```
uint32 FVirtualTextureFeedbackBufferResource::GetExtendedDebugBufferSize() const
```

AST · строки 301–304

```
303 Возвращает BeginEndScopeCount > 0 ? ExtendedDebugBufferSize : 0
```

<a id="sym-1546525"></a>

## FVirtualTextureFeedbackBufferResource::GetUAV

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 306 · function

```
FRHIUnorderedAccessView * FVirtualTextureFeedbackBufferResource::GetUAV() const
```

AST · строки 306–309

```
308 Возвращает UAV != nullptr && BeginEndScopeCount > 0 ? UAV : GEmptyStructuredBufferWithUAV->UnorderedAccessViewRHI.GetReference()
```

<a id="sym-1546526"></a>

## FVirtualTextureFeedbackBufferResource::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 311 · function

```
void FVirtualTextureFeedbackBufferResource::ReleaseRHI()
```

AST · строки 311–315

```
313 Записывает в PooledBuffer значение nullptr
314 Записывает в UAV значение nullptr
```

<a id="sym-1546527"></a>

## GetVirtualTextureFeedbackBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 321 · function

```
uint32 GetVirtualTextureFeedbackBufferSize(FIntPoint InViewportSize,uint32 InVirtualTextureFeedbackTileSize)
```

AST · строки 321–328

```
324 Вызывает check(InVirtualTextureFeedbackTileSize == 1 << FMath::FloorLog2(InVirtualTextureFeedbackTileSize))
326 Объявляет — FIntPoint ScaledExtent = FIntPoint::DivideAndRoundUp(InViewportSize, InVirtualTextureFeedbackTileSize);
327 Возвращает ScaledExtent.X * ScaledExtent.Y * FMath::Max(GVirtualTextureFeedbackOverdrawFactor, 1)
```

<a id="sym-1546528"></a>

## GetVirtualTextureCompactedFeedbackBufferSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 331 · function

```
uint32 GetVirtualTextureCompactedFeedbackBufferSize(uint32 InSourceBufferSize)
```

AST · строки 331–338

```
334 Объявляет — const uint32 CompactedBufferSize = InSourceBufferSize / FMath::Max(GVirtualTextureFeedbackCompactionFactor, 1);
336 Объявляет — const uint32 AlignedCompactedBufferSize = FMath::RoundUpToPowerOfTwo(FMath::Clamp(CompactedBufferSize, 16u, 16u * 1024u));
337 Возвращает AlignedCompactedBufferSize
```

<a id="sym-1546529"></a>

## AlignVirtualTextureFeedbackTileSize

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 341 · function

```
uint32 AlignVirtualTextureFeedbackTileSize(uint32 InTileSize)
```

AST · строки 341–345

```
344 Возвращает FMath::RoundUpToPowerOfTwo(FMath::Max(InTileSize, 1u))
```

<a id="sym-1546530"></a>

## SampleVirtualTextureFeedbackSequence

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 348 · function

```
uint32 SampleVirtualTextureFeedbackSequence(uint32 InFrameIndex,uint32 InVirtualTextureFeedbackTileSize)
```

AST · строки 348–362

```
351 Вызывает check(InVirtualTextureFeedbackTileSize == 1 << FMath::FloorLog2(InVirtualTextureFeedbackTileSize))
353 Объявляет — const uint32 TileSize = InVirtualTextureFeedbackTileSize;
354 Объявляет — const uint32 TileSizeLog2 = FMath::CeilLogTwo(TileSize);
355 Объявляет — const uint32 SequenceSize = FMath::Square(TileSize);
356 Объявляет — const uint32 PixelIndex = InFrameIndex % SequenceSize;
357 Объявляет — const uint32 PixelAddress = ReverseBits(PixelIndex) >> (32U - 2 * TileSizeLog2);
358 Объявляет — const uint32 X = FMath::ReverseMortonCode2(PixelAddress);
359 Объявляет — const uint32 Y = FMath::ReverseMortonCode2(PixelAddress >> 1);
360 Объявляет — const uint32 PixelSequenceIndex = X + Y * TileSize;
361 Возвращает PixelSequenceIndex
```

<a id="sym-1546531"></a>

## VirtualTexture::GetFeedbackShaderParams

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 366 · function

```
void VirtualTexture::GetFeedbackShaderParams(int32 InFrameIndex,int32 InVirtualTextureFeedbackTileSize,FFeedbackShaderParams & OutParams)
```

AST · строки 366–381

```
368 Записывает в OutParams.BufferUAV значение GVirtualTextureFeedbackBufferResource.GetUAV()
369 Записывает в OutParams.BufferSize значение GVirtualTextureFeedbackBufferResource.GetBufferSize()
370 Записывает в OutParams.ExtendedDebugBufferSize значение GVirtualTextureFeedbackBufferResource.GetExtendedDebugBufferSize()
373 Записывает в InVirtualTextureFeedbackTileSize значение AlignVirtualTextureFeedbackTileSize(InVirtualTextureFeedbackTileSize)
375 Записывает в OutParams.TileShift значение FMath::FloorLog2(InVirtualTextureFeedbackTileSize)
376 Записывает в OutParams.TileMask значение InVirtualTextureFeedbackTileSize - 1
378 Записывает в OutParams.TileJitterOffset значение SampleVirtualTextureFeedbackSequence(InFrameIndex, InVirtualTextureFeedbackTileSize)
380 Записывает в OutParams.SampleOffset значение InFrameIndex
```

<a id="sym-1546532"></a>

## VirtualTexture::GetFeedbackShaderParams

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 383 · function

```
void VirtualTexture::GetFeedbackShaderParams(FFeedbackShaderParams & OutParams)
```

AST · строки 383–387

```
385 Объявляет — const uint32 VirtualTextureFeedbackTileSize = AlignVirtualTextureFeedbackTileSize(VirtualTextureScalability::GetVirtualTextureFeedbackFactor());
386 Вызывает VirtualTexture::GetFeedbackShaderParams(GFrameNumberRenderThread, VirtualTextureFeedbackTileSize, OutParams)
```

<a id="sym-1546533"></a>

## VirtualTexture::UpdateViewUniformShaderParameters

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 389 · function

```
void VirtualTexture::UpdateViewUniformShaderParameters(FFeedbackShaderParams const & InParams,FViewUniformShaderParameters & ViewUniformShaderParameters)
```

AST · строки 389–398

```
391 Записывает в ViewUniformShaderParameters.VTFeedbackBuffer значение InParams.BufferUAV
392 Записывает в ViewUniformShaderParameters.VirtualTextureFeedbackBufferSize значение InParams.BufferSize
393 Записывает в ViewUniformShaderParameters.VirtualTextureFeedbackShift значение InParams.TileShift
394 Записывает в ViewUniformShaderParameters.VirtualTextureFeedbackMask значение InParams.TileMask
395 Записывает в ViewUniformShaderParameters.VirtualTextureFeedbackJitterOffset значение InParams.TileJitterOffset
396 Записывает в ViewUniformShaderParameters.VirtualTextureFeedbackSampleOffset значение InParams.SampleOffset
397 Записывает в ViewUniformShaderParameters.VirtualTextureExtendedDebugBufferSize значение InParams.ExtendedDebugBufferSize
```

<a id="sym-1546534"></a>

## VirtualTexture::BeginFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 400 · function

```
void VirtualTexture::BeginFeedback(FRDGBuilder & GraphBuilder,uint32 InBufferSize,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 400–405

```
402 Объявляет — const uint32 BufferSize = InBufferSize > 0 ? InBufferSize : GVirtualTextureFeedbackDefaultBufferSize;
403 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = InFeatureLevel < ERHIFeatureLevel::Num ? InFeatureLevel : GMaxRHIFeatureLevel;
404 Вызывает GVirtualTextureFeedbackBufferResource.Begin(GraphBuilder, BufferSize, 0, FeatureLevel)
```

<a id="sym-1546535"></a>

## VirtualTexture::BeginFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 407 · function

```
void VirtualTexture::BeginFeedback(FRDGBuilder & GraphBuilder,FIntPoint InViewportSize,uint32 InVirtualTextureFeedbackTileSize,bool bInExtendFeedbackForDebug,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 407–415

```
409 Объявляет — const FIntPoint ViewportSize = FIntPoint(FMath::Max(InViewportSize.X, 1), FMath::Max(InViewportSize.Y, 1));
410 Объявляет — const uint32 TileSize = InVirtualTextureFeedbackTileSize > 0 ? InVirtualTextureFeedbackTileSize : VirtualTextureScalability::GetVirtualTextureFeedbackFactor();
411 Объявляет — const uint32 AlignedTileSize = AlignVirtualTextureFeedbackTileSize(TileSize);
412 Объявляет — const uint32 BufferSize = GetVirtualTextureFeedbackBufferSize(ViewportSize, AlignedTileSize);
413 Объявляет — const uint32 ExtendedDebugBufferSize = bInExtendFeedbackForDebug ? ViewportSize.X * ViewportSize.Y : 0;
414 Вызывает GVirtualTextureFeedbackBufferResource.Begin(GraphBuilder, BufferSize, ExtendedDebugBufferSize, InFeatureLevel)
```

<a id="sym-1546536"></a>

## VirtualTexture::EndFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 417 · function

```
void VirtualTexture::EndFeedback(FRDGBuilder & GraphBuilder)
```

Передаёт управление GVirtualTextureFeedbackBufferResource.End с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает GVirtualTextureFeedbackBufferResource.End(GraphBuilder)
```

<a id="sym-1546537"></a>

## VirtualTexture::ResolveExtendedDebugBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureFeedbackResource.cpp, строка 422 · function

```
FRDGBuffer * VirtualTexture::ResolveExtendedDebugBuffer(FRDGBuilder & GraphBuilder)
```

Возвращает результат GVirtualTextureFeedbackBufferResource.ResolveExtendedDebugBuffer с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает GVirtualTextureFeedbackBufferResource.ResolveExtendedDebugBuffer(GraphBuilder)
```

<a id="sym-1546538"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 19 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(VirtualTexturing)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1546539"></a>

## FVirtualTexturePhysicalSpace::FVirtualTexturePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 58 · function

```
FVirtualTexturePhysicalSpace::FVirtualTexturePhysicalSpace(uint16 InID,const FVTPhysicalSpaceDescription & InDesc,FVTPhysicalSpaceDescriptionExt & InDescExt)
```

AST · строки 58–109

```
59 Инициализирует — : Description(InDesc) , DescriptionExt(InDescExt) , ID(InID) , NumRefs(0u) , NumResourceRefs(0u) , ResidencyMipMapBias(0.0f) , LastFrameOversubscribed(0) #if !UE_BUILD_SHIPPING , VisibleHistory(HistorySize) , LockedHistory(HistorySize) , MipMapBiasHistory(HistorySize) , HistoryIndex(0)
73 Вызывает Pool.Initialize(GetNumTiles())
76 Вызывает SetFeatureLevel(GMaxRHIFeatureLevel)
79 Цикл — for (uint32 Layer = 0u; Layer < Description.NumLayers; ++Layer)
81   Обновляет FormatString операцией += с GPixelFormats[Description.Format[Layer]].Name
84   Если (!GRHISupportsTextureViews)
86     Обновляет FormatString операцией += с (Description.bHasLayerSrgbView[Layer] ? TEXT(" (sRGB)") : TEXT(" (Linear)"))
89   Если (Layer + 1u < Description.NumLayers)
91     Обновляет FormatString операцией += с TEXT(", ")
95 Ветка препроцессора — #if !UE_BUILD_SHIPPING
97   Цикл — for (uint32 Layer = 0; Layer < Description.NumLayers; ++Layer)
99     Если (Description.NumLayers > 1)
101       Записывает в PooledRenderTargetDebugNames[Layer] значение FString::Printf(TEXT("VirtualTexture_Physical (%s) %d/%d"), *FormatString, Layer + 1, Description.NumLayers)
103     Иначе
105       Записывает в PooledRenderTargetDebugNames[Layer] значение FString::Printf(TEXT("VirtualTexture_Physical (%s)"), *FormatString)
```

<a id="sym-1546540"></a>

## FVirtualTexturePhysicalSpace::~FVirtualTexturePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 111 · function

```
FVirtualTexturePhysicalSpace::~FVirtualTexturePhysicalSpace()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1546541"></a>

## GetUnorderedAccessViewFormat

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 115 · function

```
EPixelFormat GetUnorderedAccessViewFormat(EPixelFormat InFormat)
```

AST · строки 115–130

```
119 Если (IsAnyBlockCompressedPixelFormat(InFormat))
121   Возвращает GRHISupportsUAVFormatAliasing ? GetBlockCompressedFormatUAVAliasFormat(InFormat) : PF_Unknown
124 Если (InFormat == PF_B5G5R5A1_UNORM || InFormat == PF_R5G6B5_UNORM)
126   Возвращает PF_Unknown
129 Возвращает InFormat
```

<a id="sym-1546542"></a>

## RemapVirtualTexturePhysicalSpaceFormat

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 132 · function

```
EPixelFormat RemapVirtualTexturePhysicalSpaceFormat(EPixelFormat InFormat)
```

AST · строки 132–143

```
134 Если (InFormat == PF_B8G8R8A8 && IsOpenGLPlatform(GMaxRHIShaderPlatform) && IsMobilePlatform(GMaxRHIShaderPlatform))
139   Возвращает PF_R8G8B8A8
142 Возвращает InFormat
```

<a id="sym-1546543"></a>

## FVirtualTexturePhysicalSpace::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 145 · function

```
void FVirtualTexturePhysicalSpace::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 145–194

```
147 Цикл — for (int32 Layer = 0; Layer < Description.NumLayers; ++Layer)
149   Объявляет — const EPixelFormat FormatSRV = RemapVirtualTexturePhysicalSpaceFormat(Description.Format[Layer]);
150   Объявляет — const EPixelFormat FormatUAV = GetUnorderedAccessViewFormat(FormatSRV);
151   Объявляет — const bool bCreateUAV = (FormatUAV != PF_Unknown);
154   Объявляет — const bool bDefaultToSRGB = Description.bHasLayerSrgbView[Layer];
156   Объявляет — const bool bFormatSupportsSRGB = FormatSRV != EPixelFormat::PF_R5G6B5_UNORM && FormatSRV != EPixelFormat::PF_B5G5R5A1_UNORM && FormatSRV != EPixelFormat::PF_G16;
157   Объявляет — ETextureCreateFlags VT_SRGB = (bDefaultToSRGB && bFormatSupportsSRGB) ? TexCreate_SRGB : TexCreate_None;
160   Объявляет — const uint32 TextureSize = GetTextureSize();
161   Объявляет — FPooledRenderTargetDesc Desc = FPooledRenderTargetDesc::Create2DDesc( FIntPoint(TextureSize, TextureSize), FormatSRV, FClearValueBinding::None, VT_SRGB, bCreateUAV ? TexCreate_ShaderResource | TexCreate_UAV : TexCreate_ShaderResource, false);
169   Если (bCreateUAV)
171     Записывает в Desc.UAVFormat значение FormatUAV
174   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, PooledRenderTarget[Layer], TEXT("VirtualTexture_Physical"))
175   Объявляет — FRHITexture* TextureRHI = PooledRenderTarget[Layer]->GetRHI();
178   Записывает в TextureSRV[Layer] значение RHICmdList.CreateShaderResourceView( TextureRHI, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(TextureRHI) .SetFormat(FormatSRV) .SetDisableSRGB(true))
185   Записывает в TextureSRV_SRGB[Layer] значение RHICmdList.CreateShaderResourceView( TextureRHI, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(TextureRHI) .SetFormat(FormatSRV) .SetDisableSRGB(false))
193 Вызывает INC_MEMORY_STAT_BY(STAT_TotalPhysicalMemory, GetSizeInBytes())
```

<a id="sym-1546544"></a>

## FVirtualTexturePhysicalSpace::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 196 · function

```
void FVirtualTexturePhysicalSpace::ReleaseRHI()
```

AST · строки 196–206

```
198 Вызывает DEC_MEMORY_STAT_BY(STAT_TotalPhysicalMemory, GetSizeInBytes())
200 Цикл — for (int32 Layer = 0; Layer < Description.NumLayers; ++Layer)
202   Вызывает GRenderTargetPool.FreeUnusedResource(PooledRenderTarget[Layer])
203   Вызывает TextureSRV[Layer].SafeRelease()
204   Вызывает TextureSRV_SRGB[Layer].SafeRelease()
```

<a id="sym-1546545"></a>

## FVirtualTexturePhysicalSpace::FinalizeTextures

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 208 · function

```
void FVirtualTexturePhysicalSpace::FinalizeTextures(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue)
```

AST · строки 208–218

```
210 Цикл — for (int32 Layer = 0; Layer < Description.NumLayers; ++Layer)
213   Если (FRDGTexture* Texture = GraphBuilder.FindExternalTexture(PooledRenderTarget[Layer]))
215     Вызывает ExternalAccessQueue.Add(Texture, ERHIAccess::SRVMask, ERHIPipeline::All)
```

<a id="sym-1546546"></a>

## FVirtualTexturePhysicalSpace::GetTileSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 220 · function

```
uint32 FVirtualTexturePhysicalSpace::GetTileSizeInBytes() const
```

AST · строки 220–229

```
222 Объявляет — SIZE_T TileSizeBytes = 0;
223 Цикл — for (int32 Layer = 0; Layer < Description.NumLayers; ++Layer)
225   Обновляет TileSizeBytes операцией += с CalculateImageBytes(Description.TileSize, Description.TileSize, 0, Description.Format[Layer])
227 Возвращает TileSizeBytes
```

<a id="sym-1546547"></a>

## FVirtualTexturePhysicalSpace::GetSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 231 · function

```
uint32 FVirtualTexturePhysicalSpace::GetSizeInBytes() const
```

AST · строки 231–240

```
233 Объявляет — SIZE_T TextureSizeBytes = 0;
234 Объявляет — const uint32 TextureSize = GetTextureSize();
235 Цикл — for (int32 Layer = 0; Layer < Description.NumLayers; ++Layer)
237   Обновляет TextureSizeBytes операцией += с CalculateImageBytes(TextureSize, TextureSize, 0, Description.Format[Layer])
239 Возвращает TextureSizeBytes
```

<a id="sym-1546548"></a>

## FVirtualTexturePhysicalSpace::UpdateResidencyTracking

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 242 · function

```
void FVirtualTexturePhysicalSpace::UpdateResidencyTracking(uint32 Frame)
```

AST · строки 242–286

```
244 Объявляет — float LockedUpperBound = CVarVTResidencyLockedUpperBound.GetValueOnRenderThread();
245 Объявляет — float LowerBound = CVarVTResidencyLowerBound.GetValueOnRenderThread();
246 Объявляет — float UpperBound = CVarVTResidencyUpperBound.GetValueOnRenderThread();
247 Объявляет — float AdjustmentRate = CVarVTResidencyAdjustmentRate.GetValueOnRenderThread();
248 Объявляет — float MaxMipMapBias = CVarVTResidencyMaxMipMapBias.GetValueOnRenderThread();
250 Объявляет — const uint32 NumPages = Pool.GetNumPages();
251 Объявляет — const uint32 NumLockedPages = Pool.GetNumLockedPages();
252 Объявляет — const float LockedPageResidency = (float)NumLockedPages / (float)NumPages;
254 Объявляет — const uint32 PageFreeThreshold = FMath::Max(VirtualTextureScalability::GetPageFreeThreshold(), 0u);
255 Объявляет — const uint32 FrameMinusThreshold = Frame > PageFreeThreshold ? Frame - PageFreeThreshold : 0;
256 Объявляет — const uint32 NumVisiblePages = Pool.GetNumVisiblePages(FrameMinusThreshold);
257 Объявляет — const float VisiblePageResidency = (float)NumVisiblePages / (float)NumPages;
259 Если (ResidencyMipMapBias > 0.f && VisiblePageResidency < LowerBound)
261   Обновляет ResidencyMipMapBias операцией -= с AdjustmentRate * (LowerBound - VisiblePageResidency)
263 Иначе
263   Если (VisiblePageResidency > UpperBound)
265     Обновляет ResidencyMipMapBias операцией += с AdjustmentRate * (VisiblePageResidency - UpperBound)
268 Если (ResidencyMipMapBias > 0.f)
270   Записывает в LastFrameOversubscribed значение Frame
273 Записывает в ResidencyMipMapBias значение FMath::Clamp(ResidencyMipMapBias, 0.f, MaxMipMapBias)
275 Если (!DescriptionExt.bEnableResidencyMipMapBias || LockedPageResidency > LockedUpperBound)
277   Записывает в ResidencyMipMapBias значение 0.f
280 Ветка препроцессора — #if !UE_BUILD_SHIPPING
281   Записывает в LockedHistory[HistoryIndex+1] значение LockedPageResidency
282   Записывает в VisibleHistory[HistoryIndex+1] значение VisiblePageResidency
283   Записывает в MipMapBiasHistory[HistoryIndex+1] значение ResidencyMipMapBias / MaxMipMapBias
284   Операция — HistoryIndex++
```

<a id="sym-1546549"></a>

## FVirtualTexturePhysicalSpace::DrawResidencyGraph

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 288 · function

```
void FVirtualTexturePhysicalSpace::DrawResidencyGraph(FCanvas * Canvas,FBox2D CanvasPosition,bool bDrawKey)
```

AST · строки 288–367

```
293 Ветка препроцессора — #if !UE_BUILD_SHIPPING
294   Объявляет — const int32 BorderSize = 10;
296   Объявляет — const FLinearColor BackgroundColor(0.0f, 0.0f, 0.0f, 0.7f);
297   Объявляет — const FLinearColor GraphBorderColor(0.1f, 0.1f, 0.1f);
298   Объявляет — const FLinearColor GraphResidencyColor(0.8f, 0.1f, 0.1f);
299   Объявляет — const FLinearColor GraphLockedPageColor(0.8f, 0.8f, 0.1f);
300   Объявляет — const FLinearColor GraphMipMapBiasColor(0.1f, 0.8f, 0.1f);
302   Объявляет — FCanvasTileItem BackgroundTile(CanvasPosition.Min, CanvasPosition.GetSize(), BackgroundColor);
303   Записывает в BackgroundTile.BlendMode значение SE_BLEND_AlphaBlend
304   Вызывает Canvas->DrawItem(BackgroundTile)
306   Объявляет — const FString Title = FString::Printf(TEXT("%s (%dPages, %dMB)"), *FormatString, Pool.GetNumPages(), GetSizeInBytes() / (1024 * 1024));
307   Вызывает Canvas->DrawShadowedString(CanvasPosition.Min.X + BorderSize, CanvasPosition.Min.Y, *Title, GEngine->GetSmallFont(), FLinearColor::White)
309   Если (bDrawKey)
311     Вызывает Canvas->DrawShadowedString(CanvasPosition.Min.X, CanvasPosition.Max.Y + 10, TEXT("Page Residency"), GEngine->GetSmallFont(), GraphResidencyColor)
312     Вызывает Canvas->DrawShadowedString(CanvasPosition.Min.X + 100, CanvasPosition.Max.Y + 10, TEXT("MipMap Bias"), GEngine->GetSmallFont(), GraphMipMapBiasColor)
313     Вызывает Canvas->DrawShadowedString(CanvasPosition.Min.X + 180, CanvasPosition.Max.Y + 10, TEXT("LockedPage Residency"), GEngine->GetSmallFont(), GraphLockedPageColor)
316   Обновляет CanvasPosition.Min операцией += с FVector2D(BorderSize, BorderSize)
317   Обновляет CanvasPosition.Max операцией -= с FVector2D(BorderSize, BorderSize)
319   Объявляет — const uint32 NumSamples = FMath::Min3<uint32>((uint32)CanvasPosition.GetSize().X, HistorySize, HistoryIndex);
321   Объявляет — FHitProxyId HitProxyId = Canvas->GetHitProxyId();
322   Объявляет — FBatchedElements* BatchedElements = Canvas->GetBatchedElements(FCanvas::ET_Line);
323   Вызывает BatchedElements->AddReserveLines(2 + 3 * NumSamples)
325   Вызывает BatchedElements->AddLine( FVector(CanvasPosition.Min.X - 1.0f, CanvasPosition.Max.Y, 0.0f), FVector(CanvasPosition.Min.X - 1.0f, CanvasPosition.Min.Y - 1.0f, 0.0f), GraphBorderColor, HitProxyId)
331   Вызывает BatchedElements->AddLine( FVector(CanvasPosition.Min.X, CanvasPosition.Max.Y - 1.0f, 0.0f), FVector(CanvasPosition.Max.X, CanvasPosition.Max.Y - 1.0f, 0.0f), GraphBorderColor, HitProxyId)
337   Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
339     Объявляет — float Visible0 = VisibleHistory[HistoryIndex - NumSamples + SampleIndex];
340     Объявляет — float Visible1 = VisibleHistory[HistoryIndex - NumSamples + SampleIndex + 1];
342     Вызывает BatchedElements->AddLine( FVector(CanvasPosition.Min.X + SampleIndex, CanvasPosition.Max.Y - Visible0 * CanvasPosition.GetSize().Y, 0.0f), FVector(CanvasPosition.Min.X + SampleIndex + 1, CanvasPosition.Max.Y - Visible1 * CanvasPosition.GetSize().Y, 0.0f), GraphResidencyColor, HitProxyId)
348     Объявляет — float Locked0 = LockedHistory[HistoryIndex - NumSamples + SampleIndex];
349     Объявляет — float Locked1 = LockedHistory[HistoryIndex - NumSamples + SampleIndex + 1];
351     Вызывает BatchedElements->AddLine( FVector(CanvasPosition.Min.X + SampleIndex, CanvasPosition.Max.Y - Locked0 * CanvasPosition.GetSize().Y, 0.0f), FVector(CanvasPosition.Min.X + SampleIndex + 1, CanvasPosition.Max.Y - Locked1 * CanvasPosition.GetSize().Y, 0.0f), GraphLockedPageColor, HitProxyId)
357     Объявляет — float MipMapBias0 = MipMapBiasHistory[HistoryIndex - NumSamples + SampleIndex];
358     Объявляет — float MipMapBias1 = MipMapBiasHistory[HistoryIndex - NumSamples + SampleIndex + 1];
360     Вызывает BatchedElements->AddLine( FVector(CanvasPosition.Min.X + SampleIndex, CanvasPosition.Max.Y - MipMapBias0 * CanvasPosition.GetSize().Y, 0.0f), FVector(CanvasPosition.Min.X + SampleIndex + 1, CanvasPosition.Max.Y - MipMapBias1 * CanvasPosition.GetSize().Y, 0.0f), GraphMipMapBiasColor, HitProxyId)
```

<a id="sym-1546550"></a>

## FVirtualTexturePhysicalSpace::UpdateCsvStats

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.cpp, строка 369 · function

```
void FVirtualTexturePhysicalSpace::UpdateCsvStats() const
```

AST · строки 369–383

```
371 Ветка препроцессора — #if CSV_PROFILER_STATS && !UE_BUILD_SHIPPING
372   Объявляет — FCsvProfiler* Profiler = FCsvProfiler::Get();
373   Если (Profiler->IsCapturing_Renderthread())
375     Объявляет — const FString LockedTitle = FString::Printf(TEXT("%s_%d/LockedPages"), *FormatString, GetID());
376     Вызывает Profiler->RecordCustomStat(*LockedTitle, CSV_CATEGORY_INDEX(VirtualTexturing), LockedHistory[HistoryIndex], ECsvCustomStatOp::Set)
377     Объявляет — const FString VisbileTitle = FString::Printf(TEXT("%s_%d/VisiblePages"), *FormatString, GetID());
378     Вызывает Profiler->RecordCustomStat(*VisbileTitle, CSV_CATEGORY_INDEX(VirtualTexturing), VisibleHistory[HistoryIndex], ECsvCustomStatOp::Set)
379     Объявляет — const FString MipBiasTitle = FString::Printf(TEXT("%s_%d/MipBias"), *FormatString, GetID());
380     Вызывает Profiler->RecordCustomStat(*MipBiasTitle, CSV_CATEGORY_INDEX(VirtualTexturing), MipMapBiasHistory[HistoryIndex], ECsvCustomStatOp::Set)
```

<a id="sym-1546551"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 30 · function

```
bool operator ==(const FVTPhysicalSpaceDescription & Lhs,const FVTPhysicalSpaceDescription & Rhs)
```

AST · строки 30–53

```
32 Если (Lhs.TileSize != Rhs.TileSize || Lhs.NumLayers != Rhs.NumLayers || Lhs.Dimensions != Rhs.Dimensions || Lhs.bCanSplit != Rhs.bCanSplit)
37   Возвращает false
39 Цикл — for (int32 Layer = 0; Layer < Lhs.NumLayers; ++Layer)
41   Если (Lhs.Format[Layer] != Rhs.Format[Layer])
43     Возвращает false
46   Если (Lhs.bHasLayerSrgbView[Layer] != Rhs.bHasLayerSrgbView[Layer])
48     Возвращает false
52 Возвращает true
```

<a id="sym-1546552"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 54 · function

```
bool operator !=(const FVTPhysicalSpaceDescription & Lhs,const FVTPhysicalSpaceDescription & Rhs)
```

AST · строки 54–57

```
56 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1546553"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 59 · function

```
uint32 GetTypeHash(const FVTPhysicalSpaceDescription & Desc)
```

AST · строки 59–71

```
61 Объявляет — uint32 Hash = Desc.TileSize;
62 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Dimensions))
63 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.NumLayers))
64 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.bCanSplit))
65 Цикл — for (int32 Layer = 0; Layer < Desc.NumLayers; ++Layer)
67   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.Format[Layer]))
68   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Desc.bHasLayerSrgbView[Layer]))
70 Возвращает Hash
```

<a id="sym-1546554"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 82 · function

```
bool operator ==(const FVTPhysicalSpaceDescriptionExt & Lhs,const FVTPhysicalSpaceDescriptionExt & Rhs)
```

AST · строки 82–86

```
84 Возвращает Lhs.TileWidthHeight == Rhs.TileWidthHeight && Lhs.PoolCount == Rhs.PoolCount && Lhs.bEnableResidencyMipMapBias == Rhs.bEnableResidencyMipMapBias && Lhs.ResidencyMipMapBiasGroup == Rhs.ResidencyMipMapBiasGroup
```

<a id="sym-1546555"></a>

## FVirtualTexturePhysicalSpace::FVirtualTexturePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 92 · prototype

```
FVirtualTexturePhysicalSpace::FVirtualTexturePhysicalSpace(uint16 InID,const FVTPhysicalSpaceDescription & InDesc,FVTPhysicalSpaceDescriptionExt & InDescExt)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546539)

<a id="sym-1546556"></a>

## FVirtualTexturePhysicalSpace::~FVirtualTexturePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 93 · prototype

```
FVirtualTexturePhysicalSpace::~FVirtualTexturePhysicalSpace()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546540)

<a id="sym-1546557"></a>

## FVirtualTexturePhysicalSpace::GetDescription

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 95 · function

```
const FVTPhysicalSpaceDescription & FVirtualTexturePhysicalSpace::GetDescription() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Description
```

<a id="sym-1546558"></a>

## FVirtualTexturePhysicalSpace::GetDescriptionExt

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 96 · function

```
const FVTPhysicalSpaceDescriptionExt & FVirtualTexturePhysicalSpace::GetDescriptionExt() const
```

Границы Ctags · строки 96–96

```
96 Возвращает DescriptionExt
```

<a id="sym-1546559"></a>

## FVirtualTexturePhysicalSpace::GetFormatString

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 97 · function

```
const FString & FVirtualTexturePhysicalSpace::GetFormatString() const
```

Границы Ctags · строки 97–97

```
97 Возвращает FormatString
```

<a id="sym-1546560"></a>

## FVirtualTexturePhysicalSpace::GetFormat

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 98 · function

```
EPixelFormat FVirtualTexturePhysicalSpace::GetFormat(int32 Layer) const
```

Возвращает результат индексирования Description.Format значением Layer. Проверка допустимости индекса внутри оператора [] зависит от типа Description.Format.

AST · строки 98–98

```
98 Возвращает Description.Format[Layer]
```

<a id="sym-1546561"></a>

## FVirtualTexturePhysicalSpace::GetID

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 99 · function

```
uint16 FVirtualTexturePhysicalSpace::GetID() const
```

AST · строки 99–99

```
99 Возвращает ID
```

<a id="sym-1546562"></a>

## FVirtualTexturePhysicalSpace::GetSizeInTiles

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 100 · function

```
uint32 FVirtualTexturePhysicalSpace::GetSizeInTiles() const
```

AST · строки 100–100

```
100 Возвращает DescriptionExt.TileWidthHeight
```

<a id="sym-1546563"></a>

## FVirtualTexturePhysicalSpace::GetNumTiles

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 101 · function

```
uint32 FVirtualTexturePhysicalSpace::GetNumTiles() const
```

AST · строки 101–101

```
101 Возвращает GetSizeInTiles() * GetSizeInTiles()
```

<a id="sym-1546564"></a>

## FVirtualTexturePhysicalSpace::GetTextureSize

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 102 · function

```
uint32 FVirtualTexturePhysicalSpace::GetTextureSize() const
```

AST · строки 102–102

```
102 Возвращает GetSizeInTiles() * Description.TileSize
```

<a id="sym-1546565"></a>

## FVirtualTexturePhysicalSpace::GetPhysicalLocation

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 103 · function

```
FIntVector FVirtualTexturePhysicalSpace::GetPhysicalLocation(uint16 pAddress) const
```

AST · строки 103–103

```
103 Возвращает FIntVector(pAddress % GetSizeInTiles(), pAddress / GetSizeInTiles(), 0)
```

<a id="sym-1546566"></a>

## FVirtualTexturePhysicalSpace::DoesSupport16BitPageTable

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 106 · function

```
bool FVirtualTexturePhysicalSpace::DoesSupport16BitPageTable() const
```

AST · строки 106–106

```
106 Возвращает GetSizeInTiles() <= 64u
```

<a id="sym-1546567"></a>

## FVirtualTexturePhysicalSpace::GetTileSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 108 · prototype

```
uint32 FVirtualTexturePhysicalSpace::GetTileSizeInBytes() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546546)

<a id="sym-1546568"></a>

## FVirtualTexturePhysicalSpace::GetSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 109 · prototype

```
uint32 FVirtualTexturePhysicalSpace::GetSizeInBytes() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546547)

<a id="sym-1546569"></a>

## FVirtualTexturePhysicalSpace::GetPagePool

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 111 · function

```
const FTexturePagePool & FVirtualTexturePhysicalSpace::GetPagePool() const
```

Границы Ctags · строки 111–111

```
111 Возвращает Pool
```

<a id="sym-1546570"></a>

## FVirtualTexturePhysicalSpace::GetPagePool

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 112 · function

```
FTexturePagePool & FVirtualTexturePhysicalSpace::GetPagePool()
```

Границы Ctags · строки 112–112

```
112 Возвращает Pool
```

<a id="sym-1546571"></a>

## FVirtualTexturePhysicalSpace::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 115 · prototype

```
void FVirtualTexturePhysicalSpace::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546543)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1546572"></a>

## FVirtualTexturePhysicalSpace::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 116 · prototype

```
void FVirtualTexturePhysicalSpace::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546544)

<a id="sym-1546573"></a>

## FVirtualTexturePhysicalSpace::AddRef

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 120 · function

```
uint32 FVirtualTexturePhysicalSpace::AddRef()
```

AST · строки 120–120

```
120 Возвращает ++NumRefs
```

<a id="sym-1546574"></a>

## FVirtualTexturePhysicalSpace::Release

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 121 · function

```
uint32 FVirtualTexturePhysicalSpace::Release()
```

AST · строки 121–121

```
121 Вызывает check(NumRefs > 0u)
121 Возвращает --NumRefs
```

<a id="sym-1546575"></a>

## FVirtualTexturePhysicalSpace::GetRefCount

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 122 · function

```
uint32 FVirtualTexturePhysicalSpace::GetRefCount() const
```

AST · строки 122–122

```
122 Возвращает NumRefs
```

<a id="sym-1546576"></a>

## FVirtualTexturePhysicalSpace::AddResourceRef

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 126 · function

```
uint32 FVirtualTexturePhysicalSpace::AddResourceRef()
```

AST · строки 126–126

```
126 Возвращает ++NumResourceRefs
```

<a id="sym-1546577"></a>

## FVirtualTexturePhysicalSpace::ReleaseResourceRef

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 127 · function

```
uint32 FVirtualTexturePhysicalSpace::ReleaseResourceRef()
```

AST · строки 127–127

```
127 Вызывает check(NumResourceRefs > 0u)
127 Возвращает --NumResourceRefs
```

<a id="sym-1546578"></a>

## FVirtualTexturePhysicalSpace::GetResourceRefCount

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 128 · function

```
uint32 FVirtualTexturePhysicalSpace::GetResourceRefCount() const
```

AST · строки 128–128

```
128 Возвращает NumResourceRefs
```

<a id="sym-1546579"></a>

## FVirtualTexturePhysicalSpace::GetPhysicalTexture

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 130 · function

```
TRefCountPtr<IPooledRenderTarget> FVirtualTexturePhysicalSpace::GetPhysicalTexture(int32 Layer) const
```

Возвращает результат индексирования PooledRenderTarget значением Layer. Проверка допустимости индекса внутри оператора [] зависит от типа PooledRenderTarget.

AST · строки 130–133

```
132 Возвращает PooledRenderTarget[Layer]
```

<a id="sym-1546580"></a>

## FVirtualTexturePhysicalSpace::GetPhysicalTextureSRV

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 135 · function

```
FRHIShaderResourceView * FVirtualTexturePhysicalSpace::GetPhysicalTextureSRV(int32 Layer,bool bSRGB) const
```

AST · строки 135–138

```
137 Возвращает bSRGB ? TextureSRV_SRGB[Layer] : TextureSRV[Layer]
```

<a id="sym-1546581"></a>

## FVirtualTexturePhysicalSpace::FinalizeTextures

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 141 · prototype

```
void FVirtualTexturePhysicalSpace::FinalizeTextures(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546545)

Комментарий исходника

```
Gather the necessary physical texture transitions back to SRVMask after the producer Finalize() point in the frame.
```

<a id="sym-1546582"></a>

## FVirtualTexturePhysicalSpace::UpdateResidencyTracking

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 144 · prototype

```
void FVirtualTexturePhysicalSpace::UpdateResidencyTracking(uint32 Frame)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546548)

Комментарий исходника

```
Update internal tracking of residency. This is used to update stats and to calculate a mip bias to keep within the pool budget.
```

<a id="sym-1546583"></a>

## FVirtualTexturePhysicalSpace::GetResidencyMipMapBias

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 146 · function

```
float FVirtualTexturePhysicalSpace::GetResidencyMipMapBias() const
```

AST · строки 146–146

```
146 Возвращает ResidencyMipMapBias
```

<a id="sym-1546584"></a>

## FVirtualTexturePhysicalSpace::GetLastFrameOversubscribed

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 148 · function

```
uint32 FVirtualTexturePhysicalSpace::GetLastFrameOversubscribed() const
```

AST · строки 148–148

```
148 Возвращает LastFrameOversubscribed
```

<a id="sym-1546585"></a>

## FVirtualTexturePhysicalSpace::DrawResidencyGraph

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 150 · prototype

```
void FVirtualTexturePhysicalSpace::DrawResidencyGraph(class FCanvas * Canvas,FBox2D CanvasPosition,bool bDrawKey)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546549)

Комментарий исходника

```
Draw residency graph on screen.
```

<a id="sym-1546586"></a>

## FVirtualTexturePhysicalSpace::UpdateCsvStats

Source/Runtime/Renderer/Private/VT/VirtualTexturePhysicalSpace.h, строка 152 · prototype

```
void FVirtualTexturePhysicalSpace::UpdateCsvStats() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546550)

Комментарий исходника

```
Write residency stats to CSV profiler
```

<a id="sym-1546587"></a>

## FVirtualTextureProducer::~FVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 16 · function

```
FVirtualTextureProducer::~FVirtualTextureProducer()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1546588"></a>

## FVirtualTextureProducer::Release

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 20 · function

```
void FVirtualTextureProducer::Release(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & HandleToSelf)
```

AST · строки 20–50

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureProducer::Release)
24 Если (Description.bPersistentHighestMip)
26   Вызывает System->ForceUnlockAllTiles(HandleToSelf, this)
29 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Description.NumPhysicalGroups; ++LayerIndex)
31   Объявляет — FVirtualTexturePhysicalSpace* Space = PhysicalGroups[LayerIndex].PhysicalSpace;
32   Вызывает Space->GetPagePool().EvictPages(System, HandleToSelf)
33   Вызывает PhysicalGroups[LayerIndex].PhysicalSpace.SafeRelease()
36 Вызывает PhysicalGroups.Reset()
38 Объявляет — FGraphEventArray ProducePageTasks;
39 Вызывает VirtualTexture->GatherProducePageDataTasks(HandleToSelf, ProducePageTasks)
40 Если (ProducePageTasks.Num())
42   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureProducer::Release_Wait)
43   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(ProducePageTasks, ENamedThreads::GetRenderThread_Local())
46 Операция — delete VirtualTexture
47 Записывает в VirtualTexture значение nullptr
49 Записывает в Description значение FVTProducerDescription()
```

<a id="sym-1546589"></a>

## FVirtualTextureProducerCollection::FVirtualTextureProducerCollection

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 52 · function

```
FVirtualTextureProducerCollection::FVirtualTextureProducerCollection()
```

AST · строки 52–63

```
52 Инициализирует — : NumPendingCallbacks(0u)
54 Вызывает Producers.AddDefaulted(1)
55 Записывает в Producers[0].Magic значение 1u
57 Вызывает Callbacks.AddDefaulted(CallbackList_Count)
58 Цикл — for (uint32 CallbackIndex = 0u; CallbackIndex < CallbackList_Count; ++CallbackIndex)
60   Объявляет — FCallbackEntry& Callback = Callbacks[CallbackIndex];
61   Записывает в Callback.NextIndex значение Callback.PrevIndex = CallbackIndex
```

<a id="sym-1546590"></a>

## FVirtualTextureProducerCollection::RegisterProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 65 · function

```
FVirtualTextureProducerHandle FVirtualTextureProducerCollection::RegisterProducer(FRHICommandListBase & RHICmdList,FVirtualTextureSystem * System,const FVTProducerDescription & InDesc,IVirtualTexture * InProducer)
```

AST · строки 65–112

```
67 Объявляет — const uint32 ProducerWidth = InDesc.BlockWidthInTiles * InDesc.WidthInBlocks * InDesc.TileSize;
68 Объявляет — const uint32 ProducerHeight = InDesc.BlockHeightInTiles * InDesc.HeightInBlocks * InDesc.TileSize;
69 Вызывает check(ProducerWidth > 0u)
70 Вызывает check(ProducerHeight > 0u)
71 Вызывает check(InDesc.MaxLevel <= FMath::CeilLogTwo(FMath::Max(ProducerWidth, ProducerHeight)))
72 Вызывает check(InDesc.NumTextureLayers <= VIRTUALTEXTURE_SPACE_MAXLAYERS)
73 Вызывает check(InDesc.NumPhysicalGroups <= InDesc.NumTextureLayers)
74 Вызывает check(InProducer)
76 Объявляет — const uint32 Index = AcquireEntry();
77 Объявляет — FProducerEntry& Entry = Producers[Index];
78 Записывает в Entry.Producer.Description значение InDesc
79 Записывает в Entry.Producer.VirtualTexture значение InProducer
80 Записывает в Entry.DestroyedCallbacksIndex значение AcquireCallback()
82 Объявляет — FVTPhysicalSpaceDescription PhysicalSpaceDesc;
83 Записывает в PhysicalSpaceDesc.Dimensions значение InDesc.Dimensions
84 Записывает в PhysicalSpaceDesc.TileSize значение InDesc.TileSize + InDesc.TileBorderSize * 2u
85 Записывает в PhysicalSpaceDesc.bCanSplit значение !InDesc.bRequiresSinglePhysicalPool
87 Вызывает Entry.Producer.PhysicalGroups.SetNum(InDesc.NumPhysicalGroups)
88 Цикл — for (uint32 PhysicalGroupIndex = 0u; PhysicalGroupIndex < InDesc.NumPhysicalGroups; ++PhysicalGroupIndex)
90   Записывает в PhysicalSpaceDesc.NumLayers значение 0
91   Цикл — for (uint32 LayerIndex = 0u; LayerIndex < InDesc.NumTextureLayers; ++LayerIndex)
93     Если (InDesc.PhysicalGroupIndex[LayerIndex] == PhysicalGroupIndex)
95       Записывает в PhysicalSpaceDesc.Format[PhysicalSpaceDesc.NumLayers] значение InDesc.LayerFormat[LayerIndex]
97       Записывает в PhysicalSpaceDesc.bHasLayerSrgbView[PhysicalSpaceDesc.NumLayers] значение (GRHISupportsTextureViews ? true : InDesc.bIsLayerSRGB[LayerIndex])
98       Операция — PhysicalSpaceDesc.NumLayers++
101   Вызывает check(PhysicalSpaceDesc.NumLayers > 0)
102   Записывает в Entry.Producer.PhysicalGroups[PhysicalGroupIndex].PhysicalSpace значение System->AcquirePhysicalSpace(RHICmdList, PhysicalSpaceDesc)
105 Если (InDesc.bTrackSamplingHistory)
107   Вызывает Entry.LastFramePerMip.SetNumZeroed(InDesc.MaxLevel + 1)
110 Объявляет — const FVirtualTextureProducerHandle Handle(Index, Entry.Magic);
111 Возвращает Handle
```

<a id="sym-1546591"></a>

## FVirtualTextureProducerCollection::UpdateSamplingHistory

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 114 · function

```
void FVirtualTextureProducerCollection::UpdateSamplingHistory(uint32 PackedProducerHandle,uint8 MipLevel,uint32 Frame)
```

AST · строки 114–124

```
116 Объявляет — const FVirtualTextureProducerHandle Handle(PackedProducerHandle);
117 Если (FProducerEntry* Entry = GetEntry(Handle))
119   Если (MipLevel < (uint8)Entry->LastFramePerMip.Num())
121     Записывает в Entry->LastFramePerMip[MipLevel] значение Frame
```

<a id="sym-1546592"></a>

## FVirtualTextureProducerCollection::GetLastFramePerMip

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 126 · function

```
TConstArrayView<uint32> FVirtualTextureProducerCollection::GetLastFramePerMip(const FVirtualTextureProducerHandle & Handle) const
```

AST · строки 126–136

```
128 Если (FProducerEntry const* Entry = GetEntry(Handle))
130   Если (!Entry->LastFramePerMip.IsEmpty())
132     Возвращает Entry->LastFramePerMip
135 Возвращает {}
```

<a id="sym-1546593"></a>

## FVirtualTextureProducerCollection::ReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 138 · function

```
void FVirtualTextureProducerCollection::ReleaseProducer(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & Handle)
```

AST · строки 138–167

```
140 Если (FProducerEntry* Entry = GetEntry(Handle))
142   Объявляет — uint32 CallbackIndex = Callbacks[Entry->DestroyedCallbacksIndex].NextIndex;
143   Цикл с условием — while (CallbackIndex != Entry->DestroyedCallbacksIndex)
145     Объявляет — FCallbackEntry& Callback = Callbacks[CallbackIndex];
146     Объявляет — const uint32 NextIndex = Callback.NextIndex;
147     Вызывает check(Callback.OwnerHandle == Handle)
149     Вызывает check(!Callback.bPending)
150     Записывает в Callback.bPending значение true
153     Вызывает RemoveCallbackFromList(CallbackIndex)
154     Вызывает AddCallbackToList(CallbackList_Pending, CallbackIndex)
155     Операция — ++NumPendingCallbacks
157     Записывает в CallbackIndex значение NextIndex
160   Вызывает ReleaseCallback(Entry->DestroyedCallbacksIndex)
161   Записывает в Entry->DestroyedCallbacksIndex значение 0u
163   Записывает в Entry->Magic значение (Entry->Magic + 1u) & 1023u
164   Вызывает Entry->Producer.Release(System, Handle)
165   Вызывает ReleaseEntry(Handle.Index)
```

<a id="sym-1546594"></a>

## FVirtualTextureProducerCollection::TryReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 169 · function

```
bool FVirtualTextureProducerCollection::TryReleaseProducer(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & Handle)
```

AST · строки 169–185

```
171 Если (FProducerEntry* Entry = GetEntry(Handle))
173   Объявляет — FGraphEventArray ProducePageTasks;
174   Вызывает Entry->Producer.GetVirtualTexture()->GatherProducePageDataTasks(Handle, ProducePageTasks)
176   Если (ProducePageTasks.Num() != 0)
179     Возвращает false
183 Вызывает ReleaseProducer(System, Handle)
184 Возвращает true
```

<a id="sym-1546595"></a>

## FVirtualTextureProducerCollection::CallPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 187 · function

```
void FVirtualTextureProducerCollection::CallPendingCallbacks()
```

AST · строки 187–229

```
189 Объявляет — uint32 CallbackIndex = Callbacks[CallbackList_Pending].NextIndex;
190 Объявляет — uint32 NumCallbacksChecked = 0u;
191 Цикл с условием — while (CallbackIndex != CallbackList_Pending)
193   Объявляет — FCallbackEntry& Callback = Callbacks[CallbackIndex];
194   Вызывает check(Callback.bPending)
198   Объявляет — const FCallbackEntry CallbackCopy(Callback);
199   Если (Callback.Baton)
201     Объявляет — TArray<uint32>& BatonCallbacks = CallbacksMap.FindChecked(Callback.Baton);
202     Вызывает BatonCallbacks.Remove(CallbackIndex)
203     Если (BatonCallbacks.IsEmpty())
205       Вызывает CallbacksMap.Remove(Callback.Baton)
208   Записывает в Callback.DestroyedFunction значение nullptr
209   Записывает в Callback.Baton значение nullptr
210   Записывает в Callback.OwnerHandle значение FVirtualTextureProducerHandle()
211   Записывает в Callback.PackedFlags значение 0u
212   Вызывает ReleaseCallback(CallbackIndex)
216   Если (CallbackCopy.DestroyedFunction)
218     Вызывает check(CallbackCopy.OwnerHandle.PackedValue != 0u)
219     Вызывает CallbackCopy.DestroyedFunction(CallbackCopy.OwnerHandle, CallbackCopy.Baton)
221   Записывает в CallbackIndex значение CallbackCopy.NextIndex
222   Операция — ++NumCallbacksChecked
226 Вызывает check(NumCallbacksChecked == NumPendingCallbacks)
227 Записывает в NumPendingCallbacks значение 0u
```

<a id="sym-1546596"></a>

## FVirtualTextureProducerCollection::HasPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 231 · function

```
bool FVirtualTextureProducerCollection::HasPendingCallbacks() const
```

Результат определяет оператор != для левого операнда NumPendingCallbacks и правого операнда 0.

AST · строки 231–234

```
233 Возвращает NumPendingCallbacks != 0
```

<a id="sym-1546597"></a>

## FVirtualTextureProducerCollection::AddDestroyedCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 236 · function

```
void FVirtualTextureProducerCollection::AddDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

AST · строки 236–253

```
238 Вызывает check(Function)
239 Вызывает check(Baton)
241 Объявляет — FProducerEntry* Entry = GetEntry(Handle);
242 Если (Entry)
244   Объявляет — const uint32 CallbackIndex = AcquireCallback();
245   Вызывает AddCallbackToList(Entry->DestroyedCallbacksIndex, CallbackIndex)
246   Объявляет — FCallbackEntry& Callback = Callbacks[CallbackIndex];
247   Записывает в Callback.DestroyedFunction значение Function
248   Записывает в Callback.Baton значение Baton
249   Записывает в Callback.OwnerHandle значение Handle
250   Записывает в Callback.PackedFlags значение 0u
251   Вызывает CallbacksMap.FindOrAdd(Baton).Add(CallbackIndex)
```

<a id="sym-1546598"></a>

## FVirtualTextureProducerCollection::RemoveAllCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 255 · function

```
uint32 FVirtualTextureProducerCollection::RemoveAllCallbacks(const void * Baton)
```

AST · строки 255–284

```
257 Вызывает check(Baton)
259 Объявляет — uint32 NumRemoved = 0u;
260 Объявляет — TArray<uint32>* CallbackIndices = CallbacksMap.Find(Baton);
261 Если (CallbackIndices != nullptr)
263   Перебор — for (int32 CallbackIndex : *CallbackIndices)
265     Объявляет — FCallbackEntry& Callback = Callbacks[CallbackIndex];
266     Вызывает check(Callback.Baton == Baton)
267     Вызывает check(Callback.DestroyedFunction)
268     Записывает в Callback.DestroyedFunction значение nullptr
269     Записывает в Callback.Baton значение nullptr
270     Записывает в Callback.OwnerHandle значение FVirtualTextureProducerHandle()
274     Если (!Callback.bPending)
276       Записывает в Callback.PackedFlags значение 0u
277       Вызывает ReleaseCallback(CallbackIndex)
279     Операция — ++NumRemoved
281   Вызывает CallbacksMap.Remove(Baton)
283 Возвращает NumRemoved
```

<a id="sym-1546599"></a>

## FVirtualTextureProducerCollection::NotifyRequestsCompleted

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 286 · function

```
void FVirtualTextureProducerCollection::NotifyRequestsCompleted()
```

AST с фрагментами · строки 286–302

```
288 Если (CVarVTEnableNotifyCompleted.GetValueOnAnyThread() != 0)
290   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::NotifyRequestsComplete)
292   Перебор — for (FProducerEntry& Entry : Producers)
294     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Entry.Producer.Description.bNotifyCompleted)
297     Вызывает Entry.Producer.GetVirtualTexture()->OnRequestsCompleted()
300   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1546600"></a>

## FVirtualTextureProducerCollection::FindProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 304 · function

```
FVirtualTextureProducer * FVirtualTextureProducerCollection::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 304–308

```
306 Объявляет — FProducerEntry* Entry = GetEntry(Handle);
307 Возвращает Entry ? &Entry->Producer : nullptr
```

<a id="sym-1546601"></a>

## FVirtualTextureProducerCollection::GetProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 310 · function

```
FVirtualTextureProducer & FVirtualTextureProducerCollection::GetProducer(const FVirtualTextureProducerHandle & Handle)
```

Границы Ctags · строки 310–317

```
312 Объявляет — const uint32 Index = Handle.Index;
313 Вызывает check(Index < (uint32)Producers.Num())
314 Объявляет — FProducerEntry& Entry = Producers[Index];
315 Вызывает check(Entry.Magic == Handle.Magic)
316 Возвращает Entry.Producer
```

<a id="sym-1546602"></a>

## FVirtualTextureProducerCollection::GetEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 319 · function

```
FVirtualTextureProducerCollection::FProducerEntry const * FVirtualTextureProducerCollection::GetEntry(const FVirtualTextureProducerHandle & Handle) const
```

AST · строки 319–331

```
321 Объявляет — const uint32 Index = Handle.Index;
322 Если (Index < (uint32)Producers.Num())
324   Объявляет — FProducerEntry const& Entry = Producers[Index];
325   Если (Entry.Magic == Handle.Magic)
327     Возвращает &Entry
330 Возвращает nullptr
```

<a id="sym-1546603"></a>

## FVirtualTextureProducerCollection::GetEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.cpp, строка 333 · function

```
FVirtualTextureProducerCollection::FProducerEntry * FVirtualTextureProducerCollection::GetEntry(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 333–345

```
335 Объявляет — const uint32 Index = Handle.Index;
336 Если (Index < (uint32)Producers.Num())
338   Объявляет — FProducerEntry& Entry = Producers[Index];
339   Если (Entry.Magic == Handle.Magic)
341     Возвращает &Entry
344 Возвращает nullptr
```

<a id="sym-1546604"></a>

## FVirtualTextureProducer::FVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 17 · function

```
FVirtualTextureProducer::FVirtualTextureProducer()
```

AST · строки 17–17

```
17 Инициализирует — : VirtualTexture(nullptr)
17 Пустое тело функции.
```

<a id="sym-1546605"></a>

## FVirtualTextureProducer::Release

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 19 · prototype

```
void FVirtualTextureProducer::Release(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & HandleToSelf)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546588)

<a id="sym-1546606"></a>

## FVirtualTextureProducer::GetDescription

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 21 · function

```
const FVTProducerDescription & FVirtualTextureProducer::GetDescription() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Description
```

<a id="sym-1546607"></a>

## FVirtualTextureProducer::GetVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 22 · function

```
IVirtualTexture * FVirtualTextureProducer::GetVirtualTexture() const
```

AST · строки 22–22

```
22 Возвращает VirtualTexture
```

<a id="sym-1546608"></a>

## FVirtualTextureProducer::GetName

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 23 · function

```
const FName & FVirtualTextureProducer::GetName() const
```

Границы Ctags · строки 23–23

```
23 Возвращает Description.Name
```

<a id="sym-1546609"></a>

## FVirtualTextureProducer::GetWidthInTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 24 · function

```
uint32 FVirtualTextureProducer::GetWidthInTiles() const
```

AST · строки 24–24

```
24 Возвращает Description.BlockWidthInTiles * Description.WidthInBlocks
```

<a id="sym-1546610"></a>

## FVirtualTextureProducer::GetHeightInTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 25 · function

```
uint32 FVirtualTextureProducer::GetHeightInTiles() const
```

AST · строки 25–25

```
25 Возвращает Description.BlockHeightInTiles * Description.HeightInBlocks
```

<a id="sym-1546611"></a>

## FVirtualTextureProducer::GetDepthInTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 26 · function

```
uint32 FVirtualTextureProducer::GetDepthInTiles() const
```

AST · строки 26–26

```
26 Возвращает Description.DepthInTiles
```

<a id="sym-1546612"></a>

## FVirtualTextureProducer::GetMaxLevel

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 27 · function

```
uint32 FVirtualTextureProducer::GetMaxLevel() const
```

AST · строки 27–27

```
27 Возвращает Description.MaxLevel
```

<a id="sym-1546613"></a>

## FVirtualTextureProducer::GetNumTextureLayers

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 29 · function

```
uint32 FVirtualTextureProducer::GetNumTextureLayers() const
```

AST · строки 29–29

```
29 Возвращает Description.NumTextureLayers
```

<a id="sym-1546614"></a>

## FVirtualTextureProducer::GetLayerFormat

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 30 · function

```
EPixelFormat FVirtualTextureProducer::GetLayerFormat(uint32 LayerIndex) const
```

AST · строки 30–30

```
30 Вызывает check(LayerIndex < Description.NumTextureLayers)
30 Возвращает Description.LayerFormat[LayerIndex]
```

<a id="sym-1546615"></a>

## FVirtualTextureProducer::GetPhysicalGroupIndexForTextureLayer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 31 · function

```
uint32 FVirtualTextureProducer::GetPhysicalGroupIndexForTextureLayer(uint32 LayerIndex) const
```

AST · строки 31–31

```
31 Вызывает check(LayerIndex < Description.NumTextureLayers)
31 Возвращает Description.PhysicalGroupIndex[LayerIndex]
```

<a id="sym-1546616"></a>

## FVirtualTextureProducer::GetNumPhysicalGroups

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 33 · function

```
uint32 FVirtualTextureProducer::GetNumPhysicalGroups() const
```

AST · строки 33–33

```
33 Возвращает Description.NumPhysicalGroups
```

<a id="sym-1546617"></a>

## FVirtualTextureProducer::GetPhysicalSpaceForPhysicalGroup

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 34 · function

```
FVirtualTexturePhysicalSpace * FVirtualTextureProducer::GetPhysicalSpaceForPhysicalGroup(uint32 GroupIndex) const
```

AST · строки 34–34

```
34 Вызывает check(GroupIndex < Description.NumPhysicalGroups)
34 Возвращает PhysicalGroups[GroupIndex].PhysicalSpace
```

<a id="sym-1546618"></a>

## FVirtualTextureProducer::SetLockedMipCount

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 36 · function

```
void FVirtualTextureProducer::SetLockedMipCount(uint8 InLockedMipCount)
```

Выполняет присваивание LockedMipCount из InLockedMipCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в LockedMipCount значение InLockedMipCount
```

<a id="sym-1546619"></a>

## FVirtualTextureProducer::GetLockedMipCount

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 37 · function

```
uint8 FVirtualTextureProducer::GetLockedMipCount() const
```

AST · строки 37–37

```
37 Возвращает LockedMipCount
```

<a id="sym-1546620"></a>

## FVirtualTextureProducer::~FVirtualTextureProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 41 · prototype

```
FVirtualTextureProducer::~FVirtualTextureProducer()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546587)

<a id="sym-1546621"></a>

## FVirtualTextureProducerCollection::FVirtualTextureProducerCollection

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 64 · prototype

```
FVirtualTextureProducerCollection::FVirtualTextureProducerCollection()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546589)

<a id="sym-1546622"></a>

## FVirtualTextureProducerCollection::RegisterProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 65 · prototype

```
FVirtualTextureProducerHandle FVirtualTextureProducerCollection::RegisterProducer(FRHICommandListBase & RHICmdList,FVirtualTextureSystem * System,const FVTProducerDescription & InDesc,IVirtualTexture * InProducer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546590)

<a id="sym-1546623"></a>

## FVirtualTextureProducerCollection::ReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 66 · prototype

```
void FVirtualTextureProducerCollection::ReleaseProducer(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546593)

<a id="sym-1546624"></a>

## FVirtualTextureProducerCollection::TryReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 67 · prototype

```
bool FVirtualTextureProducerCollection::TryReleaseProducer(FVirtualTextureSystem * System,const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546594)

<a id="sym-1546625"></a>

## FVirtualTextureProducerCollection::UpdateSamplingHistory

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 73 · prototype

```
void FVirtualTextureProducerCollection::UpdateSamplingHistory(uint32 PackedProducerHandle,uint8 MipLevel,uint32 Frame)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546591)

Комментарий исходника

```
Record that a page at MipLevel was sampled for the producer identified by PackedProducerHandle.
Only updates producers that were registered with bTrackSamplingHistory=true.
```

<a id="sym-1546626"></a>

## FVirtualTextureProducerCollection::GetLastFramePerMip

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 79 · prototype

```
TConstArrayView<uint32> FVirtualTextureProducerCollection::GetLastFramePerMip(const FVirtualTextureProducerHandle & Handle) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546592)

Комментарий исходника

```
Returns the LastFramePerMip array for the given producer, or an empty view if not tracking.
Entry [i] is the last frame mip i was sampled; 0 means never sampled.
```

<a id="sym-1546627"></a>

## FVirtualTextureProducerCollection::AddDestroyedCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 81 · prototype

```
void FVirtualTextureProducerCollection::AddDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546597)

<a id="sym-1546628"></a>

## FVirtualTextureProducerCollection::RemoveAllCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 82 · prototype

```
uint32 FVirtualTextureProducerCollection::RemoveAllCallbacks(const void * Baton)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546598)

<a id="sym-1546629"></a>

## FVirtualTextureProducerCollection::CallPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 83 · prototype

```
void FVirtualTextureProducerCollection::CallPendingCallbacks()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546595)

<a id="sym-1546630"></a>

## FVirtualTextureProducerCollection::HasPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 84 · prototype

```
bool FVirtualTextureProducerCollection::HasPendingCallbacks() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546596)

<a id="sym-1546631"></a>

## FVirtualTextureProducerCollection::NotifyRequestsCompleted

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 90 · prototype

```
void FVirtualTextureProducerCollection::NotifyRequestsCompleted()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546599)

Комментарий исходника

```
Notify producers that all requests have been completed. 
Only notifies when r.VT.EnableNotifyCompleted=1 and for producers with bNotifyCompleted=true.
```

<a id="sym-1546632"></a>

## FVirtualTextureProducerCollection::FindProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 96 · prototype

```
FVirtualTextureProducer * FVirtualTextureProducerCollection::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546600)

Комментарий исходника

```
Gets the producer associated with the given handle, or nullptr if handle is invalid
Returned pointer is only valid until the next call to RegisterProducer, so should not be stored beyond scope of a function
```

<a id="sym-1546633"></a>

## FVirtualTextureProducerCollection::GetProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 99 · prototype

```
FVirtualTextureProducer & FVirtualTextureProducerCollection::GetProducer(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546601)

Комментарий исходника

```
Like FindProducer, but fails check/crashes if handle is not valid.  Returns a reference, since never needs to return nullptr
```

<a id="sym-1546634"></a>

## FVirtualTextureProducerCollection::GetEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 139 · prototype

```
FProducerEntry const * FVirtualTextureProducerCollection::GetEntry(const FVirtualTextureProducerHandle & Handle) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546602)

<a id="sym-1546635"></a>

## FVirtualTextureProducerCollection::GetEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 140 · prototype

```
FProducerEntry * FVirtualTextureProducerCollection::GetEntry(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546603)

<a id="sym-1546636"></a>

## FVirtualTextureProducerCollection::RemoveEntryFromList

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 142 · function

```
void FVirtualTextureProducerCollection::RemoveEntryFromList(uint32 Index)
```

AST · строки 142–148

```
144 Объявляет — FProducerEntry& Entry = Producers[Index];
145 Записывает в Producers[Entry.PrevIndex].NextIndex значение Entry.NextIndex
146 Записывает в Producers[Entry.NextIndex].PrevIndex значение Entry.PrevIndex
147 Записывает в Entry.NextIndex значение Entry.PrevIndex = Index
```

<a id="sym-1546637"></a>

## FVirtualTextureProducerCollection::AddEntryToList

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 150 · function

```
void FVirtualTextureProducerCollection::AddEntryToList(uint32 HeadIndex,uint32 Index)
```

AST · строки 150–164

```
152 Объявляет — FProducerEntry& Head = Producers[HeadIndex];
153 Объявляет — FProducerEntry& Entry = Producers[Index];
154 Вызывает check(Index > 0u)
157 Вызывает check(Entry.NextIndex == Index)
158 Вызывает check(Entry.PrevIndex == Index)
160 Записывает в Entry.NextIndex значение HeadIndex
161 Записывает в Entry.PrevIndex значение Head.PrevIndex
162 Записывает в Producers[Head.PrevIndex].NextIndex значение Index
163 Записывает в Head.PrevIndex значение Index
```

<a id="sym-1546638"></a>

## FVirtualTextureProducerCollection::AcquireEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 166 · function

```
uint32 FVirtualTextureProducerCollection::AcquireEntry()
```

AST · строки 166–180

```
168 Объявляет — FProducerEntry& FreeHead = Producers[0u];
169 Объявляет — uint32 Index = FreeHead.NextIndex;
170 Если (Index != 0u)
172   Вызывает RemoveEntryFromList(Index)
173   Возвращает Index
176 Записывает в Index значение Producers.AddDefaulted()
177 Объявляет — FProducerEntry& Entry = Producers[Index];
178 Записывает в Entry.NextIndex значение Entry.PrevIndex = Index
179 Возвращает Index
```

<a id="sym-1546639"></a>

## FVirtualTextureProducerCollection::ReleaseEntry

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 182 · function

```
void FVirtualTextureProducerCollection::ReleaseEntry(uint32 Index)
```

AST · строки 182–186

```
184 Вызывает RemoveEntryFromList(Index)
185 Вызывает AddEntryToList(0u, Index)
```

<a id="sym-1546640"></a>

## FVirtualTextureProducerCollection::RemoveCallbackFromList

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 188 · function

```
void FVirtualTextureProducerCollection::RemoveCallbackFromList(uint32 Index)
```

AST · строки 188–194

```
190 Объявляет — FCallbackEntry& Entry = Callbacks[Index];
191 Записывает в Callbacks[Entry.PrevIndex].NextIndex значение Entry.NextIndex
192 Записывает в Callbacks[Entry.NextIndex].PrevIndex значение Entry.PrevIndex
193 Записывает в Entry.NextIndex значение Entry.PrevIndex = Index
```

<a id="sym-1546641"></a>

## FVirtualTextureProducerCollection::AddCallbackToList

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 196 · function

```
void FVirtualTextureProducerCollection::AddCallbackToList(uint32 HeadIndex,uint32 Index)
```

AST · строки 196–210

```
198 Объявляет — FCallbackEntry& Head = Callbacks[HeadIndex];
199 Объявляет — FCallbackEntry& Entry = Callbacks[Index];
200 Вызывает check(Index >= CallbackList_Count)
203 Вызывает check(Entry.NextIndex == Index)
204 Вызывает check(Entry.PrevIndex == Index)
206 Записывает в Entry.NextIndex значение HeadIndex
207 Записывает в Entry.PrevIndex значение Head.PrevIndex
208 Записывает в Callbacks[Head.PrevIndex].NextIndex значение Index
209 Записывает в Head.PrevIndex значение Index
```

<a id="sym-1546642"></a>

## FVirtualTextureProducerCollection::AcquireCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 212 · function

```
uint32 FVirtualTextureProducerCollection::AcquireCallback()
```

AST · строки 212–226

```
214 Объявляет — FCallbackEntry& FreeHead = Callbacks[CallbackList_Free];
215 Объявляет — uint32 Index = FreeHead.NextIndex;
216 Если (Index != CallbackList_Free)
218   Вызывает RemoveCallbackFromList(Index)
219   Возвращает Index
222 Записывает в Index значение Callbacks.AddDefaulted()
223 Объявляет — FCallbackEntry& Entry = Callbacks[Index];
224 Записывает в Entry.NextIndex значение Entry.PrevIndex = Index
225 Возвращает Index
```

<a id="sym-1546643"></a>

## FVirtualTextureProducerCollection::ReleaseCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureProducer.h, строка 228 · function

```
void FVirtualTextureProducerCollection::ReleaseCallback(uint32 Index)
```

AST · строки 228–232

```
230 Вызывает RemoveCallbackFromList(Index)
231 Вызывает AddCallbackToList(CallbackList_Free, Index)
```

<a id="sym-1546644"></a>

## FPhysicalTileLocation::FPhysicalTileLocation

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 12 · function

```
FPhysicalTileLocation::FPhysicalTileLocation()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1546645"></a>

## FPhysicalTileLocation::FPhysicalTileLocation

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 13 · function

```
FPhysicalTileLocation::FPhysicalTileLocation(const FIntVector & InVec)
```

AST · строки 13–19

```
14 Инициализирует — : TileX(InVec.X) , TileY(InVec.Y)
17 Вызывает checkSlow(InVec.X >= 0 && InVec.X <= 255)
18 Вызывает checkSlow(InVec.Y >= 0 && InVec.Y <= 255)
```

<a id="sym-1546646"></a>

## FPageTableUpdate::FPageTableUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 36 · function

```
FPageTableUpdate::FPageTableUpdate()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1546647"></a>

## FPageTableUpdate::FPageTableUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 37 · prototype

```
FPageTableUpdate::FPageTableUpdate(const FPageTableUpdate & Other)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546648"></a>

## FPageTableUpdate::operator =

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 38 · prototype

```
FPageTableUpdate & FPageTableUpdate::operator =(const FPageTableUpdate & Other)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1546649"></a>

## FPageTableUpdate::FPageTableUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 40 · function

```
FPageTableUpdate::FPageTableUpdate(const FPageTableUpdate & Update,uint32 Offset,uint8 vDimensions)
```

AST · строки 40–45

```
41 Инициализирует — : vAddress(Update.vAddress + (Offset << (vDimensions * Update.vLogSize))) , pTileLocation(Update.pTileLocation) , vLevel(Update.vLevel) , vLogSize(Update.vLogSize)
45 Пустое тело функции.
```

<a id="sym-1546650"></a>

## FPageTableUpdate::Check

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 47 · function

```
void FPageTableUpdate::Check(uint8 vDimensions)
```

AST · строки 47–52

```
49 Объявляет — const uint32 LowBitMask = (1u << (vDimensions * vLogSize)) - 1;
50 Вызывает check((vAddress & LowBitMask) == 0)
```

<a id="sym-1546651"></a>

## TVTTilePriorityAndIndex::TVTTilePriorityAndIndex

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 61 · prototype

```
TVTTilePriorityAndIndex::TVTTilePriorityAndIndex()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546652"></a>

## TVTTilePriorityAndIndex::TVTTilePriorityAndIndex

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 63 · function

```
TVTTilePriorityAndIndex::TVTTilePriorityAndIndex(uint64 InIndex,PriorityKeyType && InPriorityKey)
```

AST · строки 63–69

```
65 Инициализирует — : SortablePackedValue(InIndex | (InPriorityKey.PackedValue << NumBitsForIndex))
67 Вызывает checkfSlow(InIndex < (1ull << NumBitsForIndex), TEXT("The index and priority are packed onto a single uint64. Only NumBitsForIndex bits are allowed for the index"))
68 Вызывает checkfSlow((InPriorityKey.PackedValue & ~(~0ull >> NumBitsForIndex)) == 0, TEXT("In TVTTilePriorityAndIndex, the priority key is merged with the index into a single uint64. Thus the first N bits of the priority key will be ignored."))
```

<a id="sym-1546653"></a>

## TVTTilePriorityAndIndex::TVTTilePriorityAndIndex

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 72 · function

```
TVTTilePriorityAndIndex::TVTTilePriorityAndIndex(uint64 InIndex,TArgs &&...InArgs)
```

AST · строки 72–74

```
73 Инициализирует — : TVTTilePriorityAndIndex(InIndex, PriorityKeyType(std::forward<TArgs>(InArgs) ...))
74 Пустое тело функции.
```

<a id="sym-1546654"></a>

## TVTTilePriorityAndIndex::operator <

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 77 · function

```
bool TVTTilePriorityAndIndex::operator <(const TVTTilePriorityAndIndex<PriorityKeyType,NumBitsForIndex> & InOther) const
```

Результат определяет оператор > для левого операнда SortablePackedValue и правого операнда InOther.SortablePackedValue.

AST · строки 77–77

```
77 Возвращает SortablePackedValue > InOther.SortablePackedValue
```

<a id="sym-1546655"></a>

## TVTTilePriorityAndIndex::GetPriorityKey

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 79 · function

```
PriorityKeyType TVTTilePriorityAndIndex::GetPriorityKey()
```

Возвращает результат PriorityKeyType с аргументами SortablePackedValue >> NumBitsForIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает PriorityKeyType(SortablePackedValue >> NumBitsForIndex)
```

<a id="sym-1546656"></a>

## FVTRequestPriority::FVTRequestPriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 91 · prototype

```
FVTRequestPriority::FVTRequestPriority()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546657"></a>

## FVTRequestPriority::FVTRequestPriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 93 · function

```
FVTRequestPriority::FVTRequestPriority(bool bInLocked,bool bInStreaming,EVTProducerPriority InProducerPriority,EVTInvalidatePriority InInvalidatePriority,uint32 InPagePriority)
```

AST · строки 93–103

```
94 Инициализирует — : PagePriority(InPagePriority) , InvalidatePriority(static_cast<uint8>(InInvalidatePriority)) , ProducerPriority(static_cast<uint8>(InProducerPriority)) , Streaming((uint64)(bInStreaming ? 1 : 0)) , Locked((uint64)(bInLocked ? 1 : 0)) , Pad(0)
101 Вызывает checkfSlow(static_cast<uint64>(InInvalidatePriority) <= (1 << 1), TEXT("EVTInvalidatePriority should be packable on 1 bit"))
102 Вызывает checkfSlow(static_cast<uint64>(InProducerPriority) <= (1 << 3), TEXT("EVTProducerPriority should be packable on 3 bits"))
```

<a id="sym-1546658"></a>

## FVTRequestPriority::FVTRequestPriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 105 · function

```
FVTRequestPriority::FVTRequestPriority(uint64 InPackedValue)
```

AST · строки 105–107

```
106 Инициализирует — : PackedValue(InPackedValue)
107 Пустое тело функции.
```

<a id="sym-1546659"></a>

## FVTLocalTilePriority::FVTLocalTilePriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 128 · prototype

```
FVTLocalTilePriority::FVTLocalTilePriority()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546660"></a>

## FVTLocalTilePriority::FVTLocalTilePriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 130 · function

```
FVTLocalTilePriority::FVTLocalTilePriority(EVTProducerPriority InProducerPriority,EVTInvalidatePriority InInvalidatePriority,uint8 InMipLevel)
```

AST · строки 130–138

```
131 Инициализирует — : MipLevel(InMipLevel) , InvalidatePriority(static_cast<uint8>(InInvalidatePriority)) , ProducerPriority(static_cast<uint8>(InProducerPriority)) , Pad(0)
136 Вызывает checkfSlow(static_cast<uint64>(InProducerPriority) <= (1 << 3), TEXT("EVTProducerPriority should be packable on 3 bits"))
137 Вызывает checkfSlow(static_cast<uint64>(InMipLevel) <= (1 << 4), TEXT("Mip level should be packable on 4 bits"))
```

<a id="sym-1546661"></a>

## FVTLocalTilePriority::FVTLocalTilePriority

Source/Runtime/Renderer/Private/VT/VirtualTextureShared.h, строка 140 · function

```
FVTLocalTilePriority::FVTLocalTilePriority(uint64 InPackedValue)
```

AST · строки 140–142

```
141 Инициализирует — : PackedValue(InPackedValue)
142 Пустое тело функции.
```

<a id="sym-1546662"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVirtualTextureSpace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1546663"></a>

## GetFormatForNumLayers

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 45 · function

```
EPixelFormat GetFormatForNumLayers(uint32 NumLayers,EVTPageTableFormat Format)
```

AST · строки 45–56

```
47 Объявляет — const bool bUse16Bits = (Format == EVTPageTableFormat::UInt16);
48 Выбор ветви — switch (NumLayers)
50   Ветка 1u
50     Возвращает bUse16Bits ? PF_R16_UINT : PF_R32_UINT
51   Ветка 2u
51     Возвращает bUse16Bits ? PF_R16G16_UINT : PF_R32G32_UINT
52   Ветка 3u
53   Ветка 4u
53     Возвращает bUse16Bits ? PF_R16G16B16A16_UINT : PF_R32G32B32A32_UINT
54   Ветка default
54     Вызывает checkNoEntry()
54     Возвращает PF_Unknown
```

<a id="sym-1546664"></a>

## FVirtualTextureSpace::FVirtualTextureSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 58 · function

```
FVirtualTextureSpace::FVirtualTextureSpace(FVirtualTextureSystem * InSystem,uint8 InID,const FVTSpaceDescription & InDesc,uint32 InSizeNeeded)
```

AST · строки 58–104

```
59 Инициализирует — : Description(InDesc) , Allocator(InDesc.Dimensions) , ID(InID) , bNeedToAllocatePageTable(true) , bNeedToAllocatePageTableIndirection(InDesc.IndirectionTextureSize > 0)
66 Объявляет — const uint32 PhysicalTileSize = InDesc.TileSize + InDesc.TileBorderSize * 2u;
67 Объявляет — const uint32 MaxSizeInTiles = GetMax2DTextureDimension() / PhysicalTileSize;
68 Объявляет — const uint32 MaxNumTiles = MaxSizeInTiles * MaxSizeInTiles;
69 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < InDesc.NumPageTableLayers; ++LayerIndex)
71   Вызывает PhysicalPageMap[LayerIndex].Initialize(MaxNumTiles, LayerIndex, InDesc.Dimensions)
74 Объявляет — uint32 NumLayersToAllocate = InDesc.NumPageTableLayers;
75 Объявляет — uint32 PageTableIndex = 0u;
76 Вызывает FMemory::Memzero(TexturePixelFormat)
77 Цикл с условием — while (NumLayersToAllocate > 0u)
79   Объявляет — const uint32 NumLayersForTexture = FMath::Min(NumLayersToAllocate, LayersPerPageTableTexture);
80   Объявляет — const EPixelFormat PixelFormat = GetFormatForNumLayers(NumLayersForTexture, InDesc.PageTableFormat);
81   Записывает в TexturePixelFormat[PageTableIndex] значение PixelFormat
82   Обновляет NumLayersToAllocate операцией -= с NumLayersForTexture
83   Операция — ++PageTableIndex
86 Ветка препроцессора — #if !UE_BUILD_SHIPPING
87   Объявляет — const uint32 NumPageTableTextures = GetNumPageTableTextures();
88   Вызывает check (NumPageTableTextures == PageTableIndex)
89   Цикл — for (uint32 TextureIndex = 0; TextureIndex < NumPageTableTextures; ++TextureIndex)
91     Если (PageTableIndex > 1u)
93       Записывает в PageTableDebugNames[TextureIndex] значение FString::Printf(TEXT("VirtualTexture_PageTable (%s) %d/%d"), GPixelFormats[TexturePixelFormat[TextureIndex]].Name, TextureIndex + 1, NumPageTableTextures)
95     Иначе
97       Записывает в PageTableDebugNames[TextureIndex] значение FString::Printf(TEXT("VirtualTexture_PageTable (%s)"), GPixelFormats[TexturePixelFormat[TextureIndex]].Name)
102 Вызывает Allocator.Initialize(Description.MaxSpaceSize)
```

<a id="sym-1546665"></a>

## FVirtualTextureSpace::~FVirtualTextureSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 106 · function

```
FVirtualTextureSpace::~FVirtualTextureSpace()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1546666"></a>

## FVirtualTextureSpace::AllocateVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 110 · function

```
uint32 FVirtualTextureSpace::AllocateVirtualTexture(FAllocatedVirtualTexture * VirtualTexture)
```

AST · строки 110–122

```
112 Объявляет — const uint32 vAddress = Allocator.Alloc(VirtualTexture);
115 Объявляет — const FUintPoint RequiredPageTableSize = GetRequiredPageTableAllocationSize();
116 Если (RequiredPageTableSize.X > CachedPageTableWidth || RequiredPageTableSize.Y > CachedPageTableHeight)
118   Записывает в bNeedToAllocatePageTable значение true
121 Возвращает vAddress
```

<a id="sym-1546667"></a>

## FVirtualTextureSpace::FreeVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 124 · function

```
void FVirtualTextureSpace::FreeVirtualTexture(FAllocatedVirtualTexture * VirtualTexture)
```

Передаёт управление Allocator.Free с аргументами VirtualTexture. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Allocator.Free(VirtualTexture)
```

<a id="sym-1546668"></a>

## FVirtualTextureSpace::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 129 · function

```
void FVirtualTextureSpace::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 129–137

```
131 Цикл — for (uint32 TextureIndex = 0u; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
133   Объявляет — FTextureEntry& TextureEntry = PageTable[TextureIndex];
134   Записывает в TextureEntry.TextureReferenceRHI значение RHICmdList.CreateTextureReference(GBlackUintTexture->TextureRHI)
136 Записывает в PageTableIndirection.TextureReferenceRHI значение RHICmdList.CreateTextureReference(GBlackUintTexture->TextureRHI)
```

<a id="sym-1546669"></a>

## FVirtualTextureSpace::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 139 · function

```
void FVirtualTextureSpace::ReleaseRHI()
```

AST · строки 139–150

```
141 Цикл — for (uint32 i = 0u; i < TextureCapacity; ++i)
143   Объявляет — FTextureEntry& TextureEntry = PageTable[i];
144   Вызывает TextureEntry.TextureReferenceRHI.SafeRelease()
145   Вызывает GRenderTargetPool.FreeUnusedResource(TextureEntry.RenderTarget)
148 Вызывает PageTableIndirection.TextureReferenceRHI.SafeRelease()
149 Вызывает GRenderTargetPool.FreeUnusedResource(PageTableIndirection.RenderTarget)
```

<a id="sym-1546670"></a>

## FVirtualTextureSpace::GetRequiredPageTableAllocationSize

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 152 · function

```
FUintPoint FVirtualTextureSpace::GetRequiredPageTableAllocationSize() const
```

AST · строки 152–164

```
156 Объявляет — const uint32 Width = FMath::Max( Description.bPrivateSpace ? Description.MaxSpaceSize : Allocator.GetAllocatedWidth(), VIRTUALTEXTURE_MIN_PAGETABLE_SIZE );
157 Объявляет — const uint32 Height = FMath::Max( Description.bPrivateSpace ? Description.MaxSpaceSize : Allocator.GetAllocatedHeight(), VIRTUALTEXTURE_MIN_PAGETABLE_SIZE) ;
159 Объявляет — const uint32 AlignValue = (Description.bPrivateSpace) ? VIRTUALTEXTURE_MIN_PAGETABLE_SIZE : FMath::RoundUpToPowerOfTwo( FMath::Clamp(GVTTexturePageTableSizeAlign, 1, GRHIGlobals.MaxTextureDimensions) );
161 Объявляет — const uint32 WidthAligned = Align(Width, AlignValue);
162 Объявляет — const uint32 HeightAligned = Align(Height, AlignValue);
163 Возвращает FUintPoint(WidthAligned, HeightAligned)
```

<a id="sym-1546671"></a>

## FVirtualTextureSpace::GetSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 166 · function

```
uint32 FVirtualTextureSpace::GetSizeInBytes() const
```

AST · строки 166–181

```
168 Объявляет — const FUintPoint RequiredPageTableSize = GetRequiredPageTableAllocationSize();
169 Объявляет — const uint32 NumPageTableLevels = FMath::FloorLog2(FMath::Max(RequiredPageTableSize.X, RequiredPageTableSize.Y)) + 1u;
171 Объявляет — uint32 TotalSize = 0u;
172 Цикл — for (uint32 TextureIndex = 0u; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
174   Объявляет — const SIZE_T TextureSize = CalcTextureSize(RequiredPageTableSize.X, RequiredPageTableSize.Y, TexturePixelFormat[TextureIndex], NumPageTableLevels);
175   Обновляет TotalSize операцией += с TextureSize
178 Обновляет TotalSize операцией += с CalculateImageBytes(Description.IndirectionTextureSize, Description.IndirectionTextureSize, 0, PF_R32_UINT)
180 Возвращает TotalSize
```

<a id="sym-1546672"></a>

## FVirtualTextureSpace::QueueUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 183 · function

```
void FVirtualTextureSpace::QueueUpdate(uint8 Layer,uint8 vLogSize,uint32 vAddress,uint8 vLevel,const FPhysicalTileLocation & pTileLocation)
```

AST · строки 183–192

```
185 Объявляет — FPageTableUpdate Update;
186 Записывает в Update.vAddress значение vAddress
187 Записывает в Update.pTileLocation значение pTileLocation
188 Записывает в Update.vLevel значение vLevel
189 Записывает в Update.vLogSize значение vLogSize
190 Вызывает Update.Check( Description.Dimensions )
191 Вызывает PageTableUpdates[Layer].Add( Update )
```

<a id="sym-1546673"></a>

## FPageTableUpdateVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 200 · prototype

```
FPageTableUpdateVS::SHADER_USE_PARAMETER_STRUCT(FPageTableUpdateVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546674"></a>

## TPageTableUpdateVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 213 · prototype

```
TPageTableUpdateVS::DECLARE_GLOBAL_SHADER(TPageTableUpdateVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546675"></a>

## TPageTableUpdateVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 215 · function

```
void TPageTableUpdateVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 215–219

```
217 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
218 Вызывает OutEnvironment.SetDefine(TEXT("USE_16BIT"), Use16Bits)
```

<a id="sym-1546676"></a>

## TPageTableUpdatePS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 225 · prototype

```
TPageTableUpdatePS::DECLARE_GLOBAL_SHADER(TPageTableUpdatePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546677"></a>

## TPageTableUpdatePS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 227 · function

```
void TPageTableUpdatePS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 227–231

```
229 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
230 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0u, TargetFormat)
```

<a id="sym-1546678"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 244 · function

```
FPageTableUpdateParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FPageTableUpdateVS::FParameters,VS)
```

Выполняет присваивание bForceEntireUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 244–251

```
250 Записывает в bForceEntireUpdate значение true
```

<a id="sym-1546679"></a>

## FVirtualTextureSpace::AllocateTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 253 · function

```
void FVirtualTextureSpace::AllocateTextures(FRDGBuilder & GraphBuilder)
```

AST · строки 253–323

```
255 Если (bNeedToAllocatePageTable)
257   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
259   Объявляет — const FUintPoint RequiredPageTableSize = GetRequiredPageTableAllocationSize();
260   Записывает в CachedPageTableWidth значение RequiredPageTableSize.X
261   Записывает в CachedPageTableHeight значение RequiredPageTableSize.Y
262   Записывает в CachedNumPageTableLevels значение FMath::FloorLog2(FMath::Max(CachedPageTableWidth, CachedPageTableHeight)) + 1u
264   Цикл — for (uint32 TextureIndex = 0u; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
267     Объявляет — FTextureEntry& TextureEntry = PageTable[TextureIndex];
268     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( FIntPoint(CachedPageTableWidth, CachedPageTableHeight), TexturePixelFormat[TextureIndex], FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource, CachedNumPageTableLevels);
275     Объявляет — FRDGTextureRef DstTexture = GraphBuilder.CreateTexture(Desc, TEXT("VirtualTexture_PageTable"));
277     Если (TextureEntry.RenderTarget)
279       Объявляет — FRDGTextureRef SrcTexture = GraphBuilder.RegisterExternalTexture(TextureEntry.RenderTarget);
280       Объявляет — const FRDGTextureDesc& SrcDesc = SrcTexture->Desc;
283       Объявляет — FRHICopyTextureInfo CopyInfo;
284       Записывает в CopyInfo.Size.X значение FMath::Min(Desc.Extent.X, SrcDesc.Extent.X)
285       Записывает в CopyInfo.Size.Y значение FMath::Min(Desc.Extent.Y, SrcDesc.Extent.Y)
286       Записывает в CopyInfo.Size.Z значение 1
287       Записывает в CopyInfo.NumMips значение FMath::Min(Desc.NumMips, SrcDesc.NumMips)
289       Вызывает GraphBuilder.UseInternalAccessMode(SrcTexture)
290       Вызывает AddCopyTexturePass(GraphBuilder, SrcTexture, DstTexture, CopyInfo)
293     Записывает в TextureEntry.RenderTarget значение GraphBuilder.ConvertToExternalTexture(DstTexture)
294     Вызывает GraphBuilder.UseExternalAccessMode(DstTexture, ERHIAccess::SRVMask, ERHIPipeline::All)
296     Вызывает GraphBuilder.RHICmdList.UpdateTextureReference(TextureEntry.TextureReferenceRHI, TextureEntry.RenderTarget->GetRHI())
299   Записывает в bNeedToAllocatePageTable значение false
302 Если (bNeedToAllocatePageTableIndirection)
304   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
306   Если (Description.IndirectionTextureSize > 0)
308     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D( FIntPoint(Description.IndirectionTextureSize, Description.IndirectionTextureSize), PF_R32_UINT, FClearValueBinding::None, TexCreate_UAV | TexCreate_ShaderResource);
314     Объявляет — FRDGTextureRef PageTableIndirectionTexture = GraphBuilder.CreateTexture(Desc, TEXT("VirtualTexture_PageTableAdaptiveIndirection"));
315     Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(PageTableIndirectionTexture), FUintVector4(ForceInitToZero))
316     Записывает в PageTableIndirection.RenderTarget значение GraphBuilder.ConvertToExternalTexture(PageTableIndirectionTexture)
317     Вызывает GraphBuilder.UseExternalAccessMode(PageTableIndirectionTexture, ERHIAccess::SRVMask, ERHIPipeline::All)
318     Вызывает GraphBuilder.RHICmdList.UpdateTextureReference(PageTableIndirection.TextureReferenceRHI, PageTableIndirection.RenderTarget->GetRHI())
321   Записывает в bNeedToAllocatePageTableIndirection значение false
```

<a id="sym-1546680"></a>

## FVirtualTextureSpace::BeginUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 326 · function

```
bool FVirtualTextureSpace::BeginUpdates(FVirtualTextureSystem * System,FRDGBuilder & GraphBuilder,FUpdateContext & OutContext)
```

AST · строки 326–435

```
328 Объявляет — static TArray<FPageTableUpdate> ExpandedUpdates[VIRTUALTEXTURE_SPACE_MAXLAYERS][16];
330 Если (bNeedToAllocatePageTable)
338   Возвращает false
341 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Description.NumPageTableLayers; ++LayerIndex)
343   Объявляет — FTexturePageMap& PageMap = PhysicalPageMap[LayerIndex];
344   Если (bForceEntireUpdate || CVarVTRefreshEntirePageTable.GetValueOnRenderThread())
346     Вызывает PageMap.RefreshEntirePageTable(System, ExpandedUpdates[LayerIndex])
348   Иначе
350     Перебор — for (const FPageTableUpdate& Update : PageTableUpdates[LayerIndex])
352       Если (CVarVTMaskedPageTableUpdates.GetValueOnRenderThread())
354         Вызывает PageMap.ExpandPageTableUpdateMasked(System, Update, ExpandedUpdates[LayerIndex])
356       Иначе
358         Вызывает PageMap.ExpandPageTableUpdatePainters(System, Update, ExpandedUpdates[LayerIndex])
362   Вызывает PageTableUpdates[LayerIndex].Reset()
364 Записывает в bForceEntireUpdate значение false
366 Объявляет — uint32 TotalNumUpdates = 0;
367 Объявляет — uint32 TextureUpdateMask = 0;
368 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Description.NumPageTableLayers; ++LayerIndex)
370   Объявляет — const uint32 TextureIndex = LayerIndex / LayersPerPageTableTexture;
371   Цикл — for (uint32 Mip = 0; Mip < CachedNumPageTableLevels; Mip++)
373     Объявляет — const int32 NumUpdates = ExpandedUpdates[LayerIndex][Mip].Num();
374     Обновляет TotalNumUpdates операцией += с NumUpdates
375     Обновляет TextureUpdateMask операцией |= с NumUpdates > 0 ? (1 << TextureIndex) : 0
379 Если (TotalNumUpdates == 0u)
381   Возвращает false
384 Объявляет — void* StagingMemory = GraphBuilder.Alloc(TotalNumUpdates * sizeof(FPageTableUpdate));
385 Объявляет — uint8* WritePtr = (uint8*)StagingMemory;
387 Цикл — for (uint32 TextureIndex = 0; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
389   Объявляет — const uint32 MinLayerIndex = TextureIndex * LayersPerPageTableTexture;
390   Объявляет — const uint32 MaxLayerIndex = FMath::Min(MinLayerIndex + LayersPerPageTableTexture, (uint32)Description.NumPageTableLayers);
392   Цикл — for (uint32 Mip = 0; Mip < CachedNumPageTableLevels; Mip++)
394     Цикл — for (uint32 LayerIndex = MinLayerIndex; LayerIndex < MaxLayerIndex; ++LayerIndex)
396       Объявляет — const uint32 NumUpdates = ExpandedUpdates[LayerIndex][Mip].Num();
397       Если (NumUpdates)
399         Объявляет — size_t UploadSize = NumUpdates * sizeof(FPageTableUpdate);
400         Вызывает FMemory::Memcpy(WritePtr, ExpandedUpdates[LayerIndex][Mip].GetData(), UploadSize)
401         Вызывает ExpandedUpdates[LayerIndex][Mip].Reset()
402         Обновляет WritePtr операцией += с UploadSize
404       Записывает в OutContext.NumUpdates[LayerIndex][Mip] значение NumUpdates
409 Объявляет — FRDGBufferRef UpdateBuffer = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FPageTableUpdate), TotalNumUpdates), TEXT("VirtualTexture_PageTableUpdateBuffer"));
410 Вызывает GraphBuilder.QueueBufferUpload(UpdateBuffer, StagingMemory, TotalNumUpdates * sizeof(FPageTableUpdate), ERDGInitialDataFlags::NoCopy)
412 Записывает в OutContext.UpdateBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(UpdateBuffer, PF_R16G16B16A16_UINT))
414 Объявляет — FRDGTextureAccessArray BatchBarrierTextures;
415 Цикл — for (uint32 TextureIndex = 0; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
417   Если ((TextureUpdateMask & (1 << TextureIndex)) != 0)
421     Объявляет — FTextureEntry& PageTableEntry = PageTable[TextureIndex];
422     Объявляет — FRDGTextureRef PageTableTexture = GraphBuilder.RegisterExternalTexture(PageTableEntry.RenderTarget, ERDGTextureFlags::ForceImmediateFirstBarrier);
423     Вызывает GraphBuilder.UseInternalAccessMode(PageTableTexture)
425     Записывает в OutContext.Textures[TextureIndex] значение PageTableTexture
426     Вызывает BatchBarrierTextures.Add(FRDGTextureAccess(PageTableTexture, ERHIAccess::RTV))
431 Вызывает AddBarrierPass(GraphBuilder, ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass | ERDGPassFlags::NeverMerge, BatchBarrierTextures)
433 Записывает в OutContext.Space значение this
434 Возвращает true
```

<a id="sym-1546681"></a>

## FVirtualTextureSpace::ApplyUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 437 · function

```
void FVirtualTextureSpace::ApplyUpdates(FRDGBuilder & GraphBuilder,FUpdateContext const & Context)
```

AST · строки 437–550

```
439 Объявляет — auto ShaderMap = GetGlobalShaderMap(GetFeatureLevel());
440 Объявляет — TShaderRef<FPageTableUpdateVS> VertexShader;
441 Если (Description.PageTableFormat == EVTPageTableFormat::UInt16)
443   Записывает в VertexShader значение ShaderMap->GetShader< TPageTableUpdateVS<true> >()
445 Иначе
447   Записывает в VertexShader значение ShaderMap->GetShader< TPageTableUpdateVS<false> >()
449 Вызывает check(VertexShader.IsValid())
451 Объявляет — uint32 FirstUpdate = 0;
455 Цикл — for (uint32 TextureIndex = 0; TextureIndex < GetNumPageTableTextures(); ++TextureIndex)
457   Объявляет — FRDGTextureRef PageTableTexture = Context.Textures[TextureIndex];
458   Если (PageTableTexture == nullptr)
460     Переходит к следующей итерации — continue;
463   Объявляет — TShaderRef<FGlobalShader> PixelShader;
464   Выбор ветви — switch (TexturePixelFormat[TextureIndex])
466     Ветка PF_R16_UINT
466       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R16_UINT> >()
466       Выходит из ближайшего цикла или switch — break;
467     Ветка PF_R16G16_UINT
467       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R16G16_UINT> >()
467       Выходит из ближайшего цикла или switch — break;
468     Ветка PF_R16G16B16A16_UINT
468       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R16G16B16A16_UINT> >()
468       Выходит из ближайшего цикла или switch — break;
469     Ветка PF_R32_UINT
469       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R32_UINT> >()
469       Выходит из ближайшего цикла или switch — break;
470     Ветка PF_R32G32_UINT
470       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R32G32_UINT> >()
470       Выходит из ближайшего цикла или switch — break;
471     Ветка PF_R32G32B32A32_UINT
471       Записывает в PixelShader значение ShaderMap->GetShader< TPageTableUpdatePS<PF_R32G32B32A32_UINT> >()
471       Выходит из ближайшего цикла или switch — break;
472     Ветка default
472       Вызывает checkNoEntry()
472       Выходит из ближайшего цикла или switch — break;
474   Вызывает check(PixelShader.IsValid())
476   Объявляет — const uint32 MinLayerIndex = TextureIndex * LayersPerPageTableTexture;
477   Объявляет — const uint32 MaxLayerIndex = FMath::Min(MinLayerIndex + LayersPerPageTableTexture, (uint32)Description.NumPageTableLayers);
479   Объявляет — uint32 MipWidth = CachedPageTableWidth;
480   Объявляет — uint32 MipHeight = CachedPageTableHeight;
482   Цикл — for (uint32 Mip = 0; Mip < CachedNumPageTableLevels; Mip++)
484     Цикл — for (uint32 LayerIndex = MinLayerIndex; LayerIndex < MaxLayerIndex; ++LayerIndex)
486       Объявляет — const uint32 NumUpdates = Context.NumUpdates[LayerIndex][Mip];
487       Если (NumUpdates == 0)
489         Переходит к следующей итерации — continue;
492       Объявляет — const uint32 LayerInTexture = LayerIndex - MinLayerIndex;
495       Объявляет — FRHIBlendState* BlendStateRHI = nullptr;
496       Выбор ветви — switch (LayerInTexture)
498         Ветка 0u
498           Записывает в BlendStateRHI значение TStaticBlendState<CW_RED>::GetRHI()
498           Выходит из ближайшего цикла или switch — break;
499         Ветка 1u
499           Записывает в BlendStateRHI значение TStaticBlendState<CW_GREEN>::GetRHI()
499           Выходит из ближайшего цикла или switch — break;
500         Ветка 2u
500           Записывает в BlendStateRHI значение TStaticBlendState<CW_BLUE>::GetRHI()
500           Выходит из ближайшего цикла или switch — break;
501         Ветка 3u
501           Записывает в BlendStateRHI значение TStaticBlendState<CW_ALPHA>::GetRHI()
501           Выходит из ближайшего цикла или switch — break;
502         Ветка default
502           Вызывает check(false)
502           Выходит из ближайшего цикла или switch — break;
505       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FPageTableUpdateParameters>();
506       Записывает в PassParameters->VS.UpdateBuffer значение Context.UpdateBufferSRV
507       Записывает в PassParameters->VS.PageTableSize значение FUintVector2(CachedPageTableWidth, CachedPageTableHeight)
508       Записывает в PassParameters->VS.FirstUpdate значение FirstUpdate
509       Записывает в PassParameters->VS.NumUpdates значение NumUpdates
510       Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(PageTableTexture, ERenderTargetLoadAction::ELoad, Mip)
512       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("PageTableUpdate (Id: %d, Tex %d, Mip: %d)", ID, TextureIndex, Mip), PassParameters, ERDGPassFlags::Raster, [PassParameters, VertexShader, PixelShader, BlendStateRHI, NumUpdates, MipWidth, MipHeight](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(0, 0, 0.0f, MipWidth, MipHeight, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = BlendStateRHI; GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS); // needs to be the same on shader side (faster on NVIDIA and AMD) uint32 QuadsPerInstance = 8; RHICmdList.SetStreamSource(0, NULL, 0); RHICmdList.DrawIndexedPrimitive(GQuadIndexBuffer.IndexBufferRHI, 0, 0, 32, 0, 2 * QuadsPerInstance, FMath::DivideAndRoundUp(NumUpdates, QuadsPerInstance)); })
543       Обновляет FirstUpdate операцией += с NumUpdates
546     Записывает в MipWidth значение FMath::Max(MipWidth / 2u, 1u)
547     Записывает в MipHeight значение FMath::Max(MipHeight / 2u, 1u)
```

<a id="sym-1546682"></a>

## FVirtualTextureSpace::ApplyUpdates::__anon28b281d60102

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 517 · function

```
FVirtualTextureSpace::ApplyUpdates::__anon28b281d60102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 517–541

```
516 Захват лямбды — [PassParameters, VertexShader, PixelShader, BlendStateRHI, NumUpdates, MipWidth, MipHeight]
518 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, MipWidth, MipHeight, 1.0f)
520 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
521 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
523 Записывает в GraphicsPSOInit.BlendState значение BlendStateRHI
524 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
525 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
526 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
528 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
529 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
530 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
532 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
534 Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), PassParameters->VS)
537 Объявляет — uint32 QuadsPerInstance = 8;
539 Вызывает RHICmdList.SetStreamSource(0, NULL, 0)
540 Вызывает RHICmdList.DrawIndexedPrimitive(GQuadIndexBuffer.IndexBufferRHI, 0, 0, 32, 0, 2 * QuadsPerInstance, FMath::DivideAndRoundUp(NumUpdates, QuadsPerInstance))
```

<a id="sym-1546683"></a>

## FVirtualTextureSpace::EndUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 552 · function

```
void FVirtualTextureSpace::EndUpdates(FRDGBuilder & GraphBuilder,FUpdateContext const & Context,FRDGExternalAccessQueue & ExternalAccessQueue)
```

AST · строки 552–576

```
556 Объявляет — FRDGTextureAccessArray BatchBarrierTextures;
557 Перебор — for (FRDGTextureRef Texture : Context.Textures)
559   Если (Texture != nullptr)
561     Вызывает BatchBarrierTextures.Add(FRDGTextureAccess(Texture, ERHIAccess::RTV))
564 Вызывает AddBarrierPass(GraphBuilder, ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass | ERDGPassFlags::NeverMerge, BatchBarrierTextures)
567 Цикл — for (uint32 TextureIndex = 0; TextureIndex < TextureCapacity; ++TextureIndex)
569   Если (FRDGTextureRef Texture = Context.Textures[TextureIndex])
571     Объявляет — FTextureEntry& PageTableEntry = PageTable[TextureIndex];
572     Записывает в PageTableEntry.RenderTarget значение GraphBuilder.ConvertToExternalTexture(Texture)
573     Вызывает ExternalAccessQueue.Add(Texture, ERHIAccess::SRVMask, ERHIPipeline::All)
```

<a id="sym-1546684"></a>

## FVirtualTextureSpace::DumpToConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 578 · function

```
void FVirtualTextureSpace::DumpToConsole(bool verbose)
```

AST · строки 578–582

```
580 Вызывает UE_LOGF(LogConsoleResponse, Display, "-= Space ID %i =-", ID)
581 Вызывает Allocator.DumpToConsole(verbose)
```

<a id="sym-1546685"></a>

## FVirtualTextureSpace::SaveAllocatorDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.cpp, строка 585 · function

```
void FVirtualTextureSpace::SaveAllocatorDebugImage() const
```

AST · строки 585–589

```
587 Объявляет — const FString ImageName = FString::Printf(TEXT("Space%dAllocator.png"), ID);
588 Вызывает Allocator.SaveDebugImage(*ImageName)
```

<a id="sym-1546686"></a>

## operator ==

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 29 · function

```
bool operator ==(const FVTSpaceDescription & Lhs,const FVTSpaceDescription & Rhs)
```

AST · строки 29–40

```
31 Возвращает Lhs.Dimensions == Rhs.Dimensions && Lhs.TileSize == Rhs.TileSize && Lhs.TileBorderSize == Rhs.TileBorderSize && Lhs.NumPageTableLayers == Rhs.NumPageTableLayers && Lhs.PageTableFormat == Rhs.PageTableFormat && Lhs.bPrivateSpace == Rhs.bPrivateSpace && Lhs.bContinuousUpdate == Rhs.bContinuousUpdate && Lhs.MaxSpaceSize == Rhs.MaxSpaceSize && Lhs.IndirectionTextureSize == Rhs.IndirectionTextureSize
```

<a id="sym-1546687"></a>

## operator !=

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 41 · function

```
bool operator !=(const FVTSpaceDescription & Lhs,const FVTSpaceDescription & Rhs)
```

AST · строки 41–44

```
43 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1546688"></a>

## FVirtualTextureSpace::FVirtualTextureSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 53 · prototype

```
FVirtualTextureSpace::FVirtualTextureSpace(FVirtualTextureSystem * InSystem,uint8 InID,const FVTSpaceDescription & InDesc,uint32 InSizeNeeded)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546664)

<a id="sym-1546689"></a>

## FVirtualTextureSpace::~FVirtualTextureSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 54 · prototype

```
FVirtualTextureSpace::~FVirtualTextureSpace()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546665)

<a id="sym-1546690"></a>

## FVirtualTextureSpace::GetDescription

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 56 · function

```
const FVTSpaceDescription & FVirtualTextureSpace::GetDescription() const
```

Границы Ctags · строки 56–56

```
56 Возвращает Description
```

<a id="sym-1546691"></a>

## FVirtualTextureSpace::GetPageTableWidth

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 57 · function

```
uint32 FVirtualTextureSpace::GetPageTableWidth() const
```

AST · строки 57–57

```
57 Возвращает CachedPageTableWidth
```

<a id="sym-1546692"></a>

## FVirtualTextureSpace::GetPageTableHeight

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 58 · function

```
uint32 FVirtualTextureSpace::GetPageTableHeight() const
```

AST · строки 58–58

```
58 Возвращает CachedPageTableHeight
```

<a id="sym-1546693"></a>

## FVirtualTextureSpace::GetDimensions

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 59 · function

```
uint8 FVirtualTextureSpace::GetDimensions() const
```

AST · строки 59–59

```
59 Возвращает Description.Dimensions
```

<a id="sym-1546694"></a>

## FVirtualTextureSpace::GetPageTableFormat

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 60 · function

```
EVTPageTableFormat FVirtualTextureSpace::GetPageTableFormat() const
```

AST · строки 60–60

```
60 Возвращает Description.PageTableFormat
```

<a id="sym-1546695"></a>

## FVirtualTextureSpace::GetNumPageTableLayers

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 61 · function

```
uint32 FVirtualTextureSpace::GetNumPageTableLayers() const
```

AST · строки 61–61

```
61 Возвращает Description.NumPageTableLayers
```

<a id="sym-1546696"></a>

## FVirtualTextureSpace::GetNumPageTableTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 62 · function

```
uint32 FVirtualTextureSpace::GetNumPageTableTextures() const
```

AST · строки 62–62

```
62 Возвращает (Description.NumPageTableLayers + LayersPerPageTableTexture - 1u) / LayersPerPageTableTexture
```

<a id="sym-1546697"></a>

## FVirtualTextureSpace::GetID

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 63 · function

```
uint8 FVirtualTextureSpace::GetID() const
```

AST · строки 63–63

```
63 Возвращает ID
```

<a id="sym-1546698"></a>

## FVirtualTextureSpace::GetNumPageTableLevels

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 65 · function

```
uint32 FVirtualTextureSpace::GetNumPageTableLevels() const
```

AST · строки 65–65

```
65 Возвращает CachedNumPageTableLevels
```

<a id="sym-1546699"></a>

## FVirtualTextureSpace::GetAllocator

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 66 · function

```
FVirtualTextureAllocator & FVirtualTextureSpace::GetAllocator()
```

Границы Ctags · строки 66–66

```
66 Возвращает Allocator
```

<a id="sym-1546700"></a>

## FVirtualTextureSpace::GetAllocator

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 67 · function

```
const FVirtualTextureAllocator & FVirtualTextureSpace::GetAllocator() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Allocator
```

<a id="sym-1546701"></a>

## FVirtualTextureSpace::GetPageMapForPageTableLayer

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 68 · function

```
FTexturePageMap & FVirtualTextureSpace::GetPageMapForPageTableLayer(uint32 PageTableLayerIndex)
```

Границы Ctags · строки 68–68

```
68 Вызывает check(PageTableLayerIndex < Description.NumPageTableLayers)
68 Возвращает PhysicalPageMap[PageTableLayerIndex]
```

<a id="sym-1546702"></a>

## FVirtualTextureSpace::GetPageMapForPageTableLayer

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 69 · function

```
const FTexturePageMap & FVirtualTextureSpace::GetPageMapForPageTableLayer(uint32 PageTableLayerIndex) const
```

Границы Ctags · строки 69–69

```
69 Вызывает check(PageTableLayerIndex < Description.NumPageTableLayers)
69 Возвращает PhysicalPageMap[PageTableLayerIndex]
```

<a id="sym-1546703"></a>

## FVirtualTextureSpace::InitRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 72 · prototype

```
void FVirtualTextureSpace::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546668)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1546704"></a>

## FVirtualTextureSpace::ReleaseRHI

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 73 · prototype

```
void FVirtualTextureSpace::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546669)

<a id="sym-1546705"></a>

## FVirtualTextureSpace::AddRef

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 75 · function

```
uint32 FVirtualTextureSpace::AddRef()
```

AST · строки 75–75

```
75 Возвращает ++NumRefs
```

<a id="sym-1546706"></a>

## FVirtualTextureSpace::Release

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 76 · function

```
uint32 FVirtualTextureSpace::Release()
```

AST · строки 76–76

```
76 Вызывает check(NumRefs > 0u)
76 Возвращает --NumRefs
```

<a id="sym-1546707"></a>

## FVirtualTextureSpace::GetRefCount

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 77 · function

```
uint32 FVirtualTextureSpace::GetRefCount() const
```

AST · строки 77–77

```
77 Возвращает NumRefs
```

<a id="sym-1546708"></a>

## FVirtualTextureSpace::SetReleasedFrame

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 79 · function

```
void FVirtualTextureSpace::SetReleasedFrame(uint32 InReleasedFrame)
```

Выполняет присваивание ReleasedFrame из InReleasedFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ReleasedFrame значение InReleasedFrame
```

<a id="sym-1546709"></a>

## FVirtualTextureSpace::GetReleasedFrame

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 80 · function

```
uint32 FVirtualTextureSpace::GetReleasedFrame() const
```

AST · строки 80–80

```
80 Возвращает ReleasedFrame
```

<a id="sym-1546710"></a>

## FVirtualTextureSpace::GetSizeInBytes

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 82 · prototype

```
uint32 FVirtualTextureSpace::GetSizeInBytes() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546671)

<a id="sym-1546711"></a>

## FVirtualTextureSpace::AllocateVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 84 · prototype

```
uint32 FVirtualTextureSpace::AllocateVirtualTexture(FAllocatedVirtualTexture * VirtualTexture)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546666)

<a id="sym-1546712"></a>

## FVirtualTextureSpace::FreeVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 86 · prototype

```
void FVirtualTextureSpace::FreeVirtualTexture(FAllocatedVirtualTexture * VirtualTexture)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546667)

<a id="sym-1546713"></a>

## FVirtualTextureSpace::GetPageTableTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 88 · function

```
FRHITextureReference * FVirtualTextureSpace::GetPageTableTexture(uint32 PageTableIndex) const
```

AST · строки 88–92

```
90 Вызывает check(PageTableIndex < GetNumPageTableTextures())
91 Возвращает PageTable[PageTableIndex].TextureReferenceRHI.GetReference()
```

<a id="sym-1546714"></a>

## FVirtualTextureSpace::GetPageTableIndirectionTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 94 · function

```
FRHITextureReference * FVirtualTextureSpace::GetPageTableIndirectionTexture() const
```

Возвращает результат PageTableIndirection.TextureReferenceRHI.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает PageTableIndirection.TextureReferenceRHI.GetReference()
```

<a id="sym-1546715"></a>

## FVirtualTextureSpace::GetPageTableIndirectionRenderTarget

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 99 · function

```
TRefCountPtr<IPooledRenderTarget> FVirtualTextureSpace::GetPageTableIndirectionRenderTarget() const
```

AST · строки 99–102

```
101 Возвращает PageTableIndirection.RenderTarget
```

<a id="sym-1546716"></a>

## FVirtualTextureSpace::QueueUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 104 · prototype

```
void FVirtualTextureSpace::QueueUpdate(uint8 Layer,uint8 vLogSize,uint32 vAddress,uint8 vLevel,const FPhysicalTileLocation & pTileLocation)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546672)

<a id="sym-1546717"></a>

## FVirtualTextureSpace::AllocateTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 105 · prototype

```
void FVirtualTextureSpace::AllocateTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546679)

<a id="sym-1546718"></a>

## FVirtualTextureSpace::QueueUpdateEntirePageTable

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 106 · prototype

```
void FVirtualTextureSpace::QueueUpdateEntirePageTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1546719"></a>

## FVirtualTextureSpace::BeginUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 117 · prototype

```
bool FVirtualTextureSpace::BeginUpdates(FVirtualTextureSystem * System,FRDGBuilder & GraphBuilder,FUpdateContext & OutContext)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546680)

<a id="sym-1546720"></a>

## FVirtualTextureSpace::ApplyUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 118 · prototype

```
void FVirtualTextureSpace::ApplyUpdates(FRDGBuilder & GraphBuilder,FUpdateContext const & Context)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546681)

<a id="sym-1546721"></a>

## FVirtualTextureSpace::EndUpdates

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 119 · prototype

```
void FVirtualTextureSpace::EndUpdates(FRDGBuilder & GraphBuilder,FUpdateContext const & Context,FRDGExternalAccessQueue & ExternalAccessQueue)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546683)

<a id="sym-1546722"></a>

## FVirtualTextureSpace::DumpToConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 121 · prototype

```
void FVirtualTextureSpace::DumpToConsole(bool verbose)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546684)

<a id="sym-1546723"></a>

## FVirtualTextureSpace::SaveAllocatorDebugImage

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 124 · prototype

```
void FVirtualTextureSpace::SaveAllocatorDebugImage() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546685)

<a id="sym-1546724"></a>

## FVirtualTextureSpace::GetRequiredPageTableAllocationSize

Source/Runtime/Renderer/Private/VT/VirtualTextureSpace.h, строка 128 · prototype

```
FUintPoint FVirtualTextureSpace::GetRequiredPageTableAllocationSize() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546670)

<a id="sym-1546725"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 76 · prototype

```
DECLARE_GPU_STAT(VirtualTexture)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1546726"></a>

## DECLARE_GPU_STAT

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 77 · prototype

```
DECLARE_GPU_STAT(VirtualTextureAllocate)
```

[Одноимённые определения макроса](macros.md#macro-318)

Употребления имени в той же области · [строка 786](symbols-1531.md#sym-1530585) · [строка 877](symbols-1531.md#sym-1530586) · [строка 946](symbols-1531.md#sym-1530588) · [строка 837](symbols-1531.md#sym-1530938)

<a id="sym-1546727"></a>

## ShouldSyncProduceLockedTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 173 · function

```
bool ShouldSyncProduceLockedTiles()
```

AST · строки 173–187

```
175 Ветка препроцессора — #if WITH_EDITOR
176   Если (GIsEditor)
179     Возвращает true
186 Возвращает CVarVTSyncProduceLockedTiles.GetValueOnRenderThread() != 0
```

<a id="sym-1546728"></a>

## GetMinSubmitAsyncEarlyOutTime

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 189 · function

```
float GetMinSubmitAsyncEarlyOutTime()
```

AST · строки 189–198

```
191 Ветка препроцессора — #if WITH_EDITOR
192   Если (GIsEditor)
194     Возвращает 0.0f
197 Возвращает FMath::Max(0.0f, CVarVTAsyncPageRequestTaskEarlyOut.GetValueOnRenderThread()) * 0.001f
```

<a id="sym-1546729"></a>

## FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 203 · function

```
FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings()
```

AST · строки 203–219

```
205 Записывает в bEnableFeedback значение CVarVTEnableFeedback.GetValueOnRenderThread() != 0
206 Записывает в bEnableFeedbackProduce значение CVarVTEnableFeedbackProduce.GetValueOnRenderThread() != 0
207 Записывает в bEnablePlayback значение CVarVTEnablePlayback.GetValueOnRenderThread() != 0
208 Записывает в bForceContinuousUpdate значение CVarVTForceContinuousUpdate.GetValueOnRenderThread() != 0
209 Записывает в bSyncProduceAllTiles значение false
210 Записывает в bSyncProduceLockedTiles значение ShouldSyncProduceLockedTiles()
211 Записывает в bEnableAsyncTasks значение CVarVTAsyncPageRequestTask.GetValueOnRenderThread() != 0
212 Записывает в MaxRVTPageUploads значение VirtualTextureScalability::GetMaxUploadsPerFrame()
213 Записывает в MaxSVTPageUploads значение VirtualTextureScalability::GetMaxUploadsPerFrameForStreamingVT()
214 Записывает в MaxPagesProduced значение VirtualTextureScalability::GetMaxPagesProducedPerFrame()
215 Записывает в MaxContinuousUpdates значение VirtualTextureScalability::GetMaxContinuousUpdatesPerFrame()
216 Записывает в MaxGatherTime значение VirtualTextureScalability::GetMaxGatherTimePerFrame()
217 Записывает в MaxSubmitTime значение VirtualTextureScalability::GetMaxSubmitTimePerFrame()
218 Записывает в MinSubmitAsyncEarlyOutTime значение GetMinSubmitAsyncEarlyOutTime()
```

<a id="sym-1546730"></a>

## FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 221 · function

```
FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings(FViewFamilyInfo const & InViewFamily)
```

AST · строки 221–229

```
222 Инициализирует — : FVirtualTextureUpdateSettings()
224 Если (InViewFamily.bOverrideVirtualTextureThrottle)
226   Вызывает EnableThrottling(false)
228 Записывает в PlaybackViewSize значение InViewFamily.SceneTexturesConfig.Extent
```

<a id="sym-1546731"></a>

## EncodePage

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 231 · function

```
uint32 EncodePage(uint32 ID,uint32 vLevel,uint32 vTileX,uint32 vTileY)
```

AST · строки 231–242

```
233 Объявляет — const uint32 vLevelOffset = vLevel + UE::HLSL::VirtualTextureFeedbackBias;
236 Объявляет — uint32 Page;
237 Записывает в Page значение vTileX << 0
238 Обновляет Page операцией |= с vTileY << 12
239 Обновляет Page операцией |= с vLevelOffset << 24
240 Обновляет Page операцией |= с ID << 28
241 Возвращает Page
```

<a id="sym-1546732"></a>

## FVirtualTextureSystem::Initialize

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 273 · function

```
void FVirtualTextureSystem::Initialize()
```

AST · строки 273–279

```
275 Если (!GVirtualTextureSystem)
277   Записывает в GVirtualTextureSystem значение new FVirtualTextureSystem()
```

<a id="sym-1546733"></a>

## FVirtualTextureSystem::Shutdown

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 281 · function

```
void FVirtualTextureSystem::Shutdown()
```

AST · строки 281–288

```
283 Если (GVirtualTextureSystem)
285   Операция — delete GVirtualTextureSystem
286   Записывает в GVirtualTextureSystem значение nullptr
```

<a id="sym-1546734"></a>

## FVirtualTextureSystem::Get

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 290 · function

```
FVirtualTextureSystem & FVirtualTextureSystem::Get()
```

Границы Ctags · строки 290–294

```
292 Вызывает check(GVirtualTextureSystem)
293 Возвращает *GVirtualTextureSystem
```

<a id="sym-1546735"></a>

## FVirtualTextureSystem::FVirtualTextureSystem

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 296 · function

```
FVirtualTextureSystem::FVirtualTextureSystem()
```

AST · строки 296–317

```
297 Инициализирует — : Frame(1024u) // Need to start on a high enough value that we'll be able to allocate pages , bFlushCaches(false) , FlushCachesCommand(TEXT("r.VT.Flush"), TEXT("Flush all the physical caches in the VT system."), FConsoleCommandDelegate::CreateRaw(this, &FVirtualTextureSystem::FlushCachesFromConsole)) , DumpCommand(TEXT("r.VT.Dump"), TEXT("Dump a whole lot of info on the VT system state."), FConsoleCommandDelegate::CreateRaw(this, &FVirtualTextureSystem::DumpFromConsole)) , ListPhysicalPools(TEXT("r.VT.ListPhysicalPools"), TEXT("Dump a whole lot of info on the VT system state."), FConsoleCommandDelegate::CreateRaw(this, &FVirtualTextureSystem::ListPhysicalPoolsFromConsole)) , DumpPoolUsageCommand(TEXT("r.VT.DumpPoolUsage"), TEXT("Dump detailed info about VT pool usage."), FConsoleCommandDelegate::CreateRaw(this, &FVirtualTextureSystem::DumpPoolUsageFromConsole)) #if WITH_EDITOR , SaveAllocatorImages(TEXT("r.VT.SaveAllocatorImages"), TEXT("Save images showing allocator usage."), FConsoleCommandDelegate::CreateRaw(this, &FVirtualTextureSystem::SaveAllocatorImagesFromConsole)) , PageRequestRecordHandle(~0ull)
313 Ветка препроцессора — #if !UE_BUILD_SHIPPING
314   Записывает в OnScreenMessageDelegateHandle значение FRendererOnScreenNotification::Get().AddLambda([this](FCoreDelegates::FSeverityMessageMap& OutMessages) { GetOnScreenMessages(OutMessages); })
315   Записывает в DrawResidencyHudDelegateHandle значение UDebugDrawService::Register(TEXT("VirtualTextureResidency"), FDebugDrawDelegate::CreateRaw(this, &FVirtualTextureSystem::DrawResidencyHud))
```

<a id="sym-1546736"></a>

## FVirtualTextureSystem::FVirtualTextureSystem::__anon14f8770f0102

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 314 · function

```
FVirtualTextureSystem::FVirtualTextureSystem::__anon14f8770f0102(FCoreDelegates::FSeverityMessageMap& OutMessages)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [this]
314 Вызывает GetOnScreenMessages(OutMessages)
```

<a id="sym-1546737"></a>

## FVirtualTextureSystem::~FVirtualTextureSystem

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 319 · function

```
FVirtualTextureSystem::~FVirtualTextureSystem()
```

AST · строки 319–350

```
321 Ветка препроцессора — #if !UE_BUILD_SHIPPING
322   Вызывает FRendererOnScreenNotification::Get().Remove(OnScreenMessageDelegateHandle)
323   Вызывает UDebugDrawService::Unregister(DrawResidencyHudDelegateHandle)
326 Вызывает DestroyPendingVirtualTextures(true)
328 Вызывает check(AllocatedVTs.Num() == 0)
329 Вызывает check(PersistentVTMap.Num() == 0)
331 Цикл — for (int32 SpaceID = 0; SpaceID < Spaces.Num(); ++SpaceID)
333   Объявляет — FVirtualTextureSpace* Space = Spaces[SpaceID].Get();
334   Если (Space)
336     Вызывает check(Space->GetRefCount() == 0u)
337     Вызывает DEC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, Space->GetSizeInBytes())
338     Вызывает BeginReleaseResource(Space)
341 Цикл — for(int32 i = 0; i < PhysicalSpaces.Num(); ++i)
343   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[i];
344   Если (PhysicalSpace)
346     Вызывает check(PhysicalSpace->GetRefCount() == 0u)
347     Вызывает BeginReleaseResource(PhysicalSpace)
```

<a id="sym-1546738"></a>

## FVirtualTextureSystem::FlushCachesFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 352 · function

```
void FVirtualTextureSystem::FlushCachesFromConsole()
```

Передаёт управление FlushCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает FlushCache()
```

<a id="sym-1546739"></a>

## FVirtualTextureSystem::FlushCache

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 357 · function

```
void FVirtualTextureSystem::FlushCache()
```

Выполняет присваивание bFlushCaches из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–361

```
360 Записывает в bFlushCaches значение true
```

<a id="sym-1546740"></a>

## FVirtualTextureSystem::FlushCache

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 363 · function

```
void FVirtualTextureSystem::FlushCache(FVirtualTextureProducerHandle const & ProducerHandle,int32 SpaceID,FIntRect const & TextureRegion,uint32 MaxLevelToEvict,uint32 MaxAgeToKeepMapped,EVTInvalidatePriority InvalidatePriority)
```

AST · строки 363–420

```
365 Вызывает check(!bUpdating)
366 Объявляет — UE::TScopeLock Lock(Mutex);
368 Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushCache)
369 Вызывает INC_DWORD_STAT_BY(STAT_NumFlushCache, 1)
371 Объявляет — FVirtualTextureProducer const* Producer = Producers.FindProducer(ProducerHandle);
372 Если (Producer != nullptr)
374   Объявляет — FVTProducerDescription const& ProducerDescription = Producer->GetDescription();
376   Объявляет — TArray<FVirtualTexturePhysicalSpace*> PhysicalSpacesForProducer;
377   Цикл — for (uint32 i = 0; i < Producer->GetNumPhysicalGroups(); ++i)
379     Вызывает PhysicalSpacesForProducer.AddUnique(Producer->GetPhysicalSpaceForPhysicalGroup(i))
382   Вызывает check(TransientCollectedTilesToProduce.Num() == 0)
384   Объявляет — const uint32 MinFrameToKeepMapped = Frame > MaxAgeToKeepMapped ? Frame - MaxAgeToKeepMapped : 0;
387   Объявляет — TArray<FAdaptiveVirtualTexture::FProducerInfo> ProducerInfos;
388   Если (FAdaptiveVirtualTexture* AdaptiveVT = GetAdaptiveVirtualTexture(SpaceID))
390     Вызывает AdaptiveVT->GetProducers(TextureRegion, MaxLevelToEvict, ProducerInfos)
393   Цикл — for (int32 i = 0; i < PhysicalSpacesForProducer.Num(); ++i)
395     Объявляет — FTexturePagePool& Pool = PhysicalSpacesForProducer[i]->GetPagePool();
397     Если (ProducerInfos.Num())
400       Перебор — for (FAdaptiveVirtualTexture::FProducerInfo& Info : ProducerInfos)
402         Вызывает Pool.EvictPages(this, Info.ProducerHandle, ProducerDescription, Info.RemappedTextureRegion, Info.RemappedMaxLevel, MinFrameToKeepMapped, InvalidatePriority, TransientCollectedTilesToProduce)
405     Иначе
408       Вызывает Pool.EvictPages(this, ProducerHandle, ProducerDescription, TextureRegion, MaxLevelToEvict, MinFrameToKeepMapped, InvalidatePriority, TransientCollectedTilesToProduce)
412   Перебор — for (const FVirtualTextureLocalTileRequest& TileRequest : TransientCollectedTilesToProduce)
414     Вызывает AddOrMergeTileRequest(TileRequest, MappedTilesToProduce)
418   Вызывает TransientCollectedTilesToProduce.Reset()
```

<a id="sym-1546741"></a>

## FVirtualTextureSystem::DumpFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 422 · function

```
void FVirtualTextureSystem::DumpFromConsole()
```

AST · строки 422–433

```
424 Объявляет — bool verbose = false;
425 Цикл — for (int ID = 0; ID < Spaces.Num(); ID++)
427   Объявляет — FVirtualTextureSpace* Space = Spaces[ID].Get();
428   Если (Space)
430     Вызывает Space->DumpToConsole(verbose)
```

<a id="sym-1546742"></a>

## FVirtualTextureSystem::ListPhysicalPoolsFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 435 · function

```
void FVirtualTextureSystem::ListPhysicalPoolsFromConsole()
```

AST · строки 435–511

```
437 Объявляет — uint64 TotalPhysicalMemory = 0u;
438 Объявляет — uint64 TotalLockedMemory = 0u;
439 Цикл — for(int32 i = 0; i < PhysicalSpaces.Num(); ++i)
441   Если (PhysicalSpaces[i] && PhysicalSpaces[i]->IsInitialized())
443     Объявляет — const FVirtualTexturePhysicalSpace& PhysicalSpace = *PhysicalSpaces[i];
444     Объявляет — const FVTPhysicalSpaceDescription& Desc = PhysicalSpace.GetDescription();
445     Объявляет — const FTexturePagePool& PagePool = PhysicalSpace.GetPagePool();
446     Объявляет — const uint32 TotalSizeInBytes = PhysicalSpace.GetSizeInBytes();
447     Объявляет — const uint32 NumTiles = PhysicalSpace.GetNumTiles();
449     Вызывает UE_LOGF(LogVirtualTexturing, Display, "PhysicalPool: [%i] %ls (%ix%i):", i, *PhysicalSpace.GetFormatString(), Desc.TileSize, Desc.TileSize)
451     Объявляет — const uint32 AllocatedTiles = PagePool.GetNumAllocatedPages();
452     Объявляет — const uint32 AllocatedMemoryInBytes = AllocatedTiles * (TotalSizeInBytes / NumTiles);
453     Объявляет — const float AllocatedMemory = (float)AllocatedMemoryInBytes / 1024.0f / 1024.0f;
455     Объявляет — const uint32 LockedTiles = PagePool.GetNumLockedPages();
456     Объявляет — const uint32 LockedMemoryInBytes = LockedTiles * (TotalSizeInBytes / NumTiles);
457     Объявляет — const float LockedMemory = (float)LockedMemoryInBytes / 1024.0f / 1024.0f;
459     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  SizeInMegabyte= %f", (float)TotalSizeInBytes / 1024.0f / 1024.0f)
460     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Dimensions= %ix%i", PhysicalSpace.GetTextureSize(), PhysicalSpace.GetTextureSize())
461     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Tiles= %i", NumTiles)
462     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Tiles Allocated= %i (%fMB)", AllocatedTiles, AllocatedMemory)
463     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Tiles Locked= %i (%fMB)", LockedTiles, LockedMemory)
464     Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Tiles Mapped= %i", PagePool.GetNumMappedPages())
466     Обновляет TotalPhysicalMemory операцией += с TotalSizeInBytes
467     Обновляет TotalLockedMemory операцией += с LockedMemoryInBytes
471 Объявляет — uint64 TotalPageTableMemory = 0u;
472 Цикл — for (int32 ID = 0; ID < Spaces.Num(); ID++)
474   Объявляет — const FVirtualTextureSpace* Space = Spaces[ID].Get();
475   Если (Space == nullptr)
477     Переходит к следующей итерации — continue;
480   Объявляет — const FVTSpaceDescription& Desc = Space->GetDescription();
481   Объявляет — const FVirtualTextureAllocator& Allocator = Space->GetAllocator();
482   Объявляет — const uint32 PageTableWidth = Space->GetPageTableWidth();
483   Объявляет — const uint32 PageTableHeight = Space->GetPageTableHeight();
484   Объявляет — const uint32 TotalSizeInBytes = Space->GetSizeInBytes();
485   Объявляет — const uint32 NumAllocatedPages = Allocator.GetNumAllocatedPages();
486   Объявляет — const uint32 NumTotalPages = PageTableWidth * PageTableHeight;
487   Объявляет — const double AllocatedRatio = (double)NumAllocatedPages / NumTotalPages;
489   Объявляет — const uint32 PhysicalTileSize = Desc.TileSize + Desc.TileBorderSize * 2u;
490   Объявляет — const TCHAR* FormatName = nullptr;
491   Выбор ветви — switch (Desc.PageTableFormat)
493     Ветка EVTPageTableFormat::UInt16
493       Записывает в FormatName значение TEXT("UInt16")
493       Выходит из ближайшего цикла или switch — break;
494     Ветка EVTPageTableFormat::UInt32
494       Записывает в FormatName значение TEXT("UInt32")
494       Выходит из ближайшего цикла или switch — break;
495     Ветка default
495       Вызывает checkNoEntry()
495       Выходит из ближайшего цикла или switch — break;
498   Вызывает UE_LOGF(LogVirtualTexturing, Display, "Pool: [%i] %ls (%ix%i) x %i:", ID, FormatName, PhysicalTileSize, PhysicalTileSize, Desc.NumPageTableLayers)
499   Вызывает UE_LOGF(LogVirtualTexturing, Display, "  PageTableSize= %ix%i", PageTableWidth, PageTableHeight)
500   Вызывает UE_LOGF(LogVirtualTexturing, Display, "  Allocations= %i, %i%% (%fMB)", Allocator.GetNumAllocations(), (int)(AllocatedRatio * 100.0), (float)(AllocatedRatio * TotalSizeInBytes / 1024.0 / 1024.0))
505   Обновляет TotalPageTableMemory операцией += с TotalSizeInBytes
508 Вызывает UE_LOGF(LogVirtualTexturing, Display, "TotalPageTableMemory: %fMB", (double)TotalPageTableMemory / 1024.0 / 1024.0)
509 Вызывает UE_LOGF(LogVirtualTexturing, Display, "TotalPhysicalMemory: %fMB", (double)TotalPhysicalMemory / 1024.0 / 1024.0)
510 Вызывает UE_LOGF(LogVirtualTexturing, Display, "TotalLockedMemory: %fMB", (double)TotalLockedMemory / 1024.0 / 1024.0)
```

<a id="sym-1546743"></a>

## FVirtualTextureSystem::DumpPoolUsageFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 513 · function

```
void FVirtualTextureSystem::DumpPoolUsageFromConsole()
```

AST · строки 513–555

```
515 Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
517   Если (PhysicalSpaces[i])
519     Объявляет — const FVirtualTexturePhysicalSpace& PhysicalSpace = *PhysicalSpaces[i];
520     Объявляет — const FVTPhysicalSpaceDescription& Desc = PhysicalSpace.GetDescription();
521     Объявляет — const FTexturePagePool& PagePool = PhysicalSpace.GetPagePool();
523     Вызывает UE_LOGF(LogVirtualTexturing, Display, "PhysicalPool: [%i] %ls (%ix%i):", i, *PhysicalSpace.GetFormatString(), Desc.TileSize, Desc.TileSize)
525     Объявляет — TMap<uint32, FUintVector2> ProducerCountMap;
526     Вызывает PagePool.CollectProducerCounts(ProducerCountMap)
528     Объявляет — TSet<TPair<uint32, FUintVector2>> SortedProducerCounts;
529     Перебор — for (TPair<uint32, FUintVector2> ProducerCount : ProducerCountMap)
534       Если (ProducerCount.Value.X > 1 || GPixelFormats[PhysicalSpace.GetFormat(0)].BlockSizeX == 1)
536         Вызывает SortedProducerCounts.Add(ProducerCount)
539     Вызывает SortedProducerCounts.Sort([](TPair<uint32, FUintVector2> const& LHS, TPair<uint32, FUintVector2> const& RHS) { return LHS.Value.X > RHS.Value.X; })
541     Перебор — for (TPair<uint32, FUintVector2> ProducerCount : SortedProducerCounts)
543       Объявляет — const uint32 PackedProducerHandle = ProducerCount.Key;
544       Объявляет — const uint32 Count = ProducerCount.Value.X;
545       Объявляет — const uint32 LockedCount = ProducerCount.Value.Y;
547       Объявляет — FVirtualTextureProducer* Producer = Producers.FindProducer(FVirtualTextureProducerHandle(PackedProducerHandle));
548       Если (Producer != nullptr)
550         Вызывает UE_LOGF(LogVirtualTexturing, Display, "   %ls %d (%d)", *Producer->GetName().ToString(), Count, LockedCount)
```

<a id="sym-1546744"></a>

## FVirtualTextureSystem::DumpPoolUsageFromConsole::__anon14f8770f0202

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 539 · function

```
FVirtualTextureSystem::DumpPoolUsageFromConsole::__anon14f8770f0202(TPair<uint32, FUintVector2> const& LHS, TPair<uint32, FUintVector2> const& RHS)
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — []
539 Возвращает LHS.Value.X > RHS.Value.X
```

<a id="sym-1546745"></a>

## FVirtualTextureSystem::SaveAllocatorImagesFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 558 · function

```
void FVirtualTextureSystem::SaveAllocatorImagesFromConsole()
```

AST · строки 558–568

```
560 Цикл — for (int32 ID = 0; ID < Spaces.Num(); ID++)
562   Объявляет — const FVirtualTextureSpace* Space = Spaces[ID].Get();
563   Если (Space)
565     Вызывает Space->SaveAllocatorDebugImage()
```

<a id="sym-1546746"></a>

## FVirtualTextureSystem::AllocateVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 571 · function

```
IAllocatedVirtualTexture * FVirtualTextureSystem::AllocateVirtualTexture(FRHICommandListBase & RHICmdList,const FAllocatedVTDescription & Desc)
```

AST · строки 571–662

```
573 Вызывает check(Desc.NumTextureLayers <= VIRTUALTEXTURE_SPACE_MAXLAYERS)
575 Объявляет — UE::TScopeLock Lock(Mutex);
579 Объявляет — FAllocatedVirtualTexture*& AllocatedVT = AllocatedVTs.FindOrAdd(Desc);
580 Если (AllocatedVT)
582   Объявляет — const int32 PrevNumRefs = AllocatedVT->NumRefs++;
583   Вызывает check(PrevNumRefs >= 0)
584   Если (PrevNumRefs == 0)
587     Вызывает verify(PendingDeleteAllocatedVTs.RemoveSwap(AllocatedVT, EAllowShrinking::No) == 1)
590   Возвращает AllocatedVT
593 Объявляет — uint32 BlockWidthInTiles = 0u;
594 Объявляет — uint32 BlockHeightInTiles = 0u;
595 Объявляет — uint32 WidthInBlocks = 0u;
596 Объявляет — uint32 HeightInBlocks = 0u;
597 Объявляет — uint32 DepthInTiles = 0u;
598 Объявляет — FVirtualTextureProducer* ProducerForLayer[VIRTUALTEXTURE_SPACE_MAXLAYERS] = { nullptr };
599 Объявляет — bool bAnyLayerProducerWantsPersistentHighestMip = false;
600 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Desc.NumTextureLayers; ++LayerIndex)
602   Объявляет — FVirtualTextureProducer* Producer = Producers.FindProducer(Desc.ProducerHandle[LayerIndex]);
603   Записывает в ProducerForLayer[LayerIndex] значение Producer
604   Если (Producer)
606     Объявляет — const FVTProducerDescription& ProducerDesc = Producer->GetDescription();
607     Записывает в BlockWidthInTiles значение FMath::Max(BlockWidthInTiles, ProducerDesc.BlockWidthInTiles)
608     Записывает в BlockHeightInTiles значение FMath::Max(BlockHeightInTiles, ProducerDesc.BlockHeightInTiles)
609     Записывает в WidthInBlocks значение FMath::Max<uint32>(WidthInBlocks, ProducerDesc.WidthInBlocks)
610     Записывает в HeightInBlocks значение FMath::Max<uint32>(HeightInBlocks, ProducerDesc.HeightInBlocks)
611     Записывает в DepthInTiles значение FMath::Max(DepthInTiles, ProducerDesc.DepthInTiles)
613     Объявляет — uint32 ProducerLayerIndex = Desc.ProducerLayerIndex[LayerIndex];
614     Объявляет — uint32 ProducerPhysicalGroup = Producer->GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex);
615     Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = Producer->GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroup);
616     Обновляет bAnyLayerProducerWantsPersistentHighestMip операцией |= с Producer->GetDescription().bPersistentHighestMip
620 Вызывает check(BlockWidthInTiles > 0u)
621 Вызывает check(BlockHeightInTiles > 0u)
622 Вызывает check(DepthInTiles > 0u)
623 Вызывает check(WidthInBlocks > 0u)
624 Вызывает check(HeightInBlocks > 0u)
627 Объявляет — uint32 NumPhysicalGroups = 0;
628 Если (Desc.bShareDuplicateLayers)
630   Объявляет — TArray<FVirtualTextureProducer*> UniqueProducers;
631   Цикл — for (uint32 LayerIndex = 0u; LayerIndex < Desc.NumTextureLayers; ++LayerIndex)
633     Если (ProducerForLayer[LayerIndex] != nullptr)
635       Вызывает UniqueProducers.AddUnique(ProducerForLayer[LayerIndex])
638   Цикл — for (int32 ProducerIndex = 0u; ProducerIndex < UniqueProducers.Num(); ++ProducerIndex)
640     Обновляет NumPhysicalGroups операцией += с UniqueProducers[ProducerIndex]->GetNumPhysicalGroups()
643 Иначе
645   Записывает в NumPhysicalGroups значение Desc.NumTextureLayers
648 Записывает в AllocatedVT значение new FAllocatedVirtualTexture(RHICmdList, this, Frame, Desc, ProducerForLayer, BlockWidthInTiles, BlockHeightInTiles, WidthInBlocks, HeightInBlocks, DepthInTiles)
649 Записывает в AllocatedVT->NumRefs значение 1
650 Если (bAnyLayerProducerWantsPersistentHighestMip)
652   Вызывает AllocatedVTsToMap.Add(AllocatedVT)
653   Записывает в AllocatedVT->bIsWaitingToMap значение true
659 Вызывает PersistentVTMap.Add(TPair<uint32, IAllocatedVirtualTexture*>(AllocatedVT->GetPersistentHash(), AllocatedVT))
661 Возвращает AllocatedVT
```

<a id="sym-1546747"></a>

## FVirtualTextureSystem::DestroyVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 664 · function

```
void FVirtualTextureSystem::DestroyVirtualTexture(IAllocatedVirtualTexture * AllocatedVT)
```

AST · строки 664–674

```
666 Объявляет — UE::TScopeLock Lock(Mutex);
667 Объявляет — const int32 NewNumRefs = --AllocatedVT->NumRefs;
668 Вызывает check(NewNumRefs >= 0)
669 Если (NewNumRefs == 0)
671   Записывает в AllocatedVT->FrameDeleted значение Frame
672   Вызывает PendingDeleteAllocatedVTs.Add(AllocatedVT)
```

<a id="sym-1546748"></a>

## FVirtualTextureSystem::DestroyPendingVirtualTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 676 · function

```
void FVirtualTextureSystem::DestroyPendingVirtualTextures(bool bForceDestroyAll)
```

AST · строки 676–733

```
678 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::DestroyPendingVirtualTextures)
680 Объявляет — TArray<IAllocatedVirtualTexture*> AllocatedVTsToDelete;
682 Если (bForceDestroyAll)
684   Записывает в AllocatedVTsToDelete значение MoveTemp(PendingDeleteAllocatedVTs)
685   Вызывает PendingDeleteAllocatedVTs.Reset()
687 Иначе
689   Объявляет — const int32 MaxDeleteBudget = VirtualTextureScalability::GetMaxAllocatedVTReleasedPerFrame();
690   Объявляет — const uint32 CurrentFrame = Frame;
691   Объявляет — int32 Index = 0;
692   Цикл с условием — while (Index < PendingDeleteAllocatedVTs.Num())
694     Объявляет — IAllocatedVirtualTexture* AllocatedVT = PendingDeleteAllocatedVTs[Index];
695     Объявляет — const FAllocatedVTDescription& Desc = AllocatedVT->GetDescription();
696     Вызывает check(AllocatedVT->NumRefs == 0)
699     Объявляет — const bool bForceDelete = Desc.bPrivateSpace;
701     Объявляет — const bool bCanDeleteForAge = CurrentFrame >= AllocatedVT->FrameDeleted + 60u;
703     Объявляет — const bool bCanDeleteForBudget = MaxDeleteBudget <= 0 || AllocatedVTsToDelete.Num() < MaxDeleteBudget;
704     Если (bForceDelete || (bCanDeleteForAge && bCanDeleteForBudget))
706       Вызывает AllocatedVTsToDelete.Add(AllocatedVT)
707       Вызывает PendingDeleteAllocatedVTs.RemoveAtSwap(Index, EAllowShrinking::No)
709     Иначе
711       Операция — Index++
717 Перебор — for (IAllocatedVirtualTexture* AllocatedVT : AllocatedVTsToDelete)
720   Вызывает verify(AllocatedVTsToMap.Remove(AllocatedVT) <= 1)
721   Вызывает verify(AllocatedVTs.Remove(AllocatedVT->GetDescription()) == 1)
724   Объявляет — IAllocatedVirtualTexture** Found = PersistentVTMap.Find(AllocatedVT->GetPersistentHash());
725   Если (Found != nullptr && *Found == AllocatedVT)
727     Вызывает PersistentVTMap.Remove(AllocatedVT->GetPersistentHash())
730   Вызывает AllocatedVT->Destroy(this)
731   Операция — delete AllocatedVT
```

<a id="sym-1546749"></a>

## FVirtualTextureSystem::AllocateAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 735 · function

```
IAdaptiveVirtualTexture * FVirtualTextureSystem::AllocateAdaptiveVirtualTexture(FRHICommandListBase & RHICmdList,const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

AST · строки 735–745

```
737 Вызывает check(!bUpdating)
738 Объявляет — UE::TScopeLock Lock(Mutex);
739 Объявляет — FAdaptiveVirtualTexture* AdaptiveVT = new FAdaptiveVirtualTexture(AdaptiveVTDesc, AllocatedVTDesc);
740 Вызывает AdaptiveVT->Init(RHICmdList, this)
741 Вызывает check(AdaptiveVTs.IsValidIndex(AdaptiveVT->GetSpaceID()))
742 Вызывает check(AdaptiveVTs[AdaptiveVT->GetSpaceID()] == nullptr)
743 Записывает в AdaptiveVTs[AdaptiveVT->GetSpaceID()] значение AdaptiveVT
744 Возвращает AdaptiveVT
```

<a id="sym-1546750"></a>

## FVirtualTextureSystem::DestroyAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 747 · function

```
void FVirtualTextureSystem::DestroyAdaptiveVirtualTexture(IAdaptiveVirtualTexture * AdaptiveVT)
```

AST · строки 747–755

```
749 Вызывает check(!bUpdating)
750 Объявляет — UE::TScopeLock Lock(Mutex);
751 Вызывает check(AdaptiveVTs.IsValidIndex(AdaptiveVT->GetSpaceID()))
752 Вызывает check(AdaptiveVTs[AdaptiveVT->GetSpaceID()] == AdaptiveVT)
753 Записывает в AdaptiveVTs[AdaptiveVT->GetSpaceID()] значение nullptr
754 Вызывает AdaptiveVT->Destroy(this)
```

<a id="sym-1546751"></a>

## FVirtualTextureSystem::RegisterProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 757 · function

```
FVirtualTextureProducerHandle FVirtualTextureSystem::RegisterProducer(FRHICommandListBase & RHICmdList,const FVTProducerDescription & InDesc,IVirtualTexture * InProducer)
```

AST · строки 757–762

```
759 Вызывает check(!bUpdating)
760 Объявляет — UE::TScopeLock Lock(Mutex);
761 Возвращает Producers.RegisterProducer(RHICmdList, this, InDesc, InProducer)
```

<a id="sym-1546752"></a>

## FVirtualTextureSystem::ReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 764 · function

```
void FVirtualTextureSystem::ReleaseProducer(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 764–769

```
766 Вызывает check(!bUpdating)
767 Объявляет — UE::TScopeLock Lock(Mutex);
768 Вызывает Producers.ReleaseProducer(this, Handle)
```

<a id="sym-1546753"></a>

## FVirtualTextureSystem::TryReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 771 · function

```
bool FVirtualTextureSystem::TryReleaseProducer(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 771–776

```
773 Вызывает check(!bUpdating)
774 Объявляет — UE::TScopeLock Lock(Mutex);
775 Возвращает Producers.TryReleaseProducer(this, Handle)
```

<a id="sym-1546754"></a>

## FVirtualTextureSystem::AddProducerDestroyedCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 778 · function

```
void FVirtualTextureSystem::AddProducerDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

AST · строки 778–783

```
780 Вызывает check(!bUpdating)
781 Объявляет — UE::TScopeLock Lock(Mutex);
782 Вызывает Producers.AddDestroyedCallback(Handle, Function, Baton)
```

<a id="sym-1546755"></a>

## FVirtualTextureSystem::RemoveAllProducerDestroyedCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 785 · function

```
uint32 FVirtualTextureSystem::RemoveAllProducerDestroyedCallbacks(const void * Baton)
```

AST · строки 785–790

```
787 Вызывает check(!bUpdating)
788 Объявляет — UE::TScopeLock Lock(Mutex);
789 Возвращает Producers.RemoveAllCallbacks(Baton)
```

<a id="sym-1546756"></a>

## FVirtualTextureSystem::FindProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 792 · function

```
FVirtualTextureProducer * FVirtualTextureSystem::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

Возвращает результат Producers.FindProducer с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает Producers.FindProducer(Handle)
```

<a id="sym-1546757"></a>

## FVirtualTextureSystem::AcquireSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 797 · function

```
FVirtualTextureSpace * FVirtualTextureSystem::AcquireSpace(FRHICommandListBase & RHICmdList,const FVTSpaceDescription & InDesc,uint8 InForceSpaceID,FAllocatedVirtualTexture * AllocatedVT)
```

AST · строки 797–917

```
799 Вызывает check(!bUpdating)
800 Вызывает LLM_SCOPE(ELLMTag::VirtualTextureSystem)
802 Объявляет — uint32 NumFailedAllocations = 0;
805 Если (!InDesc.bPrivateSpace || InForceSpaceID != 0xff)
807   Цикл — for (int32 SpaceIndex = 0; SpaceIndex < Spaces.Num(); ++SpaceIndex)
809     Если (SpaceIndex == InForceSpaceID || InForceSpaceID == 0xff)
811       Объявляет — FVirtualTextureSpace* Space = Spaces[SpaceIndex].Get();
812       Если (Space != nullptr && Space->GetDescription() == InDesc)
814         Объявляет — const int32 PagetableMemory = Space->GetSizeInBytes();
815         Объявляет — const uint32 vAddress = Space->AllocateVirtualTexture(AllocatedVT);
816         Если (vAddress != ~0u)
818           Объявляет — const int32 NewPagetableMemory = Space->GetSizeInBytes();
819           Вызывает INC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, NewPagetableMemory - PagetableMemory)
821           Вызывает AllocatedVT->AssignVirtualAddress(vAddress)
822           Вызывает Space->AddRef()
823           Возвращает Space
825         Иначе
827           Операция — ++NumFailedAllocations
834 Если (InForceSpaceID != 0xff)
841   Вызывает UE_LOGF(LogVirtualTexturing, Warning, "Failed to allocate in requested Virtual Texture Space %d. Expect to see visual corruption.", InForceSpaceID)
845 Объявляет — int32 FreeSpaceIndex = INDEX_NONE;
849 Объявляет — const int32 TryCount = NumAllocatedSpaces >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES ? 2 : 1;
851 Цикл — for (int32 TryIndex = 0; FreeSpaceIndex == INDEX_NONE && TryIndex < TryCount; ++TryIndex)
853   Если (TryIndex == 1)
858     Вызывает DestroyPendingVirtualTextures(true)
862   Цикл — for (int32 SpaceIndex = 0; FreeSpaceIndex == INDEX_NONE && SpaceIndex < Spaces.Num(); ++SpaceIndex)
864     Если (!Spaces[SpaceIndex].IsValid())
866       Записывает в FreeSpaceIndex значение SpaceIndex
872   Цикл — for (int32 SpaceIndex = 0; FreeSpaceIndex == INDEX_NONE && SpaceIndex < Spaces.Num(); ++SpaceIndex)
874     Объявляет — FVirtualTextureSpace* Space = Spaces[SpaceIndex].Get();
875     Если (Space != nullptr && Space->GetRefCount() == 0)
877       Вызывает DEC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, Space->GetSizeInBytes())
878       Вызывает Space->ReleaseResource()
879       Операция — NumAllocatedSpaces--
881       Записывает в FreeSpaceIndex значение SpaceIndex
887 Если (FreeSpaceIndex == INDEX_NONE)
890   Записывает в FreeSpaceIndex значение Spaces.AddDefaulted()
892   Вызывает AdaptiveVTs.Add(nullptr)
893   Вызывает check (Spaces.Num() == AdaptiveVTs.Num())
896 Если (FreeSpaceIndex >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES)
900   Вызывает UE_LOGF(LogVirtualTexturing, Warning, "Allocating a Virtual Texture space with ID %d. Feedback will not work for this space. A dump of the current pool state follows.", FreeSpaceIndex)
901   Вызывает ListPhysicalPoolsFromConsole()
904 Объявляет — const uint32 InitialPageTableSize = InDesc.bPrivateSpace ? InDesc.MaxSpaceSize : FMath::Max(AllocatedVT->GetWidthInTiles(), AllocatedVT->GetHeightInTiles());
905 Объявляет — FVirtualTextureSpace* Space = new FVirtualTextureSpace(this, FreeSpaceIndex, InDesc, InitialPageTableSize);
906 Вызывает Spaces[FreeSpaceIndex].Reset(Space)
908 Операция — NumAllocatedSpaces++
909 Вызывает INC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, Space->GetSizeInBytes())
910 Вызывает Space->InitResource(RHICmdList)
912 Объявляет — const uint32 vAddress = Space->AllocateVirtualTexture(AllocatedVT);
913 Вызывает AllocatedVT->AssignVirtualAddress(vAddress)
915 Вызывает Space->AddRef()
916 Возвращает Space
```

<a id="sym-1546758"></a>

## FVirtualTextureSystem::ReleaseSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 919 · function

```
void FVirtualTextureSystem::ReleaseSpace(FVirtualTextureSpace * Space)
```

AST · строки 919–942

```
921 Вызывает check(!bUpdating)
922 Объявляет — const uint32 NumRefs = Space->Release();
923 Если (NumRefs == 0u)
927   Объявляет — const int32 ReleaseFrames = CVarVTSpaceReleaseFrames.GetValueOnRenderThread();
929   Если (Space->GetDescription().bPrivateSpace || ReleaseFrames == 0)
932     Вызывает DEC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, Space->GetSizeInBytes())
933     Вызывает Space->ReleaseResource()
934     Вызывает Spaces[Space->GetID()].Reset()
935     Операция — NumAllocatedSpaces--
937   Иначе
939     Вызывает Space->SetReleasedFrame(Frame)
```

<a id="sym-1546759"></a>

## GetPhysicalSpaceExtraDescription

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 945 · function

```
void GetPhysicalSpaceExtraDescription(FVTPhysicalSpaceDescription const & InDesc,FVTPhysicalSpaceDescriptionExt & OutDescExt)
```

AST · строки 945–1013

```
948 Объявляет — FVirtualTextureSpacePoolConfig Config;
949 Вызывает VirtualTexturePool::FindPoolConfig(InDesc.Format, InDesc.NumLayers, InDesc.TileSize, Config)
950 Объявляет — int32 SizeInMegabyte = Config.SizeInMegabyte;
953 Объявляет — const float Scale = Config.bAllowSizeScale ? VirtualTexturePool::GetPoolSizeScale() : 1.f;
954 Записывает в SizeInMegabyte значение (int32)(Scale * (float)SizeInMegabyte)
955 Если (Scale < 1.f && Config.MinScaledSizeInMegabyte > 0)
957   Записывает в SizeInMegabyte значение FMath::Max(SizeInMegabyte, Config.MinScaledSizeInMegabyte)
959 Если (Scale > 1.f && Config.MaxScaledSizeInMegabyte > 0)
961   Записывает в SizeInMegabyte значение FMath::Min(SizeInMegabyte, Config.MaxScaledSizeInMegabyte)
963 Объявляет — const int32 PoolSizeInBytes = SizeInMegabyte * 1024u * 1024u;
966 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InDesc.Format[0]];
967 Вызывает check(InDesc.TileSize % FormatInfo.BlockSizeX == 0)
968 Вызывает check(InDesc.TileSize % FormatInfo.BlockSizeY == 0)
969 Объявляет — SIZE_T TileSizeBytes = 0;
970 Цикл — for (int32 Layer = 0; Layer < InDesc.NumLayers; ++Layer)
972   Обновляет TileSizeBytes операцией += с CalculateImageBytes(InDesc.TileSize, InDesc.TileSize, 0, InDesc.Format[Layer])
977 Объявляет — int32 TileWidthHeight = 0;
978 Объявляет — int32 PoolCount = 1;
979 Цикл с условием — while (1)
981   Объявляет — const uint32 NumTiles = FMath::Max((uint32)(PoolSizeInBytes / (PoolCount * TileSizeBytes)), 1u);
983   Записывает в TileWidthHeight значение FMath::FloorToInt(FMath::Sqrt((float)NumTiles))
986   Объявляет — const int32 SplitPhysicalPoolSize = VirtualTexturePool::GetSplitPhysicalPoolSize();
987   Если (!InDesc.bCanSplit || SplitPhysicalPoolSize <= 0 || TileWidthHeight <= SplitPhysicalPoolSize)
989     Выходит из ближайшего цикла или switch — break;
992   Операция — PoolCount++
996 Если (TileWidthHeight * InDesc.TileSize > GetMax2DTextureDimension())
1000   Записывает в TileWidthHeight значение FMath::DivideAndRoundDown(GetMax2DTextureDimension(), InDesc.TileSize)
1005 Объявляет — const int32 MaxTiles = 1 << 15;
1006 Объявляет — const int32 MaxTilesSqrt = 181;
1007 Записывает в TileWidthHeight значение FMath::Min(TileWidthHeight, MaxTilesSqrt)
1009 Записывает в OutDescExt.TileWidthHeight значение TileWidthHeight
1010 Записывает в OutDescExt.PoolCount значение PoolCount
1011 Записывает в OutDescExt.bEnableResidencyMipMapBias значение Config.bEnableResidencyMipMapBias
1012 Записывает в OutDescExt.ResidencyMipMapBiasGroup значение FMath::Clamp(Config.ResidencyMipMapBiasGroup, 0, 3)
```

<a id="sym-1546760"></a>

## GetPhysicalSpaceExtraDescription_Cached

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1016 · function

```
void GetPhysicalSpaceExtraDescription_Cached(FVTPhysicalSpaceDescription const & InDesc,FVTPhysicalSpaceDescriptionExt & OutDescExt)
```

AST · строки 1016–1039

```
1018 Объявляет — static TMap<FVTPhysicalSpaceDescription, FVTPhysicalSpaceDescriptionExt> Map;
1021 Объявляет — uint32 PhysicalPoolSettingsHash = VirtualTexturePool::GetConfigHash();
1022 Объявляет — static uint32 LastPhysicalPoolSettingsHash = PhysicalPoolSettingsHash;
1023 Если (LastPhysicalPoolSettingsHash != PhysicalPoolSettingsHash)
1025   Записывает в LastPhysicalPoolSettingsHash значение PhysicalPoolSettingsHash
1026   Вызывает Map.Reset()
1029 Объявляет — FVTPhysicalSpaceDescriptionExt* InitDescriptionPtr = Map.Find(InDesc);
1030 Если (InitDescriptionPtr == nullptr)
1032   Вызывает GetPhysicalSpaceExtraDescription(InDesc, OutDescExt)
1033   Вызывает Map.Add(InDesc, OutDescExt)
1035 Иначе
1037   Записывает в OutDescExt значение *InitDescriptionPtr
```

<a id="sym-1546761"></a>

## FVirtualTextureSystem::AcquirePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1041 · function

```
FVirtualTexturePhysicalSpace * FVirtualTextureSystem::AcquirePhysicalSpace(FRHICommandListBase & RHICmdList,const FVTPhysicalSpaceDescription & InDesc)
```

AST · строки 1041–1090

```
1043 Вызывает LLM_SCOPE(ELLMTag::VirtualTextureSystem)
1046 Объявляет — FVTPhysicalSpaceDescriptionExt DescExt;
1047 Вызывает GetPhysicalSpaceExtraDescription_Cached(InDesc, DescExt)
1051 Объявляет — TArray<int32, TInlineAllocator<8>> Matching;
1052 Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
1054   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[i];
1055   Если (PhysicalSpace && PhysicalSpace->GetDescription() == InDesc && PhysicalSpace->GetDescriptionExt() == DescExt)
1057     Вызывает Matching.Add(i)
1061 Если (DescExt.PoolCount <= Matching.Num())
1064   Объявляет — int32 RandomIndex = FMath::RandHelper(Matching.Num());
1065   Возвращает PhysicalSpaces[Matching[RandomIndex]]
1069 Объявляет — uint32 ID = PhysicalSpaces.Num();
1070 Вызывает check(ID <= 0x0fff)
1072 Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
1074   Если (!PhysicalSpaces[i])
1076     Записывает в ID значение i
1077     Выходит из ближайшего цикла или switch — break;
1081 Если (ID == PhysicalSpaces.Num())
1083   Вызывает PhysicalSpaces.AddZeroed()
1086 Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = new FVirtualTexturePhysicalSpace(ID, InDesc, DescExt);
1087 Записывает в PhysicalSpaces[ID] значение PhysicalSpace
1089 Возвращает PhysicalSpace
```

<a id="sym-1546762"></a>

## FVirtualTextureSystem::ReleasePendingSpaces

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1092 · function

```
void FVirtualTextureSystem::ReleasePendingSpaces(bool bForceReleaseAll)
```

AST · строки 1092–1126

```
1094 Цикл — for (int32 Id = 0; Id < PhysicalSpaces.Num(); ++Id)
1097   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[Id];
1098   Если (PhysicalSpace != nullptr && PhysicalSpace->GetRefCount() == 0u)
1100     Объявляет — const FTexturePagePool& PagePool = PhysicalSpace->GetPagePool();
1101     Вызывает check(PagePool.GetNumMappedPages() == 0u)
1102     Вызывает check(PagePool.GetNumLockedPages() == 0u)
1104     Вызывает PhysicalSpace->ReleaseResource()
1105     Операция — delete PhysicalSpace
1106     Записывает в PhysicalSpaces[Id] значение nullptr
1110 Цикл — for (int32 Id = 0; Id < Spaces.Num(); ++Id)
1113   Объявляет — FVirtualTextureSpace* Space = Spaces[Id].Get();
1114   Если (Space != nullptr && Space->GetRefCount() == 0u)
1116     Объявляет — const int32 ReleaseFrames = CVarVTSpaceReleaseFrames.GetValueOnRenderThread();
1117     Если (bForceReleaseAll || (ReleaseFrames >= 0 && Space->GetReleasedFrame() + ReleaseFrames <= Frame))
1119       Вызывает DEC_MEMORY_STAT_BY(STAT_TotalPagetableMemory, Spaces[Id]->GetSizeInBytes())
1120       Вызывает Space->ReleaseResource()
1121       Вызывает Spaces[Id].Reset()
1122       Операция — NumAllocatedSpaces--
```

<a id="sym-1546763"></a>

## FVirtualTextureSystem::LockTile

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1128 · function

```
void FVirtualTextureSystem::LockTile(const FVirtualTextureLocalTile & Tile)
```

AST · строки 1128–1137

```
1130 Вызывает check(!bUpdating)
1132 Если (TileLocks.Lock(Tile))
1134   Вызывает checkSlow(!TilesToLock.Contains(Tile))
1135   Вызывает TilesToLock.Add(Tile)
```

<a id="sym-1546764"></a>

## UnlockTileInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1139 · function

```
void UnlockTileInternal(const FVirtualTextureProducerHandle & ProducerHandle,const FVirtualTextureProducer * Producer,const FVirtualTextureLocalTile & Tile,uint32 Frame)
```

AST · строки 1139–1151

```
1141 Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < Producer->GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
1143   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = Producer->GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex);
1144   Объявляет — FTexturePagePool& PagePool = PhysicalSpace->GetPagePool();
1145   Объявляет — const uint32 pAddress = PagePool.FindPageAddress(ProducerHandle, ProducerPhysicalGroupIndex, Tile.Local_vAddress, Tile.Local_vLevel);
1146   Если (pAddress != ~0u)
1148     Вызывает PagePool.Unlock(Frame, pAddress)
```

<a id="sym-1546765"></a>

## FVirtualTextureSystem::UnlockTile

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1153 · function

```
void FVirtualTextureSystem::UnlockTile(const FVirtualTextureLocalTile & Tile,const FVirtualTextureProducer * Producer)
```

AST · строки 1153–1168

```
1155 Вызывает check(!bUpdating)
1157 Если (TileLocks.Unlock(Tile))
1160   Объявляет — const int32 NumTilesRemoved = TilesToLock.Remove(Tile);
1161   Вызывает check(NumTilesRemoved <= 1)
1163   Если (NumTilesRemoved == 0)
1165     Вызывает UnlockTileInternal(Tile.GetProducerHandle(), Producer, Tile, Frame)
```

<a id="sym-1546766"></a>

## FVirtualTextureSystem::ForceUnlockAllTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1170 · function

```
void FVirtualTextureSystem::ForceUnlockAllTiles(const FVirtualTextureProducerHandle & ProducerHandle,const FVirtualTextureProducer * Producer)
```

AST · строки 1170–1186

```
1172 Вызывает check(!bUpdating)
1174 Объявляет — TArray<FVirtualTextureLocalTile> TilesToUnlock;
1175 Вызывает TileLocks.ForceUnlockAll(ProducerHandle, TilesToUnlock)
1177 Перебор — for (const FVirtualTextureLocalTile& Tile : TilesToUnlock)
1179   Объявляет — const int32 NumTilesRemoved = TilesToLock.Remove(Tile);
1180   Вызывает check(NumTilesRemoved <= 1)
1181   Если (NumTilesRemoved == 0)
1183     Вызывает UnlockTileInternal(ProducerHandle, Producer, Tile, Frame)
```

<a id="sym-1546767"></a>

## ComputeMipLevel

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1188 · function

```
float ComputeMipLevel(const IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize)
```

AST · строки 1188–1197

```
1190 Объявляет — const uint32 TextureWidth = AllocatedVT->GetWidthInPixels();
1191 Объявляет — const uint32 TextureHeight = AllocatedVT->GetHeightInPixels();
1192 Объявляет — const FVector2D dfdx(TextureWidth / InScreenSpaceSize.X, 0.0f);
1193 Объявляет — const FVector2D dfdy(0.0f, TextureHeight / InScreenSpaceSize.Y);
1194 Объявляет — const float ppx = FVector2D::DotProduct(dfdx, dfdx);
1195 Объявляет — const float ppy = FVector2D::DotProduct(dfdy, dfdy);
1196 Возвращает 0.5f * FMath::Log2(FMath::Max(ppx, ppy))
```

<a id="sym-1546768"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1199 · function

```
void FVirtualTextureSystem::RequestTiles(const FVector2D & InScreenSpaceSize,int32 InMipLevel)
```

AST · строки 1199–1208

```
1201 Вызывает check(!bUpdating)
1202 Объявляет — UE::TScopeLock Lock(Mutex);
1204 Перебор — for (const auto& Pair : AllocatedVTs)
1206   Вызывает RequestTilesInternal(Pair.Value, InScreenSpaceSize, InMipLevel)
```

<a id="sym-1546769"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1210 · function

```
void FVirtualTextureSystem::RequestTiles(const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InScreenSpaceSize,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1210–1222

```
1212 Вызывает check(!bUpdating)
1213 Объявляет — UE::TScopeLock Lock(Mutex);
1215 Перебор — for (IAllocatedVirtualTexture* AllocatedVT : InMaterialRenderProxy->UniformExpressionCache[InFeatureLevel].AllocatedVTs)
1217   Если (AllocatedVT != nullptr)
1219     Вызывает RequestTilesInternal(AllocatedVT, InScreenSpaceSize, INDEX_NONE)
```

<a id="sym-1546770"></a>

## FVirtualTextureSystem::RequestTilesInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1224 · function

```
void FVirtualTextureSystem::RequestTilesInternal(const IAllocatedVirtualTexture * InAllocatedVT,const FVector2D & InScreenSpaceSize,int32 InMipLevel)
```

AST · строки 1224–1243

```
1226 Если (InMipLevel < 0)
1228   Объявляет — const uint32 vMaxLevel = InAllocatedVT->GetMaxLevel();
1229   Объявляет — const float vLevel = ComputeMipLevel(InAllocatedVT, InScreenSpaceSize);
1230   Объявляет — const int32 vMipLevelDown = FMath::Clamp((int32)FMath::FloorToInt(vLevel), 0, (int32)vMaxLevel);
1232   Вызывает RequestTilesInternal(InAllocatedVT, vMipLevelDown)
1233   Если (vMipLevelDown + 1u <= vMaxLevel)
1236     Вызывает RequestTilesInternal(InAllocatedVT, vMipLevelDown + 1u)
1239 Иначе
1241   Вызывает RequestTilesInternal(InAllocatedVT, InMipLevel)
```

<a id="sym-1546771"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1245 · function

```
void FVirtualTextureSystem::RequestTiles(IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel)
```

AST · строки 1245–1283

```
1247 Объявляет — UE::TScopeLock Lock(Mutex);
1248 Если (InMipLevel >= 0)
1250   Если (FAdaptiveVirtualTexture* AdaptiveVT = GetAdaptiveVirtualTexture(AllocatedVT->GetSpaceID()))
1254     Объявляет — TArray<FAdaptiveVirtualTexture::FAllocatedInfo> Infos;
1255     Объявляет — TArray<uint32> AdaptiveAllocationRequests;
1256     Вызывает AdaptiveVT->GetAllocatedVirtualTextures(FBox2D(InUV0, InUV1), InMipLevel, Infos, AdaptiveAllocationRequests)
1257     Перебор — for (FAdaptiveVirtualTexture::FAllocatedInfo const& Info : Infos)
1259       Вызывает RequestTilesForRegionInternal(Info.AllocatedVirtualTexture, InScreenSpaceSize, InViewportPosition, InViewportSize, Info.RemappedUV.Min, Info.RemappedUV.Max, Info.RemappedLevel)
1263     Вызывает AdaptiveVT->QueuePackedAllocationRequests(AdaptiveAllocationRequests, Frame)
1265   Иначе
1267     Вызывает RequestTilesForRegionInternal(AllocatedVT, InScreenSpaceSize, InViewportPosition, InViewportSize, InUV0, InUV1, InMipLevel)
1270 Иначе
1272   Объявляет — const uint32 vMaxLevel = AllocatedVT->GetMaxLevel();
1273   Объявляет — const float vLevel = ComputeMipLevel(AllocatedVT, InScreenSpaceSize);
1274   Объявляет — const int32 vMipLevelDown = FMath::Clamp((int32)FMath::FloorToInt(vLevel), 0, (int32)vMaxLevel);
1276   Вызывает RequestTilesForRegionInternal(AllocatedVT, InScreenSpaceSize, InViewportPosition, InViewportSize, InUV0, InUV1, vMipLevelDown)
1277   Если (vMipLevelDown + 1u <= vMaxLevel)
1280     Вызывает RequestTilesForRegionInternal(AllocatedVT, InScreenSpaceSize, InViewportPosition, InViewportSize, InUV0, InUV1, vMipLevelDown + 1u)
```

<a id="sym-1546772"></a>

## FVirtualTextureSystem::LoadPendingTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1285 · function

```
void FVirtualTextureSystem::LoadPendingTiles(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 1285–1324

```
1287 Вызывает check(!bUpdating)
1288 Объявляет — UE::TScopeLock Lock(Mutex);
1290 Объявляет — TArray<uint32> PackedTiles;
1291 Если (RequestedPackedTiles.Num() > 0)
1293   Записывает в PackedTiles значение MoveTemp(RequestedPackedTiles)
1294   Вызывает RequestedPackedTiles.Reset()
1297 Если (PackedTiles.Num() > 0)
1299   Объявляет — FVirtualTextureUpdateSettings Settings;
1300   Вызывает Settings.EnableThrottling(false)
1302   Объявляет — FConcurrentLinearBulkObjectAllocator Allocator;
1304   Объявляет — FUniquePageList* UniquePageList = Allocator.Create<FUniquePageList>();
1305   Вызывает UniquePageList->Initialize()
1306   Перебор — for (uint32 Tile : PackedTiles)
1308     Вызывает UniquePageList->Add(Tile, 0xffff)
1311   Объявляет — FUniqueRequestList* RequestList = Allocator.Create<FUniqueRequestList>(Allocator);
1312   Вызывает RequestList->Initialize()
1314   Вызывает GatherLockedTileRequests(RequestList)
1315   Вызывает GatherRequests(RequestList, UniquePageList, Frame, Allocator, Settings)
1317   Вызывает AllocateResources(GraphBuilder)
1318   Вызывает SubmitRequests(GraphBuilder.RHICmdList, FeatureLevel, Allocator, Settings, RequestList)
1319   Вызывает FinalizeRequests(GraphBuilder, nullptr)
1322   Записывает в TilesToLock значение MoveTemp(TilesToLockForNextFrame)
```

<a id="sym-1546773"></a>

## FVirtualTextureSystem::RequestTilesInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1326 · function

```
void FVirtualTextureSystem::RequestTilesInternal(const IAllocatedVirtualTexture * AllocatedVT,int32 InMipLevel)
```

AST · строки 1326–1349

```
1329 Если (AllocatedVT->GetSpaceID() >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES)
1331   Завершает вызов без значения
1334 Объявляет — const int32 MipWidthInTiles = FMath::Max<int32>(AllocatedVT->GetWidthInTiles() >> InMipLevel, 1);
1335 Объявляет — const int32 MipHeightInTiles = FMath::Max<int32>(AllocatedVT->GetHeightInTiles() >> InMipLevel, 1);
1336 Объявляет — const uint32 vBaseTileX = AllocatedVT->GetVirtualPageX() >> InMipLevel;
1337 Объявляет — const uint32 vBaseTileY = AllocatedVT->GetVirtualPageY() >> InMipLevel;
1339 Цикл — for (int32 TilePositionY = 0; TilePositionY < MipHeightInTiles; TilePositionY++)
1341   Объявляет — const uint32 vGlobalTileY = vBaseTileY + TilePositionY;
1342   Цикл — for (int32 TilePositionX = 0; TilePositionX < MipWidthInTiles; TilePositionX++)
1344     Объявляет — const uint32 vGlobalTileX = vBaseTileX + TilePositionX;
1345     Объявляет — const uint32 EncodedTile = EncodePage(AllocatedVT->GetSpaceID(), InMipLevel, vGlobalTileX, vGlobalTileY);
1346     Вызывает RequestedPackedTiles.Add(EncodedTile)
```

<a id="sym-1546774"></a>

## FVirtualTextureSystem::SetMipLevelToLock

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1351 · function

```
void FVirtualTextureSystem::SetMipLevelToLock(FVirtualTextureProducerHandle ProducerHandle,int32 InMipLevel)
```

AST · строки 1351–1393

```
1353 Вызывает check(!bUpdating)
1354 Объявляет — UE::TScopeLock Lock(Mutex);
1356 Объявляет — FVirtualTextureProducer& Producer = Producers.GetProducer(ProducerHandle);
1357 Объявляет — const uint32 TileCountX = Producer.GetWidthInTiles();
1358 Объявляет — const uint32 TileCountY = Producer.GetHeightInTiles();
1359 Объявляет — const uint32 NumLevels = Producer.GetMaxLevel() + 1;
1360 Объявляет — const uint32 NumNonStreamingLevels = FMath::FloorLog2(Producer.GetDescription().TileSize);
1361 Объявляет — const uint32 NumLockMips = NumLevels - FMath::Min(NumLevels, InMipLevel + NumNonStreamingLevels);
1364 Объявляет — const uint32 NumLockMipsPrevious = Producer.GetLockedMipCount();
1365 Вызывает Producer.SetLockedMipCount(NumLockMips)
1367 Объявляет — const bool bLock = NumLockMips > NumLockMipsPrevious;
1368 Объявляет — const uint32 FirstMip = NumNonStreamingLevels + (bLock ? NumLockMipsPrevious : NumLockMips);
1369 Объявляет — const uint32 LastMip = NumNonStreamingLevels + (bLock ? NumLockMips : NumLockMipsPrevious);
1371 Цикл — for (uint32 MipIndex = FirstMip; MipIndex < LastMip; ++MipIndex)
1373   Объявляет — const uint32 vLevel = NumLevels - MipIndex - 1;
1374   Объявляет — const uint32 MipWidthInTiles = FMath::DivideAndRoundUp(TileCountX, 1u << vLevel);
1375   Объявляет — const uint32 MipHeightInTiles = FMath::DivideAndRoundUp(TileCountY, 1u << vLevel);
1376   Цикл — for (uint32 PosY = 0; PosY < MipHeightInTiles; PosY++)
1378     Цикл — for (uint32 PosX = 0; PosX < MipWidthInTiles; PosX++)
1380       Объявляет — const uint32 Address = FMath::MortonCode2(PosX) | (FMath::MortonCode2(PosY) << 1);
1381       Объявляет — const FVirtualTextureLocalTile Tile(ProducerHandle, Address, vLevel);
1382       Если (bLock)
1384         Вызывает LockTile(Tile)
1386       Иначе
1388         Вызывает UnlockTile(Tile, &Producer)
```

<a id="sym-1546775"></a>

## WrapTilePosition

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1395 · function

```
int32 WrapTilePosition(int32 Position,int32 Size)
```

AST · строки 1395–1399

```
1397 Объявляет — const int32 Result = Position % Size;
1398 Возвращает (Result >= 0) ? Result : Result + Size
```

<a id="sym-1546776"></a>

## FVirtualTextureSystem::RequestTilesForRegionInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1401 · function

```
void FVirtualTextureSystem::RequestTilesForRegionInternal(const IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel)
```

AST · строки 1401–1456

```
1404 Если (AllocatedVT->GetSpaceID() >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES)
1406   Завершает вызов без значения
1410 Объявляет — FVector2D ScreenSize = FVector2D::Max(InScreenSpaceSize, FVector2D::One());
1413 Объявляет — FVector2D TextureTopLeftViewportSpace = InViewportPosition;
1414 Объявляет — FVector2D TextureBottomRightViewportSpace = InViewportPosition + ScreenSize;
1417 Объявляет — FVector2D TextureTopLeftViewportSpaceClamped = FVector2D::Clamp(TextureTopLeftViewportSpace, FVector2D::Zero(), InViewportSize);
1418 Объявляет — FVector2D TextureBottomRightViewportSpaceClamped = FVector2D::Clamp(TextureBottomRightViewportSpace, FVector2D::Zero(), InViewportSize);
1422 Объявляет — FVector2D LerpTopLeft = FVector2D::Clamp((TextureTopLeftViewportSpaceClamped - TextureTopLeftViewportSpace) / ScreenSize, FVector2D::Zero(), FVector2D::One());
1423 Объявляет — FVector2D LerpBottomRight = FVector2D::Clamp((TextureBottomRightViewportSpaceClamped - TextureTopLeftViewportSpace) / ScreenSize, FVector2D::Zero(), FVector2D::One());
1425 Объявляет — const int32 WidthInBlocks = AllocatedVT->GetWidthInBlocks();
1426 Объявляет — const int32 HeightInBlocks = AllocatedVT->GetHeightInBlocks();
1429 Объявляет — const float PositionU0 = FMath::Lerp(InUV0.X, InUV1.X, LerpTopLeft.X) / WidthInBlocks;
1430 Объявляет — const float PositionV0 = FMath::Lerp(InUV0.Y, InUV1.Y, LerpTopLeft.Y) / HeightInBlocks;
1431 Объявляет — const float PositionU1 = FMath::Lerp(InUV0.X, InUV1.X, LerpBottomRight.X) / WidthInBlocks;
1432 Объявляет — const float PositionV1 = FMath::Lerp(InUV0.Y, InUV1.Y, LerpBottomRight.Y) / HeightInBlocks;
1435 Объявляет — const int32 MipWidthInTiles = FMath::Max<int32>(AllocatedVT->GetWidthInTiles() >> InMipLevel, 1);
1436 Объявляет — const int32 MipHeightInTiles = FMath::Max<int32>(AllocatedVT->GetHeightInTiles() >> InMipLevel, 1);
1437 Объявляет — const int32 TilePositionX0 = FMath::FloorToInt(FMath::Min(PositionU0, PositionU1) * MipWidthInTiles);
1438 Объявляет — const int32 TilePositionY0 = FMath::FloorToInt(FMath::Min(PositionV0, PositionV1) * MipHeightInTiles);
1439 Объявляет — const int32 TilePositionX1 = FMath::CeilToInt(FMath::Max(PositionU0, PositionU1) * MipWidthInTiles);
1440 Объявляет — const int32 TilePositionY1 = FMath::CeilToInt(FMath::Max(PositionV0, PositionV1) * MipHeightInTiles);
1443 Объявляет — const uint32 vBaseTileX = AllocatedVT->GetVirtualPageX() >> InMipLevel;
1444 Объявляет — const uint32 vBaseTileY = AllocatedVT->GetVirtualPageY() >> InMipLevel;
1446 Цикл — for (int32 TilePositionY = TilePositionY0; TilePositionY < TilePositionY1; TilePositionY++)
1448   Объявляет — const uint32 vGlobalTileY = vBaseTileY + WrapTilePosition(TilePositionY, MipHeightInTiles);
1449   Цикл — for (int32 TilePositionX = TilePositionX0; TilePositionX < TilePositionX1; TilePositionX++)
1451     Объявляет — const uint32 vGlobalTileX = vBaseTileX + WrapTilePosition(TilePositionX, MipWidthInTiles);
1452     Объявляет — const uint32 EncodedTile = EncodePage(AllocatedVT->GetSpaceID(), InMipLevel, vGlobalTileX, vGlobalTileY);
1453     Вызывает RequestedPackedTiles.Add(EncodedTile)
```

<a id="sym-1546777"></a>

## FVirtualTextureSystem::FeedbackAnalysisTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1458 · function

```
void FVirtualTextureSystem::FeedbackAnalysisTask(const FFeedbackAnalysisParameters & Parameters)
```

AST с фрагментами · строки 1458–1493

```
1460 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::FeedbackAnalysisTask)
1462 Операция — FUniquePageList* RESTRICT RequestedPageList = Parameters.UniquePageList
1463 Объявляет — const FUintPoint* RESTRICT Buffer = Parameters.FeedbackBuffer;
1464 Объявляет — const uint32 BufferSize = Parameters.FeedbackSize;
1467 Объявляет — uint32 LastPixel = 0xffffffff;
1468 Объявляет — uint32 LastCount = 0;
1470 Цикл — for (uint32 Index = 0; Index < BufferSize; Index++)
1472   Объявляет — const uint32 Pixel = Buffer[Index].X;
1473   Объявляет — const uint32 Count = Buffer[Index].Y;
1474   Если (Pixel == LastPixel)
1476     Обновляет LastCount операцией += с Count
1477     Переходит к следующей итерации — continue;
1480   Если (LastPixel != 0xffffffff)
1482     Вызывает RequestedPageList->Add(LastPixel, LastCount)
1485   Записывает в LastPixel значение Pixel
1486   Записывает в LastCount значение Count
1489 Если (LastPixel != 0xffffffff)
1491   Вызывает RequestedPageList->Add(LastPixel, LastCount)
```

<a id="sym-1546778"></a>

## FVirtualTextureSystem::GatherRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1495 · function

```
void FVirtualTextureSystem::GatherRequests(FUniqueRequestList * MergedRequestList,const FUniquePageList * UniquePageList,uint32 FrameRequested,FConcurrentLinearBulkObjectAllocator & Allocator,FVirtualTextureUpdateSettings const & Settings)
```

AST · строки 1495–1508

```
1497 Объявляет — FGatherRequestsParameters Parameters;
1498 Записывает в Parameters.UniquePageList значение UniquePageList
1499 Записывает в Parameters.RequestList значение MergedRequestList
1500 Записывает в Parameters.PageStartIndex значение 0
1501 Записывает в Parameters.NumPages значение UniquePageList->GetNum()
1502 Записывает в Parameters.FrameRequested значение FrameRequested
1503 Записывает в Parameters.bForceContinuousUpdate значение Settings.bForceContinuousUpdate
1504 Записывает в Parameters.bEnableLoadRequests значение Settings.bEnableFeedbackProduce
1505 Записывает в Parameters.TimeBudget значение Settings.MaxGatherTime
1507 Вызывает GatherRequestsTask(Parameters)
```

<a id="sym-1546779"></a>

## FVirtualTextureSystem::AddPageUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1510 · function

```
void FVirtualTextureSystem::AddPageUpdate(uint32 PhysicalSpaceID,uint16 pAddress,uint8 vLevelOffset,uint32 CurrentFrame)
```

AST с фрагментами · строки 1510–1520

```
1512 Операция — FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = GetPhysicalSpace(PhysicalSpaceID)
1513 Операция — FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool()
1514 Вызывает PagePool.UpdateUsage(CurrentFrame, pAddress)
1516 Объявляет — int8 vMagOffset = FMath::Min<int8>(0, static_cast<int8>(vLevelOffset) - UE::HLSL::VirtualTextureFeedbackBias);
1517 Объявляет — int8 vLevelMag = FMath::Max(0, PagePool.GetLocalLevelForAddress(pAddress) + vMagOffset);
1519 Вызывает Producers.UpdateSamplingHistory(PagePool.GetPackedProducerHandleForAddress(pAddress), vLevelMag, CurrentFrame)
```

<a id="sym-1546780"></a>

## FVirtualTextureSystem::GetFinestSampledMipInLastNFrames

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1522 · function

```
uint8 FVirtualTextureSystem::GetFinestSampledMipInLastNFrames(const FAllocatedVirtualTexture * AllocatedVT,uint32 FrameWindow) const
```

AST · строки 1522–1545

```
1524 Объявляет — const uint32 CurrentFrame = Frame;
1525 Объявляет — uint8 FinestMip = 0xFF;
1526 Цикл — for (uint32 ProducerIndex = 0u; ProducerIndex < AllocatedVT->GetNumUniqueProducers(); ++ProducerIndex)
1528   Объявляет — const TConstArrayView<uint32> LastFramePerMip = Producers.GetLastFramePerMip(AllocatedVT->GetUniqueProducerHandle(ProducerIndex));
1529   Если (LastFramePerMip.IsEmpty())
1531     Переходит к следующей итерации — continue;
1533   Объявляет — const uint8 MipBias = AllocatedVT->GetUniqueProducerMipBias(ProducerIndex);
1534   Цикл — for (int32 ProducerMip = 0; ProducerMip < LastFramePerMip.Num(); ++ProducerMip)
1536     Если (LastFramePerMip[ProducerMip] != 0u && (CurrentFrame - LastFramePerMip[ProducerMip]) <= FrameWindow)
1538       Объявляет — const uint8 AllocatedMip = static_cast<uint8>(ProducerMip) + MipBias;
1539       Записывает в FinestMip значение FMath::Min(FinestMip, AllocatedMip)
1540       Выходит из ближайшего цикла или switch — break;
1544 Возвращает FinestMip
```

<a id="sym-1546781"></a>

## FVirtualTextureSystem::GatherRequestsTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1547 · function

```
void FVirtualTextureSystem::GatherRequestsTask(const FGatherRequestsParameters & Parameters)
```

AST с фрагментами · строки 1547–1945

```
1549 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::GatherRequestsTask)
1550 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Gather)
1552 Объявляет — const FUniquePageList* RESTRICT UniquePageList = Parameters.UniquePageList;
1553 Операция — FUniqueRequestList* RESTRICT RequestList = Parameters.RequestList
1554 Объявляет — const uint32 PageStartIndex = Parameters.PageStartIndex;
1555 Объявляет — const uint32 PageEndIndex = Parameters.PageStartIndex + Parameters.NumPages;
1556 Объявляет — const bool bForceContinuousUpdate = Parameters.bForceContinuousUpdate;
1557 Объявляет — const double TimeSliceEnd = Parameters.TimeBudget > 0 ? FPlatformTime::Seconds() + Parameters.TimeBudget : 0;
1559 Объявляет — uint32 NumRequestsPages = 0u;
1560 Объявляет — uint32 NumResidentPages = 0u;
1561 Объявляет — uint32 NumNonResidentPages = 0u;
1562 Объявляет — uint32 NumPrefetchPages = 0u;
1564 Цикл — for (uint32 i = PageStartIndex; (i < PageEndIndex) && (TimeSliceEnd == 0 || FPlatformTime::Seconds() < TimeSliceEnd); ++i)
1566   Объявляет — const uint32 PageEncoded = UniquePageList->GetPage(i);
1567   Объявляет — const uint32 PageCount = UniquePageList->GetCount(i);
1570   Объявляет — const uint32 ID = (PageEncoded >> 28);
1571   Объявляет — const FVirtualTextureSpace* RESTRICT Space = GetSpace(ID);
1572   Если (Space == nullptr)
1574     Переходит к следующей итерации — continue;
1577   Объявляет — const uint32 vLevelPlusFixedOffset = ((PageEncoded >> 24) & 0x0f);
1578   Объявляет — const uint32 vLevel = FMath::Max<uint32>(vLevelPlusFixedOffset, UE::HLSL::VirtualTextureFeedbackBias) - UE::HLSL::VirtualTextureFeedbackBias;
1581   Объявляет — const uint32 vPageX = (PageEncoded & 0xfff) << vLevel;
1582   Объявляет — const uint32 vPageY = ((PageEncoded >> 12) & 0xfff) << vLevel;
1584   Объявляет — const uint32 vAddress = FMath::MortonCode2(vPageX) | (FMath::MortonCode2(vPageY) << 1);
1586   Объявляет — const FAdaptiveVirtualTexture* RESTRICT AdaptiveVT = GetAdaptiveVirtualTexture(ID);
1587   Если (AdaptiveVT != nullptr && vLevelPlusFixedOffset <= UE::HLSL::VirtualTextureFeedbackBias)
1592     Объявляет — uint32 AdaptiveAllocationRequest = AdaptiveVT->GetPackedAllocationRequest(vAddress, vLevelPlusFixedOffset, Frame);
1593     Если (AdaptiveAllocationRequest != 0)
1596       Вызывает RequestList->AddAdaptiveAllocationRequest(AdaptiveAllocationRequest)
1598     Если (vLevelPlusFixedOffset < UE::HLSL::VirtualTextureFeedbackBias)
1602       Переходит к следующей итерации — continue;
1606   Объявляет — uint32 PageTableLayersToLoad[VIRTUALTEXTURE_SPACE_MAXLAYERS] = { 0 };
1607   Объявляет — uint32 NumPageTableLayersToLoad = 0u;
1609   Объявляет — const FTexturePage VirtualPage(vLevel, vAddress);
1610   Объявляет — const uint16 VirtualPageHash = MurmurFinalize32(VirtualPage.Packed);
1611   Цикл — for (uint32 PageTableLayerIndex = 0u; PageTableLayerIndex < Space->GetNumPageTableLayers(); ++PageTableLayerIndex)
1613     Объявляет — const FTexturePageMap& RESTRICT PageMap = Space->GetPageMapForPageTableLayer(PageTableLayerIndex);
1615     Операция — ++NumRequestsPages
1616     Объявляет — const FPhysicalSpaceIDAndAddress PhysicalSpaceIDAndAddress = PageMap.FindPagePhysicalSpaceIDAndAddress(VirtualPage, VirtualPageHash);
1617     Если (PhysicalSpaceIDAndAddress.Packed != ~0u)
1619       Ветка препроцессора — #if DO_GUARD_SLOW
1620         Объявляет — const FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = GetPhysicalSpace(PhysicalSpaceIDAndAddress.PhysicalSpaceID);
1621         Вызывает checkSlow(PhysicalSpaceIDAndAddress.pAddress < PhysicalSpace->GetNumTiles())
1625       Вызывает AddPageUpdate(PhysicalSpaceIDAndAddress.PhysicalSpaceID, PhysicalSpaceIDAndAddress.pAddress, vLevelPlusFixedOffset, Frame)
1628       Если (bForceContinuousUpdate || Space->GetDescription().bContinuousUpdate)
1630         Операция — FTexturePagePool& RESTRICT PagePool = GetPhysicalSpace(PhysicalSpaceIDAndAddress.PhysicalSpaceID)->GetPagePool()
1631         Объявляет — const FVirtualTextureLocalTile LocalTile = PagePool.GetLocalTileFromPhysicalAddress(PhysicalSpaceIDAndAddress.pAddress);
1634         Вызывает RequestList->AddContinuousUpdateRequest(FVirtualTextureLocalTileRequest(LocalTile, EVTProducerPriority::Normal, EVTInvalidatePriority::Normal))
1637       Операция — ++NumResidentPages
1639     Иначе
1642       Записывает в PageTableLayersToLoad[NumPageTableLayersToLoad++] значение PageTableLayerIndex
1647   Если (NumPageTableLayersToLoad == 0u)
1651     Переходит к следующей итерации — continue;
1655   Объявляет — const FAllocatedVirtualTexture* RESTRICT AllocatedVT = Space->GetAllocator().Find(vAddress);
1656   Если (!AllocatedVT)
1658     Вызывает UE_LOGF(LogVirtualTexturing, Verbose, "Space %i, vAddr %i@%i is not allocated to any AllocatedVT but was still requested.", ID, vAddress, vLevel)
1659     Переходит к следующей итерации — continue;
1662   Если (AllocatedVT->GetFrameAllocated() > Parameters.FrameRequested)
1665     Переходит к следующей итерации — continue;
1668   Если (AllocatedVT->bIsWaitingToMap)
1671     Переходит к следующей итерации — continue;
1674   Объявляет — const uint32 AllocatedAdaptiveBias = AllocatedVT->GetAllocatedAdaptiveBias();
1675   Объявляет — const uint32 vDimensions = AllocatedVT->GetDimensions();
1676   Объявляет — const uint32 MaxLevel = AllocatedVT->GetMaxLevel();
1678   Вызывает check(AllocatedVT->GetNumPageTableLayers() == Space->GetNumPageTableLayers())
1679   Если (vLevel > MaxLevel)
1683     Вызывает check(NumPageTableLayersToLoad == Space->GetNumPageTableLayers())
1684     Вызывает check(NumRequestsPages >= Space->GetNumPageTableLayers())
1685     Обновляет NumRequestsPages операцией -= с Space->GetNumPageTableLayers()
1686     Переходит к следующей итерации — continue;
1690   Объявляет — uint8 ProducerGroupMaskToLoad[VIRTUALTEXTURE_SPACE_MAXLAYERS] = { 0u };
1691   Объявляет — uint8 ProducerTextureLayerMaskToLoad[VIRTUALTEXTURE_SPACE_MAXLAYERS] = { 0u };
1693   Объявляет — const uint32 NumUniqueProducers = AllocatedVT->GetNumUniqueProducers();
1695   Цикл — for (uint32 LoadPageTableLayerIndex = 0u; LoadPageTableLayerIndex < NumPageTableLayersToLoad; ++LoadPageTableLayerIndex)
1697     Объявляет — const uint32 PageTableLayerIndex = PageTableLayersToLoad[LoadPageTableLayerIndex];
1698     Объявляет — const uint32 ProducerIndex = AllocatedVT->GetProducerIndexForPageTableLayer(PageTableLayerIndex);
1699     Вызывает check(ProducerIndex < NumUniqueProducers)
1701     Объявляет — const uint32 ProducerTextureLayerMask = AllocatedVT->GetProducerTextureLayerMaskForPageTableLayer(PageTableLayerIndex);
1702     Обновляет ProducerTextureLayerMaskToLoad[ProducerIndex] операцией |= с ProducerTextureLayerMask
1704     Объявляет — const uint32 ProducerPhysicalGroupIndex = AllocatedVT->GetProducerPhysicalGroupIndexForPageTableLayer(PageTableLayerIndex);
1705     Обновляет ProducerGroupMaskToLoad[ProducerIndex] операцией |= с 1 << ProducerPhysicalGroupIndex
1708   Объявляет — const uint32 AllocatedPageX = AllocatedVT->GetVirtualPageX();
1709   Объявляет — const uint32 AllocatedPageY = AllocatedVT->GetVirtualPageY();
1711   Вызывает check(vAddress >= AllocatedVT->GetVirtualAddress())
1712   Вызывает check(vPageX >= AllocatedPageX)
1713   Вызывает check(vPageY >= AllocatedPageY)
1715   Цикл — for (uint32 ProducerIndex = 0u; ProducerIndex < NumUniqueProducers; ++ProducerIndex)
1717     Объявляет — uint8 GroupMaskToLoad = ProducerGroupMaskToLoad[ProducerIndex];
1718     Если (GroupMaskToLoad == 0u)
1720       Переходит к следующей итерации — continue;
1723     Объявляет — const FVirtualTextureProducerHandle ProducerHandle = AllocatedVT->GetUniqueProducerHandle(ProducerIndex);
1724     Объявляет — const FVirtualTextureProducer* RESTRICT Producer = Producers.FindProducer(ProducerHandle);
1725     Если (!Producer)
1727       Переходит к следующей итерации — continue;
1730     Объявляет — const uint32 ProducerMipBias = AllocatedVT->GetUniqueProducerMipBias(ProducerIndex);
1731     Объявляет — const uint32 ProducerMaxLevel = Producer->GetMaxLevel();
1732     Объявляет — const EVTProducerPriority ProducerPriority = Producer->GetDescription().Priority;
1735     Объявляет — const uint32 vLevel_Producer = vLevel + AllocatedAdaptiveBias;
1736     Объявляет — uint32 Mapping_vLevel = FMath::Max(vLevel_Producer, ProducerMipBias);
1740     Объявляет — uint32 Local_vLevel = Mapping_vLevel - ProducerMipBias;
1743     Объявляет — uint32 Mapping_AllocLevel = Mapping_vLevel - AllocatedAdaptiveBias;
1744     Объявляет — const uint32 Local_vPageX = (vPageX - AllocatedPageX) >> Mapping_AllocLevel;
1745     Объявляет — const uint32 Local_vPageY = (vPageY - AllocatedPageY) >> Mapping_AllocLevel;
1746     Объявляет — uint32 Local_vAddress = FMath::MortonCode2(Local_vPageX) | (FMath::MortonCode2(Local_vPageY) << 1);
1748     Объявляет — const uint32 LocalMipBias = Producer->GetVirtualTexture()->GetLocalMipBias(Local_vLevel, Local_vAddress);
1749     Если (LocalMipBias > 0u)
1751       Обновляет Local_vLevel операцией += с LocalMipBias
1752       Обновляет Mapping_vLevel операцией += с LocalMipBias
1753       Обновляет Mapping_AllocLevel операцией += с LocalMipBias
1754       Обновляет Local_vAddress операцией >>= с (LocalMipBias * vDimensions)
1757     Объявляет — uint8 ProducerPhysicalGroupMaskToPrefetchForLevel[16] = { 0u };
1758     Объявляет — uint32 MaxPrefetchLocal_vLevel = Local_vLevel;
1761     Цикл — for (uint32 ProducerGroupIndex = 0u; ProducerGroupIndex < Producer->GetNumPhysicalGroups(); ++ProducerGroupIndex)
1763       Если ((GroupMaskToLoad & (1u << ProducerGroupIndex)) == 0u)
1765         Переходит к следующей итерации — continue;
1768       Объявляет — const FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = Producer->GetPhysicalSpaceForPhysicalGroup(ProducerGroupIndex);
1769       Объявляет — const FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool();
1772       Объявляет — const uint32 Allocated_pAddress = PagePool.FindNearestPageAddress(ProducerHandle, ProducerGroupIndex, Local_vAddress, Local_vLevel, ProducerMaxLevel);
1774       Объявляет — bool bRequestedPageWasResident = false;
1775       Объявляет — uint32 AllocatedLocal_vLevel = ProducerMaxLevel;
1776       Если (Allocated_pAddress != ~0u)
1778         Записывает в AllocatedLocal_vLevel значение PagePool.GetLocalLevelForAddress(Allocated_pAddress)
1779         Вызывает check(AllocatedLocal_vLevel >= Local_vLevel)
1781         Объявляет — const uint32 AllocatedMapping_vLevel = AllocatedLocal_vLevel + ProducerMipBias;
1785         Объявляет — uint32 Allocated_vLevel = FMath::Clamp((int32)AllocatedMapping_vLevel - (int32)AllocatedAdaptiveBias, 0, (int32)MaxLevel);
1787         Если (AllocatedLocal_vLevel == Local_vLevel)
1790           Записывает в bRequestedPageWasResident значение true
1794           Записывает в Allocated_vLevel значение vLevel
1795           Обновляет GroupMaskToLoad операцией &= с ~(1u << ProducerGroupIndex)
1796           Операция — ++NumResidentPages
1799         Вызывает ensure(Allocated_vLevel <= MaxLevel)
1800         Объявляет — const uint32 Allocated_vAddress = vAddress & (0xffffffff << (Allocated_vLevel * vDimensions));
1802         Вызывает AddPageUpdate(PhysicalSpace->GetID(), Allocated_pAddress, vLevelPlusFixedOffset, Frame)
1804         Объявляет — const FPhysicalSpaceIDAndAddress PhysicalSpaceIDAndAddress(PhysicalSpace->GetID(), Allocated_pAddress);
1805         Объявляет — uint32 NumMappedPages = 0u;
1806         Цикл — for (uint32 LoadLayerIndex = 0u; LoadLayerIndex < NumPageTableLayersToLoad; ++LoadLayerIndex)
1808           Объявляет — const uint32 PageTableLayerIndex = PageTableLayersToLoad[LoadLayerIndex];
1809           Если (AllocatedVT->GetProducerPhysicalGroupIndexForPageTableLayer(PageTableLayerIndex) == ProducerGroupIndex && AllocatedVT->GetProducerIndexForPageTableLayer(PageTableLayerIndex) == ProducerIndex)
1813             Объявляет — const FTexturePageMap& PageMap = Space->GetPageMapForPageTableLayer(PageTableLayerIndex);
1814             Объявляет — const FPhysicalSpaceIDAndAddress PrevPhysicalSpaceIDAndAddress = PageMap.FindPagePhysicalSpaceIDAndAddress(Allocated_vLevel, Allocated_vAddress);
1818             Вызывает ensure(PrevPhysicalSpaceIDAndAddress.Packed == ~0u || PrevPhysicalSpaceIDAndAddress.Packed == 0u || PrevPhysicalSpaceIDAndAddress == PhysicalSpaceIDAndAddress)
1820             Если (PrevPhysicalSpaceIDAndAddress.Packed == ~0u)
1823               Вызывает RequestList->AddDirectMappingRequest(Space->GetID(), PhysicalSpace->GetID(), PageTableLayerIndex, MaxLevel, Allocated_vAddress, Allocated_vLevel, AllocatedMapping_vLevel, Allocated_pAddress)
1825             Операция — ++NumMappedPages
1828         Вызывает check(NumMappedPages > 0u)
1831       Если (!bRequestedPageWasResident)
1836         Объявляет — uint32 PrefetchLocal_vLevel = AllocatedLocal_vLevel - FMath::Min(2u, AllocatedLocal_vLevel);
1838         Записывает в PrefetchLocal_vLevel значение FMath::Min<uint32>(PrefetchLocal_vLevel, MaxLevel + AllocatedAdaptiveBias - ProducerMipBias)
1839         Если (PrefetchLocal_vLevel > Local_vLevel)
1841           Обновляет ProducerPhysicalGroupMaskToPrefetchForLevel[PrefetchLocal_vLevel] операцией |= с (1u << ProducerGroupIndex)
1842           Записывает в MaxPrefetchLocal_vLevel значение FMath::Max(MaxPrefetchLocal_vLevel, PrefetchLocal_vLevel)
1843           Операция — ++NumPrefetchPages
1845         Операция — ++NumNonResidentPages
1850     Цикл — for (uint32 PrefetchLocal_vLevel = Local_vLevel + 1u; PrefetchLocal_vLevel <= MaxPrefetchLocal_vLevel; ++PrefetchLocal_vLevel)
1852       Объявляет — uint32 ProducerPhysicalGroupMaskToPrefetch = ProducerPhysicalGroupMaskToPrefetchForLevel[PrefetchLocal_vLevel];
1853       Если (ProducerPhysicalGroupMaskToPrefetch != 0u)
1855         Объявляет — const uint32 PrefetchLocal_vAddress = Local_vAddress >> ((PrefetchLocal_vLevel - Local_vLevel) * vDimensions);
1859         Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < Producer->GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
1861           Если ((ProducerPhysicalGroupMaskToPrefetch & (1u << ProducerPhysicalGroupIndex)) == 0u)
1863             Объявляет — const FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = Producer->GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex);
1864             Объявляет — const FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool();
1865             Объявляет — const uint32 pAddress = PagePool.FindPageAddress(ProducerHandle, ProducerPhysicalGroupIndex, PrefetchLocal_vAddress, PrefetchLocal_vLevel);
1866             Если (pAddress == ~0u)
1868               Обновляет ProducerPhysicalGroupMaskToPrefetch операцией |= с (1u << ProducerPhysicalGroupIndex)
1869               Операция — ++NumPrefetchPages
1871             Иначе
1874               Вызывает AddPageUpdate(PhysicalSpace->GetID(), pAddress, vLevelPlusFixedOffset, Frame)
1879         Если (Parameters.bEnableLoadRequests)
1881           Объявляет — const bool bStreamingRequest = Producer->GetVirtualTexture()->IsPageStreamed(PrefetchLocal_vLevel, PrefetchLocal_vAddress);
1882           Объявляет — const FVirtualTextureLocalTile Tile(ProducerHandle, PrefetchLocal_vAddress, PrefetchLocal_vLevel);
1883           Объявляет — const uint16 LoadRequestIndex = RequestList->AddLoadRequest( FVirtualTextureLocalTileRequest(Tile, ProducerPriority, EVTInvalidatePriority::Normal), ProducerPhysicalGroupMaskToPrefetch, PageCount, bStreamingRequest);
1886           Если (LoadRequestIndex != 0xffff)
1888             Объявляет — const uint32 PrefetchMapping_vLevel_Producer = PrefetchLocal_vLevel + ProducerMipBias;
1889             Объявляет — const uint32 PrefetchMapping_vLevel = PrefetchMapping_vLevel_Producer - AllocatedAdaptiveBias;
1890             Вызывает ensure(PrefetchMapping_vLevel <= MaxLevel)
1891             Объявляет — const uint32 Prefetch_vAddress = vAddress & (0xffffffff << (PrefetchMapping_vLevel * vDimensions));
1892             Цикл — for (uint32 LoadLayerIndex = 0u; LoadLayerIndex < NumPageTableLayersToLoad; ++LoadLayerIndex)
1894               Объявляет — const uint32 LayerIndex = PageTableLayersToLoad[LoadLayerIndex];
1895               Если (AllocatedVT->GetProducerIndexForPageTableLayer(LayerIndex) == ProducerIndex)
1897                 Объявляет — const uint32 ProducerPhysicalGroupIndex = AllocatedVT->GetProducerPhysicalGroupIndexForPageTableLayer(LayerIndex);
1898                 Если (ProducerPhysicalGroupMaskToPrefetch & (1u << ProducerPhysicalGroupIndex))
1900                   Вызывает RequestList->AddMappingRequest( LoadRequestIndex, ProducerPhysicalGroupIndex, ID, LayerIndex, MaxLevel, Prefetch_vAddress, PrefetchMapping_vLevel, PrefetchMapping_vLevel_Producer )
1912     Если (GroupMaskToLoad != 0u && Parameters.bEnableLoadRequests)
1914       Объявляет — const bool bStreamingRequest = Producer->GetVirtualTexture()->IsPageStreamed(Local_vLevel, Local_vAddress);
1915       Объявляет — const FVirtualTextureLocalTile Tile(ProducerHandle, Local_vAddress, Local_vLevel);
1916       Объявляет — const uint16 LoadRequestIndex = RequestList->AddLoadRequest( FVirtualTextureLocalTileRequest(Tile, ProducerPriority, EVTInvalidatePriority::Normal), GroupMaskToLoad, PageCount, bStreamingRequest);
1919       Если (LoadRequestIndex != 0xffff)
1921         Цикл — for (uint32 LoadLayerIndex = 0u; LoadLayerIndex < NumPageTableLayersToLoad; ++LoadLayerIndex)
1923           Объявляет — const uint32 LayerIndex = PageTableLayersToLoad[LoadLayerIndex];
1924           Если (AllocatedVT->GetProducerIndexForPageTableLayer(LayerIndex) == ProducerIndex)
1926             Объявляет — const uint32 ProducerPhysicalGroupIndex = AllocatedVT->GetProducerPhysicalGroupIndexForPageTableLayer(LayerIndex);
1927             Если (GroupMaskToLoad & (1u << ProducerPhysicalGroupIndex))
1929               Вызывает RequestList->AddMappingRequest( LoadRequestIndex, ProducerPhysicalGroupIndex, ID, LayerIndex, MaxLevel, vAddress, vLevel, Mapping_vLevel )
1941 Вызывает INC_DWORD_STAT_BY(STAT_NumPageVisible, NumRequestsPages)
1942 Вызывает INC_DWORD_STAT_BY(STAT_NumPageVisibleResident, NumResidentPages)
1943 Вызывает INC_DWORD_STAT_BY(STAT_NumPageVisibleNotResident, NumNonResidentPages)
1944 Вызывает INC_DWORD_STAT_BY(STAT_NumPagePrefetch, NumPrefetchPages)
```

<a id="sym-1546782"></a>

## FVirtualTextureSystem::GetContinuousUpdatesToProduce

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1947 · function

```
void FVirtualTextureSystem::GetContinuousUpdatesToProduce(FUniqueRequestList const * RequestList,int32 MaxTilesToProduce,int32 MaxContinuousUpdates)
```

AST · строки 1947–1973

```
1949 Объявляет — const int32 NumContinuousUpdateRequests = (int32)RequestList->GetNumContinuousUpdateRequests();
1952 Если (MaxContinuousUpdates < 0)
1954   Цикл — for (int32 i = 0; i < NumContinuousUpdateRequests; ++i)
1956     Вызывает AddOrMergeTileRequest(RequestList->GetContinuousUpdateRequest(i), ContinuousUpdateTilesToProduce)
1959 Иначе
1961   Объявляет — const int32 MaxContinousUpdates = FMath::Min(MaxContinuousUpdates, NumContinuousUpdateRequests);
1963   Объявляет — int32 NumContinuousUpdates = 0;
1964   Цикл с условием — while (NumContinuousUpdates < MaxContinousUpdates && ContinuousUpdateTilesToProduce.Num() < MaxTilesToProduce)
1968     Объявляет — int32 RandomIndex = FMath::Rand() % NumContinuousUpdateRequests;
1969     Вызывает AddOrMergeTileRequest(RequestList->GetContinuousUpdateRequest(RandomIndex), ContinuousUpdateTilesToProduce)
1970     Операция — NumContinuousUpdates++
```

<a id="sym-1546783"></a>

## FVirtualTextureSystem::UpdateResidencyTracking

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1975 · function

```
void FVirtualTextureSystem::UpdateResidencyTracking() const
```

AST · строки 1975–1988

```
1977 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::UpdateResidencyTracking)
1978 Вызывает SCOPE_CYCLE_COUNTER(STAT_ResidencyTracking)
1980 Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
1982   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[i];
1983   Если (PhysicalSpace)
1985     Вызывает PhysicalSpace->UpdateResidencyTracking(Frame)
```

<a id="sym-1546784"></a>

## FVirtualTextureSystem::GrowPhysicalPools

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 1990 · function

```
void FVirtualTextureSystem::GrowPhysicalPools() const
```

AST · строки 1990–2024

```
1992 Если (!VirtualTexturePool::GetPoolAutoGrow())
1994   Завершает вызов без значения
1997 Объявляет — TArray<FVirtualTextureSpacePoolConfig> Configs;
1998 Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
2000   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[i];
2001   Если (PhysicalSpace && PhysicalSpace->GetLastFrameOversubscribed() == Frame)
2003     Объявляет — FVirtualTextureSpacePoolConfig& Config = Configs.AddDefaulted_GetRef();
2004     Объявляет — const FVTPhysicalSpaceDescription& Desc = PhysicalSpace->GetDescription();
2005     Вызывает Config.Formats.Append(Desc.Format, Desc.NumLayers)
2006     Записывает в Config.MaxTileSize значение Config.MinTileSize = Desc.TileSize
2009     Объявляет — const int32 TileCount = PhysicalSpace->GetSizeInTiles();
2010     Объявляет — const int32 TileSizeInBytes = PhysicalSpace->GetTileSizeInBytes();
2011     Объявляет — const int32 PhysicalPoolCount = PhysicalSpace->GetDescriptionExt().PoolCount;
2012     Объявляет — const int32 CurrentSizeInBytes = TileCount * TileCount * TileSizeInBytes * PhysicalPoolCount;
2013     Объявляет — const int32 NextSizeInBytes = (TileCount + 1) * (TileCount + 1) * TileSizeInBytes * PhysicalPoolCount;
2014     Объявляет — const int32 MinIncreaseInBytes = 4 * 1024 * 1024;
2015     Объявляет — const int32 ClampedNextSizeInBytes = FMath::Max(NextSizeInBytes, CurrentSizeInBytes + MinIncreaseInBytes);
2016     Записывает в Config.SizeInMegabyte значение FMath::DivideAndRoundUp(ClampedNextSizeInBytes, 1024 * 1024)
2020 Если (Configs.Num())
2022   Вызывает VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread(Configs)
```

<a id="sym-1546785"></a>

## FVirtualTextureSystem::SortLocalTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2026 · function

```
TArrayView<FVTLocalTilePriorityAndIndex> FVirtualTextureSystem::SortLocalTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const TConstArrayView<FVirtualTextureLocalTileRequest> & InLocalTileRequests)
```

AST · строки 2026–2074

```
2028 Объявляет — TArrayView<FVTLocalTilePriorityAndIndex> Result;
2029 Если (InLocalTileRequests.IsEmpty())
2031   Возвращает Result
2034 Объявляет — const bool bSortByPriority = CVarVTSortTileRequestsByPriority.GetValueOnRenderThread() != 0;
2035 Объявляет — FVTLocalTilePriorityAndIndex* SortedKeys = Allocator.CreateArray<FVTLocalTilePriorityAndIndex>(InLocalTileRequests.Num());
2036 Объявляет — const uint16 NumTiles = IntCastChecked<uint16>(InLocalTileRequests.Num());
2037 Объявляет — FVirtualTextureProducerHandle CurrentProducerHandle;
2038 Объявляет — FVirtualTextureProducer const* CurrentProducer = nullptr;
2039 Объявляет — int32 CurrentKeyIndex = 0;
2040 Цикл — for (uint16 TileIndex = 0; TileIndex < NumTiles; ++TileIndex)
2042   Объявляет — const FVirtualTextureLocalTileRequest& TileRequest = InLocalTileRequests[TileIndex];
2043   Объявляет — const FVirtualTextureLocalTile Tile = TileRequest.GetTile();
2044   Объявляет — const FVirtualTextureProducerHandle ProducerHandle = Tile.GetProducerHandle();
2046   Если (CurrentProducerHandle.IsNull() || (ProducerHandle != CurrentProducerHandle))
2048     Записывает в CurrentProducerHandle значение ProducerHandle
2049     Записывает в CurrentProducer значение Producers.FindProducer(ProducerHandle)
2053   Если (CurrentProducer != nullptr)
2055     Записывает в SortedKeys[CurrentKeyIndex++] значение FVTLocalTilePriorityAndIndex( TileIndex, bSortByPriority ? TileRequest.GetProducerPriority() : static_cast<EVTProducerPriority>(0), bSortByPriority ? TileRequest.GetInvalidatePriority() : static_cast<EVTInvalidatePriority>(0), /*InMipLevel = */Tile.Local_vLevel)
2063 Если (CurrentKeyIndex > 0)
2065   Записывает в Result значение MakeArrayView(SortedKeys, CurrentKeyIndex)
2067   Если (bSortByPriority)
2070     Вызывает Algo::Sort(Result)
2073 Возвращает Result
```

<a id="sym-1546786"></a>

## FVirtualTextureSystem::SubmitRequestsFromLocalTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2076 · function

```
int32 FVirtualTextureSystem::SubmitRequestsFromLocalTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,FRHICommandList & RHICmdList,TSet<FVirtualTextureLocalTileRequest> & OutDeferredTileRequests,const TSet<FVirtualTextureLocalTileRequest> & LocalTileRequests,EVTProducePageFlags Flags,ERHIFeatureLevel::Type FeatureLevel,uint32 MaxRequestsToProduce)
```

AST с фрагментами · строки 2076–2164

```
2078 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::SubmitRequestsFromLocalTileList)
2079 Вызывает LLM_SCOPE(ELLMTag::VirtualTextureSystem)
2081 Объявляет — uint32 NumPagesProduced = 0;
2083 Объявляет — const TArray<FVirtualTextureLocalTileRequest> LocalTileRequestsArray = LocalTileRequests.Array();
2084 Объявляет — TArrayView<FVTLocalTilePriorityAndIndex> SortedKeys = SortLocalTileRequests(Allocator, LocalTileRequestsArray);
2085 Объявляет — FVirtualTextureProducerHandle CurrentProducerHandle;
2086 Объявляет — FVirtualTextureProducer const* CurrentProducer = nullptr;
2087 Перебор — for (const FVTLocalTilePriorityAndIndex& SortedTileKeyIndex : SortedKeys)
2089   Объявляет — const FVirtualTextureLocalTileRequest& TileRequest = LocalTileRequestsArray[SortedTileKeyIndex.Index];
2090   Объявляет — const FVirtualTextureLocalTile Tile = TileRequest.GetTile();
2091   Объявляет — const FVirtualTextureProducerHandle ProducerHandle = Tile.GetProducerHandle();
2093   Если (CurrentProducerHandle.IsNull() || (ProducerHandle != CurrentProducerHandle))
2095     Записывает в CurrentProducer значение Producers.FindProducer(ProducerHandle)
2101   Объявляет — uint32 LayerMask = 0;
2102   Объявляет — FVTProduceTargetLayer ProduceTarget[VIRTUALTEXTURE_SPACE_MAXLAYERS];
2103   Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < CurrentProducer->GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
2105     Операция — FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = CurrentProducer->GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex)
2106     Операция — FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool()
2107     Объявляет — const uint32 pAddress = PagePool.FindPageAddress(ProducerHandle, ProducerPhysicalGroupIndex, Tile.Local_vAddress, Tile.Local_vLevel);
2108     Если (pAddress != ~0u)
2110       Объявляет — int32 PhysicalLocalTextureIndex = 0;
2111       Цикл — for (uint32 ProducerLayerIndex = 0u; ProducerLayerIndex < CurrentProducer->GetNumTextureLayers(); ++ProducerLayerIndex)
2113         Если (CurrentProducer->GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex) == ProducerPhysicalGroupIndex)
2115           Записывает в ProduceTarget[ProducerLayerIndex].PooledRenderTarget значение PhysicalSpace->GetPhysicalTexture(PhysicalLocalTextureIndex)
2116           Записывает в ProduceTarget[ProducerLayerIndex].pPageLocation значение PhysicalSpace->GetPhysicalLocation(pAddress)
2117           Обновляет LayerMask операцией |= с 1 << ProducerLayerIndex
2118           Операция — PhysicalLocalTextureIndex++
2124   Если (LayerMask == 0)
2127     Переходит к следующей итерации — continue;
2130   Если (MaxRequestsToProduce > 0 && NumPagesProduced >= MaxRequestsToProduce)
2133     Вызывает AddOrMergeTileRequest(TileRequest, OutDeferredTileRequests)
2134     Переходит к следующей итерации — continue;
2137   Объявляет — FVTRequestPageResult RequestPageResult = CurrentProducer->GetVirtualTexture()->RequestPageData( RHICmdList, ProducerHandle, LayerMask, Tile.Local_vLevel, Tile.Local_vAddress, EVTRequestPagePriority::High);
2140   Если (RequestPageResult.Status != EVTRequestPageStatus::Available)
2143     Вызывает AddOrMergeTileRequest(TileRequest, OutDeferredTileRequests)
2144     Переходит к следующей итерации — continue;
2147   Объявляет — IVirtualTextureFinalizer* VTFinalizer = CurrentProducer->GetVirtualTexture()->ProducePageData( RHICmdList, FeatureLevel, Flags, ProducerHandle, LayerMask, Tile.Local_vLevel, Tile.Local_vAddress, RequestPageResult.Handle, ProduceTarget);
2154   Если (VTFinalizer != nullptr)
2157     Вызывает Finalizers.AddUnique(VTFinalizer)
2160   Операция — NumPagesProduced++
2163 Возвращает NumPagesProduced
```

<a id="sym-1546787"></a>

## FVirtualTextureSystem::SubmitThrottledRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2166 · function

```
void FVirtualTextureSystem::SubmitThrottledRequests(FRHICommandList & RHICmdList,FVirtualTextureUpdater * Updater,EUpdatePhase UpdatePhase)
```

AST · строки 2166–2229

```
2168 Объявляет — const FVirtualTextureUpdateSettings& Settings = Updater->Settings;
2169 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Updater->FeatureLevel;
2170 Объявляет — FConcurrentLinearBulkObjectAllocator& Allocator = Updater->Allocator;
2171 Объявляет — FUniqueRequestList* MergedRequestList = Updater->MergedRequestList;
2172 Объявляет — const bool bSortByPriority = CVarVTSortTileRequestsByPriority.GetValueOnRenderThread() != 0;
2174 Если (MergedRequestList->GetNumAdaptiveAllocationRequests() > 0)
2176   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_QueueAdaptiveRequests)
2177   Вызывает FAdaptiveVirtualTexture::QueuePackedAllocationRequests(this, MakeConstArrayView(&MergedRequestList->GetAdaptiveAllocationRequest(0), MergedRequestList->GetNumAdaptiveAllocationRequests()), Frame)
2181 Если (UpdatePhase == EUpdatePhase::Begin)
2184   Объявляет — int32 NumPagesProduced = SubmitRequestsFromLocalTileRequests(Allocator, RHICmdList, TransientCollectedTilesToProduce, MappedTilesToProduce, EVTProducePageFlags::None, FeatureLevel, Updater->PageUploadBudgetRVT);
2185   Записывает в Updater->PageUploadBudgetRVT значение FMath::Max(Updater->PageUploadBudgetRVT - NumPagesProduced, 0)
2187   Вызывает INC_DWORD_STAT_BY(STAT_NumMappedPageUpdate, MappedTilesToProduce.Num())
2188   Вызывает MappedTilesToProduce.Reset()
2189   Вызывает MappedTilesToProduce.Append(TransientCollectedTilesToProduce)
2190   Вызывает TransientCollectedTilesToProduce.Reset()
2194 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Sort)
2201 Объявляет — const bool bUseCombinedLimit = Settings.MaxSVTPageUploads == 0;
2203 Вызывает MergedRequestList->SortRequests(Producers, Allocator, Updater->PageUploadBudgetRVT, Updater->PageUploadBudgetSVT, bUseCombinedLimit, bSortByPriority)
2206 Объявляет — const int32 NumRequestsRVT = (int32)MergedRequestList->GetNumNonStreamingLoadRequests();
2207 Объявляет — const int32 NumRequestsSVT = (int32)MergedRequestList->GetNumLoadRequests() - (int32)MergedRequestList->GetNumNonStreamingLoadRequests();
2208 Вызывает check(NumRequestsSVT >= 0)
2209 Записывает в Updater->PageUploadBudgetRVT значение FMath::Max(Updater->PageUploadBudgetRVT - NumRequestsRVT, 0)
2210 Записывает в Updater->PageUploadBudgetSVT значение FMath::Max(Updater->PageUploadBudgetSVT - NumRequestsSVT, 0)
2214 Если (UpdatePhase == EUpdatePhase::End)
2218   Вызывает GetContinuousUpdatesToProduce(MergedRequestList, Updater->PageUploadBudgetRVT, Settings.MaxContinuousUpdates)
2219   Объявляет — int32 NumPagesProduced = SubmitRequestsFromLocalTileRequests(Allocator, RHICmdList, TransientCollectedTilesToProduce, ContinuousUpdateTilesToProduce, EVTProducePageFlags::ContinuousUpdate, FeatureLevel, 0);
2220   Записывает в Updater->PageUploadBudgetRVT значение FMath::Max(Updater->PageUploadBudgetRVT - NumPagesProduced, 0)
2222   Вызывает INC_DWORD_STAT_BY(STAT_NumContinuousPageUpdate, ContinuousUpdateTilesToProduce.Num())
2223   Вызывает ContinuousUpdateTilesToProduce.Reset()
2224   Вызывает TransientCollectedTilesToProduce.Reset()
2228 Вызывает SubmitRequests(RHICmdList, FeatureLevel, Allocator, Settings, MergedRequestList)
```

<a id="sym-1546788"></a>

## FVirtualTextureSystem::SubmitRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2234 · function

```
void FVirtualTextureSystem::SubmitRequests(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FConcurrentLinearBulkObjectAllocator & Allocator,FVirtualTextureUpdateSettings const & Settings,FUniqueRequestList * RequestList)
```

AST с фрагментами · строки 2234–2558

```
2236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::SubmitRequests)
2237 Вызывает LLM_SCOPE(ELLMTag::VirtualTextureSystem)
2240 Объявляет — uint32* RequestPhysicalAddress = Allocator.MallocAndMemsetArray<uint32>(RequestList->GetNumLoadRequests() * VIRTUALTEXTURE_SPACE_MAXLAYERS, 0xFF);
2243 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Submit)
2245 Операция — struct FProducePageDataPrepareTask { IVirtualTexture* VirtualTexture; EVTProducePageFlags Flags; FVirtualTextureProducerHandle ProducerHandle; uint8 LayerMask; uint8 vLevel; uint32 vAddress; uint64 RequestHandle; FVTProduceTargetLayer ProduceTarget[VIRTUALTEXTURE_SPACE_MAXLAYERS]; }
2257 Объявляет — TArray<FProducePageDataPrepareTask> PrepareTasks;
2258 Вызывает PrepareTasks.Reserve(RequestList->GetNumLoadRequests())
2260 Объявляет — bool bWaitForProducers = false;
2262 Объявляет — const uint32 MaxPagesProduced = Settings.MaxPagesProduced;
2263 Объявляет — const uint32 PageFreeThreshold = VirtualTextureScalability::GetPageFreeThreshold();
2264 Объявляет — const double StartTime = FPlatformTime::Seconds();
2265 Объявляет — const double TimeSliceEarlyOut = Settings.MinSubmitAsyncEarlyOutTime > 0 ? StartTime + Settings.MinSubmitAsyncEarlyOutTime : 0;
2266 Объявляет — const double TimeSliceEnd = Settings.MaxSubmitTime > 0 ? StartTime + Settings.MaxSubmitTime : 0;
2268 Объявляет — uint32 NumPagesPending = 0u;
2269 Объявляет — uint32 NumPagesThrottled = 0u;
2270 Объявляет — uint32 NumPagesInvalid = 0u;
2271 Объявляет — uint32 NumPagesSaturated = 0u;
2272 Объявляет — uint32 NumPagesProduced = 0u;
2273 Объявляет — uint32 NumPagesFailAllocate = 0u;
2274 Объявляет — uint32 NumStacksProduced = 0u;
2276 Цикл — for (uint32 RequestIndex = 0u; RequestIndex < RequestList->GetNumLoadRequests(); ++RequestIndex)
2278   Объявляет — const bool bLockTile = RequestList->IsLocked(RequestIndex);
2279   Объявляет — const bool bForceProduceTile = Settings.bSyncProduceAllTiles || (bLockTile && Settings.bSyncProduceLockedTiles);
2282   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
2283   Если (!bLockTile && ((GAsyncTaskEarlyOut && TimeSliceEarlyOut > 0 && CurrentTime > TimeSliceEarlyOut) || (TimeSliceEnd > 0 && CurrentTime > TimeSliceEnd)))
2285     Операция — NumPagesThrottled++
2286     Переходит к следующей итерации — continue;
2289   Объявляет — const FVirtualTextureLocalTile TileToLoad = RequestList->GetLoadRequest(RequestIndex).GetTile();
2290   Объявляет — const FVirtualTextureProducerHandle ProducerHandle = TileToLoad.GetProducerHandle();
2291   Объявляет — const FVirtualTextureProducer& Producer = Producers.GetProducer(ProducerHandle);
2293   Объявляет — const uint32 ProducerPhysicalGroupMask = RequestList->GetGroupMask(RequestIndex);
2294   Объявляет — uint32 ProducerTextureLayerMask = 0;
2295   Цикл — for (uint32 ProducerLayerIndex = 0; ProducerLayerIndex < Producer.GetNumTextureLayers(); ++ProducerLayerIndex)
2297     Если (ProducerPhysicalGroupMask & (1 << Producer.GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex)))
2299       Обновляет ProducerTextureLayerMask операцией |= с (1 << ProducerLayerIndex)
2303   Объявляет — const EVTRequestPagePriority Priority = bLockTile || Settings.bSyncProduceAllTiles ? EVTRequestPagePriority::High : EVTRequestPagePriority::Normal;
2304   Объявляет — FVTRequestPageResult RequestPageResult = Producer.GetVirtualTexture()->RequestPageData(RHICmdList, ProducerHandle, ProducerTextureLayerMask, TileToLoad.Local_vLevel, TileToLoad.Local_vAddress, Priority);
2305   Если (RequestPageResult.Status == EVTRequestPageStatus::Pending)
2307     Если (bForceProduceTile)
2310       Записывает в RequestPageResult.Status значение EVTRequestPageStatus::Available
2311       Записывает в bWaitForProducers значение true
2313     Иначе
2315       Операция — NumPagesPending++
2319   Если (RequestPageResult.Status == EVTRequestPageStatus::Available && !bForceProduceTile && NumPagesProduced >= MaxPagesProduced)
2322     Записывает в RequestPageResult.Status значение EVTRequestPageStatus::Pending
2323     Операция — NumPagesThrottled++
2326   Объявляет — bool bTileLoaded = false;
2327   Объявляет — bool bTileInvalid = false;
2328   Если (RequestPageResult.Status == EVTRequestPageStatus::Invalid)
2330     Записывает в bTileInvalid значение true
2331     Операция — NumPagesInvalid++
2332     Вызывает UE_LOGF(LogVirtualTexturing, Verbose, "vAddr %i@%i is not a valid request for AllocatedVT but is still requested.", TileToLoad.Local_vAddress, TileToLoad.Local_vLevel)
2334   Иначе
2334     Если (RequestPageResult.Status == EVTRequestPageStatus::Saturated)
2336       Операция — NumPagesSaturated++
2338     Иначе
2338       Если (RequestPageResult.Status == EVTRequestPageStatus::Available)
2340         Объявляет — FVTProduceTargetLayer ProduceTarget[VIRTUALTEXTURE_SPACE_MAXLAYERS];
2341         Объявляет — uint32 Allocate_pAddress[VIRTUALTEXTURE_SPACE_MAXLAYERS];
2342         Вызывает FMemory::Memset(Allocate_pAddress, 0xff)
2345         Объявляет — bool bProduceTargetValid = true;
2346         Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < Producer.GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
2349           Если (ProducerPhysicalGroupMask & (1u << ProducerPhysicalGroupIndex))
2351             Операция — FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = Producer.GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex)
2352             Операция — FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool()
2353             Если (PagePool.AnyFreeAvailable(Frame, bLockTile ? 0 : PageFreeThreshold))
2355               Объявляет — const uint32 pAddress = PagePool.Alloc(this, Frame, ProducerHandle, ProducerPhysicalGroupIndex, TileToLoad.Local_vAddress, TileToLoad.Local_vLevel, bLockTile);
2356               Вызывает check(pAddress != ~0u)
2358               Объявляет — int32 PhysicalLocalTextureIndex = 0;
2359               Цикл — for (uint32 ProducerLayerIndex = 0u; ProducerLayerIndex < Producer.GetNumTextureLayers(); ++ProducerLayerIndex)
2361                 Если (Producer.GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex) == ProducerPhysicalGroupIndex)
2363                   Записывает в ProduceTarget[ProducerLayerIndex].PooledRenderTarget значение PhysicalSpace->GetPhysicalTexture(PhysicalLocalTextureIndex)
2364                   Записывает в ProduceTarget[ProducerLayerIndex].pPageLocation значение PhysicalSpace->GetPhysicalLocation(pAddress)
2365                   Операция — PhysicalLocalTextureIndex++
2367                   Записывает в Allocate_pAddress[ProducerPhysicalGroupIndex] значение pAddress
2371               Операция — ++NumPagesProduced
2373             Иначе
2375               Записывает в bProduceTargetValid значение false
2376               Операция — NumPagesFailAllocate++
2377               Выходит из ближайшего цикла или switch — break;
2382         Если (bProduceTargetValid)
2385           Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < Producer.GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
2387             Если (ProducerPhysicalGroupMask & (1u << ProducerPhysicalGroupIndex))
2390               Объявляет — const uint32 pAddress = Allocate_pAddress[ProducerPhysicalGroupIndex];
2391               Вызывает check(pAddress != ~0u)
2392               Записывает в RequestPhysicalAddress[RequestIndex * VIRTUALTEXTURE_SPACE_MAXLAYERS + ProducerPhysicalGroupIndex] значение pAddress
2394             Иначе
2397               Объявляет — const FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = Producer.GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex);
2398               Объявляет — const FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool();
2399               Объявляет — const uint32 pAddress = PagePool.FindPageAddress(ProducerHandle, ProducerPhysicalGroupIndex, TileToLoad.Local_vAddress, TileToLoad.Local_vLevel);
2400               Вызывает checkf(pAddress != ~0u, TEXT("%s missing tile: LayerMask: %X, Layer %d, vAddress %06X, vLevel %d"), *Producer.GetName().ToString(), ProducerPhysicalGroupMask, ProducerPhysicalGroupIndex, TileToLoad.Local_vAddress, TileToLoad.Local_vLevel)
2404               Объявляет — int32 PhysicalLocalTextureIndex = 0;
2405               Цикл — for (uint32 ProducerLayerIndex = 0u; ProducerLayerIndex < Producer.GetNumTextureLayers(); ++ProducerLayerIndex)
2407                 Если (Producer.GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex) == ProducerPhysicalGroupIndex)
2409                   Записывает в ProduceTarget[ProducerLayerIndex].PooledRenderTarget значение PhysicalSpace->GetPhysicalTexture(PhysicalLocalTextureIndex)
2410                   Записывает в ProduceTarget[ProducerLayerIndex].pPageLocation значение PhysicalSpace->GetPhysicalLocation(pAddress)
2411                   Операция — PhysicalLocalTextureIndex++
2418           Объявляет — FProducePageDataPrepareTask& Task = PrepareTasks.AddDefaulted_GetRef();
2419           Записывает в Task.VirtualTexture значение Producer.GetVirtualTexture()
2420           Записывает в Task.Flags значение EVTProducePageFlags::None
2421           Записывает в Task.ProducerHandle значение ProducerHandle
2422           Записывает в Task.LayerMask значение ProducerTextureLayerMask
2423           Записывает в Task.vLevel значение TileToLoad.Local_vLevel
2424           Записывает в Task.vAddress значение TileToLoad.Local_vAddress
2425           Записывает в Task.RequestHandle значение RequestPageResult.Handle
2426           Вызывает FMemory::Memcpy(Task.ProduceTarget, ProduceTarget, sizeof(ProduceTarget))
2429           Записывает в bTileLoaded значение true
2430           Операция — ++NumStacksProduced
2432         Иначе
2435           Цикл — for (uint32 ProducerPhysicalGroupIndex = 0u; ProducerPhysicalGroupIndex < Producer.GetNumPhysicalGroups(); ++ProducerPhysicalGroupIndex)
2437             Объявляет — const uint32 pAddress = Allocate_pAddress[ProducerPhysicalGroupIndex];
2438             Если (pAddress != ~0u)
2440               Операция — FVirtualTexturePhysicalSpace* RESTRICT PhysicalSpace = Producer.GetPhysicalSpaceForPhysicalGroup(ProducerPhysicalGroupIndex)
2441               Операция — FTexturePagePool& RESTRICT PagePool = PhysicalSpace->GetPagePool()
2442               Вызывает PagePool.Free(this, pAddress)
2448   Если (bLockTile && !bTileLoaded && !bTileInvalid)
2451     Вызывает TilesToLockForNextFrame.Add(TileToLoad)
2455 Если (PrepareTasks.Num())
2457   Объявляет — static bool bWaitForTasks = true;
2458   Если (bWaitForProducers && bWaitForTasks)
2461     Объявляет — FGraphEventArray ProducePageTasks;
2462     Вызывает ProducePageTasks.Reserve(PrepareTasks.Num())
2464     Перебор — for (FProducePageDataPrepareTask& Task : PrepareTasks)
2466       Если (Task.RequestHandle != 0)
2468         Вызывает Task.VirtualTexture->GatherProducePageDataTasks(Task.RequestHandle, ProducePageTasks)
2473     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::ProcessRequests_Wait)
2474     Вызывает QUICK_SCOPE_CYCLE_COUNTER(ProcessRequests_Wait)
2475     Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(ProducePageTasks)
2479   Перебор — for (FProducePageDataPrepareTask& Task : PrepareTasks)
2481     Объявляет — IVirtualTextureFinalizer* VTFinalizer = Task.VirtualTexture->ProducePageData(RHICmdList, FeatureLevel, Task.Flags, Task.ProducerHandle, Task.LayerMask, Task.vLevel, Task.vAddress, Task.RequestHandle, Task.ProduceTarget);
2487     Если (VTFinalizer)
2489       Вызывает Finalizers.AddUnique(VTFinalizer)
2494 Вызывает INC_DWORD_STAT_BY(STAT_NumStacksRequested, RequestList->GetNumLoadRequests())
2495 Вызывает INC_DWORD_STAT_BY(STAT_NumStacksProduced, NumStacksProduced)
2496 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesProduced, NumPagesProduced)
2497 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesPending, NumPagesPending)
2498 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesThrottled, NumPagesThrottled)
2499 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesSaturated, NumPagesSaturated)
2500 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesInvalid, NumPagesInvalid)
2501 Вызывает INC_DWORD_STAT_BY(STAT_NumPagesFailAllocate, NumPagesFailAllocate)
2505 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Map)
2508 Цикл — for (uint32 RequestIndex = 0u; RequestIndex < RequestList->GetNumDirectMappingRequests(); ++RequestIndex)
2510   Объявляет — const FDirectMappingRequest MappingRequest = RequestList->GetDirectMappingRequest(RequestIndex);
2511   Объявляет — FVirtualTextureSpace* Space = GetSpace(MappingRequest.SpaceID);
2512   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = GetPhysicalSpace(MappingRequest.PhysicalSpaceID);
2514   Вызывает PhysicalSpace->GetPagePool().MapPage(Space, PhysicalSpace, MappingRequest.PageTableLayerIndex, MappingRequest.MaxLevel, MappingRequest.vLevel, MappingRequest.vAddress, MappingRequest.Local_vLevel, MappingRequest.pAddress)
2518 Цикл — for (uint32 RequestIndex = 0u; RequestIndex < RequestList->GetNumMappingRequests(); ++RequestIndex)
2520   Объявляет — const FMappingRequest MappingRequest = RequestList->GetMappingRequest(RequestIndex);
2521   Объявляет — const uint32 pAddress = RequestPhysicalAddress[MappingRequest.LoadRequestIndex * VIRTUALTEXTURE_SPACE_MAXLAYERS + MappingRequest.ProducerPhysicalGroupIndex];
2522   Если (pAddress != ~0u)
2524     Объявляет — const FVirtualTextureLocalTile TileToLoad = RequestList->GetLoadRequest(MappingRequest.LoadRequestIndex).GetTile();
2525     Объявляет — const FVirtualTextureProducerHandle ProducerHandle = TileToLoad.GetProducerHandle();
2526     Объявляет — FVirtualTextureProducer& Producer = Producers.GetProducer(ProducerHandle);
2527     Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = Producer.GetPhysicalSpaceForPhysicalGroup(MappingRequest.ProducerPhysicalGroupIndex);
2528     Объявляет — FVirtualTextureSpace* Space = GetSpace(MappingRequest.SpaceID);
2529     Вызывает check(RequestList->GetGroupMask(MappingRequest.LoadRequestIndex) & (1u << MappingRequest.ProducerPhysicalGroupIndex))
2531     Вызывает PhysicalSpace->GetPagePool().MapPage(Space, PhysicalSpace, MappingRequest.PageTableLayerIndex, MappingRequest.MaxLevel, MappingRequest.vLevel, MappingRequest.vAddress, MappingRequest.Local_vLevel, pAddress)
2537 Если (AllocatedVTsToMap.Num() > 0)
2539   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_MapNew)
2541   Объявляет — uint32 Index = 0u;
2542   Цикл с условием — while (Index < (uint32)AllocatedVTsToMap.Num())
2544     Объявляет — IAllocatedVirtualTexture* AllocatedVT = AllocatedVTsToMap[Index];
2545     Если (AllocatedVT->TryMapLockedTiles(this))
2547       Вызывает AllocatedVTsToMap.RemoveAtSwap(Index, EAllowShrinking::No)
2548       Записывает в AllocatedVT->bIsWaitingToMap значение false
2550     Иначе
2552       Операция — Index++
2556   Вызывает AllocatedVTsToMap.Shrink()
```

<a id="sym-1546789"></a>

## FVirtualTextureSystem::FinalizeRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2560 · function

```
void FVirtualTextureSystem::FinalizeRequests(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderer)
```

AST · строки 2560–2638

```
2562 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, VirtualTextureSystem_Update)
2563 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::FinalizeRequests)
2565 Объявляет — FRDGExternalAccessQueue ExternalAccessQueue;
2568 Если (Finalizers.Num())
2570   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Finalize)
2571   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTexture, "VirtualTextureFinalizeRequests")
2572   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::Finalize)
2574   Перебор — for (IVirtualTextureFinalizer* VTFinalizer : Finalizers)
2576     Вызывает VTFinalizer->RenderFinalize(GraphBuilder, SceneRenderer)
2579   Перебор — for (IVirtualTextureFinalizer* VTFinalizer : Finalizers)
2581     Вызывает VTFinalizer->Finalize(GraphBuilder)
2584   Вызывает Finalizers.Reset()
2587   Перебор — for (FVirtualTexturePhysicalSpace* PhysicalSpace : PhysicalSpaces)
2589     Если (PhysicalSpace != nullptr)
2591       Вызывает PhysicalSpace->FinalizeTextures(GraphBuilder, ExternalAccessQueue)
2598 Вызывает SCOPE_CYCLE_COUNTER(STAT_PageTableUpdates)
2599 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTexture, "VirtualTexturePageTableUpdates")
2600 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::ApplyUpdates)
2601 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
2603 Объявляет — TArray<FVirtualTextureSpace::FUpdateContext, TInlineAllocator<16>> UpdateContexts;
2604 Перебор — for (TUniquePtr<FVirtualTextureSpace>& Space : Spaces)
2606   Объявляет — FVirtualTextureSpace::FUpdateContext Context;
2607   Если (Space.IsValid() && Space->BeginUpdates(this, GraphBuilder, Context))
2609     Вызывает UpdateContexts.Add(Context)
2612 Перебор — for (FVirtualTextureSpace::FUpdateContext const& Context : UpdateContexts)
2614   Вызывает Context.Space->ApplyUpdates(GraphBuilder, Context)
2616 Перебор — for (FVirtualTextureSpace::FUpdateContext const& Context : UpdateContexts)
2618   Вызывает Context.Space->EndUpdates(GraphBuilder, Context, ExternalAccessQueue)
2621 Перебор — for (TUniquePtr<FVirtualTextureSpace>& Space : Spaces)
2623   Если (Space.IsValid())
2625     Если (FAdaptiveVirtualTexture* AdaptiveVT = GetAdaptiveVirtualTexture(Space->GetID()))
2627       Вызывает AdaptiveVT->ApplyPageTableUpdates(this, GraphBuilder, ExternalAccessQueue)
2633 Вызывает ExternalAccessQueue.Submit(GraphBuilder)
2635 Вызывает Producers.NotifyRequestsCompleted()
2637 Операция — Frame++
```

<a id="sym-1546790"></a>

## FVirtualTextureSystem::AllocateResources

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2640 · function

```
void FVirtualTextureSystem::AllocateResources(FRDGBuilder & GraphBuilder)
```

AST · строки 2640–2653

```
2642 Вызывает LLM_SCOPE(ELLMTag::VirtualTextureSystem)
2643 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTextureAllocate, "VirtualTextureAllocate")
2644 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, VirtualTextureSystem_Update)
2646 Цикл — for (int32 ID = 0; ID < Spaces.Num(); ID++)
2648   Если (Spaces[ID])
2650     Вызывает Spaces[ID]->AllocateTextures(GraphBuilder)
```

<a id="sym-1546791"></a>

## FVirtualTextureSystem::GatherFeedbackRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2655 · function

```
void FVirtualTextureSystem::GatherFeedbackRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const FVirtualTextureUpdateSettings & Settings,const FVirtualTextureFeedback::FMapResult & FeedbackResult,FUniqueRequestList * MergedRequestList)
```

AST · строки 2655–2718

```
2657 Объявляет — FUniquePageList* MergedUniquePageList = Allocator.Create<FUniquePageList>();
2658 Вызывает MergedUniquePageList->Initialize()
2660 Если (Settings.bEnableFeedback)
2662   Объявляет — FFeedbackAnalysisParameters Parameters;
2663   Записывает в Parameters.FeedbackBuffer значение FeedbackResult.Data
2664   Записывает в Parameters.UniquePageList значение MergedUniquePageList
2665   Записывает в Parameters.FeedbackSize значение FeedbackResult.Size
2667   Вызывает FeedbackAnalysisTask(Parameters)
2670 Ветка препроцессора — #if WITH_EDITOR
2672   Если (PageRequestRecordHandle != ~0ull)
2674     Вызывает RecordPageRequests(MergedUniquePageList, PageRequestRecordBuffer)
2679 Если (PageRequestPlaybackBuffer.Num() > 0)
2681   Если (Settings.bEnablePlayback)
2683     Объявляет — float LevelBias = CVarVTPlaybackMipBias.GetValueOnRenderThread();
2684     Обновляет LevelBias операцией += с UTexture2D::GetGlobalMipMapLODBias()
2685     Если (Settings.PlaybackViewSize.X > 0 && Settings.PlaybackViewSize.Y > 0)
2687       Обновляет LevelBias операцией += с FMath::Log2(FMath::Max3((float)PageRequestCaptureResolution.X / (float)Settings.PlaybackViewSize.X, (float)PageRequestCaptureResolution.Y / (float)Settings.PlaybackViewSize.Y, 1.f))
2690     Объявляет — FAddRequestedTilesParameters Parameters;
2691     Записывает в Parameters.ViewLevelBias значение FMath::RoundToInt(FMath::Max(LevelBias, 0.f))
2692     Записывает в Parameters.RequestBuffer значение PageRequestPlaybackBuffer.GetData()
2693     Записывает в Parameters.NumRequests значение PageRequestPlaybackBuffer.Num()
2694     Записывает в Parameters.UniquePageList значение Allocator.Create<FUniquePageList>()
2695     Вызывает Parameters.UniquePageList->Initialize()
2697     Вызывает AddRequestedTilesTask(Parameters)
2698     Вызывает MergedUniquePageList->MergePages(Parameters.UniquePageList)
2701   Вызывает PageRequestPlaybackBuffer.Reset(0)
2702   Записывает в PageRequestCaptureResolution значение FIntPoint::ZeroValue
2706 Если (Settings.MaxGatherTime > 0)
2708   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_Sort)
2709   Вызывает MergedUniquePageList->SortPages()
2713 Объявляет — static uint32 PendingFrameDelay = 3u;
2714 Если (Frame >= PendingFrameDelay)
2716   Вызывает GatherRequests(MergedRequestList, MergedUniquePageList, Frame - PendingFrameDelay, Allocator, Settings)
```

<a id="sym-1546792"></a>

## FVirtualTextureSystem::GatherLockedTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2720 · function

```
void FVirtualTextureSystem::GatherLockedTileRequests(FUniqueRequestList * MergedRequestList)
```

AST · строки 2720–2761

```
2722 Перебор — for (const FVirtualTextureLocalTile& Tile : TilesToLock)
2724   Объявляет — const FVirtualTextureProducerHandle ProducerHandle = Tile.GetProducerHandle();
2725   Объявляет — const FVirtualTextureProducer* Producer = Producers.FindProducer(ProducerHandle);
2726   Вызывает checkSlow(TileLocks.IsLocked(Tile))
2727   Если (Producer)
2729     Объявляет — uint8 ProducerLayerMaskToLoad = 0u;
2730     Цикл — for (uint32 ProducerLayerIndex = 0u; ProducerLayerIndex < Producer->GetNumTextureLayers(); ++ProducerLayerIndex)
2732       Объявляет — uint32 GroupIndex = Producer->GetPhysicalGroupIndexForTextureLayer(ProducerLayerIndex);
2733       Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = Producer->GetPhysicalSpaceForPhysicalGroup(GroupIndex);
2734       Объявляет — FTexturePagePool& PagePool = PhysicalSpace->GetPagePool();
2735       Объявляет — const uint32 pAddress = PagePool.FindPageAddress(ProducerHandle, GroupIndex, Tile.Local_vAddress, Tile.Local_vLevel);
2736       Если (pAddress == ~0u)
2738         Обновляет ProducerLayerMaskToLoad операцией |= с (1u << ProducerLayerIndex)
2740       Иначе
2742         Вызывает PagePool.Lock(pAddress)
2746     Если (ProducerLayerMaskToLoad != 0u)
2748       Объявляет — const bool bStreamingRequest = Producer->GetVirtualTexture()->IsPageStreamed(Tile.Local_vLevel, Tile.Local_vAddress);
2749       Объявляет — EVTProducerPriority ProducerPriority = Producer->GetDescription().Priority;
2750       Объявляет — FVirtualTextureLocalTileRequest TileRequest(Tile, ProducerPriority, EVTInvalidatePriority::Normal);
2751       Объявляет — const uint16 LoadRequestIndex = MergedRequestList->LockLoadRequest(TileRequest, ProducerLayerMaskToLoad, bStreamingRequest);
2752       Если (LoadRequestIndex == 0xffff)
2755         Вызывает TilesToLockForNextFrame.Add(Tile)
2760 Вызывает TilesToLock.Reset()
```

<a id="sym-1546793"></a>

## FVirtualTextureSystem::GatherPackedTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2763 · function

```
void FVirtualTextureSystem::GatherPackedTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const FVirtualTextureUpdateSettings & Settings,FUniqueRequestList * MergedRequestList)
```

AST · строки 2763–2784

```
2765 Объявляет — TArray<uint32> PackedTiles;
2766 Если (RequestedPackedTiles.Num() > 0)
2768   Записывает в PackedTiles значение MoveTemp(RequestedPackedTiles)
2769   Вызывает RequestedPackedTiles.Reset()
2772 Если (PackedTiles.Num() > 0)
2776   Объявляет — FUniquePageList* RequestedPageList = Allocator.Create<FUniquePageList>();
2777   Вызывает RequestedPageList->Initialize()
2778   Перебор — for (uint32 Tile : PackedTiles)
2780     Вызывает RequestedPageList->Add(Tile, 0xffff)
2782   Вызывает GatherRequests(MergedRequestList, RequestedPageList, Frame, Allocator, Settings)
```

<a id="sym-1546794"></a>

## FVirtualTextureSystem::BeginUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2786 · function

```
void FVirtualTextureSystem::BeginUpdate(FRDGBuilder & GraphBuilder,FVirtualTextureUpdater * Updater)
```

AST · строки 2786–2823

```
2788 Если (CVarVTWaitBeforeUpdate.GetValueOnRenderThread())
2794   Вызывает FSceneRenderBuilder::WaitForAsyncDeleteTask()
2798 Записывает в bUpdating значение true
2800 Если (Updater->Settings.bEnableFeedback)
2802   Вызывает SCOPE_CYCLE_COUNTER(STAT_FeedbackMap)
2803   Записывает в Updater->FeedbackMapResult значение GVirtualTextureFeedback.Map(GraphBuilder.RHICmdList)
2806 Записывает в Updater->AsyncTask значение GraphBuilder.AddCommandListSetupTask([this, Updater, &Allocator = Updater->Allocator, Settings = Updater->Settings, FeedbackResult = Updater->FeedbackMapResult](FRHICommandList& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::GatherAndSubmitRequests); Updater->MergedRequestList = Allocator.Create<FUniqueRequestList>(Allocator); Updater->MergedRequestList->Initialize(); GatherFeedbackRequests(Allocator, Settings, FeedbackResult, Updater->MergedRequestList); GatherLockedTileRequests(Updater->MergedRequestList); GatherPackedTileRequests(Allocator, Settings, Updater->MergedRequestList); SubmitThrottledRequests(RHICmdList, Updater, EUpdatePhase::Begin); // Reset the request list for the gather in EndUpdate. const bool bResetContinousUpdates = false; Updater->MergedRequestList->Reset(bResetContinousUpdates); }, UE::Tasks::ETaskPriority::High, Updater->bAsyncTaskAllowed)
```

<a id="sym-1546795"></a>

## FVirtualTextureSystem::BeginUpdate::__anon14f8770f0302

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2807 · function

```
FVirtualTextureSystem::BeginUpdate::__anon14f8770f0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2807–2822

```
2806 Захват лямбды — [this, Updater, &Allocator = Updater->Allocator, Settings = Updater->Settings, FeedbackResult = Updater->FeedbackMapResult]
2808 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::GatherAndSubmitRequests)
2810 Записывает в Updater->MergedRequestList значение Allocator.Create<FUniqueRequestList>(Allocator)
2811 Вызывает Updater->MergedRequestList->Initialize()
2813 Вызывает GatherFeedbackRequests(Allocator, Settings, FeedbackResult, Updater->MergedRequestList)
2814 Вызывает GatherLockedTileRequests(Updater->MergedRequestList)
2815 Вызывает GatherPackedTileRequests(Allocator, Settings, Updater->MergedRequestList)
2816 Вызывает SubmitThrottledRequests(RHICmdList, Updater, EUpdatePhase::Begin)
2819 Объявляет — const bool bResetContinousUpdates = false;
2820 Вызывает Updater->MergedRequestList->Reset(bResetContinousUpdates)
```

<a id="sym-1546796"></a>

## FVirtualTextureSystem::CallPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2825 · function

```
void FVirtualTextureSystem::CallPendingCallbacks()
```

AST · строки 2825–2831

```
2827 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::CallPendingCallbacks)
2828 Вызывает SCOPE_CYCLE_COUNTER(STAT_VirtualTextureSystem_Update)
2829 Объявляет — UE::TScopeLock Lock(Mutex);
2830 Вызывает Producers.CallPendingCallbacks()
```

<a id="sym-1546797"></a>

## FVirtualTextureSystem::BeginUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2833 · function

```
TUniquePtr<FVirtualTextureUpdater> FVirtualTextureSystem::BeginUpdate(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,ISceneRenderer * SceneRenderer,const FVirtualTextureUpdateSettings & Settings)
```

AST · строки 2833–2937

```
2835 Вызывает check(IsInRenderingThread())
2836 Вызывает check(!bUpdating)
2837 Вызывает checkf(Producers.HasPendingCallbacks() == false, TEXT("FVirtualTextureSystem::CallPendingCallbacks(), called in UpdateAllPrimitiveSceneInfos(), must run before FVirtualTextureSystem::BeginUpdate()"))
2839 Вызывает AllocateResources(GraphBuilder)
2842 Если (!Settings.bEnablePageRequests)
2844   Возвращает {}
2847 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, VirtualTextureSystem_Update)
2848 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::BeginUpdate)
2849 Вызывает SCOPE_CYCLE_COUNTER(STAT_VirtualTextureSystem_Update)
2851 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTexture, "VirtualTextureBeginUpdate")
2855 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_UpdateAdaptiveAllocations)
2858 Записывает в GAdaptiveVirtualTextureMaxAllocationsOverride значение Settings.bSyncProduceAllTiles ? MAX_int32 : 0
2859 Цикл — for (int32 ID = 0; ID < AdaptiveVTs.Num(); ID++)
2861   Если (AdaptiveVTs[ID])
2863     Вызывает AdaptiveVTs[ID]->UpdateAllocations(this, GraphBuilder.RHICmdList, Frame)
2868 Вызывает FMaterialCacheVirtualTextureAllocator::Get().UpdateAllocations(GraphBuilder.RHICmdList, Frame)
2870 Если (bFlushCaches)
2872   Вызывает SCOPE_CYCLE_COUNTER(STAT_FlushCache)
2873   Вызывает INC_DWORD_STAT_BY(STAT_NumFlushCache, 1)
2875   Цикл — for (int32 i = 0; i < PhysicalSpaces.Num(); ++i)
2877     Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[i];
2878     Если (PhysicalSpace)
2880       Если (CVarVTProduceLockedTilesOnFlush.GetValueOnRenderThread())
2883         Объявляет — TSet<FVirtualTextureLocalTile> LockedTiles;
2884         Вызывает PhysicalSpace->GetPagePool().GetAllLockedPages(this, LockedTiles)
2885         Перебор — for (FVirtualTextureLocalTile LockedTile : LockedTiles)
2888           Вызывает AddOrMergeTileRequest(FVirtualTextureLocalTileRequest(LockedTile, EVTProducerPriority::Normal, EVTInvalidatePriority::Normal), MappedTilesToProduce)
2892       Вызывает PhysicalSpace->GetPagePool().EvictAllPages(this)
2896   Записывает в bFlushCaches значение false
2899 Вызывает DestroyPendingVirtualTextures(false)
2900 Вызывает ReleasePendingSpaces(false)
2902 Вызывает UpdateResidencyTracking()
2905 Если (AllocatedVTs.Num() == 0)
2907   Вызывает MappedTilesToProduce.Reset()
2908   Возвращает {}
2912 Объявляет — FScene* Scene = SceneRenderer != nullptr ? SceneRenderer->GetScene() : nullptr;
2913 Если (Scene != nullptr)
2917   Если (GVirtualTextureFeedback.CanMap(GraphBuilder.RHICmdList))
2920     Вызывает Scene->FlushDirtyRuntimeVirtualTextures()
2924 Объявляет — TUniquePtr<FVirtualTextureUpdater> Updater(new FVirtualTextureUpdater());
2925 Записывает в Updater->Settings значение Settings
2926 Записывает в Updater->FeatureLevel значение FeatureLevel
2927 Записывает в Updater->bAsyncTaskAllowed значение Settings.bEnableAsyncTasks
2928 Записывает в Updater->PageUploadBudgetRVT значение Settings.MaxRVTPageUploads
2929 Записывает в Updater->PageUploadBudgetSVT значение Settings.MaxSVTPageUploads
2931 Если (Updater->bAsyncTaskAllowed)
2933   Вызывает BeginUpdate(GraphBuilder, Updater.Get())
2936 Возвращает MoveTemp(Updater)
```

<a id="sym-1546798"></a>

## FVirtualTextureSystem::WaitForTasks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2939 · function

```
void FVirtualTextureSystem::WaitForTasks(FVirtualTextureUpdater * Updater)
```

AST · строки 2939–2959

```
2941 Если (!Updater)
2943   Завершает вызов без значения
2949 Записывает в GAsyncTaskEarlyOut значение true
2952 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_WaitTasks)
2953 Вызывает CSV_SCOPED_SET_WAIT_STAT(VirtualTexture)
2954 Вызывает Updater->AsyncTask.Wait()
2957 Записывает в bUpdating значение false
2958 Записывает в GAsyncTaskEarlyOut значение false
```

<a id="sym-1546799"></a>

## FVirtualTextureSystem::EndUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 2961 · function

```
void FVirtualTextureSystem::EndUpdate(FRDGBuilder & GraphBuilder,TUniquePtr<FVirtualTextureUpdater> && Updater,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2961–3014

```
2963 Вызывает check(IsInRenderingThread())
2965 Если (!Updater)
2967   Завершает вызов без значения
2970 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, VirtualTextureSystem_Update)
2971 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::EndUpdate)
2972 Вызывает SCOPE_CYCLE_COUNTER(STAT_VirtualTextureSystem_Update)
2974 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualTexture, "VirtualTextureEndUpdate")
2976 Если (Updater->bAsyncTaskAllowed)
2978   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessRequests_WaitTasks)
2979   Вызывает CSV_SCOPED_SET_WAIT_STAT(VirtualTexture)
2980   Вызывает Updater->AsyncTask.Wait()
2982 Иначе
2984   Вызывает BeginUpdate(GraphBuilder, Updater.Get())
2986 Записывает в bUpdating значение false
2988 Если (Updater->FeedbackMapResult.Data)
2990   Вызывает GVirtualTextureFeedback.Unmap(GraphBuilder.RHICmdList, Updater->FeedbackMapResult.MapHandle)
2994 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::GatherAndSubmitRequests)
2995 Объявляет — const bool bContinousUpdates = true;
2998 Если (Updater->bAsyncTaskAllowed)
3000   Вызывает GatherLockedTileRequests(Updater->MergedRequestList)
3001   Вызывает GatherPackedTileRequests(Updater->Allocator, Updater->Settings, Updater->MergedRequestList)
3004 Вызывает SubmitThrottledRequests(GraphBuilder.RHICmdList, Updater.Get(), EUpdatePhase::End)
3007 Вызывает GrowPhysicalPools()
3009 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3010   Вызывает UpdateCsvStats()
3013 Записывает в TilesToLock значение MoveTemp(TilesToLockForNextFrame)
```

<a id="sym-1546800"></a>

## FVirtualTextureSystem::Update

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3016 · function

```
void FVirtualTextureSystem::Update(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,ISceneRenderer * SceneRenderer,const FVirtualTextureUpdateSettings & InSettings)
```

AST · строки 3016–3027

```
3018 Вызывает CallPendingCallbacks()
3020 Объявляет — FVirtualTextureUpdateSettings Settings = InSettings;
3021 Вызывает Settings.EnableAsyncTasks(false)
3023 Объявляет — TUniquePtr<FVirtualTextureUpdater> Updater = BeginUpdate(GraphBuilder, FeatureLevel, SceneRenderer, Settings);
3024 Вызывает EndUpdate(GraphBuilder, MoveTemp(Updater), FeatureLevel)
3026 Вызывает FinalizeRequests(GraphBuilder, SceneRenderer)
```

<a id="sym-1546801"></a>

## FVirtualTextureSystem::ReleasePendingResources

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3029 · function

```
void FVirtualTextureSystem::ReleasePendingResources()
```

AST · строки 3029–3035

```
3031 Вызывает check(!bUpdating)
3032 Объявляет — UE::TScopeLock Lock(Mutex);
3033 Вызывает DestroyPendingVirtualTextures(true)
3034 Вызывает ReleasePendingSpaces(true)
```

<a id="sym-1546802"></a>

## FVirtualTextureSystem::GetGlobalMipBias

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3037 · function

```
FVector4f FVirtualTextureSystem::GetGlobalMipBias() const
```

AST · строки 3037–3052

```
3039 Объявляет — FVector4f MaxResidencyMipMapBias(EForceInit::ForceInitToZero);
3040 Цикл — for (int32 SpaceIndex = 0; SpaceIndex < PhysicalSpaces.Num(); ++SpaceIndex)
3042   Если (FVirtualTexturePhysicalSpace const* PhysicalSpace = PhysicalSpaces[SpaceIndex])
3044     Объявляет — const float ResidencyMipMapBias = PhysicalSpace->GetResidencyMipMapBias();
3045     Объявляет — const int32 GroupIndex = PhysicalSpace->GetDescriptionExt().ResidencyMipMapBiasGroup;
3046     Записывает в MaxResidencyMipMapBias[GroupIndex] значение FMath::Max(MaxResidencyMipMapBias[GroupIndex], ResidencyMipMapBias)
3050 Объявляет — const float GlobalBias = UTexture2D::GetGlobalMipMapLODBias();
3051 Возвращает MaxResidencyMipMapBias + FVector4f(GlobalBias, GlobalBias, GlobalBias, GlobalBias)
```

<a id="sym-1546803"></a>

## FVirtualTextureSystem::IsPendingRootPageMap

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3054 · function

```
bool FVirtualTextureSystem::IsPendingRootPageMap(IAllocatedVirtualTexture * AllocatedVT) const
```

AST · строки 3054–3058

```
3056 Объявляет — UE::TScopeLock Lock(Mutex);
3057 Возвращает AllocatedVT->bIsWaitingToMap
```

<a id="sym-1546804"></a>

## FVirtualTextureSystem::GetOnScreenMessages

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3062 · function

```
void FVirtualTextureSystem::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

AST · строки 3062–3091

```
3064 Если (NumAllocatedSpaces > VIRTUALTEXTURE_MAX_FEEDBACK_SPACES)
3067   Вызывает OutMessages.Add( FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::Format(LOCTEXT("VTSpacesOversubscribed", "Using {0} virtual texture spaces. Feedback is disabled for some virtual textures. Consider using r.VT.PageTableMode=0."), FText::AsNumber(NumAllocatedSpaces)))
3072 Если (CVarVTResidencyNotify.GetValueOnRenderThread() == 0)
3074   Завершает вызов без значения
3077 Цикл — for (int32 SpaceIndex = 0; SpaceIndex < PhysicalSpaces.Num(); ++SpaceIndex)
3079   Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[SpaceIndex];
3080   Если (PhysicalSpace != nullptr && Frame <= PhysicalSpace->GetLastFrameOversubscribed() + 60u)
3082     Объявляет — FString const& FormatString = PhysicalSpace->GetFormatString();
3083     Объявляет — const float MipBias = PhysicalSpace->GetResidencyMipMapBias();
3084     Объявляет — const int32 GroupIndex = PhysicalSpace->GetDescriptionExt().ResidencyMipMapBiasGroup;
3086     Вызывает OutMessages.Add( FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::Format(LOCTEXT("VTOversubscribed", "VT Pool [{0}] is oversubscribed. Setting MipBias {1} on Group {2}"), FText::FromString(FormatString), FText::AsNumber(MipBias), FText::AsNumber(GroupIndex)))
```

<a id="sym-1546805"></a>

## FVirtualTextureSystem::UpdateCsvStats

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3093 · function

```
void FVirtualTextureSystem::UpdateCsvStats()
```

AST · строки 3093–3119

```
3095 Ветка препроцессора — #if CSV_PROFILER_STATS
3096   Если (CVarVTCsvStats.GetValueOnRenderThread() == 0)
3098     Завершает вызов без значения
3101   Объявляет — float MaxResidencyMipMapBias = 0.f;
3102   Цикл — for (int32 SpaceIndex = 0; SpaceIndex < PhysicalSpaces.Num(); ++SpaceIndex)
3104     Объявляет — const FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[SpaceIndex];
3105     Если (PhysicalSpace != nullptr)
3107       Объявляет — const float ResidencyMipMapBias = PhysicalSpace->GetResidencyMipMapBias();
3108       Записывает в MaxResidencyMipMapBias значение FMath::Max(MaxResidencyMipMapBias, ResidencyMipMapBias)
3110       Если (CVarVTCsvStats.GetValueOnRenderThread() == 2)
3112         Вызывает PhysicalSpace->UpdateCsvStats()
3117   Вызывает CSV_CUSTOM_STAT(VirtualTexturing, ResidencyMipBias, MaxResidencyMipMapBias, ECsvCustomStatOp::Set)
```

<a id="sym-1546806"></a>

## FVirtualTextureSystem::DrawResidencyHud

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3121 · function

```
void FVirtualTextureSystem::DrawResidencyHud(UCanvas * InCanvas,APlayerController * InController)
```

AST · строки 3121–3177

```
3123 Если (CVarVTResidencyShow.GetValueOnGameThread() == 0)
3125   Завершает вызов без значения
3128 Объявляет — int32 NumGraphs = 0;
3129 Цикл — for (int32 SpaceIndex = 0; SpaceIndex < PhysicalSpaces.Num(); ++SpaceIndex)
3131   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[SpaceIndex];
3132   Если (PhysicalSpace)
3134     Операция — NumGraphs++
3138 Если (NumGraphs == 0)
3140   Завершает вызов без значения
3143 Объявляет — const FIntPoint GraphSize(250, 125);
3144 Объявляет — const FIntPoint BorderSize(25, 25);
3145 Объявляет — const FIntPoint GraphWithBorderSize = GraphSize + BorderSize * 2;
3147 Объявляет — const FIntPoint CanvasSize = FIntPoint(InCanvas->ClipX, InCanvas->ClipY);
3148 Объявляет — const int32 NumGraphsInRow = FMath::Max(CanvasSize.X / GraphWithBorderSize.X, 1);
3149 Объявляет — const int32 CanvasOffsetY = 90;
3151 Объявляет — int32 GraphIndex = 0;
3152 Цикл — for (int32 SpaceIndex = 0; SpaceIndex < PhysicalSpaces.Num(); ++SpaceIndex)
3154   Объявляет — FVirtualTexturePhysicalSpace* PhysicalSpace = PhysicalSpaces[SpaceIndex];
3155   Если (PhysicalSpace && PhysicalSpace->IsInitialized())
3157     Объявляет — int32 GraphX = GraphIndex % NumGraphsInRow;
3158     Объявляет — int32 GraphY = GraphIndex / NumGraphsInRow;
3160     Объявляет — FBox2D CanvasPosition;
3161     Записывает в CanvasPosition.Min.X значение GraphX * GraphWithBorderSize.X + BorderSize.X
3162     Записывает в CanvasPosition.Min.Y значение GraphY * GraphWithBorderSize.Y + BorderSize.Y + CanvasOffsetY
3163     Записывает в CanvasPosition.Max значение CanvasPosition.Min + GraphSize
3165     Если (CanvasPosition.Min.Y > CanvasSize.Y)
3168       Выходит из ближайшего цикла или switch — break;
3171     Объявляет — const bool bDrawKey = GraphIndex == 0;
3172     Вызывает PhysicalSpace->DrawResidencyGraph(InCanvas->Canvas, CanvasPosition, bDrawKey)
3174     Операция — GraphIndex++
```

<a id="sym-1546807"></a>

## FVirtualTextureSystem::SetRequestRecordBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3183 · function

```
void FVirtualTextureSystem::SetRequestRecordBuffer(uint64 Handle)
```

AST · строки 3183–3190

```
3185 Объявляет — UE::TScopeLock Lock(Mutex);
3186 Вызывает check(PageRequestRecordHandle == ~0ull && PageRequestRecordBuffer.Num() == 0)
3188 Записывает в PageRequestRecordHandle значение Handle
3189 Вызывает PageRequestRecordBuffer.Reset()
```

<a id="sym-1546808"></a>

## FVirtualTextureSystem::RecordPageRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3192 · function

```
void FVirtualTextureSystem::RecordPageRequests(FUniquePageList const * UniquePageList,TMap<uint64,uint32> & OutPages)
```

AST с фрагментами · строки 3192–3233

```
3194 Объявляет — const uint32 PageCount = UniquePageList->GetNum();
3196 Вызывает OutPages.Reset()
3197 Вызывает OutPages.Reserve(PageCount)
3199 Цикл — for (uint32 PageIndex = 0; PageIndex < PageCount; ++PageIndex)
3201   Объявляет — const uint32 PageId = UniquePageList->GetPage(PageIndex);
3202   Объявляет — const uint32 Count = UniquePageList->GetCount(PageIndex);
3204   Объявляет — const uint32 SpaceId = (PageId >> 28);
3205   Объявляет — const FVirtualTextureSpace* RESTRICT Space = GetSpace(SpaceId);
3206   Если (Space == nullptr)
3208     Переходит к следующей итерации — continue;
3211   Объявляет — const uint32 vLevelPlusFixedOffset = ((PageId >> 24) & 0x0f);
3212   Объявляет — const uint32 vLevel = FMath::Max<uint32>(vLevelPlusFixedOffset, UE::HLSL::VirtualTextureFeedbackBias) - UE::HLSL::VirtualTextureFeedbackBias;
3213   Объявляет — const uint32 vPageX = (PageId & 0xfff) << vLevel;
3214   Объявляет — const uint32 vPageY = ((PageId >> 12) & 0xfff) << vLevel;
3216   Объявляет — const uint32 vAddress = FMath::MortonCode2(vPageX) | (FMath::MortonCode2(vPageY) << 1);
3217   Объявляет — const FAllocatedVirtualTexture* RESTRICT AllocatedVT = Space->GetAllocator().Find(vAddress);
3218   Если (AllocatedVT == nullptr)
3220     Переходит к следующей итерации — continue;
3224   Объявляет — const uint32 PersistentHash = AllocatedVT->GetPersistentHash();
3226   Объявляет — const uint32 MaxLevel = AllocatedVT->GetMaxLevel() & 0x0f;
3227   Объявляет — const uint32 LocalAddress = (vAddress - AllocatedVT->GetVirtualAddress()) & 0xffffff;
3228   Объявляет — const uint64 ExportPageId = ((uint64)PersistentHash << 32) | ((uint64)MaxLevel << 28) | ((uint64)vLevelPlusFixedOffset << 24) | (uint64)LocalAddress;
3231   Обновляет OutPages.FindOrAdd(ExportPageId) операцией += с Count
```

<a id="sym-1546809"></a>

## FVirtualTextureSystem::GetRequestRecordBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3235 · function

```
uint64 FVirtualTextureSystem::GetRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

AST · строки 3235–3249

```
3237 Объявляет — UE::TScopeLock Lock(Mutex);
3239 Если (PageRequestRecordHandle == ~0ull)
3241   Возвращает ~0ull
3244 Объявляет — uint64 Ret = PageRequestRecordHandle;
3245 Записывает в OutRequestData значение MoveTemp(PageRequestRecordBuffer)
3246 Вызывает PageRequestRecordBuffer.Reset()
3247 Записывает в PageRequestRecordHandle значение ~0ull
3248 Возвращает Ret
```

<a id="sym-1546810"></a>

## FVirtualTextureSystem::PackRequestsToStream

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3251 · function

```
void FVirtualTextureSystem::PackRequestsToStream(TMap<uint64,uint32> const & InPageIdAndPriorities,TArray<uint32> & OutRequestStream)
```

AST · строки 3251–3323

```
3254 Операция — struct FPackedRequest { uint64 PageId; uint16 Priority; bool operator<(const FPackedRequest& Other) const { return PageId != Other.PageId ? PageId < Other.PageId : Priority > Other.Priority; } }
3265 Объявляет — TArray<FPackedRequest> Requests;
3266 Вызывает Requests.Reserve(InPageIdAndPriorities.Num())
3267 Перебор — for (const TPair<uint64, uint32>& Entry : InPageIdAndPriorities)
3269   Объявляет — uint16 Priority = (uint16)FMath::Min(Entry.Value, 0xffffu);
3270   Вызывает Requests.Add(FPackedRequest{ Entry.Key, Priority })
3272 Вызывает Requests.Sort()
3275 Объявляет — uint32 NumUniqueVirtualTextures = 0;
3277 Объявляет — uint32 PreviousVirtualTextureId = ~0u;
3278 Перебор — for (const FPackedRequest& Request : Requests)
3280   Объявляет — const uint32 VirtualTextureId = (uint32)(Request.PageId >> 32);
3281   Если (VirtualTextureId != PreviousVirtualTextureId)
3283     Операция — NumUniqueVirtualTextures++
3285   Записывает в PreviousVirtualTextureId значение VirtualTextureId
3296 Объявляет — const uint32 NumOutputDwords = NumUniqueVirtualTextures + Requests.Num() * 2;
3297 Вызывает OutRequestStream.SetNum(NumOutputDwords)
3299 Объявляет — uint32 WriteIndex = 0;
3300 Объявляет — uint32 PreviousVirtualTextureId = ~0u;
3301 Перебор — for (const FPackedRequest& Request : Requests)
3303   Объявляет — uint32 VirtualTextureId = (uint32)(Request.PageId >> 32);
3304   Если (WriteIndex == 0 || VirtualTextureId != PreviousVirtualTextureId)
3306     Записывает в OutRequestStream[WriteIndex++] значение VirtualTextureId
3308   Иначе
3311     Обновляет OutRequestStream[WriteIndex - 1] операцией |= с 1
3313   Записывает в PreviousVirtualTextureId значение VirtualTextureId
3315   Записывает в OutRequestStream[WriteIndex++] значение (uint32)(Request.PageId & 0xffffffff)
3318   Записывает в OutRequestStream[WriteIndex++] значение (uint32)(Request.Priority) << 16
3321 Вызывает check(WriteIndex == NumOutputDwords)
```

<a id="sym-1546811"></a>

## FVirtualTextureSystem::PackRequestsToStream::FPackedRequest::operator <

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3259 · function

```
bool FVirtualTextureSystem::PackRequestsToStream::FPackedRequest::operator <(const FPackedRequest & Other) const
```

AST · строки 3259–3262

```
3261 Возвращает PageId != Other.PageId ? PageId < Other.PageId : Priority > Other.Priority
```

<a id="sym-1546812"></a>

## FVirtualTextureSystem::RequestRecordedTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3327 · function

```
void FVirtualTextureSystem::RequestRecordedTiles(TArray<uint32> && InRequestStream,FIntPoint const & InCaptureResolution)
```

AST · строки 3327–3344

```
3329 Объявляет — UE::TScopeLock Lock(Mutex);
3331 Если (PageRequestPlaybackBuffer.Num() == 0)
3333   Записывает в PageRequestPlaybackBuffer значение MoveTemp(InRequestStream)
3335 Иначе
3337   Вызывает PageRequestPlaybackBuffer.Append(InRequestStream)
3342 Вызывает ensure(PageRequestCaptureResolution == FIntPoint::ZeroValue || PageRequestCaptureResolution == InCaptureResolution)
3343 Записывает в PageRequestCaptureResolution значение InCaptureResolution
```

<a id="sym-1546813"></a>

## FVirtualTextureSystem::AddRequestedTilesTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.cpp, строка 3346 · function

```
void FVirtualTextureSystem::AddRequestedTilesTask(const FAddRequestedTilesParameters & Parameters)
```

AST с фрагментами · строки 3346–3402

```
3348 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureSystem::AddRequestedTilesTask)
3350 Операция — FUniquePageList* RESTRICT RequestedPageList = Parameters.UniquePageList
3351 Объявляет — const uint32* RESTRICT Buffer = Parameters.RequestBuffer;
3352 Объявляет — const uint32 BufferSize = Parameters.NumRequests;
3353 Объявляет — const uint32 ViewLevelBias = Parameters.ViewLevelBias;
3355 Объявляет — uint32 Index = 0;
3356 Цикл с условием — while (Index < BufferSize)
3358   Объявляет — const uint32 PersistentHash = Buffer[Index++];
3360   Объявляет — IAllocatedVirtualTexture** AllocatedVTPtr = PersistentVTMap.Find(PersistentHash);
3361   Объявляет — IAllocatedVirtualTexture* AllocatedVT = AllocatedVTPtr != nullptr ? *AllocatedVTPtr : nullptr;
3364   Объявляет — bool bRepeat = true;
3365   Цикл с условием — while (bRepeat && Index + 1 < BufferSize)
3367     Объявляет — const uint32 PageRequest = Buffer[Index++];
3368     Объявляет — const uint32 PackedPriorityAndRepeat = Buffer[Index++];
3371     Записывает в bRepeat значение (PackedPriorityAndRepeat & 1u) != 0u
3373     Если (AllocatedVT == nullptr || AllocatedVT->GetSpaceID() >= VIRTUALTEXTURE_MAX_FEEDBACK_SPACES)
3375       Переходит к следующей итерации — continue;
3378     Объявляет — const uint32 SourceLevelPlusFixedOffset = (uint32)(PageRequest >> 24) & 0x0f;
3379     Объявляет — const uint32 SourceLevel = FMath::Max<uint32>(SourceLevelPlusFixedOffset, UE::HLSL::VirtualTextureFeedbackBias) - UE::HLSL::VirtualTextureFeedbackBias;
3380     Объявляет — const uint32 SourceMaxLevel = (uint32)(PageRequest >> 28) & 0x0f;
3381     Объявляет — const uint32 SourceLocalAddress = (uint32)(PageRequest & 0xffffff);
3384     Объявляет — const uint32 MaxLevel = AllocatedVT->GetMaxLevel();
3385     Объявляет — const uint32 TextureSizeBias = SourceMaxLevel > MaxLevel ? SourceMaxLevel - MaxLevel : 0;
3386     Объявляет — const uint32 Level = FMath::Clamp((int32)SourceLevel - (int32)TextureSizeBias + (int32)ViewLevelBias, 0, MaxLevel);
3388     Объявляет — const uint32 LocalAddress = SourceLocalAddress >> (TextureSizeBias * 2u);
3389     Объявляет — const uint32 BaseAddress = AllocatedVT->GetVirtualAddress();
3390     Объявляет — const uint32 Address = BaseAddress + LocalAddress;
3391     Объявляет — const uint32 PageX = FMath::ReverseMortonCode2(Address) >> Level;
3392     Объявляет — const uint32 PageY = FMath::ReverseMortonCode2(Address >> 1) >> Level;
3394     Объявляет — const uint32 SpaceId = AllocatedVT->GetSpaceID();
3396     Объявляет — const uint32 PageId = PageX | (PageY << 12) | ((Level + UE::HLSL::VirtualTextureFeedbackBias) << 24) | (SpaceId << 28);
3397     Объявляет — const uint32 Priority = PackedPriorityAndRepeat >> 16;
3399     Вызывает RequestedPageList->Add(PageId, Priority)
```

<a id="sym-1546814"></a>

## FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 40 · prototype

```
FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546729)

<a id="sym-1546815"></a>

## FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 41 · prototype

```
FVirtualTextureUpdateSettings::FVirtualTextureUpdateSettings(FViewFamilyInfo const & ViewFamily)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546730)

<a id="sym-1546816"></a>

## FVirtualTextureUpdateSettings::EnableThrottling

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 44 · function

```
FVirtualTextureUpdateSettings & FVirtualTextureUpdateSettings::EnableThrottling(bool bEnable)
```

Границы Ctags · строки 44–57

```
46 Если (!bEnable)
48   Записывает в bSyncProduceAllTiles значение true
49   Записывает в MaxRVTPageUploads значение 99999
50   Записывает в MaxSVTPageUploads значение 99999
51   Записывает в MaxPagesProduced значение 99999
52   Записывает в MaxGatherTime значение 0.0f
53   Записывает в MaxSubmitTime значение 0.0f
54   Записывает в MinSubmitAsyncEarlyOutTime значение 0.0f
56 Возвращает *this
```

<a id="sym-1546817"></a>

## FVirtualTextureUpdateSettings::EnableAsyncTasks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 60 · function

```
FVirtualTextureUpdateSettings & FVirtualTextureUpdateSettings::EnableAsyncTasks(bool bEnable=true)
```

Границы Ctags · строки 60–64

```
62 Записывает в bEnableAsyncTasks значение bEnable
63 Возвращает *this
```

<a id="sym-1546818"></a>

## FVirtualTextureUpdateSettings::EnablePageRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 67 · function

```
FVirtualTextureUpdateSettings & FVirtualTextureUpdateSettings::EnablePageRequests(bool bEnable=true)
```

Границы Ctags · строки 67–71

```
69 Записывает в bEnablePageRequests значение bEnable
70 Возвращает *this
```

<a id="sym-1546819"></a>

## FVirtualTextureUpdateSettings::EnableFeedback

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 74 · function

```
FVirtualTextureUpdateSettings & FVirtualTextureUpdateSettings::EnableFeedback(bool bEnable=true)
```

Границы Ctags · строки 74–79

```
76 Записывает в bEnableFeedback значение bEnable
77 Записывает в bEnableFeedbackProduce значение bEnable
78 Возвращает *this
```

<a id="sym-1546820"></a>

## FVirtualTextureUpdater::GetTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 102 · function

```
UE::Tasks::FTask FVirtualTextureUpdater::GetTask() const
```

AST · строки 102–105

```
104 Возвращает AsyncTask
```

<a id="sym-1546821"></a>

## FVirtualTextureSystem::Initialize

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 124 · prototype

```
void FVirtualTextureSystem::Initialize()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546732)

<a id="sym-1546822"></a>

## FVirtualTextureSystem::Shutdown

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 125 · prototype

```
void FVirtualTextureSystem::Shutdown()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546733)

<a id="sym-1546823"></a>

## FVirtualTextureSystem::Get

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 126 · prototype

```
FVirtualTextureSystem & FVirtualTextureSystem::Get()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546734)

<a id="sym-1546824"></a>

## FVirtualTextureSystem::GetFrame

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 128 · function

```
uint32 FVirtualTextureSystem::GetFrame() const
```

AST · строки 128–128

```
128 Возвращает Frame
```

<a id="sym-1546825"></a>

## FVirtualTextureSystem::Update

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 130 · prototype

```
void FVirtualTextureSystem::Update(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,ISceneRenderer * SceneRenderer,const FVirtualTextureUpdateSettings & Settings)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546800)

<a id="sym-1546826"></a>

## FVirtualTextureSystem::CallPendingCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 133 · prototype

```
void FVirtualTextureSystem::CallPendingCallbacks()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546796)

Комментарий исходника

```
Called in FSceneRenderer::UpdateScene, before FVirtualTextureSystem::BeginUpdate -- see comments there for more info
```

<a id="sym-1546827"></a>

## FVirtualTextureSystem::BeginUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 135 · prototype

```
TUniquePtr<FVirtualTextureUpdater> FVirtualTextureSystem::BeginUpdate(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,ISceneRenderer * SceneRenderer,const FVirtualTextureUpdateSettings & Settings)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546797)

<a id="sym-1546828"></a>

## FVirtualTextureSystem::WaitForTasks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 136 · prototype

```
void FVirtualTextureSystem::WaitForTasks(FVirtualTextureUpdater * Updater)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546798)

<a id="sym-1546829"></a>

## FVirtualTextureSystem::EndUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 137 · prototype

```
void FVirtualTextureSystem::EndUpdate(FRDGBuilder & GraphBuilder,TUniquePtr<FVirtualTextureUpdater> && Updater,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546799)

<a id="sym-1546830"></a>

## FVirtualTextureSystem::FinalizeRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 139 · prototype

```
void FVirtualTextureSystem::FinalizeRequests(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546789)

<a id="sym-1546831"></a>

## FVirtualTextureSystem::ReleasePendingResources

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 141 · prototype

```
void FVirtualTextureSystem::ReleasePendingResources()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546801)

<a id="sym-1546832"></a>

## FVirtualTextureSystem::AllocateVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 143 · prototype

```
IAllocatedVirtualTexture * FVirtualTextureSystem::AllocateVirtualTexture(FRHICommandListBase & RHICmdList,const FAllocatedVTDescription & Desc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546746)

<a id="sym-1546833"></a>

## FVirtualTextureSystem::DestroyVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 144 · prototype

```
void FVirtualTextureSystem::DestroyVirtualTexture(IAllocatedVirtualTexture * AllocatedVT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546747)

<a id="sym-1546834"></a>

## FVirtualTextureSystem::RegisterProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 146 · prototype

```
FVirtualTextureProducerHandle FVirtualTextureSystem::RegisterProducer(FRHICommandListBase & RHICmdList,const FVTProducerDescription & InDesc,IVirtualTexture * InProducer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546751)

<a id="sym-1546835"></a>

## FVirtualTextureSystem::ReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 147 · prototype

```
void FVirtualTextureSystem::ReleaseProducer(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546752)

<a id="sym-1546836"></a>

## FVirtualTextureSystem::TryReleaseProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 148 · prototype

```
bool FVirtualTextureSystem::TryReleaseProducer(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546753)

<a id="sym-1546837"></a>

## FVirtualTextureSystem::AddProducerDestroyedCallback

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 149 · prototype

```
void FVirtualTextureSystem::AddProducerDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546754)

<a id="sym-1546838"></a>

## FVirtualTextureSystem::RemoveAllProducerDestroyedCallbacks

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 150 · prototype

```
uint32 FVirtualTextureSystem::RemoveAllProducerDestroyedCallbacks(const void * Baton)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546755)

<a id="sym-1546839"></a>

## FVirtualTextureSystem::AllocateAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 152 · prototype

```
IAdaptiveVirtualTexture * FVirtualTextureSystem::AllocateAdaptiveVirtualTexture(FRHICommandListBase & RHICmdList,const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546749)

<a id="sym-1546840"></a>

## FVirtualTextureSystem::DestroyAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 153 · prototype

```
void FVirtualTextureSystem::DestroyAdaptiveVirtualTexture(IAdaptiveVirtualTexture * AdaptiveVT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546750)

<a id="sym-1546841"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 155 · prototype

```
void FVirtualTextureSystem::RequestTiles(const FVector2D & InScreenSpaceSize,int32 InMipLevel=-1)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546768)

<a id="sym-1546842"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 156 · prototype

```
void FVirtualTextureSystem::RequestTiles(const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InScreenSpaceSize,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546769)

<a id="sym-1546843"></a>

## FVirtualTextureSystem::RequestTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 169 · prototype

```
void FVirtualTextureSystem::RequestTiles(IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel=-1)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546771)

Комментарий исходника

```
Helper function to request loading of tiles for a virtual texture that will be displayed in the UI. 
It will request only the tiles that will be visible after clipping to the provided viewport.
@param AllocatedVT			The virtual texture.
@param InScreenSpaceSize		Size on screen at which the texture is to be displayed.
@param InViewportPosition	Position in the viewport where the texture will be displayed.
@param InViewportSize		Size of the viewport.
@param InUV0					UV coordinate to use for the top left corner of the texture.
@param InUV1					UV coordinate to use for the bottom right corner of the texture.
@param InMipLevel [optional] Specific mip level to fetch tiles for.
```

<a id="sym-1546844"></a>

## FVirtualTextureSystem::LoadPendingTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 171 · prototype

```
void FVirtualTextureSystem::LoadPendingTiles(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546772)

<a id="sym-1546845"></a>

## FVirtualTextureSystem::SetMipLevelToLock

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 173 · prototype

```
void FVirtualTextureSystem::SetMipLevelToLock(FVirtualTextureProducerHandle ProducerHandle,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546774)

<a id="sym-1546846"></a>

## FVirtualTextureSystem::SetRequestRecordBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 176 · prototype

```
void FVirtualTextureSystem::SetRequestRecordBuffer(uint64 Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546807)

<a id="sym-1546847"></a>

## FVirtualTextureSystem::GetRequestRecordBuffer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 177 · prototype

```
uint64 FVirtualTextureSystem::GetRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546809)

<a id="sym-1546848"></a>

## FVirtualTextureSystem::PackRequestsToStream

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 178 · prototype

```
void FVirtualTextureSystem::PackRequestsToStream(TMap<uint64,uint32> const & InPageIdAndPriorities,TArray<uint32> & OutRequestStream)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546810)

<a id="sym-1546849"></a>

## FVirtualTextureSystem::RequestRecordedTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 180 · prototype

```
void FVirtualTextureSystem::RequestRecordedTiles(TArray<uint32> && InRequestStream,FIntPoint const & InCaptureResolution)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546812)

<a id="sym-1546850"></a>

## FVirtualTextureSystem::FlushCache

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 182 · prototype

```
void FVirtualTextureSystem::FlushCache()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546739)

<a id="sym-1546851"></a>

## FVirtualTextureSystem::FlushCache

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 183 · prototype

```
void FVirtualTextureSystem::FlushCache(FVirtualTextureProducerHandle const & ProducerHandle,int32 SpaceID,FIntRect const & TextureRegion,uint32 MaxLevelToEvict,uint32 MaxAgeToKeepMapped,EVTInvalidatePriority InvalidatePriority)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546740)

<a id="sym-1546852"></a>

## FVirtualTextureSystem::GetGlobalMipBias

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 185 · prototype

```
FVector4f FVirtualTextureSystem::GetGlobalMipBias() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546802)

<a id="sym-1546853"></a>

## FVirtualTextureSystem::IsPendingRootPageMap

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 187 · prototype

```
bool FVirtualTextureSystem::IsPendingRootPageMap(IAllocatedVirtualTexture * AllocatedVT) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546803)

<a id="sym-1546854"></a>

## FVirtualTextureSystem::HasAllocatedVirtualTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 189 · function

```
bool FVirtualTextureSystem::HasAllocatedVirtualTextures() const
```

AST · строки 189–189

```
189 Возвращает AllocatedVTs.Num() > 0
```

<a id="sym-1546855"></a>

## FVirtualTextureSystem::GetFinestSampledMipInLastNFrames

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 196 · prototype

```
uint8 FVirtualTextureSystem::GetFinestSampledMipInLastNFrames(const FAllocatedVirtualTexture * AllocatedVT,uint32 FrameWindow) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546780)

Комментарий исходника

```
Returns the finest (lowest index) mip level at which the given AllocatedVT was sampled
within the last FrameWindow frames, or 0xFF if no tracking data is available within that window.
Only producers registered with bTrackSamplingHistory contribute.
```

<a id="sym-1546856"></a>

## FVirtualTextureSystem::FVirtualTextureSystem

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 211 · prototype

```
FVirtualTextureSystem::FVirtualTextureSystem()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546735)

<a id="sym-1546857"></a>

## FVirtualTextureSystem::~FVirtualTextureSystem

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 212 · prototype

```
FVirtualTextureSystem::~FVirtualTextureSystem()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546737)

<a id="sym-1546858"></a>

## FVirtualTextureSystem::AcquireSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 214 · prototype

```
FVirtualTextureSpace * FVirtualTextureSystem::AcquireSpace(FRHICommandListBase & RHICmdList,const FVTSpaceDescription & InDesc,uint8 InForceSpaceID,FAllocatedVirtualTexture * AllocatedVT)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546757)

<a id="sym-1546859"></a>

## FVirtualTextureSystem::ReleaseSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 215 · prototype

```
void FVirtualTextureSystem::ReleaseSpace(FVirtualTextureSpace * Space)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546758)

<a id="sym-1546860"></a>

## FVirtualTextureSystem::FindProducer

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 217 · prototype

```
FVirtualTextureProducer * FVirtualTextureSystem::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546756)

<a id="sym-1546861"></a>

## FVirtualTextureSystem::AcquirePhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 218 · prototype

```
FVirtualTexturePhysicalSpace * FVirtualTextureSystem::AcquirePhysicalSpace(FRHICommandListBase & RHICmdList,const FVTPhysicalSpaceDescription & InDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546761)

<a id="sym-1546862"></a>

## FVirtualTextureSystem::GetSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 220 · function

```
FVirtualTextureSpace * FVirtualTextureSystem::GetSpace(int32 ID) const
```

AST · строки 220–220

```
220 Возвращает Spaces.IsValidIndex(ID) ? Spaces[ID].Get() : nullptr
```

<a id="sym-1546863"></a>

## FVirtualTextureSystem::GetAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 221 · function

```
FAdaptiveVirtualTexture * FVirtualTextureSystem::GetAdaptiveVirtualTexture(int32 ID) const
```

AST · строки 221–221

```
221 Возвращает AdaptiveVTs.IsValidIndex(ID) ? AdaptiveVTs[ID] : nullptr
```

<a id="sym-1546864"></a>

## FVirtualTextureSystem::GetPhysicalSpace

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 222 · function

```
FVirtualTexturePhysicalSpace * FVirtualTextureSystem::GetPhysicalSpace(uint32 ID) const
```

AST · строки 222–222

```
222 Возвращает PhysicalSpaces.IsValidIndex(ID) ? PhysicalSpaces[ID] : nullptr
```

<a id="sym-1546865"></a>

## FVirtualTextureSystem::LockTile

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 224 · prototype

```
void FVirtualTextureSystem::LockTile(const FVirtualTextureLocalTile & Tile)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546763)

<a id="sym-1546866"></a>

## FVirtualTextureSystem::UnlockTile

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 225 · prototype

```
void FVirtualTextureSystem::UnlockTile(const FVirtualTextureLocalTile & Tile,const FVirtualTextureProducer * Producer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546765)

<a id="sym-1546867"></a>

## FVirtualTextureSystem::ForceUnlockAllTiles

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 226 · prototype

```
void FVirtualTextureSystem::ForceUnlockAllTiles(const FVirtualTextureProducerHandle & ProducerHandle,const FVirtualTextureProducer * Producer)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546766)

<a id="sym-1546868"></a>

## FVirtualTextureSystem::BeginUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 228 · prototype

```
void FVirtualTextureSystem::BeginUpdate(FRDGBuilder & GraphBuilder,FVirtualTextureUpdater * Updater)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546794)

<a id="sym-1546869"></a>

## FVirtualTextureSystem::AllocateResources

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 230 · prototype

```
void FVirtualTextureSystem::AllocateResources(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546790)

<a id="sym-1546870"></a>

## FVirtualTextureSystem::DestroyPendingVirtualTextures

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 231 · prototype

```
void FVirtualTextureSystem::DestroyPendingVirtualTextures(bool bForceDestroyAll)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546748)

<a id="sym-1546871"></a>

## FVirtualTextureSystem::ReleasePendingSpaces

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 232 · prototype

```
void FVirtualTextureSystem::ReleasePendingSpaces(bool bForceDestroyAll)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546762)

<a id="sym-1546872"></a>

## FVirtualTextureSystem::RequestTilesForRegionInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 234 · prototype

```
void FVirtualTextureSystem::RequestTilesForRegionInternal(const IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546776)

<a id="sym-1546873"></a>

## FVirtualTextureSystem::RequestTilesInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 235 · prototype

```
void FVirtualTextureSystem::RequestTilesInternal(const IAllocatedVirtualTexture * AllocatedVT,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546773)

<a id="sym-1546874"></a>

## FVirtualTextureSystem::RequestTilesInternal

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 236 · prototype

```
void FVirtualTextureSystem::RequestTilesInternal(const IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,int32 InMipLevel)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546770)

<a id="sym-1546875"></a>

## FVirtualTextureSystem::SubmitRequestsFromLocalTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 238 · prototype

```
int32 FVirtualTextureSystem::SubmitRequestsFromLocalTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,FRHICommandList & RHICmdList,TSet<FVirtualTextureLocalTileRequest> & OutDeferredTileRequests,const TSet<FVirtualTextureLocalTileRequest> & LocalTileRequests,EVTProducePageFlags Flags,ERHIFeatureLevel::Type FeatureLevel,uint32 MaxRequestsToProduce)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546786)

<a id="sym-1546876"></a>

## FVirtualTextureSystem::SortLocalTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 239 · prototype

```
TArrayView<FVTLocalTilePriorityAndIndex> FVirtualTextureSystem::SortLocalTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const TConstArrayView<FVirtualTextureLocalTileRequest> & InLocalTileRequests)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546785)

<a id="sym-1546877"></a>

## FVirtualTextureSystem::GatherFeedbackRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 241 · prototype

```
void FVirtualTextureSystem::GatherFeedbackRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const FVirtualTextureUpdateSettings & Settings,const FVirtualTextureFeedback::FMapResult & FeedbackResult,FUniqueRequestList * MergedRequestList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546791)

<a id="sym-1546878"></a>

## FVirtualTextureSystem::GatherLockedTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 242 · prototype

```
void FVirtualTextureSystem::GatherLockedTileRequests(FUniqueRequestList * MergedRequestList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546792)

<a id="sym-1546879"></a>

## FVirtualTextureSystem::GatherPackedTileRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 243 · prototype

```
void FVirtualTextureSystem::GatherPackedTileRequests(FConcurrentLinearBulkObjectAllocator & Allocator,const FVirtualTextureUpdateSettings & Settings,FUniqueRequestList * MergedRequestList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546793)

<a id="sym-1546880"></a>

## FVirtualTextureSystem::SubmitThrottledRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 251 · prototype

```
void FVirtualTextureSystem::SubmitThrottledRequests(FRHICommandList & RHICmdList,FVirtualTextureUpdater * Updater,EUpdatePhase UpdatePhase)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546787)

<a id="sym-1546881"></a>

## FVirtualTextureSystem::SubmitRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 252 · prototype

```
void FVirtualTextureSystem::SubmitRequests(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FConcurrentLinearBulkObjectAllocator & Allocator,FVirtualTextureUpdateSettings const & Settings,FUniqueRequestList * RequestList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546788)

<a id="sym-1546882"></a>

## FVirtualTextureSystem::GatherRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 254 · prototype

```
void FVirtualTextureSystem::GatherRequests(FUniqueRequestList * MergedRequestList,const FUniquePageList * UniquePageList,uint32 FrameRequested,FConcurrentLinearBulkObjectAllocator & Allocator,FVirtualTextureUpdateSettings const & Settings)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546778)

<a id="sym-1546883"></a>

## FVirtualTextureSystem::AddPageUpdate

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 256 · prototype

```
void FVirtualTextureSystem::AddPageUpdate(uint32 PhysicalSpaceID,uint16 pAddress,uint8 vLevelOffset,uint32 CurrentFrame)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546779)

<a id="sym-1546884"></a>

## FVirtualTextureSystem::FeedbackAnalysisTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 258 · prototype

```
void FVirtualTextureSystem::FeedbackAnalysisTask(const FFeedbackAnalysisParameters & Parameters)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546777)

<a id="sym-1546885"></a>

## FVirtualTextureSystem::AddRequestedTilesTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 259 · prototype

```
void FVirtualTextureSystem::AddRequestedTilesTask(const FAddRequestedTilesParameters & Parameters)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546813)

<a id="sym-1546886"></a>

## FVirtualTextureSystem::GatherRequestsTask

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 260 · prototype

```
void FVirtualTextureSystem::GatherRequestsTask(const FGatherRequestsParameters & Parameters)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546781)

<a id="sym-1546887"></a>

## FVirtualTextureSystem::GetContinuousUpdatesToProduce

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 262 · prototype

```
void FVirtualTextureSystem::GetContinuousUpdatesToProduce(FUniqueRequestList const * RequestList,int32 MaxTilesToProduce,int32 MaxContinuousUpdates)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546782)

<a id="sym-1546888"></a>

## FVirtualTextureSystem::UpdateResidencyTracking

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 264 · prototype

```
void FVirtualTextureSystem::UpdateResidencyTracking() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546783)

<a id="sym-1546889"></a>

## FVirtualTextureSystem::GrowPhysicalPools

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 265 · prototype

```
void FVirtualTextureSystem::GrowPhysicalPools() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546784)

<a id="sym-1546890"></a>

## FVirtualTextureSystem::RecordPageRequests

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 268 · prototype

```
void FVirtualTextureSystem::RecordPageRequests(FUniquePageList const * UniquePageList,TMap<uint64,uint32> & OutPages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546808)

<a id="sym-1546891"></a>

## FVirtualTextureSystem::FlushCachesFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 293 · prototype

```
void FVirtualTextureSystem::FlushCachesFromConsole()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546738)

<a id="sym-1546892"></a>

## FVirtualTextureSystem::DumpFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 296 · prototype

```
void FVirtualTextureSystem::DumpFromConsole()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546741)

<a id="sym-1546893"></a>

## FVirtualTextureSystem::ListPhysicalPoolsFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 299 · prototype

```
void FVirtualTextureSystem::ListPhysicalPoolsFromConsole()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546742)

<a id="sym-1546894"></a>

## FVirtualTextureSystem::DumpPoolUsageFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 302 · prototype

```
void FVirtualTextureSystem::DumpPoolUsageFromConsole()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546743)

<a id="sym-1546895"></a>

## FVirtualTextureSystem::SaveAllocatorImagesFromConsole

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 306 · prototype

```
void FVirtualTextureSystem::SaveAllocatorImagesFromConsole()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546745)

<a id="sym-1546896"></a>

## FVirtualTextureSystem::GetOnScreenMessages

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 329 · prototype

```
void FVirtualTextureSystem::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546804)

<a id="sym-1546897"></a>

## FVirtualTextureSystem::DrawResidencyHud

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 331 · prototype

```
void FVirtualTextureSystem::DrawResidencyHud(class UCanvas *,class APlayerController *)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546806)

<a id="sym-1546898"></a>

## FVirtualTextureSystem::UpdateCsvStats

Source/Runtime/Renderer/Private/VT/VirtualTextureSystem.h, строка 333 · prototype

```
void FVirtualTextureSystem::UpdateCsvStats()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546805)

<a id="sym-1546899"></a>

## FCalculateShadingRateImageCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 73 · prototype

```
FCalculateShadingRateImageCS::DECLARE_GLOBAL_SHADER(FCalculateShadingRateImageCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546900"></a>

## FCalculateShadingRateImageCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 74 · prototype

```
FCalculateShadingRateImageCS::SHADER_USE_PARAMETER_STRUCT(FCalculateShadingRateImageCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546901"></a>

## FCalculateShadingRateImageCS::SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 85 · function

```
FParameters, FCalculateShadingRateImageCS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D<float>,LuminanceTexture)
```

Границы Ctags · строки 85–108

```
97 Объявляет — FPermutationDomain PermutationDomain(Parameters.PermutationId);
99 Объявляет — const bool bHardwareVRS = FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading(Parameters.Platform) && PermutationDomain.Get<FOutputHardwareImage>();
100 Объявляет — const bool bSoftwareVRS = PermutationDomain.Get<FOutputSoftwareImage>();
102 Если (bSoftwareVRS && !IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM6))
104   Возвращает false
107 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && (bHardwareVRS || bSoftwareVRS)
```

<a id="sym-1546902"></a>

## FCalculateShadingRateImageCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 110 · function

```
void FCalculateShadingRateImageCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 110–115

```
112 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
113 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_X"), ThreadGroupSizeX)
114 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_Y"), ThreadGroupSizeY)
```

<a id="sym-1546903"></a>

## FCalculateShadingRateImageCS::InitParameters

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 117 · function

```
void FCalculateShadingRateImageCS::InitParameters(FParameters & Parameters,FRDGTextureRef Luminance,const FIntRect & ViewRect,bool bIsHDR10,FRDGTextureUAV * HardwareShadingRateImage,FRDGTextureUAV * SoftwareShadingRateImage)
```

AST · строки 117–135

```
125 Записывает в Parameters.LuminanceTexture значение Luminance
126 Записывает в Parameters.LuminanceSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
127 Записывает в Parameters.ViewRect значение FVector4f(ViewRect.Min.X, ViewRect.Min.Y, ViewRect.Max.X, ViewRect.Max.Y)
128 Объявляет — const float cEdgeThresholdCorrectionValue = bIsHDR10 ? CVarCAS_HDR10CorrectionMultiplier.GetValueOnRenderThread() : 1.0;
129 Записывает в Parameters.EdgeThreshold значение cEdgeThresholdCorrectionValue * CVarCASEdgeThreshold.GetValueOnRenderThread()
130 Записывает в Parameters.ConservativeEdgeThreshold значение cEdgeThresholdCorrectionValue * CVarCASConservativeEdgeThreshold.GetValueOnRenderThread()
131 Объявляет — const FIntPoint LuminanceExtent = Luminance->Desc.Extent;
132 Записывает в Parameters.InvLuminanceTextureSize значение FVector2f(1.0f / LuminanceExtent.X, 1.0f / LuminanceExtent.Y)
133 Записывает в Parameters.HardwareShadingRateImage значение HardwareShadingRateImage
134 Записывает в Parameters.SoftwareShadingRateImage значение SoftwareShadingRateImage
```

<a id="sym-1546904"></a>

## FRescaleVariableRateShadingCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 142 · prototype

```
FRescaleVariableRateShadingCS::DECLARE_GLOBAL_SHADER(FRescaleVariableRateShadingCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546905"></a>

## FRescaleVariableRateShadingCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 143 · prototype

```
FRescaleVariableRateShadingCS::SHADER_USE_PARAMETER_STRUCT(FRescaleVariableRateShadingCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546906"></a>

## FRescaleVariableRateShadingCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 147 · function

```
bool FRescaleVariableRateShadingCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1546907"></a>

## FRescaleVariableRateShadingCS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 153 · function

```
FParameters, FRescaleVariableRateShadingCS::SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Границы Ctags · строки 153–170

```
168 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
169 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE"), ThreadGroupSize)
```

<a id="sym-1546908"></a>

## FRescaleVariableRateShadingCS::InitParameters

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 172 · function

```
void FRescaleVariableRateShadingCS::InitParameters(FParameters & Parameters,const FMinimalSceneTextures & SceneTextures,const FViewInfo & ViewInfo,FRDGTextureRef InputSRITexture,FVector2f InputSRIDimensions,FVector2f ScaledSRIDimensions,FVector2f TextureDimensions,FVector2f ScaledUVOffset,float DynamicResolutionScale,FRDGTextureUAVRef ScaledSRIUAV,FRDGTextureUAVRef ScaledConservateSRIUAV)
```

AST · строки 172–196

```
185 Записывает в Parameters.SceneTextures значение SceneTextures.UniformBuffer
186 Записывает в Parameters.View значение ViewInfo.GetShaderParameters()
187 Записывает в Parameters.InputSRITexture значение InputSRITexture
188 Записывает в Parameters.TextureDimensions значение TextureDimensions
189 Записывает в Parameters.InvTextureDimensions значение FVector2f(1.0f / TextureDimensions.X, 1.0f / TextureDimensions.Y)
190 Записывает в Parameters.InputSRIDimensions значение InputSRIDimensions
191 Записывает в Parameters.ScaledSRIDimensions значение ScaledSRIDimensions
192 Записывает в Parameters.ScaledUVOffset значение ScaledUVOffset
193 Записывает в Parameters.InvDynamicResolutionScale значение 1.0f / DynamicResolutionScale
194 Записывает в Parameters.ScaledSRITexture значение ScaledSRIUAV
195 Записывает в Parameters.ScaledConservativeSRITexture значение ScaledConservateSRIUAV
```

<a id="sym-1546909"></a>

## ESRITextureType::IsInBounds

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 214 · function

```
bool ESRITextureType::IsInBounds(int32 TypeAsInt)
```

AST · строки 214–217

```
216 Возвращает TypeAsInt >= 0 && TypeAsInt < ESRITextureType::Num
```

<a id="sym-1546910"></a>

## ESRITextureType::IsInBounds

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 218 · function

```
bool ESRITextureType::IsInBounds(ESRITextureType::Type TextureType)
```

AST · строки 218–221

```
220 Возвращает IsInBounds(static_cast<int32>(TextureType))
```

<a id="sym-1546911"></a>

## ESRITextureType::IsValidShadingRateTexture

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 222 · function

```
bool ESRITextureType::IsValidShadingRateTexture(int32 TextureType)
```

AST · строки 222–225

```
224 Возвращает IsInBounds(TextureType) && TextureType != ESRITextureType::None && TextureType != ESRITextureType::ConstructedSRI
```

<a id="sym-1546912"></a>

## ESRITextureType::IsValidShadingRateTexture

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 226 · function

```
bool ESRITextureType::IsValidShadingRateTexture(ESRITextureType::Type TextureType)
```

AST · строки 226–229

```
228 Возвращает IsValidShadingRateTexture(static_cast<int32>(TextureType))
```

<a id="sym-1546913"></a>

## ESRITextureType::GetTextureType

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 230 · function

```
ESRITextureType::Type ESRITextureType::GetTextureType(FVariableRateShadingImageManager::EVRSImageType ImageType)
```

AST · строки 230–233

```
232 Возвращает static_cast<ESRITextureType::Type>(ImageType)
```

<a id="sym-1546914"></a>

## ESRIPreviewType::GetName

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 252 · function

```
const TCHAR * ESRIPreviewType::GetName(Type PreviewType)
```

AST · строки 252–260

```
254 Если (PreviewType >= Off && PreviewType < Num)
256   Возвращает Names[static_cast<int32>(PreviewType)]
259 Возвращает TEXT("Invalid Type")
```

<a id="sym-1546915"></a>

## GetFullPostProcessOutputRect

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 263 · function

```
FIntRect GetFullPostProcessOutputRect(const FSceneViewFamily & ViewFamily)
```

AST · строки 263–285

```
266 Объявляет — FIntRect FullLuminanceViewRect = FIntRect(0,0,0,0);
267 Объявляет — int32 NumViews = ViewFamily.Views.Num();
269 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ViewIndex++)
271   Объявляет — const FSceneView* View = ViewFamily.Views[ViewIndex];
272   Вызывает check(View->bIsViewInfo)
274   Если (ViewIndex == 0)
276     Записывает в FullLuminanceViewRect значение static_cast<const FViewInfo*>(View)->PrevViewInfo.LuminanceViewRectHistory
278   Иначе
280     Вызывает FullLuminanceViewRect.Union(static_cast<const FViewInfo*>(View)->PrevViewInfo.LuminanceViewRectHistory)
284 Возвращает FullLuminanceViewRect
```

<a id="sym-1546916"></a>

## FCASImageData::Get

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 297 · function

```
const FCASImageData & FCASImageData::Get(FRDGBuilder & GraphBuilder)
```

Границы Ctags · строки 297–302

```
299 Объявляет — const FCASImageData* CASImageData = GraphBuilder.Blackboard.Get<FCASImageData>();
300 Вызывает checkf(CASImageData, TEXT("FCASImageData was unexpectedly not initialized."))
301 Возвращает *CASImageData
```

<a id="sym-1546917"></a>

## FCASImageData::IsInitialized

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 303 · function

```
const bool FCASImageData::IsInitialized(FRDGBuilder & GraphBuilder)
```

AST · строки 303–307

```
305 Объявляет — const FCASImageData* CASImageData = GraphBuilder.Blackboard.Get<FCASImageData>();
306 Возвращает CASImageData != nullptr
```

<a id="sym-1546918"></a>

## FCASImageData::Create

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 308 · function

```
void FCASImageData::Create(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,bool bCreateHardwareImages,bool bCreateSoftwareImages)
```

AST · строки 308–339

```
310 Если (bCreateHardwareImages)
312   Цикл — for (int Index = 0; Index < ViewFamily.Views.Num(); Index++)
314     Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(ViewFamily.Views[Index]);
315     Объявляет — FIntRect LuminanceRect = ViewInfo->PrevViewInfo.LuminanceViewRectHistory;
316     Объявляет — FRDGTextureDesc ConstructedSRIDesc = CreateSRIDesc(ViewFamily, false, LuminanceRect, false);
317     Вызывает HardwareImages.ConstructedSRIArray.Add(GraphBuilder.CreateTexture(ConstructedSRIDesc, ShadingRateTextureName))
320   Объявляет — FRDGTextureDesc ScaledSRIDesc = CreateSRIDesc(ViewFamily, true, FIntRect(), false);
321   Записывает в HardwareImages.ScaledSRI значение GraphBuilder.CreateTexture(ScaledSRIDesc, ScaledShadingRateTextureName)
322   Записывает в HardwareImages.ScaledConservativeSRI значение GraphBuilder.CreateTexture(ScaledSRIDesc, ScaledConservativeShadingRateTextureName)
325 Если (bCreateSoftwareImages)
327   Цикл — for (int Index = 0; Index < ViewFamily.Views.Num(); Index++)
329     Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(ViewFamily.Views[Index]);
330     Объявляет — FIntRect LuminanceRect = ViewInfo->PrevViewInfo.LuminanceViewRectHistory;
331     Объявляет — FRDGTextureDesc ConstructedSRIDesc = CreateSRIDesc(ViewFamily, false, LuminanceRect, true);
332     Вызывает SoftwareImages.ConstructedSRIArray.Add(GraphBuilder.CreateTexture(ConstructedSRIDesc, SoftwareShadingRateTextureName))
335   Объявляет — FRDGTextureDesc ScaledSRIDesc = CreateSRIDesc(ViewFamily, true, FIntRect(), true);
336   Записывает в SoftwareImages.ScaledSRI значение GraphBuilder.CreateTexture(ScaledSRIDesc, SoftwareScaledShadingRateTextureName)
337   Записывает в SoftwareImages.ScaledConservativeSRI значение GraphBuilder.CreateTexture(ScaledSRIDesc, SoftwareScaledConservativeShadingRateTextureName)
```

<a id="sym-1546919"></a>

## FCASImageData::CreateSRIDesc

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 352 · function

```
FRDGTextureDesc FCASImageData::CreateSRIDesc(const FSceneViewFamily & ViewFamily,bool bIsForDynResScaled,FIntRect PostProcessViewRect,bool bSoftwareVRS)
```

AST · строки 352–371

```
354 Если (bIsForDynResScaled)
357   Возвращает FVariableRateShadingImageManager::GetSRIDesc(ViewFamily, bSoftwareVRS)
359 Иначе
362   Объявляет — const FIntPoint SRIDimensions = FMath::DivideAndRoundUp(PostProcessViewRect.Size(), FVariableRateShadingImageManager::GetSRITileSize(bSoftwareVRS));
363   Возвращает FRDGTextureDesc::Create2D( SRIDimensions, bSoftwareVRS ? PF_R8_UINT : GRHIVariableRateShadingImageFormat, EClearBinding::ENoneBound, ETextureCreateFlags::DisableDCC | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV)
```

<a id="sym-1546920"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 373 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FCASImageData)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1546921"></a>

## GetDisplayOutputFormat

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 375 · function

```
EDisplayOutputFormat GetDisplayOutputFormat(const FSceneView & View)
```

AST · строки 375–379

```
377 Объявляет — FTonemapperOutputDeviceParameters Parameters = GetTonemapperOutputDeviceParameters(*View.Family);
378 Возвращает (EDisplayOutputFormat)Parameters.OutputDevice
```

<a id="sym-1546922"></a>

## AddCreateShadingRateImagePass

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 381 · function

```
void AddCreateShadingRateImagePass(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,bool bCreateHardwareImages,bool bCreateSoftwareImages)
```

AST · строки 381–435

```
386 Объявляет — FCASImageData& ImageData = GraphBuilder.Blackboard.Create<FCASImageData>();
387 Вызывает ImageData.Create(GraphBuilder, ViewFamily, bCreateHardwareImages, bCreateSoftwareImages)
389 Цикл — for (int Index = 0; Index < ViewFamily.Views.Num(); Index++)
391   Объявляет — const FViewInfo& ViewInfo = *static_cast<const FViewInfo*>(ViewFamily.Views[Index]);
392   Объявляет — FRDGTextureRef LuminanceTexture = GraphBuilder.RegisterExternalTexture(ViewInfo.PrevViewInfo.LuminanceHistory);
393   Объявляет — FIntRect LuminanceRect = ViewInfo.PrevViewInfo.LuminanceViewRectHistory;
397   Объявляет — const int32 HardwareTileSize = bCreateHardwareImages ? FVariableRateShadingImageManager::GetSRITileSize(/*bSoftwareVRS=*/false).X : 8;
400   Объявляет — const FIntPoint TileSize(FCalculateShadingRateImageCS::ThreadGroupSizeX, FCalculateShadingRateImageCS::ThreadGroupSizeY);
401   Объявляет — const FIntPoint DispatchSize( FMath::DivideAndRoundUp(LuminanceRect.Size().X, 2), FMath::DivideAndRoundUp(LuminanceRect.Size().Y, 2));
405   Объявляет — FCalculateShadingRateImageCS::FPermutationDomain PermutationVector;
406   Вызывает PermutationVector.Set<FCalculateShadingRateImageCS::FHardwareTileSize>(HardwareTileSize)
407   Вызывает PermutationVector.Set<FCalculateShadingRateImageCS::FOutputHardwareImage>(bCreateHardwareImages)
408   Вызывает PermutationVector.Set<FCalculateShadingRateImageCS::FOutputSoftwareImage>(bCreateSoftwareImages)
410   Объявляет — TShaderMapRef<FCalculateShadingRateImageCS> ComputeShader(ViewInfo.ShaderMap, PermutationVector);
411   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FCalculateShadingRateImageCS::FParameters>();
413   Объявляет — const FTonemapperOutputDeviceParameters OutputDeviceParameters = GetTonemapperOutputDeviceParameters(*ViewInfo.Family);
414   Объявляет — const EDisplayOutputFormat OutputFormat = (EDisplayOutputFormat) OutputDeviceParameters.OutputDevice;
415   Объявляет — const bool bIsHDR10 = OutputFormat == EDisplayOutputFormat::HDR_ACES_1000nit_ST2084 || OutputFormat == EDisplayOutputFormat::HDR_ACES_2000nit_ST2084;
418   Вызывает FCalculateShadingRateImageCS::InitParameters( *PassParameters, LuminanceTexture, LuminanceRect, bIsHDR10, bCreateHardwareImages ? GraphBuilder.CreateUAV(ImageData.HardwareImages.ConstructedSRIArray[Index]) : nullptr, bCreateSoftwareImages ? GraphBuilder.CreateUAV(ImageData.SoftwareImages.ConstructedSRIArray[Index]) : nullptr)
426   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CreateShadingRateImage"), ERDGPassFlags::AsyncCompute | ERDGPassFlags::NeverCull, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DispatchSize, TileSize))
```

<a id="sym-1546923"></a>

## AddReprojectImageBasedVRSPass

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 437 · function

```
void AddReprojectImageBasedVRSPass(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FSceneViewFamily & ViewFamily,bool bReprojectSoftwareImages)
```

AST · строки 437–496

```
443 Вызывает SCOPED_DRAW_EVENT(GraphBuilder.RHICmdList, ScaleVariableRateShadingTexture)
445 Объявляет — const FCASImageData& CASImageData = FCASImageData::Get(GraphBuilder);
446 Объявляет — const FCASImageData::FCASImageSet& ImageSet = bReprojectSoftwareImages ? CASImageData.SoftwareImages : CASImageData.HardwareImages;
448 Объявляет — FIntPoint TileSize = FVariableRateShadingImageManager::GetSRITileSize(bReprojectSoftwareImages);
449 Объявляет — FIntPoint TextureSize = ImageSet.ScaledSRI->Desc.Extent;
450 Объявляет — FVector2f TextureDimensions(TextureSize.X, TextureSize.Y);
452 Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewFamily.Views.Num(); ViewIndex++)
454   Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, ViewFamily.Views.Num() > 1, "View%d", ViewIndex)
456   Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(ViewFamily.Views[ViewIndex]);
458   Объявляет — int32 ViewportWidth = ViewInfo->ViewRect.Width();
459   Объявляет — int32 ViewportHeight = ViewInfo->ViewRect.Height();
461   Объявляет — int32 ScaledTilesWide = FMath::DivideAndRoundUp(ViewportWidth, TileSize.X);
462   Объявляет — int32 ScaledTilesHigh = FMath::DivideAndRoundUp(ViewportHeight, TileSize.Y);
463   Объявляет — FVector2f ScaledSRIDimensions(ScaledTilesWide, ScaledTilesHigh);
466   Объявляет — FVector2f UVOffset( static_cast<float>(ViewInfo->ViewRect.Min.X / TileSize.X) / TextureSize.X, static_cast<float>(ViewInfo->ViewRect.Min.Y / TileSize.Y) / TextureSize.Y);
470   Вызывает check(ViewInfo->PrevViewInfo.LuminanceViewRectHistory.Width())
471   Объявляет — float DynamicResolutionScale = static_cast<float>(ViewportWidth) / (ViewInfo->PrevViewInfo.LuminanceViewRectHistory.Width());
473   Объявляет — TShaderMapRef<FRescaleVariableRateShadingCS> RescaleVariableRateShadingCS(ViewInfo->ShaderMap);
474   Объявляет — FRescaleVariableRateShadingCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FRescaleVariableRateShadingCS::FParameters>();
475   Вызывает FRescaleVariableRateShadingCS::InitParameters( *PassParameters, SceneTextures, *ViewInfo, ImageSet.ConstructedSRIArray[ViewIndex], ImageSet.ConstructedSRIArray[ViewIndex]->Desc.Extent, ScaledSRIDimensions, TextureDimensions, UVOffset, DynamicResolutionScale, GraphBuilder.CreateUAV(ImageSet.ScaledSRI), GraphBuilder.CreateUAV(ImageSet.ScaledConservativeSRI))
488   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ReprojectShadingRateImage"), ERDGPassFlags::AsyncCompute | ERDGPassFlags::NeverCull, RescaleVariableRateShadingCS, PassParameters, FComputeShaderUtils::GetGroupCount(FIntPoint(ScaledTilesWide, ScaledTilesHigh), FRescaleVariableRateShadingCS::ThreadGroupSize))
```

<a id="sym-1546924"></a>

## FContrastAdaptiveImageGenerator::GetImage

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 503 · function

```
FRDGTextureRef FContrastAdaptiveImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

AST · строки 503–517

```
505 Если (FCASImageData::IsInitialized(GraphBuilder))
507   Объявляет — ESRITextureType::Type TextureType = ESRITextureType::GetTextureType(ImageType);
508   Если (TextureType != ESRITextureType::None)
510     Объявляет — const FCASImageData& ImageData = FCASImageData::Get(GraphBuilder);
511     Объявляет — const FCASImageData::FCASImageSet& ImageSet = bGetSoftwareImage ? ImageData.SoftwareImages : ImageData.HardwareImages;
512     Возвращает (TextureType == ESRITextureType::ScaledSRIForRender) ? ImageSet.ScaledSRI : ImageSet.ScaledConservativeSRI
516 Возвращает nullptr
```

<a id="sym-1546925"></a>

## FContrastAdaptiveImageGenerator::PrepareImages

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 519 · function

```
void FContrastAdaptiveImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

AST · строки 519–548

```
521 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ContrastAdaptiveShading")
523 Вызывает check(!ViewFamily.Views.IsEmpty())
524 Вызывает check(ViewFamily.Views[0]->bIsViewInfo)
525 Вызывает check(bPrepareHardwareImages || bPrepareSoftwareImages)
527 Перебор — for (const FSceneView* View : ViewFamily.Views)
529   Вызывает check(View->bIsViewInfo)
530   Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(View);
531   Если (View->bCameraCut || !FVariableRateShadingImageManager::IsVRSCompatibleWithView(*ViewInfo) || !ViewInfo->PrevViewInfo.LuminanceHistory)
533     Завершает вызов без значения
537 Вызывает AddCreateShadingRateImagePass(GraphBuilder, ViewFamily, bPrepareHardwareImages, bPrepareSoftwareImages)
539 Если (bPrepareHardwareImages)
541   Вызывает AddReprojectImageBasedVRSPass(GraphBuilder, SceneTextures, ViewFamily, false)
543 Если (bPrepareSoftwareImages)
545   Вызывает AddReprojectImageBasedVRSPass(GraphBuilder, SceneTextures, ViewFamily, true)
```

<a id="sym-1546926"></a>

## FContrastAdaptiveImageGenerator::IsEnabled

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 550 · function

```
bool FContrastAdaptiveImageGenerator::IsEnabled() const
```

AST · строки 550–553

```
552 Возвращает CVarCASContrastAdaptiveShading.GetValueOnRenderThread() > 0
```

<a id="sym-1546927"></a>

## FContrastAdaptiveImageGenerator::IsSupportedByView

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 555 · function

```
bool FContrastAdaptiveImageGenerator::IsSupportedByView(const FSceneView & View) const
```

AST · строки 555–560

```
559 Возвращает !IsMobilePlatform(View.GetShaderPlatform())
```

<a id="sym-1546928"></a>

## FContrastAdaptiveImageGenerator::GetDebugImage

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.cpp, строка 562 · function

```
FRDGTextureRef FContrastAdaptiveImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

AST · строки 562–585

```
564 Если (!CVarCASPreview.GetValueOnRenderThread() || !FCASImageData::IsInitialized(GraphBuilder))
566   Возвращает nullptr
569 Объявляет — ESRIPreviewType::Type PreviewType = static_cast<ESRIPreviewType::Type>(ImageType);
571 Объявляет — const FCASImageData& ImageData = FCASImageData::Get(GraphBuilder);
572 Объявляет — const FCASImageData::FCASImageSet& ImageSet = bGetSoftwareImage ? ImageData.SoftwareImages : ImageData.HardwareImages;
574 Выбор ветви — switch (PreviewType)
576   Ветка ESRIPreviewType::Projected
577     Возвращает ImageSet.ScaledSRI
578   Ветка ESRIPreviewType::ProjectedConservative
579     Возвращает ImageSet.ScaledConservativeSRI
584 Возвращает nullptr
```

<a id="sym-1546929"></a>

## FContrastAdaptiveImageGenerator::~FContrastAdaptiveImageGenerator

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 13 · prototype

```
FContrastAdaptiveImageGenerator::~FContrastAdaptiveImageGenerator()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546930"></a>

## FContrastAdaptiveImageGenerator::GetImage

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 14 · prototype

```
FRDGTextureRef FContrastAdaptiveImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546924)

<a id="sym-1546931"></a>

## FContrastAdaptiveImageGenerator::PrepareImages

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 15 · prototype

```
void FContrastAdaptiveImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546925)

<a id="sym-1546932"></a>

## FContrastAdaptiveImageGenerator::IsEnabled

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 16 · prototype

```
bool FContrastAdaptiveImageGenerator::IsEnabled() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546926)

<a id="sym-1546933"></a>

## FContrastAdaptiveImageGenerator::IsSupportedByView

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 17 · prototype

```
bool FContrastAdaptiveImageGenerator::IsSupportedByView(const FSceneView & View) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546927)

<a id="sym-1546934"></a>

## FContrastAdaptiveImageGenerator::GetType

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 18 · function

```
FVariableRateShadingImageManager::EVRSSourceType FContrastAdaptiveImageGenerator::GetType() const
```

AST · строки 18–21

```
20 Возвращает FVariableRateShadingImageManager::EVRSSourceType::ContrastAdaptiveShading
```

<a id="sym-1546935"></a>

## FContrastAdaptiveImageGenerator::GetDebugImage

Source/Runtime/Renderer/Private/VariableRateShading/ContrastAdaptiveImageGenerator.h, строка 22 · prototype

```
FRDGTextureRef FContrastAdaptiveImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546928)

<a id="sym-1546936"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 71 · prototype

```
ENUM_CLASS_FLAGS(EVRSGenerationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1546937"></a>

## FComputeVariableRateShadingImageGeneration::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 79 · prototype

```
FComputeVariableRateShadingImageGeneration::DECLARE_GLOBAL_SHADER(FComputeVariableRateShadingImageGeneration)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546938"></a>

## FComputeVariableRateShadingImageGeneration::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 80 · prototype

```
FComputeVariableRateShadingImageGeneration::SHADER_USE_PARAMETER_STRUCT(FComputeVariableRateShadingImageGeneration,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546939"></a>

## FComputeVariableRateShadingImageGeneration::SHADER_PARAMETER_RDG_TEXTURE_UAV

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 83 · function

```
FParameters, FComputeVariableRateShadingImageGeneration::SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D<uint>,RWOutputTexture)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–96

```
95 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading(Parameters.Platform)
```

<a id="sym-1546940"></a>

## FComputeVariableRateShadingImageGeneration::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 98 · function

```
void FComputeVariableRateShadingImageGeneration::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 98–119

```
100 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
103 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_1x1"), VRSSR_1x1)
104 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_1x2"), VRSSR_1x2)
105 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_2x1"), VRSSR_2x1)
106 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_2x2"), VRSSR_2x2)
107 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_2x4"), VRSSR_2x4)
108 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_4x2"), VRSSR_4x2)
109 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_4x4"), VRSSR_4x4)
111 Вызывает OutEnvironment.SetDefine(TEXT("MAX_COMBINED_SOURCES_IN"), kMaxCombinedSources)
112 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_TILE_WIDTH"), GRHIVariableRateShadingImageTileMinWidth)
113 Вызывает OutEnvironment.SetDefine(TEXT("SHADING_RATE_TILE_HEIGHT"), GRHIVariableRateShadingImageTileMinHeight)
114 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), kComputeGroupSize)
115 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEY"), kComputeGroupSize)
117 Вызывает OutEnvironment.SetDefine(TEXT("STEREO_RENDERING"), (uint32)EVRSGenerationFlags::StereoRendering)
118 Вызывает OutEnvironment.SetDefine(TEXT("SIDE_BY_SIDE_STEREO"), (uint32)EVRSGenerationFlags::SideBySideStereo)
```

<a id="sym-1546941"></a>

## FFoveatedImageGenerator::GetImage

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 124 · function

```
FRDGTextureRef FFoveatedImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

AST · строки 124–135

```
127 Если (ImageType == FVariableRateShadingImageManager::EVRSImageType::Disabled || ViewInfo.StereoViewIndex > 1 || bGetSoftwareImage)
129   Возвращает nullptr
131 Иначе
133   Возвращает CachedImage
```

<a id="sym-1546942"></a>

## FFoveatedImageGenerator::PrepareImages

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 137 · function

```
void FFoveatedImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

AST · строки 137–248

```
139 Если (!bPrepareHardwareImages)
142   Завершает вызов без значения
146 Объявляет — static const TArray<float> kFoveationFullRateCutoffs = { 1.0f, 0.7f, 0.50f, 0.35f, 0.35f };
147 Объявляет — static const TArray<float> kFoveationHalfRateCutoffs = { 1.0f, 0.9f, 0.75f, 0.55f, 0.55f };
148 Объявляет — static const TArray<float> kFixedFoveationCenterX = { 0.5f, 0.5f, 0.5f, 0.5f, 0.5f };
149 Объявляет — static const TArray<float> kFixedFoveationCenterY = { 0.5f, 0.5f, 0.5f, 0.5f, 0.42f };
151 Объявляет — const int VRSMaxLevel = FMath::Clamp(CVarFoveationLevel.GetValueOnAnyThread(), 0, 4);
154 Объявляет — float VRSDynamicAmount = 1.0f;
155 Если (CVarDynamicFoveation.GetValueOnAnyThread() && VRSMaxLevel > 0)
157   Записывает в VRSDynamicAmount значение UpdateDynamicVRSAmount()
160 Если (VRSMaxLevel <= 0 || VRSDynamicAmount <= 0)
162   Записывает в CachedImage значение nullptr
163   Завершает вызов без значения
166 Объявляет — const float FoveationFullRateCutoff = FMath::Lerp(kFoveationFullRateCutoffs[0], kFoveationFullRateCutoffs[VRSMaxLevel], VRSDynamicAmount);
167 Объявляет — const float FoveationHalfRateCutoff = FMath::Lerp(kFoveationHalfRateCutoffs[0], kFoveationHalfRateCutoffs[VRSMaxLevel], VRSDynamicAmount);
170 Объявляет — float FoveationCenterX = kFixedFoveationCenterX[VRSMaxLevel];
171 Объявляет — float FoveationCenterY = kFixedFoveationCenterY[VRSMaxLevel];
174 Если (IsGazeTrackingEnabled())
176   Объявляет — TSharedPtr<IEyeTracker> EyeTracker = GEngine->EyeTrackingDevice;
177   Объявляет — FEyeTrackerGazeData GazeData = FEyeTrackerGazeData();
180   Если (EyeTracker->GetEyeTrackerGazeData(GazeData) && GazeData.ConfidenceValue > 0.5f)
183     Объявляет — FQuat ViewOrientation;
184     Объявляет — FVector ViewPosition;
185     Вызывает GEngine->XRSystem->GetCurrentPose(0, ViewOrientation, ViewPosition)
186     Объявляет — const FVector RelativeGazeDirection = ViewOrientation.UnrotateVector(GazeData.GazeDirection);
189     Объявляет — const FMatrix StereoProjectionMatrix = GEngine->StereoRenderingDevice->GetStereoProjectionMatrix(0);
190     Объявляет — const FVector4 GazePoint = StereoProjectionMatrix.GetTransposed().TransformVector(FVector(RelativeGazeDirection.Y, RelativeGazeDirection.Z, RelativeGazeDirection.X));
193     Записывает в FoveationCenterX значение 0.5f + GazePoint.X / 2.0f
194     Записывает в FoveationCenterY значение 0.5f - GazePoint.Y / 2.0f
200 Вызывает check(GRHIVariableRateShadingImageTileMinWidth >= 8 && GRHIVariableRateShadingImageTileMinWidth <= 64 && GRHIVariableRateShadingImageTileMinHeight >= 8 && GRHIVariableRateShadingImageTileMinHeight <= 64)
203 Объявляет — FRDGTextureDesc Desc = FVariableRateShadingImageManager::GetSRIDesc(ViewFamily);
204 Объявляет — FRDGTextureRef ShadingRateTexture = GraphBuilder.CreateTexture(Desc, TEXT("FoveatedShadingRateTexture"));
207 Объявляет — FComputeVariableRateShadingImageGeneration::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeVariableRateShadingImageGeneration::FParameters>();
208 Записывает в PassParameters->RWOutputTexture значение GraphBuilder.CreateUAV(ShadingRateTexture)
210 Записывает в PassParameters->HMDFieldOfView значение HMDFieldOfView
212 Записывает в PassParameters->FoveationFullRateCutoffSquared значение FoveationFullRateCutoff * FoveationFullRateCutoff
213 Записывает в PassParameters->FoveationHalfRateCutoffSquared значение GRHISupportsLargerVariableRateShadingSizes ? (FoveationHalfRateCutoff * FoveationHalfRateCutoff) : 2.0f
215 Записывает в PassParameters->LeftEyeCenterPixelXY значение FVector2f(Desc.Extent.X * FoveationCenterX, Desc.Extent.Y * FoveationCenterY)
216 Записывает в PassParameters->RightEyeCenterPixelXY значение PassParameters->LeftEyeCenterPixelXY
218 Объявляет — EVRSGenerationFlags GenFlags = EVRSGenerationFlags::None;
221 Если (IStereoRendering::IsStereoEyeView(*ViewFamily.Views[0]))
223   Вызывает EnumAddFlags(GenFlags, EVRSGenerationFlags::StereoRendering)
224   Вызывает EnumAddFlags(GenFlags, EVRSGenerationFlags::SideBySideStereo)
227   Обновляет PassParameters->LeftEyeCenterPixelXY.X операцией /= с ViewFamily.Views.Num()
227   Операция — ;
228   Записывает в PassParameters->RightEyeCenterPixelXY.X значение PassParameters->LeftEyeCenterPixelXY.X + Desc.Extent.X / ViewFamily.Views.Num()
232 Объявляет — const FVector2f ViewCenterPoint = FVector2f(Desc.Extent.X / ViewFamily.Views.Num() * 0.5f, Desc.Extent.Y * 0.5f);
233 Записывает в PassParameters->ViewDiagonalSquaredInPixels значение FVector2f::DotProduct(ViewCenterPoint, ViewCenterPoint)
234 Записывает в PassParameters->ShadingRateAttachmentGenerationFlags значение (uint32)GenFlags
236 Объявляет — TShaderMapRef<FComputeVariableRateShadingImageGeneration> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
237 Объявляет — FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(Desc.Extent, FComputeShaderUtils::kGolden2DGroupSize);
238 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("GenerateFoveatedVRSImage"), PassParameters, ERDGPassFlags::Compute, [PassParameters, ComputeShader, GroupCount](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, GroupCount); })
247 Записывает в CachedImage значение ShadingRateTexture
```

<a id="sym-1546943"></a>

## FFoveatedImageGenerator::PrepareImages::__anon4ea86e100102

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 243 · function

```
FFoveatedImageGenerator::PrepareImages::__anon4ea86e100102(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [PassParameters, ComputeShader, GroupCount]
244 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, GroupCount)
```

<a id="sym-1546944"></a>

## FFoveatedImageGenerator::IsEnabled

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 250 · function

```
bool FFoveatedImageGenerator::IsEnabled() const
```

AST · строки 250–253

```
252 Возвращает CVarFoveationLevel.GetValueOnRenderThread() > 0
```

<a id="sym-1546945"></a>

## FFoveatedImageGenerator::IsSupportedByView

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 255 · function

```
bool FFoveatedImageGenerator::IsSupportedByView(const FSceneView & View) const
```

AST · строки 255–260

```
259 Возвращает !IsMobilePlatform(View.GetShaderPlatform()) || GRHIVariableRateShadingImageDataType == VRSImage_Palette
```

<a id="sym-1546946"></a>

## FFoveatedImageGenerator::GetType

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 262 · function

```
FVariableRateShadingImageManager::EVRSSourceType FFoveatedImageGenerator::GetType() const
```

AST · строки 262–265

```
264 Возвращает IsGazeTrackingEnabled() ? FVariableRateShadingImageManager::EVRSSourceType::FixedFoveation : FVariableRateShadingImageManager::EVRSSourceType::EyeTrackedFoveation
```

<a id="sym-1546947"></a>

## FFoveatedImageGenerator::GetDebugImage

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 267 · function

```
FRDGTextureRef FFoveatedImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

AST · строки 267–277

```
269 Если (CVarFoveationPreview.GetValueOnRenderThread() && ImageType != FVariableRateShadingImageManager::EVRSImageType::Disabled)
271   Возвращает CachedImage
273 Иначе
275   Возвращает nullptr
```

<a id="sym-1546948"></a>

## FFoveatedImageGenerator::UpdateDynamicVRSAmount

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 279 · function

```
float FFoveatedImageGenerator::UpdateDynamicVRSAmount()
```

AST · строки 279–327

```
281 Объявляет — const float kUpdateIncrement = 0.1f;
282 Объявляет — const int kNumFramesToAverage = 10;
283 Объявляет — const double kRoundingErrorMargin = 0.5;
284 Объявляет — const double kDesktopMaxAllowedFrameTime = 12.50;
285 Объявляет — const double kMobileMaxAllowedFrameTime = 16.66;
287 Если (GFrameNumber != DynamicVRSData.LastUpdateFrame)
289   Записывает в DynamicVRSData.LastUpdateFrame значение GFrameNumber
291   Объявляет — const double GPUFrameTime = FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles());
294   Если (DynamicVRSData.NumFramesStored < kNumFramesToAverage)
296     Обновляет DynamicVRSData.SumBusyTime операцией += с GPUFrameTime
297     Операция — DynamicVRSData.NumFramesStored++
299   Иначе
299     Если (DynamicVRSData.NumFramesStored == kNumFramesToAverage)
301       Обновляет DynamicVRSData.SumBusyTime операцией -= с DynamicVRSData.SumBusyTime / kNumFramesToAverage
302       Обновляет DynamicVRSData.SumBusyTime операцией += с GPUFrameTime
306   Если (DynamicVRSData.NumFramesStored == kNumFramesToAverage)
308     Объявляет — const double AverageBusyTime = DynamicVRSData.SumBusyTime / kNumFramesToAverage;
309     Объявляет — const double TargetBusyTime = IsMobilePlatform(GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]) ? kMobileMaxAllowedFrameTime : kDesktopMaxAllowedFrameTime;
311     Если (AverageBusyTime > TargetBusyTime + kRoundingErrorMargin && DynamicVRSData.VRSAmount < 1.0f)
313       Записывает в DynamicVRSData.VRSAmount значение FMath::Clamp(DynamicVRSData.VRSAmount + kUpdateIncrement, 0.0f, 1.0f)
314       Записывает в DynamicVRSData.SumBusyTime значение 0.0
315       Записывает в DynamicVRSData.NumFramesStored значение 0
317     Иначе
317       Если (AverageBusyTime < TargetBusyTime - kRoundingErrorMargin && DynamicVRSData.VRSAmount > 0.0f)
319         Записывает в DynamicVRSData.VRSAmount значение FMath::Clamp(DynamicVRSData.VRSAmount - kUpdateIncrement, 0.0f, 1.0f)
320         Записывает в DynamicVRSData.SumBusyTime значение 0.0
321         Записывает в DynamicVRSData.NumFramesStored значение 0
326 Возвращает DynamicVRSData.VRSAmount
```

<a id="sym-1546949"></a>

## FFoveatedImageGenerator::IsGazeTrackingEnabled

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.cpp, строка 329 · function

```
bool FFoveatedImageGenerator::IsGazeTrackingEnabled() const
```

AST · строки 329–334

```
331 Возвращает CVarGazeTrackedFoveation.GetValueOnAnyThread() && GEngine->EyeTrackingDevice.IsValid() && GEngine->StereoRenderingDevice.IsValid()
```

<a id="sym-1546950"></a>

## FFoveatedImageGenerator::~FFoveatedImageGenerator

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 13 · prototype

```
FFoveatedImageGenerator::~FFoveatedImageGenerator()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1546951"></a>

## FFoveatedImageGenerator::GetImage

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 14 · prototype

```
FRDGTextureRef FFoveatedImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546941)

<a id="sym-1546952"></a>

## FFoveatedImageGenerator::PrepareImages

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 15 · prototype

```
void FFoveatedImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546942)

<a id="sym-1546953"></a>

## FFoveatedImageGenerator::IsEnabled

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 16 · prototype

```
bool FFoveatedImageGenerator::IsEnabled() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546944)

<a id="sym-1546954"></a>

## FFoveatedImageGenerator::IsSupportedByView

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 17 · prototype

```
bool FFoveatedImageGenerator::IsSupportedByView(const FSceneView & View) const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546945)

<a id="sym-1546955"></a>

## FFoveatedImageGenerator::GetType

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 18 · prototype

```
FVariableRateShadingImageManager::EVRSSourceType FFoveatedImageGenerator::GetType() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546946)

<a id="sym-1546956"></a>

## FFoveatedImageGenerator::GetDebugImage

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 19 · prototype

```
FRDGTextureRef FFoveatedImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546947)

<a id="sym-1546957"></a>

## FFoveatedImageGenerator::UpdateDynamicVRSAmount

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 29 · prototype

```
float FFoveatedImageGenerator::UpdateDynamicVRSAmount()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546948)

<a id="sym-1546958"></a>

## FFoveatedImageGenerator::IsGazeTrackingEnabled

Source/Runtime/Renderer/Private/VariableRateShading/FoveatedImageGenerator.h, строка 30 · prototype

```
bool FFoveatedImageGenerator::IsGazeTrackingEnabled() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546949)

<a id="sym-1546959"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogVRS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1546960"></a>

## CVarEnableVRSCallback

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 40 · function

```
void CVarEnableVRSCallback(IConsoleVariable * Var)
```

AST · строки 40–49

```
42 Объявляет — const int32 Value = Var->GetInt();
45 Если (GRHISupportsPipelineVariableRateShading)
47   Вызывает GVRSImageManager.SetNeedStaticMeshUpdate(true)
```

<a id="sym-1546961"></a>

## CVarVRSPreviewCallback

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 67 · function

```
void CVarVRSPreviewCallback(IConsoleVariable * Var)
```

AST · строки 67–74

```
69 Объявляет — const int32 RequestedPreview = Var->GetInt();
70 Если (RequestedPreview < 0 || RequestedPreview > 4)
72   Вызывает UE_LOGF(LogVRS, Warning, "Selected invalid preview mode, disabling preview")
```

<a id="sym-1546962"></a>

## CVarVRSDebugForceRateCallback

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 84 · function

```
void CVarVRSDebugForceRateCallback(IConsoleVariable * Var)
```

AST · строки 84–92

```
86 Объявляет — const int32 RequestedDebugForceRate = Var->GetInt();
87 Объявляет — const int32 NumberOfAvailableRates = FVariableRateShadingImageManager::GetNumberOfSupportedRates();
88 Если (RequestedDebugForceRate >= NumberOfAvailableRates)
90   Вызывает UE_LOGF(LogVRS, Warning, "Selected forced shading rate exceeds maximum available, defaulting to %ls", GRHISupportsLargerVariableRateShadingSizes ? TEXT("4x4") : TEXT("2x2"))
```

<a id="sym-1546963"></a>

## CVarVRSImagePassTypeCallback

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 107 · function

```
void CVarVRSImagePassTypeCallback(IConsoleVariable * Var)
```

AST · строки 107–114

```
109 Объявляет — const int32 RequestedImageType = Var->GetInt();
110 Если (RequestedImageType < 0 || RequestedImageType >= FVariableRateShadingImageManager::EVRSPassType::Num)
112   Вызывает UE_LOGF(LogVRS, Warning, "Selected invalid image type, disabling VRS for pass")
```

<a id="sym-1546964"></a>

## FCombineShadingRateTexturesCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 212 · prototype

```
FCombineShadingRateTexturesCS::DECLARE_GLOBAL_SHADER(FCombineShadingRateTexturesCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546965"></a>

## FCombineShadingRateTexturesCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 213 · prototype

```
FCombineShadingRateTexturesCS::SHADER_USE_PARAMETER_STRUCT(FCombineShadingRateTexturesCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546966"></a>

## FCombineShadingRateTexturesCS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 223 · function

```
bool FCombineShadingRateTexturesCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading(Parameters.Platform)
```

<a id="sym-1546967"></a>

## FCombineShadingRateTexturesCS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 228 · function

```
void FCombineShadingRateTexturesCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 228–233

```
230 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
232 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZE_XY"), VRSHelpers::kCombineGroupSize)
```

<a id="sym-1546968"></a>

## FDebugVariableRateShadingPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 245 · prototype

```
FDebugVariableRateShadingPS::DECLARE_GLOBAL_SHADER(FDebugVariableRateShadingPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1546969"></a>

## FDebugVariableRateShadingPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 246 · prototype

```
FDebugVariableRateShadingPS::SHADER_USE_PARAMETER_STRUCT(FDebugVariableRateShadingPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1546970"></a>

## FDebugVariableRateShadingPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 255 · function

```
bool FDebugVariableRateShadingPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–258

```
257 Возвращает true
```

<a id="sym-1546971"></a>

## FDebugVariableRateShadingPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 260 · function

```
void FDebugVariableRateShadingPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FGlobalShader::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1546972"></a>

## FVariableRateShadingImageManager::FVariableRateShadingImageManager

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 273 · function

```
FVariableRateShadingImageManager::FVariableRateShadingImageManager()
```

AST · строки 273–284

```
274 Инициализирует — : FRenderResource()
276 Вызывает InternalGenerators.Add(MakeUnique<FFoveatedImageGenerator>())
277 Вызывает InternalGenerators.Add(MakeUnique<FContrastAdaptiveImageGenerator>())
279 Объявляет — FWriteScopeLock GeneratorsLock(GeneratorsMutex);
280 Перебор — for (const TUniquePtr<IVariableRateShadingImageGenerator>& Generator : InternalGenerators)
282   Вызывает ImageGenerators.Add(Generator.Get())
```

<a id="sym-1546973"></a>

## FVariableRateShadingImageManager::~FVariableRateShadingImageManager

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 286 · function

```
FVariableRateShadingImageManager::~FVariableRateShadingImageManager()
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-1546974"></a>

## FVariableRateShadingImageManager::InitRHI

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 288 · function

```
void FVariableRateShadingImageManager::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 288–306

```
290 Если (GRHISupportsPipelineVariableRateShading && GRHISupportsAttachmentVariableRateShading)
292   Вызывает UE_LOGF(LogVRS, Log, "Current RHI supports per-draw and screenspace Variable Rate Shading")
294 Иначе
294   Если (GRHISupportsPipelineVariableRateShading)
296     Вызывает UE_LOGF(LogVRS, Log, "Current RHI supports per-draw Variable Rate Shading")
298   Иначе
298     Если (GRHISupportsAttachmentVariableRateShading)
300       Вызывает UE_LOGF(LogVRS, Log, "Current RHI supports screenspace Variable Rate Shading")
302     Иначе
304       Вызывает UE_LOGF(LogVRS, Log, "Current RHI does not support Variable Rate Shading")
```

<a id="sym-1546975"></a>

## FVariableRateShadingImageManager::IsHardwareVRSSupported

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 308 · function

```
bool FVariableRateShadingImageManager::IsHardwareVRSSupported()
```

AST · строки 308–311

```
310 Возвращает (GRHISupportsPipelineVariableRateShading || GRHISupportsAttachmentVariableRateShading)
```

<a id="sym-1546976"></a>

## FVariableRateShadingImageManager::IsSoftwareVRSSupported

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 313 · function

```
bool FVariableRateShadingImageManager::IsSoftwareVRSSupported()
```

Возвращает результат IsFeatureLevelSupported с аргументами GMaxRHIShaderPlatform, ERHIFeatureLevel::SM6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает IsFeatureLevelSupported(GMaxRHIShaderPlatform, ERHIFeatureLevel::SM6)
```

<a id="sym-1546977"></a>

## FVariableRateShadingImageManager::ReleaseRHI

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 318 · function

```
void FVariableRateShadingImageManager::ReleaseRHI()
```

Передаёт управление GRenderTargetPool.FreeUnusedResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает GRenderTargetPool.FreeUnusedResources()
```

<a id="sym-1546978"></a>

## FVariableRateShadingImageManager::IsPipelineVRSEnabled

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 323 · function

```
bool FVariableRateShadingImageManager::IsPipelineVRSEnabled() const
```

AST · строки 323–327

```
326 Возвращает GRHISupportsPipelineVariableRateShading && CVarEnableVRS.GetValueOnRenderThread() != 0
```

<a id="sym-1546979"></a>

## FVariableRateShadingImageManager::IsAttachmentVRSEnabled

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 329 · function

```
bool FVariableRateShadingImageManager::IsAttachmentVRSEnabled() const
```

AST · строки 329–333

```
332 Возвращает GRHISupportsAttachmentVariableRateShading && CVarEnableVRS.GetValueOnRenderThread() != 0
```

<a id="sym-1546980"></a>

## FVariableRateShadingImageManager::IsVRSEnabledForFrame

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 335 · function

```
bool FVariableRateShadingImageManager::IsVRSEnabledForFrame() const
```

AST · строки 335–338

```
337 Возвращает bHardwareVRSEnabledForFrame || bSoftwareVRSEnabledForFrame
```

<a id="sym-1546981"></a>

## FVariableRateShadingImageManager::IsHardwareVRSEnabledForFrame

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 340 · function

```
bool FVariableRateShadingImageManager::IsHardwareVRSEnabledForFrame() const
```

AST · строки 340–343

```
342 Возвращает bHardwareVRSEnabledForFrame
```

<a id="sym-1546982"></a>

## FVariableRateShadingImageManager::IsSoftwareVRSEnabledForFrame

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 345 · function

```
bool FVariableRateShadingImageManager::IsSoftwareVRSEnabledForFrame() const
```

AST · строки 345–348

```
347 Возвращает bSoftwareVRSEnabledForFrame
```

<a id="sym-1546983"></a>

## FVariableRateShadingImageManager::GetNeedStaticMeshUpdate

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 350 · function

```
bool FVariableRateShadingImageManager::GetNeedStaticMeshUpdate() const
```

AST · строки 350–353

```
352 Возвращает bNeedStaticMeshUpdate
```

<a id="sym-1546984"></a>

## FVariableRateShadingImageManager::SetNeedStaticMeshUpdate

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 355 · function

```
void FVariableRateShadingImageManager::SetNeedStaticMeshUpdate(bool bInNeedStaticMeshUpdate)
```

Выполняет присваивание bNeedStaticMeshUpdate из bInNeedStaticMeshUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–358

```
357 Записывает в bNeedStaticMeshUpdate значение bInNeedStaticMeshUpdate
```

<a id="sym-1546985"></a>

## FVariableRateShadingImageManager::IsVRSCompatibleWithOutputType

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 360 · function

```
bool FVariableRateShadingImageManager::IsVRSCompatibleWithOutputType(const EDisplayOutputFormat & OutputFormat)
```

AST · строки 360–367

```
362 Возвращает OutputFormat == EDisplayOutputFormat::SDR_sRGB || OutputFormat == EDisplayOutputFormat::SDR_Rec709 || OutputFormat == EDisplayOutputFormat::SDR_ExplicitGammaMapping || OutputFormat == EDisplayOutputFormat::HDR_ACES_1000nit_ST2084 || OutputFormat == EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
```

<a id="sym-1546986"></a>

## FVariableRateShadingImageManager::IsVRSCompatibleWithView

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 369 · function

```
bool FVariableRateShadingImageManager::IsVRSCompatibleWithView(const FViewInfo & ViewInfo)
```

AST · строки 369–376

```
371 Объявляет — FTonemapperOutputDeviceParameters Parameters = GetTonemapperOutputDeviceParameters(*ViewInfo.Family);
373 Возвращает !ViewInfo.bIsSceneCapture && ViewInfo.Family->bRealtimeUpdate && IsVRSCompatibleWithOutputType((EDisplayOutputFormat)Parameters.OutputDevice)
```

<a id="sym-1546987"></a>

## FVariableRateShadingImageManager::GetSRITileSize

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 378 · function

```
FIntPoint FVariableRateShadingImageManager::GetSRITileSize(bool bSoftwareVRS)
```

AST · строки 378–381

```
380 Возвращает bSoftwareVRS ? FIntPoint(2, 2) : FIntPoint(GRHIVariableRateShadingImageTileMinWidth, GRHIVariableRateShadingImageTileMinHeight)
```

<a id="sym-1546988"></a>

## FVariableRateShadingImageManager::GetSRIDesc

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 383 · function

```
FRDGTextureDesc FVariableRateShadingImageManager::GetSRIDesc(const FSceneViewFamily & ViewFamily,bool bSoftwareVRS)
```

AST с фрагментами · строки 383–403

```
385 Вызывает check(!ViewFamily.Views.IsEmpty())
386 Вызывает check(ViewFamily.Views[0]->bIsViewInfo)
388 Объявляет — const FViewInfo* ViewInfo = static_cast<const FViewInfo*>(ViewFamily.Views[0]);
389 Объявляет — const FIntRect FamilyViewRect = ViewInfo->GetFamilyViewRect();
390 Объявляет — const FIntPoint SRISize = FMath::DivideAndRoundUp(FamilyViewRect.Size(), GetSRITileSize(bSoftwareVRS));
392 Объявляет — ETextureCreateFlags Flags = TexCreate_UAV | TexCreate_ShaderResource | TexCreate_DisableDCC;
393 Если (GRHIGlobals.VariableRateShading.SupportsAttachment)
395   Обновляет Flags операцией |= с TexCreate_Foveation
398 Возвращает FRDGTextureDesc::Create2D( SRISize, bSoftwareVRS ? PF_R8_UINT : GRHIVariableRateShadingImageFormat, FClearValueBinding::None, Flags)
```

<a id="sym-1546989"></a>

## FVariableRateShadingImageManager::GetNumberOfSupportedRates

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 405 · function

```
int32 FVariableRateShadingImageManager::GetNumberOfSupportedRates()
```

AST · строки 405–415

```
409 Объявляет — static const int32 NumBaseRates = 4;
410 Объявляет — static const int32 NumExpandedRates = 7;
414 Возвращает (GRHISupportsLargerVariableRateShadingSizes || GRHIVariableRateShadingImageDataType == VRSImage_Fractional) ? NumExpandedRates : NumBaseRates
```

<a id="sym-1546990"></a>

## FVariableRateShadingImageManager::GetVariableRateShadingImage

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 417 · function

```
FRDGTextureRef FVariableRateShadingImageManager::GetVariableRateShadingImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSPassType PassType,bool bRequestSoftwareImage)
```

AST · строки 417–475

```
420 Если (!IsVRSEnabledForFrame())
422   Возвращает nullptr
425 Объявляет — EVRSImageType ImageType = GetImageTypeFromPassType(PassType);
426 Если (ImageType == EVRSImageType::Disabled || !IsVRSCompatibleWithView(ViewInfo))
428   Возвращает nullptr
432 Если (VRSForceRateForFrame >= 0)
434   Возвращает GetForceRateImage(GraphBuilder, *ViewInfo.Family, VRSForceRateForFrame, bRequestSoftwareImage)
437 Если (ActiveGenerators.IsEmpty())
439   Возвращает nullptr
442 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GetVariableRateShadingImage")
443 Вызывает SCOPED_NAMED_EVENT(GetVariableRateShadingImage, FColor::Yellow)
446 Объявляет — TArray<FRDGTextureRef> InternalVRSSources;
447 Перебор — for (IVariableRateShadingImageGenerator* const Generator : ActiveGenerators)
449   Объявляет — const bool bGetSoftwareImage = bSoftwareVRSEnabledForFrame && bRequestSoftwareImage;
451   Объявляет — FRDGTextureRef Image = nullptr;
452   Если (Generator && Generator->IsSupportedByView(ViewInfo))
454     Записывает в Image значение Generator->GetImage(GraphBuilder, ViewInfo, ImageType, bGetSoftwareImage)
457   Если (Image)
459     Вызывает InternalVRSSources.Add(Image)
465 Если (InternalVRSSources.Num())
467   Возвращает CombineShadingRateImages(GraphBuilder, *ViewInfo.Family, InternalVRSSources)
471 Иначе
473   Возвращает nullptr
```

<a id="sym-1546991"></a>

## FVariableRateShadingImageManager::PrepareImageBasedVRS

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 477 · function

```
void FVariableRateShadingImageManager::PrepareImageBasedVRS(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures)
```

AST · строки 477–548

```
479 Объявляет — EShaderPlatform ShaderPlatform = ViewFamily.Scene->GetShaderPlatform();
480 Объявляет — static const auto CVarLocalNaniteSoftwareVRS = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.SoftwareVRS"));
482 Записывает в bHardwareVRSEnabledForFrame значение IsAttachmentVRSEnabled() && HardwareVariableRateShadingSupportedByPlatform(ShaderPlatform)
486 Записывает в bSoftwareVRSEnabledForFrame значение CVarEnableVRSSoftwareImage.GetValueOnRenderThread() > 0 && UseNanite(ShaderPlatform) && CVarLocalNaniteSoftwareVRS->GetInt() > 0 && IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM6)
492 Если (!IsVRSEnabledForFrame())
494   Завершает вызов без значения
499 Объявляет — FReadScopeLock GeneratorsLock(GeneratorsMutex);
500 Записывает в ActiveGenerators значение ImageGenerators.FilterByPredicate([](IVariableRateShadingImageGenerator* const InGenerator) { return InGenerator && InGenerator->IsEnabled(); })
503 Записывает в VRSForceRateForFrame значение CVarVRSDebugForceRate->GetInt()
505 Если (ActiveGenerators.IsEmpty() && VRSForceRateForFrame < 0)
507   Завершает вызов без значения
511 Объявляет — bool bIsAnyViewVRSCompatible = false;
512 Перебор — for (const FSceneView* View : ViewFamily.Views)
514   Вызывает check(View->bIsViewInfo)
515   Объявляет — auto ViewInfo = static_cast<const FViewInfo*>(View);
516   Если (IsVRSCompatibleWithView(*ViewInfo))
518     Записывает в bIsAnyViewVRSCompatible значение true
519     Выходит из ближайшего цикла или switch — break;
523 Если (!bIsAnyViewVRSCompatible)
525   Завершает вызов без значения
529 Если (ViewFamily.RenderTarget == nullptr)
531   Вызывает ensureMsgf(0, TEXT("VRS Image Manager does not support ViewFamilies with no valid RenderTarget"))
532   Завершает вызов без значения
535 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "PrepareImageBasedVRS")
536 Вызывает SCOPED_NAMED_EVENT(PrepareImageBasedVRS, FColor::Red)
538 Записывает в VRSForceRateForFrame значение CVarVRSDebugForceRate->GetInt()
541 Перебор — for (IVariableRateShadingImageGenerator* const Generator : ActiveGenerators)
543   Если (Generator && Generator->IsSupportedByView(*ViewFamily.Views[0]))
545     Вызывает Generator->PrepareImages(GraphBuilder, ViewFamily, SceneTextures, bHardwareVRSEnabledForFrame, bSoftwareVRSEnabledForFrame)
```

<a id="sym-1546992"></a>

## FVariableRateShadingImageManager::PrepareImageBasedVRS::__anon2f26e2c60102

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 500 · function

```
FVariableRateShadingImageManager::PrepareImageBasedVRS::__anon2f26e2c60102(IVariableRateShadingImageGenerator* const InGenerator)
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — []
500 Возвращает InGenerator && InGenerator->IsEnabled()
```

<a id="sym-1546993"></a>

## FVariableRateShadingImageManager::IsTypeEnabledForView

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 550 · function

```
bool FVariableRateShadingImageManager::IsTypeEnabledForView(const FSceneView & View,FVariableRateShadingImageManager::EVRSSourceType Type)
```

AST · строки 550–560

```
552 Перебор — for (IVariableRateShadingImageGenerator* const Generator : ActiveGenerators)
554   Если (Generator && EnumHasAnyFlags(Type, Generator->GetType()) && Generator->IsSupportedByView(View))
556     Возвращает true
559 Возвращает false
```

<a id="sym-1546994"></a>

## FVariableRateShadingImageManager::DrawDebugPreview

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 562 · function

```
void FVariableRateShadingImageManager::DrawDebugPreview(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,FRDGTextureRef OutputSceneColor)
```

AST · строки 562–695

```
564 Если (!IsVRSEnabledForFrame() || !OutputSceneColor)
566   Завершает вызов без значения
569 Объявляет — uint32 ImageTypeAsInt = CVarVRSPreview.GetValueOnRenderThread();
570 Объявляет — EVRSImageType PreviewImageType = EVRSImageType::Disabled;
571 Объявляет — bool bUseSoftwareImage = false;
573 Выбор ветви — switch (ImageTypeAsInt)
576   Ветка 1
577     Записывает в PreviewImageType значение EVRSImageType::Full
578     Выходит из ближайшего цикла или switch — break;
581   Ветка 2
582     Записывает в PreviewImageType значение EVRSImageType::Conservative
583     Выходит из ближайшего цикла или switch — break;
586   Ветка 3
587     Записывает в PreviewImageType значение EVRSImageType::Full
588     Записывает в bUseSoftwareImage значение true
589     Выходит из ближайшего цикла или switch — break;
592   Ветка 4
593     Записывает в PreviewImageType значение EVRSImageType::Conservative
594     Записывает в bUseSoftwareImage значение true
595     Выходит из ближайшего цикла или switch — break;
597   Ветка default
598     Завершает вызов без значения
601 Если ((bUseSoftwareImage && !IsSoftwareVRSEnabledForFrame()) || (!bUseSoftwareImage && !IsHardwareVRSEnabledForFrame()))
603   Завершает вызов без значения
606 Перебор — for (const FSceneView* View : ViewFamily.Views)
608   Вызывает check(View->bIsViewInfo)
609   Объявляет — auto ViewInfo = static_cast<const FViewInfo*>(View);
611   Если (ViewInfo->ShouldRenderView() && IsVRSCompatibleWithView(*ViewInfo))
613     Объявляет — FRDGTextureRef PreviewTexture;
616     Если (VRSForceRateForFrame >= 0)
618       Записывает в PreviewTexture значение GetForceRateImage(GraphBuilder, ViewFamily, VRSForceRateForFrame, bUseSoftwareImage)
622     Иначе
624       Объявляет — TArray<FRDGTextureRef> InternalVRSSources;
626       Перебор — for (IVariableRateShadingImageGenerator* const Generator : ActiveGenerators)
628         Объявляет — FRDGTextureRef Image = nullptr;
629         Если (Generator && Generator->IsSupportedByView(*View))
631           Записывает в Image значение Generator->GetDebugImage(GraphBuilder, *ViewInfo, PreviewImageType, bUseSoftwareImage)
634         Если (Image)
636           Вызывает InternalVRSSources.Add(Image)
640       Записывает в PreviewTexture значение CombineShadingRateImages(GraphBuilder, ViewFamily, InternalVRSSources)
643       Если (!PreviewTexture)
645         Записывает в PreviewTexture значение GetForceRateImage(GraphBuilder, ViewFamily, VRSSR_1x1, bUseSoftwareImage)
650     Объявляет — auto& RHICmdList = GraphBuilder.RHICmdList;
652     Вызывает SCOPED_DRAW_EVENT(RHICmdList, VRSDebugPreview)
654     Объявляет — FIntRect SrcViewRect = ViewInfo->ViewRect;
656     Объявляет — const FIntRect& DestViewRect = ViewInfo->UnscaledViewRect;
658     Объявляет — FDebugVariableRateShadingPS::FPermutationDomain PermutationVector;
659     Вызывает PermutationVector.Set<FFragmentDensityMap>(GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
661     Объявляет — TShaderMapRef<FDebugVariableRateShadingVS> VertexShader(ViewInfo->ShaderMap);
662     Объявляет — TShaderMapRef<FDebugVariableRateShadingPS> PixelShader(ViewInfo->ShaderMap, PermutationVector);
664     Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FDebugVariableRateShadingPS::FParameters>();
665     Записывает в PassParameters->VariableRateShadingTextureIn значение PreviewTexture
666     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputSceneColor, ERenderTargetLoadAction::ELoad)
667     Записывает в PassParameters->RenderTargets.MultiViewCount значение ViewInfo->GetMultiViewCount()
669     Объявляет — FRHIBlendState* BlendState = TStaticBlendState<CW_RGB, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha>::GetRHI();
671     Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
673     Объявляет — EScreenPassDrawFlags DrawFlags = EScreenPassDrawFlags::AllowHMDHiddenAreaMask;
675     Объявляет — FIntRect ScaledSrcRect = FIntRect::DivideAndRoundUp(SrcViewRect, FVariableRateShadingImageManager::GetSRITileSize(bUseSoftwareImage));
677     Объявляет — const FScreenPassTextureViewport InputViewport = FScreenPassTextureViewport(PreviewTexture, ScaledSrcRect);
678     Объявляет — const FScreenPassTextureViewport OutputViewport(OutputSceneColor, DestViewRect);
680     Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("Display VRS Debug Preview"), *ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, DepthStencilState, PassParameters, DrawFlags)
```

<a id="sym-1546995"></a>

## FVariableRateShadingImageManager::RegisterExternalImageGenerator

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 697 · function

```
void FVariableRateShadingImageManager::RegisterExternalImageGenerator(IVariableRateShadingImageGenerator * ExternalGenerator)
```

AST · строки 697–706

```
699 Если (ExternalGenerator == nullptr)
701   Вызывает UE_LOGF(LogVRS, Warning, "Trying to register a null VRS generator. Generator will be ignored.")
702   Завершает вызов без значения
704 Объявляет — FWriteScopeLock GeneratorsLock(GeneratorsMutex);
705 Вызывает ImageGenerators.Add(ExternalGenerator)
```

<a id="sym-1546996"></a>

## FVariableRateShadingImageManager::UnregisterExternalImageGenerator

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 708 · function

```
void FVariableRateShadingImageManager::UnregisterExternalImageGenerator(IVariableRateShadingImageGenerator * ExternalGenerator)
```

AST · строки 708–717

```
710 Если (ExternalGenerator == nullptr)
712   Вызывает UE_LOGF(LogVRS, Warning, "Trying to unregister a null VRS generator. Generator will be ignored.")
713   Завершает вызов без значения
715 Объявляет — FWriteScopeLock GeneratorsLock(GeneratorsMutex);
716 Вызывает ImageGenerators.Remove(ExternalGenerator)
```

<a id="sym-1546997"></a>

## FVariableRateShadingImageManager::CombineShadingRateImages

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 723 · function

```
FRDGTextureRef FVariableRateShadingImageManager::CombineShadingRateImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,TArray<FRDGTextureRef> Sources)
```

AST · строки 723–763

```
727 Если (Sources.Num() < 1)
729   Возвращает nullptr
731 Иначе
731   Если (Sources.Num() == 1)
733     Возвращает Sources[0]
735   Иначе
737     Вызывает SCOPED_NAMED_EVENT(CombineShadingRateImages, FColor::Green)
740     Объявляет — FRDGTextureRef CombinedShadingRateTexture = GraphBuilder.CreateTexture(Sources[0]->Desc, TEXT("CombinedShadingRateTexture"));
742     Объявляет — FCombineShadingRateTexturesCS::FPermutationDomain PermutationVector;
743     Вызывает PermutationVector.Set<FFragmentDensityMap>(GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
745     Объявляет — TShaderMapRef<FCombineShadingRateTexturesCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
747     Объявляет — FCombineShadingRateTexturesCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCombineShadingRateTexturesCS::FParameters>();
748     Записывает в PassParameters->SourceTexture0 значение Sources[0]
749     Записывает в PassParameters->SourceTexture1 значение Sources[1]
750     Записывает в PassParameters->RWOutputTexture значение GraphBuilder.CreateUAV(CombinedShadingRateTexture)
752     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CombineShadingRateImages"), ERDGPassFlags::AsyncCompute | ERDGPassFlags::NeverCull, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(FSceneTexturesConfig::Get().Extent, FIntPoint(VRSHelpers::kCombineGroupSize, VRSHelpers::kCombineGroupSize)))
760     Возвращает CombinedShadingRateTexture
```

<a id="sym-1546998"></a>

## FVariableRateShadingImageManager::GetForceRateImage

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 765 · function

```
FRDGTextureRef FVariableRateShadingImageManager::GetForceRateImage(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,int RateIndex,bool bGetSoftwareImage)
```

AST · строки 765–797

```
767 Объявляет — static const TArray<uint32> ValidShadingRates = { VRSSR_1x1, VRSSR_1x2, VRSSR_2x1, VRSSR_2x2, VRSSR_2x4, VRSSR_4x2, VRSSR_4x4 };
768 Объявляет — static const TArray<FVector2D> ValidFragmentDensities = { FVector2D(1.0, 1.0), FVector2D(1.0, 0.5), FVector2D(0.5, 1.0), FVector2D(0.5, 0.5), FVector2D(0.5, 0.25), FVector2D(0.25, 0.5), FVector2D(0.25, 0.25) };
770 Объявляет — const bool bImageTypeAvailable = bGetSoftwareImage ? bSoftwareVRSEnabledForFrame : bHardwareVRSEnabledForFrame;
771 Если (!bImageTypeAvailable || (GRHIVariableRateShadingImageDataType == VRSImage_NotSupported))
773   Возвращает nullptr
776 Объявляет — FRDGTextureRef ForceShadingRateTexture = GraphBuilder.CreateTexture(GetSRIDesc(ViewFamily, bGetSoftwareImage), TEXT("ForceShadingRateTexture"));
777 Объявляет — FRDGTextureUAVRef ForceShadingRateUAV = GraphBuilder.CreateUAV(ForceShadingRateTexture);
779 Записывает в RateIndex значение FMath::Clamp(RateIndex, 0, GetNumberOfSupportedRates() - 1)
781 Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
783   Вызывает AddClearUAVPass(GraphBuilder, ForceShadingRateUAV, ValidShadingRates[RateIndex])
785 Иначе
785   Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
787     Вызывает AddClearUAVPass(GraphBuilder, ForceShadingRateUAV, ValidFragmentDensities[RateIndex])
789   Иначе
791     Вызывает checkNoEntry()
792     Возвращает nullptr
796 Возвращает ForceShadingRateTexture
```

<a id="sym-1546999"></a>

## FVariableRateShadingImageManager::GetImageTypeFromPassType

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 799 · function

```
FVariableRateShadingImageManager::EVRSImageType FVariableRateShadingImageManager::GetImageTypeFromPassType(EVRSPassType PassType)
```

AST · строки 799–826

```
801 Объявляет — static struct FStaticPassToImageCVarData { TAutoConsoleVariable<int32>* CVarByPassType[EVRSPassType::Num] = {}; FStaticPassToImageCVarData() { CVarByPassType[EVRSPassType::BasePass] = &CVarVRSBasePass; CVarByPassType[EVRSPassType::TranslucencyAll] = &CVarVRSTranslucency; CVarByPassType[EVRSPassType::NaniteEmitGBufferPass] = &CVarVRSNaniteEmitGBuffer; CVarByPassType[EVRSPassType::SSAO] = &CVarVRS_SSAO; CVarByPassType[EVRSPassType::SSR] = &CVarVRS_SSR; CVarByPassType[EVRSPassType::ReflectionEnvironmentAndSky] = &CVarVRSReflectionEnvironmentSky; CVarByPassType[EVRSPassType::LightFunctions] = &CVarVRSLightFunctions; CVarByPassType[EVRSPassType::Decals] = &CVarVRSDecals; } } StaticData;
817 Объявляет — uint32 ImageTypeAsInt = StaticData.CVarByPassType[PassType]->GetValueOnRenderThread();
818 Если (ImageTypeAsInt >= 0 && ImageTypeAsInt <= EVRSImageType::Conservative)
820   Возвращает static_cast<EVRSImageType>(ImageTypeAsInt)
822 Иначе
824   Возвращает EVRSImageType::Disabled
```

<a id="sym-1547000"></a>

## FVariableRateShadingImageManager::GetImageTypeFromPassType::FStaticPassToImageCVarData::FStaticPassToImageCVarData

Source/Runtime/Renderer/Private/VariableRateShading/VariableRateShadingImageManager.cpp, строка 804 · function

```
FVariableRateShadingImageManager::GetImageTypeFromPassType::FStaticPassToImageCVarData::FStaticPassToImageCVarData()
```

AST · строки 804–814

```
806 Записывает в CVarByPassType[EVRSPassType::BasePass] значение &CVarVRSBasePass
807 Записывает в CVarByPassType[EVRSPassType::TranslucencyAll] значение &CVarVRSTranslucency
808 Записывает в CVarByPassType[EVRSPassType::NaniteEmitGBufferPass] значение &CVarVRSNaniteEmitGBuffer
809 Записывает в CVarByPassType[EVRSPassType::SSAO] значение &CVarVRS_SSAO
810 Записывает в CVarByPassType[EVRSPassType::SSR] значение &CVarVRS_SSR
811 Записывает в CVarByPassType[EVRSPassType::ReflectionEnvironmentAndSky] значение &CVarVRSReflectionEnvironmentSky
812 Записывает в CVarByPassType[EVRSPassType::LightFunctions] значение &CVarVRSLightFunctions
813 Записывает в CVarByPassType[EVRSPassType::Decals] значение &CVarVRSDecals
```

